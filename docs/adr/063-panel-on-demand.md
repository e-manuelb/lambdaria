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

## Note (2026-12-29): the profile is the third

The profile, with its appearance editor, is a fourth program,
`src/bin/profile.rs`, in `/profile/`. The rules above hold for it too.

- **Why the profile:** the game's file had grown to 1,018,548 B, and four
  candidates were measured by leaving each out of the build. Each number is
  what the game's file would lose.

  | Candidate | Game's file without it | Less |
  |---|---|---|
  | The profile | 989,109 B | 29,439 B |
  | The windows of a ban, a mute and an appeal | 997,272 B | 21,276 B |
  | The entry screens (terms, new name, first sign-in) | 999,076 B | 19,472 B |
  | The backpack and the review | 1,004,627 B | 13,921 B |

  A player opens it by choice and can wait a moment for it, which is not so for
  the entry screens or a ban.
- **What stays in the page:** the account button with its count of news, the
  first sign-in with the same editor, and the question before deleting that the
  ban and terms screens ask.
- **What only the page can do** it does when the profile asks
  (`profile_link.rs`): the colours, which also draw the canvas, the notices over
  the game, the moderation and the way to the entry screen.
- **Two copies of the character:** both programs draw it with the same code
  (`render/topdown/shot.rs`), each with its own pictures.
- The game's file went from 1,018,548 B to 997,820 B, and the profile's is
  229,959 B.

## Links

- [ADR 037](037-client-wasm-size-ceiling.md), the ceiling and its note about files
  downloaded on demand.
