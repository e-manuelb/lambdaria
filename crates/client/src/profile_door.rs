//! The way into the profile, a program of its own that the page downloads the
//! first time a player opens it. What it shares with the panels' is in
//! `file_door.rs`; here are the account it is for and its messages.
//! `ui/profile_window.rs` does what the door answers: a list of [`Act`]s.

use crate::api::HiddenKind;
use crate::envelope::Unread;
use crate::file_door::{FileDoor, Step, Window};
use crate::profile_link::{ToPage, ToPanel, Why};
use crate::theme::Choice;

/// What the page has to do now, in this order.
// Book ch. 6 (enums): what the door decides is a value, which a test compares
// and the page carries out.
#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    /// What every program that is downloaded later asks for.
    File(Step),
    Send(ToPanel),
    /// The session is over: to the entry screen.
    Leave(Why),
    /// A notice over the game: this player is heard again.
    Undone {
        hidden: HiddenKind,
        name: String,
    },
    /// New colours for the page and the canvas.
    Theme(Choice),
    /// The moderation takes the profile's place.
    Moderation,
    /// The mark on the account button goes.
    ReportsRead,
}

fn acts(steps: Vec<Step>) -> Vec<Act> {
    // Book ch. 6 (enums): `Act::File` is also a function that takes a `Step`.
    steps.into_iter().map(Act::File).collect()
}

/// See the top of this file.
#[derive(Debug, Default)]
pub struct ProfileDoor {
    door: FileDoor,
    /// The account that plays, as last told.
    login: String,
}

impl ProfileDoor {
    pub fn window(&self) -> Window {
        self.door.window()
    }

    /// The account button. `may`: an account plays, not a guest. Nothing else
    /// starts a download.
    pub fn press(&mut self, may: bool, now: f64) -> Vec<Act> {
        if !may {
            return Vec::new();
        }
        acts(self.door.press(now))
    }

    /// "Try again" was pressed.
    pub fn retry(&mut self, now: f64) -> Vec<Act> {
        acts(self.door.retry(now))
    }

    /// The close button, a tap on the veil or Escape on the page's own
    /// window.
    pub fn cancel(&mut self) -> Vec<Act> {
        acts(self.door.cancel())
    }

    /// Escape with one of the two windows open.
    pub fn escape(&mut self) -> Vec<Act> {
        acts(self.door.escape())
    }

    /// The time is `now`: maybe the wait was too long.
    pub fn tick(&mut self, now: f64) {
        self.door.tick(now);
    }

    /// Whether what comes of this try still counts.
    pub fn is_current(&self, load: u32) -> bool {
        self.door.is_current(load)
    }

    /// Try number `load` could not be downloaded or started, or the program
    /// it brought stopped working.
    pub fn broke(&mut self, load: u32) -> Vec<Act> {
        acts(self.door.broke(load))
    }

    /// The program of try number `load` said something.
    pub fn said(&mut self, load: u32, said: Result<ToPage, Unread>) -> Vec<Act> {
        if !self.is_current(load) {
            return Vec::new();
        }
        match said {
            Err(unread) => acts(self.door.unread(load, unread)),
            Ok(ToPage::Ready) => acts(self.door.ready()),
            Ok(ToPage::Closed) => acts(self.door.closed()),
            Ok(ToPage::Leave { why }) => vec![Act::Leave(why)],
            Ok(ToPage::Undone { hidden, name }) => vec![Act::Undone { hidden, name }],
            Ok(ToPage::Theme { choice }) => vec![Act::Theme(choice)],
            Ok(ToPage::Moderation) => self.moderation(),
            Ok(ToPage::ReportsRead) => vec![Act::ReportsRead],
            Ok(ToPage::Broken) => self.broke(load),
        }
    }

    /// "Moderation" was pressed: the profile gives its place, and the focus,
    /// to that panel. A press that comes when it is gone already opens
    /// nothing.
    fn moderation(&mut self) -> Vec<Act> {
        if self.window() != Window::Open {
            return Vec::new();
        }
        let mut acts = self.leave();
        acts.push(Act::Moderation);
        acts
    }

    /// The server told who plays. Another account finds no window open, and
    /// the profile forgets what the one before did.
    pub fn signed_in(&mut self, login: &str) -> Vec<Act> {
        if self.login != login {
            self.login = login.to_string();
            self.door.shut();
        }
        self.tell(ToPanel::Account {
            login: login.to_string(),
        })
    }

    /// Something else has the screen, and the focus: a ban, another tab of
    /// the account, or another window of the game. A request on its way goes
    /// on, also the end of the account.
    pub fn leave(&mut self) -> Vec<Act> {
        self.door.shut();
        self.tell(ToPanel::Close)
    }

    /// Sends a message, if there is a program to read it. One that comes later
    /// learns it all from `Open`.
    pub fn tell(&self, message: ToPanel) -> Vec<Act> {
        if self.door.listens() {
            vec![Act::Send(message)]
        } else {
            Vec::new()
        }
    }

    /// A door with `window` on the screen and nothing behind it
    /// (`?profile=load-wait`).
    #[cfg(debug_assertions)]
    pub fn made_up(window: Window) -> ProfileDoor {
        ProfileDoor {
            door: FileDoor::made_up(window),
            ..ProfileDoor::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::Lang;

    use super::*;
    use crate::file_door::{self, LIMIT_MS};

    /// A door where Ana plays.
    fn door() -> ProfileDoor {
        let mut door = ProfileDoor::default();
        assert_eq!(door.signed_in("ana"), []);
        door
    }

    /// The button pressed at 0, and the file on the way.
    fn waiting() -> ProfileDoor {
        let mut door = door();
        let load = [Act::File(Step::Load(1)), Act::File(Step::Timer)];
        assert_eq!(door.press(true, 0.0), load);
        assert_eq!(door.window(), Window::Waiting { since: 0.0 });
        door
    }

    /// The profile open.
    fn open() -> ProfileDoor {
        let mut door = waiting();
        assert_eq!(door.said(1, Ok(ToPage::Ready)), [Act::File(Step::Open)]);
        assert_eq!(door.window(), Window::Open);
        door
    }

    /// The profile open, then closed by a press.
    fn closed() -> ProfileDoor {
        let mut door = open();
        let focus = [Act::File(Step::FocusBack)];
        assert_eq!(door.said(1, Ok(ToPage::Closed)), focus);
        assert_eq!(door.window(), Window::Shut);
        door
    }

    #[test]
    fn only_a_press_downloads_anything() {
        // A guest has no account button.
        let mut door = door();
        assert_eq!(door.press(false, 0.0), []);
        assert_eq!(door.window(), Window::Shut);
        // Whatever else happens on the page asks for nothing.
        let mut acts = door.signed_in("bia");
        acts.extend(door.retry(0.0));
        acts.extend(door.cancel());
        acts.extend(door.escape());
        acts.extend(door.leave());
        acts.extend(door.tell(ToPanel::Lang { lang: Lang::En }));
        door.tick(1e9);
        assert_eq!(acts, []);
        assert_eq!(door.window(), Window::Shut);
        // The press of a player who may does.
        assert!(door.press(true, 0.0).contains(&Act::File(Step::Load(1))));
    }

    #[test]
    fn a_second_press_does_nothing() {
        for mut door in [waiting(), open()] {
            let before = door.window();
            assert_eq!(door.press(true, 5.0), []);
            assert_eq!(door.window(), before);
        }
    }

    #[test]
    fn a_loaded_profile_opens_at_once() {
        let mut door = closed();
        assert_eq!(door.press(true, 9.0), [Act::File(Step::Open)]);
        assert_eq!(door.window(), Window::Open);
    }

    #[test]
    fn a_file_that_comes_after_the_close_opens_nothing() {
        let mut door = waiting();
        assert_eq!(door.escape(), [Act::File(Step::FocusBack)]);
        assert_eq!(door.window(), Window::Shut);
        assert_eq!(door.said(1, Ok(ToPage::Ready)), []);
        assert_eq!(door.window(), Window::Shut);
        // It was not downloaded in vain.
        assert_eq!(door.press(true, 9.0), [Act::File(Step::Open)]);
    }

    #[test]
    fn a_press_after_the_close_waits_for_the_same_file() {
        let mut door = waiting();
        door.cancel();
        assert_eq!(door.press(true, 7.0), [Act::File(Step::Timer)]);
        assert_eq!(door.window(), Window::Waiting { since: 7.0 });
        // The timer of the first wait.
        door.tick(LIMIT_MS);
        assert_eq!(door.window(), Window::Waiting { since: 7.0 });
    }

    #[test]
    fn a_wait_ends_after_thirty_seconds_and_a_retry_downloads_again() {
        let mut door = waiting();
        door.tick(29_999.0);
        assert_eq!(door.window(), Window::Waiting { since: 0.0 });
        door.tick(30_000.0);
        assert_eq!(door.window(), Window::Failed(file_door::Why::Slow));
        let again = [
            Act::File(Step::Load(2)),
            Act::File(Step::Timer),
            Act::File(Step::FocusDialog),
        ];
        assert_eq!(door.retry(31_000.0), again);
        // The first file arrives at last: the second one counts.
        assert!(!door.is_current(1));
        assert_eq!(door.said(1, Ok(ToPage::Ready)), []);
        assert_eq!(door.said(2, Ok(ToPage::Ready)), [Act::File(Step::Open)]);
    }

    #[test]
    fn a_broken_download_or_program_offers_a_retry() {
        let forget = [Act::File(Step::Forget)];
        let mut door = waiting();
        assert_eq!(door.broke(1), forget);
        assert_eq!(door.window(), Window::Failed(file_door::Why::Broken));
        assert!(door.retry(1.0).contains(&Act::File(Step::Load(2))));
        // A panic in an open profile.
        let mut door = open();
        assert_eq!(door.said(1, Ok(ToPage::Broken)), forget);
        assert_eq!(door.window(), Window::Failed(file_door::Why::Broken));
        // In a closed one, nothing comes over the game.
        let mut door = closed();
        assert_eq!(door.broke(1), forget);
        assert_eq!(door.window(), Window::Shut);
        assert!(door.press(true, 1.0).contains(&Act::File(Step::Load(2))));
    }

    #[test]
    fn another_version_asks_for_a_new_page_and_never_tries_again() {
        for unread in [Unread::OtherVersion(2), Unread::Unknown] {
            let mut door = waiting();
            assert_eq!(door.said(1, Err(unread)), [Act::File(Step::Forget)]);
            assert_eq!(door.window(), Window::Failed(file_door::Why::OtherVersion));
            assert_eq!(door.retry(1.0), []);
            door.cancel();
            assert_eq!(door.press(true, 2.0), []);
            assert_eq!(door.window(), Window::Failed(file_door::Why::OtherVersion));
        }
        // One odd message of a program that listens takes nothing away.
        let mut door = open();
        assert_eq!(door.said(1, Err(Unread::Unknown)), []);
        assert_eq!(door.window(), Window::Open);
    }

    #[test]
    fn escape_in_the_profile_is_the_profiles() {
        let mut door = open();
        assert_eq!(door.escape(), [Act::File(Step::Escape)]);
        // The profile says when that closed it: not while a delete is on
        // its way, nor from its question.
        assert_eq!(door.window(), Window::Open);
    }

    #[test]
    fn another_account_finds_no_window() {
        let bia = Act::Send(ToPanel::Account {
            login: "bia".into(),
        });
        let mut door = open();
        assert_eq!(door.signed_in("bia"), [bia]);
        assert_eq!(door.window(), Window::Shut);
        // The profile's "I closed" does not move the focus.
        assert_eq!(door.said(1, Ok(ToPage::Closed)), []);
        let mut door = waiting();
        assert_eq!(door.signed_in("bia"), []);
        assert_eq!(door.window(), Window::Shut);
        // The same account again closes nothing.
        let mut door = open();
        door.signed_in("ana");
        assert_eq!(door.window(), Window::Open);
    }

    /// A ban, another tab of the account, or another window.
    #[test]
    fn what_takes_the_screen_closes_it_and_keeps_the_focus() {
        let mut door = open();
        assert_eq!(door.leave(), [Act::Send(ToPanel::Close)]);
        assert_eq!(door.window(), Window::Shut);
        assert_eq!(door.said(1, Ok(ToPage::Closed)), []);
        let mut door = waiting();
        assert_eq!(door.leave(), []);
        assert_eq!(door.window(), Window::Shut);
        assert_eq!(door.said(1, Ok(ToPage::Ready)), []);
    }

    /// Also from an answer that comes after it closed: an undo, a look saved
    /// with a session that had ended, or an account that is gone.
    #[test]
    fn what_the_profile_did_reaches_the_page() {
        let undone = ToPage::Undone {
            hidden: HiddenKind::Block,
            name: "Duda".into(),
        };
        let notice = Act::Undone {
            hidden: HiddenKind::Block,
            name: "Duda".into(),
        };
        let choice = Choice::Night;
        for mut door in [open(), closed()] {
            let before = door.window();
            for (said, act) in [
                (undone.clone(), notice.clone()),
                (ToPage::Theme { choice }, Act::Theme(choice)),
                (ToPage::ReportsRead, Act::ReportsRead),
                (
                    ToPage::Leave { why: Why::Expired },
                    Act::Leave(Why::Expired),
                ),
            ] {
                assert_eq!(door.said(1, Ok(said)), [act]);
            }
            assert_eq!(door.window(), before);
        }
        // An older try says nothing any more.
        let mut door = open();
        assert_eq!(door.said(0, Ok(undone)), []);
    }

    #[test]
    fn the_moderation_takes_its_place_and_the_focus() {
        let mut door = open();
        let acts = [Act::Send(ToPanel::Close), Act::Moderation];
        assert_eq!(door.said(1, Ok(ToPage::Moderation)), acts);
        assert_eq!(door.window(), Window::Shut);
        // The profile closed by that: the focus stays with the other panel.
        assert_eq!(door.said(1, Ok(ToPage::Closed)), []);
        // A press that was late.
        let mut door = closed();
        assert_eq!(door.said(1, Ok(ToPage::Moderation)), []);
    }
}
