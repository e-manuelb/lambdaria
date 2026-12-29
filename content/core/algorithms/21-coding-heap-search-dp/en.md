+++
title = "Heap, binary search and DP"
npc = "Archer Noriko"
hello = [
  "What is the lightest bow that reaches the target? I don't test them one by one.",
  "If the 15 kg bow reaches it, any stronger bow does too. So I cut in half.",
]
after = "Monotonicity, two heaps and an infinity that doesn't overflow. Good shooting."

[techniques.binary-search-on-answer]
name = "Binary search on the answer"
desc = "If ok(x) holds for x and every larger value, find the smallest x by halving the range of answers."

[techniques.two-heaps]
name = "Two heaps for the median"
desc = "A max-heap with the lower half and a min-heap with the upper half, balanced: the median sits at the tops."

[techniques.infinity-plus-one]
name = "Infinity = amount + 1"
desc = "In Coin Change, mark the impossible with amount + 1: no real answer reaches it, and adding 1 to it is safe."
+++

# Heap of size k: the worst of the best

- For the k largest, a min-heap with at most k items: the top is the worst of the best and leaves when someone larger arrives.
- Costs O(n log k) time and O(k) memory, against O(n log n) and O(n) for sorting everything; that's why it fits a stream.
- A heap is ordered only as you remove the top. Java's `PriorityQueue` isn't thread-safe.

## ideia.md

```md
# Heap: the worst of the best
A heap is a tree stored in an array: the parent is smaller than its children, so the smallest sits on top.
Looking at the top is O(1). Inserting and removing the top cost O(log n): only one path of the tree changes.
**For the k largest: a MIN-heap with at most k items.** The top is the worst of the best and is the one that leaves when someone larger arrives.
Cost: O(n log k) time and O(k) memory.
Always the heap of the opposite type to the request: k largest or most frequent, min; k smallest or closest, max.
```

```notes
2 = "In an array, the children of i are at 2i + 1 and 2i + 2, and the parent at (i - 1) / 2. No pointers."
5 = "Sorting everything costs O(n log n). For just the k-th, quickselect gives O(n) on average."
```

```panel
kind = "table"
title = "The statement says → think of"
caption = "The map of the whole master."
header = ["The statement says", "Think of"]
rows = [
  ["k largest, most frequent", "heap of size k"],
  ["median of a stream", "two heaps"],
  ["merge k sorted lists", "heap with the head of each list"],
  ["smallest capacity that...", "binary search on the answer"],
  ["in how many ways, minimum of...", "DP (Dynamic Programming)"],
]
```

## TopSlowest.java

```java
import java.util.*;

public class TopSlowest {
    record Call(String route, int ms) {}

    public static void main(String[] args) {
        Call[] stream = {
            new Call("/statement", 120),
            new Call("/login", 45),
            new Call("/pix", 310),
            new Call("/balance", 30),
            new Call("/boleto", 210),
            new Call("/profile", 60),
            new Call("/pix", 95),
            new Call("/statement", 180),
        };
        int k = 3;
        PriorityQueue<Call> top = new PriorityQueue<>(
            Comparator.comparingInt(Call::ms));
        for (Call c : stream) {
            top.offer(c);
            if (top.size() > k) top.poll();
        }
        List<Call> slowest = new ArrayList<>();
        while (!top.isEmpty()) slowest.add(top.poll());
        Collections.reverse(slowest);
        for (Call c : slowest)
            System.out.println(c.route() + " " + c.ms());
    }
}
```

```output
/pix 310
/boleto 210
/statement 180
```

```notes
19 = "Without a reversed comparator, PriorityQueue is a min-heap. Comparator.reverseOrder() makes it a max-heap."
22 = "The fastest of the slow ones leaves: the top of the min-heap. (/pix is Brazil's instant payment; /boleto, a payment slip.)"
25 = "Only poll() comes out in order. println(top) would show the internal array order."
```

```rust name=topslowest.rs
use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn main() {
    let stream = [
        ("/statement", 120),
        ("/login", 45),
        ("/pix", 310),
        ("/balance", 30),
        ("/boleto", 210),
        ("/profile", 60),
        ("/pix", 95),
        ("/statement", 180),
    ];
    let k = 3;
    let mut top = BinaryHeap::new();
    for (route, ms) in stream {
        top.push(Reverse((ms, route)));
        if top.len() > k {
            top.pop();
        }
    }
    for Reverse((ms, route)) in top.into_sorted_vec() {
        println!("{route} {ms}");
    }
}
```

```output
/pix 310
/boleto 210
/statement 180
```

```notes
18 = "`BinaryHeap` is a max-heap. `Reverse` flips the order: the top becomes the smallest."
20 = "The fastest of the slow ones leaves: the top of the min-heap."
23 = "`into_sorted_vec` sorts by `Reverse`, so the slowest comes first. Iterating the heap itself shows the internal array order."
```

```python name=topslowest.py
import heapq

stream = [
    ("/statement", 120),
    ("/login", 45),
    ("/pix", 310),
    ("/balance", 30),
    ("/boleto", 210),
    ("/profile", 60),
    ("/pix", 95),
    ("/statement", 180),
]
k = 3
top = []
for route, ms in stream:
    heapq.heappush(top, (ms, route))
    if len(top) > k:
        heapq.heappop(top)
for ms, route in sorted(top, reverse=True):
    print(route, ms)
```

```output
/pix 310
/boleto 210
/statement 180
```

```notes
16 = "`heapq` keeps a min-heap: the smallest tuple sits at index 0, and `ms` is compared first."
18 = "The fastest of the slow ones leaves: the top of the min-heap."
19 = "`sorted` returns an ordered copy, slowest first. Iterating the list itself shows the internal heap order."
```

```typescript name=top-slowest.ts
class Heap<T> {
  readonly items: T[] = [];
  readonly before: (a: T, b: T) => boolean;

  constructor(before: (a: T, b: T) => boolean) {
    this.before = before;
  }

  push(item: T): void {
    let i = this.items.length;
    while (i > 0 && this.before(item, this.items[(i - 1) >> 1])) {
      this.items[i] = this.items[(i - 1) >> 1];
      i = (i - 1) >> 1;
    }
    this.items[i] = item;
  }

  pop(): T {
    const top = this.items[0];
    const last = this.items.pop()!;
    if (this.items.length === 0) return top;
    let i = 0;
    while (2 * i + 1 < this.items.length) {
      let child = 2 * i + 1;
      const right = child + 1;
      if (right < this.items.length && this.before(this.items[right], this.items[child])) child = right;
      if (!this.before(this.items[child], last)) break;
      this.items[i] = this.items[child];
      i = child;
    }
    this.items[i] = last;
    return top;
  }
}

type Call = { route: string; ms: number };

const stream: Call[] = [
  { route: "/statement", ms: 120 },
  { route: "/login", ms: 45 },
  { route: "/pix", ms: 310 },
  { route: "/balance", ms: 30 },
  { route: "/boleto", ms: 210 },
  { route: "/profile", ms: 60 },
  { route: "/pix", ms: 95 },
  { route: "/statement", ms: 180 },
];
const k = 3;
const top = new Heap<Call>((a, b) => a.ms < b.ms);
for (const call of stream) {
  top.push(call);
  if (top.items.length > k) top.pop();
}
const slowest: Call[] = [];
while (top.items.length > 0) slowest.unshift(top.pop());
for (const { route, ms } of slowest) console.log(`${route} ${ms}`);
```

```output
/pix 310
/boleto 210
/statement 180
```

```notes
1 = "JavaScript has no built-in heap. The function passed in decides who goes to the top."
52 = "The fastest of the slow ones leaves: the top of the min-heap. (/pix is Brazil's instant payment; /boleto, a payment slip.)"
55 = "Only `pop()` comes out in order. Printing `top.items` would show the internal array order."
```

```go name=top_slowest.go
package main

import (
	"container/heap"
	"fmt"
	"slices"
)

type Call struct {
	route string
	ms    int
}

type minHeap []Call

func (h minHeap) Len() int           { return len(h) }
func (h minHeap) Less(i, j int) bool { return h[i].ms < h[j].ms }
func (h minHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *minHeap) Push(x any)        { *h = append(*h, x.(Call)) }

func (h *minHeap) Pop() any {
	old := *h
	x := old[len(old)-1]
	*h = old[:len(old)-1]
	return x
}

func main() {
	stream := []Call{
		{"/statement", 120},
		{"/login", 45},
		{"/pix", 310},
		{"/balance", 30},
		{"/boleto", 210},
		{"/profile", 60},
		{"/pix", 95},
		{"/statement", 180},
	}
	const k = 3
	top := &minHeap{}
	for _, c := range stream {
		heap.Push(top, c)
		if top.Len() > k {
			heap.Pop(top)
		}
	}
	var slowest []Call
	for top.Len() > 0 {
		slowest = append(slowest, heap.Pop(top).(Call))
	}
	for _, c := range slices.Backward(slowest) {
		fmt.Println(c.route, c.ms)
	}
}
```

```output
/pix 310
/boleto 210
/statement 180
```

```notes
17 = "`container/heap` keeps the smallest by `Less` at the top. With `>` it becomes a max-heap."
44 = "The fastest of the slow ones leaves: the top of the min-heap."
51 = "Only `heap.Pop` comes out in order. Printing `*top` would show the internal slice order."
```

```kotlin name=top_slowest.kt
import java.util.PriorityQueue

data class Call(val route: String, val ms: Int)

fun main() {
    val stream = listOf(
        Call("/statement", 120),
        Call("/login", 45),
        Call("/pix", 310),
        Call("/balance", 30),
        Call("/boleto", 210),
        Call("/profile", 60),
        Call("/pix", 95),
        Call("/statement", 180),
    )
    val k = 3
    val top = PriorityQueue<Call>(compareBy { it.ms })
    for (c in stream) {
        top.offer(c)
        if (top.size > k) top.poll()
    }
    val slowest = List(top.size) { top.poll() }.asReversed()
    for (c in slowest) println("${c.route} ${c.ms}")
}
```

```output
/pix 310
/boleto 210
/statement 180
```

```notes
17 = "PriorityQueue is a min-heap: compareBy orders by time. compareByDescending would make it a max-heap."
20 = "The fastest of the slow ones leaves: the top of the min-heap. (/pix is Brazil's instant payment; /boleto, a payment slip.)"
22 = "Only poll() comes out in order. println(top) would show the internal array order."
```

```ruby name=top_slowest.rb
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

Call = Data.define(:route, :ms)

stream = [
  ["/statement", 120], ["/login", 45], ["/pix", 310], ["/balance", 30],
  ["/boleto", 210], ["/profile", 60], ["/pix", 95], ["/statement", 180]
].map { Call.new(*it) }

k = 3
top = MinHeap.new(&:ms)
stream.each do |c|
  top.push(c)
  top.pop if top.size > k
end
slowest = Array.new(top.size) { top.pop }.reverse
slowest.each { puts "#{it.route} #{it.ms}" }
```

```output
/pix 310
/boleto 210
/statement 180
```

```notes
61 = "The block says what to compare: with ms it is a min-heap. With -ms it would be a max-heap."
64 = "The fastest of the slow ones leaves: the top of the min-heap. (/pix is Brazil's instant payment; /boleto, a payment slip.)"
66 = "Only pop comes out in order. The internal array is only partly ordered."
```

```csharp name=TopSlowest.cs
Call[] stream =
[
    new("/statement", 120),
    new("/login", 45),
    new("/pix", 310),
    new("/balance", 30),
    new("/boleto", 210),
    new("/profile", 60),
    new("/pix", 95),
    new("/statement", 180),
];
var k = 3;
var top = new PriorityQueue<Call, int>();
foreach (var c in stream)
{
    top.Enqueue(c, c.Ms);
    if (top.Count > k) top.Dequeue();
}
var slow = new List<Call>();
while (top.Count > 0) slow.Add(top.Dequeue());
slow.Reverse();
foreach (var c in slow)
    Console.WriteLine($"{c.Route} {c.Ms}");

record Call(string Route, int Ms);
```

```output
/pix 310
/boleto 210
/statement 180
```

```notes
13 = "The priority goes apart from the item: with ms it is a min-heap. For a max-heap, pass a reversed comparer."
17 = "The fastest of the slow ones leaves: the top of the min-heap. (/pix is Brazil's instant payment; /boleto, a payment slip.)"
20 = "Only Dequeue comes out in order. UnorderedItems guarantees no order at all."
```

```panel
kind = "list"
track = "java"
title = "In real life"
items = [
  "In Java, `ScheduledThreadPoolExecutor` keeps its tasks in a heap by execution time: the next job is the top.",
  "Top 10 slowest endpoints per time window: this same code, with k = 10.",
  "Java's `PriorityQueue` isn't thread-safe: use `PriorityBlockingQueue`.",
]
```

```panel
kind = "list"
track = "kotlin"
title = "In real life"
items = [
  "On the JVM, `ScheduledThreadPoolExecutor` keeps its tasks in a heap by execution time: the next job is the top.",
  "Top 10 slowest endpoints per time window: this same code, with k = 10.",
  "`java.util.PriorityQueue`, used from Kotlin, isn't thread-safe: use `PriorityBlockingQueue`.",
]
```

```panel
kind = "list"
track = "csharp"
title = "In real life"
items = [
  "In .NET, `PriorityQueue<TElement, TPriority>` is a min-heap by priority, stored in an array with 4 children per node.",
  "Top 10 slowest endpoints per time window: this same code, with k = 10.",
  "The .NET `PriorityQueue` isn't thread-safe: guard it with a `lock`, or use `Channel.CreateUnboundedPrioritized`.",
]
```

## armadilha.java

{{quiz:c1-trap-1}}

# Two heaps: the median that moves

- Median of a stream: a max-heap with the lower half, a min-heap with the upper half; low has the same size or 1 more.
- Each add goes through low, sends the largest to high and rebalances: O(log n) per insertion, median in O(1) by looking at the tops.
- The average of the tops is converted before adding: two huge integers added together can overflow.
- In production, latency percentiles use a fixed-memory approximate histogram, not two heaps that keep everything.

## MedianFinder.java

```java
import java.util.*;

public class MedianFinder {
    private final PriorityQueue<Integer> low =
        new PriorityQueue<>(Comparator.reverseOrder());
    private final PriorityQueue<Integer> high =
        new PriorityQueue<>();

    void addNum(int x) {
        low.offer(x);
        high.offer(low.poll());
        if (high.size() > low.size())
            low.offer(high.poll());
    }

    double findMedian() {
        if (low.size() > high.size())
            return low.peek();
        return (low.peek() + (long) high.peek()) / 2.0;
    }

    public static void main(String[] args) {
        MedianFinder mf = new MedianFinder();
        StringBuilder sb = new StringBuilder("medians:");
        for (int x : new int[] {5, 15, 1, 3}) {
            mf.addNum(x);
            sb.append(' ').append(mf.findMedian());
        }
        System.out.println(sb);
    }
}
```

```output
medians: 5.0 10.0 5.0 4.0
```

```notes
11 = "Ensures everything in low is less than or equal to everything in high."
19 = "Two MAX_VALUE added in an int wrap around and become negative."
```

```rust name=medianfinder.rs
use std::cmp::Reverse;
use std::collections::BinaryHeap;

struct MedianFinder {
    low: BinaryHeap<i32>,
    high: BinaryHeap<Reverse<i32>>,
}

impl MedianFinder {
    fn add_num(&mut self, x: i32) {
        self.low.push(x);
        let top = self.low.pop().unwrap();
        self.high.push(Reverse(top));
        if self.high.len() > self.low.len() {
            let Reverse(v) = self.high.pop().unwrap();
            self.low.push(v);
        }
    }

    fn find_median(&self) -> f64 {
        let l = *self.low.peek().unwrap();
        if self.low.len() > self.high.len() {
            return l as f64;
        }
        let Reverse(h) = *self.high.peek().unwrap();
        (l as i64 + h as i64) as f64 / 2.0
    }
}

fn main() {
    let mut mf = MedianFinder { low: BinaryHeap::new(), high: BinaryHeap::new() };
    let mut line = String::from("medians:");
    for x in [5, 15, 1, 3] {
        mf.add_num(x);
        line += &format!(" {:?}", mf.find_median());
    }
    println!("{line}");
}
```

```output
medians: 5.0 10.0 5.0 4.0
```

```notes
13 = "Ensures everything in low is less than or equal to everything in high."
26 = "Two `i32::MAX` added in an `i32` overflow: widen to `i64` first."
```

```python name=medianfinder.py
import heapq


class MedianFinder:
    def __init__(self):
        self.low = []  # lower half, stored negated: acts as a max-heap
        self.high = []  # upper half, a min-heap

    def add_num(self, x):
        heapq.heappush(self.low, -x)
        heapq.heappush(self.high, -heapq.heappop(self.low))
        if len(self.high) > len(self.low):
            heapq.heappush(self.low, -heapq.heappop(self.high))

    def find_median(self):
        if len(self.low) > len(self.high):
            return float(-self.low[0])
        return (-self.low[0] + self.high[0]) / 2


mf = MedianFinder()
line = "medians:"
for x in [5, 15, 1, 3]:
    mf.add_num(x)
    line += f" {mf.find_median()}"
print(line)
```

```output
medians: 5.0 10.0 5.0 4.0
```

```notes
11 = "Ensures everything in low is less than or equal to everything in high. The minus signs turn a min-heap into a max-heap."
18 = "Python's `int` does not overflow, so the two tops can be added as they are. `/` always gives a float."
```

```typescript name=median.ts
class Heap<T> {
  readonly items: T[] = [];
  readonly before: (a: T, b: T) => boolean;

  constructor(before: (a: T, b: T) => boolean) {
    this.before = before;
  }

  push(item: T): void {
    let i = this.items.length;
    while (i > 0 && this.before(item, this.items[(i - 1) >> 1])) {
      this.items[i] = this.items[(i - 1) >> 1];
      i = (i - 1) >> 1;
    }
    this.items[i] = item;
  }

  pop(): T {
    const top = this.items[0];
    const last = this.items.pop()!;
    if (this.items.length === 0) return top;
    let i = 0;
    while (2 * i + 1 < this.items.length) {
      let child = 2 * i + 1;
      const right = child + 1;
      if (right < this.items.length && this.before(this.items[right], this.items[child])) child = right;
      if (!this.before(this.items[child], last)) break;
      this.items[i] = this.items[child];
      i = child;
    }
    this.items[i] = last;
    return top;
  }
}

const low = new Heap<number>((a, b) => a > b); // max-heap
const high = new Heap<number>((a, b) => a < b); // min-heap

function addNum(x: number): void {
  low.push(x);
  high.push(low.pop());
  if (high.items.length > low.items.length) low.push(high.pop());
}

function findMedian(): number {
  if (low.items.length > high.items.length) return low.items[0];
  return (low.items[0] + high.items[0]) / 2;
}

const medians = [5, 15, 1, 3].map((x) => {
  addNum(x);
  return findMedian().toFixed(1);
});
console.log(`medians: ${medians.join(" ")}`);
```

```output
medians: 5.0 10.0 5.0 4.0
```

```notes
41 = "Ensures everything in low is less than or equal to everything in high."
47 = "`number` is a 64-bit float: adding two large tops does not wrap around to negative."
```

```go name=median.go
package main

import (
	"container/heap"
	"fmt"
	"sort"
)

type minHeap struct{ sort.IntSlice }

func (h *minHeap) Push(x any) { h.IntSlice = append(h.IntSlice, x.(int)) }

func (h *minHeap) Pop() any {
	n := len(h.IntSlice) - 1
	x := h.IntSlice[n]
	h.IntSlice = h.IntSlice[:n]
	return x
}

type maxHeap struct{ minHeap }

func (h *maxHeap) Less(i, j int) bool {
	return h.IntSlice[i] > h.IntSlice[j]
}

type Median struct {
	low  maxHeap
	high minHeap
}

func (m *Median) add(x int) {
	heap.Push(&m.low, x)
	heap.Push(&m.high, heap.Pop(&m.low))
	if m.high.Len() > m.low.Len() {
		heap.Push(&m.low, heap.Pop(&m.high))
	}
}

func (m *Median) median() float64 {
	l := float64(m.low.IntSlice[0])
	if m.low.Len() > m.high.Len() {
		return l
	}
	return (l + float64(m.high.IntSlice[0])) / 2
}

func main() {
	m := &Median{}
	line := "medians:"
	for _, x := range []int{5, 15, 1, 3} {
		m.add(x)
		line += fmt.Sprintf(" %.1f", m.median())
	}
	fmt.Println(line)
}
```

```output
medians: 5.0 10.0 5.0 4.0
```

```notes
33 = "Ensures everything in low is less than or equal to everything in high."
44 = "Converted before adding: in `int`, two `math.MaxInt` wrap around to -2."
```

```kotlin name=median_finder.kt
import java.util.PriorityQueue

class MedianFinder {
    private val low = PriorityQueue<Int>(reverseOrder())
    private val high = PriorityQueue<Int>()

    fun addNum(x: Int) {
        low.offer(x)
        high.offer(low.poll())
        if (high.size > low.size) low.offer(high.poll())
    }

    fun findMedian(): Double {
        if (low.size > high.size) return low.peek().toDouble()
        return (low.peek().toLong() + high.peek()) / 2.0
    }
}

fun main() {
    val mf = MedianFinder()
    val medians = intArrayOf(5, 15, 1, 3).map {
        mf.addNum(it)
        mf.findMedian()
    }
    println("medians: ${medians.joinToString(" ")}")
}
```

```output
medians: 5.0 10.0 5.0 4.0
```

```notes
9 = "Ensures everything in low is less than or equal to everything in high."
15 = "Two Int.MAX_VALUE added as Int wrap around and become negative: convert to Long first."
```

```ruby name=median_finder.rb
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

class MedianFinder
  def initialize
    @low = MinHeap.new(&:-@) # lower half
    @high = MinHeap.new { it } # upper half
  end

  def add_num(num)
    @low.push(num)
    @high.push(@low.pop)
    @low.push(@high.pop) if @high.size > @low.size
  end

  def find_median
    return @low.peek.to_f if @low.size > @high.size

    (@low.peek + @high.peek).fdiv(2)
  end
end

mf = MedianFinder.new
medians = [5, 15, 1, 3].map do |x|
  mf.add_num(x)
  mf.find_median
end
puts "medians: #{medians.join(" ")}"
```

```output
medians: 5.0 10.0 5.0 4.0
```

```notes
61 = "Ensures everything in low is less than or equal to everything in high."
68 = "fdiv divides as a Float; / between two Integers would drop the decimals."
```

```csharp name=MedianFinder.cs
using System.Globalization;

var mf = new MedianFinder();
var line = "medians:";
foreach (var x in new[] { 5, 15, 1, 3 })
{
    mf.AddNum(x);
    var m = mf.FindMedian();
    line += " "
        + m.ToString("F1", CultureInfo.InvariantCulture);
}
Console.WriteLine(line);

class MedianFinder
{
    private readonly PriorityQueue<int, int> low =
        new(Comparer<int>.Create((a, b) => b.CompareTo(a)));
    private readonly PriorityQueue<int, int> high = new();

    public void AddNum(int x)
    {
        low.Enqueue(x, x);
        var largest = low.Dequeue();
        high.Enqueue(largest, largest);
        if (high.Count > low.Count)
        {
            var smallest = high.Dequeue();
            low.Enqueue(smallest, smallest);
        }
    }

    public double FindMedian()
    {
        if (low.Count > high.Count)
            return low.Peek();
        return (low.Peek() + (long)high.Peek()) / 2.0;
    }
}
```

```output
medians: 5.0 10.0 5.0 4.0
```

```notes
24 = "Ensures everything in low is less than or equal to everything in high."
36 = "Two int.MaxValue added as int wrap around and become negative."
```

```panel
kind = "flow"
title = "5, 15, 1, 3 come in"
caption = "Median = tops: 5, 10, 5 and (3 + 5) / 2 = 4."
steps = [
  "5",
  "15",
  "1",
  "3",
]
```

```panel
kind = "list"
title = "The memory"
items = [
  "The two heaps keep every value of the stream: O(n) memory, growing without stopping.",
  "At scale, percentiles come from approximate structures, such as fixed-memory histograms.",
]
```

## incidente-percentil.log

{{quiz:c2-incident-1}}

# Binary search on the answer

- If "works with X" holds for X and every larger value, I look for the smallest X by halving the range of answers. No array needed.
- Each guess runs an O(n) simulation ok(x), and there are O(log range) guesses. In Koko: O(n log largest pile).
- The bounds come from the problem: Koko goes from 1 to the largest pile; Ship Within D Days, from the heaviest package to the sum.
- One template: [lo, hi) with mid = lo + (hi - lo) / 2. Works, hi = mid. Doesn't work, lo = mid + 1. It ends because the range loses 1 on every turn.
- Production: the smallest number of replicas that meets the SLA (Service Level Agreement) has the same shape, with the load test as ok(x).

## ideia.md

```md
# Binary search on the answer
If "works with X" holds for X and every larger value, look for the smallest X.
Like the oven: did it bake at 200 degrees? Try 150. Didn't bake? Try 175.
Each guess runs `ok(x)`, a simulation, and cuts the candidates in half.
One template: range `[lo, hi)` and `mid = lo + (hi - lo) / 2`.
Works: `hi = mid`. Doesn't work: `lo = mid + 1`.
It ends because mid is never hi and the range loses at least 1 per turn.
```

```notes
5 = "(lo + hi) / 2 overflows with large indices. The idea Midpoint without overflow, from Algorithms, explains it."
6 = "lo = mid, with mid rounded down, is the classic infinite loop."
```

```panel
kind = "table"
title = "Bounds come from the problem"
header = ["Problem", "lo", "hi"]
rows = [
  ["Koko (bananas)", "1", "largest pile"],
  ["Ship Within D Days", "heaviest package", "sum of the packages"],
]
```

## Bananas.java

```java
import java.util.*;

public class Bananas {
    static long hours(int[] piles, int v) {
        long t = 0;
        for (int p : piles) t += (p - 1) / v + 1;
        return t;
    }

    static int minV(int[] piles, int h) {
        int lo = 1;
        int hi = Arrays.stream(piles).max().getAsInt();
        while (lo < hi) {
            int mid = lo + (hi - lo) / 2;
            long t = hours(piles, mid);
            System.out.println("[" + lo + ", " + hi
                + "] v=" + mid + ": " + t + " h");
            if (t <= h) hi = mid;   // works: try smaller
            else lo = mid + 1;      // doesn't work: go up
        }
        return lo;
    }

    public static void main(String[] args) {
        int[] piles = {3, 6, 7, 11};
        System.out.println("min v = "
            + minV(piles, 8));
    }
}
```

```output
[1, 11] v=6: 6 h
[1, 6] v=3: 10 h
[4, 6] v=5: 8 h
[4, 5] v=4: 8 h
min v = 4
```

```notes
6 = "Ceiling without double. It's long because 1e5 piles of 1e9 with v = 1 overflow int."
18 = "mid works and may be the answer: don't discard it."
```

```rust name=bananas.rs
fn hours(piles: &[i32], v: i32) -> i64 {
    piles.iter().map(|&p| ((p - 1) / v + 1) as i64).sum()
}

fn min_v(piles: &[i32], h: i64) -> i32 {
    let mut lo = 1;
    let mut hi = *piles.iter().max().unwrap();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let t = hours(piles, mid);
        println!("[{lo}, {hi}] v={mid}: {t} h");
        if t <= h {
            hi = mid; // works: try smaller
        } else {
            lo = mid + 1; // doesn't work: go up
        }
    }
    lo
}

fn main() {
    let piles = [3, 6, 7, 11];
    println!("min v = {}", min_v(&piles, 8));
}
```

```output
[1, 11] v=6: 6 h
[1, 6] v=3: 10 h
[4, 6] v=5: 8 h
[4, 5] v=4: 8 h
min v = 4
```

```notes
2 = "Ceiling without floats. The sum is `i64` because 1e5 piles of 1e9 with v = 1 overflow `i32`."
13 = "mid works and may be the answer: don't discard it."
```

```python name=bananas.py
def hours(piles, v):
    return sum((p - 1) // v + 1 for p in piles)


def min_v(piles, h):
    lo, hi = 1, max(piles)
    while lo < hi:
        mid = lo + (hi - lo) // 2
        t = hours(piles, mid)
        print(f"[{lo}, {hi}] v={mid}: {t} h")
        if t <= h:
            hi = mid  # works: try smaller
        else:
            lo = mid + 1  # doesn't work: go up
    return lo


print(f"min v = {min_v([3, 6, 7, 11], 8)}")
```

```output
[1, 11] v=6: 6 h
[1, 6] v=3: 10 h
[4, 6] v=5: 8 h
[4, 5] v=4: 8 h
min v = 4
```

```notes
2 = "Ceiling with integers only, and Python's `int` does not overflow on a large total."
12 = "mid works and may be the answer: don't discard it."
```

```typescript name=bananas.ts
const hours = (piles: number[], speed: number): number =>
  piles.reduce((total, pile) => total + Math.ceil(pile / speed), 0);

function minSpeed(piles: number[], limit: number): number {
  let lo = 1;
  let hi = Math.max(...piles);
  while (lo < hi) {
    const mid = lo + Math.floor((hi - lo) / 2);
    const needed = hours(piles, mid);
    console.log(`[${lo}, ${hi}] v=${mid}: ${needed} h`);
    if (needed <= limit) hi = mid; // works: try smaller
    else lo = mid + 1; // doesn't work: go up
  }
  return lo;
}

console.log(`min v = ${minSpeed([3, 6, 7, 11], 8)}`);
```

```output
[1, 11] v=6: 6 h
[1, 6] v=3: 10 h
[4, 6] v=5: 8 h
[4, 5] v=4: 8 h
min v = 4
```

```notes
2 = "`/` gives a fraction, so round each pile up. The total stays exact: 1e5 piles of 1e9 are far below 2^53."
11 = "mid works and may be the answer: don't discard it."
```

```go name=bananas.go
package main

import (
	"fmt"
	"slices"
)

func hours(piles []int, v int) int {
	t := 0
	for _, p := range piles {
		t += (p-1)/v + 1
	}
	return t
}

func minV(piles []int, h int) int {
	lo, hi := 1, slices.Max(piles)
	for lo < hi {
		mid := lo + (hi-lo)/2
		t := hours(piles, mid)
		fmt.Printf("[%d, %d] v=%d: %d h\n", lo, hi, mid, t)
		if t <= h {
			hi = mid // works: try smaller
		} else {
			lo = mid + 1 // doesn't work: go up
		}
	}
	return lo
}

func main() {
	piles := []int{3, 6, 7, 11}
	fmt.Println("min v =", minV(piles, 8))
}
```

```output
[1, 11] v=6: 6 h
[1, 6] v=3: 10 h
[4, 6] v=5: 8 h
[4, 5] v=4: 8 h
min v = 4
```

```notes
11 = "Ceiling without floats. A 64-bit `int` holds 1e5 piles of 1e9; a 32-bit one wraps."
23 = "mid works and may be the answer: don't discard it."
```

```kotlin name=bananas.kt
fun hours(piles: IntArray, v: Int): Long =
    piles.sumOf { (it - 1L) / v + 1 }

fun minV(piles: IntArray, h: Int): Int {
    var lo = 1
    var hi = piles.max()
    while (lo < hi) {
        val mid = lo + (hi - lo) / 2
        val t = hours(piles, mid)
        println("[$lo, $hi] v=$mid: $t h")
        if (t <= h) hi = mid // works: try smaller
        else lo = mid + 1    // doesn't work: go up
    }
    return lo
}

fun main() {
    val piles = intArrayOf(3, 6, 7, 11)
    println("min v = ${minV(piles, 8)}")
}
```

```output
[1, 11] v=6: 6 h
[1, 6] v=3: 10 h
[4, 6] v=5: 8 h
[4, 5] v=4: 8 h
min v = 4
```

```notes
2 = "Ceiling without Double. It's Long because 1e5 piles of 1e9 with v = 1 overflow Int."
11 = "mid works and may be the answer: don't discard it."
```

```ruby name=bananas.rb
def hours(piles, speed) = piles.sum { (it + speed - 1) / speed }

def min_speed(piles, limit)
  lo = 1
  hi = piles.max
  while lo < hi
    mid = lo + ((hi - lo) / 2)
    time = hours(piles, mid)
    puts "[#{lo}, #{hi}] v=#{mid}: #{time} h"
    time <= limit ? hi = mid : lo = mid + 1
  end
  lo
end

piles = [3, 6, 7, 11]
puts "min v = #{min_speed(piles, 8)}"
puts "bsearch: #{(1..piles.max).bsearch { hours(piles, it) <= 8 }}"
```

```output
[1, 11] v=6: 6 h
[1, 6] v=3: 10 h
[4, 6] v=5: 8 h
[4, 5] v=4: 8 h
min v = 4
bsearch: 4
```

```notes
1 = "Ceiling with integers only; Integer does not overflow."
10 = "mid may be the answer: keep it."
17 = "bsearch with a block finds the same boundary."
```

```csharp name=Bananas.cs
int[] piles = [3, 6, 7, 11];
Console.WriteLine($"min v = {MinV(piles, 8)}");

static long Hours(int[] piles, int v)
{
    long t = 0;
    foreach (var p in piles) t += (p - 1) / v + 1;
    return t;
}

static int MinV(int[] piles, int h)
{
    var lo = 1;
    var hi = piles.Max();
    while (lo < hi)
    {
        var mid = lo + (hi - lo) / 2;
        var t = Hours(piles, mid);
        Console.WriteLine($"[{lo}, {hi}] v={mid}: {t} h");
        if (t <= h) hi = mid;   // fits: try smaller
        else lo = mid + 1;      // no fit: go up
    }
    return lo;
}
```

```output
[1, 11] v=6: 6 h
[1, 6] v=3: 10 h
[4, 6] v=5: 8 h
[4, 5] v=4: 8 h
min v = 4
```

```notes
7 = "Ceiling without double. It's long because 1e5 piles of 1e9 with v = 1 overflow int."
20 = "mid works and may be the answer: don't discard it."
```

## armadilha.java

{{quiz:c3-trap-1}}

# DP: state, transition, base and order

- On a DP I've never seen: naive recursion out loud, point at the repeated subproblems, store them (memo) and, if it helps, turn it into a bottom-up table.
- Four questions build the table: what dp[i] means in one sentence, where it comes from, what the base is and in what order to fill. Cost = states × transition.
- Greedy doesn't work for change: coins 1, 3, 4 and amount 6, greedy gives 4 + 1 + 1, the DP finds 3 + 3, because it tries each coin as the last one.
- "Impossible" is amount + 1: no real answer reaches it, and adding 1 to it is safe, unlike with a fixed-size largest integer.
- If each value depends only on the previous two, two variables are enough: O(1) memory.

## ideia.md

```md
# The four DP questions
Build the table by answering four questions. Example, minimum change (Coin Change):
- **State:** `dp[v]` = fewest coins to make `v`.
- **Transition:** `dp[v] = 1 + min(dp[v - coin])`, with each coin as the last one.
- **Base:** `dp[0] = 0`.
- **Order:** from 0 up to the amount, so what you need is already done.
LCS (Longest Common Subsequence) in one line: state = prefixes `i` and `j`. Equal letters: diagonal + 1. Otherwise: the larger of up and left.
```

```notes
2 = "Memo and table have the same complexity. The table avoids a deep recursion stack."
```

```panel
kind = "flow"
title = "From the natural way to the lean one"
steps = [
  "Recursion",
  "Repeated subproblems",
  "Memo",
  "Table",
  "Only the previous row",
]
```

## Change.java

```java
import java.util.*;

public class Change {
    static String greedy(int[] coins, int amount) {
        List<Integer> used = new ArrayList<>();
        for (int i = coins.length - 1; i >= 0; i--)
            while (coins[i] <= amount) {
                amount -= coins[i];
                used.add(coins[i]);
            }
        return used.size() + " " + join(used);
    }

    static String join(List<Integer> l) {
        var s = new StringJoiner(" + ", "(", ")");
        for (int c : l) s.add("" + c);
        return s.toString();
    }

    public static void main(String[] args) {
        int[] coins = {1, 3, 4};
        int amount = 6;
        int inf = amount + 1;
        int[] dp = new int[amount + 1];
        Arrays.fill(dp, inf);
        dp[0] = 0;
        for (int v = 1; v <= amount; v++)
            for (int c : coins)
                if (c <= v && dp[v - c] + 1 < dp[v])
                    dp[v] = dp[v - c] + 1;

        System.out.println("greedy: "
            + greedy(coins, amount));
        System.out.println("dp: " + Arrays.toString(dp)
            .replaceAll("[\\[\\],]", ""));
        List<Integer> used = new ArrayList<>();
        for (int v = amount; v > 0; ) {
            for (int c : coins)
                if (c <= v && dp[v - c] + 1 == dp[v]) {
                    used.add(c);
                    v -= c;
                    break;
                }
        }
        System.out.println("optimal: " + dp[amount]
            + " " + join(used));
    }
}
```

```output
greedy: 3 (4 + 1 + 1)
dp: 0 1 2 1 1 2 2
optimal: 2 (3 + 3)
```

```notes
23 = "amount + 1 is never a real answer and adding 1 doesn't wrap around, unlike MAX_VALUE."
30 = "Each coin is tested as the last one: that's what greedy doesn't do."
```

```rust name=change.rs
fn join(l: &[usize]) -> String {
    let parts: Vec<String> = l.iter().map(|c| c.to_string()).collect();
    format!("({})", parts.join(" + "))
}

fn greedy(coins: &[usize], mut amount: usize) -> String {
    let mut used = Vec::new();
    for &c in coins.iter().rev() {
        while c <= amount {
            amount -= c;
            used.push(c);
        }
    }
    format!("{} {}", used.len(), join(&used))
}

fn main() {
    let coins = [1, 3, 4];
    let amount = 6;
    let inf = amount + 1;
    let mut dp = vec![inf; amount + 1];
    dp[0] = 0;
    for v in 1..=amount {
        for &c in &coins {
            if c <= v && dp[v - c] + 1 < dp[v] {
                dp[v] = dp[v - c] + 1;
            }
        }
    }

    println!("greedy: {}", greedy(&coins, amount));
    let cells: Vec<String> = dp.iter().map(|x| x.to_string()).collect();
    println!("dp: {}", cells.join(" "));
    let mut used = Vec::new();
    let mut v = amount;
    while v > 0 {
        for &c in &coins {
            if c <= v && dp[v - c] + 1 == dp[v] {
                used.push(c);
                v -= c;
                break;
            }
        }
    }
    println!("optimal: {} {}", dp[amount], join(&used));
}
```

```output
greedy: 3 (4 + 1 + 1)
dp: 0 1 2 1 1 2 2
optimal: 2 (3 + 3)
```

```notes
20 = "amount + 1 is never a real answer and adding 1 doesn't overflow, unlike `usize::MAX`."
25 = "Each coin is tested as the last one: that's what greedy doesn't do."
```

```python name=change.py
def join(picked):
    return "(" + " + ".join(map(str, picked)) + ")"


def greedy(coins, amount):
    used = []
    for c in reversed(coins):
        while c <= amount:
            amount -= c
            used.append(c)
    return f"{len(used)} {join(used)}"


coins = [1, 3, 4]
amount = 6
inf = amount + 1
dp = [inf] * (amount + 1)
dp[0] = 0
for v in range(1, amount + 1):
    for c in coins:
        if c <= v and dp[v - c] + 1 < dp[v]:
            dp[v] = dp[v - c] + 1

print(f"greedy: {greedy(coins, amount)}")
print("dp:", *dp)
used = []
v = amount
while v > 0:
    for c in coins:
        if c <= v and dp[v - c] + 1 == dp[v]:
            used.append(c)
            v -= c
            break
print(f"optimal: {dp[amount]} {join(used)}")
```

```output
greedy: 3 (4 + 1 + 1)
dp: 0 1 2 1 1 2 2
optimal: 2 (3 + 3)
```

```notes
16 = "amount + 1 is never a real answer, so it can stand for \"impossible\" and stays an `int`."
20 = "Each coin is tested as the last one: that's what greedy doesn't do."
```

```typescript name=change.ts
function greedy(coins: number[], amount: number): number[] {
  const used: number[] = [];
  for (const coin of coins.toSorted((a, b) => b - a)) {
    while (coin <= amount) {
      amount -= coin;
      used.push(coin);
    }
  }
  return used;
}

const coins = [1, 3, 4];
const amount = 6;
const dp = new Array<number>(amount + 1).fill(amount + 1);
dp[0] = 0;
for (let v = 1; v <= amount; v++) {
  for (const c of coins) {
    if (c <= v) dp[v] = Math.min(dp[v], dp[v - c] + 1);
  }
}

const used: number[] = [];
for (let v = amount; v > 0; v -= used.at(-1)!) {
  used.push(coins.find((c) => c <= v && dp[v - c] + 1 === dp[v])!);
}

const show = (list: number[]) => `${list.length} (${list.join(" + ")})`;
console.log(`greedy: ${show(greedy(coins, amount))}`);
console.log(`dp: ${dp.join(" ")}`);
console.log(`optimal: ${show(used)}`);
```

```output
greedy: 3 (4 + 1 + 1)
dp: 0 1 2 1 1 2 2
optimal: 2 (3 + 3)
```

```notes
14 = "amount + 1 is never a real answer, so it can stand for \"impossible\". A JS `number` never wraps: past `Number.MAX_SAFE_INTEGER` it loses precision."
18 = "Each coin is tested as the last one: that's what greedy doesn't do."
```

```go name=change.go
package main

import (
	"fmt"
	"slices"
	"strconv"
	"strings"
)

func join(l []int) string {
	var parts []string
	for _, c := range l {
		parts = append(parts, strconv.Itoa(c))
	}
	return "(" + strings.Join(parts, " + ") + ")"
}

func greedy(coins []int, amount int) string {
	var used []int
	for _, c := range slices.Backward(coins) {
		for c <= amount {
			amount -= c
			used = append(used, c)
		}
	}
	return fmt.Sprint(len(used), " ", join(used))
}

func main() {
	coins := []int{1, 3, 4}
	amount := 6
	inf := amount + 1
	dp := slices.Repeat([]int{inf}, amount+1)
	dp[0] = 0
	for v := 1; v <= amount; v++ {
		for _, c := range coins {
			if c <= v && dp[v-c]+1 < dp[v] {
				dp[v] = dp[v-c] + 1
			}
		}
	}

	fmt.Println("greedy:", greedy(coins, amount))
	fmt.Println("dp:", strings.Trim(fmt.Sprint(dp), "[]"))
	var used []int
	for v := amount; v > 0; {
		for _, c := range coins {
			if c <= v && dp[v-c]+1 == dp[v] {
				used = append(used, c)
				v -= c
				break
			}
		}
	}
	fmt.Println("optimal:", dp[amount], join(used))
}
```

```output
greedy: 3 (4 + 1 + 1)
dp: 0 1 2 1 1 2 2
optimal: 2 (3 + 3)
```

```notes
32 = "amount + 1 is never a real answer and adding 1 doesn't wrap around, unlike `math.MaxInt`."
38 = "Each coin is tested as the last one: that's what greedy doesn't do."
```

```kotlin name=change.kt
fun join(used: List<Int>) =
    used.joinToString(" + ", "(", ")")

fun greedy(coins: IntArray, amount: Int): String {
    var left = amount
    val used = mutableListOf<Int>()
    for (c in coins.reversed())
        while (c <= left) {
            left -= c
            used.add(c)
        }
    return "${used.size} ${join(used)}"
}

fun main() {
    val coins = intArrayOf(1, 3, 4)
    val amount = 6
    val inf = amount + 1
    val dp = IntArray(amount + 1) { inf }
    dp[0] = 0
    for (v in 1..amount)
        for (c in coins)
            if (c <= v) dp[v] = minOf(dp[v], dp[v - c] + 1)

    println("greedy: ${greedy(coins, amount)}")
    println("dp: ${dp.joinToString(" ")}")
    val used = mutableListOf<Int>()
    var v = amount
    while (v > 0) {
        val last = coins.first { it <= v && dp[v - it] + 1 == dp[v] }
        used.add(last)
        v -= last
    }
    println("optimal: ${dp[amount]} ${join(used)}")
}
```

```output
greedy: 3 (4 + 1 + 1)
dp: 0 1 2 1 1 2 2
optimal: 2 (3 + 3)
```

```notes
18 = "amount + 1 is never a real answer and adds safely."
23 = "Each coin is tried as the last one."
30 = "first finds a coin that explains dp[v]."
```

```ruby name=change.rb
def greedy(coins, amount)
  coins.reverse.flat_map do |coin|
    count, amount = amount.divmod(coin)
    [coin] * count
  end
end

def join(used) = "(#{used.join(" + ")})"

coins = [1, 3, 4]
amount = 6
inf = amount + 1
dp = Array.new(amount + 1, inf)
dp[0] = 0
1.upto(amount) do |v|
  coins.each do |c|
    dp[v] = [dp[v], dp[v - c] + 1].min if c <= v
  end
end

used = greedy(coins, amount)
puts "greedy: #{used.size} #{join(used)}"
puts "dp: #{dp.join(" ")}"
used = []
v = amount
while v.positive?
  c = coins.find { it <= v && dp[v - it] + 1 == dp[v] }
  used << c
  v -= c
end
puts "optimal: #{dp[amount]} #{join(used)}"
```

```output
greedy: 3 (4 + 1 + 1)
dp: 0 1 2 1 1 2 2
optimal: 2 (3 + 3)
```

```notes
12 = "amount + 1 is never a real answer: it means \"no way yet\"."
16 = "Each coin is tested as the last one: that's what greedy doesn't do."
```

```csharp name=Change.cs
int[] coins = [1, 3, 4];
var amount = 6;
var inf = amount + 1;
var dp = new int[amount + 1];
Array.Fill(dp, inf);
dp[0] = 0;
for (var v = 1; v <= amount; v++)
    foreach (var c in coins)
        if (c <= v && dp[v - c] + 1 < dp[v])
            dp[v] = dp[v - c] + 1;

Console.WriteLine($"greedy: {Greedy(coins, amount)}");
Console.WriteLine($"dp: {string.Join(" ", dp)}");
var used = new List<int>();
for (var v = amount; v > 0;)
{
    foreach (var c in coins)
        if (c <= v && dp[v - c] + 1 == dp[v])
        {
            used.Add(c);
            v -= c;
            break;
        }
}
Console.WriteLine($"optimal: {dp[amount]} {Join(used)}");

static string Greedy(int[] coins, int amount)
{
    var used = new List<int>();
    for (var i = coins.Length - 1; i >= 0; i--)
        while (coins[i] <= amount)
        {
            amount -= coins[i];
            used.Add(coins[i]);
        }
    return $"{used.Count} {Join(used)}";
}

static string Join(List<int> l) =>
    $"({string.Join(" + ", l)})";
```

```output
greedy: 3 (4 + 1 + 1)
dp: 0 1 2 1 1 2 2
optimal: 2 (3 + 3)
```

```notes
3 = "amount + 1 is never a real answer and adding 1 doesn't wrap around, unlike int.MaxValue."
9 = "Each coin is tested as the last one: that's what greedy doesn't do."
```

```panel
kind = "text"
title = "And greedy?"
lines = [
  "Greedy is right in canonical systems, like real-world coins. On an arbitrary set, test a small counterexample before trusting it.",
]
```

## armadilha.java

{{quiz:c4-trap-1}}

# Going deeper: what the interviewer digs into

- Quickselect finds the k-th in O(n) on average, but it changes the array, serves a single query and has an O(n²) worst case. The heap leaves the input alone and fits a stream.
- Top k frequent without a heap: bucket sort by count, which never exceeds n: O(n).
- Exact top k on an endless stream keeps one count per key and grows without limit: a time window with expiry, or an approximate structure.
- Houses in a circle become two linear cases (without the first, without the last). Knowing WHICH houses went in needs the whole table, O(n).

## alem-do-heap.md

```md
# Beyond the heap
- **Quickselect** is quicksort that descends on one side only: pick a pivot, partition and continue where the k-th is.
- Cost n + n/2 + n/4... ≈ 2n: O(n) on average. An always-bad pivot gives O(n²); a random pivot keeps the worst case away.
- **Bucket sort by frequency:** the count never exceeds n. Each element goes in the bucket of its count; sweep from largest to smallest.
- **Endless stream:** exact top k keeps one count per distinct key, and the long tail only grows. Fixed memory calls for a time window with counts that expire, or a **sketch**: a small matrix of counters with hashes, an approximate estimate.
- **Why a min-heap:** in the bounded heap, the top is the one that leaves. The max-heap only works without a limit: heapify builds it from m items in O(m), and k removals add up to O(m + k log m).
```

```panel
kind = "table"
title = "Alternatives"
header = ["Problem", "From the page", "Alternative", "When"]
rows = [
  ["k-th", "heap of size k", "quickselect, O(n) on average", "whole array in memory, one query"],
  ["top k frequent", "count + heap", "bucket sort, O(n)", "frequency bounded by n"],
  ["DP", "table", "recursion + memo", "not every state is reached"],
]
```

## incidente-trending.log

{{quiz:c5-incident-1}}

## Circle.java

```java
import java.util.*;

public class Circle {
    static int rob(int[] houses) {
        int without = 0, with = 0;
        for (int c : houses) {
            int next = Math.max(with, without + c);
            without = with;
            with = next;
        }
        return with;
    }

    static int robCircle(int[] c) {
        if (c.length == 1) return c[0];
        return Math.max(
            rob(Arrays.copyOfRange(c, 0, c.length - 1)),
            rob(Arrays.copyOfRange(c, 1, c.length)));
    }

    public static void main(String[] args) {
        int[] a = {2, 3, 2};     // A
        int[] b = {1, 2, 3, 1};  // B
        System.out.println("linear: " + rob(a));
        System.out.println("A: " + robCircle(a));
        System.out.println("B: " + robCircle(b));
    }
}
```

```output
linear: 4
A: 3
B: 4
```

```notes
8 = "The swap erases the past: the variables hold the total, not the choices. To say which houses went in, keep the whole dp[] and walk backwards: O(n) memory."
16 = "At most one of the ends goes in: reduce it to the problem you already know."
```

```rust name=circle.rs
fn rob(houses: &[i32]) -> i32 {
    let (mut without, mut with) = (0, 0);
    for &c in houses {
        let next = with.max(without + c);
        without = with;
        with = next;
    }
    with
}

fn rob_circle(c: &[i32]) -> i32 {
    if c.len() == 1 {
        return c[0];
    }
    rob(&c[..c.len() - 1]).max(rob(&c[1..]))
}

fn main() {
    let a = [2, 3, 2]; // A
    let b = [1, 2, 3, 1]; // B
    println!("linear: {}", rob(&a));
    println!("A: {}", rob_circle(&a));
    println!("B: {}", rob_circle(&b));
}
```

```output
linear: 4
A: 3
B: 4
```

```notes
5 = "The swap erases the past: the variables hold the total, not the choices. To say which houses went in, keep the whole dp vector and walk backwards: O(n) memory."
15 = "At most one of the ends goes in: reduce it to the problem you already know."
```

```python name=circle.py
def rob(houses):
    before, best = 0, 0
    for c in houses:
        before, best = best, max(best, before + c)
    return best


def rob_circle(c):
    if len(c) == 1:
        return c[0]
    return max(rob(c[:-1]), rob(c[1:]))


a = [2, 3, 2]  # A
b = [1, 2, 3, 1]  # B
print(f"linear: {rob(a)}")
print(f"A: {rob_circle(a)}")
print(f"B: {rob_circle(b)}")
```

```output
linear: 4
A: 3
B: 4
```

```notes
4 = "The right side is evaluated before either name changes. The two variables hold totals, not choices: to list the chosen houses, keep the dp list and walk backwards: O(n)."
11 = "At most one of the ends goes in: reduce it to the problem you already know."
```

```typescript name=circle.ts
function rob(houses: number[]): number {
  let [skipped, best] = [0, 0];
  for (const cash of houses) {
    [skipped, best] = [best, Math.max(best, skipped + cash)];
  }
  return best;
}

function robCircle(houses: number[]): number {
  if (houses.length === 1) return houses[0];
  return Math.max(rob(houses.slice(0, -1)), rob(houses.slice(1)));
}

const a = [2, 3, 2]; // A
const b = [1, 2, 3, 1]; // B
console.log(`linear: ${rob(a)}`);
console.log(`A: ${robCircle(a)}`);
console.log(`B: ${robCircle(b)}`);
```

```output
linear: 4
A: 3
B: 4
```

```notes
4 = "The right side is built before either name changes. The two variables hold totals, not choices: to list the houses, keep the whole dp and walk backwards: O(n) memory."
11 = "At most one of the ends goes in: reduce it to the problem you already know."
```

```go name=circle.go
package main

import "fmt"

func rob(houses []int) int {
	without, with := 0, 0
	for _, c := range houses {
		without, with = with, max(with, without+c)
	}
	return with
}

func robCircle(c []int) int {
	if len(c) == 1 {
		return c[0]
	}
	return max(rob(c[:len(c)-1]), rob(c[1:]))
}

func main() {
	a := []int{2, 3, 2}    // A
	b := []int{1, 2, 3, 1} // B
	fmt.Println("linear:", rob(a))
	fmt.Println("A:", robCircle(a))
	fmt.Println("B:", robCircle(b))
}
```

```output
linear: 4
A: 3
B: 4
```

```notes
8 = "The swap erases the past: the variables hold totals, not choices. To say which houses went in, keep the whole dp slice and walk backwards: O(n) memory."
17 = "At most one of the ends goes in: reduce it to the problem you already know."
```

```kotlin name=circle.kt
fun rob(houses: IntArray): Int {
    var without = 0
    var with = 0
    for (c in houses) {
        val next = maxOf(with, without + c)
        without = with
        with = next
    }
    return with
}

fun robCircle(c: IntArray): Int {
    if (c.size == 1) return c[0]
    return maxOf(
        rob(c.copyOfRange(0, c.size - 1)),
        rob(c.copyOfRange(1, c.size)))
}

fun main() {
    val a = intArrayOf(2, 3, 2)    // A
    val b = intArrayOf(1, 2, 3, 1) // B
    println("linear: ${rob(a)}")
    println("A: ${robCircle(a)}")
    println("B: ${robCircle(b)}")
}
```

```output
linear: 4
A: 3
B: 4
```

```notes
5 = "The swap erases the past: the variables hold the total, not the choices. To say which houses went in, keep the whole dp[] and walk backwards: O(n) memory."
14 = "At most one of the ends goes in: reduce it to the problem you already know."
```

```ruby name=circle.rb
def rob(houses)
  without = with = 0
  houses.each do |c|
    without, with = with, [with, without + c].max
  end
  with
end

def rob_circle(houses)
  return houses[0] if houses.size == 1

  [rob(houses[...-1]), rob(houses[1..])].max
end

a = [2, 3, 2]    # A
b = [1, 2, 3, 1] # B
puts "linear: #{rob(a)}"
puts "A: #{rob_circle(a)}"
puts "B: #{rob_circle(b)}"
```

```output
linear: 4
A: 3
B: 4
```

```notes
4 = "The swap erases the past: variables hold the total, not the choices. To find the houses, keep each one's total in an Array and walk back: O(n) memory."
12 = "At most one of the ends goes in: reduce it to the problem you already know."
```

```csharp name=Circle.cs
int[] a = [2, 3, 2];     // A
int[] b = [1, 2, 3, 1];  // B
Console.WriteLine($"linear: {Rob(a)}");
Console.WriteLine($"A: {RobCircle(a)}");
Console.WriteLine($"B: {RobCircle(b)}");

static int Rob(int[] houses)
{
    int skip = 0, take = 0;
    foreach (var c in houses)
    {
        var next = Math.Max(take, skip + c);
        skip = take;
        take = next;
    }
    return take;
}

static int RobCircle(int[] c)
{
    if (c.Length == 1) return c[0];
    return Math.Max(Rob(c[..^1]), Rob(c[1..]));
}
```

```output
linear: 4
A: 3
B: 4
```

```notes
14 = "The swap erases the past: the variables hold the total, not the choices. To say which houses went in, keep the whole dp[] and walk backwards: O(n) memory."
22 = "At most one of the ends goes in: reduce it to the problem you already know."
```
