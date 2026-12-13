+++
title = "Profiling and benchmarks"
npc = "Master Querubina Lupa"
hello = [
  "Welcome to the Lens Workshop. Here nobody says a thing is slow, or fast, before putting it under the glass, and the glass is only honest when it looks at the same thing the customer gets.",
  "Today you learn which build to measure, how to time a piece of code without letting the compiler delete it, how to find what deserves the timing, how to count what does not vary, and how to read numbers that never agree.",
]
after = "Well seen. Measure the build you ship, keep the work alive, look for the widest bar, count what stays the same, and trust a spread, not a single run."

[techniques.measure-in-release]
name = "Measure the build you ship"
desc = "Take every performance number from `cargo run --release`, never from a dev build, which has no optimizer and runs `debug_assert!` checks that release leaves out."

[techniques.black-box-the-work]
name = "Keep the work alive"
desc = "Pass the benchmark's input and its result through `std::hint::black_box`, so the optimizer can neither precompute the work nor delete it as unused."

[techniques.profile-the-widest-bar]
name = "Fix the widest bar"
desc = "Run a sampling profiler on a release build with line tables, and start where the own-time samples are most, the widest bar with nothing on top, not where you guess."

[techniques.count-allocator-calls]
name = "Count allocator calls"
desc = "Register a `#[global_allocator]` that wraps `System` and bumps a counter, read it before and after the job, and assert a budget: a count is the same on every run, a time is not."

[techniques.compare-medians-not-runs]
name = "Compare spreads, not single runs"
desc = "Run each version many times in the same conditions, compare the medians, and claim a difference only when the min-to-max ranges do not overlap."
+++

# Debug and release builds

- A dev build compiles fast and keeps checks; a release build optimizes.
- `debug_assert!` runs only in dev, so a dev build also does extra work.
- Measure with `--release`, and ship `--release`.

## ideia.md

```md
# Debug and release builds
- `cargo run` uses the `dev` profile: `opt-level = 0`, `debug_assertions` on. `cargo run --release` uses `release`: `opt-level = 3`, those checks off. Unoptimized Rust can run many times slower, because iterators, generics and small functions are zero-cost only after the optimizer inlines them.
- The slowdown is not only the missing optimizer: `debug_assert!` checks exist only while `debug_assertions` is on. In the examples, a slow validity check inside a `debug_assert!` runs after every `push`: 1000 times in dev, never in release.
- So a dev number measures a program nobody ships. Benchmarks, profiles and production use `--release`. A `target/debug/` binary on a server is a classic incident: right answers, only slow.
- To know which build you hold, print `cfg!(debug_assertions)`, as the examples do.
- See it in Lambdaria: the root `Cargo.toml` builds the server with plain `release` and the browser client with `wasm-release`, which inherits `release`.
- See Rust Book ch. 14.
```

## hidden_checks.rs

```rust
use std::sync::atomic::{AtomicUsize, Ordering};

static VALIDATIONS: AtomicUsize = AtomicUsize::new(0);

fn is_sorted_slow(items: &[u32]) -> bool {
    VALIDATIONS.fetch_add(1, Ordering::Relaxed);
    items.windows(2).all(|pair| pair[0] <= pair[1])
}

fn main() {
    let mut items = Vec::new();
    for value in 0..1000 {
        items.push(value);
        debug_assert!(is_sorted_slow(&items), "list lost its order");
    }
    println!("debug build: {}", cfg!(debug_assertions));
    println!("items: {}", items.len());
    println!("validations run: {}", VALIDATIONS.load(Ordering::Relaxed));
}
```

```output
debug build: true
items: 1000
validations run: 1000
```

```notes
3 = "A counter of how many times the slow check ran."
14 = "The whole check, call included, is compiled out of a release build."
```

## hidden_checks_release.rs

```rust
use std::sync::atomic::{AtomicUsize, Ordering};

static VALIDATIONS: AtomicUsize = AtomicUsize::new(0);

fn is_sorted_slow(items: &[u32]) -> bool {
    VALIDATIONS.fetch_add(1, Ordering::Relaxed);
    items.windows(2).all(|pair| pair[0] <= pair[1])
}

fn main() {
    let mut items = Vec::new();
    for value in 0..1000 {
        items.push(value);
        debug_assert!(is_sorted_slow(&items), "list lost its order");
    }
    println!("debug build: {}", cfg!(debug_assertions));
    println!("items: {}", items.len());
    println!("validations run: {}", VALIDATIONS.load(Ordering::Relaxed));
}
```

```output
debug build: false
items: 1000
validations run: 0
```

```notes
14 = "The same line, built with `--release`: it vanishes."
```

## incident-debug-build.log

{{quiz:c1-incident-1}}

# A micro benchmark with `Instant` and `black_box`

- `Instant::now()` and `elapsed()` time a block; keep several samples, not one.
- The optimizer can delete work nobody uses, or compute it ahead of time.
- `black_box` hides the input and the result, and a lesson prints only what never varies.

## ideia.md

```md
# A micro benchmark with `Instant` and `black_box`
- `Instant::now()` takes a point in time, and `start.elapsed()` says how long ago it was: a stopwatch around a block. One reading is noisy, so the first example keeps every sample (chapter 5 uses them). It prints only what is the same on every machine: the number of runs, a checksum and a comparison, never a time.
- In a release build, the optimizer may drop code whose result nobody uses, so the stopwatch times an empty loop and reports a wonderful speed. It can also compute a call with constant arguments at compile time.
- `std::hint::black_box(x)` returns `x` unchanged, but the compiler must treat it as if something unknown looked at the value. Use it around the input, so it is not a known constant, and around the result, so the work counts as used. Lookalikes do not work: `std::convert::identity` is seen through, and `drop` returns nothing. The second example shows `black_box` changes no value: `calls` confirms the function ran.
- The checksum is the sum of what the work produced: if it differs between two versions, they do not do the same work and their times mean nothing together.
- See it in Lambdaria: a comment in the root `Cargo.toml` lists settings that were measured and left out (`strip`, `lto = "fat"`, `opt-level = "s"`), each with its reason.
```

## micro_bench.rs

```rust
use std::hint::black_box;
use std::time::{Duration, Instant};

fn collatz_steps(mut n: u64) -> u64 {
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    steps
}

fn work(limit: u64) -> u64 {
    (1..=limit).map(collatz_steps).sum()
}

fn bench(runs: usize, limit: u64) -> (u64, Vec<Duration>) {
    let mut checksum = 0;
    let mut samples = Vec::new();
    for _ in 0..runs {
        let start = Instant::now();
        checksum += black_box(work(black_box(limit)));
        samples.push(start.elapsed());
    }
    (checksum, samples)
}

fn main() {
    let (checksum, mut samples) = bench(5, 1000);
    samples.sort();
    println!("runs: {}", samples.len());
    println!("checksum: {checksum}");
    println!("fastest <= slowest: {}", samples[0] <= samples[4]);
}
```

```output
runs: 5
checksum: 297710
fastest <= slowest: true
```

```notes
22 = "The input and the result both go through `black_box`."
```

## black_box_effect.rs

```rust
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};

static CALLS: AtomicUsize = AtomicUsize::new(0);

fn sum_to(n: u64) -> u64 {
    CALLS.fetch_add(1, Ordering::Relaxed);
    (1..=n).sum()
}

fn main() {
    let plain = sum_to(100);
    let hidden = black_box(sum_to(black_box(100)));
    println!("plain: {plain}");
    println!("hidden: {hidden}");
    println!("same value: {}", plain == hidden);
    println!("calls: {}", CALLS.load(Ordering::Relaxed));
}
```

```output
plain: 5050
hidden: 5050
same value: true
calls: 2
```

```notes
```

## armadilha.rs

{{quiz:c2-trap-1}}

# Profilers and flame graphs

- A benchmark times the piece you chose; a profiler tells you which piece to choose.
- It samples the call stack many times a second, and a flame graph stacks the samples.
- Look at own time: the widest bar with nothing on top is the first suspect.

## ideia.md

````md
# Profilers and flame graphs
- A sampling profiler pauses the program many times a second and notes the call stack. A function in 50% of the samples was on the stack for about half of the run. Tools: `perf` on Linux, Instruments on macOS and `cargo flamegraph`. The runner does not run them, since their numbers change on every run, so the examples use counts.
- The first example counts steps per phase instead of samples. The nested loop of `score` is 81 of 91 steps: speeding up the parser would barely move the total.
- Tools write samples as folded stacks: one line per distinct stack, frames joined by `;`, then a count. Own time of a frame is the samples whose last frame it was; time with callees counts every sample that has it in the stack. `solve` has 180 with callees but 15 of its own: it mostly calls others. In a flame graph, the suspect is the wide bar with nothing wide on top, here `neighbors`.
- A release build needs names, or the stacks come out as bare addresses:

```toml
[profile.release]
debug = "line-tables-only"
- Profile a realistic workload: with ten records, the hot spot may be elsewhere than with ten million. Fix the widest bar, then measure again (chapter 2).

- Profile a realistic workload: with ten records, the hot spot may be somewhere else than with ten million. Fix the widest bar, then measure again with a benchmark (chapter 2), and stop when no bar stands out.
````

## phase_steps.rs

```rust
fn parse(lines: &[&str], steps: &mut u32) -> Vec<u32> {
    let mut numbers = Vec::new();
    for line in lines {
        for word in line.split(' ') {
            *steps += 1;
            numbers.push(word.parse().unwrap());
        }
    }
    numbers
}

fn score(numbers: &[u32], steps: &mut u32) -> u32 {
    let mut total = 0;
    for a in numbers {
        for b in numbers {
            *steps += 1;
            total += a * b % 7;
        }
    }
    total
}

fn render(total: u32, steps: &mut u32) -> String {
    *steps += 1;
    format!("total={total}")
}

fn main() {
    let lines = ["4 8 15", "16 23 42", "7 9 11"];
    let (mut parse_steps, mut score_steps, mut render_steps) = (0, 0, 0);
    let numbers = parse(&lines, &mut parse_steps);
    let total = score(&numbers, &mut score_steps);
    let text = render(total, &mut render_steps);
    let all = parse_steps + score_steps + render_steps;
    for (name, steps) in [("parse", parse_steps), ("score", score_steps), ("render", render_steps)] {
        let share = steps * 100 / all;
        println!("{name:<7}{steps:>4} steps {share:>3}% {}", "#".repeat((share / 5) as usize));
    }
    println!("{text}");
}
```

```output
parse     9 steps   9% #
score    81 steps  89% #################
render    1 steps   1% 
total=116
```

```notes
```

## folded_stacks.rs

```rust
use std::collections::BTreeMap;

const SAMPLES: &str = "\
main;load;parse 30
main;load;read 10
main;solve;neighbors 120
main;solve;heap 45
main;solve 15
main;render 20";

fn main() {
    let mut own: BTreeMap<&str, u32> = BTreeMap::new();
    let mut total: BTreeMap<&str, u32> = BTreeMap::new();
    let mut all = 0;
    for line in SAMPLES.lines() {
        let (stack, count) = line.rsplit_once(' ').unwrap();
        let count: u32 = count.parse().unwrap();
        all += count;
        let frames: Vec<&str> = stack.split(';').collect();
        *own.entry(frames[frames.len() - 1]).or_default() += count;
        for frame in &frames {
            *total.entry(frame).or_default() += count;
        }
    }
    let mut rows: Vec<(&str, u32)> = own.iter().map(|(frame, count)| (*frame, *count)).collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    for (frame, own_count) in rows.iter().take(3) {
        println!("{frame:<10} own {own_count:>3} ({}%)  with callees {}", own_count * 100 / all, total[frame]);
    }
    println!("solve: own {}, with callees {}", own["solve"], total["solve"]);
}
```

```output
neighbors  own 120 (50%)  with callees 120
heap       own  45 (18%)  with callees 45
parse      own  30 (12%)  with callees 30
solve: own 15, with callees 180
```

```notes
3 = "Folded stacks: frames joined by `;`, then the sample count."
```

# Counting allocations with a global allocator

- A count of allocator calls is the same on every run; a time is not.
- `#[global_allocator]` swaps in an allocator that wraps `System` and counts.
- Read the counter before and after the job, and turn the number into a budget.

## ideia.md

```md
# Counting allocations with a global allocator
- A time moves with the machine, but how many times the code asks the allocator for memory does not. When allocation is the cost, counting beats timing: the number is exact, so a test can assert it.
- A global allocator is a type that implements `GlobalAlloc`, registered with `#[global_allocator]` on a `static`. Ours forwards everything to `System` and adds 1 to an atomic counter in `alloc` and in `realloc`. The trait is `unsafe`, because a faulty allocator breaks every allocation in the program.
- Read the counter before the job and after it: the difference is the number of calls. The first example grows a `Vec` by 100 pushes and gets 6 calls: the first allocation, then five reallocations as the buffer grows (4, 8, 16, 32, 64, 128 items). With `Vec::with_capacity(100)`, it is 1.
- The second example builds 50 labels. `format!` creates a new `String` each time: 50 calls. Reusing one `String` with `clear` and `write!` costs 0 new calls. The last line turns that into a budget; in a test, the same comparison fails the build when someone adds an allocation to the loop.
- Care: the counter is global, so allocations from other threads count. Measure single-threaded work and take the readings around the job, not around a `println!`, which may allocate.
- See Rust Book ch. 20.
```

## alloc_count.rs

```rust
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Counting;

static EVENTS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        EVENTS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        EVENTS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn count<R>(job: impl FnOnce() -> R) -> (R, usize) {
    let before = EVENTS.load(Ordering::Relaxed);
    let result = job();
    (result, EVENTS.load(Ordering::Relaxed) - before)
}

fn main() {
    let (grown, grown_events) = count(|| {
        let mut list = Vec::new();
        for n in 0..100u32 {
            list.push(n);
        }
        list.len()
    });
    let (sized, sized_events) = count(|| {
        let mut list = Vec::with_capacity(100);
        for n in 0..100u32 {
            list.push(n);
        }
        list.len()
    });
    println!("grown: {grown} items, allocator calls: {grown_events}");
    println!("sized: {sized} items, allocator calls: {sized_events}");
}
```

```output
grown: 100 items, allocator calls: 6
sized: 100 items, allocator calls: 1
```

```notes
8 = "The trait is unsafe to implement: a wrong allocator breaks the whole program."
22 = "From here on, every allocation of the program goes through `Counting`."
25 = "Read the counter before and after the job: the difference is the answer."
```

## alloc_budget.rs

```rust
use std::alloc::{GlobalAlloc, Layout, System};
use std::fmt::Write;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Counting;

static EVENTS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        EVENTS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        EVENTS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn label_new(id: u32) -> usize {
    let label = format!("slot-{id}");
    label.len()
}

fn label_reuse(id: u32, buffer: &mut String) -> usize {
    buffer.clear();
    write!(buffer, "slot-{id}").unwrap();
    buffer.len()
}

fn main() {
    let before = EVENTS.load(Ordering::Relaxed);
    let mut bytes = 0;
    for id in 0..50 {
        bytes += label_new(id);
    }
    let fresh = EVENTS.load(Ordering::Relaxed) - before;

    let mut buffer = String::with_capacity(16);
    let before = EVENTS.load(Ordering::Relaxed);
    let mut same = 0;
    for id in 0..50 {
        same += label_reuse(id, &mut buffer);
    }
    let reused = EVENTS.load(Ordering::Relaxed) - before;

    println!("bytes: {bytes} and {same}");
    println!("fresh String each time: {fresh} allocator calls");
    println!("one reused String: {reused} allocator calls");
    println!("within budget of 1: {}", reused <= 1);
}
```

```output
bytes: 340 and 340
fresh String each time: 50 allocator calls
one reused String: 0 allocator calls
within budget of 1: true
```

```notes
27 = "A new `String` on every call."
32 = "The same buffer is emptied and reused."
54 = "50 labels, 50 allocator calls."
```

# Extra: noise and statistics in benchmarks

- Two runs of the same code never agree: noise only adds time.
- A spike drags the mean but not the median, and the minimum is the best case.
- Two versions are different only when their ranges do not overlap.

## ideia.md

```md
# Extra: noise and statistics in benchmarks
- Run the same code twice and the times differ: other processes, the CPU changing speed, cold caches, the scheduler. This noise almost always adds time and almost never removes it. So the fastest run is the closest to the real cost, the median is the typical run, and a few slow spikes are the tail.
- The mean is the fragile number. In the first example, the readings (made up, in arbitrary units, not measurements) are the same except for one spike. The min and the median do not move, and the mean jumps from 100 to 154. Report the median, and the spread next to it.
- The second example fakes a noisy benchmark with a fixed seed, so it prints the same on every machine. The `new` version really costs 3 more than `old`. With 11 runs each, the medians say so (104 against 107), but the ranges overlap: `new` has a spike too. And the first run of each says `new` is faster, because `old` caught a spike. One run each proves nothing.
- A routine that works: build with `--release`; throw away the first runs, which warm caches; take an odd number of runs, such as 11 or more; keep the machine as quiet as you can; change one thing between the two versions; report the median and the min-to-max range. If the ranges overlap, run more, or say you saw no difference.
- Count what has no noise. The number of allocations (chapter 4) or a size in bytes comes out identical every time, so one measurement is enough. A frame rate needs many.
- See it in Lambdaria: the comments of the root `Cargo.toml` give a size as one exact number ("about 32 KB less gzip"), and a frame rate as a repeated test: `opt-level = "z"` was measured with 20 walking guests, at 360 x 800 @3 and 4x CPU, and the frame rate did not change.
```

## median_vs_mean.rs

```rust
fn median(values: &[u32]) -> u32 {
    let mut sorted = values.to_vec();
    sorted.sort();
    sorted[sorted.len() / 2]
}

fn mean(values: &[u32]) -> u32 {
    values.iter().sum::<u32>() / values.len() as u32
}

fn main() {
    // Made-up readings in arbitrary units, not measurements.
    let calm = [100, 102, 99, 101, 100, 103, 98];
    let spiked = [100, 102, 99, 480, 100, 103, 98];
    for (name, readings) in [("calm", calm), ("spiked", spiked)] {
        let low = readings.iter().min().unwrap();
        let high = readings.iter().max().unwrap();
        println!("{name}: min {low}, median {}, mean {}, max {high}", median(&readings), mean(&readings));
    }
}
```

```output
calm: min 98, median 100, mean 100, max 103
spiked: min 98, median 100, mean 154, max 480
```

```notes
1 = "The middle value of the sorted readings."
7 = "The sum divided by the count."
12 = "Invented readings, not measurements."
14 = "The same readings, except one spike of 480."
```

## noisy_runs.rs

```rust
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    // A fake benchmark: a base cost plus a little noise, and a rare spike.
    fn run(&mut self, base: u32) -> u32 {
        let roll = self.next();
        let spike = if roll % 10 == 0 { 40 } else { 0 };
        base + roll % 6 + spike
    }
}

fn summary(runs: &mut [u32]) -> (u32, u32, u32) {
    runs.sort();
    (runs[0], runs[runs.len() / 2], runs[runs.len() - 1])
}

fn main() {
    let mut noise = Noise(12345);
    let mut old: Vec<u32> = (0..11).map(|_| noise.run(100)).collect();
    let mut new: Vec<u32> = (0..11).map(|_| noise.run(103)).collect();
    let (old_first, new_first) = (old[0], new[0]);
    let (old_min, old_median, old_max) = summary(&mut old);
    let (new_min, new_median, new_max) = summary(&mut new);
    println!("old: min {old_min}, median {old_median}, max {old_max}");
    println!("new: min {new_min}, median {new_median}, max {new_max}");
    println!("ranges overlap: {}", new_min <= old_max && old_min <= new_max);
    println!("first run of each: old {old_first}, new {new_first}");
}
```

```output
old: min 100, median 104, max 142
new: min 104, median 107, max 143
ranges overlap: true
first run of each: old 142, new 104
```

```notes
1 = "A tiny pseudo-random generator, with a fixed seed."
12 = "A base cost, small noise and a rare spike."
19 = "Sort, then take the min, the median and the max."
25 = "Same seed, same numbers, on every machine."
33 = "Overlapping ranges: no proven difference."
34 = "A single run each points the wrong way."
```
