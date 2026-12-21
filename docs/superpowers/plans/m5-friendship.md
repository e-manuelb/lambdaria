# M5 · Friendship

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md` (sections 8.1, 8.3 and 11)

**Status:** started. The appearance editor (Tasks 1 and 2) is scoped by the owner (2026-12-21). The friendship tasks are written when M5 starts, and the owner approves the whole plan before any task begins. The milestone order does not change.

## Task order

| Order | Task | Depends on |
|---|---|---|
| before Task 2 | Design reference for the appearance editor, approved by the owner | — |
| 1 | Appearance: choose and change the look, server and protocol | M4.5 closed |
| 2 | Appearance: the editor in the profile form and the account menu | Task 1, the design reference |
| 3 onwards | Friendship: requests, list, presence, invites | to write |
| last | Docs, manual test and staging check for all of M5 | all of the above |

The editor goes first because it needs nothing from friendship and is small. It also leaves a character preview that the friendship screens can reuse.

## Appearance editor: scope

- **Only what `Look` already has** (`crates/shared/src/protocol.rs`): hair style, hair colour, skin tone, shirt colour, cap, glasses, beard. The editor replaces the random draw with a choice.
- **Out of scope:** new clothes, items, hair styles, colours or any new drawing of the character. "Outfits and items" stays a version 1 non-goal.
- **Guests** keep a random look and get no editor.

## Task 1: choose and change the look (server and protocol)

**Today:** `auth/profile.rs` stores a random `guest::look()` in `accounts.look` with the first profile, and nothing changes it afterwards.

- [ ] `Look` gets one range check in `crates/shared`, against `HAIR_STYLES`, `HAIR_COLORS`, `SKIN_TONES` and `SHIRT_COLORS`. The server uses it for every look a player sends.
- [ ] `POST /me/profile` accepts an optional `look`. When it is absent, the server draws one as today. An index out of range is refused with 400 and a stable reason, and nothing is written. Sending the profile again still keeps the stored look.
- [ ] `POST /me/look` changes the look of a signed-in account with a finished profile, with the same range check.
- [ ] At most one change every 5 seconds per account. The server enforces it and refuses an early change with 429 and a stable reason. A refused change does not reach the database or the room.
- [ ] After the change is saved, everyone in the room, the player included, sees the new look without reconnecting. Going through a door, sailing and reconnecting keep it.
- [ ] Decide how a client from before this task handles the new room message, and test it.
- [ ] The data export (`privacy.rs`) shows the chosen look after a change. The privacy policy already lists the look; confirm its text still holds.
- [ ] ADR: amend ADR 011, which says the look is set once by the server, or add a new ADR that supersedes that part.

**Done when:** tests cover each index at its last valid value and one past it, on both routes; the 5-second limit; the stored look after a refusal; two connected players where one changes and the other sees it without reconnecting; the look after a door; and the export after a change. QA approves the PR head.

## Task 2: the editor (client)

**Needs:** the design reference approved by the owner.

- [ ] One editor component, used in two places: the first-login profile form and a new entry in the account menu.
- [ ] In the profile form it starts from a random look. A "Randomize" button ("Sortear") draws another one, in both places. In the account menu it starts from the current look.
- [ ] Controls for the seven fields of `Look`, and none for anything else.
- [ ] A live preview drawn by the game's own character renderer, in the style of spec section 11: all eight directions, standing and walking. It respects the reduced-motion setting.
- [ ] From the account menu, nothing is sent until the player saves; cancel keeps the old look. The 5-second refusal and a network failure show a clear message and keep the choices.
- [ ] Keyboard and touch both work, at phone width too. Colour options have text labels, not colour alone. All text is in PT and EN.
- [ ] Guests do not see the entry.

**Done when:** a new account keeps the look it chose; an existing account changes it and a second browser in the same room sees it live; the client stays inside its `.wasm` size budget. **QA and the Designer approve the same head SHA.**

## Friendship tasks

To write when M5 starts (spec section 8.3): request, accept, decline and remove; the friends list with who is online and where; invites.
