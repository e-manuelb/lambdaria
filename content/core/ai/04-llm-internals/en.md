+++
title = "How an LLM works, for the backend developer"
npc = "Calibrator Augusto Lote"
hello = [
  "I tune the machine that turns text into numbers and numbers back into text.",
  "It bills by the piece and waits one piece at a time. Learn the pieces and the bill makes sense.",
]
after = "Now you count in tokens, cap the reply and keep the start of the prompt still."

[techniques.count-in-tokens]
name = "Count in tokens"
desc = "Size prompts, replies and budgets with the model's own tokenizer, since limits and prices count tokens, not words."

[techniques.cap-the-reply]
name = "Cap the reply"
desc = "Set a maximum reply length and stream it: every reply token is one more sequential step of waiting and one more charge."

[techniques.stable-prefix-first]
name = "Stable prefix first"
desc = "Instructions and examples go at the start of the prompt and anything that changes goes last, so prefix caching can match."
+++

# Text becomes tokens

- The model reads token ids, not words. Rare text splits into many small pieces.
- Each id picks an embedding row, and every model has its own list. Limits and prices count tokens.

## idea.md

```md
# Text becomes tokens
- A **tokenizer** cuts text into **tokens**, pieces of a fixed list. Each has an integer id.
- Common words are one token. Rare words, names and codes split into smaller pieces.
- **BPE** (byte-pair encoding) builds the list: start from characters and glue the most frequent adjacent pair, again and again.
- Inside the model, an id picks a row of a table, its **embedding**.
- Another model has another list, so ids do not travel between models.
- Window, price and latency are in tokens. A rule of thumb estimates; the tokenizer counts.
```

```notes
3 = "Other languages, code and stack traces often need more tokens per word than English prose. Measure your own data."
```

## Tokens.java

```java
import java.util.*;

public class Tokens {
    static List<String> chars(String word) {
        var out = new ArrayList<String>();
        for (char c : word.toCharArray()) out.add("" + c);
        return out;
    }

    // glue every adjacent pair (a, b) into one piece
    static void merge(List<String> w, String a, String b) {
        for (int i = 0; i + 1 < w.size(); i++) {
            if (w.get(i).equals(a) && w.get(i + 1).equals(b)) {
                w.set(i, a + b);
                w.remove(i + 1);
            }
        }
    }

    public static void main(String[] args) {
        // training text: word -> how often it appears
        var corpus = new LinkedHashMap<String, Integer>();
        corpus.put("order", 5);
        corpus.put("orders", 4);
        corpus.put("ordered", 3);
        corpus.put("reorder", 2);
        corpus.put("border", 1);

        var words = new LinkedHashMap<String, List<String>>();
        for (var w : corpus.keySet()) words.put(w, chars(w));

        var rules = new ArrayList<String[]>();
        for (int round = 1; round <= 6; round++) {
            // count each adjacent pair, weighted by word frequency
            var pairs = new TreeMap<String, Integer>();
            for (var e : words.entrySet()) {
                var p = e.getValue();
                for (int i = 0; i + 1 < p.size(); i++)
                    pairs.merge(p.get(i) + " " + p.get(i + 1),
                        corpus.get(e.getKey()), Integer::sum);
            }
            String best = null;
            for (var e : pairs.entrySet())
                if (best == null || e.getValue() > pairs.get(best))
                    best = e.getKey();
            var ab = best.split(" ");
            rules.add(ab);
            for (var p : words.values()) merge(p, ab[0], ab[1]);
            System.out.println("rule " + round + ": "
                + ab[0] + " + " + ab[1] + " -> " + ab[0] + ab[1]
                + " (" + pairs.get(best) + "x)");
        }

        // the same rules, in the same order, on new words
        for (var w : new String[]{"ordering", "reordered", "xqzv"}) {
            var p = chars(w);
            for (var r : rules) merge(p, r[0], r[1]);
            System.out.println(w + ": " + p.size()
                + " tokens " + p);
        }
    }
}
```

```output
rule 1: d + e -> de (15x)
rule 2: de + r -> der (15x)
rule 3: o + r -> or (15x)
rule 4: or + der -> order (15x)
rule 5: order + s -> orders (4x)
rule 6: e + d -> ed (3x)
ordering: 4 tokens [order, i, n, g]
reordered: 4 tokens [r, e, order, ed]
xqzv: 4 tokens [x, q, z, v]
```

```notes
55 = "An unseen word falls back to known pieces, and a random string to single characters."
```

```python name=tokens.py
# glue every adjacent pair (a, b) into one piece
def merge(word: list[str], a: str, b: str) -> None:
    i = 0
    while i + 1 < len(word):
        if (word[i], word[i + 1]) == (a, b):
            word[i:i + 2] = [a + b]
        i += 1


# training text: word -> how often it appears
corpus = {"order": 5, "orders": 4, "ordered": 3, "reorder": 2, "border": 1}
words = {w: list(w) for w in corpus}

rules = []
for number in range(1, 7):
    # count each adjacent pair, weighted by word frequency
    pairs: dict[tuple[str, str], int] = {}
    for word, pieces in words.items():
        for pair in zip(pieces, pieces[1:]):
            pairs[pair] = pairs.get(pair, 0) + corpus[word]
    # sorted first: max keeps the first of a tie
    a, b = best = max(sorted(pairs), key=pairs.get)
    rules.append(best)
    for pieces in words.values():
        merge(pieces, a, b)
    print(f"rule {number}: {a} + {b} -> {a + b} ({pairs[best]}x)")

# the same rules, in the same order, on new words
for word in ("ordering", "reordered", "xqzv"):
    pieces = list(word)
    for a, b in rules:
        merge(pieces, a, b)
    print(f"{word}: {len(pieces)} tokens {pieces}")
```

```output
rule 1: d + e -> de (15x)
rule 2: de + r -> der (15x)
rule 3: o + r -> or (15x)
rule 4: or + der -> order (15x)
rule 5: order + s -> orders (4x)
rule 6: e + d -> ed (3x)
ordering: 4 tokens ['order', 'i', 'n', 'g']
reordered: 4 tokens ['r', 'e', 'order', 'ed']
xqzv: 4 tokens ['x', 'q', 'z', 'v']
```

```notes
29 = "An unseen word falls back to known pieces, and a random string to single characters."
```

```go name=tokens.go
package main

import (
	"fmt"
	"maps"
	"slices"
	"strings"
)

// glue every adjacent pair (a, b) into one piece
func merge(pieces []string, a, b string) []string {
	for i := 0; i+1 < len(pieces); i++ {
		if pieces[i] == a && pieces[i+1] == b {
			pieces = slices.Replace(pieces, i, i+2, a+b)
		}
	}
	return pieces
}

type word struct {
	count  int
	pieces []string
}

func main() {
	// training text: each word and how often it appears
	corpus := map[string]int{
		"order": 5, "orders": 4, "ordered": 3, "reorder": 2, "border": 1,
	}
	var words []word
	for _, text := range slices.Sorted(maps.Keys(corpus)) {
		words = append(words,
			word{corpus[text], strings.Split(text, "")})
	}

	var rules [][2]string
	for round := range 6 {
		// count each adjacent pair, weighted by word frequency
		pairs := map[[2]string]int{}
		for _, w := range words {
			for i := range len(w.pieces) - 1 {
				pairs[[2]string{w.pieces[i], w.pieces[i+1]}] += w.count
			}
		}
		// sorted first: map order is random, and a tie needs one winner
		byText := func(x, y [2]string) int {
			return slices.Compare(x[:], y[:])
		}
		keys := slices.SortedFunc(maps.Keys(pairs), byText)
		best := keys[0]
		for _, k := range keys {
			if pairs[k] > pairs[best] {
				best = k
			}
		}
		rules = append(rules, best)
		a, b := best[0], best[1]
		for i := range words {
			words[i].pieces = merge(words[i].pieces, a, b)
		}
		fmt.Printf("rule %d: %s + %s -> %s (%dx)\n",
			round+1, a, b, a+b, pairs[best])
	}

	// the same rules, in the same order, on new words
	for _, text := range []string{"ordering", "reordered", "xqzv"} {
		pieces := strings.Split(text, "")
		for _, r := range rules {
			pieces = merge(pieces, r[0], r[1])
		}
		fmt.Printf("%s: %d tokens %v\n", text, len(pieces), pieces)
	}
}
```

```output
rule 1: d + e -> de (15x)
rule 2: de + r -> der (15x)
rule 3: o + r -> or (15x)
rule 4: or + der -> order (15x)
rule 5: order + s -> orders (4x)
rule 6: e + d -> ed (3x)
ordering: 4 tokens [order i n g]
reordered: 4 tokens [r e order ed]
xqzv: 4 tokens [x q z v]
```

```notes
65 = "An unseen word falls back to known pieces, and a random string to single characters."
```

```typescript name=tokens.ts
// glue every neighbouring pair (a, b) into one piece
function merge(pieces: string[], a: string, b: string): void {
  for (let i = 0; i + 1 < pieces.length; i++) {
    if (pieces[i] === a && pieces[i + 1] === b) {
      pieces.splice(i, 2, a + b);
    }
  }
}

// training text: each word and how often it appears
const corpus = new Map([
  ["order", 5], ["orders", 4], ["ordered", 3],
  ["reorder", 2], ["border", 1],
]);
const words = [...corpus].map(([text, count]) => ({
  count,
  pieces: [...text],
}));

const rules: [string, string][] = [];
for (let round = 1; round <= 6; round++) {
  // count each neighbouring pair, weighted by the word's frequency
  const pairs = new Map<string, number>();
  for (const { count, pieces } of words) {
    pieces.slice(1).forEach((right, i) => {
      const pair = `${pieces[i]} ${right}`;
      pairs.set(pair, (pairs.get(pair) ?? 0) + count);
    });
  }
  // a Map keeps insertion order: break ties by the pair itself
  const [[best, times]] = [...pairs].toSorted(
    ([p, m], [q, n]) => n - m || (p < q ? -1 : 1),
  ) as [[string, number]];
  const [a, b] = best.split(" ") as [string, string];
  rules.push([a, b]);
  for (const { pieces } of words) merge(pieces, a, b);
  console.log(`rule ${round}: ${a} + ${b} -> ${a + b} (${times}x)`);
}

// the same rules, in the same order, on new words
for (const text of ["ordering", "reordered", "xqzv"]) {
  const pieces = [...text];
  for (const [a, b] of rules) merge(pieces, a, b);
  console.log(`${text}: ${pieces.length} tokens`, pieces);
}
```

```output
rule 1: d + e -> de (15x)
rule 2: de + r -> der (15x)
rule 3: o + r -> or (15x)
rule 4: or + der -> order (15x)
rule 5: order + s -> orders (4x)
rule 6: e + d -> ed (3x)
ordering: 4 tokens [ 'order', 'i', 'n', 'g' ]
reordered: 4 tokens [ 'r', 'e', 'order', 'ed' ]
xqzv: 4 tokens [ 'x', 'q', 'z', 'v' ]
```

```notes
40 = "An unseen word falls back to known pieces, and a random string to single characters."
```

```kotlin name=tokens.kt
// glue every adjacent pair (a, b) into one piece
fun merge(pieces: MutableList<String>, a: String, b: String) {
    var i = 0
    while (i + 1 < pieces.size) {
        if (pieces[i] == a && pieces[i + 1] == b) {
            pieces[i] = a + b
            pieces.removeAt(i + 1)
        }
        i++
    }
}

fun main() {
    // training text: word -> how often it appears
    val corpus = mapOf(
        "order" to 5, "orders" to 4, "ordered" to 3,
        "reorder" to 2, "border" to 1,
    )
    val words = corpus.keys.associateWith { word ->
        word.map { it.toString() }.toMutableList()
    }

    val rules = mutableListOf<Pair<String, String>>()
    for (round in 1..6) {
        // count each adjacent pair, weighted by word frequency
        val pairs = mutableMapOf<Pair<String, String>, Int>()
        for ((word, pieces) in words) {
            for (pair in pieces.zipWithNext()) {
                pairs[pair] = (pairs[pair] ?: 0) + corpus.getValue(word)
            }
        }
        // sorted first: maxBy keeps the first of a tie
        val (best, times) = pairs.entries
            .sortedBy { "${it.key.first} ${it.key.second}" }
            .maxBy { it.value }
        rules += best
        val (a, b) = best
        words.values.forEach { merge(it, a, b) }
        println("rule $round: $a + $b -> $a$b (${times}x)")
    }

    // the same rules, in the same order, on new words
    for (word in listOf("ordering", "reordered", "xqzv")) {
        val pieces = word.map { it.toString() }.toMutableList()
        for ((a, b) in rules) merge(pieces, a, b)
        println("$word: ${pieces.size} tokens $pieces")
    }
}
```

```output
rule 1: d + e -> de (15x)
rule 2: de + r -> der (15x)
rule 3: o + r -> or (15x)
rule 4: or + der -> order (15x)
rule 5: order + s -> orders (4x)
rule 6: e + d -> ed (3x)
ordering: 4 tokens [order, i, n, g]
reordered: 4 tokens [r, e, order, ed]
xqzv: 4 tokens [x, q, z, v]
```

```notes
42 = "An unseen word falls back to known pieces, and a random string to single characters."
```

```csharp name=Tokens.cs
// training text: word -> how often it appears
(string Word, int Count)[] corpus =
[
    ("order", 5), ("orders", 4), ("ordered", 3),
    ("reorder", 2), ("border", 1),
];
var words = corpus
    .Select(entry => (Pieces: Chars(entry.Word), entry.Count))
    .ToList();
List<(string A, string B)> rules = [];

for (var round = 1; round <= 6; round++)
{
    // count each adjacent pair, weighted by word frequency
    var pairs = new SortedDictionary<string, int>(
        StringComparer.Ordinal);
    foreach (var (pieces, count) in words)
        for (var i = 0; i + 1 < pieces.Count; i++)
        {
            var key = $"{pieces[i]} {pieces[i + 1]}";
            pairs[key] = pairs.GetValueOrDefault(key) + count;
        }
    var best = pairs.MaxBy(pair => pair.Value);
    var (a, b) = (best.Key.Split(' ')[0], best.Key.Split(' ')[1]);
    rules.Add((a, b));
    foreach (var word in words) Merge(word.Pieces, a, b);
    Console.WriteLine(
        $"rule {round}: {a} + {b} -> {a}{b} ({best.Value}x)");
}

// the same rules, in the same order, on new words
foreach (var word in (string[])["ordering", "reordered", "xqzv"])
{
    var pieces = Chars(word);
    foreach (var (a, b) in rules) Merge(pieces, a, b);
    Console.WriteLine($"{word}: {pieces.Count} tokens "
        + $"[{string.Join(", ", pieces)}]");
}

static List<string> Chars(string word) =>
    [.. word.Select(c => c.ToString())];

// glue every adjacent pair (a, b) into one piece
static void Merge(List<string> pieces, string a, string b)
{
    for (var i = 0; i + 1 < pieces.Count; i++)
        if (pieces[i] == a && pieces[i + 1] == b)
        {
            pieces[i] = a + b;
            pieces.RemoveAt(i + 1);
        }
}
```

```output
rule 1: d + e -> de (15x)
rule 2: de + r -> der (15x)
rule 3: o + r -> or (15x)
rule 4: or + der -> order (15x)
rule 5: order + s -> orders (4x)
rule 6: e + d -> ed (3x)
ordering: 4 tokens [order, i, n, g]
reordered: 4 tokens [r, e, order, ed]
xqzv: 4 tokens [x, q, z, v]
```

```notes
35 = "An unseen word falls back to known pieces, and a random string to single characters."
```

```ruby name=tokens.rb
# glue every adjacent pair (left, right) into a single piece
def merge!(pieces, left, right)
  i = 0
  while i + 1 < pieces.size
    pieces[i, 2] = left + right if pieces[i, 2] == [left, right]
    i += 1
  end
end

# training text: word -> how many times it shows up
CORPUS = {
  "order" => 5, "orders" => 4, "ordered" => 3,
  "reorder" => 2, "border" => 1
}.freeze

words = CORPUS.keys.to_h { [it, it.chars] }
rules = (1..6).map do |round|
  # count every adjacent pair, weighted by the word's frequency
  pairs = Hash.new(0)
  words.each do |word, pieces|
    pieces.each_cons(2) { pairs[it] += CORPUS[word] }
  end
  # sort first: on a tie, the first in alphabetical order wins
  (a, b), times = pairs.sort.max_by(&:last)
  words.each_value { merge!(it, a, b) }
  puts "rule #{round}: #{a} + #{b} -> #{a}#{b} (#{times}x)"
  [a, b]
end

# the same rules, in the same order, on new words
%w[ordering reordered xqzv].each do |word|
  pieces = word.chars
  rules.each { |a, b| merge!(pieces, a, b) }
  puts "#{word}: #{pieces.size} tokens [#{pieces.join(", ")}]"
end
```

```output
rule 1: d + e -> de (15x)
rule 2: de + r -> der (15x)
rule 3: o + r -> or (15x)
rule 4: or + der -> order (15x)
rule 5: order + s -> orders (4x)
rule 6: e + d -> ed (3x)
ordering: 4 tokens [order, i, n, g]
reordered: 4 tokens [r, e, order, ed]
xqzv: 4 tokens [x, q, z, v]
```

```notes
31 = "An unseen word falls back to known pieces, and a random string to single characters."
```

## trap-budget.java

{{quiz:c1-trap-1}}

## incident-invoice.log

{{quiz:c1-incident-1}}

# Attention: each token looks back

- Each token asks which earlier tokens matter and mixes their values by weight.
- Every token meets every earlier one, so prefill work grows with the square of the length.

## idea.md

```md
# Attention: each token looks back
- A **transformer** is a stack of identical layers, each with an **attention** step.
- Each token makes a **query** (what it needs), a **key** (what it offers) and a **value** (what it hands over).
- Score = query times key. **Softmax** turns the scores into weights that add up to 1. The output is the weighted mix of the values.
- A **causal mask** hides later tokens, so each token only looks back.
- Reading the whole prompt in one pass is the **prefill**. Every token meets every earlier one, so the work grows with the **square** of the length.
- A long window does not guarantee that every detail is used well. Test your task.
```

```notes
6 = "Doubling the prompt means about four times the pairs to score, as the example shows."
```

## Attention.java

```java
import java.util.*;

public class Attention {
    static double dot(double[] a, double[] b) {
        double s = 0;
        for (int i = 0; i < a.length; i++) s += a[i] * b[i];
        return s;
    }

    static double[] softmax(double[] x) {
        double sum = 0;
        var out = new double[x.length];
        for (int i = 0; i < x.length; i++) {
            out[i] = Math.exp(x[i]);
            sum += out[i];
        }
        for (int i = 0; i < x.length; i++) out[i] /= sum;
        return out;
    }

    public static void main(String[] args) {
        var words = new String[]{"the", "refund", "failed"};
        // one key and one value per token (hand-picked, 2 numbers each)
        double[][] keys = {{0.1, 0.2}, {1.0, 0.5}, {0.9, 0.9}};
        double[][] vals = {{0.0, 0.1}, {1.0, 0.0}, {0.2, 0.8}};
        // the query of the last token: what it is looking for
        double[] query = {1.0, 1.0};

        // score = query . key, divided by sqrt(width)
        var scores = new double[keys.length];
        for (int i = 0; i < keys.length; i++)
            scores[i] = dot(query, keys[i]) / Math.sqrt(2);
        var weight = softmax(scores);

        var mix = new double[2];
        for (int i = 0; i < keys.length; i++) {
            System.out.printf(Locale.ROOT, "%-7s weight %.2f%n",
                words[i], weight[i]);
            for (int d = 0; d < 2; d++) mix[d] += weight[i] * vals[i][d];
        }
        System.out.printf(Locale.ROOT, "new vector: [%.2f, %.2f]%n",
            mix[0], mix[1]);

        // each token only looks back: n(n+1)/2 pairs per head
        for (int n : new int[]{1_000, 2_000, 4_000}) {
            long pairs = (long) n * (n + 1) / 2;
            System.out.println(n + " tokens: " + pairs + " pairs");
        }
    }
}
```

```output
the     weight 0.16
refund  weight 0.38
failed  weight 0.46
new vector: [0.47, 0.39]
1000 tokens: 500500 pairs
2000 tokens: 2001000 pairs
4000 tokens: 8002000 pairs
```

```notes
32 = "Dividing by the square root of the width keeps the scores small, so softmax does not collapse onto one token."
44 = "The causal mask is why only earlier tokens count: the pairs are n(n+1)/2, not n times n."
```

```python name=attention.py
from math import exp, sqrt, sumprod


def softmax(scores: list[float]) -> list[float]:
    out = [exp(s) for s in scores]
    total = sum(out)
    return [v / total for v in out]


words = ["the", "refund", "failed"]
# one key and one value per token (hand-picked, 2 numbers each)
keys = [(0.1, 0.2), (1.0, 0.5), (0.9, 0.9)]
values = [(0.0, 0.1), (1.0, 0.0), (0.2, 0.8)]
# the query of the last token: what it is looking for
query = (1.0, 1.0)

# score = query . key, divided by sqrt(width)
weights = softmax([sumprod(query, k) / sqrt(2) for k in keys])

mix = [0.0, 0.0]
for word, weight, value in zip(words, weights, values, strict=True):
    print(f"{word:<7} weight {weight:.2f}")
    mix = [m + weight * v for m, v in zip(mix, value)]
print(f"new vector: [{mix[0]:.2f}, {mix[1]:.2f}]")

# each token only looks back: n(n+1)/2 pairs per head
for n in (1_000, 2_000, 4_000):
    print(f"{n} tokens: {n * (n + 1) // 2} pairs")
```

```output
the     weight 0.16
refund  weight 0.38
failed  weight 0.46
new vector: [0.47, 0.39]
1000 tokens: 500500 pairs
2000 tokens: 2001000 pairs
4000 tokens: 8002000 pairs
```

```notes
18 = "Dividing by the square root of the width keeps the scores small, so softmax does not collapse onto one token."
26 = "The causal mask is why only earlier tokens count: the pairs are n(n+1)/2, not n times n."
```

```go name=attention.go
package main

import (
	"fmt"
	"math"
)

type vec [2]float64

func dot(a, b vec) float64 {
	return a[0]*b[0] + a[1]*b[1]
}

func softmax(scores []float64) []float64 {
	out := make([]float64, len(scores))
	total := 0.0
	for i, s := range scores {
		out[i] = math.Exp(s)
		total += out[i]
	}
	for i := range out {
		out[i] /= total
	}
	return out
}

func main() {
	words := []string{"the", "refund", "failed"}
	// one key and one value per token (hand-picked, 2 numbers each)
	keys := []vec{{0.1, 0.2}, {1.0, 0.5}, {0.9, 0.9}}
	values := []vec{{0.0, 0.1}, {1.0, 0.0}, {0.2, 0.8}}
	// the query of the last token: what it is looking for
	query := vec{1.0, 1.0}

	// score = query . key, divided by sqrt(width)
	scores := make([]float64, len(keys))
	for i, key := range keys {
		scores[i] = dot(query, key) / math.Sqrt(2)
	}

	var mix vec
	for i, weight := range softmax(scores) {
		fmt.Printf("%-7s weight %.2f\n", words[i], weight)
		for d, v := range values[i] {
			mix[d] += weight * v
		}
	}
	fmt.Printf("new vector: [%.2f, %.2f]\n", mix[0], mix[1])

	// each token only looks back: n(n+1)/2 pairs per head
	for _, n := range []int{1_000, 2_000, 4_000} {
		fmt.Println(n, "tokens:", n*(n+1)/2, "pairs")
	}
}
```

```output
the     weight 0.16
refund  weight 0.38
failed  weight 0.46
new vector: [0.47, 0.39]
1000 tokens: 500500 pairs
2000 tokens: 2001000 pairs
4000 tokens: 8002000 pairs
```

```notes
38 = "Dividing by the square root of the width keeps the scores small, so softmax does not collapse onto one token."
52 = "The causal mask is why only earlier tokens count: the pairs are n(n+1)/2, not n times n."
```

```typescript name=attention.ts
const dot = (a: number[], b: number[]): number =>
  a.reduce((sum, x, i) => sum + x * (b[i] ?? 0), 0);

function softmax(scores: number[]): number[] {
  const out = scores.map(Math.exp);
  const total = out.reduce((sum, v) => sum + v, 0);
  return out.map((v) => v / total);
}

// a key and a value per token (hand-picked, 2 numbers)
const tokens = [
  { word: "the", key: [0.1, 0.2], value: [0.0, 0.1] },
  { word: "refund", key: [1.0, 0.5], value: [1.0, 0.0] },
  { word: "failed", key: [0.9, 0.9], value: [0.2, 0.8] },
];
// the query of the last token: what it looks for
const query = [1.0, 1.0];

// score = query . key, divided by the square root of the width
const weights = softmax(
  tokens.map(({ key }) =>
    dot(query, key) / Math.sqrt(query.length)),
);

const mix = [0, 0];
for (const [i, { word, value }] of tokens.entries()) {
  const weight = weights[i] ?? 0;
  console.log(`${word.padEnd(9)} weight ${weight.toFixed(2)}`);
  value.forEach((v, d) => (mix[d] = (mix[d] ?? 0) + weight * v));
}
console.log(`new vector: [${mix.map((v) => v.toFixed(2)).join(", ")}]`);

// each token looks only back: n(n+1)/2 pairs per head
for (const n of [1_000, 2_000, 4_000]) {
  console.log(`${n} tokens: ${(n * (n + 1)) / 2} pairs`);
}
```

```output
the       weight 0.16
refund    weight 0.38
failed    weight 0.46
new vector: [0.47, 0.39]
1000 tokens: 500500 pairs
2000 tokens: 2001000 pairs
4000 tokens: 8002000 pairs
```

```notes
22 = "Dividing by the square root of the width keeps the scores small, so softmax does not collapse onto one token."
35 = "The causal mask is why only earlier tokens count: the pairs are n(n+1)/2, not n times n."
```

```kotlin name=attention.kt
import java.util.Locale
import kotlin.math.exp
import kotlin.math.sqrt

fun dot(a: DoubleArray, b: DoubleArray) = a.indices.sumOf { a[it] * b[it] }

fun softmax(scores: List<Double>): List<Double> {
    val out = scores.map { exp(it) }
    val total = out.sum()
    return out.map { it / total }
}

class Token(val word: String, val key: DoubleArray, val value: DoubleArray)

fun main() {
    // one key and one value per token (hand-picked, 2 numbers each)
    val tokens = listOf(
        Token("the", doubleArrayOf(0.1, 0.2), doubleArrayOf(0.0, 0.1)),
        Token("refund", doubleArrayOf(1.0, 0.5), doubleArrayOf(1.0, 0.0)),
        Token("failed", doubleArrayOf(0.9, 0.9), doubleArrayOf(0.2, 0.8)),
    )
    // the query of the last token: what it is looking for
    val query = doubleArrayOf(1.0, 1.0)

    // score = query . key, divided by sqrt(width)
    val weights = softmax(tokens.map { dot(query, it.key) / sqrt(2.0) })

    val mix = DoubleArray(2)
    for ((token, weight) in tokens.zip(weights)) {
        println("%-7s weight %.2f".format(Locale.ROOT, token.word, weight))
        for (d in mix.indices) mix[d] += weight * token.value[d]
    }
    println("new vector: [%.2f, %.2f]".format(Locale.ROOT, mix[0], mix[1]))

    // each token only looks back: n(n+1)/2 pairs per head
    for (n in listOf(1_000L, 2_000L, 4_000L)) {
        println("$n tokens: ${n * (n + 1) / 2} pairs")
    }
}
```

```output
the     weight 0.16
refund  weight 0.38
failed  weight 0.46
new vector: [0.47, 0.39]
1000 tokens: 500500 pairs
2000 tokens: 2001000 pairs
4000 tokens: 8002000 pairs
```

```notes
26 = "Dividing by the square root of the width keeps the scores small, so softmax does not collapse onto one token."
36 = "The causal mask is why only earlier tokens count: the pairs are n(n+1)/2, not n times n."
```

```csharp name=Attention.cs
using System.Globalization;

var culture = CultureInfo.GetCultureInfo("en-US");
string[] words = ["the", "refund", "failed"];
// one key and one value per token (hand-picked, 2 numbers each)
double[][] keys = [[0.1, 0.2], [1.0, 0.5], [0.9, 0.9]];
double[][] values = [[0.0, 0.1], [1.0, 0.0], [0.2, 0.8]];
// the query of the last token: what it is looking for
double[] query = [1.0, 1.0];

// score = query . key, divided by sqrt(width)
var weights = Softmax(
    [.. keys.Select(key => Dot(query, key) / Math.Sqrt(2))]);

var mix = new double[2];
foreach (var (word, weight, value) in words.Zip(weights, values))
{
    Console.WriteLine(string.Create(culture,
        $"{word,-7} weight {weight:F2}"));
    for (var d = 0; d < 2; d++) mix[d] += weight * value[d];
}
Console.WriteLine(string.Create(culture,
    $"new vector: [{mix[0]:F2}, {mix[1]:F2}]"));

// each token only looks back: n(n+1)/2 pairs per head
foreach (var n in (int[])[1_000, 2_000, 4_000])
    Console.WriteLine($"{n} tokens: {(long)n * (n + 1) / 2} pairs");

static double Dot(double[] a, double[] b) =>
    a.Zip(b, (x, y) => x * y).Sum();

static double[] Softmax(double[] x)
{
    var sum = x.Sum(Math.Exp);
    return [.. x.Select(v => Math.Exp(v) / sum)];
}
```

```output
the     weight 0.16
refund  weight 0.38
failed  weight 0.46
new vector: [0.47, 0.39]
1000 tokens: 500500 pairs
2000 tokens: 2001000 pairs
4000 tokens: 8002000 pairs
```

```notes
13 = "Dividing by the square root of the width keeps the scores small, so softmax does not collapse onto one token."
27 = "The causal mask is why only earlier tokens count: the pairs are n(n+1)/2, not n times n."
```

```ruby name=attention.rb
def dot(left, right)
  left.zip(right).sum { |x, y| x * y }
end

def softmax(scores)
  exps = scores.map { Math.exp(it) }
  total = exps.sum
  exps.map { it / total }
end

words = %w[the refund failed]
# one key and one value per token (hand-picked, 2 numbers)
keys = [[0.1, 0.2], [1.0, 0.5], [0.9, 0.9]]
values = [[0.0, 0.1], [1.0, 0.0], [0.2, 0.8]]
# the last token's query: what it is looking for
query = [1.0, 1.0]

# score = query . key, divided by sqrt(width)
weights = softmax(keys.map { dot(query, it) / Math.sqrt(2) })
words.zip(weights) do |word, weight|
  puts format("%<word>-7s weight %<weight>.2f", word:, weight:)
end
mix = values.transpose.map { dot(weights, it) }
puts "new vector: [#{mix.map { format("%.2f", it) }.join(", ")}]"

# each token only looks back: n(n+1)/2 pairs per head
[1_000, 2_000, 4_000].each do |n|
  puts "#{n} tokens: #{n * (n + 1) / 2} pairs"
end
```

```output
the     weight 0.16
refund  weight 0.38
failed  weight 0.46
new vector: [0.47, 0.39]
1000 tokens: 500500 pairs
2000 tokens: 2001000 pairs
4000 tokens: 8002000 pairs
```

```notes
19 = "Dividing by the square root of the width keeps the scores small, so softmax does not collapse onto one token."
28 = "The causal mask is why only earlier tokens count: the pairs are n(n+1)/2, not n times n."
```

## incident-slow-start.log

{{quiz:c2-incident-1}}

# Where the answers come from

- Pre-training teaches next-token prediction; fine-tuning and preference tuning shape format, role and tone.
- Hallucination has causes in data, training and the model's own text. A low temperature does not remove it.
- Top-p keeps the smallest set of tokens whose odds reach p.

## idea.md

```md
# Where the answers come from
- **Pre-training** learns one task on a huge text: predict the next token. Nothing rewards truth, only a likely continuation.
- What it learns stops at a **cutoff** date, and a rare fact leaves a faint trace.
- **Fine-tuning** on example conversations teaches the chat format and the assistant role.
- **Preference tuning** ranks answers and pushes the model toward the preferred ones: helpful, polite, safe.
- **Hallucination** comes from gaps, stale data, the push to always answer, and its own text: a wrong sentence early in a reply feeds the next tokens.
- **Top-k** keeps the k likeliest tokens. **Top-p** keeps the smallest set whose odds add up to p. Then the odds are renormalized and one token is drawn.
- Top-p adapts: a sure model leaves one token, an unsure one leaves many.
```

```notes
6 = "Temperature 0 does not cure it: the likeliest token can still be false."
```

## Sampler.java

```java
import java.util.*;

public class Sampler {
    // keep the likeliest tokens until their sum reaches p
    static int nucleus(double[] sorted, double p) {
        double sum = 0;
        for (int i = 0; i < sorted.length; i++) {
            sum += sorted[i];
            if (sum >= p) return i + 1;
        }
        return sorted.length;
    }

    static void show(String label, double[] sorted, double p) {
        int keep = nucleus(sorted, p);
        double sum = 0;
        for (int i = 0; i < keep; i++) sum += sorted[i];
        var sb = new StringBuilder();
        for (int i = 0; i < keep; i++)
            sb.append(String.format(Locale.ROOT, " %.2f", sorted[i] / sum));
        System.out.println(label + " p=" + p + ": keeps " + keep
            + " of " + sorted.length + ", renormalized:" + sb);
    }

    public static void main(String[] args) {
        // probabilities already sorted, high to low
        double[] sure = {0.90, 0.05, 0.02, 0.01, 0.01, 0.01};
        double[] unsure = {0.40, 0.25, 0.15, 0.10, 0.06, 0.04};
        show("sure  ", sure, 0.85);
        show("unsure", unsure, 0.85);
        show("unsure", unsure, 0.5);
    }
}
```

```output
sure   p=0.85: keeps 1 of 6, renormalized: 1.00
unsure p=0.85: keeps 4 of 6, renormalized: 0.44 0.28 0.17 0.11
unsure p=0.5: keeps 2 of 6, renormalized: 0.62 0.38
```

```notes
9 = "The running sum is the cut: the set is the smallest one whose odds reach p."
```

```python name=sampler.py
# keep the likeliest tokens until their sum reaches p
def nucleus(ranked: list[float], p: float) -> int:
    total = 0.0
    for i, odds in enumerate(ranked, start=1):
        total += odds
        if total >= p:
            return i
    return len(ranked)


def show(label: str, ranked: list[float], p: float) -> None:
    kept = ranked[:nucleus(ranked, p)]
    total = sum(kept)
    shares = " ".join(f"{odds / total:.2f}" for odds in kept)
    print(f"{label} p={p}: keeps {len(kept)} of {len(ranked)}, "
          f"renormalized: {shares}")


# probabilities already sorted, high to low
sure = [0.90, 0.05, 0.02, 0.01, 0.01, 0.01]
unsure = [0.40, 0.25, 0.15, 0.10, 0.06, 0.04]
show("sure  ", sure, 0.85)
show("unsure", unsure, 0.85)
show("unsure", unsure, 0.5)
```

```output
sure   p=0.85: keeps 1 of 6, renormalized: 1.00
unsure p=0.85: keeps 4 of 6, renormalized: 0.44 0.28 0.17 0.11
unsure p=0.5: keeps 2 of 6, renormalized: 0.62 0.38
```

```notes
6 = "The running sum is the cut: the set is the smallest one whose odds reach p."
```

```go name=sampler.go
package main

import (
	"fmt"
	"strings"
)

// keep the likeliest tokens until their sum reaches p
func nucleus(ranked []float64, p float64) []float64 {
	total := 0.0
	for i, odds := range ranked {
		total += odds
		if total >= p {
			return ranked[:i+1]
		}
	}
	return ranked
}

func show(label string, ranked []float64, p float64) {
	kept := nucleus(ranked, p)
	total := 0.0
	for _, odds := range kept {
		total += odds
	}
	var shares strings.Builder
	for _, odds := range kept {
		fmt.Fprintf(&shares, " %.2f", odds/total)
	}
	fmt.Printf("%s p=%v: keeps %d of %d, renormalized:%s\n",
		label, p, len(kept), len(ranked), shares.String())
}

func main() {
	// probabilities already sorted, high to low
	sure := []float64{0.90, 0.05, 0.02, 0.01, 0.01, 0.01}
	unsure := []float64{0.40, 0.25, 0.15, 0.10, 0.06, 0.04}
	show("sure  ", sure, 0.85)
	show("unsure", unsure, 0.85)
	show("unsure", unsure, 0.5)
}
```

```output
sure   p=0.85: keeps 1 of 6, renormalized: 1.00
unsure p=0.85: keeps 4 of 6, renormalized: 0.44 0.28 0.17 0.11
unsure p=0.5: keeps 2 of 6, renormalized: 0.62 0.38
```

```notes
13 = "The running sum is the cut: the set is the smallest one whose odds reach p."
```

```typescript name=sampler.ts
// keeps the likeliest tokens until their sum reaches p
function nucleus(sorted: number[], p: number): number[] {
  let sum = 0;
  const last = sorted.findIndex((chance) => (sum += chance) >= p);
  return last === -1 ? sorted : sorted.slice(0, last + 1);
}

function show(label: string, sorted: number[], p: number): void {
  const kept = nucleus(sorted, p);
  const total = kept.reduce((sum, chance) => sum + chance, 0);
  const shares = kept.map((c) => (c / total).toFixed(2)).join(" ");
  console.log(`${label.padEnd(6)} p=${p}: keeps ${kept.length} ` +
    `of ${sorted.length}, renormalized: ${shares}`);
}

// probabilities already sorted, highest first
const sure = [0.9, 0.05, 0.02, 0.01, 0.01, 0.01];
const unsure = [0.4, 0.25, 0.15, 0.1, 0.06, 0.04];
show("sure", sure, 0.85);
show("unsure", unsure, 0.85);
show("unsure", unsure, 0.5);
```

```output
sure   p=0.85: keeps 1 of 6, renormalized: 1.00
unsure p=0.85: keeps 4 of 6, renormalized: 0.44 0.28 0.17 0.11
unsure p=0.5: keeps 2 of 6, renormalized: 0.62 0.38
```

```notes
4 = "The running sum is the cut: the set is the smallest one whose odds reach p."
```

```kotlin name=sampler.kt
import java.util.Locale

// keep the likeliest tokens until their sum reaches p
fun nucleus(ranked: List<Double>, p: Double): List<Double> {
    var total = 0.0
    val last = ranked.indexOfFirst { total += it; total >= p }
    return if (last == -1) ranked else ranked.take(last + 1)
}

fun show(label: String, ranked: List<Double>, p: Double) {
    val kept = nucleus(ranked, p)
    val total = kept.sum()
    val shares = kept.joinToString(" ") {
        "%.2f".format(Locale.ROOT, it / total)
    }
    println("$label p=$p: keeps ${kept.size} of ${ranked.size}, " +
        "renormalized: $shares")
}

fun main() {
    // probabilities already sorted, high to low
    val sure = listOf(0.90, 0.05, 0.02, 0.01, 0.01, 0.01)
    val unsure = listOf(0.40, 0.25, 0.15, 0.10, 0.06, 0.04)
    show("sure  ", sure, 0.85)
    show("unsure", unsure, 0.85)
    show("unsure", unsure, 0.5)
}
```

```output
sure   p=0.85: keeps 1 of 6, renormalized: 1.00
unsure p=0.85: keeps 4 of 6, renormalized: 0.44 0.28 0.17 0.11
unsure p=0.5: keeps 2 of 6, renormalized: 0.62 0.38
```

```notes
6 = "The running sum is the cut: the set is the smallest one whose odds reach p."
```

```csharp name=Sampler.cs
using System.Globalization;

var culture = CultureInfo.GetCultureInfo("en-US");
// probabilities already sorted, high to low
double[] sure = [0.90, 0.05, 0.02, 0.01, 0.01, 0.01];
double[] unsure = [0.40, 0.25, 0.15, 0.10, 0.06, 0.04];
Show("sure  ", sure, 0.85);
Show("unsure", unsure, 0.85);
Show("unsure", unsure, 0.5);

// keep the likeliest tokens until their sum reaches p
static int Nucleus(double[] sorted, double p)
{
    double sum = 0;
    for (var i = 0; i < sorted.Length; i++)
    {
        sum += sorted[i];
        if (sum >= p) return i + 1;
    }
    return sorted.Length;
}

void Show(string label, double[] sorted, double p)
{
    var kept = sorted[..Nucleus(sorted, p)];
    var sum = kept.Sum();
    var shares = kept.Select(v => (v / sum).ToString("F2", culture));
    Console.WriteLine(string.Create(culture,
        $"{label} p={p}: keeps {kept.Length} of {sorted.Length}, ")
        + $"renormalized: {string.Join(" ", shares)}");
}
```

```output
sure   p=0.85: keeps 1 of 6, renormalized: 1.00
unsure p=0.85: keeps 4 of 6, renormalized: 0.44 0.28 0.17 0.11
unsure p=0.5: keeps 2 of 6, renormalized: 0.62 0.38
```

```notes
18 = "The running sum is the cut: the set is the smallest one whose odds reach p."
```

```ruby name=sampler.rb
# keep the most likely tokens until their sum reaches the target
def nucleus(sorted, target)
  sum = 0.0
  cut = sorted.find_index { (sum += it) >= target }
  cut ? sorted.take(cut + 1) : sorted
end

def show(label, sorted, target)
  kept = nucleus(sorted, target)
  total = kept.sum
  scaled = kept.map { format(" %.2f", it / total) }.join
  puts "#{label} p=#{target}: keeps #{kept.size} " \
       "of #{sorted.size}, renormalized:#{scaled}"
end

# probabilities already sorted, largest first
sure = [0.90, 0.05, 0.02, 0.01, 0.01, 0.01]
unsure = [0.40, 0.25, 0.15, 0.10, 0.06, 0.04]
show("sure  ", sure, 0.85)
show("unsure", unsure, 0.85)
show("unsure", unsure, 0.5)
```

```output
sure   p=0.85: keeps 1 of 6, renormalized: 1.00
unsure p=0.85: keeps 4 of 6, renormalized: 0.44 0.28 0.17 0.11
unsure p=0.5: keeps 2 of 6, renormalized: 0.62 0.38
```

```notes
4 = "The running sum is the cut: the set is the smallest one whose odds reach p."
```

## incident-invented-flag.txt

{{quiz:c3-incident-1}}

# Two phases and a cache

- A request has a parallel prefill, felt as the time to first token, and a sequential decode, felt as tokens per second.
- The KV cache avoids recomputing old tokens and costs memory per token and per chat.
- Reply length sets the rest of the wait: I cap it and stream.

## idea.md

```md
# Two phases and a cache
- **Prefill** pushes the whole prompt through at once, in parallel. It is limited by compute and sets the **time to first token**.
- **Decode** makes one token per step, each needing the one before. It is limited by memory traffic: every step reads the weights again.
- Without help, each step would recompute the keys and values of every earlier token. The **KV cache** keeps them in GPU memory.
- The cache grows by a fixed size per token: 2 x layers x kv heads x head size x bytes per number.
- Every active chat holds its own cache, so memory often limits how many chats a GPU serves.
- After the first token, the wait is reply length times step time. **Stream** the reply and set a **max output tokens** limit.
```

```notes
5 = "The 2 is one key plus one value. Many models share keys and values across heads to shrink this number."
```

## KvCache.java

```java
public class KvCache {
    public static void main(String[] args) {
        // illustrative model, not a real product
        int layers = 32, kvHeads = 8, headSize = 128, bytes = 2;

        // one key and one value, per layer, per head, per token
        long perToken = 2L * layers * kvHeads * headSize * bytes;
        System.out.println("per token: " + perToken / 1024 + " KiB");

        long freeGiB = 24; // memory left after the weights
        for (int tokens : new int[]{1_000, 8_000, 32_000}) {
            double seqGiB = perToken * tokens / 1024.0 / 1024 / 1024;
            long users = (long) (freeGiB / seqGiB);
            System.out.printf(java.util.Locale.ROOT,
                "%d tokens: %.2f GiB per chat, %d chats fit%n",
                tokens, seqGiB, users);
        }
    }
}
```

```output
per token: 128 KiB
1000 tokens: 0.12 GiB per chat, 196 chats fit
8000 tokens: 0.98 GiB per chat, 24 chats fit
32000 tokens: 3.91 GiB per chat, 6 chats fit
```

```notes
10 = "The weights take their own part of the GPU memory. The cache has to fit in what is left."
```

```python name=kv_cache.py
# illustrative model, not a real product
layers, kv_heads, head_size, size_bytes = 32, 8, 128, 2

# one key and one value, per layer, per head, per token
per_token = 2 * layers * kv_heads * head_size * size_bytes
print(f"per token: {per_token // 1024} KiB")

free_gib = 24  # memory left after the weights
for tokens in (1_000, 8_000, 32_000):
    chat_gib = per_token * tokens / 1024**3
    users = int(free_gib / chat_gib)
    print(f"{tokens} tokens: {chat_gib:.2f} GiB per chat, "
          f"{users} chats fit")
```

```output
per token: 128 KiB
1000 tokens: 0.12 GiB per chat, 196 chats fit
8000 tokens: 0.98 GiB per chat, 24 chats fit
32000 tokens: 3.91 GiB per chat, 6 chats fit
```

```notes
8 = "The weights take their own part of the GPU memory. The cache has to fit in what is left."
```

```go name=kv_cache.go
package main

import "fmt"

func main() {
	// illustrative model, not a real product
	layers, kvHeads, headSize, size := 32, 8, 128, 2

	// one key and one value, per layer, per head, per token
	perToken := 2 * layers * kvHeads * headSize * size
	fmt.Println("per token:", perToken/1024, "KiB")

	freeGiB := 24.0 // memory left after the weights
	for _, tokens := range []int{1_000, 8_000, 32_000} {
		chatGiB := float64(perToken*tokens) / (1 << 30)
		fmt.Printf("%d tokens: %.2f GiB per chat, %d chats fit\n",
			tokens, chatGiB, int(freeGiB/chatGiB))
	}
}
```

```output
per token: 128 KiB
1000 tokens: 0.12 GiB per chat, 196 chats fit
8000 tokens: 0.98 GiB per chat, 24 chats fit
32000 tokens: 3.91 GiB per chat, 6 chats fit
```

```notes
13 = "The weights take their own part of the GPU memory. The cache has to fit in what is left."
```

```typescript name=kv_cache.ts
// illustrative model, not a real product
const layers = 32, kvHeads = 8, headSize = 128, byteSize = 2;

// one key and one value, per layer, per head, per token
const perToken = 2 * layers * kvHeads * headSize * byteSize;
console.log(`per token: ${perToken / 1024} KiB`);

const freeGiB = 24; // memory left after the weights
for (const tokens of [1_000, 8_000, 32_000]) {
  const chatGiB = (perToken * tokens) / 1024 ** 3;
  console.log(`${tokens} tokens: ${chatGiB.toFixed(2)} GiB per chat, ` +
    `${Math.floor(freeGiB / chatGiB)} chats fit`);
}
```

```output
per token: 128 KiB
1000 tokens: 0.12 GiB per chat, 196 chats fit
8000 tokens: 0.98 GiB per chat, 24 chats fit
32000 tokens: 3.91 GiB per chat, 6 chats fit
```

```notes
8 = "The weights take their own part of the GPU memory. The cache has to fit in what is left."
```

```kotlin name=kv_cache.kt
import java.util.Locale

fun main() {
    // illustrative model, not a real product
    val layers = 32
    val kvHeads = 8
    val headSize = 128
    val bytes = 2

    // one key and one value, per layer, per head, per token
    val perToken = 2L * layers * kvHeads * headSize * bytes
    println("per token: ${perToken / 1024} KiB")

    val freeGiB = 24.0 // memory left after the weights
    for (tokens in listOf(1_000, 8_000, 32_000)) {
        val chatGiB = perToken * tokens / (1024.0 * 1024 * 1024)
        val chats = (freeGiB / chatGiB).toInt()
        println("%d tokens: %.2f GiB per chat, %d chats fit"
            .format(Locale.ROOT, tokens, chatGiB, chats))
    }
}
```

```output
per token: 128 KiB
1000 tokens: 0.12 GiB per chat, 196 chats fit
8000 tokens: 0.98 GiB per chat, 24 chats fit
32000 tokens: 3.91 GiB per chat, 6 chats fit
```

```notes
14 = "The weights take their own part of the GPU memory. The cache has to fit in what is left."
```

```csharp name=KvCache.cs
using System.Globalization;

var culture = CultureInfo.GetCultureInfo("en-US");
// illustrative model, not a real product
int layers = 32, kvHeads = 8, headSize = 128, bytes = 2;

// one key and one value, per layer, per head, per token
var perToken = 2L * layers * kvHeads * headSize * bytes;
Console.WriteLine($"per token: {perToken / 1024} KiB");

long freeGiB = 24; // memory left after the weights
foreach (var tokens in (int[])[1_000, 8_000, 32_000])
{
    var chatGiB = perToken * tokens / 1024.0 / 1024 / 1024;
    var chats = (long)(freeGiB / chatGiB);
    Console.WriteLine(string.Create(culture,
        $"{tokens} tokens: {chatGiB:F2} GiB per chat, "
        + $"{chats} chats fit"));
}
```

```output
per token: 128 KiB
1000 tokens: 0.12 GiB per chat, 196 chats fit
8000 tokens: 0.98 GiB per chat, 24 chats fit
32000 tokens: 3.91 GiB per chat, 6 chats fit
```

```notes
11 = "The weights take their own part of the GPU memory. The cache has to fit in what is left."
```

```ruby name=kv_cache.rb
# an illustrative model, not a real product
LAYERS = 32
KV_HEADS = 8
HEAD_SIZE = 128
BYTES = 2
FREE_GIB = 24 # memory left after the weights

# one key and one value, per layer, per head, per token
per_token = 2 * LAYERS * KV_HEADS * HEAD_SIZE * BYTES
puts "per token: #{per_token / 1024} KiB"

[1_000, 8_000, 32_000].each do |tokens|
  seq_gib = per_token * tokens / (1024.0**3)
  chats = (FREE_GIB / seq_gib).floor
  puts format("%<tokens>d tokens: %<gib>.2f GiB per chat, " \
              "%<chats>d chats fit", tokens:, gib: seq_gib, chats:)
end
```

```output
per token: 128 KiB
1000 tokens: 0.12 GiB per chat, 196 chats fit
8000 tokens: 0.98 GiB per chat, 24 chats fit
32000 tokens: 3.91 GiB per chat, 6 chats fit
```

```notes
6 = "The weights take their own part of the GPU memory. The cache has to fit in what is left."
```

## incident-oom.log

{{quiz:c4-incident-1}}

# Throughput, size and price

- Batching raises total throughput and slows each chat a little; quantization shrinks the weights.
- Output tokens cost more than input tokens, and an identical prompt start can be cheaper.
- I keep the stable start of the prompt first.

## idea.md

```md
# Throughput, size and price
- **Latency** is one user's wait. **Throughput** is how many tokens per second the whole machine makes. They pull against each other.
- **Batching**: one decode step reads the weights once for many chats, so a bigger batch raises throughput and slows each chat a little.
- With **continuous batching**, a chat joins or leaves between steps instead of waiting for the slowest one.
- **Quantization** stores the weights in fewer bits (16 down to 8 or 4). It cuts memory and memory traffic. Quality can drop a little, so test it.
- The **price per token** follows the work: output tokens cost more than input tokens, because each one is its own step.
- **Prefix caching** reuses the work on an identical start of the prompt, at a lower price. It matches from the first token: anything that changes early, like a clock, breaks it.
- So the stable part goes first and the changing part last.
- Cost = input tokens x input price + output tokens x output price. Keep prices in configuration, not in code.
```

```notes
6 = "Each reply token is a full step through the model, while the input is read in parallel. That is why the two prices differ."
```

```panel
kind = "table"
title = "What each lever trades"
header = ["Lever", "Gains", "Costs"]
rows = [
  ["Bigger batch", "total throughput", "a slower reply for each chat"],
  ["Fewer bits per weight", "memory and speed", "a small risk to quality"],
  ["Stable prefix", "a lower input price", "an order the prompt must keep"],
]
```

## Serving.java

```java
import java.util.Locale;

public class Serving {
    public static void main(String[] args) {
        // illustrative: one decode step reads the weights once
        double stepBase = 20.0, stepPerChat = 0.5; // ms
        for (int batch : new int[]{1, 8, 32, 64}) {
            double step = stepBase + stepPerChat * batch;
            System.out.printf(Locale.ROOT,
                "batch %2d: %.0f tokens/s per chat, %.0f in total%n",
                batch, 1000 / step, batch * 1000 / step);
        }

        // weights of an 8-billion-parameter model
        for (int bits : new int[]{16, 8, 4})
            System.out.println(bits + " bit: "
                + 8_000_000_000L * bits / 8 / 1_000_000_000 + " GB");

        // illustrative price per million tokens
        double in = 1.00, cachedIn = 0.10, out = 4.00;
        int prefix = 5_000, fresh = 1_000, answer = 400;
        double plain = (prefix + fresh) * in / 1e6 + answer * out / 1e6;
        double cached = prefix * cachedIn / 1e6 + fresh * in / 1e6
            + answer * out / 1e6;
        System.out.printf(Locale.ROOT, "no cache: %.4f%n", plain);
        System.out.printf(Locale.ROOT, "cache:    %.4f%n", cached);
    }
}
```

```output
batch  1: 49 tokens/s per chat, 49 in total
batch  8: 42 tokens/s per chat, 333 in total
batch 32: 28 tokens/s per chat, 889 in total
batch 64: 19 tokens/s per chat, 1231 in total
16 bit: 16 GB
8 bit: 8 GB
4 bit: 4 GB
no cache: 0.0076
cache:    0.0031
```

```notes
5 = "Reading the weights is the fixed part of every step. Each extra chat adds only a little."
23 = "Prefix caching bills the repeated start at a lower rate. The saving is real only when the start is identical."
```

```python name=serving.py
# illustrative: one decode step reads the weights once
step_base, step_per_chat = 20.0, 0.5  # ms
for batch in (1, 8, 32, 64):
    step = step_base + step_per_chat * batch
    print(f"batch {batch:2}: {1000 / step:.0f} tokens/s per chat, "
          f"{batch * 1000 / step:.0f} in total")

# weights of an 8-billion-parameter model
for bits in (16, 8, 4):
    print(f"{bits} bit: {8_000_000_000 * bits // 8 // 10**9} GB")

# illustrative price per million tokens
price_in, price_cached, price_out = 1.00, 0.10, 4.00
prefix, fresh, answer = 5_000, 1_000, 400
plain = (prefix + fresh) * price_in / 1e6 + answer * price_out / 1e6
cached = (prefix * price_cached / 1e6 + fresh * price_in / 1e6
          + answer * price_out / 1e6)
print(f"no cache: {plain:.4f}")
print(f"cache:    {cached:.4f}")
```

```output
batch  1: 49 tokens/s per chat, 49 in total
batch  8: 42 tokens/s per chat, 333 in total
batch 32: 28 tokens/s per chat, 889 in total
batch 64: 19 tokens/s per chat, 1231 in total
16 bit: 16 GB
8 bit: 8 GB
4 bit: 4 GB
no cache: 0.0076
cache:    0.0031
```

```notes
1 = "Reading the weights is the fixed part of every step. Each extra chat adds only a little."
16 = "Prefix caching bills the repeated start at a lower rate. The saving is real only when the start is identical."
```

```go name=serving.go
package main

import "fmt"

func main() {
	// illustrative: one decode step reads the weights once
	stepBase, stepPerChat := 20.0, 0.5 // ms
	for _, batch := range []float64{1, 8, 32, 64} {
		step := stepBase + stepPerChat*batch
		fmt.Printf("batch %2.0f: %.0f tokens/s per chat, %.0f in total\n",
			batch, 1000/step, batch*1000/step)
	}

	// weights of an 8-billion-parameter model
	for _, bits := range []int64{16, 8, 4} {
		gb := 8_000_000_000 * bits / 8 / 1_000_000_000
		fmt.Println(bits, "bit:", gb, "GB")
	}

	// illustrative price per million tokens
	priceIn, priceCached, priceOut := 1.00, 0.10, 4.00
	prefix, fresh, answer := 5_000.0, 1_000.0, 400.0
	plain := (prefix+fresh)*priceIn/1e6 + answer*priceOut/1e6
	cached := prefix*priceCached/1e6 + fresh*priceIn/1e6 +
		answer*priceOut/1e6
	fmt.Printf("no cache: %.4f\n", plain)
	fmt.Printf("cache:    %.4f\n", cached)
}
```

```output
batch  1: 49 tokens/s per chat, 49 in total
batch  8: 42 tokens/s per chat, 333 in total
batch 32: 28 tokens/s per chat, 889 in total
batch 64: 19 tokens/s per chat, 1231 in total
16 bit: 16 GB
8 bit: 8 GB
4 bit: 4 GB
no cache: 0.0076
cache:    0.0031
```

```notes
7 = "Reading the weights is the fixed part of every step. Each extra chat adds only a little."
24 = "Prefix caching bills the repeated start at a lower rate. The saving is real only when the start is identical."
```

```typescript name=serving.ts
// illustrative: one decode step reads the weights once
const stepBase = 20, stepPerChat = 0.5; // ms
for (const batch of [1, 8, 32, 64]) {
  const step = stepBase + stepPerChat * batch;
  console.log(`batch ${String(batch).padStart(2)}: ` +
    `${(1000 / step).toFixed(0)} tokens/s per chat, ` +
    `${((batch * 1000) / step).toFixed(0)} in total`);
}

// weights of an 8 billion parameter model
for (const bits of [16, 8, 4]) {
  console.log(`${bits} bits: ${(8e9 * bits) / 8 / 1e9} GB`);
}

// illustrative price per million tokens
const price = { input: 1.0, cachedInput: 0.1, output: 4.0 };
const prefix = 5_000, fresh = 1_000, answer = 400;
const outputCost = (answer * price.output) / 1e6;
const plain = ((prefix + fresh) * price.input) / 1e6 + outputCost;
const cached = (prefix * price.cachedInput) / 1e6 +
  (fresh * price.input) / 1e6 + outputCost;
console.log(`no cache: ${plain.toFixed(4)}`);
console.log(`with cache: ${cached.toFixed(4)}`);
```

```output
batch  1: 49 tokens/s per chat, 49 in total
batch  8: 42 tokens/s per chat, 333 in total
batch 32: 28 tokens/s per chat, 889 in total
batch 64: 19 tokens/s per chat, 1231 in total
16 bits: 16 GB
8 bits: 8 GB
4 bits: 4 GB
no cache: 0.0076
with cache: 0.0031
```

```notes
2 = "Reading the weights is the fixed part of every step. Each extra chat adds only a little."
20 = "Prefix caching bills the repeated start at a lower rate. The saving is real only when the start is identical."
```

```kotlin name=serving.kt
import java.util.Locale

fun main() {
    // illustrative: one decode step reads the weights once
    val stepBase = 20.0
    val stepPerChat = 0.5 // ms
    for (batch in listOf(1, 8, 32, 64)) {
        val step = stepBase + stepPerChat * batch
        println("batch %2d: %.0f tokens/s per chat, %.0f in total"
            .format(Locale.ROOT, batch, 1000 / step, batch * 1000 / step))
    }

    // weights of an 8-billion-parameter model
    for (bits in listOf(16, 8, 4)) {
        println("$bits bit: ${8_000_000_000L * bits / 8 / 1_000_000_000} GB")
    }

    // illustrative price per million tokens
    val priceIn = 1.00
    val priceCached = 0.10
    val priceOut = 4.00
    val prefix = 5_000
    val fresh = 1_000
    val answer = 400
    val plain = (prefix + fresh) * priceIn / 1e6 + answer * priceOut / 1e6
    val cached = prefix * priceCached / 1e6 + fresh * priceIn / 1e6 +
        answer * priceOut / 1e6
    println("no cache: %.4f".format(Locale.ROOT, plain))
    println("cache:    %.4f".format(Locale.ROOT, cached))
}
```

```output
batch  1: 49 tokens/s per chat, 49 in total
batch  8: 42 tokens/s per chat, 333 in total
batch 32: 28 tokens/s per chat, 889 in total
batch 64: 19 tokens/s per chat, 1231 in total
16 bit: 16 GB
8 bit: 8 GB
4 bit: 4 GB
no cache: 0.0076
cache:    0.0031
```

```notes
8 = "Reading the weights is the fixed part of every step. Each extra chat adds only a little."
26 = "Prefix caching bills the repeated start at a lower rate. The saving is real only when the start is identical."
```

```csharp name=Serving.cs
using System.Globalization;

var culture = CultureInfo.GetCultureInfo("en-US");
// illustrative: one decode step reads the weights once
double stepBase = 20.0, stepPerChat = 0.5; // ms
foreach (var batch in (int[])[1, 8, 32, 64])
{
    var step = stepBase + stepPerChat * batch;
    Console.WriteLine(string.Create(culture,
        $"batch {batch,2}: {1000 / step:F0} tokens/s per chat, "
        + $"{batch * 1000 / step:F0} in total"));
}

// weights of an 8-billion-parameter model
foreach (var bits in (int[])[16, 8, 4])
{
    var gigabytes = 8_000_000_000L * bits / 8 / 1_000_000_000;
    Console.WriteLine($"{bits} bit: {gigabytes} GB");
}

// illustrative price per million tokens
double input = 1.00, cachedInput = 0.10, output = 4.00;
int prefix = 5_000, fresh = 1_000, answer = 400;
var plain = (prefix + fresh) * input / 1e6 + answer * output / 1e6;
var cached = prefix * cachedInput / 1e6 + fresh * input / 1e6
    + answer * output / 1e6;
Console.WriteLine(string.Create(culture, $"no cache: {plain:F4}"));
Console.WriteLine(string.Create(culture, $"cache:    {cached:F4}"));
```

```output
batch  1: 49 tokens/s per chat, 49 in total
batch  8: 42 tokens/s per chat, 333 in total
batch 32: 28 tokens/s per chat, 889 in total
batch 64: 19 tokens/s per chat, 1231 in total
16 bit: 16 GB
8 bit: 8 GB
4 bit: 4 GB
no cache: 0.0076
cache:    0.0031
```

```notes
8 = "Reading the weights is the fixed part of every step. Each extra chat adds only a little."
25 = "Prefix caching bills the repeated start at a lower rate. The saving is real only when the start is identical."
```

```ruby name=serving.rb
# illustrative: one decode step reads the weights once
STEP_BASE_MS = 20.0
PER_CHAT_MS = 0.5

[1, 8, 32, 64].each do |batch|
  step = STEP_BASE_MS + (PER_CHAT_MS * batch)
  puts format("batch %<batch>2d: %<each>.0f tokens/s per chat, " \
              "%<total>.0f in total",
              batch:, each: 1000 / step, total: batch * 1000 / step)
end

# weights of an 8 billion parameter model
[16, 8, 4].each do |bits|
  puts "#{bits} bit: #{8_000_000_000 * bits / 8 / 1_000_000_000} GB"
end

# illustrative price per million tokens
INPUT = 1.00
CACHED = 0.10
OUTPUT = 4.00
PREFIX = 5_000
FRESH = 1_000
ANSWER = 400

generation = ANSWER * OUTPUT / 1e6
plain = ((PREFIX + FRESH) * INPUT / 1e6) + generation
cached = (PREFIX * CACHED / 1e6) + (FRESH * INPUT / 1e6) + generation
puts format("no cache: %.4f", plain)
puts format("cache:    %.4f", cached)
```

```output
batch  1: 49 tokens/s per chat, 49 in total
batch  8: 42 tokens/s per chat, 333 in total
batch 32: 28 tokens/s per chat, 889 in total
batch 64: 19 tokens/s per chat, 1231 in total
16 bit: 16 GB
8 bit: 8 GB
4 bit: 4 GB
no cache: 0.0076
cache:    0.0031
```

```notes
6 = "Reading the weights is the fixed part of every step. Each extra chat adds only a little."
27 = "Prefix caching bills the repeated start at a lower rate. The saving is real only when the start is identical."
```

## trap-prompt.java

{{quiz:c5-trap-1}}

## incident-throughput.log

{{quiz:c5-incident-1}}
