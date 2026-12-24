+++
title = "Distributed transactions: saga, 2PC, event sourcing and CQRS"
npc = "Pilot Lauro Cabotagem"
hello = [
  "Each harbor keeps its own book, and none erases its neighbor's.",
  "If the voyage goes wrong, I go back harbor by harbor.",
]
after = "Undoing is sailing back, from the last harbor to the first."

[techniques.compensate-in-reverse]
name = "Compensate in reverse"
desc = "If a saga step fails, the compensations run from the last step done back to the first."

[techniques.irreversible-last]
name = "Irreversible last"
desc = "Steps that can fail by business rule come first; email and invoice only after the point of no return."

[techniques.query-before-compensating]
name = "Query before compensating"
desc = "An expired deadline is an ambiguous failure: ask the participant for its status before moving on or compensating."
+++

# There is no rollback over the network

- @Transactional covers one connection to one database. HTTP, Kafka and email stay outside and don't come back on rollback.
- A dual write goes wrong both ways: publishing before the commit spreads a false event; after it, the event is lost if the process dies in between.
- Outbox: the event goes to a table in the same commit as the data, and a relay publishes at least once. That is why the consumer is idempotent.
- AFTER_COMMIT avoids the false event, but still loses the send if the process dies. The outbox solves both.

## ideia.md

```md
# No eraser for two books
The registry office refused after the bank released the loan: the bank makes a new entry, it doesn't erase the old one.
`@Transactional` opens an **ACID** (Atomicity, Consistency, Isolation, Durability) transaction on one connection, bound to the thread, with a single database.
An **HTTP** (Hypertext Transfer Protocol) call, a Kafka message and an email stay outside: rollback doesn't undo them.
A **dual write** (save and publish) goes wrong both ways: before the commit, it spreads a false event; after, it loses the event if the process dies in between.
**Outbox**: the event goes to a table in the same commit as the data, and a relay publishes later, at least once.
```

```notes
5 = "The COMMIT can fail at the end, from a deadlock, a timeout or a constraint on flush."
6 = "How the relay fetches what is pending is a matter for Guaranteed delivery."
```

```panel
kind = "table"
title = "Where to publish the event"
header = ["When", "If it goes wrong"]
rows = [
  ["before the commit", "event for an order that doesn't exist"],
  ["after the commit, directly", "lost if the process dies between the two"],
  ["`@TransactionalEventListener(AFTER_COMMIT)`", "same"],
  ["outbox", "may go out twice: the consumer is idempotent"],
]
```

## incidente-email.log

{{quiz:c1-incident-1}}

## DoubleWrite.java

```java
import java.util.*;

public class DoubleWrite {
    static List<String> database = new ArrayList<>();
    static List<String> outbox = new ArrayList<>();
    static List<String> broker = new ArrayList<>();

    // the transaction: at the end, COMMIT or ROLLBACK
    static void tx(boolean commitOk, Runnable r) {
        var b = new ArrayList<>(database);
        var o = new ArrayList<>(outbox);
        r.run();
        if (!commitOk) { // constraint on flush
            database = b;
            outbox = o;
        }
    }

    public static void main(String[] a) {
        // A: publishes before the commit
        tx(false, () -> {
            database.add("Order 42");
            broker.add("OrderClosed 42");
        });
        System.out.println("A broker: " + broker
            + " | database: " + database);

        broker.clear();
        // B: event in the outbox, same transaction
        tx(false, () -> {
            database.add("Order 42");
            outbox.add("OrderClosed 42");
        });
        System.out.println("B outbox: " + outbox
            + " | database: " + database);

        // C: the commit passes; the relay publishes later
        tx(true, () -> {
            database.add("Order 42");
            outbox.add("OrderClosed 42");
        });
        broker.addAll(outbox); // relay
        outbox.clear();
        System.out.println("C broker: " + broker
            + " | database: " + database);
    }
}
```

```output
A broker: [OrderClosed 42] | database: []
B outbox: [] | database: []
C broker: [OrderClosed 42] | database: [Order 42]
```

```notes
23 = "Published before the commit: the world has already heard, and rollback can't reach the broker."
32 = "Same commit: both or neither."
```

```typescript name=double-write.ts
type Db = { orders: string[]; outbox: string[] };

let db: Db = { orders: [], outbox: [] };
const broker: string[] = [];

// the transaction: at the end, COMMIT or ROLLBACK
async function tx(commitOk: boolean,
    work: () => Promise<void>) {
  const before = structuredClone(db);
  await work();
  if (!commitOk) db = before; // constraint at COMMIT
}

const list = (xs: string[]) => `[${xs.join(", ")}]`;
const show = (label: string, xs: string[]) =>
  console.log(`${label}: ${list(xs)}`
    + ` | database: ${list(db.orders)}`);

// A: publishes before the commit
await tx(false, async () => {
  db.orders.push("Order 42");
  broker.push("OrderClosed 42");
});
show("A broker", broker);

broker.length = 0;
// B: event in the outbox, same transaction
await tx(false, async () => {
  db.orders.push("Order 42");
  db.outbox.push("OrderClosed 42");
});
show("B outbox", db.outbox);

// C: the commit passes; the relay publishes later
await tx(true, async () => {
  db.orders.push("Order 42");
  db.outbox.push("OrderClosed 42");
});
broker.push(...db.outbox); // relay
db.outbox = [];
show("C broker", broker);
```

```output
A broker: [OrderClosed 42] | database: []
B outbox: [] | database: []
C broker: [OrderClosed 42] | database: [Order 42]
```

```notes
22 = "Published before the commit: the world has already heard, and rollback can't reach the broker."
30 = "Same commit: both or neither."
```

# 2PC: atomic, but it blocks

- In 2PC, the coordinator asks for prepare. Whoever votes YES writes, holds the locks and no longer decides alone.
- The coordinator writes the decision to the log before sending it. If it dies between the phases, the participants are left in doubt, with the locks held.
- Between microservices it is rarely used: everyone must speak XA, and Kafka and REST APIs don't; and everyone is tied to the coordinator.

## ideia.md

```md
# Everyone says yes, then someone decides
At a wedding, the judge faints between the last "yes" and the declaration: nobody knows whether they got married.
**2PC** (two-phase commit). Phase 1: the coordinator asks for **prepare**. Whoever votes YES writes, holds the locks and no longer decides alone.
Phase 2: the coordinator writes the decision to the log and only then sends it. If it dies in the middle, the participant is **in doubt**.
Everyone must speak **XA** (eXtended Architecture). Kafka and **REST** (Representational State Transfer) **APIs** (Application Programming Interface) don't.
In Java, XA comes through **JTA** (Jakarta Transactions API). And everyone's availability is tied to the coordinator's.
```

```panel
kind = "flow"
title = "Everything is fine, and it still blocks"
steps = [
  "coordinator: PREPARE",
  "inventory: YES",
  "payments: YES",
  "log: COMMIT",
  "phase 2: COMMIT",
]
```

## TwoPcBlocked.java

```java
import java.util.*;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.locks.ReentrantLock;

public class TwoPcBlocked {
    static class Participant {
        final String name;
        final ReentrantLock rowLock =
            new ReentrantLock();
        String state = "ACTIVE";
        Participant(String n) { name = n; }

        boolean prepare() { // phase 1
            rowLock.lock();
            state = "PREPARED";
            say(name + ": PREPARED, votes YES"
                + " and holds the row lock");
            return true;
        }

        void decide(boolean commit) { // phase 2
            state = commit ? "COMMITTED" : "ROLLED_BACK";
            rowLock.unlock();
            say(name + ": " + state + ", lock released");
        }
    }

    static void say(String s) {
        System.out.println("  " + s);
    }

    // another transaction wants the same row
    static void otherTries(Participant p)
            throws InterruptedException {
        var t = new Thread(() -> {
            boolean got = false;
            try {
                got = p.rowLock.tryLock(
                    300, TimeUnit.MILLISECONDS);
            } catch (InterruptedException e) {}
            say("other transaction on " + p.name + ": "
                + (got ? "got the lock"
                : "waited 300 ms and gave up (row"
                + " locked, state " + p.state + ")"));
            if (got) p.rowLock.unlock();
        });
        t.start();
        t.join();
    }

    public static void main(String[] a)
            throws InterruptedException {
        var inventory = new Participant("inventory-db");
        var payments = new Participant("payments-db");
        List<String> durableLog = new ArrayList<>();
        System.out.println("Phase 1 (prepare):");
        boolean yes = inventory.prepare()
            & payments.prepare();
        durableLog.add(yes ? "COMMIT" : "ABORT");
        say("coordinator writes the decision to the log: "
            + durableLog);
        System.out.println(
            "Coordinator DIES before sending phase 2.");
        otherTries(inventory);
        otherTries(payments);
        say("participants can't roll back "
            + "on their own: the coordinator may "
            + "have decided COMMIT");
        String d = durableLog.get(0);
        System.out.println("Coordinator comes back, reads the "
            + "log and finishes phase 2: " + d);
        inventory.decide(d.equals("COMMIT"));
        payments.decide(d.equals("COMMIT"));
        otherTries(inventory);
    }
}
```

```output
Phase 1 (prepare):
  inventory-db: PREPARED, votes YES and holds the row lock
  payments-db: PREPARED, votes YES and holds the row lock
  coordinator writes the decision to the log: [COMMIT]
Coordinator DIES before sending phase 2.
  other transaction on inventory-db: waited 300 ms and gave up (row locked, state PREPARED)
  other transaction on payments-db: waited 300 ms and gave up (row locked, state PREPARED)
  participants can't roll back on their own: the coordinator may have decided COMMIT
Coordinator comes back, reads the log and finishes phase 2: COMMIT
  inventory-db: COMMITTED, lock released
  payments-db: COMMITTED, lock released
  other transaction on inventory-db: got the lock
```

```notes
14 = "It's the database's row lock, held until phase 2."
38 = "Another order for the same T-shirt gives up. In real life it's a timeout for the customer."
59 = "Written before sending: on coming back, the coordinator rereads it and finishes."
```

```typescript name=two-pc-blocked.ts
import { setTimeout as sleep } from "node:timers/promises";

// a row lock: whoever holds it, the others wait
class RowLock {
  #tail: Promise<void> = Promise.resolve();

  async acquire(ms: number): Promise<(() => void) | null> {
    const previous = this.#tail;
    const { promise, resolve } =
      Promise.withResolvers<void>();
    this.#tail = previous.then(() => promise);
    const got = await Promise.race([
      previous.then(() => true),
      sleep(ms, false),
    ]);
    if (got) return resolve;
    resolve(); // gave up: leaves the queue
    return null;
  }
}

class Participant {
  readonly name: string;
  readonly rowLock = new RowLock();
  state = "ACTIVE";
  #release: (() => void) | null = null;

  constructor(name: string) { this.name = name; }

  async prepare(): Promise<boolean> { // phase 1
    this.#release = await this.rowLock.acquire(300);
    this.state = "PREPARED";
    say(`${this.name}: PREPARED, votes YES`
      + " and holds the row lock");
    return true;
  }

  decide(commit: boolean) { // phase 2
    this.state = commit ? "COMMITTED" : "ROLLED_BACK";
    this.#release?.();
    say(`${this.name}: ${this.state}, lock released`);
  }
}

const say = (s: string) => console.log("  " + s);

// another transaction wants the same row
async function otherTries(p: Participant) {
  const release = await p.rowLock.acquire(300);
  say(`other transaction on ${p.name}: ` + (release
    ? "got the lock"
    : "waited 300 ms and gave up (row"
      + ` locked, state ${p.state})`));
  release?.();
}

const inventory = new Participant("inventory-db");
const payments = new Participant("payments-db");
const durableLog: string[] = [];
console.log("Phase 1 (prepare):");
const votes = [await inventory.prepare(),
  await payments.prepare()];
durableLog.push(votes.every(Boolean) ? "COMMIT" : "ABORT");
say("coordinator writes the decision to the log: "
  + `[${durableLog}]`);
console.log("Coordinator DIES before sending phase 2.");
await otherTries(inventory);
await otherTries(payments);
say("participants can't roll back on their own: "
  + "the coordinator may have decided COMMIT");
const d = durableLog[0];
console.log("Coordinator comes back, reads the "
  + `log and finishes phase 2: ${d}`);
inventory.decide(d === "COMMIT");
payments.decide(d === "COMMIT");
await otherTries(inventory);
```

```output
Phase 1 (prepare):
  inventory-db: PREPARED, votes YES and holds the row lock
  payments-db: PREPARED, votes YES and holds the row lock
  coordinator writes the decision to the log: [COMMIT]
Coordinator DIES before sending phase 2.
  other transaction on inventory-db: waited 300 ms and gave up (row locked, state PREPARED)
  other transaction on payments-db: waited 300 ms and gave up (row locked, state PREPARED)
  participants can't roll back on their own: the coordinator may have decided COMMIT
Coordinator comes back, reads the log and finishes phase 2: COMMIT
  inventory-db: COMMITTED, lock released
  payments-db: COMMITTED, lock released
  other transaction on inventory-db: got the lock
```

```notes
31 = "Stands for the database's row lock, held until phase 2."
63 = "Written before sending: on coming back, the coordinator rereads it and finishes."
67 = "Another order for the same T-shirt gives up. In real life it's a timeout for the customer."
```

```panel
kind = "list"
title = "In PostgreSQL"
items = [
  "`PREPARE TRANSACTION` survives the end of the session, with the lock.",
  "`pg_prepared_xacts` lists the stuck transactions.",
  "`max_prepared_transactions = 0` if you have no transaction manager.",
]
```

# Saga: undoing by walking backwards

- A saga is a sequence of local transactions, one per service. Each has a compensation: a new business action, not a rollback.
- If a step fails, the compensations run from the last step done back to the first.
- There is no isolation: states like PENDING warn that the data may still go back, and the system is consistent in the end.
- What can fail by rule comes first; the irreversible, like email and invoice, goes after the point of no return.

## ideia.md

```md
# Undoing by walking backwards
Saga: each step commits in its own database and has a compensation.
Compensating is a new fact: the reversal stays in the history, next to the charge.
Like a trip: the car broke down? Cancel the ticket and the hotel.
Compensate from the last step done back to the first.
What can't be undone (email, invoice) goes at the end.
While it runs, the order stays PENDING: nobody treats it as final. In the end, it is consistent: **eventual consistency**.
```

```notes
6 = "The point of no return is the pivot transaction. The steps after it are retried until they succeed."
7 = "It's called a semantic lock."
```

```panel
kind = "flow"
title = "The order when the delivery fails"
steps = [
  "PENDING",
  "reserve",
  "charge",
  "delivery fails",
  "reverse",
  "release",
  "CANCELED",
]
```

## Saga.java

```java
import java.util.*;

public class Saga {
    record Step(String does, String undoes) {}

    public static void main(String[] args) {
        var steps = List.of(
            new Step("create PENDING order",
                "cancel the order"),
            new Step("reserve 2 units",
                "release the reservation"),
            new Step("charge R$ 180.00",
                "reverse R$ 180.00"),
            new Step("schedule the delivery",
                "cancel the pickup"));
        Deque<Step> done = new ArrayDeque<>();
        boolean failed = false;
        for (Step s : steps) {
            if (s.does().startsWith("schedule")) {
                System.out.println("FAILED: "
                    + "address with no carrier");
                failed = true;
                break;
            }
            System.out.println("ok: " + s.does());
            done.push(s); // the last one stays on top
        }
        // from the last done back to the first
        while (failed && !done.isEmpty())
            System.out.println("undo: "
                + done.pop().undoes());
    }
}
```

```output
ok: create PENDING order
ok: reserve 2 units
ok: charge R$ 180.00
FAILED: address with no carrier
undo: reverse R$ 180.00
undo: release the reservation
undo: cancel the order
```

```notes
26 = "Stack: the last one done stays on top, and pop returns them in reverse order."
```

```typescript name=saga.ts
type Step = { does: string; undoes: string };

const steps: Step[] = [
  { does: "create PENDING order",
    undoes: "cancel the order" },
  { does: "reserve 2 units",
    undoes: "release the reservation" },
  { does: "charge R$ 180.00",
    undoes: "reverse R$ 180.00" },
  { does: "schedule the delivery",
    undoes: "cancel the pickup" },
];

const done: Step[] = [];
let failed = false;
for (const step of steps) {
  if (step.does.startsWith("schedule")) {
    console.log("FAILED: address with no carrier");
    failed = true;
    break;
  }
  console.log(`ok: ${step.does}`);
  done.push(step); // the last one stays on top
}
// from the last done back to the first
while (failed && done.length > 0)
  console.log(`undo: ${done.pop()!.undoes}`);
```

```output
ok: create PENDING order
ok: reserve 2 units
ok: charge R$ 180.00
FAILED: address with no carrier
undo: reverse R$ 180.00
undo: release the reservation
undo: cancel the order
```

```notes
27 = "Stack: the last one done stays on top, and pop returns them in reverse order."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Saga in production: repetition, deadline and who coordinates

- The compensation may arrive twice: I save the key (saga id + step) in the same transaction as the effect and send an idempotency key to the provider.
- An expired deadline is not a failure: the step may have succeeded and only the response was lost. I ask for the status before moving on or compensating.
- Orchestration puts flow and state in one place. Choreography has no center and fits 2 or 3 steps.

## ideia.md

```md
# Who coordinates the saga
**Orchestration**: an orchestrator sends commands ("reserve", "charge") and saves the current step in a table.
**Choreography**: each service hears an event and publishes the next one. There is no center.
The persisted state survives a restart: the orchestrator resumes where it stopped.
Each step has a deadline, saved as `deadline` in the table. An in-memory timer dies on restart.
An expired deadline is ambiguous: the step may have succeeded and only the response was lost.
Commands and compensations arrive **at least once**: in a rebalance, what had no committed offset comes back. Each step saves a key (saga id + step) in the same transaction as the effect and ignores the repeat.
```

```panel
kind = "table"
title = "Orchestration or choreography"
caption = "Temporal and Camunda are ready-made orchestrators, with state, timers and retries."
header = ["Criterion", "Orchestration", "Choreography"]
rows = [
  ["steps", "many, with rules", "2 or 3"],
  ["where the saga is", "one query", "join the logs of several services"],
  ["coupling", "the orchestrator knows everyone", "no center, but with the risk of an A→B→C→A cycle"],
]
```

## incidente-estorno.log

{{quiz:c4-incident-1}}

# Event sourcing and CQRS: keep the statement

- Event sourcing keeps the facts, append-only. The state is the sum of the events, and "how it was on day 4" comes from rereading up to there.
- The command validates against the current state and only appends an event. The reversal is a new event; the Pix (Brazil's instant payment system) is still there.
- CQRS separates the side that validates commands from the read side, built by projections and eventually consistent.
- One doesn't require the other. I use event sourcing when the history is the business, like account and ledger, not in a CRUD.

## ideia.md

```md
# The statement, not the balance
The statement keeps every deposit, Pix and reversal. The balance is the arithmetic done on top.
**Event sourcing**: keeps the events (PixSent, PixReversed), immutable, and only appends.
The state is the **fold** of the events: applied in order. "How it was on day 4" comes from rereading up to day 4.
It gains auditing, time queries and new views. It pays with event schema, snapshots and hard queries.
**CQRS** (Command Query Responsibility Segregation): the side that validates commands is kept apart from the read side, made of projections and eventually consistent.
```

```notes
5 = "To only audit, a history table (or Hibernate Envers, which versions the entities) is enough. Event sourcing pays off when the history is the business: account, ledger, tracking."
```

```panel
kind = "table"
title = "They are different things"
header = ["", "Event sourcing", "CQRS"]
rows = [
  ["what it does", "keeps the facts as the source of truth", "separates write from read"],
  ["needs the other?", "no: a simple projection is enough", "no: a denormalized table fed by ordinary events"],
]
```

## EventSourcingAccount.java

```java
import static java.math.BigDecimal.ZERO;
import java.math.BigDecimal;
import java.time.LocalDate;
import java.util.*;

public class EventSourcingAccount {
    sealed interface Event permits AccountOpened,
            Deposited, PixSent, PixReversed {
        String account();
        LocalDate date();
    }
    record AccountOpened(String account, LocalDate date)
        implements Event {}
    record Deposited(String account, LocalDate date,
        BigDecimal amount) implements Event {}
    record PixSent(String account, LocalDate date,
        BigDecimal amount) implements Event {}
    record PixReversed(String account, LocalDate date,
        BigDecimal amount) implements Event {}

    record Account(BigDecimal balance) {
        Account apply(Event e) {
            return switch (e) {
                case AccountOpened c -> new Account(ZERO);
                case Deposited d -> plus(d.amount());
                case PixSent p -> minus(p.amount());
                case PixReversed r -> plus(r.amount());
            };
        }
        Account plus(BigDecimal v) {
            return new Account(balance.add(v));
        }
        Account minus(BigDecimal v) {
            return new Account(balance.subtract(v));
        }
    }

    static final List<Event> eventStore =
        new ArrayList<>();

    static Account load(String id, LocalDate until) {
        var c = new Account(ZERO);
        for (Event e : eventStore)
            if (e.account().equals(id)
                    && !e.date().isAfter(until))
                c = c.apply(e);
        return c;
    }

    static void sendPix(String id, LocalDate day,
                        String amount) {
        var c = load(id, LocalDate.MAX);
        var v = new BigDecimal(amount);
        if (c.balance().compareTo(v) < 0) {
            System.out.println("refused: Pix of "
                + amount + " with balance " + c.balance());
            return;
        }
        eventStore.add(new PixSent(id, day, v));
    }

    public static void main(String[] a) {
        var d1 = LocalDate.of(2026, 10, 1);
        eventStore.add(new AccountOpened("c-77", d1));
        eventStore.add(new Deposited("c-77", d1,
            new BigDecimal("500.00")));
        sendPix("c-77", d1.plusDays(2), "120.00");
        sendPix("c-77", d1.plusDays(4), "900.00");
        eventStore.add(new PixReversed("c-77",
            d1.plusDays(5), new BigDecimal("120.00")));
        System.out.println("current balance: "
            + load("c-77", LocalDate.MAX).balance());
        var day4 = d1.plusDays(3);
        System.out.println("on " + day4 + ": "
            + load("c-77", day4).balance());
    }
}
```

```output
refused: Pix of 900.00 with balance 380.00
current balance: 500.00
on 2026-10-04: 380.00
```

```notes
23 = "This is the fold: state = events applied in order."
52 = "The command validates against the CURRENT state. The past date is only for reading."
59 = "Append only. Nothing is edited or deleted."
```

```typescript name=event-sourcing-account.ts
// money in integer cents, dates as ISO 8601 strings
type AccountEvent =
  | { type: "opened"; account: string; date: string }
  | { type: "deposited" | "pix-sent" | "pix-reversed";
      account: string; date: string; cents: number };

function apply(balance: number, e: AccountEvent): number {
  switch (e.type) {
    case "opened": return 0;
    case "deposited": return balance + e.cents;
    case "pix-sent": return balance - e.cents;
    case "pix-reversed": return balance + e.cents;
  }
}

const eventStore: AccountEvent[] = [];
const money = (cents: number) => (cents / 100).toFixed(2);

function load(account: string, until = "9999-12-31") {
  return eventStore
    .filter((e) => e.account === account && e.date <= until)
    .reduce(apply, 0);
}

function sendPix(account: string, date: string,
    cents: number) {
  const balance = load(account);
  if (balance < cents) {
    console.log(`refused: Pix of ${money(cents)}`
      + ` with balance ${money(balance)}`);
    return;
  }
  eventStore.push(
    { type: "pix-sent", account, date, cents });
}

const account = "c-77";
eventStore.push(
  { type: "opened", account, date: "2026-10-01" },
  { type: "deposited", account, date: "2026-10-01",
    cents: 50_000 });
sendPix(account, "2026-10-03", 12_000);
sendPix(account, "2026-10-05", 90_000);
eventStore.push({ type: "pix-reversed", account,
  date: "2026-10-06", cents: 12_000 });
console.log(`current balance: ${money(load(account))}`);
const day4 = "2026-10-04";
console.log(`on ${day4}: `
  + money(load(account, day4)));
```

```output
refused: Pix of 900.00 with balance 380.00
current balance: 500.00
on 2026-10-04: 380.00
```

```notes
22 = "This is the fold: state = events applied in order."
28 = "The command validates against the CURRENT state. The past date is only for reading."
33 = "Append only. Nothing is edited or deleted."
```

## incidente-review.txt

{{quiz:c5-incident-1}}

# Saga design: three choices

- A saga is shaped by three choices: how steps talk (sync or async), what the user sees (atomic or eventual) and who drives (orchestration or choreography).
- Sync ties the availability of all steps together; async swaps that for delay and repeated messages.
- Atomic-looking consistency costs compensations and hidden in-between states, and is hardest without a driver.

## idea.md

```md
# Three switches, eight shapes
- **Talk**: a call that waits (sync) or a message left in a queue (async).
- **Consistency**: "all or nothing" to the user (atomic) or "it settles soon" (eventual).
- **Driver**: one orchestrator, or each service reacting.
- My names: **switchboard** (sync, atomic, orchestrated): easy to follow, everyone must be up.
- **Relay race** (async, eventual, choreographed): very loose, hard to see.
- **Blind tug-of-war** (async, atomic, choreographed): avoid it; nobody knows when "all" happened.
```

```panel
kind = "table"
title = "What each choice costs"
header = ["Choice", "You gain", "You pay"]
rows = [
  ["Sync", "an answer right away", "availability multiplies down"],
  ["Atomic", "a simple promise", "compensation and hidden states"],
  ["Choreography", "no center", "flow spread out"],
]
```

## SagaShapes.java

```java
public class SagaShapes {
    public static void main(String[] args) {
        double up = 0.999; // each service
        int steps = 4;

        // sync: all must answer in the same call
        double sync = Math.pow(up, steps);
        System.out.println("sync chain:  "
            + Math.round(sync * 10000) / 100.0 + "%");

        // async: only the entry and the queue
        double async = up * 0.9999;
        System.out.println("async entry: "
            + Math.round(async * 10000) / 100.0 + "%");

        // three yes/no choices
        System.out.println("shapes: " + 2 * 2 * 2);
    }
}
```

```output
sync chain:  99.6%
async entry: 99.89%
shapes: 8
```

```notes
3 = "The same 99.9% for each service: the point is how they add up."
12 = "The queue is one more piece that must be up."
```

```typescript name=saga-shapes.ts
const up = 0.999; // each service
const steps = 4;
const percent = (p: number) => `${Math.round(p * 10000) / 100}%`;

// sync: all must answer in the same call
console.log(`sync chain:  ${percent(up ** steps)}`);

// async: only the entry and the queue
console.log(`async entry: ${percent(up * 0.9999)}`);

// three yes/no choices
const choices = ["talk", "consistency", "driver"];
console.log(`shapes: ${2 ** choices.length}`);
```

```output
sync chain:  99.6%
async entry: 99.89%
shapes: 8
```

```notes
1 = "The same 99.9% for each service: the point is how they add up."
9 = "The queue is one more piece that must be up."
```

# Going deeper: what the interviewer digs into

- Append-only doesn't prevent double spending: the append carries the expected version, and the store refuses if the stream moved. The loser reloads and validates again.
- A snapshot is a versioned cache; an old event is read with an upcaster; LGPD is met by destroying the customer's key.
- A compensation can't fail: idempotent, retry with backoff, persisted state and, at the end, a DLQ with an alert and a runbook.
- Spanner and CockroachDB do 2PC without the blocking of a dead coordinator: each participant is a group replicated by consensus and the decision goes to a replicated log. Between services, saga and outbox.

## OptimisticAppend.java

```java
import java.util.*;

public class OptimisticAppend {
    record Event(String type, int amount) {}
    static class VersionConflict
        extends RuntimeException {}

    static Map<String, List<Event>> store =
        new HashMap<>();

    static void append(String stream,
            int expectedVersion, Event ev) {
        var evs = store.computeIfAbsent(stream,
            k -> new ArrayList<>());
        if (evs.size() != expectedVersion)
            throw new VersionConflict();
        evs.add(ev);
    }

    static int balance(List<Event> evs) {
        return evs.stream()
            .mapToInt(Event::amount).sum();
    }

    // the command remembers the version it read
    static String pix(String id, int version,
                      int balance, int amount) {
        if (balance < amount)
            return "refused, balance " + balance;
        try {
            append(id, version,
                new Event("PixSent", -amount));
            return "wrote v" + (version + 1);
        } catch (VersionConflict e) {
            var evs = store.get(id); // reload
            System.out.println("  conflict: the stream"
                + " is already at v" + evs.size());
            return pix(id, evs.size(), balance(evs),
                amount);
        }
    }

    public static void main(String[] a) {
        append("c-77", 0, new Event("Opened", 0));
        append("c-77", 1, new Event("Deposit", 500));
        // both commands read v2, balance 500
        var evs = store.get("c-77");
        int v = evs.size(), s = balance(evs);
        System.out.println("1st Pix of 400: "
            + pix("c-77", v, s, 400));
        System.out.println("2nd Pix of 400: "
            + pix("c-77", v, s, 400));
    }
}
```

```output
1st Pix of 400: wrote v3
  conflict: the stream is already at v3
2nd Pix of 400: refused, balance 100
```

```notes
15 = "Same idea as JPA's @Version (Jakarta Persistence API)."
```

```typescript name=optimistic-append.ts
type StoredEvent = { type: string; amount: number };
class VersionConflict extends Error {}

const store = new Map<string, StoredEvent[]>();

function append(stream: string, expectedVersion: number,
    event: StoredEvent) {
  const events = store.get(stream) ?? [];
  if (events.length !== expectedVersion)
    throw new VersionConflict();
  store.set(stream, [...events, event]);
}

const balanceOf = (events: StoredEvent[]) =>
  events.reduce((total, e) => total + e.amount, 0);

// the command remembers the version it read
function pix(id: string, version: number,
    balance: number, amount: number): string {
  if (balance < amount)
    return `refused, balance ${balance}`;
  try {
    append(id, version,
      { type: "PixSent", amount: -amount });
    return `wrote v${version + 1}`;
  } catch (error) {
    if (!(error instanceof VersionConflict)) throw error;
    const events = store.get(id)!; // reload
    console.log("  conflict: the stream is already at "
      + `v${events.length}`);
    return pix(id, events.length, balanceOf(events),
      amount);
  }
}

append("c-77", 0, { type: "Opened", amount: 0 });
append("c-77", 1, { type: "Deposit", amount: 500 });
// both commands read v2, balance 500
const events = store.get("c-77")!;
const version = events.length;
const balance = balanceOf(events);
console.log("1st Pix of 400: "
  + pix("c-77", version, balance, 400));
console.log("2nd Pix of 400: "
  + pix("c-77", version, balance, 400));
```

```output
1st Pix of 400: wrote v3
  conflict: the stream is already at v3
2nd Pix of 400: refused, balance 100
```

```notes
9 = "Same idea as a version column in SQL: write only if nobody moved it."
```

```panel
kind = "text"
title = "In PostgreSQL"
lines = [
  "`PRIMARY KEY (stream_id, version)` on the events table: the second INSERT with the same version fails.",
  "A single **SQL** (Structured Query Language) constraint is enough.",
]
```

## com-o-tempo.md

```md
# Event sourcing over time
**Snapshot** every N events, with the version it represents. It's a cache: it can be rebuilt.
Often a shorter stream is better: close the period and open another with the opening balance.
**Upcasting**: each event has a schema version, and the upcaster converts v1 to v2 on read. To change what was written, the stream is copied.
**Crypto-shredding**: one key per customer, in a separate store. Deleting is destroying the key; projections that copied the data are rebuilt.
This is how **LGPD** (Lei Geral de Proteção de Dados, Brazil's data protection law) and **GDPR** (General Data Protection Regulation) are met.
```

```notes
4 = "Here it's the store reading its own past. The contract between services is the field with a default, from another master."
```

```panel
kind = "text"
title = "2PC that doesn't block: Spanner and CockroachDB"
lines = [
  "Each participant is not a machine, but a group replicated by consensus (Paxos in Spanner, Raft in CockroachDB). The coordinator's decision goes to a replicated log: a node dies, another replica takes over.",
  "It only works inside a database that controls locks and replicas. Brokers and other services' APIs don't take part.",
]
```

## incidente-compensacao.log

{{quiz:c6-incident-1}}
