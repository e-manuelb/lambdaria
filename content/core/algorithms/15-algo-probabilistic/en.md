+++
title = "Probabilistic stream structures"
npc = "Seer Bruma"
hello = [
  "I don't count every grain that falls in the tower's hourglass. There are billions.",
  "I estimate. And I know exactly which way and by how much I can be wrong.",
]
after = "If the exact fits in memory, use the exact. The mist is only for what doesn't fit."

[techniques.count-min]
name = "Count-Min Sketch"
desc = "Counts frequencies with d rows of w counters and keeps the smallest: it errs only upward, with fixed memory."

[techniques.bloom-filter]
name = "Bloom filter"
desc = "Answers \"seen it?\" with a few bits per item: the \"no\" is certain, the \"yes\" is a maybe and goes to the database to confirm."

[techniques.hyperloglog]
name = "HyperLogLog"
desc = "Estimates how many distinct with about 12 KB; to join days, merge the registers by the maximum instead of adding counts."
+++

# Counting with fixed memory: Count-Min Sketch

- Count-Min Sketch: d rows of w counters, one hash function per row. Adding puts +1 in one cell of each row; estimating takes the smallest of the d.
- Collisions only add, so it errs only upward, never downward.
- w = ⌈e/ε⌉ sets the size of the error (ε·N); d = ⌈ln(1/δ)⌉, the chance of exceeding it. ε = 0.1% and δ = 1% give 5 × 2,719 counters, about 100 KB, for a thousand or a billion keys.
- The error is absolute: invisible on heavy items, it can double the rare ones. Use it to find the heavy, not to measure the light.

## ideia.md

```md
# How many times did this show up? No keys stored
- A table of **d rows × w columns** of counters, one hash function per row.
- **Add**: +1 in the item's cell in each row. **Estimate**: the smallest of the d cells.
- Like ballot boxes with shared drawers: some hold intruders; the smallest is the most honest.
- A collision only adds: it errs **upward, never downward**.
- **w = ⌈e/ε⌉** and **d = ⌈ln(1/δ)⌉**: it exceeds ε·N (N = total events) with chance at most δ.
```

```notes
6 = "e ≈ 2.718; ln(1/0.01) ≈ 4.6, so 5 rows."
```

```panel
kind = "table"
title = "What each dimension does"
caption = "On the page: 5 × 2,719 = 13,595 counters against 47,496 keys of an exact map."
header = ["Dimension", "Effect"]
rows = [
  ["w (columns)", "size of the error: ε·N"],
  ["d (rows)", "chance δ of exceeding it"],
  ["memory", "w × d counters"],
]
```

## CountMin.java

```java
import java.util.*;

public class CountMin {
    static final int D = 3, W = 8; // 3 x 8
    static final int[] SEED = {11, 23, 47};
    static final long[][] t = new long[D][W];

    static int pos(int l, String k) {
        int h = (k.hashCode() ^ SEED[l]) * 0x9E3779B1;
        return Math.floorMod(h ^ (h >>> 15), W);
    }
    static void add(String k) {
        for (int l = 0; l < D; l++) t[l][pos(l, k)]++;
    }
    static long estimate(String k) {
        long m = Long.MAX_VALUE;
        for (int l = 0; l < D; l++)
            m = Math.min(m, t[l][pos(l, k)]);
        return m;
    }

    public static void main(String[] a) {
        String stream = "get get post get put get post"
            + " del get patch get post head opt";
        var actual = new TreeMap<String, Integer>();
        for (String k : stream.split(" ")) {
            add(k);
            actual.merge(k, 1, Integer::sum);
        }
        actual.forEach((k, v) -> System.out.printf(
            "%-6s actual %d  estimated %d%n",
            k, v, estimate(k)));
    }
}
```

```output
del    actual 1  estimated 1
get    actual 6  estimated 6
head   actual 1  estimated 4
opt    actual 1  estimated 2
patch  actual 1  estimated 1
post   actual 3  estimated 4
put    actual 1  estimated 1
```

```notes
4 = "8 columns is little on purpose: that way the collisions show up."
18 = "Every cell holds the actual count plus intruders. The smallest has the fewest."
30 = "head: actual 1, estimated 4. The rare one suffers most."
```

```rust name=count_min.rs
use std::collections::BTreeMap;

const D: usize = 3;
const W: usize = 8; // 3 x 8
const SEED: [u32; D] = [11, 23, 47];

fn pos(l: usize, k: &str) -> usize {
    let mut h: u32 = 0x811c9dc5 ^ SEED[l];
    for b in k.bytes() {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    h = h.wrapping_mul(0x9E3779B1);
    ((h ^ (h >> 15)) % W as u32) as usize
}

fn add(t: &mut [[u64; W]; D], k: &str) {
    for l in 0..D {
        t[l][pos(l, k)] += 1;
    }
}

fn estimate(t: &[[u64; W]; D], k: &str) -> u64 {
    let mut m = u64::MAX;
    for l in 0..D {
        m = m.min(t[l][pos(l, k)]);
    }
    m
}

fn main() {
    let stream = "get get post get put get post del get patch get post head opt";
    let mut t = [[0u64; W]; D];
    let mut actual = BTreeMap::new();
    for k in stream.split(' ') {
        add(&mut t, k);
        *actual.entry(k).or_insert(0) += 1;
    }
    for (k, v) in &actual {
        println!("{:<6} actual {}  estimated {}", k, v, estimate(&t, k));
    }
}
```

```output
del    actual 1  estimated 2
get    actual 6  estimated 7
head   actual 1  estimated 1
opt    actual 1  estimated 1
patch  actual 1  estimated 2
post   actual 3  estimated 3
put    actual 1  estimated 1
```

```notes
4 = "8 columns is little on purpose: that way the collisions show up."
25 = "Every cell holds the actual count plus intruders. The smallest has the fewest."
39 = "del: actual 1, estimated 2. The rare one suffers most: +1 doubles its count."
```

```python name=count_min.py
from collections import Counter
from hashlib import blake2b

D, W = 3, 8  # 3 x 8
SEED = [19, 20, 21]  # one per row
table = [[0] * W for _ in range(D)]


def cell(row, key):
    # hash() of a str changes on each run; blake2b does not
    digest = blake2b(key.encode(), salt=bytes([SEED[row]])).digest()
    return int.from_bytes(digest[:4]) % W


def add(key):
    for row, counters in enumerate(table):
        counters[cell(row, key)] += 1


def estimate(key):
    return min(counters[cell(row, key)]
               for row, counters in enumerate(table))


stream = ("get get post get put get post"
          " del get patch get post head opt").split()
for key in stream:
    add(key)
for key, n in sorted(Counter(stream).items()):
    print(f"{key:<6} actual {n}  estimated {estimate(key)}")
```

```output
del    actual 1  estimated 1
get    actual 6  estimated 6
head   actual 1  estimated 1
opt    actual 1  estimated 1
patch  actual 1  estimated 1
post   actual 3  estimated 3
put    actual 1  estimated 4
```

```notes
4 = "Only 8 columns, so collisions show."
21 = "The smallest cell has the fewest intruders."
30 = "put: the rare one suffers."
```

```go name=count_min.go
package main

import (
	"crypto/sha256"
	"encoding/binary"
	"fmt"
	"maps"
	"slices"
	"strings"
)

const d, w = 3, 8 // 3 x 8

var seed = [d]byte{5, 17, 41}
var t [d][w]uint64

func pos(l int, k string) int {
	// maphash seeds change every run; sha256 doesn't
	sum := sha256.Sum256(append([]byte{seed[l]}, k...))
	return int(binary.BigEndian.Uint32(sum[:]) % w)
}

func add(k string) {
	for l := range d {
		t[l][pos(l, k)]++
	}
}

func estimate(k string) uint64 {
	m := t[0][pos(0, k)]
	for l := 1; l < d; l++ {
		m = min(m, t[l][pos(l, k)])
	}
	return m
}

func main() {
	stream := "get get post get put get post" +
		" del get patch get post head opt"
	actual := map[string]uint64{}
	for k := range strings.FieldsSeq(stream) {
		add(k)
		actual[k]++
	}
	for _, k := range slices.Sorted(maps.Keys(actual)) {
		fmt.Printf("%-6s actual %d  estimated %d\n",
			k, actual[k], estimate(k))
	}
}
```

```output
del    actual 1  estimated 1
get    actual 6  estimated 6
head   actual 1  estimated 2
opt    actual 1  estimated 1
patch  actual 1  estimated 2
post   actual 3  estimated 3
put    actual 1  estimated 1
```

```notes
12 = "Only 8 columns, so collisions show."
32 = "The smallest cell has the fewest intruders."
46 = "head: actual 1, estimated 2."
```

```typescript name=count-min.ts
import { createHash } from "node:crypto";

const DEPTH = 3, WIDTH = 8; // 3 x 8
const rows = Array.from(
  { length: DEPTH }, () => new Uint32Array(WIDTH));

// one hash function per row: the row number goes into the digest
const column = (row: number, key: string): number =>
  createHash("sha256").update(`${row}:${key}`)
    .digest().readUInt32BE(0) % WIDTH;

function add(key: string): void {
  rows.forEach((counters, row) =>
    counters[column(row, key)]++);
}

const estimate = (key: string): number =>
  Math.min(...rows.map(
    (counters, row) => counters[column(row, key)]));

const stream = ("get get post get put get post" +
  " del get patch get post head opt").split(" ");
const actual = new Map<string, number>();
for (const key of stream) {
  add(key);
  actual.set(key, (actual.get(key) ?? 0) + 1);
}
for (const [key, n] of [...actual].sort()) {
  console.log(`${key.padEnd(6)} actual ${n}  estimated ${estimate(key)}`);
}
```

```output
del    actual 1  estimated 3
get    actual 6  estimated 6
head   actual 1  estimated 1
opt    actual 1  estimated 1
patch  actual 1  estimated 1
post   actual 3  estimated 3
put    actual 1  estimated 1
```

```notes
3 = "Only 8 columns, so collisions show."
19 = "The smallest cell has the fewest intruders."
29 = "del: actual 1, estimated 3."
```

```kotlin name=count_min.kt
const val D = 3
const val W = 8 // 3 x 8
val SEEDS = intArrayOf(11, 23, 47)
val table = Array(D) { LongArray(W) }

fun pos(row: Int, key: String): Int {
    val h = (key.hashCode() xor SEEDS[row]) * 0x9E3779B1.toInt()
    return (h xor (h ushr 15)).mod(W)
}

fun add(key: String) {
    for (row in 0 until D) table[row][pos(row, key)]++
}

fun estimate(key: String): Long =
    (0 until D).minOf { table[it][pos(it, key)] }

fun main() {
    val stream = "get get post get put get post" +
        " del get patch get post head opt"
    val keys = stream.split(" ")
    keys.forEach(::add)
    val actual = keys.groupingBy { it }.eachCount()
    for ((key, n) in actual.toSortedMap())
        println("%-6s actual %d  estimated %d"
            .format(key, n, estimate(key)))
}
```

```output
del    actual 1  estimated 1
get    actual 6  estimated 6
head   actual 1  estimated 4
opt    actual 1  estimated 2
patch  actual 1  estimated 1
post   actual 3  estimated 4
put    actual 1  estimated 1
```

```notes
2 = "8 columns is little on purpose: that way the collisions show up."
16 = "Every cell holds the actual count plus intruders. The smallest has the fewest."
25 = "head: actual 1, estimated 4. The rare one suffers most."
```

```panel
kind = "bars"
title = "Error on the page (1 million hits)"
caption = "The same absolute error, about 100 extra. Opposite weights."
unit = "%"
items = [
  { label = "route-0", value = 0.1, color = "ok", text = "87,342 → 87,445 (+0.1%)" },
  { label = "route-1000", value = 98.0, color = "erro", text = "103 → 204 (+98%)" },
]
```

## incidente-ratelimit.log

{{quiz:c1-incident-1}}

# The most frequent in an endless stream

- With a finite list, the top-k is exact: the HashMap counts and a min-heap of size k keeps the k largest, in O(n log k).
- In an endless stream the HashMap grows without limit: I bound time with windows and space with Space-Saving, or with Count-Min and a heap.
- Space-Saving: k counters. A new item with no free slot removes the smallest (m) and enters with m + 1, noting m as the error. count − error ≤ actual ≤ count.
- Every item above N/k is on the board. To show a top 10, I use hundreds of counters.
- Local top-ks don't add up: the route that is 11th on every machine can be 1st overall. I merge the whole summaries and take the top only at the end.

## ideia.md

```md
# Top-k: from exact to stream
- **Finite list**: a HashMap counts, a min-heap of size k keeps the k largest. O(n log k).
- **Endless stream**: the HashMap grows without limit. A window bounds the time; **Space-Saving** bounds the space.
- It is a board with k spots: whoever is on it gets a tally mark on each request.
- New and no free spot: the one with the smallest count m leaves, and the new one enters with **m + 1**, error noted as m.
- **Guarantee**: every item above N/k is on the board. Below that, the long tail misleads.
```

```notes
2 = "With several machines, a central node joins the summaries. The top cut counts only at the end: whoever is 11th everywhere vanishes from the local lists."
5 = "Inheriting m + 1 is pessimistic on purpose: a heavy item that arrives late doesn't get stuck behind the old ones."
```

```panel
kind = "bars"
title = "Top 10 right out of 1 million hits (page)"
caption = "With 20, passing items inherited counts and rose to the top."
items = [
  { label = "20 counters", value = 5.0, color = "erro", text = "5 of 10 · N/k = 50,000" },
  { label = "200 counters", value = 10.0, color = "ok", text = "10 of 10 · N/k = 5,000" },
]
```

## SpaceSaving.java

```java
import java.util.*;

public class SpaceSaving {
    static final int K = 3; // spots on the board
    // item -> {count, error}
    static Map<String, long[]> c = new HashMap<>();

    static void add(String x) {
        long[] v = c.get(x);
        if (v != null) { v[0]++; return; }
        if (c.size() < K) {
            c.put(x, new long[]{1, 0});
            return;
        }
        String smallest = null;
        long min = Long.MAX_VALUE;
        for (var e : c.entrySet())
            if (e.getValue()[0] < min) {
                min = e.getValue()[0];
                smallest = e.getKey();
            }
        c.remove(smallest);
        c.put(x, new long[]{min + 1, min});
    }

    public static void main(String[] a) {
        String stream = "coffee bread coffee juice coffee bread"
            + " coffee juice coffee bread coffee"
            + " cake pie tea";
        var actual = new HashMap<String, Integer>();
        for (String x : stream.split(" ")) {
            add(x);
            actual.merge(x, 1, Integer::sum);
        }
        c.forEach((x, v) -> System.out.printf(
            "%-6s %d (error ≤ %d) · actual %d%n",
            x, v[0], v[1], actual.get(x)));
    }
}
```

```output
tea    4 (error ≤ 3) · actual 1
coffee 6 (error ≤ 0) · actual 6
pie    4 (error ≤ 3) · actual 1
```

```notes
23 = "pie entered with 4 and error 3: the actual count lies between 4 − 3 = 1 and 4."
```

```rust name=space_saving.rs
use std::collections::BTreeMap;

const K: usize = 3; // spots on the board

// item -> (count, error)
fn add(c: &mut BTreeMap<String, (u64, u64)>, x: &str) {
    if let Some(v) = c.get_mut(x) {
        v.0 += 1;
        return;
    }
    if c.len() < K {
        c.insert(x.to_string(), (1, 0));
        return;
    }
    let mut smallest = String::new();
    let mut min = u64::MAX;
    for (k, v) in c.iter() {
        if v.0 < min {
            min = v.0;
            smallest = k.clone();
        }
    }
    c.remove(&smallest);
    c.insert(x.to_string(), (min + 1, min));
}

fn main() {
    let stream = "coffee bread coffee juice coffee bread coffee juice coffee bread coffee cake pie tea";
    let mut c = BTreeMap::new();
    let mut actual: BTreeMap<&str, u64> = BTreeMap::new();
    for x in stream.split(' ') {
        add(&mut c, x);
        *actual.entry(x).or_insert(0) += 1;
    }
    for (x, v) in &c {
        println!("{:<6} {} (error <= {}) - actual {}", x, v.0, v.1, actual[x.as_str()]);
    }
}
```

```output
coffee 6 (error <= 0) - actual 6
pie    4 (error <= 3) - actual 1
tea    4 (error <= 3) - actual 1
```

```notes
24 = "pie entered with 4 and error 3: the actual count lies between 4 − 3 = 1 and 4."
```

```python name=space_saving.py
from collections import Counter

K = 3  # spots on the board
board = {}  # item -> (count, error)


def add(item):
    if item in board:
        count, error = board[item]
        board[item] = (count + 1, error)
    elif len(board) < K:
        board[item] = (1, 0)
    else:
        smallest = min(board, key=lambda x: board[x][0])
        low, _ = board.pop(smallest)
        board[item] = (low + 1, low)


stream = ("coffee bread coffee juice coffee bread"
          " coffee juice coffee bread coffee"
          " cake pie tea").split()
for item in stream:
    add(item)
actual = Counter(stream)
for item, (count, error) in sorted(board.items()):
    print(f"{item:<6} {count} (error <= {error})"
          f" - actual {actual[item]}")
```

```output
coffee 6 (error <= 0) - actual 6
pie    4 (error <= 3) - actual 1
tea    4 (error <= 3) - actual 1
```

```notes
16 = "pie entered with 4 and error 3: the actual count lies between 4 − 3 = 1 and 4."
```

```go name=space_saving.go
package main

import (
	"cmp"
	"fmt"
	"slices"
	"strings"
)

const k = 3 // spots on the board

type spot struct {
	item       string
	count, err int
}

// a slice, not a map: ties break the same way every run
var board []spot

func add(x string) {
	for i := range board {
		if board[i].item == x {
			board[i].count++
			return
		}
	}
	if len(board) < k {
		board = append(board, spot{item: x, count: 1})
		return
	}
	low := 0
	for i, s := range board {
		if s.count < board[low].count {
			low = i
		}
	}
	m := board[low].count
	board[low] = spot{item: x, count: m + 1, err: m}
}

func main() {
	stream := "coffee bread coffee juice coffee bread" +
		" coffee juice coffee bread coffee" +
		" cake pie tea"
	actual := map[string]int{}
	for x := range strings.FieldsSeq(stream) {
		add(x)
		actual[x]++
	}
	slices.SortFunc(board, func(a, b spot) int {
		return cmp.Compare(a.item, b.item)
	})
	for _, s := range board {
		fmt.Printf("%-6s %d (error <= %d) - actual %d\n",
			s.item, s.count, s.err, actual[s.item])
	}
}
```

```output
coffee 6 (error <= 0) - actual 6
pie    4 (error <= 3) - actual 1
tea    4 (error <= 3) - actual 1
```

```notes
38 = "pie entered with 4 and error 3: the actual count lies between 4 − 3 = 1 and 4."
```

```typescript name=space-saving.ts
const SPOTS = 3; // spots on the board

type Tally = { count: number; error: number };
const board = new Map<string, Tally>();

function add(item: string): void {
  const tally = board.get(item);
  if (tally) {
    tally.count++;
  } else if (board.size < SPOTS) {
    board.set(item, { count: 1, error: 0 });
  } else {
    // the smallest leaves; its count becomes the newcomer's error
    const [smallest, { count }] = [...board]
      .reduce((low, next) =>
        next[1].count < low[1].count ? next : low);
    board.delete(smallest);
    board.set(item, { count: count + 1, error: count });
  }
}

const stream = ("coffee bread coffee juice coffee bread" +
  " coffee juice coffee bread coffee" +
  " cake pie tea").split(" ");
stream.forEach(add);
const actual = Map.groupBy(stream, (item) => item);
for (const [item, { count, error }] of [...board].sort()) {
  console.log(`${item.padEnd(6)} ${count} (error ≤ ${error})` +
    ` · actual ${actual.get(item)?.length}`);
}
```

```output
coffee 6 (error ≤ 0) · actual 6
pie    4 (error ≤ 3) · actual 1
tea    4 (error ≤ 3) · actual 1
```

```notes
18 = "pie entered with 4 and error 3: the actual count lies between 4 − 3 = 1 and 4."
```

```kotlin name=space_saving.kt
const val K = 3 // spots on the board

class Tally(var count: Long, val error: Long = 0)

val board = HashMap<String, Tally>()

fun add(item: String) {
    val tally = board[item]
    when {
        tally != null -> tally.count++
        board.size < K -> board[item] = Tally(1)
        else -> {
            // the smallest leaves; its count becomes the error
            val (smallest, low) = board.entries
                .minBy { it.value.count }
            board.remove(smallest)
            board[item] = Tally(low.count + 1, low.count)
        }
    }
}

fun main() {
    val stream = ("coffee bread coffee juice coffee bread" +
        " coffee juice coffee bread coffee" +
        " cake pie tea").split(" ")
    stream.forEach(::add)
    val actual = stream.groupingBy { it }.eachCount()
    for ((item, tally) in board)
        println("%-6s %d (error ≤ %d) · actual %d".format(
            item, tally.count, tally.error, actual[item]))
}
```

```output
tea    4 (error ≤ 3) · actual 1
coffee 6 (error ≤ 0) · actual 6
pie    4 (error ≤ 3) · actual 1
```

```notes
17 = "pie entered with 4 and error 3: the actual count lies between 4 − 3 = 1 and 4."
```

```panel
kind = "list"
title = "Who has the guarantee"
items = [
  "N = 14 and k = 3: N/k ≈ 4.7.",
  "`coffee` (6) is above 4.7: guaranteed, and exact.",
  "`bread` (3) is not above it: it left, and passing items took the board.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# A fair sample without knowing the size

- Reservoir sampling (algorithm R): I keep the first k; the i-th item, counting from 1, enters with chance k/i in place of a randomly drawn one.
- At the end, each item is in the sample with exact chance k/n, without knowing n, in one pass and with O(k) memory.
- Proof: it enters with k/i, survives each following item j with (j−1)/j, and the product gives k/n.
- Used for samples of logs, traces and rows for analysis. A sample counts nothing: it doesn't replace a summary.

## ideia.md

```md
# 10 photos from a trip with no end date
- Keep the first k. At photo i, roll a die with i faces: if it shows 1 to k, the photo replaces the one at that position.
- The i-th item enters with chance **k/i**: at the start almost all, at the end it's rare.
- At the end, each one has chance **k/n**, without knowing n. One pass, **O(k)** memory.
- Used for: samples of logs, traces and rows for analysis.
```

```panel
kind = "flow"
title = "The proof"
steps = [
  "enters: k/i",
  "survives i+1: i/(i+1)",
  "... n: (n−1)/n",
  "product: k/n",
]
```

## Reservoir.java

```java
import java.util.*;

public class Reservoir {
    // k uniform items from a stream of n items
    static int[] reservoir(int n, int k,
                           Random r) {
        int[] res = new int[k];
        for (int i = 0; i < n; i++) {
            if (i < k) res[i] = i;
            else {
                int j = r.nextInt(i + 1);
                if (j < k) res[j] = i;
            }
        }
        return res;
    }

    public static void main(String[] a) {
        var r = new Random(2026);
        long[] times = new long[100];
        for (int i = 0; i < 200_000; i++)
            for (int x : reservoir(100, 10, r))
                times[x]++;
        System.out.println("expected: 20000 each");
        System.out.println("min: " + Arrays
            .stream(times).min().getAsLong());
        System.out.println("max: " + Arrays
            .stream(times).max().getAsLong());
        System.out.println("1st item: " + times[0]
            + " · last: " + times[99]);
    }
}
```

```output
expected: 20000 each
min: 19652
max: 20297
1st item: 19893 · last: 20032
```

```notes
11 = "i starts at 0: drawing among i + 1 positions is the same as k/i counting from 1."
29 = "The 1st and the last have the same chance: that is what \"uniform\" means."
```

```rust name=reservoir.rs
// pseudo-random generator with a fixed seed (xorshift64)
struct Generator(u64);

impl Generator {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    // integer in 0..n
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

// k uniform items from a stream of n items
fn reservoir(n: usize, k: usize, r: &mut Generator) -> Vec<usize> {
    let mut res = vec![0; k];
    for i in 0..n {
        if i < k {
            res[i] = i;
        } else {
            let j = r.below(i + 1);
            if j < k {
                res[j] = i;
            }
        }
    }
    res
}

fn main() {
    let mut r = Generator(2026);
    let mut times = [0u64; 100];
    for _ in 0..200_000 {
        for x in reservoir(100, 10, &mut r) {
            times[x] += 1;
        }
    }
    println!("expected: 20000 each");
    println!("min: {}", times.iter().min().unwrap());
    println!("max: {}", times.iter().max().unwrap());
    println!("1st item: {} - last: {}", times[0], times[99]);
}
```

```output
expected: 20000 each
min: 19705
max: 20327
1st item: 20186 - last: 20095
```

```notes
24 = "i starts at 0: drawing among i + 1 positions is the same as k/i counting from 1."
44 = "The 1st and the last have the same chance: that is what \"uniform\" means."
```

```python name=reservoir.py
import random
from collections import Counter
from itertools import islice


def reservoir(stream, k, rng):
    """k uniform items from a stream of unknown size"""
    items = iter(stream)
    sample = list(islice(items, k))
    for i, item in enumerate(items, start=k):
        j = rng.randrange(i + 1)
        if j < k:
            sample[j] = item
    return sample


rng = random.Random(2026)
times = Counter()
for _ in range(20_000):
    times.update(reservoir(range(100), 10, rng))
print("expected: 2000 each")
print("min:", min(times.values()))
print("max:", max(times.values()))
print(f"1st item: {times[0]} - last: {times[99]}")
```

```output
expected: 2000 each
min: 1904
max: 2116
1st item: 1947 - last: 2003
```

```notes
11 = "i starts at 0: drawing among i + 1 positions is the same as k/i counting from 1."
24 = "The 1st and the last have the same chance: that is what \"uniform\" means."
```

```go name=reservoir.go
package main

import (
	"fmt"
	"math/rand/v2"
	"slices"
)

// k uniform items from a stream of n items
func reservoir(n, k int, r *rand.Rand) []int {
	res := make([]int, k)
	for i := range n {
		if i < k {
			res[i] = i
		} else if j := r.IntN(i + 1); j < k {
			res[j] = i
		}
	}
	return res
}

func main() {
	r := rand.New(rand.NewPCG(2026, 0))
	var times [100]int
	for range 200_000 {
		for _, x := range reservoir(100, 10, r) {
			times[x]++
		}
	}
	fmt.Println("expected: 20000 each")
	fmt.Println("min:", slices.Min(times[:]))
	fmt.Println("max:", slices.Max(times[:]))
	fmt.Println("1st item:", times[0], "- last:", times[99])
}
```

```output
expected: 20000 each
min: 19604
max: 20250
1st item: 20250 - last: 19847
```

```notes
15 = "i starts at 0: drawing among i + 1 positions is the same as k/i counting from 1."
33 = "The 1st and the last have the same chance: that is what \"uniform\" means."
```

```typescript name=reservoir.ts
// no seeded Math.random: a small generator (mulberry32)
function generator(seed: number) {
  return (limit: number): number => { // integer in 0..limit-1
    seed = (seed + 0x6d2b79f5) | 0;
    let x = Math.imul(seed ^ (seed >>> 15), seed | 1);
    x ^= x + Math.imul(x ^ (x >>> 7), x | 61);
    return Math.floor((((x ^ (x >>> 14)) >>> 0) / 2 ** 32) * limit);
  };
}

// k uniform items from a stream, without knowing its size
function reservoir<T>(stream: Iterable<T>, k: number,
                      below: (limit: number) => number): T[] {
  const sample: T[] = [];
  let seen = 0;
  for (const item of stream) {
    if (seen < k) sample.push(item);
    else {
      const j = below(seen + 1);
      if (j < k) sample[j] = item;
    }
    seen++;
  }
  return sample;
}

const below = generator(2026);
const ids = Array.from({ length: 100 }, (_, i) => i);
const times = ids.map(() => 0);
for (let round = 0; round < 200_000; round++) {
  for (const id of reservoir(ids, 10, below)) times[id]++;
}
console.log("expected: 20000 each");
console.log("min:", Math.min(...times));
console.log("max:", Math.max(...times));
console.log(`1st item: ${times[0]} · last: ${times[99]}`);
```

```output
expected: 20000 each
min: 19750
max: 20325
1st item: 19750 · last: 20013
```

```notes
19 = "Drawing among seen + 1 is k/i from 1."
36 = "The 1st and the last have the same chance: that is what \"uniform\" means."
```

```kotlin name=reservoir.kt
import java.util.Random

// k uniform items from a stream of n items
fun reservoir(n: Int, k: Int, r: Random): IntArray {
    val sample = IntArray(k) { it } // the first k go in
    for (i in k until n) {
        val j = r.nextInt(i + 1)
        if (j < k) sample[j] = i
    }
    return sample
}

fun main() {
    val r = Random(2026)
    val times = LongArray(100)
    repeat(200_000) {
        for (x in reservoir(100, 10, r)) times[x]++
    }
    println("expected: 20000 each")
    println("min: ${times.min()}")
    println("max: ${times.max()}")
    println("1st item: ${times.first()} · last: ${times.last()}")
}
```

```output
expected: 20000 each
min: 19652
max: 20297
1st item: 19893 · last: 20032
```

```notes
7 = "i starts at k: drawing among i + 1 positions is the same as k/i counting from 1."
22 = "The 1st and the last have the same chance: that is what \"uniform\" means."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Which structure, and whether the exact fits

- I choose by the question: "seen it?" is Bloom; "how many distinct?", HyperLogLog; "how many times?", Count-Min; "which are the most frequent?", Space-Saving; "a sample", reservoir.
- Bloom filter: the "no" is certain; the "yes" is a maybe and goes to the database. A standard filter can't remove: I rebuild it from the database.
- HyperLogLog: about 12 KB per key in Redis, error of ~0.8%. I join days by the maximum of each register (PFMERGE), never by adding counts.
- I decide by the math: if the exact fits (2 million counters are tens of MB), I use the exact, which has no error to explain.

## ideia.md

```md
# Choose by the question, decide by the math
- The question picks the structure (table alongside).
- **Bloom**: the "no" is certain; the "yes" is a maybe, and goes to the database to confirm.
- **HyperLogLog**: ~12 KB per key, any volume. Merges by the maximum of each register.
- The memory math decides: a probabilistic structure is for when the exact **doesn't fit**.
```

```notes
3 = "~10 bits per item for a 1% false positive. Clearing a bit would erase other names, so rebuild."
4 = "In Redis: PFADD, PFCOUNT, PFMERGE."
```

```panel
kind = "table"
title = "Choose by the question"
header = ["Question", "Structure", "Memory", "How it errs"]
rows = [
  ["\"Seen it?\"", "Bloom", "~10 bits per item", "false positive; never false negative"],
  ["\"How many times?\"", "Count-Min", "d × w counters", "only upward, up to ε·N"],
  ["\"The most frequent?\"", "Space-Saving", "k counters", "inflates; above N/k is guaranteed"],
  ["\"How many distinct?\"", "HyperLogLog", "~12 KB", "~0.8%, in both directions"],
  ["\"A sample\"", "reservoir", "k items", "it's a sample, not a summary"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## incidente-repasse.txt

{{quiz:c4-incident-1}}

# Deeper: what the interviewer digs into

- Top 10 URLs at 1 million events/s: per window, Space-Saving with hundreds of counters or Count-Min with a heap; one summary per node, merged at the center; error ~N/k, checked in batch, offline.
- Merging: Count-Min adds cell by cell (same d, w and seeds), Space-Saving adds counts and errors, HyperLogLog takes the maximum, Bloom does a bitwise OR.
- If an item's count − error is above the 11th's count, it is guaranteed in the top 10; the rest is uncertain. The empirical check is the exact count of one window, offline.
- Caffeine's W-TinyLFU decides who enters the cache with a 4-bit Count-Min, halved from time to time. Redis Stack ships CMS, TOPK and BF ready-made.

## Merge.java

```java
import java.util.*;

public class Merge {
    static final int D = 3, W = 8;

    static class CountMin {
        final long[][] t = new long[D][W];
        final int[] seed = new int[D];
        CountMin(long seedValue) {
            var r = new Random(seedValue);
            for (int l = 0; l < D; l++)
                seed[l] = r.nextInt() | 1;
        }
        int pos(int l, String k) {
            int h = k.hashCode() * seed[l];
            h ^= h >>> 16; h *= 0x45d9f3b;
            return Math.floorMod(h ^ (h >>> 16), W);
        }
        void add(String k) {
            for (int l = 0; l < D; l++)
                t[l][pos(l, k)]++;
        }
        long estimate(String k) {
            long m = Long.MAX_VALUE;
            for (int l = 0; l < D; l++)
                m = Math.min(m, t[l][pos(l, k)]);
            return m;
        }
        void merge(CountMin o) {
            for (int l = 0; l < D; l++)
                for (int c = 0; c < W; c++)
                    t[l][c] += o.t[l][c];
        }
    }

    public static void main(String[] a) {
        String[] stream = ("home search home pay"
            + " home login search home cart"
            + " home search pay home help")
            .split(" ");
        var single = new CountMin(1);
        var m1 = new CountMin(1); // machine 1
        var m2 = new CountMin(1); // machine 2
        var m2x = new CountMin(2); // another seed
        for (int i = 0; i < stream.length; i++) {
            single.add(stream[i]);
            if (i % 2 == 0) m1.add(stream[i]);
            else {
                m2.add(stream[i]);
                m2x.add(stream[i]);
            }
        }
        var same = new CountMin(1);
        same.merge(m1); same.merge(m2);
        var skewed = new CountMin(1);
        skewed.merge(m1); skewed.merge(m2x);
        System.out.println(
            "route  single same other");
        for (String k : List.of("home", "search",
                "pay", "help"))
            System.out.printf("%-6s %5d %6d %6d%n", k,
                single.estimate(k), same.estimate(k),
                skewed.estimate(k));
    }
}
```

```output
route  single same other
home       6      6      6
search     3      3      2
pay        2      2      0
help       1      1      0
```

```notes
32 = "It only holds with the same d, the same w and the same hash functions."
44 = "Seed 2, other hash functions: the sum joins cells that don't correspond, and pay drops from 2 to 0."
```

```rust name=merge.rs
const D: usize = 3;
const W: usize = 8;

struct CountMin {
    t: [[u64; W]; D],
    seed: [u32; D],
}

impl CountMin {
    fn new(seed_value: u64) -> Self {
        let mut s = seed_value;
        let mut seed = [0u32; D];
        for x in seed.iter_mut() {
            // LCG: each seed generates other hash functions
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *x = (s >> 32) as u32 | 1;
        }
        CountMin { t: [[0; W]; D], seed }
    }
    fn pos(&self, l: usize, k: &str) -> usize {
        let mut h: u32 = 0;
        for b in k.bytes() {
            h = h.wrapping_mul(31).wrapping_add(b as u32);
        }
        h = h.wrapping_mul(self.seed[l]);
        h ^= h >> 16;
        h = h.wrapping_mul(0x45d9f3b);
        ((h ^ (h >> 16)) % W as u32) as usize
    }
    fn add(&mut self, k: &str) {
        for l in 0..D {
            let p = self.pos(l, k);
            self.t[l][p] += 1;
        }
    }
    fn estimate(&self, k: &str) -> u64 {
        let mut m = u64::MAX;
        for l in 0..D {
            m = m.min(self.t[l][self.pos(l, k)]);
        }
        m
    }
    fn merge(&mut self, o: &CountMin) {
        for l in 0..D {
            for c in 0..W {
                self.t[l][c] += o.t[l][c];
            }
        }
    }
}

fn main() {
    let stream: Vec<&str> = "home search home pay home login search home cart home search pay home help"
        .split(' ')
        .collect();
    let mut single = CountMin::new(1);
    let mut m1 = CountMin::new(1); // machine 1
    let mut m2 = CountMin::new(1); // machine 2
    let mut m2x = CountMin::new(2); // another seed
    for (i, k) in stream.iter().enumerate() {
        single.add(k);
        if i % 2 == 0 {
            m1.add(k);
        } else {
            m2.add(k);
            m2x.add(k);
        }
    }
    let mut same = CountMin::new(1);
    same.merge(&m1);
    same.merge(&m2);
    let mut skewed = CountMin::new(1);
    skewed.merge(&m1);
    skewed.merge(&m2x);
    println!("route  single same other");
    for k in ["home", "search", "pay", "help"] {
        println!(
            "{:<6} {:>5} {:>6} {:>6}",
            k,
            single.estimate(k),
            same.estimate(k),
            skewed.estimate(k)
        );
    }
}
```

```output
route  single same other
home       7      7      7
search     3      3      3
pay        2      2      0
help       1      1      0
```

```notes
46 = "It only holds with the same d, the same w and the same hash functions."
74 = "Seed 2, other hash functions: the sum joins cells that don't correspond, and pay drops from 2 to 0."
```

```python name=merge.py
from hashlib import blake2b

D, W = 3, 8


class CountMin:
    def __init__(self, seed):
        self.seed = seed  # picks the hash functions
        self.table = [[0] * W for _ in range(D)]

    def cell(self, row, key):
        salt = bytes([self.seed, row])
        digest = blake2b(key.encode(), salt=salt).digest()
        return int.from_bytes(digest[:4]) % W

    def add(self, key):
        for row, counters in enumerate(self.table):
            counters[self.cell(row, key)] += 1

    def estimate(self, key):
        return min(counters[self.cell(row, key)]
                   for row, counters in enumerate(self.table))

    def merge(self, other):
        for mine, theirs in zip(self.table, other.table):
            mine[:] = [a + b for a, b in zip(mine, theirs)]


stream = ("home search home pay home login search"
          " home cart home search pay home help").split()
single = CountMin(1)
m1, m2 = CountMin(1), CountMin(1)  # two machines
m2x = CountMin(2)  # another seed
for key in stream:
    single.add(key)
for key in stream[::2]:
    m1.add(key)
for key in stream[1::2]:
    m2.add(key)
    m2x.add(key)

same, skewed = CountMin(1), CountMin(1)
same.merge(m1)
same.merge(m2)
skewed.merge(m1)
skewed.merge(m2x)
print("route  single same other")
for key in ["home", "search", "pay", "help"]:
    print(f"{key:<6} {single.estimate(key):>5}"
          f" {same.estimate(key):>6} {skewed.estimate(key):>6}")
```

```output
route  single same other
home       6      6      4
search     3      3      3
pay        2      2      0
help       2      2      0
```

```notes
26 = "It only holds with the same d, the same w and the same hash functions."
33 = "Seed 2, other hash functions: the sum joins cells that don't correspond, and pay drops from 2 to 0."
```

```go name=merge.go
package main

import (
	"crypto/sha256"
	"encoding/binary"
	"fmt"
	"strings"
)

const d, w = 3, 8

type countMin struct {
	seed byte // picks the hash functions
	t    [d][w]uint64
}

func (c *countMin) pos(l int, k string) int {
	key := append([]byte{c.seed, byte(l)}, k...)
	sum := sha256.Sum256(key)
	return int(binary.BigEndian.Uint32(sum[:]) % w)
}

func (c *countMin) add(k string) {
	for l := range d {
		c.t[l][c.pos(l, k)]++
	}
}

func (c *countMin) estimate(k string) uint64 {
	m := c.t[0][c.pos(0, k)]
	for l := 1; l < d; l++ {
		m = min(m, c.t[l][c.pos(l, k)])
	}
	return m
}

func (c *countMin) merge(o *countMin) {
	for l := range d {
		for i := range w {
			c.t[l][i] += o.t[l][i]
		}
	}
}

func main() {
	stream := strings.Fields("home search home pay" +
		" home login search home cart" +
		" home search pay home help")
	single := &countMin{seed: 3}
	m1 := &countMin{seed: 3}  // machine 1
	m2 := &countMin{seed: 3}  // machine 2
	m2x := &countMin{seed: 6} // another seed
	for i, k := range stream {
		single.add(k)
		if i%2 == 0 {
			m1.add(k)
		} else {
			m2.add(k)
			m2x.add(k)
		}
	}
	same := &countMin{seed: 3}
	same.merge(m1)
	same.merge(m2)
	skewed := &countMin{seed: 3}
	skewed.merge(m1)
	skewed.merge(m2x)
	fmt.Println("route  single same other")
	for _, k := range []string{"home", "search", "pay", "help"} {
		fmt.Printf("%-6s %5d %6d %6d\n", k,
			single.estimate(k), same.estimate(k),
			skewed.estimate(k))
	}
}
```

```output
route  single same other
home       6      6      4
search     3      3      2
pay        2      2      0
help       1      1      0
```

```notes
37 = "It only holds with the same d, the same w and the same hash functions."
52 = "Seed 6, other hash functions: the sum joins cells that don't correspond, and pay drops from 2 to 0."
```

```typescript name=merge.ts
import { createHash } from "node:crypto";

const DEPTH = 3, WIDTH = 8;

class CountMin {
  readonly rows = Array.from({ length: DEPTH },
    () => new Array<number>(WIDTH).fill(0));
  readonly seed: number; // picks the hash functions
  constructor(seed: number) { this.seed = seed; }

  #column(row: number, key: string): number {
    return createHash("sha256").update(`${this.seed}:${row}:${key}`)
      .digest().readUInt32BE(0) % WIDTH;
  }
  add(key: string): void {
    this.rows.forEach((cells, row) =>
      cells[this.#column(row, key)]++);
  }
  estimate(key: string): number {
    return Math.min(...this.rows.map(
      (c, row) => c[this.#column(row, key)]));
  }
  merge(...others: CountMin[]): this {
    for (const other of others) {
      this.rows.forEach((cells, row) =>
        other.rows[row].forEach((n, i) => cells[i] += n));
    }
    return this;
  }
}

const stream = ("home search home pay home login search" +
  " home cart home search pay home help").split(" ");
const single = new CountMin(3);
const m1 = new CountMin(3), m2 = new CountMin(3); // two machines
const m2x = new CountMin(9); // another seed
stream.forEach((route, i) => {
  single.add(route);
  if (i % 2 === 0) m1.add(route);
  else [m2, m2x].forEach((sketch) => sketch.add(route));
});

const same = new CountMin(3).merge(m1, m2);
const skewed = new CountMin(3).merge(m1, m2x);
console.log("route  single same other");
for (const route of ["home", "search", "pay", "help"]) {
  const [a, b, c] = [single, same, skewed]
    .map((sketch, i) => String(sketch.estimate(route)).padStart(i ? 6 : 5));
  console.log(route.padEnd(6), a, b, c);
}
```

```output
route  single same other
home       6      6      5
search     3      3      2
pay        2      2      0
help       1      1      0
```

```notes
23 = "It only holds with the same d, the same w and the same hash functions."
44 = "Seed 9, other hash functions: the sum joins cells that don't correspond, and pay drops from 2 to 0."
```

```kotlin name=merge.kt
import java.util.Random

const val D = 3
const val W = 8

class CountMin(seed: Long) {
    private val table = Array(D) { LongArray(W) }
    private val seeds = Random(seed)
        .let { r -> IntArray(D) { r.nextInt() or 1 } }

    private fun pos(row: Int, key: String): Int {
        var h = key.hashCode() * seeds[row]
        h = (h xor (h ushr 16)) * 0x45d9f3b
        return (h xor (h ushr 16)).mod(W)
    }

    fun add(key: String) {
        for (row in 0 until D) table[row][pos(row, key)]++
    }

    fun estimate(key: String): Long =
        (0 until D).minOf { table[it][pos(it, key)] }

    fun merge(other: CountMin) {
        for (row in 0 until D)
            for (col in 0 until W)
                table[row][col] += other.table[row][col]
    }
}

fun main() {
    val stream = ("home search home pay" +
        " home login search home cart" +
        " home search pay home help").split(" ")
    val single = CountMin(1)
    val m1 = CountMin(1) // machine 1
    val m2 = CountMin(1) // machine 2
    val m2x = CountMin(2) // another seed
    stream.forEachIndexed { i, route ->
        single.add(route)
        if (i % 2 == 0) {
            m1.add(route)
        } else {
            m2.add(route)
            m2x.add(route)
        }
    }
    val same = CountMin(1).apply { merge(m1); merge(m2) }
    val skewed = CountMin(1).apply { merge(m1); merge(m2x) }
    println("route  single same other")
    for (route in listOf("home", "search", "pay", "help"))
        println("%-6s %5d %6d %6d".format(route,
            single.estimate(route), same.estimate(route),
            skewed.estimate(route)))
}
```

```output
route  single same other
home       6      6      6
search     3      3      2
pay        2      2      0
help       1      1      0
```

```notes
24 = "It only holds with the same d, the same w and the same hash functions."
49 = "Seed 2, other hash functions: the sum joins cells that don't correspond, and pay drops from 2 to 0."
```

```panel
kind = "table"
title = "How each summary merges"
header = ["Structure", "How it merges", "Requires"]
rows = [
  ["Count-Min", "adds cell by cell", "same d, w and hash functions"],
  ["Space-Saving", "combines counters and errors", "final error is the sum of the errors"],
  ["HyperLogLog", "maximum per register", "same precision"],
  ["Bloom", "bitwise OR", "same size and hash functions"],
  ["local top-ks", "doesn't merge", "loses the median item everywhere"],
]
```

## incidente-validar.log

{{quiz:c5-incident-1}}

## producao.md

```md
# In production
- **Caffeine**: W-TinyLFU (LFU: Least Frequently Used) decides who enters the cache with a Count-Min of 4-bit counters.
- From time to time, it halves all the counters.
- **Redis Stack**: `CMS.INCRBY` (CMS: Count-Min Sketch), `TOPK.ADD` and `BF.ADD` (BF: Bloom filter), ready-made.
- **Rate limiting** per window: the Count-Min points out candidates for blocking.
- **Tail sampling** on traces: a cousin of sampling, which prioritizes the slow ones and those with errors.
```

```notes
3 = "Halving gives weight to the recent: what was popular yesterday doesn't hold the spot today."
```
