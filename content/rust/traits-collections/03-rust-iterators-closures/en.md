+++
title = "Iterators and closures"
npc = "Master Dalva Esteira"
hello = [
  "Welcome to the Conveyor Hall. Here nothing moves until someone pulls the belt, and every item crosses each station before the next one starts.",
  "Today you write small functions on the spot, walk a collection one item at a time, chain adapters, and let collect fold the result into the shape you want.",
]
after = "Belt stopped, shelves full. You know a chain does nothing until something pulls it, and what to ask for at the end."

[techniques.give-every-chain-a-consumer]
name = "Give every chain a consumer"
desc = "End an iterator chain with a consumer such as `collect`, `sum`, `count` or a `for` loop. Adapters like `map` and `filter` only describe work, so a chain with no consumer runs nothing, and the compiler warns about it."

[techniques.collect-into-result-to-keep-errors]
name = "Collect into `Result` to keep errors"
desc = "When each step can fail, collect into `Result<Vec<_>, _>`: you get every value, or the first error. Do not drop failures with `filter_map(|r| r.ok())` unless losing them is the point."

[techniques.move-when-the-closure-outlives]
name = "`move` when the closure outlives its scope"
desc = "A closure that is returned, stored or sent to a thread cannot borrow locals that will be gone. Write `move` so it owns what it uses. For a parameter, ask for the loosest bound that works: `FnOnce`, then `FnMut`, then `Fn`."
+++

# Closures and captures

- A closure is a small function written on the spot, `|x| x + 1`.
- It can use variables of the scope around it: it captures them.
- `Fn`, `FnMut` and `FnOnce` say how it uses them.

## ideia.md

```md
# Closures and captures
- A closure is a function without a name: `|price| price + fee`.
- It can use variables from the scope around it, and captures each the lightest way that works: shared borrow to read, mutable borrow to change, move to consume.
- `move` before the bars moves every capture in. A closure that is returned, stored or sent to a thread needs it, because the locals it borrowed would be gone.
- `Fn` only reads its captures, so it runs any number of times. `FnMut` may change them, and still runs many times. `FnOnce` consumes something, so it runs once.
- A closure that consumes nothing is also `FnMut`; one that changes nothing is also `Fn`. Ask for the loosest bound: `impl FnOnce` accepts the most closures, `impl Fn` the fewest.
- See it in Lambdaria: `run` in `crates/content/src/run/mod.rs` takes `on_result: impl FnMut(&Example, &Verdict)` and calls it after each example.
- See Rust Book ch. 13.1.
```

## market_fee.rs

```rust
fn apply_twice(value: i32, step: impl Fn(i32) -> i32) -> i32 {
    step(step(value))
}

fn repeat(times: u32, mut action: impl FnMut()) {
    for _ in 0..times {
        action();
    }
}

fn finish(action: impl FnOnce() -> String) -> String {
    action()
}

fn make_adder(extra: i32) -> impl Fn(i32) -> i32 {
    move |n| n + extra
}

fn main() {
    let fee = 3;
    println!("{}", apply_twice(10, |price| price + fee));
    let mut sold = 0;
    repeat(4, || sold += 5);
    println!("{sold}");
    let ticket = String::from("stall 12");
    println!("{}", finish(move || ticket + " closed"));
    let add_fee = make_adder(7);
    println!("{} {}", add_fee(1), add_fee(2));
}
```

```output
16
20
stall 12 closed
8 9
```

```notes
1 = "`Fn` only reads, so `step` can be called twice."
5 = "`FnMut` may change its captures, so the parameter is `mut`."
11 = "`FnOnce` runs once: it may consume its captures."
16 = "`move` gives `extra` to the closure, which outlives this function."
```

## called_twice.rs

```rust
fn main() {
    let note = String::from("sold out");
    let announce = move || note;
    println!("{}", announce());
    println!("{}", announce());
}
```

```output
error[E0382]: use of moved value: `announce`
 --> called_twice.rs:5:20
  |
4 |     println!("{}", announce());
  |                    ---------- `announce` moved due to this call
5 |     println!("{}", announce());
  |                    ^^^^^^^^ value used here after move
  |
note: closure cannot be invoked more than once because it moves the variable `note` out of its environment
 --> called_twice.rs:3:28
  |
3 |     let announce = move || note;
  |                            ^^^^
note: this value implements `FnOnce`, which causes it to be moved when called
 --> called_twice.rs:4:20
  |
4 |     println!("{}", announce());
  |                    ^^^^^^^^

For more information about this error, try `rustc --explain E0382`.
error: could not compile `called_twice` (bin "called_twice") due to 1 previous error
```

```notes
3 = "Returning `note` moves it out, so this closure is only `FnOnce`."
5 = "A second call needs a `note` that is already gone."
```

## incidente-closure-emprestada.log

{{quiz:c1-incident-1}}

# The `Iterator` trait and laziness

- An iterator hands out one item per `next` call, then `None`.
- `iter`, `iter_mut` and `into_iter` borrow, change or consume a collection.
- Adapters are lazy: nothing runs until a consumer pulls.

## ideia.md

```md
# The `Iterator` trait and laziness
- An iterator is any type with `next(&mut self) -> Option<Self::Item>`: `Some(item)` while items remain, then `None`. A `for` loop calls `next` until it gets `None`.
- A collection gives three iterators: `iter()` yields `&T`, `iter_mut()` yields `&mut T`, and `into_iter()` yields `T` and consumes the collection.
- Iterators are used up. Once `next` has said `None`, ask the collection for a new one.
- Adapters such as `map` and `filter` are lazy: they build a new iterator that remembers the closure, and do no work.
- Work starts when a consumer, such as `collect`, `sum` or `for`, pulls items. Each item crosses the whole chain before the next one starts, so `take(2)` can stop the chain early, even on an endless range such as `1..`.
- A chain that is never consumed does nothing, and the compiler warns about it. A `map` with side effects, such as printing, is not a loop: use `for` or `for_each` for those.
- See Rust Book ch. 13.2.
```

## lamps.rs

```rust
fn main() {
    let lamps = vec!["red", "green", "blue"];
    let mut walker = lamps.iter();
    println!("{:?}", walker.next());
    println!("{:?}", walker.next());
    println!("{:?}", walker.next());
    println!("{:?}", walker.next());

    let mut power = vec![1, 2, 3];
    for level in power.iter_mut() {
        *level *= 10;
    }
    println!("{power:?}");
    let total: i32 = power.into_iter().sum();
    println!("{total}");
}
```

```output
Some("red")
Some("green")
Some("blue")
None
[10, 20, 30]
60
```

```notes
3 = "`iter()` borrows the items. `walker` is `mut` because each `next` advances it."
7 = "Past the last item, `next` gives `None`."
10 = "`iter_mut` yields `&mut i32`, so `*level` changes the item in place."
14 = "`into_iter` consumes `power`: it cannot be used after this line."
```

## lazy_order.rs

```rust
fn main() {
    let numbers = [3, 5, 6, 8, 9];
    let chain = numbers
        .iter()
        .map(|n| {
            println!("map {n}");
            n * 2
        })
        .filter(|n| {
            println!("filter {n}");
            n % 3 != 0
        });
    println!("built");
    let firsts: Vec<i32> = chain.take(2).collect();
    println!("{firsts:?}");
    let squares: Vec<u64> = (1..).map(|n| n * n).take(4).collect();
    println!("{squares:?}");
}
```

```output
built
map 3
filter 6
map 5
filter 10
map 6
filter 12
map 8
filter 16
[10, 16]
[1, 4, 9, 16]
```

```notes
13 = "Nothing has run yet: building the chain only describes the work."
14 = "`collect` pulls. Each item crosses `map` and `filter` before the next starts, and `take(2)` stops at two results, so 9 is never read."
16 = "`1..` never ends, yet `take(4)` finishes the chain: nothing runs ahead of what is pulled."
```

## armadilha.rs

{{quiz:c2-trap-1}}

# Adapters and consumers

- An adapter turns an iterator into another one, lazily: `map`, `filter`, `zip`.
- A consumer runs the chain and returns a result: `sum`, `count`, `fold`, `find`.
- Some consumers stop at the first answer.

## ideia.md

```md
# Adapters and consumers
- An adapter takes an iterator and returns another, lazily: `map`, `filter`, `enumerate`, `zip`, `skip`, `take`, `rev`, `chain`, `flat_map`.
- A consumer pulls the items and ends the chain: `sum`, `count`, `max`, `fold`, `collect`, `for_each`.
- `iter()` yields references, so a closure may see `&&i32` in `filter` and `&i32` in `map`. A pattern such as `|&&n|` unwraps them, and `.copied()` first turns the items into plain values.
- `fold(start, |acc, item| ...)` is the general consumer: `sum` and `count` are special cases of it.
- `any`, `all`, `find` and `position` stop at the first item that settles the answer, so they never read the rest.
- `sum` and `product` must know the result type: write `let total: i32 = ...` or `.sum::<i32>()`. Without one, the build fails with "type annotations needed".
- See it in Lambdaria: `unique_ids` in `crates/content/src/check.rs` chains `flat_map` over tracks and islands, then `map` into `(id, path)` pairs that `duplicates` consumes.
- See Rust Book ch. 13.2.
```

## adapters.rs

```rust
fn main() {
    let stock = [("apples", 12), ("pears", 0), ("plums", 9), ("figs", 4)];

    let in_stock: Vec<&str> = stock
        .iter()
        .filter(|(_, count)| *count > 0)
        .map(|(name, _)| *name)
        .collect();
    println!("{in_stock:?}");

    for (place, (name, _)) in stock.iter().enumerate().skip(1).take(2) {
        println!("{place}: {name}");
    }

    let names = ["tea", "jam", "rye"];
    let prices = [3, 8, 5];
    let labels: Vec<String> = names
        .iter()
        .zip(prices.iter())
        .map(|(n, p)| format!("{n}={p}"))
        .collect();
    println!("{labels:?}");

    let backwards: Vec<i32> = prices.iter().rev().copied().collect();
    println!("{backwards:?}");
    let both: Vec<i32> = prices.iter().copied().chain([100, 200]).collect();
    println!("{both:?}");
    let letters: Vec<char> = names.iter().flat_map(|w| w.chars().take(2)).collect();
    println!("{letters:?}");
}
```

```output
["apples", "plums", "figs"]
1: pears
2: plums
["tea=3", "jam=8", "rye=5"]
[5, 8, 3]
[3, 8, 5, 100, 200]
['t', 'e', 'j', 'a', 'r', 'y']
```

```notes
6 = "`filter` sees `&&(&str, i32)`: the pattern reaches `count` through both references."
11 = "`enumerate` pairs each item with its place; `skip` and `take` cut a window."
19 = "`zip` walks two iterators together and stops at the shorter one."
24 = "`rev` walks from the end, and `copied` turns `&i32` into `i32`."
26 = "`chain` joins a second sequence after the first."
28 = "`flat_map` makes an iterator from each item and flattens them into one."
```

## consumers.rs

```rust
fn main() {
    let sales = [14, 3, 22, 9, 22, 5];
    let total: i32 = sales.iter().sum();
    let big = sales.iter().filter(|&&s| s >= 10).count();
    let best = sales.iter().max();
    let first_big = sales.iter().position(|&s| s > 20);
    let any_zero = sales.iter().any(|&s| s == 0);
    let all_open = sales.iter().all(|&s| s > 0);
    let first_odd = sales.iter().find(|&&s| s % 2 == 1);
    let doubled = sales.iter().fold(0, |acc, s| acc + s * 2);
    println!("{total} {big} {best:?} {first_big:?}");
    println!("{any_zero} {all_open} {first_odd:?} {doubled}");

    let mut looks = 0;
    let first_small = sales
        .iter()
        .inspect(|_| looks += 1)
        .position(|&s| s < 5);
    println!("{first_small:?} after {looks} looks");
}
```

```output
75 3 Some(22) Some(2)
false true Some(3) 150
Some(1) after 2 looks
```

```notes
3 = "`sum` needs the result type: here the annotation on `total` gives it."
10 = "`fold` carries an accumulator through the items: the general consumer."
17 = "`inspect` looks at each item as it passes, without changing it."
18 = "`position` stops at the first match, so only two items are looked at."
```

## sum_without_type.rs

```rust
fn main() {
    let sales = [14, 3, 22];
    let total = sales.iter().sum();
    println!("{}", total);
}
```

```output
error[E0283]: type annotations needed
 --> sum_without_type.rs:3:9
  |
3 |     let total = sales.iter().sum();
  |         ^^^^^                --- type must be known at this point
  |
  = note: the type must implement `Sum<&i32>`
  = help: the following types implement trait `Sum<A>`:
            `Duration` implements `Sum<&'a Duration>`
            `Duration` implements `Sum`
            `Option<T>` implements `Sum<Option<U>>`
            `Result<T, E>` implements `Sum<Result<U, E>>`
            `Saturating<u128>` implements `Sum<&'a Saturating<u128>>`
            `Saturating<u128>` implements `Sum`
            `Saturating<u16>` implements `Sum<&'a Saturating<u16>>`
            `Saturating<u16>` implements `Sum`
          and 88 others
note: required by a bound in `std::iter::Iterator::sum`
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:3675:4
help: consider giving `total` an explicit type
  |
3 |     let total: /* Type */ = sales.iter().sum();
  |              ++++++++++++

For more information about this error, try `rustc --explain E0283`.
error: could not compile `sum_without_type` (bin "sum_without_type") due to 1 previous error
```

```notes
3 = "Nothing says which type `sum` should build, so the compiler asks. `let total: i32` fixes it."
```

## incidente-pares-trocados.log

{{quiz:c3-incident-1}}

# `collect` into `Vec`, `HashMap`, `String` and `Result`

- `collect` builds a collection from the items, and the target type decides which.
- Pairs make a `HashMap`, and chars or strings make a `String`.
- An iterator of `Result`s collects into one `Result` that keeps the first error.

## ideia.md

```md
# `collect` into `Vec`, `HashMap`, `String` and `Result`
- `collect()` builds a collection from an iterator, and the type you ask for picks which one: `let v: Vec<_> = ...` or `collect::<Vec<_>>()`. Without a type, the build fails with E0282.
- Items `(key, value)` collect into a `HashMap`; a later duplicate key overwrites the earlier one. `char`s, `&str`s and `String`s collect into a `String`.
- An iterator of `Result<T, E>` collects into `Result<Vec<T>, E>`: `Ok` with every value, or the first `Err`, and it stops reading there. `Option<Vec<T>>` works the same way.
- `partition` splits one iterator into two collections with a test, so you keep both the good items and the bad ones.
- Dropping errors with `filter_map(|r| r.ok())` or `flatten()` on `Result`s shows no error at all: the run ends with fewer items and nobody notices. Collect into `Result` or `partition`, and decide what to do with the failures.
- See Rust Book ch. 13.2.
```

## collect_into.rs

```rust
use std::collections::HashMap;

fn main() {
    let words = ["kiwi", "fig", "lime"];
    let lengths: Vec<usize> = words.iter().map(|w| w.len()).collect();
    println!("{lengths:?}");
    let by_word: HashMap<&str, usize> = words.iter().map(|w| (*w, w.len())).collect();
    println!("{}", by_word["lime"]);
    let initials: String = words.iter().filter_map(|w| w.chars().next()).collect();
    println!("{initials}");
    let shouted: String = words.iter().map(|w| w.to_uppercase()).collect();
    println!("{shouted}");

    let good: Result<Vec<u32>, _> = ["7", "12", "30"].iter().map(|t| t.parse::<u32>()).collect();
    println!("{good:?}");
    let bad: Result<Vec<u32>, _> = ["7", "x", "30", "y"].iter().map(|t| t.parse::<u32>()).collect();
    println!("{bad:?}");
    let firsts: Option<Vec<char>> = ["a", "", "c"].iter().map(|t| t.chars().next()).collect();
    println!("{firsts:?}");

    let (even, odd): (Vec<i32>, Vec<i32>) = (1..=6).partition(|n| n % 2 == 0);
    println!("{even:?} {odd:?}");
}
```

```output
[4, 3, 4]
4
kfl
KIWIFIGLIME
Ok([7, 12, 30])
Err(ParseIntError { kind: InvalidDigit })
None
[2, 4, 6] [1, 3, 5]
```

```notes
5 = "The annotation on the variable tells `collect` to build a `Vec`."
7 = "`(key, value)` pairs collect into a `HashMap`."
9 = "`char`s collect into a `String`."
14 = "`Result<Vec<u32>, _>`: `Ok` with every number, since all parsed."
16 = "One bad item gives the first `Err`, and `collect` stops there: `y` is never parsed."
18 = "`Option<Vec<char>>` works the same way: the empty text gives `None` for the whole."
21 = "`partition` fills two collections: items that pass the test and items that do not."
```

## collect_without_type.rs

```rust
fn main() {
    let words = "red green blue".split(' ');
    let owned = words.map(String::from).collect();
    println!("{}", owned.len());
}
```

```output
error[E0282]: type annotations needed
 --> collect_without_type.rs:3:9
  |
3 |     let owned = words.map(String::from).collect();
  |         ^^^^^
4 |     println!("{}", owned.len());
  |                    ----- type must be known at this point
  |
help: consider giving `owned` an explicit type
  |
3 |     let owned: Vec<_> = words.map(String::from).collect();
  |              ++++++++

For more information about this error, try `rustc --explain E0282`.
error: could not compile `collect_without_type` (bin "collect_without_type") due to 1 previous error
```

```notes
3 = "`collect` can build many collections, and nothing here picks one. `let owned: Vec<String>` would."
```

## incidente-erros-engolidos.log

{{quiz:c4-incident-1}}

# Extra: implementing `Iterator`, and iterators vs loops

- Write `next` and your type is an `Iterator`, with every adapter included.
- A `for` loop is `into_iter` plus `next`, repeated.
- Chains and loops compile to the same kind of code: choose by clarity.

## ideia.md

```md
# Extra: implementing `Iterator`, and iterators vs loops
- To make your own iterator, write a struct that holds the state, set `type Item`, and write `next`. Return `None` to end.
- That is all: `map`, `filter`, `take`, `sum` and the rest are default methods built on `next`, so your type gets them for free.
- `for x in thing` calls `thing.into_iter()` and then `next` until `None`. Any type that implements `IntoIterator` can sit in a `for` loop.
- A chain and a loop that do the same job usually compile to the same machine code, so iterators cost nothing extra. The choice is about reading: a chain says what the data goes through; a loop says how, step by step.
- Reach for a chain to filter, transform and collect. Reach for a loop when the body leaves early, or updates more than one variable.
- See Rust Book ch. 13.4.
```

## powers.rs

```rust
struct Powers {
    current: Option<u64>,
    base: u64,
}

impl Powers {
    fn of(base: u64) -> Powers {
        Powers { current: Some(1), base }
    }
}

impl Iterator for Powers {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let now = self.current?;
        self.current = now.checked_mul(self.base);
        Some(now)
    }
}

fn main() {
    let all: Vec<u64> = Powers::of(10_000).collect();
    println!("{all:?}");
    println!("{}", Powers::of(10_000).count());
    let spaced: Vec<u64> = Powers::of(2).skip(60).step_by(2).collect();
    println!("{spaced:?}");
    let small: u64 = Powers::of(3).take_while(|&p| p < 100).map(|p| p + 1).sum();
    println!("{small}");
}
```

```output
[1, 10000, 100000000, 1000000000000, 10000000000000000]
5
[1152921504606846976, 4611686018427387904]
126
```

```notes
1 = "The state of the walk lives in the struct."
12 = "Implementing `Iterator` means setting `Item` and writing `next`."
16 = "`?` on an `Option` returns `None` early: once `current` is `None`, the walk is over."
17 = "`checked_mul` gives `None` on overflow, which ends the sequence after 10^16."
23 = "`collect`, `count`, `skip`, `step_by`, `take_while` and `sum` are not written here: they come with `Iterator`."
```

## loop_or_chain.rs

```rust
fn chain_way(prices: &[u32]) -> u32 {
    prices.iter().filter(|&&p| p % 2 == 0).map(|&p| p * p).sum()
}

fn loop_way(prices: &[u32]) -> u32 {
    let mut total = 0;
    for &p in prices {
        if p % 2 == 0 {
            total += p * p;
        }
    }
    total
}

fn by_hand(prices: &[u32]) -> u32 {
    let mut walker = prices.iter();
    let mut total = 0;
    while let Some(&p) = walker.next() {
        if p % 2 == 0 {
            total += p * p;
        }
    }
    total
}

fn within_budget(prices: &[u32], budget: u32) -> (usize, u32) {
    let mut bought = 0;
    let mut spent = 0;
    for &p in prices {
        if spent + p > budget {
            break;
        }
        spent += p;
        bought += 1;
    }
    (bought, spent)
}

fn main() {
    let prices = [4, 7, 10, 3, 6];
    println!("{} {} {}", chain_way(&prices), loop_way(&prices), by_hand(&prices));
    println!("{:?}", within_budget(&prices, 22));
}
```

```output
152 152 152
(3, 21)
```

```notes
2 = "A chain: filter the evens, square them, add them up."
7 = "The same job as a `for` loop with one variable to update."
18 = "What `for` does under the hood: ask for an iterator, then call `next` until `None`."
29 = "Two variables and an early `break`: a loop reads better than a chain here."
```
