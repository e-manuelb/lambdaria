+++
title = "Deep dive into your experience"
npc = "Henrik Dahl"
hello = [
  "Pick any project on your CV. I'll keep asking why.",
  "I'm not looking for the bottom. I'm looking for how deep you go.",
]
after = "Your numbers added up. Most people's don't. Go on."

[techniques.project-you-decided]
name = "Pick the project you decided"
desc = "Choose a project where the whys were yours, not the biggest one."

[techniques.numbers-that-add-up]
name = "Calls per user per day"
desc = "Before you claim a rate, check calls per user per day: 432 sign-ups a day per customer is not believable."

[techniques.order-of-magnitude]
name = "Order of magnitude"
desc = "If figures are confidential, give the range: \"hundreds of RPS\"."
+++

# The layers they dig through

- 7 layers. The first one where you lack the why is your level.
- Pick a project where you decided something, even a small one.
- Trade-off: two options, what yours cost, a business tie-breaker.
- "What would you do differently?": your decision, its cost, the fix you adopted.

## ideia.md

```md
# The visitor who points at a beam
On a site tour: "Why a steel beam?" Whoever decided explains. Whoever only signed freezes.
The deep dive goes down 7 layers, in the order on the side.
In "your part", keep "I" and "we" apart: the rest is judged in that scope, and a reference check confirms it.
Pick a project where YOU decided something, even a small one. If others decided, every why ends in someone else.
Before the interview, reread its ADRs (Architecture Decision Records): they keep the forgotten whys.
```

```notes
4 = "Prepare the first layer lacking real detail."
```

```panel
kind = "flow"
title = "What each layer measures"
steps = [
  ["Business context", "why it existed"],
  ["Architecture", "the whole system"],
  ["Your part", "you vs. the team"],
  ["Hard decision", "weighs most for senior"],
  ["Failures and limits", "your limit"],
  ["Numbers", "operated or just read"],
  ["Retrospective", "maturity: what YOU would change"],
]
```

## incidente-kafka.txt

{{quiz:c1-incident-1}}

## tradeoff.md

```md
# A trade-off has three parts
**Two options:** "Dual writes were faster, but a crash between them leaves systems out of sync. I chose CDC (Change Data Capture), reading the database log."
**The cost:** "A week of setup and a new component to operate."
**The tie-breaker:** "Billing correctness mattered more than speed."
```

```notes
4 = "Saying what the choice cost is what proves it was a choice."
```

```panel
kind = "table"
title = "Say it, and avoid it"
header = ["Part", "What to say", "Red flag"]
rows = [
  ["Options", "Two real ones", "\"Best practice\""],
  ["Cost", "Time, a component", "No cost"],
  ["Tie-breaker", "Business", "Loose tech reason"],
]
```

# Numbers that add up

- Know by heart: average and peak RPS, p99, data size, instances. If you do not, open the dashboard first.
- Average RPS = events per day / 86,400. Peak = average x the peak factor from the dashboard.
- The sanity check: RPS x 86,400 / users must be a plausible number of calls per user per day.
- Little's law: in flight = rate x time. With p99 it is a pessimistic bound, and you say so.
- Confidential? Give the order of magnitude, never an invented exact figure.

## ideia.md

```md
# Know your numbers like a truck driver
A truck driver knows his fuel use without thinking. Know yours: average and peak **RPS** (Requests Per Second, Requisições Por Segundo), p99 latency, data size, instances.
**RPS = events per day / 86,400 x peak factor.**
Sanity check: RPS x 86,400 / users = calls per user per day. It must be plausible.
**Little's law: in flight = rate x time** (L = λ x W). Multiply, never divide.
Confidential? Give the order of magnitude.
```

```notes
5 = "With the average latency it is the average. With the p99 it is the worst case: say it is pessimistic."
6 = "\"I can't share exact figures, but it's in the hundreds of requests per second, and the main table is a few terabytes.\""
```

## SanityCheck.java

```java
import java.util.Locale;

public class SanityCheck {
    static final int DAY = 86_400; // seconds

    public static void main(String[] args) {
        // "it handled 10k requests per second"
        long customers = 2_000_000;
        long perDay = 10_000L * DAY;
        System.out.println("calls/day: " + perDay);
        System.out.println("per customer/day: "
            + perDay / customers);

        // numbers you can defend: from the dashboard
        long eventsPerDay = 3_000_000;
        double avg = eventsPerDay / (double) DAY;
        double peak = avg * 5;       // peak factor
        // Little: in flight = rate x time (80 ms)
        double inFlight = peak * 0.080;
        System.out.println(String.format(Locale.ROOT,
            "avg %.1f rps, peak %.1f, in flight %.1f",
            avg, peak, inFlight));
        double atP99 = peak * 0.400; // p99: 400 ms
        System.out.println(String.format(Locale.ROOT,
            "in flight at p99: %.1f", atP99));
    }
}
```

```output
calls/day: 864000000
per customer/day: 432
avg 34.7 rps, peak 173.6, in flight 13.9
in flight at p99: 69.4
```

```notes
11 = "It is the sum the interviewer does in his head while you talk."
17 = "The peak factor comes from the dashboard, not from a guess."
```

```typescript name=sanity-check.ts
const DAY = 86_400; // seconds

// "it handled 10k requests per second"
const customers = 2_000_000;
const perDay = 10_000 * DAY;
console.log("calls/day:", perDay);
console.log("per customer/day:", perDay / customers);

// numbers you can defend: from the dashboard
const eventsPerDay = 3_000_000;
const avg = eventsPerDay / DAY;
const peak = avg * 5; // peak factor
// Little: in flight = rate x time (80 ms)
const inFlight = peak * 0.080;
console.log(`avg ${avg.toFixed(1)} rps, ` +
  `peak ${peak.toFixed(1)}, ` +
  `in flight ${inFlight.toFixed(1)}`);
const atP99 = peak * 0.400; // p99: 400 ms
console.log(`in flight at p99: ${atP99.toFixed(1)}`);
```

```output
calls/day: 864000000
per customer/day: 432
avg 34.7 rps, peak 173.6, in flight 13.9
in flight at p99: 69.4
```

```notes
7 = "It is the sum the interviewer does in his head while you talk."
12 = "The peak factor comes from the dashboard, not from a guess."
```

```python name=sanity_check.py
DAY = 86_400  # seconds

# "it handled 10k requests per second"
customers = 2_000_000
per_day = 10_000 * DAY
print("calls/day:", per_day)
print("per customer/day:", per_day // customers)

# numbers you can defend: from the dashboard
events_per_day = 3_000_000
avg = events_per_day / DAY
peak = avg * 5               # peak factor
# Little: in flight = rate x time (80 ms)
in_flight = peak * 0.080
print(f"avg {avg:.1f} rps, peak {peak:.1f}, "
      f"in flight {in_flight:.1f}")
at_p99 = peak * 0.400        # p99: 400 ms
print(f"in flight at p99: {at_p99:.1f}")
```

```output
calls/day: 864000000
per customer/day: 432
avg 34.7 rps, peak 173.6, in flight 13.9
in flight at p99: 69.4
```

```notes
7 = "It is the sum the interviewer does in his head while you talk."
12 = "The peak factor comes from the dashboard, not from a guess."
```

```go name=sanity_check.go
package main

import "fmt"

const day = 86_400 // seconds

func main() {
	// "it handled 10k requests per second"
	customers := 2_000_000
	perDay := 10_000 * day
	fmt.Println("calls/day:", perDay)
	fmt.Println("per customer/day:", perDay/customers)

	// numbers you can defend: from the dashboard
	eventsPerDay := 3_000_000
	avg := float64(eventsPerDay) / day
	peak := avg * 5 // peak factor
	// Little: in flight = rate x time (80 ms)
	inFlight := peak * 0.080
	fmt.Printf("avg %.1f rps, peak %.1f, in flight %.1f\n",
		avg, peak, inFlight)
	atP99 := peak * 0.400 // p99: 400 ms
	fmt.Printf("in flight at p99: %.1f\n", atP99)
}
```

```output
calls/day: 864000000
per customer/day: 432
avg 34.7 rps, peak 173.6, in flight 13.9
in flight at p99: 69.4
```

```notes
12 = "It is the sum the interviewer does in his head while you talk."
17 = "The peak factor comes from the dashboard, not from a guess."
```

```kotlin name=sanity_check.kt
import java.util.Locale

const val DAY = 86_400 // seconds

fun main() {
    // "it handled 10k requests per second"
    val customers = 2_000_000L
    val perDay = 10_000L * DAY
    println("calls/day: $perDay")
    println("per customer/day: ${perDay / customers}")

    // numbers you can defend: from the dashboard
    val eventsPerDay = 3_000_000L
    val avg = eventsPerDay / DAY.toDouble()
    val peak = avg * 5 // peak factor
    // Little: in flight = rate x time (80 ms)
    val inFlight = peak * 0.080
    println("avg %.1f rps, peak %.1f, in flight %.1f"
        .format(Locale.ROOT, avg, peak, inFlight))
    val atP99 = peak * 0.400 // p99: 400 ms
    println("in flight at p99: %.1f".format(Locale.ROOT, atP99))
}
```

```output
calls/day: 864000000
per customer/day: 432
avg 34.7 rps, peak 173.6, in flight 13.9
in flight at p99: 69.4
```

```notes
10 = "It is the sum the interviewer does in his head while you talk."
15 = "The peak factor comes from the dashboard, not from a guess."
```

```cpp name=sanity_check.cpp
#include <print>

constexpr int DAY = 86'400; // seconds

int main() {
    // "it handled 10k requests per second"
    constexpr long long customers = 2'000'000;
    constexpr long long per_day = 10'000LL * DAY;
    std::println("calls/day: {}", per_day);
    std::println("per customer/day: {}", per_day / customers);

    // numbers you can defend: from the dashboard
    constexpr long long events_per_day = 3'000'000;
    const double avg = static_cast<double>(events_per_day) / DAY;
    const double peak = avg * 5; // peak factor
    // Little: in flight = rate x time (80 ms)
    const double in_flight = peak * 0.080;
    std::println("avg {:.1f} rps, peak {:.1f}, in flight {:.1f}", avg, peak, in_flight);
    const double at_p99 = peak * 0.400; // p99: 400 ms
    std::println("in flight at p99: {:.1f}", at_p99);
}
```

```output
calls/day: 864000000
per customer/day: 432
avg 34.7 rps, peak 173.6, in flight 13.9
in flight at p99: 69.4
```

```notes
8 = "`LL` makes the math `long long`: do not rely on the result fitting in `int`."
10 = "It is the sum the interviewer does in his head while you talk."
15 = "The peak factor comes from the dashboard, not from a guess."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Tell the incident without burying yourself

- Tell it in order: detection, impact, mitigation, root cause with discarded hypotheses, prevention with an owner and proof.
- Mitigate first with a safe, reversible action; understand and fix for good after.
- Blameless: name the mechanism and the honest gap, not a person. If it was yours, say it.
- "We were more careful" is not prevention. A timeout, alert or test is, with proof it caught something.

## ideia.md

```md
# Tell it like a crash investigation
An air-crash investigation never stops at "pilot error". It asks what let the error through.
Five steps, in this order. Mitigation stops the bleeding. Root cause fixes it for good.
Blameless: name the mechanism and the gap (the test or alert that did not exist). If the mistake was yours, say it.
```

```panel
kind = "table"
title = "The five steps"
header = ["Step", "Example sentence"]
rows = [
  ["Detection", "\"We got paged by the error-rate alert at 9:40, about five minutes after the deploy.\""],
  ["Impact", "\"Around a third of boleto requests failed for twenty minutes.\""],
  ["Mitigation", "\"I rolled back first and investigated after, because the rollback was safe.\""],
  ["Root cause", "\"The traces showed the time was spent waiting for a connection, not in the query.\""],
  ["Prevention", "\"We added a partner-call timeout and a pool-saturation alert; it fired once since, and we caught it early.\""],
]
```

## incidente-parceiro.log

{{quiz:c3-incident-1}}

# What breaks first at 10x

- After "how many in flight", ask "what does each one hold". Holding a database connection while a partner answers sizes the pool by the partner latency.
- At 10x, in flight multiplies by 10 and passes any sensible pool. Read replicas do not help: the connections are idle, waiting.
- Fix in order: release the connection during the external call, then timeout and bulkhead, only then a pooler or replicas.

## ideia.md

```md
# Little says how many. Next: holding what?
A request that holds a connection during an external HTTP (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto) call sizes the pool by the partner latency, not the query latency.
At 10x, in flight x10 (14 to 140 average, 70 to 700 worst case). Read replicas do not help: those connections run no query, they wait.
Fix 1: short transaction only around the database, and, in Spring, `spring.jpa.open-in-view=false`.
Fix 2: timeout and bulkhead on the partner call.
Fix 3, only then: a pooler (PgBouncer) or replicas, if reads grow.
```

```notes
4 = "It keeps the persistence context, and with it the connection, until the response is written."
5 = "A bulkhead limits how many threads can be in the partner call at once."
```

```typescript name=connections.ts
// Little says how many. Next: holding what?

// A request that holds a connection during an external
// HTTP call sizes the pool by the partner latency.
// At 10x, in flight x10. Read replicas do not help.
// Fix 1: take the connection only around database work.
// Fix 2: timeout and bulkhead on the partner call.
// Fix 3, only then: a pooler or replicas.
```

```notes
6 = "In Node, make no HTTP call between `BEGIN` and `COMMIT`."
7 = "A bulkhead limits how many requests can be in the partner call at once."
```

```go name=connections.go
// Little says how many. Next: holding what?
package main

// A request that holds a connection during an external
// HTTP call sizes the pool by the partner latency.
// At 10x, in flight x10. Read replicas do not help.
// Fix 1: take the connection only around database work.
// Fix 2: timeout and bulkhead on the partner call.
// Fix 3, only then: a pooler or replicas.
```

```notes
7 = "In Go, make no HTTP call between `Begin` and `Commit`."
8 = "A bulkhead limits how many goroutines can be in the partner call at once."
```

```kotlin name=connections.kt
// Little says how many. Next: holding what?

// A request that holds a connection during an external
// HTTP call sizes the pool by the partner latency.
// At 10x, in flight x10. Read replicas do not help.
// Fix 1: take the connection only around database work.
// Fix 2: timeout and bulkhead on the partner call.
// Fix 3, only then: a pooler or replicas.
```

```notes
6 = "In Exposed, make no HTTP call inside a `transaction { }` block."
7 = "A `Semaphore` is a simple bulkhead: it caps how many calls are waiting on the partner at once."
```

```cpp name=connections.cpp
// Little says how many. Next: holding what?

// A request that holds a connection during an external
// HTTP call sizes the pool by the partner latency.
// At 10x, in flight x10. Read replicas do not help.
// Fix 1: take the connection only around database work.
// Fix 2: timeout and bulkhead on the partner call.
// Fix 3, only then: a pooler or replicas.
```

```notes
6 = "With RAII the guard returns the connection at scope end: close the scope before the HTTP call."
7 = "`std::counting_semaphore` is a simple bulkhead: it caps how many calls wait on the partner."
```

```panel
kind = "bars"
title = "Connections in use at peak (3 instances x pool 10 = 30)"
caption = "Little with 170 RPS; the p99 is a pessimistic bound."
unit = "connections"
items = [
  { label = "today, average", value = 14.0, color = "ok", text = "14" },
  { label = "today, p99", value = 70.0, color = "num", text = "70" },
  { label = "10x, average", value = 140.0, color = "erro", text = "140" },
  { label = "10x, p99", value = 700.0, color = "erro", text = "700" },
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## HeldPool.java

```java
import java.util.Locale;

public class HeldPool {
    static final double DB = 0.008;      // s of query
    static final double PARTNER = 0.072; // s waiting
    static final int POOL = 30;

    // Little: in use = rate x time HELD
    static double inUse(double rps, double w) {
        return rps * w;
    }

    public static void main(String[] args) {
        for (int x : new int[] {1, 10}) {
            double rps = 170.0 * x;
            double wide = inUse(rps, DB + PARTNER);
            double narrow = inUse(rps, DB);
            var f = "%dx, %s: ~%.1f%n";
            var r = Locale.ROOT;
            System.out.printf(r, f, x, "partner", wide);
            System.out.printf(r, f, x, "DB only", narrow);
        }
        System.out.println("pool total: " + POOL);
    }
}
```

```output
1x, partner: ~13.6
1x, DB only: ~1.4
10x, partner: ~136.0
10x, DB only: ~13.6
pool total: 30
```

```notes
16 = "W is how long the resource stays held, not how long the request takes."
```

```typescript name=held-pool.ts
const DB = 0.008;      // s of query
const PARTNER = 0.072; // s waiting
const POOL = 30;

// Little: in use = rate x time HELD
function inUse(rps: number, w: number): number {
  return rps * w;
}

for (const x of [1, 10]) {
  const rps = 170 * x;
  const wide = inUse(rps, DB + PARTNER);
  const narrow = inUse(rps, DB);
  console.log(`${x}x, partner: ~${wide.toFixed(1)}`);
  console.log(`${x}x, DB only: ~${narrow.toFixed(1)}`);
}
console.log("pool total:", POOL);
```

```output
1x, partner: ~13.6
1x, DB only: ~1.4
10x, partner: ~136.0
10x, DB only: ~13.6
pool total: 30
```

```notes
3 = "In Node, `pg.Pool` keeps the pool; its `max` option caps it, 10 by default."
12 = "W is how long the resource stays held, not how long the request takes."
```

```python name=held_pool.py
DB = 0.008       # s of query
PARTNER = 0.072  # s waiting
POOL = 30


# Little: in use = rate x time HELD
def in_use(rps, w):
    return rps * w


for x in (1, 10):
    rps = 170 * x
    wide = in_use(rps, DB + PARTNER)
    narrow = in_use(rps, DB)
    print(f"{x}x, partner: ~{wide:.1f}")
    print(f"{x}x, DB only: ~{narrow:.1f}")
print("pool total:", POOL)
```

```output
1x, partner: ~13.6
1x, DB only: ~1.4
10x, partner: ~136.0
10x, DB only: ~13.6
pool total: 30
```

```notes
7 = "W: time held, not the request."
17 = "A `Session` holds its connection until `commit`, `rollback` or `close`."
```

```go name=held_pool.go
package main

import "fmt"

const (
	db      = 0.008 // s of query
	partner = 0.072 // s waiting
	pool    = 30
)

// Little: in use = rate x time HELD
func inUse(rps, w float64) float64 {
	return rps * w
}

func main() {
	for _, x := range []int{1, 10} {
		rps := 170.0 * float64(x)
		wide := inUse(rps, db+partner)
		narrow := inUse(rps, db)
		fmt.Printf("%dx, partner: ~%.1f\n", x, wide)
		fmt.Printf("%dx, DB only: ~%.1f\n", x, narrow)
	}
	fmt.Println("pool total:", pool)
}
```

```output
1x, partner: ~13.6
1x, DB only: ~1.4
10x, partner: ~136.0
10x, DB only: ~13.6
pool total: 30
```

```notes
8 = "In Go the pool lives inside `sql.DB`; `SetMaxOpenConns` caps it."
12 = "W is how long the resource stays held, not how long the request takes."
```

```kotlin name=held_pool.kt
import java.util.Locale

const val DB = 0.008      // s of query
const val PARTNER = 0.072 // s waiting
const val POOL = 30

// Little: in use = rate x time HELD
fun inUse(rps: Double, w: Double) = rps * w

fun report(x: Int, what: String, value: Double) =
    println("%dx, %s: ~%.1f".format(Locale.ROOT, x, what, value))

fun main() {
    for (x in listOf(1, 10)) {
        val rps = 170.0 * x
        report(x, "partner", inUse(rps, DB + PARTNER))
        report(x, "DB only", inUse(rps, DB))
    }
    println("pool total: $POOL")
}
```

```output
1x, partner: ~13.6
1x, DB only: ~1.4
10x, partner: ~136.0
10x, DB only: ~13.6
pool total: 30
```

```notes
8 = "W is how long the resource stays held, not how long the request takes. `Dispatchers.IO` is where blocking calls like JDBC run."
```

```cpp name=held_pool.cpp
#include <print>
#include <string_view>

constexpr double DB = 0.008;      // s of query
constexpr double PARTNER = 0.072; // s waiting
constexpr int POOL = 30;

// Little: in use = rate x time HELD
constexpr double in_use(double rps, double w) { return rps * w; }

void report(int x, std::string_view what, double value) {
    std::println("{}x, {}: ~{:.1f}", x, what, value);
}

int main() {
    for (int x : {1, 10}) {
        const double rps = 170.0 * x;
        report(x, "partner", in_use(rps, DB + PARTNER));
        report(x, "DB only", in_use(rps, DB));
    }
    std::println("pool total: {}", POOL);
}
```

```output
1x, partner: ~13.6
1x, DB only: ~1.4
10x, partner: ~136.0
10x, DB only: ~13.6
pool total: 30
```

```notes
9 = "W is how long the resource stays held, not how long the request takes."
```

# Deeper: live data and proving it was you

- Dual write is fast but diverges silently. CDC does not touch legacy code but couples to the old schema. Outbox gives a clean contract but changes the write path.
- Reconcile with production data against a cutover rule agreed beforehand. Rolling back a route is a flag; rolling back data needs reverse sync.
- A stopped CDC connector makes the replication slot hold the WAL and fill the primary disk.
- To prove "I cut p99 by 60%": metric, load, cause. Compare under the same load and add a mechanism metric.

## migracao.md

```md
# Moving live data
**Dual write:** code writes to old and new. Fast, but a failure between the two writes diverges silently.
**CDC:** reads the **WAL** (Write-Ahead Log, Log de Escrita Antecipada) and publishes each row change. Backfill once, CDC for what changes after.
**Outbox:** the business row and an event row in one transaction; another process relays it.
Before cutover, reconcile with production data (counts per day, hash of key fields) against a rule agreed beforehand: "two weeks with no unexplained divergence".
Rolling back the route is a flag. Rolling back data is not: keep reverse sync running for a while.
```

```notes
3 = "Debezium has the Outbox Event Router: it reads the outbox table by CDC and joins the two."
```

```panel
kind = "table"
title = "Three ways to carry changes"
header = ["Technique", "Gains", "Pays"]
rows = [
  ["Dual write", "Fast to build", "Silent divergence on failure"],
  ["CDC", "Legacy code untouched", "One more component; coupled to the old schema (contain it with a translation layer)"],
  ["Outbox", "Domain event with a clear contract", "Changes the source write path"],
]
```

## incidente-slot.log

{{quiz:c5-incident-1}}

## prova-p99.md

```md
# "You cut p99 by 60%". Prove it.
**Say it:** "p99 from 900 to 350 ms at the same ~170 RPS peak, two weeks before and after."
**Prove the cause:** a canary on one instance, compared with the others under the same load. Add a mechanism metric: queries per request fell from ~40 to 2.
**Cost of the fix:** a fetch join cannot paginate in SQL, so two queries: ids first, then fetch.
**What did not improve:** p50 barely moved, dominated by the network. Say so.
```

```notes
2 = "The numbers are from the fictional example: use only yours, the ones you can show."
4 = "Details live in the ORM (Object-Relational Mapping, Mapeamento Objeto-Relacional), JPA and N+1 lesson."
```
