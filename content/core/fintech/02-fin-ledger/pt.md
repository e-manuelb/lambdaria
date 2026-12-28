+++
title = "Ledger e reconciliação"
npc = "Dona Razão"
hello = [
  "Neste cartório, nada se apaga. Nada.",
  "Deixe a borracha na porta e pegue a caneta. Vou te mostrar por quê.",
]
after = "Errou? Lança um estorno. Borracha aqui é proibida."

[techniques.double-entry]
name = "Partidas dobradas"
desc = "Todo lançamento tem pernas que somam zero, e o saldo é a soma delas."

[techniques.reversal-entry]
name = "Lançamento de estorno"
desc = "Corrige o livro com uma linha nova de pernas invertidas, sem editar nem apagar."

[techniques.reconciliation]
name = "Reconciliação"
desc = "Livro contra extrato todo dia; cada diferença vira lançamento explicado ou pendência."
+++

# O lançamento que soma zero

- Todo lançamento tem duas ou mais pernas que somam zero, por moeda: o dinheiro só muda de conta.
- Débito é positivo e crédito é negativo. Ativo e despesa crescem com débito, passivo e receita com crédito.
- A carteira do cliente é passivo: é dinheiro que a empresa deve a ele, e o ativo do outro lado é o banco.

## ideia.md

```md
# O lançamento que soma zero
- Dinheiro não aparece nem some. Como baldes com régua: tirar 1 litro de um é pôr 1 litro no outro.
- Cada lançamento tem duas ou mais **pernas**, e a soma delas é **zero**, por moeda.
- Convenção daqui: **débito positivo**, **crédito negativo**.
- Ativo e despesa crescem com débito. Passivo e receita, com crédito.
- A carteira da Ana é **passivo**: é dinheiro que devemos a ela. O banco é o ativo do outro lado.
- Valores em **inteiro de 64 bits** de centavos: assim "soma zero" é uma conta exata.
```

```notes
6 = "A soma das carteiras é o dinheiro de clientes que seguramos. Na Europa, a lei exige protegê-lo à parte (safeguarding)."
7 = "Com ponto flutuante, pernas balanceadas podem somar 1e-17. O porquê está na aula do Seu Centavo."
```

```panel
kind = "table"
title = "Os quatro tipos de conta"
header = ["Tipo", "O que é", "Cresce com", "Exemplo"]
rows = [
  ["Ativo", "o que a empresa tem", "débito", "dinheiro no banco"],
  ["Passivo", "o que a empresa deve", "crédito", "carteira do cliente"],
  ["Receita", "o que a empresa ganha", "crédito", "tarifas"],
  ["Despesa", "o que a empresa gasta", "débito", "taxa do adquirente"],
]
```

## Ledger.java

```java
import java.util.*;

public class Ledger {
    // débito +, crédito -, em centavos
    record Perna(String conta, long centavos) {}
    static List<List<Perna>> diario = new ArrayList<>();

    static void lancar(Perna... pernas) {
        long soma = 0;
        for (Perna p : pernas) soma += p.centavos();
        if (soma != 0) throw new IllegalArgumentException(
            "desbalanceado, soma " + soma);
        diario.add(List.of(pernas)); // só acrescenta
    }

    static long saldo(String conta) {
        return diario.stream().flatMap(List::stream)
            .filter(p -> p.conta().equals(conta))
            .mapToLong(Perna::centavos).sum();
    }

    static Perna p(String conta, long c) {
        return new Perna(conta, c);
    }

    public static void main(String[] args) {
        // Ana deposita; pix-7: 30,00 e tarifa 1,00
        lancar(p("banco", 10_000), p("ana", -10_000));
        lancar(p("ana", 3_100), p("bruno", -3_000),
               p("tarifas", -100));
        try {
            lancar(p("banco", 500), p("tarifas", -400));
        } catch (IllegalArgumentException e) {
            var msg = e.getMessage();
            System.out.println("recusado: " + msg);
        }
        System.out.println("diário: " + diario.size());
        var contas = List.of("banco", "ana",
            "bruno", "tarifas");
        for (var c : contas)
            System.out.println(c + ": " + saldo(c));
    }
}
```

```output
recusado: desbalanceado, soma 100
diário: 2
banco: 10000
ana: -6900
bruno: -3000
tarifas: -100
```

```notes
29 = "Três pernas, soma zero: 3.100 - 3.000 - 100."
41 = "Negativo é crédito: a empresa deve à Ana, e a conta fecha em zero."
```

```kotlin name=ledger.kt
// débito +, crédito -, em centavos
data class Perna(val conta: String, val centavos: Long)

val diario = mutableListOf<List<Perna>>()

fun lancar(vararg pernas: Perna) {
    val soma = pernas.sumOf { it.centavos }
    require(soma == 0L) { "desbalanceado, soma $soma" }
    diario.add(pernas.toList()) // só acrescenta
}

fun saldo(conta: String): Long =
    diario.flatten()
        .filter { it.conta == conta }
        .sumOf { it.centavos }

fun p(conta: String, c: Long) = Perna(conta, c)

fun main() {
    // Ana deposita; pix-7: 30,00 e tarifa 1,00
    lancar(p("banco", 10_000), p("ana", -10_000))
    lancar(p("ana", 3_100), p("bruno", -3_000),
           p("tarifas", -100))
    try {
        lancar(p("banco", 500), p("tarifas", -400))
    } catch (e: IllegalArgumentException) {
        println("recusado: ${e.message}")
    }
    println("diário: ${diario.size}")
    for (c in listOf("banco", "ana", "bruno", "tarifas"))
        println("$c: ${saldo(c)}")
}
```

```output
recusado: desbalanceado, soma 100
diário: 2
banco: 10000
ana: -6900
bruno: -3000
tarifas: -100
```

```notes
22 = "Três pernas, soma zero: 3.100 - 3.000 - 100."
30 = "Negativo é crédito: a empresa deve à Ana, e a conta fecha em zero."
```

```python name=ledger.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Perna:  # débito +, crédito -, em centavos
    conta: str
    centavos: int


diario = []


def lancar(*pernas):
    soma = sum(p.centavos for p in pernas)
    if soma != 0:
        raise ValueError(f"desbalanceado, soma {soma}")
    diario.append(pernas)  # só acrescenta


def saldo(conta):
    return sum(p.centavos
               for pernas in diario for p in pernas
               if p.conta == conta)


p = Perna
# Ana deposita; pix-7: 30,00 e tarifa 1,00
lancar(p("banco", 10_000), p("ana", -10_000))
lancar(p("ana", 3_100), p("bruno", -3_000),
       p("tarifas", -100))
try:
    lancar(p("banco", 500), p("tarifas", -400))
except ValueError as erro:
    print(f"recusado: {erro}")
print(f"diário: {len(diario)}")
for c in ["banco", "ana", "bruno", "tarifas"]:
    print(f"{c}: {saldo(c)}")
```

```output
recusado: desbalanceado, soma 100
diário: 2
banco: 10000
ana: -6900
bruno: -3000
tarifas: -100
```

```notes
30 = "Três pernas, soma zero: 3.100 - 3.000 - 100."
36 = "Negativo é crédito: a empresa deve à Ana, e o livro fecha em zero."
```

```go name=ledger.go
package main

import (
	"fmt"
	"slices"
)

// débito +, crédito -, em centavos
type Perna struct {
	conta    string
	centavos int64
}

var diario [][]Perna

func lancar(pernas ...Perna) error {
	var soma int64
	for _, l := range pernas {
		soma += l.centavos
	}
	if soma != 0 {
		return fmt.Errorf("desbalanceado, soma %d", soma)
	}
	diario = append(diario, slices.Clone(pernas)) // só acrescenta
	return nil
}

func saldo(conta string) (total int64) {
	for _, lancamento := range diario {
		for _, l := range lancamento {
			if l.conta == conta {
				total += l.centavos
			}
		}
	}
	return total
}

func must(err error) {
	if err != nil {
		panic(err)
	}
}

func main() {
	// Ana deposita; pix-7: 30,00 e tarifa 1,00
	must(lancar(Perna{"banco", 10_000}, Perna{"ana", -10_000}))
	must(lancar(Perna{"ana", 3_100}, Perna{"bruno", -3_000},
		Perna{"tarifas", -100}))
	err := lancar(Perna{"banco", 500}, Perna{"tarifas", -400})
	if err != nil {
		fmt.Println("recusado:", err)
	}
	fmt.Println("diário:", len(diario))
	for _, a := range []string{"banco", "ana", "bruno", "tarifas"} {
		fmt.Printf("%s: %d\n", a, saldo(a))
	}
}
```

```output
recusado: desbalanceado, soma 100
diário: 2
banco: 10000
ana: -6900
bruno: -3000
tarifas: -100
```

```notes
49 = "Três pernas, soma zero: 3.100 - 3.000 - 100."
56 = "Negativo é crédito: a empresa deve à Ana, e a conta fecha em zero."
```

```typescript name=ledger.ts
// débito +, crédito -, em centavos
type Perna = Readonly<{ conta: string; v: bigint }>;
const diario: (readonly Perna[])[] = [];

function lancar(...pernas: Perna[]) {
  const soma = pernas.reduce((s, p) => s + p.v, 0n);
  if (soma !== 0n)
    throw new Error("desbalanceado, soma " + soma);
  diario.push(Object.freeze(pernas)); // só acrescenta
}

function saldo(conta: string) {
  return diario.flat()
    .filter((p) => p.conta === conta)
    .reduce((s, p) => s + p.v, 0n);
}

const p = (conta: string, v: bigint) => ({ conta, v });

// Ana deposita; pix-7: 30,00 e tarifa 1,00
lancar(p("banco", 10_000n), p("ana", -10_000n));
lancar(p("ana", 3_100n), p("bruno", -3_000n),
  p("tarifas", -100n));
try {
  lancar(p("banco", 500n), p("tarifas", -400n));
} catch (e) {
  if (e instanceof Error)
    console.log("recusado: " + e.message);
}
console.log("diário: " + diario.length);
for (const c of ["banco", "ana", "bruno", "tarifas"])
  console.log(c + ": " + saldo(c));
```

```output
recusado: desbalanceado, soma 100
diário: 2
banco: 10000
ana: -6900
bruno: -3000
tarifas: -100
```

```notes
23 = "Três pernas, soma zero: 3.100 - 3.000 - 100."
32 = "Negativo é crédito: a empresa deve à Ana, e o livro fecha em zero."
```

```csharp name=Ledger.cs
// débito +, crédito -, em centavos
var diario = new List<Perna[]>(); // só acrescenta

// Ana deposita; pix-7: 30,00 e tarifa 1,00
Lancar(P("banco", 10_000), P("ana", -10_000));
Lancar(P("ana", 3_100), P("bruno", -3_000),
    P("tarifas", -100));
try
{
    Lancar(P("banco", 500), P("tarifas", -400));
}
catch (ArgumentException e)
{
    Console.WriteLine($"recusado: {e.Message}");
}
Console.WriteLine($"diário: {diario.Count}");
foreach (var a in new[] { "banco", "ana", "bruno", "tarifas" })
    Console.WriteLine($"{a}: {Saldo(a)}");

void Lancar(params Perna[] pernas)
{
    var soma = pernas.Sum(l => l.Centavos);
    if (soma != 0)
        throw new ArgumentException($"desbalanceado, soma {soma}");
    diario.Add(pernas);
}

long Saldo(string conta) =>
    diario.SelectMany(pernas => pernas)
        .Where(l => l.Conta == conta)
        .Sum(l => l.Centavos);

static Perna P(string conta, long centavos) => new(conta, centavos);

record Perna(string Conta, long Centavos);
```

```output
recusado: desbalanceado, soma 100
diário: 2
banco: 10000
ana: -6900
bruno: -3000
tarifas: -100
```

```notes
7 = "Três pernas, soma zero: 3.100 - 3.000 - 100."
17 = "Negativo é crédito: a empresa deve à Ana, e o livro fecha em zero."
```

# Nada se apaga

- O diário só cresce: o erro se corrige com estorno, um lançamento novo de pernas invertidas.
- O saldo guardado é projeção do diário e um job confere que bate. O mesmo id com o mesmo conteúdo é retry, com outro conteúdo é erro.
- Ajuste manual de saldo quebra a projeção: a correção certa é um lançamento explicado.

## ideia.md

```md
# Nada se apaga
- O diário é **append-only**: o livro só cresce. Erro vira **estorno**, um lançamento novo de pernas invertidas.
- O saldo guardado é um atalho, uma **projeção** das pernas. Um job confere que ela bate com a soma do diário.
- Todo lançamento tem **id único**: o retry com o mesmo id devolve o que já existe.
- Ajuste manual de saldo (um `UPDATE` em **SQL**, Structured Query Language, Linguagem de Consulta Estruturada) quebra a projeção. Corrija com lançamento explicado.
```

```notes
5 = "Para não se repetir, tire de pessoas a escrita direta nas tabelas: `REVOKE UPDATE, DELETE`. Só o serviço do ledger grava."
```

```panel
kind = "flow"
title = "Um erro e a correção"
steps = [
  "tar-erro: bruno +200",
  "tar-erro-estorno: bruno -200",
  "saldo de volta",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## LivroImutavel.java

```java
import java.util.*;

public class LivroImutavel {
    record Perna(String conta, long v) {}

    static Map<String, List<Perna>> diario =
        new LinkedHashMap<>();
    static Map<String, Long> saldos = new HashMap<>();

    static void lancar(String id, Perna... pernas) {
        var novas = List.of(pernas);
        var antigas = diario.get(id);
        if (antigas != null) {
            if (antigas.equals(novas)) return;
            throw new IllegalStateException(
                "id " + id + " com outro conteúdo");
        }
        diario.put(id, novas);
        for (var p : novas)
            saldos.merge(p.conta(), p.v(), Long::sum);
    }

    static void estornar(String id) {
        var inv = diario.get(id).stream()
            .map(p -> new Perna(p.conta(), -p.v()))
            .toArray(Perna[]::new);
        lancar(id + "-estorno", inv);
    }

    static String conferir() {
        var calc = new HashMap<String, Long>();
        for (var l : diario.values())
            for (var p : l)
                calc.merge(p.conta(), p.v(), Long::sum);
        for (var c : calc.keySet())
            if (!calc.get(c).equals(saldos.get(c)))
                return "projeção divergiu em " + c;
        return "ok";
    }

    public static void main(String[] args) {
        var pix = new Perna[] {
            new Perna("ana", 3_100),
            new Perna("bruno", -3_000),
            new Perna("tarifas", -100)};
        lancar("pix-7", pix);
        lancar("pix-7", pix);
        System.out.println("diário: " + diario.size());

        lancar("tar-erro", new Perna("bruno", 200),
            new Perna("tarifas", -200));
        estornar("tar-erro");
        System.out.println("diário: " + diario.size());
        System.out.println("conferir: " + conferir());

        saldos.put("bruno", -3_200L); // suporte ajusta
        System.out.println("conferir: " + conferir());
    }
}
```

```output
diário: 1
diário: 3
conferir: ok
conferir: projeção divergiu em bruno
```

```notes
15 = "Mesmo id com outro conteúdo é bug de quem chama, não retry."
30 = "A semente do job noturno de invariantes: recalcula do diário e compara."
```

```kotlin name=livro_imutavel.kt
data class Perna(val conta: String, val v: Long)

val diario = mutableMapOf<String, List<Perna>>()
val saldos = mutableMapOf<String, Long>()

fun lancar(id: String, vararg pernas: Perna) {
    val novas = pernas.toList()
    val antigas = diario[id]
    if (antigas != null) {
        check(antigas == novas) { "id $id com outro conteúdo" }
        return
    }
    diario[id] = novas
    for (p in novas)
        saldos.merge(p.conta, p.v, Long::plus)
}

fun estornar(id: String) {
    val inversas = diario.getValue(id)
        .map { it.copy(v = -it.v) }
        .toTypedArray()
    lancar("$id-estorno", *inversas)
}

fun conferir(): String {
    val calc = diario.values.flatten()
        .groupBy { it.conta }
        .mapValues { (_, ps) -> ps.sumOf { it.v } }
    val errada = calc.keys
        .firstOrNull { calc[it] != saldos[it] }
    return if (errada == null) "ok"
    else "projeção divergiu em $errada"
}

fun main() {
    val pix = arrayOf(
        Perna("ana", 3_100),
        Perna("bruno", -3_000),
        Perna("tarifas", -100))
    lancar("pix-7", *pix)
    lancar("pix-7", *pix)
    println("diário: ${diario.size}")

    lancar("tar-erro", Perna("bruno", 200), Perna("tarifas", -200))
    estornar("tar-erro")
    println("diário: ${diario.size}")
    println("conferir: ${conferir()}")

    saldos["bruno"] = -3_200 // suporte ajusta
    println("conferir: ${conferir()}")
}
```

```output
diário: 1
diário: 3
conferir: ok
conferir: projeção divergiu em bruno
```

```notes
10 = "Mesmo id com outro conteúdo é bug de quem chama, não retry. O `check` lança IllegalStateException."
25 = "A semente do job noturno de invariantes: recalcula do diário e compara."
```

```python name=livro_imutavel.py
from collections import defaultdict
from dataclasses import dataclass


@dataclass(frozen=True)
class Perna:
    conta: str
    v: int


diario = {}
saldos = defaultdict(int)


def lancar(id, *pernas):
    if id in diario:
        if diario[id] != pernas:
            raise ValueError(
                f"id {id} com outro conteúdo")
        return
    diario[id] = pernas
    for p in pernas:
        saldos[p.conta] += p.v


def estornar(id):
    inv = [Perna(p.conta, -p.v) for p in diario[id]]
    lancar(f"{id}-estorno", *inv)


def conferir():
    calc = defaultdict(int)
    for pernas in diario.values():
        for p in pernas:
            calc[p.conta] += p.v
    for conta, v in calc.items():
        if v != saldos[conta]:
            return f"projeção divergiu em {conta}"
    return "ok"


pix = [Perna("ana", 3_100),
       Perna("bruno", -3_000),
       Perna("tarifas", -100)]
lancar("pix-7", *pix)
lancar("pix-7", *pix)
print(f"diário: {len(diario)}")

lancar("tar-erro", Perna("bruno", 200),
       Perna("tarifas", -200))
estornar("tar-erro")
print(f"diário: {len(diario)}")
print(f"conferir: {conferir()}")

saldos["bruno"] = -3_200  # suporte ajusta
print(f"conferir: {conferir()}")
```

```output
diário: 1
diário: 3
conferir: ok
conferir: projeção divergiu em bruno
```

```notes
17 = "O mesmo id com outro conteúdo é bug de quem chamou, não reenvio."
31 = "A semente do job noturno de invariantes: recalcular pelo diário e comparar."
```

```go name=livro_imutavel.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

type Perna struct {
	conta string
	v     int64
}

var diario = map[string][]Perna{}
var saldos = map[string]int64{}

func lancar(id string, pernas ...Perna) error {
	if antigas, ok := diario[id]; ok {
		if slices.Equal(antigas, pernas) {
			return nil
		}
		return fmt.Errorf("id %s com outro conteúdo", id)
	}
	diario[id] = slices.Clone(pernas)
	for _, l := range pernas {
		saldos[l.conta] += l.v
	}
	return nil
}

func estornar(id string) error {
	var inversas []Perna
	for _, l := range diario[id] {
		inversas = append(inversas, Perna{l.conta, -l.v})
	}
	return lancar(id+"-estorno", inversas...)
}

func conferir() string {
	calc := map[string]int64{}
	for _, pernas := range diario {
		for _, l := range pernas {
			calc[l.conta] += l.v
		}
	}
	for _, a := range slices.Sorted(maps.Keys(calc)) {
		if calc[a] != saldos[a] {
			return "projeção divergiu em " + a
		}
	}
	return "ok"
}

func must(err error) {
	if err != nil {
		panic(err)
	}
}

func main() {
	pix := []Perna{
		{"ana", 3_100},
		{"bruno", -3_000},
		{"tarifas", -100},
	}
	must(lancar("pix-7", pix...))
	must(lancar("pix-7", pix...))
	fmt.Println("diário:", len(diario))

	must(lancar("tar-erro", Perna{"bruno", 200}, Perna{"tarifas", -200}))
	must(estornar("tar-erro"))
	fmt.Println("diário:", len(diario))
	fmt.Println("conferir:", conferir())

	saldos["bruno"] = -3_200 // suporte ajusta
	fmt.Println("conferir:", conferir())
}
```

```output
diário: 1
diário: 3
conferir: ok
conferir: projeção divergiu em bruno
```

```notes
22 = "Mesmo id com outro conteúdo é bug de quem chama, não retry."
39 = "A semente do job noturno de invariantes: recalcula do diário e compara."
```

```typescript name=livro_imutavel.ts
type Perna = Readonly<{ conta: string; v: bigint }>;
const diario = new Map<string, readonly Perna[]>();
const saldos = new Map<string, bigint>();

const somar = (m: Map<string, bigint>, p: Perna) =>
  m.set(p.conta, (m.get(p.conta) ?? 0n) + p.v);

function lancar(id: string, ...pernas: Perna[]) {
  const antigas = diario.get(id);
  if (antigas) {
    const iguais = antigas.length === pernas.length
      && antigas.every((a, i) =>
        a.conta === pernas[i]!.conta
        && a.v === pernas[i]!.v);
    if (iguais) return;
    throw new Error("id " + id + " com outro conteúdo");
  }
  diario.set(id, Object.freeze(pernas));
  for (const p of pernas) somar(saldos, p);
}

function estornar(id: string) {
  const inverso = diario.get(id)!
    .map((p) => ({ conta: p.conta, v: -p.v }));
  lancar(id + "-estorno", ...inverso);
}

function conferir() {
  const calc = new Map<string, bigint>();
  for (const l of diario.values())
    for (const p of l) somar(calc, p);
  for (const [conta, v] of calc)
    if (saldos.get(conta) !== v)
      return "projeção divergiu em " + conta;
  return "ok";
}

const p = (conta: string, v: bigint) => ({ conta, v });
const pix = [p("ana", 3_100n), p("bruno", -3_000n),
  p("tarifas", -100n)];
lancar("pix-7", ...pix);
lancar("pix-7", ...pix);
console.log("diário: " + diario.size);

lancar("tar-erro", p("bruno", 200n),
  p("tarifas", -200n));
estornar("tar-erro");
console.log("diário: " + diario.size);
console.log("conferir: " + conferir());

saldos.set("bruno", -3_200n); // suporte ajusta
console.log("conferir: " + conferir());
```

```output
diário: 1
diário: 3
conferir: ok
conferir: projeção divergiu em bruno
```

```notes
16 = "O mesmo id com outro conteúdo é bug de quem chamou, não retry."
28 = "A semente do job noturno de invariantes: recalcular do diário e comparar."
```

```csharp name=LivroImutavel.cs
var diario = new OrderedDictionary<string, Perna[]>();
var saldos = new Dictionary<string, long>();

Perna[] pix = [new("ana", 3_100), new("bruno", -3_000),
    new("tarifas", -100)];
Lancar("pix-7", pix);
Lancar("pix-7", pix);
Console.WriteLine($"diário: {diario.Count}");

Lancar("tar-erro", new Perna("bruno", 200), new Perna("tarifas", -200));
Estornar("tar-erro");
Console.WriteLine($"diário: {diario.Count}");
Console.WriteLine($"conferir: {Conferir()}");

saldos["bruno"] = -3_200; // ajuste do suporte
Console.WriteLine($"conferir: {Conferir()}");

void Lancar(string id, params Perna[] pernas)
{
    if (diario.TryGetValue(id, out var antigas))
    {
        if (antigas.SequenceEqual(pernas)) return;
        throw new InvalidOperationException(
            $"id {id} com outro conteúdo");
    }
    diario.Add(id, [.. pernas]);
    foreach (var l in pernas)
        saldos[l.Conta] = saldos.GetValueOrDefault(l.Conta) + l.V;
}

void Estornar(string id)
{
    var inversas = diario[id]
        .Select(l => l with { V = -l.V })
        .ToArray();
    Lancar(id + "-estorno", inversas);
}

string Conferir()
{
    var calc = diario.Values.SelectMany(pernas => pernas)
        .GroupBy(l => l.Conta)
        .ToDictionary(g => g.Key, g => g.Sum(l => l.V));
    foreach (var a in calc.Keys.Order(StringComparer.Ordinal))
        if (calc[a] != saldos[a])
            return "projeção divergiu em " + a;
    return "ok";
}

record Perna(string Conta, long V);
```

```output
diário: 1
diário: 3
conferir: ok
conferir: projeção divergiu em bruno
```

```notes
22 = "Records comparam por valor, então isto compara perna a perna. O mesmo id com outro conteúdo é bug de quem chamou, não reenvio."
39 = "A semente do job noturno de invariantes: recalcule a partir do diário e compare."
```

## incidente-ajuste.log

{{quiz:c2-incident-1}}

# O ledger no banco, sob concorrência

- Pernas e saldo gravam na mesma transação, e a chave primária do lançamento faz a idempotência valer entre pods.
- Contra saldo negativo, a checagem vai dentro do UPDATE ou sob SELECT FOR UPDATE, nunca num SELECT solto antes.
- Um lock no código não resolve com mais de uma instância: quem serializa é o banco.

## ideia.md

```md
# O ledger no banco
- Quatro tabelas: **contas**, **lançamentos**, **pernas** e **saldos**, a projeção.
- Pernas e saldo gravam na **mesma transação**: ou o lançamento entra inteiro, ou nada entra.
- A checagem de saldo vai **dentro do UPDATE** ou sob `SELECT FOR UPDATE`. Nunca num SELECT solto antes.
- Um lock no código (um mutex) só vale dentro de um processo. Com dois pods, cada um tem a sua trava: quem serializa é o banco.
- A **chave primária** do lançamento faz a idempotência valer entre pods.
- O `CHECK` é a última defesa. `REVOKE UPDATE, DELETE` protege o diário.
```

```panel
kind = "table"
title = "As tabelas"
header = ["Tabela", "Colunas", "Regra"]
rows = [
  ["`lancamentos`", "`id`", "chave primária: id único"],
  ["`pernas`", "`lancamento`, `conta`, `centavos`, `moeda`", "só `INSERT`"],
  ["`saldos`", "`conta`, `centavos`", "projeção, na mesma transação"],
]
```

## incidente-saldo-negativo.log

{{quiz:c3-incident-1}}

## LedgerJdbc.java

```java
import org.springframework.dao.DuplicateKeyException;
import org.springframework.jdbc.core.simple.JdbcClient;
import org.springframework.jdbc.datasource.*;
import org.springframework.transaction.support.*;

public class LedgerJdbc {
    record P(String conta, long v) {}

    static final String MOVE =
        "UPDATE saldos SET centavos = centavos + ? "
        + "WHERE conta = ? "
        + "AND (tipo <> 'PASSIVO' OR centavos + ? <= 0)";

    static JdbcClient db;
    static TransactionTemplate tx;

    static final String LANC =
        "INSERT INTO lancamentos VALUES (?)";
    static final String PERNA =
        "INSERT INTO pernas VALUES (?, ?, ?)";

    static long conta(String tab, String col, String id) {
        var sql = "SELECT count(*) FROM " + tab
            + " WHERE " + col + " = ?";
        return db.sql(sql).param(id)
            .query(Long.class).single();
    }

    static String lancar(String id, P... pernas) {
        try {
            tx.executeWithoutResult(s -> {
                db.sql(LANC).param(id).update();
                for (var p : pernas) {
                    db.sql(PERNA)
                        .params(id, p.conta(), p.v())
                        .update();
                    int n = db.sql(MOVE)
                        .params(p.v(), p.conta(), p.v())
                        .update();
                    if (n == 0)
                        throw new IllegalStateException();
                }
            });
            return id + ": lançado";
        } catch (IllegalStateException e) {
            long n = conta("pernas", "lancamento", id);
            return id + ": recusado, " + n
                + " pernas gravadas";
        } catch (DuplicateKeyException e) {
            long n = conta("lancamentos", "id", id);
            return id + " de novo: já existia, " + n
                + " lançamento";
        }
    }

    public static void main(String[] args) {
        var ds = new DriverManagerDataSource(
            "jdbc:h2:mem:ledger;DB_CLOSE_DELAY=-1");
        db = JdbcClient.create(ds);
        tx = new TransactionTemplate(
            new DataSourceTransactionManager(ds));
        for (var s : new String[] {
            "CREATE TABLE lancamentos("
                + "id VARCHAR PRIMARY KEY)",
            "CREATE TABLE pernas(lancamento VARCHAR, "
                + "conta VARCHAR, centavos BIGINT)",
            "CREATE TABLE saldos("
                + "conta VARCHAR PRIMARY KEY, "
                + "tipo VARCHAR, centavos BIGINT)",
            "INSERT INTO saldos VALUES "
                + "('banco', 'ATIVO', 10000), "
                + "('ana', 'PASSIVO', -10000), "
                + "('bruno', 'PASSIVO', 0), "
                + "('tarifas', 'RECEITA', 0)"})
            db.sql(s).update();

        var pix = new P[] {
            new P("ana", 3_100), new P("bruno", -3_000),
            new P("tarifas", -100)};
        System.out.println(lancar("pix-7", pix));
        System.out.println(lancar("saque-9",
            new P("ana", 8_000), new P("banco", -8_000)));
        System.out.println(lancar("pix-7", pix));
    }
}
```

```output
pix-7: lançado
saque-9: recusado, 0 pernas gravadas
pix-7 de novo: já existia, 1 lançamento
```

```notes
12 = "Passivo: debitar a carteira sobe o saldo bruto rumo a zero. Passar de zero é saldo negativo do cliente."
40 = "Zero linhas atualizadas: a exceção desfaz a transação inteira, e nenhuma perna fica gravada."
49 = "A chave primária recusa o id repetido. Isso vale entre pods."
```

```kotlin name=ledger_jdbc.kt
import java.sql.Connection
import java.sql.DriverManager
import java.sql.SQLException

data class P(val conta: String, val v: Long)

const val MOVE =
    "UPDATE saldos SET centavos = centavos + ? " +
    "WHERE conta = ? " +
    "AND (tipo <> 'PASSIVO' OR centavos + ? <= 0)"
const val LANC = "INSERT INTO lancamentos VALUES (?)"
const val PERNA = "INSERT INTO pernas VALUES (?, ?, ?)"

fun Connection.run(sql: String, vararg args: Any): Int =
    prepareStatement(sql).use { st ->
        args.forEachIndexed { i, a -> st.setObject(i + 1, a) }
        st.executeUpdate()
    }

fun Connection.contar(tab: String, col: String, id: String) =
    prepareStatement(
        "SELECT count(*) FROM $tab WHERE $col = ?"
    ).use { st ->
        st.setString(1, id)
        st.executeQuery().run { next(); getLong(1) }
    }

fun Connection.lancar(id: String, vararg pernas: P): String =
    try {
        run(LANC, id)
        for (p in pernas) {
            run(PERNA, id, p.conta, p.v)
            val n = run(MOVE, p.v, p.conta, p.v)
            check(n == 1)
        }
        commit()
        "$id: lançado"
    } catch (e: IllegalStateException) {
        rollback()
        val n = contar("pernas", "lancamento", id)
        "$id: recusado, $n pernas gravadas"
    } catch (e: SQLException) {
        rollback()
        if (e.sqlState != "23505") throw e // chave duplicada
        val n = contar("lancamentos", "id", id)
        "$id de novo: já existia, $n lançamento"
    }

fun main() {
    val url = System.getenv("JDBC_DATABASE_URL")
    DriverManager.getConnection(url).use { db ->
        for (s in listOf(
            "CREATE TEMP TABLE lancamentos(id text PRIMARY KEY)",
            "CREATE TEMP TABLE pernas(lancamento text, " +
                "conta text, centavos bigint)",
            "CREATE TEMP TABLE saldos(" +
                "conta text PRIMARY KEY, " +
                "tipo text, centavos bigint)",
            "INSERT INTO saldos VALUES " +
                "('banco', 'ATIVO', 10000), " +
                "('ana', 'PASSIVO', -10000), " +
                "('bruno', 'PASSIVO', 0), " +
                "('tarifas', 'RECEITA', 0)"
        )) db.run(s)
        db.autoCommit = false

        val pix = arrayOf(
            P("ana", 3_100), P("bruno", -3_000),
            P("tarifas", -100))
        println(db.lancar("pix-7", *pix))
        println(db.lancar("saque-9",
            P("ana", 8_000), P("banco", -8_000)))
        println(db.lancar("pix-7", *pix))
    }
}
```

```output
pix-7: lançado
saque-9: recusado, 0 pernas gravadas
pix-7 de novo: já existia, 1 lançamento
```

```notes
10 = "Passivo: debitar a carteira sobe o saldo bruto rumo a zero. Passar de zero é saldo negativo do cliente."
34 = "Zero linhas atualizadas: a exceção leva ao `rollback`, e nenhuma perna fica gravada."
44 = "A chave primária recusa o id repetido (erro 23505 do PostgreSQL). Isso vale entre pods."
65 = "Daqui em diante, nada é gravado antes do `commit`."
```

```python name=ledger_sql.py
import os

from sqlalchemy import create_engine, text
from sqlalchemy.exc import IntegrityError

MOVE = text(
    "UPDATE saldos SET centavos = centavos + :v "
    "WHERE conta = :conta "
    "AND (tipo <> 'PASSIVO' OR centavos + :v <= 0)")
LANC = text("INSERT INTO lancamentos VALUES (:id)")
PERNA = text(
    "INSERT INTO pernas VALUES (:id, :conta, :v)")

engine = create_engine(os.environ["DATABASE_URL"])


class SemSaldo(Exception):
    pass


def contar(tab, col, id):
    sql = text(f"SELECT count(*) FROM {tab} "
               f"WHERE {col} = :id")
    with engine.connect() as db:
        return db.scalar(sql, {"id": id})


def lancar(id, *pernas):
    try:
        with engine.begin() as db:  # uma transação
            db.execute(LANC, {"id": id})
            for conta, v in pernas:
                dados = dict(id=id, conta=conta, v=v)
                db.execute(PERNA, dados)
                if db.execute(MOVE, dados).rowcount == 0:
                    raise SemSaldo()
        return f"{id}: lançado"
    except SemSaldo:
        n = contar("pernas", "lancamento", id)
        return f"{id}: recusado, {n} pernas gravadas"
    except IntegrityError as erro:
        if erro.orig.args[0]["C"] != "23505":
            raise  # só chave duplicada
        n = contar("lancamentos", "id", id)
        return (f"{id} de novo: já existia, "
                f"{n} lançamento")


with engine.begin() as db:
    for sql in [
        "CREATE TABLE lancamentos(id text PRIMARY KEY)",
        "CREATE TABLE pernas(lancamento text, "
        "conta text, centavos bigint)",
        "CREATE TABLE saldos(conta text PRIMARY KEY, "
        "tipo text, centavos bigint)",
        "INSERT INTO saldos VALUES "
        "('banco', 'ATIVO', 10000), "
        "('ana', 'PASSIVO', -10000), "
        "('bruno', 'PASSIVO', 0), "
        "('tarifas', 'RECEITA', 0)",
    ]:
        db.exec_driver_sql(sql)

pix = [("ana", 3_100), ("bruno", -3_000),
       ("tarifas", -100)]
print(lancar("pix-7", *pix))
print(lancar("saque-9",
             ("ana", 8_000), ("banco", -8_000)))
print(lancar("pix-7", *pix))
```

```output
pix-7: lançado
saque-9: recusado, 0 pernas gravadas
pix-7 de novo: já existia, 1 lançamento
```

```notes
9 = "Passivo: debitar a carteira sobe o saldo cru em direção a zero. Passar de zero é saldo negativo do cliente."
36 = "Nenhuma linha atualizada: a exceção sai do bloco `begin()`, que desfaz tudo. Nenhuma perna fica gravada."
42 = "A chave primária recusa o id repetido (erro 23505 do PostgreSQL). Isso vale entre pods."
```

```go name=ledger_jdbc.go
package main

import (
	"context"
	"errors"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgconn"
)

type P struct {
	conta string
	v     int64
}

const mover = `UPDATE saldos SET centavos = centavos + $1
WHERE conta = $2
AND (tipo <> 'PASSIVO' OR centavos + $1 <= 0)`

const sqlLancamento = "INSERT INTO lancamentos VALUES ($1)"
const sqlPerna = "INSERT INTO pernas VALUES ($1, $2, $3)"

var errSemSaldo = errors.New("sem saldo")

func must(err error) {
	if err != nil {
		panic(err)
	}
}

func contar(ctx context.Context, db *pgx.Conn,
	tab, col, id string) (n int64) {
	q := "SELECT count(*) FROM " + tab + " WHERE " + col + " = $1"
	must(db.QueryRow(ctx, q, id).Scan(&n))
	return n
}

func lancar(ctx context.Context, db *pgx.Conn,
	id string, pernas ...P) string {
	err := pgx.BeginFunc(ctx, db, func(tx pgx.Tx) error {
		if _, err := tx.Exec(ctx, sqlLancamento, id); err != nil {
			return err
		}
		for _, p := range pernas {
			_, err := tx.Exec(ctx, sqlPerna, id, p.conta, p.v)
			if err != nil {
				return err
			}
			tag, err := tx.Exec(ctx, mover, p.v, p.conta)
			if err != nil {
				return err
			}
			if tag.RowsAffected() == 0 {
				return errSemSaldo
			}
		}
		return nil
	})
	var pgErr *pgconn.PgError
	switch {
	case errors.Is(err, errSemSaldo):
		n := contar(ctx, db, "pernas", "lancamento", id)
		return fmt.Sprintf("%s: recusado, %d pernas gravadas", id, n)
	case errors.As(err, &pgErr) && pgErr.Code == "23505":
		n := contar(ctx, db, "lancamentos", "id", id)
		return fmt.Sprintf("%s de novo: já existia, %d lançamento", id, n)
	}
	must(err)
	return id + ": lançado"
}

func main() {
	ctx := context.Background()
	db, err := pgx.Connect(ctx, os.Getenv("DATABASE_URL"))
	must(err)
	defer db.Close(ctx)
	for _, s := range []string{
		"CREATE TEMP TABLE lancamentos(id text PRIMARY KEY)",
		"CREATE TEMP TABLE pernas(lancamento text, " +
			"conta text, centavos bigint)",
		"CREATE TEMP TABLE saldos(" +
			"conta text PRIMARY KEY, " +
			"tipo text, centavos bigint)",
		"INSERT INTO saldos VALUES " +
			"('banco', 'ATIVO', 10000), " +
			"('ana', 'PASSIVO', -10000), " +
			"('bruno', 'PASSIVO', 0), " +
			"('tarifas', 'RECEITA', 0)",
	} {
		_, err := db.Exec(ctx, s)
		must(err)
	}

	pix := []P{{"ana", 3_100}, {"bruno", -3_000}, {"tarifas", -100}}
	fmt.Println(lancar(ctx, db, "pix-7", pix...))
	fmt.Println(lancar(ctx, db, "saque-9",
		P{"ana", 8_000}, P{"banco", -8_000}))
	fmt.Println(lancar(ctx, db, "pix-7", pix...))
}
```

```output
pix-7: lançado
saque-9: recusado, 0 pernas gravadas
pix-7 de novo: já existia, 1 lançamento
```

```notes
20 = "Passivo: debitar a carteira sobe o saldo bruto rumo a zero. Passar de zero é saldo negativo do cliente."
42 = "`pgx.BeginFunc` faz o `commit` quando a função devolve nil e o `rollback` quando ela devolve um erro."
56 = "Zero linhas atualizadas: o erro desfaz a transação inteira, e nenhuma perna fica gravada."
66 = "A chave primária recusa o id repetido (erro 23505 do PostgreSQL). Isso vale entre pods."
```

```typescript name=ledger_pg.ts
import pg from "pg";

type P = { conta: string; v: bigint };
class SemSaldo extends Error {}

const MOVE =
  "UPDATE saldos SET centavos = centavos + $1 "
  + "WHERE conta = $2 "
  + "AND (tipo <> 'PASSIVO' OR centavos + $1 <= 0)";

// um único cliente: a transação vive na conexão
const db = new pg.Client({
  connectionString: process.env["DATABASE_URL"] });
await db.connect();

async function contar(tab: string, col: string,
    id: string) {
  const r = await db.query(
    `SELECT count(*) AS n FROM ${tab}`
    + ` WHERE ${col} = $1`, [id]);
  return r.rows[0].n;
}

async function lancar(id: string, ...pernas: P[]) {
  await db.query("BEGIN");
  try {
    await db.query(
      "INSERT INTO lancamentos VALUES ($1)", [id]);
    for (const p of pernas) {
      await db.query(
        "INSERT INTO pernas VALUES ($1, $2, $3)",
        [id, p.conta, p.v]);
      const r = await db.query(MOVE, [p.v, p.conta]);
      if (r.rowCount === 0) throw new SemSaldo();
    }
    await db.query("COMMIT");
    return id + ": lançado";
  } catch (e) {
    await db.query("ROLLBACK");
    if (e instanceof SemSaldo) {
      const n = await contar("pernas", "lancamento", id);
      return `${id}: recusado, ${n} pernas gravadas`;
    }
    if (e instanceof pg.DatabaseError
        && e.code === "23505") {
      const n = await contar("lancamentos", "id", id);
      return `${id} de novo: já existia, ${n} lançamento`;
    }
    throw e;
  }
}

for (const sql of [
  "CREATE TEMP TABLE lancamentos(id TEXT PRIMARY KEY)",
  "CREATE TEMP TABLE pernas(lancamento TEXT, "
    + "conta TEXT, centavos BIGINT)",
  "CREATE TEMP TABLE saldos(conta TEXT PRIMARY KEY, "
    + "tipo TEXT, centavos BIGINT)",
  "INSERT INTO saldos VALUES "
    + "('banco', 'ATIVO', 10000), "
    + "('ana', 'PASSIVO', -10000), "
    + "('bruno', 'PASSIVO', 0), "
    + "('tarifas', 'RECEITA', 0)",
]) await db.query(sql);

const p = (conta: string, v: bigint) => ({ conta, v });
const pix = [p("ana", 3_100n), p("bruno", -3_000n),
  p("tarifas", -100n)];
console.log(await lancar("pix-7", ...pix));
console.log(await lancar("saque-9",
  p("ana", 8_000n), p("banco", -8_000n)));
console.log(await lancar("pix-7", ...pix));
await db.end();
```

```output
pix-7: lançado
saque-9: recusado, 0 pernas gravadas
pix-7 de novo: já existia, 1 lançamento
```

```notes
9 = "Passivo: debitar a carteira sobe o saldo cru rumo a zero. Passar de zero é saldo negativo do cliente."
34 = "Zero linhas alteradas: a exceção desfaz a transação inteira, e nenhuma perna fica gravada."
45 = "A chave primária recusa o id repetido com o código 23505. Isso vale entre pods."
```

```csharp name=LedgerNpgsql.cs
#:package Npgsql
using Npgsql;

const string Mover = """
    UPDATE saldos SET centavos = centavos + @v
    WHERE conta = @conta
    AND (tipo <> 'PASSIVO' OR centavos + @v <= 0)
    """;

// uma conexão: as tabelas temporárias vivem nela
await using var source = NpgsqlDataSource.Create(
    Environment.GetEnvironmentVariable("ConnectionStrings__Default")!);
await using var db = await source.OpenConnectionAsync();

await Executar("""
    CREATE TEMP TABLE lancamentos(id text PRIMARY KEY);
    CREATE TEMP TABLE pernas(lancamento text, conta text, centavos bigint);
    CREATE TEMP TABLE saldos(conta text PRIMARY KEY,
        tipo text, centavos bigint);
    INSERT INTO saldos VALUES
        ('banco', 'ATIVO', 10000), ('ana', 'PASSIVO', -10000),
        ('bruno', 'PASSIVO', 0), ('tarifas', 'RECEITA', 0);
    """);

Perna[] pix = [new("ana", 3_100), new("bruno", -3_000),
    new("tarifas", -100)];
Console.WriteLine(await Lancar("pix-7", pix));
Console.WriteLine(await Lancar("saque-9",
    new("ana", 8_000), new("banco", -8_000)));
Console.WriteLine(await Lancar("pix-7", pix));

async Task<string> Lancar(string id, params Perna[] pernas)
{
    try
    {
        await using var tx = await db.BeginTransactionAsync();
        await Executar("INSERT INTO lancamentos VALUES (@id)", ("id", id));
        foreach (var perna in pernas)
        {
            await Executar("INSERT INTO pernas VALUES (@id, @conta, @v)",
                ("id", id), ("conta", perna.Account), ("v", perna.V));
            var alteradas = await Executar(Mover,
                ("conta", perna.Account), ("v", perna.V));
            if (alteradas == 0)
                throw new InvalidOperationException("sem saldo");
        }
        await tx.CommitAsync();
        return $"{id}: lançado";
    }
    catch (InvalidOperationException)
    {
        var n = await Contar("pernas", "lancamento", id);
        return $"{id}: recusado, {n} pernas gravadas";
    }
    catch (PostgresException e)
        when (e.SqlState == PostgresErrorCodes.UniqueViolation)
    {
        var n = await Contar("lancamentos", "id", id);
        return $"{id} de novo: já existia, {n} lançamento";
    }
}

async Task<int> Executar(string sql, params (string, object)[] valores)
{
    await using var comando = new NpgsqlCommand(sql, db);
    foreach (var (nome, valor) in valores)
        comando.Parameters.AddWithValue(nome, valor);
    return await comando.ExecuteNonQueryAsync();
}

async Task<long> Contar(string tabela, string coluna, string id)
{
    await using var comando = new NpgsqlCommand(
        $"SELECT count(*) FROM {tabela} WHERE {coluna} = @id", db);
    comando.Parameters.AddWithValue("id", id);
    return (long)(await comando.ExecuteScalarAsync())!;
}

record Perna(string Account, long V);
```

```output
pix-7: lançado
saque-9: recusado, 0 pernas gravadas
pix-7 de novo: já existia, 1 lançamento
```

```notes
7 = "A regra do saldo fica no UPDATE: zero linhas alteradas quer dizer sem saldo."
36 = "Sair do bloco sem commit descarta a transação, o que a desfaz."
56 = "A chave primária de `lancamentos` transforma um id repetido em erro, mesmo entre pods."
```

# Reconciliação: o livro contra o banco

- Reconciliar é casar o livro com o extrato do banco e o relatório do adquirente, por referência e valor, todo dia.
- Sobram quatro grupos: conferidos, só no livro, só no banco e valor diferente.
- Diferença nunca se resolve editando o livro: vira lançamento explicado ou fica no suspense, com dono e prazo.

## ideia.md

```md
# Livro contra mundo
- Reconciliar é casar o livro com o extrato do banco e o relatório do adquirente, por **referência** e **valor**, todo dia.
- Como conferir o extrato do cartão com as notas: o que sobra, falta ou difere vira pendência.
- A diferença **nunca** se resolve editando o livro: vira lançamento explicado, ou fica na conta transitória (**suspense**), com dono e prazo.
- Suspense crescendo é sinal de que a reconciliação falha: é alerta, não dashboard.
```

```notes
2 = "A referência é o end-to-end id do pix ou o id do pagamento no adquirente."
```

```panel
kind = "table"
title = "Os quatro grupos"
header = ["Grupo", "Causa típica", "O que fazer"]
rows = [
  ["Conferidos", "referência e valor iguais", "nada"],
  ["Só no livro", "atraso, ou dinheiro perdido", "esperar o prazo, depois investigar"],
  ["Só no banco", "chargeback, tarifa, depósito sem identificação", "lançamento explicado"],
  ["Valor diferente", "tarifa, arredondamento, câmbio", "suspense com dono até explicar"],
]
```

## Reconciliacao.java

```java
import java.util.*;

public class Reconciliacao {
    record Linha(String ref, long centavos) {}

    public static void main(String[] args) {
        var livro = new LinkedHashMap<String, Long>();
        livro.put("dep-1", 10_000L);
        livro.put("taxa-1", -50L);
        livro.put("dep-2", 5_000L);
        var extrato = List.of(
            new Linha("dep-1", 10_000),
            new Linha("taxa-1", -55),
            new Linha("chargeback-9", -2_500));

        var banco = new LinkedHashMap<String, Long>();
        for (var l : extrato)
            banco.merge(l.ref(), l.centavos(), Long::sum);

        var ok = new ArrayList<String>();
        var soLivro = new ArrayList<String>();
        var soBanco = new ArrayList<String>();
        var dif = new ArrayList<String>();
        for (var e : livro.entrySet()) {
            var b = banco.get(e.getKey());
            if (b == null) soLivro.add(e.getKey());
            else if (b.longValue() != e.getValue())
                dif.add(e.getKey() + " (livro "
                    + e.getValue() + ", banco "
                    + b + ")");
            else ok.add(e.getKey());
        }
        for (var ref : banco.keySet())
            if (!livro.containsKey(ref)) soBanco.add(ref);

        System.out.println("conferidos:      " + ok);
        System.out.println("só no livro:     " + soLivro);
        System.out.println("só no banco:     " + soBanco);
        System.out.println("valor diferente: " + dif);
    }
}
```

```output
conferidos:      [dep-1]
só no livro:     [dep-2]
só no banco:     [chargeback-9]
valor diferente: [taxa-1 (livro -50, banco -55)]
```

```notes
18 = "A mesma referência duas vezes no extrato soma e cai em valor diferente: é assim que aparece a duplicidade."
34 = "O banco movimentou e o livro não sabe."
```

```kotlin name=reconciliacao.kt
data class Linha(val ref: String, val centavos: Long)

fun main() {
    val livro = mapOf(
        "dep-1" to 10_000L,
        "taxa-1" to -50L,
        "dep-2" to 5_000L)
    val extrato = listOf(
        Linha("dep-1", 10_000),
        Linha("taxa-1", -55),
        Linha("chargeback-9", -2_500))

    val banco = extrato.groupBy { it.ref }
        .mapValues { (_, ls) -> ls.sumOf { it.centavos } }

    val (achados, soLivro) =
        livro.keys.partition { it in banco }
    val (ok, outros) =
        achados.partition { banco[it] == livro[it] }
    val soBanco = banco.keys - livro.keys
    val dif = outros.map {
        "$it (livro ${livro[it]}, banco ${banco[it]})"
    }

    println("conferidos:      $ok")
    println("só no livro:     $soLivro")
    println("só no banco:     $soBanco")
    println("valor diferente: $dif")
}
```

```output
conferidos:      [dep-1]
só no livro:     [dep-2]
só no banco:     [chargeback-9]
valor diferente: [taxa-1 (livro -50, banco -55)]
```

```notes
13 = "A mesma referência duas vezes no extrato soma e cai em valor diferente: é assim que aparece a duplicidade."
20 = "O banco movimentou e o livro não sabe."
```

```python name=reconciliacao.py
from collections import defaultdict

livro = {"dep-1": 10_000, "taxa-1": -50, "dep-2": 5_000}
extrato = [("dep-1", 10_000),
           ("taxa-1", -55),
           ("chargeback-9", -2_500)]

banco = defaultdict(int)
for ref, centavos in extrato:
    banco[ref] += centavos

so_livro = [r for r in livro if r not in banco]
so_banco = [r for r in banco if r not in livro]
ambos = [r for r in livro if r in banco]
ok = [r for r in ambos if banco[r] == livro[r]]
dif = [f"{r} (livro {livro[r]}, banco {banco[r]})"
       for r in ambos if banco[r] != livro[r]]

print("conferidos:     ", ok)
print("só no livro:    ", so_livro)
print("só no banco:    ", so_banco)
print("valor diferente:", dif)
```

```output
conferidos:      ['dep-1']
só no livro:     ['dep-2']
só no banco:     ['chargeback-9']
valor diferente: ['taxa-1 (livro -50, banco -55)']
```

```notes
10 = "A mesma referência duas vezes no extrato soma e cai em valor diferente: a duplicidade aparece."
13 = "O banco mexeu no dinheiro e o livro não sabe."
```

```go name=reconciliacao.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

type Linha struct {
	ref      string
	centavos int64
}

func main() {
	livro := map[string]int64{
		"dep-1":  10_000,
		"taxa-1": -50,
		"dep-2":  5_000,
	}
	extrato := []Linha{
		{"dep-1", 10_000},
		{"taxa-1", -55},
		{"chargeback-9", -2_500},
	}

	banco := map[string]int64{}
	for _, l := range extrato {
		banco[l.ref] += l.centavos
	}

	var ok, soLivro, soBanco, dif []string
	for _, ref := range slices.Sorted(maps.Keys(livro)) {
		v := livro[ref]
		b, achou := banco[ref]
		switch {
		case !achou:
			soLivro = append(soLivro, ref)
		case b != v:
			dif = append(dif, fmt.Sprintf(
				"%s (livro %d, banco %d)", ref, v, b))
		default:
			ok = append(ok, ref)
		}
	}
	for _, ref := range slices.Sorted(maps.Keys(banco)) {
		if _, achou := livro[ref]; !achou {
			soBanco = append(soBanco, ref)
		}
	}

	fmt.Println("conferidos:     ", ok)
	fmt.Println("só no livro:    ", soLivro)
	fmt.Println("só no banco:    ", soBanco)
	fmt.Println("valor diferente:", dif)
}
```

```output
conferidos:      [dep-1]
só no livro:     [dep-2]
só no banco:     [chargeback-9]
valor diferente: [taxa-1 (livro -50, banco -55)]
```

```notes
28 = "A mesma referência duas vezes no extrato soma e cai em valor diferente: é assim que aparece a duplicidade."
32 = "O Go percorre um map em ordem aleatória: ordenar as chaves mantém o relatório igual a cada execução."
47 = "O banco movimentou e o livro não sabe."
```

```typescript name=reconciliacao.ts
const livro = new Map([
  ["dep-1", 10_000n],
  ["taxa-1", -50n],
  ["dep-2", 5_000n],
]);
const extrato: [string, bigint][] = [
  ["dep-1", 10_000n],
  ["taxa-1", -55n],
  ["chargeback-9", -2_500n],
];

const banco = new Map<string, bigint>();
for (const [ref, v] of extrato)
  banco.set(ref, (banco.get(ref) ?? 0n) + v);

const ok: string[] = [];
const soLivro: string[] = [];
const soBanco: string[] = [];
const dif: string[] = [];
for (const [ref, v] of livro) {
  const b = banco.get(ref);
  if (b === undefined) soLivro.push(ref);
  else if (b !== v)
    dif.push(`${ref} (livro ${v}, banco ${b})`);
  else ok.push(ref);
}
for (const ref of banco.keys())
  if (!livro.has(ref)) soBanco.push(ref);

const lista = (a: string[]) => "[" + a.join(", ") + "]";
console.log("conferidos:      " + lista(ok));
console.log("só no livro:     " + lista(soLivro));
console.log("só no banco:     " + lista(soBanco));
console.log("valor diferente: " + lista(dif));
```

```output
conferidos:      [dep-1]
só no livro:     [dep-2]
só no banco:     [chargeback-9]
valor diferente: [taxa-1 (livro -50, banco -55)]
```

```notes
14 = "A mesma referência duas vezes no extrato soma e cai em valor diferente: é assim que a duplicada aparece."
28 = "O banco mexeu em dinheiro e o livro não sabe."
```

```csharp name=Reconciliacao.cs
var livro = new OrderedDictionary<string, long>
{
    ["dep-1"] = 10_000,
    ["taxa-1"] = -50,
    ["dep-2"] = 5_000,
};
Linha[] extrato =
[
    new("dep-1", 10_000),
    new("taxa-1", -55),
    new("chargeback-9", -2_500),
];

var banco = extrato.GroupBy(l => l.Ref)
    .ToDictionary(g => g.Key, g => g.Sum(l => l.Centavos));

var conferidos = new List<string>();
var soLivro = new List<string>();
var dif = new List<string>();
foreach (var (id, centavos) in livro)
{
    if (!banco.TryGetValue(id, out var visto))
        soLivro.Add(id);
    else if (visto != centavos)
        dif.Add($"{id} (livro {centavos}, banco {visto})");
    else
        conferidos.Add(id);
}
var soBanco = extrato.Select(l => l.Ref)
    .Distinct()
    .Where(id => !livro.ContainsKey(id));

Console.WriteLine($"conferidos:      [{string.Join(", ", conferidos)}]");
Console.WriteLine($"só no livro:     [{string.Join(", ", soLivro)}]");
Console.WriteLine($"só no banco:     [{string.Join(", ", soBanco)}]");
Console.WriteLine($"valor diferente: [{string.Join(", ", dif)}]");

record Linha(string Ref, long Centavos);
```

```output
conferidos:      [dep-1]
só no livro:     [dep-2]
só no banco:     [chargeback-9]
valor diferente: [taxa-1 (livro -50, banco -55)]
```

```notes
14 = "Some por referência primeiro: o banco pode partir uma operação em duas linhas."
30 = "Uma referência que aparece duas vezes no extrato é listada uma vez."
```

## incidente-liquidacao.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Marketplace: venda, liquidação e repasse são três lançamentos. O chargeback depois do repasse deixa o lojista devedor.
- Conta disputada, como a receita de tarifas, não precisa de saldo travado: some sob demanda ou divide em subcontas.
- Provo o livro todo dia: invariantes, reconciliação externa e alerta.

## marketplace.md

```md
# Marketplace com split
- **Venda** de 100: a receber +100, a pagar ao lojista -90, comissão -10.
- **Liquidação**: banco +98 e taxa do adquirente +2, contra a receber -100.
- **Repasse**: a pagar ao lojista +90, banco -90.
- **Chargeback** depois do repasse: banco -100, comissão +10, a pagar ao lojista +90.
- O lojista fica **devedor**. Desconta-se de vendas futuras ou baixa-se como perda.
```

```notes
6 = "Write-off: débito em despesa de perdas, crédito na conta do lojista. O relatório mostra quanto o chargeback custou."
```

```panel
kind = "flow"
title = "Os quatro lançamentos"
steps = [
  "Venda",
  "Liquidação",
  "Repasse",
  "Chargeback",
]
```

## incidente-conta-disputada.log

{{quiz:c5-incident-1}}

## provar.md

```md
# Provar o livro todo dia
- **Invariantes**: soma zero por moeda, cada lançamento balanceado, projeção igual ao diário, nenhuma perna órfã.
- Depois, a **reconciliação** externa.
- Invariante quebrada ou suspense diferente de zero **acorda alguém**.
```

```panel
kind = "table"
title = "Alternativas"
header = ["Abordagem", "Quando serve", "Risco"]
rows = [
  ["Campo `saldo` com UPDATE", "protótipo, pontos sem valor financeiro", "sem histórico nem auditoria"],
  ["Ledger próprio no Postgres", "a maioria das fintechs", "conta muito disputada pede desenho"],
  ["Event sourcing", "o histórico já é o modelo", "mais complexo; o livro vira projeção"],
  ["TigerBeetle ou ledger como serviço", "volume muito alto", "mais uma peça e dependência"],
]
```
