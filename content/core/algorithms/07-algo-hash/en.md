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
desc = "HashMap plus a doubly linked list: get and put in O(1), and the least recently used one goes out."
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
- **Load factor** = items ÷ slots. The book doubles at 0.7; the `HashMap`, at **0.75**.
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
caption = "The page's SimpleHashTable: 6 ÷ 8 = 0.75 went past the book's 0.7. Some stay, others move: only the math says which."
header = ["Item", "8 slots", "16 slots"]
rows = [
  ["rice", "0", "8"],
  ["oats", "4", "12"],
  ["pear", "5", "13"],
  ["banana", "6", "6"],
  ["avocado", "2", "2"],
  ["bread", "3", "3"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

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
2 = "The book's voting example is payment idempotency: keep the key you already processed."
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
