+++
title = "`ensure` and resources"
npc = "Master Dalva Poço"
hello = [
  "Whoever opens the sluice also shuts it.",
  "Even when everything goes wrong.",
]
after = "Sluice shut: a block for the resource, `ensure` to undo, and a log that says which item failed."

[techniques.ensure-for-cleanup]
name = "Undo it in `ensure`"
desc = "What must be undone goes in `ensure`, which runs on success and on error."

[techniques.block-form-for-resources]
name = "Open with a block"
desc = "The block form closes the resource by itself, on any way out."

[techniques.log-context-then-reraise]
name = "Log with context, then re-raise"
desc = "One line per failure, with the ids, and the error goes on to whoever can act."
+++

# The block form

- The block closes the file for you.
- `yield` with `ensure` builds your own.

## ideia.md

```md
# The block form
- `File.open(name, mode) { |f| }` closes the file when the block ends, even on an error.
- With no block, `close` is your job, and an error halfway skips that line. The file stays open until the collector runs.
- Your own method imitates it: open, `yield`, and close in `ensure`.
- In Lambdaria's Rust closing comes from the end of scope, with `Drop`. For Ruby see "File" and "IO".
```

## journal.rb

```ruby
file = nil
File.open("journal.txt", "w") do |f|
  file = f
  f.puts "high tide"
end
p file.closed?
p File.read("journal.txt")
```

```output
true
"high tide\n"
```

```notes
4 = "The block ends right after."
```

## sluice.rb

```ruby
def with_sluice(name)
  puts "open #{name}"
  yield
ensure
  puts "close #{name}"
end

begin
  with_sluice("north") { raise IOError, "clogged" }
rescue IOError => e
  puts "error: #{e.message}"
end
```

```output
open north
close north
error: clogged
```

```notes
5 = "Runs before the error gets outside."
```

## trap-count.rb

{{quiz:c1-trap-1}}

## incident-batch.log

{{quiz:c1-incident-1}}

# The order of `ensure`

- The inner one runs first.
- Do not leave from inside `ensure`.

## ideia.md

```md
# The order of `ensure`
- With nested `ensure`s, the error rises and each runs as its block is left: inside out.
- A `retry` does not trigger `ensure`: `ensure` runs only when the block is left for good.
- A `return` inside `ensure` swaps the way out: the method returns a value and the exception vanishes.
- So `ensure` only undoes and closes. No `return`, `break` or `next` there.
```

## well.rb

```ruby
def measure
  raise "dry"
ensure
  return 0 # rubocop:disable Lint/EnsureReturn
end

p measure
```

```output
0
```

```notes
4 = "The error was thrown away here."
```

# When the program ends

- `exit` still runs `ensure`.
- `exit!` runs nothing.

## ideia.md

```md
# When the program ends
- `exit` raises `SystemExit`: `ensure`s run, then the `at_exit` blocks, last registered first. `abort "text"` does the same, with the text on stderr and status 1.
- `exit!` ends at once, with no `ensure` and no `at_exit`.
- Ctrl-C becomes `Interrupt`. The `TERM` of a `kill` is handled with `Signal.trap`.
- Inside the `trap`, only note the request. The main loop stops when it can. See "Signal" and "Kernel".
```

## exit.rb

```ruby
at_exit { puts "goodbye" }

begin
  puts "working"
  exit
ensure
  puts "saving"
end
```

```output
working
saving
goodbye
```

```notes
5 = "Runs `ensure`, then `at_exit`."
```

## signal.rb

```ruby
stop = false
Signal.trap("TERM") { stop = true }

Process.kill("TERM", Process.pid)
sleep 0.1
puts "stop requested: #{stop}"
```

```output
stop requested: true
```

```notes
2 = "Only raises the flag."
4 = "The program signals itself."
```

## incident-lock.log

{{quiz:c3-incident-1}}

# Log, then re-raise

- One line per failure, with the ids.
- After logging, re-raise.

## ideia.md

```md
# Log, then re-raise
- `log = Logger.new($stdout)` writes records, as in `log.error(text)`. A `formatter`, such as `proc { |level, _, _, text| "#{level} #{text}\n" }`, decides the shape of each line.
- In Ruby 4.0, `logger` is a gem: declare it in the `Gemfile`. The example below uses `puts`, to run with no gem. See "Logger".
- The line must say which item failed and why: id, class and message. A bare "error" is useless.
- Each record has a level: `info`, `warn` or `error`. With `log.level = Logger::WARN`, anything less severe is dropped.
- After logging, use `raise`: the caller still decides what to do.
- Log at one point of the path only, or the same failure shows up several times.
```

## record.rb

```ruby
def log_error(text) = puts("ERROR #{text}")

def ship(id)
  raise IOError, "port closed"
rescue IOError => e
  log_error("cargo=#{id} #{e.class}: #{e.message}")
  raise
end

begin
  ship(42)
rescue IOError
  puts "left for later"
end
```

```output
ERROR cargo=42 IOError: port closed
left for later
```

```notes
1 = "Stands in for `log.error`."
7 = "The error keeps rising."
```

## incident-night.log

{{quiz:c4-incident-1}}

# Extra: finalizers

- A finalizer runs when it can.
- Do not close resources with it.

## ideia.md

```md
# Extra: finalizers
- `ObjectSpace.define_finalizer(obj, block)` asks for a call after the collector takes the object. No set time: sometimes only at the end of the program.
- For a resource that is far too late: connections and files stay held with no set time to be freed. Use a block or `ensure`.
- `ObjectSpace::WeakMap` holds pairs without blocking collection. The memory island returns to both.
```

## notice.rb

```ruby
def farewell = proc { puts "finalized" }

def mark(object)
  ObjectSpace.define_finalizer(object, farewell)
end

bucket = Object.new
mark(bucket)
map = ObjectSpace::WeakMap.new
map[:bucket] = bucket
p map.key?(:bucket)
puts "end of program"
```

```output
true
end of program
finalized
```

```notes
1 = "The `proc` must not hold the object."
```
