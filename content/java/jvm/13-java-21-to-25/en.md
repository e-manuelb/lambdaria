+++
title = "From Java 21 to 25 and Spring Boot 4"
npc = "Mr. Vicente Caldeira"
hello = [
  "The factory swaps its boiler every six months, but a fleet one only comes every two years.",
  "21 and 25 are fleet ones. Come see what the overhaul changed.",
]
after = "Engine first, wiring later: upgrade Java, and Boot 4 after."

[techniques.jdk25-pinning]
name = "JDK 25 without pinning"
desc = "From JDK 24 on (JEP 491), a virtual thread blocked in synchronized releases its carrier, except in native code."

[techniques.scoped-value]
name = "ScopedValue for context"
desc = "Immutable context that only holds inside run; no set() and no remove() to forget."

[techniques.resource-limit]
name = "Semaphore on the resource"
desc = "Do not pool virtual threads: limit the resource with a Semaphore and tryAcquire with a timeout."
+++

# Which Java in production, and upgrade only that

- One JDK ships every six months, and every two years one becomes LTS (21 and 25). A non-LTS one dies when the next ships.
- In production: the newest LTS on its latest update. 21 is defensible; 22, 23 and 24 are not.
- I upgrade Java before Boot 4: 3.5 runs on 25. Before swapping the image, I check Lombok, agents and inherited flags.

## ideia.md

```md
# Which Java, and upgrade only that
- Every March and September a **JDK** (Java Development Kit) ships. Every two years one is **LTS** (Long-Term Support): 21 and 25.
- A non-LTS one is "superseded" when the next ships: it stops getting fixes.
- A *preview* feature needs `--enable-preview` and may change. Say which JDK made it final and its **JEP** (JDK Enhancement Proposal).
- Rule: 25 on its latest update; 21 if a dependency blocks it.
- Boot 3.5 runs on 25: these are two migrations, in separate steps.
```

```notes
2 = "Temurin, Corretto and Oracle publish LTS fixes for years, each on its own schedule."
6 = "Lombok supports 25 only from 1.18.40 on. Bytecode agents must understand class version 69, the one of 25."
```

```panel
kind = "table"
title = "Status in Nov 2026"
caption = "27 made G1 (Garbage-First) the default, but it is not LTS."
header = ["Version", "Status"]
rows = [
  ["21 (LTS, 2023)", "Supported"],
  ["22, 23, 24, 26", "Superseded"],
  ["25 (LTS, 2025)", "Current LTS"],
  ["27", "Current non-LTS"],
  ["29", "Next LTS (Sep 2027)"],
]
```

## incidente-deploy.log

{{quiz:c1-incident-1}}

# Virtual threads: pinning is over, the limit is not

- On 21, a virtual thread that blocks in synchronized pins its carrier. From 24 on (JEP 491) it unmounts; it still pins in native code.
- A virtual thread does not speed up the task: it raises how many can wait at the same time.
- The limit goes around the resource: a Semaphore with tryAcquire and a deadline, never a fixed pool of virtual threads.

## ideia.md

```md
# Pinning and limits
- The **carrier** is the OS thread that carries the virtual thread.
- On 21, blocking inside `synchronized` pins the virtual to its carrier: the service becomes a pool the size of the cores.
- On 24 (JEP 491) it unmounts in `synchronized` and in `Object.wait`. It still pins in native code.
- `jdk.tracePinnedThreads` is gone: use the JFR event `jdk.VirtualThreadPinned`.
- A virtual thread does not speed up the task: it raises how many wait together.
- It is cheap: create one per task, not a pool of them (JEP 444). To limit calls, put a `Semaphore` around the resource. `acquire()` waits with no deadline; `tryAcquire(deadline)` gives up and fails fast.
```

```notes
3 = "Remember the Concurrency master? On 21, the way out is ReentrantLock. On 25 you need not undo it."
```

```panel
kind = "bars"
title = "Same program, 2 carriers, 100 tasks of 100 ms"
caption = "50 rounds of 2 on 21; all 100 waits together on 25. Measured on the page's VM."
unit = "s"
items = [
  { label = "JDK 21, synchronized", value = 5.0, color = "erro", text = "~5 s" },
  { label = "JDK 25, synchronized", value = 0.1, color = "ok", text = "~0.1 s" },
  { label = "No lock", value = 0.1, color = "num", text = "~0.1 s" },
]
```

## Pinning.java

```java
import java.time.*;
import java.util.concurrent.Executors;

public class Pinning {
    public static void main(String[] args)
            throws Exception {
        System.out.println("JDK "
            + Runtime.version().feature());
        measure("no lock", false);
        measure("inside synchronized", true);
    }

    static void measure(String name, boolean sync)
            throws Exception {
        var start = Instant.now();
        try (var ex = Executors
                .newVirtualThreadPerTaskExecutor()) {
            for (int i = 0; i < 100; i++) {
                Object lock = new Object();
                ex.submit(() -> {
                    if (!sync) nap();
                    else synchronized (lock) { nap(); }
                });
            }
        } // close() waits for the 100 tasks
        long ms = Duration.between(start, Instant.now())
            .toMillis();
        long s = Math.round(ms / 1000.0);
        System.out.println(name + ": "
            + (ms < 1000 ? "~0.1" : "~" + s) + " s");
    }

    static void nap() {
        try { Thread.sleep(100); }
        catch (InterruptedException e) {}
    }
}
```

```output
JDK 25
no lock: ~0.1 s
inside synchronized: ~0.1 s
```

```notes
19 = "One lock per task: nobody contends for the monitor. The delay on 21 is pinning alone."
22 = "On 21, sleeping here holds the carrier. On 25, the virtual thread unmounts and the carrier takes another."
```

## armadilha.java

{{quiz:c2-trap-1}}

# ScopedValue and Gatherers: what became final

- ScopedValue (final in 25) passes immutable context that only holds inside run. ThreadLocal stays on the thread until remove() and leaks in a pool.
- A Gatherer (final in 24) is a custom operation in the middle of a stream: windowFixed, windowSliding, scan, fold and mapConcurrent.
- Structured Concurrency is still in preview in 25: I explain it, but I do not put it in production.

## ideia.md

```md
# What became final
- **ScopedValue** (final in 25, JEP 506) is the lobby badge: valid in the building, collected at the exit. It has no `set()`.
- **ThreadLocal** stays on the thread until `remove()`: in a pool, it leaks into the next task.
- A **Gatherer** (final in 24, JEP 485) is a station in the middle of the conveyor belt, with its own little table. `collect` is the box at the end.
- `mapConcurrent` runs on virtual threads, with a limit, and keeps the order.
- Structured Concurrency is still in preview in 25: subtasks inherit the ScopedValue.
```

```notes
5 = "It is the same brake as the previous chapter, for a batch inside the stream: mapConcurrent(50, fn)."
```

```panel
kind = "table"
title = "Final in which JDK"
caption = "In an interview, say the JDK where it became final, not the one of the 1st preview."
header = ["Feature", "JDK"]
rows = [
  ["Unnamed variables (`_`)", "22"],
  ["Stream Gatherers", "24"],
  ["ScopedValue", "25"],
  ["Flexible Constructor Bodies (code before `super`)", "25"],
  ["Structured Concurrency", "preview in 25"],
]
```

## Context.java

```java
import java.util.concurrent.Executors;

// ScopedValue: final in JDK 25 (JEP 506)
public class Context {
    static final ScopedValue<String> USER =
        ScopedValue.newInstance();
    static final ThreadLocal<String> USER_TL =
        new ThreadLocal<>();

    static void listOrders() {
        // nobody passed the user as a parameter
        System.out.println("orders of " + USER.get());
    }

    public static void main(String[] args)
            throws Exception {
        ScopedValue.where(USER, "u-42")
            .run(Context::listOrders);
        System.out.println("outside run, isBound = "
            + USER.isBound());

        // the classic mistake: ThreadLocal in a pool
        try (var pool = Executors.newFixedThreadPool(1)) {
            pool.submit(() -> USER_TL.set("u-1")).get();
            // forgot remove(): the next task sees it
            pool.submit(() -> System.out.println(
                "next task: " + USER_TL.get()))
                .get();
        }
    }
}
```

```output
orders of u-42
outside run, isBound = false
next task: u-1
```

```notes
17 = "The request filter would do this: bind the user and call the rest. Nobody passes a parameter."
24 = "Forgot remove(): the pool thread goes back to the queue carrying u-1."
```

## OrderGatherers.java

```java
import java.util.List;
import java.util.stream.Gatherers;
import java.util.stream.Stream;

// requires JDK 24+ (JEP 485)
public class OrderGatherers {
    public static void main(String[] args) {
        var lat = List.of(120, 95, 410, 380, 101, 99, 640);

        // 3-point average: sliding window
        System.out.println("moving avg(3):    " + lat
            .stream()
            .gather(Gatherers.windowSliding(3))
            .map(w -> w.stream()
                .mapToInt(Integer::intValue).sum()
                / w.size())
            .toList());

        // scan emits at every step; fold, only at the end
        System.out.println("scan (running):   " + lat
            .stream()
            .gather(Gatherers.scan(() -> 0, Integer::sum))
            .toList());
        System.out.println("fold (total):     " + lat
            .stream()
            .gather(Gatherers.fold(() -> 0, Integer::sum))
            .toList());

        // up to 4 at a time, in input order
        System.out.println("mapConcurrent(4): "
            + Stream.of("A-1", "B-2", "C-3", "D-4", "E-5")
            .gather(Gatherers.mapConcurrent(4,
                OrderGatherers::quoteShipping))
            .toList());
    }

    static String quoteShipping(String order) {
        try { Thread.sleep(50); }
        catch (InterruptedException e) {}
        return order + ":R$"
            + (order.charAt(2) - '0') * 10;
    }
}
```

```output
moving avg(3):    [208, 295, 297, 193, 280]
scan (running):   [120, 215, 625, 1005, 1106, 1205, 1845]
fold (total):     [1845]
mapConcurrent(4): [A-1:R$10, B-2:R$20, C-3:R$30, D-4:R$40, E-5:R$50]
```

```notes
13 = "Each window moves one element and repeats the others. windowFixed(n) instead cuts batches without repeating, and the last batch comes out incomplete."
22 = "Same state: scan emits at every step, fold only at the end."
32 = "Virtual threads, at most 4 at a time, output in input order."
```

```panel
kind = "flow"
title = "The 4 parts of a gatherer"
steps = [
  "initializer",
  "integrator",
  "combiner",
  "finisher",
]
```

# Spring Boot 4 in stages

- Order: latest 3.5, clear the deprecation warnings, Java on its own, and only then Boot 4 with the properties-migrator.
- The biggest risk is Jackson 3: new package, an @Bean ObjectMapper that no longer applies, and defaults that change the JSON.
- I start with use-jackson2-defaults, compare responses before and after, and turn the new defaults on one by one.

## ideia.md

```md
# Java swaps the engine; Boot 4 swaps the dashboard
- Roadmap: latest 3.5, clear the deprecations, Java on its own, and only then Boot 4 with `spring-boot-properties-migrator`.
- The biggest risk is **Jackson 3**: package `tools.jackson` and new defaults that change the **JSON** (JavaScript Object Notation).
- Renamed starters: `spring-boot-starter-web` becomes `spring-boot-starter-webmvc`.
- Tests: `@MockitoBean` instead of `@MockBean`; `@SpringBootTest` does not create `MockMvc` by itself.
- Security 7: only the lambda DSL (Domain-Specific Language).
```

```notes
2 = "Blocker before anything: Undertow does not run on Boot 4 (it requires Servlet 6.1). Switch to Tomcat while still on 3.5."
3 = "Boot 4's web layer uses Jackson 3's JsonMapper. Jackson 2 customization is another class: it must be ported."
6 = "and() and authorizeRequests are gone. The guide says to go through Security 6.5 first."
```

```panel
kind = "flow"
title = "Roadmap"
caption = "First what blocks, then what breaks the build, last what changes in production. Free support for 3.5 ended on June 30, 2026."
steps = [
  "latest 3.5",
  "clear deprecations",
  "Java 25",
  "Boot 4",
  "Jackson, tests, Security",
  "compare the JSON",
  "drop the crutches",
]
```

## Json3.java

```java
import tools.jackson.databind.json.JsonMapper;

public class Json3 {
    enum Status {
        PAID;
        @Override public String toString() {
            return "Paid";
        }
    }

    public static class Order {
        public int total = 1990;
        public Status status = Status.PAID;
        public int id = 42;
    }

    record OrderR(int total, Status status, int id) {}

    public static void main(String[] args) {
        var newer = JsonMapper.builder().build();
        var older = JsonMapper
            .builderWithJackson2Defaults().build();
        var o = new Order();
        var r = new OrderR(1990, Status.PAID, 42);

        System.out.println("jackson 3:  "
            + newer.writeValueAsString(o));
        System.out.println("defaults 2: "
            + older.writeValueAsString(o));
        System.out.println("record 3:   "
            + newer.writeValueAsString(r));
    }
}
```

```output
jackson 3:  {"id":42,"status":"Paid","total":1990}
defaults 2: {"total":1990,"status":"PAID","id":42}
record 3:   {"total":1990,"status":"Paid","id":42}
```

```notes
22 = "This is what spring.jackson.use-jackson2-defaults=true does in Boot."
24 = "A record keeps constructor order; alphabetical order hits plain classes. The enum changes in both."
```

```panel
kind = "table"
title = "Defaults that changed"
header = ["Jackson 2", "Jackson 3"]
rows = [
  ["Declaration order", "Alphabetical order"],
  ["Enum by `name()`", "Enum by `toString()`"],
  ["`null` in int becomes 0", "`null` in a primitive fails"],
  ["`com.fasterxml.jackson`", "`tools.jackson` (annotations stay in the old package)"],
]
```

## incidente-mapper.log

{{quiz:c4-incident-1}}

# Scoped values: how far a binding reaches

- A binding lasts while the run or call that made it is executing. A nested where rebinds, and the outer value comes back afterwards.
- A binding belongs to one thread: a task sent to another thread starts without it.
- The binding cannot be changed, but the object bound can: I bind immutable values.

## ideia.md

```md
# Scope, rebinding and threads
- `where(key, value)` alone binds nothing: the binding starts in `run` or `call` and ends with it.
- `run` takes a block with no result. `call` returns what the block returns and lets its checked exception through.
- There is no `set()`. To change the value for part of the work, bind again in a nested scope.
- A new thread or an executor task does not inherit it. Among threads, only those forked by a `StructuredTaskScope` (preview in 25) do.
- A `record` holding only `String`s is safe to bind; a mutable map is shared with every method that reads it.
- Several values that travel together fit in one record and one scoped value.
```

```notes
2 = "Chain where(A, a).where(B, b) to bind two keys for the same block."
4 = "The filter binds once; a helper that needs another value opens its own nested scope."
```

```panel
kind = "table"
title = "Reading a scoped value"
header = ["Call", "When not bound"]
rows = [
  ["`get()`", "`NoSuchElementException`"],
  ["`isBound()`", "`false`"],
  ["`orElse(x)`", "Returns `x`, which cannot be `null` in 25"],
  ["`orElseThrow(...)`", "Throws your exception"],
]
```

## Scopes.java

```java
import java.util.NoSuchElementException;

public class Scopes {
    static final ScopedValue<String> CURRENCY =
        ScopedValue.newInstance();

    static String price() {
        return "10 " + CURRENCY.orElse("BRL");
    }

    public static void main(String[] args) {
        System.out.println("bound, value: "
            + CURRENCY.isBound() + ", " + price());

        String total = ScopedValue
            .where(CURRENCY, "EUR")
            .call(() -> {
                System.out.println("outer: " + price());
                ScopedValue.where(CURRENCY, "USD").run(() ->
                    System.out.println("nested: " + price()));
                return price();
            });
        System.out.println("returned: " + total);

        try {
            CURRENCY.get();
        } catch (NoSuchElementException e) {
            System.out.println("get: "
                + e.getClass().getSimpleName());
        }
    }
}
```

```output
bound, value: false, 10 BRL
outer: 10 EUR
nested: 10 USD
returned: 10 EUR
get: NoSuchElementException
```

```notes
8 = "orElse suits code that also runs outside a request."
19 = "The nested value holds only inside this run; price() returns EUR again right after."
```

## Threads.java

```java
import java.util.concurrent.Executors;

public class Threads {
    static final ScopedValue<String> TENANT =
        ScopedValue.newInstance();

    public static void main(String[] args) {
        ScopedValue.where(TENANT, "acme").run(() -> {
            System.out.println("caller: " + TENANT.get());

            try (var pool = Executors
                    .newVirtualThreadPerTaskExecutor()) {
                pool.submit(() -> System.out.println(
                    "task is bound: " + TENANT.isBound()));
            }

            // read here, on the thread that has the binding
            var tenant = TENANT.get();
            try (var pool = Executors
                    .newVirtualThreadPerTaskExecutor()) {
                pool.submit(() -> ScopedValue
                    .where(TENANT, tenant)
                    .run(() -> System.out.println(
                        "rebound in task: " + TENANT.get())));
            }
        });
    }
}
```

```output
caller: acme
task is bound: false
rebound in task: acme
```

```notes
13 = "Another thread: the binding of the caller is not there."
19 = "Copy the value while still bound, then bind it again inside the task."
```

## armadilha-escopo.java

{{quiz:c5-trap-1}}

## incidente-schema.log

{{quiz:c5-incident-3}}

# Deeper: what the interviewer digs into

- I do not turn on virtual threads everywhere: if the limit is the connection pool or the partner, the queue just moves.
- To observe: the jdk.VirtualThreadPinned event and the jcmd JSON dump.
- The AOT cache only holds with the same JVM, the same classpath as JARs and the same flags.

## incidente-hikari.log

{{quiz:c5-incident-1}}

## subida.md

```md
# Start up faster
- **AOT cache** (Ahead-Of-Time): on 25, a single step (JEP 514) and with method profiles for the **JIT** (Just-In-Time), the compiler (JEP 515).
- It holds with the same JVM, the classpath as **JAR** (Java ARchive) files and the same layout-changing flags.
- Before 25: **AppCDS** (Class Data Sharing), which gains less.
- If startup must take milliseconds: GraalVM native image, with a heavy build and declared reflection.
```

```notes
2 = "PetClinic in JEP 483: 4.5 s -> 2.6 s. That is the JEP's number, not your application's."
```

```panel
kind = "table"
title = "Choice"
caption = "Compact headers (`-XX:+UseCompactObjectHeaders`, product in 25, off by default): 28 to 20 bytes per object with two ints, counting the array reference, measured on the page."
header = ["Option", "Gain", "Cost"]
rows = [
  ["AOT cache (25)", "Startup and warmup", "Same JVM, JAR and flags"],
  ["AppCDS (before 25)", "Startup, less", "One archive per version"],
  ["Native image", "Milliseconds", "Heavy build, declared reflection"],
]
```

## incidente-aot.log

{{quiz:c5-incident-2}}
