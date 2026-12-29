+++
title = "Monotonic stack and intervals"
npc = "Haruki, Guardian of the Tatami"
hello = [
  "Every morning I hand out the lessons across the dojo's tatamis.",
  "One lesson ends at 10 and another starts at 10? Same tatami, no fight.",
]
after = "Sort by start and watch who frees up first. The schedule sorts itself out."

[techniques.waiting-stack]
name = "Stack of those waiting"
desc = "Monotonic stack of indices: whoever arrives bigger answers and removes every smaller one from the top."

[techniques.merge-by-start]
name = "Sort by start and merge"
desc = "Sort the intervals by start and extend the block with the larger of the ends while they overlap."

[techniques.end-time-heap]
name = "Heap of room end times"
desc = "Min-heap with the end of each busy room: if the top is ≤ the start, the room freed up; the final size is the number of rooms."
+++

# Who waits for an answer

- The stack holds the indices of those still waiting for a larger value to the right, in decreasing values from bottom to top.
- Whoever arrives larger pops the smaller ones off the top and is their answer. Then it goes in and starts waiting.
- Each index goes in once and comes out at most once: O(n) even with a while inside the for.

## ideia.md

```md
# Who waits for an answer
- A line of people looking ahead: whoever arrives taller answers for every smaller one still waiting.
- The stack holds the **indices** of those waiting, with values decreasing from bottom to top.
- A larger one arrived? Pop the smaller ones off the top, while the `while` holds. Then it goes in and waits.
- Whoever is left at the end has no answer (-1 or 0).
- In the statement: "next greater", "how many days until", "span".
```

```notes
4 = "A while can pop several at once, but each index comes out only once."
```

```panel
kind = "table"
title = "Step by step for [2, 1, 5, 3, 4, 7, 1]"
caption = "The 5 and the 7 knock out two at a time. Even so, each index comes out only once."
header = ["Read", "Stack after (indices)", "Popped, with answer"]
rows = [
  ["2", "[0]", "-"],
  ["1", "[0, 1]", "-"],
  ["5", "[2]", "indices 1 and 0: answer 5"],
  ["3", "[2, 3]", "-"],
  ["4", "[2, 4]", "index 3: answer 4"],
  ["7", "[5]", "indices 4 and 2: answer 7"],
  ["1", "[5, 6]", "-"],
  ["end", "-", "indices 5 and 6: no answer"],
]
```

## Temperatures.java

```java
import java.util.*;

public class Temperatures {
    static int ops = 0; // pushes + pops

    // days until warmer: the stack holds who is waiting
    static int[] waitForWarmer(int[] t) {
        int[] answer = new int[t.length];
        Deque<Integer> stack = new ArrayDeque<>();
        for (int i = 0; i < t.length; i++) {
            while (!stack.isEmpty()
                    && t[stack.peek()] < t[i]) {
                int j = stack.pop();
                answer[j] = i - j;
                ops++;
            }
            stack.push(i);
            ops++;
        }
        return answer;
    }

    public static void main(String[] args) {
        int[] t = {73, 74, 75, 71, 69, 72, 76, 73};
        System.out.println(Arrays.toString(waitForWarmer(t)));
        System.out.println("stack operations: " + ops
            + " (n = " + t.length
            + ", max 2n = " + 2 * t.length + ")");
    }
}
```

```output
[1, 1, 4, 2, 1, 1, 0, 0]
stack operations: 14 (n = 8, max 2n = 16)
```

```notes
9 = "Stack is synchronized and legacy; the Javadoc recommends ArrayDeque, which does not accept null."
14 = "That is why the stack holds the index: the answer is a distance."
```

```rust name=temperatures.rs
// days until warmer: the stack holds who is waiting
fn wait_for_warmer(t: &[i32], ops: &mut usize) -> Vec<usize> {
    let mut answer = vec![0; t.len()];
    let mut stack: Vec<usize> = Vec::new();
    for i in 0..t.len() {
        while let Some(&j) = stack.last()
            && t[j] < t[i]
        {
            stack.pop();
            answer[j] = i - j;
            *ops += 1;
        }
        stack.push(i);
        *ops += 1;
    }
    answer
}

fn main() {
    let t = [73, 74, 75, 71, 69, 72, 76, 73];
    let mut ops = 0; // pushes + pops
    println!("{:?}", wait_for_warmer(&t, &mut ops));
    println!(
        "stack operations: {ops} (n = {}, max 2n = {})",
        t.len(),
        2 * t.len()
    );
}
```

```output
[1, 1, 4, 2, 1, 1, 0, 0]
stack operations: 14 (n = 8, max 2n = 16)
```

```notes
4 = "A `Vec` is the stack: `push` and `pop` at the end are O(1)."
10 = "That is why the stack holds the index: the answer is a distance."
```

```python name=temperatures.py
# days until warmer: the stack holds who is waiting
def wait_for_warmer(t):
    answer = [0] * len(t)
    stack = []
    ops = 0  # pushes + pops
    for i, today in enumerate(t):
        while stack and t[stack[-1]] < today:
            j = stack.pop()
            answer[j] = i - j
            ops += 1
        stack.append(i)
        ops += 1
    return answer, ops


t = [73, 74, 75, 71, 69, 72, 76, 73]
answer, ops = wait_for_warmer(t)
print(answer)
print(f"stack operations: {ops} (n = {len(t)}, max 2n = {2 * len(t)})")
```

```output
[1, 1, 4, 2, 1, 1, 0, 0]
stack operations: 14 (n = 8, max 2n = 16)
```

```notes
4 = "A list is the stack: `append` and `pop` at the end cost amortized O(1)."
11 = "That is why the stack holds the index: the answer is a distance."
```

```go name=temperatures.go
package main

import "fmt"

var ops int // pushes + pops

// days until warmer: the stack holds who is waiting
func waitForWarmer(t []int) []int {
	answer := make([]int, len(t))
	var stack []int
	for i, today := range t {
		for len(stack) > 0 && t[stack[len(stack)-1]] < today {
			j := stack[len(stack)-1]
			stack = stack[:len(stack)-1]
			answer[j] = i - j
			ops++
		}
		stack = append(stack, i)
		ops++
	}
	return answer
}

func main() {
	t := []int{73, 74, 75, 71, 69, 72, 76, 73}
	fmt.Println(waitForWarmer(t))
	fmt.Printf("stack operations: %d (n = %d, max 2n = %d)\n",
		ops, len(t), 2*len(t))
}
```

```output
[1 1 4 2 1 1 0 0]
stack operations: 14 (n = 8, max 2n = 16)
```

```notes
13 = "That is why the stack holds the index: the answer is a distance."
14 = "A slice is the stack: `append` pushes, cutting the end pops."
```

```typescript name=temperatures.ts
let ops = 0; // pushes + pops

// days until warmer: the stack holds who is waiting
function waitForWarmer(t: number[]): number[] {
  const answer = new Array<number>(t.length).fill(0);
  const stack: number[] = [];
  for (let i = 0; i < t.length; i++) {
    while (stack.length > 0 && t[stack[stack.length - 1]] < t[i]) {
      const j = stack.pop()!;
      answer[j] = i - j;
      ops++;
    }
    stack.push(i);
    ops++;
  }
  return answer;
}

const t = [73, 74, 75, 71, 69, 72, 76, 73];
console.log(JSON.stringify(waitForWarmer(t)));
console.log(`stack ops: ${ops} (n = ${t.length}, max 2n = ${2 * t.length})`);
```

```output
[1,1,4,2,1,1,0,0]
stack ops: 14 (n = 8, max 2n = 16)
```

```notes
10 = "That is why the stack holds the index: the answer is a distance."
```

```kotlin name=temperatures.kt
var ops = 0 // pushes + pops

// days until warmer: the stack holds who is waiting
fun waitForWarmer(t: IntArray): IntArray {
    val answer = IntArray(t.size)
    val stack = ArrayDeque<Int>()
    for (i in t.indices) {
        while (stack.isNotEmpty() && t[stack.last()] < t[i]) {
            val j = stack.removeLast()
            answer[j] = i - j
            ops++
        }
        stack.addLast(i)
        ops++
    }
    return answer
}

fun main() {
    val t = intArrayOf(73, 74, 75, 71, 69, 72, 76, 73)
    println(waitForWarmer(t).contentToString())
    println("stack operations: $ops" +
        " (n = ${t.size}, max 2n = ${2 * t.size})")
}
```

```output
[1, 1, 4, 2, 1, 1, 0, 0]
stack operations: 14 (n = 8, max 2n = 16)
```

```notes
6 = "Kotlin's ArrayDeque: addLast(), last() and removeLast() all work on the same end."
13 = "That is why the stack holds the index: the answer is a distance."
```

```ruby name=temperatures.rb
# days until warmer: the stack holds who is waiting
def wait_for_warmer(temps)
  answer = Array.new(temps.size, 0)
  stack = []
  temps.each_with_index do |t, i|
    while stack.any? && temps[stack.last] < t
      j = stack.pop
      answer[j] = i - j
    end
    stack << i
  end
  [answer, (2 * temps.size) - stack.size]
end

temps = [73, 74, 75, 71, 69, 72, 76, 73]
answer, ops = wait_for_warmer(temps)
p answer
puts "stack operations: #{ops} (n = #{temps.size}, max 2n = #{2 * temps.size})"
```

```output
[1, 1, 4, 2, 1, 1, 0, 0]
stack operations: 14 (n = 8, max 2n = 16)
```

```notes
8 = "Indices, because the answer is a distance."
10 = "An Array is the stack."
12 = "At most 2n operations."
```

```csharp name=Temperatures.cs
int[] t = [73, 74, 75, 71, 69, 72, 76, 73];
var (answer, ops) = Wait(t);
Console.WriteLine($"[{string.Join(", ", answer)}]");
Console.WriteLine($"stack operations: {ops} "
    + $"(n = {t.Length}, max 2n = {2 * t.Length})");

// days until warmer: the stack holds who is waiting
static (int[], int) Wait(int[] t)
{
    var answer = new int[t.Length];
    var stack = new Stack<int>();
    var ops = 0; // pushes + pops
    for (var i = 0; i < t.Length; i++)
    {
        while (stack.TryPeek(out var j) && t[j] < t[i])
        {
            stack.Pop();
            answer[j] = i - j;
            ops++;
        }
        stack.Push(i);
        ops++;
    }
    return (answer, ops);
}
```

```output
[1, 1, 4, 2, 1, 1, 0, 0]
stack operations: 14 (n = 8, max 2n = 16)
```

```notes
11 = "Stack<T> is an array-backed stack with no locking: the normal choice for one thread."
21 = "That is why the stack holds the index: the answer is a distance."
```

```panel
kind = "list"
title = "The math"
items = [
  "Each of the n indices goes in once (push) and comes out at most once (pop).",
  "Total: at most **2n** operations, **O(n)** amortized.",
  "O(n) memory in the worst case: in a decreasing array nobody comes out and the stack stays full.",
]
```

## armadilha.java

{{quiz:c1-trap-1}}

# How far the bar extends

- Next smaller calls for an increasing stack: the top bar comes out when a smaller or equal one arrives.
- At the pop both limits are known: right = i, left = the new top (or -1). Area = height x (i - left - 1).
- A bar of height 0 at the end empties the stack. That is n pushes, n pops and n areas: O(n).

## ideia.md

```md
# How far the bar extends
- Looking for a larger one: decreasing stack. Looking for a smaller one (histogram): **increasing** stack.
- The top bar comes out when a smaller or equal one arrives. At that moment both limits are known.
- Right = `i`. Left = the new top after the pop, or -1 if the stack emptied.
- **Area = height x (i - left - 1).**
- A bar of height 0 at the end (`i == n`) empties the stack with no duplicated code.
```

```panel
kind = "flow"
title = "Histogram [2, 1, 5, 6, 2, 3]: index 4 arrives (height 2)"
steps = [
  "Stack before: [1, 2, 3], heights 1, 5, 6",
  "The 6 comes out (index 3)",
  "The 5 comes out (index 2)",
  "Height 1 is not greater than 2: index 4 goes in. Stack [1, 4]",
]
```

## Histogram.java

```java
import java.util.*;

public class Histogram {
    static int largestRectangleArea(int[] h) {
        Deque<Integer> stack = new ArrayDeque<>();
        int best = 0;
        for (int i = 0; i <= h.length; i++) {
            // i == n counts as height 0: empties the stack
            int current = i == h.length ? 0 : h[i];
            while (!stack.isEmpty()
                    && h[stack.peek()] >= current) {
                int height = h[stack.pop()];
                int left =
                    stack.isEmpty() ? -1 : stack.peek();
                best = Math.max(best,
                    height * (i - left - 1));
            }
            stack.push(i);
        }
        return best;
    }

    public static void main(String[] args) {
        System.out.println(largestRectangleArea(
            new int[] {2, 1, 5, 6, 2, 3}));
        System.out.println(largestRectangleArea(
            new int[] {2, 4}));
        System.out.println(largestRectangleArea(
            new int[] {3, 3, 3}));
    }
}
```

```output
10
4
9
```

```notes
9 = "i == n counts as height 0: it knocks out everyone left over."
13 = "The new top is the first smaller bar to the left: the rectangle starts right after it."
```

```rust name=histogram.rs
fn largest_rectangle_area(h: &[usize]) -> usize {
    let mut stack: Vec<usize> = Vec::new();
    let mut best = 0;
    for i in 0..=h.len() {
        // i == n counts as height 0: empties the stack
        let current = if i == h.len() { 0 } else { h[i] };
        while let Some(&top) = stack.last()
            && h[top] >= current
        {
            stack.pop();
            let left = stack.last().map_or(-1, |&l| l as isize);
            let width = (i as isize - left - 1) as usize;
            best = best.max(h[top] * width);
        }
        stack.push(i);
    }
    best
}

fn main() {
    println!("{}", largest_rectangle_area(&[2, 1, 5, 6, 2, 3]));
    println!("{}", largest_rectangle_area(&[2, 4]));
    println!("{}", largest_rectangle_area(&[3, 3, 3]));
}
```

```output
10
4
9
```

```notes
5 = "i == n counts as height 0: it knocks out everyone left over."
11 = "The new top is the first smaller bar to the left: the rectangle starts right after it."
```

```python name=histogram.py
def largest_rectangle_area(h):
    stack = []
    best = 0
    # the extra 0 at the end empties the stack
    for i, current in enumerate([*h, 0]):
        while stack and h[stack[-1]] >= current:
            height = h[stack.pop()]
            left = stack[-1] if stack else -1
            best = max(best, height * (i - left - 1))
        stack.append(i)
    return best


print(largest_rectangle_area([2, 1, 5, 6, 2, 3]))
print(largest_rectangle_area([2, 4]))
print(largest_rectangle_area([3, 3, 3]))
```

```output
10
4
9
```

```notes
5 = "The added 0 is the sentinel: it knocks out everyone left over."
8 = "The new top is the first smaller bar to the left: the rectangle starts right after it."
```

```go name=histogram.go
package main

import "fmt"

func largestRectangleArea(h []int) int {
	var stack []int
	best := 0
	for i := 0; i <= len(h); i++ {
		// i == n counts as height 0: empties the stack
		current := 0
		if i < len(h) {
			current = h[i]
		}
		for len(stack) > 0 && h[stack[len(stack)-1]] >= current {
			height := h[stack[len(stack)-1]]
			stack = stack[:len(stack)-1]
			left := -1
			if len(stack) > 0 {
				left = stack[len(stack)-1]
			}
			best = max(best, height*(i-left-1))
		}
		stack = append(stack, i)
	}
	return best
}

func main() {
	fmt.Println(largestRectangleArea([]int{2, 1, 5, 6, 2, 3}))
	fmt.Println(largestRectangleArea([]int{2, 4}))
	fmt.Println(largestRectangleArea([]int{3, 3, 3}))
}
```

```output
10
4
9
```

```notes
9 = "i == n counts as height 0: it knocks out everyone left over."
19 = "The new top is the first smaller bar to the left: the rectangle starts right after it."
```

```typescript name=histogram.ts
function largestRectangle(h: number[]): number {
  const stack: number[] = [];
  let best = 0;
  for (let i = 0; i <= h.length; i++) {
    // i == n counts as height 0: empties the stack
    const current = i === h.length ? 0 : h[i];
    while (stack.length > 0 && h[stack[stack.length - 1]] >= current) {
      const height = h[stack.pop()!];
      const left = stack.length > 0 ? stack[stack.length - 1] : -1;
      best = Math.max(best, height * (i - left - 1));
    }
    stack.push(i);
  }
  return best;
}

console.log(largestRectangle([2, 1, 5, 6, 2, 3]));
console.log(largestRectangle([2, 4]));
console.log(largestRectangle([3, 3, 3]));
```

```output
10
4
9
```

```notes
6 = "i == n counts as height 0: it knocks out everyone left over."
9 = "The new top is the first smaller bar to the left: the rectangle starts right after it."
```

```kotlin name=histogram.kt
fun largestRectangleArea(h: IntArray): Int {
    val stack = ArrayDeque<Int>()
    var best = 0
    for (i in 0..h.size) {
        // i == n counts as height 0: empties the stack
        val current = if (i == h.size) 0 else h[i]
        while (stack.isNotEmpty() &&
            h[stack.last()] >= current) {
            val height = h[stack.removeLast()]
            val left = stack.lastOrNull() ?: -1
            best = maxOf(best, height * (i - left - 1))
        }
        stack.addLast(i)
    }
    return best
}

fun main() {
    println(largestRectangleArea(
        intArrayOf(2, 1, 5, 6, 2, 3)))
    println(largestRectangleArea(intArrayOf(2, 4)))
    println(largestRectangleArea(intArrayOf(3, 3, 3)))
}
```

```output
10
4
9
```

```notes
6 = "i == n counts as height 0: it knocks out everyone left over."
10 = "The new top is the first smaller bar to the left: the rectangle starts right after it."
```

```ruby name=histogram.rb
def width(stack, pos) = pos - (stack.last || -1) - 1

def largest_rectangle(heights)
  stack = []
  best = 0
  [*heights, 0].each_with_index do |current, i|
    while stack.any? && heights[stack.last] >= current
      height = heights[stack.pop]
      best = [best, height * width(stack, i)].max
    end
    stack << i
  end
  best
end

p largest_rectangle([2, 1, 5, 6, 2, 3])
p largest_rectangle([2, 4])
p largest_rectangle([3, 3, 3])
```

```output
10
4
9
```

```notes
1 = "The new top is the first smaller bar to the left: the rectangle starts right after it."
6 = "A final 0 goes on a copy of the heights: it knocks out everyone left over."
```

```csharp name=Histogram.cs
Console.WriteLine(LargestRectangleArea([2, 1, 5, 6, 2, 3]));
Console.WriteLine(LargestRectangleArea([2, 4]));
Console.WriteLine(LargestRectangleArea([3, 3, 3]));

static int LargestRectangleArea(int[] h)
{
    var stack = new Stack<int>();
    var best = 0;
    for (var i = 0; i <= h.Length; i++)
    {
        // i == n counts as height 0: it empties the stack
        var current = i == h.Length ? 0 : h[i];
        while (stack.Count > 0
            && h[stack.Peek()] >= current)
        {
            var height = h[stack.Pop()];
            var left =
                stack.Count == 0 ? -1 : stack.Peek();
            best = Math.Max(best,
                height * (i - left - 1));
        }
        stack.Push(i);
    }
    return best;
}
```

```output
10
4
9
```

```notes
12 = "i == n counts as height 0: it knocks out everyone left over."
18 = "The new top is the first smaller bar to the left: the rectangle starts right after it."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Sort by start and merge

- Sorted by start, an interval can only overlap the last block of the output.
- It overlaps if current.start <= last.end, and the end becomes the max of the two: sorting by start does not sort the ends.
- Cost O(n log n) from the sort. In Java I use comparingInt (int subtraction overflows). I sort a copy and ask whether touching intervals merge.

## ideia.md

```md
# Sort by start and merge
- The schedule printed in start order: only the last block of the output can overlap the current one.
- It overlaps if `current.start <= last.end`.
- Then the end becomes `max(last.end, current.end)`.
- [1, 10] followed by [2, 3] stays [1, 10].
- Cost: the sort, O(n log n), plus O(n) for the output.
```

```notes
4 = "Sorting by start does not sort the ends."
```

```panel
kind = "table"
title = "The statement says / Think of"
header = ["The statement says", "Think of"]
rows = [
  ["\"Merge the intervals\"", "sort by start"],
  ["\"Insert an interval\"", "sort by start"],
  ["\"How many at the same time\", \"rooms\", \"cars at the peak\"", "heap of ends or +1/-1 (ch. 4)"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## Maintenance.java

```java
import java.util.*;

public class Maintenance {
    // ranges [start, end]
    static int[][] merge(int[][] intervals) {
        int[][] a = intervals.clone();
        Arrays.sort(a,
            Comparator.comparingInt(x -> x[0]));
        List<int[]> out = new ArrayList<>();
        for (int[] iv : a) {
            int[] last =
                out.isEmpty() ? null : out.getLast();
            if (last != null && iv[0] <= last[1])
                last[1] = Math.max(last[1], iv[1]);
            else
                out.add(new int[] {iv[0], iv[1]});
        }
        return out.toArray(new int[0][]);
    }

    public static void main(String[] args) {
        int[][] in = {{8, 10}, {1, 3}, {2, 6}, {15, 18},
                      {17, 20}};
        System.out.println(
            Arrays.deepToString(merge(in)));
        System.out.println("touching "
            + Arrays.deepToString(
                merge(new int[][] {{1, 4}, {4, 5}})));
        System.out.println("contained "
            + Arrays.deepToString(
                merge(new int[][] {{1, 10}, {2, 3}})));
        System.out.println("input: "
            + Arrays.deepToString(in));
    }
}
```

```output
[[1, 6], [8, 10], [15, 20]]
touching [[1, 5]]
contained [[1, 10]]
input: [[8, 10], [1, 3], [2, 6], [15, 18], [17, 20]]
```

```notes
6 = "Arrays.sort reorders the caller's array. Sort a copy."
8 = "comparingInt compares without subtracting. The a[0] - b[0] shortcut overflows the int range with large values of opposite signs."
13 = "<= merges those that touch; with < they stay separate: it is a business decision, ask."
```

```rust name=maintenance.rs
// ranges [start, end]
fn merge(intervals: &[[i32; 2]]) -> Vec<[i32; 2]> {
    let mut a = intervals.to_vec();
    a.sort_by_key(|x| x[0]);
    let mut out: Vec<[i32; 2]> = Vec::new();
    for iv in a {
        match out.last_mut() {
            Some(last) if iv[0] <= last[1] => last[1] = last[1].max(iv[1]),
            _ => out.push(iv),
        }
    }
    out
}

fn main() {
    let input = [[8, 10], [1, 3], [2, 6], [15, 18], [17, 20]];
    println!("{:?}", merge(&input));
    println!("touching {:?}", merge(&[[1, 4], [4, 5]]));
    println!("contained {:?}", merge(&[[1, 10], [2, 3]]));
    println!("input: {:?}", input);
}
```

```output
[[1, 6], [8, 10], [15, 20]]
touching [[1, 5]]
contained [[1, 10]]
input: [[8, 10], [1, 3], [2, 6], [15, 18], [17, 20]]
```

```notes
3 = "`sort_by_key` needs `&mut`: sort a copy."
4 = "It compares the keys with `Ord`: there is no `a[0] - b[0]` to overflow."
8 = "<= merges those that touch; with < they stay separate: it is a business decision, ask."
```

```python name=maintenance.py
# ranges [start, end]
def merge(intervals):
    out = []
    for start, end in sorted(intervals):
        if out and start <= out[-1][1]:
            out[-1][1] = max(out[-1][1], end)
        else:
            out.append([start, end])
    return out


jobs = [[8, 10], [1, 3], [2, 6], [15, 18], [17, 20]]
print(merge(jobs))
print("touching", merge([[1, 4], [4, 5]]))
print("contained", merge([[1, 10], [2, 3]]))
print("input:", jobs)
```

```output
[[1, 6], [8, 10], [15, 20]]
touching [[1, 5]]
contained [[1, 10]]
input: [[8, 10], [1, 3], [2, 6], [15, 18], [17, 20]]
```

```notes
4 = "`sorted` returns a new list, so the caller's order stays. It compares the pairs without subtracting."
5 = "<= merges those that touch; with < they stay separate: it is a business decision, ask."
```

```go name=maintenance.go
package main

import (
	"cmp"
	"fmt"
	"slices"
)

// ranges [start, end]
func merge(intervals [][2]int) [][2]int {
	a := slices.Clone(intervals)
	slices.SortFunc(a, func(x, y [2]int) int {
		return cmp.Compare(x[0], y[0])
	})
	var out [][2]int
	for _, iv := range a {
		if n := len(out); n > 0 && iv[0] <= out[n-1][1] {
			out[n-1][1] = max(out[n-1][1], iv[1])
		} else {
			out = append(out, iv)
		}
	}
	return out
}

func main() {
	in := [][2]int{{8, 10}, {1, 3}, {2, 6}, {15, 18}, {17, 20}}
	fmt.Println(merge(in))
	fmt.Println("touching", merge([][2]int{{1, 4}, {4, 5}}))
	fmt.Println("contained", merge([][2]int{{1, 10}, {2, 3}}))
	fmt.Println("input:", in)
}
```

```output
[[1 6] [8 10] [15 20]]
touching [[1 5]]
contained [[1 10]]
input: [[8 10] [1 3] [2 6] [15 18] [17 20]]
```

```notes
11 = "`slices.SortFunc` sorts in place and would reorder the caller's slice. Sort a copy."
13 = "`cmp.Compare` compares without subtracting, so large values of opposite signs cannot wrap around."
17 = "<= merges those that touch; with < they stay separate: it is a business decision, ask."
```

```typescript name=maintenance.ts
type Range = [start: number, end: number];

function merge(ranges: Range[]): Range[] {
  const order = ranges.toSorted((a, b) => a[0] - b[0]);
  const out: Range[] = [];
  for (const [start, end] of order) {
    const last = out.at(-1);
    if (last && start <= last[1]) last[1] = Math.max(last[1], end);
    else out.push([start, end]);
  }
  return out;
}

const input: Range[] = [[8, 10], [1, 3], [2, 6], [15, 18], [17, 20]];
console.log(JSON.stringify(merge(input)));
console.log("touching", JSON.stringify(merge([[1, 4], [4, 5]])));
console.log("contained", JSON.stringify(merge([[1, 10], [2, 3]])));
console.log("input:", JSON.stringify(input));
```

```output
[[1,6],[8,10],[15,20]]
touching [[1,5]]
contained [[1,10]]
input: [[8,10],[1,3],[2,6],[15,18],[17,20]]
```

```notes
1 = "Only a type: the tuple is a plain array at run time."
4 = "`toSorted` copies and sorts. A `number` does not wrap on subtraction like a 32-bit int."
8 = "<= merges those that touch; with < they stay separate: it is a business decision, ask."
```

```kotlin name=maintenance.kt
// ranges from .first to .second
fun merge(intervals: List<Pair<Int, Int>>): List<Pair<Int, Int>> {
    val out = mutableListOf<Pair<Int, Int>>()
    for (next in intervals.sortedBy { it.first }) {
        val last = out.lastOrNull()
        if (last != null && next.first <= last.second)
            out[out.lastIndex] =
                last.first to maxOf(last.second, next.second)
        else
            out.add(next)
    }
    return out
}

fun show(ranges: List<Pair<Int, Int>>) =
    ranges.map { (s, e) -> "$s-$e" }.toString()

fun main() {
    val input = listOf(
        8 to 10, 1 to 3, 2 to 6, 15 to 18, 17 to 20)
    println(show(merge(input)))
    println("touching ${show(merge(listOf(1 to 4, 4 to 5)))}")
    println("contained ${show(merge(listOf(1 to 10, 2 to 3)))}")
    println("input: ${show(input)}")
}
```

```output
[1-6, 8-10, 15-20]
touching [1-5]
contained [1-10]
input: [8-10, 1-3, 2-6, 15-18, 17-20]
```

```notes
4 = "sortedBy returns a sorted copy, so the caller's list keeps its order, and compares the keys without subtracting."
6 = "<= merges those that touch; with < they stay separate: it is a business decision, ask."
```

```ruby name=maintenance.rb
# ranges [start, end]
def merge(intervals)
  out = []
  intervals.sort_by(&:first).each do |from, to|
    block = out.last
    if block && from <= block[1]
      block[1] = [block[1], to].max
    else
      out << [from, to]
    end
  end
  out
end

input = [[8, 10], [1, 3], [2, 6], [15, 18], [17, 20]]
p merge(input)
puts "touching #{merge([[1, 4], [4, 5]])}"
puts "contained #{merge([[1, 10], [2, 3]])}"
puts "input: #{input}"
```

```output
[[1, 6], [8, 10], [15, 20]]
touching [[1, 5]]
contained [[1, 10]]
input: [[8, 10], [1, 3], [2, 6], [15, 18], [17, 20]]
```

```notes
4 = "sort_by returns a new array: the caller's array stays as it was."
6 = "<= merges those that touch; with < they stay separate: it is a business decision, ask."
9 = "A new pair: changing the block later does not change the input."
```

```csharp name=Maintenance.cs
int[][] input = [[8, 10], [1, 3], [2, 6], [15, 18],
    [17, 20]];
Console.WriteLine(Text(Merge(input)));
Console.WriteLine("touching "
    + Text(Merge([[1, 4], [4, 5]])));
Console.WriteLine("contained "
    + Text(Merge([[1, 10], [2, 3]])));
Console.WriteLine("input: " + Text(input));

static string Text(int[][] m) => "["
    + string.Join(", ", m.Select(x => $"[{x[0]}, {x[1]}]"))
    + "]";

// ranges [start, end]
static int[][] Merge(int[][] intervals)
{
    int[][] a = [.. intervals];
    Array.Sort(a, (x, y) => x[0].CompareTo(y[0]));
    var result = new List<int[]>();
    foreach (var iv in a)
    {
        if (result.Count > 0 && iv[0] <= result[^1][1])
            result[^1][1] = Math.Max(result[^1][1], iv[1]);
        else
            result.Add([iv[0], iv[1]]);
    }
    return [.. result];
}
```

```output
[[1, 6], [8, 10], [15, 20]]
touching [[1, 5]]
contained [[1, 10]]
input: [[8, 10], [1, 3], [2, 6], [15, 18], [17, 20]]
```

```notes
17 = "Array.Sort reorders the array it gets, which is the caller's. Sort a copy."
18 = "CompareTo compares without subtracting. The x[0] - y[0] shortcut overflows the int range with large values of opposite signs."
22 = "<= merges those that touch; with < they stay separate: it is a business decision, ask."
```

```panel
kind = "text"
title = "Where this shows up"
lines = [
  "A status panel shows \"unavailable from 02:00 to 04:30\" instead of five maintenance lines.",
]
```

```panel
kind = "list"
title = "In production"
items = [
  "`ORDER BY start` in the database already returns sorted data: the merge becomes a single pass.",
]
```

# How many rooms at the same time

- "How many at the same time" is the peak overlap: I sort by start and keep each busy room's end in a min-heap.
- If the smallest end is <= the meeting's start, the room freed up: take that end out. Always put the current end in. The heap size is the answer: O(n log n).
- The heap only answers "which end is smallest?": two sorted arrays or +1/-1 events work just as well.
- In production, checking and then writing races between requests: the rule lives in the database.

## ideia.md

```md
# How many rooms at the same time
- The receptionist only asks: "has any room freed up?"
- Heap with the end of each busy room. The top is the one that frees up first.
- Top <= the meeting's start? It freed up: reuse it. Otherwise, the heap grows.
- Convention [start, end): whoever ends at 10 frees the room for whoever starts at 10.
- Without a heap: starts and ends in two sorted arrays, two pointers.
```

```panel
kind = "flow"
title = "Heap for [[0, 30], [5, 10], [15, 20], [10, 15]]"
steps = [
  "{30}",
  "{10, 30}",
  "{15, 30}",
  "{20, 30}",
  "Final size: 2 rooms",
]
```

## Tatamis.java

```java
import java.util.*;

public class Tatamis {
    // heap with the end of each lesson in progress
    static int tatamis(int[][] lessons) {
        int[][] a = lessons.clone();
        Arrays.sort(a,
            Comparator.comparingInt(x -> x[0]));
        var ends = new PriorityQueue<Integer>();
        for (int[] x : a) {
            if (!ends.isEmpty() && ends.peek() <= x[0])
                ends.poll(); // the one that frees first has freed
            ends.offer(x[1]);
        }
        return ends.size();
    }

    // without a heap: starts and ends in sorted arrays
    static int minRoomsTwoArrays(int[][] iv) {
        int n = iv.length;
        int[] starts = new int[n], ends = new int[n];
        for (int i = 0; i < n; i++) {
            starts[i] = iv[i][0];
            ends[i] = iv[i][1];
        }
        Arrays.sort(starts);
        Arrays.sort(ends);
        int rooms = 0, j = 0;
        for (int s : starts) {
            if (s >= ends[j]) j++;
            else rooms++;
        }
        return rooms;
    }

    public static void main(String[] args) {
        int[][] lessons = {{0, 30}, {5, 10}, {15, 20},
                           {10, 15}};
        System.out.println("tatamis: " + tatamis(lessons));
        int[][] touching = {{1, 5}, {5, 9}};
        System.out.println("touching: "
            + tatamis(touching));
        System.out.println("two arrays: "
            + minRoomsTwoArrays(lessons));
    }
}
```

```output
tatamis: 2
touching: 1
two arrays: 2
```

```notes
11 = "The room that frees first has already freed: reuse it."
30 = "It does not matter which meeting ended at ends[j], only that one did."
```

```rust name=tatamis.rs
use std::cmp::Reverse;
use std::collections::BinaryHeap;

// heap with the end of each lesson in progress
fn tatamis(lessons: &[[i32; 2]]) -> usize {
    let mut a = lessons.to_vec();
    a.sort_by_key(|x| x[0]);
    let mut ends = BinaryHeap::new();
    for [start, end] in a {
        if let Some(&Reverse(first)) = ends.peek()
            && first <= start
        {
            ends.pop(); // the one that frees first has freed
        }
        ends.push(Reverse(end));
    }
    ends.len()
}

// without a heap: starts and ends in sorted arrays
fn min_rooms_two_arrays(iv: &[[i32; 2]]) -> usize {
    let mut starts: Vec<i32> = iv.iter().map(|x| x[0]).collect();
    let mut ends: Vec<i32> = iv.iter().map(|x| x[1]).collect();
    starts.sort();
    ends.sort();
    let (mut rooms, mut j) = (0, 0);
    for s in starts {
        if s >= ends[j] {
            j += 1;
        } else {
            rooms += 1;
        }
    }
    rooms
}

fn main() {
    let lessons = [[0, 30], [5, 10], [15, 20], [10, 15]];
    println!("tatamis: {}", tatamis(&lessons));
    println!("touching: {}", tatamis(&[[1, 5], [5, 9]]));
    println!("two arrays: {}", min_rooms_two_arrays(&lessons));
}
```

```output
tatamis: 2
touching: 1
two arrays: 2
```

```notes
8 = "`BinaryHeap` is a max-heap: `Reverse` turns it into a min-heap."
13 = "The room that frees first has already freed: reuse it."
```

```python name=tatamis.py
import heapq


# heap with the end of each lesson in progress
def tatamis(lessons):
    ends = []
    for start, end in sorted(lessons):
        if ends and ends[0] <= start:
            heapq.heappop(ends)  # the one that frees first has freed
        heapq.heappush(ends, end)
    return len(ends)


# without a heap: starts and ends in sorted lists
def min_rooms_two_lists(lessons):
    starts = sorted(start for start, _ in lessons)
    ends = sorted(end for _, end in lessons)
    rooms = j = 0
    for s in starts:
        if s >= ends[j]:
            j += 1
        else:
            rooms += 1
    return rooms


lessons = [(0, 30), (5, 10), (15, 20), (10, 15)]
print("tatamis:", tatamis(lessons))
print("touching:", tatamis([(1, 5), (5, 9)]))
print("two lists:", min_rooms_two_lists(lessons))
```

```output
tatamis: 2
touching: 1
two lists: 2
```

```notes
1 = "`heapq` turns a plain list into a min-heap: the smallest end is at index 0."
9 = "The room that frees first has already freed: reuse it."
```

```go name=tatamis.go
package main

import (
	"cmp"
	"container/heap"
	"fmt"
	"slices"
	"sort"
)

type endHeap struct{ sort.IntSlice } // Len, Less, Swap

func (h *endHeap) Push(x any) {
	h.IntSlice = append(h.IntSlice, x.(int))
}

func (h *endHeap) Pop() any {
	n := len(h.IntSlice) - 1
	x := h.IntSlice[n]
	h.IntSlice = h.IntSlice[:n]
	return x
}

// heap with the end of each lesson in progress
func tatamis(lessons [][2]int) int {
	a := slices.Clone(lessons)
	slices.SortFunc(a, func(x, y [2]int) int {
		return cmp.Compare(x[0], y[0])
	})
	ends := &endHeap{}
	for _, x := range a {
		if ends.Len() > 0 && ends.IntSlice[0] <= x[0] {
			heap.Pop(ends) // the one that frees first has freed
		}
		heap.Push(ends, x[1])
	}
	return ends.Len()
}

// without a heap: starts and ends in sorted slices
func minRoomsTwoSlices(iv [][2]int) int {
	var starts, ends []int
	for _, x := range iv {
		starts = append(starts, x[0])
		ends = append(ends, x[1])
	}
	slices.Sort(starts)
	slices.Sort(ends)
	rooms, j := 0, 0
	for _, s := range starts {
		if s >= ends[j] {
			j++
		} else {
			rooms++
		}
	}
	return rooms
}

func main() {
	lessons := [][2]int{{0, 30}, {5, 10}, {15, 20}, {10, 15}}
	fmt.Println("tatamis:", tatamis(lessons))
	fmt.Println("touching:", tatamis([][2]int{{1, 5}, {5, 9}}))
	fmt.Println("two slices:", minRoomsTwoSlices(lessons))
}
```

```output
tatamis: 2
touching: 1
two slices: 2
```

```notes
11 = "`container/heap` needs five methods; index 0 is the smallest."
33 = "The room that frees first has already freed: reuse it."
51 = "Which meeting ended does not matter."
```

```typescript name=tatamis.ts
// min-heap: JavaScript has no built-in one
function insert(h: number[], v: number): void {
  let i = h.push(v) - 1;
  for (let up = (i - 1) >> 1; i > 0 && h[up] > v; up = (i - 1) >> 1) {
    h[i] = h[up];
    i = up;
  }
  h[i] = v;
}

function removeMin(h: number[]): void {
  const v = h.pop()!;
  if (h.length === 0) return;
  let i = 0;
  for (let c = 1; c < h.length; c = 2 * i + 1) {
    if (c + 1 < h.length && h[c + 1] < h[c]) c++;
    if (h[c] >= v) break;
    h[i] = h[c];
    i = c;
  }
  h[i] = v;
}

type Lesson = [start: number, end: number];

function tatamis(lessons: Lesson[]): number {
  const ends: number[] = [];
  for (const [start, end] of lessons.toSorted((a, b) => a[0] - b[0])) {
    if (ends.length > 0 && ends[0] <= start) removeMin(ends);
    insert(ends, end);
  }
  return ends.length;
}

// without a heap: starts and ends in sorted arrays
function twoArrays(lessons: Lesson[]): number {
  const starts = lessons.map((a) => a[0]).sort((a, b) => a - b);
  const ends = lessons.map((a) => a[1]).sort((a, b) => a - b);
  let rooms = 0;
  let j = 0;
  for (const s of starts) {
    if (s >= ends[j]) j++;
    else rooms++;
  }
  return rooms;
}

const lessons: Lesson[] = [[0, 30], [5, 10], [15, 20], [10, 15]];
console.log("tatamis:", tatamis(lessons));
console.log("touching:", tatamis([[1, 5], [5, 9]]));
console.log("two arrays:", twoArrays(lessons));
```

```output
tatamis: 2
touching: 1
two arrays: 2
```

```notes
2 = "Lifts the new value until its parent is not larger: index 0 holds the smallest."
29 = "The room that frees first has already freed: reuse it."
42 = "It does not matter which meeting ended at ends[j], only that one did."
```

```kotlin name=tatamis.kt
import java.util.PriorityQueue

// heap with the end of each lesson in progress
fun tatamis(lessons: List<Pair<Int, Int>>): Int {
    val ends = PriorityQueue<Int>()
    for ((start, end) in lessons.sortedBy { it.first }) {
        if (ends.isNotEmpty() && ends.peek() <= start)
            ends.poll() // the one that frees first has freed
        ends.offer(end)
    }
    return ends.size
}

// without a heap: starts and ends in sorted arrays
fun minRoomsTwoArrays(iv: List<Pair<Int, Int>>): Int {
    val starts = iv.map { it.first }.sorted()
    val ends = iv.map { it.second }.sorted()
    var rooms = 0
    var j = 0
    for (s in starts) {
        if (s >= ends[j]) j++ else rooms++
    }
    return rooms
}

fun main() {
    val lessons = listOf(0 to 30, 5 to 10, 15 to 20, 10 to 15)
    println("tatamis: ${tatamis(lessons)}")
    println("touching: ${tatamis(listOf(1 to 5, 5 to 9))}")
    println("two arrays: ${minRoomsTwoArrays(lessons)}")
}
```

```output
tatamis: 2
touching: 1
two arrays: 2
```

```notes
8 = "The room that frees first has already freed: reuse it."
21 = "It does not matter which meeting ended at ends[j], only that one did."
```

```ruby name=tatamis.rb
class MinHeap
  def initialize(&rank)
    @rank = rank
    @items = []
  end

  def size = @items.size
  def peek = @items.first

  def push(item)
    @items << item
    rise(size - 1)
    self
  end

  def pop
    return if @items.empty?

    swap(0, size - 1)
    top = @items.pop
    sink(0)
    top
  end

  private

  def rise(pos)
    parent = (pos - 1) / 2
    return unless pos.positive? && less?(pos, parent)

    swap(pos, parent)
    rise(parent)
  end

  def sink(pos)
    child = [(2 * pos) + 1, (2 * pos) + 2].select { it < size }
                                          .min_by { @rank.call(@items[it]) }
    return unless child && less?(child, pos)

    swap(pos, child)
    sink(child)
  end

  def less?(one, other)
    @rank.call(@items[one]) < @rank.call(@items[other])
  end

  def swap(one, other)
    @items[one], @items[other] = @items[other], @items[one]
  end
end

# heap with the end of each lesson in progress
def mats(lessons)
  ends = MinHeap.new { it }
  lessons.sort_by(&:first).each do |from, to|
    ends.pop if ends.size.positive? && ends.peek <= from
    ends.push(to)
  end
  ends.size
end

# without a heap: starts and ends in sorted arrays
def two_arrays(lessons)
  starts, ends = lessons.transpose.map(&:sort)
  rooms = j = 0
  starts.each do |s|
    s >= ends[j] ? j += 1 : rooms += 1
  end
  rooms
end

lessons = [[0, 30], [5, 10], [15, 20], [10, 15]]
puts "mats: #{mats(lessons)}"
puts "touching: #{mats([[1, 5], [5, 9]])}"
puts "two arrays: #{two_arrays(lessons)}"
```

```output
mats: 2
touching: 1
two arrays: 2
```

```notes
57 = "The mat that frees first has already freed: reuse it."
68 = "It does not matter which lesson ended at ends[j], only that one did."
```

```csharp name=Tatamis.cs
int[][] classes = [[0, 30], [5, 10], [15, 20],
    [10, 15]];
Console.WriteLine($"tatamis: {Tatamis(classes)}");
int[][] touching = [[1, 5], [5, 9]];
Console.WriteLine($"touching: {Tatamis(touching)}");
Console.WriteLine($"two arrays: {MinRoomsTwoArrays(classes)}");

// heap with the end of each running class
static int Tatamis(int[][] classes)
{
    int[][] a = [.. classes];
    Array.Sort(a, (x, y) => x[0].CompareTo(y[0]));
    var ends = new PriorityQueue<int, int>();
    foreach (var x in a)
    {
        if (ends.Count > 0 && ends.Peek() <= x[0])
            ends.Dequeue();
        ends.Enqueue(x[1], x[1]);
    }
    return ends.Count;
}

// no heap: starts and ends in sorted arrays
static int MinRoomsTwoArrays(int[][] iv)
{
    int[] starts = [.. iv.Select(x => x[0])];
    int[] ends = [.. iv.Select(x => x[1])];
    Array.Sort(starts);
    Array.Sort(ends);
    int rooms = 0, j = 0;
    foreach (var s in starts)
    {
        if (s >= ends[j]) j++;
        else rooms++;
    }
    return rooms;
}
```

```output
tatamis: 2
touching: 1
two arrays: 2
```

```notes
17 = "The room that frees first has already freed: reuse it."
33 = "It does not matter which meeting ended at ends[j], only that one did."
```

## incidente-reserva.log

{{quiz:c4-incident-1}}

# Deeper: what the interviewer digs into

- Circular: 2n passes with i % n, and only the 1st pass pushes. With <= in the while, an equal value also answers.
- On a stream, each stack item carries (price, span). To return which room, two heaps.
- Bookings all day: an ordered map per room (in Java, TreeMap). Only the database prevents the race.

## Span.java

```java
import java.util.*;

public class Span {
    static int[] nextGreaterCircular(int[] nums) {
        int n = nums.length;
        int[] answer = new int[n];
        Arrays.fill(answer, -1);
        Deque<Integer> stack = new ArrayDeque<>();
        for (int i = 0; i < 2 * n; i++) {
            int v = nums[i % n];
            while (!stack.isEmpty()
                    && nums[stack.peek()] < v)
                answer[stack.pop()] = v;
            if (i < n) stack.push(i);
        }
        return answer;
    }

    static class StockSpanner {
        private final Deque<int[]> stack =
            new ArrayDeque<>(); // {price, span}

        int next(int price) {
            int span = 1;
            while (!stack.isEmpty()
                    && stack.peek()[0] <= price)
                span += stack.pop()[1];
            stack.push(new int[] {price, span});
            return span;
        }
    }

    public static void main(String[] args) {
        var s = new StockSpanner();
        var sb = new StringBuilder("spans:");
        int[] prices = {100, 80, 60, 70, 60, 75, 85};
        for (int p : prices)
            sb.append(' ').append(s.next(p));
        System.out.println(sb);
        System.out.println("circular: " + Arrays.toString(
            nextGreaterCircular(new int[] {1, 2, 1})));
    }
}
```

```output
spans: 1 1 1 2 1 4 6
circular: [2, -1, 2]
```

```notes
14 = "Only the 1st pass pushes: each index still goes in once."
26 = "Here <= is on purpose: the span counts days that are smaller OR EQUAL."
27 = "The days it used to cover are also covered by the new one."
```

```rust name=span.rs
fn next_greater_circular(nums: &[i32]) -> Vec<i32> {
    let n = nums.len();
    let mut answer = vec![-1; n];
    let mut stack: Vec<usize> = Vec::new();
    for i in 0..2 * n {
        let v = nums[i % n];
        while let Some(&top) = stack.last()
            && nums[top] < v
        {
            stack.pop();
            answer[top] = v;
        }
        if i < n {
            stack.push(i);
        }
    }
    answer
}

struct StockSpanner {
    stack: Vec<(i32, i32)>, // (price, span)
}

impl StockSpanner {
    fn next(&mut self, price: i32) -> i32 {
        let mut span = 1;
        while let Some(&(p, s)) = self.stack.last()
            && p <= price
        {
            span += s;
            self.stack.pop();
        }
        self.stack.push((price, span));
        span
    }
}

fn main() {
    let mut s = StockSpanner { stack: Vec::new() };
    let mut line = String::from("spans:");
    for p in [100, 80, 60, 70, 60, 75, 85] {
        line += &format!(" {}", s.next(p));
    }
    println!("{line}");
    println!("circular: {:?}", next_greater_circular(&[1, 2, 1]));
}
```

```output
spans: 1 1 1 2 1 4 6
circular: [2, -1, 2]
```

```notes
13 = "Only the 1st pass pushes: each index still goes in once."
28 = "Here <= is on purpose: the span counts days that are smaller OR EQUAL."
30 = "The days it used to cover are also covered by the new one."
```

```python name=span.py
def next_greater_circular(nums):
    n = len(nums)
    answer = [-1] * n
    stack = []
    for i in range(2 * n):
        v = nums[i % n]
        while stack and nums[stack[-1]] < v:
            answer[stack.pop()] = v
        if i < n:
            stack.append(i)
    return answer


class StockSpanner:
    def __init__(self):
        self.stack = []  # (price, span)

    def next(self, price):
        span = 1
        while self.stack and self.stack[-1][0] <= price:
            span += self.stack.pop()[1]
        self.stack.append((price, span))
        return span


s = StockSpanner()
print("spans:", *[s.next(p) for p in [100, 80, 60, 70, 60, 75, 85]])
print("circular:", next_greater_circular([1, 2, 1]))
```

```output
spans: 1 1 1 2 1 4 6
circular: [2, -1, 2]
```

```notes
9 = "Only the 1st pass pushes: each index still goes in once."
20 = "Here <= is on purpose: the span counts days that are smaller OR EQUAL."
21 = "The days it used to cover are also covered by the new one."
```

```go name=span.go
package main

import "fmt"

func nextGreaterCircular(nums []int) []int {
	n := len(nums)
	answer := make([]int, n)
	for i := range answer {
		answer[i] = -1
	}
	var stack []int
	for i := range 2 * n {
		v := nums[i%n]
		for len(stack) > 0 && nums[stack[len(stack)-1]] < v {
			answer[stack[len(stack)-1]] = v
			stack = stack[:len(stack)-1]
		}
		if i < n {
			stack = append(stack, i)
		}
	}
	return answer
}

type day struct{ price, span int }

type StockSpanner struct{ stack []day }

func (s *StockSpanner) Next(price int) int {
	span := 1
	for len(s.stack) > 0 && s.stack[len(s.stack)-1].price <= price {
		span += s.stack[len(s.stack)-1].span
		s.stack = s.stack[:len(s.stack)-1]
	}
	s.stack = append(s.stack, day{price, span})
	return span
}

func main() {
	var s StockSpanner
	fmt.Print("spans:")
	for _, p := range []int{100, 80, 60, 70, 60, 75, 85} {
		fmt.Print(" ", s.Next(p))
	}
	fmt.Println()
	fmt.Println("circular:", nextGreaterCircular([]int{1, 2, 1}))
}
```

```output
spans: 1 1 1 2 1 4 6
circular: [2 -1 2]
```

```notes
18 = "Only the 1st pass pushes: each index still goes in once."
31 = "Here <= is on purpose: the span counts days that are smaller OR EQUAL."
32 = "The days it used to cover are also covered by the new one."
```

```typescript name=span.ts
function nextGreaterCircular(nums: number[]): number[] {
  const n = nums.length;
  const answer = new Array<number>(n).fill(-1);
  const stack: number[] = [];
  for (let i = 0; i < 2 * n; i++) {
    const v = nums[i % n];
    while (stack.length > 0 && nums[stack[stack.length - 1]] < v) {
      answer[stack.pop()!] = v;
    }
    if (i < n) stack.push(i);
  }
  return answer;
}

class Spanner {
  #stack: { price: number; span: number }[] = [];

  next(price: number): number {
    let span = 1;
    while (this.#stack.length > 0 && this.#stack.at(-1)!.price <= price) {
      span += this.#stack.pop()!.span;
    }
    this.#stack.push({ price, span });
    return span;
  }
}

const s = new Spanner();
const prices = [100, 80, 60, 70, 60, 75, 85];
console.log("spans:", prices.map((p) => s.next(p)).join(" "));
console.log("circular:", nextGreaterCircular([1, 2, 1]));
```

```output
spans: 1 1 1 2 1 4 6
circular: [ 2, -1, 2 ]
```

```notes
10 = "Only the 1st pass pushes: each index still goes in once."
16 = "`#` is truly private at run time; the item type is erased."
20 = "Here <= is on purpose: the span counts days that are smaller OR EQUAL."
21 = "The days it used to cover are also covered by the new one."
```

```kotlin name=span.kt
fun nextGreaterCircular(nums: IntArray): IntArray {
    val n = nums.size
    val answer = IntArray(n) { -1 }
    val stack = ArrayDeque<Int>()
    for (i in 0 until 2 * n) {
        val v = nums[i % n]
        while (stack.isNotEmpty() && nums[stack.last()] < v)
            answer[stack.removeLast()] = v
        if (i < n) stack.addLast(i)
    }
    return answer
}

class StockSpanner {
    // price to span
    private val stack = ArrayDeque<Pair<Int, Int>>()

    fun next(price: Int): Int {
        var span = 1
        while (stack.isNotEmpty() &&
            stack.last().first <= price)
            span += stack.removeLast().second
        stack.addLast(price to span)
        return span
    }
}

fun main() {
    val s = StockSpanner()
    val spans = listOf(100, 80, 60, 70, 60, 75, 85)
        .map { s.next(it) }
    println("spans: ${spans.joinToString(" ")}")
    val circle = nextGreaterCircular(intArrayOf(1, 2, 1))
    println("circular: ${circle.contentToString()}")
}
```

```output
spans: 1 1 1 2 1 4 6
circular: [2, -1, 2]
```

```notes
9 = "Only the 1st pass pushes: each index still goes in once."
21 = "Here <= is on purpose: the span counts days that are smaller OR EQUAL."
22 = "The days it used to cover are also covered by the new one."
```

```ruby name=span.rb
def next_greater_circular(nums)
  n = nums.size
  answer = Array.new(n, -1)
  stack = []
  (2 * n).times do |i|
    v = nums[i % n]
    answer[stack.pop] = v while stack.any? && nums[stack.last] < v
    stack << i if i < n
  end
  answer
end

class StockSpanner
  def initialize
    @stack = [] # [price, span] pairs
  end

  def next_span(price)
    span = 1
    span += @stack.pop[1] while @stack.any? && @stack.last[0] <= price
    @stack << [price, span]
    span
  end
end

spanner = StockSpanner.new
spans = [100, 80, 60, 70, 60, 75, 85].map { spanner.next_span(it) }
puts "spans: #{spans.join(" ")}"
puts "circular: #{next_greater_circular([1, 2, 1])}"
```

```output
spans: 1 1 1 2 1 4 6
circular: [2, -1, 2]
```

```notes
8 = "Only the 1st pass pushes: each index still goes in once."
20 = "<= on purpose: the span counts days smaller OR EQUAL. The days the popped entry covered are also covered by the new one."
```

```csharp name=Span.cs
var s = new StockSpanner();
int[] prices = [100, 80, 60, 70, 60, 75, 85];
var spans = prices.Select(s.Next).ToArray();
Console.WriteLine("spans: " + string.Join(" ", spans));
Console.WriteLine("circular: ["
    + string.Join(", ", NextGreaterCircular([1, 2, 1])) + "]");

static int[] NextGreaterCircular(int[] nums)
{
    var n = nums.Length;
    var answer = new int[n];
    Array.Fill(answer, -1);
    var stack = new Stack<int>();
    for (var i = 0; i < 2 * n; i++)
    {
        var v = nums[i % n];
        while (stack.TryPeek(out var j) && nums[j] < v)
            answer[stack.Pop()] = v;
        if (i < n) stack.Push(i);
    }
    return answer;
}

class StockSpanner
{
    private readonly Stack<(int Price, int Span)> stack = new();

    public int Next(int price)
    {
        var span = 1;
        while (stack.TryPeek(out var top)
            && top.Price <= price)
            span += stack.Pop().Span;
        stack.Push((price, span));
        return span;
    }
}
```

```output
spans: 1 1 1 2 1 4 6
circular: [2, -1, 2]
```

```notes
19 = "Only the 1st pass pushes: each index still goes in once."
32 = "Here <= is on purpose: the span counts days that are smaller OR EQUAL."
33 = "The days it used to cover are also covered by the new one."
```

## ideia.md

```md
# What comes after the base problem
- **Circular:** `i` from 0 to 2n - 1 with `i % n`. Only the 1st pass pushes; the 2nd only pops those who find a larger one at the start of the array.
- **< or <=:** the only line that decides the repeated values.
- **Stream:** the stack holds (price, span). Whoever comes out adds its span to the new one.
- **Which room:** two heaps, free ones by number and busy ones by (end, number).
- **Bookings:** per room, in start order; neighbors found in O(log n).
```

```panel
kind = "table"
title = "They ask / You answer in one sentence"
header = ["They ask", "You answer"]
rows = [
  ["Can you do it without a heap?", "Starts and ends in two sorted arrays and two pointers."],
  ["Which room does each meeting get?", "Two heaps: free ones by number, busy ones by (end, number)."],
  ["And in a booking system?", "Per room, look at the neighbors in start order; the rule stays in the database."],
  ["And merging on a stream?", "Blocks in start order (in Java, a TreeMap); merge only the affected neighbors."],
]
```

## Schedule.java

```java
import java.util.*;

public class Schedule {
    // one room: start -> end, in minutes
    static boolean book(
            TreeMap<Integer, Integer> room,
            int s, int e) {
        var before = room.floorEntry(s);
        if (before != null && before.getValue() > s)
            return false;
        var after = room.ceilingEntry(s);
        if (after != null && after.getKey() < e)
            return false;
        room.put(s, e);
        return true;
    }

    static String hm(int m) {
        return m % 60 == 0 ? "" + m / 60
            : m / 60 + ":" + m % 60;
    }

    public static void main(String[] args) {
        var room = new TreeMap<Integer, Integer>();
        int[][] requests = {{600, 660}, {630, 690},
                            {660, 720}};
        for (int[] p : requests)
            System.out.println(
                (book(room, p[0], p[1])
                    ? "booked " : "conflict ")
                + hm(p[0]) + "-" + hm(p[1]));
    }
}
```

```output
booked 10-11
conflict 10:30-11:30
booked 11-12
```

```rust name=schedule.rs
use std::collections::BTreeMap;

// one room: start -> end, in minutes
fn book(room: &mut BTreeMap<i32, i32>, s: i32, e: i32) -> bool {
    if let Some((_, &end)) = room.range(..=s).next_back()
        && end > s
    {
        return false;
    }
    if let Some((&start, _)) = room.range(s..).next()
        && start < e
    {
        return false;
    }
    room.insert(s, e);
    true
}

fn hm(m: i32) -> String {
    if m % 60 == 0 {
        format!("{}", m / 60)
    } else {
        format!("{}:{}", m / 60, m % 60)
    }
}

fn main() {
    let mut room = BTreeMap::new();
    for [s, e] in [[600, 660], [630, 690], [660, 720]] {
        let word = if book(&mut room, s, e) { "booked" } else { "conflict" };
        println!("{word} {}-{}", hm(s), hm(e));
    }
}
```

```output
booked 10-11
conflict 10:30-11:30
booked 11-12
```

```python name=schedule.py
from bisect import bisect_left


# one room: a list of (start, end) in minutes, kept in start order
def book(room, s, e):
    i = bisect_left(room, (s,))  # first booking that starts at s or later
    if i > 0 and room[i - 1][1] > s:
        return False
    if i < len(room) and room[i][0] < e:
        return False
    room.insert(i, (s, e))
    return True


def hm(m):
    h, rest = divmod(m, 60)
    return f"{h}:{rest}" if rest else f"{h}"


room = []
for s, e in [(600, 660), (630, 690), (660, 720)]:
    word = "booked" if book(room, s, e) else "conflict"
    print(f"{word} {hm(s)}-{hm(e)}")
```

```output
booked 10-11
conflict 10:30-11:30
booked 11-12
```

```notes
6 = "`bisect_left` finds where the new start fits, by binary search. Only the two neighbors can collide."
```

```go name=schedule.go
package main

import (
	"cmp"
	"fmt"
	"slices"
)

type booking struct{ from, to int } // minutes

// one room: bookings kept in start order
func book(room []booking, from, to int) ([]booking, bool) {
	i, _ := slices.BinarySearchFunc(room, from,
		func(b booking, t int) int { return cmp.Compare(b.from, t) })
	if i > 0 && room[i-1].to > from {
		return room, false
	}
	if i < len(room) && room[i].from < to {
		return room, false
	}
	return slices.Insert(room, i, booking{from, to}), true
}

func hm(m int) string {
	if m%60 == 0 {
		return fmt.Sprint(m / 60)
	}
	return fmt.Sprintf("%d:%d", m/60, m%60)
}

func main() {
	var room []booking
	for _, p := range [][2]int{{600, 660}, {630, 690}, {660, 720}} {
		var ok bool
		room, ok = book(room, p[0], p[1])
		word := "conflict"
		if ok {
			word = "booked"
		}
		fmt.Printf("%s %s-%s\n", word, hm(p[0]), hm(p[1]))
	}
}
```

```output
booked 10-11
conflict 10:30-11:30
booked 11-12
```

```notes
13 = "`slices.BinarySearchFunc` finds where the new start fits. Only the two neighbors can collide."
```

```typescript name=schedule.ts
type Booking = [from: number, to: number]; // in minutes

// one room: bookings are kept in start order
function book(room: Booking[], from: number, to: number): boolean {
  let lo = 0;
  let hi = room.length;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (room[mid][0] < from) lo = mid + 1;
    else hi = mid;
  }
  if (lo > 0 && room[lo - 1][1] > from) return false;
  if (lo < room.length && room[lo][0] < to) return false;
  room.splice(lo, 0, [from, to]);
  return true;
}

function hm(m: number): string {
  const h = Math.floor(m / 60);
  return m % 60 === 0 ? `${h}` : `${h}:${m % 60}`;
}

const room: Booking[] = [];
for (const [from, to] of [[600, 660], [630, 690], [660, 720]]) {
  const word = book(room, from, to) ? "booked" : "conflict";
  console.log(`${word} ${hm(from)}-${hm(to)}`);
}
```

```output
booked 10-11
conflict 10:30-11:30
booked 11-12
```

```notes
7 = "Binary search: finds the first booking starting at from or later. Only the two neighbors can collide."
14 = "The search is O(log n), but `splice` shifts what comes after: O(n)."
```

```kotlin name=schedule.kt
import java.util.TreeMap

// one room: start -> end, in minutes
fun book(room: TreeMap<Int, Int>, s: Int, e: Int): Boolean {
    val before = room.floorEntry(s)
    if (before != null && before.value > s) return false
    val after = room.ceilingEntry(s)
    if (after != null && after.key < e) return false
    room[s] = e
    return true
}

fun hm(m: Int): String =
    if (m % 60 == 0) "${m / 60}" else "${m / 60}:${m % 60}"

fun main() {
    val room = TreeMap<Int, Int>()
    for ((s, e) in listOf(
        600 to 660, 630 to 690, 660 to 720,
    )) {
        val word =
            if (book(room, s, e)) "booked" else "conflict"
        println("$word ${hm(s)}-${hm(e)}")
    }
}
```

```output
booked 10-11
conflict 10:30-11:30
booked 11-12
```

```notes
5 = "floorEntry and ceilingEntry give the two neighbors of the new start. Only they can collide."
```

```ruby name=schedule.rb
# one room: [start, end] pairs in start order, in minutes
def book?(room, from, till)
  i = room.bsearch_index { |start, _| start >= from } || room.size
  return false if i.positive? && room[i - 1][1] > from
  return false if i < room.size && room[i][0] < till

  room.insert(i, [from, till])
  true
end

def clock(minutes)
  hour, rest = minutes.divmod(60)
  rest.zero? ? hour.to_s : "#{hour}:#{rest}"
end

room = []
[[600, 660], [630, 690], [660, 720]].each do |from, till|
  word = book?(room, from, till) ? "booked" : "conflict"
  puts "#{word} #{clock(from)}-#{clock(till)}"
end
```

```output
booked 10-11
conflict 10:30-11:30
booked 11-12
```

```notes
3 = "Binary search for the first booking that starts at from or later; only it and the one before can clash."
7 = "Inserting in the middle of an Array shifts what comes after: the search is O(log n), the insert O(n)."
```

```csharp name=Schedule.cs
var room = new List<(int Start, int End)>();
int[][] requests = [[600, 660], [630, 690], [660, 720]];
foreach (var p in requests)
{
    var ok = Book(room, p[0], p[1]);
    Console.WriteLine((ok ? "booked " : "conflict ")
        + $"{Hm(p[0])}-{Hm(p[1])}");
}

static string Hm(int m) =>
    m % 60 == 0 ? $"{m / 60}" : $"{m / 60}:{m % 60}";

// one room: (start, end) in minutes, sorted
static bool Book(
    List<(int Start, int End)> room, int s, int e)
{
    var i = room.BinarySearch((s, e));
    if (i < 0) i = ~i;
    if (i > 0 && room[i - 1].End > s) return false;
    if (i < room.Count && room[i].Start < e)
        return false;
    room.Insert(i, (s, e));
    return true;
}
```

```output
booked 10-11
conflict 10:30-11:30
booked 11-12
```

```notes
17 = "Binary search on the sorted list. When not found, it returns the complement (~) of the insert position."
19 = "Only the two neighbors can collide."
22 = "Finding is O(log n), but List.Insert shifts the items after it: O(n)."
```

```panel
kind = "text"
title = "The rule in the database, in SQL (Structured Query Language)"
caption = "An ordered search finds the conflict in O(log n); only the database prevents it with two pods at the same time. GiST (Generalized Search Tree) is the index that understands overlap."
lines = [
  "`CREATE EXTENSION IF NOT EXISTS btree_gist;`",
  "`CREATE TABLE booking (`",
  "`  id bigserial PRIMARY KEY,`",
  "`  room_id int NOT NULL,`",
  "`  period tstzrange NOT NULL,`",
  "`  EXCLUDE USING gist (room_id WITH =, period WITH &&)`",
  "`);`",
]
```
