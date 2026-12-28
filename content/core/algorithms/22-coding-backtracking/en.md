+++
title = "Backtracking"
npc = "Midori of the Yarn"
hello = [
  "This maze of folding screens has an exit. Take the yarn.",
  "Every fork is a choice. Hit a wall? Wind up the thread and go back.",
]
after = "Choose, explore, undo. And the answer, you keep as a copy."

[techniques.choose-explore-undo]
name = "Choose, explore, undo"
desc = "Add the element, go down the recursion and remove it on the way back, reusing the same list along the whole path."

[techniques.copy-the-answer]
name = "Answer in a new list"
desc = "When recording an answer, store a copy (in Java, new ArrayList<>(current)): the path list keeps changing and ends up empty."

[techniques.skip-duplicates-at-level]
name = "Skip equals at the same level"
desc = "With sorted input, if (i > start && a[i] == a[i - 1]) continue avoids generating the same answer twice."
+++

# Choose, explore, undo

- Backtracking is a depth-first search over the tree of decisions: choose, go down and undo.
- I define the state, the choices and when the state is an answer.
- I store the answer as a copy, and the cost is the output size: O(n · 2ⁿ) or O(n · n!).

## ideia.md

```md
# Choose, explore, undo
"List all the ways to..." is almost always backtracking.
It is a **DFS** (Depth-First Search) over the tree of decisions: each level decides one thing, and each leaf is an answer or a dead end.
It is the yarn in the maze: the thread is the current list, and winding it up is the undo (in Java, removeLast()).
Three questions define the problem: what is the **state**, what are the **choices** from it, and **when is it an answer**.
The loop chooses, goes down and undoes. Subsets only look ahead (i from start), which is why {1, 2} and {2, 1} don't both come out. Permutations mark the used ones (in Java, a boolean[]).
Store the answer as a copy (in Java, new ArrayList<>(current)). Cost: O(n · 2ⁿ) or O(n · n!), the output size rules. The extra stack is O(n).
```

```notes
4 = "Undoing is what lets a single list serve the whole path, without copying at every step."
```

```panel
kind = "table"
title = "Three problems, the same 3 questions"
header = ["Problem", "State", "Choices", "It is an answer when"]
rows = [
  ["Subsets", "path", "elements after the last one", "every node"],
  ["Permutations", "path + `used[]`", "unused ones", "size n"],
  ["Combination sum", "path + remaining", "candidates from `i` on", "`remaining == 0`"],
]
```

## Subsets.java

```java
import java.util.*;

public class Subsets {
    static List<List<Integer>> out;

    static void generate(int[] a, int start,
                         Deque<Integer> current) {
        out.add(new ArrayList<>(current)); // copy
        for (int i = start; i < a.length; i++) {
            current.addLast(a[i]);     // choose
            generate(a, i + 1, current);  // explore
            current.removeLast();      // undo
        }
    }

    static List<List<Integer>> subsets(int... nums) {
        out = new ArrayList<>();
        generate(nums, 0, new ArrayDeque<>());
        return out;
    }

    public static void main(String[] args) {
        System.out.println(subsets(1, 2, 3));
        System.out.println("n=4: "
            + subsets(1, 2, 3, 4).size() + " = 2^4");
    }
}
```

```output
[[], [1], [1, 2], [1, 2, 3], [1, 3], [2], [2, 3], [3]]
n=4: 16 = 2^4
```

```notes
8 = "Copy: the path keeps changing, and storing the list itself would leave them all equal."
10 = "Choose: the element enters the path."
11 = "Explore: i + 1 only looks ahead."
12 = "Undo: the path goes back to what it was, ready for the next choice."
```

```python name=subsets.py
def subsets(nums):
    out = []
    path = []

    def walk(start):
        out.append(path[:])  # copy
        for i in range(start, len(nums)):
            path.append(nums[i])  # choose
            walk(i + 1)           # explore
            path.pop()            # undo

    walk(0)
    return out


print(subsets([1, 2, 3]))
print(f"n=4: {len(subsets([1, 2, 3, 4]))} = 2^4")
```

```output
[[], [1], [1, 2], [1, 2, 3], [1, 3], [2], [2, 3], [3]]
n=4: 16 = 2^4
```

```notes
6 = "Copy: the path keeps changing, and storing the list itself would leave them all equal."
8 = "Choose: the element enters the path."
9 = "Explore: i + 1 only looks ahead."
10 = "Undo: the path goes back to what it was, ready for the next choice."
```

```typescript name=subsets.ts
function subsets(nums: number[]): number[][] {
  const out: number[][] = [];
  const path: number[] = [];
  function walk(start: number): void {
    out.push([...path]); // copy
    for (let i = start; i < nums.length; i++) {
      path.push(nums[i]); // choose
      walk(i + 1);        // explore
      path.pop();         // undo
    }
  }
  walk(0);
  return out;
}

console.log(JSON.stringify(subsets([1, 2, 3])));
console.log(`n=4: ${subsets([1, 2, 3, 4]).length} = 2^4`);
```

```output
[[],[1],[1,2],[1,2,3],[1,3],[2],[2,3],[3]]
n=4: 16 = 2^4
```

```notes
1 = "The type annotations are for the type checker: Node erases them before running."
5 = "Copy: the path keeps changing, and storing the array itself would leave them all equal."
7 = "Choose: the element enters the path."
8 = "Explore: i + 1 only looks ahead."
9 = "Undo: the path goes back to what it was, ready for the next choice."
```

```go name=subsets.go
package main

import (
	"fmt"
	"slices"
)

func subsets(nums []int) [][]int {
	var out [][]int
	var path []int
	var walk func(start int)
	walk = func(start int) {
		out = append(out, slices.Clone(path)) // copy
		for i := start; i < len(nums); i++ {
			path = append(path, nums[i]) // choose
			walk(i + 1)                  // explore
			path = path[:len(path)-1]    // undo
		}
	}
	walk(0)
	return out
}

func main() {
	fmt.Println(subsets([]int{1, 2, 3}))
	fmt.Printf("n=4: %d = 2^4\n", len(subsets([]int{1, 2, 3, 4})))
}
```

```output
[[] [1] [1 2] [1 2 3] [1 3] [2] [2 3] [3]]
n=4: 16 = 2^4
```

```notes
13 = "Copy: `append` may reuse the path array, so storing `path` itself would let later steps overwrite it."
15 = "Choose: the element enters the path."
16 = "Explore: i + 1 only looks ahead."
17 = "Undo: the path goes back to what it was, ready for the next choice."
```

```kotlin name=subsets.kt
fun subsets(nums: IntArray): List<List<Int>> {
    val out = mutableListOf<List<Int>>()
    val path = ArrayDeque<Int>()

    fun walk(start: Int) {
        out.add(path.toList()) // copy
        for (i in start until nums.size) {
            path.addLast(nums[i]) // choose
            walk(i + 1)           // explore
            path.removeLast()     // undo
        }
    }

    walk(0)
    return out
}

fun main() {
    println(subsets(intArrayOf(1, 2, 3)))
    val n4 = subsets(intArrayOf(1, 2, 3, 4)).size
    println("n=4: $n4 = 2^4")
}
```

```output
[[], [1], [1, 2], [1, 2, 3], [1, 3], [2], [2, 3], [3]]
n=4: 16 = 2^4
```

```notes
6 = "Copy: `toList()` creates a new list with what the path holds now."
8 = "Choose: the element enters the path."
9 = "Explore: i + 1 only looks forward."
10 = "Undo: the path goes back to what it was, ready for the next choice."
```

```panel
kind = "flow"
title = "The loop"
steps = [
  "choose",
  "explore",
  "undo",
]
```

## armadilha.java

{{quiz:c1-trap-1}}

# i, i + 1, skip and cut

- Calling with i lets a candidate be reused. With i + 1, each enters once.
- With repeats, I sort and skip equal to the previous one at the same level: i > start.
- With sorted input, break when the candidate exceeds what remains: it cuts the whole subtree.

## ideia.md

```md
# Three levers on the same skeleton
**Reuse:** calling with i lets the same candidate count again (combination sum). With i + 1, each enters once.
**Skip equals:** with repeated input, sort and use if (i > start && a[i] == a[i - 1]) continue. The duplicate is never even generated.
**Cut:** with sorted input, if the candidate exceeds what remains, break: the following ones do too.
A Set at the end also removes the duplicates, but it generates everything and discards afterward.
```

```notes
3 = "At the same level: equal values can still show up together through different levels, like [1, 2, 2]. What is avoided is starting the same branch twice."
```

```panel
kind = "table"
title = "Which lever each problem uses"
header = ["Problem (LeetCode)", "Call", "Skips equals", "Break"]
rows = [
  ["Subsets 78", "`i + 1`", "no", "no"],
  ["Subsets II 90", "`i + 1`", "yes", "no"],
  ["Combination Sum 39", "`i`", "no", "yes"],
  ["Combination Sum II 40", "`i + 1`", "yes", "yes"],
  ["Permutations 46", "`used[]`", "no", "no"],
]
```

## Combinations.java

```java
import java.util.*;

public class Combinations {
    static int calls;
    static boolean reuse, prune = true;
    static List<List<Integer>> out;

    static void generate(int[] a, int start, int remaining,
                         Deque<Integer> current) {
        calls++;
        if (remaining < 0) return;
        if (remaining == 0) {
            out.add(new ArrayList<>(current));
            return;
        }
        for (int i = start; i < a.length; i++) {
            if (prune && a[i] > remaining) break;
            if (!reuse && i > start && a[i] == a[i - 1])
                continue;
            current.addLast(a[i]);
            generate(a, reuse ? i : i + 1,
                     remaining - a[i], current);
            current.removeLast();
        }
    }

    static List<List<Integer>> sum(int[] nums,
                                   int target) {
        int[] a = nums.clone();
        Arrays.sort(a);
        out = new ArrayList<>();
        calls = 0;
        generate(a, 0, target, new ArrayDeque<>());
        return out;
    }

    public static void main(String[] args) {
        reuse = true;
        int[] b = {2, 3, 6, 7};
        System.out.println(sum(b, 7));
        reuse = false;
        int[] c = {10, 1, 2, 7, 6, 1, 5};
        System.out.println(sum(c, 8));
        int withBreak = calls;
        prune = false;
        sum(c, 8);
        System.out.println("calls: " + withBreak
            + " with break, " + calls + " without");
    }
}
```

```output
[[2, 2, 3], [7]]
[[1, 1, 6], [1, 2, 5], [1, 7], [2, 6]]
calls: 17 with break, 47 without
```

```notes
17 = "Sorted: the rest is even bigger."
18 = "Only skips equals at the same level: i > start."
21 = "reuse: i keeps the candidate. Without reuse: i + 1, each enters once."
```

```python name=combinations.py
def combination_sum(nums, target, reuse, prune=True):
    a = sorted(nums)
    out, path = [], []
    calls = 0

    def walk(start, remaining):
        nonlocal calls
        calls += 1
        if remaining < 0:
            return
        if remaining == 0:
            out.append(path.copy())
            return
        for i in range(start, len(a)):
            if prune and a[i] > remaining:
                break
            if not reuse and i > start and a[i] == a[i - 1]:
                continue
            path.append(a[i])
            walk(i if reuse else i + 1, remaining - a[i])
            path.pop()

    walk(0, target)
    return out, calls


print(combination_sum([2, 3, 6, 7], 7, reuse=True)[0])
c = [10, 1, 2, 7, 6, 1, 5]
found, with_break = combination_sum(c, 8, reuse=False)
print(found)
_, without = combination_sum(c, 8, reuse=False, prune=False)
print(f"calls: {with_break} with break, {without} without")
```

```output
[[2, 2, 3], [7]]
[[1, 1, 6], [1, 2, 5], [1, 7], [2, 6]]
calls: 17 with break, 47 without
```

```notes
2 = "`sorted` returns a new list: the caller's input stays as it was."
15 = "Sorted: the rest is even bigger."
17 = "Only skips equals at the same level: i > start."
20 = "reuse: i keeps the candidate. Without reuse: i + 1, each enters once."
```

```typescript name=combinations.ts
function combinationSum(nums: number[], target: number,
  reuse: boolean, prune = true) {
  const a = nums.toSorted((x, y) => x - y);
  const out: number[][] = [];
  const path: number[] = [];
  let calls = 0;
  function walk(start: number, remaining: number): void {
    calls++;
    if (remaining < 0) return;
    if (remaining === 0) {
      out.push([...path]);
      return;
    }
    for (let i = start; i < a.length; i++) {
      if (prune && a[i] > remaining) break;
      if (!reuse && i > start && a[i] === a[i - 1]) continue;
      path.push(a[i]);
      walk(reuse ? i : i + 1, remaining - a[i]);
      path.pop();
    }
  }
  walk(0, target);
  return { out, calls };
}

console.log(JSON.stringify(combinationSum([2, 3, 6, 7], 7, true).out));
const c = [10, 1, 2, 7, 6, 1, 5];
const withBreak = combinationSum(c, 8, false);
console.log(JSON.stringify(withBreak.out));
const without = combinationSum(c, 8, false, false);
console.log(`calls: ${withBreak.calls} with break, ${without.calls} without`);
```

```output
[[2,2,3],[7]]
[[1,1,6],[1,2,5],[1,7],[2,6]]
calls: 17 with break, 47 without
```

```notes
3 = "`toSorted` returns a new array: the input of the caller stays as it was."
15 = "Sorted: the rest is even bigger."
16 = "Only skips equals at the same level: i > start."
18 = "reuse: i keeps the candidate. Without reuse: i + 1, each enters once."
```

```go name=combinations.go
package main

import (
	"fmt"
	"slices"
)

func combinationSum(nums []int, target int,
	reuse, prune bool) (out [][]int, calls int) {
	a := slices.Sorted(slices.Values(nums))
	var path []int
	var walk func(start, remaining int)
	walk = func(start, remaining int) {
		calls++
		if remaining < 0 {
			return
		}
		if remaining == 0 {
			out = append(out, slices.Clone(path))
			return
		}
		for i := start; i < len(a); i++ {
			if prune && a[i] > remaining {
				break
			}
			if !reuse && i > start && a[i] == a[i-1] {
				continue
			}
			next := i + 1
			if reuse {
				next = i
			}
			path = append(path, a[i])
			walk(next, remaining-a[i])
			path = path[:len(path)-1]
		}
	}
	walk(0, target)
	return out, calls
}

func main() {
	found, _ := combinationSum([]int{2, 3, 6, 7}, 7, true, true)
	fmt.Println(found)
	c := []int{10, 1, 2, 7, 6, 1, 5}
	found, withBreak := combinationSum(c, 8, false, true)
	fmt.Println(found)
	_, without := combinationSum(c, 8, false, false)
	fmt.Printf("calls: %d with break, %d without\n",
		withBreak, without)
}
```

```output
[[2 2 3] [7]]
[[1 1 6] [1 2 5] [1 7] [2 6]]
calls: 17 with break, 47 without
```

```notes
10 = "The input stays as it was."
24 = "Sorted: the rest is even bigger."
26 = "Only skips equals at the same level: i > start."
29 = "reuse: i keeps the candidate."
```

```kotlin name=combinations.kt
fun combinationSum(
    nums: IntArray, target: Int,
    reuse: Boolean, prune: Boolean = true,
): Pair<List<List<Int>>, Int> {
    val a = nums.sortedArray()
    val out = mutableListOf<List<Int>>()
    val path = ArrayDeque<Int>()
    var calls = 0

    fun walk(start: Int, remaining: Int) {
        calls++
        if (remaining < 0) return
        if (remaining == 0) {
            out.add(path.toList())
            return
        }
        for (i in start until a.size) {
            if (prune && a[i] > remaining) break
            if (!reuse && i > start && a[i] == a[i - 1]) continue
            path.addLast(a[i])
            walk(if (reuse) i else i + 1, remaining - a[i])
            path.removeLast()
        }
    }

    walk(0, target)
    return out to calls
}

fun main() {
    val b = intArrayOf(2, 3, 6, 7)
    println(combinationSum(b, 7, reuse = true).first)
    val c = intArrayOf(10, 1, 2, 7, 6, 1, 5)
    val (found, withB) = combinationSum(c, 8, reuse = false)
    println(found)
    val without = combinationSum(c, 8, reuse = false, prune = false)
    println("calls: $withB with break, ${without.second} without")
}
```

```output
[[2, 2, 3], [7]]
[[1, 1, 6], [1, 2, 5], [1, 7], [2, 6]]
calls: 17 with break, 47 without
```

```notes
5 = "`sortedArray` returns a new array: the caller's input stays as it was."
18 = "Sorted: the rest is even bigger."
19 = "Only skips an equal one at the same level: i > start."
21 = "reuse: i keeps the candidate. Without reuse: i + 1, each one enters once."
```

```panel
kind = "text"
title = "Where the cut shows"
lines = [
  "The second search makes 17 calls with break and 47 without: the output is the same, the work is not.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Prune before going down

- Pruning checks the constraint when choosing: attacked square, it doesn't even go down.
- N-queens: n! in the worst case (8! = 40,320 for n = 8), and the diagonals cut far more: 2,057 nodes. Without the column constraint it would be 8⁸ ≈ 16.7 million.
- Bit masks give an O(1) check. When the output is exponential, I limit the input or swap listing for counting.

## Queens.java

```java
public class Queens {
    static int nodes;

    static int place(int n, int row,
                     int cols, int d1, int d2) {
        nodes++;
        if (row == n) return 1;
        int total = 0;
        for (int c = 0; c < n; c++) {
            int col = 1 << c;
            int dg1 = 1 << (row + c);
            int dg2 = 1 << (row - c + n - 1);
            if (((cols & col) | (d1 & dg1)
                    | (d2 & dg2)) != 0)
                continue;
            total += place(n, row + 1,
                cols | col, d1 | dg1, d2 | dg2);
        }
        return total;
    }

    public static void main(String[] args) {
        for (int n = 4; n <= 8; n++) {
            nodes = 0;
            int r = place(n, 0, 0, 0, 0);
            System.out.println("n=" + n + ": " + r
                + " solutions, " + nodes + " nodes");
        }
    }
}
```

```output
n=4: 2 solutions, 17 nodes
n=5: 10 solutions, 54 nodes
n=6: 4 solutions, 153 nodes
n=7: 40 solutions, 552 nodes
n=8: 92 solutions, 2057 nodes
```

```notes
11 = "Each diagonal has a constant row + column or row − column: that number is the bit index."
13 = "Prune: attacked square, it doesn't even go down."
17 = "Undo for free: the state goes by value in the parameter."
```

```python name=queens.py
def place(n, row=0, cols=0, d1=0, d2=0):
    """Returns (solutions, nodes visited)."""
    if row == n:
        return 1, 1
    total, nodes = 0, 1
    for c in range(n):
        col = 1 << c
        dg1 = 1 << (row + c)
        dg2 = 1 << (row - c + n - 1)
        if cols & col or d1 & dg1 or d2 & dg2:
            continue
        found, seen = place(n, row + 1,
                            cols | col, d1 | dg1, d2 | dg2)
        total += found
        nodes += seen
    return total, nodes


for n in range(4, 9):
    solutions, nodes = place(n)
    print(f"n={n}: {solutions} solutions, {nodes} nodes")
```

```output
n=4: 2 solutions, 17 nodes
n=5: 10 solutions, 54 nodes
n=6: 4 solutions, 153 nodes
n=7: 40 solutions, 552 nodes
n=8: 92 solutions, 2057 nodes
```

```notes
1 = "The state travels in the parameters: four integers, no board."
8 = "Each diagonal has a constant row + column or row − column: that number is the bit index."
11 = "Prune: attacked square, it doesn't even go down."
13 = "Undo for free: `|` builds a new int, so this level keeps its values."
```

```typescript name=queens.ts
// returns [solutions, nodes visited]
function place(n: number, row: number, cols: number,
  d1: number, d2: number): [number, number] {
  if (row === n) return [1, 1];
  let total = 0;
  let nodes = 1;
  for (let c = 0; c < n; c++) {
    const col = 1 << c;
    const dg1 = 1 << (row + c);
    const dg2 = 1 << (row - c + n - 1);
    if ((cols & col) | (d1 & dg1) | (d2 & dg2)) continue;
    const [found, seen] = place(n, row + 1,
      cols | col, d1 | dg1, d2 | dg2);
    total += found;
    nodes += seen;
  }
  return [total, nodes];
}

for (let n = 4; n <= 8; n++) {
  const [solutions, nodes] = place(n, 0, 0, 0, 0);
  console.log(`n=${n}: ${solutions} solutions, ${nodes} nodes`);
}
```

```output
n=4: 2 solutions, 17 nodes
n=5: 10 solutions, 54 nodes
n=6: 4 solutions, 153 nodes
n=7: 40 solutions, 552 nodes
n=8: 92 solutions, 2057 nodes
```

```notes
2 = "The state travels in the parameters: numbers only, no board."
9 = "Each diagonal has a constant row + column or row − column: that number is the bit index."
11 = "Prune: attacked square, it doesn't even go down."
13 = "Undo for free: `|` produces a new number, so this level keeps its values."
```

```go name=queens.go
package main

import "fmt"

// returns solutions and nodes visited
func place(n, row, cols, d1, d2 int) (int, int) {
	if row == n {
		return 1, 1
	}
	total, nodes := 0, 1
	for c := range n {
		col := 1 << c
		dg1 := 1 << (row + c)
		dg2 := 1 << (row - c + n - 1)
		if cols&col|d1&dg1|d2&dg2 != 0 {
			continue
		}
		found, seen := place(n, row+1,
			cols|col, d1|dg1, d2|dg2)
		total += found
		nodes += seen
	}
	return total, nodes
}

func main() {
	for n := 4; n <= 8; n++ {
		solutions, nodes := place(n, 0, 0, 0, 0)
		fmt.Printf("n=%d: %d solutions, %d nodes\n",
			n, solutions, nodes)
	}
}
```

```output
n=4: 2 solutions, 17 nodes
n=5: 10 solutions, 54 nodes
n=6: 4 solutions, 153 nodes
n=7: 40 solutions, 552 nodes
n=8: 92 solutions, 2057 nodes
```

```notes
13 = "Each diagonal has a constant row + column or row − column: that number is the bit index."
15 = "Prune: attacked square, it doesn't even go down."
19 = "Undo for free: the state goes by value in the parameters."
```

```kotlin name=queens.kt
// returns solutions and nodes visited
fun place(
    n: Int, row: Int = 0,
    cols: Int = 0, d1: Int = 0, d2: Int = 0,
): Pair<Int, Int> {
    if (row == n) return 1 to 1
    var total = 0
    var nodes = 1
    for (c in 0 until n) {
        val col = 1 shl c
        val dg1 = 1 shl (row + c)
        val dg2 = 1 shl (row - c + n - 1)
        if (cols and col != 0 || d1 and dg1 != 0 || d2 and dg2 != 0)
            continue
        val (found, seen) = place(
            n, row + 1, cols or col, d1 or dg1, d2 or dg2)
        total += found
        nodes += seen
    }
    return total to nodes
}

fun main() {
    for (n in 4..8) {
        val (solutions, nodes) = place(n)
        println("n=$n: $solutions solutions, $nodes nodes")
    }
}
```

```output
n=4: 2 solutions, 17 nodes
n=5: 10 solutions, 54 nodes
n=6: 4 solutions, 153 nodes
n=7: 40 solutions, 552 nodes
n=8: 92 solutions, 2057 nodes
```

```notes
11 = "Each diagonal has a constant row + column or row − column: that number is the bit index."
13 = "Prune: attacked square, it doesn't even go down."
16 = "Nothing to undo: `or` creates a new Int."
```

```panel
kind = "table"
title = "How much pruning saves (n = 8)"
header = ["Rule", "Placements"]
rows = [
  ["any square", "C(64, 8) ≈ 4.4 billion"],
  ["one per row", "8⁸ ≈ 16.7 million"],
  ["distinct columns", "8! = 40,320"],
  ["with diagonals", "2,057 nodes visited"],
]
```

## ideia.md

```md
# Prune
**Check before going down:** the constraint applies at the moment of choosing, not at the end.
On-call rota: one person per day, nobody two days in a row. A day with no candidate goes back and swaps the previous one.
**Most constrained choice first** (in sudoku, the square with the fewest options) prunes earlier.
If the output itself is exponential, no pruning saves you: limit the input, or swap listing for counting or optimizing.
```

```notes
3 = "A real rota, with hundreds of variables, goes to a solver like Timefold (formerly OptaPlanner), which combines search, pruning and heuristics."
```

## incidente-cupons.log

{{quiz:c3-incident-1}}

# The interviewer digs: grid, trie and "how many"

- Word in a grid: DFS from each square, mark, go down the 4 neighbors and unmark.
- With a dictionary, the trie is the pruning: a missing prefix cuts the branch.
- If only the number matters, I swap listing for counting with DP: ways[t], candidates in the outer loop.

## WordInGrid.java

```java
public class WordInGrid {
    static boolean dfs(char[][] g, int r, int c,
                       String w, int k) {
        if (k == w.length()) return true;
        if (r < 0 || c < 0 || r >= g.length
                || c >= g[0].length
                || g[r][c] != w.charAt(k))
            return false;
        char t = g[r][c];
        g[r][c] = '#';
        boolean ok = dfs(g, r + 1, c, w, k + 1)
            || dfs(g, r - 1, c, w, k + 1)
            || dfs(g, r, c + 1, w, k + 1)
            || dfs(g, r, c - 1, w, k + 1);
        g[r][c] = t;
        return ok;
    }

    static boolean exists(char[][] g, String w) {
        for (int r = 0; r < g.length; r++)
            for (int c = 0; c < g[0].length; c++)
                if (dfs(g, r, c, w, 0)) return true;
        return false;
    }

    public static void main(String[] args) {
        char[][] g = {"ABCE".toCharArray(),
            "SFCS".toCharArray(),
            "ADEE".toCharArray()};
        String[] words = {"ABCCED", "SEE", "ABCB"};
        for (String w : words)
            System.out.println(w + "=" + exists(g, w));
    }
}
```

```output
ABCCED=true
SEE=true
ABCB=false
```

```notes
10 = "Mark: the square is on the path. It changes the input: if the caller expects the grid intact, use a copy."
15 = "Without unmarking, a square used in a failed branch would stay forbidden in the following ones."
```

```python name=word_in_grid.py
def exists(grid, word):
    rows, cols = len(grid), len(grid[0])

    def dfs(r, c, k):
        if k == len(word):
            return True
        if not (0 <= r < rows and 0 <= c < cols):
            return False
        if grid[r][c] != word[k]:
            return False
        letter, grid[r][c] = grid[r][c], "#"
        found = any(
            dfs(r + dr, c + dc, k + 1)
            for dr, dc in ((1, 0), (-1, 0), (0, 1), (0, -1))
        )
        grid[r][c] = letter
        return found

    return any(
        dfs(r, c, 0) for r in range(rows) for c in range(cols)
    )


board = [list(row) for row in ("ABCE", "SFCS", "ADEE")]
for w in ("ABCCED", "SEE", "ABCB"):
    print(f"{w}={exists(board, w)}")
```

```output
ABCCED=True
SEE=True
ABCB=False
```

```notes
11 = "Mark: the square is on the path. The grid stays changed during the search and is restored on the way back."
12 = "`any` stops at the first neighbor that returns True."
16 = "Without unmarking, a square used in a failed branch would stay forbidden in the following ones."
24 = "A `str` can't be changed: each row becomes a list of letters."
```

```typescript name=word-in-grid.ts
function exists(grid: string[][], word: string): boolean {
  const rows = grid.length;
  const cols = grid[0].length;

  function dfs(r: number, c: number, k: number): boolean {
    if (k === word.length) return true;
    if (r < 0 || c < 0 || r >= rows || c >= cols) return false;
    if (grid[r][c] !== word[k]) return false;
    const letter = grid[r][c];
    grid[r][c] = "#";
    const found = [[1, 0], [-1, 0], [0, 1], [0, -1]]
      .some(([dr, dc]) => dfs(r + dr, c + dc, k + 1));
    grid[r][c] = letter;
    return found;
  }

  return grid.some((row, r) => row.some((_, c) => dfs(r, c, 0)));
}

const board = ["ABCE", "SFCS", "ADEE"].map((row) => [...row]);
for (const w of ["ABCCED", "SEE", "ABCB"]) {
  console.log(`${w}=${exists(board, w)}`);
}
```

```output
ABCCED=true
SEE=true
ABCB=false
```

```notes
10 = "Mark: the square is on the path. The grid stays changed during the search and is restored on the way back."
12 = "`some` stops at the first neighbor that returns true."
13 = "Without unmarking, a square used in a failed branch would stay forbidden in the following ones."
20 = "A string can't be changed: each row is spread into an array of letters."
```

```go name=word_in_grid.go
package main

import "fmt"

func dfs(g [][]byte, r, c int, w string, k int) bool {
	if k == len(w) {
		return true
	}
	if r < 0 || c < 0 || r >= len(g) ||
		c >= len(g[0]) || g[r][c] != w[k] {
		return false
	}
	t := g[r][c]
	g[r][c] = '#'
	ok := dfs(g, r+1, c, w, k+1) ||
		dfs(g, r-1, c, w, k+1) ||
		dfs(g, r, c+1, w, k+1) ||
		dfs(g, r, c-1, w, k+1)
	g[r][c] = t
	return ok
}

func exists(g [][]byte, w string) bool {
	for r := range g {
		for c := range g[r] {
			if dfs(g, r, c, w, 0) {
				return true
			}
		}
	}
	return false
}

func main() {
	g := [][]byte{[]byte("ABCE"),
		[]byte("SFCS"),
		[]byte("ADEE")}
	for _, w := range []string{"ABCCED", "SEE", "ABCB"} {
		fmt.Printf("%s=%t\n", w, exists(g, w))
	}
}
```

```output
ABCCED=true
SEE=true
ABCB=false
```

```notes
14 = "Mark: the square is on the path."
19 = "Without unmarking, a square used in a failed branch would stay forbidden in the following ones."
35 = "A string is read-only: each row becomes a `[]byte`, one byte per ASCII letter."
```

```kotlin name=wordingrid.kt
fun exists(grid: Array<CharArray>, word: String): Boolean {
    fun dfs(r: Int, c: Int, k: Int): Boolean {
        if (k == word.length) return true
        if (r !in grid.indices || c !in grid[0].indices) return false
        if (grid[r][c] != word[k]) return false
        val letter = grid[r][c]
        grid[r][c] = '#'
        val ok = dfs(r + 1, c, k + 1) ||
            dfs(r - 1, c, k + 1) ||
            dfs(r, c + 1, k + 1) ||
            dfs(r, c - 1, k + 1)
        grid[r][c] = letter
        return ok
    }

    return grid.indices.any { r ->
        grid[r].indices.any { c -> dfs(r, c, 0) }
    }
}

fun main() {
    val grid = arrayOf("ABCE", "SFCS", "ADEE")
        .map { it.toCharArray() }
        .toTypedArray()
    for (w in listOf("ABCCED", "SEE", "ABCB")) {
        println("$w=${exists(grid, w)}")
    }
}
```

```output
ABCCED=true
SEE=true
ABCB=false
```

```notes
7 = "Mark: the square is on the path."
12 = "Without unmarking, a square used in a failed branch would stay forbidden in the following ones."
16 = "`any` stops at the first starting point that works."
```

```panel
kind = "table"
title = "Word Search versus Word Search II"
header = ["Problem", "Core idea"]
rows = [
  ["Word Search (LeetCode 79)", "DFS from each square with the 1st letter, mark and unmark. The `#` sentinel spares the visited matrix, O(m · n)."],
  ["Word Search II (LeetCode 212)", "A trie with the dictionary: one DFS per square, going down the trie at the same time. A missing prefix cuts."],
]
```

## ideia.md

```md
# The trie as pruning
Each trie node is a prefix. The DFS goes down the grid and the trie together.
Prefix missing from the trie: cut the branch.
Found the word: erase its mark, so it isn't repeated.
Remove the exhausted leaves, and the trie shrinks during the search.
```

```panel
kind = "flow"
title = "Trie with \"car\" and \"card\""
steps = [
  "car C",
  "trie c",
  "a",
  "r (end: records \"car\")",
  "d (end: \"card\")",
]
```

## Counting.java

```java
public class Counting {
    static int outer(int[] cand, int target) {
        int[] ways = new int[target + 1];
        ways[0] = 1;
        for (int x : cand)
            for (int t = x; t <= target; t++)
                ways[t] += ways[t - x];
        return ways[target];
    }

    static int orders(int[] cand, int target) {
        int[] ways = new int[target + 1];
        ways[0] = 1;
        for (int t = 1; t <= target; t++)
            for (int x : cand)
                if (x <= t) ways[t] += ways[t - x];
        return ways[target];
    }

    public static void main(String[] args) {
        int[] c = {2, 3, 6, 7};
        System.out.println(outer(c, 7));
        System.out.println(orders(c, 7));
    }
}
```

```output
2
4
```

```notes
5 = "Candidates outside: each multiset once."
14 = "Totals outside: order now counts, so {2, 2, 3} is worth 3."
```

```python name=counting.py
def candidates_outside(candidates, target):
    ways = [1] + [0] * target
    for x in candidates:
        for t in range(x, target + 1):
            ways[t] += ways[t - x]
    return ways[target]


def totals_outside(candidates, target):
    ways = [1] + [0] * target
    for t in range(1, target + 1):
        ways[t] = sum(ways[t - x] for x in candidates if x <= t)
    return ways[target]


c = [2, 3, 6, 7]
print(candidates_outside(c, 7))
print(totals_outside(c, 7))
```

```output
2
4
```

```notes
3 = "Candidates outside: each multiset once."
11 = "Totals outside: order now counts, so {2, 2, 3} is worth 3."
```

```typescript name=counting.ts
function candidatesOutside(cand: number[], target: number): number {
  const ways = new Array<number>(target + 1).fill(0);
  ways[0] = 1;
  for (const x of cand) {
    for (let t = x; t <= target; t++) ways[t] += ways[t - x];
  }
  return ways[target];
}

function totalsOutside(cand: number[], target: number): number {
  const ways = new Array<number>(target + 1).fill(0);
  ways[0] = 1;
  for (let t = 1; t <= target; t++) {
    for (const x of cand) if (x <= t) ways[t] += ways[t - x];
  }
  return ways[target];
}

const c = [2, 3, 6, 7];
console.log(candidatesOutside(c, 7));
console.log(totalsOutside(c, 7));
```

```output
2
4
```

```notes
4 = "Candidates outside: each multiset once."
14 = "Totals outside: order now counts, so {2, 2, 3} is worth 3."
```

```go name=counting.go
package main

import "fmt"

func candidatesOutside(cand []int, target int) int {
	ways := make([]int, target+1)
	ways[0] = 1
	for _, x := range cand {
		for t := x; t <= target; t++ {
			ways[t] += ways[t-x]
		}
	}
	return ways[target]
}

func totalsOutside(cand []int, target int) int {
	ways := make([]int, target+1)
	ways[0] = 1
	for t := 1; t <= target; t++ {
		for _, x := range cand {
			if x <= t {
				ways[t] += ways[t-x]
			}
		}
	}
	return ways[target]
}

func main() {
	c := []int{2, 3, 6, 7}
	fmt.Println(candidatesOutside(c, 7))
	fmt.Println(totalsOutside(c, 7))
}
```

```output
2
4
```

```notes
8 = "Candidates outside: each multiset once."
19 = "Totals outside: order now counts, so {2, 2, 3} is worth 3."
```

```kotlin name=counting.kt
fun candidatesOutside(cand: IntArray, target: Int): Int {
    val ways = IntArray(target + 1)
    ways[0] = 1
    for (x in cand) {
        for (t in x..target) ways[t] += ways[t - x]
    }
    return ways[target]
}

fun totalsOutside(cand: IntArray, target: Int): Int {
    val ways = IntArray(target + 1)
    ways[0] = 1
    for (t in 1..target) {
        for (x in cand) if (x <= t) ways[t] += ways[t - x]
    }
    return ways[target]
}

fun main() {
    val c = intArrayOf(2, 3, 6, 7)
    println(candidatesOutside(c, 7))
    println(totalsOutside(c, 7))
}
```

```output
2
4
```

```notes
4 = "Candidates outside: each multiset once."
13 = "Totals outside: order now counts, so {2, 2, 3} is worth 3."
```

```panel
kind = "text"
title = "Bridge"
lines = [
  "DP is a bridge: the heap-search-dp master teaches the table.",
]
```
