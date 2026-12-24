+++
title = "Control flow and pattern matching"
npc = "Master Teo Encruzilhada"
hello = [
  "Every pier forks somewhere. Choose the path by the value, or by its shape.",
  "We will branch, loop and take data apart with `case`/`in`.",
]
after = "Good road. Match the shape you expect, pin what you already know, and do not let a required key pass as `nil`."

[techniques.case-in-to-match-a-hash-shape]
name = "`case`/`in` instead of nested `if` on a hash"
desc = "A pattern states keys, types and values in one place and names the parts you need. What does not fit goes to `else`."

[techniques.pin-existing-value-in-a-pattern]
name = "Pin a variable with `^`"
desc = "A bare name in a pattern receives a value. To compare with what the variable already holds, write `^name`."

[techniques.fetch-when-a-key-must-exist]
name = "`fetch` when a key must exist"
desc = "With no default value, `hash[key]` answers `nil` for a missing key and the program goes on. `hash.fetch(key)` raises `KeyError` right there."
+++

# Choosing a path

- `if` and `unless` test a condition.
- `case`/`when` compares with `===`.
- Both give back a value.

## ideia.md

```md
# Choosing a path
- `if ... elsif ... else ... end` runs the first branch whose condition is truthy. `unless` is the reverse of `if`.
- A modifier goes after the statement: `puts "late" if delayed`. Keep it for short lines.
- `case value` with `when x` asks `x === value`. A class matches its instances, a range matches what is inside it and a regular expression (text pattern between slashes) matches text that fits.
- `if` and `case` are expressions: their value can be assigned.
- With no branch matching and no `else`, `case`/`when` gives `nil` and nothing fails.
- See the Ruby docs, "Control Expressions".
```

## conditions.rb

```ruby
def state(wind)
  if wind > 40
    "closed"
  elsif wind > 25
    "careful"
  else
    "open"
  end
end

puts state(32)
puts "lanterns off" unless state(32) == "careful"
puts "reef the sails" if state(32) == "careful"
```

```output
careful
reef the sails
```

```notes
2 = "The value of the whole `if` is the result of the method."
12 = "Condition true: `unless` skips it."
```

## choose.rb

```ruby
def describe(value)
  case value
  when Integer then "a number"
  when 1.5..9.5 then "a small decimal"
  when /^A/ then "starts with A"
  when String then "some text"
  end
end

p describe(4)
p describe(2.5)
p describe("Ada")
p describe("oar")
p describe(:oar)
```

```output
"a number"
"a small decimal"
"starts with A"
"some text"
nil
```

```notes
3 = "`Integer === 4` is true."
5 = "`^` in a regular expression means start of the line."
14 = "Nothing matches and there is no `else`."
```

## incidente-cancela.log

{{quiz:c1-incident-1}}

# Repeating

- `while` and `until` follow a condition.
- `loop` runs until `break`.
- `next` skips to the following turn.

## ideia.md

```md
# Repeating
- `while condition` ... `end` repeats while it is truthy; `until`, while it is falsy. After a statement, as modifiers, they repeat that statement.
- `loop do ... end` repeats forever. `break` leaves it, and `break value` gives the loop a result.
- `next` abandons the current turn and starts the following one.
- `1..5` is a range that includes 5; `1...5` leaves 5 out. `1..` has no end.
- Ruby code loops more with iterators such as `each` and `times` than with `while`. The third island covers them.
- See the Ruby docs, "Control Expressions" and "Range".
```

## loops.rb

```ruby
tide = 0
while tide < 6
  tide += 2
  puts "tide #{tide}"
end
tries = 0
found = loop do
  tries += 1
  next if tries.odd?

  break tries * 10 if tries >= 4
end
p found
```

```output
tide 2
tide 4
tide 6
40
```

```notes
9 = "Odd turns stop here."
11 = "`break` with a value: it becomes `found`."
```

## ranges.rb

```ruby
p (1..5).to_a
p (1...5).to_a
(1..).each do |number|
  break if number > 3

  puts "buoy #{number}"
end
```

```output
[1, 2, 3, 4, 5]
[1, 2, 3, 4]
buoy 1
buoy 2
buoy 3
```

```notes
2 = "Three dots: the end stays out."
3 = "An endless range needs a way out."
```

# Matching shapes

- `case`/`in` looks at the shape of data.
- A name in a pattern receives a value.
- With no match and no `else`, it raises.

## ideia.md

```md
# Matching shapes
- `in [a, b]` matches an array of two; `in [first, *rest]` takes the others; `in [*, "x", *]` (find pattern) looks for an item anywhere.
- `in { kind: "crate", weight: Integer }` matches a hash with those keys and values; other keys are allowed.
- `weight:` alone binds the value to a variable `weight`. `=> name` binds the part a pattern matched.
- A bare name always matches and receives the value. `^name` (the pin) compares with the variable instead.
- `in pattern if condition` adds a guard.
- With no `in` matching and no `else`, `NoMatchingPatternError` is raised. `case`/`when` would just give `nil`.
- See the Ruby docs, "Pattern matching".
```

## patterns.rb

```ruby
def sort_out(item)
  case item
  in { kind: "crate", weight: Integer => kilos } if kilos > 50
    "heavy crate, #{kilos} kg"
  in { kind: "crate" }
    "crate"
  in [first, *rest]
    "list starting with #{first}, #{rest.size} more"
  else
    "unknown"
  end
end

puts sort_out({ kind: "crate", weight: 80, color: "red" })
puts sort_out({ kind: "crate", weight: 12 })
puts sort_out([7, 8, 9])
puts sort_out(3)
gear = ["sail", "flare", 2]
case gear
in [*, "flare", *] then puts "flare found"
end
```

```output
heavy crate, 80 kg
crate
list starting with 7, 2 more
unknown
flare found
```

```notes
3 = "Type, name and guard in one line."
7 = "Head and tail of an array."
20 = "Find pattern: anywhere in the array."
```

## pin.rb

```ruby
home = "north"
port = "south"
case port
in home
  puts "bound: #{home}"
end

home = "north"
case port
in ^home
  puts "home port"
else
  puts "away from #{home}"
end
```

```output
bound: south
away from north
```

```notes
4 = "A bare name: it matches anything and takes it."
10 = "The pin compares with `\"north\"`."
```

## no_match.rb

```ruby
signal = { color: "purple" }
case signal
in { color: "green" }
  puts "go"
in { color: "red" }
  puts "stop"
end
```

```output
no_match.rb:2:in '<main>': {color: "purple"} (NoMatchingPatternError)
```

```notes
2 = "No branch fits and there is no `else`."
```

## incidente-caixa.log

{{quiz:c3-incident-1}}

# One-line patterns and required keys

- `=>` takes data apart or fails.
- `in` answers true or false.
- `fetch` refuses a missing key.

## ideia.md

```md
# One-line patterns and required keys
- `data => { name: }` takes the value out into `name`; if the shape does not fit, it raises. A missing key raises `NoMatchingPatternKeyError`.
- `data in { name: String }` only answers `true` or `false`.
- Hash patterns use symbol keys. To read JSON text into one, use `JSON.parse(text, symbolize_names: true)`.
- In a hash with no default value, `hash[key]` gives `nil` for a missing key. `hash.fetch(key)` raises `KeyError`; `fetch(key, other)` gives `other` instead.
- Since Ruby 4.0, a line that starts with `&&` or `||` continues the line above.
- See the Ruby docs, "Pattern matching" and "Hash".
```

## one_line.rb

```ruby
require "json"

text = '{"boat":"Gull","crew":["Ada","Bia"]}'
data = JSON.parse(text, symbolize_names: true)
data => { boat:, crew: [captain, *] }
puts "#{boat}, captain #{captain}"
puts "two aboard" if data in { crew: [_, _] }
ready = !boat.empty?
  && !captain.empty?
p ready
```

```output
Gull, captain Ada
two aboard
true
```

```notes
5 = "Unpacks, or raises if the shape is wrong."
7 = "Two items in `crew`; `_` ignores a value."
9 = "The leading `&&` continues line 8."
```

## required_keys.rb

```ruby
fares = { adult: 12, child: 6 }
p fares[:senior]
p fares.fetch(:senior, 9)
p fares.fetch(:child)
p fares.fetch(:senior)
```

```output
nil
9
6
required_keys.rb:5:in 'Hash#fetch': key not found: :senior (KeyError)
	from required_keys.rb:5:in '<main>'
```

```notes
2 = "Missing key: just `nil`."
5 = "Missing key with `fetch`: `KeyError`."
```

## armadilha-vaga.rb

{{quiz:c4-trap-1}}

## incidente-tentativas.log

{{quiz:c4-incident-1}}

# Extra: patterns on your own objects

- `deconstruct` serves array patterns.
- `deconstruct_keys` serves hash patterns.

## ideia.md

```md
# Patterns on your own objects
- A pattern can read your own class if the class answers for it.
- `deconstruct` returns an array, used by `in [a, b]`. `deconstruct_keys(keys)` returns a hash, used by `in { name: }`; `keys` lists the ones the pattern asks for, or is `nil` when it wants them all.
- `class Point` ... `end` creates a class; `Point.new` creates an object and runs `initialize`. `@x` is data kept in the object. The second island explains all this and `Data`, which gives patterns for free.
- See the Ruby docs, "Pattern matching".
```

## unpack.rb

```ruby
class Point
  def initialize(east, north)
    @x = east
    @y = north
  end

  def deconstruct = [@x, @y]
  def deconstruct_keys(_keys) = { x: @x, y: @y }
end

case Point.new(3, 0)
in { y: 0, x: }
  puts "on the quay line at #{x}"
end
case Point.new(3, 4)
in [a, b]
  puts "point #{a}, #{b}"
end
```

```output
on the quay line at 3
point 3, 4
```

```notes
7 = "Serves array patterns."
8 = "Serves hash patterns."
```
