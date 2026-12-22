+++
title = "Unit and integration tests"
npc = "Master Gertrudes Prova"
hello = [
  "Welcome to the Proving Ground. Nothing leaves the harbor before it is weighed, counted and tried, and my ledger remembers every crate that skipped the trial and what it cost.",
  "Today you learn to write tests that really check something, to place them beside the code or in a folder of their own, to expect a panic for the right reason, and to ignore only what truly needs a service.",
]
after = "Well proven. Every test asserts, every failure names its cause, and nothing was left ignored without a reason."

[techniques.every-test-asserts]
name = "Every test asserts something"
desc = "A test passes when it does not panic, so a test with no `assert!` or `assert_eq!` proves nothing. End each test with an assertion about the result, not only a call to the code."

[techniques.test-the-public-api-from-tests]
name = "Test the public API from `tests/`"
desc = "A file in `tests/` is a crate of its own and sees only the `pub` items, as a user of the library does. Check the promise there, and keep shared helpers in `tests/common/mod.rs`, which Cargo does not run as a test file."

[techniques.should-panic-with-expected]
name = "Give `should_panic` an `expected` text"
desc = "A bare `#[should_panic]` passes on any panic, even one from a bug elsewhere. With `expected = \"...\"` the test passes only if the panic message contains that text."

[techniques.ignore-what-needs-a-service]
name = "Ignore only what needs a service"
desc = "`#[ignore = \"reason\"]` skips a test that needs something the ordinary run lacks, such as a database. Say why, and run the ignored tests on purpose with `cargo test -- --ignored`, so they do not rot."

[techniques.doc-tests-stay-true]
name = "Keep doc tests true"
desc = "A code block in a `///` comment of a library is compiled and run by `cargo test`, so the example in the docs cannot drift from the code. Mark a block `no_run` or `ignore` only with a reason."
+++

# Tests, asserts and `cargo test`

- A function marked `#[test]` is a test, and `cargo test` runs each one.
- A test passes when it returns and fails when it panics.
- `assert!`, `assert_eq!` and `assert_ne!` are what make a test check something.

## ideia.md

```md
# Tests, asserts and `cargo test`
- A function marked `#[test]` is a test. `cargo test` builds the code in test mode, runs every test and prints one line for each, `ok` or `FAILED`. It runs them in parallel by default.
- A test passes when it returns and fails when it panics. So a test is only as strong as its assertions: `assert!` checks a condition, and `assert_eq!` and `assert_ne!` compare two values and print both when the check fails.
- Each of them accepts a message after the values, written like `format!`. Add one when the values alone do not say what went wrong, as the second example does.
- In `assert_eq!(left, right)` the report calls the first value `left` and the second `right`. Keep one order in every test, found value first and expected value second, so the reports read the same way.
- The last line sums it up: passed, failed, ignored. The failures are printed again under `failures:`. The exit code is 0 when everything is green and 101 when a test failed, and that is what a CI step reads.
- A test that only calls the code and asserts nothing passes whenever the code does not panic. The trap file shows one.
- See it in Lambdaria: each file of `crates/content/tests/it/` is a set of `#[test]` functions, and each one is a line in the report of `cargo test`.
- See the Rust Book, ch. 11 (writing tests).
```

## first_tests.rs

```rust
fn total_kilos(sacks: &[u32]) -> u32 {
    sacks.iter().sum()
}

fn is_heavy(kilos: u32) -> bool {
    kilos >= 50
}

fn main() {
    println!("{} kg, heavy: {}", total_kilos(&[20, 30]), is_heavy(50));
}

#[test]
fn adds_the_sacks() {
    assert_eq!(total_kilos(&[20, 30, 5]), 55);
}

#[test]
fn empty_list_weighs_nothing() {
    assert_eq!(total_kilos(&[]), 0);
}

#[test]
fn fifty_kilos_is_heavy() {
    assert!(is_heavy(50));
    assert!(!is_heavy(49));
}
```

```output
running 3 tests
test adds_the_sacks ... ok
test empty_list_weighs_nothing ... ok
test fifty_kilos_is_heavy ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
13 = "`#[test]` marks the function as a test. A panic inside it means failure."
15 = "`assert_eq!` compares the two values and prints both if they differ."
25 = "`assert!` checks a condition. The `!` in front of the call checks that it is false."
```

## failing_assert.rs

```rust
fn cargo_fee(kilos: u32) -> u32 {
    kilos * 3 + 10
}

fn main() {
    println!("{}", cargo_fee(20));
}

#[test]
fn small_load_fee() {
    assert_eq!(cargo_fee(20), 75);
}

#[test]
fn zero_load_fee() {
    assert_eq!(cargo_fee(0), 10);
}

#[test]
fn big_load_pays_more() {
    assert!(cargo_fee(100) > 310, "fee was {}", cargo_fee(100));
}
```

```output
running 3 tests
test big_load_pays_more ... FAILED
test small_load_fee ... FAILED
test zero_load_fee ... ok

failures:

---- big_load_pays_more stdout ----

thread 'big_load_pays_more' panicked at failing_assert.rs:21:5:
fee was 310
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- small_load_fee stdout ----

thread 'small_load_fee' panicked at failing_assert.rs:11:5:
assertion `left == right` failed
  left: 70
 right: 75


failures:
    big_load_pays_more
    small_load_fee

test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
11 = "The function gives 70, not 75: this test fails, and the report shows both values."
21 = "The text after the condition is printed when the check fails."
```

## trap.rs

{{quiz:c1-trap-1}}

# Tests next to the code

- A `mod tests` marked `#[cfg(test)]` lives in the same file and is compiled only by `cargo test`.
- `use super::*` lets it see the parent's items, private ones too.
- So a unit test can check a private function directly.

## ideia.md

```md
# Tests next to the code
- The usual home of a unit test is the end of the file it tests, in `mod tests` marked `#[cfg(test)]`. That attribute compiles the module only for `cargo test`, so the final program carries no test code.
- A child module sees the private items of its parent. With `use super::*`, the test calls private functions and reads private fields with no `pub`, which is why a unit test can check a detail without widening the visibility.
- The test module is a normal module: it can have its own helper functions, which are not tests because they have no `#[test]`.
- A unit test checks one piece in isolation. It is quick, and it fails close to the cause. The price is that it knows the internals, so a refactor may force you to rewrite it.
- Do not make something `pub` just to test it. If the detail matters to callers, it belongs in the public API. If not, the test beside the code reaches it as it is.
- See it in Lambdaria: `crates/content/src/view.rs` has a `#[cfg(test)]` module near its end, the same pattern as the first example.
- See the Rust Book, ch. 11 (test organization).
```

## private_helper.rs

```rust
fn round_up_to_ten(kilos: u32) -> u32 {
    kilos.div_ceil(10) * 10
}

pub fn label(kilos: u32) -> String {
    format!("{} kg", round_up_to_ten(kilos))
}

fn main() {
    println!("{}", label(42));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_up() {
        assert_eq!(round_up_to_ten(41), 50);
    }

    #[test]
    fn keeps_exact_tens() {
        assert_eq!(round_up_to_ten(40), 40);
    }

    #[test]
    fn label_uses_the_rounded_value() {
        assert_eq!(label(41), "50 kg");
    }
}
```

```output
running 3 tests
test tests::keeps_exact_tens ... ok
test tests::label_uses_the_rounded_value ... ok
test tests::rounds_up ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
13 = "The module exists only in test builds."
15 = "`use super::*` brings in the parent's items, the private ones included."
19 = "The test calls a private function directly."
```

## private_fields.rs

```rust
struct Sack {
    kilos: u32,
    wet: bool,
}

impl Sack {
    fn new(kilos: u32) -> Sack {
        Sack { kilos, wet: false }
    }

    fn soak(&mut self) {
        self.wet = true;
        self.kilos += self.kilos / 10;
    }
}

fn main() {
    let mut sack = Sack::new(40);
    sack.soak();
    println!("{} kg, wet: {}", sack.kilos, sack.wet);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soaking_adds_a_tenth() {
        let mut sack = Sack::new(40);
        sack.soak();
        assert_eq!(sack.kilos, 44);
    }

    #[test]
    fn a_new_sack_is_dry() {
        assert!(!Sack::new(10).wet);
    }
}
```

```output
running 2 tests
test tests::a_new_sack_is_dry ... ok
test tests::soaking_adds_a_tenth ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
2 = "No `pub` on the fields: only this module and its children can read them."
31 = "The test reads `sack.kilos` directly. A child module may see its parent's private items."
```

## incident-release.log

{{quiz:c2-incident-1}}

# `tests/`, the public API and helpers

- A `.rs` file in `tests/` is a crate of its own that uses your library from outside.
- It sees only the `pub` items, so it tests the promise, not the details.
- Shared helpers go in `tests/common/mod.rs`.

## ideia.md

````md
# `tests/`, the public API and helpers
- Cargo builds each `.rs` file placed directly in `tests/` as a separate crate, which depends on your library as an outside user would. It can reach only the `pub` items: that is a test of the promise, and it keeps working while you rewrite the inside.
- A crate that has only `src/main.rs` cannot be imported, so nothing in `tests/` could use it. The usual way is a `src/lib.rs` with the logic and a thin `main.rs` that calls it.
- A file in `tests/common/mod.rs` is not built as a test file, because Cargo only takes files directly in `tests/`. A test file adds `mod common;` and calls `common::...`. A `tests/common.rs` would show up in the report as a test file with 0 tests.
- This is the layout:

```text
harbor/
  Cargo.toml
  src/
    lib.rs
  tests/
    common/
      mod.rs
    rounding.rs
    labels.rs
```

- The runner of these lessons builds one binary per example, so a `tests/` folder cannot be run here, and you see no output for it. The first example below runs one helper module shared by two test modules, and the second shows where the boundary of `pub` stops a caller.
- See it in Lambdaria: `crates/content/tests/it/` has one file per area (`run.rs`, `quiz.rs`, `lessons.rs`) and a `common` folder; its `main.rs` declares all of them with `mod`, so Cargo builds a single test crate.
- See the Rust Book, ch. 11 (integration tests).
````

## shared_helpers.rs

```rust
fn heaviest(manifest: &[(&'static str, u32)]) -> Option<&'static str> {
    manifest.iter().max_by_key(|line| line.1).map(|line| line.0)
}

fn total(manifest: &[(&'static str, u32)]) -> u32 {
    manifest.iter().map(|line| line.1).sum()
}

fn main() {
    let manifest = [("salt", 40), ("rope", 5)];
    println!("{:?} of {} kg", heaviest(&manifest), total(&manifest));
}

#[cfg(test)]
mod support {
    pub fn sample_manifest() -> Vec<(&'static str, u32)> {
        vec![("salt", 40), ("flour", 25), ("rope", 5)]
    }
}

#[cfg(test)]
mod finding {
    use super::{heaviest, support};

    #[test]
    fn finds_the_heaviest() {
        assert_eq!(heaviest(&support::sample_manifest()), Some("salt"));
    }
}

#[cfg(test)]
mod summing {
    use super::{support, total};

    #[test]
    fn sums_every_line() {
        assert_eq!(total(&support::sample_manifest()), 70);
    }
}
```

```output
running 2 tests
test finding::finds_the_heaviest ... ok
test summing::sums_every_line ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
14 = "This helper module exists only in test builds."
16 = "`pub`, so the sibling modules can call it."
27 = "Both test modules build the same sample through one helper."
```

## public_only.rs

```rust
mod ledger {
    pub fn record(kilos: u32) -> u32 {
        check(kilos);
        kilos
    }

    fn check(kilos: u32) {
        assert!(kilos > 0, "empty entry");
    }
}

fn main() {
    println!("{}", ledger::record(5));
    ledger::check(0);
}
```

```output
error[E0603]: function `check` is private
  --> public_only.rs:14:13
   |
14 |     ledger::check(0);
   |             ^^^^^ private function
   |
note: the function `check` is defined here
  --> public_only.rs:7:5
   |
 7 |     fn check(kilos: u32) {
   |     ^^^^^^^^^^^^^^^^^^^^

For more information about this error, try `rustc --explain E0603`.
error: could not compile `public_only` (bin "public_only") due to 1 previous error
```

```notes
2 = "`pub`: code outside `ledger` can call `record`."
7 = "No `pub`: `check` is a detail of this module."
14 = "`main` lives outside `ledger`, so this call is refused. A file in `tests/` is in the same position."
```

# `should_panic`, `Result` and `#[ignore]`

- `#[should_panic(expected = "...")]` passes only when the panic message has that text.
- A test may return `Result`, and `?` works inside it.
- `#[ignore]` skips a test, and the report counts it.

## ideia.md

```md
# `should_panic`, `Result` and `#[ignore]`
- `#[should_panic]` passes when the code panics. Bare, it accepts any panic, even from a bug on another line. With `expected = "text"` the message must contain that text, or the test fails, as the first example shows.
- A test may return `Result<(), E>` when `E` implements `Debug`: `Ok(())` passes, `Err(e)` fails. So `?` works in a test, but not together with `should_panic`.
- `#[ignore]` leaves the test out of the ordinary run, and the report counts it as `ignored`. `#[ignore = "reason"]` prints the reason. It fits a test that needs a service.
- Ignored means not run. `cargo test -- --ignored` runs only them. A CI that never asks for them never runs them.
- See it in Lambdaria: the `#[ignore]` tests in `crates/content/tests/it/run.rs` run in the content workflow with `--ignored`.
- See the Rust Book, ch. 11 (controlling how tests run).
```

## expected_panic.rs

```rust
fn split_load(kilos: u32, carts: u32) -> u32 {
    assert!(carts > 0, "cannot split among zero carts");
    kilos / carts
}

fn main() {
    println!("{}", split_load(90, 3));
}

#[test]
fn splits_evenly() {
    assert_eq!(split_load(90, 3), 30);
}

#[test]
#[should_panic(expected = "zero carts")]
fn refuses_zero_carts() {
    split_load(90, 0);
}

#[test]
#[should_panic(expected = "negative")]
fn wrong_reason_is_caught() {
    split_load(90, 0);
}
```

```output
running 3 tests
test refuses_zero_carts - should panic ... ok
test splits_evenly ... ok
test wrong_reason_is_caught - should panic ... FAILED

failures:

---- wrong_reason_is_caught stdout ----

thread 'wrong_reason_is_caught' panicked at expected_panic.rs:2:5:
cannot split among zero carts
note: panic did not contain expected string
      panic message: "cannot split among zero carts"
 expected substring: "negative"

failures:
    wrong_reason_is_caught

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
16 = "The panic message must contain this text."
22 = "The panic is about carts, not this text, so the test fails."
```

## ignored_tests.rs

```rust
fn plan_route(stops: u32) -> u32 {
    stops * 2
}

fn main() {
    println!("{}", plan_route(3));
}

#[test]
fn plans_a_short_route() {
    assert_eq!(plan_route(3), 6);
}

#[test]
#[ignore = "needs the real harbor service"]
fn books_a_berth_online() {
    panic!("the service is not reachable");
}

#[test]
#[ignore]
fn plans_a_full_season() {
    assert_eq!(plan_route(1000), 2000);
}
```

```output
running 3 tests
test books_a_berth_online ... ignored, needs the real harbor service
test plans_a_full_season ... ignored
test plans_a_short_route ... ok

test result: ok. 1 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
15 = "`ignore` with a reason: the reason is printed in the report."
```

## incident-ignored.log

{{quiz:c4-incident-1}}

# Extra: test names, filters and doc tests

- `cargo test text` runs only the tests whose path contains `text`.
- A passing test hides its output, and a failing one shows it.
- In a library, the examples in `///` comments are tests too.

## ideia.md

````md
# Extra: test names, filters and doc tests
- The name of a test is its full path, such as `weights::tests::tare_removes_two`. `cargo test tare` runs every test whose path contains `tare`, and `cargo test weights::` runs a module. `-- --exact` asks for the whole path, and `-- --list` only lists the tests.
- Cargo can also pick the target: `--lib`, `--bin name`, `--test file` for one file of `tests/`, and `--doc`.
- The tests of one binary run in parallel threads, so they must not share a file, a global or a port. For one at a time, pass `-- --test-threads=1`, which the runner of these lessons also uses to keep the order fixed.
- The output of a passing test is captured and hidden. A failing test prints what it wrote above its failure. To see everything, pass `-- --nocapture`.
- In a library, a code block in a `///` comment is a doc test: `cargo test` compiles each one as a small program that uses the crate from outside, and runs it. The report has its own `Doc-tests` section. A line that starts with `# ` is compiled but hidden in the rendered docs. A block marked `no_run` is compiled only, and `ignore` is skipped, so give each a reason in the text around it.
- Only library crates have doc tests. A binary crate has none, so the examples here show the block as text:

```rust
/// Rounds a weight up to the next ten kilos.
///
/// ```
/// use harbor::round_up_to_ten;
/// assert_eq!(round_up_to_ten(41), 50);
/// ```
pub fn round_up_to_ten(kilos: u32) -> u32 {
    kilos.div_ceil(10) * 10
}
```

- See it in Lambdaria: the `--ignored` flag is in the note at the top of `crates/content/tests/it/run.rs`, and it is how the content workflow reaches those tests.
- See the Rust Book, ch. 11 (controlling how tests run), and ch. 14 for doc comments.
````

## test_names.rs

```rust
mod weights {
    pub fn tare(kilos: u32) -> u32 {
        kilos.saturating_sub(2)
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn tare_removes_two() {
            assert_eq!(super::tare(10), 8);
        }

        #[test]
        fn tare_stops_at_zero() {
            assert_eq!(super::tare(1), 0);
        }
    }
}

mod labels {
    pub fn tag(name: &str) -> String {
        name.to_uppercase()
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn tag_is_upper_case() {
            assert_eq!(super::tag("salt"), "SALT");
        }
    }
}

fn main() {
    println!("{} {}", labels::tag("salt"), weights::tare(10));
}
```

```output
running 3 tests
test labels::tests::tag_is_upper_case ... ok
test weights::tests::tare_removes_two ... ok
test weights::tests::tare_stops_at_zero ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
7 = "The path of each test starts with its module: `weights::tests::...`."
26 = "Another module with its own `tests`: a different path."
```

## captured_output.rs

```rust
fn crates_needed(items: u32) -> u32 {
    items.div_ceil(12)
}

fn main() {
    println!("{}", crates_needed(30));
}

#[test]
fn quiet_pass() {
    println!("counting 30 items");
    assert_eq!(crates_needed(30), 3);
}

#[test]
fn noisy_failure() {
    println!("counting 25 items");
    assert_eq!(crates_needed(25), 2);
}
```

```output
running 2 tests
test noisy_failure ... FAILED
test quiet_pass ... ok

failures:

---- noisy_failure stdout ----
counting 25 items

thread 'noisy_failure' panicked at captured_output.rs:18:5:
assertion `left == right` failed
  left: 3
 right: 2
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    noisy_failure

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
11 = "A passing test's output is captured and never shown."
17 = "A failing test's output is printed together with its failure."
```

## incident-badges.log

{{quiz:c5-incident-1}}
