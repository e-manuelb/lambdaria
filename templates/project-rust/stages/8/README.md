# Stage 8: close the track

The last stage adds no feature. It checks that everything you built works
together, as one service a client uses from sign-up to the last request,
and asks you to write down why it is built the way it is.

Islands: [Runtime & Performance](https://github.com/e-manuelb/lambdaria/tree/main/content/rust/performance),
the last Rust island, and
[Scale & Observability](https://github.com/e-manuelb/lambdaria/tree/main/content/core/scale-observability)
(lesson "Production readiness").

## What the service must do

**Pass stages 0 to 7, all of them.** In CI the `lambdaria / stage-8` job
runs only after every earlier stage job passed on the same commit; if one
fails, stage 8 is skipped.

**Work end to end.** The suite runs one long session against one service:
two users sign up, create tickets (one with an idempotency key, sent
twice), create a batch, page through the list, change and delete tickets,
and see only their own. Then it checks the events the sink received
(versions, trace ids), sends an assignment event and its repeat, makes
Postgres too slow for a moment (fast `503`, then recovery), and reads the
metrics and the logs of all of it. Nothing new: every rule is one of an
earlier stage, now in one flow.

**Explain your design.** Write `DESIGN.md` at the root of your repository
(next to `Cargo.toml`) with these level-2 headings, each followed by at
least one line of text:

- `## Architecture`: the modules and how a request goes through them;
- `## Data`: the tables, the keys and the indexes, and why;
- `## Reliability`: timeouts, retries, the breaker, idempotency, the
  outbox;
- `## Observability`: logs, metrics and trace ids;
- `## Trade-offs`: what you chose not to do, and when you would change it.

How the suite reads the file:

- A heading is a line, outside fenced code, that starts with `#`. A
  level-2 heading is one that is exactly `## ` and the name (the names
  above, same case), with no spaces before it; trailing spaces do not
  matter.
- Fenced code starts at a line beginning (after any spaces) with three
  backticks or three tildes, and ends at the next line beginning with the
  same three characters. A `# comment` inside it is code, not a heading.
- A section runs from its heading to the next heading of any level. It
  has text when one of its lines is not blank and is not a fence line
  (code inside a fence counts as text).

That is all it checks; what you write is for you and for whoever reads
your code next.

## Run the stage suite

```sh
docker compose up -d postgres toxiproxy
export DATABASE_URL=postgres://tickets:tickets-local@localhost:5432/tickets
LAMBDARIA_SUITES_PATH=stages scripts/fetch-suites.sh
cargo test -p stage-tests --test stage_8
```

## Done when

`lambdaria / stage-8` is green on the latest commit of your default branch.
Then press "Check my CI" on the project screen in Lambdaria.
