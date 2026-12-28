# The texts only the moderation panel shows (M9 Task 11). A text here may name
# one of `main.ftl`; one there cannot name one of these, and no key is in both.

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
mod-action-reset = Reset the name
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
mod-confirm-reset = Reset { $name }’s name.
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
mod-error-terms = The terms changed. Reload the page and accept them to moderate again.
mod-error-terms-draft = The terms changed. Copy what you wrote before you reload the page.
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
mod-kind-message-hidden = hid a message from { $name }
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
# Hiding the reported message from the players.
mod-hide = Hide message
mod-hide-title = Hide this message?
mod-hide-lead = Other players stop seeing this message.
mod-hide-author = Its author still sees it and is not told.
mod-hide-report = The report keeps its copy and stays as it is.
mod-hide-final = This can’t be undone.
mod-hide-confirm = Hide message
mod-hide-sending = Hiding the message…
mod-hide-hidden = Hidden from other players
mod-hide-gone = This message no longer exists.
mod-hide-no-key = The server is missing the key, so the message can’t be hidden. Nothing changed.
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
# The reports about questions (M9 Task 24), for every moderator.
mod-tab-questions = Questions
mod-questions-intro = Notes about questions, without the sender’s name.
mod-questions-empty = No notes about questions.
mod-questions-count = { $count ->
    [one] { $count } note
   *[other] { $count } notes
}
mod-questions-close = Close note
# Before the id of the track whose variant was shown.
mod-questions-variant = variant
# Where the question was asked.
mod-questions-chapter = Lesson
mod-questions-review = Review
mod-questions-boss = Boss
# The server compares all the questions, not only this one.
mod-questions-changed = The questions changed after this note. The mistake may already be fixed.
mod-questions-unseen = { $count ->
    [one] { $count } more note is not shown here. Closing closes them all.
   *[other] { $count } more notes are not shown here. Closing closes them all.
}
mod-questions-more = There are more notes. Close some to see the next ones.
# How it went.
mod-questions-closed = The notes about that question are closed.
mod-questions-already = That note was already closed. The list was updated.
mod-questions-gone = That note no longer exists. The list was updated.
