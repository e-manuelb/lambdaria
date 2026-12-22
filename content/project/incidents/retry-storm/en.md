# On call: the retry storm

The team that receives your events calls. Their system had a bad night, and while it was trying to get back on its feet your service kept knocking. When it answered `503` with a `Retry-After` header, asking for a few seconds of peace, the next call arrived almost at once.

"We are not down because of you," they say. "But you are not helping."

## What we see

- Calls to the event receiver arrive sooner than it asks.
- During an outage, every call is a failure that costs both sides.

## What the check does

The check `lambdaria / incident-retry-storm` points `EVENT_SINK_URL` at a fake receiver that fails on purpose. It passes when:

- after a `503` with `Retry-After: 3`, the next call comes **at least 3 seconds later**;
- with the receiver down for 4 seconds and five events waiting, it gets **at most 8 calls**;
- once it is back, all events arrive, oldest first.

Losing events to stay quiet is not a fix.

## When you are done

Push the fix and close this issue (a commit message with `Fixes #N`, using this issue's number, does both). The check stays on afterwards, so the problem cannot come back unnoticed.
