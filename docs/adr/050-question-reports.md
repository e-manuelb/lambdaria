# 050. Question reports

- **Status:** Accepted (decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review)
- **Date:** 2026-12-22

## Context

M3 left a "report this question" button for M9. The assessment is private (ADR 004), so a report must not copy or reveal an answer. Nothing here is built yet: M9 Tasks 22 to 24 will build it.

A question id is not enough to find a question. `c<chapter>-q<n>` is unique only inside its master, and a boss's `p2-<n>` only inside its boss. A track variant has the same id as its original, and each text exists in PT and EN.

## Decision

- A report stores which question it is about (below), a category (`wrong_answer`, `unclear`, `typo`, `other`) and an optional text of up to 300 characters. **Never an answer**, not even the player's pick, and the server never says whether the reporter is right.
- **Moderators and the owner** read and close these reports.
- Accounts only.
- One open report per account and question (master or boss, plus question id); 10 per hour, counted apart from player reports.
- The panel shows the stored fields, a count and the texts, without names and without the question's text.
- A report is the account's own data: `ON DELETE CASCADE`, and in the export.
- Purged 90 days after closing, or a year after sending.
- The button appears only after the answer, and not for guests (Task 24).

### What the client holds

| Place | Client holds | Only the server knows |
|---|---|---|
| Chapter | master, chapter, question id | variant served, quiz digest |
| Review | master, question id (the chapter only after answering) | variant served, quiz digest, chapter until the answer |
| Boss, phase 2 (solo) | boss, question id | variant served, quiz digest |

The client also knows its language and track, but the report takes them from the server. There is no group battle yet; M8 must give its questions the same fields.

### Stored fields

The client sends `place`, `source`, `question`, `category` and `text`. **The server adds the rest from its own session.**

| Field | Filled by | Meaning |
|---|---|---|
| `place` | client, checked | `chapter`, `review` or `boss` |
| `source` | client, checked | master id for `chapter` and `review`, boss id for `boss` |
| `question` | client, checked | `c<chapter>-q<n>`, or `p2-<n>` for a boss |
| `variant` | server | track of the variant served; empty for the original |
| `lang` | server | language of the text served: `pt` or `en` |
| `quiz_digest` | server | `content_versions.quiz_digest` of the content that served it |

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

**Review**

| Field | Example |
|---|---|
| `place` | `review` |
| `source` | `algo-binary-search` |
| `question` | `c2-q1` |
| `variant` | empty |
| `lang` | `pt` |
| `quiz_digest` | as above |

**Boss**

| Field | Example |
|---|---|
| `place` | `boss` |
| `source` | `algo-dragon` |
| `question` | `p2-1` |
| `variant` | empty |
| `lang` | `en` |
| `quiz_digest` | as above |

Only questions can be reported. Traps, incidents and a boss's phase 1 attacks have their own ids and are not covered.

### The player must have been shown it

The server judges this too. A connection keeps a short list, in memory, of the questions it has judged an answer to, with `variant`, `lang` and `quiz_digest`. The list outlives the chapter, review or fight, which the server drops when it ends. So a report is a message on the game's WebSocket, not an HTTP request: the server accepts it only if `place`, `source` and `question` match an entry. After a reconnect the list is empty and the report is refused.

### From a report to the file

In `lambdaria-quiz`:

1. `chapter` or `review`: find the folder whose `meta.toml` has `master = "<source>"`. `boss`: the folder is `bosses/<source>/`.
2. In `meta.toml`, find `question` under `[[questions]]` (`[[phase2]]` for a boss).
3. In `<lang>.toml`, read `[questions.<question>]` (`[phase2.<question>]` for a boss), adding `.variants.<variant>` when `variant` is not empty.

A language-bound chapter's variants have their own ids, so they need no `variant`.

### When the content changes

- **Reordered:** nothing happens. Folders are found by master id and questions by question id, not by position.
- **Edited:** `quiz_digest` differs from the active one, and the panel says the content changed since the report. The digest covers the whole quiz, so this does not mean this question changed; the Git history of the folder shows that.
- **Removed or renamed:** the report stays and can still be closed. Nothing is deleted or remapped. The team finds the old question in Git history. This relies on the rule that ids are never reused or renumbered ([content format](../content-format.md)), so reviewers of content PRs must keep it.

The digest is enough: no other content version is stored. The database keeps only two versions, so an old version number would lead nowhere.

## Consequences

- **Rule:** no response about a question report may carry an answer. Every stored field is an id, a language or a hash of the whole quiz. The free text is the player's own, shown only to moderators, the owner and, in the export, its author.
- A player who reconnects before reporting loses the chance until they answer that question again.
- Task 23 touches the shared protocol and the WebSocket handler.
- **The slice can be cut** without touching the rest of M9.

## Links

- [M9 plan](../superpowers/plans/m9-moderation-privacy.md), question 10, Tasks 22 to 24.
- Spec section 7.3. [ADR 004](004-assessment-in-private-repo.md), [ADR 028](028-personal-data-export-deletion.md), [ADR 035](035-track-variants-in-the-core.md).
