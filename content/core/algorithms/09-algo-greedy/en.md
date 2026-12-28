+++
title = "Greedy algorithms and NP-complete problems"
npc = "Pantry Keeper Bocarra"
hello = [
  "At the tower's supper I always grab the biggest slice. No thinking.",
  "Sometimes I get the whole banquet right. Sometimes not. Find out when.",
]
after = "Don't trust a greedy without proof. One counterexample knocks it down."

[techniques.earliest-finish]
name = "Earliest finish"
desc = "To fit the most meetings into one room, sort by end time and take the next one that doesn't clash."

[techniques.counterexample]
name = "Small counterexample"
desc = "One small case knocks down a greedy: coins 1, 3 and 4 with change of 6 give 4+1+1, but 3+3 is enough."

[techniques.approximate]
name = "Approximate, not perfect"
desc = "On an NP-complete problem, use a fast heuristic and measure the distance from the optimum, instead of trying everything."
+++

# Take the best now

- A greedy picks, at each step, what looks best at that moment and never goes back; that is why it is fast.
- With Brazilian real coins, greedy change gives the minimum; with 1, 3 and 4 it gives 4+1+1 for 6, and 3+3 was enough.
- A small counterexample knocks down a greedy; when it fails, the safe answer is DP, in O(amount × coins).

## ideia.md

```md
# Take the best now
**Greedy**: at each step, the choice that looks best right now. It never goes back.
It is the cashier giving change: always the largest coin that fits in what is left.
That is why it is fast: one pass, without trying combinations.
With Brazilian real coins, it gets it right. With coins of 1, 3 and 4, it gets change of 6 wrong.
"Looks right" is not proof. **One small counterexample knocks down a greedy.**
```

```notes
2 = "In short: it picks the **local optimum** (the best for this step) hoping to reach the **global optimum** (the best answer of all)."
```

```panel
kind = "table"
title = "Same rule, two results"
header = ["Coins", "Change", "Greedy", "Minimum"]
rows = [
  ["Real", "90", "50+25+10+5", "4 coins: right"],
  ["1, 3 and 4", "6", "4+1+1", "3+3: wrong"],
]
```

## Change.java

```java
import java.util.*;

public class Change {
    static List<Integer> greedy(int v, int[] coins) {
        List<Integer> given = new ArrayList<>();
        for (int c : coins) // largest to smallest
            while (c <= v) { given.add(c); v -= c; }
        return given;
    }

    // answer key: fewest[v] = fewest coins for v
    static int minimum(int amount, int[] coins) {
        int[] fewest = new int[amount + 1];
        for (int v = 1; v <= amount; v++) {
            fewest[v] = Integer.MAX_VALUE;
            for (int c : coins)
                if (c <= v) fewest[v] = Math.min(
                    fewest[v], 1 + fewest[v - c]);
        }
        return fewest[amount];
    }

    static void test(int amount, int[] coins) {
        System.out.println("change " + amount
            + ": greedy " + greedy(amount, coins)
            + ", minimum " + minimum(amount, coins));
    }

    public static void main(String[] args) {
        test(90, new int[]{100, 50, 25, 10, 5, 1});
        test(6, new int[]{4, 3, 1});
    }
}
```

```output
change 90: greedy [50, 25, 10, 5], minimum 4
change 6: greedy [4, 1, 1], minimum 2
```

```notes
6 = "The coins must come from largest to smallest."
17 = "This is **DP** (Dynamic Programming): each amount uses smaller answers. O(amount × coins). Details in the next master."
31 = "The 4 coin looked great and left a remainder of 2, which only comes out as 1+1."
```

```rust name=change.rs
fn greedy(mut v: usize, coins: &[usize]) -> Vec<usize> {
    let mut given = Vec::new();
    for &m in coins { // largest to smallest
        while m <= v {
            given.push(m);
            v -= m;
        }
    }
    given
}

// answer key: fewest[v] = fewest coins for v
fn minimum(amount: usize, coins: &[usize]) -> usize {
    let mut fewest = vec![0; amount + 1];
    for v in 1..=amount {
        fewest[v] = usize::MAX;
        for &m in coins {
            if m <= v {
                fewest[v] = fewest[v].min(1 + fewest[v - m]);
            }
        }
    }
    fewest[amount]
}

fn test(amount: usize, coins: &[usize]) {
    println!(
        "change {}: greedy {:?}, minimum {}",
        amount,
        greedy(amount, coins),
        minimum(amount, coins)
    );
}

fn main() {
    test(90, &[100, 50, 25, 10, 5, 1]);
    test(6, &[4, 3, 1]);
}
```

```output
change 90: greedy [50, 25, 10, 5], minimum 4
change 6: greedy [4, 1, 1], minimum 2
```

```notes
3 = "The coins must come from largest to smallest."
19 = "This is **DP** (Dynamic Programming): each amount uses smaller answers. O(amount × coins). Details in the next master."
37 = "The 4 coin looked great and left a remainder of 2, which only comes out as 1+1."
```

```python name=change.py
def greedy(amount, coins):
    given = []
    for coin in coins:  # largest to smallest
        count, amount = divmod(amount, coin)
        given += [coin] * count
    return given


# answer key: fewest[v] = fewest coins for v
def minimum(amount, coins):
    fewest = [0]
    for v in range(1, amount + 1):
        fewest.append(1 + min(fewest[v - c] for c in coins if c <= v))
    return fewest[amount]


for amount, coins in [(90, [100, 50, 25, 10, 5, 1]), (6, [4, 3, 1])]:
    print(f"change {amount}: greedy {greedy(amount, coins)}, "
          f"minimum {minimum(amount, coins)}")
```

```output
change 90: greedy [50, 25, 10, 5], minimum 4
change 6: greedy [4, 1, 1], minimum 2
```

```notes
3 = "The coins must come from largest to smallest; `divmod` takes all of one coin at once."
13 = "This is **DP** (Dynamic Programming): each amount uses smaller answers. O(amount × coins). Details in the next master."
17 = "The 4 coin looked great and left a remainder of 2, which only comes out as 1+1."
```

```go name=change.go
package main

import (
	"fmt"
	"math"
)

func greedy(v int, coins []int) []int {
	var given []int
	for _, c := range coins { // largest to smallest
		for v >= c {
			given = append(given, c)
			v -= c
		}
	}
	return given
}

// answer key: fewest[v] = fewest coins for v
func minimum(amount int, coins []int) int {
	fewest := make([]int, amount+1)
	for v := 1; v <= amount; v++ {
		fewest[v] = math.MaxInt
		for _, c := range coins {
			if c <= v {
				fewest[v] = min(fewest[v], 1+fewest[v-c])
			}
		}
	}
	return fewest[amount]
}

func test(amount int, coins []int) {
	fmt.Printf("change %d: greedy %v, minimum %d\n",
		amount, greedy(amount, coins), minimum(amount, coins))
}

func main() {
	test(90, []int{100, 50, 25, 10, 5, 1})
	test(6, []int{4, 3, 1})
}
```

```output
change 90: greedy [50 25 10 5], minimum 4
change 6: greedy [4 1 1], minimum 2
```

```notes
10 = "The coins must come from largest to smallest."
22 = "This is **DP** (Dynamic Programming): each amount uses smaller answers. O(amount × coins). Details in the next master."
40 = "The 4 coin looked great and left a remainder of 2, which only comes out as 1+1."
```

```typescript name=change.ts
function greedy(amount: number, coins: number[]): number[] {
  let left = amount;
  return coins.flatMap((coin) => { // largest to smallest
    const count = Math.floor(left / coin);
    left %= coin;
    return Array<number>(count).fill(coin);
  });
}

// answer key: fewest[v] = fewest coins for v
function minimum(amount: number, coins: number[]): number {
  const fewest = [0];
  for (let v = 1; v <= amount; v++) {
    const fit = coins.filter((c) => c <= v);
    fewest.push(1 + Math.min(...fit.map((c) => fewest[v - c]!)));
  }
  return fewest[amount]!;
}

function test(amount: number, coins: number[]): void {
  const given = greedy(amount, coins).join("+");
  console.log(
    `change ${amount}: greedy ${given}, minimum ${minimum(amount, coins)}`,
  );
}

test(90, [100, 50, 25, 10, 5, 1]);
test(6, [4, 3, 1]);
```

```output
change 90: greedy 50+25+10+5, minimum 4
change 6: greedy 4+1+1, minimum 2
```

```notes
3 = "The coins must come from largest to smallest; each goes in at once, as many as fit."
13 = "This is **DP** (Dynamic Programming): each amount uses smaller answers. O(amount × coins). Details in the next master."
28 = "The 4 coin looked great and left a remainder of 2, which only comes out as 1+1."
```

```kotlin name=change.kt
fun greedy(amount: Int, coins: List<Int>): List<Int> {
    var left = amount
    return buildList {
        for (coin in coins) // largest to smallest
            while (coin <= left) {
                add(coin)
                left -= coin
            }
    }
}

// answer key: fewest[v] = fewest coins for v
fun minimum(amount: Int, coins: List<Int>): Int {
    val fewest = IntArray(amount + 1)
    for (v in 1..amount) {
        val fit = coins.filter { it <= v }
        fewest[v] = 1 + fit.minOf { fewest[v - it] }
    }
    return fewest[amount]
}

fun test(amount: Int, coins: List<Int>) {
    println("change $amount: greedy ${greedy(amount, coins)}, " +
        "minimum ${minimum(amount, coins)}")
}

fun main() {
    test(90, listOf(100, 50, 25, 10, 5, 1))
    test(6, listOf(4, 3, 1))
}
```

```output
change 90: greedy [50, 25, 10, 5], minimum 4
change 6: greedy [4, 1, 1], minimum 2
```

```notes
4 = "The coins must come from largest to smallest."
14 = "This is **DP** (Dynamic Programming): each amount uses smaller answers. O(amount × coins). Details in the next master."
29 = "The 4 coin looked great and left a remainder of 2, which only comes out as 1+1."
```

```ruby name=change.rb
def greedy(amount, coins)
  coins.flat_map do |coin| # largest to smallest
    count, amount = amount.divmod(coin)
    [coin] * count
  end
end

# answer key: fewest[v] = fewest coins for v
def minimum(amount, coins)
  fewest = [0]
  (1..amount).each do |v|
    fit = coins.filter { it <= v }
    fewest << (1 + fit.map { fewest[v - it] }.min)
  end
  fewest[amount]
end

[[90, [100, 50, 25, 10, 5, 1]], [6, [4, 3, 1]]].each do |amount, coins|
  given = greedy(amount, coins).join("+")
  puts "change #{amount}: greedy #{given}, minimum #{minimum(amount, coins)}"
end
```

```output
change 90: greedy 50+25+10+5, minimum 4
change 6: greedy 4+1+1, minimum 2
```

```notes
3 = "The coins must come from largest to smallest; `divmod` takes all of one coin at once."
13 = "This is **DP** (Dynamic Programming): each amount uses smaller answers. O(amount × coins). Details in the next master."
18 = "The 4 coin looked great and left a remainder of 2, which only comes out as 1+1."
```

```cpp name=change.cpp
#include <algorithm>
#include <limits>
#include <print>
#include <vector>

std::vector<int> greedy(int v, const std::vector<int>& coins) {
    std::vector<int> given;
    for (int c : coins) { // largest to smallest
        while (c <= v) {
            given.push_back(c);
            v -= c;
        }
    }
    return given;
}

// answer key: fewest[v] = fewest coins for v
int minimum(int amount, const std::vector<int>& coins) {
    std::vector<int> fewest(amount + 1, 0);
    for (int v = 1; v <= amount; ++v) {
        fewest[v] = std::numeric_limits<int>::max();
        for (int c : coins) {
            if (c <= v) {
                fewest[v] = std::min(fewest[v], 1 + fewest[v - c]);
            }
        }
    }
    return fewest[amount];
}

void test(int amount, const std::vector<int>& coins) {
    std::println("change {}: greedy {}, minimum {}", amount, greedy(amount, coins),
                 minimum(amount, coins));
}

int main() {
    test(90, {100, 50, 25, 10, 5, 1});
    test(6, {4, 3, 1});
}
```

```output
change 90: greedy [50, 25, 10, 5], minimum 4
change 6: greedy [4, 1, 1], minimum 2
```

```notes
8 = "The coins must come from largest to smallest."
24 = "This is **DP** (Dynamic Programming): each amount uses smaller answers. O(amount × coins). Details in the next master."
38 = "The 4 coin looked great and left a remainder of 2, which only comes out as 1+1."
```

# The right rule and the proof

- To fit the most meetings into one room, I sort by end time and take the next one that starts when the room is already free: O(n log n), because of the sort.
- By start or by length, the same greedy fails: the long talk from 8:00 to 13:00 and the short meeting that clashes with two classes are the counterexamples.
- I prove it with the exchange argument: in an optimal schedule, I swap the 1st meeting for the one that ends earliest without creating a clash, and repeat for the rest.

## ideia.md

```md
# Earliest finish
Problem: the most meetings in a room that holds only one at a time.
Rule: sort by **end time** and take the next one that starts with the room free. Whoever ends first frees the room as soon as possible.
**Greedy-choice property**: the choice made now always fits in some optimal answer.
**Exchange argument**: X ends first; Y is the 1st of an optimal schedule. Swap Y for X.
The schedule stays clash-free and the same size. Repeat for what is left after X.
```

```notes
5 = "X ends before or together with Y, so it doesn't clash with anything that came after Y."
```

```panel
kind = "table"
title = "Other greedy rules"
header = ["Rule", "Counterexample"]
rows = [
  ["starts earliest", "talk from 8:00 to 13:00: books 1 class instead of 4"],
  ["shortest", "meeting from 10:30 to 11:30 clashes with 2 classes: books 2 instead of 3"],
  ["ends earliest", "none: always optimal"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## Schedule.java

```java
import java.util.*;

public class Schedule {
    record Lesson(String name, int start, int end) {}

    static int schedule(List<Lesson> lessons,
            Comparator<Lesson> rule) {
        var order = new ArrayList<>(lessons);
        order.sort(rule);
        int freeFrom = 0, n = 0;
        for (Lesson a : order)
            if (a.start() >= freeFrom) {
                n++;
                freeFrom = a.end();
            }
        return n;
    }

    static void test(String name,
            List<Lesson> lessons) {
        int byEnd = schedule(lessons,
            Comparator.comparingInt(Lesson::end));
        int byStart = schedule(lessons,
            Comparator.comparingInt(Lesson::start));
        int shortest = schedule(lessons,
            Comparator.comparingInt(
                a -> a.end() - a.start()));
        System.out.println(name + ": end " + byEnd
            + ", start " + byStart + ", shortest " + shortest);
    }

    // minutes since midnight: 8:00 = 480, 8:30 = 510
    public static void main(String[] args) {
        test("Trap 1", List.of(
            new Lesson("Talk", 480, 780),
            new Lesson("Chemistry", 510, 570),
            new Lesson("Physics", 570, 630),
            new Lesson("History", 630, 690),
            new Lesson("Geography", 690, 750)));
        test("Trap 2", List.of(
            new Lesson("Biology", 480, 660),
            new Lesson("Meeting", 630, 690),
            new Lesson("Philosophy", 660, 840),
            new Lesson("Writing", 840, 900)));
    }
}
```

```output
Trap 1: end 4, start 1, shortest 4
Trap 2: end 3, start 3, shortest 2
```

```notes
12 = "Classes that only touch (one ends at 10:00, the other starts at 10:00) don't clash."
21 = "The sort dominates: O(n log n). The loop after it is O(n)."
```

```rust name=schedule.rs
struct Lesson {
    #[allow(dead_code)] // the name only documents
    name: &'static str,
    start: u32,
    end: u32,
}

fn lesson(name: &'static str, start: u32, end: u32) -> Lesson {
    Lesson { name, start, end }
}

fn schedule(lessons: &[Lesson], rule: impl Fn(&Lesson) -> u32) -> usize {
    let mut order: Vec<&Lesson> = lessons.iter().collect();
    order.sort_by_key(|a| rule(a));
    let mut free_from = 0;
    let mut n = 0;
    for a in order {
        if a.start >= free_from {
            n += 1;
            free_from = a.end;
        }
    }
    n
}

fn test(name: &str, lessons: &[Lesson]) {
    let by_end = schedule(lessons, |a| a.end);
    let by_start = schedule(lessons, |a| a.start);
    let shortest = schedule(lessons, |a| a.end - a.start);
    println!("{}: end {}, start {}, shortest {}", name, by_end, by_start, shortest);
}

// minutes since midnight: 8:00 = 480, 8:30 = 510
fn main() {
    test("Trap 1", &[
        lesson("Talk", 480, 780),
        lesson("Chemistry", 510, 570),
        lesson("Physics", 570, 630),
        lesson("History", 630, 690),
        lesson("Geography", 690, 750),
    ]);
    test("Trap 2", &[
        lesson("Biology", 480, 660),
        lesson("Meeting", 630, 690),
        lesson("Philosophy", 660, 840),
        lesson("Writing", 840, 900),
    ]);
}
```

```output
Trap 1: end 4, start 1, shortest 4
Trap 2: end 3, start 3, shortest 2
```

```notes
14 = "The sort dominates: O(n log n). The loop after it is O(n)."
18 = "Classes that only touch (one ends at 10:00, the other starts at 10:00) don't clash."
```

```python name=schedule.py
from operator import itemgetter


def schedule(lessons, rule):
    free_from, booked = 0, 0
    for _, start, end in sorted(lessons, key=rule):
        if start >= free_from:
            booked += 1
            free_from = end
    return booked


def test(name, lessons):
    by_end = schedule(lessons, itemgetter(2))
    by_start = schedule(lessons, itemgetter(1))
    shortest = schedule(lessons, lambda a: a[2] - a[1])
    print(f"{name}: end {by_end}, start {by_start}, shortest {shortest}")


# (name, start, end), minutes since midnight: 8:00 = 480
test("Trap 1", [
    ("Talk", 480, 780), ("Chemistry", 510, 570), ("Physics", 570, 630),
    ("History", 630, 690), ("Geography", 690, 750),
])
test("Trap 2", [
    ("Biology", 480, 660), ("Meeting", 630, 690),
    ("Philosophy", 660, 840), ("Writing", 840, 900),
])
```

```output
Trap 1: end 4, start 1, shortest 4
Trap 2: end 3, start 3, shortest 2
```

```notes
6 = "The sort dominates: O(n log n). The loop after it is O(n)."
7 = "Classes that only touch (one ends at 10:00, the other starts at 10:00) don't clash."
```

```go name=schedule.go
package main

import (
	"cmp"
	"fmt"
	"slices"
)

type lesson struct {
	name  string
	start int
	end   int
}

func schedule(lessons []lesson, rule func(lesson) int) int {
	order := slices.Clone(lessons)
	slices.SortStableFunc(order, func(a, b lesson) int {
		return cmp.Compare(rule(a), rule(b))
	})
	freeFrom, n := 0, 0
	for _, a := range order {
		if a.start >= freeFrom {
			n++
			freeFrom = a.end
		}
	}
	return n
}

func test(name string, lessons []lesson) {
	byEnd := schedule(lessons, func(a lesson) int { return a.end })
	byStart := schedule(lessons, func(a lesson) int { return a.start })
	shortest := schedule(lessons, func(a lesson) int { return a.end - a.start })
	fmt.Printf("%s: end %d, start %d, shortest %d\n",
		name, byEnd, byStart, shortest)
}

// minutes since midnight: 8:00 = 480, 8:30 = 510
func main() {
	test("Trap 1", []lesson{
		{"Talk", 480, 780},
		{"Chemistry", 510, 570},
		{"Physics", 570, 630},
		{"History", 630, 690},
		{"Geography", 690, 750},
	})
	test("Trap 2", []lesson{
		{"Biology", 480, 660},
		{"Meeting", 630, 690},
		{"Philosophy", 660, 840},
		{"Writing", 840, 900},
	})
}
```

```output
Trap 1: end 4, start 1, shortest 4
Trap 2: end 3, start 3, shortest 2
```

```notes
17 = "The sort dominates: O(n log n) comparisons. The loop after it is O(n)."
22 = "Classes that only touch (one ends at 10:00, the other starts at 10:00) don't clash."
```

```typescript name=schedule.ts
type Lesson = { name: string; start: number; end: number };
type Rule = (lesson: Lesson) => number;

function schedule(lessons: Lesson[], rule: Rule): number {
  const order = lessons.toSorted((a, b) => rule(a) - rule(b));
  let freeFrom = 0;
  return order.filter(({ start, end }) => {
    if (start < freeFrom) return false;
    freeFrom = end;
    return true;
  }).length;
}

function test(title: string, lessons: Lesson[]): void {
  const byEnd = schedule(lessons, (a) => a.end);
  const byStart = schedule(lessons, (a) => a.start);
  const shortest = schedule(lessons, (a) => a.end - a.start);
  console.log(`${title}: end ${byEnd}, start ${byStart}, shortest ${shortest}`);
}

// minutes since midnight: 8:00 = 480, 8:30 = 510
test("Trap 1", [
  { name: "Talk", start: 480, end: 780 },
  { name: "Chemistry", start: 510, end: 570 },
  { name: "Physics", start: 570, end: 630 },
  { name: "History", start: 630, end: 690 },
  { name: "Geography", start: 690, end: 750 },
]);
test("Trap 2", [
  { name: "Biology", start: 480, end: 660 },
  { name: "Meeting", start: 630, end: 690 },
  { name: "Philosophy", start: 660, end: 840 },
  { name: "Writing", start: 840, end: 900 },
]);
```

```output
Trap 1: end 4, start 1, shortest 4
Trap 2: end 3, start 3, shortest 2
```

```notes
5 = "The sort dominates: O(n log n). The filter after it is O(n)."
8 = "Classes that only touch (one ends at 10:00, the other starts at 10:00) don't clash."
```

```kotlin name=schedule.kt
data class Lesson(val name: String, val start: Int, val end: Int)

fun schedule(lessons: List<Lesson>, rule: (Lesson) -> Int): Int {
    var freeFrom = 0
    var booked = 0
    for (lesson in lessons.sortedBy(rule))
        if (lesson.start >= freeFrom) {
            booked++
            freeFrom = lesson.end
        }
    return booked
}

fun test(name: String, lessons: List<Lesson>) {
    val byEnd = schedule(lessons, Lesson::end)
    val byStart = schedule(lessons, Lesson::start)
    val shortest = schedule(lessons) { it.end - it.start }
    println("$name: end $byEnd, start $byStart, shortest $shortest")
}

// minutes since midnight: 8:00 = 480, 8:30 = 510
fun main() {
    test("Trap 1", listOf(
        Lesson("Talk", 480, 780),
        Lesson("Chemistry", 510, 570),
        Lesson("Physics", 570, 630),
        Lesson("History", 630, 690),
        Lesson("Geography", 690, 750)))
    test("Trap 2", listOf(
        Lesson("Biology", 480, 660),
        Lesson("Meeting", 630, 690),
        Lesson("Philosophy", 660, 840),
        Lesson("Writing", 840, 900)))
}
```

```output
Trap 1: end 4, start 1, shortest 4
Trap 2: end 3, start 3, shortest 2
```

```notes
6 = "The sort dominates: O(n log n). The loop after it is O(n)."
7 = "Classes that only touch (one ends at 10:00, the other starts at 10:00) don't clash."
```

```ruby name=schedule.rb
Lesson = Data.define(:name, :start, :finish)

def schedule(lessons, &rule)
  order = lessons.sort_by.with_index { |lesson, i| [rule.call(lesson), i] }
  free_from = 0
  order.count do |lesson|
    fits = lesson.start >= free_from
    free_from = lesson.finish if fits
    fits
  end
end

def test(title, lessons)
  by_end = schedule(lessons, &:finish)
  by_start = schedule(lessons, &:start)
  shortest = schedule(lessons) { it.finish - it.start }
  puts "#{title}: end #{by_end}, start #{by_start}, shortest #{shortest}"
end

# minutes since midnight: 8:00 = 480, 8:30 = 510
trap1 = [
  Lesson.new("Talk", 480, 780),
  Lesson.new("Chemistry", 510, 570),
  Lesson.new("Physics", 570, 630),
  Lesson.new("History", 630, 690),
  Lesson.new("Geography", 690, 750)
]
test("Trap 1", trap1)
trap2 = [
  Lesson.new("Biology", 480, 660),
  Lesson.new("Meeting", 630, 690),
  Lesson.new("Philosophy", 660, 840),
  Lesson.new("Writing", 840, 900)
]
test("Trap 2", trap2)
```

```output
Trap 1: end 4, start 1, shortest 4
Trap 2: end 3, start 3, shortest 2
```

```notes
4 = "The sort dominates: O(n log n). The loop after it is O(n). The index `i` keeps ties in list order."
7 = "Classes that only touch (one ends at 10:00, the other starts at 10:00) don't clash."
```

```cpp name=schedule.cpp
#include <algorithm>
#include <print>
#include <string>
#include <vector>

struct Lesson {
    std::string name;
    int start;
    int end;
};

int schedule(std::vector<Lesson> lessons, auto key) {
    std::ranges::stable_sort(lessons, {}, key); // sorts the copy
    int free_from = 0, n = 0;
    for (const Lesson& a : lessons) {
        if (a.start >= free_from) {
            ++n;
            free_from = a.end;
        }
    }
    return n;
}

void test(const std::string& name, const std::vector<Lesson>& lessons) {
    int by_end = schedule(lessons, &Lesson::end);
    int by_start = schedule(lessons, &Lesson::start);
    int shortest = schedule(lessons, [](const Lesson& a) { return a.end - a.start; });
    std::println("{}: end {}, start {}, shortest {}", name, by_end, by_start, shortest);
}

// minutes since midnight: 8:00 = 480, 8:30 = 510
int main() {
    test("Trap 1", {{"Talk", 480, 780},
                    {"Chemistry", 510, 570},
                    {"Physics", 570, 630},
                    {"History", 630, 690},
                    {"Geography", 690, 750}});
    test("Trap 2", {{"Biology", 480, 660},
                    {"Meeting", 630, 690},
                    {"Philosophy", 660, 840},
                    {"Writing", 840, 900}});
}
```

```output
Trap 1: end 4, start 1, shortest 4
Trap 2: end 3, start 3, shortest 2
```

```notes
13 = "The sort dominates: O(n log n). The loop after it is O(n)."
16 = "Classes that only touch (one ends at 10:00, the other starts at 10:00) don't clash."
```

```panel
kind = "text"
title = "Another problem"
lines = [
  "The **minimum number of rooms** for all the meetings needs a heap of end times: it is on the monotonic stack and intervals page.",
]
```

# Problems with no shortcut

- Trying every group costs 2ⁿ and every order costs n!: 30 items already give more than 1 billion groups.
- NP-complete means nobody knows an exact polynomial algorithm, and a fast one for one would solve all.
- If the problem becomes set cover or the traveling salesman, I don't promise the optimum: I use a heuristic, a guaranteed approximation or a time-limited solver, and agree on "good enough" with whoever asked.

## ideia.md

```md
# Problems with no shortcut
Every group: each extra item **doubles** the count, 2ⁿ. Every order: **n!**.
**Polynomial** (n, n², n³) runs. **Exponential** (2ⁿ, n!) explodes as the input grows.
**NP** (Nondeterministic Polynomial)**-complete**: nobody knows an exact polynomial algorithm. They rewrite into one another: a fast one would give them all.
Signs: "every combination of a set" or "the best order of a sequence".
Disguises: smallest group that covers everything = radio stations. Shortest route through several stops = traveling salesman.
```

```notes
4 = "NP is the class whose answer is quick to check. The interviewer wants no more theory than that."
6 = "Dijkstra finds the path from A to B fast. Going through several stops is already the salesman."
```

```panel
kind = "bars"
title = "Groups (2ⁿ) against the greedy (n²)"
caption = "The greedy grows as n²: the green bars don't even show."
items = [
  { label = "2ⁿ, n = 10", value = 1024.0, color = "erro", text = "≈ 1 thousand" },
  { label = "2ⁿ, n = 20", value = 1048576.0, color = "erro", text = "≈ 1 million" },
  { label = "2ⁿ, n = 30", value = 1073741824.0, color = "erro", text = "≈ 1 billion" },
  { label = "n², n = 10", value = 100.0, color = "ok", text = "100" },
  { label = "n², n = 20", value = 400.0, color = "ok", text = "400" },
  { label = "n², n = 30", value = 900.0, color = "ok", text = "900" },
]
```

```panel
kind = "table"
title = "The three ways out"
header = ["Way out", "What it guarantees"]
rows = [
  ["heuristic", "nothing; usually does well (e.g. nearest neighbor)"],
  ["approximation algorithm", "proof of \"at most X times worse than the optimum\""],
  ["exact solver with a limit", "the optimum on a small instance, or the best by the time limit"],
]
```

## incidente-combinacoes.log

{{quiz:c3-incident-1}}

# Deeper: what the interviewer digs into

- The Kubernetes scheduler is greedy: it picks the best node for each pod at that instant, and the optimal fit for all of them would be NP-hard bin packing, which is why the cluster fragments.
- Routes with 200 stops are vehicle routing, NP-hard: a greedy initial route (nearest neighbor), local search (2-opt) or a solver like OR-Tools with a time limit.
- Without the optimum, I measure against a lower bound from a relaxation: 1,050 km against 1,000 km is at most a 5% gap; to the business, I propose an acceptable gap and a time budget.

## incidente-pending.log

{{quiz:c4-incident-1}}

## rotas.md

```md
# 200 deliveries a day
Several vehicles, capacity and time windows: **vehicle routing**, the salesman with more rules.
Phase 1: **nearest neighbor**, O(n²). The result depends on the starting city.
Phase 2: **2-opt**: undo two legs and reconnect them, reversing the middle. It removes the crossings.
In production: an off-the-shelf solver with a time limit returns the best route so far.
Measure: a **lower bound** from a relaxation gives the **gap**. Also compare with the manual plan: distance, windows met, driver hours.
```

```notes
6 = "Relaxation: the same problem with some rule loosened. It is easy to solve and never worse than the real one."
```

```panel
kind = "list"
title = "A greedy that is optimal"
items = [
  "Rare, but it exists: gzip's Huffman codes always merge the two least frequent symbols, and there is a proof.",
]
```
