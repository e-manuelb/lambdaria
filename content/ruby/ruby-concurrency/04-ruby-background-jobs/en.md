+++
title = "Background jobs"
npc = "Master Bento Geiser"
hello = [
  "A geyser answers at its own hour, not when you knock.",
  "Leave the request with me and go. It may be done twice, so write it well.",
]
after = "Well done. Your work can now be repeated, retried and shared among workers without harm."

[techniques.ruby-idempotent-jobs]
name = "Make jobs idempotent"
desc = "Running the job twice has the same effect as running it once."

[techniques.ruby-retry-jobs-with-limit]
name = "Retry jobs with a limit and a pause"
desc = "`retry_on` with a number of attempts and a wait, so a broken job ends up set aside."

[techniques.ruby-skip-locked-job-table]
name = "Claim table jobs with `SKIP LOCKED`"
desc = "`FOR UPDATE SKIP LOCKED` lets each worker take a different row without waiting."
+++

# Later, not now

- Slow work leaves the request.
- It may run more than once.

## ideia.md

```md
# Later, not now
- A background job is work the application writes down and does later, in another process, so the person is not kept waiting.
- Many queues promise at-least-once delivery: they keep a job until a worker confirms it finished, and deliver it again if the worker dies first.
- So none is lost, and some arrive twice. Not every queue promises this: read what yours does.
```

## redelivery.rb

```ruby
queue = ["sweep the hall"]
attempts = 0

until queue.empty?
  job = queue.first
  attempts += 1
  puts "doing: #{job}"
  next puts "worker died before confirming" if attempts == 1

  queue.shift
end
```

```output
doing: sweep the hall
worker died before confirming
doing: sweep the hall
```

```notes
5 = "Read it, but keep it in the queue."
10 = "Removed only after the confirmation."
```

# Active Job

- `perform_later` only enqueues.
- Retries need a limit.

## ideia.md

```md
# Active Job
- An Active Job class defines `perform`. `perform_later` puts it in the queue of the configured adapter; its arguments must be serializable.
- The test adapter keeps the jobs in a list, so a program can look at them and run them.
- `retry_on SomeError, attempts: 3` enqueues it again after a wait, which can grow. When the attempts are used up, the error gets out.
- `discard_on` drops a job whose error no retry can fix. See the Rails Guides, "Active Job Basics".
```

## welcome.rb

```ruby
require "active_job"

ActiveJob::Base.logger = Logger.new(nil)
ActiveJob::Base.queue_adapter = :test

class MailboxJob < ActiveJob::Base
  retry_on IOError, attempts: 3

  def perform(name)
    puts "attempt #{executions}: #{name}"
    raise IOError, "mail server is down"
  end
end

MailboxJob.perform_later("Ana")
jobs = ActiveJob::Base.queue_adapter.enqueued_jobs
puts "waiting: #{jobs.size}"

begin
  ActiveJob::Base.execute(jobs.shift) while jobs.any?
rescue IOError => e
  puts "gave up: #{e.message}"
end
```

```output
waiting: 1
attempt 1: Ana
attempt 2: Ana
attempt 3: Ana
gave up: mail server is down
```

```notes
15 = "Nothing runs here."
20 = "Each retry puts a new entry in the list."
```

## trap-receipt.rb

{{quiz:c2-trap-1}}

## incident-queue.log

{{quiz:c2-incident-1}}

# Safe to repeat

- A key says it was done.
- The database enforces it.

## ideia.md

```md
# Safe to repeat
- An idempotent job has the same effect whether it runs once or twice.
- Choose a key that names the work, such as the order number, and give it a `PRIMARY KEY` or `UNIQUE` column.
- `INSERT ... ON CONFLICT DO NOTHING` adds no row when the key is already there, and `cmd_tuples` says how many were added.
- Record the key and the effect together, in one transaction, whenever the effect is in the same database.
- Compare with Lambdaria's core master on idempotency, the `idempotency-key` technique, if you have it.
```

## charge.rb

```ruby
require "pg"

db = PG.connect(ENV.fetch("DATABASE_URL"))
db.exec("CREATE TABLE charges (order_id text PRIMARY KEY, cents int)")

def charge(db, order_id, cents)
  result = db.exec_params(
    "INSERT INTO charges VALUES ($1, $2) ON CONFLICT DO NOTHING", [order_id, cents]
  )
  result.cmd_tuples == 1 ? "charged" : "already charged"
end

2.times { puts charge(db, "A-17", 500) }
p db.exec("SELECT * FROM charges").values
```

```output
charged
already charged
[["A-17", "500"]]
```

```notes
4 = "One row per order, whatever happens."
10 = "Zero means it was already there."
```

## incident-charge.log

{{quiz:c3-incident-1}}

# A queue in a table

- Lock the row you take.
- Skip the ones taken.

## ideia.md

```md
# A queue in a table
- A table can be the queue. A worker opens a transaction, selects one pending row with `FOR UPDATE`, does the work, marks it and commits.
- `FOR UPDATE` locks the row until the transaction ends. `SKIP LOCKED` makes others jump over it instead of waiting.
- If a worker's connection dies, its transaction is rolled back and the row is free again.
- See the PostgreSQL docs, "SELECT", section "The Locking Clause".
```

## claim.rb

```ruby
require "pg"

first = PG.connect(ENV.fetch("DATABASE_URL"))
second = PG.connect(ENV.fetch("DATABASE_URL"))
first.exec("CREATE TABLE tasks (id int PRIMARY KEY, done boolean DEFAULT false)")
first.exec("INSERT INTO tasks (id) VALUES (1), (2), (3)")

CLAIM = "SELECT id FROM tasks WHERE NOT done ORDER BY id LIMIT 1 FOR UPDATE SKIP LOCKED".freeze

workers = [first, second]
workers.each do |db|
  db.exec("BEGIN")
  puts "took job #{db.exec(CLAIM).getvalue(0, 0)}"
end
first.exec("COMMIT")
second.exec("COMMIT")
```

```output
took job 1
took job 2
```

```notes
8 = "One row, and only if nobody holds it."
12 = "Two open transactions at the same time."
```

## incident-twice.log

{{quiz:c4-incident-1}}

# Extra: workers

- A pool runs many at once.
- Stop by finishing first.

## ideia.md

```md
# Extra: workers
- `Concurrent::FixedThreadPool` keeps a few threads and hands them the blocks you `post`.
- `Concurrent::Promises.future { }` runs a block and keeps what came of it: `value` for the result, `reason` for the error, such as an `ArgumentError`.
- A graceful shutdown stops taking new work, gives the running jobs some time and puts the unfinished ones back.
- Sidekiq (Redis, LGPL license) and Solid Queue (a database, the Rails 8 default) are two queues built on these ideas.
- See the concurrent-ruby docs, "Thread Pools".
```

## shutdown.rb

```ruby
require "concurrent"

pool = Concurrent::FixedThreadPool.new(2)
done = Concurrent::Array.new
%w[towels soap robes].each do |item|
  pool.post { sleep 0.05 and done << item }
end

pool.shutdown
puts "accepts more: #{pool.running?}"
pool.wait_for_termination(5)
puts "finished: #{done.sort.join(", ")}"
```

```output
accepts more: false
finished: robes, soap, towels
```

```notes
9 = "No new work from here on."
11 = "Gives the running tasks up to 5 seconds."
```
