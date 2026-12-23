# Core Linux island: manual test

**Purpose.** The closing checklist of the "Linux & the Terminal" core island
([`core-linux-terminal.md`](../superpowers/plans/core-linux-terminal.md),
Task 5). An item passes only if the whole expected behaviour holds.

```
Tested SHA: 031678d9 (staging and local); quiz 194cfa2 in the local runs
Staging URL: https://staging.lambdaria.dev
Tester: QA Conteúdo
Date: 2026-12-23
Result: all items passed
```

**How it was run.** Some items ran on staging and others on a local server
with the development login, without seeding the database; each row says which.
Items 1 and 2 were seen on screen in a tab already signed in with the owner's
account (walked to the boat and opened panels; no chapter or fight), before the
decision not to use it. No other item used a personal account on staging. Items
4 and 5 were not seen on the staging screen (staging was checked through the
API).

## Checklist

| # | Expected | Result | How |
|---|---|---|---|
| 1 | The catalogue and the dock list 12 core islands in order, Linux 2nd | P | staging `031678d9`, API and the lessons screen |
| 2 | The world map draws Linux between Networking and Algorithms, with bridges | P | staging `031678d9`, screen |
| 3a | A guest and a new account start as before: Networking open, Linux and Algorithms locked | P | staging `a6e2c339`, protocol, PT and EN; local `031678d9`, protocol and screen |
| 3b | Beating the Networking boss opens Linux (Algorithms stays locked); beating `server-oom-killer` opens Algorithms | P | local `031678d9`, protocol |
| 4 | An account on any track gets the same bash lesson | P | staging `031678d9`, API: 8 masters, PT and EN, identical JSON on Java, Rust, Kotlin, Python, JS/TS and Go. Local, screen, PT: chapter 1 of `permissions-and-users` on the 6 tracks |
| 5 | Transcripts show their note line in PT and EN | P | staging `031678d9`, API, 19 files; local, one checked on screen. `shell-and-pipes`, `files-and-streams` and `processes-and-signals` have no transcript |
| 6 | The boss fight's 8 attacks and 4 phase 2 items work in PT and EN | P | local `031678d9`, full fight on screen in both languages (PT repeated on an account that had already won); the wrong-answer path by protocol only, in EN |
| 7 | `deploy-staging` is green and a chapter of each master is playable | P | staging deploy runs 51369763106 and 51373306520 (both at `a6e2c339`); local, protocol, every chapter in PT and chapter 1 of each in EN; on screen only `permissions-and-users` (PT complete, EN up to step 3 of 4) |

**Note on item 4.** Core islands appear only on the common core tab, so "one
master per track tab" means an account on each track.

## Defects found

None that fail an item. One minor text defect: accents are missing in two
Portuguese strings of the boss in the private quiz repository.
