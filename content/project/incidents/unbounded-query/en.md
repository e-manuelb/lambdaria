# On call: a million tickets

The import of the old help desk ran overnight. It worked: the `tickets` table now has a million rows, almost all of them from one big customer. This morning a small customer, with three tickets, complains that listing them takes seconds, and the database CPU graph is a flat line at 100%.

## What we see

- Lists that return a handful of tickets are slow.
- Memory and CPU grow with the size of the table, not with the size of the answer.

## What the check does

The check `lambdaria / incident-unbounded-query` starts your service on a fresh database, creates one ticket through the API and copies that row a million times straight into the `tickets` table. The copies leave out the columns the database fills by itself (identity columns and columns with a default), so ids must come from the database. Then a second user with three tickets, and the big customer filtering by `status=closed` (one ticket), ask for their lists fifty times each. Before that, the big customer asks once for `GET /tickets?limit=20` (`limit` comes from stage 2), and that first page must come full, with 20 tickets. It passes when:

- every list has the right items;
- all those requests together take **less than 1.5 seconds**.

The rule behind it: the work to answer a request follows the size of the page, not the size of the table.

## When you are done

Push the fix and close this issue (a commit message with `Fixes #N`, using this issue's number, does both). If your service already passes, close it: you earned it. The check stays on afterwards as a guard.
