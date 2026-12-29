+++
title = "Granularidade de serviços e dados"
npc = "Padeiro Olegário Fatia"
hello = [
  "Um pão fatiado fino demais esfarela. Grosso demais, ninguém come.",
  "Diga o que cada fatia precisa fazer, e a gente acha onde vai a faca.",
]
after = "Corte onde as forças mandarem, e mantenha junto o que tem de ficar inteiro."

[techniques.weigh-split-and-merge]
name = "Pesar dividir contra juntar"
desc = "Liste as forças para dividir e as forças para manter junto, e corte só onde as primeiras pesam mais que as segundas."

[techniques.reuse-by-change-rate]
name = "Reuso pela taxa de mudança"
desc = "Escolha cópia, biblioteca, serviço compartilhado ou sidecar pela frequência com que o código muda e por ele ser de domínio ou operacional."

[techniques.one-owner-per-table]
name = "Um dono por tabela"
desc = "Toda tabela tem um serviço que escreve; um segundo escritor se resolve dividindo a tabela, delegando ou fundindo os serviços."

[techniques.copy-with-a-budget]
name = "Cópia leva orçamento de defasagem"
desc = "Copie dados só de um dono nomeado, por eventos, e anote quão velha a cópia pode ficar."

[techniques.read-only-what-you-use]
name = "Leia só o que usa"
desc = "O consumidor pega os campos de que precisa e ignora o resto, para o provedor poder adicionar campos com segurança."

[[further_reading]]
title = "Software Architecture: The Hard Parts"
author = "Neal Ford, Mark Richards, Pramod Sadalage e Zhamak Dehghani"
chapter = "os capítulos sobre granularidade de serviços, propriedade de dados e acesso distribuído a dados"
+++

# Quando dividir, quando juntar

- Granularidade é o tamanho de um serviço. Grande demais atrapalha mudança e escala; pequeno demais atrapalha as chamadas entre serviços.
- Desintegradores empurram para dividir. Integradores empurram para manter junto. Pese os dois, nunca só um.
- Anote a decisão com as forças que venceram.

## idea.md

```md
# Quando dividir, quando juntar
- **Granularidade** é o quanto um serviço faz. Não há tamanho certo, só um compromisso para cada parte.
- **Desintegradores** são motivos para dividir:
  - **Escopo**: o serviço faz vários trabalhos sem relação.
  - **Volatilidade do código**: uma parte muda toda semana, o resto uma vez por ano.
  - **Escalabilidade**: as partes pedem capacidades muito diferentes.
  - **Tolerância a falhas**: a queda de uma parte não pode parar as outras.
  - **Segurança**: uma parte trata dados que pedem acesso mais restrito.
- **Integradores** são motivos para juntar:
  - **Transação compartilhada**: as partes precisam confirmar ou falhar juntas.
  - **Fluxo**: as partes chamam uma à outra em quase toda requisição.
  - **Código compartilhado** que muda muito.
  - **Relações entre dados**: as partes leem as mesmas tabelas juntas.
- Cada divisão compra independência e cobra chamadas de rede. Conte os dois lados.
- Exemplo: numa loja, a busca recebe 2000 requisições por segundo e a edição de preço acontece 3 vezes por hora. A escalabilidade diz para separar.
```

```panel
kind = "table"
title = "As forças"
header = ["Força", "Aponta para", "Pergunte"]
rows = [
  ["escalabilidade", "dividir", "uma parte precisa de muito mais capacidade?"],
  ["volatilidade do código", "dividir", "uma parte sai toda semana sozinha?"],
  ["transação compartilhada", "juntar", "as partes precisam confirmar juntas?"],
  ["fluxo", "juntar", "elas chamam uma à outra sempre?"],
]
```

## trap-split.txt

{{quiz:c1-trap-1}}

# Reuso: cópia, biblioteca, serviço, sidecar

- Código compartilhado é um compromisso, não um pecado. Cada jeito de compartilhar muda o custo de lugar.
- Quatro jeitos: cópia, biblioteca compartilhada, serviço compartilhado, sidecar.
- Escolha pela frequência com que o código muda e por ele ser de domínio ou operacional.

## idea.md

```md
# Reuso: cópia, biblioteca, serviço, sidecar
- **Cópia**: cada serviço tem a sua versão. Sem release compartilhado, mas um bug é corrigido em cada cópia. Serve para código pequeno e estável.
- **Biblioteca compartilhada**: compilada em cada serviço, com versão. As chamadas são rápidas, mas toda mudança exige que cada usuário atualize, e versões velhas ficam por aí.
- **Serviço compartilhado**: um serviço em execução que os outros chamam. A mudança entra num lugar só e chega a todos de uma vez. O preço é uma chamada de rede e um novo jeito de falhar.
- **Sidecar**: um processo auxiliar ao lado de cada serviço. Uma **malha de serviços** (service mesh) é um conjunto de sidecars gerido em conjunto. Serve para tracing, retries e mTLS, não para regra de negócio.
- Regra prática: preocupação operacional, sidecar. Código técnico estável, biblioteca. Regra de domínio volátil, um serviço.
- Um modelo de domínio dentro de uma biblioteca compartilhada amarra os releases de todos os serviços que a usam.
- Um formatador de datas muda uma vez em anos: biblioteca serve. Uma regra de desconto muda todo mês: não a espalhe.
```

```panel
kind = "table"
title = "Quatro jeitos de compartilhar"
header = ["Jeito", "A mudança chega", "Custo em execução"]
rows = [
  ["cópia", "a um serviço por vez", "nenhum"],
  ["biblioteca", "após cada atualização", "nenhum"],
  ["serviço compartilhado", "a todos de uma vez", "uma chamada, uma nova falha"],
  ["sidecar", "com a atualização da malha", "um salto no host"],
]
```

## incident-common.txt

{{quiz:c2-incident-1}}

# Quem é dono da tabela

- Uma tabela tem dono quando um serviço a escreve. Os outros leem pelo dono ou por uma cópia.
- Três casos: propriedade única, comum e conjunta.
- A propriedade conjunta tem três saídas: divisão de tabela, delegação, consolidação de serviços.

## idea.md

```md
# Quem é dono da tabela
- **Propriedade única**: um serviço escreve a tabela. O caso simples e seguro.
- **Propriedade comum**: muitos serviços escrevem a mesma tabela. Qualquer mudança exige todos. Entregue a tabela a um serviço que os outros chamam.
- **Propriedade conjunta**: dois serviços escrevem a mesma tabela, por exemplo, os dois atualizam o endereço do cliente.
- Três técnicas para a propriedade conjunta:
  - **Divisão de tabela**: corte a tabela por colunas em duas tabelas, uma por dono. Serve quando cada grupo de colunas já tem um dono natural.
  - **Delegação**: um serviço é dono da tabela e o outro pede a ele que escreva. Escolha o dono com as regras de negócio mais fortes. O outro paga uma chamada.
  - **Consolidação de serviços**: junte os dois serviços, e sobra um escritor. Serve quando eles também precisam de uma transação só.
- Quem delega ganha um caminho de falha: o dono pode estar fora do ar.
```

```panel
kind = "table"
title = "Saídas da propriedade conjunta"
header = ["Técnica", "O que muda", "Custo"]
rows = [
  ["divisão de tabela", "duas tabelas, um dono cada", "joins viram chamadas"],
  ["delegação", "um escritor, um chamador", "uma chamada por escrita"],
  ["consolidação", "um serviço maior", "menos independência"],
]
```

## trap-owners.txt

{{quiz:c3-trap-1}}

# Ler dados que não são seus

- Um serviço costuma precisar de dados que outro serviço possui. O dono continua sendo o único que escreve.
- Quatro jeitos: perguntar sempre, coluna replicada, cache replicado, domínio de dados.
- Toda cópia está velha em alguma medida. Anote essa medida.

## idea.md

```md
# Ler dados que não são seus
- **Perguntar sempre**: sempre fresco. Cada requisição paga uma chamada e falha quando o dono está fora do ar.
- **Coluna replicada**: copie uma coluna, como o nome do cliente, para a tabela do leitor. A leitura é local. Eventos mantêm a coluna em dia.
- **Cache replicado**: cada instância guarda uma cópia em memória, carregada do dono e atualizada por eventos. Rápido, mas as instâncias podem divergir por um tempo e a partida a frio não tem nada.
- **Domínio de dados**: poucos serviços muito ligados dividem um esquema, e cada tabela ainda é escrita por um deles. O acoplamento fica dentro do grupo.
- Uma cópia precisa de um **orçamento de defasagem**: quão velha ela pode ficar antes de contar como bug.
- Eventos podem chegar fora de ordem. Guarde uma versão e ignore o que for mais velho que o que você tem.
```

```panel
kind = "table"
title = "Onde os dados moram"
header = ["Opção", "Fresco", "Leitor falha com o dono fora"]
rows = [
  ["perguntar sempre", "sim", "sim"],
  ["coluna replicada", "um pouco atrasado", "não"],
  ["cache replicado", "um pouco atrasado", "não"],
  ["domínio de dados", "mesmo esquema", "não"],
]
```

## PriceCache.java

```java
import java.util.*;

public class PriceCache {
    record Event(String sku, int cents, int version) {}

    // dono: o único que escreve preços
    static class Catalog {
        private final Map<String, Integer> prices = new HashMap<>();
        private final List<Event> outbox = new ArrayList<>();
        private int version = 0;

        void setPrice(String sku, int cents) {
            prices.put(sku, cents);
            outbox.add(new Event(sku, cents, ++version));
        }

        List<Event> drain() {
            List<Event> out = new ArrayList<>(outbox);
            outbox.clear();
            return out;
        }
    }

    // leitor: cópia local, mudada só por eventos
    static class CartCache {
        private final Map<String, Integer> copy = new HashMap<>();
        private final Map<String, Integer> seen = new HashMap<>();

        void apply(Event e) {
            if (e.version() <= seen.getOrDefault(e.sku(), 0)) return;
            seen.put(e.sku(), e.version());
            copy.put(e.sku(), e.cents());
        }

        String price(String sku) {
            Integer cents = copy.get(sku);
            return cents == null ? "unknown" : cents + " cents";
        }
    }

    public static void main(String[] args) {
        Catalog catalog = new Catalog();
        CartCache cache = new CartCache();
        catalog.setPrice("tea", 400);
        for (Event e : catalog.drain()) cache.apply(e);
        System.out.println("after sync: " + cache.price("tea"));
        catalog.setPrice("tea", 450);
        System.out.println("event not delivered: " + cache.price("tea"));
        catalog.setPrice("tea", 500);
        List<Event> late = new ArrayList<>(catalog.drain());
        Collections.reverse(late);
        for (Event e : late) cache.apply(e);
        System.out.println("reversed delivery: " + cache.price("tea"));
        System.out.println("jam: " + cache.price("jam"));
    }
}
```

```output
after sync: 400 cents
event not delivered: 400 cents
reversed delivery: 500 cents
jam: unknown
```

```notes
30 = "A cópia ignora qualquer evento que não seja mais novo que a versão que ela já tem."
48 = "O dono mudou o preço, mas o evento não chegou: a cópia está velha, e isso é o orçamento em ação."
53 = "Eventos entregues na ordem inversa ainda terminam no preço mais novo."
```

```go name=cache_de_preco.go
package main

import (
	"fmt"
	"slices"
)

type Evento struct {
	SKU      string
	Centavos int
	Versao   int
}

// dono: o único que escreve preços
type Catalogo struct {
	precos    map[string]int
	pendentes []Evento
	versao    int
}

func (c *Catalogo) DefinirPreco(sku string, centavos int) {
	c.precos[sku] = centavos
	c.versao++
	c.pendentes = append(c.pendentes, Evento{sku, centavos, c.versao})
}

func (c *Catalogo) Esvaziar() []Evento {
	saida := c.pendentes
	c.pendentes = nil
	return saida
}

// leitor: cópia local, mudada só por eventos
type CopiaCarrinho struct {
	copia  map[string]int
	vistos map[string]int
}

func (c *CopiaCarrinho) Aplicar(e Evento) {
	if e.Versao <= c.vistos[e.SKU] {
		return
	}
	c.vistos[e.SKU] = e.Versao
	c.copia[e.SKU] = e.Centavos
}

func (c *CopiaCarrinho) Preco(sku string) string {
	centavos, ok := c.copia[sku]
	if !ok {
		return "desconhecido"
	}
	return fmt.Sprintf("%d centavos", centavos)
}

func main() {
	catalogo := Catalogo{precos: map[string]int{}}
	copia := CopiaCarrinho{copia: map[string]int{}, vistos: map[string]int{}}
	catalogo.DefinirPreco("chá", 400)
	for _, e := range catalogo.Esvaziar() {
		copia.Aplicar(e)
	}
	fmt.Println("depois de sincronizar:", copia.Preco("chá"))
	catalogo.DefinirPreco("chá", 450)
	fmt.Println("evento não entregue:", copia.Preco("chá"))
	catalogo.DefinirPreco("chá", 500)
	atrasados := catalogo.Esvaziar()
	slices.Reverse(atrasados)
	for _, e := range atrasados {
		copia.Aplicar(e)
	}
	fmt.Println("entrega invertida:", copia.Preco("chá"))
	fmt.Println("geleia:", copia.Preco("geleia"))
}
```

```output
depois de sincronizar: 400 centavos
evento não entregue: 400 centavos
entrega invertida: 500 centavos
geleia: desconhecido
```

```notes
40 = "A cópia ignora qualquer evento que não seja mais novo que a versão que ela já tem."
63 = "O dono mudou o preço, mas o evento não chegou: a cópia está velha, e isso é o orçamento em ação."
67 = "Eventos entregues na ordem inversa ainda terminam no preço mais novo."
```

```python name=cache_de_preco.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Evento:
    sku: str
    centavos: int
    versao: int


# dono: o único que escreve preços
class Catalogo:
    def __init__(self) -> None:
        self.precos: dict[str, int] = {}
        self.pendentes: list[Evento] = []
        self.versao = 0

    def definir_preco(self, sku: str, centavos: int) -> None:
        self.precos[sku] = centavos
        self.versao += 1
        self.pendentes.append(Evento(sku, centavos, self.versao))

    def esvaziar(self) -> list[Evento]:
        saida, self.pendentes = self.pendentes, []
        return saida


# leitor: cópia local, mudada só por eventos
class CopiaCarrinho:
    def __init__(self) -> None:
        self.copia: dict[str, int] = {}
        self.vistos: dict[str, int] = {}

    def aplicar(self, evento: Evento) -> None:
        if evento.versao <= self.vistos.get(evento.sku, 0):
            return
        self.vistos[evento.sku] = evento.versao
        self.copia[evento.sku] = evento.centavos

    def preco(self, sku: str) -> str:
        centavos = self.copia.get(sku)
        return "desconhecido" if centavos is None else f"{centavos} centavos"


catalogo = Catalogo()
copia = CopiaCarrinho()
catalogo.definir_preco("chá", 400)
for evento in catalogo.esvaziar():
    copia.aplicar(evento)
print(f"depois do envio: {copia.preco('chá')}")
catalogo.definir_preco("chá", 450)
print(f"evento não entregue: {copia.preco('chá')}")
catalogo.definir_preco("chá", 500)
for evento in reversed(catalogo.esvaziar()):
    copia.aplicar(evento)
print(f"entrega invertida: {copia.preco('chá')}")
print(f"geleia: {copia.preco('geleia')}")
```

```output
depois do envio: 400 centavos
evento não entregue: 400 centavos
entrega invertida: 500 centavos
geleia: desconhecido
```

```notes
35 = "A cópia ignora qualquer evento que não seja mais novo que a versão que ela já tem."
51 = "O dono mudou o preço, mas o evento não chegou: a cópia está velha, e isso é o orçamento em ação."
54 = "Eventos entregues na ordem inversa ainda terminam no preço mais novo."
```

```typescript name=cache-de-preco.ts
type Evento = { sku: string; centavos: number; versao: number };

// dono: o único que escreve preços
function criarCatalogo() {
  const precos = new Map<string, number>();
  let pendentes: Evento[] = [];
  let versao = 0;
  return {
    definirPreco(sku: string, centavos: number): void {
      precos.set(sku, centavos);
      versao += 1;
      pendentes.push({ sku, centavos, versao });
    },
    esvaziar(): Evento[] {
      const saida = pendentes;
      pendentes = [];
      return saida;
    },
  };
}

// leitor: cópia local, mudada só por eventos
function criarCopiaCarrinho() {
  const copia = new Map<string, number>();
  const vistos = new Map<string, number>();
  return {
    aplicar({ sku, centavos, versao }: Evento): void {
      if (versao <= (vistos.get(sku) ?? 0)) return;
      vistos.set(sku, versao);
      copia.set(sku, centavos);
    },
    preco(sku: string): string {
      const centavos = copia.get(sku);
      return centavos === undefined ? "desconhecido" : `${centavos} centavos`;
    },
  };
}

const catalogo = criarCatalogo();
const copia = criarCopiaCarrinho();
catalogo.definirPreco("chá", 400);
for (const evento of catalogo.esvaziar()) copia.aplicar(evento);
console.log(`depois do envio: ${copia.preco("chá")}`);
catalogo.definirPreco("chá", 450);
console.log(`evento não entregue: ${copia.preco("chá")}`);
catalogo.definirPreco("chá", 500);
for (const evento of catalogo.esvaziar().reverse()) copia.aplicar(evento);
console.log(`entrega invertida: ${copia.preco("chá")}`);
console.log(`geleia: ${copia.preco("geleia")}`);
```

```output
depois do envio: 400 centavos
evento não entregue: 400 centavos
entrega invertida: 500 centavos
geleia: desconhecido
```

```notes
28 = "A cópia ignora qualquer evento que não seja mais novo que a versão que ela já tem."
45 = "O dono mudou o preço, mas o evento não chegou: a cópia está velha, e isso é o orçamento em ação."
47 = "Eventos entregues na ordem inversa ainda terminam no preço mais novo."
```

```kotlin name=cache_de_precos.kt
data class Evento(val sku: String, val centavos: Int, val versao: Int)

// dono: o único que escreve preços
class Catalogo {
    private val precos = mutableMapOf<String, Int>()
    private val pendentes = mutableListOf<Evento>()
    private var versao = 0

    fun definirPreco(sku: String, centavos: Int) {
        precos[sku] = centavos
        pendentes.add(Evento(sku, centavos, ++versao))
    }

    fun esvaziar(): List<Evento> {
        val saida = pendentes.toList()
        pendentes.clear()
        return saida
    }
}

// leitor: cópia local, mudada só por eventos
class CopiaCarrinho {
    private val copia = mutableMapOf<String, Int>()
    private val vistos = mutableMapOf<String, Int>()

    fun aplicar(e: Evento) {
        if (e.versao <= (vistos[e.sku] ?: 0)) return
        vistos[e.sku] = e.versao
        copia[e.sku] = e.centavos
    }

    fun preco(sku: String): String =
        copia[sku]?.let { "$it centavos" } ?: "desconhecido"
}

fun main() {
    val catalogo = Catalogo()
    val copia = CopiaCarrinho()
    catalogo.definirPreco("chá", 400)
    for (e in catalogo.esvaziar()) copia.aplicar(e)
    println("depois de sincronizar: ${copia.preco("chá")}")
    catalogo.definirPreco("chá", 450)
    println("evento não entregue: ${copia.preco("chá")}")
    catalogo.definirPreco("chá", 500)
    val atrasados = catalogo.esvaziar().reversed()
    for (e in atrasados) copia.aplicar(e)
    println("entrega invertida: ${copia.preco("chá")}")
    println("geleia: ${copia.preco("geleia")}")
}
```

```output
depois de sincronizar: 400 centavos
evento não entregue: 400 centavos
entrega invertida: 500 centavos
geleia: desconhecido
```

```notes
27 = "A cópia ignora todo evento que não seja mais novo que a versão que ela já tem."
43 = "O dono mudou o preço, mas o evento não chegou: a cópia está velha, e é o orçamento em ação."
45 = "Eventos entregues em ordem inversa ainda terminam no preço mais novo."
```

```csharp name=cache_de_preco.cs
var catalogo = new Catalogo();
var copia = new CopiaCarrinho();
catalogo.DefinirPreco("chá", 400);
foreach (var e in catalogo.Esvaziar()) copia.Aplicar(e);
Console.WriteLine($"depois de sincronizar: {copia.Preco("chá")}");
catalogo.DefinirPreco("chá", 450);
Console.WriteLine($"evento não entregue: {copia.Preco("chá")}");
catalogo.DefinirPreco("chá", 500);
var atrasados = catalogo.Esvaziar();
atrasados.Reverse();
foreach (var e in atrasados) copia.Aplicar(e);
Console.WriteLine($"entrega invertida: {copia.Preco("chá")}");
Console.WriteLine($"geleia: {copia.Preco("geleia")}");

record Evento(string Sku, int Centavos, int Versao);

// dono: o único que escreve preços
class Catalogo
{
    private readonly Dictionary<string, int> _precos = [];
    private readonly List<Evento> _pendentes = [];
    private int _versao;

    public void DefinirPreco(string sku, int centavos)
    {
        _precos[sku] = centavos;
        _pendentes.Add(new Evento(sku, centavos, ++_versao));
    }

    public List<Evento> Esvaziar()
    {
        List<Evento> saida = [.. _pendentes];
        _pendentes.Clear();
        return saida;
    }
}

// leitor: cópia local, mudada só por eventos
class CopiaCarrinho
{
    private readonly Dictionary<string, int> _copia = [];
    private readonly Dictionary<string, int> _vistos = [];

    public void Aplicar(Evento e)
    {
        if (e.Versao <= _vistos.GetValueOrDefault(e.Sku)) return;
        _vistos[e.Sku] = e.Versao;
        _copia[e.Sku] = e.Centavos;
    }

    public string Preco(string sku) =>
        _copia.TryGetValue(sku, out var c) ? $"{c} centavos" : "desconhecido";
}
```

```output
depois de sincronizar: 400 centavos
evento não entregue: 400 centavos
entrega invertida: 500 centavos
geleia: desconhecido
```

```notes
7 = "O dono mudou o preço, mas o evento não chegou: a cópia está velha, e isso é o orçamento em ação."
12 = "Eventos entregues na ordem inversa ainda terminam no preço mais novo."
46 = "A cópia ignora qualquer evento que não seja mais novo que a versão que ela já tem."
```

## incident-stale.txt

{{quiz:c4-incident-1}}

# Contratos entre serviços

- Contrato é o que um serviço promete a quem o chama: campos, significado, erros e tempo.
- Contratos estritos pegam mudanças cedo, mas quebram fácil. Os frouxos sobrevivem à mudança, mas escondem erros.
- Um leitor tolerante pega o que precisa e ignora o resto.

## idea.md

```md
# Contratos entre serviços
- Um **contrato** é a promessa entre um provedor e seus consumidores: os campos, o que significam e quando aparecem.
- Um contrato **estrito** tipa cada campo e rejeita os desconhecidos. Os erros aparecem cedo, e qualquer acréscimo quebra os leitores.
- Um contrato **frouxo** é um conjunto de pares nome-valor. Ele dobra, mas os erros aparecem em execução e o significado mora em documentos.
- Um **leitor tolerante** pega os campos de que precisa e ignora o resto, e o provedor pode adicionar campos sem quebrá-lo.
- Um **contrato dirigido pelo consumidor**: cada consumidor anota o que usa, e o provedor roda essas verificações antes de cada release.
- Mudança segura: adicionar um campo opcional. Mudança que quebra: remover ou renomear um campo, tornar um campo obrigatório ou mudar o que um valor significa.
- Mudar o significado mantém o esquema válido e ainda assim quebra os consumidores. Nenhum leitor tolerante percebe.
- **Versões coexistentes**: sirva o formato velho e o novo lado a lado até os consumidores migrarem, e marque uma data para aposentar o velho.
```

```panel
kind = "table"
title = "Segura ou quebra"
header = ["Mudança", "Resultado"]
rows = [
  ["adicionar campo opcional", "segura"],
  ["renomear um campo", "quebra"],
  ["tornar um campo obrigatório", "quebra"],
  ["mesmo campo, outra unidade", "quebra, e em silêncio"],
]
```

## TolerantReader.java

```java
import java.util.*;

public class TolerantReader {
    record Message(String id, int cents) {}

    // formato: pares chave=valor separados por ponto e vírgula
    static Map<String, String> fields(String wire) {
        Map<String, String> out = new LinkedHashMap<>();
        for (String pair : wire.split(";")) {
            String[] kv = pair.split("=", 2);
            out.put(kv[0], kv[1]);
        }
        return out;
    }

    // estrito: campo que não conhece é erro
    static Message strict(String wire) {
        Map<String, String> f = fields(wire);
        for (String key : f.keySet()) {
            if (!key.equals("id") && !key.equals("cents"))
                throw new IllegalArgumentException("unknown field " + key);
        }
        return new Message(f.get("id"), Integer.parseInt(f.get("cents")));
    }

    // tolerante: pega os campos de que precisa e ignora o resto
    static Message tolerant(String wire) {
        Map<String, String> f = fields(wire);
        return new Message(f.get("id"), Integer.parseInt(f.get("cents")));
    }

    public static void main(String[] args) {
        String[] wires = {"id=A1;cents=1250", "id=B2;cents=480;currency=EUR"};
        for (String wire : wires) {
            try {
                System.out.println("strict:   " + strict(wire));
            } catch (IllegalArgumentException e) {
                System.out.println("strict:   failed, " + e.getMessage());
            }
            System.out.println("tolerant: " + tolerant(wire));
        }
    }
}
```

```output
strict:   Message[id=A1, cents=1250]
tolerant: Message[id=A1, cents=1250]
strict:   failed, unknown field currency
tolerant: Message[id=B2, cents=480]
```

```notes
21 = "O leitor estrito falha com qualquer campo desconhecido."
27 = "O leitor tolerante nunca olha para as chaves de que não precisa."
```

```go name=leitor_tolerante.go
package main

import (
	"fmt"
	"maps"
	"slices"
	"strconv"
	"strings"
)

type Mensagem struct {
	ID       string
	Centavos int
}

// formato: pares chave=valor separados por ponto e vírgula
func campos(texto string) map[string]string {
	saida := map[string]string{}
	for par := range strings.SplitSeq(texto, ";") {
		chave, valor, _ := strings.Cut(par, "=")
		saida[chave] = valor
	}
	return saida
}

func montar(f map[string]string) (Mensagem, error) {
	centavos, err := strconv.Atoi(f["centavos"])
	return Mensagem{f["id"], centavos}, err
}

// estrito: campo que não conhece é erro
func estrito(texto string) (Mensagem, error) {
	f := campos(texto)
	for _, chave := range slices.Sorted(maps.Keys(f)) {
		if chave != "id" && chave != "centavos" {
			return Mensagem{}, fmt.Errorf("campo desconhecido %s", chave)
		}
	}
	return montar(f)
}

// tolerante: pega os campos de que precisa e ignora o resto
func tolerante(texto string) (Mensagem, error) {
	return montar(campos(texto))
}

func mostrar(nome string, m Mensagem, err error) {
	if err != nil {
		fmt.Println(nome, "falhou,", err)
		return
	}
	fmt.Printf("%s %+v\n", nome, m)
}

func main() {
	textos := []string{"id=A1;centavos=1250", "id=B2;centavos=480;moeda=EUR"}
	for _, texto := range textos {
		m, err := estrito(texto)
		mostrar("estrito:  ", m, err)
		m, err = tolerante(texto)
		mostrar("tolerante:", m, err)
	}
}
```

```output
estrito:   {ID:A1 Centavos:1250}
tolerante: {ID:A1 Centavos:1250}
estrito:   falhou, campo desconhecido moeda
tolerante: {ID:B2 Centavos:480}
```

```notes
35 = "O leitor estrito falha em qualquer campo desconhecido."
43 = "O leitor tolerante nunca olha as chaves de que não precisa."
```

```python name=leitor_tolerante.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Mensagem:
    codigo: str
    centavos: int


# formato: pares chave=valor separados por ponto e vírgula
def campos(texto: str) -> dict[str, str]:
    return dict(par.split("=", 1) for par in texto.split(";"))


# estrito: campo que não conhece é erro
def estrito(texto: str) -> Mensagem:
    dados = campos(texto)
    for chave in dados:
        if chave not in ("id", "cents"):
            raise ValueError(f"campo desconhecido {chave}")
    return Mensagem(dados["id"], int(dados["cents"]))


# tolerante: pega os campos de que precisa e ignora o resto
def tolerante(texto: str) -> Mensagem:
    dados = campos(texto)
    return Mensagem(dados["id"], int(dados["cents"]))


for texto in ["id=A1;cents=1250", "id=B2;cents=480;currency=EUR"]:
    try:
        print(f"estrito:   {estrito(texto)}")
    except ValueError as erro:
        print(f"estrito:   falhou, {erro}")
    print(f"tolerante: {tolerante(texto)}")
```

```output
estrito:   Mensagem(codigo='A1', centavos=1250)
tolerante: Mensagem(codigo='A1', centavos=1250)
estrito:   falhou, campo desconhecido currency
tolerante: Mensagem(codigo='B2', centavos=480)
```

```notes
20 = "O leitor estrito falha com qualquer campo desconhecido."
25 = "O leitor tolerante nunca olha para as chaves de que não precisa."
```

```typescript name=leitor-tolerante.ts
type Mensagem = { codigo: string; centavos: number };

// formato: pares chave=valor separados por ponto e vírgula
function campos(texto: string): Record<string, string> {
  return Object.fromEntries(texto.split(";").map((par) => par.split("=")));
}

// estrito: campo que não conhece é erro
function estrito(texto: string): Mensagem {
  const dados = campos(texto);
  for (const chave of Object.keys(dados)) {
    if (chave !== "id" && chave !== "cents") {
      throw new Error(`campo desconhecido ${chave}`);
    }
  }
  return { codigo: dados.id, centavos: Number(dados.cents) };
}

// tolerante: pega os campos de que precisa e ignora o resto
function tolerante(texto: string): Mensagem {
  const dados = campos(texto);
  return { codigo: dados.id, centavos: Number(dados.cents) };
}

for (const texto of ["id=A1;cents=1250", "id=B2;cents=480;currency=EUR"]) {
  try {
    console.log("estrito:  ", estrito(texto));
  } catch (erro) {
    if (!(erro instanceof Error)) throw erro;
    console.log(`estrito:   falhou, ${erro.message}`);
  }
  console.log("tolerante:", tolerante(texto));
}
```

```output
estrito:   { codigo: 'A1', centavos: 1250 }
tolerante: { codigo: 'A1', centavos: 1250 }
estrito:   falhou, campo desconhecido currency
tolerante: { codigo: 'B2', centavos: 480 }
```

```notes
12 = "O leitor estrito falha com qualquer campo desconhecido."
22 = "O leitor tolerante nunca olha para as chaves de que não precisa."
```

```kotlin name=leitor_tolerante.kt
data class Mensagem(val id: String, val centavos: Int)

// formato: pares chave=valor separados por ponto e vírgula
fun campos(texto: String): Map<String, String> =
    texto.split(";").associate { par ->
        val (chave, valor) = par.split("=", limit = 2)
        chave to valor
    }

// estrito: campo que não conhece é erro
fun estrito(texto: String): Mensagem {
    val f = campos(texto)
    for (chave in f.keys) {
        if (chave != "id" && chave != "centavos")
            throw IllegalArgumentException("campo desconhecido $chave")
    }
    return Mensagem(f.getValue("id"), f.getValue("centavos").toInt())
}

// tolerante: pega os campos de que precisa e ignora o resto
fun tolerante(texto: String): Mensagem {
    val f = campos(texto)
    return Mensagem(f.getValue("id"), f.getValue("centavos").toInt())
}

fun main() {
    val textos = listOf("id=A1;centavos=1250", "id=B2;centavos=480;moeda=EUR")
    for (texto in textos) {
        try {
            println("estrito:   ${estrito(texto)}")
        } catch (e: IllegalArgumentException) {
            println("estrito:   falhou, ${e.message}")
        }
        println("tolerante: ${tolerante(texto)}")
    }
}
```

```output
estrito:   Mensagem(id=A1, centavos=1250)
tolerante: Mensagem(id=A1, centavos=1250)
estrito:   falhou, campo desconhecido moeda
tolerante: Mensagem(id=B2, centavos=480)
```

```notes
14 = "O leitor estrito falha em qualquer campo desconhecido."
21 = "O leitor tolerante nem olha as chaves de que não precisa."
```

```csharp name=leitor_tolerante.cs
string[] mensagens =
    ["id=A1;centavos=1250", "id=B2;centavos=480;moeda=EUR"];
foreach (var texto in mensagens)
{
    try
    {
        Console.WriteLine($"estrito:    {Leitores.Estrito(texto)}");
    }
    catch (FormatException e)
    {
        Console.WriteLine($"estrito:    falhou, {e.Message}");
    }
    Console.WriteLine($"tolerante:  {Leitores.Tolerante(texto)}");
}

record Mensagem(string Id, int Centavos);

static class Leitores
{
    // formato: pares chave=valor separados por ponto e vírgula
    static Dictionary<string, string> Campos(string texto) =>
        texto.Split(';')
             .Select(par => par.Split('=', 2))
             .ToDictionary(kv => kv[0], kv => kv[1]);

    static Mensagem Montar(Dictionary<string, string> c) =>
        new(c["id"], int.Parse(c["centavos"]));

    // estrito: campo que não conhece é erro
    public static Mensagem Estrito(string texto)
    {
        var c = Campos(texto);
        foreach (var chave in c.Keys.Order(StringComparer.Ordinal))
        {
            if (chave is not ("id" or "centavos"))
                throw new FormatException($"campo desconhecido {chave}");
        }
        return Montar(c);
    }

    // tolerante: pega os campos de que precisa e ignora o resto
    public static Mensagem Tolerante(string texto) =>
        Montar(Campos(texto));
}
```

```output
estrito:    Mensagem { Id = A1, Centavos = 1250 }
tolerante:  Mensagem { Id = A1, Centavos = 1250 }
estrito:    falhou, campo desconhecido moeda
tolerante:  Mensagem { Id = B2, Centavos = 480 }
```

```notes
35 = "O leitor estrito falha com qualquer campo desconhecido."
42 = "O leitor tolerante nunca olha para as chaves de que não precisa."
```

## incident-unit.txt

{{quiz:c5-incident-1}}
