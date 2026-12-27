app-title = Lambdaria
status-connecting = Connecting…
status-disconnected = No connection. Trying again…
status-must-reload = The game was updated. Please reload the page.
# Beside the place's name: how many players are there, you included.
hud-here = { $n } around
hud-alone = just you around
replaced-notice = You signed in from another window or device. This one was disconnected.
replaced-play-here = Play here

# Rooms. The server sends the key and the number $n.
room-plaza = Plaza { $n }
room-study = Study room { $n }

# The minimap in the corner: its title in each room, and the label of its
# button (what a tap does).
minimap-plaza = Lambda Plaza
minimap-study-room = Rust Academy
minimap-show = Show map
minimap-hide = Hide map
minimap-expand = expand
minimap-expand-name = expand the map

# The whole map, opened from the minimap: its title with the place's name
# (or without, until it is known), what it shows for screen readers, and
# its legend.
place-map-title = Map: { $place }
place-map-unnamed = Map
place-map-about = The whole place, seen from above. Its marks are named below.
map-you = You
map-others = Other people
map-doors = Entrances
map-lesson = Lesson or review
map-lesson-done = Lesson done
map-boss = Boss
map-fight = Step here to fight
map-boat = Boat

# The gesture buttons at the bottom right: the group's label (for screen
# readers) and each button's label.
gesture-group = Gestures
gesture-wave = Wave
gesture-dance = Dance

# Going through a door: the notice while the server takes long, and the
# notice when the door does not open.
door-entering = Entering…
door-rejected = The door didn't open
# The boss arena (M4 Task 14): the door plate and the sign by the dais.
arena-door-open = Enter the arena
arena-mark-hint = Step on the mark to face the boss
arena-mark-again = Step on the mark to fight again
arena-boss-step = Boss { $n } of { $total }
arena-all-beaten =
    { $total ->
        [one] Boss beaten
       *[other] All { $total } bosses beaten
    }

# The language tracks (spec 7.2), by `Track::key` in crates/shared. The
# first-login screen lists them; the names are the same in both languages.
track-java = Java
track-kotlin = Kotlin
track-python = Python
track-js-ts = JavaScript · TypeScript
track-go = Go
track-rust = Rust
track-c-cpp = C · C++
track-csharp = C#
track-php = PHP
track-ruby = Ruby

# The entry screen (M2 Task 14): the 16+ box, the two ways in and the
# language choice. Language names are written in their own language.
entry-tagline = Learn programming in a world of islands, together with other people.
entry-age = I am 16 or older
entry-github = Sign in with GitHub
entry-guest = Play as guest
entry-guest-note = Guests cannot chat or duel. Progress stays in this browser and moves to your account when you sign in.
entry-language = Language
lang-pt = Português
lang-en = English
link-privacy = Privacy
link-terms = Terms of use

# Why a sign-in did not go through (`?login=` from the server), and the
# notice when the session ended.
login-error-cancelled = You cancelled the GitHub sign-in. Try again or play as a guest.
login-error-allowlist = During testing, only invited accounts can sign in. You can play as a guest.
login-error-banned = This GitHub account is banned for a limited time. You can play as a guest.
login-error-unavailable = GitHub sign-in is unavailable right now. You can play as a guest.
login-error-generic = Something went wrong while signing in. Try again.
signed-out-expired = Your session ended. Sign in again to continue.

# The first-login card: name, language, track and the terms.
first-title = Hi, { $login }!
first-lead = Almost ready for the plaza.
first-name = Name in the game
first-name-hint = Other players see this name. Up to { $max } characters.
first-language-suggested = (suggested by your browser)
first-track = Track
first-track-hint = (you can switch later)
first-terms-before = I have read and accept the
first-terms-and = and the
first-privacy-link = Privacy policy
first-age-done = You confirmed you are 16 or older.
first-start = Start

# Why a name is refused, by `NameError::reason` in crates/shared: shown
# live under the name field, and when the server refuses the name.
name-error-too-short = The name needs at least { $min } characters.
name-error-too-long = The name can have up to { $max } characters.
name-error-control-char = The name can't have tabs or line breaks.
name-error-double-space = The name can't have two spaces in a row.
name-error-invalid-char = Use only letters, digits, spaces and _ - .
name-error-filtered = That name isn't allowed. Pick another one.

# Why the server did not save the first-login profile. The server's own
# texts never reach the screen.
profile-error-terms = The terms changed. Reload the page and accept them again.
profile-error-age = Your 16+ confirmation is missing. Sign in again from the start screen.
profile-error-lang = Pick one of the languages.
profile-error-track = Pick one of the tracks.
profile-error-network = Could not reach the server. Try again.
profile-error-generic = Something went wrong while saving. Try again.

# The chat panel (M2 Task 15): the plaza's and the study room's chat, the
# collapsed button and what the field shows. `chat-room-language` is the
# title of the language badge (PT or EN, `chat-lang-*`).
chat-title = Plaza chat
chat-title-room = { $room } chat
chat-room-language = This plaza talks in English
chat-lang-pt = PT
chat-lang-en = EN
chat-collapse = Collapse chat
chat-button = Chat
chat-open = Open chat
chat-open-unread = Open chat, { $count } new
chat-input = Message to the plaza
chat-input-room = Message to the room
chat-placeholder = Write a message
chat-placeholder-desktop = Enter to chat
chat-placeholder-desktop-focused = Esc to walk again
chat-send = Send
chat-joined = { $name } arrived at the plaza
chat-joined-room = { $name } arrived in the room
chat-guest-locked = Sign in with GitHub to chat. As a guest you can only read.
chat-guest-sign-in = Sign in
chat-slow-down = Slow down! Wait { $seconds } s to send another.
chat-invalid = A message needs 1 to { $max } characters.
chat-not-sent = Your message was not sent. Try again.
# A new account's wait (M4.6 Task 6). `$time` is the player's own clock,
# 24-hour. `-date` is for a day that is neither today nor tomorrow (a wrong
# clock), with `$date` as in `legal-date`.
chat-new-account-study = Study
chat-new-account-today = You can write here today { at-time }.
chat-new-account-tomorrow = You can write here tomorrow { at-time }.
chat-new-account-date = You can write here on { $date } { at-time }.
chat-new-account-lesson = You can write here after your 1st chapter.
chat-new-account-both = { $day ->
    [today] You can write here today { at-time }, after your 1st chapter.
    [tomorrow] You can write here tomorrow { at-time }, after your 1st chapter.
   *[date] You can write here on { $date } { at-time }, after your 1st chapter.
}
# Every text with an hour uses this one, because of the Portuguese article.
at-time = at { $time }

# Mute, block and report (M2 Task 17): the player card, the menu of a chat
# line, the report dialog and the notices. The texts never say the other
# player's gender. `toast-report-failed` is new (board row 199).
card-where = At { $place }
card-blocked-note = You blocked { $name }. You don't see their messages or bubbles.
guest-card-note = To block or report, sign in with GitHub.
chat-message-actions = Actions for the message from { $name }
action-mute = Mute { $name }
action-mute-visit = Mute { $name } for this visit
action-unmute = Unmute { $name }
action-block = Block { $name }
action-unblock = Unblock { $name }
action-report-player = Report { $name }
action-report-message = Report message
report-title-message = Report message
report-title-player = Report { $name }
report-details = Anything to add? (optional)
report-details-hint = What happened
report-also-mute = Also mute { $name }
report-context-note = Moderators see this message and the ones before it in the conversation.
report-send = Send report
dialog-cancel = Cancel
dialog-close = Close
time-minutes-ago = { $count } min ago
toast-muted = You muted { $name } and no longer see their messages.
toast-muted-visit = You muted { $name } until you leave the game.
toast-unmuted = You unmuted { $name }.
toast-blocked = You blocked { $name }.
toast-unblocked = You unblocked { $name }.
toast-reported = Report sent. Thank you!
toast-report-failed = Could not send the report. Try again.
# The player card's title line, wave and short labels (M4.6 Task 7). A short
# label begins its `action-` text, which a screen reader says instead.
card-workshop = Project · { $n ->
    [one] 1 badge
   *[other] { $n } badges
}
card-wave = Wave to { $name }
card-mute = Mute
card-unmute = Unmute
card-block = Block
card-unblock = Unblock
card-report = Report

# The account button on the HUD (M2 Task 18),
# the profile and its tabs (M4.6 Task 10), and the question before
# deleting the account. The texts never say the player's gender.
account-open = Open your account
account-title = Your account
account-via-github = via GitHub · @{ $login }
account-export = Download my data
account-export-hint = One file with your account, settings, mutes, blocks and messages.
account-export-running = Preparing the file…
account-export-done = Your file is ready. Look in your downloads.
account-export-offline = The file did not come. Check your connection and try again.
account-export-signed-out = Your session ended. Sign in again to download your data.
account-export-refused = The server refused this request. Reload the page and try again.
account-export-busy = The server is busy with other files. Try again in a minute.
account-export-failed = Couldn't make your file. Try again later.
account-hidden-loading = Loading…
account-undo-mute = Unmute
account-undo-mute-name = Unmute { $name }
account-undo-block = Unblock
account-no-name = Unnamed account
account-sign-out = Sign out
account-delete = Delete my account
profile-tab-you = You
profile-tab-look = Look
profile-tab-safety = Safety
profile-tab-data = Your data
profile-path = Path
profile-path-line = { $track } track · { $a } of { $b } islands
profile-path-failed = Couldn't load your path. Try again later.
profile-workshop-line = { $xp } project XP · { $n ->
    [one] 1 badge
   *[other] { $n } badges
}
profile-insignias = Badges
profile-muted = People you muted
profile-muted-empty = You haven't muted anyone.
profile-blocked = People you blocked
profile-blocked-empty = You haven't blocked anyone.
profile-blocked-note = You don't see their messages or speech bubbles.
theme-title = Interface colors
theme-auto = Automatic
theme-light = Light
theme-night = Night
theme-hint = Automatic follows the game sky: night from 7 pm to 6 am.
theme-not-kept = This browser did not save the choice. It lasts until you close the page.
delete-title = Delete your account?
delete-lead = This deletes from Lambdaria:
delete-item-account = your account and its GitHub link
delete-item-profile = your name in the game, language and track
delete-item-consent = your 16+ confirmation and your terms acceptance
delete-item-lists = the people you muted and blocked
delete-item-messages = your chat messages
delete-cannot-undo = This cannot be undone.
delete-backups = Backups may keep a copy for up to 30 days.
delete-confirm = I understand this cannot be undone
account-deleting = Deleting…
account-error-list = Couldn't load the list. Try again later.
account-error-unmute = Couldn't unmute this player. Try again.
account-error-unblock = Couldn't unblock this player. Try again.
account-error-sign-out = Couldn't sign out. Try again.
account-error-delete = Couldn't delete the account. Nothing was deleted. Try again.
# The entry screen's notice after leaving the account from the profile.
signed-out-by-you = You signed out.
signed-out-deleted = Your account was deleted and you were signed out.

# The privacy policy and terms pages (their text is in docs/legal/).
legal-back = Back to the game
legal-updated = Last updated: { $date }
# A date in the text, such as "December 4, 2026".
legal-date = { $month } { $day }, { $year }
month-1 = January
month-2 = February
month-3 = March
month-4 = April
month-5 = May
month-6 = June
month-7 = July
month-8 = August
month-9 = September
month-10 = October
month-11 = November
month-12 = December

# The test sign-in of a local debug build (`?dev`); never in a release.
dev-login-name = Test login (local only)
dev-login = Sign in with test login

# The lessons (M3 Task 15, reference m3-lessons-ide): the HUD button, the
# catalog of tracks, islands, masters and bosses, and the master dialogue.
# Boss, island, master, NPC and chapter names come from the content.
hud-lessons = Lessons
catalog-title = { $track } track
catalog-tracks = Tracks
catalog-your-track = Your track
catalog-guest-note = As a guest, you play the first island of each track. Your progress stays in this browser and moves to your account when you sign in.
island-open = Open
island-locked = Locked
island-cleared = done
island-locked-by-boss = Beat the boss { $boss } to open.
island-locked-by-bosses = Beat the { $count } bosses of { $island } to open.
island-guest-sign-in = Sign in to play this island.
master-with = with { $npc }
master-progress = { $done } of { $total } chapters
master-done = beaten
master-review-due = Review due
master-extra-available = Extra available
master-extra-done = Extra done
master-extra-locked = Extra at the end
boss-available = Available
boss-fight = Fight
boss-beaten = Beaten
boss-missing-masters =
    { $count ->
        [one] 1 master to go
       *[other] { $count } masters to go
    }
boss-missing-boss = Beat the boss { $boss } first
# The catalog as islands and cards (M4.6 Task 11). `catalog-title` is not used
# for the core, which has a name of its own.
catalog-tab-core = Core
catalog-count = { $a } of { $b } islands
catalog-now =
    { $n ->
        [one] Current island: { $name }. Beat the master left to face the boss.
       *[other] Current island: { $name }. Beat the { $n } masters left to face the boss.
    }
catalog-now-boss = Current island: { $name }. You can face the boss now.
catalog-now-island = Current island: { $name }.
catalog-now-done = You finished every island of this track.
catalog-islands = Islands
catalog-change-island = Change island
catalog-empty = There are no lessons here yet.
catalog-boss = Boss: { $name }
island-current = current
master-continue = Continue lesson
master-open = Open lesson
dialogue-next = Next
dialogue-chapters =
    { $count ->
        [one] My course has 1 chapter.
       *[other] My course has { $count } chapters.
    } Where do we go next?
dialogue-chapter-item = { $n }. { $title }
dialogue-extra-item = Extra: { $title }
dialogue-extra-locked = Opens after chapter { $n }
dialogue-later = Later
dialogue-chapter-done = Chapter { $k } of { $n } done, next is { $title }.
dialogue-continue = Continue now
dialogue-techniques = New techniques in your backpack
dialogue-take-extra = Take the extra
dialogue-open-atlas = Open in Atlas
# A lesson's further reading list: its heading, then each book as
# "<title> — <author>, <chapter>", or "<title> — <author>" when the entry
# has no chapter ($author and $chapter come from the lesson).
dialogue-further-reading = Further reading
dialogue-reading-by = — { $author }, { $chapter }
dialogue-reading-by-author = — { $author }
chapter-done = done
chapter-current = current
chapter-locked = locked
# A lesson's code shown in another language than the player's track
# (spec 7.1): $shown is that language, $track the player's track.
variant-notice = Shown in { $shown }; the { $track } version is coming.
# While the catalog or a lesson is on its way, and when it did not come.
lessons-loading = Loading…
lessons-error = Couldn't load the lessons. Try again.
lessons-retry = Try again

# The lesson IDE (M3 Task 16, reference m3-lessons-ide): the header, the
# explorer, the editor, the notes, the terminal and the phone's drawers.
# File names, chapter titles, notes and panels come from the content.
ide-chapter-title = Chapter { $k }/{ $n }: { $title }
ide-extra-title = Extra: { $title }
ide-summary = Summary
ide-step = Step { $i } of { $n }
ide-files = Files
ide-notes = Notes
ide-terminal = Terminal
ide-run = Run
ide-next = Next
ide-next-locked = Finish this step to go on
ide-tap-skip = Tap to skip
ide-file-done = done
ide-file-current = current
ide-file-locked = locked
# The chapter's questions are the last file of every chapter.
ide-quiz-file = quiz.sh
ide-note-line = Line { $n }
ide-note-of = Note { $i } of { $n }
ide-note-prev = Previous note
ide-note-next = Next note
ide-note-hint = Tap a marked line to see its note.
# $file is the example's file name.
ide-terminal-idle = Tap Run to run { $file }.
ide-exit-code = process exited with code { $code }
# Shown where a trap, an incident or the questions go when the content
# was imported without the quiz (the server's AssessmentUnavailable).
assessment-unavailable = Assessment unavailable right now.
assessment-unavailable-hint = This chapter's questions will be back soon. You can reread the files meanwhile.

# The judged steps (M3 Task 17, reference m3-lessons-ide): traps,
# incidents and quiz.sh. The code, questions, options, hints and the
# explanations ($text) come from the server, after each answer.
trap-find-bug = Find the line with the bug
trap-find-practice = Find the line with the bad practice
trap-find-security = Find the line with the security flaw
trap-wrong = Line { $n }: not this one.
trap-right = Found it! Line { $n }.
# The trap's pretend check in the terminal: $file is the file name, $n
# the line picked.
trap-check = ./check { $file } --line { $n }
ide-hint = Hint: { $text }
ide-why = Why: { $text }
answer-wrong = Not yet.
answer-right = Right!
incident-question = Incident question
quiz-question-of = Question { $i } of { $n }
quiz-pick-line = Tap the line with the problem.
quiz-pick-option = Pick what completes the code.
quiz-try-again = Try again
quiz-answer-again = Answer again
quiz-next-question = Next question
quiz-finish = Finish chapter
# The blank (____) of a "complete" question, read aloud.
quiz-blank = blank
# The block with the code a question is about, read aloud.
quiz-snippet = Code
connection-lost = Connection lost. Reconnecting…
connection-restart = Reconnected. The chapter starts over, since nothing is saved until it is done.
# Why the server refused a study message; nothing changed.
study-locked = This chapter is locked for you.
study-out-of-order = Not yet: finish the earlier steps first.
study-not-asked = That was already answered, or is not open now.
study-no-session = The chapter is not running. Close it and open it again.
study-slow-down = Slow down! Wait a moment and try again.
study-server-error = Something went wrong on the server. Try again.

# M3 Task 18: the backpack, spaced reviews, the progress notices and a
# guest's receipts (approved reference m3-backpack-review). The new-account
# chat wait is `chat-new-account-*` above.
hud-backpack = Backpack
hud-backpack-reviews = Backpack, { $count ->
    [one] 1 review due
   *[other] { $count } reviews due
}
backpack-title = Backpack
backpack-count = { $count ->
    [0] 0 techniques
    [one] 1 technique
   *[other] { $count } techniques
}
backpack-tab-techniques = Techniques
backpack-tab-reviews = { $count ->
    [0] Reviews
   *[other] Reviews ({ $count })
}
backpack-island-eyebrow = Island { $n } · { $track }
backpack-master = Master: { $master }
backpack-empty = No techniques yet. Finish a master to fill your backpack.
backpack-open-lessons = Open lessons
backpack-guest-note = Your progress stays in this browser; sign in to keep it.
reviews-intro = Each review is 3 questions from the master's chapters. Get them all right and the next one comes later.
review-start = Review
review-start-label = Review { $master }
review-due-today = Due today
review-late = { $days ->
    [one] 1 day late
   *[other] { $days } days late
}
reviews-empty-now = No reviews due right now.
reviews-guest = Reviews are for accounts. Sign in to get them.
dialogue-review = Time to review what we saw. { $count ->
    [one] 1 question.
   *[other] { $count } questions.
}
dialogue-review-now = Review now
review-title = Review: { $master }
review-kind = Spaced review
review-finish = Finish review
review-passed = You remembered everything; next review in { $days ->
    [one] 1 day
   *[other] { $days } days
}.
review-failed = Some things slipped; pick a chapter to review.
review-slipped = Slipped here
review-due-tomorrow = Due again tomorrow.
review-ladder = Review ladder
review-ladder-step = { $days ->
    [one] 1 day
   *[other] { $days } days
}
toast-chapter-done = Chapter { $k } of { $n } done: { $title }
toast-master-done = Master done: { $master }
toast-techniques = In your backpack: { $list }
toast-more = +{ $count } more
toast-open-backpack = Open backpack
toast-extra = An extra chapter is open: { $title }
toast-extra-take = Take it
toast-island-open = Island { $n } is open: { $island }
toast-boss-beaten = You beat { $boss }!
toast-guest = You are a guest: your progress stays in this browser; sign in to keep it.
toast-progress-moved = Progress from this browser moved to your account.

# The boss battle (src/ui/battle.rs).
battle-phase = { $phase ->
    [1] Phase 1 · Attacks
    *[2] Phase 2 · Questions
  }
battle-island-chip = Island { $n } · { $island }
battle-boss-life = Boss life
battle-life = { $left }/{ $total }
battle-life-aria = Boss life: { $left } of { $total }
battle-you = You
battle-hp = { $hp }/100
battle-hp-aria = Your health: { $hp } of 100
battle-coffee = { $count ->
    [0] No coffee
    [one] 1 coffee
    *[other] { $count } coffees
  }
battle-coffee-drink = Coffee
battle-coffee-heal = +50
battle-coffee-drink-aria = Drink a coffee: +50 health, without using the turn
battle-coffee-full = Health full
battle-coffee-none = No coffee
battle-canvas-aria = { $boss }, boss of the { $island } island
battle-boss-uses = { $boss } uses { $attack }!
battle-boss-asks = { $boss } asks a question.
battle-attack-of = Attack { $i } of { $n }
battle-boss-hit = { $boss } lost 1 life.
battle-wrong-cost = −25
battle-come-back = This one will come back.
battle-coffee-drunk = Coffee: +{ $heal } health.
battle-coffee-kept-turn = Did not use the turn.
battle-continue = Continue
battle-answer-to-go-on = Answer to go on
battle-start = Start
battle-rules-title = How it works
battle-rule-items = Phase 1: attacks; pick the technique that solves each one. Phase 2: questions. { $total ->
    [one] 1 item
    *[other] { $total } items
  } in all.
battle-rule-hp = You have 100 health. Each mistake costs 25, and the item goes back to the end of the queue.
battle-rule-coffee = Two coffees: each gives +50 health and does not use the turn.
battle-phase2-intro = The attacks are over. Now { $count ->
    [one] 1 question is coming
    *[other] { $count } questions are coming
  }.
battle-which-technique = Which technique solves it?
battle-technique-aria = Technique { $n }: { $name }
battle-pick-code = Pick the right snippet.
battle-marked-right = Right answer
battle-marked-wrong = Your pick
card-stack = Exception
card-log = Log
card-ticket = Ticket
battle-victory-title = Victory!
battle-defeat-title = Defeat
battle-victory-text = You beat { $boss }.
battle-defeat-text = Your health ran out this time. Your techniques are still in your backpack.
battle-errors = { $count ->
    [0] No mistakes
    [one] 1 mistake
    *[other] { $count } mistakes
  }
battle-coffees-used = { $count ->
    [0] No coffee used
    [one] 1 coffee used
    *[other] { $count } coffees used
  }
battle-island-open = Island open: { $island }
battle-island-sign-in = Sign in to open { $island }
battle-guest-kept = This win is kept in this browser. Sign in to take it to your account.
battle-fight-again = Fight again
battle-back = Back
battle-locked = Locked
battle-locked-missing = { $count ->
    [one] 1 master left before you can face this boss:
    *[other] { $count } masters left before you can face this boss:
  }
battle-lost = The connection dropped and the fight stopped. Try again.
battle-caused-by = Caused by:
battle-key-enter = Enter

# M4 Task 10: the dock in the plaza and its destination panel (approved
# reference m4-world-islands, keys.md). Island and track names come from the
# content.
place-island = { $island } Island
place-track = { $track } track
place-arena = Arena · { $place }
wm-visited = Visited
wm-planned = Coming soon
dock-hint-tap = Tap the boat to travel
dock-hint-click = Click the boat to travel
npc-ferryman = Ferryman
dock-title = Dock · { $place }
dock-tabs = Destinations
dock-tab-other = Other tracks
dock-switch-title = Switch track
dock-switch-note = Sailing to a language’s archipelago makes it your track (the language of the core’s examples). Your progress in every track is kept.
dock-quick-return = Quick return
dock-here = You are here
dock-locked-boss = Beat the boss of { $island }
dock-guest-locked = Sign in with GitHub
dock-planned =
    { $count ->
        [one] 1 more island coming soon
       *[other] { $count } more islands coming soon
    }
dock-planned-sub = A track curriculum has 8 islands.
dock-dest = Destination
dock-trip = About a { $s } s crossing
dock-sail = Set sail
dock-sail-locked = Pick an open island
dock-track-islands = { $count } islands · the first one is open
dock-track-go = See archipelago
dock-island-aria = { $place }: { $state }
# Why the server refused a sail (the locked and guest reasons reuse
# dock-locked-boss and dock-guest-locked above).
dock-refused-locked = This island is still locked.
dock-refused-no-map = This island is not ready for visitors yet.
dock-refused-unknown = There is no such island.
dock-refused-not-at-dock = Stand by the boat to set sail.
dock-refused-slow-down = Slow down. Wait a moment and try again.

# M4 Task 11: the world map in the dock panel (same reference). The map's
# outlines come from OpenStreetMap, so its credit shows wherever the map does.
wm-title = World map
wm-aria = World map: the shared core in the middle and one archipelago per track
wm-here = You are here
wm-further = Further on
wm-route = Boat route
wm-link = Path between islands, in order
wm-pan-left = Show more to the left
wm-pan-right = Show more to the right
wm-legend = Legend
wm-osm-credit = © OpenStreetMap contributors
dock-open-map = See the whole map

# M4 Task 12: the boat crossing (reference `m4-world-islands`).
crossing-to = Heading to { $place }
crossing-route-aria = Crossing: { $pct } %

# M4.5 Task 10: build mode's project screen (reference `m4-5-build-mode`,
# keys.md). The Workshop tab shows only its opening line until its own
# task.
hud-build = Project
build-title = Build mode
build-tab-project = Project
build-tab-workshop = Workshop
build-tab-oncall = On call
build-track = { $track } track
build-external = { $label } (opens GitHub in a new tab)
build-intro = Your project is a repository of your own on GitHub, made from the track template. Tests run on your GitHub Actions; Lambdaria only reads the result and never runs your code.
build-step-create = Create your project
build-step-create-hint = Opens GitHub on the { $template } template. Pick a name and keep the repository public.
build-create-button = Create my project on GitHub
build-step-link = Paste the address and link it
build-link-label = Repository address
build-link-placeholder = https://github.com/you/your-repo
build-link-button = Link
build-linking = Linking…
build-refused-bad-url = That does not look like a repository address. Use the form https://github.com/you/your-repo.
build-refused-not-found = We could not find that repository. Check the address and that it was created.
build-refused-private = That repository is private. Make it public in its settings on GitHub and try again.
build-refused-not-yours = That repository is not yours. The project must be in your own GitHub account (@{ $login }).
build-refused-wrong-template = That repository was not made from { $template }. Create a new one from the template with the “Use this template” button.
build-refused-already-linked = You already have a { $track } project linked. Unlink it before linking another one.
build-refused-no-project = The { $track } track has no project to link yet.
build-dormant = This track’s project has not opened yet. Meanwhile, practise in the Workshop.
build-dormant-only = This track’s project has not opened yet.
build-open-workshop = Open the Workshop
build-branch = branch { $branch }
build-linked-on = linked on { $date }
build-stages-title = Stages
build-stages-count = { $done } of { $n } with insignia
build-stage-n = Stage { $n }
build-stage-passed = Passed
build-stage-failed = Failed
build-stage-not-checked = Not checked
build-stage-waiting = Waiting for the island
build-next-title = Next stage
build-open-guide = Open the guide ({ $path })
build-check-button = Check my CI
build-checking = Checking…
build-last-check = Last check: today { at-time }
build-xp = Project XP: { $xp } · off rankings
build-too-soon = You checked a moment ago. Try again { at-time }.
build-busy = GitHub is busy right now. Try again { at-time }.
build-relink = We could not find the { $branch } branch. Link it again.
build-relink-button = Link again
build-show-repo = Show the repository link on my profile
build-show-repo-off = Off: only you see the link.
build-show-repo-on = On: anyone who opens your profile sees the link.
build-unlink = Unlink
build-unlink-title = Unlink { $repo }?
build-unlink-body = This removes the link and the stage results from Lambdaria. The repository on GitHub is not changed.
build-unlink-loss = Your insignias and the project XP for this track go away.
build-cancel = Cancel
build-complete-title = Portfolio complete
build-complete-body = All { $n } stages passed. This project earned the portfolio insignia.
workshop-intro = Short { $track } exercises that run here in your browser. Nothing goes to the server.
workshop-local-note = Done marks stay in this browser only.
workshop-exercises = Exercises
workshop-count = { $done } of { $n } done
workshop-exercise-n = Exercise { $n }
workshop-done = Done
workshop-open = Open
workshop-empty = This track has no Workshop exercises yet.
workshop-download-title = { $track }: { $size } MB, download once?
workshop-download-body = Your browser keeps the file for next time. It comes from Lambdaria’s own server.
workshop-download-mobile = You are on a phone: this may use your mobile data.
workshop-download = Download
workshop-not-now = Not now
workshop-downloading = Downloading { $track }…
workshop-progress = { $got } of { $size } MB
workshop-download-failed-title = The download failed
workshop-download-failed-body = Check your connection and try again.
workshop-retry = Try again
workshop-ide-title = Workshop · { $title }
workshop-statement = Task
workshop-editor-keys = Tab indents. To leave the field with the keyboard, press Esc, then Tab.
workshop-mark-done = Mark as done
workshop-mark-hint = The tests have to pass first
workshop-running = Running the tests…
workshop-run-idle = Tap Run to run the tests for { $file }.
workshop-run-pass = { $passed } of { $total } tests passed
workshop-run-fail = { $failed ->
    [one] 1 test failed
   *[other] { $failed } tests failed
}
workshop-run-error = The code stopped with an error:
workshop-run-timeout = Stopped after { $s } s: the code took too long (endless loop?)
workshop-marked-toast = Exercise marked as done in this browser.
workshop-mark-not-kept = This browser did not let us keep the mark: it goes away on reload.
oncall-intro = Practice incidents in your own project. Each one becomes an issue in your repository; you fix it and close it with a commit.
oncall-no-project = Link your project in the Project tab to get incidents.
oncall-go-project = Open the Project tab
# The incident list (M4.5 Task 20).
oncall-give-me = Give me an incident
oncall-how-title = How it works
oncall-how-1 = Lambdaria opens GitHub with the issue filled in and the { $label } label.
oncall-how-2 = You review it and create the issue with your own click.
oncall-how-3 = Fix it and close it with a commit that says “Fixes #n”. With CI green, the incident closes.
oncall-needs = Needs stage { $n }
oncall-state-closed = Resolved
oncall-state-open = Waiting for you · CI red
oncall-state-offered = Offered
oncall-state-locked = Locked until stage { $n }
oncall-open-issue = Open the issue on GitHub
oncall-view-issue = View issue #{ $n }
oncall-empty = Pass stage { $n } to get incidents.
oncall-none-left = No new incident right now. Pass the next stage to unlock more.
oncall-no-catalog = Incidents for this track are still being prepared.
oncall-stale = This list was out of date. Try again.
# Build mode on the profile (M4.5 Task 11): the insignias and the project
# XP on the own profile and on a player card.
insignia-stage = Stage { $n } badge: { $title }
insignia-portfolio = { $track } portfolio badge
insignia-incident = Incident badge: { $title }
insignia-incident-untitled = Incident badge
insignia-unearned = { $name } (not earned yet)
profile-build-xp-short = Project XP: { $xp }
profile-build-repo-hidden = The repository link is hidden.

# Moderation (M9, reference m9-moderation). Task 9: the report dialog, what a
# report is about (one text per `ReportCategory`) and its notes.
mod-cat-title = What is the problem?
mod-cat-harassment = Insults or harassment
mod-cat-hate = Hate or discrimination
mod-cat-sexual = Sexual content
mod-cat-child-safety = Safety of a child or teenager
mod-cat-personal-info = Personal information exposed
mod-cat-spam = Spam or advertising
mod-cat-name = Offensive name
mod-cat-other = Something else
mod-child-emergency = If someone is in danger right now, call your local emergency number.
mod-note-player = Moderators see the latest messages of the room.
mod-report-needs-category = Pick the problem to send.

# The moderation panel (M9 Task 11).
mod-open = Moderation
mod-title = Moderation
# The queue of open reports.
mod-refresh = Refresh
mod-queue-intro = Child safety first, then the oldest.
mod-queue-empty = No reports in the queue.
mod-queue-failed = Could not load the queue.
mod-queue-stale = Could not refresh. The queue may be out of date.
mod-queue-more = Show 30 more
mod-urgent = urgent
mod-open-report = Open
# One report.
mod-report-title = Report { $n }
mod-back = Back to the queue
mod-category = Problem
mod-cat-none = not given
mod-when = When
mod-date-time = { sanction-date } · { $time }
mod-room = Room
mod-room-other = somewhere else
# An island whose name is not known yet.
mod-room-island = Island
mod-details = Details
mod-no-details = The reporter wrote nothing.
mod-context = Saved conversation
mod-no-context = No messages saved.
mod-unknown-author = unnamed or deleted
mod-line-reported = reported
mod-reported = Reported player
mod-deleted-account = deleted account
# `0` is an account made today: "0 days ago" reads badly.
mod-account-age = { $days ->
    [0] Account created today
    [one] Account created { $days } day ago
   *[other] Account created { $days } days ago
}
mod-past = Past sanctions
mod-past-none = No past sanctions.
mod-past-lifted = lifted on { sanction-date }
mod-reporter = Reporter
# How often a moderator found nothing wrong in what this player reported.
mod-reporter-dismissed = { $count ->
    [0] None of their reports dismissed in { $days } days
   *[other] { $count } of their reports dismissed in { $days } days
}
mod-decide = Decide
mod-held = held
mod-report-closed = This report was already decided.
# The decision.
mod-decision-title = Decision on report { $n }
mod-action = What to do
mod-action-dismiss = Dismiss
mod-action-mute = Pause chat
mod-action-ban = Ban
mod-length = For how long
mod-length-1h = 1 hour
mod-length-24h = 24 hours
mod-length-1d = 1 day
mod-length-7d = 7 days
mod-length-30d = 30 days
mod-length-1y = 1 year
mod-rule = Broken rule
mod-message = Message to the player
mod-message-warning = The player will read it. Don’t say who reported.
mod-needs-action = Pick what to do.
mod-needs-length = Pick for how long.
mod-needs-rule = Pick the broken rule.
mod-needs-message = Write the message to the player.
mod-message-too-long = The message is over the limit.
mod-review = Review decision
mod-confirm-title = Confirm decision
mod-confirm-ban = Ban { $name } for { $length }.
mod-confirm-mute = Pause { $name }’s chat for { $length }.
mod-confirm-dismiss = Dismiss the report about { $name }.
mod-confirm-dismiss-gone = Dismiss the report about a deleted account.
mod-confirm = Confirm
# Read aloud while the button shows the blocks.
mod-sending = Sending the decision…
# What the server answered to a decision.
mod-decided = Decision saved.
mod-already-decided = Someone else already decided this report. The queue was updated.
# An earlier try got no answer, so the decision may be this player's own.
mod-already-decided-maybe-you = This report is already decided. Your first try may have worked.
mod-send-failed = No connection. What you wrote is still here.
mod-send-unsure = The server failed, and the decision may have been saved. Send it again to find out.
mod-account-gone = The account was deleted. You can only dismiss.
# Why the server refused a request of the panel (`ModError`).
mod-error-offline = No connection to the server.
mod-error-signed-out = Your session is over. Reload the page to start a new one.
# The same, over what was written: it is only in the memory of the page.
mod-error-signed-out-draft = Your session is over. Copy what you wrote before you reload the page.
mod-error-no-role = You are no longer a moderator.
mod-error-banned = Your account is banned, so you can’t moderate.
mod-error-owner-only = Only an owner of the game can do this.
mod-error-length = You can’t give a sanction this long. Pick another length.
mod-error-own-account = This report is about you. You can only dismiss it.
mod-error-target-owner = This report is about an owner of the game. You can only dismiss it.
mod-error-target-moderator = This report is about a moderator. Only an owner of the game can decide it.
mod-error-not-found = This report no longer exists, or is not for your account.
mod-error-longer-active = This player already has a sanction that ends later. Dismiss, or pick a longer one if your role has it.
mod-error-busy = The server is busy. Try again in a moment.
mod-error-refused = The server did not accept the request. Reload the page.
mod-error-broken = The server failed.

# The history and the team (M9 Task 12).
# The tabs.
mod-tab-queue = Queue
mod-tab-history = History
mod-tab-team = Moderators
mod-tab-appeals = Appeals
# The history: a line is who did it, then one of the `mod-kind-` texts.
mod-history-intro = You see everything moderation did.
mod-history-own = You see what you did.
mod-history-empty = Nothing in the history yet.
mod-history-failed = Could not load the history.
mod-history-stale = Could not refresh. The history may be out of date.
mod-you = You
mod-kind-viewed = opened a report about { $name }
mod-kind-dismissed = dismissed a report about { $name }
mod-kind-name-reset = reset { $name }’s name
mod-kind-muted = paused { $name }’s chat
mod-kind-banned = banned { $name }
# A sanction the server says nothing else about.
mod-kind-sanctioned = sanctioned { $name }
mod-kind-lifted = lifted { $name }’s sanction
mod-kind-added = added { $name } as moderator
mod-kind-removed = removed { $name } as moderator
mod-kind-appeal-kept = kept the decision on { $name }’s appeal
mod-kind-appeal-lifted = lifted the sanction on { $name }’s appeal
# An appeal whose end the entry does not tell.
mod-kind-appeal = decided { $name }’s appeal
mod-kind-held = kept a report about { $name } for the authorities
mod-kind-released = released the kept report about { $name }
mod-until = until { $end }
# Lifting a sanction.
mod-lift = Lift
mod-lift-title = Lift the sanction?
mod-lift-lead-mute = { $name }’s chat pause ends now.
mod-lift-lead-ban = { $name }’s ban ends now.
mod-lift-mute = Chat paused until { $end }.
mod-lift-ban = Banned until { $end }.
mod-lifted = Sanction lifted.
mod-lift-gone = This sanction no longer exists. The account may have been deleted.
mod-lift-own = You can’t lift a sanction of your own.
mod-error-not-yours = You did not give this sanction. Only an owner of the game can lift it.
mod-error-not-active = This sanction is already over or was already lifted.
# Read aloud while the button of a confirmation shows the blocks.
mod-saving = Saving…
# A hold, a release, a lift or a change of the team that got no clear answer.
mod-unsure-offline = No connection. The change may have been saved. Try again to find out.
mod-unsure-broken = The server failed, and the change may have been saved. Try again to find out.
# The held reports, for the owner. The first two are on an open report.
mod-hold = Keep for authorities
mod-release = Release for erasing
mod-held-open = Held reports
mod-held-title = Held reports
mod-held-intro = Only you see these. Opening one is recorded in the history.
mod-held-empty = No held reports.
mod-held-load-failed = Could not load the list.
mod-held-stale = Could not refresh. The list may be out of date.
mod-held-dates = Made { $made } · Held { $held }
mod-held-status = Status
mod-held-status-open = not decided
mod-held-status-dismissed = dismissed
mod-held-status-acted = action taken
mod-held-back = Back to held reports
mod-held-name = Name when it was held: { $name }
# To hold a report, and what it does.
mod-hold-title = Hold report { $n }?
mod-hold-lead = It won’t be erased until you release it, even if an account is deleted.
mod-hold-effect = Its content is encrypted, it leaves the queue and only you see it.
mod-hold-gone = The reported account is already deleted. There is no name left to keep.
mod-hold-confirm = Hold
# To release one. The two "deletes" are for a report that a release erases.
mod-release-title = Release report { $n }?
mod-release-lead = It goes back to the usual deletion period and moderators can see it.
mod-release-deletes = Releasing it erases this report, at once or at the next cleanup.
mod-release-deletes-open = Releasing it erases this report, at once or at the next cleanup. To decide it, do so before releasing.
mod-release-now = If the period is over, it goes at the next cleanup (hourly). If the reporter deleted their account, it is erased now.
mod-release-gone = The reported account is deleted: the name { $name } will be lost.
mod-release-final = What is erased can’t be recovered.
mod-release-confirm = Release
# How it went.
mod-held-done = Report { $n } is held.
mod-released-done = Report { $n } was released.
mod-held-already-decided = Someone else already decided this report. The list was updated.
mod-hold-no-key = Can’t hold it: the server has no key set up yet. Nothing changed, and the deletion period keeps running.
mod-hold-cannot-seal = Couldn’t hold it. Nothing changed. Try again.
mod-held-no-key = The server is missing the key to open or release this report. It stays held.
mod-held-cannot-open = This report’s content won’t open. Nothing was erased.
mod-already-held = This report was already held.
mod-already-released = This report was already released. The list was updated.
mod-held-not-found = This report no longer exists. The list was updated.
# The moderators, for the owner.
mod-team-intro = Only add adults you know.
mod-team-login = GitHub username
mod-team-find = Find
mod-team-empty = No moderators yet.
mod-team-failed = Could not load the moderators.
mod-team-stale = Could not refresh. The list may be out of date.
mod-team-needs-login = Type the GitHub username.
mod-team-unknown = Nobody with that username has played.
mod-team-ambiguous = Two accounts in the game have that username. There is no way to tell which one is right.
mod-team-unfinished = This player has not finished creating their account yet.
mod-team-banned = This player is banned and can’t moderate.
mod-team-already = This player is already a moderator.
mod-team-own = That username is yours. You already have this access.
mod-team-owner = This player is an owner of the game and already has this access.
mod-team-add-title = Add { $name }?
mod-team-add-lead = { $name } will be able to read reports, pause chat and ban for up to 30 days.
mod-team-add = Add
mod-team-added = { $name } is now a moderator.
mod-team-since = since { $date }
mod-team-remove = Remove
mod-team-remove-title = Remove { $name }?
mod-team-remove-lead = Their moderation access ends right away.
mod-team-removed = { $name } is no longer a moderator.
mod-team-gone = This player was no longer a moderator.
# The appeals that wait (M9 Task 14), for the owner.
mod-appeals-intro = Only you decide appeals.
mod-appeals-empty = No appeals waiting.
mod-appeals-back = Back to appeals
mod-appeal-sent = Appeal sent on { $date }
mod-appeal-text = What the player wrote
mod-appeal-report = See the report
mod-appeal-keep = Keep
mod-appeal-lift = Lift sanction
mod-appeal-keep-title = Keep the sanction?
mod-appeal-keep-lead = { $name }’s sanction goes on as it is.
mod-appeal-final = The appeal ends here: the player can’t appeal again.
# How it went.
mod-appeal-kept-done = Appeal decided: the sanction stays.
mod-appeal-lifted-done = Appeal decided: the sanction was lifted.
mod-appeal-already = This appeal was already decided. The list was updated.
mod-appeal-already-maybe-you = This appeal is already decided. Your first try may have worked.
mod-appeal-ended = The sanction ended before the decision. There is nothing left to decide.
mod-appeal-gone = This appeal no longer exists. The account may have been deleted.
mod-appeal-own = This appeal is yours. Only another owner can decide it.
mod-appeal-report-gone = The report of this appeal no longer exists.
# A player's own appeal, on the ban screen and in "See why".
sanction-appeal = Appeal
sanction-lifted = Your sanction was lifted.
appeal-title = Appeal the decision
appeal-lead = Say why the decision should change. You can appeal once.
appeal-hint = Your appeal
appeal-send = Send appeal
appeal-sent = Appeal sent on { sanction-date }. Wait for the answer.
# Sent just now: the server has not told the date yet.
appeal-sent-now = Appeal sent. Wait for the answer.
appeal-kept = Appeal reviewed: the decision stands.
appeal-lifted = Appeal reviewed: the sanction was lifted.
# Why an appeal was not sent. What was written stays in the field.
appeal-error-empty = Write your appeal before you send it.
appeal-error-long = Your appeal is over { $max } characters. Make it shorter.
appeal-error-already = You already appealed this decision.
appeal-error-ended = This sanction is already over. There is nothing left to appeal.
appeal-error-gone = This sanction no longer exists.
appeal-error-signed-out = Your session is over and the appeal was not sent. Copy the text, reload the page and sign in again.
appeal-error-busy = The server is busy and the appeal was not sent. Try again in a moment.
appeal-error-refused = The server did not accept the appeal. Copy the text and reload the page.
appeal-error-offline = No connection. We don’t know if the appeal arrived. Your text is still here: try again.
appeal-error-broken = The server failed. We don’t know if the appeal arrived. Your text is still here: try again.
# The reports a player made, in the account menu.
my-reports-open = My reports
my-reports-title = My reports
my-reports-new = { $n } with a new answer
# Read aloud on the account button, which shows a mark.
my-reports-news = There is a new answer to a report of yours.
my-reports-back = Back to the profile
my-reports-intro = Reports you made in the last { $days } days.
# One report: what it was about, or where it was made, and the day.
my-reports-item = { $category } · { $date }
# Its answer was not seen before.
my-reports-new-mark = new
my-reports-state-open = being reviewed
my-reports-state-acted = we took action
my-reports-state-not-acted = no broken rule
my-reports-empty = You made no reports in the last { $days } days.
my-reports-failed = Could not load your reports.
my-reports-banned = Your account is banned, so this list is closed.

# Sanctions (M9 Task 10, reference m9-moderation): what a muted or a banned
# player sees, and the mute of a report that failed (board row 997).
toast-reported-not-muted = Report sent, but { $name } could not be muted.
# The new account's wait is over by this clock, and the server opens the chat.
chat-new-account-soon = You can write here in a moment.
# When a mute or a ban ends, by the player's own clock: "Dec 29 at 14:30", with
# the year when it is not the current one (`$year` is `this` then). `$month` is
# a number.
sanction-end = { sanction-date } { at-time }
# The spaces inside a date are no-break ones (U+00A0), so that it stays on one
# line.
sanction-date = { $month ->
    [1] Jan
    [2] Feb
    [3] Mar
    [4] Apr
    [5] May
    [6] Jun
    [7] Jul
    [8] Aug
    [9] Sep
    [10] Oct
    [11] Nov
   *[12] Dec
} { $year ->
    [this] { $day }
   *[other] { $day }, { $year }
}
sanction-muted = Your chat is paused until { sanction-end }.
# The mute is over by this clock, and the server opens the chat.
sanction-muted-ending = Your chat is back in a moment.
sanction-why = See why
sanction-mute-title = Chat paused
sanction-ban-title = Your account is banned
sanction-ban-lead = For now you can’t play with this account.
sanction-rule = Reason
sanction-message = Message from moderation
sanction-ends = Ends
sanction-local-time = In your device’s time.
sanction-person = A person made this decision.
sanction-terms = Read the terms
sanction-guest = Play as a guest
sanction-back-to-ban = See my ban
# What a banned account may do with its projects, on every track at once.
sanction-hide-projects = Hide project links
sanction-unlink-projects = Unlink my projects
sanction-unlink-title = Unlink your projects?
sanction-unlink-body = This removes the links and the stage results from Lambdaria. The repositories on GitHub are not changed.
sanction-unlink-loss = Your insignias and project XP from all tracks go away.
sanction-projects-hidden = Your project links are hidden.
sanction-projects-unlinked = Your projects were unlinked.
sanction-projects-none = You have no linked project.
sanction-projects-failed = That did not work. Try again.
# The ban is known, but not yet why (`GET /me` failed).
sanction-no-reason = Could not load the reason. Trying again…
# After "Play as guest", while the server has not said who this browser is.
entry-no-answer = The server did not answer. Trying again…
