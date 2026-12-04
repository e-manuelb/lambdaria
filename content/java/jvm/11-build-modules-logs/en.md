+++
title = "Build, modules and logs"
npc = "Mr. Tomé of the Storeroom"
hello = [
  "Three contractors, three screw models, one single shelf.",
  "And whoever writes in the logbook without the order number writes nothing. Sit down.",
]
after = "Check the tree before you blame the factory. And always log with {}."

[techniques.version-mediation]
name = "Version mediation"
desc = "Maven picks the nearest (tie: the 1st declared), Gradle the highest; pin it with a BOM or strictly and check the tree."

[techniques.parameterized-log]
name = "Log with {}"
desc = "Use log.debug(\"order {}\", o): the message is built only if the level is enabled."

[techniques.mdc-across-threads]
name = "MDC across threads"
desc = "The MDC is per thread: copy the context to @Async with a TaskDecorator and clear it in finally."
+++

# One version on the shelf

- Each library brings its own, and only one version of each goes on the classpath.
- Maven: the nearest declaration wins, and on a tie the one declared first. Gradle: the highest requested version wins.
- Neither checks compatibility: it breaks at run time (NoSuchMethodError), not at compile time.

## ideia.md

```md
# One version on the shelf
- Mr. Tomé keeps **one** screw model, even with three contractors asking for different ones. A build is the same.
- Each library brings its own (the **transitive** ones). A payments SDK (Software Development Kit) asks for json-lib 2.0; the reports one, for 1.2.
- Only **one** goes on the classpath.
- **Maven**: the declaration nearest the project wins. On a tie, the one declared first wins.
- **Gradle**: the highest requested version wins, regardless of order or depth.
- Neither checks whether the winner works for everyone. It breaks **at run time**: `NoSuchMethodError`.
```

```notes
7 = "Compiled against 2.0, running with 1.2: the method exists in your editor, not in the jar you shipped."
```

```panel
kind = "table"
title = "Who wins, and the risk"
header = ["Rule", "Risk"]
rows = [
  ["**Maven**: the nearest; on a tie, the 1st declared", "Downgrading the version just because of the order in the pom"],
  ["**Gradle**: the highest requested", "Upgrading to a version that breaks whoever asked for the lower one"],
]
```

## Mediation.java

```java
import java.util.*;

public class Mediation {
    // who asks for json-lib, and at what depth
    record Request(String who, int depth, String v) {}

    // Maven: nearest wins; on a tie, the 1st
    static String maven(List<Request> rs) {
        Request winner = rs.get(0);
        for (Request r : rs)
            if (r.depth() < winner.depth()) winner = r;
        return winner.v();
    }

    // Gradle: the highest requested version wins
    static String gradle(List<Request> rs) {
        Comparator<Request> byVersion = Comparator
            .comparing(r -> Double.valueOf(r.v()));
        return Collections.max(rs, byVersion).v();
    }

    static void scenario(String name, Request... rs) {
        var l = List.of(rs);
        System.out.printf("%-20s Maven %s | Gradle %s%n",
            name, maven(l), gradle(l));
    }

    public static void main(String[] args) {
        var sdk = new Request("payments-sdk", 2, "2.0");
        var rep = new Request("reports", 2, "1.2");
        var me = new Request("the project", 1, "1.8");
        scenario("sdk first", sdk, rep);
        scenario("reports first", rep, sdk);
        scenario("direct 1.8", sdk, rep, me);
    }
}
```

```output
sdk first            Maven 2.0 | Gradle 2.0
reports first        Maven 1.2 | Gradle 2.0
direct 1.8           Maven 1.8 | Gradle 2.0
```

```notes
11 = "Strict `<`: on a tie the first one stays, as in Maven."
34 = "In Gradle, a declared version is just a minimum: 1.8 becomes 1.8 -> 2.0."
```

```panel
kind = "text"
title = "The real mvn dependency:tree -Dverbose"
caption = "Real mediation, with the group left out. Look for \"omitted for conflict\"."
lines = [
  "`orders:1.0`",
  "`+- reports:1.0:compile`",
  "`|  \\- json-lib:1.2:compile`",
  "`+- payments-sdk:1.0:compile`",
  "`|  \\- (json-lib:2.0:compile - omitted for conflict with 1.2)`",
  "`\\- notifications-client:1.0:compile`",
  "`   \\- http-core:1.0 > (json-lib:1.5 - omitted for conflict with 1.2)`",
]
```

# Own the version and find the culprit

- Diagnosis in steps: who has the class, dependency:tree -Dverbose or dependencyInsight, read the "omitted for conflict", fix it and stop it from coming back.
- dependencyManagement and a BOM rewrite the version wherever it appears, without adding a dependency.
- Enforcer and failOnVersionConflict turn a conflict into a build error, not a night on call.

## ideia.md

```md
# Own the version
- **dependencyManagement** rewrites the version wherever it appears. It adds nothing.
- A **BOM** (Bill of Materials) is a pom with versions only. The Spring Boot parent already is one: that is why the starter comes without a version.
- In Gradle: `platform(bom)` imports the BOM; `strictly` pins it, even downward.
- The **Enforcer** (`requireUpperBoundDeps`) and `failOnVersionConflict` make the conflict break the build.
- Fixed it? Only the tree confirms it.
```

```notes
3 = "Amazon's BOM aligns s3, sqs and dynamodb on one version: import it with scope import."
4 = "Without strictly, a Gradle version is a minimum and the highest one keeps winning."
```

```panel
kind = "list"
title = "Who brought this version?"
items = [
  "`mvn dependency:tree -Dverbose -Dincludes=group:artifact`",
  "`gradle dependencyInsight --dependency json-lib --configuration runtimeClasspath`",
  "In Gradle: `platform(...)`, `strictly(\"2.0\")` and `resolutionStrategy.failOnVersionConflict()`.",
]
```

## incidente-sdk.log

{{quiz:c2-incident-1}}

## PinVersion.java

```java
import java.util.*;

public class PinVersion {
    record Request(String who, int depth, String v) {}

    // Maven with no rule: nearest wins; on a tie, the 1st
    static String maven(List<Request> rs) {
        Request winner = rs.get(0);
        for (Request r : rs)
            if (r.depth() < winner.depth()) winner = r;
        return winner.v();
    }

    // dependencyManagement: ignores order and depth
    static String resolve(List<Request> rs,
                          Map<String, String> managed) {
        return managed.getOrDefault("json-lib", maven(rs));
    }

    // Enforcer: nobody may ask for more than the pick
    static String enforcer(List<Request> rs, String v) {
        for (Request r : rs)
            if (r.v().compareTo(v) > 0)
                return "FAIL " + r.who() + " asks for "
                    + r.v() + ", got " + v;
        return "ok";
    }

    public static void main(String[] args) {
        var rep = new Request("reports", 2, "1.2");
        var sdk = new Request("payments-sdk", 2, "2.0");
        var rs = List.of(rep, sdk);
        String loose = resolve(rs, Map.of());
        System.out.println("no rule: " + loose);
        System.out.println("managed 2.0: "
            + resolve(rs, Map.of("json-lib", "2.0")));
        System.out.println("enforcer: "
            + enforcer(rs, loose));
    }
}
```

```output
no rule: 1.2
managed 2.0: 2.0
enforcer: FAIL payments-sdk asks for 2.0, got 1.2
```

```notes
15 = "The explicit rule ignores order and depth: that is dependencyManagement."
23 = "The Enforcer compares the pick with what each one asked for: whoever asked for more breaks the build."
```

# What the module hides

- A module declares requires (what it depends on), exports (what it shows) and opens (what it opens to reflection).
- A Spring Boot service runs on the classpath, in the unnamed module, and almost never writes a module-info.
- The effect you feel is JDK 17 closing the internals: InaccessibleObjectException calls for a new library, --add-opens is a stopgap.

## ideia.md

```md
# Rooms and buildings
- A package groups classes. Before Java 9, every `public` class of any jar was accessible, even the internal ones.
- A module (`module-info.java`) is the building with a front desk: **requires** (what it depends on), **exports** (what it shows), **opens** (what it opens to reflection).
- The JDK (Java Development Kit) is modular since 9: `java.base`, `java.sql`.
- JPMS (Java Platform Module System) barely shows up in Spring Boot: the service runs on the classpath.
- What you feel is JDK 17 having closed the internals (JEP, JDK Enhancement Proposal, number 403).
```

```notes
4 = "Because it is modular, `jlink` builds a runtime with only the modules the app uses."
```

```panel
kind = "table"
title = "module-info in 3 words"
header = ["Word", "Example (br.com.store.pix)", "Effect"]
rows = [
  ["requires", "`requires java.net.http;`", "Depends on that module"],
  ["exports", "`exports br.com.store.pix.api;`", "Others use that package"],
  ["opens", "`opens br.com.store.pix.api.dto;`", "Opens reflection only there"],
]
```

## ModulesInPractice.java

```java
import java.lang.reflect.Field;

public class ModulesInPractice {
    public static void main(String[] args)
            throws Exception {
        // 1) every class lives in a module
        System.out.println("String: "
            + String.class.getModule());
        var mine = ModulesInPractice.class.getModule();
        System.out.println("this class: "
            + (mine.isNamed() ? mine.getName()
                              : "unnamed module"));

        // 2) the module declares what it exports
        Module base = String.class.getModule();
        System.out.println("exports java.lang? "
            + base.isExported("java.lang"));
        System.out.println("exports jdk.internal.misc? "
            + base.isExported("jdk.internal.misc"));

        // 3) strong encapsulation (JDK 17+)
        Field value = String.class
            .getDeclaredField("value");
        try {
            value.setAccessible(true);
            System.out.println("opened (it should not)");
        } catch (RuntimeException e) {
            System.out.println("setAccessible -> "
                + e.getClass().getSimpleName());
        }
    }
}
```

```output
String: module java.base
this class: unnamed module
exports java.lang? true
exports jdk.internal.misc? false
setAccessible -> InaccessibleObjectException
```

```notes
12 = "Your code on the classpath lands here: the case of almost every Spring Boot service."
25 = "Finding the field works; opening it does not. Only the package owner (`java.base`) opens it with `opens`. From outside, only the `--add-opens` flag, a patch."
```

## incidente-jdk17.log

{{quiz:c3-incident-1}}

# Cheap, useful logs

- SLF4J is the facade: code and libraries depend on it, and the backend (Logback or Log4j2) comes from the classpath.
- With {}, the message is built only if the level is enabled. With +, toString() always runs.
- The exception goes last, without {}. No personal data in the log.

## ideia.md

```md
# Facade, level and argument
- **SLF4J** (Simple Logging Facade for Java) is the facade. The code calls it; the backend (Logback, Boot's default, or Log4j2) comes from the classpath.
- That is why a library never imposes a backend. Extra point: in Log4Shell, switching backend without touching the code mattered.
- `log.debug("order {}", o)` builds the message only with the level enabled. With `+`, `toString()` always runs.
- The exception goes **last**, without `{}`: that way the stack trace is printed.
- Never an ID document, token or card: logs are personal data under the LGPD (Brazil's General Data Protection Law).
```

```panel
kind = "table"
title = "Which level to use"
header = ["Level", "When"]
rows = [
  ["ERROR", "Someone needs to act"],
  ["WARN", "Abnormal, but handled"],
  ["INFO", "Business event"],
  ["DEBUG", "Only to investigate"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## Parameterized.java

```java
import java.util.function.Supplier;

public class Parameterized {
    static int work = 0;
    static final boolean DEBUG = false; // off

    static void debug(String msg) {
        if (DEBUG) System.out.println(msg);
    }

    static void debug(String template, Supplier<Object> s) {
        if (DEBUG)
            System.out.println(template.replace("{}",
                String.valueOf(s.get())));
    }

    // picture the toString() of a huge entity
    static String expensiveSummary() {
        work++;
        return "Order{items=...}";
    }

    public static void main(String[] args) {
        debug("detail: " + expensiveSummary());
        System.out.println("concatenation with DEBUG"
            + " off: work done = " + work);

        work = 0;
        debug("detail: {}", Parameterized::expensiveSummary);
        System.out.println("parameterized with DEBUG"
            + " off: work done = " + work);
    }
}
```

```output
concatenation with DEBUG off: work done = 1
parameterized with DEBUG off: work done = 0
```

```notes
11 = "In SLF4J 2: `log.atDebug().addArgument(() -> o.toString()).log(\"order {}\")`."
```

# The context goes along

- The MDC is a map in a ThreadLocal: each thread has its own, and every line of that thread prints it.
- A filter puts the requestId in and removes it in finally. @Async needs a TaskDecorator, and clear keeps context from leaking in the pool.
- In production: JSON logs, with traceId in the MDC, no sensitive data.

## ideia.md

```md
# The context is per thread
- **MDC** (Mapped Diagnostic Context) is a map in a `ThreadLocal`.
- A filter puts the `requestId` in at the start and removes it in `finally`: the thread goes back to Tomcat's pool.
- `@Async` runs on another thread: the `TaskDecorator` copies the map on the way and restores it there.
- Without `clear`, one request's context leaks into the next: worse than empty.
- In production, log in **JSON** (JavaScript Object Notation) with `logging.structured.format.console` (Boot 3.4+). Micrometer Tracing already puts the `traceId` in the MDC.
```

```notes
5 = "A pool thread is reused: without clear, the next request inherits this one's requestId."
6 = "Between services it travels in the traceparent header: a topic for the observability region."
```

```panel
kind = "flow"
title = "One request"
steps = [
  "filter: put",
  "controller",
  "service",
  "@Async",
  "finally: remove",
]
```

## incidente-async.log

{{quiz:c5-incident-1}}

## LogWithContext.java

```java
import java.util.*;
import java.util.concurrent.*;

public class LogWithContext {
    // SLF4J's MDC is this: one map per thread
    static final ThreadLocal<Map<String, String>> MDC =
        ThreadLocal.withInitial(HashMap::new);

    static void log(String msg) {
        System.out.printf("[%s] [orderId=%s] %s%n",
            Thread.currentThread().getName(),
            MDC.get().getOrDefault("orderId", "-"), msg);
    }

    public static void main(String[] args)
            throws Exception {
        Thread.currentThread().setName("exec-1");
        MDC.get().put("orderId", "ORD-1042");
        log("order received");

        var pool = Executors.newSingleThreadExecutor(
            r -> new Thread(r, "pool-shipping-1"));
        // 1) another thread: the context did not come
        pool.submit(() -> log("calculating shipping")).get();

        // 2) copy when creating the task, restore inside
        var copy = new HashMap<>(MDC.get());
        pool.submit(() -> {
            MDC.get().putAll(copy);
            try { log("calculating shipping"); }
            finally { MDC.get().clear(); }
        }).get();
        pool.shutdown();
    }
}
```

```output
[exec-1] [orderId=ORD-1042] order received
[pool-shipping-1] [orderId=-] calculating shipping
[pool-shipping-1] [orderId=ORD-1042] calculating shipping
```

```notes
6 = "This is what SLF4J's MDC is on the inside."
29 = "This is exactly what Spring's TaskDecorator does."
```

```panel
kind = "text"
title = "The real TaskDecorator"
caption = "Copies on the caller's thread, restores on the pool's."
lines = [
  "`return task -> {`",
  "`  var ctx = MDC.getCopyOfContextMap();`",
  "`  return () -> {`",
  "`    if (ctx != null) MDC.setContextMap(ctx);`",
  "`    try { task.run(); }`",
  "`    finally { MDC.clear(); }`",
  "`  };`",
  "`};`",
]
```

# Going deeper: a CVE on Friday night

- Inventory before the fix: an SBOM on every build, in a place that answers "who has version X?".
- Scanner in CI and on the image too. Forcing the transitive one depends on inheriting the parent or importing the BOM.
- Build once and promote the same digest: what was scanned is what runs.

## sbom.md

```md
# Inventory before the fix
- Every build generates an **SBOM** (Software Bill of Materials) in CycloneDX and sends it to Dependency-Track.
- Boot 3.3+ also serves the SBOM in the Actuator, at `/sbom`.
- Scanner in **CI** (Continuous Integration) and on the image too, with Trivy.
- Renovate or Dependabot open the update PR.
- A tag is a nickname and can come to point at another image. The **digest** is the content hash: it does not change. A rebuild of the same commit can produce another binary.
```

```notes
4 = "An OS package comes from the base image: no pom scanner sees it."
```

## ticket-log4shell.txt

{{quiz:c6-incident-1}}

## incidente-propriedade.log

{{quiz:c6-incident-2}}
