+++
title = "PostgreSQL with PDO"
npc = "Master Greta Ledgerwood"
hello = [
  "I keep the vault, and I accept no sentence glued together from a stranger's words.",
  "Give me the question and the values apart, and tell me where the work begins and ends.",
]
after = "Now you can ask a database politely, and undo what you only half did."

[techniques.php-prepared-statements]
name = "Prepared statements"
desc = "The SQL goes with placeholders and the values travel apart from it."

[techniques.php-pdo-exception-mode]
name = "Exceptions as PDO's error mode"
desc = "A failed statement raises PDOException instead of returning false in silence."

[techniques.php-one-transaction-per-use-case]
name = "One transaction per use case"
desc = "The whole operation commits or rolls back together."
+++

# Opening the connection

- PDO is one interface to many databases.
- Since PHP 8.4, `PDO::connect` returns the driver's own class.

## ideia.md

```md
# The vault door
- `PDO::connect($dsn, $user, $password, $options)` returns a driver subclass, such as `Pdo\Pgsql`.
- Read the DSN and the password from the environment, never from the code.
- `ERRMODE_EXCEPTION`, the default since PHP 8.0, turns a failed statement into a `PDOException`.
- `ERRMODE_SILENT` raises nothing: the call returns `false`.
- `ATTR_EMULATE_PREPARES` off makes the server, not PHP, fill in the values.
```

```notes
2 = "See the manual, \"PDO\" and \"Pdo\\Pgsql\", and the RFC \"PDO driver specific subclasses\"."
```

## connect.php

```php
<?php

declare(strict_types=1);

$db = PDO::connect(
    (string) getenv('DATABASE_URL'),
    (string) getenv('DB_USER'),
    (string) getenv('DB_PASSWORD'),
    [PDO::ATTR_EMULATE_PREPARES => false],
);

echo $db::class, "\n";
echo $db->getAttribute(PDO::ATTR_ERRMODE) === PDO::ERRMODE_EXCEPTION ? "raises" : "quiet", "\n";

try {
    $db->query('SELECT * FROM shelves');
} catch (PDOException $e) {
    echo "SQLSTATE ", $e->getCode(), "\n";
}
```

```output
Pdo\Pgsql
raises
SQLSTATE 42P01
```

```notes
17 = "`getCode` gives the SQLSTATE; 42P01 is a missing table."
```

## incident-signup.log

{{quiz:c1-incident-1}}

# Placeholders, not glue

- The statement is written once; values are sent apart.
- Rows come back as arrays or objects.

## ideia.md

```md
# Question and values apart
- `prepare` takes SQL with named placeholders such as `:min`; `execute` takes the values in an array.
- A value is never read as SQL, whatever it contains.
- `fetch` returns one row or `false`; `fetchAll` returns every row.
- `FETCH_ASSOC` gives arrays keyed by column; map them by hand into a `readonly` class.
- `FETCH_CLASS` builds objects too, but fills properties by column name.
- `FETCH_COLUMN` and `FETCH_KEY_PAIR` shape the rows in other ways.
- Bound parameters in Lambdaria's Rust, with `sqlx`: `crates/server/src/auth/session.rs`.
```

```notes
2 = "Placeholders stand for values only, never for table or column names."
3 = "See the manual, \"Prepared statements and stored procedures\"."
```

## find.php

```php
<?php

declare(strict_types=1);

final readonly class Book
{
    public function __construct(public string $title, public int $pages) {}
}

$db = new PDO((string) getenv('DATABASE_URL'), (string) getenv('DB_USER'), (string) getenv('DB_PASSWORD'));
$db->exec('CREATE TABLE books (title text, pages int)');

$insert = $db->prepare('INSERT INTO books (title, pages) VALUES (:title, :pages)');
foreach ([['Emma', 474], ['Dune', 412], ['Pnin', 191]] as [$title, $pages]) {
    $insert->execute(['title' => $title, 'pages' => $pages]);
}

$long = $db->prepare('SELECT title, pages FROM books WHERE pages > :min ORDER BY title');
$long->execute(['min' => 300]);
foreach ($long->fetchAll(PDO::FETCH_ASSOC) as $row) {
    $book = new Book($row['title'], $row['pages']);
    echo $book->title, " ", $book->pages, "\n";
}
```

```output
Dune 412
Emma 474
```

```notes
13 = "Prepared once and executed for each book."
```

# All or nothing

- A transaction groups statements into one unit.
- Any failure must undo the whole group.

## ideia.md

```md
# One use case, one transaction
- Outside a transaction, each statement commits on its own.
- `beginTransaction` opens one; `commit` keeps the work; `rollBack` discards it.
- A helper that takes a callable keeps the three calls in one place.
- `inTransaction` says whether one is open.
- The same idea in Lambdaria's Rust: `limited_to`, in `crates/server/src/db.rs`.
```

```notes
2 = "See the manual, \"Transactions and auto-commit\"."
3 = "The caller cannot forget a step."
```

## transfer.php

```php
<?php

declare(strict_types=1);

function transaction(PDO $db, callable $work): void
{
    $db->beginTransaction();
    try {
        $work();
        $db->commit();
    } catch (Throwable $e) {
        $db->rollBack();
        throw $e;
    }
}

$db = new PDO((string) getenv('DATABASE_URL'), (string) getenv('DB_USER'), (string) getenv('DB_PASSWORD'));
$db->exec('CREATE TABLE accounts (name text, cents int CHECK (cents >= 0))');
$db->exec("INSERT INTO accounts VALUES ('ana', 500), ('bia', 100)");

try {
    transaction($db, function () use ($db): void {
        $db->exec("UPDATE accounts SET cents = cents + 900 WHERE name = 'bia'");
        $db->exec("UPDATE accounts SET cents = cents - 900 WHERE name = 'ana'");
    });
} catch (PDOException $e) {
    echo "refused ", $e->getCode(), "\n";
}

$rows = $db->query('SELECT name, cents FROM accounts ORDER BY name');
foreach ($rows === false ? [] : $rows->fetchAll(PDO::FETCH_ASSOC) as $row) {
    echo $row['name'], " ", $row['cents'], "\n";
}
echo $db->inTransaction() ? "open" : "closed", "\n";
```

```output
refused 23514
ana 500
bia 100
closed
```

```notes
11 = "Undo first, then pass the failure on."
```

## stock.php

{{quiz:c3-trap-1}}

## incident-order.log

{{quiz:c3-incident-1}}

# Count your queries

- A query inside a loop grows with the data.
- One query can fetch the rows for many keys.

## ideia.md

```md
# One trip, not many
- Running a query for each row of another query is the N+1 problem.
- Gather the keys first, then ask once: `WHERE author_id = ANY(:ids::int[])`.
- The array is sent as one parameter, a text such as `{1,2,3}`.
- A join is the other way out, when you want the rows side by side.
- Counting the queries in a test catches the growth early.
```

```notes
3 = "PostgreSQL turns the text into an array."
```

## shelf.php

```php
<?php

declare(strict_types=1);

$db = new PDO((string) getenv('DATABASE_URL'), (string) getenv('DB_USER'), (string) getenv('DB_PASSWORD'));
$db->exec('CREATE TABLE authors (id int, name text)');
$db->exec('CREATE TABLE books (author_id int, title text)');
$db->exec("INSERT INTO authors VALUES (1, 'Austen'), (2, 'Lispector')");
$db->exec("INSERT INTO books VALUES (1, 'Emma'), (2, 'Perto'), (1, 'Persuasion')");

$authors = $db->query('SELECT id, name FROM authors ORDER BY id');
$authors = $authors === false ? [] : $authors->fetchAll(PDO::FETCH_KEY_PAIR);

$ids = '{' . implode(',', array_keys($authors)) . '}';
$books = $db->prepare('SELECT author_id, title FROM books WHERE author_id = ANY(:ids::int[]) ORDER BY title');
$books->execute(['ids' => $ids]);

$titles = [];
foreach ($books->fetchAll(PDO::FETCH_ASSOC) as $row) {
    $titles[$row['author_id']][] = $row['title'];
}
foreach ($authors as $id => $name) {
    echo $name, ": ", implode(', ', $titles[$id] ?? []), "\n";
}
echo "queries: 2\n";
```

```output
Austen: Emma, Persuasion
Lispector: Perto
queries: 2
```

```notes
12 = "`FETCH_KEY_PAIR` turns two columns into id => name."
```

## incident-page.log

{{quiz:c4-incident-1}}

# Extra: a database for tests

- SQLite can live in memory, so a test starts empty.
- Query builders and ORMs sit on top of PDO.

## ideia.md

```md
# A throwaway vault
- `new PDO('sqlite::memory:')` creates a database that lives as long as the connection.
- No server and no cleanup: handy for quick tests of your own queries.
- It is another database, with its own types and SQL; test against PostgreSQL what depends on it.
- Query builders write the SQL; ORMs map rows to objects.
- Both still send prepared statements when used properly.
```

```notes
3 = "A green test on SQLite is not a promise about PostgreSQL."
```

## memory.php

```php
<?php

declare(strict_types=1);

$db = new PDO('sqlite::memory:');
$db->exec('CREATE TABLE tags (name TEXT UNIQUE)');

$add = $db->prepare('INSERT OR IGNORE INTO tags (name) VALUES (?)');
foreach (['php', 'sql', 'php'] as $name) {
    $add->execute([$name]);
}

$count = $db->query('SELECT count(*) FROM tags');
echo $count === false ? 0 : (int) $count->fetchColumn(), " tags\n";
```

```output
2 tags
```

```notes
8 = "`?` is the positional form of a placeholder."
```

## incident-release.log

{{quiz:c5-incident-1}}
