+++
title = "Modules and mixins"
npc = "Master Bento Enxerto"
hello = [
  "In my yard one branch can be grafted onto many trees.",
  "What matters is knowing which branch answers first.",
]
after = "Good hands. Share through modules, wrap with `super`, and keep your patches inside their own fence."

[techniques.include-module-for-shared-behavior]
name = "A module for shared behavior"
desc = "Put behavior that several classes need in a module and `include` it. `ancestors` shows where it landed."

[techniques.prepend-to-wrap-a-method]
name = "`prepend` to wrap a method"
desc = "A prepended module runs before the class's own method and reaches it with `super`."

[techniques.refinements-instead-of-global-patches]
name = "Refinements instead of global patches"
desc = "`refine` changes a class only where `using` says so; reopening the class changes it for everyone."
+++

# Modules as namespaces

- A module groups names.
- `::` reaches inside it.
- `def self.` makes a module method.

## ideia.md

```md
# Modules as namespaces
- `module Shop ... end` holds constants, classes and methods under one name. Unlike a class, it has no `new`.
- A method or constant that Ruby cannot find raises `NoMethodError` or `NameError`.
- Reach a class or constant inside it with `::`, as in `Shop::Cart`. Two modules may each have a `Cart` without clashing.
- Inside the body of `module Shop ... end`, its constants can be written without the prefix.
- `def self.open` in a module is called as `Shop.open`. A plain `def` in a module waits for a class to mix it in.
- See the Ruby docs, "Module".
```

## harbor.rb

```ruby
module Harbor
  FEE = 12

  class Berth
    def cost(days) = days * FEE
  end

  def self.welcome = "fee: #{FEE}"
end

puts Harbor.welcome
p Harbor::Berth.new.cost(3)
p Harbor::FEE
```

```output
fee: 12
36
12
```

```notes
8 = "A method of the module itself."
12 = "`::` reaches the class inside."
```

# include, extend and ancestors

- `include` gives methods to instances.
- `extend` gives them to one object.
- `ancestors` is the search order.

## ideia.md

```md
# include, extend and ancestors
- `include Greets` puts the module's methods into every object of the class. They see that object's instance variables.
- `extend Greets` adds them to a single object. Written in a class body, that object is the class itself.
- A call looks along `ancestors`, from left to right, and takes the first method found. The class comes before the modules it includes.
- A later `include` sits closer to the class than an earlier one.
- `is_a?(Greets)` is true for an object that received the module either way.
- See the Ruby docs, "Module".
```

## flags.rb

```ruby
module Hails
  def hail = "Ahoy from #{name}"
end

module Counts
  def total = 2
end

class Ship
  include Hails
  extend Counts

  attr_reader :name

  def initialize(name) = @name = name
end

puts Ship.new("Tern").hail
p Ship.total
p Ship.ancestors.take(3)
```

```output
Ahoy from Tern
2
[Ship, Hails, Object]
```

```notes
10 = "For the instances."
11 = "For the class itself."
```

## trap-export.rb

{{quiz:c2-trap-1}}

## incident-labels.log

{{quiz:c2-incident-1}}

# prepend and lookup order

- `prepend` puts a module ahead of the class.
- `super` goes to the next method.
- Lookup follows one line.

## ideia.md

```md
# prepend and lookup order
- `prepend Loud` places the module before the class in `ancestors`, so its method runs first.
- Inside it, `super` calls the next method with that name further along the line: here, the one in the class.
- Written without parentheses, `super` passes on the same arguments. `super()` passes none.
- The line is: prepended modules, the class, included modules, then the superclass and its own.
- See the Ruby docs, "Module".
```

## bell.rb

```ruby
module Counted
  def ring(times)
    @count = @count.to_i + 1
    "#{super} (call #{@count})"
  end
end

class Bell
  prepend Counted

  def ring(times) = "dong " * times
end

bell = Bell.new
puts bell.ring(1)
puts bell.ring(2)
p Bell.ancestors.take(2)
```

```output
dong  (call 1)
dong dong  (call 2)
[Counted, Bell]
```

```notes
4 = "Calls `Bell#ring` with `times`."
17 = "The module comes first."
```

## incident-stock.log

{{quiz:c3-incident-1}}

# Comparable and Enumerable

- `Comparable` is built on `<=>`.
- `Enumerable` is built on `each`.
- Write one method, get many.

## ideia.md

```md
# Comparable and Enumerable
- `include Comparable` and define `<=>`: you get `<`, `>`, `==`, `between?` and `clamp`.
- `<=>` returns a negative number, zero or a positive number. It returns `nil` when the two cannot be compared.
- `include Enumerable` and define `each`, which hands every item to the block: you get `map`, `select`, `sort`, `sum`, `include?` and more.
- Both are ordinary mixins: your class writes the small part, the module writes the rest.
- See the Ruby docs, "Comparable" and "Enumerable".
```

## crates.rb

```ruby
class Crate
  include Comparable

  attr_reader :kg

  def initialize(weight) = @kg = weight
  def <=>(other) = kg <=> other.kg
end

class Hold
  include Enumerable

  def initialize(*crates) = @crates = crates
  def each(&) = @crates.each(&)
end

hold = Hold.new(Crate.new(40), Crate.new(15), Crate.new(70))
p hold.min.kg
p hold.sort.map(&:kg)
p Crate.new(20).between?(hold.min, hold.max)
```

```output
15
[15, 40, 70]
true
```

```notes
7 = "The only comparison you write."
14 = "`Enumerable` needs only this."
```

## incident-ranking.log

{{quiz:c4-incident-1}}

# Extra: refinements and module_function

- A refinement is a local patch.
- `using` switches it on.
- `module_function` shares a helper.

## ideia.md

```md
# Extra: refinements and module_function
- Reopening a class, as in `class String`, changes it for the whole program.
- A refinement is written with `refine String do ... end` inside a module. It does nothing until a file says `using` with that module.
- `using` at the top level holds from that line to the end of the file, and nowhere else.
- `module_function` makes the methods below it callable on the module. The copy that `include` brings into a class is private.
- See the Ruby docs, "Refinements".
```

## knots.rb

```ruby
module KnotWords
  refine Integer do
    def knots = "#{self} kn"
  end
end

module Speed
  module_function

  def mean(low, high) = (low + high) / 2
end

using KnotWords

puts Speed.mean(10, 14).knots
```

```output
12 kn
```

```notes
13 = "The patch starts here, in this file."
```
