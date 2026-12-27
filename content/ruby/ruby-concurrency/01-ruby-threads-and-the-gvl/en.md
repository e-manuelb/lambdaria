+++
title = "Threads and the GVL"
npc = "Master Iara Vapor"
hello = [
  "Many springs boil at once on this island.",
  "Only one hand stirs the pot, and even so the soup can spoil.",
]
after = "Well stirred: wait for each thread, guard the data and give the queue a size."

[techniques.ruby-join-every-thread]
name = "`join` every thread you start"
desc = "Wait for each thread with `join` or `value`. It also hands you the error it raised."

[techniques.ruby-gvl-is-not-thread-safety]
name = "The GVL does not make your code thread-safe"
desc = "A thread can lose the GVL between reading a value and writing it back."

[techniques.ruby-mutex-guards-the-data]
name = "A mutex guards the data, not the code"
desc = "Every read and write of the same data goes through the same `Mutex`."

[techniques.ruby-queue-not-shared-array]
name = "`Queue` instead of a shared array"
desc = "Hand work between threads with a `Queue`, which waits and wakes them for you."

[techniques.ruby-sizedqueue-bounds-work]
name = "Bound work with `SizedQueue`"
desc = "A queue with a maximum size makes a fast producer wait."
+++

# Start and wait

- `Thread.new` runs a block alongside.
- `join` waits; `value` waits and returns.

## ideia.md

```md
# Start and wait
- `Thread.new { }` starts the block in a new thread and returns at once. Arguments given to `new` become the block's parameters.
- `join` waits for the thread to end. `value` also waits and gives the block's last result.
- An error that ends a thread is raised again in whoever calls `join` or `value`. It is also reported on standard error, unless `report_on_exception` is `false`.
- When the main program ends, the other threads are killed, finished or not. See the Ruby docs, "Thread".
```

## teas.rb

```ruby
herbs = %w[mint sage]

kettles = herbs.map do |herb|
  Thread.new(herb) do |name|
    sleep 0.05
    "tea of #{name}"
  end
end

puts kettles.map(&:value)
```

```output
tea of mint
tea of sage
```

```notes
4 = "One thread per herb."
10 = "Waits, in the order of the array."
```

## leaving.rb

```ruby
Thread.new do
  sleep 5
  puts "soup ready"
end

puts "closing the inn"
```

```output
closing the inn
```

```notes
2 = "Nobody waits for this thread."
```

# The GVL

- One thread runs Ruby code at a time.
- Waiting gives the turn away.

## ideia.md

```md
# The GVL
- CRuby has a Global VM Lock, the GVL: inside one Ractor, only the thread holding it runs Ruby code.
- A thread releases it while it waits for something outside: `sleep`, a socket, a file, a database reply.
- So several waits can happen together, while Ruby calculations take turns, one at a time.
- `status` shows what a thread is doing, such as `"run"` or `"sleep"`.
- In Lambdaria's Rust, shared mutable data without a lock or an atomic does not even compile: compare `Arc<Mutex<_>>`.
```

## waiting.rb

```ruby
threads = Array.new(4) do
  Thread.new { sleep }
end

sleep 0.01 until threads.all? { |t| t.status == "sleep" }
puts "waiting at the same time: #{threads.size}"
threads.each(&:wakeup).each(&:join)
```

```output
waiting at the same time: 4
```

```notes
2 = "`sleep` with no time waits until woken."
5 = "All four are waiting together."
```

# Races

- `+=` is several steps.
- A `Mutex` makes them one.

## ideia.md

```md
# Races
- `@total += x` reads `@total`, computes `x`, adds and writes. Another thread can run between those steps, and then one update is lost.
- The GVL protects the interpreter, not your data. It says nothing about where your thread is interrupted.
- `Mutex#synchronize { }` lets one thread at a time into the block and releases the lock even if it raises.
- Use the same mutex in every place that touches the same data. See the Ruby docs, "Thread::Mutex".
```

## toll.rb

```ruby
class Booth
  attr_reader :loose, :safe

  def initialize
    @loose = 0
    @safe = 0
    @lock = Mutex.new
  end

  def fee
    sleep 0.05
    10
  end

  def pass
    @loose += fee
    @lock.synchronize { @safe += fee }
  end
end

booth = Booth.new
Array.new(3) { Thread.new { booth.pass } }.each(&:join)
puts "without lock: #{booth.loose}"
puts "with lock: #{booth.safe}"
```

```output
without lock: 10
with lock: 30
```

```notes
11 = "Every thread has already read the old total."
17 = "Read, compute and write inside."
```

## incident-hits.log

{{quiz:c3-incident-1}}

# Queues between threads

- `Queue` waits and wakes.
- `SizedQueue` holds only so much.

## ideia.md

```md
# Queues between threads
- `Queue` is safe to share. `<<` adds, `pop` removes and, when empty, waits for the next item.
- `close` says nothing more will come. What is inside can still be taken; after that `pop` returns `nil` at once. Adding to it raises `ClosedQueueError`.
- `SizedQueue.new(n)` holds at most `n` items: `<<` waits while it is full. That pushes back on a fast producer.
- See the Ruby docs, "Thread::Queue" and "Thread::SizedQueue".
```

## bakery.rb

```ruby
shelf = SizedQueue.new(2)

seller = Thread.new do
  sold = []
  while (bread = shelf.pop)
    sold << bread
  end
  sold
end

1.upto(5) { |n| shelf << "loaf #{n}" }
shelf.close
puts seller.value.join(", ")
```

```output
loaf 1, loaf 2, loaf 3, loaf 4, loaf 5
```

```notes
1 = "At most two loaves waiting."
12 = "The `nil` that follows ends the loop."
```

## incident-memory.log

{{quiz:c4-incident-1}}

# Extra: build once

- `||=` is not one step.
- A condition variable waits for news.

## ideia.md

```md
# Extra: build once
- `@x ||= build` checks `@x` and, if it is empty, builds and writes. Two threads can both find it empty.
- A value built before any thread starts has nothing to race for; a lazy one is shared data like any other.
- `ConditionVariable` lets a thread sleep, releasing a mutex, until another calls `signal` or `broadcast`. `Queue` covers most of those cases with less code.
```

## gate.rb

```ruby
lock = Mutex.new
opened = ConditionVariable.new
open = false

guest = Thread.new do
  lock.synchronize do
    opened.wait(lock) until open
    "guest goes in"
  end
end

lock.synchronize do
  open = true
  opened.broadcast
end
puts guest.value
```

```output
guest goes in
```

```notes
7 = "Check again after waking."
```

## trap-routes.rb

{{quiz:c5-trap-1}}

## incident-thumbnails.log

{{quiz:c5-incident-1}}
