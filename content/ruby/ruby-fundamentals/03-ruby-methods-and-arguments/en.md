+++
title = "Methods and arguments"
npc = "Master Nara Cordame"
hello = [
  "Pull up a coil of rope. A method is a knot you tie once and use many times.",
  "We will see what it hands back, how it receives values and how it says no early.",
]
after = "Well tied. Name your options, require what cannot be guessed, and send the odd cases away first."

[techniques.keyword-arguments-for-options]
name = "Keyword arguments for options"
desc = "An option passed by name, such as `copies: 2`, reads on its own at the call, can come in any order and can have a default."

[techniques.required-keywords-over-positional-flags]
name = "Required keywords instead of positional flags"
desc = "`f(true, false)` says nothing. A keyword with no default, such as `urgent:`, forces the caller to write what each value means."

[techniques.guard-clauses-for-the-happy-path]
name = "Guard clauses keep the happy path left"
desc = "Handle the odd cases first, each with a `return ... if ...`. What remains is the main path, without nesting."
+++

# Defining a method

- `def` gives a name to a piece of code.
- The last expression is the result.
- `return` leaves early.

## ideia.md

```md
# Defining a method
- `def name(parameters)` ... `end` defines a method. A parameter is the name a value gets inside it; the value passed in the call is the argument.
- A method returns the value of the last expression it evaluated. No `return` is needed there.
- `return value` leaves at once, from any line.
- Parentheses are optional: `puts "hi"` is `puts("hi")`. Keep them when you pass arguments and use the result, or when the call could be read two ways.
- A method that only prints returns what `puts` returns: `nil`.
- See the Ruby docs, "Methods" and "Calling Methods".
```

## methods.rb

```ruby
def total(price, amount)
  price * amount
end

def announce(boat)
  puts "arriving: #{boat}"
end

p total(8, 3)
result = announce("Gull")
p result
```

```output
24
arriving: Gull
nil
```

```notes
2 = "Last expression: this is the result."
10 = "`announce` prints and returns `nil`."
```

## early_exit.rb

```ruby
def toll(weight)
  return 0 if weight <= 10

  extra = weight - 10
  extra * 2
end

p toll(7)
p toll 25
```

```output
0
30
```

```notes
2 = "Leaves here for light cargo."
9 = "Without parentheses the call is the same."
```

# Receiving arguments

- Positional arguments go by order.
- Keyword arguments go by name.
- A wrong call raises `ArgumentError`.

## ideia.md

```md
# Receiving arguments
- Positional: matched by position. `size = 1` gives a default, used when the argument is left out.
- Keyword: `copies: 1` has a default; `color:` with nothing after it is required. At the call you write the name: `color: "red"`.
- Keywords come in any order.
- A hash in braces, passed as is, is one positional argument, not keywords. `**hash` spreads its pairs as keywords.
- An `ArgumentError` says what did not fit: a wrong number of arguments, a missing keyword or an unknown one.
- Ruby 4.0 also shows the line of the caller and the line of the method.
- See the Ruby docs, "Methods".
```

## arguments.rb

```ruby
def label(text, size = 1, color:, copies: 1)
  "#{text} size #{size}, #{color}, x#{copies}"
end

puts label("salt", color: "red")
puts label("salt", 3, copies: 2, color: "blue")
extras = { color: "green", copies: 4 }
puts label("salt", **extras)
```

```output
salt size 1, red, x1
salt size 3, blue, x2
salt size 1, green, x4
```

```notes
1 = "One required positional, one with a default, two keywords."
6 = "Keywords in another order: no problem."
8 = "`**` turns the hash into keywords."
```

## wrong_key.rb

```ruby
def moor(boat:, berth: 1)
  "#{boat} at berth #{berth}"
end

puts moor(boat: "Gull")
puts moor(boat: "Gull", bert: 4)
```

```output
Gull at berth 1
wrong_key.rb:1:in 'Object#moor': unknown keyword: :bert (ArgumentError)

    caller: wrong_key.rb:6
    | puts moor(boat: "Gull", bert: 4)
           ^^^^
    callee: wrong_key.rb:1
    | def moor(boat:, berth: 1)
          ^^^^
	from wrong_key.rb:6:in '<main>'
```

```notes
6 = "`bert` does not exist: the call fails."
```

## incidente-exportacao.log

{{quiz:c2-incident-1}}

# As many as they come

- `*` collects positional arguments.
- `**` collects keywords.
- `...` passes everything along.

## ideia.md

```md
# As many as they come
- `*names` in the parameters collects the remaining positional arguments in an array.
- `**options` collects the remaining keywords in a hash.
- At the call, `*list` does the opposite: it spreads an array into separate arguments.
- `*nil` adds no argument. Since Ruby 4.0, it also does not call `nil.to_a` to do it.
- `def wrapper(...)` with `target(...)` forwards all arguments, of any kind, unchanged.
- A method returns one value, but it can be an array, and `a, b = ...` unpacks it.
- See the Ruby docs, "Calling Methods" and "Methods".
```

## many.rb

```ruby
def load_cargo(first, *others, **options)
  p first
  p others
  p options
end

gear = ["rope"]
load_cargo("rope", "sail", "oar", dry: true)
load_cargo(*gear)
load_cargo("anchor", *nil)
```

```output
"rope"
["sail", "oar"]
{dry: true}
"rope"
[]
{}
"anchor"
[]
{}
```

```notes
1 = "One required, the rest collected."
9 = "The array is spread: `first` gets `\"rope\"`."
10 = "The `nil` adds nothing."
```

## forward.rb

```ruby
def weigh(*weights, unit: "kg")
  [weights.sum, unit]
end

def logged(...)
  puts "weighing"
  weigh(...)
end

sum, unit = logged(4, 6, unit: "t")
puts "#{sum} #{unit}"
```

```output
weighing
10 t
```

```notes
7 = "Everything received goes on to `weigh`."
10 = "The two items of the array get two names."
```

## incidente-conexao.log

{{quiz:c3-incident-1}}

# Names and guard clauses

- `?` marks a question.
- `!` marks the riskier twin.
- Guards send odd cases away first.

## ideia.md

```md
# Names and guard clauses
- A name ending in `?` asks a yes-or-no question, such as `empty?`.
- A name ending in `!` usually has a twin without it; the `!` one is the one to watch. In many core methods it changes the object itself: `upcase` returns a new string, `upcase!` alters the original.
- `!` is a convention, not a rule enforced by Ruby. `<<` and `push` change the object with no `!`.
- Several `!` methods return `nil` when there was nothing to change, so do not chain on them.
- A name ending in `=` is a setter: `boat.name = "Gull"` calls the method `name=`. Classes come in the second island.
- A guard clause is a `return` with a condition at the top: it deals with a special case and leaves the rest of the method flat.
- See the Ruby docs, "Methods".
```

## conventions.rb

```ruby
name = "gull"
p name.upcase
p name
p name.upcase!
p name
p name.upcase!
p name.empty?
```

```output
"GULL"
"gull"
"GULL"
"GULL"
nil
false
```

```notes
2 = "A new string; `name` stays the same."
4 = "Changes `name` itself."
6 = "Nothing left to change: `nil`."
```

## guards.rb

```ruby
def board(passenger, seats)
  return "no name" if passenger.empty?
  return "boat full" if seats.zero?

  "#{passenger} boards"
end

puts board("", 3)
puts board("Ada", 0)
puts board("Ada", 3)
```

```output
no name
boat full
Ada boards
```

```notes
2 = "First odd case, out."
5 = "The main path, with no indentation from conditions."
```

## armadilha-cracha.rb

{{quiz:c4-trap-1}}

## incidente-bilheteria.log

{{quiz:c4-incident-1}}

# Extra: methods as values

- `method` gets a method as an object.
- A method can be written on one line.

## ideia.md

```md
# Methods as values
- `method(:name)` returns a `Method` object. `call` runs it, and `arity` says how many arguments it takes.
- `&` before it hands it to an iterator such as `map`, which runs it for each item of a list.
- An endless method fits on one line, without `end`: `def name(x) = expression`.
- `define_method` creates methods while the program runs; the second island uses it.
- See the Ruby docs, "Method".
```

## short.rb

```ruby
def double(number) = number * 2

op = method(:double)
p op.call(21)
p op.arity
p [1, 2, 3].map(&op)
```

```output
42
1
[2, 4, 6]
```

```notes
1 = "Endless method: the expression is the body."
6 = "Each item goes through `double`."
```
