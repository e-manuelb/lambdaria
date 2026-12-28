+++
title = "Project: Kafka events and observability"
npc = "Tobias Lindqvist"
hello = [
  "Every screen on this floor is a Grafana panel. I like them boring.",
  "An event that vanishes makes no noise. That's what keeps me up.",
]
after = "Kafka went down and no notification was lost. That's a story worth telling."

[techniques.polling-before-cdc]
name = "Polling relay before CDC"
desc = "At this size a polling relay is simpler; Debezium pays off with high volume, at the cost of Kafka Connect and a replication slot to watch."

[techniques.in-memory-gauge]
name = "Gauge on an in-memory counter"
desc = "The outbox gauge reads an in-memory number the relay updates each round, so an export never runs a count(*)."

[techniques.failure-criteria]
name = "Failures as acceptance"
desc = "Done means the failure cases pass: Kafka down, a repeated event, an invalid event. Not only the happy path."
+++

# The event that vanished

- The COMMIT and the Kafka send share no transaction: in any order, one can happen without the other.
- Outbox: the event is a row in the same COMMIT; a relay publishes it, waits for the ack, then marks it published.
- Kafka down only delays events, it does not lose them.

## ideia.md

```md
# The event that vanished
Dual write: the DB COMMIT and the Kafka send share no transaction.
Send before the COMMIT: an event for a charge that does not exist. After: a dead pod or a broker down loses it.
Outbox: the event is a row in the same COMMIT as the charge.
Relay: lock a batch of pending rows (FOR UPDATE SKIP LOCKED), send, wait for the ack with a timeout, then UPDATE published_at.
A failure leaves the row pending: Kafka down delays, never loses.
Polling relay: simple at this size. CDC (Change Data Capture, Captura de Mudanças de Dados) reads the WAL (Write-Ahead Log, Log de Escrita Antecipada) and pays off at high volume.
```

```notes
5 = "SKIP LOCKED: two replicas never take the same row. Each one skips what the other has locked."
6 = "An outbox that is never cleaned grows. Add a partial index WHERE published_at IS NULL and a job that deletes old published rows."
7 = "The WAL is the log the database writes before changing tables. CDC tools such as Debezium read it instead of querying."
```

```panel
kind = "flow"
title = "One charge, end to end"
steps = [
  "POST /charges",
  "charge + outbox row",
  "every 200 ms",
  "ack",
  "UPDATE published_at",
]
```

```panel
kind = "table"
title = "Outbox columns"
caption = "id comes back in chapter 2, traceparent in chapter 4."
header = ["Column", "Holds"]
rows = [
  ["id", "the eventId"],
  ["agregado_id", "the message key"],
  ["tipo", "event type"],
  ["payload", "event body"],
  ["traceparent", "trace context"],
]
```

## incidente-aviso.log

{{quiz:c1-incident-1}}

## armadilha.java

{{quiz:c1-trap-1}}

# Twice is fine, if it counts once

- DB-to-Kafka exactly-once needs a shared transaction: pick at-least-once and an idempotent consumer.
- A relay that dies between the ack and the UPDATE publishes twice; acks=all does not stop it.
- Inbox: INSERT ... ON CONFLICT DO NOTHING in the effect's transaction; 0 rows = repeat.
- Key = charge id: Kafka orders per partition.

## ideia.md

```md
# Twice is fine, if it counts once
Duplicates are born in two places: the relay dies between ack and UPDATE, or the consumer dies before committing the offset.
DB-to-Kafka exactly-once needs a shared transaction. So: at-least-once relay, idempotent consumer.
acks=all and the idempotent producer only dedupe the producer's own retries, not the relay's second publish.
Inbox: INSERT the eventId ON CONFLICT DO NOTHING, in the effect's transaction. 1 row = new; 0 = repeat, just commit the offset.
The external e-mail stays outside that COMMIT: send the eventId as its idempotency key.
Message key = charge id: Kafka orders by partition, and a null key scatters the events of one charge.
```

```notes
3 = "Kafka transactions stay inside Kafka: they leave out the Postgres COMMIT."
4 = "The idempotent producer is the default since Kafka 3.0. It covers only the producer re-sending the same batch."
```

```go name=ideia.go
// Twice is fine, if it counts once
package main

// Duplicates are born in two places: the relay dies
// between ack and UPDATE, or the consumer dies before
// committing the offset.
// DB-to-Kafka exactly-once needs a shared transaction.
// So: at-least-once relay, idempotent consumer.
// The idempotent producer only dedupes the
// producer's own retries, not the relay's second
// publish.
// Inbox: INSERT the eventId ON CONFLICT DO NOTHING, in
// the effect's transaction. 1 row = new; 0 = repeat,
// just commit the offset.
// The e-mail stays outside that COMMIT, with the
// eventId as idempotency key.
// Message key = charge id: order is
// per partition.
```

```notes
6 = "Kafka transactions skip Postgres."
10 = "It only covers re-sends of the same batch."
```

```panel
kind = "table"
title = "Who repeats and who holds"
header = ["Where", "Repeats?", "Who holds it"]
rows = [
  ["producer retry", "yes", "idempotent producer"],
  ["relay dies after ack", "yes", "inbox"],
  ["consumer dies before offset", "yes", "inbox"],
]
```

## incidente-inbox.log

{{quiz:c2-incident-1}}

## Outbox.java

```java
import java.util.*;
import java.util.concurrent.atomic.AtomicLong;

public class Outbox {
    static List<String> outbox = new ArrayList<>();
    static List<String> topic = new ArrayList<>();
    static Set<String> inbox = new HashSet<>();
    static AtomicLong pending = new AtomicLong();
    static boolean kafkaUp = false;

    // polling relay: one round
    static void relay(boolean dieAfterAck) {
        for (String ev : List.copyOf(outbox)) {
            if (!kafkaUp) break;
            topic.add(ev);             // broker ack
            if (dieAfterAck) break;    // row not marked
            outbox.remove(ev);
        }
        pending.set(outbox.size());    // the gauge
    }

    public static void main(String[] args) {
        // same commit as the two charges
        outbox.add("ev-1");
        outbox.add("ev-2");
        relay(false);
        System.out.println("kafka down: pending="
            + pending);
        kafkaUp = true;
        relay(true);
        relay(false);
        System.out.println("topic=" + topic
            + " pending=" + pending);
        int sent = 0;
        for (String ev : topic) {
            if (inbox.add(ev)) sent++; // dedupe by id
        }
        System.out.println("notifications sent=" + sent);
    }
}
```

```output
kafka down: pending=2
topic=[ev-1, ev-1, ev-2] pending=0
notifications sent=2
```

```notes
15 = "Broker ack: the event is safe in Kafka. But the row is not marked yet."
16 = "Row not marked: this is where the duplicate is born. The next round publishes ev-1 again."
36 = "In the database this is INSERT ... ON CONFLICT DO NOTHING, in the same COMMIT as the notification."
```

```go name=outbox.go
package main

import (
	"fmt"
	"slices"
	"sync/atomic"
)

var (
	outbox, topic []string
	inbox         = map[string]bool{}
	pending       atomic.Int64
	kafkaUp       bool
)

// polling relay: one round
func relay(dieAfterAck bool) {
	for _, ev := range slices.Clone(outbox) {
		if !kafkaUp {
			break
		}
		topic = append(topic, ev) // broker ack
		if dieAfterAck {          // row not marked
			break
		}
		outbox = slices.DeleteFunc(outbox,
			func(o string) bool { return o == ev })
	}
	pending.Store(int64(len(outbox))) // the gauge
}

func main() {
	// same commit as the two charges
	outbox = []string{"ev-1", "ev-2"}
	relay(false)
	fmt.Println("kafka down: pending =", pending.Load())
	kafkaUp = true
	relay(true)
	relay(false)
	fmt.Println("topic =", topic,
		"pending =", pending.Load())
	sent := 0
	for _, ev := range topic {
		if !inbox[ev] { // dedupe by id
			inbox[ev] = true
			sent++
		}
	}
	fmt.Println("notifications sent =", sent)
}
```

```output
kafka down: pending = 2
topic = [ev-1 ev-1 ev-2] pending = 0
notifications sent = 2
```

```notes
22 = "Acked, not marked yet."
23 = "The duplicate is born here."
44 = "The inbox, in the same COMMIT."
```

```python name=outbox.py
outbox: list[str] = []
topic: list[str] = []
inbox: set[str] = set()
pending = 0  # the gauge
kafka_up = False


# polling relay: one round
def relay(die_after_ack: bool) -> None:
    global pending
    for ev in list(outbox):
        if not kafka_up:
            break
        topic.append(ev)  # broker ack
        if die_after_ack:
            break  # row not marked
        outbox.remove(ev)
    pending = len(outbox)


# same commit as the two charges
outbox.append("ev-1")
outbox.append("ev-2")
relay(False)
print(f"kafka down: pending={pending}")
kafka_up = True
relay(True)
relay(False)
print(f"topic={topic} pending={pending}")
sent = 0
for ev in topic:
    if ev not in inbox:  # dedupe by id
        inbox.add(ev)
        sent += 1
print(f"notifications sent={sent}")
```

```output
kafka down: pending=2
topic=['ev-1', 'ev-1', 'ev-2'] pending=0
notifications sent=2
```

```notes
14 = "Broker ack: the event is safe in Kafka. But the row is not marked yet."
16 = "This is where the duplicate is born. The next round publishes ev-1 again."
33 = "In the database it is INSERT ... ON CONFLICT DO NOTHING, in the same COMMIT as the notification."
```

```typescript name=outbox.ts
let outbox: string[] = [];
const topic: string[] = [];
const inbox = new Set<string>();
let pending = 0; // the gauge
let kafkaUp = false;

// polling relay: one round
function relay(diesAfterAck: boolean): void {
  for (const ev of [...outbox]) {
    if (!kafkaUp) break;
    topic.push(ev); // broker ack
    if (diesAfterAck) break; // row not marked
    outbox = outbox.filter((o) => o !== ev);
  }
  pending = outbox.length;
}

// same commit as the two charges
outbox = ["ev-1", "ev-2"];
relay(false);
console.log(`kafka down: pending=${pending}`);
kafkaUp = true;
relay(true);
relay(false);
console.log(`topic=[${topic.join(", ")}]`,
  `pending=${pending}`);

let sent = 0;
for (const ev of topic) {
  if (inbox.has(ev)) continue; // dedupe by id
  inbox.add(ev);
  sent++;
}
console.log(`notifications sent=${sent}`);
```

```output
kafka down: pending=2
topic=[ev-1, ev-1, ev-2] pending=0
notifications sent=2
```

```notes
11 = "Acked by the broker, not marked yet."
12 = "The duplicate is born here."
31 = "The inbox row, in the same COMMIT as the effect."
```

```kotlin name=outbox.kt
import java.util.concurrent.atomic.AtomicLong

val outbox = mutableListOf<String>()
val topic = mutableListOf<String>()
val pending = AtomicLong() // the gauge
var kafkaUp = false

// polling relay: one round
fun relay(diesAfterAck: Boolean = false) {
    for (event in outbox.toList()) {
        if (!kafkaUp) break
        topic += event
        if (diesAfterAck) break
        outbox -= event
    }
    pending.set(outbox.size.toLong())
}

fun main() {
    // a single commit
    outbox += listOf("ev-1", "ev-2")
    relay()
    println("kafka down: pending=$pending")
    kafkaUp = true
    relay(diesAfterAck = true)
    relay()
    println("topic=$topic pending=$pending")
    val inbox = mutableSetOf<String>()
    val sent = topic.count { inbox.add(it) }
    println("notifications sent=$sent")
}
```

```output
kafka down: pending=2
topic=[ev-1, ev-1, ev-2] pending=0
notifications sent=2
```

```notes
12 = "Not marked."
13 = "Duplicate."
29 = "ON CONFLICT."
```

# The message that never gets better

- A transient error (DB down) gets better with retry and backoff. A permanent one (invalid JSON, unknown event version) goes straight to the DLT.
- Unconfigured, Spring Kafka's DefaultErrorHandler tries 10 times with no pause, logs and moves on: the message vanishes silently.
- Hand-made infinite retry is the opposite: the partition stops.
- Done means the failures pass: Kafka down, repeated event, invalid event.

## ideia.md

```md
# The message that never gets better
Transient errors improve by waiting. Permanent ones do not.
By default Spring Kafka's DefaultErrorHandler retries 10 times with no pause, logs and moves on. The message is gone.
Set a backoff and a DeadLetterPublishingRecoverer: the DLT (Dead Letter Topic, Tópico de Mensagens Mortas) keeps headers and exception, to inspect and replay. Alert on the DLT and on lag.
addNotRetryableExceptions sends errors that will never pass straight to the DLT.
Deserialization fails before the listener: wrap the real deserializer in an ErrorHandlingDeserializer.
```

```notes
3 = "FixedBackOff(0, 9) means 10 attempts: the first plus 9 retries, no interval."
4 = "The DLT uses the same partition as the original record, so create it with at least as many partitions."
5 = "The event contract has eventId and versao. An unknown version is a permanent error."
```

```go name=ideia.go
// The message that never gets better
package main

// Transient errors improve by waiting.
// Permanent ones do not.
// A Go consumer is a loop you write.
// Log and commit on error, and
// the message is gone.
// Retry the transient with backoff. Then publish
// record and error
// to the DLT (Dead
// Letter Topic), then commit.
// Alert on the DLT and on lag.
// An error that will never pass goes straight to the
// DLT, with no retry.
// Invalid JSON fails in json.Unmarshal:
// permanent.
```

```notes
9 = "Cap the attempts."
12 = "Copying partition numbers? The DLT needs as many partitions."
14 = "An unknown versao in the event is permanent."
```

```python name=ideia.md
# The message that never gets better
Transient errors get better by waiting. Permanent ones do not.
In Python, the Kafka consumer loop is yours: nothing retries or sends to the DLT (Dead Letter Topic) unless you write it.
Commit the offset only after success or after the send to the DLT.
A permanent error goes straight to the DLT, with the headers and the exception, to inspect and reprocess. Alert on the DLT and on lag.
Transient error: bounded retry with backoff.
Deserialization fails too: handle it record by record, so one bad payload does not take the loop down.
```

```notes
3 = "kafka-python and confluent-kafka hand you the records. The error policy is yours."
5 = "An unknown version in the event contract is a permanent error too."
```

```typescript name=ideia.md
# The message that will not improve
Transient errors improve by waiting. Permanent ones do not.
In Node, the retry policy is often your own code: count the attempts and wait longer each time.
When they run out, send the message to a **DLT** (Dead Letter Topic) with its headers and the error, to inspect and reprocess. Alert on the DLT and on lag.
An error that will never pass goes to the DLT at once, with no retry.
Parse and validate the payload inside the handler's error handling, not before it.
```

```notes
4 = "The DLT is a topic like any other: choose its partitions on purpose."
5 = "The event contract has an eventId and a version. An unknown version is a permanent error."
```

```panel
kind = "table"
title = "Error to destination"
header = ["Error", "Better by waiting?", "Destination"]
rows = [
  ["DB timeout", "yes", "backoff 0.5-1-2-4 s, then DLT"],
  ["invalid JSON (JavaScript Object Notation, Notação de Objetos JavaScript)", "no", "straight to the DLT"],
  ["unknown version", "no", "straight to the DLT"],
  ["bug in the code", "no", "DLT, fix, replay"],
]
```

## incidente-particao.log

{{quiz:c3-incident-1}}

## armadilha.java

{{quiz:c3-trap-1}}

# One trace, end to end

- The trace crosses Kafka in the traceparent header; in Spring Kafka the observation is off on the template and on the listener.
- With an outbox I save the traceparent in the row and restore it in the relay before the send.
- Three metrics tell the story: pending outbox, events on the DLT, consumer lag. Ids go in trace and log, never in a metric tag.
- JSON logs with traceId and no personal data.

## ideia.md

```md
# One trace, end to end
The trace travels in the traceparent header (W3C Trace Context).
In Spring Kafka, observation-enabled is off by default on both template and listener. Without it, the consumer starts a new trace.
The outbox adds a hop: save the traceparent in the row, restore it in the relay before the send. Otherwise the trace breaks in @Scheduled.
Default sampling is 10% (local: 1.0).
Metrics: pending outbox (a gauge on an in-memory number, never count(*)), events on the DLT, consumer lag. Ids never go in a tag.
JSON logs with traceId and spanId, no personal data: log the debtor id, not the tax ID or e-mail (LGPD, Lei Geral de Proteção de Dados, Brazil's data protection law).
```

```notes
3 = "A KafkaTemplate or RestClient built by hand (RestClient.create()) does not propagate. Use the injected one."
5 = "10% explains \"only some traces show up\", not a trace split in two."
```

```go name=ideia.go
// One trace, end to end
package main

// The trace travels in the traceparent header
// (W3C Trace Context).
// In Go, OpenTelemetry's global propagator does nothing
// until you set it: otel.SetTextMapPropagator with
// propagation.TraceContext{}. With Kafka, inject into
// the record headers and extract in the consumer.
// The outbox adds a hop: save the traceparent in the
// row, restore it in the relay before the send.
// Else the relay starts its own.
// The Go SDK samples everything;
// see TraceIDRatioBased.
// Metrics: pending outbox (gauge on an in-memory
// number, never count(*)), DLT events, consumer
// lag. No ids in tags.
// JSON logs (log/slog) with traceId and spanId, no
// personal data: log the debtor id, not the tax ID or
// e-mail (LGPD, Lei Geral de Proteção de Dados,
// Brazil's data
// protection law).
```

```notes
9 = "No instrumentation, no header."
14 = "Sampling drops traces; it does not split one."
```

```python name=ideia.md
# One trace, end to end
The trace travels in the traceparent header (W3C Trace Context).
OpenTelemetry instruments library by library. Without one for your Kafka client, you call propagate.inject on send and propagate.extract on consume.
The outbox adds one hop: store traceparent in the row and restore it in the relay before the send. A request ContextVar never reaches the relay.
The SDK samples everything by default: in production, choose a ratio.
Metrics: pending in the outbox (a gauge over a number in memory, never count(*)), events in the DLT and consumer lag. An id never goes in a label.
JSON log with trace_id and span_id, no personal data: log the debtor id, not the tax number or the e-mail (LGPD, the Brazilian data protection law).
In Python:
- `propagate.inject(headers)` when writing the outbox row.
- In the relay, `propagate.extract(...)` and the send span under that context.
- `ContextVar` holds inside the current context, not in another process.
```

```notes
3 = "A hand-built header or a client without instrumentation propagates nothing."
5 = "OTEL_TRACES_SAMPLER=parentbased_traceidratio with OTEL_TRACES_SAMPLER_ARG=0.1 samples 10%."
```

```typescript name=ideia.md
# One trace end to end
The trace travels in the traceparent header (W3C Trace Context).
A message gets that header only if your code or your instrumentation puts it there.
The outbox adds one more hop: save the traceparent on the row and restore it in the relay before the send, or the trace breaks there.
Sampling starts at whatever you configure: check it before blaming a missing trace.
Metrics: pending outbox rows (a gauge over a number in memory, never count(*)), events in the DLT and consumer lag. An id never goes in a tag.
JSON logs with traceId and spanId, no personal data: the debtor id, not the tax number or the e-mail (GDPR, General Data Protection Regulation).
```

```notes
3 = "`AsyncLocalStorage` keeps a context per chain of async calls; a relay on its own timer is another chain."
```

```panel
kind = "flow"
title = "Where the trace can break"
caption = "It breaks in two places if you forget: observation and relay."
steps = [
  "HTTP span",
  "traceparent saved",
  "restored",
  "traceparent",
  "consumer span",
]
```

## Traceparent.java

```java
import java.util.*;
import java.util.concurrent.*;

public class Traceparent {
    // plays the outbox row
    static Map<String, String> row = new HashMap<>();

    static String traceId(String tp) {
        return tp.split("-")[1];
    }

    static void show(String label, String a, String b) {
        System.out.println(label + ": same trace = "
            + traceId(a).equals(traceId(b)));
    }

    public static void main(String[] x) throws Exception {
        // request thread: current span, then save it
        String tp = "00-4bf92f3577b34da6"
            + "a3ce929d0e0e4736-00f067aa0ba902b7-01";
        row.put("traceparent", tp);

        var relay = Executors.newSingleThreadExecutor();
        // other thread: nothing here knows the request
        String fresh = relay.submit(() -> "00-"
            + "0af7651916cd43dd8448eb211c80319c"
            + "-b7ad6b7169203331-01").get();
        show("without restore", tp, fresh);

        String kept = relay.submit(
            () -> row.get("traceparent")).get();
        show("restored", tp, kept);
        System.out.println(kept); // the header
        relay.shutdown();
    }
}
```

```output
without restore: same trace = false
restored: same trace = true
00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01
```

```notes
19 = "Four fields: version, trace-id, parent-id, flags. Flag 01 means sampled."
24 = "The relay's current span has nothing to do with the request."
```

```go name=traceparent.go
package main

import (
	"context"
	"fmt"
	"strings"
)

type spanKey struct{}

// plays the outbox row
var row = map[string]string{}

// span of ctx; without one, a new trace starts
func current(ctx context.Context) string {
	if tp, ok := ctx.Value(spanKey{}).(string); ok {
		return tp
	}
	return "00-0af7651916cd43dd8448eb211c80319c" +
		"-b7ad6b7169203331-01"
}

// runs f on the relay goroutine
func onRelay(f func() string) string {
	out := make(chan string)
	go func() { out <- f() }()
	return <-out
}

func show(label, a, b string) {
	same := strings.Split(a, "-")[1] ==
		strings.Split(b, "-")[1]
	fmt.Println(label+": same trace =", same)
}

func main() {
	// request: the current span, then save it
	tp := "00-4bf92f3577b34da6" +
		"a3ce929d0e0e4736-00f067aa0ba902b7-01"
	req := context.WithValue(context.Background(),
		spanKey{}, tp)
	row["traceparent"] = current(req)

	fresh := onRelay(func() string {
		return current(context.Background())
	})
	show("without restore", tp, fresh)

	kept := onRelay(func() string {
		return row["traceparent"]
	})
	show("restored", tp, kept)
	fmt.Println(kept) // the header
}
```

```output
without restore: same trace = false
restored: same trace = true
00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01
```

```notes
38 = "Version, trace-id, parent-id, flags; 01 is sampled."
44 = "The context of the relay is unrelated."
```

```python name=traceparent.py
from concurrent.futures import ThreadPoolExecutor
from contextvars import ContextVar
from uuid import uuid4

row: dict[str, str] = {}  # plays the outbox row
current: ContextVar[str] = ContextVar("current", default="")


def trace_id(tp: str) -> str:
    return tp.split("-")[1]


def current_or_new() -> str:
    return current.get() or f"00-{uuid4().hex}-b7ad6b7169203331-01"


def show(label: str, a: str, b: str) -> None:
    same = trace_id(a) == trace_id(b)
    print(f"{label}: same trace = {same}")


# request thread: current span, then save it
tp = ("00-4bf92f3577b34da6"
      "a3ce929d0e0e4736-00f067aa0ba902b7-01")
current.set(tp)
row["traceparent"] = tp

with ThreadPoolExecutor(max_workers=1) as relay:
    # other thread: the request context does not go along
    fresh = relay.submit(current_or_new).result()
    show("without restore", tp, fresh)

    kept = relay.submit(row.get, "traceparent").result()
    show("restored", tp, kept)
    print(kept)  # the header
```

```output
without restore: same trace = False
restored: same trace = True
00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01
```

```notes
23 = "Four fields: version, trace-id, parent-id, flags. Flag 01 = sampled."
30 = "The relay thread does not inherit the ContextVar of whoever submitted."
```

```typescript name=traceparent.ts
import { AsyncLocalStorage } from "node:async_hooks";

const context = new AsyncLocalStorage<string>();
// stands for the outbox row
const row = new Map<string, string>();

// span of the context; without one, a new trace
function current(): string {
  return context.getStore() ??
    "00-0af7651916cd43dd8448eb211c80319c" +
      "-b7ad6b7169203331-01";
}

// the relay timer starts outside any request
function inRelay(read: () => string): Promise<string> {
  return new Promise((done) => {
    setTimeout(() => done(read()), 10);
  });
}

function show(label: string, a: string, b: string): void {
  const same = a.split("-")[1] === b.split("-")[1];
  console.log(`${label}: same trace = ${same}`);
}

// request: the current span, then saved
const tp = "00-4bf92f3577b34da6" +
  "a3ce929d0e0e4736-00f067aa0ba902b7-01";
context.run(tp, () => row.set("traceparent", current()));

const fresh = await inRelay(current);
show("without restore", tp, fresh);

const kept = await inRelay(() => row.get("traceparent")!);
show("restored", tp, kept);
console.log(kept); // the header
```

```output
without restore: same trace = false
restored: same trace = true
00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01
```

```notes
29 = "Version, trace-id, parent-id, flags; 01 means sampled."
31 = "The relay's context is another one."
```

```kotlin name=traceparent.kt
import kotlin.coroutines.AbstractCoroutineContextElement
import kotlin.coroutines.CoroutineContext
import kotlinx.coroutines.*

class Trace(val parent: String) :
    AbstractCoroutineContextElement(Key) {
    companion object Key : CoroutineContext.Key<Trace>
}

// the span of this coroutine; without one, a new trace
suspend fun currentSpan(): String =
    currentCoroutineContext()[Trace]?.parent
        ?: ("00-0af7651916cd43dd8448eb211c80319c" +
            "-b7ad6b7169203331-01")

fun show(label: String, a: String, b: String) {
    val same = a.split("-")[1] == b.split("-")[1]
    println("$label: same trace = $same")
}

fun main() = runBlocking {
    // the relay has its own scope, outside any request
    val relay = CoroutineScope(Dispatchers.Default)
    val row = mutableMapOf<String, String>() // outbox row
    val tp = "00-4bf92f3577b34da6" +
        "a3ce929d0e0e4736-00f067aa0ba902b7-01"

    withContext(Trace(tp)) { // the request
        row["traceparent"] = currentSpan()
        val fresh = relay.async { currentSpan() }.await()
        show("without restore", tp, fresh)
    }

    val saved = Trace(row.getValue("traceparent"))
    val kept = relay.async(saved) { currentSpan() }.await()
    show("restored", tp, kept)
    println(kept) // the header
}
```

```output
without restore: same trace = false
restored: same trace = true
00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01
```

```notes
25 = "Four fields: version, trace-id, parent-id, flags. Flag 01 means sampled."
30 = "`relay.async` uses the relay scope: the context of the request does not go along."
```

```panel
kind = "list"
track = "java"
title = "In Spring"
items = [
  "`spring.kafka.template.observation-enabled: true`",
  "`spring.kafka.listener.observation-enabled: true`",
  "Propagator.inject when saving; extract + tracer.withSpan in the relay.",
]
```

```panel
kind = "list"
track = "go"
title = "In Go"
items = [
  "Startup: set the propagator.",
  "Save: Inject into the outbox row.",
  "Relay: Extract, start a span, Inject into headers.",
]
```

## incidente-lento.log

{{quiz:c4-incident-1}}

# Deeper: what the interviewer digs into

- With several replicas, SKIP LOCKED can publish one charge's events out of order: one active relay at a time, or an outbox split by hash.
- Debezium: near-zero latency and commit order, but Kafka Connect and a slot that can fill the disk.
- Lag has a shape, and sampling has a trade-off.

## incidente-rebalance.log

{{quiz:c5-incident-1}}

## ordem-e-cdc.md

```md
# Order and CDC
Replica A takes ChargeCreated, replica B takes ChargePaid: either may publish first.
Fix: one active relay (pg_try_advisory_lock) or an outbox split by hash of the id. Record it in an ADR (Architecture Decision Record, Registro de Decisão de Arquitetura).
CDC reads the log and follows commit order, with no SELECT.
The cost: Kafka Connect and a replication slot. With the connector stopped, the slot holds WAL until the disk is full.
Polling at this size; CDC with high volume.
```

```notes
3 = "pg_try_advisory_lock does not block: whoever fails to get it just skips the round."
5 = "Monitor the WAL retained per slot."
```

```panel
kind = "table"
title = "Polling x CDC"
header = ["", "Polling", "CDC (Debezium)"]
rows = [
  ["Latency", "up to one polling interval", "almost immediate"],
  ["DB load", "one SELECT per round", "no query; reads the log"],
  ["Order", "depends on how replicas split rows", "commit order"],
  ["Operation", "a scheduled job in the service", "Kafka Connect, connector, slot"],
]
```

```panel
kind = "list"
title = "Sampling in production"
items = [
  "**Head-based** decides when the trace starts: cheap, but rare slow requests are lost.",
  "**Tail-based** decides after the trace ends: the OpenTelemetry Collector holds the spans and keeps errors, slow traces and a small share of the rest. It costs Collector memory.",
]
```
