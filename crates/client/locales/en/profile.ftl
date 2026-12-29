# The texts only the profile shows: the window behind the account button, a
# program of its own. A text here may name one of `main.ftl`; one there cannot
# name one of these, and no key is in two files. The question before the
# account goes, the download and the parts of the look are in `main.ftl`: the
# ban screen and the first sign-in show them too.

account-via-github = via GitHub · @{ $login }

# The groups of `Export` in crates/server/src/privacy.rs: a new one there comes
# here too.
account-export-hint = One file with your account, sign-ins, messages, progress, projects, friends, mutes, blocks, your reports, sanctions and appeals, and what you did as a moderator.
account-undo-mute = Unmute
account-undo-mute-name = Unmute { $name }
account-undo-block = Unblock
account-sign-out = Sign out

profile-tab-you = You
profile-tab-look = Look
profile-tab-safety = Safety
profile-tab-data = Your data
profile-path = Path
profile-path-line = { $track } track · { $a } of { $b } islands
profile-path-failed = Couldn't load your path. Try again later.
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
account-error-list = Couldn't load the list. Try again later.
account-error-unmute = Couldn't unmute this player. Try again.
account-error-unblock = Couldn't unblock this player. Try again.
account-error-sign-out = Couldn't sign out. Try again.

mod-open = Moderation

# The reports a player made, in the account menu.
my-reports-open = My reports
my-reports-title = My reports
my-reports-new = { $n } with a new answer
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

look-save = Save look
look-saving = Saving…
look-saved = Look saved. Everyone in the room sees it.
look-unsaved = Only you see these changes until you save.
look-error-wait = Wait a few seconds before changing again. Your choices are still here.
look-error-network = No connection. Your choices are still here.
look-error-generic = Couldn’t save. Try again.
