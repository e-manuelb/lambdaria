# M4 Task 13 screenshots: masters on the island (subset)

Taken locally on 2026-12-13 with headless Chrome driven over the DevTools
protocol, from a debug build of the client code in this commit, against a local
server (dev login, the repository's content imported). Desktop is 1000x800
and the phone 390x844 (touch emulation), at device scale factor 1.
`?hour=12` is day and `?hour=22` night (debug builds only). The full set
(both phones, day and night, PT and EN, the close-ups of the markers) is in
the design folder.

| file | state | what it shows |
|---|---|---|
| desktop-1000x800-day-pt-markers.png | `?map=island_jvm&at=22,21&masters=new,done,review,none`, PT | masters on their spots with gold name tags; the "!" (Torquato), the blue "?" (Nonato, Joaquim); markers forced by the debug parameter |
| desktop-1000x800-day-pt-walk.png | guest on JVM after a real crossing, PT | mid-walk to Mestre Nonato after a click on him: the walk's target on the tile in front of him |
| phone-390x844-night-en-dialogue.png | `?map=island_jvm&at=22,19&talk=3`, EN, night | Master Nonato's dialogue opened from the map, your own name hidden |
| desktop-zoom4-check.png | `?zoom=4`, PT | close-up: the green check of a done master (Dona Firmina) |

The reference these follow is in
`docs/superpowers/specs/assets/m4-world-islands/` (the island and master
screens).
