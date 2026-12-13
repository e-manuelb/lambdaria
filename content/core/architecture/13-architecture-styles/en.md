+++
title = "Architecture styles: layered to microservices"
npc = "Architect Dionísia Planta"
hello = [
  "A town can be a grid, a ring of villages or one big castle. None of them is the right one.",
  "Show me what the town must survive, and we will choose its shape together.",
]
after = "Every shape has a price. Choose the one whose price you can pay."

[techniques.pick-style-by-drivers]
name = "Pick the style by the drivers"
desc = "Start from the ranked characteristics and take the simplest style that covers them, never the most fashionable one."

[techniques.split-by-domain-first]
name = "Split by domain first"
desc = "Cut the system into modules by business area before cutting by technical layer, so a feature stays in one place."

[techniques.one-style-per-quantum]
name = "One style per quantum"
desc = "Parts with different drivers may use different styles; the style belongs to the part, not to the company."
+++

# Layered and modular monolith

- A style is a repeatable shape: which parts exist, who may call whom and how it deploys.
- Layered splits by technical role. Modular monolith splits by business area. Both ship as one unit.
- Layers are closed by default: a call goes to the next layer, never past it.

## idea.md

```md
# Layered and modular monolith
- A **style** fixes the parts, the allowed calls and the deployment.
- **Layered**: presentation, business rules, data access. A request crosses them in order.
- A **closed layer** accepts calls only from the layer above. This keeps a change in one layer from leaking into the others.
- Cheap and familiar, but one feature touches every layer, and some requests are **sinkholes**: they cross layers that do nothing.
- **Modular monolith**: split first by business area (orders, billing), each module with a public interface and its own tables.
- Both deploy as one unit. The modular one keeps more doors open for later.
```

```notes
3 = "Opening a layer on purpose, for a reason written down, is fine. Skipping it by habit is not."
```

```panel
kind = "table"
title = "Same unit, different cut"
header = ["Style", "Split by", "Deploy"]
rows = [
  ["Layered", "technical role", "one unit"],
  ["Modular monolith", "business area", "one unit"],
]
```

## trap-calls.txt

{{quiz:c1-trap-1}}

# Microkernel and service-based

- Microkernel is a small stable core plus plug-ins that add behavior.
- Service-based is a handful of large services, often over one shared database.
- The core-plug-in contract, or the service boundary, is what you must keep stable.

## idea.md

```md
# Microkernel and service-based
- **Microkernel**: a small core runs the common flow, **plug-ins** add the rest. Think of an editor and its extensions.
- Fits products where rules vary per customer or country and arrive over time.
- The risk is the **contract** between core and plug-ins: if it keeps changing, every plug-in breaks.
- **Service-based**: four to a dozen coarse services, each for a business area, usually over one shared database.
- It gives separate deploys and fault isolation without the cost of many tiny services.
- The shared schema is still one coupling point.
```

```panel
kind = "table"
title = "When each fits"
header = ["Style", "Fits when", "Watch out"]
rows = [
  ["Microkernel", "rules vary per customer", "an unstable plug-in contract"],
  ["Service-based", "a few teams, separate deploys wanted", "schema changes reach every service"],
]
```

## incident-plugins.txt

{{quiz:c2-incident-1}}

# Event-driven and space-based

- Event-driven parts publish facts and others react, so the sender does not wait or know who listens.
- Its cost: the whole flow is hard to see, and the data is eventually consistent. See Event-driven architecture and Guaranteed delivery.
- Space-based keeps hot data in memory next to the processing units, and writes to the database later, for extreme spikes.

## idea.md

```md
# Event-driven and space-based
- **Event-driven**: a part publishes an event, others react. The sender neither waits nor knows who listens.
- **Broker** topology: each part reacts on its own. **Mediator** topology: one part drives the sequence.
- Gains elasticity and loose coupling. Costs: a flow spread over many parts, ordering, duplicates and eventual consistency.
- **Space-based**: many identical **processing units**, each with the hot data in memory, kept in sync by a data grid.
- The database is updated behind the scenes, so it stops being the bottleneck for reads and writes.
- Fits spikes no database can absorb. Costs: complexity, and a window where a crash can lose recent writes.
```

```notes
5 = "A broker is not a mediator: the first has no conductor, the second has one."
```

```panel
kind = "flow"
title = "Space-based write path"
steps = ["unit updates memory", "grid copies to peers", "later: write to database"]
```

## incident-onsale.txt

{{quiz:c3-incident-1}}

# Microservices and choosing

- Microservices are many small services, each owning its data and deployed alone.
- They buy independent teams and scaling, and cost operations maturity and distributed data.
- Choose from the ranked drivers; take the simplest style that covers them.

## idea.md

```md
# Microservices and choosing
- **Microservices**: many small services, each with its own data, deployed alone, owned by one team.
- They buy independent releases and fine-grained scaling.
- They cost network calls, distributed data, observability and an ops team that can run them.
- To choose: rank the drivers (chapter 1 of Architecture characteristics), then pick the simplest style that covers them.
- A hazy domain and one or two teams usually point to a modular monolith, as in Monolith, SOA and microservices.
```

```panel
kind = "table"
title = "Seven styles at a glance"
header = ["Style", "Fits when", "Watch out"]
rows = [
  ["Layered", "small, simple, cheap", "sinkholes; feature spread over layers"],
  ["Modular monolith", "hazy domain, few teams", "module walls erode without checks"],
  ["Microkernel", "rules vary per customer", "unstable plug-in contract"],
  ["Service-based", "separate deploys, few teams", "shared schema"],
  ["Event-driven", "elastic, loosely coupled flows", "hard to trace; eventual consistency"],
  ["Space-based", "spikes a database cannot absorb", "complexity; recent writes at risk"],
  ["Microservices", "many teams, independent scaling", "ops cost; distributed data"],
]
```

## trap-services.txt

{{quiz:c4-trap-1}}

# Going deeper: mixing and moving styles

- A system can mix styles: the style belongs to each quantum, not to the company.
- Styles are not a ladder. A bigger style is not a better one.
- A style changes when the drivers change and the cost of staying exceeds the cost of moving.

## idea.md

```md
# Mixing and moving styles
- The checkout may need elasticity; the admin tool needs only simplicity. They can use **different styles** in one system.
- A style can sit **inside** another: a microkernel inside one service, a modular monolith behind an event stream.
- Styles are not a ladder to climb. "Bigger" is a different set of costs, not a better one.
- Move when the **drivers change** (traffic, team count, regulation) and staying costs more than moving.
- A mandate such as "everything becomes microservices" skips the ranking.
```

```panel
kind = "text"
title = "Questions before a move"
lines = [
  "Which driver changed, and how do we measure it?",
  "What does the current style cost us each month?",
  "What does the move cost, and can we do it one part at a time?",
]
```

## incident-mandate.txt

{{quiz:c5-incident-1}}

## further-reading.md

```md
# Further reading
- *Fundamentals of Software Architecture*, Mark Richards and Neal Ford: the chapters on architecture styles and on choosing one.
```
