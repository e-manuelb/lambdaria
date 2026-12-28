# M9 moderation and privacy: manual test script

The moderation half: the panel (M9 Tasks 11 and 12), with the queue of reports,
one report and the decision, the history, the moderators and the held reports;
then the appeals, of the player and of the owner, and "My reports" (Task 14);
the reset of a name (Task 15); the reports of questions (Task 24); and hiding a
reported message (Task 26B). How to decide a case is in the
[moderation handbook](../moderation.md). The privacy half comes with Task 25.

There are two runs. **On this machine**, P1 to P90, with three dev users, and a
fourth, `dora`, for P40 and P84 to P90: that is everything from "Set up" on.
**On staging**, S1 to S16, with real sign-ins and no access to the database: the last section.

## Set up

Start the database, the server and the client as in steps 1 to 4 of
[m2-accounts-chat.md](m2-accounts-chat.md) (`dev-login` server on port 8080,
client on `http://127.0.0.1:8081/?dev`). Sign in as `alice`, `bob` and
`carla`, each in its own browser profile, and finish the first-login card in
all three. A second tab of the same account closes what the first one shows, so
one profile for each.

### Give `alice` a role

A dev user has a made-up, negative GitHub id. In `psql`:

```sql
SELECT account_id, provider_user_id, login FROM auth_identities;
```

- **Owner:** stop the server and start it again with
  `LAMBDARIA_OWNERS=<provider_user_id of alice>`, minus sign included.
- **Moderator:** without `LAMBDARIA_OWNERS`, run
  `INSERT INTO moderators (account_id) VALUES (<account_id of alice>);`.

For P9, give `carla` the role of moderator too. Then reload their pages: a page
reads the role as it opens.

### Make some reports

As `carla`, open the card of `bob` in the plaza, press "Report", pick a problem
and send it. A report of a chat line also saves the
conversation. To fill more than one page, repeat a row:

```sql
INSERT INTO reports (reporter_id, reported_id, category, room)
SELECT reporter_id, reported_id, category, room
FROM reports, generate_series(1, 35) ORDER BY id LIMIT 35;
```

### Turn on the held reports

Only for P23 to P32 and P87. The key is a secret, also on a test machine: make
one for the run and keep it out of files and notes. In the shell that starts the server,
with `LAMBDARIA_OWNERS` set as above:

```sh
export LAMBDARIA_HOLD_KEYS=$(openssl rand -hex 32)
```

Start the server again from that same shell while the test lasts: a report held
with one key does not open with another. `unset LAMBDARIA_HOLD_KEYS` is the
server without a key.

## Checks

- [ ] **P1 The entry.** Alice's account menu shows "Moderation" on top of the
  "You" tab. Bob's does not, and a guest has no account menu.
- [ ] **P2 The queue.** Child-safety reports come first with the "urgent"
  mark, then the oldest. With more than 30 reports, "Show 30 more" adds the
  next ones, and goes away on the last page.
- [ ] **P3 Refresh.** With two pages shown, press "Refresh": both stay, and no
  report shows twice. Leave the panel open for a minute: the list asks again
  by itself (network tab). With another browser tab in front it does not, and
  it stops when the panel closes.
- [ ] **P4 The states.** Stop the server and press "Refresh": the list stays,
  with a line that says it may be old. Close and open the panel: "Could not
  load the queue", with "Try again". Start the server and press it.
- [ ] **P5 One report.** It shows the problem, the time, the room, the details
  and the conversation, with the reported line marked. A link or a tag in the
  text stays text. "Back to the queue" puts the focus on the same report.
- [ ] **P6 The form.** "Dismiss" asks for nothing else, and "Reset the
  name" only for the message. "Pause chat" offers
  1 hour, 24 hours and 7 days; "Ban" 1, 7 and 30 days, and 1 year only for an
  owner. "Review decision" waits for the length, the rule and the message, and
  the line above it says which one is missing.
- [ ] **P7 The decision.** Pause bob's chat for 1 hour. The confirmation names
  the action, bob and the length. After "Confirm" the report leaves the queue,
  and bob's chat field gives way to the end of the pause; "See why" shows
  the message.
- [ ] **P8 No connection.** Write a ban, open the confirmation, stop the
  server and press "Confirm": the form comes back as it was, with "No
  connection". Start the server and send it again.
- [ ] **P9 Already decided.** Open the same report as alice and as carla.
  Decide it as alice, then as carla: carla reads that someone else decided it,
  in a notice over the panel, and her queue no longer has it.
- [ ] **P10 The role is gone.** As a moderator, delete alice's row from
  `moderators` and press "Refresh": only "You are no longer a moderator"
  shows. Close it: the account menu has no "Moderation".
- [ ] **P11 Keyboard and phone.** Tab reaches every control, the arrows
  change a choice, and Escape goes one step back. On a report with a
  decision already written Escape stays: only "Back to the queue" and the ✕
  leave. At 360×800 and with the phone on its side, the buttons at the bottom
  stay on the screen.

The rest is about the other tabs. Alice is an owner and carla a moderator,
except where a step says otherwise. Bob has no sanction: lift what P7 gave.

- [ ] **P12 The tabs.** Alice has every tab; carla has "Queue", "History" and
  "Questions". The arrows, Home and End move between them and the focus
  stays on the row of tabs. A report and a decision have no tabs. While the
  history is open, the queue is not asked for each minute (network tab).
- [ ] **P13 The history.** Alice reads what everyone did, with names; carla
  only what she did, as "You". The newest is on top. With more than 30 entries,
  "Show 30 more" adds the next ones and none shows twice.
- [ ] **P14 Lift.** As carla, ban bob for 1 day. "Lift" shows on that line, and
  not on others. The confirmation names bob, the ban and its end. Confirm: a
  notice says that it was lifted, the line says when, "Lift" is gone, and bob
  can play again.
- [ ] **P15 Lifted meanwhile.** Ban bob again as carla. Open the confirmation
  as alice and as carla, lift it as alice, then as carla: carla reads that it
  is already over, and her history shows it lifted. A sanction that ended with
  the history open says the same when "Lift" is pressed, and loses its button.
- [ ] **P16 Lift without a connection.** Open the confirmation of an active
  sanction, stop the server and press "Lift": the window stays, and says that
  the change may have been saved. Start the server and press again.
- [ ] **P17 Add a moderator.** As alice, type `BOB` and press "Find": the
  confirmation names bob and nothing is stored yet ("Cancel", and the list is
  the same). Add him: the notice has his name, and he is in the list. After he
  reloads, his menu has "Moderation".
- [ ] **P18 Who can't be added.** Each has its own text, under the field: no
  login, `nobody`, `alice` (her own), `carla` (already a moderator), and a
  banned player. The text goes when the login changes.
- [ ] **P19 Remove a moderator.** "Remove" on bob asks once more, by name.
  Confirm: he leaves the list, and the next thing he does in the panel says
  that he is no longer a moderator. The history has both changes.
- [ ] **P20 The states.** With the server stopped, "History" and "Moderators"
  say that they could not load, with "Try again", and never that they are
  empty. With rows on the screen, they stay and a line says they may be old.
  "Show 30 more" says under the rows that it could not load, and "Try again"
  brings that page once the server is back.
- [ ] **P21 A deleted account.** Delete the account of a player who has
  entries in the history: they read "deleted account", without "Lift".
- [ ] **P22 A decision taken off the screen.** As a moderator, write a ban with
  a message up to the confirmation, delete the row from `moderators` and press
  "Confirm": "You are no longer a moderator". Close it, insert the row again
  and, without a reload, open the account menu: "Moderation" is back, and
  "Decide" on the same report shows what was written. On another report the form
  is empty. "Back to the queue" throws it away, and so does a reload: it is
  only ever in the memory of the page. Write one again and open the game in
  another tab: "Play here" in the first tab, and "Decide" shows it.
- [ ] **P23 Only an owner.** As the owner alice, "Held reports" is beside
  "Refresh" in the queue, also when the queue is empty. As a moderator, carla
  has neither that button nor "Keep for authorities" on a report.
- [ ] **P24 The empty list.** "Held reports" says that there are none.
  "Back to the queue" puts the focus on the button again, and Escape does the
  same.
- [ ] **P25 Hold a report.** On a report, press "Keep for authorities". The
  window has the number of the report; "Cancel" changes nothing. Confirm: the
  queue is back without the report, and a notice has its number. The report is
  in the held list, with both dates and "not decided". Carla does not see it.
- [ ] **P26 One held report.** Open it: the "held" mark, the same content as
  before and the status. "Back to held reports" puts the focus on its row. The
  history has the hold and each time it was opened.
- [ ] **P27 Decide it there.** Press "Decide" and dismiss it. The held list is
  back, the row says "dismissed", and "Decide" is gone from the report.
- [ ] **P28 Release it.** "Release for erasing" asks once more. Confirm: the
  held list is back without it, with a notice.
- [ ] **P29 A release that deletes.** Hold a report of bob and one of carla,
  both made by a fourth dev user, and delete that user's account. Refresh the
  held list, open one and press "Release for erasing": the window warns that
  the release erases it, and that a decision has to come before the release. It
  does not say that moderators will see the report. Cancel, dismiss the report
  and open it again: the warning is still there, without the part about a
  decision, because the reporter's account is gone. A recent report whose
  reporter still has an account has no warning.
- [ ] **P30 No key.** Start the server without `LAMBDARIA_HOLD_KEYS`. Holding
  says that the server has no key and that nothing changed. The held list still
  shows, and opening a report of it says that the key is missing.
- [ ] **P31 The network.** Stop the server with the hold window open and
  confirm: the text says that it is not sure if the change was made, never that
  it was. The same with a release. With the held list open, "Refresh" keeps
  the rows and says that they may be old.
- [ ] **P32 Two owners at once.** Open the same held report in two browsers
  with an owner in each. Release it in one and then in the other: the second
  says why it can't, and its list no longer has the report.

Appeals, "My reports" and the ban screen's downloads (M9 Task 14). Alice is
the owner and bob the player; ban and mute him from the panel as before.

- [ ] **P33 Appeal a ban.** As bob, banned, the main button is "Appeal". The
  form takes the place of the facts and the text field has the focus. "Send
  appeal" on an empty text says so and sends nothing; 501 characters turn the
  counter red (an emoji counts as one) and do not leave either. Write a text
  and send it: the ban screen is back with "Appeal sent on" and the date, and
  the button is gone. Reload: the same. Ban him again, and lift it from the
  history while he writes: within five minutes the form says that the sanction
  is over, his text stays and "Send appeal" does nothing any more. "Cancel"
  enters the game. With the form empty or closed, the game starts by itself.
- [ ] **P34 Appeal a mute.** As bob, muted, open "See why" and press "Appeal".
  Escape goes back to the reason and a second Escape closes the window. Send
  it: the same window shows that it was sent. Mute him again, and lift it from
  the history while he writes: the window stays with his text and says that the
  sanction is over, "Send appeal" does nothing any more, and "Cancel" closes
  it. With the form empty, or on the reason, the window closes by itself.
- [ ] **P35 The text is kept.** Write half an appeal of a mute, close the
  window, walk through a door and open it again: the text is there. Stop the
  server and send: the form says that it is not known if it arrived, and keeps
  the text. Start the server and send again. Reload the page with a text half
  written: it is gone, and the browser's storage has nothing of it.
- [ ] **P36 Two tabs.** Open bob's ban in two tabs with the form open in both.
  Send in one, then in the other: the second says that it was already
  appealed, or shows it as sent, and has no form.
- [ ] **P37 The owner's appeals.** As alice, "Appeals" lists both, in the
  order of the sanctions, each with the message bob got, his text and "See the
  report", which leads back here. Carla, a moderator, has no such tab.
- [ ] **P38 Decide them.** "Keep" and "Lift sanction" ask once more. Keep the
  mute: bob opens "See why" again and reads that the decision stands. Lift the ban: within five
  minutes bob's page enters the game by itself, with "Your sanction was
  lifted." The history of alice has both. An appeal of a sanction that ended
  with the list open can still be pressed: the server's answer says that it is
  over, whatever the clock of alice's computer says.
- [ ] **P39 A mute lifted.** Mute bob again, let him appeal and lift it: his
  chat opens and the same notice shows, without a reload. A mute that ends by
  its time shows no notice. Once more, with "See why" or the profile opened as
  the mute ends: the notice still shows, once.
- [ ] **P40 My reports.** As dora, report bob, and as alice decide the report.
  Reload dora's page: the account button has a mark, and the entry "My
  reports" says how many are new. Open it: the category and the day (the place,
  when a report has no category any more), what dora wrote, "new" on that row
  and "we took action", with no word on the sanction or on who decided. The
  mark on the button is gone, also after a reload; "new" stays on the row until
  the window closes. A dismissed report says "no broken rule" and one not
  decided "being reviewed".
- [ ] **P41 My reports, the rest.** A player with no reports reads that there
  are none. Stop the server and open it: it says that it could not load, with
  "Try again", and the mark stays. Escape goes back to the profile, and a
  second one closes it.
- [ ] **P42 Download my data.** On the ban screen, "Download my data" saves the
  file. Stop the server and press it: the page stays and says why.
  With the network throttled, press it and open the appeal form, or another
  tab of the profile, and come back: the button still waits, and then says how
  it went.
- [ ] **P43 A slow start.** With the network throttled, the first screen says
  that it connects, and does not stay empty.
- [ ] **P44 Small screens.** Do P33, P34 and P40 at 390x844, 360x800, 320 wide
  and in landscape, with the on-screen keyboard open: the field and the
  buttons can be reached, the text scrolls and the buttons stay at the end.

## The reset of a name

Bob has no sanction, and a name that is easy to tell apart.

- [ ] **P50 The reset.** As alice, open a report of bob and choose "Reset the
  name": only the message is asked for, and "Review decision" waits for it.
  Choose "Ban" and then the reset again: the message is still there. The
  confirmation says "Reset bob’s name." After "Confirm" the report leaves the
  queue. In carla's browser bob has a neutral name, an animal and a number, over
  the character and in the chat's next line; bob's page reconnects by itself,
  and his account button follows. The history has the reset, and no old name.
- [ ] **P51 The form.** Reload bob's page: "Choose a new name" opens before the
  game, with the neutral name, the moderator's message and an empty field, which
  has the focus. "Later" starts the game under the neutral name; a reload opens
  the form again.
- [ ] **P52 A name it does not take.** One letter, 17 letters, two spaces in a
  row and "hi!" each have their own text under the field, and "Save name" is
  off. A word of the filter is refused after "Save name", also under the field,
  and the text stays there. All of it in both languages.
- [ ] **P53 No connection.** Write a name, stop the server and press "Save
  name": "Could not reach the server" shows over the buttons and the text
  stays. Start the server and press it again: the game starts under the new
  name, and a reload does not open the form.
- [ ] **P54 A ban meanwhile.** Reset bob's name and leave the form open. As
  alice, ban bob, and then press "Save name" as bob: the ban screen shows, with
  the reason. Lift the ban: the form comes back, with the name that was written
  and no word about the ban.
- [ ] **P55 The data.** With a reset waiting, "Download my data" has its date
  and message in bob's file; after a new name, neither.
- [ ] **P56 Small screens.** Do P51 at 390x844, 360x800, 320 wide and in
  landscape, by day and at night, with a message of 300 characters and with the
  on-screen keyboard open: the text scrolls, and both buttons stay at the end.

## New terms

An account with an older version of the terms plays as a guest until it accepts
(ADR 049). To have one, change it in the local database, never on staging:

```sql
UPDATE accounts SET terms_version = '2000-01-01' WHERE display_name = 'Lia';
```

- [ ] **P57 The screen.** With the page open in the game, run the SQL: nothing
  changes in that page. Reload it: "The terms changed" comes before the game,
  with the summary, both documents and "I have read and accept". Open each
  document and close it: the same screen is there.
- [ ] **P58 Accepting.** Press it twice, fast: one `POST /me/terms`, and the
  game starts with the account's name, friends and progress. The row has the
  current version. A second reload shows no screen.
- [ ] **P59 As a guest.** Run the SQL again, reload and press "Play as a guest":
  the game starts with a guest's name. Finish a chapter. Press "Sign in" in the
  chat: the screen of the terms is back, without GitHub. Accept: that chapter is
  now the account's, and "moved to your account" says so.
- [ ] **P60 Refusals.** On that screen, one at a time: stop the server and
  accept ("Could not reach the server"); start it and accept again, which works.
  With the account's sessions deleted in the database, accept: the entry screen
  says that the session ended. With the account banned meanwhile, the ban screen
  comes. For a page that is old, change `TERMS_VERSION` in a local build of the
  server only: "The terms changed. Reload the page and accept them again."
- [ ] **P61 The two rights.** On the screen, "Download my data" gives the file,
  and "Delete my account" asks first; Escape and "Cancel" come back to the
  screen. Confirm it: the account is gone.
- [ ] **P62 The order.** Give one account a ban, old terms and a name reset: the
  ban screen comes first, then the terms, then the form for a new name.
- [ ] **P63 A moderator.** With the panel open and a message written in a
  decision, run the SQL and wait for the panel's own check (up to 60 seconds) or
  confirm the decision: the panel says that the terms changed and shows the
  message, to be copied. Reload: the screen of the terms comes. As a guest there
  is no account menu; once the terms are accepted, the menu has "Moderation"
  again. Once more, but restart the server after the SQL: the page comes back
  and does not load itself again while the panel is open. Wait for the notice,
  copy the message and close the panel: only then the page loads again, with the
  terms. Last, with the panel closed and a text waiting in it (another moderator
  decided the report first): run the SQL, restart the server and open the
  account menu. The page stays, "Moderation" is still there, and the panel shows
  the message. Close it: the page loads again.
- [ ] **P64 The policy.** Signed in, with current terms, set `lambdaria.policy.v1`
  in the browser's local storage to `2000-01-01` and reload: "The privacy policy
  changed." shows once, and "Read" opens it. Reload: nothing. As a guest in a
  new private window: nothing. With old terms as well: only the screen, and no
  notice after accepting.
- [ ] **P65 Small screens and the keyboard.** P57 at 390x844, 360x800, 320 wide
  and in landscape, by day and at night, with a refusal: the text scrolls and
  the buttons stay at the end. With Tab alone, everything is reached in order,
  and a screen reader reads the title first and the refusal once.
- [ ] **P66 What the file has.** In the profile, the line under "Download my
  data" names every group of the file, in both languages.

## The report dialog

- [ ] **P67 Why "Send" is off.** At 390x844, 360x800, 320 wide and in landscape,
  open "Report" on a message: "Pick the problem to send." is over the buttons
  without scrolling, and goes when a problem is picked.
- [ ] **P68 Tab.** With the keyboard alone, open it, before and after a problem
  is picked: Tab and Shift+Tab go round inside the dialog. Click a notice above
  it and press Tab: the focus is back in the dialog.
- [ ] **P69 The line is gone.** Send it from the keyboard with "Also mute"
  ticked: the lines go, and the focus is in the chat's field, or on the button
  in its place. Without "Also mute", it is on the line's button.

## The panel's own file

The panel is downloaded the first time a moderator opens it. Keep the network
tab open, filtered by `/moderation/`.

- [ ] **P45 Who downloads it.** A guest, and a player without a role, enter,
  open every menu and "My reports": no request. A moderator does the same
  without opening the panel: no request. "Moderation" then asks for
  `moderation.js` and `moderation_bg.wasm`, once; closed and opened again, it
  asks for neither.
- [ ] **P46 On its way.** With the network throttled, press "Moderation": the
  window is there at once with "Loading…", and the keys do not move the
  player. When the panel comes it takes its place and has the focus. Closed
  before that (the close button, Escape, a tap outside), nothing opens later,
  and the focus is on the account button.
- [ ] **P47 It did not come.** Block `/moderation/*` and press it: "Could not
  load the panel." with "Try again". Allow it again and press the button: both
  files are asked for again, with `?again=2`, and the panel opens. With only
  the `.wasm` blocked, the same. When nothing comes for 30 seconds, the same
  text shows.
- [ ] **P48 One press, one request.** In the panel, one press on "Refresh" or
  on "Confirm" makes one request, and the notice shows over the panel. Change
  the language in the page and open the panel: it follows.
- [ ] **P49 A newer panel.** Load the page, raise `VERSION` in
  `crates/client/src/panel_link.rs`, build again and open the panel without a
  reload of the page: "The game was updated" with "Reload the page", and no
  "Try again". With a text in the chat's field, one more line says that it
  will be lost. Undo the change after.

Without a server, a debug build shows each screen at
`http://127.0.0.1:8081/?map=plaza&moderation=<state>`; the states are listed at
the top of `crates/client/src/debug.rs`. The appeal of a ban is at
`http://127.0.0.1:8081/?sanction=ban&appeal=<state>`, the form for a new
name at `http://127.0.0.1:8081/?rename=<state>`, and the new terms at
`http://127.0.0.1:8081/?terms=<state>`. The notice of a new policy
(`?map=plaza&notices=policy`) needs the server, and so do the appeal of a mute
(`?sanction=why&appeal=<state>`) and "My reports"
(`?social&account&reports=<state>`), for the plaza.

## Reports of questions

The button under an answered question and the "Questions" tab (Task 24). The
server needs the lessons and their questions. Bob is the player, on the Java
track; carla is a moderator. A player can send 10 reports an hour: to go on
testing, run `DELETE FROM question_reports;`.

- [ ] **P70 Java, a chapter.** As bob, open a chapter of the JVM island and go
  to `quiz.sh`. Before the answer there is no button. Answer wrong: "Report
  this question" shows under the result. "Answer again" takes it away until the
  next answer. Answer right: it is there again, and "Next question" works
  without touching it.
- [ ] **P71 The dialog.** Press the button. Nothing is chosen and "Send note"
  is off until a category is picked. Tab stays inside, the arrows move between
  the categories, and Escape closes only the dialog, with the focus back on the
  button. The text stops at 300 characters, emoji included.
- [ ] **P72 Send.** Pick "Typo", write a line and press "Send note" twice, fast:
  one row in `question_reports`, and the thanks in the button's place. The next
  question has its own button.
- [ ] **P73 Python, a review.** Change bob's track to Python. Review a master of
  "Python fundamentals" that is due and report a question with no text. The
  row says `review`, the master and the question, and `details` is empty. The
  ending screen has no button.
- [ ] **P74 Rust, a boss.** Change the track to Rust and fight the boss of an
  island. An attack has no button, before or after its answer. In the second
  phase it shows with each result, until "Continue", also on the last question
  before the end. With the dialog open the fight waits as it was, the number
  keys do not answer and Escape does not leave the fight.
- [ ] **P75 The core, with a variant.** Still on Rust, answer a question of a
  core master that has a text of its own for Rust, and report it. The row has
  `rust` in `variant`.
- [ ] **P76 A guest.** Answer a question without an account: no button.
- [ ] **P77 Refusals.** Report a question, reload, answer it again and report
  it again: it says that a note was already sent. Reconnect (stop and start the server) with the dialog open:
  the lesson starts over, the dialog keeps the text, and sending it says to
  answer the question again. After 10 reports in an hour, the next one says how
  many minutes to wait. Each text stays in the dialog, and the dialog closes.
- [ ] **P78 No connection.** With the dialog filled in, turn the network off and
  send: it says that the note was not sent or may not have arrived, and keeps
  what was written.
- [ ] **P79 The tab.** As carla, "Questions" has one group for each question,
  variant and language, the oldest first: its ids, how many notes, and for each
  one the category, the text, the place and the date. No name, no text of the
  question and no answer, on the page or in the network tab. Alice sees the
  same.
- [ ] **P80 Close.** "Close note" on a group takes all of it away, with a
  notice. Bob's page still shows the thanks; after he reloads it and answers
  that question again, he can report it again. Open the tab in two profiles, as
  alice and as carla, and close the same group in both: the second says that it
  was already closed. Stop the server and press it: the group stays, with why
  on it, and works after the server is back.
- [ ] **P81 Changed since.** Run `UPDATE question_reports SET quiz_digest =
  'old';` and refresh: each note says that the questions changed after it.
- [ ] **P82 Many.** Fill more than a page and refresh: the end of the list says
  that there are more, and closing some brings the next ones.

  ```sql
  INSERT INTO question_reports
      (account_id, place, source, question, variant, lang, quiz_digest, category)
  SELECT a.id, 'chapter', 'made-up', 'c1-q' || n, '', 'en', 'old', 'typo'
  FROM (SELECT min(id) AS id FROM accounts) a, generate_series(1, 250) n;
  ```
- [ ] **P83 Small screens.** Do P71, P72 and P79 at 390x844, 360x800, 320 wide
  and in landscape, with the on-screen keyboard open, by day and by night: the
  text field and the buttons can be reached and "Send note" stays at the end.

A debug build shows each state without a server at
`http://127.0.0.1:8081/?map=plaza&question=chapter` (or `review`, `boss`), with
`&note=<state>` for the dialog, and the tab at
`http://127.0.0.1:8081/?map=plaza&moderation=questions&role=moderator`; the
states are listed at the top of `crates/client/src/debug.rs`.

## Hiding a message

"Hide message", beside the marked line of a report (Task 26B). Alice is the owner
and carla a moderator; bob writes, dora reports. The guest is a window with no
sign-in, in the plaza. Direct messages have no screen in the game yet.

- [ ] **P84 Hide it.** Bob writes in the plaza; dora and the guest are there, and
  dora reports the line. As carla, open that report, press "Hide message" and
  confirm: with no reload, the line and the bubble go for dora and the guest, and
  stay for bob, who reads no notice. If the chat of one of them was closed, the
  line is no longer counted as unread. The report is still open, with its copy
  and "Hidden from other players".
- [ ] **P85 Who may not.** A report from a player's card has no button. With bob as
  a moderator too, carla is refused in the window and alice is not. For a line of
  alice's, alice is refused. A refusal leaves the line on every screen.
- [ ] **P86 A direct message.** Dora reports one from bob, and carla hides it with the
  button. The rest is read with two WebSocket clients, one for each of them: dora's
  gets `message_hidden` with the place `direct` and bob's gets nothing; asked
  for again, the conversation has the message for bob and not for dora, and it is not
  counted as unread. A line of the room with the same number stays on dora's
  screen.
- [ ] **P87 A held report.** As alice, hold a report and hide its message from "Held
  reports": it works, and the content is the same. For the refusal, use another
  held report: open it, restart the server without `LAMBDARIA_HOLD_KEYS`, and
  with no reload press "Hide message" and confirm. The window says that the key
  is missing, and `hidden_at` stays empty. Then put the key back.
- [ ] **P88 Nothing was deleted.** In `psql`, the message still has its text, with
  `hidden_at` filled. Bob's "Download my data" has the text and nothing about
  hiding. "History" has one line, also after two people hid the same message:
  open the report in two profiles, as alice and as carla, and confirm in both.
- [ ] **P89 Already gone, and no connection.** Delete the message in `psql` and open
  the report: "This message no longer exists." Open another report, stop the
  server and confirm: the window stays, with the error. Start the server and
  press it again: it works.
- [ ] **P90 Small screens and the keyboard.** Do P84 at 390x844, 360x800 and 320
  wide, in PT and EN, in Light and Night. Tab reaches the button. "Cancel" and
  Escape give the focus back to it, and after the message is hidden the focus is
  on "Hidden from other players".

A debug build shows each state without a server at
`http://127.0.0.1:8081/?map=plaza&moderation=hide-report`; the other words that start
with `hide-` are listed at the top of `crates/client/src/debug.rs`.

## On staging

The moderation half on `https://staging.lambdaria.dev` (Task 16, Step 2). Each
line names the checks above that have the details, and is only what a real
sign-in, two networks or a deploy can add. Stopping the server, `psql`, a missing key and
the debug pages stay on the local run.

**Before:** three test accounts whose GitHub ids are in
`STAGING_LOGIN_ALLOWLIST`: the **owner**, also in `STAGING_OWNERS`
([deploy.md](../deploy.md)), the **moderator** and the **player**, each in its
own browser profile. The player and the moderator have a finished profile and
may write in the chat. Write down the SHA under test, and no name, GitHub id or e-mail
of an account. Every text sent is invented. Run it once in English and repeat S4, S6
and S9 in Portuguese and on a phone.

- [ ] **S1 Nobody else gets in.** The player and a guest see no "Moderation". The guest is a
  private window with no sign-in. In each of the two, open `https://api-staging.lambdaria.dev/mod/reports`:
  403 for the player and 401 for the guest, with no report in the answer.
- [ ] **S2 A new moderator** (P12, P17). The owner finds the moderator by
  "GitHub username" and adds them. After a reload the moderator has "Queue",
  "History" and "Questions", and no other tab.
- [ ] **S3 Two reports.** The player writes two lines in the plaza. The moderator
  reports the second as "Spam or advertising", and then the player from their
  card as "Safety of a child or teenager". The dialog of the second shows the
  line about the emergency number.
- [ ] **S4 The queue and a report** (P2, P5). For the owner, the child-safety one is
  first and "urgent". The other has both lines, with the second marked.
- [ ] **S5 Two people, one report** (P9). The owner and the moderator open the spam
  report and both get to "Confirm decision". The moderator confirms "Pause chat"
  for 1 hour; the owner, after, reads that it was already decided.
- [ ] **S6 The pause arrives** (P7). In the player's open chat the field gives way
  to "Your chat is paused until" and the time, with no reload. The same after a
  reload, and in a second tab, where the first one says that it was disconnected. "See why" has the rule, the message and the end.
- [ ] **S7 The pause ends by itself.** At the time shown the chat opens, with no reload.
- [ ] **S8 A restart keeps it.** The moderator reports the player again and pauses their
  chat for 24 hours. Wait for the next deploy of `main`, which restarts the server:
  the pause is still there, with the same end. Do not start a deploy for this; if none comes in 24
  hours, the step did not run, and is done again. Then
  the moderator lifts it in "History", and the chat opens.
- [ ] **S9 A ban and its appeal** (P33, P37, P38). Note the player's level and XP. The
  moderator reports the player again and bans them for 1 day: the open game gives way to the ban
  screen, with the reason and the end. "Play as a guest" works and has no chat.
  "See my ban", under the account button, goes back to the screen, and the player appeals, once. The owner reads
  it and chooses "Lift sanction": within 5 minutes the
  player is back, with the same level and XP.
- [ ] **S10 A name** (P50, P51). The moderator reports the player again, and the owner resets the name. The
  moderator, in the same room, sees the neutral name with no reload. The player
  reloads the page, reads the message and chooses another.
- [ ] **S11 The one who reported** (P40). The moderator's "My reports" says "we took
  action", with no sanction and no name of who decided.
- [ ] **S12 Nobody is given away.** In the player's network tab, no answer of the server
  about the pause, the ban, the reset or the appeal names the reporter or who
  decided.
- [ ] **S13 Hold and release** (P25, P26, P28). Only the owner's report has "Keep for
  authorities". They hold the child-safety report: it leaves the moderator's queue, and
  opens in "Held reports" with the same content. Release it, and dismiss it. If the
  panel says that the server has no key, `STAGING_HOLD_KEYS` is not set: this step
  did not pass.
- [ ] **S14 A question** (P72, P79, P80). The player reports a question; the moderator
  sees the note in "Questions", with no sender, no question text and no answer,
  and closes it.
- [ ] **S15 The access ends** (P19). The owner removes the moderator, who is refused on
  the next click.
- [ ] **S16 A hidden message** (P84). Before S15, while the moderator still has the
  role: they report a line of the player, open the report and hide the message. A
  guest in the room no longer sees it, and the player still does.

**After:** no sanction is active and no report is open or held. The history keeps
the test for at least 1 year, and the reports stay 30 or 90 days, as any other.

| Step | Result | SHA | Note |
|---|---|---|---|
| S1 | not run | | |
| S2 | not run | | |
| S3 | not run | | |
| S4 | not run | | |
| S5 | not run | | |
| S6 | not run | | |
| S7 | not run | | |
| S8 | not run | | |
| S9 | not run | | |
| S10 | not run | | |
| S11 | not run | | |
| S12 | not run | | |
| S13 | not run | | |
| S14 | not run | | |
| S15 | not run | | |
| S16 | not run | | |
