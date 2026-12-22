# On call: everything stopped, even reading

A batch job from another team locked the rows of `tickets` and forgot to finish. Changing a ticket had to wait, which is fair. But a minute later **reading** a ticket failed too, and reads need no lock at all. The whole service looked dead while the database was idle.

## What we see

- Writes pile up behind the lock.
- Reads answer `503` or take many seconds, though nothing stops them in the database.

## What the check does

The check `lambdaria / incident-pool-exhaustion` starts your service with `DB_TIMEOUT_MS=3000`, locks the ticket rows with `SELECT ... FOR UPDATE` from a connection of its own, and sends 32 `PATCH` requests at once. Four seconds later, with the lock still held, it reads a ticket. It passes when:

- each read answers `200` in **less than 1 second**;
- no write claims success while the row is locked: each one answers an error instead of hanging;
- after the lock is gone, a `PATCH` works again, quickly.

## When you are done

Push the fix and close this issue (a commit message with `Fixes #N`, using this issue's number, does both). The check stays on afterwards, so the problem cannot come back unnoticed.
