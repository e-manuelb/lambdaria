# 050. Question reports

- **Status:** Accepted (decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review)
- **Date:** 2026-12-22

## Context

M3 left a "report this question" button for M9. The assessment is private (ADR 004), so a report must not copy or reveal an answer. M9 Task 23 builds the server's side and Task 24 the client's.

A question id is not enough to find a question. `c<chapter>-q<n>` is unique only inside its master, and a boss's `p2-<n>` only inside its boss. A track variant has the same id as its original, and each text exists in PT and EN.

## Decision

- A report stores which question it is about (below), a category (`wrong_answer`, `unclear`, `typo`, `other`) and an optional text of up to 300 characters. **Never an answer**, not even the player's pick, and the server never says whether the reporter is right.
- **Moderators and the owner** read and close these reports.
- Accounts only.
- One open report per account, `source` and `question`, whatever the variant or language. This is on purpose, to keep it simple. 10 per hour, counted apart from player reports.
- The panel groups reports by `source`, `question`, `variant` and `lang`, with the number of open reports and the texts, without names and without the question's text. For each report it lists its id (the one the close route takes), the place, the date and whether its `quiz_digest` is the one the server is serving.
- A report is the account's own data: `ON DELETE CASCADE`, and in the export.
- Purged 90 days after closing, or a year after sending if nobody closed it. A closed report counts from its closing only.
- The button appears only after the answer, and not for guests (Task 24).

### What the client holds

| Place | Client holds | Only the server knows |
|---|---|---|
| Chapter | master, chapter, question id | variant served, quiz digest |
| Review | master, question id | variant served, quiz digest |
| Boss, phase 2 (solo) | boss, question id | variant served, quiz digest |

A chapter's question id, `c<chapter>-q<n>`, names its chapter, so in a review too the client knows the chapter as soon as the question is asked.

The client also knows its language and track, but the report takes them from the server. There is no group battle yet; M8 must give its questions the same fields.

Today the server does not keep all it must add. The study session and the boss fight keep neither the variant nor the text language of a question (the language is known only to the connection), and the loaded catalog has no quiz digest. Task 23 records the first two when the question is picked and loads the digest with the catalog.

### Stored fields

The client sends `place`, `source`, `question`, `category` and `text`. **The server adds the rest.**

| Field | Filled by | Meaning |
|---|---|---|
| `place` | client, checked | `chapter`, `review` or `boss` |
| `source` | client, checked | master id for `chapter` and `review`, boss id for `boss` |
| `question` | client, checked | `c<chapter>-q<n>`, or `p2-<n>` for a boss |
| `variant` | server | track of the variant served; empty for the original |
| `lang` | server | language of the text served: `pt` or `en` |
| `quiz_digest` | server | `content_versions.quiz_digest` of the content that served it |
| `created_at` | server | when the report was sent |

`variant` is not the player's track: a player on a track gets the original when a question has no variant for it.

**Chapter**

| Field | Example |
|---|---|
| `place` | `chapter` |
| `source` | `llms-rag` |
| `question` | `c1-q1` |
| `variant` | `rust` |
| `lang` | `en` |
| `quiz_digest` | the SHA-256 in hex, 64 characters |
| `created_at` | `2026-12-23T14:05:00Z` |

**Review**

| Field | Example |
|---|---|
| `place` | `review` |
| `source` | `algo-binary-search` |
| `question` | `c2-q1` |
| `variant` | empty |
| `lang` | `pt` |
| `quiz_digest` | as above |
| `created_at` | `2026-12-24T09:30:00Z` |

**Boss**

| Field | Example |
|---|---|
| `place` | `boss` |
| `source` | `algo-dragon` |
| `question` | `p2-1` |
| `variant` | empty |
| `lang` | `en` |
| `quiz_digest` | as above |
| `created_at` | `2026-12-24T18:12:00Z` |

Only questions can be reported. Traps, incidents and a boss's phase 1 attacks have their own ids and are not covered.

### The player must have been shown it

The server judges this too. A connection keeps a list, in memory, of the questions it has judged an answer to: one entry per `place`, `source` and `question`, with `variant`, `lang` and `quiz_digest`. A new judgement replaces the old entry. The list holds the last 50; an older question is refused. The list outlives the chapter, review or fight, which the server drops when it ends. So a report is a message on the game's WebSocket, not an HTTP request: the server accepts it only if `place`, `source` and `question` match an entry. After a reconnect the list is empty and the report is refused.

A refusal says why. The server checks in this order:

1. `guest`: the player has no account.
2. `too_long`: the text has more than 300 characters.
3. `not_answered`: the question is not in the list. The client tells the player to answer it again.
4. `slow_down`: 10 reports in the last hour, with the seconds to wait. It is also the answer, before any other check, when the connection sends messages too fast (the limit it shares with moves). The hourly one comes before the next one, so an account over the limit gets it for a question it already reported too.
5. `already_open`: the account's report of this question is still open.
6. `failed`: the database failed or took too long. It never says that the report was stored. In the rare case that it was (the time ran out while the database was confirming it), a retry gets `already_open`.

### From a report to the file

In `lambdaria-quiz`:

1. `chapter` or `review`: find the folder whose `meta.toml` has `master = "<source>"`. `boss`: the folder is `bosses/<source>/`.
2. In `meta.toml`, find `question` under `[[questions]]` (`[[phase2]]` for a boss).
3. In `<lang>.toml`, read `[questions.<question>]` (`[phase2.<question>]` for a boss), adding `.variants.<variant>` when `variant` is not empty.

A language-bound chapter's variants have their own ids, so they need no `variant`.

### When the content changes

- **Reordered:** nothing happens. Folders are found by master id and questions by question id, not by position.
- **Edited:** `quiz_digest` differs from that of the content the server is serving, and the panel says the content changed since the report. The digest covers the whole quiz, so this does not mean this question changed. A digest is not a commit: the team uses `created_at` to find the right point in the Git history of the folder.
- **Removed or renamed:** the report stays and can still be closed. Nothing is deleted or remapped. The team finds the old question in Git history. This relies on the rule that ids are never reused or renumbered ([content format](../content-format.md)), so reviewers of content PRs must keep it.

No other content version is stored. The database keeps only two versions, so an old version number would lead nowhere.

## Consequences

- **Rule:** no response about a question report may carry an answer. What the server stores about the question is ids, a language, a hash of the whole quiz and a time. The free text is the player's own, with filtered words masked before it is stored, as in the details of a player report. It is shown only to moderators, the owner and, in the export, its author.
- Closing does not store who closed, and is not in the moderation history: the privacy policy does not say so. Closing closes every report of the group that is open when it reads the group. That includes reports the moderator has not read: those that came after they loaded the list, and those beyond its 200. Only a report sent after that read stays open.
- A player who reconnects before reporting loses the chance until they answer that question again.
- Task 23 touches the shared protocol and the WebSocket handler.
- **The slice can be cut** without touching the rest of M9.

## Links

- [M9 plan](../superpowers/plans/m9-moderation-privacy.md), question 10, Tasks 22 to 24.
- Spec section 7.3. [ADR 004](004-assessment-in-private-repo.md), [ADR 028](028-personal-data-export-deletion.md), [ADR 035](035-track-variants-in-the-core.md).
