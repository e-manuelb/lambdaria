+++
title = "Everything is an object"
npc = "Master Dario Rubro"
hello = [
  "Sit down. Here even the number 5 answers questions, and even nothing has a class.",
  "We will see what is false, what a decimal sum is worth and when two values are equal.",
]
after = "Good. Only `nil` and `false` are falsy, money does not go into a `Float`, and equality has more than one meaning."

[techniques.only-nil-and-false-are-falsy]
name = "Only `nil` and `false` are falsy"
desc = "In an `if`, `0`, `\"\"` and `[]` count as true. To know whether something is zero, empty or missing, ask that: `zero?`, `empty?`, `nil?`."

[techniques.safe-navigation-where-nil-is-valid]
name = "`&.` only where `nil` is a valid answer"
desc = "`a&.method` gives `nil` when `a` is `nil`. Use it when the absence is expected; where it is a defect, let the error show."

[techniques.exact-amounts-without-float]
name = "Exact amounts without `Float`"
desc = "`Float` holds many decimals only approximately. For amounts that must add up, use integers (cents), `Rational` or `BigDecimal`."
+++

# Everything answers

- Every value is an object, with a class.
- You can call methods even on literals.
- `ancestors` shows where methods come from.

## ideia.md

```md
# Everything answers
- In Ruby, numbers, strings, `true`, `false` and `nil` are objects: they have a class and respond to methods.
- You call a method with a dot: `"rope".length`. A literal is a value written straight into the code.
- `.class` tells you the object's class.
- `3.times { ... }` runs the part in braces three times.
- `nil` means no value. It is an object too and has methods.
- `Integer.ancestors` lists the `Integer` class and everything it inherits methods from, in lookup order.
- See the Ruby docs, "Object".
```

## classes.rb

```ruby
p 5.class
p "rope".class
p nil.class
p true.class
p 3.14.round
3.times { puts "knot" }
p nil.to_a
```

```output
Integer
String
NilClass
TrueClass
3
knot
knot
knot
[]
```

```notes
5 = "`round` answers with the rounded number."
7 = "Even `nil` answers: an empty list."
```

## ancestors.rb

```ruby
p Integer.ancestors
p 10.even?
```

```output
[Integer, Numeric, Comparable, Object, Kernel, BasicObject]
true
```

```notes
1 = "`Numeric`, `Comparable` and `Object` all contribute methods."
```

# Truthy and falsy

- Only `nil` and `false` are falsy.
- `&.` skips the call when the value is `nil`.
- `||` picks a fallback value.

## ideia.md

```md
# Truthy and falsy
- In a condition, only `nil` and `false` count as false. `0`, `""` and `[]` count as true.
- `!value` flips it: `true` for a falsy value and `false` for a truthy one.
- Direct questions: `value.nil?` is `true` only for `nil`; `number.zero?`, only for zero.
- `a || b` gives `a` if it is truthy; otherwise `b`. It is the common way to write a fallback value.
- `a&.method` is safe navigation: if `a` is `nil`, that call does not run and the result is `nil`. It skips only that call: a method chained after it without `&.` still runs, on `nil`.
- It only deals with `nil`. With `false`, the method is called as usual.
- Use `&.` where the absence is expected. Used everywhere, it hides defects.
- See the Ruby docs, "Calling Methods".
```

## truth.rb

```ruby
values = [0, "", [], nil, false]
values.each do |value|
  if value
    puts "#{value.inspect} is truthy"
  else
    puts "#{value.inspect} is falsy"
  end
end
```

```output
0 is truthy
"" is truthy
[] is truthy
nil is falsy
false is falsy
```

```notes
2 = "`each` runs the block once for each item."
4 = "`inspect` gives the text that `p` would show."
```

## nickname.rb

```ruby
nickname = nil
p nickname&.upcase
p nickname&.upcase&.length
p nickname || "no nickname"
nickname = "seagull"
p nickname&.upcase
p false&.to_s
```

```output
nil
nil
"no nickname"
"SEAGULL"
"false"
```

```notes
2 = "`nil` reaches the end with no error."
4 = "The fallback is used because the value is `nil`."
7 = "`false` is not `nil`: `to_s` runs."
```

## armadilha-alerta.rb

{{quiz:c2-trap-1}}

## incidente-desconto.log

{{quiz:c2-incident-1}}

# Numbers

- `Integer` grows as far as needed.
- `Float` is approximate.
- Between integers, `/` drops the fraction.

## ideia.md

```md
# Numbers
- An `Integer` does not overflow: it passes the 64-bit limit and stays exact.
- A `Float` is a binary number with limited precision. `0.1 + 0.2` is not exactly `0.3`.
- Between two integers, `/` rounds down. For a result with decimals, use `fdiv` or give one side a point (`7.0`).
- `Rational` is an exact fraction. The suffix `r` makes one: `3r`, `0.5r`.
- For money, the common choice is counting cents in integers.
- `1.upto(5) { |n| ... }` runs the part with `n` from 1 to 5.
- In Lambdaria, the coordinate sums in `crates/shared/src/path.rs` have to watch for overflow, since Rust integers have a fixed size.
- See the Ruby docs, "Integer", "Float" and "Rational".
```

## factorial.rb

```ruby
total = 1
1.upto(25) { |n| total *= n }
puts total
puts total.class
```

```output
15511210043330985984000000
Integer
```

```notes
2 = "`*=` multiplies and keeps the result under the same name."
4 = "Still an `Integer`, however large."
```

## sums.rb

```ruby
p 0.1 + 0.2
p 0.1 + 0.2 == 0.3
p 0.1r + 0.2r == 0.3r
p 7 / 2
p 7.fdiv(2)
```

```output
0.30000000000000004
false
true
3
3.5
```

```notes
2 = "The sum differs in the last digit."
3 = "With exact fractions it matches."
4 = "The fraction is dropped."
```

## incidente-total.log

{{quiz:c3-incident-1}}

# Symbols and equality

- A symbol is a fixed name.
- `==` compares the value; `equal?`, the identity.
- A `Hash` looks keys up with `eql?`.

## ideia.md

```md
# Symbols and equality
- `:sail` is a symbol: an immutable name, used as a label. There is only one `:sail` in the program.
- A string (`"sail"`) is another thing: two equal strings can be two objects, and a symbol and a string are not equal.
- `b = a` does not copy: both names point to the same object.
- `==` asks whether the values are equal. `equal?` asks whether they are the same object.
- `eql?` is stricter than `==` with numbers and is what a `Hash` uses to find keys.
- A `Hash` holds pairs: `prices = { "sail" => 30 }`; `prices["sail"]` looks one up. A missing key gives `nil`.
- There is also `===`, used by `case`, which appears with the fourth master.
- See the Ruby docs, "Symbol" and "Object".
```

## same.rb

```ruby
a = "sail"
b = "sail"
p a == b
p a.equal?(b)
p :sail.equal?(:sail)
p a == :sail
p a.to_sym == :sail
```

```output
true
false
true
false
true
```

```notes
4 = "Same value, two objects."
6 = "A string and a symbol differ."
7 = "`to_sym` converts the string."
```

## keys.rb

```ruby
p 1 == 1.0
p 1.eql?(1.0)
boxes = { 1 => "one" }
p boxes[1]
p boxes[1.0]
```

```output
true
false
"one"
nil
```

```notes
2 = "`eql?` does not accept the `Float`."
5 = "So the lookup finds nothing."
```

## incidente-pagamento.log

{{quiz:c4-incident-1}}

# Extra: decimals and comparison

- `BigDecimal` is an exact decimal, in a separate gem.
- `Comparable` provides comparison methods.

## ideia.md

```md
# Decimals and comparison
- `BigDecimal` keeps decimal numbers exactly as written. It comes in a gem (`bigdecimal`), loaded with `require`.
- Build one from a string, such as `BigDecimal("2.50")`, so that the digits arrive intact.
- `to_s("F")` shows the number without scientific notation.
- `Comparable` is a module that gives `<`, `>`, `between?` and `clamp` to whatever knows how to compare itself. Numbers and strings already use it.
- `clamp(min, max)` returns the value itself if it is within the limits, or else the nearest limit.
- Lambdaria's shared track treats money in depth in a chapter of its own.
- See the Ruby docs, "Comparable".
```

## price.rb

```ruby
require "bigdecimal"

sum = BigDecimal("0.1") + BigDecimal("0.2")
puts sum.to_s("F")
p sum == BigDecimal("0.3")
```

```output
0.3
true
```

```notes
1 = "The gem has to be loaded."
```

## compare.rb

```ruby
p 15.clamp(1, 10)
p 5.between?(1, 10)
p "apple" < "banana"
p Integer.include?(Comparable)
```

```output
10
true
true
true
```

```notes
1 = "Above the limit: you get the limit."
3 = "Strings compare by character code, in order."
4 = "`include?` asks whether the module is there."
```
