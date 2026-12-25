# The interface's fonts

Made by [`tools/fonts/subset.sh`](../../../tools/fonts/subset.sh); do not edit
or replace a file by hand. Why they are here: [ADR 052](../../../docs/adr/052-self-hosted-fonts.md).

| File | Font | Weights | Use | Licence |
|---|---|---|---|---|
| `pixelify-sans-*.woff2` | Pixelify Sans | 600 | titles, except the digits | `pixelify-sans-OFL.txt` |
| `space-grotesk-*.woff2` | Space Grotesk | 400 to 700 (variable) | text | `space-grotesk-OFL.txt` |
| `lambdaria-mono-*.woff2` | Lambdaria Mono, a renamed subset of Share Tech Mono | 400 | labels and code | `lambdaria-mono-OFL.txt` |

- All three use the SIL Open Font License 1.1. The licence files are the
  official ones, unchanged. Share Tech Mono reserves the name "Share", so our
  modified copy has another name, inside the file too.
- The number in a file name is the start of the file's SHA-256. The
  `@font-face` rules are in `../styles/fonts.css`, written by the same script.
- Titles take 0-9 from Space Grotesk, because the digits of Pixelify Sans are
  easy to misread: its `@font-face` has a `unicode-range` that leaves them out.
- `subset.sh --verify` checks names, licences, checksums and the 60 KB limit.
  CI runs it.
- The files have Latin letters with accents and common punctuation. What a
  font does not have is drawn by the system font: in all three `✓`, `✔`, `●`
  and the box-drawing characters; also arrows, `∅` and `ⁿ` in Pixelify Sans;
  `λ` and other Greek letters in Space Grotesk; and Greek, arrows, most of
  Latin Extended (such as `ő`, `č`, `ğ`) and some superscripts in Lambdaria
  Mono. Portuguese is complete in all three.
