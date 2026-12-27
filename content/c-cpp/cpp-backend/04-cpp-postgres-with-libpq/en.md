+++
title = "PostgreSQL with libpq"
npc = "Master Bento Cofre"
hello = [
  "Behind my door the ledgers never lie.",
  "They only do exactly what you wrote, so write it carefully.",
]
after = "Values travel apart from the command, and every handle goes back to its owner."

[techniques.cpp-use-placeholders]
name = "Placeholders, never concatenated SQL"
desc = "Send values with `PQexecParams` as `$1`, `$2`, so input is never read as part of the command."

[techniques.cpp-own-every-libpq-handle]
name = "RAII for every libpq handle"
desc = "Give each `PGconn` and `PGresult` to a `std::unique_ptr` with the right deleter."

[techniques.cpp-one-transaction-per-use-case]
name = "One transaction per use case, rolled back on error"
desc = "Put the writes of one operation between `BEGIN` and `COMMIT`, and `ROLLBACK` when a step fails."

[techniques.cpp-set-a-statement-timeout]
name = "A statement timeout on every query"
desc = "Set `statement_timeout`, so the server cancels a query that runs too long."

+++

# Connecting

- `PQconnectdb` opens a connection.
- Check its status first.
- Free what you get.

## idea.md

```md
# Connecting
- libpq is the C library of PostgreSQL; C++ programs use it through `libpq-fe.h`.
- `PQconnectdb` takes a connection string, often from the `DATABASE_URL` variable, and returns a `PGconn`.
- It returns an object even when it fails: check `PQstatus` against `CONNECTION_OK` and read `PQerrorMessage`.
- `PQexec` runs a command and returns a `PGresult`; `PQresultStatus` tells how it ended, with values such as `PGRES_COMMAND_OK` and `PGRES_TUPLES_OK`.
- `PQntuples` counts the rows of a result, and `PQgetvalue` reads one cell.
- Every connection ends with `PQfinish`, and every result with `PQclear`.
- See it in Lambdaria: compare the sqlx queries with bound parameters in `crates/server/src/auth/session.rs`.
- See the PostgreSQL documentation, libpq, "Database Connection Control Functions" and "Command Execution Functions".
```

## connect.cpp

```cpp
#include <cstdlib>
#include <libpq-fe.h>
#include <print>

int main() {
    const char* url = std::getenv("DATABASE_URL");
    PGconn* connection = PQconnectdb(url != nullptr ? url : "");
    if (PQstatus(connection) != CONNECTION_OK) {
        std::println("cannot connect: {}", PQerrorMessage(connection));
        PQfinish(connection);
        return 1;
    }
    PGresult* result = PQexec(connection, "SELECT 40 + 2");
    if (PQresultStatus(result) == PGRES_TUPLES_OK) {
        std::println("answer: {}", PQgetvalue(result, 0, 0));
    }
    PQclear(result);
    PQfinish(connection);

    PGconn* wrong = PQconnectdb("colour=blue");
    std::println("ok: {}", PQstatus(wrong) == CONNECTION_OK);
    std::print("{}", PQerrorMessage(wrong));
    PQfinish(wrong);
    return 0;
}
```

```output
answer: 42
ok: false
invalid connection option "colour"
```

# Values apart from the command

- Glued text can change meaning.
- `$1` keeps values as values.
- Input is data, not SQL.

## idea.md

```md
# Values apart from the command
- Building SQL by adding strings lets a quote in the input end the string and add more SQL.
- `PQexecParams` sends the command with `$1`, `$2` and the values in a separate array.
- The server never reads a value as part of the command.
- Table and column names cannot be placeholders: choose them from a fixed list in your code.
```

## placeholders.cpp

```cpp
#include <cstdlib>
#include <libpq-fe.h>
#include <print>
#include <string>

void count_rows(const char* label, PGresult* result) {
    std::println("{}: {} rows", label, PQntuples(result));
    PQclear(result);
}

int main() {
    PGconn* connection = PQconnectdb(std::getenv("DATABASE_URL"));
    PQclear(PQexec(connection, "CREATE TABLE pets (owner text, name text)"));
    PQclear(PQexec(connection, "INSERT INTO pets VALUES ('ana','Bidu'), ('bia','Mel')"));

    const std::string input = "nobody' OR '1'='1";
    const std::string glued = "SELECT name FROM pets WHERE owner = '" + input + "'";
    count_rows("glued", PQexec(connection, glued.c_str()));

    const char* values[] = {input.c_str()};
    count_rows("bound", PQexecParams(connection, "SELECT name FROM pets WHERE owner = $1", 1,
                                     nullptr, values, nullptr, nullptr, 0));
    PQfinish(connection);
    return 0;
}
```

```output
glued: 2 rows
bound: 0 rows
```

## trap_sessions.cpp

{{quiz:c2-trap-1}}

# Handles with owners

- Each handle has a free call.
- An early return can skip it.
- A smart pointer cannot forget.

## idea.md

```md
# Handles with owners
- `std::unique_ptr` with a custom deleter calls `PQclear` or `PQfinish` when the owner leaves its scope.
- That happens on every path: a `return`, an exception or the end of the block.
- A deleter is a small struct with `operator()`.
- A `PGresult` keeps its own memory until `PQclear`.
```

## owned_handles.cpp

```cpp
#include <cstdlib>
#include <libpq-fe.h>
#include <memory>
#include <print>

struct CloseConnection {
    void operator()(PGconn* connection) const {
        std::println("PQfinish");
        PQfinish(connection);
    }
};
struct ClearResult {
    void operator()(PGresult* result) const {
        std::println("PQclear");
        PQclear(result);
    }
};
using Connection = std::unique_ptr<PGconn, CloseConnection>;
using Result = std::unique_ptr<PGresult, ClearResult>;

bool report(PGconn* connection, const char* sql) {
    const Result result{PQexec(connection, sql)};
    if (PQresultStatus(result.get()) != PGRES_TUPLES_OK) {
        std::println("query failed");
        return false;
    }
    std::println("value {}", PQgetvalue(result.get(), 0, 0));
    return true;
}

int main() {
    const Connection connection{PQconnectdb(std::getenv("DATABASE_URL"))};
    if (PQstatus(connection.get()) != CONNECTION_OK) {
        return 1;
    }
    if (report(connection.get(), "SELECT 7")) {
        report(connection.get(), "SELECT * FROM missing_table");
    }
    return 0;
}
```

```output
value 7
PQclear
query failed
PQclear
PQfinish
```

```notes
9 = "Printing only to show when each handle is freed."
```

## incident_memory.log

{{quiz:c3-incident-1}}

# Transactions and time limits

- All the writes, or none.
- `ROLLBACK` on any failure.
- A slow query must be cut.

## idea.md

```md
# Transactions and time limits
- `BEGIN` opens a transaction, `COMMIT` keeps its writes and `ROLLBACK` drops them.
- After an error inside a transaction, the server refuses further commands until it ends.
- Leaving it open keeps locks, and other sessions wait.
- `SET statement_timeout` makes the server cancel a command that runs longer, with SQLSTATE `57014`.
- Lambdaria sets one inside a transaction with `SET LOCAL`: see `limited_to` in `crates/server/src/db.rs`.
```

## move_stars.cpp

```cpp
#include <cstdlib>
#include <libpq-fe.h>
#include <memory>
#include <print>
#include <string>

struct ClearResult {
    void operator()(PGresult* result) const { PQclear(result); }
};
using Result = std::unique_ptr<PGresult, ClearResult>;

bool run(PGconn* connection, const char* sql) {
    const Result result{PQexec(connection, sql)};
    return PQresultStatus(result.get()) == PGRES_COMMAND_OK;
}

bool give_stars(PGconn* connection) {
    if (!run(connection, "BEGIN")) {
        return false;
    }
    if (!run(connection, "UPDATE players SET stars = stars + 5 WHERE name = 'bia'") ||
        !run(connection, "UPDATE players SET stars = stars - 5 WHERE name = 'ana'")) {
        run(connection, "ROLLBACK");
        return false;
    }
    return run(connection, "COMMIT");
}

int main() {
    PGconn* connection = PQconnectdb(std::getenv("DATABASE_URL"));
    run(connection, "CREATE TABLE players (name text, stars int CHECK (stars >= 0))");
    run(connection, "INSERT INTO players VALUES ('ana', 3), ('bia', 0)");
    std::println("moved: {}", give_stars(connection));

    const Result result{PQexec(connection, "SELECT name, stars FROM players ORDER BY name")};
    for (int row = 0; row < PQntuples(result.get()); ++row) {
        std::println("{} {}", PQgetvalue(result.get(), row, 0), PQgetvalue(result.get(), row, 1));
    }
    PQfinish(connection);
    return 0;
}
```

```output
moved: false
ana 3
bia 0
```

```notes
22 = "The second write fails the check, so the first one is undone."
```

## slow_query.cpp

```cpp
#include <cstdlib>
#include <libpq-fe.h>
#include <print>

void show(PGconn* connection, const char* sql) {
    PGresult* result = PQexec(connection, sql);
    const char* state = PQresultErrorField(result, PG_DIAG_SQLSTATE);
    std::println("{} {}", PQresStatus(PQresultStatus(result)), state != nullptr ? state : "-");
    PQclear(result);
}

int main() {
    PGconn* connection = PQconnectdb(std::getenv("DATABASE_URL"));
    show(connection, "SET statement_timeout = '100ms'");
    show(connection, "SELECT pg_sleep(5)");
    show(connection, "SELECT 1");
    PQfinish(connection);
    return 0;
}
```

```output
PGRES_COMMAND_OK -
PGRES_FATAL_ERROR 57014
PGRES_TUPLES_OK -
```

## incident_transaction.log

{{quiz:c4-incident-1}}

## incident_queue.log

{{quiz:c4-incident-2}}

# Pools and prepared statements

- Connections are costly.
- A pool reuses them.
- Prepare once, run often.

## idea.md

```md
# Pools and prepared statements
- Opening a connection takes a round trip and a process on the server: a server keeps a few open and lends them to requests.
- A pool needs a maximum and a waiting limit, and must give back a clean connection, with no open transaction.
- `PQprepare` sends the command once with a name; `PQexecPrepared` runs it with new values.
- One connection serves one thread at a time.
```

## prepared.cpp

```cpp
#include <cstdlib>
#include <libpq-fe.h>
#include <print>

int main() {
    PGconn* connection = PQconnectdb(std::getenv("DATABASE_URL"));
    PQclear(PQprepare(connection, "double_it", "SELECT $1::int * 2", 1, nullptr));
    for (const char* number : {"4", "21", "four"}) {
        const char* values[] = {number};
        PGresult* result = PQexecPrepared(connection, "double_it", 1, values, nullptr, nullptr, 0);
        if (PQresultStatus(result) == PGRES_TUPLES_OK) {
            std::println("{} -> {}", number, PQgetvalue(result, 0, 0));
        } else {
            std::println("{} -> refused", number);
        }
        PQclear(result);
    }
    PQfinish(connection);
    return 0;
}
```

```output
4 -> 8
21 -> 42
four -> refused
```
