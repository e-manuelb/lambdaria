+++
title = "Binary search and Big O notation"
npc = "Bissecta, the Mage of the Middle"
hello = [
  "Think of a number from 1 to 100. I'll get it in 7 spells, at most.",
  "My secret? I cut the scroll in half. But only if it's in order.",
]
after = "List doubled? I only need one more spell. Now it's your turn."

[techniques.cut-in-half]
name = "Cut in half"
desc = "In a sorted list with direct access to the middle, each guess discards half: O(log n)."

[techniques.midpoint-without-overflow]
name = "Midpoint without overflow"
desc = "Use lo + (hi - lo) / 2: lo + hi goes past 2.1 billion, wraps around and turns negative."

[techniques.real-n]
name = "What is the real n"
desc = "Before rewriting an O(n²), ask for the largest realistic n: 50 items are only 2,500 operations."
+++

# Cut in half, and what it requires

- Each guess cuts what's left in half: the list doubles, I pay just +1 guess; a billion fits in 30.
- It only works on a list sorted by the same criterion as the search, with direct access to the middle, as in an array.
- Out of order, Java's binarySearch doesn't complain: it silently returns garbage.

## ideia.md

```md
# Always the middle
Number from 1 to 100: guess 50. "Too low" erases half at once.
Each guess cuts what's left in half: about log₂ n guesses, **O(log n)**. The list doubles, +1 guess.
Mental math: 2¹⁰ ≈ a thousand, 2²⁰ ≈ a million, 2³⁰ ≈ a billion.
Requirement 1: list **sorted by the same criterion** as the search.
Requirement 2: **direct access to the middle** in O(1). Array and ArrayList yes; LinkedList no.
```

```notes
6 = "Each node only knows the next one: reaching the middle takes n/2 hops before the 1st guess."
```

```panel
kind = "table"
title = "Worst case, in guesses"
caption = "A thousand times more items, only about 10 more guesses."
header = ["n", "one by one", "binary"]
rows = [
  ["100", "100", "7"],
  ["1 million", "1,000,000", "20"],
  ["1 billion", "1,000,000,000", "30"],
]
```

## BinarySearch.java

```java
public class BinarySearch {
    static int search(int[] list, int target) {
        int low = 0, high = list.length - 1;
        int guesses = 0;
        while (low <= high) {
            int mid = low + (high - low) / 2;
            guesses++;
            if (list[mid] == target) {
                System.out.println(guesses + " guesses");
                return mid;
            }
            if (list[mid] > target) high = mid - 1;
            else low = mid + 1;
        }
        return -1;
    }

    static int[] from1To(int n) {
        int[] list = new int[n];
        for (int i = 0; i < n; i++) list[i] = i + 1;
        return list;
    }

    public static void main(String[] args) {
        System.out.print("63 in 1..100: ");
        search(from1To(100), 63);

        // worst case: search for the last one
        for (int n : new int[] {100, 200, 1_000_000}) {
            System.out.print("last of " + n + ": ");
            search(from1To(n), n);
        }
    }
}
```

```output
63 in 1..100: 6 guesses
last of 100: 7 guesses
last of 200: 8 guesses
last of 1000000: 20 guesses
```

```notes
5 = "As long as someone is left to look at."
6 = "Why not (low + high) / 2? Ch. 3."
12 = "The middle was already checked: cut with ±1."
```

```rust name=binary_search.rs
fn search(list: &[u32], target: u32) -> Option<usize> {
    let mut low: isize = 0;
    let mut high = list.len() as isize - 1; // signed: high reaches -1
    let mut guesses = 0;
    while low <= high {
        let mid = low + (high - low) / 2;
        guesses += 1;
        let value = list[mid as usize];
        if value == target {
            println!("{guesses} guesses");
            return Some(mid as usize);
        }
        if value > target {
            high = mid - 1;
        } else {
            low = mid + 1;
        }
    }
    None
}

fn from_1_to(n: u32) -> Vec<u32> {
    (1..=n).collect()
}

fn main() {
    print!("63 in 1..100: ");
    search(&from_1_to(100), 63);

    // worst case: search for the last one
    for n in [100, 200, 1_000_000] {
        print!("last of {n}: ");
        search(&from_1_to(n), n);
    }
}
```

```output
63 in 1..100: 6 guesses
last of 100: 7 guesses
last of 200: 8 guesses
last of 1000000: 20 guesses
```

```notes
3 = "Signed: at the end of the list high drops to -1, and in a usize that would be an error."
5 = "As long as someone is left to look at."
6 = "Why not (low + high) / 2? Ch. 3."
14 = "The middle was already checked: cut with ±1."
```

```python name=binary_search.py
def search(items, target):
    low, high = 0, len(items) - 1
    guesses = 0
    while low <= high:
        mid = (low + high) // 2
        guesses += 1
        if items[mid] == target:
            print(f"{guesses} guesses")
            return mid
        if items[mid] > target:
            high = mid - 1
        else:
            low = mid + 1
    return None


print("63 in 1..100: ", end="")
search(range(1, 101), 63)

# worst case: search for the last one
for n in (100, 200, 1_000_000):
    print(f"last of {n}: ", end="")
    search(range(1, n + 1), n)
```

```output
63 in 1..100: 6 guesses
last of 100: 7 guesses
last of 200: 8 guesses
last of 1000000: 20 guesses
```

```notes
4 = "As long as someone is left to look at."
5 = "A Python int never overflows, so this sum is safe here. With fixed-size integers it isn't: Ch. 3."
11 = "The middle was already checked: cut with ±1."
18 = "A range works out any position on the spot: direct access, with no list built."
```

```go name=binary_search.go
package main

import "fmt"

func search(list []int, target int) int {
	low, high := 0, len(list)-1
	guesses := 0
	for low <= high {
		mid := low + (high-low)/2
		guesses++
		if list[mid] == target {
			fmt.Printf("%d guesses\n", guesses)
			return mid
		}
		if list[mid] > target {
			high = mid - 1
		} else {
			low = mid + 1
		}
	}
	return -1
}

func from1To(n int) []int {
	list := make([]int, n)
	for i := range list {
		list[i] = i + 1
	}
	return list
}

func main() {
	fmt.Print("63 in 1..100: ")
	search(from1To(100), 63)

	// worst case: search for the last one
	for _, n := range []int{100, 200, 1_000_000} {
		fmt.Printf("last of %d: ", n)
		search(from1To(n), n)
	}
}
```

```output
63 in 1..100: 6 guesses
last of 100: 7 guesses
last of 200: 8 guesses
last of 1000000: 20 guesses
```

```notes
9 = "The midpoint written this way cannot overflow."
34 = "`search` prints the count itself; the returned index is not used here."
```

```typescript name=binary-search.ts
function search(list: readonly number[], target: number): number {
  let low = 0;
  let high = list.length - 1;
  let guesses = 0;
  while (low <= high) {
    const mid = low + Math.floor((high - low) / 2);
    const value = list[mid]!;
    guesses++;
    if (value === target) {
      console.log(`${guesses} guesses`);
      return mid;
    }
    if (value > target) high = mid - 1;
    else low = mid + 1;
  }
  return -1;
}

const from1To = (n: number) => Array.from({ length: n }, (_, i) => i + 1);

process.stdout.write("63 in 1..100: ");
search(from1To(100), 63);

// worst case: search for the last one
for (const n of [100, 200, 1_000_000]) {
  process.stdout.write(`last of ${n}: `);
  search(from1To(n), n);
}
```

```output
63 in 1..100: 6 guesses
last of 100: 7 guesses
last of 200: 8 guesses
last of 1000000: 20 guesses
```

```notes
6 = "`Math.floor`: `/` on numbers keeps the fraction, and an index like 2.5 reads `undefined`."
19 = "`Array.from` builds 1..n from the length."
```

```kotlin name=binary_search.kt
fun search(list: IntArray, target: Int): Int {
    var low = 0
    var high = list.lastIndex
    var guesses = 0
    while (low <= high) {
        val mid = low + (high - low) / 2
        guesses++
        if (list[mid] == target) {
            println("$guesses guesses")
            return mid
        }
        if (list[mid] > target) high = mid - 1
        else low = mid + 1
    }
    return -1
}

fun from1To(n: Int) = IntArray(n) { it + 1 }

fun main() {
    print("63 in 1..100: ")
    search(from1To(100), 63)

    // worst case: search for the last one
    for (n in listOf(100, 200, 1_000_000)) {
        print("last of $n: ")
        search(from1To(n), n)
    }
}
```

```output
63 in 1..100: 6 guesses
last of 100: 7 guesses
last of 200: 8 guesses
last of 1000000: 20 guesses
```

```notes
5 = "As long as someone is left to look at."
6 = "Why not (low + high) / 2? Ch. 3."
12 = "The middle was already checked: cut with ±1."
```

```cpp name=binary_search.cpp
#include <cstddef>
#include <numeric>
#include <print>
#include <span>
#include <vector>

int search(std::span<const int> list, int target) {
    int low = 0;
    int high = static_cast<int>(list.size()) - 1;
    int guesses = 0;
    while (low <= high) {
        int mid = low + (high - low) / 2;
        ++guesses;
        if (list[mid] == target) {
            std::println("{} guesses", guesses);
            return mid;
        }
        if (list[mid] > target) {
            high = mid - 1;
        } else {
            low = mid + 1;
        }
    }
    return -1;
}

std::vector<int> from_1_to(std::size_t n) {
    std::vector<int> list(n);
    std::iota(list.begin(), list.end(), 1);
    return list;
}

int main() {
    std::print("63 in 1..100: ");
    search(from_1_to(100), 63);

    // worst case: search for the last one
    for (int n : {100, 200, 1'000'000}) {
        std::print("last of {}: ", n);
        search(from_1_to(n), n);
    }
}
```

```output
63 in 1..100: 6 guesses
last of 100: 7 guesses
last of 200: 8 guesses
last of 1000000: 20 guesses
```

```notes
11 = "While there is still an item left to check."
12 = "Middle without overflow: see chapter 3."
19 = "The middle was already checked: it leaves the range."
```

```php name=binary_search.php
<?php
declare(strict_types=1);

/** @param list<int> $list */
function search(array $list, int $target): int
{
    $low = 0;
    $high = count($list) - 1;
    $guesses = 0;
    while ($low <= $high) {
        $mid = $low + intdiv($high - $low, 2);
        $guesses++;
        if ($list[$mid] === $target) {
            echo "$guesses guesses\n";
            return $mid;
        }
        if ($list[$mid] > $target) {
            $high = $mid - 1;
        } else {
            $low = $mid + 1;
        }
    }
    return -1;
}

echo "63 in 1..100: ";
search(range(1, 100), 63);

// worst case: search for the last one
foreach ([100, 200, 1_000_000] as $n) {
    echo "last of $n: ";
    search(range(1, $n), $n);
}
```

```output
63 in 1..100: 6 guesses
last of 100: 7 guesses
last of 200: 8 guesses
last of 1000000: 20 guesses
```

```notes
10 = "As long as someone is left to look at."
11 = "Why not (low + high) / 2? Ch. 3. `intdiv` keeps the middle an int."
18 = "The middle was already checked: cut with ±1."
```

## incidente-busca-cliente.log

{{quiz:c1-incident-1}}

# Big O is growth, and what is n?

- Big O says how the work grows with n in the worst case, not how long it takes.
- Before rewriting an O(n²), I ask the largest realistic n, and measure.
- Sorting to search only pays off with many searches, about log n; for an exact key, I use a Map.

## ideia.md

```md
# How does the work grow?
We count **steps**, not seconds: the clock depends on the machine, steps on the method.
Big O is the **worst case**: the "never worse than this" guarantee.
- **O(1)**: `a[i]` in an array.
- **O(log n)**: `Arrays.binarySearch`.
- **O(n)**: one loop over the list.
- **O(n log n)**: `Arrays.sort`, the good sorts.
- **O(n²)**: a loop inside a loop.
- **O(n!)**: trying every order.
Before optimizing: **what is the largest realistic n?**
```

```notes
8 = "n doubles, the work quadruples."
9 = "Routing 20 deliveries by brute force: over 10¹⁸ routes; logistics uses heuristics (algo-greedy)."
```

```panel
kind = "table"
title = "Bob's mistake, at 1 ms per step"
caption = "With 100 items it looked 15× faster. The gap grows with n."
header = ["n", "one by one", "binary"]
rows = [
  ["100", "100 ms", "7 ms"],
  ["1 billion", "11 days", "30 ms"],
]
```

## SortPaysOff.java

```java
import java.util.Locale;

public class SortPaysOff {
    static final Locale US = Locale.US;

    public static void main(String[] args) {
        long n = 1_000_000;
        double log = Math.log(n) / Math.log(2);
        for (long k : new long[] {1, 20, 1000}) {
            long linear = k * n;
            long sort = Math.round(
                n * log + k * log);
            String winner = linear < sort
                ? "linear" : "sort";
            System.out.println(String.format(US,
                "k=%d: %,d x %,d, %s wins",
                k, linear, sort, winner));
        }
    }
}
```

```output
k=1: 1,000,000 x 19,931,589, linear wins
k=20: 20,000,000 x 19,931,967, sort wins
k=1000: 1,000,000,000 x 19,951,500, sort wins
```

```notes
10 = "k linear searches: k · n."
12 = "Arrays.sort, O(n log n), plus k binary searches of log n."
```

```rust name=sort_pays_off.rs
// thousands separator with a comma, as in the US
fn with_commas(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn main() {
    let n: u64 = 1_000_000;
    let log = (n as f64).log2();
    for k in [1u64, 20, 1000] {
        let linear = k * n;
        let sort = (n as f64 * log + k as f64 * log).round() as u64;
        let winner = if linear < sort { "linear" } else { "sort" };
        println!(
            "k={k}: {} x {}, {winner} wins",
            with_commas(linear),
            with_commas(sort)
        );
    }
}
```

```output
k=1: 1,000,000 x 19,931,589, linear wins
k=20: 20,000,000 x 19,931,967, sort wins
k=1000: 1,000,000,000 x 19,951,500, sort wins
```

```notes
18 = "k linear searches: k · n."
19 = "Sorting, O(n log n), plus k binary searches of log n."
```

```python name=sort_pays_off.py
import math

n = 1_000_000
log = math.log2(n)
for k in (1, 20, 1000):
    linear = k * n  # k linear searches
    sort = round(n * log + k * log)  # sort once, then k binary searches
    winner = "linear" if linear < sort else "sort"
    a, b = (f"{v:,}" for v in (linear, sort))
    print(f"k={k}: {a} x {b}, {winner} wins")
```

```output
k=1: 1,000,000 x 19,931,589, linear wins
k=20: 20,000,000 x 19,931,967, sort wins
k=1000: 1,000,000,000 x 19,951,500, sort wins
```

```notes
6 = "k linear searches: k · n."
7 = "Sorting, O(n log n), plus k binary searches of log n."
```

```go name=sort_pays_off.go
package main

import (
	"fmt"
	"math"
	"strconv"
)

// thousands separator with a comma, as in the US
func separated(n int) string {
	s := strconv.Itoa(n)
	for i := len(s) - 3; i > 0; i -= 3 {
		s = s[:i] + "," + s[i:]
	}
	return s
}

func main() {
	n := 1_000_000
	log := math.Log2(float64(n))
	for _, k := range []int{1, 20, 1000} {
		linear := k * n // k linear searches
		// sort once, then k binary searches
		sorted := int(math.Round(float64(n)*log + float64(k)*log))
		winner := "sort"
		if linear < sorted {
			winner = "linear"
		}
		fmt.Printf("k=%d: %s x %s, %s wins\n",
			k, separated(linear), separated(sorted), winner)
	}
}
```

```output
k=1: 1,000,000 x 19,931,589, linear wins
k=20: 20,000,000 x 19,931,967, sort wins
k=1000: 1,000,000,000 x 19,951,500, sort wins
```

```notes
22 = "Each linear search costs up to n steps."
24 = "Sorting costs about n log n once; after that each search costs log n."
```

```typescript name=sort-pays-off.ts
const n = 1_000_000;
const log = Math.log2(n);
const fmt = (value: number) => Math.round(value).toLocaleString("en-US");

for (const k of [1, 20, 1000]) {
  const linear = k * n; // k linear searches
  const sort = n * log + k * log; // sort once, then k binary searches
  const winner = linear < sort ? "linear" : "sort";
  console.log(`k=${k}: ${fmt(linear)} x ${fmt(sort)}, ${winner} wins`);
}
```

```output
k=1: 1,000,000 x 19,931,589, linear wins
k=20: 20,000,000 x 19,931,967, sort wins
k=1000: 1,000,000,000 x 19,951,500, sort wins
```

```notes
6 = "k linear searches: k · n."
7 = "Sorting, O(n log n), plus k binary searches of log n."
```

```kotlin name=sort_pays_off.kt
import java.util.Locale
import kotlin.math.log2
import kotlin.math.roundToLong

fun main() {
    val n = 1_000_000L
    val log = log2(n.toDouble())
    for (k in longArrayOf(1, 20, 1000)) {
        val linear = k * n // k linear searches
        // sort once, then k binary searches
        val sort = (n * log + k * log).roundToLong()
        val winner = if (linear < sort) "linear" else "sort"
        println(String.format(Locale.US,
            "k=%d: %,d x %,d, %s wins",
            k, linear, sort, winner))
    }
}
```

```output
k=1: 1,000,000 x 19,931,589, linear wins
k=20: 20,000,000 x 19,931,967, sort wins
k=1000: 1,000,000,000 x 19,951,500, sort wins
```

```notes
9 = "k linear searches: k · n."
11 = "An O(n log n) sort, plus k binary searches of log n."
```

```cpp name=sort_pays_off.cpp
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <print>
#include <string>

// thousands separator with a comma, as in the US
std::string with_commas(std::int64_t n) {
    std::string s = std::to_string(n);
    for (std::size_t i = s.size(); i > 3; i -= 3) {
        s.insert(i - 3, ",");
    }
    return s;
}

int main() {
    std::int64_t n = 1'000'000;
    double log = std::log2(static_cast<double>(n));
    for (std::int64_t k : {1, 20, 1000}) {
        std::int64_t linear = k * n;
        std::int64_t sort = std::llround(n * log + k * log);
        std::string winner = linear < sort ? "linear" : "sort";
        std::println("k={}: {} x {}, {} wins", k, with_commas(linear), with_commas(sort), winner);
    }
}
```

```output
k=1: 1,000,000 x 19,931,589, linear wins
k=20: 20,000,000 x 19,931,967, sort wins
k=1000: 1,000,000,000 x 19,951,500, sort wins
```

```notes
20 = "k linear searches: k × n steps."
21 = "Sort once (n log n) and do k binary searches."
```

```php name=sort_pays_off.php
<?php
declare(strict_types=1);

$n = 1_000_000;
$log = log($n, 2);
foreach ([1, 20, 1000] as $k) {
    $linear = $k * $n;
    $sorting = (int) round($n * $log + $k * $log);
    $wins = $linear < $sorting ? 'linear' : 'sorting';
    printf("k=%d: %s x %s, %s wins\n", $k,
        number_format($linear),
        number_format($sorting), $wins);
}
```

```output
k=1: 1,000,000 x 19,931,589, linear wins
k=20: 20,000,000 x 19,931,967, sorting wins
k=1000: 1,000,000,000 x 19,951,500, sorting wins
```

```notes
7 = "k linear searches: k · n."
8 = "`sort`, O(n log n), plus k binary searches of log n."
```

```panel
kind = "list"
title = "What if the search is by exact key?"
caption = "With k = 20, almost a tie: the turning point is near log₂ n ≈ 20."
items = [
  "`HashSet` or `HashMap`: O(1) on average, no sorting. Order only pays off for a range, neighbor, smallest or largest.",
]
```

## incidente-conciliacao.log

{{quiz:c2-incident-1}}

# Writing it bug-free and reading what the JDK returns

- Every line comes from the invariant: if the target exists, it's between lo and hi, so a loop with <= and cuts with ±1.
- The middle is lo + (hi - lo) / 2: lo + hi overflows the int, and that bug sat in the JDK for years.
- For the first occurrence, when I find it I save it and keep going left; the JDK's binarySearch returns any one, and a negative says where to insert.

## ideia.md

```md
# The invariant writes the code
Invariant: **if the target exists, it is in [lo, hi]**.
Start with `lo = 0` and `hi = n - 1`: the whole list.
`while (lo <= hi)`: the range is not empty yet.
Cuts `mid + 1` and `mid - 1`: a[mid] was already checked, and the range always shrinks.
Middle: `lo + (hi - lo) / 2`. Adding `lo + hi` in a huge array goes past the largest `int` (~2.1 billion) and turns negative.
Loop ended: the target doesn't exist, return -1. Getting the ±1 wrong means an infinite loop or a skipped item.
```

```notes
4 = "With lo == hi there is still one item left to check."
```

```panel
kind = "flow"
title = "The search on the board"
steps = [
  "lo = 0, hi = n - 1",
  "while lo <= hi",
  "mid = lo + (hi - lo) / 2",
  "a[mid] == target",
  "a[mid] < target",
  "a[mid] > target",
  "loop ended",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## FirstOccurrence.java

```java
import java.util.Arrays;

public class FirstOccurrence {
    static int first(int[] a, int target) {
        int lo = 0, hi = a.length - 1;
        int candidate = -1;
        while (lo <= hi) {
            int mid = lo + (hi - lo) / 2;
            if (a[mid] == target) {
                candidate = mid;
                hi = mid - 1;
            } else if (a[mid] < target) lo = mid + 1;
            else hi = mid - 1;
        }
        return candidate;
    }

    public static void main(String[] args) {
        int[] a = {10, 20, 20, 20, 30};
        System.out.println("JDK, 20: "
            + Arrays.binarySearch(a, 20));
        System.out.println("first, 20: "
            + first(a, 20));
        System.out.println("JDK, 25: "
            + Arrays.binarySearch(a, 25));
    }
}
```

```output
JDK, 20: 2
first, 20: 1
JDK, 25: -5
```

```notes
10 = "Found it: save it and keep going left."
21 = "With duplicates, the JDK returns any one occurrence."
25 = "-(4) - 1: the 25 would go in position 4."
```

```panel
kind = "text"
title = "What binarySearch returns"
lines = [
  "Found: index ≥ 0. Not found: **-(insertion point) - 1**, where to insert to keep the order.",
  "The **lower bound** variant, with a half-open range [lo, hi): the 1st position whose value is not less than the target, no candidate.",
]
```

# Writing it bug-free and reading what the std returns {track=rust}

- Every line comes from the invariant: if the target exists, it's between lo and hi, so a loop with < and cuts with mid + 1 and mid.
- The middle is lo + (hi - lo) / 2: lo + hi overflows the integer, with a panic in debug and, in release, a wrap-around that returns a wrong value with no warning.
- The std returns Ok(index) of any one occurrence, or Err(insertion point); for the first one, I use partition_point.

## ideia.md

```md
# The invariant writes the code
Invariant: **if the target exists, it is in [lo, hi)**, a half-open range.
Start with `lo = 0` and `hi = a.len()`: the whole slice.
`while lo < hi`: the range is not empty yet.
Cuts `lo = mid + 1` and `hi = mid`: `a[mid]` was already checked, and the range always shrinks.
Middle: `lo + (hi - lo) / 2`. Adding `lo + hi` goes past the type's largest value: a panic in debug; in release it wraps around and returns a wrong value, with no warning.
In a `usize`, `mid - 1` with `mid == 0` overflows: the half-open range avoids the sum.
Loop ended: the target doesn't exist, return `None`. Getting the ±1 wrong means an infinite loop or a skipped item.
```

```notes
4 = "With lo == hi the range is empty: no item left to check."
```

## armadilha.rs

{{quiz:c3-trap-2}}

## safe_midpoint.rs

```rust
// 32-bit indices, like usize on wasm32
fn naive_mid(lo: u32, hi: u32) -> Option<u32> {
    Some(lo.checked_add(hi)? / 2)
}

fn safe_mid(lo: u32, hi: u32) -> u32 {
    lo + (hi - lo) / 2
}

fn main() {
    let (lo, hi): (u32, u32) = (3_000_000_000, 4_000_000_000);
    println!("lo + hi: {:?}", lo.checked_add(hi));
    println!("(lo + hi) / 2: {:?}", naive_mid(lo, hi));
    println!("unchecked: {}", lo.wrapping_add(hi) / 2);
    println!("lo + (hi - lo) / 2: {}", safe_mid(lo, hi));
}
```

```output
lo + hi: None
(lo + hi) / 2: None
unchecked: 1352516352
lo + (hi - lo) / 2: 3500000000
```

```notes
3 = "checked_add returns None on overflow, and the ? passes the None along."
14 = "What release does without warning: a valid index, and a wrong one."
```

## first_occurrence.rs

```rust
fn first(a: &[i32], target: i32) -> Option<usize> {
    let (mut lo, mut hi) = (0, a.len()); // half-open: [lo, hi)
    let mut candidate = None;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if a[mid] == target {
            candidate = Some(mid);
            hi = mid;
        } else if a[mid] < target {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    candidate
}

fn main() {
    let a = [10, 20, 20, 20, 30];
    if let Ok(i) = a.binary_search(&20) {
        println!("std, 20: Ok, a[i] = {}", a[i]);
    }
    println!("first, 20: {:?}", first(&a, 20));
    println!("partition_point, 20: {}", a.partition_point(|&x| x < 20));
    println!("std, 25: {:?}", a.binary_search(&25));
}
```

```output
std, 20: Ok, a[i] = 20
first, 20: Some(1)
partition_point, 20: 1
std, 25: Err(4)
```

```notes
7 = "Found it: save it and keep going left."
20 = "With duplicates, the std returns any one occurrence: the contract doesn't say which."
24 = "The 1st position where x < 20 stops holding: the first occurrence, with no loop to write."
25 = "Err(4): the 25 would go in position 4. No Java-style -(p) - 1."
```

```panel
kind = "text"
title = "What binary_search returns"
lines = [
  "Found: **Ok(index)**. Not found: **Err(insertion point)**, where to insert to keep the order.",
  "With duplicates, the Ok is any one occurrence. The first comes from **partition_point**.",
]
```

# Writing it bug-free and reading what bisect returns {track=python}

- Every line comes from the invariant: if the target exists, it's between lo and hi, so a loop with < and cuts with mid + 1 and mid.
- A Python int never overflows, so (lo + hi) // 2 is safe; in a fixed 32-bit integer the sum wraps, and lo + (hi - lo) // 2 doesn't.
- bisect returns a position, never -1: I check that it is inside the list and holds the target.
- bisect_left gives the first occurrence; bisect_right, the position after the last one.

## ideia.md

```md
# The invariant writes the code
Invariant: **if the target exists, it is in [lo, hi)**, a half-open range.
Start with `lo = 0` and `hi = len(a)`: the whole list.
`while lo < hi`: the range is not empty yet.
Cuts `lo = mid + 1` and `hi = mid`: `a[mid]` was already checked, and the range always shrinks.
Middle: `(lo + hi) // 2`. A Python `int` never overflows; a 32-bit integer (NumPy, C) wraps: use `lo + (hi - lo) // 2`.
Loop ended: the target doesn't exist. Getting the ±1 wrong means an infinite loop or a skipped item.
`bisect` runs this loop for you and returns the **insertion point**: test `i < len(a) and a[i] == target`.
```

```notes
4 = "With lo == hi the range is empty: no item left to check."
```

## armadilha.py

{{quiz:c3-trap-3}}

## safe_midpoint.py

```python
from ctypes import c_int32

lo, hi = 1_500_000_000, 2_000_000_000  # indexes near the int32 limit
print("Python int:", (lo + hi) // 2)

# what a fixed 32-bit integer (NumPy, C, a database column) keeps
print("int32 sum:", c_int32(lo + hi).value)
print("int32 mid:", c_int32(lo + hi).value // 2)

print("lo + (hi - lo) // 2:", c_int32(lo + (hi - lo) // 2).value)
```

```output
Python int: 1750000000
int32 sum: -794967296
int32 mid: -397483648
lo + (hi - lo) // 2: 1750000000
```

```notes
7 = "`c_int32` keeps only 32 bits, like a NumPy int32: the sum goes negative."
10 = "The difference hi - lo is small, so this sum never leaves the range."
```

## first_occurrence.py

```python
from bisect import bisect_left, bisect_right

a = [10, 20, 20, 20, 30]
i = bisect_left(a, 20)
print("bisect_left, 20:", i, "found:", i < len(a) and a[i] == 20)
print("bisect_right, 20:", bisect_right(a, 20))

j = bisect_left(a, 25)
print("bisect_left, 25:", j, "found:", j < len(a) and a[j] == 25)

j = bisect_left(a, 99)
print("bisect_left, 99:", j, "found:", j < len(a) and a[j] == 99)
```

```output
bisect_left, 20: 1 found: True
bisect_right, 20: 4
bisect_left, 25: 4 found: False
bisect_left, 99: 5 found: False
```

```notes
4 = "With duplicates, the first of them."
6 = "The position right after the last 20."
11 = "99 lands at len(a), past the end of the list."
```

```panel
kind = "text"
title = "What bisect returns"
lines = [
  "Always a **position** between 0 and len(a): where the target is, or where it would go to keep the order.",
  "It never says \"not found\": compare **a[i]** with the target, after checking that i is inside the list.",
]
```

# Writing it bug-free and reading what the std returns {track=go}

- Every line comes from the invariant: if the target exists, it is in [lo, hi), so the loop uses lo < hi and cuts with mid + 1 and mid.
- A fixed-size sum can wrap: (lo + hi) / 2 turns negative past the limit; lo + (hi - lo) / 2 does not.
- slices.BinarySearch returns position and found, never -1: when not found, the position is where the target would go.
- With repeated items it returns the first; sort.Search finds the first position where a condition turns true.

## ideia.md

```md
# The invariant writes the code
- **Invariant:** if the target is there, it is in `[lo, hi)`. Start with `hi = len(a)`.
- `a[mid] < target` → `lo = mid + 1`; otherwise `hi = mid`.
- Midpoint: `lo + (hi-lo)/2`. On `int32`, `(lo+hi)/2` wraps with no panic.
- `slices.BinarySearch(a, x)` returns `(i, found)`; with `found` false, `i` is the insertion point.
- `slices.BinarySearchFunc` searches by a field, with your comparison.
- `sort.Search(n, f)`: the first `i` where `f(i)` is true, or `n`; `f` must go from false to true.
- The slice must be sorted by the order you search: there is no error if it is not.
```

```panel
kind = "table"
title = "Reading (i, found)"
header = ["Result", "Meaning"]
rows = [
  ["`(i, true)`", "first occurrence at i"],
  ["`(i, false)`, `i < len(a)`", "insert before `a[i]`"],
  ["`(len(a), false)`", "larger than every item"],
]
```

## armadilha.go

{{quiz:c3-trap-4}}

## safe_midpoint.go

```go
package main

import "fmt"

func main() {
	var lo, hi int32 = 1_500_000_000, 2_000_000_000
	sum := (lo + hi) / 2
	safe := lo + (hi-lo)/2
	fmt.Println("(lo + hi) / 2      =", sum)
	fmt.Println("lo + (hi - lo) / 2 =", safe)
}
```

```output
(lo + hi) / 2      = -397483648
lo + (hi - lo) / 2 = 1750000000
```

```notes
7 = "The sum passes the int32 limit before the division."
8 = "The difference fits, so the midpoint is right."
```

## first_occurrence.go

```go
package main

import (
	"fmt"
	"slices"
	"sort"
)

func main() {
	a := []int{10, 20, 20, 20, 30}

	i, found := slices.BinarySearch(a, 20)
	fmt.Println("20:", i, found)

	i, found = slices.BinarySearch(a, 25)
	fmt.Println("25:", i, found)

	first := sort.Search(len(a), func(i int) bool {
		return a[i] >= 20
	})
	fmt.Println("first with sort.Search:", first)
}
```

```output
20: 1 true
25: 4 false
first with sort.Search: 1
```

```notes
12 = "20 appears three times: the first position comes back."
15 = "25 is missing: 4 is where it would be inserted."
18 = "The condition is false, then true: the edge is what Search finds."
```

# Writing it bug-free without a built-in binary search {track=js-ts}

- Every line comes from the invariant: if the target exists, it is in [lo, hi), so the loop uses lo < hi and cuts with mid + 1 and mid.
- Arrays have no binarySearch: indexOf and findIndex walk one by one.
- (lo + hi) >>> 1 gives a whole midpoint for sums below 2^32; >> 1 turns negative from 2^31 on.
- A lower bound returns a position: I check that the item there is the target.

## ideia.md

```md
# The invariant writes the code
- **Invariant:** if the target exists, it is in `[lo, hi)`, a half-open range.
- Start with `lo = 0` and `hi = a.length`; `while (lo < hi)` means not empty yet.
- Cuts: `lo = mid + 1` and `hi = mid`. The range always shrinks.
- A `number` does not wrap like a 32-bit integer, but `/` keeps the fraction.
- Bit operators see 32 bits: `>> 1` reads them as signed, `>>> 1` as unsigned.
- Always safe: `lo + Math.floor((hi - lo) / 2)`.
- `sort()` with no comparator orders numbers as text: pass `(x, y) => x - y`.
```

```panel
kind = "text"
title = "What a lower bound returns"
lines = [
  "A **position** from 0 to the length: the first item that is not smaller than the target.",
  "Missing target? It is where it would be inserted. Check the item there.",
]
```

## armadilha.ts

{{quiz:c3-trap-5}}

## safe-midpoint.ts

```typescript
const lo = 1_500_000_000;
const hi = 2_000_000_000; // indexes near the int32 limit

console.log("(lo + hi) >> 1:", (lo + hi) >> 1);
console.log("(lo + hi) >>> 1:", (lo + hi) >>> 1);
console.log("lo + floor:", lo + Math.floor((hi - lo) / 2));

const [a, b] = [3_000_000_000, 4_000_000_000];
console.log("sum past 2^32, >>> 1:", (a + b) >>> 1);

const half = (0 + 5) / 2;
console.log("no rounding:", half, [10, 20, 30, 40, 50][half]);
```

```output
(lo + hi) >> 1: -397483648
(lo + hi) >>> 1: 1750000000
lo + floor: 1750000000
sum past 2^32, >>> 1: 1352516352
no rounding: 2.5 undefined
```

```notes
4 = "`>> 1` reads the 32 bits as signed: past 2^31 the midpoint is negative."
9 = "Past 2^32 even `>>> 1` drops bits."
12 = "Index 2.5 holds nothing: the array gives `undefined`, with no error."
```

## first-occurrence.ts

```typescript
function lowerBound(list: readonly number[], target: number): number {
  let lo = 0;
  let hi = list.length; // half-open: [lo, hi)
  while (lo < hi) {
    const mid = (lo + hi) >>> 1;
    if (list[mid]! < target) lo = mid + 1;
    else hi = mid;
  }
  return lo;
}

const prices = [10, 20, 20, 20, 30];
for (const target of [20, 25, 99]) {
  const i = lowerBound(prices, target);
  console.log(`${target}: position ${i}, found: ${prices[i] === target}`);
}
console.log("indexOf 20:", prices.indexOf(20));
```

```output
20: position 1, found: true
25: position 4, found: false
99: position 5, found: false
indexOf 20: 1
```

```notes
7 = "Equal or larger: keep the left side, so the first copy survives."
15 = "A missing target still has a position: check the item there."
17 = "`indexOf` finds it too, walking one by one: O(n)."
```

# Writing it bug-free and reading what the stdlib returns {track=kotlin}

- Every line comes from the invariant: if the target exists, it's between lo and hi, so a loop with <= and cuts with ±1.
- Int overflows without any warning: for the middle I use lo + (hi - lo) / 2 or (lo + hi) ushr 1.
- binarySearch returns any one occurrence, and a negative says where to insert; for the first one, I save it and keep going left.

## ideia.md

```md
# The invariant writes the code
Invariant: **if the target exists, it is in [lo, hi]**.
Start with `lo = 0` and `hi = a.lastIndex`: the whole list.
`while (lo <= hi)`: the range is not empty yet.
Cuts `mid + 1` and `mid - 1`: a[mid] was already checked, and the range always shrinks.
Middle: `lo + (hi - lo) / 2`. Adding `lo + hi` in a huge array goes past `Int.MAX_VALUE` (~2.1 billion) and turns negative.
`binarySearch` works on arrays and on a `List`, with `fromIndex` and `toIndex` for a stretch; `binarySearchBy` searches by a field.
```

```notes
4 = "With lo == hi there is still one item left to check."
```

```panel
kind = "text"
title = "What binarySearch returns"
lines = [
  "Found: index ≥ 0. Not found: **-(insertion point) - 1**, where to insert to keep the order.",
  "The list must already be sorted by what the search compares.",
]
```

## armadilha.kt

{{quiz:c3-trap-6}}

## safe_midpoint.kt

```kotlin
fun main() {
    val lo = 1_500_000_000
    val hi = 2_000_000_000 // indexes near the Int limit
    println("(lo + hi) / 2:      ${(lo + hi) / 2}")
    println("(lo + hi) ushr 1:   ${(lo + hi) ushr 1}")
    val mid = lo + (hi - lo) / 2
    println("lo + half:          $mid")
}
```

```output
(lo + hi) / 2:      -397483648
(lo + hi) ushr 1:   1750000000
lo + half:          1750000000
```

```notes
5 = "`ushr` shifts in a zero: the sum is read as unsigned."
6 = "The difference fits in an Int when 0 ≤ lo ≤ hi."
```

## first_occurrence.kt

```kotlin
fun first(a: IntArray, target: Int): Int {
    var lo = 0
    var hi = a.lastIndex
    var candidate = -1
    while (lo <= hi) {
        val mid = lo + (hi - lo) / 2
        if (a[mid] == target) {
            candidate = mid
            hi = mid - 1
        } else if (a[mid] < target) lo = mid + 1
        else hi = mid - 1
    }
    return candidate
}

fun main() {
    val a = intArrayOf(10, 20, 20, 20, 30)
    println("stdlib, 20: ${a.binarySearch(20)}")
    println("first, 20: ${first(a, 20)}")
    println("stdlib, 25: ${a.binarySearch(25)}")
}
```

```output
stdlib, 20: 2
first, 20: 1
stdlib, 25: -5
```

```notes
9 = "Found it: save it and keep going left."
18 = "With duplicates, the stdlib returns any one occurrence."
20 = "-(4) - 1: the 25 would go in position 4."
```

# Writing it bug-free and reading what the std returns {track=c-cpp}

- Every line comes from the invariant: if the target exists, it is in [low, high]; a loop with `<=` and cuts with ±1.
- `(low + high) / 2` can overflow: with `int` it is undefined behavior, unsigned wraps in silence. I use `low + (high - low) / 2` or `std::midpoint`.
- `std::binary_search` only says yes or no; `std::lower_bound` returns an iterator to the first item not less than the target, or `end()`.

## ideia.md

```md
# The invariant writes the code
Invariant: **if the target exists, it is in [low, high]**.
Start with `low = 0` and `high = size() - 1`: the whole vector.
`while (low <= high)`: the range is not empty yet.
Cuts `mid + 1` and `mid - 1`: a[mid] was already checked, and the range always shrinks.
Middle: `low + (high - low) / 2`. The sum `low + high` can go past the limit of the type.
`std::midpoint(low, high)` does this math without overflowing.
```

```notes
4 = "With `low == high` there is still one item left to check."
```

## armadilha.cpp

{{quiz:c3-trap-7}}

## safe_midpoint.cpp

```cpp
#include <cstdint>
#include <numeric>
#include <print>

// unsigned 32-bit indexes
std::uint32_t naive_mid(std::uint32_t lo, std::uint32_t hi) { return (lo + hi) / 2; }

std::uint32_t safe_mid(std::uint32_t lo, std::uint32_t hi) { return lo + (hi - lo) / 2; }

int main() {
    std::uint32_t lo = 3'000'000'000;
    std::uint32_t hi = 4'000'000'000;
    std::println("sum in 64 bits: {}", std::uint64_t{lo} + hi);
    std::println("(lo + hi) / 2: {}", naive_mid(lo, hi));
    std::println("lo + (hi - lo) / 2: {}", safe_mid(lo, hi));
    std::println("std::midpoint: {}", std::midpoint(lo, hi));
}
```

```output
sum in 64 bits: 7000000000
(lo + hi) / 2: 1352516352
lo + (hi - lo) / 2: 3500000000
std::midpoint: 3500000000
```

```notes
6 = "The sum goes past 2^32 and wraps."
8 = "`hi - lo` fits in the type whenever `lo <= hi`."
```

## first_occurrence.cpp

```cpp
#include <algorithm>
#include <cstddef>
#include <print>
#include <span>
#include <vector>

int first(std::span<const int> a, int target) {
    std::size_t lo = 0;
    std::size_t hi = a.size(); // half-open: [lo, hi)
    while (lo < hi) {
        std::size_t mid = lo + (hi - lo) / 2;
        if (a[mid] < target) {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    bool found = lo < a.size() && a[lo] == target;
    return found ? static_cast<int>(lo) : -1;
}

int main() {
    std::vector<int> a{10, 20, 20, 20, 30};
    std::println("binary_search, 20: {}", std::ranges::binary_search(a, 20));
    std::println("first, 20: {}", first(a, 20));

    auto it = std::ranges::lower_bound(a, 20);
    std::println("lower_bound, 20: {}", it - a.begin());
    auto gap = std::ranges::lower_bound(a, 25);
    std::println("lower_bound, 25: {}", gap - a.begin());
    std::println("*gap: {}", *gap);
}
```

```output
binary_search, 20: true
first, 20: 1
lower_bound, 20: 1
lower_bound, 25: 4
*gap: 30
```

```notes
9 = "Another invariant, another loop: `<` and `hi = mid`."
28 = "Iterator minus `begin()` is the position."
31 = "25 is not there: the iterator stops at 30."
```

```panel
kind = "text"
title = "What the std returns"
lines = [
  "`binary_search`: a `bool`.",
  "`lower_bound`: an iterator; `end()` if all are smaller. Check before using `*it`.",
  "Both require the sequence to be sorted already.",
]
```

# Writing your own binary search, bug-free {track=php}

- Every line comes from the invariant: if the target exists, it is between lo and hi, so a loop with <= and cuts with ±1.
- The middle is lo + intdiv(hi - lo, 2): past PHP_INT_MAX a sum becomes a float, which intdiv refuses.
- PHP has no binary search built in: array_search walks one by one, O(n).
- The indexes must be 0, 1, 2…: after unset, array_values renumbers them.

## ideia.md

```md
# The invariant writes the code
Invariant: **if the target exists, it is in [lo, hi]**.
Start with `$lo = 0` and `$hi = count($a) - 1`: the whole list.
`while ($lo <= $hi)`: the range is not empty yet.
Cuts `$mid + 1` and `$mid - 1`: `$a[$mid]` was already checked, and the range always shrinks.
Middle: `$lo + intdiv($hi - $lo, 2)`, which stays an int.
For a text list sorted with `SORT_STRING`, compare with `strcmp`, not `<`.
Loop ended: the target doesn't exist. Getting the ±1 wrong means an infinite loop or a skipped item.
```

```notes
4 = "With `$lo == $hi` there is still one item left to check."
```

```panel
kind = "flow"
title = "The search on the board"
steps = [
  "lo = 0, hi = n - 1",
  "while lo <= hi",
  "mid = lo + intdiv(hi - lo, 2)",
  "a[mid] === target",
  "a[mid] < target",
  "a[mid] > target",
  "loop ended",
]
```

## armadilha.php

{{quiz:c3-trap-8}}

## safe_midpoint.php

```php
<?php
declare(strict_types=1);

function half(mixed $sum): int
{
    return intdiv($sum, 2);
}

// two indexes near the largest int
$low = PHP_INT_MAX - 10;
$high = PHP_INT_MAX - 2;

echo "low + high: ", gettype($low + $high), "\n";
try {
    $mid = half($low + $high);
} catch (TypeError $e) {
    echo "intdiv refuses a float\n";
}

$mid = $low + intdiv($high - $low, 2);
echo "safe midpoint: ", gettype($mid), ", ",
    $mid === PHP_INT_MAX - 6 ? "right" : "wrong", "\n";
```

```output
low + high: double
intdiv refuses a float
safe midpoint: integer, right
```

```notes
13 = "Past `PHP_INT_MAX` the sum turns into a float, and a float cannot hold every int."
20 = "The difference between the ends is small, so this sum never leaves the range."
```

## first_occurrence.php

```php
<?php
declare(strict_types=1);

/** @param list<int> $a */
function first(array $a, int $target): int
{
    $lo = 0;
    $hi = count($a) - 1;
    $candidate = -1;
    while ($lo <= $hi) {
        $mid = $lo + intdiv($hi - $lo, 2);
        if ($a[$mid] === $target) {
            $candidate = $mid;
            $hi = $mid - 1;
        } elseif ($a[$mid] < $target) {
            $lo = $mid + 1;
        } else {
            $hi = $mid - 1;
        }
    }
    return $candidate;
}

$a = [10, 20, 20, 20, 30];
echo "array_search, 20: ", array_search(20, $a), "\n";
echo "first, 20: ", first($a, 20), "\n";
echo "first, 25: ", first($a, 25), "\n";

unset($a[0]); // the keys now start at 1
echo "keys: ", implode(' ', array_keys($a)), "\n";
$a = array_values($a); // renumber from 0
echo "keys: ", implode(' ', array_keys($a)), "\n";
```

```output
array_search, 20: 1
first, 20: 1
first, 25: -1
keys: 1 2 3 4
keys: 0 1 2 3
```

```notes
13 = "Found it: save it and keep going left."
25 = "`array_search` looks one by one, so it does not need a sorted list."
29 = "`unset` keeps the other keys: position 0 is now missing."
```

```panel
kind = "text"
title = "What the functions return"
lines = [
  "`array_search`: the key, or **false**. It compares one by one.",
  "A binary search you write: the index, or **-1** (or any marker you choose).",
]
```

# Going deeper: from the database index to the problem with no shortcut

- A B-tree divides by hundreds at each level, which is why a billion rows fit in 3 or 4 page reads.
- The planner swaps the index for a seq scan when the query brings back a good part of the table: a random read costs more than a sequential one.
- An O(n!) problem isn't solved with hardware: I swap it for a heuristic.

## ideia.md

```md
# From the middle to the B-tree
Binary search divides by 2. A **B-tree** index divides by the **fan-out**: each node is a page with hundreds of keys.
Fan-out 500: one level covers 500 keys, two 250 thousand, three 125 million, four go past 60 billion.
The top levels are few and heavily used: they stay in memory.
But every row found through the index is a page read somewhere random on disk. Reading the whole table in order (**seq scan**) costs much less per page.
```

```panel
kind = "bars"
title = "Reads to find 1 in 1 billion"
caption = "Same idea, a different division factor. Details in the indexes module."
items = [
  { label = "binary", value = 30.0, color = "num" },
  { label = "B-tree (fan-out 500)", value = 4.0, color = "ok" },
]
```

## incidente-plano.log

{{quiz:c4-incident-1}}
