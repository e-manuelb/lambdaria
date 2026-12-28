//! The way into the project panel (Your project, Bench and On call), a second
//! program that the page downloads the first time a player opens it. What it
//! shares with the moderation panel's is in `file_door.rs`; here are the
//! account it is for and its messages. `ui/project_window.rs` does what the
//! door answers: a list of [`Act`]s.

use lambdaria_shared::build::BuildScreen;
use lambdaria_shared::content::Track;

use crate::envelope::Unread;
use crate::file_door::{FileDoor, Step, Window};
use crate::project_link::{ToPage, ToPanel};

/// What the page has to do now, in this order.
// Book ch. 6 (enums): what the door decides is a value, which a test compares
// and the page carries out.
#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    /// What every program that is downloaded later asks for.
    File(Step),
    Send(ToPanel),
    /// The panel has a newer project screen: the HUD and the profile follow.
    Screen(BuildScreen),
    /// The panel knows better which tracks have exercises.
    Benches(Vec<Track>),
}

fn acts(steps: Vec<Step>) -> Vec<Act> {
    // Book ch. 6 (enums): `Act::File` is also a function that takes a `Step`.
    steps.into_iter().map(Act::File).collect()
}

/// See the top of this file.
#[derive(Debug, Default)]
pub struct ProjectDoor {
    door: FileDoor,
    /// The account that plays, as last told.
    login: String,
}

impl ProjectDoor {
    pub fn window(&self) -> Window {
        self.door.window()
    }

    /// The Workshop button or the P key. `may`: the HUD shows the button.
    /// Nothing else starts a download.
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

    /// Try number `load` could not be downloaded or started, or the panel it
    /// brought stopped working.
    pub fn broke(&mut self, load: u32) -> Vec<Act> {
        acts(self.door.broke(load))
    }

    /// The panel of try number `load` said something.
    pub fn said(&mut self, load: u32, said: Result<ToPage, Unread>) -> Vec<Act> {
        if !self.is_current(load) {
            return Vec::new();
        }
        match said {
            Err(unread) => acts(self.door.unread(load, unread)),
            Ok(ToPage::Ready) => acts(self.door.ready()),
            Ok(ToPage::Closed) => acts(self.door.closed()),
            Ok(ToPage::Screen { screen }) => vec![Act::Screen(screen)],
            Ok(ToPage::Benches { benches }) => vec![Act::Benches(benches)],
            Ok(ToPage::Broken) => self.broke(load),
        }
    }

    /// The server told who plays. Another account finds no window open, and
    /// the panel forgets what the one before typed.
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
    /// the account, or another window of the game.
    pub fn leave(&mut self) -> Vec<Act> {
        self.door.shut();
        self.tell(ToPanel::Close)
    }

    /// Sends a message, if there is a panel to read it. One that comes later
    /// learns it all from `Open`.
    pub fn tell(&self, message: ToPanel) -> Vec<Act> {
        if self.door.listens() {
            vec![Act::Send(message)]
        } else {
            Vec::new()
        }
    }

    /// A door with `window` on the screen and nothing behind it
    /// (`?build=load-wait`).
    #[cfg(debug_assertions)]
    pub fn made_up(window: Window) -> ProjectDoor {
        ProjectDoor {
            door: FileDoor::made_up(window),
            ..ProjectDoor::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::Lang;

    use super::*;
    use crate::file_door::{LIMIT_MS, Why};

    /// A door where Ana plays.
    fn door() -> ProjectDoor {
        let mut door = ProjectDoor::default();
        assert_eq!(door.signed_in("ana"), []);
        door
    }

    /// The button pressed at 0, and the file on the way.
    fn waiting() -> ProjectDoor {
        let mut door = door();
        let load = [Act::File(Step::Load(1)), Act::File(Step::Timer)];
        assert_eq!(door.press(true, 0.0), load);
        assert_eq!(door.window(), Window::Waiting { since: 0.0 });
        door
    }

    /// The panel open.
    fn open() -> ProjectDoor {
        let mut door = waiting();
        assert_eq!(door.said(1, Ok(ToPage::Ready)), [Act::File(Step::Open)]);
        assert_eq!(door.window(), Window::Open);
        door
    }

    /// The panel open, then closed by a press.
    fn closed() -> ProjectDoor {
        let mut door = open();
        let focus = [Act::File(Step::FocusBack)];
        assert_eq!(door.said(1, Ok(ToPage::Closed)), focus);
        assert_eq!(door.window(), Window::Shut);
        door
    }

    #[test]
    fn only_a_press_downloads_anything() {
        // A guest, or an account with nothing to show: the HUD has no button.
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
    fn a_loaded_panel_opens_at_once() {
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
        assert_eq!(door.window(), Window::Failed(Why::Slow));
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
    fn a_broken_download_or_panel_offers_a_retry() {
        let forget = [Act::File(Step::Forget)];
        let mut door = waiting();
        assert_eq!(door.broke(1), forget);
        assert_eq!(door.window(), Window::Failed(Why::Broken));
        assert!(door.retry(1.0).contains(&Act::File(Step::Load(2))));
        // A panic in an open panel.
        let mut door = open();
        assert_eq!(door.said(1, Ok(ToPage::Broken)), forget);
        assert_eq!(door.window(), Window::Failed(Why::Broken));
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
            assert_eq!(door.window(), Window::Failed(Why::OtherVersion));
            assert_eq!(door.retry(1.0), []);
            door.cancel();
            assert_eq!(door.press(true, 2.0), []);
            assert_eq!(door.window(), Window::Failed(Why::OtherVersion));
        }
        // One odd message of a panel that listens takes nothing away.
        let mut door = open();
        assert_eq!(door.said(1, Err(Unread::Unknown)), []);
        assert_eq!(door.window(), Window::Open);
    }

    #[test]
    fn escape_in_the_panel_is_the_panels() {
        let mut door = open();
        assert_eq!(door.escape(), [Act::File(Step::Escape)]);
        // The panel says when that closed it.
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
        // The panel's "I closed" does not move the focus.
        assert_eq!(door.said(1, Ok(ToPage::Closed)), []);
        let mut door = waiting();
        assert_eq!(door.signed_in("bia"), []);
        assert_eq!(door.window(), Window::Shut);
        // The same account again closes nothing.
        let mut door = open();
        door.signed_in("ana");
        assert_eq!(door.window(), Window::Open);
    }

    /// A ban, another tab of the account, or a battle that starts.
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

    /// The HUD and the profile follow what the panel learns, even from an
    /// answer that comes after it closed.
    #[test]
    fn the_panels_news_reach_the_page() {
        let screen = BuildScreen {
            available_tracks: vec![Track::Rust],
            ..BuildScreen::default()
        };
        for mut door in [open(), closed()] {
            let said = ToPage::Screen {
                screen: screen.clone(),
            };
            assert_eq!(door.said(1, Ok(said)), [Act::Screen(screen.clone())]);
            let benches = vec![Track::Python];
            let said = ToPage::Benches {
                benches: benches.clone(),
            };
            assert_eq!(door.said(1, Ok(said)), [Act::Benches(benches)]);
        }
        // An older try says nothing any more.
        let mut door = open();
        assert_eq!(door.said(0, Ok(ToPage::Screen { screen })), []);
    }
}
