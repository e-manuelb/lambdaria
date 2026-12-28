+++
title = "Strategic DDD: subdomains, contexts and maps"
npc = "Cartographer Cecília Divisa"
hello = [
  "A map that draws every field the same color is not a map. It is a wall.",
  "Tell me which land makes your fortune, which only feeds your people and which anyone can buy. Then we draw the borders.",
]
after = "Spend the best people where the fortune is, and put a translator at every border."

[techniques.classify-subdomains]
name = "Classify the subdomains"
desc = "Ask of each business area whether it sets the company apart (core), only supports it (supporting) or is solved the same way everywhere (generic), and spend effort in that order."

[techniques.logic-by-subdomain]
name = "Logic pattern by subdomain"
desc = "Choose how to write the rules from the subdomain: buy the generic, a script or active record for the supporting, a domain model for the core, event sourcing only when the history itself is needed."

[techniques.cut-by-language]
name = "Cut where the language changes"
desc = "Draw a bounded context around the place where a word keeps one meaning, and start a new one where the same word means something else."

[techniques.translate-at-the-border]
name = "Translate at the border"
desc = "Put an anti-corruption layer between your model and a foreign one, so foreign names and codes never enter your code."

[[further_reading]]
title = "Learning Domain-Driven Design"
author = "Vlad Khononov"
chapter = "the chapters on analyzing business domains, on bounded contexts and on implementing business logic"
+++

# Core, supporting and generic

- A company does many things. A subdomain is one area of its business, seen from the problem side.
- Core: what sets the company apart and wins customers. Supporting: needed, but no edge. Generic: solved the same way by everyone.
- The type tells how much effort each area deserves, and who should build it.

## idea.md

```md
# Core, supporting and generic
- Take a courier company. A **subdomain** is one area of what it does: planning routes, tracking parcels, onboarding couriers, sending notices, logging in.
- **Core** subdomain: the part that sets the company apart. It is hard to copy and it changes often, because the company keeps looking for a better way.
- **Supporting** subdomain: the business needs it, but it gives no edge. The rules are simple and the competitor does the same.
- **Generic** subdomain: a solved problem, the same everywhere. Login is an example.
- Ask three questions: does it make us different? how complex is it? how often does it change?
- The type is about the **business**, not the code. A subdomain can drift: a once-core feature becomes generic when the market catches up.
- Core goes to the best people, built in house. Supporting can be simple, or outsourced. Generic is bought or adopted.
```

```notes
6 = "A core area is both different and complex. Different but easy? Look again."
```

```panel
kind = "table"
title = "Subdomains of a courier company"
header = ["Subdomain", "Type", "How to get it"]
rows = [
  ["route planning", "core", "best team, built in house"],
  ["courier onboarding", "supporting", "simple form, any team"],
  ["login", "generic", "adopt a ready service"],
]
```

## trap-plan.txt

{{quiz:c1-trap-1}}

# Choosing how to write the rules

- Business logic should follow the subdomain, not the team's habit.
- Four patterns, from cheapest to most powerful.

## idea.md

```md
# Choosing how to write the rules
- **Transaction script**: one procedure per operation, from input to the database in a straight line.
- **Active record**: an object that wraps a row and knows how to save itself. It holds data plus light validation. Good for supporting areas that are mostly forms.
- **Domain model**: aggregates and value objects that hold the rules (see DDD: domain, aggregates and bounded contexts). It pays off where the rules are many and change often.
- **Event-sourced model**: the state is the sequence of events that happened. Use it only when the history itself is the need: audit, time travel.
- **Decision tree**: generic, buy. Supporting with simple rules, a script. Supporting with more structure, active record. Core, a domain model. Core that needs its full history, event-sourced.
```

```notes
3 = "Active record is a step between a script and a domain model, not a rival of it."
```

```panel
kind = "table"
title = "Pattern by subdomain"
header = ["Subdomain", "Pattern", "Why"]
rows = [
  ["generic", "buy or adopt", "no edge in building it"],
  ["supporting, simple", "transaction script", "few rules, straight code"],
  ["supporting, with structure", "active record", "rows with light rules"],
  ["core", "domain model", "rules are many and change"],
  ["core, history needed", "event-sourced model", "the past is the product"],
]
```

## PickPattern.java

```java
import java.util.*;

public class PickPattern {
    enum Kind { CORE, SUPPORTING, GENERIC }

    record Area(String name, Kind kind, boolean richRules,
                boolean needsHistory) {}

    // the decision tree: the subdomain type is asked first
    static String pick(Area area) {
        if (area.kind() == Kind.GENERIC) {
            return "buy or adopt";
        }
        if (area.kind() == Kind.SUPPORTING) {
            return area.richRules() ? "active record" : "transaction script";
        }
        // core: the full history decides between the last two
        return area.needsHistory() ? "event-sourced model" : "domain model";
    }

    public static void main(String[] args) {
        List<Area> areas = List.of(
            new Area("route planning", Kind.CORE, true, false),
            new Area("parcel custody", Kind.CORE, true, true),
            new Area("courier onboarding", Kind.SUPPORTING, false, false),
            new Area("delivery notices", Kind.SUPPORTING, true, false),
            new Area("login", Kind.GENERIC, true, false));
        for (Area area : areas) {
            System.out.printf("%-20s %-10s -> %s%n",
                area.name(), area.kind(), pick(area));
        }
    }
}
```

```output
route planning       CORE       -> domain model
parcel custody       CORE       -> event-sourced model
courier onboarding   SUPPORTING -> transaction script
delivery notices     SUPPORTING -> active record
login                GENERIC    -> buy or adopt
```

```notes
11 = "The first question is the type. The size of the rules comes after it."
17 = "Only a core area reaches this line. History is the second question, not the first."
```

```go name=pick_pattern.go
package main

import "fmt"

type Kind string

const (
	Core       Kind = "core"
	Supporting Kind = "supporting"
	Generic    Kind = "generic"
)

type Area struct {
	name         string
	kind         Kind
	richRules    bool
	needsHistory bool
}

// the decision tree: the subdomain type is asked first
func pick(a Area) string {
	switch a.kind {
	case Generic:
		return "buy or adopt"
	case Supporting:
		if a.richRules {
			return "active record"
		}
		return "transaction script"
	}
	// core: the full history decides between the last two
	if a.needsHistory {
		return "event-sourced model"
	}
	return "domain model"
}

func main() {
	areas := []Area{
		{"route planning", Core, true, false},
		{"parcel custody", Core, true, true},
		{"courier onboarding", Supporting, false, false},
		{"delivery notices", Supporting, true, false},
		{"login", Generic, true, false},
	}
	for _, a := range areas {
		fmt.Printf("%-22s %-10s -> %s\n", a.name, a.kind, pick(a))
	}
}
```

```output
route planning         core       -> domain model
parcel custody         core       -> event-sourced model
courier onboarding     supporting -> transaction script
delivery notices       supporting -> active record
login                  generic    -> buy or adopt
```

```notes
22 = "The type is the first question."
32 = "Only a core area gets here, and then history counts."
```

```python name=pick_pattern.py
from dataclasses import dataclass
from enum import Enum


class Kind(Enum):
    CORE = "core"
    SUPPORTING = "supporting"
    GENERIC = "generic"


@dataclass(frozen=True)
class Area:
    name: str
    kind: Kind
    rich_rules: bool
    needs_history: bool


# the decision tree: the subdomain type is asked first
def pick(area: Area) -> str:
    match area.kind:
        case Kind.GENERIC:
            return "buy or adopt"
        case Kind.SUPPORTING:
            return ("active record" if area.rich_rules
                    else "transaction script")
        case Kind.CORE:
            # core: the full history decides between the last two
            return ("event-sourced model" if area.needs_history
                    else "domain model")


areas = [
    Area("route planning", Kind.CORE, True, False),
    Area("parcel custody", Kind.CORE, True, True),
    Area("courier onboarding", Kind.SUPPORTING, False, False),
    Area("delivery notices", Kind.SUPPORTING, True, False),
    Area("login", Kind.GENERIC, True, False),
]
for area in areas:
    print(f"{area.name:<22} {area.kind.value:<10} -> {pick(area)}")
```

```output
route planning         core       -> domain model
parcel custody         core       -> event-sourced model
courier onboarding     supporting -> transaction script
delivery notices       supporting -> active record
login                  generic    -> buy or adopt
```

```notes
21 = "The type is the first question."
27 = "Only a core area gets here, and then history counts."
```

```typescript name=pick-pattern.ts
type Kind = "core" | "supporting" | "generic";

type Area = {
  name: string;
  kind: Kind;
  richRules: boolean;
  needsHistory: boolean;
};

// the decision tree: the subdomain type is asked first
function pick(area: Area): string {
  switch (area.kind) {
    case "generic":
      return "buy or adopt";
    case "supporting":
      return area.richRules ? "active record" : "transaction script";
    case "core":
      // core: the full history decides between the last two
      return area.needsHistory
        ? "event-sourced model"
        : "domain model";
  }
}

function area(name: string, kind: Kind, richRules: boolean, needsHistory = false): Area {
  return { name, kind, richRules, needsHistory };
}

const areas = [
  area("route planning", "core", true),
  area("parcel custody", "core", true, true),
  area("courier onboarding", "supporting", false),
  area("delivery notices", "supporting", true),
  area("login", "generic", true),
];
for (const a of areas) {
  console.log(`${a.name.padEnd(22)} ${a.kind.padEnd(10)} -> ${pick(a)}`);
}
```

```output
route planning         core       -> domain model
parcel custody         core       -> event-sourced model
courier onboarding     supporting -> transaction script
delivery notices       supporting -> active record
login                  generic    -> buy or adopt
```

```notes
12 = "The type is the first question."
17 = "Only a core area gets here, and then history counts."
```

```kotlin name=pick_pattern.kt
enum class Kind { CORE, SUPPORTING, GENERIC }

data class Area(
    val name: String,
    val kind: Kind,
    val richRules: Boolean,
    val needsHistory: Boolean,
)

// the decision tree: the subdomain type is asked first
fun pick(area: Area): String {
    if (area.kind == Kind.GENERIC) {
        return "buy or adopt"
    }
    if (area.kind == Kind.SUPPORTING) {
        return if (area.richRules) "active record" else "transaction script"
    }
    // core: the full history decides between the last two
    return if (area.needsHistory) "event-sourced model" else "domain model"
}

fun main() {
    val areas = listOf(
        Area("route planning", Kind.CORE, true, false),
        Area("parcel custody", Kind.CORE, true, true),
        Area("courier onboarding", Kind.SUPPORTING, false, false),
        Area("delivery notices", Kind.SUPPORTING, true, false),
        Area("login", Kind.GENERIC, true, false),
    )
    for (area in areas) {
        println("%-20s %-10s -> %s".format(area.name, area.kind, pick(area)))
    }
}
```

```output
route planning       CORE       -> domain model
parcel custody       CORE       -> event-sourced model
courier onboarding   SUPPORTING -> transaction script
delivery notices     SUPPORTING -> active record
login                GENERIC    -> buy or adopt
```

```notes
12 = "The first question is the type. The size of the rules comes after it."
19 = "Only a core area reaches this line. History is the second question, not the first."
```

## incident-pricing.txt

{{quiz:c2-incident-1}}

# Bounded contexts

- A bounded context is a boundary in the solution where one model and one language hold.
- A subdomain is part of the problem. A context is part of the answer. Aim for one context per subdomain, but they do not have to match.
- Find the boundary where a word changes meaning, not where a noun appears.

## idea.md

```md
# Bounded contexts
- In the courier company, **route** means two things. For dispatch it is the ordered stops of a van. For pricing it is a line in a tariff table.
- One class `Route` for both pleases nobody: every change by one team risks the other.
- A **bounded context** is the boundary inside which one model and one language are consistent. Dispatch has its `Route`. Pricing has its own.
- Subdomain is the **problem** side (what the business does). Context is the **solution** side (the model we build). The ideal is one context per subdomain.
- Signals of a border: the same word with another meaning, another group of experts, another rate of change.
- Do not make contexts as small as possible. A context split in two needs a translation between its own halves.
- The border is a design decision. Writing it down is the first step to guarding it.
```

```notes
2 = "Same word, different model: the border passes between them."
```

## SharedParcel.java

{{quiz:c3-trap-1}}

# Context map and its patterns

- A context map shows each context and the kind of relationship between them.
- The pattern describes how much power each side has and who adapts.

## idea.md

```md
# Context map and its patterns
- A **context map** draws the contexts and, on each line, the **kind of relationship**. Upstream supplies. Downstream depends and is affected by changes.
- **Customer-supplier**: the downstream team is a customer. The upstream team plans around its needs and they negotiate.
- **Conformist**: the downstream has no say and takes the upstream model as it is. Cheap now, and it ties your model to a foreign one.
- **Anti-corruption layer**: the downstream builds a translator, so the foreign model never enters its code.
- **Open host service**: the upstream offers one stable interface to many downstream teams, instead of one deal for each.
- **Published language**: the exchange format is documented and shared: a schema or a message contract that others can read.
```

```notes
5 = "The translator pays off when the foreign model is messy or changes against your will."
```

```panel
kind = "table"
title = "Who adapts"
header = ["Pattern", "Who adapts", "Use when"]
rows = [
  ["customer-supplier", "upstream plans for downstream", "both teams cooperate"],
  ["conformist", "downstream adopts the upstream model", "no power, and the model is fine"],
  ["anti-corruption layer", "downstream translates", "the foreign model is poor or unstable"],
  ["open host + published language", "upstream publishes one contract", "many consumers"],
]
```

## AntiCorruption.java

```java
import java.util.*;

public class AntiCorruption {
    // upstream model: a legacy carrier feed, exactly as it arrives
    record CarrierRow(String code, String grams) {}

    // our own model, in our own words
    enum Stage { PICKED_UP, IN_TRANSIT, DELIVERED }

    record Parcel(Stage stage, double kilos) {}

    // the anti-corruption layer: the only class that knows the feed
    static class CarrierTranslator {
        Parcel translate(CarrierRow row) {
            Stage stage = switch (row.code()) {
                case "07" -> Stage.PICKED_UP;
                case "12", "13" -> Stage.IN_TRANSIT;
                case "40" -> Stage.DELIVERED;
                default -> throw new IllegalArgumentException(
                    "unknown carrier code " + row.code());
            };
            return new Parcel(stage, Integer.parseInt(row.grams()) / 1000.0);
        }
    }

    public static void main(String[] args) {
        CarrierTranslator layer = new CarrierTranslator();
        List<CarrierRow> feed = List.of(
            new CarrierRow("07", "2300"),
            new CarrierRow("13", "850"),
            new CarrierRow("99", "400"),
            new CarrierRow("40", "2300"));
        for (CarrierRow row : feed) {
            try {
                System.out.println(layer.translate(row));
            } catch (IllegalArgumentException e) {
                System.out.println("rejected at the border: " + e.getMessage());
            }
        }
    }
}
```

```output
Parcel[stage=PICKED_UP, kilos=2.3]
Parcel[stage=IN_TRANSIT, kilos=0.85]
rejected at the border: unknown carrier code 99
Parcel[stage=DELIVERED, kilos=2.3]
```

```notes
12 = "This is the only class that knows the foreign codes."
19 = "An unknown code stops at the border instead of becoming a wrong status inside."
22 = "Units change here too: grams in, kilos out."
```

```go name=anti_corruption.go
package main

import (
	"fmt"
	"strconv"
)

// upstream model: a legacy carrier feed, exactly as it arrives
type CarrierRow struct {
	Code  string
	Grams string
}

// our own model, in our own words
type Stage string

const (
	PickedUp  Stage = "PICKED_UP"
	InTransit Stage = "IN_TRANSIT"
	Delivered Stage = "DELIVERED"
)

type Parcel struct {
	Stage Stage
	Kilos float64
}

// the anti-corruption layer: the only code that knows the feed
var stages = map[string]Stage{
	"07": PickedUp,
	"12": InTransit,
	"13": InTransit,
	"40": Delivered,
}

func translate(r CarrierRow) (Parcel, error) {
	stage, ok := stages[r.Code]
	if !ok {
		return Parcel{}, fmt.Errorf("unknown carrier code %s", r.Code)
	}
	grams, err := strconv.Atoi(r.Grams)
	if err != nil {
		return Parcel{}, err
	}
	return Parcel{stage, float64(grams) / 1000}, nil
}

func main() {
	feed := []CarrierRow{
		{"07", "2300"},
		{"13", "850"},
		{"99", "400"},
		{"40", "2300"},
	}
	for _, r := range feed {
		parcel, err := translate(r)
		if err != nil {
			fmt.Println("rejected at the border:", err)
			continue
		}
		fmt.Println(parcel.Stage, parcel.Kilos, "kg")
	}
}
```

```output
PICKED_UP 2.3 kg
IN_TRANSIT 0.85 kg
rejected at the border: unknown carrier code 99
DELIVERED 2.3 kg
```

```notes
29 = "This is the only place that knows the foreign codes."
38 = "An unknown code stops at the border instead of becoming a wrong status inside."
45 = "Units change here too: grams in, kilos out."
```

```python name=anti_corruption.py
from dataclasses import dataclass
from enum import Enum, auto


# upstream model: a legacy carrier feed, exactly as it arrives
@dataclass(frozen=True)
class CarrierRow:
    code: str
    grams: str


# our own model, in our own words
class Stage(Enum):
    PICKED_UP = auto()
    IN_TRANSIT = auto()
    DELIVERED = auto()


@dataclass(frozen=True)
class Parcel:
    stage: Stage
    kilos: float


# the anti-corruption layer: the only class that knows the feed
class CarrierTranslator:
    STAGES = {
        "07": Stage.PICKED_UP,
        "12": Stage.IN_TRANSIT,
        "13": Stage.IN_TRANSIT,
        "40": Stage.DELIVERED,
    }

    def translate(self, row: CarrierRow) -> Parcel:
        stage = self.STAGES.get(row.code)
        if stage is None:
            raise ValueError(f"unknown carrier code {row.code}")
        return Parcel(stage, int(row.grams) / 1000)


layer = CarrierTranslator()
feed = [
    CarrierRow("07", "2300"),
    CarrierRow("13", "850"),
    CarrierRow("99", "400"),
    CarrierRow("40", "2300"),
]
for row in feed:
    try:
        parcel = layer.translate(row)
        print(f"{parcel.stage.name} {parcel.kilos} kg")
    except ValueError as error:
        print(f"rejected at the border: {error}")
```

```output
PICKED_UP 2.3 kg
IN_TRANSIT 0.85 kg
rejected at the border: unknown carrier code 99
DELIVERED 2.3 kg
```

```notes
26 = "This is the only class that knows the foreign codes."
37 = "An unknown code stops at the border instead of becoming a wrong status inside."
38 = "Units change here too: grams in, kilos out."
```

```typescript name=anti-corruption.ts
// upstream model: a legacy carrier feed, exactly as it arrives
type CarrierRow = { code: string; grams: string };

// our own model, in our own words
type Stage = "PICKED_UP" | "IN_TRANSIT" | "DELIVERED";
type Parcel = { stage: Stage; kilos: number };

// the anti-corruption layer: the only code that knows the feed
const STAGES = new Map<string, Stage>([
  ["07", "PICKED_UP"],
  ["12", "IN_TRANSIT"],
  ["13", "IN_TRANSIT"],
  ["40", "DELIVERED"],
]);

function translate(row: CarrierRow): Parcel {
  const stage = STAGES.get(row.code);
  if (stage === undefined) {
    throw new Error(`unknown carrier code ${row.code}`);
  }
  return { stage, kilos: Number(row.grams) / 1000 };
}

const feed: CarrierRow[] = [
  { code: "07", grams: "2300" },
  { code: "13", grams: "850" },
  { code: "99", grams: "400" },
  { code: "40", grams: "2300" },
];
for (const row of feed) {
  try {
    const parcel = translate(row);
    console.log(`${parcel.stage} ${parcel.kilos} kg`);
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    console.log(`rejected at the border: ${error.message}`);
  }
}
```

```output
PICKED_UP 2.3 kg
IN_TRANSIT 0.85 kg
rejected at the border: unknown carrier code 99
DELIVERED 2.3 kg
```

```notes
9 = "Only this table and `translate` know the foreign codes."
19 = "An unknown code stops at the border instead of becoming a wrong status inside."
21 = "Units change here too: grams in, kilos out."
```

```kotlin name=anti_corruption.kt
// upstream model: a legacy carrier feed, exactly as it arrives
data class CarrierRow(val code: String, val grams: String)

// our own model, in our own words
enum class Stage { PICKED_UP, IN_TRANSIT, DELIVERED }

data class Parcel(val stage: Stage, val kilos: Double)

// the anti-corruption layer: the only class that knows the feed
class CarrierTranslator {
    fun translate(row: CarrierRow): Parcel {
        val stage = when (row.code) {
            "07" -> Stage.PICKED_UP
            "12", "13" -> Stage.IN_TRANSIT
            "40" -> Stage.DELIVERED
            else -> throw IllegalArgumentException(
                "unknown carrier code ${row.code}")
        }
        return Parcel(stage, row.grams.toInt() / 1000.0)
    }
}

fun main() {
    val layer = CarrierTranslator()
    val feed = listOf(
        CarrierRow("07", "2300"),
        CarrierRow("13", "850"),
        CarrierRow("99", "400"),
        CarrierRow("40", "2300"),
    )
    for (row in feed) {
        try {
            println(layer.translate(row))
        } catch (e: IllegalArgumentException) {
            println("rejected at the border: ${e.message}")
        }
    }
}
```

```output
Parcel(stage=PICKED_UP, kilos=2.3)
Parcel(stage=IN_TRANSIT, kilos=0.85)
rejected at the border: unknown carrier code 99
Parcel(stage=DELIVERED, kilos=2.3)
```

```notes
10 = "This is the only class that knows the foreign codes."
16 = "An unknown code stops at the border instead of becoming a wrong status inside."
19 = "Units change here too: grams in, kilos out."
```

## incident-vendor.txt

{{quiz:c4-incident-1}}

# Going deeper: from contexts to services

- A context is a boundary of the model. A service is a boundary of deployment. They are different decisions.
- Start with the context as a module. Make it a service only when a driver asks for it.
- Never split one context across two services, and never let a service reach into another's data.

## idea.md

```md
# From contexts to services
- A bounded context says where a model lives. A **service** says what is deployed and scaled alone.
- A context can first be a **module** of a monolith. The border is already there, and calls are cheap.
- Turn it into a service when a driver asks: different scaling, a team that wants its own release, a fault that must not spread.
- **Rule of thumb**: a service is never smaller than a context. Two services for one model need constant calls and shared data: a distributed monolith.
- One service may hold two small contexts that change together. It may not let one reach the other's tables.
- Integration between contexts follows the map: events, an open host API, or a translator at the border.
- Every service border adds latency, versions and failures. The context map tells where to cut, and the drivers tell when.
```

```notes
5 = "Cutting inside a context moves its internal calls onto the network."
```

```panel
kind = "flow"
title = "From a boundary to a deployment"
steps = ["subdomain", "bounded context", "module in a monolith", "service, if a driver asks"]
```

## incident-split.txt

{{quiz:c5-incident-1}}
