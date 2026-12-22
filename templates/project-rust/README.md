# Lambdaria project: Rust

The template for the Rust track's project in [Lambdaria](https://github.com/e-manuelb/lambdaria):
a small help-desk API (tickets, comments, users, events) that you build
stage by stage, one stage per island of the track. Each stage has a guide
and an official test suite; GitHub Actions runs the suites in your own
repository, and Lambdaria reads the results to grant the stage's insignia.

Lambdaria never runs your code: everything runs on your machine and in your
repository's GitHub Actions.

> Before publication, this template lives in the main Lambdaria repository,
> under `templates/project-rust/`. Once published it becomes the template
> repository `lambdaria/lambdaria-project-rust`, and you create your own
> project from it with GitHub's "Use this template" button.

## Run it

You need Rust (via [rustup](https://rustup.rs); `rust-toolchain.toml` picks
the version) and, from stage 3 on, Docker.

```sh
cargo run                               # listens on PORT, 8080 by default
curl http://localhost:8080/health       # {"status":"ok"}
docker compose up -d                    # Postgres and Toxiproxy, for later stages
```

## Layout

| Path | What it is |
|---|---|
| `src/` | your service (`main.rs` starts it, `lib.rs` has the routes) |
| `stages/<n>/` | the guide (`README.md`, `README.pt.md`) and the suite of stage `n` |
| `incidents/<id>/` | the dormant suite of an on-call incident |
| `stages/openapi.yaml` | the HTTP contract the suites of stages 0 to 8 check |
| `stage-tests/` | helpers the suites use to start your service, give it a database and a token, and call it over HTTP |
| `scripts/fetch-suites.sh` | puts the official stage and incident suites into `stage-tests/tests/` |
| `lambdaria.toml` | the track and the template version (the pinned tag) |
| `docker-compose.yml` | Postgres and Toxiproxy for the later stages |
| `.github/workflows/lambdaria.yml` | the CI that reports each stage |

## Stages

Stages 0 (the skeleton runs, `GET /health`), 1 (tickets: CRUD, status
codes, validation), 2 (cursor pagination, idempotency keys), 3 (Postgres,
migrations, indexes, transactions), 4 (tokens, per-user tickets, input
limits), 5 (outbox, relay, idempotent consumer), 6 (timeouts, retries,
circuit breaker), 7 (JSON logs, metrics, trace ids) and 8 (the whole
service end to end, plus your design notes in `DESIGN.md`) close the
track. Run a stage's suite locally with:

```sh
scripts/fetch-suites.sh                 # official suites, at the pinned tag
cargo test -p stage-tests --test stage_0
```

From stage 3 the suites need Postgres: `docker compose up -d postgres`,
then `export DATABASE_URL=postgres://tickets:tickets-local@localhost:5432/tickets`
before `cargo test`. Each test gets a fresh database on that server.
Stages 6 to 8 also need Toxiproxy: `docker compose up -d postgres toxiproxy`.

Set `LAMBDARIA_SUITES_PATH=stages` to take the suites from your own
`stages/` folder instead.

## Incidents (on call)

After some stages the project screen in Lambdaria offers an incident: it
opens a new issue of your repository, already filled in with what went wrong
and with the label `lambdaria-incident:<id>`. The last line of its text is a
marker, `<!-- lambdaria-incident:<id> -->`, which GitHub does not show: keep
it, since a new repository may not have the label yet. Either one is enough,
but the marker counts only in an issue opened by the repository's owner. In a
repository owned by an organization no author is the owner, so only the label
counts there. Submit the issue, and the suite in `incidents/<id>/` turns on: the check `lambdaria / incident-<id>` fails until
your service handles the problem. Fix it, and close the issue (for example
with `Fixes #12` in the commit message). The check keeps running afterwards,
as a regression test. Run one locally, with Postgres and Toxiproxy up:

```sh
scripts/fetch-suites.sh
cargo test -p stage-tests --test incident_slow_database
```

A plain `cargo test --workspace` after fetching the suites runs every
incident suite, offered or not.

## How the CI reports

`.github/workflows/lambdaria.yml` runs on every push and pull request. Its
`discover` job downloads the official suites from the template repository
at the tag named by `template_version` in `lambdaria.toml` (`v1`), never
your local copies, and lists the stages that tag has. Then one job per
stage runs that stage's suite, and each job is named exactly
`lambdaria / stage-<n>`, so GitHub shows one check run per stage under that
name. A stage the tag does not have yet is skipped, not failed. The
stage 8 job runs only after the jobs of stages 0 to 7 all passed.

Lambdaria counts a stage as passed when `lambdaria / stage-<n>` succeeded on
the latest commit of your default branch. Press "Check my CI" on the
project screen to read it. Every stage job starts the Postgres and the
Toxiproxy of `docker-compose.yml` first, so the suites of earlier stages keep passing
once your service keeps its data there. The workflow needs no secret besides GitHub's
own `GITHUB_TOKEN`.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
