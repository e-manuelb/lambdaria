+++
title = "Design patterns"
npc = "Goldsmith Galdino"
hello = [
  "Every jewel has its mold. I don't melt the ring down to make an earring.",
  "A new order from the islands? New mold. The old ones rest quietly in the drawer.",
]
after = "Pick the mold by what changes most. And no fetching tools in the middle of the job."

[techniques.class-per-case]
name = "One class per case"
desc = "Strategy: each case implements the same interface, and a new case is a new class, without editing the ones that already work."

[techniques.sealed-operations]
name = "Sealed for operations"
desc = "Fixed types and growing operations: a sealed interface with a pattern switch, and the compiler flags the forgotten type."

[techniques.constructor-injection]
name = "Dependency in the constructor"
desc = "No getBean() from the ApplicationContext or BeanFactory in the middle of a method: the dependency sits in the constructor signature, and a missing bean breaks startup. (An ObjectProvider injected in the constructor is still fine.)"
+++

# One class per case

- When the same if by type repeats in several places, each case becomes a class of the same interface.
- In Spring, one more @Component joins the injected List, and what works is not touched; forgetting a method becomes a compile error.
- With one or two stable cases, I stay with the if.

## ideia.md

```md
# One class per case
The `if (method.equals("PIX"))` (Pix is Brazil's instant payment; a boleto is a Brazilian payment slip) started with 3 branches. Today it has 12, spread across 5 services.
Each new method edits every place: fee, reversal, reconciliation. Forgetting one still compiles.
The maps app has one calculator per mode. The scooter joins as one more.
**Strategy**: each case is a class of the same interface, and the code just asks the object.
A new case is a new class, without editing what works: the **open-closed principle**.
In Spring, each case is a `@Component`, and the service receives `List<Interface>` in the constructor.
```

```notes
5 = "The Comparator you pass to sort is a one-method Strategy."
6 = "A pattern is a tool, not a goal: each interface and factory is one more file to follow. It pays off only when the same if repeats in several places."
```

```panel
kind = "table"
title = "Installment Pix arrived"
caption = "The 3 places: charge, reversal and reconciliation."
header = ["", "scattered if", "Strategy"]
rows = [
  ["existing files edited", "3", "0"],
  ["forgot one place", "compiles; error in the 3 a.m. reconciliation", "does not compile"],
]
```

## armadilha.java

{{quiz:c1-trap-1}}

## Strategy.java

```java
import java.util.*;
import java.util.stream.Collectors;

public class Strategy {
    interface Method {
        String code();
        long fee(long cents);
    }
    record Pix() implements Method {
        public String code() { return "PIX"; }
        public long fee(long v) { return 0; }
    }
    record Boleto() implements Method {
        public String code() { return "BOLETO"; }
        public long fee(long v) { return 350; }
    }
    record Card() implements Method {
        public String code() { return "CARD"; }
        public long fee(long v) {
            return v * 299 / 10_000;   // 2.99%
        }
    }
    // new method: one new class, nothing else changes
    record InstallmentPix(int n) implements Method {
        public String code() { return "PIX_3X"; }
        public long fee(long v) {
            return v * 149 / 10_000 * n;   // 1.49%
        }
    }

    // picks the method by its code
    static class Payments {
        final Map<String, Method> byCode;
        // in Spring: List<Method> with the @Components
        Payments(List<Method> methods) {
            byCode = methods.stream()
                .collect(Collectors.toMap(
                    Method::code, m -> m,
                    (a, b) -> {
                        throw new IllegalStateException(
                            "duplicate code: "
                            + a.code());
                    },
                    LinkedHashMap::new));
        }
    }

    public static void main(String[] args) {
        var p = new Payments(List.of(new Pix(),
            new Boleto(), new Card(),
            new InstallmentPix(3)));
        long order = 25_000;   // R$ 250.00
        for (Method m : p.byCode.values()) {
            long t = m.fee(order);
            System.out.printf("%-7s fee R$ %d.%02d%n",
                m.code(), t / 100, t % 100);
        }
        try {
            new Payments(
                List.of(new Pix(), new Pix()));
        } catch (IllegalStateException e) {
            System.out.println(e.getMessage());
        }
    }
}
```

```output
PIX     fee R$ 0.00
BOLETO  fee R$ 3.50
CARD    fee R$ 7.47
PIX_3X  fee R$ 11.16
duplicate code: PIX
```

```notes
34 = "Spring injects every bean that implements the interface; the new method joins just by existing."
39 = "Without the merge function, toMap already throws IllegalStateException on a duplicate key; the merge only makes the message clear. Failure at startup, not at 3 a.m."
```

# Pick by the axis that changes

- Strategy makes adding types easy; a switch over sealed types makes adding operations easy.
- I pick by the axis that changes most.
- Without a default, a new type in permits breaks compilation wherever it is not handled.

## ideia.md

```md
# Two axes: types and operations
Strategy makes a **new type** cheap, but a **new operation** edits every class.
`sealed interface` + pattern switch (Java 21) does the opposite: a new operation is one method, in one place.
Types fixed by regulation and a new operation every week (report, tax, export)? sealed.
**Pick by the axis that changes most.**
```

```panel
kind = "table"
title = "What each change costs"
caption = "The plain if-else has neither guarantee."
header = ["Change", "Strategy", "sealed + switch"]
rows = [
  ["new type", "1 new class", "every switch changes (the compiler points them out)"],
  ["new operation", "every class changes", "1 new method"],
]
```

## Taxes.java

```java
import java.util.List;

public class Taxes {
    sealed interface Payment
        permits Pix, Boleto, Card {}
    record Pix(long v) implements Payment {}
    record Boleto(long v) implements Payment {}
    record Card(long v) implements Payment {}

    // illustrative rates, in cents
    static long tax(Payment p) {
        return switch (p) {
            case Pix x -> 0;
            case Boleto b -> b.v() * 2 / 100;
            case Card c -> c.v() * 5 / 100;
        };
    }

    // new operation: one method, no record changes
    static int daysToClear(Payment p) {
        return switch (p) {
            case Pix x -> 0;
            case Boleto b -> 2;
            case Card c -> 30;
        };
    }

    public static void main(String[] args) {
        List<Payment> ps = List.of(new Pix(10_000),
            new Boleto(10_000), new Card(10_000));
        for (Payment p : ps)
            System.out.printf(
                "%-6s tax %3d days %d%n",
                p.getClass().getSimpleName(),
                tax(p), daysToClear(p));
    }
}
```

```output
Pix    tax   0 days 0
Boleto tax 200 days 2
Card   tax 500 days 30
```

```notes
12 = "No default. Add Debit to permits and javac flags it: the switch expression does not cover all possible input values."
19 = "With Strategy, this operation would be a new method on the interface and on each of the classes."
```

```panel
kind = "list"
title = "Try it"
items = [
  "Delete `case Card c -> 30;` and run: `Taxes.java:21: error: the switch expression does not cover all possible input values`.",
  "With `default` or `case Payment p`, the new type slips through silently.",
]
```

# Build and receive objects

- A factory hides which class is born; each @Bean is one.
- A builder for many optionals, with validation in the compact constructor, so build() never returns garbage.
- The dependency comes in the constructor: getBean in the middle of a method is a Service Locator and fails in production, not at startup.

## ideia.md

```md
# Ask for it ready-made or assemble it step by step
At the pizzeria you ask for "one pepperoni" and the kitchen decides how: **factory**.
At the build-your-own sandwich shop, each step has a name, and what you skip stays at the default: **builder**.
A factory hides which class is born: `List.of`, `Duration.ofSeconds`. It has a name and can return an existing object or a subtype. Each `@Bean` is a factory method.
A builder serves many optionals: `new Charge("P-1", 1990, null, null, true)` says nothing. You already use `RestClient.builder()` and `ResponseEntity.status(201).body(...)`.
With two or three required fields, a constructor or static factory is enough.
The dependency comes in the constructor. `getBean` in the middle of a method is a **Service Locator**.
```

```notes
5 = "Effective Java, items 1 and 2: prefer a static factory to a constructor; a builder when there are many parameters."
```

## Charge.java

```java
import java.time.LocalDate;
import java.util.Objects;

public record Charge(String order, long amount,
        String method, LocalDate dueDate) {
    public Charge {   // compact constructor
        Objects.requireNonNull(order, "order");
        Objects.requireNonNull(method, "method");
        if (amount <= 0) throw new
            IllegalArgumentException(
                "amount must be positive");
    }

    public static Builder builder() {
        return new Builder();
    }

    public static final class Builder {
        private String order;
        private long amount;
        private String method = "PIX";
        private LocalDate dueDate;
        public Builder order(String o) {
            order = o; return this;
        }
        public Builder amount(long a) {
            amount = a; return this;
        }
        public Builder method(String m) {
            method = m; return this;
        }
        public Builder dueDate(LocalDate d) {
            dueDate = d; return this;
        }
        public Charge build() {
            return new Charge(order, amount,
                method, dueDate);
        }
    }

    public static void main(String[] args) {
        System.out.println(Charge.builder()
            .order("P-1").amount(1990).build());
        try {
            Charge.builder().order("P-2").build();
        } catch (IllegalArgumentException e) {
            System.out.println("build() refused: "
                + e.getMessage());
        }
    }
}
```

```output
Charge[order=P-1, amount=1990, method=PIX, dueDate=null]
build() refused: amount must be positive
```

```notes
6 = "Runs on every new, including the one in build(): no Charge is born invalid."
21 = "Default in the builder: only whoever needs to changes it."
```

## incidente-builder.log

{{quiz:c3-incident-1}}

# Wrap and notify

- Decorator adds and stacks, Proxy controls access, Adapter swaps the interface; the first two have the same shape.
- In a retry decorator, the operation must be idempotent, or it charges twice.
- @EventListener runs inside the transaction; an external effect goes in a @TransactionalEventListener after the commit.

## ideia.md

```md
# Wrap without touching, notify without knowing
The gift gets a box, paper and ribbon: each layer adds, and the order matters. The plug adapter adds nothing: it only fits.
- **Decorator**: same interface, adds and stacks: `new BufferedReader(new FileReader(f))`.
- **Proxy**: same shape, but controls access: Spring puts one in front of the `@Transactional` bean.
- **Adapter**: swaps the interface. The gateway's SDK (Software Development Kit) sits behind your `Gateway` interface.
- **Observer**: the publisher does not know the listeners: `ApplicationEventPublisher` and `@EventListener`.
- **Template Method**: the base fixes the script and you fill in one step.
```

```notes
4 = "It is the object Spring injects in place of your bean; only what goes through it is intercepted."
6 = "`@EventListener` runs right away, on the same thread and inside the publisher's transaction. `@TransactionalEventListener` waits for the transaction: by default, it only runs after the commit."
```

```panel
kind = "table"
title = "Where Spring and Java already use them"
header = ["Pattern", "Where"]
rows = [
  ["Strategy", "Comparator, PasswordEncoder, injected List of implementations"],
  ["Factory", "BeanFactory, @Bean methods, List.of"],
  ["Builder", "RestClient.builder(), ResponseEntity, HttpSecurity"],
  ["Decorator / Proxy", "proxies of @Transactional, @Async, @Cacheable; BufferedReader"],
  ["Adapter", "HandlerAdapter; InputStreamReader"],
  ["Observer", "ApplicationEventPublisher, @EventListener"],
  ["Template Method", "OncePerRequestFilter; by callback, JdbcTemplate and TransactionTemplate"],
]
```

## Wrapping.java

```java
import java.util.*;

public class Wrapping {
    interface Gateway {
        String charge(String order, long cents);
    }

    // charges and loses the 1st response on the way
    static class FlakyGateway implements Gateway {
        final List<String> effective = new ArrayList<>();
        final Map<String, String> byKey =
            new HashMap<>();
        final boolean honorsKey;
        int calls = 0;
        FlakyGateway(boolean honorsKey) {
            this.honorsKey = honorsKey;
        }
        public String charge(String order, long c) {
            calls++;
            if (honorsKey
                    && byKey.containsKey(order))
                return byKey.get(order);
            String id = "CB-" + (effective.size() + 1);
            effective.add(id + " (" + order + ")");
            byKey.put(order, id);
            if (calls == 1)
                throw new RuntimeException(
                    "timeout reading the response");
            return id;
        }
    }

    record WithLog(Gateway target) implements Gateway {
        public String charge(String order, long c) {
            System.out.println("  log: " + order);
            String r = target.charge(order, c);
            System.out.println("  log: ok " + r);
            return r;
        }
    }

    record WithRetry(Gateway target, int attempts)
            implements Gateway {
        public String charge(String order, long c) {
            for (int i = 1; ; i++) {
                try {
                    return target.charge(order, c);
                } catch (RuntimeException e) {
                    System.out.println(
                        "  retry: " + i + " failed");
                    if (i == attempts) throw e;
                }
            }
        }
    }

    static void run(String order, boolean key) {
        var gw = new FlakyGateway(key);
        Gateway g = new WithLog(new WithRetry(gw, 3));
        g.charge(order, 19_990);
        System.out.println("effective charges: "
            + gw.effective);
    }

    public static void main(String[] args) {
        System.out.println("== without key");
        run("P-7", false);
        System.out.println("== with key");
        run("P-8", true);
    }
}
```

```output
== without key
  log: P-7
  retry: 1 failed
  log: ok CB-2
effective charges: [CB-1 (P-7), CB-2 (P-7)]
== with key
  log: P-8
  retry: 1 failed
  log: ok CB-1
effective charges: [CB-1 (P-8)]
```

```notes
27 = "The gateway charged; the caller does not know. Repeating charges again."
59 = "Every layer has the same interface: stack them in any order; the order changes what each sees."
```

```panel
kind = "text"
title = "Retry only on an idempotent operation"
lines = [
  "A read timeout does not say whether the charge happened.",
  "With the key (the order id), the gateway returns the same response instead of charging again.",
]
```

## incidente-email.log

{{quiz:c4-incident-1}}

# The rest of the creational family

- A static factory has a name (of, valueOf); a factory method lets a subclass choose the class; an abstract factory returns a matching family.
- A Spring bean is a managed singleton; a hand-written static one is global state that tests cannot swap.
- A prototype is copied; a shallow copy still shares the mutable lists.

## idea.md

```md
# Who decides what gets born
- **Static factory** (`Money.ofReais(3)`): a clear name. Skip it when a constructor is plain enough.
- **Factory method**: an abstract `newParser()` that each subclass fills. Skip it with a single product.
- **Abstract factory**: one per payment provider, returning its client *and* its signature checker, so they never mix. Skip it for one product.
- **Singleton**: let the container do it. Skip `getInstance()`.
- **Prototype**: copy a configured object. Skip it if building is cheap.
```

```panel
kind = "table"
title = "Name the need"
header = ["Need", "Pattern"]
rows = [
  ["a clearer constructor", "static factory"],
  ["matching objects", "abstract factory"],
  ["a copy to tweak", "prototype"],
]
```

## Creational.java

```java
import java.util.*;

public class Creational {
    record Money(long cents) {
        // static factory: a name and a unit
        static Money ofReais(long reais) {
            return new Money(reais * 100);
        }
    }

    static class Report {
        final List<String> columns;

        Report(List<String> columns) {
            this.columns = columns;
        }

        Report shallowCopy() { // prototype
            return new Report(columns);
        }

        Report deepCopy() {
            return new Report(
                new ArrayList<>(columns));
        }
    }

    public static void main(String[] args) {
        System.out.println(Money.ofReais(3));
        var base = new Report(
            new ArrayList<>(List.of("date")));
        var safe = base.deepCopy();
        safe.columns.add("tax");
        System.out.println("deep:    "
            + base.columns);
        var risky = base.shallowCopy();
        risky.columns.add("cost");
        System.out.println("shallow: "
            + base.columns);
    }
}
```

```output
Money[cents=300]
deep:    [date]
shallow: [date, cost]
```

```notes
17 = "Same list in both objects: the trap of prototype."
```

## trap-family.java

{{quiz:c6-trap-1}}

# Going deeper: what the interviewer digs into

- A @Component filter inside the security chain runs twice.
- On AFTER_COMMIT, writing requires REQUIRES_NEW, and a mandatory effect goes to an outbox, because an in-memory event vanishes on a crash.
- A retry outside the breaker counts every attempt; inside, only the result.

## incidente-filtro.log

{{quiz:c5-incident-1}}

## limites.md

```md
# The limits of the proxy and the event
- The proxy has a physical boundary: `this.reserve()` does not go through it (details on the Spring island).
- A repository in an AFTER_COMMIT listener joins the already finished transaction: it writes nothing, with no exception.
- The fix is `@Transactional(propagation = REQUIRES_NEW)`. Since Spring 6.1, any other propagation there (except NOT_SUPPORTED) breaks startup.
- An application event lives in memory: a crash between the commit and the listener loses it. A mandatory effect goes to an outbox or to Modulith's registry.
- Choosing an implementation by name without `getBean`: an injected `Map<String, Interface>`, or `ObjectProvider` for a lazy, optional or new instance.
```

```panel
kind = "flow"
title = "Decorator order"
caption = "With the circuit open, the retry fails fast. Retry inside: the breaker sees only the final result. Whatever the order, retry only wraps an idempotent operation."
steps = [
  "retry outside",
  "breaker",
  "gateway",
]
```
