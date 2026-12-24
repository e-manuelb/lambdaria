+++
title = "Metaprogramming"
npc = "Master Ulisses Molde"
hello = [
  "My tools make other tools. That is why I keep them sharp and keep them few.",
  "First we will call a method by its name. Only later will we make one.",
]
after = "Good. Write the plain method until it hurts, and when you do build a mould, make it answer honestly."

[techniques.public-send-over-send]
name = "`public_send` rather than `send`"
desc = "When the method name comes from data, `public_send` refuses private methods. Better still, choose from a list you wrote."

[techniques.respond-to-missing-with-method-missing]
name = "`respond_to_missing?` with `method_missing`"
desc = "Override both together, and call `super` for names you do not handle."

[techniques.plain-method-before-metaprogramming]
name = "A plain method first"
desc = "Generate methods only when the list is long or comes from data. A method written by hand can be searched and read."
+++

# Calling by name

- `send` calls a method named by data.
- It reaches private ones too.
- `public_send` does not.

## ideia.md

```md
# Calling by name
- `robot.public_send(:walk, 3)` is `robot.walk(3)` with the name as a value: a symbol or a string.
- That lets a table or a loop decide which method runs.
- `send` ignores `private`. It is handy inside tests and dangerous with names that come from outside.
- `public_send` follows the normal rules of visibility.
- A refused call and an unknown name both raise `NoMethodError`.
- When the name comes from a user, check it against a list you wrote before calling anything.
- See the Ruby docs, "Object".
```

## robot.rb

```ruby
class Robot
  ALLOWED = %w[wave bow].freeze

  def wave = "o/"
  def bow = "_o_"

  def perform(command)
    return "unknown" unless ALLOWED.include?(command)

    public_send(command)
  end

  private

  def wipe = "memory gone"
end

robot = Robot.new
puts robot.perform("bow")
puts robot.perform("wipe")
puts robot.send(:wipe)
```

```output
_o_
unknown
memory gone
```

```notes
8 = "The list is the real guard."
21 = "`send` walks past `private`."
```

## trap-remote.rb

{{quiz:c1-trap-1}}

# define_method

- `define_method` creates a method while running.
- A plain `def` is easier to find.
- Generate only long or data-driven lists.

## ideia.md

```md
# define_method
- `define_method(:name) { ... }` adds an instance method to the class, with the block as its body.
- The block still sees the local variables around it, such as the one of the loop that creates it.
- Before generating, write the plain version. Methods written by hand are often clearer than a loop.
- Nobody can search the code for a name that exists only while the program runs.
- See the Ruby docs, "Module".
```

## plain.rb

```ruby
class Door
  def initialize(state) = @state = state
  def open? = @state == "open"
  def locked? = @state == "locked"
end

p Door.new("open").open?
p Door.new("open").locked?
```

```output
true
false
```

```notes
3 = "Easy to search for."
```

## states.rb

```ruby
class Order
  STATES = %w[new paid packed shipped returned].freeze

  STATES.each do |name|
    define_method("#{name}?") { @state == name }
  end

  def initialize(state) = @state = state
end

p Order.new("paid").paid?
p Order.public_instance_methods(false).size
```

```output
true
5
```

```notes
5 = "`name` comes from the loop."
```

# method_missing

- Ruby calls it when a method is absent.
- Keep `respond_to_missing?` in step.
- Call `super` for the rest.

## ideia.md

```md
# method_missing
- `method_missing(name, *args)` runs when the lookup finds nothing. It can answer for whole families of names.
- `super` in it raises the usual `NoMethodError`.
- `respond_to_missing?` declares those names, so that Ruby treats them as methods the object has.
- Every such call first searches the whole lookup line and fails, so it costs more than a real method, and it is harder to debug.
- See the Ruby docs, "BasicObject".
```

## prices.rb

```ruby
class Prices
  def initialize(table) = @table = table

  def method_missing(name, *args)
    return @table[name] if @table.key?(name)

    super
  end

  def respond_to_missing?(name, include_private = false)
    @table.key?(name) || super
  end
end

prices = Prices.new(rope: 9)
p prices.rope
p prices.respond_to?(:rope)
p prices.respond_to?(:rpoe)
```

```output
9
true
false
```

```notes
7 = "Unknown names still fail."
10 = "Same test as above."
```

## incident-config.log

{{quiz:c3-incident-1}}

# Singleton classes and hooks

- One object can have its own methods.
- Hooks run when a class is built.
- A class macro is a class method.

## ideia.md

```md
# Singleton classes and hooks
- Every object has a hidden singleton class for methods of its own. `def lamp.blink` adds one, and `class << self` opens the class's own.
- `included(base)` runs when a module is included, and `inherited(child)` when a class gets a subclass. Call `super` in `inherited`.
- A common use: `included` calls `base.extend(ClassMethods)`, giving the class a macro such as `list_of :items`.
- Inside `list_of`, `self` is the class, so `@lists` is kept on the class object, not on each instance.
- See the Ruby docs, "Module" and "Class".
```

## macro.rb

```ruby
module Collects
  module ClassMethods
    attr_reader :lists

    def list_of(name)
      (@lists ||= []) << name
      define_method(name) { [] }
    end
  end

  def self.included(base) = base.extend(ClassMethods)
end

class Crew
  include Collects

  list_of :sailors
end

p Crew.lists
p Crew.new.sailors
```

```output
[:sailors]
[]
```

```notes
11 = "Runs at the `include`."
17 = "A class method called in the class body."
```

## incident-export.log

{{quiz:c4-incident-1}}

# Extra: open classes

- Any class can be reopened.
- The change is global.
- Refinements keep it local.

## ideia.md

```md
# Extra: open classes
- `class Integer ... end` adds or replaces methods for every integer in the program, including those used by your gems.
- This is called monkey patching. Replacing an existing method is silent unless warnings are on.
- Prefer a module with a plain method, or a refinement.
- Ruby 4.0 also has `Ruby::Box`, an experimental feature that isolates definitions. It is off unless `RUBY_BOX=1` is set, so do not build on it yet.
- See the Ruby docs, "Ruby::Box".
```

## patch.rb

```ruby
class Integer
  def minutes = self * 60
end

module Clock
  def self.minutes(count) = count * 60
end

p 5.minutes
p Clock.minutes(5)
```

```output
300
300
```

```notes
2 = "Every integer changed."
6 = "Only whoever asks."
```

## incident-slug.log

{{quiz:c5-incident-1}}
