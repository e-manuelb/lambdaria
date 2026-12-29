+++
title = "Architecture diagrams: C4 and diagrams as code"
npc = "Cartographer Plínio Escala"
hello = [
  "A map that shows everything shows nothing. A good one picks its scale.",
  "Tell me who is looking at the map, and I will tell you how far to zoom.",
]
after = "Draw the level the reader needs, label every road, and keep the map in the repository."

[techniques.pick-the-level]
name = "Pick the level"
desc = "Choose the zoom level by who is asking, and never mix levels in one picture."

[techniques.name-and-label]
name = "Name it and label every arrow"
desc = "Give each box a responsibility and a type, and each arrow a verb, so the diagram says what flows."

[techniques.model-in-the-repo]
name = "Keep the model in the repository"
desc = "Write the diagram as text next to the code, render it in the build and review it like code."

[techniques.diagram-beside-the-adr]
name = "Diagram beside the ADR"
desc = "The diagram shows the structure now, the ADR says why, and each links to the other."

[techniques.trace-one-scenario]
name = "Trace one scenario"
desc = "Use a numbered view of one scenario when the question is about order, not about structure."

[[further_reading]]
title = "The C4 Model"
author = "Simon Brown"
+++

# Four zoom levels

- C4 draws one system at four zoom levels: context, containers, components and code.
- Each level has an audience. Pick the level that answers the question asked.
- A container is a piece that runs or holds data on its own, not a Docker container.

## idea.md

```md
# Four zoom levels
- **C4** draws software at four zoom levels. Each level opens one box of the level above.
- **System context**: your system is one box, among the people and the other systems around it. No technology. A non-technical reader should follow it.
- **Container**: the inside of the system. A **container** is anything that runs or keeps data on its own: a web app, an API, a database, a queue. It is not a Docker container, though one may run it.
- **Component**: the inside of one container, as groups of code, each with one responsibility.
- **Code**: the inside of one component, usually classes. Rarely drawn by hand.
- Draw the highest level that answers the question. A new teammate needs containers. A manager asking "who depends on us?" needs context.
- Do not mix levels in one picture. A database table does not belong in a context diagram.
- Example: for a library lending system, the context shows readers, librarians and a partner library. The container level shows the reader app, the loan API and the loan database.
```

```panel
kind = "table"
title = "The four levels"
header = ["Level", "Shows", "Reader"]
rows = [
  ["context", "the system, people, other systems", "anyone"],
  ["container", "apps, services, databases, queues", "the whole team"],
  ["component", "groups of code in one container", "its developers"],
  ["code", "classes inside one component", "rarely needed"],
]
```

## trap-level.txt

{{quiz:c1-trap-1}}

# Names and labels

- A box needs a name, a type and one line saying what it does.
- An arrow needs a label saying what flows, and at container level the technology.
- A title and a legend let the picture be read without its author.

## idea.md

```md
# Names and labels
- Name a component by its **responsibility**: "Loan rules", "Overdue notifier". "Manager", "Helper" and "Utils" say nothing.
- Each box carries three things: a **name**, a **type** ("service", "database") and one line of what it does.
- An arrow without a label hides what flows. Write the intent ("reads loans") and, at container level, the technology ("HTTPS", "SQL").
- Point every arrow the way the request goes, so a reader can follow it.
- A **title** names the level and the scope: "Containers of the loan system". A **legend** explains shapes, colors and line styles.
- If a picture needs more than a dozen boxes, split it. That number is a rule of thumb, not a law.
- The **code** level is optional. A class diagram drifts fast, so generate it from the code instead of drawing it.
```

```panel
kind = "table"
title = "Weak and strong"
header = ["Weak", "Strong"]
rows = [
  ["box: Manager", "box: Overdue notifier"],
  ["arrow with no text", "arrow: reads loans, SQL"],
  ["no title", "Containers of the loan system"],
]
```

## incident-arrows.txt

{{quiz:c2-incident-1}}

# Diagrams as code

- A diagram as code is text in the repository, and a tool draws it.
- It is reviewed and versioned like source.
- One model feeds many views.

## idea.md

```md
# Diagrams as code
- A **diagram as code** is a text file that a tool turns into a picture. Mermaid, PlantUML and the Structurizr DSL are common choices.
- It lives next to the code, so a pull request shows the change as a text diff.
- A picture pasted from a slide has no diff and goes stale unnoticed.
- A **model** lists elements and relationships once. Views, such as context and containers, are drawn from that one model.
- A script can check the model: in the example, an unknown element or a missing label stops the build.
- Render in the build, so the published picture is always the one in the repository.
- The cost: you control the layout less, and the team learns a syntax.
```

```panel
kind = "flow"
title = "From text to picture"
steps = ["edit the model", "pull request review", "build checks and renders", "published diagram"]
```

## DiagramAsCode.java

```java
import java.util.*;

public class DiagramAsCode {
    record Element(String id, String name, String kind) {}
    record Link(String from, String to, String label) {}

    // one model, rendered as Mermaid text; a bad link stops the build
    static String render(List<Element> elements, List<Link> links) {
        Set<String> ids = new HashSet<>();
        StringBuilder out = new StringBuilder("flowchart LR\n");
        for (Element e : elements) {
            ids.add(e.id());
            out.append("  " + e.id() + "[\"" + e.name() + " (" + e.kind() + ")\"]\n");
        }
        for (Link l : links) {
            if (!ids.contains(l.from()) || !ids.contains(l.to()))
                throw new IllegalStateException("unknown element in " + l.from() + " -> " + l.to());
            if (l.label().isBlank())
                throw new IllegalStateException("no label on " + l.from() + " -> " + l.to());
            out.append("  " + l.from() + " -->|" + l.label() + "| " + l.to() + "\n");
        }
        return out.toString();
    }

    public static void main(String[] args) {
        List<Element> elements = List.of(
            new Element("app", "Reader app", "web app"),
            new Element("api", "Loan API", "service"),
            new Element("db", "Loan database", "database"));
        List<Link> good = List.of(
            new Link("app", "api", "asks for loans, HTTPS"),
            new Link("api", "db", "reads and writes loans, SQL"));
        System.out.print(render(elements, good));
        List<Link> bad = List.of(new Link("app", "api", " "));
        try {
            render(elements, bad);
        } catch (IllegalStateException e) {
            System.out.println("build stopped: " + e.getMessage());
        }
    }
}
```

```output
flowchart LR
  app["Reader app (web app)"]
  api["Loan API (service)"]
  db["Loan database (database)"]
  app -->|asks for loans, HTTPS| api
  api -->|reads and writes loans, SQL| db
build stopped: no label on app -> api
```

```notes
16 = "A link to an element that is not in the model stops the build."
18 = "So does a link without a label."
20 = "The Mermaid line is generated from the model, never typed by hand."
```

```go name=diagram_as_code.go
package main

import (
	"fmt"
	"strings"
)

type Element struct{ ID, Name, Kind string }
type Link struct{ From, To, Label string }

// one model, rendered as Mermaid text; a bad link stops the build
func render(elements []Element, links []Link) (string, error) {
	ids := map[string]bool{}
	var out strings.Builder
	out.WriteString("flowchart LR\n")
	for _, e := range elements {
		ids[e.ID] = true
		fmt.Fprintf(&out, "  %s[\"%s (%s)\"]\n", e.ID, e.Name, e.Kind)
	}
	for _, l := range links {
		if !ids[l.From] || !ids[l.To] {
			return "", fmt.Errorf("unknown element in %s -> %s", l.From, l.To)
		}
		if strings.TrimSpace(l.Label) == "" {
			return "", fmt.Errorf("no label on %s -> %s", l.From, l.To)
		}
		fmt.Fprintf(&out, "  %s -->|%s| %s\n", l.From, l.Label, l.To)
	}
	return out.String(), nil
}

func main() {
	elements := []Element{
		{"app", "Reader app", "web app"},
		{"api", "Loan API", "service"},
		{"db", "Loan database", "database"},
	}
	good := []Link{
		{"app", "api", "asks for loans, HTTPS"},
		{"api", "db", "reads and writes loans, SQL"},
	}
	diagram, err := render(elements, good)
	if err != nil {
		panic(err)
	}
	fmt.Print(diagram)
	bad := []Link{{"app", "api", " "}}
	if _, err := render(elements, bad); err != nil {
		fmt.Println("build stopped:", err)
	}
}
```

```output
flowchart LR
  app["Reader app (web app)"]
  api["Loan API (service)"]
  db["Loan database (database)"]
  app -->|asks for loans, HTTPS| api
  api -->|reads and writes loans, SQL| db
build stopped: no label on app -> api
```

```notes
22 = "A link to an element that is not in the model stops the build."
25 = "So does a link without a label."
27 = "The Mermaid line is generated from the model, never typed by hand."
```

```python name=diagram_as_code.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Element:
    id: str
    name: str
    kind: str


@dataclass(frozen=True)
class Link:
    source: str
    target: str
    label: str


# one model, rendered as Mermaid text; a bad link stops the build
def render(elements: list[Element], links: list[Link]) -> str:
    ids = {e.id for e in elements}
    lines = ["flowchart LR"]
    lines += [f'  {e.id}["{e.name} ({e.kind})"]' for e in elements]
    for link in links:
        where = f"{link.source} -> {link.target}"
        if not {link.source, link.target} <= ids:
            raise ValueError(f"unknown element in {where}")
        if not link.label.strip():
            raise ValueError(f"no label on {where}")
        lines.append(f"  {link.source} -->|{link.label}| {link.target}")
    return "\n".join(lines)


elements = [
    Element("app", "Reader app", "web app"),
    Element("api", "Loan API", "service"),
    Element("db", "Loan database", "database"),
]
good = [
    Link("app", "api", "asks for loans, HTTPS"),
    Link("api", "db", "reads and writes loans, SQL"),
]
print(render(elements, good))
try:
    render(elements, [Link("app", "api", " ")])
except ValueError as error:
    print("build stopped:", error)
```

```output
flowchart LR
  app["Reader app (web app)"]
  api["Loan API (service)"]
  db["Loan database (database)"]
  app -->|asks for loans, HTTPS| api
  api -->|reads and writes loans, SQL| db
build stopped: no label on app -> api
```

```notes
25 = "A link to an element that is not in the model stops the build."
27 = "So does a link without a label."
29 = "The Mermaid line is generated from the model, never typed by hand."
```

```typescript name=diagram-as-code.ts
type Box = { id: string; name: string; kind: string };
type Link = { from: string; to: string; label: string };

// one model, rendered as Mermaid text; a bad link stops the build
function render(boxes: Box[], links: Link[]): string {
  const ids = new Set(boxes.map((box) => box.id));
  const lines = ["flowchart LR"];
  for (const box of boxes) {
    lines.push(`  ${box.id}["${box.name} (${box.kind})"]`);
  }
  for (const { from, to, label } of links) {
    if (!ids.has(from) || !ids.has(to)) {
      throw new Error(`unknown element in ${from} -> ${to}`);
    }
    if (label.trim() === "") {
      throw new Error(`no label on ${from} -> ${to}`);
    }
    lines.push(`  ${from} -->|${label}| ${to}`);
  }
  return lines.join("\n");
}

const boxes: Box[] = [
  { id: "app", name: "Reader app", kind: "web app" },
  { id: "api", name: "Loan API", kind: "service" },
  { id: "db", name: "Loan database", kind: "database" },
];
const good: Link[] = [
  { from: "app", to: "api", label: "asks for loans, HTTPS" },
  { from: "api", to: "db", label: "reads and writes loans, SQL" },
];
console.log(render(boxes, good));
try {
  render(boxes, [{ from: "app", to: "api", label: " " }]);
} catch (error) {
  if (!(error instanceof Error)) throw error;
  console.log(`build stopped: ${error.message}`);
}
```

```output
flowchart LR
  app["Reader app (web app)"]
  api["Loan API (service)"]
  db["Loan database (database)"]
  app -->|asks for loans, HTTPS| api
  api -->|reads and writes loans, SQL| db
build stopped: no label on app -> api
```

```notes
12 = "A link to an element that is not in the model stops the build."
15 = "So does a link without a label."
18 = "The Mermaid line is generated from the model, never typed by hand."
```

```kotlin name=diagram_as_code.kt
data class Element(val id: String, val name: String, val kind: String)
data class Link(val from: String, val to: String, val label: String)

// one model, rendered as Mermaid text; a bad link stops the build
fun render(elements: List<Element>, links: List<Link>): String {
    val ids = elements.map { it.id }.toSet()
    return buildString {
        appendLine("flowchart LR")
        for ((id, name, kind) in elements) {
            appendLine("""  $id["$name ($kind)"]""")
        }
        for ((from, to, label) in links) {
            check(from in ids && to in ids) {
                "unknown element in $from -> $to"
            }
            check(label.isNotBlank()) { "no label on $from -> $to" }
            appendLine("  $from -->|$label| $to")
        }
    }
}

fun main() {
    val elements = listOf(
        Element("app", "Reader app", "web app"),
        Element("api", "Loan API", "service"),
        Element("db", "Loan database", "database"),
    )
    val good = listOf(
        Link("app", "api", "asks for loans, HTTPS"),
        Link("api", "db", "reads and writes loans, SQL"),
    )
    print(render(elements, good))
    try {
        render(elements, listOf(Link("app", "api", " ")))
    } catch (e: IllegalStateException) {
        println("build stopped: ${e.message}")
    }
}
```

```output
flowchart LR
  app["Reader app (web app)"]
  api["Loan API (service)"]
  db["Loan database (database)"]
  app -->|asks for loans, HTTPS| api
  api -->|reads and writes loans, SQL| db
build stopped: no label on app -> api
```

```notes
13 = "A link to an element that is not in the model stops the build."
16 = "So does a link without a label."
17 = "The Mermaid line is generated from the model, never typed by hand."
```

```csharp name=diagram_as_code.cs
Element[] elements =
[
    new("app", "Reader app", "web app"),
    new("api", "Loan API", "service"),
    new("db", "Loan database", "database"),
];
Link[] good =
[
    new("app", "api", "asks for loans, HTTPS"),
    new("api", "db", "reads and writes loans, SQL"),
];
Console.WriteLine(Diagram.Render(elements, good));
try
{
    Diagram.Render(elements, [new("app", "api", " ")]);
}
catch (InvalidOperationException e)
{
    Console.WriteLine($"build stopped: {e.Message}");
}

record Element(string Id, string Name, string Kind);
record Link(string From, string To, string Label);

static class Diagram
{
    // one model, rendered as Mermaid text; a bad link stops the build
    public static string Render(Element[] elements, Link[] links)
    {
        var ids = elements.Select(e => e.Id).ToHashSet();
        List<string> lines = ["flowchart LR"];
        foreach (var (id, name, kind) in elements)
            lines.Add($"  {id}[\"{name} ({kind})\"]");
        foreach (var (from, to, label) in links)
        {
            if (!ids.Contains(from) || !ids.Contains(to))
                throw new InvalidOperationException(
                    $"unknown element in {from} -> {to}");
            if (string.IsNullOrWhiteSpace(label))
                throw new InvalidOperationException(
                    $"no label on {from} -> {to}");
            lines.Add($"  {from} -->|{label}| {to}");
        }
        return string.Join('\n', lines);
    }
}
```

```output
flowchart LR
  app["Reader app (web app)"]
  api["Loan API (service)"]
  db["Loan database (database)"]
  app -->|asks for loans, HTTPS| api
  api -->|reads and writes loans, SQL| db
build stopped: no label on app -> api
```

```notes
36 = "A link to an element that is not in the model stops the build."
39 = "So does a link without a label."
42 = "The Mermaid line is generated from the model, never typed by hand."
```

## incident-drift.txt

{{quiz:c3-incident-1}}

# A diagram and an ADR

- A diagram shows the structure now. An ADR says why it is that way and what was given up.
- A diagram earns its place by answering a question someone really asks.
- Link each to the other, and change the diagram in the same pull request as the code.

## idea.md

```md
# A diagram and an ADR
- A diagram says **what** the structure is today. An **ADR** says **why**, and what the team gave up. Neither replaces the other.
- A diagram **earns its place** when it answers a question people really ask: onboarding a teammate, reviewing a change that crosses boundaries, finding who is hit by an outage.
- A diagram nobody asks anything of costs upkeep and gives nothing back. Delete it.
- An accepted ADR is never edited: a new one supersedes it. A diagram is the opposite: it changes with the code and shows only the present.
- Link both ways. The ADR names the view it affects. The diagram caption names the ADR number and the date or commit it was drawn at.
- When the structure changes, the code, the diagram and the ADR go in the same pull request.
- A diagram of a proposal belongs in the design doc, marked "proposed", and replaces the current one only when the change ships.
```

```panel
kind = "table"
title = "Which one answers"
header = ["Question", "Use"]
rows = [
  ["what talks to what today?", "diagram"],
  ["why did we pick a queue?", "ADR"],
  ["what did we give up?", "ADR"],
  ["what does the system look like now?", "diagram"],
]
```

## incident-why.txt

{{quiz:c4-incident-1}}

# Extra: views beyond the four levels

- Some questions are about order or place, not about structure.
- A dynamic view numbers the steps of one scenario. A deployment view shows where containers run.
- A landscape view shows all the systems of an organization.

## idea.md

```md
# Views beyond the four levels
- **Dynamic view**: the steps of one scenario, numbered, over the same boxes. Use it when the question is "in what order?".
- **Deployment view**: where each container runs, such as which machines or regions. Use it when the question is "where?".
- **System landscape**: the context of many systems in one picture. Use it when the question is "what else is in the company?".
- All of them reuse the names of the structural model. A box called one thing in two views confuses everyone.
- Keep each view to one scenario or one environment. A picture that tries to show all of them shows none.
```

```panel
kind = "table"
title = "Which view"
header = ["Question", "View"]
rows = [
  ["in what order do the calls happen?", "dynamic"],
  ["which machines run the API?", "deployment"],
  ["which systems exist in the company?", "landscape"],
]
```
