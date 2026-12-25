# 052. Fonts are subset, renamed when needed, and served from our origin

- **Status:** Accepted (decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review)
- **Date:** 2026-12-22

## Context

The new interface uses three open fonts: Pixelify Sans for titles, Space Grotesk for text and Share Tech Mono for labels and code. Google Fonts would see the address of every player. The full files are larger than the game needs. Until now the project's rule was no third-party art, names or assets.

## Decision

- **The fonts are committed as `.woff2` in `crates/client/fonts/`** and served from our own origin. Nothing is asked of a third party.
- **`tools/fonts/subset.sh` makes them** from the official files, pinned by commit and SHA-256, with a pinned fontTools in a throwaway environment. The same input gives the same bytes. It keeps Latin letters with accents, digits and the punctuation the game uses. The three files may take 60 KB (61,440 bytes) at most.
- **The start of a file's SHA-256 is in its name.** The script also writes `styles/fonts.css`, because Trunk does not rewrite the addresses inside a CSS file. A changed font has a new address, so `_headers` lets browsers keep the fonts for a year.
- **Digits in titles come from Space Grotesk** (2026-12-24). Those of Pixelify Sans are easy to misread: "2/5" looked like "8/S". Its `@font-face` has a `unicode-range` without 0-9, and Space Grotesk is next in `--font-title`. The files did not change.
- **Licences.** All three use the SIL Open Font License 1.1, and the official licence texts go beside the files, unchanged. Share Tech Mono reserves the name "Share", which a modified version may not use, and we read a subset as a modified version: ours is called **Lambdaria Mono**, in the file's own name records, in the CSS and in the file name. Its copyright and licence records stay. The other two reserve no name.
- **The asset rule gets one exception:** open fonts, with their licences, and nothing else.
- `subset.sh --verify` checks names, licences, checksums and sizes, and runs in CI.

Alternatives that lost: Google Fonts, for the reason above; the full files, for their size; and system fonts alone, which look different on each device.

## Consequences

- **Rule:** a new or updated font goes through `subset.sh`, never copied in by hand, and its licence is read for a reserved name.
- A letter a font lacks is drawn by the system font: the list is in `crates/client/fonts/README.md`.
- The browser asks for a font only when some text uses it. The screens still in the old look use the system font, so each font is first requested when a migrated screen needs it.

## Links

- The three fonts with some of the colours: [Light](../images/m4-6/fonts-light.png), [Night](../images/m4-6/fonts-night.png).
- [Interface plan](../superpowers/plans/ui-refresh.md), decision U5, product decision 4, Task 3.
- [SIL Open Font License](https://openfontlicense.org).
- [ADR 007](007-static-assets-worker-client.md), [ADR 043](043-workshop-runtimes-self-hosted-on-demand.md).
