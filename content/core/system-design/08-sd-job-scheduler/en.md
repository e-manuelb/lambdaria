+++
title = "Distributed job scheduler"
npc = "Foreman Cândido Cronograma"
hello = [
  "Midnight is when five million jobs clock in together.",
  "On my site, the worker's deadline starts when he picks up the tool, not when he joins the line.",
]
after = "A good schedule is one that survives the turn of the day."

[techniques.skip-locked-batch]
name = "Batch with SKIP LOCKED"
desc = "Each dispatcher takes a batch of due jobs with FOR UPDATE SKIP LOCKED: different batches, no waiting on each other."

[techniques.lease-on-claim]
name = "Lease on the claim, not in the queue"
desc = "QUEUED has no deadline; the lease is born at the claim from QUEUED to RUNNING and the heartbeat renews it."

[techniques.time-partitioning]
name = "Partition by day, no DELETE"
desc = "Jobs partitioned by run_at; retention does a DROP of the finished partition, leaving no dead tuples."
+++

# The turn of midnight

- I size for the peak, not the average: 1.16k/s over the day, but 8.3k/s at midnight. The best decision is to undo the peak by spreading run_at.
- The table is both registry and queue; several dispatchers take batches with FOR UPDATE SKIP LOCKED, without waiting on each other.
- For a few periodic tasks, an in-app scheduler with a shared lock is enough; millions of jobs with their own time call for a table and a dispatcher.

## ideia.md

```md
# Scheduler: the peak rules, not the average
- Close to the time, seconds of delay yes, minutes no. No job lost. Charge once.
- 100 million executions a day give 1.16k/s. But 5 million renewals at 00:00, charged within 10 min, need 8.3k/s: a factor of 7.2.
- The peak hits the database, the workers and the **PSP** (Payment Service Provider). Undo it: spread `run_at` with a random offset.
- The table is registry and queue. The dispatcher reads the partial index `(run_at) where status = 'SCHEDULED'`.
- Several dispatchers take batches with `FOR UPDATE SKIP LOCKED`. One job per query stalls at ~200/s; a batch of 500 gives ~5k/s.
```

```notes
3 = "People and systems schedule on round times: midnight, the top of the hour, the 1st of the month."
5 = "A table and dispatcher pay off with millions of jobs on their own time. For a few, Spring's @Scheduled runs on every pod: a shared lock (ShedLock) picks one."
6 = "FOR UPDATE locks the rows it reads until commit. With SKIP LOCKED, whoever arrives later skips the locked ones instead of waiting."
```

```python name=ideia.md
# Scheduler: the peak rules, not the average
- Close to the time, seconds of delay yes, minutes no. No job lost. Charge once.
- 100 million executions a day give 1.16k/s. But 5 million renewals at 00:00, charged within 10 min, need 8.3k/s: a factor of 7.2.
- The peak hits the database, the workers and the **PSP** (Payment Service Provider). Undo it: spread `run_at` with a random offset.
- The table is registry and queue. The dispatcher reads the partial index `(run_at) where status = 'SCHEDULED'`.
- Several dispatchers take batches with `FOR UPDATE SKIP LOCKED`. One job per query stalls at ~200/s; a batch of 500 gives ~5k/s.
```

```notes
3 = "People and systems schedule on round times: midnight, the top of the hour, the 1st of the month."
5 = "Table and dispatcher pay off with millions of jobs, each with its own time. For a few, APScheduler runs inside every pod, and a shared lock picks one."
6 = "FOR UPDATE locks the rows it reads until commit. With SKIP LOCKED, whoever arrives later skips the locked ones instead of waiting."
```

```typescript name=ideia.md
# Scheduler: the peak rules, not the average
- Close to the time, seconds of delay yes, minutes no. No job lost. Charge once.
- 100 million executions a day give 1.16k/s. But 5 million renewals at 00:00, charged within 10 min, need 8.3k/s: a factor of 7.2.
- The peak hits the database, the workers and the **PSP** (Payment Service Provider). Undo it: spread `run_at` with a random offset.
- The table is registry and queue. The dispatcher reads the partial index `(run_at) where status = 'SCHEDULED'`.
- Several dispatchers take batches with `FOR UPDATE SKIP LOCKED`. One job per query stalls at ~200/s; a batch of 500 gives ~5k/s.
```

```notes
3 = "People and systems schedule on round times: midnight, the top of the hour, the 1st of the month."
5 = "Table and dispatcher pay off with millions of jobs, each with its own time. For a few, each pod arms a `setTimeout`, and a shared lock picks one."
6 = "FOR UPDATE locks the rows it reads until commit. With SKIP LOCKED, whoever arrives later skips the locked ones instead of waiting."
```

```go name=ideia.md
# Scheduler: the peak rules, not the average
- Close to the time, seconds of delay yes, minutes no. No job lost. Charge once.
- 100 million executions a day give 1.16k/s. But 5 million renewals at 00:00, charged within 10 min, need 8.3k/s: a factor of 7.2.
- The peak hits the database, the workers and the **PSP** (Payment Service Provider). Undo it: spread `run_at` with a random offset.
- The table is registry and queue. The dispatcher reads the partial index `(run_at) where status = 'SCHEDULED'`.
- Several dispatchers take batches with `FOR UPDATE SKIP LOCKED`. One job per query stalls at ~200/s; a batch of 500 gives ~5k/s.
```

```notes
3 = "People and systems schedule on round times: midnight, the top of the hour, the 1st of the month."
5 = "A table and dispatcher pay off with millions of jobs on their own time. For a few, a cron library like robfig/cron runs in every pod: a lock picks one."
6 = "FOR UPDATE locks the rows it reads until commit. With SKIP LOCKED, whoever arrives later skips the locked ones instead of waiting."
```

```ruby name=ideia.md
# Scheduler: the peak rules, not the average
- Close to the time, seconds of delay yes, minutes no. No job lost. Charge once.
- 100 million executions a day give 1.16k/s. But 5 million renewals at 00:00, charged within 10 min, need 8.3k/s: a factor of 7.2.
- The peak hits the database, the workers and the **PSP** (Payment Service Provider). Undo it: spread `run_at` with a random offset.
- The table is registry and queue. The dispatcher reads the partial index `(run_at) where status = 'SCHEDULED'`.
- Several dispatchers take batches with `FOR UPDATE SKIP LOCKED`. One job per query stalls at ~200/s; a batch of 500 gives ~5k/s.
```

```notes
3 = "People and systems schedule on round times: midnight, the top of the hour, the 1st of the month."
5 = "Tables and dispatchers suit millions of jobs. For a few, rufus-scheduler on every pod fires everywhere: a lock picks one. Solid Queue's recurring jobs dedupe themselves."
6 = "FOR UPDATE locks rows until commit; with SKIP LOCKED, others skip them. In Active Record: `jobs.lock(\"FOR UPDATE SKIP LOCKED\").pluck(:id)`."
```

```csharp name=ideia.md
# Scheduler: the peak rules, not the average
- Close to the time, seconds of delay yes, minutes no. No job lost. Charge once.
- 100 million executions a day give 1.16k/s. But 5 million renewals at 00:00, charged within 10 min, need 8.3k/s: a factor of 7.2.
- The peak hits the database, the workers and the **PSP** (Payment Service Provider). Undo it: spread `run_at` with a random offset.
- The table is registry and queue. The dispatcher reads the partial index `(run_at) where status = 'SCHEDULED'`.
- Several dispatchers take batches with `FOR UPDATE SKIP LOCKED`. One job per query stalls at ~200/s; a batch of 500 gives ~5k/s.
```

```notes
3 = "People and systems schedule on round times: midnight, the top of the hour, the 1st of the month."
5 = "Table and dispatcher pay off with millions of jobs, each with its own time. For a few, a `PeriodicTimer` runs in every pod: a shared lock picks one."
6 = "FOR UPDATE locks the rows it reads until commit. With SKIP LOCKED, whoever arrives later skips the locked ones instead of waiting."
```

```panel
kind = "bars"
title = "Executions per second"
caption = "Midnight spread out: after drawing up to 2 h on run_at, the PSP's 429 is gone."
unit = "jobs/s"
items = [
  { label = "daily average", value = 1160.0, color = "ok", text = "1,160" },
  { label = "midnight, in 10 min", value = 8330.0, color = "erro", text = "8,330" },
  { label = "spread over 2 h", value = 690.0, color = "acento", text = "~690" },
]
```

## armadilha.java

{{quiz:c1-trap-1}}

# The deadline starts at the claim

- The cycle is SCHEDULED, QUEUED, RUNNING, DONE; on failure it goes back with a new run_at and, at the limit, goes to the DLQ.
- QUEUED has no lease: the deadline measures whoever executes, not how long the job waited in the queue.
- The lease is born at the atomic claim, and the heartbeat renews it; the sweeper returns expired RUNNING and QUEUED older than 1 h.

## ideia.md

```md
# The deadline starts at the claim
- Cycle: `SCHEDULED`, `QUEUED`, `RUNNING`, `DONE`. On failure, it goes back with a new `run_at` (backoff). Out of attempts, it goes to the **DLQ** (Dead Letter Queue).
- `QUEUED` has no lease: at the peak, the job waits minutes in the queue.
- The lease is born at the atomic claim. Only one wins, and the duplicate message gets zero rows.
- The rule: the deadline measures whoever executes. Like at the doctor's office, the appointment counts when the doctor calls you in.
- During execution, a **heartbeat** renews the lease. In Java's `scheduleAtFixedRate`, an unhandled exception silently suppresses the following runs: use try/catch.
```

```notes
3 = "QUEUED comes back only by age in the queue, ~1 h: the lost-message case, which the outbox avoids at the source."
```

```python name=ideia.md
# The deadline starts at the claim
- Cycle: `SCHEDULED`, `QUEUED`, `RUNNING`, `DONE`. On failure, it goes back with a new `run_at` (backoff). Out of attempts, it goes to the **DLQ** (Dead Letter Queue).
- `QUEUED` has no lease: at the peak, the job waits minutes in the queue.
- The lease is born at the atomic claim. Only one wins, and the duplicate message gets zero rows.
- The rule: the deadline measures whoever executes. Like at the doctor's office, the appointment counts when the doctor calls you in.
- During execution, a **heartbeat** renews the lease. In asyncio, an exception that escapes the loop ends the heartbeat task, and nobody is warned until someone awaits it: use try/except.
```

```notes
3 = "QUEUED comes back only by age in the queue, ~1 h: the lost-message case, which the outbox avoids at the source."
```

```typescript name=ideia.md
# The deadline starts at the claim
- Cycle: `SCHEDULED`, `QUEUED`, `RUNNING`, `DONE`. On failure, it goes back with a new `run_at` (backoff). Out of attempts, it goes to the **DLQ** (Dead Letter Queue).
- `QUEUED` has no lease: at the peak, the job waits minutes in the queue.
- The lease is born at the atomic claim. Only one wins, and the duplicate message gets zero rows.
- The rule: the deadline measures whoever executes. Like at the doctor's office, the appointment counts when the doctor calls you in.
- During execution, a **heartbeat** renews the lease. In Node, a rejection nobody handles inside a `setInterval` callback takes the whole process down by default: use try/catch.
```

```notes
3 = "QUEUED goes back only by age in the queue, ~1 h: the case of the lost message, which the outbox prevents at the source."
```

```go name=ideia.md
# The deadline starts at the claim
- Cycle: `SCHEDULED`, `QUEUED`, `RUNNING`, `DONE`. On failure, it goes back with a new `run_at` (backoff). Out of attempts, it goes to the **DLQ** (Dead Letter Queue).
- `QUEUED` has no lease: at the peak, the job waits minutes in the queue.
- The lease is born at the atomic claim. Only one wins, and the duplicate message gets zero rows.
- The rule: the deadline measures whoever executes. Like at the doctor's office, the appointment counts when the doctor calls you in.
- During execution, a **heartbeat** renews the lease. In Go, a `panic` not recovered in its own goroutine takes down the whole process, even one raised in the heartbeat goroutine.
```

```notes
3 = "QUEUED comes back only by age in the queue, ~1 h: the lost-message case, which the outbox avoids at the source."
```

```ruby name=ideia.md
# The deadline starts at the claim
- Cycle: `SCHEDULED`, `QUEUED`, `RUNNING`, `DONE`. On failure, it goes back with a new `run_at` (backoff). Out of attempts, it goes to the **DLQ** (Dead Letter Queue).
- `QUEUED` has no lease: at the peak, the job waits minutes in the queue.
- The lease is born at the atomic claim. Only one wins, and the duplicate message gets zero rows.
- The rule: the deadline measures whoever executes. Like at the doctor's office, the appointment counts when the doctor calls you in.
- During execution, a **heartbeat** renews the lease. In Ruby, an exception that escapes the heartbeat thread kills only that thread: a warning goes to stderr and the job goes on without renewal until someone calls `join`. Use `rescue` inside the loop.
```

```notes
3 = "QUEUED comes back only by age in the queue, ~1 h: the lost-message case, which the outbox avoids at the source."
```

```csharp name=ideia.md
# The deadline starts at the claim
- Cycle: `SCHEDULED`, `QUEUED`, `RUNNING`, `DONE`. On failure, it goes back with a new `run_at` (backoff). Out of attempts, it goes to the **DLQ** (Dead Letter Queue).
- `QUEUED` has no lease: at the peak, the job waits minutes in the queue.
- The lease is born at the atomic claim. Only one wins, and the duplicate message gets zero rows.
- The rule: the deadline measures whoever executes. Like at the doctor's office, the appointment counts when the doctor calls you in.
- During execution, a **heartbeat** renews the lease. In .NET, an exception that escapes the loop faults the heartbeat `Task`, and nobody learns of it until something awaits it: use try/catch inside the loop.
```

```notes
2 = "To remove rows, EF Core has `ExecuteDeleteAsync`: one `DELETE` in the database, loading nothing."
3 = "QUEUED comes back only by age in the queue, ~1 h: the lost-message case, which the outbox avoids at the source."
```

```panel
kind = "flow"
title = "A job's cycle"
steps = [
  "SCHEDULED",
  "QUEUED",
  "RUNNING",
  "DONE",
]
```

## LeaseInQueue.java

```java
public class LeaseInQueue {
    public static void main(String[] args) {
        long jobs = 5_000_000;  // due 00:00
        long window = 600;      // accepted: 10 min
        long average = 100_000_000L / 86_400;
        long needed = (jobs + window - 1) / window;
        System.out.println("average: " + average + "/s, "
            + "drains in " + jobs / average / 60 + " min");
        System.out.println("for 10 min: "
            + needed + "/s");
        // 5 min lease from enqueueing
        long lease = 300;
        for (long rate : new long[]{average, needed}) {
            long onTime = Math.min(jobs, rate * lease);
            System.out.println("at " + rate
                + "/s, expire in the queue: "
                + (jobs - onTime));
        }
        // lease on the claim: measures only the execution
        long execMs = 200, leaseMs = 60_000;
        System.out.println("lease on the claim: "
            + (execMs > leaseMs ? jobs : 0)
            + " expire");
    }
}
```

```output
average: 1157/s, drains in 72 min
for 10 min: 8334/s
at 1157/s, expire in the queue: 4652900
at 8334/s, expire in the queue: 2499800
lease on the claim: 0 expire
```

```notes
5 = "Draining 5 million at 1.16k/s takes 72 min. The business accepts 10."
20 = "The lease measures 200 ms of execution, not minutes of queue."
```

```python name=lease_in_queue.py
jobs = 5_000_000  # due 00:00
window = 600  # accepted: 10 min
average = 100_000_000 // 86_400
needed = (jobs + window - 1) // window
print(f"average: {average}/s, "
      f"drains in {jobs // average // 60} min")
print(f"for 10 min: {needed}/s")

# 5 min lease from enqueueing
lease = 300
for rate in (average, needed):
    on_time = min(jobs, rate * lease)
    print(f"at {rate}/s, expire in the queue: "
          f"{jobs - on_time}")

# lease on the claim: measures only the execution
exec_ms, lease_ms = 200, 60_000
print(f"lease on the claim: "
      f"{jobs if exec_ms > lease_ms else 0} expire")
```

```output
average: 1157/s, drains in 72 min
for 10 min: 8334/s
at 1157/s, expire in the queue: 4652900
at 8334/s, expire in the queue: 2499800
lease on the claim: 0 expire
```

```notes
3 = "Draining 5 million at 1.16k/s takes 72 min. The business accepts 10."
17 = "The lease measures 200 ms of execution, not minutes of queue."
```

```typescript name=lease-in-queue.ts
const jobs = 5_000_000; // due 00:00
const windowS = 600; // accepted: 10 min
const average = Math.floor(100_000_000 / 86_400);
const needed = Math.ceil(jobs / windowS);
const drainMin = Math.floor(jobs / average / 60);
console.log(
  `average: ${average}/s, drains in ${drainMin} min`,
);
console.log(`for 10 min: ${needed}/s`);

// 5 min lease from enqueueing
const lease = 300;
for (const rate of [average, needed]) {
  const onTime = Math.min(jobs, rate * lease);
  console.log(
    `at ${rate}/s, expire in the queue: ${jobs - onTime}`,
  );
}

// lease on the claim: measures only the execution
const execMs = 200;
const leaseMs = 60_000;
const expired = execMs > leaseMs ? jobs : 0;
console.log(`lease on the claim: ${expired} expire`);
```

```output
average: 1157/s, drains in 72 min
for 10 min: 8334/s
at 1157/s, expire in the queue: 4652900
at 8334/s, expire in the queue: 2499800
lease on the claim: 0 expire
```

```notes
5 = "Draining 5 million at 1.16k/s takes 72 min. The business accepts 10."
23 = "The lease measures 200 ms of execution, not minutes of queue."
```

```kotlin name=leaseInQueue.kt
fun main() {
    val jobs = 5_000_000L // due 00:00
    val window = 600L // accepted: 10 min
    val average = 100_000_000L / 86_400
    val needed = (jobs + window - 1) / window
    println("average: $average/s, " +
        "drains in ${jobs / average / 60} min")
    println("for 10 min: $needed/s")
    // 5 min lease from enqueueing
    val lease = 300L
    for (rate in listOf(average, needed)) {
        val onTime = minOf(jobs, rate * lease)
        println("at $rate/s, expire in the queue: ${jobs - onTime}")
    }
    // lease on the claim: measures only the execution
    val execMs = 200L
    val leaseMs = 60_000L
    val expired = if (execMs > leaseMs) jobs else 0L
    println("lease on the claim: $expired expire")
}
```

```output
average: 1157/s, drains in 72 min
for 10 min: 8334/s
at 1157/s, expire in the queue: 4652900
at 8334/s, expire in the queue: 2499800
lease on the claim: 0 expire
```

```notes
7 = "Draining 5 million at 1.16k/s takes 72 min. The business accepts 10."
18 = "The lease measures 200 ms of execution, not minutes of queue."
```

```go name=lease_in_queue.go
package main

import "fmt"

func main() {
	jobs := 5_000_000 // due 00:00
	window := 600     // accepted: 10 min
	average := 100_000_000 / 86_400
	needed := (jobs + window - 1) / window
	fmt.Printf("average: %d/s, drains in %d min\n",
		average, jobs/average/60)
	fmt.Printf("for 10 min: %d/s\n", needed)

	// 5 min lease from enqueueing
	lease := 300
	for _, rate := range []int{average, needed} {
		onTime := min(jobs, rate*lease)
		fmt.Printf("at %d/s, expire in the queue: %d\n",
			rate, jobs-onTime)
	}

	// lease on the claim: measures only the execution
	execMs, leaseMs := 200, 60_000
	expired := 0
	if execMs > leaseMs {
		expired = jobs
	}
	fmt.Printf("lease on the claim: %d expire\n",
		expired)
}
```

```output
average: 1157/s, drains in 72 min
for 10 min: 8334/s
at 1157/s, expire in the queue: 4652900
at 8334/s, expire in the queue: 2499800
lease on the claim: 0 expire
```

```notes
9 = "Draining 5 million at 1.16k/s takes 72 min. The business accepts 10."
25 = "The lease measures 200 ms of execution, not minutes of queue."
```

```ruby name=lease_in_queue.rb
jobs = 5_000_000 # due 00:00
window = 600 # accepted: 10 min
average = 100_000_000 / 86_400
needed = jobs.fdiv(window).ceil
puts "average: #{average}/s, drains in #{jobs / average / 60} min"
puts "for 10 min: #{needed}/s"
# 5 min lease from enqueueing
lease = 300
[average, needed].each do |rate|
  on_time = [jobs, rate * lease].min
  puts "at #{rate}/s, expire in the queue: #{jobs - on_time}"
end
# lease on the claim: measures only the execution
exec_ms = 200
lease_ms = 60_000
expired = exec_ms > lease_ms ? jobs : 0
puts "lease on the claim: #{expired} expire"
```

```output
average: 1157/s, drains in 72 min
for 10 min: 8334/s
at 1157/s, expire in the queue: 4652900
at 8334/s, expire in the queue: 2499800
lease on the claim: 0 expire
```

```notes
3 = "Draining 5 million at 1.16k/s takes 72 min. The business accepts 10."
16 = "The lease measures 200 ms of execution, not minutes of queue."
```

```csharp name=lease_in_queue.cs
const long Jobs = 5_000_000; // due 00:00
const long Window = 600; // accepted: 10 min
const long Average = 100_000_000 / 86_400;
const long Needed = (Jobs + Window - 1) / Window;
Console.WriteLine($"average: {Average}/s, " +
    $"drains in {Jobs / Average / 60} min");
Console.WriteLine($"for 10 min: {Needed}/s");

// 5 min lease from enqueueing
const long Lease = 300;
foreach (var rate in (long[])[Average, Needed])
{
    var onTime = Math.Min(Jobs, rate * Lease);
    Console.WriteLine(
        $"at {rate}/s, expire in the queue: {Jobs - onTime}");
}

// lease on the claim: measures only the execution
var exec = TimeSpan.FromMilliseconds(200);
var lease = TimeSpan.FromSeconds(60);
Console.WriteLine("lease on the claim: " +
    $"{(exec > lease ? Jobs : 0)} expire");
```

```output
average: 1157/s, drains in 72 min
for 10 min: 8334/s
at 1157/s, expire in the queue: 4652900
at 8334/s, expire in the queue: 2499800
lease on the claim: 0 expire
```

```notes
6 = "Draining 5 million at 1.16k/s takes 72 min. The business accepts 10."
19 = "The lease measures 200 ms of execution, not minutes of queue."
```

## incidente-meia-noite.log

{{quiz:c2-incident-1}}

# The protection lives where the effect happens

- The owner may be alive without knowing the lease expired, and checking the clock before writing does not solve it.
- The fencing token on the job row protects the database; the stable key (job_id, scheduled_for) at the PSP protects what a rollback can't undo.
- Exactly once does not exist in execution: I deliver at least once with an idempotent effect.

## ideia.md

```md
# The protection lives where the effect happens
- The owner may be alive and not know it: **GC** (Garbage Collector) pause, frozen **VM** (Virtual Machine), network down.
- Checking the clock before writing doesn't save you: the pause fits between the check and the write.
- The token on the row protects the database: `where fencing_token = :mine`, and zero rows is a rollback.
- The key at the PSP protects what the rollback can't undo. Like the dozing night watchman: the lock only accepts the key with the highest number.
```

```panel
kind = "table"
title = "Where to mark the job"
header = ["Mark", "Guarantee", "Risk"]
rows = [
  ["before the effect", "at most once", "lost charge"],
  ["after the effect", "at least once", "double charge"],
  ["after, with a key at the PSP", "runs at least once, effect once", "none"],
]
```

## FencingToken.java

```java
import java.util.*;

public class FencingToken {
    static long lastToken, expiresAt, highestToken;
    static String owner;
    static List<String> writes = new ArrayList<>();

    // lock with lease: increasing token per grant
    static Long acquire(String who, long now) {
        if (owner != null && now < expiresAt) return null;
        owner = who;
        expiresAt = now + 10_000;
        return ++lastToken;
    }

    static boolean write(long token, String v,
            boolean fencing) {
        if (fencing && token < highestToken) return false;
        highestToken = Math.max(highestToken, token);
        writes.add(v + " (token " + token + ")");
        return true;
    }

    static void gcPause(boolean fencing) {
        owner = null;
        lastToken = 32;
        highestToken = 0;
        writes.clear();
        long a = acquire("A", 0);
        // t=1s: A enters a 15 s GC pause
        long b = acquire("B", 11_000);
        write(b, "invoice by B", fencing);
        // t=16s: A wakes up thinking it still has the lock
        boolean ok = write(a, "invoice by A", fencing);
        System.out.println("fencing "
            + (fencing ? "on" : "off")
            + ": A " + (ok ? "accepted" : "REFUSED"));
        System.out.println(writes);
    }

    public static void main(String[] args) {
        gcPause(false);
        gcPause(true);
        var pspKeys = new HashSet<String>();
        var charges = new ArrayList<String>();
        var key = "9912001:2026-11-01T03:00:00Z";
        for (var w : List.of("worker-1", "worker-2")) {
            boolean isNew = pspKeys.add(key);
            if (isNew) charges.add("R$ 39.90 of 4521");
            System.out.println(w + ": " + (isNew
                ? "new charge"
                : "PSP returns the original"));
        }
        System.out.println("charges: " + charges);
    }
}
```

```output
fencing off: A accepted
[invoice by B (token 34), invoice by A (token 33)]
fencing on: A REFUSED
[invoice by B (token 34)]
worker-1: new charge
worker-2: PSP returns the original
charges: [R$ 39.90 of 4521]
```

```notes
18 = "The one who refuses is the one who holds the data, not the client."
48 = "The PSP remembers the key: the second attempt returns the original charge, without charging again."
```

```python name=fencing_token.py
last_token = expires_at = highest_token = 0
owner: str | None = None
writes: list[str] = []


# lock with lease: increasing token per grant
def acquire(who: str, now: int) -> int | None:
    global owner, expires_at, last_token
    if owner is not None and now < expires_at:
        return None
    owner = who
    expires_at = now + 10_000
    last_token += 1
    return last_token


def write(token: int, v: str, fencing: bool) -> bool:
    global highest_token
    if fencing and token < highest_token:
        return False
    highest_token = max(highest_token, token)
    writes.append(f"{v} (token {token})")
    return True


def gc_pause(fencing: bool) -> None:
    global owner, last_token, highest_token
    owner, last_token, highest_token = None, 32, 0
    writes.clear()
    a = acquire("A", 0)
    # t=1s: A enters a 15 s pause
    b = acquire("B", 11_000)
    write(b, "invoice by B", fencing)
    # t=16s: A wakes up thinking it still has the lock
    ok = write(a, "invoice by A", fencing)
    print(f"fencing {'on' if fencing else 'off'}: "
          f"A {'accepted' if ok else 'REFUSED'}")
    print(writes)


gc_pause(False)
gc_pause(True)
psp_keys: set[str] = set()
charges: list[str] = []
key = "9912001:2026-11-01T03:00:00Z"
for w in ("worker-1", "worker-2"):
    is_new = key not in psp_keys
    psp_keys.add(key)
    if is_new:
        charges.append("R$ 39.90 of 4521")
    print(f"{w}: " + ("new charge" if is_new
                      else "PSP returns the original"))
print(f"charges: {charges}")
```

```output
fencing off: A accepted
['invoice by B (token 34)', 'invoice by A (token 33)']
fencing on: A REFUSED
['invoice by B (token 34)']
worker-1: new charge
worker-2: PSP returns the original
charges: ['R$ 39.90 of 4521']
```

```notes
19 = "The one who refuses is the one who holds the data, not the client."
48 = "The PSP remembers the key: the second attempt returns the original charge, without charging again."
```

```typescript name=fencing-token.ts
let lastToken = 0;
let expiresAt = 0;
let highestToken = 0;
let owner: string | undefined;
const writes: string[] = [];

// lock with lease: increasing token per grant
function acquire(who: string, now: number): number | null {
  if (owner && now < expiresAt) return null;
  owner = who;
  expiresAt = now + 10_000;
  return ++lastToken;
}

function write(
  token: number,
  v: string,
  fencing: boolean,
): boolean {
  if (fencing && token < highestToken) return false;
  highestToken = Math.max(highestToken, token);
  writes.push(`${v} (token ${token})`);
  return true;
}

function gcPause(fencing: boolean): void {
  owner = undefined;
  lastToken = 32;
  highestToken = 0;
  writes.length = 0;
  const a = acquire("A", 0)!;
  // t=1s: A enters a 15 s GC pause
  const b = acquire("B", 11_000)!;
  write(b, "invoice by B", fencing);
  // t=16s: A wakes up thinking it still has the lock
  const ok = write(a, "invoice by A", fencing);
  const state = fencing ? "on" : "off";
  const result = ok ? "accepted" : "REFUSED";
  console.log(`fencing ${state}: A ${result}`);
  console.log(writes.join("; "));
}

gcPause(false);
gcPause(true);
const pspKeys = new Set<string>();
const charges: string[] = [];
const key = "9912001:2026-11-01T03:00:00Z";
for (const w of ["worker-1", "worker-2"]) {
  const isNew = !pspKeys.has(key);
  pspKeys.add(key);
  if (isNew) charges.push("R$ 39.90 of 4521");
  console.log(
    `${w}: ${isNew ? "new charge" : "PSP returns the original"}`,
  );
}
console.log(`charges: ${charges.join("; ")}`);
```

```output
fencing off: A accepted
invoice by B (token 34); invoice by A (token 33)
fencing on: A REFUSED
invoice by B (token 34)
worker-1: new charge
worker-2: PSP returns the original
charges: R$ 39.90 of 4521
```

```notes
20 = "The one who refuses is the one who holds the data, not the client."
50 = "The PSP remembers the key: the second attempt returns the original charge, without charging again."
```

```kotlin name=fencingToken.kt
var lastToken = 0L
var expiresAt = 0L
var highestToken = 0L
var owner: String? = null
val writes = mutableListOf<String>()

// lock with lease: increasing token per grant
fun acquire(who: String, now: Long): Long? {
    if (owner != null && now < expiresAt) return null
    owner = who
    expiresAt = now + 10_000
    return ++lastToken
}

fun write(token: Long, v: String, fencing: Boolean): Boolean {
    if (fencing && token < highestToken) return false
    highestToken = maxOf(highestToken, token)
    writes += "$v (token $token)"
    return true
}

fun gcPause(fencing: Boolean) {
    owner = null
    lastToken = 32
    highestToken = 0
    writes.clear()
    val a = checkNotNull(acquire("A", 0))
    // t=1s: A enters a 15 s GC pause
    val b = checkNotNull(acquire("B", 11_000))
    write(b, "invoice by B", fencing)
    // t=16s: A wakes up thinking it still has the lock
    val ok = write(a, "invoice by A", fencing)
    println("fencing ${if (fencing) "on" else "off"}" +
        ": A ${if (ok) "accepted" else "REFUSED"}")
    println(writes)
}

fun main() {
    gcPause(false)
    gcPause(true)
    val pspKeys = mutableSetOf<String>()
    val charges = mutableListOf<String>()
    val key = "9912001:2026-11-01T03:00:00Z"
    for (w in listOf("worker-1", "worker-2")) {
        val isNew = pspKeys.add(key)
        if (isNew) charges += "R$ 39.90 of 4521"
        println("$w: " + if (isNew) "new charge"
            else "PSP returns the original")
    }
    println("charges: $charges")
}
```

```output
fencing off: A accepted
[invoice by B (token 34), invoice by A (token 33)]
fencing on: A REFUSED
[invoice by B (token 34)]
worker-1: new charge
worker-2: PSP returns the original
charges: [R$ 39.90 of 4521]
```

```notes
16 = "The one who refuses is the one who holds the data, not the client."
45 = "The PSP remembers the key: the second attempt returns the original charge, without charging again."
```

```go name=fencing_token.go
package main

import (
	"fmt"
	"strings"
)

// lock with lease: increasing token per grant
type lock struct {
	owner                    string
	expiresAt, last, highest int
	writes                   []string
}

func (l *lock) acquire(who string, now int) (int, bool) {
	if l.owner != "" && now < l.expiresAt {
		return 0, false
	}
	l.owner = who
	l.expiresAt = now + 10_000
	l.last++
	return l.last, true
}

func (l *lock) write(token int, v string, fencing bool) bool {
	if fencing && token < l.highest {
		return false
	}
	l.highest = max(l.highest, token)
	l.writes = append(l.writes,
		fmt.Sprintf("%s (token %d)", v, token))
	return true
}

func list(s []string) string {
	return "[" + strings.Join(s, ", ") + "]"
}

func pause(fencing bool) {
	l := &lock{last: 32}
	a, _ := l.acquire("A", 0)
	// t=1s: A freezes for 15 s
	b, _ := l.acquire("B", 11_000)
	l.write(b, "invoice by B", fencing)
	// t=16s: A wakes up thinking it still has the lock
	ok := l.write(a, "invoice by A", fencing)
	mode, answer := "off", "REFUSED"
	if fencing {
		mode = "on"
	}
	if ok {
		answer = "accepted"
	}
	fmt.Printf("fencing %s: A %s\n", mode, answer)
	fmt.Println(list(l.writes))
}

func main() {
	pause(false)
	pause(true)
	pspKeys := map[string]bool{}
	var charges []string
	key := "9912001:2026-11-01T03:00:00Z"
	for _, w := range []string{"worker-1", "worker-2"} {
		answer := "PSP returns the original"
		if !pspKeys[key] {
			pspKeys[key] = true
			charges = append(charges, "R$ 39.90 of 4521")
			answer = "new charge"
		}
		fmt.Printf("%s: %s\n", w, answer)
	}
	fmt.Println("charges:", list(charges))
}
```

```output
fencing off: A accepted
[invoice by B (token 34), invoice by A (token 33)]
fencing on: A REFUSED
[invoice by B (token 34)]
worker-1: new charge
worker-2: PSP returns the original
charges: [R$ 39.90 of 4521]
```

```notes
26 = "The one who refuses is the one who holds the data, not the client."
67 = "The PSP remembers the key: the second attempt returns the original charge, without charging again."
```

```ruby name=fencing_token.rb
# lock with lease: increasing token per grant
class Lock
  attr_reader :writes

  def initialize(last:)
    @last = last
    @highest = 0
    @owner = nil
    @writes = []
  end

  def acquire(who, now)
    return if @owner && now < @expires_at

    @owner = who
    @expires_at = now + 10_000
    @last += 1
  end

  def write?(token, value, fencing:)
    return false if fencing && token < @highest

    @highest = [@highest, token].max
    @writes << "#{value} (token #{token})"
    true
  end
end

def gc_pause(fencing:)
  lock = Lock.new(last: 32)
  a = lock.acquire("A", 0)
  # t=1s: A freezes for 15 s
  b = lock.acquire("B", 11_000)
  lock.write?(b, "invoice by B", fencing:)
  # t=16s: A wakes up thinking it still has the lock
  ok = lock.write?(a, "invoice by A", fencing:)
  puts "fencing #{fencing ? "on" : "off"}: " \
       "A #{ok ? "accepted" : "REFUSED"}"
  puts lock.writes.inspect
end

gc_pause(fencing: false)
gc_pause(fencing: true)
psp_keys = Set[]
charges = []
key = "9912001:2026-11-01T03:00:00Z"
%w[worker-1 worker-2].each do |worker|
  is_new = psp_keys.add?(key)
  charges << "R$ 39.90 of 4521" if is_new
  puts "#{worker}: " \
       "#{is_new ? "new charge" : "PSP returns the original"}"
end
puts "charges: #{charges}"
```

```output
fencing off: A accepted
["invoice by B (token 34)", "invoice by A (token 33)"]
fencing on: A REFUSED
["invoice by B (token 34)"]
worker-1: new charge
worker-2: PSP returns the original
charges: ["R$ 39.90 of 4521"]
```

```notes
21 = "The one who refuses is the one who holds the data, not the client."
48 = "The PSP remembers the key: the second attempt returns the original charge, without charging again."
```

```csharp name=fencing_token.cs
RunGcPause(fencing: false);
RunGcPause(fencing: true);

var pspKeys = new HashSet<string>();
List<string> charges = [];
var key = "9912001:2026-11-01T03:00:00Z";
foreach (var worker in (string[])["worker-1", "worker-2"])
{
    var isNew = pspKeys.Add(key);
    if (isNew)
    {
        charges.Add("R$ 39.90 of 4521");
    }
    var result = isNew
        ? "new charge"
        : "PSP returns the original";
    Console.WriteLine($"{worker}: {result}");
}
Console.WriteLine($"charges: [{string.Join(", ", charges)}]");

static void RunGcPause(bool fencing)
{
    var locks = new LeaseLock(lastToken: 32);
    var store = new Store(fencing);
    var a = locks.Acquire(now: 0)!.Value;
    // t=1s: A enters a 15 s GC pause
    var b = locks.Acquire(now: 11_000)!.Value;
    store.Write(b, "invoice by B");
    // t=16s: A wakes up thinking it still has the lock
    var ok = store.Write(a, "invoice by A");
    Console.WriteLine($"fencing {(fencing ? "on" : "off")}: " +
        $"A {(ok ? "accepted" : "REFUSED")}");
    Console.WriteLine($"[{string.Join(", ", store.Writes)}]");
}

// lock with lease: increasing token per grant
class LeaseLock(long lastToken)
{
    private long _lastToken = lastToken;
    private long? _expiresAt;

    public long? Acquire(long now)
    {
        if (now < _expiresAt)
        {
            return null;
        }
        _expiresAt = now + 10_000;
        return ++_lastToken;
    }
}

class Store(bool fencing)
{
    private long _highest;
    public List<string> Writes { get; } = [];

    public bool Write(long token, string value)
    {
        if (fencing && token < _highest)
        {
            return false;
        }
        _highest = Math.Max(_highest, token);
        Writes.Add($"{value} (token {token})");
        return true;
    }
}
```

```output
fencing off: A accepted
[invoice by B (token 34), invoice by A (token 33)]
fencing on: A REFUSED
[invoice by B (token 34)]
worker-1: new charge
worker-2: PSP returns the original
charges: [R$ 39.90 of 4521]
```

```notes
9 = "The PSP remembers the key: the second attempt returns the original charge, without charging again."
60 = "The one who refuses is the one who holds the data, not the client."
```

## incidente-gc.log

{{quiz:c3-incident-1}}

# The queue table ages

- Every status and every heartbeat leaves a dead tuple; if autovacuum can't keep up, the dispatcher's query goes from 2 ms to 400 ms.
- The cause is usually a long transaction holding the xmin; another index doesn't help.
- Retention without DELETE: a daily partition by run_at and a DROP of the whole partition, which is only metadata.

## ideia.md

```md
# The queue table ages
- In PostgreSQL, an UPDATE writes a new version and leaves the old one dead: that is **MVCC** (Multi-Version Concurrency Control). Every status and every heartbeat leaves a dead tuple in the table and in the partial index.
- Autovacuum cleans up, but a long transaction holds the `xmin` horizon.
- Fix: a much smaller `autovacuum_vacuum_scale_factor` on this table only, and hunt the long transaction.
- Retention without `DELETE`: a daily partition by `run_at` and a `DROP` of the whole partition, which is only metadata.
```

```notes
3 = "A `hot_standby_feedback` on a replica also holds the xmin."
5 = "A retry that moves run_at to another day changes the partition: only drop a partition with no live job."
```

```panel
kind = "table"
title = "What to monitor on the queue table"
header = ["Signal", "Why"]
rows = [
  ["dead/live ratio", "the garbage the index carries"],
  ["time since the last autovacuum", "is it keeping up?"],
  ["age of the oldest transaction", "who holds the xmin"],
  ["dispatcher query latency", "the CPU stays low"],
]
```

## incidente-despachante.log

{{quiz:c4-incident-1}}

## Retention.java

```java
public class Retention {
    public static void main(String[] args) {
        long jobsPerDay = 100_000_000L;
        // QUEUED, RUNNING, DONE and 1 heartbeat
        long changes = 4;
        long dead = jobsPerDay * changes;
        long delete = jobsPerDay; // cleans up the DONE
        System.out.println("dead versions per day: "
            + dead);
        System.out.println("cleanup by DELETE: +"
            + delete);
        System.out.println("cleanup by DROP: +0");
    }
}
```

```output
dead versions per day: 400000000
cleanup by DELETE: +100000000
cleanup by DROP: +0
```

```notes
5 = "About 4 versions per job: the status changes 3 times, plus at least one heartbeat."
7 = "A mass DELETE still adds one more dead version per job. DROP generates none."
```

```python name=retention.py
jobs_per_day = 100_000_000
# QUEUED, RUNNING, DONE and 1 heartbeat
changes = 4
dead = jobs_per_day * changes
delete = jobs_per_day  # cleans up the DONE
print(f"dead versions per day: {dead}")
print(f"cleanup by DELETE: +{delete}")
print("cleanup by DROP: +0")
```

```output
dead versions per day: 400000000
cleanup by DELETE: +100000000
cleanup by DROP: +0
```

```notes
3 = "About 4 versions per job: the status changes 3 times, plus at least one heartbeat."
5 = "A mass DELETE still adds one more dead version per job. DROP generates none."
```

```typescript name=retention.ts
const jobsPerDay = 100_000_000;
// QUEUED, RUNNING, DONE and 1 heartbeat
const changes = 4;
const dead = jobsPerDay * changes;
const byDelete = jobsPerDay; // cleans up the DONE
console.log(`dead versions per day: ${dead}`);
console.log(`cleanup by DELETE: +${byDelete}`);
console.log("cleanup by DROP: +0");
```

```output
dead versions per day: 400000000
cleanup by DELETE: +100000000
cleanup by DROP: +0
```

```notes
3 = "About 4 versions per job: the status changes 3 times, plus at least one heartbeat."
5 = "A mass DELETE still adds one more dead version per job. DROP generates none."
```

```kotlin name=retention.kt
fun main() {
    val jobsPerDay = 100_000_000L
    // QUEUED, RUNNING, DONE and 1 heartbeat
    val changes = 4
    val dead = jobsPerDay * changes
    val cleanup = jobsPerDay // cleans up the DONE
    println("dead versions per day: $dead")
    println("cleanup by DELETE: +$cleanup")
    println("cleanup by DROP: +0")
}
```

```output
dead versions per day: 400000000
cleanup by DELETE: +100000000
cleanup by DROP: +0
```

```notes
4 = "About 4 versions per job: the status changes 3 times, plus at least one heartbeat."
8 = "A mass DELETE still adds one more dead version per job. DROP generates none."
```

```go name=retention.go
package main

import "fmt"

func main() {
	jobsPerDay := 100_000_000
	// QUEUED, RUNNING, DONE and 1 heartbeat
	changes := 4
	dead := jobsPerDay * changes
	deleted := jobsPerDay // cleans up the DONE
	fmt.Println("dead versions per day:", dead)
	fmt.Printf("cleanup by DELETE: +%d\n", deleted)
	fmt.Println("cleanup by DROP: +0")
}
```

```output
dead versions per day: 400000000
cleanup by DELETE: +100000000
cleanup by DROP: +0
```

```notes
8 = "About 4 versions per job: the status changes 3 times, plus at least one heartbeat."
10 = "A mass DELETE still adds one more dead version per job. DROP generates none."
```

```ruby name=retention.rb
jobs_per_day = 100_000_000
# QUEUED, RUNNING, DONE and 1 heartbeat
changes = 4
dead = jobs_per_day * changes
deleted = jobs_per_day # cleans up the DONE
puts "dead versions per day: #{dead}"
puts "cleanup by DELETE: +#{deleted}"
puts "cleanup by DROP: +0"
```

```output
dead versions per day: 400000000
cleanup by DELETE: +100000000
cleanup by DROP: +0
```

```notes
3 = "About 4 versions per job: the status changes 3 times, plus at least one heartbeat."
5 = "A mass DELETE still adds one more dead version per job. DROP generates none."
```

```csharp name=retention.cs
const long JobsPerDay = 100_000_000;
// QUEUED, RUNNING, DONE and 1 heartbeat
const long Changes = 4;

var dead = JobsPerDay * Changes;
var byDelete = JobsPerDay; // cleans the DONE
Console.WriteLine($"dead versions per day: {dead}");
Console.WriteLine($"cleanup by DELETE: +{byDelete}");
Console.WriteLine("cleanup by DROP: +0");
```

```output
dead versions per day: 400000000
cleanup by DELETE: +100000000
cleanup by DROP: +0
```

```notes
3 = "About 4 versions per job: the status changes 3 times, plus at least one heartbeat."
6 = "A mass DELETE still adds one more dead version per job. DROP generates none."
```

# Going deeper: what the interviewer digs into

- Lag is the SLI (Service Level Indicator) and the SLO (Service Level Objective) is p99 under 5 s. Blind spot: if nothing executes, there is no sample.
- Only the next occurrence of each cron exists as a job. Misfire is a policy per job type.
- For daylight saving time, declare the policy and store scheduled_for in UTC (Coordinated Universal Time).

## incidente-painel-verde.log

{{quiz:c5-incident-1}}

## DaylightSaving.java

```java
import java.time.*;

public class DaylightSaving {
    static void show(String name, ZonedDateTime z) {
        System.out.println(name + ": "
            + z.toLocalDateTime() + z.getOffset()
            + " = " + z.toInstant());
    }

    public static void main(String[] args) {
        var lisbon = ZoneId.of("Europe/Lisbon");
        var gap = ZonedDateTime.of(
            2026, 3, 29, 1, 30, 0, 0, lisbon);
        show("gap", gap);
        var overlap = ZonedDateTime.of(
            2026, 10, 25, 1, 30, 0, 0, lisbon);
        show("overlap 1st", overlap);
        show("overlap 2nd",
            overlap.withLaterOffsetAtOverlap());
    }
}
```

```output
gap: 2026-03-29T02:30+01:00 = 2026-03-29T01:30:00Z
overlap 1st: 2026-10-25T01:30+01:00 = 2026-10-25T00:30:00Z
overlap 2nd: 2026-10-25T01:30Z = 2026-10-25T01:30:00Z
```

```notes
12 = "At **DST** (Daylight Saving Time), in spring 1:30 doesn't exist: ZonedDateTime pushes it to 2:30."
15 = "In autumn, 1:30 happens twice. It keeps the earlier offset; the second comes from withLaterOffsetAtOverlap."
```

```python name=daylight_saving.py
from datetime import UTC, datetime
from zoneinfo import ZoneInfo


def show(name: str, z: datetime) -> None:
    utc = z.astimezone(UTC)
    # round trip through UTC: the real local time
    local = utc.astimezone(z.tzinfo)
    print(f"{name}: {local.isoformat()} "
          f"= {utc.isoformat()}")


lisbon = ZoneInfo("Europe/Lisbon")
gap = datetime(2026, 3, 29, 1, 30, tzinfo=lisbon)
show("gap", gap)
overlap = datetime(2026, 10, 25, 1, 30, tzinfo=lisbon)
show("overlap 1st", overlap)
show("overlap 2nd", overlap.replace(fold=1))
```

```output
gap: 2026-03-29T02:30:00+01:00 = 2026-03-29T01:30:00+00:00
overlap 1st: 2026-10-25T01:30:00+01:00 = 2026-10-25T00:30:00+00:00
overlap 2nd: 2026-10-25T01:30:00+00:00 = 2026-10-25T01:30:00+00:00
```

```notes
14 = "At **DST** (Daylight Saving Time), 1:30 doesn't exist in spring: Python accepts it, and the round trip through UTC shows 2:30."
18 = "In autumn, 1:30 happens twice. `fold=0`, the default, is the first; `fold=1` is the second."
```

```typescript name=daylight-saving.ts
const lisbon = "Europe/Lisbon";
type Wall = {
  year: number; month: number; day: number;
  hour: number; minute: number;
};

function show(
  name: string,
  wall: Wall,
  disambiguation: "compatible" | "later" = "compatible",
): void {
  const z = Temporal.ZonedDateTime.from(
    { ...wall, timeZone: lisbon },
    { disambiguation },
  );
  const local = z.toPlainDateTime().toString();
  console.log(
    `${name}: ${local}${z.offset} = ${z.toInstant()}`,
  );
}

const gap = {
  year: 2026, month: 3, day: 29, hour: 1, minute: 30,
};
show("gap", gap);
const overlap = {
  year: 2026, month: 10, day: 25, hour: 1, minute: 30,
};
show("overlap 1st", overlap);
show("overlap 2nd", overlap, "later");
```

```output
gap: 2026-03-29T02:30:00+01:00 = 2026-03-29T01:30:00Z
overlap 1st: 2026-10-25T01:30:00+01:00 = 2026-10-25T00:30:00Z
overlap 2nd: 2026-10-25T01:30:00+00:00 = 2026-10-25T01:30:00Z
```

```notes
25 = "At **DST** (Daylight Saving Time), 1:30 doesn't exist in spring: with \"compatible\", the default, Temporal pushes it to 2:30."
30 = "In autumn, 1:30 happens twice. \"compatible\" keeps the first; \"later\" takes the second."
```

```kotlin name=daylightSaving.kt
import java.time.ZoneId
import java.time.ZonedDateTime

fun show(name: String, z: ZonedDateTime) = println(
    "$name: ${z.toLocalDateTime()}${z.offset}" +
        " = ${z.toInstant()}")

fun main() {
    val lisbon = ZoneId.of("Europe/Lisbon")
    val gap = ZonedDateTime.of(
        2026, 3, 29, 1, 30, 0, 0, lisbon)
    show("gap", gap)
    val overlap = ZonedDateTime.of(
        2026, 10, 25, 1, 30, 0, 0, lisbon)
    show("overlap 1st", overlap)
    show("overlap 2nd",
        overlap.withLaterOffsetAtOverlap())
}
```

```output
gap: 2026-03-29T02:30+01:00 = 2026-03-29T01:30:00Z
overlap 1st: 2026-10-25T01:30+01:00 = 2026-10-25T00:30:00Z
overlap 2nd: 2026-10-25T01:30Z = 2026-10-25T01:30:00Z
```

```notes
10 = "At **DST** (Daylight Saving Time), in spring 1:30 doesn't exist: ZonedDateTime pushes it to 2:30."
16 = "In autumn, 1:30 happens twice. It keeps the earlier offset; the second comes from withLaterOffsetAtOverlap."
```

```go name=daylight_saving.go
package main

import (
	"fmt"
	"time"
	_ "time/tzdata" // zones inside the binary
)

func show(name string, t time.Time) {
	fmt.Printf("%s: %s = %s\n", name,
		t.Format("2006-01-02T15:04Z07:00"),
		t.UTC().Format(time.RFC3339))
}

func main() {
	lisbon, err := time.LoadLocation("Europe/Lisbon")
	if err != nil {
		panic(err)
	}
	gap := time.Date(2026, 3, 29, 1, 30, 0, 0, lisbon)
	show("gap", gap)
	first := time.Date(2026, 10, 25, 0, 30, 0, 0,
		time.UTC).In(lisbon)
	show("overlap 1st", first)
	show("overlap 2nd", first.Add(time.Hour))
}
```

```output
gap: 2026-03-29T02:30+01:00 = 2026-03-29T01:30:00Z
overlap 1st: 2026-10-25T01:30+01:00 = 2026-10-25T00:30:00Z
overlap 2nd: 2026-10-25T01:30Z = 2026-10-25T01:30:00Z
```

```notes
20 = "At **DST** (Daylight Saving Time), 1:30 doesn't exist in spring: `time.Date` returns no error and here gives 2:30. Its docs don't guarantee which side."
22 = "In autumn 1:30 happens twice, one hour apart. From local time alone, `time.Date` picks one without telling, so I start from UTC."
```

```ruby name=daylight_saving.rb
require "active_support"
require "active_support/time"

def show(name, time)
  puts "#{name}: #{time.strftime("%FT%R%:z")} " \
       "= #{time.utc.iso8601}"
end

lisbon = ActiveSupport::TimeZone["Europe/Lisbon"]
show("gap", lisbon.local(2026, 3, 29, 1, 30))
show("overlap 1st", lisbon.local(2026, 10, 25, 1, 30))
# 2nd time: the block picks the last period
wall = Time.utc(2026, 10, 25, 1, 30)
utc = lisbon.tzinfo.local_to_utc(wall, &:last)
show("overlap 2nd", utc.in_time_zone(lisbon))
```

```output
gap: 2026-03-29T02:30+01:00 = 2026-03-29T01:30:00Z
overlap 1st: 2026-10-25T01:30+01:00 = 2026-10-25T00:30:00Z
overlap 2nd: 2026-10-25T01:30+00:00 = 2026-10-25T01:30:00Z
```

```notes
10 = "At **DST** (Daylight Saving Time), in spring 1:30 doesn't exist: `ActiveSupport::TimeZone#local` pushes it to 2:30."
11 = "In autumn, 1:30 happens twice. `local` keeps the first; the second comes from `local_to_utc` with a block that picks the last period."
```

```csharp name=daylight_saving.cs
using System.Globalization;

var lisbon = TimeZoneInfo.FindSystemTimeZoneById("Europe/Lisbon");

var gap = new DateTime(2026, 3, 29, 1, 30, 0);
Show("gap", new DateTimeOffset(gap, lisbon.GetUtcOffset(gap)));

var overlap = new DateTime(2026, 10, 25, 1, 30, 0);
var offsets = lisbon.GetAmbiguousTimeOffsets(overlap)
    .OrderDescending()
    .ToArray();
Show("overlap 1st", new DateTimeOffset(overlap, offsets[0]));
Show("overlap 2nd", new DateTimeOffset(overlap, offsets[1]));

void Show(string name, DateTimeOffset moment)
{
    var local = TimeZoneInfo.ConvertTime(moment, lisbon);
    var culture = CultureInfo.InvariantCulture;
    Console.WriteLine($"{name}: " +
        local.ToString("yyyy-MM-ddTHH:mmzzz", culture) + " = " +
        moment.UtcDateTime.ToString("s", culture) + "Z");
}
```

```output
gap: 2026-03-29T02:30+01:00 = 2026-03-29T01:30:00Z
overlap 1st: 2026-10-25T01:30+01:00 = 2026-10-25T00:30:00Z
overlap 2nd: 2026-10-25T01:30+00:00 = 2026-10-25T01:30:00Z
```

```notes
6 = "At **DST** (Daylight Saving Time), 1:30 doesn't exist in spring: `IsInvalidTime` says so, yet `GetUtcOffset` still answers +00:00, which shows as 2:30."
9 = "In autumn 1:30 happens twice. `GetUtcOffset` alone picks standard time, the second; `GetAmbiguousTimeOffsets` gives both."
```

## ideia.md

```md
# Crons, misfire, precision and fairness
- Millions of crons: only the next occurrence exists as a job. On dispatch, the same transaction computes the following one.
- A unique on `(schedule_id, scheduled_for)` makes a repeated expansion harmless. A year of hourly crons would be ~44 billion rows.
- **Misfire**: the daily close runs once on return; the stale reminder is discarded. The backlog drains with a throughput limit.
```

```panel
kind = "table"
title = "Precision and fairness"
header = ["Problem", "Way out"]
rows = [
  ["100 ms precision", "two levels: durable table and in-memory timer, through the same claim"],
  ["one tenant takes everything", "quota at creation and round-robin at dispatch, with a concurrency limit"],
]
```
