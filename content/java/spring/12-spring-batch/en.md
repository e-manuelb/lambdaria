+++
title = "Spring Batch"
npc = "Granary Keeper Juvenal"
hello = [
  "In the granary, sacks come in ten at a time, and each batch goes into the book.",
  "Rain halfway through? I open the book and carry on from the last batch written down.",
]
after = "In the book, write the day, never the hour: the same day never goes in twice."

[techniques.day-identifying-parameter]
name = "Day as the identifying parameter"
desc = "A business job is identified by what it processes, with no incrementer or timestamp, and running it again becomes a restart."

[techniques.retry-transient-only]
name = "Retry and skip kept apart in the step"
desc = "In the faultTolerant step, retry() lists only the transient exceptions and skip() the data ones: the invalid line is skipped at once, without 3 attempts with waits."

[techniques.batch-jdbc-starter]
name = "batch-jdbc starter"
desc = "In Boot 4, use spring-boot-starter-batch-jdbc so the JobRepository writes to the database and allows restart."
+++

# The batch is the transaction

- A chunk is a transaction: read, process and write N items, with the checkpoint saved in the same commit.
- A failure with no fault tolerance: the whole chunk is undone, what was already committed stays, and the restart resumes from the checkpoint.
- A bigger chunk means fewer commits, but bigger rollback, memory and locks: I start with hundreds and measure.

## ideia.md

```md
# The batch is the transaction
Like the notary's office: it stamps 10 at a time. The power fails in the 6th batch, and only that one is lost.
- A **Job** is the whole processing, made of **Steps**. A step is a tasklet (a single task: clean staging, move a file) or a chunk.
- In a chunk, the `ItemReader` returns one item at a time, the `ItemProcessor` transforms or filters, and the `ItemWriter` writes N at once.
- Reading, processing and writing the N is **one transaction**. N is the commit interval.
- On commit, the checkpoint (the `ExecutionContext`) goes in the same transaction: data and position move together.
- Batch 6: `.chunk(500).transactionManager(tx)`. Without the `transactionManager`, you get a `ResourcelessTransactionManager`, which does nothing. In Batch 5: `chunk(10, tx)`.
```

```notes
4 = "The `JdbcBatchItemWriter` (JDBC, Java Database Connectivity) sends the chunk as a single batch. Returning null from the processor drops the item."
```

```panel
kind = "flow"
title = "One transaction"
steps = [
  "read x N",
  "process x N",
  "write(list)",
  "COMMIT",
]
```

## Chunks.java

```java
import java.util.*;

public class Chunks {
    static final int CHUNK = 10, TOTAL = 100;
    static int checkpoint = 0; // JobRepository
    static List<Integer> target =
        new ArrayList<>();

    static String run(int failAt) {
        while (checkpoint < TOTAL) {
            var tx = new ArrayList<Integer>();
            int end = checkpoint + CHUNK;
            for (int i = checkpoint + 1;
                     i <= end; i++) {
                if (i == failAt) // rollback
                    return "FAILED at item " + i
                        + ", checkpoint "
                        + checkpoint;
                tx.add(i);
            }
            target.addAll(tx);   // commit:
            checkpoint = end;    // data + position
        }
        return "COMPLETED, checkpoint "
            + checkpoint;
    }

    public static void main(String[] args) {
        System.out.println("run 1: "
            + run(57));
        System.out.println("  in target: "
            + target.size());
        // 57 got fixed; same JobInstance
        System.out.println("run 2: "
            + run(-1));
        System.out.println("  in target: "
            + target.size() + ", distinct: "
            + target.stream().distinct().count());
    }
}
```

```output
run 1: FAILED at item 57, checkpoint 50
  in target: 50
run 2: COMPLETED, checkpoint 100
  in target: 100, distinct: 100
```

```notes
15 = "Rollback: the whole chunk 51 to 60 disappears, because none of it reached the target."
21 = "Commit: data and position in the same transaction. That is what keeps the restart from duplicating."
```

```panel
kind = "table"
title = "The chunk size is a trade-off"
caption = "There is no right number: start with a few hundred, measure the throughput and the transaction time, and adjust."
header = ["", "Smaller", "Bigger"]
rows = [
  ["Commits", "more", "fewer"],
  ["JDBC batch", "less efficient", "more efficient"],
  ["Rollback", "small", "large"],
  ["Memory and locks", "less", "more, for longer"],
]
```

## armadilha.java

{{quiz:c1-trap-1}}

# The JobRepository remembers what already ran

- The JobInstance is the job plus the identifying parameters: the day, not the hour. Launching the same day again becomes a restart or "already complete".
- The RunIdIncrementer or a timestamp as identifier creates a new instance on every launch and turns restart off.
- In Boot 4, spring-boot-starter-batch alone keeps it in memory, with no restart: use the batch-jdbc starter.

## ideia.md

```md
# The worksite time book
- A **JobInstance** is the job plus the **identifying** parameters: `paymentImport` for the day 2026-10-27.
- Each attempt is a **JobExecution**. Each of its steps has a **StepExecution**, with counters and the **ExecutionContext**.
- The identifier is what gets processed: the day, the logical name of the file.
- The how (path on disk, chunk size) goes with `addString(name, value, false)`.
```

```notes
2 = "In the database, `BATCH_JOB_INSTANCE` is unique on job name + hash of the identifiers."
3 = "The `ExecutionContext` keeps the reader's position, like `statementReader.read.count = 50`, saved on each commit."
```

```panel
kind = "table"
title = "Same parameters: what happens"
header = ["Last execution", "What happens"]
rows = [
  ["none", "creates the instance and the 1st execution"],
  ["FAILED or STOPPED", "restart: COMPLETED steps are skipped, and the one that failed reopens the reader at the checkpoint"],
  ["COMPLETED", "`JobInstanceAlreadyCompleteException`"],
  ["STARTED", "`JobExecutionAlreadyRunningException`"],
]
```

```panel
kind = "table"
title = "Boot 3 and Boot 4"
caption = "On a real PostgreSQL, the BATCH_* tables come from your migration."
header = ["", "Boot 3 / Batch 5", "Boot 4 / Batch 6"]
rows = [
  ["Default repository", "JDBC, with a DataSource", "`ResourcelessJobRepository`: memory, no restart"],
  ["Starter", "`spring-boot-starter-batch`", "`spring-boot-starter-batch-jdbc` to get JDBC"],
  ["`@EnableBatchProcessing`", "the whole auto-configuration backs off (tables and runner)", "repository and tables back off; the runner stays"],
]
```

## Instances.java

```java
import java.util.*;

public class Instances {
    // the JobRepository: instance -> last execution
    static Map<String, String> repo = new HashMap<>();
    static String last;
    static int runId = 0;

    static String start(String day, boolean inc) {
        // job + hash of the identifying parameters
        last = "close|day=" + day
            + (inc ? "|run.id=" + ++runId : "");
        String status = repo.get(last);
        if (status == null) {
            repo.put(last, "STARTED");
            return "new instance";
        }
        return switch (status) {
            case "FAILED" -> {
                repo.put(last, "STARTED");
                yield "restart of the failed one";
            }
            case "COMPLETED" ->
                "JobInstanceAlreadyCompleteException";
            default ->
                "JobExecutionAlreadyRunningException";
        };
    }

    public static void main(String[] args) {
        for (boolean inc : List.of(false, true)) {
            repo.clear(); runId = 0;
            System.out.println(inc ? "with incrementer:"
                : "without incrementer:");
            System.out.println(
                "  1st: " + start("27", inc));
            repo.put(last, "FAILED");     // chunk 300
            System.out.println(
                "  2nd: " + start("27", inc));
            repo.put(last, "COMPLETED");
            System.out.println(
                "  3rd: " + start("27", inc));
        }
    }
}
```

```output
without incrementer:
  1st: new instance
  2nd: restart of the failed one
  3rd: JobInstanceAlreadyCompleteException
with incrementer:
  1st: new instance
  2nd: new instance
  3rd: new instance
```

```notes
11 = "The key is the job plus the hash of the identifying parameters."
12 = "With an incrementer, run.id goes into the key: every launch is a new instance."
```

## armadilha.java

{{quiz:c2-trap-1}}

# When an item fails: skip, retry and scan

- With faultTolerant, a reader or processor failure is one item's; in the writer, it becomes rollback and scan.
- Retry for the transient, skip for the deterministic; retry(Exception) waits 1 s per attempt for nothing.
- The skipLimit is the bad-data alarm; the SkipListener records each skip's reason.

## ideia.md

```md
# Scrap, retry and scan
Assembly line: a defective part goes to scrap, a jammed screwdriver tries again, full scrap stops the line.
- Without `.faultTolerant()`: any exception undoes the chunk, and the step ends FAILED.
- In the reader or processor, the failure is **one item's**: retry right there; exhausted and skippable, the item leaves and the chunk goes on, no rollback.
- The writer got the whole chunk and doesn't know which item broke. Exhausted and skippable: rollback and **scan mode**, one item per transaction.
- **Retry** for the transient (deadlock, timeout). **Skip** for the deterministic (a malformed line).
- The `skipLimit` adds up read, process and write skips (default 10).
```

```notes
6 = "The default `retryLimit` is 0, and setting it without `retry(...)` retries any Exception."
7 = "Every skip goes to a `SkipListener` that records the reason in a rejects table. Without it, the items vanish."
```

## Scan.java

```java
import java.util.*;

public class Scan {
    static List<Integer> target = new ArrayList<>();
    static int tx = 0;

    static int process(int item) {
        return item;
    }

    static void write(List<Integer> items) {
        for (int i : items)
            if (i == 57) // permanent failure
                throw new IllegalStateException("57");
        target.addAll(items);
    }

    static void chunk(int from) {
        tx++;
        var items = new ArrayList<Integer>();
        for (int i = from; i < from + 10; i++)
            items.add(process(i));
        try {
            write(items);
        } catch (IllegalStateException e) {
            System.out.println("tx-" + tx + " chunk ["
                + from + ".." + (from + 9) + "]: writer"
                + " failed at " + e.getMessage()
                + " -> ROLLBACK, scan");
            for (int i = from; i < from + 10; i++)
                sweep(i);
        }
    }

    static void sweep(int item) {
        tx++;
        try {
            write(List.of(process(item)));
            System.out.println("  scan tx-" + tx
                + " item " + item + " COMMIT");
        } catch (IllegalStateException e) {
            System.out.println("  scan tx-" + tx
                + " item " + item + " ROLLBACK, skipped");
        }
    }

    public static void main(String[] args) {
        for (int from = 1; from <= 91; from += 10) chunk(from);
        System.out.println("target: " + target.size()
            + " rows, without 57: "
            + !target.contains(57));
    }
}
```

```output
tx-6 chunk [51..60]: writer failed at 57 -> ROLLBACK, scan
  scan tx-7 item 51 COMMIT
  scan tx-8 item 52 COMMIT
  scan tx-9 item 53 COMMIT
  scan tx-10 item 54 COMMIT
  scan tx-11 item 55 COMMIT
  scan tx-12 item 56 COMMIT
  scan tx-13 item 57 ROLLBACK, skipped
  scan tx-14 item 58 COMMIT
  scan tx-15 item 59 COMMIT
  scan tx-16 item 60 COMMIT
target: 99 rows, without 57: true
```

```notes
25 = "Permanent failure at 57. The writer got 10 items and does not know which one broke: it undoes everything and scans one per transaction."
38 = "The processor runs again in the scan, for each item."
```

## incidente-leiaute.log

{{quiz:c3-incident-1}}

# Launching without running twice

- Launch at startup, @Scheduled or a CronJob: with several replicas, @Scheduled fires on all, and a CronJob with Forbid is cleanest.
- Idempotency in two layers: the JobRepository turns "run again" into a restart or "already done", and the writer withstands writing the same item twice.
- A pod killed midway leaves the execution STARTED and blocks the launches: I confirm it died, recover and restart.

## ideia.md

```md
# Who launches, and how many times
At the bakery: the baker who lives upstairs, or the one called in by the schedule.
- **At startup**: `spring.batch.job.enabled`, default true.
- **`@Scheduled`** in a running service: with 3 replicas, all 3 fire.
- **Kubernetes CronJob**: the image starts, runs and ends. The cleanest for a heavy job.
- **Idempotency in two layers**: the JobRepository and the writer.
- A dead pod does not update the repository: the execution stays STARTED. Before the restart, `JobOperator.recover` (Batch 6) closes it.
```

```notes
4 = "BATCH_JOB_INSTANCE uniqueness holds it, only with an identifying day and a JDBC repository: by accident. Use a lock or move the job out of the service."
6 = "Gaps remain: a commit confirmed without the response arriving, a stateless step, a changed parameter, a manual launch."
```

```panel
kind = "list"
title = "The CronJob in YAML (YAML Ain't Markup Language)"
items = [
  "`schedule` and `timeZone`",
  "`concurrencyPolicy: Forbid`: doesn't start another while the previous still runs",
  "`backoffLimit`: rerunning the pod plays the restart",
  "`restartPolicy: Never`",
  "The runner treats `JobInstanceAlreadyCompleteException` as success: exit code 0",
]
```

## Rewrite.java

```java
import java.util.*;
import java.util.function.Consumer;
import java.util.stream.IntStream;

public class Rewrite {
    static List<Integer> plain = new ArrayList<>();
    static Set<Integer> unique = new LinkedHashSet<>();

    // plain insert
    static void insert(List<Integer> chunk) {
        plain.addAll(chunk);
    }

    // insert ... on conflict (id) do nothing
    static void upsert(List<Integer> chunk) {
        unique.addAll(chunk);
    }

    static void run(Consumer<List<Integer>> writer) {
        int checkpoint = 0;
        boolean dropped = false;
        while (checkpoint < 100) {
            var chunk = IntStream
                .rangeClosed(checkpoint + 1,
                             checkpoint + 10)
                .boxed().toList();
            writer.accept(chunk);     // COMMIT
            if (checkpoint == 50 && !dropped) {
                dropped = true;  // response lost:
                continue;        // no checkpoint
            }
            checkpoint += 10;
        }
    }

    public static void main(String[] args) {
        run(Rewrite::insert);
        System.out.println("plain insert: "
            + plain.size() + " rows, "
            + plain.stream().distinct().count()
            + " distinct");
        run(Rewrite::upsert);
        System.out.println("on conflict: "
            + unique.size() + " rows");
    }
}
```

```output
plain insert: 110 rows, 100 distinct
on conflict: 100 rows
```

```notes
16 = "The Set ignores the id that already exists, like the database's ON CONFLICT DO NOTHING."
29 = "The database committed the chunk 51 to 60, but the response was lost: the restart reads the same chunk again."
```

## incidente-already-running.log

{{quiz:c4-incident-1}}

# Going deeper: what the interviewer digs into

- Scaling starts with measuring. Multi-threading only parallelizes the processor; partitioning into disjoint ranges keeps restart per range.
- A stuck STARTED calls for recover only when you are sure the pod died; UNKNOWN calls for checking the data before releasing it.
- The scan runs the processor again: a side effect in it runs twice.

## incidente-unknown.log

{{quiz:c5-incident-1}}

## escala.md

```md
# Scaling without losing the restart
First **measure**: the reader's query, the writer's round trips, the remote call in the processor.
- **Multi-threaded** (Batch 6): only the processor runs on several threads, and it must be thread-safe.
- **Partitioning**: a `Partitioner` splits into disjoint, stable ranges, each with its own restart. It is the one that shows up most.
- **Remote chunking**: the manager reads alone and sends the items to the workers.
- **Graceful shutdown** (Batch 6): the `JobExecutionShutdownHook` makes the Kubernetes stop signal end the step at the chunk boundary, with the job STOPPED, ready for restart.
```

```notes
3 = "In Batch 5, it was the reader and the writer that had to be thread-safe."
```

```panel
kind = "list"
title = "Scan and processor"
items = [
  "In the scan, the processor runs again for each item: the failed write may have changed the output objects, like a JPA (Jakarta Persistence API) id assigned in the undone flush.",
  "Immutable output and an expensive processor: `processorNonTransactional()` keeps the output and reuses it.",
]
```

```panel
kind = "table"
title = "Scaling, in order of complexity"
header = ["Technique", "What it parallelizes", "When to use it"]
rows = [
  ["multi-thread", "only the processor", "the heavy computation is in the processor"],
  ["partitioning", "read, process and write, per range", "large volume, with restart per partition"],
  ["remote chunking", "processing and writing on the workers", "only if the bottleneck is processing"],
]
```

## armadilha.java

{{quiz:c5-trap-1}}
