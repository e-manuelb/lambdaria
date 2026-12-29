# M4.6 · New Interface Implementation Plan

> **Status:** approved by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review. The owner chose the style on the same day ("cosy tech", with Light and Night).

> **For agentic workers:** the Tech Lead delegates tasks to the Dev bots. QA validates code, and the Designer reviews every PR that changes anything visible (spec section 15). Steps use checkbox (`- [ ]`) syntax.

**Goal:** everything drawn over the world gets one look, in a Light and a Night version: HUD, chat, player card, profile, lessons, questions, battle, workshop, backpack, minimap, menus and dialogs. Texts become plain language, with no CI or protocol jargon. What the game does stays the same.

**Out of scope:**
- characters, maps, tiles, world objects, name labels and speech bubbles over heads;
- lesson, boss, track, chat and moderation rules;
- the server, the protocol and the database: no task here touches `crates/server`, `crates/shared` or a migration;
- the friends screens (M5) and the moderation screens (M9), which are built in the new style from the start;
- the insignias' own drawings (`render/insignia.rs`), and the boss's figure (`render/boss.rs`): the battle gets a new stage around it, not a new boss.

**Visual references:** the owner-approved mockup and its brief are in `~/OpenBot/Shared/lambdaria-design/briefs/ui-refresh/` (`estilo4-icones-v2.html`, `LEIA.md`). The mockup shows five screens on a desktop only. Task 1 completes it, and its result is the reference for every other task. The battle has its own approved mockup, `batalha-duelo/` (product decision 5): it replaces the top of the first `d-battle-*` screens, which the Designer redraws (board row 815). The mockups' code is a draft and is not copied.

## Product decisions

Decisions 1 to 4 were made by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review. Decision 5 is the owner's own.

1. **Light and Night follow the world.** Night from 19:00 and Light from 06:00, in the player's own clock, together with the sky. The profile's Appearance tab can fix one of the two. The choice (Automatic, Light, Night) is kept in that browser.
2. **"Responder" confirms the answer in lessons and reviews.** Today the first tap already answers; now the player picks an option and then presses the button, so a slip of the finger is not an answer. Right, wrong and "try again" stay the same. Tapping the line with a bug, and the boss battle, stay as they are.
3. **What the game does not have stays out of M4.6.** The screens show what exists:

   | In the mockup | Today | M4.6 shows |
   |---|---|---|
   | "1.240 XP de estudo" | there is no study XP, only project XP | nothing |
   | "Rever o que errei" | mistakes are not stored | "Revisar", when a review is due |
   | "2 de 5 acertos" | progress is counted in chapters | "2 de 5 capítulos" |
   | a master "depois do Borrow" | masters of an open island have no order | no lock on masters |
   | the other player's track on their card | the client does not receive it | nothing |
   | a ticket "esperando você · os testes falharam" | the server sends only "open", with no reason (`IncidentState::Open`) | "esperando você" and the link to the issue |

4. **Pixelify Sans, Space Grotesk and Share Tech Mono are the only exception to "No third-party game art, names or assets, ever".** They are free and open (SIL Open Font License 1.1), and our own origin serves them. Task 3 writes the exception in the roadmap's rule.
5. **The battle is filmed like a duel** (owner, 2026-12-22). It is a screen of its own: the boss far away, up on the right, on a platform; the player close to the camera, down on the left, from behind; each one's life plate on the opposite side; the questions in the panel below. The group battle (M8) and the duel (M6) use the same camera. The rules of the fight do not change.

## Technical decisions

| # | Decision | Why |
|---|---|---|
| U1 | Colours are CSS custom properties. `data-theme="light"` or `"night"` on `<html>` picks the set. A component never names a colour. | One place to change; the switch needs no redraw in Leptos. ADR in Task 3. |
| U2 | Rust decides the theme from the scene's own rule (`Fade::at(hour).night >= 0.5`), never a second copy of the hours. | Sky and interface cannot disagree. ADR in Task 3. |
| U3 | The choice lives in `localStorage` (`lambdaria.theme.v1`), not in the account. | No server work, no new personal data. A blocked storage means Automatic. |
| U4 | The styles leave `index.html` (7,161 lines, most of them CSS) for one file per area in `crates/client/styles/`. | Two Devs can work on two screens without conflicts. |
| U5 | Fonts are subset, committed as `.woff2` and served from our own origin. Google Fonts is never called. | No request with the player's address goes to a third party. ADR in Task 3. |
| U6 | Icons are rows of characters in Rust, as `ui/pixel.rs` already does, but filled with classes instead of fixed colours. | They follow the theme, stay sharp and need no image files. |
| U7 | Panel frames are painted by layers behind the content. The panel itself is not clipped. | `clip-path` on the panel, as in the mockup, also cuts the focus ring, the glow and the shadow. |
| U8 | The minimap shows about 31 × 24 tiles, at 6 pixels per tile. | See below. |
| U9 | The battle's stage is one drawing module, `render/battle_stage.rs`, that knows no rule and no message: it is given who stands where, and draws. The far side takes a boss or a player; the near side, one to four players. | M4.6, M8 and M6 share the camera, so it is built once. ADR in Task 16A. |

**Why 6 pixels and not 3 (U8).** The brief asks for "about 3 pixels per tile, against about 1 today". The code already draws 2 per tile in the plaza (40 × 40 tiles) and 3 on an island (48 × 36). At 3, a 188 × 142 map would still fit the whole plaza, so there would be no zoom. The mockup used an invented, larger world. Six keeps what the owner asked for: the area around the player, with roofs, windows and doors that can be recognised. The number is settled by Task 1's picture of the real plaza.

## Global constraints

- **English in the repository;** visible text only as Fluent keys in `crates/client/locales/{pt,en}/main.ftl`, in both languages. Teaching comments with the Rust Book chapter.
- **Each screen's PR rewrites its own texts.** Values and rules never change. A key that no code uses any more is removed in the same PR.
- **Shape:** stepped pixel corners (8 px on panels; 6 px on buttons, 2 steps of 3 px), an amber outline (2 px on panels, 1 px on buttons), opaque panels, no `border-radius`.
- **Type:** Pixelify Sans 600 for titles, Space Grotesk for text, Share Tech Mono for labels and code. `font-variant-ligatures: none`, `font-display: swap`. Letters the subset lacks fall back to the system font, so any player name still shows.
- **Icons:** 12 × 12 grid (hammer 16 × 16), 20 px in buttons and 24 px in titles, 8 px from the text and centred on the same line.
- **Shortcuts keep working** (`L`, `B`, `P`, `1`, `2`, Enter) but leave the buttons. They show in the button's tooltip and stay in `aria-keyshortcuts`. The mockup still draws "1" and "2" on the gestures; the brief's rule wins. The number keys of the battle's options stay, because there the number names the option.
- **Accessibility:** text contrast of at least 4.5:1 in both themes (WCAG 2.1, 1.4.3), and 3:1 for the edge of a field, a check box and the focus ring (1.4.11). State never depends on colour alone. Focus is always visible. Names, roles and live regions stay as they are today or get better. `prefers-reduced-motion` is respected.
- **Weight:** the release `.wasm` stays within ADR 037 (1,048,576 B gzip), and each PR states the number and the change. The fonts together stay within 60 KB.
- **Privacy:** no new request to a third party.
- **Legal texts:** a PR that changes `docs/legal/` waits for the owner's own merge. No task here does. Every task keeps the names that the policy and the terms quote; the workshop's names are free once M9 Task 21A is on `main`.
- **Done means** `ci` green and QA approved the PR head. Every task marked **Visual** also needs "Designer approved the PR head" on the same SHA, with these shots next to the reference: desktop 1000×800 and one phone (360×800 or 390×844), each in PT and EN and in Light and Night. The other phone size is checked for overflow only.
- **While the milestone runs, staging mixes old and new screens.** A screen not yet migrated keeps its dark look in both themes, and it must stay readable.

## Conflicts with other work

| File | M4.6 tasks | Also changed by |
|---|---|---|
| `crates/client/index.html` | 2, 3 | the open client work of M4.5 (Task 17, chat focus fix) |
| `crates/client/src/app.rs` | 3, 5, 9, 10, 16B | M4.5, M5, M9 |
| `crates/client/src/ui/account_menu.rs` | 10 | M5 (2, 7, 9, 11), M9 (10, 11, 14, 19) |
| `crates/client/src/ui/player_card.rs` | 7 | M5 (7, 9, 11) |
| `crates/client/src/ui/report.rs`, `styles/report.css` | none: M9 Task 9 draws the whole report dialog in the new style | M9 (9) |
| `crates/client/src/ui/chat.rs` | 6 | the chat focus fix and its placeholder, M9 (10) |
| `locales/*/main.ftl` | 5 to 21 | all |

No task here touches `protocol.rs`, a migration or the server's `main.rs`.

- **Before Task 2**, the open client PRs of M4.5 (the chat focus fix, its placeholder and the workshop panel) are merged. Task 2 moves every style, so an open PR with styles would have to be redone. Task 1 does not wait.
- **From Task 2 to Task 4**, no other PR changes client styles. These three are short and go one after the other.
- **While M4.6 runs, Dev 2 has the server tasks of M9** (3 to 8, 13, 17, 18), which do not meet these files, and Task 9, whose only client screen is the report dialog.

**Suggested order with Dev 2 (M9), who shares the client files:**
1. Dev 2 does the server tasks of M9 while Tasks 2 to 4 run. The client part of M9 Task 15 (`first_login.rs`) waits for the task in the table below. M9 Task 9 (`report.rs`) does not wait for Task 7: it takes the whole report dialog, on the parts of Task 4.
2. After Task 4, the Dev does Tasks 5, 6, 7 and 10 first. They free the client files both share most.
3. Then Dev 2 starts the other client tasks of M9 in the new style, while the Dev goes on. The two meet again only at the question card (Task 14) and the entry and legal pages (Task 20).
4. In `main.ftl` each PR edits only the block of its own screen, and new keys go at the end of that block.

**The server tasks of M5** (1, 4, 5, 6, 8 and 10) do not wait for M4.6. They follow the M5 plan's own order.

**What unblocks the other milestones:**

| Waiting task | Needs from M4.6 |
|---|---|
| M5 Task 2 (appearance editor, also in the first sign-in) | Tasks 4, 10 and 20 |
| M5 Task 3 (friendship reference) and M9 Task 2 (moderation reference) | Task 1 |
| M5 Task 7 (friends panel, card, minimap) | Tasks 5, 7, 8 and 10 |
| M5 Task 9 (invites) | Tasks 5, 7 and 17 |
| M5 Task 11 (direct messages) | Tasks 6 and 7 |
| M9 Task 9 (report with a category, the whole dialog) | Task 4 |
| M9 Task 10 (muted and banned player) | Tasks 6 and 10 |
| M9 Tasks 11, 12 and 14 (moderation panel, appeals) | Tasks 4 and 10 |
| M9 Tasks 15, 19 and 21B (new name, new terms, legal texts) | Task 20 |
| M9 Task 24 (report a question) | Task 14 |
| M8 Tasks 8 and 9 (group battle) | Task 16B |
| M6 Task 9 (duel screen) | Tasks 14 and 16A |

## Tests and documents that name today's texts

Changing a Fluent key or its text can break these. Each is updated in the PR of its screen, and an assertion is rewritten, never deleted.

| Where | What it holds | Task |
|---|---|---|
| `src/app.rs`: `status_texts_in_portuguese`, `minimap_texts_in_both_languages`, `gesture_and_door_texts_in_both_languages`, `place_label_for_each_place` | HUD and minimap texts | 5, 8 |
| `src/ui/{notices,toast,replaced}.rs`: the tests of the texts in both languages | notices | 5 |
| `src/ui/chat.rs`: `wait_text_for_each_access`, `field_texts_fill_their_numbers`, `room_texts_in_both_languages`; `src/chat_log.rs` | the chat's waits and lines | 6 |
| `src/ui/player_card.rs`, `src/ui/build_profile.rs`, `src/build_profile.rs` | card and insignias | 7 |
| `src/ui/account_menu.rs`: `menu_labels_match_the_privacy_policy` | the policy and the terms quote "Baixar meus dados" and "Excluir minha conta" ("Download my data", "Delete my account"): **these labels do not change** | 10 |
| `src/ui/{dialogue,review,backpack}.rs`, `src/ui/ide/judge.rs` | dialogue, question, review and backpack | 12, 14, 15 |
| `src/ui/battle.rs`, `src/arena.rs` | battle and arena door | 5, 16B |
| `src/ui/{entry,legal}.rs` | entry and legal pages | 20 |
| `src/i18n.rs`: the `KEYS` list, `every_new_key_in_pt_and_en`, `room_names`, `lesson_plurals_and_mixed_args` | any key renamed or removed | every task |
| `docs/legal/privacy.{pt,en}.md`, section 3 | tells the player to open the "Project" button and tab in "build mode", until M9 Task 21A | none |
| `docs/manual-tests/*.md` | steps that quote old labels | each task fixes its lines; 22 reads them all |

`locales_have_same_keys` stays green in every PR. It does not see a key that no code uses; Task 21 adds that check.

## Task order

| # | Task | Visual | Depends on |
|---|---|---|---|
| 1 | Final reference (Designer) | yes | — |
| 2 | Styles out of `index.html` | no | M4.5's open client PRs |
| 3 | Colours, fonts, Light and Night | yes | 1, 2 |
| 4 | Shared parts and icons | yes | 3 |
| 5 | HUD, gestures and notices | yes | 4 |
| 6 | Chat | yes | 4 |
| 7 | Player card and small dialogs | yes | 4 |
| 8 | Minimap | yes | 4 |
| 9 | The whole map | yes | 8 |
| 10 | Profile with tabs | yes | 4 |
| 11 | Lessons | yes | 4 |
| 12 | Master dialogue | yes | 4 |
| 13 | Lesson editor | yes | 4 |
| 14 | Questions and exercises | yes | 13 |
| 15 | Backpack and reviews | yes | 14 |
| 16A | The battle stage | yes | the redrawn battle reference (board row 815) |
| 16B | Boss battle | yes | 14, 16A |
| 17 | Dock, world map and crossing | yes | 4 |
| 18 | Workshop: your project | yes | 4 |
| 19 | Workshop: on call and bench | yes | 13, 18 |
| 20 | Entry, first sign-in and legal pages | yes | 4 |
| 21 | Old styles out, and one reading of all texts | yes | 5 to 20 |
| 22 | Staging check | yes | 21 |
| 23 | Workshop names, in the interface | yes | 18, 19, M9 Task 21A |

**In parallel after Task 4:** 5, 6, 7, 8, 10, 11, 12, 13, 17, 18 and 20 are independent. Each has its own style file and its own `ui/` files; `main.ftl` and `app.rs` are the only meeting points. Task 16A meets none of them and can start as soon as its reference is approved, even before Task 4. With one Dev, go in the table's order, which unblocks M5 and M9 first.

---

## Foundation

### Task 1: Final reference (Designer)

**Visual:** approved by the owner, or by the Tech Lead under a delegation in force. Starts at once.

**Files:** `~/OpenBot/Shared/lambdaria-design/briefs/ui-refresh/final/`; the approved version is committed to `docs/superpowers/specs/assets/ui-refresh/` and `docs/images/ui-refresh/` in Task 3.

- [ ] **Colour table** for Light and Night: background, text, muted text, title, outline, line, main button, label, right, wrong, warning, field, code, syntax colours and focus ring. Each pair has its measured contrast.
- [ ] The Light edges that missed 3:1 in the mockup are fixed (a field's edge had 1.54:1, an option's 1.55:1). The draft in `final/CONTRASTE.md` already measures both themes and passes.
- [ ] **Parts, in every state** (rest, hover, pressed, focus, disabled, selected, loading): panel, sheet, button, main button, danger button, icon button, tab, chip, field, check box, switch, progress bar, option, list row, notice, tooltip.
- [ ] **Icons:** the full set, as 12 × 12 grids of characters that Task 4 can copy. At least: book, backpack, diagonal hammer (16 × 16, metal head and wooden handle, never the "T" shape the owner refused), waving hand, notes, muted speaker, block, flag, padlock, bell, hourglass, lightning, magnifier, download arrow, external link, close, back, check, expand, settings, chat, send, map, person.
- [ ] **Every screen of Tasks 5 to 20** on desktop and on a phone. The mockup has no phone view and lacks the battle, the editor, the backpack, the dock, the entry, the legal pages, the dialogs and the notices.
- [ ] **The minimap over the real plaza** at 6 pixels per tile, on desktop and on a phone, by day and by night, and the whole map open.
- [ ] A long name, a long place and the longest PT and EN text at 360 px.
- [ ] **A text table** with each changed Fluent key: today's text and the new one, PT and EN.

**Done when:** the reference is approved.

**Rust Book:** none (design).

### Task 2: Styles out of `index.html`

**Not visual:** QA only. Starts when the open client PRs of M4.5 are merged. **Conflict risk:** `index.html`.

**Files:** create `crates/client/styles/{base,hud,chat,card,profile,lessons,ide,battle,backpack,dock,build,entry,legal}.css`; modify `crates/client/index.html`, `_headers` and the comments in `src/` that point at the styles in `index.html`.

- [ ] Move the rules without changing one. Keep their order across the files, because the order decides ties.
- [ ] Trunk adds the files to the page (`<link data-trunk rel="css" …>`) with a content hash in the name. `_headers` lets browsers keep them for good, as it does for `/lambdaria-client-*`. Check the real names in `dist/` before writing the rule.
- [ ] Check that a new deploy never shows a new page with old styles: the page is always revalidated and names the hashed files.
- [ ] Shots before and after of the plaza, the lessons, the editor, the battle and the project screen, at 1000×800 and 390×844, are identical apart from what moves.

**Done when:** `index.html` has no game styles left, the shots match and staging serves the files with the right headers.

**Rust Book:** none.

### Task 3: Colours, fonts, Light and Night

**Visual.** Starts after Tasks 1 and 2. **Conflict risk:** `index.html`, `app.rs`.

**Files:** create `crates/client/src/theme.rs`, `crates/client/styles/tokens.css`, `crates/client/fonts/` (three `.woff2`, their three licence texts and a short `README.md`), `tools/fonts/subset.sh`, two ADRs; modify `src/{app,scene,main}.rs`, `styles/base.css`, `index.html`, `_headers`, the roadmap's asset rule (product decision 4).

- [ ] `theme.rs`, plain Rust tested on the host: `Choice { Auto, Light, Night }`, `Theme { Light, Night }`, `theme_for(choice, is_night) -> Theme`, and reading and writing the choice through `storage::Store`. An unknown stored value counts as `Auto`.
- [ ] The scene tells the page when `is_night` changes, as it does with `Hud`; the page sets `data-theme` on `<html>`. `?hour=H` in a debug build changes both. Screens without the world (entry, legal pages) follow the same clock.
- [ ] `color-scheme` follows the theme, so that scroll bars and native controls match.
- [ ] `tokens.css` holds the Task 1 colour table and nothing else holds colours. A test reads the file and checks each text and edge pair of the table against its contrast target.
- [ ] Fonts: `subset.sh` takes the official files (pinned version and SHA-256) and writes subsets with Latin and Latin Extended letters, digits and the punctuation the game uses. Google's own Latin subsets of the three add up to about 38 KB, so 60 KB leaves room.
- [ ] **Licence.** All three use the SIL Open Font License 1.1: its text goes with the files. Share Tech Mono reserves the name "Share" (condition 3 of the licence): a modified file may not use it, and a subset is a modified file. The script therefore renames that font inside the file to "Lambdaria Mono". The Tech Lead confirms this reading before the merge.
- [ ] Only the page's base (background, font, focus ring) uses the new look yet. Screens not migrated keep theirs.

**Tests (host):** `auto_follows_the_sky`, `fixed_choice_ignores_the_sky`, `bad_stored_value_is_auto`, `blocked_storage_is_auto`, `token_pairs_meet_contrast`.

**Done when:** the tests pass; with `?hour=18` and `?hour=20` the base changes with the sky; the network panel shows no third-party request; font sizes and `.wasm` size are in the PR.

**Rust Book:** ch. 6 (enums and `match`), ch. 9 (falling back on a `Result`), ch. 10 (traits: the `Store` seam).

### Task 4: Shared parts and icons

**Visual.** Starts after Task 3.

**Files:** create `crates/client/src/ui/icon.rs`, `crates/client/src/ui/parts.rs`, `crates/client/styles/parts.css`; modify `src/ui/{mod,pixel}.rs`, `src/debug.rs`.

- [x] `icon.rs`: `enum Icon` with the Task 1 set, each a grid of characters, drawn by `pixel::pix`. Characters map to classes (line, fill, metal, wood), so the theme colours them; a danger button paints the same classes in its own colours. `pix` gains a class-based palette and keeps the fixed one for pictures that need it.
- [x] `parts.rs`: Leptos components for panel, sheet, title bar with close, button, icon button, tabs, chip, field, switch, progress bar and option. The battle, the editor and the questions write HTML as text: they use the same classes and an `icon::svg(...)` function.
- [x] The frame of U7, with the focus ring whole on every part.
- [x] Tabs follow the usual keyboard pattern: arrows move, Home and End jump, and only the open tab is in the Tab order.
- [x] A debug page (`?uiSheet`, debug builds only, like `?artSheet`) with every part, state and icon.
- [x] Every touch target is at least 44 × 44 px on a phone.

**Tests (host):** `every_icon_grid_is_square`, `icon_uses_only_known_characters`, `decorative_icon_is_hidden_from_readers`, `tab_keys_move_and_wrap`.

**Done when:** the tests pass and the sheet matches the reference in both themes.

**Rust Book:** ch. 6 (enums), ch. 10 (generics), ch. 17 (which type owns the state).

---

## Over the world

### Task 5: HUD, gestures and notices

**Visual.** Starts after Task 4. **Conflict risk:** `app.rs`.

**Files:** modify `src/{app,hud,world,scene}.rs`, `src/ui/{notices,toast,replaced}.rs`, `styles/hud.css`, both `main.ftl`.

- [x] Top left: the place's name and how many people are there ("Praça Lambda · 12 por aqui"), in place of "Conectado (protocolo 2)". The name is the one the minimap uses (`place_label`).
- [x] The count is the players in your room, you included, without those already fading out. It comes from what the client has; the server sends nothing new. Alone, it says so in words ("só você por aqui").
- [x] Connecting, disconnected and "reload the page" take the count's place. Only these are announced to screen readers: someone coming or going must not be read aloud each time.
- [x] Lessons, Backpack and Project with icon and text (the Project button takes the workshop's hammer; its new name comes in Task 23); the reviews badge stays. Wave and Dance keep their pressed state and the wave's draining bar.
- [x] On a phone the HUD, the minimap and the gestures never overlap, in PT and EN, with a long island name.
- [x] Notices, the door notice, the boat hint, the arena door's plate and the "you are playing in another window" notice use the shared parts.

**Tests (host):** `count_includes_you`, `count_skips_players_fading_out`, `offline_text_replaces_the_count`, `alone_has_its_own_text`.

**Done when:** the tests pass, and with two browsers the count changes on arrival, exit and a door trip.

**Rust Book:** ch. 8 (maps), ch. 13 (iterators: `filter` and `count`).

### Task 6: Chat

**Visual.** Starts after Task 4, and after the chat focus fix and its placeholder. **Conflict risk:** `chat.rs`.

**Files:** modify `src/ui/{chat,message_menu}.rs`, `src/chat_log.rs`, `styles/chat.css`, both `main.ftl`.

- [x] Panel, sheet and collapsed button in the new style. The field starts with a teal `λ`, which is decoration: it is not part of the text or of its label.
- [x] The three waits in plain words: "Você poderá escrever aqui amanhã, depois do 1º capítulo." The day and hour come from the server's `opens_at` in the player's clock: "hoje às 18:40" or "amanhã às 9:15". The hour is always there, so "amanhã" never promises too much.
- [x] A new account that still misses its first chapter gets a "Estudar" button, which opens the lessons.
- [x] Focus, Enter and Esc behave exactly as before this task, and the keyboard on a phone still leaves the field visible.

**Tests (host):** `wait_says_today_or_tomorrow_with_the_hour`, `wait_over_midnight`, `study_button_only_when_a_chapter_is_missing`.

**Done when:** the tests pass, and the chat part of `m2-accounts-chat.md` passes with an account, a new account and a guest.

**Rust Book:** ch. 6 (`match` on the wait), ch. 11 (tests).

### Task 7: Player card and small dialogs

**Visual.** Starts after Task 4. **Conflict risk:** `player_card.rs`.

**Files:** modify `src/ui/{player_card,build_profile}.rs`, `styles/card.css`, both `main.ftl`.

- [x] Portrait, name, where they are, insignias, project XP and the repository link when its owner shows it.
- [x] The main button "Acenar para Enzo" sends the ordinary wave, which everyone in the room sees, and closes the card. It obeys the same pause as the HUD's button (`GestureGate`) and is disabled when that one is.
- [x] Mute, Block and Report in three equal columns, icon over text. The accessible name keeps the player's name ("Silenciar Enzo").
- [x] The blocked player's card and the guest's card keep today's actions (`card_model` does not change).
- [x] The report dialog is not part of this task: M9 Task 9 draws it, in `styles/report.css`. The old styles it leaves in `card.css` without a user go away here.

**Tests (host):** today's `card_model` tests pass unchanged, plus `card_wave_obeys_the_gate`.

**Done when:** the tests pass; muting, blocking and undoing work, and Report opens its dialog, from the card and from the chat line's menu.

**Rust Book:** ch. 13 (closures), ch. 15 (`Rc`, where the gate is shared).

### Task 8: Minimap

**Visual.** Starts after Task 4.

**Files:** modify `src/render/topdown/{minimap,palette}.rs`, `src/scene.rs`, `src/app.rs` (the `Minimap` view), `styles/hud.css`, both `main.ftl`.

- [x] A view of about 31 × 24 tiles around the player (6 pixels per tile), in whole pixels. At the map's edge the view stops, and a small room is centred.
- [x] Drawn as a map: striped roofs, windows, doors, the plaza's chequered floor, fountain, benches, flowers, beach, waves, pier and boat. All of it comes from the map's tiles and objects, so every island works with no drawing of its own.
- [x] The still part is drawn once per map, time of day and biome, as today. Each frame copies only the visible piece and draws the dots.
- [x] You: an amber dot with a white edge. Others: teal. Masters, doors, bosses and the boat keep their marks, still told apart by shape as well as by colour.
- [x] At night the map darkens and the windows light up, following the same `is_night`.
- [x] Below the map: the place's name, a button to enlarge (it opens Task 9's view and came with it) and one to hide the map. Two actions need two real buttons; today the whole panel is one.
- [x] Measure the time per frame before and after on the plaza and on an island. It does not grow by more than 0.5 ms on the Dev's machine, and both numbers go in the PR.

**Tests (host):** `view_follows_the_player`, `view_stops_at_the_edges`, `small_room_is_centred`, `whole_pixels_everywhere`, `every_map_draws`, and today's marker tests.

**Done when:** the tests pass, and the minimap was seen in the plaza, the study room, the JVM island, a generic island of two other tracks and both arenas.

**Rust Book:** ch. 3 (integer arithmetic), ch. 10 (the `Paint` trait), ch. 13 (iterators).

### Task 9: The whole map

**Visual.** Starts after Task 8. **Conflict risk:** `app.rs`.

**Files:** create `src/ui/place_map.rs`; modify `src/{app,scene}.rs`, `src/render/topdown/{cache,minimap}.rs`, `src/ui/minimap.rs`, `styles/minimap.css`, both `main.ftl`.

- [x] "Ampliar" opens the place you are in, whole, at the largest whole number of pixels per tile that fits, with the same drawing as Task 8 and a short legend.
- [x] It is a dialog: Esc and the close button leave it, focus goes back to where it was, and the world's keys do nothing while it is open.
- [x] It only shows. A tap on it does not walk. The dots move while it is open.
- [x] It is not the world map of the archipelagos, which stays at the dock (Task 17).

**Tests (host):** `whole_map_fits_each_screen`, `legend_names_every_mark`.

**Done when:** the tests pass, and it opens and closes by keyboard and by touch in the plaza and on an island.

**Rust Book:** ch. 7 (modules: one drawing, two views).

### Task 10: Profile with tabs

**Visual.** Starts after Task 4. **Conflict risk:** `account_menu.rs`, `app.rs`.

**Files:** create `src/ui/profile/{mod,you,appearance,security,data}.rs`; modify `src/ui/{account_menu,build_profile,mod}.rs`, `src/{app,theme}.rs`, `styles/profile.css`, both `main.ftl`.

- [ ] **Você:** avatar, name, "entrou com GitHub", track and how many islands are done, project XP, insignias, the repository, and who you muted, with "Voltar a ouvir".
- [ ] **Aparência:** Automatic, Light and Night. The change is seen at once and survives a reload. M5 Task 2 adds the character editor here.
- [ ] **Segurança:** who you blocked, with "Desbloquear", and signing out.
- [ ] **Seus dados:** download, privacy policy, terms and deleting the account, with today's confirmation.
- [ ] The policy and the terms send the player to the "account menu". The round button keeps its accessible name ("Abrir sua conta") and still leads to both actions, so the path they describe stays true.
- [ ] No action is lost and no request changes: same routes, same confirmations, same errors.
- [ ] `account_menu.rs` keeps the round button and the opening. Its rules move with their tests, so that M5 and M9 add a tab file instead of editing one long file.
- [ ] Guests still have no account menu; their interface follows the sky.

**Tests (host):** today's account menu tests move and pass, plus `muted_and_blocked_go_to_their_tabs`, `theme_choice_applies_and_is_saved`.

**Done when:** the tests pass, and the account part of `m2-accounts-chat.md` passes, including download and deletion on a test account.

**Rust Book:** ch. 7 (splitting a module), ch. 6 (one tab per variant).

---

## Studying

### Task 11: Lessons

**Visual.** Starts after Task 4.

**Files:** modify `src/ui/catalog.rs`, `styles/lessons.css`, both `main.ftl`.

- [x] The islands' trail on the left (done, current, open, locked), and the masters and the boss of the chosen island on the right. On a phone, the trail comes first and the island opens below it or as a second step, as the reference draws.
- [x] The first open island that is not finished is chosen on opening. The player can choose any other; a locked one says what opens it.
- [x] Each master with progress in chapters, "Continuar lição" or "Começar", and "Revisar" when its review is due.
- [x] Tabs for the core, your track and the others. The guest's note and the way to sign in stay.
- [x] States come from `shared::progress`, as today. Nothing new is locked or opened.

**Tests (host):** today's state tests pass unchanged, plus `opens_on_the_first_unfinished_island`, `opens_on_the_last_when_all_are_done`.

**Done when:** the tests pass, checked on the core, on Java and on two other tracks, with a new account and a guest.

**Rust Book:** ch. 13 (`find` on an iterator), ch. 4 (borrowing the outline).

### Task 12: Master dialogue

**Visual.** Starts after Task 4.

**Files:** modify `src/ui/{dialogue,npc}.rs`, `styles/lessons.css`, both `main.ftl`.

- [x] Portrait, name, speech in quotes, the chapter list with its states, the extra chapter, the techniques gained, further reading and "Abrir no Atlas".
- [ ] The boatman's and the other characters' dialogues use the same panel.
- [x] The steps and their order do not change.

**Done when:** today's tests pass; a first visit, a return, a finished master and a due review were seen on two tracks.

**Rust Book:** ch. 6 (`match` on the step).

### Task 13: Lesson editor

**Visual.** Starts after Task 4.

**Files:** modify `src/ui/ide/{mod,panels}.rs`, `src/{css,theme}.rs`, `styles/ide.css`; for the digits of titles, `tools/fonts/subset.py` and `styles/{fonts,tokens}.css`.

- [x] Frame, file list, editor, notes, terminal and the phone's drawers in the new style. The editor's own variables (`--ide-*`) take their values from `tokens.css`.
- [x] **Light has its own syntax colours**, each at least 4.5:1 on the code's background, also on a highlighted line. `ui/ide/highlight.rs` keeps its classes; only the styles change.
- [x] Diagrams and panels of the lessons (`bc-*`, tables; no lesson has a diff today) are readable in Light.
- [x] Layout, scrolling, typing effect and keyboard stay as they are.

**Tests (host):** Task 3's contrast test covers the syntax colours on both backgrounds.

**Done when:** one chapter in each language the game highlights was seen in both themes, and today's tests pass.

**Rust Book:** none new.

### Task 14: Questions and exercises

**Visual.** Starts after Task 13.

**Files:** modify `src/ui/ide/{judge,mod}.rs`, `src/ui/review.rs` where it shares the question card, `styles/ide.css`, both `main.ftl`.

- [x] The question card: portrait and master, "pergunta 3 de 5", code, options A to D and "Errar não tira vida: o mestre explica o porquê." That line shows in lessons and reviews only: in the battle a mistake does cost health.
- [x] Choosing marks the option, and "Responder" sends it. The choice can change until then. The message to the server is today's, sent once. By keyboard, the options behave as a group of radio buttons.
- [x] Right and wrong with icon and words, never colour alone. The explanation is announced to screen readers, as today.
- [x] Traps (tap the line) and incidents keep their way of answering.
- [x] The page never holds the right answer before the server's verdict, as today.

**Tests (host):** `choosing_sends_nothing`, `answer_sends_once`, `choice_can_change_before_answering`, `lost_connection_clears_the_choice`, and today's judge tests.

**Done when:** the tests pass, and a whole chapter was finished with a mistake on the way, by mouse, by keyboard and by touch.

**Rust Book:** ch. 6 (`Option` for the choice), ch. 11 (tests).

### Task 15: Backpack and reviews

**Visual.** Starts after Task 14.

**Files:** modify `src/ui/{backpack,review,pixel}.rs`, `styles/backpack.css`, both `main.ftl`.

- [x] Techniques by island, the reviews tab, the empty backpack, the review itself and its two endings with the ladder.
- [x] The technique tokens keep each island's colours and stay visible on the light background.

**Done when:** today's tests pass; empty, few and many techniques, a late review and both endings were seen.

**Rust Book:** none new.

### Task 16A: The battle stage

**Visual.** Starts when the redrawn `d-battle-*` screens (board row 815) are approved. It adds no style and no text, so it waits for no other task of this plan.

**Files:** create `src/render/battle_stage.rs` (split into a folder if it grows) and the ADR of U9; modify `src/render/mod.rs`, `src/render/topdown/{mod,floors}.rs` (one function that draws a strip of the arena's wall with its banners, taken out of `draw_stone_walls` and `island::wall_banner`), `src/ui/battle.rs` (the debug sheet only), `docs/adr/README.md`.

- [ ] **One function draws the whole stage** from plain data, with no DOM, no Fluent key and no message from the server:
  - the far side, up on the right: a boss (`boss::standing`, transparent around the figure) **or** another player seen from the front;
  - the near side, down on the left: **one to four** players from behind, larger because they are closer;
  - day or night, the size, the moment of the animation, and who the blow is aimed at.
- [ ] **The room:** the arena's own wall and banners at the back, and a brick floor in perspective down to the front, drawn by code and kept in an offscreen canvas per size and per day or night. Stepped oval platforms and shadows, with no blur.
- [ ] **The player from behind** is today's sprite: `Heading::BackRight` with `Pose::Stand`, from the person's own `Look`. It already exists for every hair, cap, beard and shirt, so nothing here waits for the appearance editor (M5 Tasks 1 and 2). When the editor arrives, the stage shows the new look with no change.
- [ ] **Moments, in steps, never eased:** the boss's `Attack` with a blow of square pixels that grows along the diagonal to its target; a right answer (`Hit`: white flash and step back); a wrong one (the target shakes; no new sprite); `Defeated` and `Victorious` for the endings. Each is a pure function of the time since it began.
- [ ] **Reduced motion:** no blow in flight, no shake, no loop: only the final state.
- [ ] **Sharp pixels:** every figure is drawn at a whole number of device pixels per art pixel, nearest to the reference's size (its 2.5 and 2.4 are not whole on every screen). The Designer approves the sizes that result.
- [ ] The module also returns where each name tag, the balloon and the "-1" go, so the screens never repeat the layout's numbers.
- [ ] A debug sheet, like today's `BossSheet`, with: alone, two, three and four players, a player on the far side, every moment, day and night, computer and phone. It is not in the release build.
- [ ] No image file: the mockup's `arena-*.png` and `sheet.png` are not copied.

**Tests (host):** `one_to_four_players_fit_the_near_platform`, `far_side_takes_a_boss_or_a_player`, `the_blow_ends_at_its_target`, `reduced_motion_shows_only_final_states`, `plates_and_tags_never_cover_a_figure` at 1000×800, 390×844 and 360×800, `figures_use_whole_pixels`. The arena room's own tests in `floors.rs` and `island.rs` pass unchanged.

**Done when:** the tests pass, the Designer approved the sheet next to the reference, and the PR states the `.wasm` and its change (877,010 B gzip on `main` on 2026-12-22, ceiling 1,048,576 B; a jump over 30 KB is explained).

**Rust Book:** ch. 6 (an enum for who stands on the far side), ch. 11 (tests), ch. 13 (iterators over the players).

### Task 16B: Boss battle

**Visual.** Starts after Tasks 14 and 16A.

**Files:** modify `src/ui/battle.rs`, `src/render/boss.rs` (what is left without use), `src/app.rs` and `src/scene.rs` (the player's own look and name go to the battle), `styles/battle.css`, both `main.ftl`.

- [x] **A screen of its own,** no longer a panel over the plaza: the stage on top (about 54 % of the height on a computer, 39 % on a phone) and the question panel below, in the new style. On a short window the stage shrinks before the question does; the panel scrolls by itself, and the page never does.
- [x] **Life plates on the side opposite to each one:** the boss's at the top left (name, a bar in segments, "Chefe da Ilha N · trilha"); the player's at the bottom right (name, green bar, coffees). The numbers are the server's.
- [x] **Each turn opens with the attack:** the blow, and the attack's name in a balloon beside the boss. On a phone there is no balloon: the line goes to the panel. The answers work from the first moment and never wait for the animation.
- [x] **Right:** the boss is hit and "-1" rises. **Wrong:** the player shakes and the plate loses health. Both are also said in words in the panel and announced, never by movement or colour alone.
- [x] Attack cards, techniques, phase 2 questions, coffees, both endings and the locked screen, in the new style, as the redrawn reference has them.
- [x] The stage's day or night is the world's, as today. The plates and the panel follow the theme.
- [x] Notices such as a lost connection still show over the battle, and closing it gives the focus back to where it was.
- [x] A tap answers at once, as today, and the number keys, `C`, Enter and Esc keep working.
- [x] Decide with the Designer the notes of board row 630 (locked screen, ticket header, code options below the fold), since the screen is being redrawn.
- [x] The boss's old square stage goes away where nothing uses it any more. The portrait of the catalog and the figure on the arena's dais do not change.

**Done when:** today's tests pass (an assertion about the old layout is rewritten, never deleted); a victory and a defeat were played on **Java and on two other tracks**, on a computer and on a phone, one of them with reduced motion; two accounts with different looks each saw their own character from behind; QA and the Designer approved the same SHA.

**Rust Book:** ch. 5 (structs for what the stage is given).

### Task 17: Dock, world map and crossing

**Visual.** Starts after Task 4.

**Files:** modify `src/ui/{dock,crossing}.rs`, `src/ui/dock/map.rs`, `src/render/worldmap.rs` (frame, labels and banners only), `styles/dock.css`, both `main.ftl`.

- [x] Destination panel, track tabs, quick return, the world map with its legend, the crossing band and the arrival band.
- [x] The OpenStreetMap credit stays wherever the map shows (the licence asks for it).
- [x] The map's own colours stay. Labels and banners are readable in both themes.

**Done when:** today's tests pass; a trip out and back, a track switch, a locked island and a guest's refusal were seen.

**Rust Book:** none new.

---

## The workshop, and the doors to the game

### Task 18: Workshop: your project

**Visual.** Starts after Task 4.

**Files:** modify `src/ui/build.rs`, `src/build.rs`, `styles/build.css`, both `main.ftl`, `docs/manual-tests/m4-5-build-mode.md`.

- [x] The screen in the new style, with its three tabs. The bench tab, today "Oficina", becomes **Bancada** (EN: Bench), and the texts that send the player there follow.
- [x] **The names today's privacy policy quotes stay as they are here:** "Modo construção", the "Projeto" button and tab, and "Desvincular" (EN: "Build mode", "Project", "Unlink"). The mockup's "Oficina" and "Seu projeto" come in Task 23.
- [x] The texts lose the jargon: "Verificar meu CI" becomes "Conferir meus testes", and "Falhou" says that the tests failed. The name of GitHub's own button ("Use this template") and commands stay as the player will see them there.
- [x] Every refusal, the busy and the "too soon" answers keep their meaning and their time.

**Done when:** today's tests pass; no project, each refusal, a linked project and a complete portfolio were seen.

**Rust Book:** none new.

### Task 19: Workshop: on call and bench

**Visual.** Starts after Tasks 13 and 18, and after M4.5 Tasks 17 and 20 with their follow-ups.

**Files:** modify `src/ui/{incidents,workshop}.rs`, `src/incidents.rs`, `styles/build.css`, both `main.ftl`.

- [x] Incidents become **chamados**: "Quero um chamado", "novo", "esperando você", "resolvido". EN: "ticket", "Give me a ticket".
- [x] An open ticket says "esperando você" and offers "Ver a issue #15". The mockup's "os testes falharam" and "Ver o que falhou" are left out: `IncidentState::Open` covers both an issue not solved yet and a test run that has not passed, and the client cannot tell them apart (product decision 3).
- [x] The label `lambdaria-incident:<id>` and the "Fixes #n" rule do not change: GitHub and the server read them (ADR 044).
- [x] The bench (Python exercises) uses Task 13's editor: download prompt with the size, run, pass, fail, error and time limit.

**Tests (host):** `open_ticket_never_claims_a_failure`, and today's state tests with the new keys.

**Done when:** the tests pass, and every state of a ticket and of an exercise was seen.

**Rust Book:** ch. 6 (`match` from state to text).

### Task 20: Entry, first sign-in and legal pages

**Visual.** Starts after Task 4.

**Files:** modify `src/ui/{entry,first_login,legal}.rs`, `src/ui/mod.rs` (logo, language choice, banner), `styles/{entry,legal}.css`, both `main.ftl`.

- [x] The entry card, the 16+ box, the login errors, the first sign-in and the policy and terms pages.
- [x] The words about age, consent, privacy and terms do not change. Only their look does.
- [x] Long legal text is comfortable at 360 px in both themes.

**Done when:** today's tests pass; the entry, each login error, a first sign-in and both legal pages were seen in PT and EN.

**Rust Book:** none new.

---

## Closing

### Task 21: Old styles out, and one reading of all texts

**Visual.** Starts after Tasks 5 to 20.

**Files:** `crates/client/styles/*`, `src/ui/*`, both `main.ftl`.

- [x] Remove the rules, icons and Fluent keys that nothing uses. No key was left over.
- [x] A test fails when a colour appears in a style file other than `tokens.css`, when `border-radius` appears, or when a Fluent key is used by no code. Exceptions are listed in the test with their reason.
- [ ] The Designer reads every PT and EN text once, in order: same words for the same thing, no jargon, no gender for other players.
- [x] Record the `.wasm`, style and font sizes against the start of M4.6.

Sizes, in bytes. The start is `e545c8e8`, the commit before M4.6; its `.wasm` is the number CI printed for `88997846` (run 51011126661), the nearest commit of `main` with the same client. "Now" is a release build of this task's branch on a Mac: CI prints its own number, and the two can differ a little.

| What | Start of M4.6 | Now | Ceiling (ADR 037) |
|---|---|---|---|
| Game `.wasm`, gzip -9 | 878,362 | 1,030,296 | 1,048,576 |
| Moderation panel `.wasm`, on demand, gzip -9 | none yet | 271,777 | 307,200 |
| Project panel `.wasm`, on demand, gzip -9 | in the game | 268,783 | 307,200 |
| Python worker, on demand, raw | 6,658 | 6,658 | none |
| Styles, raw | 188,419, inside `index.html` | 185,099, in 23 files | none |
| Styles, gzip of all together | 30,522 | 41,061 | none |
| Fonts (WOFF2) | none | 54,520, in 3 files | 60 KB |

This task alone took the styles from 190,243 to 185,099 bytes (gzip 42,437 to 41,061).

**Done when:** the test passes with a short exception list, and the Designer approved the texts.

**Rust Book:** ch. 11 (tests that read the project's own files).

### Task 22: Staging check

**Visual:** the Designer walks every screen. Starts after Task 21.

**Files:** create `docs/manual-tests/ui-refresh.md`; modify the README's screenshots, `CHANGELOG.md` and the roadmap row.

Checklist, on staging, on desktop, on a real iPhone or Android phone and at 360 px:
- [ ] Light by day and Night after 19:00, with the sky; the change while a panel is open keeps the panel and what was typed.
- [ ] A fixed theme survives a reload, a door, a trip and a new sign-in in the same browser.
- [ ] A new account: entry, first sign-in, plaza, chat wait, first lesson with a mistake, first master, boss, island opened.
- [ ] A guest: entry, reading the chat, one lesson, backpack, the way to sign in.
- [ ] Two accounts: count, wave from the card, mute, block, report, undo.
- [ ] The workshop: link, check, ticket, bench exercise, unlink.
- [ ] The dock: a trip and a track switch, on Java and two other tracks. The minimap and the whole map in each place.
- [ ] Keyboard only: every panel opens, closes and gives the focus back; the ring is always visible.
- [ ] A screen reader (VoiceOver): HUD, chat, card, a question and its result.
- [ ] Zoom at 200 %, reduced motion, and a slow connection where the fonts arrive late.
- [ ] The network panel shows no request to a third party.
- [ ] Part of each earlier checklist (M2, M3, M4, M4.5) that crosses a changed screen.

**Done when:** the list passes on a recorded SHA, QA and the Designer approve, and what is left is on the board.

**Rust Book:** none.

### Task 23: Workshop names, in the interface

**Visual** (texts only). Starts after Tasks 18 and 19 and after M9 Task 21A, whose short policy no longer quotes these buttons. It does not touch `docs/legal/` and does not wait for the owner. No other task depends on it, and Task 22 passes with either set of names.

**Files:** modify both `main.ftl`, `src/ui/build.rs` (tests), `docs/manual-tests/*.md` where a step quotes an old name.

- [ ] The button and the screen become **Oficina** and the "Projeto" tab becomes **Seu projeto** (EN: Workshop, Your project). "Desvincular" stays.
- [ ] Check that no legal text quotes an old name.

**Tests (host):** `workshop_names_in_both_languages` (new) reads the button and the tab from the Fluent files. `menu_labels_match_the_privacy_policy` passes unchanged: the policy still quotes "Download my data" and "Delete my account".

**Done when:** the tests pass and the Designer approved the texts.

**Rust Book:** ch. 11 (tests).

---

## Review focus

1. **Nothing changed but the look and the words.** The rule tests pass unmodified: card actions, lesson states, locks, refusals.
2. **Light is a real theme,** not an inverted dark one: code, diagrams, focus and disabled states are readable.
3. **No jargon and no false promise** in the texts: "amanhã" with its hour, "os testes falharam" only for a stage check that failed, never for a ticket.
4. **Accessibility did not go back:** names, live regions, keyboard, 44 px targets.
5. **Weight and privacy:** `.wasm` within the ceiling, fonts within 60 KB, no third-party request.
6. **Small PRs.** A task that passes about 800 changed lines, not counting moved ones, is split and the Tech Lead is told.
