+++
title = "AOP, events, @Async and @Scheduled"
npc = "Grafter Olegário"
hello = [
  "A good graft takes on the branch without the root noticing. That is how Spring hangs behavior on your beans.",
  "But the graft only counts for whoever goes through the branch. And does the orchard bell ring before or after the harvest?",
]
after = "Now you know who calls and when it runs. You can prune without fear."

[techniques.after-commit]
name = "External effect after commit"
desc = "Email and messages go out in a @TransactionalEventListener (AFTER_COMMIT), not in an @EventListener that runs before the rollback."

[techniques.async-completable-future]
name = "CompletableFuture in @Async"
desc = "@Async void only leaves the exception in a log; return a CompletableFuture so the caller sees the failure."

[techniques.scheduled-shedlock]
name = "ShedLock on @Scheduled"
desc = "Each pod runs its own @Scheduled; a lock with a deadline in the database makes the task run once in the cluster."
+++

# Who goes through the proxy

- The pointcut picks the methods, the advice is the code that runs there, and in Spring the join point is the execution of a bean method.
- @Around decides with proceed(). If it does not return its result, the caller gets null.
- Spring applies the aspect with a proxy: this.method(), private and final go straight through. The lowest @Order is the outermost.

## ideia.md

```md
# Who goes through the proxy
- **AOP** (Aspect-Oriented Programming): timing, logging and audit kept out of the business rule.
- The **pointcut** picks the methods: `execution(* com.example.shop.order..*Service.*(..))` or `@annotation(Measured)`.
- The **advice** is the code that runs there: `@Before`, `@AfterReturning`, `@AfterThrowing`, `@After` (like finally) and `@Around`.
- The **join point** is always the execution of a bean method.
- Spring puts a **proxy** in front of the bean.
```

```notes
6 = "CGLIB (Code Generation Library) generates a subclass. The JDK (Java Development Kit) proxy, interface-only, comes with proxy-target-class=false."
```

```panel
kind = "flow"
title = "Round trip through the aspects"
steps = [
  "caller",
  "proxy",
  "EntryAspect",
  "MeasurementAspect",
  "close()",
  "return",
]
```

## Aspects.java

```java
import java.lang.reflect.*;
import java.util.*;

public class Aspects {
    interface Closing {
        void close(int id);
        void closeBatch();
    }

    static class Real implements Closing {
        public void close(int id) {
            System.out.println("close(" + id + ")");
        }
        public void closeBatch() {
            this.close(0); // this: the real object
        }
    }

    record Aspect(String name, int order) {}

    static Object chain(List<Aspect> all, int i,
            Method m, Object target, Object[] args)
            throws Exception {
        if (i == all.size()) return m.invoke(target, args);
        var a = all.get(i);
        System.out.println("→ " + a.name());
        var r = chain(all, i + 1,
            m, target, args); // proceed
        System.out.println("← " + a.name());
        return r;
    }

    static Closing proxy(Closing target,
            List<Aspect> aspects) {
        var sorted = new ArrayList<>(aspects);
        sorted.sort((x, y) -> x.order() - y.order());
        return (Closing) Proxy.newProxyInstance(
            Closing.class.getClassLoader(),
            new Class<?>[] {Closing.class},
            (p, m, a) -> chain(sorted, 0, m, target, a));
    }

    public static void main(String[] args) {
        var c = proxy(new Real(), List.of(
            new Aspect("measurement", 10),
            new Aspect("entry", 1)));
        System.out.println("-- close(7), from outside");
        c.close(7);
        System.out.println("-- closeBatch(), with this");
        c.closeBatch();
    }
}
```

```output
-- close(7), from outside
→ entry
→ measurement
close(7)
← measurement
← entry
-- closeBatch(), with this
→ entry
→ measurement
close(0)
← measurement
← entry
```

```notes
15 = "The real object: no aspect sees this call."
27 = "Without this call the method never runs: it is the proceed()."
30 = "What the advice returns is what the caller gets. Returning something else replaces the method's result."
36 = "The lowest order is the outermost: it runs first on the way in and last on the way out."
```

## armadilha.java

{{quiz:c1-trap-1}}

# When the listener runs

- publishEvent calls each @EventListener right away, on the same thread and inside the same transaction.
- An effect outside the database goes in a @TransactionalEventListener, default phase AFTER_COMMIT. In AFTER_COMMIT an exception becomes just a log.
- Pending listeners live in memory: if the process dies after the commit, the event is gone. To guarantee delivery, outbox.

## ideia.md

```md
# An event is an internal notice
- `OrderService` no longer knows about email, inventory and Kafka: `publisher.publishEvent(new OrderCreated(id))`.
- **Delivery is synchronous.**
- `@TransactionalEventListener` registers with the transaction and waits for the phase.
- The pending queue is **only in memory**: the pod dies after the commit and the event is gone.
- To avoid losing it, the **outbox** writes the event to a table, in the same transaction as the order, and another process publishes it.
```

```notes
3 = "If the publisher is in a transaction, the listener is inside it."
```

```panel
kind = "table"
title = "The phases"
caption = "AFTER_ROLLBACK is for a failure metric or compensation."
header = ["Phase", "When it runs", "If it throws"]
rows = [
  ["`BEFORE_COMMIT`", "before the commit", "rollback, and the caller gets it"],
  ["`AFTER_COMMIT` (default)", "after the commit", "log only"],
  ["`AFTER_ROLLBACK`", "after the rollback", "log only"],
  ["`AFTER_COMPLETION`", "after any ending", "log only"],
]
```

## Phases.java

```java
import java.util.ArrayList;
import java.util.List;

public class Phases {
    static List<Runnable> afterCommit =
        new ArrayList<>();
    static List<String> sent = new ArrayList<>();

    static void createOrder(boolean immediate,
                            boolean fail) {
        Runnable email = () -> sent.add("email");
        if (immediate) email.run();    // @EventListener
        else afterCommit.add(email);   // AFTER_COMMIT
        if (fail) throw new IllegalStateException();
    }

    static void tx(boolean immediate, boolean fail) {
        sent.clear();
        afterCommit.clear();
        String end = "COMMIT  ";
        try {
            createOrder(immediate, fail);
            afterCommit.forEach(Runnable::run);
        } catch (IllegalStateException e) {
            end = "ROLLBACK";
        }
        System.out.println((immediate ? "immediate  "
            : "post-commit") + " " + end + " " + sent);
    }

    public static void main(String[] args) {
        tx(true, false);
        tx(true, true);
        tx(false, false);
        tx(false, true);
    }
}
```

```output
immediate   COMMIT   [email]
immediate   ROLLBACK [email]
post-commit COMMIT   [email]
post-commit ROLLBACK []
```

```notes
12 = "@EventListener: runs now, inside the transaction."
13 = "Becomes an in-memory synchronization, waiting for the phase."
23 = "Only gets here if there was no exception: this is AFTER_COMMIT."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-kafka.log

{{quiz:c2-incident-1}}

# @Async: another thread, another fate for the error

- With @EnableAsync, the proxy hands the @Async method to an executor and returns right away. A call through this runs synchronously, without warning.
- The return type decides where the exception goes: void goes to the AsyncUncaughtExceptionHandler, which only logs. CompletableFuture hands the failure to whoever checks it.
- Boot's applicationTaskExecutor has 8 threads and an unbounded queue: a peak becomes a queue in memory.

## ideia.md

```md
# Another thread, another fate
- `@EnableAsync` plus `@Async`: the proxy hands off to the executor and returns right away.
- Self-invocation runs on the caller's thread.
- The return type decides who sees the exception.
- With no executor of your own, Boot's `applicationTaskExecutor` applies: 8 threads and an unbounded queue that never rejects.
- For heavy work, your own executor with a bounded queue, used with `@Async("name")`.
```

```notes
2 = "Transaction, SecurityContext and MDC (Mapped Diagnostic Context) stay on the original thread."
6 = "Declaring any Executor makes Boot's back off: use @Bean(defaultCandidate = false)."
```

```panel
kind = "table"
title = "Who sees the exception"
header = ["Return type", "Who sees it"]
rows = [
  ["`void`", "`AsyncUncaughtExceptionHandler`: log only"],
  ["`CompletableFuture<T>`", "whoever calls `join()` or `get()`"],
  ["any other type", "`IllegalArgumentException` at the call"],
]
```

## incidente-thread.log

{{quiz:c3-incident-1}}

## UnboundedQueue.java

```java
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;

public class UnboundedQueue {
    static void sleep() {
        try { Thread.sleep(1000); }
        catch (InterruptedException e) { }
    }

    static ThreadPoolExecutor pool(
            BlockingQueue<Runnable> queue,
            RejectedExecutionHandler reject) {
        return new ThreadPoolExecutor(8, 50, 60,
            TimeUnit.SECONDS, queue, reject);
    }

    static void fill(ThreadPoolExecutor ex) {
        for (int i = 0; i < 200; i++)
            ex.execute(UnboundedQueue::sleep);
    }

    public static void main(String[] args) {
        var a = pool(new LinkedBlockingQueue<>(),
            new ThreadPoolExecutor.AbortPolicy());
        fill(a);
        System.out.println("unbounded queue: "
            + a.getPoolSize() + " threads, "
            + a.getQueue().size() + " queued");
        a.shutdownNow();

        var rejected = new AtomicInteger();
        var b = pool(new ArrayBlockingQueue<>(100),
            (r, ex) -> rejected.incrementAndGet());
        fill(b);
        System.out.println("queue of 100: "
            + b.getPoolSize() + " threads, "
            + b.getQueue().size() + " queued, "
            + rejected + " rejected");
        b.shutdownNow();
    }
}
```

```output
unbounded queue: 8 threads, 192 queued
queue of 100: 50 threads, 100 queued, 50 rejected
```

```notes
13 = "Above the core size, a new thread is only created when the queue is full."
23 = "This is Boot's default: queue-capacity = Integer.MAX_VALUE. The max-size never comes into play."
33 = "Rejecting is visible. Piling up in memory is not."
```

# @Scheduled: each pod's clock

- fixedRate counts from the start of each run, fixedDelay from the end of the previous one. The cron, with no zone, uses the server's time zone, in a container usually UTC.
- Boot's scheduler has a single thread: one slow task delays them all.
- @Scheduled does not know about the cluster: each pod runs everything. A lock helps, but the task must be idempotent.

## ideia.md

```md
# Each pod has its own clock
- `@EnableScheduling`: `fixedRate`, `fixedDelay` or `cron` with `zone`.
- The cron uses the server's time zone, in a container usually **UTC** (Coordinated Universal Time).
- A single thread: `spring.task.scheduling.pool.size=1`.
- **Each instance runs everything.**
```

```notes
3 = "Six fields: second, minute, hour, day, month, day of week. 0 0 3 * * * is 3 a.m."
```

```panel
kind = "table"
title = "A 4 s task, 10 s interval"
header = ["Mode", "Starts at"]
rows = [
  ["`fixedRate`", "0, 10, 20 s"],
  ["`fixedDelay`", "0, 14, 28 s"],
]
```

```panel
kind = "table"
title = "Run once in the cluster"
header = ["Option", "Cost"]
rows = [
  ["ShedLock", "light: one table"],
  ["Clustered Quartz", "persistence and misfires, more moving parts"],
  ["Kubernetes CronJob", "the service does not even know about schedules"],
]
```

## LockSign.java

```java
import java.util.concurrent.ConcurrentHashMap;

public class LockSign {
    // shedlock table: name -> lock_until (in minutes)
    static final ConcurrentHashMap<String, Long> TABLE =
        new ConcurrentHashMap<>();
    static long now = 180; // 03:00, database clock

    static boolean tryLock(String name, long lockFor) {
        boolean[] won = {false};
        TABLE.compute(name, (k, until) -> {
            if (until == null || until <= now) {
                won[0] = true;
                return now + lockFor;
            }
            return until;
        });
        return won[0];
    }

    static void run(String pod) {
        var ok = tryLock("invoices", 30);
        System.out.printf("%02d:%02d %s %s%n", now / 60,
            now % 60, pod, ok ? "ran" : "skipped");
    }

    public static void main(String[] args) {
        run("pod-a");
        run("pod-b");
        run("pod-c");
        // pod-a dies without releasing; clock moves 31 min
        now += 31;
        run("pod-b");
    }
}
```

```output
03:00 pod-a ran
03:00 pod-b skipped
03:00 pod-c skipped
03:31 pod-b ran
```

```notes
7 = "The clock is the database's, not each pod's: in ShedLock, usingDbTime()."
11 = "This is the conditional UPDATE: only one wins."
32 = "If pod-a were alive and slow, there would now be two running. So the task must be idempotent: a unique constraint in the database refuses the repeat."
```

## incidente-faturas.log

{{quiz:c4-incident-1}}

# Deeper: what the interviewer digs into

- With no active transaction, @TransactionalEventListener silently drops the event, unless fallbackExecution = true.
- Writing to the database in AFTER_COMMIT requires @Transactional(propagation = REQUIRES_NEW).
- With virtual threads, @Async creates one virtual thread per task, and @Scheduled fixedRate or cron can overlap.

## incidente-pontos.log

{{quiz:c5-incident-1}}

## virtuais.md

```md
# Virtual threads change both defaults
- `spring.threads.virtual.enabled=true` changes @Async and @Scheduled.
- The limit that matters becomes that of the system the task calls.
- With only scheduled tasks, the **JVM** (Java Virtual Machine) may exit: `spring.main.keep-alive=true`.
```

```panel
kind = "table"
title = "Without and with virtual threads"
header = ["", "Without", "With"]
rows = [
  ["`@Async`", "pool of 8 and unbounded queue", "one virtual thread per task; limit in `concurrency-limit`"],
  ["`@Scheduled`", "1 thread, fixedRate does not overlap", "fixedRate and cron can overlap; fixedDelay stays sequential"],
]
```
