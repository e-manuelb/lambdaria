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

3. Run it: see "Run it locally" in the [README](README.md#run-it-locally).

## Checks

CI (`.github/workflows/ci.yml`) runs these commands on every pull request,
and all of them must pass. From the repository root:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy -p lambdaria-client --target wasm32-unknown-unknown -- -D warnings
cargo test --workspace
```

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
  Portuguese and English must have the same keys; a test checks it.
- The server is the judge: never trust the client for anything that decides
  a result.

## Lessons

Lessons live in `content/` under [CC BY-SA 4.0](content/LICENSE), and by
contributing one you license it under those terms. The file format is in
[docs/content-format.md](docs/content-format.md); importing the lessons into
the game is planned ([ADR 003](docs/adr/003-content-in-git-imported-to-postgres.md)).

To translate a lesson, or to edit one in either language:

- follow the [translation guide](content/TRANSLATING.md): faithfulness, the
  same difficulty in both languages, code and real outputs, length limits
  and the parity checks;
- use the [glossary](content/GLOSSARY.md) for recurring terms, island names
  and NPC honorifics. `tools/content/glossary-coverage.sh` checks that every
  island name and honorific in `content/` has a row there.

Assessment content (questions, traps, answer keys, bosses, the duel bank) is
**not accepted here**: it lives in a private repository so that answers are
never published ([ADR 004](docs/adr/004-assessment-in-private-repo.md)).

## Art

All art is pixel art drawn by code. Do not add third-party game art, names
or assets, sprite packs or ready-made tile sets.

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
