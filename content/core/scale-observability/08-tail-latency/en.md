+++
title = "Tail latency"
npc = "Mr. Quintino Cauda"
hello = [
  "Everyone watches the middle of the queue. I stand at its end.",
  "One slow call in a hundred sounds small until your screen makes a hundred calls.",
]
after = "The tail does not go away. You decide how much of it the user has to feel."

[techniques.count-the-fan-out]
name = "Count the fan-out"
desc = "An answer that waits for n calls is slow if any one is; work out the percentile each dependency has to meet."

[techniques.measure-from-the-due-time]
name = "Measure from the due time"
desc = "Time each request from when it should have left; whoever waits for the previous one hides the ones stuck in line."

[techniques.hedge-after-p95]
name = "Send a late copy"
desc = "With no answer past the p95, repeat a read on another replica, take the first success and cap the share of copies."

[techniques.spend-the-remaining-time]
name = "Spend the time that is left"
desc = "Pass the remaining deadline along and return a partial answer when an optional piece does not arrive."
+++

# The rare becomes common

- You saw percentiles and averages in Logs, metrics and traces. Here the question is what happens when one answer depends on many.
- With **fan-out**, a single slow call makes the whole answer slow.
- The more calls, the higher the percentile you have to care about in each dependency.

## idea.md

```md
# The screen waits for the slowest
- A screen gathers price, stock, shipping and reviews in parallel. It finishes when the **last** one arrives.
- If each call is slow 1 time in 100 and they are independent, the chance that all go well is 0.99 multiplied by itself, once per call.
- In sequence or in parallel the logic holds: each call is one more ticket in the bad lottery.
- Fewer calls (batching, aggregation) lowers the chance without speeding up any service.
```

## FanOut.java

```java
import java.util.Locale;

public class FanOut {
    public static void main(String[] args) {
        Locale.setDefault(Locale.US);
        double fast = 0.99;
        for (int n : new int[] {1, 10, 50, 100}) {
            double all = Math.pow(fast, n);
            System.out.printf("fan-out %3d: %.1f%% of screens slow%n",
                n, 100 * (1 - all));
        }
    }
}
```

```output
fan-out   1: 1.0% of screens slow
fan-out  10: 9.6% of screens slow
fan-out  50: 39.5% of screens slow
fan-out 100: 63.4% of screens slow
```

```notes
8 = "All fast: multiply the chance of each one."
```

```python name=fan_out.py
DECIMAL = "."
fast = 0.99
for n in (1, 10, 50, 100):
    all_fast = fast**n
    share = f"{100 * (1 - all_fast):.1f}".replace(".", DECIMAL)
    print(f"fan-out {n:3}: {share}% of screens slow")
```

```output
fan-out   1: 1.0% of screens slow
fan-out  10: 9.6% of screens slow
fan-out  50: 39.5% of screens slow
fan-out 100: 63.4% of screens slow
```

```notes
4 = "All fast: multiply the chance of each one."
```

```go name=fan_out.go
package main

import (
	"fmt"
	"math"
	"strings"
)

const (
	fast    = 0.99
	decimal = "."
)

func main() {
	for _, n := range []int{1, 10, 50, 100} {
		allFast := math.Pow(fast, float64(n))
		share := fmt.Sprintf("%.1f", 100*(1-allFast))
		share = strings.Replace(share, ".", decimal, 1)
		fmt.Printf("fan-out %3d: %s%% of screens slow\n", n, share)
	}
}
```

```output
fan-out   1: 1.0% of screens slow
fan-out  10: 9.6% of screens slow
fan-out  50: 39.5% of screens slow
fan-out 100: 63.4% of screens slow
```

```notes
16 = "All fast: multiply the chance of each one."
```

```typescript name=fan-out.ts
const oneDecimal = new Intl.NumberFormat("en-US", {
  minimumFractionDigits: 1,
  maximumFractionDigits: 1,
});
const fast = 0.99;

for (const n of [1, 10, 50, 100]) {
  const all = fast ** n;
  const share = oneDecimal.format(100 * (1 - all));
  const count = String(n).padStart(3);
  console.log(`fan-out ${count}: ${share}% of screens slow`);
}
```

```output
fan-out   1: 1.0% of screens slow
fan-out  10: 9.6% of screens slow
fan-out  50: 39.5% of screens slow
fan-out 100: 63.4% of screens slow
```

```notes
8 = "All fast: multiply the chance of each one."
```

```kotlin name=fan_out.kt
import java.util.Locale
import kotlin.math.pow

fun main() {
    val fast = 0.99
    for (n in listOf(1, 10, 50, 100)) {
        val all = fast.pow(n)
        val line = "fan-out %3d: %.1f%% of screens slow"
        println(line.format(Locale.US, n, 100 * (1 - all)))
    }
}
```

```output
fan-out   1: 1.0% of screens slow
fan-out  10: 9.6% of screens slow
fan-out  50: 39.5% of screens slow
fan-out 100: 63.4% of screens slow
```

```notes
7 = "All fast: multiply the chance of each one."
```

```panel
kind = "bars"
title = "Slow screens, with 1% of calls slow"
unit = "%"
items = [
  { label = "1 call", value = 1.0, color = "ok", text = "1%" },
  { label = "10 calls", value = 9.6, color = "acento", text = "9.6%" },
  { label = "100 calls", value = 63.4, color = "erro", text = "63.4%" },
]
```

## incidente-vitrine.log

{{quiz:c1-incident-1}}

# Where the tail comes from

- The tail usually comes from **waiting**, not computing: queue, pause, contention, cold cache.
- Near saturation the queue grows far faster than the load.
- A test that sends the next request only after the answer hides the waiting.

## idea.md

```md
# Where the time hides
- **Queue**: with one server and random arrivals, the average wait grows like u/(1−u), where u is how busy it is. From 80% to 90% it more than doubles.
- **Pauses**: garbage collection, compaction, checkpoint.
- **Contention**: noisy neighbour, lock, connection pool. **Cold**: empty cache, new connection.
- **Coordinated omission**: the load generator stays stuck on the slow answer and stops sending the ones that would follow. The report shows one bad sample where a hundred users waited.
```

## Omission.java

```java
public class Omission {
    public static void main(String[] args) {
        long free = 0, stalled = 0, felt = 0;
        for (int i = 0; i < 1000; i++) {
            long due = i * 10L;               // one every 10 ms
            long service = i == 500 ? 1000 : 1;
            long start = Math.max(due, free);
            free = start + service;
            if (service > 100) stalled++;
            if (free - due > 100) felt++;
        }
        System.out.println("slow for the server: " + stalled);
        System.out.println("slow for the user:   " + felt);
    }
}
```

```output
slow for the server: 1
slow for the user:   100
```

```notes
9 = "Counting service time only sees one stall."
10 = "Counting from the due time sees the queue it created."
```

```python name=omission.py
free = stalled = felt = 0
for i in range(1000):
    due = i * 10  # one every 10 ms
    service = 1000 if i == 500 else 1
    start = max(due, free)
    free = start + service
    if service > 100:
        stalled += 1
    if free - due > 100:
        felt += 1
print(f"slow for the server: {stalled}")
print(f"slow for the user:   {felt}")
```

```output
slow for the server: 1
slow for the user:   100
```

```notes
7 = "Counting service time only sees one stall."
9 = "Counting from the due time sees the queue it created."
```

```go name=omission.go
package main

import "fmt"

func main() {
	free, stalled, felt := 0, 0, 0
	for i := range 1000 {
		due := i * 10 // one every 10 ms
		service := 1
		if i == 500 {
			service = 1000
		}
		free = max(due, free) + service
		if service > 100 {
			stalled++
		}
		if free-due > 100 {
			felt++
		}
	}
	fmt.Println("slow for the server:", stalled)
	fmt.Println("slow for the user:  ", felt)
}
```

```output
slow for the server: 1
slow for the user:   100
```

```notes
14 = "Counting service time only sees one stall."
17 = "Counting from the due time sees the queue it created."
```

```typescript name=omission.ts
let free = 0;
let stalled = 0;
let felt = 0;
for (let i = 0; i < 1000; i++) {
  const due = i * 10; // one every 10 ms
  const service = i === 500 ? 1000 : 1;
  const start = Math.max(due, free);
  free = start + service;
  if (service > 100) stalled++;
  if (free - due > 100) felt++;
}
console.log(`slow for the server: ${stalled}`);
console.log(`slow for the user:   ${felt}`);
```

```output
slow for the server: 1
slow for the user:   100
```

```notes
9 = "Counting service time only sees one stall."
10 = "Counting from the due time sees the queue it created."
```

```kotlin name=omission.kt
fun main() {
    var free = 0
    var stalled = 0
    var felt = 0
    for (i in 0..<1000) {
        val due = i * 10 // one every 10 ms
        val service = if (i == 500) 1000 else 1
        free = maxOf(due, free) + service
        if (service > 100) stalled++
        if (free - due > 100) felt++
    }
    println("slow for the server: $stalled")
    println("slow for the user:   $felt")
}
```

```output
slow for the server: 1
slow for the user:   100
```

```notes
9 = "Counting service time only sees one stall."
10 = "Counting from the due time sees the queue it created."
```


## incidente-pausa.log

{{quiz:c2-incident-1}}

# Asking twice, with judgement

- A **hedged request** repeats the call on another replica when the first one takes long.
- It only leaves after the p95, so it weighs little.
- It suits idempotent reads, with a cap on the share of copies.

## idea.md

```md
# A copy of the call
- No answer past the p95: send the same read to **another** replica. Take the first success and cancel the other.
- On a normal day, only about 5 calls in 100 get a copy.
- **Cap**: limit copies to a share of the traffic.
- Only repeat what may run twice. A write needs an idempotency key.
- Before turning the copy on, find out why those calls are slow.
```

```panel
kind = "flow"
title = "A hedged read"
steps = [
  "send to replica A",
  "the p95 passes with no answer",
  "send to replica B",
  "keep the first success",
  "cancel the other",
]
```

## incidente-reserva.log

{{quiz:c3-incident-1}}

# Living with the deadline

- Each stage gets the **time that is left**, not a full timeout.
- What is optional may be missing from the answer.
- Percentiles do not add up: measure end to end.

## idea.md

```md
# The latency budget
- The user has one deadline. Stage 3 has to know how much stages 1 and 2 already spent. A **propagated deadline** (gRPC's deadline) carries that along.
- When the deadline is over, stop the work: nobody will read the answer.
- **Partial answer**: late recommendations become an empty list; the price does not.
- The p99 of the total is not the sum of the stages' p99s. A budget per stage is a guide; what counts is measuring the whole request.
```

## incidente-prazo.log

{{quiz:c4-incident-1}}
