# Stage 2: pages and safe retries

Two things every real API needs. The ticket list grows, so it comes in
pages. And a client that lost its connection after sending a request must be
able to send it again without creating the ticket twice.

Island: [HTTP & Security](https://github.com/e-manuelb/lambdaria/tree/main/content/core/http-security)
(lessons "API design and OpenAPI", for cursors, and "Collections and safe
writes", for idempotency keys).

## What the service must do

The contract is still [`stages/openapi.yaml`](../openapi.yaml). In short:

**Cursor pagination of `GET /tickets`.**

- `limit` from 1 to 100, 20 by default. Any other value is `400` with code
  `invalid_query`.
- Every page is `{"items": [...], "next_cursor": ...}`. `next_cursor` is
  `null` when no ticket comes after the page; otherwise it is a text to send
  back as `?cursor=...` for the next page.
- The cursor is opaque (only your service reads it) and uses only URL-safe
  characters (`A-Z a-z 0-9 - _ . ~`). A cursor your service did not make is
  `400` with code `invalid_cursor`.
- Following the cursors from the first page to the last returns every
  ticket exactly once, in order, even when tickets are created or deleted
  between two pages. That is why a cursor says "after this ticket", not
  "skip N tickets".

**Idempotency keys on `POST /tickets`.**

- With an `Idempotency-Key` header (1 to 255 characters; otherwise `400`,
  `invalid_idempotency_key`), the first request creates the ticket and the
  service keeps its answer.
- The same key with the same body again gets the same answer (`201`, the
  same body and `Location`) and creates nothing, even if the ticket changed
  since.
- The same key with another body is `422`, `idempotency_key_reused`.
- Several requests with the same key at the same moment still create one
  ticket. Each one answers that ticket, or `409` with code `conflict` while
  the first one is still running.
- Without the header, nothing changes from stage 1.

Memory is still fine for the data. The suites of stages 0 and 1 must keep
passing.

## Run the stage suite

```sh
LAMBDARIA_SUITES_PATH=stages scripts/fetch-suites.sh
cargo test -p stage-tests --test stage_2
```

## Done when

`lambdaria / stage-2` is green on the latest commit of your default branch.
Then press "Check my CI" on the project screen in Lambdaria.
