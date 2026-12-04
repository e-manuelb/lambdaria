# 016. One-shot Atlas import

- **Status:** Accepted
- **Date:** 2026-12-04

## Context

The 128 masters of the core and the Java track come from the Atlas RPG
(spec 4), whose content is JavaScript modules on the owner's disk, not a Git
repository. Reading `.js` modules from Rust would need a JavaScript engine as
a dependency. The conversion must be faithful, repeatable and must never put
an answer into the public repository.

## Decision

- **Pipeline:**
  1. a one-shot, dependency-free Node exporter `tools/atlas/export.mjs`
     (about 40 lines, only `require` and `JSON.stringify`; C0 owner decision
     2) writes a sorted `atlas-snapshot.json`;
  2. the snapshot is kept only in `lambdaria-quiz` under `import/`, because
     it holds answers; the public `.gitignore` excludes it;
  3. the Rust converter `lambdaria-content convert-atlas` turns the snapshot
     into both trees, following the field mapping in
     [`docs/content-format.md`](../content-format.md). An unknown field is an
     error.
- **It runs once.** After C0 the Lambdaria files are the source of truth and
  the Atlas is not read again.
- **Island mapping:**

  | Island (id) | Atlas regions |
  |---|---|
  | core · Networking (`networking`) | porto |
  | core · Algorithms (`algorithms`) | algoritmos, dojo |
  | core · Delivery (`delivery`) | estaleiro |
  | core · Data (`data`) | biblioteca |
  | core · HTTP & Security (`http-security`) | cidadela |
  | core · Scale & Observability (`scale-observability`) | usina |
  | core · Architecture (`architecture`) | arquipelago |
  | core · Fintech (`fintech`) | fintech |
  | core · AI (`ai`) | lab |
  | core · System Design (`system-design`) | metropole |
  | core · Career (`career`) | entrevista |
  | java · JVM (`jvm`) | jvm |
  | java · Spring (`spring`) | vale |

  Core islands follow the Atlas order above (owner decision 3); the two Java
  islands are the two Atlas regions (owner decision 4).
- **Exceptions:** Porto's first master (`internet-como-funciona`) has no file
  in `capitulos/`; its chapter version is the pilot
  `staging/porto/internet-capitulos.js`. Career is already bilingual, so both
  languages are written directly.
- **Skipped:** `backup-*`, `revisao-*.md`, `lote*`, `regressao-*.txt`,
  `fintech/final.js` (generated bundle), `fintech/provisorio-v1port.js`
  (obsolete port).
- Alternatives: a JavaScript engine crate in Rust (lost: a heavy dependency
  for a one-time job); converting by hand (lost: 624 chapters, error-prone);
  keeping the Atlas as a live source (lost: two sources of truth).

## Consequences

- **Rule:** `atlas-snapshot.json` never enters the public repository.
- **Rule:** the PT text is the Atlas text, changed only by the mechanical
  conversion; content fixes are separate `fix(content): ...` commits.
- Running the converter twice on the same snapshot gives byte-identical
  trees. The code lives in `crates/content/src/atlas/` (C0 Task 6).

## Links

- Spec, sections 4, 7.1, 7.2 and 7.3.
- [C0 plan](../superpowers/plans/c0-atlas-conversion.md), survey, Tasks 5 to
  7 and owner decisions.
