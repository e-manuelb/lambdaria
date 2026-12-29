+++
title = "Reliability and incidents"
npc = "Ms. Iracema Comando"
hello = [
  "Quiet in the room. The panel only blinks when it matters.",
  "And nobody hunts for someone to blame. First we hold the load.",
]
after = "An alarm that rings for nothing teaches people to ignore it. Mine rings rarely and always counts."

[techniques.burn-rate]
name = "Burn-rate alert"
desc = "Wakes someone only if the budget burns above 14.4x over the last hour and also over the last 5 minutes."

[techniques.mitigate-first]
name = "Mitigate before understanding"
desc = "In an incident, roll back the deploy or turn off the flag first; the root cause is investigated once the impact is contained."

[techniques.blameless-postmortem]
name = "Blameless postmortem"
desc = "The action changes the system that let the error through, with an owner and a deadline, instead of asking one person to be careful."

[[further_reading]]
title = "Site Reliability Engineering"
author = "Betsy Beyer, Chris Jones, Jennifer Petoff and Niall Richard Murphy"
+++

# The budget for what can fail

- SLI is the measurement, SLO is the target over a window, SLA is the contract, always looser than the SLO.
- Error budget = (1 - SLO) × window: 99.9% leaves 43 min a month, 99.99% leaves 4.
- The policy is agreed beforehand: budget left, ship; budget gone, freeze what is risky. Chained dependencies multiply.

## ideia.md

```md
# The budget for what can fail
- **SLI** (Service Level Indicator): the measurement. E.g.: fraction of requests without 5xx and under 300 ms.
- **SLO** (Service Level Objective): the target over a window. E.g.: 99.9% in 30 days.
- **SLA** (Service Level Agreement): the contract, with a penalty. It sits below the SLO, so the team reacts before the penalty.
- **Error budget** = (1 - SLO) × window. 99.9% leaves 43.2 min a month.
- Policy agreed beforehand: budget left, ship at the normal pace. Budget gone, freeze what is risky.
```

```notes
2 = "Measure as close to the user as you can: at the load balancer or the gateway, not in the pod."
3 = "The SLO is chosen with the business, not by the team alone."
```

```panel
kind = "table"
title = "The nines"
caption = "Each extra nine costs far more engineering."
header = ["SLO", "Minutes down per month"]
rows = [
  ["99%", "432"],
  ["99.5%", "216"],
  ["99.9%", "43.2"],
  ["99.95%", "21.6"],
  ["99.99%", "4.3"],
]
```

## Budget.java

```java
import java.util.Locale;

public class Budget {
    static void p(String f, Object... a) {
        System.out.printf(f + "%n", a);
    }

    public static void main(String[] args) {
        Locale.setDefault(Locale.US);
        int minMonth = 30 * 24 * 60; // 43,200
        for (double slo : new double[] {99, 99.9, 99.99})
            p("SLO %.2f%%: %.1f min/month",
                slo, (100 - slo) / 100 * minMonth);

        long req = 2000L * minMonth; // 2,000 req/min
        p("budget at 99.9%%: %,.0f errors", req * 0.001);

        double chain = Math.pow(0.999, 3);
        p("3 dependencies: %.2f%%", chain * 100);
    }
}
```

```output
SLO 99.00%: 432.0 min/month
SLO 99.90%: 43.2 min/month
SLO 99.99%: 4.3 min/month
budget at 99.9%: 86,400 errors
3 dependencies: 99.70%
```

```notes
18 = "Without a fallback, checkout can't promise more than the product of its dependencies: 0.999³."
```

```kotlin name=budget.kt
import java.util.Locale
import kotlin.math.pow

val us: Locale = Locale.US

fun show(format: String, vararg values: Any) =
    println(format.format(us, *values))

fun main() {
    val minutes = 30 * 24 * 60 // 43,200
    for (slo in listOf(99.0, 99.9, 99.99)) {
        val down = (100 - slo) / 100 * minutes
        show("SLO %.2f%%: %.1f min/month", slo, down)
    }

    val requests = 2000L * minutes // 2,000 req/min
    show("budget at 99.9%%: %,.0f errors", requests * 0.001)

    val series = 0.999.pow(3)
    show("3 dependencies: %.2f%%", series * 100)
}
```

```output
SLO 99.00%: 432.0 min/month
SLO 99.90%: 43.2 min/month
SLO 99.99%: 4.3 min/month
budget at 99.9%: 86,400 errors
3 dependencies: 99.70%
```

```notes
19 = "Without a fallback, checkout promises no more than the product of its dependencies: 0.999³."
```

```python name=budget.py
MINUTES_PER_MONTH = 30 * 24 * 60  # 43,200

for slo in (99, 99.9, 99.99):
    down = (100 - slo) / 100 * MINUTES_PER_MONTH
    print(f"SLO {slo:.2f}%: {down:.1f} min/month")

requests = 2_000 * MINUTES_PER_MONTH  # 2,000 req/min
errors = f"{requests * 0.001:,.0f}"
print(f"budget at 99.9%: {errors} errors")

print(f"3 dependencies: {0.999 ** 3:.2%}")
```

```output
SLO 99.00%: 432.0 min/month
SLO 99.90%: 43.2 min/month
SLO 99.99%: 4.3 min/month
budget at 99.9%: 86,400 errors
3 dependencies: 99.70%
```

```notes
11 = "Without a fallback, checkout can't promise more than the product of its dependencies: 0.999³."
```

```go name=budget.go
package main

import (
	"fmt"
	"math"
)

// a 30-day month has 43,200 minutes
const minutesPerMonth = 30 * 24 * 60

func show(line string) { fmt.Println(line) }

func main() {
	for _, slo := range []float64{99, 99.9, 99.99} {
		down := (100 - slo) / 100 * minutesPerMonth
		show(fmt.Sprintf("SLO %.2f%%: %.1f min/month", slo, down))
	}

	requests := 2_000 * minutesPerMonth // 2,000 req/min
	errors := int(math.Round(float64(requests) * 0.001))
	fmt.Println("budget at 99.9%:", errors, "errors")

	chain := math.Pow(0.999, 3)
	show(fmt.Sprintf("3 dependencies: %.2f%%", chain*100))
}
```

```output
SLO 99.00%: 432.0 min/month
SLO 99.90%: 43.2 min/month
SLO 99.99%: 4.3 min/month
budget at 99.9%: 86400 errors
3 dependencies: 99.70%
```

```notes
23 = "Without a fallback, checkout can't promise more than the product of its dependencies: 0.999³."
```

```typescript name=budget.ts
const MINUTES_PER_MONTH = 30 * 24 * 60; // 43,200

const fixed = (n: number, digits: number) => n.toFixed(digits);

for (const slo of [99, 99.9, 99.99]) {
  const down = ((100 - slo) / 100) * MINUTES_PER_MONTH;
  console.log(`SLO ${fixed(slo, 2)}%: ${fixed(down, 1)} min/month`);
}

const requests = 2_000 * MINUTES_PER_MONTH; // 2,000 req/min
const errors = Math.round(requests * 0.001).toLocaleString("en-US");
console.log(`budget at 99.9%: ${errors} errors`);

const chain = 0.999 ** 3;
console.log(`3 dependencies: ${fixed(chain * 100, 2)}%`);
```

```output
SLO 99.00%: 432.0 min/month
SLO 99.90%: 43.2 min/month
SLO 99.99%: 4.3 min/month
budget at 99.9%: 86,400 errors
3 dependencies: 99.70%
```

```notes
14 = "Without a fallback, checkout can't promise more than the product of its dependencies: 0.999³."
```

```php name=budget.php
<?php

declare(strict_types=1);

$minMonth = 30 * 24 * 60; // 43,200
foreach ([99.0, 99.9, 99.99] as $slo) {
    printf("SLO %s%%: %s min/month\n",
        number_format($slo, 2),
        number_format((100 - $slo) / 100 * $minMonth, 1));
}

$req = 2000 * $minMonth; // 2,000 req/min
echo 'budget at 99.9%: ',
    number_format($req * 0.001, 0), " errors\n";

$chain = 0.999 ** 3;
echo '3 dependencies: ',
    number_format($chain * 100, 2), "%\n";
```

```output
SLO 99.00%: 432.0 min/month
SLO 99.90%: 43.2 min/month
SLO 99.99%: 4.3 min/month
budget at 99.9%: 86,400 errors
3 dependencies: 99.70%
```

```notes
16 = "Without a fallback, checkout can't promise more than the product of its dependencies: 0.999³."
```

## armadilha.java

{{quiz:c1-trap-1}}

# An alert worth waking someone for

- Burn is the error rate divided by the budget: 14.4 spends 2% of the month in one hour.
- I wake someone only if burn passes 14.4 over the last hour AND the last 5 minutes. Slow burn becomes a ticket.
- A page is for a symptom the user feels, and it has a runbook. CPU, disk and queue are causes: they go on the dashboard.

## ideia.md

```md
# Burn: how fast the budget goes
- **Burn rate** = error rate / (1 - SLO). Burn 1 spends the month exactly. **14.4 spends 2% of the month in 1 hour.**
- **Page** (an alert that wakes someone) only if burn passes 14.4 over the last hour **and** the last 5 min. The long window avoids false alarms, the short one makes the alert stop when the problem ends.
- Slow burn (1× over 3 days) becomes a ticket.
- A page is for a **symptom** the user feels, and always has a runbook. CPU (Central Processing Unit), disk and queue are causes: dashboard or ticket.
- An alert nobody acts on for weeks is deleted.
```

```notes
2 = "In Prometheus it is rate() over each window. Sloth and Pyrra generate the rules from the SLO."
```

```panel
kind = "table"
title = "The burn-rate alerting rules"
caption = "Remember only the 1st. The middle one covers the gap between the two."
header = ["Burn", "Windows", "Action"]
rows = [
  ["14.4×", "1 h and 5 min", "page"],
  ["6×", "6 h and 30 min", "page"],
  ["1×", "3 d and 6 h", "ticket"],
]
```

## Burn.java

```java
import java.util.Locale;

public class Burn {
    static final double BUDGET = 1 - 0.999; // 0.1%
    static final String F = "1h %4.1fx, 5min %4.1fx: %s%n";

    static double burn(double error) {
        return error / BUDGET;
    }

    static String decide(double h1, double m5) {
        boolean now = burn(h1) >= 14.4
                   && burn(m5) >= 14.4;
        return now ? "wakes the on-call"
                   : "wakes nobody";
    }

    public static void main(String[] args) {
        Locale.setDefault(Locale.US);
        System.out.printf("budget: %.1f min/month%n",
            BUDGET * 30 * 24 * 60);
        // error in the last 1 h and the last 5 min
        double[][] cases = {
            {0.020, 0.030},   // outage happening
            {0.020, 0.0005},  // outage already over
            {0.004, 0.004},   // slow: becomes a ticket
        };
        for (double[] c : cases)
            System.out.printf(F,
                burn(c[0]), burn(c[1]),
                decide(c[0], c[1]));
        // share of the month's budget spent in 1 h
        System.out.printf("1 h at 14.4x spends %.0f%%%n",
            14.4 / (30 * 24) * 100);
    }
}
```

```output
budget: 43.2 min/month
1h 20.0x, 5min 30.0x: wakes the on-call
1h 20.0x, 5min  0.5x: wakes nobody
1h  4.0x, 5min  4.0x: wakes nobody
1 h at 14.4x spends 2%
```

```notes
13 = "Both windows must agree."
25 = "The hour still carries the peak, the 5 min are already back: nobody is woken for nothing."
```

```kotlin name=burn.kt
import java.util.Locale

val us: Locale = Locale.US
const val BUDGET = 1 - 0.999 // 0.1%

fun burn(error: Double) = error / BUDGET

fun decide(oneHour: Double, fiveMin: Double): String {
    val now = burn(oneHour) >= 14.4 && burn(fiveMin) >= 14.4
    return if (now) "wakes the on-call" else "wakes nobody"
}

fun main() {
    val minutes = 30 * 24 * 60
    println("budget: %.1f min/month".format(us, BUDGET * minutes))
    // error in the last 1 h and the last 5 min
    val cases = listOf(
        0.020 to 0.030,  // outage happening
        0.020 to 0.0005, // outage already over
        0.004 to 0.004,  // slow: becomes a ticket
    )
    for ((h1, m5) in cases) {
        val line = "1h %4.1fx, 5min %4.1fx: %s"
        println(line.format(us, burn(h1), burn(m5), decide(h1, m5)))
    }
    // share of the month's budget spent in 1 h
    println("1 h at 14.4x spends %.0f%%".format(14.4 / (30 * 24) * 100))
}
```

```output
budget: 43.2 min/month
1h 20.0x, 5min 30.0x: wakes the on-call
1h 20.0x, 5min  0.5x: wakes nobody
1h  4.0x, 5min  4.0x: wakes nobody
1 h at 14.4x spends 2%
```

```notes
9 = "Both windows must agree."
19 = "The hour still carries the spike, the 5 min already recovered: nobody wakes for nothing."
```

```python name=burn.py
BUDGET = 1 - 0.999  # 0.1%


def burn(error: float) -> float:
    return error / BUDGET


def decide(hour: float, five_min: float) -> str:
    now = burn(hour) >= 14.4 and burn(five_min) >= 14.4
    return "wakes the on-call" if now else "wakes nobody"


minutes = f"{BUDGET * 30 * 24 * 60:.1f}"
print(f"budget: {minutes} min/month")
# error in the last 1 h and the last 5 min
cases = [
    (0.020, 0.030),   # outage happening
    (0.020, 0.0005),  # outage already over
    (0.004, 0.004),   # slow: becomes a ticket
]
for h1, m5 in cases:
    rates = f"1h {burn(h1):4.1f}x, 5min {burn(m5):4.1f}x"
    print(f"{rates}: {decide(h1, m5)}")
# share of the month's budget spent in 1 h
print(f"1 h at 14.4x spends {14.4 / (30 * 24):.0%}")
```

```output
budget: 43.2 min/month
1h 20.0x, 5min 30.0x: wakes the on-call
1h 20.0x, 5min  0.5x: wakes nobody
1h  4.0x, 5min  4.0x: wakes nobody
1 h at 14.4x spends 2%
```

```notes
9 = "Both windows must agree."
18 = "The hour still carries the peak, the 5 min are already back: nobody is woken for nothing."
```

```go name=burn.go
package main

import (
	"fmt"
)

const budget = 1 - 0.999 // 0.1%

func burn(errorRate float64) float64 { return errorRate / budget }

// show prints one line of the report
func show(line string) { fmt.Println(line) }

// pages only when both windows burn fast
func decide(hour, fiveMin float64) string {
	now := burn(hour) >= 14.4 &&
		burn(fiveMin) >= 14.4
	if now {
		return "wakes the on-call"
	}
	return "wakes nobody"
}

func main() {
	show(fmt.Sprintf("budget: %.1f min/month", budget*30*24*60))
	// error in the last 1 h and the last 5 min
	cases := [][2]float64{
		{0.020, 0.030},  // outage happening
		{0.020, 0.0005}, // outage already over
		{0.004, 0.004},  // slow: becomes a ticket
	}
	for _, c := range cases {
		show(fmt.Sprintf("1h %4.1fx, 5min %4.1fx: %s",
			burn(c[0]), burn(c[1]), decide(c[0], c[1])))
	}
	// share of the month's budget spent in 1 h
	show(fmt.Sprintf("1 h at 14.4x spends %.0f%%", 14.4/(30*24)*100))
}
```

```output
budget: 43.2 min/month
1h 20.0x, 5min 30.0x: wakes the on-call
1h 20.0x, 5min  0.5x: wakes nobody
1h  4.0x, 5min  4.0x: wakes nobody
1 h at 14.4x spends 2%
```

```notes
17 = "Both windows must agree."
29 = "The hour still carries the peak, the 5 min are already back: nobody is woken for nothing."
```

```typescript name=burn.ts
const BUDGET = 1 - 0.999; // 0.1%

const burn = (errorRate: number) => errorRate / BUDGET;
const times = (n: number) => n.toFixed(1).padStart(4);

function decide(hour: number, fiveMin: number): string {
  const now = burn(hour) >= 14.4 && burn(fiveMin) >= 14.4;
  return now ? "wakes the on-call" : "wakes nobody";
}

console.log(`budget: ${(BUDGET * 30 * 24 * 60).toFixed(1)} min/month`);
// error in the last 1 h and the last 5 min
const cases = [
  [0.02, 0.03], // outage happening
  [0.02, 0.0005], // outage already over
  [0.004, 0.004], // slow: becomes a ticket
];
for (const [h1, m5] of cases) {
  const rates = `1h ${times(burn(h1))}x, 5min ${times(burn(m5))}x`;
  console.log(`${rates}: ${decide(h1, m5)}`);
}
// share of the month's budget spent in 1 h
console.log(`1 h at 14.4x spends ${((14.4 / (30 * 24)) * 100).toFixed(0)}%`);
```

```output
budget: 43.2 min/month
1h 20.0x, 5min 30.0x: wakes the on-call
1h 20.0x, 5min  0.5x: wakes nobody
1h  4.0x, 5min  4.0x: wakes nobody
1 h at 14.4x spends 2%
```

```notes
7 = "Both windows must agree."
15 = "The hour still carries the peak, the 5 min are already back: nobody is woken for nothing."
```

```php name=burn.php
<?php

declare(strict_types=1);

const BUDGET = 1 - 0.999; // 0.1%

function burn(float $error): float
{
    return $error / BUDGET;
}

function decide(float $h1, float $m5): string
{
    $now = burn($h1) >= 14.4
        && burn($m5) >= 14.4;
    return $now ? 'wakes the on-call' : 'wakes nobody';
}

function times(float $x): string
{
    return str_pad(number_format($x, 1), 4, ' ', STR_PAD_LEFT);
}

echo 'budget: ',
    number_format(BUDGET * 30 * 24 * 60, 1), " min/month\n";
// error in the last 1 h and in the last 5 min
$cases = [
    [0.020, 0.030],  // outage happening
    [0.020, 0.0005], // outage already over
    [0.004, 0.004],  // slow burn: becomes a ticket
];
foreach ($cases as [$h1, $m5]) {
    echo '1h ', times(burn($h1)), 'x, 5min ',
        times(burn($m5)), 'x: ', decide($h1, $m5), PHP_EOL;
}
// share of the month's budget spent in 1 h
printf("1 h at 14.4x spends %.0f%%\n", 14.4 / (30 * 24) * 100);
```

```output
budget: 43.2 min/month
1h 20.0x, 5min 30.0x: wakes the on-call
1h 20.0x, 5min  0.5x: wakes nobody
1h  4.0x, 5min  4.0x: wakes nobody
1 h at 14.4x spends 2%
```

```notes
14 = "Both windows must agree."
29 = "The hour still carries the peak, the 5 min are already back: nobody is woken for nothing."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-degradacao.log

{{quiz:c2-incident-1}}

# In an incident, mitigate first; then, no blame

- I declare early, with a severity and a channel. The commander coordinates and doesn't code.
- I mitigate before understanding: roll back, turn off the flag, shift traffic. The root cause comes with the impact contained.
- Blameless postmortem: impact in numbers, a timeline and a few system-changing actions, each with an owner and deadline.

## incidente-sem-processo.log

{{quiz:c3-incident-1}}

## ideia.md

```md
# Mitigate first, understand later
- **Declare early**, with a SEV (severity) and a channel. A false alarm costs little.
- Three roles: the **commander** coordinates and doesn't touch the code, the **operator** executes, the **communicator** updates at a fixed interval.
- **Mitigate before understanding**: roll back, turn off the flag, shift the traffic. The root cause comes once the impact is contained.
- The timeline is recorded in the channel as it happens.
- **Blameless postmortem**: impact, timeline, contributing factors (more than one) and actions with owner and deadline.
```

```notes
6 = "Ask what in the system let the error through. \"More attention\" depends on memory and fails again."
```

```panel
kind = "flow"
title = "The playbook"
steps = [
  "page",
  "confirm impact",
  "declare SEV and channel",
  "did something change?",
  "communicate",
  "cause, calmly",
  "postmortem",
]
```

```panel
kind = "table"
title = "The same bug"
header = ["", "No process", "With process"]
rows = [
  ["time to detect", "23 min", "2 min"],
  ["time to mitigate", "71 min", "6 min"],
  ["affected", "100%", "5%"],
]
```

## rascunho-postmortem.txt

{{quiz:c3-incident-2}}

# Break it on purpose, a small piece at a time

- A chaos experiment tests a hypothesis: with this failure, a number the user feels stays where it is.
- I inject what production really does: an instance dies, the network slows, a dependency answers errors.
- I start small, and agree before starting when to stop and how to undo.

## ideia.md

```md
# An experiment, not a surprise
- **Steady state**: what normal looks like, in a number the user feels (successful logins, orders per minute).
- **Hypothesis**: "with this failure, that number stays within this band".
- **Fault**: something production really does: a dead instance, a slow network, errors from a dependency, a full disk.
- **Blast radius**: who can be hurt. Staging first, then a small slice of production; widen only after a pass.
- **Stop rule** and how to remove the fault, agreed before the start, with someone watching.
- A weakness you already know about is a ticket, not an experiment: fix it first.
- Automate what passed.
```

```panel
kind = "flow"
title = "One experiment"
steps = [
  "steady state",
  "hypothesis",
  "small slice",
  "inject the fault",
  "watch, stop if needed",
  "fix, then widen",
]
```

## Experiment.java

```java
public class Experiment {
    static final int TIMEOUT_MS = 200;
    static final int STOCK_MS = 40 + 300; // 300 injected

    // one checkout while the stock service is slow
    static boolean checkout(boolean fallback) {
        if (STOCK_MS <= TIMEOUT_MS) return true;
        return fallback; // cached stock answers instead
    }

    static void run(boolean fallback) {
        System.out.println("fallback=" + fallback);
        for (int percent : new int[] {1, 5, 25}) {
            int users = 1000 * percent / 100;
            int ok = 0;
            for (int u = 0; u < users; u++)
                if (checkout(fallback)) ok++;
            int rate = 100 * ok / users;
            System.out.printf("  %d users: %d%% ok%n",
                users, rate);
            if (rate < 99) {
                System.out.println("  stop: remove the delay");
                return;
            }
        }
        System.out.println("  hypothesis held");
    }

    public static void main(String[] args) {
        run(false);
        run(true);
    }
}
```

```output
fallback=false
  10 users: 0% ok
  stop: remove the delay
fallback=true
  10 users: 100% ok
  50 users: 100% ok
  250 users: 100% ok
  hypothesis held
```

```notes
14 = "1%, then 5%, then 25% of 1,000 users: each step runs only after the one before it passed."
21 = "The stop rule was written before the run: under 99% of checkouts, remove the delay."
```

```kotlin name=experiment.kt
const val LIMIT_MS = 200
const val STOCK_MS = 40 + 300 // 300 injected

// one checkout while the stock service is slow
fun checkout(fallback: Boolean): Boolean =
    STOCK_MS <= LIMIT_MS || fallback // cached stock answers

fun experiment(fallback: Boolean) {
    println("fallback=$fallback")
    for (percent in listOf(1, 5, 25)) {
        val users = 1000 * percent / 100
        val ok = (1..users).count { checkout(fallback) }
        val rate = 100 * ok / users
        println("  $users users: $rate% ok")
        if (rate < 99) {
            println("  stop: remove the delay")
            return
        }
    }
    println("  hypothesis held")
}

fun main() {
    experiment(false)
    experiment(true)
}
```

```output
fallback=false
  10 users: 0% ok
  stop: remove the delay
fallback=true
  10 users: 100% ok
  50 users: 100% ok
  250 users: 100% ok
  hypothesis held
```

```notes
10 = "1%, then 5%, then 25% of 1,000 users: each step runs only after the previous one passed."
15 = "The stop rule was written beforehand: below 99% of checkouts, remove the delay."
```

```python name=experiment.py
import asyncio

TIMEOUT_S = 0.2
STOCK_S = 0.04 + 0.3  # 300 ms injected


async def checkout(fallback: bool) -> bool:
    try:  # one checkout while the stock service is slow
        async with asyncio.timeout(TIMEOUT_S):
            await asyncio.sleep(STOCK_S)
        return True
    except TimeoutError:
        return fallback  # cached stock answers instead


async def experiment(fallback: bool) -> None:
    print(f"fallback={fallback}")
    for percent in (1, 5, 25):
        users = 1000 * percent // 100
        calls = (checkout(fallback) for _ in range(users))
        ok = sum(await asyncio.gather(*calls))
        rate = 100 * ok // users
        print(f"  {users} users: {rate}% ok")
        if rate < 99:
            print("  stop: remove the delay")
            return
    print("  hypothesis held")


asyncio.run(experiment(fallback=False))
asyncio.run(experiment(fallback=True))
```

```output
fallback=False
  10 users: 0% ok
  stop: remove the delay
fallback=True
  10 users: 100% ok
  50 users: 100% ok
  250 users: 100% ok
  hypothesis held
```

```notes
9 = "At 200 ms asyncio.timeout cancels the wait and raises TimeoutError."
18 = "1%, then 5%, then 25% of 1,000 users: each step runs only after the one before it passed."
24 = "Stop rule written before the run: under 99% of checkouts, remove the delay."
```

```go name=experiment.go
package main

import (
	"context"
	"fmt"
	"time"
)

const (
	timeout   = 200 * time.Millisecond
	stockTime = (40 + 300) * time.Millisecond // 300 injected
)

// simulated: says at once whether the answer fits the deadline
func stock(ctx context.Context) error {
	deadline, _ := ctx.Deadline()
	if time.Until(deadline) < stockTime {
		return context.DeadlineExceeded
	}
	return nil
}

// one checkout while the stock service is slow
func checkout(fallback bool) bool {
	ctx, cancel := context.WithTimeout(context.Background(), timeout)
	defer cancel()
	if err := stock(ctx); err != nil {
		return fallback // cached stock answers instead
	}
	return true
}

func run(fallback bool) {
	fmt.Printf("fallback=%t\n", fallback)
	for _, percent := range []int{1, 5, 25} {
		users := 1000 * percent / 100
		ok := 0
		for range users {
			if checkout(fallback) {
				ok++
			}
		}
		rate := 100 * ok / users
		fmt.Printf("  %d users: %d%% ok\n", users, rate)
		if rate < 99 {
			fmt.Println("  stop: remove the delay")
			return
		}
	}
	fmt.Println("  hypothesis held")
}

func main() {
	run(false)
	run(true)
}
```

```output
fallback=false
  10 users: 0% ok
  stop: remove the delay
fallback=true
  10 users: 100% ok
  50 users: 100% ok
  250 users: 100% ok
  hypothesis held
```

```notes
17 = "Simulated: the stock service says at once whether it fits the deadline."
36 = "1%, then 5%, then 25% of 1,000 users: each step runs only after the one before it passed."
45 = "The stop rule was written before the run: under 99% of checkouts, remove the delay."
```

```typescript name=experiment.ts
import { setTimeout as sleep } from "node:timers/promises";

const TIMEOUT_MS = 200;
const STOCK_MS = 40 + 300; // 300 injected

// one checkout while the stock service is slow
async function checkout(fallback: boolean): Promise<boolean> {
  const signal = AbortSignal.timeout(TIMEOUT_MS);
  try {
    await sleep(STOCK_MS, undefined, { signal });
    return true;
  } catch {
    return fallback; // cached stock answers instead
  }
}

async function experiment(fallback: boolean): Promise<void> {
  console.log(`fallback=${fallback}`);
  for (const percent of [1, 5, 25]) {
    const users = (1000 * percent) / 100;
    const calls = Array.from({ length: users }, () => checkout(fallback));
    const ok = (await Promise.all(calls)).filter(Boolean).length;
    const rate = Math.floor((100 * ok) / users);
    console.log(`  ${users} users: ${rate}% ok`);
    if (rate < 99) {
      console.log("  stop: remove the delay");
      return;
    }
  }
  console.log("  hypothesis held");
}

await experiment(false);
await experiment(true);
```

```output
fallback=false
  10 users: 0% ok
  stop: remove the delay
fallback=true
  10 users: 100% ok
  50 users: 100% ok
  250 users: 100% ok
  hypothesis held
```

```notes
8 = "After 200 ms the signal aborts the wait, and the awaited call rejects."
19 = "1%, then 5%, then 25% of 1,000 users: each step runs only after the one before it passed."
25 = "The stop rule was written before the run: under 99% of checkouts, remove the delay."
```

```php name=experiment.php
<?php

declare(strict_types=1);

const LIMIT_MS = 200;
const STOCK_MS = 40 + 300; // 300 injected

// one checkout with the stock service slow
function checkout(bool $planB, int $stockMs): bool
{
    if ($stockMs <= LIMIT_MS) {
        return true;
    }
    return $planB; // the cached stock answers instead
}

function run(bool $planB): void
{
    echo 'planB=', $planB ? 'true' : 'false', PHP_EOL;
    foreach ([1, 5, 25] as $percent) {
        $users = intdiv(1000 * $percent, 100);
        $ok = 0;
        for ($u = 0; $u < $users; $u++) {
            if (checkout($planB, STOCK_MS)) {
                $ok++;
            }
        }
        $rate = intdiv(100 * $ok, $users);
        printf("  %d users: %d%% ok\n", $users, $rate);
        if ($rate < 99) {
            echo "  stop: remove the delay\n";
            return;
        }
    }
    echo "  hypothesis held\n";
}

run(false);
run(true);
```

```output
planB=false
  10 users: 0% ok
  stop: remove the delay
planB=true
  10 users: 100% ok
  50 users: 100% ok
  250 users: 100% ok
  hypothesis held
```

```notes
20 = "1%, then 5%, then 25% of 1,000 users: each step only runs after the previous one passed."
30 = "The stop rule was written beforehand: below 99% of checkouts, remove the delay."
```

## incidente-experimento.log

{{quiz:c4-incident-2}}

# Know when you run out

- Capacity is what one instance serves while still meeting the SLO, measured by a load test, not guessed.
- Demand has two parts: the trend and the events someone already scheduled.
- I compare when demand passes capacity with how long adding more takes, and act before.

## ideia.md

```md
# Plan before the ceiling
- **Demand**: organic growth (the trend) plus planned events (launch, campaign, a big new customer). Ask the business: the graph cannot know.
- Turn business units into load: orders per minute into requests and queries, and measure again after big releases.
- **Usable capacity**: the highest rate one instance sustains with the SLO still met, found with a load test using production's mix.
- **Headroom**: the gap kept for a failure and for a forecast that turns out wrong.
- **Lead time**: a quota, a purchase or a data split takes days or months. Autoscaling only helps within what is already there.
- Test the whole path: more copies of one tier do not help when another is full.
```

```panel
kind = "table"
title = "What the plan answers"
header = ["Question", "Source"]
rows = [
  ["How much will arrive?", "trend + the business calendar"],
  ["How much does one serve?", "load test against the SLO"],
  ["When must we act?", "date it runs out - lead time"],
]
```

## Capacity.java

```java
import java.util.List;

public class Capacity {
    // one load-test step of a single instance
    record Step(int rps, int p99Ms) {}

    static int usable(List<Step> test, int sloMs) {
        return test.stream()
            .filter(s -> s.p99Ms() <= sloMs)
            .mapToInt(Step::rps).max().orElse(0);
    }

    public static void main(String[] args) {
        List<Step> app = List.of(
            new Step(100, 80), new Step(200, 95),
            new Step(300, 140), new Step(400, 900));
        int perApp = usable(app, 300);
        int database = 1400; // req/s it sustains, same test
        System.out.println("usable per app: " + perApp);
        for (int n : new int[] {4, 6, 12}) {
            int apps = n * perApp;
            System.out.printf("%2d apps: system %d (%s)%n",
                n, Math.min(apps, database),
                apps < database ? "apps" : "database");
        }
    }
}
```

```output
usable per app: 300
 4 apps: system 1200 (apps)
 6 apps: system 1400 (database)
12 apps: system 1400 (database)
```

```notes
9 = "The 400 req/s step still answers, but at 900 ms: past the SLO, so it is not usable capacity."
18 = "The database was measured in the same test. Past 1,400, more application copies change nothing."
```

```kotlin name=capacity.kt
// one load-test step of a single instance
data class Step(val rps: Int, val p99Ms: Int)

fun usable(test: List<Step>, sloMs: Int): Int =
    test.filter { it.p99Ms <= sloMs }.maxOfOrNull { it.rps } ?: 0

fun main() {
    val app = listOf(
        Step(100, 80), Step(200, 95),
        Step(300, 140), Step(400, 900),
    )
    val perApp = usable(app, sloMs = 300)
    val database = 1400 // req/s it sustains, same test
    println("usable per app: $perApp")
    for (n in listOf(4, 6, 12)) {
        val apps = n * perApp
        val limit = if (apps < database) "apps" else "database"
        println("%2d apps: system %d (%s)"
            .format(n, minOf(apps, database), limit))
    }
}
```

```output
usable per app: 300
 4 apps: system 1200 (apps)
 6 apps: system 1400 (database)
12 apps: system 1400 (database)
```

```notes
10 = "The 400 req/s step still answers, but in 900 ms: past the SLO, it is not usable capacity."
13 = "The database was measured in the same test. Above 1,400, more copies of the app change nothing."
```

```python name=capacity.py
from typing import NamedTuple


class Step(NamedTuple):  # one load-test step of a single instance
    rps: int
    p99_ms: int


def usable(test: list[Step], slo_ms: int) -> int:
    within = (s.rps for s in test if s.p99_ms <= slo_ms)
    return max(within, default=0)


app = [Step(100, 80), Step(200, 95),
       Step(300, 140), Step(400, 900)]
per_app = usable(app, slo_ms=300)
database = 1400  # req/s it sustains, same test
print(f"usable per app: {per_app}")
for n in (4, 6, 12):
    apps = n * per_app
    limit = "apps" if apps < database else "database"
    print(f"{n:2} apps: system {min(apps, database)} ({limit})")
```

```output
usable per app: 300
 4 apps: system 1200 (apps)
 6 apps: system 1400 (database)
12 apps: system 1400 (database)
```

```notes
10 = "The 400 req/s step still answers, but at 900 ms: past the SLO, so it is not usable capacity."
17 = "The database was measured in the same test. Past 1,400, more application copies change nothing."
```

```go name=capacity.go
package main

import "fmt"

// one load-test step of a single instance
type Step struct{ rps, p99Ms int }

func usable(test []Step, sloMs int) int {
	best := 0
	for _, s := range test {
		if s.p99Ms <= sloMs {
			best = max(best, s.rps)
		}
	}
	return best
}

func main() {
	app := []Step{{100, 80}, {200, 95}, {300, 140}, {400, 900}}
	perApp := usable(app, 300)
	database := 1400 // req/s it sustains, same test
	fmt.Println("usable per app:", perApp)
	for _, n := range []int{4, 6, 12} {
		apps := n * perApp
		limit := "database"
		if apps < database {
			limit = "apps"
		}
		fmt.Printf("%2d apps: system %d (%s)\n",
			n, min(apps, database), limit)
	}
}
```

```output
usable per app: 300
 4 apps: system 1200 (apps)
 6 apps: system 1400 (database)
12 apps: system 1400 (database)
```

```notes
11 = "The 400 req/s step still answers, but at 900 ms: past the SLO, so it is not usable capacity."
21 = "The database was measured in the same test. Past 1,400, more application copies change nothing."
```

```typescript name=capacity.ts
// one load-test step of a single instance
type Step = { rps: number; p99Ms: number };

function usable(test: Step[], sloMs: number): number {
  const within = test.filter((s) => s.p99Ms <= sloMs);
  return Math.max(0, ...within.map((s) => s.rps));
}

const app: Step[] = [
  { rps: 100, p99Ms: 80 },
  { rps: 200, p99Ms: 95 },
  { rps: 300, p99Ms: 140 },
  { rps: 400, p99Ms: 900 },
];
const perApp = usable(app, 300);
const database = 1400; // req/s it sustains, same test
console.log(`usable per app: ${perApp}`);
for (const n of [4, 6, 12]) {
  const apps = n * perApp;
  const limit = apps < database ? "apps" : "database";
  const system = Math.min(apps, database);
  console.log(`${String(n).padStart(2)} apps: system ${system} (${limit})`);
}
```

```output
usable per app: 300
 4 apps: system 1200 (apps)
 6 apps: system 1400 (database)
12 apps: system 1400 (database)
```

```notes
5 = "The 400 req/s step still answers, but at 900 ms: past the SLO, so it is not usable capacity."
16 = "The database was measured in the same test. Past 1,400, more application copies change nothing."
```

```php name=capacity.php
<?php

declare(strict_types=1);

// one step of the load test of a single instance
final readonly class Step
{
    public function __construct(
        public int $rps,
        public int $p99Ms,
    ) {}
}

/** @param list<Step> $test */
function usable(array $test, int $sloMs): int
{
    $passing = array_filter($test, fn (Step $s) => $s->p99Ms <= $sloMs);
    return max([0, ...array_map(fn (Step $s) => $s->rps, $passing)]);
}

$app = [
    new Step(100, 80), new Step(200, 95),
    new Step(300, 140), new Step(400, 900),
];
$perApp = usable($app, 300);
$database = 1400; // req/s it handles, same test
echo 'usable per app: ', $perApp, PHP_EOL;
foreach ([4, 6, 12] as $n) {
    $apps = $n * $perApp;
    printf("%2d apps: system %d (%s)\n",
        $n, min($apps, $database),
        $apps < $database ? 'apps' : 'database');
}
```

```output
usable per app: 300
 4 apps: system 1200 (apps)
 6 apps: system 1400 (database)
12 apps: system 1400 (database)
```

```notes
17 = "The 400 req/s step still answers, but in 900 ms: past the SLO, so it is not usable capacity."
26 = "The database was measured in the same test. Above 1,400, more copies of the application change nothing."
```

## armadilha-previsao.java

{{quiz:c5-trap-1}}

# Going deeper: what the interviewer digs into

- If rolling back doesn't fix it, I look for what changed outside my code and keep mitigating without the cause.
- I communicate at the agreed interval, even with no news.
- 99.99% is a cost calculation: 4 min a month demands failover, automatic rollback and isolated dependencies.

## incidente-rollback.log

{{quiz:c4-incident-1}}

## produto.md

```md
# When they ask for more nines
- 99.99% is 4.3 min a month: automatic failover, automatic rollback and isolated dependencies.
- Promising more than the chain of dependencies allows needs async, cache or **degraded mode**: accept the payment and run the anti-fraud check later, in low-risk cases.
- A budget that blows up every month: the SLO or the architecture is wrong, not the team.
- A service always far above its SLO: customers start depending on what nobody promised.
```

```panel
kind = "list"
title = "To prove degraded mode works"
items = [
  "5% canary driven by burn (Argo Rollouts, Flagger).",
  "Toxiproxy with Testcontainers, to inject latency in an integration test.",
]
```
