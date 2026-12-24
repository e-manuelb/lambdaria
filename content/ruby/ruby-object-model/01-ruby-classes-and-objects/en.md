+++
title = "Classes and objects"
npc = "Master Lia Bussola"
hello = [
  "Come in. In this room every object keeps its own papers.",
  "We will see who may read them, how it introduces itself and when two of them are the same.",
]
after = "Well done. Show little, hide the helpers, and when two values are equal, say so to the `Hash` too."

[techniques.attr-reader-over-hand-written-getters]
name = "`attr_reader` instead of hand-written getters"
desc = "`attr_reader :name` creates the reading method for `@name`. A method written only to hand back a variable adds nothing."

[techniques.private-for-helpers]
name = "`private` for helpers"
desc = "Methods that only the class itself needs go under `private`, so no outside code comes to depend on them."

[techniques.eql-and-hash-with-equality]
name = "Define `eql?` and `hash` with `==`"
desc = "A `Hash` and `uniq` look at `hash` and `eql?`. Objects that are equal must answer the same `hash`."

[techniques.data-for-value-objects]
name = "`Data` for value objects"
desc = "`Data.define` gives an immutable object that compares by its fields, ready to be a key."
+++

# A class of your own

- `new` creates an object and calls `initialize`.
- Instance variables start with `@`.
- `attr_reader` opens them for reading.

## ideia.md

```md
# A class of your own
- `class Boat ... end` defines a class. `Boat.new(...)` creates an object and hands the arguments to `initialize`.
- `@name` is an instance variable: each object has its own, and code outside cannot read it directly.
- `attr_reader :name` creates the method `name`, which returns `@name`. `attr_writer` creates `name=`, and `attr_accessor` creates both.
- Ruby names the reading method after the data: `name`, not `get_name`.
- Inside a method, `count = 1` creates a local variable. To change the object, write `@count`.
- Calling a method that does not exist raises `NoMethodError`.
- See the Ruby docs, "Class".
```

## boat.rb

```ruby
class Boat
  attr_reader :name
  attr_accessor :berth

  def initialize(name, berth)
    @name = name
    @berth = berth
  end
end

boat = Boat.new("Gull", 3)
boat.berth = 7
puts "#{boat.name} at berth #{boat.berth}"
p boat.respond_to?(:name=)
```

```output
Gull at berth 7
false
```

```notes
2 = "Read only."
3 = "Read and write."
14 = "No writer for the name."
```

# Public, private, protected

- `private` hides helper methods.
- `protected` lets same-class objects call each other.
- `def self.` defines a class method.

## ideia.md

```md
# Public, private, protected
- Methods are public unless you say otherwise. Instance methods below `private` can be called only on the object itself: write `name` or `self.name`, never `other.name`.
- `protected` also allows `other.name`, when `other` is of the same class. It suits comparisons between two objects.
- `private attr_writer :total` creates a writer for internal use. Call it as `self.total = 5`; without `self.`, that line creates a local variable.
- `def self.parse(text)` is a method of the class, called as `Boat.parse(text)`, not on an object.
- `self` is the current object: inside an instance method it is that object; in the class body it is the class.
- See the Ruby docs, "Module".
```

## cargo.rb

```ruby
class Cargo
  def self.from_line(line)
    new(line.to_i)
  end

  def initialize(kilos)
    @kilos = kilos
  end

  def label
    "cargo: #{rounded} t"
  end

  private

  def rounded
    (@kilos / 1000.0).round(1)
  end
end

cargo = Cargo.from_line("2350")
puts cargo.label
p cargo.respond_to?(:rounded)
```

```output
cargo: 2.4 t
false
```

```notes
2 = "Called on the class."
14 = "Everything below is private."
```

# Text and equality

- `to_s` is for people, `inspect` for programmers.
- `==` alone is not enough for a `Hash`.
- Define `eql?` and `hash` with it.

## ideia.md

```md
# Text and equality
- `puts` and interpolation call `to_s`. `p`, and the text of an array, call `inspect`.
- By default, two objects are equal only when they are the same object, even with the same data.
- Define `==` to say what equal means.
- A `Hash` and `uniq` use `hash` to find a candidate and `eql?` to confirm it. Define both next to `==`.
- The rule: if `a.eql?(b)`, then `a.hash == b.hash`. Build `hash` from exactly the fields that `==` compares, usually with `[a, b].hash`.
- See the Ruby docs, "Object".
```

## buoy.rb

```ruby
class Buoy
  attr_reader :code

  def initialize(code)
    @code = code
  end

  def ==(other) = other.is_a?(Buoy) && code == other.code
  alias eql? ==
  def hash = code.hash
  def to_s = "buoy #{code}"
  def inspect = "#<Buoy #{code}>"
end

a = Buoy.new("N4")
b = Buoy.new("N4")
puts a
p [a, b].uniq
p({ a => "lit" }[b])
```

```output
buoy N4
[#<Buoy N4>]
"lit"
```

```notes
9 = "`alias` gives `==` a second name."
19 = "`b` finds the entry stored with `a`."
```

## trap-seats.rb

{{quiz:c3-trap-1}}

## incident-mailing.log

{{quiz:c3-incident-1}}

# Value objects

- `Struct` builds a class from field names.
- `Data` is its immutable cousin.
- Both compare by fields.

## ideia.md

```md
# Value objects
- `Point = Struct.new(:x, :y)` creates a class with readers, writers, `==` and `hash` over the fields.
- `Point = Data.define(:x, :y)` creates readers only. There is no `x=`: its fields are never reassigned.
- A `Data` can be built by position or by keyword, and a missing field raises `ArgumentError`.
- `point.with(x: 5)` returns a new object with one field changed.
- Both work with `case`/`in`, because they answer `deconstruct_keys`.
- See the Ruby docs, "Data" and "Struct".
```

## tide.rb

```ruby
Tide = Data.define(:hour, :height)

low = Tide.new(hour: 6, height: 0.4)
later = low.with(hour: 18)
p later
p low.hour
p low.respond_to?(:hour=)

case later
in { height: Float => height } if height < 1
  puts "shallow: #{height} m"
end
```

```output
#<data Tide hour=18, height=0.4>
6
false
shallow: 0.4 m
```

```notes
4 = "A new object; `low` is untouched."
7 = "No writer exists."
```

## incident-booking.log

{{quiz:c4-incident-1}}

# Extra: ducks and conversions

- Ruby cares about what an object answers.
- `to_i` guesses; `Integer()` checks.

## ideia.md

```md
# Extra: ducks and conversions
- Duck typing: a method needs only the calls it makes, not a particular class. `respond_to?(:read)` asks whether a call exists.
- `to_s`, `to_i` and `to_a` are explicit conversions: you call them.
- `to_str`, `to_int` and `to_ary` are implicit: an object that defines them is accepted where a string, integer or array is expected.
- Where no conversion exists, Ruby raises `TypeError`. `String` is the class of text.
- `"7 km".to_i` reads the digits at the start and ignores the rest; with none, it gives `0`.
- `Integer("7 km")` raises `ArgumentError`. With `exception: false`, it gives `nil` instead.
- See the Ruby docs, "Implicit and Explicit Conversion".
```

## parse.rb

```ruby
p "7 km".to_i
p "km 7".to_i
p Integer("7", exception: false)
p Integer("7 km", exception: false)
p 7.respond_to?(:upcase)
```

```output
7
0
7
nil
false
```

```notes
2 = "No leading digits: `0`."
4 = "Refused, not guessed."
```

## incident-order.log

{{quiz:c5-incident-1}}
