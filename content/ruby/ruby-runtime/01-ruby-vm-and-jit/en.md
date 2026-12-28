+++
title = "YARV, YJIT and ZJIT"
npc = "Master Caio Fornalha"
hello = [
  "The spring runs hot under this rock. Your code does too, once the machine warms up.",
  "Before you guess what Ruby does, ask it to show you.",
]
after = "Good. Now you look at the instructions, keep your objects in one shape and switch the heat on."

[techniques.ruby-read-bytecode-first]
name = "Read the bytecode before guessing"
desc = "`RubyVM::InstructionSequence` lists what the VM will really execute."

[techniques.ruby-stable-object-shapes]
name = "Keep object shapes stable"
desc = "Assign the same instance variables, in the same order, in every object of a class."

[techniques.ruby-yjit-in-production]
name = "Enable YJIT in production"
desc = "Turn the JIT on in the process that serves traffic, and confirm it there."
+++

# From source to bytecode

- Prism parses, YARV runs.
- `disasm` shows the instructions.

## ideia.md

```md
# From source to bytecode
- **Prism** reads your source and builds a syntax tree. The compiler turns that tree into **bytecode**, and **YARV**, the virtual machine, executes it.
- `RubyVM::InstructionSequence.compile` takes a String of source and returns an object that holds the bytecode.
- `disasm` returns the listing as text: an offset, an instruction and its operands. `[Li]` marks the start of a line.
- YARV works on a stack: values are pushed, and an instruction consumes them.
- `+` and `*` have their own instructions, `opt_plus` and `opt_mult`.
- The listing is an internal detail that may change between releases: use it to investigate, not as a contract.
- See the Ruby docs, \"RubyVM::InstructionSequence\". Compare: Rust compiles ahead of time (`cargo build --release`), so there is no JIT and no warm-up.
```

## hour.rb

```ruby
code = "seconds = 60 * 60"
puts RubyVM::InstructionSequence.compile(code).disasm
```

```output
== disasm: #<ISeq:<compiled>@<compiled>:1 (1,0)-(1,17)>
local table (size: 1, argc: 0 [opts: 0, rest: -1, post: 0, block: -1, kw: -1@-1, kwrest: -1])
[ 1] seconds@0
0000 putobject                              60                        (   1)[Li]
0002 putobject                              60
0004 opt_mult                               <calldata!mid:*, argc:1, ARGS_SIMPLE>[CcCr]
0006 dup
0007 setlocal_WC_0                          seconds@0
0009 leave
```

```notes
2 = "One hour in seconds is still a multiplication here."
```

# Inline caches and object shapes

- A call site remembers what it saw.
- Same names, same order.

## ideia.md

```md
# Inline caches and object shapes
- An **inline cache** is a small memory beside an instruction, such as `<is:0>`, that keeps the result of the last lookup.
- A **shape** describes which instance variables an object has and in which order they were first set. Objects of one class may end up with different shapes.
- When the object at hand has the shape the cache saw, the variable is read straight from its position. Otherwise the VM looks it up again.
- So set them in `initialize`, in one fixed order.
- With `Warning[:performance] = true`, Ruby warns when one class reaches 8 shape variations.
- `RubyVM.stat(:next_shape_id)` grows each time a new shape is created: a counter for investigating.
```

## reader.rb

```ruby
class Boat
  def initialize(name) = @name = name
  def shout = @name.upcase
end
puts RubyVM::InstructionSequence.of(Boat.instance_method(:shout)).disasm
```

```output
== disasm: #<ISeq:shout@reader.rb:3 (3,2)-(3,26)>
0000 getinstancevariable                    :@name, <is:0>            (   3)[Ca]
0003 opt_send_without_block                 <calldata!mid:upcase, argc:0, ARGS_SIMPLE>
0005 leave                                  [Re]
```

```notes
5 = "`<is:0>` is the inline cache of this read."
```

## shape_count.rb

```ruby
class Crate
  def initialize(fields)
    fields.each { |field| instance_variable_set(field, 0) }
  end
end

def new_shapes
  before = RubyVM.stat(:next_shape_id)
  yield
  RubyVM.stat(:next_shape_id) - before
end

fields = %i[@weight @owner @port]
puts "same order: #{new_shapes { 6.times { Crate.new(fields) } }}"
orders = fields.permutation.to_a
puts "mixed order: #{new_shapes { orders.each { |order| Crate.new(order) } }}"
```

```output
same order: 3
mixed order: 12
```

```notes
14 = "Six objects, one path of three shapes."
16 = "Every order opens its own path."
```

## trap-parcel.rb

{{quiz:c2-trap-1}}

## incident-rows.log

{{quiz:c2-incident-1}}

# YJIT

- Machine code made at run time.
- Off unless someone turns it on.

## ideia.md

```md
# YJIT
- **YJIT** is a JIT compiler built into CRuby: code that runs often is translated to machine code while the program runs.
- Three ways to switch it on: the `--yjit` option, the `RUBY_YJIT_ENABLE=1` variable, or `RubyVM::YJIT.enable` in code.
- It speeds up time spent executing Ruby code. It cannot shorten a wait for the network or a database, nor the work done inside a method written in C.
- It needs a warm-up and uses extra memory for the generated code.
- `RubyVM::YJIT.enabled?` tells whether it is on.
- See the Ruby docs, \"RubyVM::YJIT\" and \"YJIT\".
```

## switch.rb

```ruby
p RubyVM::YJIT.enabled?
RubyVM::YJIT.enable
p RubyVM::YJIT.enabled?
```

```output
false
true
```

```notes
2 = "Turns YJIT on from inside the program."
```

## flag.rb

```ruby
puts RUBY_DESCRIPTION.include?("+YJIT")
p RubyVM::YJIT.enabled?
```

```output
true
true
```

```notes
1 = "The version string carries the mark."
```

## incident-release.log

{{quiz:c3-incident-1}}

# ZJIT

- A second JIT, still experimental.
- An idea to follow, not a default.

## ideia.md

```md
# ZJIT
- Ruby 4.0 ships **ZJIT**, a new JIT written in Rust. It compiles whole methods, a more classic design than YJIT's.
- It is experimental. In 4.0 the Ruby team asks to try it, but to hold off using it in production: it is faster than the interpreter, not yet as fast as YJIT.
- It is only there if Ruby was built with a Rust compiler available. `ruby --zjit` turns it on.
- A process runs one JIT at a time.
- Before changing anything, measure with your own workload: a microbenchmark says little about an application.
- See the Ruby docs, \"ZJIT\", and the Ruby 4.0 NEWS, \"JIT\".
```

## commands.txt

```text
ruby --yjit app.rb    # the JIT for production
ruby --zjit app.rb    # the experimental one, to try apart
```

# Extra: what dynamic calls cost

- `method_missing` is the last stop.
- A real method can be cached.

## ideia.md

```md
# Extra: what dynamic calls cost
- To call a method, the VM searches the object's class and its ancestors, and the call site caches what it finds.
- `method_missing` only runs after that search fails. There is no method of that name to find: a second call is made, with the name as an argument.
- With `send`, the call site in the bytecode is a call to `send`; the real name arrives as a value.
- A method created with `define_method` or written with `def` is a real method: it shows up in `method_defined?` and the caches work with it.
- Island 2 showed what metaprogramming buys. This is part of its price.
```

## lookup.rb

```ruby
class Ghost
  def method_missing(name, *args) = name == :tide ? "high" : super
  def respond_to_missing?(name, private = false) = name == :tide || super
end

class Solid
  define_method(:tide) { "high" }
end

[Ghost, Solid].each do |kind|
  puts "#{kind}: #{kind.new.tide}, #{kind.method_defined?(:tide)}"
end
puts RubyVM::InstructionSequence.compile("buoy.send(:tide)").disasm
```

```output
Ghost: high, false
Solid: high, true
== disasm: #<ISeq:<compiled>@<compiled>:1 (1,0)-(1,16)>
0000 putself                                                          (   1)[Li]
0001 opt_send_without_block                 <calldata!mid:buoy, argc:0, FCALL|VCALL|ARGS_SIMPLE>
0003 putobject                              :tide
0005 opt_send_without_block                 <calldata!mid:send, argc:1, ARGS_SIMPLE>
0007 leave
```

```notes
11 = "Both answer the call, only one has the method."
13 = "The name travels as a value: `:tide`."
```

## incident-price.log

{{quiz:c5-incident-1}}
