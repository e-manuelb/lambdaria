+++
title = "Start here: what an algorithm is"
npc = "Ms. Receita, the Cook"
hello = [
  "Welcome to the ground floor of the Tower! In my kitchen every dish starts with a recipe.",
  "One step out of order and the cake falls. One step too many and you lose the afternoon.",
]
after = "Up there they'll ask you: if the pot doubles, how much does the work grow?"

[techniques.count-steps]
name = "Count steps"
desc = "Compare recipes by the number of steps and how it grows with n, not by the clock."

[techniques.contains-in-loop]
name = "Set for lookups in the loop"
desc = "Searching a list costs O(n) per item; a hash set built before the loop answers in O(1) (in Java, a HashSet instead of contains on a List)."

[techniques.two-pointers]
name = "Two fingers on sorted lists"
desc = "With both lists in order, advance the finger on the smaller one: the common items come out in O(n + m), with no extra memory."
+++

# Count steps, not seconds

- An algorithm is a recipe: input, steps in an order, output. It runs the same in any language and on any machine.
- I compare recipes by counting steps as a function of n, not seconds: the machine changes, the steps don't.
- One by one is O(n): n doubles, the work doubles. Cutting in half is O(log n): n doubles, +1 step.
- In backend, n is rows, items or records: the question is "if n grows 100x, what happens?".

## ideia.md

```md
# Count steps, not seconds
An algorithm is a **recipe**: clear steps, in an order, with an end.
Compare recipes by **counting steps**, not seconds: the machine changes, the steps don't.
**n** is the size of the input. If n grows, how much does the work grow?
- Looking one by one is **O(n)**: n doubles, the work doubles.
- Cutting in half is **O(log n)**: n doubles, just +1 step.
```

```notes
4 = "In the backend, n is rows, items or orders in the batch, never the size of the code."
```

```panel
kind = "flow"
title = "Input, steps, output"
steps = [
  "Input",
  "Algorithm",
  "Output",
]
```

```panel
kind = "table"
title = "Doubling the list"
caption = "Steps in the worst case. In half, a thousand times more items cost only 10 more steps."
header = ["n", "one by one", "in half"]
rows = [
  ["16", "16", "5"],
  ["1,024", "1,024", "11"],
  ["1 million", "1 million", "20"],
  ["1 billion", "1 billion", "30"],
]
```

## CountSteps.java

```java
public class CountSteps {
    // look one by one: up to n steps
    static int oneByOne(int n) {
        return n;
    }

    // cut in half until 1 card is left
    static int inHalf(int n) {
        int steps = 1;
        while (n > 1) {
            n = n / 2;
            steps++;
        }
        return steps;
    }

    public static void main(String[] args) {
        System.out.println("     n | one by one | in half");
        for (int n = 16; n <= 256; n *= 2) {
            System.out.printf("%6d | %10d | %7d%n",
                n, oneByOne(n), inHalf(n));
        }
        System.out.println("n doubled: O(n) doubles too.");
        System.out.println("O(log n) gains just +1 step.");
    }
}
```

```output
     n | one by one | in half
    16 |         16 |       5
    32 |         32 |       6
    64 |         64 |       7
   128 |        128 |       8
   256 |        256 |       9
n doubled: O(n) doubles too.
O(log n) gains just +1 step.
```

```notes
9 = "Starts at 1: it counts the last card turned. 16 cards, 5 turned, as in the page's game."
11 = "Each round discards half of what is left. That's why doubling n costs just +1 round."
```

```rust name=count_steps.rs
// look one by one: up to n steps
fn one_by_one(n: u32) -> u32 {
    n
}

// cut in half until 1 card is left
fn in_half(mut n: u32) -> u32 {
    let mut steps = 1;
    while n > 1 {
        n /= 2;
        steps += 1;
    }
    steps
}

fn main() {
    println!("     n | one by one | in half");
    let mut n = 16;
    while n <= 256 {
        println!("{n:6} | {:10} | {:7}", one_by_one(n), in_half(n));
        n *= 2;
    }
    println!("n doubled: O(n) doubles too.");
    println!("O(log n) gains just +1 step.");
}
```

```output
     n | one by one | in half
    16 |         16 |       5
    32 |         32 |       6
    64 |         64 |       7
   128 |        128 |       8
   256 |        256 |       9
n doubled: O(n) doubles too.
O(log n) gains just +1 step.
```

```notes
8 = "Starts at 1: it counts the last card turned. 16 cards, 5 turned, as in the page's game."
10 = "Each round discards half of what is left. That's why doubling n costs just +1 round."
```

```python name=count_steps.py
# look one by one: up to n steps
def one_by_one(n):
    return n


# cut in half until 1 card is left
def in_half(n):
    steps = 1
    while n > 1:
        n //= 2
        steps += 1
    return steps


print("     n | one by one | in half")
for n in (16, 32, 64, 128, 256):
    print(f"{n:6} | {one_by_one(n):10} | {in_half(n):7}")
print("n doubled: O(n) doubles too.")
print("O(log n) gains just +1 step.")
```

```output
     n | one by one | in half
    16 |         16 |       5
    32 |         32 |       6
    64 |         64 |       7
   128 |        128 |       8
   256 |        256 |       9
n doubled: O(n) doubles too.
O(log n) gains just +1 step.
```

```notes
8 = "Starts at 1: it counts the last card turned. 16 cards, 5 turned, as in the page's game."
10 = "Each round discards half of what is left. That's why doubling n costs just +1 round."
```

```go name=count_steps.go
package main

import "fmt"

// look one by one: up to n steps
func oneByOne(n int) int {
	return n
}

// cut in half until 1 card is left
func inHalf(n int) int {
	steps := 1
	for n > 1 {
		n /= 2
		steps++
	}
	return steps
}

func main() {
	fmt.Println("     n | one by one | in half")
	for n := 16; n <= 256; n *= 2 {
		fmt.Printf("%6d | %10d | %7d\n", n, oneByOne(n), inHalf(n))
	}
	fmt.Println("n doubled: O(n) doubles too.")
	fmt.Println("O(log n) gains just +1 step.")
}
```

```output
     n | one by one | in half
    16 |         16 |       5
    32 |         32 |       6
    64 |         64 |       7
   128 |        128 |       8
   256 |        256 |       9
n doubled: O(n) doubles too.
O(log n) gains just +1 step.
```

```notes
12 = "Starts at 1: it counts the last card turned. 16 cards, 5 turned, as in the page's game."
14 = "Each round discards half of what is left. That's why doubling n costs just +1 round."
```

```typescript name=count-steps.ts
// look one by one: up to n steps
const oneByOne = (n: number) => n;

// cut in half until 1 card is left
function inHalf(n: number) {
  let steps = 1;
  for (let left = n; left > 1; left = Math.floor(left / 2)) {
    steps++;
  }
  return steps;
}

const col = (value: number, width: number) => String(value).padStart(width);

console.log("     n | one by one | in half");
for (const n of [16, 32, 64, 128, 256]) {
  console.log(`${col(n, 6)} | ${col(oneByOne(n), 10)} | ${col(inHalf(n), 7)}`);
}
console.log("n doubled: O(n) doubles too.");
console.log("O(log n) gains just +1 step.");
```

```output
     n | one by one | in half
    16 |         16 |       5
    32 |         32 |       6
    64 |         64 |       7
   128 |        128 |       8
   256 |        256 |       9
n doubled: O(n) doubles too.
O(log n) gains just +1 step.
```

```notes
6 = "Starts at 1: it counts the last card turned. 16 cards, 5 turned, as in the page's game."
7 = "Each round discards half of what is left. That's why doubling n costs just +1 round."
```

```kotlin name=count_steps.kt
// look one by one: up to n steps
fun oneByOne(n: Int) = n

// cut in half until 1 card is left
fun inHalf(n: Int): Int {
    var left = n
    var steps = 1
    while (left > 1) {
        left /= 2
        steps++
    }
    return steps
}

fun main() {
    println("     n | one by one | in half")
    for (n in listOf(16, 32, 64, 128, 256)) {
        println("%6d | %10d | %7d".format(n, oneByOne(n), inHalf(n)))
    }
    println("n doubled: O(n) doubles too.")
    println("O(log n) gains just +1 step.")
}
```

```output
     n | one by one | in half
    16 |         16 |       5
    32 |         32 |       6
    64 |         64 |       7
   128 |        128 |       8
   256 |        256 |       9
n doubled: O(n) doubles too.
O(log n) gains just +1 step.
```

```notes
7 = "Starts at 1: it counts the last card turned. 16 cards, 5 turned, as in the page's game."
9 = "Each round discards half of what is left. That's why doubling n costs just +1 round."
```

```cpp name=count_steps.cpp
#include <print>

// look one by one: up to n steps
int one_by_one(int n) { return n; }

// cut in half until 1 card is left
int in_half(int n) {
    int steps = 1;
    while (n > 1) {
        n /= 2;
        steps++;
    }
    return steps;
}

int main() {
    std::println("     n | one by one | in half");
    for (int n = 16; n <= 256; n *= 2) {
        std::println("{:6} | {:10} | {:7}", n, one_by_one(n), in_half(n));
    }
    std::println("n doubled: O(n) doubles too.");
    std::println("O(log n) gains just +1 step.");
}
```

```output
     n | one by one | in half
    16 |         16 |       5
    32 |         32 |       6
    64 |         64 |       7
   128 |        128 |       8
   256 |        256 |       9
n doubled: O(n) doubles too.
O(log n) gains just +1 step.
```

```notes
8 = "Starts at 1: it counts the last card turned. 16 cards, 5 turned, as in the page's game."
10 = "Each round discards half of what is left. That's why doubling n costs just +1 round."
```

```php name=count_steps.php
<?php
declare(strict_types=1);

// look one by one: up to n steps
function oneByOne(int $n): int
{
    return $n;
}

// cut in half until 1 card is left
function inHalf(int $n): int
{
    $steps = 1;
    while ($n > 1) {
        $n = intdiv($n, 2);
        $steps++;
    }
    return $steps;
}

echo "     n | one by one | in half\n";
for ($n = 16; $n <= 256; $n *= 2) {
    printf("%6d | %10d | %7d\n",
        $n, oneByOne($n), inHalf($n));
}
echo "n doubled: O(n) doubles too.\n";
echo "O(log n) gains just +1 step.\n";
```

```output
     n | one by one | in half
    16 |         16 |       5
    32 |         32 |       6
    64 |         64 |       7
   128 |        128 |       8
   256 |        256 |       9
n doubled: O(n) doubles too.
O(log n) gains just +1 step.
```

```notes
13 = "Starts at 1: it counts the last card turned. 16 cards, 5 turned, as in the page's game."
15 = "`intdiv` divides and drops the remainder. Each round discards half, so doubling n costs just +1 round."
```

# What Big O keeps and what it drops

- Big O is the growth shape of time or memory, usually the worst case.
- It drops constants and lower-order terms, so it doesn't give seconds.
- n ×100 gives ×100 in O(n) and ×10,000 in O(n²): 1 s at 1,000 rows becomes ~3 h at 100,000.
- N+1 is O(n) in database round trips: I cut the trips, I don't swap the server.

## ideia.md

```md
# What Big O keeps and what it drops
- Keeps the **growth shape** of time or memory, usually the **worst case**.
- Drops **constants**: 2n + 10 steps is O(n).
- Drops **lower-order terms**: n² + n is O(n²).
- **Doesn't give seconds**: for a concrete n, the constant decides who wins.
- To estimate, apply the ratio of n to the class: n ×100 is ×100 in O(n), ×10,000 in O(n²).
```

```notes
3 = "In an English interview: worst case, constant factors, lower-order terms."
5 = "A database trip costs ~1 ms; an in-memory comparison, ~1 ns. One trip per item is n trips: fetch everything at once."
```

```panel
kind = "table"
title = "The classes you'll see"
header = ["Class", "In words", "In the backend"]
rows = [
  ["O(1)", "doesn't depend on n", "`HashMap.get`, `HashSet.contains`"],
  ["O(log n)", "cuts in half", "database index, `Collections.binarySearch`"],
  ["O(n)", "looks one by one", "`List.contains`, scanning the result"],
  ["O(n log n)", "a good way to sort", "`list.sort`, ORDER BY without an index"],
  ["O(n²)", "each against all", "loop inside a loop"],
]
```

## Estimate.java

```java
import java.util.Locale;

public class Estimate {
    static Locale US = Locale.US;

    public static void main(String[] args) {
        double base = 1.0;    // s, measured with n0
        double n0 = 1_000;    // in the test
        double n1 = 100_000;  // in production
        double r = n1 / n0;   // n grew 100x

        long lin = Math.round(base * r);
        long nlog = Math.round(base * r
            * Math.log(n1) / Math.log(n0));
        long quad = Math.round(base * r * r);

        line("O(n):", lin);
        line("O(n log n):", nlog);
        line("O(n²):", quad);
        System.out.printf(US, "~%.1f h at O(n²)%n",
            quad / 3600.0);
    }

    static void line(String cls, long s) {
        System.out.printf(US, "%-11s %,6d s%n",
            cls, s);
    }
}
```

```output
O(n):          100 s
O(n log n):    167 s
O(n²):      10,000 s
~2.8 h at O(n²)
```

```notes
13 = "log 100,000 ÷ log 1,000 = 5 ÷ 3: only ~1.7x more than O(n)."
15 = "The code didn't change; n did. It's the page's \"works on my machine\"."
```

```rust name=estimate.rs
fn main() {
    let base = 1.0_f64; // s, measured with n0
    let n0 = 1_000.0_f64; // in the test
    let n1 = 100_000.0_f64; // in production
    let r = n1 / n0; // n grew 100x

    let lin = (base * r).round() as u64;
    let nlog = (base * r * n1.ln() / n0.ln()).round() as u64;
    let quad = (base * r * r).round() as u64;

    line("O(n):", lin);
    line("O(n log n):", nlog);
    line("O(n²):", quad);
    let hours = quad as f64 / 3600.0;
    println!("~{hours:.1} h at O(n²)");
}

// thousands with a comma
fn thousands(n: u64) -> String {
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

fn line(class: &str, s: u64) {
    println!("{class:<11} {:>6} s", thousands(s));
}
```

```output
O(n):          100 s
O(n log n):    167 s
O(n²):      10,000 s
~2.8 h at O(n²)
```

```notes
8 = "log 100,000 ÷ log 1,000 = 5 ÷ 3: only ~1.7x more than O(n)."
9 = "The code didn't change; n did. It's the page's \"works on my machine\"."
```

```python name=estimate.py
import math

base = 1.0  # s, measured with n0
n0 = 1_000  # in the test
n1 = 100_000  # in production
r = n1 / n0  # n grew 100x

lin = round(base * r)
nlog = round(base * r * math.log(n1) / math.log(n0))
quad = round(base * r * r)

for name, s in (("O(n):", lin), ("O(n log n):", nlog), ("O(n²):", quad)):
    print(f"{name:<11} {s:>6,} s")
print(f"~{quad / 3600:.1f} h at O(n²)")
```

```output
O(n):          100 s
O(n log n):    167 s
O(n²):      10,000 s
~2.8 h at O(n²)
```

```notes
9 = "log 100,000 ÷ log 1,000 = 5 ÷ 3: only ~1.7x more than O(n)."
10 = "The code didn't change; n did. It's the page's \"works on my machine\"."
```

```go name=estimate.go
package main

import (
	"fmt"
	"math"
)

func main() {
	base := 1.0    // s, measured with n0
	n0 := 1000.0   // in the test
	n1 := 100000.0 // in production
	r := n1 / n0   // n grew 100x

	lin := base * r
	nlog := base * r * math.Log(n1) / math.Log(n0)
	quad := base * r * r

	fmt.Printf("%-11s %6.0f s\n", "O(n):", lin)
	fmt.Printf("%-11s %6.0f s\n", "O(n log n):", nlog)
	fmt.Printf("%-11s %6.0f s\n", "O(n²):", quad)
	tenths := int(math.Round(quad / 360))
	fmt.Printf("~%d.%d h at O(n²)\n", tenths/10, tenths%10)
}
```

```output
O(n):          100 s
O(n log n):    167 s
O(n²):       10000 s
~2.8 h at O(n²)
```

```notes
15 = "log 100,000 ÷ log 1,000 = 5 ÷ 3: only ~1.7x more than O(n)."
12 = "The code didn't change; n did. It's the page's \"works on my machine\"."
```

```typescript name=estimate.ts
const base = 1.0; // s, measured with n0
const n0 = 1_000; // in the test
const n1 = 100_000; // in production
const r = n1 / n0; // n grew 100x

const estimates: [string, number][] = [
  ["O(n):", base * r],
  ["O(n log n):", base * r * (Math.log(n1) / Math.log(n0))],
  ["O(n²):", base * r * r],
];

const whole = new Intl.NumberFormat("en-US", { maximumFractionDigits: 0 });
for (const [name, seconds] of estimates) {
  console.log(`${name.padEnd(11)} ${whole.format(seconds).padStart(6)} s`);
}
const hours = (base * r * r) / 3600;
console.log(`~${hours.toFixed(1)} h at O(n²)`);
```

```output
O(n):          100 s
O(n log n):    167 s
O(n²):      10,000 s
~2.8 h at O(n²)
```

```notes
8 = "log 100,000 ÷ log 1,000 = 5 ÷ 3: only ~1.7x more than O(n)."
9 = "The code didn't change; n did. It's the page's \"works on my machine\"."
```

```kotlin name=estimate.kt
import java.util.Locale
import kotlin.math.ln
import kotlin.math.roundToLong

val us: Locale = Locale.US

fun main() {
    val base = 1.0       // s, measured with n0
    val n0 = 1_000.0     // in the test
    val n1 = 100_000.0   // in production
    val r = n1 / n0      // n grew 100x

    val lin = (base * r).roundToLong()
    val nlog = (base * r * ln(n1) / ln(n0)).roundToLong()
    val quad = (base * r * r).roundToLong()

    line("O(n):", lin)
    line("O(n log n):", nlog)
    line("O(n²):", quad)
    println("~%.1f h at O(n²)".format(us, quad / 3600.0))
}

fun line(cls: String, s: Long) =
    println("%-11s %,6d s".format(us, cls, s))
```

```output
O(n):          100 s
O(n log n):    167 s
O(n²):      10,000 s
~2.8 h at O(n²)
```

```notes
14 = "log 100,000 ÷ log 1,000 = 5 ÷ 3: only ~1.7x more than O(n)."
15 = "The code didn't change; n did. It's the page's \"works on my machine\"."
```

```cpp name=estimate.cpp
#include <cmath>
#include <print>

int main() {
    double base = 1.0;   // s, measured with n0
    double n0 = 1'000;   // in the test
    double n1 = 100'000; // in production
    double r = n1 / n0;  // n grew 100x

    double quad = base * r * r;
    std::println("{:<11} {:6.0f} s", "O(n):", base * r);
    std::println("{:<11} {:6.0f} s", "O(n log n):", base * r * std::log(n1) / std::log(n0));
    std::println("{:<11} {:6.0f} s", "O(n²):", quad);

    long long tenths = std::llround(quad / 360);
    std::println("~{}.{} h at O(n²)", tenths / 10, tenths % 10);
}
```

```output
O(n):          100 s
O(n log n):    167 s
O(n²):       10000 s
~2.8 h at O(n²)
```

```notes
12 = "log 100,000 ÷ log 1,000 = 5 ÷ 3: only ~1.7x more than O(n)."
13 = "The code didn't change; n did. It's the page's \"works on my machine\"."
```

```php name=estimate.php
<?php
declare(strict_types=1);

$base = 1.0;    // s, measured with n0
$n0 = 1_000;    // in the test
$n1 = 100_000;  // in production
$r = $n1 / $n0; // n grew 100x

$lin = round($base * $r);
$nlog = round($base * $r * log($n1) / log($n0));
$quad = round($base * $r * $r);

$rows = ["O(n):" => $lin, "O(n log n):" => $nlog,
    "O(n²):" => $quad];
foreach ($rows as $name => $s) {
    // mb_str_pad counts characters: ² takes two bytes
    printf("%s %6s s\n", mb_str_pad($name, 11),
        number_format($s));
}
printf("~%s h at O(n²)\n",
    number_format($quad / 3600, 1));
```

```output
O(n):          100 s
O(n log n):    167 s
O(n²):      10,000 s
~2.8 h at O(n²)
```

```notes
10 = "log 100,000 ÷ log 1,000 = 5 ÷ 3: only ~1.7x more than O(n)."
20 = "The code didn't change; n did. It's the page's \"works on my machine\"."
```

## incidente-relatorio.log

{{quiz:c2-incident-1}}

# The structure sets the price of a step

- List.contains looks one by one, O(n); HashSet.contains goes straight there, O(1) on average.
- contains on a List inside a loop becomes O(n²); a HashSet built before the loop keeps it O(n).
- Intersection of two lists: two loops O(n·m); HashSet O(n + m) with O(n) memory; two pointers O(n + m) with no memory, if they already come in order.
- Trading memory for time is the decision: I say what I gain and how much memory I pay.

## ideia.md

```md
# The structure sets the price of a step
A drawer with dividers finds fast; a basket stores fast. Each structure picks what gets cheap.
- `List.contains` looks one by one: **O(n)**. `HashSet.contains` goes straight there: **O(1)** on average.
- List `contains` inside the loop: n × n. HashSet built before the loop: n.
- The price is memory: the set takes O(n). It's **trading memory for time**.
- Lists already in order: **two pointers**, one finger on each, no extra memory.
```

```notes
3 = "On average: the hash leads straight to the slot. The worst case shows up in the extra."
6 = "Advance the finger on the smaller one: it can't show up further along in the other list."
```

```panel
kind = "table"
title = "Two lists: which IDs are in both?"
caption = "With 100 thousand in each: 10 billion comparisons against ~200 thousand steps."
header = ["Recipe", "Time", "Extra memory", "When it fits"]
rows = [
  ["two loops", "O(n·m)", "none", "small lists"],
  ["HashSet of one, look up the other", "O(n + m)", "O(n)", "general case"],
  ["two pointers", "O(n + m)", "none", "lists that already arrive sorted (ORDER BY)"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## Intersection.java

```java
import java.util.*;

public class Intersection {
    public static void main(String[] args) {
        List<Integer> a = new ArrayList<>();
        List<Integer> b = new ArrayList<>();
        for (int i = 1; i <= 10_000; i++) {
            a.add(i * 2); // even numbers
            b.add(i * 3); // multiples of 3
        }

        long steps = 0;
        int common = 0;
        for (int x : a)
            for (int y : b) {
                steps++;
                if (x == y) common++;
            }
        System.out.println("two loops: " + steps
            + " steps, " + common + " common");

        steps = 0;
        common = 0;
        Set<Integer> seen = new HashSet<>(a);
        steps += a.size();
        for (int y : b) {
            steps++;
            if (seen.contains(y)) common++;
        }
        System.out.println("HashSet: " + steps
            + " steps, " + common + " common");
    }
}
```

```output
two loops: 100000000 steps, 3333 common
HashSet: 20000 steps, 3333 common
```

```notes
24 = "One pass: O(n). This is where you pay the memory."
28 = "Each lookup goes straight to the slot: O(1) on average."
```

```rust name=intersection.rs
use std::collections::HashSet;

fn main() {
    let a: Vec<u32> = (1..=10_000).map(|i| i * 2).collect(); // even numbers
    let b: Vec<u32> = (1..=10_000).map(|i| i * 3).collect(); // multiples of 3

    let mut steps: u64 = 0;
    let mut common = 0;
    for x in &a {
        for y in &b {
            steps += 1;
            if x == y {
                common += 1;
            }
        }
    }
    println!("two loops: {steps} steps, {common} common");

    steps = 0;
    common = 0;
    let seen: HashSet<u32> = a.iter().copied().collect();
    steps += a.len() as u64;
    for y in &b {
        steps += 1;
        if seen.contains(y) {
            common += 1;
        }
    }
    println!("HashSet: {steps} steps, {common} common");
}
```

```output
two loops: 100000000 steps, 3333 common
HashSet: 20000 steps, 3333 common
```

```notes
21 = "One pass: O(n). This is where you pay the memory."
25 = "Each lookup goes straight to the slot: O(1) on average."
```

```python name=intersection.py
a = [i * 2 for i in range(1, 3_001)]  # even numbers
b = [i * 3 for i in range(1, 3_001)]  # multiples of 3

steps = common = 0
for x in a:
    for y in b:
        steps += 1
        if x == y:
            common += 1
print(f"two loops: {steps} steps, {common} common")

seen = set(a)
steps = len(a)
common = 0
for y in b:
    steps += 1
    if y in seen:
        common += 1
print(f"set: {steps} steps, {common} common")
```

```output
two loops: 9000000 steps, 1000 common
set: 6000 steps, 1000 common
```

```notes
12 = "One pass: O(n). This is where you pay the memory."
17 = "Each lookup goes straight to the slot: O(1) on average."
```

```go name=intersection.go
package main

import "fmt"

func main() {
	var a, b []int
	for i := 1; i <= 3000; i++ {
		a = append(a, i*2) // even numbers
		b = append(b, i*3) // multiples of 3
	}

	steps, common := 0, 0
	for _, x := range a {
		for _, y := range b {
			steps++
			if x == y {
				common++
			}
		}
	}
	fmt.Printf("two loops: %d steps, %d common\n", steps, common)

	seen := make(map[int]bool, len(a))
	for _, x := range a {
		seen[x] = true
	}
	steps, common = len(a), 0
	for _, y := range b {
		steps++
		if seen[y] {
			common++
		}
	}
	fmt.Printf("set: %d steps, %d common\n", steps, common)
}
```

```output
two loops: 9000000 steps, 1000 common
set: 6000 steps, 1000 common
```

```notes
23 = "One pass: O(n). This is where you pay the memory."
30 = "Each lookup goes straight to the slot: O(1) on average."
```

```typescript name=intersection.ts
const a = Array.from({ length: 10_000 }, (_, i) => (i + 1) * 2); // even numbers
const b = Array.from({ length: 10_000 }, (_, i) => (i + 1) * 3); // multiples of 3

let steps = 0;
let common = 0;
for (const x of a) {
  for (const y of b) {
    steps++;
    if (x === y) common++;
  }
}
console.log(`two loops: ${steps} steps, ${common} common`);

const seen = new Set(a);
steps = a.length;
common = 0;
for (const y of b) {
  steps++;
  if (seen.has(y)) common++;
}
console.log(`Set: ${steps} steps, ${common} common`);
```

```output
two loops: 100000000 steps, 3333 common
Set: 20000 steps, 3333 common
```

```notes
14 = "One pass: O(n). This is where you pay the memory."
19 = "Each lookup goes straight to the slot: O(1) on average."
```

```kotlin name=intersection.kt
fun main() {
    val a = (1..10_000).map { it * 2 } // even numbers
    val b = (1..10_000).map { it * 3 } // multiples of 3

    var steps = 0L
    var common = 0
    for (x in a) {
        for (y in b) {
            steps++
            if (x == y) common++
        }
    }
    println("two loops: $steps steps, $common common")

    val seen = a.toHashSet()
    steps = a.size.toLong()
    common = 0
    for (y in b) {
        steps++
        if (y in seen) common++
    }
    println("HashSet: $steps steps, $common common")
}
```

```output
two loops: 100000000 steps, 3333 common
HashSet: 20000 steps, 3333 common
```

```notes
15 = "One pass: O(n). This is where you pay the memory."
20 = "Each lookup goes straight to the slot: O(1) on average."
```

```cpp name=intersection.cpp
#include <print>
#include <unordered_set>
#include <vector>

int main() {
    std::vector<int> a;
    std::vector<int> b;
    for (int i = 1; i <= 10'000; i++) {
        a.push_back(i * 2); // even numbers
        b.push_back(i * 3); // multiples of 3
    }

    long long steps = 0;
    int common = 0;
    for (int x : a) {
        for (int y : b) {
            steps++;
            if (x == y) {
                common++;
            }
        }
    }
    std::println("two loops: {} steps, {} common", steps, common);

    steps = 0;
    common = 0;
    std::unordered_set<int> seen(a.begin(), a.end());
    steps += std::ssize(a);
    for (int y : b) {
        steps++;
        if (seen.contains(y)) {
            common++;
        }
    }
    std::println("unordered_set: {} steps, {} common", steps, common);
}
```

```output
two loops: 100000000 steps, 3333 common
unordered_set: 20000 steps, 3333 common
```

```notes
27 = "One pass: O(n). This is where you pay the memory."
31 = "Each lookup goes straight to the slot: O(1) on average."
```

```php name=intersection.php
<?php
declare(strict_types=1);

$a = [];
$b = [];
for ($i = 1; $i <= 3_000; $i++) {
    $a[] = $i * 2; // even numbers
    $b[] = $i * 3; // multiples of 3
}

$steps = 0;
$common = 0;
foreach ($a as $x) {
    foreach ($b as $y) {
        $steps++;
        if ($x === $y) {
            $common++;
        }
    }
}
echo "two loops: $steps steps, $common common\n";

$common = 0;
$seen = array_flip($a); // values become keys
$steps = count($a);
foreach ($b as $y) {
    $steps++;
    if (isset($seen[$y])) {
        $common++;
    }
}
echo "keys: $steps steps, $common common\n";
```

```output
two loops: 9000000 steps, 1000 common
keys: 6000 steps, 1000 common
```

```notes
24 = "One pass: O(n). This is where you pay the memory. PHP has no set type built into the language: the values become keys of an array."
28 = "`isset` asks for one key and goes straight to it: O(1) on average. `in_array` would look one by one, O(n)."
```

# Going deeper: what the interviewer digs into

- HashSet's O(1) is an average: a bad hashCode puts everything in the same slot, and the batch becomes O(n²).
- Worst case, average case and amortized are different things: ArrayList.add is amortized O(1).
- Memory has a Big O and has a constant: a HashSet<Long> weighs about 8 times a long[].
- Sorting just to use two pointers costs O(n log n): worth it when the order comes for free or memory is the limit.

## pior-medio.md

```md
# Worst case, average case, amortized
- **Worst**: the unluckiest input. **Average**: the expected one. **Amortized**: the average over a sequence.
- HashSet's O(1) is an average: it depends on `hashCode` spreading the keys across the slots.
- Bad `hashCode`: all in the same slot, each lookup O(n), the batch O(n²).
- `ArrayList.add` is amortized O(1): when full, it grows ~50% and copies everything, but rarely.
- Memory has a constant too: a `HashSet<Long>` weighs several times a `long[]`.
```

```notes
4 = "Since Java 8, a very full slot becomes a tree and drops to O(log n), but it only helps if the key is Comparable."
```

```panel
kind = "bars"
title = "Memory for 100 thousand IDs"
caption = "Per item: a 32-byte node and a 24-byte Long, plus the table of 262,144 slots. 64-bit math."
unit = "MB"
items = [
  { label = "long[]", value = 0.8, color = "ok", text = "0.8 MB" },
  { label = "HashSet<Long>", value = 6.6, color = "erro", text = "~6.6 MB" },
]
```

## incidente-hashcode.log

{{quiz:c4-incident-1}}
