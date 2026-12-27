+++
title = "Project: load, resilience and the story"
npc = "Ruth Abernathy"
hello = [
  "Fifth floor. In this room your project becomes a story.",
  "I'll ask \"how did you measure that?\". Have the answer ready.",
]
after = "Measured numbers, one thing that broke, one change you made. See you in the next round."

[techniques.open-model-load]
name = "Open model load"
desc = "k6 constant-arrival-rate keeps the rate when the system slows; fixed VUs with sleep send less and hide the problem."

[techniques.one-change-per-run]
name = "One change per run"
desc = "Between measurements change one thing, keep the rate and the machine, write it down and repeat it."

[techniques.name-lab-shortcuts]
name = "Name the lab shortcuts"
desc = "Separate design from shortcut: outbox and probes stay; one broker becomes three, with RF 3 and min.insync.replicas 2."
+++

# An honest load test

- Open model (constant-arrival-rate) keeps the rate when the system slows; fixed VUs send less exactly then.
- Mean and median hide the tail. A p99 and error threshold makes k6 exit 99: a CI gate.
- dropped_iterations above 0 voids the run: the generator failed, not the service.
- Capacity: the rate where the p99 crosses the target. One change per run, same rate and machine.

## ideia.md

```md
# Measure honestly
**Open model**: k6 `constant-arrival-rate` keeps sending when the system slows. **Closed**: fixed **VUs** (Virtual Users) wait for each answer, so load drops.
Judge by the **p99**, not the mean: the mean hides the tail.
**Thresholds** on p99 and errors make k6 exit **99**: the **CI** (Continuous Integration) gate.
`dropped_iterations` above 0: the generator ran out of VUs. Discard the run.
**Capacity** = raise the rate until the p99 crosses the target.
```

```notes
2 = "The closed model's error is called coordinated omission: the generator waits for the system and stops measuring the wait."
3 = "A screen making 50 calls hits some call's p99 in 1 − 0.99^50 ≈ 39% of loads: the tail becomes the rule."
6 = "Change one variable per run, same rate and machine; change two and you can't tell which helped."
```

```panel
kind = "bars"
title = "Real k6 2.3.0 output, fake server"
caption = "2 in every 100 took 600 ms; only the p99 saw it."
unit = "ms"
items = [
  { label = "p50", value = 6.29, color = "ok", text = "6,29 ms" },
  { label = "p95", value = 8.25, color = "ok", text = "8,25 ms" },
  { label = "p99", value = 601.33, color = "erro", text = "601,33 ms" },
]
```

## OpenVsClosed.java

```java
import java.util.Locale;

public class OpenVsClosed {
    public static void main(String[] args) {
        int vus = 100;        // closed: fixed VUs
        double sleep = 1.0;   // seconds between requests
        int rate = 100;       // open: arrivals per second
        for (double lat : new double[] {0.005, 0.5, 2.0}) {
            // a VU waits for its answer, then sleeps
            double closed = vus / (lat + sleep);
            System.out.printf(Locale.ROOT,
                "latency %4.0f ms: closed %5.1f/s,"
                    + " open %d/s%n",
                lat * 1000, closed, rate);
        }
        System.out.println("slower system, less load:"
            + " the closed test looks fine");
    }
}
```

```output
latency    5 ms: closed  99.5/s, open 100/s
latency  500 ms: closed  66.7/s, open 100/s
latency 2000 ms: closed  33.3/s, open 100/s
slower system, less load: the closed test looks fine
```

```notes
10 = "The cycle is latency + sleep. This is the formula you complete in the quiz."
```

```go name=open_vs_closed.go
package main

import "fmt"

func main() {
	vus := 100   // closed: fixed VUs
	sleep := 1.0 // seconds between requests
	rate := 100  // open: arrivals per second
	for _, lat := range []float64{0.005, 0.5, 2.0} {
		// a VU waits for its answer, then sleeps
		closed := float64(vus) / (lat + sleep)
		fmt.Printf("latency %4.0f ms: closed %5.1f/s,"+
			" open %d/s\n", lat*1000, closed, rate)
	}
	fmt.Println("slower system, less load:" +
		" the closed test looks fine")
}
```

```output
latency    5 ms: closed  99.5/s, open 100/s
latency  500 ms: closed  66.7/s, open 100/s
latency 2000 ms: closed  33.3/s, open 100/s
slower system, less load: the closed test looks fine
```

```notes
11 = "The cycle is latency + sleep: a VU starts its next request only after both."
```

```python name=open_vs_closed.py
vus = 100    # closed: fixed VUs
pause = 1.0  # seconds between requests
rate = 100   # open: arrivals per second

for latency in (0.005, 0.5, 2.0):
    # a VU waits for its answer, then sleeps
    closed = vus / (latency + pause)
    print(f"latency {latency * 1000:4.0f} ms: "
          f"closed {closed:5.1f}/s, open {rate}/s")

print("slower system, less load: the closed test looks fine")
```

```output
latency    5 ms: closed  99.5/s, open 100/s
latency  500 ms: closed  66.7/s, open 100/s
latency 2000 ms: closed  33.3/s, open 100/s
slower system, less load: the closed test looks fine
```

```notes
7 = "The cycle of a VU is the response and then the pause."
```

## incidente-k6.log

{{quiz:c1-incident-1}}

## armadilha.java

{{quiz:c1-trap-1}}

# Pool math: Little's law times pods

- Busy connections = rate × time holding one (Little): 200 req/s × 20 ms = 4.
- Pool × the HPA's maxReplicas, plus other clients, must fit in max_connections, or PostgreSQL refuses everyone ("too many clients already").
- More pods split the load: no bigger pool per pod. Pool dry? Shorten the hold first.
- At the limit: smaller pool, smaller maxReplicas, or PgBouncer.

## ideia.md

```md
# Little for the pool, a sum across pods
**Little**: busy connections = rate × time holding one.
Each pod opens its own pool: the database sees **pool × pods**, up to the **HPA** (Horizontal Pod Autoscaler) maximum.
More pods split the load: no bigger pool per pod.
A long time holding the connection drains the pool: fix it there first.
```

```notes
2 = "Little gives the average; short peaks need slack, so alert above ~50% pool use."
```

```panel
kind = "table"
title = "Defaults you inherit"
header = ["Piece", "Default"]
rows = [
  ["HikariCP (Java)", "`maximumPoolSize` 10, `connectionTimeout` 30 s"],
  ["PostgreSQL", "`max_connections` 100 (check with `SHOW max_connections`)"],
]
```

```panel
kind = "table"
track = "go"
title = "Pool defaults in Go"
caption = "NumCPU counts the CPUs of the node, not the CPU limit."
header = ["Piece", "Default"]
rows = [
  ["pgxpool", "`MaxConns` is the larger of 4 and NumCPU; `Acquire` waits until its context ends"],
  ["database/sql", "no limit on open connections until `SetMaxOpenConns`"],
]
```

## PoolMath.java

```java
public class PoolMath {
    static final int OTHERS = 15, MAX_CONN = 100;

    static void run(String name, double ms, int hpaMax) {
        int rps = 200, pool = 10, pods = 2;
        double busy = rps * ms / 1000;      // Little
        int peak = hpaMax * pool + OTHERS; // sum
        System.out.printf("%s busy %2.0f of %d (%3.0f%%),"
            + " peak %3d/%d %s%n", name, busy,
            pods * pool, 100 * busy / (pods * pool),
            peak, MAX_CONN,
            peak <= MAX_CONN ? "OK" : "OVER");
    }

    public static void main(String[] args) {
        run("A  20 ms, HPA 4: ", 20, 4);
        run("B  20 ms, HPA 12:", 20, 12);
        run("C 150 ms, HPA 4: ", 150, 4);
    }
}
```

```output
A  20 ms, HPA 4:  busy  4 of 20 ( 20%), peak  55/100 OK
B  20 ms, HPA 12: busy  4 of 20 ( 20%), peak 135/100 OVER
C 150 ms, HPA 4:  busy 30 of 20 (150%), peak  55/100 OK
```

```notes
7 = "Each pod opens the whole pool: 12 pods × 10 + 15 others = 135 > 100."
18 = "150 ms holding the connection: 30 busy against 20 in the pool, so requests queue in Hikari. An HTTP call inside a transaction does this (ch. 3)."
```

```go name=pool_math.go
package main

import "fmt"

const others, maxConn = 15, 100

func run(name string, ms float64, hpaMax int) {
	rps, pool, pods := 200.0, 10, 2
	busy := rps * ms / 1000      // Little
	peak := hpaMax*pool + others // sum
	state := "OK"
	if peak > maxConn {
		state = "OVER"
	}
	fmt.Printf("%s busy %2.0f of %d (%3.0f%%),"+
		" peak %3d/%d %s\n", name, busy, pods*pool,
		100*busy/float64(pods*pool), peak, maxConn, state)
}

func main() {
	run("A  20 ms, HPA 4: ", 20, 4)
	run("B  20 ms, HPA 12:", 20, 12)
	run("C 150 ms, HPA 4: ", 150, 4)
}
```

```output
A  20 ms, HPA 4:  busy  4 of 20 ( 20%), peak  55/100 OK
B  20 ms, HPA 12: busy  4 of 20 ( 20%), peak 135/100 OVER
C 150 ms, HPA 4:  busy 30 of 20 (150%), peak  55/100 OK
```

```notes
10 = "Each pod may open the whole pool: 12 pods × 10 + 15 others = 135 > 100."
23 = "150 ms holding the connection: 30 busy against 20 in the pool, so requests queue in Acquire. An HTTP call inside a transaction does this (ch. 3)."
```

```python name=pool_math.py
OTHERS, MAX_CONN = 15, 100


def run(name: str, ms: int, hpa_max: int) -> None:
    rps, pool, pods = 200, 10, 2
    busy = rps * ms / 1000            # Little
    peak = hpa_max * pool + OTHERS    # sum
    usage = 100 * busy / (pods * pool)
    state = "OK" if peak <= MAX_CONN else "OVER"
    print(f"{name} busy {busy:2.0f} of {pods * pool} "
          f"({usage:3.0f}%), peak {peak:3d}/{MAX_CONN} {state}")


run("A  20 ms, HPA 4: ", 20, 4)
run("B  20 ms, HPA 12:", 20, 12)
run("C 150 ms, HPA 4: ", 150, 4)


# SQLAlchemy defaults:
# - pool_size: 5
# - max_overflow: 10
# - pool_timeout: 30 s
```

```output
A  20 ms, HPA 4:  busy  4 of 20 ( 20%), peak  55/100 OK
B  20 ms, HPA 12: busy  4 of 20 ( 20%), peak 135/100 OVER
C 150 ms, HPA 4:  busy 30 of 20 (150%), peak  55/100 OK
```

```notes
7 = "Each pod opens the whole pool: 12 pods × 10 + 15 others = 135 > 100."
16 = "With 150 ms holding the connection: 30 busy against a pool of 20, and requests queue up. An HTTP call inside the transaction does this (ch. 3)."
```

## incidente-campanha.log

{{quiz:c2-incident-1}}

# When the provider gets slow

- An outside call inside the transaction holds a DB connection: a slow PSP drains the pool for every endpoint.
- 3 retries of 1 s pass 3 s, over a 500 ms p99: move the PSP off the POST (outbox + consumer, alert on lag).
- Retry only timeouts and 5xx, with YOUR idempotency key (the charge id), backoff and jitter.
- Retries multiply load; the circuit breaker opens on failures and slow calls and answers at once.

## incidente-checkout.log

{{quiz:c3-incident-1}}

## ideia.md

```md
# A slow PSP, step by step
**PSP** (Payment Service Provider): the budget math comes first. Retries on the sync path blow the p99.
Take it off the sync path: outbox plus consumer, and alert on consumer lag.
Retry only the transient (timeout, 5xx), with the PSP idempotency key, backoff, jitter. Timeouts: see the port's chapter.
**Circuit breaker**: opens on failures and on slow calls, without counting 4xx.
```

```notes
4 = "Spring RestTemplate: timeout → ResourceAccessException, 5xx → HttpServerErrorException, 4xx → HttpClientErrorException."
5 = "If it must be synchronous: one short attempt and almost no retry."
```

```go name=ideia.go
// A slow PSP, step by step
package main

// PSP (Payment Service Provider): the budget math
// comes first. Retries on the sync path
// blow the p99.
// Take it off the sync path: outbox plus consumer,
// and alert on consumer lag.
// Retry only the transient (timeout, 5xx), with the PSP
// idempotency key, backoff, jitter. Timeouts: see the
// port's chapter.
// Circuit breaker: opens on failures and on slow calls,
// without counting 4xx.
```

```notes
8 = "If it must be synchronous: one short attempt and almost no retry."
9 = "Go's http.Client returns a nil error for 4xx and 5xx: check resp.StatusCode. A timeout does come back as an error."
```

```python name=ideia.md
# A slow PSP, step by step
**PSP** (Payment Service Provider): the budget math comes first. Retries on the synchronous path blow the p99.
Take it off the synchronous path: outbox plus consumer, and alert on consumer lag.
Retry only the transient (timeout, 5xx), with the idempotency key at the PSP, backoff and jitter. Timeouts: see the deadlines chapter of the port.
**Circuit breaker**: opens on failures and on slowness, without counting 4xx.
```

```notes
4 = "In httpx: `TimeoutException` covers the timeouts; `raise_for_status()` raises `HTTPStatusError`, and the status says 4xx or 5xx."
5 = "If it must be synchronous: one short attempt and hardly any retry. The breaker comes from a library or a few lines of your own."
```

```panel
kind = "bars"
title = "Worst case on the sync path"
caption = "3.6 s against a 500 ms p99 target."
unit = "ms"
stacked = true
items = [
  { label = "try 1", value = 1000.0, color = "erro", text = "1 s" },
  { label = "wait", value = 200.0, color = "tipo", text = "200 ms" },
  { label = "try 2", value = 1000.0, color = "erro", text = "1 s" },
  { label = "wait", value = 400.0, color = "tipo", text = "400 ms" },
  { label = "try 3", value = 1000.0, color = "erro", text = "1 s" },
]
```

## PspResilient.java

```java
import io.github.resilience4j.circuitbreaker.*;
import io.github.resilience4j.retry.*;
import java.time.Duration;
import java.util.concurrent.TimeoutException;

public class PspResilient {
    static int calls = 0, refused = 0;

    static String psp() throws TimeoutException {
        calls++;                  // always times out
        throw new TimeoutException("PSP timeout");
    }

    static Retry retry() {
        return Retry.of("psp", RetryConfig.custom()
            .maxAttempts(3)
            .waitDuration(Duration.ofMillis(10))
            .retryExceptions(TimeoutException.class)
            .build());
    }

    public static void main(String[] args) {
        var retry = retry();
        for (int i = 0; i < 20; i++) {
            try { retry.executeCheckedSupplier(
                PspResilient::psp); }
            catch (Throwable e) { }
        }
        System.out.println("retry only: PSP got " + calls
            + " calls for 20 orders");

        calls = 0;
        var cb = CircuitBreaker.of("psp",
            CircuitBreakerConfig.custom()
                .slidingWindowType(CircuitBreakerConfig
                    .SlidingWindowType.COUNT_BASED)
                .slidingWindowSize(10)
                .minimumNumberOfCalls(10)
                .failureRateThreshold(50)
                .waitDurationInOpenState(
                    Duration.ofSeconds(10))
                .build());
        var guarded = CircuitBreaker
            .decorateCheckedSupplier(
                cb, PspResilient::psp);
        // retry outside: each attempt hits the circuit
        var both = Retry.decorateCheckedSupplier(
            retry(), guarded);
        for (int i = 0; i < 20; i++) {
            try { both.get(); }
            catch (CallNotPermittedException e) {
                refused++;
            }
            catch (Throwable e) { }
        }
        System.out.println("retry + circuit: PSP got "
            + calls + " calls, " + refused
            + " orders refused instantly, "
            + cb.getState());
    }
}
```

```output
retry only: PSP got 60 calls for 20 orders
retry + circuit: PSP got 10 calls, 17 orders refused instantly, OPEN
```

```notes
18 = "Only the transient. An open circuit (CallNotPermittedException) is not retried. In production, add jitter; the demo skips it to stay deterministic."
47 = "Retry outside: each attempt counts in the circuit's window."
59 = "OPEN answers in microseconds: the PSP gets to breathe."
```

```go name=psp_resilient.go
package main

import (
	"context"
	"errors"
	"fmt"
	"time"
)

var errOpen = errors.New("circuit open")
var calls, refused int

func psp() error {
	calls++ // always times out
	return context.DeadlineExceeded
}

// 3 attempts, only for the transient
func retry(op func() error) (err error) {
	for attempt := range 3 {
		if attempt > 0 {
			time.Sleep(10 * time.Millisecond)
		}
		err = op()
		if !errors.Is(err, context.DeadlineExceeded) {
			break
		}
	}
	return err
}

// window of 10, 50% of failures; one goroutine only
type breaker struct {
	window    []bool
	openUntil time.Time
}

func (b *breaker) open() bool {
	return time.Now().Before(b.openUntil)
}

func (b *breaker) call(op func() error) error {
	if b.open() {
		return errOpen
	}
	err := op()
	b.window = append(b.window, err != nil)
	b.window = b.window[max(0, len(b.window)-10):]
	failed := 0
	for _, f := range b.window {
		if f {
			failed++
		}
	}
	if len(b.window) == 10 && failed >= 5 {
		b.openUntil = time.Now().Add(10 * time.Second)
	}
	return err
}

func main() {
	for range 20 {
		retry(psp)
	}
	fmt.Printf("retry only: PSP got %d calls"+
		" for 20 orders\n", calls)

	calls = 0
	var cb breaker
	// retry outside: each attempt hits the circuit
	for range 20 {
		err := retry(func() error { return cb.call(psp) })
		if errors.Is(err, errOpen) {
			refused++
		}
	}
	state := "CLOSED"
	if cb.open() {
		state = "OPEN"
	}
	fmt.Printf("retry + circuit: PSP got %d calls, "+
		"%d orders refused instantly, %s\n",
		calls, refused, state)
}
```

```output
retry only: PSP got 60 calls for 20 orders
retry + circuit: PSP got 10 calls, 17 orders refused instantly, OPEN
```

```notes
25 = "Only the transient. An open circuit is another error, so it is not retried. In production, add jitter; the demo skips it to stay deterministic."
33 = "A hand-written sketch: no half-open state and no lock."
44 = "OPEN answers without calling: the PSP gets to breathe."
72 = "Retry outside: each attempt counts in the circuit's window."
```

```python name=resilient_psp.py
import time
from collections import deque

calls = 0


class CircuitOpen(Exception):
    pass


def psp() -> None:
    global calls
    calls += 1  # always times out
    raise TimeoutError("PSP timeout")


class Circuit:
    def __init__(self) -> None:
        self.window: deque[bool] = deque(maxlen=10)
        self.is_open = False  # no half-open in this model

    def call(self, function) -> None:
        if self.is_open:
            raise CircuitOpen()
        try:
            function()
        except TimeoutError:
            self.record(True)
            raise
        self.record(False)

    def record(self, failed: bool) -> None:
        self.window.append(failed)
        full = len(self.window) == self.window.maxlen
        if full and sum(self.window) * 2 >= len(self.window):
            self.is_open = True


def with_retry(function) -> None:
    for attempt in (1, 2, 3):
        try:
            return function()
        except TimeoutError:  # only the transient
            if attempt == 3:
                raise
            time.sleep(0.01)


for _ in range(20):
    try:
        with_retry(psp)
    except TimeoutError:
        pass
print(f"retry only: PSP got {calls} calls for 20 orders")

calls = 0
refused = 0
circuit = Circuit()
for _ in range(20):
    try:
        with_retry(lambda: circuit.call(psp))
    except CircuitOpen:
        refused += 1
    except TimeoutError:
        pass
print(f"retry + circuit: PSP got {calls} calls, "
      f"{refused} orders refused instantly, "
      f"open={circuit.is_open}")
```

```output
retry only: PSP got 60 calls for 20 orders
retry + circuit: PSP got 10 calls, 17 orders refused instantly, open=True
```

```notes
43 = "Only the transient. `CircuitOpen` is not a `TimeoutError`, so it is not retried. In production, turn on jitter."
61 = "Retry outside: each attempt counts in the circuit window."
```

# A pod dies under load

- On delete, SIGTERM and removal from the Service endpoints start together: an app that closes at once gets connection refused.
- Fix: preStop sleep, then graceful shutdown; terminationGracePeriodSeconds must cover both, or SIGKILL cuts mid-flight.
- Prove it: error type (refused/reset vs 5xx), timing next to the delete, the shutdown log. One change, same rate, repeat.
- A forced kill drops in-flight work anyway: idempotent retry is the base, shutdown an optimization.

## ideia.md

```md
# The shutdown race
On delete, **SIGTERM** (Signal Terminate) and the endpoints update start together: the pod can close before the traffic stops.
`preStop` with a `sleep` of a few seconds: the pod keeps serving while it leaves the endpoints.
`terminationGracePeriodSeconds` must cover sleep plus the Spring shutdown, or **SIGKILL** (Signal Kill, Sinal de Encerramento) cuts it.
Evidence first (error type, timing, log), then one change, repeated.
```

```notes
3 = "Distroless images lack a `sleep` binary. Kubernetes 1.30+ has native `lifecycle.preStop.sleep`; check your version."
```

```go name=ideia.go
// The shutdown race
package main

// On delete, SIGTERM (Signal Terminate) and the
// endpoints update start together: the pod can close
// before the traffic stops.
// preStop with a sleep of a few seconds: the pod keeps
// serving while it leaves the endpoints.
// terminationGracePeriodSeconds must cover the sleep
// plus Server.Shutdown and the rest, or SIGKILL (Signal
// Kill) cuts it.
// Evidence first (error type, timing, log), then one
// change, repeated.
// Order: delete pod; preStop sleep 5 s; endpoints
// updated; SIGTERM, and Shutdown finishes what is in
// flight; SIGKILL only past the grace period.
```

```notes
7 = "Distroless images lack a `sleep` binary. Kubernetes 1.30+ has native `lifecycle.preStop.sleep`; check your version."
```

```python name=ideia.md
# The shutdown race
On delete, **SIGTERM** (Signal Terminate) and the endpoint update start together: the pod may close before traffic stops.
A `preStop` with a `sleep` of a few seconds: the pod keeps serving while it leaves the endpoints.
`terminationGracePeriodSeconds` must cover the sleep plus the uvicorn shutdown (`--timeout-graceful-shutdown`) and the end of the `lifespan`, or **SIGKILL** (Signal Kill) cuts it.
Evidence first (error type, time, log), then one change, repeated.
delete pod:
1. delete pod
2. preStop: sleep 5 s (keeps serving)
3. endpoints updated (kube-proxy stops sending)
4. SIGTERM (uvicorn finishes what is in flight)
5. SIGKILL (only past the grace period)
Closing the shop: take the sign down, wait for who is at the door, then lock.
```

```notes
3 = "A distroless image has no `sleep` binary. Kubernetes 1.30+ has a native `lifecycle.preStop.sleep`; check your version."
```

```panel
kind = "flow"
track = "java"
title = "delete pod"
caption = "Closing the shop: take the sign down, wait for who is at the door, then lock."
steps = [
  "delete pod",
  ["preStop: sleep 5 s", "keeps serving"],
  ["endpoints updated", "kube-proxy stops sending"],
  ["SIGTERM", "Spring finishes what is in flight"],
  ["SIGKILL", "only past the grace period"],
]
```

## incidente-delete.log

{{quiz:c4-incident-1}}

## InFlight.java

```java
public class InFlight {
    static void deadline(int preStop, int drain,
                         int grace) {
        boolean ok = preStop + drain <= grace;
        System.out.println("preStop " + preStop
            + " + drain " + drain + " vs grace " + grace
            + ": " + (ok ? "OK" : "SIGKILL mid-flight"));
    }

    public static void main(String[] args) {
        double rps = 100, latencyS = 0.05;
        int pods = 2;
        // Little again: requests in flight on one pod
        double inFlight = rps * latencyS / pods;
        System.out.println("in flight on the dead pod: "
            + inFlight + " -> ~2 to 3 errors");
        deadline(5, 20, 30);
        deadline(10, 30, 30);
    }
}
```

```output
in flight on the dead pod: 2.5 -> ~2 to 3 errors
preStop 5 + drain 20 vs grace 30: OK
preStop 10 + drain 30 vs grace 30: SIGKILL mid-flight
```

```notes
14 = "Before fixing, explain the number k6 counted."
```

```go name=in_flight.go
package main

import "fmt"

func deadline(preStop, drain, grace int) {
	state := "OK"
	if preStop+drain > grace {
		state = "SIGKILL mid-flight"
	}
	fmt.Printf("preStop %d + drain %d vs grace %d: %s\n",
		preStop, drain, grace, state)
}

func main() {
	rps, latency := 100.0, 0.05
	pods := 2.0
	// Little again: requests in flight on one pod
	inFlight := rps * latency / pods
	fmt.Println("in flight on the dead pod:",
		inFlight, "-> ~2 to 3 errors")
	deadline(5, 20, 30)
	deadline(10, 30, 30)
}
```

```output
in flight on the dead pod: 2.5 -> ~2 to 3 errors
preStop 5 + drain 20 vs grace 30: OK
preStop 10 + drain 30 vs grace 30: SIGKILL mid-flight
```

```notes
18 = "Before fixing, explain the number k6 counted."
```

```python name=in_flight.py
def deadline(pre_stop: int, drain: int, grace: int) -> None:
    ok = pre_stop + drain <= grace
    state = "OK" if ok else "SIGKILL mid-flight"
    print(f"preStop {pre_stop} + drain {drain} "
          f"vs grace {grace}: {state}")


rps, latency_s, pods = 100, 0.05, 2
# Little again: requests in flight on one pod
in_flight = rps * latency_s / pods
print(f"in flight on the dead pod: {in_flight} -> ~2 to 3 errors")
deadline(5, 20, 30)
deadline(10, 30, 30)
```

```output
in flight on the dead pod: 2.5 -> ~2 to 3 errors
preStop 5 + drain 20 vs grace 30: OK
preStop 10 + drain 30 vs grace 30: SIGKILL mid-flight
```

```notes
10 = "Before fixing, explain the number k6 counted."
```

# The two-minute story

- Call it a personal project ("I built this to close a gap"), never production.
- Result: measured numbers with the how, what broke, what changed. Never say a number you did not measure.
- Design stays (outbox, idempotency, probes); lab shortcuts go (1 broker becomes 3 with min.insync.replicas 2).
- ADR with no bad consequence = a decision not thought through.

## ideia.md

```md
# The STAR skeleton of the project
**S**: a small collections system, built to close gaps in what I knew. **STAR** (Situation, Task, Action, Result).
**T**: three properties: no double charge, no lost notification, deploys that do not drop requests.
**A**: one sentence of architecture: two Spring Boot services, Kafka with an outbox and an inbox, on a local Kubernetes.
**R**: "[N] req/s, p99 [X] ms with two pods; killing a pod gave [Y] errors of [Z]; after [change], [new number]."
```

```notes
5 = "The brackets come from your docs/diario.md, not from this example."
```

```go name=ideia.go
// The STAR skeleton of the project
package main

// S: a small collections system, built to close gaps
// in what I knew. STAR (Situation, Task, Action,
// Result).
// T: three properties: no double charge, no lost
// notification, deploys that do not drop requests.
// A: one sentence of architecture: two Go services,
// Kafka with an outbox and an inbox, on a local
// Kubernetes.
// R: "[N] req/s, p99 [X] ms with two pods; killing a
// pod gave [Y] errors of [Z]; after [change],
// [new number]."
```

```notes
12 = "Numbers from your docs/diario.md."
```

```python name=ideia.md
# The STAR skeleton of the project
**S**: a small billing system, built to close gaps. **STAR** (Situation, Task, Action, Result).
**T**: three properties: no double charge, no lost notification, deploys that drop no requests.
**A**: one architecture sentence: two FastAPI services, Kafka with outbox and inbox, on a local Kubernetes.
**R**: "[N] req/s, p99 [X] ms with two pods; killing a pod gave [Y] errors of [Z]; after [change], [new number]."
```

```notes
5 = "The brackets come from your docs/diario.md, not from this example."
```

```panel
kind = "table"
title = "What each letter carries"
header = ["Letter", "Time", "Carries"]
rows = [
  ["Situation", "15 s", "the domain and the gaps"],
  ["Task", "15 s", "the three properties"],
  ["Action", "~60 s", "the design, in short sentences"],
  ["Result", "30 s", "numbers, and what broke"],
]
```

## incidente-entrevista.txt

{{quiz:c5-incident-1}}

## atalhos.md

```md
# Lab shortcut or design?
Each decision goes in an **ADR** (Architecture Decision Record): title with number and verb, context, decision, alternatives, consequences (+ and −).
The outbox ADR 002 has a bad consequence: "at-least-once: every consumer must be idempotent".
```

```panel
kind = "table"
title = "Lab × production"
header = ["Lab", "Production", "Why"]
rows = [
  ["Kafka and Postgres by operator", "managed", "others run upgrades, failover"],
  ["1 broker", "3, RF 3, min.insync.replicas 2, acks=all", "losing one broker loses no data"],
  ["1 Postgres", "replicas, restore-tested backup", "a backup never restored is a hope"],
  ["100% of traces", "tail-based sampling", "keeps slow and failed"],
  ["alert on a threshold", "**SLO** (Service Level Objective) with burn rate", "alerts on what users feel"],
]
```

# Deeper: what the interviewer digs into

- A retry budget caps retries at a fraction of calls (say, at most 10% extra): when almost everything fails, almost nothing is retried.
- With Resilience4j annotations on one method, the Retry sits outside the CircuitBreaker (check the order in your version's docs). With the circuit open, decide what the POST does: 503 with Retry-After, or accept and record later through the outbox.
- The test itself lies if the generator lies: port-forward talks to one pod only, k6 and the cluster on one CPU skew the numbers, and k6 waits 60 s by default, far above your deadline.

## incidente-port-forward.log

{{quiz:c6-incident-1}}

## ideia.md

```md
# What the deep dive adds
**Retry budget**: retries capped as a fraction of calls.
Decorator order decides what the circuit counts: with Retry outside, every attempt counts in the window.
Open circuit, two answers for the POST (table).
k6 defaults to a 60 s timeout, and shares the machine with the cluster: it can distort the result.
```

```panel
kind = "table"
title = "Open circuit: two answers"
header = ["Answer", "Trade-off"]
rows = [
  ["503 + Retry-After", "simple, the client retries"],
  ["accept + outbox", "the client never sees the PSP, but the charge stays pending and needs state"],
]
```
