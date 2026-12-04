+++
title = "Spring AMQP and RabbitMQ"
npc = "Basket Weaver Hortência"
hello = [
  "I sort the orchard's apples into baskets, one by one.",
  "A rotten apple that goes back into the same basket rots it all afternoon.",
]
after = "Rotten goes to the trouble basket, never back on the pile. And never on the floor."

[techniques.reject-without-requeue]
name = "Reject the permanent error"
desc = "An error that a retry won't fix throws AmqpRejectAndDontRequeueException and leaves the requeue carousel."

[techniques.dead-letter-exchange]
name = "DLX before retry"
desc = "Every business queue gets a dead letter exchange (by policy): rejecting without requeue on a queue with no DLX is discarding."

[techniques.publisher-returns]
name = "Returns beyond the confirm"
desc = "A confirm with ack does not prove there was a queue; publisher returns with mandatory hands back the unroutable message."
+++

# The exception decides the destination

- In AUTO, the container acks after the method; an ordinary exception puts the message back on the queue, and it returns right away.
- A permanent error I reject without requeue with AmqpRejectAndDontRequeueException, and the queue's DLX catches it.
- A quorum queue caps the loop at 20 deliveries, but does not solve it: I still have to classify the error.

## ideia.md

```md
# The container sends the ack
- **AMQP** (Advanced Message Queuing Protocol) is RabbitMQ's protocol. Each `@RabbitListener` becomes a container: threads that consume, convert and call your method.
- The container sends the ack, not you. In **AUTO** mode, it happens after the method returns.
- Ordinary exception: the message **goes back on the queue** and is redelivered right away.
- `AmqpRejectAndDontRequeueException` rejects without requeue: the message goes to the DLQ (dead letter queue) through the queue's DLX (dead letter exchange). With no DLX, the broker discards it.
- A conversion error (broken JSON) is already fatal: rejected without requeue.
```

```notes
3 = "RabbitMQ's autoAck is Spring's NONE: the broker forgets the message as soon as it sends it."
6 = "The ConditionalRejectingErrorHandler treats a conversion error as fatal. The broker knows nothing about JSON."
```

```panel
kind = "table"
title = "The three ack modes"
header = ["Mode", "What happens", "Semantics"]
rows = [
  ["AUTO (default)", "ack after the method; an exception rejects", "at-least-once"],
  ["MANUAL", "you call `basicAck` or `basicReject`; without it, it stays unacked until the channel closes", "you decide"],
  ["NONE", "`autoAck=true`: ack on delivery", "at-most-once"],
]
```

## Carousel.java

```java
public class Carousel {
    static void listener(String cpf) {
        throw new IllegalArgumentException(
            "invalid CPF: " + cpf);
    }

    static void run(String name, boolean requeue,
                    boolean dlx) {
        System.out.println("== " + name);
        for (int n = 1; n <= 4; n++) {
            try {
                listener("000");
                System.out.println("  ack");
                return;
            } catch (RuntimeException e) {
                String s = "  delivery " + n + ": ";
                if (requeue) {
                    System.out.println(s + "back");
                    continue;
                }
                System.out.println(s + "rejected → "
                    + (dlx ? "DLQ" : "discarded"));
                return;
            }
        }
        System.out.println("  ... forever");
    }

    static void quorum(int limit) {
        System.out.println("== quorum, limit " + limit
            + ", with DLX");
        int counter = 0, deliveries = 0;
        while (true) {
            deliveries++;
            try {
                listener("000");
                return;
            } catch (RuntimeException e) {
                if (++counter > limit) {
                    System.out.println("  delivery "
                        + deliveries + ": limit → DLQ");
                    return;
                }
            }
        }
    }

    public static void main(String[] args) {
        run("default: requeue=true", true, false);
        run("AmqpRejectAndDontRequeue + DLX",
              false, true);
        run("retry exhausted, no DLX",
              false, false);
        quorum(20);
    }
}
```

```output
== default: requeue=true
  delivery 1: back
  delivery 2: back
  delivery 3: back
  delivery 4: back
  ... forever
== AmqpRejectAndDontRequeue + DLX
  delivery 1: rejected → DLQ
== retry exhausted, no DLX
  delivery 1: rejected → discarded
== quorum, limit 20, with DLX
  delivery 21: limit → DLQ
```

```notes
18 = "defaultRequeueRejected=true: the message goes back and is delivered again within milliseconds."
39 = "x-delivery-count: only the quorum queue counts and caps it. The classic one never stops."
```

## armadilha.java

{{quiz:c1-trap-1}}

## incidente-carrossel.log

{{quiz:c1-incident-1}}

# Retry, recoverer and DLX

- Boot's retry repeats in memory, within the same delivery, and holds the thread and its prefetch.
- Once the retry is exhausted, the default recoverer rejects without requeue: with a DLX it goes to the DLQ, without one the message is gone.
- The DLX goes by policy on every business queue, because an existing queue does not change its arguments.

## ideia.md

```md
# Retry repeats within the same delivery
- `retry.enabled=true` adds an **in-memory** retry: it repeats the call within the same delivery, with the message unacked. The broker sees one long delivery.
- While it waits, the thread sleeps, and the messages in its prefetch wait with it.
- Exhausted? The default **recoverer** logs "Retries exhausted" and rejects without requeue: with a DLX it goes to the DLQ; with no DLX it is **gone**.
- `RepublishMessageRecoverer` republishes to an error exchange, with the stack trace, and acks the original. You lose the native DLX.
- Classify: a permanent error goes straight to `AmqpRejectAndDontRequeueException`. Only a transient one gets retries.
- The DLX comes in as a queue argument, which only applies at creation, or as a **policy** on the broker, which also applies to an existing queue.
```

```notes
2 = "Boot 4: `max-retries=3` means 3 retries, 4 calls. In Boot 3, `max-attempts=3` meant 3 calls."
```

```panel
kind = "flow"
title = "One delivery, four calls (multiplier=2; default 1.0)"
steps = [
  "failure",
  "wait 1 s",
  "failure",
  ["wait 2 s"],
  "failure",
  ["wait 4 s"],
  "failure",
  "RejectAndDontRequeueRecoverer",
  "reject without requeue",
]
```

## RetryInDelivery.java

```java
public class RetryInDelivery {
    static int calls;

    // true if processed; the transient one passes on call 3
    static boolean listener(boolean isTransient) {
        calls++;
        return isTransient && calls >= 3;
    }

    static void deliver(String name, boolean isTransient,
                        boolean dlx) {
        System.out.println("== retry, " + name);
        calls = 0;
        boolean ok = false;
        // 1 call + max-retries=3, in the SAME delivery
        for (int t = 1; t <= 4 && !ok; t++) {
            ok = listener(isTransient);
            // with multiplier=2: sleeps 1 s, 2 s, 4 s
            // (default 1.0), message unacked
        }
        System.out.println("  broker deliveries: 1,"
            + " listener calls: " + calls);
        if (ok) {
            System.out.println("  ack: leaves the queue");
            return;
        }
        // RejectAndDontRequeueRecoverer
        System.out.println("  reject without requeue → "
            + (dlx ? "DLQ" : "discarded"));
    }

    public static void main(String[] args) {
        deliver("with DLX, permanent", false, true);
        deliver("no DLX, permanent", false, false);
        deliver("transient error", true, true);
    }
}
```

```output
== retry, with DLX, permanent
  broker deliveries: 1, listener calls: 4
  reject without requeue → DLQ
== retry, no DLX, permanent
  broker deliveries: 1, listener calls: 4
  reject without requeue → discarded
== retry, transient error
  broker deliveries: 1, listener calls: 3
  ack: leaves the queue
```

```notes
16 = "Same delivery: the broker does not see the attempts."
28 = "Boot's default recoverer: once the retry is exhausted, it rejects without requeue."
```

## incidente-precondition.log

{{quiz:c2-incident-1}}

# Publish with a guarantee

- convertAndSend returns void: without confirms, a broker crash right after loses the message with no exception.
- The confirm says the broker took over the message. With no route, it also gets an ack and is gone: only the return, with mandatory, warns you.
- A confirm is not a database commit: the dual write is solved with an outbox and an idempotent consumer.

## ideia.md

```md
# What the publisher confirm guarantees
- `convertAndSend` returns `void` and waits for nothing: the broker goes down right after, and the message is lost with no exception.
- The default **converter** only handles String, `byte[]` and `Serializable`. Declare a `JacksonJsonMessageConverter`: Boot wires it into the template and the listeners.
- **Confirm**: the broker took over the message (wrote it to disk; on a quorum queue, the quorum accepted it).
- With no route, the message also gets an ack and is gone. Only the **return** warns you, with `publisher-returns` and mandatory.
- A confirm is not a database commit. Saving and publishing are two writes (**dual write**): the application can crash between them. For both sides, an **outbox**.
```

```notes
3 = "The `SimpleMessageConverter` uses Java serialization: only an identical Java class can read it."
```

```panel
kind = "table"
title = "The confirm's ack guarantees"
header = ["The broker stored it", "There was a queue", "The consumer processed it", "The database committed"]
rows = [
  ["yes", "no, without returns", "no", "no"],
]
```

## PublisherConfirm.java

```java
import java.util.*;

public class PublisherConfirm {
    static Map<String, String> bindings =
        Map.of("order.paid", "charges");
    static Map<String, Integer> queues = new HashMap<>();

    // what the producer finds out, in order
    static List<String> publish(String key,
                                boolean mandatory) {
        var notices = new ArrayList<String>();
        String queue = bindings.get(key);
        if (queue != null)
            queues.merge(queue, 1, Integer::sum);
        else if (mandatory)
            notices.add("return: NO_ROUTE");
        notices.add("confirm ack");
        return notices;
    }

    static void show(String key, boolean mandatory) {
        var notices = publish(key, mandatory);
        System.out.println(key + ", mandatory="
            + mandatory + " -> "
            + String.join(", ", notices));
    }

    public static void main(String[] args) {
        show("order.paid", false);
        show("order.paid.v2", false);
        show("order.paid.v2", true);
        System.out.println("queue charges: "
            + queues.get("charges"));
    }
}
```

```output
order.paid, mandatory=false -> confirm ack
order.paid.v2, mandatory=false -> confirm ack
order.paid.v2, mandatory=true -> return: NO_ROUTE, confirm ack
queue charges: 1
```

```notes
16 = "The return comes before the confirm: only it says no queue received the message."
17 = "Route or no route, the broker confirms. The ack does not say there was a queue."
```

```panel
kind = "list"
title = "The same, in application.yaml"
items = [
  "`spring.rabbitmq.publisher-confirm-type: correlated`",
  "`spring.rabbitmq.publisher-returns: true` (also turns on the template's `mandatory`)",
]
```

## incidente-v2.log

{{quiz:c3-incident-1}}

# Scale without stalling

- I scale with concurrency and instances, and tune the prefetch to how long a task takes.
- What I lose is processing order; if it matters, I use single active consumer or queues per key.

## ideia.md

```md
# Concurrency, prefetch and order
- Each container has `concurrency` consumers, one per thread (default 1), up to `max-concurrency`. On the listener: `concurrency = "3-10"`.
- **Prefetch**: how many unacked messages each consumer holds. Spring AMQP default: 250.
- More than one consumer on the queue loses **order**, and retry shuffles it too. If it matters: **single active consumer**, or queues per key.
- The in-memory retry holds the thread and its prefetch.
```

```notes
3 = "Good for millisecond messages. For a PDF that takes minutes, one consumer ends up with hundreds while the other sits idle."
```

## Prefetch.java

```java
public class Prefetch {
    static int[] tasks = new int[20];   // seconds

    static void report(String name, int[] c) {
        System.out.println(name + ": c1 = " + c[0]
            + " s, c2 = " + c[1] + " s, done at "
            + Math.max(c[0], c[1]) + " s");
    }

    public static void main(String[] args) {
        for (int i = 0; i < 20; i++)
            tasks[i] = i % 2 == 0 ? 1 : 30;

        // high prefetch: the broker deals round-robin
        int[] high = new int[2];
        for (int i = 0; i < 20; i++)
            high[i % 2] += tasks[i];
        report("prefetch 250", high);

        // prefetch 1: the next goes to whoever finishes first
        int[] one = new int[2];
        for (int t : tasks)
            one[one[0] <= one[1] ? 0 : 1] += t;
        report("prefetch 1  ", one);
    }
}
```

```output
prefetch 250: c1 = 10 s, c2 = 300 s, done at 300 s
prefetch 1  : c1 = 156 s, c2 = 154 s, done at 156 s
```

```notes
17 = "Round-robin gave every slow task to c2. c1 sits idle after 10 s."
23 = "Prefetch 1: the next one only arrives after an ack. Whoever finishes first gets more."
```

```panel
kind = "bars"
title = "Total time, 2 consumers, 20 tasks"
caption = "Memory per instance is concurrency × prefetch × message size."
unit = "s"
items = [
  { label = "prefetch 250", value = 300.0, color = "erro", text = "300 s" },
  { label = "prefetch 1", value = 156.0, color = "ok", text = "156 s" },
]
```

# Deeper: what the interviewer digs into

- A long wait leaves the application: a retry queue with TTL and a DLX pointing back, and x-death counts the rounds.
- Batched confirms: I publish everything, keep the CorrelationData and wait once, instead of one get() per message.
- In RabbitMQ 4.3, only basic.reject counts toward the quorum queue limit; a nack with requeue lets the loop through.

## retry-no-broker.md

```md
# A long wait leaves the application
- Queue `charges.retry` **with no consumer**, with `x-message-ttl` and a DLX pointing back to the main exchange.
- The `x-death` header counts the rounds and decides when to go to the final DLQ. The thread stays free.
- End-to-end error design: **classify**; DLX by policy on every business queue; DLQ with an owner, alerting and replay; listener idempotent by business id.
- Stateful retry (`stateless=false`): hands back to the broker between attempts and counts by `messageId`. Useful when there is a transaction to roll back.
- On a quorum queue, the 20-delivery limit reads `x-delivery-count`. Since RabbitMQ 4.3, only a delivery's `basic.reject` adds to it; a `basic.nack` with requeue goes back without counting.
```

```panel
kind = "flow"
title = "Retry queue with TTL"
steps = [
  "charges.order-paid",
  "reject without requeue",
  "charges.retry",
  "TTL expires",
  "x-death ≥ N",
]
```

## BatchConfirm.java

```java
import java.util.*;

public class BatchConfirm {
    static final int RTT = 5; // ms until the confirm

    record Confirm(String id, boolean ack) {}

    // the broker refuses (nack) P-250
    static Confirm broker(String id) {
        return new Confirm(id, !id.equals("P-250"));
    }

    public static void main(String[] args) {
        int t = 0;
        for (int i = 1; i <= 500; i++) {
            broker("P-" + i);
            t += RTT;      // get(): waits for each confirm
        }
        System.out.println("one by one: " + t + " ms");

        var pending = new ArrayList<Confirm>();
        for (int i = 1; i <= 500; i++)
            pending.add(broker("P-" + i));
        var nack = pending.stream()
            .filter(c -> !c.ack())
            .map(Confirm::id).toList();
        // one wait for the whole batch
        System.out.println("batched: " + RTT
            + " ms, nack: " + nack);
    }
}
```

```output
one by one: 2500 ms
batched: 5 ms, nack: [P-250]
```

```notes
17 = "Waiting for each confirm serializes publishing into round trips to the broker. Simulated clock, 5 ms per confirm."
25 = "The CorrelationData with the orderId says which message to resend."
```

```panel
kind = "text"
title = "What about channel transactions?"
lines = [
  "`channelTransacted=true` also guarantees the publish, but each commit waits for the broker. And the protocol forbids the same channel in transactional mode and in confirm mode.",
]
```

## incidente-nack.log

{{quiz:c5-incident-1}}
