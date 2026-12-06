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

```panel
kind = "list"
title = "Which sorted map"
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
