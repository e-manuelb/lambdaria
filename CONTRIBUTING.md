# Contributing to Lambdaria

Thanks for your interest. Lambdaria is pre-alpha, so the code is small and
changes fast; the [design spec](docs/superpowers/specs/2026-12-03-lambdaria-design.md)
and the [ADRs](docs/adr/README.md) explain where it is going and why.

Everything in the repository is in English: code, comments, docs, commits
and pull requests. The one intended exception is translations, such as the
Portuguese strings in `crates/client/locales/pt/main.ftl`.

## Setup

1. Install [rustup](https://rustup.rs). The toolchain set in
   `rust-toolchain.toml` installs itself, with rustfmt, clippy and the
   `wasm32-unknown-unknown` target, the first time you run `cargo`.
2. Install [Trunk](https://trunkrs.dev), the client's build tool, at the
   version CI uses:

   ```sh
   cargo install --locked trunk --version 0.22.2
   ```

3. Run it with the lessons: see "Run the game with lessons" below.

## Run the game with lessons

This takes you from a fresh clone to a local game where the masters teach
their lessons. It is **lessons only**: the questions, traps, incidents and
bosses live in the private `lambdaria-quiz` repository and are not
available to contributors ([ADR 004](docs/adr/004-assessment-in-private-repo.md)).
Without them, a master's lesson opens and you can read its files and notes
and run its examples, but from the first step that would ask you something
(a trap or incident file, or `quiz.sh` at the end) the editor shows
"Avaliação indisponível no momento." (EN: "Assessment unavailable right
now."): no question is asked and the chapter cannot be finished. The server
says so: `/health` reports `"content":"lessons-only"`.

You need the setup above and either Docker or a PostgreSQL of your own.
Use two terminals, all from the repository root unless said otherwise.

1. **Clone and start a database.** The development database is the one
   described under "Database tests" below:

   ```sh
   git clone https://github.com/e-manuelb/lambdaria.git && cd lambdaria
   docker compose -f deploy/dev/compose.yml up -d
   export DATABASE_URL=postgres://lambdaria:lambdaria-dev@127.0.0.1:5432/lambdaria
   ```

   (With your own PostgreSQL, create an empty database and point
   `DATABASE_URL` at it.) If port 5432 is taken, start the container with
   `LAMBDARIA_DEV_DB_PORT=55432` and use that port in `DATABASE_URL`; see
   "Database tests" below.

2. **Import the lessons.** `import` runs the migrations, checks `content/`
   with the same checks as `lambdaria-content check`, and writes it into the
   database as a new content version, all in one transaction. A check that
   fails exits non-zero and writes nothing:

   ```sh
   cargo run -p lambdaria-server -- import --content content
   ```

   Run it again and it says nothing changed (a no-op), because the import is
   idempotent by digest. Do not pass `--quiz`.

3. **Start the server.** It reads the active content version once, at
   startup, so restart it after every import:

   ```sh
   export LAMBDARIA_CLIENT_ORIGIN=http://127.0.0.1:8081
   cargo run -p lambdaria-server   # listens on 0.0.0.0:8080
   ```

   In the second terminal, check that the lessons are loaded:

   ```sh
   curl http://127.0.0.1:8080/health   # "content":"lessons-only"
   curl 'http://127.0.0.1:8080/content/outline?lang=en'
   ```

4. **Start the client** (same second terminal, after the checks):

   ```sh
   cd crates/client && trunk serve   # then open http://127.0.0.1:8081
   ```

5. **Open a lesson.** In the browser, tick **Tenho 16 anos ou mais**
   (EN: **I am 16 or older**), choose **Jogar como convidado** (EN: **Play as
   guest**) and press the **Lições** button (EN: **Lessons**) or `L`. The page
   opens in your browser's language (Portuguese or English; anything else
   falls back to English). Pick a master,
   talk to them and choose a chapter. Guests can open the first island of
   each track, `core/networking` and `java/jvm`. To reach every island,
   sign in as a fake user with the dev login described below.

To play a change you made to a lesson, see
[content/README.md](content/README.md#play-a-change-locally).

### Content ids are never renamed

Master, slot, question and boss ids are linked from players' progress, so
they are never renamed or reused ([ADR 029](docs/adr/029-content-import-and-store.md)).
To retire a master, remove it and add a new one with a new id. The details
are in [docs/content-format.md](docs/content-format.md#how-content-reaches-the-game).

## Checks

CI (`.github/workflows/ci.yml`) runs these commands on every pull request,
and all of them must pass. From the repository root:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy -p lambdaria-server --all-targets --features dev-login -- -D warnings
cargo clippy -p lambdaria-client --target wasm32-unknown-unknown -- -D warnings
cargo test --workspace
cargo test -p lambdaria-server --features dev-login
```

### Database tests

The tests in `crates/server/tests/it/db.rs` use `#[sqlx::test]`: each one
creates a fresh database on the PostgreSQL that `DATABASE_URL` points to,
and drops it afterwards. Without `DATABASE_URL` they fail instead of being
skipped, so a run that missed them never looks green. CI starts its own
PostgreSQL service and sets the variable. Locally, start the development
database from the repository root:

```sh
docker compose -f deploy/dev/compose.yml up -d
export DATABASE_URL=postgres://lambdaria:lambdaria-dev@127.0.0.1:5432/lambdaria
cargo test --workspace
```

Its password is a fixed throwaway, documented on purpose and good only for
this local container, whose port listens on `127.0.0.1` only. If port 5432
is taken (another PostgreSQL on your machine), set
`LAMBDARIA_DEV_DB_PORT=55432` for the `docker compose` command and use that
port in `DATABASE_URL`. `docker compose -f deploy/dev/compose.yml down -v`
stops it and deletes its data.

### Client origin and the dev login

The server refuses `POST` requests and WebSocket upgrades whose `Origin`
header is not `LAMBDARIA_CLIENT_ORIGIN` (ADR 023). When it is unset, every
browser origin is refused (requests without an `Origin`, such as `curl` or
the tests, still go through), and the server says so in one log line at
startup. For the local client served by `trunk serve`:

```sh
export LAMBDARIA_CLIENT_ORIGIN=http://127.0.0.1:8081
```

To test accounts without GitHub, build the server with the `dev-login`
feature. It adds `GET /auth/dev?login=<name>`, which signs in a fake user
(a negative id, so never a real GitHub account) and redirects to the
client origin. The release image and CI's main test run are built without
it; there `/auth/dev` is 404. Fake users still need the allowlist, which is
GitHub numeric ids separated by commas, or `*`; unset means nobody:

```sh
export DATABASE_URL=postgres://lambdaria:lambdaria-dev@127.0.0.1:5432/lambdaria
export LAMBDARIA_LOGIN_ALLOWLIST='*'
cargo run -p lambdaria-server --features dev-login
# then, in the browser: http://127.0.0.1:8080/auth/dev?login=alice
```

The session cookie is `Secure`; browsers accept it over plain HTTP on
`127.0.0.1` and `localhost` only.

Spaced reviews come due 3, 7, 30 and 90 days apart (ADR 031). To watch the
ladder move locally, shorten one ladder "day" (default 86 400 seconds):
with `export LAMBDARIA_REVIEW_DAY_SECS=20`, a master finished now is due
for review in 60 seconds.

The GitHub login (`/auth/github/start?age=1&lang=pt|en`, then GitHub, then
`/auth/github/callback`) needs an OAuth app: `LAMBDARIA_GITHUB_CLIENT_ID`
and `LAMBDARIA_GITHUB_CLIENT_SECRET`. Without either one, `start` answers
503 and `/me` reports `login_available: false`. The secret goes only in the
environment, never in a file of the repository. The tests need neither:
they point the provider at a mock GitHub on `127.0.0.1`
(`crates/server/tests/support/mod.rs`).

New migrations go in `crates/server/migrations/` as
`NNNN_description.sql` and are only ever added, never edited
([ADR 022](docs/adr/022-postgresql-and-migrations.md)).

The shared crate purity check:

```sh
deps=$(cargo tree -p lambdaria-shared -e normal)
if grep -E "tokio|sqlx|axum|web-sys|js-sys|leptos" <<< "$deps"; then
  echo "::error::lambdaria-shared depends on a runtime- or browser-specific crate (listed above)"
  exit 1
fi
```

And the client release build, from `crates/client`:

```sh
trunk build --release
```

The purity check keeps `lambdaria-shared` buildable for both the server and
the browser ([ADR 001](docs/adr/001-cargo-workspace-three-crates.md)). CI
also reports the client's `.wasm` size; keep an eye on it when you add a
client dependency, and say in the pull request what a new dependency does
and why it is worth its weight.

## Branches and commits

- Work on a branch from `main`, never on `main` itself, and open a pull
  request. One topic per pull request.
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org):
  `feat(server): ...`, `fix(deploy): ...`, `docs: ...`, `ci: ...`, `chore: ...`.
- Fill in the pull request template: what and why, how it was tested, and the
  checklist.
- If your change takes an architecture decision, add an ADR in the same pull
  request ([how](docs/adr/README.md)).

## Code style

- `cargo fmt` decides the layout. When a function signature does not fit on
  one line, it puts one parameter per line and the closing `)` on its own
  line; do not fight it.
- Prefer clear, idiomatic Rust over clever code; no `unsafe` without a
  comment explaining why.
- The code is also study material. Where a Rust Book concept appears, a short
  comment names it: `// Book ch. 4 (ownership): ...`. Do not comment the
  obvious.
- Every text a player sees comes from a Fluent key in
  `crates/client/locales/<lang>/main.ftl`, never from a string in the code.
  A text only the moderation panel shows is in `panel.ftl` beside it, and the
  code reads it through `i18n::panel`; one only the project panel shows is in
  `project.ftl`, read through `i18n::project`, and one only the windows of a
  group show is in `group.ftl`, read through `i18n::group`.
  Portuguese and English must have the same keys; a test checks it.
  `crates/client/build.rs` lists the parts of Fluent the game fills in
  (arguments, other messages, and choices on a number or a word, with the
  default last); the build stops at any other. So a text stays on one line
  (only the cases of a choice go on lines of their own), and a brace never
  holds a literal, such as `{ "text" }` or `{ 5 }`: the build refuses both.
- The server is the judge: never trust the client for anything that decides
  a result.

## Lessons

Lessons live in `content/` under [CC BY-SA 4.0](content/LICENSE), and by
contributing one you license it under those terms. The file format is in
[docs/content-format.md](docs/content-format.md); the server imports them into
PostgreSQL and serves them ([ADR 003](docs/adr/003-content-in-git-imported-to-postgres.md),
[ADR 029](docs/adr/029-content-import-and-store.md)); see
"Run the game with lessons" above to play your change.

To translate a lesson, or to edit one in either language:

- follow the [translation guide](content/TRANSLATING.md): faithfulness, the
  same difficulty in both languages, code and real outputs, length limits
  and the parity checks;
- use the [glossary](content/GLOSSARY.md) for recurring terms, island names
  and NPC honorifics. `tools/content/glossary-coverage.sh` checks that every
  island name and honorific in `content/` has a row there.

### Check the outputs of your examples

Every `output` block must be what the code really prints. The `content`
workflow checks it; to check it before you push, run the examples of your
island (`--only` takes its id or `<track>/<island>`) in each language:

```sh
cargo run -p lambdaria-content --release -- run-examples content --lang pt --only ownership
cargo run -p lambdaria-content --release -- run-examples content --lang en --only ownership
```

Without `--track`, every language with examples in the selection runs, and
a missing toolchain is an error; `--track java`, `--track rust` or
`--track kotlin` (or another track's id) runs one.

- **Java** examples need a JDK 25 (`JAVA_HOME`) and Maven for their `deps`.
- **Rust** examples need the pinned toolchain they are recorded with, next
  to your usual one (it does not change your default). From the repository
  root:

  ```sh
  (cd crates/content/data/rust-examples && rustup toolchain install)
  ```

  It reads `rust-toolchain.toml` there (an exact release plus clippy).
  Their crates come from the pin table and lock in the same folder, so the
  first run needs the network and takes a few minutes. The builds share one
  target folder that is kept between runs, so later runs are quick; set
  `LAMBDARIA_EXAMPLES_TARGET_DIR` to choose where it lives. Examples that
  use `sqlx` also need `psql` and the development database of "Database
  tests" above in `DATABASE_URL`: each gets a fresh database, dropped
  afterwards. The format is in
  [ADR 034](docs/adr/034-per-language-example-runners.md).
- **Kotlin** examples need a JDK 25 (`JAVA_HOME`) and Maven: the pinned
  compiler and libraries of `crates/content/data/kotlin-examples/` come
  from Maven Central on the first run. Compiled examples are kept in a
  cache between runs (`LAMBDARIA_KOTLIN_EXAMPLES_CACHE` chooses where).
  Examples with the `postgresql` pin also need `psql` and `DATABASE_URL`,
  as for Rust.
- **JavaScript/TypeScript** examples need the pinned Node.js release of
  `crates/content/data/js-ts-examples/.node-version` (and the npm bundled
  with it) first on your `PATH`; any version manager that reads
  `.node-version` installs it. Their npm packages come from the lock in
  the same folder (the first run needs the network). Examples with the
  `pg` pin also need `psql` and `DATABASE_URL`, as for Rust.
- **Ruby** examples need the pinned Ruby release of
  `crates/content/data/ruby-examples/.ruby-version` first on your `PATH`
  (`rbenv install`, `mise` or `ruby-install`). Their gems come from the
  lock in the same folder (the first run needs the network). Examples with
  the `pg` or `rails` pin also need `psql` and `DATABASE_URL`, as for Rust.

The runner's own tests are the `run` module of the content crate's test
binary: `cargo test -p lambdaria-content --test it -- --ignored run::
--skip rust_ --skip sqlx_ --skip kotlin_ --skip python_ --skip js_ts_
--skip golang_ --skip csharp_ --skip shell_ --skip ruby_` for Java, `... --
--ignored run::rust_ run::sqlx_ run::run_examples_on_the_rust_` for Rust,
`... -- --ignored run::kotlin_` for Kotlin, `... -- --ignored run::js_ts_`
for JavaScript/TypeScript, and `... -- --ignored run::ruby_` for Ruby.

Assessment content (questions, traps, answer keys, bosses, the duel bank) is
**not accepted here**: it lives in a private repository so that answers are
never published ([ADR 004](docs/adr/004-assessment-in-private-repo.md)).

## Build mode

The workshop exercises, the project templates and the on-call incidents have
their own guide, [docs/build-mode.md](docs/build-mode.md): it adds an
exercise step by step and lists the checks of each part.

## Island maps

Islands, arenas and the plaza are text maps in `crates/shared/maps/`. To add
a master spot or a new island map, follow [docs/maps.md](docs/maps.md): it
lists the map format, the checks that run and the messages they print. A
content pull request that adds masters to an island may need more spots; the
check `spots_cover_every_island_masters` says so.

## Art

All art is pixel art drawn by code. Do not add third-party game art, names
or assets, sprite packs or ready-made tile sets. The one exception is the
interface's open fonts, made by `tools/fonts/subset.sh`
([ADR 052](docs/adr/052-self-hosted-fonts.md)).

A pull request that changes anything visible is reviewed against
[section 11 of the design spec](docs/superpowers/specs/2026-12-03-lambdaria-design.md#11-visual-style-owner)
and its references; include screenshots in the pull request.

## Security and personal data

- Never commit secrets, IP addresses, account IDs or personal e-mail
  addresses. Secrets come from environment variables or GitHub secrets.
- Report vulnerabilities privately, as described in [SECURITY.md](SECURITY.md),
  never in a public issue.

## License

Unless you state otherwise, any contribution you intentionally submit for
inclusion in this project, as defined in the Apache-2.0 license, is
dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE),
without any additional terms or conditions. Lessons in `content/` are
CC BY-SA 4.0.
