# 021. One plaza per language

- **Status:** Accepted
- **Date:** 2026-12-04

## Context

Spec 6.2 gives each language its own plaza, capped at 50 people, with
"Plaza 2" opening when one is full. Until M2 every guest landed in the same
plazas whatever language their client showed, so a Portuguese and an
English player shared a room and, once chat arrives (M2), a conversation.
Rooms are Tokio tasks found through one directory (ADR 010), and each
interior belongs to a plaza and shares its cap (ADR 020).

## Decision

- **`Lang` lives in `shared`** (`Pt`, `En`; `"pt"` / `"en"` on the wire),
  and the client's texts use the same type, so the language a client shows
  is the language it asks a plaza in.
- **The directory keys plazas by `(Lang, n)`.** Each language numbers its
  own plazas from 1 and fills the lowest one with room; the 50 cap (ADR 010)
  and the shared count with interiors (ADR 020) hold per plaza, unchanged.
  An interior speaks its plaza's language.
- **A guest's language comes from the upgrade request,** `/ws?lang=pt|en`.
  Missing or unknown means `pt`, so an M1.5 tab still joins. From M2 Task 7
  a signed-in player's language comes from the account instead.
- **`RoomName` gains `lang`**, with `#[serde(default)]` = `Pt`. It is an
  addition, so the protocol stays at version 2: an M1.5 client ignores the
  field, and a name without it decodes as Portuguese.
- Rejected: one directory per language (a second lock and a second set of
  timers for no gain); the language as a field of each plaza searched in a
  `Vec` (the key makes "Plaza 2 in English" one lookup).

## Consequences

- Guests of different languages never share a room, even with space to
  spare; the same plaza number exists once per language.
- `Rooms::join` takes the language as a parameter, so visiting another
  language's plaza (spec 6.2) can be added later without changing the
  directory. M2 has no UI for it.
- Rule: anything that finds a plaza must use the whole key, language and
  number; logs may carry the language tag and counts, never who joined.
- Code: `crates/shared/src/lang.rs`, `RoomName` in
  `crates/shared/src/protocol.rs`, `crates/server/src/rooms.rs`,
  `crates/server/src/ws.rs` and `ws_url` in `crates/client/src/net.rs`.

## Links

- Spec 6.2; M2 plan, Task 3 (`docs/superpowers/plans/m2-accounts-chat.md`).
- ADR 010 (rooms as tasks), ADR 020 (interiors as rooms).
