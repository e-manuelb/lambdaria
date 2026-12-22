+++
title = "Designing error types"
npc = "Master Nina Registro"
hello = [
  "Welcome to the Records Office. Every failure that passes through here is filed with its cause, so that the next clerk can read the whole story.",
  "Today you learn to shape an error type, to keep its chain of causes, to choose between thiserror and anyhow, and to say what you may not say out loud.",
]
after = "Well filed. Every failure keeps its cause, and no secret leaves through the counter."

[techniques.one-error-enum-per-library]
name = "One error enum per library"
desc = "A library returns one error enum with a case per cause, so callers can `match` on what failed. Derive it with `thiserror`, and do not return a bare `String` or a `Box<dyn Error>`."

[techniques.keep-the-source-chain]
name = "Keep the source chain"
desc = "Wrap a cause instead of copying its text: return it from `source()`, or mark it with `#[from]` or `#[source]`. When you report, walk the whole chain, since the top message alone hides the cause."

[techniques.anyhow-at-the-application-edge]
name = "`anyhow` at the application edge"
desc = "In the program where the chain ends, return `anyhow::Result` and add `.context(...)` at each step. Libraries keep their own enums."
+++

# An error enum with `Display` and `Error`

- An error enum has one case per way the work can fail.
- `Display` writes the sentence for people, and `impl Error` marks the type as an error.
- `Error` needs `Display`: without it the code does not compile.

## ideia.md

```md
# An error enum with `Display` and `Error`
- A function that fails in several ways needs one type for its `Err`. An enum with a case per cause, such as `MissingField`, `BadYear` and `Expired`, lets the caller `match` on what went wrong.
- A case may carry data: a name, the text that was typed, a year. Carry what a reader needs to understand the failure.
- `impl fmt::Display` writes the message for people. `#[derive(Debug)]` gives the text for developers.
- `impl Error for PermitError {}` marks the type as an error. It needs `Debug` and `Display`, and an empty body is enough.
- With `Error` in place, the value fits in a `Box<dyn Error>` and works with `?` like the errors of the standard library.
- See it in Lambdaria: `ErrorKind` in `crates/content/src/error.rs` is an enum with one case per kind of problem, and its `Display` writes each message.
- See Rust Book ch. 9.2 and ch. 10.2.
```

## permit_error.rs

```rust
use std::error::Error;
use std::fmt;

#[derive(Debug)]
enum PermitError {
    MissingField(&'static str),
    BadYear(String),
    Expired { year: u32 },
}

impl fmt::Display for PermitError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            PermitError::MissingField(name) => write!(f, "the field {name} is empty"),
            PermitError::BadYear(text) => write!(f, "'{text}' is not a year"),
            PermitError::Expired { year } => write!(f, "the permit expired in {year}"),
        }
    }
}

impl Error for PermitError {}

fn check_permit(owner: &str, year: &str) -> Result<u32, PermitError> {
    if owner.trim().is_empty() {
        return Err(PermitError::MissingField("owner"));
    }
    let Ok(year) = year.trim().parse::<u32>() else {
        return Err(PermitError::BadYear(year.to_string()));
    };
    if year < 2030 {
        return Err(PermitError::Expired { year });
    }
    Ok(year)
}

fn main() {
    let cases = [("Ana", "2031"), ("", "2031"), ("Bia", "20x7"), ("Caio", "2019")];
    for (owner, year) in cases {
        match check_permit(owner, year) {
            Ok(year) => println!("valid until {year}"),
            Err(err) => println!("refused: {err}"),
        }
    }
    let boxed: Box<dyn Error> = Box::new(PermitError::Expired { year: 2020 });
    println!("{boxed:?}");
}
```

```output
valid until 2031
refused: the field owner is empty
refused: '20x7' is not a year
refused: the permit expired in 2019
Expired { year: 2020 }
```

```notes
5 = "One case per way the check can fail. `Expired` carries the year, and `MissingField` carries the field name."
11 = "`Display` writes the message for people, one arm per case."
21 = "An empty `impl Error` is enough, since `Debug` and `Display` exist."
27 = "`let else` turns a failed parse into the `BadYear` case, with the text that was typed."
44 = "Because it implements `Error`, the value fits in a `Box<dyn Error>`."
```

## no_display.rs

```rust
use std::error::Error;

#[derive(Debug)]
struct EmptyForm;

impl Error for EmptyForm {}

fn main() {
    let err: Box<dyn Error> = Box::new(EmptyForm);
    println!("{err}");
}
```

```output
error[E0277]: `EmptyForm` doesn't implement `std::fmt::Display`
 --> no_display.rs:6:16
  |
6 | impl Error for EmptyForm {}
  |                ^^^^^^^^^ unsatisfied trait bound
  |
help: the trait `std::fmt::Display` is not implemented for `EmptyForm`
 --> no_display.rs:4:1
  |
4 | struct EmptyForm;
  | ^^^^^^^^^^^^^^^^
note: required by a bound in `std::error::Error`
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/error.rs:59:0

For more information about this error, try `rustc --explain E0277`.
error: could not compile `no_display` (bin "no_display") due to 1 previous error
```

```notes
6 = "`Error` needs `Display`, and this type has none."
```

# `source` chains and reporting

- An error can hold the error that caused it, and `source()` hands that cause back.
- Reporting walks the chain, from the top error down to the last cause.
- A type that forgets `source()` cuts the chain: the cause is still there, but nobody finds it.

## ideia.md

```md
# `source` chains and reporting
- A failure has layers: "cannot renew the permit", because "the year field is wrong", because "invalid digit found in string". Each layer is an error that holds the next one.
- `Error::source()` returns the cause of an error, as `Option<&(dyn Error + 'static)>`. The default returns `None`, which ends the chain.
- Each layer's `Display` says only its own part. Do not paste the cause's text into it, or the reader sees it twice.
- Reporting is a loop: print the top error, then call `source()` until it gives `None`.
- A type that holds a cause but does not implement `source()` stops every report there, and the real cause is lost.
- See Rust Book ch. 9.2.
```

## chain.rs

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
struct YearError(ParseIntError);

impl fmt::Display for YearError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "the year field is wrong")
    }
}

impl Error for YearError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}

#[derive(Debug)]
struct RenewalError(YearError);

impl fmt::Display for RenewalError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "cannot renew the permit")
    }
}

impl Error for RenewalError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}

fn renew(year: &str) -> Result<u32, RenewalError> {
    let year: u32 = year.parse().map_err(|e| RenewalError(YearError(e)))?;
    Ok(year + 5)
}

fn report(err: &dyn Error) {
    println!("error: {err}");
    let mut next = err.source();
    while let Some(cause) = next {
        println!("  caused by: {cause}");
        next = cause.source();
    }
}

fn main() {
    println!("{:?}", renew("2031"));
    if let Err(err) = renew("next") {
        report(&err);
    }
}
```

```output
Ok(2036)
error: cannot renew the permit
  caused by: the year field is wrong
  caused by: invalid digit found in string
```

```notes
15 = "`source` hands back the error that this one holds. The default returns `None`."
36 = "The parse error is wrapped twice, so the chain has three layers."
40 = "`report` prints the top error, then follows `source()` until it gives `None`."
43 = "Each pass prints one layer and moves down to its cause."
```

## cut_chain.rs

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
struct FormError {
    inner: ParseIntError,
}

impl fmt::Display for FormError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "form rejected")
    }
}

impl Error for FormError {}

fn main() {
    let err = FormError { inner: "x1".parse::<u32>().unwrap_err() };
    println!("error: {err}");
    println!("has a source: {}", err.source().is_some());
    println!("the cause still exists: {}", err.inner);
}
```

```output
error: form rejected
has a source: false
the cause still exists: invalid digit found in string
```

```notes
16 = "No `source` here, so the chain ends at this error."
21 = "A report that walks the chain finds nothing below this error."
22 = "The cause is still in the struct, but only direct access reaches it."
```

## incidente-corrente-cortada.log

{{quiz:c2-incident-1}}

# `thiserror` for libraries

- A library returns an enum of its own, one case per cause, so callers can `match`.
- `thiserror` writes `Display`, `Error`, `source` and `From` from attributes.
- `#[from]` writes one `From` per type, so two cases cannot take the same type that way.

## ideia.md

```md
# `thiserror` for libraries
- An application can print any failure and exit. A library cannot: its callers may need to tell the causes apart, so the library keeps one enum with a case per cause.
- The `thiserror` crate derives the boilerplate of chapters 1 and 2. `#[derive(Error)]` writes `impl Error`, and `#[error("...")]` writes `Display`, where `{0}` and `{id}` name the fields.
- `#[from]` on a field writes `impl From<Cause>` and makes the field the `source()`, so `?` converts for you. `#[source]` only sets the source, with no `From`.
- `#[from]` writes one `From` per type, so two cases that hold the same type conflict. Use `#[source]` on both and convert by hand with `map_err`.
- `thiserror` only saves typing. Callers see a plain type that implements `Error`.
- See Rust Book ch. 9.2 and ch. 10.2.
```

## with_thiserror.rs

```rust
use std::error::Error;
use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, Error)]
enum LicenseError {
    #[error("license {id} has no holder")]
    NoHolder { id: u32 },
    #[error("the renewal year is invalid")]
    BadYear(#[from] ParseIntError),
    #[error("the fee {0} is below the minimum")]
    FeeTooLow(u32),
}

fn renew(id: u32, holder: &str, year: &str, fee: u32) -> Result<u32, LicenseError> {
    if holder.is_empty() {
        return Err(LicenseError::NoHolder { id });
    }
    let year: u32 = year.parse()?;
    if fee < 50 {
        return Err(LicenseError::FeeTooLow(fee));
    }
    Ok(year + 3)
}

fn main() {
    let cases = [(1, "Ana", "2031", 80), (2, "", "2031", 80), (3, "Bia", "ab", 80), (4, "Caio", "2031", 20)];
    for (id, holder, year, fee) in cases {
        match renew(id, holder, year, fee) {
            Ok(until) => println!("license {id} valid until {until}"),
            Err(err) => println!("license {id}: {err} (has source: {})", err.source().is_some()),
        }
    }
}
```

```output
license 1 valid until 2034
license 2: license 2 has no holder (has source: false)
license 3: the renewal year is invalid (has source: true)
license 4: the fee 20 is below the minimum (has source: false)
```

```notes
5 = "`thiserror` writes `Error` and `Display` from the attributes."
7 = "`{id}` prints a field by name, and `{0}` prints a tuple field."
10 = "`#[from]` writes `From<ParseIntError>` and sets the source."
19 = "`?` converts the parse error through that generated `From`."
31 = "Only the case with `#[from]` has a source."
```

## from_twice.rs

```rust
use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, Error)]
enum RenewalError {
    #[error("bad year")]
    BadYear(#[from] ParseIntError),
    #[error("bad fee")]
    BadFee(#[from] ParseIntError),
}

fn main() {
    let err = RenewalError::BadYear("x".parse::<u32>().unwrap_err());
    println!("{err}");
}
```

```output
error[E0119]: conflicting implementations of trait `From<ParseIntError>` for type `RenewalError`
 --> from_twice.rs:9:14
  |
7 |     BadYear(#[from] ParseIntError),
  |               ---- first implementation here
8 |     #[error("bad fee")]
9 |     BadFee(#[from] ParseIntError),
  |              ^^^^ conflicting implementation for `RenewalError`

For more information about this error, try `rustc --explain E0119`.
error: could not compile `from_twice` (bin "from_twice") due to 1 previous error
```

```notes
9 = "A second `#[from]` for the same type asks for a second `From<ParseIntError>`, and the two conflict."
```

## incidente-causa-repetida.log

{{quiz:c3-incident-1}}

# `anyhow` with context for applications

- `anyhow::Result` holds any error, with its chain, for code that only reports.
- `.context(...)` adds a layer that says what the program was doing.
- `downcast_ref` brings back a typed error when the code must react to it.

## ideia.md

```md
# `anyhow` with context for applications
- An application is where the chain ends: it prints the failure or answers with a code. It rarely `match`es on causes, so `anyhow::Result<T>` is enough, and `?` works on any error type that implements `std::error::Error`.
- `.context("...")` wraps the error in a layer that names the step. `.with_context(|| format!(...))` builds the text only on failure. `bail!` returns a new error at once.
- `{err}` prints the top layer, `{err:#}` prints the chain on one line, and `{err:?}` prints one layer per line under `Caused by`. Reports use one of the last two.
- `err.downcast_ref::<MyError>()` finds a typed error inside, when the program must react to one cause.
- A library must not return `anyhow::Error`: its callers could no longer `match`. The library keeps `thiserror`, and the application adds `anyhow`.
- See Rust Book ch. 9.2.
```

## with_context.rs

```rust
use anyhow::{Context, Result, bail};

fn read_year(text: &str) -> Result<u32> {
    let year: u32 = text
        .trim()
        .parse()
        .with_context(|| format!("the year '{text}' is not a number"))?;
    if year < 2030 {
        bail!("year {year} is in the past");
    }
    Ok(year)
}

fn load_permit(owner: &str, year: &str) -> Result<String> {
    let year = read_year(year).context("cannot load the permit")?;
    Ok(format!("{owner} until {year}"))
}

fn main() {
    println!("{}", load_permit("Ana", "2033").unwrap());
    let err = load_permit("Bia", "soon").unwrap_err();
    println!("{err}");
    println!("{err:#}");
    println!("{err:?}");
}
```

```output
Ana until 2033
cannot load the permit
cannot load the permit: the year 'soon' is not a number: invalid digit found in string
cannot load the permit

Caused by:
    0: the year 'soon' is not a number
    1: invalid digit found in string
```

```notes
1 = "`Result` here is `anyhow::Result`, whose error is any error, with its chain."
7 = "`with_context` adds a layer, and builds its text only when there is a failure."
9 = "`bail!` returns a new error at once."
15 = "`context` adds a plain layer that says what the program was doing."
23 = "`{err:#}` prints every layer on one line."
24 = "`{err:?}` prints the layers one per line, under `Caused by`."
```

## downcast.rs

```rust
use anyhow::{Context, Result};
use thiserror::Error;

#[derive(Debug, Error)]
#[error("the fee {0} is below the minimum")]
struct FeeTooLow(u32);

fn charge(fee: u32) -> Result<u32, FeeTooLow> {
    if fee < 50 { Err(FeeTooLow(fee)) } else { Ok(fee) }
}

fn process(fee: u32) -> Result<u32> {
    let paid = charge(fee).context("cannot process the renewal")?;
    Ok(paid)
}

fn main() {
    for fee in [80, 20] {
        match process(fee) {
            Ok(paid) => println!("paid {paid}"),
            Err(err) => match err.downcast_ref::<FeeTooLow>() {
                Some(low) => println!("ask the holder for more than {}", low.0),
                None => println!("unknown failure: {err:#}"),
            },
        }
    }
}
```

```output
paid 80
ask the holder for more than 20
```

```notes
8 = "`anyhow::Result` takes a second type, so this one has a typed error."
13 = "`?` turns the typed error into an `anyhow::Error`, with a layer on top."
21 = "`downcast_ref` brings the typed error back, so the program can react to this one cause."
```

# Extra: collecting many errors, and errors at an HTTP boundary

- `?` stops at the first failure, but a checker may want every failure at once.
- Push each error into a `Vec`, and return the list when it is not empty.
- At an HTTP boundary, log the full error and send the client a safe message.

## ideia.md

```md
# Extra: collecting many errors, and errors at an HTTP boundary
- `?` is right when the next step needs the last one. A checker that reads many rows is different: if it stops at row 2, the author learns about row 5 only after the first fix.
- Keep a `Vec` of errors and go on after each failure. At the end, return `Ok(values)` if the list is empty and `Err(errors)` if not. `collect::<Result<Vec<_>, _>>()` would stop at the first one.
- At an HTTP boundary an error becomes a status code and a body. Map each case to a status with `IntoResponse`, send the client a safe message, and send the full text, with its chain, to the log.
- A `Display` is read by whoever receives the text: a client, a log, a terminal. Before you return it, ask who reads it. Passwords, tokens and connection strings belong in none of them.
- See it in Lambdaria: `load_tree` in `crates/content/src/lesson.rs` returns `Result<ContentTree, Vec<ContentError>>`, so a writer fixes every problem in one pass.
- See Rust Book ch. 9.
```

## collect_all.rs

```rust
use std::fmt;

#[derive(Debug)]
struct RowError {
    line: usize,
    reason: String,
}

impl fmt::Display for RowError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.reason)
    }
}

fn parse_rows(text: &str) -> Result<Vec<u32>, Vec<RowError>> {
    let mut values = Vec::new();
    let mut errors = Vec::new();
    for (index, row) in text.lines().enumerate() {
        match row.trim().parse::<u32>() {
            Ok(value) => values.push(value),
            Err(err) => errors.push(RowError { line: index + 1, reason: err.to_string() }),
        }
    }
    if errors.is_empty() { Ok(values) } else { Err(errors) }
}

fn first_error_only(text: &str) -> Result<Vec<u32>, std::num::ParseIntError> {
    text.lines().map(|row| row.trim().parse::<u32>()).collect()
}

fn main() {
    let text = "10\n2x\n30\n\n7y";
    println!("{:?}", first_error_only(text));
    if let Err(errors) = parse_rows(text) {
        println!("{} problems:", errors.len());
        for err in &errors {
            println!("  {err}");
        }
    }
}
```

```output
Err(ParseIntError { kind: InvalidDigit })
3 problems:
  line 2: invalid digit found in string
  line 4: cannot parse integer from empty string
  line 5: invalid digit found in string
```

```notes
15 = "The error side is a `Vec`, so one failure can hold every problem."
21 = "A bad row adds an error, and the loop goes on."
24 = "Only an empty list means success."
28 = "`collect` into a `Result` stops at the first `Err`."
```

## http_boundary.rs

```rust
use axum::{
    Router,
    body::{Body, to_bytes},
    extract::Path,
    http::{Request, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
};
use thiserror::Error;
use tower::ServiceExt;

#[derive(Debug, Error)]
enum ApiError {
    #[error("permit {0} was not found")]
    NotFound(u32),
    #[error("database unreachable at {0}")]
    Database(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        println!("log: {self}");
        match self {
            ApiError::NotFound(_) => (StatusCode::NOT_FOUND, self.to_string()).into_response(),
            ApiError::Database(_) => (StatusCode::INTERNAL_SERVER_ERROR, "something went wrong").into_response(),
        }
    }
}

async fn show(Path(id): Path<u32>) -> Result<String, ApiError> {
    match id {
        7 => Ok("permit 7 is valid".to_string()),
        9 => Err(ApiError::NotFound(9)),
        _ => Err(ApiError::Database("db.internal:5432".to_string())),
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/permits/{id}", get(show));
    for id in [7, 9, 13] {
        let request = Request::builder()
            .uri(format!("/permits/{id}"))
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        println!("{status} {}", String::from_utf8_lossy(&bytes));
    }
}
```

```output
200 OK permit 7 is valid
log: permit 9 was not found
404 Not Found permit 9 was not found
log: database unreachable at db.internal:5432
500 Internal Server Error something went wrong
```

```notes
20 = "At the boundary, each error case becomes a status and a body."
22 = "The full text goes to the log, where only the team reads it."
24 = "A missing permit is the caller's business, so its message may be shown."
25 = "The client gets a generic message. The host stays in the log."
46 = "The router is called in-process, with no port."
```

## armadilha.rs

{{quiz:c5-trap-1}}

## incidente-um-erro-por-vez.log

{{quiz:c5-incident-1}}
