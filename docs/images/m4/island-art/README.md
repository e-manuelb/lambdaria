# M4 Task 9 screenshots: the JVM island and arena art (subset)

Taken locally with headless Chrome on 2026-12-09 from a debug build
(`trunk serve`) of the client at `1fccd02`, with no server: `?map=<id>`
draws the map around a player of the client's own (debug builds only).
Desktop is 1000x800, the phone 390x844, both at device scale factor 1.
`?hour=12` is day and `?hour=22` night. The full set (both phones, day and
night, side-by-side compares with the reference, the plaza before and
after) is in the design folder.

| file | URL | what it shows |
|---|---|---|
| desktop-1000x800-island-day.png | `?map=island_jvm&hour=12&at=24,19` | the drying yard: roaster shed, drying floors, sacks, clay houses |
| desktop-1000x800-island-night.png | same, `hour=22` | lamps, windows and the roaster's fire lit |
| desktop-1000x800-arena-day.png | `?map=arena_jvm&hour=12` | stone floor and walls, banners, braziers, dais, floor mark (the boss comes in Task 14) |
| desktop-1000x800-arena-night.png | same, `hour=22` | the braziers' stepped glows |
| phone-390x844-island-day.png | `?map=island_jvm&hour=12&at=24,19` | the island on a phone |
| island-overview-ours.png | `?map=island_jvm&hour=12&zoom=1`, 1536x1152 | the whole island at zoom 1, to put next to the reference's `island-overview.png` |
| sheet-art-day.png | `?artSheet&hour=12`, 1800x1950 | rows: every new object kind; the boat's 4 frames; the brazier's 3 and the roaster smoke's 3; the 4 drying floors; the 4 building variants |

The reference these follow is in
`docs/superpowers/specs/assets/m4-world-islands/`.
