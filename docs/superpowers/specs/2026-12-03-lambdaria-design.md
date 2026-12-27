# Lambdaria: design

Date: 2026-12-03 · Status: approved by the owner on 2026-12-03

Tags used in this document:
- **[owner]**: decided by the project owner.
- **[proposal]**: decided by the spec author; the owner may correct it.
- **[builder]**: left to whoever implements it.

## 1. What it is and why

Lambdaria is an open-source browser RPG for learning programming. It is the Atlas RPG, a single-player study game, rebuilt in Rust and taken online: many players in the same world, with chat, friendships, quiz duels and group battles.

The owner has three reasons [owner]:
1. **Learn Rust through a real project.** The owner does not write the code; they read it as they progress through the Rust Book. So the code is study material (section 15).
2. **Build something relevant in open source:** a public project that is useful to others and attracts outside contributors.
3. **Grow the Atlas audience.** Today the Atlas is a single-player game, in Portuguese and focused on Java. Lambdaria makes it a social game covering many languages.

Study is at the center [owner]: people come to learn, and the social side supports that. The feel of the world follows the genre of social avatar games (people walking around, speech bubbles, friends meeting up) without copying any specific game.

## 2. Audience and success

- **Audience:** people learning programming, in Brazil and worldwide, aged 16 or older.
- **Success [proposal]:** outsiders arriving from GitHub and playing, and the owner learning Rust from the code. This calls for:
  - a playable demo without login;
  - a strong README in English;
  - a link that opens and plays within seconds;
  - login to play with friends.

## 3. Goals, non-goals and anti-goals

**Version 1 goals (public launch):**
- **World and presence:** an online world with many players, click-to-move, chat and presence.
- **Tracks:** ten language tracks plus a shared core, all **complete in Portuguese and English at launch** [owner] (Ruby added by the owner on 2026-12-13; Swift moved to after v1 on 2026-12-14).
- **Social play:** quiz duels (PvP), studying together, group battles, friendships.
- **Safety and law:** enough moderation and safety for an open chat with strangers; GDPR and LGPD compliance.
- **Cost:** US$ 5–10 per month, plus the `lambdaria.dev` domain [owner].
- **Build mode:** real practice on real code, never run on Lambdaria machines; see [2026-12-13-build-mode-design.md](2026-12-13-build-mode-design.md).

**Version 1 non-goals:**
- **Platforms:** a desktop app (comes later via Tauri; section 14) and a native mobile app. Phones use the browser.
- **Languages:** Spanish. It comes later, and the architecture must allow it (section 10).
- **Social extras:** personal rooms, decoration, outfits and items. The social side serves study [owner].
- **Communication:** voice chat and automatic chat translation.
- **Other:** monetization of any kind, and user-generated content.

**Anti-goals.** The game fails if, even while working, it:
- **Is unfair:** asks a question, trap or duel item about something not taught before (the Atlas rule).
- **Can be cheated:** lets a duel be won by reading the page's code or forging messages.
- **Breaks down socially:** has a plaza so crowded it is unreadable, or a lawless chat.
- **Changes the look:** switches to another visual style or uses ready-made art packs.
- **Is hard to study:** has code too "clever" for someone learning Rust.
- **Uses language trademarks:** shows official language logos or mascots on the map.
- **Overspends:** hosting goes above US$ 10/month without the owner's decision.

## 4. Constraints

- **Stack:** Rust on client and server [owner].
- **Budget:** US$ 5–10/month of hosting. The domain `lambdaria.dev` is on Cloudflare, under the owner's name [owner].
- **Law:** GDPR (European Union) and LGPD (Brazil). Minimum age 16.
- **Repository:** `github.com/e-manuelb/lambdaria`. Code, comments, docs, README, commits and PRs are all **in English** [owner].
- **Workflow:**
  - four bots take part: Tech Lead, Dev, QA and Designer;
  - nothing reaches `main` unless the owner approves and merges it.
- **Source content:** the Atlas RPG's 128 masters, with about 1,200 questions, traps and bosses, from the Atlas RPG source repository (lesson files `staging/<region>/capitulos/*.js`, engine in `atlas/assets/rpg/`).

## 5. Approaches considered

**Frontend**
- **A · Leptos + canvas in Rust (chosen [owner]).**
  - Leptos renders the HTML UI: lessons, chat, menus and profile.
  - The map, characters and battles are drawn in Rust on a `<canvas>`.
  - The approach is good for long text (selectable, works with browser translation), has a medium download size, and shares types with the server.
- **B · Bevy:** weak for long text, heavy on mobile, and far from the backend style. Rejected.
- **C · TypeScript, with Rust only on the server:** everything written twice, and Rust in only half the project. Rejected.
- Dioxus and Yew were also rejected. They are similar to Leptos but have less material and adoption.

**Repository**
- **Monorepo with a Cargo workspace (chosen [owner]):** the crates are `shared`, `server` and `client`.
  - A protocol change is a single PR.
  - The compiler guarantees both sides match.
- Two repositories were rejected: `shared` would need separate versioning, for a single maintainer.

**Language tracks**
- **1 · One archipelago per language, with no core:** would repeat HTTP, data, Git and the like in every track.
- **2 · The same islands, with code swapped per language:** many topics have no counterpart (garbage collection vs ownership).
- **3 · Shared core plus one archipelago per language (chosen [owner]).** On the map, each track appears as its own archipelago [owner].

**Platform**
- **Web first (chosen [owner]).** The invite is a link, updates are instant, and it costs nothing extra.
- Desktop comes later, with Tauri reusing the client.

## 6. The world

### 6.1 World map
Reference: `assets/mapa-mundi.html`, `assets/mapa-mundi.png`.
- **Layout:**
  - at the center are the **shared core** and the **lobby plaza**;
  - around them is **one archipelago per track**, linked to the core by boat routes.
- **Boat travel:** the player boards at the dock and watches the boat cross in a few seconds. The trip hides the loading of the next island.
- **Quick return:** players can sail from any dock straight to any island they may enter. "Visited" is only a flag in the browser, for the dock panel; the server ignores it (M4 plan, choice 7).
- **Track identity:** each archipelago has its own biome and buildings, with **no official logos or mascots**:
  - Java: coffee fields and clay roofs.
  - Rust: forges.
  - Go: windmills and white beaches.
  - Ruby: red sandstone and hot springs.
  - C#: crystals.
  - C/C++: stone towers.
  - Python: palm trees.
  - JS/TS: yellow sand and a lighthouse.
  - Kotlin: lilac fields, right next to Java.
  - PHP: a dark-green village.
  - Swift (after v1, no island at launch): cliffs.
- **Minimap:** in the corner, showing the player, the masters and friends on the island.

### 6.2 Lobby plaza
- **Where it is:** in the core. Players spawn here.
- **What it has:**
  - the dock;
  - the **Duel Arena**: a button inside joins the queue (entering alone does not) [owner, 2026-12-22], and players can watch ongoing duels there;
  - a notice board with the weekly ranking and news;
  - benches and corners to chat;
  - doors to study rooms.
- **One plaza per language,** capped at 50 people each [proposal].
  - When it is full, "Plaza 2" opens, like MMO channels.
  - Anyone can visit another language's plaza.

### 6.3 Islands
- **What an island is:** a scene with masters (NPCs who give lessons), signs, ports and, on some, a boss room.
- **Where scenes come from:** the Atlas text maps (`RPG.regiao({ mapa, legenda, paleta, npcs })`), converted to the new format.
- **New islands:** the new tracks' islands use the same format.
- **Open map plus interiors** [owner, 2026-12-04]: each island and the lobby plaza is one open map, larger than the screen, with the camera following the player.
  Buildings have doors; walking into a marked door loads the building's interior, a small room map (study rooms, the boss arena, shops).
  Leaving through the interior's door returns the player to the tile in front of the outside door.

### 6.4 Movement [owner]
- **Click or tap:** moves the character there, pathfinding around obstacles. This is the primary input.
- **Keyboard:** arrows and WASD still work on desktop.
- **Eight directions** [owner, 2026-12-03]: unchanged on the grid. On screen, characters face the direction of the step, in eight facings (section 11): a straight step faces front, back or side; a diagonal step turns the body three-quarters, front or back [owner, 2026-12-04].
  - **No corner cutting:** a diagonal step is valid only when both orthogonal tiles beside it are walkable, so nobody slips through the tip of a wall.
  - **Timing:** a diagonal step takes √2 times as long as a straight one, so the speed is the same in every direction [Tech Lead from the owner's feedback, 2026-12-07, ADR 032].
  - **Paths:** no whole path is decided at the click. On every tile the walker takes the free step (eight directions, no corner cutting) that brings it closest to the target by octile distance (straight 10, diagonal 14); ties go to the step closest to the straight line from where the walk started to the target, then to a fixed direction order (down, sideways, up; straight before diagonal). So a click always starts moving toward the target, and on open floor the walk reads as "diagonal until lined up, then straight" (one bend at most) [owner, 2026-12-04]. Only when no step gets strictly closer (an obstacle is in the way) does the walker search a detour (A*, same octile cost, fewest turns among equal ones) from that tile, so it sidesteps right next to the obstacle; it follows the detour until it stands on a tile strictly closer to the target than where the detour started and a greedy step is free again, which guarantees the walk always ends. A walk may be longer than the shortest one when it walks into a pocket first; a target no walk reaches still shows "can't go there". The server plans the walk and the client predicts the same one with the same shared code [owner, 2026-12-07, ADR 038].
  - **Keyboard:** two held keys (↑+→, W+D, and so on) walk diagonally. Opposite keys cancel out. Holding a key chains the next step without a standing frame in between. A diagonal blocked by a wall or object slides along the free axis instead of stopping [owner, 2026-12-04].
  - **On screen:** during a diagonal step both axes advance by the same number of screen pixels in the same frame, so the character never moves in a staircase [owner, 2026-12-04].
- **Phones:** the on-screen D-pad goes away.
- **Clicking people and masters:**
  - clicking a player opens their profile (add friend, challenge, chat);
  - clicking a master walks there and opens the lesson.
- **Network:**
  - **Click:** the client sends only the destination. The server computes and validates the path with the `shared` code, and other players see a smooth walk along it.
  - **Keyboard:** the client sends short segments, and the server validates each and corrects invalid ones.

### 6.5 Mechanics carried over from the Atlas [proposal]
Everything in today's single-player game stays. Lambdaria adds the online layer; it does not replace the game.
- **The pixel-art lesson IDE** (`atlas/assets/rpg/ide.js`):
  - explorer, tabs, terminal and "Run" button;
  - "find the bug" and "complete the code".
  - In Lambdaria it is built in HTML with Leptos and keeps the look.
- **Techniques in the backpack:**
  - masters teach techniques that go into the backpack;
  - in boss phase 1, the answer is picking the right technique from up to 8 buttons;
  - the group battle's "help" (8.6) removes one of those wrong buttons.
- **Small mechanics that stay:**
  - master and NPC dialogue;
  - spaced-repetition review of chapters already studied;
  - coffee, which heals in battles.
- **Reference page:** the "Open in Atlas" link stays for the 128 masters that have a reference page. New masters don't have one, so the link does not appear.

### 6.6 Progression and unlocking [proposal]
- **Order inside a track and inside the core:** islands follow an order, like Atlas regions.
  - The next island opens when the previous island's boss falls.
  - The first island of each track and of the core is always open.
- **Free movement between tracks:** tracks and the core are independent of each other. Players can start anywhere and switch freely.
- **Bosses, alone or in a group:**
  - every boss can be fought alone;
  - in a group (8.6), the boss's health scales with the number of players;
  - nobody gets stuck for lack of a group.
- **Declared order:** each island declares the order of its masters and chapters.
  - The rule "only asks what was taught before" (7.3) uses that order within the track or core.
  - A chapter may declare prerequisites from another track when needed.
- **Guests:** they can play the first island of any track and the first island of the core.

## 7. Tracks and content

### 7.1 Shared core
The core applies to every track. It comes from the current Atlas regions [proposal], plus one new island, Linux & the Terminal (owner 2026-12-13; plan: [`core-linux-terminal.md`](../plans/core-linux-terminal.md)). New core masters are also added to existing islands to close gaps in the backend curriculum (plan: [`core-curriculum-gaps.md`](../plans/core-curriculum-gaps.md)):

| Core island | Atlas regions | Topics |
|---|---|---|
| HTTP & Security | cidadela | HTTP/REST, TLS, OAuth/OIDC, JWT, OWASP, CORS, GDPR |
| Data | biblioteca | SQL, indexes, transactions, NoSQL, replication |
| Delivery | estaleiro | Git, testing, CI/CD, containers, cloud, IaC |
| Scale & Observability | usina | caching, resilience, logs/metrics/traces |
| Architecture | arquipelago | events, messaging, consistency, DDD, microservices, real time |
| System Design | metropole | case studies |
| Networking | porto | DNS, proxies, load balancing |
| Linux & the Terminal | — (new, owner 2026-12-13) | shell, files and streams, permissions, processes and signals, OS concepts (scheduling, virtual memory, file systems), systemd and logs, SSH, server diagnosis |
| Algorithms | algoritmos, dojo | data structures, techniques, coding interviews |
| Fintech | fintech | money, ledgers, idempotency |
| AI | lab | LLMs, RAG, day-to-day use |
| Career | entrevista | interviews, technical English, hiring processes |

- **Code examples:** when a core chapter has code, it has **one variant per track**, and the player sees their track's variant.
  - If a variant is missing, another language's variant is shown with a notice.
  - The launch target is every variant [owner: "everything at launch"].
- **What varies per track [proposal]:**
  - **Neutral chapters** (the topic does not depend on the language, like SQL indexes): the text and questions are written once. Only the code blocks vary, along with the questions that show code.
  - **Language-bound chapters** (like "Money in Java", about `BigDecimal`): in the core, these become one chapter per track, each with its own text, notes, traps and questions. If the topic belongs more to the language than to the core, it moves into the track.
- **Fair duels across tracks:** every question is tagged neutral or with a track. Between players of different tracks, a duel uses only neutral questions, or questions from a track both have studied.
- **Real outputs:** as in the Atlas, every code output shown (`saida`) comes from actually running the code.
  - The content tools (`tools/`) run each example in a container with that language's toolchain.
  - Shell examples run in CI in a throwaway directory, as an unprivileged user, with no network. Commands that cannot run safely or deterministically in CI (`systemctl`, `journalctl` on a real system, `ssh` to a host, `sudo`) are shown as **transcripts**, marked as such in the lesson and never executed (ADR 034).
  - This check runs in CI only when content changes, not on every code PR.

### 7.2 Language tracks (all 10 at launch [owner], all active from 2026-12-14)

The launch tracks are Java, Kotlin, Python, JavaScript/TypeScript, Go, Rust, Ruby, C#, C/C++ and PHP. Swift moved to after v1 (section 14) on 2026-12-14.

| Track | Origin | Own islands (examples) |
|---|---|---|
| Java | Atlas: jvm + vale (Spring), 33 masters | JVM, collections, concurrency, Spring |
| Kotlin | new (part comes from `kotlin-para-java`) | coroutines, null safety, Ktor/Spring |
| Python | new | typing, async, FastAPI/Django, data |
| JavaScript · TypeScript | new | event loop, Node, types, frameworks |
| Go | new | goroutines, channels, interfaces, errors |
| Ruby | new (owner 2026-12-13) | blocks and iterators, mixins, metaprogramming, Rails |
| Rust | new | ownership, traits, async, Axum |
| C · C++ | new | memory, pointers, RAII, build |
| C# | new | .NET, LINQ, async/await, ASP.NET |
| PHP | new | request lifecycle, Laravel |

**Minimum curriculum for a complete track [proposal].** Eight islands, with 3 to 4 masters each:
1. fundamentals;
2. types and memory model;
3. collections and generics;
4. errors;
5. concurrency;
6. backend ecosystem (the main framework);
7. testing and tooling (build, packages, lint);
8. runtime and performance.

Each track has at least one boss. The Java track already exceeds this minimum.

**For the player:**
- They choose a track on first login, can switch at any time and can take several.
- Progress is saved per master, and the core is shared across tracks.

### 7.3 Content format and storage
- **Source of truth: versioned files in Git, in two repositories** [owner]. This follows the "open teaching, closed competitive assessment" pattern: freeCodeCamp for teaching, LeetCode's hidden tests for assessment.
  - **Public, `lambdaria/content/`** (CC BY-SA 4.0): the lessons, one file per master and per language, covering chapters, `ideia.md` with notes, code examples with real outputs, extra and summary.
  - **Private, `lambdaria-quiz`** (created by the owner): everything that assesses, meaning questions, traps, answer keys and the bosses' right techniques. Duels use the lesson questions, so there is no separate duel bank [owner, 2026-12-22].
    - It uses the same format and the same CI checks as the public repository.
    - Outsiders cannot see it; they use the in-game "report question" button instead.
- **Format [proposal]:**
  - text is Markdown with front matter; questions and traps are TOML;
  - the two halves are linked by master and chapter id;
  - a converter reads the Atlas `staging/*/capitulos/*.js` files once and splits them into the two sides.
- **Runtime storage in the database:**
  - on deploy, an import step reads both repositories, validates them, and writes the content into PostgreSQL with the imported version number;
  - the server serves lessons and draws questions from the database;
  - changing content goes PR → checks → merge → deploy → import.
- **Answers stay on the server:** answers **never reach the client**, not even in solo reviews. The client asks the server whether an answer is right.
- **A check that spans both repositories:** "only asks what was taught before" needs the lessons (public) and the questions (private). It runs in the private repository's CI, which fetches the public one.
- **Content rules enforced in CI:**
  - questions and traps only ask what the chapter taught before (the gap checks in `crates/content/src/gaps.rs`, run by `lambdaria-content check-quiz`);
  - the Atlas length limits: 550 words per chapter, 800 for the extra, notes of up to 30 words;
  - every text key exists in PT and EN.
- **Translation:** faithful, keeping technical terms as the industry uses them (`thread`, `cache`). A question must not be easier in one language than the other, because duels mix languages.
- **Who writes it:**
  - the project's content pipeline writes and reviews the content against these checks;
  - the owner does not approve each text;
  - this is the **longest workstream**, running in parallel with the code (section 13).

## 8. Social

### 8.1 Accounts
- **Login with GitHub** (OAuth). No passwords are stored.
- **First login asks for:**
  - a 16+ declaration;
  - acceptance of the terms and privacy policy;
  - a display name;
  - a language, suggested from the browser;
  - a track.
- **Guests, without login [proposal]:**
  - can walk around the plaza;
  - can play the first island of any track;
  - cannot use chat or duels;
  - their progress stays in the browser and moves to the account on login.
- **One account, one character [owner, 2026-12-07, ADR 039]:** an account plays on one connection at a time. Opening the game in another tab or on another device takes over: the older connection is closed, its character leaves the room, and that tab shows "You signed in from another window or device. This one was disconnected." with a "Play here" button, without reconnecting by itself. A chapter, review or boss fight going on there ends unsaved; saved progress stays. Guests are unaffected: each tab is its own guest.

### 8.2 Chat
- **Kinds of chat:**
  - speech bubbles on the map (style in section 11), with a typing indicator while someone writes;
  - room chat (island, study room). A duel has no typed chat, only gestures [owner, 2026-12-22];
  - direct messages between friends.
- **No automatic translation.** Plazas are split by language.

### 8.3 Friendship
- **Actions:** request, accept, decline and remove.
- **Friends list:** shows who is online and where, with shortcuts to invite them to a duel or a room.

### 8.4 Quiz duel (PvP)
- **Starting a duel:** by invite (a friend, or clicking a player) or through the Arena queue, which matches by similar rating.
- **Topics:**
  - each player picks 2 and bans 1, alternating;
  - only topics from masters that **both players have finished** can come up, with those masters' lesson questions [owner, 2026-12-22].
- **Rounds:** 7 rounds of 30 s each, with questions of up to 60 words [owner, 2026-12-22]. Faster correct answers score more.
- **The server is the judge:** it keeps the answers and reveals results only at the end of each round.
- **At the end:** each player sees the "why" of the questions they missed.
- **Rating [proposal]:** simple Elo, used only for the queue.
- **Spectators:** ongoing duels can be watched in the Arena.

### 8.5 Studying together
- **Presence:** on the map, players see who is online and at which master, except someone who turned on "Study on my own" in the lesson. It is off by default [owner, 2026-12-22].
- **Shared lessons:** a player can join the same lesson as someone else. The lesson has a room chat and an "ask for help" button that notifies whoever is there, and also the players in the same room who have finished that master, at most once every 10 minutes per person [owner, 2026-12-22]. Reading stays individual.

### 8.6 Group battle
- **Format:** 2 to 4 players fight a boss together, with shared health.
- **Help:** each boss attack targets one player; the others can spend a "help" to remove one wrong option for them.
- **Bosses:** the Atlas bosses, plus at least one per new track.
- **Rules in detail (M8):** see the [plan](../plans/m8-group-battle.md) and ADRs [061](../../adr/061-group-battle-rules.md) and [062](../../adr/062-group-battle-task.md), which hold the answers to its ten questions, decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review.

## 9. Moderation, safety and privacy
- **Player tools:** block, mute, report a message.
- **Automatic limits:**
  - messages per minute;
  - a word filter per language;
  - new accounts can use public chat only after a waiting period [proposal: 24 h and 1 completed lesson].
- **Moderation panel** for the owner and appointed moderators:
  - see reports with context;
  - mute or ban for a set time;
  - an action history.
- **Privacy (GDPR and LGPD):**
  - a privacy policy and terms of use, in PT and EN;
  - minimal data collection: GitHub id and login, display name, progress, friendships, and for duels only the rating and the number won, drawn and lost [owner, 2026-12-22];
  - data export;
  - account deletion;
  - chat messages kept for 30 days for moderation [proposal].
- **Secrets:** GitHub OAuth, database and Cloudflare credentials live only in environment variables. Never in code, logs or commits.
- **Moderation and privacy (M9):** see the [plan](../plans/m9-moderation-privacy.md) and ADRs [046](../../adr/046-moderation-roles.md), [047](../../adr/047-timed-sanctions.md), [048](../../adr/048-moderation-evidence-retention.md), [049](../../adr/049-accepting-new-terms.md) and [050](../../adr/050-question-reports.md), decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review; question 8 (players aged 16 and 17, before M10) is still open. The contact for privacy and moderation is `privacy@lambdaria.dev` [owner, 2026-12-22]. The policy and the terms are short and generic, in plain words, with no law articles and no promise of compliance, and never say the opposite of what the game does; no lawyer reviews them [owner, 2026-12-22].
- **The server decides** everything that scores or grants permission: answers, scores, positions, paths, and who is in which room.

## 10. Languages
- **At launch:** Portuguese and English for everything, both UI and content [owner].
- **Spanish later** [owner]:
  - every text has a key and one file per language;
  - adding a language means adding files;
  - a CI check reports what is missing.
- **UI strings:** Fluent (`fluent-rs`) [proposal], which handles plurals and gender.
- **Switching:** the account language can be changed in settings. In a duel, each player sees the same question in their own language.

## 11. Visual style [owner]

The style is pixel art **drawn by code**, with one palette per region and **no ready-made art packs**, in a **top-down 2D view**: the Atlas look, refined [owner, 2026-12-04, ADR 024, which supersedes the isometric view of ADR 018].
It borrows only the conventions of top-down pixel RPGs: square tiles seen from above, buildings shown as roof plus front wall, characters in eight facings.
It copies no specific game's characters, heads, eyes, palette or interface.
Reference: `assets/top-down-village.html` (open plaza, study room, characters in all poses, night).
The isometric references `assets/iso-village.html` and `assets/iso-java-island.html` stay only as history, as do `assets/cena-32x32.html` and `assets/proporcoes-personagens.html`; the Java island's masters and bosses keep their ideas, redrawn top-down.

- **Tiles:** **32×32 px**, drawn natively at 32 px (not upscaled from 16) and shown at a whole-number zoom: a tile looks about 48 CSS px on a computer (at least 10 tiles down, at most 40 across) and 32 CSS px on a phone.
  - Floors per region: grass with tufts and the odd flower, cobblestones laid in offset rows, dirt paths with pebbles, field soil with furrows and crops, planks, water with moving glints and foam along the shore, a wooden bridge.
  - Grass creeps over the edges of paths and cobbles, so borders are never straight lines.
  - **Objects** have a footprint of whole tiles (ADR 019) and may rise above it on screen: a building is a roof of tile rows over a front wall with windows, a door and a stone base; trees, lamps and shelves rise above their base tile. Nothing is drawn below or beside its footprint, so nothing floats or covers a tile it does not use.
- **Depth:** one rule: whatever stands lower on the screen is drawn in front. Objects sort by the bottom edge of their footprint, characters by their feet. A seated character sorts just in front of a bench whose backrest is behind them, and just behind a chair whose backrest faces the camera.
- **Light:** from the top left: light top edges, darker right and bottom edges, a soft shadow under trees, barrels and characters.
- **A layer of life:** chimney smoke, trees swaying one pixel at a time, fountain jets and ripples, water glints, butterflies by day and fireflies at night, lamps and windows that light up at night with stepped glows.
- **Characters** [owner, 2026-12-04]: the Atlas character, refined. A **square head** (18×15 px) with dot eyes (each with a white highlight), blush and a small mouth, a short body and a closed dark outline; about 28×44 px including the outline, standing on one tile.
  - **Eight facings:** front, back, side, front three-quarter and back three-quarter are drawn; the other side and the two left three-quarters are mirrored. In a three-quarter view the face (or the back of the head) shifts toward the facing, the far arm is drawn 2 px wide and the far leg one shade darker; arms keep the same length.
  - Eyes blink now and then.
  - Walk in 4 frames: step, passing, step with the other leg, passing. Arms are rigid, keep the same length in every frame and swing opposite to the legs; the body is 1 px higher on passing frames. The walk keeps its rhythm across tiles: no standing frame between steps.
  - Poses: standing with feet together; seated facing front (lap and shins toward the viewer) and seated facing away (legs hidden by the body and the chair); wave with the raised arm moving and the shoulder in place.
  - Looks: short, long, bun and bald hair; cap, glasses, beard, dress; a range of skin tones.
  - Name above players; names never overlap (a name that would cover another moves up). Masters have a gold name tag and a yellow "!" above them; a master whose required chapters are all done shows a green check instead. Other NPCs, such as the ferryman, wear a dark blue name tag, so only masters wear gold.
- **Speech bubbles** [owner, 2026-12-04, style "E · Chat colorido" in `assets/speech-bubbles.html`]:
  - drawn in pixels at the scenery's pixel size, with the text sharp on top: stepped rounded corners, a 1 px dark outline, a soft shadow below and a tail pointing at the speaker;
  - one fill per speaker: your own pale yellow, other players white, masters warm cream with a gold outline;
  - while someone types, the bubble shows three dots bouncing in turn; when the message arrives the bubble "pops" (one frame 1 px larger on each side) and shows the text.
- **Bosses:** large figures built from the same shapes, each from its topic (the Heap Golem made of heap objects, the hollow NullPointer, the bean biting its own tail, the twins fighting over leadership), in an arena interior with a name and health bar.
- **Camera:** follows the player. The camera and every character are placed on whole **screen** pixels, derived from the same rounded position, so the player never jitters against the scenery. No easing. Minimap in the corner.
- **The reference is a prototype:** it is JavaScript; the implementation is in Rust (section 12).
- **Art direction frozen** [owner, 2026-12-04]: after M1.6 the style above stays until M3 (lessons) is live. Fixes and polish are fine; a change of style (projection, tile size, character proportions) is not.

## 12. Technical architecture

### 12.1 Layout
```
lambdaria/
├── crates/
│   ├── shared/   protocol types, rules (duel, battle), map and pathfinding (A*), ids
│   ├── server/   Axum + Tokio, WebSocket, sqlx/PostgreSQL, OAuth, moderation
│   └── client/   Leptos (CSR) + canvas, compiled to WebAssembly
├── content/      lessons per track/island/master/language (section 7.3);
│                 assessment lives in the private lambdaria-quiz repository
├── tools/        Atlas converter and content checks (xtask or binaries)
└── docs/         spec, plans, deploy notes
```
- **`shared` is pure:** it does not depend on `tokio`, `sqlx`, `web-sys`, or anything server-only or browser-only, so it compiles for both targets.
- **Client:** reaches browser APIs (storage, network, audio) through a thin layer, so a Tauri app stays possible (section 14).

### 12.2 Protocol
- **Messages:** two enums in `shared`, `ClientMsg` and `ServerMsg`, serialized with `serde`. An envelope carries the protocol version.
- **Format:** JSON [proposal], which is easier to read while studying. Switching to binary (`postcard`) is left to the builder if measurements call for it.
- **Areas of interest:** the server only sends each client what happens in its current room or area.

### 12.3 Server
- **Rooms:** each room is a Tokio task with its own state and a message channel. Rooms cover plaza instances, islands, study rooms, duels and battles. The exact shape is left to the builder.
- **PostgreSQL stores:**
  - imported content (lessons and assessment, with version);
  - accounts and progress;
  - friendships and blocks;
  - per account, the duel rating and the number of duels won, drawn and lost; no list of duels [owner, 2026-12-22];
  - reports and moderation actions;
  - messages (kept 30 days).
  
  Migrations use `sqlx`.
- **Session:** an `HttpOnly; Secure; SameSite=Lax` cookie on `lambdaria.dev` (client at `lambdaria.dev`, API at `api.lambdaria.dev`).
- **Connections per account [2026-12-07, ADR 039]:** the server keeps one live game connection per account; a new one replaces the old, which is closed with code 4001 and the reason `replaced` (4001 makes older clients stop instead of reconnecting).
- **Rate limits** per connection and per account: messages, moves, invites.

### 12.4 Client
- **Leptos:** lessons and the IDE, chat, profile, friends, duels, menus and the moderation panel.
- **Canvas:** map, characters, world map, battles.
  - Drawn by code, as in the Atlas.
  - Tiles and sprites are generated once and cached.
  - Top-down projection: tile (x, y) has its top-left corner at `(x·32, y·32)` in world pixels; the screen shows world pixels at a whole-number zoom `k` with the camera offset in screen pixels; a click maps back with tile = `(⌊(mx/k + camX)/32⌋, ⌊(my/k + camY)/32⌋)`.
  - The static floor is drawn once per scene (and again when night changes) into an offscreen canvas; static objects are cached per object; only characters and animated objects are redrawn each frame, and only those in view.
- **Content on demand:** each master is fetched when opened, to keep the initial download light. CI tracks the `.wasm` size; the release `.wasm` (gzip -9) is at most 1,048,576 B (1 MB), a ceiling decided by the owner 2026-12-07 (ADR 037), not a target: every client PR states the size and explains a big jump.
- **Phones:** the game must work well in a phone browser, with touch.

### 12.5 Hosting [proposal, within the owner's budget]
- **Server machine [owner]:** an Oracle Cloud (OCI) Always Free VM in `sa-saopaulo-1`: shape `VM.Standard.A1.Flex`, **ARM64 (aarch64)**, 2 OCPUs, 12 GB RAM, Ubuntu 24.04, cost US$ 0. It runs the server, PostgreSQL and a reverse proxy with HTTPS, via Docker Compose.
  - **Every image deployed to it must be `linux/arm64`.** Build it natively on a GitHub ARM runner (`ubuntu-24.04-arm`), not through QEMU emulation, which makes Rust builds very slow.
  - Defined in Terraform in the private repository `lambdaria-infra`. The bots never change it; changes there are the owner's.
  - Access: the user `deploy` (SSH key only, member of the `docker` group, no sudo) owns `/opt/lambdaria`. Ports 80 and 443 accept only Cloudflare's source ranges, Docker-published ports included, so access by the raw IP fails on purpose and the API is reachable only through Cloudflare. SSH (22) is open, key only. The network rules are managed in the private `lambdaria-infra` repository.
  - Always Free capacity is not guaranteed: the daily backup below is mandatory, not optional.
- **Static client:** a Cloudflare Worker with only static assets (free; Cloudflare's successor to Pages) at `lambdaria.dev`. Its `workers.dev` and preview URLs stay disabled: they expose the account name. The API is at `api.lambdaria.dev`, behind Cloudflare's proxy.
- **Backups:** a daily database dump (`pg_dump`) to Cloudflare R2, within the free tier.
- **Staging from M0:**
  - it uses subdomains of `lambdaria.dev`: the client at `staging.lambdaria.dev`, the API at `api-staging.lambdaria.dev`, so the session cookie works exactly as in production;
  - until launch, access is restricted to an allowlist of GitHub accounts.
- **Accounts and secrets:**
  - the owner provides the server VM, Cloudflare (DNS, Workers, R2) and the GitHub OAuth apps (one for staging, one for production);
  - secrets live in the VPS `.env` and in GitHub Actions secrets, set by the owner;
  - the bots only ever use variable names, never values.

### 12.6 Licenses [owner]
- **Code:** MIT OR Apache-2.0, the usual dual license in the Rust ecosystem.
- **Lessons (`content/`):** CC BY-SA 4.0. The assessment, in the private repository, is not published.
- **License files:** `LICENSE-MIT`, `LICENSE-APACHE` and `content/LICENSE` are added in M0.

## 13. Deliveries

Each delivery ends working and deployed to staging. The **public launch** (announcement, `lambdaria.dev`, README) happens only when all of version 1 is ready [owner: "everything at launch"].

**Code workstream:**

| # | Delivery | Done when |
|---|---|---|
| M0 | Foundation | workspace with the 3 crates; CI with `fmt`, `clippy -D warnings`, `test` and the WASM build; staging deploy working; first README |
| M1 | World and presence | plaza in 32×32 with the layer of life; click and keyboard movement; two browsers see each other walking; guest mode; eight-direction movement with diagonal facings |
| M1.5 | Isometric world | section 11 in Rust: 64×32 tiles, footprint depth order, camera and minimap, the new characters with 4 facings, walk, sit and gestures; the plaza as an open map; one interior (a study room) entered through a door; M1's movement and presence keep working (done; replaced by M1.6) |
| M1.6 | Top-down world | the new section 11 in Rust, replacing the isometric drawing: 32×32 tiles at a whole-number zoom, depth by screen height, the square characters in 8 facings (5 drawn, 3 mirrored) with walk, sit and wave, the layer of life and night; the movement rules of 6.4 (octile click paths, chained key steps, sliding diagonals, pixel-locked diagonals); the same open plaza and study room; server, protocol and map format unchanged |
| M2 | Accounts and chat | GitHub login; first-login flow (16+, terms, name, language, track); bubbles and room chat; limits and filter; block, mute, report |
| M3 | Lessons | `content/` format and converter; core and Java track loaded; lesson screen with the IDE; techniques and backpack; dialogue; progress and unlocking; spaced review; reviews checked on the server; solo boss; PT/EN UI |
| M4 | World map and tracks | world map; boats; choosing and switching tracks; per-island open maps with interiors, starting with the Java island and its boss arena; minimap |
| M4.5 | Build mode | track project linked and read from public CI (Rust template); Python workshop in the browser; on call incidents; see [2026-12-13-build-mode-design.md](2026-12-13-build-mode-design.md) |
| M5 | Friendship | requests, list, presence, invites |
| M6 | Duel | invite and queue; pick and ban; rounds; rating; Arena with spectators |
| M7 | Studying together | see who is at each master; join the same room; ask for help |
| M8 | Group battle | 2 to 4 players against a boss, with helps |
| M9 | Moderation and privacy | panel; data export and deletion; policy and terms |
| M10 | Launch | content complete; domain; load test with a few hundred connections; README and project page |

**Content workstream, in parallel from M3.** Each item passes the checks in 7.3.
- **C0:** convert the Atlas (core and Java) and translate it to EN.
- **C1–C9:** the language tracks, each with the minimum curriculum, in PT and EN, with its bosses. Order: Rust, Kotlin, Python, JS/TS, Go, C#, PHP, C/C++, Ruby (owner decisions 2026-12-07, 2026-12-13 and 2026-12-14; Ruby added 2026-12-13; Swift moved to after v1, 2026-12-14). All 10 launch tracks (the nine above plus Java) are active from 2026-12-14 (owner decision).
- **Core variants:** the core's code variants for every track.
- **Core: Linux & the Terminal:** a new language-neutral core island, with a shell runner for real outputs ([`core-linux-terminal.md`](../plans/core-linux-terminal.md)).
- **Core: new masters in existing islands:** the core masters that close gaps in the backend curriculum, original content with "Further reading" ([`core-curriculum-gaps.md`](../plans/core-curriculum-gaps.md)).

**Transition from the current Atlas RPG [proposal]:**
- The current Atlas RPG stays online as is until launch, and then points to Lambdaria.
- Progress saved in the browser is **not** migrated.

## 14. After version 1 (out of scope, but the door stays open)
- **Desktop app** with Tauri, wrapping the same client.
- **Spanish.**
- **More tracks:** Swift, Dart, Elixir, Scala. Swift moved here from the launch on 2026-12-14: it is almost all iOS/macOS, backend Swift is niche and the track is costly to keep.
- **Recurring news:** seasonal events and new tracks.

## 15. How the work flows
- **Four bots:**
  - **Tech Lead** keeps this spec and the plans, breaks work into tasks and delegates;
  - **Dev** implements in its own workspace and branch, and opens the PR;
  - **QA** validates function at the exact SHA (not the visual review);
  - **Designer** reviews every PR that changes anything visible, at the exact SHA, against section 11 and the references, and draws design references before new visuals are implemented.
- **New visuals:** a new visual without an approved reference starts with a Designer task: the Designer draws the reference, the owner approves it, and only then does the code task start.
- **Merging:** only the owner merges.
- **Study note:** each delivery produces a note for the owner that maps the code to Rust Book chapters.
- **Teaching comments:** short and in English, as `// Book ch. N (topic): ...`, only where a Rust Book concept appears.
- **Definition of done:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and the WASM build. A task that changes anything visible (canvas, sprites, tiles, animation, screen layout, colours, on-screen text) also needs the Designer's approval of the PR head, on the same SHA as QA's.

## 16. Left to the builder
- **Dependencies:** exact versions and supporting libraries. Justify each new dependency in its PR, watching the `.wasm` size.
- **Internal structure:** module layout inside each crate, the exact message shapes, and the database schema.
- **Movement:** the A* heuristic and movement smoothing.
- **Limits:** the exact values (messages per minute, plaza size), within what the spec says.
- **Visual port:** how to port drawing-by-code to Rust while keeping the look of the references in `assets/`.
