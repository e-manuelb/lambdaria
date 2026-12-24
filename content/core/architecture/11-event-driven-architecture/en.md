+++
title = "Event-driven architecture"
npc = "Crier Aristeu"
hello = [
  "I shout what happened, and whoever wants to can listen.",
  "But I shout with the details. Otherwise the whole island comes asking me.",
]
after = "Old news arrived late? Check the version number."

[techniques.state-in-event]
name = "Data in the event"
desc = "The event carries the fields the consumers use, and nobody has to call the producer back."

[techniques.field-with-default]
name = "New field with a default"
desc = "In the event schema, a new field comes in with a default value, and old messages stay readable."

[techniques.newer-version-only]
name = "Local copy only accepts a higher version"
desc = "In a topic consumer, when an old event arrives after the new one (DLT, reprocessing): the local copy is only replaced by an event with a higher version. It doesn't help when the data's own owner writes twice."
+++

# What goes inside the event

- "Event-driven" hides three styles: notification carries only the id, state transfer carries the data the consumer uses, event sourcing makes the events the source of truth.
- With notification, the producer stays on the critical path: each event becomes a call back per consumer, and if it goes down, they all stop.
- With state transfer, each consumer keeps its own copy and works with the producer down. The price: eventually consistent copies and a wider contract.
- For customer data that many services read, I choose state transfer. Event sourcing, only when the history is the business itself.

## ideia.md

```md
# What goes inside the event
The doorman can announce "a package arrived" (you go down to see), send a photo of the box (you decide without going down) or keep the entry book (the whole history).
- **Notification**: type and id. Whoever needs the data calls the producer back.
- **State transfer**: the data the consumers use. Each one keeps its own copy.
- **Event sourcing**: the events are the source of truth, and the state is recomputed from them.
With notification, the producer **stays on the critical path** of everyone.
```

```notes
4 = "With the version, the consumer ignores an old event that arrives late."
5 = "Event sourcing and CQRS (Command Query Responsibility Segregation) stay with the distributed transactions master."
```

```panel
kind = "table"
title = "Three things called \"event\""
header = ["Style", "What goes in the event", "Gains", "Pays"]
rows = [
  ["Notification", "type and id", "small event, fresh data at the source", "calls back; the producer must be up"],
  ["State transfer", "the data the consumers use", "autonomous, fast consumer", "eventually consistent copies; wider contract"],
  ["Event sourcing", "every fact, as the source of truth", "full history, new views", "versioning events forever"],
]
```

## NotificationVsState.java

```java
import java.util.*;

public class NotificationVsState {
    // the registration service, owner of the data
    static class Registration {
        Map<String, String> cities = new HashMap<>();
        boolean online = true;
        int calls = 0;

        String fetchByApi(String id) {
            calls++; // like a GET /customers/{id}
            if (!online) throw new IllegalStateException(
                "registration down");
            return cities.get(id);
        }
    }

    record CustomerUpdated(String customerId) {}
    record CustomerWithData(String customerId,
                            String city) {}

    static Registration reg = new Registration();
    static Map<String, String> copy = new HashMap<>();

    static String byNotification(CustomerUpdated e) {
        try {
            return "recalculates shipping for "
                + reg.fetchByApi(e.customerId());
        } catch (IllegalStateException ex) {
            return "FAILED (" + ex.getMessage() + ")";
        }
    }

    static String byState(CustomerWithData e) {
        copy.put(e.customerId(), e.city());
        return "recalculates shipping for "
            + copy.get(e.customerId()) + " (local copy)";
    }

    public static void main(String[] args) {
        var out = System.out;
        reg.cities.put("c-1", "Recife");
        for (int i = 0; i < 3; i++)
            byNotification(new CustomerUpdated("c-1"));
        out.println("calls back to registration: "
            + reg.calls);

        reg.online = false;
        out.println("registration down:");
        out.println("  notification: " + byNotification(
            new CustomerUpdated("c-2")));
        out.println("  state: " + byState(
            new CustomerWithData("c-2", "Porto Alegre")));
    }
}
```

```output
calls back to registration: 3
registration down:
  notification: FAILED (registration down)
  state: recalculates shipping for Porto Alegre (local copy)
```

```notes
11 = "Like a GET in HTTP (Hypertext Transfer Protocol): one call back per event, per consumer."
19 = "Only the fields shipping uses, not the whole table."
```

```typescript name=notification-vs-state.ts
// the registration service, owner of the data
const registration = {
  cities: new Map<string, string>(),
  online: true,
  calls: 0,
  fetchByApi(id: string): string | undefined {
    this.calls++; // like a GET /customers/{id}
    if (!this.online)
      throw new Error("registration down");
    return this.cities.get(id);
  },
};

type CustomerUpdated = { customerId: string };
type CustomerWithData =
  { customerId: string; city: string };

const copy = new Map<string, string>();

function byNotification(e: CustomerUpdated) {
  try {
    return "recalculates shipping for "
      + registration.fetchByApi(e.customerId);
  } catch (error) {
    return `FAILED (${(error as Error).message})`;
  }
}

function byState(e: CustomerWithData) {
  copy.set(e.customerId, e.city);
  return "recalculates shipping for "
    + copy.get(e.customerId) + " (local copy)";
}

registration.cities.set("c-1", "Recife");
for (let i = 0; i < 3; i++)
  byNotification({ customerId: "c-1" });
console.log("calls back to registration: "
  + registration.calls);

registration.online = false;
console.log("registration down:");
console.log("  notification: "
  + byNotification({ customerId: "c-2" }));
console.log("  state: " + byState(
  { customerId: "c-2", city: "Porto Alegre" }));
```

```output
calls back to registration: 3
registration down:
  notification: FAILED (registration down)
  state: recalculates shipping for Porto Alegre (local copy)
```

```notes
7 = "Like a GET in HTTP (Hypertext Transfer Protocol): one call back per event, per consumer."
30 = "Only the fields shipping uses, not the whole table."
```

## incidente-cadastro.log

{{quiz:c1-incident-1}}

# Repeated and out of order

- Kafka only guarantees order within a partition. The event key is the entity id, so everything about one order lands in the same partition.
- Even with the right key, the consumer checks the version or the state transition: retry and reprocessing bring an old event after the new one.
- Delivery is at least once. Every event has a unique id, and the consumer records the processed ids in the same transaction as the effect.
- Writing a status is idempotent by nature. Charging, generating a commission and sending an email are not.

## ideia.md

```md
# Repeated and out of order
Letters from the same day arrive on different days, and "I canceled" can arrive before "I signed". That's why a contract has a protocol number.
- **Order only within the partition**, and the partition comes from the key. **Key = entity id.**
- The consumer **checks the version or the transition**, instead of trusting the order.
- Delivery **at least once**: after a rebalance, whatever wasn't acknowledged comes back.
- Each event has a **unique id**, recorded in the **same transaction** as the effect.
```

```notes
3 = "The key rule and deduplication in detail are in the Kafka and guaranteed delivery masters."
```

```panel
kind = "flow"
title = "The version protects the copy"
steps = [
  "event v2 applied",
  "v1 redelivered",
  "copy stays at v2",
]
```

## OrderAndIdempotency.java

```java
import java.util.*;

public class OrderAndIdempotency {
    record Event(String id, String order,
                 String type) {}
    static final int PARTITIONS = 3;
    // the status required before each transition
    static final Map<String, String> BEFORE = Map.of(
        "CREATED", "-", "PAID", "CREATED",
        "SHIPPED", "PAID");

    // the higher-numbered partition is read first:
    // consumers run at different paces
    static List<Event> read(List<Event> evs,
                            boolean keyByOrder) {
        var parts = new ArrayList<List<Event>>();
        for (int i = 0; i < PARTITIONS; i++)
            parts.add(new ArrayList<>());
        for (Event e : evs) {
            String key = keyByOrder
                ? e.order() : e.id();
            int p = Math.floorMod(key.hashCode(),
                PARTITIONS);
            parts.get(p).add(e);
        }
        var consumed = new ArrayList<Event>();
        for (int p = PARTITIONS - 1; p >= 0; p--)
            consumed.addAll(parts.get(p));
        return consumed;
    }

    static String apply(List<Event> consumed,
                        boolean dedupe) {
        String status = "-";
        int commissions = 0, rejected = 0;
        Set<String> processed = new HashSet<>();
        for (Event e : consumed) {
            if (dedupe && !processed.add(e.id()))
                continue;
            String t = e.type();
            // repeating the current status is accepted
            if (!BEFORE.get(t).equals(status)
                    && !t.equals(status)) {
                rejected++;
                continue;
            }
            status = t;
            if (t.equals("PAID")) commissions++;
        }
        return "status = " + status + ", commissions = "
            + commissions + ", rejected = " + rejected;
    }

    static String types(List<Event> l) {
        return l.stream().map(Event::type)
            .toList().toString();
    }

    public static void main(String[] args) {
        var out = System.out;
        var stream = List.of(
            new Event("ev-1", "order-7", "CREATED"),
            new Event("ev-2", "order-7", "PAID"),
            new Event("ev-3", "order-7", "SHIPPED"));
        var wrong = read(stream, false);
        out.println("key = event id: "
            + types(wrong));
        out.println("  " + apply(wrong, true));
        var right = read(stream, true);
        out.println("key = order id: "
            + types(right));
        out.println("  " + apply(right, true));

        // rebalance: the PAID arrives again
        var repeated = new ArrayList<>(right);
        repeated.add(1, stream.get(1));
        out.println("PAID twice, without dedup:");
        out.println("  " + apply(repeated, false));
        out.println("PAID twice, with dedup:");
        out.println("  " + apply(repeated, true));
    }
}
```

```output
key = event id: [PAID, CREATED, SHIPPED]
  status = CREATED, commissions = 0, rejected = 2
key = order id: [CREATED, PAID, SHIPPED]
  status = SHIPPED, commissions = 1, rejected = 0
PAID twice, without dedup:
  status = SHIPPED, commissions = 2, rejected = 0
PAID twice, with dedup:
  status = SHIPPED, commissions = 1, rejected = 0
```

```notes
20 = "The wrong key: the event id spreads the same order across partitions. Publishing without a key gives the same result."
36 = "In production: a table with a unique key, in the same transaction as the commission. An in-memory Set vanishes on restart."
```

```typescript name=order-and-idempotency.ts
type Event = { id: string; order: string; type: string };
const PARTITIONS = 3;
// the status required before each transition
const BEFORE: Record<string, string> = {
  CREATED: "-", PAID: "CREATED", SHIPPED: "PAID",
};

// same key, same hash, same partition
function partitionOf(key: string) {
  let hash = 0;
  for (const char of key)
    hash = (Math.imul(31, hash) + char.charCodeAt(0)) | 0;
  return ((hash % PARTITIONS) + PARTITIONS) % PARTITIONS;
}

// the higher-numbered partition is read first:
// consumers run at different paces
function read(events: Event[], keyByOrder: boolean) {
  const parts = Array.from(
    { length: PARTITIONS }, (): Event[] => []);
  for (const e of events) {
    const key = keyByOrder
      ? e.order : e.id;
    parts[partitionOf(key)].push(e);
  }
  return parts.reverse().flat();
}

function apply(consumed: Event[], dedupe: boolean) {
  let status = "-";
  let commissions = 0, rejected = 0;
  const processed = new Set<string>();
  for (const e of consumed) {
    if (dedupe && processed.has(e.id)) continue;
    processed.add(e.id);
    const t = e.type;
    // repeating the current status is accepted
    if (BEFORE[t] !== status && t !== status) {
      rejected++;
      continue;
    }
    status = t;
    if (t === "PAID") commissions++;
  }
  return `status = ${status}, commissions = `
    + `${commissions}, rejected = ${rejected}`;
}

const types = (events: Event[]) =>
  `[${events.map((e) => e.type).join(", ")}]`;

const stream: Event[] = [
  { id: "ev-1", order: "order-7", type: "CREATED" },
  { id: "ev-2", order: "order-7", type: "PAID" },
  { id: "ev-3", order: "order-7", type: "SHIPPED" },
];
const wrong = read(stream, false);
console.log(`key = event id: ${types(wrong)}`);
console.log(`  ${apply(wrong, true)}`);
const right = read(stream, true);
console.log(`key = order id: ${types(right)}`);
console.log(`  ${apply(right, true)}`);

// rebalance: the PAID arrives again
const repeated = right.toSpliced(1, 0, stream[1]);
console.log("PAID twice, without dedup:");
console.log(`  ${apply(repeated, false)}`);
console.log("PAID twice, with dedup:");
console.log(`  ${apply(repeated, true)}`);
```

```output
key = event id: [PAID, CREATED, SHIPPED]
  status = CREATED, commissions = 0, rejected = 2
key = order id: [CREATED, PAID, SHIPPED]
  status = SHIPPED, commissions = 1, rejected = 0
PAID twice, without dedup:
  status = SHIPPED, commissions = 2, rejected = 0
PAID twice, with dedup:
  status = SHIPPED, commissions = 1, rejected = 0
```

```notes
22 = "The wrong key: the event id spreads the same order across partitions. Publishing without a key gives the same result."
32 = "In production: a table with a unique key, in the same transaction as the commission. An in-memory Set vanishes on restart."
```

## armadilha.java

{{quiz:c2-trap-1}}

# The event is a contract

- A domain event is internal; an integration event is a public contract read by other teams. I never publish the internal class.
- Old messages are re-read: the schema registry rejects a version that breaks the topic's rule.
- BACKWARD, the default, protects the new consumer reading old data: a new field needs a default, but removing passes. If producers remove fields: FORWARD or FULL.
- I register the schema in CI, so an incompatible one breaks the build. Without compatibility: a new version, in parallel.
- The producer, owner of the fact, owns the schema. Consumers don't shape the event.

## ideia.md

```md
# The event is a contract
- A **domain event** is internal and changes with the code. An **integration event** goes to the broker: it is a **public contract**.
- Old messages stay in the topic and are re-read. The **schema registry** rejects what breaks the rule.
- A new field comes in **with a default**. Renaming is adding the new one and retiring the old one.
- Another type or meaning: **a new event version, in parallel**.
```

```notes
2 = "A database entity is internal too: it follows the refactoring."
3 = "Long retention: use _TRANSITIVE, which checks all versions."
```

```panel
kind = "table"
title = "The compatibility modes"
header = ["Mode", "Guarantees", "Who updates first"]
rows = [
  ["BACKWARD (default)", "new reader reads old data", "consumers"],
  ["FORWARD", "old reader reads new data", "producers"],
  ["FULL", "both directions", "any order"],
]
```

## Compat.java

```java
import java.util.*;

public class Compat {
    // schema: field -> has a default value?
    static boolean reads(Map<String, Boolean> reader,
                         Map<String, Boolean> data) {
        for (var c : reader.entrySet())
            if (!data.containsKey(c.getKey())
                    && !c.getValue()) return false;
        return true;
    }

    static String check(String mode,
            Map<String, Boolean> old,
            Map<String, Boolean> newer) {
        boolean ok = switch (mode) {
            // new reader, old data
            case "BACKWARD" -> reads(newer, old);
            // old reader, new data
            case "FORWARD" -> reads(old, newer);
            default -> reads(newer, old)
                && reads(old, newer); // FULL
        };
        return ok ? "accepted" : "rejected";
    }

    public static void main(String[] a) {
        var out = System.out;
        var v1 = Map.of("orderId", false,
            "coupon", false);
        var withDefault = Map.of("orderId", false,
            "coupon", false, "channel", true);
        var noDefault = Map.of("orderId", false,
            "coupon", false, "channel", false);
        var noCoupon = Map.of("orderId", false);

        out.println("BACKWARD + channel with default: "
            + check("BACKWARD", v1, withDefault));
        out.println("BACKWARD + channel without default: "
            + check("BACKWARD", v1, noDefault));
        out.println("BACKWARD + remove coupon: "
            + check("BACKWARD", v1, noCoupon)
            + (reads(v1, noCoupon) ? ""
                : " (old consumer breaks)"));
        out.println("FORWARD + remove coupon"
            + " without default: "
            + check("FORWARD", v1, noCoupon));
    }
}
```

```output
BACKWARD + channel with default: accepted
BACKWARD + channel without default: rejected
BACKWARD + remove coupon: accepted (old consumer breaks)
FORWARD + remove coupon without default: rejected
```

```notes
4 = "Simplified: the real registry also checks types."
13 = "Run it in CI (Continuous Integration), with `auto.register.schemas: false` in the application: incompatible breaks the build."
```

```typescript name=compat.ts
// schema: field -> has a default value?
// simplified: types are left out
type Schema = Record<string, boolean>;

const reads = (reader: Schema, data: Schema) =>
  Object.entries(reader).every(
    ([field, hasDefault]) => field in data || hasDefault);

type Mode = "BACKWARD" | "FORWARD" | "FULL";

function check(mode: Mode, old: Schema, newer: Schema) {
  const ok = {
    // new reader, old data
    BACKWARD: reads(newer, old),
    // old reader, new data
    FORWARD: reads(old, newer),
    FULL: reads(newer, old) && reads(old, newer),
  }[mode];
  return ok ? "accepted" : "rejected";
}

const v1 = { orderId: false, coupon: false };
const withDefault = { ...v1, channel: true };
const noDefault = { ...v1, channel: false };
const noCoupon = { orderId: false };

console.log("BACKWARD + channel with default: "
  + check("BACKWARD", v1, withDefault));
console.log("BACKWARD + channel without default: "
  + check("BACKWARD", v1, noDefault));
console.log("BACKWARD + remove coupon: "
  + check("BACKWARD", v1, noCoupon)
  + (reads(v1, noCoupon) ? ""
    : " (old consumer breaks)"));
console.log("FORWARD + remove coupon"
  + " without default: "
  + check("FORWARD", v1, noCoupon));
```

```output
BACKWARD + channel with default: accepted
BACKWARD + channel without default: rejected
BACKWARD + remove coupon: accepted (old consumer breaks)
FORWARD + remove coupon without default: rejected
```

```notes
3 = "Simplified: the real registry also checks types."
11 = "Run it in CI (Continuous Integration), with schema auto-registration off: incompatible breaks the build."
```

## incidente-cupom.log

{{quiz:c3-incident-1}}

# Choreography or orchestration

- In choreography, each service publishes what it did and subscribes to what interests it. A new step that only reacts is a new consumer, without touching anyone.
- The price: the flow isn't written anywhere, failure is silent (it only shows up as lag) and nobody says which step customer 123 is at.
- In orchestration, one component sends commands and keeps state, timeout and retry per instance. The price: it knows all the participants.
- Orchestration for a process with a clear owner and dependent steps; events to inform the rest of the company. And a correlation id in every event.

## ideia.md

```md
# Choreography or orchestration
In a June-festival square dance, everyone reacts to the music and nobody gives orders. On a construction site, the foreman says who comes in and when.
- **Choreography**: each service publishes what it did and subscribes to what interests it. A new step that only reacts = a new consumer.
- The price: the flow **isn't written anywhere**, and failure is silent.
- **Orchestration**: one component sends commands and keeps **state, timeout and retry** per instance. The price: it knows everyone.
- In practice, mix: orchestration for a process with a clear owner, events for the rest of the company.
```

```notes
5 = "Saga and compensation stay with the distributed transactions master. Here: visibility and flow owner."
```

```panel
kind = "table"
title = "Side by side"
header = ["", "Choreography", "Orchestration"]
rows = [
  ["Where the flow is written", "spread across the subscriptions", "in the orchestrator"],
  ["Who notices the failure", "the lag alert, if it exists", "the orchestrator, on timeout"],
  ["Adding a step", "only the new consumer", "the new service and the orchestrator"],
  ["Who knows whom", "each one, the previous event", "the orchestrator knows everyone"],
]
```

## Onboarding.java

```java
import java.util.*;

public class Onboarding {
    static Set<String> down = Set.of("anti-fraud");

    // choreography: service -> event it subscribes to
    static Map<String, String> subscribes = Map.of(
        "anti-fraud", "CustomerSignedUp",
        "accounts", "CustomerApproved",
        "welcome", "AccountOpened");
    static Map<String, List<String>> queues =
        new TreeMap<>();
    static int errors = 0;

    static void publish(String event, String corr) {
        // the broker accepts: the publisher sees no error
        for (var s : subscribes.entrySet())
            if (s.getValue().equals(event)
                    && down.contains(s.getKey()))
                queues.computeIfAbsent(s.getKey(),
                    k -> new ArrayList<>())
                    .add(event + " " + corr);
    }

    // orchestration: the flow written in one place
    static List<String> steps = List.of(
        "anti-fraud", "accounts", "welcome");

    static String orchestrate(String customer) {
        for (String p : steps)
            if (down.contains(p))
                return customer + " stuck at " + p
                    + ": timeout 30 s, retry 1/3";
        return customer + " completed";
    }

    static <V> Set<String> changed(Map<String, V> b,
                                   Map<String, V> a) {
        var s = new TreeSet<String>();
        for (var k : a.keySet())
            if (!a.get(k).equals(b.get(k))) s.add(k);
        return s;
    }

    public static void main(String[] x) {
        var out = System.out;
        publish("CustomerSignedUp", "onb-123");
        out.println("choreography:");
        out.println("  errors seen: " + errors);
        out.println("  where is 123? nobody knows");
        out.println("  queue: " + queues);
        out.println("orchestration:");
        out.println("  " + orchestrate("123"));

        var choreo = new TreeMap<>(subscribes);
        choreo.put("crm", "CustomerApproved");
        var orch = Map.of("orchestrator", steps);
        var orch2 = Map.of(
            "orchestrator", List.of("anti-fraud",
                "crm", "accounts", "welcome"),
            "crm", List.of("CreateLead"));
        out.println("adding the CRM, who changes:");
        out.println("  choreography: "
            + changed(subscribes, choreo));
        out.println("  orchestration: "
            + changed(orch, orch2));
    }
}
```

```output
choreography:
  errors seen: 0
  where is 123? nobody knows
  queue: {anti-fraud=[CustomerSignedUp onb-123]}
orchestration:
  123 stuck at anti-fraud: timeout 30 s, retry 1/3
adding the CRM, who changes:
  choreography: [crm]
  orchestration: [crm, orchestrator]
```

```notes
47 = "The correlation id goes in every event: it's what lets the trace cross the broker."
51 = "Nobody gets an error: the message just waits. The signal is the consumer lag, if there is an alert."
56 = "CRM (Customer Relationship Management): the new step creates the lead when the customer is approved."
```

```typescript name=onboarding.ts
const down = new Set(["anti-fraud"]);
type Flow = Record<string, string | string[]>;

// choreography: service -> event it subscribes to
const subscribes = {
  "anti-fraud": "CustomerSignedUp",
  accounts: "CustomerApproved",
  welcome: "AccountOpened",
};
const queues = new Map<string, string[]>();
let errors = 0;

function publish(event: string, correlation: string) {
  // the broker accepts: the publisher sees no error
  for (const [service, wanted] of Object.entries(subscribes))
    if (wanted === event && down.has(service))
      queues.set(service, [...(queues.get(service) ?? []),
        `${event} ${correlation}`]);
}

// orchestration: the flow written in one place
const steps = ["anti-fraud", "accounts", "welcome"];

function orchestrate(customer: string) {
  for (const step of steps)
    if (down.has(step))
      return `${customer} stuck at ${step}`
        + ": timeout 30 s, retry 1/3";
  return `${customer} completed`;
}

const changed = (before: Flow, after: Flow) =>
  Object.keys(after)
    .filter((k) => String(after[k]) !== String(before[k]))
    .sort()
    .join(", ");

publish("CustomerSignedUp", "onb-123");
console.log("choreography:");
console.log(`  errors seen: ${errors}`);
console.log("  where is 123? nobody knows");
for (const [service, waiting] of queues)
  console.log(`  queue: ${service} [${waiting}]`);
console.log("orchestration:");
console.log(`  ${orchestrate("123")}`);

const choreo = { ...subscribes, crm: "CustomerApproved" };
const orch = { orchestrator: steps };
const orch2 = {
  orchestrator: ["anti-fraud",
    "crm", "accounts", "welcome"],
  crm: ["CreateLead"],
};
console.log("adding the CRM, who changes:");
console.log("  choreography: "
  + `[${changed(subscribes, choreo)}]`);
console.log("  orchestration: "
  + `[${changed(orch, orch2)}]`);
```

```output
choreography:
  errors seen: 0
  where is 123? nobody knows
  queue: anti-fraud [CustomerSignedUp onb-123]
orchestration:
  123 stuck at anti-fraud: timeout 30 s, retry 1/3
adding the CRM, who changes:
  choreography: [crm]
  orchestration: [crm, orchestrator]
```

```notes
17 = "Nobody gets an error: the message just waits. The signal is the consumer lag, if there is an alert."
18 = "The correlation id goes in every event: it's what lets the trace cross the broker."
52 = "CRM (Customer Relationship Management): the new step creates the lead when the customer is approved."
```

## ticket-onboarding.txt

{{quiz:c4-incident-1}}

# Command, event, query and one writer

- A command asks one owner to do something and may be refused; an event states a fact that already happened; a query asks and changes nothing.
- Single writer: each piece of data has one service that changes it and publishes its events, numbered in one sequence.
- Others that want a change send that owner a command.

## idea.md

```md
# Ask, tell or look
"Close the window" is a request. "The window was closed" is news. "Is it open?" is only a look.
- **Command**: imperative (`ReserveSeat`), one receiver, can say no.
- **Event**: past tense (`SeatReserved`), any number of readers, nobody refuses it.
- **Query**: returns data, has no side effect.
- **Single writer**: the price has one owner. Two writers mean two version counters that cannot be compared.
- A command hidden in an event (`PleaseSendEmail`) ties the publisher to one reader.
```

```panel
kind = "table"
title = "Three kinds of message"
header = ["Kind", "Name", "Who answers"]
rows = [
  ["Command", "imperative", "one owner, may refuse"],
  ["Event", "past tense", "nobody has to"],
  ["Query", "question", "returns data"],
]
```

## SingleWriter.java

```java
import java.util.*;

public class SingleWriter {
    record PriceChanged(int version, int cents) {}

    static int copy(List<PriceChanged> events) {
        int version = 0, cents = 0;
        for (var e : events)
            if (e.version() > version) {
                version = e.version();
                cents = e.cents();
            }
        return cents;
    }

    public static void main(String[] args) {
        // two writers, each with its own counter
        var catalog = new PriceChanged(2, 900);
        var promo = new PriceChanged(2, 700);
        System.out.println("two writers:");
        System.out.println("  search: "
            + copy(List.of(catalog, promo)));
        System.out.println("  cart:   "
            + copy(List.of(promo, catalog)));

        // one writer: promo sends a command to it
        var first = new PriceChanged(2, 900);
        var second = new PriceChanged(3, 700);
        System.out.println("single writer:");
        System.out.println("  search: "
            + copy(List.of(first, second)));
        System.out.println("  cart:   "
            + copy(List.of(second, first)));
    }
}
```

```output
two writers:
  search: 900
  cart:   700
single writer:
  search: 700
  cart:   700
```

```notes
19 = "Both say version 2, so each copy keeps whichever came first."
28 = "One owner numbers 2 then 3: every copy ends the same."
```

```typescript name=single-writer.ts
type PriceChanged = { version: number; cents: number };

function copy(events: PriceChanged[]) {
  let version = 0, cents = 0;
  for (const e of events)
    if (e.version > version)
      ({ version, cents } = e);
  return cents;
}

// two writers, each with its own counter
const catalog = { version: 2, cents: 900 };
const promo = { version: 2, cents: 700 };
console.log("two writers:");
console.log(`  search: ${copy([catalog, promo])}`);
console.log(`  cart:   ${copy([promo, catalog])}`);

// one writer: promo sends a command to it
const first = { version: 2, cents: 900 };
const second = { version: 3, cents: 700 };
console.log("single writer:");
console.log(`  search: ${copy([first, second])}`);
console.log(`  cart:   ${copy([second, first])}`);
```

```output
two writers:
  search: 900
  cart:   700
single writer:
  search: 700
  cart:   700
```

```notes
13 = "Both say version 2, so each copy keeps whichever came first."
20 = "One owner numbers 2 then 3: every copy ends the same."
```

## trap-command.java

{{quiz:c5-trap-1}}

# Going deeper: what the interviewer digs into

- Lag growing on a single partition, with the same exception: a poison message retried in place. ErrorHandlingDeserializer plus DefaultErrorHandler with DeadLetterPublishingRecoverer send the record to the DLT, and the partition moves.
- @RetryableTopic doesn't block the partition, but it breaks the key's order. In an order-sensitive topic, I keep blocking retry or tolerate reordering by version.
- Duplicates after every deploy come from rebalance. Static membership, a cooperative assignor (or the Kafka 4 protocol) and graceful shutdown reduce them, but don't zero them.
- For the current state without the whole history: a compacted topic, key = id, a record with the complete state, a tombstone to delete, and the new service reads from the beginning.
- CloudEvents envelope: id, source, type and specversion standardized; source + id is a natural deduplication key.

## incidente-particao7.log

{{quiz:c5-incident-1}}

## estado-atual.md

```md
# Owner, envelope and current state
- Schema owner: the **producer**, owner of the fact. The consumer protects itself with the registry and with contract tests that run in the producer's pipeline.
- **Compacted topic** (`cleanup.policy=compact`), with key = customer id.
- Each record carries the **complete state**; compaction keeps at least the newest one of each key.
- Deleting is publishing a **tombstone**: a null value.
- The new service reads **from the beginning** and then keeps consuming.
- Compaction runs in the background: the reader tolerates old versions of the same key.
```

```panel
kind = "text"
title = "CloudEvents envelope"
caption = "CNCF (Cloud Native Computing Foundation) specification. The spec requires source + a unique id per event."
lines = [
  "`\"specversion\": \"1.0\",`",
  "`\"id\": \"ev-9f2c\",`",
  "`\"source\": \"/orders\",`",
  "`\"type\": \"com.example.shop.order.paid.v1\",`",
  "`\"subject\": \"order-7\",`",
  "`\"data\": { \"orderId\": \"order-7\", \"amountCents\": 15990 }`",
]
```
