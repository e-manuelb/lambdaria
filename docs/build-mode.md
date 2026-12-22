# Build mode: contributor guide

Build mode is the part of Lambdaria where the player writes code
([spec](superpowers/specs/2026-12-13-build-mode-design.md)). It has three
parts:

| Part | What the player does | Where it runs | State today |
|---|---|---|---|
| Workshop | Solves short exercises and runs their visible tests | In the player's browser | Python exercises, for players with an account |
| Project | Builds a service stage by stage in a repository of their own, made from a track's template; Lambdaria reads the CI results | On GitHub Actions, in the player's repository | The Rust template is in `templates/project-rust/`. It is not published as a repository and no track has a `project.toml`, so no player can link a project |
| On call | Fixes a problem that arrives as a GitHub issue in their project | As the project | Five incidents in the catalog; they need a linked project |

The game server never runs player code
([ADR 041](adr/041-build-mode-never-runs-player-code.md)), and nothing here
counts for lesson XP or a ranking
([ADR 045](adr/045-build-results-never-competitive.md)).

The start of this guide adds a workshop exercise from nothing to a passing
check. Then come [templates](#how-a-track-gets-a-template),
[`project.toml`](#projecttoml), [stages](#add-or-change-a-stage),
[incidents](#add-an-incident), [all the checks](#the-checks) and
[reference solutions](#reference-solutions).

All commands run from the repository root unless they say otherwise. Set up
the repository as in [CONTRIBUTING.md](../CONTRIBUTING.md#setup) first.

## Add a workshop exercise

An exercise is a folder, `content/<track>/workshop/<NN>-<id>/`. Today the
only runtime is Python, so the folder is always under `content/python/`. The
exact rules are in
[content-format.md](content-format.md#contenttrackworkshopnn-slug).

### 1. Install the tools

The check runs each exercise with [uv](https://docs.astral.sh/uv/) at exactly
the release named by `required-version` in
`crates/content/data/python-examples/pyproject.toml` (today 0.13.7), and with
the CPython of `.python-version` in the same folder. To install that release
of uv (macOS or Linux):

```sh
curl -LsSf https://astral.sh/uv/0.13.7/install.sh | sh
```

Then, in a new terminal:

```sh
uv --version
(cd crates/content/data/python-examples && uv python install)
```

### 2. Create the six files

This example is `06-seats-needed`. Choose your own `id` (lowercase words
joined by hyphens, used by no other exercise) and the next free two-digit
number, which only sets the order in the list. Never rename an `id` after it
is merged: the browser remembers finished exercises by it.

```sh
mkdir -p content/python/workshop/06-seats-needed
cd content/python/workshop/06-seats-needed

cat > meta.toml <<'EOF'
id = "seats-needed"
island = "python/python-fundamentals"
runtime = "python"
EOF

cat > en.md <<'EOF'
# Wagons needed

Goes with the island **Fundamentals**.

Each wagon seats `seats` travelers. Write `wagons_needed(travelers, seats)`,
which returns how many wagons the caravan needs so that everyone has a seat.
`travelers` is zero or more, and `seats` is at least one.
EOF

cat > pt.md <<'EOF'
# Carroças necessárias

Acompanha a ilha **Fundamentos**.

Cada carroça leva `seats` viajantes. Escreva
`wagons_needed(travelers, seats)`, que devolve de quantas carroças a
caravana precisa para todos irem sentados. `travelers` é zero ou mais, e
`seats` é pelo menos um.
EOF

cat > start.py <<'EOF'
def wagons_needed(travelers, seats):
    raise NotImplementedError
EOF

cat > tests.py <<'EOF'
def test_an_exact_fit():
    assert wagons_needed(12, 4) == 3


def test_one_more_traveler_takes_one_more_wagon():
    assert wagons_needed(13, 4) == 4


def test_nobody_needs_no_wagon():
    assert wagons_needed(0, 4) == 0
EOF

cat > solution.py <<'EOF'
def wagons_needed(travelers, seats):
    return (travelers + seats - 1) // seats
EOF

cd ../../../..
```

| File | What it is | Rules |
|---|---|---|
| `meta.toml` | `id`, `island`, `runtime` | No other key. The folder is `<NN>-<id>`. `island` is `<track>/<island id>` of the same track |
| `en.md`, `pt.md` | The statement in each language | First line `# Title`, then the text. Both say the same |
| `start.py` | The code the editor opens with | Must **not** pass the tests |
| `tests.py` | The tests, which the player sees | At least one plain `def test_...():` directly in the file |
| `solution.py` | A solution that passes | Public in the repository; never sent to the game |

All six are required. The code is one for both languages, so write names and
assert messages in English.

How the tests run:

- The player's code runs first, then `tests.py`, in one namespace: call the
  player's function without importing it.
- Only the standard library is there. What the code prints is not shown.
- The `test_*` functions defined at the top level run in file order. A
  method, an `async def`, a test inside `if`, `for`, `try` or `with`, or an
  imported one does not count.
- The player sees how many failed and the first one that did, with the
  `assert` message, or with the `assert` line when it has none. If the first
  problem is an exception other than `AssertionError`, the run stops there
  and shows it as an error. A message is cut after 2,000 characters.
- In the game a run is stopped after 5 seconds, on the player's device, which
  may be a phone. Keep inputs small.
- The browser runs Pyodide 314.0.8, whose Python may be older than the one
  of the check: keep to syntax and library functions that both have.

A few constructs in `tests.py` are refused because the check reads the file
without Python; the error says what to write instead. See
[the list](content-format.md#contenttrackworkshopnn-slug).

### 3. Check it

First the file rules, which need no Python:

```sh
cargo run -p lambdaria-content --locked -- check content
```

It ends with `0 errors, 0 warnings`. Then run the exercises. On a computer
that has never run the Python examples of this repository, first run this
once; without it, the next command stops with
`uv.out: No such file or directory`:

```sh
cargo test -p lambdaria-content --locked --test run -- --ignored python_workshop
```

It builds the Python environment and ends with `test result: ok`. The next
command runs every workshop exercise, yours included: the solution must pass
and the start must not.

```sh
cargo run -p lambdaria-content --release --locked -- run-examples content --track python --masters none
```

`--masters none` skips the lesson examples, which are slow and need a
database. The warning `--masters none: no such master` and the line
`no examples to run for the selected masters` are expected. The run must end
with a zero exit status, no line that starts with `EXERCISE`, and a line like
`lambdaria-content run-examples: 6 workshop exercises, 0 with problems`, one
more than before your exercise.

CI runs the same exercises together with every Python lesson example, in both
languages. To do exactly that, you need a PostgreSQL and `psql`
(see [Database tests](../CONTRIBUTING.md#database-tests)):

```sh
docker compose -f deploy/dev/compose.yml up -d
export DATABASE_URL=postgres://lambdaria:lambdaria-dev@127.0.0.1:5432/lambdaria
cargo run -p lambdaria-content --release --locked -- run-examples content --track python --lang pt
cargo run -p lambdaria-content --release --locked -- run-examples content --track python --lang en
```

`DATABASE_URL` must have the form `postgres://user@host:port/database`, with
or without a password. If many lesson examples you did not touch fail to
import a library, the cached environment is damaged (it lives in the temporary
folder of the system): set `LAMBDARIA_PYTHON_EXAMPLES_CACHE` to a new, empty
folder and start again from the `cargo test` command above.

### 4. Read the failures

Each problem is one line that names the file or folder. These are the usual
ones (try one: break your exercise, run the command, undo).

From `check content`, after `error: <path>:`:

| Message | Cause |
|---|---|
| ``missing `pt.md` `` | One of the six files is not there |
| `workshop: expected a `# Title` line and then the statement` | A statement without a title line or without text |
| ``the folder of exercise `seats-needed` must be `<NN>-seats-needed`, not `...` `` | Folder name and `id` differ |
| `` workshop: `...` is not an island (`island` is `<track>/<island>`) `` | A typo in `island` |
| ``workshop: no top-level `def test_...`; ...`` | No test the harness would run |
| `TOML: ...` | A missing, extra or mistyped key in `meta.toml` |

From `run-examples`, after `EXERCISE <folder>:`:

| Message | Cause |
|---|---|
| `solution.py does not pass tests.py: <test> failed: <message>` | A wrong solution or a wrong test |
| `solution.py does not pass tests.py: <error>` | The code raised an exception |
| `solution.py does not pass tests.py: no answer within 30s` | An endless loop, or too slow |
| `start.py already passes tests.py: there is nothing to solve` | The starting code solves the exercise |
| `tests.py does not compile: <error>` | A syntax error in the tests |

### 5. Play it

The game reads content from the database, and the Workshop needs an account.
You need Docker (or your own PostgreSQL) and the client tools of
[CONTRIBUTING.md](../CONTRIBUTING.md#setup). In one terminal:

```sh
docker compose -f deploy/dev/compose.yml up -d
export DATABASE_URL=postgres://lambdaria:lambdaria-dev@127.0.0.1:5432/lambdaria
cargo run -p lambdaria-server -- import --content content
export LAMBDARIA_CLIENT_ORIGIN=http://127.0.0.1:8081
export LAMBDARIA_LOGIN_ALLOWLIST='*'
cargo run -p lambdaria-server --features dev-login
```

In a second terminal, check that the server has your exercise, then start the
client (the script downloads the Python runtime once):

```sh
curl 'http://127.0.0.1:8080/content/workshop/python?lang=en'
tools/runtimes/fetch-pyodide.sh
cd crates/client && trunk serve
```

Open <http://127.0.0.1:8080/auth/dev?login=alice>, finish the first-login
form if it shows, then press the Project button (or the P key) and the
Workshop tab. The list opens on your account's track, with a chip for each
other track that has exercises: if that track is not Python, choose the
**Python** chip. Open your exercise and accept the download.
Check that the starting code does not pass, that your solution passes, and
that "Mark as done" turns on. Check both languages.

After you change an exercise, run `import` again, restart the server and
reload the page.

### 6. Open the pull request

Commit the folder. CI's `ci` job runs `check content`, and the
`python-examples` job runs the exercise. The solution is public: do not
write an exercise that repeats a quiz question.

## How a track gets a template

A track's project is made from one public template repository,
`lambdaria/lambdaria-project-<track>`
([ADR 042](adr/042-track-projects-template-repos-no-write-scope.md)). Until it is published,
the template lives in this repository, in `templates/project-<track>/`. The
only one is [`templates/project-rust/`](../templates/project-rust/README.md);
read it before you start another. It holds:

| Path | What it is |
|---|---|
| `src/` and the build files | The skeleton service the player starts from |
| `lambdaria.toml` | `track` and `template_version` |
| `stages/<n>/` | Stage `n` from 0 to 8: `README.md`, `README.pt.md`, `stage_<n>.rs` |
| `stages/openapi.yaml` | The HTTP contract the suites check |
| `stage-tests/` | Helpers the suites use to start the service and call it |
| `incidents/<id>/` | The suite of each incident |
| `.github/workflows/lambdaria.yml` | The player's CI |
| `.github/actions/run-stage/` | The steps of one stage or incident job |
| `scripts/` | `fetch-suites.sh` gets the official suites; `active-incidents.sh` lists the incidents turned on |
| `docker-compose.yml` | Postgres and Toxiproxy for the suites |

What the game reads, and so must stay the same in any template:

- the workflow is `.github/workflows/lambdaria.yml`;
- stage jobs are named exactly `lambdaria / stage-<n>`, for `n` from 0 to 8;
- incident jobs are named exactly `lambdaria / incident-<id>`.

The scripts and the action of the Rust template look for `.rs` suites and run
`cargo`: another language needs its own versions. A new template also needs
its own job in `.github/workflows/ci.yml`, like `project-template-rust`, and
its own `project.toml`.

## `project.toml`

`content/<track>/project.toml` is what gives a track a project: the template,
and the island each stage follows. A stage earns its insignia only once the
player has won that island. No track has the file today. **Do not merge one
before the track's template repository is published**: the game would offer a
project that nobody can create.

```toml
template = "lambdaria/lambdaria-project-rust"
template_version = "v1"

[[stage]]
n = 0
island = "rust/fundamentals"
guide = "stages/0/README.md"

[[stage]]
n = 1
island = "core/http-security"
guide = "stages/1/README.md"

[[stage]]
n = 2
island = "core/http-security"
guide = "stages/2/README.md"

[[stage]]
n = 3
island = "core/data"
guide = "stages/3/README.md"

[[stage]]
n = 4
island = "core/http-security"
guide = "stages/4/README.md"

[[stage]]
n = 5
island = "rust/concurrency"
guide = "stages/5/README.md"

[[stage]]
n = 6
island = "core/scale-observability"
guide = "stages/6/README.md"

[[stage]]
n = 7
island = "core/scale-observability"
guide = "stages/7/README.md"

[[stage]]
n = 8
island = "rust/performance"
guide = "stages/8/README.md"
```

The islands above are an example, one from each guide of the Rust template.
For another track, take them from that track's stage guides (stage 0 names
none: use the track's first island).

| Key | Rule |
|---|---|
| `template` | Exactly `lambdaria/lambdaria-project-<track>` |
| `template_version` | `v` followed by digits, the tag of the template the official suites come from |
| `n` | Every number from 0 to 8, each exactly once |
| `island` | `<track>/<island id>`, of this track or of `core` |
| `guide` | A relative path inside the template: not empty, no leading `/`, `..`, `\` or `:`. It names the English guide; every template must also have the Portuguese version beside it, `README.pt.md` for each stage, because the game opens that one for players in Portuguese and no check verifies that it exists |

No other key is allowed. Check it with
`cargo run -p lambdaria-content --locked -- check content`. Its messages start
with `project:`, for example `project: stage 8 is missing (stages run 0 to 8)`.

## Add or change a stage

A project always has the nine stages 0 to 8, so there is no tenth one to add.
To write a stage of a new template, or change one:

1. Edit `stages/<n>/README.md` and `README.pt.md` (the guide, both
   languages).
2. Edit `stages/<n>/stage_<n>.rs`, the suite. It is an integration test that
   starts the player's service through the helpers of `stage-tests/` and
   talks to it from outside. It needs at least one test: a job whose suite
   runs no test fails.
3. Keep earlier suites passing against later versions of the service, and
   keep the solution out of the guide and the skeleton.
4. Run the [template checks](#the-template).

A player's CI takes the suites from the template repository at the tag in
`lambdaria.toml`, never from their own `stages/`. Once a template is
published, a changed suite reaches players only through a new tag and a new
`template_version`.

## Add an incident

An incident has two halves with the same `id`
([ADR 044](adr/044-incidents-as-labeled-issues.md)):

- the story, in `content/project/incidents/<id>/`, one list for every track;
- the suite that fails until the problem is fixed, in each template:
  `templates/project-rust/incidents/<id>/incident_<id>.rs`, with `_` for
  each `-` of the id in the file name.

**No check compares the two.** Without the suite, the game would offer an
incident whose check never runs, so it could never be closed. Add both in the
same pull request.

The story is three files:

```sh
mkdir -p content/project/incidents/lost-replies
cat > content/project/incidents/lost-replies/meta.toml <<'EOF'
id = "lost-replies"
needs_stage = 3

[summary]
pt = "Respostas a tickets somem depois de salvas."
en = "Replies to tickets vanish after they are saved."
EOF
cat > content/project/incidents/lost-replies/en.md <<'EOF'
# Lost replies

Support says that some replies are gone when they open the ticket again.
EOF
cat > content/project/incidents/lost-replies/pt.md <<'EOF'
# Respostas perdidas

O suporte diz que algumas respostas sumiram quando abrem o ticket de novo.
EOF
```

| Rule | Limit |
|---|---|
| `id` | Lowercase words joined by hyphens, the folder's name |
| `needs_stage` | 0 to 8: the stage the project must have passed |
| `[summary]` | `pt` and `en`, one line, at most 120 characters |
| `pt.md`, `en.md` | `# Title`, then the story, at most 400 words |
| Issue link | At most 8,000 bytes per language, with title and story percent-encoded |

The summary and the story tell only what people see going wrong, never the
cause or the fix. They are public.

For the suite, start from the closest existing one, for example
[`incident_slow_database.rs`](../templates/project-rust/incidents/slow-database/incident_slow_database.rs):

```sh
mkdir -p templates/project-rust/incidents/lost-replies
cp templates/project-rust/incidents/slow-database/incident_slow_database.rs \
  templates/project-rust/incidents/lost-replies/incident_lost_replies.rs
```

Rewrite its comment and its test. It should fail while the problem is there,
pass once it is fixed, and keep passing afterwards: a fixed incident stays in
the player's CI as a regression test. The player's workflow finds the suite
by its file name; nothing else needs a list.

In a project, the incident turns on when an issue of the repository, open or
closed, has the label `lambdaria-incident:<id>`, or has the marker
`<!-- lambdaria-incident:<id> -->` in its text and was opened by the
repository's owner. The game fills both into the new-issue page; the player
submits it.

## The checks

### The content

| Command | What it catches | CI job |
|---|---|---|
| `cargo run -p lambdaria-content --locked -- check content` | Missing files, keys, titles, ids, islands, lengths, `project.toml` rules, a `tests.py` without a test | `ci` (workflow `ci`), step "Content check" |
| `cargo run -p lambdaria-content --release --locked -- run-examples content --track python --lang pt` (and `en`) | A solution that fails, a start that passes, tests that do not compile; also every Python lesson example | `python-examples` (workflow `content`) |

The exercises are checked by every `run-examples` that includes Python and
has no `--only`, whatever `--lang` and `--masters` say.

### The template

These are the steps of the `project-template-rust` job of
`.github/workflows/ci.yml`, in order. You need `jq`, Docker is not needed,
and the service's port is chosen by the suite.

```sh
cd templates/project-rust
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo build --locked
../../.github/scripts/active-incidents-test.sh
cargo test --workspace --locked
LAMBDARIA_SUITES_PATH=stages scripts/fetch-suites.sh
cargo test --locked -p stage-tests --test stage_0
cargo test --locked -p stage-tests --no-run
rustfmt --edition 2024 --check stages/*/stage_*.rs incidents/*/incident_*.rs
cargo clippy --locked -p stage-tests --all-targets -- -D warnings
rm stage-tests/tests/stage_*.rs stage-tests/tests/incident_*.rs
cd ../..
```

The job runs only the suite of stage 0 (the skeleton passes it) and compiles
and lints the others: **it does not prove that a later stage or an incident
can be passed.** The `rm` at the end removes the copies that
`fetch-suites.sh` made (Git ignores them); with them there,
`cargo test --workspace` also runs suites the skeleton fails.

To run one suite against your own solution, fetch as above, then
`cargo test -p stage-tests --test stage_3` (or `--test incident_slow_database`).
From stage 3 the suites need Postgres, and from stage 6 Toxiproxy. This
Postgres takes port 5432, as the game's development database does: stop that
one first (`docker compose -f deploy/dev/compose.yml stop`).

```sh
cd templates/project-rust
docker compose up -d --wait postgres toxiproxy
export DATABASE_URL=postgres://tickets:tickets-local@localhost:5432/tickets
```

## Reference solutions

Each template's reference solution, a full service that passes its suites,
belongs in the private `lambdaria-quiz` repository, as the
[plan](superpowers/plans/m4-5-build-mode.md) sets out: that repository's CI
is where the stage and incident suites are meant to run against it. Contributors have
no access to it, so say in your pull request that a suite needs to be run
against the reference. Never put a full solution in a template, a guide or a
pull request here.

A workshop exercise's solution is different: it is `solution.py`, public, in
the exercise's folder.
