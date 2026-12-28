+++
title = "Java: types and structures"
npc = "Tomás, the Librarian of Types"
hello = [
  "Every idea has a shelf here, label and all.",
  "Tell me the problem and I'll tell you the shelf: queue, stack, hash table. Each has its own.",
]
after = "Forgot a type? Come back to my shelf. I never mistake the same object for the same content."

[techniques.string-equals]
name = "Text by its content"
desc = "Compare text by content, not by being the same object: know what your language's operator compares (in Java, equals, not ==)."

[techniques.arraydeque-queue]
name = "Queue and stack ends"
desc = "A queue takes in at one end and gives out at the other; a stack uses the same end for both (in Java, ArrayDeque: addLast and pollFirst for a queue, push and pop for a stack)."

[techniques.list-of-integer]
name = "What the collection holds"
desc = "Know whether the collection holds the number itself or an object (in Java, only objects: List<Integer>, never List<int>, and Java wraps the int automatically)."

[track_titles]
rust = "Rust for algorithms"
python = "Python for algorithms"
go = "Go for algorithms"
js-ts = "JavaScript/TypeScript for algorithms"
kotlin = "Kotlin for algorithms"
c-cpp = "C++ for algorithms"
php = "PHP for algorithms"
+++

# Every idea has a class

- Algorithms give the idea and Java gives the class: a hash table is HashMap, a set is HashSet, queue and stack are ArrayDeque, smallest-first is PriorityQueue.
- When in doubt, ArrayList, HashMap and ArrayDeque. LinkedList, Stack and Hashtable exist for historical reasons.
- I declare the interface on the left and the class on the right: I swap the implementation by changing one word, and the service returns List.
- A collection holds only objects: List<Integer>, never List<int>. Java wraps and unwraps the int by itself.
- A queue is addLast + pollFirst; a stack is push + pop, and push puts at the front. I don't mix the two in the same structure.

## ideia.md

```md
# Every idea has a class
- The algorithm gives the idea; Java already ships the class.
- **When in doubt:** `ArrayList`, `HashMap` and `ArrayDeque`. `LinkedList`, `Stack` and `Hashtable` are historical.
- **Interface on the left:** `List<Order> x = new ArrayList<>();`. Swapping the class means changing one word.
- The service returns `List`, not `ArrayList`: the caller doesn't depend on the implementation.
- `<Integer>` is the label on the box. A collection holds only objects: `List<Integer>`, never `List<int>`.
```

```notes
3 = "The `Stack` documentation recommends `ArrayDeque` in its place."
```

```panel
kind = "table"
title = "Idea → Java"
header = ["Idea", "Class"]
rows = [
  ["array", "`int[]`"],
  ["growable array", "`ArrayList`"],
  ["hash table", "`HashMap`"],
  ["set", "`HashSet`"],
  ["queue", "`ArrayDeque`: `addLast` / `pollFirst`"],
  ["stack", "`ArrayDeque`: `push` / `pop`"],
  ["priority queue", "`PriorityQueue`: smallest comes out"],
  ["graph", "`Map<String, List<String>>`"],
]
```

## Types.java

```java
import java.util.*;

public class Types {
    public static void main(String[] args) {
        // queue: enters at the end, leaves from the front
        Deque<String> queue = new ArrayDeque<>();
        queue.addLast("Alice");
        queue.addLast("Bob");
        System.out.println("queue out: "
            + queue.pollFirst());

        // stack: push and pop on the same end
        Deque<String> stack = new ArrayDeque<>();
        stack.push("plate 1");
        stack.push("plate 2");
        System.out.println("stack out: "
            + stack.pop());

        // hash table: name -> price
        Map<String, Double> prices = new HashMap<>();
        prices.put("apple", 0.67);
        System.out.println("egg: "
            + prices.getOrDefault("egg", 0.0));

        // a collection holds objects: Integer
        List<Integer> grades = new ArrayList<>();
        grades.add(42);
        int first = grades.get(0);
        System.out.println("grade: " + first);
    }
}
```

```output
queue out: Alice
stack out: plate 2
egg: 0.0
grade: 42
```

```notes
15 = "`push` puts at the front, same as `addFirst`."
23 = "Missing key: returns the default instead of null."
27 = "Autoboxing: the `int` becomes an `Integer` by itself."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Every idea has a type {track=rust}

- Algorithms give the idea and Rust gives the type: a hash table is HashMap, a set is HashSet, a growable array is Vec, a queue is VecDeque, smallest-first is BinaryHeap with Reverse.
- When in doubt, Vec, HashMap and VecDeque. LinkedList exists, but almost nothing needs it.
- An int is stored as is: a Vec<i32> holds the numbers themselves, with no box and no wrapper.
- A queue is push_back + pop_front; a stack is push + pop on a Vec. I never use a Vec as a queue.
- A key of HashMap or HashSet must be Hash + Eq, and a BinaryHeap needs Ord: an f64 is none of them.

## ideia.md

```md
# Every idea has a type
- The algorithm gives the idea; the `std` already ships the type.
- **When in doubt:** `Vec`, `HashMap` and `VecDeque`. `LinkedList` exists, but almost nothing needs it.
- **Slice in the signature:** `fn total(xs: &[i32])` takes a `Vec` or an array: the caller does not depend on the container.
- An `i32` goes into a `Vec<i32>` as is: no box, no wrapper, no `null`.
- `BinaryHeap` pops the **largest**. For the smallest, push `Reverse(n)`.
- Keys of `HashMap` and `HashSet` need `Hash` + `Eq`; `BinaryHeap` needs `Ord`. An `f64` has none of them: `NaN != NaN`.
```

```notes
3 = "`LinkedList` is a doubly linked list; the cursors that insert in its middle are still unstable."
```

```panel
kind = "table"
title = "Idea → Rust"
header = ["Idea", "Type"]
rows = [
  ["array", "`[i32; 3]`"],
  ["growable array", "`Vec`"],
  ["hash table", "`HashMap`"],
  ["set", "`HashSet`"],
  ["queue", "`VecDeque`: `push_back` / `pop_front`"],
  ["stack", "`Vec`: `push` / `pop`"],
  ["priority queue", "`BinaryHeap` + `Reverse`: smallest comes out"],
  ["graph", "`HashMap<String, Vec<String>>`"],
]
```

## types.rs

```rust
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

fn main() {
    // queue: enters at the back, leaves from the front
    let mut queue = VecDeque::new();
    queue.push_back("Alice");
    queue.push_back("Bob");
    println!("queue out: {:?}", queue.pop_front());

    // stack: push and pop on the same end of a Vec
    let mut stack = Vec::new();
    stack.push("plate 1");
    stack.push("plate 2");
    println!("stack out: {:?}", stack.pop());

    // smallest first: Reverse flips the max-heap
    let mut heap = BinaryHeap::new();
    for n in [5, 1, 3] {
        heap.push(Reverse(n));
    }
    println!("smallest: {:?}", heap.pop().map(|r| r.0));

    // hash table: name -> price
    let mut prices: HashMap<&str, f64> = HashMap::new();
    prices.insert("apple", 0.67);
    println!("egg: {}", prices.get("egg").copied().unwrap_or(0.0));

    // an int is stored as is: no box, no wrapper
    let mut grades: Vec<i32> = Vec::new();
    grades.push(42);
    let first = grades[0];
    println!("grade: {first}");
}
```

```output
queue out: Some("Alice")
stack out: Some("plate 2")
smallest: Some(1)
egg: 0
grade: 42
```

```notes
13 = "`push` adds at the end and `pop` takes from the end: last in, first out."
20 = "`Reverse` flips the order: the largest `Reverse` holds the smallest `n`."
27 = "A missing key is `None`, never null; here it becomes a default."
31 = "The `i32` itself goes in: no autoboxing, no `Integer`."
```

## armadilha.rs

{{quiz:c1-trap-2}}

# Every idea has a type {track=python}

- Algorithms give the idea and Python gives the type: a hash table is dict, a set is set, a growable array is list, a queue is deque, smallest-first is a list run by heapq.
- When in doubt, list, dict and deque.
- Everything is an object: a list holds references, so an int goes in as it is, with no wrapper.
- A queue is append + popleft on a deque; a stack is append + pop on a list. I never use a list as a queue.
- A dict key or a set item must be hashable: a tuple works, a list doesn't.

## ideia.md

```md
# Every idea has a type
- The algorithm gives the idea; the built-ins and the standard library already ship the type.
- **When in doubt:** `list`, `dict` and `deque`. For smallest-first, a `list` run by `heapq`.
- **Read without failing:** `d.get(k, default)`. `d.setdefault(k, value)` also stores the value when the key is missing.
- `deque` is a queue: `append` on the right, `popleft` on the left.
- A `list` is a stack: `append` and `pop` at the end.
- `dict` keys and `set` items must be **hashable**: `str`, `int` and `tuple` work; a `list` raises TypeError.
```

```notes
3 = "heapq works on a plain list: heappush and heappop keep the smallest at position 0."
```

```panel
kind = "table"
title = "Idea → Python"
header = ["Idea", "Type"]
rows = [
  ["array", "`list`"],
  ["hash table", "`dict`"],
  ["set", "`set`"],
  ["queue", "`deque`: `append` / `popleft`"],
  ["stack", "`list`: `append` / `pop`"],
  ["priority queue", "`heapq`: the smallest comes out"],
  ["graph", "`dict[str, list[str]]`"],
]
```

## type_choice.py

```python
import heapq
from collections import deque

# queue: enters at the right, leaves from the left
queue = deque()
queue.append("Alice")
queue.append("Bob")
print("queue out:", queue.popleft())

# stack: append and pop on the same end of a list
stack = []
stack.append("plate 1")
stack.append("plate 2")
print("stack out:", stack.pop())

# smallest first: heapq keeps the smallest at position 0
heap = []
for n in (5, 1, 3):
    heapq.heappush(heap, n)
print("smallest:", heapq.heappop(heap))

# dict: name -> price
prices = {"apple": 0.67}
print("egg:", prices.get("egg", 0.0))

# an int goes in as it is: everything is an object already
grades = [42]
print("grade:", grades[0])
```

```output
queue out: Alice
stack out: plate 2
smallest: 1
egg: 0.0
grade: 42
```

```notes
14 = "`pop` takes the last one in: a stack."
19 = "The list itself is the heap: only position 0 is sure to be the smallest."
24 = "A missing key gives the default, not a KeyError."
27 = "An int is already an object: no wrapper to write."
```

## armadilha.py

{{quiz:c1-trap-3}}

# Every idea has a type {track=go}

- Algorithms give the idea and Go gives the type: a hash table is map, a set is map[T]struct{}, a growable array is a slice, smallest-first is container/heap.
- When in doubt, slice and map. container/list is a linked list that is seldom needed.
- A slice of int holds the numbers themselves, with no box and no wrapper.
- A queue is append + q[1:]; a stack is append + s[:len(s)-1].
- A map key must be comparable: a struct of strings works, a slice does not compile.

## ideia.md

```md
# Every idea has a type
- The algorithm gives the idea; the language and the standard library give the type.
- **When in doubt:** slice and `map`. `container/list` is a linked list, seldom needed.
- **A set** is `map[T]struct{}`: the empty struct takes no space. `map[T]bool` reads easier.
- `v, ok := m[k]` tells a missing key apart from a stored zero.
- `container/heap` works on your own type with `Len`, `Less`, `Swap`, `Push` and `Pop`; `Less` decides who comes out first.
- A `map` key must be comparable: a slice, a map or a function as key does not compile.
```

```panel
kind = "table"
title = "Idea → Go"
header = ["Idea", "Type"]
rows = [
  ["array", "`[3]int`"],
  ["growable array", "slice: `[]int`"],
  ["hash table", "`map[K]V`"],
  ["set", "`map[T]struct{}`"],
  ["queue", "slice: `append` / `q[1:]`"],
  ["stack", "slice: `append` / `s[:len(s)-1]`"],
  ["priority queue", "`container/heap`"],
  ["graph", "`map[string][]string`"],
]
```

## types.go

```go
package main

import (
	"container/heap"
	"fmt"
)

// minHeap tells container/heap how to order the ints
type minHeap []int

func (h minHeap) Len() int           { return len(h) }
func (h minHeap) Less(i, j int) bool { return h[i] < h[j] }
func (h minHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *minHeap) Push(x any)        { *h = append(*h, x.(int)) }
func (h *minHeap) Pop() any {
	old := *h
	last := old[len(old)-1]
	*h = old[:len(old)-1]
	return last
}

func main() {
	// queue: enters at the end, leaves from the front
	queue := []string{"Alice", "Bob"}
	fmt.Println("queue out:", queue[0])
	queue = queue[1:]

	// stack: enters and leaves at the end
	stack := []string{"plate 1", "plate 2"}
	fmt.Println("stack out:", stack[len(stack)-1])
	stack = stack[:len(stack)-1]

	// smallest first: a heap over a slice
	h := &minHeap{}
	for _, n := range []int{5, 1, 3} {
		heap.Push(h, n)
	}
	fmt.Println("smallest:", heap.Pop(h))

	// hash table: name -> price
	prices := map[string]float64{"apple": 0.67}
	price, ok := prices["egg"]
	fmt.Println("egg:", price, ok)

	// a slice of int holds the numbers themselves
	grades := []int{42}
	fmt.Println("grade:", grades[0])
	fmt.Println("left:", queue, stack)
}
```

```output
queue out: Alice
stack out: plate 2
smallest: 1
egg: 0 false
grade: 42
left: [Bob] [plate 1]
```

```notes
26 = "Slicing from 1 leaves the first item out, without shifting anyone."
36 = "`heap.Push` appends and then moves the item up to its place."
42 = "A missing key gives the zero value, and ok says it was not there."
```

## armadilha.go

{{quiz:c1-trap-4}}

# Every idea has a structure {track=js-ts}

- Algorithms give the idea and JavaScript gives the structure: a hash table is Map, a set is Set, a list, queue or stack is an Array.
- When in doubt, Array, Map and Set. There is no built-in heap or deque.
- A stack is push + pop. A queue is push at the end plus a head index to read it.
- Map.get on a missing key gives undefined: I give it a default with ??.
- sort without a comparator orders as text, even for numbers.

## ideia.md

```md
# Every idea has a structure
- The algorithm gives the idea; the language ships `Array`, `Map` and `Set`.
- **Stack:** `push` and `pop`, both at the end.
- **Queue:** `push` at the end, read with a head index. `shift` moves every remaining item.
- **Map:** `set`, `get`, `has`, `size`. Brackets on a Map make plain properties, not entries.
- **No heap, no deque:** sort when you need the order, or write your own.
- `sort` compares as text unless you pass `(a, b) => a - b`. `slice` copies part of an array.
```

```notes
3 = "`push`, `pop` and the head index never move the items already there."
4 = "By the language's rules `shift` renumbers the rest: don't count on it being cheap."
```

```panel
kind = "table"
title = "Idea → JavaScript"
header = ["Idea", "Structure"]
rows = [
  ["growable array", "`Array`"],
  ["hash table", "`Map`"],
  ["set", "`Set`"],
  ["stack", "`Array`: `push` / `pop`"],
  ["queue", "`Array` + head index"],
  ["priority queue", "none built in: sort, or write a heap"],
  ["graph", "`Map<string, string[]>`"],
]
```

## types.ts

```typescript
// queue: an array plus a head index, so nothing shifts
const queue = ["Alice", "Bob"];
let head = 0;
console.log("queue out:", queue[head++]);

// stack: push and pop on the same end
const stack: string[] = [];
stack.push("plate 1");
stack.push("plate 2");
console.log("stack out:", stack.pop());

// hash table: name -> price
const prices = new Map([["apple", 0.67]]);
console.log("egg:", prices.get("egg") ?? 0);

// set: a repeated item goes in once
console.log("colors:", new Set(["red", "blue", "red"]).size);

// no built-in heap: sort, with a comparator
const times = [10, 5, 1];
console.log("default sort:", times.toSorted().join(" "));
console.log("by number:", times.toSorted((a, b) => a - b).join(" "));
```

```output
queue out: Alice
stack out: plate 2
egg: 0
colors: 2
default sort: 1 10 5
by number: 1 5 10
```

```notes
4 = "The head moves; nothing in the array does."
14 = "A missing key gives `undefined`, and `??` turns it into a default."
21 = "`toSorted` returns a sorted copy; without a comparator, 10 comes before 5."
```

## armadilha.ts

{{quiz:c1-trap-5}}

# Every idea has a type {track=kotlin}

- Algorithms give the idea and Kotlin gives the type: a hash table is mutableMapOf, a set is mutableSetOf, a growable array is mutableListOf, queue and stack are ArrayDeque, smallest-first is the JVM's PriorityQueue.
- On the JVM, mutableListOf gives a java.util.ArrayList; mutableMapOf and mutableSetOf give a LinkedHashMap and a LinkedHashSet, which keep insertion order.
- When in doubt: a mutable list, a mutable map and ArrayDeque.
- List, Set and Map are types that only read; MutableList, MutableSet and MutableMap can change. What leaves the service is the reading type.
- A queue is addLast + removeFirst; a stack is addLast + removeLast. IntArray is the JVM's int[]; a List<Int> holds boxed Integer objects.

## ideia.md

```md
# Every idea has a type
- The algorithm gives the idea; the stdlib and the JVM already ship the type.
- **When in doubt:** `mutableListOf`, `mutableMapOf` and `ArrayDeque`.
- **Reading type on the outside:** `fun total(xs: List<Int>)` takes any list, and the function cannot add to it through `xs`.
- `IntArray` is `int[]`, with no box. `List<Int>` holds `Integer` objects.
- `java.util.PriorityQueue` hands out the **smallest** first.
```

```notes
5 = "`List` is not a promise that nobody changes the list: whoever holds it as `MutableList` still can."
```

```panel
kind = "table"
title = "Idea → Kotlin"
header = ["Idea", "Type"]
rows = [
  ["array", "`IntArray`, `Array<T>`"],
  ["growable array", "`mutableListOf` (`ArrayList`)"],
  ["hash table", "`mutableMapOf` (`LinkedHashMap`)"],
  ["set", "`mutableSetOf` (`LinkedHashSet`)"],
  ["queue", "`ArrayDeque`: `addLast` / `removeFirst`"],
  ["stack", "`ArrayDeque`: `addLast` / `removeLast`"],
  ["priority queue", "`PriorityQueue`: smallest comes out"],
  ["graph", "`Map<String, List<String>>`"],
]
```

## types.kt

```kotlin
import java.util.PriorityQueue

fun main() {
    // queue: enters at the end, leaves from the front
    val queue = ArrayDeque<String>()
    queue.addLast("Alice")
    queue.addLast("Bob")
    println("queue out: ${queue.removeFirst()}")

    // stack: enters and leaves at the same end
    val stack = ArrayDeque<String>()
    stack.addLast("plate 1")
    stack.addLast("plate 2")
    println("stack out: ${stack.removeLast()}")

    // smallest first
    val pending = PriorityQueue<Int>()
    pending.add(5)
    pending.add(1)
    println("smallest: ${pending.poll()}")

    // hash table: name -> price
    val prices = mutableMapOf("apple" to 0.67)
    println("egg: ${prices["egg"] ?: 0.0}")

    // the type says it can change
    val grades: MutableList<Int> = mutableListOf()
    grades.add(42)
    println("grade: ${grades[0]}")
}
```

```output
queue out: Alice
stack out: plate 2
smallest: 1
egg: 0.0
grade: 42
```

```notes
20 = "`poll` takes the smallest out; `peek` only looks."
24 = "Missing key: `[]` gives null, and `?:` supplies the default."
```

## armadilha.kt

{{quiz:c1-trap-6}}

# Every idea has a type {track=c-cpp}

- The algorithm gives the idea and std already has the type: `std::unordered_map`, `std::unordered_set`, `std::vector`, `std::deque` and `std::priority_queue`.
- When in doubt: `vector` for a sequence, `unordered_map` for lookup by key, `deque` for a queue.
- A container keeps values: `push_back` copies (or moves) the object into it.
- `std::span<const int>` takes a vector or an array without copying the items.
- `pop` and `pop_front` return nothing: I read `top()` or `front()` before removing.
- `priority_queue` hands out the largest first; with `std::greater<>`, the smallest.

## ideia.md

```md
# From the idea to the type
- Lookup by key: `std::unordered_map`.
- "Have I seen this?": `std::unordered_set`.
- A sequence that grows: `std::vector`.
- Queue: `std::deque`. `std::queue` wraps a deque and shows only entry and exit.
- Stack: a `std::vector` with `push_back` and `pop_back`.
- "Always the most urgent next": `std::priority_queue`.
- To only read a list, the parameter is `std::span<const int>`.
```

```panel
kind = "table"
title = "Idea → C++"
header = ["Idea", "Type"]
rows = [
  ["array", "`std::array<int, 3>`"],
  ["growable array", "`std::vector`"],
  ["hash table", "`std::unordered_map`"],
  ["set", "`std::unordered_set`"],
  ["queue", "`std::deque`: `push_back` / `pop_front`"],
  ["stack", "`std::vector`: `push_back` / `pop_back`"],
  ["priority queue", "`std::priority_queue` + `std::greater<>`: smallest comes out"],
  ["graph", "`unordered_map<string, vector<string>>`"],
]
```

## types.cpp

```cpp
#include <deque>
#include <functional>
#include <print>
#include <queue>
#include <string>
#include <unordered_map>
#include <vector>

int main() {
    // queue: in at the back, out at the front
    std::deque<std::string> line;
    line.push_back("Alice");
    line.push_back("Bob");
    std::println("queue gives: {}", line.front());
    line.pop_front();

    // stack: in and out at the back of a vector
    std::vector<std::string> stack;
    stack.push_back("plate 1");
    stack.push_back("plate 2");
    std::println("stack gives: {}", stack.back());
    stack.pop_back();

    // smallest first: greater<> flips the priority_queue
    std::priority_queue<int, std::vector<int>, std::greater<>> heap;
    for (int n : {5, 1, 3}) {
        heap.push(n);
    }
    std::println("smallest: {}", heap.top());

    // hash table: name -> price
    std::unordered_map<std::string, double> prices;
    prices["apple"] = 0.67;
    std::println("has egg: {}", prices.contains("egg"));

    // the vector keeps a copy of the value
    std::string name = "Ana";
    std::vector<std::string> names{name};
    name = "Bia";
    std::println("in the vector: {}", names[0]);
}
```

```output
queue gives: Alice
stack gives: plate 2
smallest: 1
has egg: false
in the vector: Ana
```

```notes
25 = "Without `greater<>`, the top would be the largest."
38 = "The vector copies the text: changing `name` later leaves the item alone."
```

## armadilha.cpp

{{quiz:c1-trap-7}}

# Every idea has a structure {track=php}

- The algorithm gives the idea and PHP already has the structure: the array is an ordered hash map, SplQueue is a queue, SplMinHeap hands out the smallest first.
- A queue is enqueue + dequeue; a stack is $a[] = and array_pop, the same end.
- A key that is missing gives a warning and null: ?? gives a default instead.
- An array holds any value, but its keys are only int or string: '7' is stored as the int 7.
- PHP has no set type built into the language: I use the values as keys and ask with isset.

## ideia.md

```md
# Every idea has a structure
- **Array:** a list and a hash map in one, keys kept in insertion order.
- **Lookup by key:** `$price['apple']`, O(1) on average. "Have I seen this?": `isset($seen[$id])`.
- **Queue:** `SplQueue`: `enqueue` at the back, `dequeue` from the front.
- **Stack:** a plain array: `$a[] = $x` and `array_pop($a)`.
- **Smallest first:** `SplMinHeap`: `insert`, then `extract`.
- **Keys** are int or string. An array as a key throws a `TypeError`.
```

```notes
6 = "`SplMaxHeap` hands out the largest first."
```

```panel
kind = "table"
title = "Idea → PHP"
header = ["Idea", "Structure"]
rows = [
  ["growable list", "array (keys 0, 1, 2…)"],
  ["hash map", "array with keys"],
  ["set", "array keys + `isset`"],
  ["queue", "`SplQueue`: `enqueue` / `dequeue`"],
  ["stack", "array: `[]` / `array_pop`"],
  ["priority queue", "`SplMinHeap` / `SplMaxHeap`"],
  ["graph", "array of arrays"],
]
```

## collections.php

```php
<?php
declare(strict_types=1);

// queue: enter at one end, leave at the other
$queue = new SplQueue();
$queue->enqueue('Ana');
$queue->enqueue('Bia');
echo "queue: ", $queue->dequeue(), "\n";

// stack: enter and leave at the same end
$stack = ['draft', 'review'];
$stack[] = 'publish';
echo "stack: ", array_pop($stack), "\n";

// hash map: ?? gives 0 to a key that is missing
$stock = [];
foreach (['mug', 'pen', 'mug'] as $sku) {
    $stock[$sku] = ($stock[$sku] ?? 0) + 1;
}
echo "mug: ", $stock['mug'], "\n";

// smallest first
$deadlines = new SplMinHeap();
foreach ([30, 5, 12] as $minutes) {
    $deadlines->insert($minutes);
}
echo "next deadline: ", $deadlines->extract(), "\n";

// a key such as '7' is stored as the int 7
$seats = ['7' => 'Ana'];
echo "key: ", gettype(array_key_first($seats)), "\n";
```

```output
queue: Ana
stack: publish
mug: 2
next deadline: 5
key: integer
```

```notes
5 = "`SplQueue` is a linked list: both ends are O(1)."
18 = "A key that is not there yet counts as 0, with no warning."
31 = "`array_key_first` returns the first key: here an int, not the text written."
```

## armadilha.php

{{quiz:c1-trap-8}}

# Same object or same value

- On an object, == asks "is it the same object?" and equals asks "does it have the same value?". Only on a primitive does == compare values.
- A String that comes from outside (request, Scanner, database) is a new object: == gives false with the same text.
- Integer and Long cache -128 to 127: == passes with id 42 in the test and breaks with 128 in production. I use equals or Objects.equals.
- A record gets equals and hashCode by value and works as a key. A class without them goes into the HashSet twice.

## ideia.md

```md
# Same object or same value
- On an object, `==` asks **"is it the same object?"**. `equals` asks **"does it have the same value?"**.
- Only on a primitive (`int`, `long`) does `==` compare values.
- A String from outside (request, Scanner, database) is a new object: `==` gives false with the same text.
- `Integer` and `Long` cache -128 to 127: `==` passes in the test and breaks with id 128.
- A `record` gets `equals` and `hashCode` by value: it works as a key in `HashMap` and `HashSet`.
```

```notes
4 = "Equal literals may give true by chance, hiding the bug in tests."
5 = "The `Integer.valueOf` cache, used by autoboxing. Outside the range, each value is a new object."
```

```panel
kind = "table"
title = "What == compares"
caption = "`Objects.equals(a, b)` also accepts null."
header = ["Type", "==", "Use"]
rows = [
  ["`int`, `long`", "value", "`==`"],
  ["`String`", "object", "`equals`"],
  ["`Integer`, `Long`", "object (cache up to 127)", "`equals` or `Objects.equals`"],
  ["`record`", "object", "`equals` comes built in"],
  ["class without `equals`", "object", "identity only"],
]
```

## Equality.java

```java
import java.util.*;

public class Equality {
    record Item(String sku) {}

    static class OldItem {
        String sku;
        OldItem(String sku) { this.sku = sku; }
    }

    public static void main(String[] args) {
        Integer a = 127, b = 127;
        System.out.println("127 == 127: " + (a == b));
        Integer c = 128, d = 128;
        System.out.println("128 == 128: " + (c == d));
        System.out.println("equals: " + c.equals(d));
        Long id = 128L, owner = 128L;
        System.out.println("Objects.equals: "
            + Objects.equals(id, owner));

        Set<Item> newItems = new HashSet<>();
        newItems.add(new Item("A1"));
        newItems.add(new Item("A1"));
        System.out.println("record: " + newItems.size());

        Set<OldItem> oldItems = new HashSet<>();
        oldItems.add(new OldItem("A1"));
        oldItems.add(new OldItem("A1"));
        System.out.println("class: " + oldItems.size());
    }
}
```

```output
127 == 127: true
128 == 128: false
equals: true
Objects.equals: true
record: 1
class: 2
```

```notes
15 = "Two objects: the cache only goes up to 127."
26 = "Without `equals` and `hashCode`, the `HashSet` compares addresses."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-dono.log

{{quiz:c2-incident-1}}

# Same value or same identity {track=rust}

- In Rust, == is value equality: it calls PartialEq. Identity is another question: std::ptr::eq or Rc::ptr_eq.
- A String and a &str with the same text are equal. There is no Integer cache: 128 == 128 is always true.
- derive(PartialEq, Eq, Hash) makes a struct comparable by value and usable as a key. Without Hash, the HashSet does not compile.
- An f64 has only PartialEq: NaN != NaN, so no Eq and no Hash.

## ideia.md

```md
# Same value or same identity
- `==` calls `PartialEq` and compares **values**: `String` with `String`, `String` with `&str`, `i32` with `i32`.
- **Identity** is another question: `std::ptr::eq(&a, &b)` or `Rc::ptr_eq`.
- No `Integer` cache: `128 == 128` is always `true`.
- `#[derive(PartialEq, Eq, Hash)]` gives a struct value equality and makes it a key. Without `Hash`, the compiler refuses the `HashSet`.
- `f64` is only `PartialEq`: `NaN != NaN`, so no `Eq` and no `Hash`. And `0.0 == -0.0`, although their `to_bits` differ.
```

```notes
6 = "A key that comes from an `f64` goes through integer cents."
```

```panel
kind = "table"
title = "What == compares"
header = ["Type", "==", "Identity"]
rows = [
  ["`i32`, `u64`", "value", "none"],
  ["`String`, `&str`", "content", "`ptr::eq`"],
  ["`Rc<T>`", "the value inside", "`Rc::ptr_eq`"],
  ["struct with `derive(PartialEq)`", "field by field", "`ptr::eq`"],
  ["`f64`", "value, `NaN` never equal", "none"],
]
```

## equality.rs

```rust
use std::collections::HashSet;
use std::rc::Rc;

#[derive(PartialEq, Eq, Hash)]
struct Item {
    sku: String,
}

fn main() {
    let a = String::from("Maggie");
    let b = String::from("Maggie");
    println!("String == String: {}", a == b);
    println!("String == &str: {}", a == "Maggie");
    println!("same address: {}", std::ptr::eq(&a, &b));

    let (c, d) = (128, 128);
    println!("128 == 128: {}", c == d);

    let x = Rc::new(Item { sku: "A1".to_string() });
    let y = Rc::clone(&x);
    let z = Rc::new(Item { sku: "A1".to_string() });
    println!("x == z: {}", x == z);
    println!("ptr_eq x, y: {}", Rc::ptr_eq(&x, &y));
    println!("ptr_eq x, z: {}", Rc::ptr_eq(&x, &z));

    let mut items = HashSet::new();
    items.insert(Item { sku: "A1".to_string() });
    items.insert(Item { sku: "A1".to_string() });
    println!("set: {}", items.len());

    let nan = f64::NAN;
    println!("NaN == NaN: {}", nan == nan);
    println!("0.0 == -0.0: {}", 0.0 == -0.0);
}
```

```output
String == String: true
String == &str: true
same address: false
128 == 128: true
x == z: true
ptr_eq x, y: true
ptr_eq x, z: false
set: 1
NaN == NaN: false
0.0 == -0.0: true
```

```notes
14 = "Two heap addresses: equal in value, different in identity."
22 = "`Rc` compares the value inside: `Item` has `PartialEq`."
33 = "Equal by `==`, yet different bits: a hash over the bits would break."
```

## armadilha.rs

{{quiz:c2-trap-2}}

## incidente-dono.log

{{quiz:c2-incident-2}}

# Same object or same value {track=python}

- == asks for the same value (it calls __eq__); is asks for the same object.
- A value from outside (request, file, database) is often a new object: is can give False for equal values.
- CPython 3.15 reuses the ints from -5 to 1024, so is passes with small ids in the test and fails with large ones in production. I use ==, and is only for None.
- A frozen dataclass gets __eq__ and __hash__ by value and works in a set. A plain class compares by identity.
- nan == nan is False, yet nan in [nan] is True: a container checks identity first.

## ideia.md

```md
# Same object or same value
- `==` asks **"does it have the same value?"**: it calls `__eq__`.
- `is` asks **"is it the same object?"**. Keep it for `None`.
- CPython 3.15 reuses the small ints, from -5 to 1024; other equal values may be separate objects.
- A class without `__eq__` compares by identity: two equal SKUs stay as two items in a `set`.
- `@dataclass(frozen=True)` writes `__eq__` and `__hash__` from the fields.
- `float("nan") == float("nan")` is `False`.
```

```notes
4 = "An implementation detail: before 3.15 the range stopped at 256. Never rely on it."
6 = "Equal objects must have equal hashes: the two methods go together."
```

```panel
kind = "table"
title = "What each comparison asks"
header = ["Expression", "Asks", "Use"]
rows = [
  ["`a == b`", "same value", "data"],
  ["`a is b`", "same object", "`None`"],
  ["`x in items`", "identity, then `==`", "membership"],
  ["class without `__eq__`", "same object", "identity only"],
]
```

## equality.py

```python
from dataclasses import dataclass


@dataclass(frozen=True)
class Item:
    sku: str


class OldItem:
    def __init__(self, sku):
        self.sku = sku


# int() builds the number at run time, as input from outside would
a, b = int("1024"), int("1024")
print("1024 is 1024:", a is b)
c, d = int("1025"), int("1025")
print("1025 is 1025:", c is d)
print("1025 == 1025:", c == d)

word = "".join(["Mag", "gie"])
literal = "Maggie"
print("text ==:", word == literal, "| is:", word is literal)

new_items = {Item("A1"), Item("A1")}
print("dataclass:", len(new_items))
old_items = {OldItem("A1"), OldItem("A1")}
print("plain class:", len(old_items))

nan = float("nan")
print("nan == nan:", nan == nan, "| in a list:", nan in [nan])
```

```output
1024 is 1024: True
1025 is 1025: False
1025 == 1025: True
text ==: True | is: False
dataclass: 1
plain class: 2
nan == nan: False | in a list: True
```

```notes
17 = "Two objects: the cache stops at 1024 in CPython 3.15."
27 = "Without `__eq__`, the set compares identity: both stay."
31 = "`in` checks identity before ==, so the same nan is found."
```

## armadilha.py

{{quiz:c2-trap-3}}

## incidente-dono.log

{{quiz:c2-incident-3}}

# Same value or same address {track=go}

- == compares values: numbers, strings, arrays and structs of comparable fields. On pointers it compares addresses.
- Slices, maps and functions compare only with nil: use slices.Equal and maps.Equal.
- Two any values are equal only with the same dynamic type and the same value.
- A map key follows the same ==: a pointer key is the address.
- NaN != NaN: a NaN key can be stored but never found.

## ideia.md

```md
# Same value or same address
- `==` compares a `string` by its text and a struct **field by field**.
- On pointers, `==` asks **"is it the same variable?"**; compare `*p == *q` for the values.
- A slice or a `map` compares only with `nil`: use `slices.Equal` or `maps.Equal`.
- An `any` is equal to another only if type **and** value match: `float64(7)` is not `7`.
- Comparing two `any` that hold slices compiles and panics at run time.
```

```panel
kind = "table"
title = "What == compares"
header = ["Type", "=="]
rows = [
  ["`int`, `string`, `bool`", "value"],
  ["struct, array", "field or item by item"],
  ["pointer", "address"],
  ["slice, map, function", "only against `nil`"],
  ["`any`", "dynamic type and value"],
]
```

## equality.go

```go
package main

import "fmt"

type item struct {
	sku string
}

func main() {
	a, b := "Maggie", string([]byte("Maggie"))
	fmt.Println("string == string:", a == b)

	x, y := 128, 128
	fmt.Println("128 == 128:", x == y)

	p, q := &item{"A1"}, &item{"A1"}
	fmt.Println("pointers:", p == q)
	fmt.Println("values:", *p == *q)

	var fromJSON any = float64(7)
	var fromDB any = 7
	fmt.Println("any float64 == any int:", fromJSON == fromDB)

	byValue := map[item]bool{{"A1"}: true, {"A1"}: true}
	fmt.Println("struct key:", len(byValue))
	byPointer := map[*item]bool{p: true, q: true}
	fmt.Println("pointer key:", len(byPointer))
}
```

```output
string == string: true
128 == 128: true
pointers: false
values: true
any float64 == any int: false
struct key: 1
pointer key: 2
```

```notes
17 = "Two `&item{...}` make two variables: same content, different addresses."
22 = "Both print as 7, but the types differ, so they are not equal."
26 = "Two equal-looking pointers are two keys."
```

## armadilha.go

{{quiz:c2-trap-4}}

## incidente-dono.log

{{quiz:c2-incident-4}}

# Same reference or same value {track=js-ts}

- === compares strings, numbers and booleans by value.
- On objects and arrays, === asks whether it is the same object, not whether the contents match.
- Set and Map follow the same identity for object keys: two equal-looking objects are two entries.
- For a value key, I build a string from the fields.
- NaN is not === to itself, yet Set and Map find it. == converts types: I use ===.

## ideia.md

```md
# Same reference or same value
- `===` compares a `string` or `number` by value: text from a request is equal to a literal.
- On an object or array, `===` asks **"is it the same object?"**. So do `includes`, `Set` and `Map` keys.
- To compare by value, compare the fields, or key by a string such as `sku`. `some` takes a test function.
- `NaN === NaN` is false; `Set` and `Map` treat `NaN` as equal to itself.
- `==` converts before comparing: `"7" == 7` is true. Use `===`.
```

```notes
3 = "A literal `{ sku: \"A1\" }` builds a new object every time it runs."
```

```panel
kind = "table"
title = "What === compares"
header = ["Type", "===", "Use"]
rows = [
  ["`number`, `string`, `boolean`", "value", "`===`"],
  ["object, array", "same object", "compare the fields"],
  ["`Set` / `Map` key", "same object", "key by a string"],
  ["`NaN`", "never equal", "`Number.isNaN`"],
]
```

## equality.ts

```typescript
// from JSON, as data from outside would arrive
const body: { name: string } = JSON.parse('{"name":"Maggie"}');
console.log("string === string:", body.name === "Maggie");

const first = { sku: "A1" };
const second = { sku: "A1" };
console.log("object === object:", first === second);
console.log("same field:", first.sku === second.sku);
console.log("Set of objects:", new Set([first, second]).size);
console.log("Set of skus:", new Set([first.sku, second.sku]).size);

const missing = Number("abc");
console.log("NaN === NaN:", missing === missing);
console.log("Set finds NaN:", new Set([missing]).has(NaN));

const code: unknown = "7";
console.log("loose ==:", code == 7);
console.log("strict ===:", code === 7);
```

```output
string === string: true
object === object: false
same field: true
Set of objects: 2
Set of skus: 1
NaN === NaN: false
Set finds NaN: true
loose ==: true
strict ===: false
```

```notes
9 = "Same content, two objects: the Set keeps both."
14 = "`===` says false, yet the Set finds it."
17 = "`==` converts the string to a number first."
```

## armadilha.ts

{{quiz:c2-trap-5}}

## incidente-dono.log

{{quiz:c2-incident-5}}

# Same value or same object {track=kotlin}

- In Kotlin, == calls equals: "same value?". === asks "is it the same object?".
- A String is compared by content with ==, so text read from a request or the database just works.
- A data class gets equals and hashCode from the properties of its primary constructor, and works as a key. A class that overrides neither compares identity.
- Int? is a boxed Integer on the JVM: === on it passes with 127 and fails with 128. To compare values, I use ==.
- On an array, == compares identity: contentEquals compares the elements. A List compares item by item.

## ideia.md

```md
# Same value or same object
- `==` calls `equals` and asks **"same value?"**. `===` asks **"same object?"**.
- A `String` from outside (request, database) equals the literal with `==`.
- `data class`: `equals` and `hashCode` from the primary constructor, so it works as a key.
- `Int?` and `Long?` are boxed: `===` depends on the JVM's cache, from -128 to 127.
- Arrays compare identity with `==`; use `contentEquals`.
```

```notes
4 = "A property declared in the class body stays out of `equals` and `hashCode`."
5 = "Outside the cache range, don't expect the same object for the same number."
```

```panel
kind = "table"
title = "What == compares"
header = ["Type", "==", "==="]
rows = [
  ["`Int`, `Long`", "value", "don't use it"],
  ["`String`", "content", "object"],
  ["`data class`", "constructor properties", "object"],
  ["class that overrides neither", "identity", "object"],
  ["array", "identity", "object"],
  ["`List`", "item by item", "object"],
]
```

## equality.kt

```kotlin
data class Item(val sku: String)

class OldItem(val sku: String)

fun main() {
    val a = "Maggie"
    val b = listOf("Mag", "gie").joinToString("")
    println("a == b: ${a == b}")
    println("a === b: ${a === b}")

    val c: Int? = 127
    val d: Int? = 127
    println("127 === 127: ${c === d}")
    val e: Int? = 128
    val f: Int? = 128
    println("128 === 128: ${e === f}")
    println("128 == 128: ${e == f}")

    println("data class: ${setOf(Item("A1"), Item("A1")).size}")
    println("class: ${setOf(OldItem("A1"), OldItem("A1")).size}")

    val x = intArrayOf(1, 2)
    val y = intArrayOf(1, 2)
    println("arrays ==: ${x == y}")
    println("contentEquals: ${x.contentEquals(y)}")
    println("lists ==: ${listOf(1, 2) == listOf(1, 2)}")
}
```

```output
a == b: true
a === b: false
127 === 127: true
128 === 128: false
128 == 128: true
data class: 1
class: 2
arrays ==: false
contentEquals: true
lists ==: true
```

```notes
7 = "Built at run time: another object with the same text."
16 = "Two objects: the cache stops at 127."
20 = "`OldItem` overrides neither `equals` nor `hashCode`: the set keeps both."
```

## armadilha.kt

{{quiz:c2-trap-6}}

## incidente-dono.log

{{quiz:c2-incident-6}}

# Same value or same object {track=c-cpp}

- `==` compares the value when the type defines it: on `std::string`, it compares the characters.
- A pointer, raw or `shared_ptr`, is one thing and the object it points to is another: before `==`, I ask which of the two I am comparing.
- My own struct gets no `==` by itself: I write it or ask for it with `= default`.
- `std::set` compares with `<`; `std::unordered_set` needs `==` and a `std::hash` specialization.

## ideia.md

```md
# Value or address
- `a == b` calls the operator of the type.
- `&a == &b` asks whether they are the same object.
- A pointer holds an address: `p` is the arrow, `*p` is what it points to.
- Copying a `std::shared_ptr` does not copy the object: both point to it.
- `auto operator<=>(const Item&) const = default;` gives the ordering and `==` too.
- `NaN` equals nothing, not even itself; `0.0` and `-0.0` are equal.
```

```panel
kind = "table"
title = "Three questions"
header = ["Question", "How"]
rows = [
  ["same value?", "`a == b`"],
  ["same object?", "`&a == &b`"],
  ["same value pointed to?", "`*p == *q`"],
]
```

## equality.cpp

```cpp
#include <limits>
#include <memory>
#include <print>
#include <set>
#include <string>

struct Item {
    std::string sku;
    auto operator<=>(const Item&) const = default;
};

int main() {
    std::string a = "Maggie";
    std::string b = "Maggie";
    std::println("string == string: {}", a == b);
    std::println("same address: {}", &a == &b);

    auto x = std::make_shared<Item>("A1");
    auto y = x;
    auto z = std::make_shared<Item>("A1");
    std::println("x == y: {}", x == y);
    std::println("x == z: {}", x == z);
    std::println("*x == *z: {}", *x == *z);

    std::set<Item> items;
    items.insert({"A1"});
    items.insert({"A1"});
    std::println("set: {}", items.size());

    double nan = std::numeric_limits<double>::quiet_NaN();
    std::println("NaN == NaN: {}", nan == nan);
    std::println("0.0 == -0.0: {}", 0.0 == -0.0);
}
```

```output
string == string: true
same address: false
x == y: true
x == z: false
*x == *z: true
set: 1
NaN == NaN: false
0.0 == -0.0: true
```

```notes
19 = "`y` is another pointer to the same `Item`."
23 = "With `*`, it compares the two `Item`s, using the generated `==`."
```

## armadilha.cpp

{{quiz:c2-trap-7}}

## incidente-dono.log

{{quiz:c2-incident-7}}

# Same value or same object {track=php}

- == compares values after converting types; === also requires the same type, and for objects the same instance.
- Two numeric strings are compared as numbers by ==: '007' == '7' is true. For text, ===.
- in_array and array_search use == unless I pass true as the third argument.
- Objects with == compare their properties; with ===, whether they are the same object.

## ideia.md

```md
# Same value or same object
- `==` converts and then compares. `===` compares **type and value** with no conversion.
- Two numeric strings are compared as numbers: `'1e3' == '1000'` is true.
- Objects: `==` compares the properties; `===` asks **"is it the same object?"**.
- Arrays: `===` also requires the same order of keys; `==` only the same pairs.
- `spl_object_id` gives a number that identifies an object while it lives.
- Secrets (tokens, hashes): `hash_equals`, never `==`.
```

```notes
2 = "Since PHP 8, `0 == 'abc'` is false: a non-numeric string is compared as text."
```

```panel
kind = "table"
title = "What == and === compare"
header = ["Values", "==", "==="]
rows = [
  ["int and int", "value", "value and type"],
  ["two numeric strings", "as numbers", "text"],
  ["objects", "properties", "same instance"],
  ["arrays", "same pairs", "same pairs, same order, same types"],
]
```

## equality.php

```php
<?php
declare(strict_types=1);

class Money
{
    public function __construct(public int $cents) {}
}

// from a form or a file, the code only knows it is a string
function received(string $text): string
{
    return $text;
}

$a = new Money(500);
$b = new Money(500);
$c = [$a][0];
echo "a == b: ", var_export($a == $b, true), "\n";
echo "a === b: ", var_export($a === $b, true), "\n";
echo "a === c: ", var_export($a === $c, true), "\n";

// two numeric strings are compared as numbers by ==
$long = received('007');
$short = received('7');
echo "'007' == '7': ", var_export($long == $short, true), "\n";
echo "'007' === '7': ", var_export($long === $short, true), "\n";

$codes = [$long, received('010')];
echo "loose: ",
    var_export(in_array('10', $codes), true), "\n";
echo "strict: ",
    var_export(in_array('10', $codes, true), true), "\n";
```

```output
a == b: true
a === b: false
a === c: true
'007' == '7': true
'007' === '7': false
loose: true
strict: false
```

```notes
17 = "`$c` and `$a` are the same object: keeping it in an array does not copy it."
25 = "Both sides look like numbers: 7 and 7."
32 = "Strict: same type and same text, so '10' is not '010'."
```

## armadilha.php

{{quiz:c2-trap-8}}

## incidente-dono.log

{{quiz:c2-incident-8}}

# What the compiler lets through

- map.get on a missing key returns null, and unwrapping null into an int throws NullPointerException. I use getOrDefault.
- An int goes up to ~2.1 billion and wraps around without warning. Sums and counts go in long, and Math.addExact fails instead of lying.
- 7 / 2 between ints gives 3, and double gets 0.1 + 0.2 wrong. Money is a long of cents or BigDecimal.
- List.of and stream().toList() are immutable; to change one, I copy it with new ArrayList<>(...).
- Removing inside a for-each throws ConcurrentModificationException. The safe way is removeIf.

## ideia.md

```md
# What the compiler lets through
- `map.get` without the key returns null; into an `int`, it becomes a NullPointerException. Same for an `Integer` field in a DTO (Data Transfer Object).
- `int` goes up to 2,147,483,647 and wraps around without warning: in cents, about R$ 21 million.
- `7 / 2` between ints gives 3, and `double` gets `0.1 + 0.2` wrong. Money is a `long` of cents or `BigDecimal`.
- `List.of(...)` and `stream().toList()` are immutable: `add` throws UnsupportedOperationException.
- Removing inside a for-each throws ConcurrentModificationException.
```

```notes
4 = "`0.1 + 0.2` gives 0.30000000000000004: `double` stores in base 2."
```

```panel
kind = "table"
title = "Production error → cause → fix"
header = ["Error", "Cause", "Fix"]
rows = [
  ["NullPointerException", "null unwrapped", "`getOrDefault`"],
  ["negative total", "`int` overflowed", "`long` / `Math.addExact`"],
  ["UnsupportedOperationException", "immutable list", "`new ArrayList<>(...)`"],
  ["ConcurrentModificationException", "remove in for-each", "`removeIf`"],
]
```

## Overflow.java

```java
public class Overflow {
    public static void main(String[] args) {
        int sale = 1_100_000_000; // cents
        int total = sale + sale;
        System.out.println("int:  " + total);
        long correct = (long) sale + sale;
        System.out.println("long: " + correct);
        try {
            Math.addExact(sale, sale);
        } catch (ArithmeticException e) {
            System.out.println("addExact: "
                + e.getClass().getSimpleName()
                + ": " + e.getMessage());
        }
        System.out.println("7 / 2   = " + 7 / 2);
        System.out.println("7 / 2.0 = " + 7 / 2.0);
        System.out.println("0.1 + 0.2 = "
            + (0.1 + 0.2));
    }
}
```

```output
int:  -2094967296
long: 2200000000
addExact: ArithmeticException: integer overflow
7 / 2   = 3
7 / 2.0 = 3.5
0.1 + 0.2 = 0.30000000000000004
```

```notes
4 = "Past 2,147,483,647, it wraps around through the negatives."
6 = "The cast comes before the sum: the whole calculation runs in `long`."
9 = "Blows up right away instead of storing a wrong number."
```

## armadilha.java

{{quiz:c3-trap-1}}

## incidente-relatorio.log

{{quiz:c3-incident-1}}

# What the compiler stops, and what it lets through {track=rust}

- HashMap::get returns Option<&V>: there is no null, and unwrap on None panics.
- An i32 goes up to ~2.1 billion. Past it, a debug build panics and a release build wraps around without warning. Sums go in i64.
- 7 / 2 between ints gives 3, and f64 gets 0.1 + 0.2 wrong. Money is a number of cents.
- A binding is immutable unless it is let mut.
- Removing inside a for over the same Vec does not compile: the loop holds a borrow. The way is retain.

## ideia.md

```md
# What the compiler stops, and what it lets through
- `map.get` returns `Option<&V>`: no `null`. You still choose what a missing key means. `unwrap` on `None` panics.
- `i32` goes up to 2,147,483,647. Past it, **debug** panics and **release** wraps around: in cents, about R$ 21 million.
- On purpose: `checked_add` (`None`), `saturating_add` (stops at the maximum), `wrapping_add` (wraps).
- `7 / 2` between ints gives 3, and `f64` gets `0.1 + 0.2` wrong. Money is an integer of cents.
- `let` without `mut` is immutable: `push` on it does not compile.
- Removing in a `for` over the same `Vec` does not compile: the loop holds a borrow. Use `retain`.
```

```notes
3 = "A debug build (`cargo run`) checks overflow; a `--release` build does not."
```

```panel
kind = "table"
title = "Error → cause → fix"
header = ["Error", "Cause", "Fix"]
rows = [
  ["`unwrap()` on `None`", "missing key unwrapped", "`get` + `unwrap_or`"],
  ["attempt to add with overflow", "`i32` overflowed in debug", "`i64` / `checked_add`"],
  ["E0502", "remove inside the `for`", "`retain`"],
]
```

## overflow.rs

```rust
use std::collections::HashMap;
use std::hint::black_box;
use std::panic::catch_unwind;

fn main() {
    let sale: i32 = black_box(1_100_000_000); // cents
    println!("wrapping_add:   {}", sale.wrapping_add(sale));
    println!("saturating_add: {}", sale.saturating_add(sale));
    println!("checked_add:    {:?}", sale.checked_add(sale));
    println!("i64:            {}", i64::from(sale) + i64::from(sale));
    let plain = catch_unwind(|| sale + sale);
    println!("sale + sale panics (debug): {}", plain.is_err());

    let mut stock = HashMap::new();
    stock.insert("A1", 5);
    println!("Z9: {:?}", stock.get("Z9"));
    println!("Z9 or 0: {}", stock.get("Z9").copied().unwrap_or(0));

    println!("7 / 2   = {}", 7 / 2);
    println!("7 / 2.0 = {}", f64::from(7) / 2.0);
    println!("0.1 + 0.2 = {}", 0.1 + 0.2);

    let mut orders = vec![("A", true), ("B", false), ("C", true)];
    orders.retain(|o| !o.1);
    println!("kept: {:?}", orders);
}
```

```output
wrapping_add:   -2094967296
saturating_add: 2147483647
checked_add:    None
i64:            2200000000
sale + sale panics (debug): true
Z9: None
Z9 or 0: 0
7 / 2   = 3
7 / 2.0 = 3.5
0.1 + 0.2 = 0.30000000000000004
kept: [("B", false)]
```

```notes
7 = "Past 2,147,483,647 it wraps through the negatives, now on purpose."
11 = "In debug, `sale + sale` panics; `catch_unwind` catches it so the program goes on."
20 = "`7 / 2.0` does not compile with an int: `f64::from` first."
```

## armadilha.rs

{{quiz:c3-trap-2}}

## incidente-relatorio.log

{{quiz:c3-incident-2}}

# No compiler: what Python lets through {track=python}

- Nothing checks types before the run: a type hint is documentation, nothing enforces it.
- int grows without overflowing; fixed-size integers (a database column, NumPy) don't.
- / gives a float and // floors: -7 // 2 is -4. Money is an int of cents or Decimal.
- get on a missing key gives None without a word; d[k] raises KeyError.
- Removing from a list while looping over it skips items, with no error. I build a new list.
- A default [] is created once, at def time, and every call shares it.

## ideia.md

```md
# No compiler: what Python lets through
- **Type hints are not checked** at run time.
- `int` never overflows; a database integer column does.
- `7 / 2` gives 3.5; `//` floors. `float` gets `0.1 + 0.2` wrong: money is an `int` of cents or `Decimal`.
- `d.get(k)` gives `None` when the key is missing; `d[k]` raises KeyError.
- Removing from a `list` inside its own `for` skips items silently. Build a new list.
- `def f(items=[])`: the `[]` is created **once** and shared by every call. Use `None` and create it inside.
```

```notes
2 = "Tools such as mypy or pyright check the hints before the run, outside the interpreter."
6 = "The loop walks by position: after a removal, the next item slides into a position already visited."
```

```panel
kind = "table"
title = "Problem → cause → fix"
header = ["Problem", "Cause", "Fix"]
rows = [
  ["KeyError", "missing key", "`get` with a default"],
  ["items left behind", "remove inside the `for`", "build a new list"],
  ["list that remembers calls", "default `[]`", "default `None`"],
]
```

## limits.py

```python
sale = 1_100_000_000  # cents
total = sale + sale
print(f"sum:     {total}")
print(f"2**64:   {2**64}")
print(f"7 / 2  = {7 / 2}")
print(f"7 // 2 = {7 // 2}")
print(f"-7 // 2 = {-7 // 2}")
print(f"0.1 + 0.2 = {0.1 + 0.2}")

stock = {"A1": 5}
print("get Z9:", stock.get("Z9"))

# removing while iterating: no error, one item escapes
orders = ["cancel", "cancel", "keep"]
for order in orders:
    if order == "cancel":
        orders.remove(order)
print("after the loop:", orders)
```

```output
sum:     2200000000
2**64:   18446744073709551616
7 / 2  = 3.5
7 // 2 = 3
-7 // 2 = -4
0.1 + 0.2 = 0.30000000000000004
get Z9: None
after the loop: ['cancel', 'keep']
```

```notes
4 = "No overflow: the int takes as many digits as it needs."
7 = "`//` rounds down, not toward zero."
17 = "The second \"cancel\" slid into position 0 and was never visited."
```

## armadilha.py

{{quiz:c3-trap-3}}

## incidente-relatorio.log

{{quiz:c3-incident-3}}

# What the compiler lets through {track=go}

- A fixed-size integer wraps around on overflow at run time, with no panic. int32 ends near 2.1 billion.
- A missing map key reads as the zero value; writing to a nil map panics.
- 7 / 2 between ints gives 3, and float64 variables get 0.1 + 0.2 wrong. Money is a number of cents.
- The loop variable of range is a copy: assigning to it changes nothing in the slice.
- Removing from a slice inside its own range compiles and skips items: use slices.DeleteFunc.

## ideia.md

```md
# What the compiler lets through
- Overflow of a variable is silent: it wraps. `int` has 64 bits on 64-bit machines, `int32` does not.
- `m[k]` of a missing key is the zero value; ask `v, ok := m[k]`.
- `7 / 2` gives 3; in `float64` variables, `0.1 + 0.2` is not 0.3: money is an integer of cents.
- `for _, x := range s`: `x` is a copy. Change `s[i]`.
- Removing inside the loop shifts items: `slices.DeleteFunc` does it in one pass.
- An ignored `error` compiles: check it.
```

```panel
kind = "table"
title = "Problem → cause → fix"
header = ["Problem", "Cause", "Fix"]
rows = [
  ["negative total", "`int32` wrapped", "`int64`"],
  ["panic on write", "`nil` map", "`make`"],
  ["item unchanged", "copy from `range`", "`s[i]`"],
]
```

## overflow.go

```go
package main

import (
	"fmt"
	"slices"
)

type order struct {
	id        string
	cancelled bool
}

func main() {
	var sale int32 = 1_100_000_000 // cents
	fmt.Println("int32:", sale+sale)
	fmt.Println("int64:", int64(sale)+int64(sale))

	stock := map[string]int{"A1": 5}
	qty, ok := stock["Z9"]
	fmt.Println("Z9:", qty, ok)

	a, b := 0.1, 0.2
	fmt.Println("7 / 2   =", 7/2)
	fmt.Println("7 / 2.0 =", 7/2.0)
	fmt.Println("0.1 + 0.2 =", a+b)

	orders := []order{{"A", true}, {"B", false}}
	for _, o := range orders {
		o.cancelled = false // changes only the copy
	}
	fmt.Println("after the loop:", orders)

	orders = slices.DeleteFunc(orders, func(o order) bool {
		return o.cancelled
	})
	fmt.Println("kept:", orders)
}
```

```output
int32: -2094967296
int64: 2200000000
Z9: 0 false
7 / 2   = 3
7 / 2.0 = 3.5
0.1 + 0.2 = 0.30000000000000004
after the loop: [{A true} {B false}]
kept: [{B false}]
```

```notes
15 = "The sum passes the int32 limit and comes out negative, with no warning."
24 = "`2.0` makes the constant division floating point."
29 = "Only the copy changes: the slice keeps `true`."
```

## armadilha.go

{{quiz:c3-trap-4}}

## incidente-relatorio.log

{{quiz:c3-incident-4}}

# What the types let through {track=js-ts}

- A missing Map key or array index gives undefined, and arithmetic on it gives NaN with no error.
- An array of numbers types every index as number, even past the end.
- A number is a double: integers are exact only up to 2^53. Past that, send ids as strings or use bigint.
- 7 / 2 gives 3.5; Math.trunc cuts it. Money is a number of cents.
- 0.1 + 0.2 is not 0.3.

## ideia.md

```md
# What the types let through
- `get` of a missing key gives `undefined`; `undefined + 1` is `NaN`, and nothing is thrown.
- The compiler types `sizes[0]` as `number`, even on an empty array.
- `value!` only silences the compiler: it checks nothing at run time.
- A `number` is exact for integers up to `Number.MAX_SAFE_INTEGER`; `bigint` (`2n`) goes past it.
- `/` never truncates: use `Math.trunc` or `Math.ceil`.
- `Number("")` is `0`, not an error.
```

```notes
4 = "`JSON.parse` turns a long integer into a `number` and may round it."
```

```panel
kind = "table"
title = "Problem → cause → fix"
header = ["Problem", "Cause", "Fix"]
rows = [
  ["`NaN` in a total", "`undefined` in the sum", "`?? 0`"],
  ["wrong id", "past 2^53", "send it as a string"],
  ["half a page", "`/` keeps the fraction", "`Math.ceil`"],
]
```

## limits.ts

```typescript
const stock = new Map([["A1", 5]]);
console.log("missing key:", stock.get("Z9"));

const sizes: number[] = [];
const size: number = sizes[0]; // the type says number
console.log("empty array:", size, "plus 1:", size + 1);

const big = Number.MAX_SAFE_INTEGER; // 2^53 - 1
console.log("last safe:", big);
console.log("plus 2:", big + 2);
console.log("as bigint:", BigInt(big) + 2n);

console.log("7 / 2 =", 7 / 2);
console.log("trunc =", Math.trunc(7 / 2));
console.log("0.1 + 0.2 =", 0.1 + 0.2);
```

```output
missing key: undefined
empty array: undefined plus 1: NaN
last safe: 9007199254740991
plus 2: 9007199254740992
as bigint: 9007199254740993n
7 / 2 = 3.5
trunc = 3
0.1 + 0.2 = 0.30000000000000004
```

```notes
5 = "The type says `number`; the value is `undefined`."
10 = "Past the safe limit, adding 2 gives the wrong neighbor."
14 = "`Math.trunc` drops the fraction."
```

## armadilha.ts

{{quiz:c3-trap-5}}

## incidente-relatorio.log

{{quiz:c3-incident-5}}

# What the compiler stops and what it doesn't {track=kotlin}

- A type without ? does not take null, and the compiler makes me handle a ?. With !! I switch that off, and a null throws NullPointerException.
- Int goes up to ~2.1 billion and wraps around without warning. Big sums go in Long, converted before the math, and Math.addExact fails instead of lying.
- 7 / 2 between Ints gives 3, and Double gets 0.1 + 0.2 wrong. Money is a Long of cents or BigDecimal.
- A List has no add. To change a copy, I call toMutableList().
- Removing inside a for over the same list breaks the loop, usually with ConcurrentModificationException. The safe way is removeAll { }.

## ideia.md

```md
# What the compiler stops and what it doesn't
- `String?` may be null; `String` may not. `!!` throws NullPointerException on null.
- `Int` goes up to 2,147,483,647 and wraps around without warning: in cents, about R$ 21 million.
- `7 / 2` between `Int` gives 3, and `Double` gets `0.1 + 0.2` wrong. Money is a `Long` of cents or `BigDecimal`.
- `listOf(...)` gives a `List`: there is no `add` on that type.
- Removing inside a `for` over the same list usually throws ConcurrentModificationException.
```

```notes
4 = "`0.1 + 0.2` gives 0.30000000000000004: `Double` stores in base 2."
```

```panel
kind = "table"
title = "Error → cause → fix"
header = ["Error", "Cause", "Fix"]
rows = [
  ["NullPointerException", "`!!` on a null", "`?:` or `?.`"],
  ["negative total", "`Int` overflowed", "`toLong()` / `Math.addExact`"],
  ["`add` does not compile", "the type is `List`", "`toMutableList()`"],
  ["ConcurrentModificationException", "remove inside `for`", "`removeAll { }`"],
]
```

## overflow.kt

```kotlin
fun main() {
    val sale = 1_100_000_000 // cents
    val total = sale + sale
    println("Int:  $total")
    val correct = sale.toLong() + sale
    println("Long: $correct")
    try {
        Math.addExact(sale, sale)
    } catch (e: ArithmeticException) {
        println("addExact: ${e.javaClass.simpleName}: ${e.message}")
    }
    println("7 / 2   = ${7 / 2}")
    println("7 / 2.0 = ${7 / 2.0}")
    println("0.1 + 0.2 = ${0.1 + 0.2}")
}
```

```output
Int:  -2094967296
Long: 2200000000
addExact: ArithmeticException: integer overflow
7 / 2   = 3
7 / 2.0 = 3.5
0.1 + 0.2 = 0.30000000000000004
```

```notes
3 = "Past 2,147,483,647, it wraps around through the negatives."
5 = "The conversion comes before the sum: the whole calculation runs in `Long`."
8 = "Blows up right away instead of storing a wrong number."
```

## armadilha.kt

{{quiz:c3-trap-6}}

## incidente-relatorio.log

{{quiz:c3-incident-6}}

# What the compiler lets through {track=c-cpp}

- Overflowing a signed `int` is undefined behavior: I add in `std::int64_t`, converting before the sum.
- Unsigned math wraps by definition: `0 - 1` becomes a huge number.
- `map[key]` creates the key with zero if it is missing; `contains` and `find` only look.
- `v[i]` does not check the index; `v.at(i)` throws `std::out_of_range`.
- `7 / 2` between `int`s gives 3, and `double` is off on `0.1 + 0.2`: money goes in integer cents.
- Changing the size of a `vector` can invalidate references and iterators; to delete by condition, `std::erase_if`.

## ideia.md

```md
# Before you trust the number
- `int` has 32 bits on common platforms: past 2,147,483,647 the behavior is undefined. Do not count on a wrap.
- `std::numeric_limits<int>::max()` gives the ceiling: you can check before adding.
- In `std::size_t` and `unsigned`, math is modulo 2^N: no error, just a wrong number.
- `-fsanitize=address,undefined` reports many of these errors while the tests run.
```

```panel
kind = "table"
title = "Symptom and fix"
header = ["Symptom", "Cause", "Fix"]
rows = [
  ["absurd total", "`int` overflowed", "`std::int64_t` before adding"],
  ["giant number", "unsigned below zero", "check before subtracting"],
  ["a key shows up by itself", "`map[key]`", "`contains` / `find`"],
  ["read outside the vector", "`v[i]` does not check", "`at(i)` or check the index"],
]
```

## overflow.cpp

```cpp
#include <cstddef>
#include <cstdint>
#include <limits>
#include <map>
#include <print>
#include <string>
#include <vector>

int main() {
    int sale = 1'100'000'000; // cents
    std::int64_t right = std::int64_t{sale} + sale;
    std::println("int64: {}", right);
    int room = std::numeric_limits<int>::max() - sale;
    std::println("sum fits in int: {}", sale <= room);

    std::size_t empty = 0;
    std::println("0 - 1 in size_t: {}", empty - 1);

    std::map<std::string, int> stock{{"A1", 5}};
    std::println("has Z9: {}", stock.contains("Z9"));
    std::println("[] Z9: {}", stock["Z9"]);
    std::println("keys now: {}", stock.size());

    std::println("7 / 2   = {}", 7 / 2);
    std::println("7 / 2.0 = {}", 7 / 2.0);
    std::println("0.1 + 0.2 = {}", 0.1 + 0.2);

    std::vector<int> orders{1, 2, 3, 4};
    std::erase_if(orders, [](int id) { return id % 2 == 0; });
    std::println("left: {} {}", orders.size(), orders.back());
}
```

```output
int64: 2200000000
sum fits in int: false
0 - 1 in size_t: 18446744073709551615
has Z9: false
[] Z9: 0
keys now: 2
7 / 2   = 3
7 / 2.0 = 3.5
0.1 + 0.2 = 0.30000000000000004
left: 2 3
```

```notes
11 = "Converts one side first: the sum is done in 64 bits."
21 = "`[]` has just created the key `Z9`."
```

## armadilha.cpp

{{quiz:c3-trap-7}}

## incidente-reajuste.log

{{quiz:c3-incident-7}}

# What the runtime lets through {track=php}

- An int that passes PHP_INT_MAX becomes a float, without an error, and loses precision.
- A missing key gives a warning and null, and the script goes on. ?? and isset state the default.
- / gives a float when the result is not exact; intdiv stays int. Money is int cents, with round before (int).
- Arrays are copied on write; a reference left over from a foreach keeps changing the last item: unset it.
- array_search returns the key or false, and key 0 is falsy: compare with ===.

## ideia.md

```md
# What the runtime lets through
- **Overflow:** past `PHP_INT_MAX` the int turns into a float.
- **Missing key:** warning and `null`. Use `$a[$k] ?? 0`.
- **Division:** `/` may give a float, and a float is refused where an `int` is declared (`strict_types`).
- **Float money:** `(int)` cuts the decimals, so `round` first.
- **Reference in foreach:** after `foreach ($a as &$x)`, `$x` still points at the last item.
- **array_search** returns the key, or `false`. Key `0` counts as false in an `if`.
```

```notes
4 = "`declare(strict_types=1)` makes PHP refuse a float for an `int` parameter with a `TypeError`."
```

```panel
kind = "table"
title = "Production surprise → cause → fix"
header = ["Surprise", "Cause", "Fix"]
rows = [
  ["a total off by a cent", "`(int)` of a float", "`round` first, or int cents"],
  ["a total with decimals", "`/` or an int past the limit", "`intdiv`, check the range"],
  ["the first item is ignored", "key 0 read as false", "`=== false`"],
  ["the last item is duplicated", "leftover reference", "`unset($x)`"],
]
```

## runtime.php

```php
<?php
declare(strict_types=1);

// past the largest int, the result becomes a float
$big = PHP_INT_MAX;
echo gettype($big + 1), "\n";

// intdiv stays int; / gives a float when it isn't exact
echo intdiv(7, 2), " and ", 7 / 2, "\n";

// money in float loses a cent; round before casting
echo (int) (0.57 * 100), " vs ",
    (int) round(0.57 * 100), "\n";

// an array is copied on the first write
$original = [10, 20];
$copy = $original;
$copy[] = 30;
echo count($original), " and ", count($copy), "\n";

// a by-reference variable outlives the loop: unset it
$prices = [100, 200];
foreach ($prices as &$price) {
    $price *= 2;
}
unset($price);
echo implode(' ', $prices), "\n";
```

```output
double
3 and 3.5
56 vs 57
2 and 3
200 400
```

```notes
5 = "On 64 bits, `PHP_INT_MAX` is about 9.2 × 10¹⁸."
12 = "0.57 * 100 is 56.99999999999999 in binary, and `(int)` cuts it to 56."
26 = "Without it, the variable would still be tied to the last item."
```

## armadilha.php

{{quiz:c3-trap-8}}

## incidente-relatorio.log

{{quiz:c3-incident-8}}

# Going deeper: what the interviewer digs into

- LinkedList only wins when inserting or removing through a ListIterator already parked at the position; reaching position i costs O(n).
- Even then it usually loses: scattered nodes fall out of the CPU cache, and each item is one more object for the garbage collector.
- ArrayList's add is amortized O(1): the array grows ~1.5× and copies become rare. Queue and stack: ArrayDeque.
- TreeMap and TreeSet are red-black trees: floorKey, ceilingKey, headMap and subMap answer range queries in O(log n). HashMap only does exact lookup.

## ideia.md

```md
# Where the Big O table lies
- By the table, `LinkedList` inserts in the middle in O(1). But reaching position i costs O(n).
- It only wins when inserting through the `ListIterator` already parked there.
- Even so it usually loses: each node is a jump in memory, outside the CPU (Central Processing Unit) cache.
- And each item is one more object for the GC (Garbage Collector) to collect.
- `ArrayList`'s `add` is amortized O(1): the array grows ~1.5× and copies become rare.
```

```notes
4 = "The technical name is pointer chasing: following pointer after pointer, each in a different place in memory."
```

```panel
kind = "table"
title = "What the Big O table doesn't show"
caption = "For a queue or a stack, `ArrayDeque`: O(1) at both ends, with the same contiguous memory."
header = ["", "ArrayList", "LinkedList"]
rows = [
  ["memory", "contiguous", "scattered nodes"],
  ["per item", "1 reference in the array", "1 node with value, next and previous"],
  ["read the next", "already came in the cache", "jump in memory"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## Ranges.java

```java
import java.util.*;

public class Ranges {
    public static void main(String[] args) {
        // minimum weight (kg) -> shipping price
        NavigableMap<Integer, Double> shipping =
            new TreeMap<>();
        shipping.put(0, 10.0);
        shipping.put(5, 18.0);
        shipping.put(10, 25.0);

        int bracket = shipping.floorKey(7);
        System.out.println("7 kg: bracket " + bracket
            + ", R$ " + shipping.get(bracket));
        System.out.println("next: "
            + shipping.ceilingKey(7));
        System.out.println("before 10: "
            + shipping.headMap(10));
        System.out.println("0 to 10: "
            + shipping.subMap(0, 10));
    }
}
```

```output
7 kg: bracket 5, R$ 18.0
next: 10
before 10: {0=10.0, 5=18.0}
0 to 10: {0=10.0, 5=18.0}
```

```notes
12 = "The largest key ≤ 7: the bracket that applies to 7 kg."
20 = "Includes the start and excludes the end."
```

```panel
kind = "table"
title = "Range questions, O(log n)"
caption = "`TreeMap` is a red-black tree, always sorted. `HashMap` only answers the exact key."
header = ["Method", "Question"]
rows = [
  ["`floorKey(x)`", "the largest key ≤ x"],
  ["`ceilingKey(x)`", "the smallest key ≥ x"],
  ["`headMap(x)`", "everything before x"],
  ["`subMap(a, b)`", "from a (inclusive) to b (exclusive)"],
]
```

# Deeper: Vec, VecDeque and the sorted map {track=rust}

- A LinkedList is rarely the answer: it has no index, reaching item i costs O(n), and its nodes are scattered in memory. The queue is VecDeque; the list is Vec.
- Vec::push is amortized O(1): when the capacity runs out it grows geometrically (here, it doubles), and the copies become rare.
- BTreeMap is a sorted map: range answers "the largest key up to x" in O(log n). HashMap only does exact lookup.
- binary_search works on a sorted slice and returns Ok(index) or Err(the place where it would go).
- Moving a Vec hands over three words; clone copies every item.

## ideia.md

```md
# Where the Big O table lies
- By the table, a linked list inserts in the middle in O(1). But reaching position i costs O(n).
- The `std` `LinkedList` does not even offer it: the cursors that insert in the middle are still unstable.
- Besides, each node is a jump in memory, outside the CPU (Central Processing Unit) cache.
- `Vec::push` is amortized O(1): the capacity doubles and copies become rare. `Vec::insert(0, x)` shifts every item: for a queue, `VecDeque`.
- A move of a `Vec` hands over pointer, capacity and length. `clone` copies every item.
```

```notes
4 = "The technical name is pointer chasing: following pointer after pointer, each in a different place in memory."
5 = "The doubling is how this toolchain behaves, not a promise: see the example."
```

```panel
kind = "table"
title = "What the Big O table doesn't show"
caption = "For a queue, `VecDeque`: O(1) at both ends, with contiguous memory."
header = ["", "Vec", "VecDeque", "LinkedList"]
rows = [
  ["memory", "contiguous", "contiguous ring", "scattered nodes"],
  ["item i", "O(1)", "O(1)", "no index: walk O(n)"],
  ["push at the front", "O(n)", "O(1) amortized", "O(1)"],
]
```

## armadilha.rs

{{quiz:c4-trap-2}}

## ranges.rs

```rust
use std::collections::BTreeMap;

fn main() {
    // minimum weight (kg) -> shipping price
    let mut shipping = BTreeMap::new();
    shipping.insert(0, 10.0);
    shipping.insert(5, 18.0);
    shipping.insert(10, 25.0);

    let (bracket, price) = shipping.range(..=7).next_back().unwrap();
    println!("7 kg: bracket {bracket}, R$ {price}");
    println!("next: {:?}", shipping.range(7..).next().map(|e| e.0));
    println!("before 10: {:?}", shipping.range(..10));
    println!("0 to 10: {:?}", shipping.range(0..10));

    // push is amortized O(1): the capacity jumps, it does not creep
    let mut v = Vec::new();
    let mut jumps = Vec::new();
    for i in 0..40 {
        v.push(i);
        if jumps.last() != Some(&v.capacity()) {
            jumps.push(v.capacity());
        }
    }
    println!("capacity jumps: {jumps:?}");
}
```

```output
7 kg: bracket 5, R$ 18
next: Some(10)
before 10: [(0, 10.0), (5, 18.0)]
0 to 10: [(0, 10.0), (5, 18.0)]
capacity jumps: [4, 8, 16, 32, 64]
```

```notes
10 = "The largest key up to 7: the bracket that applies to 7 kg."
14 = "Includes the start and excludes the end."
25 = "Few jumps in 40 pushes: each copies everything, and the pushes after it are free."
```

```panel
kind = "table"
title = "Range questions, O(log n)"
caption = "`BTreeMap` is always sorted. `HashMap` only answers the exact key."
header = ["Call", "Question"]
rows = [
  ["`range(..=x).next_back()`", "the largest key ≤ x"],
  ["`range(x..).next()`", "the smallest key ≥ x"],
  ["`range(..x)`", "everything before x"],
  ["`range(a..b)`", "from a (inclusive) to b (exclusive)"],
]
```

# Deeper: list, deque and bisect {track=python}

- A list is an array of references: reading position i is O(1), but insert(0, x) and pop(0) shift everyone, O(n).
- deque works at both ends in O(1), but reaching the middle by index costs O(n): it is a queue, not a list.
- append is amortized O(1): the list grows in proportion to its size, so moves become rare.
- On a sorted list, bisect finds a position in O(log n). bisect_left stops before equal items, bisect_right after them.
- insort keeps the list sorted but still shifts items: O(n). A dict only does exact lookup.

## ideia.md

```md
# Where the Big O table lies
- By the table, a linked list inserts in the middle in O(1). But reaching position i costs O(n).
- The standard library has no plain linked list: `deque` links **blocks** of items.
- `deque`: O(1) at both ends; an index near the middle walks the blocks, O(n).
- `list`: contiguous references, good for the CPU (Central Processing Unit) cache.
- `list.insert(0, x)` and `pop(0)` shift everyone.
- `bisect.bisect_left(a, x)`: the first position with `a[i] >= x`. `bisect_right`: after the equal ones.
- `bisect.insort(a, x)` inserts and keeps the order: O(log n) to find, O(n) to shift.
```

```notes
4 = "Blocks of 64 items in CPython: an implementation detail."
7 = "The list must already be sorted, as in any binary search."
```

```panel
kind = "table"
title = "What the Big O table doesn't show"
caption = "For a queue, `deque`; to read by position, `list`."
header = ["", "list", "deque"]
rows = [
  ["memory", "one block of references", "linked blocks"],
  ["read position i", "O(1)", "O(n) near the middle"],
  ["insert or remove at the front", "O(n)", "O(1)"],
  ["insert or remove at the end", "amortized O(1)", "O(1)"],
]
```

## armadilha.py

{{quiz:c4-trap-3}}

## ranges.py

```python
import bisect

# minimum weight (kg) -> shipping price
limits = [0, 5, 10]
prices = [10.0, 18.0, 25.0]

i = bisect.bisect_right(limits, 7) - 1
print(f"7 kg: bracket {limits[i]}, R$ {prices[i]}")
print("next:", limits[bisect.bisect_left(limits, 7)])
print("before 10:", limits[: bisect.bisect_left(limits, 10)])
print("0 to 10:", limits[bisect.bisect_left(limits, 0) : bisect.bisect_left(limits, 10)])

# insort keeps the list sorted, but it still shifts the items after the spot
bisect.insort(limits, 8)
print("after insort:", limits)
```

```output
7 kg: bracket 5, R$ 18.0
next: 10
before 10: [0, 5]
0 to 10: [0, 5]
after insort: [0, 5, 8, 10]
```

```notes
7 = "The last limit ≤ 7: `bisect_right`, then one step back."
11 = "Includes the start and excludes the end, like every slice."
14 = "Finding the spot is O(log n); shifting the rest is O(n)."
```

```panel
kind = "table"
title = "Range questions on a sorted list"
header = ["Call", "Question"]
rows = [
  ["`bisect_right(a, x) - 1`", "the position of the last item ≤ x"],
  ["`bisect_left(a, x)`", "the position of the first item ≥ x"],
  ["`a[:bisect_left(a, x)]`", "everything before x"],
  ["`insort(a, x)`", "insert x in order"],
]
```

# Deeper: slices, lists and sorted search {track=go}

- container/list is rarely the answer: it has no index, reaching item i costs O(n), and its nodes are scattered in memory.
- append is amortized O(1): the capacity grows in proportion to the size, so moves become rare.
- On a sorted slice, slices.BinarySearch answers "where would x go" in O(log n).
- slices.Insert keeps it sorted but shifts items: O(n). A map only does exact lookup.
- Assigning a slice copies pointer, length and capacity; slices.Clone copies the items.

## ideia.md

```md
# Where the Big O table lies
- By the table, a linked list inserts in the middle in O(1). But reaching position i costs O(n).
- `container/list` allocates a node per item, far apart: bad for the CPU (Central Processing Unit) cache.
- `append` is amortized O(1); inserting at position 0 shifts every item.
- `slices.BinarySearch(s, x)` returns the index of the first item `>= x` and whether it is `x`.
- `b := a` shares the array; `slices.Clone` gives an independent one.
```

```panel
kind = "table"
title = "What the Big O table doesn't show"
header = ["", "slice", "container/list"]
rows = [
  ["memory", "one contiguous array", "scattered nodes"],
  ["item i", "O(1)", "walk, O(n)"],
  ["insert at the front", "O(n)", "O(1)"],
]
```

## armadilha.go

{{quiz:c4-trap-4}}

## ranges.go

```go
package main

import (
	"fmt"
	"slices"
)

func main() {
	// minimum weight (kg) of each bracket, always sorted
	weights := []int{0, 5, 10}
	prices := []float64{10, 18, 25}

	i, found := slices.BinarySearch(weights, 7)
	fmt.Println("7 kg:", i, found)
	// not found: the bracket is the one just before i
	fmt.Printf("bracket %d, R$ %.0f\n", weights[i-1], prices[i-1])
	fmt.Println("next:", weights[i])

	end, _ := slices.BinarySearch(weights, 10)
	fmt.Println("before 10:", weights[:end])
}
```

```output
7 kg: 2 false
bracket 5, R$ 18
next: 10
before 10: [0 5]
```

```notes
13 = "7 is not there: the index is where it would go, right after the bracket that applies."
19 = "Searching 10 gives the start of its bracket; the slice stops before it."
```

```panel
kind = "table"
title = "Questions on a sorted slice"
header = ["Expression", "Question"]
rows = [
  ["`i, ok := slices.BinarySearch(s, x)`", "first item `>= x`"],
  ["`s[:i]`", "everything before x"],
  ["`s[i-1]`", "the last item `< x`, if `i > 0`"],
]
```

# Deeper: what arrays cost in V8 {track=js-ts}

- An array is a compact block while it has no holes; V8 changes its layout when it does.
- unshift, shift and splice at the front move the items: O(n) each.
- There is no sorted map: I keep a sorted array and search it by halves.
- A Map keeps insertion order; a plain object lists integer-like keys first.
- push is amortized O(1): the engine reserves room ahead.

## ideia.md

```md
# Deeper: what arrays cost in V8
- V8 keeps an array without holes in a compact layout.
- `delete a[i]` leaves a hole: the length stays and reading it gives `undefined`.
- Writing far past the end switches the array to a slower, hash-like layout.
- `unshift` and `splice` at the front move every later item: O(n).
- No sorted map: search a sorted array by halves, with `>>> 1` for the middle.
- `push` is amortized O(1).
```

```notes
3 = "These layouts are V8 implementation details, not a promise of the language."
```

```panel
kind = "table"
title = "What the Big O table doesn't show"
header = ["Operation", "Cost"]
rows = [
  ["`push` / `pop`", "amortized O(1)"],
  ["`unshift` / `splice` at the front", "O(n)"],
  ["`includes`", "O(n)"],
  ["binary search, sorted", "O(log n)"],
]
```

## armadilha.ts

{{quiz:c4-trap-5}}

## ranges.ts

```typescript
// minimum weight (kg) -> shipping price, sorted by weight
const limits = [0, 5, 10];
const prices = [10, 18, 25];

// position of the first limit greater than x
function upperBound(sorted: number[], x: number) {
  let low = 0;
  let high = sorted.length;
  while (low < high) {
    const mid = (low + high) >>> 1;
    if (sorted[mid] <= x) low = mid + 1;
    else high = mid;
  }
  return low;
}

const i = upperBound(limits, 7) - 1;
console.log(`7 kg: bracket ${limits[i]}, R$ ${prices[i]}`);
console.log("next:", limits[i + 1]);

// splice keeps the order, but it moves the items after the spot
limits.splice(upperBound(limits, 8), 0, 8);
console.log("after splice:", limits.join(" "));

// an object lists integer-like keys first; a Map keeps insertion order
const entries: [string, number][] = [["b", 1], ["10", 2], ["2", 3]];
console.log("object:", Object.keys(Object.fromEntries(entries)).join(" "));
console.log("Map:", [...new Map(entries).keys()].join(" "));
```

```output
7 kg: bracket 5, R$ 18
next: 10
after splice: 0 5 8 10
object: 2 10 b
Map: b 10 2
```

```notes
10 = "`>>> 1` halves and drops the fraction."
22 = "Finding the spot is O(log n); moving the rest is O(n)."
27 = "Keys that look like integers come first, in numeric order."
```

```panel
kind = "table"
title = "Range questions on a sorted array"
header = ["Call", "Question"]
rows = [
  ["`upperBound(a, x) - 1`", "the position of the last item ≤ x"],
  ["`upperBound(a, x)`", "the position of the first item > x"],
  ["`splice(i, 0, x)`", "insert x in order"],
]
```

# Deeper: lists, deques and the sorted map {track=kotlin}

- java.util.LinkedList only wins when inserting through an iterator already parked at the position; reaching position i costs O(n).
- Even then it usually loses: scattered nodes fall out of the CPU cache, and each item is one more object for the garbage collector.
- add at the end of an ArrayList is amortized O(1), and add(0, x) shifts everything. Kotlin's ArrayDeque is O(1) at both ends.
- sortedMapOf returns a SortedMap: it has headMap and subMap, but no floorKey. For floorKey and ceilingKey I declare a TreeMap.

## ideia.md

```md
# Where the Big O table lies
- By the table, `LinkedList` inserts in the middle in O(1). But reaching position i costs O(n).
- It only wins when inserting through the `ListIterator` already parked there.
- Even so it usually loses: each node is a jump in memory, outside the CPU (Central Processing Unit) cache.
- And each item is one more object for the GC (Garbage Collector) to collect.
- `ArrayList`'s `add` is amortized O(1): the array grows ~1.5× and copies become rare.
```

```notes
4 = "The technical name is pointer chasing: following pointer after pointer, each in a different place in memory."
```

```panel
kind = "table"
title = "What the Big O table doesn't show"
caption = "For a queue or a stack, `ArrayDeque`: O(1) at both ends, on a circular array."
header = ["", "ArrayList", "LinkedList"]
rows = [
  ["memory", "contiguous", "scattered nodes"],
  ["per item", "1 reference in the array", "1 node with value, next and previous"],
  ["read the next", "already came in the cache", "jump in memory"],
]
```

## armadilha.kt

{{quiz:c4-trap-6}}

## ranges.kt

```kotlin
import java.util.TreeMap

fun main() {
    // minimum weight (kg) -> shipping price
    val shipping = TreeMap<Int, Double>()
    shipping[0] = 10.0
    shipping[5] = 18.0
    shipping[10] = 25.0

    val bracket = shipping.floorKey(7)
    println("7 kg: bracket $bracket, R$ ${shipping[bracket]}")
    println("next: ${shipping.ceilingKey(7)}")
    println("before 10: ${shipping.headMap(10)}")
    println("0 to 10: ${shipping.subMap(0, 10)}")
}
```

```output
7 kg: bracket 5, R$ 18.0
next: 10
before 10: {0=10.0, 5=18.0}
0 to 10: {0=10.0, 5=18.0}
```

```notes
10 = "The largest key ≤ 7: the bracket that applies to 7 kg."
14 = "Includes the start and excludes the end."
```

```panel
kind = "table"
title = "Range questions, O(log n)"
caption = "`TreeMap` is a red-black tree, always sorted. `HashMap` only answers the exact key."
header = ["Method", "Question"]
rows = [
  ["`floorKey(x)`", "the largest key ≤ x"],
  ["`ceilingKey(x)`", "the smallest key ≥ x"],
  ["`headMap(x)`", "everything before x"],
  ["`subMap(a, b)`", "from a (inclusive) to b (exclusive)"],
]
```

# Where the Big O table lies {track=c-cpp}

- `std::list` inserts in O(1) only with the iterator already there; getting to position i costs O(n), and there is no `operator[]`.
- Even so, it usually loses: each node is a separate allocation, and the cache suffers.
- `vector::push_back` is amortized O(1): capacity grows in proportion.
- Inserting at the front of a `vector` shifts everything; for a queue, `std::deque`.
- `std::map` is a balanced, sorted tree: `lower_bound` and `upper_bound` answer ranges in O(log n); `unordered_map` only finds the exact key.

## ideia.md

```md
# What the table does not say
- O(1) "to insert into a list" leaves out the walk to the spot.
- A `vector` is one block; a `std::list`, scattered nodes.
- `std::deque` keeps the items in several blocks and an index of them.
- A range ("what is the price for 7 kg?") needs a sorted structure: `std::map`.
- If `upper_bound` returns `begin()`, there is no key less than or equal: check before stepping back.
```

```panel
kind = "table"
title = "Three sequences"
header = ["", "`vector`", "`deque`", "`list`"]
rows = [
  ["memory", "contiguous", "blocks", "loose nodes"],
  ["item i", "O(1)", "O(1)", "O(n), walking"],
  ["insert at front", "O(n)", "O(1)", "O(1)"],
]
```

## armadilha.cpp

{{quiz:c4-trap-7}}

## ranges.cpp

```cpp
#include <iterator>
#include <map>
#include <print>
#include <vector>

int main() {
    // minimum weight (kg) -> shipping price
    std::map<int, int> fee{{0, 10}, {5, 18}, {10, 25}};

    auto it = std::prev(fee.upper_bound(7));
    std::println("7 kg: band {}, R$ {}", it->first, it->second);
    std::println("next: {}", fee.lower_bound(7)->first);
    for (auto i = fee.begin(); i != fee.lower_bound(10); ++i) {
        std::println("before 10: {} -> {}", i->first, i->second);
    }

    // push_back is amortized O(1): capacity moves in jumps
    std::vector<int> v;
    std::vector<std::size_t> jumps;
    for (int i = 0; i < 40; ++i) {
        v.push_back(i);
        if (jumps.empty() || jumps.back() != v.capacity()) {
            jumps.push_back(v.capacity());
        }
    }
    std::println("capacities: {}", jumps);
}
```

```output
7 kg: band 5, R$ 18
next: 10
before 10: 0 -> 10
before 10: 5 -> 18
capacities: [1, 2, 4, 8, 16, 32, 64]
```

```notes
10 = "First key greater than 7; one step back is its band."
21 = "Capacity changes on only a few of these 40."
```

```panel
kind = "table"
title = "Range questions on a map"
header = ["I want", "How"]
rows = [
  ["largest key ≤ x", "`upper_bound(x)` and one step back"],
  ["smallest key ≥ x", "`lower_bound(x)`"],
  ["smallest key > x", "`upper_bound(x)`"],
]
```

# Going deeper: what the interviewer digs into {track=php}

- SplDoublyLinkedList only wins when I work at the ends; reaching position i costs O(i).
- Even in the middle it usually loses: scattered nodes fall out of the CPU cache, and each item costs an extra node.
- Appending with [] is amortized O(1): the array doubles, and copies become rare.
- PHP has no sorted map in its core: I keep keys in order with ksort and search them; a binary search answers a range in O(log n).

## ideia.md

```md
# Where the Big O table lies
- By the table, a linked list inserts in the middle in O(1). But reaching position i costs O(n).
- The array stores a packed list side by side: reading the next item is already in the cache.
- Each node of a linked list is a jump in memory, outside the CPU (Central Processing Unit) cache.
- `array_merge` builds a **new** array with all the items each time.
- Sorted data with a range question: `ksort`, then binary search.
```

```notes
4 = "The technical name is pointer chasing: following pointer after pointer, each somewhere else in memory."
```

```panel
kind = "table"
title = "What the Big O table doesn't show"
caption = "For a queue or a stack, SplQueue or array_pop: O(1) at the ends."
header = ["", "array (list)", "SplDoublyLinkedList"]
rows = [
  ["memory", "contiguous", "scattered nodes"],
  ["per item", "the value", "a node with value and two arrows"],
  ["read the next", "already in the cache", "jump in memory"],
]
```

## armadilha.php

{{quiz:c4-trap-8}}

## ranges.php

```php
<?php
declare(strict_types=1);

// the largest key <= x, by binary search on the sorted keys
/** @param list<int> $keys */
function floorKey(array $keys, int $x): ?int
{
    $lo = 0;
    $hi = count($keys) - 1;
    $found = null;
    while ($lo <= $hi) {
        $mid = $lo + intdiv($hi - $lo, 2);
        if ($keys[$mid] <= $x) {
            $found = $keys[$mid];
            $lo = $mid + 1;
        } else {
            $hi = $mid - 1;
        }
    }
    return $found;
}

// minimum weight (kg) -> shipping price
/** @var array<int, int> $shipping */
$shipping = [10 => 25, 0 => 10, 5 => 18];
ksort($shipping); // order by key
$mins = array_keys($shipping);

$bracket = floorKey($mins, 7) ?? 0;
echo "7 kg: bracket $bracket, price $shipping[$bracket]\n";

$below = array_filter($mins, fn($kg) => $kg < 10);
echo "below 10: ", implode(' ', $below), "\n";
echo "last below 10: ", end($below), "\n";
```

```output
7 kg: bracket 5, price 18
below 10: 0 5
last below 10: 5
```

```notes
10 = "Remembers the best candidate so far."
26 = "Sorts by key; `sort` would throw the keys away."
32 = "`array_filter` looks at every item, O(n); the search above is O(log n). `end` returns the last value."
```

```panel
kind = "table"
title = "Range questions on sorted keys"
caption = "Binary search is O(log n); filtering is O(n)."
header = ["Question", "How"]
rows = [
  ["the largest key ≤ x", "binary search, keep the candidate"],
  ["the smallest key ≥ x", "binary search, the other side"],
  ["everything before x", "`array_filter` or `array_slice`"],
]
```
