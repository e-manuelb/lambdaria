+++
title = "Memory and the garbage collector"
npc = "Master Olga Borbulha"
hello = [
  "Every bubble in this pool rises and goes. Some bubbles of your program never do.",
  "The collector only takes what nobody is holding.",
]
after = "Well done. Now you count what stays, and you know who is holding it."

[techniques.ruby-read-gc-stat-deltas]
name = "Read `GC.stat` deltas, not totals"
desc = "Take a reading before and after the work, and compare the two."

[techniques.ruby-bound-every-cache]
name = "Bound every cache"
desc = "Every cache has a maximum size and a rule for what leaves."

[techniques.ruby-weak-keys-for-object-caches]
name = "Key per-object caches weakly"
desc = "With `ObjectSpace::WeakKeyMap`, a cache entry does not keep its key alive by itself."
+++

# Slots and heaps

- Each object takes a slot.
- The GC frees slots nobody can reach.

## ideia.md

```md
# Slots and heaps
- Ruby keeps objects in fixed-size **slots**, grouped in pages. There are several **heaps**, each with its own slot size.
- What does not fit in the slot, such as the text of a long string, lives in separately allocated memory.
- The **garbage collector** follows references from the roots (constants, locals, the stack) and frees what it cannot reach.
- `ObjectSpace.count_objects` counts slots by internal type; `:T_OBJECT` is an instance of a plain class of yours. `ObjectSpace.each_object` visits the live instances of a class.
- Counts include things you did not create. Run `GC.start` first and compare differences.
- See the Ruby docs, \"ObjectSpace\". Compare: Rust frees at the end of scope (`Drop`), with no collector.
```

## slots.rb

```ruby
class Ticket
  def initialize(seat) = @seat = seat
end

GC.start
before = ObjectSpace.count_objects[:T_OBJECT]
tickets = Array.new(10_000) { |seat| Ticket.new(seat) }
after = ObjectSpace.count_objects[:T_OBJECT]
puts "slots: #{(after - before).round(-3)}"
puts "tickets: #{ObjectSpace.each_object(Ticket).count}"
puts "array: #{tickets.size}"
```

```output
slots: 10000
tickets: 10000
array: 10000
```

```notes
9 = "Rounded: the runtime allocates a little too."
10 = "The array still holds every one."
```

# Generations and counters

- Young objects are checked often.
- Compare two readings.

## ideia.md

```md
# Generations and counters
- The GC is **generational**: most objects die young, so a **minor** collection looks only at the new ones. One that survives several collections is promoted to **old**, and only a **major** collection checks it again.
- It is also **incremental**: the marking of a major collection can be split into small steps between your code.
- `GC.compact` moves objects together, to reduce fragmentation. It is a call you make, not the default.
- `GC.stat` holds counters since the process started: `total_allocated_objects`, `minor_gc_count`, `major_gc_count`, `compact_count`. A total means little alone; the difference between two readings tells what one piece of work did.
- See the Ruby docs, \"GC\".
```

## deltas.rb

```ruby
def changes
  before = GC.stat
  yield
  after = GC.stat
  after.to_h { |key, value| [key, value - before[key]] }
end

work = changes { 100_000.times { Object.new } }
puts "allocated: #{work[:total_allocated_objects].round(-4)}"
full = changes { GC.start }
puts "major: #{full[:major_gc_count]}"
moved = changes { GC.compact }
puts "compactions: #{moved[:compact_count]}"
```

```output
allocated: 100000
major: 1
compactions: 1
```

```notes
4 = "A second reading, to subtract from the first."
9 = "Rounded to the nearest ten thousand."
```

## incident-worker.log

{{quiz:c2-incident-1}}

# Leaks with a collector

- Reachable means kept.
- Caches need a limit.

## ideia.md

```md
# Leaks with a collector
- A GC language leaks when something you forgot still references objects. Constants, class instance variables and global caches live as long as the process.
- A cache needs a maximum and a rule for what leaves: drop the oldest entry (a `Hash` keeps insertion order) or expire by time.
- `ObjectSpace::WeakMap` holds keys and values weakly and finds a key by **identity**: the very same object.
- `ObjectSpace::WeakKeyMap` holds only the keys weakly; values are held strongly. It finds a key by **equality**.
- Weak references are no substitute for a limit: when an entry goes is up to the GC.
- See the Ruby docs, \"ObjectSpace::WeakMap\" and \"ObjectSpace::WeakKeyMap\".
```

## leak.rb

```ruby
class Sensor
  @history = []
  def self.record(item) = @history << item

  def initialize(id)
    @id = id
    Sensor.record(self)
  end
end

10_000.times { |id| Sensor.new(id) }
GC.start
puts "alive: #{ObjectSpace.each_object(Sensor).count}"
```

```output
alive: 10000
```

```notes
7 = "The class keeps a reference to each one."
```

## weak_maps.rb

```ruby
boat = "Gull".dup
twin = "Gull".dup

by_key = ObjectSpace::WeakKeyMap.new
by_object = ObjectSpace::WeakMap.new
by_key[boat] = "pier 2"
by_object[boat] = "pier 2"

p by_key[twin]
p by_object[twin]
p by_object[boat]
```

```output
"pier 2"
nil
"pier 2"
```

```notes
9 = "An equal String is enough here."
11 = "Here it has to be the same object."
```

## trap-rates.rb

{{quiz:c3-trap-1}}

## incident-audit.log

{{quiz:c3-incident-1}}

# Memory outside the slots

- Big data lives elsewhere.
- Freed is not the same as returned.

## ideia.md

```md
# Memory outside the slots
- A large String takes one slot, plus a buffer asked from the system's allocator (`malloc`). Object counts barely notice it.
- `ObjectSpace.memsize_of`, from `objspace`, estimates the bytes of one object.
- The process's resident memory (**RSS**) need not fall after a collection: freed slots are reused by Ruby, and the allocator may keep freed buffers for later.
- With many threads, glibc's allocator creates several arenas; `MALLOC_ARENA_MAX` limits them. **jemalloc** is another allocator some teams use. Both are ideas to measure, not rules.
```

## buffers.rb

```ruby
require "objspace"

GC.start
before = GC.stat(:total_allocated_objects)
chart = "~" * 5_000_000
made = GC.stat(:total_allocated_objects) - before
puts "objects made: #{made < 10}"
puts "over 5 MB: #{ObjectSpace.memsize_of(chart) > 5_000_000}"
```

```output
objects made: true
over 5 MB: true
```

```notes
7 = "A handful of objects for five million bytes."
```

## incident-export.log

{{quiz:c4-incident-1}}

# Extra: GC tuning variables

- Read when Ruby starts.
- Defaults are usually right.

## ideia.md

```md
# Extra: GC tuning variables
- The GC reads environment variables when the process starts, so they are set before launching it.
- `RUBY_GC_HEAP_GROWTH_FACTOR` controls how fast the heap grows; `RUBY_GC_MALLOC_LIMIT`, how much `malloc` memory triggers a collection.
- The defaults are usually right. A change made without a measurement may only trade memory for more frequent collections.
- Change one variable at a time, under real load, and compare `GC.stat` and RSS before and after.
```

## launch.txt

```text
# set before the process starts
RUBY_GC_HEAP_GROWTH_FACTOR=1.2 bundle exec puma
```
