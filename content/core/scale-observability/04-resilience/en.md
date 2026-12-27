+++
title = "Resilience"
npc = "Odete Disjuntor"
hello = [
  "Careful with that panel, it bites.",
  "Turbine choked? I trip the breaker before the whole plant goes dark.",
]
after = "Tripping in time is not cowardice. It's what keeps the lights on for everyone else."

[techniques.open-circuit-breaker]
name = "Open the circuit breaker"
desc = "Dependency failing above the threshold: the breaker opens, cuts the calls to it and goes to the fallback; later it probes in half-open."

[techniques.retry-in-one-layer]
name = "Retry in one layer only"
desc = "Only one layer retries, a few times, only on transient failure and idempotent operations (a timeout doesn't say whether the charge happened): 3 layers with 3 attempts become 27 calls."

[techniques.bounded-queue]
name = "Bounded queue and 503"
desc = "Excess arrivals at the entrance: the capped queue returns 503 to whatever exceeds capacity, instead of turning into waiting and memory."
+++

# Slow takes down more than down

- Slow is worse than down: stuck threads = arrivals/s × wait, and the pool belongs to every route.
- Defenses in order: timeout, bulkhead, circuit breaker and fallback.
- The timeout comes from the measured p99 and fits within my caller's deadline. The bulkhead is a semaphore: the 11th call is refused on the spot.

## ideia.md

```md
# Slow takes down more than down
- Down fails right away. **Slow** holds the thread and the connection until the wait ends.
- The thread pool belongs to every route. Once it's exhausted, even the catalog, which doesn't use anti-fraud at all, stops: **cascading failure**.
- **Stuck threads = arrivals/s × wait.**
- Defenses, in this order: **timeout**, **bulkhead** (a cap on simultaneous calls per dependency), **circuit breaker**, **fallback** (plan B).
- The timeout value comes from the measured latency, not from a round number.
```

```notes
4 = "10 checkouts/s × 8 s = 80 of Tomcat's 200 threads. With a 1 s timeout, 10."
6 = "Connect, read and the RestClient as a @Bean you saw with Mr. Bento (Harbor). Here the question is how much: read a bit above p99, connect short."
```

```typescript name=ideia.md
# Slow takes down more than down
- Down fails right away. **Slow** keeps the request open, holding memory and connections.
- Node has no thread per request: for stuck threads, read **calls in flight**.
- When the shared pool or the memory runs out, even the catalog stops: **cascading failure**.
- **Calls in flight = arrivals/s × wait.**
- Defenses, in this order: **timeout**, **bulkhead** (a cap on simultaneous calls per dependency), **circuit breaker**, **fallback** (plan B).
- The timeout comes from measured latency.
```

```notes
5 = "10 checkouts/s × 8 s = 80 calls waiting. With a 1 s timeout, 10."
7 = "`fetch` waits minutes by default: pass `signal: AbortSignal.timeout(ms)`, with `ms` a bit above p99."
```

```panel
kind = "bars"
title = "Stuck threads, out of 200"
caption = "10 checkouts/s and anti-fraud answering in 8 s."
unit = "threads"
items = [
  { label = "no timeout", value = 80.0, color = "erro", text = "80" },
  { label = "timeout 1 s", value = 10.0, color = "acento", text = "10" },
  { label = "timeout 1 s + bulkhead 10", value = 10.0, color = "ok", text = "10, at the cap" },
]
```

## Bulkhead.java

```java
import java.util.concurrent.*;

public class Bulkhead {
    static final Semaphore slots = new Semaphore(2);
    static final CountDownLatch stuck =
        new CountDownLatch(1);

    static String antiFraud(int n) throws Exception {
        if (!slots.tryAcquire())
            return n + ": refused, fallback";
        try {
            stuck.await(); // slow anti-fraud
            return n + ": ok";
        } finally {
            slots.release();
        }
    }

    public static void main(String[] a) throws Exception {
        var ex = Executors.newCachedThreadPool();
        var f1 = ex.submit(() -> antiFraud(1));
        var f2 = ex.submit(() -> antiFraud(2));
        while (slots.availablePermits() > 0)
            Thread.sleep(5); // 1 and 2 take the slots
        System.out.println(antiFraud(3));
        System.out.println(antiFraud(4));
        System.out.println("catalog: served");
        stuck.countDown();
        System.out.println(f1.get());
        System.out.println(f2.get());
        ex.shutdown();
    }
}
```

```output
3: refused, fallback
4: refused, fallback
catalog: served
1: ok
2: ok
```

```notes
9 = "tryAcquire() doesn't wait: it's Resilience4j's maxWaitDuration: 0. The 3rd is already refused."
15 = "The release goes in the finally, or an exception leaks the slot forever."
```

```kotlin name=bulkhead.kt
import kotlinx.coroutines.*
import kotlinx.coroutines.sync.Semaphore

val slots = Semaphore(2)
val antiFraudAnswers = CompletableDeferred<Unit>()

suspend fun antiFraud(order: Int): String {
    if (!slots.tryAcquire()) return "$order: refused, fallback"
    try {
        antiFraudAnswers.await() // slow anti-fraud
        return "$order: ok"
    } finally {
        slots.release()
    }
}

fun main() = runBlocking {
    val held = (1..2).map { n ->
        // UNDISPATCHED: runs now, so 1 and 2 hold the slots
        async(start = CoroutineStart.UNDISPATCHED) { antiFraud(n) }
    }
    println(antiFraud(3))
    println(antiFraud(4))
    println("catalog: served")
    antiFraudAnswers.complete(Unit)
    held.awaitAll().forEach(::println)
}
```

```output
3: refused, fallback
4: refused, fallback
catalog: served
1: ok
2: ok
```

```notes
8 = "tryAcquire() does not wait: with no slot it returns false, and the 3rd call is already refused."
13 = "The release goes in the finally, or an exception leaks the slot forever."
```

```python name=bulkhead.py
import threading
from concurrent.futures import ThreadPoolExecutor

slots = threading.BoundedSemaphore(2)
both_inside = threading.Barrier(3)
anti_fraud_answers = threading.Event()


def anti_fraud(order: int) -> str:
    if not slots.acquire(blocking=False):
        return f"{order}: refused, fallback"
    try:
        both_inside.wait()
        anti_fraud_answers.wait()  # slow anti-fraud
        return f"{order}: ok"
    finally:
        slots.release()


with ThreadPoolExecutor() as workers:
    held = [workers.submit(anti_fraud, n) for n in (1, 2)]
    both_inside.wait()  # 1 and 2 hold the slots
    print(anti_fraud(3))
    print(anti_fraud(4))
    print("catalog: served")
    anti_fraud_answers.set()
    for call in held:
        print(call.result())
```

```output
3: refused, fallback
4: refused, fallback
catalog: served
1: ok
2: ok
```

```notes
10 = "blocking=False doesn't wait: with no free slot it returns False right away, and the call is already refused."
17 = "The release goes in the finally, or an exception leaks the slot forever."
```

```go name=bulkhead.go
package main

import (
	"fmt"
	"sync"
)

var (
	slots   = make(chan struct{}, 2)
	inside  sync.WaitGroup
	release = make(chan struct{})
)

func antiFraud(n int) string {
	select {
	case slots <- struct{}{}:
	default:
		return fmt.Sprintf("%d: refused, fallback", n)
	}
	defer func() { <-slots }()
	inside.Done()
	<-release // slow anti-fraud
	return fmt.Sprintf("%d: ok", n)
}

func main() {
	var held sync.WaitGroup
	answers := make([]string, 2)
	inside.Add(2)
	for i := range answers {
		held.Go(func() { answers[i] = antiFraud(i + 1) })
	}
	inside.Wait() // 1 and 2 hold the slots
	fmt.Println(antiFraud(3))
	fmt.Println(antiFraud(4))
	fmt.Println("catalog: served")
	close(release)
	held.Wait()
	for _, answer := range answers {
		fmt.Println(answer)
	}
}
```

```output
3: refused, fallback
4: refused, fallback
catalog: served
1: ok
2: ok
```

```notes
16 = "With both slots taken, `select` takes the `default`: the 3rd call is refused."
20 = "Freed in a `defer`, or an early return leaks the slot."
```

```typescript name=bulkhead.ts
const antiFraudAnswers = Promise.withResolvers<void>();
let free = 2;

async function antiFraud(order: number): Promise<string> {
  if (free === 0) return `${order}: refused, fallback`;
  free--;
  try {
    await antiFraudAnswers.promise; // slow anti-fraud
    return `${order}: ok`;
  } finally {
    free++;
  }
}

const held = [antiFraud(1), antiFraud(2)]; // hold the slots
console.log(await antiFraud(3));
console.log(await antiFraud(4));
console.log("catalog: served");
antiFraudAnswers.resolve();
for (const answer of await Promise.all(held)) console.log(answer);
```

```output
3: refused, fallback
4: refused, fallback
catalog: served
1: ok
2: ok
```

```notes
5 = "With no free slot the call is refused at once. No `await` between this test and taking the slot, so no other call gets in between."
10 = "The release goes in the `finally`, or an exception leaks the slot forever."
```

```panel
kind = "list"
track = "java"
title = "The same in Resilience4j (application.yml)"
items = [
  "`maxConcurrentCalls: 10`: at most 10 calls to anti-fraud at the same time.",
  "`maxWaitDuration: 0`: the 11th is refused on the spot and goes to the fallback.",
]
```

## incidente-timeout.log

{{quiz:c1-incident-1}}

# Tripping the circuit

- The breaker has 3 states: closed counts, open rejects on the spot, half-open probes with a few calls.
- It measures the failure rate over a window and only decides after a minimum number of calls. The defaults suit high traffic: I tune them to the dependency.
- Fallback is a business decision: anti-fraud accepts and reviews later, a PSP debit fails fast.

## ideia.md

```md
# The Plant's breaker
- Like the one at home: it trips on a short circuit, before the wiring burns.
- **Closed** lets calls through and counts. **Open** rejects on the spot and goes to the fallback. **Half-open** lets a few test calls through.
- It doesn't count consecutive failures: it measures the **failure rate** over the last N calls (sliding window) and only decides with a minimum number of calls.
- A **slow** call counts too: it catches the dependency that degrades without throwing errors.
- **Fallback is a business rule**: anti-fraud accepts and reviews later. A PSP (Payment Service Provider) debit has no honest plan B.
```

```notes
4 = "Default: window 100 and minimum 100. On a dependency with 12 calls per minute, that's over 8 min until it decides."
```

```panel
kind = "flow"
title = "The states"
steps = [
  "CLOSED",
  "OPEN",
  "HALF-OPEN",
  "CLOSED or OPEN",
]
```

```panel
kind = "table"
track = "java"
title = "Resilience4j: default × example"
caption = "The defaults assume high traffic."
header = ["Parameter", "Default", "Here"]
rows = [
  ["`slidingWindowSize`", "100", "10"],
  ["`minimumNumberOfCalls`", "100", "10"],
  ["`failureRateThreshold`", "50%", "50%"],
  ["`slowCallDurationThreshold`", "60 s", "800 ms"],
  ["`waitDurationInOpenState`", "60 s", "5 s"],
  ["`permittedNumberOfCallsInHalfOpenState`", "10", "3"],
]
```

## CircuitBreaker.java

```java
import java.util.*;

public class CircuitBreaker {
    enum State { CLOSED, OPEN, HALF_OPEN }
    static State state = State.CLOSED;
    static final Deque<Boolean> window =
        new ArrayDeque<>();
    static final int WINDOW = 4, TESTS = 2;
    static final double RATE = 0.5;
    static final long WAIT = 5_000; // ms open
    static long openedAt = 0;

    static String call(long t, boolean turbineOk) {
        if (state == State.OPEN) {
            if (t - openedAt < WAIT)
                return "fallback, not called";
            state = State.HALF_OPEN; // tests
            window.clear();
        }
        window.addLast(turbineOk);
        int n = state == State.HALF_OPEN
            ? TESTS : WINDOW;
        if (window.size() > n) window.removeFirst();
        if (window.size() == n) {
            long bad = window.stream()
                .filter(ok -> !ok).count();
            if (bad >= RATE * n) {
                state = State.OPEN;
                openedAt = t;
            } else if (state == State.HALF_OPEN) {
                state = State.CLOSED;
            }
            if (state != State.HALF_OPEN)
                window.clear();
        }
        return turbineOk ? "ok" : "failed (timeout)";
    }

    public static void main(String[] args) {
        // ok for the first 2 seconds, drops, back at 11
        for (long t = 0; t <= 16_000; t += 1_000) {
            boolean ok = t < 2_000 || t >= 11_000;
            String r = call(t, ok);
            System.out.printf("t=%2ds %-20s %s%n",
                t / 1000, r, state);
        }
    }
}
```

```output
t= 0s ok                   CLOSED
t= 1s ok                   CLOSED
t= 2s failed (timeout)     CLOSED
t= 3s failed (timeout)     OPEN
t= 4s fallback, not called OPEN
t= 5s fallback, not called OPEN
t= 6s fallback, not called OPEN
t= 7s fallback, not called OPEN
t= 8s failed (timeout)     HALF_OPEN
t= 9s failed (timeout)     OPEN
t=10s fallback, not called OPEN
t=11s fallback, not called OPEN
t=12s fallback, not called OPEN
t=13s fallback, not called OPEN
t=14s ok                   HALF_OPEN
t=15s ok                   CLOSED
t=16s ok                   CLOSED
```

```notes
16 = "In Resilience4j, this is a CallNotPermittedException."
27 = "It's not \"consecutive failures\": 2 of 4 already opens it. That's what happened at the 3rd second."
```

```kotlin name=circuitBreaker.kt
enum class State { CLOSED, OPEN, HALF_OPEN }

class Breaker {
    private val window = ArrayDeque<Boolean>()
    private var openedAt = 0
    var state = State.CLOSED
        private set

    fun call(t: Int, turbineOk: Boolean): String {
        if (state == State.OPEN) {
            if (t - openedAt < WAIT) return "fallback, not called"
            state = State.HALF_OPEN // tests
        }
        window.addLast(turbineOk)
        val testing = state == State.HALF_OPEN
        val size = if (testing) TESTS else WINDOW
        if (window.size == size) {
            if (window.count { !it } >= RATE * size) {
                state = State.OPEN
                openedAt = t
            } else {
                state = State.CLOSED
            }
            window.clear()
        }
        return if (turbineOk) "ok" else "failed (timeout)"
    }

    private companion object {
        const val WINDOW = 4
        const val TESTS = 2
        const val RATE = 0.5
        const val WAIT = 5 // seconds open
    }
}

fun main() {
    val breaker = Breaker()
    // ok for the first 2 seconds, drops, back at 11
    for (t in 0..16) {
        val r = breaker.call(t, t < 2 || t >= 11)
        println("t=%2ds %-20s %s".format(t, r, breaker.state))
    }
}
```

```output
t= 0s ok                   CLOSED
t= 1s ok                   CLOSED
t= 2s failed (timeout)     CLOSED
t= 3s failed (timeout)     OPEN
t= 4s fallback, not called OPEN
t= 5s fallback, not called OPEN
t= 6s fallback, not called OPEN
t= 7s fallback, not called OPEN
t= 8s failed (timeout)     HALF_OPEN
t= 9s failed (timeout)     OPEN
t=10s fallback, not called OPEN
t=11s fallback, not called OPEN
t=12s fallback, not called OPEN
t=13s fallback, not called OPEN
t=14s ok                   HALF_OPEN
t=15s ok                   CLOSED
t=16s ok                   CLOSED
```

```notes
11 = "With the circuit open, the answer goes out without touching the turbine. In Resilience4j, this is a CallNotPermittedException."
18 = "It is not \"consecutive failures\": 2 of 4 already opens. That is what happened at the 3rd second."
```

```python name=circuit_breaker.py
from collections import deque
from enum import StrEnum


class State(StrEnum):
    CLOSED = "CLOSED"
    OPEN = "OPEN"
    HALF_OPEN = "HALF_OPEN"


class Breaker:
    WINDOW, TESTS = 4, 2
    RATE = 0.5
    WAIT = 5  # seconds open

    def __init__(self) -> None:
        self.state = State.CLOSED
        self.window: deque[bool] = deque()
        self.opened_at = 0

    def call(self, t: int, turbine_ok: bool) -> str:
        if self.state is State.OPEN:
            if t - self.opened_at < self.WAIT:
                return "fallback, not called"
            self.state = State.HALF_OPEN  # tests
        self.window.append(turbine_ok)
        testing = self.state is State.HALF_OPEN
        size = self.TESTS if testing else self.WINDOW
        if len(self.window) == size:
            if self.window.count(False) >= self.RATE * size:
                self.state, self.opened_at = State.OPEN, t
            else:
                self.state = State.CLOSED
            self.window.clear()
        return "ok" if turbine_ok else "failed (timeout)"


breaker = Breaker()
# ok for the first 2 seconds, drops, back at 11
for t in range(17):
    result = breaker.call(t, t < 2 or t >= 11)
    print(f"t={t:2}s {result:<20} {breaker.state}")
```

```output
t= 0s ok                   CLOSED
t= 1s ok                   CLOSED
t= 2s failed (timeout)     CLOSED
t= 3s failed (timeout)     OPEN
t= 4s fallback, not called OPEN
t= 5s fallback, not called OPEN
t= 6s fallback, not called OPEN
t= 7s fallback, not called OPEN
t= 8s failed (timeout)     HALF_OPEN
t= 9s failed (timeout)     OPEN
t=10s fallback, not called OPEN
t=11s fallback, not called OPEN
t=12s fallback, not called OPEN
t=13s fallback, not called OPEN
t=14s ok                   HALF_OPEN
t=15s ok                   CLOSED
t=16s ok                   CLOSED
```

```notes
24 = "With the circuit open, the answer comes out without touching the turbine. In Java, Resilience4j raises CallNotPermittedException here."
30 = "It's not \"consecutive failures\": 2 of 4 already opens it. That's what happened at the 3rd second."
```

```go name=circuit_breaker.go
package main

import "fmt"

type State string

const (
	Closed   State = "CLOSED"
	Open     State = "OPEN"
	HalfOpen State = "HALF_OPEN"
)

const (
	windowSize, testCalls = 4, 2
	rate                  = 0.5
	wait                  = 5 // seconds open
)

type Breaker struct {
	state    State
	failures []bool
	openedAt int
}

func (b *Breaker) Call(t int, turbineOK bool) string {
	if b.state == Open {
		if t-b.openedAt < wait {
			return "fallback, not called"
		}
		b.state = HalfOpen // tests
	}
	b.failures = append(b.failures, !turbineOK)
	size := windowSize
	if b.state == HalfOpen {
		size = testCalls
	}
	if len(b.failures) == size {
		bad := 0
		for _, failed := range b.failures {
			if failed {
				bad++
			}
		}
		if float64(bad) >= rate*float64(size) {
			b.state, b.openedAt = Open, t
		} else {
			b.state = Closed
		}
		b.failures = nil
	}
	if turbineOK {
		return "ok"
	}
	return "failed (timeout)"
}

func main() {
	breaker := &Breaker{state: Closed}
	// ok for the first 2 seconds, drops, back at 11
	for t := range 17 {
		result := breaker.Call(t, t < 2 || t >= 11)
		fmt.Printf("t=%2ds %-20s %s\n", t, result, breaker.state)
	}
}
```

```output
t= 0s ok                   CLOSED
t= 1s ok                   CLOSED
t= 2s failed (timeout)     CLOSED
t= 3s failed (timeout)     OPEN
t= 4s fallback, not called OPEN
t= 5s fallback, not called OPEN
t= 6s fallback, not called OPEN
t= 7s fallback, not called OPEN
t= 8s failed (timeout)     HALF_OPEN
t= 9s failed (timeout)     OPEN
t=10s fallback, not called OPEN
t=11s fallback, not called OPEN
t=12s fallback, not called OPEN
t=13s fallback, not called OPEN
t=14s ok                   HALF_OPEN
t=15s ok                   CLOSED
t=16s ok                   CLOSED
```

```notes
28 = "The turbine is not even called: the caller gets the fallback at once. In Resilience4j, this is a `CallNotPermittedException`."
44 = "It's not \"consecutive failures\": 2 of 4 already opens it. That's what happened at the 3rd second."
```

```typescript name=circuit-breaker.ts
type State = "CLOSED" | "OPEN" | "HALF_OPEN";

const WINDOW = 4;
const TESTS = 2;
const RATE = 0.5;
const WAIT = 5; // seconds open

class Breaker {
  state: State = "CLOSED";
  private recent: boolean[] = [];
  private openedAt = 0;

  call(t: number, turbineOk: boolean): string {
    if (this.state === "OPEN") {
      if (t - this.openedAt < WAIT) return "fallback, not called";
      this.state = "HALF_OPEN"; // tests
    }
    this.recent.push(turbineOk);
    const size = this.state === "HALF_OPEN" ? TESTS : WINDOW;
    if (this.recent.length === size) {
      const bad = this.recent.filter((ok) => !ok).length;
      if (bad >= RATE * size) {
        this.state = "OPEN";
        this.openedAt = t;
      } else {
        this.state = "CLOSED";
      }
      this.recent = [];
    }
    return turbineOk ? "ok" : "failed (timeout)";
  }
}

const breaker = new Breaker();
// ok for the first 2 seconds, drops, back at 11
for (let t = 0; t <= 16; t++) {
  const result = breaker.call(t, t < 2 || t >= 11);
  const second = String(t).padStart(2);
  console.log(`t=${second}s ${result.padEnd(20)} ${breaker.state}`);
}
```

```output
t= 0s ok                   CLOSED
t= 1s ok                   CLOSED
t= 2s failed (timeout)     CLOSED
t= 3s failed (timeout)     OPEN
t= 4s fallback, not called OPEN
t= 5s fallback, not called OPEN
t= 6s fallback, not called OPEN
t= 7s fallback, not called OPEN
t= 8s failed (timeout)     HALF_OPEN
t= 9s failed (timeout)     OPEN
t=10s fallback, not called OPEN
t=11s fallback, not called OPEN
t=12s fallback, not called OPEN
t=13s fallback, not called OPEN
t=14s ok                   HALF_OPEN
t=15s ok                   CLOSED
t=16s ok                   CLOSED
```

```notes
15 = "The turbine is not even called: the caller gets the fallback at once. In Resilience4j, this is a `CallNotPermittedException`."
22 = "It's not \"consecutive failures\": 2 of 4 already opens it. That's what happened at the 3rd second."
```

## incidente-breaker.log

{{quiz:c2-incident-1}}

# Retrying without drowning

- A timeout is an ambiguous failure: retry only on an idempotent operation, or with an idempotency key.
- Only on transient, fast failures, in one layer and with few attempts. Against slowness, retry makes it worse.
- Growing, randomized waits (backoff with jitter) spread out the waves. In Resilience4j, Retry sits outside the CircuitBreaker.

## ideia.md

```md
# Retry without drowning
- A timeout is an **ambiguous failure**: it doesn't say whether the other side charged. Repeat only what is **idempotent** (repeating gives the same result) or carries an idempotency key.
- Only on transient, fast failures. Not on a 400. Against slowness, it holds the thread 3 times longer and triples the load on whoever is already struggling.
- **One layer only**: app, gateway and service with 3 attempts each become 27 calls.
- **Exponential backoff with jitter** (growing, randomized waits) takes clients out of the waves. Plus a budget: at most 10% of calls are extra attempts.
```

```notes
5 = "You practiced the full jitter formula in the Citadel. Here is where it lives in the config."
```

```typescript name=ideia.md
# Retry without drowning
- A timeout is an **ambiguous failure**: it doesn't say whether the other side charged. Repeat only what is **idempotent** (repeating gives the same result) or carries an idempotency key.
- Only on transient, fast failures. Not on a 400. Against slowness, it keeps the request open 3 times longer and triples the load on whoever is already struggling.
- **One layer only**: app, gateway and service with 3 attempts each become 27 calls.
- **Exponential backoff with jitter** (growing, randomized waits) takes clients out of the waves. Plus a budget: at most 10% of calls are extra attempts.
```

```notes
5 = "`fetch` doesn't retry by itself: the loop and the wait are your code, or a library's."
```

```panel
kind = "table"
track = "java"
title = "The retry block of application.yml"
caption = "Aspect order: Retry outside, CircuitBreaker inside."
header = ["Key", "Value", "What it does"]
rows = [
  ["`maxAttempts`", "3", "in total, counting the 1st"],
  ["`waitDuration`", "200ms", "base wait"],
  ["`enableExponentialBackoff`", "true", "200, 300, 450 ms... (default multiplier 1.5)"],
  ["`enableRandomizedWait`", "true", "partial jitter: ±50%"],
  ["`ignoreExceptions`", "`CallNotPermittedException`", "an open circuit doesn't improve by trying"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## incidente-volta.log

{{quiz:c3-incident-1}}

# More work than it can handle

- When more arrives than leaves, the excess goes somewhere: an unbounded queue turns into memory and latency.
- A bounded queue refuses on the spot (503 or 429): load shedding. Backpressure makes the producer slow down.
- In Java, Executors.newFixedThreadPool uses an unbounded queue. With its ThreadPoolExecutor I choose the queue and the rejection policy.

## ideia.md

```md
# Bakery tickets
- More arrives than is processed: the excess goes somewhere.
- **Unbounded** queue: it turns into memory and latency. Everyone gets a timeout, even whoever arrived first.
- **Bounded** queue: it refuses the excess on the spot (503, or 429 per client). That's **load shedding**.
- **Backpressure**: the consumer makes the producer slow down, and the excess waits in a place built for it.
- Whatever isn't urgent leaves the peak (**load shifting**): reports and email in the small hours.
```

```notes
5 = "Rate limiting is the server refusing. Backpressure is the consumer braking the producer."
```

```panel
kind = "table"
title = "At 20 s of peak"
caption = "150/s arriving, 100/s leaving. The 50/s difference goes somewhere."
header = ["Mode", "In queue", "Wait", "Refused"]
rows = [
  ["unbounded", "1000", "10.0 s", "0"],
  ["bounded", "190", "1.9 s", "810"],
  ["backpressure", "190", "1.9 s", "0 (810 wait at the producer)"],
]
```

## Tickets.java

```java
import java.util.concurrent.*;

public class Tickets {
    static final CountDownLatch release =
        new CountDownLatch(1);

    static void task(int n, boolean waits) {
        try {
            if (waits) release.await();
        } catch (InterruptedException e) { }
        System.out.println("task " + n + " ran on "
            + Thread.currentThread().getName());
    }

    public static void main(String[] a) throws Exception {
        var queue = new ArrayBlockingQueue<Integer>(3);
        for (int i = 1; i <= 5; i++)
            System.out.println("request " + i + ": "
                + (queue.offer(i) ? "accepted"
                                  : "refused, 503"));

        var pool = new ThreadPoolExecutor(1, 1, 0,
            TimeUnit.SECONDS, new ArrayBlockingQueue<>(1),
            new ThreadPoolExecutor.CallerRunsPolicy());
        for (int i = 1; i <= 3; i++) {
            int n = i;
            pool.execute(() -> task(n, n == 1));
        }
        release.countDown();
        pool.shutdown();
        pool.awaitTermination(2, TimeUnit.SECONDS);
    }
}
```

```output
request 1: accepted
request 2: accepted
request 3: accepted
request 4: refused, 503
request 5: refused, 503
task 3 ran on main
task 1 ran on pool-1-thread-1
task 2 ran on pool-1-thread-1
```

```notes
19 = "offer() returns false right away, without waiting: that's the shedding."
22 = "Executors.newFixedThreadPool puts in an unsized LinkedBlockingQueue, which never fills. Here you choose the queue and the rejection policy."
24 = "The sender runs the task: backpressure without losing a task."
```

```kotlin name=tickets.kt
import java.util.concurrent.*

val release = CountDownLatch(1)

fun task(n: Int, waits: Boolean = false) {
    if (waits) release.await()
    println("task $n ran on ${Thread.currentThread().name}")
}

fun main() {
    val backlog = ArrayBlockingQueue<Int>(3)
    for (request in 1..5) {
        val accepted = backlog.offer(request)
        val reply = if (accepted) "accepted" else "refused, 503"
        println("request $request: $reply")
    }

    val pool = ThreadPoolExecutor(
        1, 1, 0, TimeUnit.SECONDS,
        ArrayBlockingQueue(1),
        ThreadPoolExecutor.CallerRunsPolicy(),
    )
    for (n in 1..3) {
        pool.execute { task(n, waits = n == 1) }
    }
    release.countDown()
    pool.shutdown()
    pool.awaitTermination(2, TimeUnit.SECONDS)
}
```

```output
request 1: accepted
request 2: accepted
request 3: accepted
request 4: refused, 503
request 5: refused, 503
task 3 ran on main
task 1 ran on pool-1-thread-1
task 2 ran on pool-1-thread-1
```

```notes
13 = "offer() returns false at once, without waiting: that is shedding."
20 = "Executors.newFixedThreadPool puts in a LinkedBlockingQueue with no size, which never fills. Here you choose the queue and the rejection policy."
21 = "The submitter runs the task: backpressure without losing a task."
```

```python name=tickets.py
import queue
import threading
from concurrent.futures import ThreadPoolExecutor

backlog: queue.Queue[int] = queue.Queue(maxsize=3)
for request in range(1, 6):
    try:
        backlog.put_nowait(request)
        print(f"request {request}: accepted")
    except queue.Full:
        print(f"request {request}: refused, 503")

release = threading.Event()
places = threading.BoundedSemaphore(2)  # 1 running + 1 waiting


def task(n: int, waits: bool = False) -> None:
    if waits:
        release.wait()
    name = threading.current_thread().name
    print(f"task {n} ran on {name}")


with ThreadPoolExecutor(1, thread_name_prefix="pool") as pool:

    def submit(n: int, waits: bool = False) -> None:
        if not places.acquire(blocking=False):
            task(n, waits)  # no place left: the caller runs it
            return
        future = pool.submit(task, n, waits)
        future.add_done_callback(lambda _: places.release())

    submit(1, waits=True)
    submit(2)
    submit(3)
    release.set()
```

```output
request 1: accepted
request 2: accepted
request 3: accepted
request 4: refused, 503
request 5: refused, 503
task 3 ran on MainThread
task 1 ran on pool_0
task 2 ran on pool_0
```

```notes
8 = "put_nowait() doesn't wait: with the queue full it raises queue.Full right away (asyncio.Queue raises asyncio.QueueFull). That's the shedding."
14 = "The ThreadPoolExecutor constructor takes no queue limit and no rejection policy: here the semaphore is the bound."
28 = "The sender runs the task: backpressure without losing a task."
```

```go name=tickets.go
package main

import (
	"fmt"
	"sync"
)

func main() {
	backlog := make(chan int, 3)
	for request := 1; request <= 5; request++ {
		select {
		case backlog <- request:
			fmt.Printf("request %d: accepted\n", request)
		default:
			fmt.Printf("request %d: refused, 503\n", request)
		}
	}

	busy, release := make(chan struct{}), make(chan struct{})
	tasks := make(chan int, 1) // 1 waiting
	var worker sync.WaitGroup
	worker.Go(func() {
		for n := range tasks {
			if n == 1 {
				close(busy)
				<-release
			}
			fmt.Printf("task %d ran in the worker\n", n)
		}
	})
	submit := func(n int) {
		select {
		case tasks <- n:
		default: // no room: the caller runs it
			fmt.Printf("task %d ran in the caller\n", n)
		}
	}
	submit(1)
	<-busy // the worker took task 1
	submit(2)
	submit(3)
	close(release)
	close(tasks)
	worker.Wait()
}
```

```output
request 1: accepted
request 2: accepted
request 3: accepted
request 4: refused, 503
request 5: refused, 503
task 3 ran in the caller
task 1 ran in the worker
task 2 ran in the worker
```

```notes
15 = "With the buffer full the send would block, so `select` takes the `default`: the request is refused right away. That's shedding."
20 = "A channel has a fixed capacity: it never grows, so you choose the size and what happens when it is full."
35 = "The sender runs the task: backpressure without losing a task."
```

```typescript name=tickets.ts
const backlog: number[] = [];
for (let request = 1; request <= 5; request++) {
  if (backlog.length < 3) {
    backlog.push(request);
    console.log(`request ${request}: accepted`);
  } else {
    console.log(`request ${request}: refused, 503`);
  }
}

const release = Promise.withResolvers<void>();
let worker: Promise<void> = Promise.resolve(); // one task at a time
let places = 2; // 1 running + 1 waiting

async function task(n: number, where: string): Promise<void> {
  if (n === 1) await release.promise;
  console.log(`task ${n} ran in the ${where}`);
}

async function submit(n: number): Promise<void> {
  if (places === 0) return task(n, "caller"); // no place left
  places--;
  worker = worker
    .then(() => task(n, "worker"))
    .then(() => void places++);
}

await submit(1);
await submit(2);
await submit(3);
release.resolve();
await worker;
```

```output
request 1: accepted
request 2: accepted
request 3: accepted
request 4: refused, 503
request 5: refused, 503
task 3 ran in the caller
task 1 ran in the worker
task 2 ran in the worker
```

```notes
3 = "An array has no limit: without this test, `push` never refuses. Refusing at once is shedding."
21 = "No place left: the producer does the task itself and only goes on when it ends. Backpressure without losing a task."
```

## incidente-fila.log

{{quiz:c4-incident-1}}

# Overload that feeds itself

- Metastable failure: the trigger is gone and the system stays down, because its own reaction keeps the load up.
- Self-inflicted load: thundering herd, cache stampede, retries, blocked threads, a big tier calling a small one, unbounded result sets.
- Fail fast before spending work, and put a governor on automation that can destroy.

## idea.md

```md
# The trigger left, the jam stayed
A blocked avenue reopens, but every driver honks and turns around at once: still jammed.
- **Sustaining loop**: timeouts cause retries, retries cause more timeouts, and finished work is thrown away.
- **Thundering herd**: everyone wakes at the same instant (reconnect, midnight job). Spread them out.
- **Unbalanced capacities**: 300 threads in front of 20 behind.
- **Governor**: a speed limit on automation, so a bug cannot remove half the fleet in a minute.
- Getting out usually means **cutting load** below normal until the backlog clears.
```

```panel
kind = "table"
title = "Useful answers per second"
header = ["Retries", "Second 3", "Second 12"]
rows = [
  ["5", "0", "0: never recovers"],
  ["0", "0", "80: recovered"],
]
```

## Metastable.java

```java
import java.util.*;

public class Metastable {
    static void run(int maxRetries) {
        // one {bornAt, attempt} per request waiting
        var queue = new ArrayDeque<int[]>();
        var report = new StringBuilder();
        for (int s = 1; s <= 12; s++) {
            int capacity = s == 3 ? 0 : 100; // a blip
            for (int i = 0; i < 80; i++)
                queue.add(new int[] {s, 0});
            int useful = 0;
            var retries = new ArrayList<int[]>();
            while (capacity-- > 0 && !queue.isEmpty()) {
                int[] r = queue.poll();
                if (s - r[0] < 1) useful++;
                else if (r[1] < maxRetries) // gave up
                    retries.add(new int[] {s, r[1] + 1});
            }
            queue.addAll(retries);
            report.append(useful).append(' ');
        }
        System.out.println("retries " + maxRetries
            + ": " + report.toString().trim());
    }

    public static void main(String[] args) {
        run(5);
        run(0);
    }
}
```

```output
retries 5: 80 80 0 20 0 0 0 0 0 0 0 0
retries 0: 80 80 0 20 40 60 80 80 80 80 80 80
```

```notes
9 = "A blip: during second 3 nothing is served."
16 = "An answer for a request older than this second is wasted: the caller left."
```

```kotlin name=metastable.kt
data class Request(val sent: Int, val attempt: Int)

fun run(maxRetries: Int) {
    val waiting = ArrayDeque<Request>()
    val useful = mutableListOf<Int>()
    for (second in 1..12) {
        repeat(80) { waiting.add(Request(second, 0)) }
        val capacity = if (second == 3) 0 else 100 // a blip
        val served = List(minOf(capacity, waiting.size)) {
            waiting.removeFirst()
        }
        useful += served.count { it.sent == second }
        served
            // gave up and tries again
            .filter { it.sent < second }
            .filter { it.attempt < maxRetries }
            .forEach { waiting.add(Request(second, it.attempt + 1)) }
    }
    println("retries $maxRetries: ${useful.joinToString(" ")}")
}

fun main() {
    run(5)
    run(0)
}
```

```output
retries 5: 80 80 0 20 0 0 0 0 0 0 0 0
retries 0: 80 80 0 20 40 60 80 80 80 80 80 80
```

```notes
8 = "A blip: in second 3 nothing is served."
15 = "A reply to a request from an earlier second is waste: the client is already gone."
```

```python name=metastable.py
from collections import deque


def run(max_retries: int) -> None:
    # (second it was sent, attempt) for each request waiting
    waiting: deque[tuple[int, int]] = deque()
    useful = []
    for second in range(1, 13):
        waiting.extend((second, 0) for _ in range(80))
        capacity = 0 if second == 3 else 100  # a blip
        served = [waiting.popleft()
                  for _ in range(min(capacity, len(waiting)))]
        useful.append(sum(sent == second for sent, _ in served))
        waiting.extend(
            (second, attempt + 1)  # gave up and tries again
            for sent, attempt in served
            if sent < second and attempt < max_retries)
    print(f"retries {max_retries}:", *useful)


run(5)
run(0)
```

```output
retries 5: 80 80 0 20 0 0 0 0 0 0 0 0
retries 0: 80 80 0 20 40 60 80 80 80 80 80 80
```

```notes
10 = "A blip: during second 3 nothing is served."
13 = "An answer for a request older than this second is wasted: the caller left."
```

```go name=metastable.go
package main

import "fmt"

type request struct{ sent, attempt int }

func run(maxRetries int) {
	var waiting []request
	fmt.Printf("retries %d:", maxRetries)
	for second := 1; second <= 12; second++ {
		for range 80 {
			waiting = append(waiting, request{sent: second})
		}
		capacity := 100
		if second == 3 {
			capacity = 0 // a blip
		}
		n := min(capacity, len(waiting))
		served := waiting[:n]
		waiting = waiting[n:]
		useful := 0
		for _, r := range served {
			switch {
			case r.sent == second:
				useful++
			case r.attempt < maxRetries: // gave up, tries again
				waiting = append(waiting,
					request{second, r.attempt + 1})
			}
		}
		fmt.Printf(" %d", useful)
	}
	fmt.Println()
}

func main() {
	run(5)
	run(0)
}
```

```output
retries 5: 80 80 0 20 0 0 0 0 0 0 0 0
retries 0: 80 80 0 20 40 60 80 80 80 80 80 80
```

```notes
16 = "A blip: during second 3 nothing is served."
24 = "An answer for a request older than this second is wasted: the caller left (in Go, its `context.WithTimeout` expired)."
```

```typescript name=metastable.ts
type Waiting = { sent: number; attempt: number };

function run(maxRetries: number): void {
  const waiting: Waiting[] = [];
  const useful: number[] = [];
  for (let second = 1; second <= 12; second++) {
    for (let i = 0; i < 80; i++) {
      waiting.push({ sent: second, attempt: 0 });
    }
    const capacity = second === 3 ? 0 : 100; // a blip
    const served = waiting.splice(0, capacity);
    useful.push(served.filter((r) => r.sent === second).length);
    for (const { sent, attempt } of served) {
      if (sent < second && attempt < maxRetries) { // gave up
        waiting.push({ sent: second, attempt: attempt + 1 });
      }
    }
  }
  console.log(`retries ${maxRetries}: ${useful.join(" ")}`);
}

run(5);
run(0);
```

```output
retries 5: 80 80 0 20 0 0 0 0 0 0 0 0
retries 0: 80 80 0 20 40 60 80 80 80 80 80 80
```

```notes
10 = "A blip: during second 3 nothing is served."
14 = "An answer for a request older than this second is wasted: the caller left."
```

# Going deeper: what the interviewer digs into

- Virtual threads remove the 200-thread ceiling, not the problem: the limit moves to Hikari, memory and the dependency. I use SemaphoreBulkhead.
- The deadline is propagated: each hop passes on what remains and uses the smaller of its own timeout and the remainder.
- Readiness doesn't check a shared dependency. An adaptive limit (AIMD) follows latency, and priority shedding protects the checkout.

## incidente-virtual.log

{{quiz:c5-incident-1}}

## cadeia.md

```md
# Deadline, probe and limit
- **Propagated deadline**: A has 2 s and spent 300 ms, so B receives 1.7 s. B spends 1 s, and C receives 0.7 s.
- In HTTP it's a header you propagate. An overloaded server answers 503 with **Retry-After**.
- **Readiness** doesn't check a dependency that every pod shares: the database goes down, the Service is left with no endpoints, and the caller never sees the fallback.
- A fixed rate limit is wrong when capacity changes. The **adaptive** limit follows latency: **AIMD** (Additive Increase, Multiplicative Decrease).
- Priority shedding: cut prefetch and batch first, and the checkout carries on.
```

```notes
4 = "You saw the liveness trap with the full /actuator/health in the Shipyard."
5 = "It's the TCP congestion control rule."
```

```typescript name=cadeia.md
# Deadline, probe and limit
- **Propagated deadline**: A has 2 s and spent 300 ms, so B receives 1.7 s. B spends 1 s, and C receives 0.7 s.
- In HTTP it's a header you propagate. An overloaded server answers 503 with **Retry-After**.
- **Readiness** doesn't check a dependency that every pod shares: the database goes down, the Service is left with no endpoints, and the caller never sees the fallback.
- A fixed rate limit is wrong when capacity changes. The **adaptive** limit follows latency: **AIMD** (Additive Increase, Multiplicative Decrease).
- In Node a waiting call holds no thread: what ends first is the DB pool, the memory or what the dependency accepts.
- Priority shedding: cut prefetch and batch first, and the checkout carries on.
```

```notes
5 = "It's the TCP congestion control rule."
```

```panel
kind = "table"
title = "The three Kubernetes probes"
header = ["Probe", "Question", "If it fails"]
rows = [
  ["liveness", "will a restart fix it?", "the kubelet restarts the pod"],
  ["readiness", "can it receive traffic?", "leaves the endpoints, no restart"],
  ["startupProbe", "has it finished starting?", "liveness and readiness wait"],
]
```
