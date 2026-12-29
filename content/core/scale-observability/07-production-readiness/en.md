+++
title = "Production readiness"
npc = "Inspector Rosalva Vistoria"
hello = [
  "Clipboard in hand. Nobody opens the plant before I read every line.",
  "I do not ask if it works. I ask what happens the day it does not.",
]
after = "A launch is not the day the code is done. It is the day the questions have answers."

[techniques.review-before-launch]
name = "Review before launch"
desc = "Run a checklist across stability, scalability, fault tolerance, catastrophe preparedness, monitoring and documentation; every gap gets an owner and a verdict, and what can cost the whole service blocks the launch."

[techniques.survive-losing-one]
name = "Survive losing one"
desc = "Size a layer so that n - 1 instances carry the peak, because the survivors of a failure inherit its traffic and the same defect."

[techniques.bound-every-result]
name = "Bound every result"
desc = "Put a limit in the query and a hard maximum on what the caller may ask; fetch one row more to tell whether there is a next page."

[[further_reading]]
title = "Production-Ready Microservices"
author = "Susan J. Fowler"

[[further_reading]]
title = "Release It!"
author = "Michael T. Nygard"
+++

# The review before going live

- A readiness review asks six questions before real traffic: stable, scalable, fault tolerant, disaster-ready, watched, documented.
- It checks that each technique exists for this service, with evidence.
- Every gap gets an owner and a verdict: ready, ready with a dated action, or blocks the launch.

## idea.md

```md
# The review before going live
- A **production-readiness review** is a checklist run before a service takes real traffic.
- Six areas: **stability**, **scalability**, **fault tolerance**, **catastrophe preparedness**, **monitoring**, **documentation**.
- The review checks that the techniques you know exist for this service, with evidence: a test, a dashboard, a link.
- Each finding gets an owner and a verdict: ready, ready with a dated action, or **blocks the launch**.
- A gap that can cost the whole service (the data, the availability) blocks. A gap that only costs convenience gets a date.
```

```notes
4 = "Timeouts and breakers were Resilience; the SLO and burn alert, Reliability. Here we only ask if they exist."
6 = "Ask what the worst outcome is, not how hard the fix is."
```

```panel
kind = "table"
title = "The six areas"
caption = "Question and evidence."
header = ["Area", "Question", "Evidence"]
rows = [
  ["stability", "Can a bad deploy be undone in minutes?", "a rollback tried in staging"],
  ["scalability", "What limit do we hit first when load doubles?", "a load test result"],
  ["fault tolerance", "What happens when each dependency is down?", "a fallback per dependency"],
  ["catastrophe preparedness", "What if we lose the data or a whole site?", "a restore tried this quarter"],
  ["monitoring", "Would we know before the customer?", "a symptom alert with a runbook"],
  ["documentation", "Could a newcomer handle the page at 3 a.m.?", "owners, runbook, diagram"],
]
```

## incident-review.txt

{{quiz:c1-incident-1}}

# One falls, the rest follow

- A chain reaction happens inside one layer of identical instances: one dies, the others take its traffic and die too.
- Every copy carries the same defect, so what killed one is waiting for the rest.
- I size for losing one: with n instances, n - 1 must carry the peak.

## idea.md

```md
# One falls, the rest follow
- **Chain reaction**: in a layer of identical instances, one fails, the survivors take its traffic, and each moves closer to the limit that killed it.
- The copies share the same defect (a leak, a slow query, a lock). More load makes it trigger sooner.
- **Cascading failure** goes across layers: a failing layer pushes errors and waiting up to its callers, like the stuck threads in Resilience.
- The two feed each other: slow survivors make callers wait, and callers' pools fill.
- **Size for losing one**: with n instances of capacity c, the layer survives a loss only if (n - 1) × c covers the peak.
- Past that point, shed load (a 503) instead of trying to serve everyone.
```

```notes
3 = "The same code in every copy is what makes the failure correlated: it is not bad luck."
7 = "Bounded queue and 503, from Resilience: refuse the excess."
```

```panel
kind = "flow"
title = "A chain reaction"
steps = [
  "one instance dies",
  "load moves to the survivors",
  "survivors pass the limit",
  "next instance dies",
  "layer is gone",
]
```

## Chain.java

```java
public class Chain {
    static final int CAP = 100; // req/s per instance

    static void lose(int n, int peak) {
        int share = peak / (n - 1);
        System.out.printf("%d instances, peak %d: %d each%n",
            n, peak, share);
        System.out.println(share <= CAP
            ? "  survivors hold"
            : "  survivors fall: none left");
    }

    public static void main(String[] args) {
        lose(4, 280);
        lose(4, 340);
        for (int n = 2; n <= 5; n++)
            System.out.printf("n=%d carries %d after one loss%n",
                n, (n - 1) * CAP);
    }
}
```

```output
4 instances, peak 280: 93 each
  survivors hold
4 instances, peak 340: 113 each
  survivors fall: none left
n=2 carries 100 after one loss
n=3 carries 200 after one loss
n=4 carries 300 after one loss
n=5 carries 400 after one loss
```

```notes
5 = "With one instance gone, n - 1 share the peak."
10 = "Above the capacity, the survivors fall together, not one by one."
```

```python name=chain.py
CAP = 100  # req/s per instance


def lose(n: int, peak: int) -> None:
    share = peak // (n - 1)
    print(f"{n} instances, peak {peak}: {share} each")
    print("  survivors hold" if share <= CAP
          else "  survivors fall: none left")


lose(4, 280)
lose(4, 340)
for n in range(2, 6):
    print(f"n={n} carries {(n - 1) * CAP} after one loss")
```

```output
4 instances, peak 280: 93 each
  survivors hold
4 instances, peak 340: 113 each
  survivors fall: none left
n=2 carries 100 after one loss
n=3 carries 200 after one loss
n=4 carries 300 after one loss
n=5 carries 400 after one loss
```

```notes
5 = "With one instance gone, n - 1 share the peak."
7 = "Above the capacity, the survivors fall together, not one by one."
```

```go name=chain.go
package main

import "fmt"

const capacity = 100 // req/s per instance

func lose(n, peak int) {
	share := peak / (n - 1)
	fmt.Printf("%d instances, peak %d: %d each\n", n, peak, share)
	if share <= capacity {
		fmt.Println("  survivors hold")
	} else {
		fmt.Println("  survivors fall: none left")
	}
}

func main() {
	lose(4, 280)
	lose(4, 340)
	for n := 2; n <= 5; n++ {
		fmt.Printf("n=%d carries %d after one loss\n", n, (n-1)*capacity)
	}
}
```

```output
4 instances, peak 280: 93 each
  survivors hold
4 instances, peak 340: 113 each
  survivors fall: none left
n=2 carries 100 after one loss
n=3 carries 200 after one loss
n=4 carries 300 after one loss
n=5 carries 400 after one loss
```

```notes
8 = "With one instance gone, n - 1 share the peak."
10 = "Above the capacity, the survivors fall together, not one by one."
```

```typescript name=chain.ts
const CAP = 100; // req/s per instance

function lose(n: number, peak: number): void {
  const share = Math.floor(peak / (n - 1));
  console.log(`${n} instances, peak ${peak}: ${share} each`);
  console.log(share <= CAP
    ? "  survivors hold"
    : "  survivors fall: none left");
}

lose(4, 280);
lose(4, 340);
for (let n = 2; n <= 5; n++) {
  console.log(`n=${n} carries ${(n - 1) * CAP} after one loss`);
}
```

```output
4 instances, peak 280: 93 each
  survivors hold
4 instances, peak 340: 113 each
  survivors fall: none left
n=2 carries 100 after one loss
n=3 carries 200 after one loss
n=4 carries 300 after one loss
n=5 carries 400 after one loss
```

```notes
4 = "With one instance gone, n - 1 share the peak."
8 = "Above the capacity, the survivors fall together, not one by one."
```

```kotlin name=chain.kt
const val CAP = 100 // req/s per instance

fun lose(n: Int, peak: Int) {
    val share = peak / (n - 1)
    println("$n instances, peak $peak: $share each")
    println(
        if (share <= CAP) "  survivors hold"
        else "  survivors fall: none left"
    )
}

fun main() {
    lose(4, 280)
    lose(4, 340)
    for (n in 2..5) {
        println("n=$n carries ${(n - 1) * CAP} after one loss")
    }
}
```

```output
4 instances, peak 280: 93 each
  survivors hold
4 instances, peak 340: 113 each
  survivors fall: none left
n=2 carries 100 after one loss
n=3 carries 200 after one loss
n=4 carries 300 after one loss
n=5 carries 400 after one loss
```

```notes
4 = "With one instance gone, n - 1 share the peak."
7 = "Above the capacity, the survivors fall together, not one by one."
```

```php name=chain.php
<?php

declare(strict_types=1);

const LIMIT = 100; // req/s per instance

function lose(int $n, int $peak): void
{
    $share = intdiv($peak, $n - 1);
    printf("%d instances, peak %d: %d each\n", $n, $peak, $share);
    echo $share <= LIMIT
        ? "  survivors hold\n"
        : "  survivors fall: none left\n";
}

lose(4, 280);
lose(4, 340);
for ($n = 2; $n <= 5; $n++) {
    printf("n=%d carries %d after one loss\n", $n, ($n - 1) * LIMIT);
}
```

```output
4 instances, peak 280: 93 each
  survivors hold
4 instances, peak 340: 113 each
  survivors fall: none left
n=2 carries 100 after one loss
n=3 carries 200 after one loss
n=4 carries 300 after one loss
n=5 carries 400 after one loss
```

```notes
9 = "One gone, n - 1 share the peak."
13 = "Above that, they fall together."
```


## trap-sizing.java

{{quiz:c2-trap-1}}

## incident-consumers.log

{{quiz:c2-incident-1}}

# Results with no limit

- An unbounded result set is a query or API that returns everything that matches. It works until the table grows.
- The cost lives in the data: memory, database time, network bytes.
- I limit the query, cap what the caller may ask, and fetch one row more to know if there is a next page.

## idea.md

```md
# Every result needs a ceiling
- **Unbounded result set**: a query or an API that returns everything that matches. With 50 rows in test it is fine. With 5 million in production it is an outage.
- It fails slowly: the code stays, the table grows, and one day memory, time or network runs out.
- Put a **ceiling** in the query and a hard maximum on what the caller may ask.
- Fetch one row more than the limit. If it arrives, say there is more instead of cutting the list silently.
- Large exports become a background job that writes in chunks.
- **Self-denial** is the same mistake with traffic: a message to every customer at once is a peak you invited. Stagger it.
```

```notes
4 = "The maximum lives on the server."
5 = "Counting the whole table is itself an expensive query."
```

```panel
kind = "table"
title = "Where the ceiling goes"
caption = "Each layer has its own."
header = ["Layer", "Ceiling"]
rows = [
  ["query", "limit, stable order"],
  ["API", "a maximum page size"],
  ["batch job", "a chunk size"],
  ["export", "background job"],
]
```

## Page.java

```java
import java.util.Locale;

public class Page {
    static final int MAX = 100;
    static final int ROW = 2_000; // bytes, illustrative

    static long fetched(long table, boolean capped) {
        return capped ? Math.min(table, MAX + 1) : table;
    }

    static long kb(long rows) {
        return rows * ROW / 1000;
    }

    public static void main(String[] args) {
        Locale.setDefault(Locale.US);
        for (long t : new long[] {50, 20_000, 5_000_000}) {
            System.out.printf("table %,d: open %,d KB%n",
                t, kb(fetched(t, false)));
            System.out.printf("  capped %,d KB, more=%b%n",
                kb(fetched(t, true)), t > MAX);
        }
    }
}
```

```output
table 50: open 100 KB
  capped 100 KB, more=false
table 20,000: open 40,000 KB
  capped 202 KB, more=true
table 5,000,000: open 10,000,000 KB
  capped 202 KB, more=true
```

```notes
8 = "MAX + 1: the extra row only proves there is more. It is not shown to the caller."
```

```python name=page.py
MAX = 100
ROW = 2_000  # bytes, illustrative
SEPARATOR = ","


def fetched(table: int, capped: bool) -> int:
    if capped and table > MAX:
        return MAX + 1
    return table


def kb(rows: int) -> int:
    return rows * ROW // 1000


def grouped(value: int) -> str:
    return f"{value:,}".replace(",", SEPARATOR)


for t in (50, 20_000, 5_000_000):
    everything = grouped(kb(fetched(t, False)))
    print(f"table {grouped(t)}: open {everything} KB")
    limited = grouped(kb(fetched(t, True)))
    print(f"  capped {limited} KB, more={t > MAX}")
```

```output
table 50: open 100 KB
  capped 100 KB, more=False
table 20,000: open 40,000 KB
  capped 202 KB, more=True
table 5,000,000: open 10,000,000 KB
  capped 202 KB, more=True
```

```notes
8 = "MAX + 1: the extra row only proves there is more. It is not shown to the caller."
```

```go name=page.go
package main

import (
	"fmt"
	"strconv"
)

const (
	maxRows   = 100
	rowSize   = 2_000 // bytes, illustrative
	separator = ","
)

func fetched(table int, capped bool) int {
	if capped && table > maxRows {
		return maxRows + 1
	}
	return table
}

func kb(rows int) int { return rows * rowSize / 1000 }

// fmt has no thousands separator
func grouped(n int) string {
	s := strconv.Itoa(n)
	for i := len(s) - 3; i > 0; i -= 3 {
		s = s[:i] + separator + s[i:]
	}
	return s
}

func main() {
	for _, t := range []int{50, 20_000, 5_000_000} {
		everything := grouped(kb(fetched(t, false)))
		fmt.Printf("table %s: open %s KB\n", grouped(t), everything)
		limited := grouped(kb(fetched(t, true)))
		fmt.Printf("  capped %s KB, more=%t\n", limited, t > maxRows)
	}
}
```

```output
table 50: open 100 KB
  capped 100 KB, more=false
table 20,000: open 40,000 KB
  capped 202 KB, more=true
table 5,000,000: open 10,000,000 KB
  capped 202 KB, more=true
```

```notes
16 = "maxRows + 1: the extra row only proves there is more. It is not shown to the caller."
```

```typescript name=page.ts
const MAX = 100;
const ROW = 2_000; // bytes, illustrative
const grouped = new Intl.NumberFormat("en-US");

function fetched(table: number, capped: boolean): number {
  return capped ? Math.min(table, MAX + 1) : table;
}

function kb(rows: number): string {
  return grouped.format(Math.floor(rows * ROW / 1000));
}

for (const t of [50, 20_000, 5_000_000]) {
  const everything = kb(fetched(t, false));
  console.log(`table ${grouped.format(t)}: open ${everything} KB`);
  const limited = kb(fetched(t, true));
  console.log(`  capped ${limited} KB, more=${t > MAX}`);
}
```

```output
table 50: open 100 KB
  capped 100 KB, more=false
table 20,000: open 40,000 KB
  capped 202 KB, more=true
table 5,000,000: open 10,000,000 KB
  capped 202 KB, more=true
```

```notes
6 = "MAX + 1: the extra row only proves there is more. It is not shown to the caller."
```

```kotlin name=page.kt
import java.util.Locale

const val MAX = 100L
const val ROW = 2_000L // bytes, illustrative

fun fetched(table: Long, capped: Boolean): Long =
    if (capped) minOf(table, MAX + 1) else table

fun kb(rows: Long): Long = rows * ROW / 1000

fun Long.grouped(): String = "%,d".format(Locale.US, this)

fun main() {
    for (t in longArrayOf(50, 20_000, 5_000_000)) {
        val everything = kb(fetched(t, false)).grouped()
        println("table ${t.grouped()}: open $everything KB")
        val limited = kb(fetched(t, true)).grouped()
        println("  capped $limited KB, more=${t > MAX}")
    }
}
```

```output
table 50: open 100 KB
  capped 100 KB, more=false
table 20,000: open 40,000 KB
  capped 202 KB, more=true
table 5,000,000: open 10,000,000 KB
  capped 202 KB, more=true
```

```notes
7 = "MAX + 1: the extra row only proves there is more. It is never shown."
```

```php name=page.php
<?php

declare(strict_types=1);

const MAX = 100;
const ROW = 2_000; // bytes, illustrative

function fetched(int $table, bool $capped): int
{
    return $capped ? min($table, MAX + 1) : $table;
}

function kbs(int $rows): string
{
    return number_format(intdiv($rows * ROW, 1000));
}

foreach ([50, 20_000, 5_000_000] as $t) {
    printf("table %s: open %s KB\n",
        number_format($t), kbs(fetched($t, false)));
    printf("  capped %s KB, more=%s\n",
        kbs(fetched($t, true)), $t > MAX ? 'true' : 'false');
}
```

```output
table 50: open 100 KB
  capped 100 KB, more=false
table 20,000: open 40,000 KB
  capped 202 KB, more=true
table 5,000,000: open 10,000,000 KB
  capped 202 KB, more=true
```

```notes
10 = "The extra row only proves there is more."
```


## trap-all-rows.java

{{quiz:c3-trap-1}}

## incident-export.log

{{quiz:c3-incident-1}}

# Going deeper: the part teams skip

- A backup nobody restored is a hope. Disaster readiness is a drill that measures time and lost data.
- Two numbers frame it: RPO, how much data I may lose, and RTO, how long I may be down.
- Monitoring and documentation count in the review: every page has a runbook and an owner who answers.

## idea.md

```md
# Prepared for the day it breaks
- **RPO** (recovery point objective): how much recent data the business accepts to lose, measured in time. **RTO** (recovery time objective): how long it accepts to be down.
- A nightly backup means an RPO of up to a day. If the business wants minutes, the design changes (replication), not the schedule.
- A backup is proven only by a **restore drill**: restore into a clean place, time it, check the data. The measured time is your real RTO.
- Monitoring in the review: a symptom alert for each promise to the user, and every page with a runbook and an owner who answers.
- Documentation in the review: who owns the service, what it depends on, how to roll back, who to call. It lives next to the code and has a review date.
```

```notes
3 = "Replication and backup are different tools: a replica copies a mistake too."
```

## incident-drill.txt

{{quiz:c4-incident-1}}
