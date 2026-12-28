+++
title = "Sorting: selection, quicksort and merge sort"
npc = "Archivist Ordália"
hello = [
  "Ten thousand grimoires pass through this floor, and every one leaves in order.",
  "I only compare two at a time. The secret is how I pick the pair.",
]
after = "Draw the pivot at random, apprentice. A shelf already in order shows no mercy."

[techniques.random-pivot]
name = "Random pivot"
desc = "Pick the quicksort pivot at random: with the first item, an already sorted list becomes the worst case, O(n²)."

[techniques.stable-sort]
name = "Stable sort"
desc = "With a stable sort, ties keep their previous order: sort by the secondary key, then by the primary one."

[techniques.external-merge-sort]
name = "External merge sort"
desc = "Data bigger than memory: sort chunks, write runs to disk and merge them with a min-heap."
+++

# Counting comparisons

- A computer sorts only by comparing two items and swapping them; counting comparisons measures the work.
- Selection always makes n(n-1)/2 comparisons, in order or not: double the list and the work grows 4 times.
- n log n is another scale: with 1,000 items, about 500 thousand comparisons against about 10 thousand.
- Comparing alone can't go below n log n in the worst case, because there are n! possible orders. Counting and radix sort escape by using the key's value.

## ideia.md

```md
# Counting comparisons
- The computer only **compares** two items and **swaps** them. Counting comparisons measures the work.
- **Selection**: find the smallest of what's left and put it in front. Repeat.
- That's about **n × n** looks: double the list and the work grows **4×**. It's O(n²).
- **n log n** is another scale. The log counts how many halvings fit: 1,000 → 500 → 250… ≈ 10.
- With 1,000 items: about 500 thousand comparisons against about 10 thousand.
```

```notes
3 = "With 6 cards it's always 5 + 4 + 3 + 2 + 1 = 15 comparisons."
5 = "Each comparison is yes or no and cuts at most half of the n! possible orders. So log₂(n!) ≈ n log n is the floor for comparing alone."
```

```panel
kind = "table"
title = "Comparisons, up close"
caption = "Counting sort is O(n + k) for integers in a small range, like ages 0 to 120: it counts how many of each value there are, without comparing."
header = ["n", "selection (n²/2)", "n log n"]
rows = [
  ["1,000", "~500 thousand", "~10 thousand"],
  ["2,000", "~2 million", "~22 thousand"],
  ["1,000,000", "~500 billion", "~20 million"],
]
```

## Selection.java

```java
public class Selection {
    static long comparisons;

    static void selection(int[] a) {
        for (int i = 0; i < a.length - 1; i++) {
            int smallest = i;
            for (int j = i + 1; j < a.length; j++) {
                comparisons++;
                if (a[j] < a[smallest]) smallest = j;
            }
            int t = a[i];
            a[i] = a[smallest];
            a[smallest] = t;
        }
    }

    static long count(int n) {
        int[] a = new int[n];
        for (int i = 0; i < n; i++) a[i] = i;
        comparisons = 0;
        selection(a); // list ALREADY in order
        return comparisons;
    }

    public static void main(String[] args) {
        long thousand = count(1000), twoK = count(2000);
        System.out.println("n = 1000: " + thousand);
        System.out.println("n = 2000: " + twoK);
        System.out.println("n doubled, work x"
            + Math.round((double) twoK / thousand));
    }
}
```

```output
n = 1000: 499500
n = 2000: 1999000
n doubled, work x4
```

```notes
7 = "Runs in full even if the list is already in order: selection doesn't notice."
```

```rust name=selection.rs
fn selection(a: &mut [u32], comparisons: &mut u64) {
    for i in 0..a.len() - 1 {
        let mut smallest = i;
        for j in i + 1..a.len() {
            *comparisons += 1;
            if a[j] < a[smallest] {
                smallest = j;
            }
        }
        a.swap(i, smallest);
    }
}

fn count(n: u32) -> u64 {
    let mut a: Vec<u32> = (0..n).collect(); // list ALREADY in order
    let mut comparisons = 0;
    selection(&mut a, &mut comparisons);
    comparisons
}

fn main() {
    let (thousand, two_k) = (count(1000), count(2000));
    println!("n = 1000: {thousand}");
    println!("n = 2000: {two_k}");
    println!("n doubled, work x{}", (two_k as f64 / thousand as f64).round());
}
```

```output
n = 1000: 499500
n = 2000: 1999000
n doubled, work x4
```

```notes
4 = "Runs in full even if the list is already in order: selection doesn't notice."
```

```python name=selection.py
def selection(a):
    comparisons = 0
    for i in range(len(a) - 1):
        smallest = i
        for j in range(i + 1, len(a)):
            comparisons += 1
            if a[j] < a[smallest]:
                smallest = j
        a[i], a[smallest] = a[smallest], a[i]
    return comparisons


def count(n):
    return selection(list(range(n)))  # list ALREADY in order


thousand, two_k = count(1000), count(2000)
print(f"n = 1000: {thousand}")
print(f"n = 2000: {two_k}")
print(f"n doubled, work x{round(two_k / thousand)}")
```

```output
n = 1000: 499500
n = 2000: 1999000
n doubled, work x4
```

```notes
5 = "Runs in full even if the list is already in order: selection doesn't notice."
```

```go name=selection.go
package main

import (
	"fmt"
	"math"
)

var comparisons int

func selection(a []int) {
	for i := range len(a) - 1 {
		smallest := i
		for j := i + 1; j < len(a); j++ {
			comparisons++
			if a[j] < a[smallest] {
				smallest = j
			}
		}
		a[i], a[smallest] = a[smallest], a[i]
	}
}

func count(n int) int {
	a := make([]int, n)
	for i := range a {
		a[i] = i
	}
	comparisons = 0
	selection(a) // list ALREADY in order
	return comparisons
}

func main() {
	thousand, twoK := count(1000), count(2000)
	fmt.Println("n = 1000:", thousand)
	fmt.Println("n = 2000:", twoK)
	fmt.Printf("n doubled, work x%.0f\n", math.Round(float64(twoK)/float64(thousand)))
}
```

```output
n = 1000: 499500
n = 2000: 1999000
n doubled, work x4
```

```notes
14 = "Runs in full even if the list is already in order: selection doesn't notice."
```

```typescript name=selection.ts
let comparisons = 0;

function selection(a: number[]): void {
  for (let i = 0; i < a.length - 1; i++) {
    let smallest = i;
    for (let j = i + 1; j < a.length; j++) {
      comparisons++;
      if (a[j] < a[smallest]) smallest = j;
    }
    [a[i], a[smallest]] = [a[smallest], a[i]];
  }
}

function count(n: number): number {
  const sorted = Array.from({ length: n }, (_, i) => i);
  comparisons = 0;
  selection(sorted); // list ALREADY in order
  return comparisons;
}

const [thousand, twoK] = [count(1000), count(2000)];
console.log(`n = 1000: ${thousand}`);
console.log(`n = 2000: ${twoK}`);
console.log(`n doubled, work x${Math.round(twoK / thousand)}`);
```

```output
n = 1000: 499500
n = 2000: 1999000
n doubled, work x4
```

```notes
6 = "Runs in full even if the list is already in order: selection doesn't notice."
```

```kotlin name=selection.kt
var comparisons = 0L

fun selection(a: IntArray) {
    for (i in 0 until a.size - 1) {
        var smallest = i
        for (j in i + 1 until a.size) {
            comparisons++
            if (a[j] < a[smallest]) smallest = j
        }
        val t = a[i]
        a[i] = a[smallest]
        a[smallest] = t
    }
}

fun count(n: Int): Long {
    val a = IntArray(n) { it }
    comparisons = 0
    selection(a) // list ALREADY in order
    return comparisons
}

fun main() {
    val thousand = count(1000)
    val twoK = count(2000)
    println("n = 1000: $thousand")
    println("n = 2000: $twoK")
    println("n doubled, work x${Math.round(twoK.toDouble() / thousand)}")
}
```

```output
n = 1000: 499500
n = 2000: 1999000
n doubled, work x4
```

```notes
6 = "Runs in full even if the list is already in order: selection doesn't notice."
```

```php name=selection.php
<?php

declare(strict_types=1);

/** @param array<int, int> $a */
function selection(array &$a, int &$comparisons): void
{
    $n = count($a);
    for ($i = 0; $i < $n - 1; $i++) {
        $smallest = $i;
        for ($j = $i + 1; $j < $n; $j++) {
            $comparisons++;
            if ($a[$j] < $a[$smallest]) {
                $smallest = $j;
            }
        }
        [$a[$i], $a[$smallest]] = [$a[$smallest], $a[$i]];
    }
}

function countFor(int $n): int
{
    $a = range(0, $n - 1);
    $comparisons = 0;
    selection($a, $comparisons); // list ALREADY in order
    return $comparisons;
}

$thousand = countFor(1000);
$twoK = countFor(2000);
echo "n = 1000: $thousand\n";
echo "n = 2000: $twoK\n";
echo "n doubled, work x", round($twoK / $thousand), "\n";
```

```output
n = 1000: 499500
n = 2000: 1999000
n doubled, work x4
```

```notes
11 = "Runs in full even if the list is already in order: selection doesn't notice."
```

```cpp name=selection.cpp
#include <cmath>
#include <numeric>
#include <print>
#include <utility>
#include <vector>

long long comparisons = 0;

void selection(std::vector<int>& a) {
    for (std::size_t i = 0; i + 1 < a.size(); ++i) {
        std::size_t smallest = i;
        for (std::size_t j = i + 1; j < a.size(); ++j) {
            ++comparisons;
            if (a[j] < a[smallest]) {
                smallest = j;
            }
        }
        std::swap(a[i], a[smallest]);
    }
}

long long count(int n) {
    std::vector<int> a(n);
    std::iota(a.begin(), a.end(), 0);
    comparisons = 0;
    selection(a); // list ALREADY in order
    return comparisons;
}

int main() {
    long long thousand = count(1000);
    long long two_k = count(2000);
    std::println("n = 1000: {}", thousand);
    std::println("n = 2000: {}", two_k);
    std::println("n doubled, work x{}", std::llround(static_cast<double>(two_k) / thousand));
}
```

```output
n = 1000: 499500
n = 2000: 1999000
n doubled, work x4
```

```notes
13 = "Every pair is compared, even on a list already in order."
```

# The pivot decides

- Quicksort: I pick a pivot, split the smaller from the bigger and repeat on each side until a group of 0 or 1 item is left.
- A pivot in the middle splits into halves: log n rounds of up to n comparisons, O(n log n).
- A pivot always at the edge, like the first one in an already sorted list, removes one item per round: ~n²/2 comparisons and a stack the size of the list.
- I draw the pivot at random so no common input hits the worst case; in production, I use Arrays.sort, not a hand-made quicksort.

## ideia.md

```md
# The pivot decides
- **Quicksort**: students by height. I pick a **pivot**; the shorter ones go left, the taller ones go right.
- I repeat in each group until 0 or 1 student is left: the **base case**.
- Pivot in the middle: 100 → 50 → 25 → 13 → 7 → 4 → 2 → 1. That's 7 rounds, ~700 comparisons: **O(n log n)**.
- Pivot = first in a line **already sorted**: nobody goes left. 100 rounds, ~5,000 comparisons: **O(n²)**.
- Each round is a call waiting on the **stack**: 100 rounds, a stack of 100.
```

```notes
5 = "Duplicates hurt too: those equal to the pivot fall on one side. Java's `Arrays.sort` takes its pivots from a sample of five and doesn't sink on a sorted list."
```

```panel
kind = "table"
title = "n = 100, list already sorted"
caption = "With a shuffled list, the two end up close."
header = ["Pivot", "Comparisons", "Max stack"]
rows = [
  ["first", "4,950", "100"],
  ["random", "659", "13"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## RandomPivot.java

```java
import java.util.Random;

public class RandomPivot {
    static long comparisons;
    static int maxStack;
    static Random random = new Random(42);

    static void quick(int[] a, int lo, int hi,
                      boolean randomize, int level) {
        maxStack = Math.max(maxStack, level);
        if (lo >= hi) return;
        if (randomize) swap(a, lo,
            lo + random.nextInt(hi - lo + 1));
        int pivot = a[lo], i = lo;
        for (int j = lo + 1; j <= hi; j++) {
            comparisons++;
            if (a[j] < pivot) swap(a, ++i, j);
        }
        swap(a, lo, i);
        quick(a, lo, i - 1, randomize, level + 1);
        quick(a, i + 1, hi, randomize, level + 1);
    }

    static void swap(int[] a, int x, int y) {
        int t = a[x]; a[x] = a[y]; a[y] = t;
    }

    static String run(boolean randomize) {
        int[] a = new int[100];
        for (int i = 0; i < 100; i++) a[i] = i;
        comparisons = 0;
        maxStack = 0;
        quick(a, 0, 99, randomize, 1); // ALREADY sorted
        return comparisons + " comparisons, stack "
            + maxStack;
    }

    public static void main(String[] args) {
        System.out.println("100 items already in order");
        System.out.println("pivot = first: "
            + run(false));
        System.out.println("random pivot:  "
            + run(true));
    }
}
```

```output
100 items already in order
pivot = first: 4950 comparisons, stack 100
random pivot:  659 comparisons, stack 13
```

```notes
10 = "Each call inside another adds a level. With the bad pivot, 100 calls are waiting at the same time."
12 = "Moves the drawn one to the start; the rest of the code doesn't change."
```

```rust name=random_pivot.rs
// same recipe as java.util.Random, with a fixed seed
struct Draw(u64);

impl Draw {
    const MASK: u64 = (1 << 48) - 1;

    fn new(seed: u64) -> Self {
        Draw((seed ^ 0x5DEECE66D) & Self::MASK)
    }

    fn next(&mut self, bits: u32) -> i32 {
        self.0 = (self.0.wrapping_mul(0x5DEECE66D).wrapping_add(0xB)) & Self::MASK;
        (self.0 >> (48 - bits)) as i32
    }

    // draws from 0 to bound - 1
    fn below(&mut self, bound: i32) -> i32 {
        if bound & (bound - 1) == 0 {
            return ((bound as i64 * self.next(31) as i64) >> 31) as i32;
        }
        loop {
            let bits = self.next(31);
            let rest = bits % bound;
            if bits.wrapping_sub(rest).wrapping_add(bound - 1) >= 0 {
                return rest;
            }
        }
    }
}

struct Count {
    comparisons: u64,
    max_stack: u32,
    draw: Draw,
}

fn quick(a: &mut [u32], randomize: bool, level: u32, c: &mut Count) {
    c.max_stack = c.max_stack.max(level);
    if a.len() <= 1 {
        return;
    }
    if randomize {
        let p = c.draw.below(a.len() as i32) as usize;
        a.swap(0, p);
    }
    let pivot = a[0];
    let mut i = 0;
    for j in 1..a.len() {
        c.comparisons += 1;
        if a[j] < pivot {
            i += 1;
            a.swap(i, j);
        }
    }
    a.swap(0, i);
    let (left, right) = a.split_at_mut(i);
    quick(left, randomize, level + 1, c);
    quick(&mut right[1..], randomize, level + 1, c);
}

fn run(randomize: bool) -> String {
    let mut a: Vec<u32> = (0..100).collect(); // ALREADY sorted
    let mut c = Count { comparisons: 0, max_stack: 0, draw: Draw::new(42) };
    quick(&mut a, randomize, 1, &mut c);
    format!("{} comparisons, stack {}", c.comparisons, c.max_stack)
}

fn main() {
    println!("100 items already in order");
    println!("pivot = first: {}", run(false));
    println!("random pivot:  {}", run(true));
}
```

```output
100 items already in order
pivot = first: 4950 comparisons, stack 100
random pivot:  659 comparisons, stack 13
```

```notes
37 = "In production: the std `sort_unstable`, not a hand-made quicksort."
38 = "Each nested call adds a level. With the bad pivot, 100 calls wait at once."
44 = "Moves the drawn one to the start; the rest of the code doesn't change."
```

```python name=random_pivot.py
# same recipe as java.util.Random, with a fixed seed
class Draw:
    def __init__(self, seed):
        self.state = (seed ^ 0x5DEECE66D) & (2**48 - 1)

    def _next(self):
        self.state = (self.state * 0x5DEECE66D + 0xB) & (2**48 - 1)
        return self.state >> 17

    def below(self, bound):  # draws from 0 to bound - 1
        if bound & (bound - 1) == 0:
            return (bound * self._next()) >> 31
        while True:
            bits = self._next()
            rest = bits % bound
            if bits - rest + bound - 1 < 2**31:
                return rest


def quick(a, lo, hi, randomize, level, count):
    count["stack"] = max(count["stack"], level)
    if lo >= hi:
        return
    if randomize:
        p = lo + count["draw"].below(hi - lo + 1)
        a[lo], a[p] = a[p], a[lo]
    pivot, i = a[lo], lo
    for j in range(lo + 1, hi + 1):
        count["comparisons"] += 1
        if a[j] < pivot:
            i += 1
            a[i], a[j] = a[j], a[i]
    a[lo], a[i] = a[i], a[lo]
    quick(a, lo, i - 1, randomize, level + 1, count)
    quick(a, i + 1, hi, randomize, level + 1, count)


def run(randomize):
    a = list(range(100))  # ALREADY sorted
    count = {"comparisons": 0, "stack": 0, "draw": Draw(42)}
    quick(a, 0, 99, randomize, 1, count)
    return f"{count['comparisons']} comparisons, stack {count['stack']}"


print("100 items already in order")
print(f"pivot = first: {run(False)}")
print(f"random pivot:  {run(True)}")
```

```output
100 items already in order
pivot = first: 4950 comparisons, stack 100
random pivot:  659 comparisons, stack 13
```

```notes
2 = "Java's random recipe, to match the table."
21 = "Bad pivot: 100 calls wait at once."
26 = "The drawn one goes to the start."
```

```go name=random_pivot.go
package main

import "fmt"

// same recipe as java.util.Random, with a fixed seed
type draw struct{ state uint64 }

const mask = 1<<48 - 1

func newDraw(seed uint64) *draw {
	return &draw{(seed ^ 0x5DEECE66D) & mask}
}

func (d *draw) next() int32 {
	d.state = (d.state*0x5DEECE66D + 0xB) & mask
	return int32(d.state >> 17)
}

// draws from 0 to bound - 1
func (d *draw) below(bound int32) int32 {
	if bound&(bound-1) == 0 {
		return int32(int64(bound) * int64(d.next()) >> 31)
	}
	for {
		bits := d.next()
		rest := bits % bound
		if bits-rest+(bound-1) >= 0 {
			return rest
		}
	}
}

type count struct {
	comparisons, maxStack int
	draw                  *draw
}

func quick(a []int, randomize bool, level int, c *count) {
	c.maxStack = max(c.maxStack, level)
	if len(a) <= 1 {
		return
	}
	if randomize {
		p := c.draw.below(int32(len(a)))
		a[0], a[p] = a[p], a[0]
	}
	pivot, i := a[0], 0
	for j := 1; j < len(a); j++ {
		c.comparisons++
		if a[j] < pivot {
			i++
			a[i], a[j] = a[j], a[i]
		}
	}
	a[0], a[i] = a[i], a[0]
	quick(a[:i], randomize, level+1, c)
	quick(a[i+1:], randomize, level+1, c)
}

func run(randomize bool) string {
	a := make([]int, 100)
	for i := range a {
		a[i] = i // ALREADY sorted
	}
	c := &count{draw: newDraw(42)}
	quick(a, randomize, 1, c)
	return fmt.Sprintf("%d comparisons, stack %d", c.comparisons, c.maxStack)
}

func main() {
	fmt.Println("100 items already in order")
	fmt.Println("pivot = first:", run(false))
	fmt.Println("random pivot: ", run(true))
}
```

```output
100 items already in order
pivot = first: 4950 comparisons, stack 100
random pivot:  659 comparisons, stack 13
```

```notes
38 = "In production: `slices.Sort`, not a hand-made quicksort."
39 = "Each nested call adds a level. With the bad pivot, 100 calls wait at once."
45 = "Moves the drawn one to the start; the rest of the code doesn't change."
```

```typescript name=random-pivot.ts
// same recipe as java.util.Random, with a fixed seed
function javaRandom(seed: bigint): (bound: number) => number {
  const mask = (1n << 48n) - 1n;
  let state = (seed ^ 0x5DEECE66Dn) & mask;
  const next = () => {
    state = (state * 0x5DEECE66Dn + 0xBn) & mask;
    return Number(state >> 17n); // 31 bits
  };
  // draws from 0 to bound - 1
  return (bound) => {
    if ((bound & (bound - 1)) === 0)
      return Math.floor((bound * next()) / 2 ** 31);
    for (;;) {
      const bits = next();
      const rest = bits % bound;
      if (bits - rest + (bound - 1) < 2 ** 31) return rest;
    }
  };
}

let draw = javaRandom(42n);
let comparisons = 0;
let maxStack = 0;

function quick(
  a: number[],
  lo: number,
  hi: number,
  random: boolean,
  level: number,
): void {
  maxStack = Math.max(maxStack, level);
  if (lo >= hi) return;
  if (random) swap(a, lo, lo + draw(hi - lo + 1));
  const pivot = a[lo];
  let i = lo;
  for (let j = lo + 1; j <= hi; j++) {
    comparisons++;
    if (a[j] < pivot) swap(a, ++i, j);
  }
  swap(a, lo, i);
  quick(a, lo, i - 1, random, level + 1);
  quick(a, i + 1, hi, random, level + 1);
}

function swap(a: number[], x: number, y: number): void {
  [a[x], a[y]] = [a[y], a[x]];
}

function run(random: boolean): string {
  const sorted = Array.from({ length: 100 }, (_, i) => i);
  comparisons = maxStack = 0;
  draw = javaRandom(42n);
  quick(sorted, 0, 99, random, 1); // ALREADY sorted
  return `${comparisons} comparisons, stack ${maxStack}`;
}

console.log("100 items already in order");
console.log(`pivot = first: ${run(false)}`);
console.log(`random pivot:  ${run(true)}`);
```

```output
100 items already in order
pivot = first: 4950 comparisons, stack 100
random pivot:  659 comparisons, stack 13
```

```notes
2 = "`Math.random` takes no seed: Java's recipe instead."
34 = "The drawn one goes to the start."
43 = "Bad pivot: 100 calls wait at once."
```

```kotlin name=random_pivot.kt
import java.util.Random

var comparisons = 0
var maxStack = 0
val random = Random(42)

fun quick(a: IntArray, lo: Int, hi: Int, randomize: Boolean, level: Int) {
    maxStack = maxOf(maxStack, level)
    if (lo >= hi) return
    if (randomize) swap(a, lo, lo + random.nextInt(hi - lo + 1))
    val pivot = a[lo]
    var i = lo
    for (j in lo + 1..hi) {
        comparisons++
        if (a[j] < pivot) swap(a, ++i, j)
    }
    swap(a, lo, i)
    quick(a, lo, i - 1, randomize, level + 1)
    quick(a, i + 1, hi, randomize, level + 1)
}

fun swap(a: IntArray, x: Int, y: Int) {
    val t = a[x]
    a[x] = a[y]
    a[y] = t
}

fun run(randomize: Boolean): String {
    val a = IntArray(100) { it }
    comparisons = 0
    maxStack = 0
    quick(a, 0, 99, randomize, 1) // ALREADY sorted
    return "$comparisons comparisons, stack $maxStack"
}

fun main() {
    println("100 items already in order")
    println("pivot = first: ${run(false)}")
    println("random pivot:  ${run(true)}")
}
```

```output
100 items already in order
pivot = first: 4950 comparisons, stack 100
random pivot:  659 comparisons, stack 13
```

```notes
8 = "Each call inside another adds a level. With the bad pivot, 100 calls are waiting at the same time."
10 = "Moves the drawn one to the start; the rest of the code doesn't change."
```

```php name=random_pivot.php
<?php

declare(strict_types=1);

use Random\Engine\Mt19937;
use Random\Randomizer;

/**
 * @param array<int, int> $a
 * @param array{comparisons: int, maxStack: int} $stats
 */
function quick(array &$a, int $lo, int $hi, ?Randomizer $random,
    array &$stats, int $level): void
{
    $stats['maxStack'] = max($stats['maxStack'], $level);
    if ($lo >= $hi) {
        return;
    }
    if ($random !== null) {
        $drawn = $random->getInt($lo, $hi);
        [$a[$lo], $a[$drawn]] = [$a[$drawn], $a[$lo]];
    }
    $pivot = $a[$lo];
    $i = $lo;
    for ($j = $lo + 1; $j <= $hi; $j++) {
        $stats['comparisons']++;
        if ($a[$j] < $pivot) {
            $i++;
            [$a[$i], $a[$j]] = [$a[$j], $a[$i]];
        }
    }
    [$a[$lo], $a[$i]] = [$a[$i], $a[$lo]];
    quick($a, $lo, $i - 1, $random, $stats, $level + 1);
    quick($a, $i + 1, $hi, $random, $stats, $level + 1);
}

function run(?Randomizer $random): string
{
    $a = range(0, 99);
    $stats = ['comparisons' => 0, 'maxStack' => 0];
    quick($a, 0, 99, $random, $stats, 1); // ALREADY sorted
    return "{$stats['comparisons']} comparisons, stack {$stats['maxStack']}";
}

echo "100 items already in order\n";
echo "pivot = first: ", run(null), "\n";
echo "random pivot:  ", run(new Randomizer(new Mt19937(12))), "\n";
```

```output
100 items already in order
pivot = first: 4950 comparisons, stack 100
random pivot:  659 comparisons, stack 13
```

```notes
15 = "Each call inside another adds a level. With the bad pivot, 100 calls are waiting at the same time."
21 = "Moves the drawn one to the start; the rest of the code doesn't change."
47 = "A fixed seed makes the draw repeat on every run."
```

```cpp name=random_pivot.cpp
#include <algorithm>
#include <format>
#include <numeric>
#include <print>
#include <random>
#include <string>
#include <utility>
#include <vector>

long long comparisons = 0;
int max_stack = 0;
std::mt19937 random_engine{328};

void quick(std::vector<int>& a, int lo, int hi, bool randomize, int level) {
    max_stack = std::max(max_stack, level);
    if (lo >= hi) {
        return;
    }
    if (randomize) {
        std::uniform_int_distribution<int> any(lo, hi);
        std::swap(a[lo], a[any(random_engine)]);
    }
    int pivot = a[lo];
    int i = lo;
    for (int j = lo + 1; j <= hi; ++j) {
        ++comparisons;
        if (a[j] < pivot) {
            std::swap(a[++i], a[j]);
        }
    }
    std::swap(a[lo], a[i]);
    quick(a, lo, i - 1, randomize, level + 1);
    quick(a, i + 1, hi, randomize, level + 1);
}

std::string run(bool randomize) {
    std::vector<int> a(100);
    std::iota(a.begin(), a.end(), 0);
    comparisons = 0;
    max_stack = 0;
    quick(a, 0, 99, randomize, 1); // ALREADY sorted
    return std::format("{} comparisons, stack {}", comparisons, max_stack);
}

int main() {
    std::println("100 items already in order");
    std::println("pivot = first: {}", run(false));
    std::println("random pivot:  {}", run(true));
}
```

```output
100 items already in order
pivot = first: 4950 comparisons, stack 100
random pivot:  659 comparisons, stack 13
```

```notes
12 = "A fixed seed: every run draws the same pivots."
15 = "`level` records how many calls were waiting at the same time."
21 = "Swaps the drawn item to the start; the rest of the code stays."
```

## incidente-pilha.log

{{quiz:c2-incident-1}}

# Merging and the fixed cost

- Merge sort: I split in half until 1 item is left and join two sorted halves by always taking the smaller of the two tops.
- There are log n levels of merging, each going through n items: O(n log n) on any input, with an extra desk the size of the list.
- On a tie, I take from the left, and the sort stays stable.
- With the same Big O, the cost of each step decides: quicksort doesn't copy and usually wins; merge sort wins on guarantees, stability, linked lists and data outside memory.

## ideia.md

```md
# Merging and the fixed cost
- **Merge sort**: a pile of exams. I split it in half until each pile has 1 exam.
- **Merge**: I look at the top of two sorted piles and always take the smaller one.
- There are **log n** levels of merging, each going through n items: **O(n log n) always**.
- It needs an **extra desk** the size of the list: O(n) of memory.
- On a tie, I take from the left: the sort is **stable**.
- Same Big O? The **fixed cost** of each step decides. Quicksort doesn't copy to the desk and reads neighbors: it usually wins.
```

```notes
7 = "Two people read the same list; one waits 1 s before each name. Same number of steps, different times."
```

```panel
kind = "table"
title = "The 4 axes the interviewer wants"
caption = "Insertion is almost O(n) on an almost sorted list: that's why it lives inside professional sorts."
header = ["", "Average", "Worst case", "Extra memory", "Stable"]
rows = [
  ["random quicksort", "n log n", "n², almost impossible", "just the stack", "no"],
  ["merge sort", "n log n", "n log n", "O(n)", "yes"],
  ["selection", "n²", "n²", "none", "no"],
  ["insertion", "n²", "n²", "none", "yes"],
]
```

## MergeSort.java

```java
import java.util.*;

public class MergeSort {
    static long writes;

    static void mergeSort(int[] a, int[] desk,
                          int lo, int hi) {
        if (hi <= lo) return; // 1 item
        int mid = (lo + hi) / 2;
        mergeSort(a, desk, lo, mid);
        mergeSort(a, desk, mid + 1, hi);
        merge(a, desk, lo, mid, hi);
    }

    static void merge(int[] a, int[] desk,
                      int lo, int mid, int hi) {
        for (int k = lo; k <= hi; k++) {
            desk[k] = a[k]; // copy to the desk
            writes++;
        }
        int i = lo, j = mid + 1;
        for (int k = lo; k <= hi; k++) {
            writes++;
            if (i > mid) a[k] = desk[j++];
            else if (j > hi) a[k] = desk[i++];
            else if (desk[j] < desk[i])
                a[k] = desk[j++];
            else a[k] = desk[i++]; // tie: left
        }
    }

    static Random random = new Random(42);

    static void quick(int[] a, int lo, int hi) {
        if (lo >= hi) return;
        swap(a, lo,
            lo + random.nextInt(hi - lo + 1));
        int pivot = a[lo], i = lo;
        for (int j = lo + 1; j <= hi; j++)
            if (a[j] < pivot) swap(a, ++i, j);
        swap(a, lo, i);
        quick(a, lo, i - 1);
        quick(a, i + 1, hi);
    }

    static void swap(int[] a, int x, int y) {
        int t = a[x]; a[x] = a[y]; a[y] = t;
        writes += 2;
    }

    public static void main(String[] args) {
        int[] eight = {38, 27, 43, 3, 9, 82, 10, 3};
        mergeSort(eight, new int[8], 0, 7);
        System.out.println(Arrays.toString(eight));

        int[] m = new int[2000];
        for (int i = 0; i < m.length; i++) m[i] = i;
        var r = new Random(7);
        for (int i = m.length - 1; i > 0; i--)
            swap(m, i, r.nextInt(i + 1));
        int[] q = m.clone();

        writes = 0;
        mergeSort(m, new int[m.length], 0, 1999);
        System.out.println("merge sort: " + writes
            + " writes");
        writes = 0;
        quick(q, 0, 1999);
        System.out.println("quicksort:  " + writes
            + " writes");
    }
}
```

```output
[3, 3, 9, 10, 27, 38, 43, 82]
merge sort: 43904 writes
quicksort:  28672 writes
```

```notes
18 = "Each level copies n items to the desk and back: this is where the fixed cost lives."
28 = "This is what makes merge sort stable: on a tie, the left one, which came first, goes out first."
```

```rust name=merge_sort.rs
// same recipe as java.util.Random, with a fixed seed
struct Draw(u64);

impl Draw {
    const MASK: u64 = (1 << 48) - 1;

    fn new(seed: u64) -> Self {
        Draw((seed ^ 0x5DEECE66D) & Self::MASK)
    }

    fn next(&mut self, bits: u32) -> i32 {
        self.0 = (self.0.wrapping_mul(0x5DEECE66D).wrapping_add(0xB)) & Self::MASK;
        (self.0 >> (48 - bits)) as i32
    }

    // draws from 0 to bound - 1
    fn below(&mut self, bound: i32) -> i32 {
        if bound & (bound - 1) == 0 {
            return ((bound as i64 * self.next(31) as i64) >> 31) as i32;
        }
        loop {
            let bits = self.next(31);
            let rest = bits % bound;
            if bits.wrapping_sub(rest).wrapping_add(bound - 1) >= 0 {
                return rest;
            }
        }
    }
}

fn merge_sort(a: &mut [u32], desk: &mut [u32], writes: &mut u64) {
    if a.len() <= 1 {
        return; // 1 item
    }
    let mid = a.len() / 2;
    merge_sort(&mut a[..mid], &mut desk[..mid], writes);
    merge_sort(&mut a[mid..], &mut desk[mid..], writes);
    merge(a, desk, mid, writes);
}

fn merge(a: &mut [u32], desk: &mut [u32], mid: usize, writes: &mut u64) {
    desk.copy_from_slice(a); // copy to the desk
    *writes += a.len() as u64;
    let (mut i, mut j) = (0, mid);
    for k in 0..a.len() {
        *writes += 1;
        if i == mid {
            a[k] = desk[j];
            j += 1;
        } else if j == a.len() {
            a[k] = desk[i];
            i += 1;
        } else if desk[j] < desk[i] {
            a[k] = desk[j];
            j += 1;
        } else {
            a[k] = desk[i]; // tie: left
            i += 1;
        }
    }
}

fn swap_at(a: &mut [u32], x: usize, y: usize, writes: &mut u64) {
    a.swap(x, y);
    *writes += 2;
}

fn quick(a: &mut [u32], draw: &mut Draw, writes: &mut u64) {
    if a.len() <= 1 {
        return;
    }
    let p = draw.below(a.len() as i32) as usize;
    swap_at(a, 0, p, writes);
    let pivot = a[0];
    let mut i = 0;
    for j in 1..a.len() {
        if a[j] < pivot {
            i += 1;
            swap_at(a, i, j, writes);
        }
    }
    swap_at(a, 0, i, writes);
    let (left, right) = a.split_at_mut(i);
    quick(left, draw, writes);
    quick(&mut right[1..], draw, writes);
}

fn main() {
    let mut writes = 0;
    let mut eight = [38, 27, 43, 3, 9, 82, 10, 3];
    merge_sort(&mut eight, &mut [0; 8], &mut writes);
    println!("{eight:?}");

    let mut m: Vec<u32> = (0..2000).collect();
    let mut r = Draw::new(7);
    for i in (1..m.len()).rev() {
        let j = r.below(i as i32 + 1) as usize;
        swap_at(&mut m, i, j, &mut writes);
    }
    let mut q = m.clone();

    writes = 0;
    let mut desk = vec![0; m.len()];
    merge_sort(&mut m, &mut desk, &mut writes);
    println!("merge sort: {writes} writes");
    writes = 0;
    quick(&mut q, &mut Draw::new(42), &mut writes);
    println!("quicksort:  {writes} writes");
}
```

```output
[3, 3, 9, 10, 27, 38, 43, 82]
merge sort: 43904 writes
quicksort:  28672 writes
```

```notes
42 = "Each level copies n items to the desk and back: this is where the fixed cost lives."
57 = "This is what makes merge sort stable: on a tie, the left one, which came first, goes out first."
```

```python name=merge_sort.py
# same recipe as java.util.Random, with a fixed seed
class Draw:
    def __init__(self, seed):
        self.state = (seed ^ 0x5DEECE66D) & (2**48 - 1)

    def _next(self):
        self.state = (self.state * 0x5DEECE66D + 0xB) & (2**48 - 1)
        return self.state >> 17

    def below(self, bound):  # draws from 0 to bound - 1
        if bound & (bound - 1) == 0:
            return (bound * self._next()) >> 31
        while True:
            bits = self._next()
            rest = bits % bound
            if bits - rest + bound - 1 < 2**31:
                return rest


def merge_sort(a, desk, lo, hi, writes):
    if hi <= lo:
        return  # 1 item
    mid = (lo + hi) // 2
    merge_sort(a, desk, lo, mid, writes)
    merge_sort(a, desk, mid + 1, hi, writes)
    merge(a, desk, lo, mid, hi, writes)


def merge(a, desk, lo, mid, hi, writes):
    desk[lo : hi + 1] = a[lo : hi + 1]  # copy to the desk
    writes[0] += hi - lo + 1
    i, j = lo, mid + 1
    for k in range(lo, hi + 1):
        writes[0] += 1
        if i > mid or (j <= hi and desk[j] < desk[i]):
            a[k], j = desk[j], j + 1
        else:
            a[k], i = desk[i], i + 1  # tie: left


def swap(a, x, y, writes):
    a[x], a[y] = a[y], a[x]
    writes[0] += 2


def quick(a, lo, hi, draw, writes):
    if lo >= hi:
        return
    swap(a, lo, lo + draw.below(hi - lo + 1), writes)
    pivot, i = a[lo], lo
    for j in range(lo + 1, hi + 1):
        if a[j] < pivot:
            i += 1
            swap(a, i, j, writes)
    swap(a, lo, i, writes)
    quick(a, lo, i - 1, draw, writes)
    quick(a, i + 1, hi, draw, writes)


eight = [38, 27, 43, 3, 9, 82, 10, 3]
merge_sort(eight, [0] * 8, 0, 7, [0])
print(eight)

m = list(range(2000))
r = Draw(7)
for i in range(len(m) - 1, 0, -1):
    swap(m, i, r.below(i + 1), [0])
q = m.copy()

writes = [0]
merge_sort(m, [0] * len(m), 0, 1999, writes)
print(f"merge sort: {writes[0]} writes")
writes = [0]
quick(q, 0, 1999, Draw(42), writes)
print(f"quicksort:  {writes[0]} writes")
```

```output
[3, 3, 9, 10, 27, 38, 43, 82]
merge sort: 43904 writes
quicksort:  28672 writes
```

```notes
30 = "Each level copies n items to the desk and back: this is where the fixed cost lives."
38 = "On a tie, the left one, which came first, goes out first: merge sort stays stable."
```

```go name=merge_sort.go
package main

import "fmt"

// same recipe as java.util.Random, with a fixed seed
type draw struct{ state uint64 }

const mask = 1<<48 - 1

func newDraw(seed uint64) *draw {
	return &draw{(seed ^ 0x5DEECE66D) & mask}
}

func (d *draw) next() int32 {
	d.state = (d.state*0x5DEECE66D + 0xB) & mask
	return int32(d.state >> 17)
}

// draws from 0 to bound - 1
func (d *draw) below(bound int32) int32 {
	if bound&(bound-1) == 0 {
		return int32(int64(bound) * int64(d.next()) >> 31)
	}
	for {
		bits := d.next()
		rest := bits % bound
		if bits-rest+(bound-1) >= 0 {
			return rest
		}
	}
}

var writes int

func mergeSort(a, desk []int) {
	if len(a) <= 1 {
		return // 1 item
	}
	mid := len(a) / 2
	mergeSort(a[:mid], desk[:mid])
	mergeSort(a[mid:], desk[mid:])
	merge(a, desk, mid)
}

func merge(a, desk []int, mid int) {
	writes += copy(desk, a) // copy to the desk
	i, j := 0, mid
	for k := range a {
		writes++
		switch {
		case i == mid:
			a[k] = desk[j]
			j++
		case j == len(a):
			a[k] = desk[i]
			i++
		case desk[j] < desk[i]:
			a[k] = desk[j]
			j++
		default:
			a[k] = desk[i] // tie: left
			i++
		}
	}
}

func swap(a []int, x, y int) {
	a[x], a[y] = a[y], a[x]
	writes += 2
}

func quick(a []int, d *draw) {
	if len(a) <= 1 {
		return
	}
	swap(a, 0, int(d.below(int32(len(a)))))
	pivot, i := a[0], 0
	for j := 1; j < len(a); j++ {
		if a[j] < pivot {
			i++
			swap(a, i, j)
		}
	}
	swap(a, 0, i)
	quick(a[:i], d)
	quick(a[i+1:], d)
}

func main() {
	eight := []int{38, 27, 43, 3, 9, 82, 10, 3}
	mergeSort(eight, make([]int, 8))
	fmt.Println(eight)

	m := make([]int, 2000)
	for i := range m {
		m[i] = i
	}
	r := newDraw(7)
	for i := len(m) - 1; i > 0; i-- {
		swap(m, i, int(r.below(int32(i+1))))
	}
	q := append([]int(nil), m...)

	writes = 0
	mergeSort(m, make([]int, len(m)))
	fmt.Println("merge sort:", writes, "writes")
	writes = 0
	quick(q, newDraw(42))
	fmt.Println("quicksort: ", writes, "writes")
}
```

```output
[3 3 9 10 27 38 43 82]
merge sort: 43904 writes
quicksort:  28672 writes
```

```notes
46 = "Each level copies n items to the desk and back: this is where the fixed cost lives."
60 = "This is what makes merge sort stable: on a tie, the left one, which came first, goes out first."
```

```typescript name=merge-sort.ts
let writes = 0;

function mergeSort(
  a: number[],
  desk: number[],
  lo: number,
  hi: number,
): void {
  if (hi <= lo) return; // 1 item
  const mid = Math.floor((lo + hi) / 2);
  mergeSort(a, desk, lo, mid);
  mergeSort(a, desk, mid + 1, hi);
  merge(a, desk, lo, mid, hi);
}

function merge(
  a: number[],
  desk: number[],
  lo: number,
  mid: number,
  hi: number,
): void {
  for (let k = lo; k <= hi; k++) {
    desk[k] = a[k]; // copy to the desk
    writes++;
  }
  let i = lo;
  let j = mid + 1;
  for (let k = lo; k <= hi; k++) {
    writes++;
    if (i > mid) a[k] = desk[j++];
    else if (j > hi) a[k] = desk[i++];
    else if (desk[j] < desk[i]) a[k] = desk[j++];
    else a[k] = desk[i++]; // tie: left
  }
}

// same recipe as java.util.Random, with a fixed seed
function javaRandom(seed: bigint): (bound: number) => number {
  const mask = (1n << 48n) - 1n;
  let state = (seed ^ 0x5DEECE66Dn) & mask;
  const next = () => {
    state = (state * 0x5DEECE66Dn + 0xBn) & mask;
    return Number(state >> 17n); // 31 bits
  };
  // draws from 0 to bound - 1
  return (bound) => {
    if ((bound & (bound - 1)) === 0)
      return Math.floor((bound * next()) / 2 ** 31);
    for (;;) {
      const bits = next();
      const rest = bits % bound;
      if (bits - rest + (bound - 1) < 2 ** 31) return rest;
    }
  };
}

let draw = javaRandom(42n);

function swap(a: number[], x: number, y: number): void {
  [a[x], a[y]] = [a[y], a[x]];
  writes += 2;
}

function quick(a: number[], lo: number, hi: number): void {
  if (lo >= hi) return;
  swap(a, lo, lo + draw(hi - lo + 1));
  const pivot = a[lo];
  let i = lo;
  for (let j = lo + 1; j <= hi; j++) {
    if (a[j] < pivot) swap(a, ++i, j);
  }
  swap(a, lo, i);
  quick(a, lo, i - 1);
  quick(a, i + 1, hi);
}

const eight = [38, 27, 43, 3, 9, 82, 10, 3];
mergeSort(eight, [], 0, 7);
console.log(eight);

const merged = Array.from({ length: 2000 }, (_, i) => i);
draw = javaRandom(7n);
for (let i = merged.length - 1; i > 0; i--) swap(merged, i, draw(i + 1));
const quicked = [...merged];

writes = 0;
mergeSort(merged, [], 0, 1999);
console.log(`merge sort: ${writes} writes`);
writes = 0;
draw = javaRandom(42n);
quick(quicked, 0, 1999);
console.log(`quicksort:  ${writes} writes`);
```

```output
[
   3,  3,  9, 10,
  27, 38, 43, 82
]
merge sort: 43904 writes
quicksort:  28672 writes
```

```notes
24 = "Each level copies n items to the desk and back: this is where the fixed cost lives."
34 = "This is what makes merge sort stable: on a tie, the left one, which came first, goes out first."
```

```kotlin name=merge_sort.kt
import java.util.Random

var writes = 0L
val random = Random(42)

fun mergeSort(a: IntArray, desk: IntArray, lo: Int, hi: Int) {
    if (hi <= lo) return // 1 item
    val mid = (lo + hi) / 2
    mergeSort(a, desk, lo, mid)
    mergeSort(a, desk, mid + 1, hi)
    merge(a, desk, lo, mid, hi)
}

fun merge(a: IntArray, desk: IntArray, lo: Int, mid: Int, hi: Int) {
    for (k in lo..hi) {
        desk[k] = a[k] // copy to the desk
        writes++
    }
    var i = lo
    var j = mid + 1
    for (k in lo..hi) {
        writes++
        if (i > mid) a[k] = desk[j++]
        else if (j > hi) a[k] = desk[i++]
        else if (desk[j] < desk[i]) a[k] = desk[j++]
        else a[k] = desk[i++] // tie: left
    }
}

fun quick(a: IntArray, lo: Int, hi: Int) {
    if (lo >= hi) return
    swap(a, lo, lo + random.nextInt(hi - lo + 1))
    val pivot = a[lo]
    var i = lo
    for (j in lo + 1..hi)
        if (a[j] < pivot) swap(a, ++i, j)
    swap(a, lo, i)
    quick(a, lo, i - 1)
    quick(a, i + 1, hi)
}

fun swap(a: IntArray, x: Int, y: Int) {
    val t = a[x]
    a[x] = a[y]
    a[y] = t
    writes += 2
}

fun main() {
    val eight = intArrayOf(38, 27, 43, 3, 9, 82, 10, 3)
    mergeSort(eight, IntArray(8), 0, 7)
    println(eight.contentToString())

    val m = IntArray(2000) { it }
    val r = Random(7)
    for (i in m.size - 1 downTo 1) swap(m, i, r.nextInt(i + 1))
    val q = m.copyOf()

    writes = 0
    mergeSort(m, IntArray(m.size), 0, 1999)
    println("merge sort: $writes writes")
    writes = 0
    quick(q, 0, 1999)
    println("quicksort:  $writes writes")
}
```

```output
[3, 3, 9, 10, 27, 38, 43, 82]
merge sort: 43904 writes
quicksort:  28672 writes
```

```notes
16 = "Each level copies n items to the desk and back: this is where the fixed cost lives."
26 = "This is what makes merge sort stable: on a tie, the left one, which came first, goes out first."
```

```php name=merge_sort.php
<?php

declare(strict_types=1);

use Random\Engine\Mt19937;
use Random\Randomizer;

/**
 * @param array<int, int> $a
 * @param array<int, int> $desk
 */
function mergeSort(array &$a, array &$desk, int $lo, int $hi,
    int &$writes): void
{
    if ($hi <= $lo) {
        return; // 1 item
    }
    $mid = intdiv($lo + $hi, 2);
    mergeSort($a, $desk, $lo, $mid, $writes);
    mergeSort($a, $desk, $mid + 1, $hi, $writes);
    merge($a, $desk, $lo, $mid, $hi, $writes);
}

/**
 * @param array<int, int> $a
 * @param array<int, int> $desk
 */
function merge(array &$a, array &$desk, int $lo, int $mid, int $hi,
    int &$writes): void
{
    for ($k = $lo; $k <= $hi; $k++) {
        $desk[$k] = $a[$k]; // copy to the desk
        $writes++;
    }
    $i = $lo;
    $j = $mid + 1;
    for ($k = $lo; $k <= $hi; $k++) {
        $writes++;
        if ($i > $mid) {
            $a[$k] = $desk[$j++];
        } elseif ($j > $hi) {
            $a[$k] = $desk[$i++];
        } elseif ($desk[$j] < $desk[$i]) {
            $a[$k] = $desk[$j++];
        } else {
            $a[$k] = $desk[$i++]; // tie: left
        }
    }
}

/** @param array<int, int> $a */
function quick(array &$a, int $lo, int $hi, Randomizer $random,
    int &$writes): void
{
    if ($lo >= $hi) {
        return;
    }
    swap($a, $lo, $random->getInt($lo, $hi), $writes);
    $pivot = $a[$lo];
    $i = $lo;
    for ($j = $lo + 1; $j <= $hi; $j++) {
        if ($a[$j] < $pivot) {
            swap($a, ++$i, $j, $writes);
        }
    }
    swap($a, $lo, $i, $writes);
    quick($a, $lo, $i - 1, $random, $writes);
    quick($a, $i + 1, $hi, $random, $writes);
}

/** @param array<int, int> $a */
function swap(array &$a, int $x, int $y, int &$writes): void
{
    [$a[$x], $a[$y]] = [$a[$y], $a[$x]];
    $writes += 2;
}

$eight = [38, 27, 43, 3, 9, 82, 10, 3];
$desk = $eight;
$writes = 0;
mergeSort($eight, $desk, 0, 7, $writes);
echo "[", implode(", ", $eight), "]\n";

$m = range(0, 1999);
$shuffler = new Randomizer(new Mt19937(7));
for ($i = count($m) - 1; $i > 0; $i--) {
    swap($m, $i, $shuffler->getInt(0, $i), $writes);
}
$q = $m; // arrays are copied on assignment

$writes = 0;
$desk = $m;
mergeSort($m, $desk, 0, 1999, $writes);
echo "merge sort: $writes writes\n";
$writes = 0;
quick($q, 0, 1999, new Randomizer(new Mt19937(3397)), $writes);
echo "quicksort:  $writes writes\n";
```

```output
[3, 3, 9, 10, 27, 38, 43, 82]
merge sort: 43904 writes
quicksort:  28672 writes
```

```notes
32 = "Each level copies n items to the desk and back: this is where the fixed cost lives."
46 = "This is what makes merge sort stable: on a tie, the left one, which came first, goes out first."
```

```cpp name=merge_sort.cpp
#include <algorithm>
#include <numeric>
#include <print>
#include <random>
#include <utility>
#include <vector>

long long writes = 0;

void merge(std::vector<int>& a, std::vector<int>& desk, int lo, int mid, int hi) {
    for (int k = lo; k <= hi; ++k) {
        desk[k] = a[k]; // copy to the desk
        ++writes;
    }
    int i = lo;
    int j = mid + 1;
    for (int k = lo; k <= hi; ++k) {
        ++writes;
        if (i > mid) {
            a[k] = desk[j++];
        } else if (j > hi) {
            a[k] = desk[i++];
        } else if (desk[j] < desk[i]) {
            a[k] = desk[j++];
        } else {
            a[k] = desk[i++]; // tie: left
        }
    }
}

void merge_sort(std::vector<int>& a, std::vector<int>& desk, int lo, int hi) {
    if (hi <= lo) {
        return; // 1 item
    }
    int mid = (lo + hi) / 2;
    merge_sort(a, desk, lo, mid);
    merge_sort(a, desk, mid + 1, hi);
    merge(a, desk, lo, mid, hi);
}

std::mt19937 random_engine{2361};

void exchange(std::vector<int>& a, int x, int y) {
    std::swap(a[x], a[y]);
    writes += 2;
}

void quick(std::vector<int>& a, int lo, int hi) {
    if (lo >= hi) {
        return;
    }
    std::uniform_int_distribution<int> any(lo, hi);
    exchange(a, lo, any(random_engine));
    int pivot = a[lo];
    int i = lo;
    for (int j = lo + 1; j <= hi; ++j) {
        if (a[j] < pivot) {
            exchange(a, ++i, j);
        }
    }
    exchange(a, lo, i);
    quick(a, lo, i - 1);
    quick(a, i + 1, hi);
}

int main() {
    std::vector<int> eight{38, 27, 43, 3, 9, 82, 10, 3};
    std::vector<int> desk(8);
    merge_sort(eight, desk, 0, 7);
    std::println("{}", eight);

    std::vector<int> m(2000);
    std::iota(m.begin(), m.end(), 0);
    std::mt19937 r{7};
    std::ranges::shuffle(m, r);
    std::vector<int> q = m;

    desk.resize(m.size());
    writes = 0;
    merge_sort(m, desk, 0, 1999);
    std::println("merge sort: {} writes", writes);
    writes = 0;
    quick(q, 0, 1999);
    std::println("quicksort:  {} writes", writes);
}
```

```output
[3, 3, 9, 10, 27, 38, 43, 82]
merge sort: 43904 writes
quicksort:  28672 writes
```

```notes
12 = "Each level copies its slice to `desk` and back."
26 = "On a tie the left item goes first: merge sort stays stable."
45 = "`exchange` counts two writes per swap."
```

```panel
kind = "bars"
title = "Writes on the same shuffled list of 2,000"
caption = "A swap counts as 2 writes. Merge sort copies each item out and back on each of the ~11 levels, on any input."
items = [
  { label = "merge sort", value = 43904.0, color = "erro", text = "43,904" },
  { label = "random quicksort", value = 28672.0, color = "ok", text = "28,672" },
]
```

# Sorting in the Java backend

- Arrays.sort(int[]) uses dual-pivot quicksort, unstable. It doesn't matter: equal ints can't be told apart.
- List.sort, Collections.sort and Arrays.sort(Object[]) use TimSort: a stable merge sort.
- With a stable sort, I sort by the secondary key, then by the primary, or use thenComparing.
- ORDER BY without a unique tiebreaker: pagination repeats or skips items. I put the id last.
- A sort bigger than work_mem goes to disk; with LIMIT, PostgreSQL uses a top-N heapsort.

## ideia.md

```md
# Two algorithms in the same Arrays.sort
- **Primitives** (`int[]`, `long[]`): dual-pivot quicksort. Fast, in place, **unstable**.
- **Objects**: **TimSort**, a **stable** merge sort, close to O(n) on an almost sorted list.
- **Stable**: emails by sender, then by date. On the same day, still by sender.
- Two passes: **secondary** key first, **primary** after.
```

```notes
2 = "It doesn't matter: nobody can tell whether two 7s swapped places."
```

```panel
kind = "table"
title = "Which sort runs"
header = ["Call", "Algorithm", "Stable?"]
rows = [
  ["`Arrays.sort(int[])`", "dual-pivot quicksort", "no"],
  ["`Arrays.sort(Object[])`", "TimSort", "yes"],
  ["`List.sort`, `Collections.sort`", "TimSort", "yes"],
]
```

## Orders.java

```java
import java.util.*;

public class Orders {
    record Order(String customer, int day) {}

    public static void main(String[] args) {
        var orders = new ArrayList<>(List.of(
            new Order("Bia", 12),
            new Order("Ana", 9),
            new Order("Bia", 3),
            new Order("Ana", 15),
            new Order("Caio", 1)));

        orders.sort(Comparator
            .comparing(Order::customer)
            .thenComparingInt(Order::day));

        for (var o : orders)
            System.out.println(o.customer()
                + " day " + o.day());
    }
}
```

```output
Ana day 9
Ana day 15
Bia day 3
Bia day 12
Caio day 1
```

```notes
14 = "`List.sort` is TimSort: stable."
16 = "An explicit tiebreaker, not relying on stability. In the database, ORDER BY with no tiebreaker returns ties in any order, varying between queries."
```

## incidente-paginacao.log

{{quiz:c4-incident-1}}

## incidente-explain.log

{{quiz:c4-incident-2}}

# Sorting in the Rust backend {track=rust}

- `sort`, `sort_by` and `sort_by_key` are stable (an adaptive merge sort, with extra memory); `sort_unstable` sorts in place, without allocating, and is unstable. It doesn't matter for `u32`: equal values can't be told apart.
- `sort()` needs `Ord`, and `f64` only has `PartialOrd`: for floats I use `sort_by` with `total_cmp`.
- With a stable sort, I sort by the secondary key, then by the primary, or put both in a tuple in `sort_by_key`.
- ORDER BY without a unique tiebreaker: pagination repeats or skips items. I put the id last.
- A sort bigger than work_mem goes to disk; with LIMIT, PostgreSQL uses a top-N heapsort.

## ideia.md

```md
# Two sorts on the same slice
- **`sort`, `sort_by`, `sort_by_key`**: an adaptive merge sort, **stable**, with extra memory. Close to O(n) on an almost sorted list.
- **`sort_unstable`**: an **in-place** quicksort, no allocation, **unstable**.
- **Stable**: emails by sender, then by date. On the same day, still by sender.
- Two passes: **secondary** key first, **primary** after.
- `sort()` needs **`Ord`**, a total order. `f64` only has `PartialOrd`: NaN doesn't compare with anyone.
```

```notes
2 = "Java uses another adaptive merge sort, TimSort."
3 = "It doesn't matter for `u32`: nobody can tell whether two 7s swapped places."
6 = "`sort()` on a `Vec<f64>` doesn't even compile. With `sort_by(|a, b| a.total_cmp(b))`, NaN gets a fixed place."
```

```panel
kind = "table"
title = "Which sort runs"
header = ["Call", "Algorithm", "Stable?"]
rows = [
  ["`sort`, `sort_by`, `sort_by_key`", "adaptive merge sort", "yes"],
  ["`sort_unstable`, `sort_unstable_by`", "in-place quicksort", "no"],
]
```

## orders.rs

```rust
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Order {
    customer: &'static str,
    day: u32,
}

fn main() {
    let mut orders = vec![
        Order { customer: "Bia", day: 12 },
        Order { customer: "Ana", day: 9 },
        Order { customer: "Bia", day: 3 },
        Order { customer: "Ana", day: 15 },
        Order { customer: "Caio", day: 1 },
    ];

    // derive(Ord) compares field by field: customer, then day
    orders.sort();

    for p in &orders {
        println!("{} day {}", p.customer, p.day);
    }

    // f64 only has PartialOrd (NaN): it needs an explicit criterion
    let mut values: Vec<f64> = vec![30.5, 12.0, 99.9, 45.25];
    values.sort_by(|a, b| b.total_cmp(a));
    println!("{values:?}");
}
```

```output
Ana day 9
Ana day 15
Bia day 3
Bia day 12
Caio day 1
[99.9, 45.25, 30.5, 12.0]
```

```notes
17 = "`sort` is stable, but it isn't needed here: `day` is the 2nd field and breaks the tie. In the database, with no tiebreaker, ties come out in any order."
25 = "`total_cmp` gives `f64` a total order: NaN gets a fixed place, instead of the `None` that `partial_cmp` returns."
```

# Sorting in the Python backend {track=python}

- `sorted(x)` returns a new list; `list.sort()` sorts in place and returns `None`. Both use Timsort: stable, with extra memory, and close to O(n) on almost sorted data.
- `key=` says what to compare. Comparing `None` with a number raises `TypeError`.
- With a stable sort, I sort by the secondary key, then by the primary, or use a tuple as the key.
- ORDER BY without a unique tiebreaker: pagination repeats or skips items. I put the id last.
- A sort bigger than work_mem goes to disk; with LIMIT, PostgreSQL uses a top-N heapsort.

## ideia.md

```md
# Two ways, one algorithm
- **`sorted(x)`** builds a new list; **`x.sort()`** changes the list itself.
- **Timsort** is an adaptive, **stable** merge sort: it uses stretches already in order.
- **Stable**: emails by sender, then by date. On the same day, still by sender.
- Two passes: **secondary** key first, **primary** after.
- `key=` is computed once per item, and the comparisons use the result.
```

```notes
3 = "Java uses the same kind of algorithm for objects."
```

```panel
kind = "table"
title = "Which sort runs"
header = ["Call", "Result", "Stable?"]
rows = [
  ["`sorted(x)`", "new list", "yes"],
  ["`x.sort()`", "the list itself", "yes"],
  ["`heapq.nlargest(n, x)`", "the n largest", "ties as in `sorted`"],
]
```

## orders.py

```python
from dataclasses import dataclass


@dataclass(order=True)
class Order:
    customer: str
    day: int


orders = [
    Order("Bia", 12),
    Order("Ana", 9),
    Order("Bia", 3),
    Order("Ana", 15),
    Order("Caio", 1),
]

# order=True compares field by field: customer, then day
for p in sorted(orders):
    print(f"{p.customer} day {p.day}")

# None doesn't compare with numbers: the key decides where it goes
values = [30.5, None, 99.9, 45.25]
values.sort(key=lambda v: (v is None, -(v or 0)))
print(values)
```

```output
Ana day 9
Ana day 15
Bia day 3
Bia day 12
Caio day 1
[99.9, 45.25, 30.5, None]
```

```notes
4 = "Generates the comparisons, field by field, in declaration order."
24 = "The tuple puts the `None`s last and the numbers from largest to smallest."
```
# Sorting in the Go backend {track=go}

- Go has no TimSort: `slices.SortStableFunc` is its stable sort.
- ORDER BY needs a unique tiebreaker, or pages repeat items.
- A sort over work_mem goes to disk; LIMIT allows a top-N heapsort.

## ideia.md

```md
# Two families in `slices`
- **`slices.Sort`, `slices.SortFunc`**: **pdqsort** (pattern-defeating quicksort), in place, **unstable**.
- **`slices.SortStableFunc`**: **stable**, ties keep their order.
- Two passes: **secondary** key first, **primary** after.
- `cmp.Compare` returns negative, zero or positive; `cmp.Or` chains keys.
```

```panel
kind = "table"
title = "Which sort"
header = ["Call", "Stable?"]
rows = [
  ["`slices.Sort`", "no"],
  ["`slices.SortFunc`", "no"],
  ["`slices.SortStableFunc`", "yes"],
]
```

## orders.go

```go
package main

import (
	"cmp"
	"fmt"
	"slices"
)

type order struct {
	customer string
	day      int
}

func main() {
	orders := []order{
		{"Bia", 12},
		{"Ana", 9},
		{"Bia", 3},
		{"Ana", 15},
		{"Caio", 1},
	}

	slices.SortFunc(orders, func(a, b order) int {
		return cmp.Or(
			cmp.Compare(a.customer, b.customer),
			cmp.Compare(a.day, b.day),
		)
	})

	for _, o := range orders {
		fmt.Println(o.customer, "day", o.day)
	}
}
```

```output
Ana day 9
Ana day 15
Bia day 3
Bia day 12
Caio day 1
```

```notes
23 = "Unstable: the second key orders the ties."
24 = "First non-zero result wins."
```

## incidente-busca.log

{{quiz:c4-incident-3}}

## incidente-relatorio.log

{{quiz:c4-incident-4}}

# Sorting in the Node backend {track=js-ts}

- `sort()` changes the array and returns it; `toSorted()` returns a copy. Both are stable.
- Numbers need `(a, b) => a - b`.
- Two keys: chain them with `||`.
- ORDER BY with no unique tiebreaker repeats or skips items on pages.
- Over work_mem, sorting goes to disk; LIMIT allows top-N heapsort.

## ideia.md

```md
# Sorting an array
- **`sort(compare)`** reorders the array; **`toSorted(compare)`** builds a new one.
- V8 uses **TimSort**, **stable**.
- `compare(a, b)`: negative puts a first, positive puts b first, zero is a tie.
- With no `compare`, items are compared as strings.
- `localeCompare` follows a language's rules.
```

```panel
kind = "table"
title = "Which call"
header = ["Call", "Returns", "Stable?"]
rows = [
  ["`sort`", "the same array", "yes"],
  ["`toSorted`", "a new array", "yes"],
]
```

## orders.ts

```typescript
type Order = { customer: string; day: number };

const orders: Order[] = [
  { customer: "Bia", day: 12 },
  { customer: "Ana", day: 9 },
  { customer: "Bia", day: 3 },
  { customer: "Ana", day: 15 },
  { customer: "Caio", day: 1 },
];

const sorted = orders.toSorted(
  (a, b) => a.customer.localeCompare(b.customer, "en-US") || a.day - b.day,
);

for (const { customer, day } of sorted) console.log(`${customer} day ${day}`);
console.log("original still starts with", orders[0].customer);
console.log("no compare function:", [10, 9, 1].toSorted());
```

```output
Ana day 9
Ana day 15
Bia day 3
Bia day 12
Caio day 1
original still starts with Bia
no compare function: [ 1, 10, 9 ]
```

```notes
12 = "When the names tie, `localeCompare` gives 0 and `||` moves on to the day."
17 = "Compared as text: '10' comes before '9'."
```

## incidente-catalogo.log

{{quiz:c4-incident-5}}

# Sorting in the Kotlin backend {track=kotlin}

- `sorted`, `sortedBy` and `sortedWith` return a new list; `sort`, `sortBy` and `sortWith` reorder the `MutableList` itself. On lists, all of them are stable (TimSort on the JVM); `IntArray.sort()` is a dual-pivot quicksort, unstable, and equal ints can't be told apart.
- Two keys: `compareBy { }.thenBy { }`, with `compareByDescending` and `thenByDescending` to flip one of them. Or two stable passes: secondary key first, then primary.
- ORDER BY without a unique tiebreaker: pagination repeats or skips items. I put the id last.
- A sort bigger than work_mem goes to disk; with LIMIT, PostgreSQL uses a top-N heapsort.

## ideia.md

```md
# Sorting a list
- **`sorted…`** builds a new list; **`sort…`** changes the `MutableList` itself.
- On the JVM, lists are sorted by **TimSort**, a **stable** merge sort, close to O(n) on an almost sorted list.
- **Stable**: emails by sender, then by date. On the same day, still by sender.
- Two passes: **secondary** key first, **primary** after.
- `compareBy` names the key; `thenBy` breaks the tie.
```

```notes
3 = "Java uses the same TimSort: on the JVM, it is what Kotlin calls."
```

```panel
kind = "table"
title = "Which sort runs"
header = ["Call", "Algorithm", "Stable?"]
rows = [
  ["`sort`, `sortBy`, `sortWith` (list)", "TimSort", "yes"],
  ["`sorted`, `sortedBy`, `sortedWith`", "TimSort, on a copy", "yes"],
  ["`IntArray.sort()`", "dual-pivot quicksort", "no"],
]
```

## orders.kt

```kotlin
data class Order(val customer: String, val day: Int)

fun main() {
    val orders = mutableListOf(
        Order("Bia", 12),
        Order("Ana", 9),
        Order("Bia", 3),
        Order("Ana", 15),
        Order("Caio", 1),
    )

    orders.sortWith(
        compareBy<Order> { it.customer }
            .thenBy { it.day },
    )

    for (o in orders) println("${o.customer} day ${o.day}")
}
```

```output
Ana day 9
Ana day 15
Bia day 3
Bia day 12
Caio day 1
```

```notes
12 = "`sortWith` reorders the list itself, with TimSort: stable."
14 = "An explicit tiebreaker, not relying on stability. In the database, ORDER BY with no tiebreaker returns ties in any order, varying between queries."
```

## incidente-placar.log

{{quiz:c4-incident-6}}

# Sorting in the PHP backend {track=php}

- `sort` and `usort` reorder the array you pass; since PHP 8.0 both are stable: ties keep their order.
- Two keys: compare two arrays with `<=>` inside `usort`. Or two stable passes: secondary key first, then primary.
- ORDER BY without a unique tiebreaker: pagination repeats or skips items. I put the id last.
- A sort bigger than work_mem goes to disk; with LIMIT, PostgreSQL uses a top-N heapsort.

## ideia.md

```md
# Sorting an array
- **`sort`** and **`usort`** change the array you pass; they don't build a new one.
- The engine mixes insertion sort and quicksort and is **stable** since PHP 8.0.
- **Stable**: emails by sender, then by date. On the same day, still by sender.
- Two passes: **secondary** key first, **primary** after.
- `<=>` answers -1, 0 or 1; two arrays are compared element by element.
```

```panel
kind = "table"
title = "Which sort to call"
header = ["Call", "Who compares", "Stable?"]
rows = [
  ["`sort`", "PHP, ascending", "yes"],
  ["`rsort`", "PHP, descending", "yes"],
  ["`usort`", "your function", "yes"],
]
```

## orders.php

```php
<?php

declare(strict_types=1);

final readonly class Order
{
    public function __construct(
        public string $customer,
        public int $day,
    ) {}
}

$orders = [
    new Order("Bia", 12),
    new Order("Ana", 9),
    new Order("Bia", 3),
    new Order("Ana", 15),
    new Order("Caio", 1),
];

usort($orders, fn (Order $x, Order $y): int =>
    [$x->customer, $x->day] <=> [$y->customer, $y->day]);

foreach ($orders as $o) {
    echo "{$o->customer} day {$o->day}\n";
}
```

```output
Ana day 9
Ana day 15
Bia day 3
Bia day 12
Caio day 1
```

```notes
21 = "`usort` reorders the array itself, and it is stable."
22 = "An explicit tiebreaker, not relying on stability. In the database, ORDER BY with no tiebreaker returns ties in any order, varying between queries."
```

## incidente-versao.log

{{quiz:c4-incident-7}}

# Sorting in the C++ backend {track=c-cpp}

- `std::sort` and `std::ranges::sort` are unstable; `std::stable_sort` and `std::ranges::stable_sort` keep ties in their order, using extra memory when there is some.
- The comparator must be a strict weak ordering; breaking that is undefined behavior.
- Two keys: `std::tie` in one comparator. Or two passes: secondary key first, then a stable sort by the primary.
- ORDER BY without a unique tiebreaker: pagination repeats or skips items. I put the id last.
- A sort bigger than work_mem goes to disk; with LIMIT, PostgreSQL uses a top-N heapsort.

## ideia.md

```md
# Two sorts on the same vector
- **`std::sort`**: introsort (quicksort that falls back to heapsort), O(n log n), **unstable**.
- **`std::stable_sort`**: **stable**, with an extra buffer.
- **Stable**: emails by sender, then by date. On the same day, still by sender.
- Two passes: **secondary** key first, **primary** after.
- The comparator answers "does a come before b?".
```

```panel
kind = "table"
title = "Which sort runs"
header = ["Call", "Extra memory", "Stable?"]
rows = [
  ["`std::sort`, `std::ranges::sort`", "no buffer", "no"],
  ["`std::stable_sort`, `std::ranges::stable_sort`", "a buffer", "yes"],
]
```

## orders.cpp

```cpp
#include <algorithm>
#include <print>
#include <string>
#include <tuple>
#include <vector>

struct Order {
    std::string customer;
    int day;
};

int main() {
    std::vector<Order> orders{
        {"Bia", 12}, {"Ana", 9}, {"Bia", 3}, {"Ana", 15}, {"Caio", 1},
    };

    std::ranges::sort(orders, [](const Order& a, const Order& b) {
        return std::tie(a.customer, a.day) < std::tie(b.customer, b.day);
    });

    for (const Order& o : orders) {
        std::println("{} day {}", o.customer, o.day);
    }
}
```

```output
Ana day 9
Ana day 15
Bia day 3
Bia day 12
Caio day 1
```

```notes
17 = "`std::ranges::sort` takes the whole vector and a comparator."
18 = "`std::tie` compares `customer` first, then `day`."
```

# Going deeper: what the interviewer digs into

- Real sorts pick the pivot from a sample, like the median of three; introsort switches to heapsort when the stack goes past a limit proportional to log n.
- A fixed, known pivot rule is attack leverage: whoever controls the input builds the quadratic case and burns CPU.
- 100 GB with 8 GB of memory: I sort chunks, write runs and merge k runs with a min-heap, O(N log k) of CPU, but disk dominates.
- Across several machines, each one sorts its part, the data is redistributed by key range and each one merges its own: that's the shuffle of MapReduce and Spark.

## pivos.md

```md
# How real sorts pick the pivot
- **Median of three**: look at the first, the middle and the last and use the middle one. On a sorted list, it gives the exact middle.
- Random draws and medians guarantee nothing: bad luck or a crafted input still go deep.
- **Introsort**: a quicksort that watches the stack. Past a limit proportional to log n, it switches to **heapsort** for that part.
- `Arrays.sort` for primitives picks two pivots among five samples and also falls back to heapsort.
- A fixed, known pivot is leverage: the attacker builds the quadratic input and burns **CPU** (Central Processing Unit). It's a denial of service.
- Quicksort wins through **cache locality**.
- Merge sort wins on **linked lists** and on data that doesn't fit in memory.
```

```notes
4 = "Heapsort builds a heap and takes out one item at a time: always O(n log n), but with a higher fixed cost than quicksort."
7 = "The processor fetches memory in blocks; whoever reads neighbors uses the whole block."
8 = "With no numbered positions, you can't jump to the middle or swap by index. Merging is just relinking pointers."
```

## MergeK.java

```java
import java.util.*;

public class MergeK {
    record Head(int value, int run) {}

    public static void main(String[] args) {
        int[][] runs = {         // already on disk
            {3, 17, 40}, {1, 8, 22, 50},
            {5, 9}, {2, 30, 31}};
        int[] next = new int[runs.length];
        var heap = new PriorityQueue<Head>(
            Comparator.comparingInt(Head::value));
        for (int c = 0; c < runs.length; c++) {
            heap.offer(new Head(runs[c][0], c));
            next[c] = 1;
        }

        var out = new ArrayList<Integer>();
        while (!heap.isEmpty()) {
            Head h = heap.poll();
            out.add(h.value());
            int c = h.run();
            if (next[c] < runs[c].length)
                heap.offer(new Head(
                    runs[c][next[c]++], c));
        }
        System.out.println(out);
        System.out.println(out.size()
            + " items went through a heap of "
            + runs.length);
    }
}
```

```output
[1, 2, 3, 5, 8, 9, 17, 22, 30, 31, 40, 50]
12 items went through a heap of 4
```

```notes
11 = "The heap holds only k items: each pass costs log k, not log N."
20 = "Takes the smallest; below, puts back the next one from the same run."
```

```rust name=merge_k.rs
use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn main() {
    let runs = [
        // already on disk
        vec![3, 17, 40],
        vec![1, 8, 22, 50],
        vec![5, 9],
        vec![2, 30, 31],
    ];
    let mut next = vec![1; runs.len()];
    let mut heap = BinaryHeap::new(); // max-heap: Reverse makes it a min-heap
    for (c, run) in runs.iter().enumerate() {
        heap.push(Reverse((run[0], c)));
    }

    let mut out = Vec::new();
    while let Some(Reverse((value, c))) = heap.pop() {
        out.push(value);
        if next[c] < runs[c].len() {
            heap.push(Reverse((runs[c][next[c]], c)));
            next[c] += 1;
        }
    }
    println!("{out:?}");
    println!("{} items went through a heap of {}", out.len(), runs.len());
}
```

```output
[1, 2, 3, 5, 8, 9, 17, 22, 30, 31, 40, 50]
12 items went through a heap of 4
```

```notes
13 = "The heap holds only k items: each pass costs log k, not log N."
19 = "Takes the smallest; below, puts back the next one from the same run."
```

```python name=merge_k.py
import heapq

runs = [[3, 17, 40], [1, 8, 22, 50], [5, 9], [2, 30, 31]]  # already on disk
position = [1] * len(runs)
heap = [(run[0], c) for c, run in enumerate(runs)]
heapq.heapify(heap)

out = []
while heap:
    value, c = heapq.heappop(heap)
    out.append(value)
    if position[c] < len(runs[c]):
        heapq.heappush(heap, (runs[c][position[c]], c))
        position[c] += 1
print(out)
print(f"{len(out)} items went through a heap of {len(runs)}")
```

```output
[1, 2, 3, 5, 8, 9, 17, 22, 30, 31, 40, 50]
12 items went through a heap of 4
```

```notes
6 = "The heap holds only k items: each pass costs log k, not log N. `heapq.merge` does this for you."
10 = "Takes the smallest; below, puts back the next one from the same run."
```

```go name=merge_k.go
package main

import (
	"container/heap"
	"fmt"
)

type head struct{ value, run int }

// container/heap keeps on top whoever Less puts first
type heads []head

func (h heads) Len() int           { return len(h) }
func (h heads) Less(i, j int) bool { return h[i].value < h[j].value }
func (h heads) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *heads) Push(x any)        { *h = append(*h, x.(head)) }
func (h *heads) Pop() any {
	old := *h
	last := old[len(old)-1]
	*h = old[:len(old)-1]
	return last
}

func main() {
	runs := [][]int{ // already on disk
		{3, 17, 40}, {1, 8, 22, 50},
		{5, 9}, {2, 30, 31},
	}
	next := make([]int, len(runs))
	h := &heads{}
	for c, run := range runs {
		heap.Push(h, head{run[0], c})
		next[c] = 1
	}

	var out []int
	for h.Len() > 0 {
		top := heap.Pop(h).(head)
		out = append(out, top.value)
		c := top.run
		if next[c] < len(runs[c]) {
			heap.Push(h, head{runs[c][next[c]], c})
			next[c]++
		}
	}
	fmt.Println(out)
	fmt.Println(len(out), "items went through a heap of", len(runs))
}
```

```output
[1 2 3 5 8 9 17 22 30 31 40 50]
12 items went through a heap of 4
```

```notes
32 = "The heap holds only k items: each pass costs log k, not log N."
38 = "Takes the smallest; below, puts back the next one from the same run."
```

```typescript name=merge-k.ts
type Head = { value: number; run: number };

// Node ships no priority queue: a tiny min-heap in an array
const heap: Head[] = [];

function offer(head: Head): void {
  let i = heap.push(head) - 1;
  while (i > 0) {
    const parent = (i - 1) >> 1;
    if (heap[parent].value <= heap[i].value) return;
    [heap[i], heap[parent]] = [heap[parent], heap[i]];
    i = parent;
  }
}

function poll(): Head {
  const top = heap[0];
  const last = heap.pop()!;
  if (heap.length > 0) heap[0] = last;
  for (let i = 0; ; ) {
    let child = 2 * i + 1;
    const right = child + 1;
    if (right < heap.length && heap[right].value < heap[child].value) {
      child = right;
    }
    if (child >= heap.length || heap[i].value <= heap[child].value) return top;
    [heap[i], heap[child]] = [heap[child], heap[i]];
    i = child;
  }
}

// on disk
const runs = [[3, 17, 40], [1, 8, 22, 50], [5, 9], [2, 30, 31]];
const next = runs.map(() => 1);
runs.forEach((values, run) => offer({ value: values[0], run }));

const out: number[] = [];
while (heap.length > 0) {
  const { value, run } = poll();
  out.push(value);
  if (next[run] < runs[run].length) {
    offer({ value: runs[run][next[run]++], run });
  }
}
console.log(out.join(" "));
console.log(`${out.length} items went through a heap of ${runs.length}`);
```

```output
1 2 3 5 8 9 17 22 30 31 40 50
12 items went through a heap of 4
```

```notes
4 = "The heap holds only k items: each pass costs log k, not log N."
39 = "Takes the smallest; below, puts back the next one from the same run."
```

```kotlin name=merge_k.kt
import java.util.PriorityQueue

data class Head(val value: Int, val run: Int)

fun main() {
    val runs = listOf(              // already on disk
        listOf(3, 17, 40), listOf(1, 8, 22, 50),
        listOf(5, 9), listOf(2, 30, 31),
    )
    val next = IntArray(runs.size)
    val heap = PriorityQueue<Head>(compareBy { it.value })
    for (c in 0 until runs.size) {
        heap.offer(Head(runs[c][0], c))
        next[c] = 1
    }

    val out = mutableListOf<Int>()
    while (heap.isNotEmpty()) {
        val h = heap.poll()
        out.add(h.value)
        val c = h.run
        if (next[c] < runs[c].size)
            heap.offer(Head(runs[c][next[c]++], c))
    }
    println(out)
    println("${out.size} items went through a heap of ${runs.size}")
}
```

```output
[1, 2, 3, 5, 8, 9, 17, 22, 30, 31, 40, 50]
12 items went through a heap of 4
```

```notes
11 = "The heap holds only k items: each pass costs log k, not log N."
19 = "Takes the smallest; below, puts back the next one from the same run."
```

```php name=merge_k.php
<?php

declare(strict_types=1);

$runs = [ // already on disk
    [3, 17, 40], [1, 8, 22, 50],
    [5, 9], [2, 30, 31],
];
$next = array_fill(0, count($runs), 1);
$heap = new SplMinHeap();
foreach ($runs as $c => $run) {
    $heap->insert([$run[0], $c]);
}

$out = [];
while (!$heap->isEmpty()) {
    [$value, $c] = $heap->extract();
    $out[] = $value;
    if ($next[$c] < count($runs[$c])) {
        $heap->insert([$runs[$c][$next[$c]++], $c]);
    }
}
echo "[", implode(", ", $out), "]\n";
echo count($out), " items went through a heap of ", count($runs), "\n";
```

```output
[1, 2, 3, 5, 8, 9, 17, 22, 30, 31, 40, 50]
12 items went through a heap of 4
```

```notes
10 = "The heap holds only k items: each pass costs log k, not log N. Arrays compare element by element, so the value decides."
17 = "Takes the smallest; below, puts back the next one from the same run."
```

```cpp name=merge_k.cpp
#include <cstddef>
#include <print>
#include <queue>
#include <vector>

struct Head {
    int value;
    std::size_t run;
};

struct Larger {
    bool operator()(const Head& a, const Head& b) const { return a.value > b.value; }
};

int main() {
    std::vector<std::vector<int>> runs = {
        // already on disk
        {3, 17, 40},
        {1, 8, 22, 50},
        {5, 9},
        {2, 30, 31},
    };
    std::vector<std::size_t> next(runs.size(), 1);
    std::priority_queue<Head, std::vector<Head>, Larger> heap;
    for (std::size_t c = 0; c < runs.size(); ++c) {
        heap.push({runs[c][0], c});
    }

    std::vector<int> out;
    while (!heap.empty()) {
        Head h = heap.top();
        heap.pop();
        out.push_back(h.value);
        std::size_t c = h.run;
        if (next[c] < runs[c].size()) {
            heap.push({runs[c][next[c]++], c});
        }
    }
    std::println("{}", out);
    std::println("{} items went through a heap of {}", out.size(), runs.size());
}
```

```output
[1, 2, 3, 5, 8, 9, 17, 22, 30, 31, 40, 50]
12 items went through a heap of 4
```

```notes
12 = "`priority_queue` keeps the largest on top; `Larger` flips it to the smallest."
26 = "One item per run: the heap never holds more than k."
```

```panel
kind = "list"
title = "Sorting 100 GB with 8 GB of memory"
items = [
  "Phase 1: read chunks that fit, sort and write each one. That's a **run**.",
  "Phase 2: merge the k runs with a min-heap: O(N log k) of CPU.",
  "Disk dominates: everything is read and written again.",
  "A buffer for each run: one pass. Too many runs: several, each rereading everything.",
  "Several machines: each one sorts its part, redistributes by key range and merges its own range.",
]
```
