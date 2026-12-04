+++
title = "WebFlux and Reactor"
npc = "Beekeeper Zenaide Favo"
hello = [
  "Four bees tend a thousand flowers. None of them sits still waiting for the nectar to drip.",
  "If a bee falls asleep on a flower, all of her flowers wilt. Let's see why.",
]
after = "The hive is buzzing again. Remember: on the loop, nobody sits and waits."

[techniques.from-callable-defers]
name = "Mono.just runs now; fromCallable defers"
desc = "Mono.just(x()) calls x() at assembly, on the thread that assembled it, and no subscribeOn takes it back; Mono.fromCallable(() -> x()) only calls it on subscription."

[techniques.bounded-flat-map]
name = "flatMap with a cap"
desc = "flatMap fires up to 256 calls at the same time; pass the concurrency, as in flatMap(f, 8)."

[techniques.empty-becomes-error]
name = "switchIfEmpty in the zip"
desc = "A source that may be missing gets switchIfEmpty(Mono.error(...)); otherwise the zip completes empty and responds 200 with no body."
+++

# The recipe only runs on subscription

- Assembling does not execute; subscribing executes, and each subscription executes everything again.
- Mono.just(callApi()) makes the call at assembly; Mono.fromCallable defers it until subscription.
- The retry subscribes again, so it only repeats what is inside the recipe.

## ideia.md

```md
# The recipe only runs on subscription
- **Mono** emits 0 or 1 value; **Flux**, from 0 to many.
- Chaining operators only **assembles the recipe**. Nothing runs until `subscribe`.
- In WebFlux, the framework subscribes, when it writes the response.
- **Each subscription runs the recipe again.** That is how retry works: it subscribes once more.
- `Mono.just(api())` calls `api()` right away: the argument runs before the Mono exists.
- `Mono.fromCallable(...)` and `Mono.defer(...)` defer the call until subscription.
```

```notes
2 = "Both are a `Publisher`: the `Subscriber` asks for items with `request(n)`. That is backpressure, the consumer saying how much it can handle."
```

```panel
kind = "flow"
title = "Assemble, subscribe, receive"
caption = "Like a magazine subscription: the publisher only prints when someone subscribes, and each subscriber gets their own copy."
steps = [
  "Assembles: `fromCallable(api).map(...)`",
  "subscribe",
  "data",
]
```

## Recipe.java

```java
import reactor.core.publisher.Mono;
import reactor.core.scheduler.*;

public class Recipe {
    static int calls = 0;

    static String api() {
        var t = Thread.currentThread().getName();
        System.out.println("  api() #" + ++calls
            + " on " + t.split("-")[0]);
        return "balance 42";
    }

    public static void main(String[] args) {
        System.out.println("assembling with just:");
        var early = Mono.just(api());
        System.out.println("assembling fromCallable:");
        var deferred = Mono.fromCallable(Recipe::api)
            .subscribeOn(Schedulers.boundedElastic());
        System.out.println("subscribing 2 times each:");
        early.block();
        early.block();
        deferred.block();
        deferred.block();
    }
}
```

```output
assembling with just:
  api() #1 on main
assembling fromCallable:
subscribing 2 times each:
  api() #2 on boundedElastic
  api() #3 on boundedElastic
```

```notes
16 = "`api()` runs here, on `main`, before the Mono exists: it is #1 in the output, still at assembly."
18 = "`fromCallable` only stores the recipe. Nothing runs yet."
19 = "`subscribeOn` sends the subscription to `boundedElastic`, Reactor's pool for blocking code."
22 = "The value was already computed: subscribing again does not call `api()`."
24 = "It subscribed again, so everything ran again: #3. That is how retry repeats."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Nobody sits and waits on the event loop

- A few event loop threads serve every connection; each connection is tied to one loop.
- Blocking on the loop stalls the neighboring connections, with no error at all, only latency.
- If you cannot switch to a reactive driver: Mono.fromCallable(...).subscribeOn(Schedulers.boundedElastic()).

## ideia.md

```md
# Whoever waits on the loop stalls the neighbors
- Reactor Netty serves the connections with a few **event loop** threads: `max(cores, 4)`.
- Each connection is tied to one loop, and the loop does one task at a time.
- Blocking on the loop (JDBC (Java Database Connectivity), `RestTemplate`, `Thread.sleep`) stalls all of its connections.
- Reactor refuses `.block()` with `IllegalStateException`. JDBC slips through silently.
- Fix: `fromCallable` + `subscribeOn(boundedElastic)`.
```

```notes
2 = "In a thread dump, the loops show up as `reactor-http-epoll-N` on Linux, or `reactor-http-nio-N` on macOS and Windows."
5 = "Failing loudly is the best case. The danger is the blocking nobody detects: only the latency goes up."
```

```panel
kind = "bars"
title = "Latency of loop-0 requests (1 s blocking)"
caption = "Two waiters, thirty tables: if one stops in the kitchen, only his tables wait. A 1 s request on loop-0 holds up its neighbors (#2 and #4); the ones on loop-1 do not even notice."
unit = "ms"
items = [
  { label = "Nothing blocks", value = 100.0, color = "ok", text = "100 ms" },
  { label = "Only the slow one blocks, on the loop", value = 1110.0, color = "erro", text = "1,110 ms" },
  { label = "Blocking on boundedElastic", value = 130.0, color = "acento", text = "130 ms" },
  { label = "Virtual threads, no loop", value = 120.0, color = "tipo", text = "120 ms" },
]
```

## Loops.java

```java
import java.util.concurrent.*;

public class Loops {
    static long t0;
    static CountDownLatch done;
    static long[] lat = new long[6];

    static void ready(int id) {
        long ms = (System.nanoTime() - t0) / 1_000_000;
        lat[id] = Math.round(ms / 100.0) * 100;
        done.countDown();
    }

    static void slow() {
        try { Thread.sleep(1000); }
        catch (Exception e) { }
        ready(0);
    }

    static void run(boolean outside) throws Exception {
        var loop = new ExecutorService[] {
            Executors.newSingleThreadExecutor(),
            Executors.newSingleThreadExecutor() };
        var pool = Executors.newCachedThreadPool();
        done = new CountDownLatch(6);
        t0 = System.nanoTime();
        for (int i = 0; i < 6; i++) {
            int id = i;
            loop[id % 2].execute(() -> {
                if (id > 0) ready(id);
                else if (outside) pool.execute(Loops::slow);
                else slow();
            });
        }
        done.await();
        for (var l : loop) l.shutdown();
        pool.shutdown();
        var name = outside ? "on another pool" : "on the loop";
        System.out.println("blocking " + name + ":");
        for (int l = 0; l < 2; l++) {
            var s = "  loop-" + l + ":";
            for (int i = l; i < 6; i += 2)
                s += " #" + i + "=" + lat[i];
            System.out.println(s);
        }
    }

    public static void main(String[] a)
            throws Exception {
        run(false);
        run(true);
    }
}
```

```output
blocking on the loop:
  loop-0: #0=1000 #2=1000 #4=1000
  loop-1: #1=0 #3=0 #5=0
blocking on another pool:
  loop-0: #0=1000 #2=0 #4=0
  loop-1: #1=0 #3=0 #5=0
```

```notes
21 = "Two real loops: each `newSingleThreadExecutor` does one task at a time, like Netty. Request #0 calls something slow (1 s)."
31 = "The blocking goes to another pool, as `subscribeOn(boundedElastic)` does: loop-0 stays free."
32 = "#0 sleeps inside loop-0: #2 and #4 wait behind it. The ones on loop-1 go straight through."
```

## incidente-jdbc.log

{{quiz:c2-incident-1}}

## armadilha.java

{{quiz:c2-trap-1}}

# flatMap is concurrency; zip vanishes on empty

- flatMap subscribes to one inner Publisher per item, up to 256 at once; against a neighboring service, I set the cap: flatMap(f, 8).
- concatMap does one at a time and adds up the time; flatMapSequential is concurrent and delivers in order.
- Mono.zip completes empty if one source completes empty, and WebFlux responds 200 with no body: switchIfEmpty(Mono.error(...)).

## ideia.md

```md
# flatMap is a point of concurrency
- `map` transforms on the spot. `flatMap` subscribes to one inner Publisher per item: it runs up to **256** at once and delivers in arrival order.
- Against a neighboring service, set the cap: `flatMap(f, 8)`.
- `concatMap` does one at a time, in order: the time becomes the sum.
- `Mono.zip` completes **empty** if one source completes empty. No error, just no body.
```

```notes
5 = "A reactive repository that finds no record returns `Mono.empty()`, not an error. An empty Mono in the controller becomes 200 with no body."
```

```panel
kind = "table"
title = "Everyday operators"
header = ["Operator", "What it does", "Watch out"]
rows = [
  ["`map`", "transforms synchronously", "must not block"],
  ["`flatMap`", "one inner Publisher per item", "up to 256 together; arrival order"],
  ["`concatMap`", "one inner at a time", "order kept; time is the sum"],
  ["`flatMapSequential`", "concurrent, delivers in order", "set the cap too"],
  ["`Mono.zip`", "waits for several and combines", "one empty empties everything"],
  ["`onErrorResume`", "swaps the error for another Publisher", "Throwable with no filter hides bugs"],
]
```

## FlatVsConcat.java

```java
import java.time.Duration;
import java.util.List;
import reactor.core.publisher.*;

public class FlatVsConcat {
    static Mono<Integer> store(int ms) {
        return Mono.delay(Duration.ofMillis(ms))
            .thenReturn(ms);
    }

    static void measure(String name, Flux<Integer> f) {
        long t0 = System.nanoTime();
        List<Integer> r = f.collectList().block();
        long ms = (System.nanoTime() - t0) / 1_000_000;
        System.out.println(name + r + " in ~"
            + Math.round(ms / 100.0) * 100 + " ms");
    }

    public static void main(String[] args) {
        store(1).block(); // warms up Reactor
        var stores = Flux.just(300, 100, 200);
        measure("flatMap:   ",
            stores.flatMap(FlatVsConcat::store));
        measure("concatMap: ",
            stores.concatMap(FlatVsConcat::store));
        var zip = Mono.zip(Mono.just(1),
            Mono.<Integer>empty(), Integer::sum);
        System.out.println("zip with empty: "
            + zip.blockOptional());
    }
}
```

```output
flatMap:   [100, 200, 300] in ~300 ms
concatMap: [300, 100, 200] in ~600 ms
zip with empty: Optional.empty
```

```notes
22 = "Subscribes to all three at once: it ends with the slowest (300 ms) and delivers in arrival order."
24 = "One at a time: 300 + 100 + 200 = 600 ms, in the original order."
26 = "One empty source: the zip completes empty, with no error and no value."
```

## incidente-vazio.log

{{quiz:c3-incident-1}}

# No ThreadLocal, and when WebFlux pays off

- ThreadLocal does not cross a thread switch; the Reactor Context travels with the subscription.
- For a sign-up with a relational database, the default choice is MVC (Model-View-Controller) with virtual threads.
- WebFlux pays off for streaming with backpressure, long connections and a gateway that only forwards traffic.

## ideia.md

```md
# The context travels with the subscription
- In a traditional server, the user, the transaction and the MDC (Mapped Diagnostic Context) live in a `ThreadLocal`: the request stays on one thread.
- A reactive chain switches threads, and the `ThreadLocal` vanishes or belongs to another request.
- The **Reactor Context** is an immutable map that travels with the subscription: `contextWrite` writes, `Mono.deferContextual` reads.
- Reactive Spring Security and reactive transactions already use it. For the MDC: `spring.reactor.context-propagation=auto`, measuring the cost.
```

```notes
4 = "The Context flows from the bottom up. That is why the position of `contextWrite` matters (see the extra)."
```

```panel
kind = "text"
lines = [
  "Like the tag on a suitcase: it travels with it on every plane.",
]
```

## NoThreadLocal.java

```java
import reactor.core.publisher.Mono;
import reactor.core.scheduler.Schedulers;
import reactor.util.context.Context;

public class NoThreadLocal {
    static ThreadLocal<String> TL = new ThreadLocal<>();

    public static void main(String[] args) {
        TL.set("store-7"); // only on the main thread
        String r = Mono.deferContextual(ctx ->
            Mono.just("Context: " + ctx.get("tenant")))
            .publishOn(Schedulers.parallel())
            .map(s -> s + " | ThreadLocal: " + TL.get())
            .contextWrite(Context.of("tenant", "store-7"))
            .block();
        System.out.println(r);
    }
}
```

```output
Context: store-7 | ThreadLocal: null
```

```notes
11 = "`deferContextual` reads the subscription's Context. The value arrived."
12 = "From here down it runs on another thread, from the `parallel` scheduler."
13 = "The `ThreadLocal` stayed on `main`: here it is `null`."
14 = "`contextWrite` sits at the end: only what is above it sees it."
```

## incidente-traceid.log

{{quiz:c4-incident-1}}

## decisao.md

```md
# When WebFlux pays off
- Virtual threads changed the default answer: `MVC` scales the waiting without changing the programming model.
- WebFlux wins where the long connection or the continuous stream is the product.
- The cost is debugging (stack traces without your line), blocking the loop by accident and switching the data stack.
```

```notes
4 = "R2DBC (Reactive Relational Database Connectivity) has no lazy loading and no JPA (Jakarta Persistence API) cache."
```

```panel
kind = "table"
title = "Situation and choice"
header = ["Situation", "Best choice"]
rows = [
  ["Sign-up with JPA", "MVC + virtual threads"],
  ["Long connections: SSE (Server-Sent Events), WebSocket", "WebFlux"],
  ["Gateway that only forwards traffic", "WebFlux"],
  ["Streaming with backpressure", "WebFlux"],
  ["Team with no Reactor experience", "MVC + virtual threads"],
]
```

# Deeper: what the interviewer digs into

- The subscription goes up and the data comes down: subscribeOn applies to the source, publishOn only to what comes below.
- timeout before retryWhen is a deadline per attempt; after it, a total deadline.
- boundedElastic takes the waiting off the loop, but it does not scale blocking code: the connection pool is the ceiling.

## ordem.md

```md
# The operator's position changes the meaning
- The chain is assembled top-down. The **subscription goes up**; the **data comes down**.
- `subscribeOn` applies to the source, wherever it sits. `publishOn` only switches the thread of what comes below.
- `timeout` **before** `retryWhen`: a deadline per attempt. **After**: a total deadline.
- `contextWrite` is only seen by what is **above** it: put it at the end of the chain or in a `WebFilter`.
```

```panel
kind = "table"
title = "Position and meaning"
caption = "Often you want both deadlines. And retrying a POST requires an idempotency key."
header = ["Position", "Meaning"]
rows = [
  ["`timeout` before `retryWhen`", "deadline per attempt"],
  ["`timeout` after `retryWhen`", "total deadline, retries included"],
  ["`contextWrite` at the start", "the reader below does not see it"],
  ["`contextWrite` at the end or in the `WebFilter`", "covers everything"],
]
```

## Balance.java

```java
import java.time.Duration;
import reactor.core.publisher.Mono;
import reactor.test.StepVerifier;
import reactor.util.retry.Retry;

public class Balance {
    static Mono<Integer> balance(Mono<Integer> call) {
        return call.timeout(Duration.ofMillis(500))
            .retryWhen(Retry.backoff(2,
                Duration.ofMillis(100)))
            .onErrorResume(e -> Mono.just(-1));
    }

    public static void main(String[] args) {
        Duration real = StepVerifier
            .withVirtualTime(() -> balance(Mono.never()))
            .thenAwait(Duration.ofSeconds(5))
            .expectNext(-1)
            .verifyComplete();
        System.out.println("silent source: fallback -1");
        System.out.println("no real waiting: "
            + (real.toMillis() < 1000));

        StepVerifier.create(balance(Mono.just(42)))
            .expectNext(42)
            .verifyComplete();
        System.out.println("fast: passed straight through");
    }
}
```

```output
silent source: fallback -1
no real waiting: true
fast: passed straight through
```

```notes
8 = "The timeout comes before the retry: each attempt gets 500 ms."
16 = "Virtual time: the clock belongs to the test, so nobody waits real seconds."
17 = "`thenAwait` moves the virtual clock forward by 5 s."
19 = "`verifyComplete` subscribes and checks. Without `StepVerifier` subscribing, the test would pass without running anything."
```

## incidente-elastic.log

{{quiz:c5-incident-1}}
