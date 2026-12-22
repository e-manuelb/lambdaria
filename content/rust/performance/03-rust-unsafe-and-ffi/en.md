+++
title = "Unsafe and FFI"
npc = "Master Zacarias Alçapão"
hello = [
  "Welcome to the Trapdoor Cellar. The floor above is solid and the compiler guards every board of it. Down here some planks are loose, and the only rule is that you know exactly which ones, and why they hold.",
  "Today you learn what `unsafe` really lets you do, how to write down the promise behind each block, why undefined behavior cannot be tested by running, how to call C without letting it near the rest of the code, and when a crate should simply refuse the whole cellar.",
]
after = "Well descended. Small blocks, written promises, a wall around the C calls, and a lock on every door that needs none."

[techniques.small-unsafe-block]
name = "Keep the unsafe block small"
desc = "Wrap in `unsafe` only the one operation the compiler cannot check, and do the checks and the rest of the work outside the block, so a reader can audit it at a glance."

[techniques.safety-comment-with-invariant]
name = "State the invariant"
desc = "Put a `// SAFETY:` comment on every `unsafe` block that says which fact makes it sound, and a `# Safety` section on every `unsafe fn` that says what the caller must guarantee."

[techniques.test-unsafe-under-miri]
name = "Test unsafe code under Miri"
desc = "Run the tests of code that uses `unsafe` under Miri, because a normal run that passes proves nothing about undefined behavior, and add `debug_assert!` to check the contract in debug builds."

[techniques.safe-wrapper-over-ffi]
name = "Wrap the C call in a safe function"
desc = "Declare an `extern \"C\"` function once, and expose only a safe Rust function that builds valid arguments (such as a `CString`) and checks every precondition before the call."

[techniques.forbid-unsafe-by-default]
name = "Forbid unsafe where it is not needed"
desc = "Put `#![forbid(unsafe_code)]` in a crate that needs no `unsafe`, so that any later block is a compile error and not a surprise in review."
+++

# What `unsafe` allows

- `unsafe` unlocks five extra operations, and nothing else.
- Inside the block, the compiler still checks types, ownership and borrows.
- A small block is a small place to audit.

## ideia.md

```md
# What `unsafe` allows
- Safe Rust cannot cause undefined behavior. `unsafe` is the door for what the compiler cannot prove, and it changes one thing only: five operations become allowed. Dereference a raw pointer. Call an `unsafe` function. Read or write a `static mut`. Implement an `unsafe` trait. Read a field of a `union`. The first example does the first two.
- `unsafe` does not turn the checker off. Types, moves and borrows are checked as before. It means: "I checked what you cannot, and I answer for it".
- Outside the block, the same operations are errors, as the second example shows with `E0133`. Getting a raw pointer (`&n as *const u32`) is safe. Only using it is not.
- Keep the block as small as one operation. The third example checks the slice outside, then wraps a single read, so a reviewer has little to read.
- A safe function that contains `unsafe` promises its callers that no input from safe code can cause undefined behavior. If one can, the function is wrong.
- See it in Lambdaria: `git grep unsafe crates` prints nothing. No crate of the game has one `unsafe` block.
- See Rust Book ch. 20.1.
```

## five_powers.rs

```rust
fn main() {
    let mut count = 10u32;
    let ptr = &mut count as *mut u32;
    // SAFETY: `ptr` comes from a live `&mut`, and `count` is not used meanwhile.
    unsafe {
        *ptr += 5;
    }
    println!("count = {count}");

    let items = [3, 6, 9];
    // SAFETY: index 2 is below the length 3.
    let last = unsafe { *items.get_unchecked(2) };
    println!("last = {last}");
}
```

```output
count = 15
last = 9
```

```notes
3 = "Making a raw pointer is safe."
6 = "Dereferencing it is one of the five operations."
12 = "`get_unchecked` is an `unsafe fn`: calling it is another."
```

## outside_unsafe.rs

```rust
fn main() {
    let n = 7u32;
    let ptr = &n as *const u32;
    let copy = *ptr;
    println!("{copy}");
}
```

```output
error[E0133]: dereference of raw pointer is unsafe and requires unsafe block
 --> outside_unsafe.rs:4:16
  |
4 |     let copy = *ptr;
  |                ^^^^ dereference of raw pointer
  |
  = note: raw pointers may be null, dangling or unaligned; they can violate aliasing rules and cause data races: all of these are undefined behavior

For more information about this error, try `rustc --explain E0133`.
error: could not compile `outside_unsafe` (bin "outside_unsafe") due to 1 previous error
```

```notes
4 = "The same dereference, with no `unsafe`, does not compile."
```

## small_block.rs

```rust
fn middle(items: &[i32]) -> Option<i32> {
    if items.is_empty() {
        return None;
    }
    let mid = items.len() / 2;
    // SAFETY: the slice is not empty, so `mid` is below its length.
    let value = unsafe { *items.get_unchecked(mid) };
    Some(value)
}

fn main() {
    println!("{:?}", middle(&[4, 8, 15, 16, 23]));
    println!("{:?}", middle(&[]));
}
```

```output
Some(15)
None
```

```notes
2 = "The check lives outside the block."
7 = "The block holds one read, and nothing else."
```

# Raw pointers, invariants and `SAFETY` comments

- A raw pointer has no lifetime and no guarantee. Its user supplies them.
- Every `unsafe` block states the fact that makes it sound.
- An `unsafe fn` documents what its caller must guarantee.

## ideia.md

```md
# Raw pointers, invariants and `SAFETY` comments
- A reference is checked by the compiler. A raw pointer, `*const T` or `*mut T`, promises nothing: it can be null, dangling, misaligned or one past the end. Making one is safe; reading or writing through it needs `unsafe`.
- `as_ptr` gives the start of a slice, `add(n)` moves by `n` elements (not bytes), `is_null` tests for null. The first example sums a slice with a cursor that walks from `start` to `end`.
- `end` is one past the last element: computing it is allowed, reading it is not. The loop is `cursor != end`, never `cursor <= end`.
- Each use rests on an invariant, such as "this index is below the length". Write it above the block as `// SAFETY: ...`. "This is fine" is not an invariant; "`index < len` was checked above" is.
- An `unsafe fn` passes its contract to the caller. Doc comments use conventional headings, such as `# Errors` and `# Examples`; the contract goes under `# Safety`, as in the second example, and the caller then writes its own `SAFETY` comment.
- Clippy's `clippy::undocumented_unsafe_blocks` warns on a block without a comment. The second example turns it on, and one block has none.
- See Rust Book ch. 20.1.
```

## raw_pointers.rs

```rust
fn sum_with_pointers(data: &[u32]) -> u32 {
    let start = data.as_ptr();
    // SAFETY: one past the end may be computed, but never read.
    let end = unsafe { start.add(data.len()) };
    let mut total = 0;
    let mut cursor = start;
    while cursor != end {
        // SAFETY: `cursor` is in `start..end`, inside the live slice.
        total += unsafe { *cursor };
        // SAFETY: the result is at most `end`, one past the last element.
        cursor = unsafe { cursor.add(1) };
    }
    total
}

fn main() {
    let data = [5, 10, 20, 40];
    println!("sum = {}", sum_with_pointers(&data));
    println!("empty = {}", sum_with_pointers(&[]));
    let nothing: *const u32 = std::ptr::null();
    println!("null? {}", nothing.is_null());
}
```

```output
sum = 75
empty = 0
null? true
```

```notes
7 = "The loop stops at `end` and never reads it."
9 = "The read is sound because of the loop condition."
20 = "A null pointer is a normal value. Using it is the problem."
```

## safety_contract.rs

```rust
#![warn(clippy::undocumented_unsafe_blocks)]

/// Reads the byte at `index` without a bounds check.
///
/// # Safety
///
/// `index` must be less than `bytes.len()`.
unsafe fn byte_at(bytes: &[u8], index: usize) -> u8 {
    // SAFETY: the caller promises `index < bytes.len()`.
    unsafe { *bytes.get_unchecked(index) }
}

fn main() {
    let bytes = b"lambda";
    let first = unsafe { byte_at(bytes, 0) };
    // SAFETY: 5 is below the length 6.
    let last = unsafe { byte_at(bytes, 5) };
    println!("{first} {last}");
}
```

```output
warning: unsafe block missing a safety comment
  --> safety_contract.rs:15:17
   |
15 |     let first = unsafe { byte_at(bytes, 0) };
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = help: consider adding a safety comment on the preceding line
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#undocumented_unsafe_blocks
note: the lint level is defined here
  --> safety_contract.rs:1:9
   |
 1 | #![warn(clippy::undocumented_unsafe_blocks)]
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

warning: `safety_contract` (bin "safety_contract") generated 1 warning
```

```notes
5 = "A `# Safety` section is the contract of an `unsafe fn`."
15 = "No comment on this block: Clippy warns."
```

## armadilha.rs

{{quiz:c2-trap-1}}

# Undefined behavior and Miri

- Undefined behavior (UB) means the compiler may assume it never happens.
- A program with UB can print the right answer today and break tomorrow.
- Miri runs the program in an interpreter that detects much of it.

## ideia.md

````md
# Undefined behavior and Miri
- Undefined behavior is not "a crash". It is a broken promise to the compiler, which optimizes as if the promise held. Afterwards anything may happen: the right output, a wrong one, or a crash far from the cause.
- In `unsafe` code, the usual causes are: an out-of-bounds or dangling access, a misaligned read, an invalid value (a `bool` that is not 0 or 1), two live `&mut` to the same data, and a data race.
- So running the program is a weak test. The first example shows the defined side: `get` answers `None` and indexing panics with a message. An unchecked read at the same index defines nothing.
- Miri is an interpreter that tracks every pointer and allocation, and stops at the first operation that is UB. It is slow and sees only the paths your tests take, so run it on the tests. No example prints its output.

```bash
rustup toolchain install nightly --component miri
cargo +nightly miri test
```

- The second example puts `debug_assert!` at the start of an `unsafe fn`: a debug build panics with a clear message when the contract breaks, and release pays nothing.
- See Rust Book ch. 20.1.
````

## checked_access.rs

```rust
fn main() {
    let items = vec![10, 20, 30];
    println!("get(1) = {:?}", items.get(1));
    println!("get(7) = {:?}", items.get(7));
    let index = items.len() + 4;
    println!("about to index {index}");
    println!("{}", items[index]);
}
```

```output
get(1) = Some(20)
get(7) = None
about to index 7

thread 'main' panicked at checked_access.rs:7:25:
index out of bounds: the len is 3 but the index is 7
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
3 = "`get` returns an `Option`: the failure is a value."
7 = "Indexing checks the bounds and panics: a failure, but a defined one."
```

## debug_contract.rs

```rust
/// # Safety
///
/// `index` must be less than `items.len()`.
unsafe fn at(items: &[u32], index: usize) -> u32 {
    debug_assert!(index < items.len(), "index {index} is out of range");
    // SAFETY: the caller upholds the contract above.
    unsafe { *items.get_unchecked(index) }
}

fn main() {
    let items = [1, 2, 3];
    // SAFETY: 2 is below the length 3.
    println!("{}", unsafe { at(&items, 2) });
    // SAFETY: wrong on purpose, 3 is not below 3.
    println!("{}", unsafe { at(&items, 3) });
}
```

```output
3

thread 'main' panicked at debug_contract.rs:5:5:
index 3 is out of range
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
5 = "Checked in debug builds, free in release."
15 = "This call breaks the contract, and the debug build catches it."
```

## incident-misaligned.log

{{quiz:c3-incident-1}}

# `extern "C"` behind a safe wrapper

- An `extern "C"` block declares a function of a C library.
- The compiler trusts your signature.
- A safe wrapper keeps the C call away from the rest.

## ideia.md

```md
# `extern "C"` behind a safe wrapper
- In the 2024 edition you declare C functions in an `unsafe extern "C"` block, with C-compatible types such as `c_char` and `i32`. The system C library has `strlen` and `abs`. The compiler cannot see C code, so every call is `unsafe`, and the declaration is a promise.
- Declare it once, in one small module, and expose a safe function that builds valid arguments and checks preconditions. The first example uses a `CString`, which ends with a NUL byte and refuses one inside.
- The second example wraps `abs`, which is undefined in C for the smallest `i32`, so the wrapper returns `None` first.
- For structs shared with C, use `#[repr(C)]`: fields keep their order, with the padding C adds, as the third example prints. `repr(packed)` removes padding, and `repr(transparent)` is for a wrapper of one field.
- See Rust Book ch. 20.1.
```

## c_text_length.rs

```rust
use std::ffi::{CString, NulError, c_char};

unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
}

fn c_len(text: &str) -> Result<usize, NulError> {
    let c_text = CString::new(text)?;
    // SAFETY: `c_text` ends with NUL, has none inside, and outlives the call.
    Ok(unsafe { strlen(c_text.as_ptr()) })
}

fn main() {
    println!("{:?}", c_len("lambdaria"));
    println!("{:?}", c_len(""));
    match c_len("ab\0cd") {
        Ok(n) => println!("length {n}"),
        Err(e) => println!("refused: {e}"),
    }
}
```

```output
Ok(9)
Ok(0)
refused: nul byte found in provided data at position: 2
```

```notes
10 = "The only unsafe line is the call."
```

## safe_abs.rs

```rust
unsafe extern "C" {
    fn abs(value: i32) -> i32;
}

fn c_abs(value: i32) -> Option<i32> {
    if value == i32::MIN {
        return None;
    }
    // SAFETY: `abs` takes a plain integer, and the one input it cannot handle is out.
    Some(unsafe { abs(value) })
}

fn main() {
    println!("{:?}", c_abs(-7));
    println!("{:?}", c_abs(12));
    println!("{:?}", c_abs(i32::MIN));
}
```

```output
Some(7)
Some(12)
None
```

```notes
6 = "The precondition of the C function is checked here, in Rust."
```

## c_layout.rs

```rust
use std::mem::{align_of, size_of};

#[repr(C)]
struct Reading {
    flag: u8,
    value: u32,
    code: u16,
}

fn main() {
    println!("size = {}", size_of::<Reading>());
    println!("align = {}", align_of::<Reading>());
}
```

```output
size = 12
align = 4
```

```notes
3 = "`repr(C)` keeps the fields in the written order."
```

## incident-ffi-crash.log

{{quiz:c4-incident-1}}

# Extra: `unsafe` in dependencies, and `#![forbid(unsafe_code)]`

- Your crate may have no `unsafe` and still run some, from dependencies.
- `#![forbid(unsafe_code)]` makes any `unsafe` block in your crate an error.
- `deny` can be lifted on one item. `forbid` cannot.

## ideia.md

```md
# Extra: `unsafe` in dependencies, and `#![forbid(unsafe_code)]`
- Safe code is only as safe as what it stands on. The standard library is full of `unsafe` blocks, written and reviewed so that its safe API cannot be misused. The crates you add are the same: many have some `unsafe`, and a bug in it can reach you, even if your crate has none.
- You cannot remove it, but you can see it. Tools such as `cargo geiger` count the `unsafe` in a dependency tree, `cargo audit` checks the lock file against known advisories, and `cargo vet` records who reviewed which crate. Before you add a crate, ask if it needs `unsafe` for a reason you can see: C bindings, or a hot loop it measured.
- For your own crates, say it in code: `#![forbid(unsafe_code)]` at the top of `main.rs` or `lib.rs`. The first example puts an `unsafe` block under it, and the build fails. In a workspace, `[lints.rust]` applies only to the package of its own manifest: write `unsafe_code = "forbid"` in `[workspace.lints.rust]` in the root `Cargo.toml`, and put `[lints]` with `workspace = true` in each member.
- Levels differ. `#![deny(unsafe_code)]` is also an error, but an inner `#[allow(unsafe_code)]` can lift it. That suits a crate with one reviewed spot: deny everywhere, allow on one small item, with a `reason`, as in the second example. `forbid` cannot be lifted, so use it when there is no such spot.
- The lint covers `unsafe` blocks, `unsafe fn` and `unsafe impl` written in your crate. It does not look at dependencies or at what a macro expands from another crate.
- See it in Lambdaria: `git grep unsafe crates` prints nothing, so every crate of the game could carry `forbid`. The dependencies and the standard library still hold `unsafe`.
- See Rust Book ch. 20.1.
```

## forbidden.rs

```rust
#![forbid(unsafe_code)]

fn main() {
    let n = 3u8;
    let p = &n as *const u8;
    let v = unsafe { *p };
    println!("{v}");
}
```

```output
error: usage of an `unsafe` block
 --> forbidden.rs:6:13
  |
6 |     let v = unsafe { *p };
  |             ^^^^^^^^^^^^^
  |
note: the lint level is defined here
 --> forbidden.rs:1:11
  |
1 | #![forbid(unsafe_code)]
  |           ^^^^^^^^^^^

error: could not compile `forbidden` (bin "forbidden") due to 1 previous error
```

```notes
1 = "No `unsafe` is accepted in this crate."
```

## narrow_exception.rs

```rust
#![deny(unsafe_code)]

mod fast {
    #[allow(unsafe_code, reason = "the only unsafe in this crate, reviewed")]
    pub fn first(items: &[u8]) -> Option<u8> {
        if items.is_empty() {
            return None;
        }
        // SAFETY: the slice is not empty, so index 0 exists.
        Some(unsafe { *items.get_unchecked(0) })
    }
}

fn main() {
    println!("{:?}", fast::first(b"go"));
    println!("{:?}", fast::first(&[]));
}
```

```output
Some(103)
None
```

```notes
1 = "Deny for the whole crate."
4 = "The exception sits on one function, with its reason."
```

## incident-audit.log

{{quiz:c5-incident-1}}
