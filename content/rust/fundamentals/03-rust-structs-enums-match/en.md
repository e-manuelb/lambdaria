+++
title = "Structs, enums and match"
npc = "Master Orestes Molde"
hello = [
  "Come in. Before you write a line, ask what shape the data has.",
  "A struct groups what belongs together, an enum keeps apart what must not mix, and match makes you look at every case.",
]
after = "Good. Give the data the right shape, and half the bugs cannot even be written."

[techniques.one-variant-per-state]
name = "One variant per state"
desc = "Model the states of a thing as the variants of an `enum`, each with only the data that state has. An impossible state then has no way to be written."

[techniques.match-without-catch-all]
name = "`match` without a catch-all"
desc = "On an `enum`, list every variant instead of ending with `_`. When a new variant arrives, the compiler points at every `match` that must decide what to do with it."

[techniques.newtype-for-look-alike-values]
name = "Newtype for look-alike values"
desc = "Two numbers with different roles, such as a room id and a player id, get one type each. The compiler refuses to swap one for the other."
+++

# Structs and methods

- A `struct` groups named fields, and an `impl` block holds its functions.
- A function without `self`, like `Backpack::new`, builds the value already valid.
- `&self` only reads. `&mut self` may change the value.

## ideia.md

```md
# Structs and methods
- A `struct` groups named fields: `struct Backpack { items: u32, capacity: u32 }`.
- To build a value, give every field. If the variable has the field's name, `capacity` is enough.
- An `impl Backpack { ... }` block holds the type's functions.
- A function without `self`, like `Backpack::new`, is called with `::`. By convention it returns an already valid value.
- A method takes `self` first. With `&self` it only reads, and with `&mut self` it may change the fields.
- Calling a `&mut self` method needs a variable declared with `let mut`.
- `#[derive(Debug)]` lets `{:?}` show the whole struct.
- See Rust Book ch. 5.
```

```notes
4 = "There is no special constructor. `new` is just a function with that name by habit."
5 = "The shape of the first parameter says whether the method reads or changes."
```

## backpack.rs

```rust
#[derive(Debug)]
struct Backpack {
    items: u32,
    capacity: u32,
}

impl Backpack {
    fn new(capacity: u32) -> Backpack {
        Backpack { items: 0, capacity }
    }

    fn store(&mut self, count: u32) -> bool {
        if self.items + count > self.capacity {
            return false;
        }
        self.items += count;
        true
    }

    fn free(&self) -> u32 {
        self.capacity - self.items
    }
}

fn main() {
    let mut backpack = Backpack::new(10);
    let fit = backpack.store(7);
    let left_over = backpack.store(5);
    println!("{fit} {left_over} {}", backpack.free());
    println!("{backpack:?}");
}
```

```output
true false 3
Backpack { items: 7, capacity: 10 }
```

```notes
9 = "Field shorthand: `capacity` means `capacity: capacity`."
12 = "`&mut self`: this method changes `items`."
14 = "A backpack that cannot hold the request stays as it was."
20 = "`&self`: only reads."
26 = "The variable is `mut` because `store` changes the backpack."
```

# Enums and Option

- An `enum` is a type with a fixed set of variants, and a value is exactly one of them.
- Each variant may carry data, and each carries its own.
- Rust has no `null`. A value that may be missing is an `Option<T>`: `Some(value)` or `None`.

## ideia.md

```md
# Enums and Option
- An `enum` lists the possible variants, and a value is just one of them.
- A variant may be empty (`Stop`), carry a value (`Turn(i32)`) or carry named fields (`Walk { steps: u32 }`).
- Each variant is written with the type's name: `Command::Stop`.
- Rust has no `null`. What may be missing has the type `Option<T>`: `Some(value)` or `None`.
- An `Option<usize>` is not a `usize`. To use the number, handle the `None` first, with `match` (later), `if let` or `unwrap_or`.
- `unwrap_or(default)` swaps the `None` for a default. `unwrap()` panics on `None`.
- See it in Lambdaria: `Track`, in `crates/shared/src/content.rs`, is an enum of tracks. `ClientMsg`, in `crates/shared/src/protocol.rs`, has one variant per message, each with its own data.
- See Rust Book ch. 6.
```

```notes
3 = "The type's name comes before the `::`, and the variant after."
6 = "Prefer handling the `None`. `unwrap` trades an error you can see for a panic you find late."
```

## commands.rs

```rust
#[derive(Debug)]
enum Command {
    Stop,
    Turn(i32),
    Walk { steps: u32 },
}

fn position(list: [u32; 4], target: u32) -> Option<usize> {
    for i in 0..4 {
        if list[i] == target {
            return Some(i);
        }
    }
    None
}

fn main() {
    let a = Command::Stop;
    let b = Command::Turn(-90);
    let c = Command::Walk { steps: 3 };
    println!("{a:?} {b:?} {c:?}");
    let found = position([5, 8, 13, 21], 13);
    let missing = position([5, 8, 13, 21], 4);
    println!("{found:?} {missing:?}");
    println!("{}", found.unwrap_or(99) + missing.unwrap_or(99));
}
```

```output
Stop Turn(-90) Walk { steps: 3 }
Some(2) None
101
```

```notes
4 = "A variant with a value, and no field name."
5 = "A variant with a named field."
8 = "The `Option<usize>` tells the caller there may be no answer."
11 = "`Some` carries the index it found."
14 = "With nothing found, the loop ends and the function returns `None`."
25 = "`unwrap_or` gives 2 for `Some(2)` and 99 for `None`."
```

## no_option.rs

```rust
fn position(list: [u32; 4], target: u32) -> Option<usize> {
    for i in 0..4 {
        if list[i] == target {
            return Some(i);
        }
    }
    None
}

fn main() {
    let found = position([5, 8, 13, 21], 13);
    println!("{}", found + 1);
}
```

```output
error[E0369]: cannot add `{integer}` to `Option<usize>`
  --> no_option.rs:12:26
   |
12 |     println!("{}", found + 1);
   |                    ----- ^ - {integer}
   |                    |
   |                    Option<usize>
   |
note: `Option<usize>` does not implement `Add<{integer}>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/option.rs:598:0
   |
   = note: `Option<usize>` is defined in another crate

For more information about this error, try `rustc --explain E0369`.
error: could not compile `no_option` (bin "no_option") due to 1 previous error
```

```notes
12 = "An `Option` cannot be added to a number. The compiler asks you to handle the `None`."
```

## incidente-sem-valor.log

{{quiz:c2-incident-1}}

# match

- `match` compares a value with each pattern, top to bottom, and runs the first arm that fits.
- It is exhaustive: every possible value needs an arm.
- `_` matches anything. On an enum, it hides the variants that come later.

## ideia.md

```md
# match
- `match value { pattern => result, ... }` tests the arms top to bottom and runs the first that matches.
- `match` is exhaustive: if a possible value is missing, the program does not compile.
- A pattern can bind data to names: `Item::Sword { damage }` gives the arm the `damage`.
- A guard, like `Item::Potion(heal) if heal >= 50`, is an extra condition. If it fails, `match` moves on to the next arm.
- `1..=4` matches a range, and `_` matches whatever is left.
- For numbers, `_` is the way, because you cannot list them all.
- For an enum, list every variant. A `_` lets a new variant fall into the old arm with no warning at all.
- See Rust Book ch. 6 and 19.
```

```notes
5 = "The range `1..=4` includes the 4, as in a `for`."
8 = "Without the `_`, the compiler would name the new variant left without an arm. With it, nobody does."
```

## matching.rs

```rust
enum Item {
    Potion(u32),
    Sword { damage: u32 },
    Key,
}

fn price(item: Item) -> u32 {
    match item {
        Item::Potion(heal) if heal >= 50 => 40,
        Item::Potion(heal) => heal / 2,
        Item::Sword { damage } => damage * 3,
        Item::Key => 10,
    }
}

fn bonus(level: u32) -> u32 {
    match level {
        0 => 0,
        1..=4 => 5,
        _ => 10,
    }
}

fn main() {
    println!("{}", price(Item::Potion(80)));
    println!("{}", price(Item::Potion(20)));
    println!("{}", price(Item::Sword { damage: 7 }));
    println!("{}", price(Item::Key));
    println!("{} {} {}", bonus(0), bonus(3), bonus(12));
}
```

```output
40
10
21
10
0 5 10
```

```notes
9 = "The guard: this arm only serves potions of 50 or more."
10 = "If the guard failed, the potion falls into this arm."
11 = "The pattern's `damage` becomes a name in the arm."
19 = "A range of values."
20 = "For numbers, `_` closes the `match`."
```

## forgotten.rs

```rust
enum Item {
    Potion(u32),
    Sword { damage: u32 },
    Key,
}

fn price(item: Item) -> u32 {
    match item {
        Item::Potion(heal) => heal / 2,
        Item::Sword { damage } => damage * 3,
    }
}

fn main() {
    println!("{}", price(Item::Key));
}
```

```output
error[E0004]: non-exhaustive patterns: `Item::Key` not covered
  --> forgotten.rs:8:11
   |
 8 |     match item {
   |           ^^^^ pattern `Item::Key` not covered
   |
note: `Item` defined here
  --> forgotten.rs:1:6
   |
 1 | enum Item {
   |      ^^^^
...
 4 |     Key,
   |     --- not covered
   = note: the matched value is of type `Item`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
10 ~         Item::Sword { damage } => damage * 3,
11 ~         Item::Key => todo!(),
   |

For more information about this error, try `rustc --explain E0004`.
error: could not compile `forgotten` (bin "forgotten") due to 1 previous error
```

```notes
8 = "The arm for `Key` is missing. The compiler names the variant that was left out."
```

## armadilha.rs

{{quiz:c3-trap-1}}

## incidente-curinga.log

{{quiz:c3-incident-1}}

# if let, let else and matches!

- `if let` acts on one pattern and ignores the rest.
- `let ... else` binds the value and leaves the function when the pattern does not match.
- `matches!` answers with a `bool` whether the value fits a pattern.

## ideia.md

```md
# if let, let else and matches!
- `if let Some(x) = value { ... }` runs the block only when the pattern matches. It is a one-arm `match`.
- An `else` is optional and covers everything else.
- `let Some(x) = value else { return ...; };` leaves `x` ready for the rest of the function.
- The `else` block must exit: with `return`, `break`, `continue` or `panic!`.
- `let else` keeps the happy path flat, with no `if` nested in an `if`.
- `matches!(value, pattern)` gives a `bool`. It takes ranges, `|` and a guard: `matches!(n, 6..=10)`.
- These shortcuts do not check that you covered everything. If each variant needs a decision, use `match`.
- See Rust Book ch. 6 and 19.
```

```notes
3 = "If the pattern does not match, the `else` runs."
6 = "Good for a yes-or-no question, like whether the state is one of two."
```

## shortcuts.rs

```rust
enum State {
    Idle,
    Walking(u32),
    Fallen,
}

fn first_even(list: [u32; 4]) -> Option<u32> {
    for n in list {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

fn double_of_even(list: [u32; 4]) -> u32 {
    let Some(even) = first_even(list) else {
        return 0;
    };
    even * 2
}

fn main() {
    if let Some(even) = first_even([3, 7, 10, 12]) {
        println!("even: {even}");
    } else {
        println!("no even");
    }
    println!("{} {}", double_of_even([3, 7, 10, 12]), double_of_even([1, 3, 5, 7]));
    let state = State::Walking(5);
    println!("{}", matches!(state, State::Walking(s) if s > 2));
    println!("{}", matches!(State::Idle, State::Idle | State::Fallen));
    println!("{}", matches!(7, 6..=10));
}
```

```output
even: 10
20 0
true
true
true
```

```notes
17 = "With no even number, the `else` runs and leaves the function with 0."
20 = "From here on, `even` is a plain `u32`."
24 = "Only the `Some` case matters, so `if let` is enough."
31 = "The guard checks the number inside the variant."
32 = "The `|` joins two patterns."
```

# Extra: newtypes and impossible states

- A newtype is a tuple struct with one field. It is a different type, at zero cost.
- Two ids with different types cannot be swapped by mistake.
- An enum with one variant per state leaves no way to write a state that does not exist.

## ideia.md

```md
# Newtypes and impossible states
- `struct RoomId(u32);` is a newtype: inside it is a `u32`, outside it is a type of its own. Read the number with `.0`.
- The compiler refuses a `PlayerId` where a `RoomId` is expected. Two loose `u32` would refuse nothing.
- The runtime cost is zero: the newtype is the same size as the number.
- With a private field and a `new` function that validates, the type also forbids invalid values.
- A struct with `paid: bool` and `shipped: bool` allows `paid = false` with `shipped = true`, a state that does not exist.
- An enum, with one variant per state and the data only that state has, has no way to write the impossible state.
- See it in Lambdaria: `PlayerId(pub u32)`, in `crates/shared/src/protocol.rs`, and `MasterId`, in `crates/shared/src/content.rs`, are newtypes. See Rust Book ch. 5 and 19.
```

```notes
5 = "With two `bool`, four combinations fit the type, and only three really exist."
6 = "What the compiler will not let you write, no test needs to cover."
```

## ids.rs

```rust
#[derive(Debug, Clone, Copy)]
struct RoomId(u32);

#[derive(Debug, Clone, Copy)]
struct PlayerId(u32);

fn invite(room: RoomId, player: PlayerId) -> u32 {
    room.0 * 1000 + player.0
}

fn main() {
    let room = RoomId(7);
    let player = PlayerId(42);
    println!("{room:?} {player:?}");
    println!("{}", invite(room, player));
}
```

```output
RoomId(7) PlayerId(42)
7042
```

```notes
2 = "A tuple struct with one field: the newtype."
8 = "The `.0` reads the number inside."
```

## swapped_ids.rs

```rust
#[derive(Debug, Clone, Copy)]
struct RoomId(u32);

#[derive(Debug, Clone, Copy)]
struct PlayerId(u32);

fn invite(room: RoomId, player: PlayerId) -> u32 {
    room.0 * 1000 + player.0
}

fn main() {
    let room = RoomId(7);
    let player = PlayerId(42);
    println!("{room:?} {player:?}");
    println!("{}", invite(player, room));
}
```

```output
error[E0308]: arguments to this function are incorrect
  --> swapped_ids.rs:15:20
   |
15 |     println!("{}", invite(player, room));
   |                    ^^^^^^ ------  ---- expected `PlayerId`, found `RoomId`
   |                           |
   |                           expected `RoomId`, found `PlayerId`
   |
note: function defined here
  --> swapped_ids.rs:7:4
   |
 7 | fn invite(room: RoomId, player: PlayerId) -> u32 {
   |    ^^^^^^
help: swap these arguments
   |
15 -     println!("{}", invite(player, room));
15 +     println!("{}", invite(room, player));
   |

For more information about this error, try `rustc --explain E0308`.
error: could not compile `swapped_ids` (bin "swapped_ids") due to 1 previous error
```

```notes
15 = "The swapped arguments do not compile. With loose `u32`, they would."
```

## order.rs

```rust
#[derive(Debug)]
enum Order {
    Open,
    Paid { amount: u32 },
    Shipped { amount: u32, code: u32 },
}

fn ship(order: Order, code: u32) -> Order {
    match order {
        Order::Paid { amount } => Order::Shipped { amount, code },
        Order::Open => Order::Open,
        Order::Shipped { amount, code: old } => Order::Shipped { amount, code: old },
    }
}

fn main() {
    let paid = Order::Paid { amount: 80 };
    let open = Order::Open;
    println!("{:?}", ship(paid, 555));
    println!("{:?}", ship(open, 556));
}
```

```output
Shipped { amount: 80, code: 555 }
Open
```

```notes
5 = "The shipping code exists only in this variant. An open order has nowhere to keep it."
11 = "An open order is not shipped: it stays open."
```

## incidente-estado.log

{{quiz:c5-incident-1}}
