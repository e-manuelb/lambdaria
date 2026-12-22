+++
title = "The `?` operator and conversions"
npc = "Master Tito Postal"
hello = [
  "Welcome to the Sorting Office. Every parcel here either reaches its shelf or goes back to the sender with a note, and the belt does the carrying.",
  "Today you learn what the question mark carries back, how errors change labels on the way, and how a program ends when the last parcel is refused.",
]
after = "Good sorting. Every refusal leaves with its label, and nothing is lost on the belt."

[techniques.question-mark-converts-with-from]
name = "`?` converts with `From`"
desc = "Give your error enum one `From` impl per cause, and write `?`: the operator wraps the error on the way out. If the compiler says `?` couldn't convert, a `From` is missing."

[techniques.ok-or-from-option-to-result]
name = "`ok_or` from `Option` to `Result`"
desc = "When a missing value is a failure that deserves a reason, turn the `Option` into a `Result` with `ok_or`, then use `?`. Use `ok()` only when the reason does not matter."

[techniques.main-returns-result]
name = "`main` returns `Result`"
desc = "Let `main` return `Result<(), Box<dyn Error>>`, so that `?` works at the top and a failure ends with `Error:` on stderr and exit code 1, without `unwrap`."
+++

# `?` on `Result`

- `?` after a `Result` gives the `Ok` value, or returns the `Err` from the function at once.
- It replaces a `match` that only passes the error along.
- The function must return a type that can hold the error.

## ideia.md

```md
# `?` on `Result`
- `expr?` on a `Result` means: if it is `Ok(v)`, the value is `v`; if it is `Err(e)`, the whole function returns `Err(e)` right there.
- It is the short form of a `match` whose `Err` arm is `return Err(e)`. The happy path reads from top to bottom, without nesting.
- The function's return type must be able to hold the error. In a function that returns `()`, such as a plain `main`, `?` does not compile.
- Each `?` is a place where the function may end early. Read them as exits.
- The error of the expression and the error in the signature must be the same type, or convertible (chapter 3).
- See Rust Book ch. 9.2.
```

## belt.rs

```rust
use std::num::ParseIntError;

fn parcel_cost(count: &str, rate: &str) -> Result<u32, ParseIntError> {
    let count: u32 = count.trim().parse()?;
    let rate: u32 = rate.trim().parse()?;
    Ok(count * rate)
}

fn main() {
    println!("{:?}", parcel_cost("12", " 3 "));
    println!("{:?}", parcel_cost("twelve", "3"));
    println!("{:?}", parcel_cost("12", ""));
}
```

```output
Ok(36)
Err(ParseIntError { kind: InvalidDigit })
Err(ParseIntError { kind: Empty })
```

```notes
4 = "On `Ok` the `?` gives the number. On `Err` the function returns that error right here."
6 = "The result goes back into an `Ok`, because the function returns a `Result`."
11 = "The first `?` that fails decides the error, and nothing after it runs."
```

## question_in_main.rs

```rust
fn main() {
    let seats: u32 = "40".parse()?;
    println!("{seats}");
}
```

```output
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> question_in_main.rs:2:34
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let seats: u32 = "40".parse()?;
  |                                  ^ cannot use the `?` operator in a function that returns `()`
  |
help: consider adding return type
  |
1 ~ fn main() -> Result<(), Box<dyn std::error::Error>> {
2 |     let seats: u32 = "40".parse()?;
3 |     println!("{seats}");
4 +     Ok(())
  |

For more information about this error, try `rustc --explain E0277`.
error: could not compile `question_in_main` (bin "question_in_main") due to 1 previous error
```

```notes
2 = "`?` may return early, so the function needs a return type that can hold an error. This `main` returns `()`."
```

# `?` on `Option`, and not mixing the two

- `?` on an `Option` gives the value, or returns `None` at once.
- A function that returns `Option` cannot use `?` on a `Result`, nor the reverse.
- Convert on purpose when you must.

## ideia.md

```md
# `?` on `Option`, and not mixing the two
- `?` works on `Option` the same way: `Some(v)` gives `v`, and `None` returns `None` from the function.
- It shines in chains of lookups where each step may find nothing: a row, then a field, then a character.
- One function uses one kind of `?`. In a function that returns `Option`, `?` on a `Result` is an error, and in a function that returns `Result`, so is `?` on an `Option`.
- To cross over, convert on purpose: `ok()` turns a `Result` into an `Option` and drops the reason; `ok_or(reason)` turns an `Option` into a `Result` and adds one.
- Choose by what the caller needs: `None` says that nothing was there, and `Err` says why not.
- See Rust Book ch. 9.2.
```

## desk.rs

```rust
fn second_field(line: &str) -> Option<&str> {
    let field = line.split(';').nth(1)?;
    let trimmed = field.trim();
    if trimmed.is_empty() { None } else { Some(trimmed) }
}

fn initial_of_city(rows: &[&str], index: usize) -> Option<char> {
    let row = rows.get(index)?;
    second_field(row)?.chars().next()
}

fn main() {
    let rows = ["a1; Lima", "a2;", "a3"];
    println!("{:?}", initial_of_city(&rows, 0));
    println!("{:?}", initial_of_city(&rows, 1));
    println!("{:?}", initial_of_city(&rows, 2));
    println!("{:?}", initial_of_city(&rows, 9));
}
```

```output
Some('L')
None
None
None
```

```notes
2 = "On `None`, `?` returns `None` from the function."
8 = "`get` returns an `Option`, so an index past the end ends the function with `None`."
9 = "The same `?` sits in the middle of a chain: the first `None` ends it."
```

## mixed.rs

```rust
fn seat_number(text: &str) -> Option<u32> {
    let n: u32 = text.parse()?;
    Some(n)
}

fn main() {
    println!("{:?}", seat_number("7"));
}
```

```output
error[E0277]: the `?` operator can only be used on `Option`s, not `Result`s, in a function that returns `Option`
 --> mixed.rs:2:30
  |
1 | fn seat_number(text: &str) -> Option<u32> {
  | ----------------------------------------- this function returns an `Option`
2 |     let n: u32 = text.parse()?;
  |                              ^ use `.ok()?` if you want to discard the `Result<!, _>` error information

For more information about this error, try `rustc --explain E0277`.
error: could not compile `mixed` (bin "mixed") due to 1 previous error
```

```notes
2 = "The function returns an `Option`, but `parse` gives a `Result`. The two kinds of `?` do not mix."
```

## incidente-porta-sumida.log

{{quiz:c2-incident-1}}

# Error conversion through `From`

- `?` converts the error with `From` before it returns.
- One error enum can hold many causes.
- A missing `From` is a compile error.

## ideia.md

```md
# Error conversion through `From`
- A function often calls code with different error types: a parse, a file, one of its own rules. Its signature has room for one.
- The answer is an enum of your own, with one case per cause, such as `BadNumber(ParseIntError)` and `TooHeavy(u32)`.
- `impl From<ParseIntError> for DispatchError` says how to wrap a cause. The `?` operator calls `From::from` on the error before it returns, so no `map_err` is needed.
- Without the `From`, the build stops: the compiler says that `?` couldn't convert the error.
- Implement `Display` for the enum, so that `{err}` prints a sentence for people.
- See it in Lambdaria: `impl From<serde_json::Error> for AtlasError` in `crates/content/src/error.rs` lets the Atlas code write `?` after a JSON read.
- See Rust Book ch. 9.2.
```

## from_conv.rs

```rust
use std::fmt;
use std::num::ParseIntError;

enum DispatchError {
    BadNumber(ParseIntError),
    TooHeavy(u32),
}

impl From<ParseIntError> for DispatchError {
    fn from(err: ParseIntError) -> DispatchError {
        DispatchError::BadNumber(err)
    }
}

impl fmt::Display for DispatchError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DispatchError::BadNumber(err) => write!(f, "weight is not a number: {err}"),
            DispatchError::TooHeavy(kg) => write!(f, "{kg} kg is over the 30 kg limit"),
        }
    }
}

fn check_weight(text: &str) -> Result<u32, DispatchError> {
    let kg: u32 = text.trim().parse()?;
    if kg > 30 {
        return Err(DispatchError::TooHeavy(kg));
    }
    Ok(kg)
}

fn main() {
    for text in ["12", "45", "heavy"] {
        match check_weight(text) {
            Ok(kg) => println!("accepted {kg} kg"),
            Err(err) => println!("rejected: {err}"),
        }
    }
}
```

```output
accepted 12 kg
rejected: 45 kg is over the 30 kg limit
rejected: weight is not a number: invalid digit found in string
```

```notes
9 = "This `From` says how a `ParseIntError` becomes a `DispatchError`."
25 = "The `?` calls that `From` on the error, so a parse failure comes out as a `DispatchError`."
```

## no_from.rs

```rust
use std::num::ParseIntError;

enum DispatchError {
    BadNumber(ParseIntError),
    TooHeavy(u32),
}

fn check_weight(text: &str) -> Result<u32, DispatchError> {
    let kg = text.trim().parse::<u32>()?;
    if kg > 30 {
        return Err(DispatchError::TooHeavy(kg));
    }
    Ok(kg)
}

fn main() {
    if let Err(DispatchError::BadNumber(_)) = check_weight("x") {
        println!("bad");
    }
}
```

```output
error[E0277]: `?` couldn't convert the error to `DispatchError`
 --> no_from.rs:9:40
  |
8 | fn check_weight(text: &str) -> Result<u32, DispatchError> {
  |                                -------------------------- expected `DispatchError` because of this
9 |     let kg = text.trim().parse::<u32>()?;
  |                          --------------^ the trait `From<ParseIntError>` is not implemented for `DispatchError`
  |                          |
  |                          this can't be annotated with `?` because it has type `Result<_, ParseIntError>`
  |
note: `DispatchError` needs to implement `From<ParseIntError>`
 --> no_from.rs:3:1
  |
3 | enum DispatchError {
  | ^^^^^^^^^^^^^^^^^^
  = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait

For more information about this error, try `rustc --explain E0277`.
error: could not compile `no_from` (bin "no_from") due to 1 previous error
```

```notes
9 = "No `From<ParseIntError>` exists for `DispatchError`, so `?` cannot convert the parse error."
```

# `Box<dyn Error>` and `main` returning `Result`

- `Box<dyn Error>` holds any error, for code that does not need to tell causes apart.
- `main` may return a `Result`.
- On `Err`, the program prints the error and exits with code 1.

## ideia.md

```md
# `Box<dyn Error>` and `main` returning `Result`
- `Box<dyn Error>` is a box that can hold any type that implements `Error`. A function returning `Result<T, Box<dyn Error>>` can use `?` on a parse, a file read or its own failure, with no enum.
- A text becomes a boxed error with `.into()`: `Err("...".into())`. Any real error converts through a `From` that the standard library already wrote.
- The price: the caller no longer sees the cause as a type, only its message. Use it in applications and quick tools; a library should keep an enum of its own (next master: `rust-error-types`).
- `main` may return `Result<(), Box<dyn Error>>`. If it returns `Err`, the program writes `Error:` and the `Debug` text of the error on stderr, and exits with code 1. On `Ok(())` the code is 0.
- That ends a program without `unwrap`, with a code that a script can read. For another code, return `ExitCode`.
- See Rust Book ch. 9.2.
```

## boxed.rs

```rust
use std::error::Error;

fn load_limit(text: &str) -> Result<u32, Box<dyn Error>> {
    let limit: u32 = text.trim().parse()?;
    if limit == 0 {
        return Err("a limit of zero blocks every parcel".into());
    }
    Ok(limit)
}

fn main() {
    for text in ["25", "0", "many"] {
        match load_limit(text) {
            Ok(limit) => println!("limit {limit}"),
            Err(err) => println!("cannot use '{text}': {err}"),
        }
    }
}
```

```output
limit 25
cannot use '0': a limit of zero blocks every parcel
cannot use 'many': invalid digit found in string
```

```notes
3 = "The error side is a box that can hold any error."
4 = "`parse` gives a `ParseIntError`, and `?` boxes it on the way out."
6 = "A text turns into a boxed error with `.into()`."
```

## main_result.rs

```rust
use std::error::Error;

fn parse_pair(text: &str) -> Result<(u32, u32), Box<dyn Error>> {
    let Some((left, right)) = text.split_once('x') else {
        return Err("expected two sizes joined by x".into());
    };
    Ok((left.trim().parse()?, right.trim().parse()?))
}

fn main() -> Result<(), Box<dyn Error>> {
    let (width, height) = parse_pair("30 x 20")?;
    println!("box area {}", width * height);
    println!("{}", parse_pair("30 20").unwrap_err());
    Ok(())
}
```

```output
box area 600
expected two sizes joined by x
```

```notes
10 = "`main` may return a `Result`. An `Err` out of it prints `Error:` and the error on stderr, and exits with code 1."
11 = "This `?` would end `main` with the error, with no `unwrap`."
```

## incidente-so-parse.log

{{quiz:c4-incident-1}}

# Extra: `map_err`, `ok_or`, `and_then` and `unwrap_or_else`

- Small methods reshape a `Result` without a `match`.
- `map_err` is where context is added.
- A bare `?` may return an error that does not say where it came from.

## ideia.md

```md
# Extra: `map_err`, `ok_or`, `and_then` and `unwrap_or_else`
- `map_err(f)` changes the error and keeps the value. It is where you add context: which field, which file.
- `ok_or(reason)` turns an `Option` into a `Result`: `Some(v)` becomes `Ok(v)`, and `None` becomes `Err(reason)`. `ok_or_else(|| ...)` builds the reason only when it is needed.
- `and_then(f)` runs `f` on the `Ok` value, where `f` itself returns a `Result`: it chains steps that may fail. `map` is for a step that cannot fail.
- `unwrap_or_else(f)` gives the value, or calls `f` with the error to build a fallback.
- Use `?` for a sequence of statements, and these methods inside one expression.
- The `?` forwards the error as it is. A bare parse message does not name the field that failed, so add the field with `map_err` before the `?`.
- See Rust Book ch. 9.2.
```

## combinators.rs

```rust
fn parse_size(text: &str) -> Result<u32, String> {
    text.trim()
        .parse::<u32>()
        .map_err(|err| format!("size '{text}': {err}"))
}

fn find_rate(table: &[(&str, u32)], zone: &str) -> Result<u32, String> {
    table
        .iter()
        .find(|(name, _)| *name == zone)
        .map(|(_, rate)| *rate)
        .ok_or(format!("no rate for zone {zone}"))
}

fn main() {
    let table = [("north", 5), ("south", 7)];
    println!("{:?}", parse_size("14"));
    println!("{:?}", parse_size("big"));
    println!("{:?}", find_rate(&table, "south"));
    println!("{:?}", find_rate(&table, "east"));
    let total = parse_size("21").and_then(|n| find_rate(&table, "north").map(|r| n * r));
    println!("{total:?}");
    let fallback = parse_size("x").unwrap_or_else(|why| why.len() as u32);
    println!("{fallback}");
}
```

```output
Ok(14)
Err("size 'big': invalid digit found in string")
Ok(7)
Err("no rate for zone east")
Ok(105)
39
```

```notes
4 = "`map_err` keeps the value and rewrites the error, here to say which text failed."
12 = "`ok_or` turns the `None` of `find` into an `Err` with a reason."
21 = "`and_then` runs the next step only on `Ok`, and that step returns a `Result` too."
23 = "`unwrap_or_else` builds a fallback from the error instead of panicking."
```

## armadilha.rs

{{quiz:c5-trap-1}}

## incidente-estoque-nao-compila.log

{{quiz:c5-incident-1}}
