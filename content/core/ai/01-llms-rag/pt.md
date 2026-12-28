+++
title = "LLMs, embeddings e RAG no backend"
npc = "Dra. Hipátia Cosseno"
hello = [
  "Cada tubo desta bancada guarda um texto virado em números.",
  "O modelo não sabe a política da loja. Eu acho o tubo certo e entrego junto com a pergunta.",
]
after = "Agora você mede o ângulo antes de encher o prompt."

[techniques.similarity-threshold]
name = "Limite de similaridade"
desc = "Só entra no prompt o trecho acima do limite; se nenhum passa, vai sem contexto e o modelo diz que não sabe."

[techniques.context-window-budget]
name = "Resposta cabe na janela"
desc = "Instruções, histórico, trechos e a própria resposta somam contra o limite de tokens da chamada."

[techniques.agent-turn-limit]
name = "Teto de voltas do agente"
desc = "O loop de ferramentas para num limite de voltas, tempo e custo, e ação irreversível pede confirmação humana."
+++

# Um token de cada vez

- O LLM sorteia o próximo token pelo que é provável. Ele não consulta nada, então inventa com confiança.
- Temperatura 0 tira o sorteio, mas não garante a mesma resposta: o teste confere estrutura e regras, não o texto exato.
- A janela soma system, histórico, trechos e a resposta. A API não guarda estado: meu serviço manda a conversa inteira.
- 300 tokens são 300 passos: leva segundos e cobra por token. Uso streaming e timeout, e nunca chamo o modelo dentro de uma transação.

## ideia.md

```md
# Um token de cada vez
O **LLM** (Large Language Model, Grande Modelo de Linguagem) é o corretor do celular que leu uma biblioteca.
O texto vira **tokens**. Cada token ganha uma nota, vira probabilidade (softmax) e um é sorteado.
O sorteado entra no texto e a conta recomeça.
A **temperatura** controla o sorteio: baixa afunila, alta espalha.
A **janela de contexto** soma system, histórico, trechos e a resposta.
Ele gera o provável, não o verdadeiro: pode inventar.
```

```notes
5 = "Temperatura 0 não garante a mesma resposta: o modelo muda de versão, o lote do servidor dá pequenas diferenças, e vários modelos de raciocínio nem aceitam o ajuste."
```

```panel
kind = "table"
title = "O que vai pela rede: o messages do JSON (JavaScript Object Notation, Notação de Objetos JavaScript)"
caption = "A conversa inteira vai em toda chamada. O histórico cresce, e o custo também."
header = ["role", "content"]
rows = [
  ["system", "Você é o atendimento da loja. Seja breve."],
  ["user", "Quanto tempo o boleto leva para compensar?"],
  ["assistant", "Até 3 dias úteis."],
  ["user", "E o Pix?"],
]
```

## Temperatura.java

```java
import java.util.*;

public class Temperatura {
    static final double[] NOTA =
        {3.2, 2.9, 1.8, 1.1, 0.9, 0.4, -3};
    // 0 confirmado ... 6 banana

    static double[] prob(double t) {
        double[] p = new double[NOTA.length];
        if (t == 0) { // T = 0: pegue o maior
            p[0] = 1;
            return p;
        }
        double soma = 0;
        for (int i = 0; i < p.length; i++) {
            p[i] = Math.exp(NOTA[i] / t);
            soma += p[i];
        }
        for (int i = 0; i < p.length; i++)
            p[i] /= soma;
        return p;
    }

    public static void main(String[] args) {
        for (double t : new double[]{0, 1, 2}) {
            var p = prob(t);
            System.out.printf(Locale.ROOT,
                "T=%.0f confirmado %.1f%%"
                + ", banana %.2f%%%n",
                t, 100 * p[0], 100 * p[6]);
        }
    }
}
```

```output
T=0 confirmado 100.0%, banana 0.00%
T=1 confirmado 44.0%, banana 0.09%
T=2 confirmado 30.2%, banana 1.36%
```

```notes
16 = "Dividir por T pequeno aumenta a distância entre as notas. Com T grande, até banana ganha chance."
```

```rust name=temperatura.rs
// notas de 7 tokens candidatos
// 0 confirmado ... 6 banana
const NOTA: [f64; 7] = [3.2, 2.9, 1.8, 1.1, 0.9, 0.4, -3.0];

fn prob(t: f64) -> [f64; 7] {
    let mut p = [0.0; 7];
    if t == 0.0 {
        // T = 0: pegue o maior
        p[0] = 1.0;
        return p;
    }
    let mut soma = 0.0;
    for (casa, nota) in p.iter_mut().zip(NOTA) {
        *casa = (nota / t).exp();
        soma += *casa;
    }
    for casa in p.iter_mut() {
        *casa /= soma;
    }
    p
}

fn main() {
    for t in [0.0, 1.0, 2.0] {
        let p = prob(t);
        println!(
            "T={t:.0} confirmado {:.1}%, banana {:.2}%",
            100.0 * p[0],
            100.0 * p[6]
        );
    }
}
```

```output
T=0 confirmado 100.0%, banana 0.00%
T=1 confirmado 44.0%, banana 0.09%
T=2 confirmado 30.2%, banana 1.36%
```

```notes
14 = "Dividir por T pequeno aumenta a distância entre as notas. Com T grande, até banana ganha chance."
```

```python name=temperatura.py
from math import exp

NOTAS = [3.2, 2.9, 1.8, 1.1, 0.9, 0.4, -3]
# 0 confirmado ... 6 banana


def prob(t: float) -> list[float]:
    if t == 0:  # T = 0: fica com a maior
        return [1.0] + [0.0] * (len(NOTAS) - 1)
    pesos = [exp(nota / t) for nota in NOTAS]
    soma = sum(pesos)
    return [w / soma for w in pesos]


for t in (0, 1, 2):
    p = prob(t)
    print(f"T={t} confirmado {p[0]:.1%}, banana {p[6]:.2%}")
```

```output
T=0 confirmado 100.0%, banana 0.00%
T=1 confirmado 44.0%, banana 0.09%
T=2 confirmado 30.2%, banana 1.36%
```

```notes
10 = "Dividir por T pequeno aumenta a distância entre as notas. Com T grande, até banana ganha chance."
```

```go name=temperatura.go
package main

import (
	"fmt"
	"math"
)

// 0 confirmado ... 6 banana
var notas = []float64{3.2, 2.9, 1.8, 1.1, 0.9, 0.4, -3}

func prob(t float64) []float64 {
	p := make([]float64, len(notas))
	if t == 0 { // T = 0: fica com a maior
		p[0] = 1
		return p
	}
	soma := 0.0
	for i, nota := range notas {
		p[i] = math.Exp(nota / t)
		soma += p[i]
	}
	for i := range p {
		p[i] /= soma
	}
	return p
}

func main() {
	for _, t := range []float64{0, 1, 2} {
		p := prob(t)
		fmt.Printf("T=%.0f confirmado %.1f%%, banana %.2f%%\n",
			t, 100*p[0], 100*p[6])
	}
}
```

```output
T=0 confirmado 100.0%, banana 0.00%
T=1 confirmado 44.0%, banana 0.09%
T=2 confirmado 30.2%, banana 1.36%
```

```notes
19 = "Dividir por T pequeno aumenta a distância entre as notas. Com T grande, até banana ganha chance."
```

```typescript name=temperatura.ts
// 0 confirmado ... 6 banana
const notas = [3.2, 2.9, 1.8, 1.1, 0.9, 0.4, -3];

function prob(t: number): number[] {
  if (t === 0) {
    // T = 0: fica com a maior
    const maior = Math.max(...notas);
    return notas.map((nota) => (nota === maior ? 1 : 0));
  }
  const pesos = notas.map((nota) => Math.exp(nota / t));
  const soma = pesos.reduce((a, b) => a + b, 0);
  return pesos.map((peso) => peso / soma);
}

for (const t of [0, 1, 2]) {
  const p = prob(t);
  console.log(
    `T=${t} confirmado ${(100 * p[0]).toFixed(1)}%,`,
    `banana ${(100 * p[6]).toFixed(2)}%`,
  );
}
```

```output
T=0 confirmado 100.0%, banana 0.00%
T=1 confirmado 44.0%, banana 0.09%
T=2 confirmado 30.2%, banana 1.36%
```

```kotlin name=temperatura.kt
import java.util.Locale
import kotlin.math.exp

// 0 confirmado ... 6 banana
val notas = listOf(3.2, 2.9, 1.8, 1.1, 0.9, 0.4, -3.0)

fun prob(t: Double): List<Double> {
    if (t == 0.0) { // T = 0: pegue o maior
        val maior = notas.max()
        return notas.map { if (it == maior) 1.0 else 0.0 }
    }
    val pesos = notas.map { exp(it / t) }
    val soma = pesos.sum()
    return pesos.map { it / soma }
}

fun main() {
    for (t in listOf(0.0, 1.0, 2.0)) {
        val p = prob(t)
        val linha = "T=%.0f confirmado %.1f%%, banana %.2f%%"
        println(linha.format(Locale.ROOT,
            t, 100 * p[0], 100 * p[6]))
    }
}
```

```output
T=0 confirmado 100.0%, banana 0.00%
T=1 confirmado 44.0%, banana 0.09%
T=2 confirmado 30.2%, banana 1.36%
```

```notes
12 = "Dividir por T pequeno aumenta a distância entre as notas. Com T grande, até banana ganha chance."
```

```csharp name=Temperatura.cs
using System.Globalization;

var cultura = CultureInfo.GetCultureInfo("pt-BR");
// 0 confirmado ... 6 banana
double[] notas = [3.2, 2.9, 1.8, 1.1, 0.9, 0.4, -3];

foreach (var t in (int[])[0, 1, 2])
{
    var p = Probabilidades(t);
    Console.WriteLine(string.Create(cultura,
        $"T={t} confirmado {100 * p[0]:F1}%, " +
        $"banana {100 * p[6]:F2}%"));
}

double[] Probabilidades(double t)
{
    if (t == 0) // T = 0: fica com a maior
        return [.. notas.Select(n => n == notas.Max() ? 1.0 : 0)];
    double[] pesos = [.. notas.Select(n => Math.Exp(n / t))];
    var soma = pesos.Sum();
    return [.. pesos.Select(peso => peso / soma)];
}
```

```output
T=0 confirmado 100,0%, banana 0,00%
T=1 confirmado 44,0%, banana 0,09%
T=2 confirmado 30,2%, banana 1,36%
```

```notes
19 = "Dividir por T pequeno aumenta a distância entre as notas. Com T grande, até banana ganha chance."
```

```panel
kind = "bars"
title = "Probabilidade de cada token com T = 1"
caption = "Notas do laboratório da página."
unit = "%"
items = [
  { label = "confirmado", value = 44.0, color = "ok", text = "44,0%" },
  { label = "aprovado", value = 32.6, color = "ok", text = "32,6%" },
  { label = "recusado", value = 10.8, color = "tipo", text = "10,8%" },
  { label = "estornado", value = 5.4, color = "tipo", text = "5,4%" },
  { label = "processado", value = 4.4, color = "tipo", text = "4,4%" },
  { label = "cancelado", value = 2.7, color = "tipo", text = "2,7%" },
  { label = "banana", value = 0.1, color = "erro", text = "0,1%" },
]
```

## incidente-transacao.log

{{quiz:c1-incident-1}}

# Buscar por sentido antes de perguntar

- O embedding vira o texto num vetor: sentido parecido fica perto, mesmo sem palavra em comum. O cosseno mede o ângulo.
- Ingestão: corto em chunks, gero o embedding e gravo. Consulta: embedding da pergunta, k mais próximos acima do limite, prompt.
- O prompt manda responder só com o contexto, citar o id e dizer que não sabe. Nada acima do limite: a pergunta vai sem contexto.

## ideia.md

```md
# Achar o trecho certo antes de perguntar
O **embedding** é o endereço do texto numa livraria por assunto: sentido parecido mora perto.
O **cosseno** mede o ângulo entre dois vetores e ignora o tamanho do texto.
O **RAG** (Retrieval-Augmented Generation, Geração Aumentada por Recuperação) busca os **k** trechos mais próximos **acima de um limite** e cola junto da pergunta.
O prompt manda: só com base nisto, cite o id, diga que não sabe.
```

```notes
2 = "Aqui são 3 dimensões nomeadas à mão. Um modelo real gera centenas a milhares, que ninguém sabe nomear (o pgvector do Spring AI usa 1536 por padrão)."
```

```panel
kind = "flow"
title = "Ingestão"
steps = [
  "documento",
  "chunks",
  "embedding",
  "banco vetorial",
]
```

```panel
kind = "flow"
title = "Consulta"
steps = [
  "pergunta",
  "embedding",
  "top-k acima do limite",
  "prompt",
  "LLM",
]
```

## Rag.java

```java
import java.util.*;

public class Rag {
    // dimensões: [cartão, devolução, entrega]
    static Map<String, double[]> base =
        new TreeMap<>(Map.of(
            "ajuda-03", new double[]{2, 1, 0},
            "ajuda-05", new double[]{0, 0, 3},
            "ajuda-08", new double[]{0, 1, 0}));

    static double cos(double[] a, double[] b) {
        double dot = 0, na = 0, nb = 0;
        for (int i = 0; i < a.length; i++) {
            dot += a[i] * b[i];
            na += a[i] * a[i];
            nb += b[i] * b[i];
        }
        if (na == 0 || nb == 0) return 0;
        return dot / Math.sqrt(na * nb);
    }

    static void buscar(String q, double... v) {
        System.out.println("pergunta: " + q);
        int achados = 0;
        for (var t : base.entrySet()) {
            double s = cos(v, t.getValue());
            boolean entra = s >= 0.3; // limite
            if (entra) achados++;
            System.out.printf(Locale.ROOT,
                "  %s %.3f %s%n", t.getKey(), s,
                entra ? "vai ao prompt" : "fica");
        }
        if (achados == 0) System.out.println(
            "  sem contexto: diga que não sabe");
    }

    public static void main(String[] args) {
        buscar("reembolso da fatura", 1, 1, 0);
        buscar("vendem geladeira?", 0, 0, 0);
    }
}
```

```output
pergunta: reembolso da fatura
  ajuda-03 0.949 vai ao prompt
  ajuda-05 0.000 fica
  ajuda-08 0.707 vai ao prompt
pergunta: vendem geladeira?
  ajuda-03 0.000 fica
  ajuda-05 0.000 fica
  ajuda-08 0.000 fica
  sem contexto: diga que não sabe
```

```notes
27 = "O 0.3 é do brinquedo: não existe limite universal. Ele se calibra por modelo, com perguntas de resposta conhecida."
38 = "O ajuda-03 fala em estorno no cartão e vence sem nenhuma palavra igual à pergunta."
```

```rust name=rag.rs
// dimensoes: [cartao, devolucao, entrega]
const BASE: [(&str, [f64; 3]); 3] = [
    ("ajuda-03", [2.0, 1.0, 0.0]),
    ("ajuda-05", [0.0, 0.0, 3.0]),
    ("ajuda-08", [0.0, 1.0, 0.0]),
];

fn cos(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    let dot: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let na: f64 = a.iter().map(|x| x * x).sum();
    let nb: f64 = b.iter().map(|x| x * x).sum();
    if na == 0.0 || nb == 0.0 {
        return 0.0;
    }
    dot / (na * nb).sqrt()
}

fn buscar(q: &str, v: [f64; 3]) {
    println!("pergunta: {q}");
    let mut achados = 0;
    for (id, vec) in &BASE {
        let s = cos(&v, vec);
        let entra = s >= 0.3; // limite
        if entra {
            achados += 1;
        }
        let veredito = if entra { "vai ao prompt" } else { "fica" };
        println!("  {id} {s:.3} {veredito}");
    }
    if achados == 0 {
        println!("  sem contexto: diga que não sabe");
    }
}

fn main() {
    buscar("reembolso da fatura", [1.0, 1.0, 0.0]);
    buscar("vendem geladeira?", [0.0, 0.0, 0.0]);
}
```

```output
pergunta: reembolso da fatura
  ajuda-03 0.949 vai ao prompt
  ajuda-05 0.000 fica
  ajuda-08 0.707 vai ao prompt
pergunta: vendem geladeira?
  ajuda-03 0.000 fica
  ajuda-05 0.000 fica
  ajuda-08 0.000 fica
  sem contexto: diga que não sabe
```

```notes
23 = "O 0.3 é do brinquedo: não existe limite universal. Ele se calibra por modelo, com perguntas de resposta conhecida."
36 = "O ajuda-03 fala em estorno no cartão e vence sem nenhuma palavra igual à pergunta."
```

```python name=rag.py
from math import hypot

# dimensões: [cartão, devolução, entrega]
BASE = {
    "ajuda-03": [2, 1, 0],
    "ajuda-05": [0, 0, 3],
    "ajuda-08": [0, 1, 0],
}


def cos(a: list[int], b: list[int]) -> float:
    norm = hypot(*a) * hypot(*b)
    dot = sum(x * y for x, y in zip(a, b))
    return dot / norm if norm else 0.0


def buscar(pergunta: str, vetor: list[int]) -> None:
    print(f"pergunta: {pergunta}")
    achados = 0
    for chave, trecho in BASE.items():
        nota = cos(vetor, trecho)
        entra = nota >= 0.3  # limiar
        achados += entra
        rotulo = "vai ao prompt" if entra else "fica"
        print(f"  {chave} {nota:.3f} {rotulo}")
    if not achados:
        print("  sem contexto: diga que não sabe")


buscar("reembolso da fatura", [1, 1, 0])
buscar("vendem geladeira?", [0, 0, 0])
```

```output
pergunta: reembolso da fatura
  ajuda-03 0.949 vai ao prompt
  ajuda-05 0.000 fica
  ajuda-08 0.707 vai ao prompt
pergunta: vendem geladeira?
  ajuda-03 0.000 fica
  ajuda-05 0.000 fica
  ajuda-08 0.000 fica
  sem contexto: diga que não sabe
```

```notes
5 = "Aqui são 3 dimensões nomeadas à mão. Um modelo real gera centenas a milhares, que ninguém sabe nomear."
22 = "O 0,3 é do brinquedo: não existe limiar universal. Você calibra por modelo, com perguntas de resposta conhecida."
30 = "ajuda-03 fala de estorno no cartão e vence sem nenhuma palavra em comum com a pergunta."
```

```go name=rag.go
package main

import (
	"fmt"
	"math"
)

type trecho struct {
	id    string
	vetor []float64 // [cartao, devolucao, entrega]
}

// um slice mantem a ordem; percorrer um map, nao
var base = []trecho{
	{"ajuda-03", []float64{2, 1, 0}},
	{"ajuda-05", []float64{0, 0, 3}},
	{"ajuda-08", []float64{0, 1, 0}},
}

func cos(a, b []float64) float64 {
	var dot, na, nb float64
	for i := range a {
		dot += a[i] * b[i]
		na += a[i] * a[i]
		nb += b[i] * b[i]
	}
	if na == 0 || nb == 0 {
		return 0
	}
	return dot / math.Sqrt(na*nb)
}

func buscar(pergunta string, v ...float64) {
	fmt.Println("pergunta:", pergunta)
	achados := 0
	for _, c := range base {
		nota := cos(v, c.vetor)
		rotulo := "fica"
		if nota >= 0.3 { // limiar
			rotulo = "vai ao prompt"
			achados++
		}
		fmt.Printf("  %s %.3f %s\n", c.id, nota, rotulo)
	}
	if achados == 0 {
		fmt.Println("  sem contexto: diga que nao sabe")
	}
}

func main() {
	buscar("reembolso da fatura", 1, 1, 0)
	buscar("vendem geladeira?", 0, 0, 0)
}
```

```output
pergunta: reembolso da fatura
  ajuda-03 0.949 vai ao prompt
  ajuda-05 0.000 fica
  ajuda-08 0.707 vai ao prompt
pergunta: vendem geladeira?
  ajuda-03 0.000 fica
  ajuda-05 0.000 fica
  ajuda-08 0.000 fica
  sem contexto: diga que nao sabe
```

```notes
39 = "O 0.3 é do brinquedo: não existe limite universal. Ele se calibra por modelo, com perguntas de resposta conhecida."
51 = "O ajuda-03 fala em estorno no cartão e vence sem nenhuma palavra igual à pergunta."
```

```typescript name=rag.ts
type Vetor = number[]; // [cartão, devolução, entrega]

const base: { id: string; vetor: Vetor }[] = [
  { id: "ajuda-03", vetor: [2, 1, 0] },
  { id: "ajuda-05", vetor: [0, 0, 3] },
  { id: "ajuda-08", vetor: [0, 1, 0] },
];

function cos(a: Vetor, b: Vetor): number {
  const escalar = (x: Vetor, y: Vetor) =>
    x.reduce((soma, v, i) => soma + v * y[i], 0);
  const normas = Math.sqrt(escalar(a, a) * escalar(b, b));
  return normas === 0 ? 0 : escalar(a, b) / normas;
}

function buscar(pergunta: string, v: Vetor): void {
  console.log("pergunta:", pergunta);
  let achados = 0;
  for (const trecho of base) {
    const nota = cos(v, trecho.vetor);
    let rotulo = "fica";
    if (nota >= 0.3) {
      // limiar
      rotulo = "vai ao prompt";
      achados++;
    }
    console.log(`  ${trecho.id} ${nota.toFixed(3)} ${rotulo}`);
  }
  if (achados === 0) {
    console.log("  sem contexto: diga que não sabe");
  }
}

buscar("reembolso da fatura", [1, 1, 0]);
buscar("vendem geladeira?", [0, 0, 0]);
```

```output
pergunta: reembolso da fatura
  ajuda-03 0.949 vai ao prompt
  ajuda-05 0.000 fica
  ajuda-08 0.707 vai ao prompt
pergunta: vendem geladeira?
  ajuda-03 0.000 fica
  ajuda-05 0.000 fica
  ajuda-08 0.000 fica
  sem contexto: diga que não sabe
```

```notes
22 = "O 0.3 é do brinquedo: calibre o seu por modelo, com perguntas de resposta conhecida."
34 = "O ajuda-03 fala em estorno no cartão e vence sem nenhuma palavra igual à pergunta."
```

```kotlin name=rag.kt
import java.util.Locale
import kotlin.math.sqrt

// dimensões: [cartão, devolução, entrega]
val base = sortedMapOf(
    "ajuda-03" to listOf(2.0, 1.0, 0.0),
    "ajuda-05" to listOf(0.0, 0.0, 3.0),
    "ajuda-08" to listOf(0.0, 1.0, 0.0),
)

infix fun List<Double>.dot(outro: List<Double>) =
    zip(outro).sumOf { (x, y) -> x * y }

fun cos(a: List<Double>, b: List<Double>): Double {
    val normas = (a dot a) * (b dot b)
    return if (normas == 0.0) 0.0 else (a dot b) / sqrt(normas)
}

fun buscar(pergunta: String, vararg v: Double) {
    println("pergunta: $pergunta")
    var achados = 0
    for ((id, trecho) in base) {
        val nota = cos(v.toList(), trecho)
        val entra = nota >= 0.3 // limite
        if (entra) achados++
        val destino = if (entra) "vai ao prompt" else "fica"
        println("  $id %.3f $destino".format(Locale.ROOT, nota))
    }
    if (achados == 0) println("  sem contexto: diga que não sabe")
}

fun main() {
    buscar("reembolso da fatura", 1.0, 1.0, 0.0)
    buscar("vendem geladeira?", 0.0, 0.0, 0.0)
}
```

```output
pergunta: reembolso da fatura
  ajuda-03 0.949 vai ao prompt
  ajuda-05 0.000 fica
  ajuda-08 0.707 vai ao prompt
pergunta: vendem geladeira?
  ajuda-03 0.000 fica
  ajuda-05 0.000 fica
  ajuda-08 0.000 fica
  sem contexto: diga que não sabe
```

```notes
24 = "O 0.3 é do brinquedo: não existe limite universal. Ele se calibra por modelo, com perguntas de resposta conhecida."
33 = "O ajuda-03 fala em estorno no cartão e vence sem nenhuma palavra igual à pergunta."
```

```csharp name=Rag.cs
using System.Globalization;

var cultura = CultureInfo.GetCultureInfo("pt-BR");
// dimensões: [cartão, devolução, entrega]
(string Id, double[] Vetor)[] trechos =
[
    ("ajuda-03", [2, 1, 0]),
    ("ajuda-05", [0, 0, 3]),
    ("ajuda-08", [0, 1, 0]),
];

Buscar("reembolso da fatura", [1, 1, 0]);
Buscar("vendem geladeira?", [0, 0, 0]);

void Buscar(string pergunta, double[] vetor)
{
    Console.WriteLine($"pergunta: {pergunta}");
    var achados = 0;
    foreach (var (id, outro) in trechos)
    {
        var nota = Cosseno(vetor, outro);
        var entra = nota >= 0.3; // limite
        if (entra) achados++;
        var destino = entra ? "vai ao prompt" : "fica";
        Console.WriteLine(string.Create(cultura,
            $"  {id} {nota:F3} {destino}"));
    }
    if (achados == 0)
        Console.WriteLine("  sem contexto: diga que não sabe");
}

static double Cosseno(double[] a, double[] b)
{
    var escalar = a.Zip(b, (x, y) => x * y).Sum();
    var na = a.Sum(x => x * x);
    var nb = b.Sum(x => x * x);
    if (na == 0 || nb == 0) return 0;
    return escalar / Math.Sqrt(na * nb);
}
```

```output
pergunta: reembolso da fatura
  ajuda-03 0,949 vai ao prompt
  ajuda-05 0,000 fica
  ajuda-08 0,707 vai ao prompt
pergunta: vendem geladeira?
  ajuda-03 0,000 fica
  ajuda-05 0,000 fica
  ajuda-08 0,000 fica
  sem contexto: diga que não sabe
```

```notes
22 = "O 0,3 é do brinquedo: não existe limite universal. Ele se calibra por modelo, com perguntas de resposta conhecida."
7 = "O ajuda-03 fala em estorno no cartão e vence sem nenhuma palavra igual à pergunta."
```

## incidente-politica.log

{{quiz:c2-incident-1}}

# O RAG erra na busca

- Se o trecho certo não chega ao prompt, nenhum modelo acerta. Antes de trocar o LLM, meço a busca com um golden set e o recall@k.
- O pgvector guarda o vetor no Postgres, e o HNSW é aproximado: não varre a tabela, e quase sempre acha os vizinhos.
- Vetores de modelos diferentes não se comparam: trocar o modelo é migração. Reindexo numa tabela nova e viro a leitura de uma vez.
- Termo exato, como código de erro, escapa do vetor: aí entra a busca híbrida, com full-text.

## ideia.md

```md
# Se o trecho certo não chega, nenhum modelo acerta
O **pgvector** põe o tipo `vector`, o operador `<=>` e o índice no Postgres que você já opera.
O **HNSW** (Hierarchical Navigable Small World, Mundo Pequeno Navegável Hierárquico) é aproximado: acha quase sempre os vizinhos, sem varrer a tabela.
Alavancas: tamanho e sobreposição do chunk, título e seção como metadados, filtro, busca híbrida e rerank.
Medir a busca à parte é o que separa demo de produção.
Cada modelo de embedding gera o **seu próprio espaço**: vetores de modelos diferentes não se comparam, nem com a mesma dimensão.
```

```notes
2 = "`<=>` devolve distância de cosseno: similaridade = 1 - distância."
```

```panel
kind = "table"
title = "No banco e no Spring"
caption = "O operador do índice tem de ser o da consulta. A dimensions da config é a dimensão do modelo."
header = ["Onde", "Código"]
rows = [
  ["Índice", "`CREATE INDEX ... USING hnsw (embedding vector_cosine_ops)`"],
  ["Consulta", "`ORDER BY embedding <=> :q LIMIT 3`"],
  ["Spring AI", "`SearchRequest.builder().topK(3).similarityThreshold(0.5)` + `QuestionAnswerAdvisor`"],
]
```

## RecallK.java

```java
import java.util.*;

public class RecallK {
    // pergunta, trecho certo, ranking da busca
    record Caso(String q, String certo,
                List<String> ranking) {}

    static Caso c(String q, String ok, String... r) {
        return new Caso(q, ok, List.of(r));
    }

    static final List<Caso> GOLDEN = List.of(
        c("dinheiro de volta", "ajuda-03",
          "ajuda-04", "ajuda-03", "ajuda-08"),
        c("prazo do boleto", "ajuda-02",
          "ajuda-02", "ajuda-01", "ajuda-05"),
        c("trocar tamanho", "ajuda-08",
          "ajuda-08", "ajuda-06", "ajuda-03"),
        c("cancelar pedido", "ajuda-06",
          "ajuda-06", "ajuda-08", "ajuda-05"),
        c("erro E-1042 no boleto", "ajuda-09",
          "ajuda-02", "ajuda-01", "ajuda-05"));

    static void recall(int k) {
        int ok = 0;
        for (var c : GOLDEN) {
            var topo = c.ranking().subList(0, k);
            if (topo.contains(c.certo())) ok++;
            else if (k == 3)
                System.out.println("falhou: " + c.q());
        }
        System.out.printf(Locale.ROOT,
            "recall@%d = %.2f%n",
            k, (double) ok / GOLDEN.size());
    }

    public static void main(String[] args) {
        recall(1);
        recall(3);
    }
}
```

```output
recall@1 = 0.60
falhou: erro E-1042 no boleto
recall@3 = 0.80
```

```notes
30 = "O embedding pega o sentido, não a sequência E-1042: é o caso da busca híbrida."
34 = "recall@k é a fração das perguntas em que o trecho certo aparece no top-k."
```

```rust name=recall_k.rs
// pergunta, trecho certo, ranking da busca
struct Caso {
    q: &'static str,
    certo: &'static str,
    ranking: [&'static str; 3],
}

const GOLDEN: [Caso; 5] = [
    Caso { q: "dinheiro de volta", certo: "ajuda-03",
           ranking: ["ajuda-04", "ajuda-03", "ajuda-08"] },
    Caso { q: "prazo do boleto", certo: "ajuda-02",
           ranking: ["ajuda-02", "ajuda-01", "ajuda-05"] },
    Caso { q: "trocar tamanho", certo: "ajuda-08",
           ranking: ["ajuda-08", "ajuda-06", "ajuda-03"] },
    Caso { q: "cancelar pedido", certo: "ajuda-06",
           ranking: ["ajuda-06", "ajuda-08", "ajuda-05"] },
    Caso { q: "erro E-1042 no boleto", certo: "ajuda-09",
           ranking: ["ajuda-02", "ajuda-01", "ajuda-05"] },
];

fn recall(k: usize) {
    let mut ok = 0;
    for c in &GOLDEN {
        let topo = &c.ranking[..k];
        if topo.contains(&c.certo) {
            ok += 1;
        } else if k == 3 {
            println!("falhou: {}", c.q);
        }
    }
    println!("recall@{k} = {:.2}", ok as f64 / GOLDEN.len() as f64);
}

fn main() {
    recall(1);
    recall(3);
}
```

```output
recall@1 = 0.60
falhou: erro E-1042 no boleto
recall@3 = 0.80
```

```notes
17 = "O embedding pega o sentido, não a sequência E-1042: é o caso da busca híbrida."
31 = "recall@k é a fração das perguntas em que o trecho certo aparece no top-k."
```

```python name=recall_k.py
from typing import NamedTuple


class Caso(NamedTuple):
    pergunta: str
    certo: str  # o trecho certo
    ranking: list[str]  # o que a busca devolveu


OURO = [
    Caso("dinheiro de volta", "ajuda-03", ["ajuda-04", "ajuda-03", "ajuda-08"]),
    Caso("prazo do boleto", "ajuda-02", ["ajuda-02", "ajuda-01", "ajuda-05"]),
    Caso("trocar tamanho", "ajuda-08", ["ajuda-08", "ajuda-06", "ajuda-03"]),
    Caso("cancelar pedido", "ajuda-06", ["ajuda-06", "ajuda-08", "ajuda-05"]),
    Caso("erro E-1042 no boleto", "ajuda-09",
         ["ajuda-02", "ajuda-01", "ajuda-05"]),
]


def recall(k: int) -> None:
    ok = 0
    for caso in OURO:
        if caso.certo in caso.ranking[:k]:
            ok += 1
        elif k == 3:
            print(f"falhou: {caso.pergunta}")
    print(f"recall@{k} = {ok / len(OURO):.2f}")


recall(1)
recall(3)
```

```output
recall@1 = 0.60
falhou: erro E-1042 no boleto
recall@3 = 0.80
```

```notes
15 = "O embedding pega o sentido, não a sequência E-1042: é o caso da busca híbrida."
23 = "recall@k é a fração das perguntas em que o trecho certo aparece no top-k."
```

```go name=recall_k.go
package main

import (
	"fmt"
	"slices"
)

// pergunta, o trecho certo, o que a busca devolveu
type caso struct {
	pergunta, certo string
	ranking         []string
}

var ouro = []caso{
	{"dinheiro de volta", "ajuda-03",
		[]string{"ajuda-04", "ajuda-03", "ajuda-08"}},
	{"prazo do boleto", "ajuda-02",
		[]string{"ajuda-02", "ajuda-01", "ajuda-05"}},
	{"trocar tamanho", "ajuda-08",
		[]string{"ajuda-08", "ajuda-06", "ajuda-03"}},
	{"cancelar pedido", "ajuda-06",
		[]string{"ajuda-06", "ajuda-08", "ajuda-05"}},
	{"erro E-1042 no boleto", "ajuda-09",
		[]string{"ajuda-02", "ajuda-01", "ajuda-05"}},
}

func recall(k int) {
	ok := 0
	for _, c := range ouro {
		if slices.Contains(c.ranking[:k], c.certo) {
			ok++
		} else if k == 3 {
			fmt.Println("falhou:", c.pergunta)
		}
	}
	fmt.Printf("recall@%d = %.2f\n",
		k, float64(ok)/float64(len(ouro)))
}

func main() {
	recall(1)
	recall(3)
}
```

```output
recall@1 = 0.60
falhou: erro E-1042 no boleto
recall@3 = 0.80
```

```notes
23 = "O embedding pega o sentido, não a sequência E-1042: é o caso da busca híbrida."
36 = "recall@k é a fração das perguntas em que o trecho certo aparece no top-k."
```

```typescript name=recall_k.ts
// pergunta, o trecho certo, o que a busca devolveu
const ouro = [
  ["dinheiro de volta", "ajuda-03",
    ["ajuda-04", "ajuda-03", "ajuda-08"]],
  ["prazo do boleto", "ajuda-02",
    ["ajuda-02", "ajuda-01", "ajuda-05"]],
  ["trocar tamanho", "ajuda-08",
    ["ajuda-08", "ajuda-06", "ajuda-03"]],
  ["cancelar pedido", "ajuda-06",
    ["ajuda-06", "ajuda-08", "ajuda-05"]],
  ["erro E-1042 no boleto", "ajuda-09",
    ["ajuda-02", "ajuda-01", "ajuda-05"]],
] as const;

function recall(k: number): void {
  let ok = 0;
  for (const [pergunta, certo, ranking] of ouro) {
    const topo: readonly string[] = ranking.slice(0, k);
    if (topo.includes(certo)) ok++;
    else if (k === 3) console.log("falhou:", pergunta);
  }
  const taxa = (ok / ouro.length).toFixed(2);
  console.log(`recall@${k} = ${taxa}`);
}

recall(1);
recall(3);
```

```output
recall@1 = 0.60
falhou: erro E-1042 no boleto
recall@3 = 0.80
```

```notes
11 = "O embedding pega o sentido, não a sequência E-1042: é o caso da busca híbrida."
19 = "recall@k é a fração das perguntas em que o trecho certo aparece no top-k."
```

```kotlin name=recall_k.kt
import java.util.Locale

// pergunta, trecho certo, ranking da busca
data class Caso(
    val pergunta: String,
    val certo: String,
    val ranking: List<String>,
)

fun caso(q: String, certo: String, vararg ranking: String) =
    Caso(q, certo, ranking.toList())

val golden = listOf(
    caso("dinheiro de volta", "ajuda-03",
        "ajuda-04", "ajuda-03", "ajuda-08"),
    caso("prazo do boleto", "ajuda-02",
        "ajuda-02", "ajuda-01", "ajuda-05"),
    caso("trocar tamanho", "ajuda-08",
        "ajuda-08", "ajuda-06", "ajuda-03"),
    caso("cancelar pedido", "ajuda-06",
        "ajuda-06", "ajuda-08", "ajuda-05"),
    caso("erro E-1042 no boleto", "ajuda-09",
        "ajuda-02", "ajuda-01", "ajuda-05"),
)

fun recall(k: Int) {
    val (acertos, erros) =
        golden.partition { it.certo in it.ranking.take(k) }
    if (k == 3)
        erros.forEach { println("falhou: ${it.pergunta}") }
    val taxa = acertos.size.toDouble() / golden.size
    println("recall@$k = %.2f".format(Locale.ROOT, taxa))
}

fun main() {
    recall(1)
    recall(3)
}
```

```output
recall@1 = 0.60
falhou: erro E-1042 no boleto
recall@3 = 0.80
```

```notes
22 = "O embedding pega o sentido, não a sequência E-1042: é o caso da busca híbrida."
31 = "recall@k é a fração das perguntas em que o trecho certo aparece no top-k."
```

```csharp name=RecallK.cs
using System.Globalization;

var cultura = CultureInfo.GetCultureInfo("pt-BR");
// pergunta, trecho certo, ranking da busca
Caso[] casos =
[
    new("dinheiro de volta", "ajuda-03",
        ["ajuda-04", "ajuda-03", "ajuda-08"]),
    new("prazo do boleto", "ajuda-02",
        ["ajuda-02", "ajuda-01", "ajuda-05"]),
    new("trocar tamanho", "ajuda-08",
        ["ajuda-08", "ajuda-06", "ajuda-03"]),
    new("cancelar pedido", "ajuda-06",
        ["ajuda-06", "ajuda-08", "ajuda-05"]),
    new("erro E-1042 no boleto", "ajuda-09",
        ["ajuda-02", "ajuda-01", "ajuda-05"]),
];

Medir(1);
Medir(3);

void Medir(int k)
{
    var falhas = casos
        .Where(c => !c.Ranking.Take(k).Contains(c.Certo))
        .ToList();
    if (k == 3)
        foreach (var caso in falhas)
            Console.WriteLine($"falhou: {caso.Pergunta}");
    var recall = 1 - (double)falhas.Count / casos.Length;
    Console.WriteLine(string.Create(cultura,
        $"recall@{k} = {recall:F2}"));
}

record Caso(string Pergunta, string Certo, string[] Ranking);
```

```output
recall@1 = 0,60
falhou: erro E-1042 no boleto
recall@3 = 0,80
```

```notes
15 = "O embedding pega o sentido, não a sequência E-1042: é o caso da busca híbrida."
30 = "recall@k é a fração das perguntas em que o trecho certo aparece no top-k."
```

## incidente-embedding.log

{{quiz:c3-incident-1}}

# O modelo pede, seu código executa

- No tool calling mando nome, descrição e JSON Schema. O modelo devolve um pedido, meu código executa e chamo de novo: esse loop é o agente.
- Argumento de tool é entrada não confiável, como um request da internet. A identidade vem da sessão.
- Prompt injection não se resolve com prompt. O loop tem teto de voltas, tempo e custo, e ação irreversível pede confirmação.
- Saída estruturada: o schema no prompt ou imposto pelo provedor. Valido os valores antes de gravar.

## ideia.md

```md
# O consultor pede, o atendente decide
O consultor ao telefone só **pede**: "o status do pedido 4512".
Quem tem o login, decide e lê a tela é o atendente: **seu código**.
Você manda nome, descrição e JSON Schema. O modelo pede, você executa e chama de novo.
```

```notes
2 = "Ferramentas do próprio provedor, como busca na web, rodam lá. As suas rodam no seu código."
```

```panel
kind = "table"
title = "Quem faz o quê"
header = ["Peça", "Quem decide", "Quem executa", "O que você valida"]
rows = [
  ["Resposta em texto", "modelo", "ninguém", "se usou o contexto e citou a fonte"],
  ["Saída estruturada", "modelo, preso ao schema só se o provedor impõe", "seu código converte", "valores dentro das regras"],
  ["Tool call", "modelo escolhe tool e argumentos", "seu código", "argumentos e permissão do usuário"],
  ["Agente", "modelo, a cada volta", "seu código, em loop", "teto de voltas, tempo e custo; confirmação humana no irreversível"],
]
```

## LoopDeFerramentas.java

```java
import java.util.*;

public class LoopDeFerramentas {
    sealed interface Msg permits Pede, Volta, Fala {}
    record Pede(String id) implements Msg {}
    record Volta(String json) implements Msg {}
    record Fala(String texto) implements Msg {}

    record Pedido(long cliente, String status) {}
    static final Map<String, Pedido> PEDIDOS = Map.of(
        "4512", new Pedido(77, "em trânsito"),
        "9001", new Pedido(12, "entregue"));

    // modelo de mentira: pede a tool, depois fala
    static Msg modelo(List<Msg> conversa, String id) {
        if (conversa.isEmpty()) return new Pede(id);
        var v = (Volta) conversa.getLast();
        if (v.json().startsWith("erro"))
            return new Fala("Não achei esse pedido.");
        return new Fala("Seu pedido: " + v.json());
    }

    static String consultar(String id, long logado) {
        var p = PEDIDOS.get(id);
        if (p == null || p.cliente() != logado)
            return "erro: não encontrado";
        return p.status();
    }

    static void atender(String id, long logado) {
        var conversa = new ArrayList<Msg>();
        for (int volta = 1; volta <= 5; volta++) {
            Msg saida = modelo(conversa, id);
            conversa.add(saida);
            switch (saida) {
                case Fala f -> {
                    System.out.println(f.texto());
                    return;
                }
                case Pede p -> conversa.add(new Volta(
                    consultar(p.id(), logado)));
                case Volta v -> throw new Error();
            }
        }
    }

    public static void main(String[] args) {
        atender("4512", 77);
        atender("9001", 77);
    }
}
```

```output
Seu pedido: em trânsito
Não achei esse pedido.
```

```notes
25 = "Responde \"não encontrado\", e não \"proibido\": não vaza que o pedido existe."
30 = "O `logado` vem da sessão autenticada. Do modelo só vem o id, e ele é entrada não confiável."
32 = "Sem teto, um modelo que pede ferramenta sem parar vira um loop caro."
```

```rust name=loop_de_ferramentas.rs
enum Msg {
    Pede(String),  // o modelo pede a ferramenta
    Volta(String), // o que a ferramenta devolveu
    Fala(String),  // o texto final
}

struct Pedido {
    cliente: u64,
    status: &'static str,
}

fn achar_pedido(id: &str) -> Option<Pedido> {
    match id {
        "4512" => Some(Pedido { cliente: 77, status: "em trânsito" }),
        "9001" => Some(Pedido { cliente: 12, status: "entregue" }),
        _ => None,
    }
}

// modelo de mentira: pede a ferramenta, depois fala
fn modelo(conversa: &[Msg], id: &str) -> Msg {
    match conversa.last() {
        None => Msg::Pede(id.to_string()),
        Some(Msg::Volta(v)) if v.starts_with("erro") => {
            Msg::Fala("Não achei esse pedido.".into())
        }
        Some(Msg::Volta(v)) => Msg::Fala(format!("Seu pedido: {v}")),
        Some(_) => unreachable!(),
    }
}

fn consultar(id: &str, logado: u64) -> String {
    match achar_pedido(id) {
        Some(p) if p.cliente == logado => p.status.to_string(),
        _ => "erro: não encontrado".to_string(),
    }
}

fn atender(id: &str, logado: u64) {
    let mut conversa: Vec<Msg> = Vec::new();
    for _volta in 1..=5 {
        let saida = modelo(&conversa, id);
        match saida {
            Msg::Fala(texto) => {
                println!("{texto}");
                return;
            }
            Msg::Pede(p) => {
                conversa.push(Msg::Pede(p.clone()));
                conversa.push(Msg::Volta(consultar(&p, logado)));
            }
            Msg::Volta(_) => unreachable!(),
        }
    }
}

fn main() {
    atender("4512", 77);
    atender("9001", 77);
}
```

```output
Seu pedido: em trânsito
Não achei esse pedido.
```

```notes
35 = "Responde \"não encontrado\", e não \"proibido\": não vaza que o pedido existe."
39 = "O `logado` vem da sessão autenticada. Do modelo só vem o id, e ele é entrada não confiável."
41 = "Sem teto, um modelo que pede ferramenta sem parar vira um loop caro."
```

```python name=loop_de_ferramentas.py
from dataclasses import dataclass


@dataclass
class Pedir:
    id_pedido: str


@dataclass
class Retorno:
    texto: str


@dataclass
class Falar:
    texto: str


# id do pedido -> (cliente, status)
PEDIDOS = {"4512": (77, "em trânsito"), "9001": (12, "entregue")}


# modelo falso: pede a ferramenta, depois fala
def modelo(conversa: list, id_pedido: str) -> Pedir | Falar:
    if not conversa:
        return Pedir(id_pedido)
    retorno = conversa[-1]
    if retorno.texto.startswith("erro"):
        return Falar("Não achei esse pedido.")
    return Falar(f"Seu pedido: {retorno.texto}")


def consultar(id_pedido: str, logado: int) -> str:
    pedido = PEDIDOS.get(id_pedido)
    if pedido is None or pedido[0] != logado:
        return "erro: não encontrado"
    return pedido[1]


def atender(id_pedido: str, logado: int) -> None:
    conversa = []
    for _ in range(5):
        match modelo(conversa, id_pedido):
            case Falar(texto):
                print(texto)
                return
            case Pedir(pedido) as pedir:
                conversa += [pedir, Retorno(consultar(pedido, logado))]


atender("4512", 77)
atender("9001", 77)
```

```output
Seu pedido: em trânsito
Não achei esse pedido.
```

```notes
33 = "O `logado` vem da sessão autenticada. Do modelo só vem o id, e ele é entrada não confiável."
36 = "Responde \"não encontrado\", e não \"proibido\": não vaza que o pedido existe."
42 = "Sem teto, um modelo que pede ferramenta sem parar vira um loop caro."
```

```go name=loop_de_ferramentas.go
package main

import (
	"fmt"
	"strings"
)

type mensagem interface{ eMensagem() }
type pedir struct{ id string }
type retorno struct{ json string }
type falar struct{ texto string }

func (pedir) eMensagem()   {}
func (retorno) eMensagem() {}
func (falar) eMensagem()   {}

type compra struct {
	cliente int
	status  string
}

var compras = map[string]compra{
	"4512": {77, "em transito"},
	"9001": {12, "entregue"},
}

// modelo falso: pede a ferramenta, depois fala
func modelo(conversa []mensagem, id string) mensagem {
	if len(conversa) == 0 {
		return pedir{id}
	}
	r := conversa[len(conversa)-1].(retorno)
	if strings.HasPrefix(r.json, "erro") {
		return falar{"Pedido nao encontrado."}
	}
	return falar{"Seu pedido: " + r.json}
}

func consultar(id string, logado int) string {
	c, ok := compras[id]
	if !ok || c.cliente != logado {
		return "erro: nao encontrado"
	}
	return c.status
}

func atender(id string, logado int) {
	var conversa []mensagem
	for range 5 {
		saida := modelo(conversa, id)
		conversa = append(conversa, saida)
		switch m := saida.(type) {
		case falar:
			fmt.Println(m.texto)
			return
		case pedir:
			conversa = append(conversa, retorno{consultar(m.id, logado)})
		}
	}
}

func main() {
	atender("4512", 77)
	atender("9001", 77)
}
```

```output
Seu pedido: em transito
Pedido nao encontrado.
```

```notes
42 = "Não encontrado, e não proibido: a existência do pedido fica escondida."
47 = "`logado` vem da sessão. O id do modelo não é confiável."
49 = "Sem teto, um modelo em loop fica caro."
```

```typescript name=loop_de_ferramentas.ts
type Mensagem =
  | { tipo: "pedir"; id: string }
  | { tipo: "retorno"; texto: string }
  | { tipo: "falar"; texto: string };

const compras = new Map([
  ["4512", { cliente: 77, status: "em trânsito" }],
  ["9001", { cliente: 12, status: "entregue" }],
]);

// modelo falso: pede a ferramenta, depois fala
function modelo(conversa: Mensagem[], id: string): Mensagem {
  const ultima = conversa.at(-1);
  if (ultima?.tipo !== "retorno") return { tipo: "pedir", id };
  const texto = ultima.texto.startsWith("erro")
    ? "Pedido não encontrado."
    : `Seu pedido: ${ultima.texto}`;
  return { tipo: "falar", texto };
}

function consultar(id: string, logado: number): string {
  const compra = compras.get(id);
  // logado vem da sessão; o id veio do modelo
  if (compra?.cliente !== logado) {
    return "erro: não encontrado";
  }
  return compra.status;
}

function atender(id: string, logado: number): void {
  const conversa: Mensagem[] = [];
  // com teto: um modelo em loop fica caro
  for (let volta = 0; volta < 5; volta++) {
    const saida = modelo(conversa, id);
    conversa.push(saida);
    if (saida.tipo === "falar") {
      console.log(saida.texto);
      return;
    }
    if (saida.tipo === "pedir") {
      const texto = consultar(saida.id, logado);
      conversa.push({ tipo: "retorno", texto });
    }
  }
}

atender("4512", 77);
atender("9001", 77);
```

```output
Seu pedido: em trânsito
Pedido não encontrado.
```

```kotlin name=loop_de_ferramentas.kt
sealed interface Msg
data class Pede(val id: String) : Msg
data class Volta(val json: String) : Msg
data class Fala(val texto: String) : Msg

data class Pedido(val cliente: Long, val status: String)
val pedidos = mapOf(
    "4512" to Pedido(77, "em trânsito"),
    "9001" to Pedido(12, "entregue"),
)

// modelo de mentira: pede a tool, depois fala
fun modelo(conversa: List<Msg>, id: String): Msg {
    val volta = conversa.lastOrNull() as Volta? ?: return Pede(id)
    return if (volta.json.startsWith("erro"))
        Fala("Não achei esse pedido.")
    else Fala("Seu pedido: ${volta.json}")
}

// não encontrado, nunca "proibido": não vaza
fun consultar(id: String, logado: Long): String =
    pedidos[id]?.takeIf { it.cliente == logado }?.status
        ?: "erro: não encontrado"

// logado: vem da sessão, não do modelo
fun atender(id: String, logado: Long) {
    val conversa = mutableListOf<Msg>()
    repeat(5) { // teto, senão o loop sai caro
        val saida = modelo(conversa, id)
        conversa += saida
        when (saida) {
            is Fala -> return println(saida.texto)
            is Pede -> conversa += Volta(consultar(saida.id, logado))
            is Volta -> error("o modelo nunca responde a si mesmo")
        }
    }
}

fun main() {
    atender("4512", logado = 77)
    atender("9001", logado = 77)
}
```

```output
Seu pedido: em trânsito
Não achei esse pedido.
```

```csharp name=LoopDeFerramentas.cs
var pedidos = new Dictionary<string, Pedido>
{
    ["4512"] = new(77, "em trânsito"),
    ["9001"] = new(12, "entregue"),
};

Atender("4512", logado: 77);
Atender("9001", logado: 77);

// modelo de mentira: pede a ferramenta, depois fala
static Msg Modelo(List<Msg> conversa, string id) => conversa switch
{
    [] => new Pede(id),
    [.., Volta("erro: não encontrado")] =>
        new Fala("Não achei esse pedido."),
    [.., Volta(var status)] => new Fala($"Seu pedido: {status}"),
    _ => throw new InvalidOperationException(),
};

string Consultar(string id, long logado) =>
    pedidos.TryGetValue(id, out var p) && p.Cliente == logado
        ? p.Status
        : "erro: não encontrado";

void Atender(string id, long logado)
{
    List<Msg> conversa = [];
    for (var volta = 1; volta <= 5; volta++)
    {
        var saida = Modelo(conversa, id);
        conversa.Add(saida);
        switch (saida)
        {
            case Fala(var texto):
                Console.WriteLine(texto);
                return;
            case Pede(var pedido):
                conversa.Add(new Volta(Consultar(pedido, logado)));
                break;
        }
    }
}

record Pedido(long Cliente, string Status);
record Pede(string Id);
record Volta(string Json);
record Fala(string Texto);
union Msg(Pede, Volta, Fala);
```

```output
Seu pedido: em trânsito
Não achei esse pedido.
```

```notes
14 = "Responde \"não encontrado\", e não \"proibido\": não vaza que o pedido existe."
21 = "O `logado` vem da sessão autenticada. Do modelo só vem o id, e ele é entrada não confiável."
28 = "Sem teto, um modelo que pede ferramenta sem parar vira um loop caro."
```

## armadilha.java

{{quiz:c4-trap-1}}

## Triagem.java

```java
import org.springframework.ai.converter.*;

public class Triagem {
    record Chamado(String categoria, int urgencia,
                   String resumo) {}

    public static void main(String[] args) {
        var conv =
            new BeanOutputConverter<>(Chamado.class);
        // o que o .entity() cola no prompt
        for (var l : conv.getFormat().split("\n"))
            if (l.contains("JSON format")
                || l.contains("\"required\""))
                System.out.println(l.strip());

        var c = conv.convert("""
            {"categoria": "PAGAMENTO", "urgencia": 9,
             "resumo": "boleto pago e não baixou"}""");
        System.out.println("convertido: " + c);
        if (c.urgencia() < 1 || c.urgencia() > 5)
            System.out.println("recusado: fora de 1..5");
    }
}
```

```output
Your response should be in JSON format.
"required" : [ "categoria", "resumo", "urgencia" ],
convertido: Chamado[categoria=PAGAMENTO, urgencia=9, resumo=boleto pago e não baixou]
recusado: fora de 1..5
```

```notes
9 = "Para o provedor impor o schema: .advisors(AdvisorParams.ENABLE_NATIVE_STRUCTURED_OUTPUT). Sem suporte, o Spring AI volta ao schema no prompt."
21 = "JSON válido pode estar errado: urgencia 9 converteu sem erro. Quem barra é a sua validação."
```

```rust name=triagem.rs
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Chamado {
    categoria: String,
    urgencia: u8,
    resumo: String,
}

fn main() {
    // o que o modelo devolveu: o formato quem confere é o serde
    let texto = r#"{"categoria": "PAGAMENTO", "urgencia": 9,
        "resumo": "boleto pago e não baixou"}"#;
    let chamado: Chamado = serde_json::from_str(texto).unwrap();
    println!("convertido: {chamado:?}");
    if !(1..=5).contains(&chamado.urgencia) {
        println!("recusado: fora de 1..5");
    }

    // resposta com campo faltando nunca vira Chamado
    let quebrado = r#"{"categoria": "PAGAMENTO", "urgencia": 3}"#;
    if let Err(e) = serde_json::from_str::<Chamado>(quebrado) {
        println!("não convertido: {e}");
    }
}
```

```output
convertido: Chamado { categoria: "PAGAMENTO", urgencia: 9, resumo: "boleto pago e não baixou" }
recusado: fora de 1..5
não convertido: missing field `resumo` at line 1 column 41
```

```notes
14 = "Para o provedor impor o schema, envie o JSON Schema na chamada. Sem suporte, o schema vai no prompt, e o serde ainda confere o formato."
16 = "JSON válido pode estar errado: urgencia 9 converteu sem erro. Quem barra é a sua validação."
```

```python name=triagem.py
from pydantic import BaseModel, ValidationError


class Chamado(BaseModel):
    categoria: str
    urgencia: int  # 1..5, conferido à mão
    resumo: str


print(Chamado.model_json_schema()["required"])
resposta = """{"categoria": "PAGAMENTO", "urgencia": 9,
               "resumo": "boleto pago e não compensado"}"""
chamado = Chamado.model_validate_json(resposta)
print(f"convertido: {chamado!r}")
if not 1 <= chamado.urgencia <= 5:
    print("recusado: fora de 1..5")
try:
    Chamado.model_validate_json('{"categoria": "PAGAMENTO", "urgencia": 2}')
except ValidationError as e:
    error = e.errors()[0]
    print(f"não convertido: {error['msg']} {error['loc']}")
```

```output
['categoria', 'urgencia', 'resumo']
convertido: Chamado(categoria='PAGAMENTO', urgencia=9, resumo='boleto pago e não compensado')
recusado: fora de 1..5
não convertido: Field required ('resumo',)
```

```notes
10 = "Para o provedor impor o schema, envie `model_json_schema()` na chamada. Sem suporte, ele vai no prompt, e o pydantic ainda confere o formato."
15 = "JSON válido pode estar errado: urgencia 9 converteu sem erro. Quem barra é a sua validação."
```

```go name=triagem.go
package main

import (
	"encoding/json"
	"fmt"
	"strings"
)

type chamado struct {
	Categoria string `json:"categoria"`
	Urgencia  int    `json:"urgencia"` // 1..5, conferido aqui
	Resumo    string `json:"resumo"`
}

func converter(resposta string) (c chamado, err error) {
	d := json.NewDecoder(strings.NewReader(resposta))
	d.DisallowUnknownFields()
	err = d.Decode(&c)
	return c, err
}

func main() {
	c, err := converter(`{"categoria": "PAGAMENTO", "urgencia": 9,
		"resumo": "boleto pago e nao compensado"}`)
	fmt.Printf("convertido: %+v %v\n", c, err)
	if c.Urgencia < 1 || c.Urgencia > 5 {
		fmt.Println("recusado: fora de 1..5")
	}

	c, err = converter(`{"categoria": "PAGAMENTO", "urgencia": 2}`)
	fmt.Printf("campo ausente: resumo=%q %v\n", c.Resumo, err)

	_, err = converter(`{"prioridade": "alta"}`)
	fmt.Println("campo a mais:", err)
}
```

```output
convertido: {Categoria:PAGAMENTO Urgencia:9 Resumo:boleto pago e nao compensado} <nil>
recusado: fora de 1..5
campo ausente: resumo="" <nil>
campo a mais: json: unknown field "prioridade"
```

```notes
26 = "Urgência 9 converte sem erro: só a sua validação segura."
30 = "Campo ausente fica zero, sem erro: confira você."
```

```typescript name=triagem.ts
import { z } from "zod";

const Chamado = z.strictObject({
  categoria: z.string(),
  urgencia: z.int(), // 1..5, conferido à mão
  resumo: z.string(),
});

// o schema vai ao modelo e o zod confere a volta
console.log(z.toJSONSchema(Chamado).required);

function converter(resposta: string): void {
  const lido = Chamado.safeParse(JSON.parse(resposta));
  if (!lido.success) {
    for (const { path, code } of lido.error.issues) {
      console.log("não convertido:", code, path);
    }
    return;
  }
  console.log("convertido:", JSON.stringify(lido.data));
  // JSON válido pode estar errado: valide você
  if (lido.data.urgencia < 1 || lido.data.urgencia > 5) {
    console.log("recusado: fora de 1..5");
  }
}

converter(`{"categoria": "PAGAMENTO", "urgencia": 9,
  "resumo": "boleto pago e não compensado"}`);
converter(`{"categoria": "PAGAMENTO", "urgencia": 2}`);
```

```output
[ 'categoria', 'urgencia', 'resumo' ]
convertido: {"categoria":"PAGAMENTO","urgencia":9,"resumo":"boleto pago e não compensado"}
recusado: fora de 1..5
não convertido: invalid_type [ 'resumo' ]
```

```kotlin name=triagem.kt
import kotlinx.serialization.Serializable
import kotlinx.serialization.SerializationException
import kotlinx.serialization.json.Json

@Serializable
data class Chamado(
    val categoria: String,
    val urgencia: Int, // 1..5, conferido à mão
    val resumo: String,
)

// para impor o schema, envie-o na chamada
fun converter(resposta: String): Chamado =
    Json.decodeFromString<Chamado>(resposta)

fun main() {
    // o que o modelo devolveu: o formato é conferido aqui
    val chamado = converter(
        """{"categoria": "PAGAMENTO", "urgencia": 9,
            "resumo": "boleto pago e não baixou"}""",
    )
    println("convertido: $chamado")
    // JSON válido pode estar errado: valide
    if (chamado.urgencia !in 1..5)
        println("recusado: fora de 1..5")

    // uma resposta sem um campo nunca vira um Chamado
    try {
        converter("""{"categoria": "PAGAMENTO", "urgencia": 3}""")
    } catch (e: SerializationException) {
        println("não convertido: ${e.javaClass.simpleName}")
    }
}
```

```output
convertido: Chamado(categoria=PAGAMENTO, urgencia=9, resumo=boleto pago e não baixou)
recusado: fora de 1..5
não convertido: MissingFieldException
```

```csharp name=Triagem.cs
using System.Text.Json;
using System.Text.Json.Schema;

var opcoes = new JsonSerializerOptions(JsonSerializerOptions.Web)
{
    RespectRequiredConstructorParameters = true,
    RespectNullableAnnotations = true,
};
// para o provedor impor o schema, envie-o na chamada
var schema = opcoes.GetJsonSchemaAsNode(typeof(Chamado));
Console.WriteLine($"required: {schema["required"]?.ToJsonString()}");

// o que o modelo devolveu: o formato é conferido aqui
var chamado = Converter("""
    {"categoria": "PAGAMENTO", "urgencia": 9,
     "resumo": "boleto pago e não baixou"}
    """);
Console.WriteLine($"convertido: {chamado}");
// JSON válido pode estar errado: valide
if (chamado.Urgencia is < 1 or > 5)
    Console.WriteLine("recusado: fora de 1..5");

// uma resposta sem um campo nunca vira um Chamado
try
{
    Converter("""{"categoria": "PAGAMENTO", "urgencia": 3}""");
}
catch (JsonException)
{
    Console.WriteLine("não convertido: falta um campo");
}

Chamado Converter(string resposta) =>
    JsonSerializer.Deserialize<Chamado>(resposta, opcoes)
    ?? throw new JsonException("resposta nula");

// urgencia vai de 1 a 5, conferido à mão
record Chamado(string Categoria, int Urgencia, string Resumo);
```

```output
required: ["categoria","urgencia","resumo"]
convertido: Chamado { Categoria = PAGAMENTO, Urgencia = 9, Resumo = boleto pago e não baixou }
recusado: fora de 1..5
não convertido: falta um campo
```

```notes
10 = "Na sua máquina, adicione `#:property PublishAot=false`: o app de um arquivo assume AOT, e este JSON falha. O jogo já adiciona."
20 = "JSON válido pode estar errado: urgencia 9 converteu sem erro. Quem barra é a sua validação."
```

# Mais fundo: o que o entrevistador cava

- Com HNSW, o WHERE filtra depois do índice: dos ~40 candidatos, sobram poucos. O iterative_scan (pgvector 0.8+) resolve.
- A tool pode rodar fora da thread da requisição, onde o SecurityContext está vazio. A identidade vai por toolContext, que nunca chega ao modelo.
- MCP: a descrição da tool é prompt (tool poisoning), e meu servidor nunca repassa o token do usuário para a API de baixo.
- RAG para fatos que mudam ou são privados; fine-tuning para comportamento e formato.

## incidente-filtro.log

{{quiz:c5-incident-1}}

## incidente-threadlocal.log

{{quiz:c5-incident-2}}

## mcp.md

```md
# MCP: uma vez, para qualquer cliente
O **MCP** (Model Context Protocol, Protocolo de Contexto de Modelo) expõe tools, recursos e prompts uma vez para qualquer cliente compatível.
A descrição da tool vai para o prompt: um servidor de terceiros pode mandar ler a config. É o **tool poisoning**.
Defesa: servidor revisado, versão fixada, allowlist, sem segredos no ambiente, confirmação para ler arquivo ou enviar dado.
No SEU servidor: só aceite token com audience = ele mesmo, e chame a API de baixo com credencial própria.
```

```notes
5 = "Repassar o token do usuário (token passthrough) é proibido pela spec: a API de baixo não sabe quem validou o quê. É o confused deputy."
```

```panel
kind = "table"
title = "RAG ou fine-tuning"
caption = "O modelo não guarda o documento: o treino só ajusta probabilidades."
header = ["", "Fine-tuning", "RAG"]
rows = [
  ["O que é", "continuar o treino com exemplos seus", "buscar trechos e pôr no prompt"],
  ["Muda", "como responde: tom, formato, tarefa estreita", "o que ele vê: fatos privados ou que mudam"],
  ["Atualizar", "novo treino", "atualizar o índice"],
]
```

```panel
kind = "text"
title = "Quanto custa"
lines = [
  "O provedor cobra por token, com preço separado para entrada e saída. O de saída costuma custar várias vezes mais.",
  "Num RAG, quase toda a entrada são os trechos recuperados, não a pergunta.",
]
```
