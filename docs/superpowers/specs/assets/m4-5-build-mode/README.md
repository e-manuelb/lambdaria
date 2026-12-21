# M4.5 reference: build mode

The Designer's M4.5 build-mode reference, approved for the build-mode spec
(`docs/superpowers/specs/2026-12-13-build-mode-design.md`). Copied here with
the first code PR that uses it (M4.5 Task 10, the track project screen).
The full set of reference screenshots stays with the Designer; a subset is
in `docs/images/m4-5/reference/`.

A prototype drawn only with code (canvas, inline SVG and CSS): no images, no
network, no external fonts. Every visible text comes from `keys.js` (PT and
EN); `keys.md` lists the keys and is generated from it by
`tools/keys-md.mjs`. Stage, exercise and incident texts are illustrative
(`build-content.js`).

## How to open

Open `index.html` in a browser (it works from disk):

```
index.html?screen=<screen>&state=<state>&n=<n>&lang=en&night&guest
```

| Screen | Parameters | States |
|---|---|---|
| `world` | `guest`, `night` | the plaza with the Project (P) button in the HUD; with `guest`, no button |
| `build` | `state=` | **Project:** `none`, `none-filled`, `linking`, refusals (`bad-url`, `not-found`, `private`, `not-yours`, `wrong-template`, `already-linked`, `no-project-for-track`), `none-dormant`, `linked`, `checking`, `too-soon`, `busy`, `relink`, `unlink-confirm`, `visible-on`, `complete` · **Workshop:** `workshop-list`, `workshop-download`, `workshop-downloading`, `workshop-ide`, `run-running`, `run-pass`, `run-fail`, `run-error`, `run-timeout`, `workshop-done` · **On call:** `oncall-list`, `oncall-empty`, `oncall-none-left`, `oncall-no-project` |
| `profile` | `n=0\|1\|all`, `night` | the account menu with the build-mode section |
| `card` | `n=0\|some\|all`, `night` | another player's card with their insignias |
| `sheet` | | the sheet of the 11 insignias |

`tools/shoot.mjs` takes the screenshots of every state.
