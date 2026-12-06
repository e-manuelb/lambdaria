+++
title = "Concurrent structures from the inside"
npc = "Watchmaker Cássia Compara"
hello = [
  "On this floor, eight apprentices write on the same scoreboard at the same time.",
  "With no rule, one spell wipes out another. Come and see how it happens.",
]
after = "Compare before you write. And when the queue gets tight, give each apprentice a sheet of their own."

[techniques.cas-loop]
name = "CAS loop"
desc = "Read, try compareAndSet and, if another thread wrote first, read again and retry, without blocking anyone."

[techniques.long-adder]
name = "LongAdder cells"
desc = "A heavily contended counter adds into per-thread cells and joins them only on read; for an exact ID, AtomicLong."

[techniques.atomic-merge]
name = "One call on the map"
desc = "Check and write on a ConcurrentHashMap go in one atomic call (merge, computeIfAbsent), never containsKey and then put."
+++

# count++ loses updates

- count++ is three steps, read, add and write: two threads read the same value and one write wipes out the other.
- A Spring controller and service are singletons: every mutable field is contended by all the request threads.
- Atomicity and visibility are two problems; volatile solves only visibility, so it doesn't save count++.

## ideia.md

```md
# count++ loses updates
A scoreboard with three doormen. Two look together: "42". Each one writes "43". One person vanishes from the count.
`count++` is that: **read, add, write**. Three steps, and another thread fits between them.
A Spring controller and service are **singletons**: a mutable field is contended by all the request threads.
There are two problems: **atomicity** (the three steps as one) and **visibility** (seeing what the other thread wrote).
`volatile` solves only visibility. count++ still loses increments.
```

```notes
5 = "For atomicity, Java has `AtomicLong` and `LongAdder`: the increment becomes a single operation. The next chapters show how."
6 = "Every read sees the latest write, but read-add-write is still three steps."
```

```panel
kind = "list"
title = "Dangerous state in a singleton"
caption = "The symptom is data that vanishes. It only shows up under load, never in a local test with one thread."
items = [
  "`private long counter` with `counter++`",
  "`HashMap` in a field",
  "`SimpleDateFormat` in a field",
]
```

## Scoreboard.java

```java
public class Scoreboard {
    public static void main(String[] a) {
        // count++ is read, add, write
        long scoreboard = 42;
        long t1 = scoreboard; // t1 reads 42
        long t2 = scoreboard; // t2 reads 42
        scoreboard = t1 + 1;  // t1 writes 43
        scoreboard = t2 + 1;  // t2 writes 43
        System.out.println("unprotected: " + scoreboard);
        System.out.println("expected:    44");
    }
}
```

```output
unprotected: 43
expected:    44
```

```notes
8 = "Written over: t1's increment vanished."
```

## incidente-contador.log

{{quiz:c1-incident-1}}

# Lock or CAS

- A lock (synchronized) lines the threads up: correct, but whoever waits is stuck.
- CAS writes only if the value is still what I read; it is a processor instruction, and incrementAndGet is a CAS loop.
- A failed CAS writes nothing: the thread reads again and retries. Nobody blocks, but under heavy contention the retries pile up.

## ideia.md

```md
# Lock or CAS
**Lock** (`synchronized`): only whoever holds the pen writes. Correct, but the others stand still in line.
**CAS** (Compare-And-Swap; in Java, `compareAndSet`): "it was 42, I'll put 43". If it changed, I read again.
It is a **CPU** (Central Processing Unit) instruction: compare and swap in one go.
`AtomicLong.incrementAndGet()` is a CAS loop: read, try to write value + 1, repeat if it fails.
No blocking and no context switch: with little contention, much faster than a lock.
```

```notes
4 = "On x86 it is LOCK CMPXCHG: compare and swap in memory in a single step."
```

```panel
kind = "flow"
title = "The incrementAndGet loop"
steps = [
  "read the value",
  "CAS(read, read + 1)",
  "failed",
  "succeeded",
]
```

## Cas.java

```java
import java.util.concurrent.atomic.AtomicLong;

public class Cas {
    static void p(Object o) { System.out.println(o); }

    public static void main(String[] a) {
        // CAS: writes only if it is still what was read
        var at = new AtomicLong(42);
        long l1 = at.get(), l2 = at.get();
        p("t1: " + at.compareAndSet(l1, l1 + 1));
        p("t2: " + at.compareAndSet(l2, l2 + 1));
        l2 = at.get(); // read again and retry
        p("t2: " + at.compareAndSet(l2, l2 + 1));
        p("with CAS: " + at.get());
    }
}
```

```output
t1: true
t2: false
t2: true
with CAS: 44
```

```notes
11 = "false: the value is already 43, not the 42 that t2 read. Nothing was written."
12 = "This is exactly what incrementAndGet does inside, in a loop."
```

# AtomicLong or LongAdder

- With many cores on the same AtomicLong, the cache line bounces between them and most CAS attempts fail: the cost is cache coherence, not the addition.
- LongAdder gives each contending thread its own cell and adds up only on read; sum() is not an atomic snapshot.
- A metric that is written a lot and read little: LongAdder. A unique ID or an exact value right now: AtomicLong or a database sequence.

## ideia.md

```md
# When AtomicLong chokes
Each core's cache holds memory in 64-byte blocks: the **cache line**.
To write, the core must be the exclusive owner of the line, and it invalidates the others' copy.
Every CAS, even a failing one, asks for the line. With many cores, it bounces between them and most CAS attempts fail.
**LongAdder**: starts with a `base` field; when it detects contention, it creates **cells** and each thread adds into its own.
`sum()` walks the cells: cheap, but not an atomic snapshot while writes are going on.
```

```notes
5 = "Each cell has padding so it doesn't share a line with its neighbor: that is the defense against false sharing."
```

```panel
kind = "bars"
title = "8 threads × 1 million, 2-core machine"
caption = "Unprotected took 78 ms and lost 3.8 million. With 64 cores, the gap between AtomicLong and LongAdder grows a lot. Micrometer uses adders."
unit = "ms"
items = [
  { label = "synchronized", value = 478.0, color = "erro" },
  { label = "AtomicLong", value = 101.0, color = "num" },
  { label = "LongAdder", value = 92.0, color = "ok" },
]
```

## Counting.java

```java
import java.util.Set;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;

public class Counting {
    static void p(Object o) { System.out.println(o); }

    public static void main(String[] a) {
        var sum = new LongAdder();   // metric
        var seq = new AtomicLong();  // ID generator
        Set<Long> ids = ConcurrentHashMap.newKeySet();
        try (var ex = Executors
                .newFixedThreadPool(4)) {
            for (int i = 0; i < 4; i++)
                ex.submit(() -> {
                    for (int j = 0; j < 1000; j++) {
                        sum.increment();
                        ids.add(seq.incrementAndGet());
                    }
                });
        } // close() waits for the 4 threads
        p("LongAdder: " + sum.sum() + " of 4000");
        p("Distinct IDs: " + ids.size() + " of 4000");
    }
}
```

```output
LongAdder: 4000 of 4000
Distinct IDs: 4000 of 4000
```

```notes
17 = "increment() returns void: the LongAdder has no way to hand out a unique number on each call."
```

```panel
kind = "table"
title = "Which counter"
header = ["Need", "Use"]
rows = [
  ["a metric that is written a lot, read at each collection", "`LongAdder`"],
  ["next unique ID (Identifier)", "`AtomicLong.incrementAndGet()` or a database sequence"],
]
```

## incidente-ids.log

{{quiz:c3-incident-1}}

# ConcurrentHashMap: lock the slot

- Hashtable and synchronizedMap lock the whole map; ConcurrentHashMap locks only the slot being touched and reads without a lock.
- An empty slot gets its 1st node by CAS; an occupied slot does synchronized only on its 1st node.
- Check and write go in one call (merge, computeIfAbsent, putIfAbsent): containsKey and then put has the same race as count++.

## ideia.md

```md
# Lock the drawer, not the room
A steel filing cabinet with drawers. `Hashtable` locks the room: one clerk at a time, even on different drawers.
**ConcurrentHashMap** (Java 8 onward) is an array of slots (bins), like HashMap.
Empty slot: the 1st node goes in by **CAS**, with no lock. Occupied slot: `synchronized` only on its 1st node.
`get` doesn't lock: the fields are `volatile` and see the latest published write.
Check and write go in **one call**: `merge`, `computeIfAbsent`, `putIfAbsent`.
`size()` is an estimate while writes are going on.
```

```notes
3 = "On resize, the threads that do put help transfer the slots."
6 = "The computeIfAbsent function runs with the slot locked: keep it short, and don't touch the map itself."
```

```panel
kind = "table"
title = "One lock for everything or one per slot"
header = ["", "Hashtable, synchronizedMap", "ConcurrentHashMap"]
rows = [
  ["write on different slots", "one at a time", "in parallel"],
  ["read", "waits for the lock", "no lock"],
  ["empty slot", "locks the map", "CAS, no lock"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## OneFetch.java

```java
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.LongAdder;

public class OneFetch {
    static final LongAdder fetches = new LongAdder();

    static long fetch(String currency) {
        fetches.increment();
        sleep(50); // slow API
        return 545;
    }

    public static void main(String[] a)
            throws Exception {
        var cache =
            new ConcurrentHashMap<String, Long>();
        inParallel(() -> cache
            .computeIfAbsent("EUR", OneFetch::fetch));
        System.out.println("API fetches: "
            + fetches.sum() + " of 8 requests");

        var count =
            new ConcurrentHashMap<Integer, Integer>();
        inParallel(() -> {
            for (int i = 0; i < 100_000; i++)
                count.merge(i % 1_000, 1, Integer::sum);
        });
        int total = count.values().stream()
            .mapToInt(Integer::intValue).sum();
        System.out.printf(Locale.US,
            "merge: %,d of 800,000%n", total);
    }

    // 8 threads start together, as on the page
    static void inParallel(Runnable r)
            throws InterruptedException {
        var start = new CountDownLatch(1);
        var ts = new ArrayList<Thread>();
        for (int i = 0; i < 8; i++) {
            ts.add(Thread.ofPlatform().start(() -> {
                try { start.await(); }
                catch (InterruptedException e) {}
                r.run();
            }));
        }
        start.countDown();
        for (Thread t : ts) t.join();
    }

    static void sleep(int ms) {
        try { Thread.sleep(ms); }
        catch (InterruptedException e) {}
    }
}
```

```output
API fetches: 1 of 8 requests
merge: 800,000 of 800,000
```

```notes
19 = "Atomic per key: the other 7 threads wait for the 1st load and get the same value."
27 = "8 threads × 100,000 over 1,000 keys: no count is lost."
```

# Deeper: what the interviewer digs into

- The computeIfAbsent function holds the slot: a slow load blocks other keys; the way out is a CompletableFuture per key or Caffeine's AsyncCache.
- A ConcurrentHashMap as a cache removes nothing: it needs a size limit and expiry, which it doesn't have.
- CAS checks the value, not the history: in ABA the value goes back to A and the CAS passes; the fix is a version stamp (AtomicStampedReference).

## incidente-cotacao.log

{{quiz:c5-incident-1}}

## aba.md

```md
# ABA: CAS checks the value, not the history
T1 reads **A**. T2 swaps A for B and then B back for A. T1's CAS sees A and passes.
On a counter it is harmless: 5 is 5.
On a lock-free stack with reused nodes, "the top is still X" doesn't guarantee the same next node: the CAS corrupts the stack.
Fix: a **version stamp** that only grows. `AtomicStampedReference` does the CAS on the reference and the int together.
A story that sounds senior: ConcurrentHashMap was not always per-slot.
```

```notes
6 = "Java 7 had 16 fixed segments with ReentrantLock (concurrencyLevel); Java 8 replaced them with CAS and a lock per slot."
```

```panel
kind = "table"
title = "Pick the structure"
header = ["Need", "Use"]
rows = [
  ["a shared sorted map", "`ConcurrentSkipListMap`"],
  ["a list that is read a lot and rarely changed", "`CopyOnWriteArrayList`"],
  ["a shared map", "`ConcurrentHashMap`, never `Hashtable`"],
]
```
