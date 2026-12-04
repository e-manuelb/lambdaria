+++
title = "Lambdas and Streams"
npc = "Ms. Celeste Esteira"
hello = [
  "Come in, kid. Here at the roastery nobody roasts a sack for nothing.",
  "The belt only moves when the customer asks. And it stops as soon as the order is out.",
]
after = "Pricey reserve we only roast if we run out. orElseGet, and that's the end of it."

[techniques.or-else-get]
name = "orElseGet for a costly fallback"
desc = "A fallback with a cost or a side effect goes in an orElseGet lambda, which only runs if the Optional is empty."

[techniques.lazy-stream]
name = "A stream only moves at the terminal"
desc = "Intermediate operations only describe; the terminal pulls one item at a time, and findFirst stops the source early."

[techniques.to-map-merge]
name = "toMap with merge"
desc = "A repeated key in toMap throws Duplicate key; pass the merge function or use groupingBy."
+++

# A function becomes a value

- A lambda is the single method of a functional interface; `Customer::name` is the shortcut when it only calls one method.
- Predicate tests, Function transforms, Supplier supplies, Consumer consumes. `f.andThen(g)` runs f and then g; `f.compose(g)` runs g first.
- A lambda captures the value, not the variable: that is why it requires effectively final.

## ideia.md

```md
# Code passed as a value
- A **lambda** is the implementation of the single abstract method of a **functional interface**.
- `Customer::name` is the shortcut when the lambda only calls that method.
- It runs when another method decides: now, later or never.
- The **JDK** (Java Development Kit) `java.util.function` brings the four most used ones.
- Functions combine and also come back as return values: `discount(10)` returns a function.
```

```notes
2 = "Default and static methods do not count. `@FunctionalInterface` is optional: it only makes the compiler reject a 2nd abstract method."
```

```panel
kind = "table"
title = "The four that cover almost everything"
header = ["Interface", "Method", "Who calls it"]
rows = [
  ["`Predicate`", "`test`", "`filter`"],
  ["`Function`", "`apply`", "`map`"],
  ["`Supplier`", "`get`", "`orElseGet`"],
  ["`Consumer`", "`accept`", "`forEach`"],
]
```

## Functions.java

```java
import java.util.function.*;

public class Functions {
    // returns a function: the lambda takes a copy
    static UnaryOperator<Integer> discount(int pct) {
        int factor = 100 - pct;
        return v -> v * factor / 100;
    }

    public static void main(String[] args) {
        Predicate<Integer> above = v -> v >= 100;
        Function<Integer, String> brl = v -> "R$ " + v;
        Supplier<String> now = () -> "now";
        Consumer<Object> p = System.out::println;
        BiFunction<Integer, Integer, Integer> sum =
            Integer::sum;
        p.accept(above.test(150) + " " + brl.apply(150));
        p.accept(now.get() + " " + sum.apply(2, 3));

        Function<Integer, Integer> shipping = v -> v + 20;
        Function<Integer, Integer> doubled = v -> v * 2;
        p.accept("andThen: "
            + shipping.andThen(doubled).apply(100));
        p.accept("compose: "
            + shipping.compose(doubled).apply(100));
        p.accept("10% off: " + discount(10).apply(200));
    }
}
```

```output
true R$ 150
now 5
andThen: 240
compose: 220
10% off: 180
```

```notes
7 = "The lambda takes a copy of `factor`. The `discount` method has already returned when it runs. So `factor` must be effectively final: never reassigned."
16 = "`Integer::sum` is the lambda `(a, b) -> a + b` with a name."
```

## armadilha.java

{{quiz:c1-trap-1}}

# The belt only moves at the terminal

- Intermediate operations (filter, map, sorted) only describe; nothing runs until a terminal (findFirst, toList, count, collect) asks.
- Each item goes to the end of the belt before the next one enters. findFirst and anyMatch stop the source.
- sorted is a barrier; distinct keeps state but keeps passing items. A stream is consumed once, and peek is for debugging, never for rules.

## ideia.md

```md
# The belt only moves when the customer asks
- **Source**, **intermediate operations** (`filter`, `map`, `sorted`) and one **terminal** (`findFirst`, `toList`, `count`).
- Intermediate operations only describe. Without a terminal, nothing runs.
- Each sack goes down the belt until it comes out or is discarded, and only then does the next one enter.
- `findFirst` and `anyMatch` stop the source: out of 1 million orders, the pipeline may touch only 3.
```

```panel
kind = "flow"
title = "Who asks, who stops"
steps = [
  "source",
  "filter",
  "map",
  "findFirst",
]
```

## AssemblyLine.java

```java
import java.util.Comparator;
import java.util.List;
import java.util.stream.Stream;

public class AssemblyLine {
    record Order(String id, int value) {}

    static final List<Order> ORDERS = List.of(
        new Order("P1", 50), new Order("P2", 80),
        new Order("P3", 120), new Order("P4", 30),
        new Order("P5", 200));

    // only describes: nothing runs here
    static Stream<String> pipeline(boolean sort) {
        var source = ORDERS.stream().peek(o ->
            System.out.println("  source " + o.id()));
        if (sort) source = source.sorted(Comparator
            .comparingInt(Order::value).reversed());
        return source
            .filter(o -> {
                System.out.println("  filter " + o.id());
                return o.value() >= 100;
            })
            .map(o -> {
                System.out.println("  map    " + o.id());
                return o.id();
            });
    }

    public static void main(String[] args) {
        System.out.println("1. no terminal:");
        pipeline(false);
        System.out.println("2. findFirst:");
        System.out.println("  = " + pipeline(false)
            .findFirst().orElseThrow());
        System.out.println("3. sorted + findFirst:");
        System.out.println("  = " + pipeline(true)
            .findFirst().orElseThrow());
    }
}
```

```output
1. no terminal:
2. findFirst:
  source P1
  filter P1
  source P2
  filter P2
  source P3
  filter P3
  map    P3
  = P3
3. sorted + findFirst:
  source P1
  source P2
  source P3
  source P4
  source P5
  filter P5
  map    P5
  = P5
```

```notes
15 = "`peek` only runs when an item goes through the belt. Since Java 9, `count()` on a list without `filter` just reads the size, with no pass. Peek is for debugging."
17 = "Barrier: `sorted` must see them all to release the largest. That is why the source drains before the 1st filter."
35 = "P4 and P5 never leave the source."
```

## incidente-auditoria.log

{{quiz:c2-incident-1}}

# Optional and the fallback that always runs

- Optional is the return for "may not exist", like `findById`. It does not go in a field, a parameter or a collection.
- `map` chains without a null check: a function that returns null becomes empty. `flatMap` is for a function that already returns Optional.
- `orElse(x)` always evaluates x. A fallback with a cost or a side effect goes in `orElseGet`.

## ideia.md

```md
# The box that may come empty
- **Optional** is the return for "may not exist". A method that returns Optional never returns null.
- `map` transforms if there is a value; empty goes through with nobody doing anything.
- `get()` without checking is the **NPE** (NullPointerException) under another name.
- Empty that is an error: `orElseThrow` with an **HTTP** (Hypertext Transfer Protocol) 404.
```

```panel
kind = "table"
title = "How to end the box"
header = ["Final call", "With a value", "Empty"]
rows = [
  ["`orElse(x)`", "x runs and is discarded", "returns x"],
  ["`orElseGet(s)`", "s does not run", "calls s"],
  ["`orElseThrow(s)`", "returns it", "throws your exception"],
  ["`get()`", "returns it", "`NoSuchElementException`"],
]
```

## DeliveryZip.java

```java
import java.util.Map;
import java.util.Optional;

public class DeliveryZip {
    record Address(String zip) {}
    record Customer(String name, Address address) {}

    static final Map<Long, Customer> CUSTOMERS = Map.of(
        1L, new Customer("Ana", new Address("01310-100")),
        2L, new Customer("Bia", null));

    static Optional<Customer> find(long id) {
        return Optional.ofNullable(CUSTOMERS.get(id));
    }

    static String defaultZip() {
        System.out.println("  (defaultZip ran)");
        return "00000-000";
    }

    public static void main(String[] args) {
        for (long id : new long[] {1, 2, 3}) {
            String zip = find(id)
                .map(Customer::address)
                .map(Address::zip)
                .orElse("no zip");
            System.out.println(id + ": " + zip);
        }
        System.out.println("orElse, customer 1:");
        find(1).map(Customer::address)
            .map(Address::zip).orElse(defaultZip());
        System.out.println("orElseGet, customer 1:");
        find(1).map(Customer::address)
            .map(Address::zip)
            .orElseGet(DeliveryZip::defaultZip);
        try {
            find(3).get();
        } catch (Exception e) {
            System.out.println("get: " + e.getMessage());
        }
    }
}
```

```output
1: 01310-100
2: no zip
3: no zip
orElse, customer 1:
  (defaultZip ran)
orElseGet, customer 1:
get: No value present
```

```notes
24 = "Bia has no address: the null becomes empty here, and the next `map` just passes it on. The ZIP code is a Brazilian CEP (Código de Endereçamento Postal)."
31 = "`defaultZip()` has already run before `orElse` is called."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Aggregate without bringing down the endpoint

- `toMap` without merge throws Duplicate key when a key repeats: pass the merge or use `groupingBy`.
- `mapToLong(...).sum()` does not create a Long per item. The result comes from `collect` or `toList`, never from a `forEach` filling an outside list.
- `parallelStream` uses everyone's commonPool: only for pure CPU. For I/O, your own executor or virtual threads.

## Aggregate.java

```java
import java.util.*;
import static java.util.stream.Collectors.*;

public class Aggregate {
    record Order(long customer, long cents) {}

    static void p(Object o) { System.out.println(o); }

    public static void main(String[] args) {
        var orders = List.of(new Order(7, 10000),
            new Order(8, 4000), new Order(7, 5000));

        p(orders.stream()
            .mapToLong(Order::cents).sum());

        p(orders.stream().collect(
            groupingBy(Order::customer, TreeMap::new,
                summingLong(Order::cents))));

        p(orders.stream().collect(
            toMap(Order::customer, Order::cents,
                Long::sum, TreeMap::new)));

        p(orders.stream().collect(
            partitioningBy(x -> x.cents() > 20000,
                counting())));

        var ids = orders.stream().map(Order::customer)
            .toList();
        try {
            ids.add(1L);
        } catch (UnsupportedOperationException e) {
            p("toList: immutable");
        }
    }
}
```

```output
19000
{7=15000, 8=4000}
{7=15000, 8=4000}
{false=3, true=0}
toList: immutable
```

```notes
14 = "No Long is created per item."
17 = "`groupingBy` gathers all items with the same key. Here it adds up customer 7's two orders: a repeated key is the normal case."
22 = "3rd argument of `toMap`: the merge, what to do when the key repeats (here, add). Without it, the 2nd equal key throws IllegalStateException: Duplicate key."
25 = "Both keys always show up, even when empty."
29 = "`Collectors.toList()` returns an ArrayList. Swapping one for the other breaks whoever calls add later."
```

## incidente-duplicate-key.log

{{quiz:c4-incident-1}}

## incidente-parallel.log

{{quiz:c4-incident-2}}

# Going deeper: what the interviewer digs into

- A checked exception does not get through `map`: `Function.apply` declares no throws. Ways out: wrap it, your own interface, or a result per item.
- `@SneakyThrows` fools only javac: the caller cannot catch it, and `@Transactional` commits.
- `reduce` requires a neutral identity and an associative function; `collect` uses one container per thread.
- Batches of 100 become `Gatherers.windowFixed` only in JDK 24. On 21, slice the list.

## incidente-sneaky.log

{{quiz:c5-incident-1}}

## excecoes.md

```md
# Checked inside the lambda
- `Function.apply` has no `throws`: the limit is the interface's, not the Stream's.
- Rare I/O failure: wrap it in `UncheckedIOException` in a helper method.
- Several lambdas with throws: your own interface plus an adapter.
- Expected failure per item: a record with the value or the error, and split them later.
- The sneaky throw fools only javac: the **JVM** (Java Virtual Machine) does not check checked exceptions.
```

```notes
6 = "Only javac checks checked exceptions; the JVM does not know what they are."
```

```panel
kind = "table"
title = "Situation and way out"
header = ["Situation", "Way out"]
rows = [
  ["Rare I/O failure", "`UncheckedIOException` in a helper"],
  ["Several lambdas with throws", "Your own interface and an adapter"],
  ["Expected failure per item", "Record `ReadResult(path, text, error)`"],
]
```

## Reduce.java

```java
import java.util.*;
import java.util.stream.*;

public class Reduce {
    public static void main(String[] args) {
        List<Integer> n = IntStream.rangeClosed(1, 100)
            .boxed().collect(Collectors.toList());

        System.out.println("identity 0, seq:  "
            + n.stream().reduce(0, Integer::sum));
        System.out.println("identity 0, par:  "
            + n.parallelStream().reduce(0, Integer::sum));

        int seq = n.stream().reduce(10, Integer::sum);
        int par = n.parallelStream()
            .reduce(10, Integer::sum);
        System.out.println("identity 10, seq: " + seq);
        System.out.println("10, par greater than seq: "
            + (par > seq));

        var copy = n.parallelStream()
            .collect(Collectors.toList());
        System.out.println("collect par equal: "
            + copy.equals(n));
    }
}
```

```output
identity 0, seq:  5050
identity 0, par:  5050
identity 10, seq: 5060
10, par greater than seq: true
collect par equal: true
```

```notes
16 = "The 10 goes in once per chunk: in parallel, the result depends on how many chunks the machine cuts."
```

```panel
kind = "table"
title = "reduce and collect"
header = ["", "reduce", "collect"]
rows = [
  ["Idea", "immutable combination", "mutable reduction"],
  ["Parts", "identity and associative function", "supplier, accumulator, combiner"],
  ["Example", "adding numbers", "building a list or map"],
]
```

```panel
kind = "list"
title = "Before you swap or invent"
items = [
  "A stream costs a few extra objects per pipeline, next to nothing compared with a database round trip. Swap it for performance only after measuring with **JMH** (Java Microbenchmark Harness) or a profiler.",
  "A stream has no index. Batches of n items become `Gatherers.windowFixed(n)`, from JEP (JDK Enhancement Proposal) 485, final only in JDK 24.",
]
```
