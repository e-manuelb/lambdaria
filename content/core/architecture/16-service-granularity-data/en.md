+++
title = "Service granularity and data"
npc = "Baker Olegário Fatia"
hello = [
  "A loaf sliced too thin crumbles. Sliced too thick, nobody can eat it.",
  "Tell me what each slice must do, and we will find where the knife goes.",
]
after = "Cut where the forces say, and keep together what must stay whole."

[techniques.weigh-split-and-merge]
name = "Weigh splitting against merging"
desc = "List the forces for splitting and the forces for keeping together, and cut only where the first outweigh the second."

[techniques.reuse-by-change-rate]
name = "Reuse by change rate"
desc = "Pick copy, library, shared service or sidecar by how often the code changes and whether it is domain or operational."

[techniques.one-owner-per-table]
name = "One owner per table"
desc = "Every table has one writing service; a second writer is fixed by splitting the table, delegating or merging the services."

[techniques.copy-with-a-budget]
name = "Copies carry a staleness budget"
desc = "Copy data only from a named owner, by events, and write down how old the copy may get."

[techniques.read-only-what-you-use]
name = "Read only what you use"
desc = "A consumer takes the fields it needs and ignores the rest, so the provider can add fields safely."

[[further_reading]]
title = "Software Architecture: The Hard Parts"
author = "Neal Ford, Mark Richards, Pramod Sadalage and Zhamak Dehghani"
chapter = "the chapters on service granularity, data ownership and distributed data access"
+++

# When to split, when to merge

- Granularity is the size of a service. Too big hurts change and scale; too small hurts the calls between services.
- Disintegrators push toward splitting. Integrators push toward keeping together. Weigh both, never only one.
- Write the decision down with the forces that won.

## idea.md

```md
# When to split, when to merge
- **Granularity** is how much one service does. There is no right size, only a trade-off for each part.
- **Disintegrators** are reasons to split:
  - **Scope**: the service does several unrelated jobs.
  - **Code volatility**: one part changes weekly, the rest yearly.
  - **Scalability**: parts need very different capacity.
  - **Fault tolerance**: a crash in one part must not stop the others.
  - **Security**: one part handles data that needs tighter access.
- **Integrators** are reasons to merge:
  - **Shared transaction**: the parts must commit or fail as one.
  - **Workflow**: the parts call each other in nearly every request.
  - **Shared code** that changes often.
  - **Data relationships**: the parts read the same tables together.
- Every split buys independence and charges network calls. Count both sides.
- Example: in a shop, search takes 2000 requests a second and price edits happen 3 times an hour. Scalability says split them.
```

```panel
kind = "table"
title = "The forces"
header = ["Force", "Points to", "Ask"]
rows = [
  ["scalability", "split", "does one part need far more capacity?"],
  ["code volatility", "split", "does one part ship weekly alone?"],
  ["shared transaction", "merge", "must the parts commit as one?"],
  ["workflow", "merge", "do they call each other every time?"],
]
```

## trap-split.txt

{{quiz:c1-trap-1}}

# Reuse: copy, library, service, sidecar

- Shared code is a trade-off, not a sin. Each way of sharing moves the cost somewhere else.
- Four ways: copy, shared library, shared service, sidecar.
- Choose by how often the code changes and whether it is domain or operational.

## idea.md

```md
# Reuse: copy, library, service, sidecar
- **Copy**: each service keeps its own version. No shared release, but a bug is fixed in every copy. Fits tiny, stable code.
- **Shared library**: compiled into each service, with a version. Calls are fast, but a change needs every user to upgrade, and old versions linger.
- **Shared service**: one running service that others call. A change lands in one place and reaches all at once. The price is a network call and a new way to fail.
- **Sidecar**: a helper process next to each service. A **service mesh** is a set of sidecars managed together. Fits tracing, retries and mTLS, not business rules.
- Rule of thumb: operational concern, sidecar. Stable technical code, library. Volatile domain rules, one service.
- A domain model inside a shared library ties the releases of every service that uses it.
- A date formatter changes once in years: a library is fine. A discount rule changes monthly: do not scatter it.
```

```panel
kind = "table"
title = "Four ways to share"
header = ["Way", "Change reaches", "Runtime cost"]
rows = [
  ["copy", "one service at a time", "none"],
  ["library", "after each upgrade", "none"],
  ["shared service", "all at once", "a call, a new failure"],
  ["sidecar", "with the mesh upgrade", "a hop on the host"],
]
```

## incident-common.txt

{{quiz:c2-incident-1}}

# Who owns the table

- A table has an owner when one service writes it. Others read through the owner or through a copy.
- Three cases: single, common and joint ownership.
- Joint ownership has three exits: table split, delegate, service consolidation.

## idea.md

```md
# Who owns the table
- **Single ownership**: one service writes the table. The simple, safe case.
- **Common ownership**: many services write the same table. Any change needs all of them. Give the table to one service that the others call.
- **Joint ownership**: two services write the same table, for example both update a customer's address.
- Three techniques for joint ownership:
  - **Table split**: cut the table by columns into two tables, one per owner. Fits when each column group already has one natural owner.
  - **Delegate**: one service owns the table and the other asks it to write. Pick the owner with the stronger business rules. The other pays a call.
  - **Service consolidation**: merge the two services, so one writer remains. Fits when they also need one transaction.
- The caller of a delegate gains a failure path: the owner may be down.
```

```panel
kind = "table"
title = "Joint ownership exits"
header = ["Technique", "What changes", "Cost"]
rows = [
  ["table split", "two tables, one owner each", "joins become calls"],
  ["delegate", "one writer, one caller", "a call per write"],
  ["consolidation", "one bigger service", "less independence"],
]
```

## trap-owners.txt

{{quiz:c3-trap-1}}

# Reading data you do not own

- A service often needs data that another service owns. The owner stays the only writer.
- Four ways: ask each time, replicated column, replicated cache, data domain.
- Every copy is stale by some amount. Write that amount down.

## idea.md

```md
# Reading data you do not own
- **Ask each time**: always fresh. Each request pays a call and fails when the owner is down.
- **Replicated column**: copy one column, such as a customer's name, into the reader's own table. Reads are local. Events keep it in sync.
- **Replicated cache**: each instance keeps an in-memory copy, loaded from the owner and updated by events. Fast, but every instance can differ for a while and a cold start has nothing.
- **Data domain**: a few closely related services share one schema, with each table still written by one of them. Coupling stays inside the group.
- A copy needs a **staleness budget**: how old it may get before it counts as a bug.
- Events can arrive out of order. Keep a version and ignore anything older than what you hold.
```

```panel
kind = "table"
title = "Where the data lives"
header = ["Option", "Fresh", "Reader fails when owner is down"]
rows = [
  ["ask each time", "yes", "yes"],
  ["replicated column", "a little late", "no"],
  ["replicated cache", "a little late", "no"],
  ["data domain", "same schema", "no"],
]
```

## PriceCache.java

```java
import java.util.*;

public class PriceCache {
    record Event(String sku, int cents, int version) {}

    // owner: the only writer of prices
    static class Catalog {
        private final Map<String, Integer> prices = new HashMap<>();
        private final List<Event> outbox = new ArrayList<>();
        private int version = 0;

        void setPrice(String sku, int cents) {
            prices.put(sku, cents);
            outbox.add(new Event(sku, cents, ++version));
        }

        List<Event> drain() {
            List<Event> out = new ArrayList<>(outbox);
            outbox.clear();
            return out;
        }
    }

    // reader: a local copy, changed only by events
    static class CartCache {
        private final Map<String, Integer> copy = new HashMap<>();
        private final Map<String, Integer> seen = new HashMap<>();

        void apply(Event e) {
            if (e.version() <= seen.getOrDefault(e.sku(), 0)) return;
            seen.put(e.sku(), e.version());
            copy.put(e.sku(), e.cents());
        }

        String price(String sku) {
            Integer cents = copy.get(sku);
            return cents == null ? "unknown" : cents + " cents";
        }
    }

    public static void main(String[] args) {
        Catalog catalog = new Catalog();
        CartCache cache = new CartCache();
        catalog.setPrice("tea", 400);
        for (Event e : catalog.drain()) cache.apply(e);
        System.out.println("after sync: " + cache.price("tea"));
        catalog.setPrice("tea", 450);
        System.out.println("event not delivered: " + cache.price("tea"));
        catalog.setPrice("tea", 500);
        List<Event> late = new ArrayList<>(catalog.drain());
        Collections.reverse(late);
        for (Event e : late) cache.apply(e);
        System.out.println("reversed delivery: " + cache.price("tea"));
        System.out.println("jam: " + cache.price("jam"));
    }
}
```

```output
after sync: 400 cents
event not delivered: 400 cents
reversed delivery: 500 cents
jam: unknown
```

```notes
30 = "A copy ignores any event not newer than the version it already holds."
48 = "The owner changed the price, but the event has not arrived: the copy is stale, and that is the budget at work."
53 = "Events delivered in reverse order still end on the newest price."
```

```go name=price_cache.go
package main

import (
	"fmt"
	"slices"
)

type Event struct {
	SKU     string
	Cents   int
	Version int
}

// owner: the only writer of prices
type Catalog struct {
	prices  map[string]int
	outbox  []Event
	version int
}

func (c *Catalog) SetPrice(sku string, cents int) {
	c.prices[sku] = cents
	c.version++
	c.outbox = append(c.outbox, Event{sku, cents, c.version})
}

func (c *Catalog) Drain() []Event {
	out := c.outbox
	c.outbox = nil
	return out
}

// reader: a local copy, changed only by events
type CartCache struct {
	copies map[string]int
	seen   map[string]int
}

func (c *CartCache) Apply(e Event) {
	if e.Version <= c.seen[e.SKU] {
		return
	}
	c.seen[e.SKU] = e.Version
	c.copies[e.SKU] = e.Cents
}

func (c *CartCache) Price(sku string) string {
	cents, ok := c.copies[sku]
	if !ok {
		return "unknown"
	}
	return fmt.Sprintf("%d cents", cents)
}

func main() {
	catalog := Catalog{prices: map[string]int{}}
	cache := CartCache{copies: map[string]int{}, seen: map[string]int{}}
	catalog.SetPrice("tea", 400)
	for _, e := range catalog.Drain() {
		cache.Apply(e)
	}
	fmt.Println("after sync:", cache.Price("tea"))
	catalog.SetPrice("tea", 450)
	fmt.Println("event not delivered:", cache.Price("tea"))
	catalog.SetPrice("tea", 500)
	late := catalog.Drain()
	slices.Reverse(late)
	for _, e := range late {
		cache.Apply(e)
	}
	fmt.Println("reversed delivery:", cache.Price("tea"))
	fmt.Println("jam:", cache.Price("jam"))
}
```

```output
after sync: 400 cents
event not delivered: 400 cents
reversed delivery: 500 cents
jam: unknown
```

```notes
40 = "A copy ignores any event not newer than the version it already holds."
63 = "The owner changed the price, but the event has not arrived: the copy is stale, and that is the budget at work."
67 = "Events delivered in reverse order still end on the newest price."
```

```python name=price_cache.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Event:
    sku: str
    cents: int
    version: int


# owner: the only writer of prices
class Catalog:
    def __init__(self) -> None:
        self.prices: dict[str, int] = {}
        self.outbox: list[Event] = []
        self.version = 0

    def set_price(self, sku: str, cents: int) -> None:
        self.prices[sku] = cents
        self.version += 1
        self.outbox.append(Event(sku, cents, self.version))

    def drain(self) -> list[Event]:
        out, self.outbox = self.outbox, []
        return out


# reader: a local copy, changed only by events
class CartCache:
    def __init__(self) -> None:
        self.copy: dict[str, int] = {}
        self.seen: dict[str, int] = {}

    def apply(self, event: Event) -> None:
        if event.version <= self.seen.get(event.sku, 0):
            return
        self.seen[event.sku] = event.version
        self.copy[event.sku] = event.cents

    def price(self, sku: str) -> str:
        cents = self.copy.get(sku)
        return "unknown" if cents is None else f"{cents} cents"


catalog = Catalog()
cache = CartCache()
catalog.set_price("tea", 400)
for event in catalog.drain():
    cache.apply(event)
print(f"after sync: {cache.price('tea')}")
catalog.set_price("tea", 450)
print(f"event not delivered: {cache.price('tea')}")
catalog.set_price("tea", 500)
for event in reversed(catalog.drain()):
    cache.apply(event)
print(f"reversed delivery: {cache.price('tea')}")
print(f"jam: {cache.price('jam')}")
```

```output
after sync: 400 cents
event not delivered: 400 cents
reversed delivery: 500 cents
jam: unknown
```

```notes
35 = "A copy ignores any event not newer than the version it already holds."
51 = "The owner changed the price, but the event has not arrived: the copy is stale, and that is the budget at work."
54 = "Events delivered in reverse order still end on the newest price."
```

```typescript name=price-cache.ts
type PriceEvent = { sku: string; cents: number; version: number };

// owner: the only writer of prices
function createCatalog() {
  const prices = new Map<string, number>();
  let outbox: PriceEvent[] = [];
  let version = 0;
  return {
    setPrice(sku: string, cents: number): void {
      prices.set(sku, cents);
      version += 1;
      outbox.push({ sku, cents, version });
    },
    drain(): PriceEvent[] {
      const out = outbox;
      outbox = [];
      return out;
    },
  };
}

// reader: a local copy, changed only by events
function createCartCache() {
  const copy = new Map<string, number>();
  const seen = new Map<string, number>();
  return {
    apply({ sku, cents, version }: PriceEvent): void {
      if (version <= (seen.get(sku) ?? 0)) return;
      seen.set(sku, version);
      copy.set(sku, cents);
    },
    price(sku: string): string {
      const cents = copy.get(sku);
      return cents === undefined ? "unknown" : `${cents} cents`;
    },
  };
}

const catalog = createCatalog();
const cache = createCartCache();
catalog.setPrice("tea", 400);
for (const event of catalog.drain()) cache.apply(event);
console.log(`after sync: ${cache.price("tea")}`);
catalog.setPrice("tea", 450);
console.log(`event not delivered: ${cache.price("tea")}`);
catalog.setPrice("tea", 500);
for (const event of catalog.drain().reverse()) cache.apply(event);
console.log(`reversed delivery: ${cache.price("tea")}`);
console.log(`jam: ${cache.price("jam")}`);
```

```output
after sync: 400 cents
event not delivered: 400 cents
reversed delivery: 500 cents
jam: unknown
```

```notes
28 = "A copy ignores any event not newer than the version it already holds."
45 = "The owner changed the price, but the event has not arrived: the copy is stale, and that is the budget at work."
47 = "Events delivered in reverse order still end on the newest price."
```

```kotlin name=price_cache.kt
data class Event(val sku: String, val cents: Int, val version: Int)

// owner: the only writer of prices
class Catalog {
    private val prices = mutableMapOf<String, Int>()
    private val outbox = mutableListOf<Event>()
    private var version = 0

    fun setPrice(sku: String, cents: Int) {
        prices[sku] = cents
        outbox.add(Event(sku, cents, ++version))
    }

    fun drain(): List<Event> {
        val out = outbox.toList()
        outbox.clear()
        return out
    }
}

// reader: a local copy, changed only by events
class CartCache {
    private val copy = mutableMapOf<String, Int>()
    private val seen = mutableMapOf<String, Int>()

    fun apply(e: Event) {
        if (e.version <= (seen[e.sku] ?: 0)) return
        seen[e.sku] = e.version
        copy[e.sku] = e.cents
    }

    fun price(sku: String): String =
        copy[sku]?.let { "$it cents" } ?: "unknown"
}

fun main() {
    val catalog = Catalog()
    val cache = CartCache()
    catalog.setPrice("tea", 400)
    for (e in catalog.drain()) cache.apply(e)
    println("after sync: ${cache.price("tea")}")
    catalog.setPrice("tea", 450)
    println("event not delivered: ${cache.price("tea")}")
    catalog.setPrice("tea", 500)
    val late = catalog.drain().reversed()
    for (e in late) cache.apply(e)
    println("reversed delivery: ${cache.price("tea")}")
    println("jam: ${cache.price("jam")}")
}
```

```output
after sync: 400 cents
event not delivered: 400 cents
reversed delivery: 500 cents
jam: unknown
```

```notes
27 = "A copy ignores any event not newer than the version it already holds."
43 = "The owner changed the price, but the event has not arrived: the copy is stale, and that is the budget at work."
45 = "Events delivered in reverse order still end on the newest price."
```

```csharp name=price_cache.cs
var catalog = new Catalog();
var cache = new CartCache();
catalog.SetPrice("tea", 400);
foreach (var e in catalog.Drain()) cache.Apply(e);
Console.WriteLine($"after sync: {cache.Price("tea")}");
catalog.SetPrice("tea", 450);
Console.WriteLine($"event not delivered: {cache.Price("tea")}");
catalog.SetPrice("tea", 500);
var late = catalog.Drain();
late.Reverse();
foreach (var e in late) cache.Apply(e);
Console.WriteLine($"reversed delivery: {cache.Price("tea")}");
Console.WriteLine($"jam: {cache.Price("jam")}");

record Event(string Sku, int Cents, int Version);

// owner: the only writer of prices
class Catalog
{
    private readonly Dictionary<string, int> _prices = [];
    private readonly List<Event> _outbox = [];
    private int _version;

    public void SetPrice(string sku, int cents)
    {
        _prices[sku] = cents;
        _outbox.Add(new Event(sku, cents, ++_version));
    }

    public List<Event> Drain()
    {
        List<Event> drained = [.. _outbox];
        _outbox.Clear();
        return drained;
    }
}

// reader: a local copy, changed only by events
class CartCache
{
    private readonly Dictionary<string, int> _copy = [];
    private readonly Dictionary<string, int> _seen = [];

    public void Apply(Event e)
    {
        if (e.Version <= _seen.GetValueOrDefault(e.Sku)) return;
        _seen[e.Sku] = e.Version;
        _copy[e.Sku] = e.Cents;
    }

    public string Price(string sku) =>
        _copy.TryGetValue(sku, out var cents) ? $"{cents} cents" : "unknown";
}
```

```output
after sync: 400 cents
event not delivered: 400 cents
reversed delivery: 500 cents
jam: unknown
```

```notes
7 = "The owner changed the price, but the event has not arrived: the copy is stale, and that is the budget at work."
12 = "Events delivered in reverse order still end on the newest price."
46 = "A copy ignores any event not newer than the version it already holds."
```

## incident-stale.txt

{{quiz:c4-incident-1}}

# Contracts between services

- A contract is what a service promises its callers: fields, meaning, errors and timing.
- Strict contracts catch changes early but break easily. Loose ones survive change but hide mistakes.
- A tolerant reader takes what it needs and ignores the rest.

## idea.md

```md
# Contracts between services
- A **contract** is the promise between a provider and its consumers: the fields, what they mean and when they appear.
- A **strict** contract types every field and rejects unknown ones. Mistakes show early, and any addition breaks readers.
- A **loose** contract is name-value pairs. It bends, but mistakes appear at run time and the meaning lives in documents.
- A **tolerant reader** takes the fields it needs and ignores the rest, so the provider can add fields without breaking it.
- A **consumer-driven contract**: each consumer writes down what it uses, and the provider runs those checks before every release.
- Safe change: add an optional field. Breaking change: remove or rename a field, make a field required, or change what a value means.
- A change of meaning keeps the schema valid and still breaks consumers. No tolerant reader can notice it.
- **Coexisting versions**: serve the old and the new shape side by side until the consumers move, and set a date to retire the old one.
```

```panel
kind = "table"
title = "Safe or breaking"
header = ["Change", "Result"]
rows = [
  ["add an optional field", "safe"],
  ["rename a field", "breaking"],
  ["make a field required", "breaking"],
  ["same field, new unit", "breaking, and silent"],
]
```

## TolerantReader.java

```java
import java.util.*;

public class TolerantReader {
    record Message(String id, int cents) {}

    // wire format: key=value pairs separated by semicolons
    static Map<String, String> fields(String wire) {
        Map<String, String> out = new LinkedHashMap<>();
        for (String pair : wire.split(";")) {
            String[] kv = pair.split("=", 2);
            out.put(kv[0], kv[1]);
        }
        return out;
    }

    // strict: a field it does not know is an error
    static Message strict(String wire) {
        Map<String, String> f = fields(wire);
        for (String key : f.keySet()) {
            if (!key.equals("id") && !key.equals("cents"))
                throw new IllegalArgumentException("unknown field " + key);
        }
        return new Message(f.get("id"), Integer.parseInt(f.get("cents")));
    }

    // tolerant: takes the fields it needs and ignores the rest
    static Message tolerant(String wire) {
        Map<String, String> f = fields(wire);
        return new Message(f.get("id"), Integer.parseInt(f.get("cents")));
    }

    public static void main(String[] args) {
        String[] wires = {"id=A1;cents=1250", "id=B2;cents=480;currency=EUR"};
        for (String wire : wires) {
            try {
                System.out.println("strict:   " + strict(wire));
            } catch (IllegalArgumentException e) {
                System.out.println("strict:   failed, " + e.getMessage());
            }
            System.out.println("tolerant: " + tolerant(wire));
        }
    }
}
```

```output
strict:   Message[id=A1, cents=1250]
tolerant: Message[id=A1, cents=1250]
strict:   failed, unknown field currency
tolerant: Message[id=B2, cents=480]
```

```notes
21 = "The strict reader fails on any unknown field."
27 = "The tolerant reader never looks at keys it does not need."
```

```go name=tolerant_reader.go
package main

import (
	"fmt"
	"maps"
	"slices"
	"strconv"
	"strings"
)

type Message struct {
	ID    string
	Cents int
}

// wire format: key=value pairs separated by semicolons
func fields(wire string) map[string]string {
	out := map[string]string{}
	for pair := range strings.SplitSeq(wire, ";") {
		key, value, _ := strings.Cut(pair, "=")
		out[key] = value
	}
	return out
}

func build(f map[string]string) (Message, error) {
	cents, err := strconv.Atoi(f["cents"])
	return Message{f["id"], cents}, err
}

// strict: a field it does not know is an error
func strict(wire string) (Message, error) {
	f := fields(wire)
	for _, key := range slices.Sorted(maps.Keys(f)) {
		if key != "id" && key != "cents" {
			return Message{}, fmt.Errorf("unknown field %s", key)
		}
	}
	return build(f)
}

// tolerant: takes the fields it needs and ignores the rest
func tolerant(wire string) (Message, error) {
	return build(fields(wire))
}

func show(name string, m Message, err error) {
	if err != nil {
		fmt.Println(name, "failed,", err)
		return
	}
	fmt.Printf("%s %+v\n", name, m)
}

func main() {
	wires := []string{"id=A1;cents=1250", "id=B2;cents=480;currency=EUR"}
	for _, wire := range wires {
		m, err := strict(wire)
		show("strict:  ", m, err)
		m, err = tolerant(wire)
		show("tolerant:", m, err)
	}
}
```

```output
strict:   {ID:A1 Cents:1250}
tolerant: {ID:A1 Cents:1250}
strict:   failed, unknown field currency
tolerant: {ID:B2 Cents:480}
```

```notes
35 = "The strict reader fails on any unknown field."
43 = "The tolerant reader never looks at keys it does not need."
```

```python name=tolerant_reader.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Message:
    code: str
    cents: int


# wire format: key=value pairs separated by semicolons
def fields(wire: str) -> dict[str, str]:
    return dict(pair.split("=", 1) for pair in wire.split(";"))


# strict: a field it does not know is an error
def strict(wire: str) -> Message:
    data = fields(wire)
    for key in data:
        if key not in ("id", "cents"):
            raise ValueError(f"unknown field {key}")
    return Message(data["id"], int(data["cents"]))


# tolerant: takes the fields it needs and ignores the rest
def tolerant(wire: str) -> Message:
    data = fields(wire)
    return Message(data["id"], int(data["cents"]))


for wire in ["id=A1;cents=1250", "id=B2;cents=480;currency=EUR"]:
    try:
        print(f"strict:   {strict(wire)}")
    except ValueError as error:
        print(f"strict:   failed, {error}")
    print(f"tolerant: {tolerant(wire)}")
```

```output
strict:   Message(code='A1', cents=1250)
tolerant: Message(code='A1', cents=1250)
strict:   failed, unknown field currency
tolerant: Message(code='B2', cents=480)
```

```notes
20 = "The strict reader fails on any unknown field."
25 = "The tolerant reader never looks at keys it does not need."
```

```typescript name=tolerant-reader.ts
type Message = { code: string; cents: number };

// wire format: key=value pairs separated by semicolons
function fields(wire: string): Record<string, string> {
  return Object.fromEntries(wire.split(";").map((pair) => pair.split("=")));
}

// strict: a field it does not know is an error
function strict(wire: string): Message {
  const data = fields(wire);
  for (const key of Object.keys(data)) {
    if (key !== "id" && key !== "cents") {
      throw new Error(`unknown field ${key}`);
    }
  }
  return { code: data.id, cents: Number(data.cents) };
}

// tolerant: takes the fields it needs and ignores the rest
function tolerant(wire: string): Message {
  const data = fields(wire);
  return { code: data.id, cents: Number(data.cents) };
}

for (const wire of ["id=A1;cents=1250", "id=B2;cents=480;currency=EUR"]) {
  try {
    console.log("strict:  ", strict(wire));
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    console.log(`strict:   failed, ${error.message}`);
  }
  console.log("tolerant:", tolerant(wire));
}
```

```output
strict:   { code: 'A1', cents: 1250 }
tolerant: { code: 'A1', cents: 1250 }
strict:   failed, unknown field currency
tolerant: { code: 'B2', cents: 480 }
```

```notes
12 = "The strict reader fails on any unknown field."
22 = "The tolerant reader never looks at keys it does not need."
```

```kotlin name=tolerant_reader.kt
data class Message(val id: String, val cents: Int)

// wire format: key=value pairs separated by semicolons
fun fields(wire: String): Map<String, String> =
    wire.split(";").associate { pair ->
        val (key, value) = pair.split("=", limit = 2)
        key to value
    }

// strict: a field it does not know is an error
fun strict(wire: String): Message {
    val f = fields(wire)
    for (key in f.keys) {
        if (key != "id" && key != "cents")
            throw IllegalArgumentException("unknown field $key")
    }
    return Message(f.getValue("id"), f.getValue("cents").toInt())
}

// tolerant: takes the fields it needs and ignores the rest
fun tolerant(wire: String): Message {
    val f = fields(wire)
    return Message(f.getValue("id"), f.getValue("cents").toInt())
}

fun main() {
    val wires = listOf("id=A1;cents=1250", "id=B2;cents=480;currency=EUR")
    for (wire in wires) {
        try {
            println("strict:   ${strict(wire)}")
        } catch (e: IllegalArgumentException) {
            println("strict:   failed, ${e.message}")
        }
        println("tolerant: ${tolerant(wire)}")
    }
}
```

```output
strict:   Message(id=A1, cents=1250)
tolerant: Message(id=A1, cents=1250)
strict:   failed, unknown field currency
tolerant: Message(id=B2, cents=480)
```

```notes
14 = "The strict reader fails on any unknown field."
21 = "The tolerant reader never looks at keys it does not need."
```

```csharp name=tolerant_reader.cs
string[] wires =
    ["id=A1;cents=1250", "id=B2;cents=480;currency=EUR"];
foreach (var wire in wires)
{
    try
    {
        Console.WriteLine($"strict:   {Readers.Strict(wire)}");
    }
    catch (FormatException e)
    {
        Console.WriteLine($"strict:   failed, {e.Message}");
    }
    Console.WriteLine($"tolerant: {Readers.Tolerant(wire)}");
}

record Message(string Id, int Cents);

static class Readers
{
    // wire format: key=value pairs separated by semicolons
    static Dictionary<string, string> Fields(string wire) =>
        wire.Split(';')
            .Select(pair => pair.Split('=', 2))
            .ToDictionary(kv => kv[0], kv => kv[1]);

    static Message Build(Dictionary<string, string> f) =>
        new(f["id"], int.Parse(f["cents"]));

    // strict: a field it does not know is an error
    public static Message Strict(string wire)
    {
        var f = Fields(wire);
        foreach (var key in f.Keys.Order(StringComparer.Ordinal))
        {
            if (key is not ("id" or "cents"))
                throw new FormatException($"unknown field {key}");
        }
        return Build(f);
    }

    // tolerant: takes the fields it needs and ignores the rest
    public static Message Tolerant(string wire) =>
        Build(Fields(wire));
}
```

```output
strict:   Message { Id = A1, Cents = 1250 }
tolerant: Message { Id = A1, Cents = 1250 }
strict:   failed, unknown field currency
tolerant: Message { Id = B2, Cents = 480 }
```

```notes
35 = "The strict reader fails on any unknown field."
42 = "The tolerant reader never looks at keys it does not need."
```

## incident-unit.txt

{{quiz:c5-incident-1}}
