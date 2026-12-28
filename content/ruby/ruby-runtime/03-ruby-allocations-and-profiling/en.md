+++
title = "Allocations and profiling"
npc = "Master Tito Conta-Gotas"
hello = [
  "Count the drops before you blame the pipe.",
  "A guess is free. That is why it is worth so little.",
]
after = "Good. You counted first, and only then did you touch the code."

[techniques.ruby-count-allocations-first]
name = "Count allocations before optimizing"
desc = "Measure how many objects the code creates, change it, and count again."

[techniques.ruby-freeze-literals-in-hot-code]
name = "Freeze string literals in hot code"
desc = "With `# frozen_string_literal: true`, a fixed literal is not a new String on each call."

[techniques.ruby-profile-before-optimizing]
name = "Profile before optimizing"
desc = "Find where the time or the objects really go, and change that."
+++

# Count before you change

- Objects cost time to make and collect.
- A counter around a block.

## idea.md

```md
# Count before you change
- Every object Ruby creates is work now, and work for the garbage collector later.
- `GC.stat(:total_allocated_objects)` only grows. Read it before and after a block, and the difference is what was created in between.
- The measurement can add an object or two. Run the code 1,000 times and use integer division: that noise disappears, and you get objects per call.
- Counts depend on the Ruby version, so compare before and after on the same one.
- See the Ruby docs, \"GC\" (`stat`).
```

## count.rb

```ruby
def allocations
  before = GC.stat(:total_allocated_objects)
  yield
  GC.stat(:total_allocated_objects) - before
end

def per_call(&)
  allocations { 1_000.times(&) } / 1_000
end

boat = "gull"
puts(per_call { "kg" })
puts(per_call { :kg })
puts(per_call { boat.upcase })
puts(per_call { boat.upcase.reverse })
```

```output
1
0
1
2
```

```notes
12 = "A literal String is a new object."
13 = "A Symbol is not."
15 = "Two steps, two new Strings."
```

# Ask a memory profiler

- Which class, which line.
- Allocated and retained.

## idea.md

```md
# Ask a memory profiler
- The `memory_profiler` gem runs a block and records each object created in it.
- **Allocated** counts everything created. **Retained** counts what is still alive after the block and a collection.
- A report has rows by class and by location (file and line), for allocated and for retained: `allocated_objects_by_class`, `retained_objects_by_location` and so on.
- `report.pretty_print` prints it all. It is long, so pick the rows you need.
- Tracing slows the program a lot: use it on a sample of the work, not on live traffic.
- Compare: the counting allocator in `rust-profiling-and-benchmarks`.
- See the `memory_profiler` docs, README.
```

## report.rb

```ruby
require "memory_profiler"

kept = []

def label(crate) = "crate-".dup << crate.to_s

report = MemoryProfiler.report do
  500.times do |crate|
    text = label(crate)
    kept << text if crate < 100
  end
end

puts "allocated: #{report.total_allocated}"
puts "retained: #{report.total_retained}"
report.allocated_objects_by_class.each { |row| puts "#{row[:data]} #{row[:count]}" }
report.allocated_objects_by_location.each do |row|
  puts "#{File.basename(row[:data])} #{row[:count]}"
end
```

```output
allocated: 1500
retained: 100
String 1500
report.rb:5 1500
```

```notes
5 = "Three Strings per call."
10 = "Only these outlive the block."
```

## incident-endpoint.log

{{quiz:c2-incident-1}}

# Cheaper by count

- Fewer objects for the same result.
- Count both versions.

## idea.md

```md
# Cheaper by count
- `# frozen_string_literal: true`, at the top of a file, makes its literals frozen. A literal whose text is fixed is then one shared object.
- `+""` gives a mutable String when you need one. `<<` changes it in place; `+` and `+=` build another.
- Each step of a chain such as `map` then `select` builds its own Array, and whatever the block creates for each element. `each_with_object` collects into one result.
- A Symbol is one object per name. A Hash keyed by Symbols needs no new String to look something up.
- These matter in code that runs very often. Elsewhere, write what reads best.
```

## build.rb

```ruby
# frozen_string_literal: true

def allocations
  before = GC.stat(:total_allocated_objects)
  yield
  GC.stat(:total_allocated_objects) - before
end

def per_item(&)
  allocations(&) / 1_000
end

rows = Array.new(1_000) { |id| [id, "boat"] }
chain = per_item do
  rows.map { |id, name| [id, name.upcase] }.select { |_, name| name.start_with?("B") }.to_h
end
single = per_item do
  rows.each_with_object({}) do |(id, name), found|
    upper = name.upcase
    found[id] = upper if upper.start_with?("B")
  end
end
puts chain
puts single

log = +""
puts(per_item { 1_000.times { log << "x" } })
text = ""
puts(per_item { 1_000.times { text += "x" } })
```

```output
2
1
0
1
```

```notes
15 = "A pair Array and a String per row."
19 = "Only the String."
27 = "Appends to the same String."
29 = "A new String each time."
```

## keys.rb

```ruby
def allocations
  before = GC.stat(:total_allocated_objects)
  yield
  GC.stat(:total_allocated_objects) - before
end

def per_call(&)
  allocations { 1_000.times(&) } / 1_000
end

by_text = { "kg" => 3 }
by_name = { kg: 3 }
puts(per_call { by_text.fetch("kg") })
puts(per_call { by_name.fetch(:kg) })
```

```output
1
0
```

```notes
13 = "No magic comment here: a new key String."
```

## keys_frozen.rb

```ruby
# frozen_string_literal: true

def allocations
  before = GC.stat(:total_allocated_objects)
  yield
  GC.stat(:total_allocated_objects) - before
end

def per_call(&)
  allocations { 1_000.times(&) } / 1_000
end

by_text = { "kg" => 3 }
puts(per_call { by_text.fetch("kg") })
```

```output
0
```

```notes
14 = "Printed 1 in keys.rb, without the comment."
```

## trap_names.rb

{{quiz:c3-trap-1}}

# Timing, as an idea

- Seconds change from run to run.
- Counts stay put.

## idea.md

```md
# Timing, as an idea
- `Benchmark.realtime` returns the seconds a block took. The `benchmark-ips` gem repeats a block for a few seconds and reports runs per second.
- Time depends on the machine, on what else is running, on heat and power settings, and on warm-up and the JIT.
- Compare two versions on the same machine, in the same run, and repeat it. A difference smaller than the noise means nothing.
- A faster small piece is not a faster request: see how much of the request it was.
- That is why these lessons print counts and show times only as one recorded example.
- See the Ruby docs, \"Benchmark\", and the `benchmark-ips` docs.
```

## measure.rb

```ruby
require "benchmark"
require "benchmark/ips"

names = Array.new(1_000) { "boat" }

seconds = Benchmark.realtime do
  100.times { names.map(&:upcase).map { |name| name + "!" } }
end
puts "100 runs: #{seconds.round(3)} s"

Benchmark.ips do |x|
  x.report("two passes") do
    names.map(&:upcase).map { |name| name + "!" }
  end
  x.report("one pass") do
    names.map { |name| name.upcase << "!" }
  end
  x.compare!
end
```

## output.txt

```text
# One run on one laptop. Yours will differ.
100 runs: 0.012 s
ruby 4.0.10 (2026-11-19 revision a704b7cd95) +PRISM [arm64-darwin27]
Warming up --------------------------------------
          two passes   949.000 i/100ms
            one pass     1.527k i/100ms
Calculating -------------------------------------
          two passes      9.690k (± 1.0%) i/s  (103.20 μs/i) -     49.348k in   5.092684s
            one pass     15.412k (± 1.4%) i/s   (64.88 μs/i) -     77.877k in   5.052962s

Comparison:
  one pass:    15412.1 i/s
two passes:     9690.0 i/s - 1.59x  slower
```

## incident-capacity.log

{{quiz:c4-incident-1}}

# Extra: sampling profilers

- Ask where, many times a second.
- Read the flame graph.

## idea.md

```md
# Extra: sampling profilers
- A **sampling profiler** looks at the stack many times a second. Methods seen often are where the time goes. It costs far less than tracing every object.
- `stackprof` is a gem you wrap around code. `:cpu` mode counts time on the processor; `:wall` counts all elapsed time, waiting included.
- `rbspy` is a separate program that reads the stacks of a running Ruby process from outside, with no change to its code. It may need extra permissions.
- In a report, **total** includes the methods called from a frame; **self** (`SAMPLES` in stackprof) is time in the frame itself.
- A **flame graph** draws the stacks: width is share of samples, not order in time.
```

## sample.rb

```ruby
require "stackprof"

def total(rows) = rows.sum { |row| row.to_s.reverse.to_i }

rows = Array.new(10_000) { |i| i }
# raw: true keeps the stacks a flame graph needs
StackProf.run(mode: :cpu, raw: true, out: "profile.dump") do
  300.times { total(rows) }
end
```

## profile.sh

```bash
bundle exec stackprof profile.dump --text
bundle exec stackprof --d3-flamegraph profile.dump > flame.html

# from outside, on a running process
sudo rbspy record --pid 4321
```

## incident-cache.log

{{quiz:c5-incident-1}}
