+++
title = "Fibers and Async"
npc = "Master Ciro Fonte"
hello = [
  "Sit by the spring. Here one bather steps out so another can step in.",
  "Nobody is pushed out of the water: each one leaves when there is nothing to do but wait.",
]
after = "Good. Now you wait for many things at once, with a limit and a deadline."

[techniques.ruby-fibers-for-waits-threads-for-blocking]
name = "Fibers for waits, threads for what blocks"
desc = "Use fibers when the calls cooperate with the scheduler; give a library that does not its own thread."

[techniques.ruby-timeout-every-async-task]
name = "Give every `Async` task a deadline"
desc = "`with_timeout` ends a wait that would otherwise last forever."

[techniques.ruby-bound-the-fan-out]
name = "Bound the fan-out"
desc = "An `Async::Semaphore` caps how many tasks reach a service at the same time."
+++

# Stop and go on

- A fiber pauses where you say.
- `resume` brings it back.

## ideia.md

```md
# Stop and go on
- A `Fiber` is a block that can pause in the middle and continue later, on the same thread.
- `resume` runs it until `Fiber.yield` or the end. The value yielded, or the block's last value, is what `resume` returns.
- The conversation goes both ways: what you pass to the next `resume` is what the paused `yield` returns.
- Resuming a finished fiber raises `FiberError`. See the Ruby docs, "Fiber".
```

## bread.rb

```ruby
baker = Fiber.new do
  Fiber.yield "knead"
  Fiber.yield "rest"
  "bake"
end

3.times { puts baker.resume }
puts "alive: #{baker.alive?}"

begin
  baker.resume
rescue FiberError => e
  puts e.message
end
```

```output
knead
rest
bake
alive: false
attempt to resume a terminated fiber
```

```notes
1 = "Nothing runs yet."
8 = "The block has returned: the fiber is over."
```

# The fiber scheduler

- A wait hands over the thread.
- `async` provides the scheduler.

## ideia.md

```md
# The fiber scheduler
- A fiber scheduler, installed for a thread with `Fiber.set_scheduler`, lets a waiting fiber step aside so another can run.
- The `async` gem brings one. `Sync { }` and `Async { }` run tasks under it, and `task.async { }` starts a child task, which runs at once until it first waits.
- `sleep` and Ruby's own socket or pipe reads cooperate. A call into a C extension that waits on its own does not, and stalls the whole thread.
- `task.wait` waits for a task and gives its value. See the Ruby docs, "Fiber::Scheduler", and the async docs.
```

## kitchen.rb

```ruby
require "async"

puts "outside: #{Fiber.scheduler.inspect}"

Sync do |task|
  puts "inside: #{Fiber.scheduler.class}"

  pots = %w[rice beans].map do |food|
    task.async do
      sleep 0.1
      "#{food} ready"
    end
  end

  puts pots.map(&:wait)
end
```

```output
outside: nil
inside: Async::Reactor
rice ready
beans ready
```

```notes
10 = "Each task waits here without holding the thread."
15 = "Results in creation order."
```

## incident-weather.log

{{quiz:c2-incident-1}}

# Many at once, within limits

- A barrier waits for a group.
- A semaphore caps it.

## ideia.md

```md
# Many at once, within limits
- `Async::Barrier` groups tasks: `barrier.async { }` starts one and `barrier.wait` waits for all of them, raising the failures.
- `Async::Semaphore.new(n)` lets only `n` tasks at a time past `acquire`, or past its own `async`.
- Without a limit, a thousand items mean a thousand requests at once, and the other side may refuse.
- In Lambdaria, the server runs each connection as a Tokio task: see `crates/server/src/ws.rs`.
```

## lodge.rb

```ruby
require "async"
require "async/barrier"
require "async/semaphore"
require "socket"

def serve(server, task)
  loop do
    client = server.accept
    task.async do
      client.puts "welcome #{client.gets.chomp}"
      client.close
    end
  end
end

def arrive(port, name)
  socket = TCPSocket.new("127.0.0.1", port)
  socket.puts name
  socket.gets.chomp.tap { socket.close }
end

server = TCPServer.new("127.0.0.1", 0)

Sync do |task|
  door = task.async { serve(server, task) }
  barrier = Async::Barrier.new
  limit = Async::Semaphore.new(2, parent: barrier)
  guests = %w[Ana Bia Caio].map do |name|
    limit.async { arrive(server.addr[1], name) }
  end
  barrier.wait
  puts guests.map(&:wait)
  door.stop
end
```

```output
welcome Ana
welcome Bia
welcome Caio
```

```notes
22 = "A port chosen by the system, on this machine only."
27 = "Two guests at the desk."
```

## incident-rates.log

{{quiz:c3-incident-1}}

# Deadlines

- `with_timeout` sets a deadline.
- `ensure` still runs.

## ideia.md

```md
# Deadlines
- `task.with_timeout(seconds) { }` raises `Async::TimeoutError` inside the block when the time is up.
- The interruption lands where the task is waiting. `ensure` runs on the way out, so release resources there.
- `task.stop` cancels a task from outside, also at its next wait.
- Do not swallow that error with a broad `rescue` inside the block: the work would carry on without a deadline.
```

## ferry.rb

```ruby
require "async"

Sync do |task|
  task.with_timeout(0.1) do
    puts "waiting for the ferry"
    sleep 5
  ensure
    puts "rope released"
  end
rescue Async::TimeoutError => e
  puts "gave up: #{e.message}"
end

Sync do |task|
  watch = task.async { loop { sleep 0.05 } }
  watch.stop
  puts "watch stopped: #{watch.stopped?}"
end
```

```output
waiting for the ferry
rope released
gave up: execution expired
watch stopped: true
```

```notes
6 = "The deadline arrives while it waits."
15 = "This loop never ends on its own."
```

## incident-hung.log

{{quiz:c4-incident-1}}

# Extra: what blocks

- Some calls ignore the scheduler.
- A thread can carry them.

## ideia.md

```md
# Extra: what blocks
- `Fiber.blocking { }` turns cooperation off inside the block. It shows what a stubborn C call does to the other tasks.
- Fibers are cheap and suit many waits. A library that blocks needs a thread of its own, whose `value` a task can wait for without stalling the rest.
- Gems such as `async-websocket` build long-lived connections on this model.
```

## stubborn.rb

```ruby
require "async"

def visit(count, pause)
  count[:now] += 1
  count[:most] = count.values.max
  pause.call
  count[:now] -= 1
end

def peak(pause)
  count = { now: 0, most: 0 }
  Sync do |task|
    Array.new(3) { task.async { visit(count, pause) } }.each(&:wait)
  end
  count[:most]
end

puts "cooperating: #{peak(-> { sleep 0.05 })}"
puts "blocking: #{peak(-> { Fiber.blocking { sleep 0.05 } })}"
```

```output
cooperating: 3
blocking: 1
```

```notes
19 = "One wait at a time."
```

## trap-sensors.rb

{{quiz:c5-trap-1}}
