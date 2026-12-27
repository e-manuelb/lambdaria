+++
title = "Ractors"
npc = "Master Dalva Arenito"
hello = [
  "Each pool here has its own stove and its own spoon.",
  "What crosses from one to the other is copied, frozen or handed over for good.",
]
after = "Well done. Several pools boil side by side, and nothing spills between them."

[techniques.ruby-share-before-sending-to-ractor]
name = "Make data shareable before sharing it"
desc = "`Ractor.make_shareable` freezes an object all the way down, so Ractors can use the same one."

[techniques.ruby-ractors-for-cpu]
name = "Ractors for CPU, not for waiting"
desc = "Ractors run Ruby on several cores. Waits already overlap with threads or fibers."

[techniques.ruby-results-through-ports]
name = "Results come back through a port"
desc = "The `Ractor` that creates a `Ractor::Port` receives from it; the others only send."
+++

# A lock of its own

- Each Ractor has its own GVL.
- Outer variables stay outside.

## ideia.md

```md
# A lock of its own
- `Ractor.new { }` runs a block with its own lock, so two Ractors can run Ruby at the same time on different cores.
- The block cannot reach outer local variables: `Ractor.new` raises `ArgumentError`. Pass what it needs as arguments.
- `value` waits for the Ractor and gives the block's result; `join` only waits.
- Ruby prints a warning that the API is experimental. See the Ruby docs, "Ractor".
```

## isolated.rb

```ruby
limit = 10

begin
  Ractor.new { limit * 2 }
rescue ArgumentError => e
  puts e.message
end

doubled = Ractor.new(limit) { |n| n * 2 }
puts doubled.value
```

```output
can not isolate a Proc because it accesses outer variables (limit).
20
```

```notes
5 = "Refused before it starts."
9 = "The value goes in as an argument."
```

# What crosses

- Frozen all the way down is shared.
- The rest is copied or moved.

## ideia.md

```md
# What crosses
- A shareable object is frozen all the way down, and Ractors use that very object. `Ractor.make_shareable` freezes it deeply.
- Anything else passed to a Ractor is copied: changes on one side are not seen on the other.
- `send(object, move: true)` hands the object over instead. The sender can no longer use it: a call raises `Ractor::MovedError`.
- Rust checks this at compile time with `Send` and `Sync`; Ruby checks when the program runs. See the docs, "ractor.md".
```

## crossing.rb

```ruby
basket = [["fig"]]

worker = Ractor.new do
  mine = Ractor.receive
  mine.first << "plum"
  mine
end
worker.send(basket)
puts "theirs: #{worker.value}"
puts "ours: #{basket}"

puts Ractor.shareable?(basket)
Ractor.make_shareable(basket)
puts Ractor.shareable?(basket)
puts basket.first.first.frozen?
```

```output
theirs: [["fig", "plum"]]
ours: [["fig"]]
false
true
true
```

```notes
8 = "A plain `send` copies."
13 = "Freezes every object inside."
```

## incident-moved.log

{{quiz:c2-incident-1}}

# Messages and ports

- `send` in, `receive` inside.
- A port brings answers back.

## ideia.md

```md
# Messages and ports
- `ractor.send(x)`, or `<<`, puts a message in that Ractor's inbox; inside it, `Ractor.receive` takes the next one.
- `Ractor::Port.new` creates a port for answers. Anyone holding it can send; only the Ractor that created it can `receive` or `close`.
- A port does not say when the senders are done. Count the answers, or agree on a value that means the end.
- After `close`, sending raises `Ractor::ClosedError`. See the Ruby docs, "Ractor::Port".
```

## arrivals.rb

```ruby
port = Ractor::Port.new

carts = %w[ferry wagon].map do |name|
  Ractor.new(port, name) do |out, who|
    out << "#{who} arrived"
    :ok
  end
end

puts Array.new(2) { port.receive }.sort
p carts.map(&:value)
port.close
```

```output
ferry arrived
wagon arrived
[:ok, :ok]
```

```notes
10 = "Two senders, two answers, in any order."
```

## incident-pipeline.log

{{quiz:c3-incident-1}}

# Where it breaks

- Much Ruby code is not ready.
- Shared state raises.

## ideia.md

```md
# Where it breaks
- Ractors are experimental: the API can change, and many gems were not written for them.
- Outside the main Ractor, global variables raise `Ractor::IsolationError`, and so do constants or class instance variables holding objects that are not shareable.
- An error inside a Ractor reaches `value` as `Ractor::RemoteError`, with the original in `cause`.
- When a library keeps global state, separate processes do the same job safely. See the Ruby 4.0 NEWS, "Ractor".
```

## visits.rb

```ruby
$visits = 0 # rubocop:disable Style/GlobalVars

guest = Ractor.new { $visits += 1 } # rubocop:disable Style/GlobalVars

begin
  guest.value
rescue Ractor::RemoteError => e
  puts e.cause.message
end
```

```output
can not access global variable $visits from non-main Ractor
```

```notes
8 = "The real reason is one level down."
```

## trap-prices.rb

{{quiz:c4-trap-1}}

## incident-import.log

{{quiz:c4-incident-1}}

# Extra: which tool

- Threads wait, Ractors compute.
- Processes share nothing.

## ideia.md

```md
# Extra: which tool
- Threads and fibers overlap waiting. They do not make pure Ruby calculation faster.
- Ractors run calculations in parallel inside one process, under the isolation rules.
- A forked process gets its own copy of memory and talks back through a pipe or a database. Puma's workers are processes, each running several threads.
```

## child.rb

```ruby
reader, writer = IO.pipe

pid = fork do
  reader.close
  writer.puts((1..10).sum)
end

writer.close
puts "from the child: #{reader.gets}"
Process.wait(pid)
```

```output
from the child: 55
```

```notes
3 = "The block runs in another process."
8 = "The parent only reads."
```
