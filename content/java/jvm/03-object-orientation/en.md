+++
title = "Object orientation"
npc = "Master Nonato Torra"
hello = [
  "When the whistle shouts \"roast!\", every bean goes into the oven its own way.",
  "I don't ask if it's arabica or robusta. The bean knows.",
]
after = "There's only one whistle; the bean decides how dark it roasts."

[techniques.dynamic-dispatch]
name = "The object chooses"
desc = "With overriding, the JVM runs the version of the object's class, not the one of the variable's type."

[techniques.overload-at-compile-time]
name = "Overloading belongs to javac"
desc = "Among methods with the same name, the compiler chooses by the argument's declared type, and the choice is fixed in the bytecode."

[techniques.no-final-on-proxy]
name = "No final on the proxy"
desc = "Spring's CGLIB proxy is a subclass: a final or private method is not intercepted and runs without a transaction."
+++

# Who chooses the method: the object or the compiler

- Overriding is decided at run time by the object's class. Overloading is decided at compile time by the declared type.
- final prevents overriding, but the calls the method makes stay virtual: that is the template method.
- A cast changes the compiler's choice, not the object: (Pix) p over a Boleto (a Brazilian payment slip) compiles and throws ClassCastException.

## ideia.md

```md
# The waiter and the kitchen
- `Coffee c` can point to an `Arabica` or a `Robusta`.
- **Overriding**: in `c.roast()`, the JVM (Java Virtual Machine) follows the reference and runs the **object**'s version.
- **Overloading**: same name, different parameters. javac chooses by the **declared** type, before running.
- Overloading looks at the order slip (the variable). Overriding looks at the pan (the object).
```

```notes
4 = "`static`, `private` and `final` are also decided at compile time. The same `static` in the child hides, it does not override."
```

```panel
kind = "table"
title = "Overloading × overriding"
header = ["", "Overloading", "Overriding"]
rows = [
  ["Who decides", "javac", "the JVM"],
  ["When", "compile time", "run time"],
  ["Looks at", "declared type", "object's class"],
  ["Example", "`weigh(c)`", "`c.roast()`"],
]
```

## Dispatch.java

```java
import java.util.List;

public class Dispatch {
    static abstract class Coffee {
        abstract int minutes();
        final String roast() {
            return getClass().getSimpleName()
                + ": " + minutes() + " min";
        }
    }
    static class Arabica extends Coffee {
        int minutes() { return 12; }
    }
    static class Robusta extends Coffee {
        int minutes() { return 15; }
    }

    static String weigh(Coffee c) { return "weigh(Coffee)"; }
    static String weigh(Arabica a) {
        return "weigh(Arabica)";
    }

    public static void main(String[] args) {
        for (Coffee c : List.of(new Arabica(),
                                new Robusta())) {
            System.out.println(c.roast());
        }
        Coffee asCoffee = new Arabica();
        Arabica asArabica = new Arabica();
        System.out.println(weigh(asCoffee));
        System.out.println(weigh(asArabica));
    }
}
```

```output
Arabica: 12 min
Robusta: 15 min
weigh(Coffee)
weigh(Arabica)
```

```notes
6 = "The `final` locks `roast()`, not `minutes()`: inside it, `this` is still the Arabica."
30 = "The object is an Arabica, but javac only saw Coffee and wrote `weigh(Coffee)` into the bytecode (invokestatic)."
```

```panel
kind = "flow"
title = "What happens in c.minutes()"
steps = [
  "compile time",
  "the object on the heap points to its class",
  "the class's method table",
  "code executed",
]
```

# Program to the contract

- An interface is a contract for unrelated types, and it is the default. An abstract class holds the state and skeleton of a closed family.
- Polymorphism makes injection work: Spring injects every implementation into a List, and the Map replaces the if with dispatch.
- I prefer composition to inheritance: the base class is fragile.
- An open set calls for an interface. A closed set calls for sealed and a switch with no default.

## ideia.md

```md
# Open: interface. Closed: sealed.
- **Interface**: a contract that unrelated types sign. It is the default.
- **Abstract class**: state, constructor and a shared skeleton, in a closed family.
- **Inheritance** couples the child to the parent. Prefer **composition**.
- Open set: an interface and injection, instead of one `if` per type. Closed set: `sealed` and `switch`.
```

```notes
4 = "Fragile base class: a new or changed method in the parent changes every child, with no compile error."
```

```panel
kind = "table"
title = "Abstract class × interface"
header = ["", "Abstract", "Interface"]
rows = [
  ["State", "yes", "no, only constants"],
  ["Constructor", "yes", "no"],
  ["How many per class", "one", "many"],
  ["When", "shared skeleton", "a capability of unrelated types"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## Gateways.java

```java
import java.util.*;
import java.util.stream.Collectors;

public class Gateways {
    sealed interface PaymentType
            permits Pix, Boleto, Card {}

    interface Gateway {
        String method();
        String charge(long cents);
    }
    record Pix() implements Gateway, PaymentType {
        public String method() { return "PIX"; }
        public String charge(long c) {
            return "pix " + c;
        }
    }
    record Boleto() implements Gateway, PaymentType {
        public String method() { return "BOLETO"; }
        public String charge(long c) {
            return "boleto " + (c + 350);
        }
    }
    record Card() implements Gateway, PaymentType {
        public String method() { return "CARD"; }
        public String charge(long c) {
            return "card " + c * 103 / 100;
        }
    }

    static class Checkout {
        final Map<String, Gateway> byMethod;
        Checkout(List<Gateway> gateways) {
            byMethod = gateways.stream()
                .collect(Collectors.toMap(
                    Gateway::method, g -> g));
        }
        String charge(String m, long cents) {
            return byMethod.get(m).charge(cents);
        }
    }

    static String channel(PaymentType m) {
        return switch (m) {
            case Pix p -> "Pix key";
            case Boleto b -> "digitable line";
            case Card c -> "acquirer";
        };
    }

    public static void main(String[] a) {
        var checkout = new Checkout(List.of(
            new Pix(), new Boleto(), new Card()));
        for (var m : List.of("PIX", "BOLETO",
                             "CARD"))
            System.out.println(
                checkout.charge(m, 10_000));
        System.out.println("boleto goes through "
            + channel(new Boleto()));
    }
}
```

```output
pix 10000
boleto 10350
card 10300
boleto goes through digitable line
```

```notes
33 = "In Spring, the `@Service` receives the List: it injects every `@Component` that implements the interface."
44 = "No default: a new subtype breaks the compilation exactly here."
```

# The proxy is a subclass of yours

- Spring applies @Transactional through a CGLIB proxy: a subclass that overrides the method, opens the transaction and delegates to the real bean.
- A final or private method is not overridden: it runs in the proxy, without a transaction and with the injected fields null.
- There is no error at startup. A transaction that vanishes plus a NullPointerException on an injected field: I look for final and private.

## ideia.md

```md
# The @Autowired gets a subclass
- Spring creates a **CGLIB** (Code Generation Library) proxy: a subclass of your service.
- It only intercepts what it can **override**. It is the dispatch of chapter 1.
```

```panel
kind = "flow"
title = "A call with @Transactional"
caption = "With `final` or `private`, the arrow stops at the proxy."
steps = [
  "controller",
  "proxy (subclass)",
  "begin",
  "real bean",
  "commit",
]
```

## ProxyWithFinalMethod.java

```java
public class ProxyWithFinalMethod {
    static class Repo {
        void save(String s) {
            System.out.println("saved: " + s);
        }
    }

    static class Service {
        Repo repo; // null in the proxy
        void charge(String c) { repo.save(c); }
        final void urgent(String c) {
            repo.save(c + " urgent");
        }
    }

    // what Spring generates: a subclass
    static class ServiceProxy extends Service {
        final Service target;
        ServiceProxy(Service target) {
            this.target = target;
        }
        @Override void charge(String c) {
            System.out.println("[proxy] begin");
            target.charge(c);
            System.out.println("[proxy] commit");
        }
    }

    public static void main(String[] args) {
        var real = new Service();
        real.repo = new Repo();
        Service bean = new ServiceProxy(real);
        System.out.println("charge:");
        bean.charge("Ana");
        System.out.println("urgent:");
        try {
            bean.urgent("Bia");
        } catch (NullPointerException e) {
            System.out.println("NullPointerException");
        }
    }
}
```

```output
charge:
[proxy] begin
saved: Ana
[proxy] commit
urgent:
NullPointerException
```

```notes
9 = "The proxy is another instance, created without injection: its fields were never filled."
24 = "From here on, `this` is the real bean. If `charge` called another method through `this`, the call would skip the proxy."
37 = "Dispatch finds the superclass's `final` method and runs it with `this` = proxy."
```

## incidente-final.log

{{quiz:c3-incident-1}}

# Modeling data: entity, record and enum

- The entity guards its own rule: debit(amount) refuses a negative balance, and the service cannot leave it invalid.
- A record is immutable data with equals and hashCode by value. It serves as DTO, event and key, not as a JPA entity.
- An enum with @Enumerated and no parameter stores the ordinal: inserting a constant in the middle corrupts the database. Use EnumType.STRING.

## ideia.md

```md
# Receipt, traffic light and ATM
- A **record** is the receipt: immutable, with `equals` by value. It serves as DTO (Data Transfer Object), event and map key.
- An **enum** is the traffic light: a closed set, with fields and behavior.
- **Encapsulating** is the ATM: it shows the buttons and hides the vault.
- The JPA (Jakarta Persistence API) entity stays a class: Hibernate needs a proxy and to fill fields. Convert to a record at the edge.
```

```panel
kind = "table"
title = "Do × avoid"
header = ["Do", "Avoid"]
rows = [
  ["`debit(amount)` that validates", "`setBalance(amount)`"],
  ["`private final` and a constructor", "public field"],
  ["record at the edge", "record as `@Entity`"],
]
```

## Modeling.java

```java
import java.util.*;

public class Modeling {
    record Address(String zip, String number) {
        Address {
            if (!zip.matches("\\d{8}"))
                throw new IllegalArgumentException(
                    "invalid zip: " + zip);
        }
    }

    enum Status {
        CREATED, PAID, SHIPPED, DELIVERED;
        boolean canMoveTo(Status p) {
            return p.ordinal() == ordinal() + 1;
        }
    }

    public static void main(String[] args) {
        var a = new Address("01310100", "1000");
        var b = new Address("01310100", "1000");
        System.out.println("equals " + a.equals(b)
            + ", == " + (a == b));
        var set = new HashSet<>(List.of(a, b));
        System.out.println("set: " + set.size());
        try {
            new Address("123", "1");
        } catch (IllegalArgumentException e) {
            System.out.println(e.getMessage());
        }
        System.out.println("PAID -> SHIPPED: "
            + Status.PAID.canMoveTo(Status.SHIPPED));
        System.out.println("PAID ordinal: "
            + Status.PAID.ordinal());
        final List<String> tags = new ArrayList<>();
        tags.add("promo");
        System.out.println("tags: " + tags);
    }
}
```

```output
equals true, == false
set: 1
invalid zip: 123
PAID -> SHIPPED: true
PAID ordinal: 1
tags: [promo]
```

```notes
5 = "The compact constructor validates before assigning."
24 = "In a plain class, without equals and hashCode, it would be 2: identity would count."
33 = "It is the position in the declaration: it changes if someone inserts a constant before it. JPA's `@Enumerated` with no parameter stores this number; with `EnumType.STRING`, it stores the name."
35 = "`final` protects the reference, not the object. For an immutable list, `List.copyOf`."
```

## incidente-enum.log

{{quiz:c4-incident-1}}

# Deeper: what the interviewer digs into

- Liskov: code written for the supertype works with the subtype. The subtype demands no more, promises no less and keeps the invariants.
- Symptom: instanceof or try/catch around a polymorphic call. Fix: split out the capability and test the contract.
- Conflicting defaults: the class wins, the most specific interface wins, and a tie forces an override.
- A sealed switch with record patterns is exhaustive. If the jar changes without a recompile, you get MatchException.

## armadilha.java

{{quiz:c5-trap-1}}

## liskov-e-defaults.md

```md
# Liskov and the defaults
- **Liskov** (the L in SOLID): code written for the supertype works, unchanged, with the subtype.
- The smell: `instanceof` or `try/catch` around a polymorphic call.
- Fix: split out the capability (`Reversible`). Catch it early with an abstract contract test, inherited by each implementation.
- **Conflicting defaults**: the class wins, then the most specific interface. On a tie, override and call `X.super.m()`.
```

```notes
2 = "`List.of` is Liskov broken on purpose: the List javadoc calls `add` an optional operation."
```

```panel
kind = "table"
title = "The three default rules"
header = ["Rule", "Example"]
rows = [
  ["1. The class wins", "the method inherited from the superclass beats the default"],
  ["2. The most specific wins", "`B extends A`: B's default applies"],
  ["3. Tie: override", "`Auditable.super.tag()`"],
]
```

## Patterns.java

```java
public class Patterns {
    sealed interface Payment
            permits Pix, Boleto, Card {}
    record Installments(int n) {}
    record Pix(long amount) implements Payment {}
    record Boleto(long amount, String line)
            implements Payment {}
    record Card(long amount, Installments installments)
            implements Payment {}

    static String analyze(Payment p) {
        return switch (p) {
            case Pix(var v) -> "pix of " + v;
            case Boleto(var v, var l) -> "boleto of " + v;
            case Card(var v, Installments(var n))
                    when n > 12 -> "long installment plan";
            case Card(var v, Installments(var n)) ->
                "card in " + n + "x";
        };
    }

    public static void main(String[] a) {
        System.out.println(analyze(new Pix(5_000)));
        System.out.println(analyze(
            new Boleto(8_000, "0019")));
        System.out.println(analyze(
            new Card(9_000, new Installments(18))));
        System.out.println(analyze(
            new Card(9_000, new Installments(3))));
    }
}
```

```output
pix of 5000
boleto of 8000
long installment plan
card in 3x
```

```notes
12 = "No default: if the jar with the interface gains a subtype and you do not recompile, the synthetic default throws MatchException."
16 = "The `when` guard adds a condition to the case."
```

```panel
kind = "list"
title = "Records in Hibernate"
items = [
  "`@Embeddable` on a record since Hibernate 6.2 (Spring Boot 3.1+): `Address`, `Money`.",
  "Read projection: `select new com.acme.OrderSummary(o.id, o.total) from Order o`.",
]
```
