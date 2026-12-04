+++
title = "Spring Modulith"
npc = "Vegetable Gardener Filomena Canteiro"
hello = [
  "In winter the garden sleeps, and that is when I mend the fences.",
  "Every bed has its own gate. Whoever jumps the neighbor's fence tramples the seedlings.",
]
after = "A bed fenced in the frost is a bed easy to change in spring."

[techniques.front-door-only]
name = "Front door only"
desc = "From outside the module, use only the base package or a @NamedInterface; verify() flags anyone using an internal subpackage, even with a public class."

[techniques.event-between-modules]
name = "An event instead of the call"
desc = "The module publishes a domain event and does not know who listens: the graph arrow flips and the cycle between modules is gone."

[techniques.publication-registry]
name = "Publication registry"
desc = "Fixes what AFTER_COMMIT loses when the process dies: Modulith writes one row per listener in the order's transaction, and the one left pending is resubmitted."
+++

# A package with a front door

- A module is each direct subpackage of the application package. The base package is the API, and every subpackage is internal, even with a public class.
- What protects it is verify() in a CI test: no internal type from another module, no cycle, only the targets in allowedDependencies.
- Injecting, returning the type or listening to the event also creates an arrow in the graph.

## ideia.md

```md
# A package with a front door
- **Module**: each direct subpackage of the `@SpringBootApplication` package.
- The base package is the **API** (Application Programming Interface). Every subpackage is internal, even with a `public` class.
- Java alone does not protect it. `ApplicationModules.verify()`, in a **CI** (Continuous Integration) test, breaks the build.
- Three rules: no internal type from another module, no cycle, only the targets in `allowedDependencies`.
- A dependency is not just a call: injecting, receiving or returning the type and listening to the event count too.
- `@NamedInterface` opens an official side door, like `inventory :: reservation`.
```

```notes
3 = "`public` is for the module itself to use. Who else may use it is for Modulith to say."
```

```panel
kind = "table"
title = "Who is who"
header = ["Package", "Role"]
rows = [
  ["`com.example.shop.orders`", "module API"],
  ["`orders.internal`", "internal"],
  ["`inventory.reservation` with `@NamedInterface`", "side door"],
  ["`com.example.shop.util`", "becomes a module too"],
]
```

## ModuleCheck.java

```java
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Set;

public class ModuleCheck {
    // application in com.example.shop; no @NamedInterface
    record Use(String from, String to) {}

    static String[] parts(String type) {
        return type.replace("com.example.shop.", "")
            .split("\\.");
    }

    public static void main(String[] args) {
        List<Use> uses = List.of(
            new Use("orders.OrderService",
                "payments.PaymentApi"),
            new Use("orders.OrderService",
                "inventory.internal.ItemRepo"),
            new Use("inventory.internal.Deduction",
                "orders.OrderService"));

        Set<String> arrows = new LinkedHashSet<>();
        for (Use u : uses) {
            String from = parts(u.from())[0];
            String[] target = parts(u.to());
            arrows.add(from + " -> " + target[0]);
            if (target.length > 2) // subpackage
                System.out.println("violation: " + from
                    + " uses internal " + u.to());
            if (arrows.contains(target[0] + " -> " + from))
                System.out.println("cycle: " + from
                    + " <-> " + target[0]);
        }
        System.out.println("arrows: " + arrows);
    }
}
```

```output
violation: orders uses internal inventory.internal.ItemRepo
cycle: inventory <-> orders
arrows: [orders -> payments, orders -> inventory, inventory -> orders]
```

```notes
28 = "A subpackage is internal, whatever the modifier."
31 = "A cycle: neither of the two can be tested or extracted alone."
```

## incidente-ci.log

{{quiz:c1-incident-1}}

# An event instead of the call

- Calling inventory and email directly ties the order to everyone. With publishEvent, the arrow flips: inventory depends on the event type.
- @ApplicationModuleListener runs after the commit, on another thread, in its own transaction (REQUIRES_NEW).
- A transactional listener only receives an event published inside a transaction. Outside one, the event vanishes with no error.

## ideia.md

```md
# Announce instead of calling
- Calling `inventory.deduct()` and `email.confirm()` makes orders know everyone and puts the email in the transaction: if it fails, closing the order fails.
- With `publishEvent(new OrderClosed(...))`, orders does not know who listens. The arrow flips: inventory depends on the event type.
- `@ApplicationModuleListener` is `@Async` + `@Transactional(REQUIRES_NEW)` + `@TransactionalEventListener`. From the inside out: after the commit, on another thread, in its own transaction.
- If the listener fails, the order stays closed.
- The transactional listener waits for the publisher's commit. Published with no open transaction, there is no commit to wait for: the event is discarded, with no error at all.
```

```notes
3 = "Orders only knows the OrderClosed type. Who listens is inventory's problem."
4 = "In AFTER_COMMIT the publisher's transaction has already ended. Since Framework 6.1, with REQUIRED Spring does not even start. That is why Modulith uses REQUIRES_NEW."
```

```panel
kind = "flow"
title = "Closing an order"
steps = [
  "`close()` opens the transaction",
  "`publishEvent`",
  "`COMMIT`",
  "Listener on another thread",
  "The email fails",
]
```

```panel
kind = "table"
title = "I need..."
header = ["I need", "I do"]
rows = [
  ["order data", "carry it in the event"],
  ["an answer right away", "`@NamedInterface`"],
  ["each other all the time", "it is one module"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-lote.log

{{quiz:c2-incident-1}}

# The event logbook

- The registry writes, in the order's transaction, one row per listener. It only completes after success: it is a built-in outbox.
- The guarantee is at least once. Nothing is lost, but nothing resubmits by itself, and the resubmission may repeat: the listener is idempotent.
- Republishing on startup with several replicas duplicates deliveries. The table grows forever without completion-mode.

## ideia.md

```md
# The logbook
- The event publication registry writes, in the same transaction as the order, one row in `event_publication` per transactional listener.
- The row is only completed after the listener succeeds. If the process dies or the listener fails, it stays incomplete.
- The guarantee is **at-least-once**: the resubmission may repeat a listener that already did part of the work. The listener is idempotent.
- Nothing resubmits by itself: the resubmission comes from a scheduled job.
- Once completed, the row stays in the table, with only `completion_date` filled in. `completion-mode` (`delete` or `archive`) is what takes it out.
```

```notes
1 = "Recall the outbox from the Architecture island: here Modulith writes and resubmits for you, with no relay of your own."
3 = "In Boot 3 (Modulith 1.4) there is no status column: incomplete means a null `completion_date`."
5 = "There is also `republish-outstanding-events-on-restart`: each instance, on startup, resubmits the incomplete ones, not knowing what the others are still processing."
```

```panel
kind = "table"
title = "Columns that matter"
header = ["Column", "Holds"]
rows = [
  ["`listener_id`", "which listener must receive it"],
  ["`serialized_event`", "the event"],
  ["`completion_date`", "when it completed"],
  ["`status`", "PUBLISHED, PROCESSING, COMPLETED, FAILED, RESUBMITTED"],
  ["`completion_attempts`", "how many times it tried"],
]
```

## Registry.java

```java
import java.util.*;

public class Registry {
    static class Row {
        final String order, listener;
        String status = "PUBLISHED";
        int attempts;
        Row(String order, String listener) {
            this.order = order;
            this.listener = listener;
        }
    }

    static List<Row> table = new ArrayList<>();
    static boolean emailDown = true;

    static void run(Row r) {
        r.attempts++;
        try {
            if (r.listener.equals("email") && emailDown)
                throw new IllegalStateException("SMTP");
            r.status = "COMPLETED";
        } catch (RuntimeException e) {
            r.status = "FAILED"; // the row stays
        }
    }

    static void close(String order, boolean crashes) {
        // same transaction: order and rows, or nothing
        var rows = List.of(
            new Row(order, "inventory"),
            new Row(order, "email"));
        table.addAll(rows);
        System.out.println("COMMIT " + order);
        if (crashes) {
            System.out.println("process died");
            return;
        }
        rows.forEach(Registry::run);
    }

    static void show() {
        for (var r : table)
            System.out.printf("%s %-9s %-9s att=%d%n",
                r.order, r.listener, r.status,
                r.attempts);
    }

    public static void main(String[] args) {
        close("P-2", false); // the email fails
        close("P-3", true); // dies after the commit
        show();
        System.out.println("-- SMTP back, resubmit --");
        emailDown = false;
        for (var r : table) {
            if (r.status.equals("COMPLETED")) continue;
            run(r);
        }
        show();
    }
}
```

```output
COMMIT P-2
COMMIT P-3
process died
P-2 inventory COMPLETED att=1
P-2 email     FAILED    att=1
P-3 inventory PUBLISHED att=0
P-3 email     PUBLISHED att=0
-- SMTP back, resubmit --
P-2 inventory COMPLETED att=1
P-2 email     COMPLETED att=2
P-3 inventory COMPLETED att=1
P-3 email     COMPLETED att=1
```

```notes
24 = "The row stays. Nobody tries again until the job runs."
33 = "Same transaction: either the order and the rows stay, or nothing does."
```

## incidente-deploy.log

{{quiz:c3-incident-1}}

# Prove the boundary and know when to extract

- A microservice buys independent deploys for teams and charges network, partial failure and eventual consistency. With one or two teams, start modular.
- @ApplicationModuleTest starts only the module. Many @MockitoBean are a sign of coupling: swap them for an event.
- Extracting is mechanical if the module is already isolated. Data is the hard part. A cycle in verify() is a sign not to extract.

## ideia.md

```md
# Start modular
- A microservice buys independent deploys. It charges network, partial failure, eventual consistency and operations per service.
- With one or two teams and the domain still changing, start with a modular monolith.
- The best boundary ruler is the **DDD** (Domain-Driven Design) bounded context. It only shows up after months of product.
- A wrong boundary here means moving a package. Between services, it means migrating data.
- `@ApplicationModuleTest` tests one module. The default mode, `STANDALONE`, starts only it; `DIRECT_DEPENDENCIES` and `ALL_DEPENDENCIES` start the neighbors.
- A bean from another module becomes a `@MockitoBean`. Many mocks are a sign of coupling: swap the call for an event.
```

```panel
kind = "flow"
title = "Extracting a module"
caption = "The data migration is the part you plan separately."
steps = [
  "Isolate: verify() green, its own tables",
  "Externalize the events it consumes",
  "Swap the `@NamedInterface` for an **HTTP** (Hypertext Transfer Protocol) client",
  "Run both and cut over",
]
```

```panel
kind = "table"
title = "Signs"
header = ["Sign", "What to do"]
rows = [
  ["two teams fight over the release", "extraction candidate"],
  ["one module scales 10 times", "measure first: maybe a read replica or cache"],
  ["cycle in verify()", "do not extract"],
]
```

## incidente-teste.log

{{quiz:c4-incident-1}}

# Deeper: what the interviewer digs into

- Adopting in an old monolith: detectViolations() with a versioned baseline, and CI fails only on a new violation.
- @Externalized sends the event to Kafka. It is at-least-once up to the broker, and the consumer deduplicates by the event id.
- Publish a versioned contract, not the internal record. A row stuck in PROCESSING only becomes FAILED with staleness.

## incidente-kafka.log

{{quiz:c5-incident-1}}

## adocao.md

```md
# Adopting in an old monolith
- `detectViolations()` instead of `verify()`, with a versioned baseline. CI fails only on a new violation: the number only goes down.
- A shapeless module starts as `Type.OPEN` and is closed one by one. Never to silence a cycle.
- `detection-strategy=explicitly-annotated` when `util` and `config` are not modules.
- `staleness.processing` marks as FAILED what got stuck in PROCESSING.
```

```notes
1 = "Turning the test off until it is fixed means turning it off forever."
```
