# M4 Task 10 screenshots: the plaza dock and the destination panel (subset)

Taken locally on 2026-12-09 with headless Chrome driven over the DevTools
protocol, from a debug build of the client at `637ad69` playing against a
local server (dev login, the repository's content imported, no quiz).
Desktop is 1000x800, the phones 390x844 and 360x800 (touch emulation), all
at device scale factor 1. `?hour=12` is day and `?hour=22` night (debug
builds only). The player reached the panel the normal way: walking to the
dock and clicking (or tapping) the boat. The full set (every tab, both
phones, guest, English, side-by-side compares with the reference, the
plaza before and after) is in the design folder.

| file | state | what it shows |
|---|---|---|
| desktop-1000x800-dock-day.png | account, panel closed, on the boat's front tile | boat, port sign, barrel, the ferryman with his blue tag, the "Click the boat to travel" hint |
| desktop-1000x800-dock-night.png | same, `hour=22` | the boat's lamp and the dock by night |
| phone-390x844-dock-day.png | same, on a phone | the "Tap the boat to travel" hint |
| desktop-1000x800-panel-your-track.png | account (Java track), "Your track" tab | JVM open and picked, Spring locked behind the JVM boss, 6 more islands coming soon, "Set sail" enabled |
| desktop-1000x800-panel-guest.png | guest, Java track opened from "Other tracks" | the first island open, the next one "Sign in with GitHub" |
| desktop-1000x800-panel-refused.png | account, after a raw `Sail` to `java/spring` | the server's refusal (`no_map`) shown in the panel; JVM shows "Quick return" after a real crossing |
| phone-360x800-panel-your-track.png | account, phone 360 | full-screen panel, tabs on one line with the star badge, fixed footer |

The reference these follow is in
`docs/superpowers/specs/assets/m4-world-islands/`; the world map pane on
the left of the reference's panel is Task 11.
