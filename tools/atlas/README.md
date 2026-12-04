# Atlas exporter (one-shot)

`export.mjs` turns the Atlas RPG source (the owner's local copy, not a Git
repository) into one sorted JSON snapshot. It was run once for C0 and is not
meant to run again: after C0, the Lambdaria files are the source of truth
([ADR 016](../../docs/adr/016-atlas-import.md)).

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
