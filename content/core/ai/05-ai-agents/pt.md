+++
title = "Agentes, recuperação e os serviços ao redor"
npc = "Mestra Ariadne Fio"
hello = [
  "Cada fio desta tapeçaria é uma chamada. Solte um, e o pano inteiro se desfaz.",
  "Não proíbo o agente de vagar. Amarro um fio na cintura dele e conto quanto ele desenrola.",
]
after = "Um laço sem coleira é uma conta sem teto. Amarre o fio antes de soltar."

[techniques.run-budget]
name = "Orçamento da rodada inteira"
desc = "Passos, tokens ou custo, um prazo e chamadas repetidas são limitados para a rodada toda. Toda chamada conta, deu certo ou não, e a parada devolve uma resposta controlada."

[techniques.scoped-memory]
name = "Memória com dono e validade"
desc = "Cada nota leva o dono tirado da sessão e uma validade. A leitura filtra pelos dois, e o que volta é texto não confiável."

[techniques.rank-fusion]
name = "Fundir por posição"
desc = "A busca híbrida funde as listas pela posição, com 1 / (k + posição), porque as notas de dois motores não se comparam."

[techniques.scoped-semantic-cache]
name = "Cache semântico com chave delimitada"
desc = "Uma resposta em cache só é reaproveitada para o mesmo tenant e a mesma versão do prompt, acima de um limite calibrado e antes de expirar."

[techniques.trace-to-eval-case]
name = "Do trace ruim ao caso de avaliação"
desc = "Um trace com sinal ruim é triado e vira caso do golden set. A correção só sai se os casos antigos e os novos passam."
+++

# Um laço com coleira

- A rodada é planejar, agir, observar. O plano é texto; meu código decide o que roda.
- A reflexão confere um rascunho contra algo fora do modelo.
- Limito quatro eixos: passos, tokens ou custo, prazo e chamadas repetidas.

## ideia.md

```md
# Um laço com coleira
A rodada é **planejar, agir, observar**, de novo e de novo.
O plano é texto. Só vira ação quando o seu código executa uma tool.
**Reflexão**: o modelo revisa o rascunho contra algo que ele pode checar, como um schema ou um teste. Uma ou duas voltas.
O **orçamento da rodada** tem quatro eixos: passos, tokens ou custo, um **prazo** e **chamadas repetidas**.
O orçamento conta o que foi gasto, a chamada tendo dado certo ou não.
No limite, o serviço responde com o que tem, ou passa para uma pessoa.
```

```notes
4 = "Sem checagem externa, a segunda passada tende a concordar com a primeira."
5 = "Chamada idêntica, argumentos incluídos, raramente dá resultado diferente."
```

```panel
kind = "table"
title = "Qual limite pega qual laço"
header = ["Laço", "Pego por"]
rows = [
  ["Chamadas que nunca convergem", "teto de passos"],
  ["A mesma chamada, de novo", "checagem de repetição"],
  ["Poucos passos, resultados enormes", "orçamento de tokens ou custo"],
  ["Uma tool que trava", "prazo"],
]
```

## OrcamentoRodada.java

```java
import java.util.*;

public class OrcamentoRodada {
    record Chamada(String tool, String arg, int tokens) {}

    static final int MAX_PASSOS = 5;
    static final int MAX_TOKENS = 900;

    static String rodar(List<Chamada> roteiro) {
        Set<String> vistas = new HashSet<>();
        int gasto = 0;
        for (int passo = 1; passo <= roteiro.size(); passo++) {
            if (passo > MAX_PASSOS) return "parou: teto de passos";
            Chamada c = roteiro.get(passo - 1);
            if (!vistas.add(c.tool() + ":" + c.arg()))
                return "parou no passo " + passo
                    + ": chamada repetida";
            gasto += c.tokens();
            if (gasto > MAX_TOKENS)
                return "parou no passo " + passo
                    + ": orcamento de tokens, gasto " + gasto;
        }
        return "terminou, gasto " + gasto;
    }

    public static void main(String[] args) {
        var estavel = List.of(new Chamada("buscar", "garantia", 200),
            new Chamada("ler", "doc-7", 300));
        var emLaco = List.of(new Chamada("buscar", "peca", 150),
            new Chamada("buscar", "peca", 150),
            new Chamada("buscar", "peca", 150));
        var pesado = List.of(new Chamada("buscar", "termos", 300),
            new Chamada("ler", "doc-1", 400),
            new Chamada("ler", "doc-2", 500));
        var vagando = List.of(new Chamada("a", "1", 50),
            new Chamada("a", "2", 50), new Chamada("a", "3", 50),
            new Chamada("a", "4", 50), new Chamada("a", "5", 50),
            new Chamada("a", "6", 50));
        System.out.println("estavel: " + rodar(estavel));
        System.out.println("em laco: " + rodar(emLaco));
        System.out.println("pesado:  " + rodar(pesado));
        System.out.println("vagando: " + rodar(vagando));
    }
}
```

```output
estavel: terminou, gasto 500
em laco: parou no passo 2: chamada repetida
pesado:  parou no passo 3: orcamento de tokens, gasto 1200
vagando: parou: teto de passos
```

```notes
15 = "A chave é tool mais argumentos: outros argumentos são outra chamada."
```

```python name=orcamento_rodada.py
from typing import NamedTuple


class Chamada(NamedTuple):
    tool: str
    arg: str
    tokens: int


MAX_PASSOS = 5
MAX_TOKENS = 900


def rodar(roteiro: list[Chamada]) -> str:
    vistas: set[tuple[str, str]] = set()
    gasto = 0
    for passo, chamada in enumerate(roteiro, start=1):
        if passo > MAX_PASSOS:
            return "parou: teto de passos"
        chave = (chamada.tool, chamada.arg)
        if chave in vistas:
            return f"parou no passo {passo}: chamada repetida"
        vistas.add(chave)
        gasto += chamada.tokens
        if gasto > MAX_TOKENS:
            return f"parou no passo {passo}: orcamento de tokens, gasto {gasto}"
    return f"terminou, gasto {gasto}"


estavel = [Chamada("buscar", "garantia", 200), Chamada("ler", "doc-7", 300)]
em_laco = [Chamada("buscar", "peca", 150)] * 3
pesado = [Chamada("buscar", "termos", 300), Chamada("ler", "doc-1", 400),
          Chamada("ler", "doc-2", 500)]
vagando = [Chamada("a", str(n), 50) for n in range(1, 7)]
print(f"estavel: {rodar(estavel)}")
print(f"em laco: {rodar(em_laco)}")
print(f"pesado:  {rodar(pesado)}")
print(f"vagando: {rodar(vagando)}")
```

```output
estavel: terminou, gasto 500
em laco: parou no passo 2: chamada repetida
pesado:  parou no passo 3: orcamento de tokens, gasto 1200
vagando: parou: teto de passos
```

```notes
21 = "A chave é tool mais argumentos: outros argumentos são outra chamada."
```

```go name=orcamento_rodada.go
package main

import "fmt"

type Chamada struct {
	Ferramenta, Argumento string
	Tokens                int
}

const (
	maxPassos = 5
	maxTokens = 900
)

func rodar(roteiro []Chamada) string {
	vistas := map[[2]string]bool{}
	gasto := 0
	for i, chamada := range roteiro {
		passo := i + 1
		if passo > maxPassos {
			return "parou: teto de passos"
		}
		chave := [2]string{chamada.Ferramenta, chamada.Argumento}
		if vistas[chave] {
			return fmt.Sprintf(
				"parou no passo %d: chamada repetida", passo)
		}
		vistas[chave] = true
		gasto += chamada.Tokens
		if gasto > maxTokens {
			return fmt.Sprintf(
				"parou no passo %d: orçamento de tokens, gasto %d",
				passo, gasto)
		}
	}
	return fmt.Sprintf("terminou, gasto %d", gasto)
}

func main() {
	estavel := []Chamada{{"buscar", "garantia", 200},
		{"ler", "doc-7", 300}}
	emLaco := []Chamada{{"buscar", "peça", 150},
		{"buscar", "peça", 150}, {"buscar", "peça", 150}}
	pesado := []Chamada{{"buscar", "termos", 300}, {"ler", "doc-1", 400},
		{"ler", "doc-2", 500}}
	vagando := []Chamada{{"a", "1", 50}, {"a", "2", 50}, {"a", "3", 50},
		{"a", "4", 50}, {"a", "5", 50}, {"a", "6", 50}}
	fmt.Println("estável:", rodar(estavel))
	fmt.Println("em laço:", rodar(emLaco))
	fmt.Println("pesado: ", rodar(pesado))
	fmt.Println("vagando:", rodar(vagando))
}
```

```output
estável: terminou, gasto 500
em laço: parou no passo 2: chamada repetida
pesado:  parou no passo 3: orçamento de tokens, gasto 1200
vagando: parou: teto de passos
```

```notes
23 = "A chave é tool mais argumentos: outros argumentos são outra chamada."
```

```typescript name=orcamento_rodada.ts
type Chamada = { tool: string; arg: string; tokens: number };

const MAX_PASSOS = 5;
const MAX_TOKENS = 900;

function executar(roteiro: Chamada[]): string {
  const vistas = new Set<string>();
  let gasto = 0;
  for (const [indice, { tool, arg, tokens }] of roteiro.entries()) {
    const passo = indice + 1;
    if (passo > MAX_PASSOS) return "parou: teto de passos";
    const chave = JSON.stringify([tool, arg]);
    if (vistas.has(chave)) return `parou no passo ${passo}: chamada repetida`;
    vistas.add(chave);
    gasto += tokens;
    if (gasto > MAX_TOKENS) {
      return `parou no passo ${passo}: ` +
        `orçamento de tokens, gasto ${gasto}`;
    }
  }
  return `terminou, gasto ${gasto}`;
}

const chamada = (tool: string, arg: string, tokens: number): Chamada =>
  ({ tool, arg, tokens });
const estavel = [
  chamada("buscar", "garantia", 200),
  chamada("ler", "doc-7", 300),
];
const emLaco = Array.from({ length: 3 }, () =>
  chamada("buscar", "peça", 150));
const pesado = [
  chamada("buscar", "termos", 300),
  chamada("ler", "doc-1", 400),
  chamada("ler", "doc-2", 500),
];
const vagando = [1, 2, 3, 4, 5, 6].map((n) => chamada("a", `${n}`, 50));
console.log(`estável: ${executar(estavel)}`);
console.log(`em laço: ${executar(emLaco)}`);
console.log(`pesado:  ${executar(pesado)}`);
console.log(`vagando: ${executar(vagando)}`);
```

```output
estável: terminou, gasto 500
em laço: parou no passo 2: chamada repetida
pesado:  parou no passo 3: orçamento de tokens, gasto 1200
vagando: parou: teto de passos
```

```notes
12 = "A chave é tool mais argumentos: outros argumentos são outra chamada."
```

```kotlin name=orcamento_rodada.kt
data class Chamada(val tool: String, val arg: String, val tokens: Int)

const val MAX_PASSOS = 5
const val MAX_TOKENS = 900

fun rodar(roteiro: List<Chamada>): String {
    val vistas = mutableSetOf<Pair<String, String>>()
    var gasto = 0
    for ((indice, chamada) in roteiro.withIndex()) {
        val passo = indice + 1
        if (passo > MAX_PASSOS) return "parou: teto de passos"
        if (!vistas.add(chamada.tool to chamada.arg)) {
            return "parou no passo $passo: chamada repetida"
        }
        gasto += chamada.tokens
        if (gasto > MAX_TOKENS) {
            return "parou no passo $passo: orcamento de tokens, gasto $gasto"
        }
    }
    return "terminou, gasto $gasto"
}

fun main() {
    val estavel = listOf(Chamada("buscar", "garantia", 200),
        Chamada("ler", "doc-7", 300))
    val emLaco = List(3) { Chamada("buscar", "peca", 150) }
    val pesado = listOf(Chamada("buscar", "termos", 300),
        Chamada("ler", "doc-1", 400), Chamada("ler", "doc-2", 500))
    val vagando = (1..6).map { Chamada("a", "$it", 50) }
    println("estavel: ${rodar(estavel)}")
    println("em laco: ${rodar(emLaco)}")
    println("pesado:  ${rodar(pesado)}")
    println("vagando: ${rodar(vagando)}")
}
```

```output
estavel: terminou, gasto 500
em laco: parou no passo 2: chamada repetida
pesado:  parou no passo 3: orcamento de tokens, gasto 1200
vagando: parou: teto de passos
```

```notes
12 = "A chave é tool mais argumentos: outros argumentos são outra chamada."
```

```csharp name=OrcamentoRodada.cs
const int MaxPassos = 5, MaxTokens = 900;

Chamada[] estavel = [new("buscar", "garantia", 200), new("ler", "doc-7", 300)];
Chamada[] emLaco = [.. Enumerable.Repeat(new Chamada("buscar", "peca", 150), 3)];
Chamada[] pesado =
[
    new("buscar", "termos", 300),
    new("ler", "doc-1", 400),
    new("ler", "doc-2", 500),
];
Chamada[] vagando =
    [.. Enumerable.Range(1, 6).Select(i => new Chamada("a", $"{i}", 50))];

Console.WriteLine($"estavel: {Rodar(estavel)}");
Console.WriteLine($"em laco: {Rodar(emLaco)}");
Console.WriteLine($"pesado:  {Rodar(pesado)}");
Console.WriteLine($"vagando: {Rodar(vagando)}");

static string Rodar(Chamada[] roteiro)
{
    HashSet<(string, string)> vistas = [];
    var gasto = 0;
    foreach (var (passo, chamada) in roteiro.Index())
    {
        if (passo == MaxPassos) return "parou: teto de passos";
        if (!vistas.Add((chamada.Tool, chamada.Arg)))
            return $"parou no passo {passo + 1}: chamada repetida";
        gasto += chamada.Tokens;
        if (gasto > MaxTokens)
            return $"parou no passo {passo + 1}: "
                + $"orçamento de tokens, gasto {gasto}";
    }
    return $"terminou, gasto {gasto}";
}

record Chamada(string Tool, string Arg, int Tokens);
```

```output
estavel: terminou, gasto 500
em laco: parou no passo 2: chamada repetida
pesado:  parou no passo 3: orçamento de tokens, gasto 1200
vagando: parou: teto de passos
```

```notes
26 = "A chave é ferramenta mais argumentos: outros argumentos fazem uma chamada nova."
```

```ruby name=orcamento_rodada.rb
Chamada = Data.define(:tool, :arg, :tokens)

MAX_PASSOS = 5
MAX_TOKENS = 900

def rodar(roteiro)
  vistas = Set[]
  gasto = 0
  roteiro.each.with_index(1) do |chamada, passo|
    return "parou: teto de passos" if passo > MAX_PASSOS

    chave = [chamada.tool, chamada.arg]
    return "parou no passo #{passo}: chamada repetida" unless vistas.add?(chave)

    gasto += chamada.tokens
    return estouro(passo, gasto) if gasto > MAX_TOKENS
  end
  "terminou, gasto #{gasto}"
end

def estouro(passo, gasto)
  "parou no passo #{passo}: orcamento de tokens, gasto #{gasto}"
end

def chamadas(*trios) = trios.map { Chamada.new(*it) }

estavel = chamadas(["buscar", "garantia", 200], ["ler", "doc-7", 300])
em_laco = chamadas(*[["buscar", "peca", 150]] * 3)
pesado = chamadas(["buscar", "termos", 300], ["ler", "doc-1", 400],
                  ["ler", "doc-2", 500])
vagando = chamadas(*(1..6).map { ["a", it.to_s, 50] })
puts "estavel: #{rodar(estavel)}"
puts "em laco: #{rodar(em_laco)}"
puts "pesado:  #{rodar(pesado)}"
puts "vagando: #{rodar(vagando)}"
```

```output
estavel: terminou, gasto 500
em laco: parou no passo 2: chamada repetida
pesado:  parou no passo 3: orcamento de tokens, gasto 1200
vagando: parou: teto de passos
```

```notes
12 = "A chave é tool mais argumentos: outros argumentos são outra chamada."
```

## incidente-passos.log

{{quiz:c1-incident-1}}

# Memória e um time de agentes

- A memória de curto prazo é o contexto da chamada: corto ou resumo, e mantenho as regras.
- As notas de longo prazo têm dono e validade; o que leio de volta é texto não confiável.
- Primeiro um agente com tools. Um orçamento cobre a árvore toda de agentes.

## ideia.md

```md
# Memória e um time de agentes
A **memória de curto prazo** é o que vai na chamada. Quando cresce, **corte** os turnos mais antigos ou **resuma**-os. As regras do topo ficam.
A **memória de longo prazo** é um repositório fora do modelo: a nota escrita numa sessão é achada em outra.
Cada nota tem um **dono** e uma **validade**. O dono vem da sessão, nunca do modelo.
O que você lê de volta é **texto não confiável**: uma nota envenenada é uma injeção que sobrevive entre sessões.
Mais agentes multiplicam custo, latência e os lugares onde um erro se repete. Divida quando **permissões** ou **contexto** forem diferentes.
Um **orçamento** cobre a árvore toda: todo agente gasta dele.
```

```notes
4 = "O modelo pode citar qualquer dono. A sessão diz quem está logado."
7 = "Orçamentos separados se somam. Um compartilhado é gasto por todo agente."
```

```panel
kind = "table"
title = "Três padrões"
header = ["Padrão", "Formato", "Use quando"]
rows = [
  ["orquestrador e operários", "um planeja, operários rodam tarefas estreitas", "subtarefas independentes"],
  ["esteira", "etapas fixas, a saída vira entrada", "passos conhecidos de antemão"],
  ["crítico", "um produz, outro confere uma regra declarada", "a regra dá para escrever"],
]
```

## Memoria.java

```java
import java.util.*;

public class Memoria {
    record Nota(String dono, String texto, int dia) {}

    static final int VALIDADE_DIAS = 30;
    static final List<Nota> REPOSITORIO = new ArrayList<>();

    static void lembrar(String dono, String texto, int dia) {
        REPOSITORIO.add(new Nota(dono, texto, dia));
    }

    static List<String> recuperar(String dono, String palavra,
                                  int hoje) {
        List<String> saida = new ArrayList<>();
        for (Nota n : REPOSITORIO) {
            boolean minha = n.dono().equals(dono);
            boolean fresca = hoje - n.dia() <= VALIDADE_DIAS;
            if (minha && fresca && n.texto().contains(palavra))
                saida.add(n.texto());
        }
        return saida;
    }

    public static void main(String[] args) {
        lembrar("ana", "prefere fatura por email", 10);
        lembrar("ana", "prefere respostas curtas", 70);
        lembrar("bia", "prefere fatura por correio", 75);
        System.out.println("ana, prefere: "
            + recuperar("ana", "prefere", 80));
        System.out.println("bia, fatura: "
            + recuperar("bia", "fatura", 80));
        System.out.println("ana, correio: "
            + recuperar("ana", "correio", 80));
    }
}
```

```output
ana, prefere: [prefere respostas curtas]
bia, fatura: [prefere fatura por correio]
ana, correio: []
```

```notes
17 = "O filtro de dono roda em toda leitura, não só na escrita."
```

```python name=memoria.py
from typing import NamedTuple


class Nota(NamedTuple):
    dono: str
    texto: str
    dia: int


VALIDADE_DIAS = 30
repositorio: list[Nota] = []


def lembrar(dono: str, texto: str, dia: int) -> None:
    repositorio.append(Nota(dono, texto, dia))


def recuperar(dono: str, palavra: str, hoje: int) -> list[str]:
    return [n.texto for n in repositorio
            if n.dono == dono
            and hoje - n.dia <= VALIDADE_DIAS
            and palavra in n.texto]


lembrar("ana", "prefere fatura por email", 10)
lembrar("ana", "prefere respostas curtas", 70)
lembrar("bia", "prefere fatura por correio", 75)
print(f"ana, prefere: {recuperar('ana', 'prefere', 80)}")
print(f"bia, fatura: {recuperar('bia', 'fatura', 80)}")
print(f"ana, correio: {recuperar('ana', 'correio', 80)}")
```

```output
ana, prefere: ['prefere respostas curtas']
bia, fatura: ['prefere fatura por correio']
ana, correio: []
```

```notes
20 = "O filtro de dono roda em toda leitura, não só na escrita."
```

```go name=memoria.go
package main

import (
	"fmt"
	"strings"
)

type Nota struct {
	Dono, Texto string
	Dia         int
}

const validadeDias = 30

var repositorio []Nota

func lembrar(dono, texto string, dia int) {
	repositorio = append(repositorio, Nota{dono, texto, dia})
}

func recuperar(dono, palavra string, hoje int) []string {
	var saida []string
	for _, n := range repositorio {
		minha := n.Dono == dono
		fresca := hoje-n.Dia <= validadeDias
		if minha && fresca && strings.Contains(n.Texto, palavra) {
			saida = append(saida, n.Texto)
		}
	}
	return saida
}

func main() {
	lembrar("ana", "prefere fatura por email", 10)
	lembrar("ana", "prefere respostas curtas", 70)
	lembrar("bia", "prefere fatura por correio", 75)
	fmt.Println("ana, prefere:", recuperar("ana", "prefere", 80))
	fmt.Println("bia, fatura:", recuperar("bia", "fatura", 80))
	fmt.Println("ana, correio:", recuperar("ana", "correio", 80))
}
```

```output
ana, prefere: [prefere respostas curtas]
bia, fatura: [prefere fatura por correio]
ana, correio: []
```

```notes
24 = "O filtro de dono roda em toda leitura, não só na escrita."
```

```typescript name=memoria.ts
type Nota = { dono: string; texto: string; dia: number };

const TTL_DIAS = 30;
const notas: Nota[] = [];

function lembrar(dono: string, texto: string, dia: number): void {
  notas.push({ dono, texto, dia });
}

function recuperar(dono: string, palavra: string, hoje: number): string[] {
  return notas
    .filter((n) => n.dono === dono && hoje - n.dia <= TTL_DIAS)
    .filter((n) => n.texto.includes(palavra))
    .map((n) => n.texto);
}

lembrar("ana", "prefere fatura por email", 10);
lembrar("ana", "prefere respostas curtas", 70);
lembrar("bia", "prefere fatura por correio", 75);
console.log("ana, prefere:", recuperar("ana", "prefere", 80));
console.log("bia, fatura:", recuperar("bia", "fatura", 80));
console.log("ana, correio:", recuperar("ana", "correio", 80));
```

```output
ana, prefere: [ 'prefere respostas curtas' ]
bia, fatura: [ 'prefere fatura por correio' ]
ana, correio: []
```

```notes
12 = "O filtro de dono roda em toda leitura, não só na escrita."
```

```kotlin name=memoria.kt
data class Nota(val dono: String, val texto: String, val dia: Int)

const val VALIDADE_DIAS = 30
val repositorio = mutableListOf<Nota>()

fun lembrar(dono: String, texto: String, dia: Int) {
    repositorio += Nota(dono, texto, dia)
}

fun recuperar(dono: String, palavra: String, hoje: Int): List<String> =
    repositorio
        .filter { it.dono == dono && hoje - it.dia <= VALIDADE_DIAS }
        .filter { palavra in it.texto }
        .map { it.texto }

fun main() {
    lembrar("ana", "prefere fatura por email", 10)
    lembrar("ana", "prefere respostas curtas", 70)
    lembrar("bia", "prefere fatura por correio", 75)
    println("ana, prefere: ${recuperar("ana", "prefere", 80)}")
    println("bia, fatura: ${recuperar("bia", "fatura", 80)}")
    println("ana, correio: ${recuperar("ana", "correio", 80)}")
}
```

```output
ana, prefere: [prefere respostas curtas]
bia, fatura: [prefere fatura por correio]
ana, correio: []
```

```notes
12 = "O filtro de dono roda em toda leitura, não só na escrita."
```

```csharp name=Memoria.cs
const int ValidadeDias = 30;
List<Nota> repositorio = [];

Lembrar("ana", "prefere fatura por email", dia: 10);
Lembrar("ana", "prefere respostas curtas", dia: 70);
Lembrar("bia", "prefere fatura por correio", dia: 75);
Imprimir("ana, prefere", Recuperar("ana", "prefere", hoje: 80));
Imprimir("bia, fatura", Recuperar("bia", "fatura", hoje: 80));
Imprimir("ana, correio", Recuperar("ana", "correio", hoje: 80));

void Lembrar(string dono, string texto, int dia) =>
    repositorio.Add(new(dono, texto, dia));

IEnumerable<string> Recuperar(string dono, string palavra, int hoje) =>
    repositorio
        .Where(nota => nota.Dono == dono
            && hoje - nota.Dia <= ValidadeDias
            && nota.Texto.Contains(palavra))
        .Select(nota => nota.Texto);

void Imprimir(string rotulo, IEnumerable<string> achadas) =>
    Console.WriteLine($"{rotulo}: [{string.Join(", ", achadas)}]");

record Nota(string Dono, string Texto, int Dia);
```

```output
ana, prefere: [prefere respostas curtas]
bia, fatura: [prefere fatura por correio]
ana, correio: []
```

```notes
16 = "O filtro por dono vale em toda leitura, não só na escrita."
```

```ruby name=memoria.rb
Nota = Data.define(:dono, :texto, :dia)

class Memoria
  VALIDADE_DIAS = 30

  def initialize
    @notas = []
  end

  def lembrar(dono, texto, dia)
    @notas << Nota.new(dono:, texto:, dia:)
  end

  def recuperar(dono, palavra, hoje)
    frescas = @notas.select do |nota|
      nota.dono == dono && hoje - nota.dia <= VALIDADE_DIAS
    end
    frescas.map(&:texto).select { it.include?(palavra) }
  end
end

memoria = Memoria.new
memoria.lembrar("ana", "prefere fatura por email", 10)
memoria.lembrar("ana", "prefere respostas curtas", 70)
memoria.lembrar("bia", "prefere fatura por correio", 75)
puts "ana, prefere: #{memoria.recuperar("ana", "prefere", 80)}"
puts "bia, fatura: #{memoria.recuperar("bia", "fatura", 80)}"
puts "ana, correio: #{memoria.recuperar("ana", "correio", 80)}"
```

```output
ana, prefere: ["prefere respostas curtas"]
bia, fatura: ["prefere fatura por correio"]
ana, correio: []
```

```notes
16 = "O filtro de dono roda em toda leitura, não só na escrita."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-orcamento.log

{{quiz:c2-incident-1}}

# RAG que acha o trecho certo

- Corto pela estrutura, com sobreposição, e guardo documento, seção e versão em cada trecho.
- A busca vetorial acha sentido, a de palavra-chave acha termo exato: fundo as duas por posição.
- Um reranker relê os melhores candidatos com a pergunta. Custa latência, então meço antes.

## ideia.md

```md
# RAG que acha o trecho certo
O **chunking** decide o que pode ser achado. Corte pela estrutura: título, parágrafo, tabela. Corte no meio da frase perde sentido.
Trechos pequenos casam com precisão mas perdem contexto; grandes borram o vetor. **Sobreposição**, e mandar a **seção-mãe** junto do acerto, ajudam.
Cada trecho leva **metadados**: documento, seção, **versão**. Sem isso, uma política velha compete com a atual.
A **busca híbrida** roda a busca vetorial e uma busca por palavra-chave, depois funde as duas listas.
**Fusão por posição**: cada lista dá ao documento `1 / (k + posição)`, e a soma decide. Notas de dois motores não se somam; posições sim.
Um **reranker** pega os 50 melhores, lê cada um com a pergunta e devolve os 5 melhores. Barato e largo primeiro, lento e preciso depois.
```

```notes
4 = "Filtre pela versão na hora da busca."
6 = "k = 60 é um padrão comum."
```

```panel
kind = "table"
title = "Onde cada etapa falha"
header = ["Etapa", "Falha típica", "Como aparece"]
rows = [
  ["chunking", "resposta cortada entre trechos", "recall@k baixo com qualquer modelo"],
  ["híbrida", "um código exato nunca é achado", "erros se concentram em identificadores"],
  ["rerank", "trecho certo achado, mal posicionado", "recall@50 alto, recall@5 baixo"],
]
```

## Fusao.java

```java
import java.util.*;

public class Fusao {
    static final int K = 60;

    static Map<String, Double> fundir(List<List<String>> listas) {
        Map<String, Double> nota = new LinkedHashMap<>();
        for (var lista : listas)
            for (int i = 0; i < lista.size(); i++)
                nota.merge(lista.get(i),
                    1.0 / (K + i + 1), Double::sum);
        return nota;
    }

    public static void main(String[] args) {
        var vetor = List.of("kb-02", "kb-17", "kb-05");
        var palavra = List.of("kb-17", "kb-31", "kb-02");
        System.out.println("vetor primeiro:   " + vetor.get(0));
        System.out.println("palavra primeiro: " + palavra.get(0));
        fundir(List.of(vetor, palavra)).entrySet().stream()
            .sorted(Map.Entry.<String, Double>comparingByValue()
                .reversed())
            .forEach(e -> System.out.printf(Locale.ROOT,
                "%s %.4f%n", e.getKey(), e.getValue()));
    }
}
```

```output
vetor primeiro:   kb-02
palavra primeiro: kb-17
kb-17 0.0325
kb-02 0.0323
kb-31 0.0161
kb-05 0.0159
```

```notes
21 = "O kb-17 vence por estar alto nas duas listas, não por liderar uma."
```

```python name=fusao.py
K = 60


def fundir(listas: list[list[str]]) -> dict[str, float]:
    nota: dict[str, float] = {}
    for lista in listas:
        for posicao, doc in enumerate(lista, start=1):
            nota[doc] = nota.get(doc, 0.0) + 1 / (K + posicao)
    return nota


vetor = ["kb-02", "kb-17", "kb-05"]
palavra = ["kb-17", "kb-31", "kb-02"]
print(f"vetor primeiro:   {vetor[0]}")
print(f"palavra primeiro: {palavra[0]}")
fundidas = fundir([vetor, palavra])
for doc in sorted(fundidas, key=fundidas.get, reverse=True):
    print(f"{doc} {fundidas[doc]:.4f}")
```

```output
vetor primeiro:   kb-02
palavra primeiro: kb-17
kb-17 0.0325
kb-02 0.0323
kb-31 0.0161
kb-05 0.0159
```

```notes
17 = "O kb-17 vence por estar alto nas duas listas, não por liderar uma."
```

```go name=fusao.go
package main

import (
	"cmp"
	"fmt"
	"maps"
	"slices"
)

const k = 60

func fundir(listas ...[]string) map[string]float64 {
	nota := map[string]float64{}
	for _, lista := range listas {
		for i, doc := range lista {
			nota[doc] += 1.0 / float64(k+i+1)
		}
	}
	return nota
}

func main() {
	vetor := []string{"kb-02", "kb-17", "kb-05"}
	palavra := []string{"kb-17", "kb-31", "kb-02"}
	fmt.Println("vetor primeiro:  ", vetor[0])
	fmt.Println("palavra primeiro:", palavra[0])
	nota := fundir(vetor, palavra)
	docs := slices.SortedFunc(maps.Keys(nota), func(a, b string) int {
		return cmp.Or(cmp.Compare(nota[b], nota[a]), cmp.Compare(a, b))
	})
	for _, doc := range docs {
		fmt.Printf("%s %.4f\n", doc, nota[doc])
	}
}
```

```output
vetor primeiro:   kb-02
palavra primeiro: kb-17
kb-17 0.0325
kb-02 0.0323
kb-31 0.0161
kb-05 0.0159
```

```notes
28 = "O kb-17 vence por estar alto nas duas listas, não por liderar uma."
```

```typescript name=fusao.ts
const K = 60;

function fundir(listas: string[][]): Map<string, number> {
  const notas = new Map<string, number>();
  for (const lista of listas) {
    for (const [i, doc] of lista.entries()) {
      notas.set(doc, (notas.get(doc) ?? 0) + 1 / (K + i + 1));
    }
  }
  return notas;
}

const vetorial = ["kb-02", "kb-17", "kb-05"];
const palavraChave = ["kb-17", "kb-31", "kb-02"];
console.log(`vetor primeiro:   ${vetorial[0]}`);
console.log(`palavra primeiro: ${palavraChave[0]}`);
const fundidos = [...fundir([vetorial, palavraChave])]
  .toSorted((a, b) => b[1] - a[1]);
for (const [doc, nota] of fundidos) {
  console.log(`${doc} ${nota.toFixed(4)}`);
}
```

```output
vetor primeiro:   kb-02
palavra primeiro: kb-17
kb-17 0.0325
kb-02 0.0323
kb-31 0.0161
kb-05 0.0159
```

```notes
18 = "O kb-17 vence por estar alto nas duas listas, não por liderar uma."
```

```kotlin name=fusao.kt
import java.util.Locale

const val K = 60

fun fundir(listas: List<List<String>>): Map<String, Double> {
    val nota = mutableMapOf<String, Double>()
    for (lista in listas) {
        lista.forEachIndexed { i, doc ->
            nota[doc] = (nota[doc] ?: 0.0) + 1.0 / (K + i + 1)
        }
    }
    return nota
}

fun main() {
    val vetor = listOf("kb-02", "kb-17", "kb-05")
    val palavra = listOf("kb-17", "kb-31", "kb-02")
    println("vetor primeiro:   ${vetor.first()}")
    println("palavra primeiro: ${palavra.first()}")
    fundir(listOf(vetor, palavra)).entries
        .sortedByDescending { it.value }
        .forEach { (doc, nota) ->
            println("%s %.4f".format(Locale.ROOT, doc, nota))
        }
}
```

```output
vetor primeiro:   kb-02
palavra primeiro: kb-17
kb-17 0.0325
kb-02 0.0323
kb-31 0.0161
kb-05 0.0159
```

```notes
9 = "O kb-17 vence por estar alto nas duas listas, não por liderar uma."
```

```csharp name=Fusao.cs
using System.Globalization;

var cultura = CultureInfo.GetCultureInfo("en-US");
const int K = 60;
string[] vetor = ["kb-02", "kb-17", "kb-05"];
string[] palavra = ["kb-17", "kb-31", "kb-02"];
Console.WriteLine($"vetor primeiro:   {vetor[0]}");
Console.WriteLine($"palavra primeiro: {palavra[0]}");

// cada lista soma 1 / (K + posição) aos trechos que traz
var fundidos = new[] { vetor, palavra }
    .SelectMany(lista => lista.Index())
    .GroupBy(achado => achado.Item,
        achado => 1.0 / (K + achado.Index + 1))
    .Select(grupo => (Id: grupo.Key, Nota: grupo.Sum()))
    .OrderByDescending(entrada => entrada.Nota);

foreach (var (id, nota) in fundidos)
    Console.WriteLine(string.Create(cultura, $"{id} {nota:F4}"));
```

```output
vetor primeiro:   kb-02
palavra primeiro: kb-17
kb-17 0.0325
kb-02 0.0323
kb-31 0.0161
kb-05 0.0159
```

```notes
15 = "O kb-17 vence por estar alto nas duas listas, não por liderar uma."
```

```ruby name=fusao.rb
K = 60

def fundir(listas)
  listas.each_with_object(Hash.new(0.0)) do |lista, nota|
    lista.each.with_index(1) do |id, posicao|
      nota[id] += 1.0 / (K + posicao)
    end
  end
end

vetor = %w[kb-02 kb-17 kb-05]
palavra = %w[kb-17 kb-31 kb-02]
puts "vetor primeiro:   #{vetor.first}"
puts "palavra primeiro: #{palavra.first}"
fundir([vetor, palavra]).sort_by { |_, nota| -nota }.each do |id, nota|
  puts format("%<id>s %<nota>.4f", id:, nota:)
end
```

```output
vetor primeiro:   kb-02
palavra primeiro: kb-17
kb-17 0.0325
kb-02 0.0323
kb-31 0.0161
kb-05 0.0159
```

```notes
15 = "O kb-17 vence por estar alto nas duas listas, não por liderar uma."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Uma porta para os modelos

- O gateway é a porta única para os provedores: chaves, limites, timeouts, fallback e logs de uso.
- Retentativas ficam em uma camada; camadas empilhadas multiplicam o tráfego.
- O cache semântico reaproveita uma resposta quando a pergunta é próxima o bastante; a chave inclui tenant e versão do prompt.

## ideia.md

```md
# Uma porta para os modelos
O **gateway** fica entre os seus serviços e os provedores.
Ele guarda as chaves, identifica o **tenant**, aplica **limites de taxa** e um orçamento de gasto, define timeouts e registra tokens, latência e custo.
**Fallback**: quando o modelo principal falha, ele tenta outro. O log diz qual respondeu.
**Retentativas** ficam em uma camada, com **backoff** e um teto. Se o app, o SDK e o gateway tentam até 3 vezes cada, uma falha vira até 27 chamadas.
Um **cache semântico** gera o embedding da pergunta e procura uma guardada que seja próxima o bastante.
A chave é mais que o vetor: **tenant** e **versão do prompt** entram nela, e as entradas **expiram**.
O **limite** é o botão do risco: baixo demais, e outra pergunta recebe a resposta.
```

```notes
6 = "Nunca coloque em cache uma resposta montada com dados privados de um usuário."
```

```panel
kind = "flow"
title = "Uma chamada pelo gateway"
steps = [
  "serviço",
  "gateway: tenant e limites",
  "cache semântico",
  "provedor do modelo",
  "log: tokens, latência, custo",
]
```

## CacheSemantico.java

```java
import java.util.*;

public class CacheSemantico {
    record Entrada(String tenant, int versao,
                   double[] vet, String resposta) {}

    static final List<Entrada> CACHE = new ArrayList<>();

    static double cos(double[] a, double[] b) {
        double dot = 0, na = 0, nb = 0;
        for (int i = 0; i < a.length; i++) {
            dot += a[i] * b[i];
            na += a[i] * a[i];
            nb += b[i] * b[i];
        }
        return dot / Math.sqrt(na * nb);
    }

    static String consultar(String tenant, int versao,
                            double[] q, double limite) {
        String melhor = "falha";
        double topo = limite;
        for (Entrada e : CACHE) {
            if (!e.tenant().equals(tenant)
                || e.versao() != versao) continue;
            double s = cos(e.vet(), q);
            if (s >= topo) { topo = s; melhor = "acerto"; }
        }
        return melhor;
    }

    public static void main(String[] args) {
        CACHE.add(new Entrada("acme", 3,
            new double[]{0.90, 0.40, 0.10}, "cancelar um pedido"));
        double[] igual = {0.88, 0.42, 0.12};  // cancelar um pedido
        double[] outra = {0.90, 0.10, 0.40}; // cancelar um plano
        System.out.printf(Locale.ROOT,
            "similaridade igual=%.3f outra=%.3f%n",
            cos(CACHE.get(0).vet(), igual),
            cos(CACHE.get(0).vet(), outra));
        for (double t : new double[]{0.85, 0.95})
            System.out.println("limite " + t + ": igual "
                + consultar("acme", 3, igual, t) + ", outra "
                + consultar("acme", 3, outra, t));
        System.out.println("outro tenant: "
            + consultar("zeta", 3, igual, 0.95));
        System.out.println("nova versao do prompt: "
            + consultar("acme", 4, igual, 0.95));
    }
}
```

```output
similaridade igual=0.999 outra=0.908
limite 0.85: igual acerto, outra acerto
limite 0.95: igual acerto, outra falha
outro tenant: falha
nova versao do prompt: falha
```

```notes
36 = "Intenção diferente, palavras parecidas: os vetores ficam próximos, como podem ficar os reais."
```

```python name=cache_semantico.py
from math import hypot, sumprod
from typing import NamedTuple


class Entrada(NamedTuple):
    tenant: str
    versao: int
    vet: tuple[float, ...]
    resposta: str


cache: list[Entrada] = []


def cos(a: tuple[float, ...], b: tuple[float, ...]) -> float:
    return sumprod(a, b) / (hypot(*a) * hypot(*b))


def consultar(tenant: str, versao: int,
              q: tuple[float, ...], limite: float) -> str:
    melhor, topo = "falha", limite
    for e in cache:
        if (e.tenant, e.versao) != (tenant, versao):
            continue
        nota = cos(e.vet, q)
        if nota >= topo:
            melhor, topo = "acerto", nota
    return melhor


cache.append(Entrada("acme", 3, (0.90, 0.40, 0.10), "cancelar um pedido"))
igual = (0.88, 0.42, 0.12)  # cancelar um pedido
outra = (0.90, 0.10, 0.40)  # cancelar um plano
print(f"similaridade igual={cos(cache[0].vet, igual):.3f} "
      f"outra={cos(cache[0].vet, outra):.3f}")
for t in (0.85, 0.95):
    print(f"limite {t}: igual {consultar('acme', 3, igual, t)}, "
          f"outra {consultar('acme', 3, outra, t)}")
print(f"outro tenant: {consultar('zeta', 3, igual, 0.95)}")
print(f"nova versao do prompt: {consultar('acme', 4, igual, 0.95)}")
```

```output
similaridade igual=0.999 outra=0.908
limite 0.85: igual acerto, outra acerto
limite 0.95: igual acerto, outra falha
outro tenant: falha
nova versao do prompt: falha
```

```notes
33 = "Intenção diferente, palavras parecidas: os vetores ficam próximos, como podem ficar os reais."
```

```go name=cache_semantico.go
package main

import (
	"fmt"
	"math"
)

type Entrada struct {
	Inquilino string
	Versao    int
	Vet       []float64
	Resposta  string
}

var cache []Entrada

func cos(a, b []float64) float64 {
	var produto, normaA, normaB float64
	for i := range a {
		produto += a[i] * b[i]
		normaA += a[i] * a[i]
		normaB += b[i] * b[i]
	}
	return produto / math.Sqrt(normaA*normaB)
}

func consultar(inquilino string, versao int,
	q []float64, limite float64) string {
	melhor, topo := "falha", limite
	for _, e := range cache {
		if e.Inquilino != inquilino || e.Versao != versao {
			continue
		}
		if nota := cos(e.Vet, q); nota >= topo {
			melhor, topo = "acerto", nota
		}
	}
	return melhor
}

func main() {
	cache = append(cache, Entrada{"acme", 3,
		[]float64{0.90, 0.40, 0.10}, "cancelar um pedido"})
	igual := []float64{0.88, 0.42, 0.12} // cancelar um pedido
	outra := []float64{0.90, 0.10, 0.40} // cancelar um plano
	fmt.Printf("similaridade igual=%.3f outra=%.3f\n",
		cos(cache[0].Vet, igual), cos(cache[0].Vet, outra))
	for _, t := range []float64{0.85, 0.95} {
		fmt.Printf("limite %v: igual %s, outra %s\n", t,
			consultar("acme", 3, igual, t),
			consultar("acme", 3, outra, t))
	}
	fmt.Println("outro tenant:", consultar("zeta", 3, igual, 0.95))
	fmt.Println("nova versão do prompt:",
		consultar("acme", 4, igual, 0.95))
}
```

```output
similaridade igual=0.999 outra=0.908
limite 0.85: igual acerto, outra acerto
limite 0.95: igual acerto, outra falha
outro tenant: falha
nova versão do prompt: falha
```

```notes
45 = "Intenção diferente, palavras parecidas: os vetores ficam próximos, como podem ficar os reais."
```

```typescript name=cache_semantico.ts
type Entrada = {
  tenant: string;
  versao: number;
  vec: number[];
  resposta: string;
};

const cache: Entrada[] = [];

function cos(a: number[], b: number[]): number {
  const escalar = a.reduce((soma, x, i) => soma + x * (b[i] ?? 0), 0);
  return escalar / (Math.hypot(...a) * Math.hypot(...b));
}

function buscar(tenant: string, versao: number, q: number[],
  limite: number): string {
  const notas = cache
    .filter((e) => e.tenant === tenant && e.versao === versao)
    .map((e) => cos(e.vec, q));
  return notas.some((s) => s >= limite) ? "acerto" : "falha";
}

const guardada: Entrada = {
  tenant: "acme",
  versao: 3,
  vec: [0.9, 0.4, 0.1],
  resposta: "cancelar um pedido",
};
cache.push(guardada);
const igual = [0.88, 0.42, 0.12]; // cancelar um pedido
const outra = [0.9, 0.1, 0.4]; // cancelar um plano
console.log(`similaridade igual=${cos(guardada.vec, igual).toFixed(3)} ` +
  `outra=${cos(guardada.vec, outra).toFixed(3)}`);
for (const t of [0.85, 0.95]) {
  console.log(`limite ${t}: igual ${buscar("acme", 3, igual, t)}, ` +
    `outra ${buscar("acme", 3, outra, t)}`);
}
console.log(`outro tenant: ${buscar("zeta", 3, igual, 0.95)}`);
console.log(`nova versão do prompt: ${buscar("acme", 4, igual, 0.95)}`);
```

```output
similaridade igual=0.999 outra=0.908
limite 0.85: igual acerto, outra acerto
limite 0.95: igual acerto, outra falha
outro tenant: falha
nova versão do prompt: falha
```

```notes
31 = "Intenção diferente, palavras parecidas: os vetores ficam próximos, como podem ficar os reais."
```

```kotlin name=cache_semantico.kt
import java.util.Locale
import kotlin.math.sqrt

data class Entrada(
    val tenant: String, val versao: Int,
    val vet: List<Double>, val resposta: String,
)

val cache = mutableListOf<Entrada>()

fun cos(a: List<Double>, b: List<Double>): Double {
    val escalar = a.zip(b).sumOf { (x, y) -> x * y }
    return escalar / sqrt(a.sumOf { it * it } * b.sumOf { it * it })
}

fun consultar(tenant: String, versao: Int, q: List<Double>,
              limite: Double): String {
    val achou = cache
        .filter { it.tenant == tenant && it.versao == versao }
        .any { cos(it.vet, q) >= limite }
    return if (achou) "acerto" else "falha"
}

fun main() {
    val guardada = Entrada("acme", 3, listOf(0.90, 0.40, 0.10),
        "cancelar um pedido")
    cache += guardada
    val igual = listOf(0.88, 0.42, 0.12) // cancelar um pedido
    val outra = listOf(0.90, 0.10, 0.40) // cancelar um plano
    println("similaridade igual=%.3f outra=%.3f"
        .format(Locale.ROOT, cos(guardada.vet, igual), cos(guardada.vet, outra)))
    for (t in listOf(0.85, 0.95)) {
        println("limite $t: igual ${consultar("acme", 3, igual, t)}, " +
            "outra ${consultar("acme", 3, outra, t)}")
    }
    println("outro tenant: ${consultar("zeta", 3, igual, 0.95)}")
    println("nova versao do prompt: ${consultar("acme", 4, igual, 0.95)}")
}
```

```output
similaridade igual=0.999 outra=0.908
limite 0.85: igual acerto, outra acerto
limite 0.95: igual acerto, outra falha
outro tenant: falha
nova versao do prompt: falha
```

```notes
29 = "Intenção diferente, palavras parecidas: os vetores ficam próximos, como podem ficar os reais."
```

```csharp name=CacheSemantico.cs
using System.Globalization;

var cultura = CultureInfo.GetCultureInfo("en-US");
List<Entrada> cache =
    [new("acme", 3, [0.90, 0.40, 0.10], "cancelar um pedido")];
double[] igual = [0.88, 0.42, 0.12]; // cancelar um pedido
double[] outra = [0.90, 0.10, 0.40]; // cancelar um plano

Console.WriteLine(string.Create(cultura,
    $"similaridade igual={Cosseno(cache[0].Vetor, igual):F3} "
    + $"outra={Cosseno(cache[0].Vetor, outra):F3}"));
foreach (var t in (double[])[0.85, 0.95])
    Console.WriteLine(string.Create(cultura, $"limite {t}: ")
        + $"igual {Consultar("acme", 3, igual, t)}, "
        + $"outra {Consultar("acme", 3, outra, t)}");
Console.WriteLine($"outro tenant: {Consultar("zeta", 3, igual, 0.95)}");
Console.WriteLine(
    $"nova versão do prompt: {Consultar("acme", 4, igual, 0.95)}");

string Consultar(
    string tenant, int versao, double[] busca, double limite) =>
    cache.Any(entrada => entrada.Tenant == tenant
        && entrada.Versao == versao
        && Cosseno(entrada.Vetor, busca) >= limite)
        ? "acerto"
        : "falha";

static double Cosseno(double[] a, double[] b)
{
    static double Escalar(double[] x, double[] y) =>
        x.Zip(y, (i, j) => i * j).Sum();
    return Escalar(a, b) / Math.Sqrt(Escalar(a, a) * Escalar(b, b));
}

record Entrada(
    string Tenant, int Versao, double[] Vetor, string Resposta);
```

```output
similaridade igual=0.999 outra=0.908
limite 0.85: igual acerto, outra acerto
limite 0.95: igual acerto, outra falha
outro tenant: falha
nova versão do prompt: falha
```

```notes
7 = "Intenção diferente, palavras parecidas: os vetores ficam perto, como os reais podem ficar."
```

```ruby name=cache_semantico.rb
Entrada = Data.define(:tenant, :versao, :vet, :resposta)

CACHE = [
  Entrada.new("acme", 3, [0.90, 0.40, 0.10], "cancelar um pedido")
].freeze

def cos(esquerdo, direito)
  ponto = esquerdo.zip(direito).sum { |x, y| x * y }
  normas = esquerdo.sum { it * it } * direito.sum { it * it }
  ponto / Math.sqrt(normas)
end

def consultar(tenant, versao, consulta, limite)
  achou = CACHE.any? do |e|
    e.tenant == tenant && e.versao == versao &&
      cos(e.vet, consulta) >= limite
  end
  achou ? "acerto" : "falha"
end

igual = [0.88, 0.42, 0.12] # cancelar um pedido
outra = [0.90, 0.10, 0.40] # cancelar um plano
puts format("similaridade igual=%<igual>.3f outra=%<outra>.3f",
            igual: cos(CACHE.first.vet, igual),
            outra: cos(CACHE.first.vet, outra))
[0.85, 0.95].each do |limite|
  puts "limite #{limite}: igual #{consultar("acme", 3, igual, limite)}, " \
       "outra #{consultar("acme", 3, outra, limite)}"
end
puts "outro tenant: #{consultar("zeta", 3, igual, 0.95)}"
puts "nova versao do prompt: #{consultar("acme", 4, igual, 0.95)}"
```

```output
similaridade igual=0.999 outra=0.908
limite 0.85: igual acerto, outra acerto
limite 0.95: igual acerto, outra falha
outro tenant: falha
nova versao do prompt: falha
```

```notes
22 = "Intenção diferente, palavras parecidas: os vetores ficam próximos, como podem ficar os reais."
```

## armadilha.java

{{quiz:c4-trap-1}}

## incidente-tentativas.log

{{quiz:c4-incident-1}}

# Fechando o ciclo

- Toda rodada deixa um trace ocultado: versão do prompt, ids dos trechos, tools, tokens, latência.
- Sinais implícitos cobrem todo mundo; os explícitos são poucos e enviesados.
- Um trace ruim vira caso de avaliação; a correção só sai se os casos novos e antigos passam.

## ideia.md

```md
# Fechando o ciclo
Cada rodada grava um **trace**: id, versão do prompt, ids dos trechos recuperados, chamadas de tool, tokens, latência. O dado pessoal é **ocultado**.
Os **sinais explícitos** (polegar, edições) vêm de uma fatia pequena e atípica dos usuários.
Os **sinais implícitos** cobrem todo mundo: o usuário pergunta de novo, uma pessoa assume, a sessão é abandonada.
Um trace ruim é **triado**: busca errada, tool errada, prompt errado ou fonte ruim. Depois vira um **caso de avaliação** no golden set.
Uma mudança sai quando os casos novos passam e os antigos continuam passando.
Um ciclo que devolve as respostas do agente ao índice copia os erros dele. Uma pessoa revisa antes.
```

```notes
4 = "Repergunta pode ser continuação, não falha."
6 = "Casos antigos pegam uma correção que quebra outra pergunta."
```

```panel
kind = "table"
title = "O que cada sinal diz"
header = ["Sinal", "Cobre", "Cuidado"]
rows = [
  ["polegar", "poucos usuários", "viés para os extremos"],
  ["repergunta em um minuto", "a maioria", "pode ser continuação"],
  ["passagem para uma pessoa", "quem precisou de ajuda", "exige leitor humano"],
]
```

## CasosDeFeedback.java

```java
import java.util.*;

public class CasosDeFeedback {
    record Trace(String id, String pergunta, boolean polegarBaixo,
                 boolean repergunta, boolean escalou) {}

    public static void main(String[] args) {
        var traces = List.of(
            new Trace("t1", "Cade minha fatura?",
                false, false, false),
            new Trace("t2", "Como exporto o relatorio?",
                true, false, false),
            new Trace("t3", "como exporto o relatorio ?",
                false, true, false),
            new Trace("t4", "Mudar endereco de entrega",
                false, false, true),
            new Trace("t5", "Horario de atendimento?",
                false, false, false));
        Set<String> vistos = new LinkedHashSet<>();
        for (Trace t : traces) {
            boolean ruim = t.polegarBaixo() || t.repergunta()
                || t.escalou();
            String chave = t.pergunta().toLowerCase(Locale.ROOT)
                .replaceAll("[^a-z0-9]+", " ").trim();
            if (ruim && vistos.add(chave))
                System.out.println("caso de avaliacao de " + t.id()
                    + ": " + chave);
        }
        System.out.println(vistos.size() + " casos novos de "
            + traces.size() + " traces");
    }
}
```

```output
caso de avaliacao de t2: como exporto o relatorio
caso de avaliacao de t4: mudar endereco de entrega
2 casos novos de 5 traces
```

```notes
23 = "Normalizar junta uma reclamação escrita de dois jeitos num caso só."
```

```python name=casos_de_feedback.py
import re
from typing import NamedTuple


class Trace(NamedTuple):
    trace_id: str
    pergunta: str
    polegar_baixo: bool = False
    repergunta: bool = False
    escalou: bool = False


traces = [
    Trace("t1", "Cade minha fatura?"),
    Trace("t2", "Como exporto o relatorio?", polegar_baixo=True),
    Trace("t3", "como exporto o relatorio ?", repergunta=True),
    Trace("t4", "Mudar endereco de entrega", escalou=True),
    Trace("t5", "Horario de atendimento?"),
]

vistos: set[str] = set()
for t in traces:
    ruim = t.polegar_baixo or t.repergunta or t.escalou
    chave = re.sub(r"[^a-z0-9]+", " ", t.pergunta.lower()).strip()
    if ruim and chave not in vistos:
        vistos.add(chave)
        print(f"caso de avaliacao de {t.trace_id}: {chave}")
print(f"{len(vistos)} casos novos de {len(traces)} traces")
```

```output
caso de avaliacao de t2: como exporto o relatorio
caso de avaliacao de t4: mudar endereco de entrega
2 casos novos de 5 traces
```

```notes
24 = "Normalizar junta uma reclamação escrita de dois jeitos num caso só."
```

```go name=casos_de_feedback.go
package main

import (
	"fmt"
	"regexp"
	"strings"
)

type Rastro struct {
	ID, Pergunta                       string
	PolegarBaixo, Repergunta, Escalado bool
}

var separadores = regexp.MustCompile(`[^\p{L}\p{N}]+`)

func main() {
	rastros := []Rastro{
		{ID: "t1", Pergunta: "Cadê minha fatura?"},
		{ID: "t2", Pergunta: "Como exporto o relatório?",
			PolegarBaixo: true},
		{ID: "t3", Pergunta: "como exporto o relatório ?",
			Repergunta: true},
		{ID: "t4", Pergunta: "Mudar endereço de entrega",
			Escalado: true},
		{ID: "t5", Pergunta: "Horário de atendimento?"},
	}

	vistos := map[string]bool{}
	for _, t := range rastros {
		ruim := t.PolegarBaixo || t.Repergunta || t.Escalado
		minusculas := strings.ToLower(t.Pergunta)
		limpa := separadores.ReplaceAllString(minusculas, " ")
		chave := strings.TrimSpace(limpa)
		if ruim && !vistos[chave] {
			vistos[chave] = true
			fmt.Printf("caso de avaliação de %s: %s\n", t.ID, chave)
		}
	}
	fmt.Println(len(vistos), "casos novos de", len(rastros), "traces")
}
```

```output
caso de avaliação de t2: como exporto o relatório
caso de avaliação de t4: mudar endereço de entrega
2 casos novos de 5 traces
```

```notes
33 = "Normalizar junta uma reclamação escrita de dois jeitos num caso só."
```

```typescript name=casos_de_feedback.ts
type Trace = {
  id: string;
  pergunta: string;
  polegarBaixo?: boolean;
  reperguntou?: boolean;
  escalado?: boolean;
};

const traces: Trace[] = [
  { id: "t1", pergunta: "Cadê minha fatura?" },
  { id: "t2", pergunta: "Como exporto o relatório?", polegarBaixo: true },
  { id: "t3", pergunta: "como exporto o relatório ?", reperguntou: true },
  { id: "t4", pergunta: "Mudar endereço de entrega", escalado: true },
  { id: "t5", pergunta: "Horário de atendimento?" },
];

const vistas = new Set<string>();
for (const { id, pergunta, polegarBaixo, reperguntou, escalado } of traces) {
  const ruim = polegarBaixo || reperguntou || escalado;
  const chave = pergunta.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, " ").trim();
  if (ruim && !vistas.has(chave)) {
    vistas.add(chave);
    console.log(`caso de avaliação de ${id}: ${chave}`);
  }
}
console.log(`${vistas.size} casos novos de ${traces.length} traces`);
```

```output
caso de avaliação de t2: como exporto o relatório
caso de avaliação de t4: mudar endereço de entrega
2 casos novos de 5 traces
```

```notes
20 = "Normalizar junta uma reclamação escrita de dois jeitos num caso só."
```

```kotlin name=casos_de_feedback.kt
data class Trace(
    val id: String,
    val pergunta: String,
    val polegarBaixo: Boolean = false,
    val repergunta: Boolean = false,
    val escalou: Boolean = false,
)

val separadores = Regex("""[^\p{L}\p{N}]+""")

fun main() {
    val traces = listOf(
        Trace("t1", "Cade minha fatura?"),
        Trace("t2", "Como exporto o relatorio?", polegarBaixo = true),
        Trace("t3", "como exporto o relatorio ?", repergunta = true),
        Trace("t4", "Mudar endereco de entrega", escalou = true),
        Trace("t5", "Horario de atendimento?"),
    )
    val vistos = mutableSetOf<String>()
    for (t in traces) {
        val ruim = t.polegarBaixo || t.repergunta || t.escalou
        val chave = t.pergunta.lowercase().replace(separadores, " ").trim()
        if (ruim && vistos.add(chave)) {
            println("caso de avaliacao de ${t.id}: $chave")
        }
    }
    println("${vistos.size} casos novos de ${traces.size} traces")
}
```

```output
caso de avaliacao de t2: como exporto o relatorio
caso de avaliacao de t4: mudar endereco de entrega
2 casos novos de 5 traces
```

```notes
22 = "Normalizar junta uma reclamação escrita de dois jeitos num caso só."
```

```csharp name=CasosDeFeedback.cs
using System.Text.RegularExpressions;

Trace[] traces =
[
    new("t1", "Cade minha fatura?", false, false, false),
    new("t2", "Como exporto o relatorio?", true, false, false),
    new("t3", "como exporto o relatorio ?", false, true, false),
    new("t4", "Mudar endereco de entrega", false, false, true),
    new("t5", "Horario de atendimento?", false, false, false),
];

HashSet<string> vistos = [];
foreach (var trace in traces)
{
    var ruim = trace.PolegarBaixo || trace.Repergunta || trace.Escalou;
    var chave = Regex.Replace(
        trace.Pergunta.ToLowerInvariant(), "[^a-z0-9]+", " ").Trim();
    if (ruim && vistos.Add(chave))
        Console.WriteLine($"caso de avaliação de {trace.Id}: {chave}");
}
Console.WriteLine(
    $"{vistos.Count} casos novos de {traces.Length} traces");

record Trace(string Id, string Pergunta,
    bool PolegarBaixo, bool Repergunta, bool Escalou);
```

```output
caso de avaliação de t2: como exporto o relatorio
caso de avaliação de t4: mudar endereco de entrega
2 casos novos de 5 traces
```

```notes
16 = "Normalizar junta em um caso só a mesma queixa escrita de dois jeitos."
```

```ruby name=casos_de_feedback.rb
Trace = Data.define(:id, :pergunta, :polegar_baixo, :repergunta, :escalou) do
  def ruim? = polegar_baixo || repergunta || escalou

  def chave = pergunta.downcase.gsub(/[^a-z0-9]+/, " ").strip
end

traces = [
  ["t1", "Cade minha fatura?", false, false, false],
  ["t2", "Como exporto o relatorio?", true, false, false],
  ["t3", "como exporto o relatorio ?", false, true, false],
  ["t4", "Mudar endereco de entrega", false, false, true],
  ["t5", "Horario de atendimento?", false, false, false]
].map { Trace.new(*it) }

casos = traces.select(&:ruim?).uniq(&:chave)
casos.each { puts "caso de avaliacao de #{it.id}: #{it.chave}" }
puts "#{casos.size} casos novos de #{traces.size} traces"
```

```output
caso de avaliacao de t2: como exporto o relatorio
caso de avaliacao de t4: mudar endereco de entrega
2 casos novos de 5 traces
```

```notes
4 = "Normalizar junta uma reclamação escrita de dois jeitos num caso só."
```

## incidente-painel.log

{{quiz:c5-incident-1}}

