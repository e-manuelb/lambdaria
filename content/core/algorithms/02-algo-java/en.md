+++
title = "Java: types and structures"
npc = "Tomás, the Librarian of Types"
hello = [
  "Every idea has a shelf here, label and all.",
  "Tell me the problem and I'll tell you the class: a queue lives in ArrayDeque, a hash table in HashMap.",
]
after = "Forgot a type? Come back to my shelf. I don't lend out ==, only equals."

[techniques.string-equals]
name = "String with equals"
desc = "== asks whether it is the same object; equals compares the String's content."

[techniques.arraydeque-queue]
name = "Queue with ArrayDeque"
desc = "addLast puts at the end and pollFirst takes from the front; push and pop touch only the top, like a stack."

[techniques.list-of-integer]
name = "Integer in a collection"
desc = "Collections hold only objects: List<Integer>, never List<int>; Java wraps the int by itself."

[track_titles]
rust = "Rust for algorithms"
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
