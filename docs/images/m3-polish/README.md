# M3 polish screenshots (subset)

Before/after pairs for the M3 polish fixes. Taken locally with headless Chrome
on 2026-12-08/09: `before-*` is origin/main `55c7c5f`, `after-*` is the client at
`d7e1011` (the commits after it only add docs and these images). Phones are
emulated with Chrome DevTools (360x800 and 390x844, device scale factor 1,
touch on); desktop is 1000x800. The full set (182 pairs, every point at
360x800, 390x844 and 1000x800 in PT and EN) is in the design folder.

| file (after `before-` / `after-`) | point | what to compare |
|---|---|---|
| p1c-incident-wrong-en-360x800-day.png | 1 guest notice | before: the notice covers the wrong-answer hint; after: hidden while the panel is open |
| p1c-incident-wrong-en-1000x800-day.png | 1 guest notice | same, desktop |
| p2-victory-guest-island-pt-360x800-day.png | 2 guest boss win | before: "Ilha aberta"; after: "Entre com sua conta para abrir Algoritmos" + Entrar |
| p2-victory-guest-island-en-1000x800-day.png | 2 guest boss win | same, EN desktop |
| p3-victory-card-guest-en-360x800-night.png | 3 victory card | before: notices show through; after: opaque |
| p4a-complete-right-after-retry-en-360x800-day.png | 4a Try again | before: "Try again" next to the header after a right answer; after: gone |
| p4a-choice-right-after-retry-en-1000x800-day.png | 4a Try again | same, choice question |
| p4b-code-options-p2-1-en-360x800-day.png | 4b code options | before: wraps inside names; after: at spaces and dots (options are shuffled per run) |
| p4c-catalog-boss-row-java-pt-360x800-day.png | 4c fight button | before: "Enfrentar"; after: "Lutar" (pairs with "Lutar de novo") |
| p5a-after-digits-en-1000x800-day.png | 5.1 focus | before: digits land in the chat input; after: the battle has the focus |
| p5b-causedby-attack-pt-360x800-day.png | 5.2 translations | before: "Caused by:" in PT; after: "Causado por:" |
| p5d-rules-coffee-button-en-360x800-day.png | 5.4 coffee | before: no coffee button on the phone rules screen; after: shown, disabled |
