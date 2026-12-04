+++
title = "Native image, AOT and CRaC"
npc = "Mr. Gervásio Conserva"
hello = [
  "Preserves are made in summer so you can open them fast in winter.",
  "But what went into the jar doesn't change anymore. Too much pepper, you eat it with pepper.",
]
after = "Decide early, serve fast. And check the label on the jar before you seal it."

[techniques.build-time-profiles]
name = "Profiles decided at build"
desc = "With AOT, @Profile and conditions apply as they were at build: build with no profiles, or with the production ones passed to process-aot."

[techniques.reflection-hint]
name = "Reflection hint"
desc = "A type read by reflection outside controller signatures needs @RegisterReflectionForBinding or RuntimeHints, or it vanishes from the native binary."

[techniques.extracted-app-cache]
name = "Cache on the extracted app"
desc = "Boot's AOT cache only applies with the application extracted (jarmode=tools), the same JDK and the same classpath as the training run."
+++

# Two clocks: startup and warm-up

- Startup runs from the process being born to readiness. Warm-up comes after, until the JIT compiles what is hot. First I measure which one hurts.
- Four tools, each cuts one piece: Spring AOT, the JDK AOT cache, CRaC and native image.
- The faster it starts, the more was decided before and the less can change after.

## ideia.md

```md
# Two clocks
- **Startup**: from the process being born to readiness. The **JVM** (Java Virtual Machine) loads classes, Spring builds and creates the beans, opens the pool and the server.
- **Warm-up**: after that, the **JIT** (Just-In-Time) compiles the hot methods. Until then, the p99 stays high.
- Four tools: Spring **AOT** (Ahead-Of-Time), the **JDK** (Java Development Kit) AOT cache, **CRaC** (Coordinated Restore at Checkpoint) and native image.
- **The faster it starts, the more was decided before.**
- I choose by how much of the process's life is startup: a service up for weeks stays on the JVM. A process born and killed per request goes native or snapshot.
```

```notes
4 = "Connections to the database and the web server: no technique cuts those."
```

```panel
kind = "table"
title = "The master's map"
header = ["Technique", "Cuts", "Price"]
rows = [
  ["Spring AOT", "configuration analysis", "closed world"],
  ["JDK AOT cache", "class loading; in 25, part of the warm-up", "training at build, same JDK"],
  ["CRaC", "almost all of startup", "special JDK, Linux only, secrets"],
  ["native image", "startup and warm-up", "slow build, lower peak"],
]
```

## incidente-autoscaling.log

{{quiz:c1-incident-1}}

# Spring AOT: decide at build

- process-aot starts the context at build only up to the definitions and generates the code that registers the beans. The beans are still created at startup.
- Closed world: @Profile and @ConditionalOnProperty apply with the build environment, and become fixed code.
- A value property (URL, timeout) still applies.

## ideia.md

```md
# Decide at build
- `process-aot` starts the context at build only up to the bean definitions, without creating any.
- It generates code that **registers** each definition with a direct supplier (`MyConfig::new`), the **CGLIB** (Code Generation Library) proxies and the hints for GraalVM.
- In native image this code is mandatory. On the JVM, only with `-Dspring.aot.enabled=true`.
- **Closed world**: `@Profile` and `@ConditionalOnProperty` are evaluated with the build environment and become fixed code.
```

```notes
4 = "The gain on the JVM alone is moderate. It usually comes together with the AOT cache or with native."
```

```panel
kind = "flow"
title = "Build and startup"
steps = [
  "Build: scans and evaluates the conditions",
  "Build: generates the registration code",
  "Startup: only runs the ready-made list",
]
```

## ClosedWorld.java

```java
import java.util.List;
import java.util.Set;

public class ClosedWorld {
    // profile null = bean without @Profile
    record Bean(String name, String profile) {}

    static final List<Bean> CODE = List.of(
        new Bean("OrderService", null),
        new Bean("SampleData", "dev"));

    // evaluates the @Profile with the given profiles
    static List<String> evaluate(Set<String> active) {
        return CODE.stream()
            .filter(b -> b.profile() == null
                || active.contains(b.profile()))
            .map(Bean::name).toList();
    }

    public static void main(String[] args) {
        var dev = Set.of("dev");
        System.out.println("no AOT, starts with dev: "
            + evaluate(dev));

        // AOT: the decision becomes code at build
        var generated = evaluate(Set.of());
        System.out.println("build with no profile generates: "
            + generated);
        System.out.println("with AOT, starts with dev: "
            + generated);

        // the build inherited the pipeline's dev profile
        var generated2 = evaluate(dev);
        System.out.println("build with dev generates: "
            + generated2);
        System.out.println("production, no profile: "
            + generated2);
    }
}
```

```output
no AOT, starts with dev: [OrderService, SampleData]
build with no profile generates: [OrderService]
with AOT, starts with dev: [OrderService]
build with dev generates: [OrderService, SampleData]
production, no profile: [OrderService, SampleData]
```

```notes
26 = "The decision becomes code: the build had no profile."
33 = "The real case: the build inherited SPRING_PROFILES_ACTIVE=dev from a test step."
```

## incidente-redis.log

{{quiz:c2-incident-1}}

# Native image: only what the analysis reaches gets in

- native-image compiles to machine code what it reaches from main. Reflection, resources, proxies and serialization need a hint.
- The error only shows up in the binary: CI runs the suite in native mode, and the GraalVM agent finds the missing hints.
- Native wins on startup and memory. The peak of the warmed-up JVM is usually higher.

## ideia.md

```md
# Only what the analysis reaches gets in
- native-image starts from `main` and compiles to machine code everything it reaches. No JVM and no JIT: it starts in a fraction of a second, uses less memory and does not warm up.
- Reflection, resources, proxies and serialization the analysis cannot see: they need a hint.
- Spring AOT generates the hints for beans and controllers. The rest is a `RuntimeHintsRegistrar` with `@ImportRuntimeHints`, or `@RegisterReflectionForBinding`.
- **CI** (Continuous Integration) runs the suite in native mode. The GraalVM agent, on the JVM, finds what is missing.
```

```notes
3 = "A **DTO** (Data Transfer Object) read only inside a method does not appear in any signature."
```

```panel
kind = "table"
title = "The price of native"
header = ["Price", "Detail"]
rows = [
  ["build", "minutes and a lot of memory; development stays on the JVM"],
  ["binary", "one per OS and architecture, no cross-compilation"],
  ["GC and PGO", "Community uses Serial GC. G1 and **PGO** (Profile-Guided Optimization), only in Oracle GraalVM"],
  ["peak", "usually below the warmed-up JVM"],
]
```

## incidente-json-vazio.log

{{quiz:c3-incident-1}}

## Hints.java

```java
import org.springframework.aot.hint.*;
import org.springframework.aot.hint.predicate.*;

public class Hints {
    record ExpressShipping() {}
    record Quote(String zip, double amount) {}

    static class Registrar
            implements RuntimeHintsRegistrar {
        public void registerHints(RuntimeHints h,
                ClassLoader cl) {
            h.resources()
                .registerPattern("tables/shipping-*.csv");
            h.reflection().registerType(
                ExpressShipping.class, MemberCategory
                    .INVOKE_PUBLIC_CONSTRUCTORS);
        }
    }

    public static void main(String[] args) {
        var h = new RuntimeHints();
        new Registrar().registerHints(h, null);
        var res = RuntimeHintsPredicates.resource();
        var ref = RuntimeHintsPredicates.reflection();
        var csv = "tables/shipping-sp.csv";
        System.out.println("resource: "
            + res.forResource(csv).test(h));
        System.out.println("ExpressShipping: "
            + ref.onType(ExpressShipping.class).test(h));
        System.out.println("Quote: "
            + ref.onType(Quote.class).test(h));

        new BindingReflectionHintsRegistrar()
            .registerReflectionHints(h.reflection(),
                Quote.class);
        System.out.println("Quote with binding: "
            + ref.onType(Quote.class).test(h));
    }
}
```

```output
resource: true
ExpressShipping: true
Quote: false
Quote with binding: true
```

```notes
30 = "This test runs in seconds on the JVM. It checks the hint you wrote, it does not discover the one you forgot."
33 = "It is what `@RegisterReflectionForBinding` uses under the hood."
```

# JDK AOT cache: same JVM, classes ready

- The cache keeps, from a training run, the classes read, loaded and linked (in JDK 25, profiles too). The JVM stays the same.
- In Boot: extracted app, training with spring.context.exit=onRefresh, production with -XX:AOTCache.
- It only applies with the same JDK down to the patch and a compatible classpath. Otherwise the JVM starts without it, silently: in staging, AOTMode=on.

## ideia.md

```md
# Same JVM, classes ready
- The AOT cache (Project Leyden) keeps, from a training run, the classes already read, loaded and linked. In JDK 25, method profiles too, so the JIT starts earlier.
- It is not compiled code nor a memory snapshot. The JVM is the same: JIT, every collector, every tool.
- In Boot, with Java 25: I extract the jar, train at build with `-XX:AOTCacheOutput=app.aot -Dspring.context.exit=onRefresh`, and production starts with `-XX:AOTCache=app.aot`, also from the extracted folder: the cache does not work with the fat jar.
- It only applies with the same JDK (down to the patch), the same OS and architecture and a compatible classpath. Otherwise the JVM warns and starts without it.
- In staging, `-XX:AOTMode=on` fails instead of degrading silently.
```

```notes
2 = "**JEP** (JDK Enhancement Proposal) 483 measured Spring PetClinic: from 4.5 s to 2.6 s, 42% less."
4 = "Below Java 25, Boot recommends **CDS** (Class Data Sharing). A bean that connects to the database when born tries to connect during training."
```

```panel
kind = "flow"
title = "From build to production"
caption = "With Buildpacks: `BP_JVM_AOTCACHE_ENABLED=true`."
steps = [
  "Extract the jar",
  "Training: start the context and exit",
  "Production with `-XX:AOTCache`",
]
```

## incidente-patch-jdk.log

{{quiz:c4-incident-1}}

# CRaC and the time to choose

- CRaC writes the memory of a running JVM and restores from there, with JIT. onRefresh comes back cold; jcmd on a warmed-up application comes back hot.
- The snapshot holds everything the JVM read, secrets included. And @Scheduled(fixedRate) fires the missed rounds.
- I choose by how much of the process's life is startup: serverless and scale to zero, native or CRaC; Kubernetes always on, AOT cache.

## ideia.md

```md
# Saving the game
- CRaC writes the memory of a running JVM (with **CRIU**, Checkpoint/Restore In Userspace) and restores from there. It is full HotSpot, with JIT. Linux only, and a JDK with CRaC.
- *Coordinated*: files and sockets close before the checkpoint and reopen after. Spring does this with `Lifecycle.stop` and `start`. A resource of yours needs `SmartLifecycle` or `org.crac.Resource`.
- `onRefresh`: checkpoint in the pipeline, with no traffic. It skips startup, not warm-up.
- `jcmd JDK.checkpoint` on a warmed-up application: comes back hot, at the cost of running traffic at build.
- The snapshot holds everything the JVM read, secrets included.
- Between checkpoint and restore the clock jumps. `@Scheduled(fixedRate)` counts rounds by the clock and runs the ones left behind all at once; `fixedDelay` and `cron` do not pile up.
```

```panel
kind = "table"
title = "Which to choose"
header = ["Scenario", "First choice", "Why"]
rows = [
  ["serverless", "native image", "the cold start becomes latency, and memory becomes cost"],
  ["scale to zero", "native or CRaC", "the 1st request waits for the whole startup"],
  ["Kubernetes always on", "JVM with AOT cache", "keeps JIT and tools"],
  ["long-running, high load", "standard JVM", "peak and diagnostics weigh more"],
  ["CLI or short job", "native image", "lasts less than the warm-up"],
]
```

## armadilha.java

{{quiz:c5-trap-1}}

# Deeper: what the interviewer digs into

- C2 compiles after seeing the real traffic, speculates and deoptimizes if wrong. AOT code cannot bet.
- A checkpoint at onRefresh skips startup, not warm-up. To come back hot, only on demand in a warmed-up JVM.
- AOT does not transform what only exists at runtime, like registerSingleton. The predicates test checks only the hint you wrote.

## jit-vs-aot.md

```md
# Why the JIT wins at peak
- The native AOT compiler generates code that works for any input, without having seen any.
- The JVM's C2 compiles after seeing the real traffic: it inlines the only implementation and cuts the branch that never ran, leaving a cheap guard.
- If the bet fails, the JVM **deoptimizes**: it goes back to interpreting and recompiles with the new profile.
- AOT code has no way back. Oracle GraalVM's PGO narrows the gap.
```

```panel
kind = "table"
title = "C2 and the native compiler"
header = ["", "JVM's C2", "Native compiler"]
rows = [
  ["Sees the real traffic?", "yes", "no"],
  ["Speculates?", "yes", "no"],
  ["Goes back?", "yes, deoptimizes", "no"],
]
```

```panel
kind = "list"
title = "What Spring AOT does not transform"
items = [
  "A bean registered at runtime, with a lambda or `registerSingleton`: at build there is no definition to become code.",
  "So declare a simple `@Bean`, with the most precise type: AOT does not have the instance to discover the real type.",
]
```

## incidente-restore-frio.log

{{quiz:c6-incident-1}}
