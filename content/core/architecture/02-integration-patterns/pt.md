+++
title = "Padrões de integração"
npc = "Pescadora Benvinda"
hello = [
  "Chegou a rede! Cada peixe vai para o seu cesto, com a etiqueta do barco.",
  "Separar é fácil. Juntar a encomenda inteira de volta é que dá trabalho.",
]
after = "Cesto para o que não tem dono, prazo para a encomenda e etiqueta em tudo."

[techniques.default-route]
name = "Rota padrão no roteador"
desc = "O roteador por conteúdo sempre tem um canal padrão de inválidas: tipo que ninguém previu não some nem trava o fluxo."

[techniques.group-timeout]
name = "Timeout do grupo"
desc = "O agregador não espera para sempre: vencido o prazo, solta o resultado parcial para um fluxo de exceção."

[techniques.canonical-model]
name = "Modelo canônico"
desc = "Cada sistema traduz só de e para um formato comum: N tradutores em vez de até N × (N − 1)."
+++

# Separar e rotear sem perder ninguém

- Integrar por mensagem é publicar cabeçalhos mais corpo num canal: desacopla no tempo (B pode estar fora) e no endereço (A não sabe quem é B).
- Ponto a ponto entrega cada mensagem a um consumidor só; publish-subscribe entrega uma cópia a cada assinante.
- O splitter quebra o pedido e carimba correlationId, sequenceNumber e sequenceSize.
- O roteador por conteúdo escolhe o canal e sempre tem um canal padrão de inválidas.

## ideia.md

```md
# Separar e rotear
- Integrar por mensagem: A publica **cabeçalhos + corpo** num **canal**, e B lê de lá. A não chama B.
- O canal desacopla no **tempo** (B pode estar fora do ar) e no **endereço** (A não sabe quem é B).
- **Ponto a ponto**: cada mensagem vai a um consumidor só, como fila de trabalho. **Publish-subscribe**: cada assinante recebe sua cópia.
- **Pipes and filters**: cada etapa faz uma coisa e passa adiante por um canal. Quem não fala mensagens entra por um **adaptador de canal**.
- São os **EIP** (Enterprise Integration Patterns, Padrões de Integração Empresarial). "Põe um roteador aqui e um agregador ali" já explica o desenho.
```

```notes
4 = "No Kafka, ponto a ponto é um consumer group lendo o tópico; publish-subscribe, um consumer group por assinante. No RabbitMQ: fila com consumidores competindo x exchange fanout."
```

```panel
kind = "flow"
title = "Pipes and filters"
caption = "Cada caixa é um filtro; cada seta é um canal. Dá para trocar um filtro sem mexer nos outros."
steps = [
  "Adaptador",
  "Tradutor",
  "Enriquecedor",
  "Roteador",
]
```

## Separar.java

```java
import java.util.*;
import java.util.function.Consumer;

public class Separar {
    record Item(String tipo, String nome) {}
    record Mensagem(Map<String, Object> h,
                    Item corpo) {}

    // splitter: uma mensagem por item
    static List<Mensagem> splitter(String id,
            List<Item> itens) {
        var saida = new ArrayList<Mensagem>();
        for (int i = 0; i < itens.size(); i++)
            saida.add(new Mensagem(Map.of(
                "correlationId", id,
                "sequenceNumber", i + 1,
                "sequenceSize", itens.size()),
                itens.get(i)));
        return saida;
    }

    static List<Mensagem> invalidas =
        new ArrayList<>();
    static Map<String, Consumer<Mensagem>> rotas =
        Map.of("fisico", canal("cd"),
               "digital", canal("licencas"),
               "servico", canal("agenda"));

    // roteador por conteúdo: lê o tipo do item
    static void roteador(Mensagem m) {
        rotas.getOrDefault(m.corpo().tipo(),
            invalidas::add).accept(m);
    }

    public static void main(String[] a) {
        var p1 = splitter("P1", List.of(
            new Item("fisico", "Notebook"),
            new Item("digital", "Antivírus"),
            new Item("servico", "Instalação")));
        var p3 = splitter("P3", List.of(
            new Item("digital", "E-book"),
            new Item("vale-presente",
                     "Cartão R$ 50")));
        p1.forEach(Separar::roteador);
        p3.forEach(Separar::roteador);
        invalidas.forEach(m ->
            mostrar(m, "invalidas"));
    }

    static Consumer<Mensagem> canal(String nome) {
        return m -> mostrar(m, nome);
    }

    static void mostrar(Mensagem m, String c) {
        System.out.println(m.h().get("correlationId")
            + " " + m.h().get("sequenceNumber")
            + "/" + m.h().get("sequenceSize")
            + " " + m.corpo().nome() + " -> " + c);
    }
}
```

```output
P1 1/3 Notebook -> cd
P1 2/3 Antivírus -> licencas
P1 3/3 Instalação -> agenda
P3 1/2 E-book -> licencas
P3 2/2 Cartão R$ 50 -> invalidas
```

```notes
17 = "O agregador só consegue juntar porque o splitter disse de onde veio e quantas partes esperar."
31 = "Tipo que ninguém previu cai em inválidas, com alerta. O vale-presente não some nem trava o resto do pedido."
```

```kotlin name=separar.kt
data class Item(val tipo: String, val nome: String)
data class Mensagem(val h: Map<String, Any>, val corpo: Item)

// splitter: uma mensagem por item
fun splitter(id: String, itens: List<Item>): List<Mensagem> =
    itens.mapIndexed { i, item ->
        Mensagem(mapOf(
            "correlationId" to id,
            "sequenceNumber" to i + 1,
            "sequenceSize" to itens.size),
            item)
    }

val invalidas = mutableListOf<Mensagem>()

fun canal(nome: String): (Mensagem) -> Unit =
    { mostrar(it, nome) }

val rotas = mapOf(
    "fisico" to canal("cd"),
    "digital" to canal("licencas"),
    "servico" to canal("agenda"))

// roteador por conteúdo: lê o tipo do item
fun roteador(m: Mensagem) {
    val enviar = rotas[m.corpo.tipo]
    if (enviar != null) enviar(m) else invalidas += m
}

fun mostrar(m: Mensagem, c: String) {
    println("${m.h["correlationId"]} " +
        "${m.h["sequenceNumber"]}/${m.h["sequenceSize"]} " +
        "${m.corpo.nome} -> $c")
}

fun main() {
    val p1 = splitter("P1", listOf(
        Item("fisico", "Notebook"),
        Item("digital", "Antivírus"),
        Item("servico", "Instalação")))
    val p3 = splitter("P3", listOf(
        Item("digital", "E-book"),
        Item("vale-presente", "Cartão R$ 50")))
    p1.forEach(::roteador)
    p3.forEach(::roteador)
    invalidas.forEach { mostrar(it, "invalidas") }
}
```

```output
P1 1/3 Notebook -> cd
P1 2/3 Antivírus -> licencas
P1 3/3 Instalação -> agenda
P3 1/2 E-book -> licencas
P3 2/2 Cartão R$ 50 -> invalidas
```

```notes
8 = "O agregador só consegue juntar porque o splitter disse de onde veio e quantas partes esperar."
27 = "Tipo que ninguém previu cai em inválidas, com alerta. O vale-presente não some nem trava o resto do pedido."
```

```python name=separar.py
from dataclasses import dataclass


@dataclass
class Item:
    tipo: str
    nome: str


@dataclass
class Mensagem:
    headers: dict
    corpo: Item


# splitter: uma mensagem por item
def splitter(pedido, itens):
    return [Mensagem({"correlationId": pedido, "sequenceNumber": i,
                      "sequenceSize": len(itens)}, item)
            for i, item in enumerate(itens, start=1)]


def mostrar(m, canal):
    h = m.headers
    print(f"{h['correlationId']} {h['sequenceNumber']}"
          f"/{h['sequenceSize']} {m.corpo.nome} -> {canal}")


def canal(nome):
    return lambda m: mostrar(m, nome)


invalidas = []
rotas = {"fisico": canal("cd"),
         "digital": canal("licencas"),
         "servico": canal("agenda")}


# roteador por conteúdo: lê o tipo do item
def roteador(m):
    rotas.get(m.corpo.tipo, invalidas.append)(m)


p1 = splitter("P1", [Item("fisico", "Notebook"),
                     Item("digital", "Antivírus"),
                     Item("servico", "Instalação")])
p3 = splitter("P3", [Item("digital", "E-book"),
                     Item("vale-presente", "Cartão R$ 50")])
for m in p1 + p3:
    roteador(m)
for m in invalidas:
    mostrar(m, "invalidas")
```

```output
P1 1/3 Notebook -> cd
P1 2/3 Antivírus -> licencas
P1 3/3 Instalação -> agenda
P3 1/2 E-book -> licencas
P3 2/2 Cartão R$ 50 -> invalidas
```

```notes
19 = "O agregador só consegue juntar porque o splitter disse de onde veio e quantas partes esperar."
41 = "Tipo que ninguém previu cai em inválidas, com alerta. O vale-presente não some nem trava o resto do pedido."
```

```typescript name=separar.ts
type Item = { tipo: string; nome: string };
type Etiqueta = {
  correlationId: string;
  sequenceNumber: number;
  sequenceSize: number;
};
type Mensagem = { cabecalhos: Etiqueta; corpo: Item };

// splitter: uma mensagem por item
function splitter(id: string, itens: Item[]): Mensagem[] {
  return itens.map((corpo, i) => ({
    cabecalhos: { correlationId: id, sequenceNumber: i + 1,
      sequenceSize: itens.length },
    corpo,
  }));
}

const invalidas: Mensagem[] = [];
const canal = (nome: string) => (m: Mensagem) => mostrar(m, nome);
const rotas = new Map([
  ["fisico", canal("cd")],
  ["digital", canal("licencas")],
  ["servico", canal("agenda")],
]);

// roteador por conteúdo: lê o tipo do item
function roteador(m: Mensagem) {
  const entregar = rotas.get(m.corpo.tipo);
  if (entregar) entregar(m);
  else invalidas.push(m);
}

function mostrar({ cabecalhos: c, corpo }: Mensagem, destino: string) {
  console.log(`${c.correlationId} ${c.sequenceNumber}`
    + `/${c.sequenceSize} ${corpo.nome} -> ${destino}`);
}

splitter("P1", [
  { tipo: "fisico", nome: "Notebook" },
  { tipo: "digital", nome: "Antivírus" },
  { tipo: "servico", nome: "Instalação" },
]).forEach(roteador);
splitter("P3", [
  { tipo: "digital", nome: "E-book" },
  { tipo: "vale-presente", nome: "Cartão R$ 50" },
]).forEach(roteador);
invalidas.forEach((m) => mostrar(m, "invalidas"));
```

```output
P1 1/3 Notebook -> cd
P1 2/3 Antivírus -> licencas
P1 3/3 Instalação -> agenda
P3 1/2 E-book -> licencas
P3 2/2 Cartão R$ 50 -> invalidas
```

```notes
13 = "O agregador só consegue juntar porque o splitter disse de onde veio e quantas partes esperar."
30 = "Tipo que ninguém previu cai em inválidas, com alerta. O vale-presente não some nem trava o resto do pedido."
```

```go name=separar.go
package main

import "fmt"

type item struct{ tipo, nome string }

type mensagem struct {
	correlacao string
	seq, total int
	corpo      item
}

// splitter: uma mensagem por item
func separar(id string, itens []item) []mensagem {
	saida := []mensagem{}
	for i, it := range itens {
		saida = append(saida, mensagem{id, i + 1, len(itens), it})
	}
	return saida
}

func mostrar(m mensagem, canal string) {
	fmt.Printf("%s %d/%d %s -> %s\n", m.correlacao,
		m.seq, m.total, m.corpo.nome, canal)
}

func canal(nome string) func(mensagem) {
	return func(m mensagem) { mostrar(m, nome) }
}

func main() {
	rotas := map[string]func(mensagem){
		"fisico":  canal("cd"),
		"digital": canal("licencas"),
		"servico": canal("agenda"),
	}
	invalidas := []mensagem{}

	p1 := separar("P1", []item{
		{"fisico", "Notebook"},
		{"digital", "Antivírus"},
		{"servico", "Instalação"}})
	p3 := separar("P3", []item{
		{"digital", "E-book"},
		{"vale-presente", "Cartão R$ 50"}})

	// roteador por conteúdo: lê o tipo do item
	for _, m := range append(p1, p3...) {
		enviar, ok := rotas[m.corpo.tipo]
		if !ok {
			invalidas = append(invalidas, m)
			continue
		}
		enviar(m)
	}
	for _, m := range invalidas {
		mostrar(m, "invalidas")
	}
}
```

```output
P1 1/3 Notebook -> cd
P1 2/3 Antivírus -> licencas
P1 3/3 Instalação -> agenda
P3 1/2 E-book -> licencas
P3 2/2 Cartão R$ 50 -> invalidas
```

```notes
17 = "O agregador só consegue juntar porque o splitter disse de onde veio e quantas partes esperar."
51 = "Tipo que ninguém previu cai em inválidas, com alerta. O vale-presente não some nem trava o resto do pedido."
```

```csharp name=separar.cs
List<Mensagem> invalidas = [];
var rotas = new Dictionary<string, Action<Mensagem>>
{
    ["fisico"] = Canal("cd"),
    ["digital"] = Canal("licencas"),
    ["servico"] = Canal("agenda"),
};

var p1 = Separar("P1", [
    new("fisico", "Notebook"),
    new("digital", "Antivírus"),
    new("servico", "Instalação")]);
var p3 = Separar("P3", [
    new("digital", "E-book"),
    new("vale-presente", "Cartão R$ 50")]);
foreach (var m in p1.Concat(p3))
{
    Roteador(m);
}
foreach (var m in invalidas)
{
    Mostrar(m, "invalidas");
}

// splitter: uma mensagem por item
static IEnumerable<Mensagem> Separar(string id, List<Item> itens) =>
    itens.Select((item, i) =>
        new Mensagem(id, i + 1, itens.Count, item));

// roteador por conteúdo: lê o tipo do item
void Roteador(Mensagem m) =>
    rotas.GetValueOrDefault(m.Corpo.Tipo, invalidas.Add)(m);

Action<Mensagem> Canal(string nome) => m => Mostrar(m, nome);

void Mostrar(Mensagem m, string c) => Console.WriteLine(
    $"{m.CorrelationId} {m.SequenceNumber}/{m.SequenceSize} {m.Corpo.Nome} -> {c}");

record Item(string Tipo, string Nome);
record Mensagem(string CorrelationId, int SequenceNumber,
    int SequenceSize, Item Corpo);
```

```output
P1 1/3 Notebook -> cd
P1 2/3 Antivírus -> licencas
P1 3/3 Instalação -> agenda
P3 1/2 E-book -> licencas
P3 2/2 Cartão R$ 50 -> invalidas
```

```notes
28 = "O agregador só consegue juntar porque o splitter diz de onde veio e quantas partes esperar."
32 = "Tipo que ninguém previu cai em invalidas, com alerta. O vale-presente não some nem trava o resto do pedido."
```

```ruby name=separar.rb
Item = Data.define(:tipo, :nome)
Mensagem = Data.define(:cabecalhos, :corpo)

# splitter: uma mensagem por item
def splitter(id, itens)
  itens.map.with_index(1) do |corpo, numero|
    cabecalhos = {
      correlation_id: id,
      sequence_number: numero,
      sequence_size: itens.size
    }
    Mensagem.new(cabecalhos:, corpo:)
  end
end

class Roteador
  def initialize
    @invalidas = []
    @rotas = {
      "fisico" => canal("cd"),
      "digital" => canal("licencas"),
      "servico" => canal("agenda")
    }
  end

  # roteador por conteúdo: lê o tipo do item
  def rotear(mensagem)
    padrao = @invalidas.method(:push)
    @rotas.fetch(mensagem.corpo.tipo, padrao).call(mensagem)
  end

  def mostrar_invalidas = @invalidas.each { mostrar(it, "invalidas") }

  private

  def canal(nome) = ->(mensagem) { mostrar(mensagem, nome) }

  def mostrar(mensagem, destino)
    h = mensagem.cabecalhos
    puts "#{h[:correlation_id]} #{h[:sequence_number]}" \
         "/#{h[:sequence_size]} " \
         "#{mensagem.corpo.nome} -> #{destino}"
  end
end

roteador = Roteador.new
p1 = [
  Item.new("fisico", "Notebook"),
  Item.new("digital", "Antivírus"),
  Item.new("servico", "Instalação")
]
p3 = [
  Item.new("digital", "E-book"),
  Item.new("vale-presente", "Cartão R$ 50")
]
splitter("P1", p1).each { roteador.rotear(it) }
splitter("P3", p3).each { roteador.rotear(it) }
roteador.mostrar_invalidas
```

```output
P1 1/3 Notebook -> cd
P1 2/3 Antivírus -> licencas
P1 3/3 Instalação -> agenda
P3 1/2 E-book -> licencas
P3 2/2 Cartão R$ 50 -> invalidas
```

```notes
10 = "O agregador só consegue juntar porque o splitter disse de onde veio e quantas partes esperar."
29 = "Tipo que ninguém previu cai em inválidas, com alerta. O vale-presente não some nem trava o resto do pedido."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Juntar: o agregador é a peça com estado

- O agregador responde três perguntas: correlação, condição de término e timeout.
- O broker entrega pelo menos uma vez, então o grupo fecha pelo conjunto de ids de item, não por um contador.
- Vencido o timeout do grupo, solto o parcial para um fluxo de exceção; nunca espero para sempre.
- Estado em memória não escala: com várias instâncias, store compartilhado ou o id do pedido como chave das respostas.

## ideia.md

```md
# Juntar: o agregador guarda estado
Na expedição, o pacote só fecha com os itens da etiqueta. Meia hora faltando um, separa e avisa.
- **Correlação**: de que pedido é esta resposta?
- **Término**: quando o grupo está completo?
- **Timeout**: o que faço se ele nunca completar?
- **Duplicata**: e se a mesma resposta chegar duas vezes? O broker entrega pelo menos uma vez.
É a peça mais difícil do fluxo porque é a única que guarda estado.
```

```notes
5 = "Resposta depois do timeout abre um grupo novo; com expireGroupsUponTimeout(false), vai ao discard channel, que precisa levar a algum lugar útil."
```

```panel
kind = "table"
track = "java"
title = "As quatro perguntas no Spring Integration"
caption = "O grupo fica, por padrão, num `SimpleMessageStore` em memória."
header = ["Pergunta", "Onde mora"]
rows = [
  ["correlação", "`correlationId`, que o splitter já preenche"],
  ["término", "`releaseStrategy`; o padrão, `SimpleSequenceSizeReleaseStrategy`, só conta"],
  ["timeout", "`groupTimeout` + `sendPartialResultOnExpiry(true)`"],
  ["duplicata", "`SequenceSizeReleaseStrategy` descarta `sequenceNumber` repetido"],
]
```

## Agregador.java

```java
import java.util.*;

public class Agregador {
    record Resposta(String pedido, String itemId,
                    int total, String corpo) {}

    static class Grupo {
        Set<String> itens = new HashSet<>();
        List<String> corpos = new ArrayList<>();
        int total;
    }

    static Map<String, Grupo> grupos =
        new LinkedHashMap<>();
    static boolean porConjunto;

    static void receber(Resposta r) {
        var g = grupos.computeIfAbsent(r.pedido(),
            k -> new Grupo());
        g.total = r.total();
        if (porConjunto && !g.itens.add(r.itemId())) {
            log("duplicada " + r.itemId()
                + " ignorada");
            return;
        }
        g.corpos.add(r.corpo());
        int n = porConjunto ? g.itens.size()
                            : g.corpos.size();
        if (n == g.total) {
            log(r.pedido() + " COMPLETO -> "
                + g.corpos);
            grupos.remove(r.pedido());
        }
    }

    // venceu o timeout do grupo: solta o parcial
    static void expirarGrupos() {
        grupos.forEach((p, g) -> log(p
            + " PARCIAL por timeout ("
            + g.corpos.size() + " de " + g.total
            + ") -> " + g.corpos));
        grupos.clear();
    }

    public static void main(String[] a) {
        // P2 = Cadeira + Mesa. A Mesa segue no cd;
        // o broker entrega a Cadeira duas vezes.
        var cadeira = new Resposta("P2", "P2-1", 2,
            "cd:Cadeira");
        for (boolean c : List.of(false, true)) {
            porConjunto = c;
            receber(cadeira);
            receber(cadeira);
            expirarGrupos();
        }
    }

    static void log(String s) {
        System.out.println((porConjunto
            ? "conjunto: " : "contador: ") + s);
    }
}
```

```output
contador: P2 COMPLETO -> [cd:Cadeira, cd:Cadeira]
conjunto: duplicada P2-1 ignorada
conjunto: P2 PARCIAL por timeout (1 de 2) -> [cd:Cadeira]
```

```notes
18 = "Este mapa só agrupa o que este processo recebe. No Kafka, a mesma chave vai sempre à mesma partição, lida por um só consumidor do grupo."
21 = "`add` devolve false se o id já estava: a reentrega não conta duas vezes."
27 = "Contar não distingue duas respostas da mesma resposta duas vezes: duas cadeiras, nenhuma mesa."
37 = "Aqui, à mão; no Spring Integration, é o `groupTimeout`."
```

```kotlin name=agregador.kt
data class Resposta(val pedido: String, val itemId: String,
    val total: Int, val corpo: String)

class Grupo(val total: Int) {
    val itens = mutableSetOf<String>()
    val corpos = mutableListOf<String>()
}

val grupos = linkedMapOf<String, Grupo>()
var porConjunto = false

fun receber(r: Resposta) {
    val g = grupos.getOrPut(r.pedido) { Grupo(r.total) }
    if (porConjunto && !g.itens.add(r.itemId)) {
        log("duplicada ${r.itemId} ignorada")
        return
    }
    g.corpos += r.corpo
    val n = if (porConjunto) g.itens.size else g.corpos.size
    if (n == g.total) {
        log("${r.pedido} COMPLETO -> ${g.corpos}")
        grupos.remove(r.pedido)
    }
}

// venceu o timeout do grupo: solta o parcial
fun expirarGrupos() {
    for ((p, g) in grupos) {
        log("$p PARCIAL por timeout " +
            "(${g.corpos.size} de ${g.total}) -> ${g.corpos}")
    }
    grupos.clear()
}

fun log(s: String) {
    println((if (porConjunto) "conjunto: " else "contador: ") + s)
}

fun main() {
    // P2 = Cadeira + Mesa. A Mesa segue no cd;
    // o broker entrega a Cadeira duas vezes.
    val cadeira = Resposta("P2", "P2-1", 2, "cd:Cadeira")
    for (c in listOf(false, true)) {
        porConjunto = c
        receber(cadeira)
        receber(cadeira)
        expirarGrupos()
    }
}
```

```output
contador: P2 COMPLETO -> [cd:Cadeira, cd:Cadeira]
conjunto: duplicada P2-1 ignorada
conjunto: P2 PARCIAL por timeout (1 de 2) -> [cd:Cadeira]
```

```notes
9 = "Este mapa só agrupa o que este processo recebe. No Kafka, a mesma chave vai sempre à mesma partição, lida por um só consumidor do grupo."
14 = "`add` devolve false se o id já estava: a reentrega não conta duas vezes."
19 = "Contar não distingue duas respostas da mesma resposta duas vezes: duas cadeiras, nenhuma mesa."
28 = "Aqui, à mão; no Spring Integration, é o `groupTimeout`."
```

```python name=agregador.py
from dataclasses import dataclass, field


@dataclass
class Resposta:
    pedido: str
    item_id: str
    total: int
    corpo: str


@dataclass
class Grupo:
    total: int
    itens: set = field(default_factory=set)
    corpos: list = field(default_factory=list)


grupos = {}
por_conjunto = False


def log(s):
    print(("conjunto: " if por_conjunto else "contador: ") + s)


def receber(r):
    g = grupos.setdefault(r.pedido, Grupo(r.total))
    if por_conjunto and r.item_id in g.itens:
        log(f"duplicada {r.item_id} ignorada")
        return
    g.itens.add(r.item_id)
    g.corpos.append(r.corpo)
    n = len(g.itens) if por_conjunto else len(g.corpos)
    if n == g.total:
        log(f"{r.pedido} COMPLETO -> [{', '.join(g.corpos)}]")
        del grupos[r.pedido]


# venceu o timeout do grupo: solta o parcial
def expirar_grupos():
    for pedido, g in grupos.items():
        log(f"{pedido} PARCIAL por timeout ({len(g.corpos)} de "
            f"{g.total}) -> [{', '.join(g.corpos)}]")
    grupos.clear()


# P2 = Cadeira + Mesa. A Mesa segue no cd;
# o broker entrega a Cadeira duas vezes.
cadeira = Resposta("P2", "P2-1", 2, "cd:Cadeira")
for modo in (False, True):
    por_conjunto = modo
    receber(cadeira)
    receber(cadeira)
    expirar_grupos()
```

```output
contador: P2 COMPLETO -> [cd:Cadeira, cd:Cadeira]
conjunto: duplicada P2-1 ignorada
conjunto: P2 PARCIAL por timeout (1 de 2) -> [cd:Cadeira]
```

```notes
19 = "Este mapa só agrupa o que este processo recebe. No Kafka, a mesma chave vai sempre à mesma partição, lida por um só consumidor do grupo."
29 = "`in` acha o id repetido, que não conta duas vezes."
34 = "Contar não distingue duas respostas da mesma resposta duas vezes: duas cadeiras, nenhuma mesa."
41 = "Aqui é à mão: vencido o prazo, solta o parcial."
```

```typescript name=agregador.ts
type Resposta = { pedido: string; itemId: string;
  total: number; corpo: string };
type Grupo = { itens: Set<string>; corpos: string[]; total: number };

const grupos = new Map<string, Grupo>();
let porConjunto = false;

function receber(r: Resposta) {
  const g = grupos.get(r.pedido)
    ?? { itens: new Set<string>(), corpos: [], total: r.total };
  grupos.set(r.pedido, g);
  if (porConjunto && g.itens.has(r.itemId)) {
    log(`duplicada ${r.itemId} ignorada`);
    return;
  }
  g.itens.add(r.itemId);
  g.corpos.push(r.corpo);
  const n = porConjunto ? g.itens.size : g.corpos.length;
  if (n === g.total) {
    log(`${r.pedido} COMPLETO -> [${g.corpos.join(", ")}]`);
    grupos.delete(r.pedido);
  }
}

// venceu o timeout do grupo: solta o parcial
function expirarGrupos() {
  for (const [pedido, g] of grupos)
    log(`${pedido} PARCIAL por timeout (${g.corpos.length} de `
      + `${g.total}) -> [${g.corpos.join(", ")}]`);
  grupos.clear();
}

function log(s: string) {
  console.log((porConjunto ? "conjunto: " : "contador: ") + s);
}

// P2 = Cadeira + Mesa. A Mesa segue no cd;
// o broker entrega a Cadeira duas vezes.
const cadeira = { pedido: "P2", itemId: "P2-1", total: 2,
  corpo: "cd:Cadeira" };
for (const modo of [false, true]) {
  porConjunto = modo;
  receber(cadeira);
  receber(cadeira);
  expirarGrupos();
}
```

```output
contador: P2 COMPLETO -> [cd:Cadeira, cd:Cadeira]
conjunto: duplicada P2-1 ignorada
conjunto: P2 PARCIAL por timeout (1 de 2) -> [cd:Cadeira]
```

```notes
5 = "Este mapa só agrupa o que este processo recebe. No Kafka, a mesma chave vai sempre à mesma partição, lida por um só consumidor do grupo."
12 = "`has` acha o id repetido, que não conta duas vezes."
18 = "Contar não distingue duas respostas da mesma resposta duas vezes: duas cadeiras, nenhuma mesa."
26 = "Aqui é à mão: vencido o prazo, solta o parcial."
```

```go name=agregador.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

type resposta struct {
	pedido, itemID string
	total          int
	corpo          string
}

type grupo struct {
	vistos map[string]bool
	corpos []string
	total  int
}

type agregador struct {
	porConjunto bool
	grupos      map[string]*grupo
}

func (a *agregador) log(s string) {
	prefixo := "contador: "
	if a.porConjunto {
		prefixo = "conjunto: "
	}
	fmt.Println(prefixo + s)
}

func (a *agregador) receber(r resposta) {
	g := a.grupos[r.pedido]
	if g == nil {
		g = &grupo{vistos: map[string]bool{}, total: r.total}
		a.grupos[r.pedido] = g
	}
	if a.porConjunto && g.vistos[r.itemID] {
		a.log("duplicada " + r.itemID + " ignorada")
		return
	}
	g.vistos[r.itemID] = true
	g.corpos = append(g.corpos, r.corpo)
	n := len(g.corpos)
	if n == g.total {
		a.log(fmt.Sprintf("%s COMPLETO -> %v", r.pedido, g.corpos))
		delete(a.grupos, r.pedido)
	}
}

// venceu o timeout do grupo: solta o parcial
func (a *agregador) expirar() {
	for _, id := range slices.Sorted(maps.Keys(a.grupos)) {
		g := a.grupos[id]
		a.log(fmt.Sprintf("%s PARCIAL por timeout (%d de %d) -> %v",
			id, len(g.corpos), g.total, g.corpos))
		delete(a.grupos, id)
	}
}

func main() {
	// P2 = Cadeira + Mesa. A Mesa segue no cd;
	// o broker entrega a Cadeira duas vezes.
	cadeira := resposta{"P2", "P2-1", 2, "cd:Cadeira"}
	for _, porConjunto := range []bool{false, true} {
		a := &agregador{porConjunto, map[string]*grupo{}}
		a.receber(cadeira)
		a.receber(cadeira)
		a.expirar()
	}
}
```

```output
contador: P2 COMPLETO -> [cd:Cadeira cd:Cadeira]
conjunto: duplicada P2-1 ignorada
conjunto: P2 PARCIAL por timeout (1 de 2) -> [cd:Cadeira]
```

```notes
35 = "Este mapa só agrupa o que este processo recebe. No Kafka, a mesma chave vai sempre à mesma partição, lida por um só consumidor do grupo."
40 = "`vistos` lembra os ids: a reentrega não conta duas vezes."
45 = "Sem a checagem acima, a mesma resposta duas vezes conta como duas: duas cadeiras, nenhuma mesa."
54 = "Aqui é à mão: vencido o prazo, solta o parcial."
```

```csharp name=agregador.cs
var grupos = new Dictionary<string, Grupo>();
var porConjunto = false;

// P2 = Cadeira + Mesa. A Mesa segue no cd;
// o broker entrega a Cadeira duas vezes.
var cadeira = new Resposta("P2", "P2-1", 2, "cd:Cadeira");
foreach (var mode in new[] { false, true })
{
    porConjunto = mode;
    Receber(cadeira);
    Receber(cadeira);
    ExpirarGrupos();
}

void Receber(Resposta r)
{
    if (!grupos.TryGetValue(r.Pedido, out var g))
    {
        grupos[r.Pedido] = g = new Grupo { Total = r.Total };
    }
    if (porConjunto && !g.Itens.Add(r.ItemId))
    {
        Log($"duplicada {r.ItemId} ignorada");
        return;
    }
    g.Corpos.Add(r.Corpo);
    var n = porConjunto ? g.Itens.Count : g.Corpos.Count;
    if (n == g.Total)
    {
        Log($"{r.Pedido} COMPLETO -> {Lista(g)}");
        grupos.Remove(r.Pedido);
    }
}

// venceu o timeout do grupo: solta o parcial
void ExpirarGrupos()
{
    foreach (var (p, g) in grupos)
    {
        Log($"{p} PARCIAL por timeout "
            + $"({g.Corpos.Count} de {g.Total}) -> {Lista(g)}");
    }
    grupos.Clear();
}

static string Lista(Grupo g) => $"[{string.Join(", ", g.Corpos)}]";

void Log(string s) =>
    Console.WriteLine((porConjunto ? "conjunto: " : "contador: ") + s);

record Resposta(string Pedido, string ItemId, int Total, string Corpo);

class Grupo
{
    public HashSet<string> Itens { get; } = [];
    public List<string> Corpos { get; } = [];
    public required int Total { get; init; }
}
```

```output
contador: P2 COMPLETO -> [cd:Cadeira, cd:Cadeira]
conjunto: duplicada P2-1 ignorada
conjunto: P2 PARCIAL por timeout (1 de 2) -> [cd:Cadeira]
```

```notes
1 = "O mapa só vê este processo."
21 = "`Add` é false para id repetido."
27 = "Contar aceita duas cadeiras."
36 = "Aqui o prazo é chamado à mão; num serviço real, um temporizador o chama."
```

```ruby name=agregador.rb
Resposta = Data.define(:pedido, :id_item, :total, :corpo)
Grupo = Data.define(:total, :itens, :corpos)

class Agregador
  def initialize(por_conjunto:)
    @por_conjunto = por_conjunto
    @grupos = {}
  end

  def receber(resposta)
    grupo = grupo_de(resposta)
    novo = grupo.itens.add?(resposta.id_item)
    repetida = @por_conjunto && !novo
    return log("duplicada #{resposta.id_item} ignorada") if repetida

    grupo.corpos << resposta.corpo
    fechar(resposta.pedido, grupo)
  end

  # venceu o timeout do grupo: solta o parcial
  def expirar_grupos
    @grupos.each do |pedido, grupo|
      log "#{pedido} PARCIAL por timeout (#{grupo.corpos.size} " \
          "de #{grupo.total}) -> [#{grupo.corpos.join(", ")}]"
    end
    @grupos.clear
  end

  private

  def grupo_de(resposta)
    @grupos[resposta.pedido] ||=
      Grupo.new(total: resposta.total, itens: Set[], corpos: [])
  end

  def fechar(pedido, grupo)
    n = @por_conjunto ? grupo.itens.size : grupo.corpos.size
    return unless n == grupo.total

    log "#{pedido} COMPLETO -> [#{grupo.corpos.join(", ")}]"
    @grupos.delete(pedido)
  end

  def log(texto)
    puts "#{@por_conjunto ? "conjunto" : "contador"}: #{texto}"
  end
end

# P2 = Cadeira + Mesa. A Mesa segue no cd;
# o broker entrega a Cadeira duas vezes.
cadeira = Resposta.new("P2", "P2-1", 2, "cd:Cadeira")
[false, true].each do |modo|
  agregador = Agregador.new(por_conjunto: modo)
  agregador.receber(cadeira)
  agregador.receber(cadeira)
  agregador.expirar_grupos
end
```

```output
contador: P2 COMPLETO -> [cd:Cadeira, cd:Cadeira]
conjunto: duplicada P2-1 ignorada
conjunto: P2 PARCIAL por timeout (1 de 2) -> [cd:Cadeira]
```

```notes
12 = "`add?` devolve `nil` para um id repetido."
37 = "Contar não vê repetição: duas cadeiras, nenhuma mesa."
21 = "Aqui é à mão: vencido o prazo, solta o parcial."
```

## incidente-replicas.log

{{quiz:c2-incident-1}}

# Traduzir na fronteira

- O tradutor converte o formato de um sistema para o do outro; o enriquecedor completa a mensagem com outra fonte; o wire tap copia para auditoria sem mexer no fluxo.
- Par a par, N sistemas pedem até N × (N − 1) tradutores; com um modelo canônico, N.
- O risco do canônico é virar o modelo da empresa inteira: mantenho pequeno, versionado, com dono no domínio, e uso camada anticorrupção no legado.
- Com o legado atrás de adaptador e tradutor, trocar o ERP muda só essas duas peças.

## ideia.md

```md
# Traduzir na fronteira
Cinco escritórios: um intérprete por par de idiomas (10) ou tudo em inglês (5 tradutores). O 6º país custa mais 5, ou mais 1.
- **Tradutor**: converte o formato de um sistema para o do outro.
- **Enriquecedor**: completa a mensagem consultando outra fonte.
- **Modelo canônico**: um formato comum; cada sistema traduz só de e para ele.
- **Camada anticorrupção**: o tradutor na fronteira com o legado.
- **Wire tap**: copia cada mensagem para auditoria, sem mexer no fluxo.
```

```notes
5 = "O risco: virar o modelo único da empresa, que todo time precisa aprovar para mudar."
6 = "É o tradutor do DDD (Domain-Driven Design, Projeto Orientado ao Domínio): impede que o modelo torto do legado vaze para o seu domínio."
```

```panel
kind = "bars"
title = "Tradutores necessários"
caption = "Conta direcional, como a página: até N × (N − 1)."
items = [
  { label = "par a par, N=5", value = 20.0, color = "erro" },
  { label = "canônico, N=5", value = 5.0, color = "ok" },
  { label = "par a par, N=6", value = 30.0, color = "erro" },
  { label = "canônico, N=6", value = 6.0, color = "ok" },
]
```

## Fronteira.java

```java
import java.math.BigDecimal;
import java.util.*;

public class Fronteira {
    // o evento canônico, que os serviços conhecem
    record NotaFiscalEmitida(String numero,
        String clienteId, BigDecimal valor,
        String cidade) {}

    static Map<String, String> cadastro = Map.of(
        "C-42", "Recife", "C-7", "Natal");
    static List<String> auditoria =
        new ArrayList<>();

    // tradutor: formato do ERP -> canônico
    static NotaFiscalEmitida traduzir(String l) {
        String[] c = l.split(";");
        var valor = new BigDecimal(
            c[2].replace(',', '.'));
        return new NotaFiscalEmitida(
            c[0], c[1], valor, null);
    }

    // enriquecedor: completa com outra fonte
    static NotaFiscalEmitida enriquecer(
            NotaFiscalEmitida n) {
        String cidade = cadastro.get(n.clienteId());
        if (cidade == null) return null;
        return new NotaFiscalEmitida(n.numero(),
            n.clienteId(), n.valor(), cidade);
    }

    public static void main(String[] a) {
        // adaptador: o arquivo que o ERP deixou
        String arquivo = """
            NF-881;C-42;150,00
            NF-882;C-7;89,90
            NF-883;C-99;42,00
            """;
        // splitter: uma mensagem por linha
        for (var linha : arquivo.lines().toList()) {
            auditoria.add(linha); // wire tap
            var n = enriquecer(traduzir(linha));
            System.out.println(n == null
                ? "inválida: " + linha
                : n.numero() + " " + n.valor()
                    + " " + n.cidade());
        }
        System.out.println("auditoria: "
            + auditoria.size() + " mensagens");
    }
}
```

```output
NF-881 150.00 Recife
NF-882 89.90 Natal
inválida: NF-883;C-99;42,00
auditoria: 3 mensagens
```

```notes
19 = "Dinheiro nunca em double: `BigDecimal` guarda 89,90 exato."
27 = "A linha do ERP só traz o id do cliente; o enriquecedor busca a cidade no cadastro."
42 = "Cópia de cada mensagem para auditoria: o fluxo principal não muda."
```

```kotlin name=fronteira.kt
import java.math.BigDecimal

// o evento canônico, que os serviços conhecem
data class NotaFiscalEmitida(val numero: String,
    val clienteId: String, val valor: BigDecimal,
    val cidade: String? = null)

val cadastro = mapOf("C-42" to "Recife", "C-7" to "Natal")
val auditoria = mutableListOf<String>()

// tradutor: formato do ERP -> canônico
fun traduzir(linha: String): NotaFiscalEmitida {
    val (numero, cliente, bruto) = linha.split(";")
    val valor = BigDecimal(bruto.replace(',', '.'))
    return NotaFiscalEmitida(numero, cliente, valor)
}

// enriquecedor: completa com outra fonte
fun enriquecer(n: NotaFiscalEmitida): NotaFiscalEmitida? =
    cadastro[n.clienteId]?.let { n.copy(cidade = it) }

fun main() {
    // adaptador: o arquivo que o ERP deixou
    val arquivo = """
        NF-881;C-42;150,00
        NF-882;C-7;89,90
        NF-883;C-99;42,00
    """.trimIndent()
    // splitter: uma mensagem por linha
    for (linha in arquivo.lines()) {
        auditoria += linha // wire tap
        val n = enriquecer(traduzir(linha))
        println(if (n == null) "inválida: $linha"
            else "${n.numero} ${n.valor} ${n.cidade}")
    }
    println("auditoria: ${auditoria.size} mensagens")
}
```

```output
NF-881 150.00 Recife
NF-882 89.90 Natal
inválida: NF-883;C-99;42,00
auditoria: 3 mensagens
```

```notes
14 = "Dinheiro nunca em double: `BigDecimal` guarda 89,90 exato."
20 = "A linha do ERP só traz o id do cliente; o enriquecedor busca a cidade no cadastro."
31 = "Cópia de cada mensagem para auditoria: o fluxo principal não muda."
```

```python name=fronteira.py
from dataclasses import dataclass, replace
from decimal import Decimal


# o evento canônico, que os serviços conhecem
@dataclass(frozen=True)
class NotaFiscalEmitida:
    numero: str
    cliente_id: str
    valor: Decimal
    cidade: str | None = None


cadastro = {"C-42": "Recife", "C-7": "Natal"}
auditoria = []


# tradutor: formato do ERP -> canônico
def traduzir(linha):
    numero, cliente_id, valor = linha.split(";")
    return NotaFiscalEmitida(numero, cliente_id,
                             Decimal(valor.replace(",", ".")))


# enriquecedor: completa com outra fonte
def enriquecer(nota):
    cidade = cadastro.get(nota.cliente_id)
    return None if cidade is None else replace(nota, cidade=cidade)


# adaptador: o arquivo que o ERP deixou
arquivo = """NF-881;C-42;150,00
NF-882;C-7;89,90
NF-883;C-99;42,00
"""
# splitter: uma mensagem por linha
for linha in arquivo.splitlines():
    auditoria.append(linha)  # wire tap
    n = enriquecer(traduzir(linha))
    print(f"inválida: {linha}" if n is None
          else f"{n.numero} {n.valor} {n.cidade}")
print(f"auditoria: {len(auditoria)} mensagens")
```

```output
NF-881 150.00 Recife
NF-882 89.90 Natal
inválida: NF-883;C-99;42,00
auditoria: 3 mensagens
```

```notes
22 = "Dinheiro nunca em float: `Decimal` guarda 89,90 exato."
27 = "O ERP só manda o id; a cidade vem do cadastro."
38 = "Cópia de cada mensagem para auditoria: o fluxo principal não muda."
```

```typescript name=fronteira.ts
// o evento canônico, que os serviços conhecem
type NotaFiscalEmitida = { numero: string; clienteId: string;
  centavos: number; cidade: string | null };

const cadastro = new Map([["C-42", "Recife"], ["C-7", "Natal"]]);
const auditoria: string[] = [];

// tradutor: formato do ERP -> canônico
function traduzir(linha: string): NotaFiscalEmitida {
  const [numero, clienteId, valor] =
    linha.split(";") as [string, string, string];
  const [reais, resto] = valor.split(",") as [string, string];
  const centavos = Number(reais) * 100 + Number(resto);
  return { numero, clienteId, centavos, cidade: null };
}

// enriquecedor: completa com outra fonte
function enriquecer(n: NotaFiscalEmitida): NotaFiscalEmitida | null {
  const cidade = cadastro.get(n.clienteId);
  return cidade ? { ...n, cidade } : null;
}

// adaptador: o arquivo que o ERP deixou
const arquivo = `NF-881;C-42;150,00
NF-882;C-7;89,90
NF-883;C-99;42,00`;
// splitter: uma mensagem por linha
for (const linha of arquivo.split("\n")) {
  auditoria.push(linha); // wire tap
  const n = enriquecer(traduzir(linha));
  console.log(n === null
    ? `inválida: ${linha}`
    : `${n.numero} ${(n.centavos / 100).toFixed(2)} ${n.cidade}`);
}
console.log(`auditoria: ${auditoria.length} mensagens`);
```

```output
NF-881 150.00 Recife
NF-882 89.90 Natal
inválida: NF-883;C-99;42,00
auditoria: 3 mensagens
```

```notes
13 = "Dinheiro nunca em ponto flutuante: centavos inteiros guardam 89,90 exato."
19 = "O ERP só manda o id; a cidade vem do cadastro."
29 = "Cópia de cada mensagem para auditoria: o fluxo principal não muda."
```

```go name=fronteira.go
package main

import (
	"fmt"
	"strconv"
	"strings"
)

// o evento canônico, que os serviços conhecem
type notaEmitida struct {
	numero, clienteID string
	centavos          int64
	cidade            string
}

var cadastro = map[string]string{"C-42": "Recife", "C-7": "Natal"}

// tradutor: formato do ERP -> canônico
func traduzir(linha string) (notaEmitida, error) {
	c := strings.Split(linha, ";")
	centavos, err := strconv.ParseInt(
		strings.Replace(c[2], ",", "", 1), 10, 64)
	return notaEmitida{numero: c[0], clienteID: c[1], centavos: centavos}, err
}

// enriquecedor: completa com outra fonte
func enriquecer(n notaEmitida) (notaEmitida, bool) {
	cidade, ok := cadastro[n.clienteID]
	n.cidade = cidade
	return n, ok
}

func main() {
	// adaptador: o arquivo que o ERP deixou (sempre 2 casas)
	arquivo := `NF-881;C-42;150,00
NF-882;C-7;89,90
NF-883;C-99;42,00`
	var auditoria []string
	// splitter: uma mensagem por linha
	for _, linha := range strings.Split(arquivo, "\n") {
		auditoria = append(auditoria, linha) // wire tap
		n, err := traduzir(linha)
		n, ok := enriquecer(n)
		if err != nil || !ok {
			fmt.Println("inválida:", linha)
			continue
		}
		fmt.Printf("%s %d.%02d %s\n",
			n.numero, n.centavos/100, n.centavos%100, n.cidade)
	}
	fmt.Println("auditoria:", len(auditoria), "mensagens")
}
```

```output
NF-881 150.00 Recife
NF-882 89.90 Natal
inválida: NF-883;C-99;42,00
auditoria: 3 mensagens
```

```notes
12 = "Dinheiro nunca em ponto flutuante: centavos inteiros guardam 89,90 exato."
28 = "A linha do ERP só traz o id do cliente; o enriquecedor busca a cidade no cadastro."
41 = "Cópia de cada mensagem para auditoria: o fluxo principal não muda."
```

```csharp name=fronteira.cs
using System.Globalization;

var cadastro = new Dictionary<string, string>
{
    ["C-42"] = "Recife",
    ["C-7"] = "Natal",
};
List<string> auditoria = [];
var brasil = CultureInfo.GetCultureInfo("pt-BR");

// adaptador: o arquivo que o ERP deixou
var arquivo = """
    NF-881;C-42;150,00
    NF-882;C-7;89,90
    NF-883;C-99;42,00
    """;
// splitter: uma mensagem por linha
foreach (var linha in arquivo.Split('\n'))
{
    auditoria.Add(linha); // wire tap
    var n = Enriquecer(Traduzir(linha));
    Console.WriteLine(n is null
        ? $"inválida: {linha}"
        : string.Create(CultureInfo.InvariantCulture,
            $"{n.Numero} {n.Valor} {n.Cidade}"));
}
Console.WriteLine($"auditoria: {auditoria.Count} mensagens");

// tradutor: formato do ERP -> canônico
NotaEmitida Traduzir(string l)
{
    var c = l.Split(';');
    return new(c[0], c[1], decimal.Parse(c[2], brasil), null);
}

// enriquecedor: completa com outra fonte
NotaEmitida? Enriquecer(NotaEmitida n) =>
    cadastro.TryGetValue(n.ClienteId, out var cidade)
        ? n with { Cidade = cidade }
        : null;

// o evento canônico, que os serviços conhecem
record NotaEmitida(string Numero,
    string ClienteId, decimal Valor, string? Cidade);
```

```output
NF-881 150.00 Recife
NF-882 89.90 Natal
inválida: NF-883;C-99;42,00
auditoria: 3 mensagens
```

```notes
20 = "Uma cópia de cada mensagem para auditoria: o fluxo principal não muda."
33 = "Dinheiro nunca em double: `decimal` guarda 89,90 exato."
38 = "A linha do ERP só traz o id do cliente; o enriquecedor busca a cidade no cadastro."
```

```ruby name=fronteira.rb
require "bigdecimal"

# o evento canônico, que os serviços conhecem
NotaFiscalEmitida = Data.define(:numero, :cliente_id, :valor, :cidade)

class Fronteira
  CADASTRO = { "C-42" => "Recife", "C-7" => "Natal" }.freeze

  # tradutor: formato do ERP -> canônico
  def traduzir(linha)
    numero, cliente_id, texto = linha.split(";")
    valor = BigDecimal(texto.tr(",", "."))
    NotaFiscalEmitida.new(numero:, cliente_id:, valor:, cidade: nil)
  end

  # enriquecedor: completa com outra fonte
  def enriquecer(nota)
    cidade = CADASTRO[nota.cliente_id]
    cidade && nota.with(cidade:)
  end
end

# adaptador: o arquivo que o ERP deixou
arquivo = <<~CSV
  NF-881;C-42;150,00
  NF-882;C-7;89,90
  NF-883;C-99;42,00
CSV
fronteira = Fronteira.new
auditoria = []
# splitter: uma mensagem por linha
arquivo.each_line(chomp: true) do |linha|
  auditoria << linha # wire tap
  n = fronteira.enriquecer(fronteira.traduzir(linha))
  puts(if n
         "#{n.numero} #{format("%.2f", n.valor)} #{n.cidade}"
       else
         "inválida: #{linha}"
       end)
end
puts "auditoria: #{auditoria.size} mensagens"
```

```output
NF-881 150.00 Recife
NF-882 89.90 Natal
inválida: NF-883;C-99;42,00
auditoria: 3 mensagens
```

```notes
12 = "Dinheiro nunca em Float: `BigDecimal` guarda 89,90 exato."
18 = "O ERP só manda o id; a cidade vem do cadastro."
33 = "Cópia de cada mensagem para auditoria: o fluxo principal não muda."
```

```panel
kind = "table"
track = "java"
title = "Onde o fluxo roda"
header = ["Opção", "Ponto forte", "Cuidado"]
rows = [
  ["Spring Integration", "natural no Spring Boot", "agregador pede store compartilhado"],
  ["Apache Camel", "maior catálogo de componentes", "mais uma abstração para o time"],
  ["`@KafkaListener` direto", "sem framework", "você reimplementa correlação, timeout e deduplicação"],
  ["ESB (Enterprise Service Bus, Barramento de Serviços Corporativo)", "conectores prontos, time central", "time vira gargalo e esconde regra de negócio"],
]
```

# Mais fundo: resposta síncrona sobre fila

- Request-reply sobre mensageria usa dois cabeçalhos, endereço de resposta e correlação; quem pede guarda um futuro pendente e desiste no timeout.
- No RabbitMQ o direct reply-to volta à instância certa; no Kafka o consumer group espalha as respostas, e é preciso group id, tópico ou partição por instância.
- Timeout não desfaz o trabalho remoto: chave de idempotência, resultado registrado do lado de lá e resposta tardia que atualiza o estado.
- Payload grande vai por claim check: o objeto no armazenamento, a mensagem só com a referência.

## ideia.md

```md
# Resposta síncrona sobre fila
Sua API (Application Programming Interface, Interface de Programação de Aplicações) REST (Representational State Transfer, Transferência de Estado Representacional) responde na hora, mas o crédito legado só aceita pedidos numa fila.
- O pedido leva dois cabeçalhos: **endereço de resposta** (replyTo) e **correlação**.
- Quem responde copia a correlação e publica no endereço.
- Quem pede guarda um **futuro pendente** por correlação: completa o certo ou desiste no timeout.
- No Spring: `RabbitTemplate.sendAndReceive` e `ReplyingKafkaTemplate`, ambos com 5 s de timeout padrão. O do Rabbit devolve null.
```

```panel
kind = "flow"
title = "Ida e volta"
steps = [
  "API",
  "fila do crédito",
  "crédito",
  "fila de resposta",
  "API",
]
```

## RequestReply.java

```java
import java.util.*;
import java.util.concurrent.*;

public class RequestReply {
    static Map<String, CompletableFuture<String>>
        pendentes = new ConcurrentHashMap<>();
    static int agora; // relógio lógico, em s

    // o pedido sai com replyTo e correlationId
    static void pedir(String corr) {
        var f = new CompletableFuture<String>();
        f.whenComplete((r, e) -> log(corr
            + (e == null ? " " + r + ": cliente ok"
                         : ": cliente recebe erro")));
        pendentes.put(corr, f);
    }

    // chega na fila de resposta, com a correlação
    static void responder(String corr, String r) {
        var f = pendentes.remove(corr);
        if (f != null) f.complete(r);
        else log(corr + " " + r
            + " chegou tarde: descartada");
    }

    static void expirar(String corr) {
        var f = pendentes.remove(corr);
        if (f != null) f.completeExceptionally(
            new TimeoutException());
    }

    public static void main(String[] a) {
        pedir("C-1");
        pedir("C-2");
        agora = 2; responder("C-1", "APROVADO");
        agora = 5; expirar("C-2"); // prazo de 5 s
        agora = 7; responder("C-2", "APROVADO");
        log("mas o crédito de C-2 foi aprovado");
    }

    static void log(String s) {
        System.out.println("[" + agora + " s] " + s);
    }
}
```

```output
[2 s] C-1 APROVADO: cliente ok
[5 s] C-2: cliente recebe erro
[7 s] C-2 APROVADO chegou tarde: descartada
[7 s] mas o crédito de C-2 foi aprovado
```

```notes
20 = "`null` = ninguém mais espera esta correlação."
36 = "O erro para o cliente não cancela nada no crédito."
37 = "A resposta tardia ainda vale: grave-a no estado do pedido. Com chave de idempotência, quem repete recebe a decisão já tomada."
```

```kotlin name=request_reply.kt
import java.util.concurrent.CompletableFuture
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.TimeoutException

val pendentes =
    ConcurrentHashMap<String, CompletableFuture<String>>()
var agora = 0 // relógio lógico, em s

// o pedido sai com replyTo e correlationId
fun pedir(corr: String) {
    val f = CompletableFuture<String>()
    f.whenComplete { r, e ->
        log(corr + if (e == null) " $r: cliente ok"
            else ": cliente recebe erro")
    }
    pendentes[corr] = f
}

// chega na fila de resposta, com a correlação
fun responder(corr: String, r: String) {
    val f = pendentes.remove(corr)
    if (f != null) f.complete(r)
    else log("$corr $r chegou tarde: descartada")
}

fun expirar(corr: String) {
    pendentes.remove(corr)
        ?.completeExceptionally(TimeoutException())
}

fun log(s: String) = println("[$agora s] $s")

fun main() {
    pedir("C-1")
    pedir("C-2")
    agora = 2; responder("C-1", "APROVADO")
    agora = 5; expirar("C-2") // prazo de 5 s
    agora = 7; responder("C-2", "APROVADO")
    log("mas o crédito de C-2 foi aprovado")
}
```

```output
[2 s] C-1 APROVADO: cliente ok
[5 s] C-2: cliente recebe erro
[7 s] C-2 APROVADO chegou tarde: descartada
[7 s] mas o crédito de C-2 foi aprovado
```

```notes
21 = "`null` = ninguém mais espera esta correlação."
37 = "O erro para o cliente não cancela nada no crédito."
38 = "A resposta tardia ainda vale: grave-a no estado do pedido. Com chave de idempotência, quem repete recebe a decisão já tomada."
```

```python name=pedido_resposta.py
from concurrent.futures import Future

pendentes = {}
agora = 0  # relógio lógico, em s


def log(s):
    print(f"[{agora} s] {s}")


# o pedido sai com replyTo e correlationId
def pedir(corr):
    resposta = Future()

    def concluir(f):
        if f.exception() is None:
            log(f"{corr} {f.result()}: cliente ok")
        else:
            log(f"{corr}: cliente recebe erro")

    resposta.add_done_callback(concluir)
    pendentes[corr] = resposta


# chega na fila de resposta, com a correlação
def responder(corr, r):
    f = pendentes.pop(corr, None)
    if f is not None:
        f.set_result(r)
    else:
        log(f"{corr} {r} chegou tarde: descartada")


def expirar(corr):
    f = pendentes.pop(corr, None)
    if f is not None:
        f.set_exception(TimeoutError())


pedir("C-1")
pedir("C-2")
agora = 2
responder("C-1", "APROVADO")
agora = 5
expirar("C-2")  # prazo de 5 s
agora = 7
responder("C-2", "APROVADO")
log("mas o crédito de C-2 foi aprovado")
```

```output
[2 s] C-1 APROVADO: cliente ok
[5 s] C-2: cliente recebe erro
[7 s] C-2 APROVADO chegou tarde: descartada
[7 s] mas o crédito de C-2 foi aprovado
```

```notes
27 = "`None` = ninguém mais espera esta correlação."
31 = "A resposta tardia ainda vale: grave-a no estado do pedido. Com chave de idempotência, quem repete recebe a decisão já tomada."
37 = "O erro para o cliente não cancela nada no crédito."
```

```typescript name=pedido-resposta.ts
const pendentes = new Map<string, PromiseWithResolvers<string>>();
let agora = 0; // relógio lógico, em s

// o pedido sai com replyTo e correlationId
function pedir(corr: string): Promise<void> {
  const resposta = Promise.withResolvers<string>();
  pendentes.set(corr, resposta);
  return resposta.promise.then(
    (r) => log(`${corr} ${r}: cliente ok`),
    () => log(`${corr}: cliente recebe erro`),
  );
}

function retirar(corr: string) {
  const resposta = pendentes.get(corr);
  pendentes.delete(corr);
  return resposta;
}

// chega na fila de resposta, com a correlação
function responder(corr: string, r: string) {
  const resposta = retirar(corr);
  if (resposta) resposta.resolve(r);
  else log(`${corr} ${r} chegou tarde: descartada`);
}

function expirar(corr: string) {
  retirar(corr)?.reject(new Error("timeout"));
}

function log(s: string) {
  console.log(`[${agora} s] ${s}`);
}

const c1 = pedir("C-1");
const c2 = pedir("C-2");
agora = 2; responder("C-1", "APROVADO");
await c1;
agora = 5; expirar("C-2"); // prazo de 5 s
await c2;
agora = 7; responder("C-2", "APROVADO");
log("mas o crédito de C-2 foi aprovado");
```

```output
[2 s] C-1 APROVADO: cliente ok
[5 s] C-2: cliente recebe erro
[7 s] C-2 APROVADO chegou tarde: descartada
[7 s] mas o crédito de C-2 foi aprovado
```

```notes
15 = "`undefined` = ninguém mais espera esta correlação."
39 = "O erro para o cliente não cancela nada no crédito."
41 = "A resposta tardia ainda vale: grave-a no estado do pedido. Com chave de idempotência, quem repete recebe a decisão já tomada."
```

```go name=pedido_resposta.go
package main

import (
	"fmt"
	"sync"
)

var (
	mu        sync.Mutex
	pendentes = map[string]chan string{}
	agora     int // relógio lógico, em s
)

// o pedido sai com replyTo e correlationId
func pedir(corr string) <-chan string {
	ch := make(chan string, 1)
	mu.Lock()
	defer mu.Unlock()
	pendentes[corr] = ch
	return ch
}

// tira a entrada: só um lado fica com ela
func retirar(corr string) (chan string, bool) {
	mu.Lock()
	defer mu.Unlock()
	ch, ok := pendentes[corr]
	delete(pendentes, corr)
	return ch, ok
}

// chega na fila de resposta, com a correlação
func responder(corr, resposta string) {
	ch, ok := retirar(corr)
	if !ok {
		log(corr + " " + resposta + " chegou tarde: descartada")
		return
	}
	ch <- resposta
}

func expirar(corr string) {
	if ch, ok := retirar(corr); ok {
		close(ch)
	}
}

// o que vê o cliente que espera no canal
func cliente(corr string, ch <-chan string) {
	if resposta, ok := <-ch; ok {
		log(corr + " " + resposta + ": cliente ok")
	} else {
		log(corr + ": cliente recebe erro")
	}
}

func log(s string) { fmt.Printf("[%d s] %s\n", agora, s) }

func main() {
	c1 := pedir("C-1")
	c2 := pedir("C-2")
	agora = 2
	responder("C-1", "APROVADO")
	cliente("C-1", c1)
	agora = 5
	expirar("C-2") // prazo de 5 s
	cliente("C-2", c2)
	agora = 7
	responder("C-2", "APROVADO")
	log("mas o crédito de C-2 foi aprovado")
}
```

```output
[2 s] C-1 APROVADO: cliente ok
[5 s] C-2: cliente recebe erro
[7 s] C-2 APROVADO chegou tarde: descartada
[7 s] mas o crédito de C-2 foi aprovado
```

```notes
35 = "`ok` falso = ninguém mais espera esta correlação."
44 = "O erro para o cliente não cancela nada no crédito."
69 = "A resposta tardia ainda vale: grave-a no estado do pedido. Com chave de idempotência, quem repete recebe a decisão já tomada."
```

```csharp name=pedido_resposta.cs
using System.Collections.Concurrent;

var pendentes = new ConcurrentDictionary<string, TaskCompletionSource<string>>();
var agora = 0; // relógio lógico, em s

var c1 = Pedir("C-1");
var c2 = Pedir("C-2");
agora = 2; Responder("C-1", "APROVADO"); await c1;
agora = 5; Expirar("C-2"); await c2; // prazo de 5 s
agora = 7; Responder("C-2", "APROVADO");
Log("mas o crédito de C-2 foi aprovado");

// o pedido sai com replyTo e correlationId
async Task Pedir(string corr)
{
    var resposta = new TaskCompletionSource<string>();
    pendentes[corr] = resposta;
    try
    {
        Log($"{corr} {await resposta.Task}: cliente ok");
    }
    catch (TimeoutException)
    {
        Log($"{corr}: cliente recebe erro");
    }
}

// chega na fila de resposta, com a correlação
void Responder(string corr, string r)
{
    if (pendentes.TryRemove(corr, out var resposta))
    {
        resposta.SetResult(r);
    }
    else
    {
        Log($"{corr} {r} chegou tarde: descartada");
    }
}

void Expirar(string corr)
{
    if (pendentes.TryRemove(corr, out var resposta))
    {
        resposta.SetException(new TimeoutException());
    }
}

void Log(string s) => Console.WriteLine($"[{agora} s] {s}");
```

```output
[2 s] C-1 APROVADO: cliente ok
[5 s] C-2: cliente recebe erro
[7 s] C-2 APROVADO chegou tarde: descartada
[7 s] mas o crédito de C-2 foi aprovado
```

```notes
31 = "`TryRemove` false = ninguém mais espera essa correlação."
37 = "A resposta tardia ainda vale: grave no estado do pedido. Com chave de idempotência, quem tentar de novo recebe a decisão já tomada."
45 = "O erro para o cliente não cancela nada no sistema de crédito."
```

```ruby name=pedido_resposta.rb
class RequestReply
  attr_writer :agora

  def initialize
    @pendentes = {}
    @agora = 0 # relógio lógico, em s
  end

  # o pedido sai com replyTo e correlationId
  def pedir(corr)
    respostas = @pendentes[corr] = Thread::Queue.new
    Thread.new do
      resultado = respostas.pop
      texto = resultado ? " #{resultado}: cliente ok" : ": cliente recebe erro"
      log("#{corr}#{texto}")
    end
  end

  # chega na fila de resposta, com a correlação
  def responder(corr, resultado)
    respostas = @pendentes.delete(corr)
    return respostas << resultado if respostas

    log "#{corr} #{resultado} chegou tarde: descartada"
  end

  def expirar(corr) = @pendentes.delete(corr)&.close

  def log(texto) = puts("[#{@agora} s] #{texto}")
end

canal = RequestReply.new
c1 = canal.pedir("C-1")
c2 = canal.pedir("C-2")
canal.agora = 2
canal.responder("C-1", "APROVADO")
c1.join
canal.agora = 5 # prazo de 5 s
canal.expirar("C-2")
c2.join
canal.agora = 7
canal.responder("C-2", "APROVADO")
canal.log("mas o crédito de C-2 foi aprovado")
```

```output
[2 s] C-1 APROVADO: cliente ok
[5 s] C-2: cliente recebe erro
[7 s] C-2 APROVADO chegou tarde: descartada
[7 s] mas o crédito de C-2 foi aprovado
```

```notes
21 = "`nil` = ninguém mais espera esta correlação."
24 = "A resposta tardia ainda vale: grave-a no estado do pedido. Com chave de idempotência, quem repete recebe a decisão já tomada."
27 = "O erro para o cliente não cancela nada no crédito."
```

```panel
kind = "text"
title = "Mensagem grande: claim check"
lines = [
  "O Kafka limita a mensagem em ~1 MB, no broker (`message.max.bytes`) e no produtor (`max.request.size`). Subir os dois pesa em memória e replicação.",
  "**Claim check**: o conteúdo vai para um armazenamento de objetos, como o **S3** (Simple Storage Service, Serviço Simples de Armazenamento), e a mensagem leva só bucket, chave, tamanho e hash.",
]
```

## incidente-reply.log

{{quiz:c4-incident-1}}
