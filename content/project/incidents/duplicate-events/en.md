# On call: customers got two emails

You shipped on Friday afternoon. During the deploy the old and the new copy of the service ran side by side for a while, on the same database, as they always will from now on. The team that sends the emails says many customers got **every notification twice**.

The receiver can drop a repeated event id, but theirs does not do it yet, and one deploy should not flood it.

## What we see

- With one copy running, each event arrives once.
- With two copies, the same event `id` arrives from both.

## What the check does

The check `lambdaria / incident-duplicate-events` starts two copies of your service on one database, both sending to a receiver that takes 100 ms to answer, then creates and changes tickets through both. It passes when:

- every event arrives, and **none arrives twice**;
- the events of one ticket arrive in order of `version`.

Nothing fails in this check: the receiver accepts every call. The duplicates have to be prevented on your side.

## When you are done

Push the fix and close this issue (a commit message with `Fixes #N`, using this issue's number, does both). The check stays on afterwards, so the problem cannot come back unnoticed.
