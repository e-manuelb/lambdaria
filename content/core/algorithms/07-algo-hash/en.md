+++
title = "Hash tables"
npc = "Alchemist Fiola"
hello = [
  "A thousand flasks, and I find any one of them without searching.",
  "My machine tells me the drawer from the name. Always the same drawer.",
]
after = "A cabinet that's too full turns into a messy notebook. Double it first."

[techniques.spreading-hash]
name = "A hash that spreads"
desc = "The hash function must be consistent and spread well; if everything lands in the same slot, the lookup becomes O(n)."

[techniques.load-factor]
name = "Double and recompute"
desc = "Past the load factor, double the slots and recompute each item's slot, because the remainder of the division changes."

[techniques.lru-cache]
name = "LRU cache"
desc = "A hash table plus a doubly linked list: get and put in O(1), and the least recently used one goes out."
+++

# The slot from the math

- A hash table is an array of slots with a hash function in front: slot = hash(key) % slots.
- Finding doesn't depend on how many items there are: O(1) on average, against O(n) for simple search and O(log n) for binary search.
- The function must be consistent and spread well. A collision becomes a short list, checked with equals.
- A hash keeps no order: "the next one after X" calls for a TreeMap.

## ideia.md

```md
# The machine that tells the slot
- **Hash function**: key → number → remainder of the division by the number of slots = slot.
- **Consistent**: depends only on the key. Never on a clock, a random draw or the table's state.
- **Spreads well**: different keys land, ideally, in different slots.
- **Collision**: two keys in the same slot, like two backpacks in the same gym locker.
- The slot keeps a short list (**chaining**), and the lookup checks item by item with `equals`.
- Short list, fast. Everything in one slot, as slow as reading the whole notebook.
- The slot comes from a calculation, so a hash keeps no order. For "the 1st key after X" or listing in order: `TreeMap`, O(log n), with `ceilingEntry(x)`.
```

```notes
2 = "\"beef\" as a sum of letters gives 18; 18 % 10 = slot 8. Every time."
```

```panel
kind = "table"
title = "What does product 487 cost? (530 items)"
caption = "Output of the page's MarketPrices.java. The slot math doesn't look at the other items."
header = ["Search", "Steps"]
rows = [
  ["simple search, O(n)", "517"],
  ["binary search, O(log n)", "9"],
  ["`HashMap`, O(1)", "1 lookup"],
]
```

## Hash.java

```java
public class Hash {
    static int firstLetter(String s, int n) {
        return s.charAt(0) % n;
    }

    static int djb2(String s, int n) {
        long h = 5381;
        for (char c : s.toCharArray())
            h = (h * 33 + c) & 0xFFFFFFFFL;
        return (int) (h % n);
    }

    static void fill(String name, boolean good) {
        String[] items = {"avocado", "apple",
            "almond", "anise", "acorn", "arugula",
            "asparagus", "artichoke"};
        int[] slots = new int[16];
        for (String s : items)
            slots[good ? djb2(s, 16)
                       : firstLetter(s, 16)]++;
        int longest = 0;
        for (int g : slots)
            longest = Math.max(longest, g);
        System.out.println(name
            + ": longest list = " + longest);
    }

    public static void main(String[] args) {
        System.out.println("8 items in 16 slots: "
            + "factor " + 8 / 16.0);
        fill("1st letter", false);
        fill("djb2      ", true);
    }
}
```

```output
8 items in 16 slots: factor 0.5
1st letter: longest list = 8
djb2      : longest list = 1
```

```notes
3 = "They all start with \"a\": 97 % 16 = 1. Everything in slot 1."
9 = "Cuts to 32 bits, always the same way: the machine stays consistent."
```

```rust name=hash_table.rs
fn first_letter(s: &str, n: usize) -> usize {
    s.as_bytes()[0] as usize % n
}

fn djb2(s: &str, n: usize) -> usize {
    let mut h: u64 = 5381;
    for c in s.bytes() {
        h = (h * 33 + c as u64) & 0xFFFF_FFFF;
    }
    h as usize % n
}

fn fill(name: &str, good: bool) {
    let items = ["avocado", "apple", "almond", "anise",
        "acorn", "arugula", "asparagus", "artichoke"];
    let mut slots = [0; 16];
    for s in items {
        let slot = if good { djb2(s, 16) } else { first_letter(s, 16) };
        slots[slot] += 1;
    }
    let longest = slots.iter().max().unwrap();
    println!("{name}: longest list = {longest}");
}

fn main() {
    println!("8 items in 16 slots: factor {}", 8.0 / 16.0);
    fill("1st letter", false);
    fill("djb2      ", true);
}
```

```output
8 items in 16 slots: factor 0.5
1st letter: longest list = 8
djb2      : longest list = 1
```

```notes
2 = "They all start with \"a\": 97 % 16 = 1. Everything in slot 1."
8 = "Cuts to 32 bits, always the same way: the machine stays consistent."
```

```python name=hash_table.py
def first_letter(s, n):
    return ord(s[0]) % n


def djb2(s, n):
    h = 5381
    for c in s:
        h = (h * 33 + ord(c)) & 0xFFFFFFFF
    return h % n


def fill(name, good):
    items = ["avocado", "apple", "almond", "anise", "acorn", "arugula", "asparagus", "artichoke"]
    slots = [0] * 16
    for s in items:
        slots[djb2(s, 16) if good else first_letter(s, 16)] += 1
    print(f"{name}: longest list = {max(slots)}")


print(f"8 items in 16 slots: factor {8 / 16}")
fill("1st letter", False)
fill("djb2      ", True)
```

```output
8 items in 16 slots: factor 0.5
1st letter: longest list = 8
djb2      : longest list = 1
```

```notes
2 = "They all start with 'a': 97 % 16 = 1. Everything in slot 1."
8 = "Cuts to 32 bits, always the same way: the machine stays consistent."
```

```go name=hash_table.go
package main

import (
	"fmt"
	"slices"
)

func firstLetter(s string, n int) int {
	return int(s[0]) % n
}

func djb2(s string, n int) int {
	var h uint32 = 5381
	for i := range len(s) {
		h = h*33 + uint32(s[i])
	}
	return int(h % uint32(n))
}

func fill(name string, slot func(string, int) int) {
	items := []string{"avocado", "apple", "almond", "anise",
		"acorn", "arugula", "asparagus", "artichoke"}
	var slots [16]int
	for _, s := range items {
		slots[slot(s, len(slots))]++
	}
	fmt.Printf("%s: longest list = %d\n", name, slices.Max(slots[:]))
}

func main() {
	fmt.Println("8 items in 16 slots: factor", 8.0/16.0)
	fill("1st letter", firstLetter)
	fill("djb2      ", djb2)
}
```

```output
8 items in 16 slots: factor 0.5
1st letter: longest list = 8
djb2      : longest list = 1
```

```notes
9 = "They all start with \"a\": 97 % 16 = 1. Everything in slot 1."
15 = "uint32 wraps at 32 bits, always the same way: the machine stays consistent."
27 = "slots[:] views the array as a slice. The longest list is the most a lookup has to walk."
```

```typescript name=hash-table.ts
type Hash = (key: string, slots: number) => number;

const firstLetter: Hash = (key, slots) => key.charCodeAt(0) % slots;

const djb2: Hash = (key, slots) => {
  let h = 5381;
  for (const c of key) h = (h * 33 + c.charCodeAt(0)) >>> 0;
  return h % slots;
};

const items = ["avocado", "apple", "almond", "anise",
  "acorn", "arugula", "asparagus", "artichoke"];

function fill(name: string, hash: Hash): void {
  const slots = new Array<number>(16).fill(0);
  for (const item of items) slots[hash(item, slots.length)] += 1;
  console.log(`${name}: longest list = ${Math.max(...slots)}`);
}

console.log(`8 items in 16 slots: factor ${items.length / 16}`);
fill("1st letter", firstLetter);
fill("djb2      ", djb2);
```

```output
8 items in 16 slots: factor 0.5
1st letter: longest list = 8
djb2      : longest list = 1
```

```notes
3 = "They all start with \"a\": 97 % 16 = 1. Everything in slot 1."
7 = "`>>> 0` cuts to 32 bits, always the same way: the machine stays consistent."
```

```kotlin name=hash_table.kt
fun firstLetter(s: String, n: Int) = s[0].code % n

fun djb2(s: String, n: Int): Int {
    var h = 5381L
    for (c in s) h = (h * 33 + c.code) and 0xFFFFFFFFL
    return (h % n).toInt()
}

fun fill(name: String, hash: (String, Int) -> Int) {
    val items = listOf("avocado", "apple", "almond",
        "anise", "acorn", "arugula",
        "asparagus", "artichoke")
    val slots = IntArray(16)
    for (item in items) slots[hash(item, slots.size)]++
    println("$name: longest list = ${slots.max()}")
}

fun main() {
    println("8 items in 16 slots: factor ${8 / 16.0}")
    fill("1st letter", ::firstLetter)
    fill("djb2      ", ::djb2)
}
```

```output
8 items in 16 slots: factor 0.5
1st letter: longest list = 8
djb2      : longest list = 1
```

```notes
1 = "They all start with \"a\": 97 % 16 = 1. Everything in slot 1."
5 = "Cuts to 32 bits, always the same way: the machine stays consistent."
```

```php name=hash_table.php
<?php

declare(strict_types=1);

function firstLetter(string $s, int $n): int
{
    return ord($s[0]) % $n;
}

function djb2(string $s, int $n): int
{
    $h = 5381;
    foreach (str_split($s) as $c) {
        $h = ($h * 33 + ord($c)) & 0xFFFFFFFF;
    }
    return $h % $n;
}

function fill(string $name, callable $hash): void
{
    $items = ["avocado", "apple", "almond", "anise", "acorn",
        "arugula", "asparagus", "artichoke"];
    $slots = array_fill(0, 16, 0);
    foreach ($items as $item) {
        $slots[$hash($item, 16)]++;
    }
    echo $name, ": longest list = ", max($slots), "\n";
}

echo "8 items in 16 slots: factor ", 8 / 16, "\n";
fill("1st letter", firstLetter(...));
fill("djb2      ", djb2(...));
```

```output
8 items in 16 slots: factor 0.5
1st letter: longest list = 8
djb2      : longest list = 1
```

```notes
7 = "They all start with \"a\": 97 % 16 = 1. Everything in slot 1."
14 = "Cuts to 32 bits, always the same way. A PHP array does this math inside, and keeps insertion order, not key order."
```

```cpp name=hash_table.cpp
#include <algorithm>
#include <array>
#include <cstddef>
#include <cstdint>
#include <print>
#include <string_view>

std::size_t first_letter(std::string_view s, std::size_t n) {
    return static_cast<unsigned char>(s[0]) % n;
}

std::size_t djb2(std::string_view s, std::size_t n) {
    std::uint32_t h = 5381;
    for (unsigned char c : s) {
        h = h * 33 + c;
    }
    return h % n;
}

void fill(std::string_view name, bool good) {
    constexpr std::array<std::string_view, 8> items = {
        "avocado", "apple", "almond", "anise", "acorn", "arugula", "asparagus", "artichoke",
    };
    std::array<int, 16> slots{};
    for (std::string_view s : items) {
        ++slots[good ? djb2(s, 16) : first_letter(s, 16)];
    }
    int longest = std::ranges::max(slots);
    std::println("{}: longest list = {}", name, longest);
}

int main() {
    std::println("8 items in 16 slots: factor {}", 8 / 16.0);
    fill("1st letter", false);
    fill("djb2      ", true);
}
```

```output
8 items in 16 slots: factor 0.5
1st letter: longest list = 8
djb2      : longest list = 1
```

```notes
9 = "All start with 'a' (97): every item lands in slot 1."
17 = "`% n` turns the 32-bit number into a slot."
```

```panel
kind = "list"
title = "Machines that don't work"
items = [
  "Always 1: consistent, but everything collides.",
  "Random draw: inconsistent, never finds it again.",
  "\"Next empty slot\": depends on the cabinet, not on the key.",
  "Number of letters: \"beef\" and \"pear\" collide.",
]
```

# Too full: double and recompute

- Load factor = items ÷ slots. The HashMap starts with 16 slots and doubles when it goes past 12 (16 × 0.75).
- When it doubles, every item is recomputed, because the remainder of the division changes.
- Resizing is O(n), but doubling makes it rare: each insertion is amortized O(1).
- O(1) is the average case. Everything in one slot gives O(n), or O(log n) with Java 8's tree slot.

## ideia.md

```md
# Too full: double and recompute
- **Load factor** = items ÷ slots. Many teaching tables double at 0.7; the `HashMap`, at **0.75**.
- Default: 16 slots. The 13th item goes past 16 × 0.75 = 12, and the table doubles to 32.
- When doubling, **every item is recomputed**: the remainder changes with the new total.
- It costs O(n), but it's rare: n + n/2 + n/4... < 2n. Each insertion comes out **amortized O(1)**, as in `ArrayList`.
- O(1) is the **average case**: a hash that spreads and a bounded load. Everything in one slot: **O(n)**.
- `new HashMap<>(1000)` is capacity, not items. For n items without resizing: `HashMap.newHashMap(n)` (Java 19+).
```

```notes
2 = "Why not 1.0? Almost full, each new item nearly always lands in an occupied slot. 0.75 trades memory (empty slots) for time."
4 = "Doubling doesn't save a bad hash: if everything has the same 1st letter, it all lands together again."
6 = "Java 8+: a slot with more than 8 items, in a table of 64+, becomes a red-black tree. That slot drops to O(log n)."
```

```panel
kind = "table"
title = "Before and after doubling (djb2)"
caption = "The page's SimpleHashTable: 6 ÷ 8 = 0.75 went past 0.7. Some stay, others move: only the math says which."
header = ["Item", "8 slots", "16 slots"]
rows = [
  ["rice", "0", "8"],
  ["oats", "4", "12"],
  ["pear", "5", "13"],
  ["banana", "6", "6"],
  ["peach", "6", "6"],
  ["apple", "7", "7"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Too full: grow and recompute {track=rust}

- Load factor: the HashMap fills to about 7/8 before it grows; capacity() says how many items fit.
- Growing doubles the slots and hashes every item again. It's O(n) but rare: each insert is amortized O(1).
- with_capacity(n) and reserve(n) avoid it. O(1) is the average case: the std has no tree slot: colliding keys go to O(n), and the default hasher is SipHash.

## ideia.md

```md
# Too full: grow and recompute
- **Load factor**: the `HashMap` fills to about **7/8** before it grows. `capacity()` is how many items fit.
- It starts at 0, then doubles: 3, 7, 14, 28, 56... The 15th item goes past 14.
- Doubling **hashes every item again**: the slot comes from the hash and the new size.
- O(n), but rare: each insert is **amortized O(1)**, as in `Vec`.
- `with_capacity(n)` counts **items**, not slots; `reserve(n)` does it on an existing map.
- O(1) is the **average case**. No tree slot: everything in one slot is **O(n)**, hence SipHash.
```

```notes
2 = "Why not 1.0? Almost full, new items nearly always hit an occupied slot. 7/8 trades memory for time."
3 = "The std only promises \"at least n items\": today's numbers may change."
7 = "SipHash has random keys per map: slower than a multiplication, but nobody can aim collisions at it."
```

## capacity.rs

```rust
use std::collections::HashMap;
use std::hash::{BuildHasher, DefaultHasher};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

static CALLS: AtomicUsize = AtomicUsize::new(0);

// counts how many times the map asks for a hash
#[derive(Default)]
struct Counting;

impl BuildHasher for Counting {
    type Hasher = DefaultHasher;
    fn build_hasher(&self) -> DefaultHasher {
        CALLS.fetch_add(1, Relaxed);
        DefaultHasher::new()
    }
}

fn load(mut map: HashMap<u32, u32, Counting>, n: u32) {
    CALLS.store(0, Relaxed);
    let mut caps = vec![map.capacity()];
    for i in 0..n {
        map.insert(i, i);
        if map.capacity() != *caps.last().unwrap() {
            caps.push(map.capacity());
        }
    }
    println!("capacity: {caps:?}");
    println!("{n} inserts, {} hash calls", CALLS.load(Relaxed));
}

fn main() {
    println!("-- HashMap::default()");
    load(HashMap::default(), 100);
    println!("-- with_capacity(100)");
    load(HashMap::with_capacity_and_hasher(100, Counting), 100);
}
```

```output
-- HashMap::default()
capacity: [0, 3, 7, 14, 28, 56, 112]
100 inserts, 208 hash calls
-- with_capacity(100)
capacity: [112]
100 inserts, 100 hash calls
```

```notes
15 = "DefaultHasher::new() has fixed keys, so every run is the same. HashMap::new() draws random keys for each map."
29 = "208 = 100 inserts + 108 hashes redone by the five resizes (3 + 7 + 14 + 28 + 56)."
36 = "The capacity is items: the table is born with room for 112 and never resizes."
```

## armadilha.rs

{{quiz:c2-trap-2}}

# Too full: the dict grows by itself {track=python}

- CPython's dict uses open addressing: on a collision it looks for another position of the same table, with no list per slot.
- The table keeps at most 2/3 of its positions taken. Past that, it grows and places every item again, using the stored hash. Each insert stays amortized O(1).
- There's no capacity argument. O(1) is the average: colliding keys make a lookup O(n).
- The hash of `str` and `bytes` changes in every process (SipHash, with a random seed); a small `int` is its own hash.

## ideia.md

```md
# Too full: the table grows
- The dict's table has a number of positions that is a power of 2.
- It starts small: with 8 positions, **5** items fit.
- The 6th item makes the table grow, and **all** of them are placed again: the position depends on the size.
- Each key's hash is **stored** next to the item, and CPython reuses it.
- Expensive when it happens, but rare: each insert comes out **amortized O(1)**.
- O(1) is the **average case**: there's no tree per slot, as in Java.
```

```notes
2 = "2/3 of 8, rounded down. It trades memory for short searches."
6 = "Whoever picks keys that collide forces the O(n) case."
```

## capacity.py

```python
import sys


class Key:
    calls = 0

    def __init__(self, n):
        self.n = n

    def __eq__(self, other):
        return self.n == other.n

    def __hash__(self):
        Key.calls += 1
        return hash(self.n)


table, size, grew = {}, sys.getsizeof({}), []
for n in range(100):
    table[Key(n)] = n
    if sys.getsizeof(table) != size:
        size = sys.getsizeof(table)
        grew.append(len(table))
print(f"dict grew at item: {grew}")
print(f"100 inserts, {Key.calls} hash calls")
```

```output
dict grew at item: [1, 6, 11, 22, 43, 86]
100 inserts, 100 hash calls
```

```notes
14 = "Counts every hash call the dict makes."
21 = "The size in bytes only changes when the table is replaced."
25 = "Growing doesn't call `__hash__` again: the value was stored."
```

## armadilha.py

{{quiz:c2-trap-3}}

# Full: grow and rehash {track=go}

- A Go map grows when a table passes 7/8 of its slots used; you don't see a capacity.
- Growing hashes every entry of that table again. Past 1024 slots it splits in two, so inserts stay amortized O(1).
- make(map[K]V, n) makes room up front. O(1) is the average case: all keys in one place is O(n).

## ideia.md

```md
# Full: grow and rehash
- A **map** keeps entries in **groups** of 8 slots; the hash picks where to look first.
- **Load factor** = entries ÷ slots. A Go table grows when it passes **7/8**.
- Up to 1024 slots, the table doubles and **hashes every entry again**. Past that, it splits in two.
- That costs O(n) for one table, but rarely: **amortized O(1)**, like `append`.
- `make(map[string]int, n)` takes a **hint** counted in entries, not slots.
- O(1) is the **average case**: if every key lands in one place, a lookup is **O(n)**.
- Entries move when it grows, so `&m[k]` doesn't compile.
```

```notes
3 = "Why not 1.0? Almost full, a lookup checks many groups. 7/8 trades memory for time."
4 = "Splitting limits the work of one insert: the whole map is never rehashed at once."
```

## growth.go

```go
package main

import (
	"fmt"
	"testing"
)

// kept so that the map really lives on the heap
var last map[int]int

// heap allocations to put n entries in a map made with this hint
func allocations(hint, n int) float64 {
	return testing.AllocsPerRun(20, func() {
		m := make(map[int]int, hint)
		for i := range n {
			m[i] = i
		}
		last = m
	})
}

func main() {
	for _, n := range []int{100, 500} {
		fmt.Printf("%d entries: no hint %v, with hint %v\n",
			n, allocations(0, n), allocations(n, n))
	}
}
```

```output
100 entries: no hint 11, with hint 4
500 entries: no hint 17, with hint 4
```

```notes
14 = "Same loop both times: only the hint changes."
13 = "Averages the heap allocations per run, even outside a test."
25 = "Without a hint, each growth allocates a new table and rehashes what was there."
```

## armadilha.go

{{quiz:c2-trap-4}}

# A Map grows by itself {track=js-ts}

- `Map` and `Set` have no capacity setting: they grow on their own.
- In Node's engine, V8, a full table is rebuilt with twice the room, so inserts are amortized O(1).
- Insertion order survives every resize.
- The language only promises lookups faster than a full scan on average; a table you write must recompute slots itself.

## ideia.md

```md
# A Map grows by itself
- **V8** starts a `Map` with room for 4 entries, in buckets that hold a short chain each.
- **Load factor** here is entries ÷ buckets, and V8 lets it reach **2**.
- When full, V8 builds a table **twice as big** and places every entry again.
- That costs O(n), but rarely: each `set` is **amortized O(1)**.
- There's nothing to reserve: the constructor takes entries, not a size.
- **ECMAScript** asks for sublinear access on average. O(1) is what V8 gives, also on average.
```

```notes
3 = "Why not fill every bucket just once? Short chains are cheap, and fewer buckets save memory."
4 = "Doubling is what makes the expensive step rare."
```

## grow.ts

```typescript
const size = JSON.parse("1000");
try {
  new Map<string, number>(size);
} catch (error) {
  console.log((error as Error).name);
}
console.log(Object.keys(Object.getOwnPropertyDescriptors(Map.prototype))
  .filter((name) => /capacity|reserve|resize/.test(name)));

const tickets = new Map<string, number>();
for (let n = 0; n < 100_000; n++) tickets.set(`ticket-${n}`, n);
console.log(tickets.size, tickets.get("ticket-0"));
console.log([...tickets.keys()].slice(0, 3));
```

```output
TypeError
[]
100000 0
[ 'ticket-0', 'ticket-1', 'ticket-2' ]
```

```notes
3 = "A number isn't a list of entries: it is not a size."
8 = "`Map.prototype` has nothing to reserve or resize with."
13 = "After many resizes, the first keys in are still first."
```

## armadilha.ts

{{quiz:c2-trap-5}}

# Too full: the map resizes on its own {track=kotlin}

- `hashMapOf` and `HashMap()` start with 16 slots and double when they go past 12 entries (16 × 0.75).
- When it doubles, every entry is placed again, so the order a HashMap iterates in may change. `mutableMapOf` builds a LinkedHashMap, which keeps insertion order.
- A resize is O(n), but doubling makes it rare: each put is amortized O(1).
- O(1) is the average case. Everything in one slot gives O(n), or O(log n) with the JVM's tree slot.

## ideia.md

```md
# The map resizes itself
- **Load factor** = entries ÷ slots. The JVM's `HashMap` doubles when it passes **0.75**: from 16 slots, at the 13th entry.
- On doubling, each entry gets its slot in the new table: the `HashMap`'s iteration order may change.
- `mutableMapOf` gives a `LinkedHashMap`: it remembers insertion order through any resize.
- Resizing costs O(n), but it's rare: n + n/2 + n/4... < 2n, so each put is **amortized O(1)**.
- `HashMap<K, V>(n)` asks for a table of n slots, rounded up to a power of two. The 0.75 limit still applies to it.
- O(1) is the **average case**: a hash that spreads and a bounded load.
```

```notes
2 = "Why not fill it up first? Almost full, each new entry nearly always lands in an occupied slot."
4 = "Two tables of the same data: one remembers who arrived first, the other doesn't."
```

## capacity.kt

```kotlin
fun main() {
    val orders = HashMap<Int, String>()
    orders[17] = "pizza"
    orders[2] = "sushi"
    for (id in 3..12) orders[id] = "soup"
    println("${orders.size} items: ${orders.keys}")
    orders[13] = "cake"
    println("${orders.size} items: ${orders.keys}")
}
```

```output
12 items: [17, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]
13 items: [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 17]
```

```notes
5 = "12 entries: still 16 slots, and 17 sits in slot 1 (17 % 16)."
7 = "The 13th entry goes past 12: the table gets 32 slots, and 17 moves to slot 17."
```

## armadilha.kt

{{quiz:c2-trap-6}}

# Too full: the array doubles by itself {track=php}

- A PHP array is a hash table: its size is a power of 2, at least 8, and it doubles when it fills up.
- Doubling redoes the slot index, because the number of slots changed.
- It costs O(n), rarely: each insertion is amortized O(1).
- O(1) is the average case: keys that all collide form one chain, O(n). PHP never turns a chain into a tree.

## ideia.md

```md
# The array resizes itself
- **Capacity**: 8, 16, 32, 64... It doubles when a new key finds no room.
- Doubling rebuilds the index: **slot = hash and size**.
- An **int** key is its own hash; a string's hash is a calculation over its bytes.
```

```panel
kind = "table"
title = "Room in the array"
header = ["Keys", "Capacity"]
rows = [
  ["1 to 8", "8"],
  ["9 to 16", "16"],
  ["17 to 32", "32"],
]
```

## capacity.php

```php
<?php

declare(strict_types=1);

$map = [];
$map["k0"] = 0;
$before = memory_get_usage();
for ($i = 2; $i <= 40; $i++) {
    $key = "k$i"; // built before measuring
    $value = $i;
    $map[$key] = $value;
    $now = memory_get_usage();
    if ($now - $before > 200) {
        echo "item $i: the table doubled\n";
    }
    unset($key);
    $before = memory_get_usage();
}
```

```output
item 9: the table doubled
item 17: the table doubled
item 33: the table doubled
```

```notes
12 = "A jump in memory is the new, bigger table."
```

## armadilha.php

{{quiz:c2-trap-7}}

# Too full: more buckets, new places {track=c-cpp}

- `std::unordered_map` chains items in buckets. Past `max_load_factor()` items per bucket (1.0 by default), it rehashes: more buckets, every item redistributed.
- A rehash invalidates iterators, but references and pointers to the elements stay valid.
- It's O(n) but rare: each insert is amortized O(1). `reserve(n)` prepares room for n items.
- O(1) is the average case: keys that collide make it O(n).

## ideia.md

```md
# Too full: more buckets
- **Load factor**: items / buckets; `load_factor()` answers it.
- Past **`max_load_factor()`**, the table **rehashes**: every item gets its bucket again.
- A rehash invalidates **iterators**; references stay valid: each item lives in its own node.
- O(n), but rare: each insert is **amortized O(1)**.
- `reserve(n)` counts **items**; `rehash(n)` counts **buckets**.
- O(1) is the **average case**: everything in one bucket is **O(n)**.
```

## capacity.cpp

```cpp
#include <cstddef>
#include <print>
#include <string>
#include <unordered_map>

int main() {
    std::unordered_map<std::string, int> stock;
    std::println("max load factor: {}", stock.max_load_factor());

    std::size_t buckets = stock.bucket_count();
    for (int i = 1; i <= 30; ++i) {
        stock.emplace("item-" + std::to_string(i), i);
        if (stock.bucket_count() != buckets) {
            buckets = stock.bucket_count();
            std::println("{:2} items -> {:2} buckets", stock.size(), buckets);
        }
    }

    const int& first = stock.at("item-1");
    stock.reserve(100);
    std::println("after reserve(100): {} buckets", stock.bucket_count());
    std::println("still in place: {}", &first == &stock.at("item-1"));
}
```

```output
max load factor: 1
 1 items ->  2 buckets
 3 items ->  5 buckets
 6 items -> 11 buckets
12 items -> 23 buckets
24 items -> 47 buckets
after reserve(100): 101 buckets
still in place: true
```

```notes
8 = "The default limit is 1 item per bucket (`max_load_factor()`)."
13 = "Prints only when `bucket_count()` changes."
20 = "`reserve` asks for room for 100 items."
```

## armadilha.cpp

{{quiz:c2-trap-8}}

# hashCode picks the slot, equals decides

- hashCode() picks the slot; equals() decides which item in the short list is the right one.
- Objects equal by equals must have the same hashCode. The reverse doesn't hold: an equal hash is just a collision.
- A map key is a record or an immutable class: changing a hashCode field after the put makes the item "vanish".

## ideia.md

```md
# Two pieces: hashCode and equals
- `hashCode()` picks the slot. `equals()` decides which item in the short list is the right one.
- **Contract**: objects equal by `equals` have the same `hashCode`. The reverse doesn't hold: an equal hash is just a collision.
- Without `hashCode`, the **identity** one applies: each `new` lands in its own slot, and `get` and `contains` fail.
- Changing a `hashCode` field after the `put` leaves the item in the old slot: it "vanishes" and keeps taking up memory.
- Map key: a **record** or an immutable class.
```

```notes
3 = "Getting the direction wrong is the classic interview mistake: an equal hash doesn't force equals."
```

```panel
kind = "flow"
title = "What get does"
steps = [
  "`get(key)`",
  "`hashCode()`",
  "`equals`",
  "value or `null`",
]
```

## Contract.java

```java
import java.util.*;

public class Contract {
    static class CpfNoHash {
        final String n;
        CpfNoHash(String n) { this.n = n; }
        public boolean equals(Object o) {
            return o instanceof CpfNoHash c
                && c.n.equals(n);
        }
    }

    record Cpf(String n) {}

    public static void main(String[] a) {
        var s1 = new HashSet<CpfNoHash>();
        s1.add(new CpfNoHash("123"));
        System.out.println("no hashCode: "
            + s1.contains(new CpfNoHash("123")));

        var s2 = new HashSet<Cpf>();
        s2.add(new Cpf("123"));
        System.out.println("record: "
            + s2.contains(new Cpf("123")));

        var k = new ArrayList<>(List.of("a"));
        Map<List<String>, Integer> map =
            new HashMap<>();
        map.put(k, 1);
        k.add("b");
        System.out.println("key changed: "
            + map.get(k)
            + " (size " + map.size() + ")");
    }
}
```

```output
no hashCode: false
record: true
key changed: null (size 1)
```

```notes
13 = "A CPF is a Brazilian taxpayer ID. The record generates equals and hashCode from its components: same n, same slot."
19 = "Without hashCode, the identity one applies: the two news land in different slots, and equals doesn't even run."
30 = "The list's hash changed, but the item stayed in the old hash's slot."
```

## incidente-cache.log

{{quiz:c3-incident-1}}

# Hash picks the slot, Eq decides {track=rust}

- `Hash` picks the slot; `Eq` decides the right item in the group.
- If k1 == k2, then hash(k1) == hash(k2); the reverse is just a collision.
- derive keeps this by construction; PartialEq and Hash written by hand over different fields break it.

## ideia.md

```md
# Two pieces: Hash and Eq
- `Hash` picks the slot. `Eq` decides which item in the group is the right one.
- **Contract**: if `k1 == k2`, then `hash(k1) == hash(k2)`. The reverse doesn't hold: an equal hash is just a collision.
- No identity fallback: without `Hash`, the type isn't a key, and the compiler refuses.
- `#[derive(Hash, PartialEq, Eq)]` uses the same fields: the contract holds by construction.
- By hand, over different fields, it breaks: the lookup misses. Clippy denies a derived `Hash` next to a hand-written `PartialEq`.
- The map owns the key: no `&mut` to change it. A `Cell` inside can: the item stays in the old slot and "vanishes".
```

```notes
3 = "Getting the direction wrong is the classic interview mistake: an equal hash doesn't force `==`."
```

## contract.rs

```rust
use std::cell::Cell;
use std::collections::HashSet;
use std::hash::{BuildHasherDefault, DefaultHasher, Hash, Hasher};

// fixed keys, so every run gives the same output
type Set<T> = HashSet<T, BuildHasherDefault<DefaultHasher>>;

#[derive(Hash, PartialEq, Eq)]
struct Cpf(String);

// equal ignoring case, but hashes the raw text
struct Name(String);

impl PartialEq for Name {
    fn eq(&self, other: &Self) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}

impl Eq for Name {}

impl Hash for Name {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

// a key that can change after the insert
#[derive(PartialEq, Eq)]
struct Key(Cell<u32>);

impl Hash for Key {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.get().hash(state);
    }
}

fn main() {
    let mut s1: Set<Cpf> = Set::default();
    s1.insert(Cpf("123".into()));
    println!("derive: {}", s1.contains(&Cpf("123".into())));

    let mut s2: Set<Name> = Set::default();
    s2.insert(Name("Ana".into()));
    let q = Name("ana".into());
    println!("equal: {}, found: {}", q == Name("Ana".into()), s2.contains(&q));

    let mut s3: Set<Key> = Set::default();
    s3.insert(Key(Cell::new(1)));
    let k = s3.iter().next().unwrap();
    k.0.set(2);
    println!("key changed: {} (len {})", s3.contains(k), s3.len());
}
```

```output
derive: true
equal: true, found: false
key changed: false (len 1)
```

```notes
8 = "A CPF is a Brazilian taxpayer ID. derive generates Hash and Eq from the same field: same text, same slot."
24 = "Equal ignoring case, but the hash reads the raw text: \"Ana\" and \"ana\" are equal and land in different slots. The fix: hash to_ascii_lowercase()."
51 = "The hash changed, but the item stayed in the old hash's slot."
```

## incidente-cache.log

{{quiz:c3-incident-2}}

# __hash__ picks, __eq__ decides {track=python}

- `__hash__` picks the position; `__eq__` decides which item is the right one.
- If `a == b`, then `hash(a) == hash(b)`. The reverse doesn't hold: an equal hash is just a collision.
- A dict key is a value that doesn't change: a tuple, a `str` or a frozen dataclass.

## ideia.md

```md
# Two pieces: __hash__ and __eq__
- `__hash__` picks the position. `__eq__` decides which item of that search is the right one.
- **Contract**: if `a == b`, then `hash(a) == hash(b)`.
- With neither, **identity** applies: each new object is another key.
- Defining only `__eq__` erases `__hash__`: the object becomes **unhashable**.
- `@dataclass(frozen=True)` generates both from the fields. Without `frozen`, it generates `__eq__` and erases `__hash__`.
- Changing a field that feeds the hash after inserting leaves the item "lost".
```

```notes
2 = "Getting the direction wrong is the classic interview mistake: an equal hash doesn't force `==`."
```

```panel
kind = "flow"
title = "What get does"
steps = [
  "`get(key)`",
  "`__hash__()`",
  "`__eq__`",
  "value or `None`",
]
```

## contract.py

```python
from dataclasses import dataclass


class CpfNoHash:
    def __init__(self, n):
        self.n = n

    def __eq__(self, other):
        return self.n == other.n


@dataclass(frozen=True)
class Cpf:
    n: str


class Tag:
    def __init__(self, name):
        self.name = name

    def __eq__(self, other):
        return self.name == other.name

    def __hash__(self):
        return ord(self.name[0])


try:
    {CpfNoHash("123")}
except TypeError as error:
    print(f"no __hash__: {type(error).__name__}")
print(f"frozen dataclass: {Cpf('123') in {Cpf('123')}}")
key = Tag("a")
table = {key: 1}
key.name = "b"
print(f"key changed: {table.get(key)} (size {len(table)})")
```

```output
no __hash__: TypeError
frozen dataclass: True
key changed: None (size 1)
```

```notes
4 = "A CPF is a Brazilian taxpayer ID. The class defines `__eq__` and is left with no `__hash__`."
12 = "Generates `__eq__` and `__hash__` from the fields: same value, same position."
35 = "The hash changed, but the item stayed at the position of the old hash."
```

## incidente-cache.log

{{quiz:c3-incident-3}}

# The key compares with == {track=go}

- A map key needs ==: Go hashes what == compares, so you write no hashCode or equals.
- A struct key compares field by field; a pointer key compares the address, not the contents.
- Slices, maps and funcs can't be keys. The range order is random: sort the keys to show them.

## ideia.md

```md
# Comparable keys, random order
- A key type must support `==`. The runtime hashes what `==` compares: you write no hash function.
- A **struct** key compares field by field: two equal values find the same entry.
- A **pointer** key compares addresses: a second `&CPF{...}` is another key.
- A slice, map or func key doesn't compile; inside an `any` key, it panics.
- The map keeps a copy of the key: changing your variable later doesn't move the entry.
- The `range` order is random on purpose: use `slices.Sorted(maps.Keys(m))`.
- Each map has its own random seed; for your own table, `hash/maphash` gives that defense.
```

```notes
2 = "Two keys may share a hash: the map still confirms with ==."
```

```panel
kind = "flow"
title = "What m[k] does"
steps = [
  "hash of `k` with the map's seed",
  "pick the group",
  "compare with `==`",
  "value or zero value",
]
```

## contract.go

```go
package main

import (
	"fmt"
	"maps"
	"slices"
)

type CPF struct{ Number string }

func main() {
	byValue := map[CPF]bool{{"123"}: true}
	fmt.Println("struct key:", byValue[CPF{"123"}])

	byPointer := map[*CPF]bool{&CPF{"123"}: true}
	fmt.Println("pointer key:", byPointer[&CPF{"123"}])

	stock := map[string]int{"rice": 4, "oats": 2, "beans": 7}
	fmt.Println("sorted keys:", slices.Sorted(maps.Keys(stock)))

	var boxed any = []string{"a"}
	defer func() { fmt.Println("recovered:", recover()) }()
	byAny := map[any]int{}
	byAny[boxed] = 1
}
```

```output
struct key: true
pointer key: false
sorted keys: [beans oats rice]
recovered: runtime error: hash of unhashable type []string
```

```notes
12 = "A CPF is a Brazilian taxpayer ID. Equal fields, same key."
15 = "Two separate values with the same text: the addresses differ, so the second one isn't found."
19 = "maps.Keys yields in random order; Sorted collects and orders it."
24 = "The compiler accepts any as a key; a slice inside it panics at run time."
```

## incidente-cache.log

{{quiz:c3-incident-4}}

# Same value or same object {track=js-ts}

- `Map` and `Set` compare keys with SameValueZero: primitives by value, objects by identity.
- There is no `hashCode` or `equals` to override.
- Changing an object's fields doesn't move its entry.
- To key by contents, build a primitive from the fields.

## ideia.md

```md
# Two kinds of key
- **SameValueZero** is like `===`, except that `NaN` equals `NaN`.
- Strings and numbers match by value: two equal texts are one key.
- An object matches only **itself**. Another object with the same fields is another key.
- There is no `hashCode` to write: an `equals` method changes nothing.
- The object is the key, not its fields: editing them leaves the entry findable.
- To match by contents, turn the fields into one **string**.
```

```notes
4 = "Identity, not contents."
5 = "Java asks your class; a `Map` never does."
```

```panel
kind = "flow"
title = "What get does"
steps = [
  "`get(key)`",
  "hash the key",
  "compare with SameValueZero",
  "value or `undefined`",
]
```

## contract.ts

```typescript
class Cpf {
  number: string;
  constructor(number: string) {
    this.number = number;
  }
  equals(other: Cpf): boolean {
    return this.number === other.number;
  }
}

const seen = new Set<Cpf>([new Cpf("123")]);
console.log("same fields:", seen.has(new Cpf("123")));
const byText = new Set<string>(["123"]);
console.log("same text:", byText.has(new Cpf("123").number));
const key = new Cpf("456");
const names = new Map<Cpf, string>([[key, "Ana"]]);
key.number = "789";
console.log("changed key:", names.get(key));
console.log("NaN:", new Set([NaN]).has(Number("x")));
```

```output
same fields: false
same text: true
changed key: Ana
NaN: true
```

```notes
6 = "Never called by `Set` or `Map`."
12 = "A CPF is a Brazilian taxpayer ID. Two `new` calls make two objects, so two keys."
14 = "The same number as a string is found."
18 = "The object was changed after the insert, and the entry is still found."
```

## incidente-cache.log

{{quiz:c3-incident-5}}

# hashCode picks the slot, equals decides {track=kotlin}

- hashCode() picks the slot; equals(), which `==` calls, decides which entry in the slot is the key.
- Equal objects must have the same hashCode. The reverse doesn't hold: an equal hash is just a collision.
- A `data class` generates both from the properties in its constructor.
- A key that changes its hash after the put gets lost in the map.

## ideia.md

```md
# Two methods, one contract
- `map[k]` calls `k.hashCode()` to pick the slot, then `equals` on what is in it.
- **Contract**: `a == b` implies `a.hashCode() == b.hashCode()`. Override one, override the other.
- A `data class` writes both from its **constructor** properties.
- It is only as good as each property's `equals`.
- A plain `class` that overrides neither uses identity: two objects with the same fields are two keys.
- A key should not change while it is in the map: prefer `val` and read-only types.
```

```notes
3 = "Why both together? equals alone never runs if the two objects land in different slots."
5 = "`data class` compares what you listed between the parentheses, one by one."
```

## contract.kt

```kotlin
class CpfNoHash(val n: String) {
    override fun equals(other: Any?) =
        other is CpfNoHash && other.n == n
}

data class Cpf(val n: String)

fun main() {
    val plain = hashSetOf(CpfNoHash("123"))
    println("no hashCode: ${CpfNoHash("123") in plain}")

    val data = hashSetOf(Cpf("123"))
    println("data class: ${Cpf("123") in data}")

    val key = mutableListOf("a")
    val map = HashMap<List<String>, Int>()
    map[key] = 1
    key.add("b")
    println("key changed: ${map[key]} (size ${map.size})")
}
```

```output
no hashCode: false
data class: true
key changed: null (size 1)
```

```notes
6 = "A CPF is a Brazilian taxpayer ID. The data class generates equals and hashCode from its constructor properties: same n, same slot."
10 = "Without hashCode, the identity one applies: the two instances land in different slots, and equals doesn't even run."
18 = "The list's hash changed, but the item stayed in the old hash's slot."
```

## incidente-cache.log

{{quiz:c3-incident-6}}

# The key is an int or a string {track=php}

- An array takes only int or string keys, and they compare by value.
- Before storing, the array may cast a key: `"8"` and `8` end up as one entry.
- An object as a key throws TypeError. SplObjectStorage takes objects, by identity.
- To find by content, build a string from fields that don't change.

## ideia.md

```md
# Two kinds of key
- **Array**: int or string. Equal value, same entry.
- **Cast**: `"8"` and `8` are one key.
- **SplObjectStorage** and **WeakMap**: each object is its own key, even with equal fields.
- Key by content: a string such as zip, a separator, weight.
- A key that changes later is not found by its new value.
```

```panel
kind = "flow"
title = "What $map[$key] does"
steps = [
  "int or string",
  "hash",
  "equal key",
  "value",
]
```

## contract.php

```php
<?php

declare(strict_types=1);

final class Cpf
{
    public function __construct(public string $n)
    {
    }
}

$seen = new SplObjectStorage();
$seen[new Cpf("123")] = true;
echo "object: ", isset($seen[new Cpf("123")]) ? "found" : "missing", "\n";

/** @var array<int|string, bool> $byNumber */
$byNumber = [];
$byNumber[new Cpf("123")->n] = true;
echo "field: ", isset($byNumber["123"]) ? "found" : "missing", "\n";

try {
    // @phpstan-ignore-next-line (on purpose: shows the TypeError)
    $byNumber[new Cpf("123")] = true;
} catch (TypeError $e) {
    echo $e->getMessage(), "\n";
}
```

```output
object: missing
field: found
Cannot access offset of type Cpf on array
```

```notes
14 = "Two equal objects, two keys: the second `new` is another one."
```

## incidente-cache.log

{{quiz:c3-incident-7}}

# std::hash picks the bucket, == decides {track=c-cpp}

- `std::hash` picks the bucket; `==` decides which item there is the right one.
- Keys equal by `==` must have the same hash. The reverse doesn't hold: an equal hash is just a collision.
- A type of yours needs `==` and a hash: a `std::hash` specialization or a hasher given to the map. Without them it doesn't compile.
- The key is `const` in the map, what it points to isn't: changing what the hash reads is undefined behavior.

## ideia.md

```md
# Two pieces: hash and ==
- `std::hash<T>` picks the bucket. `==` decides which item in it is the right one.
- **Contract**: equal keys have the same hash. The reverse doesn't hold.
- No `std::hash` and no hasher of your own: the map **doesn't compile**. `operator==` can be `= default`.
- A pointer key is hashed and compared by **address**.
- Changing what the hash reads after the insert is undefined behavior; in practice, the search fails.
```

```panel
kind = "flow"
title = "What find does"
steps = [
  "`find(key)`",
  "`std::hash`",
  "`==`",
  "item or `end()`",
]
```

## contract.cpp

```cpp
#include <cstddef>
#include <functional>
#include <memory>
#include <print>
#include <string>
#include <unordered_map>
#include <unordered_set>
#include <vector>

struct Cpf {
    std::string n;
    bool operator==(const Cpf&) const = default;
};

template <> struct std::hash<Cpf> {
    std::size_t operator()(const Cpf& c) const { return std::hash<std::string>{}(c.n); }
};

using Tags = std::shared_ptr<std::vector<std::string>>;

struct ContentHash {
    std::size_t operator()(const Tags& t) const {
        std::size_t h = 0;
        for (const std::string& s : *t) {
            h = h * 31 + std::hash<std::string>{}(s);
        }
        return h;
    }
};

struct ContentEq {
    bool operator()(const Tags& a, const Tags& b) const { return *a == *b; }
};

int main() {
    std::unordered_set<std::shared_ptr<Cpf>> by_address;
    by_address.insert(std::make_shared<Cpf>("123"));
    std::println("pointer key: {}", by_address.contains(std::make_shared<Cpf>("123")));

    std::unordered_set<Cpf> by_value;
    by_value.insert(Cpf{"123"});
    std::println("value key: {}", by_value.contains(Cpf{"123"}));

    Tags key = std::make_shared<std::vector<std::string>>(1, "a");
    std::unordered_map<Tags, int, ContentHash, ContentEq> tags;
    tags.emplace(key, 1);
    key->push_back("b");
    std::println("key changed: {} (size {})", tags.contains(key), tags.size());
}
```

```output
pointer key: false
value key: true
key changed: false (size 1)
```

```notes
16 = "`std::hash<Cpf>` reuses the string's hash: same `n`, same bucket."
38 = "Two `make_shared` calls give two addresses, whatever `n` holds."
47 = "Undefined behavior; here the hash changed and the search missed the item."
```

## incidente-cache.log

{{quiz:c3-incident-8}}

# Seen it, count and cache

- Three uses solve almost everything: "seen it?" with HashSet, "how many?" with merge, and cache.
- First unique character: I count in one pass and scan the String in the other, because the HashMap keeps no order. O(n) time, O(k) space.
- LRU is a HashMap key → node plus a doubly linked list by use; in Java, LinkedHashMap with accessOrder true.
- With accessOrder true, get writes: shared between threads, it needs a lock or a cache library.

## ideia.md

```md
# Three uses that solve almost everything
- **Seen it?** `Set.add` returns `false` if it was already there: dedupes message ids in one step.
- **How many?** `HashMap` with `merge`: each key adds 1 in its own slot.
- **Cache**: key → ready-made result. With a bounded size, someone has to go out.
- **LRU** (Least Recently Used): the one used longest ago goes out.
- LRU = `HashMap` key → node + a doubly linked list by use: get and put in O(1).
- The map hands over the node; the list knows which one is the oldest. Built into Java: `LinkedHashMap` with `accessOrder` true.
```

```notes
2 = "A one-vote-per-voter check is payment idempotency: keep the key you already processed."
7 = "With accessOrder true, each get moves the entry to the end; removeEldestEntry says when to delete the oldest."
```

```panel
kind = "list"
title = "In production"
items = [
  "An in-memory `HashSet` vanishes on restart and doesn't hold across instances: a unique constraint in the database, or Redis with a TTL.",
  "Cache shared between threads: Caffeine with `maximumSize`.",
]
```

## Uses.java

```java
import java.util.*;

public class Uses {
    static int firstUnique(String s) {
        Map<Character, Integer> count =
            new HashMap<>();
        for (char c : s.toCharArray())
            count.merge(c, 1, Integer::sum);
        for (int i = 0; i < s.length(); i++)
            if (count.get(s.charAt(i)) == 1)
                return i;
        return -1;
    }

    public static void main(String[] a) {
        var seen = new HashSet<String>();
        var ids = List.of("m1", "m2", "m3", "m2");
        for (String id : ids)
            if (!seen.add(id))
                System.out.println(
                    "duplicate: " + id);

        String s = "aabbcdc";
        int i = firstUnique(s);
        System.out.println("1st unique: '"
            + s.charAt(i) + "' at index " + i);
    }
}
```

```output
duplicate: m2
1st unique: 'd' at index 5
```

```notes
5 = "Lowercase only? An int[26] indexed by c - 'a' is a hash table whose function is the letter itself."
8 = "Adds 1 in the key's slot, or creates it with 1."
9 = "The HashMap keeps no order: the String is what gives the order."
```

```rust name=uses.rs
use std::collections::{HashMap, HashSet};

fn first_unique(s: &str) -> Option<usize> {
    let mut count: HashMap<char, u32> = HashMap::new();
    for c in s.chars() {
        *count.entry(c).or_insert(0) += 1;
    }
    s.chars().position(|c| count[&c] == 1)
}

fn main() {
    let mut seen = HashSet::new();
    for id in ["m1", "m2", "m3", "m2"] {
        if !seen.insert(id) {
            println!("duplicate: {id}");
        }
    }

    let s = "aabbcdc";
    let i = first_unique(s).unwrap();
    println!("1st unique: '{}' at index {i}", s.chars().nth(i).unwrap());
}
```

```output
duplicate: m2
1st unique: 'd' at index 5
```

```notes
4 = "Lowercase only? An int[26] indexed by c - 'a' is a hash table whose function is the letter itself."
6 = "Adds 1 in the key's slot, or creates it with 1."
8 = "The HashMap keeps no order: the String is what gives the order."
```

```python name=uses.py
def first_unique(s):
    count = {}
    for c in s:
        count[c] = count.get(c, 0) + 1
    for i, c in enumerate(s):
        if count[c] == 1:
            return i
    return -1


seen = set()
for message in ["m1", "m2", "m3", "m2"]:
    if message in seen:
        print(f"duplicate: {message}")
    seen.add(message)

s = "aabbcdc"
i = first_unique(s)
print(f"1st unique: '{s[i]}' at index {i}")
```

```output
duplicate: m2
1st unique: 'd' at index 5
```

```notes
4 = "Adds 1 at the letter's position, or creates it with 1. `collections.Counter` does this for you."
5 = "The dict keeps insertion order, but the string is what gives the index."
```

```go name=uses.go
package main

import "fmt"

// index of the first character that appears once, or -1
func firstUnique(s string) int {
	count := map[rune]int{}
	for _, c := range s {
		count[c]++
	}
	for i, c := range s {
		if count[c] == 1 {
			return i
		}
	}
	return -1
}

func main() {
	seen := map[string]bool{}
	for _, id := range []string{"m1", "m2", "m3", "m2"} {
		if seen[id] {
			fmt.Println("duplicate:", id)
		}
		seen[id] = true
	}

	s := "aabbcdc"
	i := firstUnique(s)
	fmt.Printf("1st unique: '%c' at index %d\n", s[i], i)
}
```

```output
duplicate: m2
1st unique: 'd' at index 5
```

```notes
7 = "Only lowercase? A [26]int indexed by c - 'a' is a hash table whose function is the letter itself."
9 = "A missing key reads as 0, so ++ adds 1 in the slot or creates it with 1."
11 = "The map keeps no order: the string is what gives the order."
```

```typescript name=uses.ts
function firstUnique(text: string): number {
  const count = new Map<string, number>();
  for (const c of text) count.set(c, (count.get(c) ?? 0) + 1);
  return [...text].findIndex((c) => count.get(c) === 1);
}

const seen = new Set<string>();
for (const id of ["m1", "m2", "m3", "m2"]) {
  if (seen.has(id)) console.log(`duplicate: ${id}`);
  seen.add(id);
}

const text = "aabbcdc";
const i = firstUnique(text);
console.log(`1st unique: '${text[i]}' at index ${i}`);
```

```output
duplicate: m2
1st unique: 'd' at index 5
```

```notes
3 = "Adds 1 to the letter, or starts it at 1. A `Map` iterates in insertion order."
4 = "The string gives the index you have to return."
```

```kotlin name=uses.kt
fun firstUnique(s: String): Int {
    val count = s.groupingBy { it }.eachCount()
    return s.indexOfFirst { count[it] == 1 }
}

fun main() {
    val seen = mutableSetOf<String>()
    for (id in listOf("m1", "m2", "m3", "m2"))
        if (!seen.add(id)) println("duplicate: $id")

    val s = "aabbcdc"
    val i = firstUnique(s)
    println("1st unique: '${s[i]}' at index $i")
}
```

```output
duplicate: m2
1st unique: 'd' at index 5
```

```notes
1 = "Lowercase only? An IntArray(26) indexed by c - 'a' is a hash table whose function is the letter itself."
2 = "Adds 1 in the key's slot, or creates it with 1."
3 = "Walks the String, not the map: the text is what gives the order."
```

```php name=uses.php
<?php

declare(strict_types=1);

function firstUnique(string $s): int
{
    $count = [];
    foreach (str_split($s) as $c) {
        $count[$c] = ($count[$c] ?? 0) + 1;
    }
    for ($i = 0; $i < strlen($s); $i++) {
        if ($count[$s[$i]] === 1) {
            return $i;
        }
    }
    return -1;
}

$seen = [];
foreach (["m1", "m2", "m3", "m2"] as $id) {
    if (isset($seen[$id])) {
        echo "duplicate: $id\n";
    }
    $seen[$id] = true;
}

$s = "aabbcdc";
$i = firstUnique($s);
echo "1st unique: '{$s[$i]}' at index $i\n";
```

```output
duplicate: m2
1st unique: 'd' at index 5
```

```notes
9 = "Adds 1 in the key's slot, or creates it with 1."
21 = "isset goes by the hash: one lookup, however many ids there are."
```

```cpp name=uses.cpp
#include <cstddef>
#include <print>
#include <string>
#include <unordered_map>
#include <unordered_set>
#include <vector>

std::size_t first_unique(const std::string& s) {
    std::unordered_map<char, int> count;
    for (char c : s) {
        ++count[c];
    }
    for (std::size_t i = 0; i < s.size(); ++i) {
        if (count[s[i]] == 1) {
            return i;
        }
    }
    return std::string::npos;
}

int main() {
    std::unordered_set<std::string> seen;
    std::vector<std::string> ids = {"m1", "m2", "m3", "m2"};
    for (const std::string& id : ids) {
        if (!seen.insert(id).second) {
            std::println("duplicate: {}", id);
        }
    }

    std::string s = "aabbcdc";
    std::size_t i = first_unique(s);
    std::println("1st unique: '{}' at index {}", s[i], i);
}
```

```output
duplicate: m2
1st unique: 'd' at index 5
```

```notes
13 = "A second pass, in the string's order, finds the first with count 1."
25 = "`insert(...).second` is false when the id was already in the set."
```

## armadilha.java

{{quiz:c4-trap-1}}

# Deeper: what the interviewer digs into

- The HashMap mixes h ^ (h >>> 16) and indexes with (n - 1) & hash, which only looks at the low bits.
- If the attacker picks the keys and the hash is public, they force collisions: I limit the input and use a secret seed and tree slots.
- With several instances, a shared cache with a TTL; when splitting across nodes, consistent hashing or slots, never hash % n.

## ideia.md

```md
# From hashCode to index
- The object hands over `hashCode()`, a 32-bit int.
- The HashMap XORs (eXclusive OR) the upper half with the lower one: `h ^ (h >>> 16)`.
- Slots always come in powers of 2; the index is `(n - 1) & hash`.
- Without the mixing, hashCodes that only change in the upper bits all collide.
```

```notes
4 = "16 slots: n - 1 = 15 = 1111 in binary. Only the 4 low bits count."
```

```panel
kind = "table"
title = "Two hashCodes, 16 slots"
caption = "The packed slot's tree descends well with Comparable keys (String, Integer). Without that, it may go back to walking many nodes."
header = ["hashCode", "no mixing", "with mixing"]
rows = [
  ["`0x00010000`", "slot 0", "slot 1"],
  ["`0x00020000`", "slot 0", "slot 2"],
]
```

## incidente-flood.log

{{quiz:c5-incident-1}}

## ModVsRing.java

```java
import java.util.*;

public class ModVsRing {
    // spreads the bits (MurmurHash3)
    static int mix(String s) {
        int h = s.hashCode();
        h ^= h >>> 16; h *= 0x85ebca6b;
        h ^= h >>> 13; h *= 0xc2b2ae35;
        return h ^ (h >>> 16);
    }

    static int mod(String k, int n) {
        return Math.floorMod(mix(k), n);
    }

    // 100 points per server on the ring
    static TreeMap<Integer, Integer> ring(int n) {
        var r = new TreeMap<Integer, Integer>();
        for (int node = 0; node < n; node++)
            for (int v = 0; v < 100; v++)
                r.put(mix(node + "#" + v), node);
        return r;
    }

    static int onRing(TreeMap<Integer, Integer> r,
                      String k) {
        var e = r.ceilingEntry(mix(k));
        if (e == null) e = r.firstEntry();
        return e.getValue();
    }

    public static void main(String[] args) {
        var r4 = ring(4);
        var r5 = ring(5);
        int n = 10_000, byMod = 0, byRing = 0;
        for (int i = 0; i < n; i++) {
            String k = "order:" + i;
            if (mod(k, 4) != mod(k, 5)) byMod++;
            if (onRing(r4, k) != onRing(r5, k))
                byRing++;
        }
        System.out.println("4 -> 5 nodes, "
            + n + " keys");
        System.out.println("% n : " + byMod
            + " change node");
        System.out.println("ring: " + byRing
            + " change node");
    }
}
```

```output
4 -> 5 nodes, 10000 keys
% n : 7912 change node
ring: 2196 change node
```

```notes
27 = "ceilingEntry is the \"next one clockwise\": the same TreeMap from ch. 1. Past the end, it wraps to the start."
```

```rust name=mod_vs_ring.rs
use std::collections::BTreeMap;

// spreads the bits (MurmurHash3)
fn mix(s: &str) -> u32 {
    let mut h = s.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}

// 100 points per server on the ring
fn ring(n: u32) -> BTreeMap<u32, u32> {
    let mut r = BTreeMap::new();
    for node in 0..n {
        for v in 0..100 {
            r.insert(mix(&format!("{node}#{v}")), node);
        }
    }
    r
}

fn on_ring(r: &BTreeMap<u32, u32>, k: &str) -> u32 {
    let e = r.range(mix(k)..).next().or_else(|| r.iter().next());
    *e.unwrap().1
}

fn main() {
    let (r4, r5) = (ring(4), ring(5));
    let n = 10_000;
    let (mut by_mod, mut by_ring) = (0, 0);
    for i in 0..n {
        let k = format!("order:{i}");
        if (mix(&k) as i32).rem_euclid(4) != (mix(&k) as i32).rem_euclid(5) {
            by_mod += 1;
        }
        if on_ring(&r4, &k) != on_ring(&r5, &k) {
            by_ring += 1;
        }
    }
    println!("4 -> 5 nodes, {n} keys");
    println!("% n : {by_mod} change node");
    println!("ring: {by_ring} change node");
}
```

```output
4 -> 5 nodes, 10000 keys
% n : 7912 change node
ring: 2196 change node
```

```notes
25 = "range(h..) is the \"next one clockwise\": the same ordered map from ch. 1. Past the end, it wraps to the start."
```

```python name=mod_vs_ring.py
from bisect import bisect_left


# Java's hashCode and the MurmurHash3 mixer
def mix(s):
    h = 0
    for c in s:
        h = (31 * h + ord(c)) & 0xFFFFFFFF
    h ^= h >> 16
    h = (h * 0x85EBCA6B) & 0xFFFFFFFF
    h ^= h >> 13
    h = (h * 0xC2B2AE35) & 0xFFFFFFFF
    h ^= h >> 16
    return h - 2**32 if h >= 2**31 else h


# 100 points per server on the ring
def ring(n):
    owner = {mix(f"{node}#{v}"): node for node in range(n) for v in range(100)}
    return sorted(owner), owner


def on_ring(r, k):
    points, owner = r
    i = bisect_left(points, mix(k)) % len(points)
    return owner[points[i]]


r4, r5 = ring(4), ring(5)
n, by_mod, by_ring = 10_000, 0, 0
for i in range(n):
    k = f"order:{i}"
    by_mod += mix(k) % 4 != mix(k) % 5
    by_ring += on_ring(r4, k) != on_ring(r5, k)

print(f"4 -> 5 nodes, {n} keys")
print(f"% n : {by_mod} change node")
print(f"ring: {by_ring} change node")
```

```output
4 -> 5 nodes, 10000 keys
% n : 7912 change node
ring: 2196 change node
```

```notes
14 = "Back to a signed 32-bit int, as in Java: the order on the ring stays the same."
25 = "This is the next one clockwise. Past the end, the `%` wraps to the start."
```

```go name=mod_vs_ring.go
package main

import (
	"fmt"
	"slices"
)

// spreads the bits (MurmurHash3)
func mix(s string) uint32 {
	var h uint32
	for i := range len(s) {
		h = h*31 + uint32(s[i])
	}
	h ^= h >> 16
	h *= 0x85ebca6b
	h ^= h >> 13
	h *= 0xc2b2ae35
	return h ^ (h >> 16)
}

type Ring struct {
	points []uint32 // sorted
	owner  map[uint32]int
}

// 100 points per server on the ring
func newRing(n int) Ring {
	r := Ring{owner: map[uint32]int{}}
	for node := range n {
		for v := range 100 {
			p := mix(fmt.Sprintf("%d#%d", node, v))
			r.points = append(r.points, p)
			r.owner[p] = node
		}
	}
	slices.Sort(r.points)
	return r
}

func (r Ring) lookup(k string) int {
	i, _ := slices.BinarySearch(r.points, mix(k))
	return r.owner[r.points[i%len(r.points)]]
}

func main() {
	r4, r5 := newRing(4), newRing(5)
	const n = 10_000
	byMod, byRing := 0, 0
	for i := range n {
		k := fmt.Sprintf("order:%d", i)
		if mix(k)%4 != mix(k)%5 {
			byMod++
		}
		if r4.lookup(k) != r5.lookup(k) {
			byRing++
		}
	}
	fmt.Println("4 -> 5 nodes,", n, "keys")
	fmt.Println("% n :", byMod, "change node")
	fmt.Println("ring:", byRing, "change node")
}
```

```output
4 -> 5 nodes, 10000 keys
% n : 7955 change node
ring: 2196 change node
```

```notes
41 = "BinarySearch on the sorted slice gives the \"next one clockwise\". Past the end, % wraps to the start."
```

```typescript name=mod-vs-ring.ts
// spreads the bits (MurmurHash3)
function mix(text: string): number {
  let h = 0;
  for (const c of text) h = (Math.imul(h, 31) + c.charCodeAt(0)) | 0;
  h ^= h >>> 16;
  h = Math.imul(h, 0x85ebca6b);
  h ^= h >>> 13;
  h = Math.imul(h, 0xc2b2ae35);
  return h ^ (h >>> 16);
}

const mod = (key: string, n: number) => ((mix(key) % n) + n) % n;

// 100 points per server on the ring
function ring(n: number): (key: string) => number {
  const owner = new Map<number, number>();
  for (let node = 0; node < n; node++)
    for (let v = 0; v < 100; v++) owner.set(mix(`${node}#${v}`), node);
  const points = [...owner.keys()].sort((a, b) => a - b);
  return (key) => {
    const h = mix(key);
    let low = 0, high = points.length;
    while (low < high) {
      const mid = (low + high) >> 1;
      if (points[mid] < h) low = mid + 1;
      else high = mid;
    }
    return owner.get(points[low % points.length])!;
  };
}

const [four, five] = [ring(4), ring(5)];
let byMod = 0, byRing = 0;
for (let i = 0; i < 10_000; i++) {
  const key = `order:${i}`;
  if (mod(key, 4) !== mod(key, 5)) byMod++;
  if (four(key) !== five(key)) byRing++;
}
console.log("4 -> 5 nodes, 10000 keys");
console.log(`% n : ${byMod} change node`);
console.log(`ring: ${byRing} change node`);
```

```output
4 -> 5 nodes, 10000 keys
% n : 7912 change node
ring: 2196 change node
```

```notes
4 = "`Math.imul` multiplies as 32-bit integers, and `| 0` keeps the result in 32 bits."
23 = "A binary search for the \"next one clockwise\". Past the end, `%` wraps to the start."
```

```kotlin name=mod_vs_ring.kt
import java.util.TreeMap

// spreads the bits (MurmurHash3)
fun mix(s: String): Int {
    var h = s.hashCode()
    h = h xor (h ushr 16)
    h *= 0x85ebca6b.toInt()
    h = h xor (h ushr 13)
    h *= 0xc2b2ae35.toInt()
    return h xor (h ushr 16)
}

fun mod(key: String, n: Int) = mix(key).mod(n)

// 100 points per server on the ring
fun ring(n: Int) = TreeMap<Int, Int>().apply {
    for (node in 0..<n)
        for (v in 0..<100) put(mix("$node#$v"), node)
}

fun onRing(ring: TreeMap<Int, Int>, key: String): Int {
    val e = ring.ceilingEntry(mix(key)) ?: ring.firstEntry()
    return e.value
}

fun main() {
    val r4 = ring(4)
    val r5 = ring(5)
    val keys = List(10_000) { "order:$it" }
    val byMod = keys.count { mod(it, 4) != mod(it, 5) }
    val byRing = keys.count { onRing(r4, it) != onRing(r5, it) }
    println("4 -> 5 nodes, ${keys.size} keys")
    println("% n : $byMod change node")
    println("ring: $byRing change node")
}
```

```output
4 -> 5 nodes, 10000 keys
% n : 7912 change node
ring: 2196 change node
```

```notes
22 = "ceilingEntry is the \"next one clockwise\": the same TreeMap from ch. 1. Past the end, it wraps to the start."
```

```php name=mod_vs_ring.php
<?php

declare(strict_types=1);

// 32-bit multiply without overflowing PHP's int
function mul32(int $a, int $b): int
{
    $high = ($a * ($b >> 16)) & 0xFFFF;
    return ($a * ($b & 0xFFFF) + ($high << 16)) & 0xFFFFFFFF;
}

// Java's hashCode and the MurmurHash3 mixer
function mix(string $s): int
{
    $h = 0;
    foreach (str_split($s) as $c) {
        $h = (31 * $h + ord($c)) & 0xFFFFFFFF;
    }
    $h = mul32($h ^ ($h >> 16), 0x85ebca6b);
    $h = mul32($h ^ ($h >> 13), 0xc2b2ae35);
    return $h ^ ($h >> 16);
}

// signed 32-bit, then the remainder, as Java's floorMod
function mod(string $key, int $n): int
{
    $h = mix($key);
    $signed = $h >= 2 ** 31 ? $h - 2 ** 32 : $h;
    return ($signed % $n + $n) % $n;
}

// 100 points per server on the ring
/** @return array{list<int>, array<int, int>} */
function ring(int $n): array
{
    $owner = [];
    for ($node = 0; $node < $n; $node++) {
        for ($v = 0; $v < 100; $v++) {
            $owner[mix("$node#$v")] = $node;
        }
    }
    ksort($owner);
    return [array_keys($owner), $owner];
}

/** @param array{list<int>, array<int, int>} $ring */
function onRing(array $ring, string $key): int
{
    [$points, $owner] = $ring;
    $point = mix($key);
    $lo = 0;
    $hi = count($points);
    while ($lo < $hi) { // first point >= the key's
        $mid = ($lo + $hi) >> 1;
        if ($points[$mid] < $point) {
            $lo = $mid + 1;
        } else {
            $hi = $mid;
        }
    }
    return $owner[$points[$lo % count($points)]];
}

$r4 = ring(4);
$r5 = ring(5);
$n = 10_000;
$byMod = $byRing = 0;
for ($i = 0; $i < $n; $i++) {
    $key = "order:$i";
    $byMod += (int) (mod($key, 4) !== mod($key, 5));
    $byRing += (int) (onRing($r4, $key) !== onRing($r5, $key));
}
echo "4 -> 5 nodes, $n keys\n";
echo "% n : $byMod change node\n";
echo "ring: $byRing change node\n";
```

```output
4 -> 5 nodes, 10000 keys
% n : 7912 change node
ring: 2196 change node
```

```notes
6 = "PHP's int has 64 bits and turns into float past its limit: multiply in two halves."
53 = "The first point at or after the key is the \"next one clockwise\". Past the end, it wraps to the start."
```

```cpp name=mod_vs_ring.cpp
#include <cstdint>
#include <map>
#include <print>
#include <string>

// Java's String.hashCode, to compare the same keys
std::uint32_t java_hash(const std::string& s) {
    std::uint32_t h = 0;
    for (unsigned char c : s) {
        h = 31 * h + c;
    }
    return h;
}

// spreads the bits (MurmurHash3)
std::int32_t mix(const std::string& s) {
    std::uint32_t h = java_hash(s);
    h ^= h >> 16;
    h *= 0x85ebca6b;
    h ^= h >> 13;
    h *= 0xc2b2ae35;
    return static_cast<std::int32_t>(h ^ (h >> 16));
}

int mod(const std::string& k, int n) { return ((mix(k) % n) + n) % n; }

// 100 points per server on the ring
std::map<std::int32_t, int> ring(int n) {
    std::map<std::int32_t, int> r;
    for (int node = 0; node < n; ++node) {
        for (int v = 0; v < 100; ++v) {
            r[mix(std::to_string(node) + "#" + std::to_string(v))] = node;
        }
    }
    return r;
}

int on_ring(const std::map<std::int32_t, int>& r, const std::string& k) {
    auto e = r.lower_bound(mix(k));
    if (e == r.end()) {
        e = r.begin();
    }
    return e->second;
}

int main() {
    auto r4 = ring(4);
    auto r5 = ring(5);
    int n = 10'000;
    int by_mod = 0;
    int by_ring = 0;
    for (int i = 0; i < n; ++i) {
        std::string k = "order:" + std::to_string(i);
        by_mod += mod(k, 4) != mod(k, 5);
        by_ring += on_ring(r4, k) != on_ring(r5, k);
    }
    std::println("4 -> 5 nodes, {} keys", n);
    std::println("% n : {} change node", by_mod);
    std::println("ring: {} change node", by_ring);
}
```

```output
4 -> 5 nodes, 10000 keys
% n : 7912 change node
ring: 2196 change node
```

```notes
10 = "The same 32-bit arithmetic as Java's `String.hashCode`."
39 = "`lower_bound` is the next point clockwise; past the end it wraps."
```

```panel
kind = "table"
title = "When a node joins or leaves"
header = ["Strategy", "Which keys change node"]
rows = [
  ["`hash % n`", "almost every key: the cache empties"],
  ["consistent hashing", "only the new node's arc of the ring"],
  ["Redis Cluster, 16,384 slots", "only the moved slots"],
]
```

```panel
kind = "list"
title = "Shared cache"
items = [
  "Several instances, one copy in each: stale data and fewer hits.",
  "Redis with a TTL and `allkeys-lru`, paying a network hop.",
  "A small local cache in front for the hot keys, if slightly stale data is acceptable.",
]
```
