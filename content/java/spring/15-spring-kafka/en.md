+++
title = "Spring Kafka in depth"
npc = "Grape Picker Leonor"
hello = [
  "Every row of vines has a number, and I note down how far I've picked.",
  "Noting it before picking skips grapes. Noting it only at the end means picking again.",
]
after = "Note it down once the basket is full, and make the harvest safe to repeat."

[techniques.ack-after-effect]
name = "Ack after the effect"
desc = "Commit the offset only after the effect: at worst it repeats (at-least-once); committing before can skip a record."

[techniques.blocking-retry]
name = "Blocking retry for state"
desc = "State events of the same entity use the DefaultErrorHandler, which holds the partition; @RetryableTopic breaks the order."

[techniques.safe-deserializer]
name = "Wrap the deserializer"
desc = "ErrorHandlingDeserializer with Jackson as the delegate: invalid bytes become a record with an error, which the DefaultErrorHandler with DeadLetterPublishingRecoverer sends to the DLT."
+++

# When the offset moves

- The committed offset is the next one to read: processed and not committed comes back, committed and not processed vanishes.
- Spring commits by AckMode, and the default BATCH commits only after the poll() batch, up to 500 records.
- No mode closes the window between the effect and the commit: the consumer must be idempotent, and the ack comes after the effect.

## ideia.md

```md
# When the offset moves
- The group's committed offset is the **next one to read**. Whoever takes over the partition (crash, rebalance, deploy) starts from there.
- Spring turns off the client's auto commit and commits by itself, by **AckMode**. The default, **BATCH**, commits after processing the whole `poll()` batch.
- Processed and not committed **comes back**. Committed and not processed **vanishes**.
- No mode removes the duplicate: between the effect and the commit there is a window. The consumer must be idempotent.
```

```notes
3 = "The bookmark only moves at the end of the chapter: up to 500 records (`max.poll.records`)."
```

```panel
kind = "table"
title = "AckMode"
caption = "TIME, COUNT and COUNT_TIME commit the pending ones by time or by count."
header = ["Mode", "When it commits", "If it dies midway"]
rows = [
  ["BATCH (default)", "after the `poll()` batch", "up to 500 records come back"],
  ["RECORD", "after each record", "the current record comes back"],
  ["MANUAL", "`acknowledge()` in the method; the commit goes out at the end of the batch", "like BATCH"],
  ["MANUAL_IMMEDIATE", "`acknowledge()` commits right away", "like RECORD, if the ack comes after the effect"],
]
```

## Offsets.java

```java
import java.util.ArrayList;
import java.util.List;

public class Offsets {
    enum Mode { BATCH, RECORD, ACK_BEFORE }

    static void run(Mode m, boolean afterEffect) {
        int[] done = new int[6];   // offsets 0..5
        int ok = 0;                // committed offset
        for (int n = 0; n < 6; n++) {
            if (m == Mode.ACK_BEFORE) ok = n + 1;
            if (n == 3 && !afterEffect)
                break;             // SIGKILL
            done[n]++;             // the charge
            if (n == 3) break;     // before the commit
            if (m == Mode.RECORD) ok = n + 1;
        }
        // BATCH would only commit at the batch end.
        // Another consumer takes over at the committed one:
        for (int n = ok; n < 6; n++) done[n]++;
        List<Integer> dup = new ArrayList<>();
        List<Integer> lost = new ArrayList<>();
        for (int i = 0; i < 6; i++) {
            if (done[i] > 1) dup.add(i);
            if (done[i] == 0) lost.add(i);
        }
        System.out.println(m
            + (afterEffect ? " (after the effect)" : "")
            + ": resumes at " + ok
            + ", repeats " + dup + ", loses " + lost);
    }

    public static void main(String[] args) {
        run(Mode.BATCH, false);
        run(Mode.RECORD, false);
        run(Mode.RECORD, true);
        run(Mode.ACK_BEFORE, false);
    }
}
```

```output
BATCH: resumes at 0, repeats [0, 1, 2], loses []
RECORD: resumes at 3, repeats [], loses []
RECORD (after the effect): resumes at 3, repeats [3], loses []
ACK_BEFORE: resumes at 4, repeats [], loses [3]
```

```notes
11 = "The offset moved before the charge."
15 = "A crash after the effect and before the commit: the window shrank to one record, but did not close."
```

## incidente-rollout.log

{{quiz:c1-incident-1}}

## armadilha.java

{{quiz:c1-trap-1}}

# The container loop

- Each @KafkaListener becomes a container, and concurrency = N creates N consumers, each with its own thread.
- The method runs on the consumer thread: a slow batch goes past max.poll.interval.ms and the consumer leaves the group.
- The useful consumers are instances × concurrency, up to the number of partitions; handing the work to another thread loses records.

## ideia.md

```md
# The consumer loop
- Each `@KafkaListener` becomes a container. With `concurrency = N`, there are N consumers, each with its own thread: the `KafkaConsumer` is not thread-safe.
- Your method runs **on the consumer thread**, in the loop `poll()`, process, commit, `poll()`.
- If the batch goes past `max.poll.interval.ms`, the consumer leaves the group, there is a rebalance and the batch goes back to another one.
- Useful consumers: instances × concurrency, **up to the number of partitions**. The rest sit idle.
```

```panel
kind = "flow"
title = "The loop"
caption = "If step 2 goes past 5 min, the consumer leaves the group."
steps = [
  "poll() up to 500",
  "your method, record by record",
  "commit",
  "poll() again",
]
```

## Loop.java

```java
public class Loop {
    public static void main(String[] args) {
        int msPerRecord = 700;
        int deadline = 300;   // s: max.poll.interval.ms
        for (int batch : new int[] {500, 100}) {
            int s = batch * msPerRecord / 1000;
            System.out.println("poll of " + batch + ": "
                + s + " s of " + deadline + " s -> "
                + (s > deadline
                    ? "kicked out: the whole batch comes back"
                    : "fits"));
        }
        int instances = 2, concurrency = 6;
        int partitions = 6;
        int consumers = instances * concurrency;
        int useful = Math.min(consumers, partitions);
        System.out.println(consumers
            + " consumers: working " + useful
            + ", idle "
            + (consumers - useful));
    }
}
```

```output
poll of 500: 350 s of 300 s -> kicked out: the whole batch comes back
poll of 100: 70 s of 300 s -> fits
12 consumers: working 6, idle 6
```

```notes
4 = "The default for `max.poll.interval.ms` is 5 minutes."
5 = "500 records per poll is the client's default."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-threads.log

{{quiz:c2-incident-1}}

# The record that fails

- An exception is not a crash: the container commits what was processed and seeks to the record that failed, and the earlier ones do not come back.
- Without configuration, it is 10 attempts with no wait, and then it only logs and moves on: the DLT keeps the record, and an error that does not improve goes straight there.
- Unreadable bytes break inside poll(): the ErrorHandlingDeserializer turns the failure into a record that the handler sends to the DLT.

## ideia.md

```md
# An exception is not a crash
- With an exception in the method, the container commits what was already processed, calls the `DefaultErrorHandler`, and it does a **seek** to the record that failed.
- Without configuration: 10 attempts, no wait, and then it **only logs and moves on**. The message drops out of the flow.
- To keep it, the `DeadLetterPublishingRecoverer` publishes to the **DLT** (Dead Letter Topic), `<topic>-dlt`.
- An error that does not improve by retrying (validation) goes straight there: `addNotRetryableExceptions`.
- The backoff is a `sleep` on the consumer thread.
- If the deserializer cannot read the bytes, the error blows up inside `poll()`: the record never reaches the method, and the handler has nothing to skip. The `ErrorHandlingDeserializer` wraps the real deserializer (the delegate) and puts the failure in a header of the record.
```

```notes
6 = "The sum of the waits counts against the `max.poll.interval.ms` from the previous chapter."
```

```panel
kind = "table"
title = "What comes back"
header = ["What happened", "What comes back"]
rows = [
  ["crash or rebalance", "the batch since the last commit"],
  ["exception in the method", "the record that failed and the ones after it"],
]
```

## Seek.java

```java
import java.util.List;

public class Seek {
    static boolean fails(int pos, int t, int failures) {
        return pos == 3 && t <= failures;
    }

    static void run(String name, int failures) {
        System.out.println("== " + name);
        var batch = List.of(0, 1, 2, 3, 4, 5);
        for (int pos : batch) {
            int t = 1;
            for (; fails(pos, t, failures); t++) {
                if (t == 1) {
                    System.out.println("  exception at "
                        + pos + ": commit up to " + pos
                        + ", seek " + pos);
                    System.out.println("    replayed "
                        + batch.subList(pos, 6)
                        + ", not replayed "
                        + batch.subList(0, pos));
                }
                if (t == 10) {
                    System.out.println("  10 attempts: "
                        + "logged and skipped");
                    break;
                }
            }
            if (t > 1 && t < 10)
                System.out.println(
                    "  passed on attempt " + t);
        }
    }

    public static void main(String[] args) {
        run("fails 2 times, then passes", 2);
        run("always fails", 100);
    }
}
```

```output
== fails 2 times, then passes
  exception at 3: commit up to 3, seek 3
    replayed [3, 4, 5], not replayed [0, 1, 2]
  passed on attempt 3
== always fails
  exception at 3: commit up to 3, seek 3
    replayed [3, 4, 5], not replayed [0, 1, 2]
  10 attempts: logged and skipped
```

```notes
15 = "On failure, the container commits up to 3 and seeks: 3 and the ones after it come back."
```

## incidente-poison.log

{{quiz:c3-incident-1}}

# Block or divert

- A blocking retry holds the partition: the order per key is kept, and the throughput of that partition stops.
- @RetryableTopic frees the partition, but loses the ordering guarantee.
- A state change of the same entity stays blocking, with a version check; independent events take the detour.

## ideia.md

```md
# Block or divert
- **Blocking**: holds the partition while it retries.
- **`@RetryableTopic`**: publishes to a retry topic and frees the partition. The documentation warns: it loses the order.
- State of the same entity: blocking, ignoring an event with a version lower than the stored one. Independent events (email): diverted.
```

```panel
kind = "table"
title = "Blocking and @RetryableTopic"
header = ["", "Blocking", "`@RetryableTopic`"]
rows = [
  ["Order", "preserved", "lost"],
  ["Partition", "stopped during the retry", "free"],
  ["Where the wait lives", "on the consumer thread", "in another topic"],
  ["When to use", "state of an entity", "independent events"],
]
```

## Ordering.java

```java
public class Ordering {
    record Event(String status, int version) {}

    static String state;
    static int version;

    static void apply(Event e, boolean check) {
        if (check && e.version() < version) return;
        state = e.status();
        version = e.version();
    }

    static void run(String name, boolean divert,
                    boolean check) {
        state = ""; version = 0;
        var paid = new Event("PAID", 1);
        var shipped = new Event("SHIPPED", 2);
        if (divert) {
            apply(shipped, check); // PAID went to retry
            apply(paid, check);    // and comes back later
        } else {
            apply(paid, check);    // in the partition
            apply(shipped, check);
        }
        System.out.printf("%-18s %s%n",
            name + ":", state);
    }

    public static void main(String[] args) {
        run("blocking", false, false);
        run("divert", true, false);
        run("divert + version", true, true);
    }
}
```

```output
blocking:          SHIPPED
divert:            PAID
divert + version:  SHIPPED
```

```notes
8 = "It is the same idea as ignoring a stale value. It only protects if the event carries a version."
```

## incidente-status.log

{{quiz:c4-incident-1}}

# Publish and transact

- send() only puts it in the buffer and returns a future: ignoring it hides the failure, and .get() on every send kills the throughput.
- With transaction-id-prefix, the consumed offset and the method's send() calls are committed together, and whoever reads the output uses read_committed.
- It is exactly-once only from Kafka to Kafka: the external effect still repeats, so the INSERT must be idempotent.

## ideia.md

```md
# Sending is asynchronous; the transaction is Kafka to Kafka
- `send()` puts it in the buffer and returns a `CompletableFuture`. Ignoring the future hides the failure in a log; `.get()` on every send kills the throughput. Use `whenComplete`, or wait for the batch at the end.
- With `transaction-id-prefix`, Boot creates the `KafkaTransactionManager`: one transaction per record, with the method's `send()` calls and the consumed offset.
- Whoever reads the output needs `read_committed`. Boot's default is `read_uncommitted`.
- It is **exactly-once only from Kafka to Kafka**. The external effect (INSERT, HTTP, email) repeats.
```

```notes
3 = "The prefix applies to the template, not just to the listener: every `send()` from it now requires an open transaction."
5 = "It is the same boundary as in the Architecture island, now seen in Spring."
```

```panel
kind = "flow"
title = "One transaction per record"
steps = [
  "the container opens the transaction",
  "your method: send() joins it",
  "consumed offset",
  "commit: both or neither",
]
```

## armadilha.java

{{quiz:c5-trap-1}}

## incidente-review.log

{{quiz:c5-incident-1}}

# Deeper: what the interviewer digs into

- The DLT publishes to the same partition as the original and needs a byte[] template for what could not be read.
- JPA's @Transactional with a transactional KafkaTemplate is two commits in sequence; the outbox closes the gap.
- Test the consumer with a real broker and Awaitility, including the DLT path.

## incidente-dlt.log

{{quiz:c6-incident-1}}

## ideia.md

```md
# Two commits, new protocols, tests
- JPA (Jakarta Persistence API) `@Transactional` with a transactional `KafkaTemplate`: Spring synchronizes them, but they are **two commits in sequence**, not a distributed transaction. What closes the gap is the outbox.
- **KIP-848** (Kafka Improvement Proposal): the commit does not change. The broker computes the assignment, the rebalance moves only the partitions that changed, and `onPartitionsAssigned` can come several times, in pieces.
- **Share groups** (Kafka 4.2): several consumers on the same partition, ack per record, concurrency above the partition count, at the cost of order. Boot 4.1.2 does not auto-configure them.
```

```panel
kind = "table"
title = "@EmbeddedKafka and Testcontainers"
caption = "Wait for the effect with Awaitility, never with `Thread.sleep`."
header = ["", "@EmbeddedKafka", "Testcontainers"]
rows = [
  ["What starts", "a broker inside the test process (KRaft)", "a real broker in a Docker container"],
  ["Wiring to Boot", "fills in `bootstrap-servers` by itself", "`@ServiceConnection`"],
  ["Strength", "no Docker, starts fast", "same version as production"],
  ["Weakness", "the broker version is the test jar's", "needs Docker in CI, and is slower"],
]
```
