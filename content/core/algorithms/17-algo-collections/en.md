+++
title = "Cost of Java collections"
npc = "Storekeeper Custódia"
hello = [
  "At the top of the tower sits the storeroom: the price of every shelf and every drawer.",
  "Before storing a tome, ask how much it costs to find it again.",
]
after = "Big O is the price on the tag. The machine's cache is the toll it doesn't show."

[techniques.treemap-ceiling]
name = "Next one in order"
desc = "For \"the next one from x\", search a sorted structure in O(log n), without scanning every key (in Java, TreeMap with ceilingEntry)."

[techniques.poll-in-order]
name = "Only popping comes out in order"
desc = "A heap guarantees only the top: walking it shows heap order; removing one by one returns smallest to largest (in Java, PriorityQueue and poll)."

[techniques.remove-by-value]
name = "Remove by value"
desc = "Position is not value: in Java, on a List<Integer>, remove(1) removes index 1; to remove the value 1, remove(Integer.valueOf(1))."
[track_titles]
rust = "Rust for collections"
python = "Cost of Python collections"
go = "Cost of Go collections"
js-ts = "Cost of JavaScript collections"
kotlin = "Cost of Kotlin collections"
+++

# Choose by the operation that repeats

- I pick by the operation I repeat most: ArrayList by index, ArrayDeque at the ends, HashMap/HashSet by key, PriorityQueue for the smallest, TreeMap for ordered neighbors.
- Amortized O(1): the ArrayList grows 50% when full; that insertion costs O(n), but the average stays O(1).
- HashMap.get is O(1) on average. With a bad hash, keys share a slot; since Java 8, a slot with 8+ becomes a tree: worst case O(log n).
- A queue is an ArrayDeque, not an ArrayList or LinkedList: a circular array, O(1) at both ends.

## ideia.md

```md
# Choose by the operation that repeats
- **ArrayList**: access by index and `add` at the end.
- **ArrayDeque**: queue and stack, in and out at the ends.
- **HashMap / HashSet**: lookup by key, "have I seen this?".
- **PriorityQueue**: the smallest first.
- **TreeMap**: keys in order and "the next one after X".
Ask which operation runs a thousand times. It chooses the collection.
```

```notes
2 = "`add` is **amortized** O(1): when full, the array grows 50% and copies everything. One expensive insertion, many cheap ones."
3 = "Circular array: head and tail wrap around. Nothing shifts, and there is no node per item as in LinkedList, scattered on the heap."
```

```panel
kind = "table"
title = "Fast and slow spots"
header = ["Collection", "Fast", "Catch"]
rows = [
  ["ArrayList", "`get(i)` O(1)", "`add(0)`, `remove(0)`, `contains` O(n)"],
  ["ArrayDeque", "ends O(1)", "middle O(n)"],
  ["HashMap", "`get` O(1) average", "`containsValue` O(n)"],
  ["PriorityQueue", "`peek` O(1), `poll` O(log n)", "`remove(o)` O(n)"],
  ["TreeMap", "`get`, `ceilingKey` O(log n)", "nothing is O(1)"],
]
```

## Counting.java

```java
import java.util.*;

public class Counting {
    static long steps; // equals + compareTo

    record Id(long v, boolean bad)
            implements Comparable<Id> {
        public int hashCode() {
            return bad ? 42 : Long.hashCode(v);
        }
        public boolean equals(Object o) {
            steps++;
            return o instanceof Id i && i.v == v;
        }
        public int compareTo(Id o) {
            steps++;
            return Long.compare(v, o.v);
        }
    }

    static long find(Collection<Id> c, Id x) {
        steps = 0;
        c.contains(x);
        return steps;
    }

    public static void main(String[] a) {
        for (int n : new int[] {1_000, 4_000}) {
            var list = new ArrayList<Id>();
            var good = new HashSet<Id>();
            var bad = new HashSet<Id>();
            for (long i = 0; i < n; i++) {
                list.add(new Id(i, false));
                good.add(new Id(i, false));
                bad.add(new Id(i, true));
            }
            var x = new Id(n - 1, false);
            var y = new Id(n - 1, true);
            System.out.println("n=" + n
                + " list=" + find(list, x)
                + " set=" + find(good, x)
                + " bad set=" + find(bad, y));
        }
    }
}
```

```output
n=1000 list=1000 set=1 bad set=33
n=4000 list=4000 set=1 bad set=41
```

```notes
4 = "Big O counts steps, not time. With no stopwatch, any machine prints the same."
9 = "With a fixed 42, all share one slot. Without Java 8's tree, finding the last would cost n comparisons."
40 = "The list's `contains` compares one by one: the last costs n. With 4x the items, 4x the steps."
```

## incidente-fila.log

{{quiz:c1-incident-1}}

# Pick the type by the operation that repeats {track=rust}

- I pick by the operation I repeat most: Vec by index, VecDeque at the ends, HashMap/HashSet by key, BinaryHeap for the largest, BTreeMap for ordered neighbors.
- Amortized O(1): a full Vec doubles its capacity; that push costs O(n), but the average stays O(1).
- HashMap lookup is O(1) on average; with a bad hash, keys share a slot with no tree: O(n).
- A queue is a VecDeque, not a Vec with remove(0): O(1) at both ends.

## ideia.md

```md
# Choose by the operation that repeats
- **Vec**: access by index and `push` at the end.
- **VecDeque**: queue and stack, in and out at the ends.
- **HashMap / HashSet**: lookup by key, "have I seen this?".
- **BinaryHeap**: the largest first; `Reverse` for the smallest.
- **BTreeMap**: keys in order and "the next one after X".
Ask which operation runs a thousand times. It chooses the type.
```

```notes
2 = "`push` is **amortized** O(1): when full, the Vec doubles its capacity and moves everything. One expensive push, many cheap ones."
```

```panel
kind = "table"
title = "Fast and slow spots"
header = ["Type", "Fast", "Catch"]
rows = [
  ["Vec", "`v[i]`, `push` O(1)", "`remove(0)`, `contains` O(n)"],
  ["VecDeque", "ends O(1)", "middle O(n)"],
  ["HashMap", "`get` O(1) average", "values O(n)"],
  ["BinaryHeap", "`peek` O(1)", "search O(n)"],
  ["BTreeMap", "`get`, `range` O(log n)", "no O(1)"],
]
```

## counting.rs

```rust
use std::cell::Cell;
use std::collections::HashSet;
use std::hash::{BuildHasherDefault, DefaultHasher, Hash, Hasher};

thread_local! {
    static STEPS: Cell<u64> = const { Cell::new(0) };
}

#[derive(Eq)]
struct Id {
    v: u64,
    bad: bool,
}

impl PartialEq for Id {
    fn eq(&self, other: &Self) -> bool {
        STEPS.with(|s| s.set(s.get() + 1));
        self.v == other.v
    }
}

impl Hash for Id {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let key = if self.bad { 42 } else { self.v };
        key.hash(state);
    }
}

type Fixed = BuildHasherDefault<DefaultHasher>;

fn steps(probe: impl FnOnce() -> bool) -> u64 {
    STEPS.with(|s| s.set(0));
    probe();
    STEPS.with(|s| s.get())
}

fn main() {
    for n in [1_000u64, 4_000] {
        let list: Vec<Id> = (0..n).map(|v| Id { v, bad: false }).collect();
        let mut good: HashSet<Id, Fixed> = HashSet::default();
        let mut bad: HashSet<Id, Fixed> = HashSet::default();
        for v in 0..n {
            good.insert(Id { v, bad: false });
            bad.insert(Id { v, bad: true });
        }
        let x = Id { v: n - 1, bad: false };
        let y = Id { v: n - 1, bad: true };
        println!(
            "n={n} vec={} set={} bad set={}",
            steps(|| list.contains(&x)),
            steps(|| good.contains(&x)),
            steps(|| bad.contains(&y)),
        );
    }
}
```

```output
n=1000 vec=1000 set=1 bad set=1000
n=4000 vec=4000 set=1 bad set=4000
```

```notes
17 = "Big O counts steps, not time: any machine prints the same."
24 = "With a fixed 42, every key shares one slot, and the slot has no tree: the last costs n."
50 = "`contains` on a Vec compares one by one: the last costs n."
```

## incidente-fila.log

{{quiz:c1-incident-2}}

# Pick the structure by the operation that repeats {track=python}

- I pick by the operation I repeat most: list by index, deque at the ends, dict/set by key, heapq for the smallest, a sorted list with bisect for ordered neighbors.
- Amortized O(1): a full list reserves extra room in proportion to its size; that append costs O(n), but the average stays O(1).
- dict lookup is O(1) on average; keys with the same hash pile up and are compared one by one, with no tree: O(n).
- A queue is a collections.deque, not a list with pop(0): O(1) at both ends.

## ideia.md

```md
# Choose by the operation that repeats
- **list**: access by index and `append` at the end.
- **deque**: queue and stack, in and out at the ends.
- **dict / set**: lookup by key, "have I seen this?".
- **heapq**: the smallest first, on top of a list.
- **bisect**: a sorted list, to find "the next one after X".
Ask which operation runs a thousand times. It chooses the structure.
```

```notes
2 = "`append` is **amortized** O(1): the list grows in jumps, not one slot at a time."
6 = "`bisect` finds the place in O(log n); inserting there with `insort` still shifts items, O(n)."
```

```panel
kind = "table"
title = "Fast and slow spots"
header = ["Structure", "Fast", "Catch"]
rows = [
  ["list", "`a[i]`, `append` O(1)", "`pop(0)`, `in` O(n)"],
  ["deque", "ends O(1)", "middle O(n)"],
  ["dict / set", "lookup O(1) average", "search by value O(n)"],
  ["heapq", "`h[0]` O(1), `heappop` O(log n)", "search O(n)"],
  ["sorted list", "`bisect` O(log n)", "insert O(n)"],
]
```

## counting.py

```python
steps = 0  # how many times __eq__ ran


class Id:
    def __init__(self, v, bad=False):
        self.v = v
        self.bad = bad

    def __hash__(self):
        return 42 if self.bad else hash(self.v)

    def __eq__(self, other):
        global steps
        steps += 1
        return self.v == other.v


def find(container, x):
    global steps
    steps = 0
    assert x in container
    return steps


for n in (1_000, 4_000):
    items = [Id(i) for i in range(n)]
    good = {Id(i) for i in range(n)}
    bad = {Id(i, bad=True) for i in range(n)}
    x, y = Id(n - 1), Id(n - 1, bad=True)
    print(f"n={n} list={find(items, x)}"
          f" set={find(good, x)} bad set={find(bad, y)}")
```

```output
n=1000 list=1000 set=1 bad set=1361
n=4000 list=4000 set=1 bad set=5157
```

```notes
10 = "With a fixed 42, every key has the same hash and `__eq__` has to tell them apart."
25 = "Big O counts steps, not time: no stopwatch here."
```

## incidente-fila.log

{{quiz:c1-incident-3}}

# Pick the type by the operation that repeats {track=go}

- I pick by the operation I repeat most: slice by index, map by key, container/heap for the smallest, a sorted slice for neighbors.
- Amortized O(1): a full slice makes append move to a bigger array; that append costs O(n), the average stays O(1).
- Map lookup is O(1) on average.
- A queue can be q = q[1:], O(1); slices.Delete(q, 0, 1) shifts everything.

## ideia.md

```md
# Choose by the operation that repeats
- **slice**: access by index and `append` at the end.
- **map**: lookup by key, "have I seen this?". A set is `map[K]bool`.
- **Queue**: append at the end, leave with `q = q[1:]`. Go has no deque type.
- **container/heap**: the smallest first, on top of a slice.
- **Sorted slice** with `slices.BinarySearch`: "the next one after X".
Ask which operation runs a thousand times. It chooses the structure.
```

```notes
2 = "`append` is **amortized** O(1): the capacity grows in jumps, so most appends copy nothing."
4 = "`q = q[1:]` only moves the start: no item is copied, however long the queue is."
```

```panel
kind = "table"
title = "Fast and slow spots"
header = ["Structure", "Fast", "Catch"]
rows = [
  ["slice", "`s[i]`, `append` O(1)", "`slices.Delete` at 0 O(n)"],
  ["map", "lookup O(1) average", "search by value O(n)"],
  ["heap", "`h[0]` O(1), `heap.Pop` O(log n)", "search O(n)"],
  ["sorted slice", "`BinarySearch` O(log n)", "insert O(n)"],
]
```

## counting.go

```go
package main

import (
	"fmt"
	"slices"
	"strconv"
)

// comparisons made by a linear search and by a binary search
func steps(ids []int, x int) (linear, binary int) {
	_ = slices.IndexFunc(ids, func(id int) bool {
		linear++
		return id == x
	})
	_, _ = slices.BinarySearchFunc(ids, x, func(id, x int) int {
		binary++
		return id - x
	})
	return linear, binary
}

// how often append had to move to a bigger array
func moves(n int) (times int) {
	var s []string
	for i := range n {
		before := cap(s)
		s = append(s, strconv.Itoa(i))
		if cap(s) != before {
			times++
		}
	}
	return times
}

func main() {
	for _, n := range []int{1_000, 4_000} {
		ids := make([]int, n)
		for i := range ids {
			ids[i] = i
		}
		linear, binary := steps(ids, n-1)
		fmt.Printf("n=%d linear=%d binary=%d moves=%d\n",
			n, linear, binary, moves(n))
	}
}
```

```output
n=1000 linear=1000 binary=11 moves=10
n=4000 linear=4000 binary=13 moves=14
```

```notes
11 = "Big O counts steps, not time: any machine prints the same."
28 = "A change of capacity means `append` moved: 10 times in 1,000 appends."
```

## incidente-fila.log

{{quiz:c1-incident-4}}

# Pick the structure by the operation that repeats {track=js-ts}

- I pick by the operation I repeat most: array by index and end, Map and Set by key.
- JavaScript has no built-in deque, heap or sorted map: I write the little one I need.
- `push` is amortized O(1): the array grows in jumps.
- `shift` renumbers every item left; V8 shortcuts it only for small arrays.

## ideia.md

```md
# Choose by the operation that repeats
- **Array**: `a[i]`, `push` and `pop` are cheap; `includes` reads item by item.
- **Set / Map**: lookup by key, "have I seen this?".
- **Queue**: an array plus a head index, so nothing moves.
- **Heap**: the smallest first. You write it over an array.
- **Sorted array** and binary search: "the next one after X".
Ask which operation runs a thousand times. It chooses the structure.
```

```notes
4 = "A head index leaves taken items in the array: cut them off now and then."
```

```panel
kind = "table"
title = "Fast and slow spots"
header = ["Structure", "Fast", "Catch"]
rows = [
  ["array", "`a[i]`, `push` O(1)", "`unshift`, `includes` O(n)"],
  ["Set / Map", "lookup sublinear, O(1) in V8", "search by value O(n)"],
  ["heap", "top O(1), pop O(log n)", "search O(n)"],
  ["sorted array", "search O(log n)", "insert O(n)"],
]
```

## counting.ts

```typescript
// writes made by one shift(), counted through a Proxy
function shiftWrites(n: number): number {
  let writes = 0;
  const line = new Proxy(Array.from({ length: n }, (_, i) => i), {
    set(target, key, value) {
      writes++;
      return Reflect.set(target, key, value);
    },
  });
  line.shift();
  return writes;
}

// how many items a linear search reads to reach the last one
function looks(ids: number[], x: number): number {
  let count = 0;
  ids.find((id) => {
    count++;
    return id === x;
  });
  return count;
}

for (const n of [1_000, 4_000]) {
  const ids = Array.from({ length: n }, (_, i) => i);
  console.log(`n=${n} shift=${shiftWrites(n)} find=${looks(ids, n - 1)}`);
}
```

```output
n=1000 shift=1000 find=1000
n=4000 shift=4000 find=4000
```

```notes
4 = "A `Proxy` runs our code on each write, so we can count them."
10 = "Writes each other item one place down, then `length`: n writes. Big O counts that, not time."
```

## incidente-fila.log

{{quiz:c1-incident-5}}

# Pick the collection by the operation that repeats {track=kotlin}

- I pick by the operation I repeat most: ArrayList by index, ArrayDeque at the ends, set or map by key, PriorityQueue for the smallest, TreeMap for ordered neighbors.
- Amortized O(1): the ArrayList grows 50% when full; that insertion costs O(n), but the average stays O(1).
- A map's get is O(1) on average. With a bad hash, keys share a slot; on the JVM, a slot with 8+ becomes a tree: worst case O(log n) for Comparable keys.
- A queue is an ArrayDeque, not a list: a circular array, O(1) at both ends.

## ideia.md

```md
# Choose by the operation that repeats
- `mutableListOf`: an ArrayList, access by index and `add` at the end.
- `ArrayDeque` (from `kotlin.collections`): queue and stack, in and out at the ends.
- `mutableMapOf` / `mutableSetOf`: lookup by key, in insertion order.
- `PriorityQueue` (from `java.util`): the smallest first.
- `TreeMap` (from `java.util`): keys in order and "the next one after X".
`associateBy` with a repeated key keeps the last one.
A **Sequence** is lazy: it stores nothing and reruns at each traversal.
```

```notes
2 = "`add` is **amortized** O(1): when full, the array grows 50% and copies everything."
3 = "Circular array: head and tail wrap around, so nothing shifts when the front leaves."
```

```panel
kind = "table"
title = "Fast and slow spots"
header = ["Collection", "Fast", "Catch"]
rows = [
  ["ArrayList", "`list[i]` O(1)", "`add(0, x)`, `removeAt(0)`, `in` O(n)"],
  ["ArrayDeque", "ends O(1)", "middle O(n)"],
  ["HashMap, HashSet", "`get` O(1) average", "`containsValue` O(n)"],
  ["PriorityQueue", "`peek` O(1), `poll` O(log n)", "`remove(o)` O(n)"],
  ["TreeMap", "`get`, `ceilingKey` O(log n)", "nothing is O(1)"],
]
```

## counting.kt

```kotlin
var steps = 0L // equals + compareTo

data class Id(val v: Long, val bad: Boolean) : Comparable<Id> {
    override fun hashCode() = if (bad) 42 else v.hashCode()

    override fun equals(other: Any?): Boolean {
        steps++
        return other is Id && other.v == v
    }

    override fun compareTo(other: Id): Int {
        steps++
        return v.compareTo(other.v)
    }
}

fun find(c: Collection<Id>, x: Id): Long {
    steps = 0
    c.contains(x)
    return steps
}

fun main() {
    for (n in listOf(1_000, 4_000)) {
        val list = mutableListOf<Id>()
        val good = mutableSetOf<Id>()
        val bad = mutableSetOf<Id>()
        for (i in 0L until n) {
            list.add(Id(i, false))
            good.add(Id(i, false))
            bad.add(Id(i, true))
        }
        val x = Id(n - 1L, false)
        val y = Id(n - 1L, true)
        println("n=$n list=${find(list, x)}" +
            " set=${find(good, x)}" +
            " bad set=${find(bad, y)}")
    }
}
```

```output
n=1000 list=1000 set=1 bad set=33
n=4000 list=4000 set=1 bad set=41
```

```notes
1 = "Big O counts steps, not time. With no stopwatch, any machine prints the same."
4 = "With a fixed 42, all share one slot. Without the tree, finding the last would cost n comparisons."
19 = "The list compares one by one: the last costs n. With 4x the items, 4x the steps."
```

## incidente-filtro.log

{{quiz:c1-incident-6}}

# Order has a price

- HashMap makes no promise of order; LinkedHashMap remembers insertion order; TreeMap keeps the keys sorted and pays O(log n) per operation.
- TreeMap answers neighborhood questions in O(log n): floor, lower, ceiling and higher. In a HashMap, it would mean scanning every key.
- PriorityQueue is a heap: it only guarantees the smallest at the top. In order, only with poll in sequence.
- TreeMap uses the Comparator as equality: two items that compare 0 become one.

## ideia.md

```md
# Every order has a price
- **None**: `HashMap`, `HashSet`. O(1) average.
- **Insertion**: `LinkedHashMap`, `LinkedHashSet`. Removes duplicates and keeps the order.
- **Sorted**: `TreeMap`, `TreeSet`. O(log n) and navigation.
- **Priority**: `PriorityQueue`. Only the top is in order.
```

```notes
2 = "`Map.of` also makes no promise of iteration order."
3 = "With `accessOrder = true`, LinkedHashMap becomes the LRU (Least Recently Used) cache from the hash tables master."
4 = "TreeMap and TreeSet decide \"equal\" by the comparator: if it returns 0, it is the same key, whatever `equals` says."
```

```panel
kind = "table"
title = "Navigating the TreeMap"
caption = "All return null if there is none. ConcurrentSkipListMap has the same methods, for multiple threads."
header = ["Method", "Returns"]
rows = [
  ["`floorKey(x)`", "largest key ≤ x"],
  ["`lowerKey(x)`", "largest key < x"],
  ["`ceilingKey(x)`", "smallest key ≥ x"],
  ["`higherKey(x)`", "smallest key > x"],
]
```

## Schedule.java

```java
import java.util.*;

public class Schedule {
    public static void main(String[] a) {
        // TreeMap: neighbors in order, O(log n)
        var schedule = new TreeMap<Integer, String>();
        schedule.put(9, "backup");
        schedule.put(13, "report");
        schedule.put(18, "cleanup");
        System.out.println("after 10: "
            + schedule.ceilingEntry(10));
        System.out.println("before 10: "
            + schedule.floorEntry(10));
        System.out.println("after 13: "
            + schedule.higherEntry(13));

        // PriorityQueue: iterating is not sorting
        var pq = new PriorityQueue<Integer>(
            List.of(5, 1, 4, 2, 3));
        System.out.println("for-each: " + pq);
        var order = new ArrayList<Integer>();
        while (!pq.isEmpty()) order.add(pq.poll());
        System.out.println("poll: " + order);
    }
}
```

```output
after 10: 13=report
before 10: 9=backup
after 13: 18=cleanup
for-each: [1, 2, 4, 5, 3]
poll: [1, 2, 3, 4, 5]
```

```notes
15 = "13 exists, but `higher` wants strictly greater. `ceilingEntry(13)` would return 13 itself."
20 = "The heap only guarantees parent ≤ children; siblings come in any order. `toString` shows the heap's array."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Every order has a price {track=rust}

- HashMap makes no promise of order, and the order changes from run to run; std has no LinkedHashMap; BTreeMap keeps the keys sorted and pays O(log n) per operation.
- BTreeMap answers neighborhood questions in O(log n) with range: the first of range(x..) is the ceiling, the last of range(..=x) is the floor. In a HashMap, it would mean scanning every key.
- BinaryHeap is a max-heap: it only guarantees the largest at the top. In order, only with pop in sequence.
- BTreeMap and BTreeSet use Ord as equality: two items that compare Equal become one.

## ideia.md

```md
# Every order has a price
- **None**: `HashMap`, `HashSet`. O(1) average, and the order changes between runs.
- **Insertion**: not in `std`. A `Vec` of keys beside the map, or the `indexmap` crate.
- **Sorted**: `BTreeMap`, `BTreeSet`. O(log n) and `range`.
- **Priority**: `BinaryHeap`. Only the top is in order.
```

```notes
2 = "The order comes from a random seed, chosen for each map. It also protects the table from forged collisions."
3 = "`indexmap` is a crate, not part of `std`: a hash map that keeps the insertion order."
4 = "`BTreeMap` and `BTreeSet` decide \"equal\" with `Ord`: if `cmp` gives `Equal`, it is the same key, whatever `==` says."
```

```panel
kind = "table"
title = "Navigating the BTreeMap"
caption = "All give None if there is none. `first_key_value` and `last_key_value` give the ends."
header = ["Call", "Gives"]
rows = [
  ["`range(..=x).next_back()`", "largest key ≤ x"],
  ["`range(..x).next_back()`", "largest key < x"],
  ["`range(x..).next()`", "smallest key ≥ x"],
  ["`range((Excluded(x), Unbounded)).next()`", "smallest key > x"],
]
```

## schedule.rs

```rust
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};
use std::ops::Bound::{Excluded, Unbounded};

fn main() {
    // BTreeMap: neighbors in order, O(log n)
    let mut schedule = BTreeMap::new();
    schedule.insert(9, "backup");
    schedule.insert(13, "report");
    schedule.insert(18, "cleanup");
    println!("after 10: {:?}", schedule.range(10..).next());
    println!("before 10: {:?}", schedule.range(..=10).next_back());
    println!("after 13: {:?}", schedule.range((Excluded(13), Unbounded)).next());

    // BinaryHeap: iterating is not sorting
    let mut heap = BinaryHeap::from([5, 1, 4, 2, 3]);
    println!("iter: {:?}", heap.iter().collect::<Vec<_>>());
    let mut order = Vec::new();
    while let Some(n) = heap.pop() {
        order.push(n);
    }
    println!("pop: {:?}", order);
    let mut min_heap = BinaryHeap::from([Reverse(5), Reverse(1), Reverse(3)]);
    println!("smallest: {:?}", min_heap.pop().map(|r| r.0));
}
```

```output
after 10: Some((13, "report"))
before 10: Some((9, "backup"))
after 13: Some((18, "cleanup"))
iter: [5, 3, 4, 2, 1]
pop: [5, 4, 3, 2, 1]
smallest: Some(1)
```

```notes
13 = "13 exists, but `Excluded` wants strictly greater. `range(13..)` would return 13 itself."
17 = "The heap only guarantees parent ≥ children; siblings come in any order. `iter` walks the heap's array."
```

## armadilha.rs

{{quiz:c2-trap-2}}

# Every order has a price {track=python}

- dict keeps insertion order, set promises no order, and the stdlib has no sorted map: I keep a sorted list and search it with bisect.
- bisect answers neighbor questions in O(log n): bisect_left is the ceiling, bisect_right - 1 is the floor. Inserting into the list still costs O(n).
- heapq keeps a list as a min-heap: only h[0] is surely the smallest. In order, only with heappop in sequence.
- bisect and heapq compare items with <, so the items need an order.

## ideia.md

```md
# Every order has a price
- **None**: `set`. O(1) average.
- **Insertion**: `dict`. It removes duplicate keys and keeps the order.
- **Sorted**: a `list` kept with `insort`, searched with `bisect`.
- **Priority**: `heapq`. Only the first item is in place.
```

```notes
3 = "`list(dict.fromkeys(items))` removes duplicates and keeps the first appearance."
4 = "`bisect` trusts that the list is sorted and never checks it."
```

```panel
kind = "table"
title = "Neighbors in a sorted list"
caption = "An index of -1 or len(a) means there is none: check it before reading."
header = ["Index", "Gives"]
rows = [
  ["`bisect_right(a, x) - 1`", "largest item ≤ x"],
  ["`bisect_left(a, x) - 1`", "largest item < x"],
  ["`bisect_left(a, x)`", "smallest item ≥ x"],
  ["`bisect_right(a, x)`", "smallest item > x"],
]
```

## schedule.py

```python
import heapq
from bisect import bisect_left, bisect_right

# a sorted list of hours beside the dict of jobs
jobs = {9: "backup", 13: "report", 18: "cleanup"}
hours = sorted(jobs)


def show(label, i):
    print(f"{label}: {hours[i]}={jobs[hours[i]]}")


show("after 10", bisect_left(hours, 10))
show("before 10", bisect_right(hours, 10) - 1)
show("after 13", bisect_right(hours, 13))

# heapq: iterating is not sorting
heap = []
for n in [5, 1, 4, 2, 3]:
    heapq.heappush(heap, n)
print("iter:", heap)
order = [heapq.heappop(heap) for _ in range(len(heap))]
print("heappop:", order)
```

```output
after 10: 13=report
before 10: 9=backup
after 13: 18=cleanup
iter: [1, 2, 4, 5, 3]
heappop: [1, 2, 3, 4, 5]
```

```notes
15 = "13 is in the list, and `bisect_right` goes past it: strictly greater."
21 = "The heap only guarantees parent ≤ children; siblings come in any order."
```

## armadilha.py

{{quiz:c2-trap-3}}

# Every order has a price {track=go}

- A map promises no order, and for range over it changes between runs; insertion order takes a slice of keys beside it.
- A sorted slice answers neighbor questions in O(log n) with slices.BinarySearch; inserting still costs O(n).
- slices.Sorted(maps.Keys(m)) gives the keys of a map in order.
- container/heap keeps a slice as a heap: only h[0] is surely the smallest. In order, only with heap.Pop in sequence.

## ideia.md

```md
# Every order has a price
- **None**: `map`. O(1) average, and `for range` order changes between runs.
- **Insertion**: not in the `std`. A slice of keys beside the map.
- **Sorted**: a slice kept sorted, searched with `slices.BinarySearch`.
- **Priority**: `container/heap`. Only the first item is in place.
```

```notes
4 = "`BinarySearch` gives where `x` is or would go, and whether it is there. It never checks that the slice is sorted."
5 = "You write `Len`, `Less`, `Swap`, `Push` and `Pop`; `Less` decides what comes out first."
```

```panel
kind = "table"
title = "Neighbors with BinarySearch"
caption = "`i, found := slices.BinarySearch(s, x)`. An index equal to `len(s)` means there is none."
header = ["You want", "Index"]
rows = [
  ["smallest item ≥ x", "`i`"],
  ["smallest item > x", "`i+1` if `found`, else `i`"],
]
```

## schedule.go

```go
package main

import (
	"container/heap"
	"fmt"
	"maps"
	"slices"
)

// MinHeap: the methods container/heap asks for
type MinHeap []int

func (h MinHeap) Len() int           { return len(h) }
func (h MinHeap) Less(i, j int) bool { return h[i] < h[j] }
func (h MinHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *MinHeap) Push(x any)        { *h = append(*h, x.(int)) }
func (h *MinHeap) Pop() any {
	last := (*h)[len(*h)-1]
	*h = (*h)[:len(*h)-1]
	return last
}

func main() {
	// a sorted slice of the map's keys
	jobs := map[int]string{18: "cleanup", 9: "backup", 13: "report"}
	hours := slices.Sorted(maps.Keys(jobs))
	i, _ := slices.BinarySearch(hours, 10)
	fmt.Println("after 10:", hours[i], jobs[hours[i]])
	i, found := slices.BinarySearch(hours, 13)
	if found {
		i++ // strictly after
	}
	fmt.Println("after 13:", hours[i], jobs[hours[i]])

	// a heap: walking the slice is not sorting
	h := &MinHeap{}
	for _, n := range []int{5, 1, 4, 2, 3} {
		heap.Push(h, n)
	}
	fmt.Println("slice:", *h)
	var order []int
	for h.Len() > 0 {
		order = append(order, heap.Pop(h).(int))
	}
	fmt.Println("heap.Pop:", order)
}
```

```output
after 10: 13 report
after 13: 18 cleanup
slice: [1 2 4 5 3]
heap.Pop: [1 2 3 4 5]
```

```notes
31 = "13 is in the slice: step past it to get strictly after."
40 = "The heap only guarantees parent ≤ children; siblings come in any order."
```

## armadilha.go

{{quiz:c2-trap-4}}

# Every order has a price {track=js-ts}

- Map and Set remember insertion order; the language has no sorted map or set.
- For neighbors: a sorted array and binary search, O(log n) to find, O(n) to insert.
- For the smallest first: a heap. Only the top is guaranteed; in order only by popping.

## ideia.md

```md
# Every order has a price
- **Arrival**: `Map`, `Set`. They iterate as items came in.
- **Sorted**: an array you keep in order, searched by halving.
  `localeCompare` tells which of two texts comes first.
- **Priority**: a heap. Only `heap[0]` is surely in place.
```

```notes
5 = "Parent ≤ children says nothing about two siblings."
```

```panel
kind = "table"
title = "Neighbors with lowerBound"
header = ["You want", "Read"]
rows = [
  ["smallest item ≥ x", "`a[i]`, with `i = lowerBound(a, x)`"],
  ["no item ≥ x", "`i === a.length`: nothing to read"],
]
```

## schedule.ts

```typescript
// first index whose item is >= x, or a.length if there is none
function lowerBound(a: number[], x: number): number {
  let [low, high] = [0, a.length];
  while (low < high) {
    const mid = (low + high) >>> 1;
    if (a[mid]! < x) low = mid + 1;
    else high = mid;
  }
  return low;
}

// a min-heap in an array: each parent is <= its children
function heapPush(heap: number[], x: number): void {
  let i = heap.length;
  while (i > 0 && heap[(i - 1) >> 1]! > x) {
    heap[i] = heap[(i - 1) >> 1]!;
    i = (i - 1) >> 1;
  }
  heap[i] = x;
}

function heapPop(heap: number[]): number {
  const top = heap[0]!;
  const last = heap.pop()!;
  let i = 0;
  for (let c = 1; c < heap.length; c = 2 * i + 1) {
    if (c + 1 < heap.length && heap[c + 1]! < heap[c]!) c++;
    if (heap[c]! >= last) break;
    heap[i] = heap[c]!;
    i = c;
  }
  if (heap.length > 0) heap[i] = last;
  return top;
}

const hours = [9, 13, 18];
console.log("at or after 10:", hours[lowerBound(hours, 10)]);

const heap: number[] = [];
for (const n of [5, 1, 4, 2, 3]) heapPush(heap, n);
console.log("array:", heap);
console.log("popped:", Array.from({ length: 5 }, () => heapPop(heap)));
```

```output
at or after 10: 13
array: [ 1, 2, 4, 5, 3 ]
popped: [ 1, 2, 3, 4, 5 ]
```

```notes
2 = "Halves the range until one index is left."
22 = "Moves the smaller child up until the old last item fits."
41 = "The array is a heap, not a sorted list: 5 sits before 3."
```

## armadilha.ts

{{quiz:c2-trap-5}}

# Every order has a price {track=kotlin}

- hashMapOf promises no order; mutableMapOf remembers insertion order; TreeMap keeps the keys sorted and pays O(log n) per operation.
- A TreeMap answers neighborhood questions in O(log n): floor, lower, ceiling and higher. In a HashMap, it would mean scanning every key.
- PriorityQueue is a heap: it only guarantees the smallest at the top. In order, only with poll in sequence.
- TreeMap uses the Comparator as equality: two keys that compare 0 become one.

## ideia.md

```md
# Every order has a price
- **None**: `hashMapOf`, `hashSetOf`. O(1) average.
- **Insertion**: `mutableMapOf`, `mutableSetOf`, `linkedMapOf`.
- **Sorted**: `TreeMap`, `TreeSet`, from `java.util`. O(log n) and navigation.
- **Priority**: `PriorityQueue`. Only the top is in order.
- **Comparator**: `compareBy`, `compareByDescending`, `thenBy`.
`toSortedMap()` returns a new map with the entries of that moment, not a view of the original.
```

```notes
3 = "The default `mutableMapOf` is a LinkedHashMap: order costs one extra link per entry."
4 = "A sorted set or map treats \"compares 0\" as the same key, whatever `equals` says."
```

```panel
kind = "table"
title = "Navigating the TreeMap"
caption = "All return null if there is none."
header = ["Method", "Returns"]
rows = [
  ["`floorKey(x)`", "largest key ≤ x"],
  ["`lowerKey(x)`", "largest key < x"],
  ["`ceilingKey(x)`", "smallest key ≥ x"],
  ["`higherKey(x)`", "smallest key > x"],
]
```

## schedule.kt

```kotlin
import java.util.PriorityQueue
import java.util.TreeMap

fun main() {
    // TreeMap: neighbors in order, O(log n)
    // sortedMapOf returns SortedMap: no ceiling there
    val schedule = TreeMap<Int, String>()
    schedule[9] = "backup"
    schedule[13] = "report"
    schedule[18] = "cleanup"
    println("after 10: ${schedule.ceilingEntry(10)}")
    println("before 10: ${schedule.floorEntry(10)}")
    println("after 13: ${schedule.higherEntry(13)}")

    // PriorityQueue: iterating is not sorting
    val pq = PriorityQueue(listOf(5, 1, 4, 2, 3))
    println("for: $pq")
    val order = mutableListOf<Int>()
    while (pq.isNotEmpty()) order.add(pq.poll())
    println("poll: $order")
}
```

```output
after 10: 13=report
before 10: 9=backup
after 13: 18=cleanup
for: [1, 2, 4, 5, 3]
poll: [1, 2, 3, 4, 5]
```

```notes
15 = "13 exists, but `higher` wants strictly greater. `ceilingEntry(13)` would return 13 itself."
19 = "The heap only guarantees parent ≤ children; siblings come in any order. `toString` shows the heap's array."
```

## armadilha.kt

{{quiz:c2-trap-6}}

# The API that bites

- On a List<Integer>, remove(1) removes index 1; to remove the value, remove(Integer.valueOf(1)).
- List.of, List.copyOf and stream().toList() are immutable, and Arrays.asList has a fixed size: add on them throws UnsupportedOperationException.
- Removing inside a for-each throws ConcurrentModificationException; I use removeIf or Iterator.remove.
- new HashMap<>(n) still resizes: n is the capacity and the limit is 75% of it. For n items, HashMap.newHashMap(n), from Java 19.

## ideia.md

```md
# Five bites of the API (Application Programming Interface)
- `remove(1)` on a `List<Integer>` removes **index** 1, not the value.
- `List.of`, `List.copyOf` and `toList()` are **immutable**: `add` throws an exception.
- Removing in a **for-each** throws `ConcurrentModificationException`: use `removeIf`.
- `new HashMap<>(1000)` resizes before 1,000 items: the limit is 75% of the capacity.
- **Mutable key**: change a field used by `hashCode` after the `put`, and the entry vanishes.
```

```notes
6 = "It stays in the old hash's slot, and `get` looks in the new one. A key is a record or an immutable object."
```

```panel
kind = "table"
title = "Can you add?"
header = ["List", "add?"]
rows = [
  ["`List.of`, `List.copyOf`", "no"],
  ["`stream().toList()`", "no (Java 16)"],
  ["`Collectors.toList()`", "yes in practice, no promise"],
  ["`Arrays.asList`", "`set` yes, `add` no"],
  ["`Collections.unmodifiableList`", "no, but it is a view: changing the original shows up in it"],
]
```

## Bites.java

```java
import java.util.*;
import java.util.stream.*;

public class Bites {
    public static void main(String[] a) {
        // remove(int) removes the index
        var ids = new ArrayList<>(List.of(1, 2, 3));
        ids.remove(1);
        System.out.println("remove(1): " + ids);
        // remove(Object) removes the value
        ids = new ArrayList<>(List.of(1, 2, 3));
        ids.remove(Integer.valueOf(1));
        System.out.println("remove(valueOf(1)): "
            + ids);

        var view = Arrays.asList(1, 2, 3);
        view.set(0, 9);
        try { view.add(4); }
        catch (UnsupportedOperationException e) {
            System.out.println("asList: set ok "
                + view + ", add no");
        }
        var names = Stream.of("ana", "bia")
            .toList();
        try { names.add("caio"); }
        catch (UnsupportedOperationException e) {
            System.out.println("toList: add no");
        }

        var nums = new ArrayList<>(List.of(1, 2, 3));
        try {
            for (Integer n : nums)
                if (n == 1) nums.remove(n);
        } catch (ConcurrentModificationException e) {
            System.out.println("for-each: "
                + e.getClass().getSimpleName());
        }
        nums.removeIf(n -> n == 2);
        System.out.println("removeIf: " + nums);
    }
}
```

```output
remove(1): [1, 3]
remove(valueOf(1)): [2, 3]
asList: set ok [9, 2, 3], add no
toList: add no
for-each: ConcurrentModificationException
removeIf: [3]
```

```notes
24 = "`Collectors.toList()` returns an ArrayList in practice; `Stream.toList()` is immutable."
33 = "The 1 was removed, but the iterator notices the change on the next step and throws the exception."
```

## incidente-tolist.log

{{quiz:c3-incident-1}}

# What the compiler lets through {track=rust}

- On a Vec, remove(i) takes an index, with no overload: to remove by value, retain.
- A missing key is None, not null: map[&k] and unwrap() panic on it.
- A binding is immutable until mut, and removing inside a for over the same Vec does not compile (E0502): retain.
- with_capacity(n) reserves room, but len stays 0. A key is &K, never &mut K.

## ideia.md

```md
# Six bites of the API (Application Programming Interface)
- `remove(1)` on a `Vec` removes **index** 1, not the value. For a value, `retain`.
- No `null`: `get` returns an `Option`; `map[&k]` and `unwrap()` **panic** on a missing key.
- A binding is **immutable** until `mut`: `push` does not compile.
- A **for** over a `Vec` that removes from it does not compile (E0502): `retain`.
- `with_capacity(1000)` reserves room, with `len` still 0.
- A key is **read-only**: `iter_mut` gives `&K` and `&mut V`.
```

```notes
7 = "Changing a field used by `hash` under the table's feet would lose the entry. Interior mutability (`Cell`) can still do it, and it is a bug."
```

```panel
kind = "table"
title = "Can you push?"
header = ["Value", "push?"]
rows = [
  ["`let v = vec![1]`", "no: E0596"],
  ["`let mut v = vec![1]`", "yes"],
  ["`&v` or `&[i32]`", "no: read-only view"],
  ["`&mut v`", "yes, while no other borrow is alive"],
  ["`let mut a = [1, 2]`", "no: an array has a fixed size"],
]
```

## bites.rs

```rust
use std::collections::HashMap;

fn main() {
    // remove(i) takes an index, not a value
    let mut ids = vec![1, 2, 3];
    ids.remove(1);
    println!("remove(1): {:?}", ids);
    // retain keeps what the test accepts: remove by value
    let mut ids = vec![1, 2, 3];
    ids.retain(|&n| n != 1);
    println!("retain: {:?}", ids);

    // a missing key is None, not null
    let stock = HashMap::from([("A1", 5), ("B2", 0)]);
    println!("get Z9: {:?}", stock.get("Z9"));

    // with_capacity(n) holds n items without resizing
    let mut map = HashMap::with_capacity(1000);
    let before = map.capacity();
    println!("len: {}", map.len());
    for i in 0..1000 {
        map.insert(i, i);
    }
    println!("same capacity: {}", map.capacity() == before);
    println!("holds 1000: {}", before >= 1000);

    // retain also works on a HashMap, with no iterator in the way
    map.retain(|k, _| k % 2 == 0);
    println!("kept: {}", map.len());
}
```

```output
remove(1): [1, 3]
retain: [2, 3]
get Z9: None
len: 0
same capacity: true
holds 1000: true
kept: 500
```

```notes
6 = "There is no overload: `remove` takes only an index. For a value, `retain`."
15 = "A missing key is `None`; `stock[\"Z9\"]` would panic."
18 = "`with_capacity` reserves room and adds no items: `len` stays 0."
28 = "`retain` removes during the walk, and the borrow checker agrees: the loop lives inside the std."
```

## refuses.rs

```rust
fn main() {
    let mut nums = vec![1, 2, 3];
    for n in &nums {
        if *n == 1 {
            nums.remove(0);
        }
    }
}
```

```output
error[E0502]: cannot borrow `nums` as mutable because it is also borrowed as immutable
 --> refuses.rs:5:13
  |
3 |       for n in &nums {
  |       -        -----
  |       |        |
  |       |        immutable borrow occurs here
  |  _____|        immutable borrow later used here
  | |
4 | |         if *n == 1 {
5 | |             nums.remove(0);
  | |             ^^^^^^^^^^^^^^ mutable borrow occurs here
6 | |         }
7 | |     }
  | |_____- this for loop borrows `nums` immutably, preventing mutation within its body
  |
  = help: consider using an index-based loop instead, or collecting modifications into a separate collection

For more information about this error, try `rustc --explain E0502`.
error: could not compile `refuses` (bin "refuses") due to 1 previous error
```

```notes
5 = "The `for` holds a shared borrow of `nums` to the end; `remove` needs a mutable one."
```

## incidente-tolist.log

{{quiz:c3-incident-2}}

# What Python lets through {track=python}

- remove(x) deletes the first equal value; pop(i) and del a[i] take a position.
- Removing from a list inside a for over it raises nothing and skips items; a dict or set that changes size during its for raises RuntimeError.
- A missing key: d[k] raises KeyError, get returns None, and a defaultdict creates the key just by being read.
- [[0] * 3] * 2 repeats a reference: the two rows are one list.

## ideia.md

```md
# Five bites of the collections
- `pop(1)` removes **position** 1, not the value 1. For a value, `remove`.
- A **for** over a list that removes from it **skips** items: build a new list.
- A `dict` that changes size inside its own `for`: **RuntimeError**.
- `defaultdict`: `d[k]` on a missing key **inserts** it. `get` does not.
- `[row] * n` puts the **same** list n times: use `[[0] * 3 for _ in range(2)]`.
```

```notes
4 = "To delete while walking, loop over a copy: `for k in list(d):`."
```

```panel
kind = "table"
title = "A missing key"
header = ["Call", "What happens"]
rows = [
  ["`d[k]` on a `dict`", "`KeyError`"],
  ["`d.get(k)`", "`None`, nothing is inserted"],
  ["`d[k]` on a `defaultdict`", "the default is inserted and returned"],
  ["`k in d`", "`False`, nothing is inserted"],
]
```

## bites.py

```python
from collections import defaultdict

# pop(i) takes a position, remove(x) takes a value
ids = [3, 2, 1]
ids.pop(1)
print("pop(1):", ids)
ids = [3, 2, 1]
ids.remove(1)
print("remove(1):", ids)

# removing inside a for skips the next item
nums = [1, 1, 2, 3]
for n in nums:
    if n == 1:
        nums.remove(n)
print("for + remove:", nums)
nums = [n for n in [1, 1, 2, 3] if n != 1]
print("new list:", nums)

# reading a missing key of a defaultdict creates it
stock = defaultdict(int, {"A1": 5})
print("Z9:", stock["Z9"], "Z9" in stock)

# * repeats the reference, not the row
grid = [[0] * 3] * 2
grid[0][0] = 7
print("grid:", grid)
```

```output
pop(1): [3, 1]
remove(1): [3, 2]
for + remove: [1, 2, 3]
new list: [2, 3]
Z9: 0 True
grid: [[7, 0, 0], [7, 0, 0]]
```

```notes
15 = "The first 1 leaves, everything shifts left, and the loop moves past the second 1."
22 = "Reading `Z9` created it, with 0."
```

## refuses.py

```python
stock = {"A1": 5, "B2": 0}
for sku in stock:
    if stock[sku] == 0:
        del stock[sku]
```

```output
Traceback (most recent call last):
  File "refuses.py", line 2, in <module>
    for sku in stock:
               ^^^^^
RuntimeError: dictionary changed size during iteration
```

```notes
2 = "The error appears on the next step of the loop, not on the `del`."
```

## incidente-tolist.log

{{quiz:c3-incident-3}}

# What the compiler lets through {track=go}

- A sub-slice shares the array: writing through it, or an append with spare capacity, changes the original.
- slices.Delete shifts in place: I keep the slice it returns.
- A missing key gives the zero value: v, ok tells them apart. Writing to a nil map panics.
- The value in for range is a copy: to change an item, I use s[i].

## ideia.md

```md
# Five bites of slices and maps
- `s[:2]` is a view of the **same array**, with room to `append` over `s[2]`.
- `slices.Delete` shifts **in place** and returns the shorter slice: use it.
- A missing key reads as the **zero value**; `v, ok` tells them apart.
- A **nil map** can be read, but writing to it **panics**.
- In `for _, v := range s`, `v` is a **copy**.
```

```notes
2 = "`s[:2:2]` or `slices.Clone` stop the `append` from reaching `s`."
```

```panel
kind = "table"
title = "Does it change the original?"
header = ["Code", "Changes `s`?"]
rows = [
  ["`t := s[:2]; t[0] = 9`", "yes"],
  ["`t := slices.Clone(s)` then write", "no"],
  ["`append(s[:2], x)`", "yes, `s[2]`"],
  ["`append(s[:2:2], x)`", "no: new array"],
]
```

## bites.go

```go
package main

import (
	"fmt"
	"slices"
)

type Item struct{ Qty int }

func main() {
	// a sub-slice shares the array
	nums := []int{1, 2, 3}
	head := nums[:2]
	head[0] = 9
	fmt.Println("nums:", nums)
	// append writes into the spare room
	head = append(head, 7)
	fmt.Println("after append:", nums)

	// slices.Delete shifts in place and zeroes the tail
	ids := []int{1, 2, 3}
	shorter := slices.Delete(ids, 0, 1)
	fmt.Println("Delete:", shorter, "old:", ids)

	// a missing key gives the zero value
	stock := map[string]int{"A1": 5, "B2": 0}
	qty, ok := stock["Z9"]
	fmt.Println("Z9:", qty, ok)

	// the range value is a copy
	items := []Item{{1}, {2}}
	for _, it := range items {
		it.Qty += 10
	}
	fmt.Println("copy:", items)
	for i := range items {
		items[i].Qty += 10
	}
	fmt.Println("index:", items)
}
```

```output
nums: [9 2 3]
after append: [9 2 7]
Delete: [2 3] old: [2 3 0]
Z9: 0 false
copy: [{1} {2}]
index: [{11} {12}]
```

```notes
17 = "Length 2 and capacity 3: the 7 lands on the old third item."
22 = "The old slice keeps its length and sees the shift, with a zero at the end."
32 = "`it` is a copy: the items stay as they were."
```

## incidente-tolist.log

{{quiz:c3-incident-4}}

# What the types let through {track=js-ts}

- `splice` takes a position; to remove by value, `filter`, or find the position first.
- `delete a[i]` leaves a hole and keeps the length.
- Map and Set match objects and arrays by identity: equal content is still another key.
- A spread copy is shallow: nested arrays stay shared.

## ideia.md

```md
# Bites of the collections
- `splice(1, 1)` removes **position** 1, not the value 1.
- A missing key reads as `undefined`; `??` supplies a default only then, or for `null`.
- `[...list]` and `{ ...obj }` copy one level.
- A `for` over a `Set` or array walks it **live**, not a snapshot.
```

```notes
3 = "`0 || 10` gives 10, `0 ?? 10` gives 0."
```

```panel
kind = "table"
title = "Taking an item out"
header = ["Call", "Effect"]
rows = [
  ["`splice(i, 1)`", "removes position `i`, shifts the rest"],
  ["`filter(test)`", "a new array with what passes"],
  ["`delete a[i]`", "leaves a hole, same length"],
  ["`map.delete(key)`", "removes the key"],
]
```

## bites.ts

```typescript
// splice takes a position, filter tests each value
const ids = [3, 2, 1];
ids.splice(1, 1);
console.log("splice(1, 1):", ids);
console.log("filter:", [3, 2, 1].filter((n) => n !== 1));

// delete leaves a hole and keeps the length
const seats = ["a", "b", "c"];
delete seats[1];
console.log("delete:", seats.length, seats);

// an array key is matched by identity, not by content
const owners = new Map<number[], string>();
const key = [2, 3];
owners.set(key, "ana");
console.log("same array:", owners.get(key));
console.log("equal array:", owners.get([2, 3]));

// a spread copy is shallow
const order = { lines: ["milk"] };
const copy = { ...order };
copy.lines.push("bread");
console.log("original:", order.lines);
```

```output
splice(1, 1): [ 3, 1 ]
filter: [ 3, 2 ]
delete: 3 [ 'a', <1 empty item>, 'c' ]
same array: ana
equal array: undefined
original: [ 'milk', 'bread' ]
```

```notes
3 = "Position 1 held the 2: the value 1 stays."
9 = "The length stays 3, with nothing in the middle."
17 = "Another array with 2 and 3 is another key."
23 = "Both orders hold the same `lines` array."
```

## incidente-relatorio.log

{{quiz:c3-incident-5}}

# What the types let through {track=kotlin}

- On a MutableList<Int>, remove(1) takes the value out and removeAt(1) takes the position out.
- List is read-only, not immutable: whoever holds the MutableList still changes it. toList() takes a copy.
- Removing inside a for over the same list throws ConcurrentModificationException; I use removeAll with a lambda.
- HashMap(n) still resizes: n is the capacity and the limit is 75% of it.

## ideia.md

```md
# Five bites of the API (Application Programming Interface)
- `remove(1)` takes the **value** 1; `removeAt(1)` takes **position** 1.
- A `List` is a **read-only view** of what it points at, not a promise it never changes.
- `listOf` has no `add` in its type, and a cast does not make it grow.
- Removing in a **for** throws `ConcurrentModificationException`: use `removeAll { }`.
- **Mutable key**: change a field used by `hashCode` after the `put`, and the entry vanishes.
```

```notes
6 = "It stays in the old hash's slot, and `get` looks in the new one. A key is an immutable object."
```

```panel
kind = "table"
title = "Can you add?"
header = ["How it was made", "add?"]
rows = [
  ["`listOf`", "no"],
  ["`toList()`", "no in the type; a copy"],
  ["`mutableListOf`, `toMutableList()`", "yes"],
  ["a `MutableList` seen as `List`", "only by whoever has the `MutableList`"],
]
```

## bites.kt

```kotlin
fun main() {
    // removeAt takes a position, remove takes a value
    val ids = mutableListOf(1, 2, 3)
    ids.removeAt(1)
    println("removeAt(1): $ids")
    val others = mutableListOf(1, 2, 3)
    others.remove(1)
    println("remove(1): $others")

    // read-only is not immutable
    val cart = mutableListOf("ana")
    val view: List<String> = cart
    val copy = cart.toList()
    cart.add("bia")
    println("view: $view, copy: $copy")

    val names = listOf("ana", "bia")
    try {
        (names as MutableList<String>).add("caio")
    } catch (e: UnsupportedOperationException) {
        println("listOf: add no")
    }

    val nums = mutableListOf(1, 2, 3)
    try {
        for (n in nums) if (n == 1) nums.remove(n)
    } catch (e: ConcurrentModificationException) {
        println("for: ${e.javaClass.simpleName}")
    }
    nums.removeAll { it == 2 }
    println("removeAll: $nums")
}
```

```output
removeAt(1): [1, 3]
remove(1): [2, 3]
view: [ana, bia], copy: [ana]
listOf: add no
for: ConcurrentModificationException
removeAll: [3]
```

```notes
12 = "Same object, seen through a narrower type: the later `add` shows up in it."
28 = "The 1 was removed, but the iterator notices the change on the next step and throws."
```

## incidente-indice.log

{{quiz:c3-incident-6}}

# Collection shared between threads

- A Spring bean is a singleton: a collection in a field is shared by all the request threads.
- HashMap, ArrayList, ArrayDeque and LinkedHashMap corrupt silently. I swap to ConcurrentHashMap, CopyOnWriteArrayList (read a lot, changed little) or a bounded blocking queue.
- I create on demand with computeIfAbsent, in one atomic call, and lock the smallest piece: per user, not the whole service.
- Before choosing, I do the memory math: users × items × bytes per item.

## ideia.md

```md
# Shared? Swap the collection
- Singleton bean: the field is **one** for all the threads.
- Several threads? **Swap the collection**, don't put `synchronized` on everything.
- `ConcurrentHashMap` refuses `null` as key and as value.
- `Collections.synchronizedList` protects each call; to iterate, `synchronized (list)` by hand.
```

```notes
2 = "HashMap, ArrayList and TreeMap have no protection: simultaneous writes corrupt the structure silently, and a thread can get stuck spinning in it."
4 = "Migrated a HashMap that did `put(k, null)`? Now it is an NPE (NullPointerException)."
```

```panel
kind = "table"
title = "Shared? Swap for"
caption = "LinkedBlockingQueue without a capacity accepts up to Integer.MAX_VALUE: the queue grows until memory blows up."
header = ["Today", "Swap for"]
rows = [
  ["`HashMap`", "`ConcurrentHashMap`"],
  ["list of listeners", "`CopyOnWriteArrayList`"],
  ["queue between producer and consumer", "`ArrayBlockingQueue`: the limit holds back the producer"],
  ["`TreeMap`", "`ConcurrentSkipListMap`"],
  ["cache with limit and expiry", "Caffeine"],
]
```

## incidente-hashmap.log

{{quiz:c4-incident-1}}

## RecentEvents.java

```java
import java.util.*;
import java.util.concurrent.*;

public class RecentEvents {
    record Event(long user, int n) {}

    static final Map<Long, ArrayDeque<Event>>
        byUser = new ConcurrentHashMap<>();

    static void register(long id, Event e) {
        var d = byUser.computeIfAbsent(
            id, k -> new ArrayDeque<>());
        synchronized (d) { // per-user lock
            d.addFirst(e);
            if (d.size() > 1_000) d.pollLast();
        }
    }

    public static void main(String[] a) {
        try (var ex = Executors
                .newVirtualThreadPerTaskExecutor()) {
            for (int i = 0; i < 10_000; i++) {
                long u = i % 3;
                int n = i;
                ex.submit(() ->
                    register(u, new Event(u, n)));
            }
        } // close waits for all the tasks
        byUser.forEach((u, d) ->
            System.out.println("user " + u
                + ": " + d.size()));
        System.out.println("deques: "
            + byUser.size());
    }
}
```

```output
user 0: 1000
user 1: 1000
user 2: 1000
deques: 3
```

```notes
11 = "Atomic: two threads don't create two deques for the same user."
13 = "The contention is between requests from the same user, not the whole service."
```

# A shared collection, checked by the compiler {track=rust}

- A collection reached by several request threads is shared. Rust refuses, at build time, a HashMap that two threads could change without a lock.
- I share it with Arc<Mutex<..>>, Arc<RwLock<..>> when it is read a lot, or a bounded channel.
- I lock the smallest piece: a Mutex per user, not the whole service.
- A panic holding a lock poisons it. Before choosing, memory math: users × items × bytes.

## ideia.md

```md
# Shared? Wrap the collection
- `Arc<T>` shares the owner; `Mutex<T>` or `RwLock<T>` decides who changes it. A `RefCell` is not `Sync`: without a lock, it does not compile.
- Don't lock everything: take the **smallest piece**.
- `lock()` returns a `Result`: a thread that panicked holding the guard **poisons** the lock.
- `RwLock` lets many readers in, or one writer.
- `std` has no concurrent hash map: `Mutex<HashMap>`, or the `dashmap` crate.
```

```notes
4 = "The next `lock()` returns `Err`. `unwrap()` turns that into another panic; `into_inner()` on the error recovers the data."
```

```panel
kind = "table"
title = "Shared? Wrap it in"
caption = "mpsc::channel has no limit: the queue can grow until memory blows up."
header = ["Today", "Wrap in"]
rows = [
  ["`HashMap`", "`Mutex<HashMap>`, or `RwLock`"],
  ["list of listeners", "`RwLock<Vec<..>>`"],
  ["producer-consumer queue", "`mpsc::sync_channel(n)`"],
  ["cache with expiry", "a crate such as moka"],
]
```

## incidente-hashmap.log

{{quiz:c4-incident-2}}

## shared_map.rs

```rust
use std::collections::HashMap;
use std::thread;

fn main() {
    let mut by_user: HashMap<u64, u32> = HashMap::new();
    thread::scope(|s| {
        s.spawn(|| by_user.insert(1, 10));
        s.spawn(|| by_user.insert(2, 20));
    });
}
```

```output
error[E0499]: cannot borrow `by_user` as mutable more than once at a time
 --> shared_map.rs:8:17
  |
6 |     thread::scope(|s| {
  |                    - has type `&'1 Scope<'1, '_>`
7 |         s.spawn(|| by_user.insert(1, 10));
  |         ---------------------------------
  |         |       |  |
  |         |       |  first borrow occurs due to use of `by_user` in closure
  |         |       first mutable borrow occurs here
  |         argument requires that `by_user` is borrowed for `'1`
8 |         s.spawn(|| by_user.insert(2, 20));
  |                 ^^ ------- second borrow occurs due to use of `by_user` in closure
  |                 |
  |                 second mutable borrow occurs here
  |
note: requirement that the value outlives `'1` introduced here
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/scoped.rs:203:34

For more information about this error, try `rustc --explain E0499`.
error: could not compile `shared_map` (bin "shared_map") due to 1 previous error
```

```notes
8 = "Two threads would change the same map: the compiler refuses before the program runs."
```

## recent_events.rs

```rust
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::thread;

struct Event {
    user: u64,
    n: u32,
}

type Queue = Arc<Mutex<VecDeque<Event>>>;

fn register(by_user: &Mutex<HashMap<u64, Queue>>, id: u64, e: Event) {
    // the map lock lasts only to find or create the queue
    let queue = by_user.lock().unwrap().entry(id).or_default().clone();
    let mut queue = queue.lock().unwrap(); // per-user lock
    queue.push_front(e);
    if queue.len() > 1_000 {
        queue.pop_back();
    }
}

fn main() {
    let by_user = Mutex::new(HashMap::new());
    thread::scope(|s| {
        for t in 0..4u32 {
            let by_user = &by_user;
            s.spawn(move || {
                for i in (t..10_000).step_by(4) {
                    let user = u64::from(i % 3);
                    register(by_user, user, Event { user, n: i });
                }
            });
        }
    });
    let map = by_user.lock().unwrap();
    let mut users: Vec<_> = map.keys().copied().collect();
    users.sort();
    for u in users {
        let q = map[&u].lock().unwrap();
        println!("user {u}: {}", q.len());
    }
    println!("queues: {}", map.len());
}
```

```output
user 0: 1000
user 1: 1000
user 2: 1000
queues: 3
```

```notes
14 = "Under the map lock: two threads don't create two queues for one user."
15 = "The contention is between requests from the same user, not the whole service."
```

# Shared by every request {track=python}

- A module-level collection is one for the whole process: every request thread reads and writes the same object.
- Between producer and consumer, queue.Queue(maxsize=n) makes put wait when full; deque(maxlen=n) throws away the other end instead.
- A compound step, look and then write, goes under one Lock; I lock only as long as that step lasts.
- Before choosing, I do the memory math: users × items × bytes per item.

## ideia.md

```md
# Shared? Choose who holds the limit
- A `dict` at the top of a module lives as long as the process and is **shared**.
- **Keep only the last N** of each user: `deque(maxlen=N)`.
- **Lose nothing** and hold the producer back: `queue.Queue(maxsize=N)`.
- Create the entry of a new user inside a `Lock`, in one block.
- Each worker process has its **own** memory: state seen by all of them goes outside, to Redis or the database.
```

```notes
3 = "`append` and `appendleft` on a deque are thread-safe; a decision based on what you read is not."
```

```panel
kind = "table"
title = "Which one"
header = ["Need", "Use"]
rows = [
  ["last N events per user", "`dict` of `deque(maxlen=N)`"],
  ["work waiting for a consumer, none lost", "`queue.Queue(maxsize=N)`"],
  ["cache with limit and expiry", "`cachetools.TTLCache` with a lock, or Redis"],
]
```

## incidente-hashmap.log

{{quiz:c4-incident-3}}

## recent_events.py

```python
from collections import deque
from concurrent.futures import ThreadPoolExecutor
from threading import Lock

by_user = {}  # one for the whole process
map_lock = Lock()  # only to find or create a queue


def register(user, n):
    with map_lock:
        queue = by_user.get(user)
        if queue is None:
            queue = by_user[user] = deque(maxlen=1_000)
    queue.appendleft(n)  # maxlen drops the oldest


with ThreadPoolExecutor(max_workers=8) as pool:
    for n in range(10_000):
        pool.submit(register, n % 3, n)

for user in sorted(by_user):
    print(f"user {user}: {len(by_user[user])}")
print("queues:", len(by_user))
```

```output
user 0: 1000
user 1: 1000
user 2: 1000
queues: 3
```

```notes
13 = "Under the map lock: two threads don't create two queues for one user."
14 = "The lock is already released: the append on the deque needs none."
```

# Shared by every request {track=go}

- net/http runs each request in its own goroutine: a map in a package variable or in the handler's struct is shared by all.
- A map is not safe for that: a write beside another access can end the process. I guard it with sync.Mutex or RWMutex.
- I lock the smallest piece: a Mutex per user, not the whole service.
- Before choosing, memory math: users × items × bytes per item.

## ideia.md

```md
# Shared? Guard the collection
- A handler's map is **shared** by all the request goroutines.
- `sync.Mutex`, or `sync.RWMutex` when reads far outnumber writes.
- **Keep the last N** of each user: a slice per user, trimmed under its own lock.
- **Hold the producer back**: a buffered channel, `make(chan T, n)`, blocks the sender when full.
- `go test -race` reports unguarded accesses that happen while the tests run.
```

```notes
3 = "`sync.Map` is for special cases: keys written once and read many times, or goroutines on separate keys."
```

```panel
kind = "table"
title = "Shared? Guard it with"
header = ["Today", "Use"]
rows = [
  ["`map`", "`sync.RWMutex` beside it"],
  ["producer-consumer queue", "buffered channel"],
  ["counter", "`atomic.Int64`"],
]
```

## incidente-hashmap.log

{{quiz:c4-incident-4}}

## recent_events.go

```go
package main

import (
	"fmt"
	"maps"
	"slices"
	"sync"
)

type Queue struct {
	mu     sync.Mutex
	events []int
}

var (
	mu     sync.Mutex // only to find or create a queue
	byUser = map[int]*Queue{}
)

func register(user, event int) {
	mu.Lock()
	q := byUser[user]
	if q == nil {
		q = &Queue{}
		byUser[user] = q
	}
	mu.Unlock()

	q.mu.Lock() // per-user lock
	defer q.mu.Unlock()
	q.events = append(q.events, event)
	if len(q.events) > 1_000 {
		q.events = q.events[1:] // drops the oldest
	}
}

func main() {
	var wg sync.WaitGroup
	for t := range 4 {
		wg.Go(func() {
			for i := t; i < 10_000; i += 4 {
				register(i%3, i)
			}
		})
	}
	wg.Wait()
	for _, u := range slices.Sorted(maps.Keys(byUser)) {
		fmt.Printf("user %d: %d\n", u, len(byUser[u].events))
	}
	fmt.Println("queues:", len(byUser))
}
```

```output
user 0: 1000
user 1: 1000
user 2: 1000
queues: 3
```

```notes
21 = "Under the map lock: two goroutines don't create two queues for one user."
29 = "The append holds only this user's lock: other users wait just for the short map lock."
```

# Shared by every request {track=js-ts}

- A module-level Map is one for the whole process: every request sees it.
- One thread runs your code: between two awaits nothing else does; at each await, other requests may run.
- A value read before an await may be stale after it: read and write on the same side.
- Each process and worker has its own memory. Do the math: users × items × bytes.

## ideia.md

```md
# Shared? Watch the awaits
- A `Map` at the top of a module lives as long as the process.
- **Keep the last N** per user: push, then trim.
- **Lose nothing**: a queue in a broker or database, outside memory.
- State every process must see goes to **Redis** or the database.
```

```notes
2 = "Anything you never remove stays until the process ends."
```

```panel
kind = "table"
title = "Where it lives"
header = ["Need", "Use"]
rows = [
  ["last N per user", "`Map` of arrays, trimmed"],
  ["work nobody may lose", "a broker or database queue"],
  ["one count for all processes", "Redis or the database"],
]
```

## incidente-avisos.log

{{quiz:c4-incident-5}}

## recent_events.ts

```typescript
// one Map for the whole process, shared by every request
const counts = new Map<string, number>();
// stands for any I/O: other requests run while it waits
const save = () => new Promise<void>((done) => setImmediate(done));

async function readThenWait(user: string): Promise<void> {
  const seen = counts.get(user) ?? 0;
  await save();
  counts.set(user, seen + 1);
}

async function waitThenRead(user: string): Promise<void> {
  await save();
  counts.set(user, (counts.get(user) ?? 0) + 1);
}

const run = async (register: (user: string) => Promise<void>) => {
  counts.clear();
  await Promise.all(Array.from({ length: 100 }, () => register("ana")));
  return counts.get("ana");
};

console.log("read, wait, write:", await run(readThenWait));
console.log("wait, read, write:", await run(waitThenRead));
```

```output
read, wait, write: 1
wait, read, write: 100
```

```notes
9 = "All 100 calls read 0 before any of them writes."
14 = "Read and write sit together: no other call gets in between."
```

# A collection shared by coroutines {track=kotlin}

- A Spring bean or an object is a singleton: a collection in a field is shared by all requests, and coroutines on Dispatchers.Default run on several threads.
- HashMap, ArrayList and ArrayDeque corrupt silently. I swap to ConcurrentHashMap or CopyOnWriteArrayList (read a lot, changed little).
- I create on demand with computeIfAbsent, in one atomic call, and lock the smallest piece: per user, not the whole service.
- Before choosing, I do the memory math: users × items × bytes per item.

## ideia.md

```md
# Shared? Swap the collection
- A singleton's field is **one** for all the coroutines.
- Several threads? **Swap the collection**, don't lock everything.
- `ConcurrentHashMap` refuses `null` as key and as value.
- `synchronized(list) { }` is needed to walk a `Collections.synchronizedList`.
- Between coroutines, a `Mutex` guards a block: `mutex.withLock { }`.
```

```notes
2 = "HashMap, ArrayList and TreeMap have no protection: simultaneous writes corrupt the structure silently."
```

```panel
kind = "table"
title = "Shared? Swap for"
header = ["Today", "Swap for"]
rows = [
  ["`HashMap`", "`ConcurrentHashMap`"],
  ["list of listeners", "`CopyOnWriteArrayList`"],
  ["queue between coroutines", "a `Channel` with a capacity"],
  ["`TreeMap`", "`ConcurrentSkipListMap`"],
  ["cache with limit and expiry", "Caffeine"],
]
```

## incidente-contagem.log

{{quiz:c4-incident-6}}

## recent_events.kt

```kotlin
import java.util.concurrent.ConcurrentHashMap
import kotlinx.coroutines.*

data class Event(val user: Long, val n: Int)

val byUser = ConcurrentHashMap<Long, ArrayDeque<Event>>()

fun register(id: Long, e: Event) {
    val d = byUser.computeIfAbsent(id) { ArrayDeque() }
    synchronized(d) { // per-user lock
        d.addFirst(e)
        if (d.size > 1_000) d.removeLast()
    }
}

fun main() = runBlocking {
    coroutineScope {
        repeat(10_000) { i ->
            launch(Dispatchers.Default) {
                val u = (i % 3).toLong()
                register(u, Event(u, i))
            }
        }
    } // the scope waits for every child
    for ((u, d) in byUser) println("user $u: ${d.size}")
    println("deques: ${byUser.size}")
}
```

```output
user 0: 1000
user 1: 1000
user 2: 1000
deques: 3
```

```notes
9 = "Atomic: two coroutines don't create two deques for the same user."
10 = "The contention is between requests from the same user, not the whole service."
```

# Deeper: Big O against the machine

- Big O counts steps, not the price of each access: the ArrayList walks contiguous memory and the CPU prefetches; the LinkedList hops from node to node.
- With the same O(1), a large HashSet is slower than a small one: it falls out of the cache. Serious measurement uses JMH, not nanoTime in a loop.
- Boxing costs: 50 million ints in an int[] are ~200 MB; in a List<Integer>, several times more and millions of objects for the GC.
- The slot's tree only cuts to O(log n) if the key is Comparable, like String.

## ideia.md

```md
# O(1) doesn't mean fixed time
- The CPU reads memory in **cache lines** of 64 bytes.
- Saw sequential access? It fetches the next ones ahead (**prefetch**).
- **ArrayList**: contiguous array, the next one is already in the cache.
- **LinkedList**: each node somewhere else; each hop, a cache miss.
- A **HashSet** that grows: the same steps, but the table falls out of the cache.
- **Boxing**: the `int[]` stores the value, 4 bytes side by side. The `List<Integer>` stores a reference to an `Integer` object, with a header.
```

```notes
5 = "A cache miss costs hundreds of times a hit."
6 = "Measure with JMH (Java Microbenchmark Harness): it warms up the JIT (Just-In-Time) and stops it from erasing dead code."
```

```panel
kind = "bars"
title = "Time per lookup, 20 thousand and 80 thousand items"
caption = "Measured by the page's program, without JMH. The numbers change on every run; the shape doesn't."
unit = "ns"
items = [
  { label = "ArrayList.get 20 thousand", value = 32.0, color = "ok", text = "32.0 ns" },
  { label = "ArrayList.get 80 thousand", value = 36.9, color = "ok", text = "36.9 ns" },
  { label = "HashSet 20 thousand", value = 33.1, color = "acento", text = "33.1 ns" },
  { label = "HashSet 80 thousand", value = 120.0, color = "acento", text = "120.0 ns" },
  { label = "TreeSet 20 thousand", value = 197.0, color = "erro", text = "197.0 ns" },
  { label = "TreeSet 80 thousand", value = 469.3, color = "erro", text = "469.3 ns" },
]
```

## incidente-benchmark.log

{{quiz:c5-incident-1}}

## Collision.java

```java
import java.util.*;

public class Collision {
    static long comps; // times equals ran

    // both with the same hashCode: one slot
    record Loose(int v) {
        public int hashCode() { return 7; }
        public boolean equals(Object o) {
            comps++;
            return o instanceof Loose s
                && s.v == v;
        }
    }

    record Sortable(int v)
            implements Comparable<Sortable> {
        public int hashCode() { return 7; }
        public boolean equals(Object o) {
            comps++;
            return o instanceof Sortable s
                && s.v == v;
        }
        public int compareTo(Sortable o) {
            return Integer.compare(v, o.v);
        }
    }

    public static void main(String[] a) {
        int n = 4_096;
        var loose = new HashSet<Loose>();
        var sorted = new HashSet<Sortable>();
        for (int i = 0; i < n; i++) {
            loose.add(new Loose(i));
            sorted.add(new Sortable(i));
        }
        comps = 0;
        loose.contains(new Loose(n - 1));
        System.out.println("without compareTo: "
            + comps + " equals");
        comps = 0;
        sorted.contains(new Sortable(n - 1));
        System.out.println("with compareTo: "
            + comps + " equals");
    }
}
```

```output
without compareTo: 1298 equals
with compareTo: 23 equals
```

```notes
24 = "That is why Java 8 made the tree: String is Comparable, and collisions manufactured in request parameters cost O(log n)."
38 = "Without compareTo, the tree doesn't know which way to go and searches both."
```

```panel
kind = "list"
title = "When even HashMap isn't the best"
items = [
  "`EnumMap`, `EnumSet`: array and bits by enum order.",
  "`BitSet`: one bit per possible id, for dense ids.",
  "fastutil, Eclipse Collections: maps of primitives, no boxing.",
]
```

# Deeper: Big O against the machine, in Rust {track=rust}

- Big O counts steps, not the price of each access: a Vec walks contiguous memory and the CPU prefetches; a LinkedList hops from node to node.
- With the same O(1), a large HashSet is slower than a small one: it falls out of the cache. Serious measurement uses a harness such as criterion, in a release build.
- There is no boxing: 50 million u32 in a Vec<u32> are 200 MB, with no header per value. A Vec<Box<u32>> pays one allocation per item.
- The slot has no tree: a bad hash costs O(n), while a BTreeSet needs only Ord to stay at O(log n).

## ideia.md

```md
# O(1) doesn't mean fixed time
- The CPU reads memory in **cache lines** of 64 bytes.
- Saw sequential access? It fetches the next ones ahead (**prefetch**).
- **Vec**: contiguous array, the next one is already in the cache.
- **LinkedList**: each node somewhere else; each hop, a cache miss.
- A **HashSet** that grows: the same steps, but the table falls out of the cache.
- **No boxing**: the `Vec<u32>` stores the 4 bytes side by side; a `Vec<Box<u32>>` stores a pointer to each one.
```

```notes
2 = "A cache miss costs hundreds of times a hit."
7 = "Measure with `criterion` in a release build, and wrap the input in `std::hint::black_box` so the optimizer does not erase the work."
```

```panel
kind = "list"
title = "When even HashMap isn't the best"
items = [
  "An array indexed by `enum as usize`: no hash at all.",
  "A `Vec<u64>` as a bitset: one bit per possible id, for dense ids.",
  "`rustc-hash` or `ahash`: faster hashers, when the keys are not chosen by an attacker.",
]
```

## incidente-benchmark.log

{{quiz:c5-incident-2}}

## collision.rs

```rust
use std::cell::Cell;
use std::cmp::Ordering;
use std::collections::{BTreeSet, HashSet};
use std::hash::{BuildHasherDefault, DefaultHasher, Hash, Hasher};

thread_local! {
    static COMPS: Cell<u64> = const { Cell::new(0) };
}

fn count() {
    COMPS.with(|c| c.set(c.get() + 1));
}

// every value hashes to 7: one single slot
#[derive(Eq)]
struct Loose(u32);

impl PartialEq for Loose {
    fn eq(&self, other: &Self) -> bool {
        count();
        self.0 == other.0
    }
}

impl Hash for Loose {
    fn hash<H: Hasher>(&self, state: &mut H) {
        7u32.hash(state);
    }
}

#[derive(Eq, PartialEq)]
struct Sortable(u32);

impl Ord for Sortable {
    fn cmp(&self, other: &Self) -> Ordering {
        count();
        self.0.cmp(&other.0)
    }
}

impl PartialOrd for Sortable {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn main() {
    for n in [1_024u32, 4_096] {
        let mut loose: HashSet<Loose, BuildHasherDefault<DefaultHasher>> =
            HashSet::default();
        let mut sorted = BTreeSet::new();
        for i in 0..n {
            loose.insert(Loose(i));
            sorted.insert(Sortable(i));
        }
        COMPS.with(|c| c.set(0));
        loose.contains(&Loose(n - 1));
        let hashed = COMPS.with(|c| c.replace(0));
        sorted.contains(&Sortable(n - 1));
        let ordered = COMPS.with(|c| c.get());
        println!("n={n} hash slot: {hashed} eq, tree: {ordered} cmp");
    }
}
```

```output
n=1024 hash slot: 1024 eq, tree: 22 cmp
n=4096 hash slot: 4096 eq, tree: 34 cmp
```

```notes
27 = "Every key hashes alike, so the lookup compares the whole slot: no tree like Java 8's."
59 = "The tree needs only `Ord`: it compares about log n keys, going left or right."
```

# Deeper: Big O against the machine, in Python {track=python}

- Big O counts steps, not the price of each one: a step that runs in Python bytecode costs far more than the same step inside a C loop.
- A list stores references, 8 bytes each, to objects elsewhere in memory; array stores the raw values side by side.
- Every int is an object with a header: 28 bytes for a small one, besides the reference.
- Measure before changing the structure, with timeit, on data of the real size.

## ideia.md

```md
# O(1) doesn't mean fixed time
- The CPU reads memory in **cache lines** of 64 bytes.
- A **list** holds pointers side by side; each object they point to may be anywhere.
- An **array** of the `array` module holds the numbers themselves, contiguous.
- A large `dict` or `set` falls out of the cache: same steps, slower steps.
- Built-ins such as `sum` and `in` walk in C, without running bytecode per item.
```

```notes
3 = "CPython keeps one object for each int from -5 to 256, so small values are not repeated."
```

```panel
kind = "table"
title = "One million ints"
caption = "Sizes printed by the page's program, on 64-bit CPython."
header = ["Container", "Holds", "Size"]
rows = [
  ["list", "pointers and int objects", "36 MB"],
  ["array('i')", "4-byte values", "4 MB"],
]
```

## incidente-benchmark.log

{{quiz:c5-incident-3}}

## memory.py

```python
import sys
from array import array

n = 1_000_000
values = range(1_000, 1_000 + n)

numbers = list(values)
pointers = sys.getsizeof(numbers)
objects = sum(sys.getsizeof(v) for v in numbers)
print(f"one int: {sys.getsizeof(1_000)} bytes")
print(f"list: {pointers // n} per pointer"
      f" + {objects // n} per object")

packed = array("i", values)
print(f"array('i'): {packed.itemsize} bytes per value")
print(f"list: {(pointers + objects) / 1e6:.0f} MB")
print(f"array: {sys.getsizeof(packed) / 1e6:.0f} MB")
```

```output
one int: 28 bytes
list: 8 per pointer + 28 per object
array('i'): 4 bytes per value
list: 36 MB
array: 4 MB
```

```notes
8 = "`getsizeof` of a list counts its pointers, not the objects they point to."
14 = "`'i'` is a signed C `int`: a larger value raises `OverflowError`."
```

```panel
kind = "list"
title = "When a list of objects is too much"
items = [
  "`array` or `bytearray`: raw numbers, one type per container.",
  "`__slots__`: smaller objects, with no `__dict__` per instance.",
  "NumPy: contiguous numbers and whole-array operations in C.",
]
```

# Deeper: Big O against the machine, in Go {track=go}

- Big O counts steps, not the price of each access: a slice is contiguous and the CPU prefetches; container/list hops from node to node.
- With the same O(1), a large map is slower than a small one: it falls out of the cache. Measure with testing.B.
- []T stores the values side by side; []*T stores pointers, and each value is one more thing for the GC.

## ideia.md

```md
# O(1) doesn't mean fixed time
- The CPU reads memory in **cache lines** of 64 bytes.
- Saw sequential access? It fetches the next ones ahead (**prefetch**).
- **Slice**: contiguous array, the next one is already in the cache.
- **container/list**: each node somewhere else; each hop can be a cache miss.
- A **map** that grows: the same steps, but the table falls out of the cache.
- `[]int` holds the values; `[]*int` holds pointers to values kept elsewhere.
```

```notes
5 = "A cache miss costs hundreds of times a hit."
```

```panel
kind = "list"
title = "When a map isn't the best"
items = [
  "A slice indexed by a small, dense id: no hashing.",
  "A `[]uint64` used as a bitset: one bit per id.",
  "A sorted slice with `slices.BinarySearch`, for data that rarely changes.",
]
```

## incidente-benchmark.log

{{quiz:c5-incident-4}}

## memory.go

```go
package main

import (
	"fmt"
	"runtime/debug"
	"testing"
	"unsafe"
)

const n = 100_000

var (
	values   []int
	pointers []*int
)

func main() {
	// no collection in the middle of the count
	debug.SetGCPercent(-1)

	a := testing.AllocsPerRun(5, func() {
		values = make([]int, n)
		for i := range values {
			values[i] = i
		}
	})
	fmt.Println("[]int allocations:", a)

	b := testing.AllocsPerRun(5, func() {
		pointers = make([]*int, n)
		for i := range pointers {
			v := i
			pointers[i] = &v
		}
	})
	fmt.Println("[]*int allocations:", b)

	var x int
	fmt.Println("int:", unsafe.Sizeof(x), "bytes")
	fmt.Println("*int slot:", unsafe.Sizeof(&x), "bytes, plus the int")
}
```

```output
[]int allocations: 1
[]*int allocations: 100001
int: 8 bytes
*int slot: 8 bytes, plus the int
```

```notes
22 = "One allocation holds the 100,000 values."
33 = "Each `v` escapes to the heap: one allocation per item, and one more object for the GC to follow."
```

# Deeper: Big O against the machine, in JavaScript {track=js-ts}

- Big O counts steps, not the price of each access.
- A typed array holds raw numbers side by side; an array of objects holds references to objects elsewhere.
- `new Float64Array(n)` fixes its element type and length.
- Measure with data of the real size before swapping a structure.

## ideia.md

```md
# O(1) doesn't mean fixed time
- The CPU reads memory in **cache lines** of 64 bytes.
- A **typed array** keeps the values themselves, one after another.
- An **array of objects** keeps references; each object may be anywhere.
- A large `Map` or `Set` falls out of the cache: same steps, slower steps.
```

```notes
2 = "A cache miss costs hundreds of times a hit."
```

## incidente-benchmark.log

{{quiz:c5-incident-5}}

## memory.ts

```typescript
const n = 1_000_000;

// a typed array holds the numbers themselves, side by side
const doubles = new Float64Array(n);
const ints = new Int32Array(n);
console.log("Float64Array:", doubles.byteLength / n, "bytes per value");
console.log("Int32Array:", ints.byteLength / n, "bytes per value");

// its element type is fixed: what doesn't fit is changed, with no error
ints[0] = 2_147_483_647 + 1;
console.log("Int32Array stored:", ints[0]);
const singles = new Float32Array([16_777_217]);
console.log("Float32Array stored:", singles[0]);
```

```output
Float64Array: 8 bytes per value
Int32Array: 4 bytes per value
Int32Array stored: -2147483648
Float32Array stored: 16777216
```

```notes
10 = "One past the largest 32-bit integer wraps to the smallest."
12 = "A 32-bit float has 24 bits of precision: the +1 is lost."
```

```panel
kind = "list"
title = "When an array of objects is too much"
items = [
  "A typed array per field, for numbers.",
  "An array indexed by a small, dense id instead of a `Map`.",
  "A sorted array and binary search, for data that rarely changes.",
]
```

# Deeper: Big O against the machine, in Kotlin {track=kotlin}

- Big O counts steps, not the price of each access: an ArrayList walks contiguous memory and the CPU prefetches; a LinkedList hops from node to node.
- With the same O(1), a large HashSet is slower than a small one: it falls out of the cache. Serious measurement uses JMH, not measureNanoTime in a loop.
- Boxing costs: an IntArray holds the values side by side; a List<Int> holds references to Integer objects.
- The slot's tree only cuts to O(log n) if the key is Comparable, like String.

## ideia.md

```md
# O(1) doesn't mean fixed time
- The CPU reads memory in **cache lines** of 64 bytes.
- Saw sequential access? It fetches the next ones ahead (**prefetch**).
- **ArrayList**: contiguous array, the next one is already in the cache.
- **LinkedList**: each node somewhere else; each hop, a cache miss.
- A **HashSet** that grows: the same steps, but the table falls out of the cache.
- **Boxing**: `IntArray` stores 4 bytes per value; `List<Int>` stores references to objects.
- A list's `map` builds a whole new list; a Sequence (`asSequence`) takes one element at a time.
```

```notes
5 = "A cache miss costs hundreds of times a hit."
6 = "Measure with JMH (Java Microbenchmark Harness): it warms up the JIT (Just-In-Time) and stops it from erasing dead code."
```

## incidente-benchmark.log

{{quiz:c5-incident-6}}

## collision.kt

```kotlin
var comps = 0L // times equals ran

// both with the same hashCode: one slot
data class Loose(val v: Int) {
    override fun hashCode() = 7
    override fun equals(other: Any?): Boolean {
        comps++
        return other is Loose && other.v == v
    }
}

data class Sortable(val v: Int) : Comparable<Sortable> {
    override fun hashCode() = 7
    override fun equals(other: Any?): Boolean {
        comps++
        return other is Sortable && other.v == v
    }
    override fun compareTo(other: Sortable) = v.compareTo(other.v)
}

fun main() {
    val n = 4_096
    val loose = HashSet<Loose>()
    val sorted = HashSet<Sortable>()
    for (i in 0 until n) {
        loose.add(Loose(i))
        sorted.add(Sortable(i))
    }
    comps = 0
    loose.contains(Loose(n)) // a key that is not there
    println("without compareTo: $comps equals")
    comps = 0
    sorted.contains(Sortable(n))
    println("with compareTo: $comps equals")
}
```

```output
without compareTo: 4097 equals
with compareTo: 23 equals
```

```notes
5 = "That is why the JVM builds the tree: String is Comparable, so manufactured collisions cost O(log n)."
19 = "Without compareTo, the tree doesn't know which way to go and searches both."
```

```panel
kind = "list"
title = "When even HashMap isn't the best"
items = [
  "`EnumMap`, `EnumSet`: array and bits by enum order.",
  "`BitSet`: one bit per possible id, for dense ids.",
  "`IntArray` indexed by a dense id: no hashing, no boxing.",
]
```
