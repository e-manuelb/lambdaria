# Stage 5: telling others

Other systems want to know when a ticket changes, and some want to tell
the service things back. This stage publishes every change as an event,
with no event lost and no event about a change that never happened, and
consumes events that may arrive twice or out of order.

Islands: [Architecture](https://github.com/e-manuelb/lambdaria/tree/main/content/core/architecture)
(lessons "Guaranteed delivery: idempotency and outbox" and "Event-driven
architecture") and [Concurrency & Async](https://github.com/e-manuelb/lambdaria/tree/main/content/rust/concurrency)
(lessons "Message passing with channels" and "Async in practice").

## What the service must do

The contract is [`stages/openapi.yaml`](../openapi.yaml). In short:

**Every change writes an event, in the same transaction.**

- Creating, changing and deleting a ticket (batches too) each write one
  row to a table named `outbox`, in the same transaction as the change.
  The suite reads that table: it must have a text column `event_type`.
  If the change rolls back, so does its event; if the event cannot be
  written, the change fails (`500`, code `internal`).
- The event is JSON:
  `{"id", "type", "ticket_id", "version", "ticket"}`. `id` is unique per
  event; `type` is `ticket.created`, `ticket.updated` or `ticket.deleted`;
  `version` is 1 when the ticket is created and grows by one with each
  change; `ticket` is the ticket as the API would answer it, or `null`
  once deleted.

**A relay delivers the outbox.**

- When `EVENT_SINK_URL` is set, a background task posts each event, as
  the body of `POST <EVENT_SINK_URL>`, oldest first. Without it, events
  just stay in the outbox.
- A `2xx` answer means delivered. Anything else, or no answer, means
  "try again later", with a growing pause between tries. An event is
  marked delivered only after the sink accepted it, so it survives a
  restart: delivery is *at least once*, and copies are fine.

**`POST /events` consumes assignment events.**

- The body is `{"id", "type": "ticket.assigned", "ticket_id", "version",
  "assignee"}`; `assignee` is a name (1 to 50 of `A-Z a-z 0-9 - _`) or
  `null` to take the assignment away. Other shapes are `422`.
- The answer is always `200` with `{"status": ...}`: `applied`;
  `duplicate` when this `id` was seen before (nothing changes, even when
  both copies arrive at the same moment); `stale` when the ticket's
  assignment already has this version or a newer one.
- It needs a token, and the ticket must be the caller's (`404` otherwise).
  Event ids belong to their user, like idempotency keys.
- `GET /tickets/{id}/assignment` answers
  `{"ticket_id", "assignee", "version"}`: `null` and `0` before any event.

## Run the stage suite

Postgres as in stage 3. The suite runs the sink itself, on 127.0.0.1, and
gives your service its address in `EVENT_SINK_URL`:

```sh
docker compose up -d postgres
export DATABASE_URL=postgres://tickets:tickets-local@localhost:5432/tickets
LAMBDARIA_SUITES_PATH=stages scripts/fetch-suites.sh
cargo test -p stage-tests --test stage_5
```

## Done when

`lambdaria / stage-5` is green on the latest commit of your default branch.
Then press "Check my CI" on the project screen in Lambdaria.
