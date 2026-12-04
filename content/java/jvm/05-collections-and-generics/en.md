+++
title = "Collections and generics"
npc = "Mr. Benedito Peneira"
hello = [
  "Every batch of coffee falls into the right basket of the sieve. Always the same sum.",
  "If the sum lies, the batch goes to the wrong basket and I never find it again.",
]
after = "Same label, same basket. And you don't swap the label with the beans inside."

[techniques.equals-and-hashcode]
name = "equals and hashCode together"
desc = "Objects equal by equals must have the same hashCode, or the HashSet keeps both in different buckets."

[techniques.stable-hash]
name = "A hash that never changes"
desc = "The hashCode must not change while the object is in the Set; in an entity, use an immutable natural key, not the generated id."

[techniques.remove-if]
name = "Remove with removeIf"
desc = "Removing through the list inside a for-each throws ConcurrentModificationException; use removeIf or iterator.remove()."
+++

# Choose by the operation

- I choose the collection by the operation that runs most: index, ends, key lookup or order.
- ArrayList is the default. Queue and stack are ArrayDeque. Not LinkedList or Stack.
- contains on a List is O(n). On a HashSet it is O(1) on average: in a loop, the difference between minutes and seconds.

## ideia.md

```md
# Choose by the operation
- Ask what runs most: by index? at the ends? does it exist? in order?
- By index: **ArrayList**, the default. When full, it grows and copies everything.
- At the ends, queue or stack: **ArrayDeque**. `Stack` is legacy.
- Does it exist? By key? **HashSet** and **HashMap**.
- In order? **TreeSet** and **TreeMap**.
```

```notes
3 = "When full, it grows 50% and copies everything (10, 15, 22, 33..., measured on JDK (Java Development Kit) 21): that is why it is amortized."
4 = "It is a circular array: `poll` only moves the head."
```

```panel
kind = "table"
title = "Big O"
caption = "LinkedList loses on Big O and on the CPU cache: one Node object per element. It only wins when inserting or removing in the middle with an iterator already parked there, which is rare."
header = ["Structure", "Index", "Ends", "Find value"]
rows = [
  ["`ArrayList`", "O(1)", "end O(1) amortized, start O(n)", "O(n)"],
  ["`ArrayDeque`", "-", "O(1) at both", "O(n)"],
  ["`LinkedList`", "O(n)", "O(1) at both", "O(n)"],
  ["`HashSet` and `HashMap`", "-", "-", "O(1) on average"],
  ["`TreeSet` and `TreeMap`", "-", "O(log n)", "O(log n)"],
]
```

## Reconciliation.java

```java
import java.util.*;

public class Reconciliation {
    static long calls;

    record Id(long v) {
        public boolean equals(Object o) {
            calls++;
            return o instanceof Id i && v == i.v;
        }
    }

    public static void main(String[] a) {
        var list = new ArrayList<Id>();
        for (long i = 0; i < 10_000; i++)
            list.add(new Id(i));
        var set = new HashSet<>(list);

        calls = 0;
        for (long i = 0; i < 10_000; i++)
            list.contains(new Id(i));
        System.out.println("List.contains: "
            + calls + " equals");

        calls = 0;
        for (long i = 0; i < 10_000; i++)
            set.contains(new Id(i));
        System.out.println("HashSet.contains: "
            + calls + " equals");
    }
}
```

```output
List.contains: 50005000 equals
HashSet.contains: 10000 equals
```

```notes
17 = "The change is one line: `new HashSet<>(list)`."
21 = "This is the page's incident: 100 thousand × 100 thousand is up to 10 billion comparisons. The job dropped from minutes to seconds."
```

## incidente-fila.log

{{quiz:c1-incident-1}}

# The bucket and the label

- HashSet and HashMap pick the bucket by hashCode and only compare with equals inside it: that is why get is O(1) on average.
- Objects equal by equals must have the same hashCode. Without it, the Set keeps a duplicate and contains gets it wrong.
- The hashCode must not change while the object is in the Set. In an entity, I use an immutable natural key, or equals by non-null id and a constant hashCode per class.

## ideia.md

```md
# The sieve and the baskets
- `HashSet` stores in buckets, and the bucket comes from `hashCode()`.
- Inside the bucket, it checks the hash and only then calls `equals`.
- Objects equal by `equals` must have the same `hashCode`. Without it, the Set keeps a duplicate.
- If the hash changes with the object inside, it gets lost in the old bucket.
```

```notes
2 = "Past 75% occupancy (load factor 0.75), the table doubles and redistributes: with 16 buckets, the 13th entry already doubles it to 32."
```

```panel
kind = "flow"
title = "How HashSet finds the element"
caption = "It is the lab's math: \"123.456.789-09\".hashCode() = 931481075, bucket 6."
steps = [
  "hashCode()",
  "bucket",
  "same hash?",
  "equals()",
]
```

## Sieve.java

```java
import java.util.HashSet;
import java.util.Set;

public class Sieve {
    static class EqualsOnly {
        final String batch;
        EqualsOnly(String batch) { this.batch = batch; }
        public boolean equals(Object o) {
            return o instanceof EqualsOnly s
                && batch.equals(s.batch);
        }
    }
    static class Batch {
        final String code;
        Batch(String code) { this.code = code; }
        public boolean equals(Object o) {
            return o instanceof Batch l
                && code.equals(l.code);
        }
        public int hashCode() {
            return code.hashCode();
        }
    }

    public static void main(String[] args) {
        Set<EqualsOnly> a = new HashSet<>();
        a.add(new EqualsOnly("L-07"));
        a.add(new EqualsOnly("L-07"));
        System.out.println("equals only: size " + a.size());

        Set<Batch> b = new HashSet<>();
        b.add(new Batch("L-07"));
        b.add(new Batch("L-07"));
        System.out.println("equals + hashCode: size "
            + b.size() + ", contains "
            + b.contains(new Batch("L-07")));
    }
}
```

```output
equals only: size 2
equals + hashCode: size 1, contains true
```

```notes
5 = "Object's hash is by identity: each new lands in its own bucket, and equals is never called."
13 = "A `record Batch(String code)` generates both, consistent, for free."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-lombok.log

{{quiz:c2-incident-1}}

# Who decides equal, and who may change it

- The for-each walks with an Iterator: changing the list outside it throws ConcurrentModificationException. I remove with removeIf.
- TreeSet and TreeMap don't call equals: compare equal to 0 is a duplicate. I break ties with a unique field.
- List.of and Stream.toList() are immutable. If the caller will change it, I return new ArrayList<>(...).

## ideia.md

```md
# Each collection has its own judge of equal
- The for-each uses an `Iterator`. Changed the list outside it: **fail-fast**, on the next turn.
- Each collection decides "is it the same element?" its own way.
- `List.of`, `Stream.toList()` and `Arrays.asList` refuse to grow.
```

```panel
kind = "table"
title = "Who decides if it is the same element"
caption = "If the judges disagree, the same object is a duplicate in one Set and not in the other."
header = ["Collection", "Decides by"]
rows = [
  ["`List.contains`", "`equals`"],
  ["`HashSet` and `HashMap`", "`hashCode` and `equals`"],
  ["`TreeSet` and `TreeMap`", "`compareTo` or `Comparator`"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## Equality.java

```java
import java.math.*;
import java.util.*;

public class Equality {
    static void show(String label,
                     List<BigDecimal> xs) {
        System.out.println(label + ": HashSet "
            + new HashSet<>(xs).size() + ", TreeSet "
            + new TreeSet<>(xs).size());
    }

    public static void main(String[] a) {
        var xs = List.of(new BigDecimal("1.0"),
                         new BigDecimal("1.00"));
        show("raw", xs);
        show("normalized", xs.stream()
            .map(v -> v.setScale(2,
                RoundingMode.HALF_EVEN))
            .toList());
    }
}
```

```output
raw: HashSet 2, TreeSet 1
normalized: HashSet 1, TreeSet 1
```

```notes
7 = "equals compares value and scale. TreeSet only asks compareTo."
17 = "Normalize at the boundary: the database's `numeric(19,2)` comes back with scale 2, and the code may create it with scale 1."
```

## incidente-tolist.log

{{quiz:c3-incident-1}}

# Generics: the type vanishes in the bytecode

- Generics check the type at compile time and vanish in the bytecode: at runtime, List<String> and List<Integer> are the same class.
- That is why there is no new T(), no generic array and no instanceof List<String> on an Object. A raw type turns the check off.
- Generics are invariant. PECS: ? extends for the parameter that produces, ? super for the one that consumes.

## ideia.md

```md
# The type vanishes in the bytecode
- Generics check the type at **compile time**. In the bytecode it vanishes: that is **type erasure**.
- At runtime, `List<String>` and `List<Integer>` are the same class.
- That is why there is no `new T()`, no generic array, and no `instanceof List<String>` on an `Object`.
- Generics are **invariant**: `List<Integer>` is not a `List<Number>`.
- **PECS** (Producer Extends, Consumer Super): `? extends` when I read, `? super` when I write.
- Whoever needs the type at runtime stores it in an anonymous subclass: `ParameterizedTypeReference` in Spring.
```

```notes
4 = "Since Java 16 it compiles if the static type already guarantees the argument, as in `Collection<String> c`."
```

```panel
kind = "table"
title = "What erasure forbids, and why"
header = ["Code", "Why"]
rows = [
  ["`new T()`", "T does not exist at runtime"],
  ["`new List<String>[10]`", "the array checks each element's type at runtime"],
  ["`process(List<String>)` and `process(List<Integer>)`", "become the same signature"],
]
```

## Erasure.java

```java
import java.util.*;

public class Erasure {
    static double sum(List<? extends Number> ns) {
        double total = 0;
        for (Number n : ns) total += n.doubleValue();
        return total;
    }

    static void fill(List<? super Integer> d) {
        d.add(1);
        d.add(2);
    }

    @SuppressWarnings({"rawtypes", "unchecked"})
    public static void main(String[] args) {
        var texts = new ArrayList<String>();
        var numbers = new ArrayList<Integer>();
        System.out.println("same class at runtime? "
            + (texts.getClass() == numbers.getClass()));

        List raw = texts;
        raw.add(42);
        try {
            String s = texts.get(0);
            System.out.println(s);
        } catch (ClassCastException e) {
            System.out.println(
                "raw type: fails only on read");
        }

        System.out.println("PECS: sum(List<Integer>) = "
            + sum(List.of(1, 2, 3))
            + ", sum(List<Double>) = "
            + sum(List.of(1.5, 2.5)));
        List<Number> target = new ArrayList<>();
        fill(target);
        System.out.println(
            "PECS: fill(List<Number>) = " + target);
    }
}
```

```output
same class at runtime? true
raw type: fails only on read
PECS: sum(List<Integer>) = 6.0, sum(List<Double>) = 4.0
PECS: fill(List<Number>) = [1, 2]
```

```notes
4 = "You can't add to a `List<? extends Number>`: it may hold Integer or Double, and the compiler doesn't know."
23 = "It compiles with a warning. The error only shows up on get, in a cast the compiler inserted."
```

## incidente-tipo-apagado.log

{{quiz:c4-incident-1}}

# Deeper: what the interviewer digs into

- HashMap mixes the high bits into the low ones. A bucket with more than 8 entries, in a table of 64 or more, becomes a tree: the worst case drops to O(log n).
- Java 8's ConcurrentHashMap has no segments: CAS on an empty bucket, synchronized on the 1st node, reads without a lock. It refuses null.
- computeIfAbsent runs the load with the bucket locked: keep the load short and don't touch the same map.
- LRU in the JDK is LinkedHashMap with accessOrder true and removeEldestEntry. It is not thread-safe.

## hashmap.md

```md
# HashMap inside
- The bucket comes from `h ^ (h >>> 16)` cut by the table size: the mask only looks at the low bits.
- Past 75% occupancy, the table doubles.
- A bucket with more than 8 entries, in a table of 64 or more, becomes a **tree**: the worst case drops from O(n) to O(log n).
```

```notes
4 = "Keys chosen to collide (hash flooding) are the reason for treeify."
```

```panel
kind = "bars"
title = "Table size as keys come in"
caption = "13 = 16 × 0.75."
unit = "buckets"
items = [
  { label = "1 key", value = 16.0, color = "ok", text = "16" },
  { label = "13 keys", value = 32.0, color = "num", text = "32" },
  { label = "25 keys", value = 64.0, color = "erro", text = "64" },
]
```

## incidente-recursive-update.log

{{quiz:c5-incident-1}}

## Lru.java

```java
import java.util.*;

public class Lru {
    static class Cache<K, V> extends LinkedHashMap<K, V> {
        private final int capacity;

        Cache(int capacity, boolean access) {
            super(16, 0.75f, access);
            this.capacity = capacity;
        }

        @Override
        protected boolean removeEldestEntry(
                Map.Entry<K, V> eldest) {
            return size() > capacity;
        }
    }

    static void run(boolean access) {
        var c = new Cache<String, Integer>(2, access);
        c.put("a", 1);
        c.put("b", 2);
        c.get("a");
        c.put("c", 3);
        System.out.println(c.keySet()
            + " next out: "
            + c.firstEntry().getKey());
    }

    public static void main(String[] args) {
        run(true);
        run(false);
    }
}
```

```output
[a, c] next out: a
[b, c] next out: b
```

```notes
4 = "LRU (Least Recently Used): whoever went longest without use leaves."
8 = "The 3rd argument is accessOrder. With false, it becomes FIFO (First In, First Out) by insertion."
27 = "Java 21, JEP (JDK Enhancement Proposal) 431: `SequencedMap`. `list.getFirst()` and `reversed()` come with it."
```

```panel
kind = "list"
title = "Across threads"
items = [
  "In accessOrder, even `get` relinks the list: it is a structural modification.",
  "`synchronizedMap` gets it right, but serializes reads.",
  "Caffeine: concurrent, bounded, Window TinyLFU policy, and plugs into `@Cacheable`.",
]
```
