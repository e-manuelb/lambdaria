# M9 moderation: manual test script

The moderation panel (M9 Tasks 11 and 12): the queue of reports, one report and
the decision, the history, the moderators and the held reports. Run it on this machine with three
dev users.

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

Only for P23 to P32. The key is a secret, also on a test machine: make one for
the run and keep it out of files and notes. In the shell that starts the server,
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
- [ ] **P6 The form.** "Dismiss" asks for nothing else. "Pause chat" offers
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

- [ ] **P12 The tabs.** Alice has "Queue", "History" and "Moderators"; carla
  has the first two. The arrows, Home and End move between them and the focus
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

Without a server, a debug build shows each screen at
`http://127.0.0.1:8081/?map=plaza&moderation=<state>`; the states are listed at
the top of `crates/client/src/debug.rs`.
