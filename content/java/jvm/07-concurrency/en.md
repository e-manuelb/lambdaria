+++
title = "Concurrency"
npc = "Mr. Joaquim Balança"
hello = [
  "Two mills, one scale. Seen the mess yet?",
  "Both read 10 sacks, both write 11. One sack vanished from the notebook.",
]
after = "One pen at a time, and everyone looking at the same board. That's how the books balance."

[techniques.atomic-counter]
name = "Atomic increment"
desc = "count++ is three steps; AtomicInteger, synchronized or ConcurrentHashMap.merge make it one."

[techniques.volatile-flag]
name = "Volatile flag"
desc = "Without happens-before the other thread may never see the write; volatile gives visibility, not atomicity."

[techniques.no-pinning]
name = "ReentrantLock against pinning"
desc = "On JDK 21, blocking inside synchronized pins the carrier; switch to ReentrantLock."
+++

# Three steps that look like one

- Threads have their own stack and share the heap. A @Service is a singleton: its field belongs to every request.
- `count++` is read, add and write. If two threads read the same value, one write erases the other, with no error.
- The fix joins the three steps into one: a lock, `AtomicInteger` or, in a map, `merge`. Never get followed by put.

## ideia.md

```md
# Many threads, the same place
- Each thread has its own **stack**. The **JVM** (Java Virtual Machine) **heap** belongs to all of them.
- A `@Service` is a singleton: its field belongs to every Tomcat request.
- `count++` is three steps: read, add, write. The **CPU** (Central Processing Unit) can switch threads in the middle.
- A reads 10, B reads 10, both write 11: one write erases the other.
- It's the stockroom with two people and one board: it needs a single pen, passed hand to hand.
- The fix turns three steps into one: a lock or an atomic operation, the **CAS** (compare-and-set).
```

```notes
3 = "Singleton: one object for every request. `final` only fixes the reference: `SimpleDateFormat` stores each parse in an internal Calendar, and two requests swap dates."
```

```panel
kind = "flow"
title = "The interleaving that loses"
caption = "Two threads, two increments, count = 1."
steps = [
  "A reads 0",
  "B reads 0",
  "A writes 1",
  "B writes 1",
]
```

```panel
kind = "table"
title = "Tools"
header = ["Tool", "When", "Trap"]
rows = [
  ["`synchronized`", "a few lines of shared state", "the read needs the lock too"],
  ["`AtomicInteger`", "a single counter", "two atomics together are not atomic"],
  ["`ConcurrentHashMap`", "cache or count per key", "separate get and put; use `merge`"],
  ["`LongAdder`", "metric written a lot, read little", "`sum()` is not an exact snapshot"],
]
```

## Roastery.java

```java
import java.util.concurrent.atomic.AtomicInteger;

public class Roastery {
    static final int SACKS = 100_000;
    static int withLock = 0;
    static final Object scale = new Object();
    static final AtomicInteger atomic =
        new AtomicInteger();

    public static void main(String[] args)
            throws InterruptedException {
        twoThreads(() -> {
            synchronized (scale) { withLock++; }
        });
        twoThreads(atomic::incrementAndGet);
        System.out.println("expected:  " + 2 * SACKS);
        System.out.println("with lock: " + withLock);
        System.out.println("atomic:    " + atomic.get());
    }

    static void twoThreads(Runnable weigh)
            throws InterruptedException {
        Runnable loop = () -> {
            for (int i = 0; i < SACKS; i++) weigh.run();
        };
        Thread a = new Thread(loop), b = new Thread(loop);
        a.start(); b.start();
        a.join(); b.join();  // join: main sees the total
    }
}
```

```output
expected:  200000
with lock: 200000
atomic:    200000
```

```notes
28 = "`join` creates happens-before: that's why main sees the total. The hook for the next chapter."
```

```panel
kind = "bars"
title = "Measured on the page: 2 threads × 1 million"
caption = "Without protection the number changes on every run, so it is not in the output."
unit = "increments"
items = [
  { label = "no lock", value = 1019863.0, color = "erro", text = "1,019,863" },
  { label = "volatile only", value = 1011092.0, color = "erro", text = "1,011,092" },
  { label = "synchronized", value = 2000000.0, color = "ok", text = "2,000,000" },
  { label = "AtomicInteger", value = 2000000.0, color = "ok", text = "2,000,000" },
]
```

## incidente-pix.log

{{quiz:c1-incident-1}}

## armadilha.java

{{quiz:c1-trap-1}}

# Seeing what the other thread wrote

- Atomicity is not visibility: the JIT and the CPU keep values and reorder, and one thread may never see the other's write.
- Only happens-before guarantees visibility: releasing and taking the same lock, writing and reading the same volatile, start, join, final in the constructor.
- `volatile` is for a stop flag and for publishing an immutable; it does not join read, add and write. If the write uses a lock, so does the read.

## ideia.md

```md
# Notebook and board
- Each thread looks at its own notebook (register, cache), not at the board.
- The **JIT** (Just-In-Time compilation) and the CPU reorder whatever does not change a single thread's result.
- The Java Memory Model promises visibility only with **happens-before**: the ritual of posting on the board and looking at the board.
- Without it, it's a **data race**, and there is no guarantee at all.
```

```notes
4 = "`BlockingQueue.put` and `Future.get` also publish."
```

```panel
kind = "table"
title = "Where happens-before comes from"
header = ["Rule", "Backend example"]
rows = [
  ["Releasing and taking the same lock", "two `synchronized` methods of the same object"],
  ["Writing and reading the same `volatile`", "the consumer's stop flag"],
  ["`Thread.start`", "config built before start"],
  ["`Thread.join`", "result visible after join"],
  ["`final` in the constructor", "an immutable shares without a lock"],
]
```

## Mill.java

```java
public class Mill {
    static boolean stop = false;
    static volatile boolean stopV = false;

    public static void main(String[] args)
            throws InterruptedException {
        Thread plain = new Thread(() -> {
            while (!stop) { /* grinds coffee */ }
        });
        plain.setDaemon(true);
        plain.start();
        Thread.sleep(500);
        stop = true;
        plain.join(1000);
        System.out.println("without volatile, spinning? "
            + plain.isAlive());

        Thread vol = new Thread(() -> {
            while (!stopV) { /* grinds coffee */ }
        });
        vol.start();
        Thread.sleep(500);
        stopV = true;
        vol.join(1000);
        System.out.println("with volatile, spinning? "
            + vol.isAlive());
    }
}
```

```output
without volatile, spinning? true
with volatile, spinning? false
```

```notes
8 = "Nothing forces a re-read of `stop`: the JIT reads it once and reuses it."
12 = "Gives the JIT time to compile the loop."
```

```panel
kind = "text"
title = "Only shows up rarely"
lines = [
  "The model allows this result, it does not require it: another JVM or CPU may stop. That's why the bug is rare and only shows up in production.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Virtual threads: more people waiting

- A virtual thread (Java 21) mounts on a carrier and unmounts when it waits. The code stays blocking, and more tasks wait together.
- It does not get faster: CPU work is still limited by the cores.
- On JDK 21 to 23, blocking inside `synchronized` pins the carrier (pinning): `ReentrantLock`, a newer library or JDK 24.

## ideia.md

```md
# Waiters who don't stand at the kitchen door
- A platform thread is an operating system thread: expensive, and Tomcat uses up to 200.
- A **virtual thread** runs mounted on a **carrier**. When it waits on input and output, it unmounts and frees the carrier.
- It is not faster: more tasks wait together.
- **Pinning**: on **JDK** (Java Development Kit) 21 to 23, `synchronized` pins the carrier. **JEP** (JDK Enhancement Proposal) 491 fixed it in 24. Native code still pins.
- On Spring Boot 3.2+: `spring.threads.virtual.enabled=true`.
```

```notes
6 = "Moves Tomcat, `@Async` and the listeners to virtual threads."
```

```panel
kind = "bars"
title = "Measured on the page: tasks of 100 ms waiting, 4 carriers"
caption = "With pinning, the picture is back to the pool of 4."
unit = "ms"
items = [
  { label = "fixed pool of 4 × 100", value = 2601.0, color = "erro", text = "2,601" },
  { label = "virtual × 10,000", value = 135.0, color = "ok", text = "135" },
  { label = "virtual + synchronized × 100", value = 2601.0, color = "erro", text = "2,601" },
  { label = "virtual + ReentrantLock × 100", value = 104.0, color = "ok", text = "104" },
]
```

## Wait.java

```java
import java.util.concurrent.*;
import java.util.concurrent.locks.ReentrantLock;
import java.util.function.Supplier;

public class Wait {
    static void nap() {
        try { Thread.sleep(100); }
        catch (InterruptedException e) { }
    }

    static Runnable plain() { return Wait::nap; }

    static Runnable withLock() {
        var lock = new ReentrantLock();
        return () -> {
            lock.lock();
            try { nap(); } finally { lock.unlock(); }
        };
    }

    static void measure(String name, ExecutorService ex,
            int n, Supplier<Runnable> task) {
        long start = System.nanoTime();
        try (ex) {
            for (int i = 0; i < n; i++)
                ex.submit(task.get());
        }
        long ms = (System.nanoTime() - start) / 1_000_000;
        System.out.printf("%-20s ~%d ms%n", name,
            Math.round(ms / 100.0) * 100);
    }

    public static void main(String[] args) {
        System.setProperty("jdk.virtualThreadScheduler"
            + ".parallelism", "4");
        measure("pool of 4",
            Executors.newFixedThreadPool(4),
            100, Wait::plain);
        measure("virtual",
            Executors.newVirtualThreadPerTaskExecutor(),
            10_000, Wait::plain);
        measure("virtual + lock",
            Executors.newVirtualThreadPerTaskExecutor(),
            100, Wait::withLock);
    }
}
```

```output
pool of 4            ~2600 ms
virtual              ~100 ms
virtual + lock       ~100 ms
```

```notes
17 = "The virtual thread unmounts during the wait."
24 = "The try's `close()` waits for every task (Java 19+)."
34 = "The default is one carrier per core. Here I fix 4 so the math matches the pool of 4."
```

```panel
kind = "text"
title = "See the pinning"
lines = [
  "On JDK 21, replace the `ReentrantLock` with `synchronized` around `nap()`: it goes back to ~2600 ms. On JDK 24 or newer, it doesn't.",
]
```

## incidente-pinning.log

{{quiz:c3-incident-1}}

# The limit moves

- The pool did two jobs: reusing threads and limiting concurrency. Virtual threads retire the first; the second remains.
- Virtual threads do not create connections: 2,000 requests reach the HikariCP of 10 at once, and it becomes the queue.
- `Semaphore` with `tryAcquire` and a deadline turns overload into a fast error. An unbounded queue hides the overload until memory runs out.

## ideia.md

```md
# The pool did two jobs
- **Reusing** threads and **limiting** concurrency. Virtual threads make the 1st useless; the 2nd is still needed.
- An unbounded queue hides the overload until the **OOM** (OutOfMemoryError).
- `newFixedThreadPool` and Boot's `@Async` (8 threads, infinite queue) fall into it.
- With virtual threads, not even a queue: one per task. Limit the resource with `Semaphore`, as JEP 444 asks.
- Size: pure CPU, close to the cores; with waiting, cores × (1 + wait / CPU). The real ceiling is the resource behind.
```

```notes
4 = "Limit it with `spring.task.execution.pool.queue-capacity`."
5 = "With `spring.threads.virtual.enabled`, `@Async` becomes `SimpleAsyncTaskExecutor`: limit it in `spring.task.execution.simple.concurrency-limit`."
```

```panel
kind = "flow"
title = "Where the limit lives"
steps = [
  "Tomcat 200 threads",
  "virtual threads: no ceiling",
  "Semaphore(10)",
  "HikariCP 10",
]
```

## incidente-hikari.log

{{quiz:c4-incident-1}}

## Slots.java

```java
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;

public class Slots {
    public static void main(String[] args) {
        var slots = new Semaphore(10);
        var served = new AtomicInteger();
        var refused = new AtomicInteger();

        try (var ex = Executors
                .newVirtualThreadPerTaskExecutor()) {
            for (int i = 0; i < 50; i++) {
                ex.submit(() -> {
                    if (!slots.tryAcquire(50,
                            TimeUnit.MILLISECONDS)) {
                        refused.incrementAndGet();
                        return null;
                    }
                    try {
                        Thread.sleep(300); // the query
                        served.incrementAndGet();
                    } finally {
                        slots.release();
                    }
                    return null;
                });
            }
        }
        System.out.println("served:  " + served);
        System.out.println("refused: " + refused);
    }
}
```

```output
served:  10
refused: 40
```

```notes
14 = "Without a deadline, `acquire()` waits forever: the queue only changed its name. Refused ones become 503."
23 = "Always in finally, like `unlock`."
```

# Deeper: what the interviewer digs into

- The pool decides in order: core, queue, max, rejection. With an unbounded queue, max is never used and nothing is rejected.
- Deadlock needs all four Coffman conditions; I break the circular wait by always locking in the same order.
- Not every hang is a lock cycle: a thread that holds one connection and asks for another drains Hikari.
- `supplyAsync` without an executor uses the commonPool. `orTimeout` only gives up waiting. MDC is a ThreadLocal, so the traceId vanishes.

## incidente-deadlock.log

{{quiz:c5-incident-1}}

## pool.md

```md
# ThreadPoolExecutor under load
- The order is core, queue, max, rejection. It only goes past core when the queue fills.
- `newCachedThreadPool` errs the other way: unlimited max, and a peak creates thousands of threads.
- With a bounded queue, the rejection policy matters.
```

```notes
2 = "Queue ÷ throughput = extra wait. Size the queue by the latency budget."
```

```panel
kind = "table"
title = "Rejection policy"
header = ["Policy", "Cost"]
rows = [
  ["`AbortPolicy`", "the submitter handles it: it becomes 503"],
  ["`CallerRunsPolicy`", "slows the producer, but delays the Tomcat thread or the Kafka poll"],
  ["`Discard`, `DiscardOldest`", "silent loss"],
]
```

## incidente-traceid.log

{{quiz:c5-incident-2}}
