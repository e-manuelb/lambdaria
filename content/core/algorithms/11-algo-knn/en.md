+++
title = "K-nearest neighbors"
npc = "Gardener Pomona"
hello = [
  "Orange or grapefruit? In my greenhouse, the neighbors decide.",
  "But watch the ruler: measuring in mm instead of cm changes everything.",
]
after = "Normalize before measuring. The greenhouse fruits thank you."

[techniques.normalize-scale]
name = "Normalize the features"
desc = "Puts each feature from 0 to 1 so none of them rules the distance alone."

[techniques.max-heap-k]
name = "Max-heap of K"
desc = "A queue of size K with the farthest on top: finds the K nearest in O(n log K)."

[techniques.no-leakage]
name = "Only data from prediction time"
desc = "Every feature must exist at the moment of predicting; otherwise the model shines in the test and fails in production."
+++

# Ask the neighbors

- KNN describes each thing with numbers, measures the distance and lets the K nearest decide.
- Classifying is the neighbors voting; regression is averaging them, like the 218.75 loaves of the bakery with K = 4.
- K = 1 copies the odd neighbor, a large K erases detail and gives the most common class; a small odd K is the starting point.
- There is no training: storing the example is learning, and all the cost sits in the query.

## ideia.md

```md
# Ask the neighbors
**KNN** (K-Nearest Neighbors): decides about something new by the K most similar examples.
A **feature** is a number that describes the thing: size in cm, redness from 0 to 10.
**Euclidean distance** = √(sum of the squared differences). Smaller is more similar.
The K nearest **vote** (classification) or give the **average** (regression).
There is no training: storing the example is already learning.
```

```notes
4 = "A(2,2) and C(5,6): 3 across and 4 up. 9 + 16 = 25, root 5."
5 = "With two classes, an odd K avoids a tie."
```

```panel
kind = "table"
title = "Vote or average"
header = ["Type", "Question", "K neighbors", "Answer"]
rows = [
  ["Classification", "fruit (10.4 cm; 5.4)", "4 oranges × 1 grapefruit", "orange"],
  ["Regression", "today: weather 4, weekend, no game", "(300 + 150 + 225 + 200) / 4", "218.75 loaves"],
]
```

## Neighbors.java

```java
import java.util.*;

public class Neighbors {
    record Fruit(double cm, double color,
                 String type) {}

    static Fruit o(double c, double r) {
        return new Fruit(c, r, "orange");
    }
    static Fruit g(double c, double r) {
        return new Fruit(c, r, "grapefruit");
    }

    static final List<Fruit> FRUITS = List.of(
        o(9.7, 4.9), o(9.8, 5.4), o(10.8, 3.5),
        o(6.6, 4.0), o(7.3, 4.7), o(6.3, 3.8),
        o(7.5, 6.0), o(5.6, 5.0), o(6.2, 4.5),
        o(9.1, 2.2), o(7.3, 3.5), o(9.0, 3.4),
        o(9.7, 4.4), o(9.7, 2.6), g(10.2, 8.9),
        g(12.7, 4.8), g(13.4, 5.6), g(13.2, 5.6),
        g(13.5, 8.1), g(12.2, 6.8), g(14.9, 7.7),
        g(12.9, 7.0), g(11.7, 7.3), g(12.8, 6.6),
        g(12.4, 6.3), g(10.3, 6.9), g(12.7, 6.2),
        g(13.9, 7.3), o(12.2, 6.4), g(8.6, 4.6));

    static double dist(Fruit a, Fruit b) {
        double dx = a.cm() - b.cm();
        double dy = a.color() - b.color();
        return Math.sqrt(dx * dx + dy * dy);
    }

    static String knn(Fruit q, int k) {
        var sorted = new ArrayList<>(FRUITS);
        sorted.sort(Comparator.comparingDouble(
            f -> dist(f, q)));
        int nOrange = 0;
        for (Fruit f : sorted.subList(0, k))
            if (f.type().equals("orange")) nOrange++;
        int nGrapefruit = k - nOrange;
        return (nOrange > nGrapefruit ? "orange" : "grapefruit")
            + " (" + nOrange + "x" + nGrapefruit + ")";
    }

    public static void main(String[] a) {
        var newFruit = new Fruit(12.0, 6.2, "?");
        for (int k : new int[] {1, 3, 5, 15})
            System.out.println("K=" + k + ": "
                + knn(newFruit, k));
    }
}
```

```output
K=1: orange (1x0)
K=3: grapefruit (1x2)
K=5: grapefruit (1x4)
K=15: grapefruit (3x12)
```

```notes
24 = "The stray orange (12.2; 6.4), in the middle of the grapefruits. The new fruit lands right next to it."
34 = "Sorting everything is O(n log n). Ch. 3 does better."
46 = "K=1 copied the stray orange: overfitting. With K=15, half the fruits vote, including the far ones."
```

```rust name=neighbors.rs
struct Fruit {
    cm: f64,
    color: f64,
    kind: &'static str,
}

fn o(cm: f64, color: f64) -> Fruit {
    Fruit { cm, color, kind: "orange" }
}

fn g(cm: f64, color: f64) -> Fruit {
    Fruit { cm, color, kind: "grapefruit" }
}

fn dist(a: &Fruit, b: &Fruit) -> f64 {
    let dx = a.cm - b.cm;
    let dy = a.color - b.color;
    (dx * dx + dy * dy).sqrt()
}

fn knn(fruits: &[Fruit], q: &Fruit, k: usize) -> String {
    let mut sorted: Vec<&Fruit> = fruits.iter().collect();
    sorted.sort_by(|a, b| dist(a, q).total_cmp(&dist(b, q)));
    let n_orange = sorted[..k].iter().filter(|f| f.kind == "orange").count();
    let n_grapefruit = k - n_orange;
    let vote = if n_orange > n_grapefruit { "orange" } else { "grapefruit" };
    format!("{vote} ({n_orange}x{n_grapefruit})")
}

fn main() {
    let fruits = vec![
        o(9.7, 4.9), o(9.8, 5.4), o(10.8, 3.5),
        o(6.6, 4.0), o(7.3, 4.7), o(6.3, 3.8),
        o(7.5, 6.0), o(5.6, 5.0), o(6.2, 4.5),
        o(9.1, 2.2), o(7.3, 3.5), o(9.0, 3.4),
        o(9.7, 4.4), o(9.7, 2.6), g(10.2, 8.9),
        g(12.7, 4.8), g(13.4, 5.6), g(13.2, 5.6),
        g(13.5, 8.1), g(12.2, 6.8), g(14.9, 7.7),
        g(12.9, 7.0), g(11.7, 7.3), g(12.8, 6.6),
        g(12.4, 6.3), g(10.3, 6.9), g(12.7, 6.2),
        g(13.9, 7.3), o(12.2, 6.4), g(8.6, 4.6),
    ];
    let new_fruit = Fruit { cm: 12.0, color: 6.2, kind: "?" };
    for k in [1, 3, 5, 15] {
        println!("K={k}: {}", knn(&fruits, &new_fruit, k));
    }
}
```

```output
K=1: orange (1x0)
K=3: grapefruit (1x2)
K=5: grapefruit (1x4)
K=15: grapefruit (3x12)
```

```notes
23 = "Sorting everything is O(n log n). Ch. 3 does better."
41 = "The stray orange (12.2; 6.4), in the middle of the grapefruits. The new fruit lands right next to it."
45 = "K=1 copied the stray orange: overfitting. With K=15, half the fruits vote, including the far ones."
```

```python name=neighbors.py
from math import dist


ORANGES = [
    (9.7, 4.9), (9.8, 5.4), (10.8, 3.5), (6.6, 4.0), (7.3, 4.7),
    (6.3, 3.8), (7.5, 6.0), (5.6, 5.0), (6.2, 4.5), (9.1, 2.2),
    (7.3, 3.5), (9.0, 3.4), (9.7, 4.4), (9.7, 2.6), (12.2, 6.4),
]
GRAPEFRUITS = [
    (10.2, 8.9), (12.7, 4.8), (13.4, 5.6), (13.2, 5.6), (13.5, 8.1),
    (12.2, 6.8), (14.9, 7.7), (12.9, 7.0), (11.7, 7.3), (12.8, 6.6),
    (12.4, 6.3), (10.3, 6.9), (12.7, 6.2), (13.9, 7.3), (8.6, 4.6),
]
FRUITS = ([(p, "orange") for p in ORANGES]
          + [(p, "grapefruit") for p in GRAPEFRUITS])


def knn(query, k):
    nearest = sorted(FRUITS, key=lambda f: dist(f[0], query))[:k]
    oranges = sum(kind == "orange" for _, kind in nearest)
    vote = "orange" if oranges > k - oranges else "grapefruit"
    return f"{vote} ({oranges}x{k - oranges})"


for k in (1, 3, 5, 15):
    print(f"K={k}: {knn((12.0, 6.2), k)}")
```

```output
K=1: orange (1x0)
K=3: grapefruit (1x2)
K=5: grapefruit (1x4)
K=15: grapefruit (3x12)
```

```notes
7 = "The last orange is the stray one (12.2; 6.4), in the middle of the grapefruits. The new fruit lands right next to it."
19 = "Sorting everything is O(n log n). Ch. 3 does better."
26 = "K=1 copied the stray orange: overfitting. With K=15, half the fruits vote, including the far ones."
```

```go name=neighbors.go
package main

import (
	"cmp"
	"fmt"
	"math"
	"slices"
)

type Fruit struct {
	cm, color float64
	kind      string
}

const (
	orange     = "orange"
	grapefruit = "grapefruit"
)

var fruits = []Fruit{
	{9.7, 4.9, orange}, {9.8, 5.4, orange}, {10.8, 3.5, orange},
	{6.6, 4.0, orange}, {7.3, 4.7, orange}, {6.3, 3.8, orange},
	{7.5, 6.0, orange}, {5.6, 5.0, orange}, {6.2, 4.5, orange},
	{9.1, 2.2, orange}, {7.3, 3.5, orange}, {9.0, 3.4, orange},
	{9.7, 4.4, orange}, {9.7, 2.6, orange}, {10.2, 8.9, grapefruit},
	{12.7, 4.8, grapefruit}, {13.4, 5.6, grapefruit}, {13.2, 5.6, grapefruit},
	{13.5, 8.1, grapefruit}, {12.2, 6.8, grapefruit}, {14.9, 7.7, grapefruit},
	{12.9, 7.0, grapefruit}, {11.7, 7.3, grapefruit}, {12.8, 6.6, grapefruit},
	{12.4, 6.3, grapefruit}, {10.3, 6.9, grapefruit}, {12.7, 6.2, grapefruit},
	{13.9, 7.3, grapefruit}, {12.2, 6.4, orange}, {8.6, 4.6, grapefruit},
}

func dist(a, b Fruit) float64 {
	return math.Hypot(a.cm-b.cm, a.color-b.color)
}

func knn(q Fruit, k int) string {
	byDist := slices.Clone(fruits)
	slices.SortStableFunc(byDist, func(a, b Fruit) int {
		return cmp.Compare(dist(a, q), dist(b, q))
	})
	oranges := 0
	for _, f := range byDist[:k] {
		if f.kind == orange {
			oranges++
		}
	}
	others := k - oranges
	vote := grapefruit
	if oranges > others {
		vote = orange
	}
	return fmt.Sprintf("%s (%dx%d)", vote, oranges, others)
}

func main() {
	newFruit := Fruit{cm: 12.0, color: 6.2}
	for _, k := range []int{1, 3, 5, 15} {
		fmt.Printf("K=%d: %s\n", k, knn(newFruit, k))
	}
}
```

```output
K=1: orange (1x0)
K=3: grapefruit (1x2)
K=5: grapefruit (1x4)
K=15: grapefruit (3x12)
```

```notes
30 = "The stray orange (12.2; 6.4), among the grapefruits. The new fruit lands right next to it."
39 = "Sorting everything is O(n log n). Ch. 3 does better."
59 = "K=1 copied the stray orange: overfitting. With K=15, half of the fruits vote, the far ones too."
```

```typescript name=neighbors.ts
type Kind = "orange" | "grapefruit";
type Point = [cm: number, redness: number];
type Fruit = { at: Point; kind: Kind };

const label = (kind: Kind, points: Point[]): Fruit[] =>
  points.map((at) => ({ at, kind }));

const fruits: Fruit[] = [
  ...label("orange", [
    [9.7, 4.9], [9.8, 5.4], [10.8, 3.5], [6.6, 4.0], [7.3, 4.7],
    [6.3, 3.8], [7.5, 6.0], [5.6, 5.0], [6.2, 4.5], [9.1, 2.2],
    [7.3, 3.5], [9.0, 3.4], [9.7, 4.4], [9.7, 2.6], [12.2, 6.4],
  ]),
  ...label("grapefruit", [
    [10.2, 8.9], [12.7, 4.8], [13.4, 5.6], [13.2, 5.6], [13.5, 8.1],
    [12.2, 6.8], [14.9, 7.7], [12.9, 7.0], [11.7, 7.3], [12.8, 6.6],
    [12.4, 6.3], [10.3, 6.9], [12.7, 6.2], [13.9, 7.3], [8.6, 4.6],
  ]),
];

function knn([cm, redness]: Point, k: number): string {
  const dist = ({ at }: Fruit) => Math.hypot(at[0] - cm, at[1] - redness);
  const nearest = fruits.toSorted((a, b) => dist(a) - dist(b)).slice(0, k);
  const oranges = nearest.filter((f) => f.kind === "orange").length;
  const vote: Kind = oranges > k - oranges ? "orange" : "grapefruit";
  return `${vote} (${oranges}x${k - oranges})`;
}

for (const k of [1, 3, 5, 15]) {
  console.log(`K=${k}: ${knn([12.0, 6.2], k)}`);
}
```

```output
K=1: orange (1x0)
K=3: grapefruit (1x2)
K=5: grapefruit (1x4)
K=15: grapefruit (3x12)
```

```notes
12 = "The last orange is the stray one (12.2; 6.4), in the middle of the grapefruits. The new fruit lands right next to it."
23 = "Sorting everything is O(n log n). Ch. 3 does better."
29 = "K=1 copied the stray orange: overfitting. With K=15, half the fruits vote, including the far ones."
```

```kotlin name=neighbors.kt
import kotlin.math.hypot

data class Fruit(val cm: Double, val color: Double, val type: String)

fun o(c: Double, r: Double) = Fruit(c, r, "orange")
fun g(c: Double, r: Double) = Fruit(c, r, "grapefruit")

val fruits = listOf(
    o(9.7, 4.9), o(9.8, 5.4), o(10.8, 3.5),
    o(6.6, 4.0), o(7.3, 4.7), o(6.3, 3.8),
    o(7.5, 6.0), o(5.6, 5.0), o(6.2, 4.5),
    o(9.1, 2.2), o(7.3, 3.5), o(9.0, 3.4),
    o(9.7, 4.4), o(9.7, 2.6), g(10.2, 8.9),
    g(12.7, 4.8), g(13.4, 5.6), g(13.2, 5.6),
    g(13.5, 8.1), g(12.2, 6.8), g(14.9, 7.7),
    g(12.9, 7.0), g(11.7, 7.3), g(12.8, 6.6),
    g(12.4, 6.3), g(10.3, 6.9), g(12.7, 6.2),
    g(13.9, 7.3), o(12.2, 6.4), g(8.6, 4.6),
)

fun dist(a: Fruit, b: Fruit) = hypot(a.cm - b.cm, a.color - b.color)

fun knn(query: Fruit, k: Int): String {
    val nearest = fruits.sortedBy { dist(it, query) }.take(k)
    val nOrange = nearest.count { it.type == "orange" }
    val vote = if (nOrange > k - nOrange) "orange" else "grapefruit"
    return "$vote (${nOrange}x${k - nOrange})"
}

fun main() {
    val newFruit = Fruit(12.0, 6.2, "?")
    for (k in listOf(1, 3, 5, 15))
        println("K=$k: ${knn(newFruit, k)}")
}
```

```output
K=1: orange (1x0)
K=3: grapefruit (1x2)
K=5: grapefruit (1x4)
K=15: grapefruit (3x12)
```

```notes
18 = "On this line, (12.2; 6.4) is the stray orange, in the middle of the grapefruits. The new fruit lands right next to it."
24 = "Sorting everything is O(n log n). Ch. 3 does better."
32 = "K=1 copied the stray orange: overfitting. With K=15, half the fruits vote, including the far ones."
```

```ruby name=neighbors.rb
ORANGES = [
  [9.7, 4.9], [9.8, 5.4], [10.8, 3.5], [6.6, 4.0], [7.3, 4.7],
  [6.3, 3.8], [7.5, 6.0], [5.6, 5.0], [6.2, 4.5], [9.1, 2.2],
  [7.3, 3.5], [9.0, 3.4], [9.7, 4.4], [9.7, 2.6], [12.2, 6.4]
].freeze
GRAPEFRUITS = [
  [10.2, 8.9], [12.7, 4.8], [13.4, 5.6], [13.2, 5.6], [13.5, 8.1],
  [12.2, 6.8], [14.9, 7.7], [12.9, 7.0], [11.7, 7.3], [12.8, 6.6],
  [12.4, 6.3], [10.3, 6.9], [12.7, 6.2], [13.9, 7.3], [8.6, 4.6]
].freeze
FRUITS = (ORANGES.map { [it, :orange] } +
          GRAPEFRUITS.map { [it, :grapefruit] }).freeze

def knn(query, count)
  x, y = query
  nearest = FRUITS.sort_by { |(cm, color), _| Math.hypot(cm - x, color - y) }
                  .first(count)
  oranges = nearest.count { |_, type| type == :orange }
  vote = oranges > count - oranges ? "orange" : "grapefruit"
  "#{vote} (#{oranges}x#{count - oranges})"
end

[1, 3, 5, 15].each { puts "K=#{it}: #{knn([12.0, 6.2], it)}" }
```

```output
K=1: orange (1x0)
K=3: grapefruit (1x2)
K=5: grapefruit (1x4)
K=15: grapefruit (3x12)
```

```notes
4 = "On this line, (12.2, 6.4) is the stray orange among the grapefruits. The new fruit lands right next to it."
16 = "Sorting everything is O(n log n). Ch. 3 does better."
23 = "K=1 copied the stray orange: overfitting. With K=15, half the fruits vote, even the far ones."
```

```cpp name=neighbors.cpp
#include <algorithm>
#include <cmath>
#include <print>
#include <string>
#include <vector>

struct Fruit {
    double cm;
    double color;
    std::string type;
};

Fruit o(double c, double r) { return {c, r, "orange"}; }
Fruit g(double c, double r) { return {c, r, "grapefruit"}; }

const std::vector<Fruit> fruits = {
    o(9.7, 4.9),  o(9.8, 5.4),  o(10.8, 3.5), o(6.6, 4.0),  o(7.3, 4.7),  o(6.3, 3.8),
    o(7.5, 6.0),  o(5.6, 5.0),  o(6.2, 4.5),  o(9.1, 2.2),  o(7.3, 3.5),  o(9.0, 3.4),
    o(9.7, 4.4),  o(9.7, 2.6),  g(10.2, 8.9), g(12.7, 4.8), g(13.4, 5.6), g(13.2, 5.6),
    g(13.5, 8.1), g(12.2, 6.8), g(14.9, 7.7), g(12.9, 7.0), g(11.7, 7.3), g(12.8, 6.6),
    g(12.4, 6.3), g(10.3, 6.9), g(12.7, 6.2), g(13.9, 7.3), o(12.2, 6.4), g(8.6, 4.6)};

double dist(const Fruit& a, const Fruit& b) { return std::hypot(a.cm - b.cm, a.color - b.color); }

std::string knn(const Fruit& q, int k) {
    auto sorted = fruits;
    std::ranges::stable_sort(sorted, {}, [&](const Fruit& f) { return dist(f, q); });
    int n_orange = 0;
    for (int i = 0; i < k; ++i) {
        if (sorted[i].type == "orange")
            ++n_orange;
    }
    const int n_grapefruit = k - n_orange;
    const std::string winner = n_orange > n_grapefruit ? "orange" : "grapefruit";
    return winner + " (" + std::to_string(n_orange) + "x" + std::to_string(n_grapefruit) + ")";
}

int main() {
    const Fruit new_fruit{12.0, 6.2, "?"};
    for (int k : {1, 3, 5, 15}) {
        std::println("K={}: {}", k, knn(new_fruit, k));
    }
}
```

```output
K=1: orange (1x0)
K=3: grapefruit (1x2)
K=5: grapefruit (1x4)
K=15: grapefruit (3x12)
```

```notes
21 = "The stray orange (12.2; 6.4), in the middle of the grapefruits. The new fruit lands right next to it."
27 = "Sorting everything is O(n log n). Ch. 3 does better."
40 = "K=1 copied the stray orange: overfitting. With K=15, half the fruits vote, including the far ones."
```

# The ruler decides who is a neighbor

- The distance adds differences, so the feature with the larger range rules: cm to mm changes the neighbor unless I normalize.
- I normalize with min-max or standardization; min, max and mean come from training and are reused in the query.
- Euclidean measures intensity; cosine measures only the pattern, which is why it is the default for text embeddings.

## ideia.md

```md
# The ruler decides who is a neighbor
The distance **adds up** the differences of each feature.
The one with the larger range **dominates** the sum, just because its number is bigger.
**Normalizing** gives fair weight: each feature in the same range.
Min-max: `(x - min) / (max - min)`, from 0 to 1. Standardization: `(x - mean) / deviation`.
```

```notes
2 = "Manhattan adds the absolute values, no root. It usually agrees with Euclidean, same scale problem."
4 = "Min and max come from the history and are stored: the query reuses them, or the ruler changes with every request."
```

```panel
kind = "table"
title = "Two fruits that differ by 2 cm and 5 of redness"
header = ["Size in", "Δ size", "Δ color", "Who rules"]
rows = [
  ["cm", "2", "5", "color weighs more"],
  ["mm", "20", "5", "size rules"],
  ["normalized", "≈ 0.17", "≈ 0.56", "fair weight"],
]
```

## Scale.java

```java
import java.util.*;
import java.util.function.DoubleUnaryOperator;

public class Scale {
    // {size cm, redness 0-10, 1 = orange}
    static final double[][] F = {
        {9.7, 4.9, 1}, {9.8, 5.4, 1}, {10.8, 3.5, 1},
        {6.6, 4.0, 1}, {7.3, 4.7, 1}, {6.3, 3.8, 1},
        {7.5, 6.0, 1}, {5.6, 5.0, 1}, {6.2, 4.5, 1},
        {9.1, 2.2, 1}, {7.3, 3.5, 1}, {9.0, 3.4, 1},
        {9.7, 4.4, 1}, {9.7, 2.6, 1}, {10.2, 8.9, 0},
        {12.7, 4.8, 0}, {13.4, 5.6, 0}, {13.2, 5.6, 0},
        {13.5, 8.1, 0}, {12.2, 6.8, 0}, {14.9, 7.7, 0},
        {12.9, 7.0, 0}, {11.7, 7.3, 0}, {12.8, 6.6, 0},
        {12.4, 6.3, 0}, {10.3, 6.9, 0}, {12.7, 6.2, 0},
        {13.9, 7.3, 0}, {12.2, 6.4, 1}, {8.6, 4.6, 0},
    };

    // fx, fy: transform each feature
    static String knn(double[] q, int k,
            DoubleUnaryOperator fx,
            DoubleUnaryOperator fy) {
        double qx = fx.applyAsDouble(q[0]);
        double qy = fy.applyAsDouble(q[1]);
        var sorted = new ArrayList<>(List.of(F));
        sorted.sort(Comparator.comparingDouble(f ->
            Math.hypot(fx.applyAsDouble(f[0]) - qx,
                       fy.applyAsDouble(f[1]) - qy)));
        int nOrange = 0;
        for (double[] f : sorted.subList(0, k))
            nOrange += (int) f[2];
        return (nOrange > k - nOrange ? "orange" : "grapefruit")
            + " (" + nOrange + "x" + (k - nOrange) + ")";
    }

    static DoubleUnaryOperator minMax(int i) {
        double min = Double.MAX_VALUE, max = -min;
        for (double[] f : F) {
            min = Math.min(min, f[i]);
            max = Math.max(max, f[i]);
        }
        double lo = min, span = max - min;
        return x -> (x - lo) / span;
    }

    public static void main(String[] a) {
        double[] fruit = {9.0, 8.0};
        DoubleUnaryOperator same = x -> x;
        System.out.println("cm:   " + knn(fruit, 5,
            same, same));
        System.out.println("mm:   " + knn(fruit, 5,
            x -> x * 10, same));
        System.out.println("norm: " + knn(fruit, 5,
            minMax(0), minMax(1)));
    }
}
```

```output
cm:   grapefruit (2x3)
mm:   orange (4x1)
norm: grapefruit (1x4)
```

```notes
38 = "Min and max come from the known fruits, the history. The query fruit goes through the same ruler."
52 = "Nothing changed in the fruit, only the unit, and the answer flipped."
```

```rust name=scale.rs
// {size cm, redness 0-10, 1 = orange}
const F: [[f64; 3]; 30] = [
    [9.7, 4.9, 1.0], [9.8, 5.4, 1.0], [10.8, 3.5, 1.0],
    [6.6, 4.0, 1.0], [7.3, 4.7, 1.0], [6.3, 3.8, 1.0],
    [7.5, 6.0, 1.0], [5.6, 5.0, 1.0], [6.2, 4.5, 1.0],
    [9.1, 2.2, 1.0], [7.3, 3.5, 1.0], [9.0, 3.4, 1.0],
    [9.7, 4.4, 1.0], [9.7, 2.6, 1.0], [10.2, 8.9, 0.0],
    [12.7, 4.8, 0.0], [13.4, 5.6, 0.0], [13.2, 5.6, 0.0],
    [13.5, 8.1, 0.0], [12.2, 6.8, 0.0], [14.9, 7.7, 0.0],
    [12.9, 7.0, 0.0], [11.7, 7.3, 0.0], [12.8, 6.6, 0.0],
    [12.4, 6.3, 0.0], [10.3, 6.9, 0.0], [12.7, 6.2, 0.0],
    [13.9, 7.3, 0.0], [12.2, 6.4, 1.0], [8.6, 4.6, 0.0],
];

// fx, fy: transform each feature
fn knn(q: [f64; 2], k: usize, fx: impl Fn(f64) -> f64, fy: impl Fn(f64) -> f64) -> String {
    let (qx, qy) = (fx(q[0]), fy(q[1]));
    let dist = |f: &[f64; 3]| (fx(f[0]) - qx).hypot(fy(f[1]) - qy);
    let mut sorted = F.to_vec();
    sorted.sort_by(|a, b| dist(a).total_cmp(&dist(b)));
    let n_orange = sorted[..k].iter().filter(|f| f[2] == 1.0).count();
    let vote = if n_orange > k - n_orange { "orange" } else { "grapefruit" };
    format!("{vote} ({n_orange}x{})", k - n_orange)
}

fn min_max(i: usize) -> impl Fn(f64) -> f64 {
    let min = F.iter().map(|f| f[i]).fold(f64::MAX, f64::min);
    let max = F.iter().map(|f| f[i]).fold(f64::MIN, f64::max);
    move |x| (x - min) / (max - min)
}

fn main() {
    let fruit = [9.0, 8.0];
    let same = |x: f64| x;
    println!("cm:   {}", knn(fruit, 5, same, same));
    println!("mm:   {}", knn(fruit, 5, |x| x * 10.0, same));
    println!("norm: {}", knn(fruit, 5, min_max(0), min_max(1)));
}
```

```output
cm:   grapefruit (2x3)
mm:   orange (4x1)
norm: grapefruit (1x4)
```

```notes
27 = "Min and max come from the known fruits, the history. The query fruit goes through the same ruler."
36 = "Nothing changed in the fruit, only the unit, and the answer flipped."
```

```python name=scale.py
from math import dist

# (size cm, redness 0-10)
ORANGES = [
    (9.7, 4.9), (9.8, 5.4), (10.8, 3.5), (6.6, 4.0), (7.3, 4.7),
    (6.3, 3.8), (7.5, 6.0), (5.6, 5.0), (6.2, 4.5), (9.1, 2.2),
    (7.3, 3.5), (9.0, 3.4), (9.7, 4.4), (9.7, 2.6), (12.2, 6.4),
]
GRAPEFRUITS = [
    (10.2, 8.9), (12.7, 4.8), (13.4, 5.6), (13.2, 5.6), (13.5, 8.1),
    (12.2, 6.8), (14.9, 7.7), (12.9, 7.0), (11.7, 7.3), (12.8, 6.6),
    (12.4, 6.3), (10.3, 6.9), (12.7, 6.2), (13.9, 7.3), (8.6, 4.6),
]
FRUITS = ([(p, "orange") for p in ORANGES]
          + [(p, "grapefruit") for p in GRAPEFRUITS])


def knn(query, k, rulers):
    def measure(point):
        return tuple(ruler(x) for ruler, x in zip(rulers, point))

    target = measure(query)
    nearest = sorted(FRUITS, key=lambda f: dist(measure(f[0]), target))[:k]
    oranges = sum(kind == "orange" for _, kind in nearest)
    vote = "orange" if oranges > k - oranges else "grapefruit"
    return f"{vote} ({oranges}x{k - oranges})"


def min_max(column):
    low, high = min(column), max(column)
    return lambda x: (x - low) / (high - low)


def same(x):
    return x


sizes, colors = zip(*(point for point, _ in FRUITS))
fruit = (9.0, 8.0)
print("cm:  ", knn(fruit, 5, (same, same)))
print("mm:  ", knn(fruit, 5, (lambda x: x * 10, same)))
print("norm:", knn(fruit, 5, (min_max(sizes), min_max(colors))))
```

```output
cm:   grapefruit (2x3)
mm:   orange (4x1)
norm: grapefruit (1x4)
```

```notes
30 = "Min and max come from the known fruits, the history. The query fruit goes through the same ruler."
41 = "Nothing changed in the fruit, only the unit, and the answer flipped."
```

```go name=scale.go
package main

import (
	"cmp"
	"fmt"
	"math"
	"slices"
)

// {size cm, redness 0-10, 1 = orange}
var F = [][3]float64{
	{9.7, 4.9, 1}, {9.8, 5.4, 1}, {10.8, 3.5, 1},
	{6.6, 4.0, 1}, {7.3, 4.7, 1}, {6.3, 3.8, 1},
	{7.5, 6.0, 1}, {5.6, 5.0, 1}, {6.2, 4.5, 1},
	{9.1, 2.2, 1}, {7.3, 3.5, 1}, {9.0, 3.4, 1},
	{9.7, 4.4, 1}, {9.7, 2.6, 1}, {10.2, 8.9, 0},
	{12.7, 4.8, 0}, {13.4, 5.6, 0}, {13.2, 5.6, 0},
	{13.5, 8.1, 0}, {12.2, 6.8, 0}, {14.9, 7.7, 0},
	{12.9, 7.0, 0}, {11.7, 7.3, 0}, {12.8, 6.6, 0},
	{12.4, 6.3, 0}, {10.3, 6.9, 0}, {12.7, 6.2, 0},
	{13.9, 7.3, 0}, {12.2, 6.4, 1}, {8.6, 4.6, 0},
}

// fx, fy: transform each feature
func knn(q [2]float64, k int, fx, fy func(float64) float64) string {
	qx, qy := fx(q[0]), fy(q[1])
	dist := func(f [3]float64) float64 {
		return math.Hypot(fx(f[0])-qx, fy(f[1])-qy)
	}
	byDist := slices.Clone(F)
	slices.SortStableFunc(byDist, func(a, b [3]float64) int {
		return cmp.Compare(dist(a), dist(b))
	})
	oranges := 0
	for _, f := range byDist[:k] {
		oranges += int(f[2])
	}
	vote := "grapefruit"
	if oranges > k-oranges {
		vote = "orange"
	}
	return fmt.Sprintf("%s (%dx%d)", vote, oranges, k-oranges)
}

func minMax(i int) func(float64) float64 {
	lo, hi := F[0][i], F[0][i]
	for _, f := range F {
		lo = min(lo, f[i])
		hi = max(hi, f[i])
	}
	span := hi - lo
	return func(x float64) float64 { return (x - lo) / span }
}

func main() {
	fruit := [2]float64{9.0, 8.0}
	same := func(x float64) float64 { return x }
	mm := func(x float64) float64 { return x * 10 }
	fmt.Println("cm:  ", knn(fruit, 5, same, same))
	fmt.Println("mm:  ", knn(fruit, 5, mm, same))
	fmt.Println("norm:", knn(fruit, 5, minMax(0), minMax(1)))
}
```

```output
cm:   grapefruit (2x3)
mm:   orange (4x1)
norm: grapefruit (1x4)
```

```notes
45 = "Min and max come from history; the query uses the same ruler."
60 = "Only the unit changed, and the answer flipped."
```

```typescript name=scale.ts
// [size cm, redness 0-10, 1 = orange]
type Row = [cm: number, redness: number, orange: 0 | 1];
const known: Row[] = [
  [9.7, 4.9, 1], [9.8, 5.4, 1], [10.8, 3.5, 1],
  [6.6, 4.0, 1], [7.3, 4.7, 1], [6.3, 3.8, 1],
  [7.5, 6.0, 1], [5.6, 5.0, 1], [6.2, 4.5, 1],
  [9.1, 2.2, 1], [7.3, 3.5, 1], [9.0, 3.4, 1],
  [9.7, 4.4, 1], [9.7, 2.6, 1], [10.2, 8.9, 0],
  [12.7, 4.8, 0], [13.4, 5.6, 0], [13.2, 5.6, 0],
  [13.5, 8.1, 0], [12.2, 6.8, 0], [14.9, 7.7, 0],
  [12.9, 7.0, 0], [11.7, 7.3, 0], [12.8, 6.6, 0],
  [12.4, 6.3, 0], [10.3, 6.9, 0], [12.7, 6.2, 0],
  [13.9, 7.3, 0], [12.2, 6.4, 1], [8.6, 4.6, 0],
];

type Ruler = (x: number) => number;

function knn(q: [number, number], k: number, fx: Ruler, fy: Ruler) {
  const dist = (r: Row) =>
    Math.hypot(fx(r[0]) - fx(q[0]), fy(r[1]) - fy(q[1]));
  const oranges = known
    .toSorted((a, b) => dist(a) - dist(b))
    .slice(0, k)
    .reduce((sum, r) => sum + r[2], 0);
  const vote = oranges > k - oranges ? "orange" : "grapefruit";
  return `${vote} (${oranges}x${k - oranges})`;
}

function minMax(column: 0 | 1): Ruler {
  const values = known.map((r) => r[column]);
  const low = Math.min(...values);
  const range = Math.max(...values) - low;
  return (x) => (x - low) / range;
}

const fruit: [number, number] = [9.0, 8.0];
const same: Ruler = (x) => x;
console.log("cm:  ", knn(fruit, 5, same, same));
console.log("mm:  ", knn(fruit, 5, (x) => x * 10, same));
console.log("norm:", knn(fruit, 5, minMax(0), minMax(1)));
```

```output
cm:   grapefruit (2x3)
mm:   orange (4x1)
norm: grapefruit (1x4)
```

```notes
30 = "Min and max come from history; the query uses the same ruler."
39 = "Only the unit changed, and the answer flipped."
```

```kotlin name=scale.kt
import kotlin.math.hypot

// {size cm, redness 0-10, is it an orange?}
data class Known(val size: Double, val color: Double, val isOrange: Boolean)

val known = listOf(
    Known(9.7, 4.9, true), Known(9.8, 5.4, true),
    Known(10.8, 3.5, true), Known(6.6, 4.0, true),
    Known(7.3, 4.7, true), Known(6.3, 3.8, true),
    Known(7.5, 6.0, true), Known(5.6, 5.0, true),
    Known(6.2, 4.5, true), Known(9.1, 2.2, true),
    Known(7.3, 3.5, true), Known(9.0, 3.4, true),
    Known(9.7, 4.4, true), Known(9.7, 2.6, true),
    Known(10.2, 8.9, false), Known(12.7, 4.8, false),
    Known(13.4, 5.6, false), Known(13.2, 5.6, false),
    Known(13.5, 8.1, false), Known(12.2, 6.8, false),
    Known(14.9, 7.7, false), Known(12.9, 7.0, false),
    Known(11.7, 7.3, false), Known(12.8, 6.6, false),
    Known(12.4, 6.3, false), Known(10.3, 6.9, false),
    Known(12.7, 6.2, false), Known(13.9, 7.3, false),
    Known(12.2, 6.4, true), Known(8.6, 4.6, false),
)

typealias Ruler = (Double) -> Double

// fx, fy: transform each feature
fun knn(query: Pair<Double, Double>, k: Int, fx: Ruler, fy: Ruler): String {
    val (x, y) = query
    val nOrange = known
        .sortedBy { hypot(fx(it.size) - fx(x), fy(it.color) - fy(y)) }
        .take(k)
        .count { it.isOrange }
    val vote = if (nOrange > k - nOrange) "orange" else "grapefruit"
    return "$vote (${nOrange}x${k - nOrange})"
}

fun minMax(values: List<Double>): Ruler {
    val lo = values.min()
    val span = values.max() - lo
    return { (it - lo) / span }
}

fun main() {
    val fruit = 9.0 to 8.0
    val same: Ruler = { it }
    val bySize = minMax(known.map { it.size })
    val byColor = minMax(known.map { it.color })
    println("cm:   " + knn(fruit, 5, same, same))
    println("mm:   " + knn(fruit, 5, { it * 10 }, same))
    println("norm: " + knn(fruit, 5, bySize, byColor))
}
```

```output
cm:   grapefruit (2x3)
mm:   orange (4x1)
norm: grapefruit (1x4)
```

```notes
46 = "Min and max come from history."
49 = "Only the unit changed."
```

```ruby name=scale.rb
# [size cm, redness 0-10]
ORANGES = [
  [9.7, 4.9], [9.8, 5.4], [10.8, 3.5], [6.6, 4.0], [7.3, 4.7],
  [6.3, 3.8], [7.5, 6.0], [5.6, 5.0], [6.2, 4.5], [9.1, 2.2],
  [7.3, 3.5], [9.0, 3.4], [9.7, 4.4], [9.7, 2.6], [12.2, 6.4]
].freeze
GRAPEFRUITS = [
  [10.2, 8.9], [12.7, 4.8], [13.4, 5.6], [13.2, 5.6], [13.5, 8.1],
  [12.2, 6.8], [14.9, 7.7], [12.9, 7.0], [11.7, 7.3], [12.8, 6.6],
  [12.4, 6.3], [10.3, 6.9], [12.7, 6.2], [13.9, 7.3], [8.6, 4.6]
].freeze
FRUITS = (ORANGES.map { [it, :orange] } +
          GRAPEFRUITS.map { [it, :grapefruit] }).freeze

def neighbors(query, count, rulers)
  measure = ->(point) { rulers.zip(point).map { |ruler, x| ruler.call(x) } }
  x, y = measure.call(query)
  FRUITS.sort_by do |point, _|
    a, b = measure.call(point)
    Math.hypot(a - x, b - y)
  end.first(count)
end

def knn(query, count, rulers)
  nearest = neighbors(query, count, rulers)
  oranges = nearest.count { |_, type| type == :orange }
  vote = oranges > count - oranges ? "orange" : "grapefruit"
  "#{vote} (#{oranges}x#{count - oranges})"
end

def min_max(column)
  low, high = column.minmax
  ->(x) { (x - low) / (high - low) }
end

same = ->(x) { x }
sizes, colors = FRUITS.map(&:first).transpose
fruit = [9.0, 8.0]
puts "cm:   #{knn(fruit, 5, [same, same])}"
puts "mm:   #{knn(fruit, 5, [->(x) { x * 10 }, same])}"
puts "norm: #{knn(fruit, 5, [min_max(sizes), min_max(colors)])}"
```

```output
cm:   grapefruit (2x3)
mm:   orange (4x1)
norm: grapefruit (1x4)
```

```notes
32 = "Minimum and maximum come from the history."
40 = "Only the unit changed."
```

```cpp name=scale.cpp
#include <algorithm>
#include <cmath>
#include <functional>
#include <print>
#include <string>
#include <vector>

// {size cm, redness 0-10, 1 = orange}
struct Row {
    double x, y;
    int orange;
};

const std::vector<Row> data = {
    {9.7, 4.9, 1},  {9.8, 5.4, 1},  {10.8, 3.5, 1}, {6.6, 4.0, 1},  {7.3, 4.7, 1},  {6.3, 3.8, 1},
    {7.5, 6.0, 1},  {5.6, 5.0, 1},  {6.2, 4.5, 1},  {9.1, 2.2, 1},  {7.3, 3.5, 1},  {9.0, 3.4, 1},
    {9.7, 4.4, 1},  {9.7, 2.6, 1},  {10.2, 8.9, 0}, {12.7, 4.8, 0}, {13.4, 5.6, 0}, {13.2, 5.6, 0},
    {13.5, 8.1, 0}, {12.2, 6.8, 0}, {14.9, 7.7, 0}, {12.9, 7.0, 0}, {11.7, 7.3, 0}, {12.8, 6.6, 0},
    {12.4, 6.3, 0}, {10.3, 6.9, 0}, {12.7, 6.2, 0}, {13.9, 7.3, 0}, {12.2, 6.4, 1}, {8.6, 4.6, 0}};

using Transform = std::function<double(double)>;

// fx, fy: transform each feature
std::string knn(double x, double y, int k, const Transform& fx, const Transform& fy) {
    const double qx = fx(x);
    const double qy = fy(y);
    auto sorted = data;
    auto distance = [&](const Row& f) { return std::hypot(fx(f.x) - qx, fy(f.y) - qy); };
    std::ranges::stable_sort(sorted, {}, distance);
    int n_orange = 0;
    for (int i = 0; i < k; ++i)
        n_orange += sorted[i].orange;
    const std::string winner = n_orange > k - n_orange ? "orange" : "grapefruit";
    return winner + " (" + std::to_string(n_orange) + "x" + std::to_string(k - n_orange) + ")";
}

Transform min_max(double Row::* feature) {
    const auto [lo, hi] = std::ranges::minmax(data, {}, feature);
    const double min = lo.*feature;
    const double span = hi.*feature - min;
    return [=](double v) { return (v - min) / span; };
}

int main() {
    const Transform same = [](double v) { return v; };
    std::println("cm:   {}", knn(9.0, 8.0, 5, same, same));
    std::println("mm:   {}", knn(9.0, 8.0, 5, [](double v) { return v * 10; }, same));
    std::println("norm: {}", knn(9.0, 8.0, 5, min_max(&Row::x), min_max(&Row::y)));
}
```

```output
cm:   grapefruit (2x3)
mm:   orange (4x1)
norm: grapefruit (1x4)
```

```notes
38 = "Min and max come from the known fruits, the history. The query fruit goes through the same ruler."
47 = "Nothing changed in the fruit, only the unit, and the answer flipped."
```

## incidente-similares.log

{{quiz:c2-incident-1}}

## cosseno.md

```md
# Same pattern, different intensity
**Cosine** = dot product / (length × length). 1 = same pattern.
It ignores intensity: Pinky gives low ratings, but likes the same things.
It is the default for text **embeddings**: the meaning is in the direction of the vector.
```

```panel
kind = "table"
title = "Pinky, seen from Priyanka (K = 5)"
caption = "By the ruler she looks far; by the pattern, she is a neighbor."
header = ["Measure", "Value", "Position", "Predicted rating"]
rows = [
  ["distance", "2.65", "6th: left out", "4.20"],
  ["cosine", "0.986", "4th: in", "3.80"],
]
```

# The best K without sorting everything

- Each query measures n distances in d dimensions, O(n·d), with no training phase: KNN is a lazy learner.
- For the K smallest, a max-heap of size K, with the worst of the best on top: O(n log K) time and O(K) memory.
- I compare the squared distance, because the root does not change the order; and Java's PriorityQueue is a min-heap, so I reverse the comparator.

## ideia.md

```md
# The best K without sorting everything
Each query measures every distance: **O(n·d)**. There is no training; the cost sits in the question.
Sorting everything, O(n log n), is waste: you only want the K smallest.
**Max-heap** of size K: `offer` each one; went past K, `poll`.
Compare the **squared distance**: the root does not change the order.
```

```notes
2 = "20 thousand products × 16 features ≈ 320 thousand calculations: fits in a request. Tens of millions of vectors, no."
4 = "Top = the farthest among the chosen: it is cheap to find out who leaves."
```

```panel
kind = "bars"
title = "n = 1 million, K = 5"
caption = "With a small K, log K is almost nothing. Quickselect does O(n) on average if it may reorder the input: stays in the extra."
unit = "million comparisons"
items = [
  { label = "sort everything (n log₂ n)", value = 20.0, color = "erro", text = "≈ 20" },
  { label = "heap of 5 (n log₂ K)", value = 2.3, color = "ok", text = "≈ 2.3" },
]
```

## NeighborsHeap.java

```java
import java.util.Locale;
import java.util.PriorityQueue;

public class NeighborsHeap {
    record Fruit(double cm, double color,
                 String type) {}

    // the mystery fruit: 10.4 cm, redness 5.4
    static final double X = 10.4, Y = 5.4;

    // squared distance: no root, same order
    static double d2(Fruit f) {
        double dx = f.cm() - X, dy = f.color() - Y;
        return dx * dx + dy * dy;
    }

    public static void main(String[] args) {
        Locale.setDefault(Locale.US);
        Fruit[] known = {
            new Fruit(9.8, 5.4, "orange"),
            new Fruit(12.7, 6.2, "grapefruit"),
            new Fruit(9.7, 4.9, "orange"),
            new Fruit(9.7, 4.4, "orange"),
            new Fruit(10.3, 6.9, "grapefruit"),
            new Fruit(10.8, 3.5, "orange"),
        };
        int k = 5;
        // MAX heap: the farthest stays on top
        var heap = new PriorityQueue<Fruit>(
            (a, b) -> Double.compare(d2(b), d2(a)));
        for (Fruit f : known) {
            heap.offer(f);
            // went past k? the worst (the top) leaves
            if (heap.size() > k) heap.poll();
        }
        int oranges = 0;
        // leaves from the farthest to the nearest
        while (!heap.isEmpty()) {
            Fruit f = heap.poll();
            if (f.type().equals("orange")) oranges++;
            System.out.printf("%s at %.2f%n",
                f.type(), Math.sqrt(d2(f)));
        }
        System.out.println("votes: " + oranges
            + " orange x " + (k - oranges)
            + " grapefruit");
    }
}
```

```output
orange at 1.94
grapefruit at 1.50
orange at 1.22
orange at 0.86
orange at 0.60
votes: 4 orange x 1 grapefruit
```

```notes
12 = "No Math.sqrt: if a < b, √a < √b. The root only comes in to print."
30 = "b before a: the reversed comparator puts the largest on top."
38 = "Leaves from the farthest to the nearest: it is the max-heap order."
```

```rust name=neighbors_heap.rs
use std::cmp::Ordering;
use std::collections::BinaryHeap;

// the mystery fruit: 10.4 cm, redness 5.4
const X: f64 = 10.4;
const Y: f64 = 5.4;

struct Fruit {
    cm: f64,
    color: f64,
    kind: &'static str,
}

// squared distance: no root, same order
fn d2(f: &Fruit) -> f64 {
    let dx = f.cm - X;
    let dy = f.color - Y;
    dx * dx + dy * dy
}

// f64 is not Ord: the heap order is the distance order
impl PartialEq for Fruit {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}
impl Eq for Fruit {}
impl PartialOrd for Fruit {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Fruit {
    fn cmp(&self, o: &Self) -> Ordering {
        d2(self).total_cmp(&d2(o))
    }
}

fn main() {
    let known = [
        Fruit { cm: 9.8, color: 5.4, kind: "orange" },
        Fruit { cm: 12.7, color: 6.2, kind: "grapefruit" },
        Fruit { cm: 9.7, color: 4.9, kind: "orange" },
        Fruit { cm: 9.7, color: 4.4, kind: "orange" },
        Fruit { cm: 10.3, color: 6.9, kind: "grapefruit" },
        Fruit { cm: 10.8, color: 3.5, kind: "orange" },
    ];
    let k = 5;
    // BinaryHeap is already a MAX heap: the farthest stays on top
    let mut heap = BinaryHeap::new();
    for f in known {
        heap.push(f);
        // went past k? the worst (the top) leaves
        if heap.len() > k {
            heap.pop();
        }
    }
    let mut oranges = 0;
    // leaves from the farthest to the nearest
    while let Some(f) = heap.pop() {
        if f.kind == "orange" {
            oranges += 1;
        }
        let d = d2(&f).sqrt();
        println!("{} at {}", f.kind, format!("{d:.2}"));
    }
    println!("votes: {oranges} orange x {} grapefruit", k - oranges);
}
```

```output
orange at 1.94
grapefruit at 1.50
orange at 1.22
orange at 0.86
orange at 0.60
votes: 4 orange x 1 grapefruit
```

```notes
14 = "No .sqrt(): if a < b, √a < √b. The root only comes in to print."
50 = "BinaryHeap is already a max-heap: no reversed comparator, the farthest stays on top."
60 = "Leaves from the farthest to the nearest: it is the max-heap order."
```

```python name=neighbors_heap.py
import heapq
from math import sqrt

# the mystery fruit: 10.4 cm, redness 5.4
X, Y = 10.4, 5.4
KNOWN = [
    (9.8, 5.4, "orange"), (12.7, 6.2, "grapefruit"),
    (9.7, 4.9, "orange"), (9.7, 4.4, "orange"),
    (10.3, 6.9, "grapefruit"), (10.8, 3.5, "orange"),
]
K = 5

# heapq is a min-heap: store -distance² so the farthest stays on top
heap = []
for cm, color, kind in KNOWN:
    d2 = (cm - X) ** 2 + (color - Y) ** 2  # no root, same order
    heapq.heappush(heap, (-d2, kind))
    if len(heap) > K:  # went past K? the worst (the top) leaves
        heapq.heappop(heap)

oranges = 0
while heap:  # leaves from the farthest to the nearest
    negative, kind = heapq.heappop(heap)
    oranges += kind == "orange"
    print(f"{kind} at {sqrt(-negative):.2f}")
print(f"votes: {oranges} orange x {K - oranges} grapefruit")
```

```output
orange at 1.94
grapefruit at 1.50
orange at 1.22
orange at 0.86
orange at 0.60
votes: 4 orange x 1 grapefruit
```

```notes
16 = "No square root: if a < b, √a < √b. The root only comes in to print."
17 = "The negative distance turns the min-heap into a max-heap: the farthest stays on top."
22 = "Leaves from the farthest to the nearest: it is the max-heap order."
```

```go name=neighbors_heap.go
package main

import (
	"container/heap"
	"fmt"
	"math"
	"strings"
)

type Fruit struct {
	cm, color float64
	kind      string
}

// the mystery fruit: 10.4 cm, redness 5.4
const X, Y = 10.4, 5.4

const separator = "."

// squared distance: no root, same order
func d2(f Fruit) float64 {
	dx, dy := f.cm-X, f.color-Y
	return dx*dx + dy*dy
}

// MAX heap: the farthest stays on top
type maxQueue []Fruit

func (h maxQueue) Len() int           { return len(h) }
func (h maxQueue) Less(i, j int) bool { return d2(h[i]) > d2(h[j]) }
func (h maxQueue) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *maxQueue) Push(x any)        { *h = append(*h, x.(Fruit)) }
func (h *maxQueue) Pop() any {
	old := *h
	last := old[len(old)-1]
	*h = old[:len(old)-1]
	return last
}

func main() {
	known := []Fruit{
		{9.8, 5.4, "orange"},
		{12.7, 6.2, "grapefruit"},
		{9.7, 4.9, "orange"},
		{9.7, 4.4, "orange"},
		{10.3, 6.9, "grapefruit"},
		{10.8, 3.5, "orange"},
	}
	k := 5
	queue := &maxQueue{}
	for _, f := range known {
		heap.Push(queue, f)
		// went past k? the worst (the top) leaves
		if queue.Len() > k {
			heap.Pop(queue)
		}
	}
	oranges := 0
	// leaves from the farthest to the nearest
	for queue.Len() > 0 {
		f := heap.Pop(queue).(Fruit)
		if f.kind == "orange" {
			oranges++
		}
		dist := fmt.Sprintf("%.2f", math.Sqrt(d2(f)))
		fmt.Printf("%s at %s\n", f.kind, strings.Replace(dist, ".", separator, 1))
	}
	fmt.Printf("votes: %d orange x %d grapefruit\n", oranges, k-oranges)
}
```

```output
orange at 1.94
grapefruit at 1.50
orange at 1.22
orange at 0.86
orange at 0.60
votes: 4 orange x 1 grapefruit
```

```notes
23 = "No math.Sqrt: if a < b, √a < √b. The root only comes in to print."
30 = "The > reverses the order: container/heap puts on top whoever Less says comes first, here the farthest."
61 = "Leaves from the farthest to the nearest: it is the max-heap order."
```

```typescript name=neighbors-heap.ts
type Fruit = { cm: number; redness: number; kind: "orange" | "grapefruit" };

// squared distance to the mystery fruit (10.4; 5.4)
const d2 = (f: Fruit) => (f.cm - 10.4) ** 2 + (f.redness - 5.4) ** 2;

// max-heap in an array: a parent is never nearer than its children
const heap: Fruit[] = [];
const farther = (i: number, j: number) => d2(heap[i]!) > d2(heap[j]!);
const swap = (i: number, j: number) => {
  [heap[i], heap[j]] = [heap[j]!, heap[i]!];
};

function offer(fruit: Fruit): void {
  let i = heap.push(fruit) - 1;
  for (let up = (i - 1) >> 1; i > 0 && farther(i, up); up = (i - 1) >> 1) {
    swap(i, up);
    i = up;
  }
}

function poll(): Fruit {
  swap(0, heap.length - 1);
  const top = heap.pop()!;
  for (let i = 0, next = 0; ; i = next) {
    for (const child of [2 * i + 1, 2 * i + 2]) {
      if (child < heap.length && farther(child, next)) next = child;
    }
    if (next === i) return top;
    swap(i, next);
  }
}

const known: Fruit[] = [
  { cm: 9.8, redness: 5.4, kind: "orange" },
  { cm: 12.7, redness: 6.2, kind: "grapefruit" },
  { cm: 9.7, redness: 4.9, kind: "orange" },
  { cm: 9.7, redness: 4.4, kind: "orange" },
  { cm: 10.3, redness: 6.9, kind: "grapefruit" },
  { cm: 10.8, redness: 3.5, kind: "orange" },
];
const k = 5;
for (const fruit of known) {
  offer(fruit);
  if (heap.length > k) poll(); // the farthest leaves
}

let oranges = 0;
while (heap.length > 0) {
  const fruit = poll();
  if (fruit.kind === "orange") oranges++;
  const distance = Math.sqrt(d2(fruit)).toFixed(2);
  console.log(`${fruit.kind} at ${distance}`);
}
console.log(`votes: ${oranges} orange x ${k - oranges} grapefruit`);
```

```output
orange at 1.94
grapefruit at 1.50
orange at 1.22
orange at 0.86
orange at 0.60
votes: 4 orange x 1 grapefruit
```

```notes
4 = "No Math.sqrt: if a < b, √a < √b. The root only comes in to print."
7 = "JavaScript has no built-in priority queue, so offer and poll are written here. heap[0] is the farthest."
48 = "Leaves from the farthest to the nearest: it is the max-heap order."
```

```kotlin name=neighbors_heap.kt
import java.util.Locale
import java.util.PriorityQueue
import kotlin.math.sqrt

data class Fruit(val cm: Double, val color: Double, val type: String)

// the mystery fruit: 10.4 cm, redness 5.4
const val X = 10.4
const val Y = 5.4

// squared distance: no root, same order
fun d2(f: Fruit): Double {
    val dx = f.cm - X
    val dy = f.color - Y
    return dx * dx + dy * dy
}

fun main() {
    val known = listOf(
        Fruit(9.8, 5.4, "orange"),
        Fruit(12.7, 6.2, "grapefruit"),
        Fruit(9.7, 4.9, "orange"),
        Fruit(9.7, 4.4, "orange"),
        Fruit(10.3, 6.9, "grapefruit"),
        Fruit(10.8, 3.5, "orange"),
    )
    val k = 5
    // MAX heap: the farthest stays on top
    val heap = PriorityQueue<Fruit>(compareByDescending { d2(it) })
    for (f in known) {
        heap.add(f)
        // went past k? the worst (the top) leaves
        if (heap.size > k) heap.poll()
    }
    var oranges = 0
    // leaves from the farthest to the nearest
    while (heap.isNotEmpty()) {
        val f = heap.poll()
        if (f.type == "orange") oranges++
        println("%s at %.2f".format(Locale.US, f.type, sqrt(d2(f))))
    }
    println("votes: $oranges orange x ${k - oranges} grapefruit")
}
```

```output
orange at 1.94
grapefruit at 1.50
orange at 1.22
orange at 0.86
orange at 0.60
votes: 4 orange x 1 grapefruit
```

```notes
15 = "No sqrt: if a < b, √a < √b. The root only comes in to print."
29 = "Java's PriorityQueue, with compareByDescending: the largest distance stays on top."
37 = "Leaves from the farthest to the nearest: it is the max-heap order."
```

```ruby name=neighbors_heap.rb
# put into the max-heap: climb while larger than the parent
def push(heap, item)
  heap << item
  i = heap.size - 1
  while i.positive?
    parent = (i - 1) / 2
    break if heap[parent][0] >= heap[i][0]

    heap[parent], heap[i] = heap[i], heap[parent]
    i = parent
  end
end

def larger_child(heap, pos)
  children = [(2 * pos) + 1, (2 * pos) + 2].select { it < heap.size }
  children.max_by { heap[it][0] }
end

# replace the root (the farthest) and sink the new item
def replace_top(heap, item)
  heap[0] = item
  i = 0
  loop do
    larger = larger_child(heap, i)
    break if larger.nil? || heap[larger][0] <= heap[i][0]

    heap[larger], heap[i] = heap[i], heap[larger]
    i = larger
  end
end

fruits = [
  [[9.8, 5.4], "orange"], [[12.7, 6.2], "grapefruit"],
  [[9.7, 4.9], "orange"], [[9.7, 4.4], "orange"],
  [[10.3, 6.9], "grapefruit"], [[10.8, 3.5], "orange"]
]
x = 10.4
y = 5.4
k = 5
heap = []
fruits.each do |(cm, color), type|
  d = Math.hypot(cm - x, color - y)
  if heap.size < k
    push(heap, [d, type]) # (A) heap not full yet
  elsif d < heap[0][0]
    replace_top(heap, [d, type]) # (B) the farthest of the K leaves
  end
end

oranges = heap.count { |_, type| type == "orange" }
heap.each do |d, type|
  far = format("%.2f", d)
  puts "#{type} at #{far}"
end
puts "votes: #{oranges} orange x #{k - oranges} grapefruit"
```

```output
orange at 1.94
grapefruit at 1.50
orange at 0.86
orange at 0.60
orange at 1.22
votes: 4 orange x 1 grapefruit
```

```notes
2 = "Ruby's stdlib ships no heap: moving the item up and down an array is enough."
45 = "Closer than the top, the worst of the K? Then swap it."
51 = "The output follows the heap's array order, not distance order; only the first one is guaranteed to be the farthest."
```

```cpp name=neighbors_heap.cpp
#include <algorithm>
#include <cmath>
#include <format>
#include <print>
#include <queue>
#include <string>
#include <vector>

struct Fruit {
    double cm;
    double color;
    std::string type;
};

// the mystery fruit: 10.4 cm, redness 5.4
constexpr double X = 10.4, Y = 5.4;
constexpr char mark = '.'; // decimal mark

// squared distance: no root, same order
double d2(const Fruit& f) {
    const double dx = f.cm - X, dy = f.color - Y;
    return dx * dx + dy * dy;
}

std::string decimal(double v) {
    std::string s = std::format("{:.2f}", v);
    std::ranges::replace(s, '.', mark);
    return s;
}

int main() {
    const std::vector<Fruit> known = {
        {9.8, 5.4, "orange"}, {12.7, 6.2, "grapefruit"}, {9.7, 4.9, "orange"},
        {9.7, 4.4, "orange"}, {10.3, 6.9, "grapefruit"}, {10.8, 3.5, "orange"},
    };
    const int k = 5;
    // MAX heap: the farthest stays on top
    auto closer = [](const Fruit& a, const Fruit& b) { return d2(a) < d2(b); };
    std::priority_queue<Fruit, std::vector<Fruit>, decltype(closer)> heap(closer);
    for (const Fruit& f : known) {
        heap.push(f);
        // went past k? the worst (the top) leaves
        if (heap.size() > k)
            heap.pop();
    }
    int oranges = 0;
    // leaves from the farthest to the nearest
    while (!heap.empty()) {
        const Fruit f = heap.top();
        heap.pop();
        if (f.type == "orange")
            ++oranges;
        std::println("{} at {}", f.type, decimal(std::sqrt(d2(f))));
    }
    std::println("votes: {} orange x {} grapefruit", oranges, k - oranges);
}
```

```output
orange at 1.94
grapefruit at 1.50
orange at 1.22
orange at 0.86
orange at 0.60
votes: 4 orange x 1 grapefruit
```

```notes
20 = "No std::sqrt: if a < b, √a < √b. The root only comes in to print."
39 = "std::priority_queue keeps the largest on top: comparing by distance, that is the farthest."
48 = "Leaves from the farthest to the nearest: it is the max-heap order."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Features that lie

- The algorithm is always the same; it hits or misses through its features: tied to the question, no favoritism and on the same scale.
- Every feature must exist at prediction time; if not, it is data leakage: it shines in the test and fails in production.
- Each extra feature adds noise to every distance and, with many dimensions, distances become equal; I keep fewer and better ones and check on separate data.

## ideia.md

```md
# Features that lie
A good feature **has to do with the question**: ratings of genres, not of cat photos nor only of Toy Story 1, 2 and 3.
It must **exist at prediction time**. If not, it is **data leakage**.
An irrelevant feature adds **noise** to every distance.
With many dimensions, **distances become equal**: the curse of dimensionality.
```

```notes
3 = "Ask of each one: would I have this value in the morning, when I decide how many loaves to bake?"
```

## incidente-previsao.log

{{quiz:c4-incident-1}}

## Dimensions.java

```java
import java.util.*;

public class Dimensions {
    public static void main(String[] a) {
        Locale.setDefault(Locale.US);
        for (int d : new int[] {2, 10, 100, 1000})
            System.out.printf("d=%-4d far/near"
                + " = %.2f%n", d, ratio(d));
    }

    // 1,000 random points and a query
    static double ratio(int d) {
        var rnd = new Random(42);
        double[] q = point(rnd, d);
        double near = Double.MAX_VALUE;
        double far = 0;
        for (int i = 0; i < 1000; i++) {
            double x = dist(q, point(rnd, d));
            near = Math.min(near, x);
            far = Math.max(far, x);
        }
        return far / near;
    }

    static double[] point(Random rnd, int d) {
        double[] p = new double[d];
        for (int i = 0; i < d; i++)
            p[i] = rnd.nextDouble();
        return p;
    }

    static double dist(double[] a, double[] b) {
        double s = 0;
        for (int i = 0; i < a.length; i++)
            s += (a[i] - b[i]) * (a[i] - b[i]);
        return Math.sqrt(s);
    }
}
```

```output
d=2    far/near = 121.39
d=10   far/near = 4.05
d=100  far/near = 1.43
d=1000 far/near = 1.13
```

```notes
22 = "Close to 1, the nearest and the farthest almost tie: neighbor loses its meaning."
```

```rust name=dimensions.rs
// linear congruential generator: no real randomness, always the same series
struct Generator(u64);

impl Generator {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn point(g: &mut Generator, d: usize) -> Vec<f64> {
    (0..d).map(|_| g.next()).collect()
}

fn dist(a: &[f64], b: &[f64]) -> f64 {
    let s: f64 = a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum();
    s.sqrt()
}

// 1,000 pseudorandom points and a query
fn ratio(d: usize) -> f64 {
    let mut g = Generator(42);
    let q = point(&mut g, d);
    let mut near = f64::MAX;
    let mut far = 0.0;
    for _ in 0..1000 {
        let x = dist(&q, &point(&mut g, d));
        near = f64::min(near, x);
        far = f64::max(far, x);
    }
    far / near
}

fn main() {
    for d in [2, 10, 100, 1000] {
        let r = format!("{:.2}", ratio(d));
        println!("d={d:<4} far/near = {r}");
    }
}
```

```output
d=2    far/near = 27.05
d=10   far/near = 3.70
d=100  far/near = 1.45
d=1000 far/near = 1.13
```

```notes
40 = "Close to 1, the nearest and the farthest almost tie: neighbor loses its meaning."
```

```python name=dimensions.py
from math import dist
from random import Random


# 1,000 random points and a query
def ratio(d):
    rnd = Random(42)

    def point():
        return [rnd.random() for _ in range(d)]

    query = point()
    distances = [dist(query, point()) for _ in range(1000)]
    return max(distances) / min(distances)


for d in (2, 10, 100, 1000):
    print(f"d={d:<4} far/near = {ratio(d):.2f}")
```

```output
d=2    far/near = 322.01
d=10   far/near = 3.90
d=100  far/near = 1.44
d=1000 far/near = 1.10
```

```notes
14 = "Close to 1, the nearest and the farthest almost tie: neighbor loses its meaning."
```

```go name=dimensions.go
package main

import (
	"fmt"
	"math"
	"math/rand/v2"
	"strings"
)

const separator = "."

// 1,000 pseudorandom points and a query
func ratio(d int) float64 {
	rnd := rand.New(rand.NewPCG(42, 0))
	query := point(rnd, d)
	near, far := math.MaxFloat64, 0.0
	for range 1000 {
		x := dist(query, point(rnd, d))
		near = min(near, x)
		far = max(far, x)
	}
	return far / near
}

func point(rnd *rand.Rand, d int) []float64 {
	p := make([]float64, d)
	for i := range p {
		p[i] = rnd.Float64()
	}
	return p
}

func dist(a, b []float64) float64 {
	s := 0.0
	for i := range a {
		s += (a[i] - b[i]) * (a[i] - b[i])
	}
	return math.Sqrt(s)
}

func main() {
	for _, d := range []int{2, 10, 100, 1000} {
		line := fmt.Sprintf("d=%-4d far/near = %.2f", d, ratio(d))
		fmt.Println(strings.Replace(line, ".", separator, 1))
	}
}
```

```output
d=2    far/near = 49.04
d=10   far/near = 3.91
d=100  far/near = 1.40
d=1000 far/near = 1.13
```

```notes
22 = "Close to 1, the nearest and the farthest almost tie: neighbor loses its meaning."
```

```typescript name=dimensions.ts
// same seed, same points on every run
function generator(seed: number): () => number {
  let state = seed;
  return () => {
    state = (state * 48271) % 2147483647;
    return state / 2147483647;
  };
}

function dist(a: number[], b: number[]): number {
  return Math.sqrt(a.reduce((sum, x, i) => sum + (x - b[i]!) ** 2, 0));
}

// 1,000 pseudorandom points and a query
function ratio(d: number): number {
  const random = generator(2024);
  const point = () => Array.from({ length: d }, random);
  const query = point();
  const all = Array.from({ length: 1000 }, () => dist(query, point()));
  return Math.max(...all) / Math.min(...all);
}

for (const d of [2, 10, 100, 1000]) {
  const value = ratio(d).toFixed(2);
  console.log(`d=${String(d).padEnd(4)} far/near = ${value}`);
}
```

```output
d=2    far/near = 49.04
d=10   far/near = 3.73
d=100  far/near = 1.40
d=1000 far/near = 1.12
```

```notes
20 = "Close to 1, the nearest and the farthest almost tie: neighbor loses its meaning."
```

```kotlin name=dimensions.kt
import java.util.Locale
import java.util.Random
import kotlin.math.sqrt

fun point(random: Random, d: Int) = DoubleArray(d) { random.nextDouble() }

fun dist(a: DoubleArray, b: DoubleArray) =
    sqrt(a.indices.sumOf { (a[it] - b[it]) * (a[it] - b[it]) })

// 1,000 random points and a query
fun ratio(d: Int): Double {
    val random = Random(42)
    val query = point(random, d)
    val distances = List(1000) { dist(query, point(random, d)) }
    return distances.max() / distances.min()
}

fun main() {
    for (d in listOf(2, 10, 100, 1000))
        println("d=%-4d far/near = %.2f".format(Locale.US, d, ratio(d)))
}
```

```output
d=2    far/near = 121.39
d=10   far/near = 4.05
d=100  far/near = 1.43
d=1000 far/near = 1.13
```

```notes
15 = "Close to 1, the nearest and the farthest almost tie: neighbor loses its meaning."
```

```ruby name=dimensions.rb
def distance(point, other)
  Math.sqrt(point.zip(other).sum { |x, y| (x - y)**2 })
end

draw = Random.new(42)
[2, 10, 100, 1000].each do |d|
  point = -> { Array.new(d) { draw.rand } }
  query = point.call
  dist = Array.new(1000) { distance(query, point.call) }
  ratio = dist.max / dist.min
  puts format("d=%<d>-4d far/near = %<ratio>.2f", d:, ratio:)
end
```

```output
d=2    far/near = 46.31
d=10   far/near = 5.98
d=100  far/near = 1.44
d=1000 far/near = 1.11
```

```notes
10 = "Near 1, the closest and the farthest almost tie: neighbor loses its meaning."
```

```cpp name=dimensions.cpp
#include <algorithm>
#include <cmath>
#include <cstddef>
#include <format>
#include <limits>
#include <print>
#include <random>
#include <string>
#include <vector>

constexpr char mark = '.'; // decimal mark

std::vector<double> point(std::mt19937& rnd, int d) {
    std::uniform_real_distribution<double> unit(0.0, 1.0);
    std::vector<double> p(d);
    for (double& v : p)
        v = unit(rnd);
    return p;
}

double dist(const std::vector<double>& a, const std::vector<double>& b) {
    double s = 0;
    for (std::size_t i = 0; i < a.size(); ++i)
        s += (a[i] - b[i]) * (a[i] - b[i]);
    return std::sqrt(s);
}

// 1,000 random points and a query
double ratio(int d) {
    std::mt19937 rnd(42); // fixed seed
    const auto q = point(rnd, d);
    double near = std::numeric_limits<double>::max();
    double far = 0;
    for (int i = 0; i < 1000; ++i) {
        const double x = dist(q, point(rnd, d));
        near = std::min(near, x);
        far = std::max(far, x);
    }
    return far / near;
}

int main() {
    for (int d : {2, 10, 100, 1000}) {
        std::string value = std::format("{:.2f}", ratio(d));
        std::ranges::replace(value, '.', mark);
        std::println("d={:<4} far/near = {}", d, value);
    }
}
```

```output
d=2    far/near = 327.80
d=10   far/near = 4.30
d=100  far/near = 1.42
d=1000 far/near = 1.15
```

```notes
39 = "Close to 1, the nearest and the farthest almost tie: neighbor loses its meaning."
```

# Going deeper: millions of vectors

- With tens of millions of vectors, brute force O(n·d) blows the latency; an ANN index looks at only a fraction and trades a little recall for speed.
- HNSW is a layered graph descended greedily, close to log n and with more memory; IVF searches only the nearest clusters. ef_search and nprobe tune the trade.
- I measure recall@k against exact search on a sample of real queries, off-peak, tune until the target fits the latency and, in a RAG, check the final answer.
- With normalized vectors, |a − b|² = 2 − 2·cos: Euclidean and cosine rank the same, and what the index supports and the model recommends wins.

## ann.md

```md
# Look at only a fraction
**HNSW** (Hierarchical Navigable Small World): a layered graph. Enter at the top and descend greedily: highway, neighborhood, street.
**IVF** (Inverted File Index): groups into clusters and searches only those with the nearest center.
The trade is **recall × latency**. In HNSW, `ef_search` = how many candidates the search keeps.
**recall@k**: exact search on a sample of real queries, off-peak, is the answer key.
```

```notes
3 = "In IVF the knob is nprobe: how many clusters to visit. More clusters, more recall, more latency."
5 = "In a RAG (Retrieval-Augmented Generation), also check the final answer: the model may tolerate a slightly worse search."
```

```panel
kind = "table"
title = "HNSW × IVF"
header = ["", "HNSW", "IVF"]
rows = [
  ["how it searches", "descends the graph, greedy", "centers, then the chosen clusters"],
  ["query cost", "close to log n", "linear, but on a fraction"],
  ["memory", "more: stores the links", "less"],
  ["knob", "`ef_search`", "`nprobe`"],
]
```

## incidente-catalogo.log

{{quiz:c5-incident-1}}

## UnitVectors.java

```java
import java.util.Locale;

public class UnitVectors {
    // vector divided by its own length: |v| = 1
    static double[] unit(double... v) {
        double n = Math.sqrt(dot(v, v));
        for (int i = 0; i < v.length; i++)
            v[i] /= n;
        return v;
    }

    static double dot(double[] a, double[] b) {
        double s = 0;
        for (int i = 0; i < a.length; i++)
            s += a[i] * b[i];
        return s;
    }

    public static void main(String[] a) {
        Locale.setDefault(Locale.US);
        double[] q = unit(3, 4, 0);
        double[][] docs = {unit(4, 3, 0),
            unit(0, 1, 1), unit(1, 1, 1)};
        for (int i = 0; i < docs.length; i++) {
            double d2 = 0;
            for (int j = 0; j < q.length; j++) {
                double x = q[j] - docs[i][j];
                d2 += x * x;
            }
            double cos = dot(q, docs[i]);
            System.out.printf(
                "doc%d: |q-d|²=%.4f  2-2cos=%.4f%n",
                i, d2, 2 - 2 * cos);
        }
    }
}
```

```output
doc0: |q-d|²=0.0800  2-2cos=0.0800
doc1: |q-d|²=0.8686  2-2cos=0.8686
doc2: |q-d|²=0.3834  2-2cos=0.3834
```

```notes
33 = "|a|=|b|=1: |a−b|² = |a|² + |b|² − 2a·b = 2 − 2·cos."
```

```rust name=unit_vectors.rs
// vector divided by its own length: |v| = 1
fn unit(v: [f64; 3]) -> [f64; 3] {
    let n = dot(&v, &v).sqrt();
    v.map(|x| x / n)
}

fn dot(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn fmt4(x: f64) -> String {
    format!("{x:.4}")
}

fn main() {
    let q = unit([3.0, 4.0, 0.0]);
    let docs = [
        unit([4.0, 3.0, 0.0]),
        unit([0.0, 1.0, 1.0]),
        unit([1.0, 1.0, 1.0]),
    ];
    for (i, d) in docs.iter().enumerate() {
        let d2: f64 = q.iter().zip(d).map(|(a, b)| (a - b) * (a - b)).sum();
        let cos = dot(&q, d);
        println!("doc{i}: |q-d|^2={}  2-2cos={}", fmt4(d2), fmt4(2.0 - 2.0 * cos));
    }
}
```

```output
doc0: |q-d|^2=0.0800  2-2cos=0.0800
doc1: |q-d|^2=0.8686  2-2cos=0.8686
doc2: |q-d|^2=0.3834  2-2cos=0.3834
```

```notes
25 = "|a|=|b|=1: |a−b|² = |a|² + |b|² − 2a·b = 2 − 2·cos."
```

```python name=unit_vectors.py
from math import hypot, sumprod


# vector divided by its own length: |v| = 1
def unit(*v):
    length = hypot(*v)
    return [x / length for x in v]


q = unit(3, 4, 0)
docs = [unit(4, 3, 0), unit(0, 1, 1), unit(1, 1, 1)]
for i, doc in enumerate(docs):
    d2 = sum((a - b) ** 2 for a, b in zip(q, doc))
    cos = sumprod(q, doc)
    print(f"doc{i}: |q-d|²={d2:.4f}  2-2cos={2 - 2 * cos:.4f}")
```

```output
doc0: |q-d|²=0.0800  2-2cos=0.0800
doc1: |q-d|²=0.8686  2-2cos=0.8686
doc2: |q-d|²=0.3834  2-2cos=0.3834
```

```notes
7 = "|a|=|b|=1: |a−b|² = |a|² + |b|² − 2a·b = 2 − 2·cos."
```

```go name=unit_vectors.go
package main

import (
	"fmt"
	"math"
	"strings"
)

const separator = "."

// vector divided by its own length: |v| = 1
func unit(v ...float64) []float64 {
	length := math.Sqrt(dot(v, v))
	for i := range v {
		v[i] /= length
	}
	return v
}

func dot(a, b []float64) float64 {
	s := 0.0
	for i := range a {
		s += a[i] * b[i]
	}
	return s
}

func main() {
	q := unit(3, 4, 0)
	docs := [][]float64{unit(4, 3, 0),
		unit(0, 1, 1), unit(1, 1, 1)}
	for i, doc := range docs {
		d2 := 0.0
		for j := range q {
			x := q[j] - doc[j]
			d2 += x * x
		}
		cos := dot(q, doc)
		line := fmt.Sprintf("doc%d: |q-d|²=%.4f  2-2cos=%.4f", i, d2, 2-2*cos)
		fmt.Println(strings.ReplaceAll(line, ".", separator))
	}
}
```

```output
doc0: |q-d|²=0.0800  2-2cos=0.0800
doc1: |q-d|²=0.8686  2-2cos=0.8686
doc2: |q-d|²=0.3834  2-2cos=0.3834
```

```notes
38 = "|a|=|b|=1: |a−b|² = |a|² + |b|² − 2a·b = 2 − 2·cos."
```

```typescript name=unit-vectors.ts
type Vector = number[];

const dot = (a: Vector, b: Vector) =>
  a.reduce((sum, x, i) => sum + x * b[i]!, 0);

// vector divided by its own length: |v| = 1
function unit(...v: Vector): Vector {
  const length = Math.hypot(...v);
  return v.map((x) => x / length);
}

const query = unit(3, 4, 0);
const docs = [unit(4, 3, 0), unit(0, 1, 1), unit(1, 1, 1)];

for (const [i, doc] of docs.entries()) {
  const d2 = query.reduce((sum, q, j) => sum + (q - doc[j]!) ** 2, 0);
  const other = 2 - 2 * dot(query, doc);
  const [left, right] = [d2, other].map((x) => x.toFixed(4));
  console.log(`doc${i}: |q-d|²=${left}  2-2cos=${right}`);
}
```

```output
doc0: |q-d|²=0.0800  2-2cos=0.0800
doc1: |q-d|²=0.8686  2-2cos=0.8686
doc2: |q-d|²=0.3834  2-2cos=0.3834
```

```notes
17 = "|a|=|b|=1: |a−b|² = |a|² + |b|² − 2a·b = 2 − 2·cos."
```

```kotlin name=unit_vectors.kt
import java.util.Locale
import kotlin.math.sqrt

fun dot(a: DoubleArray, b: DoubleArray) = a.indices.sumOf { a[it] * b[it] }

// vector divided by its own length: |v| = 1
fun unit(vararg v: Double): DoubleArray {
    val length = sqrt(dot(v, v))
    return DoubleArray(v.size) { v[it] / length }
}

fun main() {
    val q = unit(3.0, 4.0, 0.0)
    val docs = listOf(
        unit(4.0, 3.0, 0.0),
        unit(0.0, 1.0, 1.0),
        unit(1.0, 1.0, 1.0),
    )
    for ((i, doc) in docs.withIndex()) {
        val d2 = q.indices.sumOf { (q[it] - doc[it]) * (q[it] - doc[it]) }
        val cos = dot(q, doc)
        println("doc%d: |q-d|²=%.4f  2-2cos=%.4f".format(Locale.US, i, d2, 2 - 2 * cos))
    }
}
```

```output
doc0: |q-d|²=0.0800  2-2cos=0.0800
doc1: |q-d|²=0.8686  2-2cos=0.8686
doc2: |q-d|²=0.3834  2-2cos=0.3834
```

```notes
21 = "|a|=|b|=1: |a−b|² = |a|² + |b|² − 2a·b = 2 − 2·cos."
```

```ruby name=unit_vectors.rb
def unit(vector)
  norm = Math.sqrt(vector.sum { it * it })
  vector.map { it / norm }
end

q = unit([3.0, 4.0, 0.0])
docs = [[4.0, 3.0, 0.0], [0.0, 1.0, 1.0], [1.0, 1.0, 1.0]]
docs.map { unit(it) }.each_with_index do |d, i|
  squared = q.zip(d).sum { |a, b| (a - b)**2 } # |q - d|²
  cosine = q.zip(d).sum { |a, b| a * b } # unit vectors: inner product
  other = 2 - (2 * cosine)
  puts format("doc%<i>d: |q-d|²=%<squared>.4f  2-2cos=%<other>.4f",
              i:, squared:, other:)
end
```

```output
doc0: |q-d|²=0.0800  2-2cos=0.0800
doc1: |q-d|²=0.8686  2-2cos=0.8686
doc2: |q-d|²=0.3834  2-2cos=0.3834
```

```notes
9 = "|a|=|b|=1: |a−b|² = |a|² + |b|² − 2a·b = 2 − 2·cos."
```

```cpp name=unit_vectors.cpp
#include <algorithm>
#include <array>
#include <cmath>
#include <cstddef>
#include <format>
#include <print>
#include <string>

using Vec = std::array<double, 3>;

constexpr char mark = '.'; // decimal mark

double dot(const Vec& a, const Vec& b) {
    double s = 0;
    for (std::size_t i = 0; i < a.size(); ++i)
        s += a[i] * b[i];
    return s;
}

// vector divided by its own length: |v| = 1
Vec unit(Vec v) {
    const double n = std::sqrt(dot(v, v));
    for (double& x : v)
        x /= n;
    return v;
}

std::string decimal(double v) {
    std::string s = std::format("{:.4f}", v);
    std::ranges::replace(s, '.', mark);
    return s;
}

int main() {
    const Vec q = unit({3, 4, 0});
    const std::array<Vec, 3> docs = {
        unit({4, 3, 0}),
        unit({0, 1, 1}),
        unit({1, 1, 1}),
    };
    for (std::size_t i = 0; i < docs.size(); ++i) {
        double d2 = 0;
        for (std::size_t j = 0; j < q.size(); ++j) {
            const double x = q[j] - docs[i][j];
            d2 += x * x;
        }
        const double cos = dot(q, docs[i]);
        std::println("doc{}: |q-d|²={}  2-2cos={}", i, decimal(d2), decimal(2 - 2 * cos));
    }
}
```

```output
doc0: |q-d|²=0.0800  2-2cos=0.0800
doc1: |q-d|²=0.8686  2-2cos=0.8686
doc2: |q-d|²=0.3834  2-2cos=0.3834
```

```notes
48 = "|a|=|b|=1: |a−b|² = |a|² + |b|² − 2a·b = 2 − 2·cos."
```

```panel
kind = "text"
title = "Same order"
lines = [
  "By both measures: doc0, doc2, doc1. A larger cosine is a smaller distance, in the same proportion.",
]
```
