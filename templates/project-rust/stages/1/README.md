# Stage 1: tickets

The service gets its first real resource: tickets. In this stage you build
create, read, list, update and delete for them, answer with the right
status codes, and refuse bad input with a clear error.

Island: [HTTP & Security](https://github.com/e-manuelb/lambdaria/tree/main/content/core/http-security)
(lessons "HTTP and REST for real" and "API design and OpenAPI"). For the
Rust side, the lessons "Routes with Axum" and "Serde and JSON" of the island
[Backend: Axum, Tokio & sqlx](https://github.com/e-manuelb/lambdaria/tree/main/content/rust/backend)
help.

## What the service must do

The contract is [`stages/openapi.yaml`](../openapi.yaml): every route,
field, status code and error code the suite checks is written there. In
short:

| Request | Answer |
|---|---|
| `POST /tickets` | `201`, the ticket, and `Location: /tickets/{id}` |
| `GET /tickets/{id}` | `200` and the ticket, or `404` |
| `GET /tickets` | `200` and `{"items": [...]}`, oldest first |
| `PATCH /tickets/{id}` | `200` and the ticket, changing only the fields sent |
| `DELETE /tickets/{id}` | `204` with no body, or `404` |

- A ticket has `id` (given by the service, always growing), `title`,
  `description`, `status` (`open`, `in_progress`, `closed`; a new ticket is
  `open`) and `priority` (`low`, `normal`, `high`).
- A body that is not JSON is `400` with code `invalid_json`. JSON that
  breaks a rule (no title, a blank or too long one, an unknown value or
  field) is `422` with code `validation_failed`. Every error body is
  `{"error": {"code": "...", "message": "..."}}`.
- Length limits count characters, not bytes.

Keep the tickets in memory for now (a map behind a lock is enough); a
database comes in stage 3. Tip: check what your JSON extractor answers for
JSON with a wrong value, such as a number where a word is expected; the
contract wants `422` there, not `400`.

## Run the stage suite

```sh
LAMBDARIA_SUITES_PATH=stages scripts/fetch-suites.sh
cargo test -p stage-tests --test stage_1
```

Each test starts your service on a free port and calls it over HTTP. You
can make the same calls by hand with `cargo run` and `curl`:

```sh
curl -i -X POST localhost:8080/tickets \
  -H 'Content-Type: application/json' -d '{"title":"Printer on fire"}'
```

The stage 0 suite must keep passing too.

## Done when

`lambdaria / stage-1` is green on the latest commit of your default branch.
Then press "Check my CI" on the project screen in Lambdaria.
