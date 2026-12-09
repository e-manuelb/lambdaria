+++
title = "Generics and traits"
npc = "Master Silvano Contrato"
hello = [
  "Welcome to the Contract Hall. Here a function says what it needs, a type says what it can do, and the compiler checks that the two agree before anything runs.",
  "Today you write code once for many types, define a trait, bound a type to the traits it must have, and let derive write the dull parts.",
]
after = "Signed and sealed. You know how to ask for exactly what you use, and why the compiler turns away what does not match."

[techniques.bound-only-what-you-use]
name = "Bound only what you use"
desc = "Write on `T` exactly the traits the body needs, no more. Each extra bound turns away callers that would have worked. When the list grows long, move it to a `where` clause."

[techniques.derive-the-obvious-traits]
name = "Derive the obvious traits"
desc = "Put `#[derive(Debug, Clone, PartialEq)]` on a new type, and add `Eq`, `Hash`, `Ord` or `Default` when something needs them. Derive `Eq` and `Hash` together, so equal values share a hash."

[techniques.impl-trait-in-argument-position]
name = "`impl Trait` in argument position"
desc = "For a parameter that needs only a trait, write `item: &impl Display` and skip the named type parameter. Switch to `<T: Trait>` when two parameters must share one type or the caller must name it."
+++

# Generic functions and structs

- A type parameter such as `T` stands for a type picked at each use.
- Functions, structs, enums and `impl` blocks can be generic.
- The compiler builds one copy per type, so generics cost nothing at run time.

## ideia.md

```md
# Generic functions and structs
- A generic item has a type parameter in angle brackets: `fn last_of<T>(...)`, `struct Pair<T>`. The caller picks `T`.
- The same `T` in two places means the same type. For types that may differ, use two parameters: `<A, B>`.
- Functions, structs, enums and `impl` blocks can be generic. A method block starts with `impl<T>`, which introduces `T`.
- The compiler infers `T` from the arguments. When nothing says it, name it with the turbofish: `.collect::<Vec<i32>>()`.
- `Pair<i32>` and `Pair<&str>` are different types, so one array cannot hold both.
- The compiler builds one copy of the code for each concrete type in use (monomorphization), so generics cost nothing at run time.
- A bare `T` could be anything, so the body can only move it around. Chapter 3 asks for more.
- See Rust Book ch. 10.1.
```

## boot_pair.rs

```rust
struct Pair<T> {
    first: T,
    second: T,
}

impl<T> Pair<T> {
    fn new(first: T, second: T) -> Pair<T> {
        Pair { first, second }
    }

    fn swap(self) -> Pair<T> {
        Pair { first: self.second, second: self.first }
    }
}

fn main() {
    let boots = Pair::new("left", "right");
    let swapped = boots.swap();
    println!("{} {}", swapped.first, swapped.second);
    let weights = Pair::new(12, 30);
    println!("{} {}", weights.first, weights.second);
}
```

```output
right left
12 30
```

```notes
1 = "`T` is a type parameter: both fields share one type, whichever the caller picks."
6 = "`impl<T>` introduces `T` for the methods."
17 = "`T` is `&str`, inferred from the arguments."
20 = "Here `T` is `i32`: a different type from `Pair<&str>`."
```

## last_of.rs

```rust
fn last_of<T>(items: &[T]) -> Option<&T> {
    items.last()
}

fn flip<A, B>(a: A, b: B) -> (B, A) {
    (b, a)
}

enum Slot<T> {
    Empty,
    Full(T),
}

fn main() {
    let tools = ["saw", "plane", "chisel"];
    println!("{:?}", last_of(&tools));
    let none: [u32; 0] = [];
    println!("{:?}", last_of(&none));
    println!("{:?}", flip(1, "one"));
    let slots = [Slot::Full(2.5), Slot::Empty, Slot::Full(7.0)];
    for slot in slots {
        match slot {
            Slot::Empty => println!("empty"),
            Slot::Full(value) => println!("full {value}"),
        }
    }
    let doubled = [1, 2, 3].iter().map(|n| n * 2).collect::<Vec<i32>>();
    println!("{doubled:?}");
}
```

```output
Some("chisel")
None
("one", 1)
full 2.5
empty
full 7
[2, 4, 6]
```

```notes
1 = "`T` is `&str` in the first call and `u32` in the second."
5 = "Two parameters: `a` and `b` may differ."
9 = "Enums can be generic too, as `Option<T>` is."
27 = "The turbofish names the type that `collect` builds, since nothing else says."
```

## incidente-porta-estoura.log

{{quiz:c1-incident-1}}

# Defining and implementing traits

- A trait names methods that a type can implement.
- `impl Trait for Type` supplies them, and a method with a body in the trait is a default.
- A trait method needs the trait in scope.

## ideia.md

```md
# Defining and implementing traits
- A `trait` lists method signatures: behavior that types can share. `impl Describe for Owl` says that `Owl` provides it.
- A method with a body in the trait is a default: types get it for free and may override it. A method with only a signature is required, and leaving it out is error E0046.
- A default method can call the required ones through `self`.
- Trait methods take `&self`, `&mut self` or `self`, like any method, and one type can implement many traits.
- To call a trait method, the trait must be in scope: bring it in with `use`, or call from its own module. Having the type is not enough.
- Chapter 3 uses traits to say what a generic type can do. See Rust Book ch. 10.2.
```

## bird_calls.rs

```rust
trait Describe {
    fn name(&self) -> String;

    fn intro(&self) -> String {
        format!("I am {}", self.name())
    }
}

struct Owl;

struct Fox {
    nickname: String,
}

impl Describe for Owl {
    fn name(&self) -> String {
        String::from("an owl")
    }
}

impl Describe for Fox {
    fn name(&self) -> String {
        self.nickname.clone()
    }

    fn intro(&self) -> String {
        format!("Call me {}", self.nickname)
    }
}

fn main() {
    let fox = Fox { nickname: String::from("Tico") };
    println!("{}", Owl.intro());
    println!("{}", fox.intro());
    println!("{}", fox.name());
}
```

```output
I am an owl
Call me Tico
Tico
```

```notes
2 = "Required: the trait gives only the signature."
4 = "Default: it has a body, and calls `name` through `self`."
15 = "`Owl` writes only `name`, and gets `intro` for free."
26 = "`Fox` overrides the default."
```

## trait_out_of_scope.rs

```rust
mod sound {
    pub trait Play {
        fn play(&self) -> String;
    }

    pub struct Bell;

    impl Play for Bell {
        fn play(&self) -> String {
            String::from("ding")
        }
    }
}

fn main() {
    let bell = sound::Bell;
    println!("{}", bell.play());
}
```

```output
error[E0599]: no method named `play` found for struct `sound::Bell` in the current scope
  --> trait_out_of_scope.rs:17:25
   |
 3 |         fn play(&self) -> String;
   |            ---- the method is available for `sound::Bell` here
...
 6 |     pub struct Bell;
   |     --------------- method `play` not found for this struct
...
17 |     println!("{}", bell.play());
   |                         ^^^^ method not found in `sound::Bell`
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `Play` which provides `play` is implemented but not in scope; perhaps you want to import it
   |
 1 + use crate::sound::Play;
   |

For more information about this error, try `rustc --explain E0599`.
error: could not compile `trait_out_of_scope` (bin "trait_out_of_scope") due to 1 previous error
```

```notes
17 = "`main` has not brought the trait into scope, so the method is not found. `use crate::sound::Play;` fixes it."
```

## incidente-metodo-faltando.log

{{quiz:c2-incident-1}}

# Bounds, `where` and `impl Trait`

- A bound such as `T: Display` limits a generic type to types that have the trait.
- `+` joins bounds, and `where` moves them after the signature.
- `impl Trait` names a type by its traits, in an argument or in a return type.

## ideia.md

```md
# Bounds, `where` and `impl Trait`
- A bound says what `T` must be able to do: `fn label<T: Display>(value: T)`. In the body, `T` can use only what its bounds give. Call it with a type that lacks the trait and the build fails.
- Join bounds with `+`: `T: PartialOrd + Copy`. Bound only what the body uses, because each extra bound turns away more callers.
- A `where` clause puts the bounds after the signature. It reads better when the bounds are many.
- `impl Trait` in an argument, as in `item: &impl Display`, is short for an unnamed parameter with that bound.
- `impl Trait` in a return type hides the concrete type: `-> impl Iterator<Item = u32>` promises an iterator and nothing more. The function must still return one single type.
- See it in Lambdaria: `encode<T: Serialize>` and `decode<T: DeserializeOwned>` in `crates/shared/src/protocol.rs` accept any message type that serde can handle, and a test helper there uses `where T: Serialize + DeserializeOwned + PartialEq + fmt::Debug`.
- See Rust Book ch. 10.2.
```

## heaviest_item.rs

```rust
use std::fmt::Display;

fn heaviest<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut best = items[0];
    for &item in items {
        if item > best {
            best = item;
        }
    }
    best
}

fn label<T>(value: T, unit: &str) -> String
where
    T: Display,
{
    format!("{value} {unit}")
}

fn show(item: &impl Display) {
    println!("[{item}]");
}

fn evens(limit: u32) -> impl Iterator<Item = u32> {
    (0..limit).filter(|n| n % 2 == 0)
}

fn main() {
    println!("{}", heaviest(&[3.5, 9.25, 1.0]));
    println!("{}", heaviest(&['q', 'z', 'a']));
    println!("{}", label(70, "kg"));
    show(&"anchor");
    let list: Vec<u32> = evens(9).collect();
    println!("{list:?}");
}
```

```output
9.25
z
70 kg
[anchor]
[0, 2, 4, 6, 8]
```

```notes
3 = "Two bounds joined with `+`: `PartialOrd` for `>`, and `Copy` so `items[0]` can be copied out of the slice."
13 = "The same kind of bound, `T: Display`, moved into a `where` clause."
20 = "`&impl Display` takes any type that implements `Display`, with no name for `T`."
24 = "The return type hides the iterator type: callers know only that it yields `u32`."
29 = "`T` is a float here and a `char` on the next line: one function, two types."
```

## missing_display.rs

```rust
fn banner<T>(value: T) -> String {
    format!("== {} ==", value)
}

fn main() {
    println!("{}", banner(7));
}
```

```output
error[E0277]: `T` doesn't implement `std::fmt::Display`
 --> missing_display.rs:2:25
  |
2 |     format!("== {} ==", value)
  |                 --      ^^^^^ `T` cannot be formatted with the default formatter
  |                 |
  |                 required by this formatting parameter
  |
  = note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead
help: consider restricting type parameter `T` with trait `Display`
  |
1 | fn banner<T: std::fmt::Display>(value: T) -> String {
  |            +++++++++++++++++++

For more information about this error, try `rustc --explain E0277`.
error: could not compile `missing_display` (bin "missing_display") due to 1 previous error
```

```notes
2 = "`{}` needs `Display`, but `T` promises nothing, so the build stops. The error suggests adding the bound to `T`."
```

# `derive` and the orphan rule

- `#[derive(...)]` makes the compiler write standard trait impls for you.
- A derived `Ord` compares fields in order, and `Eq` and `Hash` must agree.
- The orphan rule: an `impl` needs a trait or a type of your own crate.

## ideia.md

```md
# `derive` and the orphan rule
- `#[derive(Debug, Clone, PartialEq, Eq, Hash, Ord, Default)]` has the compiler write those impls. Every field must implement the trait too.
- `Debug` prints with `{:?}`, `Clone` gives `.clone()`, `PartialEq` gives `==`, and `Default` builds a value from defaults.
- `Eq` has no methods: it promises that equality is total. A float is not `Eq`, because NaN differs from itself.
- A derived `Ord` (with `PartialOrd`) compares fields in the order you declare them. The first field decides, and the next one only breaks a tie.
- `Hash` and `Eq` go together as a `HashMap` key. Two values that are `==` must hash the same. Derived impls agree; if you write one by hand, write both.
- The orphan rule: you may implement a trait for a type only if the trait or the type belongs to your crate. A `Display` for `Vec<u8>` breaks it. Wrap the vector in a struct of your own (a newtype) and implement the trait for that.
- See Rust Book ch. 10.2 and 20.2.
```

## badge_derives.rs

```rust
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
struct Badge {
    level: u8,
    title: String,
}

fn main() {
    let scout = Badge { level: 2, title: String::from("scout") };
    let copy = scout.clone();
    println!("{:?}", scout);
    println!("{}", scout == copy);
    println!("{:?}", Badge::default());
    let low = Badge { level: 1, title: String::from("zealot") };
    println!("{}", low < scout);
    let mut counts = HashMap::new();
    counts.insert(scout, 3);
    println!("{:?}", counts.get(&copy));
}
```

```output
Badge { level: 2, title: "scout" }
true
Badge { level: 0, title: "" }
true
Some(3)
```

```notes
3 = "One `derive` writes eight impls. Each needs every field to have the trait too."
14 = "`Default` gives 0 and an empty `String`."
16 = "`Ord` compares `level` first: 1 is below 2, so the titles are never compared."
19 = "A `HashMap` key needs `Eq` and `Hash`. The clone is `==` to the original, so `get` finds it."
```

## orphan_display.rs

```rust
use std::fmt;

impl fmt::Display for Vec<u8> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} bytes", self.len())
    }
}

fn main() {
    println!("{}", vec![1u8, 2, 3]);
}
```

```output
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
 --> orphan_display.rs:3:1
  |
3 | impl fmt::Display for Vec<u8> {
  | ^^^^^^^^^^^^^^^^^^^^^^-------
  |                       |
  |                       `Vec` is not defined in the current crate
  |
  = note: impl doesn't have any local type before any uncovered type parameters
  = note: for more information see https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules
  = note: define and implement a trait or new type instead

For more information about this error, try `rustc --explain E0117`.
error: could not compile `orphan_display` (bin "orphan_display") due to 1 previous error
```

```notes
3 = "Neither `Display` nor `Vec` is defined in this crate, so the `impl` is refused."
```

## armadilha.rs

{{quiz:c4-trap-1}}

# Extra: associated types and blanket impls

- An associated type, `type Item;`, is a type that each `impl` chooses once.
- A bound can name it (`F::Item`) or fix it (`Iterator<Item = u32>`).
- A blanket impl gives a trait to every type with a bound, and impls must not overlap.

## ideia.md

```md
# Extra: associated types and blanket impls
- A trait may declare an associated type: `type Item;`. Each `impl` sets it once, as `type Item = u32;`, and the methods write `Self::Item`.
- Why not a generic trait, `Feed<T>`? One type could then implement `Feed<u32>` and `Feed<String>`, and callers would have to say which. An associated type allows one choice per type, so no caller chooses.
- A bound can use it: with `F: Feed`, the type is `F::Item`. A bound can fix it too: `Iterator<Item = u32>`. Outside the trait, a bare `Item` does not exist.
- A blanket impl implements a trait for every type that meets a bound: `impl<T: Display> Shout for T`. The standard library has some, such as `ToString` for every `Display` type.
- Blanket impls must not overlap with other impls. If `T: Display` already covers `u8`, a separate `impl Shout for u8` fails with E0119, even if you mean it as a special case.
- The orphan rule still applies. A blanket impl of your own trait is allowed, because the trait is yours.
- See Rust Book ch. 20.2.
```

## feed_items.rs

```rust
trait Feed {
    type Item;

    fn next_item(&mut self) -> Option<Self::Item>;
}

struct Countdown(u32);

struct Words(Vec<String>);

impl Feed for Countdown {
    type Item = u32;

    fn next_item(&mut self) -> Option<u32> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some(self.0 + 1)
    }
}

impl Feed for Words {
    type Item = String;

    fn next_item(&mut self) -> Option<String> {
        self.0.pop()
    }
}

fn drain<F: Feed>(feed: &mut F) -> Vec<F::Item> {
    let mut all = Vec::new();
    while let Some(item) = feed.next_item() {
        all.push(item);
    }
    all
}

fn main() {
    println!("{:?}", drain(&mut Countdown(3)));
    let words = vec![String::from("ox"), String::from("elk")];
    println!("{:?}", drain(&mut Words(words)));
}
```

```output
[3, 2, 1]
["elk", "ox"]
```

```notes
2 = "The trait declares an associated type, and each impl picks it."
12 = "In `Countdown`, `Item` is `u32`."
24 = "In `Words`, `Item` is `String`."
31 = "`F::Item` is the item type of whichever feed `F` is: `Vec<u32>` here, `Vec<String>` below."
```

## shout_blanket.rs

```rust
use std::fmt::Display;

trait Shout {
    fn shout(&self) -> String;
}

impl<T: Display> Shout for T {
    fn shout(&self) -> String {
        format!("{}!", self.to_string().to_uppercase())
    }
}

fn main() {
    println!("{}", "hello".shout());
    println!("{}", 42.shout());
    println!("{}", 'x'.shout());
}
```

```output
HELLO!
42!
X!
```

```notes
7 = "A blanket impl: every type that implements `Display` gets `shout`, with no impl per type."
9 = "`to_string` comes from another blanket impl, the one for every `Display` type."
14 = "A `&str`, an integer and a `char` all get the method."
```

## incidente-impls-em-conflito.log

{{quiz:c5-incident-1}}
