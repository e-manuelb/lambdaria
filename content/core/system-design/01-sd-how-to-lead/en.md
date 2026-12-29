+++
title = "How to lead a system design interview"
npc = "Architect Laudelina Prancheta"
hello = [
  "In this city under construction, nobody raises a wall without talking to the owner.",
  "Before the blueprint: how many live here, what's the budget, what can't be missing?",
]
after = "Now you lead the tour. Every building in the Metropolis starts this way."

[techniques.requirement-as-number]
name = "Requirement becomes a number"
desc = "Each quality gets a measurable target (p99 under 100 ms, 99.99% uptime), and that target decides the design."

[techniques.size-for-peak]
name = "Size for the peak"
desc = "Users × actions ÷ 86,400 gives the average; multiply by the peak factor and size for that, with N+1 headroom."

[techniques.justified-component]
name = "Each piece for a number"
desc = "First the simple end-to-end design; a cache, queue or replica only comes in to solve a number you computed."
+++

# You lead

- I announce the agenda and lead: requirements, numbers, API and data, end-to-end design, deep dive and wrap-up.
- I pick 3 or 4 actions, confirm with the interviewer and say what is out of scope.
- Each quality becomes a number, and each extra nine divides the downtime by 10.

## ideia.md

```md
# You lead
I open like this: "Before I design anything, I'd like to clarify the scope and the scale."
Agenda: requirements, numbers, API and data, design, 1 or 2 hard parts, wrap-up.
- **Scope**: 3 or 4 actions. The rest is out of scope, said out loud.
- **Quality = number**, the **SLO** (Service Level Objective) target: p99 under 100 ms, 99.99% uptime.
- The question that pays off most: "consistency or availability?" A feed 2 s late is fine; a balance is not.
```

```notes
4 = "Saying out of scope out loud is maturity, not laziness."
5 = "p99: 99 out of every 100 requests are faster than this."
```

```panel
kind = "flow"
title = "The 45 minutes"
caption = "If they pull you into a topic, follow and then return to the agenda."
steps = [
  "Requirements",
  "Numbers",
  "API and data",
  "Design",
  "Deep dive",
  "Wrap up",
]
```

```panel
kind = "list"
title = "Questions for the first 5 minutes"
items = [
  "Who are the users and the 3 core actions?",
  "Read:write ratio? Peak vs average?",
  "How big is one item, and how long do we keep it?",
  "Target p99 and availability?",
  "Is stale data acceptable? For how long?",
]
```

## Nines.java

```java
public class Nines {
    // minutes of downtime for an SLO target
    static double downtime(double slo, int minutes) {
        return minutes * (1 - slo);
    }

    static String readable(double min) {
        if (min >= 60) return String.format(
            java.util.Locale.ROOT, "%.1f h", min / 60);
        if (min >= 1) return String.format(
            java.util.Locale.ROOT, "%.1f min", min);
        return Math.round(min * 60) + " s";
    }

    public static void main(String[] args) {
        double[] slo = {0.99, 0.999, 0.9999, 0.99999};
        String[] name =
            {"99%", "99.9%", "99.99%", "99.999%"};
        String[] requires = {"automatic restart",
            "redundancy", "multiple zones",
            "multiple regions"};
        for (int i = 0; i < slo.length; i++)
            System.out.println(name[i] + ": "
                + readable(downtime(slo[i], 43_200))
                + "/month, "
                + readable(downtime(slo[i], 525_600))
                + "/year, " + requires[i]);
    }
}
```

```output
99%: 7.2 h/month, 87.6 h/year, automatic restart
99.9%: 43.2 min/month, 8.8 h/year, redundancy
99.99%: 4.3 min/month, 52.6 min/year, multiple zones
99.999%: 26 s/month, 5.3 min/year, multiple regions
```

```notes
4 = "Downtime comes from the unavailable fraction, 1 - slo."
```

```python name=nines.py
# minutes of downtime for an SLO target
def downtime(slo: float, minutes: int) -> float:
    return minutes * (1 - slo)


def readable(minutes: float) -> str:
    if minutes >= 60:
        return f"{minutes / 60:.1f} h"
    if minutes >= 1:
        return f"{minutes:.1f} min"
    return f"{round(minutes * 60)} s"


targets = [
    ("99%", 0.99, "automatic restart"),
    ("99.9%", 0.999, "redundancy"),
    ("99.99%", 0.9999, "multiple zones"),
    ("99.999%", 0.99999, "multiple regions"),
]
for name, slo, requires in targets:
    month = readable(downtime(slo, 43_200))
    year = readable(downtime(slo, 525_600))
    print(f"{name}: {month}/month, {year}/year, {requires}")
```

```output
99%: 7.2 h/month, 87.6 h/year, automatic restart
99.9%: 43.2 min/month, 8.8 h/year, redundancy
99.99%: 4.3 min/month, 52.6 min/year, multiple zones
99.999%: 26 s/month, 5.3 min/year, multiple regions
```

```notes
3 = "Downtime comes from the unavailable fraction, 1 - slo."
```

```kotlin name=nines.kt
import java.util.Locale
import kotlin.math.roundToInt

// minutes of downtime for an SLO target
fun downtime(slo: Double, minutes: Int) =
    minutes * (1 - slo)

fun readable(min: Double) = when {
    min >= 60 -> "%.1f h".format(Locale.ROOT, min / 60)
    min >= 1 -> "%.1f min".format(Locale.ROOT, min)
    else -> "${(min * 60).roundToInt()} s"
}

fun main() {
    val targets = listOf(
        Triple("99%", 0.99, "automatic restart"),
        Triple("99.9%", 0.999, "redundancy"),
        Triple("99.99%", 0.9999, "multiple zones"),
        Triple("99.999%", 0.99999, "multiple regions"),
    )
    for ((name, slo, requires) in targets) {
        val month = readable(downtime(slo, 43_200))
        val year = readable(downtime(slo, 525_600))
        println("$name: $month/month, " +
            "$year/year, $requires")
    }
}
```

```output
99%: 7.2 h/month, 87.6 h/year, automatic restart
99.9%: 43.2 min/month, 8.8 h/year, redundancy
99.99%: 4.3 min/month, 52.6 min/year, multiple zones
99.999%: 26 s/month, 5.3 min/year, multiple regions
```

```notes
6 = "Downtime comes from the unavailable fraction, 1 - slo."
```

```go name=nines.go
package main

import (
	"fmt"
	"math"
)

// minutes of downtime for an SLO target
func downtime(slo, minutes float64) float64 {
	return minutes * (1 - slo)
}

func readable(min float64) string {
	switch {
	case min >= 60:
		return fmt.Sprintf("%.1f h", min/60)
	case min >= 1:
		return fmt.Sprintf("%.1f min", min)
	}
	return fmt.Sprintf("%.0f s", math.Round(min*60))
}

func main() {
	slos := []float64{0.99, 0.999, 0.9999, 0.99999}
	names := []string{"99%", "99.9%", "99.99%", "99.999%"}
	needs := []string{"automatic restart",
		"redundancy", "multiple zones",
		"multiple regions"}
	for i, slo := range slos {
		fmt.Println(names[i] + ": " +
			readable(downtime(slo, 43_200)) +
			"/month, " +
			readable(downtime(slo, 525_600)) +
			"/year, " + needs[i])
	}
}
```

```output
99%: 7.2 h/month, 87.6 h/year, automatic restart
99.9%: 43.2 min/month, 8.8 h/year, redundancy
99.99%: 4.3 min/month, 52.6 min/year, multiple zones
99.999%: 26 s/month, 5.3 min/year, multiple regions
```

```notes
10 = "Downtime comes from the unavailable fraction, 1 - slo."
```

```typescript name=nines.ts
// minutes of downtime for an SLO target
const downtime = (slo: number, minutes: number) => minutes * (1 - slo);

function readable(min: number): string {
  if (min >= 60) return `${(min / 60).toFixed(1)} h`;
  if (min >= 1) return `${min.toFixed(1)} min`;
  return `${Math.round(min * 60)} s`;
}

const targets = [
  ["99%", 0.99, "automatic restart"],
  ["99.9%", 0.999, "redundancy"],
  ["99.99%", 0.9999, "multiple zones"],
  ["99.999%", 0.99999, "multiple regions"],
] as const;

for (const [name, slo, requires] of targets) {
  const month = readable(downtime(slo, 43_200));
  const year = readable(downtime(slo, 525_600));
  console.log(`${name}: ${month}/month, ${year}/year, ${requires}`);
}
```

```output
99%: 7.2 h/month, 87.6 h/year, automatic restart
99.9%: 43.2 min/month, 8.8 h/year, redundancy
99.99%: 4.3 min/month, 52.6 min/year, multiple zones
99.999%: 26 s/month, 5.3 min/year, multiple regions
```

```notes
2 = "Downtime comes from the unavailable fraction, 1 - slo."
```

```ruby name=nines.rb
# minutes of downtime for an SLO target
def downtime(slo, minutes) = minutes * (1 - slo)

def readable(minutes)
  return format("%.1f h", minutes / 60) if minutes >= 60
  return format("%.1f min", minutes) if minutes >= 1

  "#{(minutes * 60).round} s"
end

targets = [
  ["99%", 0.99, "automatic restart"],
  ["99.9%", 0.999, "redundancy"],
  ["99.99%", 0.9999, "multiple zones"],
  ["99.999%", 0.99999, "multiple regions"]
]
targets.each do |name, slo, requires|
  month = readable(downtime(slo, 43_200))
  year = readable(downtime(slo, 525_600))
  puts "#{name}: #{month}/month, #{year}/year, #{requires}"
end
```

```output
99%: 7.2 h/month, 87.6 h/year, automatic restart
99.9%: 43.2 min/month, 8.8 h/year, redundancy
99.99%: 4.3 min/month, 52.6 min/year, multiple zones
99.999%: 26 s/month, 5.3 min/year, multiple regions
```

```notes
2 = "Downtime comes from the unavailable fraction, 1 - slo."
```

```csharp name=nines.cs
using System.Globalization;

var invariant = CultureInfo.InvariantCulture;

// minutes of downtime for an SLO target
double Downtime(double slo, int minutes) => minutes * (1 - slo);

string Readable(double min) => min switch
{
    >= 60 => string.Create(invariant, $"{min / 60:F1} h"),
    >= 1 => string.Create(invariant, $"{min:F1} min"),
    _ => string.Create(invariant, $"{Math.Round(min * 60):F0} s"),
};

(string Name, double Slo, string Requires)[] targets =
[
    ("99%", 0.99, "automatic restart"),
    ("99.9%", 0.999, "redundancy"),
    ("99.99%", 0.9999, "multiple zones"),
    ("99.999%", 0.99999, "multiple regions"),
];
foreach (var (name, slo, requires) in targets)
{
    var month = Readable(Downtime(slo, 43_200));
    var year = Readable(Downtime(slo, 525_600));
    Console.WriteLine($"{name}: {month}/month, {year}/year, {requires}");
}
```

```output
99%: 7.2 h/month, 87.6 h/year, automatic restart
99.9%: 43.2 min/month, 8.8 h/year, redundancy
99.99%: 4.3 min/month, 52.6 min/year, multiple zones
99.999%: 26 s/month, 5.3 min/year, multiple regions
```

```notes
6 = "Downtime comes from the unavailable fraction, 1 - slo."
```

```php name=nines.php
<?php

declare(strict_types=1);

// minutes of downtime for an SLO target
function downtime(float $slo, int $minutes): float
{
    return $minutes * (1 - $slo);
}

function readable(float $min): string
{
    return match (true) {
        $min >= 60 => sprintf('%.1f h', $min / 60),
        $min >= 1 => sprintf('%.1f min', $min),
        default => sprintf('%.0f s', $min * 60),
    };
}

$targets = [
    ['99%', 0.99, 'automatic restart'],
    ['99.9%', 0.999, 'redundancy'],
    ['99.99%', 0.9999, 'multiple zones'],
    ['99.999%', 0.99999, 'multiple regions'],
];
foreach ($targets as [$name, $slo, $requires]) {
    $month = readable(downtime($slo, 43_200));
    $year = readable(downtime($slo, 525_600));
    echo "$name: $month/month, $year/year, $requires\n";
}
```

```output
99%: 7.2 h/month, 87.6 h/year, automatic restart
99.9%: 43.2 min/month, 8.8 h/year, redundancy
99.99%: 4.3 min/month, 52.6 min/year, multiple zones
99.999%: 26 s/month, 5.3 min/year, multiple regions
```

```notes
8 = "Downtime comes from the unavailable fraction, 1 - slo."
```

## incidente-entrevista.txt

{{quiz:c1-incident-1}}

# Numbers that become decisions

- There are five calculations: average, peak, read:write, disk and bandwidth. I size for the peak, not the average.
- I round without fear and draw one conclusion from each number.
- Machines = peak ÷ measured capacity, plus one (N+1) in at least two zones.

## ideia.md

```md
# Five calculations, each with a conclusion
1. **DAU** (Daily Active Users) × actions ÷ 86,400 = average per second.
2. Average × peak factor = the **RPS** (Requests Per Second) I size for.
3. Read:write: which path rules.
4. Disk = writes × size × retention × replicas.
5. Bandwidth = peak reads × response size.
I round: 86,400 ≈ 100 thousand is off by about 16% upward, headroom on purpose. A number without a conclusion is wasted time.
```

```notes
3 = "QPS (Queries Per Second) is a synonym. Nobody sizes for the average: traffic has a peak hour, like 9 am and Black Friday."
```

## Estimate.java

```java
import java.util.Locale;

public class Estimate {
    static final double DAY = 86_400; // seconds

    static long perSec(double perDay, int peak) {
        return Math.round(perDay / DAY * peak);
    }

    public static void main(String[] args) {
        double dau = 10_000_000;
        double reads = dau * 10;      // per day
        double writes = dau * 0.1;    // per day
        int peak = 3;

        System.out.println("reads/s: "
            + perSec(reads, 1) + " average, "
            + perSec(reads, peak) + " peak");
        System.out.println("writes/s: "
            + perSec(writes, 1) + " average, "
            + perSec(writes, peak) + " peak");
        System.out.printf(Locale.ROOT,
            "read:write = %.0f:1%n",
            reads / writes);

        // 500 bytes, 5 years, 3 replicas
        double bytes = writes * 500 * 365 * 5;
        System.out.printf(Locale.ROOT,
            "disk: %.1f TB%n", bytes * 3 / 1e12);
        System.out.println("conclusion: reads rule;"
            + " cache in front");
    }
}
```

```output
reads/s: 1157 average, 3472 peak
writes/s: 12 average, 35 peak
read:write = 100:1
disk: 2.7 TB
conclusion: reads rule; cache in front
```

```notes
18 = "Size for this number."
27 = "Only writes accumulate; reads take no disk."
```

```python name=estimate.py
DAY = 86_400  # seconds


def per_sec(per_day: float, peak: int = 1) -> int:
    return round(per_day / DAY * peak)


dau = 10_000_000
reads = dau * 10      # per day
writes = dau // 10    # per day
peak = 3

print(f"reads/s: {per_sec(reads)} average, "
      f"{per_sec(reads, peak)} peak")
print(f"writes/s: {per_sec(writes)} average, "
      f"{per_sec(writes, peak)} peak")
print(f"read:write = {reads / writes:.0f}:1")

# 500 bytes, 5 years, 3 replicas
size = writes * 500 * 365 * 5
print(f"disk: {size * 3 / 1e12:.1f} TB")
print("conclusion: reads rule; cache in front")
```

```output
reads/s: 1157 average, 3472 peak
writes/s: 12 average, 35 peak
read:write = 100:1
disk: 2.7 TB
conclusion: reads rule; cache in front
```

```notes
5 = "Size for this number."
20 = "Only writes accumulate; reads take no disk."
```

```kotlin name=estimate.kt
import java.util.Locale
import kotlin.math.roundToLong

const val DAY = 86_400.0 // seconds

fun perSec(perDay: Double, peak: Int = 1) =
    (perDay / DAY * peak).roundToLong()

fun main() {
    val dau = 10_000_000.0
    val reads = dau * 10   // per day
    val writes = dau * 0.1  // per day
    val peak = 3

    println("reads/s: ${perSec(reads)} average, " +
        "${perSec(reads, peak)} peak")
    println("writes/s: ${perSec(writes)} average, " +
        "${perSec(writes, peak)} peak")
    val ratio = reads / writes
    println("read:write = %.0f:1".format(Locale.ROOT, ratio))

    // 500 bytes, 5 years, 3 replicas
    val bytes = writes * 500 * 365 * 5
    println("disk: %.1f TB".format(Locale.ROOT, bytes * 3 / 1e12))
    println("conclusion: reads rule; cache in front")
}
```

```output
reads/s: 1157 average, 3472 peak
writes/s: 12 average, 35 peak
read:write = 100:1
disk: 2.7 TB
conclusion: reads rule; cache in front
```

```notes
7 = "Size for this number."
23 = "Only writes accumulate; reads take no disk."
```

```go name=estimate.go
package main

import (
	"fmt"
	"math"
)

const day = 86_400.0 // seconds

func perSec(perDay float64, peak int) int64 {
	return int64(math.Round(perDay / day * float64(peak)))
}

func main() {
	dau := 10_000_000.0
	reads := dau * 10   // per day
	writes := dau * 0.1 // per day
	peak := 3
	fmt.Printf("reads/s: %d average, %d peak\n",
		perSec(reads, 1),
		perSec(reads, peak))
	fmt.Printf("writes/s: %d average, %d peak\n",
		perSec(writes, 1),
		perSec(writes, peak))
	fmt.Printf("read:write = %.0f:1\n",
		reads/writes)
	// 500 bytes, 5 years, 3 replicas
	bytes := writes * 500 * 365 * 5
	fmt.Printf("disk: %.1f TB\n", bytes*3/1e12)
	fmt.Println("conclusion: reads rule;" +
		" cache in front")
}
```

```output
reads/s: 1157 average, 3472 peak
writes/s: 12 average, 35 peak
read:write = 100:1
disk: 2.7 TB
conclusion: reads rule; cache in front
```

```notes
21 = "Size for this number."
28 = "Only writes accumulate; reads take no disk."
```

```typescript name=estimate.ts
const DAY = 86_400; // seconds

const perSec = (perDay: number, peak = 1) => Math.round((perDay / DAY) * peak);

const dau = 10_000_000;
const reads = dau * 10; // per day
const writes = dau / 10; // per day
const peak = 3;

console.log(`reads/s: ${perSec(reads)} average, ${perSec(reads, peak)} peak`);
console.log(`writes/s: ${perSec(writes)} average, ${perSec(writes, peak)} peak`);
console.log(`read:write = ${(reads / writes).toFixed(0)}:1`);

// 500 bytes, 5 years, 3 replicas
const bytes = writes * 500 * 365 * 5;
console.log(`disk: ${((bytes * 3) / 1e12).toFixed(1)} TB`);
console.log("conclusion: reads rule; cache in front");
```

```output
reads/s: 1157 average, 3472 peak
writes/s: 12 average, 35 peak
read:write = 100:1
disk: 2.7 TB
conclusion: reads rule; cache in front
```

```notes
8 = "Size for this number."
15 = "Only writes accumulate; reads take no disk."
```

```ruby name=estimate.rb
DAY = 86_400.0 # seconds

def per_sec(per_day, peak: 1) = (per_day / DAY * peak).round

dau = 10_000_000
reads = dau * 10 # per day
writes = dau / 10 # per day
peak = 3

puts "reads/s: #{per_sec(reads)} average, " \
     "#{per_sec(reads, peak:)} peak"
puts "writes/s: #{per_sec(writes)} average, " \
     "#{per_sec(writes, peak:)} peak"
puts "read:write = #{reads / writes}:1"

# 500 bytes, 5 years, 3 replicas
bytes = writes * 500 * 365 * 5
puts format("disk: %.1f TB", bytes * 3 / 1e12)
puts "conclusion: reads rule; cache in front"
```

```output
reads/s: 1157 average, 3472 peak
writes/s: 12 average, 35 peak
read:write = 100:1
disk: 2.7 TB
conclusion: reads rule; cache in front
```

```notes
11 = "Size for this number."
17 = "Only writes accumulate; reads take no disk."
```

```csharp name=estimate.cs
using System.Globalization;

const double Day = 86_400; // seconds

long PerSec(double perDay, int peakFactor = 1) =>
    (long)Math.Round(perDay / Day * peakFactor);

double dau = 10_000_000;
var reads = dau * 10;   // per day
var writes = dau * 0.1; // per day
var peak = 3;

Console.WriteLine(
    $"reads/s: {PerSec(reads)} average, {PerSec(reads, peak)} peak");
Console.WriteLine(
    $"writes/s: {PerSec(writes)} average, {PerSec(writes, peak)} peak");
var culture = CultureInfo.InvariantCulture;
Console.WriteLine(string.Create(culture,
    $"read:write = {reads / writes:F0}:1"));

// 500 bytes, 5 years, 3 replicas
var bytes = writes * 500 * 365 * 5;
Console.WriteLine(string.Create(culture,
    $"disk: {bytes * 3 / 1e12:F1} TB"));
Console.WriteLine("conclusion: reads rule; cache in front");
```

```output
reads/s: 1157 average, 3472 peak
writes/s: 12 average, 35 peak
read:write = 100:1
disk: 2.7 TB
conclusion: reads rule; cache in front
```

```notes
14 = "Size for this number."
22 = "Only writes accumulate; reads take no disk."
```

```php name=estimate.php
<?php

declare(strict_types=1);

const DAY = 86_400; // seconds

function perSec(int $perDay, int $peak = 1): int
{
    return (int) round($perDay / DAY * $peak);
}

$dau = 10_000_000;
$reads = $dau * 10;          // per day
$writes = intdiv($dau, 10);  // per day
$peak = 3;

echo 'reads/s: ', perSec($reads), ' average, ',
    perSec($reads, $peak), " peak\n";
echo 'writes/s: ', perSec($writes), ' average, ',
    perSec($writes, $peak), " peak\n";
printf("read:write = %.0f:1\n", $reads / $writes);

// 500 bytes, 5 years, 3 replicas
$bytes = $writes * 500 * 365 * 5;
printf("disk: %.1f TB\n", $bytes * 3 / 1e12);
echo "conclusion: reads rule; cache in front\n";
```

```output
reads/s: 1157 average, 3472 peak
writes/s: 12 average, 35 peak
read:write = 100:1
disk: 2.7 TB
conclusion: reads rule; cache in front
```

```notes
18 = "Size for this number."
24 = "Only writes accumulate; reads take no disk."
```

```panel
kind = "table"
title = "Three prompts, three conclusions"
header = ["Prompt", "Numbers", "Conclusion"]
rows = [
  ["URL shortener", "3.5k reads/s at peak, 2.7 TB", "a read problem: cache"],
  ["Feed", "92.6k reads/s, 1.1 PB, 7.4 Gbit/s", "sharding and **CDN** (Content Delivery Network)"],
  ["Chat", "46k writes/s, 1:1", "the write path is the problem"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# The design grows from the bottleneck

- I start with the end-to-end minimum and walk it through with a concrete request.
- Each piece comes in to solve a number: cache, queue or replica.
- The system holds what its narrowest stage holds, and the database sees the cache misses, not the hits.

## ideia.md

```md
# The design grows from the bottleneck
Minimum: client, load balancer, API, database. I walk it with one request: "a user posts a link: the request hits the load balancer, then..."
Each piece solves a number:
- **cache**: reads are 100:1.
- **queue**: the write peak is 5 times the average.
- **replica**: the database can't take the cache misses.
The ceiling is the narrowest stage. Scaling what doesn't saturate doesn't change the ceiling.
```

```notes
2 = "Stateless API × N: any instance can serve, so this layer scales horizontally."
```

```panel
kind = "flow"
title = "The generic design"
caption = "The queue goes in on the side, to absorb the write peak."
steps = [
  "Client",
  "Load balancer",
  "API × N",
  "Cache",
  "Primary",
  "Replicas",
]
```

```panel
kind = "list"
title = "What fits on the board (shortener)"
caption = "The hot query becomes the primary key."
items = [
  "`POST /api/v1/links` with `Idempotency-Key`",
  "`GET /{code}` → 302",
  "`code varchar(10) primary key` and index `(owner_id, created_at desc)`",
]
```

## Bottleneck.java

```java
public class Bottleneck {
    record Stage(String name, double cap) {}

    static Stage smallest(int api, double hit) {
        var stages = new Stage[] {
            new Stage("API", api * 2_000.0),
            new Stage("redis",
                hit > 0 ? 100_000 : 1e9),
            new Stage("database",
                10_000 / (1 - hit))
        };
        var m = stages[0];
        for (var s : stages)
            if (s.cap() < m.cap()) m = s;
        return m;
    }

    static void show(String cfg, int api, double h) {
        var m = smallest(api, h);
        System.out.println(cfg + ": " + (long) m.cap()
            + " req/s, limited by " + m.name());
    }

    public static void main(String[] args) {
        show("no cache, 10 API", 10, 0);
        show("cache 90%, 10 API", 10, 0.9);
        show("cache 90%, 40 API", 40, 0.9);
        show("cache 80%, 40 API", 40, 0.8);
        double peak = 3_472 * 10;
        System.out.println("peak 10x: " + (long) peak);
        for (int n : new int[] {10, 20}) {
            var m = smallest(n, 0.9);
            boolean ok = m.cap() >= peak;
            System.out.println(n + " API: "
                + (ok ? "holds" : "breaks")
                + " (" + (long) m.cap() + ")");
        }
    }
}
```

```output
no cache, 10 API: 10000 req/s, limited by database
cache 90%, 10 API: 20000 req/s, limited by API
cache 90%, 40 API: 80000 req/s, limited by API
cache 80%, 40 API: 50000 req/s, limited by database
peak 10x: 34720
10 API: breaks (20000)
20 API: holds (40000)
```

```notes
6 = "It comes from load testing or from Little's law (Plant): 200 threads ÷ 0.1 s."
10 = "The database only sees the misses."
```

```python name=bottleneck.py
from typing import NamedTuple


class Stage(NamedTuple):
    name: str
    cap: float


def smallest(api: int, hit: float) -> Stage:
    stages = [
        Stage("API", api * 2_000),
        Stage("redis", 100_000 if hit > 0 else 1e9),
        Stage("database", 10_000 / (1 - hit)),
    ]
    return min(stages, key=lambda s: s.cap)


def show(cfg: str, api: int, hit: float) -> None:
    m = smallest(api, hit)
    print(f"{cfg}: {int(m.cap)} req/s, limited by {m.name}")


show("no cache, 10 API", 10, 0)
show("cache 90%, 10 API", 10, 0.9)
show("cache 90%, 40 API", 40, 0.9)
show("cache 80%, 40 API", 40, 0.8)
peak = 3_472 * 10
print(f"peak 10x: {peak}")
for n in (10, 20):
    m = smallest(n, 0.9)
    verdict = "holds" if m.cap >= peak else "breaks"
    print(f"{n} API: {verdict} ({int(m.cap)})")
```

```output
no cache, 10 API: 10000 req/s, limited by database
cache 90%, 10 API: 20000 req/s, limited by API
cache 90%, 40 API: 80000 req/s, limited by API
cache 80%, 40 API: 50000 req/s, limited by database
peak 10x: 34720
10 API: breaks (20000)
20 API: holds (40000)
```

```notes
11 = "It comes from load testing or from Little's law (Plant): 200 threads ÷ 0.1 s."
13 = "The database only sees the misses."
```

```kotlin name=bottleneck.kt
data class Stage(val name: String, val cap: Double)

fun smallest(api: Int, hit: Double) = listOf(
    Stage("API", api * 2_000.0),
    Stage("redis", if (hit > 0) 100_000.0 else 1e9),
    Stage("database", 10_000 / (1 - hit)),
).minBy { it.cap }

fun show(cfg: String, api: Int, h: Double) {
    val m = smallest(api, h)
    println("$cfg: ${m.cap.toLong()} req/s, limited by ${m.name}")
}

fun main() {
    show("no cache, 10 API", 10, 0.0)
    show("cache 90%, 10 API", 10, 0.9)
    show("cache 90%, 40 API", 40, 0.9)
    show("cache 80%, 40 API", 40, 0.8)
    val peak = 3_472 * 10.0
    println("peak 10x: ${peak.toLong()}")
    for (n in listOf(10, 20)) {
        val m = smallest(n, 0.9)
        val verdict =
            if (m.cap >= peak) "holds" else "breaks"
        println("$n API: $verdict (${m.cap.toLong()})")
    }
}
```

```output
no cache, 10 API: 10000 req/s, limited by database
cache 90%, 10 API: 20000 req/s, limited by API
cache 90%, 40 API: 80000 req/s, limited by API
cache 80%, 40 API: 50000 req/s, limited by database
peak 10x: 34720
10 API: breaks (20000)
20 API: holds (40000)
```

```notes
4 = "It comes from load testing or from Little's law (Plant): 200 threads ÷ 0.1 s."
6 = "The database only sees the misses."
```

```go name=bottleneck.go
package main

import "fmt"

type stage struct {
	name string
	cap  float64
}

func smallest(api int, hit float64) stage {
	redis := 1e9
	if hit > 0 {
		redis = 100_000
	}
	stages := []stage{
		{"API", float64(api) * 2_000},
		{"redis", redis},
		{"database", 10_000 / (1 - hit)},
	}
	m := stages[0]
	for _, s := range stages {
		if s.cap < m.cap {
			m = s
		}
	}
	return m
}

func show(cfg string, api int, h float64) {
	m := smallest(api, h)
	fmt.Printf("%s: %d req/s, limited by %s\n",
		cfg, int64(m.cap), m.name)
}

func main() {
	show("no cache, 10 API", 10, 0)
	show("cache 90%, 10 API", 10, 0.9)
	show("cache 90%, 40 API", 40, 0.9)
	show("cache 80%, 40 API", 40, 0.8)
	peak := 3_472.0 * 10
	fmt.Println("peak 10x:", int64(peak))
	for _, n := range []int{10, 20} {
		m := smallest(n, 0.9)
		state := "breaks"
		if m.cap >= peak {
			state = "holds"
		}
		fmt.Printf("%d API: %s (%d)\n",
			n, state, int64(m.cap))
	}
}
```

```output
no cache, 10 API: 10000 req/s, limited by database
cache 90%, 10 API: 20000 req/s, limited by API
cache 90%, 40 API: 80000 req/s, limited by API
cache 80%, 40 API: 50000 req/s, limited by database
peak 10x: 34720
10 API: breaks (20000)
20 API: holds (40000)
```

```notes
16 = "It comes from load testing or from Little's law (Plant): 200 requests at once ÷ 0.1 s."
18 = "The database only sees the misses."
```

```typescript name=bottleneck.ts
type Stage = { name: string; cap: number };

function smallest(api: number, hit: number): Stage {
  const stages = [
    { name: "API", cap: api * 2_000 },
    { name: "redis", cap: hit > 0 ? 100_000 : 1e9 },
    { name: "database", cap: 10_000 / (1 - hit) },
  ];
  return stages.reduce((m, s) => (s.cap < m.cap ? s : m));
}

function show(cfg: string, api: number, hit: number) {
  const { cap, name } = smallest(api, hit);
  console.log(`${cfg}: ${Math.trunc(cap)} req/s, limited by ${name}`);
}

show("no cache, 10 API", 10, 0);
show("cache 90%, 10 API", 10, 0.9);
show("cache 90%, 40 API", 40, 0.9);
show("cache 80%, 40 API", 40, 0.8);
const peak = 3_472 * 10;
console.log(`peak 10x: ${peak}`);
for (const n of [10, 20]) {
  const { cap } = smallest(n, 0.9);
  const verdict = cap >= peak ? "holds" : "breaks";
  console.log(`${n} API: ${verdict} (${Math.trunc(cap)})`);
}
```

```output
no cache, 10 API: 10000 req/s, limited by database
cache 90%, 10 API: 20000 req/s, limited by API
cache 90%, 40 API: 80000 req/s, limited by API
cache 80%, 40 API: 50000 req/s, limited by database
peak 10x: 34720
10 API: breaks (20000)
20 API: holds (40000)
```

```notes
5 = "It comes from load testing or from Little's law (Plant): 200 requests at once ÷ 0.1 s."
7 = "The database only sees the misses."
```

```ruby name=bottleneck.rb
Stage = Data.define(:name, :cap)

def smallest(api, hit)
  [
    Stage.new("API", api * 2_000),
    Stage.new("redis", hit.positive? ? 100_000 : 1e9),
    Stage.new("database", 10_000 / (1.0 - hit))
  ].min_by(&:cap)
end

def show(cfg, api, hit)
  stage = smallest(api, hit)
  puts "#{cfg}: #{stage.cap.to_i} req/s, " \
       "limited by #{stage.name}"
end

show("no cache, 10 API", 10, 0)
show("cache 90%, 10 API", 10, 0.9)
show("cache 90%, 40 API", 40, 0.9)
show("cache 80%, 40 API", 40, 0.8)
peak = 3_472 * 10
puts "peak 10x: #{peak}"
[10, 20].each do |n|
  cap = smallest(n, 0.9).cap
  verdict = cap >= peak ? "holds" : "breaks"
  puts "#{n} API: #{verdict} (#{cap.to_i})"
end
```

```output
no cache, 10 API: 10000 req/s, limited by database
cache 90%, 10 API: 20000 req/s, limited by API
cache 90%, 40 API: 80000 req/s, limited by API
cache 80%, 40 API: 50000 req/s, limited by database
peak 10x: 34720
10 API: breaks (20000)
20 API: holds (40000)
```

```notes
5 = "It comes from load testing or from Little's law (Plant): 200 requests at once ÷ 0.1 s."
7 = "The database only sees the misses."
```

```csharp name=bottleneck.cs
Stage Smallest(int api, double hit) => new Stage[]
{
    new("API", api * 2_000.0),
    new("redis", hit > 0 ? 100_000 : 1e9),
    new("database", 10_000 / (1 - hit)),
}.MinBy(s => s.Cap)!;

void Show(string cfg, int api, double hit)
{
    var m = Smallest(api, hit);
    Console.WriteLine($"{cfg}: {(long)m.Cap} req/s, limited by {m.Name}");
}

Show("no cache, 10 API", 10, 0);
Show("cache 90%, 10 API", 10, 0.9);
Show("cache 90%, 40 API", 40, 0.9);
Show("cache 80%, 40 API", 40, 0.8);
var peak = 3_472 * 10;
Console.WriteLine($"peak 10x: {peak}");
foreach (var n in new[] { 10, 20 })
{
    var m = Smallest(n, 0.9);
    var verdict = m.Cap >= peak ? "holds" : "breaks";
    Console.WriteLine($"{n} API: {verdict} ({(long)m.Cap})");
}

record Stage(string Name, double Cap);
```

```output
no cache, 10 API: 10000 req/s, limited by database
cache 90%, 10 API: 20000 req/s, limited by API
cache 90%, 40 API: 80000 req/s, limited by API
cache 80%, 40 API: 50000 req/s, limited by database
peak 10x: 34720
10 API: breaks (20000)
20 API: holds (40000)
```

```notes
3 = "It comes from load testing or from Little's law (Plant): 200 requests at once ÷ 0.1 s."
5 = "The database only sees the misses."
```

```php name=bottleneck.php
<?php

declare(strict_types=1);

final readonly class Stage
{
    public function __construct(public string $name, public float $cap) {}
}

function smallest(int $api, float $hit): Stage
{
    $min = new Stage('API', $api * 2_000);
    $rest = [
        new Stage('redis', $hit > 0 ? 100_000 : 1e9),
        new Stage('database', 10_000 / (1 - $hit)),
    ];
    foreach ($rest as $stage) {
        if ($stage->cap < $min->cap) {
            $min = $stage;
        }
    }
    return $min;
}

function show(string $cfg, int $api, float $hit): void
{
    $m = smallest($api, $hit);
    echo "$cfg: ", (int) $m->cap, " req/s, limited by {$m->name}\n";
}

show('no cache, 10 API', 10, 0);
show('cache 90%, 10 API', 10, 0.9);
show('cache 90%, 40 API', 40, 0.9);
show('cache 80%, 40 API', 40, 0.8);
$peak = 3_472 * 10;
echo "peak 10x: $peak\n";
foreach ([10, 20] as $n) {
    $m = smallest($n, 0.9);
    $verdict = $m->cap >= $peak ? 'holds' : 'breaks';
    echo "$n API: $verdict (", (int) $m->cap, ")\n";
}
```

```output
no cache, 10 API: 10000 req/s, limited by database
cache 90%, 10 API: 20000 req/s, limited by API
cache 90%, 40 API: 80000 req/s, limited by API
cache 80%, 40 API: 50000 req/s, limited by database
peak 10x: 34720
10 API: breaks (20000)
20 API: holds (40000)
```

```notes
12 = "It comes from load testing or from Little's law (Plant): 200 requests at once ÷ 0.1 s."
15 = "The database only sees the misses."
```

## incidente-black-friday.log

{{quiz:c3-incident-1}}

# Trade-off, failure and wrap-up

- Every decision comes with its cost, before they ask: "I chose X because of Y. The trade-off is Z."
- I walk the design box by box for the single point of failure, and size replicas for the cache being down.
- I close it myself: the design in 3 sentences, what breaks first at 10x and what I do next.

## ideia.md

```md
# Trade-off, failure, wrap-up
I state the cost before they ask:
"I chose X because of Y. The trade-off is Z, acceptable here because W."
Then I hunt the **SPOF** (Single Point of Failure).
The primary needs a standby in another zone: synchronous costs latency on every commit; asynchronous can lose the last writes; failover takes seconds without writes.
I close it myself: the design in 3 sentences, what breaks first at 10x and what I do next.
```

```notes
5 = "A synchronous standby only: if it gets slow, every commit stalls."
6 = "At 10x, the stateless API scales; the cache misses exceed the database. Short term: replicas; long term: sharding by key."
```

```panel
kind = "table"
title = "Gains and pays"
header = ["Piece", "Gains", "Pays"]
rows = [
  ["cache", "latency", "stale data"],
  ["queue", "absorbs the peak", "delay and complexity"],
  ["replica", "reads", "eventual consistency"],
]
```

```panel
kind = "table"
title = "What the interviewer notes"
header = ["Strong signal", "Weak signal"]
rows = [
  ["each calculation becomes a decision", "long calculations that change nothing"],
  ["simple first, a piece with a reason", "Kafka before understanding the problem"],
  ["two options compared, then decides", "\"it depends\" without saying on what"],
  ["says what happens when each piece fails", "only the happy path"],
  ["database by access pattern, with a turning point", "database out of habit"],
]
```

## incidente-redis.txt

{{quiz:c4-incident-1}}

# Going deeper: when the region falls and what consistency is enough

- Several zones protect against one zone, not the region. RPO and RTO choose the recovery strategy.
- Failover isolates the old primary before promoting the new one, and the way back is planned.
- R + W > N makes the read cross the last write, but does not give linearizability by itself.

## ideia.md

```md
# Zone falls, region falls
Several zones protect against the loss of one zone, not the region.
Before designing, I ask the business two numbers:
- **RPO** (Recovery Point Objective): how much data I can lose.
- **RTO** (Recovery Time Objective): how long I can be down.
Zero RPO across regions costs a round trip on every commit. The usual: synchronous within the region, asynchronous across regions.
When the region comes back, the old primary may think it is still primary and accept writes: **split brain**.
**Fencing** isolates the old one before the promotion: credentials revoked, out of service discovery. The way back (**failback**) is manual: it becomes a replica, at a quiet hour.
```

```notes
2 = "A recovery plan nobody has run is broken: hold a game day."
6 = "Replication lag between regions is your live RPO: it deserves a dashboard and an alert."
```

```panel
kind = "table"
title = "The 4 strategies (AWS)"
header = ["Strategy", "In the other region", "Back in"]
rows = [
  ["backup and restore", "backups only", "hours"],
  ["pilot light", "data replicated, servers off", "tens of minutes"],
  ["warm standby", "smaller copy, running", "minutes"],
  ["active-active", "the whole system, serving", "almost immediate"],
]
```

## incidente-failback.log

{{quiz:c5-incident-1}}

## Quorum.java

```java
public class Quorum {
    static final int N = 3;

    // does every read cross every write?
    static boolean crosses(int r, int w) {
        for (int ws = 0; ws < 1 << N; ws++)
            for (int rs = 0; rs < 1 << N; rs++)
                if (Integer.bitCount(ws) == w
                    && Integer.bitCount(rs) == r
                    && (ws & rs) == 0) return false;
        return true;
    }

    public static void main(String[] args) {
        int[][] pairs = {{2, 2}, {1, 1}, {1, 3}};
        for (var p : pairs) {
            int r = p[0], w = p[1];
            System.out.println("R=" + r + " W=" + w
                + ": R+W>N " + (r + w > N)
                + ", crosses " + crosses(r, w));
        }
    }
}
```

```output
R=2 W=2: R+W>N true, crosses true
R=1 W=1: R+W>N false, crosses false
R=1 W=3: R+W>N true, crosses true
```

```notes
15 = "In Cassandra, R=W=2 with N=3 is QUORUM: a majority of the key's replicas, not of the cluster."
20 = "Crossing the write is not linearizing: LWW (Last-Write-Wins) depends on a clock."
```

```python name=quorum.py
from itertools import combinations

N = 3


# does every read cross every write?
def crosses(r: int, w: int) -> bool:
    return all(
        set(ws) & set(rs)
        for ws in combinations(range(N), w)
        for rs in combinations(range(N), r)
    )


for r, w in [(2, 2), (1, 1), (1, 3)]:
    print(f"R={r} W={w}: R+W>N {r + w > N}, "
          f"crosses {crosses(r, w)}")
```

```output
R=2 W=2: R+W>N True, crosses True
R=1 W=1: R+W>N False, crosses False
R=1 W=3: R+W>N True, crosses True
```

```notes
15 = "In Cassandra, R=W=2 with N=3 is QUORUM: a majority of the key's replicas, not of the cluster."
17 = "Crossing the write is not linearizing: LWW (Last-Write-Wins) depends on a clock."
```

```kotlin name=quorum.kt
const val N = 3

// does every read cross every write?
fun crosses(r: Int, w: Int): Boolean {
    val sets = 0 until (1 shl N)
    return sets.filter { it.countOneBits() == w }.all { ws ->
        sets.filter { it.countOneBits() == r }
            .all { rs -> ws and rs != 0 }
    }
}

fun main() {
    for ((r, w) in listOf(2 to 2, 1 to 1, 1 to 3)) {
        println("R=$r W=$w: R+W>N ${r + w > N}, " +
            "crosses ${crosses(r, w)}")
    }
}
```

```output
R=2 W=2: R+W>N true, crosses true
R=1 W=1: R+W>N false, crosses false
R=1 W=3: R+W>N true, crosses true
```

```notes
13 = "In Cassandra, R=W=2 with N=3 is QUORUM: a majority of the key's replicas, not of the cluster."
14 = "Crossing the write is not linearizing: LWW (Last-Write-Wins) depends on a clock."
```

```go name=quorum.go
package main

import (
	"fmt"
	"math/bits"
)

const n = 3

// does every read cross every write?
func crosses(r, w int) bool {
	for ws := range uint(1 << n) {
		for rs := range uint(1 << n) {
			if bits.OnesCount(ws) == w &&
				bits.OnesCount(rs) == r &&
				ws&rs == 0 {
				return false
			}
		}
	}
	return true
}

func main() {
	pairs := [][2]int{{2, 2}, {1, 1}, {1, 3}}
	for _, p := range pairs {
		r, w := p[0], p[1]
		fmt.Printf("R=%d W=%d: R+W>N %t, crosses %t\n",
			r, w, r+w > n, crosses(r, w))
	}
}
```

```output
R=2 W=2: R+W>N true, crosses true
R=1 W=1: R+W>N false, crosses false
R=1 W=3: R+W>N true, crosses true
```

```notes
25 = "In Cassandra, R=W=2 with N=3 is QUORUM: a majority of the key's replicas, not of the cluster."
29 = "Crossing the write is not linearizing: LWW (Last-Write-Wins) depends on a clock."
```

```typescript name=quorum.ts
const N = 3;

// every subset of the N replicas, one bit per replica
const sets = Array.from({ length: 1 << N }, (_, i) => i);
const size = (set: number) => set.toString(2).replaceAll("0", "").length;

// does every read cross every write?
const crosses = (r: number, w: number) =>
  sets
    .filter((ws) => size(ws) === w)
    .every((ws) => sets.filter((rs) => size(rs) === r).every((rs) => (ws & rs) !== 0));

for (const [r, w] of [[2, 2], [1, 1], [1, 3]] as const) {
  console.log(`R=${r} W=${w}: R+W>N ${r + w > N}, crosses ${crosses(r, w)}`);
}
```

```output
R=2 W=2: R+W>N true, crosses true
R=1 W=1: R+W>N false, crosses false
R=1 W=3: R+W>N true, crosses true
```

```notes
13 = "In Cassandra, R=W=2 with N=3 is QUORUM: a majority of the key's replicas, not of the cluster."
14 = "Crossing the write is not linearizing: LWW (Last-Write-Wins) depends on a clock."
```

```ruby name=quorum.rb
N = 3

# does every read cross every write?
def crosses?(read, written)
  replicas = (1..N).to_a
  replicas.combination(written).all? do |write_set|
    replicas.combination(read).all? do |read_set|
      write_set.intersect?(read_set)
    end
  end
end

[[2, 2], [1, 1], [1, 3]].each do |r, w|
  puts "R=#{r} W=#{w}: R+W>N #{r + w > N}, " \
       "crosses #{crosses?(r, w)}"
end
```

```output
R=2 W=2: R+W>N true, crosses true
R=1 W=1: R+W>N false, crosses false
R=1 W=3: R+W>N true, crosses true
```

```notes
13 = "In Cassandra, R=W=2 with N=3 is QUORUM: a majority of the key's replicas, not of the cluster."
15 = "Crossing the write is not linearizing: LWW (Last-Write-Wins) depends on a clock."
```

```csharp name=quorum.cs
using System.Numerics;

const int N = 3;

// does every read cross every write?
bool Crosses(int r, int w)
{
    var sets = Enumerable.Range(0, 1 << N);
    return sets.Where(ws => BitOperations.PopCount((uint)ws) == w)
        .All(ws => sets
            .Where(rs => BitOperations.PopCount((uint)rs) == r)
            .All(rs => (ws & rs) != 0));
}

foreach (var (r, w) in new[] { (2, 2), (1, 1), (1, 3) })
{
    Console.WriteLine(
        $"R={r} W={w}: R+W>N {r + w > N}, crosses {Crosses(r, w)}");
}
```

```output
R=2 W=2: R+W>N True, crosses True
R=1 W=1: R+W>N False, crosses False
R=1 W=3: R+W>N True, crosses True
```

```notes
12 = "Crossing the write is not linearizing: LWW (Last-Write-Wins) depends on a clock."
15 = "In Cassandra, R=W=2 with N=3 is QUORUM: a majority of the key's replicas, not of the cluster."
```

```php name=quorum.php
<?php

declare(strict_types=1);

const N = 3;

// does every read cross every write?
function crosses(int $r, int $w): bool
{
    $sets = range(0, (1 << N) - 1);
    $size = fn (int $s): int => substr_count(decbin($s), '1');
    foreach ($sets as $ws) {
        foreach ($sets as $rs) {
            $apart = ($ws & $rs) === 0;
            if ($size($ws) === $w && $size($rs) === $r && $apart) {
                return false;
            }
        }
    }
    return true;
}

foreach ([[2, 2], [1, 1], [1, 3]] as [$r, $w]) {
    echo "R=$r W=$w: R+W>N ", var_export($r + $w > N, true),
        ', crosses ', var_export(crosses($r, $w), true), "\n";
}
```

```output
R=2 W=2: R+W>N true, crosses true
R=1 W=1: R+W>N false, crosses false
R=1 W=3: R+W>N true, crosses true
```

```notes
5 = "In Cassandra, R=W=2 with N=3 is QUORUM: a majority of the key's replicas, not of the cluster."
23 = "Crossing the write is not linearizing: LWW (Last-Write-Wins) depends on a clock."
```

```panel
kind = "table"
title = "Which guarantee is enough?"
header = ["Guarantee", "Promises", "Cost and use"]
rows = [
  ["read-your-writes", "the writer sees their own write; others may see it later", "cheap: read from the primary for a while after writing"],
  ["linearizability", "once the write is confirmed, nobody reads the old value", "a trip to the leader or a quorum on every operation; for what is unique or exclusive, like a lock"],
]
```
