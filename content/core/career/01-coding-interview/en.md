+++
title = "Coding interview"
npc = "Priya Raman"
hello = [
  "First floor, coding room. Fresh marker, the whiteboard is yours.",
  "Rule one in my room: no code before your first question.",
]
after = "See? You got stuck and I still had plenty to write down. Next room."

[techniques.clarify-before-coding]
name = "Clarify before coding"
desc = "Ask about input size, sorting, duplicates and the empty case before any code."

[techniques.brute-force-baseline]
name = "Brute force as baseline"
desc = "Say the obvious solution and its Big-O, then optimize from there."

[techniques.say-the-invariant]
name = "Say the invariant"
desc = "One sentence true on every loop turn is your proof of correctness."
+++

# The 45-minute script

- The interviewer fills a signal sheet: understood, communicated, efficient, clean, tested. Silence leaves nothing to score.
- The order: clarify, small example, brute force with Big-O, bottleneck and pattern, ask to code, narrate, trace by hand, state time and space.
- Every clarifying question can change the algorithm.

## ideia.md

```md
# Ask before you prescribe
A good doctor asks before prescribing.
Order: clarify, small example, brute force with Big-O, bottleneck and pattern, "Can I go ahead and code this?", code aloud, trace by hand, time and space.
Each answer changes the algorithm: unsorted means Java's HashMap, O(n) time and space; sorted means two pointers, O(n) time, O(1) space.
Stuck at minute 12? Say you will code the brute force well and point where you would optimize.
Silence leaves nothing to write.
```

```notes
3 = "Meta's official 2022 guide mentions two problems in 35 minutes of coding: about half the time for each."
```

```typescript name=ideia.md
# Ask before you prescribe
Before coding, ask: "Can I go ahead and code this?"
Each answer changes the algorithm: unsorted means a JavaScript Map, O(n) time and space; sorted means two pointers, O(n) time, O(1) space.
Stuck at minute 12? Code the brute force well and show where you would optimize.
```

```notes
4 = "Meta's 2022 guide: two problems in 35 minutes of coding."
```

```go name=ideia.go
// Ask before you prescribe
package main

// A good doctor asks before prescribing.
// Order: clarify, small example, brute force with Big-O,
// bottleneck and pattern, "Can I go ahead and code this?",
// code aloud, trace by hand, time and space.
// Unsorted input: a Go map. Sorted input: two pointers.
// Stuck at minute 12? Code the brute force well.
```

```notes
5 = "Meta's official 2022 guide mentions two problems in 35 minutes of coding: about half the time for each."
```

```kotlin name=ideia.md
# Ask before you prescribe
A good doctor asks first.
Clarify, small example, brute force with Big-O, pattern, "Can I go ahead and code this?", code aloud, trace, time and space.
Unsorted means a HashMap (mutableMapOf), O(n) time and space; sorted means two pointers, O(1) space.
Stuck at minute 12? Code the brute force well and say where to optimize.
Silence leaves nothing to write.
```

```cpp name=ideia.md
# Ask before you prescribe
A good doctor asks first.
Clarify, small example, brute force with Big-O, pattern, "Can I go ahead and code this?", code aloud, trace, time and space.
Unsorted means std::unordered_map: average O(n) time, O(n) space; sorted means two pointers, O(1) space.
Stuck at minute 12? Code the brute force well and say where to optimize.
Silence leaves nothing to write.
```

```panel
kind = "table"
title = "Where the minutes go"
caption = "Illustrative minutes: ask the recruiter how many problems fit."
header = ["Stage", "1 problem (45 min)", "2 problems (35 min)"]
rows = [
  ["Clarify", "4", "2"],
  ["Example + brute force", "5", "2"],
  ["Optimize", "6", "together"],
  ["Code", "15", "9"],
  ["Test + complexity", "5", "3"],
]
```

## incidente-silencio.txt

{{quiz:c1-incident-1}}

## TwoSum.java

```java
import java.util.*;

public class TwoSum {
    // brute force: every pair, O(n^2)
    static long pairs(long n) {
        return n * (n - 1) / 2;
    }

    // one pass, O(n): look up the complement
    // BEFORE storing the current value
    static int[] twoSum(int[] nums, int target) {
        Map<Integer, Integer> seen = new HashMap<>();
        for (int i = 0; i < nums.length; i++) {
            Integer j = seen.get(target - nums[i]);
            if (j != null) return new int[] {j, i};
            seen.put(nums[i], i);
        }
        return new int[0]; // no pair
    }

    public static void main(String[] args) {
        int[] nums = {5, 9, 3, 7};
        System.out.println("example: " + Arrays
            .toString(twoSum(nums, 10)));
        // edge case: 5 must not pair with itself
        System.out.println("edge case: " + Arrays
            .toString(twoSum(new int[] {5, 1}, 10)));
        int n = 100_000;
        System.out.println("n=" + n + " brute force: "
            + pairs(n) + " pairs");
        System.out.println("n=" + n + " hash map: "
            + n + " lookups");
    }
}
```

```output
example: [2, 3]
edge case: []
n=100000 brute force: 4999950000 pairs
n=100000 hash map: 100000 lookups
```

```notes
5 = "Say this number out loud: it is your baseline."
14 = "Look up before storing, or 5 pairs with itself."
```

```python name=two_sum.py
# brute force: every pair, O(n^2)
def pair_count(n):
    return n * (n - 1) // 2


# one pass, O(n): look up the complement
# BEFORE storing the current value
def two_sum(nums, target):
    seen = {}
    for i, x in enumerate(nums):
        j = seen.get(target - x)
        if j is not None:
            return [j, i]
        seen[x] = i
    return []  # no pair


nums = [5, 9, 3, 7]
print("example:", two_sum(nums, 10))
# edge case: 5 must not pair with itself
print("edge case:", two_sum([5, 1], 10))
n = 100_000
print(f"n={n} brute force: {pair_count(n)} pairs")
print(f"n={n} dict: {n} lookups")
```

```output
example: [2, 3]
edge case: []
n=100000 brute force: 4999950000 pairs
n=100000 dict: 100000 lookups
```

```notes
3 = "Your baseline."
11 = "Look up before storing."
```

```typescript name=two-sum.ts
// brute force: every pair, O(n^2)
function pairCount(n: number): number {
  return (n * (n - 1)) / 2;
}

// one pass, O(n): look up the complement
// BEFORE storing the current value
function twoSum(nums: number[], target: number): number[] {
  const seen = new Map<number, number>();
  for (const [i, x] of nums.entries()) {
    const j = seen.get(target - x);
    if (j !== undefined) return [j, i];
    seen.set(x, i);
  }
  return []; // no pair
}

const nums = [5, 9, 3, 7];
console.log("example:", twoSum(nums, 10));
// edge case: 5 must not pair with itself
console.log("edge case:", twoSum([5, 1], 10));
const n = 100_000;
console.log(`n=${n} brute force: ${pairCount(n)} pairs`);
console.log(`n=${n} Map: ${n} lookups`);
```

```output
example: [ 2, 3 ]
edge case: []
n=100000 brute force: 4999950000 pairs
n=100000 Map: 100000 lookups
```

```notes
3 = "Your baseline: say it."
12 = "Test against `undefined`: index 0 is a valid position, and it is falsy."
13 = "Store first, and 5 pairs with itself."
```

```go name=two_sum.go
package main

import "fmt"

// brute force: every pair, O(n^2)
func pairCount(n int) int {
	return n * (n - 1) / 2
}

// one pass, O(n): look up the complement
// BEFORE storing the current value
func twoSum(nums []int, target int) []int {
	seen := map[int]int{}
	for i, x := range nums {
		if j, ok := seen[target-x]; ok {
			return []int{j, i}
		}
		seen[x] = i
	}
	return nil // no pair
}

func main() {
	nums := []int{5, 9, 3, 7}
	fmt.Println("example:", twoSum(nums, 10))
	// edge case: 5 must not pair with itself
	fmt.Println("edge case:", twoSum([]int{5, 1}, 10))
	n := 100_000
	fmt.Println("n =", n, "brute force:", pairCount(n), "pairs")
	fmt.Println("n =", n, "map:", n, "lookups")
}
```

```output
example: [2 3]
edge case: []
n = 100000 brute force: 4999950000 pairs
n = 100000 map: 100000 lookups
```

```notes
7 = "Say this number out loud: it is your baseline."
15 = "Look up before storing, or 5 pairs with itself."
```

```kotlin name=two_sum.kt
// brute force: every pair, O(n^2)
fun pairs(n: Long) = n * (n - 1) / 2

// one pass, O(n): look up the complement
// BEFORE storing the current value
fun twoSum(nums: IntArray, target: Int): IntArray {
    val seen = mutableMapOf<Int, Int>()
    for ((i, x) in nums.withIndex()) {
        val j = seen[target - x]
        if (j != null) return intArrayOf(j, i)
        seen[x] = i
    }
    return intArrayOf() // no pair
}

fun main() {
    val nums = intArrayOf(5, 9, 3, 7)
    println("example: " + twoSum(nums, 10).contentToString())
    // edge case: 5 must not pair with itself
    println("edge case: "
        + twoSum(intArrayOf(5, 1), 10).contentToString())
    val n = 100_000
    println("n=$n brute force: ${pairs(n.toLong())} pairs")
    println("n=$n hash map: $n lookups")
}
```

```output
example: [2, 3]
edge case: []
n=100000 brute force: 4999950000 pairs
n=100000 hash map: 100000 lookups
```

```notes
2 = "Say this number out loud: it is your baseline."
9 = "A map lookup gives `Int?`: only `null` means not seen, so index 0 is a valid answer."
11 = "Look up before storing, or 5 pairs with itself."
```

```cpp name=two_sum.cpp
#include <print>
#include <span>
#include <unordered_map>
#include <vector>

// brute force: every pair, O(n^2)
constexpr long long pairs(long long n) { return n * (n - 1) / 2; }

// one pass, O(n): look up the complement
// BEFORE storing the current value
std::vector<int> two_sum(std::span<const int> nums, int target) {
    std::unordered_map<int, int> seen;
    for (int i = 0; i < std::ssize(nums); ++i) {
        auto it = seen.find(target - nums[i]);
        if (it != seen.end()) {
            return {it->second, i};
        }
        seen.emplace(nums[i], i);
    }
    return {}; // no pair
}

int main() {
    const std::vector<int> nums{5, 9, 3, 7};
    std::println("example: {}", two_sum(nums, 10));
    // edge case: 5 must not pair with itself
    std::println("edge case: {}", two_sum(std::vector{5, 1}, 10));
    const int n = 100'000;
    std::println("n={} brute force: {} pairs", n, pairs(n));
    std::println("n={} hash map: {} lookups", n, n);
}
```

```output
example: [2, 3]
edge case: []
n=100000 brute force: 4999950000 pairs
n=100000 hash map: 100000 lookups
```

```notes
7 = "Say this number out loud: it is your baseline."
14 = "`find` returns an iterator; `seen[x]` inserts a missing key with 0, the same value as a real hit at index 0."
18 = "Look up before storing, or 5 pairs with itself."
```

```panel
kind = "list"
title = "Questions that change the algorithm"
items = [
  "Is the input sorted? (two pointers, O(1) space)",
  "Duplicates or negatives?",
  "Empty input or no answer: what do I return?",
  "How large is n? (it is already Big-O)",
  "Can I modify the input?",
]
```

# Hear the pattern in the prompt

- One word in the prompt names the pattern: contiguous run, sorted pair, fewest steps, k largest, "smallest capacity that...".
- Top k is a min-heap capped at k: O(m log k), the top is the worst of the best.
- Binary search on the answer needs a monotonic condition, not sorted input.
- A comparator never returns a - b: it can overflow.

## TopK.java

```java
import java.util.*;

public class TopK {
    static List<String> topK(List<String> sales, int k) {
        Map<String, Integer> counts = new HashMap<>();
        for (String p : sales)
            counts.merge(p, 1, Integer::sum);
        // min-heap: ties broken by name, stable output
        Comparator<Map.Entry<String, Integer>> worst =
            Map.Entry.<String, Integer>comparingByValue()
                .thenComparing(Map.Entry
                    .<String, Integer>comparingByKey()
                    .reversed());
        var heap = new PriorityQueue<>(worst);
        for (var e : counts.entrySet()) {
            heap.offer(e);
            if (heap.size() > k) heap.poll();
        }
        LinkedList<String> top = new LinkedList<>();
        while (!heap.isEmpty())
            top.addFirst(heap.poll().getKey());
        return top;
    }

    public static void main(String[] args) {
        var sales = List.of("pao", "cafe", "pao", "leite",
            "cafe", "pao", "cafe", "suco");
        System.out.println(topK(sales, 2));
    }
}
```

```output
[cafe, pao]
```

```notes
7 = "Counts in one line, no containsKey."
9 = "A ready-made comparator, not a - b: subtraction overflows near the int limits and flips the order."
10 = "Min-heap by default; ties broken by name so the output is stable."
17 = "The heap never holds more than k: O(m log k)."
```

```python name=top_k.py
import heapq
from collections import Counter


def top_k(sales, k):
    counts = Counter(sales)
    # best seller first, ties by name: stable output
    best = heapq.nsmallest(
        k,
        counts.items(),
        key=lambda item: (-item[1], item[0]))
    return [name for name, _ in best]


sales = ["pao", "cafe", "pao", "leite",
         "cafe", "pao", "cafe", "suco"]
print(top_k(sales, 2))

# heapq is a min-heap: smallest[0] is always the smallest
smallest = [30, 10, 20]
heapq.heapify(smallest)
print("top:", smallest[0])
```

```output
['cafe', 'pao']
top: 10
```

```notes
6 = "Counts in one line, with no key check."
8 = "`nsmallest` keeps only k items in a heap: O(m log k)."
11 = "`key` says what to sort by. No comparator subtraction, and `int` never overflows."
```

```typescript name=top-sellers.ts
type Entry = [name: string, count: number];

// negative: a is a worse seller than b
function compare(a: Entry, b: Entry): number {
  if (a[1] !== b[1]) return a[1] < b[1] ? -1 : 1;
  return a[0] < b[0] ? 1 : -1; // ties by name, stable output
}

// no heap in the standard library: a small one
function push(heap: Entry[], entry: Entry): void {
  let i = heap.push(entry) - 1;
  while (i > 0) {
    const parent = (i - 1) >> 1;
    if (compare(heap[i], heap[parent]) > 0) break;
    [heap[i], heap[parent]] = [heap[parent], heap[i]];
    i = parent;
  }
}

function pop(heap: Entry[]): Entry {
  const root = heap[0];
  const last = heap.pop()!;
  if (heap.length === 0) return root;
  heap[0] = last;
  let i = 0;
  for (;;) {
    let low = i;
    for (const child of [2 * i + 1, 2 * i + 2]) {
      if (child < heap.length &&
          compare(heap[child], heap[low]) < 0) low = child;
    }
    if (low === i) return root;
    [heap[i], heap[low]] = [heap[low], heap[i]];
    i = low;
  }
}

function topK(sales: string[], k: number): string[] {
  const counts = new Map<string, number>();
  for (const p of sales)
    counts.set(p, (counts.get(p) ?? 0) + 1);
  const heap: Entry[] = [];
  for (const entry of counts) {
    push(heap, entry);
    if (heap.length > k) pop(heap);
  }
  const top: string[] = [];
  while (heap.length > 0) top.unshift(pop(heap)[0]);
  return top;
}

const sales = ["pao", "cafe", "pao", "leite",
  "cafe", "pao", "cafe", "suco"];
console.log(topK(sales, 2));
```

```output
[ 'cafe', 'pao' ]
```

```notes
5 = "A JS number does not wrap like an int; comparing still follows the rule above."
10 = "The smallest by `compare` stays at index 0: the worst of the best."
41 = "A missing key reads as `undefined`, so `?? 0` starts the count."
45 = "The heap never holds more than k: O(m log k)."
```

```go name=top_k.go
package main

import (
	"cmp"
	"container/heap"
	"fmt"
)

type item struct {
	name  string
	count int
}

// the root of the heap is the worst of the best
type worstFirst []item

func (h worstFirst) Len() int      { return len(h) }
func (h worstFirst) Swap(i, j int) { h[i], h[j] = h[j], h[i] }
func (h worstFirst) Less(i, j int) bool {
	// ties by name, stable output
	return cmp.Or(cmp.Compare(h[i].count, h[j].count),
		cmp.Compare(h[j].name, h[i].name)) < 0
}
func (h *worstFirst) Push(x any) { *h = append(*h, x.(item)) }
func (h *worstFirst) Pop() any {
	old := *h
	last := old[len(old)-1]
	*h = old[:len(old)-1]
	return last
}

func topK(sales []string, k int) []string {
	counts := map[string]int{}
	for _, p := range sales {
		counts[p]++
	}
	h := &worstFirst{}
	for name, count := range counts {
		heap.Push(h, item{name, count})
		if h.Len() > k {
			heap.Pop(h)
		}
	}
	top := make([]string, h.Len())
	for i := len(top) - 1; i >= 0; i-- {
		top[i] = heap.Pop(h).(item).name
	}
	return top
}

func main() {
	sales := []string{"pao", "cafe", "pao", "leite",
		"cafe", "pao", "cafe", "suco"}
	fmt.Println(topK(sales, 2))
}
```

```output
[cafe pao]
```

```notes
15 = "`container/heap` keeps at index 0 the item that `Less` puts first."
21 = "`cmp.Compare`, not a - b: subtraction can overflow and flip the order."
35 = "A missing key reads as 0, so one line counts."
40 = "The heap never holds more than k: O(m log k)."
```

```kotlin name=top_sellers.kt
import java.util.PriorityQueue

fun topSellers(sales: List<String>, k: Int): List<String> {
    val counts = sales.groupingBy { it }.eachCount()
    // min-heap: ties broken by name, stable output
    val worst = compareBy<Map.Entry<String, Int>> { it.value }
        .thenByDescending { it.key }
    val heap = PriorityQueue(worst)
    for (entry in counts.entries) {
        heap.add(entry)
        if (heap.size > k) heap.poll()
    }
    val top = ArrayDeque<String>()
    while (heap.isNotEmpty()) top.addFirst(heap.poll().key)
    return top
}

fun main() {
    val sales = listOf("pao", "cafe", "pao", "leite",
        "cafe", "pao", "cafe", "suco")
    println(topSellers(sales, 2))
}
```

```output
[cafe, pao]
```

```notes
4 = "Counts in one line, with no key check."
6 = "A ready-made comparator, not a - b: subtraction overflows near the Int limits and flips the order."
8 = "`java.util.PriorityQueue` is a min-heap by default; ties are broken by name, so the output is stable."
11 = "The heap never holds more than k: O(m log k)."
```

```cpp name=top_sellers.cpp
#include <print>
#include <queue>
#include <span>
#include <string>
#include <tuple>
#include <unordered_map>
#include <utility>
#include <vector>

using Entry = std::pair<std::string, int>;

std::vector<std::string> top_sellers(std::span<const std::string> sales, std::size_t k) {
    std::unordered_map<std::string, int> counts;
    for (const auto& product : sales) {
        ++counts[product];
    }
    // better goes "first": the heap top is the worst
    auto better = [](const Entry& a, const Entry& b) {
        return std::tie(b.second, a.first) < std::tie(a.second, b.first);
    };
    std::priority_queue<Entry, std::vector<Entry>, decltype(better)> heap;
    for (const auto& entry : counts) {
        heap.emplace(entry);
        if (heap.size() > k) {
            heap.pop();
        }
    }
    std::vector<std::string> top;
    while (!heap.empty()) {
        top.insert(top.begin(), heap.top().first);
        heap.pop();
    }
    return top;
}

int main() {
    const std::vector<std::string> sales{"pao",  "cafe", "pao",  "leite",
                                         "cafe", "pao",  "cafe", "suco"};
    std::println("{}", top_sellers(sales, 2));
}
```

```output
["cafe", "pao"]
```

```notes
15 = "`operator[]` creates a missing key with 0, so counting takes one line."
19 = "`std::tie` compares pair by pair, with no `a - b`: subtraction overflows near the `int` limits."
21 = "`std::priority_queue` is a max-heap: the comparator decides what sits on top."
24 = "The heap never holds more than k: O(m log k)."
```

```panel
kind = "table"
title = "Signal in the prompt, pattern"
caption = "Each pattern's mechanism is in the Dojo; here it is about recognizing it under pressure."
header = ["Signal in the prompt", "Pattern"]
rows = [
  ["contiguous run, window of k", "sliding window"],
  ["sorted, pair that sums", "two pointers"],
  ["fewest steps · explore every path", "BFS (Breadth-First Search, Busca em Largura) · DFS (Depth-First Search, Busca em Profundidade)"],
  ["k largest, k most frequent", "heap"],
  ["\"smallest capacity that...\"", "binary search on the answer (the \"does it fit?\" test flips from no to yes only once)"],
  ["\"how many ways\", minimum with repeated subproblems", "DP (Dynamic Programming, Programação Dinâmica)"],
  ["groups that merge", "union-find"],
  ["\"list all\"", "backtracking"],
]
```

```panel
kind = "list"
title = "The structure comes along"
items = [
  "\"Seen it already?\": hash map",
  "BFS queue: Java's ArrayDeque",
  "\"The smallest right now\": heap",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Prove it: Big-O, invariant, tests

- Sliding window is O(n): each index enters and leaves once, so the while inside the for adds up to O(2n).
- "Can you do better?" Not if every element must be read.
- The call stack is space: recursive DFS costs O(h), O(n) on a degenerate tree.
- A hand trace proves one example; the invariant proves every input; a random test against brute force finds what nobody thought of.

## Window.java

```java
import java.util.*;

public class Window {
    public static void main(String[] args) {
        int[] ids = {7, 3, 7, 2, 5, 3, 8};
        Map<Integer, Integer> last = new HashMap<>();
        int start = 0, best = 0, moved = 0;
        for (int end = 0; end < ids.length; end++) {
            Integer seen = last.get(ids[end]);
            if (seen != null && seen >= start) {
                moved += seen + 1 - start;
                start = seen + 1;
            }
            last.put(ids[end], end);
            best = Math.max(best, end - start + 1);
        }
        System.out.println("longest: " + best);
        System.out.println("start advanced " + moved
            + " positions in total (<= n = "
            + ids.length + ")");
    }
}
```

```output
longest: 5
start advanced 2 positions in total (<= n = 7)
```

```notes
9 = "seen is an Integer object: >= unboxes to int, but == between two Integers compares references, and the cache only covers -128 to 127."
10 = "The invariant: [start, end] never has a repeat. The second check keeps start from moving back."
11 = "The start only moves forward: at most n in the whole run, so O(n), not O(n²)."
```

```python name=window.py
ids = [7, 3, 7, 2, 5, 3, 8]
last = {}
start = best = moved = 0
for end, item in enumerate(ids):
    seen = last.get(item)
    if seen is not None and seen >= start:
        moved += seen + 1 - start
        start = seen + 1
    last[item] = end
    best = max(best, end - start + 1)
print("longest:", best)
print(f"start advanced {moved} positions in total"
      f" (<= n = {len(ids)})")
```

```output
longest: 5
start advanced 2 positions in total (<= n = 7)
```

```notes
6 = "`get` returns `None` for a new id. Test `is not None`: position 0 is valid and also falsy."
8 = "The invariant: [start, end] never has a repeat. The second condition keeps start from moving back."
7 = "The start only moves forward: at most n in the whole run, so O(n), not O(n²)."
```

```typescript name=window.ts
const ids = [7, 3, 7, 2, 5, 3, 8];
const last = new Map<number, number>();
let start = 0, best = 0, moved = 0;
for (const [end, id] of ids.entries()) {
  const seen = last.get(id);
  if (seen !== undefined && seen >= start) {
    moved += seen + 1 - start;
    start = seen + 1;
  }
  last.set(id, end);
  best = Math.max(best, end - start + 1);
}
console.log("longest:", best);
console.log(`start advanced ${moved} positions in total`
  + ` (<= n = ${ids.length})`);
```

```output
longest: 5
start advanced 2 positions in total (<= n = 7)
```

```notes
6 = "Position 0 is valid and falsy, so compare with `undefined`. The second check keeps start from moving back."
8 = "The start only moves forward: at most n in the whole run, so O(n), not O(n²)."
11 = "The invariant: [start, end] never has a repeat."
```

```go name=window.go
package main

import "fmt"

func main() {
	ids := []int{7, 3, 7, 2, 5, 3, 8}
	last := map[int]int{}
	start, best, moved := 0, 0, 0
	for end, id := range ids {
		if seen, ok := last[id]; ok && seen >= start {
			moved += seen + 1 - start
			start = seen + 1
		}
		last[id] = end
		best = max(best, end-start+1)
	}
	fmt.Println("longest:", best)
	fmt.Printf("start advanced %d positions in total (<= n = %d)\n",
		moved, len(ids))
}
```

```output
longest: 5
start advanced 2 positions in total (<= n = 7)
```

```notes
10 = "A missing key gives 0, a valid position, so test `ok`. The second check keeps start from moving back."
12 = "The start only moves forward: at most n in the whole run, so O(n), not O(n²)."
15 = "The invariant: [start, end] never has a repeat."
```

```kotlin name=window.kt
fun main() {
    val ids = intArrayOf(7, 3, 7, 2, 5, 3, 8)
    val last = mutableMapOf<Int, Int>()
    var start = 0
    var best = 0
    var moved = 0
    for ((end, id) in ids.withIndex()) {
        val seen = last[id]
        if (seen != null && seen >= start) {
            moved += seen + 1 - start
            start = seen + 1
        }
        last[id] = end
        best = maxOf(best, end - start + 1)
    }
    println("longest: $best")
    println("start advanced $moved positions in total"
        + " (<= n = ${ids.size})")
}
```

```output
longest: 5
start advanced 2 positions in total (<= n = 7)
```

```notes
8 = "`last[id]` is `null` for a new id; after the `!= null` test, Kotlin smart-casts `seen` to `Int`."
9 = "The invariant: [start, end] never has a repeat. The second check keeps start from moving back."
11 = "The start only moves forward: at most n in the whole run, so O(n), not O(n²)."
```

```cpp name=window.cpp
#include <algorithm>
#include <print>
#include <unordered_map>
#include <vector>

int main() {
    const std::vector<int> ids{7, 3, 7, 2, 5, 3, 8};
    std::unordered_map<int, int> last;
    int start = 0;
    int best = 0;
    int moved = 0;
    for (int end = 0; end < std::ssize(ids); ++end) {
        auto seen = last.find(ids[end]);
        if (seen != last.end() && seen->second >= start) {
            moved += seen->second + 1 - start;
            start = seen->second + 1;
        }
        last[ids[end]] = end;
        best = std::max(best, end - start + 1);
    }
    std::println("longest: {}", best);
    std::println("start advanced {} positions in total (<= n = {})", moved, ids.size());
}
```

```output
longest: 5
start advanced 2 positions in total (<= n = 7)
```

```notes
13 = "`find` inserts nothing: a new id comes back as `end()`."
14 = "The invariant: [start, end] never has a repeat. The second check keeps start from moving back."
15 = "The start only moves forward: at most n in the whole run, so O(n), not O(n²)."
```

```panel
kind = "list"
title = "Say it out loud"
items = [
  "Each index enters and leaves the window once, so it's O(n).",
  "We can't beat O(n): we must read every element.",
  "The invariant is: the window never has a repeat.",
  "Recursion costs space too: one call-stack frame per level.",
]
```

## incidente-oraculo.log

{{quiz:c3-incident-1}}

# Deeper: what the interviewer digs into

- The two sum chain: hash map, then two pointers, then range partition for 200 GB, then preprocessing for many queries.
- Top k over 1 TB: partition by product hash, count, local min-heap, merge the tops.
- A hash map is O(1) expected, not worst case; in Java, ArrayDeque beats Stack and LinkedList.

## ideia.md

```md
# The two sum chain
Unsorted: hash map, O(n) time, O(n) space.
Sorted: two pointers, O(n) time, O(1) space.
200 GB: partition by value RANGE, or external sort plus two pointers.
Millions of queries: preprocess once. Ask n and the query volume before choosing.
```

```notes
4 = "Hash partition works for top k (same key, same bucket), not here: x and its complement need to meet."
```

```panel
kind = "flow"
title = "Follow-up chain"
steps = [
  "unsorted: hash map O(n)",
  "sorted: two pointers, O(1) space",
  ["200 GB: range partition", "x and target − x meet in 1 or 2 known buckets"],
  ["millions of queries", "sort once, answer many"],
]
```

## incidente-1tb.txt

{{quiz:c4-incident-1}}

## java-que-repara.md

```md
# Java details they notice
HashMap is O(1) expected, not worst case. Since Java 8, a bucket with 8 entries becomes a tree if the table has 64+ slots: O(log n) per operation with comparable keys.
ArrayDeque over Stack (legacy, synchronized) and LinkedList (one node per item): circular array, good locality. It rejects null.
Formats change: ask the recruiter. In AI-assisted rounds (unofficial Meta reports): read code through its tests, decompose before prompting, review what the AI writes out loud, prove it with a test.
```

```python name=python_details.py
# Python details they notice
from collections import deque

# dict and set: O(1) on average, not a promise.
# The hash only picks where to start looking;
# __eq__ decides which stored key is the right one.
seen = {}

# list: append() and pop() at the END are O(1).
# Touching the front shifts every other item.
# deque: O(1) at both ends.
queue = deque()

# Formats change: ask the recruiter. In AI-assisted
# rounds (unofficial Meta reports):
# read code through its tests, decompose before prompting,
# review what the AI writes out loud, prove it with a test.
```

```typescript name=ts-details.ts
// TypeScript details they notice

// Map and Set: the spec only asks for access faster than
// linear on average; in V8 they are hash tables, O(1)
// on average. An object key matches by reference.
const seen = new Map<number, number>();

// array: push() and pop() at the END are O(1) amortized.
// shift() can move every other item, and there is no
// built-in deque: a BFS queue keeps a head index.
const queue: number[] = [];

// number is a 64-bit float: exact integers up to 2^53.

// Formats change: ask the recruiter. In AI-assisted
// rounds (unofficial Meta reports):
// read code through its tests, decompose before prompting,
// review what the AI writes out loud, prove it with a test.
```

```go name=go_details.go
// Go details they notice
package main

// map: O(1) on average, not a promise. Each map hashes
// with its own random seed, and since Go 1.24 it is a
// Swiss Table. Iteration order is random on purpose.
var seen map[int]int // nil: reads work, a write panics

// slice: append and cut at the END are O(1) amortized.
// Items sit side by side in memory: good locality.
var stack []int

// container/list allocates one node per item.

// Formats change: ask the recruiter. In AI-assisted
// rounds (unofficial Meta reports):
// read code through its tests, decompose before prompting,
// review what the AI writes out loud, prove it with a test.
```

```kotlin name=kotlin_details.kt
// Kotlin details they notice

// mutableMapOf() is a LinkedHashMap on the JVM: O(1)
// expected, not worst case, and it iterates in the order
// the keys were inserted.
val seen = mutableMapOf<Int, Int>()

// ArrayDeque (kotlin.collections) over java.util.Stack
// (legacy, synchronized) and LinkedList (one node per
// item): a circular array with good locality.
val queue = ArrayDeque<Int>()

// Formats change: ask the recruiter. In AI-assisted
// rounds (unofficial Meta reports):
// read code through its tests, decompose before prompting,
// review what the AI writes out loud, prove it with a test.
```

```cpp name=cpp_details.cpp
// C++ details they notice

// std::unordered_map is O(1) on average, not worst case:
// a bad hash can put every key in one bucket, O(n).
// A rehash invalidates iterators, not references.
std::unordered_map<int, int> seen;

// std::vector and std::deque keep items in blocks:
// good locality. std::list allocates one node per item.
// std::stack is an adapter over std::deque.
std::deque<int> queue;

// Formats change: ask the recruiter. In AI-assisted
// rounds (unofficial Meta reports): read code through
// its tests, decompose before prompting, review what
// the AI writes out loud, prove it with a test.
```

```panel
kind = "table"
title = "Format, how to prepare"
header = ["Format", "How to prepare"]
rows = [
  ["Live coding", "this script, out loud"],
  ["Online assessment", "practice against the clock; edge cases first"],
  ["Take-home", "tests, short README, trade-offs"],
  ["AI-assisted round", "decompose, review, prove"],
]
```
