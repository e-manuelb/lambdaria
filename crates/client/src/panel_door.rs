//! The way into the moderation panel, a second program that the page
//! downloads the first time a moderator opens it. What happens to the file,
//! what stands on the screen meanwhile and who has the focus are decided
//! here, without a browser, so the tests go through every order of things.
//! `app.rs` does what the door answers: a list of [`Act`]s.

use lambdaria_shared::moderation::Role;

use crate::mod_common::may_open;
use crate::panel_link::{PanelNotice, ToPage, ToPanel, Unread};

/// How long the page waits for the panel before it says that it did not load.
pub const LIMIT_MS: f64 = 30_000.0;

/// Who plays, for the rule of who may open the panel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Player {
    pub role: Option<Role>,
    pub guest: bool,
    pub banned: bool,
}

impl Player {
    pub fn may_open(self) -> bool {
        may_open(self.role, self.guest, self.banned)
    }
}

/// The second program.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
enum File {
    /// Never asked for, or the last try broke.
    #[default]
    Missing,
    /// On its way. `slow` once a player waited [`LIMIT_MS`] for it.
    Coming { slow: bool },
    /// Running, and it listens.
    Here,
    /// The server has a newer one, which does not go with this page. Asking
    /// again would bring the same: only a new page helps.
    OtherVersion,
}

/// What stands over the game.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Window {
    #[default]
    Shut,
    /// The page's own window, "Loading…", since this time.
    Waiting { since: f64 },
    /// The page's own window, saying why there is no panel.
    Failed(Why),
    /// The panel's window. The page draws nothing.
    Open,
}

impl Window {
    pub fn is_open(self) -> bool {
        self != Window::Shut
    }

    /// Whether the page draws the window itself.
    pub fn is_the_pages(self) -> bool {
        matches!(self, Window::Waiting { .. } | Window::Failed(_))
    }
}

/// Why there is no panel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Why {
    /// It took too long. It may still come.
    Slow,
    /// It could not be downloaded or started, or it stopped working.
    Broken,
    /// The game was updated since this page was loaded.
    OtherVersion,
}

/// What the page has to do now, in this order.
// Book ch. 6 (enums): what the door decides is a value, which a test compares
// and `app.rs` carries out.
#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    /// Download the panel. The number names this try: what an older one
    /// brings counts no more. From the second on the address must be a new
    /// one, as a browser may remember that an address failed.
    Load(u32),
    /// Ask [`PanelDoor::tick`] when [`LIMIT_MS`] have passed.
    Timer,
    /// Tell the panel to open, with what the page knows now.
    Open,
    Send(ToPanel),
    /// Let go of the panel's program and clear what it drew.
    Forget,
    /// The focus goes to the page's own window.
    FocusDialog,
    /// The focus goes back to the account button.
    FocusAccount,
    Notice(PanelNotice),
    /// The account has no role any more: the entry leaves the menu.
    HideEntry,
    /// Ask the server who plays.
    AskWho,
}

/// See the top of this file.
#[derive(Debug, Default)]
pub struct PanelDoor {
    file: File,
    window: Window,
    /// How many times the file was asked for.
    tries: u32,
    /// A written decision waits in the panel.
    draft: bool,
    /// The account that plays, as last told.
    login: String,
}

impl PanelDoor {
    pub fn window(&self) -> Window {
        self.window
    }

    /// Whether a new page would lose something written in the panel. One that
    /// is open may have a text in it. A closed one keeps what waits for its
    /// report, until the panel said that the role is gone: then it showed the
    /// text, to be copied, and `player` may not open it again.
    pub fn holds_writing(&self, player: Player) -> bool {
        self.window == Window::Open || (self.draft && player.may_open())
    }

    /// The role to go by when the server tells that `login` has `told`, and
    /// `now` is the one so far. With old terms an account has no role, but a
    /// text that waits here keeps it: "Moderation" is the only way back to the
    /// text, and the panel then says why it ends and shows it, to be copied.
    pub fn role_after(
        &self,
        now: Option<Role>,
        login: &str,
        told: Option<Role>,
        old_terms: bool,
    ) -> Option<Role> {
        if old_terms && self.draft && self.login == login {
            now
        } else {
            told
        }
    }

    /// "Moderation" was pressed in the account menu. Nothing else starts a
    /// download.
    pub fn press(&mut self, player: Player, now: f64) -> Vec<Act> {
        // A second press finds the window there.
        if !player.may_open() || self.window.is_open() {
            return Vec::new();
        }
        self.go_in(now)
    }

    /// "Try again" was pressed.
    pub fn retry(&mut self, player: Player, now: f64) -> Vec<Act> {
        if !player.may_open() || !matches!(self.window, Window::Failed(Why::Slow | Why::Broken)) {
            return Vec::new();
        }
        let mut acts = self.go_in(now);
        if self.window.is_the_pages() {
            // The button that had the focus is gone.
            acts.push(Act::FocusDialog);
        }
        acts
    }

    /// Opens the panel, or the window that waits for it.
    fn go_in(&mut self, now: f64) -> Vec<Act> {
        match self.file {
            File::Here => {
                self.window = Window::Open;
                vec![Act::Open]
            }
            File::OtherVersion => {
                self.window = Window::Failed(Why::OtherVersion);
                Vec::new()
            }
            // Closed and opened again: the same download goes on.
            File::Coming { slow: false } => {
                self.window = Window::Waiting { since: now };
                vec![Act::Timer]
            }
            File::Missing | File::Coming { slow: true } => {
                self.tries += 1;
                self.file = File::Coming { slow: false };
                self.window = Window::Waiting { since: now };
                vec![Act::Load(self.tries), Act::Timer]
            }
        }
    }

    /// The close button, a tap on the veil or Escape on the page's own
    /// window. A file on its way still comes, and opens nothing.
    pub fn cancel(&mut self) -> Vec<Act> {
        if !self.window.is_the_pages() {
            return Vec::new();
        }
        self.window = Window::Shut;
        vec![Act::FocusAccount]
    }

    /// Escape with one of the two windows open. In the panel it is one step
    /// back, and the panel says when that closed it.
    pub fn escape(&mut self) -> Vec<Act> {
        match self.window {
            Window::Open => vec![Act::Send(ToPanel::Escape)],
            _ => self.cancel(),
        }
    }

    /// The time is `now`: maybe the wait was too long.
    pub fn tick(&mut self, now: f64) {
        // A timer of an earlier wait finds a younger one, and does nothing.
        if let Window::Waiting { since } = self.window
            && now - since >= LIMIT_MS
        {
            self.window = Window::Failed(Why::Slow);
            self.file = File::Coming { slow: true };
        }
    }

    /// Whether what comes of this try still counts.
    pub fn is_current(&self, load: u32) -> bool {
        load == self.tries && matches!(self.file, File::Coming { .. } | File::Here)
    }

    /// Try number `load` could not be downloaded or started, or the panel it
    /// brought stopped working.
    pub fn broke(&mut self, load: u32) -> Vec<Act> {
        if !self.is_current(load) {
            return Vec::new();
        }
        self.lose(File::Missing, Why::Broken)
    }

    /// There is no panel to talk to: `file` says what is known of it.
    fn lose(&mut self, file: File, why: Why) -> Vec<Act> {
        self.file = file;
        self.draft = false;
        if self.window.is_open() {
            self.window = Window::Failed(why);
        }
        vec![Act::Forget]
    }

    /// The panel of try number `load` said something.
    pub fn said(&mut self, load: u32, said: Result<ToPage, Unread>) -> Vec<Act> {
        if !self.is_current(load) {
            return Vec::new();
        }
        let said = match said {
            Ok(said) => said,
            // It listens already, so it is of this version: a defect of one
            // message does not take the whole panel away.
            Err(_) if self.file == File::Here => return Vec::new(),
            Err(Unread::OtherVersion(_) | Unread::Unknown) => {
                return self.lose(File::OtherVersion, Why::OtherVersion);
            }
            Err(Unread::Broken) => return self.broke(load),
        };
        match said {
            ToPage::Ready => {
                self.file = File::Here;
                match self.window {
                    Window::Waiting { .. } => {
                        self.window = Window::Open;
                        vec![Act::Open]
                    }
                    // Too late, or no longer wanted: nothing opens by itself.
                    _ => Vec::new(),
                }
            }
            // Closed meanwhile: the panel must not stay over the game.
            ToPage::Opened if !self.window.is_open() => vec![Act::Send(ToPanel::Close)],
            ToPage::Opened => Vec::new(),
            ToPage::Closed if self.window == Window::Open => {
                self.window = Window::Shut;
                vec![Act::FocusAccount]
            }
            // The page closed it, and the focus is where it should be.
            ToPage::Closed => Vec::new(),
            ToPage::Notice { notice } => vec![Act::Notice(notice)],
            ToPage::RoleLost | ToPage::SessionLost => vec![Act::HideEntry],
            ToPage::Draft { kept } => {
                self.draft = kept;
                Vec::new()
            }
            ToPage::Broken => self.broke(load),
        }
    }

    /// The server told who plays. Another account finds the panel closed, and
    /// one that lost its role finds no window that waits for it.
    pub fn signed_in(&mut self, login: &str, role: Option<Role>) -> Vec<Act> {
        let other = self.login != login;
        self.login = login.to_string();
        let mut acts = Vec::new();
        if self.window.is_the_pages() && (other || role.is_none()) {
            acts = self.cancel();
        } else if other {
            self.window = Window::Shut;
        }
        acts.extend(self.tell(ToPanel::Account {
            login: login.to_string(),
            role,
        }));
        acts
    }

    /// The player may not open the panel any more, for a ban or a sign-out:
    /// nothing waits for it, over the screen that says so. That screen has
    /// the focus. An open panel hears it from the server and says why itself.
    pub fn barred(&mut self) -> Vec<Act> {
        if self.window.is_the_pages() {
            self.window = Window::Shut;
        }
        Vec::new()
    }

    /// Another tab of the account plays now, and its notice has the focus.
    pub fn taken_over(&mut self) -> Vec<Act> {
        self.window = Window::Shut;
        self.tell(ToPanel::TakenOver)
    }

    /// The account menu opens: a written decision may have its way back.
    pub fn look_again(&self) -> Vec<Act> {
        if self.draft {
            vec![Act::AskWho]
        } else {
            Vec::new()
        }
    }

    /// Sends a message, if there is a panel to read it. One that comes later
    /// learns it all from `Open`.
    pub fn tell(&self, message: ToPanel) -> Vec<Act> {
        if self.file == File::Here {
            vec![Act::Send(message)]
        } else {
            Vec::new()
        }
    }

    /// A door with `window` on the screen and nothing behind it
    /// (`?moderation=load-wait`).
    #[cfg(debug_assertions)]
    pub fn made_up(window: Window) -> PanelDoor {
        PanelDoor {
            window,
            ..PanelDoor::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::Lang;

    use super::*;

    const MODERATOR: Player = Player {
        role: Some(Role::Moderator),
        guest: false,
        banned: false,
    };

    /// A door where Ana, a moderator, plays.
    fn door() -> PanelDoor {
        let mut door = PanelDoor::default();
        assert_eq!(door.signed_in("ana", MODERATOR.role), []);
        door
    }

    /// The panel pressed for at 0, and its file on the way.
    fn waiting() -> PanelDoor {
        let mut door = door();
        assert_eq!(door.press(MODERATOR, 0.0), [Act::Load(1), Act::Timer]);
        assert_eq!(door.window(), Window::Waiting { since: 0.0 });
        door
    }

    /// The panel open.
    fn open() -> PanelDoor {
        let mut door = waiting();
        assert_eq!(door.said(1, Ok(ToPage::Ready)), [Act::Open]);
        assert_eq!(door.said(1, Ok(ToPage::Opened)), []);
        assert_eq!(door.window(), Window::Open);
        door
    }

    /// The panel open, then closed by a press.
    fn closed() -> PanelDoor {
        let mut door = open();
        assert_eq!(door.said(1, Ok(ToPage::Closed)), [Act::FocusAccount]);
        assert_eq!(door.window(), Window::Shut);
        door
    }

    #[test]
    fn only_the_press_of_a_moderator_downloads_anything() {
        for (player, may) in [
            (MODERATOR, true),
            (
                Player {
                    role: Some(Role::Owner),
                    ..MODERATOR
                },
                true,
            ),
            (
                Player {
                    role: None,
                    ..MODERATOR
                },
                false,
            ),
            (
                Player {
                    guest: true,
                    ..MODERATOR
                },
                false,
            ),
            (
                Player {
                    banned: true,
                    ..MODERATOR
                },
                false,
            ),
        ] {
            let mut door = door();
            let acts = door.press(player, 0.0);
            assert_eq!(acts.contains(&Act::Load(1)), may, "{player:?}");
            assert_eq!(door.window().is_open(), may, "{player:?}");
        }
        // Whatever else happens on the page asks for nothing.
        let mut door = door();
        let mut acts = door.signed_in("bia", Some(Role::Owner));
        acts.extend(door.look_again());
        acts.extend(door.retry(MODERATOR, 0.0));
        acts.extend(door.cancel());
        acts.extend(door.escape());
        acts.extend(door.tell(ToPanel::Lang { lang: Lang::En }));
        acts.extend(door.taken_over());
        door.tick(1e9);
        assert_eq!(acts, []);
        assert_eq!(door.window(), Window::Shut);
    }

    #[test]
    fn a_second_press_does_nothing() {
        for mut door in [waiting(), open()] {
            let before = door.window();
            assert_eq!(door.press(MODERATOR, 5.0), []);
            assert_eq!(door.window(), before);
        }
    }

    #[test]
    fn a_loaded_panel_opens_at_once() {
        let mut door = closed();
        assert_eq!(door.press(MODERATOR, 9.0), [Act::Open]);
        assert_eq!(door.window(), Window::Open, "no loading window");
    }

    /// Closing calls the opening off, and the file that comes later opens
    /// nothing.
    #[test]
    fn closing_cancels() {
        for close in [PanelDoor::cancel, PanelDoor::escape] {
            let mut door = waiting();
            assert_eq!(close(&mut door), [Act::FocusAccount]);
            assert_eq!(door.said(1, Ok(ToPage::Ready)), []);
            assert_eq!(door.window(), Window::Shut);
            // It is there for the next press.
            assert_eq!(door.press(MODERATOR, 9.0), [Act::Open]);
        }
        // Failing after that shows nothing either.
        let mut door = waiting();
        door.cancel();
        assert_eq!(door.broke(1), [Act::Forget]);
        assert_eq!(door.window(), Window::Shut);
        assert_eq!(door.press(MODERATOR, 9.0), [Act::Load(2), Act::Timer]);
    }

    #[test]
    fn opened_again_it_waits_for_the_same_file() {
        let mut door = waiting();
        door.cancel();
        assert_eq!(door.press(MODERATOR, 20_000.0), [Act::Timer]);
        // The timer of the first wait.
        door.tick(30_000.0);
        assert_eq!(door.window(), Window::Waiting { since: 20_000.0 });
        assert_eq!(door.said(1, Ok(ToPage::Ready)), [Act::Open]);
    }

    #[test]
    fn it_waits_thirty_seconds() {
        let mut door = waiting();
        door.tick(29_999.0);
        assert_eq!(door.window(), Window::Waiting { since: 0.0 });
        door.tick(30_000.0);
        assert_eq!(door.window(), Window::Failed(Why::Slow));
        // A file that comes after all does not open by itself, but the next
        // try has nothing to wait for.
        assert_eq!(door.said(1, Ok(ToPage::Ready)), []);
        assert_eq!(door.window(), Window::Failed(Why::Slow));
        assert_eq!(door.retry(MODERATOR, 40_000.0), [Act::Open]);
        assert_eq!(door.window(), Window::Open);
    }

    /// Each try is a new download, and what an older one brings counts no
    /// more: there are never two panels.
    #[test]
    fn trying_again_downloads_again() {
        let mut door = waiting();
        assert_eq!(door.broke(1), [Act::Forget]);
        assert_eq!(door.window(), Window::Failed(Why::Broken));
        let again = |n| [Act::Load(n), Act::Timer, Act::FocusDialog];
        assert_eq!(door.retry(MODERATOR, 1.0), again(2));
        assert_eq!(door.window(), Window::Waiting { since: 1.0 });
        assert_eq!(door.retry(MODERATOR, 2.0), [], "one press, one download");
        door.tick(31_000.0);
        assert_eq!(door.window(), Window::Failed(Why::Slow));
        assert_eq!(door.retry(MODERATOR, 40_000.0), again(3));
        assert!(!door.is_current(2) && door.is_current(3));
        assert_eq!(door.said(2, Ok(ToPage::Ready)), []);
        assert_eq!(door.broke(2), []);
        assert_eq!(door.window(), Window::Waiting { since: 40_000.0 });
        assert_eq!(door.said(3, Ok(ToPage::Ready)), [Act::Open]);
        // An account that lost its role meanwhile.
        let mut door = waiting();
        door.broke(1);
        let player = Player {
            role: None,
            ..MODERATOR
        };
        assert_eq!(door.retry(player, 1.0), []);
    }

    /// Another version is told as such and never tried again.
    #[test]
    fn another_version_asks_for_a_new_page() {
        for unread in [Unread::OtherVersion(2), Unread::Unknown] {
            let mut door = waiting();
            assert_eq!(door.said(1, Err(unread)), [Act::Forget]);
            assert_eq!(door.window(), Window::Failed(Why::OtherVersion));
            assert_eq!(door.retry(MODERATOR, 1.0), [], "there is no trying again");
            assert_eq!(door.window(), Window::Failed(Why::OtherVersion));
            // What else this panel says counts no more.
            assert_eq!(door.said(1, Ok(ToPage::Ready)), []);
            assert_eq!(door.cancel(), [Act::FocusAccount]);
            // The next press says the same, with no download.
            assert_eq!(door.press(MODERATOR, 2.0), []);
            assert_eq!(door.window(), Window::Failed(Why::OtherVersion));
        }
        // Found out after the player gave up waiting.
        let mut door = waiting();
        door.tick(30_000.0);
        door.said(1, Err(Unread::OtherVersion(2)));
        assert_eq!(door.window(), Window::Failed(Why::OtherVersion));
        // Not a message at all: that is no version.
        let mut door = waiting();
        assert_eq!(door.said(1, Err(Unread::Broken)), [Act::Forget]);
        assert_eq!(door.window(), Window::Failed(Why::Broken));
        // One of a panel that works is only skipped.
        let mut door = open();
        assert_eq!(door.said(1, Err(Unread::Unknown)), []);
        assert_eq!(door.window(), Window::Open);
    }

    #[test]
    fn a_panel_that_stops_working_can_be_loaded_again() {
        let mut door = open();
        door.said(1, Ok(ToPage::Draft { kept: true }));
        assert_eq!(door.broke(1), [Act::Forget]);
        assert_eq!(door.window(), Window::Failed(Why::Broken));
        assert_eq!(door.look_again(), [], "the draft went with it");
        let again = [Act::Load(2), Act::Timer, Act::FocusDialog];
        assert_eq!(door.retry(MODERATOR, 1.0), again);
        // The panel may be the one that tells, before the page's call to it
        // fails too. The second news changes nothing.
        let mut door = open();
        assert_eq!(door.said(1, Ok(ToPage::Broken)), [Act::Forget]);
        assert_eq!(door.window(), Window::Failed(Why::Broken));
        assert_eq!(door.broke(1), []);
        assert_eq!(door.window(), Window::Failed(Why::Broken));
    }

    #[test]
    fn escape_in_the_panel_is_the_panels() {
        let mut door = open();
        assert_eq!(door.escape(), [Act::Send(ToPanel::Escape)]);
        // It may only have gone one step back.
        assert_eq!(door.window(), Window::Open);
        assert_eq!(door.cancel(), [], "the page has no window to close");
        assert_eq!(door.said(1, Ok(ToPage::Closed)), [Act::FocusAccount]);
    }

    #[test]
    fn another_account_finds_the_panel_closed() {
        let account = |login: &str, role| {
            let login = login.to_string();
            [Act::Send(ToPanel::Account { login, role })]
        };
        let owner = Some(Role::Owner);
        // While it loads: the file is not for the new account to see open.
        let mut door = waiting();
        assert_eq!(door.signed_in("bia", owner), [Act::FocusAccount]);
        assert_eq!(door.window(), Window::Shut);
        assert_eq!(door.said(1, Ok(ToPage::Ready)), []);
        assert_eq!(door.window(), Window::Shut);
        // With it open: it closes itself, and takes no focus back.
        let mut door = open();
        assert_eq!(door.signed_in("bia", owner), account("bia", owner));
        assert_eq!(door.window(), Window::Shut);
        assert_eq!(door.said(1, Ok(ToPage::Closed)), []);
        // The same account again changes nothing.
        let mut door = open();
        let role = MODERATOR.role;
        assert_eq!(door.signed_in("ana", role), account("ana", role));
        assert_eq!(door.window(), Window::Open);
        // Unless it has no role now, and still waits.
        let mut door = waiting();
        assert_eq!(door.signed_in("ana", None), [Act::FocusAccount]);
        assert_eq!(door.window(), Window::Shut);
    }

    /// A ban may come while the file is on its way.
    #[test]
    fn a_banned_player_finds_no_window() {
        let mut door = waiting();
        assert_eq!(door.barred(), [], "the ban screen has the focus");
        assert_eq!(door.window(), Window::Shut);
        assert_eq!(door.said(1, Ok(ToPage::Ready)), []);
        assert_eq!(door.window(), Window::Shut);
        let mut door = waiting();
        door.broke(1);
        door.barred();
        assert_eq!(door.window(), Window::Shut);
        // The panel says itself why it is over.
        let mut door = open();
        assert_eq!(door.barred(), []);
        assert_eq!(door.window(), Window::Open);
    }

    #[test]
    fn another_tab_takes_over() {
        let mut door = waiting();
        assert_eq!(door.taken_over(), [], "and no focus");
        assert_eq!(door.window(), Window::Shut);
        assert_eq!(door.said(1, Ok(ToPage::Ready)), []);
        assert_eq!(door.window(), Window::Shut);
        let mut door = open();
        assert_eq!(door.taken_over(), [Act::Send(ToPanel::TakenOver)]);
        assert_eq!(door.window(), Window::Shut);
        assert_eq!(door.said(1, Ok(ToPage::Closed)), []);
    }

    /// The terms change under an open page, which has to start over.
    #[test]
    fn a_new_page_waits_for_what_is_written() {
        let no_role = Player {
            role: None,
            ..MODERATOR
        };
        assert!(!PanelDoor::default().holds_writing(MODERATOR));
        assert!(!waiting().holds_writing(MODERATOR), "nothing to write in");
        let mut door = open();
        assert!(door.holds_writing(MODERATOR));
        // The panel says that the terms changed and shows the text.
        door.said(1, Ok(ToPage::Draft { kept: true }));
        door.said(1, Ok(ToPage::RoleLost));
        assert!(door.holds_writing(no_role), "still being copied");
        door.said(1, Ok(ToPage::Closed));
        assert!(!door.holds_writing(no_role));
        // Closed with a text that nobody was told to copy.
        assert!(door.holds_writing(MODERATOR));
        door.said(1, Ok(ToPage::Draft { kept: false }));
        assert!(!door.holds_writing(MODERATOR));
    }

    /// The account menu asks who plays, and old terms take the role away.
    #[test]
    fn old_terms_leave_the_way_back_to_a_draft() {
        let role = MODERATOR.role;
        let mut door = closed();
        assert_eq!(door.role_after(role, "ana", None, true), None);
        door.said(1, Ok(ToPage::Draft { kept: true }));
        assert_eq!(door.role_after(role, "ana", None, true), role);
        // The panel said why it ended: the role does not come back.
        assert_eq!(door.role_after(None, "ana", None, true), None);
        // The role is gone for good, or somebody else plays.
        assert_eq!(door.role_after(role, "ana", None, false), None);
        assert_eq!(door.role_after(role, "bia", None, true), None);
    }

    #[test]
    fn a_draft_asks_who_plays() {
        let mut door = closed();
        assert_eq!(door.look_again(), []);
        assert_eq!(door.said(1, Ok(ToPage::Draft { kept: true })), []);
        assert_eq!(door.look_again(), [Act::AskWho]);
        door.said(1, Ok(ToPage::Draft { kept: false }));
        assert_eq!(door.look_again(), []);
    }

    #[test]
    fn what_the_panel_tells_reaches_the_page() {
        let mut door = open();
        let notice = PanelNotice {
            done: true,
            pt: "Silenciada.".into(),
            en: "Muted.".into(),
        };
        let told = ToPage::Notice {
            notice: notice.clone(),
        };
        assert_eq!(door.said(1, Ok(told)), [Act::Notice(notice)]);
        for lost in [ToPage::RoleLost, ToPage::SessionLost] {
            assert_eq!(door.said(1, Ok(lost)), [Act::HideEntry]);
        }
        assert_eq!(door.window(), Window::Open, "it says why itself");
        // One that opens when nobody wants it any more goes at once.
        let mut door = closed();
        let close = [Act::Send(ToPanel::Close)];
        assert_eq!(door.said(1, Ok(ToPage::Opened)), close);
        // The language reaches a panel that is there.
        let lang = ToPanel::Lang { lang: Lang::En };
        assert_eq!(door.tell(lang.clone()), [Act::Send(lang.clone())]);
        assert_eq!(waiting().tell(lang), []);
    }
}
