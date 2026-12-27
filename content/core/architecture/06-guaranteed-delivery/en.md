+++
title = "Guaranteed delivery: idempotency and outbox"
npc = "Ms. Hildegarda Canhoto"
hello = [
  "Every barrel I carry from island to island comes back with a signed stub.",
  "If the stub doesn't come back, I carry the barrel again. Whoever receives it had better know how to handle a repeated barrel.",
]
after = "Repeating is fine. Spoiling is not. Keep that in your pocket along with the stub."

[techniques.absolute-value-effect]
name = "Write the value, not the delta"
desc = "For the same message delivered twice: write the result (SET status = 'PAID') instead of the delta (balance = balance - 120), and reapplying changes nothing. It doesn't protect against an old value written over a new one."

[techniques.kafka-exactly-once-boundary]
name = "Exactly-once only inside Kafka"
desc = "A Kafka transaction with read_committed covers topics and offsets; writing to a database, API or email stays at-least-once and needs idempotency."

[techniques.pending-by-state]
name = "Relay fetches by state"
desc = "The outbox relay reads WHERE published_at IS NULL, not id > last: commit order is not id order, and the cursor skips an event."
+++

# Ack before or after

- Every consumer performs the effect and acknowledges to the broker. Two systems, so the two are not atomic.
- Ack before is at-most-once and loses. Ack after is at-least-once and repeats. For business events, repeating is the lesser evil.
- Duplicates come from a crash, rebalance, ack timeout, producer retry and manual replay: the effect has to withstand them.
- When I can, I write the final value (status = 'PAID'), never the delta (balance - 120). Reapplying becomes harmless.

## ideia.md

```md
# Ack before or after
- The consumer performs the **effect** (writes the charge) and **acknowledges**: an ack in RabbitMQ, an offset commit in Kafka.
- Two systems: no way to do both atomically.
- **Ack before** is **at-most-once**: it crashed halfway, the message is lost.
- **Ack after** is **at-least-once**: it crashed between the effect and the ack, the message comes back.
- Losing is worse than repeating: for business events, the default is at-least-once.
**Repeating is fine, spoiling is not.** Like the doorman who checks a boleto (Brazilian payment slip) number: "that one already arrived".
```

```notes
2 = "Auto commit runs inside `poll()` and acknowledges what the previous poll delivered: in a synchronous loop, an already processed batch."
5 = "Duplicates don't come only from a crash: a Kafka rebalance, an ack timeout, a producer retry and a manual replay also redeliver."
```

```python name=ideia.md
# Ack before or after
- The consumer performs the **effect** (writes the charge) and **acknowledges**: an ack in RabbitMQ, an offset commit in Kafka.
- Two systems: no way to do both atomically.
- **Ack before** is **at-most-once**: it crashed halfway, the message is lost.
- **Ack after** is **at-least-once**: it crashed between the effect and the ack, the message comes back.
- Losing is worse than repeating: for business events, the default is at-least-once.
**Repeating is fine, spoiling is not.**
```

```notes
2 = "In aiokafka auto commit runs in a background task, not in `poll()`. Turn it off and `commit()` after the effect."
5 = "A rebalance, an ack timeout, a retry or a replay also redeliver."
```

```panel
kind = "flow"
title = "Where a crash hurts"
steps = [
  "receives",
  "effect",
  "COMMIT",
  "ack",
]
```

## Redelivery.java

```java
import java.util.*;

public class Redelivery {
    record Msg(String id, String order) {}

    public static void main(String[] args) {
        // crashed before the ack: the same message
        // arrives twice (at-least-once)
        var m = new Msg("msg-7f3a", "1001");
        var deliveries = List.of(m, m);

        int balance = 500;      // effect as a delta
        String status = "NEW";  // absolute value
        Set<String> done = new HashSet<>();
        int charges = 0;        // with the id marked

        for (Msg e : deliveries) {
            balance = balance - 120;
            status = "PAID";
            if (done.add(e.id())) charges++;
        }
        System.out.println("deliveries: "
            + deliveries.size());
        System.out.println("balance - 120: " + balance
            + " (expected 380)");
        System.out.println("status = PAID: " + status);
        System.out.println("charges with id: "
            + charges);
    }
}
```

```output
deliveries: 2
balance - 120: 260 (expected 380)
status = PAID: PAID
charges with id: 1
```

```notes
18 = "Delta: each delivery subtracts again."
19 = "Final value: the 2nd write changes nothing."
```

```kotlin name=redelivery.kt
data class Msg(val id: String, val order: String)

fun main() {
    // crashed before the ack: the same message
    // arrives twice (at-least-once)
    val msg = Msg("msg-7f3a", "1001")
    val deliveries = listOf(msg, msg)

    var balance = 500  // effect as a delta
    var status = "NEW" // absolute value
    val done = mutableSetOf<String>()
    var charges = 0    // with the id marked

    for (m in deliveries) {
        balance -= 120
        status = "PAID"
        if (done.add(m.id)) charges++
    }
    println("deliveries: ${deliveries.size}")
    println("balance - 120: $balance (expected 380)")
    println("status = PAID: $status")
    println("charges with id: $charges")
}
```

```output
deliveries: 2
balance - 120: 260 (expected 380)
status = PAID: PAID
charges with id: 1
```

```notes
15 = "Delta: each delivery subtracts again."
16 = "Final value: the 2nd write changes nothing."
```

```python name=redelivery.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Msg:
    id: str
    order: str


# crashed before the ack: the same message
# arrives twice (at-least-once)
msg = Msg("msg-7f3a", "1001")
deliveries = [msg, msg]

balance = 500     # effect as a delta
status = "NEW"    # absolute value
done: set[str] = set()
charges = 0       # with the id marked

for d in deliveries:
    balance -= 120
    status = "PAID"
    if d.id not in done:
        done.add(d.id)
        charges += 1

print(f"deliveries: {len(deliveries)}")
print(f"balance - 120: {balance} (expected 380)")
print(f"status = PAID: {status}")
print(f"charges with id: {charges}")
```

```output
deliveries: 2
balance - 120: 260 (expected 380)
status = PAID: PAID
charges with id: 1
```

```notes
21 = "Delta: each delivery subtracts again."
22 = "Final value: the 2nd write changes nothing."
```

```go name=redelivery.go
package main

import "fmt"

type msg struct{ id, order string }

func main() {
	// crashed before the ack: the same message
	// arrives twice (at-least-once)
	m := msg{"msg-7f3a", "1001"}
	deliveries := []msg{m, m}

	balance := 500  // effect as a delta
	status := "NEW" // absolute value
	done := map[string]bool{}
	charges := 0 // with the id marked

	for _, e := range deliveries {
		balance -= 120
		status = "PAID"
		if !done[e.id] {
			done[e.id] = true
			charges++
		}
	}
	fmt.Println("deliveries:", len(deliveries))
	fmt.Println("balance - 120:", balance,
		"(expected 380)")
	fmt.Println("status = PAID:", status)
	fmt.Println("charges with id:", charges)
}
```

```output
deliveries: 2
balance - 120: 260 (expected 380)
status = PAID: PAID
charges with id: 1
```

```notes
19 = "Delta: each delivery subtracts again."
20 = "Final value: the 2nd write changes nothing."
```

```typescript name=redelivery.ts
type Msg = { id: string; order: string };

// crashed before the ack: the same message
// arrives twice (at-least-once)
const m: Msg = { id: "msg-7f3a", order: "1001" };
const deliveries = [m, m];

let balance = 500;      // effect as a delta
let status = "NEW";     // absolute value
const done = new Set<string>();
let charges = 0;        // with the id marked

for (const e of deliveries) {
  balance = balance - 120;
  status = "PAID";
  if (!done.has(e.id)) {
    done.add(e.id);
    charges++;
  }
}
console.log(`deliveries: ${deliveries.length}`);
console.log(`balance - 120: ${balance} (expected 380)`);
console.log(`status = PAID: ${status}`);
console.log(`charges with id: ${charges}`);
```

```output
deliveries: 2
balance - 120: 260 (expected 380)
status = PAID: PAID
charges with id: 1
```

```notes
14 = "Delta: each delivery subtracts again."
15 = "Final value: the 2nd write changes nothing."
```

## incidente-rebalance.log

{{quiz:c1-incident-1}}

# The key that says "already arrived"

- The consumer writes the message id to a table with a PK, in the same transaction as the effect, with INSERT ... ON CONFLICT DO NOTHING.
- If the INSERT writes nothing, the message was already applied: I skip the effect and acknowledge as usual.
- The id comes from the producer and is stable. A UUID generated in the consumer never matches the key.
- SELECT first and INSERT later has a race; an in-memory Set vanishes on restart. Only the constraint in the transaction closes both windows.
- If the effect is calling the PSP, I send an idempotency key derived from the id and write the intent as pending first.

## ideia.md

```md
# The key that says "already arrived"
- The message carries a **stable id**, created by the producer: the same on every redelivery.
- The consumer writes that id to a table with a **PK** (Primary Key), **in the same transaction as the effect**.
- Did `INSERT ... ON CONFLICT DO NOTHING` write 0 rows? It was already applied: skip the effect and acknowledge.
- A **UUID** (Universally Unique Identifier) generated in the consumer never matches the key.
- When the effect is already idempotent (`status = 'PAID'`, an upsert by the natural key), the table is redundant.
- An effect outside the database, like charging at the **PSP** (Payment Service Provider): the rollback doesn't undo the call. The message id goes as the **idempotency key**, and the provider recognizes the repeat.
```

```notes
3 = "Keep the ids longer than the topic retention plus the replay window. After that, delete in batches or DROP the day's partition."
4 = "Asking first (\"does it exist?\") and inserting later leaves a window: two instances ask together and both charge. The PK decides in a single operation."
```

```panel
kind = "table"
title = "processed_messages"
header = ["Column", "Type"]
rows = [
  ["`consumer`", "text"],
  ["`message_id`", "uuid"],
  ["PRIMARY KEY", "(consumer, message_id)"],
]
```

```panel
kind = "list"
track = "java"
title = "In Spring"
items = [
  "`@KafkaListener` + `@Transactional` on the same method.",
  "Did `INSERT ... ON CONFLICT DO NOTHING` return 0? `return`.",
  "Otherwise, write the charge: both do their COMMIT together.",
  "The container acknowledges the offset after the method returns, that is, after the COMMIT.",
]
```

## IdempotentConsumer.java

```java
import java.util.*;

public class IdempotentConsumer {
    record Msg(String id, String order) {}

    // database: the transaction only shows at COMMIT
    static List<String> charges;
    static Set<String> processed;
    // broker: only leaves the queue on the ack
    static Deque<Msg> queue;

    static void consume(boolean idem,
                        boolean crash) {
        Msg m = queue.peekFirst();
        var chg = new ArrayList<>(charges);
        var proc = new HashSet<>(processed);
        if (idem && !proc.add(m.id()))
            System.out.println("  " + m.id()
                + " already processed:"
                + " skips and just acks");
        else chg.add(m.order() + " R$ 120");
        charges = chg;
        processed = proc;     // COMMIT
        if (crash) {
            System.out.println("  crashed before the ack");
            return;
        }
        queue.pollFirst();    // ack
    }

    static void scenario(String t, boolean idem) {
        System.out.println(t);
        charges = new ArrayList<>();
        processed = new HashSet<>();
        queue = new ArrayDeque<>(List.of(
            new Msg("msg-7f3a", "order 1001")));
        consume(idem, true);    // charges and crashes
        consume(idem, false);   // comes back, rereads
        System.out.println("  charges: "
            + charges);
    }

    public static void main(String[] a) {
        scenario("1. ack after, no idempotency:",
            false);
        scenario("2. ack after, idempotent:", true);
    }
}
```

```output
1. ack after, no idempotency:
  crashed before the ack
  charges: [order 1001 R$ 120, order 1001 R$ 120]
2. ack after, idempotent:
  crashed before the ack
  msg-7f3a already processed: skips and just acks
  charges: [order 1001 R$ 120]
```

```notes
17 = "Equivalent to `INSERT ... ON CONFLICT DO NOTHING`: returns false if the id already exists."
23 = "The charge and the mark go in together, or neither does."
24 = "The at-least-once window: the effect is already written, the ack hasn't gone out yet."
```

```kotlin name=idempotent_consumer.kt
data class Msg(val id: String, val order: String)

// database: the transaction only shows at COMMIT
data class Db(
    val charges: List<String> = emptyList(),
    val processed: Set<String> = emptySet())

class Consumer(private val idempotent: Boolean) {
    var db = Db()
        private set
    // broker: only leaves the queue on the ack
    private val queue = ArrayDeque(
        listOf(Msg("msg-7f3a", "order 1001")))

    fun consume(crash: Boolean) {
        val m = queue.first()
        if (idempotent && m.id in db.processed) {
            println("  ${m.id} already processed:" +
                " skips and just acks")
        } else {
            db = Db(db.charges + "${m.order} R$ 120",
                db.processed + m.id) // COMMIT
        }
        if (crash) {
            println("  crashed before the ack")
            return
        }
        queue.removeFirst() // ack
    }
}

fun scenario(title: String, idempotent: Boolean) {
    println(title)
    val consumer = Consumer(idempotent)
    consumer.consume(crash = true)  // charges, crashes
    consumer.consume(crash = false) // comes back
    println("  charges: ${consumer.db.charges}")
}

fun main() {
    scenario("1. ack after, no idempotency:", false)
    scenario("2. ack after, idempotent:", true)
}
```

```output
1. ack after, no idempotency:
  crashed before the ack
  charges: [order 1001 R$ 120, order 1001 R$ 120]
2. ack after, idempotent:
  crashed before the ack
  msg-7f3a already processed: skips and just acks
  charges: [order 1001 R$ 120]
```

```notes
17 = "This check plays the part of `INSERT ... ON CONFLICT DO NOTHING`. In a real database, the unique key does it inside the transaction."
22 = "The new `Db` carries the charge and the mark together: both get in, or neither does."
24 = "The at-least-once window: the effect is already written, the ack hasn't gone out yet."
```

```python name=idempotent_consumer.py
import sqlite3
from collections import deque

SCHEMA = """
CREATE TABLE processed (id TEXT PRIMARY KEY);
CREATE TABLE charge (order_id INTEGER, cents INTEGER);
"""


def consume(db, queue, idempotent: bool, crash: bool) -> None:
    msg_id, order = queue[0]  # stays queued until the ack
    with db:  # one transaction: COMMIT on exit
        new = not idempotent or db.execute(
            "INSERT INTO processed VALUES (?)"
            " ON CONFLICT DO NOTHING", (msg_id,)).rowcount == 1
        if new:
            db.execute("INSERT INTO charge VALUES (?, 12000)",
                       (order,))
        else:
            print(f"  {msg_id} already processed: just acks")
    if crash:
        print("  crashed before the ack")
        return
    queue.popleft()  # ack


def scenario(title: str, idempotent: bool) -> None:
    print(title)
    db = sqlite3.connect(":memory:")
    db.executescript(SCHEMA)
    queue = deque([("msg-7f3a", 1001)])
    consume(db, queue, idempotent, crash=True)
    consume(db, queue, idempotent, crash=False)  # comes back
    [(total,)] = db.execute("SELECT count(*) FROM charge")
    print(f"  charges: {total}")


scenario("1. ack after, no idempotency:", False)
scenario("2. ack after, idempotent:", True)
```

```output
1. ack after, no idempotency:
  crashed before the ack
  charges: 2
2. ack after, idempotent:
  crashed before the ack
  msg-7f3a already processed: just acks
  charges: 1
```

```notes
15 = "sqlite3 speaks the same ON CONFLICT clause: rowcount is 0 when the id already exists."
12 = "The charge and the mark go in together, or neither does. Leaving the block commits; an exception rolls back."
21 = "The at-least-once window: the effect is already written, the ack hasn't gone out yet."
```

```go name=idempotent_consumer.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

type msg struct{ id, order string }

var (
	// database: the transaction only shows at COMMIT
	charges   []string
	processed map[string]bool
	// broker: only leaves the queue on the ack
	queue []msg
)

func consume(idem, crash bool) {
	m := queue[0]
	chg := slices.Clone(charges)
	proc := maps.Clone(processed)
	if idem && proc[m.id] {
		fmt.Println("  " + m.id +
			" already processed: skips and just acks")
	} else {
		proc[m.id] = true
		chg = append(chg, m.order+" R$ 120")
	}
	charges, processed = chg, proc // COMMIT
	if crash {
		fmt.Println("  crashed before the ack")
		return
	}
	queue = queue[1:] // ack
}

func scenario(title string, idem bool) {
	fmt.Println(title)
	charges, processed = nil, map[string]bool{}
	queue = []msg{{"msg-7f3a", "order 1001"}}
	consume(idem, true)  // charges and crashes
	consume(idem, false) // comes back, rereads
	fmt.Println("  charges:", charges)
}

func main() {
	scenario("1. ack after, no idempotency:", false)
	scenario("2. ack after, idempotent:", true)
}
```

```output
1. ack after, no idempotency:
  crashed before the ack
  charges: [order 1001 R$ 120 order 1001 R$ 120]
2. ack after, idempotent:
  crashed before the ack
  msg-7f3a already processed: skips and just acks
  charges: [order 1001 R$ 120]
```

```notes
23 = "In a database, this check and the mark are one `INSERT ... ON CONFLICT DO NOTHING`: zero rows means the id already exists."
30 = "The charge and the mark go in together, or neither does."
31 = "The at-least-once window: the effect is already written, the ack hasn't gone out yet."
```

```typescript name=idempotent-consumer.ts
type Msg = { id: string; order: string };

// database: the transaction only shows at COMMIT
let charges: string[] = [];
let processed = new Set<string>();
// broker: only leaves the queue on the ack
let queue: Msg[] = [];

function consume(idem: boolean, crash: boolean) {
  const m = queue[0];
  const chg = [...charges];
  const proc = new Set(processed);
  const repeated = idem && proc.has(m.id);
  if (idem) proc.add(m.id);
  if (repeated)
    console.log(`  ${m.id} already processed:`
      + " skips and just acks");
  else chg.push(`${m.order} R$ 120`);
  charges = chg;
  processed = proc;     // COMMIT
  if (crash) {
    console.log("  crashed before the ack");
    return;
  }
  queue.shift();        // ack
}

function scenario(title: string, idem: boolean) {
  console.log(title);
  charges = [];
  processed = new Set();
  queue = [{ id: "msg-7f3a", order: "order 1001" }];
  consume(idem, true);    // charges and crashes
  consume(idem, false);   // comes back, rereads
  console.log(`  charges: [${charges.join(", ")}]`);
}

scenario("1. ack after, no idempotency:", false);
scenario("2. ack after, idempotent:", true);
```

```output
1. ack after, no idempotency:
  crashed before the ack
  charges: [order 1001 R$ 120, order 1001 R$ 120]
2. ack after, idempotent:
  crashed before the ack
  msg-7f3a already processed: skips and just acks
  charges: [order 1001 R$ 120]
```

```notes
13 = "`has` plus `add` is safe here: nothing awaits in between. In the database, `INSERT ... ON CONFLICT DO NOTHING` does it in one step."
20 = "The charge and the mark go in together, or neither does."
21 = "The at-least-once window: the effect is already written, the ack hasn't gone out yet."
```

```panel
kind = "list"
track = "python"
title = "With SQLAlchemy and aiokafka"
items = [
  "`with session.begin():` holds the mark and the charge: both commit together.",
  "`insert(...).on_conflict_do_nothing()`, from `sqlalchemy.dialects.postgresql`.",
  "With `.returning(Processed.id)`, `session.scalar(stmt)` is `None` if it was already there: skip the charge.",
  "With `enable_auto_commit=False`, call `await consumer.commit()` only after the block.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Write and notify: dual write and outbox

- Saving to the database and publishing to the broker are two writes with no shared transaction: @Transactional covers the database, not Kafka.
- Dual write fails both ways: an order with no event, or a phantom event for an order that was rolled back.
- In the outbox, the event goes into a table in the same transaction as the order, and a relay publishes, waits for the ack and marks it.
- The relay reads by state (published_at IS NULL, never id > last) or by CDC, which reads the WAL.
- The relay also crashes between publishing and marking: the outbox guarantees nothing is lost, idempotency makes repeating harmless.

## ideia.md

```md
# Write and notify: dual write and outbox
- Saving the order and publishing the event are **two writes** with no shared transaction. `@Transactional` covers the database, not Kafka.
- **Dual write** fails both ways: an order with no event, or a phantom event for an undone order.
- **Outbox**: the event goes into an `outbox` table **in the same transaction** as the order.
- A separate **relay** reads the pending rows, publishes, waits for the ack and marks them.
- The relay reads by polling or by **CDC** (Change Data Capture), which reads the **WAL** (Write-Ahead Log).
- The relay also crashes between publishing and marking: **at-least-once up to the broker**. The consumer from ch. 2 is still required.
```

```notes
2 = "Why not 2PC (two-phase commit)? Kafka doesn't take part in it, and 2PC is slow and makes a coordinator a single point."
3 = "AFTER_COMMIT still loses the event if the process crashes right after the COMMIT. Modulith's publication registry is the same idea as the outbox."
4 = "The `aggregate_id` becomes the Kafka key: the events of the same order stay in order in the partition."
```

```kotlin name=ideia.md
# Write and notify: dual write and outbox
- Saving the order and publishing the event are **two writes** with no shared transaction. Exposed's `transaction { }` covers the database, not Kafka.
- **Dual write** fails both ways: an order with no event, or a phantom event for an undone order.
- **Outbox**: the event goes into an `outbox` table **in the same transaction** as the order.
- A separate **relay** reads the pending rows, publishes, waits for the ack and marks them.
- The relay reads by polling or by **CDC** (Change Data Capture), which reads the **WAL** (Write-Ahead Log).
- The relay also crashes between publishing and marking: **at-least-once up to the broker**. The consumer from ch. 2 is still required.
```

```notes
2 = "Why not 2PC (two-phase commit)? Kafka doesn't take part in it, and 2PC is slow and makes a coordinator a single point."
3 = "Publishing after the `transaction` block still loses the event if the process crashes right after the COMMIT."
4 = "The `aggregate_id` becomes the Kafka key: the events of the same order stay in order in the partition."
```

```python name=ideia.md
# Write and notify: dual write and outbox
- Saving the order and publishing the event are **two writes** with no shared transaction. `with session.begin():` covers the database, not Kafka.
- **Dual write** fails both ways: an order with no event, or a phantom event for an undone order.
- **Outbox**: the event goes into an `outbox` table **in the same transaction** as the order.
- A separate **relay** reads the pending rows, publishes, waits for the ack and marks them.
- The relay reads by polling or by **CDC** (Change Data Capture), which reads the **WAL** (Write-Ahead Log).
- The relay also crashes between publishing and marking: **at-least-once up to the broker**. The consumer from ch. 2 is still required.
```

```panel
kind = "flow"
title = "One write, then the relay"
steps = [
  "BEGIN",
  "INSERT orders",
  "INSERT outbox",
  "COMMIT",
  "relay reads pending",
  "send + waits for the ack",
  "UPDATE published",
]
```

```panel
kind = "table"
title = "How the relay reads"
header = ["Relay", "Cost"]
rows = [
  ["polling", "interval latency and queries on the database"],
  ["CDC (Debezium)", "operating Kafka Connect and the replication slot"],
]
```

## OutboxRelay.java

```java
import java.util.*;

public class OutboxRelay {
    static class Row {
        final String ev; boolean published;
        Row(String ev) { this.ev = ev; }
    }
    static List<String> orders = new ArrayList<>();
    static List<Row> outbox = new ArrayList<>();
    static List<String> topic = new ArrayList<>();

    static void dualWrite(String o, boolean up) {
        orders.add(o);               // COMMIT
        if (!up) throw new
            IllegalStateException("broker down");
        topic.add("ev-00");          // send
    }

    static void createWithOutbox(String o, String ev) {
        orders.add(o);
        outbox.add(new Row(ev));
    }

    // reads by state, publishes and only then marks
    static void relay(boolean crashBeforeMarking) {
        for (Row r : outbox) {
            if (r.published) continue;
            topic.add(r.ev);         // send + ack
            if (crashBeforeMarking) return;
            r.published = true;
        }
    }

    public static void main(String[] a) {
        try { dualWrite("order 1001", false); }
        catch (IllegalStateException e) {}
        System.out.println("1. dual write: database "
            + orders + " | topic " + topic);
        System.out.println(
            "   → order exists, event lost");

        createWithOutbox("order 1002", "ev-02");
        relay(true);   // publishes and crashes
        relay(false);  // the row is still pending
        System.out.println("2. outbox: topic "
            + topic);
        var seen = new HashSet<String>();
        long n = topic.stream()
            .filter(seen::add).count();
        System.out.println(
            "   → consumer applied " + n + " time");
    }
}
```

```output
1. dual write: database [order 1001] | topic []
   → order exists, event lost
2. outbox: topic [ev-02, ev-02]
   → consumer applied 1 time
```

```notes
19 = "BEGIN; INSERT orders; INSERT outbox; COMMIT: all or nothing."
27 = "By state, not by id cursor: COMMIT doesn't come out in id order, and the cursor would skip the late row."
29 = "Crashed here: the row stays pending and goes out again in the next round."
```

```kotlin name=outbox_relay.kt
class Row(val event: String, var published: Boolean = false)

val orders = mutableListOf<String>()
val outbox = mutableListOf<Row>()
val topic = mutableListOf<String>()

fun dualWrite(order: String, brokerUp: Boolean) {
    orders += order                 // COMMIT
    check(brokerUp) { "broker down" }
    topic += "ev-00"                // send
}

fun createWithOutbox(order: String, event: String) {
    orders += order
    outbox += Row(event)
}

// reads by state, publishes and only then marks
fun relay(crashBeforeMarking: Boolean) {
    for (row in outbox.filterNot { it.published }) {
        topic += row.event          // send + ack
        if (crashBeforeMarking) return
        row.published = true
    }
}

fun main() {
    runCatching {
        dualWrite("order 1001", brokerUp = false)
    }
    println("1. dual write: database $orders " +
        "| topic $topic")
    println("   → order exists, event lost")

    createWithOutbox("order 1002", "ev-02")
    relay(crashBeforeMarking = true)
    relay(crashBeforeMarking = false) // still pending
    println("2. outbox: topic $topic")
    println("   → consumer applied " +
        "${topic.distinct().size} time")
}
```

```output
1. dual write: database [order 1001] | topic []
   → order exists, event lost
2. outbox: topic [ev-02, ev-02]
   → consumer applied 1 time
```

```notes
14 = "BEGIN; INSERT orders; INSERT outbox; COMMIT: all or nothing."
20 = "By state, not by id cursor: COMMIT doesn't come out in id order, and the cursor would skip the late row."
22 = "Crashed here: the row stays pending and goes out again in the next round."
```

```python name=outbox_relay.py
import sqlite3

db = sqlite3.connect(":memory:")
db.executescript("""
CREATE TABLE orders (id INTEGER PRIMARY KEY);
CREATE TABLE outbox (ev TEXT, published INTEGER DEFAULT 0);
""")
topic: list[str] = []


def dual_write(order: int, broker_up: bool) -> None:
    with db:  # COMMIT of the order alone
        db.execute("INSERT INTO orders VALUES (?)", (order,))
    if not broker_up:
        raise ConnectionError("broker down")
    topic.append("ev-00")  # send


def create_with_outbox(order: int, ev: str) -> None:
    with db:  # order and event: all or nothing
        db.execute("INSERT INTO orders VALUES (?)", (order,))
        db.execute("INSERT INTO outbox (ev) VALUES (?)", (ev,))


# reads by state, publishes and only then marks
def relay(crash_before_marking: bool) -> None:
    pending = db.execute("SELECT rowid, ev FROM outbox"
                         " WHERE published = 0").fetchall()
    for row, ev in pending:
        topic.append(ev)  # send + ack
        if crash_before_marking:
            return
        with db:
            db.execute("UPDATE outbox SET published = 1"
                       " WHERE rowid = ?", (row,))


try:
    dual_write(1001, broker_up=False)
except ConnectionError:
    pass
orders = [i for (i,) in db.execute("SELECT id FROM orders")]
print(f"1. dual write: database {orders} | topic {topic}")
print("   → order exists, event lost")

create_with_outbox(1002, "ev-02")
relay(crash_before_marking=True)
relay(crash_before_marking=False)  # still pending
print(f"2. outbox: topic {topic}")
print(f"   → consumer applied {len(set(topic))} time")
```

```output
1. dual write: database [1001] | topic []
   → order exists, event lost
2. outbox: topic ['ev-02', 'ev-02']
   → consumer applied 1 time
```

```notes
20 = "BEGIN; INSERT orders; INSERT outbox; COMMIT: all or nothing."
28 = "By state, not by id cursor: COMMIT doesn't come out in id order, and the cursor would skip the late row."
31 = "Crashed here: the row stays pending and goes out again in the next round."
```

```go name=outbox_relay.go
package main

import (
	"errors"
	"fmt"
)

type row struct {
	ev        string
	published bool
}

var (
	orders []string
	outbox []*row
	topic  []string
)

func dualWrite(o string, up bool) error {
	orders = append(orders, o) // COMMIT
	if !up {
		return errors.New("broker down")
	}
	topic = append(topic, "ev-00") // send
	return nil
}

func createWithOutbox(o, ev string) {
	orders = append(orders, o)
	outbox = append(outbox, &row{ev: ev})
}

// reads by state, publishes and only then marks
func relay(crashBeforeMarking bool) {
	for _, r := range outbox {
		if r.published {
			continue
		}
		topic = append(topic, r.ev) // send + ack
		if crashBeforeMarking {
			return
		}
		r.published = true
	}
}

func main() {
	_ = dualWrite("order 1001", false)
	fmt.Println("1. dual write: database", orders,
		"| topic", topic)
	fmt.Println("   → order exists, event lost")

	createWithOutbox("order 1002", "ev-02")
	relay(true)  // publishes and crashes
	relay(false) // the row is still pending
	fmt.Println("2. outbox: topic", topic)
	seen := map[string]bool{}
	for _, e := range topic {
		seen[e] = true
	}
	fmt.Println("   → consumer applied",
		len(seen), "time")
}
```

```output
1. dual write: database [order 1001] | topic []
   → order exists, event lost
2. outbox: topic [ev-02 ev-02]
   → consumer applied 1 time
```

```notes
29 = "BEGIN; INSERT orders; INSERT outbox; COMMIT: all or nothing."
36 = "By state, not by id cursor: COMMIT doesn't come out in id order, and the cursor would skip the late row."
40 = "Crashed here: the row stays pending and goes out again in the next round."
```

```typescript name=outbox-relay.ts
type Row = { ev: string; published: boolean };

const orders: string[] = [];
const outbox: Row[] = [];
const topic: string[] = [];

function dualWrite(o: string, up: boolean) {
  orders.push(o);              // COMMIT
  if (!up) throw new Error("broker down");
  topic.push("ev-00");         // send
}

function createWithOutbox(o: string, ev: string) {
  orders.push(o);
  outbox.push({ ev, published: false });
}

// reads by state, publishes and only then marks
function relay(crashBeforeMarking: boolean) {
  for (const r of outbox) {
    if (r.published) continue;
    topic.push(r.ev);         // send + ack
    if (crashBeforeMarking) return;
    r.published = true;
  }
}

try { dualWrite("order 1001", false); }
catch {}
console.log(`1. dual write: database [${orders.join(", ")}]`
  + ` | topic [${topic.join(", ")}]`);
console.log("   → order exists, event lost");

createWithOutbox("order 1002", "ev-02");
relay(true);   // publishes and crashes
relay(false);  // the row is still pending
console.log(`2. outbox: topic [${topic.join(", ")}]`);
const applied = new Set(topic).size;
console.log(`   → consumer applied ${applied} time`);
```

```output
1. dual write: database [order 1001] | topic []
   → order exists, event lost
2. outbox: topic [ev-02, ev-02]
   → consumer applied 1 time
```

```notes
13 = "BEGIN; INSERT orders; INSERT outbox; COMMIT: all or nothing."
21 = "By state, not by id cursor: COMMIT doesn't come out in id order, and the cursor would skip the late row."
23 = "Crashed here: the row stays pending and goes out again in the next round."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Exactly-once: how far Kafka goes

- The idempotent producer, the default since Kafka 3.0, only removes duplicates from its own retries, in the same session.
- A Kafka transaction with read_committed makes writing to topics and advancing the offset atomic: exactly-once only from Kafka to Kafka.
- Database, provider and email stay outside: for them, at-least-once + idempotency, or the offset saved in the database in the effect's transaction.
- With Kafka and JPA in the same listener, the database commits first and Kafka after: best-effort one-phase commit, so the write stays idempotent.

## ideia.md

```md
# Exactly-once: how far Kafka goes
- **Idempotent producer** (the default since 3.0): the broker discards the repeat from its own retries.
- **Transaction** + `read_committed`: writing to topics and advancing the offset become a single commit.
- That is exactly-once **from Kafka to Kafka**, as in Kafka Streams with `exactly_once_v2`.
- Database, provider and email stay outside. For them: at-least-once + idempotency (**effectively once**).
```

```notes
3 = "In `application.yml`: `transaction-id-prefix: billing-tx-`, `isolation-level: read_committed` and `enable-auto-commit: false`."
```

```kotlin name=ideia.md
# Exactly-once: how far Kafka goes
- **Idempotent producer** (the default since 3.0): the broker discards the repeat from its own retries.
- **Transaction** + `read_committed`: `beginTransaction`, `send` and `sendOffsetsToTransaction` end in a single commit.
- That is exactly-once **from Kafka to Kafka**, as in Kafka Streams with `exactly_once_v2`.
- Database, provider and email stay outside. For them: at-least-once + idempotency (**effectively once**).
```

```notes
3 = "In the client: `transactional.id` on the producer; `isolation.level=read_committed` and `enable.auto.commit=false` on the consumer."
```

```python name=ideia.md
# Exactly-once: how far Kafka goes
- **Idempotent producer** (`enable_idempotence=True`; off by default in aiokafka): the broker discards the repeat from its own retries.
- **Transaction** + `read_committed`: writing to topics and advancing the offset become a single commit.
- That is exactly-once **from Kafka to Kafka**: `async with producer.transaction():` plus `send_offsets_to_transaction`.
- Database, provider and email stay outside. For them: at-least-once + idempotency (**effectively once**).
```

```notes
3 = "In aiokafka: a `transactional_id` on the producer; `isolation_level=\"read_committed\"` and `enable_auto_commit=False` on the consumer. `exactly_once_v2` is the Kafka Streams name, a Java library."
```

```panel
kind = "table"
title = "The four semantics"
header = ["Semantics", "How", "Risk", "When"]
rows = [
  ["at-most-once", "ack before", "silent loss", "telemetry"],
  ["at-least-once", "ack after", "duplicate", "business event"],
  ["Kafka exactly-once", "transaction + `read_committed`", "outside effect repeats", "Kafka to Kafka"],
  ["effectively once", "at-least-once + idempotency", "wrong key", "database, provider, email"],
]
```

## Boundary.java

```java
import java.util.*;

public class Boundary {
    static List<String> topicB = new ArrayList<>();
    static List<String> database = new ArrayList<>();
    static int offsetA = 0;

    // reads from A, charges in the database, writes to B
    static void cycle(String msg, boolean crash) {
        // Kafka transaction: B and the offset of A
        var tx = new ArrayList<String>();
        tx.add("invoice-" + msg);
        database.add("charge " + msg); // outside it
        if (crash) {
            System.out.println("crashed before the commit");
            return;        // the transaction aborts
        }
        topicB.addAll(tx);   // commit: both
        offsetA++;           // together or neither
    }

    public static void main(String[] a) {
        String[] topicA = { "1001" };
        cycle(topicA[offsetA], true);
        cycle(topicA[offsetA], false); // comes back
        System.out.println("topic B: " + topicB
            + " → once");
        System.out.println("database: " + database
            + " → repeated");
    }
}
```

```output
crashed before the commit
topic B: [invoice-1001] → once
database: [charge 1001, charge 1001] → repeated
```

```notes
13 = "The database isn't in the Kafka transaction: when it aborts, the charge stays."
```

```kotlin name=boundary.kt
val topicB = mutableListOf<String>()
val database = mutableListOf<String>()
var offsetA = 0

// reads from A, charges in the database, writes to B
fun cycle(msg: String, crash: Boolean) {
    // Kafka transaction: B and the offset of A
    val pending = listOf("invoice-$msg")
    database += "charge $msg" // outside it
    if (crash) {
        println("crashed before the commit")
        return                // the transaction aborts
    }
    topicB += pending         // commit: both
    offsetA++                 // together or neither
}

fun main() {
    val topicA = listOf("1001")
    cycle(topicA[offsetA], crash = true)
    cycle(topicA[offsetA], crash = false) // comes back
    println("topic B: $topicB → once")
    println("database: $database → repeated")
}
```

```output
crashed before the commit
topic B: [invoice-1001] → once
database: [charge 1001, charge 1001] → repeated
```

```notes
9 = "The database isn't in the Kafka transaction: when it aborts, the charge stays."
```

```python name=boundary.py
topic_b: list[str] = []
database: list[str] = []
offset_a = 0


# reads from A, charges in the database, writes to B
def cycle(msg: str, crash: bool) -> None:
    global offset_a
    # Kafka transaction: B and the offset of A
    tx = [f"invoice-{msg}"]
    database.append(f"charge {msg}")  # outside it
    if crash:
        print("crashed before the commit")
        return  # the transaction aborts
    topic_b.extend(tx)  # commit: both
    offset_a += 1       # together or neither


topic_a = ["1001"]
cycle(topic_a[offset_a], crash=True)
cycle(topic_a[offset_a], crash=False)  # comes back
print(f"topic B: {topic_b} → once")
print(f"database: {database} → repeated")
```

```output
crashed before the commit
topic B: ['invoice-1001'] → once
database: ['charge 1001', 'charge 1001'] → repeated
```

```notes
11 = "`async with producer.transaction()` does not cover the database: if it aborts, the charge stays."
```

```go name=boundary.go
package main

import "fmt"

var (
	topicB   []string
	database []string
	offsetA  int
)

// reads from A, charges in the database, writes to B
func cycle(msg string, crash bool) {
	// Kafka transaction: B and the offset of A
	tx := []string{"invoice-" + msg}
	database = append(database, "charge "+msg) // outside it
	if crash {
		fmt.Println("crashed before the commit")
		return // the transaction aborts
	}
	topicB = append(topicB, tx...) // commit: both
	offsetA++                      // together or neither
}

func main() {
	topicA := []string{"1001"}
	cycle(topicA[offsetA], true)
	cycle(topicA[offsetA], false) // comes back
	fmt.Println("topic B:", topicB, "→ once")
	fmt.Println("database:", database, "→ repeated")
}
```

```output
crashed before the commit
topic B: [invoice-1001] → once
database: [charge 1001 charge 1001] → repeated
```

```notes
15 = "The database isn't in the Kafka transaction: when it aborts, the charge stays."
```

```typescript name=boundary.ts
const topicB: string[] = [];
const database: string[] = [];
let offsetA = 0;

// reads from A, charges in the database, writes to B
function cycle(msg: string, crash: boolean) {
  // Kafka transaction: B and the offset of A
  const tx: string[] = [];
  tx.push(`invoice-${msg}`);
  database.push(`charge ${msg}`); // outside it
  if (crash) {
    console.log("crashed before the commit");
    return;        // the transaction aborts
  }
  topicB.push(...tx);  // commit: both
  offsetA++;           // together or neither
}

const topicA = ["1001"];
cycle(topicA[offsetA], true);
cycle(topicA[offsetA], false); // comes back
console.log(`topic B: [${topicB.join(", ")}] → once`);
console.log(`database: [${database.join(", ")}] → repeated`);
```

```output
crashed before the commit
topic B: [invoice-1001] → once
database: [charge 1001, charge 1001] → repeated
```

```notes
10 = "The database isn't in the Kafka transaction: when it aborts, the charge stays."
```

## incidente-email.txt

{{quiz:c4-incident-1}}

# Going deeper: what the interviewer digs into

- read_committed only reads up to the LSO: an open transaction blocks the partition with no error until transaction.timeout.ms, 60 s.
- Each transactional.id has a coordinator and an epoch. A zombie with an old epoch gets ProducerFencedException, so the prefix is stable and unique per instance.
- A relay with FOR UPDATE SKIP LOCKED trades away per-aggregate order: one active relay, a hash of the aggregate_id, or CDC.
- A stopped Debezium connector holds the WAL in the slot and fills the disk: alert on pg_replication_slots, max_slot_wal_keep_size and a heartbeat.

## incidente-lso.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# The Kafka transaction inside
- The `transactional.id` points to a **coordinator**: the leader of a partition of `__transaction_state`.
- `initTransactions()` gets a producer id and an **epoch**, the producer's generation.
- Each partition written is registered; `sendOffsetsToTransaction` adds the offsets.
- On commit: prepare, write **markers** to each partition and complete.
```

```notes
3 = "Zombie fencing: the new instance raises the epoch, and the old one gets ProducerFencedException. A random id on every startup turns the fence off."
```

```python name=ideia.md
# The Kafka transaction inside
- The `transactional.id` points to a **coordinator**: the leader of a partition of `__transaction_state`.
- `await producer.start()` gets a producer id and an **epoch**, the producer's generation.
- Each partition written is registered; `send_offsets_to_transaction` adds the offsets.
- On commit: prepare, write **markers** to each partition and complete.
```

```notes
3 = "Zombie fencing: the new instance raises the epoch, and the old one gets ProducerFenced. A random id on every startup turns the fence off."
```

```panel
kind = "flow"
title = "From start to commit"
caption = "It is a two-phase commit, but entirely inside Kafka."
steps = [
  "transactional.id",
  "coordinator",
  "producer id + epoch",
  "partitions registered",
  "prepare-commit",
  "markers",
  "completed",
]
```

## incidente-slot.log

{{quiz:c5-incident-2}}
