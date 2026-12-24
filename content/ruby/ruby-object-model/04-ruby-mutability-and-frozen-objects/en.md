+++
title = "Mutability and frozen objects"
npc = "Master Iara Gelo"
hello = [
  "On this shelf some things melt and some are ice.",
  "Before you write on one, ask who else is holding it.",
]
after = "Well kept. Copy what is not yours, freeze what must not move, and measure text by its characters."

[techniques.dup-before-changing-an-argument]
name = "Copy before changing an argument"
desc = "A method that needs to change what it received builds a new object, or copies it with `dup` first."

[techniques.freeze-constants]
name = "Freeze your constants"
desc = "A constant holds a reference, not a fixed value. `freeze` the object, and what it holds."

[techniques.count-characters-not-bytes]
name = "Count characters, not bytes"
desc = "Text that people read is measured with `length` and cut with `[]`. Bytes are for storage and networks."
+++

# Names and objects

- A variable is a name for an object.
- `<<` changes the object.
- `+` builds a new one.

## ideia.md

```md
# Names and objects
- Assigning `b = a` copies nothing: two names now point to one object.
- A method receives that same object. What it changes, the caller sees.
- `<<`, `push` and methods ending in `!`, such as `reverse!`, change the object itself.
- `+`, `map` and `a += x` build a new object. `a += x` then points the name `a` at it.
- See the Ruby docs, "Assignment".
```

## names.rb

```ruby
crew = ["Ada"]
same = crew
other = crew + ["Bo"]
same << "Cy"

p crew
p other
p same.equal?(crew)
p other.equal?(crew)
```

```output
["Ada", "Cy"]
["Ada", "Bo"]
true
false
```

```notes
3 = "A new array."
4 = "Changes the shared one."
```

## trap-meeting.rb

{{quiz:c1-trap-1}}

# Copies: dup and clone

- `dup` copies the outer object.
- What is inside stays shared.
- `clone` keeps more of the original.

## ideia.md

```md
# Copies: dup and clone
- `dup` makes a shallow copy: a new array or hash that holds the same inner objects.
- Changing the outer copy is safe. Changing an inner object through it changes the original too.
- A deep copy duplicates each level you intend to change, for instance with `map` or `transform_values`.
- `clone` also keeps the frozen state and the singleton methods of the object. `dup` drops both.
- See the Ruby docs, "Object".
```

## shelves.rb

```ruby
shelves = { north: ["salt"], south: ["tar"] }
shallow = shelves.dup
deep = shelves.transform_values(&:dup)

shallow[:north] << "oil"
deep[:south] << "wax"

p shelves
p deep
```

```output
{north: ["salt", "oil"], south: ["tar"]}
{north: ["salt"], south: ["tar", "wax"]}
```

```notes
5 = "Reaches the original."
6 = "Stays in the copy."
```

## incident-invoice.log

{{quiz:c2-incident-1}}

# freeze and literals

- `freeze` forbids changes.
- It reaches one level only.
- String literals are about to be frozen.

## ideia.md

```md
# freeze and literals
- After `freeze`, changing the object raises `FrozenError`. `frozen?` asks about it.
- `freeze` is shallow: a frozen array may hold strings that still change.
- A constant only fixes the name. Freeze the object it points to, and the items inside.
- In Ruby 4.0 a literal such as `"abc"` can still be changed, but it warns when deprecation warnings are on. With `# frozen_string_literal: true` it is frozen.
- `+"abc"` gives a string you may change.
- See the Ruby docs, "Object".
```

## ports.rb

```ruby
PORTS = %w[Faro Lagos].map(&:freeze).freeze

p PORTS.frozen?
p PORTS.first.frozen?

begin
  PORTS << "Olhao"
rescue FrozenError => e
  puts e.class
end
```

```output
true
true
FrozenError
```

```notes
1 = "Items first, then the list."
```

## chilled.rb

```ruby
word = "tide"
p word.frozen?
word << "s"
p word
```

```output
false
"tides"
chilled.rb:3: warning: literal string will be frozen in the future (run with --debug-frozen-string-literal for more information)
```

```notes
3 = "With `-W:deprecated`, it works and warns."
```

## incident-options.log

{{quiz:c3-incident-1}}

# Characters and bytes

- A string has an encoding.
- `length` counts characters.
- `bytesize` counts bytes.

## ideia.md

```md
# Characters and bytes
- A string is a run of bytes plus an encoding that says how to read them. UTF-8 is the usual one.
- In UTF-8 a letter with an accent takes more than one byte. `length` and `[]` work in characters; `bytesize` and `byteslice` work in bytes.
- `encode` converts the bytes to another encoding. `force_encoding` keeps the bytes and changes only the label.
- `valid_encoding?` is `false` when the bytes make no sense under the label, and `scrub` replaces the bad ones.
- See the Ruby docs, "Encoding".
```

## letters.rb

```ruby
word = "maré"
p word.length
p word.bytesize
p word[3]

latin = word.encode("ISO-8859-1")
p latin.bytesize
p latin.encoding
```

```output
4
5
"é"
4
#<Encoding:ISO-8859-1>
```

```notes
3 = "`é` takes two bytes."
6 = "Bytes are converted."
```

## incident-badges.log

{{quiz:c4-incident-1}}

# Extra: values that never change

- Numbers, symbols and `nil` are immutable.
- `Ractor.make_shareable` freezes deeply.

## ideia.md

```md
# Extra: values that never change
- Integers, symbols, `true`, `false` and `nil` cannot be changed, so sharing them is harmless.
- `x += 1` does not alter the number: it points `x` at another one.
- A symbol is one object however many times you write it, which is why it suits keys and names.
- `Ractor.make_shareable(value)` freezes the value and everything it holds, at any depth.
- See the Ruby docs, "Ractor".
```

## deep.rb

```ruby
p :port.equal?(:port)
p 42.frozen?

chart = { legs: [["Faro", 12]] }
Ractor.make_shareable(chart)
p chart[:legs].frozen?
p chart[:legs].first.first.frozen?
```

```output
true
true
true
true
```

```notes
5 = "Freezes every level."
```
