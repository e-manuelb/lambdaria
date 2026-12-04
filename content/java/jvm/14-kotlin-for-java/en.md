+++
title = "Kotlin for those coming from Java"
npc = "Nádia Barqueira"
hello = [
  "I come from Kotlin Island, right next door. Same JVM, same coffee.",
  "Over there the fridge has a lock: the expired jar won't even open. Come see what changes on the crossing.",
]
after = "At the Java boundary, stay suspicious: String? until proven otherwise."

[techniques.nullable-boundary]
name = "String? at the boundary"
desc = "A Java return without annotation is a platform type: declare String? and handle the null right there."

[techniques.entity-without-data-class]
name = "Entity without data class"
desc = "A data class uses the constructor properties; an entity is a plain class with a stable hashCode."

[techniques.dispatcher-io]
name = "Blocking on Dispatchers.IO"
desc = "JDBC or Thread.sleep inside a coroutine holds the thread: move it to withContext(Dispatchers.IO)."
+++

# The null lives in the type

- In Kotlin the null lives in the type: String is never null, String? may be, and the compiler demands that you handle it.
- ?. calls only if there is a value, ?: gives the default, and every !! deserves a question in code review.
- A Java return without annotation is a platform type (String!): at the boundary, I declare String? and handle the null.

## ideia.md

```md
# The compiler demands the null check
- `String` is never null; `String?` may be. In the JVM (Java Virtual Machine) both are `java.lang.String`.
- `?.` calls only if there is a value. `?:` gives the default (accepts `throw` and `return`). The smart cast holds inside the `if`.
- `!!` is "trust me": it throws `NullPointerException`.
- `val` is final. Classes and methods are also final by default (matters in chapter 2). There are no checked exceptions.
- A Java return without annotation is `String!`: declare `String?` at the boundary.
```

```notes
4 = "The IntelliJ converter generates !! wherever the Java was not annotated: review them."
```

```panel
kind = "table"
title = "Java to Kotlin"
caption = "It all becomes plain bytecode: Java sees static methods, getters and equals."
header = ["Java", "Kotlin"]
rows = [
  ["`record`, plus a hand-written `with`", "`data class` with `copy`"],
  ["Chained `if` and `Optional`", "`customer?.address?.city ?: \"unknown\"`"],
  ["Static utility class", "`fun String.maskIban()`"],
  ["Builder", "`Payment(amount = ...)`, named arguments"],
  ["`switch` over sealed", "`when` without `else`"],
]
```

## JavaSide.java

```java
import java.util.Map;
import kotlin.jvm.internal.Intrinsics;

public class JavaSide {
    // Kotlin: data class Customer(val name: String,
    //                             val email: String?)
    record Customer(String name, String email) {}

    // Kotlin: c.email?.substringAfter('@')
    //             ?: "(no email)"
    static String domain(Customer c) {
        String e = c.email();
        if (e == null) return "(no email)";
        return e.substring(e.indexOf('@') + 1);
    }

    // Legacy Java: may return null, nobody warns
    static String emailOf(String u) {
        return Map.of("ana", "ana@acme.pt").get(u);
    }

    public static void main(String[] args) {
        var ana = new Customer("Ana", "ana@acme.pt");
        var bruno = new Customer("Bruno", null);
        System.out.println(domain(ana) + " | "
            + domain(bruno));
        System.out.println("Java accepts it silently: "
            + emailOf("carla"));
        try {
            // what Kotlin generates when storing in a String
            Intrinsics.checkNotNullExpressionValue(
                emailOf("carla"), "emailOf(...)");
        } catch (NullPointerException e) {
            System.out.println("Kotlin at the boundary: "
                + e.getMessage());
        }
    }
}
```

```output
acme.pt | (no email)
Java accepts it silently: null
Kotlin at the boundary: emailOf(...) must not be null
```

```notes
19 = "Map.get returns null and the signature does not warn: to Kotlin this is String!."
31 = "This is what Kotlin generates when storing a String! in a String: it fails at the boundary, not at use."
```

## armadilha.kt

{{quiz:c1-trap-1}}

# Kotlin inside Spring

- Kotlin classes and methods are final, and Spring proxies by inheritance. Final class: the context does not start. Final method: the proxy is created but does not intercept, and the call runs on the proxy itself, with null fields.
- kotlin-spring opens what Spring proxies; kotlin-jpa generates the no-arg constructor Hibernate needs.
- An entity is not a data class. Inject through the constructor with val, not lateinit var with @Autowired.

## ideia.md

```md
# What has to be right
- In Kotlin, classes and methods are `final`. Spring proxies by **inheritance**, with CGLIB (Code Generation Library).
- `kotlin-spring` (allopen) opens the classes and methods with Spring annotations.
- `kotlin-jpa` (no-arg) creates the no-arg constructor that Hibernate asks for in JPA (Java Persistence API).
- An entity is not a `data class`: `equals` and `hashCode` use the constructor properties, including the generated id.
- `jackson-module-kotlin` respects the constructor, defaults and non-null types: Boot registers it on its own. Inject through the constructor with `val`.
```

```notes
5 = "The hashCode changes after save: the entity vanishes from the HashSet it was in."
```

```panel
kind = "list"
title = "build.gradle.kts"
items = [
  "`kotlin(\"plugin.spring\")`",
  "`kotlin(\"plugin.jpa\")`",
  "`implementation(\"com.fasterxml.jackson.module:jackson-module-kotlin\")`",
]
```

## FinalProxy.java

```java
import org.aopalliance.intercept.MethodInterceptor;
import org.springframework.aop.framework.ProxyFactory;

public class FinalProxy {
    static int calls = 0;

    static final class FinalClass {
        void save() {}
    }
    static class FinalMethod {
        final void save() {}
    }
    static class OpenMethod {
        void save() {}
    }

    @SuppressWarnings("unchecked")
    static <T> T proxy(T target) {
        var f = new ProxyFactory(target);
        f.setProxyTargetClass(true); // proxy by inheritance
        f.addAdvice((MethodInterceptor) inv -> {
            calls++; // the @Transactional "BEGIN"
            return inv.proceed();
        });
        return (T) f.getProxy();
    }

    public static void main(String[] args) {
        try {
            proxy(new FinalClass());
        } catch (Exception e) {
            System.out.println("final class: "
                + e.getMessage().split(" of class")[0]);
        }
        proxy(new FinalMethod()).save();
        System.out.println("final method: intercepted "
            + calls + "x");
        calls = 0;
        proxy(new OpenMethod()).save();
        System.out.println("open method: intercepted "
            + calls + "x");
    }
}
```

```output
final class: Could not generate CGLIB subclass
final method: intercepted 0x
open method: intercepted 1x
```

```notes
30 = "The error of whoever forgets the plugin: the context does not start."
35 = "The dangerous one: it starts and does not intercept. With an injected field, it becomes the NullPointerException of the next incident."
```

```panel
kind = "table"
title = "Without the plugin"
header = ["What is final", "Result"]
rows = [
  ["The class", "The context does not start"],
  ["The method", "`@Transactional` and `@Cacheable` ignored; the call runs on the proxy, with null fields"],
]
```

## incidente-transacao.log

{{quiz:c2-incident-1}}

# Coroutines or virtual threads

- A suspend fun only releases the thread at a suspension point. Blocking inside a coroutine holds the dispatcher's thread, and it has few.
- Fix: withContext(Dispatchers.IO), a dispatcher over virtual threads, or a client that suspends.
- Spring MVC with JDBC: virtual threads. WebFlux, Ktor, fan-out with cancellation or Flow: coroutines. The two coexist.

## ideia.md

```md
# Two ways not to wait idle
- A `suspend fun` keeps where it stopped in a hidden `Continuation`.
- The thread is released only at a suspension point (`delay`, a client that suspends), not on any wait.
- Structured concurrency: the scope cancels the children if one fails.
- Virtual thread: the JVM unmounts it from the real thread when it blocks. The code stays blocking, and JDBC (Java Database Connectivity) works.
- The trap: `Thread.sleep` or JDBC inside a coroutine holds the dispatcher's thread.
```

```notes
2 = "To the JVM: Object fetchBalance(String, Continuation). It is plain bytecode."
```

```panel
kind = "table"
title = "Which to choose"
caption = "Java's structured concurrency (StructuredTaskScope) is still in preview."
header = ["Scenario", "Choice"]
rows = [
  ["Spring MVC with JDBC", "Virtual threads (`spring.threads.virtual.enabled=true`)"],
  ["WebFlux, Ktor, fan-out with cancellation", "Coroutines"],
  ["Both", "Dispatcher over `newVirtualThreadPerTaskExecutor().asCoroutineDispatcher()`"],
]
```

## OneThread.java

```java
import java.util.concurrent.*;
import static java.util.concurrent.TimeUnit.MILLISECONDS;

public class OneThread {
    static final int N = 20;
    static final ScheduledThreadPoolExecutor ONE =
        new ScheduledThreadPoolExecutor(1);

    static void nap() {
        try { Thread.sleep(100); }
        catch (InterruptedException e) {}
    }

    static void suspending() throws Exception {
        var done = new CountDownLatch(N);
        for (int i = 0; i < N; i++)
            ONE.execute(() -> ONE.schedule(
                done::countDown, 100, MILLISECONDS));
        done.await();
    }

    static void blocking() throws Exception {
        var done = new CountDownLatch(N);
        for (int i = 0; i < N; i++)
            ONE.execute(() -> {
                nap();
                done.countDown();
            });
        done.await();
    }

    static void virtuals() {
        try (var vt = Executors
                .newVirtualThreadPerTaskExecutor()) {
            for (int i = 0; i < N; i++)
                vt.submit(OneThread::nap);
        }
    }

    interface Task { void run() throws Exception; }

    static void measure(String name, Task t)
            throws Exception {
        long start = System.nanoTime();
        t.run();
        long ms = (System.nanoTime() - start) / 1_000_000;
        System.out.println(name + ": "
            + (ms < 200 ? "< 200 ms" : "> 1500 ms"));
    }

    public static void main(String[] args)
            throws Exception {
        measure("suspending", OneThread::suspending);
        measure("blocking", OneThread::blocking);
        measure("virtual threads", OneThread::virtuals);
        ONE.shutdown();
    }
}
```

```output
suspending: < 200 ms
blocking: > 1500 ms
virtual threads: < 200 ms
```

```notes
17 = "This is what a delay does: it schedules the return and releases the thread."
26 = "This is JDBC inside a coroutine: the only thread is held and the other 19 queue up."
```

```panel
kind = "bars"
title = "20 waits of 100 ms on a single thread"
caption = "Measured on this machine; the example's output only says which side each one lands on."
unit = "ms"
items = [
  { label = "Suspending", value = 100.0, color = "ok", text = "~100 ms" },
  { label = "Blocking", value = 2100.0, color = "erro", text = "~2,100 ms" },
  { label = "Virtual threads", value = 100.0, color = "num", text = "~100 ms" },
]
```

## incidente-webflux.log

{{quiz:c3-incident-1}}

# Deeper: what the interviewer digs into

- A NullPointerException without any !! comes in through three doors: platform type, reflection and lateinit.
- Four locks: String? at the boundary, JSpecify in Java, -Xjsr305=strict and Jackson's Kotlin module.
- Hidden blocking: a thread dump under load, BlockHound in the tests and withTimeout in a structured scope.

## incidente-null.log

{{quiz:c4-incident-1}}

## fechaduras.md

```md
# Four locks, one per door
- **Java boundary without annotation**: declare `String?` and handle it there.
- **Java side**: annotate with JSpecify (`@NullMarked`, `@Nullable`), adopted by Spring Framework 7 and Boot 4.
- **Compiler**: `-Xjsr305=strict`, so the JSR (Java Specification Request) 305 annotation becomes an error, not a warning.
- **Jackson**: register `jackson-module-kotlin`.
```

```notes
4 = "Without it, Java's @Nullable is only a warning and the type stays String!."
```

```panel
kind = "table"
title = "Java calling Kotlin"
header = ["In Kotlin", "In Java"]
rows = [
  ["Top-level function", "Static method of `FileKt`"],
  ["`companion object`", "Static only with `@JvmStatic`"],
  ["Default value", "Overloading only with `@JvmOverloads`"],
  ["Checked exception", "Catchable only with `@Throws`"],
  ["`List`", "Read-only, not immutable: Java can `add` if the list is mutable"],
]
```

```panel
kind = "list"
title = "After moving a blocking call"
items = [
  "`withTimeout` in the structured scope cancels the work when the dependency gets slow.",
  "**BlockHound** in the tests flags a blocking call on a thread that must not block: it catches the next one before production.",
]
```
