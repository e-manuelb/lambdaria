+++
title = "Enumerable"
npc = "Master Iara Peneira"
hello = [
  "You have a sieve full of fish. You could count them one by one, or ask the right question.",
  "Learn what each question returns, and your loops get short.",
]
after = "Well sifted. Count with `tally`, carry the result with `each_with_object`, and give your own collections an `each`."

[techniques.tally-and-group-by-over-manual-counters]
name = "`tally` and `group_by` instead of manual counters"
desc = "To count or to sort items into piles, ask for it by name instead of keeping a hash by hand."

[techniques.each-with-object-to-build-a-result]
name = "`each_with_object` to build a result"
desc = "When a walk builds one hash or list, let `each_with_object` carry it, instead of filling an outer object from inside `map`."

[techniques.include-enumerable-with-one-each]
name = "`include Enumerable` with one `each`"
desc = "A class that yields its items in `each` gets the whole family of collection methods."
+++

# Transforming

- `map` changes each item.
- `select` and `reject` choose.
- `each` is for effects.

## ideia.md

```md
# Transforming
- `map` builds a new array with what the block gives for each item. The original stays.
- `select` keeps the items the block approves; `reject` drops them.
- `filter_map` maps and keeps only the results that are not `nil` or `false`.
- `flat_map` maps and opens one level of the results. `compact` drops the `nil` items.
- `each` is for effects, such as printing. It gives back the collection it walked.
- See the Ruby docs, "Enumerable".
```

## transform.rb

```ruby
depths = [3, 8, 5]
p(depths.map { it * 2 })
p depths.select(&:odd?)
p depths.reject(&:odd?)
p(depths.filter_map { it * 10 if it > 4 })
p depths
```

```output
[6, 16, 10]
[3, 5]
[8]
[80, 50]
[3, 8, 5]
```

```notes
2 = "Same size, new values."
5 = "Maps and drops the misses at once."
```

## crews.rb

```ruby
crews = { "gull" => %w[Ada Bo], "tern" => ["Caio"] }
p(crews.map { |boat, crew| "#{boat}: #{crew.size}" })
p(crews.flat_map { |_boat, crew| crew })
p(crews.map { |_boat, crew| crew })
```

```output
["gull: 2", "tern: 1"]
["Ada", "Bo", "Caio"]
[["Ada", "Bo"], ["Caio"]]
```

```notes
3 = "One flat list."
4 = "One array per boat."
```

## trap-dispatch.rb

{{quiz:c1-trap-1}}

# Reducing

- `reduce` folds a list into one value.
- `tally` counts.
- `group_by` sorts into piles.

## ideia.md

```md
# Reducing
- `reduce(start) { |acc, item| }` hands the running value and each item to the block; what it gives is the next running value. Without a start, the first item is the initial value. `inject` is the same method.
- `sum` adds up, starting at 0. `count` with a block counts the items it approves.
- `min_by` and `max_by` return the item whose block result is smallest or largest.
- `tally` returns a hash from each item to how many times it appears.
- `group_by` returns a hash from what the block gives to the list of those items. `partition` returns two lists: approved and the rest.
- See the Ruby docs, "Enumerable".
```

## reducing.rb

```ruby
loads = [4, 9, 2]
p(loads.reduce(100) { |left, load| left - load })
p(loads.reduce { |total, load| total * load })
p loads.sum
p loads.count(&:even?)
p(loads.max_by { 10 - it })
```

```output
85
72
15
2
2
```

```notes
2 = "Starts at 100."
3 = "Starts at the first item."
6 = "The most room left up to 10 is the smallest load's."
```

## sorting.rb

```ruby
haul = %w[tuna cod tuna eel cod tuna]
p haul.tally
p haul.group_by(&:length)
long, short = haul.partition { it.length > 3 }
p long
p short
```

```output
{"tuna" => 3, "cod" => 2, "eel" => 1}
{4 => ["tuna", "tuna", "tuna"], 3 => ["cod", "eel", "cod"]}
["tuna", "tuna", "tuna"]
["cod", "eel", "cod"]
```

```notes
2 = "Item to count."
4 = "Two lists from one walk."
```

## incident-sales.log

{{quiz:c2-incident-1}}

# Building results

- `each_with_object` carries an object.
- `each_cons` looks at neighbours.
- `sort_by` orders by a key.

## ideia.md

```md
# Building results
- `each_with_object(memo) { |item, memo| }` hands the same object to every turn and returns it at the end. It suits building a hash.
- `map` is for collecting what the block returns; do not use it to fill something outside.
- `each_slice(n)` cuts into pieces of `n`; `each_cons(n)` slides a window of `n` over the neighbours.
- `zip` pairs items by position. `sort_by` orders by the block result. `uniq` with a block keeps the first of each block result.
- `group_by` uses what the block gives as the key.
- See the Ruby docs, "Enumerable" and "Array".
```

## building.rb

```ruby
names = %w[caio bo ana]
order = names.each_with_object({}) { |name, found| found[name] = found.size + 1 }
p order
p names.sort_by(&:size)
p(%w[oar net rope].uniq(&:size))
```

```output
{"caio" => 1, "bo" => 2, "ana" => 3}
["bo", "ana", "caio"]
["oar", "rope"]
```

```notes
2 = "The hash travels with each turn."
5 = "One name per length."
```

## windows.rb

```ruby
hours = [6, 9, 12, 15, 18]
p hours.each_slice(2).to_a
p hours.each_cons(3).to_a
p %w[a b c].zip([1, 2])
```

```output
[[6, 9], [12, 15], [18]]
[[6, 9, 12], [9, 12, 15], [12, 15, 18]]
[["a", 1], ["b", 2], ["c", nil]]
```

```notes
2 = "The last slice is short."
4 = "No partner: `nil`."
```

## incident-inspection.log

{{quiz:c3-incident-1}}

# Your own collection

- Write one `each`.
- `include Enumerable`.
- `Comparable` needs `<=>`.

## ideia.md

```md
# Your own collection
- A class that defines `each`, yielding its items, and says `include Enumerable` gets `map`, `select`, `sort`, `include?`, `first` and many more.
- All of them are built on your `each`.
- `sort`, `min` and `max` compare items with `<=>`. A class that defines `<=>` and includes `Comparable` also gets `<`, `>` and `between?`.
- Compare Rust: the master "Iterators and closures" shows the adapters of that language, and `crates/content/src/run/mod.rs` chains `split`, `map` and `collect` to clean up program output.
- See the Ruby docs, "Enumerable" and "Comparable".
```

## fleet.rb

```ruby
class Fleet
  include Enumerable

  def initialize(*boats) = @boats = boats

  def each
    @boats.each { yield it }
    self
  end
end

fleet = Fleet.new("gull", "tern", "auk")
p fleet.map(&:upcase)
p fleet.sort
p fleet.include?("tern")
p fleet.first(2)
```

```output
["GULL", "TERN", "AUK"]
["auk", "gull", "tern"]
true
["gull", "tern"]
```

```notes
2 = "The whole family, from one `each`."
7 = "Each boat goes to the block."
```

## ranks.rb

```ruby
class Rank
  include Comparable

  attr_reader :points

  def initialize(points) = @points = points
  def <=>(other) = points <=> other.points
  def to_s = "rank #{points}"
end

ranks = [Rank.new(7), Rank.new(3), Rank.new(9)]
puts ranks.min
puts ranks.sort.join(", ")
p ranks.min < ranks.max
```

```output
rank 3
rank 3, rank 7, rank 9
true
```

```notes
7 = "`sort` and `min` ask this."
14 = "`<` comes from `Comparable`."
```

## incident-jobs.log

{{quiz:c4-incident-1}}

# Extra: adding floats

- Floats are not exact.
- `sum` corrects the drift.

## ideia.md

```md
# Adding floats
- A float holds most decimal fractions only approximately, so each addition may round.
- `sum` on floats keeps track of what was lost in each step (Kahan-Babuska summation) and puts it back.
- `reduce(:+)` adds step by step with no correction.
- A corrected sum is still a float. For money, keep whole cents.
- See the Ruby docs, "Array", the `sum` method.
```

## drift.rb

```ruby
dimes = [0.1] * 10
p dimes.sum
p dimes.reduce(:+)
p dimes.reduce(:+) < 1.0
p ([10] * 10).sum / 100.0
```

```output
1.0
0.9999999999999999
true
1.0
```

```notes
2 = "Corrected."
3 = "Drifted."
```
