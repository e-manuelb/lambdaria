# M4 Task 12 screenshots: the boat crossing and the arrival (subset)

Taken locally on 2026-12-11 with headless Chrome driven over the DevTools
protocol, from a debug build of the client at `b042029` playing against a
local server (dev login, the repository's content imported). Desktop is
1000x800 and the phone 390x844 (touch emulation), at device scale factor 1.
`?hour=12` is day and `?hour=22` night (debug builds only). The player
reached the panel the normal way (walking to the boat and clicking it) and
pressed "Set sail"; the crossing shots were taken about 1.9 s in, the
arrival 0.5 s after landing. The full set (both phones, night, English, the
way back) is in the design folder. The two crossing shots and the way-back
panel were retaken on 2026-12-12 with the client at `eae5b26` (the sea's
glints, the "you are here" row); the arrival shot is from `b042029`.

| file | state | what it shows |
|---|---|---|
| desktop-1000x800-crossing-day.png | account (Java track), plaza to JVM, about half-way, PT | the band "Rumo à Ilha JVM" with the route bar, the boat bobbing on the moving sea with its drifting glints, its wake |
| phone-390x844-crossing-night-en.png | same, phone, `hour=22`, EN | the band below the status, the boat's lamp at night |
| desktop-1000x800-arrival-day.png | just landed on JVM, PT | the arrival band "Ilha JVM · Trilha Java" at the top centre (gone after about 3 s) |
| desktop-1000x800-way-back-panel.png | on JVM, the island boat's panel, PT | the plaza row above the track's islands, picked: "Destino: Praça Lambda"; the JVM row reads "Você está aqui" and cannot be picked |

The reference these follow is in
`docs/superpowers/specs/assets/m4-world-islands/` (the crossing screen).
