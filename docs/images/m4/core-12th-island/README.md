# Core Linux Task 2 screenshots: a 12th core island on the world map (subset)

Taken locally on 2026-12-16 with headless Chrome driven over the DevTools
protocol, from debug builds of the client playing against a local server
(dev login, the repository's content and quiz imported). "Before" is
`9219d41` (main), "after" is `366e60a` (this change; the drawing is the same at the head). The account plays
Java and has beaten every core boss up to Career, so all 12 core islands
are open; Linux & the Terminal still has `order = 12` in the content, so it
is the last piece of the ring until the content moves it to order 2.
Desktop is 1000x800 at device scale factor 1, `?hour=12`. The full set
(both phones, night, English and Portuguese, guest and account) is in the
design folder.

| file | state | what it shows |
|---|---|---|
| before-caldera-desktop-pt-day.png | before, the whole map at 2x, cropped around the caldera and enlarged 3x | the rim cut into 11 pieces |
| after-caldera-desktop-pt-day.png | after, same crop | the rim cut into 12 pieces: the former Delivery piece is now two, every piece joined to the next by a bridge |
| after-whole-map-on-linux-desktop-pt-day.png | after sailing to Linux, the whole map at 2x | the boat "You are here" by the 12th piece; the Java, Kotlin, Python, Rust and other archipelagos unchanged |
| after-landed-on-linux-desktop-pt-day.png | after sailing to Linux | the landing on the generic island, named "Linux e o Terminal" on the minimap |

The map follows the approved reference `m4-world-islands` (its 2026-12-13
amendment for the 12th core piece). The coastlines are OpenStreetMap data,
© OpenStreetMap contributors, under the ODbL 1.0.
