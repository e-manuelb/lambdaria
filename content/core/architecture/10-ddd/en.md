+++
title = "DDD: domain, aggregates and bounded contexts"
npc = "Interpreter Ondina"
hello = [
  "On every island, \"customer\" means something different.",
  "I don't mix the languages. Each island speaks its own.",
]
after = "Want to change the block? Ask the root, never the pieces."

[techniques.change-through-root]
name = "Only through the root"
desc = "The aggregate's children are added and changed only through methods of the root, which checks the invariant; never save the child directly."

[techniques.value-object]
name = "Value object"
desc = "An immutable type that validates itself in the constructor replaces loose text: an invalid ZIP code never even exists (in Java, a record instead of the String)."

[techniques.reference-by-id]
name = "Another aggregate by id"
desc = "Keep the other aggregate's id, not the object: the transaction stays within one aggregate and nothing drags in half the database (in Java, Long customerId, not @ManyToOne Customer)."
+++

# The same word, four models

- A bounded context is the boundary where a model and its language hold: the Customer of Collections is not the Customer of Invoicing, and each has its own, linked only by id.
- Ubiquitous language: the name the business uses in the meeting is the class name (Receivable, DunningSchedule); translation is where the requirement gets lost.
- I cut a service or module by context, not by noun: the 80-field Customers service is the classic mistake. Context is a design decision; becoming a service, a deploy one.
- The core domain (what sets the business apart) deserves the best model; the generic part (login, email, gateway) is bought.

## ideia.md

```md
# The same word, four models
- **DDD** (Domain-Driven Design): the code speaks the language of the business.
- For sales, **customer** is who signed the plan. For finance, it is who owes money.
- **Ubiquitous language**: the name from the meeting is the class name. Finance says "receivable"? The code has `Receivable`.
- **Bounded context**: the boundary where a model and its language hold. Inside it, "customer" has a single meaning.
- Each context has its own `Customer`, linked by id, by events or by a small **API** (Application Programming Interface). Never by the tables.
- Cut a service or module **by context, not by noun**.
- **Core domain**, what sets the business apart, gets the best model. The generic part (login, email, gateway) is bought off the shelf.
```

```notes
5 = "Modular monolith first: one package per context. Becoming a separate service is a deploy decision."
```

```panel
kind = "table"
title = "Customer in four contexts"
caption = "Four models, linked only by id."
header = ["Context", "What \"customer\" means"]
rows = [
  ["Subscriptions", "subscriber: plan and period"],
  ["Invoicing", "billed party: tax data"],
  ["Collections", "debtor: arrears, contact, agreements"],
  ["Payments", "payer: saved card (token)"],
]
```

## incidente-clientes.txt

{{quiz:c1-incident-1}}

# Value without identity

- An entity has an identity that survives changes to its attributes (order 4512); a value object is defined only by its values (Money, Email, Cpf; a CPF is Brazil's individual taxpayer ID), is immutable, and two equal ones are interchangeable.
- In Java 21, a value object is a record with a compact constructor: it validates and normalizes at birth, so an invalid value does not exist and equals comes for free.
- Replacing String cpf with a Cpf record removes scattered validation and makes the compiler refuse a ZIP code where a CPF is expected.

## ideia.md

```md
# Value without identity
- An **entity** has an identity: order 4512 is still itself when it changes address.
- A **value object** is just its values: `Money`, `Email`. Immutable; two equal ones are interchangeable.
- A R$ 20 bill is worth any other. Your cart is yours, even if you swap half the purchases.
- In Java 21: **record with a compact constructor**. It validates at birth, and `equals` comes for free.
- `String cpf` in 40 methods: validated here, forgotten there. The **CPF** becomes `record Cpf`, and the compiler refuses a **ZIP code** in its place.
```

```panel
kind = "table"
title = "The two blocks"
header = ["", "Entity", "Value object"]
rows = [
  ["Defines", "identity", "the values"],
  ["Changes?", "yes", "no: swap for another"],
  ["Equal when", "same id", "same content"],
  ["Examples", "`Order`, `User`", "`Money`, `Email`, `ZipCode`"],
]
```

## Values.java

```java
import java.math.BigDecimal;
import java.math.RoundingMode;

public class Values {
    record Email(String value) {
        Email {
            if (!value.matches("[^@]+@[^@]+\\..+"))
                throw new IllegalArgumentException(
                    "invalid email: " + value);
            value = value.toLowerCase();
        }
    }

    record Money(BigDecimal value) {
        Money {
            if (value.signum() < 0)
                throw new IllegalArgumentException(
                    "negative value");
            value = value.setScale(2,
                RoundingMode.HALF_EVEN);
        }
        static Money brl(String v) {
            return new Money(new BigDecimal(v));
        }
    }

    record Cpf(String value) {
        Cpf {
            value = value.replaceAll("\\D", "");
            if (value.length() != 11)
                throw new IllegalArgumentException(
                    "invalid CPF: " + value);
        }
    }

    record ZipCode(String value) {}

    static void register(Cpf cpf, ZipCode zip) {}
    // register(zip, cpf); -> does not compile

    public static void main(String[] args) {
        System.out.println(new Email("Ana@Shop.com")
            .equals(new Email("ana@shop.com")));
        System.out.println(Money.brl("19.9")
            .equals(Money.brl("19.90")));
        System.out.println(Money.brl("19.9"));
        System.out.println(new Cpf("123.456.789-09"));
        try {
            new Email("bia@shop");
        } catch (IllegalArgumentException e) {
            System.out.println("rejected: "
                + e.getMessage());
        }
    }
}
```

```output
true
true
Money[value=19.90]
Cpf[value=12345678909]
rejected: invalid email: bia@shop
```

```notes
6 = "Compact constructor: runs before the fields are assigned. You can validate and rewrite the parameter."
19 = "`BigDecimal.equals` compares the scale: without this, 19.9 and 19.90 would be different."
39 = "With `String, String`, the swap would compile and the bug would go to production."
```

```typescript name=values.ts
class Email {
  readonly value: string;
  constructor(value: string) {
    if (!/^[^@]+@[^@]+\..+$/.test(value))
      throw new RangeError(`invalid email: ${value}`);
    this.value = value.toLowerCase();
  }
  equals(other: Email) { return this.value === other.value; }
}

class Money {
  readonly cents: number;
  private constructor(cents: number) { this.cents = cents; }
  static brl(text: string): Money {
    if (!/^\d+(\.\d{1,2})?$/.test(text))
      throw new RangeError(`invalid value: ${text}`);
    return new Money(Math.round(Number(text) * 100));
  }
  equals(other: Money) { return this.cents === other.cents; }
  toString() { return `R$ ${(this.cents / 100).toFixed(2)}`; }
}

class Cpf {
  readonly #digits: string;
  constructor(text: string) {
    this.#digits = text.replace(/\D/g, "");
    if (this.#digits.length !== 11)
      throw new RangeError(`invalid CPF: ${text}`);
  }
  toString() { return this.#digits; }
}

class ZipCode {
  readonly #text: string;
  constructor(text: string) { this.#text = text; }
  toString() { return this.#text; }
}

function register(cpf: Cpf, zip: ZipCode) {}
// register(zip, cpf); -> does not compile

console.log(new Email("Ana@Shop.com")
  .equals(new Email("ana@shop.com")));
console.log(Money.brl("19.9").equals(Money.brl("19.90")));
console.log(String(Money.brl("19.9")));
console.log(String(new Cpf("123.456.789-09")));
try {
  new Email("bia@shop");
} catch (error) {
  console.log(`rejected: ${(error as Error).message}`);
}
```

```output
true
true
R$ 19.90
12345678909
rejected: invalid email: bia@shop
```

```notes
3 = "The constructor runs at birth: it validates and normalizes before anyone holds the object."
17 = "Integer cents: \"19.9\" and \"19.90\" both become 1990, so they are equal."
40 = "With two plain strings, the swap would compile and the bug would go to production."
```

## armadilha.java

{{quiz:c2-trap-1}}

# The aggregate guards the rule

- An aggregate is the group that changes together to protect an invariant: the subscription and its users, with at most N users.
- The root is the only door: nobody saves a child directly, and there is one repository per root, not per table.
- Counting and inserting outside the root causes write skew: two requests read 3, both write, and the plan of 4 ends up with 5, with no error in the log.
- With @Version on the root, the second write loses (ObjectOptimisticLockingFailureException), reloads, tries again, and the rule sees the new state.

## ideia.md

```md
# The aggregate guards the rule
- **Aggregate**: the group that changes together to protect an **invariant**. The subscription and its users: at most N.
- At the express checkout, "up to 10 items" is checked by looking at the whole cart, not each product.
- The **root** is the only door. Nobody outside holds a subscription's user or saves it directly.
- **One repository per root**, not per table: it loads and saves the whole aggregate.
- An aggregate is not a **JPA** entity (Jakarta Persistence API). JPA lets you navigate and save anything; DDD asks for limits.
```

```panel
kind = "flow"
title = "Straight to the table, plan of 4"
caption = "Different rows: nothing conflicts in the database, no error in the log. This is **write skew**."
steps = [
  "Req A counts 3",
  "Req B counts 3",
  "A writes Davi",
  "B writes Eva",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## SubscriptionAggregate.java

```java
import java.util.*;

public class SubscriptionAggregate {
    record Email(String value) {} // the one from ch. 2

    static final class User { // entity
        final Email email;
        String name; // changes and stays the same
        User(Email e, String n) {
            email = e; name = n;
        }
    }

    static final class Subscription { // the root
        final String id;
        final int limit;
        private final List<User> users =
            new ArrayList<>();
        long version; // the repository controls it

        Subscription(String id, int limit) {
            this.id = id; this.limit = limit;
        }

        void addUser(Email e, String n) {
            if (users.size() >= limit)
                throw new IllegalStateException(
                    "limit of " + limit
                    + " users reached");
            users.add(new User(e, n));
        }

        Subscription copy() { // "read from the database"
            var c = new Subscription(id, limit);
            c.users.addAll(users);
            c.version = version;
            return c;
        }
    }

    static final class Repository {
        final Map<String, Subscription> database =
            new HashMap<>();

        Subscription find(String id) {
            return database.get(id).copy();
        }

        void save(Subscription s) {
            var current = database.get(s.id);
            if (current != null
                    && current.version != s.version)
                throw new IllegalStateException(
                    "conflict: read at version "
                    + s.version + ", database is at "
                    + current.version);
            s.version++;
            database.put(s.id, s.copy());
        }
    }

    static Email email(String n) {
        return new Email(n + "@shop.com");
    }

    public static void main(String[] args) {
        var repo = new Repository();
        var fresh = new Subscription("sub-1", 4);
        for (var n : List.of("ana", "bia", "caio"))
            fresh.addUser(email(n), n);
        repo.save(fresh);
        System.out.println("3 users, version "
            + fresh.version);

        var req1 = repo.find("sub-1");
        var req2 = repo.find("sub-1");
        req1.addUser(email("davi"), "Davi");
        req2.addUser(email("eva"), "Eva");
        repo.save(req1);
        System.out.println("req1 saved → version "
            + req1.version);
        try {
            repo.save(req2);
        } catch (IllegalStateException e) {
            System.out.println("req2 rejected → "
                + e.getMessage());
        }
        var retry = repo.find("sub-1");
        try {
            retry.addUser(
                email("eva"), "Eva");
        } catch (IllegalStateException e) {
            System.out.println("req2 reloads"
                + " (version " + retry.version + ") → "
                + e.getMessage());
        }
    }
}
```

```output
3 users, version 1
req1 saved → version 2
req2 rejected → conflict: read at version 1, database is at 2
req2 reloads (version 2) → limit of 4 users reached
```

```notes
25 = "The rule can only live here: only the root sees all the users."
51 = "It is the `UPDATE ... WHERE id = ? AND version = ?`: 0 rows updated = conflict."
```

```typescript name=subscription-aggregate.ts
type User = { email: string; name: string }; // entity

class Subscription { // the root
  readonly id: string;
  readonly limit: number;
  #users: User[] = [];
  version = 0; // the repository controls it

  constructor(id: string, limit: number) {
    this.id = id;
    this.limit = limit;
  }

  addUser(email: string, name: string) {
    if (this.#users.length >= this.limit)
      throw new Error(`limit of ${this.limit} users reached`);
    this.#users.push({ email, name });
  }

  copy(): Subscription { // "read from the database"
    const c = new Subscription(this.id, this.limit);
    c.#users = [...this.#users];
    c.version = this.version;
    return c;
  }
}

class Repository {
  #database = new Map<string, Subscription>();

  find(id: string): Subscription {
    return this.#database.get(id)!.copy();
  }

  save(s: Subscription) {
    const current = this.#database.get(s.id);
    if (current && current.version !== s.version)
      throw new Error(`conflict: read at version ${s.version}`
        + `, database is at ${current.version}`);
    s.version++;
    this.#database.set(s.id, s.copy());
  }
}

const email = (n: string) => `${n}@shop.com`;
const why = (e: unknown) => (e as Error).message;

const repo = new Repository();
const fresh = new Subscription("sub-1", 4);
for (const n of ["ana", "bia", "caio"])
  fresh.addUser(email(n), n);
repo.save(fresh);
console.log(`3 users, version ${fresh.version}`);

const req1 = repo.find("sub-1");
const req2 = repo.find("sub-1");
req1.addUser(email("davi"), "Davi");
req2.addUser(email("eva"), "Eva");
repo.save(req1);
console.log(`req1 saved → version ${req1.version}`);
try {
  repo.save(req2);
} catch (e) {
  console.log(`req2 rejected → ${why(e)}`);
}
const retry = repo.find("sub-1");
try {
  retry.addUser(email("eva"), "Eva");
} catch (e) {
  console.log("req2 reloads "
    + `(version ${retry.version}) → ${why(e)}`);
}
```

```output
3 users, version 1
req1 saved → version 2
req2 rejected → conflict: read at version 1, database is at 2
req2 reloads (version 2) → limit of 4 users reached
```

```notes
15 = "The rule can only live here: only the root sees all the users."
37 = "It is the `UPDATE ... WHERE id = ? AND version = ?`: 0 rows updated = conflict."
```

```panel
kind = "list"
track = "java"
title = "In Spring Boot"
items = [
  "`@Version` on the root.",
  "Children with `@OneToMany(cascade = ALL, orphanRemoval = true)`.",
  "No `SubscriptionUserRepository`.",
  "The conflict arrives as `ObjectOptimisticLockingFailureException`: reload and try again.",
  "Editing a field of an existing child does not bump the root's version: use `OPTIMISTIC_FORCE_INCREMENT`.",
]
```

```panel
kind = "list"
track = "js-ts"
title = "In TypeScript with SQL"
items = [
  "A `version` column in the root's table.",
  "Save with `UPDATE ... WHERE id = ? AND version = ?`: 0 rows is a conflict; retry.",
  "The root's repository writes the children too.",
  "A child change also bumps the version.",
]
```

# Boundaries: id, event and translator

- Another aggregate I reference by id (Long customerId), not by @ManyToOne: it makes clear that changing it is another transaction and does not drag in half the database through lazy loading.
- One transaction changes one aggregate; the rest reacts to a domain event (InvoiceClosed), each in its own transaction, with eventual consistency agreed with the business.
- The anti-corruption layer translates the outside model (gateway, legacy) into my language in one place; without it, I become a conformist without having chosen to.

## ideia.md

```md
# Boundaries: id, event and translator
- Another aggregate, **by id only**: `Long customerId`, not `@ManyToOne Customer`.
- **One transaction changes one aggregate.** The rest changes later, each in its own.
- What announces it is the **domain event**, in the past tense: `InvoiceClosed`.
- The delay between the two is **eventual consistency**, agreed with the business.
- **Conformist**: I adopt the outside model as it comes.
- **Anti-corruption layer**: a translator at the boundary puts the outside model in my language, in one place.
```

```notes
4 = "In Spring Data, `AbstractAggregateRoot.registerEvent` publishes on `save()`, in memory and inside the transaction. Only `@TransactionalEventListener` waits for the commit."
```

```panel
kind = "flow"
title = "Context map of collections"
steps = [
  "Subscriptions",
  "Invoicing",
  "Collections",
  "Payments",
]
```

## incidente-fechamento.log

{{quiz:c4-incident-1}}

## AntiCorruptionLayer.java

```java
import java.math.BigDecimal;
import java.util.List;

public class AntiCorruptionLayer {
    // gateway model: we don't control it
    record GatewayCharge(String charge_id,
        long amount_cents, String status,
        String decline_code) {}

    // our language, in the Payments context
    enum Status {
        APPROVED, DECLINED_NO_FUNDS, DECLINED_OTHER
    }
    record Payment(String externalId,
        BigDecimal amount, Status status) {}

    // the only place that knows the gateway
    static Payment translate(GatewayCharge c) {
        Status s = switch (c.status()) {
            case "succeeded", "captured" ->
                Status.APPROVED;
            case "declined" -> "insufficient_funds"
                    .equals(c.decline_code())
                ? Status.DECLINED_NO_FUNDS
                : Status.DECLINED_OTHER;
            default -> throw
                new IllegalArgumentException(
                "unknown status: " + c.status());
        };
        var amount = BigDecimal.valueOf(
            c.amount_cents(), 2);
        return new Payment(c.charge_id(), amount, s);
    }

    public static void main(String[] args) {
        var responses = List.of(
            new GatewayCharge("ch_1", 18000,
                "succeeded", null),
            new GatewayCharge("ch_2", 18000,
                "captured", null),
            new GatewayCharge("ch_3", 4990,
                "declined", "insufficient_funds"),
            new GatewayCharge("ch_4", 100,
                "chargeback_opened", null));
        for (var c : responses) {
            try {
                var p = translate(c);
                System.out.println(c.status()
                    + " → " + p.status()
                    + " R$ " + p.amount());
            } catch (IllegalArgumentException e) {
                System.out.println("blocked: "
                    + e.getMessage());
            }
        }
    }
}
```

```output
succeeded → APPROVED R$ 180.00
captured → APPROVED R$ 180.00
declined → DECLINED_NO_FUNDS R$ 49.90
blocked: unknown status: chargeback_opened
```

```notes
20 = "Two versions of the gateway API, one concept of ours."
26 = "Anything new from outside is stopped here, it does not leak into the domain."
30 = "Cents become `BigDecimal` with 2 decimal places: `amount_cents` does not cross the boundary."
```

```typescript name=anti-corruption-layer.ts
// gateway model: we don't control it
type GatewayCharge = { charge_id: string;
  amount_cents: number; status: string;
  decline_code?: string };

// our language, in the Payments context
type Status =
  "APPROVED" | "DECLINED_NO_FUNDS" | "DECLINED_OTHER";
type Payment =
  { externalId: string; cents: number; status: Status };

function statusOf(c: GatewayCharge): Status {
  switch (c.status) {
    case "succeeded":
    case "captured":
      return "APPROVED";
    case "declined":
      return c.decline_code === "insufficient_funds"
        ? "DECLINED_NO_FUNDS"
        : "DECLINED_OTHER";
    default:
      throw new Error(`unknown status: ${c.status}`);
  }
}

// the only place that knows the gateway
const translate = (c: GatewayCharge): Payment => ({
  externalId: c.charge_id,
  cents: c.amount_cents,
  status: statusOf(c),
});

const responses: GatewayCharge[] = [
  { charge_id: "ch_1", amount_cents: 18_000,
    status: "succeeded" },
  { charge_id: "ch_2", amount_cents: 18_000,
    status: "captured" },
  { charge_id: "ch_3", amount_cents: 4_990,
    status: "declined", decline_code: "insufficient_funds" },
  { charge_id: "ch_4", amount_cents: 100,
    status: "chargeback_opened" },
];

for (const c of responses) {
  try {
    const p = translate(c);
    console.log(`${c.status} → ${p.status}`
      + ` R$ ${(p.cents / 100).toFixed(2)}`);
  } catch (e) {
    console.log(`blocked: ${(e as Error).message}`);
  }
}
```

```output
succeeded → APPROVED R$ 180.00
captured → APPROVED R$ 180.00
declined → DECLINED_NO_FUNDS R$ 49.90
blocked: unknown status: chargeback_opened
```

```notes
15 = "Two versions of the gateway API, one concept of ours."
22 = "Anything new from outside is stopped here, it does not leak into the domain."
29 = "The gateway's name stops here: `amount_cents` does not cross the boundary."
```

# The rule that belongs to nobody: domain service

- A domain service holds a business rule that needs several objects and fits in no single aggregate root; it has no state.
- The application service only loads, calls, saves and opens the transaction; the decision stays in the domain.
- A service does not make a rule immediate: concurrent requests still need one aggregate or a lock.

## idea.md

```md
# A referee for two teams
The rule "who may transfer to whom" belongs to neither wallet, so a referee holds it.
- **Domain service**: stateless, named in the business language (`TransferPolicy`).
- **Application service**: `@Transactional`, repositories, events. No business `if`.
- Credit limit across accounts: the service receives the totals and **decides**; a `CreditLine` aggregate still guards simultaneous spends.
- First try the root or a value object: a service for everything leaves entities empty.
```

```panel
kind = "table"
title = "Which service?"
header = ["", "Domain", "Application"]
rows = [
  ["Decides business rules", "yes", "no"],
  ["Opens the transaction", "no", "yes"],
  ["Keeps state", "no", "no"],
]
```

## TransferRule.java

```java
public class TransferRule {
    record Wallet(String owner, int balance) {}

    // domain service: a business rule, no state
    static class TransferPolicy {
        String check(Wallet from, Wallet to, int cents) {
            if (from.owner().equals(to.owner()))
                return "same owner";
            if (from.balance() < cents)
                return "not enough balance";
            return "allowed";
        }
    }

    public static void main(String[] args) {
        var policy = new TransferPolicy();
        var ana = new Wallet("ana", 5000);
        var bia = new Wallet("bia", 100);
        System.out.println(
            policy.check(ana, bia, 3000));
        System.out.println(
            policy.check(bia, ana, 3000));
    }
}
```

```output
allowed
not enough balance
```

```notes
6 = "No field: the same instance can serve every request."
```

```typescript name=transfer-rule.ts
type Wallet = { owner: string; balance: number };
type Verdict =
  "allowed" | "same owner" | "not enough balance";

// domain service: a business rule, no state
function transferPolicy(from: Wallet, to: Wallet,
    cents: number): Verdict {
  if (from.owner === to.owner) return "same owner";
  if (from.balance < cents) return "not enough balance";
  return "allowed";
}

const ana: Wallet = { owner: "ana", balance: 5000 };
const bia: Wallet = { owner: "bia", balance: 100 };
console.log(transferPolicy(ana, bia, 3000));
console.log(transferPolicy(bia, ana, 3000));
```

```output
allowed
not enough balance
```

```notes
6 = "No state: a plain function, the same one serves every request."
```

## trap-service.java

{{quiz:c5-trap-1}}

# One repository per aggregate

- A repository exists for each aggregate root, never for each table; it loads and saves the whole aggregate.
- In JPA, cascade and orphanRemoval stay inside the aggregate; across aggregates there is only an id.
- Lazy loading after the session closes fails (`open-in-view` hides it in web requests): fetch what the root needs when you load it.

## idea.md

```md
# The whole folder, not loose sheets
The archive hands you the complete folder and takes it back complete.
- `OrderRepository` yes; `OrderItemRepository` no: an item saved alone skips the root's rules.
- Inside: `cascade = ALL` and `orphanRemoval = true`, so removing from the list deletes the row.
- Across: never cascade to another root; deleting it would take someone else's data.
- `LazyInitializationException`: the session closed. Use a `join fetch` or an entity graph.
- Reports need no repository per table: query a read model.
```

```panel
kind = "table"
title = "Cascade by boundary"
header = ["Relation", "Mapping"]
rows = [
  ["root to its children", "cascade ALL, orphanRemoval"],
  ["to another root", "an id, no cascade"],
]
```

## WholeAggregate.java

```java
import java.util.*;

public class WholeAggregate {
    static class Playlist {
        final String id;
        final List<String> tracks;

        Playlist(String id, List<String> tracks) {
            this.id = id;
            this.tracks = new ArrayList<>(tracks);
        }
    }

    // one repository for the root; none for tracks
    static class Playlists {
        Map<String, List<String>> rows =
            new HashMap<>();

        void save(Playlist p) {
            rows.put(p.id, List.copyOf(p.tracks));
        }

        Playlist byId(String id) {
            return new Playlist(id, rows.get(id));
        }
    }

    public static void main(String[] args) {
        var repo = new Playlists();
        repo.save(new Playlist("p1",
            List.of("intro", "solo", "outro")));
        var loaded = repo.byId("p1");
        loaded.tracks.remove("solo");
        System.out.println("before save: "
            + repo.byId("p1").tracks);
        repo.save(loaded);
        System.out.println("after save:  "
            + repo.byId("p1").tracks);
    }
}
```

```output
before save: [intro, solo, outro]
after save:  [intro, outro]
```

```notes
14 = "The repository speaks in lists, never in single tracks."
```

```typescript name=whole-aggregate.ts
class Playlist {
  readonly id: string;
  readonly tracks: string[];

  constructor(id: string, tracks: readonly string[]) {
    this.id = id;
    this.tracks = [...tracks];
  }
}

// one repository for the root; none for tracks
class Playlists {
  #rows = new Map<string, readonly string[]>();

  save(p: Playlist) {
    this.#rows.set(p.id, [...p.tracks]);
  }

  byId(id: string): Playlist {
    return new Playlist(id, this.#rows.get(id)!);
  }
}

const repo = new Playlists();
repo.save(new Playlist("p1", ["intro", "solo", "outro"]));
const loaded = repo.byId("p1");
loaded.tracks.splice(loaded.tracks.indexOf("solo"), 1);
const list = () => `[${repo.byId("p1").tracks.join(", ")}]`;
console.log(`before save: ${list()}`);
repo.save(loaded);
console.log(`after save:  ${list()}`);
```

```output
before save: [intro, solo, outro]
after save:  [intro, outro]
```

```notes
15 = "The repository speaks in lists, never in single tracks."
```

## incident-cascade.log

{{quiz:c6-incident-1}}

# Born valid: factories

- A factory creates a whole aggregate in one step, so its invariants hold from birth.
- A method on a root fits when that root owns the context; a separate factory fits when creation needs other objects or choices.
- Creation checks today's rules and raises events; reconstitution only rebuilds what storage holds.

## idea.md

```md
# A birth certificate is issued once
Showing the certificate again later is not a new birth.
- `new Order()` plus five setters leaves a half-built order anyone can save.
- **Factory method on the root**: `auction.placeBid(...)` creates a bid with the auction's rules.
- **Separate factory**: many collaborators, or several kinds to choose.
- **Reconstitution** (from the database) must not fire "created" events or apply today's limits to old records.
```

```panel
kind = "table"
title = "Create or restore"
header = ["", "Create", "Restore"]
rows = [
  ["Checks today's rules", "yes", "no"],
  ["Raises an event", "yes", "no"],
]
```

## BirthAndLoad.java

```java
import java.util.*;

public class BirthAndLoad {
    static class Loan {
        final String book;
        final int days;
        final List<String> events = new ArrayList<>();

        private Loan(String book, int days) {
            this.book = book;
            this.days = days;
        }

        // creation: checks the rules of today
        static Loan open(String book, int days) {
            if (days > 14)
                throw new IllegalArgumentException(
                    "at most 14 days");
            var loan = new Loan(book, days);
            loan.events.add("LoanOpened");
            return loan;
        }

        // reconstitution: it already happened
        static Loan restore(String book, int days) {
            return new Loan(book, days);
        }
    }

    public static void main(String[] args) {
        var out = System.out;
        out.println("new: "
            + Loan.open("Dune", 7).events);
        out.println("loaded: "
            + Loan.restore("Dune", 30).events);
        try {
            Loan.open("Dune", 30);
        } catch (IllegalArgumentException e) {
            out.println("refused: " + e.getMessage());
        }
    }
}
```

```output
new: [LoanOpened]
loaded: []
refused: at most 14 days
```

```notes
15 = "The only way to make a new loan: it checks and records the event."
25 = "No check, no event: the loan already exists."
```

```typescript name=birth-and-load.ts
class Loan {
  readonly book: string;
  readonly days: number;
  readonly events: string[] = [];

  private constructor(book: string, days: number) {
    this.book = book;
    this.days = days;
  }

  // creation: checks the rules of today
  static open(book: string, days: number): Loan {
    if (days > 14) throw new RangeError("at most 14 days");
    const loan = new Loan(book, days);
    loan.events.push("LoanOpened");
    return loan;
  }

  // reconstitution: it already happened
  static restore(book: string, days: number): Loan {
    return new Loan(book, days);
  }
}

const list = (l: Loan) => `[${l.events.join(", ")}]`;
console.log(`new: ${list(Loan.open("Dune", 7))}`);
console.log(`loaded: ${list(Loan.restore("Dune", 30))}`);
try {
  Loan.open("Dune", 30);
} catch (e) {
  console.log(`refused: ${(e as Error).message}`);
}
```

```output
new: [LoanOpened]
loaded: []
refused: at most 14 days
```

```notes
12 = "The only way to make a new loan: it checks and records the event."
20 = "No check, no event: the loan already exists."
```

## trap-factory.java

{{quiz:c7-trap-1}}

# Going deeper: what the interviewer digs into

- A rule that crosses aggregates does not fit in one root: unique email becomes a UNIQUE in the database translated into a domain error, or a reservation aggregate with the email as id.
- Before deciding, I ask the business how immediate the rule is: a limit that can never be exceeded becomes its own aggregate (and a point of contention); a short, acceptable overflow becomes detection by event.
- An aggregate that is too big shows up as a high rate of ObjectOptimisticLockingFailureException between unrelated requests: I break it into small ones and measure before and after.
- A domain event is internal; an integration event is a contract. Publishing outward through AbstractAggregateRoot alone is a dual write: I use an outbox or Spring Modulith's registry (already seen in Guaranteed delivery).
- Contexts are discovered with those who know the business (Event Storming), not from the database schema; to another team I offer an API or published events, never my tables.

## incidente-empresa.log

{{quiz:c5-incident-1}}

## regras-entre-agregados.md

```md
# A rule that no root sees
- **Unique email**: each user is an aggregate. Querying before inserting is the write skew from ch. 3.
- Pragmatic way out: `UNIQUE` in the database, with the violation translated into "email already registered".
- In the model: a **reservation aggregate**, with the email as id, written in the same transaction as the user.
- **Credit summed over 200 accounts**: I ask the business whose rule it is, and how fast.
```

```panel
kind = "table"
title = "Credit limit"
header = ["The rule is", "Model"]
rows = [
  ["immediate", "`CreditLine` aggregate reserves before each spend; becomes a point of contention"],
  ["accepts a short overflow", "free accounts; a process reads the events, detects and blocks"],
]
```

```panel
kind = "text"
title = "Finding the contexts in a monolith"
lines = [
  "The code and the tables show how the system was written, not where the business splits.",
  "**Event Storming**: the business experts stick the events on a wall, in order. The boundary shows up where the same word changes meaning.",
]
```

## EmailReservation.java

```java
import java.util.*;

public class EmailReservation {
    public static void main(String[] args) {
        String email = "ana@shop.com";

        // query first: table without UNIQUE
        List<String> users = new ArrayList<>();
        boolean freeA = !users.contains(email);
        boolean freeB = !users.contains(email);
        if (freeA) users.add(email); // req A
        if (freeB) users.add(email); // req B
        System.out.println("query first: "
            + users);

        // unique key: the email is the identity
        Map<String, String> reservations =
            new HashMap<>();
        for (var req : List.of("req A", "req B")) {
            var owner = reservations.putIfAbsent(email, req);
            System.out.println(req + " → "
                + (owner == null ? "reserved"
                : "already registered by " + owner));
        }
    }
}
```

```output
query first: [ana@shop.com, ana@shop.com]
req A → reserved
req B → already registered by req A
```

```notes
20 = "That is the job of UNIQUE: the collision happens at write time, not at query time."
```

```typescript name=email-reservation.ts
import { setImmediate as nextTurn } from "node:timers/promises";

const email = "ana@shop.com";

// query first: table without UNIQUE
const users: string[] = [];
async function register(address: string) {
  const free = !users.includes(address);
  await nextTurn(); // the other request runs here
  if (free) users.push(address);
}
await Promise.all([register(email), register(email)]);
console.log(`query first: [${users.join(", ")}]`);

// unique key: the email is the identity
const reservations = new Map<string, string>();
function reserve(address: string, request: string) {
  const owner = reservations.get(address);
  if (owner) return `already registered by ${owner}`;
  reservations.set(address, request);
  return "reserved";
}
for (const request of ["req A", "req B"])
  console.log(`${request} → ${reserve(email, request)}`);
```

```output
query first: [ana@shop.com, ana@shop.com]
req A → reserved
req B → already registered by req A
```

```notes
18 = "With no await between get and set, no other request slips in: it stands for UNIQUE, which rejects at write time."
```

## evento-para-fora.md

```md
# From the domain event to the other service
- A **domain event** uses the internal model and changes with it. An **integration event** is a contract: schema, version, consumers I don't control.
- `AbstractAggregateRoot` publishes in memory on `save()`. Before the commit, a rolled-back event can go out; after it, a crash loses the event.
- Way out: an outbox in the same transaction, or Spring Modulith's publication registry. Details in Guaranteed delivery.
- "Can we read your tables?" No: **an open service with a published language**, an API or events with a documented schema.
```

```panel
kind = "flow"
title = "With an outbox"
steps = [
  "save()",
  "listener writes outbox",
  "commit",
  "publisher reads outbox",
]
```
