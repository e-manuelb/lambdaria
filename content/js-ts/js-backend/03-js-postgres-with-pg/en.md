+++
title = "PostgreSQL with pg"
npc = "Master Honório Poço"
hello = [
  "Come closer to the well. The water is everyone's, and the buckets are few.",
  "Today you take a bucket, use it with care and give it back, and you never paste a stranger's text into a query.",
]
after = "Bucket returned. Separate parameters, one client per transaction and `release` in `finally`."

[techniques.bind-never-concatenate-sql]
name = "Bind, never concatenate SQL"
desc = "Use `$1`, `$2` and the list of values. The database gets the query text and the data apart."

[techniques.one-client-per-transaction]
name = "One client for the whole transaction"
desc = "`BEGIN`, the queries and the `COMMIT` or `ROLLBACK` all go through the same client taken from the pool."

[techniques.release-clients-in-finally]
name = "Release the client in `finally`"
desc = "Every `pool.connect()` asks for a `client.release()`, even when a query throws."

[techniques.parse-bigint-columns-on-purpose]
name = "Parse `bigint` and `numeric` on purpose"
desc = "They arrive as text. Convert where needed, with `BigInt` or `Number` and knowing the limit."
+++

# Pool and queries

- The pool keeps connections ready.
- `pool.query` takes, uses and returns.
- The URL comes from `DATABASE_URL`.

## idea.md

```md
# Pool and queries
- `pg.Client` is a single connection, opened with `connect()` and closed with `end()`.
- `pg.Pool` keeps several, up to the `max` limit (10 by default), and reuses them.
- `pool.query(text, values)` takes a free one, runs and returns it. It suits standalone queries.
- The address comes from `process.env.DATABASE_URL`, never written in the code.
- The result has `rows`, one object per row, and `rowCount`.
- `await pool.end()` closes everything. Without it the process waits on idle connections.
- See the node-postgres docs, "Pooling" and "Queries".
- Compare with Lambdaria's `crates/server/src/db.rs` and `crates/server/migrations/`.
```

```notes
3 = "Several connections, one limit."
5 = "Secrets stay in the environment."
```

## query.ts

```typescript
import pg from "pg";

const pool = new pg.Pool({ connectionString: process.env.DATABASE_URL });
await pool.query("CREATE TABLE boats (name text, oars int)");
const ins = await pool.query("INSERT INTO boats VALUES ('Ana', 4), ('Lua', 2)");
console.log(ins.rowCount);
const res = await pool.query("SELECT * FROM boats ORDER BY oars");
console.log(res.rows);
console.log(pool.totalCount, pool.idleCount);
await pool.end();
```

```output
2
[ { name: 'Lua', oars: 2 }, { name: 'Ana', oars: 4 } ]
1 1
```

```notes
3 = "The pool does not connect yet."
6 = "How many rows changed."
9 = "One connection, already free."
```

# Parameters and injection

- `$1` marks where the value goes.
- The value travels apart from the SQL.
- Column names are not parameters.

## idea.md

```md
# Parameters and injection
- A template string with user input mixes data with command.
- A quote in the value ends the SQL text, and the rest becomes part of the query.
- With `$1` and `[value]`, the server never reads the value as SQL.
- `$n` works for values only, not for table or column names. It works with `LIKE` and `ILIKE` too.
- To sort by a chosen column, check it against a fixed list of allowed names.
- See the node-postgres docs, "Queries".
```

```notes
3 = "The quote is where the attack begins."
5 = "Not for names."
```

## parameter.ts

```typescript
import pg from "pg";

const pool = new pg.Pool({ connectionString: process.env.DATABASE_URL });
await pool.query("CREATE TABLE vault (owner text, coins int)");
await pool.query("INSERT INTO vault VALUES ('Rui', 5), ('Eva', 900)");
const owner = "x' OR '1'='1";
const pasted = await pool.query(`SELECT * FROM vault WHERE owner = '${owner}'`);
console.log("pasted:", pasted.rowCount);
const bound = await pool.query("SELECT * FROM vault WHERE owner = $1", [owner]);
console.log("bound:", bound.rowCount);
await pool.end();
```

```output
pasted: 2
bound: 0
```

```notes
6 = "A name that is a command."
7 = "It becomes a true `OR`: everything leaves."
9 = "Here it is just an odd name."
```

## trap_search.ts

{{quiz:c2-trap-1}}

# Transactions

- A transaction belongs to a connection.
- Take a client and always give it back.
- An error calls for `ROLLBACK`.

## idea.md

```md
# Transactions
- `const client = await pool.connect()` reserves a connection just for you.
- `BEGIN`, the queries and `COMMIT` all go through `client`.
- If something throws, send `ROLLBACK` and rethrow the error.
- `client.release()` sits in `finally`, so it holds on both paths.
- Separate `pool.query` calls may use different connections, so they are not a transaction.
- See the node-postgres docs, "Transactions".
```

```notes
3 = "All or nothing, on the same connection."
5 = "Always give it back."
```

## transfer.ts

```typescript
import pg from "pg";

const pool = new pg.Pool({ connectionString: process.env.DATABASE_URL });
await pool.query("CREATE TABLE balance (name text, v int CHECK (v >= 0))");
await pool.query("INSERT INTO balance VALUES ('a', 10), ('b', 0)");
const add = "UPDATE balance SET v = v + $1 WHERE name = $2";
async function move(n: number) {
  const c = await pool.connect();
  try {
    await c.query("BEGIN");
    await c.query(add, [n, "b"]);
    await c.query(add, [-n, "a"]);
    await c.query("COMMIT");
  } catch (e) {
    await c.query("ROLLBACK");
    console.log((e as Error).message);
  } finally {
    c.release();
  }
}
await move(25);
console.log((await pool.query("SELECT v FROM balance ORDER BY name")).rows);
await pool.end();
```

```output
new row for relation "balance" violates check constraint "balance_v_check"
[ { v: 10 }, { v: 0 } ]
```

```notes
4 = "The `CHECK` refuses a negative balance."
11 = "The credit goes in first."
15 = "Undoes the credit too."
```

## incident_half.log

{{quiz:c3-incident-1}}

# The types that arrive

- `bigint` and `numeric` arrive as text.
- `timestamptz` arrives as a `Date`.
- Convert on purpose.

## idea.md

```md
# The types that arrive
- `int4` becomes `number`. `int8` (`bigint`) and `numeric` become `string`, so no precision is lost.
- `count(*)` returns `bigint`, so it is text too.
- `number` is exact up to `Number.MAX_SAFE_INTEGER`. Above it use `BigInt`.
- `timestamptz` becomes a `Date`, an instant with no stored zone.
- Adding two strings concatenates, and `tsc` stays quiet, because a row is `any` by default.
- See the node-postgres docs, "Data Types".
```

```notes
2 = "Text, not number."
4 = "The limit of `number`."
```

## types.ts

```typescript
import pg from "pg";

const pool = new pg.Pool({ connectionString: process.env.DATABASE_URL });
const { rows } = await pool.query(`
  SELECT 7::int AS short, 9007199254740993::bigint AS long,
         12.50::numeric AS price,
         timestamptz '2026-03-01 12:00+00' AS moment`);
const r = rows[0];
console.log(typeof r.short, typeof r.long, typeof r.price);
console.log(r.long, Number(r.long), BigInt(r.long));
console.log(r.price + r.price);
console.log(r.moment.toISOString());
await pool.end();
```

```output
number string string
9007199254740993 9007199254740992 9007199254740993n
12.5012.50
2026-03-01T12:00:00.000Z
```

```notes
10 = "`Number` rounds the value."
11 = "Two strings are glued."
```

## incident_total.log

{{quiz:c4-incident-1}}

# Extra: limits and migrations

- The pool has a maximum.
- The database limits connections too.
- Migrations are versioned SQL.

## idea.md

```md
# Extra: limits and migrations
- Each process has its own pool: `max` times the number of instances must stay under `max_connections`.
- With the pool full, `connect` waits in line. `connectionTimeoutMillis` puts a deadline on it. `idleTimeoutMillis` closes idle ones.
- A migration is a numbered SQL file, applied once and kept in the repository.
- Tools record in a table which ones have already run.
- Prisma, Drizzle and TypeORM generate SQL from models. Know the SQL they emit.
- See the node-postgres docs, "Pooling".
```

```notes
3 = "The queue needs a deadline."
4 = "Ordered by number."
```

## limit.ts

```typescript
import pg from "pg";

const pool = new pg.Pool({
  connectionString: process.env.DATABASE_URL,
  max: 2,
  connectionTimeoutMillis: 2000,
});
const a = await pool.connect();
const b = await pool.connect();
try {
  await pool.query("SELECT 1");
} catch (e) {
  console.log((e as Error).message, pool.waitingCount);
}
a.release();
console.log((await pool.query("SELECT 1 AS one")).rows);
b.release();
await pool.end();
```

```output
timeout exceeded when trying to connect 0
[ { one: 1 } ]
```

```notes
5 = "Only two connections."
11 = "None free: the deadline passes."
```

## incident_queue.log

{{quiz:c5-incident-1}}
