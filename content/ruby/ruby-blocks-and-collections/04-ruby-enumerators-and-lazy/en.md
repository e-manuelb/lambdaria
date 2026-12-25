+++
title = "Enumerators and lazy sequences"
npc = "Master Otto Ampulheta"
hello = [
  "Sand falls one grain at a time. So can a sequence, if you let it.",
  "Ask for the next item, or chain steps that wait until someone needs them.",
]
after = "Good timing. Step by hand with `next`, hand back an enumerator, and let `lazy` stop early."

[techniques.next-to-walk-by-hand]
name = "`next` to walk by hand"
desc = "An `Enumerator` lets you take one item at a time, when your code decides, instead of inside a single block."

[techniques.enum-for-when-there-is-no-block]
name = "`enum_for` when there is no block"
desc = "A method that yields can still be chained: with no block, it returns an enumerator over itself."

[techniques.lazy-for-endless-sequences]
name = "`lazy` for endless or huge sequences"
desc = "`lazy` passes one item through the whole chain before taking the next, so a search can stop early."
+++

# Walking by hand

- `each` without a block gives an enumerator.
- `next` takes one item.
- At the end, it raises.

## ideia.md

```md
# Walking by hand
- Called without a block, `each` returns an `Enumerator`, an object that remembers where it is.
- `next` returns the current item and moves on. `peek` returns it without moving. `rewind` goes back to the start.
- After the last item, `next` and `peek` raise `StopIteration`.
- `each` with a block still walks everything, as before.
- See the Ruby docs, "Enumerator".
```

## tides.rb

```ruby
tides = [2, 5, 3].each
p tides.class
p tides.next
p tides.peek
p tides.next
p tides.next
begin
  tides.next
rescue StopIteration => e
  puts e.class
end
tides.rewind
p tides.next
```

```output
Enumerator
2
5
5
3
StopIteration
2
```

```notes
4 = "Looks, does not move."
8 = "Nothing left."
```

## crates.rb

```ruby
crate = %w[salt tar].each
result = loop do
  puts "crate: #{crate.next}"
end
p result
```

```output
crate: salt
crate: tar
["salt", "tar"]
```

```notes
2 = "`loop` ends quietly on `StopIteration`."
5 = "It returns what `each` would have."
```

## incident-calls.log

{{quiz:c1-incident-1}}

# Returning an enumerator

- `enum_for` builds the enumerator.
- Its block can give the size.

## ideia.md

```md
# Returning an enumerator
- `return enum_for(:name) unless block_given?` makes a yielding method chainable: `map`, `with_index` and the rest work on what it returns. `to_enum` is the same method.
- Arguments after the name are passed on when the walk happens.
- The block of `enum_for` answers `size` without walking. With no block, `size` is `nil`.
- See the Ruby docs, "Kernel" (`enum_for`) and "Enumerator".
```

## convoy.rb

```ruby
class Convoy
  def initialize(*ships) = @ships = ships

  def each_ship
    return enum_for(:each_ship) { @ships.size } unless block_given?

    @ships.each { yield it }
    self
  end
end

convoy = Convoy.new("gull", "tern")
walk = convoy.each_ship
p walk.size
p walk.map(&:upcase)
p(convoy.each_ship.with_index(1).map { |ship, i| "#{i}. #{ship}" })
```

```output
2
["GULL", "TERN"]
["1. gull", "2. tern"]
```

```notes
5 = "No block: an enumerator."
14 = "No walk yet."
```

## numbers.rb

```ruby
found = "a1b22".to_enum(:scan, /\d+/)
p found.size
p found.map(&:to_i)
```

```output
nil
[1, 22]
```

```notes
1 = "Any yielding method can be wrapped."
```

# Generated sequences

- A yielder pushes values.
- `produce` follows a rule.
- A sequence may be endless.

## ideia.md

```md
# Generated sequences
- `Enumerator.new { |out| out << value }` produces what you push. It runs only as far as someone asks.
- `Enumerator.produce(first) { |previous| }` gives `first`, then what the block returns for the last value. Raising `StopIteration` inside ends it.
- `first`, `take`, `find` and `take_while` pull only what they need.
- `cycle` repeats a collection over and over.
- See the Ruby docs, "Enumerator".
```

## bells.rb

```ruby
bells = Enumerator.new do |out|
  hour = 1
  loop do
    out << hour
    hour = (hour % 4) + 1
  end
end
p bells.first(6)
p bells.next
```

```output
[1, 2, 3, 4, 1, 2]
1
```

```notes
4 = "Waits here until asked."
8 = "Only six values are made."
```

## halving.rb

```ruby
steps = Enumerator.produce(20) do |n|
  raise StopIteration if n < 3

  n / 2
end
p steps.to_a
p(Enumerator.produce(1) { it * 2 }.find { it > 100 })
```

```output
[20, 10, 5, 2]
128
```

```notes
2 = "The end of the sequence."
7 = "Stops at the first match."
```

## trap-tickets.rb

{{quiz:c3-trap-1}}

# Lazy

- Without `lazy`, each step builds an array.
- With it, items go one by one.

## ideia.md

```md
# Lazy
- On an ordinary collection, `map` and `select` each build a whole array before the next step starts.
- `lazy` returns an `Enumerator::Lazy`: each item passes through the whole chain before the next one is taken.
- Nothing runs until something asks for results: `first`, `to_a`, `each`, `find`.
- `first(n)` gives an array; most other steps, `take` included, stay lazy.
- `eager` turns a lazy chain back into an ordinary enumerator.
- Compare Rust: iterators there are already lazy, and nothing runs until a consumer such as `collect` pulls.
- See the Ruby docs, "Enumerator::Lazy".
```

## searching.rb

```ruby
checked = 0
squares = (1..Float::INFINITY).lazy.map do |n|
  checked += 1
  n * n
end
p squares.select(&:even?).first(3)
p checked
```

```output
[4, 16, 36]
6
```

```notes
2 = "Nothing has run yet."
6 = "Pulls only what it needs."
```

## kinds.rb

```ruby
chain = (1..4).lazy.map { it * 10 }
p chain.class
p chain.to_a
p chain.eager.class
p chain.eager.first(2)
```

```output
Enumerator::Lazy
[10, 20, 30, 40]
Enumerator
[10, 20]
```

```notes
4 = "No longer lazy."
```

## incident-export.log

{{quiz:c4-incident-1}}

## incident-watch.log

{{quiz:c4-incident-2}}

# Extra: indexes and chains

- `with_index` numbers the walk.
- `+` chains enumerators.

## ideia.md

```md
# Indexes and chains
- `with_index(start)` adds a counter to any enumerator. `each_with_index` always starts at 0.
- `a.each + b` makes an `Enumerator::Chain`: walking it goes through both, without building a third array.
- `each_entry` is like `each`, but packs several values yielded at once into one array.
- See the Ruby docs, "Enumerator" and "Enumerator::Chain".
```

## routes.rb

```ruby
docks = %w[north south]
p docks.each.with_index(1).to_a
p docks.each_with_index.to_a
route = docks.each + ["east"]
p route.class
p route.to_a
```

```output
[["north", 1], ["south", 2]]
[["north", 0], ["south", 1]]
Enumerator::Chain
["north", "south", "east"]
```

```notes
2 = "Counts from 1."
4 = "Two walks, joined."
```
