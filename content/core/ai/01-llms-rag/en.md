+++
title = "LLMs, embeddings and RAG in the backend"
npc = "Dr. Hipátia Cosseno"
hello = [
  "Every tube on this bench holds a text turned into numbers.",
  "The model doesn't know the store's policy. I find the right tube and hand it over with the question.",
]
after = "Now you measure the angle before you fill the prompt."

[techniques.similarity-threshold]
name = "Similarity threshold"
desc = "Only chunks above the threshold go into the prompt; if none passes, the question goes without context and the model says it doesn't know."

[techniques.context-window-budget]
name = "The response fits in the window"
desc = "Instructions, history, chunks and the response itself all count against the call's token limit."

[techniques.agent-turn-limit]
name = "Cap on agent turns"
desc = "The tool loop stops at a cap on turns, time and cost, and an irreversible action asks for human confirmation."
+++

# One token at a time

- The LLM draws the next token by likelihood. It looks nothing up, so it makes things up confidently.
- Temperature 0 removes the draw but doesn't guarantee the same answer: test structure and rules, not the exact text.
- The window adds up system, history, chunks and response. The API is stateless: my service sends the whole conversation.
- 300 tokens are 300 steps: seconds of waiting, billed per token. I use streaming and a timeout, and never call the model inside a transaction.

## ideia.md

```md
# One token at a time
The **LLM** (Large Language Model) is your phone's autocorrect after reading a library.
Text becomes **tokens**. Each gets a score, becomes a probability (softmax), and one is drawn.
The drawn one joins the text and the math starts over.
**Temperature** controls the draw: low narrows it, high spreads it.
The **context window** adds up system, history, chunks and the response.
It generates the likely, not the true: it can make things up.
```

```notes
5 = "Temperature 0 doesn't guarantee the same answer: model versions change, server batching adds small differences, and many reasoning models reject the setting."
```

```panel
kind = "table"
title = "What goes over the wire: the JSON (JavaScript Object Notation) messages"
caption = "The whole conversation goes in every call. The history grows, and so does the cost. Boleto: a Brazilian bank slip; Pix: instant payment."
header = ["role", "content"]
rows = [
  ["system", "You are the store's customer support. Be brief."],
  ["user", "How long does a boleto take to clear?"],
  ["assistant", "Up to 3 business days."],
  ["user", "And Pix?"],
]
```

## Temperature.java

```java
import java.util.*;

public class Temperature {
    static final double[] SCORE =
        {3.2, 2.9, 1.8, 1.1, 0.9, 0.4, -3};
    // 0 confirmed ... 6 banana

    static double[] prob(double t) {
        double[] p = new double[SCORE.length];
        if (t == 0) { // T = 0: take the highest
            p[0] = 1;
            return p;
        }
        double sum = 0;
        for (int i = 0; i < p.length; i++) {
            p[i] = Math.exp(SCORE[i] / t);
            sum += p[i];
        }
        for (int i = 0; i < p.length; i++)
            p[i] /= sum;
        return p;
    }

    public static void main(String[] args) {
        for (double t : new double[]{0, 1, 2}) {
            var p = prob(t);
            System.out.printf(Locale.ROOT,
                "T=%.0f confirmed %.1f%%"
                + ", banana %.2f%%%n",
                t, 100 * p[0], 100 * p[6]);
        }
    }
}
```

```output
T=0 confirmed 100.0%, banana 0.00%
T=1 confirmed 44.0%, banana 0.09%
T=2 confirmed 30.2%, banana 1.36%
```

```notes
16 = "Dividing by a small T widens the gap between the scores. With a large T, even banana gets a chance."
```

```rust name=temperature.rs
// scores for 7 candidate tokens
// 0 confirmed ... 6 banana
const SCORE: [f64; 7] = [3.2, 2.9, 1.8, 1.1, 0.9, 0.4, -3.0];

fn prob(t: f64) -> [f64; 7] {
    let mut p = [0.0; 7];
    if t == 0.0 {
        // T = 0: take the highest
        p[0] = 1.0;
        return p;
    }
    let mut sum = 0.0;
    for (slot, score) in p.iter_mut().zip(SCORE) {
        *slot = (score / t).exp();
        sum += *slot;
    }
    for slot in p.iter_mut() {
        *slot /= sum;
    }
    p
}

fn main() {
    for t in [0.0, 1.0, 2.0] {
        let p = prob(t);
        println!(
            "T={t:.0} confirmed {:.1}%, banana {:.2}%",
            100.0 * p[0],
            100.0 * p[6]
        );
    }
}
```

```output
T=0 confirmed 100.0%, banana 0.00%
T=1 confirmed 44.0%, banana 0.09%
T=2 confirmed 30.2%, banana 1.36%
```

```notes
14 = "Dividing by a small T widens the gap between the scores. With a large T, even banana gets a chance."
```

```python name=temperature.py
from math import exp

SCORE = [3.2, 2.9, 1.8, 1.1, 0.9, 0.4, -3]
# 0 confirmed ... 6 banana


def prob(t: float) -> list[float]:
    if t == 0:  # T = 0: take the highest
        return [1.0] + [0.0] * (len(SCORE) - 1)
    weights = [exp(score / t) for score in SCORE]
    total = sum(weights)
    return [w / total for w in weights]


for t in (0, 1, 2):
    p = prob(t)
    print(f"T={t} confirmed {p[0]:.1%}, banana {p[6]:.2%}")
```

```output
T=0 confirmed 100.0%, banana 0.00%
T=1 confirmed 44.0%, banana 0.09%
T=2 confirmed 30.2%, banana 1.36%
```

```notes
10 = "Dividing by a small T widens the gap between the scores. With a large T, even banana gets a chance."
```

```go name=temperature.go
package main

import (
	"fmt"
	"math"
)

// 0 confirmed ... 6 banana
var score = []float64{3.2, 2.9, 1.8, 1.1, 0.9, 0.4, -3}

func prob(t float64) []float64 {
	p := make([]float64, len(score))
	if t == 0 { // T = 0: take the highest
		p[0] = 1
		return p
	}
	sum := 0.0
	for i, s := range score {
		p[i] = math.Exp(s / t)
		sum += p[i]
	}
	for i := range p {
		p[i] /= sum
	}
	return p
}

func main() {
	for _, t := range []float64{0, 1, 2} {
		p := prob(t)
		fmt.Printf("T=%.0f confirmed %.1f%%, banana %.2f%%\n",
			t, 100*p[0], 100*p[6])
	}
}
```

```output
T=0 confirmed 100.0%, banana 0.00%
T=1 confirmed 44.0%, banana 0.09%
T=2 confirmed 30.2%, banana 1.36%
```

```notes
19 = "Dividing by a small T widens the gap between the scores. With a large T, even banana gets a chance."
```

```typescript name=temperature.ts
// 0 confirmed ... 6 banana
const scores = [3.2, 2.9, 1.8, 1.1, 0.9, 0.4, -3];

function prob(t: number): number[] {
  if (t === 0) {
    // T = 0: keep the highest
    const top = Math.max(...scores);
    return scores.map((score) => (score === top ? 1 : 0));
  }
  const weights = scores.map((score) => Math.exp(score / t));
  const sum = weights.reduce((a, b) => a + b, 0);
  return weights.map((w) => w / sum);
}

for (const t of [0, 1, 2]) {
  const p = prob(t);
  console.log(
    `T=${t} confirmed ${(100 * p[0]).toFixed(1)}%,`,
    `banana ${(100 * p[6]).toFixed(2)}%`,
  );
}
```

```output
T=0 confirmed 100.0%, banana 0.00%
T=1 confirmed 44.0%, banana 0.09%
T=2 confirmed 30.2%, banana 1.36%
```

```kotlin name=temperature.kt
import java.util.Locale
import kotlin.math.exp

// 0 confirmed ... 6 banana
val scores = listOf(3.2, 2.9, 1.8, 1.1, 0.9, 0.4, -3.0)

fun prob(t: Double): List<Double> {
    if (t == 0.0) { // T = 0: take the highest
        val best = scores.max()
        return scores.map { if (it == best) 1.0 else 0.0 }
    }
    val weights = scores.map { exp(it / t) }
    val sum = weights.sum()
    return weights.map { it / sum }
}

fun main() {
    for (t in listOf(0.0, 1.0, 2.0)) {
        val p = prob(t)
        val line = "T=%.0f confirmed %.1f%%, banana %.2f%%"
        println(line.format(Locale.ROOT,
            t, 100 * p[0], 100 * p[6]))
    }
}
```

```output
T=0 confirmed 100.0%, banana 0.00%
T=1 confirmed 44.0%, banana 0.09%
T=2 confirmed 30.2%, banana 1.36%
```

```notes
12 = "Dividing by a small T widens the gap between the scores. With a large T, even banana gets a chance."
```

```csharp name=Temperature.cs
using System.Globalization;

var culture = CultureInfo.GetCultureInfo("en-US");
// 0 confirmed ... 6 banana
double[] scores = [3.2, 2.9, 1.8, 1.1, 0.9, 0.4, -3];

foreach (var t in (int[])[0, 1, 2])
{
    var p = Probabilities(t);
    Console.WriteLine(string.Create(culture,
        $"T={t} confirmed {100 * p[0]:F1}%, " +
        $"banana {100 * p[6]:F2}%"));
}

double[] Probabilities(double t)
{
    if (t == 0) // T = 0: keep the highest
        return [.. scores.Select(s => s == scores.Max() ? 1.0 : 0)];
    double[] weights = [.. scores.Select(s => Math.Exp(s / t))];
    var sum = weights.Sum();
    return [.. weights.Select(weight => weight / sum)];
}
```

```output
T=0 confirmed 100.0%, banana 0.00%
T=1 confirmed 44.0%, banana 0.09%
T=2 confirmed 30.2%, banana 1.36%
```

```notes
19 = "Dividing by a small T widens the gap between the scores. With a large T, even banana gets a chance."
```

```panel
kind = "bars"
title = "Probability of each token at T = 1"
caption = "Scores from this page's lab."
unit = "%"
items = [
  { label = "confirmed", value = 44.0, color = "ok", text = "44.0%" },
  { label = "approved", value = 32.6, color = "ok", text = "32.6%" },
  { label = "declined", value = 10.8, color = "tipo", text = "10.8%" },
  { label = "reversed", value = 5.4, color = "tipo", text = "5.4%" },
  { label = "processed", value = 4.4, color = "tipo", text = "4.4%" },
  { label = "canceled", value = 2.7, color = "tipo", text = "2.7%" },
  { label = "banana", value = 0.1, color = "erro", text = "0.1%" },
]
```

## incidente-transacao.log

{{quiz:c1-incident-1}}

# Search by meaning before asking

- The embedding turns text into a vector: similar meaning sits close, even with no word in common. Cosine measures the angle.
- Ingestion: I cut into chunks, generate the embedding and store it. Query: the question's embedding, the k nearest above the threshold, the prompt.
- The prompt says to answer only from the context, cite the id and say it doesn't know. Nothing above the threshold: the question goes without context.

## ideia.md

```md
# Find the right chunk before asking
The **embedding** is the text's address in a bookstore shelved by subject: similar meaning lives close by.
**Cosine** measures the angle between two vectors, ignoring text length.
**RAG** (Retrieval-Augmented Generation) fetches the **k** nearest chunks **above a threshold** and pastes them next to the question.
The prompt says: based only on this, cite the id, say you don't know.
```

```notes
2 = "Here there are 3 dimensions named by hand. A real model generates hundreds to thousands, which nobody can name (Spring AI's pgvector uses 1536 by default)."
```

```panel
kind = "flow"
title = "Ingestion"
steps = [
  "document",
  "chunks",
  "embedding",
  "vector database",
]
```

```panel
kind = "flow"
title = "Query"
steps = [
  "question",
  "embedding",
  "top-k above the threshold",
  "prompt",
  "LLM",
]
```

## Rag.java

```java
import java.util.*;

public class Rag {
    // dimensions: [card, return, delivery]
    static Map<String, double[]> base =
        new TreeMap<>(Map.of(
            "help-03", new double[]{2, 1, 0},
            "help-05", new double[]{0, 0, 3},
            "help-08", new double[]{0, 1, 0}));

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

    static void search(String q, double... v) {
        System.out.println("question: " + q);
        int found = 0;
        for (var t : base.entrySet()) {
            double s = cos(v, t.getValue());
            boolean in = s >= 0.3; // threshold
            if (in) found++;
            System.out.printf(Locale.ROOT,
                "  %s %.3f %s%n", t.getKey(), s,
                in ? "goes to the prompt" : "stays out");
        }
        if (found == 0) System.out.println(
            "  no context: say you don't know");
    }

    public static void main(String[] args) {
        search("invoice refund", 1, 1, 0);
        search("do you sell fridges?", 0, 0, 0);
    }
}
```

```output
question: invoice refund
  help-03 0.949 goes to the prompt
  help-05 0.000 stays out
  help-08 0.707 goes to the prompt
question: do you sell fridges?
  help-03 0.000 stays out
  help-05 0.000 stays out
  help-08 0.000 stays out
  no context: say you don't know
```

```notes
27 = "The 0.3 belongs to the toy: there is no universal threshold. You calibrate it per model, with questions whose answer you know."
38 = "help-03 talks about a reversal on the card and wins without a single word in common with the question."
```

```rust name=rag.rs
// dimensions: [card, return, delivery]
const BASE: [(&str, [f64; 3]); 3] = [
    ("help-03", [2.0, 1.0, 0.0]),
    ("help-05", [0.0, 0.0, 3.0]),
    ("help-08", [0.0, 1.0, 0.0]),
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

fn search(q: &str, v: [f64; 3]) {
    println!("question: {q}");
    let mut found = 0;
    for (id, vec) in &BASE {
        let s = cos(&v, vec);
        let goes_in = s >= 0.3; // threshold
        if goes_in {
            found += 1;
        }
        let verdict = if goes_in { "goes to the prompt" } else { "stays out" };
        println!("  {id} {s:.3} {verdict}");
    }
    if found == 0 {
        println!("  no context: say you don't know");
    }
}

fn main() {
    search("invoice refund", [1.0, 1.0, 0.0]);
    search("do you sell fridges?", [0.0, 0.0, 0.0]);
}
```

```output
question: invoice refund
  help-03 0.949 goes to the prompt
  help-05 0.000 stays out
  help-08 0.707 goes to the prompt
question: do you sell fridges?
  help-03 0.000 stays out
  help-05 0.000 stays out
  help-08 0.000 stays out
  no context: say you don't know
```

```notes
23 = "The 0.3 belongs to the toy: there is no universal threshold. You calibrate it per model, with questions whose answer you know."
36 = "help-03 talks about a reversal on the card and wins without a single word in common with the question."
```

```python name=rag.py
from math import hypot

# dimensions: [card, return, delivery]
BASE = {
    "help-03": [2, 1, 0],
    "help-05": [0, 0, 3],
    "help-08": [0, 1, 0],
}


def cos(a: list[int], b: list[int]) -> float:
    norm = hypot(*a) * hypot(*b)
    dot = sum(x * y for x, y in zip(a, b))
    return dot / norm if norm else 0.0


def search(question: str, vector: list[int]) -> None:
    print(f"question: {question}")
    found = 0
    for key, chunk in BASE.items():
        score = cos(vector, chunk)
        keep = score >= 0.3  # threshold
        found += keep
        label = "goes to the prompt" if keep else "stays out"
        print(f"  {key} {score:.3f} {label}")
    if not found:
        print("  no context: say you don't know")


search("invoice refund", [1, 1, 0])
search("do you sell fridges?", [0, 0, 0])
```

```output
question: invoice refund
  help-03 0.949 goes to the prompt
  help-05 0.000 stays out
  help-08 0.707 goes to the prompt
question: do you sell fridges?
  help-03 0.000 stays out
  help-05 0.000 stays out
  help-08 0.000 stays out
  no context: say you don't know
```

```notes
5 = "3 dimensions named by hand; a real model has thousands."
22 = "No universal threshold: calibrate it per model, with known answers."
30 = "help-03 talks about a reversal on the card and wins without a single word in common with the question."
```

```go name=rag.go
package main

import (
	"fmt"
	"math"
)

type chunk struct {
	id  string
	vec []float64 // [card, return, delivery]
}

// a slice keeps the order; ranging over a map does not
var base = []chunk{
	{"help-03", []float64{2, 1, 0}},
	{"help-05", []float64{0, 0, 3}},
	{"help-08", []float64{0, 1, 0}},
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

func search(q string, v ...float64) {
	fmt.Println("question:", q)
	found := 0
	for _, c := range base {
		s := cos(v, c.vec)
		verdict := "stays out"
		if s >= 0.3 { // threshold
			verdict = "goes to the prompt"
			found++
		}
		fmt.Printf("  %s %.3f %s\n", c.id, s, verdict)
	}
	if found == 0 {
		fmt.Println("  no context: say you don't know")
	}
}

func main() {
	search("invoice refund", 1, 1, 0)
	search("do you sell fridges?", 0, 0, 0)
}
```

```output
question: invoice refund
  help-03 0.949 goes to the prompt
  help-05 0.000 stays out
  help-08 0.707 goes to the prompt
question: do you sell fridges?
  help-03 0.000 stays out
  help-05 0.000 stays out
  help-08 0.000 stays out
  no context: say you don't know
```

```notes
39 = "The 0.3 belongs to the toy: there is no universal threshold. You calibrate it per model, with questions whose answer you know."
51 = "help-03 talks about a reversal on the card and wins without a single word in common with the question."
```

```typescript name=rag.ts
type Vector = number[]; // [card, return, delivery]

const base: { id: string; vector: Vector }[] = [
  { id: "help-03", vector: [2, 1, 0] },
  { id: "help-05", vector: [0, 0, 3] },
  { id: "help-08", vector: [0, 1, 0] },
];

function cos(a: Vector, b: Vector): number {
  const dot = (x: Vector, y: Vector) =>
    x.reduce((sum, v, i) => sum + v * y[i], 0);
  const norms = Math.sqrt(dot(a, a) * dot(b, b));
  return norms === 0 ? 0 : dot(a, b) / norms;
}

function search(question: string, v: Vector): void {
  console.log("question:", question);
  let found = 0;
  for (const chunk of base) {
    const score = cos(v, chunk.vector);
    let label = "stays out";
    if (score >= 0.3) {
      // threshold
      label = "goes to the prompt";
      found++;
    }
    console.log(`  ${chunk.id} ${score.toFixed(3)} ${label}`);
  }
  if (found === 0) {
    console.log("  no context: say you don't know");
  }
}

search("invoice refund", [1, 1, 0]);
search("do you sell fridges?", [0, 0, 0]);
```

```output
question: invoice refund
  help-03 0.949 goes to the prompt
  help-05 0.000 stays out
  help-08 0.707 goes to the prompt
question: do you sell fridges?
  help-03 0.000 stays out
  help-05 0.000 stays out
  help-08 0.000 stays out
  no context: say you don't know
```

```notes
22 = "The 0.3 is the toy's own: calibrate yours per model, with questions of known answer."
34 = "help-03 talks about a reversal on the card and wins without a single word in common with the question."
```

```kotlin name=rag.kt
import java.util.Locale
import kotlin.math.sqrt

// dimensions: [card, return, delivery]
val base = sortedMapOf(
    "help-03" to listOf(2.0, 1.0, 0.0),
    "help-05" to listOf(0.0, 0.0, 3.0),
    "help-08" to listOf(0.0, 1.0, 0.0),
)

infix fun List<Double>.dot(other: List<Double>) =
    zip(other).sumOf { (x, y) -> x * y }

fun cos(a: List<Double>, b: List<Double>): Double {
    val norms = (a dot a) * (b dot b)
    return if (norms == 0.0) 0.0 else (a dot b) / sqrt(norms)
}

fun search(question: String, vararg v: Double) {
    println("question: $question")
    var found = 0
    for ((id, chunk) in base) {
        val score = cos(v.toList(), chunk)
        val fits = score >= 0.3 // threshold
        if (fits) found++
        val fate = if (fits) "goes to the prompt" else "stays out"
        println("  $id %.3f $fate".format(Locale.ROOT, score))
    }
    if (found == 0) println("  no context: say you don't know")
}

fun main() {
    search("invoice refund", 1.0, 1.0, 0.0)
    search("do you sell fridges?", 0.0, 0.0, 0.0)
}
```

```output
question: invoice refund
  help-03 0.949 goes to the prompt
  help-05 0.000 stays out
  help-08 0.707 goes to the prompt
question: do you sell fridges?
  help-03 0.000 stays out
  help-05 0.000 stays out
  help-08 0.000 stays out
  no context: say you don't know
```

```notes
24 = "The 0.3 belongs to the toy: there is no universal threshold. You calibrate it per model, with questions whose answer you know."
33 = "help-03 talks about a reversal on the card and wins without a single word in common with the question."
```

```csharp name=Rag.cs
using System.Globalization;

var culture = CultureInfo.GetCultureInfo("en-US");
// dimensions: [card, return, delivery]
(string Id, double[] Vector)[] chunks =
[
    ("help-03", [2, 1, 0]),
    ("help-05", [0, 0, 3]),
    ("help-08", [0, 1, 0]),
];

Search("invoice refund", [1, 1, 0]);
Search("do you sell fridges?", [0, 0, 0]);

void Search(string question, double[] vector)
{
    Console.WriteLine($"question: {question}");
    var found = 0;
    foreach (var (id, other) in chunks)
    {
        var score = Cosine(vector, other);
        var fits = score >= 0.3; // threshold
        if (fits) found++;
        var target = fits ? "goes to the prompt" : "stays out";
        Console.WriteLine(string.Create(culture,
            $"  {id} {score:F3} {target}"));
    }
    if (found == 0)
        Console.WriteLine("  no context: say you don't know");
}

static double Cosine(double[] a, double[] b)
{
    var dot = a.Zip(b, (x, y) => x * y).Sum();
    var na = a.Sum(x => x * x);
    var nb = b.Sum(x => x * x);
    if (na == 0 || nb == 0) return 0;
    return dot / Math.Sqrt(na * nb);
}
```

```output
question: invoice refund
  help-03 0.949 goes to the prompt
  help-05 0.000 stays out
  help-08 0.707 goes to the prompt
question: do you sell fridges?
  help-03 0.000 stays out
  help-05 0.000 stays out
  help-08 0.000 stays out
  no context: say you don't know
```

```notes
22 = "The 0.3 belongs to the toy: there is no universal threshold. You calibrate it per model, with questions whose answer you know."
7 = "help-03 talks about a reversal on the card and wins without a single word in common with the question."
```

## incidente-politica.log

{{quiz:c2-incident-1}}

# RAG goes wrong at the search

- If the right chunk doesn't reach the prompt, no model gets it right. Before swapping the LLM, I measure the search with a golden set and recall@k.
- pgvector stores the vector in Postgres, and HNSW is approximate: it doesn't scan the table, and it almost always finds the neighbors.
- Vectors from different models don't compare: changing the model is a migration. I reindex into a new table and switch reads over at once.
- An exact term, like an error code, slips past the vector: that's where hybrid search, with full-text, comes in.

## ideia.md

```md
# If the right chunk doesn't arrive, no model gets it right
**pgvector** adds the `vector` type, the `<=>` operator and the index to the Postgres you already run.
**HNSW** (Hierarchical Navigable Small World) is approximate: it almost always finds the neighbors, without scanning the table.
Levers: chunk size and overlap, title and section as metadata, filter, hybrid search and rerank.
Measuring the search on its own is what separates a demo from production.
Each embedding model makes **its own space**: vectors from different models don't compare, not even with the same dimension.
```

```notes
2 = "`<=>` returns cosine distance: similarity = 1 - distance."
```

```panel
kind = "table"
title = "In the database and in Spring"
caption = "The index operator must be the query's. The dimensions in the config is the model's dimension."
header = ["Where", "Code"]
rows = [
  ["Index", "`CREATE INDEX ... USING hnsw (embedding vector_cosine_ops)`"],
  ["Query", "`ORDER BY embedding <=> :q LIMIT 3`"],
  ["Spring AI", "`SearchRequest.builder().topK(3).similarityThreshold(0.5)` + `QuestionAnswerAdvisor`"],
]
```

## RecallK.java

```java
import java.util.*;

public class RecallK {
    // question, right chunk, search ranking
    record Case(String q, String right,
                List<String> ranking) {}

    static Case c(String q, String ok, String... r) {
        return new Case(q, ok, List.of(r));
    }

    static final List<Case> GOLDEN = List.of(
        c("money back", "help-03",
          "help-04", "help-03", "help-08"),
        c("boleto deadline", "help-02",
          "help-02", "help-01", "help-05"),
        c("change size", "help-08",
          "help-08", "help-06", "help-03"),
        c("cancel order", "help-06",
          "help-06", "help-08", "help-05"),
        c("error E-1042 on boleto", "help-09",
          "help-02", "help-01", "help-05"));

    static void recall(int k) {
        int ok = 0;
        for (var c : GOLDEN) {
            var top = c.ranking().subList(0, k);
            if (top.contains(c.right())) ok++;
            else if (k == 3)
                System.out.println("failed: " + c.q());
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
failed: error E-1042 on boleto
recall@3 = 0.80
```

```notes
30 = "The embedding captures the meaning, not the sequence E-1042: that's the case for hybrid search."
34 = "recall@k is the fraction of questions where the right chunk shows up in the top-k."
```

```rust name=recall_k.rs
// question, right chunk, search ranking
struct Case {
    q: &'static str,
    right: &'static str,
    ranking: [&'static str; 3],
}

const GOLDEN: [Case; 5] = [
    Case { q: "money back", right: "help-03",
           ranking: ["help-04", "help-03", "help-08"] },
    Case { q: "boleto deadline", right: "help-02",
           ranking: ["help-02", "help-01", "help-05"] },
    Case { q: "change size", right: "help-08",
           ranking: ["help-08", "help-06", "help-03"] },
    Case { q: "cancel order", right: "help-06",
           ranking: ["help-06", "help-08", "help-05"] },
    Case { q: "error E-1042 on boleto", right: "help-09",
           ranking: ["help-02", "help-01", "help-05"] },
];

fn recall(k: usize) {
    let mut ok = 0;
    for c in &GOLDEN {
        let top = &c.ranking[..k];
        if top.contains(&c.right) {
            ok += 1;
        } else if k == 3 {
            println!("failed: {}", c.q);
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
failed: error E-1042 on boleto
recall@3 = 0.80
```

```notes
17 = "The embedding captures the meaning, not the sequence E-1042: that's the case for hybrid search."
31 = "recall@k is the fraction of questions where the right chunk shows up in the top-k."
```

```python name=recall_k.py
from typing import NamedTuple


class Case(NamedTuple):
    question: str
    right: str  # the right chunk
    ranking: list[str]  # what the search returned


GOLDEN = [
    Case("money back", "help-03", ["help-04", "help-03", "help-08"]),
    Case("boleto deadline", "help-02", ["help-02", "help-01", "help-05"]),
    Case("change size", "help-08", ["help-08", "help-06", "help-03"]),
    Case("cancel order", "help-06", ["help-06", "help-08", "help-05"]),
    Case("error E-1042 on boleto", "help-09",
         ["help-02", "help-01", "help-05"]),
]


def recall(k: int) -> None:
    ok = 0
    for case in GOLDEN:
        if case.right in case.ranking[:k]:
            ok += 1
        elif k == 3:
            print(f"failed: {case.question}")
    print(f"recall@{k} = {ok / len(GOLDEN):.2f}")


recall(1)
recall(3)
```

```output
recall@1 = 0.60
failed: error E-1042 on boleto
recall@3 = 0.80
```

```notes
15 = "The embedding captures the meaning, not the sequence E-1042: that's the case for hybrid search."
23 = "recall@k is the fraction of questions where the right chunk shows up in the top-k."
```

```go name=recall_k.go
package main

import (
	"fmt"
	"slices"
)

// question, right chunk, search ranking
type testCase struct {
	question, right string
	ranking         []string
}

var golden = []testCase{
	{"money back", "help-03",
		[]string{"help-04", "help-03", "help-08"}},
	{"boleto deadline", "help-02",
		[]string{"help-02", "help-01", "help-05"}},
	{"change size", "help-08",
		[]string{"help-08", "help-06", "help-03"}},
	{"cancel order", "help-06",
		[]string{"help-06", "help-08", "help-05"}},
	{"error E-1042 on boleto", "help-09",
		[]string{"help-02", "help-01", "help-05"}},
}

func recall(k int) {
	ok := 0
	for _, c := range golden {
		if slices.Contains(c.ranking[:k], c.right) {
			ok++
		} else if k == 3 {
			fmt.Println("failed:", c.question)
		}
	}
	fmt.Printf("recall@%d = %.2f\n",
		k, float64(ok)/float64(len(golden)))
}

func main() {
	recall(1)
	recall(3)
}
```

```output
recall@1 = 0.60
failed: error E-1042 on boleto
recall@3 = 0.80
```

```notes
23 = "The embedding captures the meaning, not the sequence E-1042: that's the case for hybrid search."
36 = "recall@k is the fraction of questions where the right chunk shows up in the top-k."
```

```typescript name=recall_k.ts
// question, the right chunk, what search returned
const golden = [
  ["money back", "help-03",
    ["help-04", "help-03", "help-08"]],
  ["boleto due date", "help-02",
    ["help-02", "help-01", "help-05"]],
  ["change size", "help-08",
    ["help-08", "help-06", "help-03"]],
  ["cancel order", "help-06",
    ["help-06", "help-08", "help-05"]],
  ["error E-1042 on boleto", "help-09",
    ["help-02", "help-01", "help-05"]],
] as const;

function recall(k: number): void {
  let ok = 0;
  for (const [question, right, ranking] of golden) {
    const top: readonly string[] = ranking.slice(0, k);
    if (top.includes(right)) ok++;
    else if (k === 3) console.log("failed:", question);
  }
  const rate = (ok / golden.length).toFixed(2);
  console.log(`recall@${k} = ${rate}`);
}

recall(1);
recall(3);
```

```output
recall@1 = 0.60
failed: error E-1042 on boleto
recall@3 = 0.80
```

```notes
11 = "The embedding captures the meaning, not the sequence E-1042: that's the case for hybrid search."
19 = "recall@k is the fraction of questions where the right chunk shows up in the top-k."
```

```kotlin name=recall_k.kt
import java.util.Locale

// question, right chunk, search ranking
data class Case(
    val question: String,
    val right: String,
    val ranking: List<String>,
)

fun case(q: String, right: String, vararg ranking: String) =
    Case(q, right, ranking.toList())

val golden = listOf(
    case("money back", "help-03",
        "help-04", "help-03", "help-08"),
    case("boleto deadline", "help-02",
        "help-02", "help-01", "help-05"),
    case("change size", "help-08",
        "help-08", "help-06", "help-03"),
    case("cancel order", "help-06",
        "help-06", "help-08", "help-05"),
    case("error E-1042 on boleto", "help-09",
        "help-02", "help-01", "help-05"),
)

fun recall(k: Int) {
    val (hits, misses) =
        golden.partition { it.right in it.ranking.take(k) }
    if (k == 3)
        misses.forEach { println("failed: ${it.question}") }
    val rate = hits.size.toDouble() / golden.size
    println("recall@$k = %.2f".format(Locale.ROOT, rate))
}

fun main() {
    recall(1)
    recall(3)
}
```

```output
recall@1 = 0.60
failed: error E-1042 on boleto
recall@3 = 0.80
```

```notes
22 = "The embedding captures the meaning, not the sequence E-1042: that's the case for hybrid search."
31 = "recall@k is the fraction of questions where the right chunk shows up in the top-k."
```

```csharp name=RecallK.cs
using System.Globalization;

var culture = CultureInfo.GetCultureInfo("en-US");
// question, right chunk, search ranking
Case[] cases =
[
    new("money back", "help-03",
        ["help-04", "help-03", "help-08"]),
    new("boleto deadline", "help-02",
        ["help-02", "help-01", "help-05"]),
    new("change size", "help-08",
        ["help-08", "help-06", "help-03"]),
    new("cancel order", "help-06",
        ["help-06", "help-08", "help-05"]),
    new("error E-1042 on boleto", "help-09",
        ["help-02", "help-01", "help-05"]),
];

Measure(1);
Measure(3);

void Measure(int k)
{
    var misses = cases
        .Where(c => !c.Ranking.Take(k).Contains(c.Right))
        .ToList();
    if (k == 3)
        foreach (var item in misses)
            Console.WriteLine($"failed: {item.Question}");
    var recall = 1 - (double)misses.Count / cases.Length;
    Console.WriteLine(string.Create(culture,
        $"recall@{k} = {recall:F2}"));
}

record Case(string Question, string Right, string[] Ranking);
```

```output
recall@1 = 0.60
failed: error E-1042 on boleto
recall@3 = 0.80
```

```notes
15 = "The embedding catches meaning, not the sequence E-1042: that is the case for hybrid search."
30 = "recall@k is the share of questions where the right chunk shows up in the top-k."
```

## incidente-embedding.log

{{quiz:c3-incident-1}}

# The model asks, your code runs it

- In tool calling I send a name, a description and a JSON Schema. The model returns a request, my code runs it and I call again: that loop is the agent.
- A tool argument is untrusted input, like a request from the internet. The identity comes from the session.
- Prompt injection isn't solved with a prompt. The loop has a cap on turns, time and cost, and an irreversible action asks for confirmation.
- Structured output: the schema in the prompt or enforced by the provider. I validate the values before storing them.

## ideia.md

```md
# The consultant asks, the clerk decides
The consultant on the phone only **asks**: "the status of order 4512".
The one who has the login, decides and reads the screen is the clerk: **your code**.
You send a name, a description and a JSON Schema. The model asks, you run it and call again.
```

```notes
2 = "The provider's own tools, like web search, run on its side. Yours run in your code."
```

```panel
kind = "table"
title = "Who does what"
header = ["Piece", "Who decides", "Who runs it", "What you validate"]
rows = [
  ["Text response", "model", "nobody", "whether it used the context and cited the source"],
  ["Structured output", "model, held to the schema only if the provider enforces it", "your code converts", "values within the rules"],
  ["Tool call", "model picks the tool and the arguments", "your code", "arguments and the user's permission"],
  ["Agent", "model, on each turn", "your code, in a loop", "cap on turns, time and cost; human confirmation for the irreversible"],
]
```

## ToolLoop.java

```java
import java.util.*;

public class ToolLoop {
    sealed interface Msg permits Ask, Reply, Say {}
    record Ask(String id) implements Msg {}
    record Reply(String json) implements Msg {}
    record Say(String text) implements Msg {}

    record Order(long customer, String status) {}
    static final Map<String, Order> ORDERS = Map.of(
        "4512", new Order(77, "in transit"),
        "9001", new Order(12, "delivered"));

    // fake model: asks for the tool, then speaks
    static Msg model(List<Msg> chat, String id) {
        if (chat.isEmpty()) return new Ask(id);
        var r = (Reply) chat.getLast();
        if (r.json().startsWith("error"))
            return new Say("I couldn't find that order.");
        return new Say("Your order: " + r.json());
    }

    static String lookup(String id, long loggedIn) {
        var o = ORDERS.get(id);
        if (o == null || o.customer() != loggedIn)
            return "error: not found";
        return o.status();
    }

    static void serve(String id, long loggedIn) {
        var chat = new ArrayList<Msg>();
        for (int turn = 1; turn <= 5; turn++) {
            Msg out = model(chat, id);
            chat.add(out);
            switch (out) {
                case Say s -> {
                    System.out.println(s.text());
                    return;
                }
                case Ask a -> chat.add(new Reply(
                    lookup(a.id(), loggedIn)));
                case Reply r -> throw new Error();
            }
        }
    }

    public static void main(String[] args) {
        serve("4512", 77);
        serve("9001", 77);
    }
}
```

```output
Your order: in transit
I couldn't find that order.
```

```notes
25 = "It answers \"not found\", not \"forbidden\": it doesn't leak that the order exists."
30 = "`loggedIn` comes from the authenticated session. Only the id comes from the model, and it is untrusted input."
32 = "With no cap, a model that keeps asking for a tool becomes an expensive loop."
```

```rust name=tool_loop.rs
enum Msg {
    Ask(String),   // the model asks for the tool
    Reply(String), // what the tool returned
    Say(String),   // the final text
}

struct Order {
    customer: u64,
    status: &'static str,
}

fn find_order(id: &str) -> Option<Order> {
    match id {
        "4512" => Some(Order { customer: 77, status: "in transit" }),
        "9001" => Some(Order { customer: 12, status: "delivered" }),
        _ => None,
    }
}

// fake model: asks for the tool, then speaks
fn model(chat: &[Msg], id: &str) -> Msg {
    match chat.last() {
        None => Msg::Ask(id.to_string()),
        Some(Msg::Reply(r)) if r.starts_with("error") => {
            Msg::Say("I couldn't find that order.".into())
        }
        Some(Msg::Reply(r)) => Msg::Say(format!("Your order: {r}")),
        Some(_) => unreachable!(),
    }
}

fn lookup(id: &str, logged_in: u64) -> String {
    match find_order(id) {
        Some(o) if o.customer == logged_in => o.status.to_string(),
        _ => "error: not found".to_string(),
    }
}

fn serve(id: &str, logged_in: u64) {
    let mut chat: Vec<Msg> = Vec::new();
    for _turn in 1..=5 {
        let out = model(&chat, id);
        match out {
            Msg::Say(text) => {
                println!("{text}");
                return;
            }
            Msg::Ask(a) => {
                chat.push(Msg::Ask(a.clone()));
                chat.push(Msg::Reply(lookup(&a, logged_in)));
            }
            Msg::Reply(_) => unreachable!(),
        }
    }
}

fn main() {
    serve("4512", 77);
    serve("9001", 77);
}
```

```output
Your order: in transit
I couldn't find that order.
```

```notes
35 = "It answers \"not found\", not \"forbidden\": it doesn't leak that the order exists."
39 = "`logged_in` comes from the authenticated session. Only the id comes from the model, and it is untrusted input."
41 = "With no cap, a model that keeps asking for a tool becomes an expensive loop."
```

```python name=tool_loop.py
from dataclasses import dataclass


@dataclass
class Ask:
    order_id: str


@dataclass
class Reply:
    text: str


@dataclass
class Say:
    text: str


# order id -> (customer, status)
ORDERS = {"4512": (77, "in transit"), "9001": (12, "delivered")}


# fake model: asks for the tool, then speaks
def model(chat: list, order_id: str) -> Ask | Say:
    if not chat:
        return Ask(order_id)
    reply = chat[-1]
    if reply.text.startswith("error"):
        return Say("I couldn't find that order.")
    return Say(f"Your order: {reply.text}")


def lookup(order_id: str, logged_in: int) -> str:
    order = ORDERS.get(order_id)
    if order is None or order[0] != logged_in:
        return "error: not found"
    return order[1]


def serve(order_id: str, logged_in: int) -> None:
    chat = []
    for _ in range(5):
        match model(chat, order_id):
            case Say(text):
                print(text)
                return
            case Ask(asked) as ask:
                chat += [ask, Reply(lookup(asked, logged_in))]


serve("4512", 77)
serve("9001", 77)
```

```output
Your order: in transit
I couldn't find that order.
```

```notes
33 = "`logged_in` comes from the authenticated session. Only the id comes from the model, and it is untrusted input."
36 = "It answers \"not found\", not \"forbidden\": it doesn't leak that the order exists."
42 = "With no cap, a model that keeps asking for a tool becomes an expensive loop."
```

```go name=tool_loop.go
package main

import (
	"fmt"
	"strings"
)

type message interface{ isMessage() }
type ask struct{ id string }
type reply struct{ json string }
type say struct{ text string }

func (ask) isMessage()   {}
func (reply) isMessage() {}
func (say) isMessage()   {}

type order struct {
	customer int
	status   string
}

var orders = map[string]order{
	"4512": {77, "in transit"},
	"9001": {12, "delivered"},
}

// fake model: asks for the tool, then speaks
func model(chat []message, id string) message {
	if len(chat) == 0 {
		return ask{id}
	}
	r := chat[len(chat)-1].(reply)
	if strings.HasPrefix(r.json, "error") {
		return say{"I couldn't find that order."}
	}
	return say{"Your order: " + r.json}
}

func lookup(id string, loggedIn int) string {
	o, ok := orders[id]
	if !ok || o.customer != loggedIn {
		return "error: not found"
	}
	return o.status
}

func serve(id string, loggedIn int) {
	var chat []message
	for range 5 {
		out := model(chat, id)
		chat = append(chat, out)
		switch m := out.(type) {
		case say:
			fmt.Println(m.text)
			return
		case ask:
			chat = append(chat, reply{lookup(m.id, loggedIn)})
		}
	}
}

func main() {
	serve("4512", 77)
	serve("9001", 77)
}
```

```output
Your order: in transit
I couldn't find that order.
```

```notes
42 = "Not found, not forbidden: the order's existence stays hidden."
47 = "`loggedIn` comes from the session. The model's id is untrusted."
49 = "No cap, and a looping model gets expensive."
```

```typescript name=tool_loop.ts
type Message =
  | { kind: "ask"; id: string }
  | { kind: "result"; text: string }
  | { kind: "say"; text: string };

const orders = new Map([
  ["4512", { customer: 77, status: "in transit" }],
  ["9001", { customer: 12, status: "delivered" }],
]);

// fake model: asks for the tool, then speaks
function model(chat: Message[], id: string): Message {
  const last = chat.at(-1);
  if (last?.kind !== "result") return { kind: "ask", id };
  const text = last.text.startsWith("error")
    ? "I couldn't find that order."
    : `Your order: ${last.text}`;
  return { kind: "say", text };
}

function lookup(id: string, loggedIn: number): string {
  const order = orders.get(id);
  // loggedIn is from the session; id is the model's
  if (order?.customer !== loggedIn) {
    return "error: not found";
  }
  return order.status;
}

function serve(id: string, loggedIn: number): void {
  const chat: Message[] = [];
  // capped: a looping model gets expensive
  for (let turn = 0; turn < 5; turn++) {
    const out = model(chat, id);
    chat.push(out);
    if (out.kind === "say") {
      console.log(out.text);
      return;
    }
    if (out.kind === "ask") {
      const text = lookup(out.id, loggedIn);
      chat.push({ kind: "result", text });
    }
  }
}

serve("4512", 77);
serve("9001", 77);
```

```output
Your order: in transit
I couldn't find that order.
```

```kotlin name=tool_loop.kt
sealed interface Msg
data class Ask(val id: String) : Msg
data class Reply(val json: String) : Msg
data class Say(val text: String) : Msg

data class Order(val customer: Long, val status: String)
val orders = mapOf(
    "4512" to Order(77, "in transit"),
    "9001" to Order(12, "delivered"),
)

// fake model: asks for the tool, then speaks
fun model(chat: List<Msg>, id: String): Msg {
    val reply = chat.lastOrNull() as Reply? ?: return Ask(id)
    return if (reply.json.startsWith("error"))
        Say("I couldn't find that order.")
    else Say("Your order: ${reply.json}")
}

// not found, never "forbidden": no leak
fun lookup(id: String, loggedIn: Long): String =
    orders[id]?.takeIf { it.customer == loggedIn }?.status
        ?: "error: not found"

// loggedIn: from the session, not the model
fun serve(id: String, loggedIn: Long) {
    val chat = mutableListOf<Msg>()
    repeat(5) { // cap, or a loop gets costly
        val out = model(chat, id)
        chat += out
        when (out) {
            is Say -> return println(out.text)
            is Ask -> chat += Reply(lookup(out.id, loggedIn))
            is Reply -> error("the model never replies itself")
        }
    }
}

fun main() {
    serve("4512", loggedIn = 77)
    serve("9001", loggedIn = 77)
}
```

```output
Your order: in transit
I couldn't find that order.
```

```csharp name=ToolLoop.cs
var orders = new Dictionary<string, Order>
{
    ["4512"] = new(77, "in transit"),
    ["9001"] = new(12, "delivered"),
};

Serve("4512", loggedIn: 77);
Serve("9001", loggedIn: 77);

// fake model: asks for the tool, then talks
static Msg Model(List<Msg> chat, string id) => chat switch
{
    [] => new Ask(id),
    [.., Reply("error: not found")] =>
        new Say("I couldn't find that order."),
    [.., Reply(var status)] => new Say($"Your order: {status}"),
    _ => throw new InvalidOperationException(),
};

string Lookup(string id, long loggedIn) =>
    orders.TryGetValue(id, out var o) && o.Customer == loggedIn
        ? o.Status
        : "error: not found";

void Serve(string id, long loggedIn)
{
    List<Msg> chat = [];
    for (var turn = 1; turn <= 5; turn++)
    {
        var output = Model(chat, id);
        chat.Add(output);
        switch (output)
        {
            case Say(var text):
                Console.WriteLine(text);
                return;
            case Ask(var order):
                chat.Add(new Reply(Lookup(order, loggedIn)));
                break;
        }
    }
}

record Order(long Customer, string Status);
record Ask(string Id);
record Reply(string Json);
record Say(string Text);
union Msg(Ask, Reply, Say);
```

```output
Your order: in transit
I couldn't find that order.
```

```notes
14 = "It answers \"not found\", not \"forbidden\": it doesn't leak that the order exists."
21 = "`loggedIn` comes from the authenticated session. Only the id comes from the model, and it is untrusted input."
28 = "With no cap, a model that keeps asking for a tool becomes an expensive loop."
```

## armadilha.java

{{quiz:c4-trap-1}}

## Triage.java

```java
import org.springframework.ai.converter.*;

public class Triage {
    record Ticket(String category, int urgency,
                  String summary) {}

    public static void main(String[] args) {
        var conv =
            new BeanOutputConverter<>(Ticket.class);
        // what .entity() appends to the prompt
        for (var l : conv.getFormat().split("\n"))
            if (l.contains("JSON format")
                || l.contains("\"required\""))
                System.out.println(l.strip());

        var t = conv.convert("""
            {"category": "PAYMENT", "urgency": 9,
             "summary": "boleto paid and not cleared"}""");
        System.out.println("converted: " + t);
        if (t.urgency() < 1 || t.urgency() > 5)
            System.out.println("rejected: outside 1..5");
    }
}
```

```output
Your response should be in JSON format.
"required" : [ "category", "summary", "urgency" ],
converted: Ticket[category=PAYMENT, urgency=9, summary=boleto paid and not cleared]
rejected: outside 1..5
```

```notes
9 = "To have the provider enforce the schema: .advisors(AdvisorParams.ENABLE_NATIVE_STRUCTURED_OUTPUT). Without support, Spring AI falls back to the schema in the prompt."
21 = "Valid JSON can still be wrong: urgency 9 converted without an error. What stops it is your validation."
```

```rust name=triage.rs
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Ticket {
    category: String,
    urgency: u8,
    summary: String,
}

fn main() {
    // what the model returned: the shape is checked by serde
    let text = r#"{"category": "PAYMENT", "urgency": 9,
        "summary": "boleto paid and not cleared"}"#;
    let ticket: Ticket = serde_json::from_str(text).unwrap();
    println!("converted: {ticket:?}");
    if !(1..=5).contains(&ticket.urgency) {
        println!("rejected: outside 1..5");
    }

    // a response with a field missing never becomes a Ticket
    let broken = r#"{"category": "PAYMENT", "urgency": 3}"#;
    if let Err(e) = serde_json::from_str::<Ticket>(broken) {
        println!("not converted: {e}");
    }
}
```

```output
converted: Ticket { category: "PAYMENT", urgency: 9, summary: "boleto paid and not cleared" }
rejected: outside 1..5
not converted: missing field `summary` at line 1 column 37
```

```notes
14 = "To have the provider enforce the schema, send the JSON Schema in the call. Without support, the schema goes in the prompt, and serde still checks the shape."
16 = "Valid JSON can still be wrong: urgency 9 converted without an error. What stops it is your validation."
```

```python name=triage.py
from pydantic import BaseModel, ValidationError


class Ticket(BaseModel):
    category: str
    urgency: int  # 1..5, checked by hand
    summary: str


print(Ticket.model_json_schema()["required"])
reply = """{"category": "PAYMENT", "urgency": 9,
            "summary": "boleto paid and not cleared"}"""
ticket = Ticket.model_validate_json(reply)
print(f"converted: {ticket!r}")
if not 1 <= ticket.urgency <= 5:
    print("rejected: outside 1..5")
try:
    Ticket.model_validate_json('{"category": "PAYMENT", "urgency": 2}')
except ValidationError as e:
    error = e.errors()[0]
    print(f"not converted: {error['msg']} {error['loc']}")
```

```output
['category', 'urgency', 'summary']
converted: Ticket(category='PAYMENT', urgency=9, summary='boleto paid and not cleared')
rejected: outside 1..5
not converted: Field required ('summary',)
```

```notes
10 = "To have the provider enforce the schema, send `model_json_schema()` in the call. Without support, it goes in the prompt, and pydantic still checks the shape."
15 = "Valid JSON can still be wrong: urgency 9 converted without an error. What stops it is your validation."
```

```go name=triage.go
package main

import (
	"encoding/json"
	"fmt"
	"strings"
)

type ticket struct {
	Category string `json:"category"`
	Urgency  int    `json:"urgency"` // 1..5, checked by hand
	Summary  string `json:"summary"`
}

func convert(reply string) (t ticket, err error) {
	d := json.NewDecoder(strings.NewReader(reply))
	d.DisallowUnknownFields()
	err = d.Decode(&t)
	return t, err
}

func main() {
	t, err := convert(`{"category": "PAYMENT", "urgency": 9,
		"summary": "boleto paid and not cleared"}`)
	fmt.Printf("converted: %+v %v\n", t, err)
	if t.Urgency < 1 || t.Urgency > 5 {
		fmt.Println("rejected: outside 1..5")
	}

	t, err = convert(`{"category": "PAYMENT", "urgency": 2}`)
	fmt.Printf("missing field: summary=%q %v\n", t.Summary, err)

	_, err = convert(`{"priority": "high"}`)
	fmt.Println("unknown field:", err)
}
```

```output
converted: {Category:PAYMENT Urgency:9 Summary:boleto paid and not cleared} <nil>
rejected: outside 1..5
missing field: summary="" <nil>
unknown field: json: unknown field "priority"
```

```notes
26 = "Urgency 9 converts fine: validate it yourself."
30 = "A missing field stays zero, no error: check it."
```

```typescript name=triage.ts
import { z } from "zod";

const Ticket = z.strictObject({
  category: z.string(),
  urgency: z.int(), // 1..5, checked by hand
  summary: z.string(),
});

// the model gets the schema, zod checks the answer
console.log(z.toJSONSchema(Ticket).required);

function convert(answer: string): void {
  const read = Ticket.safeParse(JSON.parse(answer));
  if (!read.success) {
    for (const { path, code } of read.error.issues) {
      console.log("not converted:", code, path);
    }
    return;
  }
  console.log("converted:", JSON.stringify(read.data));
  // valid JSON can be wrong: validate it yourself
  if (read.data.urgency < 1 || read.data.urgency > 5) {
    console.log("rejected: outside 1..5");
  }
}

convert(`{"category": "PAYMENT", "urgency": 9,
  "summary": "boleto paid and not cleared"}`);
convert(`{"category": "PAYMENT", "urgency": 2}`);
```

```output
[ 'category', 'urgency', 'summary' ]
converted: {"category":"PAYMENT","urgency":9,"summary":"boleto paid and not cleared"}
rejected: outside 1..5
not converted: invalid_type [ 'summary' ]
```

```kotlin name=triage.kt
import kotlinx.serialization.Serializable
import kotlinx.serialization.SerializationException
import kotlinx.serialization.json.Json

@Serializable
data class Ticket(
    val category: String,
    val urgency: Int, // 1..5, checked by hand
    val summary: String,
)

// to enforce the schema, send it in the call
fun convert(reply: String): Ticket =
    Json.decodeFromString<Ticket>(reply)

fun main() {
    // what the model returned: the shape is checked here
    val ticket = convert(
        """{"category": "PAYMENT", "urgency": 9,
            "summary": "boleto paid and not cleared"}""",
    )
    println("converted: $ticket")
    // valid JSON can still be wrong: validate it
    if (ticket.urgency !in 1..5)
        println("rejected: outside 1..5")

    // a reply with a field missing never becomes a Ticket
    try {
        convert("""{"category": "PAYMENT", "urgency": 3}""")
    } catch (e: SerializationException) {
        println("not converted: ${e.javaClass.simpleName}")
    }
}
```

```output
converted: Ticket(category=PAYMENT, urgency=9, summary=boleto paid and not cleared)
rejected: outside 1..5
not converted: MissingFieldException
```

```csharp name=Triage.cs
using System.Text.Json;
using System.Text.Json.Schema;

var options = new JsonSerializerOptions(JsonSerializerOptions.Web)
{
    RespectRequiredConstructorParameters = true,
    RespectNullableAnnotations = true,
};
// to have the provider enforce the schema, send it in the call
var schema = options.GetJsonSchemaAsNode(typeof(Ticket));
Console.WriteLine($"required: {schema["required"]?.ToJsonString()}");

// what the model returned: the shape is checked here
var ticket = Convert("""
    {"category": "PAYMENT", "urgency": 9,
     "summary": "boleto paid and not cleared"}
    """);
Console.WriteLine($"converted: {ticket}");
// valid JSON can still be wrong: validate it
if (ticket.Urgency is < 1 or > 5)
    Console.WriteLine("rejected: outside 1..5");

// a response with a field missing never becomes a Ticket
try
{
    Convert("""{"category": "PAYMENT", "urgency": 3}""");
}
catch (JsonException)
{
    Console.WriteLine("not converted: a field is missing");
}

Ticket Convert(string reply) =>
    JsonSerializer.Deserialize<Ticket>(reply, options)
    ?? throw new JsonException("null reply");

// urgency goes from 1 to 5, checked by hand
record Ticket(string Category, int Urgency, string Summary);
```

```output
required: ["category","urgency","summary"]
converted: Ticket { Category = PAYMENT, Urgency = 9, Summary = boleto paid and not cleared }
rejected: outside 1..5
not converted: a field is missing
```

```notes
10 = "On your machine, add `#:property PublishAot=false`: a single-file app assumes AOT, and this JSON fails. The game already adds it."
20 = "Valid JSON can still be wrong: urgency 9 converted without an error. What stops it is your validation."
```

# Going deeper: what the interviewer digs into

- With HNSW, the WHERE filters after the index: of the ~40 candidates, few are left. iterative_scan (pgvector 0.8+) fixes it.
- The tool may run outside the request thread, where the SecurityContext is empty. The identity goes through toolContext, which never reaches the model.
- MCP: the tool description is prompt (tool poisoning), and my server never forwards the user's token to the downstream API.
- RAG for facts that change or are private; fine-tuning for behavior and format.

## incidente-filtro.log

{{quiz:c5-incident-1}}

## incidente-threadlocal.log

{{quiz:c5-incident-2}}

## mcp.md

```md
# MCP: once, for any client
**MCP** (Model Context Protocol) exposes tools, resources and prompts once to any compatible client.
The tool description goes into the prompt: a third-party server can tell the model to read the config. That's **tool poisoning**.
Defense: a reviewed server, a pinned version, an allowlist, no secrets in the environment, confirmation to read a file or send data.
On YOUR server: only accept a token whose audience is the server itself, and call the downstream API with its own credential.
```

```notes
5 = "Forwarding the user's token (token passthrough) is forbidden by the spec: the downstream API doesn't know who validated what. It's the confused deputy."
```

```panel
kind = "table"
title = "RAG or fine-tuning"
caption = "The model doesn't keep the document: training only adjusts probabilities."
header = ["", "Fine-tuning", "RAG"]
rows = [
  ["What it is", "continue training with your own examples", "fetch chunks and put them in the prompt"],
  ["Changes", "how it answers: tone, format, a narrow task", "what it sees: private or changing facts"],
  ["Updating", "new training", "update the index"],
]
```

```panel
kind = "text"
title = "What it costs"
lines = [
  "The provider bills per token, with separate prices for input and output. Output usually costs several times more.",
  "In a RAG, nearly all the input is the retrieved chunks, not the question.",
]
```
