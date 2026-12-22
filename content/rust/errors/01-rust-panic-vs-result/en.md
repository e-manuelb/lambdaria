+++
title = "Panic or Result"
npc = "Master Rita Siren"
hello = [
  "Welcome to the Alarm Tower. Here every fault gets one of two answers: a siren that stops the whole building, or a note on the ledger that someone will read.",
  "Today you learn what a panic does, what a Result carries, where unwrap is safe, and how a program tells the shell whether it worked.",
]
after = "The siren is for bugs, the ledger is for the world. You know which one to reach for, and what number to leave at the door."

[techniques.panic-on-bugs-result-on-failures]
name = "Panic on bugs, `Result` on failures"
desc = "If the caller broke a rule the code states, stop with `assert!` or `panic!`. If the world can fail on a good day, with a missing file or a bad form, return a `Result`."

[techniques.expect-with-a-reason]
name = "`expect` with a reason"
desc = "Where a failure truly cannot happen, or should stop start-up, use `expect(\"...\")` and write the assumption in the message. Never `unwrap` a value that came from outside."

[techniques.exit-with-a-code]
name = "Exit with a code"
desc = "Let `main` return `ExitCode`: print the reason to stderr and leave a nonzero number, so a script or a CI job can tell that the run failed."
+++

# `panic!`, unwinding and exit code 101

- A panic means the program found a bug and cannot go on.
- It prints a message, unwinds the stack running every `Drop`, and ends the thread.
- A panic in `main` ends the process with exit code 101.

## ideia.md

```md
# `panic!`, unwinding and exit code 101
- A panic is a program saying that it cannot continue: a bug was found, or an assumption broke.
- `panic!("...")` takes a format string, like `println!`. The runtime prints the message and the place to stderr, then starts unwinding.
- Unwinding walks back up the stack and runs the `Drop` of every value on the way, so files close and locks are released. Then the thread ends.
- A panic on the main thread ends the process with exit code 101. A script that checks the code sees 101, not 0.
- Many ordinary operations panic when their rule is broken: indexing past the end, dividing by zero, an integer overflow in a debug build.
- The `note: run with RUST_BACKTRACE=1` line says how to see the chain of calls. The message above it already names the file, line and column.
- See Rust Book ch. 9.1.
```

```panel
kind = "flow"
title = "What a panic does"
steps = ["the message and the place go to stderr", "unwinding runs each `Drop`", "the thread ends", "the process exits with 101"]
```

## alarm.rs

```rust
struct Panel {
    zone: &'static str,
}

impl Drop for Panel {
    fn drop(&mut self) {
        eprintln!("panel {} powered off", self.zone);
    }
}

fn check_pressure(reading: u32) -> u32 {
    if reading > 120 {
        panic!("pressure {reading} is above the limit of 120");
    }
    reading
}

fn main() {
    let _east = Panel { zone: "east" };
    println!("tower opened");
    let first = check_pressure(90);
    println!("first reading: {first}");
    let second = check_pressure(150);
    println!("second reading: {second}");
}
```

```output
tower opened
first reading: 90

thread 'main' panicked at alarm.rs:13:9:
pressure 150 is above the limit of 120
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
panel east powered off
```

```notes
7 = "Unwinding runs this when the panic leaves `main`: the panel is dropped after the message."
13 = "`panic!` takes a format string like `println!`. It stops the thread and prints the message and the place."
19 = "The leading underscore keeps the value alive until the end of `main`, so its `Drop` still runs."
23 = "The panic happens here, so line 24 never runs."
```

## bounds.rs

```rust
fn main() {
    let shifts = vec!["day", "night", "dawn"];
    let wanted = shifts.len() + 2;
    println!("shifts: {}", shifts.len());
    println!("shift {wanted}: {}", shifts[wanted]);
}
```

```output
shifts: 3

thread 'main' panicked at bounds.rs:5:42:
index out of bounds: the len is 3 but the index is 5
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
5 = "Indexing a `Vec` past its end panics. The message gives the length and the index that was asked for."
```

# `Result<T, E>` and `match`

- A `Result` is either `Ok(value)` or `Err(reason)`.
- The signature tells the caller that the function can fail.
- `match` must cover both cases, or the program does not build.

## ideia.md

```md
# `Result<T, E>` and `match`
- `Result<T, E>` is an enum with two cases: `Ok(T)` holds the value, `Err(E)` holds the reason. A function that can fail says so in its return type.
- The caller cannot reach the value without looking at the case. A `match` that forgets `Err` is a compile error.
- `E` can be any type. A `String` is enough to start; later lessons design better ones.
- Inside the function, `return Err(...)` leaves early. The `?` operator, in the next master, shortens that.
- Small methods read a `Result` without a full `match`: `is_ok`, `is_err`, `unwrap_or`, `map`.
- A returned `Result` that nobody reads raises a compiler warning, because `Result` is marked `must_use`.
- See Rust Book ch. 9.2.
```

## ledger.rs

```rust
fn seats_left(sold: &str, capacity: u32) -> Result<u32, String> {
    let sold: u32 = match sold.trim().parse() {
        Ok(n) => n,
        Err(_) => return Err(format!("'{sold}' is not a number")),
    };
    if sold > capacity {
        Err(format!("{sold} sold, but only {capacity} seats"))
    } else {
        Ok(capacity - sold)
    }
}

fn main() {
    for input in ["120", " 40 ", "forty", "300"] {
        match seats_left(input, 200) {
            Ok(left) => println!("{left} seats left"),
            Err(why) => println!("refused: {why}"),
        }
    }
}
```

```output
80 seats left
160 seats left
refused: 'forty' is not a number
refused: 300 sold, but only 200 seats
```

```notes
1 = "The signature says it all: a number of seats, or a text that explains the refusal."
4 = "`return` leaves the function early with an `Err`."
15 = "`match` names both cases, `Ok` and `Err`, so no failure is skipped by accident."
```

## missing_arm.rs

```rust
fn main() {
    let answer: Result<u32, String> = "42".parse::<u32>().map_err(|e| e.to_string());
    match answer {
        Ok(n) => println!("got {n}"),
    }
}
```

```output
error[E0004]: non-exhaustive patterns: `Err(_)` not covered
 --> missing_arm.rs:3:11
  |
3 |     match answer {
  |           ^^^^^^ pattern `Err(_)` not covered
  |
note: `Result<u32, String>` defined here
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/result.rs:558:0
 ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/result.rs:567:4
  |
  = note: not covered
  = note: the matched value is of type `Result<u32, String>`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
  |
4 ~         Ok(n) => println!("got {n}"),
5 ~         Err(_) => todo!(),
  |

For more information about this error, try `rustc --explain E0004`.
error: could not compile `missing_arm` (bin "missing_arm") due to 1 previous error
```

```notes
3 = "A `match` on a `Result` must cover `Err` too. The compiler names the pattern that is missing."
```

## incidente-divisao-por-zero.log

{{quiz:c2-incident-1}}

# `unwrap` and `expect`, and where they belong

- `unwrap` gives the value, or panics with the bare error; `expect` adds your sentence.
- Both are for values that cannot fail, never for input from outside.

## ideia.md

```md
# `unwrap` and `expect`, and where they belong
- `unwrap` returns the value of an `Ok` or a `Some`, and panics on an `Err` or a `None`. The message holds only the error's `Debug` text.
- `expect("reason")` panics the same way, with your sentence in front of the error. Write the assumption that broke ("the literal is a valid port"), so the log is readable at 3 a.m.
- They belong in tests, on a value that your own code has just proved valid (a literal), and in start-up code where a missing setting should stop the program. Prefer `expect`.
- They do not belong on input from outside: a form, a file, a request. That fails on a normal day, so the failure is a `Result` to handle.
- See Rust Book ch. 9.3.
```

## where_unwrap.rs

```rust
use std::collections::HashMap;

fn main() {
    let port: u16 = "8080".parse().expect("the literal 8080 is a valid port");
    println!("listening on {port}");

    let mut rates: HashMap<&str, u32> = HashMap::new();
    rates.insert("bus", 4);
    let bus = rates.get("bus").copied().unwrap_or(0);
    let tram = rates.get("tram").copied().unwrap_or(0);
    println!("bus {bus}, tram {tram}");

    let typed = "7x";
    let parsed: Result<u32, _> = typed.parse();
    println!("{parsed:?}");
    println!("{}", parsed.is_ok());
}
```

```output
listening on 8080
bus 4, tram 0
Err(ParseIntError { kind: InvalidDigit })
false
```

```notes
4 = "A literal known to be valid: `expect` records why the failure cannot happen."
9 = "`unwrap_or` gives a default instead of panicking when the key is absent."
```

## bad_unwrap.rs

```rust
fn main() {
    let from_form = "7x";
    println!("form says {from_form}");
    let seats: u32 = from_form.parse().unwrap();
    println!("booked {seats}");
}
```

```output
form says 7x

thread 'main' panicked at bad_unwrap.rs:4:40:
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
4 = "`unwrap` panics with the error's `Debug` text and nothing about what the program was doing."
```

## expect_reason.rs

```rust
fn main() {
    let from_form = "7x";
    println!("form says {from_form}");
    let seats: u32 = from_form.parse().expect("seat count must be a number");
    println!("booked {seats}");
}
```

```output
form says 7x

thread 'main' panicked at expect_reason.rs:4:40:
seat count must be a number: ParseIntError { kind: InvalidDigit }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
4 = "`expect` puts your sentence before the error, so the log says which assumption broke."
```

## armadilha.rs

{{quiz:c3-trap-1}}

## incidente-panico-requisicao.log

{{quiz:c3-incident-1}}

# Bugs panic, expected failures return `Result`, and `ExitCode`

- Ask who is at fault: the caller's bug panics, the world's failure returns `Result`.
- `main` can return an `ExitCode`.
- A nonzero code tells a script that the run failed.

## ideia.md

```md
# Bugs panic, expected failures return `Result`, and `ExitCode`
- Ask who is at fault. If the caller broke a rule that the code states, it is a bug: stop with `assert!` or `panic!`. If the world was unkind (a missing file, bad input), it is expected: return a `Result`.
- A `Result` lets the caller choose: retry, report, use a default. A panic takes the choice away, so a library should not panic on input it does not control.
- At the top, `main` turns the last `Result` into an outcome: write the reason with `eprintln!` and return a nonzero `ExitCode`. `ExitCode::SUCCESS` is 0, `ExitCode::FAILURE` is 1, and `ExitCode::from(n)` is any `u8`.
- A script or a CI job reads that number, so the same failure should always leave the same code.
- See it in Lambdaria: `main` in `crates/content/src/main.rs` returns `ExitCode::from(2)` for a bad command line and `FAILURE` when a check finds problems.
- See Rust Book ch. 9.3.
```

## exit_code.rs

```rust
use std::process::ExitCode;

fn load(name: &str) -> Result<u32, String> {
    match name {
        "small" => Ok(10),
        "large" => Ok(500),
        other => Err(format!("no preset called {other}")),
    }
}

fn status_of(result: &Result<u32, String>) -> u8 {
    match result {
        Ok(_) => 0,
        Err(_) => 2,
    }
}

fn main() -> ExitCode {
    for name in ["small", "huge"] {
        let result = load(name);
        println!("{name}: status {}", status_of(&result));
    }
    ExitCode::from(status_of(&load("large")))
}
```

```output
small: status 0
huge: status 2
```

```notes
14 = "A failure maps to a nonzero status. Zero means success, and any other number tells a script that the run failed."
18 = "`main` may return `ExitCode`. The value becomes the process exit status."
23 = "`ExitCode::from` takes a `u8`. This preset exists, so the status is 0."
```

## bug_or_failure.rs

```rust
fn average(totals: &[u32]) -> u32 {
    assert!(!totals.is_empty(), "average of no totals is a bug in the caller");
    totals.iter().sum::<u32>() / totals.len() as u32
}

fn read_totals(text: &str) -> Result<Vec<u32>, String> {
    text.split(',')
        .map(|part| part.trim().parse().map_err(|_| format!("'{}' is not a number", part.trim())))
        .collect()
}

fn main() {
    match read_totals("4, 8, x") {
        Ok(totals) => println!("average {}", average(&totals)),
        Err(why) => println!("bad file: {why}"),
    }
    match read_totals("4, 8, 9") {
        Ok(totals) => println!("average {}", average(&totals)),
        Err(why) => println!("bad file: {why}"),
    }
    println!("average {}", average(&[]));
}
```

```output
bad file: 'x' is not a number
average 7

thread 'main' panicked at bug_or_failure.rs:2:5:
average of no totals is a bug in the caller
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
2 = "A caller that passes no totals has a bug. `assert!` stops the program with a message that names it."
6 = "A file written by someone else can be wrong at any time, so this function returns a `Result`."
21 = "The bug described on line 2 ends the program with exit code 101."
```

# Extra: panics in threads, and why `catch_unwind` is not error handling

- A panic ends only its own thread.
- `join` returns `Err` when the thread panicked.
- `catch_unwind` is a last resort at a boundary, not a `try` and `catch`.

## ideia.md

```md
# Extra: panics in threads, and why `catch_unwind` is not error handling
- A panic ends the thread where it happens. The other threads go on, and the process exits with 101 only when `main` itself panics.
- `join` returns `Err` when the thread panicked, with the panic payload inside. Ignoring that result hides a dead worker; look at it on purpose.
- `std::panic::catch_unwind` stops an unwinding panic and returns `Err`. It serves boundaries: a server that must not die for a bug in one handler, or code called from another language.
- It is not `try` and `catch`. A build with `panic = "abort"` ends the process at the first panic, and nothing is caught. A panic during unwinding aborts too. What the code was updating may be half done.
- The default hook prints the message even when the panic is caught. `set_hook` replaces it.
- Expected failures stay in `Result`; catching panics to hide bugs only moves the bug somewhere harder to see.
- See Rust Book ch. 9.3.
```

## worker_panic.rs

```rust
use std::thread;

fn main() {
    let worker = thread::Builder::new()
        .name("counter".to_string())
        .spawn(|| {
            let items: Vec<u32> = Vec::new();
            println!("counting {} items", items.len());
            items[0]
        })
        .expect("the thread starts");
    let outcome = worker.join();
    println!("worker failed: {}", outcome.is_err());
    outcome.unwrap();
}
```

```output
counting 0 items
worker failed: true

thread 'counter' panicked at worker_panic.rs:9:18:
index out of bounds: the len is 0 but the index is 0
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

thread 'main' panicked at worker_panic.rs:14:13:
called `Result::unwrap()` on an `Err` value: Any { .. }
```

```notes
9 = "The worker panics here. Only this thread stops."
12 = "`join` returns `Err` when the thread panicked."
14 = "Unwrapping that `Err` makes the main thread panic too, so now the whole process exits with 101."
```

## quiet_catch.rs

```rust
use std::panic;

fn main() {
    panic::set_hook(Box::new(|_| {}));
    let outcome = panic::catch_unwind(|| {
        let list: Vec<u32> = Vec::new();
        list[3]
    });
    match outcome {
        Ok(n) => println!("read {n}"),
        Err(_) => println!("caught a panic and went on"),
    }
}
```

```output
caught a panic and went on
```

```notes
4 = "Without this line the default hook still prints the panic message on stderr."
5 = "`catch_unwind` turns a panic into an `Err`, but it is a last resort, not a way to handle failures that are expected."
```

## incidente-processo-abortado.log

{{quiz:c5-incident-1}}
