+++
title = "Liderança técnica: design docs, ADRs, code review e estimativa"
npc = "Conselheira Raimunda"
hello = [
  "O conselho das ilhas não decide no grito. Decide no papel, com as alternativas.",
  "E prazo aqui se dá como maré: entre esta e aquela, com a chance de acerto.",
]
after = "Mudou de ideia? Escreva outra ata. A velha conta por que pensamos diferente."

[techniques.range-estimate]
name = "Prazo em intervalo"
desc = "Três pontos por tarefa, soma por Monte Carlo e um percentil prometido, nunca a soma dos mais prováveis."

[techniques.spike-on-uncertainty]
name = "Spike na maior dúvida"
desc = "Ataque primeiro a tarefa com maior distância entre otimista e pessimista: o intervalo inteiro estreita."

[techniques.new-adr-supersedes]
name = "ADR novo substitui"
desc = "Decisão mudou: escreva um ADR novo e marque o antigo como substituído, sem editar nem apagar o antigo."

[[further_reading]]
title = "Fundamentals of Software Architecture"
author = "Mark Richards e Neal Ford"
+++

# Decidir no papel, registrar a decisão

- Design doc quando a mudança cruza times, é cara de desfazer ou tem risco alto. O resto, no PR.
- Ele traz contexto com números, não objetivos, alternativas descartadas, riscos e rollback. Circulo um a um antes.
- ADR: contexto, decisão e consequências, inclusive as ruins. Aceito, não se edita: um novo o substitui.
- Divergência de desenho sai do PR e vira ADR. Perdi? Discordo e me comprometo, e o ADR guarda a objeção.

## ideia.md

```md
# Decidir no papel, registrar a decisão
- **Design doc** é a planta: mudar no papel custa uma borracha; depois, uma obra.
- Escrevo quando a mudança **cruza times**, é **cara de desfazer** (esquema de dados, contrato público, escolha de banco) ou tem **risco alto**.
- Mudança local e reversível se resolve no **PR** (Pull Request, Pedido de Integração).
- Seções: contexto com números, objetivos e **não objetivos**, alternativas descartadas, riscos, rollout e rollback.
- Circulo um a um com os mais afetados antes da reunião: ela não traz surpresa.
- **ADR** (Architecture Decision Record, Registro de Decisão de Arquitetura): uma página no repositório: título, status, contexto, decisão e consequências, inclusive as ruins.
- ADR aceito **não se edita**: um novo o substitui, e o antigo fica "substituído por 0012".
```

```notes
5 = "Os não objetivos impedem o escopo de crescer na revisão."
7 = "O valor aparece um ano depois, quando perguntam \"por que não usamos Kafka aqui?\"."
8 = "Perdeu? **Discordar e se comprometer**: a objeção fica escrita, e você executa a decisão por inteiro."
```

```panel
kind = "table"
title = "Design doc x ADR"
header = ["", "Design doc", "ADR"]
rows = [
  ["Tamanho", "2 a 6 páginas", "1 página"],
  ["Onde mora", "wiki do time", "`docs/adr/0007-usar-outbox.md`"],
  ["Vida", "até aprovar o desenho", "para sempre; só muda o status"],
]
```

## Adrs.java

```java
import java.util.*;

public class Adrs {
    record Adr(int num, String titulo,
        String status, List<String> alts,
        List<String> cons) {}

    // docs/adr: um arquivo por decisão
    static Map<Integer, Adr> docs = new TreeMap<>();

    static void aceitar(Adr a) {
        docs.put(a.num(), a);
    }

    // a decisão mudou: acrescenta, não edita
    static void substituir(int velho, Adr novo) {
        Adr v = docs.get(velho);
        String st = "substituído por %04d"
            .formatted(novo.num());
        docs.put(velho, new Adr(velho, v.titulo(),
            st, v.alts(), v.cons()));
        aceitar(novo);
    }

    static void checar(Adr a) {
        String id = "ADR %04d: falta "
            .formatted(a.num());
        if (a.alts().size() < 2)
            System.out.println(id + "alternativa");
        if (a.cons().stream()
                .noneMatch(c -> c.startsWith("−")))
            System.out.println(
                id + "consequência negativa");
    }

    public static void main(String[] args) {
        var opcoes = List.of("RabbitMQ", "Kafka");
        aceitar(new Adr(7, "RabbitMQ para eventos",
            "aceito", opcoes, List.of(
                "+ o time já opera",
                "− não guarda eventos já lidos")));
        substituir(7, new Adr(12,
            "Kafka para eventos", "aceito", opcoes,
            List.of("+ reprocessa eventos",
                "− mais um cluster para operar")));
        System.out.println("docs/adr");
        for (Adr a : docs.values())
            System.out.printf("%04d %-22s %s%n",
                a.num(), a.titulo(), a.status());

        checar(new Adr(13, "Cache no catálogo",
            "proposto", List.of("Redis", "Caffeine"),
            List.of("+ menos leituras no banco")));
    }
}
```

```output
docs/adr
0007 RabbitMQ para eventos  substituído por 0012
0012 Kafka para eventos     aceito
ADR 0013: falta consequência negativa
```

```notes
20 = "O 0007 fica, só muda o status: a história continua legível."
31 = "ADR só com vantagens é propaganda, não decisão."
```

```kotlin name=adrs.kt
data class Adr(val num: Int, val titulo: String,
    val status: String, val alts: List<String>,
    val cons: List<String>)

// docs/adr: um arquivo por decisão
val docs = sortedMapOf<Int, Adr>()

fun aceitar(a: Adr) {
    docs[a.num] = a
}

// a decisão mudou: acrescenta, não edita
fun substituir(velho: Int, novo: Adr) {
    val st = "substituído por %04d".format(novo.num)
    docs[velho] = docs.getValue(velho).copy(status = st)
    aceitar(novo)
}

fun checar(a: Adr) {
    val id = "ADR %04d: falta ".format(a.num)
    if (a.alts.size < 2) println(id + "alternativa")
    if (a.cons.none { it.startsWith("−") })
        println(id + "consequência negativa")
}

fun main() {
    val opcoes = listOf("RabbitMQ", "Kafka")
    aceitar(Adr(7, "RabbitMQ para eventos", "aceito", opcoes,
        listOf("+ o time já opera",
            "− não guarda eventos já lidos")))
    substituir(7, Adr(12, "Kafka para eventos", "aceito",
        opcoes, listOf("+ reprocessa eventos",
            "− mais um cluster para operar")))
    println("docs/adr")
    for (a in docs.values)
        println("%04d %-22s %s".format(a.num, a.titulo, a.status))

    checar(Adr(13, "Cache no catálogo", "proposto",
        listOf("Redis", "Caffeine"),
        listOf("+ menos leituras no banco")))
}
```

```output
docs/adr
0007 RabbitMQ para eventos  substituído por 0012
0012 Kafka para eventos     aceito
ADR 0013: falta consequência negativa
```

```notes
15 = "Só o status do 0007 muda."
22 = "ADR só com vantagens é propaganda, não decisão."
```

```python name=adrs.py
from dataclasses import dataclass, replace


@dataclass(frozen=True)
class Adr:
    num: int
    titulo: str
    status: str
    alts: list[str]
    cons: list[str]


# docs/adr: um arquivo por decisão
docs: dict[int, Adr] = {}


def aceitar(a):
    docs[a.num] = a


# a decisão mudou: acrescenta, não edita
def substituir(velho, novo):
    status = f"substituído por {novo.num:04}"
    docs[velho] = replace(docs[velho], status=status)
    aceitar(novo)


def checar(a):
    prefixo = f"ADR {a.num:04}: falta "
    if len(a.alts) < 2:
        print(prefixo + "alternativa")
    if not any(c.startswith("−") for c in a.cons):
        print(prefixo + "consequência negativa")


alts = ["RabbitMQ", "Kafka"]
aceitar(Adr(7, "RabbitMQ para eventos", "aceito", alts,
            ["+ o time já opera", "− não guarda eventos já lidos"]))
substituir(7, Adr(12, "Kafka para eventos", "aceito", alts,
                  ["+ reprocessa eventos",
                   "− mais um cluster para operar"]))
print("docs/adr")
for a in docs.values():
    print(f"{a.num:04} {a.titulo:<22} {a.status}")

checar(Adr(13, "Cache no catálogo", "proposto", ["Redis", "lru_cache"],
           ["+ menos leituras no banco"]))
```

```output
docs/adr
0007 RabbitMQ para eventos  substituído por 0012
0012 Kafka para eventos     aceito
ADR 0013: falta consequência negativa
```

```notes
24 = "O 0007 fica, só muda o status: a história continua legível."
32 = "ADR só com vantagens é propaganda, não decisão."
```

```typescript name=adrs.ts
type Adr = {
  num: number;
  titulo: string;
  status: string;
  alts: string[];
  cons: string[];
};

// docs/adr: um arquivo por decisão
const docs = new Map<number, Adr>();
const zeros = (n: number) => String(n).padStart(4, "0");

function aceitar(a: Adr) {
  docs.set(a.num, a);
}

// a decisão mudou: acrescenta, não edita
function substituir(velho: number, novo: Adr) {
  const v = docs.get(velho)!;
  const status = "substituído por " + zeros(novo.num);
  docs.set(velho, { ...v, status });
  aceitar(novo);
}

function checar(a: Adr) {
  const id = `ADR ${zeros(a.num)}: falta `;
  if (a.alts.length < 2)
    console.log(id + "alternativa");
  if (!a.cons.some((c) => c.startsWith("−")))
    console.log(id + "consequência negativa");
}

const alts = ["RabbitMQ", "Kafka"];
aceitar({ num: 7, titulo: "RabbitMQ para eventos",
  status: "aceito", alts, cons: [
    "+ o time já opera",
    "− não guarda eventos já lidos"] });
substituir(7, { num: 12, titulo: "Kafka para eventos",
  status: "aceito", alts, cons: [
    "+ reprocessa eventos",
    "− mais um cluster para operar"] });
console.log("docs/adr");
for (const a of docs.values())
  console.log(zeros(a.num), a.titulo.padEnd(22), a.status);

checar({ num: 13, titulo: "Cache no catálogo",
  status: "proposto", alts: ["Redis", "node-cache"],
  cons: ["+ menos leituras no banco"] });
```

```output
docs/adr
0007 RabbitMQ para eventos  substituído por 0012
0012 Kafka para eventos     aceito
ADR 0013: falta consequência negativa
```

```notes
21 = "O 0007 fica, só muda o status: a história continua legível."
29 = "ADR só com vantagens é propaganda, não decisão."
```

```go name=adrs.go
package main

import (
	"fmt"
	"maps"
	"slices"
	"strings"
)

type ADR struct {
	Num            int
	Titulo, Status string
	Alts, Cons     []string
}

// docs/adr: um arquivo por decisão
var docs = map[int]ADR{}

func aceitar(a ADR) { docs[a.Num] = a }

// a decisão mudou: acrescenta, não edita
func substituir(velho int, novo ADR) {
	v := docs[velho]
	v.Status = fmt.Sprintf("substituído por %04d", novo.Num)
	docs[velho] = v
	aceitar(novo)
}

func checar(a ADR) {
	id := fmt.Sprintf("ADR %04d: falta ", a.Num)
	if len(a.Alts) < 2 {
		fmt.Println(id + "alternativa")
	}
	if !slices.ContainsFunc(a.Cons, func(c string) bool {
		return strings.HasPrefix(c, "−")
	}) {
		fmt.Println(id + "consequência negativa")
	}
}

func main() {
	opcoes := []string{"RabbitMQ", "Kafka"}
	aceitar(ADR{7, "RabbitMQ para eventos", "aceito", opcoes,
		[]string{"+ o time já opera",
			"− não guarda eventos já lidos"}})
	substituir(7, ADR{12, "Kafka para eventos", "aceito", opcoes,
		[]string{"+ reprocessa eventos",
			"− mais um cluster para operar"}})
	fmt.Println("docs/adr")
	for _, n := range slices.Sorted(maps.Keys(docs)) {
		a := docs[n]
		fmt.Printf("%04d %-22s %s\n", a.Num, a.Titulo, a.Status)
	}

	checar(ADR{13, "Cache no catálogo", "proposto",
		[]string{"Redis", "Caffeine"},
		[]string{"+ menos leituras no banco"}})
}
```

```output
docs/adr
0007 RabbitMQ para eventos  substituído por 0012
0012 Kafka para eventos     aceito
ADR 0013: falta consequência negativa
```

```notes
25 = "O 0007 fica, só muda o status: a história continua legível."
35 = "ADR só com vantagens é propaganda, não decisão."
```

```csharp name=adrs.cs
// docs/adr: um arquivo por decisão
var docs = new SortedDictionary<int, Adr>();

string[] opcoes = ["RabbitMQ", "Kafka"];
Aceitar(new(7, "RabbitMQ para eventos", "aceito", opcoes,
    ["+ o time já opera", "− não guarda eventos já lidos"]));
Substituir(7, new(12, "Kafka para eventos", "aceito", opcoes,
    ["+ reprocessa eventos", "− mais um cluster para operar"]));
Console.WriteLine("docs/adr");
foreach (var a in docs.Values)
{
    Console.WriteLine($"{a.Num:D4} {a.Titulo,-22} {a.Status}");
}

Checar(new(13, "Cache no catálogo", "proposto",
    ["Redis", "Caffeine"], ["+ menos leituras no banco"]));

void Aceitar(Adr a) => docs[a.Num] = a;

// a decisão mudou: acrescenta, não edita
void Substituir(int old, Adr novo)
{
    docs[old] = docs[old] with { Status = $"substituído por {novo.Num:D4}" };
    Aceitar(novo);
}

static void Checar(Adr a)
{
    var id = $"ADR {a.Num:D4}: falta ";
    if (a.Alts.Length < 2) Console.WriteLine(id + "alternativa");
    if (!a.Cons.Any(c => c.StartsWith('−')))
        Console.WriteLine(id + "consequência negativa");
}

record Adr(int Num, string Titulo, string Status, string[] Alts, string[] Cons);
```

```output
docs/adr
0007 RabbitMQ para eventos  substituído por 0012
0012 Kafka para eventos     aceito
ADR 0013: falta consequência negativa
```

```notes
23 = "O 0007 fica; só o status muda."
31 = "Só vantagens é propaganda."
```

```ruby name=adrs.rb
Adr = Data.define(:num, :titulo, :status, :alts, :cons)

# docs/adr: um arquivo por decisao
class Decisoes
  attr_reader :docs

  def initialize = @docs = {}

  def aceitar(adr) = @docs[adr.num] = adr

  # a decisao mudou: acrescenta, nao edita
  def substituir(velho, novo)
    status = format("substituido por %04d", novo.num)
    @docs[velho] = @docs.fetch(velho).with(status:)
    aceitar(novo)
  end
end

def checar(adr)
  prefixo = format("ADR %04d: falta ", adr.num)
  puts "#{prefixo}alternativa" if adr.alts.size < 2
  return if adr.cons.any? { |c| c.start_with?("-") }

  puts "#{prefixo}consequencia negativa"
end

alts = %w[RabbitMQ Kafka]
decisoes = Decisoes.new
decisoes.aceitar(Adr.new(7, "RabbitMQ para eventos", "aceito", alts,
                         ["+ o time ja opera",
                          "- nao guarda eventos ja lidos"]))
decisoes.substituir(7, Adr.new(12, "Kafka para eventos", "aceito", alts,
                               ["+ reprocessa eventos",
                                "- mais um cluster para operar"]))
puts "docs/adr"
decisoes.docs.each_value do |a|
  puts "#{format("%04d", a.num)} #{a.titulo.ljust(22)} #{a.status}"
end

checar(Adr.new(13, "Cache no catalogo", "proposto", %w[Redis Memcached],
               ["+ menos leituras no banco"]))
```

```output
docs/adr
0007 RabbitMQ para eventos  substituido por 0012
0012 Kafka para eventos     aceito
ADR 0013: falta consequencia negativa
```

```notes
14 = "O 0007 fica; só o status muda."
40 = "Só vantagens é propaganda."
```

## incidente-pr.txt

{{quiz:c1-incident-1}}

# Code review que melhora código e gente

- Como autor: PR pequeno, até umas 400 linhas, com o porquê e como testar, e reviso o meu diff antes de pedir revisão.
- Como revisor: respondo rápido e olho desenho e corretude primeiro, depois testes, depois legibilidade. Estilo é do formatador e do linter no CI.
- Rotulo a severidade (Bloqueante, sugestão, nit), explico o porquê e pergunto quando não sei. Três idas e voltas viram call de cinco minutos.
- Colega trava PR por estilo: converso em particular e levo o estilo para o formatador, combinado uma vez pelo time.

## ideia.md

```md
# Review que melhora código e gente
O revisor é um editor de livro: não reescreve do jeito dele e separa erro de preferência.
- **Autor**: PR pequeno (até umas 400 linhas), o porquê e como testar na descrição, e revisa o próprio diff antes.
- **Revisor**: responde rápido, porque PR parado bloqueia o autor.
- Ordem: **desenho e corretude** (concorrência, erros, limites), depois testes, depois legibilidade.
- Estilo é do formatador e do linter no **CI** (Continuous Integration, Integração Contínua).
- Rotulo a severidade (**Bloqueante**, sugestão, `nit:`), explico o porquê e pergunto quando não tenho certeza.
- Passou de três idas e voltas: vira call de cinco minutos.
```

```notes
5 = "Concorrência é o que o linter e os testes do caminho feliz não pegam."
```

```panel
kind = "table"
title = "Evite x Prefira"
header = ["Evite", "Prefira"]
rows = [
  ["\"Isso está errado.\"", "\"Bloqueante: duas requisições passam no exists e criam dois pagamentos. Um índice único resolve?\""],
  ["\"Eu faria diferente.\"", "\"nit: findOrNull poderia devolver Optional, não bloqueia.\""],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-review.txt

{{quiz:c2-incident-1}}

# Prazo é intervalo, não número

- Somar os prováveis quase nunca se cumpre: a cauda é à direita, os atrasos se somam e as folgas quase não aparecem. No exemplo, 21 dias têm 2% de chance.
- Estimo cada parte em três pontos, somo por Monte Carlo e prometo um percentil com a confiança: P50 em 27,5 dias, P85 em 31,5.
- Incerteza é a largura entre otimista e pessimista: um spike na tarefa mais larga estreita o intervalo inteiro.
- Não dou número na hora: peço um ou dois dias, decomponho, acho as incógnitas e volto com intervalo e confiança. Mudou algo, reestimo e aviso cedo.

## ideia.md

```md
# Prazo é intervalo
Estime cada tarefa em três pontos: otimista, provável, pessimista.
A cauda é à direita: atraso se acumula, adiantamento quase não vem.
Como ir ao aeroporto: você sai com folga para o dia de trânsito, não para os 40 minutos.
Some por **simulação de Monte Carlo** e prometa um percentil: "P85 em 31,5 dias".
Incerteza é a largura entre otimista e pessimista: um **spike** na mais larga estreita o intervalo inteiro.
```

```notes
5 = "Times maduros simulam com o próprio histórico de tempo por item (cycle time), em vez de pontos de história."
```

```panel
kind = "table"
title = "Provável x média, em dias"
caption = "A cauda puxa a média para a direita: a soma dos prováveis fica curta."
header = ["Tarefa", "Provável", "Média"]
rows = [
  ["integração com o adquirente", "5,0", "7,7"],
  ["webhooks e reconciliação", "4,0", "5,0"],
  ["observabilidade e alertas", "2,0", "2,3"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## Estimativa.java

```java
import java.util.*;

public class Estimativa {
    record Tarefa(double oti, double prov, double pess) {
        // sorteio numa distribuição triangular
        double sortear(Random rnd) {
            double a = oti, c = prov, b = pess;
            double u = rnd.nextDouble();
            double f = (c - a) / (b - a);
            return u < f
                ? a + Math.sqrt(u * (b - a) * (c - a))
                : b - Math.sqrt((1 - u) * (b - a)
                    * (b - c));
        }
    }

    public static void main(String[] args) {
        List<Tarefa> projeto = List.of(
            new Tarefa(2, 3, 6), new Tarefa(3, 4, 8),
            new Tarefa(3, 5, 15),   // adquirente
            new Tarefa(2, 4, 9), new Tarefa(1, 2, 4),
            new Tarefa(2, 3, 7));
        double prov = 0;
        for (Tarefa t : projeto) prov += t.prov();

        int n = 100_000, cumpre = 0;
        double[] tot = new double[n];
        Random rnd = new Random(42);   // semente fixa
        for (int i = 0; i < n; i++) {
            for (Tarefa t : projeto)
                tot[i] += t.sortear(rnd);
            if (tot[i] <= prov) cumpre++;
        }
        Arrays.sort(tot);
        Locale br = Locale.of("pt", "BR");
        System.out.printf(br,
            "soma dos prováveis: %.0f dias%n", prov);
        System.out.printf(br,
            "chance de cumprir:  %.0f%%%n",
            100.0 * cumpre / n);
        for (int p : new int[] {50, 85, 95})
            System.out.printf(br, "P%d: %.1f dias%n",
                p, tot[n * p / 100]);
    }
}
```

```output
soma dos prováveis: 21 dias
chance de cumprir:  2%
P50: 27,5 dias
P85: 31,5 dias
P95: 33,8 dias
```

```notes
10 = "Sorteio numa triangular: simples e suficiente para estimativa. Não é preciso decorar a fórmula."
28 = "Semente fixa: a mesma saída a cada execução."
43 = "Percentil é uma posição no vetor ordenado: o P85 é o total que 85% das simulações não passaram."
```

```kotlin name=estimativa.kt
import java.util.Locale
import java.util.Random
import kotlin.math.sqrt

data class Tarefa(val oti: Double, val prov: Double,
    val pess: Double) {
    // sorteio numa distribuição triangular
    fun sortear(rnd: Random): Double {
        val u = rnd.nextDouble()
        val f = (prov - oti) / (pess - oti)
        return if (u < f)
            oti + sqrt(u * (pess - oti) * (prov - oti))
        else
            pess - sqrt((1 - u) * (pess - oti) * (pess - prov))
    }
}

fun main() {
    val projeto = listOf(
        Tarefa(2.0, 3.0, 6.0), Tarefa(3.0, 4.0, 8.0),
        Tarefa(3.0, 5.0, 15.0), // adquirente
        Tarefa(2.0, 4.0, 9.0), Tarefa(1.0, 2.0, 4.0),
        Tarefa(2.0, 3.0, 7.0))
    val prov = projeto.sumOf { it.prov }

    val n = 100_000
    val rnd = Random(42) // semente fixa
    val tot = DoubleArray(n) {
        projeto.fold(0.0) { soma, t -> soma + t.sortear(rnd) }
    }
    val cumpre = tot.count { it <= prov }
    tot.sort()
    val br = Locale.of("pt", "BR")
    fun dizer(texto: String, vararg args: Any) =
        println(texto.format(br, *args))
    dizer("soma dos prováveis: %.0f dias", prov)
    dizer("chance de cumprir:  %.0f%%", 100.0 * cumpre / n)
    for (p in listOf(50, 85, 95))
        dizer("P%d: %.1f dias", p, tot[n * p / 100])
}
```

```output
soma dos prováveis: 21 dias
chance de cumprir:  2%
P50: 27,5 dias
P85: 31,5 dias
P95: 33,8 dias
```

```notes
8 = "Sorteio numa triangular: simples e suficiente para estimativa. Não é preciso decorar a fórmula."
27 = "Semente fixa: a mesma saída a cada execução."
39 = "Percentil é uma posição no vetor ordenado: o P85 é o total que 85% das simulações não passaram."
```

```python name=estimativa.py
import random
from dataclasses import dataclass


@dataclass
class Tarefa:
    oti: float
    prov: float
    pess: float

    # sorteio numa distribuição triangular
    def sortear(self, rnd):
        return rnd.triangular(self.oti, self.pess, self.prov)


projeto = [
    Tarefa(2, 3, 6), Tarefa(3, 4, 8),
    Tarefa(3, 5, 15),  # adquirente
    Tarefa(2, 4, 9), Tarefa(1, 2, 4),
    Tarefa(2, 3, 7),
]
prov = sum(t.prov for t in projeto)

n = 100_000
rnd = random.Random(7)  # semente fixa
tot = sorted(sum(t.sortear(rnd) for t in projeto) for _ in range(n))
cumpre = sum(x <= prov for x in tot)


def br(v, casas):
    return f"{v:.{casas}f}".replace(".", ",")


print(f"soma dos prováveis: {prov} dias")
print(f"chance de cumprir:  {br(100 * cumpre / n, 0)}%")
for p in (50, 85, 95):
    print(f"P{p}: {br(tot[n * p // 100], 1)} dias")
```

```output
soma dos prováveis: 21 dias
chance de cumprir:  2%
P50: 27,5 dias
P85: 31,5 dias
P95: 33,8 dias
```

```notes
13 = "Sorteio numa triangular: simples e suficiente para estimativa. `triangular` já vem na biblioteca padrão."
25 = "Semente fixa: a mesma saída a cada execução."
37 = "Percentil é uma posição na lista ordenada: o P85 é o total que 85% das simulações não passaram."
```

```typescript name=estimativa.ts
type Tarefa = { oti: number; prov: number; pess: number };

// gerador com semente (mulberry32): números em [0, 1)
function semeado(semente: number): () => number {
  return () => {
    semente = (semente + 0x6d2b79f5) | 0;
    let t = Math.imul(semente ^ (semente >>> 15), 1 | semente);
    t ^= t + Math.imul(t ^ (t >>> 7), 61 | t);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

// sorteio numa distribuição triangular
function sortear(k: Tarefa, rnd: () => number): number {
  const a = k.oti, c = k.prov, b = k.pess;
  const u = rnd();
  return u < (c - a) / (b - a)
    ? a + Math.sqrt(u * (b - a) * (c - a))
    : b - Math.sqrt((1 - u) * (b - a) * (b - c));
}

const tarefa = (oti: number, prov: number,
    pess: number): Tarefa => ({ oti, prov, pess });
const projeto = [
  tarefa(2, 3, 6), tarefa(3, 4, 8),
  tarefa(3, 5, 15), // adquirente
  tarefa(2, 4, 9), tarefa(1, 2, 4),
  tarefa(2, 3, 7),
];
const prov = projeto.reduce((s, k) => s + k.prov, 0);

const n = 100_000;
let cumpre = 0;
const tot = new Float64Array(n);
const rnd = semeado(2026); // semente fixa
for (let i = 0; i < n; i++) {
  for (const k of projeto) tot[i] += sortear(k, rnd);
  if (tot[i] <= prov) cumpre++;
}
tot.sort();
const dias = (v: number) => v.toFixed(1).replace(".", ",");
console.log(`soma dos prováveis: ${prov} dias`);
console.log(`chance de cumprir:  ${(100 * cumpre / n).toFixed(0)}%`);
for (const p of [50, 85, 95])
  console.log(`P${p}: ${dias(tot[(n * p) / 100])} dias`);
```

```output
soma dos prováveis: 21 dias
chance de cumprir:  2%
P50: 27,5 dias
P85: 31,5 dias
P95: 33,8 dias
```

```notes
14 = "Sorteio numa triangular: simples e suficiente para estimativa. Não é preciso decorar a fórmula."
35 = "Semente fixa: a mesma saída a cada execução. `Math.random()` não aceita semente, por isso o gerador está escrito aqui."
45 = "Percentil é uma posição no vetor ordenado: o P85 é o total que 85% das simulações não passaram."
```

```go name=estimativa.go
package main

import (
	"fmt"
	"math"
	"math/rand/v2"
	"slices"
)

type Tarefa struct{ Oti, Prov, Pess float64 }

// sorteio numa distribuição triangular
func (t Tarefa) Sortear(rnd *rand.Rand) float64 {
	a, c, b := t.Oti, t.Prov, t.Pess
	u := rnd.Float64()
	if u < (c-a)/(b-a) {
		return a + math.Sqrt(u*(b-a)*(c-a))
	}
	return b - math.Sqrt((1-u)*(b-a)*(b-c))
}

func main() {
	projeto := []Tarefa{
		{2, 3, 6}, {3, 4, 8},
		{3, 5, 15}, // adquirente
		{2, 4, 9}, {1, 2, 4},
		{2, 3, 7},
	}
	prov := 0.0
	for _, t := range projeto {
		prov += t.Prov
	}

	const n = 100_000
	cumpre := 0
	tot := make([]float64, n)
	rnd := rand.New(rand.NewPCG(7, 0)) // semente fixa
	for i := range tot {
		for _, t := range projeto {
			tot[i] += t.Sortear(rnd)
		}
		if tot[i] <= prov {
			cumpre++
		}
	}
	slices.Sort(tot)
	fmt.Printf("soma dos prováveis: %.0f dias\n", prov)
	fmt.Printf("chance de cumprir:  %.0f%%\n",
		100*float64(cumpre)/n)
	for _, p := range []int{50, 85, 95} {
		d := int(math.Round(tot[n*p/100] * 10))
		fmt.Printf("P%d: %d,%d dias\n", p, d/10, d%10)
	}
}
```

```output
soma dos prováveis: 21 dias
chance de cumprir:  2%
P50: 27,5 dias
P85: 31,5 dias
P95: 33,8 dias
```

```notes
13 = "Sorteio numa triangular: simples e suficiente para estimativa. Não é preciso decorar a fórmula."
37 = "Semente fixa: a mesma saída a cada execução."
51 = "Percentil é uma posição no slice ordenado: o P85 é o total que 85% das simulações não passaram."
```

```csharp name=estimativa.cs
using System.Globalization;

Tarefa[] projeto = [
    new(2, 3, 6), new(3, 4, 8),
    new(3, 5, 15),   // adquirente
    new(2, 4, 9), new(1, 2, 4),
    new(2, 3, 7)];
var prov = projeto.Sum(t => t.Prov);

var rnd = new Random(42);   // semente fixa
var tot = new double[100_000];
for (var i = 0; i < tot.Length; i++)
{
    tot[i] = projeto.Sum(t => t.Sortear(rnd));
}
var cumpre = tot.Count(t => t <= prov);
Array.Sort(tot);

var cultura = CultureInfo.GetCultureInfo("pt-BR");
void Print(FormattableString s) => Console.WriteLine(s.ToString(cultura));
Print($"soma dos prováveis: {prov:F0} dias");
Print($"chance de cumprir:  {100.0 * cumpre / tot.Length:F0}%");
foreach (var p in new[] { 50, 85, 95 })
{
    Print($"P{p}: {tot[tot.Length * p / 100]:F1} dias");
}

record Tarefa(double Oti, double Prov, double Pess)
{
    // sorteio numa distribuição triangular
    public double Sortear(Random rnd)
    {
        var (a, c, b) = (Oti, Prov, Pess);
        var u = rnd.NextDouble();
        return u < (c - a) / (b - a)
            ? a + Math.Sqrt(u * (b - a) * (c - a))
            : b - Math.Sqrt((1 - u) * (b - a) * (b - c));
    }
}
```

```output
soma dos prováveis: 21 dias
chance de cumprir:  2%
P50: 27,5 dias
P85: 31,5 dias
P95: 33,8 dias
```

```notes
10 = "Semente fixa: a mesma saída em toda execução."
25 = "Percentil é posição no vetor ordenado: P85 é o total que 85% das simulações não passaram."
36 = "Sorteio triangular: simples e suficiente para estimativa. Não precisa decorar a fórmula."
```

```ruby name=estimativa.rb
Tarefa = Data.define(:oti, :prov, :pess) do
  # sorteio numa distribuicao triangular
  def sortear(rng)
    u = rng.rand
    return oti + lado(u, prov - oti) if u < corte

    pess - lado(1 - u, pess - prov)
  end

  private

  def corte = (prov - oti).fdiv(pess - oti)

  def lado(parte, largura) = Math.sqrt(parte * (pess - oti) * largura)
end

projeto = [
  Tarefa.new(2, 3, 6), Tarefa.new(3, 4, 8),
  Tarefa.new(3, 5, 15), # adquirente
  Tarefa.new(2, 4, 9), Tarefa.new(1, 2, 4),
  Tarefa.new(2, 3, 7)
]
prov = projeto.sum(&:prov)

rodadas = 100_000
rng = Random.new(42) # semente fixa
totais = Array.new(rodadas) { projeto.sum { |t| t.sortear(rng) } }.sort
cumpre = totais.count { |x| x <= prov }

puts "soma dos provaveis: #{prov} dias"
puts "chance de cumprir:  #{format("%.0f", 100.0 * cumpre / rodadas)}%"
[50, 85, 95].each do |p|
  puts "P#{p}: #{format("%.1f", totais[rodadas * p / 100]).tr(".", ",")} dias"
end
```

```output
soma dos provaveis: 21 dias
chance de cumprir:  2%
P50: 27,4 dias
P85: 31,5 dias
P95: 33,8 dias
```

```notes
4 = "Ruby não traz sorteio triangular pronto: inverter a distribuição leva poucas linhas."
26 = "Semente fixa: a mesma saída a cada execução."
33 = "Percentil é uma posição na lista ordenada: o P85 é o total que 85% das simulações não passaram."
```

```panel
kind = "bars"
title = "Spike no adquirente: 3/5/15 vira 4/5/7, mais 2 dias de spike"
caption = "Mesmo pagando 2 dias de spike, o P85 cai e o intervalo estreita."
unit = "dias"
items = [
  { label = "P85 antes", value = 31.5, color = "erro", text = "31,5" },
  { label = "P85 depois", value = 29.9, color = "ok", text = "29,9" },
  { label = "largura P10 a P95 antes", value = 10.6, color = "erro", text = "10,6" },
  { label = "largura P10 a P95 depois", value = 7.3, color = "ok", text = "7,3" },
]
```

## incidente-data.txt

{{quiz:c3-incident-1}}

# Risk storming: achar os riscos juntos

- Cada risco recebe impacto vezes chance, de 1 a 3 cada, marcado no diagrama da arquitetura.
- Cada pessoa dá a nota sozinha primeiro, um tema por rodada; depois falamos das diferenças.
- Para nota alta levo uma mitigação com o custo, e quem paga escolhe.

## ideia.md

```md
# Risk storming
- **Risco** = impacto (1 a 3) × chance (1 a 3): 1 a 2 baixo, 3 a 4 médio, 6 a 9 alto.
- **Um tema por rodada**: disponibilidade, depois segurança. Um número só de "risco" mistura coisas com consertos diferentes.
- **Sozinho primeiro**: cada pessoa marca o diagrama antes de qualquer conversa, para a voz alta não fixar os números.
- **Consenso**: falem de onde as notas divergem e de onde só uma pessoa viu algo. Nunca tirem a média para sumir com isso.
- Tecnologia que ninguém na sala já operou leva 9.
- **Mitigação**: o que baixa a nota e quanto custa. Os stakeholders (interessados) decidem o que pagar.
- Rode de novo quando uma mudança mexer no desenho: nova dependência, funcionalidade grande.
```

```panel
kind = "table"
title = "Os três momentos"
header = ["Momento", "Quem", "Sai"]
rows = [
  ["identificar", "cada um, sozinho", "marcas no diagrama"],
  ["acordar", "o grupo", "uma nota por risco"],
  ["mitigar", "time e stakeholders", "ações com custo"],
]
```

## Riscos.java

```java
import java.util.List;

public class Riscos {
    record Voto(String quem, int impacto, int chance) {
        int nota() { return impacto * chance; }
    }

    static void relatar(String parte, List<Voto> votos) {
        int menor = 9, maior = 1;
        for (Voto v : votos) {
            menor = Math.min(menor, v.nota());
            maior = Math.max(maior, v.nota());
        }
        String passo = maior - menor >= 3 ? "discutir" : "de acordo";
        System.out.printf("%-8s %d a %d: %s%n",
            parte, menor, maior, passo);
    }

    public static void main(String[] args) {
        relatar("gateway", List.of(
            new Voto("Ana", 3, 1), new Voto("Bia", 3, 1),
            new Voto("Caio", 2, 2)));
        relatar("busca", List.of(
            new Voto("Ana", 1, 2), new Voto("Bia", 2, 1),
            new Voto("Caio", 3, 3)));
    }
}
```

```output
gateway  3 a 4: de acordo
busca    2 a 9: discutir
```

```notes
14 = "Diferença grande entre pessoas é onde a conversa começa, não um número para alisar."
```

```kotlin name=riscos.kt
data class Voto(val quem: String, val impacto: Int,
    val chance: Int) {
    val nota get() = impacto * chance
}

fun relatar(parte: String, votos: List<Voto>) {
    val menor = votos.minOf { it.nota }
    val maior = votos.maxOf { it.nota }
    val passo = if (maior - menor >= 3) "discutir" else "de acordo"
    println("%-8s %d a %d: %s".format(parte, menor, maior, passo))
}

fun main() {
    relatar("gateway", listOf(
        Voto("Ana", 3, 1), Voto("Bia", 3, 1),
        Voto("Caio", 2, 2)))
    relatar("busca", listOf(
        Voto("Ana", 1, 2), Voto("Bia", 2, 1),
        Voto("Caio", 3, 3)))
}
```

```output
gateway  3 a 4: de acordo
busca    2 a 9: discutir
```

```notes
9 = "Diferença grande entre pessoas é onde a conversa começa, não um número para alisar."
```

```python name=riscos.py
from dataclasses import dataclass


@dataclass
class Voto:
    quem: str
    impacto: int
    chance: int

    @property
    def nota(self):
        return self.impacto * self.chance


def relatar(parte, votos):
    notas = [v.nota for v in votos]
    menor, maior = min(notas), max(notas)
    passo = "discutir" if maior - menor >= 3 else "de acordo"
    print(f"{parte:<8} {menor} a {maior}: {passo}")


relatar("gateway", [
    Voto("Ana", 3, 1), Voto("Bia", 3, 1),
    Voto("Caio", 2, 2)])
relatar("busca", [
    Voto("Ana", 1, 2), Voto("Bia", 2, 1),
    Voto("Caio", 3, 3)])
```

```output
gateway  3 a 4: de acordo
busca    2 a 9: discutir
```

```notes
17 = "Diferença grande entre pessoas é onde a conversa começa, não um número para alisar."
```

```typescript name=riscos.ts
type Voto = {
  quem: string;
  impacto: number;
  chance: number;
};

function relatar(parte: string, votos: Voto[]) {
  const notas = votos.map(
    (v) => v.impacto * v.chance);
  const menor = Math.min(...notas);
  const maior = Math.max(...notas);
  const passo = maior - menor >= 3 ? "discutir" : "de acordo";
  console.log(`${parte.padEnd(8)} ${menor} a ${maior}: ${passo}`);
}

const voto = (quem: string, impacto: number,
    chance: number): Voto =>
  ({ quem, impacto, chance });
relatar("gateway", [
  voto("Ana", 3, 1), voto("Bia", 3, 1),
  voto("Caio", 2, 2)]);
relatar("busca", [
  voto("Ana", 1, 2), voto("Bia", 2, 1),
  voto("Caio", 3, 3)]);
```

```output
gateway  3 a 4: de acordo
busca    2 a 9: discutir
```

```notes
12 = "Diferença grande entre pessoas é onde a conversa começa, não um número para alisar."
```

```go name=riscos.go
package main

import "fmt"

type Voto struct {
	Quem            string
	Impacto, Chance int
}

func (v Voto) Nota() int { return v.Impacto * v.Chance }

func relatar(parte string, votos []Voto) {
	menor, maior := 9, 1
	for _, v := range votos {
		menor = min(menor, v.Nota())
		maior = max(maior, v.Nota())
	}
	passo := "de acordo"
	if maior-menor >= 3 {
		passo = "discutir"
	}
	fmt.Printf("%-8s %d a %d: %s\n", parte, menor, maior, passo)
}

func main() {
	relatar("gateway", []Voto{
		{"Ana", 3, 1}, {"Bia", 3, 1}, {"Caio", 2, 2}})
	relatar("busca", []Voto{
		{"Ana", 1, 2}, {"Bia", 2, 1}, {"Caio", 3, 3}})
}
```

```output
gateway  3 a 4: de acordo
busca    2 a 9: discutir
```

```notes
19 = "Diferença grande entre pessoas é onde a conversa começa, não um número para alisar."
```

```csharp name=riscos.cs
Relatar("gateway", [
    new("Ana", 3, 1), new("Bia", 3, 1), new("Caio", 2, 2)]);
Relatar("busca", [
    new("Ana", 1, 2), new("Bia", 2, 1), new("Caio", 3, 3)]);

static void Relatar(string parte, Vote[] votos)
{
    var menor = votos.Min(v => v.Nota);
    var maior = votos.Max(v => v.Nota);
    var passo = maior - menor >= 3 ? "discutir" : "de acordo";
    Console.WriteLine($"{parte,-8} {menor} a {maior}: {passo}");
}

record Vote(string Quem, int Impacto, int Chance)
{
    public int Nota => Impacto * Chance;
}
```

```output
gateway  3 a 4: de acordo
busca    2 a 9: discutir
```

```notes
10 = "Grande diferença entre pessoas é onde começa a conversa, não um número para alisar."
```

```ruby name=riscos.rb
Voto = Data.define(:quem, :impacto, :chance) do
  def nota = impacto * chance
end

def relatar(parte, votos)
  menor, maior = votos.map(&:nota).minmax
  passo = maior - menor >= 3 ? "discutir" : "de acordo"
  puts "#{parte.ljust(8)} #{menor} a #{maior}: #{passo}"
end

relatar("gateway", [
          Voto.new("Ana", 3, 1), Voto.new("Bia", 3, 1),
          Voto.new("Caio", 2, 2)
        ])
relatar("busca", [
          Voto.new("Ana", 1, 2), Voto.new("Bia", 2, 1),
          Voto.new("Caio", 3, 3)
        ])
```

```output
gateway  3 a 4: de acordo
busca    2 a 9: discutir
```

```notes
6 = "Diferença grande entre pessoas é onde a conversa começa, não um número para alisar."
```

## incidente-sessao-risco.log

{{quiz:c4-incident-2}}

# Como as decisões se perdem

- Decisão que ninguém acha, ou cujo porquê ninguém sabe, volta para a reunião.
- O registro guarda o porquê, inclusive o motivo de negócio, e as mensagens levam um link para ele.
- Decido quando esperar começa a travar, e escrevo o que reabriria o assunto.

## ideia.md

```md
# Quatro jeitos de perder uma decisão
- **Nunca tomada**: adiada por medo de errar. Decida quando souber o bastante e antes de o time travar: o último momento responsável.
- **Tomada várias vezes**: o registro diz o quê, não o porquê. Escreva o motivo, inclusive o de negócio (custo, prazo de lançamento, usuários).
- **Perdida numa conversa**: mora num e-mail ou num chat. Mantenha um registro só; mande o link e uma linha, nunca uma cópia.
- **Carimbo**: escrito depois do código, com uma alternativa só. O ponto são as alternativas e os custos.
- A **condição de revisão** nomeia o fato que nos faria decidir de novo.
```

```panel
kind = "table"
title = "Sintoma e conserto"
header = ["Sintoma", "Conserto"]
rows = [
  ["mesmo debate, terceira vez", "escreva o porquê e quando revisar"],
  ["duas versões da regra", "um registro, links no resto"],
  ["time esperando um sim", "decida com o que se sabe hoje"],
]
```

## incidente-config.log

{{quiz:c5-incident-1}}

# Mais fundo: o que o entrevistador cava

- Data fixa faz o escopo variar: defino a menor versão que atende o objetivo da data, vejo se o P85 dela cabe, deixo a fase 2 por escrito e combino pontos de controle.
- Atraso no meio: aviso já, com o novo intervalo e as alavancas e o custo de cada uma. Quem escolhe é o negócio; depois, a retrospectiva procura por que a estimativa errou.
- Gente nova perto do fim raramente ajuda: aprende com o tempo de quem já está. A exceção é quem já conhece a parte travada.
- História de liderança vai no STAR: contexto com números, a minha responsabilidade, o que eu fiz e o efeito medido, não "e deu certo".

## incidente-atraso.txt

{{quiz:c4-incident-1}}

## entrevista.md

```md
# Data fixa e a história certa
- Escopo, prazo e pessoas: travou um, outro cede. Data fixa pede **escopo variável**.
- O restaurante com a hora do jantar marcada não atrasa: tira do cardápio o prato que não vai dar tempo.
- Defino a versão mínima que atende o objetivo da data e vejo se o P85 dela cabe. A fase 2 fica por escrito.
- Gente nova no fim aprende o contexto com o tempo de quem já está. Exceção: quem conhece a parte travada.
- História de liderança vai no **STAR** (Situation, Task, Action, Result: Situação, Tarefa, Ação, Resultado).
- O erro comum: gastar o tempo na situação e terminar em "e deu certo".
- Em mentoria, o Resultado é observável: o que a pessoa passou a fazer sem você.
```

```notes
6 = "A Ação vai na 1ª pessoa: os dados que reuni, as conversas um a um, o protótipo, o ADR."
```

```panel
kind = "table"
title = "Uma história em STAR"
header = ["Parte", "Exemplo"]
rows = [
  ["Situação", "eventos de pagamento se perdiam: 3 divergências de conciliação no trimestre"],
  ["Tarefa", "eu conduzia a decisão de como publicar os eventos"],
  ["Ação", "protótipo do outbox, conversa com o time de dados, ADR com as alternativas"],
  ["Resultado", "zero divergências em dois trimestres; chamaria o time de dados mais cedo"],
]
```
