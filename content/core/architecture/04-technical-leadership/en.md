+++
title = "Technical leadership: design docs, ADRs, code review and estimation"
npc = "Counselor Raimunda"
hello = [
  "The council of the islands does not decide by shouting. It decides on paper, with the alternatives.",
  "And an estimate here is given like a tide: between this one and that one, with the odds of getting it right.",
]
after = "Changed your mind? Write another record. The old one tells why we thought differently."

[techniques.range-estimate]
name = "Estimate as a range"
desc = "Three points per task, a sum by Monte Carlo and a promised percentile, never the sum of the most likely."

[techniques.spike-on-uncertainty]
name = "Spike on the biggest doubt"
desc = "Attack first the task with the biggest gap between optimistic and pessimistic: the whole range narrows."

[techniques.new-adr-supersedes]
name = "New ADR supersedes"
desc = "The decision changed: write a new ADR and mark the old one as superseded, without editing or deleting the old one."

[[further_reading]]
title = "Fundamentals of Software Architecture"
author = "Mark Richards and Neal Ford"
+++

# Decide on paper, record the decision

- A design doc when the change crosses teams, is costly to undo or carries high risk. The rest goes in the PR.
- It has context with numbers, non-goals, discarded alternatives, risks and rollback. I circulate it first.
- ADR: context, decision and consequences, the bad ones included. Once accepted, never edited: a new one supersedes it.
- A design disagreement leaves the PR and becomes an ADR. Lost? I disagree and commit; the ADR keeps the objection.

## ideia.md

```md
# Decide on paper, record the decision
- A **design doc** is the blueprint: changing it on paper costs an eraser; later, a construction job.
- I write one when the change **crosses teams**, is **costly to undo** (data schema, public contract, database choice) or **high risk**.
- A local, reversible change is settled in the **PR** (Pull Request).
- Sections: context with numbers, goals and **non-goals**, discarded alternatives, risks, rollout, rollback.
- I circulate it one by one with those most affected before the meeting: no surprises.
- **ADR** (Architecture Decision Record): one page in the repository: title, status, context, decision and consequences, the bad ones included.
- An accepted ADR is **not edited**: a new one supersedes it, and the old one stays "superseded by 0012".
```

```notes
5 = "Non-goals keep the scope from growing during review."
7 = "The value shows up a year later, when someone asks \"why didn't we use Kafka here?\"."
8 = "Lost? **Disagree and commit**: the objection stays written, and you carry out the whole decision."
```

```panel
kind = "table"
title = "Design doc vs ADR"
header = ["", "Design doc", "ADR"]
rows = [
  ["Size", "2 to 6 pages", "1 page"],
  ["Where it lives", "team wiki", "`docs/adr/0007-use-outbox.md`"],
  ["Lifespan", "until approval", "forever; only status changes"],
]
```

## Adrs.java

```java
import java.util.*;

public class Adrs {
    record Adr(int num, String title,
        String status, List<String> alts,
        List<String> cons) {}

    // docs/adr: one file per decision
    static Map<Integer, Adr> docs = new TreeMap<>();

    static void accept(Adr a) {
        docs.put(a.num(), a);
    }

    // the decision changed: add, don't edit
    static void supersede(int old, Adr fresh) {
        Adr v = docs.get(old);
        String st = "superseded by %04d"
            .formatted(fresh.num());
        docs.put(old, new Adr(old, v.title(),
            st, v.alts(), v.cons()));
        accept(fresh);
    }

    static void check(Adr a) {
        String id = "ADR %04d: missing "
            .formatted(a.num());
        if (a.alts().size() < 2)
            System.out.println(id + "alternative");
        if (a.cons().stream()
                .noneMatch(c -> c.startsWith("−")))
            System.out.println(
                id + "negative consequence");
    }

    public static void main(String[] args) {
        var options = List.of("RabbitMQ", "Kafka");
        accept(new Adr(7, "RabbitMQ for events",
            "accepted", options, List.of(
                "+ the team already runs it",
                "− does not keep events already read")));
        supersede(7, new Adr(12,
            "Kafka for events", "accepted", options,
            List.of("+ reprocesses events",
                "− one more cluster to operate")));
        System.out.println("docs/adr");
        for (Adr a : docs.values())
            System.out.printf("%04d %-22s %s%n",
                a.num(), a.title(), a.status());

        check(new Adr(13, "Cache on the catalog",
            "proposed", List.of("Redis", "Caffeine"),
            List.of("+ fewer database reads")));
    }
}
```

```output
docs/adr
0007 RabbitMQ for events    superseded by 0012
0012 Kafka for events       accepted
ADR 0013: missing negative consequence
```

```notes
20 = "The 0007 stays, only the status changes: the history stays readable."
31 = "An ADR with only advantages is advertising, not a decision."
```

```kotlin name=adrs.kt
data class Adr(val num: Int, val title: String,
    val status: String, val alts: List<String>,
    val cons: List<String>)

// docs/adr: one file per decision
val docs = sortedMapOf<Int, Adr>()

fun accept(a: Adr) {
    docs[a.num] = a
}

// the decision changed: add, don't edit
fun supersede(old: Int, fresh: Adr) {
    val st = "superseded by %04d".format(fresh.num)
    docs[old] = docs.getValue(old).copy(status = st)
    accept(fresh)
}

fun check(a: Adr) {
    val id = "ADR %04d: missing ".format(a.num)
    if (a.alts.size < 2) println(id + "alternative")
    if (a.cons.none { it.startsWith("−") })
        println(id + "negative consequence")
}

fun main() {
    val options = listOf("RabbitMQ", "Kafka")
    accept(Adr(7, "RabbitMQ for events", "accepted", options,
        listOf("+ the team already runs it",
            "− does not keep events already read")))
    supersede(7, Adr(12, "Kafka for events", "accepted",
        options, listOf("+ reprocesses events",
            "− one more cluster to operate")))
    println("docs/adr")
    for (a in docs.values)
        println("%04d %-22s %s".format(a.num, a.title, a.status))

    check(Adr(13, "Cache on the catalog", "proposed",
        listOf("Redis", "Caffeine"),
        listOf("+ fewer database reads")))
}
```

```output
docs/adr
0007 RabbitMQ for events    superseded by 0012
0012 Kafka for events       accepted
ADR 0013: missing negative consequence
```

```notes
15 = "Only the status of 0007 changes."
22 = "An ADR with only advantages is advertising, not a decision."
```

```python name=adrs.py
from dataclasses import dataclass, replace


@dataclass(frozen=True)
class Adr:
    num: int
    title: str
    status: str
    alts: list[str]
    cons: list[str]


# docs/adr: one file per decision
docs: dict[int, Adr] = {}


def accept(a):
    docs[a.num] = a


# the decision changed: add, don't edit
def supersede(old, fresh):
    status = f"superseded by {fresh.num:04}"
    docs[old] = replace(docs[old], status=status)
    accept(fresh)


def check(a):
    prefix = f"ADR {a.num:04}: missing "
    if len(a.alts) < 2:
        print(prefix + "alternative")
    if not any(c.startswith("−") for c in a.cons):
        print(prefix + "negative consequence")


alts = ["RabbitMQ", "Kafka"]
accept(Adr(7, "RabbitMQ for events", "accepted", alts,
           ["+ the team already runs it", "− does not keep events already read"]))
supersede(7, Adr(12, "Kafka for events", "accepted", alts,
                 ["+ reprocesses events",
                  "− one more cluster to operate"]))
print("docs/adr")
for a in docs.values():
    print(f"{a.num:04} {a.title:<22} {a.status}")

check(Adr(13, "Cache on the catalog", "proposed", ["Redis", "lru_cache"],
          ["+ fewer database reads"]))
```

```output
docs/adr
0007 RabbitMQ for events    superseded by 0012
0012 Kafka for events       accepted
ADR 0013: missing negative consequence
```

```notes
24 = "The 0007 stays, only the status changes: the history stays readable."
32 = "An ADR with only advantages is advertising, not a decision."
```

```typescript name=adrs.ts
type Adr = {
  num: number;
  title: string;
  status: string;
  alts: string[];
  cons: string[];
};

// docs/adr: one file per decision
const docs = new Map<number, Adr>();
const pad = (n: number) => String(n).padStart(4, "0");

function accept(a: Adr) {
  docs.set(a.num, a);
}

// the decision changed: add, don't edit
function supersede(old: number, fresh: Adr) {
  const v = docs.get(old)!;
  const status = "superseded by " + pad(fresh.num);
  docs.set(old, { ...v, status });
  accept(fresh);
}

function check(a: Adr) {
  const id = `ADR ${pad(a.num)}: missing `;
  if (a.alts.length < 2)
    console.log(id + "alternative");
  if (!a.cons.some((c) => c.startsWith("−")))
    console.log(id + "negative consequence");
}

const alts = ["RabbitMQ", "Kafka"];
accept({ num: 7, title: "RabbitMQ for events",
  status: "accepted", alts, cons: [
    "+ the team already runs it",
    "− does not keep events already read"] });
supersede(7, { num: 12, title: "Kafka for events",
  status: "accepted", alts, cons: [
    "+ reprocesses events",
    "− one more cluster to operate"] });
console.log("docs/adr");
for (const a of docs.values())
  console.log(pad(a.num), a.title.padEnd(22), a.status);

check({ num: 13, title: "Cache on the catalog",
  status: "proposed", alts: ["Redis", "node-cache"],
  cons: ["+ fewer database reads"] });
```

```output
docs/adr
0007 RabbitMQ for events    superseded by 0012
0012 Kafka for events       accepted
ADR 0013: missing negative consequence
```

```notes
21 = "The 0007 stays, only the status changes: the history stays readable."
29 = "An ADR with only advantages is advertising, not a decision."
```

```go name=adrs.go
package main

import (
	"fmt"
	"maps"
	"slices"
	"strings"
)

type ADR struct {
	Num           int
	Title, Status string
	Alts, Cons    []string
}

// docs/adr: one file per decision
var docs = map[int]ADR{}

func accept(a ADR) { docs[a.Num] = a }

// the decision changed: add, don't edit
func supersede(old int, fresh ADR) {
	v := docs[old]
	v.Status = fmt.Sprintf("superseded by %04d", fresh.Num)
	docs[old] = v
	accept(fresh)
}

func check(a ADR) {
	id := fmt.Sprintf("ADR %04d: missing ", a.Num)
	if len(a.Alts) < 2 {
		fmt.Println(id + "alternative")
	}
	if !slices.ContainsFunc(a.Cons, func(c string) bool {
		return strings.HasPrefix(c, "−")
	}) {
		fmt.Println(id + "negative consequence")
	}
}

func main() {
	options := []string{"RabbitMQ", "Kafka"}
	accept(ADR{7, "RabbitMQ for events", "accepted", options,
		[]string{"+ the team already runs it",
			"− does not keep events already read"}})
	supersede(7, ADR{12, "Kafka for events", "accepted", options,
		[]string{"+ reprocesses events",
			"− one more cluster to operate"}})
	fmt.Println("docs/adr")
	for _, n := range slices.Sorted(maps.Keys(docs)) {
		a := docs[n]
		fmt.Printf("%04d %-22s %s\n", a.Num, a.Title, a.Status)
	}

	check(ADR{13, "Cache on the catalog", "proposed",
		[]string{"Redis", "Caffeine"},
		[]string{"+ fewer database reads"}})
}
```

```output
docs/adr
0007 RabbitMQ for events    superseded by 0012
0012 Kafka for events       accepted
ADR 0013: missing negative consequence
```

```notes
25 = "The 0007 stays, only the status changes: the history stays readable."
35 = "An ADR with only advantages is advertising, not a decision."
```

```csharp name=adrs.cs
// docs/adr: one file per decision
var docs = new SortedDictionary<int, Adr>();

string[] options = ["RabbitMQ", "Kafka"];
Accept(new(7, "RabbitMQ for events", "accepted", options,
    ["+ the team already runs it", "− does not keep events already read"]));
Supersede(7, new(12, "Kafka for events", "accepted", options,
    ["+ reprocesses events", "− one more cluster to operate"]));
Console.WriteLine("docs/adr");
foreach (var a in docs.Values)
{
    Console.WriteLine($"{a.Num:D4} {a.Title,-22} {a.Status}");
}

Check(new(13, "Cache on the catalog", "proposed",
    ["Redis", "Caffeine"], ["+ fewer database reads"]));

void Accept(Adr a) => docs[a.Num] = a;

// the decision changed: add, don't edit
void Supersede(int old, Adr fresh)
{
    docs[old] = docs[old] with { Status = $"superseded by {fresh.Num:D4}" };
    Accept(fresh);
}

static void Check(Adr a)
{
    var id = $"ADR {a.Num:D4}: missing ";
    if (a.Alts.Length < 2) Console.WriteLine(id + "alternative");
    if (!a.Cons.Any(c => c.StartsWith('−')))
        Console.WriteLine(id + "negative consequence");
}

record Adr(int Num, string Title, string Status, string[] Alts, string[] Cons);
```

```output
docs/adr
0007 RabbitMQ for events    superseded by 0012
0012 Kafka for events       accepted
ADR 0013: missing negative consequence
```

```notes
23 = "0007 stays; only its status changes."
31 = "Only advantages: that is advertising."
```

```ruby name=adrs.rb
Adr = Data.define(:num, :title, :status, :alts, :cons)

# docs/adr: one file per decision
class Decisions
  attr_reader :docs

  def initialize = @docs = {}

  def accept(adr) = @docs[adr.num] = adr

  # the decision changed: add, don't edit
  def supersede(old, fresh)
    status = format("superseded by %04d", fresh.num)
    @docs[old] = @docs.fetch(old).with(status:)
    accept(fresh)
  end
end

def check(adr)
  prefix = format("ADR %04d: missing ", adr.num)
  puts "#{prefix}alternative" if adr.alts.size < 2
  return if adr.cons.any? { |c| c.start_with?("-") }

  puts "#{prefix}negative consequence"
end

alts = %w[RabbitMQ Kafka]
decisions = Decisions.new
decisions.accept(Adr.new(7, "RabbitMQ for events", "accepted", alts,
                         ["+ the team already runs it",
                          "- does not keep events already read"]))
decisions.supersede(7, Adr.new(12, "Kafka for events", "accepted", alts,
                               ["+ reprocesses events",
                                "- one more cluster to operate"]))
puts "docs/adr"
decisions.docs.each_value do |a|
  puts "#{format("%04d", a.num)} #{a.title.ljust(22)} #{a.status}"
end

check(Adr.new(13, "Cache on the catalog", "proposed", %w[Redis Memcached],
              ["+ fewer database reads"]))
```

```output
docs/adr
0007 RabbitMQ for events    superseded by 0012
0012 Kafka for events       accepted
ADR 0013: missing negative consequence
```

```notes
14 = "0007 stays; only its status changes."
40 = "Only advantages is advertising."
```

## incidente-pr.txt

{{quiz:c1-incident-1}}

# Code review that improves code and people

- As the author: a small PR, up to about 400 lines, with the why and how to test, and I review my own diff first.
- As the reviewer: I answer fast and look at design and correctness first, then tests, then readability. Style belongs to the formatter and the linter in CI.
- I label the severity (Blocking, suggestion, nit), explain why and ask when I don't know. Three round trips become a five-minute call.
- A colleague blocks PRs over style: I talk in private and move style into the formatter, agreed once by the team.

## ideia.md

```md
# Review that improves code and people
The reviewer is a book editor: doesn't rewrite it their way and separates error from preference.
- **Author**: a small PR (up to about 400 lines), the why and how to test in the description, and reviews their own diff first.
- **Reviewer**: answers fast, because a stalled PR blocks the author.
- Order: **design and correctness** (concurrency, errors, limits), then tests, then readability.
- Style belongs to the formatter and the linter in **CI** (Continuous Integration).
- I label the severity (**Blocking**, suggestion, `nit:`), explain why and ask when I am not sure.
- Past three round trips: it becomes a five-minute call.
```

```notes
5 = "Concurrency is what the linter and the happy-path tests don't catch."
```

```panel
kind = "table"
title = "Avoid vs Prefer"
header = ["Avoid", "Prefer"]
rows = [
  ["\"This is wrong.\"", "\"Blocking: two requests pass the exists check and create two payments. Would a unique index fix it?\""],
  ["\"I would do it differently.\"", "\"nit: findOrNull could return Optional, not blocking.\""],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-review.txt

{{quiz:c2-incident-1}}

# An estimate is a range, not a number

- Summing likely values rarely holds: the tail is on the right, delays add up and slack hardly shows. Here, 21 days have a 2% chance.
- I estimate each part with three points, sum by Monte Carlo and promise a percentile with its confidence: P50 at 27.5 days, P85 at 31.5.
- Uncertainty is the width between optimistic and pessimistic: a spike on the widest task narrows the whole range.
- No number on the spot: I ask a day or two, break it down, find the unknowns and return with a range and confidence. If something changes, I re-estimate and warn early.

## ideia.md

```md
# An estimate is a range
Estimate each task with three points: optimistic, likely, pessimistic.
The tail is on the right: delay piles up, finishing early hardly ever comes.
Like going to the airport: you leave with margin for the traffic day, not the 40 minutes.
Sum by **Monte Carlo simulation** and promise a percentile: "P85 in 31.5 days".
Uncertainty is the width between optimistic and pessimistic: a **spike** on the widest one narrows the whole range.
```

```notes
5 = "Mature teams simulate with their own time per item (cycle time), not story points."
```

```panel
kind = "table"
title = "Likely vs average, in days"
caption = "The tail pulls the average to the right: the sum of the likely values falls short."
header = ["Task", "Likely", "Average"]
rows = [
  ["acquirer integration", "5.0", "7.7"],
  ["webhooks and reconciliation", "4.0", "5.0"],
  ["observability and alerts", "2.0", "2.3"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## Estimate.java

```java
import java.util.*;

public class Estimate {
    record Task(double opt, double likely, double pess) {
        // a draw from a triangular distribution
        double draw(Random rnd) {
            double a = opt, c = likely, b = pess;
            double u = rnd.nextDouble();
            double f = (c - a) / (b - a);
            return u < f
                ? a + Math.sqrt(u * (b - a) * (c - a))
                : b - Math.sqrt((1 - u) * (b - a)
                    * (b - c));
        }
    }

    public static void main(String[] args) {
        List<Task> project = List.of(
            new Task(2, 3, 6), new Task(3, 4, 8),
            new Task(3, 5, 15),   // acquirer
            new Task(2, 4, 9), new Task(1, 2, 4),
            new Task(2, 3, 7));
        double likely = 0;
        for (Task t : project) likely += t.likely();

        int n = 100_000, hits = 0;
        double[] tot = new double[n];
        Random rnd = new Random(42);   // fixed seed
        for (int i = 0; i < n; i++) {
            for (Task t : project)
                tot[i] += t.draw(rnd);
            if (tot[i] <= likely) hits++;
        }
        Arrays.sort(tot);
        Locale us = Locale.US;
        System.out.printf(us,
            "sum of likely:      %.0f days%n", likely);
        System.out.printf(us,
            "chance of meeting:  %.0f%%%n",
            100.0 * hits / n);
        for (int p : new int[] {50, 85, 95})
            System.out.printf(us, "P%d: %.1f days%n",
                p, tot[n * p / 100]);
    }
}
```

```output
sum of likely:      21 days
chance of meeting:  2%
P50: 27.5 days
P85: 31.5 days
P95: 33.8 days
```

```notes
10 = "A triangular draw: simple and enough for an estimate. No need to memorize the formula."
28 = "Fixed seed: the same output on every run."
43 = "A percentile is a position in the sorted array: P85 is the total 85% of simulations did not exceed."
```

```kotlin name=estimate.kt
import java.util.Locale
import java.util.Random
import kotlin.math.sqrt

data class Task(val opt: Double, val likely: Double,
    val pess: Double) {
    // a draw from a triangular distribution
    fun draw(rnd: Random): Double {
        val u = rnd.nextDouble()
        val f = (likely - opt) / (pess - opt)
        return if (u < f)
            opt + sqrt(u * (pess - opt) * (likely - opt))
        else
            pess - sqrt((1 - u) * (pess - opt) * (pess - likely))
    }
}

fun main() {
    val project = listOf(
        Task(2.0, 3.0, 6.0), Task(3.0, 4.0, 8.0),
        Task(3.0, 5.0, 15.0), // acquirer
        Task(2.0, 4.0, 9.0), Task(1.0, 2.0, 4.0),
        Task(2.0, 3.0, 7.0))
    val likely = project.sumOf { it.likely }

    val n = 100_000
    val rnd = Random(42) // fixed seed
    val tot = DoubleArray(n) {
        project.fold(0.0) { sum, t -> sum + t.draw(rnd) }
    }
    val hits = tot.count { it <= likely }
    tot.sort()
    val us = Locale.US
    fun say(text: String, vararg args: Any) =
        println(text.format(us, *args))
    say("sum of likely:      %.0f days", likely)
    say("chance of meeting:  %.0f%%", 100.0 * hits / n)
    for (p in listOf(50, 85, 95))
        say("P%d: %.1f days", p, tot[n * p / 100])
}
```

```output
sum of likely:      21 days
chance of meeting:  2%
P50: 27.5 days
P85: 31.5 days
P95: 33.8 days
```

```notes
8 = "A draw from a triangular distribution: simple and good enough for estimates. No need to memorize the formula."
27 = "Fixed seed: the same output on every run."
39 = "A percentile is a position in the sorted array: P85 is the total that 85% of the simulations did not exceed."
```

```python name=estimate.py
import random
from dataclasses import dataclass


@dataclass
class Task:
    opt: float
    likely: float
    pess: float

    # a draw from a triangular distribution
    def draw(self, rnd):
        return rnd.triangular(self.opt, self.pess, self.likely)


project = [
    Task(2, 3, 6), Task(3, 4, 8),
    Task(3, 5, 15),  # acquirer
    Task(2, 4, 9), Task(1, 2, 4),
    Task(2, 3, 7),
]
likely = sum(t.likely for t in project)

n = 100_000
rnd = random.Random(7)  # fixed seed
tot = sorted(sum(t.draw(rnd) for t in project) for _ in range(n))
hits = sum(x <= likely for x in tot)


def us(v, places):
    return f"{v:.{places}f}"


print(f"sum of likely:      {likely} days")
print(f"chance of meeting:  {us(100 * hits / n, 0)}%")
for p in (50, 85, 95):
    print(f"P{p}: {us(tot[n * p // 100], 1)} days")
```

```output
sum of likely:      21 days
chance of meeting:  2%
P50: 27.5 days
P85: 31.5 days
P95: 33.8 days
```

```notes
13 = "A triangular draw: simple and enough for an estimate. `triangular` ships with the standard library."
25 = "Fixed seed: the same output on every run."
37 = "A percentile is a position in the sorted list: P85 is the total 85% of simulations did not exceed."
```

```typescript name=estimate.ts
type Task = { opt: number; likely: number; pess: number };

// seeded generator (mulberry32): numbers in [0, 1)
function seeded(seed: number): () => number {
  return () => {
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t ^= t + Math.imul(t ^ (t >>> 7), 61 | t);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

// a draw from a triangular distribution
function draw(k: Task, rnd: () => number): number {
  const a = k.opt, c = k.likely, b = k.pess;
  const u = rnd();
  return u < (c - a) / (b - a)
    ? a + Math.sqrt(u * (b - a) * (c - a))
    : b - Math.sqrt((1 - u) * (b - a) * (b - c));
}

const task = (opt: number, likely: number,
    pess: number): Task => ({ opt, likely, pess });
const project = [
  task(2, 3, 6), task(3, 4, 8),
  task(3, 5, 15), // acquirer
  task(2, 4, 9), task(1, 2, 4),
  task(2, 3, 7),
];
const likely = project.reduce((s, k) => s + k.likely, 0);

const n = 100_000;
let hits = 0;
const tot = new Float64Array(n);
const rnd = seeded(2026); // fixed seed
for (let i = 0; i < n; i++) {
  for (const k of project) tot[i] += draw(k, rnd);
  if (tot[i] <= likely) hits++;
}
tot.sort();
const days = (v: number) => v.toFixed(1);
console.log(`sum of likely:      ${likely} days`);
console.log(`chance of meeting:  ${(100 * hits / n).toFixed(0)}%`);
for (const p of [50, 85, 95])
  console.log(`P${p}: ${days(tot[(n * p) / 100])} days`);
```

```output
sum of likely:      21 days
chance of meeting:  2%
P50: 27.5 days
P85: 31.5 days
P95: 33.8 days
```

```notes
14 = "A triangular draw: simple and enough for an estimate. No need to memorize the formula."
35 = "Fixed seed: the same output on every run. `Math.random()` takes no seed, so the generator is written here."
45 = "A percentile is a position in the sorted array: P85 is the total 85% of simulations did not exceed."
```

```go name=estimate.go
package main

import (
	"fmt"
	"math"
	"math/rand/v2"
	"slices"
)

type Task struct{ Opt, Likely, Pess float64 }

// a draw from a triangular distribution
func (k Task) Draw(rnd *rand.Rand) float64 {
	a, c, b := k.Opt, k.Likely, k.Pess
	u := rnd.Float64()
	if u < (c-a)/(b-a) {
		return a + math.Sqrt(u*(b-a)*(c-a))
	}
	return b - math.Sqrt((1-u)*(b-a)*(b-c))
}

func main() {
	project := []Task{
		{2, 3, 6}, {3, 4, 8},
		{3, 5, 15}, // acquirer
		{2, 4, 9}, {1, 2, 4},
		{2, 3, 7},
	}
	likely := 0.0
	for _, k := range project {
		likely += k.Likely
	}

	const n = 100_000
	hits := 0
	tot := make([]float64, n)
	rnd := rand.New(rand.NewPCG(7, 0)) // fixed seed
	for i := range tot {
		for _, k := range project {
			tot[i] += k.Draw(rnd)
		}
		if tot[i] <= likely {
			hits++
		}
	}
	slices.Sort(tot)
	fmt.Printf("sum of likely:      %.0f days\n", likely)
	fmt.Printf("chance of meeting:  %.0f%%\n",
		100*float64(hits)/n)
	for _, p := range []int{50, 85, 95} {
		d := int(math.Round(tot[n*p/100] * 10))
		fmt.Printf("P%d: %d.%d days\n", p, d/10, d%10)
	}
}
```

```output
sum of likely:      21 days
chance of meeting:  2%
P50: 27.5 days
P85: 31.5 days
P95: 33.8 days
```

```notes
13 = "A triangular draw: simple and enough for an estimate. No need to memorize the formula."
37 = "Fixed seed: the same output on every run."
51 = "A percentile is a position in the sorted slice: P85 is the total 85% of simulations did not exceed."
```

```csharp name=estimate.cs
using System.Globalization;

Activity[] project = [
    new(2, 3, 6), new(3, 4, 8),
    new(3, 5, 15),   // acquirer
    new(2, 4, 9), new(1, 2, 4),
    new(2, 3, 7)];
var likely = project.Sum(t => t.Likely);

var rnd = new Random(42);   // fixed seed
var totals = new double[100_000];
for (var i = 0; i < totals.Length; i++)
{
    totals[i] = project.Sum(t => t.Draw(rnd));
}
var met = totals.Count(t => t <= likely);
Array.Sort(totals);

var culture = CultureInfo.GetCultureInfo("en-US");
void Print(FormattableString s) => Console.WriteLine(s.ToString(culture));
Print($"sum of likely:      {likely:F0} days");
Print($"chance of meeting:  {100.0 * met / totals.Length:F0}%");
foreach (var p in new[] { 50, 85, 95 })
{
    Print($"P{p}: {totals[totals.Length * p / 100]:F1} days");
}

record Activity(double Opt, double Likely, double Pess)
{
    // a draw from a triangular distribution
    public double Draw(Random rnd)
    {
        var (a, c, b) = (Opt, Likely, Pess);
        var u = rnd.NextDouble();
        return u < (c - a) / (b - a)
            ? a + Math.Sqrt(u * (b - a) * (c - a))
            : b - Math.Sqrt((1 - u) * (b - a) * (b - c));
    }
}
```

```output
sum of likely:      21 days
chance of meeting:  2%
P50: 27.5 days
P85: 31.5 days
P95: 33.8 days
```

```notes
10 = "Fixed seed: the same output on every run."
25 = "A percentile is a position in the sorted array: P85 is the total 85% of simulations did not exceed."
36 = "A triangular draw: simple and enough for an estimate. No need to memorize the formula."
```

```ruby name=estimate.rb
Task = Data.define(:opt, :likely, :pess) do
  # a draw from a triangular distribution
  def draw(rng)
    u = rng.rand
    return opt + side(u, likely - opt) if u < cut

    pess - side(1 - u, pess - likely)
  end

  private

  def cut = (likely - opt).fdiv(pess - opt)

  def side(share, width) = Math.sqrt(share * (pess - opt) * width)
end

project = [
  Task.new(2, 3, 6), Task.new(3, 4, 8),
  Task.new(3, 5, 15), # acquirer
  Task.new(2, 4, 9), Task.new(1, 2, 4),
  Task.new(2, 3, 7)
]
likely = project.sum(&:likely)

runs = 100_000
rng = Random.new(42) # fixed seed
totals = Array.new(runs) { project.sum { |t| t.draw(rng) } }.sort
hits = totals.count { |x| x <= likely }

puts "sum of likely:      #{likely} days"
puts "chance of meeting:  #{format("%.0f", 100.0 * hits / runs)}%"
[50, 85, 95].each do |p|
  puts "P#{p}: #{format("%.1f", totals[runs * p / 100])} days"
end
```

```output
sum of likely:      21 days
chance of meeting:  2%
P50: 27.4 days
P85: 31.5 days
P95: 33.8 days
```

```notes
4 = "Ruby ships no triangular draw: inverting the distribution takes a few lines."
26 = "Fixed seed: the same output on every run."
33 = "A percentile is a position in the sorted list: P85 is the total 85% of simulations did not exceed."
```

```panel
kind = "bars"
title = "Spike on the acquirer: 3/5/15 becomes 4/5/7, plus 2 days of spike"
caption = "Even with 2 days of spike, P85 drops and the range narrows."
unit = "days"
items = [
  { label = "P85 before", value = 31.5, color = "erro", text = "31.5" },
  { label = "P85 after", value = 29.9, color = "ok", text = "29.9" },
  { label = "P10-P95 width before", value = 10.6, color = "erro", text = "10.6" },
  { label = "P10-P95 width after", value = 7.3, color = "ok", text = "7.3" },
]
```

## incidente-data.txt

{{quiz:c3-incident-1}}

# Risk storming: find the risks together

- Each risk gets impact times likelihood, each from 1 to 3, marked on the architecture diagram.
- Everyone scores alone first, one concern per round; then we talk about the differences.
- For high scores I bring a mitigation with its cost, and whoever pays chooses.

## ideia.md

```md
# Risk storming
- **Risk** = impact (1 to 3) × likelihood (1 to 3): 1 to 2 low, 3 to 4 medium, 6 to 9 high.
- **One concern per round**: availability, then security. A single "risk" number mixes things with different fixes.
- **Alone first**: each person marks the diagram before any talk, so a loud voice does not set the numbers.
- **Consensus**: talk about where scores differ and where only one person saw something. Never average them away.
- A technology nobody in the room has run gets a 9.
- **Mitigation**: what lowers the score and what it costs. Stakeholders decide what to pay for.
- Run it again when a change moves the design: a new dependency, a big feature.
```

```panel
kind = "table"
title = "The three moments"
header = ["Moment", "Who", "Output"]
rows = [
  ["identify", "each person, alone", "marks on the diagram"],
  ["agree", "the group", "one score per risk"],
  ["mitigate", "team and stakeholders", "actions with a cost"],
]
```

## Risks.java

```java
import java.util.List;

public class Risks {
    record Vote(String who, int impact, int likelihood) {
        int score() { return impact * likelihood; }
    }

    static void report(String part, List<Vote> votes) {
        int low = 9, high = 1;
        for (Vote v : votes) {
            low = Math.min(low, v.score());
            high = Math.max(high, v.score());
        }
        String next = high - low >= 3 ? "discuss" : "agreed";
        System.out.printf("%-8s %d to %d: %s%n",
            part, low, high, next);
    }

    public static void main(String[] args) {
        report("gateway", List.of(
            new Vote("Ana", 3, 1), new Vote("Bia", 3, 1),
            new Vote("Caio", 2, 2)));
        report("search", List.of(
            new Vote("Ana", 1, 2), new Vote("Bia", 2, 1),
            new Vote("Caio", 3, 3)));
    }
}
```

```output
gateway  3 to 4: agreed
search   2 to 9: discuss
```

```notes
14 = "A wide gap between people is where the conversation starts, not a number to smooth out."
```

```kotlin name=risks.kt
data class Vote(val who: String, val impact: Int,
    val likelihood: Int) {
    val score get() = impact * likelihood
}

fun report(part: String, votes: List<Vote>) {
    val low = votes.minOf { it.score }
    val high = votes.maxOf { it.score }
    val next = if (high - low >= 3) "discuss" else "agreed"
    println("%-8s %d to %d: %s".format(part, low, high, next))
}

fun main() {
    report("gateway", listOf(
        Vote("Ana", 3, 1), Vote("Bia", 3, 1),
        Vote("Caio", 2, 2)))
    report("search", listOf(
        Vote("Ana", 1, 2), Vote("Bia", 2, 1),
        Vote("Caio", 3, 3)))
}
```

```output
gateway  3 to 4: agreed
search   2 to 9: discuss
```

```notes
9 = "A big gap between people is where the conversation starts, not a number to average away."
```

```python name=risks.py
from dataclasses import dataclass


@dataclass
class Vote:
    who: str
    impact: int
    likelihood: int

    @property
    def score(self):
        return self.impact * self.likelihood


def report(part, votes):
    scores = [v.score for v in votes]
    low, high = min(scores), max(scores)
    step = "discuss" if high - low >= 3 else "agreed"
    print(f"{part:<8} {low} to {high}: {step}")


report("gateway", [
    Vote("Ana", 3, 1), Vote("Bia", 3, 1),
    Vote("Caio", 2, 2)])
report("search", [
    Vote("Ana", 1, 2), Vote("Bia", 2, 1),
    Vote("Caio", 3, 3)])
```

```output
gateway  3 to 4: agreed
search   2 to 9: discuss
```

```notes
17 = "A wide gap between people is where the conversation starts, not a number to smooth out."
```

```typescript name=risks.ts
type Vote = {
  who: string;
  impact: number;
  likelihood: number;
};

function report(part: string, votes: Vote[]) {
  const scores = votes.map(
    (v) => v.impact * v.likelihood);
  const low = Math.min(...scores);
  const high = Math.max(...scores);
  const next = high - low >= 3 ? "discuss" : "agreed";
  console.log(`${part.padEnd(8)} ${low} to ${high}: ${next}`);
}

const vote = (who: string, impact: number,
    likelihood: number): Vote =>
  ({ who, impact, likelihood });
report("gateway", [
  vote("Ana", 3, 1), vote("Bia", 3, 1),
  vote("Caio", 2, 2)]);
report("search", [
  vote("Ana", 1, 2), vote("Bia", 2, 1),
  vote("Caio", 3, 3)]);
```

```output
gateway  3 to 4: agreed
search   2 to 9: discuss
```

```notes
12 = "A wide gap between people is where the conversation starts, not a number to smooth out."
```

```go name=risks.go
package main

import "fmt"

type Vote struct {
	Who                string
	Impact, Likelihood int
}

func (v Vote) Score() int { return v.Impact * v.Likelihood }

func report(part string, votes []Vote) {
	low, high := 9, 1
	for _, v := range votes {
		low = min(low, v.Score())
		high = max(high, v.Score())
	}
	next := "agreed"
	if high-low >= 3 {
		next = "discuss"
	}
	fmt.Printf("%-8s %d to %d: %s\n", part, low, high, next)
}

func main() {
	report("gateway", []Vote{
		{"Ana", 3, 1}, {"Bia", 3, 1}, {"Caio", 2, 2}})
	report("search", []Vote{
		{"Ana", 1, 2}, {"Bia", 2, 1}, {"Caio", 3, 3}})
}
```

```output
gateway  3 to 4: agreed
search   2 to 9: discuss
```

```notes
19 = "A wide gap between people is where the conversation starts, not a number to smooth out."
```

```csharp name=risks.cs
Report("gateway", [
    new("Ana", 3, 1), new("Bia", 3, 1), new("Caio", 2, 2)]);
Report("search", [
    new("Ana", 1, 2), new("Bia", 2, 1), new("Caio", 3, 3)]);

static void Report(string part, Vote[] votes)
{
    var low = votes.Min(v => v.Score);
    var high = votes.Max(v => v.Score);
    var next = high - low >= 3 ? "discuss" : "agreed";
    Console.WriteLine($"{part,-8} {low} to {high}: {next}");
}

record Vote(string Who, int Impact, int Likelihood)
{
    public int Score => Impact * Likelihood;
}
```

```output
gateway  3 to 4: agreed
search   2 to 9: discuss
```

```notes
10 = "A wide gap between people is where the conversation starts, not a number to smooth out."
```

```ruby name=risks.rb
Vote = Data.define(:who, :impact, :likelihood) do
  def score = impact * likelihood
end

def report(part, votes)
  low, high = votes.map(&:score).minmax
  step = high - low >= 3 ? "discuss" : "agreed"
  puts "#{part.ljust(8)} #{low} to #{high}: #{step}"
end

report("gateway", [
         Vote.new("Ana", 3, 1), Vote.new("Bia", 3, 1),
         Vote.new("Caio", 2, 2)
       ])
report("search", [
         Vote.new("Ana", 1, 2), Vote.new("Bia", 2, 1),
         Vote.new("Caio", 3, 3)
       ])
```

```output
gateway  3 to 4: agreed
search   2 to 9: discuss
```

```notes
6 = "A wide gap between people is where the conversation starts, not a number to smooth out."
```

## incidente-sessao-risco.log

{{quiz:c4-incident-2}}

# How decisions get lost

- A decision nobody can find, or nobody knows the why of, comes back to the meeting.
- The record holds the why, business reason included, and messages carry a link to it.
- I decide when waiting starts to block, and write down what would reopen it.

## ideia.md

```md
# Four ways to lose a decision
- **Never taken**: postponed for fear of being wrong. Decide when you know enough and before teams are stuck: the last responsible moment.
- **Taken again and again**: the record says what, not why. Write the reason, including the business one (cost, time to market, users).
- **Lost in a thread**: it lives in an e-mail or a chat. Keep one record; send a link and one line, never a copy.
- **Rubber stamp**: written after the code, with a single alternative, to look decided. The alternatives and their costs are the point.
- A **revisit condition** names the fact that would make us decide again.
```

```panel
kind = "table"
title = "Symptom and repair"
header = ["Symptom", "Repair"]
rows = [
  ["same debate, third time", "add the why and a revisit condition"],
  ["two versions of the rule", "one record, links elsewhere"],
  ["team waiting for a yes", "decide with what is known now"],
]
```

## incidente-config.log

{{quiz:c5-incident-1}}

# Going deeper: what the interviewer digs into

- A fixed date makes the scope vary: I define the smallest version that meets the goal of the date, check whether its P85 fits, leave phase 2 in writing and agree on checkpoints.
- A delay midway: I warn right away, with the new range and the levers and the cost of each. The business chooses; afterwards, the retrospective looks for why the estimate was wrong.
- New people near the end rarely help: they learn on the time of those already there. The exception is someone who already knows the stuck part.
- A leadership story goes in STAR: context with numbers, my responsibility, what I did and the measured effect, not "and it worked out".

## incidente-atraso.txt

{{quiz:c4-incident-1}}

## entrevista.md

```md
# Fixed date and the right story
- Scope, deadline and people: lock one, another gives. A fixed date calls for **variable scope**.
- The restaurant with a set dinner time does not run late: it takes off the menu the dish that won't be ready in time.
- I define the minimum version that meets the goal of the date and check whether its P85 fits. Phase 2 stays in writing.
- New people at the end learn the context on the time of those already there. Exception: someone who knows the stuck part.
- A leadership story goes in **STAR** (Situation, Task, Action, Result).
- The common mistake: spending the time on the situation and ending in "and it worked out".
- In mentoring, the Result is observable: what the person started doing without you.
```

```notes
6 = "The Action goes in the 1st person: the data I gathered, the one-on-one talks, the prototype, the ADR."
```

```panel
kind = "table"
title = "A story in STAR"
header = ["Part", "Example"]
rows = [
  ["Situation", "payment events were getting lost: 3 reconciliation discrepancies in the quarter"],
  ["Task", "I was leading the decision on how to publish the events"],
  ["Action", "outbox prototype, talks with the data team, ADR with the alternatives"],
  ["Result", "zero discrepancies in two quarters; I would bring in the data team earlier"],
]
```
