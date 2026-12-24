+++
title = "Types and control flow"
npc = "Master Tadeu Bitola"
hello = [
  "Welcome. Every value here has a size, and the size decides what it can hold.",
  "Let's look at the numbers, the loops and the places where a program can break.",
]
after = "Good. Know the limits of your types and you will know where your program can fail."

[techniques.overflow-is-a-bug-in-debug]
name = "Overflow is a bug in debug"
desc = "A debug build panics when an integer overflows, and that panic is how you find the mistake. Do not count on release wrapping: choose the behavior with `checked_`, `saturating_` or `wrapping_`."

[techniques.checked-arithmetic-at-the-edges]
name = "Checked arithmetic at the edges"
desc = "Where a number comes from outside the program, or a result may leave its range, use a `checked_` method and handle `None` instead of hoping it fits."

[techniques.if-is-an-expression]
name = "`if` is an expression"
desc = "`if`, a block and `loop` all give a value. Bind the result with `let` instead of assigning to a variable in each branch."
+++

# Scalars and casts

- Integers, floats, `bool` and `char` are the scalar types. A literal is `i32` or `f64` unless the context says otherwise.
- `usize` is the type of lengths and indexes.
- `as` converts between numbers, and a cast to a smaller type cuts bits without a warning.

## ideia.md

```md
# Scalars and casts
- Integers are signed (`i8` to `i64`) or unsigned (`u8` to `u64`). The default is `i32`. Floats default to `f64`.
- A `bool` is `true` or `false`. A `char` is one character in single quotes, 4 bytes wide.
- Inference picks a type from the value and its use. An annotation, as in `let hp: u8`, states it.
- `usize` is the size of an address. Lengths, indexes and counts use it.
- `x as u8` converts without asking. A cast to a smaller integer keeps only the low bits.
- A float cast to an integer drops the decimals, and a `char` cast to a number gives its code.
- See it in Lambdaria: `octile` in `crates/shared/src/path.rs` converts tile coordinate differences to `usize` before doing math on them. See Rust Book ch. 3.
```

```notes
2 = "Without an annotation, an integer literal is `i32`. The default may be wasteful or too small."
4 = "The type is not about speed. It is about which values a variable can hold."
6 = "Casting down is the one that bites. Casting up, as `u8` to `u32`, loses nothing."
```

```panel
kind = "table"
title = "Types to know"
header = ["Type", "Holds"]
rows = [
  ["`u8`", "0 to 255"],
  ["`i32`", "about -2 billion to 2 billion"],
  ["`usize`", "a length or an index"],
  ["`f64`", "a decimal number"],
  ["`char`", "one character"],
]
```

## scalars.rs

```rust
fn main() {
    let level = 3;
    let hp: u8 = 200;
    let pace = 2.5;
    let ready = true;
    let initial = 'L';
    let count = "Lambdaria".len();
    let wide = hp as u32 * 2;
    let big = 300_i32;
    let small = big as u8;
    let cut = 2.9_f64 as i32;
    println!("{level} {pace} {ready} {initial} {}", initial as u32);
    println!("{count} {wide} {small} {cut}");
}
```

```output
3 2.5 true L 76
9 400 44 2
```

```notes
2 = "An integer literal with no annotation: the type is `i32`."
3 = "The annotation fits: a `u8` holds 0 to 255."
4 = "A literal with a decimal point is an `f64`."
7 = "`len` gives a `usize`, the type of every length."
8 = "Widen first, then multiply: 200 * 2 would not fit in a `u8`."
10 = "300 does not fit in a `u8`. The cast keeps the low 8 bits and gives 44, with no error."
11 = "A float cast to an integer drops the decimals: 2."
```

## armadilha.rs

{{quiz:c1-trap-1}}

# Overflow

- An integer has a range, and a result outside it is an overflow.
- A debug build panics on overflow. A release build wraps around.
- `checked_`, `saturating_` and `wrapping_` choose the behavior in the code.

## ideia.md

```md
# Overflow
- Every integer type has a range: `u8` holds 0 to 255.
- Going past it is an overflow. A debug build panics, which stops the program.
- A release build does not check. 255 + 1 wraps to 0: no error, only a wrong number.
- `checked_add` gives `Some(value)` when it fits and `None` when it does not. `checked_sub` and `checked_mul` work the same way.
- `saturating_add` stops at the limit. `wrapping_add` wraps on purpose.
- When a result may leave its range, pick one of them. Do not depend on the build.
- Subtracting from an unsigned `0` overflows too. `usize` counts are the usual place.
- See Rust Book ch. 3.
```

```notes
5 = "`Some` and `None` belong to `Option`, covered in a later master."
8 = "Zero items minus one is not -1. It is an overflow."
```

## limits.rs

```rust
fn main() {
    let hp: u8 = 250;
    println!("{:?}", hp.checked_add(5));
    println!("{:?}", hp.checked_add(10));
    println!("{}", hp.saturating_add(10));
    println!("{}", hp.wrapping_add(10));
    println!("{} {}", u8::MIN, u8::MAX);
}
```

```output
Some(255)
None
255
4
0 255
```

```notes
3 = "250 + 5 fits, so the answer is `Some(255)`."
4 = "260 does not fit: `None`."
6 = "260 minus 256 leaves 4."
```

## overflow.rs

```rust
fn heal(hp: u8, bonus: u8) -> u8 {
    hp + bonus
}

fn main() {
    println!("before: 250");
    let after = heal(250, 10);
    println!("after: {after}");
}
```

```output
before: 250

thread 'main' panicked at overflow.rs:2:5:
attempt to add with overflow
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
2 = "A debug build checks this addition. 260 does not fit in a `u8`."
```

## overflow_release.rs

```rust
fn heal(hp: u8, bonus: u8) -> u8 {
    hp + bonus
}

fn main() {
    println!("before: 250");
    let after = heal(250, 10);
    println!("after: {after}");
}
```

```output
before: 250
after: 4
```

```notes
2 = "No check in a release build: 260 wraps to 4."
```

## incidente-estouro.log

{{quiz:c2-incident-1}}

# Tuples and arrays

- A tuple groups values of different types. Read a field with `.0` or take it apart with `let`.
- An array holds one type and a fixed length, written `[T; N]`.
- An index outside an array panics, and `get` asks without panicking.

## ideia.md

```md
# Tuples and arrays
- A tuple holds a fixed number of values, each with its own type: `(i32, f64)`.
- Read a field with `t.0`, or take the tuple apart with `let (x, y) = t;`.
- An array holds values of one type. Its length is part of the type: `[u32; 3]`.
- `[0u8; 4]` makes four zeros. `a.len()` gives the length, a `usize`.
- `a[i]` needs a `usize`, and the index is checked when the program runs.
- An index past the end panics. It never reads the memory next to the array.
- `a.get(i)` asks instead: `Some(value)` when the index exists, `None` when it does not.
- See Rust Book ch. 3.
```

```notes
3 = "Destructuring gives each part its own name."
6 = "The check stays on in release builds too. It is what makes a bad index safe."
8 = "Use `get` when the index comes from outside and the program should go on."
```

## groups.rs

```rust
fn main() {
    let point: (i32, i32) = (4, 7);
    let (x, y) = point;
    let names = ["Ada", "Bea", "Cal"];
    let zeros = [0u8; 4];
    println!("{} {x} {y}", point.0);
    println!("{} {}", names[1], names.len());
    println!("{zeros:?} {point:?}");
    println!("{:?} {:?}", names.get(1), names.get(9));
}
```

```output
4 4 7
Bea 3
[0, 0, 0, 0] (4, 7)
Some("Bea") None
```

```notes
2 = "A tuple of two `i32`. The annotation is optional."
3 = "`x` is 4 and `y` is 7."
5 = "Four elements, all `0u8`."
6 = "`.0` is the first field."
9 = "`get` gives `Some` for index 1 and `None` for index 9."
```

## index.rs

```rust
fn fetch(list: [u32; 3], position: usize) -> u32 {
    list[position]
}

fn main() {
    let prices = [10, 20, 30];
    println!("{}", fetch(prices, 1));
    println!("{}", fetch(prices, 3));
}
```

```output
20

thread 'main' panicked at index.rs:2:5:
index out of bounds: the len is 3 but the index is 3
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
2 = "The index is a `usize` and is checked at run time."
8 = "The valid indexes are 0, 1 and 2. Index 3 is one past the end."
```

## incidente-indice.log

{{quiz:c3-incident-1}}

# Expressions

- A block, an `if` and a `loop` give a value. The last expression, with no `;`, is that value.
- `loop`, `while` and `for` repeat. A `for` over a range is the usual way to count.
- `break` and `continue` may carry a label, to act on an outer loop.

## ideia.md

```md
# Expressions
- A block `{ ... }` is an expression. Its value is the last expression, the one with no `;`.
- `if` is an expression too: `let s = if hp > 50 { "strong" } else { "weak" };`. Both branches give the same type.
- `loop` repeats until a `break`. `break value` makes the loop give that value, and `return` would leave the whole function.
- `while cond` repeats while the condition holds. The condition must be a `bool`.
- `for x in 1..=4` walks a range. `1..4` stops before 4, and `1..=4` includes it.
- A label, as in `'outer:`, lets `break 'outer` or `continue 'outer` act on an outer loop.
- Prefer a `for` over a range to a `while` with a counter: there is no counter to forget to update.
- See Rust Book ch. 3.
```

```notes
3 = "There is no ternary operator: `if` already gives a value."
8 = "A `continue` that skips the update makes an endless loop."
```

## expressions.rs

```rust
fn main() {
    let hp = 35;
    let state = if hp > 50 { "strong" } else { "weak" };
    let double = {
        let base = hp;
        base * 2
    };
    let mut tries = 0;
    let found = loop {
        tries += 1;
        if tries * tries > hp {
            break tries;
        }
    };
    let mut sum = 0;
    for tile in 1..=4 {
        sum += tile;
    }
    let mut n = 3;
    while n > 0 {
        n -= 1;
    }
    'outer: for row in 0..3 {
        for col in 0..3 {
            if row * col == 2 {
                println!("found {row},{col}");
                break 'outer;
            }
        }
    }
    println!("{state} {double} {found} {sum} {n}");
}
```

```output
found 1,2
weak 70 6 10 0
```

```notes
3 = "`if` gives a value, so the result goes straight into `state`."
6 = "No semicolon: the value of the block."
12 = "`break` with a value ends the loop and gives `found` that value."
27 = "Leaves the outer loop."
```

## incidente-laco.log

{{quiz:c4-incident-1}}

# Extra: functions and the semicolon

- A function lists each parameter with its type and, after `->`, its return type.
- A statement does something and gives no value. An expression gives one.
- A `;` after the last expression turns its value into `()`.

## ideia.md

```md
# Functions and the semicolon
- `fn area(w: u32, h: u32) -> u32 { ... }` gives each parameter a type, and the return type comes after `->`.
- The body is a block, so its last expression, with no `;`, is the return value.
- `return value;` leaves early. At the end of a function, the plain expression is the usual way.
- A statement does something and gives no value: a `let`, or an expression followed by `;`.
- A `;` after the last expression discards its value. The block then gives `()`, the unit type.
- A function with no `->` returns `()`. One that promises a `u32` and ends in `;` does not compile.
- `rustc --explain E0308` covers the mismatch, and the compiler's help line points at the semicolon.
- See Rust Book ch. 3.
```

```notes
6 = "`()` is a value that carries nothing. A block with no final expression gives it."
8 = "Read the help line first: it names the semicolon to remove."
```

```panel
kind = "table"
title = "Statement or expression"
header = ["Code", "Kind", "Value"]
rows = [
  ["`let x = 5;`", "statement", "none"],
  ["`x + 1`", "expression", "the sum"],
  ["`x + 1;`", "statement", "`()`"],
  ["`{ x + 1 }`", "expression", "the sum"],
]
```

## functions.rs

```rust
fn area(width: u32, height: u32) -> u32 {
    width * height
}

fn main() {
    let total = area(3, 4);
    let nothing = ();
    println!("{total} {nothing:?}");
}
```

```output
12 ()
```

```notes
1 = "Typed parameters, and `-> u32` for the return type."
2 = "No semicolon: this is the value the function returns."
7 = "`()` is the unit value. It has `Debug` but no `Display`, so it needs `{:?}`."
```

## semicolon.rs

```rust
fn area(width: u32, height: u32) -> u32 {
    width * height;
}

fn main() {
    println!("{}", area(3, 4));
}
```

```output
error[E0308]: mismatched types
 --> semicolon.rs:1:37
  |
1 | fn area(width: u32, height: u32) -> u32 {
  |    ----                             ^^^ expected `u32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     width * height;
  |                   - help: remove this semicolon to return this value

For more information about this error, try `rustc --explain E0308`.
error: could not compile `semicolon` (bin "semicolon") due to 1 previous error
```

```notes
2 = "The semicolon makes this a statement, so the body gives `()` and not a `u32`."
```

## armadilha-ponto-virgula.rs

{{quiz:c5-trap-1}}
