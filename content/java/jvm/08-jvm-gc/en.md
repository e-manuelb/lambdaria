+++
title = "JVM and garbage collector"
npc = "Mr. Tonho Rastelo"
hello = [
  "Every late afternoon I run the rake over the drying yard.",
  "I start at the gate and the granary and follow the trails. Grain I can't reach goes into the boiler fire.",
]
after = "It doesn't matter who points to whom. What matters is whether you can get there from a root."

[techniques.bounded-cache]
name = "Cache with a limit and expiry"
desc = "A map in a static field with no removal stays reachable from a root and leaks; use maximumSize and expireAfterWrite."

[techniques.zgc-latency]
name = "ZGC for a tight p99"
desc = "G1 pauses above the SLO call for generational ZGC, with pauses below 1 ms, validated in the GC log."

[techniques.no-finalize]
name = "Close without waiting for the GC"
desc = "The collector has no deadline; an external resource closes with try-with-resources, never in finalize()."
+++

# Alive is what you can reach

- The JVM does not count references: it marks what it reaches from the roots (stack and static). The rest is garbage, cycles included.
- A leak is an unused but reachable object: a static Map with no removal, a listener, a ThreadLocal in a pool thread.
- The signal is the heap floor rising day by day, not the peak. The next step is the heap dump.
- The GC takes care of memory, not resources: a connection closes with try-with-resources.

## ideia.md

```md
# The rake only reaches what has a trail
- The **roots** are the gate and the granary: local variables of live threads and `static` fields.
- The **JVM** (Java Virtual Machine) follows the trails and marks what it reaches.
- Grain with no trail goes into the fire, even piled with others: the cycle is collected.
- A **leak** is grain stuck on a trail nobody uses: it stays reachable.
- The **GC** (Garbage Collector) takes care of memory. Connections and files close with `try`.
```

```notes
2 = "JVM internals and native code are roots too; day to day, stack and static."
4 = "Python counts references and needs a separate cycle detector. The JVM does not."
5 = "A bigger heap only delays it. The heap dump finds the stuck grain (`jcmd <pid> GC.heap_dump`)."
```

```panel
kind = "table"
title = "Tracing vs counting"
header = ["", "Tracing (JVM)", "Counting"]
rows = [
  ["Cycle collected?", "yes", "no"],
  ["Cost", "proportional to the live objects", "on every assignment"],
]
```

## Sweep.java

```java
import java.util.*;

public class Sweep {
    // who points to whom in the heap
    static Map<String, List<String>> heap =
        new LinkedHashMap<>();

    static void mark(String o, Set<String> live) {
        if (!live.add(o)) return;  // already marked
        for (String f : heap.get(o)) mark(f, live);
    }

    public static void main(String[] args) {
        heap.put("order", List.of("customer"));
        heap.put("customer", List.of());
        heap.put("session", List.of("cart"));
        heap.put("cart", List.of("session"));
        heap.put("CACHE", List.of("quote"));
        heap.put("quote", List.of());
        // roots: a local variable and a static field
        var roots = List.of("order", "CACHE");
        Set<String> live = new HashSet<>();
        for (String r : roots) mark(r, live);
        for (String o : heap.keySet())
            System.out.println(o + (live.contains(o)
                ? ": live" : ": garbage"));
    }
}
```

```output
order: live
customer: live
session: garbage
cart: garbage
CACHE: live
quote: live
```

```notes
9 = "Already marked: stop here. This is what keeps a cycle from becoming an infinite loop."
21 = "Take \"CACHE\" out of here and quote becomes garbage: that is the page's `CACHE.clear()`."
```

## armadilha.java

{{quiz:c1-trap-1}}

## incidente-piso.log

{{quiz:c1-incident-1}}

# Almost everything dies young

- Most objects die young (DTOs, JSON, the Strings of a request), so the heap splits the young generation (Eden and two Survivors) from the old one (Old).
- A young collection copies only the live objects to a Survivor and treats Eden as empty: the cost follows the live objects, not the garbage.
- Whoever survives several collections (up to 15) moves to Old. A full Survivor promotes too early, and that garbage only leaves in a collection that includes Old.
- Pause length follows the live objects; frequency follows the allocation rate.

## ideia.md

```md
# The day's grain and the granary
- Most objects die young: DTOs, JSON, the Strings of a request.
- The heap splits the **young** generation (Eden and two Survivors) from the **old** one (Old).
- A young collection copies only the live objects to a Survivor, adds 1 to their age and treats Eden as empty.
- Age 15 or a full Survivor: promotion to Old.
- The pause follows the **live objects**. Frequency follows the **allocation rate**.
```

```notes
4 = "A young collection only looks at Eden and the Survivors. What is already in Old only leaves in a costlier collection that includes Old."
5 = "15 is the maximum, and the JVM lowers it on its own when the Survivor passes 50%: in the real log it went to 1."
6 = "1 GB/s allocated with a 2 GB Eden: one young pause every ~2 s."
```

```panel
kind = "flow"
title = "The life of an object"
steps = [
  "new",
  "Eden",
  "young collection",
  "Survivor",
  "age 15 or full Survivor",
  "Old",
]
```

## Generations.java

```java
import java.util.*;

public class Generations {
    record Obj(String kind, int age) {}

    static void run(int limit) {
        List<Obj> surv = new ArrayList<>();
        int oldCache = 0, oldSession = 0, copied = 0;
        for (int gc = 1; gc <= 20; gc++) {
            // the previous collection's sessions are dead
            surv.removeIf(o -> o.kind().equals("session"));
            // live in Eden: 2 sessions and 1 cache
            surv.add(new Obj("session", 0));
            surv.add(new Obj("session", 0));
            surv.add(new Obj("cache", 0));
            // young collection: copy the live ones, age + 1
            copied = surv.size();
            List<Obj> next = new ArrayList<>();
            for (Obj o : surv) {
                int age = o.age() + 1;
                boolean cache = o.kind().equals("cache");
                if (age < limit)
                    next.add(new Obj(o.kind(), age));
                else if (cache) oldCache++;
                else oldSession++;
            }
            surv = next;
        }
        System.out.printf("limit %2d: copies %2d/collection%n"
            + "  Old: %d cache, %d sessions%n",
            limit, copied, oldCache, oldSession);
    }

    public static void main(String[] args) {
        run(15);
        run(1);
    }
}
```

```output
limit 15: copies 17/collection
  Old: 6 cache, 0 sessions
limit  1: copies  3/collection
  Old: 20 cache, 40 sessions
```

```notes
22 = "With 1, whoever survives one collection already moves to Old, even if it dies in the next one."
```

## incidente-log-real.log

{{quiz:c2-incident-1}}

# Pauses and choosing the collector

- Every collection has stop-the-world stretches, in which no request moves. Collectors differ in how much work they do with everything stopped.
- G1 is the default: regions, marking Old concurrently, mixed collections, a 200 ms goal. A Full GC is the plan failing.
- ZGC moves objects while the application runs: pauses below 1 ms, paid for with CPU and memory headroom.
- I start with G1 and only switch by measuring: `-Xlog:gc*` and p99 under load, before and after.

## ideia.md

```md
# Sweeping with the gate closed or open
- **Stop-the-world**: the application stops, and no request moves.
- **G1** (Garbage-First) is the default: heap in regions, marks Old concurrently and cleans in mixed collections. A **Full GC** is the plan failing.
- **ZGC** (Z Garbage Collector) sweeps with the gate open: pauses below 1 ms, paid for with **CPU** (Central Processing Unit) and memory headroom.
- On **JDK** (Java Development Kit) 21, `-XX:+UseZGC -XX:+ZGenerational`. From 23 on, just `-XX:+UseZGC`.
- Rule: start with G1 and switch with measurement. What decides is the p99 **SLO** (Service Level Objective).
```

```notes
3 = "Below 2 CPUs or 1792 MB, up to JDK 26 the JVM picks Serial: Dalva shows this in the container."
```

```panel
kind = "table"
title = "Four collectors"
header = ["Collector", "How to enable", "Pauses", "When"]
rows = [
  ["G1", "default", "200 ms goal", "almost every service"],
  ["ZGC", "`-XX:+UseZGC`", "below 1 ms", "tight p99"],
  ["Parallel", "`-XX:+UseParallelGC`", "long", "batch"],
  ["Serial", "`-XX:+UseSerialGC`", "one thread", "1-CPU container"],
]
```

## Regions.java

```java
public class Regions {
    // G1 rule: heap / 2048, power of 2, 1 to 32 MB
    static long regionMB(long heapMB) {
        long r = Math.max(heapMB / 2048, 1);
        return Math.min(Long.highestOneBit(r), 32);
    }

    static String kind(double objMB, long regionMB) {
        boolean h = objMB >= regionMB / 2.0;
        return h ? "humongous" : "normal";
    }

    public static void main(String[] args) {
        long[] heaps = {512, 2048, 4096, 16384};
        for (long heap : heaps) {
            long r = regionMB(heap);
            System.out.println(heap + " MB: region " + r
                + " MB, 1 MB " + kind(1, r)
                + ", 20 MB " + kind(20, r));
        }
    }
}
```

```output
512 MB: region 1 MB, 1 MB humongous, 20 MB humongous
2048 MB: region 1 MB, 1 MB humongous, 20 MB humongous
4096 MB: region 2 MB, 1 MB humongous, 20 MB humongous
16384 MB: region 8 MB, 1 MB normal, 20 MB humongous
```

```notes
9 = "A humongous object is born straight in Old: it only leaves in a collection that includes Old, and needs free adjacent regions."
```

## incidente-18h.log

{{quiz:c3-incident-1}}

# Deeper: what the interviewer digs into

- G1 puts a write barrier on every reference write, to keep the remembered sets so the young collection does not scan Old.
- An Evacuation Failure followed by a Pause Full is a lack of free space, not of a pause goal: I check the heap floor and add headroom.
- ZGC moves objects while the application runs thanks to colored pointers and load barriers: short pauses, not zero.
- Allocating is cheap, but the rate weighs. Soft is cleared when memory runs short, weak at the next collection, phantom is the basis of Cleaner.

## incidente-evacuacao.log

{{quiz:c4-incident-1}}

## barreiras.md

```md
# The cost that doesn't show in the pause
- **G1**: every reference write pays a write barrier, which feeds the remembered sets.
- Marking Old starts by occupancy (adaptive IHOP) and ends in up to 8 mixed collections.
- **ZGC**: color bits in the 64-bit pointer and a load barrier that fixes the address on read. Costs CPU, headroom and compressed oops.
- Allocating is cheap: the **TLAB** (Thread-Local Allocation Buffer) is each thread's piece of Eden, and allocating only bumps a pointer.
```

```notes
5 = "Who allocates: async-profiler `-e alloc` or the JFR (JDK Flight Recorder) allocation event. Suspects: boxing, an ObjectMapper per request."
```

```panel
kind = "table"
title = "Special references"
header = ["Type", "When the GC clears it", "Typical use"]
rows = [
  ["`SoftReference`", "only when memory gets tight, and then many at once, before the OutOfMemoryError", "cache, with caveats"],
  ["`WeakReference`", "at the 1st collection where only weak refs reach it", "`WeakHashMap`, metadata"],
  ["`PhantomReference`", "`get()` is always null; it is enqueued afterwards", "basis of `Cleaner`"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}
