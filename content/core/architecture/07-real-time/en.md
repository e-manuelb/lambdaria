+++
title = "Real time"
npc = "Signalman Eustáquio"
hello = [
  "From this tower I signal the islands as soon as the boat shows up on the horizon.",
  "Nobody has to row out here every hour to ask. And whoever missed a signal tells me the last number they saw.",
]
after = "Whoever only listens gets a loudspeaker. Whoever talks gets a radio. And everybody gets a ping."

[techniques.sse-last-event-id]
name = "SSE with Last-Event-ID"
desc = "When only the server talks, use SSE with an id on each event: EventSource reconnects by itself and sends Last-Event-ID to resume from there."

[techniques.cross-instance-pubsub]
name = "Pub/sub across instances"
desc = "With several instances, the event goes to a channel they all subscribe to (Redis Pub/Sub, fanout, group per instance) and each one delivers to its local connections."

[techniques.heartbeat-below-timeout]
name = "Heartbeat below the timeout"
desc = "A long connection exchanges pings (: ping in SSE, ping/pong in WebSocket) at an interval shorter than the load balancer idle timeout, or it drops by itself."
+++

# Who talks, and how often

- The direction picks the channel: the client only listens, SSE; both talk all the time, WebSocket; it changes little and can be late, polling.
- Short polling waits half an interval on average and costs N clients ÷ interval req/s, almost all empty.
- Long polling holds the question until an event: one trip of latency, with one request hanging per client.
- SSE and WebSocket have the same latency. The difference is operating: SSE is HTTP, reconnects by itself, resumes with Last-Event-ID.

## ideia.md

```md
# Four ways to know about your package
- **Short polling**: going down to the front desk every half hour. Plain HTTP (Hypertext Transfer Protocol).
- **Long polling**: sitting at the front desk until the package arrives, then going down again.
- **SSE** (Server-Sent Events): the intercom left on; only the doorman talks.
- **WebSocket**: a two-way radio; both talk whenever they want.
**Rule of thumb**: the client only listens, SSE. Both talk all the time, WebSocket. It changes little and can be late, polling.
```

```notes
2 = "Average wait is half the interval: the event lands anywhere between two questions. The full interval is the worst case."
3 = "In Spring it is a `DeferredResult`: it frees the servlet thread until someone calls `setResult`."
```

```kotlin name=ideia.md
# Four ways to know about your package
- **Short polling**: a trip to the front desk every half hour. Plain HTTP (Hypertext Transfer Protocol).
- **Long polling**: sitting at the front desk until the package arrives, then going down again.
- **SSE** (Server-Sent Events): the intercom left on; only the doorman talks.
- **WebSocket**: a two-way radio; both talk whenever they want.
**Rule of thumb**: the client only listens, SSE. Both talk all the time, WebSocket. It changes little and can be late, polling.
```

```notes
2 = "Average wait: half the interval, since the event lands between two questions. Worst case: all of it."
3 = "In Ktor a `suspend` handler can wait for the event without holding a thread."
```

```python name=ideia.md
# Four ways to know about your package
- **Short polling**: going down to the front desk every half hour. Plain HTTP (Hypertext Transfer Protocol).
- **Long polling**: sitting at the front desk until the package arrives, then going down again.
- **SSE** (Server-Sent Events): the intercom left on; only the doorman talks.
- **WebSocket**: a two-way radio; both talk whenever they want.
**Rule of thumb**: the client only listens, SSE. Both talk all the time, WebSocket. It changes little and can be late, polling.
```

```notes
2 = "Average wait is half the interval: the event lands anywhere between two questions. The full interval is the worst case."
3 = "In FastAPI: `async def` with `asyncio.wait_for`; no thread held."
```

```panel
kind = "table"
title = "The four side by side"
caption = "SSE is HTTP with `text/event-stream` and reconnects by itself, sending the last id received (`Last-Event-ID`). WebSocket does an Upgrade (`101 Switching Protocols`), accepts binary; reconnecting is up to you."
header = ["Technique", "Latency", "Good for"]
rows = [
  ["Short polling", "half an interval", "status that changes little"],
  ["Long polling", "one trip", "a network that blocks long connections"],
  ["SSE", "one trip", "dashboard, tracking, LLM (Large Language Model) tokens"],
  ["WebSocket", "one trip", "chat, collaboration, games"],
]
```

## Channels.java

```java
public class Channels {
    // the lab's five events, in ms
    static int[] EVENTS = {2300, 7100, 7400,
                           15800, 24000};
    static int D = 100;     // one trip over the network
    static int N = 100_000; // clients

    public static void main(String[] a) {
        // short polling: asks every 5 s
        int reqs = 0, sum = 0, i = 0;
        for (int t = 0; t < 30_000; t += 5_000) {
            reqs++;
            while (i < EVENTS.length && EVENTS[i] <= t + D)
                sum += t + 2 * D - EVENTS[i++];
        }
        show("polling 5 s", sum, reqs);

        // long polling: holds until the event
        reqs = 0; sum = 0; i = 0;
        for (int t = 0; t < 30_000; ) {
            reqs++;
            int resp = t + D + 20_000; // timeout
            if (i < EVENTS.length) resp = Math.min(
                resp, Math.max(t + D, EVENTS[i]));
            while (i < EVENTS.length && EVENTS[i] <= resp)
                sum += resp + D - EVENTS[i++];
            t = resp + D; // asks again right away
        }
        show("long polling", sum, reqs);

        // SSE and WebSocket: connection already open
        System.out.println("SSE/WebSocket   "
            + D + " ms  only the initial connection");
    }

    static void show(String s, int sum, int r) {
        int rps = r * N / 30; // = N / interval
        System.out.printf("%-13s %5d ms  %d req  %d/s%n",
            s, sum / EVENTS.length, r, rps);
    }
}
```

```output
polling 5 s    2880 ms  6 req  20000/s
long polling    100 ms  6 req  20000/s
SSE/WebSocket   100 ms  only the initial connection
```

```notes
14 = "The event waits for the next question plus the way back: 2.3 s waits until 5.2 s."
27 = "One request per event or timeout, not per interval. With rare events, only the timeout one remains."
37 = "6 questions in 30 s is one every 5 s: 100 thousand ÷ 5 = 20 thousand req/s, almost all empty."
```

```kotlin name=channels.kt
// lab events, ms
val EVENTS = listOf(2300, 7100, 7400, 15800, 24000)
const val TRIP = 100        // one trip over the network
const val CLIENTS = 100_000

fun show(name: String, total: Int, requests: Int) {
    val rps = requests * CLIENTS / 30 // = N / interval
    println("%-13s %5d ms  %d req  %d/s".format(
        name, total / EVENTS.size, requests, rps))
}

// short polling: asks every 5 s
fun shortPolling() {
    val pending = ArrayDeque(EVENTS)
    var total = 0
    val asks = (0..<30_000 step 5_000).toList()
    for (t in asks)
        while (pending.isNotEmpty()
                && pending.first() <= t + TRIP)
            total += t + 2 * TRIP -
                pending.removeFirst()
    show("polling 5 s", total, asks.size)
}

// long polling: holds until the event
fun longPolling() {
    val pending = ArrayDeque(EVENTS)
    var total = 0
    var requests = 0
    var t = 0
    while (t < 30_000) {
        requests++
        val timeout = t + TRIP + 20_000
        val reply = pending.firstOrNull()
            ?.coerceIn(t + TRIP, timeout) ?: timeout
        while (pending.isNotEmpty()
                && pending.first() <= reply)
            total += reply + TRIP - pending.removeFirst()
        t = reply + TRIP
    }
    show("long polling", total, requests)
}

fun main() {
    shortPolling()
    longPolling()
    // SSE and WebSocket: connection already open
    println("SSE/WebSocket   " +
        "$TRIP ms  only the initial connection")
}
```

```output
polling 5 s    2880 ms  6 req  20000/s
long polling    100 ms  6 req  20000/s
SSE/WebSocket   100 ms  only the initial connection
```

```notes
7 = "6 questions in 30 s is one every 5 s: 100 thousand ÷ 5 = 20 thousand req/s, almost all empty."
20 = "The event waits for the next question plus the way back: 2.3 s waits until 5.2 s."
35 = "`coerceIn` holds the reply between the request's arrival and the timeout. One request per event or timeout, not per interval."
```

```python name=channels.py
EVENTS = [2300, 7100, 7400, 15800, 24000]  # ms
TRIP = 100  # one trip over the network
CLIENTS = 100_000


def show(name: str, total: int, requests: int) -> None:
    per_second = requests * CLIENTS // 30  # = N / interval
    print(f"{name:<13} {total // len(EVENTS):5} ms"
          f"  {requests} req  {per_second}/s")


# short polling: asks every 5 s
pending, total, requests = list(EVENTS), 0, 0
for asked in range(0, 30_000, 5_000):
    requests += 1
    while pending and pending[0] <= asked + TRIP:
        total += asked + 2 * TRIP - pending.pop(0)
show("polling 5 s", total, requests)

# long polling: holds until the event
pending, total, requests, asked = list(EVENTS), 0, 0, 0
while asked < 30_000:
    requests += 1
    answer = asked + TRIP + 20_000  # timeout
    if pending:
        answer = min(answer, max(asked + TRIP, pending[0]))
    while pending and pending[0] <= answer:
        total += answer + TRIP - pending.pop(0)
    asked = answer + TRIP  # asks again right away
show("long polling", total, requests)

# SSE and WebSocket: connection already open
print(f"SSE/WebSocket   {TRIP} ms  only the initial connection")
```

```output
polling 5 s    2880 ms  6 req  20000/s
long polling    100 ms  6 req  20000/s
SSE/WebSocket   100 ms  only the initial connection
```

```notes
17 = "The event waits for the next question plus the way back: 2.3 s waits until 5.2 s."
26 = "One request per event or timeout, not per interval. With rare events, only the timeout one remains."
7 = "6 questions in 30 s is one every 5 s: 100 thousand ÷ 5 = 20 thousand req/s, almost all empty."
```

```go name=channels.go
package main

import "fmt"

// the lab's five events, in ms
var events = []int{2300, 7100, 7400,
	15800, 24000}

const (
	trip    = 100 // one trip over the network
	clients = 100_000
)

func main() {
	// short polling: asks every 5 s
	reqs, sum, i := 0, 0, 0
	for t := 0; t < 30_000; t += 5_000 {
		reqs++
		for i < len(events) && events[i] <= t+trip {
			sum += t + 2*trip - events[i]
			i++
		}
	}
	show("polling 5 s", sum, reqs)

	// long polling: holds until the event
	reqs, sum, i = 0, 0, 0
	for t := 0; t < 30_000; {
		reqs++
		resp := t + trip + 20_000 // timeout
		if i < len(events) {
			resp = min(resp, max(t+trip, events[i]))
		}
		for i < len(events) && events[i] <= resp {
			sum += resp + trip - events[i]
			i++
		}
		t = resp + trip // asks again right away
	}
	show("long polling", sum, reqs)

	// SSE and WebSocket: connection already open
	fmt.Printf("SSE/WebSocket   %d ms  "+
		"only the initial connection\n", trip)
}

func show(name string, sum, r int) {
	rps := r * clients / 30 // = N / interval
	fmt.Printf("%-13s %5d ms  %d req  %d/s\n",
		name, sum/len(events), r, rps)
}
```

```output
polling 5 s    2880 ms  6 req  20000/s
long polling    100 ms  6 req  20000/s
SSE/WebSocket   100 ms  only the initial connection
```

```notes
20 = "The event waits for the next question plus the way back: 2.3 s waits until 5.2 s."
38 = "One request per event or timeout, not per interval. With rare events, only the timeout one remains."
48 = "6 questions in 30 s is one every 5 s: 100 thousand ÷ 5 = 20 thousand req/s, almost all empty."
```

```typescript name=channels.ts
// the lab's five events, in ms
const EVENTS = [2300, 7100, 7400, 15800, 24000];
const D = 100;     // one trip over the network
const N = 100_000; // clients

// short polling: asks every 5 s
let reqs = 0, sum = 0, i = 0;
for (let t = 0; t < 30_000; t += 5_000) {
  reqs++;
  while (i < EVENTS.length && EVENTS[i] <= t + D)
    sum += t + 2 * D - EVENTS[i++];
}
show("polling 5 s", sum, reqs);

// long polling: holds until the event
reqs = 0; sum = 0; i = 0;
for (let t = 0; t < 30_000; ) {
  reqs++;
  let resp = t + D + 20_000; // timeout
  if (i < EVENTS.length) resp = Math.min(
    resp, Math.max(t + D, EVENTS[i]));
  while (i < EVENTS.length && EVENTS[i] <= resp)
    sum += resp + D - EVENTS[i++];
  t = resp + D; // asks again right away
}
show("long polling", sum, reqs);

// SSE and WebSocket: connection already open
console.log(`SSE/WebSocket   ${D} ms  only the initial connection`);

function show(s: string, total: number, r: number) {
  const rps = Math.trunc((r * N) / 30); // = N / interval
  const ms = Math.trunc(total / EVENTS.length);
  console.log(`${s.padEnd(13)} ${String(ms).padStart(5)} ms`
    + `  ${r} req  ${rps}/s`);
}
```

```output
polling 5 s    2880 ms  6 req  20000/s
long polling    100 ms  6 req  20000/s
SSE/WebSocket   100 ms  only the initial connection
```

```notes
11 = "The event waits for the next question plus the way back: 2.3 s waits until 5.2 s."
24 = "One request per event or timeout, not per interval. With rare events, only the timeout one remains."
32 = "6 questions in 30 s is one every 5 s: 100 thousand ÷ 5 = 20 thousand req/s, almost all empty."
```

## incidente-decisao.txt

{{quiz:c1-incident-1}}

# SSE in Spring: resuming where it stopped

- SSE is text: id, event and data blocks, separated by a blank line, in a response that never ends.
- On reconnect, EventSource sends Last-Event-ID, and the server resends what came after it, if it kept a history.
- In Spring MVC the endpoint returns an SseEmitter with an explicit timeout, kept per order and removed in onCompletion, onTimeout and onError.
- An idle connection holds no thread, but it holds a connection, a buffer and a file descriptor.

## ideia.md

```md
# SSE in Spring
- In Spring MVC (Model-View-Controller), the endpoint produces `text/event-stream` and returns an **SseEmitter**.
- The controller keeps the emitter per order and calls `send(event().id(v).name("status").data(s))`.
- `IOException` on send: the client is gone. Call `completeWithError`.
- On reconnect, EventSource sends **Last-Event-ID**; the server rereads what came after it.
- **Explicit timeout** and removal in `onCompletion`, `onTimeout` and `onError`, or the emitter leaks.
```

```notes
3 = "Use the aggregate version or the offset as the id: that is what lets you reread."
6 = "Without a timeout, Tomcat's applies: 30 s, and the browser reconnects nonstop. Idle, it holds no thread. In WebFlux: `Flux<ServerSentEvent<T>>`."
```

```panel
kind = "text"
title = "What goes over the wire"
caption = "A line starting with `:` is a comment and works as a heartbeat. Without a flush, the event stays in the buffer."
lines = [
  "`id: 7`",
  "`event: status`",
  "`data: {\"order\":1001,\"status\":\"OUT_FOR_DELIVERY\"}`",
  "(a blank line closes the event)",
  "`: ping`",
]
```

## Resume.java

```java
import java.util.*;

public class Resume {
    record Event(int id, String data) {}
    static List<Event> log = new ArrayList<>();

    // one event in the text/event-stream format
    static String sse(Event e) {
        return "id: " + e.id() + "\ndata: "
            + e.data() + "\n";
    }

    // the server rereads from the log what came after
    static void connect(int lastEventId) {
        System.out.println("> GET /events"
            + " Last-Event-ID: " + lastEventId);
        for (Event e : log)
            if (e.id() > lastEventId)
                System.out.println(sse(e));
    }

    static void publish(String data) {
        log.add(new Event(log.size() + 1, data));
    }

    public static void main(String[] args) {
        publish("out for delivery");
        publish("on your street");
        connect(0);
        // the connection drops; two events arrive
        publish("arriving");
        publish("delivered");
        // EventSource reconnects with the last id
        connect(2);
    }
}
```

```output
> GET /events Last-Event-ID: 0
id: 1
data: out for delivery

id: 2
data: on your street

> GET /events Last-Event-ID: 2
id: 3
data: arriving

id: 4
data: delivered
```

```notes
5 = "Without a stored history, there is nothing to reread: the server only sends the new."
18 = "The id is the last one the client ALREADY has: strictly greater."
```

## armadilha.java

{{quiz:c2-trap-1}}

# SSE in Ktor: resuming where it stopped {track=kotlin}

- SSE is text: id, event and data blocks, separated by a blank line, in a response that never ends.
- On reconnect, EventSource sends Last-Event-ID, and the server resends what came after it, if it kept a history.
- In Ktor, `respondTextWriter` with the `text/event-stream` content type keeps the response open, and the code writes each event.
- While it suspends waiting, the connection holds no thread, but it holds a coroutine, a socket and a file descriptor.

## ideia.md

```md
# SSE in Ktor
- `call.respondTextWriter(ContentType.Text.EventStream)` keeps the response open while its block runs.
- `flush()` sends what was written; without it, the event can sit in the buffer.
- On reconnect, EventSource sends **Last-Event-ID**, read from `call.request.headers`.
- Live events: one `Channel` per connection; the producer publishes to each.
- Wait with a suspending call: the coroutine releases the thread. A blocking call holds it.
```

```notes
2 = "The block is a `suspend` function: it can wait for the next event inside it."
3 = "Inside the block, `try`/`finally` works as in any function."
5 = "The producer finds the channels in the `subscribers` map and uses `trySend`, which never waits. Choose the buffer size of each channel."
```

```panel
kind = "text"
title = "What goes over the wire"
caption = "A line starting with `:` is a comment and works as a heartbeat. Without a flush, the event stays in the buffer."
lines = [
  "`id: 7`",
  "`event: status`",
  "`data: {\"order\":1001,\"status\":\"OUT_FOR_DELIVERY\"}`",
  "(a blank line closes the event)",
  "`: ping`",
]
```

## resume.kt

```kotlin
import io.ktor.client.request.get
import io.ktor.client.request.header
import io.ktor.client.statement.bodyAsText
import io.ktor.http.ContentType
import io.ktor.server.response.respondTextWriter
import io.ktor.server.routing.get
import io.ktor.server.routing.routing
import io.ktor.server.testing.testApplication

data class Event(val id: Int, val data: String) {
    // one event in the text/event-stream format
    fun toSse() = "id: $id\ndata: $data\n\n"
}

val history = mutableListOf<Event>()

fun publish(data: String) {
    history += Event(history.size + 1, data)
}

fun main() = testApplication {
    routing {
        get("/events") {
            val lastId = call.request
                .headers["Last-Event-ID"]?.toInt() ?: 0
            call.respondTextWriter(
                    ContentType.Text.EventStream) {
                // rereads what came after that id
                history.filter { it.id > lastId }
                    .forEach { write(it.toSse()) }
                flush()
            }
        }
    }

    suspend fun connect(lastId: Int) {
        println("> GET /events Last-Event-ID: $lastId")
        val response = client.get("/events") {
            header("Last-Event-ID", lastId)
        }
        print(response.bodyAsText())
    }

    publish("out for delivery")
    publish("on your street")
    connect(0)
    // the connection drops; two events arrive
    publish("arriving")
    publish("delivered")
    // EventSource reconnects with the last id
    connect(2)
}
```

```output
> GET /events Last-Event-ID: 0
id: 1
data: out for delivery

id: 2
data: on your street

> GET /events Last-Event-ID: 2
id: 3
data: arriving

id: 4
data: delivered
```

```notes
15 = "Without a stored history, there is nothing to reread: the server only sends the new."
29 = "The id is the last one the client ALREADY has: strictly greater."
```

## armadilha.kt

{{quiz:c2-trap-5}}

# SSE in FastAPI: resuming where it stopped {track=python}

- SSE is text: id, event and data blocks, separated by a blank line, in a response that never ends.
- On reconnect, EventSource sends Last-Event-ID, and the server resends what came after it, if it kept a history.
- In FastAPI the endpoint declares `response_class=EventSourceResponse` and yields a `ServerSentEvent` at each new event.
- An idle `async def` connection holds no thread, but it holds a coroutine, a buffer and a file descriptor.

## ideia.md

```md
# SSE in FastAPI
- `EventSourceResponse` (from `fastapi.sse`) turns an **async generator** into `text/event-stream`: one `yield`, one event.
- `ServerSentEvent(data=obj)` sends JSON; `raw_data` sends the string exactly as it is.
- On reconnect, EventSource sends **Last-Event-ID**, which arrives as a `Header()` parameter.
- Live events: one `asyncio.Queue` per connection, registered at the start and taken out when the connection ends.
- Wait with `await`: a blocking call stops the **event loop**, and every connection with it.
```

```notes
2 = "Inside a generator, `try`/`finally` works as in any function."
3 = "Without `raw_data`, the string goes out quoted: `data` is always serialized to JSON."
6 = "Idle for 15 s, FastAPI sends a `: ping` comment on its own."
```

```panel
kind = "text"
title = "What goes over the wire"
caption = "A line starting with `:` is a comment and works as a heartbeat. FastAPI writes `data` before `id`; the order of the fields does not matter."
lines = [
  "`data: out for delivery`",
  "`id: 1`",
  "(a blank line closes the event)",
  "`: ping`",
]
```

## resume.py

```python
from typing import Annotated

from fastapi import FastAPI, Header
from fastapi.sse import EventSourceResponse, ServerSentEvent
from fastapi.testclient import TestClient

app = FastAPI()
history: list[str] = ["out for delivery", "on your street"]


# the server rereads from the log what came after
@app.get("/events", response_class=EventSourceResponse)
async def events(last_event_id: Annotated[int, Header()] = 0):
    for n, status in enumerate(history, start=1):
        if n > last_event_id:
            yield ServerSentEvent(raw_data=status, id=str(n))


client = TestClient(app)


def connect(last: int) -> None:
    print(f"> GET /events Last-Event-ID: {last}")
    headers = {"Last-Event-ID": str(last)}
    print(client.get("/events", headers=headers).text, end="")


connect(0)
# the connection drops; two events arrive
history += ["arriving", "delivered"]
# EventSource reconnects with the last id
connect(2)
```

```output
> GET /events Last-Event-ID: 0
data: out for delivery
id: 1

data: on your street
id: 2

> GET /events Last-Event-ID: 2
data: arriving
id: 3

data: delivered
id: 4
```

```notes
8 = "Without a stored history, there is nothing to reread: the server only sends the new."
15 = "The id is the last one the client ALREADY has: strictly greater."
```

## armadilha.py

{{quiz:c2-trap-3}}

# SSE in Go: resuming where it stopped {track=go}

- SSE is text: id, event and data blocks, separated by a blank line, in a response that never ends.
- On reconnect, EventSource sends Last-Event-ID, and the server resends what came after it, if it kept a history.
- In net/http the handler writes each event and sends it with Flush; the stream lives while the handler has not returned.
- When the client leaves, r.Context() is canceled: the handler returns and removes its channel.

## ideia.md

```md
# SSE in Go
- The handler sets `Content-Type: text/event-stream`, writes each event and calls Flush.
- `http.NewResponseController(w).Flush()` sends what is in the buffer now.
- Each client has a channel; the handler waits on it and on `r.Context().Done()`.
- On reconnect, EventSource sends **Last-Event-ID**; the server rereads what came after it.
- The server's **WriteTimeout** covers the whole response: clear it for the stream with `SetWriteDeadline(time.Time{})`.
```

```notes
5 = "Use the order version or the offset as the id: that is what lets you reread."
6 = "`WriteTimeout` is zero, no limit, unless you set it. An idle stream still holds a goroutine, a connection and a file descriptor."
```

## resume.go

```go
package main

import (
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"strconv"
)

var history = []string{"out for delivery", "on your street"}

func events(w http.ResponseWriter, r *http.Request) {
	w.Header().Set("Content-Type", "text/event-stream")
	// an absent header reads as 0
	last, _ := strconv.Atoi(r.Header.Get("Last-Event-ID"))
	rc := http.NewResponseController(w)
	for i := max(last, 0); i < len(history); i++ {
		fmt.Fprintf(w, "id: %d\ndata: %s\n\n",
			i+1, history[i])
		rc.Flush() // send it now
	}
}

func connect(url, lastEventID string) {
	fmt.Println("> GET /events Last-Event-ID:", lastEventID)
	req, _ := http.NewRequest("GET", url, nil)
	req.Header.Set("Last-Event-ID", lastEventID)
	resp, err := http.DefaultClient.Do(req)
	if err != nil {
		fmt.Println(err)
		return
	}
	defer resp.Body.Close()
	body, _ := io.ReadAll(resp.Body)
	fmt.Print(string(body))
}

func main() {
	srv := httptest.NewServer(http.HandlerFunc(events))
	defer srv.Close()
	connect(srv.URL, "0")
	// the connection drops; two events arrive
	history = append(history, "arriving", "delivered")
	// EventSource reconnects with the last id
	connect(srv.URL, "2")
}
```

```output
> GET /events Last-Event-ID: 0
id: 1
data: out for delivery

id: 2
data: on your street

> GET /events Last-Event-ID: 2
id: 3
data: arriving

id: 4
data: delivered
```

```notes
11 = "Without a stored history, there is nothing to reread: the server only sends the new."
18 = "IDs start at 1, so index `last` is the first event the client has not seen."
```

## armadilha.go

{{quiz:c2-trap-2}}

# SSE in Node.js: resuming where it stopped {track=js-ts}

- SSE is text: id, event and data blocks, separated by a blank line, in a response that never ends.
- On reconnect, EventSource sends Last-Event-ID, and the server resends what came after it, if it kept a history.
- With node:http the handler leaves the response open, keeps it per order and removes it when it closes.
- An idle connection holds no thread, but it holds a connection, a buffer and a file descriptor.

## ideia.md

```md
# SSE in Node.js
- With **node:http**, the handler sends `content-type: text/event-stream` and leaves the response open: each `res.write` sends a piece.
- The server keeps the open responses per order, in a `Map` of `Set`s, and writes to each one.
- The client went away: the response emits `close`. That is where it leaves the `Set`.
- On reconnect, EventSource sends **Last-Event-ID**, read in `req.headers["last-event-id"]`.
- The server rereads from its history what came after that id.
```

```notes
2 = "By default Node does not cut an idle response; whoever does is usually the balancer in front."
6 = "Use the aggregate version or the offset as the id: that is what lets you reread."
```

```panel
kind = "text"
title = "What goes over the wire"
caption = "A line starting with `:` is a comment and works as a heartbeat. A compression layer can hold the event: flush it."
lines = [
  "`id: 7`",
  "`event: status`",
  "`data: {\"order\":1001,\"status\":\"OUT_FOR_DELIVERY\"}`",
  "(a blank line closes the event)",
  "`: ping`",
]
```

```panel
kind = "table"
title = "WebSocket in Node.js: the `ws` library"
caption = "`ws` has no broker: the fan-out between instances is yours to build."
header = ["Piece", "Does"]
rows = [
  ["`new WebSocketServer({ server })`", "turns the support on"],
  ["`socket.on(\"message\", ...)`", "receives from one client"],
  ["`socket.send(data)`", "sends to one connection"],
  ["a `Set` of sockets per topic", "in memory: this instance only"],
  ["Redis Pub/Sub", "reaches all instances"],
]
```

## resume.ts

```typescript
type SseEvent = { id: number; data: string };
const log: SseEvent[] = [];

// one event in the text/event-stream format
function sse(e: SseEvent): string {
  return `id: ${e.id}\ndata: ${e.data}\n`;
}

// the server rereads from the log what came after
function connect(lastEventId: number) {
  console.log(`> GET /events Last-Event-ID: ${lastEventId}`);
  for (const e of log)
    if (e.id > lastEventId)
      console.log(sse(e));
}

function publish(data: string) {
  log.push({ id: log.length + 1, data });
}

publish("out for delivery");
publish("on your street");
connect(0);
// the connection drops; two events arrive
publish("arriving");
publish("delivered");
// EventSource reconnects with the last id
connect(2);
```

```output
> GET /events Last-Event-ID: 0
id: 1
data: out for delivery

id: 2
data: on your street

> GET /events Last-Event-ID: 2
id: 3
data: arriving

id: 4
data: delivered
```

```notes
2 = "Without a stored history, there is nothing to reread: the server only sends the new."
13 = "The id is the last one the client ALREADY has: strictly greater."
```

## armadilha.ts

{{quiz:c2-trap-4}}

# The event reached the wrong instance

- Emitters and WebSocket sessions live in the memory of one instance; the event may land on another.
- In the same consumer group, each record goes to one instance only: in staging it works, in production only some receive it.
- Fix: pub/sub fan-out between instances, and each one delivers to its local connections.
- Sticky session does not fix it: it pins the client to an instance, it does not carry the event to it.
- With STOMP, enableSimpleBroker only sees its own instance; enableStompBrokerRelay on RabbitMQ does the fan-out.

## ideia.md

```md
# The notice landed on the wrong desk
A call center with ten agents: Ms. Maria's notice landed on agent 3, and she is on the line with agent 7.
- Emitters and WebSocket sessions sit in the memory of **one** instance. The event lands on one; the client may be on another.
- **Fix**: whoever receives it publishes to a channel that all of them subscribe to (Redis Pub/Sub, RabbitMQ fanout exchange). Each one delivers to its local connections.
- **Sticky session does not fix it**: it pins the client to an instance, it does not carry the event to it.
```

```panel
kind = "table"
track = "java"
title = "WebSocket in Spring comes with STOMP (Simple Text Oriented Messaging Protocol)"
caption = "The broker relay is the ready-made fan-out: RabbitMQ delivers to whoever is subscribed on any instance."
header = ["Piece", "Does"]
rows = [
  ["`@EnableWebSocketMessageBroker`", "turns the support on"],
  ["`@MessageMapping`", "receives from the client"],
  ["`SimpMessagingTemplate`", "sends from anywhere"],
  ["`enableSimpleBroker(\"/topic\")`", "in-memory broker: this instance only"],
  ["`enableStompBrokerRelay(\"/topic\")`", "RabbitMQ on port 61613: all instances"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## Fanout.java

```java
import java.util.*;

public class Fanout {
    // connections in each instance's memory
    static Map<String, List<String>> connections =
        Map.of("A", List.of("Ana", "Davi"),
               "B", List.of("Bruno", "Eva"),
               "C", List.of("Carla"));
    // instances subscribed to the channel
    static List<String> channel = List.of("A", "B", "C");

    static List<String> deliverLocal(String inst) {
        return connections.get(inst);
    }

    // the Kafka record landed on one instance only
    static void receive(String inst, boolean channelOn) {
        var who = new ArrayList<String>();
        if (channelOn) // publishes; all deliver
            for (String i : channel)
                who.addAll(deliverLocal(i));
        else
            who.addAll(deliverLocal(inst));
        System.out.println((channelOn ? "with" : "without")
            + " channel: " + who.size()
            + " of 5 received " + who);
    }

    public static void main(String[] a) {
        receive("A", false);
        receive("A", true);
    }
}
```

```output
without channel: 2 of 5 received [Ana, Davi]
with channel: 5 of 5 received [Ana, Davi, Bruno, Eva, Carla]
```

```notes
10 = "With one group id per instance, each reads all the records. The cost is every instance processing 100% of the topic."
```

```kotlin name=fanout.kt
// connections in each instance's memory
val CONNECTIONS = mapOf(
    "A" to listOf("Ana", "Davi"),
    "B" to listOf("Bruno", "Eva"),
    "C" to listOf("Carla"))

// the Kafka record landed on one instance only
fun receive(instance: String, channelOn: Boolean) {
    // all hear the channel
    val targets =
        if (channelOn) CONNECTIONS.keys
        else setOf(instance)
    val got = targets.flatMap(CONNECTIONS::getValue)
    val how = if (channelOn) "with" else "without"
    println("$how channel: ${got.size} of 5 " +
        "received $got")
}

fun main() {
    receive("A", channelOn = false)
    receive("A", channelOn = true)
}
```

```output
without channel: 2 of 5 received [Ana, Davi]
with channel: 5 of 5 received [Ana, Davi, Bruno, Eva, Carla]
```

```notes
9 = "With the channel, the record reaches every instance. With one group id per instance, each reads all the records and processes 100% of the topic."
```

```python name=fanout.py
# connections in each instance's memory
CONNECTIONS = {"A": ["Ana", "Davi"],
               "B": ["Bruno", "Eva"],
               "C": ["Carla"]}
# instances subscribed to the channel
CHANNEL = ["A", "B", "C"]


def deliver_local(instance: str) -> list[str]:
    return CONNECTIONS[instance]


# the Kafka record landed on one instance only
def receive(instance: str, channel_on: bool) -> None:
    targets = CHANNEL if channel_on else [instance]
    got = [name for i in targets for name in deliver_local(i)]
    how = "with" if channel_on else "without"
    print(f"{how} channel: {len(got)} of 5 received {got}")


receive("A", channel_on=False)
receive("A", channel_on=True)
```

```output
without channel: 2 of 5 received ['Ana', 'Davi']
with channel: 5 of 5 received ['Ana', 'Davi', 'Bruno', 'Eva', 'Carla']
```

```notes
15 = "With one group id per instance, each reads all the records. The cost is every instance processing 100% of the topic."
```

```go name=fanout.go
package main

import "fmt"

var (
	// connections in each instance's memory
	connections = map[string][]string{
		"A": {"Ana", "Davi"},
		"B": {"Bruno", "Eva"},
		"C": {"Carla"},
	}
	// instances subscribed to the channel
	channel = []string{"A", "B", "C"}
)

func deliverLocal(inst string) []string {
	return connections[inst]
}

// the Kafka record landed on one instance only
func receive(inst string, channelOn bool) {
	var who []string
	label := "without"
	if channelOn { // publishes; all deliver
		label = "with"
		for _, i := range channel {
			who = append(who, deliverLocal(i)...)
		}
	} else {
		who = append(who, deliverLocal(inst)...)
	}
	fmt.Printf("%s channel: %d of 5 received %v\n",
		label, len(who), who)
}

func main() {
	receive("A", false)
	receive("A", true)
}
```

```output
without channel: 2 of 5 received [Ana Davi]
with channel: 5 of 5 received [Ana Davi Bruno Eva Carla]
```

```notes
13 = "With one group id per instance, each reads all the records. The cost is every instance processing 100% of the topic."
```

```typescript name=fanout.ts
// connections in each instance's memory
const connections = new Map([
  ["A", ["Ana", "Davi"]],
  ["B", ["Bruno", "Eva"]],
  ["C", ["Carla"]],
]);
// instances subscribed to the channel
const channel = ["A", "B", "C"];

const deliverLocal = (inst: string) =>
  connections.get(inst) ?? [];

// the Kafka record landed on one instance only
function receive(inst: string, channelOn: boolean) {
  const who = channelOn // publishes; all deliver
    ? channel.flatMap(deliverLocal)
    : deliverLocal(inst);
  console.log(`${channelOn ? "with" : "without"} channel: `
    + `${who.length} of 5 received [${who.join(", ")}]`);
}

receive("A", false);
receive("A", true);
```

```output
without channel: 2 of 5 received [Ana, Davi]
with channel: 5 of 5 received [Ana, Davi, Bruno, Eva, Carla]
```

```notes
8 = "With one group id per instance, each reads all the records. The cost is every instance processing 100% of the topic."
```

# A long connection also needs operating

- Proxies and load balancers cut idle connections, usually at 60 s: heartbeat below that.
- A deploy drops everyone together: exponential backoff with jitter, gradual deploy and a limit on new connections per second.
- You size by simultaneous connections: with SseEmitter the limit is memory, ulimit -n and max-connections, not Tomcat's threads.
- On HTTP/1.1 the browser opens only 6 connections per domain; HTTP/2 multiplexes.

## ideia.md

```md
# Each connection costs
- Socket, memory and file descriptor: size by **simultaneous connections**, not by req/s.
- With SseEmitter the limit is not Tomcat's 200 threads: it is memory, `ulimit -n` and `server.tomcat.max-connections` (8192 in Boot).
- A proxy cuts the idle ones: heartbeat below it. `: ping` in SSE, ping/pong in WebSocket.
- A deploy drops everyone together: exponential backoff with jitter, gradual deploy and a limit on new connections per second.
- HTTP/1.1: at most 6 connections per domain, and six tabs with SSE freeze the site. HTTP/2 multiplexes.
```

```notes
3 = "Virtual threads make blocking writes cheaper, but they do not remove memory or descriptor use."
4 = "Behind Nginx: `proxy_buffering off` or the `X-Accel-Buffering: no` header, or the events get stuck."
```

```kotlin name=ideia.md
# Each connection costs
- Socket, memory and file descriptor: size by **simultaneous connections**, not by req/s.
- With a `suspend` handler, the limit is memory and `ulimit -n`, not threads.
- A proxy cuts the idle ones: heartbeat below it (`pingPeriod` in `WebSockets`). `: ping` in SSE.
- A deploy drops everyone together: exponential backoff with jitter, gradual deploy and a limit on new connections per second.
- HTTP/1.1: at most 6 connections per domain, and six tabs with SSE freeze the site. HTTP/2 multiplexes.
```

```notes
3 = "A blocking call holds its thread: move it to `Dispatchers.IO`."
4 = "Behind Nginx: `proxy_buffering off` or the `X-Accel-Buffering: no` header, or the events get stuck."
```

```python name=ideia.md
# Each connection costs
- Socket, memory and file descriptor: size by **simultaneous connections**, not by req/s.
- With `async def`, the limit is memory and `ulimit -n`, not threads.
- A proxy cuts the idle ones: heartbeat below it. `: ping` in SSE, ping/pong in WebSocket.
- A deploy drops everyone together: exponential backoff with jitter, gradual deploy and a limit on new connections per second.
- HTTP/1.1: at most 6 connections per domain, and six tabs with SSE freeze the site. HTTP/2 multiplexes.
```

```notes
3 = "A blocking call stops the event loop: use `asyncio.to_thread`."
4 = "Behind Nginx: `proxy_buffering off` or the `X-Accel-Buffering: no` header, or the events get stuck."
```

```panel
kind = "bars"
title = "Who cuts the idle connection"
caption = "ALB (Application Load Balancer), from AWS (Amazon Web Services). A third of the timeout leaves slack."
unit = "s"
items = [
  { label = "ALB", value = 60.0, color = "erro" },
  { label = "Nginx proxy_read_timeout", value = 60.0, color = "erro" },
  { label = "heartbeat", value = 20.0, color = "ok" },
]
```

## incidente-60s.log

{{quiz:c4-incident-1}}

## incidente-manada.log

{{quiz:c4-incident-2}}

# Going deeper: what the interviewer digs into

- Redis Pub/Sub stores nothing: for replay, the fan-out goes through a log (Redis Streams or Kafka) and the SSE id becomes the entry id.
- The browser does not send Authorization on a WebSocket: a cookie with Origin checked, a short ticket in the query or a token in the STOMP CONNECT.
- The connection outlives the token: I keep the expiry per session and close it, or ask for a renewed token.
- A slow client fills the server buffer: time and buffer limits close the session.
- Deploy with 100 thousand connections: drain, don't cut. Readiness fails, I close gradually and swap a few pods at a time.

## incidente-pubsub.log

{{quiz:c5-incident-1}}

## seguranca.md

```md
# Authenticating and watching the connection
- The browser's WebSocket does not let you send `Authorization` in the handshake.
- Ways: a session cookie, a short single-use ticket in the query, or a token in the STOMP CONNECT frame, validated in a `ChannelInterceptor`.
- With a cookie, check `Origin`: WebSocket does not follow CORS (Cross-Origin Resource Sharing). The attack is cross-site WebSocket hijacking.
- A long token in the query string ends up in the access log.
- The connection outlives the token: keep the expiry per session and close it, or ask for a renewed token. The same record closes everything on logout.
```

```notes
3 = "The ticket comes from an authenticated call and is valid for a few seconds."
4 = "Spring accepts only the same origin by default; `setAllowedOriginPatterns` widens it."
```

```kotlin name=seguranca.md
# Authenticating and watching the connection
- The browser's WebSocket does not let you send `Authorization` in the handshake.
- Ways: a session cookie, a short single-use ticket in the query, or a token in the first message (with STOMP, the CONNECT frame), validated before anything else.
- With a cookie, check `Origin`: WebSocket does not follow CORS (Cross-Origin Resource Sharing). The attack is cross-site WebSocket hijacking.
- A long token in the query string ends up in the access log.
- The connection outlives the token: keep the expiry per session and close it, or ask for a renewed token. The same record closes everything on logout.
```

```notes
3 = "The ticket comes from an authenticated call and is valid for a few seconds."
4 = "The `webSocket` route does not check `Origin`: compare `call.request.headers[\"Origin\"]` and close before reading anything."
```

```python name=seguranca.md
# Authenticating and watching the connection
- The browser's WebSocket does not let you send `Authorization` in the handshake.
- Ways: a session cookie, a short single-use ticket in the query, or a token in the first message (with STOMP, the CONNECT frame), validated before anything else.
- With a cookie, check `Origin`: WebSocket does not follow CORS (Cross-Origin Resource Sharing). The attack is cross-site WebSocket hijacking.
- A long token in the query string ends up in the access log.
- The connection outlives the token: keep the expiry per session and close it, or ask for a renewed token. The same record closes everything on logout.
```

```notes
3 = "The ticket comes from an authenticated call and is valid for a few seconds."
4 = "FastAPI does not check `Origin` on a WebSocket, and `CORSMiddleware` only covers HTTP: compare `websocket.headers[\"origin\"]` before `accept()`."
```

```panel
kind = "list"
track = "java"
title = "Slow client"
items = [
  "The buffer that grows is the server's, not the client's.",
  "A raw `WebSocketSession` does not accept concurrent sends.",
  "`ConcurrentWebSocketSessionDecorator` queues and, when the time or buffer limit is exceeded, closes the session or drops.",
  "With STOMP: `setSendTimeLimit` and `setSendBufferSizeLimit`, default 10 s and 512 KB.",
]
```
