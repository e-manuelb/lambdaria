# Stage 6: when the database misbehaves

Databases get slow, connections break, servers restart. This stage makes
the service answer fast and clearly when that happens, instead of hanging,
and lets a struggling database recover instead of piling more load on it.

Islands: [Scale & Observability](https://github.com/e-manuelb/lambdaria/tree/main/content/core/scale-observability)
(lessons "Resilience" and "Reliability and incidents") and
[Concurrency & Async](https://github.com/e-manuelb/lambdaria/tree/main/content/rust/concurrency)
(lessons "Async and await" and "Async in practice").

## What the service must do

The contract is [`stages/openapi.yaml`](../openapi.yaml). In short:

**A timeout on every database call.** A call that takes longer than
`DB_TIMEOUT_MS` is given up. The request answers `503` with code
`unavailable` and a `Retry-After` header in whole seconds. A refused write
(a broken constraint) stays `500` with code `internal`: the database
answered, it just said no.

**Retries with backoff.** A read that failed for a passing reason (a lost
connection, a timeout) is tried again, up to `DB_RETRY_ATTEMPTS` tries in
all, waiting `DB_RETRY_BASE_MS` before the second, twice that before the
third, and so on. A short outage then never reaches the client. Retrying a
write is up to you: a write that reached the database before the
connection broke would be applied twice, unless it is idempotent.

**A circuit breaker.** After `BREAKER_THRESHOLD` failed calls in a row,
stop calling the database for `BREAKER_COOL_DOWN_MS`: every request that
needs it answers `503` at once, with `Retry-After` set to the time left.
Then let one call through. If it works, close the breaker; if not, wait
another cool-down.

**Health stays up.** `GET /health` does not touch the database: it says
the process is alive, and answers `200` even while the database is down.

All five settings are environment variables with defaults of your choice
(for example 2000, 3, 100, 5 and 10000). The suite sets small values so it
runs in seconds.

## Run the stage suite

The suite puts [Toxiproxy](https://github.com/Shopify/toxiproxy) between
your service and Postgres and breaks the connection on purpose: it adds
latency, resets connections and stops answering. It talks to Toxiproxy's
API at `TOXIPROXY_URL` (default `http://127.0.0.1:8474`), creates a proxy
`postgres` that listens on port 15432 and forwards to
`TOXIPROXY_UPSTREAM` (default `postgres:5432`, the compose service), and
starts your service with a `DATABASE_URL` that goes through it.

```sh
docker compose up -d postgres toxiproxy
export DATABASE_URL=postgres://tickets:tickets-local@localhost:5432/tickets
LAMBDARIA_SUITES_PATH=stages scripts/fetch-suites.sh
cargo test -p stage-tests --test stage_6
```

Already running Postgres on your machine at port 5432? Start only the
proxy with `docker compose up -d --no-deps toxiproxy` and
`export TOXIPROXY_UPSTREAM=host.docker.internal:5432`.

## Done when

`lambdaria / stage-6` is green on the latest commit of your default branch.
Then press "Check my CI" on the project screen in Lambdaria.
