+++
title = "API design patterns"
npc = "Courier Odalys Rumo"
hello = [
  "Every parcel I carry has an address that must still be good next year.",
  "Teach your API to name things well, change them gently and take its time without blocking the road.",
]
after = "Names that stay, changes that say what they touch, and slow work that answers at once."

[techniques.stable-id]
name = "Name once, never reuse"
desc = "Give each resource a server-made, opaque identifier that never changes and never comes back after a delete; keep emails and positions out of names."

[techniques.patch-with-mask]
name = "Update with a field mask"
desc = "A PATCH carries the new values and a mask that lists the paths to apply, so zero, null and missing each mean one thing."

[techniques.operation-resource]
name = "Operation resource for slow work"
desc = "A call that takes long answers 202 with an operation the client reads, cancels or waits on, instead of holding the connection."

[[further_reading]]
title = "API Design Patterns"
author = "JJ Geewax"
chapter = "Parts 3-4"
+++

# Resources, names and identifiers

- A resource is a thing the API names, and the name is its address: plural nouns, children under their parents.
- An identifier is chosen once by the server, never changes and is never given to anything else.
- Zero, null and missing are three different statements, and the contract must say which one means what.

## idea.md

```md
# Resources, names and identifiers
A **resource** is a thing the API names: a shop, a ticket, a customer. Its **name** is its path.
- Collections are plural nouns: `/shops`, `/shops/7/tickets`. No verbs in the path.
- A **child** lives under its parent: `/shops/7/tickets/31`. Nest only when the child makes no sense alone and its id repeats from parent to parent.
- Two levels is usually enough. A deeper path ties every client to a tree that will change, so give the resource its own collection and point to the parent.
- An **identifier** is made once, by the server, and never changes. It is **opaque**: nobody reads meaning into it.
- It is never reused after a delete, or an old link, bookmark or log line points at a stranger.
- Not an id: an email or a name (they change), a row position (it shifts), a plain counter (anyone can guess the next one).
- Three statements: `0` is a value, `null` says "known to be empty", and a missing key says "nothing was said".
```

```notes
2 = "The path is the identity: a client keeps this string, not a number plus a rule to build the path."
8 = "A counter that restarts, or max plus one after a delete, hands out the old number again."
```

## ticket.json

```json
{
  "name": "shops/7/tickets/31",
  "customer": "customers/5",
  "title": "Screen replacement",
  "discount": 0,
  "note": null
}
```

```notes
2 = "The whole name in one string, parent included."
5 = "Zero is a value, not a gap: the ticket really has no discount."
6 = "Present and null: the note exists as a field and is empty."
```

## trap-customer.json

{{quiz:c1-trap-1}}

# Standard and custom methods

- Five standard methods cover most of an API: get, list, create, update and delete.
- A custom method is a verb after a colon, for an action no standard method can say.
- Before a custom method, ask if the action leaves something worth reading later: then it is a resource.

## idea.md

```md
# Standard and custom methods
Five **standard methods** cover most of an API:
- list `GET /shops/7/tickets`, create `POST` on the same collection.
- get `GET`, update `PATCH` and delete `DELETE` on a name.
- Every client, proxy and cache knows what they mean: `GET` is safe to cache and repeat, `DELETE` repeated leaves the same state.
A **custom method** is an action that no standard method says: `POST /shops/7/tickets/31:close`. The verb comes after a colon, on the name it acts on.
- First try the standard methods on the right resource.
- If the action leaves something you will read, list or audit later (a refund, a transfer), make that a resource and create it with `POST`.
- Only the rest is a custom method, always `POST`. A read stays a `GET`.
```

```notes
4 = "Update is PATCH here; a later chapter says why not PUT."
9 = "Custom methods are not idempotent by default: the contract says which ones are."
```

## methods.txt

```text
GET    /shops/7/tickets
POST   /shops/7/tickets
GET    /shops/7/tickets/31
PATCH  /shops/7/tickets/31
DELETE /shops/7/tickets/31
POST   /shops/7/tickets/31:close
POST   /shops/7/tickets/31/refunds
```

```notes
1 = "List."
2 = "Create."
6 = "Custom method: a verb on one ticket, after the colon."
7 = "Not a custom method: it creates a refund resource that can be listed later."
```

## incident-review.txt

{{quiz:c2-incident-1}}

# Singletons, links and kinds

- A singleton has one per parent and the life of the parent.
- A link with its own data is an association resource; a reference is a name, not a copy.
- A polymorphic resource has several kinds.

## idea.md

```md
# Singletons, links and kinds
- A **singleton sub-resource** is one per parent, with no id: `/shops/7/settings`. It lives and dies with the parent: get and update, no create, list or delete.
- An **association resource** is a link with data of its own: who works on a ticket, since when, in which role. It gets its own name, `/shops/7/assignments/12`. A link with no data can stay a field.
- A **cross-reference** points to another resource by its full name, `"customer": "customers/5"`: not a copy, which goes stale, nor a bare number.
- A reference can outlive its target: the contract says what the client sees (a name that answers `404`).
- A **polymorphic resource** is one collection with several **kinds**; a `kind` field says which, and which other fields exist. Kinds that differ most: separate collections.
- A client must tolerate a kind it does not know yet.
```

```notes
7 = "The unknown kind is the tolerant enum again, now on the field that tells kinds apart."
```

## relations.json

```json
{
  "name": "shops/7/assignments/12",
  "ticket": "shops/7/tickets/31",
  "technician": "technicians/4",
  "assigned_at": "2026-12-01T09:30:00Z",
  "device": {
    "kind": "laptop",
    "screen_inches": 14
  }
}
```

```notes
2 = "An association resource: the link itself has a name."
3 = "Cross-references: full names, followed by the client."
7 = "The kind decides that screen_inches exists; a phone would carry other fields."
```

## trap-course.json

{{quiz:c3-trap-1}}

# Partial updates

- A full replace wipes what the client did not know; a patch sends only a change.
- A merge patch says it by the keys present; a field mask lists the paths to apply.

## idea.md

```md
# Partial updates
- `PUT` sends the whole resource. A client built last year sends the old shape, and the field added this year is wiped.
- `PATCH` sends only a change. Two ways to say which fields:
- **Merge patch**: the body holds only the keys to change. A value sets, `null` clears, a missing key is left alone. A list is replaced whole.
- **Field mask**: the body holds values and a **mask** lists the paths to apply: `update_mask=title,address.city`. Body fields outside the mask are ignored. A path in the mask with no value in the body is cleared.
- In a mask, a `0` is just a value: no code guesses from truthiness.
- A mask path that does not exist, or names a read-only field such as `name`, answers `400`. A single `*` means the whole resource.
- Two clients can still overwrite each other: `If-Match` goes deeper in the next master.
```

```notes
2 = "Old clients are common: mobile apps stay in use for years."
6 = "No guessing from truthiness: being in the mask is the statement."
```

## patch.txt

```text
PATCH /shops/7/tickets/31?update_mask=title,discount
Content-Type: application/json

{ "title": "Screen and battery", "discount": 0, "note": "ignored" }

200 OK
{ "name": "shops/7/tickets/31", "title": "Screen and battery",
  "discount": 0, "note": "call before 5pm" }
```

```notes
1 = "The mask names the two fields to change."
4 = "The note is in the body but not in the mask: it is ignored."
8 = "The stored note stays as it was."
```

## incident-zero.txt

{{quiz:c4-incident-1}}

# Long-running operations

- A slow call answers at once with an operation resource and works later.
- The client polls or gets a callback; cancel is a request; a rerun must give the same result.

## idea.md

```md
# Long-running operations
A call that runs for minutes cannot hold the connection.
- The call answers `202` with an **operation resource**, `/operations/op-81`: `done`, `metadata` with progress, then a `response` or an `error`.
- It outlives the connection. Keep it a while after it ends, then delete it.
- **Polling**: the client reads it until `done`, waiting as `Retry-After` says plus a random bit (backoff with jitter).
- **Callback**: the server `POST`s the result to a URL the client registered. The receiver must be reachable, check the sender and expect duplicates. Polling stays as the fallback.
- **Cancel**: `POST /operations/op-81:cancel` is a request: the work may have ended, and nothing done is undone.
- **Rerunnable job**: a crash or retry can run work twice. Name the output after the operation and check what is done first.
- A `job` resource holds the definition; each run is one operation.
```

```notes
3 = "202 means accepted, not finished."
6 = "A duplicate delivery must not do the work twice: the idempotency lesson applies here."
```

## operation.txt

```text
POST /shops/7:exportHistory

202 Accepted
{ "name": "operations/op-81", "done": false }

GET /operations/op-81
200 OK
Cache-Control: no-store
{ "name": "operations/op-81", "done": false,
  "metadata": { "percent": 40 } }

GET /operations/op-81
200 OK
{ "name": "operations/op-81", "done": true,
  "response": { "file": "exports/history-81.csv" } }
```

```notes
1 = "A custom method on the shop: the action keeps nothing worth listing but its operation."
3 = "202: the work did not run yet."
8 = "No cache: the state changes."
15 = "The output is named after the operation, so a rerun writes to the same place."
```

## incident-export.txt

{{quiz:c5-incident-1}}
