+++
title = "Custom errors and retries"
npc = "Master Otávio Brasa"
hello = [
  "Iron that fails goes back to the fire.",
  "But not every cracked piece can be mended.",
]
after = "Well forged: one base class, the cause kept, few attempts and a deadline given by the library itself."

[techniques.base-error-per-library]
name = "One base error per library"
desc = "Every error of the library descends from one class of its own. The caller handles them all by one name."

[techniques.keep-cause-on-reraise]
name = "Keep the cause"
desc = "When you swap one error for another, raise the new one with the original as its `cause`."

[techniques.retry-with-limit-and-backoff]
name = "Retry with a limit and back-off"
desc = "Repeat only a passing failure, a few times, with a wait that grows."

[techniques.no-timeout-around-io]
name = "No `Timeout.timeout` around I/O"
desc = "The interruption cuts the exchange halfway. Use the library's own timeout."
+++

# A library's error tree

- Each library has its base class.
- The children say what failed.

## ideia.md

```md
# A library's error tree
- An error class of your own is one line: `class Error < StandardError; end`, inside the library's module.
- Specific failures inherit from that base. The caller chooses: one child, or the base to catch them all.
- With no class of its own, `raise "text"` raises `RuntimeError`, and the caller only has a class that is far too wide.
- In Lambdaria's Rust an error `enum` plays a similar role: see `crates/content/src/error.rs`. For Ruby, see the docs of "Exception", "Kernel" (`catch`, `throw`) and "Timeout".
```

## billing.rb

```ruby
module Billing
  class Error < StandardError; end
  class CardDeclined < Error; end
  class Offline < Error; end

  def self.charge(amount)
    raise CardDeclined, "over limit" if amount > 100

    "paid #{amount}"
  end
end

[50, 500].each do |amount|
  puts Billing.charge(amount)
rescue Billing::Error => e
  puts "#{e.class}: #{e.message}"
end
```

```output
paid 50
Billing::CardDeclined: over limit
```

```notes
16 = "The base catches any child."
```

## incident-client.log

{{quiz:c1-incident-1}}

# The cause of an error

- The new error can carry the old one.
- `cause` leads to where it began.

## ideia.md

```md
# The cause of an error
- A `raise` inside `rescue` keeps, on its own, the error being handled in `cause`.
- Outside `rescue`, pass `cause: e` so the origin is not lost.
- `detailed_message` joins the message and the class, as in the report.
- Swapping errors lets you speak the library's language without erasing what happened below.
```

## cause.rb

```ruby
class ConfigError < StandardError; end

def port(data)
  Integer(data.fetch("port"))
rescue KeyError, ArgumentError
  raise ConfigError, "bad port"
end

begin
  port({})
rescue ConfigError => e
  puts e.detailed_message(highlight: false)
  puts e.cause.detailed_message(highlight: false)
end
```

```output
bad port (ConfigError)
key not found: "port" (KeyError)
```

```notes
6 = "The `KeyError` goes along in `cause`."
```

# Trying again

- Only a passing failure deserves another go.
- A limit and a growing wait.

## ideia.md

```md
# Trying again
- A network drop or a busy server passes. Invalid data does not: repeating gives the same error.
- Set a limit and count outside the `begin`, or the count restarts on each `retry`.
- Exponential back-off doubles the wait: 1, 2, 4. That gives the service room to breathe.
- After the last failure, re-raise with `raise`.
```

## bell.rb

```ruby
class Busy < StandardError; end

def ring(refusals)
  attempt = 0
  begin
    attempt += 1
    raise Busy if attempt <= refusals

    puts "rang on attempt #{attempt}"
  rescue Busy
    raise if attempt == 3

    puts "wait #{2**(attempt - 1)}s"
    retry
  end
end

ring(2)
begin
  ring(9)
rescue Busy => e
  puts "gave up: #{e.class}"
end
```

```output
wait 1s
wait 2s
rang on attempt 3
wait 1s
wait 2s
gave up: Busy
```

```notes
4 = "Outside the `begin`."
11 = "The limit."
13 = "Here the wait is only computed."
```

## trap-beacon.rb

{{quiz:c3-trap-1}}

## incident-payment.log

{{quiz:c3-incident-1}}

# Error or result

- An expected failure can be a value.
- `catch` and `throw` leave several loops.

## ideia.md

```md
# Error or result
- When failing is part of the normal path, return a result: a `Data` with `ok`, value and error.
- An exception is for what the code here cannot solve.
- `throw :name, value` jumps to the surrounding `catch(:name)`, and `catch` takes that value. It is not an error.
- With no `throw`, `catch` takes the last value of its block.
```

## result.rb

```ruby
Result = Data.define(:ok, :value, :error)

def age(text)
  number = Integer(text, exception: false)
  return Result.new(ok: false, value: nil, error: "not a number") unless number

  Result.new(ok: true, value: number, error: nil)
end

p age("40")
p age("x")
```

```output
#<data Result ok=true, value=40, error=nil>
#<data Result ok=false, value=nil, error="not a number">
```

```notes
4 = "`nil` instead of raising."
```

## map.rb

```ruby
grid = [%w[a b], %w[c X], %w[d e]]

found = catch(:x) do
  grid.each_with_index do |row, i|
    row.each_with_index do |cell, j|
      throw :x, [i, j] if cell == "X"
    end
  end
  nil
end
p found
```

```output
[1, 1]
```

```notes
6 = "Leaves both loops at once."
```

# Extra: deadlines that cut halfway

- `Timeout.timeout` interrupts at any point.
- The connection can be left halfway.

## ideia.md

```md
# Extra: deadlines that cut halfway
- `Timeout.timeout(s) { }` raises an error inside the block when time is up, wherever it happens to be.
- If the request already left and the reply was not read, it stays queued. The next request reads the wrong reply.
- Prefer the library's own deadline, such as `open_timeout` and `read_timeout` in `Net::HTTP`: it knows to discard the connection.
```

## line.rb

```ruby
require "timeout"

class Line
  def initialize = @queue = []

  def ask(name, delay)
    @queue << "reply for #{name}"
    sleep delay
    @queue.shift
  end
end

line = Line.new
begin
  Timeout.timeout(0.05) { line.ask("Ana", 0.5) }
rescue Timeout::Error
  puts "Ana gave up"
end
puts line.ask("Bia", 0)
```

```output
Ana gave up
reply for Ana
```

```notes
9 = "The read never happens for Ana."
19 = "Bia gets what belonged to someone else."
```

## incident-export.log

{{quiz:c5-incident-1}}
