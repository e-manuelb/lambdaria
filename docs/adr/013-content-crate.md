# 013. Content crate: a library plus the `lambdaria-content` binary

- **Status:** Accepted
- **Date:** 2026-12-04

## Context

C0 brings the Atlas masters into Lambdaria's own format. Something has to
parse that format, check it in both repositories' CI, convert the Atlas once,
and later (M3) import it into PostgreSQL. The server will need the same
parsers, while the client must never see an answer key.

## Decision

- **New workspace member `crates/content`** (package `lambdaria-content`): a
  library with the lesson and assessment types, their parsers, the checks and
  the Atlas converter, plus a small `lambdaria-content` binary for CI and
  contributors (`check`, `check-quiz`, `stats`, `pair`, `convert-atlas`,
  `run-examples`).
- **It lives under `crates/`, not `tools/`.** The server image's build
  context copies only `Cargo.toml`, `Cargo.lock` and `crates/`
  (`.dockerignore`); a workspace member outside that context breaks the
  `--locked` build of the image.
- **Who depends on it:** the server will, in M3, for the import. The client
  never does, so no answer key type can end up in the `.wasm`. `shared`
  gains only the content ids (`Track`, `Lang`, `MasterId`, `ChapterRef`,
  `QuestionId`) and stays pure.
- **Dependencies, in this crate only:** `serde`, `toml` and
  `pulldown-cmark`. The CLI parses `std::env::args` by hand instead of using
  `clap`, which reads well for a Rust learner.
- Alternatives: a separate repository for the tools (lost: the server must
  share the parsers, and two repositories would drift); a `tools/` crate
  (lost: breaks the image build); the content types inside `shared` (lost:
  `shared` is compiled into the client).

## Consequences

- **Rule:** `lambdaria-client` must never depend on `lambdaria-content`;
  `cargo tree -p lambdaria-client | grep lambdaria-content` prints nothing.
- **Rule:** the content crate stays out of `shared`; only plain ids go there.
- The server image does not change in C0; the crate is built but not linked
  into the server until M3.
- Each new dependency of the crate is justified in its pull request.

## Links

- Spec, sections 7.3, 12.1 and 16.
- [C0 plan](../superpowers/plans/c0-atlas-conversion.md), Architecture and
  Task 2.
- [ADR 001](001-cargo-workspace-three-crates.md).
