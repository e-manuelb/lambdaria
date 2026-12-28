+++
title = "Puma in production"
npc = "Master Amália Timoneira"
hello = [
  "A full boat needs more oars, not more shouting.",
  "Every deploy is a change of crew at sea. Do it without dropping anyone.",
]
after = "Steady hands. The boat keeps moving while the crew changes."

[techniques.ruby-pool-matches-threads]
name = "Threads per worker match the pool size"
desc = "Each thread that queries needs a connection, so the pool covers all of them."

[techniques.ruby-preload-for-copy-on-write]
name = "preload_app! for copy-on-write"
desc = "Load once before forking, and open connections and threads in each worker."

[techniques.ruby-drain-on-sigterm]
name = "Drain on SIGTERM"
desc = "A stopping worker finishes what it is serving before it leaves."

[techniques.ruby-restart-bloated-workers]
name = "Restart workers that bloat"
desc = "Give each worker a memory limit and replace it, while you look for the cause."
+++

# Workers times threads

- A master process and its workers.
- Threads inside each worker.

## idea.md

```md
# Workers times threads
- Puma runs as one master process that forks **workers**. Each worker is a full Ruby process with its own thread pool.
- `threads 3, 3` sets the minimum and maximum of that pool, per worker. Requests served at once can reach workers times maximum threads.
- `WEB_CONCURRENCY` sets the worker count when the config does not.
- Inside a worker the GVL lets one thread run Ruby code at a time. Threads help while requests wait on a database or another service, not while they compute.
- To compute in parallel, add workers, up to what the cores and the memory allow.
- See the Puma docs, README.
```

## puma.rb

```ruby
# config/puma.rb
threads_count = ENV.fetch("RAILS_MAX_THREADS", 3).to_i
threads threads_count, threads_count
workers ENV.fetch("WEB_CONCURRENCY", 2).to_i
port ENV.fetch("PORT", 3000)
```

## processes.rb

```ruby
readers = Array.new(2) do
  reader, writer = IO.pipe
  fork do
    reader.close
    Array.new(3) { Thread.new { writer.puts(Process.pid) } }.each(&:join)
  end
  writer.close
  reader
end

lines = readers.flat_map(&:readlines)
Process.waitall
puts "processes: #{lines.uniq.size}"
puts "threads: #{lines.size}"
```

```output
processes: 2
threads: 6
```

```notes
3 = "A child process, like a worker."
5 = "Three threads inside it."
```

# Preload and copy-on-write

- Load once, then fork.
- What does not survive a fork.

## idea.md

```md
# Preload and copy-on-write
- With `preload_app!` the master loads the application and then forks. Recent Puma versions do this by default with more than one worker.
- The operating system shares memory pages between parent and child, and copies a page only when one of them writes to it (**copy-on-write**). Loaded code and data can stay shared.
- A fork copies only the thread that called it. A thread started while loading does not exist in the workers.
- A socket or file opened before the fork is shared by every child, which mixes their reads and writes. Open them per worker, in `before_worker_boot`.
- Rails discards inherited Active Record connections in a forked child; other clients are your job.
- See the Puma docs, \"Deployment engineering for Puma\".
```

## puma_preload.rb

```ruby
# config/puma.rb
workers 3
preload_app!

before_fork do
  # close the connections the master opened
  ActiveRecord::Base.connection_handler.clear_all_connections!
end

before_worker_boot do
  # each worker opens its own
  $events = EventClient.connect(ENV.fetch("EVENTS_URL"))
end
```

## inheritance.rb

```ruby
require "tempfile"

rates = { "kg" => 3 }
file = Tempfile.new("boot")
file.write("abcdef")
file.rewind

child = fork do
  puts "child sees rate #{rates.fetch("kg")}"
  puts "child reads #{file.sysread(3)}"
end
Process.wait(child)
puts "parent reads #{file.sysread(3)}"
```

```output
child sees rate 3
child reads abc
parent reads def
```

```notes
3 = "Loaded before the fork."
10 = "Reads from the shared descriptor."
13 = "The position had already moved."
```

## incident-rates.log

{{quiz:c2-incident-1}}

# The connection pool

- One pool in each process.
- A connection per busy thread.

## idea.md

```md
# The connection pool
- Active Record keeps a pool of database connections in each process. A thread borrows one and gives it back.
- Its size is `max_connections` in the database config (older configs call it `pool`), 5 by default.
- Size it for every thread of the process that queries: Puma's maximum threads, plus any thread of your own.
- A thread that finds the pool empty waits for `checkout_timeout` seconds (5 by default), then raises `ActiveRecord::ConnectionTimeoutError`.
- The database sees the sum: machines times workers times pool size. Keep it under the server's limit.
- See the Rails Guides, \"Configuring Rails Applications\" (database pooling).
```

## pool.rb

```ruby
require "active_record"

def connect(size)
  ActiveRecord::Base.establish_connection(
    url: ENV.fetch("DATABASE_URL"), max_connections: size, checkout_timeout: 0.2
  )
end

def hold_connection(held, release)
  Thread.new do
    ActiveRecord::Base.with_connection do |db|
      db.select_value("SELECT 1")
      held << true
      release.pop
    end
  end
end

def second_query
  Thread.new do
    ActiveRecord::Base.with_connection { |db| db.select_value("SELECT 2") }
  rescue ActiveRecord::ConnectionTimeoutError
    "timed out"
  end.value
end

def run(size)
  connect(size)
  held = Queue.new
  release = Queue.new
  first = hold_connection(held, release)
  held.pop
  puts "pool of #{size}: #{second_query}"
  release << true
  first.join
end

run(1)
run(2)
```

```output
pool of 1: timed out
pool of 2: 2
```

```notes
13 = "The first thread keeps its connection."
21 = "Nothing free within 0.2 s."
39 = "Too small, then big enough."
```

## trap_pool.rb

{{quiz:c3-trap-1}}

## incident-wait.log

{{quiz:c3-incident-1}}

# Restarts without dropped requests

- Finish, then leave.
- Replace a worker that grew.

## idea.md

```md
# Restarts without dropped requests
- On `SIGTERM`, Puma stops accepting work, lets the workers finish their requests and exits. `worker_shutdown_timeout` (30 s by default) bounds the wait.
- `SIGKILL` cannot be caught: the request in progress is lost. Platforms have a stop timeout of their own, and send it when your shutdown is still running at the end of it.
- A worker whose memory keeps growing can be replaced alone: a check reads that worker's memory and, past a limit, sends it `SIGTERM`; the master starts a new one.
- A container or service memory limit counts master and workers together and kills with `SIGKILL`, with no drain: keep it as the last barrier.
- A restart hides a leak; it does not fix it.
- `worker_timeout` replaces a worker that stops checking in.
- Compare: Lambdaria's server is one process running Tokio tasks; `shutdown_signal` in `crates/server/src/main.rs` waits for Ctrl-C or SIGTERM, and `with_graceful_shutdown` drains.
- See the Puma docs, \"Signals\".
```

## drain.rb

```ruby
def serve(ready, reply)
  stopping = false
  trap("TERM") { stopping = true }
  ready.puts "serving"
  sleep 0.2
  reply.puts "reply sent"
  reply.puts "then exit" if stopping
end

def start_worker
  ready, ready_in = IO.pipe
  replies, reply = IO.pipe
  pid = fork do
    replies.close
    serve(ready_in, reply)
  end
  [ready_in, reply].each(&:close)
  ready.gets
  [pid, replies]
end

def stop_with(signal)
  pid, replies = start_worker
  Process.kill(signal, pid)
  Process.wait(pid)
  lines = replies.readlines(chomp: true)
  puts "#{signal}: #{lines.empty? ? "no reply" : lines.join(", ")}"
end

stop_with("TERM")
stop_with("KILL")
```

```output
TERM: reply sent, then exit
KILL: no reply
```

```notes
3 = "The handler only takes note."
5 = "The work goes on."
31 = "KILL runs no handler."
```

## puma_restart.rb

```ruby
# config/puma.rb
# how long a stopping worker may take
worker_shutdown_timeout 30
# a worker silent for longer is replaced
worker_timeout 60
```

## incident-deploy.log

{{quiz:c4-incident-1}}

# Extra: YJIT and capacity

- Memory per worker.
- Threads, workers or machines.

## idea.md

```md
# Extra: YJIT and capacity
- YJIT makes Ruby code run faster and uses more memory in each worker. Measure both on your own service.
- Memory per worker times workers, plus the master and everything else on the machine, must fit in RAM.
- More threads are cheap in memory but share one GVL, and with little waiting they raise latency.
- More workers use the cores and cost memory. More machines cost money and add connections to the database.
- Rails collects production guidance in its guide, \"Tuning Performance for Deployment\".
```

## production.sh

```bash
# YJIT on, three workers of three threads
RUBY_YJIT_ENABLE=1 WEB_CONCURRENCY=3 RAILS_MAX_THREADS=3 bundle exec puma

# memory of each process, in KB
ps -A -o pid,rss,command | grep '[p]uma'
```

## incident-memory.log

{{quiz:c5-incident-1}}
