+++
title = "Arrays, hashes and sets"
npc = "Master Dalia Gaveta"
hello = [
  "Three drawers: one keeps order, one keeps names, one only asks who is inside.",
  "Pick the right one and half the bugs never happen.",
]
after = "Good sorting. Give every key its own list, ask for what must exist, and use a `Set` when the question is membership."

[techniques.block-for-mutable-hash-defaults]
name = "A block for a mutable hash default"
desc = "When each missing key needs its own list or hash, build it in a block and store it there."

[techniques.fetch-and-dig-to-read-hashes]
name = "Read hashes with `fetch` and `dig`"
desc = "`fetch` says what happens when a key is missing. `dig` walks nested data and stops at `nil`."

[techniques.set-for-membership-tests]
name = "A `Set` for membership"
desc = "When the question is whether something is in the group, a `Set` answers without walking the whole group."
+++

# Arrays

- An array keeps items in order.
- Indexes start at 0 and may be negative.
- Both ends can grow or shrink.

## ideia.md

```md
# Arrays
- `[1, 2]` writes an array. `%w[salt rope]` writes an array of words.
- `a[0]` is the first item, `a[-1]` the last. Outside the array you get `nil`.
- `a[1..2]` takes a range of positions. `a[1, 2]` takes a start and a length.
- `push` or `<<` adds at the end and `pop` removes from it. `unshift` adds at the front and `shift` removes from it.
- `compact` drops the `nil` items. `flatten` opens nested arrays at every depth; `flatten(1)` opens one level only. Both build a new array.
- See the Ruby docs, "Array".
```

## slices.rb

```ruby
cargo = %w[salt rope tar wax]
p cargo[0]
p cargo[-1]
p cargo[1..2]
p cargo[1, 3]
p cargo.first(2)
p cargo.last(2)
p cargo[9]
```

```output
"salt"
"wax"
["rope", "tar"]
["rope", "tar", "wax"]
["salt", "rope"]
["tar", "wax"]
nil
```

```notes
4 = "Positions 1 to 2."
5 = "Start at 1, take 3."
8 = "Outside the array: `nil`."
```

## ends.rb

```ruby
line = ["Bia"]
line.push("Caio")
line.unshift("Ada")
p line
p line.shift
p line.pop
p line

crates = [1, nil, [2, [3]]]
p crates.compact
p crates.flatten
p crates.flatten(1)
```

```output
["Ada", "Bia", "Caio"]
"Ada"
"Caio"
["Bia"]
[1, [2, [3]]]
[1, nil, 2, 3]
[1, nil, 2, [3]]
```

```notes
5 = "Takes from the front."
6 = "Takes from the end."
12 = "Only the first level is opened."
```

## incident-pages.log

{{quiz:c1-incident-1}}

# Hashes

- A hash maps keys to values.
- It remembers the insertion order.
- A symbol key and a string key differ.

## ideia.md

```md
# Hashes
- `{ "sail" => 30 }` has a string key. `{ sail: 30 }` has a symbol key, `:sail`. One never finds the other.
- Keys come out in the order they were first added.
- `h.fetch(key, other)` gives `other` when the key is missing. With a block, the block runs only then, receives the key and gives the result. Neither stores anything.
- `h.dig(:a, :b)` walks nested data and gives `nil` as soon as a step is missing.
- `transform_values` builds a new hash with the same keys. `to_h` with a block builds new pairs, and `merge` joins two hashes: on equal keys, the argument wins.
- See the Ruby docs, "Hash".
```

## keys.rb

```ruby
fares = { child: 3 }
fares[:adult] = 6
p fares
p fares[:child]
p fares["child"]
p fares.fetch(:senior) { "no #{it} fare" }
p(fares.transform_values { it * 10 })
p(fares.to_h { |kind, price| [kind.to_s, price] })
p fares.merge({ adult: 7 })
```

```output
{child: 3, adult: 6}
3
nil
"no senior fare"
{child: 30, adult: 60}
{"child" => 3, "adult" => 6}
{child: 3, adult: 7}
```

```notes
5 = "A string does not find the symbol key."
6 = "The block runs because the key is missing."
9 = "The hash given to `merge` wins."
```

## nested.rb

```ruby
port = { dock: { north: { depth: 4 } } }
p port.dig(:dock, :north, :depth)
p port.dig(:dock, :south, :depth)
p port[:dock][:north]
```

```output
4
nil
{depth: 4}
```

```notes
3 = "`south` is missing, so the walk stops with `nil`."
```

## incident-totals.log

{{quiz:c2-incident-1}}

# Defaults

- `Hash.new(0)` answers 0 for a new key.
- One default object is shared by all keys.
- A block can build and store a new one.

## ideia.md

```md
# Defaults
- `Hash.new(0)` answers `0` for a missing key. `count[k] += 1` then stores a new number under `k`, which suits counters.
- `Hash.new([])` answers the same array for every missing key. `<<` changes that one array and stores no key.
- `Hash.new { |hash, key| hash[key] = [] }` runs the block for each missing key: a new array, stored under that key.
- The block form pays off for any value that can change: arrays, hashes and strings.
- See the Ruby docs, "Hash".
```

## defaults.rb

```ruby
tally = Hash.new(0)
tally["oar"] += 1
tally["oar"] += 1
p tally

empty = []
shared = Hash.new(empty)
shared[:ada] << "oar"
p shared[:bia]
p shared

own = Hash.new { |hash, key| hash[key] = [] }
own[:ada] << "oar"
p own[:bia]
p own
```

```output
{"oar" => 2}
["oar"]
{}
[]
{ada: ["oar"], bia: []}
```

```notes
8 = "Changes the default array itself."
9 = "`bia` sees what was added for `ada`."
12 = "A new array per key."
```

## trap-accounts.rb

{{quiz:c3-trap-1}}

## incident-carts.log

{{quiz:c3-incident-1}}

# Sets

- A `Set` holds each element once.
- It answers membership quickly.
- Elements are matched with `eql?` and `hash`.

## ideia.md

```md
# Sets
- `Set[1, 2]` lists the elements. `list.to_set` builds a set from an array. Ruby 4.0 has `Set` built in.
- `<<` and `add` insert; an element already there is not added again.
- `include?` on an array compares item by item. A `Set` uses `hash` to jump to the right place and `eql?` to confirm, so its cost stays flat as it grows.
- Elements must answer `eql?` and `hash` consistently, as in the classes chapter.
- Compare Rust: Lambdaria keeps an ordered map and set in `crates/shared/src/progress.rs`.
- See the Ruby docs, "Set".
```

## members.rb

```ruby
seals = Set["red", "blue"]
seals << "red"
seals.add("gold")
p seals
p seals.size
p seals.include?("blue")
letters = %w[a b a]
p letters.to_set
```

```output
Set["red", "blue", "gold"]
3
true
Set["a", "b"]
```

```notes
2 = "Already there: nothing changes."
8 = "Repeats are dropped."
```

## counting.rb

```ruby
class Tag
  attr_reader :id

  @checks = 0

  class << self
    attr_accessor :checks
  end

  def initialize(id) = @id = id

  def ==(other)
    Tag.checks += 1
    id == other.id
  end
  alias eql? ==

  def hash = id.hash
end

tags = (1..1000).map { Tag.new(it) }
wanted = Tag.new(1000)

tags.include?(wanted)
p Tag.checks

group = tags.to_set
Tag.checks = 0
group.include?(wanted)
p Tag.checks
```

```output
1000
1
```

```notes
16 = "`eql?` counts its comparisons too."
24 = "An array walks item by item."
29 = "The set compares a single item."
```

## incident-blocked.log

{{quiz:c4-incident-1}}

# Extra: shared and frozen collections

- A constant can still be changed inside.
- `Array.new(3, x)` repeats one object.

## ideia.md

```md
# Shared and frozen collections
- A constant fixes the name, not the object. `freeze` a collection that nobody should change.
- `map` and `+` on a frozen array give new arrays, which are not frozen.
- `Array.new(3, [])` puts one array in three places. `Array.new(3) { [] }` builds three.
- See the Ruby docs, "Array".
```

## shared.rb

```ruby
same = Array.new(3, [])
same[0] << "x"
p same

apart = Array.new(3) { [] }
apart[0] << "x"
p apart

PIERS = %w[north south].freeze
p PIERS.frozen?
p PIERS.map(&:upcase).frozen?
```

```output
[["x"], ["x"], ["x"]]
[["x"], [], []]
true
false
```

```notes
2 = "One array, seen three times."
5 = "The block runs once per place."
```
