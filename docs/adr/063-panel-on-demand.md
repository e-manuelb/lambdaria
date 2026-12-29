# 063. Two programs on one page: the moderation panel loads on demand

- **Status:** Accepted (size limits decided by the owner 2026-12-25)
- **Date:** 2026-12-27

## Context

Every player downloads the client's `.wasm` before the game starts, and it is
close to the 1 MB ceiling of ADR 037. The moderation panel is a large part of
it (about 75 KB `gzip -9`, measured before `wasm-opt`), and almost no player
may open it.

## Decision

- **The panel is a second program** of the client's crate
  (`src/bin/moderation.rs`), with a `.wasm` of its own in `/moderation/`. The
  page downloads it only when a moderator presses "Moderation": no preload,
  and nothing ahead of the press.
- **The two share no memory.** They talk with versioned JSON messages
  (`panel_link.rs`). The panel draws in one element the page keeps for it.
- **The page decides** when to load, wait, fail and give the focus back, in
  plain Rust tested on the host (`panel_door.rs`).
- **Another version is not a failure.** If the messages differ, the page asks
  for a reload and offers no retry. It never reloads by itself.
- **Plain file names with `Cache-Control: no-cache`.** Trunk puts no hash in
  them.
- **Size limits,** both `gzip -9`: 1,048,576 B for the game's file, which
  every player downloads (ADR 037), and 307,200 B for each file downloaded
  only when it is used. The panel is the first of these. CI fails when a file
  passes its limit.

Alternatives that lost:

- Splitting one program into parts (`wasm-split`): it needs a script of our
  own in place of Trunk's Rust step.
- A separate page for moderation: a smaller interface between the two, but it
  changes the approved design.
- A hash in the panel's names: safer when a deploy falls between the two
  requests, but the page must then learn the names at build time. "Try again"
  covers that case.

## Consequences

- **Rule:** nothing of the panel goes back into the page. CI fails if
  `index.html` names it or if the game's `.wasm` has one of its texts.
- **Rule:** a change to a message raises `VERSION`. The names `start` and
  `hear`, the field `v` and the first message are the same in every version.
- **Rule:** leptos' `delegation` feature stays off.
- Code that both use is in both files, so the two together are larger than one
  was.
- The rights do not change: the files are public, and the server checks every
  request.
- The game's file went from 1,045,390 B to 964,780 B, and the panel's is
  254,804 B.

## Note (2026-12-28): the pattern serves two panels

The project panel (Project, Bench and On call) is a third program,
`src/bin/project.rs`, in `/project/`. The rules above hold for it as they are.

- **Shared:** when to load, wait, fail and give the focus back
  (`file_door.rs`), the envelope with the version (`envelope.rs`), the download
  (`panel_load.rs`), the panel's way to talk to the page (`page_talk.rs`) and
  the loading window (`ui/load_window.rs`).
- **Apart:** the messages, each with its own `VERSION` (`panel_link.rs`,
  `project_link.rs`), and what only one of them has: roles, a waiting draft and
  old terms (`panel_door.rs`), or a project screen that the HUD and the profile
  show too (`project_door.rs`).
- Both sides of the project panel may bring a newer project screen. Each tells
  the other, and neither answers with what it was just told.

## Note (2026-12-28): the windows of a group are the third

The card of a sign, the list, the lobby and its question (M8 Task 8) are a
fourth program, `src/bin/group.rs`, in `/group/`. The rules above hold, and it
uses the same shared pieces.

- **Who owns what:** the page owns all of the state: the connection, the groups
  (`study/group.rs`) and which window is open. The panel gets a whole view with
  each change and draws it, and says which button was pressed. So a file that is
  late, blocked or broken loses nothing: the player is still in the group, and
  the next try gets the same view.
- **The page keeps** the signs over the leaders, the "Groups" button, the entry
  in the boss's rules and the notices, all of which show with no window open.
- **No button opens it:** the server lets a player in, and then the window
  opens. The door (`group_door.rs`) follows the groups instead of a press.
- **Closing the loading window does not leave the group.** The sign, the button
  and the mark open it again.
- **Faces:** the panel makes the canvas and the page draws in it, as the page
  has the code of the sprites already.
- **The fight** (Task 9) is one more field of the view and more presses, with a
  higher `VERSION` in `group_link.rs`.
- The game's file went from 1,051,662 B to 1,041,030 B, and the windows' is 148,176 B.

## Links

- [ADR 037](037-client-wasm-size-ceiling.md), the ceiling and its note about files
  downloaded on demand.
