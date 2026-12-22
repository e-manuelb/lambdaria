# On call: the database got slow

It is 09:12, the sales team just opened the day, and the support chat is filling up: "tickets take forever to open". Your service is up and the database is up. It is only **slow**: the network in between now adds about 400 ms to every answer Postgres gives.

You cannot fix the network today. You can change how much your service depends on it.

## What we see

- `GET /tickets/{id}`, the most used route, went from a few milliseconds to more than a second.
- No errors, no timeouts. People just wait, click again and wait more.

## What the check does

The check `lambdaria / incident-slow-database` starts your service with Toxiproxy between it and Postgres, with `DB_TIMEOUT_MS=5000`. It creates a ticket, reads it for a while, then adds 400 ms of latency and reads it again. It passes when:

- a typical read of one ticket takes **less than 1 second** with the delay on;
- after a `PATCH`, the next read shows the new value. A fast answer that is out of date does not count.

## When you are done

Push the fix and close this issue (a commit message with `Fixes #N`, using this issue's number, does both). The check stays on afterwards, so the problem cannot come back unnoticed.
