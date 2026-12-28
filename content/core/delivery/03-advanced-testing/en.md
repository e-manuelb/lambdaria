+++
title = "Advanced testing: properties and mutation"
npc = "Ms. Prumo"
hello = [
  "I don't check three hand-picked plates with the plumb line. I check a thousand, drawn at random.",
  "And now and then I scratch one on purpose, to see if the inspector notices.",
]
after = "A scratch that gets past the inspector means an inspector who needs training."

[techniques.general-property]
name = "Property, not just example"
desc = "State what holds for any input and let the tool generate hundreds of cases and shrink the failure."

[techniques.boundary-test]
name = "Assert at the boundary"
desc = "A surviving mutant calls for a test that asserts the exact value of the rule: R$ 100.00, the cap, zero."
+++

# Property instead of example

- The example test checks the case I thought of; the property says what holds for any valid input.
- The tool generates many inputs, with edges like 0 and 1, and shrinks the failure to the smallest case that still fails.
- After the fix, the shrunk case becomes a fixed example test: another seed may skip that case.

## ideia.md

```md
# Property instead of example
- **Example**: tests the case you thought of. The bug lives in the other one.
- **Property**: says what holds for every valid input. The sum of the parts is the total, none is negative.
- The tool generates many inputs (1000 in jqwik, 100 in Hypothesis), with edges like 0, 1 and the maximum.
- When one fails, it **shrinks** the input to the smallest case that still fails.
- The draw's **seed** reproduces the failure. Another seed may miss it: the shrunk case, once fixed, becomes a fixed test.
```

```notes
3 = "Another invariant: the sorted list has the original's elements."
```

```panel
kind = "list"
title = "In jqwik and Hypothesis"
caption = "jqwik: JUnit 5, 1000; Hypothesis: pytest, 100."
items = [
  "`@Property`",
  "`@ForAll @LongRange(min = 0, max = 1_000_000) long total`",
  "`@ForAll @IntRange(min = 1, max = 12) int n`",
  "`@given(st.integers(0,1_000_000),` `st.integers(1,12))`",
  "`@example(2,4)`",
]
```

## Property.java

```java
import java.util.*;

public class Property {
    // buggy: rounds and dumps the remainder on the last one
    static long[] split(long total, int n) {
        long[] p = new long[n];
        long part = Math.round((double) total / n);
        Arrays.fill(p, part);
        p[n - 1] = total - part * (n - 1);
        return p;
    }
    // holds for ANY valid input
    static boolean holds(long total, int n) {
        long[] p = split(total, n);
        var s = Arrays.stream(p).summaryStatistics();
        return s.getSum() == total && s.getMin() >= 0
            && s.getMax() - s.getMin() <= 1;
    }

    public static void main(String[] a) {
        System.out.println("example 1000 in 4: "
            + Arrays.toString(split(1000, 4)));
        Random rnd = new Random(7);
        for (int i = 1; i <= 1000; i++) {
            long t = rnd.nextLong(1_000_000);
            int n = 1 + rnd.nextInt(12);
            if (holds(t, n)) continue;
            System.out.println("try " + i
                + ": failed with " + t + " in " + n);
            // shrink while the smaller one still fails
            for (boolean changed = true; changed; ) {
                changed = false;
                for (long m = 0; m < t; m++)
                    if (!holds(m, n)) {
                        t = m; changed = true; break;
                    }
                if (n > 1 && !holds(t, n - 1)) {
                    n--; changed = true;
                }
            }
            System.out.println("shrunk: " + t
                + " in " + n + " = "
                + Arrays.toString(split(t, n)));
            return;
        }
        System.out.println("1000 inputs, everything holds");
    }
}
```

```output
example 1000 in 4: [250, 250, 250, 250]
try 7: failed with 114151 in 11
shrunk: 2 in 4 = [1, 1, 1, -1]
```

```notes
7 = "Rounds each part, dumps the remainder on the last. With 2 in 4, the part is 1 and the last is 2 − 3 = −1."
13 = "Three properties, no fixed expected value: sum equal to the total, none negative, difference of at most 1."
23 = "Fixed seed: the same failure repeats. jqwik prints the seed for the same reason."
31 = "Tries smaller inputs and keeps the first one that still fails."
```

```kotlin name=property.kt
import java.util.Random
import kotlin.math.roundToLong

// buggy: rounds and dumps the remainder on the last one
fun split(total: Long, n: Int): LongArray {
    val part = (total.toDouble() / n).roundToLong()
    val p = LongArray(n) { part }
    p[n - 1] = total - part * (n - 1)
    return p
}

// holds for ANY valid input
fun holds(total: Long, n: Int): Boolean {
    val p = split(total, n)
    return p.sum() == total && p.min() >= 0
        && p.max() - p.min() <= 1
}

fun main() {
    println("example 1000 in 4: " +
        split(1000, 4).contentToString())
    val rnd = Random(7)
    for (i in 1..1000) {
        var t = rnd.nextLong(1_000_000)
        var n = 1 + rnd.nextInt(12)
        if (holds(t, n)) continue
        println("try $i: failed with $t in $n")
        // shrink while the smaller one still fails
        do {
            var changed = false
            val smaller = (0 until t).firstOrNull { !holds(it, n) }
            if (smaller != null) { t = smaller; changed = true }
            if (n > 1 && !holds(t, n - 1)) { n--; changed = true }
        } while (changed)
        println("shrunk: $t in $n = " +
            split(t, n).contentToString())
        return
    }
    println("1000 inputs, everything holds")
}
```

```output
example 1000 in 4: [250, 250, 250, 250]
try 7: failed with 114151 in 11
shrunk: 2 in 4 = [1, 1, 1, -1]
```

```notes
6 = "Rounds each part, dumps the remainder on the last. With 2 in 4, the part is 1 and the last is 2 − 3 = −1."
15 = "Three properties, no fixed expected value: sum equal to the total, none negative, difference of at most 1."
22 = "Fixed seed: the same failure repeats. jqwik prints the seed for the same reason."
31 = "Tries smaller inputs and keeps the first one that still fails."
```

```python name=property.py
import random


# buggy: rounds and dumps the remainder on the last one
def split(total: int, n: int) -> list[int]:
    part = round(total / n)
    parts = [part] * n
    parts[-1] = total - part * (n - 1)
    return parts


# holds for ANY valid input
def holds(total: int, n: int) -> bool:
    p = split(total, n)
    return sum(p) == total and min(p) >= 0 and max(p) - min(p) <= 1


def shrink(total: int, n: int) -> tuple[int, int]:
    # shrink while the smaller one still fails
    while True:
        smaller = (m for m in range(total) if not holds(m, n))
        m = next(smaller, None)
        if m is not None:
            total = m
        elif n > 1 and not holds(total, n - 1):
            n -= 1
        else:
            return total, n


print("example 1000 in 4:", split(1000, 4))
rnd = random.Random(7)
for i in range(1, 1001):
    total = rnd.randrange(1_000_000)
    n = rnd.randint(1, 12)
    if not holds(total, n):
        print(f"try {i}: failed with {total} in {n}")
        total, n = shrink(total, n)
        print(f"shrunk: {total} in {n} = {split(total, n)}")
        break
else:
    print("1000 inputs, everything holds")
```

```output
example 1000 in 4: [250, 250, 250, 250]
try 2: failed with 414002 in 11
shrunk: 2 in 4 = [0, 0, 0, 2]
```

```notes
6 = "Python's `round` sends a half to the even number: with 2 in 4 the part is `round(0.5)` = 0 and the last is 2."
15 = "Three properties, no fixed expected value: sum equal to the total, none negative, difference of at most 1."
32 = "Fixed seed: the same failure repeats. Hypothesis, instead, saves the failing example and replays it."
21 = "Tries smaller inputs and keeps the first one that still fails."
```

```go name=property.go
package main

import (
	"fmt"
	"math"
	"math/rand/v2"
	"slices"
)

// buggy: rounds and dumps the rest on the last one
func split(total, n int) []int {
	part := int(math.Round(float64(total) / float64(n)))
	parts := slices.Repeat([]int{part}, n)
	parts[n-1] = total - part*(n-1)
	return parts
}

// must hold for ANY valid input
func holds(total, n int) bool {
	p := split(total, n)
	sum := 0
	for _, v := range p {
		sum += v
	}
	low, high := slices.Min(p), slices.Max(p)
	return sum == total && low >= 0 && high-low <= 1
}

// shrink while something smaller still fails
func shrink(total, n int) (int, int) {
	for changed := true; changed; {
		changed = false
		for m := range total {
			if !holds(m, n) {
				total, changed = m, true
				break
			}
		}
		if n > 1 && !holds(total, n-1) {
			n, changed = n-1, true
		}
	}
	return total, n
}

func main() {
	fmt.Println("example 1000 in 4:", split(1000, 4))
	rnd := rand.New(rand.NewPCG(7, 0))
	for i := 1; i <= 1000; i++ {
		total := rnd.IntN(1_000_000)
		n := 1 + rnd.IntN(12)
		if holds(total, n) {
			continue
		}
		fmt.Printf("try %d: failed with %d in %d\n",
			i, total, n)
		total, n = shrink(total, n)
		fmt.Printf("shrunk: %d in %d = %v\n",
			total, n, split(total, n))
		return
	}
	fmt.Println("1000 inputs, all hold")
}
```

```output
example 1000 in 4: [250 250 250 250]
try 3: failed with 865393 in 10
shrunk: 2 in 4 = [1 1 1 -1]
```

```notes
12 = "`math.Round` sends a half away from zero: with 2 in 4 the part is 1 and the last is 2 − 3 = −1."
26 = "Three properties, no fixed expected value: sum equal to the total, none negative, difference of at most 1."
48 = "Fixed seed: the same failure repeats. Go fuzzing (`go test -fuzz`), instead, saves the failing input in testdata/ and `go test` replays it."
33 = "Tries smaller inputs and keeps the first one that still fails."
```

```typescript name=property.ts
// buggy: rounds and dumps the remainder on the last one
function split(total: number, n: number): number[] {
  const part = Math.round(total / n);
  const parts = Array<number>(n).fill(part);
  parts[n - 1] = total - part * (n - 1);
  return parts;
}

// holds for ANY valid input
function holds(total: number, n: number): boolean {
  const p = split(total, n);
  const sum = p.reduce((a, b) => a + b, 0);
  const low = Math.min(...p);
  return sum === total && low >= 0 && Math.max(...p) - low <= 1;
}

// Math.random takes no seed: a tiny generator that does
function seeded(seed: number): (limit: number) => number {
  let state = seed;
  return (limit) => {
    state = (state * 48271) % 2147483647;
    return state % limit;
  };
}

// shrink while the smaller one still fails
function shrink(total: number, n: number): [number, number] {
  for (let changed = true; changed; ) {
    changed = false;
    for (let m = 0; m < total; m++)
      if (!holds(m, n)) {
        total = m;
        changed = true;
        break;
      }
    if (n > 1 && !holds(total, n - 1)) {
      n--;
      changed = true;
    }
  }
  return [total, n];
}

function show(parts: number[]): string {
  return `[${parts.join(", ")}]`;
}

function main(): void {
  console.log(`example 1000 in 4: ${show(split(1000, 4))}`);
  const draw = seeded(7);
  for (let i = 1; i <= 1000; i++) {
    const total = draw(1_000_000);
    const n = 1 + draw(12);
    if (holds(total, n)) continue;
    console.log(`try ${i}: failed with ${total} in ${n}`);
    const [t, k] = shrink(total, n);
    const parts = show(split(t, k));
    console.log(`shrunk: ${t} in ${k} = ${parts}`);
    return;
  }
  console.log("1000 inputs, everything holds");
}

main();
```

```output
example 1000 in 4: [250, 250, 250, 250]
try 3: failed with 781405 in 11
shrunk: 2 in 4 = [1, 1, 1, -1]
```

```notes
3 = "Rounds each part, dumps the remainder on the last. With 2 in 4, the part is 1 and the last is 2 − 3 = −1."
10 = "Three properties, no fixed expected value: sum equal to the total, none negative, difference of at most 1."
28 = "Tries smaller inputs and keeps the first one that still fails."
50 = "`Math.random` has no seed. A fixed seed repeats the failure."
51 = "fast-check runs this loop for you: `await fc.assert(fc.property(...))` draws 100 inputs by default and reports the seed and the shrunk counterexample."
```

```cpp name=property.cpp
#include <algorithm>
#include <cmath>
#include <numeric>
#include <print>
#include <random>
#include <vector>

// buggy: rounds and dumps the remainder on the last one
std::vector<long> split(long total, int n) {
    long part = std::lround(static_cast<double>(total) / n);
    std::vector<long> p(n, part);
    p[n - 1] = total - part * (n - 1);
    return p;
}

// holds for ANY valid input
bool holds(long total, int n) {
    auto p = split(total, n);
    auto [min, max] = std::ranges::minmax(p);
    return std::accumulate(p.begin(), p.end(), 0L) == total && min >= 0 && max - min <= 1;
}

int main() {
    std::println("example 1000 in 4: {}", split(1000, 4));
    std::mt19937 rnd(7);
    std::uniform_int_distribution<long> totals(0, 999'999);
    std::uniform_int_distribution<int> parts(1, 12);
    for (int i = 1; i <= 1000; i++) {
        long t = totals(rnd);
        int n = parts(rnd);
        if (holds(t, n))
            continue;
        std::println("try {}: failed with {} in {}", i, t, n);
        // shrink while the smaller one still fails
        for (bool changed = true; changed;) {
            changed = false;
            for (long m = 0; m < t; m++)
                if (!holds(m, n)) {
                    t = m;
                    changed = true;
                    break;
                }
            if (n > 1 && !holds(t, n - 1)) {
                n--;
                changed = true;
            }
        }
        std::println("shrunk: {} in {} = {}", t, n, split(t, n));
        return 0;
    }
    std::println("1000 inputs, everything holds");
}
```

```output
example 1000 in 4: [250, 250, 250, 250]
try 1: failed with 585903 in 5
shrunk: 2 in 4 = [1, 1, 1, -1]
```

```notes
12 = "Rounds each part, dumps the remainder on the last. With 2 in 4, the part is 1 and the last is 2 − 3 = −1."
20 = "Three properties, no fixed expected value: sum equal to the total, none negative, difference of at most 1."
25 = "Fixed seed: the same failure repeats. Without recording the seed, a random failure doesn't come back."
37 = "Tries smaller inputs and keeps the first one that still fails."
```

## incidente-desconto.log

{{quiz:c1-incident-1}}

# Which property to write

- A property fits where the logic is pure and the rule is clear: money, parsers, serialization, state machines.
- I never reimplement the function in the test, nor compare the result with itself: it passes with any bug.
- The JSON round trip catches a forgotten field, time zone, `BigDecimal` or `Decimal` scale and Unicode.

## ideia.md

```md
# Which property to write
- It fits where the logic is pure and the rule is clear: money, parsers, serialization, state machines.
- It does not fit glue code, like the controller that only passes things along.
- Do not reimplement the function in the test: if the rule is wrong, test and code are wrong together.
- Do not compare the result with itself.
```

```panel
kind = "table"
title = "The patterns"
header = ["Pattern", "Example in the backend"]
rows = [
  ["invariant", "the sum of the parts is the total"],
  ["round trip", "reading the JSON (JavaScript Object Notation) written gives back the original DTO (Data Transfer Object)"],
  ["oracle", "the optimized version gives the same as the old one, slow and right; delete the old one after the deploy"],
  ["idempotency", "processing the same message twice gives the same balance"],
  ["determinism", "the same input gives the same output: catches clock, HashMap or set order, shared state"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-fuso.log

{{quiz:c2-incident-1}}

# Who tests the tests: mutation

- Coverage says the line ran, not that an assert checked the result.
- Mutation plants a small bug and runs the suite: a killed mutant was caught; a survivor points at what nobody verifies.
- What kills the boundary mutant is the assert on the exact value of the rule: R$ 100.00, the cap, zero.

## ideia.md

```md
# Who tests the tests
- **Coverage** says the line ran. It does not say an assert checked the result.
- **Mutation** is blowing smoke near the detector and seeing if it beeps: the tool plants a small bug and runs the suite.
- **Killed** mutant: some test caught it. **Survivor**: the line and the change nobody verifies.
- In Java, **PIT** (pitest) mutates the bytecode and runs only the tests that cover the mutated line. In Python, **mutmut** mutates the source and runs the tests that use the mutated function.
```

```notes
4 = "Mutation score = killed ÷ total."
```

```panel
kind = "table"
title = "Mutators that catch the most bugs"
header = ["Mutator", "What it swaps"]
rows = [
  ["boundary", "`<` for `<=` and the reverse"],
  ["math", "`*` for `/`, `+` for `-`"],
  ["negated condition (PIT)", "`if (x)` becomes `if (!x)`"],
  ["return (PIT)", "the return becomes empty or 0"],
  ["removed call (PIT)", "the call vanishes"],
]
```

## Mutation.java

```java
import java.util.*;
import java.util.function.Predicate;

public class Mutation {
    interface T { long c(long v); }
    record TestCase(String name, Predicate<T> ok) {}
    static final String[] M = {"v < 0", "v < 10_000",
        "v * 3", "no Math.min"};

    // k = 0 is the original; 1 to 4 change a single spot
    static T fee(int k) {
        return v -> {
            if (k == 1 ? v < 0 : v <= 0)
                throw new IllegalArgumentException();
            if (k == 2 ? v < 10_000 : v <= 10_000)
                return 0;
            long x = v * (k == 3 ? 3 : 2) / 100;
            return k == 4 ? x : Math.min(500, x);
        };
    }

    static boolean throwsError(T t) {
        try { t.c(0); return false; }
        catch (IllegalArgumentException e) {
            return true;
        }
    }

    static void run(String name, List<TestCase> ts) {
        for (var t : ts)
            if (!t.ok().test(fee(0)))
                throw new AssertionError(t.name());
        int killed = 0;
        System.out.println(name);
        for (int k = 1; k <= 4; k++) {
            var m = fee(k);
            var killer = ts.stream()
                .filter(t -> !t.ok().test(m))
                .findFirst();
            if (killer.isPresent()) killed++;
            System.out.println("  " + M[k - 1] + ": "
                + (killer.isPresent() ? "KILLED by "
                    + killer.get().name()
                    : "SURVIVED"));
        }
        System.out.println("  killed: " + killed + "/4");
    }

    public static void main(String[] a) {
        var weak = List.of(
            new TestCase("R$ 50", t -> t.c(5_000) == 0),
            new TestCase("R$ 200",
                t -> t.c(20_000) == 400));
        var strong = new ArrayList<>(weak);
        strong.add(new TestCase("R$ 100.00",
            t -> t.c(10_000) == 0));
        strong.add(new TestCase("cap",
            t -> t.c(100_000) == 500));
        strong.add(new TestCase("zero", Mutation::throwsError));
        run("weak suite", weak);
        run("strong suite", strong);
    }
}
```

```output
weak suite
  v < 0: SURVIVED
  v < 10_000: SURVIVED
  v * 3: KILLED by R$ 200
  no Math.min: SURVIVED
  killed: 1/4
strong suite
  v < 0: KILLED by zero
  v < 10_000: KILLED by R$ 100.00
  v * 3: KILLED by R$ 200
  no Math.min: KILLED by cap
  killed: 4/4
```

```notes
13 = "Boundary mutant: `v < 0` lets zero through. Only a test with the exact zero kills it."
30 = "PIT precondition: all tests pass on the original code. If one fails, there is nothing to compare."
```

```kotlin name=mutation.kt
typealias Fee = (Long) -> Long

class TestCase(val name: String, val ok: (Fee) -> Boolean)

val mutants = listOf("v < 0", "v < 10_000",
    "v * 3", "no minOf")

// k = 0 is the original; 1 to 4 change a single spot
fun fee(k: Int): Fee = { v ->
    require(!(if (k == 1) v < 0 else v <= 0))
    if (if (k == 2) v < 10_000 else v <= 10_000) 0L
    else {
        val x = v * (if (k == 3) 3 else 2) / 100
        if (k == 4) x else minOf(500, x)
    }
}

fun throwsError(t: Fee): Boolean =
    try { t(0).let { false } }
    catch (e: IllegalArgumentException) { true }

fun run(name: String, ts: List<TestCase>) {
    for (t in ts) check(t.ok(fee(0))) { t.name }
    var killed = 0
    println(name)
    for (k in 1..4) {
        val m = fee(k)
        val killer = ts.firstOrNull { !it.ok(m) }
        if (killer != null) killed++
        println("  ${mutants[k - 1]}: " +
            (killer?.let { "KILLED by ${it.name}" }
                ?: "SURVIVED"))
    }
    println("  killed: $killed/4")
}

fun main() {
    val weak = listOf(
        TestCase("R$ 50") { it(5_000) == 0L },
        TestCase("R$ 200") { it(20_000) == 400L })
    val strong = weak + listOf(
        TestCase("R$ 100.00") { it(10_000) == 0L },
        TestCase("cap") { it(100_000) == 500L },
        TestCase("zero", ::throwsError))
    run("weak suite", weak)
    run("strong suite", strong)
}
```

```output
weak suite
  v < 0: SURVIVED
  v < 10_000: SURVIVED
  v * 3: KILLED by R$ 200
  no minOf: SURVIVED
  killed: 1/4
strong suite
  v < 0: KILLED by zero
  v < 10_000: KILLED by R$ 100.00
  v * 3: KILLED by R$ 200
  no minOf: KILLED by cap
  killed: 4/4
```

```notes
10 = "Boundary mutant: `v < 0` lets zero through. Only a test with the exact zero kills it."
23 = "PIT precondition: all tests pass on the original code. If one fails, there is nothing to compare."
```

```python name=mutation.py
# k = 0 is the original; 1 to 4 change a single spot
def fee(k: int):
    def calculate(v: int) -> int:
        if v < 0 if k == 1 else v <= 0:
            raise ValueError("invalid amount")
        if v < 10_000 if k == 2 else v <= 10_000:
            return 0
        x = v * (3 if k == 3 else 2) // 100
        return x if k == 4 else min(500, x)

    return calculate


def rejects_zero(f) -> bool:
    try:
        f(0)
    except ValueError:
        return True
    return False


def run(title: str, tests: dict) -> None:
    for name, ok in tests.items():
        if not ok(fee(0)):
            raise AssertionError(name)
    killed = 0
    print(title)
    mutants = ["v < 0", "v < 10_000", "v * 3", "no min()"]
    for k, mutant in enumerate(mutants, start=1):
        killers = (n for n, ok in tests.items() if not ok(fee(k)))
        killer = next(killers, None)
        killed += killer is not None
        result = f"KILLED by {killer}" if killer else "SURVIVED"
        print(f"  {mutant}: {result}")
    print(f"  killed: {killed}/4")


weak = {
    "R$ 50": lambda f: f(5_000) == 0,
    "R$ 200": lambda f: f(20_000) == 400,
}
strong = weak | {
    "R$ 100.00": lambda f: f(10_000) == 0,
    "cap": lambda f: f(100_000) == 500,
    "zero": rejects_zero,
}
run("weak suite", weak)
run("strong suite", strong)
```

```output
weak suite
  v < 0: SURVIVED
  v < 10_000: SURVIVED
  v * 3: KILLED by R$ 200
  no min(): SURVIVED
  killed: 1/4
strong suite
  v < 0: KILLED by zero
  v < 10_000: KILLED by R$ 100.00
  v * 3: KILLED by R$ 200
  no min(): KILLED by cap
  killed: 4/4
```

```notes
4 = "Boundary mutant: `v < 0` lets zero through. Only a test with the exact zero kills it."
24 = "mutmut's precondition too: the tests pass on the original code. If one fails, there is nothing to compare."
```

```go name=mutation.go
package main

import (
	"errors"
	"fmt"
)

type Calc func(int64) (int64, error)

type Test struct {
	name string
	ok   func(Calc) bool
}

// k = 0 is the original; 1 to 4 change one spot only
func fee(k int) Calc {
	return func(v int64) (int64, error) {
		invalid, exempt := v <= 0, v <= 10_000
		if k == 1 {
			invalid = v < 0
		}
		if k == 2 {
			exempt = v < 10_000
		}
		if invalid {
			return 0, errors.New("invalid value")
		}
		if exempt {
			return 0, nil
		}
		rate := int64(2)
		if k == 3 {
			rate = 3
		}
		x := v * rate / 100
		if k == 4 {
			return x, nil
		}
		return min(500, x), nil
	}
}

func charges(value, want int64) func(Calc) bool {
	return func(f Calc) bool {
		x, err := f(value)
		return err == nil && x == want
	}
}

func rejectsZero(f Calc) bool {
	_, err := f(0)
	return err != nil
}

func run(title string, tests []Test) {
	for _, t := range tests {
		if !t.ok(fee(0)) {
			panic(t.name)
		}
	}
	killed := 0
	fmt.Println(title)
	mutants := []string{"v < 0", "v < 10_000",
		"v * 3", "no min()"}
	for i, mutant := range mutants {
		end := "SURVIVED"
		for _, t := range tests {
			if !t.ok(fee(i + 1)) {
				end = "KILLED by " + t.name
				killed++
				break
			}
		}
		fmt.Printf("  %s: %s\n", mutant, end)
	}
	fmt.Printf("  killed: %d/4\n", killed)
}

func main() {
	weak := []Test{
		{"R$ 50", charges(5_000, 0)},
		{"R$ 200", charges(20_000, 400)},
	}
	strong := append(weak,
		Test{"R$ 100.00", charges(10_000, 0)},
		Test{"cap", charges(100_000, 500)},
		Test{"zero", rejectsZero})
	run("weak suite", weak)
	run("strong suite", strong)
}
```

```output
weak suite
  v < 0: SURVIVED
  v < 10_000: SURVIVED
  v * 3: KILLED by R$ 200
  no min(): SURVIVED
  killed: 1/4
strong suite
  v < 0: KILLED by zero
  v < 10_000: KILLED by R$ 100.00
  v * 3: KILLED by R$ 200
  no min(): KILLED by cap
  killed: 4/4
```

```notes
19 = "Boundary mutant: `v < 0` lets zero through. Only a test with the exact zero kills it."
57 = "Precondition of any mutation run: the tests pass on the original code. If one fails, there is nothing to compare."
```

```typescript name=mutation.ts
type Fee = (v: number) => number;
type Tests = Record<string, (f: Fee) => boolean>;

// k = 0 is the original; 1 to 4 change a single spot
function fee(k: number): Fee {
  return (v) => {
    if (k === 1 ? v < 0 : v <= 0) throw new RangeError("invalid");
    if (k === 2 ? v < 10_000 : v <= 10_000) return 0;
    const x = Math.trunc((v * (k === 3 ? 3 : 2)) / 100);
    return k === 4 ? x : Math.min(500, x);
  };
}

function rejectsZero(f: Fee): boolean {
  try {
    f(0);
    return false;
  } catch (e) {
    return e instanceof RangeError;
  }
}

function run(title: string, tests: Tests): void {
  const all = Object.entries(tests);
  for (const [name, ok] of all)
    if (!ok(fee(0))) throw new Error(name);
  console.log(title);
  const mutants = ["v < 0", "v < 10_000", "v * 3", "no Math.min"];
  let killed = 0;
  mutants.forEach((mutant, i) => {
    const killer = all.find(([, ok]) => !ok(fee(i + 1)));
    if (killer) killed++;
    const result = killer ? `KILLED by ${killer[0]}` : "SURVIVED";
    console.log(`  ${mutant}: ${result}`);
  });
  console.log(`  killed: ${killed}/4`);
}

const weak: Tests = {
  "R$ 50": (f) => f(5_000) === 0,
  "R$ 200": (f) => f(20_000) === 400,
};
const strong: Tests = {
  ...weak,
  "R$ 100.00": (f) => f(10_000) === 0,
  cap: (f) => f(100_000) === 500,
  zero: rejectsZero,
};
run("weak suite", weak);
run("strong suite", strong);
```

```output
weak suite
  v < 0: SURVIVED
  v < 10_000: SURVIVED
  v * 3: KILLED by R$ 200
  no Math.min: SURVIVED
  killed: 1/4
strong suite
  v < 0: KILLED by zero
  v < 10_000: KILLED by R$ 100.00
  v * 3: KILLED by R$ 200
  no Math.min: KILLED by cap
  killed: 4/4
```

```notes
7 = "Boundary mutant: `v < 0` lets zero through. Only a test with the exact zero kills it."
9 = "`v` is the price in cents: the fee is 2% of it."
26 = "Precondition of any mutation run: the tests pass on the original code. StrykerJS also starts with a test run on the unmutated code."
28 = "These four are written by hand. StrykerJS creates them itself: `mutate` picks the files, and `thresholds.break` fails the run below that score."
```

```cpp name=mutation.cpp
#include <algorithm>
#include <functional>
#include <print>
#include <stdexcept>
#include <string>
#include <vector>

using Fee = std::function<long(long)>;

struct TestCase {
    std::string name;
    std::function<bool(const Fee&)> ok;
};

const std::string M[] = {"v < 0", "v < 10'000", "v * 3", "no std::min"};

// k = 0 is the original; 1 to 4 change a single spot
Fee fee(int k) {
    return [k](long v) {
        if (k == 1 ? v < 0 : v <= 0)
            throw std::invalid_argument("amount");
        if (k == 2 ? v < 10'000 : v <= 10'000)
            return 0L;
        long x = v * (k == 3 ? 3 : 2) / 100;
        return k == 4 ? x : std::min(500L, x);
    };
}

bool throws_error(const Fee& t) {
    try {
        t(0);
        return false;
    } catch (const std::invalid_argument&) {
        return true;
    }
}

void run(const std::string& name, const std::vector<TestCase>& ts) {
    for (const auto& t : ts)
        if (!t.ok(fee(0)))
            throw std::logic_error(t.name);
    int killed = 0;
    std::println("{}", name);
    for (int k = 1; k <= 4; k++) {
        auto m = fee(k);
        auto killer = std::ranges::find_if(ts, [&](const auto& t) { return !t.ok(m); });
        if (killer != ts.end()) {
            killed++;
            std::println("  {}: KILLED by {}", M[k - 1], killer->name);
        } else {
            std::println("  {}: SURVIVED", M[k - 1]);
        }
    }
    std::println("  killed: {}/4", killed);
}

int main() {
    std::vector<TestCase> weak{{"R$ 50", [](const Fee& t) { return t(5'000) == 0; }},
                               {"R$ 200", [](const Fee& t) { return t(20'000) == 400; }}};
    auto strong = weak;
    strong.push_back({"R$ 100.00", [](const Fee& t) { return t(10'000) == 0; }});
    strong.push_back({"cap", [](const Fee& t) { return t(100'000) == 500; }});
    strong.push_back({"zero", throws_error});
    run("weak suite", weak);
    run("strong suite", strong);
}
```

```output
weak suite
  v < 0: SURVIVED
  v < 10'000: SURVIVED
  v * 3: KILLED by R$ 200
  no std::min: SURVIVED
  killed: 1/4
strong suite
  v < 0: KILLED by zero
  v < 10'000: KILLED by R$ 100.00
  v * 3: KILLED by R$ 200
  no std::min: KILLED by cap
  killed: 4/4
```

```notes
20 = "Boundary mutant: `v < 0` lets zero through. Only a test with the exact zero kills it."
40 = "Precondition of mutation testing: all tests pass on the original code. If one fails, there is nothing to compare."
```

```panel
kind = "text"
title = "The code under test"
lines = [
  "Fee in cents. Up to R$ 100.00 is exempt; above that, 2% with a cap of R$ 5; a value ≤ 0 is invalid.",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

# Mutation in CI, coverage as a floor

- Coverage as a target becomes tests without asserts. As a floor, it works: an uncovered line is surely untested.
- Mutation (PIT, mutmut) is expensive: it runs on the critical domain and incrementally, only on what changed.
- A mutation score threshold on that package fails the build in CI.

## ideia.md

```md
# Coverage is a floor, mutation is a measure
- Coverage as a target ("90% or the build fails") becomes tests without asserts. As a floor, it works: an uncovered line is surely untested.
- Mutation is expensive: run it on the critical domain (fees, payments), not on controllers and configuration.
- Run it incrementally: in PIT, only the classes in the PR; mutmut redoes only the functions that changed.
- A score threshold fails the build in **CI** (Continuous Integration).
```

```notes
2 = "Goodhart's law: when a measure becomes a target, it stops being a good measure."
```

```panel
kind = "table"
title = "PIT in the pom, mutmut in pyproject"
caption = "`mvn test-compile org.pitest:pitest-maven:mutationCoverage` or `mutmut run`"
header = ["Parameter", "Value", "Effect"]
rows = [
  ["`targetClasses`", "`com.example.payments.fees.*`", "the domain only"],
  ["`mutationThreshold`", "`80`", "the build fails below it"],
  ["`withHistory`", "`true`", "reuses the previous result and redoes only what changed"],
  ["`source_paths` (mutmut)", "`[\"src/payments/\"]`", "the domain only"],
  ["`mutmut export-cicd-stats`", "JSON", "CI reads it and fails: there is no threshold option"],
]
```

## incidente-pit.log

{{quiz:c4-incident-1}}

# Going deeper: what the interviewer digs into

- A stateful test generates command sequences, checks the invariant after each one and shrinks the sequence.
- A property that fails in CI and passes on rerun is not flaky: it is a rare input. I reproduce it by the seed, fix it and pin the case. Never @Disabled.
- An equivalent mutant never dies; that is why the threshold is 80%, not 100%.

## estado.md

```md
# State and mutants that don't die
- **Stateful test**: generate random sequences of commands (authorize, capture, reverse) and check the invariant after each one.
- Shrinking reduces the sequence to the smallest one that still breaks.
- **Equivalent mutant**: changes the code without changing the behavior, like `i < n` becoming `i != n` in a loop from 0 to n ≥ 0, in steps of 1. It never dies.
- You don't write a test for it. That is why the threshold is 80%.
- A property does not retire an example: examples pin the known business cases, and properties cover all the other inputs.
```

```notes
2 = "These generate and shrink the sequences: `ActionChain` in jqwik, `RuleBasedStateMachine` in Hypothesis."
```

## Sequences.java

```java
import java.util.*;

public class Sequences {
    record Cmd(char op, int v) {
        public String toString() { return op + "" + v; }
    }

    static boolean fails(List<Cmd> seq) {
        int auth = 0, capt = 0, rev = 0;
        for (var c : seq) {
            switch (c.op()) {
                case 'A' -> auth += c.v();
                case 'C' -> {
                    if (capt + c.v() <= auth) capt += c.v();
                }
                default -> {
                    // bug: should compare with capt
                    if (rev + c.v() <= auth) rev += c.v();
                }
            }
            if (rev > capt) return true; // invariant
        }
        return false;
    }

    static List<Cmd> shrink(List<Cmd> s) {
        for (boolean m = true; m; ) {
            m = false;
            for (int i = 0; i < s.size() && !m; i++) {
                var t = new ArrayList<>(s);
                var c = t.remove(i);
                if (fails(t)) { s = t; m = true; }
                else if (c.v() > 1) {
                    t.add(i, new Cmd(c.op(), c.v() / 2));
                    if (fails(t)) { s = t; m = true; }
                }
            }
        }
        return s;
    }

    public static void main(String[] a) {
        var r = new Random(11);
        for (int n = 1; n <= 1000; n++) {
            var s = new ArrayList<Cmd>();
            int size = 2 + r.nextInt(7);
            for (int i = 0; i < size; i++)
                s.add(new Cmd("ACR".charAt(r.nextInt(3)),
                    1 + r.nextInt(200)));
            if (!fails(s)) continue;
            System.out.println("failed on " + n
                + ": " + s);
            System.out.println("shrunk: "
                + shrink(s));
            return;
        }
    }
}
```

```output
failed on 2: [A108, R95, A10, C119, R92]
shrunk: [A1, R1]
```

```notes
18 = "The bug: the reversal checks against the authorized amount, not the captured one. Reversing without capturing passes."
27 = "Tries removing each command, or halving the value, and keeps whichever still fails."
```

```kotlin name=sequences.kt
import java.util.Random

data class Cmd(val op: Char, val v: Int) {
    override fun toString() = "$op$v"
}

fun fails(seq: List<Cmd>): Boolean {
    var auth = 0
    var capt = 0
    var rev = 0
    for ((op, v) in seq) {
        when (op) {
            'A' -> auth += v
            'C' -> if (capt + v <= auth) capt += v
            // bug: should compare with capt
            else -> if (rev + v <= auth) rev += v
        }
        if (rev > capt) return true // invariant
    }
    return false
}

fun shrink(start: List<Cmd>): List<Cmd> {
    var s = start
    var changed = true
    while (changed) {
        changed = false
        var i = 0
        while (i < s.size && !changed) {
            val t = s.toMutableList()
            val c = t.removeAt(i)
            if (fails(t)) { s = t; changed = true }
            else if (c.v > 1) {
                t.add(i, c.copy(v = c.v / 2))
                if (fails(t)) { s = t; changed = true }
            }
            i++
        }
    }
    return s
}

fun main() {
    val r = Random(11)
    for (n in 1..1000) {
        val s = List(2 + r.nextInt(7)) {
            Cmd("ACR"[r.nextInt(3)], 1 + r.nextInt(200))
        }
        if (!fails(s)) continue
        println("failed on $n: $s")
        println("shrunk: ${shrink(s)}")
        return
    }
}
```

```output
failed on 2: [A108, R95, A10, C119, R92]
shrunk: [A1, R1]
```

```notes
15 = "The bug: the reversal checks against the authorized amount, not the captured one. Reversing without capturing passes."
31 = "Tries removing each command, or halving the value, and keeps whichever still fails."
```

```python name=sequences.py
import random

type Cmd = tuple[str, int]  # (operation, amount)


def fails(seq: list[Cmd]) -> bool:
    auth = capt = rev = 0
    for op, v in seq:
        match op:
            case "A":
                auth += v
            case "C":
                if capt + v <= auth:
                    capt += v
            case "R":
                # bug: should compare with capt
                if rev + v <= auth:
                    rev += v
        if rev > capt:  # invariant
            return True
    return False


def smaller(seq: list[Cmd]):
    for i, (op, v) in enumerate(seq):
        yield seq[:i] + seq[i + 1:]
        if v > 1:
            yield seq[:i] + [(op, v // 2)] + seq[i + 1:]


def shrink(seq: list[Cmd]) -> list[Cmd]:
    while True:
        shorter = next(filter(fails, smaller(seq)), None)
        if shorter is None:
            return seq
        seq = shorter


def show(seq: list[Cmd]) -> str:
    return " ".join(f"{op}{v}" for op, v in seq)


rnd = random.Random(11)
for n in range(1, 1001):
    seq = [(rnd.choice("ACR"), rnd.randint(1, 200))
           for _ in range(rnd.randint(2, 8))]
    if fails(seq):
        print(f"failed on {n}: {show(seq)}")
        print("shrunk:", show(shrink(seq)))
        break
```

```output
failed on 2: R48 A115 C37 A138 R163 A153 C116
shrunk: A1 R1
```

```notes
16 = "The bug: the reversal checks against the authorized amount, not the captured one. Reversing without capturing passes."
24 = "Candidates: the sequence without one command, or with one amount halved."
```

```go name=sequences.go
package main

import (
	"fmt"
	"math/rand/v2"
	"slices"
	"strings"
)

type Cmd struct {
	op byte
	v  int
}

func fails(seq []Cmd) bool {
	auth, capt, rev := 0, 0, 0
	for _, c := range seq {
		switch c.op {
		case 'A':
			auth += c.v
		case 'C':
			if capt+c.v <= auth {
				capt += c.v
			}
		default:
			// bug: should compare with capt
			if rev+c.v <= auth {
				rev += c.v
			}
		}
		if rev > capt { // invariant
			return true
		}
	}
	return false
}

func shrink(s []Cmd) []Cmd {
	for changed := true; changed; {
		changed = false
		for i := 0; i < len(s) && !changed; i++ {
			c := s[i]
			t := slices.Delete(slices.Clone(s), i, i+1)
			if fails(t) {
				s, changed = t, true
			} else if c.v > 1 {
				t = slices.Insert(t, i, Cmd{c.op, c.v / 2})
				if fails(t) {
					s, changed = t, true
				}
			}
		}
	}
	return s
}

func show(seq []Cmd) string {
	var parts []string
	for _, c := range seq {
		parts = append(parts, fmt.Sprintf("%c%d", c.op, c.v))
	}
	return strings.Join(parts, " ")
}

func main() {
	rnd := rand.New(rand.NewPCG(11, 0))
	for n := 1; n <= 1000; n++ {
		s := make([]Cmd, 2+rnd.IntN(7))
		for i := range s {
			s[i] = Cmd{"ACR"[rnd.IntN(3)], 1 + rnd.IntN(200)}
		}
		if !fails(s) {
			continue
		}
		fmt.Printf("failed on %d: %s\n", n, show(s))
		fmt.Println("shrunk:", show(shrink(s)))
		return
	}
}
```

```output
failed on 2: A15 A147 R122 R198
shrunk: A1 R1
```

```notes
26 = "The bug: the reversal checks against the authorized amount, not the captured one. Reversing without capturing passes."
43 = "Candidates: the sequence without one command, or with one amount halved."
```

```typescript name=sequences.ts
type Cmd = { op: "A" | "C" | "R"; v: number };

function fails(seq: Cmd[]): boolean {
  let auth = 0;
  let capt = 0;
  let rev = 0;
  for (const { op, v } of seq) {
    if (op === "A") auth += v;
    else if (op === "C") {
      if (capt + v <= auth) capt += v;
    } else {
      // bug: should compare with capt
      if (rev + v <= auth) rev += v;
    }
    if (rev > capt) return true; // invariant
  }
  return false;
}

function* smaller(seq: Cmd[]): Generator<Cmd[]> {
  for (const [i, { op, v }] of seq.entries()) {
    yield seq.toSpliced(i, 1);
    if (v > 1) yield seq.with(i, { op, v: Math.floor(v / 2) });
  }
}

function shrink(seq: Cmd[]): Cmd[] {
  for (;;) {
    const next = smaller(seq).find(fails);
    if (!next) return seq;
    seq = next;
  }
}

function show(seq: Cmd[]): string {
  return seq.map(({ op, v }) => `${op}${v}`).join(" ");
}

// Math.random takes no seed: a tiny generator that does
function seeded(seed: number): (limit: number) => number {
  let state = seed;
  return (limit) => {
    state = (state * 48271) % 2147483647;
    return state % limit;
  };
}

function main(): void {
  const draw = seeded(11);
  const ops = ["A", "C", "R"] as const;
  for (let n = 1; n <= 1000; n++) {
    const seq: Cmd[] = Array.from({ length: 2 + draw(7) }, () => ({
      op: ops[draw(3)]!,
      v: 1 + draw(200),
    }));
    if (!fails(seq)) continue;
    console.log(`failed on ${n}: ${show(seq)}`);
    console.log(`shrunk: ${show(shrink(seq))}`);
    return;
  }
}

main();
```

```output
failed on 1: A65 R182 R137 A108 R82
shrunk: A1 R1
```

```notes
13 = "The bug: the reversal checks against the authorized amount, not the captured one. Reversing without capturing passes."
29 = "Candidates: the sequence without one command, or with one amount halved. The first that still fails is kept."
```

```cpp name=sequences.cpp
#include <print>
#include <random>
#include <string>
#include <vector>

struct Cmd {
    char op;
    int v;
};

bool fails(const std::vector<Cmd>& seq) {
    int auth = 0, capt = 0, rev = 0;
    for (const Cmd& c : seq) {
        switch (c.op) {
        case 'A':
            auth += c.v;
            break;
        case 'C':
            if (capt + c.v <= auth)
                capt += c.v;
            break;
        default:
            // bug: should compare with capt
            if (rev + c.v <= auth)
                rev += c.v;
        }
        if (rev > capt)
            return true; // invariant
    }
    return false;
}

std::vector<Cmd> shrink(std::vector<Cmd> s) {
    for (bool m = true; m;) {
        m = false;
        for (std::size_t i = 0; i < s.size() && !m; i++) {
            auto t = s;
            Cmd c = t[i];
            t.erase(t.begin() + i);
            if (fails(t)) {
                s = t;
                m = true;
            } else if (c.v > 1) {
                t.insert(t.begin() + i, Cmd{c.op, c.v / 2});
                if (fails(t)) {
                    s = t;
                    m = true;
                }
            }
        }
    }
    return s;
}

std::vector<std::string> text(const std::vector<Cmd>& s) {
    std::vector<std::string> out;
    for (const Cmd& c : s)
        out.push_back(c.op + std::to_string(c.v));
    return out;
}

int main() {
    std::mt19937 r(11);
    std::uniform_int_distribution<int> sizes(2, 8), ops(0, 2), values(1, 200);
    for (int n = 1; n <= 1000; n++) {
        std::vector<Cmd> s(sizes(r));
        for (Cmd& c : s) {
            c.op = "ACR"[ops(r)];
            c.v = values(r);
        }
        if (!fails(s))
            continue;
        std::println("failed on {}: {::}", n, text(s));
        std::println("shrunk: {::}", text(shrink(s)));
        return 0;
    }
}
```

```output
failed on 3: [A126, A35, A130, R38, C82, A146, R172]
shrunk: [A1, R1]
```

```notes
24 = "The bug: the reversal checks against the authorized amount, not the captured one. Reversing without capturing passes."
39 = "Tries removing each command, or halving the value, and keeps whichever still fails."
```

```panel
kind = "text"
title = "How to read the sequence"
lines = [
  "`A108` authorizes 108, `C` captures and `R` reverses. The invariant: the reversed amount never exceeds the captured one.",
]
```

## incidente-semente.log

{{quiz:c5-incident-1}}
