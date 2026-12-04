+++
title = "Java: the book's types and structures"
npc = "Tomás, the Librarian of Types"
hello = [
  "Every idea in the book has a shelf here, label and all.",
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
+++

# Every idea in the book has a class

- The book gives the idea and Java gives the class: a hash table is HashMap, a set is HashSet, queue and stack are ArrayDeque, smallest-first is PriorityQueue.
- When in doubt, ArrayList, HashMap and ArrayDeque. LinkedList, Stack and Hashtable exist for historical reasons.
- I declare the interface on the left and the class on the right: I swap the implementation by changing one word, and the service returns List.
- A collection holds only objects: List<Integer>, never List<int>. Java wraps and unwraps the int by itself.
- A queue is addLast + pollFirst; a stack is push + pop, and push puts at the front. I don't mix the two in the same structure.

## ideia.md

```md
# Every idea in the book has a class
- The book gives the idea; Java already ships the class.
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
title = "Book → Java"
header = ["Book idea", "Class"]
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
