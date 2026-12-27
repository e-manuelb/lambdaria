+++
title = "Raising and rescuing"
npc = "Master Nair Caldeira"
hello = [
  "The water here boils without warning.",
  "Learn to hold only what you can handle.",
]
after = "Well held. Catch the tightest class, let the rest rise, and handle it where you can act."

[techniques.rescue-narrowest-class]
name = "Rescue the narrowest class"
desc = "Name in `rescue` only the error you expect. An error of another class keeps rising."

[techniques.never-rescue-exception]
name = "Never rescue `Exception`"
desc = "`Exception` includes the program's exit and Ctrl-C. Stop at `StandardError` or below."

[techniques.rescue-where-you-can-act]
name = "Rescue where you can act"
desc = "A `rescue` is only worth it where the code knows what to do. Elsewhere, let the error rise."
+++

# `raise` and `rescue`

- `raise` interrupts with an error.
- `rescue` handles a class.
- `else` and `ensure` have their moment.

## ideia.md

```md
# `raise` and `rescue`
- `raise ArgumentError, "text"` builds an error and abandons what was running.
- `rescue ArgumentError => e` handles that error and keeps it in `e`. `e.class` and `e.message` tell what happened.
- `else` runs only when nothing was raised. `ensure` always runs, last.
- A `begin ... end` block has a value: that of the body, the `rescue` or the `else`. The one of `ensure` is ignored.
- See the Ruby docs, "Exceptions", "Exception", "StandardError" and "Control Expressions". In Lambdaria's Rust the same idea is a value: `crates/server/src/config.rs`.
```

## barrel.rb

```ruby
def fill(liters)
  raise ArgumentError, "empty barrel" if liters.zero?

  "poured #{liters}"
end

def serve(liters)
  begin
    puts fill(liters)
  rescue ArgumentError => e
    puts "#{e.class}: #{e.message}"
  else
    puts "no error"
  ensure
    puts "tap closed"
  end
  puts "---"
end

serve(3)
serve(0)
```

```output
poured 3
no error
tap closed
---
ArgumentError: empty barrel
tap closed
---
```

```notes
12 = "Only when nothing went wrong."
14 = "In both cases."
```

# The family of errors

- Errors form a tree.
- A `rescue` with no class stops at `StandardError`.
- `Exception` is far too wide.

## ideia.md

```md
# The family of errors
- The root is `Exception`. Ordinary errors descend from `StandardError`, its child.
- A `rescue` handles the class it names and all its children. With no class, it handles `StandardError`.
- `Interrupt` (Ctrl-C) and `SystemExit` (`exit`) sit outside `StandardError`.
- `rescue Exception` catches those two as well, and the program stops obeying. Do not use it.
- Prefer the narrowest class: the one that describes the failure you know how to handle.
```

## family.rb

```ruby
p KeyError.ancestors.grep(Class).take(4)
p Interrupt.ancestors.take(3)
p SystemExit < StandardError
p ZeroDivisionError < StandardError
```

```output
[KeyError, IndexError, StandardError, Exception]
[Interrupt, SignalException, Exception]
nil
true
```

```notes
3 = "`nil`: neither descends from the other."
```

## no_class.rb

```ruby
def read_depth(text)
  Integer(text)
rescue # rubocop:disable Style/RescueStandardError
  "unreadable"
end

p read_depth("12")
p read_depth("12 m")
```

```output
12
"unreadable"
```

```notes
3 = "The same as `rescue StandardError`."
```

## trap-queue.rb

{{quiz:c2-trap-1}}

## incident-worker.log

{{quiz:c2-incident-1}}

# `rescue` in a method, and `retry`

- A method can handle without `begin`.
- The first clause that fits wins.
- `retry` starts the block over.

## ideia.md

```md
# `rescue` in a method, and `retry`
- Inside `def`, `rescue` can appear directly, with no `begin`.
- `rescue A, B => e` handles two classes. Clauses are read top to bottom and only the first that fits runs.
- `retry`, inside `rescue`, runs the `begin` block again from its start. Count the attempts outside it.
- `value = work rescue 0` is the one-line form: it handles any `StandardError` and gives the value on the right.
```

## tide.rb

```ruby
def read_gauge(readings)
  attempts = 0
  begin
    attempts += 1
    Float(readings.shift)
  rescue ArgumentError, TypeError => e
    puts "try #{attempts}: #{e.class}"
    retry if attempts < 3
    nil
  end
end

p read_gauge(["--", nil, "2.5"])
p read_gauge(["?", "?", "?"])
```

```output
try 1: ArgumentError
try 2: TypeError
2.5
try 1: ArgumentError
try 2: ArgumentError
try 3: ArgumentError
nil
```

```notes
2 = "Outside the block that restarts."
8 = "With a limit."
```

## incident-coupon.log

{{quiz:c3-incident-1}}

# Reading a `NoMethodError` on `nil`

- The message names the method asked for.
- The `nil` was born before the error line.

## ideia.md

```md
# Reading a `NoMethodError` on `nil`
- `undefined method 'x' for nil` means: something asked a value that was `nil` for `x`.
- The report shows file and line, and an underline marks the call that failed.
- The problem is nearly always earlier: a search with no result, such as `find` or `hash[key]`, gave `nil`.
- Follow the name back to whoever created it. `fetch` fails right at the lookup.
```

## chart.rb

```ruby
ports = [{ name: "Faro", depth: 7 }]
chosen = ports.find { it[:name] == "Lagos" }
puts chosen.fetch(:depth)
```

```output
chart.rb:3:in '<main>': undefined method 'fetch' for nil (NoMethodError)

puts chosen.fetch(:depth)
           ^^^^^^
```

```notes
2 = "The `nil` is born here."
3 = "Here it shows up."
```

## incident-greeting.log

{{quiz:c4-incident-1}}

# Extra: the same error again

- A bare `raise` re-raises.
- The error carries its path.

## ideia.md

```md
# Extra: the same error again
- `raise` with no arguments, inside `rescue`, re-raises the same error, with the same path.
- `full_message` gives the report text; `backtrace_locations` lists the points the error went through.
- Handle it where you can act: try again, answer the user, undo something. Looking and swallowing hides the failure.
```

## buoy.rb

```ruby
def moor(ship)
  raise ArgumentError, "no name" if ship.empty?
end

def enter(ship)
  moor(ship)
rescue ArgumentError => e
  p e.backtrace_locations.map(&:lineno)
  raise
end

begin
  enter("")
rescue ArgumentError => e
  puts e.full_message(highlight: false).lines.first
end
```

```output
[2, 6, 13]
buoy.rb:2:in 'Object#moor': no name (ArgumentError)
```

```notes
9 = "Goes on to the caller."
```
