+++
title = "Cost of Java collections"
npc = "Storekeeper Custódia"
hello = [
  "At the top of the tower sits the storeroom: the price of every shelf and every drawer.",
  "Before storing a tome, ask how much it costs to find it again.",
]
after = "Big O is the price on the tag. The machine's cache is the toll it doesn't show."

[techniques.treemap-ceiling]
name = "Ceiling in TreeMap"
desc = "For \"the next one from x\", a TreeMap with ceilingEntry answers in O(log n), without scanning the keys."

[techniques.poll-in-order]
name = "Only poll comes out in order"
desc = "PriorityQueue guarantees only the top: for-each, toString and streams show the heap order; poll in sequence returns smallest to largest."

[techniques.remove-by-value]
name = "Remove by value"
desc = "On a List<Integer>, remove(1) removes index 1; to remove the value 1, remove(Integer.valueOf(1))."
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
