+++
title = "Blocks, procs and lambdas"
npc = "Master Raul Manivela"
hello = [
  "A block is a handle: the method turns it, you decide what each turn does.",
  "Learn who holds the handle, and where `return` takes you.",
]
after = "Well turned. Yield instead of piling up lists, keep `return` local with a lambda, and let `&:name` say the small things."

[techniques.yield-instead-of-returning-a-list]
name = "Yield instead of returning a list"
desc = "A method can hand each item to the caller's block as it goes, instead of building an array only to be looped over."

[techniques.lambda-when-return-must-stay-local]
name = "A lambda when `return` must stay local"
desc = "In a lambda, `return` leaves the lambda only. In a block or a proc it leaves the method around it."

[techniques.symbol-to-proc-for-one-call-blocks]
name = "`&:name` for one-call blocks"
desc = "When the block only calls one method on each item, `&:name` says it without ceremony."
+++

# Blocks and `yield`

- Any method can receive a block.
- `yield` runs it.
- The block gives a value back.

## ideia.md

```md
# Blocks and `yield`
- A block is the `do ... end` or `{ ... }` after a call.
- `yield` inside the method runs the block. Values given to `yield` become the block parameters, and `yield` returns what the block's last line gives.
- A method that yields one item at a time needs no list to hand back.
- `yield` with no block raises an error. `block_given?` says whether there is one.
- Without a block, a method can return `enum_for(:name)`, an object that will yield later. The fourth master goes deep.
- See the Ruby docs, "Methods".
```

## yielding.rb

```ruby
def each_berth(count)
  number = 1
  while number <= count
    answer = yield(number)
    puts "berth #{number}: #{answer}"
    number += 1
  end
end

each_berth(3) { |n| n.odd? ? "free" : "taken" }
```

```output
berth 1: free
berth 2: taken
berth 3: free
```

```notes
4 = "Runs the block and keeps what it gives."
10 = "The block decides what each berth says."
```

## optional.rb

```ruby
def greet(name)
  return "Hi, #{name}" unless block_given?

  "Hi, #{yield(name)}"
end

puts greet("Ada")
puts greet("Ada") { |word| "Master #{word}" }
```

```output
Hi, Ada
Hi, Master Ada
```

```notes
2 = "No block: a plain answer."
```

## incident-tickets.log

{{quiz:c1-incident-1}}

# Blocks as objects

- `&block` captures the block.
- `it` names the only parameter.
- `&:upcase` builds a block from a name.

## ideia.md

```md
# Blocks as objects
- A last parameter `&action` turns the block into a `Proc` object, which you can keep, pass on with `&action`, or run with `call`.
- Inside a block without `|params|`, `it` is the first argument (Ruby 3.4). `_1` and `_2` are numbered parameters; with `_1` alone, it is the whole item.
- With `_1` and `_2`, a pair is split into its two parts. RuboCop prefers `it` or names, and the examples follow it.
- `&:upcase` asks the symbol to become a proc, through `to_proc`: each item receives that method.
- See the Ruby docs, "Proc".
```

## capture.rb

```ruby
def keep(&action)
  action
end

double = keep { |x| x * 2 }
p double.class
p double.call(4)

def relay(&action)
  action ? [1, 2].map(&action) : []
end

p(relay { it + 100 })
```

```output
Proc
8
[101, 102]
```

```notes
2 = "The block, now an object."
10 = "`&` hands it to `map` as a block."
```

## shorthand.rb

```ruby
names = %w[ana bo]
p names.map(&:upcase)
p(names.map { "#{it}!" })

berths = [[1, "ana"], [2, "bo"]]
p(berths.map { |berth, name| "#{name} at #{berth}" })
```

```output
["ANA", "BO"]
["ana!", "bo!"]
["ana at 1", "bo at 2"]
```

```notes
2 = "One method, no ceremony."
6 = "The pair is split in two."
```

# Proc and lambda

- Both are `Proc` objects.
- A lambda checks its arguments.
- `return` behaves differently.

## ideia.md

```md
# Proc and lambda
- `proc { |a| }` makes a proc; `->(a) { }` or `lambda` makes a lambda.
- A lambda wants exactly its arguments, or `ArgumentError`. A proc ignores extras, fills missing ones with `nil`, and splits a single array into its parameters.
- Inside a lambda, `return` leaves the lambda, and the caller goes on. Inside a proc, `return` leaves the method where the proc was written.
- A block follows the proc rules.
- `lambda?` tells which one you hold.
- See the Ruby docs, "Proc".
```

## arity.rb

```ruby
loose = proc { |a, b| "#{a}-#{b}" }
strict = ->(a, b) { "#{a}-#{b}" }

p loose.call(1)
p loose.call([2, 3])
p loose.lambda?
p strict.lambda?
begin
  strict.call(1)
rescue ArgumentError => e
  puts e.class
end
```

```output
"1-"
"2-3"
false
true
ArgumentError
```

```notes
4 = "Missing `b` becomes `nil`."
5 = "A proc splits the array."
9 = "A lambda refuses."
```

## leaving.rb

```ruby
def with_lambda
  check = lambda do |n|
    return "from lambda" if n.odd?

    "even"
  end
  got = check.call(1)
  "method goes on after #{got}"
end

def with_proc
  check = proc { return "from proc" }
  check.call
  "never reached"
end

puts with_lambda
puts with_proc
```

```output
method goes on after from lambda
from proc
```

```notes
3 = "Only the lambda ends."
13 = "Leaves `with_proc` at once."
```

## trap-orders.rb

{{quiz:c3-trap-1}}

## incident-limit.log

{{quiz:c3-incident-1}}

# Closures

- A block sees the variables around it.
- It keeps the variable, not a copy.
- `method` turns a method into a value.

## ideia.md

```md
# Closures
- Blocks, procs and lambdas are closures: they can read and change the local variables that exist where they are written, even after that method ended.
- What they keep is the variable itself. Change it later and the closure sees the new value.
- Each call of a method, and each turn of a block, has its own variables.
- `method(:name)` gives a `Method` object. Pass it on with `&`, as with a proc.
- Compare Rust: the master "Iterators and closures" shows the closures of that language.
- See the Ruby docs, "Proc".
```

## counter.rb

```ruby
def make_counter
  count = 0
  -> { count += 1 }
end

tick = make_counter
other = make_counter
tick.call
p tick.call
p other.call

size = 1
show = -> { size }
size = 8
p show.call
```

```output
2
1
8
```

```notes
3 = "`count` lives on with the lambda."
10 = "A separate `count`."
15 = "Sees the current `size`."
```

## callable.rb

```ruby
def stamp(text) = "* #{text} *"

printer = method(:stamp)
p printer.call("go")
p %w[a b].map(&method(:stamp))
```

```output
"* go *"
["* a *", "* b *"]
```

```notes
5 = "A method used as a block."
```

## incident-alerts.log

{{quiz:c4-incident-1}}

# Extra: blocks that clean up

- A block can frame the life of a resource.
- `File.open` closes the file for you.

## ideia.md

```md
# Blocks that clean up
- Given a block, `File.open` passes the open file to it and closes it when the block ends, even after an error.
- The method's value is what the block gave.
- `Dir.mktmpdir` works the same way with a temporary folder, removed at the end.
- The same shape, open, use, close, returns in the errors island.
- See the Ruby docs, "File" and "Dir".
```

## resource.rb

```ruby
require "tmpdir"

Dir.mktmpdir do |folder|
  path = File.join(folder, "log.txt")
  File.open(path, "w") { |file| file.puts("tide up") }

  kept = nil
  first = File.open(path) do |file|
    kept = file
    file.gets
  end
  p first
  p kept.closed?
end
```

```output
"tide up\n"
true
```

```notes
8 = "`first` gets the value of the block."
13 = "Closed when the block ended."
```
