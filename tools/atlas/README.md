# Atlas exporter (one-shot)

`export.mjs` turns the Atlas RPG source (the owner's local copy, not a Git
repository) into one sorted JSON snapshot. It was run once for C0 and is not
meant to run again: after C0, the Lambdaria files are the source of truth
([ADR 016](../../docs/adr/016-atlas-import.md)).

> **Warning: the conversion is one-shot too.** Do not re-run the exporter or
> `lambdaria-content convert-atlas` over the existing trees. The converter
> rewrites every file it produces, so a re-run overwrites what was reviewed
> by hand after C0's conversion: the question tags (`neutral` or a track) in
> the quiz repository and the `bound` fields of the core chapters
> ([content-tagging-c0.md](../../docs/content-tagging-c0.md)). The files in
> `content/` and in `lambdaria-quiz` are now the source of truth; fix
> content there, with `fix(content): ...` commits.

## Run

Node 18 or newer, no dependencies:

```sh
node tools/atlas/export.mjs <atlas-root> > snapshot.json
```

`<atlas-root>` is the folder that holds `staging/` and `atlas/`. Two runs on
the same Atlas give byte-identical output.

The exporter only `require`s the Atlas data files (`mapa.js`, `mestres-*.js`,
`capitulos/*.js`, `porto/internet-capitulos.js`, `chefe*.js`) and reads the
region and master order from `atlas/assets/rpg/mundo.js` as text. It never runs
any other Atlas script.

## Where the output goes

The snapshot holds questions and answers, so it lives only in the private
`lambdaria-quiz` repository, as `import/atlas-snapshot.json`. The Rust
converter (`lambdaria-content convert-atlas`) reads it from there.

**Never commit the snapshot to this repository.** `.gitignore` excludes
`snapshot.json` and `atlas-snapshot.json` as a safety net.

## Leak check

`leak-check.mjs` checks that no Atlas explanation or hint (`why`, `porque`,
`dica`) reached the public `content/` folder (ADR 004). It draws a seeded
sample from the snapshot and runs `git grep -F` for each string under
`content/`; it exits 1 on any hit, and it never prints the strings
themselves:

```sh
node tools/atlas/leak-check.mjs ../lambdaria-quiz/import/atlas-snapshot.json --seed 7 --n 200
```

Strings that the Atlas also shows in a public field (one trap hint repeats
the master's greeting) are excluded from the sample; the summary line says
how many.
