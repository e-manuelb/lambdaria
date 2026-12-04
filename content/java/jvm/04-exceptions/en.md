+++
title = "Exceptions"
npc = "Engineer Zulmira Válvula"
hello = [
  "Hear that short whistle? It's a pressure alarm, climbing floor by floor.",
  "Whoever can't handle it passes it up. But close your valve before you leave.",
]
after = "A swallowed alarm is a boiler blowing up in silence."

[techniques.preserve-cause]
name = "Wrap with the cause"
desc = "When you change the exception type, pass the original as the cause: new X(\"context\", e), and the original stack trace stays in the log."

[techniques.rollback-for]
name = "rollbackFor on the checked one"
desc = "@Transactional only rolls back on RuntimeException and Error; a checked one commits, unless you use rollbackFor."

[techniques.try-with-resources]
name = "try-with-resources"
desc = "Closes the resources in reverse order before the catch, and a failing close becomes suppressed without erasing the main one."
+++

# The alarm climbs the stack

- throw stops the method. The JVM looks for a catch by type and, finding none, discards the frame and looks in the caller.
- The finally of the discarded frames runs on the way, before the catch further up.
- The stack trace is taken at new: it shows where the exception was born, not where it was caught.

## ideia.md

```md
# The alarm climbs the stack
- `throw` stops the method right away.
- The JVM (Java Virtual Machine) looks for a `catch` that accepts the type, or a parent of it.
- None found? It discards the frame, runs its `finally` and looks in the caller.
- With no `catch` anywhere, the thread dies with the stack trace.
- The trace is taken at `new`: it shows where the exception was born.
```

```notes
3 = "`catch (RuntimeException e)` catches everything unchecked. Too broad for a controller."
```

```panel
kind = "flow"
title = "Where the alarm climbs"
caption = "Whoever doesn't handle it passes it up, but closes their valve."
steps = [
  "reserve",
  "checkout",
  "create",
  "main",
]
```

## ExceptionUpTheStack.java

```java
public class ExceptionUpTheStack {
    static class InsufficientStockException
            extends RuntimeException {
        InsufficientStockException(String msg) {
            super(msg);
        }
    }

    static class StockService {
        void reserve(int qty) {
            System.out.println("  reserve: check");
            if (qty > 2)
                throw new InsufficientStockException(
                    "requested " + qty + ", available 2");
        }
    }

    static class OrderService {
        void checkout(int qty) {
            System.out.println(" checkout: start");
            try {
                new StockService().reserve(qty);
            } finally {
                System.out.println(" checkout: finally");
            }
        }
    }

    static class OrderController {
        InsufficientStockException last;
        String create(int qty) {
            System.out.println("create: start");
            try {
                new OrderService().checkout(qty);
                return "201 Created";
            } catch (InsufficientStockException e) {
                System.out.println("create: catch");
                last = e;
                return "409 Conflict";
            }
        }
    }

    public static void main(String[] args) {
        var c = new OrderController();
        System.out.println(c.create(5));
        for (var f : c.last.getStackTrace())
            if (f.getClassName().startsWith("Exc"))
                System.out.println("  at "
                    + f.getMethodName()
                    + ":" + f.getLineNumber());
    }
}
```

```output
create: start
 checkout: start
  reserve: check
 checkout: finally
create: catch
409 Conflict
  at reserve:13
  at checkout:22
  at create:34
  at main:46
```

```notes
13 = "The trace is taken here, at new: it points to where it was born, even when caught 2 frames up."
24 = "Runs before the catch in create: the checkout frame is being discarded."
39 = "HTTP (Hypertext Transfer Protocol) 409: the current state does not accept the request."
```

# Checked, unchecked and the cause

- Error is a JVM problem: I investigate it, I don't handle it. RuntimeException and its children are unchecked. The rest of Exception is checked.
- In a service, I prefer an unchecked domain exception, handled in one central place. Checked ones leak through every layer.
- When I change the type, I pass the original as the cause. Without it, the log loses the Caused by.

## ideia.md

```md
# Who is checked and who isn't
- Everything inherits from `Throwable`. `Error` is a JVM problem: you don't handle it, you investigate it.
- `RuntimeException` and its children are **unchecked**. The rest of `Exception` is **checked**: the compiler forces you to handle or declare it.
- Checked exceptions were made to force handling of an expected failure. Today Spring and modern code prefer unchecked, handled in one central place.
- When you wrap one exception in another, pass the original as the **cause**: `new X("context", e)`.
```

```notes
4 = "Spring translates JDBC's (Java Database Connectivity) SQLException into DataAccessException, unchecked."
```

```panel
kind = "table"
title = "The three branches"
caption = "SQL (Structured Query Language)."
header = ["Type", "Examples", "Compiler forces it?"]
rows = [
  ["unchecked", "`IllegalArgumentException`, `NullPointerException`", "no"],
  ["checked", "`IOException`, `SQLException`, `InterruptedException`", "yes: throws or catch"],
  ["`Error`", "`OutOfMemoryError`, `StackOverflowError`", "no"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Always close: finally and try-with-resources

- finally runs whenever the try ends. It is for cleanup, never for return: it swallows the exception in flight.
- try-with-resources closes each AutoCloseable in reverse order, before the catch.
- If the body and the close both throw, the body's is the main one and the close's becomes suppressed.

## ideia.md

```md
# Always close
- `finally` runs whenever the `try` ends. It is for cleanup, never for `return`: a `return` that leaves it discards the exception on its way up.
- The old way: `close()` in the `finally`. If `close` threw, the 2nd exception replaced the 1st.
- **try-with-resources**: closes each `AutoCloseable` in reverse order, before the `catch`.
- The `close` failure becomes **suppressed** (`getSuppressed()`) and does not erase the main one.
```

```notes
4 = "Reverse order, as in a stack: the statement depends on the connection, so it closes before it."
```

## Boiler.java

```java
public class Boiler {
    static class Valve implements AutoCloseable {
        final String name;
        final boolean sticks;
        Valve(String name, boolean sticks) {
            this.name = name;
            this.sticks = sticks;
            System.out.println("open " + name);
        }
        public void close() {
            System.out.println("close " + name);
            if (sticks) throw new IllegalStateException(
                name + " stuck");
        }
    }

    public static void main(String[] args) {
        try (var steam = new Valve("steam", false);
             var water = new Valve("water", true)) {
            throw new RuntimeException("high pressure");
        } catch (RuntimeException e) {
            System.out.println("catch: "
                + e.getMessage());
            for (Throwable s : e.getSuppressed())
                System.out.println("suppressed: "
                    + s.getMessage());
        }
    }
}
```

```output
open steam
open water
close water
close steam
catch: high pressure
suppressed: water stuck
```

```notes
20 = "Both valves close before the catch sees the exception."
24 = "The water valve's failure did not erase the high pressure."
```

# The proxy decides rollback by type

- @Transactional is a proxy: it only sees the exception that leaves the method. If I catch it and don't rethrow, it commits.
- By default, RuntimeException and Error roll back. A checked one commits, unless I use rollbackFor.
- If an inner @Transactional marks rollback-only and the outer one swallows the exception, the commit blows up with UnexpectedRollbackException.

## ideia.md

```md
# The proxy decides by type
- `@Transactional` is a proxy: it only sees the exception that **leaves** the method.
- Left normally: commit. `RuntimeException` and `Error`: rollback. Checked: **commit**.
- To include the checked one, use `rollbackFor`.
- A `@Transactional` bean called by another joins the same transaction (propagation **REQUIRED**, the default). If the exception leaves the inner proxy, it marks the shared transaction **rollback-only**, and the outer commit becomes a rollback.
```

```notes
4 = "Spring 6.2+ (Boot 3.4+): `@EnableTransactionManagement(rollbackOn = ALL_EXCEPTIONS)` changes the default for the whole application."
```

```panel
kind = "table"
title = "Rollback by default?"
header = ["Type", "Rollback?"]
rows = [
  ["`RuntimeException` and children", "yes"],
  ["checked `Exception`", "no: it commits"],
  ["`Error`", "yes"],
]
```

## incidente-cobranca.log

{{quiz:c4-incident-1}}

## RollbackByType.java

```java
import java.lang.annotation.*;
import java.lang.reflect.*;
import java.util.*;

public class RollbackByType {
    @Retention(RetentionPolicy.RUNTIME)
    @interface Tx {
        Class<? extends Throwable>[] rollbackFor()
            default {};
    }
    static class GatewayDown extends Exception {}

    interface Charges {
        @Tx
        void charge() throws GatewayDown;
        @Tx(rollbackFor = Exception.class)
        void chargeWithRollbackFor() throws GatewayDown;
    }

    static final List<String> database = new ArrayList<>();
    static class Impl implements Charges {
        public void charge() throws GatewayDown {
            database.add("charge 812");
            throw new GatewayDown();
        }
        public void chargeWithRollbackFor()
                throws GatewayDown {
            charge();
        }
    }

    static boolean rollback(Throwable e, Tx cfg) {
        for (var t : cfg.rollbackFor())
            if (t.isInstance(e)) return true;
        return e instanceof RuntimeException
            || e instanceof Error;
    }

    static Charges withTx(Charges target) {
        return (Charges) Proxy.newProxyInstance(
            Charges.class.getClassLoader(),
            new Class<?>[]{Charges.class},
            (p, m, args) -> {
                try {
                    return m.invoke(target, args);
                } catch (InvocationTargetException e) {
                    var ex = e.getCause();
                    var cfg = m.getAnnotation(Tx.class);
                    boolean rb = rollback(ex, cfg);
                    if (rb) database.clear();
                    System.out.println(
                        rb ? "rollback" : "COMMIT");
                    throw ex;
                }
            });
    }

    public static void main(String[] a) {
        var service = withTx(new Impl());
        try { service.charge(); }
        catch (Exception e) { /* caller gets it */ }
        System.out.println("database = " + database);
        database.clear();
        try { service.chargeWithRollbackFor(); }
        catch (Exception e) { /* caller gets it */ }
        System.out.println("database = " + database);
    }
}
```

```output
COMMIT
database = [charge 812]
rollback
database = []
```

```notes
35 = "This is Spring's rule, word for word: RuntimeException and Error."
46 = "The proxy only sees what left the method."
```

# The edge translates: @RestControllerAdvice

- The service throws a domain exception and knows nothing about HTTP. A @RestControllerAdvice translates each type into a status and a body.
- I log once, with the stack trace, at the edge. The client never sees a stack trace.
- ProblemDetail (RFC 9457) is opt-in: out of the box, Boot 3 returns the BasicErrorController JSON.

## ideia.md

```md
# The edge translates
- The service throws a domain exception and knows nothing about HTTP.
- A `@RestControllerAdvice` translates each type into a status and a body.
- The client of a REST (Representational State Transfer) API (Application Programming Interface) never sees a stack trace.
- `ProblemDetail` (RFC, Request for Comments, 9457) is opt-in.
```

```notes
5 = "In Boot 3, with nothing configured, the body is a JSON (JavaScript Object Notation) `{timestamp, status, error, path}`. problem+json only comes if you ask for it."
```

```panel
kind = "table"
title = "Exception to status"
header = ["Exception", "Status"]
rows = [
  ["validation", "400"],
  ["not found", "404"],
  ["stock or state", "409"],
  ["business rule", "422"],
  ["unexpected", "500 (the log goes here)"],
]
```

## incidente-log-triplo.log

{{quiz:c5-incident-1}}

## ErrorHandling.java

```java
import java.net.URI;
import org.springframework.http.HttpStatus;
import org.springframework.http.ProblemDetail;
import org.springframework.web.bind.annotation.*;

public class ErrorHandling {
    static class OutOfStockException
            extends RuntimeException {
        final String product;
        OutOfStockException(String product) {
            super("Insufficient stock for " + product);
            this.product = product;
        }
    }

    @RestControllerAdvice
    static class Advice {
        @ExceptionHandler(OutOfStockException.class)
        ProblemDetail stock(OutOfStockException e) {
            var pd = ProblemDetail.forStatusAndDetail(
                HttpStatus.CONFLICT, e.getMessage());
            pd.setType(URI.create(
                "https://api.shop.com/errors/stock"));
            pd.setProperty("product", e.product);
            return pd;
        }

        @ExceptionHandler(Exception.class)
        ProblemDetail unexpected(Exception e) {
            System.err.println("log.error: " + e);
            return ProblemDetail.forStatusAndDetail(
                HttpStatus.INTERNAL_SERVER_ERROR,
                "Unexpected error");
        }
    }

    public static void main(String[] args) {
        var advice = new Advice();
        var pd = advice.stock(
            new OutOfStockException("MUG"));
        System.out.println(pd.getStatus() + " "
            + pd.getDetail());
        System.out.println(pd.getProperties());
        var error = advice.unexpected(new Exception("x"));
        System.out.println(error.getStatus() + " "
            + error.getDetail());
    }
}
```

```output
409 Insufficient stock for MUG
{product=MUG}
500 Unexpected error
```

```notes
24 = "An RFC 9457 extension: the client reads the field without parsing the message."
29 = "The catch-all is the only log with the stack trace of the whole request."
```

# Deeper: what the interviewer digs into

- A catch of InterruptedException that only logs erases the request to stop. I set the flag again and end the work.
- In async code, the exception needs transport: it vanishes on submit without get and arrives wrapped in CompletableFuture.
- The expensive part is creating the exception (fillInStackTrace), not throwing it. I measure with a profiler before changing anything.

## incidente-desligar.log

{{quiz:c6-incident-1}}

## Async.java

```java
import java.util.concurrent.*;

public class Async {
    public static void main(String[] a) throws Exception {
        var pool = Executors.newFixedThreadPool(1);
        Future<?> f = pool.submit(() -> {
            throw new IllegalStateException("failed");
        });
        System.out.println("1. submit: no warning");
        try {
            f.get();
        } catch (ExecutionException e) {
            System.out.println("2. get: "
                + e.getCause().getMessage());
        }
        pool.shutdown();

        CompletableFuture.supplyAsync(() -> {
            throw new IllegalStateException("quote");
        }).exceptionally(t -> {
            var cause = t.getCause();
            System.out.println("3. got "
                + t.getClass().getSimpleName());
            System.out.println("   cause "
                + cause.getClass().getSimpleName());
            return null;
        }).join();
    }
}
```

```output
1. submit: no warning
2. get: failed
3. got CompletionException
   cause IllegalStateException
```

```notes
11 = "Only get shows the failure, wrapped in ExecutionException: the original is in getCause()."
20 = "It arrives wrapped in CompletionException: unwrap getCause() before testing the type."
```

```panel
kind = "table"
title = "Where the exception goes"
header = ["API", "Goes to", "Trap"]
rows = [
  ["`submit`", "the Future", "nobody calls get: it vanishes"],
  ["`execute`", "the thread's handler", "only shows up on stderr"],
  ["`CompletableFuture`", "CompletionException", "testing the type without unwrapping"],
  ["`@Async` void", "AsyncUncaughtExceptionHandler", "only logs. To react, return CompletableFuture"],
]
```

## incidente-npe.log

{{quiz:c6-incident-2}}
