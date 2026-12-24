+++
title = "sqlx and PostgreSQL"
npc = "Master Helena Comporta"
hello = [
  "Welcome to the Lock. Here a few gates let many boats through, every boat goes back the way it came, and a crossing only counts once it reaches the other side.",
  "Today you learn to open the pool, to pass values without pasting them into SQL, to read rows into structs, to handle `NULL`, and to change several things in one transaction.",
]
after = "Good crossing. Every value was bound, every change went through whole or came back whole, and no gate was left stuck."

[techniques.bind-never-paste]
name = "Bind the value, never paste it"
desc = "Outside input goes into a query through `.bind` and `$1`, never through `format!` inside the SQL text. A bound value is only data, and the text of the query does not change with it."

[techniques.null-column-is-option]
name = "A `NULL` column is an `Option`"
desc = "If the column accepts `NULL`, the struct field is `Option<T>`. With a plain `T`, reading fails at run time, when the row with `NULL` arrives."

[techniques.one-transaction-per-change]
name = "One transaction per change"
desc = "A change that takes several commands runs inside one transaction, with `commit` at the end. An early return or a panic drops the transaction, and the rollback undoes everything."

[techniques.pool-is-a-budget]
name = "The pool is a budget"
desc = "The pool has a fixed number of connections, and `acquire_timeout` caps the wait. Give the connection back soon, without holding it during slow work, so the next request does not run out of time."
+++

# Pool, `query` and fetches

- The pool opens a few connections and lends them to each query.
- `execute` runs a command, and `fetch_*` brings rows back.
- Each fetch says "no row" its own way.

## ideia.md

```md
# Pool, `query` and fetches
- Opening a connection takes time, so the `PgPool` keeps a few open and lends them to each query. `max_connections` caps how many exist.
- With all in use, the caller waits. `acquire_timeout` says for how long, and after it the request fails with a pool error.
- `sqlx::query("...")` only builds the command. Nothing runs until the `.await` of a final method, like `execute`.
- `fetch_all` returns every row in a `Vec`. `fetch_one` returns exactly one, or `RowNotFound`. `fetch_optional` returns an `Option`, and zero rows is a normal answer.
- See it in Lambdaria: `connect` in `crates/server/src/db.rs` caps the pool at 10 connections and the wait at 5 seconds.
- See Rust Book ch. 9 and 17.
```

## pool_and_rows.rs

```rust
use std::time::Duration;

use sqlx::Row;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let pool = PgPoolOptions::new()
        .max_connections(3)
        .acquire_timeout(Duration::from_secs(2))
        .connect(&url)
        .await?;
    sqlx::query("CREATE TABLE lanterns (id BIGINT PRIMARY KEY, name TEXT NOT NULL, oil_ml INT NOT NULL)")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO lanterns VALUES (1, 'north pier', 400), (2, 'reef', 250)")
        .execute(&pool)
        .await?;
    let row = sqlx::query("SELECT count(*) AS total FROM lanterns")
        .fetch_one(&pool)
        .await?;
    let total: i64 = row.get("total");
    println!("lanterns: {total}");
    Ok(())
}
```

```output
lanterns: 2
```

```notes
10 = "The pool never opens more than 3 connections at once."
11 = "A caller that finds all 3 busy waits 2 seconds at most, then gets an error."
17 = "`execute` runs a command that brings back no rows."
21 = "`fetch_one` expects exactly one row. `count(*)` always gives one."
23 = "`get` names the column and the Rust type. A wrong one panics, and `try_get` returns a `Result`."
```

## fetch_shapes.rs

```rust
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    sqlx::query("CREATE TABLE lanterns (id BIGINT PRIMARY KEY, name TEXT NOT NULL)")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO lanterns VALUES (1, 'north pier'), (2, 'reef'), (3, 'old mill')")
        .execute(&pool)
        .await?;

    let all = sqlx::query("SELECT name FROM lanterns ORDER BY id")
        .fetch_all(&pool)
        .await?;
    println!("all: {} rows", all.len());

    let maybe = sqlx::query("SELECT name FROM lanterns WHERE id = 99")
        .fetch_optional(&pool)
        .await?;
    println!("optional has a row: {}", maybe.is_some());

    let strict = sqlx::query("SELECT name FROM lanterns WHERE id = 99")
        .fetch_one(&pool)
        .await;
    if let Err(error) = strict {
        println!("fetch_one: {error}");
    }
    Ok(())
}
```

```output
all: 3 rows
optional has a row: false
fetch_one: no rows returned by a query that expected to return at least one row
```

```notes
15 = "`fetch_all` gives every row, in the order the query asked for."
20 = "`fetch_optional` turns \"no row\" into `None`. No error."
24 = "The same query with `fetch_one` fails, because it promised at least one row."
```

## incidente-fila-do-pool.log

{{quiz:c1-incident-1}}

# Binds and SQL injection

- A value pasted into the SQL text can become part of the command.
- A bind sends the value on the side, and the text only has `$1`, `$2`.
- Since sqlx 0.9, `query` only takes literal text without an explicit sign-off.

## ideia.md

```md
# Binds and SQL injection
- When `format!` puts a value into the query text, the database receives all of it as SQL and cannot tell what the programmer wrote from what came from outside. A quote or an `OR` in the input changes the command. That is SQL injection.
- A bind keeps the two apart: the text has `$1`, `$2`, and `.bind(value)` sends the value another way. It arrives as data, whatever it contains.
- The holes are numbered, and the order of the `.bind` calls follows the numbering. A bind works for values, not for a table or column name.
- sqlx 0.9 only takes a `&'static str` in `query`. To pass a `String` built on the spot you must wrap it in `AssertSqlSafe`, which says "I checked this text". In code you read, that name is the cue to look closely.
- For filters that change shape, `QueryBuilder` joins text and binds without pasting values.
- See it in Lambdaria: the queries in `crates/server/src/db.rs` are literals, except the `SET LOCAL statement_timeout` one, built from a number and passed with `AssertSqlSafe`, and ADR 022 covers how the server uses sqlx.
- See Rust Book ch. 9.
```

## bound_value.rs

```rust
use sqlx::Row;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    sqlx::query("CREATE TABLE lanterns (id BIGINT PRIMARY KEY, name TEXT NOT NULL, oil_ml INT NOT NULL)")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO lanterns (id, name, oil_ml) VALUES ($1, $2, $3)")
        .bind(7_i64)
        .bind("Mara's cove")
        .bind(300_i32)
        .execute(&pool)
        .await?;
    let row = sqlx::query("SELECT oil_ml FROM lanterns WHERE name = $1")
        .bind("Mara's cove")
        .fetch_one(&pool)
        .await?;
    println!("oil: {}", row.get::<i32, _>("oil_ml"));
    Ok(())
}
```

```output
oil: 300
```

```notes
11 = "The text only has holes, `$1` to `$3`. The values travel apart from it."
13 = "The apostrophe in the name needs no care: a bound value is data, never SQL."
17 = "The same hole works in a filter."
```

## pasted_filter.rs

```rust
use sqlx::AssertSqlSafe;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    sqlx::query("CREATE TABLE lanterns (id BIGINT PRIMARY KEY, name TEXT NOT NULL)")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO lanterns VALUES (1, 'north pier'), (2, 'reef'), (3, 'old mill')")
        .execute(&pool)
        .await?;

    let wanted = "none' OR 'a' = 'a";
    let pasted = format!("SELECT name FROM lanterns WHERE name = '{wanted}'");
    println!("{pasted}");
    let leaked = sqlx::query(AssertSqlSafe(pasted)).fetch_all(&pool).await?;
    println!("pasted: {} rows", leaked.len());

    let bound = sqlx::query("SELECT name FROM lanterns WHERE name = $1")
        .bind(wanted)
        .fetch_all(&pool)
        .await?;
    println!("bound: {} rows", bound.len());
    Ok(())
}
```

```output
SELECT name FROM lanterns WHERE name = 'none' OR 'a' = 'a'
pasted: 3 rows
bound: 0 rows
```

```notes
16 = "`format!` puts the input inside the SQL text, so its quote ends the string and `OR` becomes part of the command."
18 = "`AssertSqlSafe` tells sqlx \"I checked this text\". Here it only shows the damage."
21 = "With a bind, the same input is just a name that matches nothing."
```

## armadilha.rs

{{quiz:c2-trap-1}}

# `query_as`, `FromRow` and `NULL`

- `query_as` turns each row into a struct through `FromRow`.
- The field type must match the column.
- A column that accepts `NULL` needs `Option<T>`.

## ideia.md

```md
# `query_as`, `FromRow` and `NULL`
- `query_as::<_, T>("...")` runs the query and turns each row into a `T`. With `#[derive(sqlx::FromRow)]`, each struct field is linked to the column of the same name.
- The field type matches the column's: `BIGINT` is `i64`, `INT` is `i32`, `TEXT` is `String`, `BOOLEAN` is `bool`.
- A column that accepts `NULL`, like the coupon not every order has, becomes `Option<T>`. A `String` in a field whose row has `NULL` compiles and the query runs, but reading fails at the moment that row arrives.
- The check happens at run time, so a wrong column name or a different type only shows up when the query runs. Every query needs a test that runs it.
- List the columns instead of `SELECT *`: the struct stops depending on columns someone adds to the table later.
- See Rust Book ch. 9.
```

## row_to_struct.rs

```rust
use sqlx::FromRow;
use sqlx::postgres::PgPoolOptions;

#[derive(Debug, FromRow)]
struct Lantern {
    id: i64,
    name: String,
    keeper: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    sqlx::query("CREATE TABLE lanterns (id BIGINT PRIMARY KEY, name TEXT NOT NULL, keeper TEXT)")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO lanterns VALUES (1, 'north pier', 'Ines'), (2, 'reef', NULL)")
        .execute(&pool)
        .await?;

    let rows: Vec<Lantern> = sqlx::query_as("SELECT id, name, keeper FROM lanterns ORDER BY id")
        .fetch_all(&pool)
        .await?;
    for lantern in &rows {
        println!("{lantern:?}");
    }
    let unattended = rows.iter().filter(|lantern| lantern.keeper.is_none()).count();
    println!("without a keeper: {unattended}");
    Ok(())
}
```

```output
Lantern { id: 1, name: "north pier", keeper: Some("Ines") }
Lantern { id: 2, name: "reef", keeper: None }
without a keeper: 1
```

```notes
4 = "`FromRow` links each field to the column with the same name."
8 = "The column accepts `NULL`, so the field is an `Option`."
22 = "`query_as` builds one `Lantern` per row. The columns are listed by name, not with `*`."
28 = "`NULL` came back as `None`, an ordinary value to test."
```

## unexpected_null.rs

```rust
use sqlx::FromRow;
use sqlx::postgres::PgPoolOptions;

#[derive(Debug, FromRow)]
struct Lantern {
    id: i64,
    keeper: String,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    sqlx::query("CREATE TABLE lanterns (id BIGINT PRIMARY KEY, keeper TEXT)")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO lanterns VALUES (1, 'Ines'), (2, NULL)")
        .execute(&pool)
        .await?;

    let result: Result<Vec<Lantern>, sqlx::Error> =
        sqlx::query_as("SELECT id, keeper FROM lanterns ORDER BY id")
            .fetch_all(&pool)
            .await;
    match result {
        Ok(rows) => println!("{} rows", rows.len()),
        Err(error) => println!("failed: {error}"),
    }
    Ok(())
}
```

```output
failed: error occurred while decoding column "keeper": unexpected null; try decoding as an `Option`
```

```notes
7 = "The field says the value is always there, but the column does not."
17 = "The second row has no keeper."
27 = "It compiled and the query ran. The mismatch shows up only while decoding the rows."
```

## incidente-lista-de-marujos.log

{{quiz:c3-incident-1}}

# Transactions: `begin`, `commit` and rollback

- Without a transaction, each command is committed by itself.
- `begin` opens the transaction, and `commit` confirms it all at once.
- A transaction dropped without `commit` is undone.

## ideia.md

```md
# Transactions: `begin`, `commit` and rollback
- Without a transaction, each command is committed as it runs. Two `UPDATE`s in a row are two independent changes, and a failure in the second leaves the first stored.
- `pool.begin().await?` takes a connection and opens the transaction. Each command passes `&mut *tx` instead of the pool, so all use the same connection.
- `tx.commit().await?` confirms everything at once. If `tx` goes out of scope without a commit, through an early `?` or a panic, `Drop` does the rollback and nothing done inside stays. `tx.rollback()` undoes on purpose.
- The transaction holds a pool connection while it lives, so slow work, like a network call, stays out of it.
- See Rust Book ch. 17.
```

## commit_or_drop.rs

```rust
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

async fn oil(pool: &PgPool) -> Result<i32, sqlx::Error> {
    sqlx::query_scalar("SELECT oil_ml FROM lanterns WHERE id = 1")
        .fetch_one(pool)
        .await
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    sqlx::query("CREATE TABLE lanterns (id BIGINT PRIMARY KEY, oil_ml INT NOT NULL)")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO lanterns VALUES (1, 400)")
        .execute(&pool)
        .await?;

    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE lanterns SET oil_ml = oil_ml - 100 WHERE id = 1")
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    println!("after commit: {}", oil(&pool).await?);

    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE lanterns SET oil_ml = oil_ml - 150 WHERE id = 1")
        .execute(&mut *tx)
        .await?;
    drop(tx);
    println!("after drop: {}", oil(&pool).await?);
    Ok(())
}
```

```output
after commit: 300
after drop: 300
```

```notes
21 = "`begin` takes a pool connection and opens a transaction on it."
23 = "The command goes through the transaction, not the pool."
25 = "`commit` makes the change permanent."
32 = "Dropping without `commit` rolls back. The 150 ml never happened."
```

## half_written.rs

```rust
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

async fn move_loose(pool: &PgPool, ml: i32) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE lanterns SET oil_ml = oil_ml - $1 WHERE id = 1")
        .bind(ml)
        .execute(pool)
        .await?;
    sqlx::query("UPDATE lanterns SET oil_ml = oil_ml + $1 WHERE id = 2")
        .bind(ml)
        .execute(pool)
        .await?;
    Ok(())
}

async fn move_safe(pool: &PgPool, ml: i32) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE lanterns SET oil_ml = oil_ml - $1 WHERE id = 1")
        .bind(ml)
        .execute(&mut *tx)
        .await?;
    sqlx::query("UPDATE lanterns SET oil_ml = oil_ml + $1 WHERE id = 2")
        .bind(ml)
        .execute(&mut *tx)
        .await?;
    tx.commit().await
}

async fn levels(pool: &PgPool) -> Result<Vec<i32>, sqlx::Error> {
    sqlx::query_scalar("SELECT oil_ml FROM lanterns ORDER BY id")
        .fetch_all(pool)
        .await
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    sqlx::query("CREATE TABLE lanterns (id BIGINT PRIMARY KEY, oil_ml INT NOT NULL CHECK (oil_ml BETWEEN 0 AND 500))")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO lanterns VALUES (1, 300), (2, 450)")
        .execute(&pool)
        .await?;

    let loose = move_loose(&pool, 100).await;
    println!("loose: {} {:?}", loose.is_err(), levels(&pool).await?);
    let safe = move_safe(&pool, 100).await;
    println!("safe: {} {:?}", safe.is_err(), levels(&pool).await?);
    Ok(())
}
```

```output
loose: true [200, 450]
safe: true [200, 450]
```

```notes
4 = "Each `execute` on the pool commits itself."
9 = "Lantern 2 would pass 500, so `CHECK` refuses and `?` returns. Lantern 1 already lost its oil."
26 = "The early return skips `commit`, and the first update is undone."
```

## incidente-mudanca-pela-metade.log

{{quiz:c4-incident-1}}

# Going deeper: migrations and checked macros

- A migration is a numbered SQL file, applied only once.
- `sqlx::migrate!` embeds the files in the binary.
- `query!` checks the SQL at compile time, and offline mode keeps the database's answer.

## ideia.md

```md
# Going deeper: migrations and checked macros
- A migration is a SQL file with a version number that changes the schema. sqlx keeps in the `_sqlx_migrations` table the version of each applied migration and a checksum of its text.
- `Migrator::run` applies only what is missing, in version order, each migration in its own transaction. Running again does nothing. The examples build the migrations in code so they need no files.
- `sqlx::migrate!("./migrations")` reads the folder during compilation and embeds files and checksums in the binary, which needs no SQL next to it. We do not run that macro here, because it reads a folder of the project.
- Editing an applied file changes its checksum, and `run` refuses with `VersionMismatch`. A new change goes in a new file. `set_ignore_missing(true)` accepts migrations the database has and the binary does not know, which lets a server go back one version.
- The `query!` and `query_as!` macros connect to the database during compilation, through `DATABASE_URL`, and check the SQL, the binds and the column types. A mistake becomes a compile error. We do not run them either: compiling the examples has no database with your schema.
- In offline mode, `cargo sqlx prepare` (from `sqlx-cli`, outside the examples' pin) saves the database's answers in `.sqlx/` files, and `SQLX_OFFLINE=true` makes the build use those files. The cost is keeping them in step with the schema.
- See it in Lambdaria: ADR 022 chose text queries, without the macros, so the build needs no database. The migrations live in `crates/server/migrations/`, and `migrate` in `crates/server/src/db.rs` embeds them.
```

## migrate_twice.rs

```rust
use std::borrow::Cow;

use sqlx::SqlSafeStr;
use sqlx::migrate::{Migration, MigrationType, Migrator};
use sqlx::postgres::PgPoolOptions;

fn migrator() -> Migrator {
    let create = Migration::new(
        1,
        Cow::Borrowed("create lanterns"),
        MigrationType::Simple,
        "CREATE TABLE lanterns (id BIGINT PRIMARY KEY, name TEXT NOT NULL)".into_sql_str(),
        false,
    );
    let add_keeper = Migration::new(
        2,
        Cow::Borrowed("add keeper"),
        MigrationType::Simple,
        "ALTER TABLE lanterns ADD COLUMN keeper TEXT".into_sql_str(),
        false,
    );
    Migrator {
        migrations: Cow::Owned(vec![create, add_keeper]),
        ..Migrator::DEFAULT
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("DATABASE_URL")?;
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    for round in 1..=2 {
        migrator().run(&pool).await?;
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM _sqlx_migrations")
            .fetch_one(&pool)
            .await?;
        println!("run {round}: {count} applied");
    }
    let applied: Vec<(i64, String)> =
        sqlx::query_as("SELECT version, description FROM _sqlx_migrations ORDER BY version")
            .fetch_all(&pool)
            .await?;
    println!("{applied:?}");
    Ok(())
}
```

```output
run 1: 2 applied
run 2: 2 applied
[(1, "create lanterns"), (2, "add keeper")]
```

```notes
8 = "Version 1 and the SQL text. The checksum of the text is computed here."
24 = "The real project reads numbered `.sql` files instead. Here they are built in code, so the example needs no files."
33 = "`run` applies what is missing, in version order. The second round finds nothing to do."
34 = "sqlx keeps its own table with the version and checksum of each applied migration."
```

## edited_migration.rs

```rust
use std::borrow::Cow;

use sqlx::SqlSafeStr;
use sqlx::migrate::{Migration, MigrationType, Migrator};
use sqlx::postgres::PgPoolOptions;

fn migrator(sql: &'static str) -> Migrator {
    let first = Migration::new(
        1,
        Cow::Borrowed("create lanterns"),
        MigrationType::Simple,
        sql.into_sql_str(),
        false,
    );
    Migrator {
        migrations: Cow::Owned(vec![first]),
        ..Migrator::DEFAULT
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("DATABASE_URL")?;
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;

    let original = "CREATE TABLE lanterns (id BIGINT PRIMARY KEY)";
    migrator(original).run(&pool).await?;
    println!("original applied");

    let edited = "CREATE TABLE lanterns (id BIGINT PRIMARY KEY, name TEXT)";
    match migrator(edited).run(&pool).await {
        Ok(()) => println!("edited applied"),
        Err(error) => println!("refused: {error}"),
    }
    Ok(())
}
```

```output
original applied
refused: migration 1 was previously applied but has been modified
```

```notes
27 = "The first run records version 1 with the checksum of this text."
30 = "Same version, different text."
33 = "The checksum no longer matches, so `run` refuses. A change goes in a new migration."
```
