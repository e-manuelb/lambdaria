+++
title = "Trait objects and conversions"
npc = "Master Gaspar Tomada"
hello = [
  "Welcome to the Socket Hall. Here every plug fits a socket only if it speaks the same trait, and the compiler checks the fit before anything is switched on.",
  "Today you handle values by the trait they offer, choose between a fixed type and a table lookup, learn which traits cannot be used that way, and convert between types without surprises.",
]
after = "Power on, no sparks. You know when to hide a type behind a trait, when to keep it, and how to convert it honestly."

[techniques.generics-first-dyn-for-mixed-lists]
name = "Generics first, `dyn` for mixed lists"
desc = "Start with `<T: Trait>` or `impl Trait`: the compiler picks the code at build time. Reach for `Box<dyn Trait>` when one list must hold different types, or when the type is known only at run time."

[techniques.keep-dyn-traits-small]
name = "Keep a `dyn` trait small"
desc = "A trait meant for `dyn` should have `&self` methods with no type parameters and no `Self` in the result. Park the others behind `where Self: Sized`, so they stay out of the table."

[techniques.implement-from-and-get-into]
name = "Implement `From`, get `Into`"
desc = "Write `impl From<A> for B` and `.into()` comes free; never write `Into` by hand. Use `TryFrom` when the conversion can fail, and accept `impl AsRef<str>` or `impl Into<String>` in parameters."
+++

# `dyn Trait`, `Box<dyn Trait>` and `&dyn Trait`

- `dyn Trait` is any type that implements the trait, known at run time.
- Its size is unknown, so it sits behind a pointer: `&dyn`, `Box<dyn>`.
- One `Vec<Box<dyn Trait>>` holds different types.

## ideia.md

```md
# `dyn Trait`, `Box<dyn Trait>` and `&dyn Trait`
- `dyn Plug` means: some type that implements `Plug`, decided at run time. Its size is unknown, so it must sit behind a pointer: `&dyn Plug`, `Box<dyn Plug>` (owned, on the heap) or `Rc<dyn Plug>`.
- A generic `Vec<T>` holds one type. A `Vec<Box<dyn Plug>>` holds a lamp and a kettle together, because every item is just a box that offers `Plug`.
- A pointer to `dyn` is a fat pointer: it carries the data address and the address of a table of the trait's methods (a vtable). Each call looks the method up in that table.
- A `Box<Kettle>` becomes a `Box<dyn Plug>` where the target type is known: `let b: Box<dyn Plug> = Box::new(Kettle { .. })`.
- Through `dyn Plug` you reach only the trait's methods. Fields and other methods of the concrete type are out of reach.
- See Rust Book ch. 18.2.
```

## plugs.rs

```rust
trait Plug {
    fn name(&self) -> String;
    fn volts(&self) -> u32;
}

struct Lamp;

struct Kettle {
    watts: u32,
}

impl Plug for Lamp {
    fn name(&self) -> String {
        String::from("lamp")
    }

    fn volts(&self) -> u32 {
        12
    }
}

impl Plug for Kettle {
    fn name(&self) -> String {
        format!("kettle {}W", self.watts)
    }

    fn volts(&self) -> u32 {
        230
    }
}

fn label(item: &dyn Plug) -> String {
    format!("{} at {}V", item.name(), item.volts())
}

fn from_code(code: &str) -> Box<dyn Plug> {
    match code {
        "k" => Box::new(Kettle { watts: 2000 }),
        _ => Box::new(Lamp),
    }
}

fn main() {
    let board: Vec<Box<dyn Plug>> = vec![Box::new(Lamp), Box::new(Kettle { watts: 1500 })];
    for item in &board {
        println!("{}", label(item.as_ref()));
    }
    println!("{}", label(&Lamp));
    println!("{}", label(from_code("k").as_ref()));
}
```

```output
lamp at 12V
kettle 1500W at 230V
lamp at 12V
kettle 2000W at 230V
```

```notes
32 = "`&dyn Plug` borrows any type that implements `Plug`, and the call is looked up at run time."
36 = "`Box<dyn Plug>` owns one such value on the heap: each branch may build a different type."
44 = "One `Vec` holds a lamp and a kettle: different types, one trait."
```

## unsized_list.rs

```rust
trait Plug {
    fn volts(&self) -> u32;
}

struct Lamp;

impl Plug for Lamp {
    fn volts(&self) -> u32 {
        12
    }
}

fn show(item: dyn Plug) -> u32 {
    item.volts()
}

fn main() {
    println!("{}", Lamp.volts());
}
```

```output
error[E0277]: the size for values of type `(dyn Plug + 'static)` cannot be known at compilation time
  --> unsized_list.rs:13:15
   |
13 | fn show(item: dyn Plug) -> u32 {
   |               ^^^^^^^^ doesn't have a size known at compile-time
   |
   = help: the trait `Sized` is not implemented for `(dyn Plug + 'static)`
help: you can use `impl Trait` as the argument type
   |
13 - fn show(item: dyn Plug) -> u32 {
13 + fn show(item: impl Plug) -> u32 {
   |
help: function arguments must have a statically known size, borrowed types always have a known size
   |
13 | fn show(item: &dyn Plug) -> u32 {
   |               +

For more information about this error, try `rustc --explain E0277`.
error: could not compile `unsized_list` (bin "unsized_list") due to 1 previous error
```

```notes
13 = "A bare `dyn Plug` has no known size, so it cannot be a parameter or a `Vec` item: put it behind a pointer, `&dyn Plug` or `Box<dyn Plug>`."
```

## incidente-metodo-nao-encontrado.log

{{quiz:c1-incident-1}}

# Static vs dynamic dispatch

- A generic call is resolved at build time: one copy of the code per type.
- A `dyn` call is resolved at run time, through a table.
- Choose by need: one type, or a mixed list.

## ideia.md

```md
# Static vs dynamic dispatch
- With `<T: Plug>` the compiler writes one copy of the function for each type used (monomorphization). The call is direct and can be inlined. This is static dispatch.
- With `&dyn Plug` there is one copy of the code, and each method call goes through the vtable. This is dynamic dispatch: a small cost per call, and no inlining across it.
- `impl Plug` in an argument is static, like a generic. `-> impl Plug` hides one single concrete type: every branch must return that same type.
- To pick the type at run time, return `Box<dyn Plug>`: the branches may build different types.
- Start generic. Switch to `dyn` when a list must hold mixed types, when the type is chosen at run time, or when one copy of the code matters more than speed. Measure before blaming `dyn`.
- See Rust Book ch. 18.2 and 10.1.
```

## two_ways.rs

```rust
trait Plug {
    fn volts(&self) -> u32;
}

struct Lamp;

struct Kettle;

impl Plug for Lamp {
    fn volts(&self) -> u32 {
        12
    }
}

impl Plug for Kettle {
    fn volts(&self) -> u32 {
        230
    }
}

fn total_static<T: Plug>(items: &[T]) -> u32 {
    items.iter().map(|p| p.volts()).sum()
}

fn total_dyn(items: &[Box<dyn Plug>]) -> u32 {
    items.iter().map(|p| p.volts()).sum()
}

fn main() {
    let lamps = [Lamp, Lamp, Lamp];
    println!("{}", total_static(&lamps));
    let mixed: Vec<Box<dyn Plug>> = vec![Box::new(Lamp), Box::new(Kettle)];
    println!("{}", total_dyn(&mixed));
    let thin = std::mem::size_of::<&Lamp>();
    let fat = std::mem::size_of::<&dyn Plug>();
    println!("{}", fat == 2 * thin);
}
```

```output
36
242
true
```

```notes
21 = "Generic: the compiler writes one copy per type, and each call is direct."
25 = "`dyn`: one copy of the code; each `volts` call goes through a table."
30 = "Every item has the same type, so the generic version fits."
32 = "Two types in one list: only the `dyn` version fits."
35 = "A pointer to `dyn` is twice as big: a data pointer and a table pointer."
```

## two_types.rs

```rust
trait Plug {
    fn volts(&self) -> u32;
}

struct Lamp;

struct Kettle;

impl Plug for Lamp {
    fn volts(&self) -> u32 {
        12
    }
}

impl Plug for Kettle {
    fn volts(&self) -> u32 {
        230
    }
}

fn pick(big: bool) -> impl Plug {
    if big { Kettle } else { Lamp }
}

fn main() {
    println!("{}", pick(true).volts());
}
```

```output
error[E0308]: `if` and `else` have incompatible types
  --> two_types.rs:22:30
   |
22 |     if big { Kettle } else { Lamp }
   |              ------          ^^^^ expected `Kettle`, found `Lamp`
   |              |
   |              expected because of this
   |
help: you could change the return type to be a boxed trait object
   |
21 - fn pick(big: bool) -> impl Plug {
21 + fn pick(big: bool) -> Box<dyn Plug> {
   |
help: if you change the return type to expect trait objects, box the returned expressions
   |
22 |     if big { Box::new(Kettle) } else { Box::new(Lamp) }
   |              +++++++++      +          +++++++++    +

For more information about this error, try `rustc --explain E0308`.
error: could not compile `two_types` (bin "two_types") due to 1 previous error
```

```notes
22 = "`impl Plug` names one hidden type, so both branches must return the same one. For a choice at run time, return `Box<dyn Plug>`."
```

# Dyn compatibility

- Not every trait can be used as `dyn`: it must fit in a vtable.
- A method that returns `Self` or has type parameters breaks it.
- `where Self: Sized` keeps such a method out of the table.

## ideia.md

```md
# Dyn compatibility
- A trait is dyn compatible only if a vtable can be built for it. The compiler refuses `dyn Trait` otherwise with E0038: "the trait is not dyn compatible".
- What breaks it: a method that returns `Self` (the caller of a `dyn` does not know that type), a method with its own type parameter, `async fn`, a method with no `self` receiver, or a `Sized` supertrait. `Clone` is the classic case.
- A method that you need but cannot put in the table can be marked `where Self: Sized`. It stays callable on the concrete type and is absent from `dyn`.
- The error names the method: remove it, mark it, or move it to another trait.
- See it in Lambdaria: `IdentityProvider` in `crates/server/src/auth/provider.rs` has an `async fn exchange`, so it is not dyn compatible; `sign_in<P: IdentityProvider>` in `crates/server/src/auth/mod.rs` is generic instead.
- See Rust Book ch. 18.2.
```

## compatible.rs

```rust
use std::fmt::Display;

trait Stamp {
    fn label(&self) -> String;

    fn twin(&self) -> Self
    where
        Self: Sized;

    fn tagged<T: Display>(&self, tag: T) -> String
    where
        Self: Sized,
    {
        format!("{}#{}", self.label(), tag)
    }
}

struct Seal(u32);

impl Stamp for Seal {
    fn label(&self) -> String {
        format!("seal {}", self.0)
    }

    fn twin(&self) -> Seal {
        Seal(self.0)
    }
}

fn main() {
    let stamps: Vec<Box<dyn Stamp>> = vec![Box::new(Seal(1)), Box::new(Seal(2))];
    for stamp in &stamps {
        println!("{}", stamp.label());
    }
    let seal = Seal(7);
    println!("{}", seal.twin().tagged(3));
}
```

```output
seal 1
seal 2
seal 7#3
```

```notes
6 = "A method that returns `Self` would break `dyn`, but `where Self: Sized` leaves it off the table: callable on `Seal`, absent on `dyn Stamp`."
31 = "The trait is still usable as `dyn`: only `label` is in the table."
36 = "On the concrete type, the excluded methods work as usual."
```

## not_compatible.rs

```rust
trait Stamp {
    fn label(&self) -> String;

    fn twin(&self) -> Self;
}

struct Seal(u32);

impl Stamp for Seal {
    fn label(&self) -> String {
        format!("seal {}", self.0)
    }

    fn twin(&self) -> Seal {
        Seal(self.0)
    }
}

fn main() {
    let stamp: Box<dyn Stamp> = Box::new(Seal(1));
    println!("{}", stamp.label());
}
```

```output
error[E0038]: the trait `Stamp` is not dyn compatible
  --> not_compatible.rs:20:24
   |
20 |     let stamp: Box<dyn Stamp> = Box::new(Seal(1));
   |                        ^^^^^ `Stamp` is not dyn compatible
   |
note: for a trait to be dyn compatible it needs to allow building a vtable
      for more information, visit <https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility>
  --> not_compatible.rs:4:23
   |
 1 | trait Stamp {
   |       ----- this trait is not dyn compatible...
...
 4 |     fn twin(&self) -> Self;
   |                       ^^^^ ...because method `twin` references the `Self` type in its return type
   = help: consider moving `twin` to another trait
   = help: only type `Seal` implements `Stamp`; consider using it directly instead.

For more information about this error, try `rustc --explain E0038`.
error: could not compile `not_compatible` (bin "not_compatible") due to 1 previous error
```

```notes
4 = "`twin` returns `Self`, a type that `dyn Stamp` hides: not dyn compatible."
```

## incidente-nao-compativel.log

{{quiz:c3-incident-1}}

# `From`/`Into`, `TryFrom` and `AsRef`

- `From` converts without failing, and `Into` comes free.
- `TryFrom` converts when it can fail and returns a `Result`.
- `AsRef` and `Into` in a parameter widen what callers may pass.

## ideia.md

```md
# `From`/`Into`, `TryFrom` and `AsRef`
- `impl From<A> for B` says how to turn an `A` into a `B`, with no failure. `.into()` then works for free: a blanket impl gives `Into` to every `From`. Write `From`, never `Into`.
- `TryFrom<A>` is for a conversion that can fail. It has `type Error` and `try_from` returns a `Result`; `try_into()` comes free. A narrowing integer conversion is one: `u8::try_from(300)` is `Err`.
- Widening conversions have `From`: `u64::from(7u32)`. The compiler refuses `.into()` where data could be lost.
- `AsRef<str>` in a parameter takes `&str`, `String` and `&String` with no copy. `Into<String>` takes any of them and builds an owned `String`, for when the function keeps the text.
- The `?` operator also uses `From` to convert an error into the function's error type.
- See Rust Book ch. 10.2 and 9.2.
```

## convert.rs

```rust
struct Celsius(f64);

struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Fahrenheit {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

struct Percent(u8);

impl TryFrom<i32> for Percent {
    type Error = String;

    fn try_from(n: i32) -> Result<Percent, String> {
        if (0..=100).contains(&n) {
            Ok(Percent(n as u8))
        } else {
            Err(format!("{n} is not a percent"))
        }
    }
}

fn shout(text: impl AsRef<str>) -> String {
    text.as_ref().to_uppercase()
}

fn greet(name: impl Into<String>) -> String {
    let mut full: String = name.into();
    full.push('!');
    full
}

fn main() {
    let hot: Fahrenheit = Celsius(100.0).into();
    println!("{}", hot.0);
    println!("{}", u64::from(7u32));
    println!("{:?} {:?}", u8::try_from(200i32), u8::try_from(300i32));
    match Percent::try_from(140) {
        Ok(p) => println!("ok {}", p.0),
        Err(e) => println!("{e}"),
    }
    let fine: Result<Percent, String> = 55.try_into();
    println!("{:?}", fine.map(|p| p.0));
    println!("{} {}", shout("kiwi"), shout(String::from("fig")));
    println!("{} {}", greet("ana"), greet(String::from("bo")));
}
```

```output
212
7
Ok(200) Err(TryFromIntError(PosOverflow))
140 is not a percent
Ok(55)
KIWI FIG
ana! bo!
```

```notes
5 = "Write `From`: `.into()` comes free from it, so never write `Into` by hand."
13 = "`TryFrom` is for a conversion that can fail, and `Error` says how."
25 = "`AsRef<str>` takes `&str`, `String` and `&String` alike, with no copy."
29 = "`Into<String>` takes either text type and builds an owned `String`."
39 = "A narrowing conversion is fallible: `300` does not fit in a `u8`."
```

## narrowing.rs

```rust
fn main() {
    let big: i32 = 300;
    let small: u8 = big.into();
    println!("{small}");
}
```

```output
error[E0277]: the trait bound `u8: From<i32>` is not satisfied
 --> narrowing.rs:3:25
  |
3 |     let small: u8 = big.into();
  |                         ^^^^ the trait `From<i32>` is not implemented for `u8`
  |
help: `u8` implements trait `From<T>`
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/convert/num.rs:119:8
  |
  = note: `From<bool>`
 ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/convert/num.rs:140:0
  |
  = note: in this macro invocation
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ascii/ascii_char.rs:1168:12
  |
  = note: `From<std::ascii::Char>`
 ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ascii/ascii_char.rs:1178:0
  |
  = note: in this macro invocation
  = note: required for `i32` to implement `Into<u8>`
  = note: this error originates in the macro `impl_from_bool` which comes from the expansion of the macro `into_int_impl` (in Nightly builds, run with -Z macro-backtrace for more info)

For more information about this error, try `rustc --explain E0277`.
error: could not compile `narrowing` (bin "narrowing") due to 1 previous error
```

```notes
3 = "There is no `From<i32>` for `u8`, since it could lose data. `u8::try_from(big)` is the honest way."
```

## incidente-lugares-errados.log

{{quiz:c4-incident-1}}

# Extra: `Display` vs `Debug`, operator traits and `Deref` as inheritance

- `Display` is for people, `Debug` for programmers.
- Operators such as `+`, `+=` and `[]` are trait methods.
- `Deref` is for pointer-like types, not inheritance.

## ideia.md

```md
# Extra: `Display` vs `Debug`, operator traits and `Deref` as inheritance
- `Display` (`{}`) is the text for the user: you write it by hand. `Debug` (`{:?}`, `{:#?}` for pretty print) is for the programmer: you usually derive it. `Display` also gives `to_string()`.
- Operators are traits in `std::ops`: `Add` for `+`, `AddAssign` for `+=`, `Neg` for `-x`, `Index` for `[]`. Each has an `Output` type where the result is not the input. `PartialEq` and `PartialOrd` give `==` and `<`.
- `Deref` is for smart pointers like `Box` and `Rc`: it lets `*p` and `&Wrapper` reach the inner value (deref coercion).
- Using `Deref` to fake inheritance (`impl Deref for Officer { type Target = Member }`) makes `officer.hello()` work, but nothing is inherited. `Officer` does not implement `Greet`, a method on `Officer` is not an override, and a function that takes `&Member` still calls `Member`'s version. Use composition and write the methods, or a trait.
- See Rust Book ch. 20.2 and 15.2.
```

## show_and_add.rs

```rust
use std::fmt;
use std::ops::{Add, AddAssign, Index, Neg};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Coin {
    cents: i64,
}

impl fmt::Display for Coin {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let sign = if self.cents < 0 { "-" } else { "" };
        write!(f, "{sign}{}.{:02}", self.cents.abs() / 100, self.cents.abs() % 100)
    }
}

impl Add for Coin {
    type Output = Coin;

    fn add(self, other: Coin) -> Coin {
        Coin { cents: self.cents + other.cents }
    }
}

impl AddAssign for Coin {
    fn add_assign(&mut self, other: Coin) {
        self.cents += other.cents;
    }
}

impl Neg for Coin {
    type Output = Coin;

    fn neg(self) -> Coin {
        Coin { cents: -self.cents }
    }
}

struct Wallet(Vec<Coin>);

impl Index<usize> for Wallet {
    type Output = Coin;

    fn index(&self, place: usize) -> &Coin {
        &self.0[place]
    }
}

fn main() {
    let a = Coin { cents: 1250 };
    let b = Coin { cents: 399 };
    println!("{}", a + b);
    println!("{:?}", a);
    let mut c = a;
    c += b;
    println!("{c} {}", c == a + b);
    println!("{}", -b);
    let wallet = Wallet(vec![a, b]);
    println!("{}", wallet[1]);
    println!("{a:#?}");
}
```

```output
16.49
Coin { cents: 1250 }
16.49 true
-3.99
3.99
Coin {
    cents: 1250,
}
```

```notes
9 = "`Display` is for people and is always written by hand; `Debug`, on line 4, is for programmers and can be derived."
16 = "`a + b` calls `Add::add`: an operator is a trait method."
24 = "`+=` has its own trait, `AddAssign`."
58 = "`wallet[1]` calls `Index::index`."
```

## inherit.rs

```rust
use std::ops::Deref;

trait Greet {
    fn hello(&self) -> String;
}

struct Member {
    name: String,
}

impl Greet for Member {
    fn hello(&self) -> String {
        format!("hi, {}", self.name)
    }
}

struct Officer {
    member: Member,
    rank: u8,
}

impl Deref for Officer {
    type Target = Member;

    fn deref(&self) -> &Member {
        &self.member
    }
}

fn welcome<T: Greet>(who: &T) -> String {
    who.hello()
}

fn main() {
    let boss = Officer { member: Member { name: String::from("Ines") }, rank: 2 };
    println!("{} {}", boss.rank, boss.hello());
    println!("{}", welcome(&boss));
}
```

```output
error[E0277]: the trait bound `Officer: Greet` is not satisfied
  --> inherit.rs:37:28
   |
37 |     println!("{}", welcome(&boss));
   |                    ------- ^^^^^ unsatisfied trait bound
   |                    |
   |                    required by a bound introduced by this call
   |
help: the trait `Greet` is not implemented for `Officer`
  --> inherit.rs:17:1
   |
17 | struct Officer {
   | ^^^^^^^^^^^^^^
help: the trait `Greet` is implemented for `Member`
  --> inherit.rs:11:1
   |
11 | impl Greet for Member {
   | ^^^^^^^^^^^^^^^^^^^^^
note: required by a bound in `welcome`
  --> inherit.rs:30:15
   |
30 | fn welcome<T: Greet>(who: &T) -> String {
   |               ^^^^^ required by this bound in `welcome`

For more information about this error, try `rustc --explain E0277`.
error: could not compile `inherit` (bin "inherit") due to 1 previous error
```

```notes
22 = "`Deref` makes `boss.hello()` work, so it looks like inheritance. It is not."
37 = "`Officer` is not `Greet`: the trait is not inherited, so the bound fails."
```

## armadilha.rs

{{quiz:c5-trap-1}}
