+++
title = "Zero-cost abstractions and memory layout"
npc = "Master Ambrósio Arrimo"
hello = [
  "Welcome to the Stowage Wharf. Nothing goes aboard here by guesswork: I measure every crate, count every gap between two barrels, and my tally book remembers each voyage that sailed half empty because somebody packed air.",
  "Today you learn what a generic really costs, how big your types are and why, where Rust hides a flag for free, and how to stop a `Vec` from moving house again and again.",
]
after = "Well stowed. You know what each type weighs and what each call costs, and no buffer of yours will be asked to move twice."

[techniques.static-dispatch-on-the-hot-path]
name = "Use generics on the hot path"
desc = "A generic `T: Trait` is compiled once per type, so each call is direct and can be inlined. On a hot path whose type is known where you write it, prefer it. Keep `dyn Trait` for a collection that must mix types, where a call through the vtable is the price."

[techniques.box-the-rare-large-variant]
name = "Box the rare large variant"
desc = "Every value of an enum takes the size of its largest variant. When one variant is big and rare, put its data in a `Box`: the enum shrinks to a pointer-sized payload, and the big data exists only when that variant does."

[techniques.order-repr-c-fields-by-size]
name = "Order `repr(C)` fields from largest to smallest"
desc = "`#[repr(C)]` keeps the fields in the order written, so a small field before a big one costs padding. Order them from largest alignment to smallest, or leave the default layout, which the compiler reorders for you, unless C needs the order."

[techniques.lean-on-niches]
name = "Lean on niches, not flags"
desc = "A reference, a `Box` or a `NonZero` integer has a value it never holds, so `Option` of it needs no extra byte. To say \"nothing here\", use `Option<&T>`, `Option<Box<T>>` or `Option<NonZeroU32>` instead of a sentinel like 0 or a separate `bool` field."

[techniques.reserve-capacity-up-front]
name = "Reserve the capacity up front"
desc = "When you know or can estimate how many items a `Vec` will hold, create it with `Vec::with_capacity(n)`. It takes one block at once, where growing by `push` allocates, copies and frees again at every doubling."

[techniques.reuse-buffers-with-clear]
name = "Reuse buffers with `clear`"
desc = "A buffer that is filled again in every round of a loop should be created once, outside it. `clear()` drops the elements and keeps the block, so the next round pushes without asking the allocator, instead of building a new `Vec` each time."

[techniques.keep-the-generic-shell-thin]
name = "Keep the generic shell thin"
desc = "A generic function is built again for every type, so a long body costs build time and binary size once per type. Convert at the edge (`as_ref()`, `into()`) and hand the real work to a plain function that is compiled once."
+++

# Generics and `dyn`: who pays for the call

- A generic function is compiled once for each type it is used with: that is monomorphization.
- A call to a copy is direct and can be inlined; a call through `dyn` goes through a table of methods.
- Use a generic when the type is known where you write the code, and `dyn` when one collection must mix types.

## ideia.md

```md
# Generics and `dyn`: who pays for the call
- A generic function is compiled once for each concrete type it is used with. That is monomorphization: the compiler writes a copy for `Sack` and another for `Barrel`.
- A call to a copy is direct, so the optimizer may inline it. The abstraction costs nothing at run time, only code size: more types, more copies.
- A `dyn Load` hides the type. A reference to it is a fat pointer: the address of the value and the address of a table of methods, the vtable. Each call reads the table, so it cannot be inlined.
- Use a generic when the type is known where you write the code, above all in a hot path. Use `dyn` when one collection must hold different types. Sizes here are for a 64-bit machine.
- See it in Lambdaria: `search` in `crates/shared/src/path.rs` takes its estimate as `impl Fn(TilePos) -> Option<usize>`. `find_path` and `crates/shared/src/walk.rs` pass different closures, so two copies of `search` exist.
- See the Rust Book, ch. 10 (generics) and ch. 18 (trait objects).
```

## static_or_dyn.rs

```rust
use std::mem::size_of;

trait Load {
    fn weight(&self) -> u32;
}

struct Sack(u32);
struct Barrel(u32);

impl Load for Sack {
    fn weight(&self) -> u32 {
        self.0
    }
}

impl Load for Barrel {
    fn weight(&self) -> u32 {
        self.0 * 2
    }
}

fn total_generic<T: Load>(items: &[T]) -> u32 {
    items.iter().map(|item| item.weight()).sum()
}

fn total_dyn(items: &[Box<dyn Load>]) -> u32 {
    items.iter().map(|item| item.weight()).sum()
}

fn main() {
    let sacks = [Sack(10), Sack(20), Sack(5)];
    let barrels = [Barrel(7), Barrel(8)];
    println!("sacks: {}", total_generic(&sacks));
    println!("barrels: {}", total_generic(&barrels));

    let mixed: Vec<Box<dyn Load>> = vec![Box::new(Sack(10)), Box::new(Barrel(7))];
    println!("mixed: {}", total_dyn(&mixed));

    println!("&Sack is {} bytes", size_of::<&Sack>());
    println!("&dyn Load is {} bytes", size_of::<&dyn Load>());
}
```

```output
sacks: 35
barrels: 30
mixed: 24
&Sack is 8 bytes
&dyn Load is 16 bytes
```

```notes
22 = "One copy for `Sack`, another for `Barrel`: each call is direct."
26 = "One copy for any `Load`: each call goes through the vtable."
36 = "Only `dyn` lets one list hold both types."
40 = "A fat pointer: address plus vtable, 16 bytes."
```

## one_copy_per_type.rs

```rust
use std::any::type_name;
use std::mem::size_of;

fn describe<T>(_value: &T) {
    println!("{}: {} bytes", type_name::<T>(), size_of::<T>());
}

fn main() {
    describe(&7u8);
    describe(&7u64);
    describe(&(1u8, 2u32));
    describe(&"anchor");
}
```

```output
u8: 1 bytes
u64: 8 bytes
(u8, u32): 8 bytes
&str: 16 bytes
```

```notes
4 = "`T` is filled in once per type used."
12 = "The fourth call makes the fourth copy."
```

## incident-mixer.log

{{quiz:c1-incident-1}}

# Size, alignment and padding

- `size_of` gives the bytes of a type and `align_of` the multiple its address must have.
- Padding fills the gaps between fields; `repr(C)` fixes the order, the default layout reorders to waste less.
- An enum takes the size of its largest variant, so one big variant makes every value big.

## ideia.md

```md
# Size, alignment and padding
- `size_of::<T>()` is the number of bytes a `T` takes, and `align_of::<T>()` its alignment: the address of a `T` must be a multiple of it.
- A size is a multiple of the alignment, so array elements stay aligned. The gaps between fields are padding, bytes that carry nothing: `Mixed` holds 5 bytes of data and takes 8.
- The default layout lets Rust reorder fields to waste less. `#[repr(C)]` keeps the order written, as C does, which FFI needs and can cost padding: put the largest fields first. `offset_of!` shows where each field sits.
- An enum is as big as its largest variant plus a tag, and every value pays that, even a `Tick`. Put the data of a rare big variant in a `Box` and the enum shrinks to a pointer.
- See it in Lambdaria: `Cost` in `crates/shared/src/path.rs` has three `usize` fields: no padding, 24 bytes.
- See the Rust Book, ch. 20.3 (advanced types, including types of unknown size).
```

## sizes.rs

```rust
use std::mem::{align_of, size_of};

#[allow(dead_code)]
struct Point {
    x: u16,
    y: u16,
}

#[allow(dead_code)]
struct Mixed {
    flag: u8,
    count: u32,
}

fn show<T>(name: &str) {
    println!("{name}: size {}, align {}", size_of::<T>(), align_of::<T>());
}

fn main() {
    show::<u8>("u8");
    show::<u32>("u32");
    show::<u64>("u64");
    show::<Point>("Point");
    show::<Mixed>("Mixed");
    show::<[u16; 5]>("[u16; 5]");
}
```

```output
u8: size 1, align 1
u32: size 4, align 4
u64: size 8, align 8
Point: size 4, align 2
Mixed: size 8, align 4
[u16; 5]: size 10, align 2
```

```notes
23 = "Two `u16`: size 4, alignment 2."
24 = "5 bytes of data, but alignment 4 makes the size 8."
```

## field_order.rs

```rust
use std::mem::{offset_of, size_of};

#[allow(dead_code)]
struct Free {
    a: u8,
    b: u32,
    c: u8,
    d: u16,
}

#[allow(dead_code)]
#[repr(C)]
struct Fixed {
    a: u8,
    b: u32,
    c: u8,
    d: u16,
}

fn main() {
    println!("fields add up to {} bytes", 1 + 4 + 1 + 2);
    println!("Free: {} bytes", size_of::<Free>());
    println!("Fixed: {} bytes", size_of::<Fixed>());
    println!("Fixed offsets: a={} b={} c={} d={}",
        offset_of!(Fixed, a),
        offset_of!(Fixed, b),
        offset_of!(Fixed, c),
        offset_of!(Fixed, d));
}
```

```output
fields add up to 8 bytes
Free: 8 bytes
Fixed: 12 bytes
Fixed offsets: a=0 b=4 c=8 d=10
```

```notes
12 = "`repr(C)` keeps the order written."
22 = "Reordered by the compiler: no padding."
23 = "1 + 3 padding + 4 + 1 + 1 padding + 2 = 12."
```

## enum_size.rs

```rust
use std::mem::size_of;

#[allow(dead_code)]
enum Event {
    Tick,
    Key(char),
    Resize { width: u32, height: u32 },
    Paste([u64; 6]),
}

#[allow(dead_code)]
enum LeanEvent {
    Tick,
    Key(char),
    Resize { width: u32, height: u32 },
    Paste(Box<[u64; 6]>),
}

fn main() {
    println!("Event: {} bytes", size_of::<Event>());
    println!("LeanEvent: {} bytes", size_of::<LeanEvent>());
    println!("100 events: {} bytes", size_of::<[Event; 100]>());
    println!("100 lean events: {} bytes", size_of::<[LeanEvent; 100]>());
}
```

```output
Event: 56 bytes
LeanEvent: 16 bytes
100 events: 5600 bytes
100 lean events: 1600 bytes
```

```notes
8 = "The largest variant sets the size: 48 + tag, rounded to 56."
16 = "A `Box` is one pointer: the enum shrinks to 16."
22 = "A hundred events pay it a hundred times."
```

## trap.rs

{{quiz:c2-trap-1}}

# Niches: the free flag

- A niche is a bit pattern a type never holds, such as a null reference or a `bool` of 2.
- `Option` stores its `None` in a niche when there is one, so `Option<&T>` and `Option<Box<T>>` cost no extra byte.
- A type with no spare value, like `u32`, makes `Option` add a tag, padded to the alignment.

## ideia.md

```md
# Niches: the free flag
- Some bit patterns are never a valid value of a type: a reference or a `Box` is never null, a `bool` is only 0 or 1, a `NonZeroU32` is never 0. Each spare pattern is a niche.
- `Option<T>` needs a place to write "nothing". When `T` has a niche, `None` goes there: the null address in `Option<&T>` and `Option<Box<T>>`, so the option costs no byte.
- A type with no spare value, like `u32`, makes `Option` add a tag, rounded up by the alignment: `Option<u32>` is 8 bytes, `Option<NonZeroU32>` is 4.
- Niches nest: `Option<Option<bool>>` fits in a byte. The language promises the null-address case for references, `Box` and the `NonZero` types; for `bool` it works today, without a promise.
- To say "nothing here", prefer these types to a sentinel like 0 or a separate `bool`.
- See it in Lambdaria: `State` in `crates/shared/src/path.rs` holds `heading: Option<Dir>`. `Dir` has eight variants in one byte, so `None` takes a spare value.
```

## niches.rs

```rust
use std::mem::size_of;
use std::num::NonZeroU32;

fn main() {
    println!("&u32: {}", size_of::<&u32>());
    println!("Option<&u32>: {}", size_of::<Option<&u32>>());
    println!("Box<u32>: {}", size_of::<Box<u32>>());
    println!("Option<Box<u32>>: {}", size_of::<Option<Box<u32>>>());
    println!("u32: {}", size_of::<u32>());
    println!("Option<u32>: {}", size_of::<Option<u32>>());
    println!("NonZeroU32: {}", size_of::<NonZeroU32>());
    println!("Option<NonZeroU32>: {}", size_of::<Option<NonZeroU32>>());
    println!("bool: {}", size_of::<bool>());
    println!("Option<bool>: {}", size_of::<Option<bool>>());
    println!("Option<Option<bool>>: {}", size_of::<Option<Option<bool>>>());
}
```

```output
&u32: 8
Option<&u32>: 8
Box<u32>: 8
Option<Box<u32>>: 8
u32: 4
Option<u32>: 8
NonZeroU32: 4
Option<NonZeroU32>: 4
bool: 1
Option<bool>: 1
Option<Option<bool>>: 1
```

```notes
6 = "`None` is the null address: no extra byte."
10 = "No spare value: a tag is added, padded to 8."
12 = "Never 0, so `None` uses 0: 4 bytes."
15 = "`bool` has 254 spare patterns: two levels fit."
```

## heading_state.rs

```rust
use std::mem::size_of;

#[allow(dead_code)]
enum Dir {
    Up,
    Left,
    Right,
    Down,
    UpLeft,
    UpRight,
    DownLeft,
    DownRight,
}

#[allow(dead_code)]
struct Tile {
    x: u16,
    y: u16,
}

#[allow(dead_code)]
struct State {
    at: Tile,
    heading: Option<Dir>,
}

#[allow(dead_code)]
struct Cost {
    length: usize,
    turns: usize,
    early_straight: usize,
}

fn main() {
    println!("Dir: {}", size_of::<Dir>());
    println!("Option<Dir>: {}", size_of::<Option<Dir>>());
    println!("State: {}", size_of::<State>());
    println!("Option<State>: {}", size_of::<Option<State>>());
    println!("Cost: {}", size_of::<Cost>());
    println!("Option<Cost>: {}", size_of::<Option<Cost>>());
}
```

```output
Dir: 1
Option<Dir>: 1
State: 6
Option<State>: 6
Cost: 24
Option<Cost>: 32
```

```notes
24 = "Eight variants in one byte: `None` takes a spare value."
40 = "Plain integers have no spare value: a whole word is added."
```

# Allocations: `Vec` growth and `with_capacity`

- A `Vec` keeps its items in one heap block; `capacity()` says how many fit.
- A full `push` allocates a bigger block, copies everything and frees the old one.
- `with_capacity` takes the block at once, and `clear` keeps it.

## ideia.md

```md
# Allocations: `Vec` growth and `with_capacity`
- A `Vec` is a pointer, a length and a capacity. The items live in one heap block, and `capacity()` is how many fit before it is full.
- When `push` finds the block full, the `Vec` asks for a bigger one, copies every item and frees the old block: a reallocation. Growth is geometric, so pushing is cheap on average, but each step is an allocation plus a copy. The steps (here 4, 8, 16, 32) are not a promise.
- If you know how many items will come, say it: `Vec::with_capacity(n)` takes one block with room for at least `n`, and nothing grows. `collect` does the same when the iterator reports its length.
- A buffer filled in every round of a loop can be reused. `clear()` drops the items but keeps the block; `shrink_to_fit` gives it back.
- See it in Lambdaria: in `search`, `crates/shared/src/path.rs`, `cost` and `came_from` are created with `vec![None; states]`: one block each, sized once and never grown during the search.
```

## vec_growth.rs

```rust
fn main() {
    let mut list: Vec<u32> = Vec::new();
    println!("start: len {}, capacity {}", list.len(), list.capacity());
    let mut seen = list.capacity();
    for n in 1..=20 {
        list.push(n);
        if list.capacity() != seen {
            seen = list.capacity();
            println!("len {:2}: capacity is now {}", list.len(), seen);
        }
    }
}
```

```output
start: len 0, capacity 0
len  1: capacity is now 4
len  5: capacity is now 8
len  9: capacity is now 16
len 17: capacity is now 32
```

```notes
9 = "Only pushes that changed the capacity print: a doubling each time."
```

## with_capacity.rs

```rust
fn fill(mut list: Vec<u32>, count: u32) -> (usize, usize) {
    let mut seen = list.capacity();
    let mut growths = 0;
    for n in 0..count {
        list.push(n);
        if list.capacity() != seen {
            seen = list.capacity();
            growths += 1;
        }
    }
    (growths, list.capacity())
}

fn main() {
    let (growths, capacity) = fill(Vec::new(), 100);
    println!("Vec::new(): {growths} growths, capacity {capacity}");

    let (growths, capacity) = fill(Vec::with_capacity(100), 100);
    println!("with_capacity(100): {growths} growths, capacity {capacity}");

    let collected: Vec<u32> = (0..100).collect();
    println!("collect: capacity {}", collected.capacity());
}
```

```output
Vec::new(): 6 growths, capacity 128
with_capacity(100): 0 growths, capacity 100
collect: capacity 100
```

```notes
18 = "One block for 100 items, taken at once."
```

## reuse_buffer.rs

```rust
fn main() {
    let mut buffer: Vec<u32> = Vec::with_capacity(8);
    let first = buffer.as_ptr();

    for round in 1..=3 {
        for n in 0..8 {
            buffer.push(n * round);
        }
        println!("round {round}: len {}, capacity {}", buffer.len(), buffer.capacity());
        buffer.clear();
        println!("cleared: len {}, capacity {}", buffer.len(), buffer.capacity());
    }
    println!("same block all along: {}", buffer.as_ptr() == first);

    buffer.shrink_to_fit();
    println!("after shrink_to_fit: capacity {}", buffer.capacity());
}
```

```output
round 1: len 8, capacity 8
cleared: len 0, capacity 8
round 2: len 8, capacity 8
cleared: len 0, capacity 8
round 3: len 8, capacity 8
cleared: len 0, capacity 8
same block all along: true
after shrink_to_fit: capacity 0
```

```notes
10 = "`clear` empties the `Vec` but keeps its block."
13 = "Same block in all three rounds (the address is never printed)."
15 = "Empty, so the whole block goes back."
```

## incident-realloc.log

{{quiz:c4-incident-1}}

# Extra: inlining and the cost of generics at compile time

- Inlining pastes a function body into its caller, so the optimizer can see across the call.
- The `inline` attributes are hints: they never change what the program prints.
- Every copy of a generic costs build time and binary size, so keep the generic shell thin.

## ideia.md

```md
# Extra: inlining and the cost of generics at compile time
- Inlining is the compiler pasting the body of a function into the place that calls it. It removes the call and, above all, lets the optimizer see across the boundary, so a tiny function can melt away. The compiler decides alone in most cases, and it is usually right.
- The attributes are hints. `#[inline]` offers a function, `#[inline(always)]` insists, `#[inline(never)]` forbids. They never change what the program prints, as the first example shows: the same total under every hint.
- `#[inline]` matters mostly for a small, non-generic function of a library, called from another crate: without it the caller's compiler cannot see the body. A generic function is always visible to its callers, since they build the copy. Do not scatter `inline(always)` without measuring: forcing a large function in everywhere grows the code and can make it slower.
- Generics also cost at build time. Each copy is code the compiler must translate and optimize, so a long generic body used with many types slows the build and grows the binary.
- The fix is a thin shell. The generic function only converts at the edge, here `as_ref()`, and calls a plain function that holds the real work, compiled once. The second example prints one line per copy of the shell, and the inner function is still a single one.
- To see where the build time goes, `cargo build --timings` writes an HTML report of every crate's compile time.
- See it in Lambdaria: `search` in `crates/shared/src/path.rs` is long and generic, with two callers, so two copies of a large function exist. That is a price paid on purpose, for speed in the hot search.
```

## inline_hints.rs

```rust
#[inline(always)]
fn square(n: u32) -> u32 {
    n * n
}

#[inline(never)]
fn cube(n: u32) -> u32 {
    n * n * n
}

#[inline]
fn half(n: u32) -> u32 {
    n / 2
}

fn main() {
    let mut total = 0;
    for n in 1..=10 {
        total += square(n) + cube(n) + half(n);
    }
    println!("total: {total}");
}
```

```output
total: 3435
```

```notes
1 = "Insists that `square` be pasted into its callers."
6 = "`cube` always stays a real call."
11 = "`half` is only offered; the compiler chooses."
21 = "The same total under every hint: inlining changes speed, never the result."
```

## thin_shell.rs

```rust
use std::any::type_name;

fn shout_inner(text: &str) -> String {
    format!("{}!", text.trim().to_uppercase())
}

fn shout<T: AsRef<str>>(text: T) -> String {
    println!("shell for {}", type_name::<T>());
    shout_inner(text.as_ref())
}

fn main() {
    println!("{}", shout("ahoy"));
    println!("{}", shout(String::from(" land ho ")));
    println!("{}", shout(Box::<str>::from("anchors aweigh")));
}
```

```output
shell for &str
AHOY!
shell for alloc::string::String
LAND HO!
shell for alloc::boxed::Box<str>
ANCHORS AWEIGH!
```

```notes
3 = "The real work, not generic: compiled once."
7 = "The shell: one tiny copy for each `T`."
9 = "Convert to `&str` at the edge and call the plain function."
8 = "One line per copy: three types, three shells."
```

## incident-size.log

{{quiz:c5-incident-1}}
