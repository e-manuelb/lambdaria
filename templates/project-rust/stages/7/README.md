# Stage 7: see what the service is doing

A service in production is a black box unless it tells you what happens
inside. This stage makes every request leave three traces: a log line a
machine can read, numbers a dashboard can plot, and a trace id that ties
one request together across services.

Islands: [Scale & Observability](https://github.com/e-manuelb/lambdaria/tree/main/content/core/scale-observability)
(lesson "Logs, metrics and traces") and
[Runtime & Performance](https://github.com/e-manuelb/lambdaria/tree/main/content/rust/performance)
(lesson "Profiling and benchmarks").

## What the service must do

The contract is [`stages/openapi.yaml`](../openapi.yaml). In short:

**JSON logs on stdout.** Every line the service writes to stdout is one
JSON object with a string `level` (`trace`, `debug`, `info`, `warn` or
`error`) and a non-empty string `msg`. Each request writes exactly one
line that has a `status` field, with `method`, `path`, `status` (a
number), `duration_ms` (the measured time, a number) and `trace_id`.
`path` is the route template (`/tickets/{id}`), never the raw path, so a
million tickets do not make a million different values.

**Trace ids.** A request with a valid W3C `traceparent` header
(`00-<32 hex>-<16 hex>-<2 hex>`, lowercase, version `00`, ids not all
zeros) keeps its trace id; a missing or invalid one gets a new random id.
Every answer of every operation, errors included, has the trace id in an
`X-Trace-Id` header. The events of stage 5 get a `trace_id` field: the
trace id of the request that made the change.

**Metrics.** `GET /metrics`, without a token, answers the Prometheus text
format (`text/plain`) with a counter `http_requests_total` labelled
`method`, `route` and `status`, and a histogram
`http_request_duration_seconds` labelled `method` and `route` (plus `le`
on its buckets). Every request is counted, errors included.

**No secrets in logs.** No token (the seed's, a user's, or a wrong one)
and no `Authorization` field ever reach stdout or stderr.

You may use crates such as `tracing` or a Prometheus client, or write the
JSON lines and the text format yourself: both are small.

## Run the stage suite

The suite reads what your service writes to stdout. One test slows
Postgres down through Toxiproxy (see stage 6) to check the measured times.

```sh
docker compose up -d postgres toxiproxy
export DATABASE_URL=postgres://tickets:tickets-local@localhost:5432/tickets
LAMBDARIA_SUITES_PATH=stages scripts/fetch-suites.sh
cargo test -p stage-tests --test stage_7
```

## Done when

`lambdaria / stage-7` is green on the latest commit of your default branch.
Then press "Check my CI" on the project screen in Lambdaria.
