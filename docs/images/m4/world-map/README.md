# M4 Task 11 screenshots: the world map in the dock panel (subset)

Taken locally on 2026-12-10 with headless Chrome driven over the DevTools
protocol, from a debug build of the client at `57586b7` playing against a
local server (dev login, the repository's content imported, no quiz). The
account has Java progress: its track is Java, the first JVM master is done
and the second begun, and the core's first boss is beaten. Desktop is
1000x800 and the phone 390x844 (touch emulation), at device scale factor 1,
`?hour=12`. The player reached the panel the normal way: walking to the
dock and clicking (or tapping) the boat. The full set (both phones, night,
English and Portuguese, guest and account, the phone map dragged to either
end) is in the design folder.

`desktop-1000x800-on-jvm-whole.png` was retaken at `389f3e6`, after the
boat "You are here" moved next to its own island's shore; the others do not
show the boat away from the plaza and are unchanged.

| file | state | what it shows |
|---|---|---|
| desktop-1000x800-pane.png | account, "Your track" tab (Java), at the plaza | the map pane at 1x left of the island list: Java outlined in gold, its route gold, the next locked island of each archipelago with a padlock, the OpenStreetMap credit and "See the whole map" |
| desktop-1000x800-on-jvm-whole.png | same account after sailing to JVM, the whole map at 2x | JVM with its flag (visited), the small boat "You are here" by JVM, the plaza's name, "Your track" on Java's banner, the legend and the credit |
| desktop-1000x800-guest-en-whole.png | guest, English, the whole map | no gold track, every track's banner, the legend in English |
| phone-390x844-whole.png | account, phone | the whole map at 1x, dragged sideways (arrows on both sides), the legend wrapping |

The map follows the approved reference `m4-world-islands` (its world-map
and dock-picker screens). The coastlines are OpenStreetMap data,
© OpenStreetMap contributors, under the ODbL 1.0.
