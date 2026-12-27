+++
title = "Races between requests"
npc = "Master Imelda Stroud"
hello = [
  "Two clerks read the same page of my ledger. Both mean well.",
  "By evening, one of their entries has vanished.",
]
after = "Now you ask who else is writing before you write. Keep asking."

[techniques.php-atomic-update]
name = "Atomic UPDATE"
desc = "The change and its condition go in one statement, and the row count says whether it happened."

[techniques.php-select-for-update]
name = "FOR UPDATE for check-then-act"
desc = "The row is locked from the read that decides until the commit."

[techniques.php-version-column]
name = "Version column"
desc = "A write succeeds only if the row still has the version that was read."

[techniques.php-flock-shared-file]
name = "flock around shared files"
desc = "Each process takes the lock before it reads or writes the file."

[techniques.php-idempotent-retry]
name = "Idempotency key"
desc = "A repeated request carries the same key, and the database refuses to apply it twice."
+++

# Read, decide, write

- Workers share the database, and their steps interleave.
- A value read a moment ago may already be old.

## ideia.md

```md
# The lost update
- Two requests can run the same code on the same row at the same time.
- Each reads the value, computes in PHP and writes the result.
- The second write is based on the old value and erases the first.
- Testing alone does not show it: it needs two requests in the wrong order.
- Compare the core masters "Transactions, ACID and isolation" and "Idempotency in payments".
```

```panel
kind = "flow"
title = "One bad order"
steps = [
  "A reads 100",
  "B reads 100",
  "A writes 70",
  "B writes 50",
]
```

## lost.php

```php
<?php

declare(strict_types=1);

function connect(): PDO
{
    return new PDO(
        (string) getenv("DATABASE_URL"),
        (string) getenv("DB_USER"),
        (string) getenv("DB_PASSWORD"),
    );
}

function points(PDO $db): int
{
    $result = $db->query("SELECT points FROM card WHERE id = 1");

    return $result === false ? 0 : (int) $result->fetchColumn();
}

$a = connect();
$b = connect();
$a->exec("CREATE TABLE card (id int PRIMARY KEY, points int NOT NULL)");
$a->exec("INSERT INTO card VALUES (1, 100)");

$seenByA = points($a);
$seenByB = points($b);
$a->exec("UPDATE card SET points = " . ($seenByA - 30) . " WHERE id = 1");
$b->exec("UPDATE card SET points = " . ($seenByB - 50) . " WHERE id = 1");

echo "points: ", points($a), "\n";
```

```output
points: 50
```

```notes
22 = "The two connections play two requests."
31 = "30 and 50 were spent from 100, and one spend is gone."
```

## incident-likes.log

{{quiz:c1-incident-1}}

# One statement

- The database can compute and check inside the `UPDATE`.
- `rowCount()` tells whether a row changed.

## ideia.md

```md
# Let the database decide
- `SET free = free - 1` computes from the current row, not from an old copy.
- A condition in `WHERE` makes the check part of the same statement.
- A second writer of that row waits for the first, then tests the condition again.
- `rowCount()` returns 1 when it happened and 0 when the condition failed.
- With 0, say so to the client: do not pretend it worked.
- See the PHP manual, "PDOStatement::rowCount".
```

## atomic.php

```php
<?php

declare(strict_types=1);

function connect(): PDO
{
    return new PDO(
        (string) getenv("DATABASE_URL"),
        (string) getenv("DB_USER"),
        (string) getenv("DB_PASSWORD"),
    );
}

$db = connect();
$db->exec("CREATE TABLE room (id int PRIMARY KEY, free int NOT NULL)");
$db->exec("INSERT INTO room VALUES (1, 2)");

$take = $db->prepare(
    "UPDATE room SET free = free - 1 WHERE id = :id AND free > 0"
);

foreach (["Ana", "Bia", "Caio"] as $guest) {
    $take->execute(["id" => 1]);
    echo "$guest: ", $take->rowCount() === 1 ? "booked" : "full", "\n";
}
```

```output
Ana: booked
Bia: booked
Caio: full
```

```notes
19 = "The check and the change cannot be separated by another request."
24 = "The row count is the answer."
```

## incident-sale.log

{{quiz:c2-incident-1}}

# Locking and versions

- `SELECT ... FOR UPDATE` holds a row until the transaction ends.
- A version column detects that someone else wrote first.

## ideia.md

```md
# Two kinds of lock
- When the decision needs PHP code, lock the row while you decide: pessimistic locking.
- `FOR UPDATE` locks the rows the query returns, until commit or rollback.
- Another `FOR UPDATE` on them waits; with `NOWAIT` it fails at once.
- With `SKIP LOCKED`, the query passes over the locked rows instead.
- Optimistic locking holds no lock while you read and decide: the `UPDATE` asks for the version that was read.
- If it changes 0 rows, read again and decide again.
- See the PostgreSQL documentation, "Explicit Locking".
```

## row_lock.php

```php
<?php

declare(strict_types=1);

function connect(): PDO
{
    return new PDO(
        (string) getenv("DATABASE_URL"),
        (string) getenv("DB_USER"),
        (string) getenv("DB_PASSWORD"),
    );
}

$a = connect();
$b = connect();
$a->exec("CREATE TABLE seat (id int PRIMARY KEY)");
$a->exec("INSERT INTO seat VALUES (12)");

$a->beginTransaction();
$a->query("SELECT id FROM seat WHERE id = 12 FOR UPDATE");

$b->beginTransaction();
try {
    $b->query("SELECT id FROM seat WHERE id = 12 FOR UPDATE NOWAIT");
} catch (PDOException $e) {
    echo "B refused: ", $e->getCode(), "\n";
    $b->rollBack();
}

$a->commit();
$b->beginTransaction();
$b->query("SELECT id FROM seat WHERE id = 12 FOR UPDATE NOWAIT");
echo "B has the row\n";
$b->commit();
```

```output
B refused: 55P03
B has the row
```

```notes
20 = "A holds the row from here."
26 = "`55P03` is PostgreSQL's \"lock not available\"."
```

## version.php

```php
<?php

declare(strict_types=1);

function connect(): PDO
{
    return new PDO(
        (string) getenv("DATABASE_URL"),
        (string) getenv("DB_USER"),
        (string) getenv("DB_PASSWORD"),
    );
}

$db = connect();
$db->exec("CREATE TABLE page (id int PRIMARY KEY, body text, version int)");
$db->exec("INSERT INTO page VALUES (1, 'draft', 1)");

$save = $db->prepare(
    "UPDATE page SET body = :body, version = version + 1
     WHERE id = 1 AND version = :read"
);

// Ana and Bia both opened the page at version 1.
foreach (["Ana", "Bia"] as $editor) {
    $save->execute(["body" => "text by $editor", "read" => 1]);
    echo "$editor: ", $save->rowCount() === 1 ? "saved" : "conflict", "\n";
}
```

```output
Ana: saved
Bia: conflict
```

```notes
20 = "The write names the version it started from."
26 = "Bia is told, instead of erasing Ana's text."
```

## signup.php

{{quiz:c3-trap-1}}

# Files, sessions and retries

- `flock` makes processes take turns at a file.
- An idempotency key makes a repeated request harmless.

## ideia.md

```md
# Other shared things
- `flock($handle, LOCK_EX)` waits for the exclusive lock of a file; `LOCK_NB` refuses instead.
- The lock is advisory: it only stops code that also asks for it.
- The default session handler locks the session file while the session is open.
- So two requests of one user take turns.
- A client that retries a POST sends the same key; a unique column accepts it only once.
- See the PHP manual, "flock" and "Sessions".
```

## file_lock.php

```php
<?php

declare(strict_types=1);

$path = __DIR__ . "/sales.csv";
$first = fopen($path, "c");
$second = fopen($path, "c");
if ($first === false || $second === false) {
    exit(1);
}

var_dump(flock($first, LOCK_EX));
var_dump(flock($second, LOCK_EX | LOCK_NB));
flock($first, LOCK_UN);
var_dump(flock($second, LOCK_EX | LOCK_NB));
```

```output
bool(true)
bool(false)
bool(true)
```

```notes
13 = "The first handle already holds the lock."
14 = "Once released, the second one gets it."
```

## retry_post.php

```php
<?php

declare(strict_types=1);

function connect(): PDO
{
    return new PDO(
        (string) getenv("DATABASE_URL"),
        (string) getenv("DB_USER"),
        (string) getenv("DB_PASSWORD"),
    );
}

$db = connect();
$db->exec("CREATE TABLE gift (key text PRIMARY KEY, cents int NOT NULL)");

$give = $db->prepare(
    "INSERT INTO gift VALUES (:key, :cents) ON CONFLICT (key) DO NOTHING"
);

foreach (["k-81", "k-81", "k-82"] as $key) {
    $give->execute(["key" => $key, "cents" => 500]);
    echo "$key: ", $give->rowCount() === 1 ? "applied" : "repeated", "\n";
}
```

```output
k-81: applied
k-81: repeated
k-82: applied
```

```notes
15 = "The primary key is what refuses the repeat."
```

## incident-dashboard.log

{{quiz:c4-incident-1}}

# Extra: locks between machines

- A lock in PHP memory protects nothing.
- Workers agree through something they all reach.

## ideia.md

```md
# Distributed locks
- A variable is private to one request, so it cannot lock anything.
- `flock` covers only the processes of one machine.
- With several servers, use a shared one: a database or a cache server.
- PostgreSQL has advisory locks: a number your application gives a meaning to.
- `pg_advisory_lock` belongs to the session; `pg_advisory_xact_lock` belongs to the transaction.
- A lock kept as a key in a cache server needs an expiry, or a dead owner holds it forever.
- Session advisory locks end when the connection closes.
```

## advisory.php

```php
<?php

declare(strict_types=1);

function connect(): PDO
{
    return new PDO(
        (string) getenv("DATABASE_URL"),
        (string) getenv("DB_USER"),
        (string) getenv("DB_PASSWORD"),
    );
}

function tryLock(PDO $db): string
{
    $result = $db->query("SELECT pg_try_advisory_lock(7)");

    return $result !== false && $result->fetchColumn() ? "got it" : "busy";
}

$serverA = connect();
$serverB = connect();
echo "A: ", tryLock($serverA), "\n";
echo "B: ", tryLock($serverB), "\n";
$serverA->query("SELECT pg_advisory_unlock(7)");
echo "B: ", tryLock($serverB), "\n";
```

```output
A: got it
B: busy
B: got it
```

```notes
16 = "7 stands for one job, such as the nightly closing."
24 = "B gets it only after A lets go."
```
