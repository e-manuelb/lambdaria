+++
title = "PostgreSQL with pgx"
npc = "Master Gaspar Poço"
hello = [
  "The database is a deep well: every bucket you lower has to come back up, or the line stops.",
  "Here the value travels apart from the SQL, and every wait has an end.",
]
after = "Bucket stored. You connect through a pool, pass parameters, close rows, use transactions and set deadlines."

[techniques.placeholders-never-formatted-sql]
name = "Placeholders, never built SQL"
desc = "Pass values as `$1`, `$2`: the database treats them as data, not as a command."

[techniques.commit-a-use-case-in-one-transaction]
name = "One use case, one transaction"
desc = "Run writes that belong together inside `pgx.BeginFunc`: all of them land, or none."

[techniques.put-a-deadline-on-every-query]
name = "A deadline on every query"
desc = "Pass a `context` with a timeout: a slow query frees its connection instead of holding the pool."
+++

# The connection pool

- One pool per program.
- `New` does not connect.
- `Ping` confirms; `Close` releases.

## ideia.md

```md
# The connection pool
- `pgxpool.New(ctx, url)` creates a pool; the URL usually comes from `DATABASE_URL`.
- Opening a connection is costly, so the pool reuses them across requests.
- `New` does not open a connection right away; `Ping` really tests it.
- `pool.Close()` waits for connections to return and closes them.
- `*pgxpool.Pool` is safe for several goroutines; a `*pgx.Conn` is not.
- See the docs of package `github.com/jackc/pgx/v5/pgxpool`.
```

```notes
4 = "Hence the `Ping` at start-up."
6 = "Keep one pool and hand it to the handlers."
```

## connect.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5/pgxpool"
)

func main() {
	ctx := context.Background()
	pool, err := pgxpool.New(ctx, os.Getenv("DATABASE_URL"))
	if err != nil {
		fmt.Println(err)
		return
	}
	defer pool.Close()
	fmt.Println("ping:", pool.Ping(ctx))
	var soma int
	err = pool.QueryRow(ctx, "SELECT 2 + 3").Scan(&soma)
	fmt.Println("sum:", soma, err)
}
```

```output
ping: <nil>
sum: 5 <nil>
```

```notes
13 = "The pool is created once, when the program starts."
19 = "Without `Ping`, the error would only show at the first query."
```

## no_server.go

```go
package main

import (
	"context"
	"fmt"

	"github.com/jackc/pgx/v5/pgxpool"
)

func main() {
	ctx := context.Background()
	pool, err := pgxpool.New(ctx, "postgres://app@127.0.0.1:1/loja")
	fmt.Println("new:", err)
	defer pool.Close()
	fmt.Println("ping failed:", pool.Ping(ctx) != nil)
}
```

```output
new: <nil>
ping failed: true
```

```notes
12 = "Port 1 has no database at all."
13 = "`New` only validates the configuration."
```

# Queries and parameters

- `$1` keeps data apart from SQL.
- `QueryRow` and `Scan` for one row.
- `pgx.ErrNoRows` means absent.

## ideia.md

```md
# Queries and parameters
- In PostgreSQL the parameters are `$1`, `$2`, and the values follow the SQL in the call.
- SQL built with `fmt.Sprintf` mixes data with command: that is SQL injection.
- `QueryRow(...).Scan(&a, &b)` reads one row; with no row the error is `pgx.ErrNoRows`.
- Compare with `errors.Is` and answer 404, not 500.
- `Exec` runs what returns no rows and reports how many were affected.
- See "PREPARE" in the PostgreSQL docs for what parameters are.
```

```notes
3 = "One apostrophe in a name is enough to break the statement."
```

## find.go

```go
package main

import (
	"context"
	"errors"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

func main() {
	ctx := context.Background()
	pool, _ := pgxpool.New(ctx, os.Getenv("DATABASE_URL"))
	defer pool.Close()
	pool.Exec(ctx, "CREATE TABLE book (id int PRIMARY KEY, title text)")
	pool.Exec(ctx, "INSERT INTO book VALUES ($1, $2)", 1, "Go")

	for _, id := range []int{1, 9} {
		var title string
		err := pool.QueryRow(ctx, "SELECT title FROM book WHERE id = $1", id).Scan(&title)
		switch {
		case errors.Is(err, pgx.ErrNoRows):
			fmt.Println(id, "not found")
		case err != nil:
			fmt.Println(id, "error:", err)
		default:
			fmt.Println(id, title)
		}
	}
}
```

```output
1 Go
9 not found
```

```notes
22 = "The `id` goes as an argument, outside the SQL text."
24 = "Absence is not a system failure."
```

## data.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5/pgxpool"
)

func main() {
	ctx := context.Background()
	pool, _ := pgxpool.New(ctx, os.Getenv("DATABASE_URL"))
	defer pool.Close()
	pool.Exec(ctx, "CREATE TABLE member (name text)")
	pool.Exec(ctx, "INSERT INTO member VALUES ('Lia'), ('Davi')")

	input := "x' OR '1'='1"
	var n int
	err := pool.QueryRow(ctx, "SELECT count(*) FROM member WHERE name = $1", input).Scan(&n)
	fmt.Println(n, err)

	tag, err := pool.Exec(ctx, "DELETE FROM member WHERE name = $1", "Lia")
	fmt.Println(tag.RowsAffected(), err)
}
```

```output
0 <nil>
1 <nil>
```

```notes
20 = "The database looks for a name equal to that whole text, and there is none."
```

## sql_trap.go

{{quiz:c2-trap-1}}

## missing_incident.log

{{quiz:c2-incident-1}}

# Rows and transactions

- Open rows hold the connection.
- `CollectRows` reads and closes.
- `BeginFunc` commits or rolls back.

## ideia.md

```md
# Rows and transactions
- `Query` returns `Rows`; while open, the connection is out of the pool.
- `pgx.CollectRows` iterates, converts and closes; `RowToStructByName` matches column and field by name.
- `pgx.CollectOneRow` reads a single row, and `pgx.ForEachRow` calls a function per row.
- Reading by hand, use `defer rows.Close()` and check `rows.Err()`.
- `pgx.BeginFunc` opens the transaction, commits if the function returns nil and rolls back on error.
- Inside it use `tx`, not the pool: the pool would use another connection.
```

```notes
2 = "Each held connection is one request fewer served."
7 = "A write through the pool stays out of the rollback."
```

## list.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

type Fruit struct {
	ID   int
	Name string
}

func main() {
	ctx := context.Background()
	pool, _ := pgxpool.New(ctx, os.Getenv("DATABASE_URL"))
	defer pool.Close()
	pool.Exec(ctx, "CREATE TABLE fruit (id int, name text)")
	pool.Exec(ctx, "INSERT INTO fruit VALUES (1, 'kiwi'), (2, 'fig')")

	rows, _ := pool.Query(ctx, "SELECT id, name FROM fruit ORDER BY id")
	fmt.Println("in use:", pool.Stat().AcquiredConns())
	fruits, err := pgx.CollectRows(rows, pgx.RowToStructByName[Fruit])
	fmt.Println("in use:", pool.Stat().AcquiredConns())
	fmt.Printf("%+v %v\n", fruits, err)
}
```

```output
in use: 1
in use: 0
[{ID:1 Name:kiwi} {ID:2 Name:fig}] <nil>
```

```notes
24 = "The rows are still open: one connection is busy."
26 = "`CollectRows` closed the rows and gave the connection back."
```

## transfer.go

```go
package main

import (
	"context"
	"errors"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

func move(ctx context.Context, pool *pgxpool.Pool, amount int) error {
	return pgx.BeginFunc(ctx, pool, func(tx pgx.Tx) error {
		if _, err := tx.Exec(ctx, "UPDATE vault SET balance = balance - $1 WHERE id = 1", amount); err != nil {
			return err
		}
		if amount > 50 {
			return errors.New("limit exceeded")
		}
		_, err := tx.Exec(ctx, "UPDATE vault SET balance = balance + $1 WHERE id = 2", amount)
		return err
	})
}

func main() {
	ctx := context.Background()
	pool, _ := pgxpool.New(ctx, os.Getenv("DATABASE_URL"))
	defer pool.Close()
	pool.Exec(ctx, "CREATE TABLE vault (id int, balance int)")
	pool.Exec(ctx, "INSERT INTO vault VALUES (1, 100), (2, 0)")

	for _, v := range []int{30, 60} {
		err := move(ctx, pool, v)
		var a, b int
		pool.QueryRow(ctx, "SELECT balance FROM vault WHERE id = 1").Scan(&a)
		pool.QueryRow(ctx, "SELECT balance FROM vault WHERE id = 2").Scan(&b)
		fmt.Println(v, err, "->", a, b)
	}
}
```

```output
30 <nil> -> 70 30
60 limit exceeded -> 70 30
```

```notes
19 = "The error undoes the debit that had already run."
```

## pool_incident.log

{{quiz:c3-incident-1}}

# Deadlines and round trips

- A query without a deadline waits forever.
- One query per item multiplies round trips.
- `= ANY($1)` fetches all at once.

## ideia.md

```md
# Deadlines and round trips
- Every pgx call takes a `context`; when it expires the query is canceled and returns an error.
- In a handler, derive from `r.Context()` with `context.WithTimeout`.
- The deadline also covers the wait for a free connection from the pool.
- A list plus one more query per item is N+1.
- With a slice, `WHERE id = ANY($1)` does it in one query.
```

```notes
4 = "A full pool is no excuse to wait without end."
```

## deadline.go

```go
package main

import (
	"context"
	"errors"
	"fmt"
	"os"
	"time"

	"github.com/jackc/pgx/v5/pgxpool"
)

func main() {
	ctx := context.Background()
	pool, _ := pgxpool.New(ctx, os.Getenv("DATABASE_URL"))
	defer pool.Close()

	short, cancel := context.WithTimeout(ctx, 100*time.Millisecond)
	defer cancel()
	_, err := pool.Exec(short, "SELECT pg_sleep(5)")
	fmt.Println(errors.Is(err, context.DeadlineExceeded))

	var n int
	err = pool.QueryRow(ctx, "SELECT 1").Scan(&n)
	fmt.Println("after:", n, err)
}
```

```output
true
after: 1 <nil>
```

```notes
20 = "The query would sleep five seconds; the deadline cuts it at a hundred milliseconds."
24 = "The pool keeps serving."
```

## count.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

type counter struct{ n int }

func (c *counter) TraceQueryStart(ctx context.Context, _ *pgx.Conn, _ pgx.TraceQueryStartData) context.Context {
	c.n++
	return ctx
}

func (c *counter) TraceQueryEnd(context.Context, *pgx.Conn, pgx.TraceQueryEndData) {}

func main() {
	ctx := context.Background()
	cfg, _ := pgxpool.ParseConfig(os.Getenv("DATABASE_URL"))
	c := &counter{}
	cfg.ConnConfig.Tracer = c
	pool, _ := pgxpool.NewWithConfig(ctx, cfg)
	defer pool.Close()
	pool.Exec(ctx, "CREATE TABLE team (id int, name text)")
	pool.Exec(ctx, "INSERT INTO team SELECT g, 't' || g FROM generate_series(1, 20) g")

	ids := []int32{2, 5, 7, 11, 13}
	c.n = 0
	for _, id := range ids {
		var name string
		pool.QueryRow(ctx, "SELECT name FROM team WHERE id = $1", id).Scan(&name)
	}
	fmt.Println("one by one:", c.n)

	c.n = 0
	rows, _ := pool.Query(ctx, "SELECT name FROM team WHERE id = ANY($1) ORDER BY id", ids)
	names, _ := pgx.CollectRows(rows, pgx.RowTo[string])
	fmt.Println("all at once:", c.n, names)
}
```

```output
one by one: 5
all at once: 1 [t2 t5 t7 t11 t13]
```

```notes
25 = "The tracer is called for every statement sent."
40 = "The slice becomes a PostgreSQL array."
```

## query_incident.log

{{quiz:c4-incident-1}}

# database/sql, migrations and pool size

- `database/sql` is the standard interface.
- Migrations version the schema.
- The pool has a ceiling.

## ideia.md

```md
# database/sql, migrations and pool size
- `database/sql` serves any database; the driver comes in through a blank import.
- With pgx the driver is `github.com/jackc/pgx/v5/stdlib`, registered as "pgx".
- There, "no row" is `sql.ErrNoRows`.
- A migration is a numbered SQL file, applied only once and recorded in a table.
- `MaxConns` added over all instances should stay below the server's `max_connections`.
- See the tutorial "Accessing a relational database" in the Go docs.
```

```notes
5 = "Lambdaria keeps its own in `crates/server/migrations/`."
```

## standard.go

```go
package main

import (
	"context"
	"database/sql"
	"errors"
	"fmt"
	"os"

	_ "github.com/jackc/pgx/v5/stdlib"
)

func main() {
	ctx := context.Background()
	db, err := sql.Open("pgx", os.Getenv("DATABASE_URL"))
	if err != nil {
		fmt.Println(err)
		return
	}
	defer db.Close()
	db.SetMaxOpenConns(5)

	var n int
	err = db.QueryRowContext(ctx, "SELECT $1::int * 2", 21).Scan(&n)
	fmt.Println(n, err)
	err = db.QueryRowContext(ctx, "SELECT 1 WHERE false").Scan(&n)
	fmt.Println(errors.Is(err, sql.ErrNoRows))
	fmt.Println(db.Stats().MaxOpenConnections)
}
```

```output
42 <nil>
true
5
```

```notes
15 = "`Open` does not connect either; use `PingContext`."
```

## migrate.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

var steps = []string{
	"CREATE TABLE pupil (id int)",
	"ALTER TABLE pupil ADD name text",
}

func migrate(ctx context.Context, pool *pgxpool.Pool) (int, error) {
	done := 0
	pool.Exec(ctx, "CREATE TABLE IF NOT EXISTS version (n int PRIMARY KEY)")
	for i, step := range steps {
		err := pgx.BeginFunc(ctx, pool, func(tx pgx.Tx) error {
			tag, err := tx.Exec(ctx, "INSERT INTO version VALUES ($1) ON CONFLICT DO NOTHING", i+1)
			if err != nil || tag.RowsAffected() == 0 {
				return err
			}
			if _, err = tx.Exec(ctx, step); err == nil {
				done++
			}
			return err
		})
		if err != nil {
			return done, err
		}
	}
	return done, nil
}

func main() {
	ctx := context.Background()
	pool, _ := pgxpool.New(ctx, os.Getenv("DATABASE_URL"))
	defer pool.Close()
	for range 2 {
		n, err := migrate(ctx, pool)
		fmt.Println("applied:", n, err)
	}
}
```

```output
applied: 2 <nil>
applied: 0 <nil>
```

```notes
22 = "The version is saved in the same transaction as the step."
```
