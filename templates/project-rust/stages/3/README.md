# Stage 3: a real database

Until now a restart wiped every ticket. This stage moves the data into
PostgreSQL: the schema comes from migrations, a common query gets an index,
and a request that writes several rows either writes all of them or none.

Islands: [Data](https://github.com/e-manuelb/lambdaria/tree/main/content/core/data)
(lessons "SQL and the relational model", "Migrations", "Indexes" and
"Transactions, ACID and isolation") and
[Backend: Axum, Tokio & sqlx](https://github.com/e-manuelb/lambdaria/tree/main/content/rust/backend)
(lesson "sqlx and PostgreSQL").

## What the service must do

The contract is [`stages/openapi.yaml`](../openapi.yaml). In short:

**Postgres from `DATABASE_URL`.**

- The service reads the connection URL from the `DATABASE_URL` environment
  variable and keeps every ticket and every idempotency key there. A
  restart loses nothing: the same ticket, the same next id, the same
  answer for a key already used.
- At startup, on an empty database, the service applies its own migrations
  (where they live is up to you). The suites look inside the database, so
  the tickets live in a table named `tickets`, with the columns `title`
  and `status`.
- `GET /tickets?status=open` (or `in_progress`, `closed`) lists only the
  tickets with that status, with the same cursor pages as stage 2. Another
  value is `400` with code `invalid_query`. An index on `tickets` that
  includes the `status` column serves this query.

**`POST /tickets/batch`, all or nothing.**

- The body is `{"items": [...]}` with 1 to 100 new tickets. The answer is
  `201` with `{"items": [...]}`: every ticket created, in the same order.
- One invalid item refuses the whole batch with `422`, and nothing is
  created.
- If the database refuses a row half way, the answer is `500` with code
  `internal` and no ticket of the batch is left behind. One transaction
  around the whole batch gives you that.

The suites of stages 0 to 2 must keep passing, now against Postgres.

## Run the stage suite

The template's `docker-compose.yml` has a Postgres for local runs. Each
test creates a fresh database on it and drops it at the end.

```sh
docker compose up -d postgres
export DATABASE_URL=postgres://tickets:tickets-local@localhost:5432/tickets
LAMBDARIA_SUITES_PATH=stages scripts/fetch-suites.sh
cargo test -p stage-tests --test stage_3
```

In CI, every stage job starts that same Postgres for you.

## Done when

`lambdaria / stage-3` is green on the latest commit of your default branch.
Then press "Check my CI" on the project screen in Lambdaria.
