+++
title = "Collections and safe writes"
npc = "Archivist Bernarda Marcador"
hello = [
  "Every ledger here is read by many hands, and every page can change under them.",
  "Tell me how a reader keeps their place, and how a writer keeps from tearing the page.",
]
after = "Promise little, check before you write, and never throw anything away by accident."

[techniques.bind-cursor-to-query]
name = "Bind the cursor to the query"
desc = "The page token carries the position, a fingerprint of the filter and order, and an expiry. A token used with another query, or too late, is a 400, never a silent wrong page."

[techniques.per-item-results]
name = "One result per item"
desc = "A batch says whether it is all-or-nothing or partial. Partial returns one result per item, in the order sent, so the client retries only what failed."

[techniques.if-match-on-write]
name = "If-Match on every write"
desc = "A write carries the ETag it read, and the version check is part of the update itself. A stale write gets 412 and the client reads again before it changes anything."

[techniques.evolve-by-adding]
name = "Evolve by adding"
desc = "Add the new beside the old, move the clients, remove the old. A new meaning gets a new name, because no diff tool sees a meaning change."

[[further_reading]]
title = "API Design Patterns"
author = "JJ Geewax"
chapter = "Parts 5-6"
+++

# Pages that stay true

- This goes deeper than API design and OpenAPI: what the page token holds, and what a page promises.
- A token is bound to its query and expires.
- Filters are a small language: list the fields.

## idea.md

```md
# Pages that stay true
- The **opaque token** holds the position, a **fingerprint** of the filter and order, and an expiry.
- A token used with another filter or order, or after it expired, gets 400 with a stable error type. The client starts again at page one.
- The page size is not in the token: the client may change `limit` between pages.
- **Live** pages follow the data: nothing is seen twice, but a row born above the cursor never shows up. Fits feeds.
- **Snapshot** pages pin a read version in the token: the same list from first page to last, at the price of keeping old versions until it expires. Fits exports and reports.
- **Filter**: a few fields as plain parameters (`status=open`); many as an expression, `status = "open" AND total > 100`, read by a small grammar.
- Allow only listed fields and operators, cap the length, and answer an unknown field with 400: an ignored filter returns everything.
- Values reach the database as parameters, never glued into the SQL.
```

```panel
kind = "table"
title = "Two promises"
header = ["", "Live", "Snapshot"]
rows = [
  ["Token holds", "last key, fingerprint, expiry", "the same, plus a read version"],
  ["Row deleted before its page", "skipped, it is gone", "still listed"],
  ["Row changed after page 1", "seen as it is now", "seen as it was"],
  ["Cost", "nothing extra", "old versions kept until expiry"],
  ["Fits", "feeds, screens", "exports, reports"],
]
```

## trap-token.txt

{{quiz:c1-trap-1}}

# Many at once

- A batch is all-or-nothing or partial success, and the contract says which.
- A delete by criteria is the most dangerous call of an API: it needs a preview.
- Export and import are jobs with a snapshot, a report and a way to resume.

## idea.md

```md
# Many at once
- A **batch** carries many operations in one call. Both kinds cap the number of items and the body size.
- **All-or-nothing**: one transaction, one status. Use it when the items depend on each other, like moving money between accounts.
- **Partial success**: one result per item, in the order sent, with index, status and error. The client retries only the failed ones.
- Never answer 200 with the failures hidden inside.
- **Delete by criteria** removes whatever matches a filter: `DELETE /orders?filter=...`.
- Reject an empty filter and an unknown field.
- `validate_only=true` runs the same validation as the real call, changes nothing, and answers with the count and a sample of what would go.
- The real call sends back `expected_count`, and the server refuses if the number differs.
- **Export** is a job: the same filter as the list, a snapshot (chapter 1), a file that expires.
- **Import** is a job too: each record is validated, the report lists the rows that failed, and it resumes from the last good row. A natural key keeps a second import of the same file from duplicating.
```

```notes
8 = "The same code path as the real call, so the preview cannot disagree with it."
```

```panel
kind = "flow"
title = "A bulk delete that can be undone in your head"
steps = [
  "Filter on listed fields",
  "validate_only: count and sample",
  "Real call with expected_count",
  "Server compares and deletes",
  "Report of what went",
]
```

## incident-cleanup.txt

{{quiz:c2-incident-1}}

# Repeating without doubling

- Deduplicate by a client-chosen `request_id`, kept longer than any retry window.
- On 429 and 503 the server says when to come back.
- The key's store is in Fintech; here is the API contract around it.

## idea.md

```md
# Repeating without doubling
- The idempotency key and its store went deep in Fintech, in The key that remembers. Here only the API contract around it.
- Every create call and every batch item carries a `request_id`, chosen by the client, one per intention.
- The server remembers the caller, the `request_id` and a fingerprint of the body. Same id and same body: the stored answer. Same id and another body: 422.
- Keep that memory longer than the longest retry window of a client. Otherwise a late retry is a new request.
- A client that picks the name of the resource (`PUT /orders/{id}`) gets deduplication for free: the second create finds the name taken.
- On 429 and 503 the server sends `Retry-After`: a number of seconds or a date. It is the server's word on when to come back.
- The client waits at least that long, plus a small random delay. Its own backoff applies only when the header is missing.
- The server computes the value from the real situation, such as when the bucket refills, and spreads it, so clients do not return together.
```

```panel
kind = "table"
title = "What the client does"
header = ["Answer", "Retry?", "How long to wait"]
rows = [
  ["Timeout, no answer", "yes, same `request_id`", "own backoff with jitter"],
  ["429 or 503 with `Retry-After`", "yes", "at least the header"],
  ["422, same id and another body", "no: a client bug", "never"],
]
```

## incident-storm.txt

{{quiz:c3-incident-1}}

# Writing without regret

- A write carries the ETag it read, and the version check is part of the update.
- Revisions keep a history; a rollback adds to it.
- Soft delete is an undo, not an erasure.

## idea.md

```md
# Writing without regret
- **Optimistic concurrency** went deeper than the 412 of HTTP and REST: the ETag comes from the revision, so it changes on every write.
- A write carries `If-Match` with the ETag it read. Check and write are one step: `UPDATE ... WHERE id = 42 AND version = 7`. Zero rows changed means 412.
- Only a strong ETag works there: `If-Match` compares strongly, and a weak tag (`W/"v7"`) never matches.
- After a 412 the client reads again, reapplies its change on the new version and sends it with the new ETag.
- **Resource revisions**: each change makes an immutable revision with its own id, listed by `GET /documents/42/revisions`.
- A **rollback** creates a new revision with the old content. History is never rewritten.
- **Soft delete**: the row stays, marked with `deleted_at`, and reads hide it. A purge job removes it for real at `purge_at`; until then, an undelete brings it back.
- A deleted email must not block a new signup, so the unique index covers only rows that are not deleted.
- Soft delete is not erasure: personal data needs the purge or an anonymization.
```

```panel
kind = "flow"
title = "Two editors, one document"
steps = [
  "Both read: ETag v7",
  "A writes with If-Match v7: 200, ETag v8",
  "B writes with If-Match v7: 412",
  "B reads v8, reapplies, writes with v8",
]
```

## trap-update.txt

{{quiz:c4-trap-1}}

## incident-signup.txt

{{quiz:c4-incident-1}}

# Going deeper: changing a contract

- A break is structural (the shape) or semantic (the meaning), and only the first is caught by a diff.
- Expand first, migrate, then contract; versions coexist behind one core.
- Protobuf and Avro have their own rules, and big shared messages couple consumers.

## idea.md

```md
# Changing a contract
- This goes deeper than API design and OpenAPI, chapter 3: who breaks, and how you find out.
- A **structural** break changes the shape: a field removed or retyped, a new required field in a request. A diff tool sees it.
- A **semantic** break keeps the shape and moves the meaning: `PAID` now set at authorization, an amount in cents instead of units. No diff sees it: give the new meaning a new name.
- **Expansion**: accepting more (a new optional request field, a wider range) is safe. Returning more (a new field, a new enum value) is safe only for tolerant readers.
- **Coexisting versions**: old and new run side by side behind one core, with an adapter per version.
- Expand, migrate, then contract: add the new, move the clients, remove the old when the usage reaches zero.
- **Protobuf** reads fields by number, never by name: never reuse a number, and mark a removed one `reserved`.
- **Avro** resolves the writer's schema against the reader's. A new field needs a default for new readers to read old data (backward). A removed field needs a default in the old schema for old readers to read new data (forward).
- A schema registry can refuse a publish that breaks the chosen mode.
- **Stamp coupling**: sending a big shared structure to a consumer that needs two fields, so every change of the structure reaches it. Send what the consumer needs.
```

```panel
kind = "table"
title = "Which change breaks whom"
header = ["Change", "Old reader", "Old client"]
rows = [
  ["New optional response field", "fine if tolerant", "fine"],
  ["New required request field", "fine", "breaks"],
  ["Field removed from response", "breaks if it used it", "fine"],
  ["Same field, new meaning", "breaks, silently", "breaks, silently"],
]
```

## trap-field.txt

{{quiz:c5-trap-1}}

## incident-paid.txt

{{quiz:c5-incident-1}}
