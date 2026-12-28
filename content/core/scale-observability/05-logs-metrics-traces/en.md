+++
title = "Logs, metrics and traces"
npc = "Mr. Ezequiel Fiação"
hello = [
  "See that cable? I know where it comes from and where it goes.",
  "A label on each end. Without a label, it's just wire in the dark.",
]
after = "Same number from start to finish. That way every defect has an address."

[techniques.percentile-not-average]
name = "Percentile, not average"
desc = "Latency is read at the p99 of a histogram summed across instances; the average hides the slow calls."

[techniques.propagate-traceparent]
name = "Propagate the traceparent"
desc = "An HTTP client created by the builder injects the traceparent, and the next service continues the same trace."

[techniques.low-cardinality-tags]
name = "Few-valued tags"
desc = "A metric tag has only a few values (method, status, route); the order id goes in the span or the log."
+++

# Three signals, one id

- A metric alerts, a trace shows where, a log explains why, and the trace id links the three.
- In a synchronous chain the caller inherits the slowness: I look for the span that spends the time by itself.
- Time inside the service, with no external call: I open the profiler.

## ideia.md

```md
# Metric alerts, trace shows, log explains
- **Metric**: did it get worse? By how much? Cheap and aggregated, good for alerting.
- **Trace**: where, among the services, the time went.
- **Log**: why. Expensive detail that grows with traffic.
- What links the three is the same **trace id** in every span and every log line.
- Automatic **instrumentation**: Spring measures HTTP and JDBC (Java Database Connectivity). Manual: the business operation.
```

```notes
3 = "Spans form a tree: the caller's time includes its children's. The cause is the span that spends the time by itself."
5 = "Monitoring answers what you predicted (\"did the CPU pass 80%?\"). Observability answers what you didn't, by crossing the signals."
```

```typescript name=ideia.md
# Metric alerts, trace shows, log explains
- **Metric**: did it get worse? By how much? Cheap and aggregated, good for alerting.
- **Trace**: where, across the services, the time went.
- **Log**: why. Expensive detail that grows with traffic.
- What links the three is the same **trace id** on every span and every log line.
- **Instrumentation**: OpenTelemetry has packages that measure HTTP and database calls on their own. Manual: the business operation.
```

```notes
3 = "Spans form a tree: the caller's time includes the children's. The cause is the span that spends the time on its own."
5 = "Monitoring answers what you foresaw (\"did CPU pass 80%?\"). Observability answers what you didn't, crossing the signals."
```

```php name=ideia.md
# Metric alerts, trace shows, log explains
- **Metric**: did it get worse? By how much? Cheap and aggregated, good for alerting.
- **Trace**: where, among the services, the time went.
- **Log**: why. Expensive detail that grows with traffic.
- What links the three is the same **trace id** in every span and every log line.
- Automatic **instrumentation** in PHP: the `opentelemetry` extension and packages that measure HTTP and database. Manual: the business operation.
```

```notes
3 = "Spans form a tree: the caller's time includes its children's. The cause is the span that spends the time by itself."
5 = "Monitoring answers what you predicted (\"did the CPU pass 80%?\"). Observability answers what you didn't, by crossing the signals."
```

```panel
kind = "table"
track = "java"
title = "The signals in Spring Boot 3"
header = ["Signal", "Answers", "Cost", "Tool"]
rows = [
  ["Metric", "did it get worse? by how much?", "low and fixed", "Micrometer + Actuator"],
  ["Trace", "where did the time go?", "medium, with sampling", "Micrometer Tracing + OpenTelemetry"],
  ["Log", "what happened?", "high, grows with traffic", "SLF4J + Logback, traceId in the MDC (Mapped Diagnostic Context)"],
  ["Profile", "which line did the CPU go to?", "low, with sampling", "JFR (Java Flight Recorder)"],
]
```

## incidente-checkout.log

{{quiz:c1-incident-1}}

# The trace id travels in the header

- The trace id is the same at every hop; only the parent span changes.
- It travels in the traceparent. In Java it lives in a ThreadLocal: a thread switch or a client created with new splits the trace.
- In Spring, I always take the HTTP client from the injected builder. With Kafka, I turn observation-enabled on in the template and the listener.

## ideia.md

```md
# The trace id travels in the header
- The 1st service creates the **trace id**. Each operation becomes a **span**, with the id of its parent span.
- When it calls the next one, the instrumentation injects the `traceparent` header: `00-<trace id>-<parent span>-<flags>`. It is the W3C (World Wide Web Consortium) standard.
- Like package tracking: if a hub swaps the label, tracking stops there.
- Inside a Java service the context lives in a **ThreadLocal**: a new thread is born without it.
- In **Kafka** the traceparent goes in the message headers. In Spring Kafka, the observation that writes and reads those headers comes turned off on the template and the listener.
```

```typescript name=ideia.md
# The trace id travels in the header
- The 1st service creates the **trace id**. Each operation becomes a **span**, with the parent span's id.
- When calling the next one, the instrumentation injects the `traceparent` header: `00-<trace id>-<parent span>-<flags>`. It is the W3C (World Wide Web Consortium) standard.
- Like parcel tracking: if a hub swaps the label, the tracking stops there.
- Inside a Node service the context lives in **AsyncLocalStorage** (`node:async_hooks`): it follows `await`, timers and callbacks of the same chain.
- In a **message queue** the traceparent goes in the message headers, which HTTP instrumentation does not touch.
```

```php name=ideia.md
# The trace id travels in the header
- The 1st service creates the **trace id**. Each operation becomes a **span**, with the id of its parent span.
- When it calls the next one, the service sends the `traceparent` header: `00-<trace id>-<parent span>-<flags>`. It is the W3C (World Wide Web Consortium) standard.
- Like package tracking: if a hub swaps the label, tracking stops there.
- A PHP variable doesn't cross the network: the context only reaches the other service if it is sent.
- In a **message queue** the traceparent travels with the message, which HTTP instrumentation does not touch.
```

```panel
kind = "flow"
title = "The same trace, three hops"
steps = [
  "gateway creates the trace",
  "orders",
  "payments",
]
```

## Traceparent.java

```java
import java.util.*;

public class Traceparent {
    record Ctx(String trace, String span) {
        String header() {
            return "00-" + trace + "-" + span + "-01";
        }
        static Ctx read(Map<String, String> h) {
            var tp = h.get("traceparent");
            if (tp == null) return null;
            var p = tp.split("-");
            return new Ctx(p[1], p[2]);
        }
    }

    static final String[] CHAIN =
        {"gateway", "orders", "payments"};
    static final Random rnd = new Random(7);
    static final ThreadLocal<Ctx> mdc =
        new ThreadLocal<>();

    static String hex(int n) {
        var sb = new StringBuilder();
        for (int i = 0; i < n; i++)
            sb.append("%02x".formatted(rnd.nextInt(256)));
        return sb.toString();
    }

    static void hop(int i, Map<String, String> h,
                    boolean propagate) {
        var parent = Ctx.read(h);
        var trace = parent != null ? parent.trace() : hex(16);
        mdc.set(new Ctx(trace, hex(8)));
        System.out.println("[" + CHAIN[i] + "] trace="
            + trace.substring(0, 8) + " received");
        if (i == CHAIN.length - 1) return;
        var out = new HashMap<String, String>();
        if (propagate || i != 1)
            out.put("traceparent", mdc.get().header());
        hop(i + 1, out, propagate);
    }

    public static void main(String[] args) {
        System.out.println("with header:");
        hop(0, Map.of(), true);
        System.out.println("orders without header:");
        hop(0, Map.of(), false);
    }
}
```

```output
with header:
[gateway] trace=bba3bf02 received
[orders] trace=bba3bf02 received
[payments] trace=bba3bf02 received
orders without header:
[gateway] trace=1af97047 received
[orders] trace=1af97047 received
[payments] trace=c7020afc received
```

```notes
6 = "Version 00, 32-hex trace id, 16-hex parent span, 01 = sampled."
19 = "The role of the MDC (Mapped Diagnostic Context). An executor thread is born without it: see the JVM logs master."
38 = "The classic bug: orders calls without the header, e.g. with a client created with new."
```

```kotlin name=traceparent.kt
import kotlin.random.Random

data class Context(val trace: String, val span: String) {
    fun header() = "00-$trace-$span-01"

    companion object {
        fun read(headers: Map<String, String>): Context? =
            headers["traceparent"]?.split("-")?.let { (_, t, s) ->
                Context(t, s)
            }
    }
}

val chain = listOf("gateway", "orders", "payments")
val rnd = Random(7)
val current = ThreadLocal<Context>()

fun hex(bytes: Int) =
    rnd.nextBytes(bytes).joinToString("") { "%02x".format(it) }

fun hop(i: Int, headers: Map<String, String>, propagate: Boolean) {
    val parent = Context.read(headers)
    val trace = parent?.trace ?: hex(16)
    current.set(Context(trace, hex(8)))
    println("[${chain[i]}] trace=${trace.take(8)} received")
    if (i == chain.lastIndex) return
    val outgoing = buildMap {
        if (propagate || i != 1) {
            put("traceparent", current.get().header())
        }
    }
    hop(i + 1, outgoing, propagate)
}

fun main() {
    println("with header:")
    hop(0, emptyMap(), propagate = true)
    println("orders without header:")
    hop(0, emptyMap(), propagate = false)
}
```

```output
with header:
[gateway] trace=442322f5 received
[orders] trace=442322f5 received
[payments] trace=442322f5 received
orders without header:
[gateway] trace=ca41ff33 received
[orders] trace=ca41ff33 received
[payments] trace=cb382437 received
```

```notes
4 = "Version 00, 32-hex trace id, 16-hex parent span, 01 = sampled."
16 = "The role of the MDC (Mapped Diagnostic Context). An executor thread is born without it: see the JVM logging master."
28 = "The classic bug: orders calls without the header, e.g. with a client built by hand."
```

```python name=traceparent.py
import random
from contextvars import ContextVar
from dataclasses import dataclass


@dataclass(frozen=True)
class Ctx:
    trace_id: str
    span_id: str

    def header(self) -> str:
        return f"00-{self.trace_id}-{self.span_id}-01"

    @classmethod
    def read(cls, headers: dict[str, str]) -> "Ctx | None":
        if value := headers.get("traceparent"):
            _, trace_id, span_id, _ = value.split("-")
            return cls(trace_id, span_id)
        return None


CHAIN = ["gateway", "orders", "payments"]
rnd = random.Random(7)
current: ContextVar[Ctx] = ContextVar("current")


def hop(i: int, headers: dict[str, str], propagate: bool) -> None:
    parent = Ctx.read(headers)
    trace_id = parent.trace_id if parent else rnd.randbytes(16).hex()
    current.set(Ctx(trace_id, rnd.randbytes(8).hex()))
    print(f"[{CHAIN[i]}] trace={trace_id[:8]} received")
    if i == len(CHAIN) - 1:
        return
    outgoing = {}
    if propagate or CHAIN[i] != "orders":
        outgoing["traceparent"] = current.get().header()
    hop(i + 1, outgoing, propagate)


print("with header:")
hop(0, {}, propagate=True)
print("orders without header:")
hop(0, {}, propagate=False)
```

```output
with header:
[gateway] trace=38b4e652 received
[orders] trace=38b4e652 received
[payments] trace=38b4e652 received
orders without header:
[gateway] trace=f8c99d5d received
[orders] trace=f8c99d5d received
[payments] trace=5a67036f received
```

```notes
12 = "Version 00, 32-hex trace id, 16-hex parent span, 01 = sampled."
24 = "The job of the ThreadLocal, in Python: a value per thread and per asyncio task."
35 = "The classic bug: orders calls without the header."
```

```go name=traceparent.go
package main

import (
	"context"
	"fmt"
	"math/rand/v2"
	"net/http"
	"strings"
)

type Span struct{ TraceID, SpanID string }

func (s Span) Header() string {
	return "00-" + s.TraceID + "-" + s.SpanID + "-01"
}

func read(h http.Header) (Span, bool) {
	p := strings.Split(h.Get("traceparent"), "-")
	if len(p) != 4 {
		return Span{}, false
	}
	return Span{p[1], p[2]}, true
}

type spanKey struct{}

var (
	chain = []string{"gateway", "orders", "payments"}
	rnd   = rand.New(rand.NewPCG(7, 7))
)

func hop(i int, h http.Header, propagate bool) {
	parent, ok := read(h)
	id := parent.TraceID
	if !ok {
		id = fmt.Sprintf("%016x%016x", rnd.Uint64(), rnd.Uint64())
	}
	span := Span{id, fmt.Sprintf("%016x", rnd.Uint64())}
	ctx := context.WithValue(context.Background(), spanKey{}, span)
	fmt.Printf("[%s] trace=%s received\n", chain[i], id[:8])
	if i == len(chain)-1 {
		return
	}
	out := http.Header{}
	if propagate || chain[i] != "orders" {
		inject(ctx, out)
	}
	hop(i+1, out, propagate)
}

func inject(ctx context.Context, h http.Header) {
	span := ctx.Value(spanKey{}).(Span)
	h.Set("traceparent", span.Header())
}

func main() {
	fmt.Println("with header:")
	hop(0, http.Header{}, true)
	fmt.Println("orders without header:")
	hop(0, http.Header{}, false)
}
```

```output
with header:
[gateway] trace=f5c5ce19 received
[orders] trace=f5c5ce19 received
[payments] trace=f5c5ce19 received
orders without header:
[gateway] trace=4d444a0d received
[orders] trace=4d444a0d received
[payments] trace=90460516 received
```

```notes
14 = "Version 00, 32-hex trace id, 16-hex parent span, 01 = sampled."
39 = "Go has no storage per goroutine: what belongs to the request travels in a `context.Context`, passed as a parameter; an `*http.Request` carries one (`Context`, `WithContext`)."
45 = "The classic bug: orders calls without the header."
```

```typescript name=traceparent.ts
import { AsyncLocalStorage } from "node:async_hooks";
import { createHash } from "node:crypto";

type Ctx = { traceId: string; spanId: string };

const CHAIN = ["gateway", "orders", "payments"];
const current = new AsyncLocalStorage<Ctx>();
let draws = 0;

// ids from a counter: every run prints the same
function newId(bytes: number): string {
  const hash = createHash("sha256").update(`id ${draws++}`);
  return hash.digest("hex").slice(0, bytes * 2);
}

function toHeader({ traceId, spanId }: Ctx): string {
  return `00-${traceId}-${spanId}-01`;
}

function readHeader(headers: Headers): Ctx | undefined {
  const value = headers.get("traceparent");
  if (!value) return undefined;
  const [, traceId, spanId] = value.split("-");
  return { traceId, spanId };
}

function hop(i: number, headers: Headers, propagate: boolean): void {
  const traceId = readHeader(headers)?.traceId ?? newId(16);
  current.run({ traceId, spanId: newId(8) }, () => {
    console.log(`[${CHAIN[i]}] trace=${traceId.slice(0, 8)} received`);
    if (i === CHAIN.length - 1) return;
    const outgoing = new Headers();
    if (propagate || CHAIN[i] !== "orders") {
      outgoing.set("traceparent", toHeader(current.getStore()!));
    }
    hop(i + 1, outgoing, propagate);
  });
}

console.log("with header:");
hop(0, new Headers(), true);
console.log("orders without header:");
hop(0, new Headers(), false);
```

```output
with header:
[gateway] trace=327fbcaf received
[orders] trace=327fbcaf received
[payments] trace=327fbcaf received
orders without header:
[gateway] trace=b09b50f3 received
[orders] trace=b09b50f3 received
[payments] trace=444ea325 received
```

```notes
17 = "Version 00, 32-hex trace id, 16-hex parent span, 01 = sampled."
7 = "The role of Java's ThreadLocal, in Node: one value per chain of async calls, kept across `await`."
33 = "The classic bug: orders calls without the header."
```

```php name=traceparent.php
<?php

declare(strict_types=1);

use Random\Engine\Mt19937;
use Random\Randomizer;

final readonly class Ctx
{
    public function __construct(
        public string $trace,
        public string $span,
    ) {}

    public function header(): string
    {
        return "00-{$this->trace}-{$this->span}-01";
    }

    /** @param array<string, string> $headers */
    public static function read(array $headers): ?self
    {
        $tp = $headers['traceparent'] ?? null;
        if ($tp === null) {
            return null;
        }
        [, $trace, $span] = explode('-', $tp);
        return new self($trace, $span);
    }
}

const CHAIN = ['gateway', 'orders', 'payments'];

/** @param array<string, string> $headers */
function hop(
    int $i,
    array $headers,
    bool $propagate,
    Randomizer $rnd,
): void {
    $parent = Ctx::read($headers);
    $trace = $parent === null
        ? bin2hex($rnd->getBytes(16))
        : $parent->trace;
    $mine = new Ctx($trace, bin2hex($rnd->getBytes(8)));
    echo '[', CHAIN[$i], '] trace=',
        substr($trace, 0, 8), " received\n";
    if ($i === count(CHAIN) - 1) {
        return;
    }
    $out = $propagate || $i !== 1
        ? ['traceparent' => $mine->header()]
        : [];
    hop($i + 1, $out, $propagate, $rnd);
}

$rnd = new Randomizer(new Mt19937(7));
echo "with header:\n";
hop(0, [], true, $rnd);
echo "orders without header:\n";
hop(0, [], false, $rnd);
```

```output
with header:
[gateway] trace=aff08813 received
[orders] trace=aff08813 received
[payments] trace=aff08813 received
orders without header:
[gateway] trace=8eddda89 received
[orders] trace=8eddda89 received
[payments] trace=a74cf87f received
```

```notes
15 = "Version 00, 32-hex trace id, 16-hex parent span, 01 = sampled."
45 = "The context is an object of this operation. Whoever comes next only knows it through the header."
51 = "The classic bug: orders calls without the header, e.g. with a `curl_init()` that lacks it."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Metrics: percentile and cardinality

- I read latency at the p99: the average hides the tail.
- To sum instances, I publish the histogram and compute the percentile on the server.
- A metric tag has only a few values; ids go in the span or the log.

## ideia.md

```md
# The average lies, too many tags bring it down
- **Micrometer** is Spring's metrics facade, as SLF4J is for logs. It has **counter** (only goes up), **gauge** (goes up and down) and **timer**.
- The timer publishes only count, sum and max. Buckets come only with `percentiles-histogram`. The registry exports to Prometheus, Datadog or OTLP (OpenTelemetry Protocol).
- **Percentiles don't add up**: the average of the p99s is not the p99. Publish the buckets and the server computes it.
- Each combination of **tags** is a series. A good tag has few values. Ids go in the span or the log.
```

```notes
5 = "Default dashboard per service: RED, that is, rate, errors and duration of http.server.requests."
```

```typescript name=ideia.md
# The average lies, too many tags bring it down
- **prom-client** is a usual Node library for metrics (npm marks it as replaced by `@prometheus-io/client`): **Counter** (only goes up), **Gauge** (up and down), **Histogram** and **Summary**.
- A Histogram publishes a count per bucket, plus the sum and the total count. A Summary computes percentiles inside the process.
- **Percentiles don't add up**: the average of p99s is not the p99. Publish the buckets and let the server compute.
- Each combination of **tags** (labels, in Prometheus) is a series. A good tag has few values. Ids go on the span or in the log.
```

```notes
5 = "Standard per-service panel: RED, that is, rate, errors and duration of the requests."
```

```php name=ideia.md
# The average lies, too many tags bring it down
- **promphp/prometheus_client_php** is a usual metrics library: **Counter** (only goes up), **Gauge** (goes up and down), **Histogram** and **Summary**.
- A Histogram publishes a count per bucket, plus the sum and the total.
- **Percentiles don't add up**: the average of the p99s is not the p99. Publish the buckets and the server computes it.
- Each combination of **tags** (labels, in Prometheus) is a series. A good tag has few values. Ids go in the span or the log.
```

```notes
5 = "Default dashboard per service: RED, that is, rate, errors and duration of the requests."
```

```panel
kind = "table"
title = "Series of http.server.requests"
caption = "Each series with its histogram buckets."
header = ["Tag", "Series"]
rows = [
  ["`uri=/orders/{id}/pay`", "3"],
  ["`uri=/orders/88123/pay`", "7,323"],
]
```

## LatencyMeter.java

```java
import java.util.Arrays;

public class LatencyMeter {
    static long pct(long[] sorted, double p) {
        int i = (int) Math.ceil(p * sorted.length) - 1;
        return sorted[i];
    }

    public static void main(String[] args) {
        // 100 readings: 97 fast, 3 slow
        long[] ms = new long[100];
        for (int i = 0; i < 100; i++)
            ms[i] = i < 97 ? 180 + i % 10 : 1500;

        long[] sorted = ms.clone();
        Arrays.sort(sorted);
        double average = Arrays.stream(ms)
            .average().orElse(0);

        System.out.printf("average %.0f ms%n", average);
        for (int p : new int[] {50, 95, 99})
            System.out.println("p" + p + "   "
                + pct(sorted, p / 100.0) + " ms");
    }
}
```

```output
average 224 ms
p50   184 ms
p95   189 ms
p99   1500 ms
```

```notes
6 = "It is the exact percentile because we have every reading. Prometheus only has buckets and estimates."
20 = "3 slow ones in 100 raise the average by only 40 ms. The p99 shows 1.5 s."
```

```kotlin name=latencyMeter.kt
import kotlin.math.ceil

fun List<Long>.percentile(p: Int): Long =
    this[ceil(p / 100.0 * size).toInt() - 1]

fun main() {
    // 100 readings: 97 fast, 3 slow
    val ms = List(100) { if (it < 97) 180L + it % 10 else 1500L }
    val ordered = ms.sorted()

    println("average %.0f ms".format(ms.average()))
    for (p in listOf(50, 95, 99)) {
        println("p$p   ${ordered.percentile(p)} ms")
    }
}
```

```output
average 224 ms
p50   184 ms
p95   189 ms
p99   1500 ms
```

```notes
4 = "It is the exact percentile because we have every reading. Prometheus only has buckets and estimates."
11 = "3 slow ones in 100 lift the average by only 40 ms. The p99 shows 1.5 s."
```

```python name=latency_meter.py
from math import ceil
from statistics import fmean


def percentile(ordered: list[int], p: int) -> int:
    return ordered[ceil(p * len(ordered) / 100) - 1]


# 100 readings: 97 fast, 3 slow
ms = [180 + i % 10 for i in range(97)] + [1500] * 3
ordered = sorted(ms)

print(f"average {fmean(ms):.0f} ms")
for p in (50, 95, 99):
    print(f"p{p}   {percentile(ordered, p)} ms")
```

```output
average 224 ms
p50   184 ms
p95   189 ms
p99   1500 ms
```

```notes
6 = "It is the exact percentile because we have every reading. From a Prometheus histogram, it is only an estimate."
13 = "3 slow ones in 100 raise the average by only 40 ms. The p99 shows 1.5 s."
```

```go name=latency_meter.go
package main

import (
	"fmt"
	"slices"
)

func percentile(sorted []int, p int) int {
	rank := (p*len(sorted) + 99) / 100 // rounds up
	return sorted[rank-1]
}

func main() {
	// 100 readings: 97 fast, 3 slow
	ms := make([]int, 100)
	total := 0
	for i := range ms {
		ms[i] = 1500
		if i < 97 {
			ms[i] = 180 + i%10
		}
		total += ms[i]
	}
	sorted := slices.Clone(ms)
	slices.Sort(sorted)

	average := float64(total) / float64(len(ms))
	fmt.Printf("average %.0f ms\n", average)
	for _, p := range []int{50, 95, 99} {
		fmt.Printf("p%d   %d ms\n", p, percentile(sorted, p))
	}
}
```

```output
average 224 ms
p50   184 ms
p95   189 ms
p99   1500 ms
```

```notes
9 = "It is the exact percentile because we have every reading. From a Prometheus histogram, it is only an estimate."
27 = "3 slow ones in 100 raise the average by only 40 ms. The p99 shows 1.5 s."
```

```typescript name=latency-meter.ts
function percentile(sorted: number[], p: number): number {
  return sorted[Math.ceil((p * sorted.length) / 100) - 1];
}

// 100 readings: 97 fast, 3 slow
const ms = Array.from({ length: 100 }, (_, i) =>
  i < 97 ? 180 + (i % 10) : 1500,
);
const sorted = ms.toSorted((a, b) => a - b);
const mean = ms.reduce((total, n) => total + n, 0) / ms.length;

console.log(`average ${mean.toFixed(0)} ms`);
for (const p of [50, 95, 99]) {
  console.log(`p${p}   ${percentile(sorted, p)} ms`);
}
```

```output
average 224 ms
p50   184 ms
p95   189 ms
p99   1500 ms
```

```notes
2 = "It is the exact percentile because we have every reading. From a Prometheus histogram you only get an estimate."
9 = "Without `(a, b) => a - b`, numbers are sorted as text: 1500 would come before 180."
10 = "3 slow ones in 100 raise the average by only 40 ms. The p99 shows 1.5 s."
```

```php name=latency_meter.php
<?php

declare(strict_types=1);

/** @param list<int> $sorted */
function percentile(array $sorted, int $p): int
{
    $position = intdiv($p * count($sorted) + 99, 100); // rounds up
    return $sorted[$position - 1];
}

// 100 readings: 97 fast, 3 slow
$ms = [];
for ($i = 0; $i < 100; $i++) {
    $ms[] = $i < 97 ? 180 + $i % 10 : 1500;
}
$sorted = $ms;
sort($sorted);

printf("average %.0f ms\n", array_sum($ms) / count($ms));
foreach ([50, 95, 99] as $p) {
    printf("p%d   %d ms\n", $p, percentile($sorted, $p));
}
```

```output
average 224 ms
p50   184 ms
p95   189 ms
p99   1500 ms
```

```notes
8 = "It is the exact percentile because we have every reading. A Prometheus histogram only gives an estimate."
20 = "3 slow ones in 100 raise the average by only 40 ms. The p99 shows 1.5 s."
```

## incidente-prometheus.log

{{quiz:c3-incident-1}}

# Wiring it into Spring Boot without losing the trace

- An Observation gives me a timer and a span at once; what has many values goes as highCardinality, only on the span.
- Boot's default keeps 10% of traces, decided at the head: an error may be left out.
- To keep every error, I send 100% to the Collector and do tail sampling.

## ideia.md

```md
# Observation: a timer and a span at once
- In Spring Boot 3, an **Observation** becomes a timer and a span. `lowCardinality` becomes a tag on the metric and on the span. `highCardinality` goes only to the span.
- Micrometer Tracing bridges to **OpenTelemetry**, which exports over OTLP to a **Collector**. Switching to Jaeger, Tempo or Datadog doesn't touch the code.
- traceId and spanId enter the MDC (Mapped Diagnostic Context) by themselves. With `logging.structured.format.console=ecs` (Boot 3.4+), the log comes out as JSON (JavaScript Object Notation) in the ECS (Elastic Common Schema) format, and the trace id becomes a field.
- Boot keeps **10%** of traces, decided at the start, without knowing whether it will error.
```

```notes
3 = "Dependencies: micrometer-tracing-bridge-otel and opentelemetry-exporter-otlp."
5 = "The alternative is tail sampling: the service sends everything and the Collector decides after seeing the whole trace."
```

```panel
kind = "table"
title = "Properties that matter"
header = ["Property", "What for"]
rows = [
  ["`management.endpoints.web.exposure.include`", "exposes `/actuator/prometheus`"],
  ["`management.tracing.sampling.probability`", "fraction kept (default 0.1)"],
  ["`management.otlp.tracing.endpoint`", "where the OTLP goes (the Collector)"],
  ["`logging.structured.format.console`", "log as JSON (Boot 3.4+)"],
]
```

## incidente-sem-trace.log

{{quiz:c4-incident-1}}

## armadilha.java

{{quiz:c4-trap-1}}

# Instrumenting a Python service without losing the trace {track=python}

- What has few values goes on the metric and on the span; what has many, only on the span.
- OpenTelemetry is set up once, at startup: provider, batch processor and OTLP exporter.
- To keep every error, I send 100% to the Collector and do tail sampling.

## idea.md

```md
# One setup, metrics and traces
- **OpenTelemetry** is the common layer: the service records, the **Collector** receives over OTLP (OpenTelemetry Protocol) and forwards. Switching to Jaeger, Tempo or Datadog doesn't touch the code.
- At startup: a TracerProvider with a BatchSpanProcessor and an OTLP exporter; for metrics, a MeterProvider.
- `span.set_attribute` fits a value that changes on every call, like the order id. A metric attribute should have few values.
- Plain `logging` does not show the trace id: a logging filter adds it.
- A metric lives in the memory of the process that records it.
- **Head sampling** decides before the outcome is known. **Tail sampling** in the Collector decides after seeing the whole trace.
```

```notes
3 = "Packages: opentelemetry-sdk and opentelemetry-exporter-otlp."
```

```panel
kind = "table"
title = "Environment variables of the SDK"
header = ["Variable", "What for"]
rows = [
  ["`OTEL_SERVICE_NAME`", "the service's name on the signals"],
  ["`OTEL_EXPORTER_OTLP_ENDPOINT`", "where the OTLP goes (the Collector)"],
  ["`OTEL_TRACES_SAMPLER`", "which sampler decides at the start"],
  ["`OTEL_TRACES_SAMPLER_ARG`", "its parameter, e.g. the fraction"],
]
```

## observation.py

```python
import logging
import sys
from collections import Counter
from contextlib import contextmanager
from contextvars import ContextVar

trace_id = ContextVar("trace_id", default="-")
series: Counter[tuple[str, ...]] = Counter()
spans: list[dict[str, str]] = []


def add_trace_id(record: logging.LogRecord) -> bool:
    record.trace_id = trace_id.get()
    return True


handler = logging.StreamHandler(sys.stdout)
handler.addFilter(add_trace_id)
handler.setFormatter(logging.Formatter("%(trace_id)s %(message)s"))
log = logging.getLogger("payments")
log.addHandler(handler)
log.setLevel(logging.INFO)


@contextmanager
def measure(name: str, few: dict, many: dict):
    try:
        yield
    finally:
        series[(name, *few.values())] += 1
        spans.append(few | many)


for n, method in enumerate(["pix", "card", "pix", "pix"], 1):
    trace_id.set(f"trace-{n}")
    order = {"order.id": f"A{n}"}
    with measure("payment.charge", {"method": method}, order):
        log.info("charging order A%d", n)

print(f"metric series: {len(series)}")
print(f"spans: {len(spans)}, last: {spans[-1]}")
```

```output
trace-1 charging order A1
trace-2 charging order A2
trace-3 charging order A3
trace-4 charging order A4
metric series: 2
spans: 4, last: {'method': 'pix', 'order.id': 'A4'}
```

```notes
13 = "The filter stamps the current trace id on every record: nobody has to pass it by hand."
30 = "Only the few-valued labels make up the metric series."
31 = "The span takes everything, the order id included."
```

## trap.py

{{quiz:c4-trap-2}}

## incident-no-span.log

{{quiz:c4-incident-2}}

# Instrumenting a Go service without losing the trace {track=go}

- What has few values goes on the metric and on the span; what has many, only on the span.
- In Go, the trace travels in the `context.Context`: whoever doesn't pass it on starts another trace.
- To keep every error, I send 100% to the Collector and do tail sampling.

## idea.md

```md
# The context carries the trace
- **OpenTelemetry** is the common layer: the service records, the **Collector** receives over OTLP (OpenTelemetry Protocol) and forwards to Jaeger, Tempo or Datadog.
- At startup, once: a `TracerProvider` that exports in batches, a `MeterProvider`, the propagator (`otel.SetTextMapPropagator`) and, on the way out, `Shutdown`.
- `tracer.Start(ctx, name)` returns a new `ctx`, holding the span: that is the one to pass down to the next calls. A span is only exported after `End`.
- `slog` knows nothing about traces: a handler takes the id from the `ctx`, and only gets it in the methods that ask for a `ctx`.
- **Head sampling** decides before the outcome is known; the Go SDK keeps everything by default. **Tail sampling** in the Collector decides after seeing the whole trace.
```

```notes
3 = "Packages: go.opentelemetry.io/otel, the SDK in otel/sdk and an OTLP exporter."
```

```panel
kind = "table"
title = "Ready pieces of the ecosystem"
header = ["Piece", "What it does"]
rows = [
  ["`otelhttp.NewHandler`", "one span per request received"],
  ["`otelhttp.NewTransport`", "one span per HTTP call made"],
  ["`sdktrace.TraceIDRatioBased`", "keeps a fraction, decided at the start"],
  ["`otelslog.NewHandler`", "sends `slog` logs through OpenTelemetry"],
]
```

## observation.go

```go
package main

import (
	"context"
	"fmt"
	"log/slog"
	"os"
)

type traceKey struct{}

type traceHandler struct{ slog.Handler }

func (h traceHandler) Handle(ctx context.Context, r slog.Record) error {
	if id, ok := ctx.Value(traceKey{}).(string); ok {
		r.AddAttrs(slog.String("trace_id", id))
	}
	return h.Handler.Handle(ctx, r)
}

func dropTime(_ []string, a slog.Attr) slog.Attr {
	if a.Key == slog.TimeKey {
		return slog.Attr{}
	}
	return a
}

var (
	series = map[string]int{}
	spans  []string
	logger *slog.Logger
)

func issueLabel(ctx context.Context, carrier, parcel string) {
	logger.InfoContext(ctx, "label issued", "parcel", parcel)
	series["label.issue carrier="+carrier]++
	spans = append(spans, "carrier="+carrier+" parcel.id="+parcel)
}

func main() {
	options := &slog.HandlerOptions{ReplaceAttr: dropTime}
	base := slog.NewTextHandler(os.Stdout, options)
	logger = slog.New(traceHandler{base})

	for i, carrier := range []string{"road", "air", "road"} {
		id := fmt.Sprintf("t-%d", i+1)
		ctx := context.WithValue(context.Background(), traceKey{}, id)
		issueLabel(ctx, carrier, fmt.Sprintf("P%d", 10+i))
	}

	fmt.Println("metric series:", len(series))
	fmt.Println("spans:", len(spans))
	fmt.Println("last span:", spans[len(spans)-1])
}
```

```output
level=INFO msg="label issued" parcel=P10 trace_id=t-1
level=INFO msg="label issued" parcel=P11 trace_id=t-2
level=INFO msg="label issued" parcel=P12 trace_id=t-3
metric series: 2
spans: 3
last span: carrier=road parcel.id=P12
```

```notes
14 = "The handler gets the logger's `ctx` and adds the trace id to the record."
35 = "`InfoContext` hands the `ctx` to the handler."
36 = "Only the few-valued label (carrier) makes up the metric series."
37 = "The span takes everything, the parcel id included."
```

## trap.go

{{quiz:c4-trap-3}}

## incident-split-trace.log

{{quiz:c4-incident-3}}

# Instrumenting a Node service without losing the trace {track=js-ts}

- What has few values goes on the metric and on the span; what has many, only on the span.
- In Node, the trace context follows the async calls a request starts, through AsyncLocalStorage.
- To keep every error, I send 100% to the Collector and do tail sampling.

## idea.md

```md
# One setup, the context follows the calls
- **OpenTelemetry** is the common layer: the service records, the **Collector** receives over OTLP (OpenTelemetry Protocol) and forwards to Jaeger, Tempo or Datadog.
- At startup, once: `NodeSDK` with an exporter and the instrumentations, in a file loaded before the libraries it measures (`node --import`).
- `tracer.startActiveSpan(name, fn)` creates the span and makes it the active one inside `fn`. What it records, and when it ends, is your code.
- The context follows `await`, timers and callbacks, each chain with its own, through **AsyncLocalStorage**.
- `console.log` knows nothing about traces: your log function reads the id from the context.
- **Head sampling** decides before the outcome is known. **Tail sampling** in the Collector decides after seeing the whole trace.
```

```notes
3 = "Packages: @opentelemetry/sdk-node and an OTLP exporter."
```

```panel
kind = "table"
title = "Ready pieces of the ecosystem"
header = ["Piece", "What it does"]
rows = [
  ["`@opentelemetry/sdk-node`", "sets up the SDK at startup"],
  ["`@opentelemetry/auto-instrumentations-node`", "spans for HTTP and database calls"],
  ["`TraceIdRatioBasedSampler`", "keeps a fraction, decided at the start"],
]
```

## observation.ts

```typescript
import { AsyncLocalStorage } from "node:async_hooks";
import { setImmediate as nextTurn } from "node:timers/promises";

type Attributes = Record<string, string>;

const traceId = new AsyncLocalStorage<string>();
const series = new Set<string>();
const spans: Attributes[] = [];

function log(message: string): void {
  console.log(`${traceId.getStore() ?? "-"} ${message}`);
}

function record(name: string, few: Attributes, many: Attributes): void {
  series.add([name, ...Object.values(few)].join(" "));
  spans.push({ ...few, ...many });
}

async function charge(order: string, method: string): Promise<void> {
  log(`charging order ${order}`);
  await nextTurn(); // the PSP call
  log(`order ${order} charged`);
  record("payment.charge", { method }, { "order.id": order });
}

await Promise.all(
  ["pix", "card", "pix"].map((method, i) =>
    traceId.run(`trace-${i + 1}`, () => charge(`A${i + 1}`, method)),
  ),
);

console.log(`metric series: ${series.size}`);
console.log(`spans: ${spans.length}, last:`, spans.at(-1));
```

```output
trace-1 charging order A1
trace-2 charging order A2
trace-3 charging order A3
trace-1 order A1 charged
trace-2 order A2 charged
trace-3 order A3 charged
metric series: 2
spans: 3, last: { method: 'pix', 'order.id': 'A3' }
```

```notes
11 = "The value of the chain that is logging: nobody passes the id by hand."
15 = "Only the few-valued labels make the metric's series."
16 = "The span takes everything, order id included."
28 = "Each charge gets its own id, still there after the `await`, although the three charges overlap."
```

## trap.ts

{{quiz:c4-trap-4}}

## incident-missing-db.log

{{quiz:c4-incident-4}}

# Instrumenting a Kotlin service without losing the trace {track=kotlin}

- What has few values goes into the metric and the span; what has many, into the span only.
- With coroutines, a ThreadLocal alone does not follow the work: the value goes in the coroutine context.
- To keep every error, I send 100% to the Collector and tail-sample.

## idea.md

```md
# The coroutine changes thread, the trace must come along
- **OpenTelemetry** is the common layer: the service records, the **Collector** receives over OTLP (OpenTelemetry Protocol) and forwards to Jaeger, Tempo or Datadog.
- On the JVM, the OpenTelemetry Java agent instruments HTTP and JDBC (Java Database Connectivity) without code changes. The business operation you mark by hand.
- A suspended coroutine may resume on another thread. `asContextElement` puts the value of a ThreadLocal in the coroutine context and restores it on every resume.
- `withTimeout` puts a deadline on a block.
- A metric aggregates: each combination of tags is a series. A span takes a different value on every call.
- **Head sampling** decides before knowing the outcome. **Tail sampling** in the Collector decides after seeing the whole trace.
```

```notes
3 = "For the OpenTelemetry context there is opentelemetry-extension-kotlin, which carries it through coroutines."
```

```panel
kind = "table"
title = "Ready-made pieces of the ecosystem"
header = ["Piece", "What it does"]
rows = [
  ["`opentelemetry-javaagent`", "HTTP and database spans without code changes"],
  ["`opentelemetry-extension-kotlin`", "the OpenTelemetry context in coroutines"],
  ["`micrometer-registry-prometheus`", "exposes metrics to Prometheus"],
]
```

## observation.kt

```kotlin
import java.util.concurrent.ConcurrentHashMap
import kotlinx.coroutines.*

val currentTrace = ThreadLocal<String?>()
val refunds = ConcurrentHashMap<String, Int>()

suspend fun refund(order: Int, amount: Int): String {
    delay(10) // suspends: may resume on another thread
    val route = if (amount <= 100) "instant" else "in review"
    // few values: fine as a metric tag
    refunds.merge(route, 1, Int::plus)
    // one value per order: span attribute, not a tag
    return "span refund order=$order trace=${currentTrace.get()}"
}

fun main() = runBlocking {
    val orders = mapOf(501 to 40, 502 to 900, 503 to 75)
    val spans = orders.map { (order, amount) ->
        val context = currentTrace.asContextElement("t-$order")
        async(Dispatchers.Default + context) {
            refund(order, amount)
        }
    }
    spans.awaitAll().forEach(::println)

    // only the ThreadLocal, no context element
    currentTrace.set("t-504")
    println(withContext(Dispatchers.IO) { refund(504, 60) })
    println("refunds metric: ${refunds.toSortedMap()}")
}
```

```output
span refund order=501 trace=t-501
span refund order=502 trace=t-502
span refund order=503 trace=t-503
span refund order=504 trace=null
refunds metric: {in review=1, instant=3}
```

```notes
8 = "The delay suspends: the resume may land on any thread of the dispatcher."
11 = "Few possible values: two series, however many orders arrive."
19 = "The element installs t-501, t-502 or t-503 on the thread at every resume."
27 = "Without the element, the value stays on the thread that called set: the IO one does not have it."
```

## trap.kt

{{quiz:c4-trap-5}}

## incident-swapped-trace.log

{{quiz:c4-incident-5}}

# Instrumenting a PHP service without losing the trace {track=php}

- Metrics and traces leave through OpenTelemetry to a Collector.
- The trace id goes into the log context.

## ideia.md

```md
# One setup, metrics and traces
- **OpenTelemetry** is the common layer: the service records, the **Collector** receives over OTLP (OpenTelemetry Protocol) and forwards to Jaeger, Tempo or Datadog.
- With `OTEL_PHP_AUTOLOAD_ENABLED=true`, Composer's autoload sets up the SDK from environment variables.
- With no background thread, `BatchSpanProcessor` sends from the process itself: keep the Collector near.
- `Psr\Log\LoggerInterface` takes a message and a context, and knows nothing about traces: a logger around it adds the id.
- **Head sampling** decides before the outcome is known. **Tail sampling** in the Collector decides after seeing the whole trace.
```

```notes
3 = "Composer packages: open-telemetry/sdk and exporter-otlp."
```

```panel
kind = "table"
title = "Environment variables of the SDK"
header = ["Variable", "What for"]
rows = [
  ["`OTEL_SERVICE_NAME`", "the service's name on the signals"],
  ["`OTEL_EXPORTER_OTLP_ENDPOINT`", "where the OTLP goes (the Collector)"],
  ["`OTEL_TRACES_SAMPLER`", "which sampler decides at the start"],
]
```

## observation.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Psr\Log\AbstractLogger;
use Psr\Log\LoggerInterface;

final class JsonOutput extends AbstractLogger
{
    public function log(
        $level,
        string|Stringable $message,
        array $context = [],
    ): void {
        $line = ['level' => $level, 'msg' => (string) $message];
        echo json_encode(
            $line + $context,
            JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR,
        ), PHP_EOL;
    }
}

final class WithTrace extends AbstractLogger
{
    public function __construct(
        private readonly LoggerInterface $next,
        private readonly string $traceId,
    ) {}

    public function log(
        $level,
        string|Stringable $message,
        array $context = [],
    ): void {
        $context = ['trace_id' => $this->traceId] + $context;
        $this->next->log($level, $message, $context);
    }
}

$log = new WithTrace(new JsonOutput(), '4bf92f35');
$series = [];
$orders = [['pix', 'A-101'], ['pix', 'A-102'], ['card', 'A-103']];

foreach ($orders as [$method, $order]) {
    $key = "method=$method";
    $series[$key] = ($series[$key] ?? 0) + 1;
    $log->info('charge done', ['order' => $order]);
}

foreach ($series as $one => $total) {
    echo "series $one: $total\n";
}
```

```output
{"level":"info","msg":"charge done","trace_id":"4bf92f35","order":"A-101"}
{"level":"info","msg":"charge done","trace_id":"4bf92f35","order":"A-102"}
{"level":"info","msg":"charge done","trace_id":"4bf92f35","order":"A-103"}
series method=pix: 2
series method=card: 1
```

```notes
10 = "PSR-3 (PHP Standard Recommendation): the logger takes a message and a context array, which here become JSON fields."
37 = "This logger wraps another and adds the trace id. Whoever logs doesn't have to remember it."
48 = "The series carries only the method, which has few values. The order goes in the log."
```

## trap.php

{{quiz:c4-trap-6}}

## incident-p99.log

{{quiz:c4-incident-6}}

# Going deeper: what the interviewer digs into

- Prometheus's p99 is estimated inside the bucket: I alert on the fraction above an SLO threshold.
- Without rate the quantile looks since boot; without sum by le it doesn't sum instances.
- Tail sampling needs the whole trace in one Collector: I route by trace id first.

## incidente-painel.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# From the alert to the request, and keeping every error
- Prometheus's p99 is **estimated**: it interpolates inside the bucket. Put SLO (Service Level Objective) thresholds at 300ms and 2s and alert on the fraction above the threshold: it is an exact count.
- **Exemplars**: the bucket stores the trace id of a request that fell into it, and Grafana shows points that open the trace. They require a feature flag and OpenMetrics scraping.
- **Tail sampling**: the services follow the traceparent (parent-based sampler) and the Collector decides after seeing the whole trace: errors, over 1 s, 5% of the rest.
- All the spans of a trace must reach the same Collector: the 1st layer routes by trace id, the 2nd samples.
```

```notes
5 = "Round robin would scatter a trace's spans, and each replica would decide on pieces."
```

```panel
kind = "flow"
title = "Tail sampling"
steps = [
  "services (parent-based, 100%)",
  "Collector, layer 1",
  "Collector, layer 2",
  "Tempo or Jaeger",
]
```
