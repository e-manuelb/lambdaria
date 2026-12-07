# Movement feel: before and after (board row 371)

Measured with the debug `?trace` flag (one line per frame) in headless Chrome
driving the local debug build, 60 frames a second, at 1000x800 (zoom 2) and
390x844 (DPR 3, zoom 3). Speeds are in world pixels per second (screen pixels
are the zoom times that); a straight step is 32 px in 250 ms, 128 px/s.

## Walking speed (defect 1)

| scenario | viewport | straight px/s before | after | diagonal px/s before | after | diagonal / straight before | after | turn window px/s before | after |
|---|---|---|---|---|---|---|---|---|---|
| diag_flip | desktop | 130.6 | - | 181.2 | 127.2 | 1.388 | - | 168.6 | 124.2 |
| diag_flip | phone | 128.0 | - | 181.0 | 127.2 | 1.414 | - | 168.6 | 124.2 |
| diag_flip_gap | desktop | 131.3 | - | 180.4 | 127.2 | 1.374 | - | 163.3 | 124.2 |
| diag_flip_gap | phone | 128.0 | - | 181.0 | 127.2 | 1.414 | - | 163.3 | 124.2 |
| diag_press_other | desktop | 128.9 | 128.9 | 181.3 | 127.4 | 1.406 | 0.988 | 142.1 | 126.9 |
| diag_press_other | phone | 128.9 | 129.0 | 181.3 | 127.4 | 1.406 | 0.987 | 142.1 | 126.9 |
| diag_release | desktop | 128.0 | 126.3 | 181.0 | 127.3 | 1.414 | 1.008 | 156.2 | 125.5 |
| diag_release | phone | 129.3 | 126.3 | 181.3 | 127.3 | 1.402 | 1.008 | 156.2 | 125.5 |

`-`: no straight frames in that run (the flip scenarios walk only diagonals after the change).
The turn window is the 250 ms around each change of direction.

## Per-frame moves when sitting (defect 2) and turning

| scenario | viewport | max character px/frame before | after | max camera px/frame before | after | frozen frames before | after |
|---|---|---|---|---|---|---|---|
| diag_flip | desktop | 3, 3 | 2, 2 | 3, 3 | 2, 2 | 0 | 0 |
| diag_flip | phone | 3, 3 | 2, 2 | 3, 3 | 2, 2 | 0 | 0 |
| diag_flip_gap | desktop | 3, 3 | 2, 2 | 3, 3 | 2, 2 | 0 | 0 |
| diag_flip_gap | phone | 3, 3 | 2, 2 | 3, 3 | 2, 2 | 0 | 0 |
| diag_press_other | desktop | 3, 3 | 2, 3 | 3, 3 | 2, 3 | 0 | 0 |
| diag_press_other | phone | 3, 3 | 2, 3 | 3, 3 | 2, 3 | 0 | 0 |
| diag_release | desktop | 3, 3 | 2, 3 | 3, 3 | 2, 3 | 0 | 0 |
| diag_release | phone | 3, 3 | 2, 3 | 3, 3 | 2, 3 | 0 | 0 |
| sit_chair | desktop | 32, 32 | 3, 3 | 3, 3 | 3, 3 | 0 | 0 |
| sit_chair | phone | 32, 32 | 3, 3 | 3, 3 | 3, 3 | 0 | 0 |
| sit_near | desktop | 32, 32 | 2, 2 | 32, 32 | 2, 2 | 0 | 0 |
| sit_near | phone | 32, 32 | 2, 2 | 32, 32 | 2, 2 | 0 | 0 |
| sit_walk | desktop | 32, 3 | 3, 2 | 32, 3 | 3, 2 | 0 | 0 |
| sit_walk | phone | 32, 3 | 3, 2 | 32, 3 | 3, 2 | 0 | 0 |

In the study room the camera stands still (the room fits on screen), so only the character jumped there.

## Pictures

- `sit_near-desktop-before-sheet.png` / `-after-sheet.png`: 16 consecutive frames as the bench next to the spawn is sat on; before, the character and the scenery jump a tile between two frames.
- `sit_near-desktop-before.gif` / `-after.gif`: the same, as a GIF (30 fps).
- `diag_flip-desktop-before-sheet.png` / `-after-sheet.png`: 16 frames around the turn from up-right to up-left; after, each frame moves less (2 px instead of 3 on each axis).
