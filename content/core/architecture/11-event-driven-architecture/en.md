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

```kotlin name=notification_vs_state.kt
// the registration service, owner of the data
class Registration {
    val cities = mutableMapOf<String, String>()
    var up = true
    var calls = 0
        private set

    fun fetchByApi(id: String): String {
        calls++ // like a GET /customers/{id}
        check(up) { "registration down" }
        return cities.getValue(id)
    }
}

data class CustomerUpdated(val customerId: String)
data class CustomerWithData(
    val customerId: String,
    val city: String,
)

val reg = Registration()
val copy = mutableMapOf<String, String>()

fun byNotification(e: CustomerUpdated): String = try {
    "recalculates shipping for ${reg.fetchByApi(e.customerId)}"
} catch (ex: IllegalStateException) {
    "FAILED (${ex.message})"
}

fun byState(e: CustomerWithData): String {
    copy[e.customerId] = e.city
    return "recalculates shipping for " +
        "${copy[e.customerId]} (local copy)"
}

fun main() {
    reg.cities["c-1"] = "Recife"
    repeat(3) { byNotification(CustomerUpdated("c-1")) }
    println("calls back to registration: ${reg.calls}")

    reg.up = false
    println("registration down:")
    println("  notification: " +
        byNotification(CustomerUpdated("c-2")))
    println("  state: " + byState(
        CustomerWithData("c-2", "Porto Alegre")))
}
```

```output
calls back to registration: 3
registration down:
  notification: FAILED (registration down)
  state: recalculates shipping for Porto Alegre (local copy)
```

```notes
9 = "Like a GET in HTTP (Hypertext Transfer Protocol): one call back per event, per consumer."
18 = "Only the fields shipping uses, not the whole table."
```

```python name=notification_vs_state.py
from dataclasses import dataclass


# the registration service, owner of the data
class Registration:
    def __init__(self) -> None:
        self.cities: dict[str, str] = {}
        self.online = True
        self.calls = 0

    def fetch_by_api(self, customer_id: str) -> str | None:
        self.calls += 1  # like a GET /customers/{id}
        if not self.online:
            raise ConnectionError("registration down")
        return self.cities.get(customer_id)


@dataclass(frozen=True)
class CustomerUpdated:
    customer_id: str


@dataclass(frozen=True)
class CustomerWithData:
    customer_id: str
    city: str


reg = Registration()
local_copy: dict[str, str] = {}


def by_notification(e: CustomerUpdated) -> str:
    try:
        city = reg.fetch_by_api(e.customer_id)
        return f"recalculates shipping for {city}"
    except ConnectionError as ex:
        return f"FAILED ({ex})"


def by_state(e: CustomerWithData) -> str:
    local_copy[e.customer_id] = e.city
    return (
        "recalculates shipping for "
        f"{local_copy[e.customer_id]} (local copy)"
    )


reg.cities["c-1"] = "Recife"
for _ in range(3):
    by_notification(CustomerUpdated("c-1"))
print(f"calls back to registration: {reg.calls}")

reg.online = False
print("registration down:")
print(
    "  notification: "
    + by_notification(CustomerUpdated("c-2"))
)
print(
    "  state: "
    + by_state(CustomerWithData("c-2", "Porto Alegre"))
)
```

```output
calls back to registration: 3
registration down:
  notification: FAILED (registration down)
  state: recalculates shipping for Porto Alegre (local copy)
```

```notes
12 = "Like a GET in HTTP (Hypertext Transfer Protocol): one call back per event, per consumer."
42 = "Only the fields shipping uses, not the whole table."
```


```go name=notification_vs_state.go
package main

import (
	"errors"
	"fmt"
)

// the registration service, owner of the data
type registration struct {
	cities map[string]string
	online bool
	calls  int
}

func (r *registration) fetchByAPI(id string) (string, error) {
	r.calls++ // like a GET /customers/{id}
	if !r.online {
		return "", errors.New("registration down")
	}
	return r.cities[id], nil
}

type customerUpdated struct{ customerID string }
type customerWithData struct{ customerID, city string }

var reg = &registration{cities: map[string]string{}, online: true}
var local = map[string]string{}

func byNotification(e customerUpdated) string {
	city, err := reg.fetchByAPI(e.customerID)
	if err != nil {
		return "FAILED (" + err.Error() + ")"
	}
	return "recalculates shipping for " + city
}

func byState(e customerWithData) string {
	local[e.customerID] = e.city
	return "recalculates shipping for " +
		local[e.customerID] + " (local copy)"
}

func main() {
	reg.cities["c-1"] = "Recife"
	for range 3 {
		byNotification(customerUpdated{"c-1"})
	}
	fmt.Println("calls back to registration:", reg.calls)

	reg.online = false
	fmt.Println("registration down:")
	fmt.Println("  notification:",
		byNotification(customerUpdated{"c-2"}))
	fmt.Println("  state:",
		byState(customerWithData{"c-2", "Porto Alegre"}))
}
```

```output
calls back to registration: 3
registration down:
  notification: FAILED (registration down)
  state: recalculates shipping for Porto Alegre (local copy)
```

```notes
16 = "Like a GET in HTTP (Hypertext Transfer Protocol): one call back per event, per consumer."
24 = "Only the fields shipping uses, not the whole table."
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

```php name=notification_vs_state.php
<?php
declare(strict_types=1);

// the registration service, owner of the data
final class Registration
{
    /** @var array<string, string> */
    public array $cities = [];
    public bool $online = true;
    public int $calls = 0;

    public function fetchByApi(string $id): string
    {
        $this->calls++; // like a GET /customers/{id}
        if (!$this->online) {
            throw new RuntimeException('registration down');
        }
        return $this->cities[$id];
    }
}

final readonly class CustomerUpdated
{
    public function __construct(public string $customerId) {}
}

final readonly class CustomerWithData
{
    public function __construct(
        public string $customerId,
        public string $city,
    ) {}
}

final class Shipping
{
    /** @var array<string, string> */
    private array $copy = [];

    public function __construct(private Registration $reg) {}

    public function byNotification(CustomerUpdated $e): string
    {
        try {
            return 'recalculates shipping for '
                . $this->reg->fetchByApi($e->customerId);
        } catch (RuntimeException $ex) {
            return "FAILED ({$ex->getMessage()})";
        }
    }

    public function byState(CustomerWithData $e): string
    {
        $this->copy[$e->customerId] = $e->city;
        return 'recalculates shipping for '
            . $this->copy[$e->customerId] . ' (local copy)';
    }
}

$reg = new Registration();
$shipping = new Shipping($reg);
$reg->cities['c-1'] = 'Recife';
for ($i = 0; $i < 3; $i++) {
    $shipping->byNotification(new CustomerUpdated('c-1'));
}
echo "calls back to registration: {$reg->calls}\n";

$reg->online = false;
echo "registration down:\n";
echo '  notification: ', $shipping->byNotification(
    new CustomerUpdated('c-2')), "\n";
echo '  state: ', $shipping->byState(
    new CustomerWithData('c-2', 'Porto Alegre')), "\n";
```

```output
calls back to registration: 3
registration down:
  notification: FAILED (registration down)
  state: recalculates shipping for Porto Alegre (local copy)
```

```notes
14 = "Like a GET in HTTP (Hypertext Transfer Protocol): one call back per event, per consumer."
31 = "Only the fields shipping uses, not the whole table."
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

```kotlin name=order_and_idempotency.kt
data class Event(
    val id: String, val order: String, val type: String)

const val PARTITIONS = 3
// the status required before each transition
val BEFORE = mapOf(
    "CREATED" to "-", "PAID" to "CREATED",
    "SHIPPED" to "PAID")

// the higher-numbered partition is read first:
// consumers move at different speeds
fun read(evs: List<Event>, keyByOrder: Boolean) =
    evs.groupBy {
        val key = if (keyByOrder) it.order else it.id
        key.hashCode().mod(PARTITIONS)
    }.toSortedMap(reverseOrder()).values.flatten()

fun apply(
    consumed: List<Event>, dedup: Boolean,
): String {
    var status = "-"
    var commissions = 0
    var rejected = 0
    val processed = mutableSetOf<String>()
    for (e in consumed) {
        if (dedup && !processed.add(e.id)) continue
        val t = e.type
        // repeating the current status is accepted
        if (BEFORE[t] != status && t != status) {
            rejected++
            continue
        }
        status = t
        if (t == "PAID") commissions++
    }
    return "status = $status, commissions = " +
        "$commissions, rejected = $rejected"
}

fun types(l: List<Event>) = l.map { it.type }

fun main() {
    val flow = listOf(
        Event("ev-1", "order-7", "CREATED"),
        Event("ev-2", "order-7", "PAID"),
        Event("ev-3", "order-7", "SHIPPED"))
    val wrong = read(flow, keyByOrder = false)
    println("key = event id: ${types(wrong)}")
    println("  " + apply(wrong, true))
    val right = read(flow, keyByOrder = true)
    println("key = order id: ${types(right)}")
    println("  " + apply(right, true))

    // rebalance: PAID arrives again
    val repeated = right.toMutableList()
    repeated.add(1, flow[1])
    println("PAID twice, without dedup:")
    println("  " + apply(repeated, false))
    println("PAID twice, with dedup:")
    println("  " + apply(repeated, true))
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
14 = "The wrong key: the event id spreads the same order across partitions. Publishing without a key gives the same result."
24 = "In production: a table with a unique key, in the same transaction as the commission. An in-memory Set vanishes on restart."
```

```python name=order_and_idempotency.py
import zlib
from dataclasses import dataclass


@dataclass(frozen=True)
class Event:
    id: str
    order: str
    type: str


PARTITIONS = 3
# the status required before each transition
BEFORE = {
    "CREATED": "-",
    "PAID": "CREATED",
    "SHIPPED": "PAID",
}


# the higher-numbered partition is read first:
# consumers run at different paces
def read(
    evs: list[Event], key_by_order: bool
) -> list[Event]:
    parts: list[list[Event]] = [
        [] for _ in range(PARTITIONS)
    ]
    for e in evs:
        key = e.order if key_by_order else e.id
        p = zlib.crc32(key.encode()) % PARTITIONS
        parts[p].append(e)
    return [e for part in reversed(parts) for e in part]


def apply(consumed: list[Event], dedupe: bool) -> str:
    status = "-"
    commissions = rejected = 0
    processed: set[str] = set()
    for e in consumed:
        if dedupe:
            if e.id in processed:
                continue
            processed.add(e.id)
        t = e.type
        # repeating the current status is accepted
        if BEFORE[t] != status and t != status:
            rejected += 1
            continue
        status = t
        if t == "PAID":
            commissions += 1
    return (
        f"status = {status}, commissions = {commissions}, "
        f"rejected = {rejected}"
    )


def types(evs: list[Event]) -> list[str]:
    return [e.type for e in evs]


stream = [
    Event("ev-1", "order-7", "CREATED"),
    Event("ev-2", "order-7", "PAID"),
    Event("ev-3", "order-7", "SHIPPED"),
]
wrong = read(stream, False)
print(f"key = event id: {types(wrong)}")
print("  " + apply(wrong, True))
right = read(stream, True)
print(f"key = order id: {types(right)}")
print("  " + apply(right, True))

# rebalance: the PAID arrives again
repeated = list(right)
repeated.insert(1, stream[1])
print("PAID twice, without dedup:")
print("  " + apply(repeated, False))
print("PAID twice, with dedup:")
print("  " + apply(repeated, True))
```

```output
key = event id: ['PAID', 'CREATED', 'SHIPPED']
  status = CREATED, commissions = 0, rejected = 2
key = order id: ['CREATED', 'PAID', 'SHIPPED']
  status = SHIPPED, commissions = 1, rejected = 0
PAID twice, without dedup:
  status = SHIPPED, commissions = 2, rejected = 0
PAID twice, with dedup:
  status = SHIPPED, commissions = 1, rejected = 0
```

```notes
30 = "The wrong key: the event id spreads the same order across partitions. Without a key the producer also spreads the records."
31 = "`crc32` instead of `hash()`: the `hash()` of a string changes from one process to another."
39 = "In production: a table with a unique key, in the same transaction as the commission. An in-memory Set vanishes on restart."
```


```go name=order_and_idempotency.go
package main

import (
	"fmt"
	"slices"
)

type event struct{ id, order, kind string }

const partitions = 3

// the status required before each transition
var before = map[string]string{
	"CREATED": "-", "PAID": "CREATED", "SHIPPED": "PAID",
}

// a simple, stable hash of the key
func hash(s string) (h uint32) {
	for _, b := range []byte(s) {
		h = 31*h + uint32(b)
	}
	return h
}

// the higher-numbered partition is read first:
// consumers run at different paces
func read(evs []event, keyByOrder bool) []event {
	var parts [partitions][]event
	for _, e := range evs {
		key := e.id
		if keyByOrder {
			key = e.order
		}
		p := hash(key) % partitions
		parts[p] = append(parts[p], e)
	}
	var consumed []event
	for _, p := range slices.Backward(parts[:]) {
		consumed = append(consumed, p...)
	}
	return consumed
}

func apply(consumed []event, dedupe bool) string {
	status := "-"
	commissions, rejected := 0, 0
	processed := map[string]bool{}
	for _, e := range consumed {
		if dedupe && processed[e.id] {
			continue
		}
		processed[e.id] = true
		// repeating the current status is accepted
		if before[e.kind] != status && e.kind != status {
			rejected++
			continue
		}
		status = e.kind
		if e.kind == "PAID" {
			commissions++
		}
	}
	return fmt.Sprintf("status = %s, commissions = %d, rejected = %d",
		status, commissions, rejected)
}

func kinds(evs []event) (out []string) {
	for _, e := range evs {
		out = append(out, e.kind)
	}
	return out
}

func main() {
	stream := []event{
		{"ev-1", "order-7", "CREATED"},
		{"ev-2", "order-7", "PAID"},
		{"ev-3", "order-7", "SHIPPED"},
	}
	wrong := read(stream, false)
	fmt.Println("key = event id:", kinds(wrong))
	fmt.Println(" ", apply(wrong, true))
	right := read(stream, true)
	fmt.Println("key = order id:", kinds(right))
	fmt.Println(" ", apply(right, true))

	// rebalance: the PAID arrives again
	repeated := slices.Insert(slices.Clone(right), 1, stream[1])
	fmt.Println("PAID twice, without dedup:")
	fmt.Println(" ", apply(repeated, false))
	fmt.Println("PAID twice, with dedup:")
	fmt.Println(" ", apply(repeated, true))
}
```

```output
key = event id: [PAID CREATED SHIPPED]
  status = CREATED, commissions = 0, rejected = 2
key = order id: [CREATED PAID SHIPPED]
  status = SHIPPED, commissions = 1, rejected = 0
PAID twice, without dedup:
  status = SHIPPED, commissions = 2, rejected = 0
PAID twice, with dedup:
  status = SHIPPED, commissions = 1, rejected = 0
```

```notes
30 = "The wrong key: the event id spreads the same order across partitions. Publishing without a key gives the same result."
52 = "In production: a table with a unique key, in the same transaction as the commission. An in-memory map vanishes on restart."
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

```php name=order_and_idempotency.php
<?php
declare(strict_types=1);

final readonly class Event
{
    public function __construct(
        public string $id,
        public string $order,
        public string $type,
    ) {}
}

const PARTITIONS = 3;
// the status required before each transition
const BEFORE = [
    'CREATED' => '-', 'PAID' => 'CREATED', 'SHIPPED' => 'PAID',
];

// the higher-numbered partition is read first:
// consumers run at different paces
/**
 * @param list<Event> $events
 * @return list<Event>
 */
function read(array $events, bool $keyByOrder): array
{
    $parts = array_fill(0, PARTITIONS, []);
    foreach ($events as $e) {
        $key = $keyByOrder ? $e->order : $e->id;
        $parts[crc32($key) % PARTITIONS][] = $e;
    }
    return array_merge(...array_reverse($parts));
}

/** @param list<Event> $consumed */
function apply(array $consumed, bool $dedupe): string
{
    $status = '-';
    $commissions = 0;
    $rejected = 0;
    $processed = [];
    foreach ($consumed as $e) {
        if ($dedupe && isset($processed[$e->id])) {
            continue;
        }
        $processed[$e->id] = true;
        $t = $e->type;
        // repeating the current status is accepted
        if (BEFORE[$t] !== $status && $t !== $status) {
            $rejected++;
            continue;
        }
        $status = $t;
        if ($t === 'PAID') {
            $commissions++;
        }
    }
    return "status = $status, commissions = $commissions, "
        . "rejected = $rejected";
}

/** @param list<Event> $events */
function types(array $events): string
{
    return '[' . implode(', ', array_column($events, 'type')) . ']';
}

$stream = [
    new Event('ev-1', 'order-7', 'CREATED'),
    new Event('ev-2', 'order-7', 'PAID'),
    new Event('ev-3', 'order-7', 'SHIPPED'),
];
$wrong = read($stream, false);
echo 'key = event id: ', types($wrong), "\n";
echo '  ', apply($wrong, true), "\n";
$right = read($stream, true);
echo 'key = order id: ', types($right), "\n";
echo '  ', apply($right, true), "\n";

// rebalance: the PAID arrives again
$repeated = $right;
array_splice($repeated, 1, 0, [$stream[1]]);
echo "PAID twice, without dedup:\n";
echo '  ', apply($repeated, false), "\n";
echo "PAID twice, with dedup:\n";
echo '  ', apply($repeated, true), "\n";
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
29 = "The wrong key: the event id spreads the same order across partitions. Publishing without a key gives the same result."
46 = "In production: a table with a unique key, in the same transaction as the commission. An in-memory array vanishes when the process ends."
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

```kotlin name=compat.kt
// schema: field -> has a default value?
typealias Schema = Map<String, Boolean>

fun reads(reader: Schema, data: Schema) = reader.all {
    (field, default) -> field in data || default
}

fun check(mode: String, old: Schema, newer: Schema): String {
    val ok = when (mode) {
        // new reader, old data
        "BACKWARD" -> reads(newer, old)
        // old reader, new data
        "FORWARD" -> reads(old, newer)
        else -> reads(newer, old) && reads(old, newer) // FULL
    }
    return if (ok) "accepted" else "rejected"
}

fun main() {
    val v1 = mapOf("orderId" to false, "coupon" to false)
    val withDefault = v1 + ("channel" to true)
    val noDefault = v1 + ("channel" to false)
    val noCoupon = v1 - "coupon"

    println("BACKWARD + channel with default: " +
        check("BACKWARD", v1, withDefault))
    println("BACKWARD + channel without default: " +
        check("BACKWARD", v1, noDefault))
    val breaks = if (reads(v1, noCoupon)) ""
        else " (old consumer breaks)"
    println("BACKWARD + remove coupon: " +
        check("BACKWARD", v1, noCoupon) + breaks)
    println("FORWARD + remove coupon without default: " +
        check("FORWARD", v1, noCoupon))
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
8 = "Run it in CI (Continuous Integration), with `auto.register.schemas: false` in the application: incompatible breaks the build."
```

```python name=compat.py
# schema: field -> has a default value?
def reads(
    reader: dict[str, bool], data: dict[str, bool]
) -> bool:
    return all(
        f in data or default
        for f, default in reader.items()
    )


def check(
    mode: str, old: dict[str, bool], newer: dict[str, bool]
) -> str:
    match mode:
        case "BACKWARD":  # new reader, old data
            ok = reads(newer, old)
        case "FORWARD":  # old reader, new data
            ok = reads(old, newer)
        case _:  # FULL
            ok = reads(newer, old) and reads(old, newer)
    return "accepted" if ok else "rejected"


v1 = {"orderId": False, "coupon": False}
with_default = {**v1, "channel": True}
no_default = {**v1, "channel": False}
no_coupon = {"orderId": False}

print(
    "BACKWARD + channel with default: "
    + check("BACKWARD", v1, with_default)
)
print(
    "BACKWARD + channel without default: "
    + check("BACKWARD", v1, no_default)
)
print(
    "BACKWARD + remove coupon: "
    + check("BACKWARD", v1, no_coupon)
    + (
        ""
        if reads(v1, no_coupon)
        else " (old consumer breaks)"
    )
)
print(
    "FORWARD + remove coupon without default: "
    + check("FORWARD", v1, no_coupon)
)
```

```output
BACKWARD + channel with default: accepted
BACKWARD + channel without default: rejected
BACKWARD + remove coupon: accepted (old consumer breaks)
FORWARD + remove coupon without default: rejected
```

```notes
2 = "Simplified: the real registry also checks types."
11 = "Run it in CI (Continuous Integration), with `auto.register.schemas: false` in the application: incompatible breaks the build."
```


```go name=compat.go
package main

import "fmt"

// schema: field -> has a default value?
type schema map[string]bool

func reads(reader, data schema) bool {
	for field, hasDefault := range reader {
		if _, found := data[field]; !found && !hasDefault {
			return false
		}
	}
	return true
}

func check(mode string, old, newer schema) string {
	var ok bool
	switch mode {
	case "BACKWARD": // new reader, old data
		ok = reads(newer, old)
	case "FORWARD": // old reader, new data
		ok = reads(old, newer)
	default: // FULL
		ok = reads(newer, old) && reads(old, newer)
	}
	if ok {
		return "accepted"
	}
	return "rejected"
}

func main() {
	v1 := schema{"orderId": false, "coupon": false}
	withDefault := schema{"orderId": false, "coupon": false,
		"channel": true}
	noDefault := schema{"orderId": false, "coupon": false,
		"channel": false}
	noCoupon := schema{"orderId": false}

	fmt.Println("BACKWARD + channel with default:",
		check("BACKWARD", v1, withDefault))
	fmt.Println("BACKWARD + channel without default:",
		check("BACKWARD", v1, noDefault))
	note := ""
	if !reads(v1, noCoupon) {
		note = " (old consumer breaks)"
	}
	fmt.Println("BACKWARD + remove coupon:",
		check("BACKWARD", v1, noCoupon)+note)
	fmt.Println("FORWARD + remove coupon without default:",
		check("FORWARD", v1, noCoupon))
}
```

```output
BACKWARD + channel with default: accepted
BACKWARD + channel without default: rejected
BACKWARD + remove coupon: accepted (old consumer breaks)
FORWARD + remove coupon without default: rejected
```

```notes
6 = "Simplified: the real registry also checks types."
17 = "Run it in CI (Continuous Integration), with schema auto-registration off in the application: incompatible breaks the build."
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

```php name=compat.php
<?php
declare(strict_types=1);

// schema: field -> has a default value?
/**
 * @param array<string, bool> $reader
 * @param array<string, bool> $data
 */
function reads(array $reader, array $data): bool
{
    foreach ($reader as $field => $hasDefault) {
        if (!array_key_exists($field, $data) && !$hasDefault) {
            return false;
        }
    }
    return true;
}

/**
 * @param array<string, bool> $old
 * @param array<string, bool> $newer
 */
function check(string $mode, array $old, array $newer): string
{
    $ok = match ($mode) {
        // new reader, old data
        'BACKWARD' => reads($newer, $old),
        // old reader, new data
        'FORWARD' => reads($old, $newer),
        default => reads($newer, $old)
            && reads($old, $newer), // FULL
    };
    return $ok ? 'accepted' : 'rejected';
}

$v1 = ['orderId' => false, 'coupon' => false];
$withDefault = $v1 + ['channel' => true];
$noDefault = $v1 + ['channel' => false];
$noCoupon = ['orderId' => false];

echo 'BACKWARD + channel with default: ',
    check('BACKWARD', $v1, $withDefault), "\n";
echo 'BACKWARD + channel without default: ',
    check('BACKWARD', $v1, $noDefault), "\n";
echo 'BACKWARD + remove coupon: ',
    check('BACKWARD', $v1, $noCoupon),
    reads($v1, $noCoupon) ? '' : ' (old consumer breaks)', "\n";
echo 'FORWARD + remove coupon without default: ',
    check('FORWARD', $v1, $noCoupon), "\n";
```

```output
BACKWARD + channel with default: accepted
BACKWARD + channel without default: rejected
BACKWARD + remove coupon: accepted (old consumer breaks)
FORWARD + remove coupon without default: rejected
```

```notes
9 = "Simplified: the real registry also checks types."
23 = "Run it in CI (Continuous Integration), with `auto.register.schemas: false` in the application: incompatible breaks the build."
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

```kotlin name=onboarding.kt
val down = setOf("anti-fraud")

// choreography: service -> event it subscribes to
val subscribes = mapOf(
    "anti-fraud" to "CustomerSignedUp",
    "accounts" to "CustomerApproved",
    "welcome" to "AccountOpened")
val queues = sortedMapOf<String, MutableList<String>>()
var errors = 0

fun publish(event: String, corr: String) {
    // the broker accepts: the publisher sees no error
    subscribes.filter { (s, e) -> e == event && s in down }
        .keys.forEach {
            queues.getOrPut(it) { mutableListOf() }
                .add("$event $corr")
        }
}

// orchestration: the flow written in one place
val steps = listOf("anti-fraud", "accounts", "welcome")

fun orchestrate(customer: String): String {
    val p = steps.firstOrNull { it in down }
        ?: return "$customer completed"
    return "$customer stuck at $p: timeout 30 s, retry 1/3"
}

fun <V> changed(b: Map<String, V>, a: Map<String, V>) =
    a.keys.filter { a[it] != b[it] }.sorted()

fun main() {
    publish("CustomerSignedUp", "onb-123")
    println("choreography:")
    println("  errors seen: $errors")
    println("  where is 123? nobody knows")
    println("  queue: $queues")
    println("orchestration:")
    println("  " + orchestrate("123"))

    val choreo = subscribes + ("crm" to "CustomerApproved")
    val orch = mapOf("orchestrator" to steps)
    val orch2 = mapOf(
        "orchestrator" to listOf("anti-fraud",
            "crm", "accounts", "welcome"),
        "crm" to listOf("CreateLead"))
    println("adding the CRM, who changes:")
    println("  choreography: ${changed(subscribes, choreo)}")
    println("  orchestration: ${changed(orch, orch2)}")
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
16 = "The correlation id goes in every event: it's what lets the trace cross the broker."
14 = "Nobody gets an error: the message just waits. The signal is the consumer lag, if there is an alert."
41 = "CRM (Customer Relationship Management): the new step creates the lead when the customer is approved."
```

```python name=onboarding.py
from collections.abc import Mapping

down = {"anti-fraud"}

# choreography: service -> event it subscribes to
subscribes = {
    "anti-fraud": "CustomerSignedUp",
    "accounts": "CustomerApproved",
    "welcome": "AccountOpened",
}
queues: dict[str, list[str]] = {}
errors = 0


def publish(event: str, corr: str) -> None:
    # the broker accepts: the publisher sees no error
    for service, wanted in subscribes.items():
        if wanted == event and service in down:
            queues.setdefault(service, []).append(
                f"{event} {corr}"
            )


# orchestration: the flow written in one place
steps = ["anti-fraud", "accounts", "welcome"]


def orchestrate(customer: str) -> str:
    for p in steps:
        if p in down:
            return (
                f"{customer} stuck at {p}: "
                "timeout 30 s, retry 1/3"
            )
    return f"{customer} completed"


def changed(
    a: Mapping[str, object], d: Mapping[str, object]
) -> list[str]:
    return sorted(k for k in d if d[k] != a.get(k))


publish("CustomerSignedUp", "onb-123")
print("choreography:")
print(f"  errors seen: {errors}")
print("  where is 123? nobody knows")
print(f"  queue: {queues}")
print("orchestration:")
print("  " + orchestrate("123"))

choreo = {**subscribes, "crm": "CustomerApproved"}
orch = {"orchestrator": steps}
orch2 = {
    "orchestrator": [
        "anti-fraud",
        "crm",
        "accounts",
        "welcome",
    ],
    "crm": ["CreateLead"],
}
print("adding the CRM, who changes:")
print(f"  choreography: {changed(subscribes, choreo)}")
print(f"  orchestration: {changed(orch, orch2)}")
```

```output
choreography:
  errors seen: 0
  where is 123? nobody knows
  queue: {'anti-fraud': ['CustomerSignedUp onb-123']}
orchestration:
  123 stuck at anti-fraud: timeout 30 s, retry 1/3
adding the CRM, who changes:
  choreography: ['crm']
  orchestration: ['crm', 'orchestrator']
```

```notes
19 = "The correlation id goes in every event: it's what lets the trace cross the broker."
46 = "Nobody gets an error: the message just waits. The signal is the consumer lag, if there is an alert."
52 = "CRM (Customer Relationship Management): the new step creates the lead when the customer is approved."
```


```go name=onboarding.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

var down = map[string]bool{"anti-fraud": true}

// choreography: service -> event it subscribes to
var subscribes = map[string]string{
	"anti-fraud": "CustomerSignedUp",
	"accounts":   "CustomerApproved",
	"welcome":    "AccountOpened",
}
var queues = map[string][]string{}
var errorsSeen = 0

func publish(event, corr string) {
	// the broker accepts: the publisher sees no error
	for service, wanted := range subscribes {
		if wanted == event && down[service] {
			queues[service] = append(queues[service], event+" "+corr)
		}
	}
}

// orchestration: the flow written in one place
var steps = []string{"anti-fraud", "accounts", "welcome"}

func orchestrate(customer string) string {
	for _, p := range steps {
		if down[p] {
			return customer + " stuck at " + p +
				": timeout 30 s, retry 1/3"
		}
	}
	return customer + " completed"
}

func changed[V any](b, a map[string]V) (s []string) {
	for _, k := range slices.Sorted(maps.Keys(a)) {
		if fmt.Sprint(a[k]) != fmt.Sprint(b[k]) {
			s = append(s, k)
		}
	}
	return s
}

func main() {
	publish("CustomerSignedUp", "onb-123")
	fmt.Println("choreography:")
	fmt.Println("  errors seen:", errorsSeen)
	fmt.Println("  where is 123? nobody knows")
	fmt.Println("  queue:", queues)
	fmt.Println("orchestration:")
	fmt.Println(" ", orchestrate("123"))

	choreo := maps.Clone(subscribes)
	choreo["crm"] = "CustomerApproved"
	orch := map[string][]string{"orchestrator": steps}
	orch2 := map[string][]string{
		"orchestrator": {"anti-fraud", "crm", "accounts", "welcome"},
		"crm":          {"CreateLead"},
	}
	fmt.Println("adding the CRM, who changes:")
	fmt.Println("  choreography:", changed(subscribes, choreo))
	fmt.Println("  orchestration:", changed(orch, orch2))
}
```

```output
choreography:
  errors seen: 0
  where is 123? nobody knows
  queue: map[anti-fraud:[CustomerSignedUp onb-123]]
orchestration:
  123 stuck at anti-fraud: timeout 30 s, retry 1/3
adding the CRM, who changes:
  choreography: [crm]
  orchestration: [crm orchestrator]
```

```notes
52 = "The correlation id goes in every event: it's what lets the trace cross the broker."
54 = "Nobody gets an error: the message just waits. The signal is the consumer lag, if there is an alert."
61 = "CRM (Customer Relationship Management): the new step creates the lead when the customer is approved."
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

```php name=onboarding.php
<?php
declare(strict_types=1);

const DOWN = ['anti-fraud'];
// choreography: service -> event it subscribes to
const SUBSCRIBES = [
    'anti-fraud' => 'CustomerSignedUp',
    'accounts' => 'CustomerApproved',
    'welcome' => 'AccountOpened',
];
// orchestration: the flow written in one place
const STEPS = ['anti-fraud', 'accounts', 'welcome'];

/** @param array<string, list<string>> $queues */
function publish(string $event, string $corr, array &$queues): void
{
    // the broker accepts: the publisher sees no error
    foreach (SUBSCRIBES as $service => $wanted) {
        if ($wanted === $event && in_array($service, DOWN, true)) {
            $queues[$service][] = "$event $corr";
        }
    }
}

function orchestrate(string $customer): string
{
    foreach (STEPS as $step) {
        if (in_array($step, DOWN, true)) {
            return "$customer stuck at $step"
                . ': timeout 30 s, retry 1/3';
        }
    }
    return "$customer completed";
}

/**
 * @param array<string, mixed> $before
 * @param array<string, mixed> $after
 */
function changed(array $before, array $after): string
{
    $names = [];
    foreach ($after as $name => $value) {
        if (($before[$name] ?? null) !== $value) {
            $names[] = $name;
        }
    }
    sort($names);
    return '[' . implode(', ', $names) . ']';
}

$queues = [];
$errors = 0;
publish('CustomerSignedUp', 'onb-123', $queues);
echo "choreography:\n";
echo "  errors seen: $errors\n";
echo "  where is 123? nobody knows\n";
foreach ($queues as $service => $waiting) {
    echo "  queue: $service = [", implode(', ', $waiting), "]\n";
}
echo "orchestration:\n";
echo '  ', orchestrate('123'), "\n";

$choreo = SUBSCRIBES + ['crm' => 'CustomerApproved'];
$orch = ['orchestrator' => STEPS];
$orch2 = [
    'orchestrator' => ['anti-fraud', 'crm', 'accounts', 'welcome'],
    'crm' => ['CreateLead'],
];
echo "adding the CRM, who changes:\n";
echo '  choreography: ', changed(SUBSCRIBES, $choreo), "\n";
echo '  orchestration: ', changed($orch, $orch2), "\n";
```

```output
choreography:
  errors seen: 0
  where is 123? nobody knows
  queue: anti-fraud = [CustomerSignedUp onb-123]
orchestration:
  123 stuck at anti-fraud: timeout 30 s, retry 1/3
adding the CRM, who changes:
  choreography: [crm]
  orchestration: [crm, orchestrator]
```

```notes
54 = "The correlation id goes in every event: it's what lets the trace cross the broker."
58 = "Nobody gets an error: the message just waits. The signal is the consumer lag, if there is an alert."
64 = "CRM (Customer Relationship Management): the new step creates the lead when the customer is approved."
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

```kotlin name=single_writer.kt
data class PriceChanged(val version: Int, val cents: Int)

fun copy(events: List<PriceChanged>) = events
    .fold(PriceChanged(0, 0)) { current, e ->
        if (e.version > current.version) e else current
    }.cents

fun main() {
    // two writers, each with its own counter
    val catalog = PriceChanged(2, 900)
    val promo = PriceChanged(2, 700)
    println("two writers:")
    println("  search: ${copy(listOf(catalog, promo))}")
    println("  cart:   ${copy(listOf(promo, catalog))}")

    // one writer: the promo sends a command
    val first = PriceChanged(2, 900)
    val second = PriceChanged(3, 700)
    println("single writer:")
    println("  search: ${copy(listOf(first, second))}")
    println("  cart:   ${copy(listOf(second, first))}")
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
11 = "Both say version 2, so each copy keeps whichever came first."
18 = "One owner numbers 2 then 3: every copy ends the same."
```

```python name=single_writer.py
from dataclasses import dataclass


@dataclass(frozen=True)
class PriceChanged:
    version: int
    cents: int


def copy_of(events: list[PriceChanged]) -> int:
    version, cents = 0, 0
    for e in events:
        if e.version > version:
            version, cents = e.version, e.cents
    return cents


# two writers, each with its own counter
catalog = PriceChanged(2, 900)
promo = PriceChanged(2, 700)
print("two writers:")
print(f"  search: {copy_of([catalog, promo])}")
print(f"  cart:   {copy_of([promo, catalog])}")

# one writer: promo sends a command to it
first = PriceChanged(2, 900)
second = PriceChanged(3, 700)
print("single writer:")
print(f"  search: {copy_of([first, second])}")
print(f"  cart:   {copy_of([second, first])}")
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
20 = "Both say version 2, so each copy keeps whichever came first."
27 = "One owner numbers 2 then 3: every copy ends the same."
```


```go name=single_writer.go
package main

import "fmt"

type priceChanged struct{ version, cents int }

func latest(events ...priceChanged) int {
	version, cents := 0, 0
	for _, e := range events {
		if e.version > version {
			version = e.version
			cents = e.cents
		}
	}
	return cents
}

func main() {
	// two writers, each with its own counter
	catalog := priceChanged{2, 900}
	promo := priceChanged{2, 700}
	fmt.Println("two writers:")
	fmt.Println("  search:", latest(catalog, promo))
	fmt.Println("  cart:  ", latest(promo, catalog))

	// one writer: promo sends a command to it
	first := priceChanged{2, 900}
	second := priceChanged{3, 700}
	fmt.Println("single writer:")
	fmt.Println("  search:", latest(first, second))
	fmt.Println("  cart:  ", latest(second, first))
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
21 = "Both say version 2, so each copy keeps whichever came first."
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

```php name=single_writer.php
<?php
declare(strict_types=1);

final readonly class PriceChanged
{
    public function __construct(
        public int $version,
        public int $cents,
    ) {}
}

function copyOf(PriceChanged ...$events): int
{
    $version = 0;
    $cents = 0;
    foreach ($events as $e) {
        if ($e->version > $version) {
            $version = $e->version;
            $cents = $e->cents;
        }
    }
    return $cents;
}

// two writers, each with its own counter
$catalog = new PriceChanged(2, 900);
$promo = new PriceChanged(2, 700);
echo "two writers:\n";
echo '  search: ', copyOf($catalog, $promo), "\n";
echo '  cart:   ', copyOf($promo, $catalog), "\n";

// one writer: promo sends a command to it
$first = new PriceChanged(2, 900);
$second = new PriceChanged(3, 700);
echo "single writer:\n";
echo '  search: ', copyOf($first, $second), "\n";
echo '  cart:   ', copyOf($second, $first), "\n";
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
27 = "Both say version 2, so each copy keeps whichever came first."
34 = "One owner numbers 2 then 3: every copy ends the same."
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
