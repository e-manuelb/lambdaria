# 012. Guest identity

- **Status:** Accepted
- **Date:** 2026-12-03

## Context

M1 has guests only: no login, accounts or database (spec 8.1, M1 plan).
Each guest still needs a name above their character and a look, and other
players must be able to tell guests apart. Players can't type names in M1,
so the names must be safe by construction. The plaza mixes players in
Portuguese and English, and a guest's name is one string that everyone
sees.

## Decision

- **Id:** the server gives each connection a `PlayerId`, counting up from
  1 while the process runs. It is not stored and not reused within a run.
- **Name:** an animal and a number from 10 to 99, such as "Panda 42",
  picked at random. The animals are spelled the same in Portuguese and
  English, so the name reads right for everyone:
  Alpaca, Anaconda, Bonobo, Condor, Dingo, Flamingo, Hamster, Iguana,
  Jaguar, Kiwi, Panda, Puma, Tapir, Zebra.
  That gives 1,260 names, all under the 24-character limit. Two guests may
  share a name; their ids still differ.
- **Look:** random, every index below its count in `Look` and each extra
  (cap, glasses, beard) on for one guest in four.
- **Randomness:** `std`'s `RandomState`, the seed behind `HashMap`, hashed
  once per pick. It is enough for names and looks and adds no dependency.
  It must not be used for anything secret.
- A guest gets a new name and look on every connection; nothing is kept
  after they leave.
- Rejected:
  - "Guest Fox 42", the plan's example, with a word list per language: the
    name is one string, so a Portuguese player would read an English name
    or the other way round. "Panda 42" needs no translation.
  - Letting guests type a name: needs the moderation that comes with
    accounts in M2.
  - The `rand` crate: one more dependency for picks that don't need it.

## Consequences

- **Rule:** names shown to others come only from this list until accounts
  exist (M2). The server never accepts a name from a client in M1.
- **Rule:** a new animal must be spelled the same in Portuguese and
  English, be safe to show to anyone, and have no offensive or vulgar
  slang meaning in either language. "Piranha" was taken out for that: in Brazilian Portuguese it is
  also an insult.
- Accounts in M2 replace these names with the display name chosen at
  first login (spec 8.1); guests keep this scheme.
- Code: `crates/server/src/guest.rs` (list, name, look), used by
  `rooms.rs` on join. Name and look stay the same through doors (ADR 020).

## Links

- Spec, sections 8.1 and 11.
- M1 plan, Global Constraints ("Guests only") and Task 4.
- ADR 010 (rooms as tasks).
