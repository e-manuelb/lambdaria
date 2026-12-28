+++
title = "Arrays and linked lists"
npc = "Master Gaveteiro"
hello = [
  "Every drawer on this floor has a number. I know where each one is.",
  "Some keep everything side by side. Others scatter it and leave arrows. Both have a price.",
]
after = "Reading is for the array. Inserting without pushing anyone is for the arrows. Choose well."

[techniques.adjacent-slots]
name = "Adjacent slots"
desc = "An array reads any position in O(1), but inserting at the start shifts every item: O(n)."

[techniques.follow-pointers]
name = "Follow the arrows"
desc = "In a linked list, going to position i costs i hops; walk it by following the arrow, not by reading by index."

[techniques.tortoise-and-hare]
name = "Tortoise and hare"
desc = "One pointer moves 1 node, the other moves 2: finds the middle and detects a cycle with no extra memory."
+++

# Side by side or with arrows

- In an array, item i sits at base + i × item size: a single calculation, so reading any position is O(1).
- In a linked list each node only knows the next one: reaching position i costs i hops, O(n).
- Adding at the start: the array shifts everyone, O(n); the list changes one arrow, O(1). But only with the node in hand.
- Binary search needs to jump straight to the middle, so it only works well on an array.

## ideia.md

```md
# Side by side or with arrows
- **Array**: items in adjacent slots, all the same size.
- Item i sits at `address = base + i × size`: one calculation, **O(1)** to read any position.
- **Linked list**: each **node** holds the item and an arrow, the address of the next one.
- To reach position i, I follow i arrows: **O(n)**.
- Adding at the start: the array shifts everyone, O(n). The list changes one arrow, O(1).
```

```notes
3 = "All items are the same size; that's why an array has a single type."
5 = "In Java, the linked list is `LinkedList`: each `get(i)` starts from one end and follows the arrows up to i."
6 = "O(1) to insert only holds with the node in hand; finding the spot still costs the hops."
```

```panel
kind = "table"
title = "What each task costs"
caption = "In the middle, the list is O(n) too: getting there costs hops."
header = ["Task", "Array", "List"]
rows = [
  ["read position i", "O(1)", "O(n)"],
  ["insert at the start", "O(n)", "O(1)"],
  ["insert in the middle", "O(n)", "O(n)"],
  ["insert at the end", "O(1) if there's room", "O(1) with a tail pointer"],
  ["binary search", "O(log n)", "doesn't work"],
]
```

## Slots.java

```java
public class Slots {
    static class Node {
        String item; Node next;
        Node(String item, Node next) {
            this.item = item; this.next = next;
        }
    }

    public static void main(String[] args) {
        // array: inserting at the start shifts everyone
        String[] arr = {"coffee", "bread", "eggs", null};
        int shifts = 0;
        for (int i = 2; i >= 0; i--) {
            arr[i + 1] = arr[i];
            shifts++;
        }
        arr[0] = "milk";
        System.out.println("array: " + shifts
            + " shifts, arr[2] = " + arr[2]);

        // list: inserting at the start changes 1 arrow
        Node head = new Node("coffee",
            new Node("bread", new Node("eggs", null)));
        head = new Node("milk", head);

        // read position 2: follow the arrows
        Node current = head;
        int hops = 0;
        for (int i = 0; i < 2; i++) {
            current = current.next;
            hops++;
        }
        System.out.println("list: 1 arrow, "
            + hops + " hops to " + current.item);
    }
}
```

```output
array: 3 shifts, arr[2] = bread
list: 1 arrow, 2 hops to bread
```

```notes
13 = "Back to front, or an item overwrites its neighbor."
24 = "The new node points to the old first one: nobody moves."
```

```rust name=slots.rs
struct Node {
    item: &'static str,
    next: Option<Box<Node>>,
}

fn node(item: &'static str, next: Option<Box<Node>>) -> Option<Box<Node>> {
    Some(Box::new(Node { item, next }))
}

fn main() {
    // array: inserting at the start shifts everyone
    let mut arr = ["coffee", "bread", "eggs", ""];
    let mut shifts = 0;
    for i in (0..3).rev() {
        arr[i + 1] = arr[i];
        shifts += 1;
    }
    arr[0] = "milk";
    println!("array: {shifts} shifts, arr[2] = {}", arr[2]);

    // list: inserting at the start changes 1 arrow
    let old = node("coffee", node("bread", node("eggs", None)));
    let head = node("milk", old);

    // read position 2: follow the arrows
    let mut current = head.as_ref().unwrap();
    let mut hops = 0;
    for _ in 0..2 {
        current = current.next.as_ref().unwrap();
        hops += 1;
    }
    println!("list: 1 arrow, {hops} hops to {}", current.item);
}
```

```output
array: 3 shifts, arr[2] = bread
list: 1 arrow, 2 hops to bread
```

```notes
14 = "Back to front, or an item overwrites its neighbor."
23 = "The new node points to the old first one: nobody moves."
```

```python name=slots.py
from dataclasses import dataclass


@dataclass(slots=True)
class Node:
    item: str
    next: "Node | None" = None


# array: inserting at the start shifts everyone
arr = ["coffee", "bread", "eggs", None]
shifts = 0
for i in (2, 1, 0):
    arr[i + 1] = arr[i]
    shifts += 1
arr[0] = "milk"
print(f"array: {shifts} shifts, arr[2] = {arr[2]}")

# list: inserting at the start changes 1 arrow
head = Node("coffee", Node("bread", Node("eggs")))
head = Node("milk", head)

# read position 2: follow the arrows
current = head
hops = 0
for _ in range(2):
    current = current.next
    hops += 1
print(f"list: 1 arrow, {hops} hops to {current.item}")
```

```output
array: 3 shifts, arr[2] = bread
list: 1 arrow, 2 hops to bread
```

```notes
13 = "Back to front, or an item overwrites its neighbor."
21 = "The new node points to the old first one: nobody moves."
```

```go name=slots.go
package main

import "fmt"

type node struct {
	item string
	next *node
}

func main() {
	// array: inserting at the start shifts everyone
	arr := [4]string{"coffee", "bread", "eggs"}
	shifts := 0
	for i := 2; i >= 0; i-- {
		arr[i+1] = arr[i]
		shifts++
	}
	arr[0] = "milk"
	fmt.Printf("array: %d shifts, arr[2] = %s\n", shifts, arr[2])

	// list: inserting at the start changes 1 arrow
	head := &node{"coffee", &node{"bread", &node{"eggs", nil}}}
	head = &node{"milk", head}

	// reading position 2: follow the arrows
	current := head
	hops := 0
	for range 2 {
		current = current.next
		hops++
	}
	fmt.Printf("list: 1 arrow, %d hops to %s\n", hops, current.item)
}
```

```output
array: 3 shifts, arr[2] = bread
list: 1 arrow, 2 hops to bread
```

```notes
15 = "Each item moves one position to open room at the start."
23 = "The new node points to the old first one: nobody moves."
```

```typescript name=slots.ts
type ListNode = { item: string; next: ListNode | null };

// array: inserting at the start shifts everyone
const arr = ["coffee", "bread", "eggs", ""];
let shifts = 0;
for (let i = 2; i >= 0; i--) {
  arr[i + 1] = arr[i]!;
  shifts++;
}
arr[0] = "milk";
console.log(`array: ${shifts} shifts, arr[2] = ${arr[2]}`);

// list: inserting at the start changes 1 arrow
let head: ListNode = {
  item: "coffee",
  next: { item: "bread", next: { item: "eggs", next: null } },
};
head = { item: "milk", next: head };

// read position 2: follow the arrows
let current = head;
let hops = 0;
for (let i = 0; i < 2; i++) {
  current = current.next!;
  hops++;
}
console.log(`list: 1 arrow, ${hops} hops to ${current.item}`);
```

```output
array: 3 shifts, arr[2] = bread
list: 1 arrow, 2 hops to bread
```

```notes
7 = "Back to front, or an item overwrites its neighbor."
18 = "The new node points to the old first one: nobody moves."
```

```kotlin name=slots.kt
class Node(val item: String, var next: Node?)

fun main() {
    // array: inserting at the start shifts everyone
    val arr = arrayOf<String?>("coffee", "bread", "eggs", null)
    var shifts = 0
    for (i in 2 downTo 0) {
        arr[i + 1] = arr[i]
        shifts++
    }
    arr[0] = "milk"
    println("array: $shifts shifts, " +
        "arr[2] = ${arr[2]}")

    // list: inserting at the start changes 1 arrow
    var head = Node("coffee",
        Node("bread", Node("eggs", null)))
    head = Node("milk", head)

    // read position 2: follow the arrows
    var current = head
    var hops = 0
    repeat(2) {
        current = current.next!!
        hops++
    }
    println("list: 1 arrow, $hops hops to ${current.item}")
}
```

```output
array: 3 shifts, arr[2] = bread
list: 1 arrow, 2 hops to bread
```

```notes
7 = "Back to front, or an item overwrites its neighbor."
18 = "The new node points to the old first one: nobody moves."
```

```cpp name=slots.cpp
#include <array>
#include <print>
#include <string>

struct Node {
    std::string item;
    Node* next;
};

int main() {
    // array: inserting at the start shifts everyone
    std::array<std::string, 4> arr{"coffee", "bread", "eggs", ""};
    int shifts = 0;
    for (int i = 2; i >= 0; --i) {
        arr[i + 1] = arr[i];
        ++shifts;
    }
    arr[0] = "milk";
    std::println("array: {} shifts, arr[2] = {}", shifts, arr[2]);

    // list: inserting at the start changes 1 arrow
    Node n_eggs{"eggs", nullptr};
    Node n_bread{"bread", &n_eggs};
    Node n_coffee{"coffee", &n_bread};
    Node head{"milk", &n_coffee};

    // read position 2: follow the arrows
    const Node* current = &head;
    int hops = 0;
    for (int i = 0; i < 2; ++i) {
        current = current->next;
        ++hops;
    }
    std::println("list: 1 arrow, {} hops to {}", hops, current->item);
}
```

```output
array: 3 shifts, arr[2] = bread
list: 1 arrow, 2 hops to bread
```

```notes
14 = "Back to front, or an item overwrites its neighbor."
25 = "The new node points to the old first one: nobody moves."
```

```php name=slots.php
<?php
declare(strict_types=1);

class Node
{
    public function __construct(
        public string $item,
        public ?Node $next = null,
    ) {}
}

// array: inserting at the start shifts everyone
$arr = ['coffee', 'bread', 'eggs', null];
$shifts = 0;
for ($i = 2; $i >= 0; $i--) {
    $arr[$i + 1] = $arr[$i];
    $shifts++;
}
$arr[0] = 'milk';
echo "array: $shifts shifts, arr[2] = $arr[2]\n";

// list: inserting at the start changes 1 arrow
$head = new Node('coffee',
    new Node('bread', new Node('eggs')));
$head = new Node('milk', $head);

// read position 2: follow the arrows
$current = $head;
$hops = 0;
for ($i = 0; $i < 2; $i++) {
    $current = $current?->next;
    $hops++;
}
echo "list: 1 arrow, $hops hops to {$current?->item}\n";
```

```output
array: 3 shifts, arr[2] = bread
list: 1 arrow, 2 hops to bread
```

```notes
15 = "Back to front, or an item overwrites its neighbor. `array_unshift` also has to move everyone: O(n)."
25 = "The new node points to the old first one: nobody moves. PHP ships a ready linked list, `SplDoublyLinkedList`."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Inside the ArrayList

- A full ArrayList grows ~1.5 times and copies everything; since growth is geometric, add at the end is amortized O(1).
- Growing by 10 at a time would make it O(n) per add; if you know the size, new ArrayList<>(n) avoids the copies.
- remove(0) on an ArrayList shifts everyone: a queue on it becomes O(n²). Queue and stack in Java is ArrayDeque, O(1) at both ends.
- Day to day, ArrayList or ArrayDeque: with Big O tied, the array wins on the cache.

## ideia.md

```md
# Inside the ArrayList
- An **array** and two numbers: size (items) and capacity (slots).
- Full? An array **~1.5×** bigger and a copy of everything: O(n), rarer each time.
- Spread over the adds: **amortized O(1)**.
- Know how many items are coming? `new ArrayList<>(n)` and no copies at all.
- `add(0, x)` and `remove(0)` shift everyone: a queue on an ArrayList becomes O(n²).
- **ArrayDeque**: a round table. Head and tail move, nobody gets up. O(1) at both ends.
```

```notes
7 = "The CPU (Central Processing Unit) fetches 64 bytes at a time: the array uses the whole block, the list jumps to a new address at every node."
```

```panel
kind = "flow"
title = "ArrayDeque: the array that wraps around"
caption = "Nobody gets shifted: only the two indexes move."
steps = [
  "`addLast(x)`",
  "`pollFirst()`",
  "went past the end of the array",
  "full",
]
```

## Growth.java

```java
import java.util.Locale;

public class Growth {
    static final int N = 1_000_000;

    // how many copies until N items fit
    static long copies(int cap, boolean geometric) {
        long copies = 0;
        while (cap < N) {
            copies += cap; // full: copy everything
            cap = geometric
                ? cap + (cap >> 1)
                : cap + 10;
        }
        return copies;
    }

    public static void main(String[] args) {
        var us = Locale.of("en", "US");
        long g = copies(10, true);
        System.out.println(String.format(us,
            "geometric: %,d copies (%.1f per add)",
            g, (double) g / N));
        long d = copies(10, false);
        System.out.println(String.format(us,
            "10 at a time: %,d copies (%,d per add)",
            d, d / N));
        System.out.println("pre-sized: "
            + copies(N, true) + " copies");
    }
}
```

```output
geometric: 2,430,972 copies (2.4 per add)
10 at a time: 49,999,500,000 copies (49,999 per add)
pre-sized: 0 copies
```

```notes
12 = "The JDK (Java Development Kit) rule: add half the capacity. It grows 50%."
13 = "Each copy is bigger than the last: the sum becomes n²/20."
```

```panel
kind = "table"
title = "1,000,000 adds at the end"
caption = "Geometric: a few times n. Arithmetic: n²/20."
header = ["Growth", "Copies", "Per add"]
rows = [
  ["1.5× (the JDK's)", "~2.4 million", "2.4"],
  ["10 at a time", "~50 billion", "~50 thousand"],
  ["`new ArrayList<>(1_000_000)`", "0", "0"],
]
```

## incidente-fila.log

{{quiz:c2-incident-1}}

# Inside the Vec {track=rust}

- A full Vec moves to a bigger block (today, double); since growth is geometric, push at the end is amortized O(1).
- Growing by 10 at a time would make it O(n) per push; if you know the size, `Vec::with_capacity(n)` avoids the swaps.
- `remove(0)` on a Vec shifts everyone: a queue on it becomes O(n²). Queue and stack in Rust is `VecDeque`, O(1) at both ends.
- Day to day, Vec or VecDeque: with Big O tied, the contiguous block wins on the cache.

## ideia.md

```md
# Inside the Vec
- A **Vec** is three numbers: where the block is, size (`len`) and capacity (`capacity`).
- Full? A block **~2×** bigger, and every item moves there: O(n), ever more rare.
- Spread across the pushes: **amortized O(1)**.
- Know the count? `Vec::with_capacity(n)` and no swaps.
- `insert(0, x)` and `remove(0)` shift everyone: a queue on a Vec becomes O(n²).
- **VecDeque**: a round table. Head and tail move, nobody gets up. O(1) at both ends.
```

```notes
2 = "The CPU (Central Processing Unit) fetches 64 bytes at a time: the contiguous block uses all of it."
3 = "The std only promises the amortized cost, not the factor: today the Vec doubles."
```

```panel
kind = "flow"
title = "VecDeque: the buffer that wraps around"
caption = "Nobody is shifted: only the two indexes move."
steps = [
  "`push_back(x)`",
  "`pop_front()`",
  "went past the end of the buffer",
  "full",
]
```

## growth.rs

```rust
const N: usize = 1_000_000;

// items copied while the Vec grows to N: full, copy everything
fn vec_copies(mut v: Vec<u32>) -> (u32, usize) {
    let (mut swaps, mut copies) = (0, 0);
    let mut cap = v.capacity();
    for i in 0..N as u32 {
        if v.len() == v.capacity() {
            copies += v.len();
        }
        v.push(i);
        if v.capacity() != cap {
            swaps += 1;
            cap = v.capacity();
        }
    }
    (swaps, copies)
}

// the same loop, but adding 10 slots each time
fn copies_by_10() -> usize {
    let (mut cap, mut copies) = (10, 0);
    while cap < N {
        copies += cap;
        cap += 10;
    }
    copies
}

fn main() {
    let (swaps, c) = vec_copies(Vec::new());
    let per_push = format!("{:.1}", c as f64 / N as f64);
    println!("Vec::new: {swaps} swaps, {c} copies ({per_push} per push)");
    let d = copies_by_10();
    println!("10 at a time: {d} copies ({} per push)", d / N);
    let (swaps, c) = vec_copies(Vec::with_capacity(N));
    println!("with_capacity: {swaps} swaps, {c} copies");
}
```

```output
Vec::new: 19 swaps, 1048572 copies (1.0 per push)
10 at a time: 49999500000 copies (49999 per push)
with_capacity: 0 swaps, 0 copies
```

```notes
9 = "Full: everything moves to the new block. Worst case: sometimes the allocator extends the block in place."
24 = "Each swap is bigger than the last: the sum becomes n²/20."
```

```panel
kind = "table"
title = "1,000,000 pushes at the end"
caption = "Geometric: a few times n. Arithmetic: n²/20."
header = ["Growth", "Copies", "Per push"]
rows = [
  ["2× (Vec today)", "~1 million", "1.0"],
  ["10 at a time", "~50 billion", "~50 thousand"],
  ["`Vec::with_capacity(1_000_000)`", "0", "0"],
]
```

## incidente-fila.log

{{quiz:c2-incident-2}}

# Inside the list {track=python}

- A full list moves to a bigger block: append is amortized O(1).
- pop(0) shifts everyone; a queue is a deque.

## ideia.md

```md
# Inside the list
- A **list** is an array of references, plus a size and a spare capacity.
- Full? A bigger block, and the references move to it: O(n), ever more rare.
- CPython grows by about **1/8** at a time: many appends per move, **amortized O(1)**.
- Know the count? `[None] * n` creates all the slots at once.
- `insert(0, x)` and `pop(0)` shift everyone: a queue on a list becomes O(n²).
- **deque**: blocks linked together. `popleft` and `appendleft` are O(1).
```

```notes
2 = "The list stores 8-byte references, not the objects: those live elsewhere."
4 = "The factor is an implementation detail: rely only on the amortized cost."
```

```panel
kind = "flow"
title = "A queue in a deque"
steps = [
  "`append(x)` on the right",
  "`popleft()` on the left",
  "the end block is full",
  "a new block is linked",
]
```

## growth.py

```python
import sys

N = 1_000_000


# how many times the list moved to a bigger block while growing to N
def resizes(items):
    count, size = 0, sys.getsizeof(items)
    for i in range(N):
        items.append(i)
        if sys.getsizeof(items) != size:
            count, size = count + 1, sys.getsizeof(items)
    return count


print(f"append to []: {resizes([])} resizes")

slots = [None] * N
size = sys.getsizeof(slots)
for i in range(N):
    slots[i] = i
print(f"[None] * N: size changed: {sys.getsizeof(slots) != size}")
```

```output
append to []: 86 resizes
[None] * N: size changed: False
```

```notes
11 = "The size in bytes only changes when the list reallocates."
18 = "All the slots exist from the start: filling them moves nothing."
```

```panel
kind = "table"
title = "1,000,000 appends at the end"
header = ["Growth", "Reallocations", "Items copied"]
rows = [
  ["~1/8 at a time (CPython)", "86", "a few times n"],
  ["10 at a time", "~100 thousand", "~50 billion"],
  ["`[None] * n`", "0", "0"],
]
```

## incidente-fila.log

{{quiz:c2-incident-3}}

# Inside the slice {track=go}

- A full slice moves to a bigger array; growth is proportional, so append is amortized O(1).
- Growing by 10 would cost O(n) per append. Known size? make([]T, 0, n).
- slices.Delete(q, 0, 1) shifts everyone: a queue drained that way is O(n²). q = q[1:] only moves the start.

## ideia.md

```md
# Inside the slice
- A **slice** is three numbers: where the array is, the length (`len`) and the capacity (`cap`).
- Full? `append` makes a bigger array and copies everything: about 2× while small, then toward 1.25×.
- Know the count? `make([]T, 0, n)`: length 0, room for n.
- `q = q[1:]` is O(1), but the array stays: set `q[0]` to `nil` first if it holds a pointer.
```

```notes
3 = "Factors of this Go version, not a promise."
```

```panel
kind = "flow"
title = "append on a full slice"
steps = [
  "`len == cap`",
  "new, bigger array",
  "copy the items",
  "write the new one",
]
```

## growth.go

```go
package main

import "fmt"

const n = 1_000_000

// items copied while the slice grows to n
func copies(s []int) (moves, copied int) {
	for i := range n {
		if len(s) == cap(s) && cap(s) > 0 {
			moves++
			copied += len(s)
		}
		s = append(s, i)
	}
	return moves, copied
}

// the same count, but growing by 10 slots each time
func copiesBy10() (copied int) {
	for c := 10; c < n; c += 10 {
		copied += c
	}
	return copied
}

func main() {
	moves, c := copies(nil)
	fmt.Printf("append on nil: %d moves, %d copies\n", moves, c)
	fmt.Printf("per append: %.1f\n", float64(c)/n)
	d := copiesBy10()
	fmt.Printf("10 at a time: %d copies (%d per append)\n", d, d/n)
	moves, c = copies(make([]int, 0, n))
	fmt.Printf("make with cap: %d moves, %d copies\n", moves, c)
}
```

```output
append on nil: 35 moves, 4154012 copies
per append: 4.2
10 at a time: 49999500000 copies (49999 per append)
make with cap: 0 moves, 0 copies
```

```notes
10 = "Full: the next append must move to a new array."
21 = "A fixed step makes the copies add up to about n²/20."
```

```panel
kind = "table"
title = "1,000,000 appends"
caption = "Proportional: a few times n. Fixed step: n²/20."
header = ["Growth", "Copies", "Per append"]
rows = [
  ["proportional (`append`)", "~4.2 million", "4.2"],
  ["10 at a time", "~50 billion", "~50 thousand"],
  ["`make([]int, 0, n)`", "0", "0"],
]
```

## incidente-fila.log

{{quiz:c2-incident-4}}

# Inside the array {track=js-ts}

- A full array moves to a bigger block; growth is proportional, so push is amortized O(1).
- shift and unshift renumber every item: draining a long queue with shift can turn O(n²). Keep a head index.
- new Array(n) makes holes, not values.
- Items side by side are kind to the cache.

## ideia.md

```md
# Inside the array
- An array has a `length` and, in V8, a block of slots that can be larger.
- Full? V8 gets a block about **1.5×** bigger and copies: **amortized O(1)**.
- The language promises neither the factor nor a way to read the capacity.
- `new Array(n)` has `n` **holes**: `0 in a` is false, and `map` skips them.
- `unshift` and `shift` renumber every item; `push` and `pop` touch only the end.
- A queue: read with a **head index** and drop the used part now and then.
```

```notes
3 = "A factor of this V8 version, not a promise."
```

```panel
kind = "flow"
title = "A queue with a head index"
steps = [
  "`queue.push(x)`",
  "`queue[head++]`",
  "half already read",
  "`queue = queue.slice(head); head = 0`",
]
```

## growth.ts

```typescript
const N = 1_000_000;

// items copied until N fit, for a given growth rule
function copies(grow: (cap: number) => number): number {
  let total = 0;
  for (let cap = 10; cap < N; cap = grow(cap)) total += cap;
  return total;
}

const show = (value: number) => value.toLocaleString("en-US");
console.log(`x1.5: ${show(copies((cap) => cap + (cap >> 1)))} copies`);
console.log(`+10: ${show(copies((cap) => cap + 10))} copies`);

const sized = new Array<string>(3);
console.log("new Array(3):", sized.length, "0 in it:", 0 in sized);
sized[0] = "a";
console.log(sized);
```

```output
x1.5: 2,430,972 copies
+10: 49,999,500,000 copies
new Array(3): 3 0 in it: false
[ 'a', <2 empty items> ]
```

```notes
6 = "`cap` is the slot count: each time it fills, everything is copied."
14 = "Three holes: a length, and no items."
17 = "Only index 0 exists; the rest prints as empty items."
```

```panel
kind = "table"
title = "1,000,000 items, counting copies"
caption = "Proportional: a few times n. Fixed step: n²/20."
header = ["Growth", "Copies", "Per push"]
rows = [
  ["×1.5 step", "~2.4 million", "2.4"],
  ["+10 step", "~50 billion", "~50 thousand"],
]
```

## incidente-fila.log

{{quiz:c2-incident-5}}

# Inside the list {track=kotlin}

- On the JVM, mutableListOf is a java.util.ArrayList: full, it grows ~1.5 times and copies everything; add at the end is amortized O(1).
- Growing by 10 at a time would make it O(n) per add; if you know the size, ArrayList<T>(n) avoids the copies.
- removeAt(0) shifts everyone: a queue on a list becomes O(n²). Queue and stack in Kotlin is ArrayDeque, O(1) at both ends.
- Day to day, mutableListOf or ArrayDeque: with Big O tied, the array wins on the cache.

## ideia.md

```md
# Inside the list
- An **array** and two numbers: size (items) and capacity (slots).
- Full? An array **~1.5×** bigger and a copy of everything: O(n), rarer each time.
- Spread over the adds: **amortized O(1)**.
- Know how many items are coming? `ArrayList<T>(n)` and no copies at all.
- `add(0, x)` and `removeAt(0)` shift everyone: a queue on a list becomes O(n²).
- **ArrayDeque**, from the Kotlin stdlib: a round table. Head and tail move, nobody gets up: `addLast`, `removeFirst`.
- `removeAt`, `remove` and `removeAll` delete; `take`, `slice` and `subList` hand back a part.
```

## growth.kt

```kotlin
import java.util.Locale

const val N = 1_000_000

// how many copies until N items fit
fun copies(initial: Int, geometric: Boolean): Long {
    var cap = initial
    var total = 0L
    while (cap < N) {
        total += cap // full: copy everything
        cap = if (geometric) cap + (cap shr 1) else cap + 10
    }
    return total
}

fun main() {
    val us = Locale.US
    val g = copies(10, geometric = true)
    println(String.format(us,
        "geometric: %,d copies (%.1f per add)",
        g, g.toDouble() / N))
    val d = copies(10, geometric = false)
    println(String.format(us,
        "10 at a time: %,d copies (%,d per add)",
        d, d / N))
    println("pre-sized: ${copies(N, true)} copies")
}
```

```output
geometric: 2,430,972 copies (2.4 per add)
10 at a time: 49,999,500,000 copies (49,999 per add)
pre-sized: 0 copies
```

```notes
10 = "Each copy is bigger than the last: the sum becomes n²/20."
11 = "Add half the capacity: it grows 50%, as java.util.ArrayList does on the JVM."
```

## incidente-fila.log

{{quiz:c2-incident-6}}

# Inside the vector {track=c-cpp}

- A `vector` is one contiguous block with a size and a capacity; full, it switches blocks, and `push_back` is amortized O(1).
- Growing by a fixed number of slots would make each `push_back` O(n); if you know the size, `reserve(n)`.
- `erase(begin())` shifts everyone: a queue on a `vector` becomes O(n²). For a queue, `std::deque`.
- Day to day, `vector` or `deque`: with Big O tied, the contiguous block wins on the cache.

## ideia.md

```md
# Inside the vector
- A contiguous block and two numbers: `size()` (items) and `capacity()` (slots).
- Full? A bigger block, and the items move there: O(n), rarer each time.
- Spread over the `push_back` calls: **amortized O(1)**.
- The growth factor belongs to the library: libc++ doubles.
- Know how many items are coming? `reserve(n)` and no block switch until then.
- `insert` and `erase` at the start shift everyone.
- `std::deque`: several blocks and an index of them; both ends in and out in O(1).
```

```panel
kind = "table"
title = "Where each operation costs"
header = ["Operation", "`vector`", "`deque`"]
rows = [
  ["at the end", "amortized O(1)", "O(1)"],
  ["at the start", "O(n)", "O(1)"],
  ["read item i", "O(1)", "O(1)"],
]
```

## growth.cpp

```cpp
#include <cstddef>
#include <cstdint>
#include <print>
#include <vector>

constexpr int N = 1'000'000;

// items carried from block to block until the vector holds N
void count_swaps(std::vector<int> v, const char* name) {
    int swaps = 0;
    std::size_t copies = 0;
    for (int i = 0; i < N; ++i) {
        if (v.size() == v.capacity()) {
            ++swaps;
            copies += v.size();
        }
        v.push_back(i);
    }
    std::println("{}: {} swaps, {} copies", name, swaps, copies);
}

// the same growth, but 10 slots at a time
std::uint64_t copies_by_10() {
    std::uint64_t cap = 10;
    std::uint64_t copies = 0;
    while (cap < N) {
        copies += cap;
        cap += 10;
    }
    return copies;
}

int main() {
    count_swaps({}, "empty vector");
    std::println("10 at a time: {} copies", copies_by_10());
    std::vector<int> reserved;
    reserved.reserve(N);
    count_swaps(std::move(reserved), "reserve");
}
```

```output
empty vector: 21 swaps, 1048575 copies
10 at a time: 49999500000 copies
reserve: 0 swaps, 0 copies
```

```notes
15 = "Full: every item goes to the new block."
28 = "Fixed step: the switches never get rarer."
```

## incidente-sessoes.log

{{quiz:c2-incident-7}}

# Inside the array {track=php}

- A PHP array is an ordered hash map; with keys 0, 1, 2… in order it is packed: the values sit side by side.
- Full? The capacity doubles and everything is copied: rarely, so appending with [] is amortized O(1).
- array_shift and array_unshift move the items and renumber the integer keys: a queue on them becomes O(n²). Use SplQueue.
- unset does not renumber: it leaves a hole in the keys.
- Day to day, a plain array; for a queue, SplQueue.

## ideia.md

```md
# Inside the array
- An **array** and two numbers: how many items and how many slots it has.
- Full? A block **twice** as big and a copy of everything: O(n), rarer each time.
- Spread over the appends: **amortized O(1)**.
- Know the size up front? `new SplFixedArray($n)` has all slots from the start.
- `array_shift` and `array_unshift` renumber the integer keys: O(n) each.
- `unset($a[0])` is O(1), but the other keys stay as they are.
- **SplQueue**: linked nodes, `enqueue` and `dequeue` in O(1).
```

```notes
3 = "PHP's smallest capacity is 8 slots."
```

```panel
kind = "flow"
title = "One more item with []"
steps = [
  "`$a[] = $x`",
  "is there a free slot?",
  "no: double the capacity",
  "copy everything",
  "write the item",
]
```

## growth.php

```php
<?php
declare(strict_types=1);

const N = 1_000_000;

// how many copies until N items fit
function copies(int $cap, bool $doubles): int
{
    $copies = 0;
    while ($cap < N) {
        $copies += $cap; // full: copy everything
        $cap = $doubles ? $cap * 2 : $cap + 10;
    }
    return $copies;
}

$g = copies(8, true);
printf("doubling: %s copies (%s per add)\n",
    number_format($g),
    number_format($g / N, 1));
$d = copies(8, false);
printf("10 at a time: %s copies (%s per add)\n",
    number_format($d),
    number_format(intdiv($d, N)));

// taking from the front of an array renumbers the keys
$queue = [10 => 'ana', 11 => 'bia', 12 => 'caio'];
array_shift($queue);
echo "keys after array_shift: ",
    implode(' ', array_keys($queue)), "\n";

// SplQueue: the front leaves, nobody else moves
$line = new SplQueue();
$line->enqueue('ana');
$line->enqueue('bia');
echo "SplQueue serves: ", $line->dequeue(), "\n";
```

```output
doubling: 1,048,568 copies (1.0 per add)
10 at a time: 50,000,300,000 copies (50,000 per add)
keys after array_shift: 0 1
SplQueue serves: ana
```

```notes
11 = "Each copy is bigger than the last; adding 10 at a time makes the total grow as n²."
12 = "The PHP rule: double the capacity each time it fills."
28 = "The front leaves and every other key is renumbered."
```

```panel
kind = "table"
title = "1,000,000 appends at the end"
caption = "Doubling: about n. Arithmetic: n²/20."
header = ["Growth", "Copies", "Per add"]
rows = [
  ["doubling (PHP's)", "~1 million", "1.0"],
  ["10 at a time", "~50 billion", "~50 thousand"],
]
```

## incidente-fila.log

{{quiz:c2-incident-8}}

# Moving the arrows

- Reversing a list is one pass with three references: I save the next one, turn the arrow back to the previous one and move both forward. O(n) time, O(1) memory.
- Two pointers, one moves 1 node and the other 2: when the fast one reaches the end, the slow one is in the middle.
- With a cycle, the fast one catches the slow one (Floyd); without a cycle, it reaches null. O(1) memory, versus O(n) for a HashSet of visited nodes.
- A linked list wins when I already have the node in hand, as in LinkedHashMap.

## ideia.md

```md
# Moving the arrows
- **Reverse**: each arrow now points backward. No new node.
- Three roles: `prev`, `current` and `next`. I save next, turn the arrow, move both.
- **Slow and fast**: one moves 1 node, the other 2. Fast at the end, slow in the middle.
- With a **cycle**, the fast one catches the slow one: Floyd, tortoise and hare. Without a cycle, it finds null.
- The naive way: a HashSet of visited nodes, O(n) memory.
- A linked list wins when the node is already in hand: the **LinkedHashMap**.
```

```notes
3 = "Without next, when you turn the arrow you lose the way to the rest."
7 = "LinkedHashMap links its entries in a doubly linked list: an LRU (Least Recently Used) cache moves the one just read to the end in O(1)."
```

```panel
kind = "flow"
title = "Reversing coffee → bread → eggs"
steps = [
  "coffee → bread → eggs → ∅",
  "∅ ← coffee   bread → eggs",
  "∅ ← coffee ← bread   eggs",
  "∅ ← coffee ← bread ← eggs",
]
```

## Arrows.java

```java
public class Arrows {
    static class Node {
        String item; Node next;
        Node(String item, Node next) {
            this.item = item; this.next = next;
        }
    }

    static Node reverse(Node head) {
        Node prev = null, current = head;
        while (current != null) {
            Node next = current.next;
            current.next = prev;
            prev = current;
            current = next;
        }
        return prev;
    }

    static Node middle(Node head) {
        Node slow = head, fast = head;
        while (fast != null
                && fast.next != null) {
            slow = slow.next;
            fast = fast.next.next;
        }
        return slow;
    }

    static boolean hasCycle(Node head) {
        Node slow = head, fast = head;
        while (fast != null
                && fast.next != null) {
            slow = slow.next;
            fast = fast.next.next;
            if (slow == fast) return true;
        }
        return false;
    }

    static String show(Node n) {
        String s = "";
        while (n != null) {
            s += n.item + " → ";
            n = n.next;
        }
        return s + "∅";
    }

    public static void main(String[] args) {
        Node head = new Node("coffee", new Node("bread",
            new Node("eggs", new Node("milk",
                new Node("juice", null)))));
        head = reverse(head);
        System.out.println(show(head));
        System.out.println("middle: " + middle(head).item);
        System.out.println("cycle? " + hasCycle(head));

        Node last = head;
        while (last.next != null)
            last = last.next;
        last.next = head.next; // coffee → milk
        System.out.println("cycle? " + hasCycle(head));
    }
}
```

```output
juice → milk → eggs → bread → coffee → ∅
middle: eggs
cycle? false
cycle? true
```

```notes
17 = "The old last node is the new head."
25 = "Moves two: gains one node per step."
32 = "Without a cycle, the fast one finds null first."
```

```rust name=arrows.rs
// in Rust, the arrow is an index into the Vec: Box can't hold a cycle
struct Node {
    item: &'static str,
    next: Option<usize>,
}

fn reverse(nodes: &mut [Node], head: Option<usize>) -> Option<usize> {
    let (mut prev, mut current) = (None, head);
    while let Some(i) = current {
        let next = nodes[i].next;
        nodes[i].next = prev;
        prev = current;
        current = next;
    }
    prev
}

fn middle(nodes: &[Node], head: usize) -> usize {
    let (mut slow, mut fast) = (head, Some(head));
    while let Some(f) = fast
        && let Some(f1) = nodes[f].next
    {
        slow = nodes[slow].next.unwrap();
        fast = nodes[f1].next;
    }
    slow
}

fn has_cycle(nodes: &[Node], head: usize) -> bool {
    let (mut slow, mut fast) = (head, Some(head));
    while let Some(f) = fast
        && let Some(f1) = nodes[f].next
    {
        slow = nodes[slow].next.unwrap();
        fast = nodes[f1].next;
        if fast == Some(slow) {
            return true;
        }
    }
    false
}

fn show(nodes: &[Node], head: Option<usize>) -> String {
    let mut s = String::new();
    let mut n = head;
    while let Some(i) = n {
        s += &format!("{} → ", nodes[i].item);
        n = nodes[i].next;
    }
    s + "∅"
}

fn main() {
    let items = ["coffee", "bread", "eggs", "milk", "juice"];
    let mut nodes: Vec<Node> = items
        .iter()
        .enumerate()
        .map(|(i, &item)| Node { item, next: (i + 1 < items.len()).then_some(i + 1) })
        .collect();
    let head = reverse(&mut nodes, Some(0)).unwrap();
    println!("{}", show(&nodes, Some(head)));
    println!("middle: {}", nodes[middle(&nodes, head)].item);
    println!("cycle? {}", has_cycle(&nodes, head));

    let mut last = head;
    while let Some(p) = nodes[last].next {
        last = p;
    }
    nodes[last].next = nodes[head].next; // coffee → milk
    println!("cycle? {}", has_cycle(&nodes, head));
}
```

```output
juice → milk → eggs → bread → coffee → ∅
middle: eggs
cycle? false
cycle? true
```

```notes
1 = "In Rust, the arrow becomes an index into the Vec: a Box has a single owner and can't close a cycle."
15 = "The old last one is the new head."
24 = "Moves two: gains one node per step."
31 = "Without a cycle, the fast one finds the end first."
```

```python name=arrows.py
from dataclasses import dataclass


@dataclass(slots=True, eq=False)
class Node:
    item: str
    next: "Node | None" = None


def reverse(head):
    prev, current = None, head
    while current is not None:
        following = current.next
        current.next = prev
        prev, current = current, following
    return prev


def middle(head):
    slow = fast = head
    while fast is not None and fast.next is not None:
        slow, fast = slow.next, fast.next.next
    return slow


def has_cycle(head):
    slow = fast = head
    while fast is not None and fast.next is not None:
        slow, fast = slow.next, fast.next.next
        if slow is fast:
            return True
    return False


def show(node):
    text = ""
    while node is not None:
        text += f"{node.item} → "
        node = node.next
    return text + "∅"


head = None
for item in ("juice", "milk", "eggs", "bread", "coffee"):
    head = Node(item, head)
head = reverse(head)
print(show(head))
print(f"middle: {middle(head).item}")
print(f"cycle? {has_cycle(head)}")

last = head
while last.next is not None:
    last = last.next
last.next = head.next  # coffee → milk
print(f"cycle? {has_cycle(head)}")
```

```output
juice → milk → eggs → bread → coffee → ∅
middle: eggs
cycle? False
cycle? True
```

```notes
4 = "eq=False: a node equals only itself, whatever it holds."
16 = "The old last one is the new head."
22 = "Moves two: gains one node per step."
28 = "Without a cycle, the fast one finds None first."
```

```go name=arrows.go
package main

import "fmt"

type node struct {
	item string
	next *node
}

func reverse(head *node) *node {
	var prev *node
	current := head
	for current != nil {
		next := current.next
		current.next = prev
		prev, current = current, next
	}
	return prev
}

func middle(head *node) *node {
	slow, fast := head, head
	for fast != nil && fast.next != nil {
		slow, fast = slow.next, fast.next.next
	}
	return slow
}

func hasCycle(head *node) bool {
	slow, fast := head, head
	for fast != nil && fast.next != nil {
		slow, fast = slow.next, fast.next.next
		if slow == fast {
			return true
		}
	}
	return false
}

func show(n *node) string {
	text := ""
	for ; n != nil; n = n.next {
		text += n.item + " → "
	}
	return text + "∅"
}

func main() {
	var head *node
	for _, item := range []string{"juice", "milk", "eggs", "bread", "coffee"} {
		head = &node{item, head}
	}
	head = reverse(head)
	fmt.Println(show(head))
	fmt.Println("middle:", middle(head).item)
	fmt.Println("cycle?", hasCycle(head))

	last := head
	for last.next != nil {
		last = last.next
	}
	last.next = head.next // coffee → milk
	fmt.Println("cycle?", hasCycle(head))
}
```

```output
juice → milk → eggs → bread → coffee → ∅
middle: eggs
cycle? false
cycle? true
```

```notes
14 = "Save the next node before turning the arrow."
24 = "The fast one takes two steps for each step of the slow one."
33 = "Comparing pointers asks whether it is the same node."
```

```typescript name=arrows.ts
type ListNode = { item: string; next: ListNode | null };

function reverse(head: ListNode | null): ListNode | null {
  let prev: ListNode | null = null;
  let current = head;
  while (current !== null) {
    const next: ListNode | null = current.next;
    current.next = prev;
    prev = current;
    current = next;
  }
  return prev;
}

function walk(head: ListNode) {
  let slow = head;
  let fast: ListNode | null = head;
  let cycle = false;
  while (fast !== null && fast.next !== null && !cycle) {
    slow = slow.next!;
    fast = fast.next.next;
    cycle = slow === fast;
  }
  return { slow, cycle };
}

let list: ListNode | null = null;
for (const item of ["juice", "milk", "eggs", "bread", "coffee"]) {
  list = { item, next: list };
}
const head = reverse(list)!;
const items: string[] = [];
for (let n: ListNode | null = head; n !== null; n = n.next) items.push(n.item);
console.log([...items, "∅"].join(" → "));
console.log(`middle: ${walk(head).slow.item}`);
console.log(`cycle? ${walk(head).cycle}`);

let last = head;
while (last.next !== null) last = last.next;
last.next = head.next; // coffee → milk
console.log(`cycle? ${walk(head).cycle}`);
```

```output
juice → milk → eggs → bread → coffee → ∅
middle: eggs
cycle? false
cycle? true
```

```notes
7 = "Save the next node before turning the arrow."
21 = "The fast one takes two steps for each step of the slow one."
22 = "`===` asks whether it is the same node, not equal content."
```

```kotlin name=arrows.kt
class Node(val item: String, var next: Node? = null)

fun reverse(head: Node?): Node? {
    var prev: Node? = null
    var current = head
    while (current != null) {
        val next = current.next
        current.next = prev
        prev = current
        current = next
    }
    return prev
}

fun middle(head: Node): Node {
    var slow = head
    var fast: Node? = head
    while (fast?.next != null) {
        slow = slow.next!!
        fast = fast.next?.next
    }
    return slow
}

fun hasCycle(head: Node): Boolean {
    var slow = head
    var fast: Node? = head
    while (fast?.next != null) {
        slow = slow.next!!
        fast = fast.next?.next
        if (slow === fast) return true
    }
    return false
}

fun show(first: Node?) =
    generateSequence(first) { it.next }
        .joinToString("") { "${it.item} → " } + "∅"

fun main() {
    val order = listOf("coffee", "bread", "eggs", "milk", "juice")
    val start = order.foldRight(null as Node?, ::Node)
    val head = reverse(start)!!
    println(show(head))
    println("middle: ${middle(head).item}")
    println("cycle? ${hasCycle(head)}")

    var last = head
    while (last.next != null) last = last.next!!
    last.next = head.next // coffee → milk
    println("cycle? ${hasCycle(head)}")
}
```

```output
juice → milk → eggs → bread → coffee → ∅
middle: eggs
cycle? false
cycle? true
```

```notes
12 = "The old last node is the new head."
20 = "Moves two: gains one node per step."
28 = "Without a cycle, the fast one finds null first."
```

```cpp name=arrows.cpp
#include <cstddef>
#include <print>
#include <string>
#include <vector>

struct Node {
    std::string item;
    Node* next = nullptr;
};

Node* reverse(Node* head) {
    Node* prev = nullptr;
    Node* current = head;
    while (current != nullptr) {
        Node* next = current->next;
        current->next = prev;
        prev = current;
        current = next;
    }
    return prev;
}

Node* middle(Node* head) {
    Node* slow = head;
    Node* fast = head;
    while (fast != nullptr && fast->next != nullptr) {
        slow = slow->next;
        fast = fast->next->next;
    }
    return slow;
}

bool has_cycle(Node* head) {
    Node* slow = head;
    Node* fast = head;
    while (fast != nullptr && fast->next != nullptr) {
        slow = slow->next;
        fast = fast->next->next;
        if (slow == fast) {
            return true;
        }
    }
    return false;
}

void show(const Node* n) {
    for (; n != nullptr; n = n->next) {
        std::print("{} -> ", n->item);
    }
    std::println("nullptr");
}

int main() {
    // the vector owns the nodes; the arrows are pointers
    std::vector<Node> nodes{{"coffee"}, {"bread"}, {"eggs"}, {"milk"}, {"juice"}};
    for (std::size_t i = 0; i + 1 < nodes.size(); ++i) {
        nodes[i].next = &nodes[i + 1];
    }
    Node* head = reverse(&nodes[0]);
    show(head);
    std::println("middle: {}", middle(head)->item);
    std::println("cycle? {}", has_cycle(head));

    Node* last = head;
    while (last->next != nullptr) {
        last = last->next;
    }
    last->next = head->next; // coffee -> milk
    std::println("cycle? {}", has_cycle(head));
}
```

```output
juice -> milk -> eggs -> bread -> coffee -> nullptr
middle: eggs
cycle? false
cycle? true
```

```notes
20 = "The old last node is the new head."
39 = "The pointers meet: there is a cycle."
68 = "The last one now points to the second node: a cycle."
```

```php name=arrows.php
<?php
declare(strict_types=1);

class Node
{
    public function __construct(
        public string $item,
        public ?Node $next = null,
    ) {}
}

function reverse(?Node $head): ?Node
{
    $prev = null;
    $current = $head;
    while ($current !== null) {
        $next = $current->next;
        $current->next = $prev;
        $prev = $current;
        $current = $next;
    }
    return $prev;
}

function middle(Node $head): Node
{
    $slow = $fast = $head;
    while ($fast !== null && $fast->next !== null) {
        $slow = $slow->next ?? $slow;
        $fast = $fast->next->next;
    }
    return $slow;
}

function hasCycle(Node $head): bool
{
    $slow = $fast = $head;
    while ($fast !== null && $fast->next !== null) {
        $slow = $slow->next ?? $slow;
        $fast = $fast->next->next;
        if ($slow === $fast) {
            return true;
        }
    }
    return false;
}

function show(?Node $node): string
{
    $text = '';
    while ($node !== null) {
        $text .= $node->item . ' → ';
        $node = $node->next;
    }
    return $text . '∅';
}

$head = new Node('coffee', new Node('bread',
    new Node('eggs', new Node('milk',
        new Node('juice')))));
$head = reverse($head);
assert($head !== null);
echo show($head), "\n";
echo "middle: ", middle($head)->item, "\n";
echo "cycle? ", var_export(hasCycle($head), true), "\n";

$last = $head;
while ($last->next !== null) {
    $last = $last->next;
}
$last->next = $head->next; // coffee → milk
echo "cycle? ", var_export(hasCycle($head), true), "\n";
```

```output
juice → milk → eggs → bread → coffee → ∅
middle: eggs
cycle? false
cycle? true
```

```notes
22 = "The old last node is the new head."
30 = "Moves two: gains one node per step."
41 = "`===` asks whether both are the same node; `==` would compare what is inside them."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Going deeper: the price of each step and where the cycle starts

- Inserting in the middle is O(n) in both: ArrayList copies in bulk with System.arraycopy; LinkedList walks node by node, with a cache miss per hop.
- Per item, ArrayList stores a ~4-byte reference; LinkedList, a ~24-byte node, one more object for the GC.
- After Floyd's meeting point, I move one pointer back to the head and walk both 1 at a time: they meet at the start of the cycle.

## ideia.md

```md
# The price of each step
- Big O counts steps, not the price of each step.
- Inserting in the middle is O(n) in both lists.
- ArrayList shifts with `System.arraycopy`: a bulk copy, which the CPU does very fast.
- LinkedList walks node by node, and each hop can be a **cache miss**: a trip to main memory.
- On the JVM (Java Virtual Machine), ArrayList stores one reference per item; LinkedList, a whole node object.
- More objects, more work for the GC (Garbage Collector).
```

```notes
6 = "A 4-byte reference holds with compressed oops, the default for heaps up to ~32 GB."
```

```panel
kind = "table"
title = "Per stored item"
caption = "The item itself (a Long, a String) costs the same in both."
header = ["", "ArrayList", "LinkedList"]
rows = [
  ["memory", "~4 B (reference)", "~24 B (node: header, item, next, prev)"],
  ["extra", "spare capacity", "1 object per item for the GC"],
  ["insert in the middle", "O(n), bulk copy", "O(n), one hop per node"],
]
```

## incidente-heap.log

{{quiz:c4-incident-1}}

## ciclo.md

```md
# Where the cycle starts
- `a`: from the head to the start of the cycle. `b`: from the start to the meeting point. `c`: from the meeting point back to the start.
- At the meeting point, the slow one walked `a + b`; the fast one, double: `2(a + b)`.
- The difference, `a + b`, is whole laps: `a + b = k(b + c)`, so `a = c + (k − 1)` laps.
- I move one pointer back to the head and walk both 1 at a time: after `a` steps, both are at the start of the cycle.
```

```notes
5 = "The one left at the meeting point walks c plus whole laps: it reaches the same node as the one that left the head."
```

```panel
kind = "flow"
title = "The three stretches"
steps = [
  "head",
  "a steps",
  "b steps",
  "c steps",
]
```

# Going deeper: the price of each step and where the cycle starts {track=rust}

- Inserting in the middle is O(n) in both: the Vec moves the rest with one bulk copy (`memmove`); the `LinkedList` walks node by node, with a cache miss per hop.
- Per item, the Vec stores only the item, next to the others; the `LinkedList`, an allocated node of ~24 bytes (item and two pointers).
- After Floyd's meeting, I send one pointer back to the start and move both 1 at a time: they meet at the start of the cycle.

## ideia.md

```md
# The price of each step
- Big O counts steps, not the price of each step.
- Inserting in the middle is O(n) in both lists.
- The Vec shifts with `memmove`: a bulk copy, which the CPU does very fast.
- The `LinkedList` walks node by node, and each hop can be a **cache miss**: a trip to main memory.
- In Rust, the Vec stores the items side by side; the `LinkedList`, one allocation per node, with two pointers.
- More allocations, more work for the allocator and for `drop`.
- In practice, almost always Vec or `VecDeque`, which also reads by index in O(1).
```

```notes
5 = "On a 64-bit system, the node holds the item plus two 8-byte pointers (`next` and `prev`)."
```

```panel
kind = "table"
title = "Per stored item (a u64)"
caption = "The item itself (8 bytes) costs the same in both."
header = ["", "Vec", "LinkedList"]
rows = [
  ["memory", "~8 B (the item itself)", "~24 B (node: item, next, prev)"],
  ["extra", "spare capacity", "1 allocation per item"],
  ["read position i", "O(1)", "O(n)"],
  ["insert in the middle", "O(n), bulk copy", "O(n), one hop per node"],
]
```

## incidente-heap.log

{{quiz:c4-incident-2}}

## ciclo.md

```md
# Where the cycle starts
- `a`: from the head to the start of the cycle. `b`: from the start to the meeting point. `c`: from the meeting point back to the start.
- At the meeting point, the slow one walked `a + b`; the fast one, double: `2(a + b)`.
- The difference, `a + b`, is whole laps: `a + b = k(b + c)`, so `a = c + (k − 1)` laps.
- I move one pointer back to the head and walk both 1 at a time: after `a` steps, both are at the start of the cycle.
```

```notes
5 = "The one left at the meeting point walks c plus whole laps: it reaches the same node as the one that left the head."
```

```panel
kind = "flow"
title = "The three stretches"
steps = [
  "head",
  "a steps",
  "b steps",
  "c steps",
]
```

# Going deeper: the price of each step and where the cycle starts {track=python}

- Inserting in the middle is O(n) in both: a list moves the references after it in one bulk copy; a linked structure walks node by node, with a cache miss per hop.
- Per item, a list stores an 8-byte reference; a linked node is one more object, 48 bytes even with __slots__.
- After Floyd's meeting, I move one pointer back to the head and walk both 1 at a time: they meet at the start of the cycle.

## ideia.md

```md
# The price of each step
- Big O counts steps, not the price of each step.
- Inserting in the middle is O(n) in both.
- `list.insert` shifts the references with `memmove`: a bulk copy, which the CPU does very fast.
- A linked structure walks node by node, and each hop can be a **cache miss**: a trip to main memory.
- In a linked list written in Python, each item needs a **node object** besides the value.
- `__slots__` (`@dataclass(slots=True)`) drops the per-object `dict` and shrinks the node.
- More objects mean more memory and more bookkeeping for the interpreter.
```

```notes
6 = "`sys.getsizeof` on 64-bit CPython 3.15: 48 bytes for a node with two slots; a list reference takes 8."
```

```panel
kind = "table"
title = "Per stored item"
caption = "The value itself costs the same in both."
header = ["", "list", "linked nodes"]
rows = [
  ["memory", "~8 B (reference)", "~48 B (node with two slots)"],
  ["extra", "spare capacity", "1 object per item"],
  ["read position i", "O(1)", "O(n)"],
  ["insert in the middle", "O(n), bulk copy", "O(n), one hop per node"],
]
```

## incidente-heap.log

{{quiz:c4-incident-3}}

## ciclo.md

```md
# Where the cycle starts
- `a`: from the head to the start of the cycle. `b`: from the start to the meeting point. `c`: from the meeting point back to the start.
- At the meeting point, the slow one walked `a + b`; the fast one, double: `2(a + b)`.
- The difference, `a + b`, is whole laps: `a + b = k(b + c)`, so `a = c + (k − 1)` laps.
- I move one pointer back to the head and walk both 1 at a time: after `a` steps, both are at the start of the cycle.
```

```notes
5 = "The one left at the meeting point walks c plus whole laps: it reaches the same node as the one that left the head."
```

```panel
kind = "flow"
title = "The three stretches"
steps = [
  "head",
  "a steps",
  "b steps",
  "c steps",
]
```

# Going deeper: the price of each step and where the cycle starts {track=go}

- Inserting in the middle is O(n) in both: a slice moves the rest in one bulk copy; a linked list walks node by node, likely missing the cache at each hop.
- A container/list node takes 48 bytes on a 64-bit machine, plus the boxed value; a slice stores only the item.
- After Floyd's meeting, I send one pointer back to the start and move both 1 at a time: they meet at the start of the cycle.

## ideia.md

```md
# The price of each step
- Big O counts steps, not the price of each step.
- `[]Point` keeps the structs side by side; `[]*Point` keeps arrows to objects spread around.
- A struct has padding: a `bool` before an `int64` leaves 7 empty bytes. Big fields first saves room.
- `container/list` holds `any` values: each node is an `Element` plus the value's own object.
- With the `*list.Element` in hand, `Remove` only rewires two neighbors.
```

```notes
4 = "This example struct takes 24 bytes as `bool`, `int64`, `bool`, and 16 with the `int64` first."
```

```panel
kind = "table"
title = "Per stored int64"
caption = "Measured on 1 million values from 1000 up."
header = ["", "[]int64", "container/list"]
rows = [
  ["memory", "8 B", "~56 B (node 48 + value 8)"],
  ["objects", "one block", "two per item"],
  ["read position i", "O(1)", "O(n)"],
  ["insert in the middle", "O(n), bulk copy", "O(n) to get there"],
]
```

## incidente-heap.log

{{quiz:c4-incident-4}}

## ciclo.md

```md
# Where the cycle starts
- `a`: from the head to the start of the cycle. `b`: from the start to the meeting point. `c`: from the meeting point back to the start.
- At the meeting point, the slow one walked `a + b`; the fast one, double: `2(a + b)`.
- The difference, `a + b`, is whole laps: `a + b = k(b + c)`, so `a = c + (k − 1)` laps.
- I move one pointer back to the head and walk both 1 at a time: after `a` steps, both are at the start of the cycle.
```

```notes
5 = "The one left at the meeting point walks c plus whole laps: it reaches the same node as the one that left the head."
```

```panel
kind = "flow"
title = "The three stretches"
steps = [
  "head",
  "a steps",
  "b steps",
  "c steps",
]
```

# Going deeper: the price of each step and where the cycle starts {track=js-ts}

- Inserting in the middle is O(n) in both: splice moves the slots after the point; a linked list walks node by node, with a likely cache miss per hop.
- In 64-bit Node 26, a node with two fields takes 40 bytes; an array slot takes 8.
- After Floyd's meeting, I move one pointer back to the head and walk both 1 at a time: they meet at the start of the cycle.

## ideia.md

```md
# The price of each step
- Big O counts steps, not the price of each step.
- Inserting in the middle is O(n) in both.
- `splice` shifts slots that sit side by side, work the CPU does fast.
- A linked list walks node by node, and each hop can be a **cache miss**: a trip to main memory.
- JavaScript has no built-in linked list: each node is your own object, with a header before its fields.
- More objects, more work for the **garbage collector**.
```

```panel
kind = "table"
title = "Per stored item"
caption = "The value itself is not counted. Node 26, 64-bit."
header = ["", "array", "linked nodes"]
rows = [
  ["memory", "8 B (slot)", "40 B (node with two fields)"],
  ["extra", "spare slots", "1 object per item"],
  ["read position i", "O(1)", "O(n)"],
  ["insert in the middle", "O(n), block move", "O(n), one hop per node"],
]
```

## incidente-heap.log

{{quiz:c4-incident-5}}

## ciclo.md

```md
# Where the cycle starts
- `a`: from the head to the start of the cycle. `b`: from the start to the meeting point. `c`: from the meeting point back to the start.
- At the meeting point, the slow one walked `a + b`; the fast one, double: `2(a + b)`.
- The difference, `a + b`, is whole laps: `a + b = k(b + c)`, so `a = c + (k − 1)` laps.
- I move one pointer back to the head and walk both 1 at a time: after `a` steps, both are at the start of the cycle.
```

```notes
5 = "The one left at the meeting point walks c plus whole laps: it reaches the same node as the one that left the head."
```

```panel
kind = "flow"
title = "The three stretches"
steps = [
  "head",
  "a steps",
  "b steps",
  "c steps",
]
```

# Going deeper: the price of each step and where the cycle starts {track=kotlin}

- Inserting in the middle is O(n) in both: ArrayList copies in bulk with System.arraycopy; java.util.LinkedList walks node by node, with a cache miss per hop.
- Per item, ArrayList stores a ~4-byte reference; LinkedList, a ~24-byte node, one more object for the GC.
- After Floyd's meeting point, I move one pointer back to the head and walk both 1 at a time: they meet at the start of the cycle.

## ideia.md

```md
# The price of each step
- Big O counts steps, not the price of each step.
- Inserting in the middle by index is O(n) in both lists.
- ArrayList shifts with `System.arraycopy`: a bulk copy, which the CPU does very fast.
- LinkedList walks node by node, and each hop can be a **cache miss**: a trip to main memory.
- Kotlin runs on the JVM (Java Virtual Machine): `mutableListOf` stores one reference per item; `java.util.LinkedList`, a whole node object.
- More objects, more work for the GC (Garbage Collector).
```

```notes
6 = "A 4-byte reference holds with compressed oops, the default for heaps up to ~32 GB."
```

```panel
kind = "table"
title = "Per stored item"
caption = "The item itself (a Long, a String) costs the same in both."
header = ["", "ArrayList", "LinkedList"]
rows = [
  ["memory", "~4 B (reference)", "~24 B (node: header, item, next, prev)"],
  ["extra", "spare capacity", "1 object per item for the GC"],
  ["insert in the middle", "O(n), bulk copy", "O(n), one hop per node"],
]
```

## incidente-heap.log

{{quiz:c4-incident-6}}

## ciclo.md

```md
# Where the cycle starts
- `a`: from the head to the start of the cycle. `b`: from the start to the meeting point. `c`: from the meeting point back to the start.
- At the meeting point, the slow one walked `a + b`; the fast one, double: `2(a + b)`.
- The difference, `a + b`, is whole laps: `a + b = k(b + c)`, so `a = c + (k − 1)` laps.
- I move one pointer back to the head and walk both 1 at a time: after `a` steps, both are at the start of the cycle.
```

```notes
5 = "The one left at the meeting point walks c plus whole laps: it reaches the same node as the one that left the head."
```

```panel
kind = "flow"
title = "The three stretches"
steps = [
  "head",
  "a steps",
  "b steps",
  "c steps",
]
```

# Going deeper: the price of each step and where the cycle starts {track=c-cpp}

- Inserting in the middle is O(n) in both: `vector` moves the items in bulk; `std::list` walks node by node, and each hop can be a cache miss.
- Per item, `vector` stores only the value; `std::list`, a node with the value and two pointers, allocated on its own.
- After Floyd's meeting point, I move one pointer back to the head and walk both 1 at a time: they meet at the start of the cycle.

## ideia.md

```md
# The price of each step
- Big O counts steps, not the price of each one.
- Inserting in the middle is O(n) in both: `vector` shifts, `list` has to walk there.
- Simple items (integers, flat structs) `vector` moves with `memmove`: a bulk copy.
- `std::list` walks node by node, and each hop can be a **cache miss**: a trip to main memory.
- Each `push_back` into a `list` is an allocation; into a `vector`, almost never.
```

```panel
kind = "table"
title = "Per stored item"
caption = "The value itself costs the same in both."
header = ["", "`std::vector`", "`std::list`"]
rows = [
  ["memory", "the value", "value + 2 pointers"],
  ["extra", "spare capacity", "1 allocation per item"],
  ["insert in the middle", "O(n), bulk copy", "O(n), one hop per node"],
]
```

## incidente-heap.log

{{quiz:c4-incident-7}}

## ciclo.md

```md
# Where the cycle starts
- `a`: from the head to the start of the cycle. `b`: from the start to the meeting point. `c`: from the meeting point back to the start.
- At the meeting point, the slow one walked `a + b`; the fast one, double: `2(a + b)`.
- The difference, `a + b`, is whole laps: `a + b = k(b + c)`, so `a = c + (k − 1)` laps.
- I move one pointer back to the head and walk both 1 at a time: after `a` steps, both are at the start of the cycle.
```

```notes
5 = "The one left at the meeting point walks c plus whole laps: it reaches the same node as the one that left the head."
```

```panel
kind = "flow"
title = "The three stretches"
steps = [
  "head",
  "a steps",
  "b steps",
  "c steps",
]
```

# Going deeper: the price of each step and where the cycle starts {track=php}

- Inserting in the middle is O(n) both ways: array_splice rebuilds the array in one bulk pass; SplDoublyLinkedList walks node by node.
- Per item, a packed array keeps only the value; a linked node also keeps two arrows, and each node is its own allocation.
- A function that only reads an array shares it; the copy happens at the first write.
- After Floyd's meeting point, I move one pointer back to the head and walk both 1 at a time: they meet at the start of the cycle.

## ideia.md

```md
# The price of each step
- Big O counts steps, not the price of each step.
- Inserting in the middle is O(n) with `array_splice` and with a linked list.
- The array keeps values side by side: reading in order suits the CPU cache.
- A linked list walks node by node, and each hop can be a **cache miss**: a trip to main memory.
- **Copy on write**: passing an array to a function costs nothing until someone writes to it.
- A ring of objects that point to each other has no free end: PHP frees it only when its **cycle collector** runs.
```

```notes
7 = "`gc_collect_cycles` runs the collector right away; PHP also runs it by itself now and then."
```

```panel
kind = "table"
title = "Per stored item"
caption = "Sizes measured on 64-bit PHP 8.5."
header = ["", "array (list)", "SplDoublyLinkedList"]
rows = [
  ["memory", "the value (16 bytes per slot)", "a node: value and two arrows"],
  ["extra", "spare capacity", "one allocation per item"],
  ["insert in the middle", "O(n), one bulk pass", "O(n), one hop per node"],
]
```

## incidente-heap.log

{{quiz:c4-incident-8}}

## ciclo.md

```md
# Where the cycle starts
- `a`: from the head to the start of the cycle. `b`: from the start to the meeting point. `c`: from the meeting point back to the start.
- At the meeting point, the slow one walked `a + b`; the fast one, double: `2(a + b)`.
- The difference, `a + b`, is whole laps: `a + b = k(b + c)`, so `a = c + (k − 1)` laps.
- I move one pointer back to the head and walk both 1 at a time: after `a` steps, both are at the start of the cycle.
```

```notes
5 = "The one left at the meeting point walks c plus whole laps: it reaches the same node as the one that left the head."
```

```panel
kind = "flow"
title = "The three stretches"
steps = [
  "head",
  "a steps",
  "b steps",
  "c steps",
]
```
