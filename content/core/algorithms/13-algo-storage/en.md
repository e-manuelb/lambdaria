+++
title = "B-tree, LSM-tree and skip list"
npc = "Gravedigger Tombo"
hello = [
  "In the tower's basement nothing is truly erased: you write down a tombstone.",
  "Steel cabinet or notebook? It depends on how much you write.",
]
after = "A tombstone only goes away in the right compaction. Otherwise, the dead come back."

[techniques.lsm-tombstone]
name = "Tombstone instead of delete"
desc = "In an LSM, deleting is writing a tombstone, which only goes away in the compaction that includes the oldest file."

[techniques.uuid-v7]
name = "Ordered UUIDv7 key"
desc = "Time-ordered id: nearly sequential inserts in the B-tree index, and the id stays unique and unpredictable."

[techniques.skip-list]
name = "Skip list with express lanes"
desc = "Ordered list with randomly drawn levels: expected O(log n) with no rotations, as in the Redis sorted set."
+++

# Update in place or just append

- The B-tree updates in place: it writes to the WAL, goes down to the leaf and rewrites the whole page.
- The LSM only appends: WAL and memtable; a full memtable becomes a sorted, immutable SSTable.
- Reading in an LSM is the memtable and the SSTables from newest to oldest; the first one that has the key decides.
- The B-tree favors reads and steady latency; the LSM trades random writes for sequential ones and pushes the cost onto compaction and reads.

## ideia.md

```md
# Update in place or just append
- **B-tree** is the steel cabinet: find the right folder, fix it and put it back.
- Each node is a disk page. Changing 100 bytes rewrites the whole page: a **random write**.
- First, the change goes to the **WAL** (Write-Ahead Log), to survive a crash.
- **LSM-tree** (Log-Structured Merge) is the notebook: it only appends to the end of the WAL and to the **memtable**, sorted in memory.
- A full memtable becomes an **SSTable** (Sorted String Table): a sorted, **immutable** file.
```

```notes
3 = "8 KB in PostgreSQL, 16 KB in InnoDB, hundreds of keys per page. Reading or writing goes down 3 to 4 levels."
5 = "Appending at the end is a **sequential write**: no page is looked up or rewritten."
```

```panel
kind = "table"
title = "Steel cabinet or notebook"
caption = "PostgreSQL and InnoDB are B-tree (actually B+tree). Cassandra, ScyllaDB and RocksDB are LSM."
header = ["", "B-tree", "LSM-tree"]
rows = [
  ["write", "random: rewrites the page", "sequential: log + memory"],
  ["read by key", "one descent of 3 to 4 levels", "memtable + several SSTables"],
  ["write amplification", "whole page + WAL", "rewrites at every compaction"],
  ["use when", "heavy reads, transactions", "very high writes, time series"],
]
```

## MiniLsm.java

```java
import java.util.*;

public class MiniLsm {
    static final String TOMBSTONE = "<tombstone>";
    static TreeMap<String, String> memtable =
        new TreeMap<>();
    // first in line = newest SSTable
    static Deque<Map<String, String>> sstables =
        new ArrayDeque<>();

    static void put(String k, String v) {
        memtable.put(k, v);
        if (memtable.size() == 2) { // full: flush
            sstables.addFirst(Map.copyOf(memtable));
            memtable = new TreeMap<>();
        }
    }

    static String get(String k) {
        String v = memtable.get(k);
        for (var t : sstables) { // from the newest
            if (v != null) break;
            v = t.get(k);
        }
        return TOMBSTONE.equals(v) ? null : v;
    }

    public static void main(String[] args) {
        put("a", "1"); put("b", "1");
        put("b", "2"); put("c", "1");
        put("a", TOMBSTONE); put("d", "1"); // delete a
        System.out.println("SSTables: "
            + sstables.size());
        for (String k : List.of("a", "b", "c"))
            System.out.println(k + " = " + get(k));
        System.out.println("old b still on disk: "
            + sstables.getLast().get("b"));
        // compaction: from the oldest to the newest
        var merged = new TreeMap<String, String>();
        var it = sstables.descendingIterator();
        while (it.hasNext()) merged.putAll(it.next());
        merged.values().removeIf(TOMBSTONE::equals);
        System.out.println("compacted: " + merged);
    }
}
```

```output
SSTables: 3
a = null
b = 2
c = 1
old b still on disk: 1
compacted: {b=2, c=1, d=1}
```

```notes
14 = "**Flush**: `Map.copyOf` returns an immutable map. From here on, nobody changes this SSTable."
21 = "From the newest to the oldest; the first one that has the key decides. A Bloom filter per file skips the ones that certainly do not have it."
31 = "Deleting removes nothing: it writes a tombstone. The next chapter explains why."
```

```rust name=mini_lsm.rs
use std::collections::{BTreeMap, VecDeque};

const TOMBSTONE: &str = "<tombstone>";

struct Lsm {
    memtable: BTreeMap<String, String>,
    // front = newest SSTable
    sstables: VecDeque<BTreeMap<String, String>>,
}

impl Lsm {
    fn put(&mut self, k: &str, v: &str) {
        self.memtable.insert(k.to_string(), v.to_string());
        if self.memtable.len() == 2 { // full: flush
            let full = std::mem::take(&mut self.memtable);
            self.sstables.push_front(full);
        }
    }

    fn get(&self, k: &str) -> Option<&str> {
        let mut v = self.memtable.get(k);
        for t in &self.sstables { // from the newest
            if v.is_some() {
                break;
            }
            v = t.get(k);
        }
        v.map(|s| s.as_str()).filter(|s| *s != TOMBSTONE)
    }
}

fn main() {
    let mut lsm = Lsm {
        memtable: BTreeMap::new(),
        sstables: VecDeque::new(),
    };
    lsm.put("a", "1"); lsm.put("b", "1");
    lsm.put("b", "2"); lsm.put("c", "1");
    lsm.put("a", TOMBSTONE); lsm.put("d", "1"); // delete a
    println!("SSTables: {}", lsm.sstables.len());
    for k in ["a", "b", "c"] {
        println!("{} = {:?}", k, lsm.get(k));
    }
    println!("old b still on disk: {:?}",
        lsm.sstables.back().unwrap().get("b"));
    // compaction: from the oldest to the newest
    let mut merged = BTreeMap::new();
    for t in lsm.sstables.iter().rev() {
        merged.extend(t.clone());
    }
    merged.retain(|_, v| v != TOMBSTONE);
    println!("compacted: {:?}", merged);
}
```

```output
SSTables: 3
a = None
b = Some("2")
c = Some("1")
old b still on disk: Some("1")
compacted: {"b": "2", "c": "1", "d": "1"}
```

```notes
15 = "**Flush**: `mem::take` moves the memtable into the queue and leaves an empty one in its place. From here on, nobody changes this SSTable."
22 = "From the newest to the oldest; the first one that has the key decides. A Bloom filter per file skips the ones that certainly do not have it."
39 = "Deleting removes nothing: it writes a tombstone. The next chapter explains why."
```

```python name=mini_lsm.py
from collections import deque
from types import MappingProxyType

TOMBSTONE = "<tombstone>"


class Lsm:
    def __init__(self):
        self.memtable = {}
        # front = newest SSTable
        self.sstables = deque()

    def put(self, k, v):
        self.memtable[k] = v
        if len(self.memtable) == 2:  # full: flush
            full = dict(sorted(self.memtable.items()))
            self.sstables.appendleft(MappingProxyType(full))
            self.memtable = {}

    def get(self, k):
        v = self.memtable.get(k)
        for table in self.sstables:  # from the newest
            if v is not None:
                break
            v = table.get(k)
        return None if v == TOMBSTONE else v


lsm = Lsm()
lsm.put("a", "1"); lsm.put("b", "1")
lsm.put("b", "2"); lsm.put("c", "1")
lsm.put("a", TOMBSTONE); lsm.put("d", "1")  # delete a
print("SSTables:", len(lsm.sstables))
for k in ["a", "b", "c"]:
    print(f"{k} = {lsm.get(k)}")
print("old b still on disk:", lsm.sstables[-1].get("b"))
# compaction: from the oldest to the newest
merged = {}
for table in reversed(lsm.sstables):
    merged |= table
merged = {k: v for k, v in sorted(merged.items()) if v != TOMBSTONE}
print("compacted:", merged)
```

```output
SSTables: 3
a = None
b = 2
c = 1
old b still on disk: 1
compacted: {'b': '2', 'c': '1', 'd': '1'}
```

```notes
17 = "**Flush**: `MappingProxyType` is a read-only view of a copy nobody else holds. From here on, nobody changes this SSTable."
22 = "From the newest to the oldest; the first one that has the key decides. A Bloom filter per file skips the ones that certainly do not have it."
32 = "Deleting removes nothing: it writes a tombstone. The next chapter explains why."
```

```go name=mini_lsm.go
package main

import (
	"cmp"
	"fmt"
	"maps"
	"slices"
)

const tombstone = "<tombstone>"

type entry struct{ key, val string }

type lsm struct {
	memtable map[string]string
	// first in line = newest SSTable
	sstables [][]entry
}

func (l *lsm) put(k, v string) {
	l.memtable[k] = v
	if len(l.memtable) == 2 { // full: flush
		var sst []entry
		for _, k := range slices.Sorted(maps.Keys(l.memtable)) {
			sst = append(sst, entry{k, l.memtable[k]})
		}
		l.sstables = slices.Insert(l.sstables, 0, sst)
		l.memtable = map[string]string{}
	}
}

func find(t []entry, k string) (string, bool) {
	i, ok := slices.BinarySearchFunc(t, k,
		func(e entry, k string) int {
			return cmp.Compare(e.key, k)
		})
	if !ok {
		return "", false
	}
	return t[i].val, true
}

func (l *lsm) get(k string) (string, bool) {
	v, ok := l.memtable[k]
	for _, t := range l.sstables { // from the newest
		if ok {
			break
		}
		v, ok = find(t, k)
	}
	if v == tombstone {
		return "", false
	}
	return v, ok
}

func main() {
	db := &lsm{memtable: map[string]string{}}
	ops := []entry{
		{"a", "1"}, {"b", "1"}, {"b", "2"}, {"c", "1"},
		{"a", tombstone}, {"d", "1"}, // delete a
	}
	for _, op := range ops {
		db.put(op.key, op.val)
	}
	fmt.Println("SSTables:", len(db.sstables))
	for _, k := range []string{"a", "b", "c"} {
		v, ok := db.get(k)
		fmt.Printf("%s = %q %t\n", k, v, ok)
	}
	v, _ := find(db.sstables[len(db.sstables)-1], "b")
	fmt.Println("old b still on disk:", v)
	// compaction: from the oldest to the newest
	merged := map[string]string{}
	for _, t := range slices.Backward(db.sstables) {
		for _, e := range t {
			merged[e.key] = e.val
		}
	}
	maps.DeleteFunc(merged, func(_, v string) bool {
		return v == tombstone
	})
	fmt.Println("compacted:", merged)
}
```

```output
SSTables: 3
a = "" false
b = "2" true
c = "1" true
old b still on disk: 1
compacted: map[b:2 c:1 d:1]
```

```notes
27 = "**Flush**: the memtable goes, in key order, into a new slice at the front of the list. From here on, nobody changes this SSTable."
45 = "From the newest to the oldest; the first one that has the key decides. A Bloom filter per file skips the ones that certainly do not have it."
61 = "Deleting removes nothing: it writes a tombstone. The next chapter explains why."
```

```typescript name=mini-lsm.ts
// a value nobody else can write by accident
const TOMBSTONE = Symbol("tombstone");
type Cell = string | typeof TOMBSTONE;

let memtable = new Map<string, Cell>();
// first in line = newest SSTable
const sstables: ReadonlyMap<string, Cell>[] = [];

const byKey = ([a]: [string, Cell], [b]: [string, Cell]) =>
  a < b ? -1 : 1;

function put(key: string, value: Cell): void {
  memtable.set(key, value);
  if (memtable.size < 2) return;
  // full: flush, in key order
  sstables.unshift(new Map([...memtable].sort(byKey)));
  memtable = new Map();
}

function get(key: string): string | undefined {
  let cell = memtable.get(key);
  for (const table of sstables) { // from the newest
    if (cell !== undefined) break;
    cell = table.get(key);
  }
  return cell === TOMBSTONE ? undefined : cell;
}

put("a", "1"); put("b", "1");
put("b", "2"); put("c", "1");
put("a", TOMBSTONE); put("d", "1"); // delete a
console.log("SSTables:", sstables.length);
for (const key of ["a", "b", "c"]) {
  console.log(`${key} = ${get(key)}`);
}
console.log("old b still on disk:", sstables.at(-1)?.get("b"));
// compaction: from the oldest to the newest
const merged = new Map<string, Cell>();
for (const table of sstables.toReversed()) {
  for (const [key, cell] of table) merged.set(key, cell);
}
const live = [...merged].sort(byKey)
  .filter(([, cell]) => cell !== TOMBSTONE);
console.log("compacted:", Object.fromEntries(live));
```

```output
SSTables: 3
a = undefined
b = 2
c = 1
old b still on disk: 1
compacted: { b: '2', c: '1', d: '1' }
```

```notes
16 = "**Flush**: a sorted map goes to the front. `ReadonlyMap` is only a type: `tsc` refuses writes."
22 = "Newest to oldest; the first that has the key decides. A Bloom filter skips files without it."
31 = "Deleting removes nothing: it writes a tombstone. The next chapter explains why."
```

```kotlin name=mini_lsm.kt
const val TOMBSTONE = "<tombstone>"

class Lsm {
    private var memtable = sortedMapOf<String, String>()
    // first in line = newest SSTable
    val sstables = ArrayDeque<Map<String, String>>()

    fun put(k: String, v: String) {
        memtable[k] = v
        if (memtable.size == 2) { // full: flush
            sstables.addFirst(memtable.toMap())
            memtable = sortedMapOf()
        }
    }

    fun get(k: String): String? {
        val v = memtable[k] ?: sstables
            .firstNotNullOfOrNull { it[k] } // newest first
        return v.takeIf { it != TOMBSTONE }
    }
}

fun main() {
    val db = Lsm()
    listOf(
        "a" to "1", "b" to "1", "b" to "2", "c" to "1",
        "a" to TOMBSTONE, "d" to "1", // delete a
    ).forEach { (k, v) -> db.put(k, v) }
    println("SSTables: ${db.sstables.size}")
    for (k in listOf("a", "b", "c"))
        println("$k = ${db.get(k)}")
    println("old b still on disk: ${db.sstables.last()["b"]}")
    // compaction: from the oldest to the newest
    val merged = sortedMapOf<String, String>()
    db.sstables.asReversed().forEach { merged.putAll(it) }
    merged.values.removeIf { it == TOMBSTONE }
    println("compacted: $merged")
}
```

```output
SSTables: 3
a = null
b = 2
c = 1
old b still on disk: 1
compacted: {b=2, c=1, d=1}
```

```notes
11 = "**Flush**: `toMap()` hands over a read-only copy. From here on, nobody changes this SSTable."
18 = "Memtable first, then newest to oldest: `firstNotNullOfOrNull` stops at the first SSTable that has the key. A Bloom filter per file skips the ones that certainly do not have it."
27 = "Deleting removes nothing: it writes a tombstone. The next chapter explains why."
```

# Deleting is writing a tombstone

- An SSTable does not change: updating writes the new version, deleting writes a tombstone.
- Compaction merges SSTables like the merge of merge sort and keeps the newest version of each key.
- The tombstone only goes away when the merge includes the oldest file that may have the key; before that, the old value would come back.
- Rewriting is write amplification: among write, read and space, no structure wins on all three.

## ideia.md

```md
# Deleting is writing a tombstone
- **Updating** writes the new version. The old one stays in the old SSTable.
- **Deleting** writes a **tombstone**. Whoever finds it answers "does not exist".
- **Compaction** merges SSTables like the merge of merge sort: the newest version of each key stays.
- The tombstone only goes away when the merge includes the oldest file that may have the key. Before that, the old value **comes back to life**.
- Writing the same data several times is **write amplification**: 10x to 30x is common.
```

```notes
3 = "Until compaction, the tombstone takes up space and every read of that key goes through it."
6 = "On this page's bench, 139,952 app writes became 1,490,082 records written: 10.6x."
```

```panel
kind = "flow"
title = "Where the same data is written"
steps = [
  "WAL",
  "memtable",
  "SSTable",
  "bigger SSTable",
]
```

```panel
kind = "text"
title = "The triangle"
lines = [
  "Write, read and space. The B-tree favors reads, the LSM favors writes; neither wins on all three.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-tumbas.log

{{quiz:c2-incident-1}}

# The primary key in a B-tree

- The PK index is sorted: an increasing key always lands on the rightmost leaf, hot in memory.
- UUID v4 lands on any leaf: scattered dirty pages, half-empty leaves, bad cache.
- Unpredictable client-generated id: UUIDv7, time first, or an internal bigint and a random id only in the API.
- To prove it, I compare the two keys: insert throughput, index size, cache hit rate and WAL per insert.

## ideia.md

```md
# The primary key in a B-tree
- The **PK** (Primary Key) index is sorted by the key.
- Increasing key (sequence bigint): every insert lands on the **rightmost leaf**, hot in memory.
- **UUID** (Universally Unique Identifier) v4 is random: each insert lands on **any leaf**.
- In Java, `UUID.randomUUID()` is v4. Hibernate 6's `GenerationType.UUID` is v4 by default.
- A hard-to-guess id generated on the client: **UUIDv7**, or an internal bigint and a random id only in the API.
```

```notes
6 = "UUIDv7: 48 bits of time in ms first, the rest random. Inserts nearly in order, stays unpredictable."
```

```panel
kind = "table"
title = "Where each insert lands"
header = ["", "increasing", "UUID v4"]
rows = [
  ["leaf", "the rightmost", "any one"],
  ["split", "only at the edge", "scattered, half-empty leaves"],
]
```

## Leaves.java

```java
import java.util.*;

public class Leaves {
    static final int CAP = 100; // keys/leaf

    static void insert(String name, long[] ks) {
        // smallest key of the leaf -> the leaf
        var leaves =
            new TreeMap<Long, TreeSet<Long>>();
        leaves.put(Long.MIN_VALUE, new TreeSet<>());
        var touched = new HashSet<Long>();
        int n = ks.length;
        for (int i = 0; i < n; i++) {
            long k = ks[i];
            var e = leaves.floorEntry(k);
            var f = e.getValue();
            f.add(k);
            if (i >= n - 1000)
                touched.add(e.getKey());
            if (f.size() <= CAP) continue;
            boolean edge = k == f.last()
                && f == leaves.lastEntry().getValue();
            long middle = edge ? k
                : f.stream().skip(CAP / 2)
                    .findFirst().get();
            var fresh = new TreeSet<>(f.tailSet(middle));
            f.tailSet(middle).clear();
            leaves.put(middle, fresh);
        }
        long fill = Math.round(100.0 * n
            / (leaves.size() * CAP));
        System.out.printf(
            "%-9s %4d leaves, %3d%% full,"
            + " %3d touched%n", name,
            leaves.size(), fill, touched.size());
    }

    public static void main(String[] a) {
        int n = 100_000;
        var rnd = new Random(42);
        long[] rising = new long[n];
        long[] drawn = new long[n];
        for (int i = 0; i < n; i++) {
            rising[i] = i;              // bigint, v7
            drawn[i] = rnd.nextLong(); // UUID v4
        }
        insert("rising", rising);
        insert("random", drawn);
    }
}
```

```output
rising    1000 leaves, 100% full,  11 touched
random    1462 leaves,  68% full, 723 touched
```

```notes
18 = "Leaves touched at the end: the pages that need to be in memory."
21 = "Edge split: the full leaf stays full and the new one starts with only the new key. A sequence leaves no half-empty leaf."
24 = "Middle split: two half leaves, all over the index."
45 = "Fixed seed, to repeat the output; stands for `UUID.randomUUID()`."
```

```rust name=leaves.rs
use std::collections::{BTreeMap, BTreeSet, HashSet};

const CAP: usize = 100; // keys/leaf

// fixed generator
struct Rng(u64);

impl Rng {
    fn next(&mut self, bits: u32) -> i32 {
        self.0 = (self.0.wrapping_mul(0x5DEECE66D) + 0xB) & ((1 << 48) - 1);
        (self.0 >> (48 - bits)) as i32
    }

    fn next_long(&mut self) -> i64 {
        let hi = self.next(32) as i64;
        (hi << 32).wrapping_add(self.next(32) as i64)
    }
}

fn insert(name: &str, ks: &[i64]) {
    // smallest key of the leaf -> the leaf
    let mut leaves: BTreeMap<i64, BTreeSet<i64>> = BTreeMap::new();
    leaves.insert(i64::MIN, BTreeSet::new());
    let mut touched = HashSet::new();
    let n = ks.len();
    for (i, &k) in ks.iter().enumerate() {
        let start = *leaves.range(..=k).next_back().unwrap().0;
        let last = *leaves.keys().next_back().unwrap();
        let f = leaves.get_mut(&start).unwrap();
        f.insert(k);
        if i >= n - 1000 {
            touched.insert(start);
        }
        if f.len() <= CAP {
            continue;
        }
        let edge = Some(&k) == f.iter().next_back() && start == last;
        let middle = if edge { k } else { *f.iter().nth(CAP / 2).unwrap() };
        let fresh = f.split_off(&middle);
        leaves.insert(middle, fresh);
    }
    let fill = (100.0 * n as f64 / (leaves.len() * CAP) as f64).round();
    println!("{:<9} {:4} leaves, {:3}% full, {:3} touched",
        name, leaves.len(), fill, touched.len());
}

fn main() {
    let n = 100_000;
    let mut rnd = Rng((42 ^ 0x5DEECE66D) & ((1 << 48) - 1));
    let rising: Vec<i64> = (0..n).collect(); // bigint, v7
    let drawn: Vec<i64> = (0..n).map(|_| rnd.next_long()).collect(); // UUID v4
    insert("rising", &rising);
    insert("random", &drawn);
}
```

```output
rising    1000 leaves, 100% full,  11 touched
random    1462 leaves,  68% full, 723 touched
```

```notes
32 = "Leaves touched at the end: the pages that need to be in memory."
37 = "Edge split: the full leaf stays full and the new one starts with only the new key. A sequence leaves no half-empty leaf."
38 = "Middle split: two half leaves, all over the index."
51 = "Fixed seed, to repeat the output; stands for a UUID v4."
```

```python name=leaves.py
from bisect import bisect_right, insort

CAP = 100  # keys/leaf


# fixed generator, so the output repeats
def random_longs(seed, n):
    state = seed ^ 0x5DEECE66D
    for _ in range(n):
        parts = []
        for _ in range(2):
            state = (state * 0x5DEECE66D + 0xB) % 2**48
            part = state >> 16
            parts.append(part - 2**32 if part >= 2**31 else part)
        value = (parts[0] << 32) + parts[1]
        yield (value + 2**63) % 2**64 - 2**63


def insert(name, keys):
    # smallest key of each leaf, and the leaves
    starts, leaves = [-(2**63)], [[]]
    touched = set()
    n = len(keys)
    for i, k in enumerate(keys):
        pos = bisect_right(starts, k) - 1
        leaf = leaves[pos]
        insort(leaf, k)
        if i >= n - 1000:
            touched.add(starts[pos])
        if len(leaf) <= CAP:
            continue
        edge = k == leaf[-1] and pos == len(leaves) - 1
        cut = CAP if edge else CAP // 2
        starts.insert(pos + 1, leaf[cut])
        leaves.insert(pos + 1, leaf[cut:])
        del leaf[cut:]
    fill = 100 * n / (len(leaves) * CAP)
    print(f"{name:<9} {len(leaves):4} leaves, {fill:3.0f}% full,"
          f" {len(touched):3} touched")


n = 100_000
insert("rising", range(n))  # bigint, v7
insert("random", list(random_longs(42, n)))  # UUID v4
```

```output
rising    1000 leaves, 100% full,  11 touched
random    1462 leaves,  68% full, 723 touched
```

```notes
29 = "Leaves touched at the end."
33 = "Edge split: the full leaf stays full and the new one starts with only the new key. Otherwise, a middle split leaves two half leaves."
44 = "Fixed seed, to repeat the output; stands for a UUID v4. `uuid.uuid7()` would be time-ordered, like the rising keys."
```

```go name=leaves.go
package main

import (
	"fmt"
	"math"
	"slices"
)

const CAP = 100 // keys/leaf

// fixed generator
type rng struct{ state uint64 }

func (r *rng) next() int32 {
	r.state = (r.state*0x5DEECE66D + 0xB) & (1<<48 - 1)
	return int32(r.state >> 16)
}

func (r *rng) nextLong() int64 {
	hi := int64(r.next())
	return hi<<32 + int64(r.next())
}

func insert(name string, keys []int64) {
	// each leaf and its smallest key
	starts := []int64{math.MinInt64}
	leaves := [][]int64{nil}
	touched := map[int64]bool{}
	n := len(keys)
	for i, k := range keys {
		pos, found := slices.BinarySearch(starts, k)
		if !found {
			pos--
		}
		j, _ := slices.BinarySearch(leaves[pos], k)
		leaf := slices.Insert(leaves[pos], j, k)
		leaves[pos] = leaf
		if i >= n-1000 {
			touched[starts[pos]] = true
		}
		if len(leaf) <= CAP {
			continue
		}
		edge := k == leaf[CAP] && pos == len(leaves)-1
		cut := CAP / 2
		if edge {
			cut = CAP
		}
		fresh := slices.Clone(leaf[cut:])
		starts = slices.Insert(starts, pos+1, fresh[0])
		leaves = slices.Insert(leaves, pos+1, fresh)
		leaves[pos] = leaf[:cut]
	}
	fill := 100 * float64(n) / float64(len(leaves)*CAP)
	fmt.Printf("%-9s %4d leaves, %3.0f%% full, %3d touched\n",
		name, len(leaves), fill, len(touched))
}

func main() {
	n := 100_000
	rnd := &rng{42 ^ 0x5DEECE66D}
	rising := make([]int64, n)
	drawn := make([]int64, n)
	for i := range n {
		rising[i] = int64(i)      // bigint, v7
		drawn[i] = rnd.nextLong() // UUID v4
	}
	insert("rising", rising)
	insert("random", drawn)
}
```

```output
rising    1000 leaves, 100% full,  11 touched
random    1462 leaves,  68% full, 723 touched
```

```notes
39 = "Leaves the last inserts touched."
44 = "Edge split: the full leaf stays full."
45 = "Else two half leaves."
61 = "Fixed seed; stands for v4."
```

```typescript name=leaves.ts
const CAP = 100; // keys/leaf
const MIN_KEY = -(2n ** 63n);

// fixed generator, so the output repeats
function* randomLongs(seed: bigint, n: number) {
  let state = seed ^ 0x5deece66dn;
  const next = (): bigint => {
    state = (state * 0x5deece66dn + 0xbn) % 2n ** 48n;
    return BigInt.asIntN(32, state >> 16n);
  };
  for (let i = 0; i < n; i++) {
    yield BigInt.asIntN(64, (next() << 32n) + next());
  }
}

// how many items are <= key (binary search)
function upTo(items: bigint[], key: bigint): number {
  let low = 0;
  let high = items.length;
  while (low < high) {
    const mid = (low + high) >> 1;
    if (items[mid] <= key) low = mid + 1;
    else high = mid;
  }
  return low;
}

function insert(name: string, keys: bigint[]): void {
  // smallest key of each leaf, and the leaves
  const starts = [MIN_KEY];
  const leaves: bigint[][] = [[]];
  const touched = new Set<bigint>();
  for (const [i, key] of keys.entries()) {
    const pos = upTo(starts, key) - 1;
    const leaf = leaves[pos];
    leaf.splice(upTo(leaf, key), 0, key);
    if (i >= keys.length - 1000) touched.add(starts[pos]);
    if (leaf.length <= CAP) continue;
    const edge = key === leaf.at(-1) && pos === leaves.length - 1;
    const fresh = leaf.splice(edge ? CAP : CAP / 2);
    starts.splice(pos + 1, 0, fresh[0]);
    leaves.splice(pos + 1, 0, fresh);
  }
  const count = String(leaves.length).padStart(4);
  const fill = (100 * keys.length) / (leaves.length * CAP);
  console.log(
    `${name.padEnd(9)} ${count} leaves,`,
    `${fill.toFixed(0).padStart(3)}% full,`,
    `${String(touched.size).padStart(3)} touched`,
  );
}

const n = 100_000;
const rising = Array.from({ length: n }, (_, i) => BigInt(i));
insert("rising", rising); // bigint, v7
insert("random", [...randomLongs(42n, n)]); // UUID v4
```

```output
rising    1000 leaves, 100% full,  11 touched
random    1462 leaves,  68% full, 723 touched
```

```notes
37 = "Pages that must stay in memory."
40 = "Edge split: the old leaf stays full. Else, two halves."
56 = "Stands for `crypto.randomUUID()` (v4). `crypto.randomUUIDv7()` is time-ordered."
```

```kotlin name=leaves.kt
import java.util.Random
import java.util.TreeMap
import java.util.TreeSet
import kotlin.math.roundToInt

const val CAP = 100 // keys/leaf

fun insert(name: String, keys: LongArray) {
    // smallest key of the leaf -> the leaf
    val leaves = TreeMap<Long, TreeSet<Long>>()
    leaves[Long.MIN_VALUE] = TreeSet()
    val touched = mutableSetOf<Long>()
    for ((i, k) in keys.withIndex()) {
        val (start, leaf) = leaves.floorEntry(k)
        leaf += k
        if (i >= keys.size - 1000) touched += start
        if (leaf.size <= CAP) continue
        val edge = k == leaf.last() &&
            leaf === leaves.lastEntry().value
        val middle = if (edge) k else leaf.elementAt(CAP / 2)
        leaves[middle] = TreeSet(leaf.tailSet(middle))
        leaf.tailSet(middle).clear()
    }
    val fill = (100.0 * keys.size / (leaves.size * CAP))
        .roundToInt()
    println("%-9s %4d leaves, %3d%% full, %3d touched"
        .format(name, leaves.size, fill, touched.size))
}

fun main() {
    val n = 100_000
    val rnd = Random(42)
    insert("rising", LongArray(n) { it.toLong() }) // bigint, v7
    insert("random", LongArray(n) { rnd.nextLong() }) // UUID v4
}
```

```output
rising    1000 leaves, 100% full,  11 touched
random    1462 leaves,  68% full, 723 touched
```

```notes
16 = "Leaves touched at the end: the pages that need to be in memory."
18 = "Edge split: the full leaf stays full and the new one starts with only the new key. A sequence leaves no half-empty leaf."
20 = "Middle split: two half leaves, all over the index."
32 = "Fixed seed, to repeat the output; stands for `UUID.randomUUID()`."
```

```panel
kind = "bars"
title = "Leaves touched in the last 1,000 inserts"
caption = "The random index has 46% more leaves."
items = [
  { label = "rising", value = 11.0, color = "ok" },
  { label = "random", value = 723.0, color = "erro" },
]
```

## incidente-insert.log

{{quiz:c3-incident-1}}

# Skip list: the list with express lanes

- A skip list is a sorted list with levels drawn by coin flip: half stay only at level 1, a quarter climb to level 2.
- Search moves right on the top level and goes down when it would pass the key: expected O(log n), no rotation.
- Insert only touches the new node's neighbors, which is why the concurrent version is simple.
- A sorted map with several threads in Java is ConcurrentSkipListMap; in Redis, it is the sorted set.

## ideia.md

```md
# Skip list: the list with express lanes
- Subway: you ride the express line until near the destination and get off onto the local one.
- Each node climbs a level while the coin lands heads: half stay only at level 1, a quarter climb to level 2 and stop, an eighth to level 3.
- Search: move right while the next one is smaller; go down when it would pass the key.
- About 2 × log₂ n steps: **expected O(log n)**, no rotation or rebalancing.
- Insert only touches the new node's neighboring pointers: the concurrent version stays simple.
- It is in Redis's sorted set (ZADD, ZRANGE) and in the memtable of RocksDB and Cassandra.
```

```notes
5 = "On this page's bench: 95,129 keys, 33.4 steps per search on average. Theory gives 33.1."
7 = "Range: find the start and follow level 1, which links everyone in order. Rank: each pointer stores how many nodes it skips (span); adding them gives the position."
```

```panel
kind = "flow"
title = "Search for 50"
caption = "The draw decides at which levels each node appears; the steps barely change with another seed."
steps = [
  "level 3: 10 → 40",
  "level 2: 40 → 45",
  "level 1: 45 → 50",
]
```

## Scoreboard.java

```java
import java.util.*;
import java.util.concurrent.*;

public class Scoreboard {
    public static void main(String[] a) {
        // points -> player, always in order
        var board = new ConcurrentSkipListMap<
            Integer, String>();
        var plays = Map.of("ana", 870,
            "bia", 640, "caio", 910, "davi", 455,
            "eva", 780, "fabio", 720, "gil", 505);
        try (var ex = Executors
                .newVirtualThreadPerTaskExecutor()) {
            plays.forEach((name, pts) -> ex.submit(
                () -> board.put(pts, name)));
        } // close() waits for all the threads

        var top = board.descendingMap()
            .entrySet().stream().limit(3).toList();
        System.out.println("top 3: " + top);
        System.out.println("600 to 800: "
            + board.subMap(600, true, 800, true));
        System.out.println("below 600: "
            + board.headMap(600));
        System.out.println("1st above 700: "
            + board.ceilingKey(700));
    }
}
```

```output
top 3: [910=caio, 870=ana, 780=eva]
600 to 800: {640=bia, 720=fabio, 780=eva}
below 600: {455=davi, 505=gil}
1st above 700: 720
```

```notes
7 = "One skip list: sorted and safe for several threads. Insert and search cost expected O(log n)."
15 = "Seven threads write at the same time, with no global lock. Each put only touches the new node's neighbors."
18 = "The map is already in order: the top 3 is walking from back to front."
```

```rust name=scoreboard.rs
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::thread;

fn main() {
    // points -> player, always in order
    let board: Mutex<BTreeMap<u32, &str>> = Mutex::new(BTreeMap::new());
    let plays = [("ana", 870), ("bia", 640), ("caio", 910),
        ("davi", 455), ("eva", 780), ("fabio", 720), ("gil", 505)];
    thread::scope(|s| {
        for (name, pts) in plays {
            let board = &board;
            s.spawn(move || {
                board.lock().unwrap().insert(pts, name);
            });
        }
    }); // the scope waits for all the threads

    let board = board.into_inner().unwrap();
    let top: Vec<_> = board.iter().rev().take(3).collect();
    println!("top 3: {:?}", top);
    println!("600 to 800: {:?}",
        board.range(600..=800).collect::<Vec<_>>());
    println!("below 600: {:?}",
        board.range(..600).collect::<Vec<_>>());
    println!("1st above 700: {:?}",
        board.range(700..).next().map(|(k, _)| k));
}
```

```output
top 3: [(910, "caio"), (870, "ana"), (780, "eva")]
600 to 800: [(640, "bia"), (720, "fabio"), (780, "eva")]
below 600: [(455, "davi"), (505, "gil")]
1st above 700: Some(720)
```

```notes
7 = "A `BTreeMap` behind a `Mutex`: Rust's std has no concurrent skip list (crates such as crossbeam-skiplist provide one). Insert and search cost O(log n)."
13 = "Seven threads write, but the `Mutex` lets one `insert` run at a time: here the lock is global, unlike the skip list."
20 = "The map is already in order: the top 3 is walking from back to front."
```

```python name=scoreboard.py
from bisect import bisect_left, bisect_right, insort
from concurrent.futures import ThreadPoolExecutor
from threading import Lock

# points -> player, plus the points kept in order
board = {}
ranking = []
lock = Lock()


def play(name, points):
    with lock:
        board[points] = name
        insort(ranking, points)


plays = [("ana", 870), ("bia", 640), ("caio", 910),
         ("davi", 455), ("eva", 780), ("fabio", 720), ("gil", 505)]
with ThreadPoolExecutor(max_workers=7) as pool:
    for name, points in plays:
        pool.submit(play, name, points)
# leaving the block waits for all the threads


def show(points):
    return [(p, board[p]) for p in points]


print("top 3:", show(ranking[:-4:-1]))
low, high = bisect_left(ranking, 600), bisect_right(ranking, 800)
print("600 to 800:", show(ranking[low:high]))
print("below 600:", show(ranking[:low]))
print("1st above 700:", ranking[bisect_left(ranking, 700)])
```

```output
top 3: [(910, 'caio'), (870, 'ana'), (780, 'eva')]
600 to 800: [(640, 'bia'), (720, 'fabio'), (780, 'eva')]
below 600: [(455, 'davi'), (505, 'gil')]
1st above 700: 720
```

```notes
14 = "Python's stdlib has no skip list: a sorted list with `insort` finds the place in O(log n), but shifting the items costs O(n)."
12 = "One global lock: a `play` runs one at a time, unlike the skip list."
29 = "The keys are already in order: the top 3 is walking from back to front."
```

```go name=scoreboard.go
package main

import (
	"fmt"
	"slices"
	"sync"
)

type scoreboard struct {
	mu sync.Mutex
	// points kept in order
	points []int
	names  map[int]string
}

func (b *scoreboard) record(name string, pts int) {
	b.mu.Lock()
	defer b.mu.Unlock()
	i, _ := slices.BinarySearch(b.points, pts)
	b.points = slices.Insert(b.points, i, pts)
	b.names[pts] = name
}

func (b *scoreboard) show(points []int) []string {
	var out []string
	for _, p := range points {
		out = append(out, fmt.Sprintf("%d=%s", p, b.names[p]))
	}
	return out
}

func main() {
	board := &scoreboard{names: map[int]string{}}
	plays := map[string]int{"ana": 870,
		"bia": 640, "caio": 910, "davi": 455,
		"eva": 780, "fabio": 720, "gil": 505}
	var wg sync.WaitGroup
	for name, pts := range plays {
		wg.Go(func() { board.record(name, pts) })
	}
	wg.Wait() // waits for all the goroutines

	p := board.points
	top := slices.Clone(p[len(p)-3:])
	slices.Reverse(top)
	fmt.Println("top 3:", board.show(top))
	low, _ := slices.BinarySearch(p, 600)
	high, _ := slices.BinarySearch(p, 801)
	fmt.Println("600 to 800:", board.show(p[low:high]))
	fmt.Println("below 600:", board.show(p[:low]))
	i, _ := slices.BinarySearch(p, 700)
	fmt.Println("1st above 700:", p[i])
}
```

```output
top 3: [910=caio 870=ana 780=eva]
600 to 800: [640=bia 720=fabio 780=eva]
below 600: [455=davi 505=gil]
1st above 700: 720
```

```notes
10 = "Go's stdlib has no skip list or sorted map: a sorted slice plus a map. Finding the place is O(log n), but `slices.Insert` shifts items: O(n)."
39 = "Seven goroutines write, but the `Mutex` lets one `record` run at a time: here the lock is global, unlike the skip list."
44 = "The points are already in order: the top 3 is the last three, reversed."
```

```typescript name=scoreboard.ts
import { setImmediate } from "node:timers/promises";

// points kept in order, and points -> player
const ranking: number[] = [];
const names = new Map<number, string>();

// first position holding `points` or more
function place(points: number): number {
  let low = 0;
  let high = ranking.length;
  while (low < high) {
    const mid = (low + high) >> 1;
    if (ranking[mid] < points) low = mid + 1;
    else high = mid;
  }
  return low;
}

async function play(name: string, points: number) {
  await setImmediate(); // the score arrives later
  ranking.splice(place(points), 0, points);
  names.set(points, name);
}

const plays = Object.entries({ ana: 870, bia: 640, caio: 910,
  davi: 455, eva: 780, fabio: 720, gil: 505 });
await Promise.all(plays.map(([name, pts]) => play(name, pts)));

const show = (list: number[]) =>
  list.map((p) => `${p}=${names.get(p)}`).join(" ");

console.log("top 3:", show(ranking.slice(-3).reverse()));
console.log("600 to 800:",
  show(ranking.slice(place(600), place(801))));
console.log("below 600:", show(ranking.slice(0, place(600))));
console.log("1st above 700:", ranking[place(700)]);
```

```output
top 3: 910=caio 870=ana 780=eva
600 to 800: 640=bia 720=fabio 780=eva
below 600: 455=davi 505=gil
1st above 700: 720
```

```notes
4 = "No built-in skip list: a sorted array. `splice` shifts items, O(n)."
27 = "One thread: races need an `await` between steps. None here, no lock."
32 = "Top 3: the last three, reversed."
```

```kotlin name=scoreboard.kt
import java.util.concurrent.ConcurrentSkipListMap
import java.util.concurrent.Executors

fun main() {
    // points -> player, always in order
    val board = ConcurrentSkipListMap<Int, String>()
    val plays = mapOf(
        "ana" to 870, "bia" to 640, "caio" to 910,
        "davi" to 455, "eva" to 780, "fabio" to 720,
        "gil" to 505,
    )
    Executors.newVirtualThreadPerTaskExecutor().use { pool ->
        for ((name, pts) in plays) {
            pool.submit { board[pts] = name }
        }
    } // close() waits for all the threads

    println("top 3: ${board.descendingMap().entries.take(3)}")
    println("600 to 800: ${board.subMap(600, true, 800, true)}")
    println("below 600: ${board.headMap(600)}")
    println("1st above 700: ${board.ceilingKey(700)}")
}
```

```output
top 3: [910=caio, 870=ana, 780=eva]
600 to 800: {640=bia, 720=fabio, 780=eva}
below 600: {455=davi, 505=gil}
1st above 700: 720
```

```notes
6 = "The JDK's skip list, used as it is: sorted and safe for several threads. Insert and search cost expected O(log n)."
14 = "Seven virtual threads write at the same time, with no global lock. Each put only touches the new node's neighbors."
18 = "The map is already in order: the top 3 is walking from back to front."
```

```panel
kind = "list"
track = "java"
title = "Which sorted map in Java"
items = [
  "One thread: `TreeMap`, a red-black tree.",
  "Several threads: `ConcurrentSkipListMap`.",
  "`Collections.synchronizedSortedMap(new TreeMap<>())` locks the whole map on every call.",
  "The JDK (Java Development Kit) has no concurrent red-black tree.",
]
```

# Deeper: what the interviewer digs into

- Time series in an LSM: partition by sensor and time bucket, so no partition grows without limit.
- If compaction falls behind the writes, SSTables pile up and the read p99 rises; I watch pending compactions and SSTables per read.
- Size-tiered saves writes; leveled saves reads and space.
- Deleting old data is TTL with time-window compaction, or time partitioning, never DELETE row by row.

## incidente-p99.log

{{quiz:c5-incident-1}}

## compactacao.md

```md
# Compaction: the bill the LSM postponed
- **Size-tiered**: merges files of similar size into a bigger one.
- **Leveled**: levels with no repeated keys among files, each ~10x bigger than the previous.
- Compaction competes for disk and CPU (Central Processing Unit): hence latency spikes.
- Deleting what expired: **TTL** (Time To Live) on write + **time-window** compaction.
- Time series: partition = sensor + day, so no partition grows without limit.
- Rank in Redis: each pointer stores the **span**, how many nodes it skips. Adding the spans of the descent, ZRANK comes out in O(log n).
```

```notes
5 = "When everything in a file has expired, the whole file goes away, without rewriting. Another way out: partition by time and drop the partition."
```

```panel
kind = "table"
title = "Tiered saves writes; leveled, reads and space"
header = ["", "Size-tiered", "Leveled"]
rows = [
  ["write amplification", "lower", "higher"],
  ["files per read", "several", "about one per level"],
  ["space", "big temporary headroom", "little garbage"],
  ["good for", "heavy writes", "reads and space"],
]
```
