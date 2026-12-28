+++
title = "Integration patterns"
npc = "Fisher Benvinda"
hello = [
  "The net's in! Every fish goes into its own basket, with the boat's label.",
  "Splitting is easy. Putting the whole order back together is the hard part.",
]
after = "A basket for what has no owner, a deadline for the order and a label on everything."

[techniques.default-route]
name = "Default route in the router"
desc = "The content router always has a default channel for invalid messages: a type nobody planned for doesn't vanish or block the flow."

[techniques.group-timeout]
name = "Group timeout"
desc = "The aggregator doesn't wait forever: once the deadline passes, it releases the partial result to an exception flow."

[techniques.canonical-model]
name = "Canonical model"
desc = "Each system translates only to and from a common format: N translators instead of up to N × (N − 1)."
+++

# Split and route without losing anyone

- Integrating by message means publishing headers plus a body to a channel: it decouples in time (B can be down) and in address (A doesn't know who B is).
- Point-to-point delivers each message to a single consumer; publish-subscribe delivers a copy to each subscriber.
- The splitter breaks the order apart and stamps correlationId, sequenceNumber and sequenceSize.
- The content router picks the channel and always has a default channel for invalid messages.

## ideia.md

```md
# Split and route
- Integrating by message: A publishes **headers + body** to a **channel**, and B reads from there. A doesn't call B.
- The channel decouples in **time** (B can be down) and in **address** (A doesn't know who B is).
- **Point-to-point**: each message goes to a single consumer, like a work queue. **Publish-subscribe**: each subscriber gets its own copy.
- **Pipes and filters**: each step does one thing and passes it on through a channel. Anything that doesn't speak messages comes in through a **channel adapter**.
- These are the **EIP** (Enterprise Integration Patterns). "Put a router here and an aggregator there" already explains the design.
```

```notes
4 = "In Kafka, point-to-point is one consumer group reading the topic; publish-subscribe, one consumer group per subscriber. In RabbitMQ: a queue with competing consumers x a fanout exchange."
```

```panel
kind = "flow"
title = "Pipes and filters"
caption = "Each box is a filter; each arrow is a channel. You can swap one filter without touching the others."
steps = [
  "Adapter",
  "Translator",
  "Enricher",
  "Router",
]
```

## Split.java

```java
import java.util.*;
import java.util.function.Consumer;

public class Split {
    record Item(String type, String name) {}
    record Message(Map<String, Object> h,
                    Item body) {}

    // splitter: one message per item
    static List<Message> splitter(String id,
            List<Item> items) {
        var out = new ArrayList<Message>();
        for (int i = 0; i < items.size(); i++)
            out.add(new Message(Map.of(
                "correlationId", id,
                "sequenceNumber", i + 1,
                "sequenceSize", items.size()),
                items.get(i)));
        return out;
    }

    static List<Message> invalid =
        new ArrayList<>();
    static Map<String, Consumer<Message>> routes =
        Map.of("physical", channel("warehouse"),
               "digital", channel("licenses"),
               "service", channel("schedule"));

    // content router: reads the item type
    static void router(Message m) {
        routes.getOrDefault(m.body().type(),
            invalid::add).accept(m);
    }

    public static void main(String[] a) {
        var p1 = splitter("P1", List.of(
            new Item("physical", "Laptop"),
            new Item("digital", "Antivirus"),
            new Item("service", "Installation")));
        var p3 = splitter("P3", List.of(
            new Item("digital", "E-book"),
            new Item("gift-card",
                     "Card R$ 50")));
        p1.forEach(Split::router);
        p3.forEach(Split::router);
        invalid.forEach(m ->
            show(m, "invalid"));
    }

    static Consumer<Message> channel(String name) {
        return m -> show(m, name);
    }

    static void show(Message m, String c) {
        System.out.println(m.h().get("correlationId")
            + " " + m.h().get("sequenceNumber")
            + "/" + m.h().get("sequenceSize")
            + " " + m.body().name() + " -> " + c);
    }
}
```

```output
P1 1/3 Laptop -> warehouse
P1 2/3 Antivirus -> licenses
P1 3/3 Installation -> schedule
P3 1/2 E-book -> licenses
P3 2/2 Card R$ 50 -> invalid
```

```notes
17 = "The aggregator can only join because the splitter said where it came from and how many parts to expect."
31 = "A type nobody planned for lands in invalid, with an alert. The gift card doesn't vanish or block the rest of the order."
```

```kotlin name=split.kt
data class Item(val type: String, val name: String)
data class Message(val h: Map<String, Any>, val body: Item)

// splitter: one message per item
fun splitter(id: String, items: List<Item>): List<Message> =
    items.mapIndexed { i, item ->
        Message(mapOf(
            "correlationId" to id,
            "sequenceNumber" to i + 1,
            "sequenceSize" to items.size),
            item)
    }

val invalid = mutableListOf<Message>()

fun channel(name: String): (Message) -> Unit =
    { show(it, name) }

val routes = mapOf(
    "physical" to channel("warehouse"),
    "digital" to channel("licenses"),
    "service" to channel("schedule"))

// content router: reads the item type
fun router(m: Message) {
    val send = routes[m.body.type]
    if (send != null) send(m) else invalid += m
}

fun show(m: Message, c: String) {
    println("${m.h["correlationId"]} " +
        "${m.h["sequenceNumber"]}/${m.h["sequenceSize"]} " +
        "${m.body.name} -> $c")
}

fun main() {
    val p1 = splitter("P1", listOf(
        Item("physical", "Laptop"),
        Item("digital", "Antivirus"),
        Item("service", "Installation")))
    val p3 = splitter("P3", listOf(
        Item("digital", "E-book"),
        Item("gift-card", "Card R$ 50")))
    p1.forEach(::router)
    p3.forEach(::router)
    invalid.forEach { show(it, "invalid") }
}
```

```output
P1 1/3 Laptop -> warehouse
P1 2/3 Antivirus -> licenses
P1 3/3 Installation -> schedule
P3 1/2 E-book -> licenses
P3 2/2 Card R$ 50 -> invalid
```

```notes
8 = "The aggregator can only join because the splitter said where each part came from and how many to expect."
27 = "A type nobody planned for lands in invalid, with an alert. The gift card neither vanishes nor blocks the rest of the order."
```

```python name=split.py
from dataclasses import dataclass


@dataclass
class Item:
    type: str
    name: str


@dataclass
class Message:
    headers: dict
    body: Item


# splitter: one message per item
def splitter(order, items):
    return [Message({"correlationId": order, "sequenceNumber": i,
                     "sequenceSize": len(items)}, item)
            for i, item in enumerate(items, start=1)]


def show(m, channel_name):
    h = m.headers
    print(f"{h['correlationId']} {h['sequenceNumber']}"
          f"/{h['sequenceSize']} {m.body.name} -> {channel_name}")


def channel(name):
    return lambda m: show(m, name)


invalid = []
routes = {"physical": channel("warehouse"),
          "digital": channel("licenses"),
          "service": channel("schedule")}


# content router: reads the item type
def router(m):
    routes.get(m.body.type, invalid.append)(m)


p1 = splitter("P1", [Item("physical", "Laptop"),
                     Item("digital", "Antivirus"),
                     Item("service", "Installation")])
p3 = splitter("P3", [Item("digital", "E-book"),
                     Item("gift-card", "Card R$ 50")])
for m in p1 + p3:
    router(m)
for m in invalid:
    show(m, "invalid")
```

```output
P1 1/3 Laptop -> warehouse
P1 2/3 Antivirus -> licenses
P1 3/3 Installation -> schedule
P3 1/2 E-book -> licenses
P3 2/2 Card R$ 50 -> invalid
```

```notes
19 = "The aggregator can only join because the splitter said where it came from and how many parts to expect."
41 = "A type nobody planned for lands in invalid, with an alert. The gift card doesn't vanish or block the rest of the order."
```

```typescript name=split.ts
type Item = { type: string; name: string };
type Stamp = {
  correlationId: string;
  sequenceNumber: number;
  sequenceSize: number;
};
type Message = { headers: Stamp; body: Item };

// splitter: one message per item
function splitter(id: string, items: Item[]): Message[] {
  return items.map((body, i) => ({
    headers: { correlationId: id, sequenceNumber: i + 1,
      sequenceSize: items.length },
    body,
  }));
}

const invalid: Message[] = [];
const channel = (name: string) => (m: Message) => show(m, name);
const routes = new Map([
  ["physical", channel("warehouse")],
  ["digital", channel("licenses")],
  ["service", channel("schedule")],
]);

// content router: reads the item type
function router(m: Message) {
  const deliver = routes.get(m.body.type);
  if (deliver) deliver(m);
  else invalid.push(m);
}

function show({ headers: h, body }: Message, c: string) {
  console.log(`${h.correlationId} ${h.sequenceNumber}`
    + `/${h.sequenceSize} ${body.name} -> ${c}`);
}

splitter("P1", [
  { type: "physical", name: "Laptop" },
  { type: "digital", name: "Antivirus" },
  { type: "service", name: "Installation" },
]).forEach(router);
splitter("P3", [
  { type: "digital", name: "E-book" },
  { type: "gift-card", name: "Card R$ 50" },
]).forEach(router);
invalid.forEach((m) => show(m, "invalid"));
```

```output
P1 1/3 Laptop -> warehouse
P1 2/3 Antivirus -> licenses
P1 3/3 Installation -> schedule
P3 1/2 E-book -> licenses
P3 2/2 Card R$ 50 -> invalid
```

```notes
13 = "The aggregator can only join because the splitter said where it came from and how many parts to expect."
30 = "A type nobody planned for lands in invalid, with an alert. The gift card doesn't vanish or block the rest of the order."
```

```go name=split.go
package main

import "fmt"

type item struct{ kind, name string }

type message struct {
	correlationID string
	seq, size     int
	body          item
}

// splitter: one message per item
func split(id string, items []item) []message {
	out := []message{}
	for i, it := range items {
		out = append(out, message{id, i + 1, len(items), it})
	}
	return out
}

func show(m message, channel string) {
	fmt.Printf("%s %d/%d %s -> %s\n", m.correlationID,
		m.seq, m.size, m.body.name, channel)
}

func channel(name string) func(message) {
	return func(m message) { show(m, name) }
}

func main() {
	routes := map[string]func(message){
		"physical": channel("warehouse"),
		"digital":  channel("licenses"),
		"service":  channel("schedule"),
	}
	invalid := []message{}

	p1 := split("P1", []item{
		{"physical", "Laptop"},
		{"digital", "Antivirus"},
		{"service", "Installation"}})
	p3 := split("P3", []item{
		{"digital", "E-book"},
		{"gift-card", "Card R$ 50"}})

	// content router: reads the item type
	for _, m := range append(p1, p3...) {
		handle, ok := routes[m.body.kind]
		if !ok {
			invalid = append(invalid, m)
			continue
		}
		handle(m)
	}
	for _, m := range invalid {
		show(m, "invalid")
	}
}
```

```output
P1 1/3 Laptop -> warehouse
P1 2/3 Antivirus -> licenses
P1 3/3 Installation -> schedule
P3 1/2 E-book -> licenses
P3 2/2 Card R$ 50 -> invalid
```

```notes
17 = "The aggregator can only join because the splitter said where it came from and how many parts to expect."
51 = "A type nobody planned for lands in invalid, with an alert. The gift card doesn't vanish or block the rest of the order."
```

```csharp name=split.cs
List<Message> invalid = [];
var routes = new Dictionary<string, Action<Message>>
{
    ["physical"] = Channel("warehouse"),
    ["digital"] = Channel("licenses"),
    ["service"] = Channel("schedule"),
};

var p1 = Split("P1", [
    new("physical", "Laptop"),
    new("digital", "Antivirus"),
    new("service", "Installation")]);
var p3 = Split("P3", [
    new("digital", "E-book"),
    new("gift-card", "Card R$ 50")]);
foreach (var m in p1.Concat(p3))
{
    Router(m);
}
foreach (var m in invalid)
{
    Show(m, "invalid");
}

// splitter: one message per item
static IEnumerable<Message> Split(string id, List<Item> items) =>
    items.Select((item, i) =>
        new Message(id, i + 1, items.Count, item));

// content router: reads the item type
void Router(Message m) =>
    routes.GetValueOrDefault(m.Body.Type, invalid.Add)(m);

Action<Message> Channel(string name) => m => Show(m, name);

void Show(Message m, string c) => Console.WriteLine(
    $"{m.CorrelationId} {m.SequenceNumber}/{m.SequenceSize} {m.Body.Name} -> {c}");

record Item(string Type, string Name);
record Message(string CorrelationId, int SequenceNumber,
    int SequenceSize, Item Body);
```

```output
P1 1/3 Laptop -> warehouse
P1 2/3 Antivirus -> licenses
P1 3/3 Installation -> schedule
P3 1/2 E-book -> licenses
P3 2/2 Card R$ 50 -> invalid
```

```notes
28 = "The aggregator can only join because the splitter said where it came from and how many parts to expect."
32 = "A type nobody planned for lands in invalid, with an alert. The gift card doesn't vanish or block the rest of the order."
```

```ruby name=split.rb
Item = Data.define(:type, :name)
Message = Data.define(:headers, :body)

# splitter: one message per item
def splitter(id, items)
  items.map.with_index(1) do |body, number|
    headers = {
      correlation_id: id,
      sequence_number: number,
      sequence_size: items.size
    }
    Message.new(headers:, body:)
  end
end

class Router
  def initialize
    @invalid = []
    @routes = {
      "physical" => channel("warehouse"),
      "digital" => channel("licenses"),
      "service" => channel("schedule")
    }
  end

  # content router: reads the item type
  def route(message)
    fallback = @invalid.method(:push)
    @routes.fetch(message.body.type, fallback).call(message)
  end

  def flush_invalid = @invalid.each { show(it, "invalid") }

  private

  def channel(name) = ->(message) { show(message, name) }

  def show(message, target)
    h = message.headers
    puts "#{h[:correlation_id]} #{h[:sequence_number]}" \
         "/#{h[:sequence_size]} " \
         "#{message.body.name} -> #{target}"
  end
end

router = Router.new
p1 = [
  Item.new("physical", "Laptop"),
  Item.new("digital", "Antivirus"),
  Item.new("service", "Installation")
]
p3 = [
  Item.new("digital", "E-book"),
  Item.new("gift-card", "Card R$ 50")
]
splitter("P1", p1).each { router.route(it) }
splitter("P3", p3).each { router.route(it) }
router.flush_invalid
```

```output
P1 1/3 Laptop -> warehouse
P1 2/3 Antivirus -> licenses
P1 3/3 Installation -> schedule
P3 1/2 E-book -> licenses
P3 2/2 Card R$ 50 -> invalid
```

```notes
10 = "The aggregator can only join because the splitter said where it came from and how many parts to expect."
29 = "A type nobody planned for lands in invalid, with an alert. The gift card doesn't vanish or block the rest of the order."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Joining: the aggregator is the piece with state

- The aggregator answers three questions: correlation, completion and timeout.
- The broker delivers at least once, so the group closes by the set of item ids, not a counter.
- When the group timeout passes, I release the partial result to an exception flow; I never wait forever.
- In-memory state doesn't scale: with several instances, a shared store or the order id as the response key.

## ideia.md

```md
# Joining: the aggregator keeps state
At shipping, a package closes only with the label's items. Half an hour missing one, you set it aside and warn.
- **Correlation**: which order is this response for?
- **Completion**: when is the group complete?
- **Timeout**: what do I do if it never completes?
- **Duplicate**: and if the same response arrives twice? The broker delivers at least once.
It's the hardest piece of the flow because it's the only one that keeps state.
```

```notes
5 = "A late response opens a new group; with expireGroupsUponTimeout(false), it goes to the discard channel, which must lead somewhere useful."
```

```panel
kind = "table"
track = "java"
title = "The four questions in Spring Integration"
caption = "By default, the group lives in an in-memory `SimpleMessageStore`."
header = ["Question", "Where it lives"]
rows = [
  ["correlation", "`correlationId`, which the splitter already fills in"],
  ["completion", "`releaseStrategy`; the default, `SimpleSequenceSizeReleaseStrategy`, only counts"],
  ["timeout", "`groupTimeout` + `sendPartialResultOnExpiry(true)`"],
  ["duplicate", "`SequenceSizeReleaseStrategy` drops a repeated `sequenceNumber`"],
]
```

## Aggregator.java

```java
import java.util.*;

public class Aggregator {
    record Response(String order, String itemId,
                    int total, String body) {}

    static class Group {
        Set<String> items = new HashSet<>();
        List<String> bodies = new ArrayList<>();
        int total;
    }

    static Map<String, Group> groups =
        new LinkedHashMap<>();
    static boolean bySet;

    static void receive(Response r) {
        var g = groups.computeIfAbsent(r.order(),
            k -> new Group());
        g.total = r.total();
        if (bySet && !g.items.add(r.itemId())) {
            log("duplicate " + r.itemId()
                + " ignored");
            return;
        }
        g.bodies.add(r.body());
        int n = bySet ? g.items.size()
                            : g.bodies.size();
        if (n == g.total) {
            log(r.order() + " COMPLETE -> "
                + g.bodies);
            groups.remove(r.order());
        }
    }

    // group timeout expired: release the partial
    static void expireGroups() {
        groups.forEach((p, g) -> log(p
            + " PARTIAL on timeout ("
            + g.bodies.size() + " of " + g.total
            + ") -> " + g.bodies));
        groups.clear();
    }

    public static void main(String[] a) {
        // P2 = Chair + Table. The Table is still in the warehouse;
        // the broker delivers the Chair twice.
        var chair = new Response("P2", "P2-1", 2,
            "warehouse:Chair");
        for (boolean c : List.of(false, true)) {
            bySet = c;
            receive(chair);
            receive(chair);
            expireGroups();
        }
    }

    static void log(String s) {
        System.out.println((bySet
            ? "set: " : "counter: ") + s);
    }
}
```

```output
counter: P2 COMPLETE -> [warehouse:Chair, warehouse:Chair]
set: duplicate P2-1 ignored
set: P2 PARTIAL on timeout (1 of 2) -> [warehouse:Chair]
```

```notes
18 = "This map only groups what this process receives. In Kafka, a key always goes to the same partition, read by one consumer of the group."
21 = "`add` returns false if the id was already in: the redelivery doesn't count twice."
27 = "Counting can't tell two responses apart from the same response twice: two chairs, no table."
37 = "Here, by hand; in Spring Integration, it's the `groupTimeout`."
```

```kotlin name=aggregator.kt
data class Response(val order: String, val itemId: String,
    val total: Int, val body: String)

class Group(val total: Int) {
    val items = mutableSetOf<String>()
    val bodies = mutableListOf<String>()
}

val groups = linkedMapOf<String, Group>()
var bySet = false

fun receive(r: Response) {
    val g = groups.getOrPut(r.order) { Group(r.total) }
    if (bySet && !g.items.add(r.itemId)) {
        log("duplicate ${r.itemId} ignored")
        return
    }
    g.bodies += r.body
    val n = if (bySet) g.items.size else g.bodies.size
    if (n == g.total) {
        log("${r.order} COMPLETE -> ${g.bodies}")
        groups.remove(r.order)
    }
}

// group timeout expired: release the partial
fun expireGroups() {
    for ((p, g) in groups) {
        log("$p PARTIAL on timeout " +
            "(${g.bodies.size} of ${g.total}) -> ${g.bodies}")
    }
    groups.clear()
}

fun log(s: String) {
    println((if (bySet) "set: " else "counter: ") + s)
}

fun main() {
    // P2 = Chair + Table. The Table is still in the warehouse;
    // the broker delivers the Chair twice.
    val chair = Response("P2", "P2-1", 2, "warehouse:Chair")
    for (c in listOf(false, true)) {
        bySet = c
        receive(chair)
        receive(chair)
        expireGroups()
    }
}
```

```output
counter: P2 COMPLETE -> [warehouse:Chair, warehouse:Chair]
set: duplicate P2-1 ignored
set: P2 PARTIAL on timeout (1 of 2) -> [warehouse:Chair]
```

```notes
9 = "This map only groups what this process receives. In Kafka, the same key always goes to the same partition, read by a single consumer of the group."
14 = "`add` returns false if the id was already there: the redelivery does not count twice."
19 = "Counting cannot tell two replies from the same reply twice: two chairs, no table."
28 = "Here it is by hand; in Spring Integration it is the `groupTimeout`."
```

```python name=aggregator.py
from dataclasses import dataclass, field


@dataclass
class Response:
    order: str
    item_id: str
    total: int
    body: str


@dataclass
class Group:
    total: int
    items: set = field(default_factory=set)
    bodies: list = field(default_factory=list)


groups = {}
by_set = False


def log(s):
    print(("set: " if by_set else "counter: ") + s)


def receive(r):
    g = groups.setdefault(r.order, Group(r.total))
    if by_set and r.item_id in g.items:
        log(f"duplicate {r.item_id} ignored")
        return
    g.items.add(r.item_id)
    g.bodies.append(r.body)
    n = len(g.items) if by_set else len(g.bodies)
    if n == g.total:
        log(f"{r.order} COMPLETE -> [{', '.join(g.bodies)}]")
        del groups[r.order]


# group timeout expired: release the partial
def expire_groups():
    for order, g in groups.items():
        log(f"{order} PARTIAL on timeout ({len(g.bodies)} of "
            f"{g.total}) -> [{', '.join(g.bodies)}]")
    groups.clear()


# P2 = Chair + Table. The Table is still in the warehouse;
# the broker delivers the Chair twice.
chair = Response("P2", "P2-1", 2, "warehouse:Chair")
for mode in (False, True):
    by_set = mode
    receive(chair)
    receive(chair)
    expire_groups()
```

```output
counter: P2 COMPLETE -> [warehouse:Chair, warehouse:Chair]
set: duplicate P2-1 ignored
set: P2 PARTIAL on timeout (1 of 2) -> [warehouse:Chair]
```

```notes
19 = "This map only groups what this process receives. In Kafka, a key always goes to the same partition, read by one consumer of the group."
29 = "`in` finds a repeated id, so it doesn't count twice."
34 = "Counting can't tell two responses apart from the same response twice: two chairs, no table."
41 = "By hand here: on expiry, release the partial."
```

```typescript name=aggregator.ts
type Reply = { order: string; itemId: string;
  total: number; body: string };
type Group = { items: Set<string>; bodies: string[]; total: number };

const groups = new Map<string, Group>();
let bySet = false;

function receive(r: Reply) {
  const g = groups.get(r.order)
    ?? { items: new Set<string>(), bodies: [], total: r.total };
  groups.set(r.order, g);
  if (bySet && g.items.has(r.itemId)) {
    log(`duplicate ${r.itemId} ignored`);
    return;
  }
  g.items.add(r.itemId);
  g.bodies.push(r.body);
  const n = bySet ? g.items.size : g.bodies.length;
  if (n === g.total) {
    log(`${r.order} COMPLETE -> [${g.bodies.join(", ")}]`);
    groups.delete(r.order);
  }
}

// group timeout expired: release the partial
function expireGroups() {
  for (const [order, g] of groups)
    log(`${order} PARTIAL on timeout (${g.bodies.length} of `
      + `${g.total}) -> [${g.bodies.join(", ")}]`);
  groups.clear();
}

function log(s: string) {
  console.log((bySet ? "set: " : "counter: ") + s);
}

// P2 = Chair + Table. The Table is still in the warehouse;
// the broker delivers the Chair twice.
const chair = { order: "P2", itemId: "P2-1", total: 2,
  body: "warehouse:Chair" };
for (const mode of [false, true]) {
  bySet = mode;
  receive(chair);
  receive(chair);
  expireGroups();
}
```

```output
counter: P2 COMPLETE -> [warehouse:Chair, warehouse:Chair]
set: duplicate P2-1 ignored
set: P2 PARTIAL on timeout (1 of 2) -> [warehouse:Chair]
```

```notes
5 = "This map only groups what this process receives. In Kafka, a key always goes to the same partition, read by one consumer of the group."
12 = "`has` finds a repeated id, so it doesn't count twice."
18 = "Counting can't tell two responses apart from the same response twice: two chairs, no table."
26 = "By hand here: on expiry, release the partial."
```

```go name=aggregator.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

type response struct {
	order, itemID string
	total         int
	body          string
}

type group struct {
	seen   map[string]bool
	bodies []string
	total  int
}

type aggregator struct {
	bySet  bool
	groups map[string]*group
}

func (a *aggregator) log(s string) {
	prefix := "counter: "
	if a.bySet {
		prefix = "set: "
	}
	fmt.Println(prefix + s)
}

func (a *aggregator) receive(r response) {
	g := a.groups[r.order]
	if g == nil {
		g = &group{seen: map[string]bool{}, total: r.total}
		a.groups[r.order] = g
	}
	if a.bySet && g.seen[r.itemID] {
		a.log("duplicate " + r.itemID + " ignored")
		return
	}
	g.seen[r.itemID] = true
	g.bodies = append(g.bodies, r.body)
	n := len(g.bodies)
	if n == g.total {
		a.log(fmt.Sprintf("%s COMPLETE -> %v", r.order, g.bodies))
		delete(a.groups, r.order)
	}
}

// group timeout expired: release the partial
func (a *aggregator) expire() {
	for _, id := range slices.Sorted(maps.Keys(a.groups)) {
		g := a.groups[id]
		a.log(fmt.Sprintf("%s PARTIAL on timeout (%d of %d) -> %v",
			id, len(g.bodies), g.total, g.bodies))
		delete(a.groups, id)
	}
}

func main() {
	// P2 = Chair + Table. The Table is still in the warehouse;
	// the broker delivers the Chair twice.
	chair := response{"P2", "P2-1", 2, "warehouse:Chair"}
	for _, bySet := range []bool{false, true} {
		a := &aggregator{bySet, map[string]*group{}}
		a.receive(chair)
		a.receive(chair)
		a.expire()
	}
}
```

```output
counter: P2 COMPLETE -> [warehouse:Chair warehouse:Chair]
set: duplicate P2-1 ignored
set: P2 PARTIAL on timeout (1 of 2) -> [warehouse:Chair]
```

```notes
35 = "This map only groups what this process receives. In Kafka, a key always goes to the same partition, read by one consumer of the group."
40 = "`seen` remembers the ids: the redelivery doesn't count twice."
45 = "Without the check above, the same response twice counts as two: two chairs, no table."
54 = "By hand here: on expiry, release the partial."
```

```csharp name=aggregator.cs
var groups = new Dictionary<string, Group>();
var bySet = false;

// P2 = Chair + Table. The Table is still in the warehouse;
// the broker delivers the Chair twice.
var chair = new Response("P2", "P2-1", 2, "warehouse:Chair");
foreach (var mode in new[] { false, true })
{
    bySet = mode;
    Receive(chair);
    Receive(chair);
    ExpireGroups();
}

void Receive(Response r)
{
    if (!groups.TryGetValue(r.Order, out var g))
    {
        groups[r.Order] = g = new Group { Total = r.Total };
    }
    if (bySet && !g.Items.Add(r.ItemId))
    {
        Log($"duplicate {r.ItemId} ignored");
        return;
    }
    g.Bodies.Add(r.Body);
    var n = bySet ? g.Items.Count : g.Bodies.Count;
    if (n == g.Total)
    {
        Log($"{r.Order} COMPLETE -> {List(g)}");
        groups.Remove(r.Order);
    }
}

// group timeout expired: release the partial
void ExpireGroups()
{
    foreach (var (p, g) in groups)
    {
        Log($"{p} PARTIAL on timeout "
            + $"({g.Bodies.Count} of {g.Total}) -> {List(g)}");
    }
    groups.Clear();
}

static string List(Group g) => $"[{string.Join(", ", g.Bodies)}]";

void Log(string s) =>
    Console.WriteLine((bySet ? "set: " : "counter: ") + s);

record Response(string Order, string ItemId, int Total, string Body);

class Group
{
    public HashSet<string> Items { get; } = [];
    public List<string> Bodies { get; } = [];
    public required int Total { get; init; }
}
```

```output
counter: P2 COMPLETE -> [warehouse:Chair, warehouse:Chair]
set: duplicate P2-1 ignored
set: P2 PARTIAL on timeout (1 of 2) -> [warehouse:Chair]
```

```notes
1 = "The map only sees this process."
21 = "`Add` is false for a repeated id."
27 = "A count accepts two chairs."
36 = "Here the deadline is called by hand; in a real service a timer calls it."
```

```ruby name=aggregator.rb
Reply = Data.define(:order, :item_id, :total, :body)
Group = Data.define(:total, :ids, :bodies)

class Aggregator
  def initialize(by_set:)
    @by_set = by_set
    @groups = {}
  end

  def receive(reply)
    group = group_for(reply)
    fresh = group.ids.add?(reply.item_id)
    again = @by_set && !fresh
    return log("duplicate #{reply.item_id} ignored") if again

    group.bodies << reply.body
    complete(reply.order, group)
  end

  # group timeout expired: release the partial
  def expire_groups
    @groups.each do |order, group|
      log "#{order} PARTIAL on timeout (#{group.bodies.size} " \
          "of #{group.total}) -> [#{group.bodies.join(", ")}]"
    end
    @groups.clear
  end

  private

  def group_for(reply)
    @groups[reply.order] ||=
      Group.new(total: reply.total, ids: Set[], bodies: [])
  end

  def complete(order, group)
    n = @by_set ? group.ids.size : group.bodies.size
    return unless n == group.total

    log "#{order} COMPLETE -> [#{group.bodies.join(", ")}]"
    @groups.delete(order)
  end

  def log(text)
    puts "#{@by_set ? "set" : "counter"}: #{text}"
  end
end

# P2 = Chair + Table. The Table is still in the warehouse;
# the broker delivers the Chair twice.
chair = Reply.new("P2", "P2-1", 2, "warehouse:Chair")
[false, true].each do |mode|
  aggregator = Aggregator.new(by_set: mode)
  aggregator.receive(chair)
  aggregator.receive(chair)
  aggregator.expire_groups
end
```

```output
counter: P2 COMPLETE -> [warehouse:Chair, warehouse:Chair]
set: duplicate P2-1 ignored
set: P2 PARTIAL on timeout (1 of 2) -> [warehouse:Chair]
```

```notes
12 = "`add?` returns `nil` for a repeated id."
37 = "Counting misses repeats: two chairs, no table."
21 = "By hand here: on expiry, release the partial."
```

## incidente-replicas.log

{{quiz:c2-incident-1}}

# Translating at the boundary

- The translator converts one system's format into the other's; the enricher completes the message from another source; the wire tap copies to audit without touching the flow.
- Pairwise, N systems need up to N × (N − 1) translators; with a canonical model, N.
- The canonical model risks becoming the whole company's model: I keep it small, versioned, owned by the domain, with an anti-corruption layer on the legacy.
- With the legacy behind an adapter and a translator, swapping the ERP changes only those two pieces.

## ideia.md

```md
# Translating at the boundary
Five offices: one interpreter per pair of languages (10) or everything in English (5 translators). The 6th country costs 5 more, or 1 more.
- **Translator**: converts one system's format into the other's.
- **Enricher**: completes the message by querying another source.
- **Canonical model**: one common format; each system translates only to and from it.
- **Anti-corruption layer**: the translator at the boundary with the legacy.
- **Wire tap**: copies each message to audit, without touching the flow.
```

```notes
5 = "The risk: becoming the company's single model, which every team must approve to change."
6 = "It's the DDD (Domain-Driven Design) translator: it stops the legacy's crooked model leaking into your domain."
```

```panel
kind = "bars"
title = "Translators needed"
caption = "Directional count, like the page: up to N × (N − 1)."
items = [
  { label = "pairwise, N=5", value = 20.0, color = "erro" },
  { label = "canonical, N=5", value = 5.0, color = "ok" },
  { label = "pairwise, N=6", value = 30.0, color = "erro" },
  { label = "canonical, N=6", value = 6.0, color = "ok" },
]
```

## Boundary.java

```java
import java.math.BigDecimal;
import java.util.*;

public class Boundary {
    // the canonical event, which the services know
    record InvoiceIssued(String number,
        String customerId, BigDecimal amount,
        String city) {}

    static Map<String, String> registrations = Map.of(
        "C-42", "Recife", "C-7", "Natal");
    static List<String> audit =
        new ArrayList<>();

    // translator: ERP format -> canonical
    static InvoiceIssued translate(String l) {
        String[] c = l.split(";");
        var amount = new BigDecimal(
            c[2].replace(',', '.'));
        return new InvoiceIssued(
            c[0], c[1], amount, null);
    }

    // enricher: completes with another source
    static InvoiceIssued enrich(
            InvoiceIssued n) {
        String city = registrations.get(n.customerId());
        if (city == null) return null;
        return new InvoiceIssued(n.number(),
            n.customerId(), n.amount(), city);
    }

    public static void main(String[] a) {
        // adapter: the file the ERP left behind
        String file = """
            NF-881;C-42;150,00
            NF-882;C-7;89,90
            NF-883;C-99;42,00
            """;
        // splitter: one message per line
        for (var line : file.lines().toList()) {
            audit.add(line); // wire tap
            var n = enrich(translate(line));
            System.out.println(n == null
                ? "invalid: " + line
                : n.number() + " " + n.amount()
                    + " " + n.city());
        }
        System.out.println("audit: "
            + audit.size() + " messages");
    }
}
```

```output
NF-881 150.00 Recife
NF-882 89.90 Natal
invalid: NF-883;C-99;42,00
audit: 3 messages
```

```notes
19 = "Money never in double: `BigDecimal` keeps 89.90 exact."
27 = "The ERP line only carries the customer id; the enricher looks up the city in the customer registrations."
42 = "A copy of each message for audit: the main flow doesn't change."
```

```kotlin name=boundary.kt
import java.math.BigDecimal

// the canonical event, which the services know
data class InvoiceIssued(val number: String,
    val customerId: String, val amount: BigDecimal,
    val city: String? = null)

val registrations = mapOf("C-42" to "Recife", "C-7" to "Natal")
val audit = mutableListOf<String>()

// translator: ERP format -> canonical
fun translate(line: String): InvoiceIssued {
    val (number, customer, raw) = line.split(";")
    val amount = BigDecimal(raw.replace(',', '.'))
    return InvoiceIssued(number, customer, amount)
}

// enricher: completes with another source
fun enrich(n: InvoiceIssued): InvoiceIssued? =
    registrations[n.customerId]?.let { n.copy(city = it) }

fun main() {
    // adapter: the file the ERP left behind
    val file = """
        NF-881;C-42;150,00
        NF-882;C-7;89,90
        NF-883;C-99;42,00
    """.trimIndent()
    // splitter: one message per line
    for (line in file.lines()) {
        audit += line // wire tap
        val n = enrich(translate(line))
        println(if (n == null) "invalid: $line"
            else "${n.number} ${n.amount} ${n.city}")
    }
    println("audit: ${audit.size} messages")
}
```

```output
NF-881 150.00 Recife
NF-882 89.90 Natal
invalid: NF-883;C-99;42,00
audit: 3 messages
```

```notes
14 = "Money is never a double: `BigDecimal` keeps 89.90 exact."
20 = "The ERP line only brings the customer id; the enricher fetches the city from the registry."
31 = "A copy of every message for auditing: the main flow does not change."
```

```python name=boundary.py
from dataclasses import dataclass, replace
from decimal import Decimal


# the canonical event, which the services know
@dataclass(frozen=True)
class InvoiceIssued:
    number: str
    customer_id: str
    amount: Decimal
    city: str | None = None


registrations = {"C-42": "Recife", "C-7": "Natal"}
audit = []


# translator: ERP format -> canonical
def translate(line):
    number, customer_id, amount = line.split(";")
    return InvoiceIssued(number, customer_id,
                         Decimal(amount.replace(",", ".")))


# enricher: completes with another source
def enrich(invoice):
    city = registrations.get(invoice.customer_id)
    return None if city is None else replace(invoice, city=city)


# adapter: the file the ERP left behind
file = """NF-881;C-42;150,00
NF-882;C-7;89,90
NF-883;C-99;42,00
"""
# splitter: one message per line
for line in file.splitlines():
    audit.append(line)  # wire tap
    n = enrich(translate(line))
    print(f"invalid: {line}" if n is None
          else f"{n.number} {n.amount} {n.city}")
print(f"audit: {len(audit)} messages")
```

```output
NF-881 150.00 Recife
NF-882 89.90 Natal
invalid: NF-883;C-99;42,00
audit: 3 messages
```

```notes
22 = "Money never in float: `Decimal` keeps 89.90 exact."
27 = "The ERP sends only the id; the city comes from the registrations."
38 = "A copy of each message for audit: the main flow doesn't change."
```

```typescript name=boundary.ts
// the canonical event, which the services know
type InvoiceIssued = { number: string; customerId: string;
  cents: number; city: string | null };

const registrations = new Map([["C-42", "Recife"], ["C-7", "Natal"]]);
const audit: string[] = [];

// translator: ERP format -> canonical
function translate(line: string): InvoiceIssued {
  const [number, customerId, amount] =
    line.split(";") as [string, string, string];
  const [reais, rest] = amount.split(",") as [string, string];
  const cents = Number(reais) * 100 + Number(rest);
  return { number, customerId, cents, city: null };
}

// enricher: completes with another source
function enrich(n: InvoiceIssued): InvoiceIssued | null {
  const city = registrations.get(n.customerId);
  return city ? { ...n, city } : null;
}

// adapter: the file the ERP left behind
const file = `NF-881;C-42;150,00
NF-882;C-7;89,90
NF-883;C-99;42,00`;
// splitter: one message per line
for (const line of file.split("\n")) {
  audit.push(line); // wire tap
  const n = enrich(translate(line));
  console.log(n === null
    ? `invalid: ${line}`
    : `${n.number} ${(n.cents / 100).toFixed(2)} ${n.city}`);
}
console.log(`audit: ${audit.length} messages`);
```

```output
NF-881 150.00 Recife
NF-882 89.90 Natal
invalid: NF-883;C-99;42,00
audit: 3 messages
```

```notes
13 = "Money never in floating point: whole cents keep 89.90 exact."
19 = "The ERP sends only the id; the city comes from the registrations."
29 = "A copy of each message for audit: the main flow doesn't change."
```

```go name=boundary.go
package main

import (
	"fmt"
	"strconv"
	"strings"
)

// the canonical event, which the services know
type invoiceIssued struct {
	number, customerID string
	cents              int64
	city               string
}

var registrations = map[string]string{"C-42": "Recife", "C-7": "Natal"}

// translator: ERP format -> canonical
func translate(line string) (invoiceIssued, error) {
	f := strings.Split(line, ";")
	cents, err := strconv.ParseInt(
		strings.Replace(f[2], ",", "", 1), 10, 64)
	return invoiceIssued{number: f[0], customerID: f[1], cents: cents}, err
}

// enricher: completes with another source
func enrich(n invoiceIssued) (invoiceIssued, bool) {
	city, ok := registrations[n.customerID]
	n.city = city
	return n, ok
}

func main() {
	// adapter: the file the ERP left behind (always 2 decimals)
	file := `NF-881;C-42;150,00
NF-882;C-7;89,90
NF-883;C-99;42,00`
	var audit []string
	// splitter: one message per line
	for _, line := range strings.Split(file, "\n") {
		audit = append(audit, line) // wire tap
		n, err := translate(line)
		n, ok := enrich(n)
		if err != nil || !ok {
			fmt.Println("invalid:", line)
			continue
		}
		fmt.Printf("%s %d.%02d %s\n",
			n.number, n.cents/100, n.cents%100, n.city)
	}
	fmt.Println("audit:", len(audit), "messages")
}
```

```output
NF-881 150.00 Recife
NF-882 89.90 Natal
invalid: NF-883;C-99;42,00
audit: 3 messages
```

```notes
12 = "Money never in floating point: whole cents keep 89.90 exact."
28 = "The ERP line only carries the customer id; the enricher looks up the city in the customer registrations."
41 = "A copy of each message for audit: the main flow doesn't change."
```

```csharp name=boundary.cs
using System.Globalization;

var registrations = new Dictionary<string, string>
{
    ["C-42"] = "Recife",
    ["C-7"] = "Natal",
};
List<string> audit = [];
var brazil = CultureInfo.GetCultureInfo("pt-BR");

// adapter: the file the ERP left behind
var file = """
    NF-881;C-42;150,00
    NF-882;C-7;89,90
    NF-883;C-99;42,00
    """;
// splitter: one message per line
foreach (var line in file.Split('\n'))
{
    audit.Add(line); // wire tap
    var n = Enrich(Translate(line));
    Console.WriteLine(n is null
        ? $"invalid: {line}"
        : string.Create(CultureInfo.InvariantCulture,
            $"{n.Number} {n.Amount} {n.City}"));
}
Console.WriteLine($"audit: {audit.Count} messages");

// translator: ERP format -> canonical
InvoiceIssued Translate(string l)
{
    var c = l.Split(';');
    return new(c[0], c[1], decimal.Parse(c[2], brazil), null);
}

// enricher: completes with another source
InvoiceIssued? Enrich(InvoiceIssued n) =>
    registrations.TryGetValue(n.CustomerId, out var city)
        ? n with { City = city }
        : null;

// the canonical event, which the services know
record InvoiceIssued(string Number,
    string CustomerId, decimal Amount, string? City);
```

```output
NF-881 150.00 Recife
NF-882 89.90 Natal
invalid: NF-883;C-99;42,00
audit: 3 messages
```

```notes
20 = "A copy of each message for audit: the main flow doesn't change."
33 = "Money never in double: `decimal` keeps 89.90 exact."
38 = "The ERP line only carries the customer id; the enricher looks up the city in the customer registrations."
```

```ruby name=boundary.rb
require "bigdecimal"

# the canonical event, which the services know
InvoiceIssued = Data.define(:number, :customer_id, :amount, :city)

class Boundary
  REGISTRATIONS = { "C-42" => "Recife", "C-7" => "Natal" }.freeze

  # translator: ERP format -> canonical
  def translate(line)
    number, customer_id, text = line.split(";")
    amount = BigDecimal(text.tr(",", "."))
    InvoiceIssued.new(number:, customer_id:, amount:, city: nil)
  end

  # enricher: completes with another source
  def enrich(invoice)
    city = REGISTRATIONS[invoice.customer_id]
    city && invoice.with(city:)
  end
end

# adapter: the file the ERP left behind
file = <<~CSV
  NF-881;C-42;150,00
  NF-882;C-7;89,90
  NF-883;C-99;42,00
CSV
boundary = Boundary.new
audit = []
# splitter: one message per line
file.each_line(chomp: true) do |line|
  audit << line # wire tap
  n = boundary.enrich(boundary.translate(line))
  puts(if n
         "#{n.number} #{format("%.2f", n.amount)} #{n.city}"
       else
         "invalid: #{line}"
       end)
end
puts "audit: #{audit.size} messages"
```

```output
NF-881 150.00 Recife
NF-882 89.90 Natal
invalid: NF-883;C-99;42,00
audit: 3 messages
```

```notes
12 = "Money never in Float: `BigDecimal` keeps 89.90 exact."
18 = "The ERP sends only the id; the city comes from the registrations."
33 = "A copy of each message for audit: the main flow doesn't change."
```

```panel
kind = "table"
track = "java"
title = "Where the flow runs"
header = ["Option", "Strength", "Caution"]
rows = [
  ["Spring Integration", "natural in Spring Boot", "the aggregator needs a shared store"],
  ["Apache Camel", "largest catalog of components", "one more abstraction for the team"],
  ["`@KafkaListener` directly", "no framework", "you reimplement correlation, timeout and deduplication"],
  ["ESB (Enterprise Service Bus)", "ready-made connectors, central team", "the team becomes a bottleneck and hides business rules"],
]
```

# Going deeper: a synchronous response over a queue

- Request-reply over messaging uses two headers, reply address and correlation; the requester keeps a pending future and gives up at the timeout.
- In RabbitMQ, direct reply-to returns to the right instance; in Kafka, the consumer group spreads the responses, so you need a group id, topic or partition per instance.
- A timeout doesn't undo the remote work: idempotency key, the result recorded on the other side, and a late response that updates the state.
- A large payload goes by claim check: the object in storage, the message carrying only the reference.

## ideia.md

```md
# Synchronous response over a queue
Your REST (Representational State Transfer) API (Application Programming Interface) responds right away, but the legacy credit system only accepts requests on a queue.
- The request carries two headers: **reply address** (replyTo) and **correlation**.
- Whoever replies copies the correlation and publishes to the address.
- The requester keeps a **pending future** per correlation: it completes the right one or gives up at the timeout.
- In Spring: `RabbitTemplate.sendAndReceive` and `ReplyingKafkaTemplate`, both with a 5 s default timeout. The Rabbit one returns null.
```

```panel
kind = "flow"
title = "Round trip"
steps = [
  "API",
  "credit queue",
  "credit",
  "reply queue",
  "API",
]
```

## RequestReply.java

```java
import java.util.*;
import java.util.concurrent.*;

public class RequestReply {
    static Map<String, CompletableFuture<String>>
        pending = new ConcurrentHashMap<>();
    static int now; // logical clock, in s

    // the request goes out with replyTo and correlationId
    static void request(String corr) {
        var f = new CompletableFuture<String>();
        f.whenComplete((r, e) -> log(corr
            + (e == null ? " " + r + ": client ok"
                         : ": client gets error")));
        pending.put(corr, f);
    }

    // arrives on the reply queue, with the correlation
    static void respond(String corr, String r) {
        var f = pending.remove(corr);
        if (f != null) f.complete(r);
        else log(corr + " " + r
            + " arrived late: discarded");
    }

    static void expire(String corr) {
        var f = pending.remove(corr);
        if (f != null) f.completeExceptionally(
            new TimeoutException());
    }

    public static void main(String[] a) {
        request("C-1");
        request("C-2");
        now = 2; respond("C-1", "APPROVED");
        now = 5; expire("C-2"); // 5 s deadline
        now = 7; respond("C-2", "APPROVED");
        log("but C-2's credit was approved");
    }

    static void log(String s) {
        System.out.println("[" + now + " s] " + s);
    }
}
```

```output
[2 s] C-1 APPROVED: client ok
[5 s] C-2: client gets error
[7 s] C-2 APPROVED arrived late: discarded
[7 s] but C-2's credit was approved
```

```notes
20 = "`null` = nobody is waiting for this correlation anymore."
36 = "The error to the client doesn't cancel anything in the credit system."
37 = "The late response still counts: record it in the order's state. With an idempotency key, whoever retries gets the decision already made."
```

```kotlin name=request_reply.kt
import java.util.concurrent.CompletableFuture
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.TimeoutException

val pending =
    ConcurrentHashMap<String, CompletableFuture<String>>()
var now = 0 // logical clock, in s

// the request goes out with replyTo and correlationId
fun request(corr: String) {
    val f = CompletableFuture<String>()
    f.whenComplete { r, e ->
        log(corr + if (e == null) " $r: client ok"
            else ": client gets error")
    }
    pending[corr] = f
}

// arrives on the reply queue, with the correlation
fun respond(corr: String, r: String) {
    val f = pending.remove(corr)
    if (f != null) f.complete(r)
    else log("$corr $r arrived late: discarded")
}

fun expire(corr: String) {
    pending.remove(corr)
        ?.completeExceptionally(TimeoutException())
}

fun log(s: String) = println("[$now s] $s")

fun main() {
    request("C-1")
    request("C-2")
    now = 2; respond("C-1", "APPROVED")
    now = 5; expire("C-2") // 5 s deadline
    now = 7; respond("C-2", "APPROVED")
    log("but C-2's credit was approved")
}
```

```output
[2 s] C-1 APPROVED: client ok
[5 s] C-2: client gets error
[7 s] C-2 APPROVED arrived late: discarded
[7 s] but C-2's credit was approved
```

```notes
21 = "`null` = nobody is waiting for this correlation anymore."
37 = "The error sent to the client cancels nothing on the credit side."
38 = "The late reply still counts: save it in the order state. With an idempotency key, whoever retries gets the decision already made."
```

```python name=request_reply.py
from concurrent.futures import Future

pending = {}
now = 0  # logical clock, in s


def log(s):
    print(f"[{now} s] {s}")


# the request goes out with replyTo and correlationId
def request(corr):
    reply = Future()

    def finish(f):
        if f.exception() is None:
            log(f"{corr} {f.result()}: client ok")
        else:
            log(f"{corr}: client gets error")

    reply.add_done_callback(finish)
    pending[corr] = reply


# arrives on the reply queue, with the correlation
def respond(corr, r):
    f = pending.pop(corr, None)
    if f is not None:
        f.set_result(r)
    else:
        log(f"{corr} {r} arrived late: discarded")


def expire(corr):
    f = pending.pop(corr, None)
    if f is not None:
        f.set_exception(TimeoutError())


request("C-1")
request("C-2")
now = 2
respond("C-1", "APPROVED")
now = 5
expire("C-2")  # 5 s deadline
now = 7
respond("C-2", "APPROVED")
log("but C-2's credit was approved")
```

```output
[2 s] C-1 APPROVED: client ok
[5 s] C-2: client gets error
[7 s] C-2 APPROVED arrived late: discarded
[7 s] but C-2's credit was approved
```

```notes
27 = "`None` = nobody is waiting for this correlation anymore."
31 = "The late response still counts: record it in the order's state. With an idempotency key, whoever retries gets the decision already made."
37 = "The error to the client doesn't cancel anything in the credit system."
```

```typescript name=request-reply.ts
const pending = new Map<string, PromiseWithResolvers<string>>();
let now = 0; // logical clock, in s

// the request goes out with replyTo and correlationId
function request(corr: string): Promise<void> {
  const reply = Promise.withResolvers<string>();
  pending.set(corr, reply);
  return reply.promise.then(
    (r) => log(`${corr} ${r}: client ok`),
    () => log(`${corr}: client gets error`),
  );
}

function take(corr: string) {
  const reply = pending.get(corr);
  pending.delete(corr);
  return reply;
}

// arrives on the reply queue, with the correlation
function respond(corr: string, r: string) {
  const reply = take(corr);
  if (reply) reply.resolve(r);
  else log(`${corr} ${r} arrived late: discarded`);
}

function expire(corr: string) {
  take(corr)?.reject(new Error("timeout"));
}

function log(s: string) {
  console.log(`[${now} s] ${s}`);
}

const c1 = request("C-1");
const c2 = request("C-2");
now = 2; respond("C-1", "APPROVED");
await c1;
now = 5; expire("C-2"); // 5 s deadline
await c2;
now = 7; respond("C-2", "APPROVED");
log("but C-2's credit was approved");
```

```output
[2 s] C-1 APPROVED: client ok
[5 s] C-2: client gets error
[7 s] C-2 APPROVED arrived late: discarded
[7 s] but C-2's credit was approved
```

```notes
15 = "`undefined` = nobody is waiting for this correlation anymore."
39 = "The error to the client doesn't cancel anything in the credit system."
41 = "The late response still counts: record it in the order's state. With an idempotency key, whoever retries gets the decision already made."
```

```go name=request_reply.go
package main

import (
	"fmt"
	"sync"
)

var (
	mu      sync.Mutex
	pending = map[string]chan string{}
	now     int // logical clock, in s
)

// the request goes out with replyTo and correlationId
func request(corr string) <-chan string {
	ch := make(chan string, 1)
	mu.Lock()
	defer mu.Unlock()
	pending[corr] = ch
	return ch
}

// takes the entry out: only one side gets it
func take(corr string) (chan string, bool) {
	mu.Lock()
	defer mu.Unlock()
	ch, ok := pending[corr]
	delete(pending, corr)
	return ch, ok
}

// arrives on the reply queue, with the correlation
func respond(corr, reply string) {
	ch, ok := take(corr)
	if !ok {
		log(corr + " " + reply + " arrived late: discarded")
		return
	}
	ch <- reply
}

func expire(corr string) {
	if ch, ok := take(corr); ok {
		close(ch)
	}
}

// what the client waiting on the channel sees
func client(corr string, ch <-chan string) {
	if reply, ok := <-ch; ok {
		log(corr + " " + reply + ": client ok")
	} else {
		log(corr + ": client gets error")
	}
}

func log(s string) { fmt.Printf("[%d s] %s\n", now, s) }

func main() {
	c1 := request("C-1")
	c2 := request("C-2")
	now = 2
	respond("C-1", "APPROVED")
	client("C-1", c1)
	now = 5
	expire("C-2") // 5 s deadline
	client("C-2", c2)
	now = 7
	respond("C-2", "APPROVED")
	log("but C-2's credit was approved")
}
```

```output
[2 s] C-1 APPROVED: client ok
[5 s] C-2: client gets error
[7 s] C-2 APPROVED arrived late: discarded
[7 s] but C-2's credit was approved
```

```notes
35 = "`ok` false = nobody is waiting for this correlation anymore."
44 = "The error to the client doesn't cancel anything in the credit system."
69 = "The late response still counts: record it in the order's state. With an idempotency key, whoever retries gets the decision already made."
```

```csharp name=request_reply.cs
using System.Collections.Concurrent;

var pending = new ConcurrentDictionary<string, TaskCompletionSource<string>>();
var now = 0; // logical clock, in s

var c1 = Request("C-1");
var c2 = Request("C-2");
now = 2; Respond("C-1", "APPROVED"); await c1;
now = 5; Expire("C-2"); await c2; // 5 s deadline
now = 7; Respond("C-2", "APPROVED");
Log("but C-2's credit was approved");

// the request goes out with replyTo and correlationId
async Task Request(string corr)
{
    var reply = new TaskCompletionSource<string>();
    pending[corr] = reply;
    try
    {
        Log($"{corr} {await reply.Task}: client ok");
    }
    catch (TimeoutException)
    {
        Log($"{corr}: client gets error");
    }
}

// arrives on the reply queue, with the correlation
void Respond(string corr, string r)
{
    if (pending.TryRemove(corr, out var reply))
    {
        reply.SetResult(r);
    }
    else
    {
        Log($"{corr} {r} arrived late: discarded");
    }
}

void Expire(string corr)
{
    if (pending.TryRemove(corr, out var reply))
    {
        reply.SetException(new TimeoutException());
    }
}

void Log(string s) => Console.WriteLine($"[{now} s] {s}");
```

```output
[2 s] C-1 APPROVED: client ok
[5 s] C-2: client gets error
[7 s] C-2 APPROVED arrived late: discarded
[7 s] but C-2's credit was approved
```

```notes
31 = "`TryRemove` false = nobody is waiting for this correlation anymore."
37 = "The late response still counts: record it in the order's state. With an idempotency key, whoever retries gets the decision already made."
45 = "The error to the client doesn't cancel anything in the credit system."
```

```ruby name=request_reply.rb
class RequestReply
  attr_writer :now

  def initialize
    @pending = {}
    @now = 0 # logical clock, in s
  end

  # the request goes out with replyTo and correlationId
  def request(corr)
    replies = @pending[corr] = Thread::Queue.new
    Thread.new do
      result = replies.pop
      text = result ? " #{result}: client ok" : ": client gets error"
      log("#{corr}#{text}")
    end
  end

  # arrives on the reply queue, with the correlation
  def respond(corr, result)
    replies = @pending.delete(corr)
    return replies << result if replies

    log "#{corr} #{result} arrived late: discarded"
  end

  def expire(corr) = @pending.delete(corr)&.close

  def log(text) = puts("[#{@now} s] #{text}")
end

bus = RequestReply.new
c1 = bus.request("C-1")
c2 = bus.request("C-2")
bus.now = 2
bus.respond("C-1", "APPROVED")
c1.join
bus.now = 5 # 5 s deadline
bus.expire("C-2")
c2.join
bus.now = 7
bus.respond("C-2", "APPROVED")
bus.log("but C-2's credit was approved")
```

```output
[2 s] C-1 APPROVED: client ok
[5 s] C-2: client gets error
[7 s] C-2 APPROVED arrived late: discarded
[7 s] but C-2's credit was approved
```

```notes
21 = "`nil` = nobody is waiting for this correlation anymore."
24 = "The late response still counts: record it in the order's state. With an idempotency key, whoever retries gets the decision already made."
27 = "The error to the client doesn't cancel anything in the credit system."
```

```panel
kind = "text"
title = "Large message: claim check"
lines = [
  "Kafka limits a message to ~1 MB, on the broker (`message.max.bytes`) and on the producer (`max.request.size`). Raising both weighs on memory and replication.",
  "**Claim check**: the content goes to an object store, such as **S3** (Simple Storage Service), and the message carries only bucket, key, size and hash.",
]
```

## incidente-reply.log

{{quiz:c4-incident-1}}
