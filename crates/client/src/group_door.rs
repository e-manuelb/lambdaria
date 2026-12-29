//! The way into the windows of a group, a program that the page downloads
//! the first time one of them opens. What it shares with the other panels'
//! is in `file_door.rs`; here are what the windows show and the messages.
//! `ui/group_window.rs` does what the door answers: a list of [`Act`]s.
//!
//! No button opens these windows from here: `study/group.rs` decides which
//! one is open, and the door follows it ([`GroupDoor::show`]). The group is
//! the page's and the server's, so a file that is late or breaks loses
//! nothing of it: the next one gets the same view.

use lambdaria_shared::Lang;

use crate::envelope::Unread;
use crate::file_door::{FileDoor, Step, Window};
use crate::group_link::{Face, Press, ToPage, ToPanel};
use crate::study::group::{Groups, Notice, View};

/// What the page has to do now, in this order.
// Book ch. 6 (enums): what the door decides is a value, which a test compares
// and the page carries out.
#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    /// What every program that is downloaded later asks for.
    File(Step),
    Send(ToPanel),
    /// The player pressed a button of the open window.
    Press(Press),
    /// The panel made a canvas for a player's picture.
    Draw(Face),
    /// Tell the player what no window said.
    Tell(Notice),
}

/// See the top of this file.
#[derive(Debug, Default)]
pub struct GroupDoor {
    door: FileDoor,
    lang: Lang,
    /// What the open window shows, or `None` with no window open.
    view: Option<View>,
}

impl GroupDoor {
    pub fn window(&self) -> Window {
        self.door.window()
    }

    /// Whether `view` is what is shown already, so [`GroupDoor::show`] has
    /// nothing new to say.
    pub fn shows(&self, view: &Option<View>) -> bool {
        self.view == *view
    }

    /// The groups changed: this is the window to show now. The first one
    /// starts the download, and nothing else does.
    pub fn show(&mut self, view: Option<View>, now: f64) -> Vec<Act> {
        self.view = view;
        let Some(view) = &self.view else {
            let was_open = self.door.window().is_open();
            self.door.shut();
            return if was_open {
                self.tell(ToPanel::Close)
            } else {
                Vec::new()
            };
        };
        match self.door.window() {
            Window::Open => self.tell(ToPanel::View { view: view.clone() }),
            Window::Shut => {
                let steps = self.door.press(now);
                self.acts(steps)
            }
            // The page's own window: `Open` will bring the last view.
            Window::Waiting { .. } | Window::Failed(_) => Vec::new(),
        }
    }

    /// The player changed the language.
    pub fn lang(&mut self, lang: Lang) -> Vec<Act> {
        self.lang = lang;
        self.tell(ToPanel::Lang { lang })
    }

    /// "Try again" was pressed.
    pub fn retry(&mut self, now: f64) -> Vec<Act> {
        let steps = self.door.retry(now);
        self.acts(steps)
    }

    /// The close button, a tap on the veil or Escape on the page's own
    /// window. The group stays, and the button of the list or the sign opens
    /// it again. That window said nothing of a connection that dropped
    /// meanwhile, so it is told now.
    // Book ch. 4 (references): the groups are the page's, and are lent to
    // this for one change.
    pub fn cancel(&mut self, groups: &mut Groups) -> Vec<Act> {
        let steps = self.door.cancel();
        let mut acts = self.acts(steps);
        // Book ch. 13 (iterators): an `Option` is a list of one or none.
        acts.extend(groups.dismiss().map(Act::Tell));
        acts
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
        let steps = self.door.broke(load);
        self.acts(steps)
    }

    /// The panel of try number `load` said something.
    pub fn said(&mut self, load: u32, said: Result<ToPage, Unread>) -> Vec<Act> {
        if !self.is_current(load) {
            return Vec::new();
        }
        match said {
            Err(unread) => {
                let steps = self.door.unread(load, unread);
                self.acts(steps)
            }
            Ok(ToPage::Ready) => {
                let steps = self.door.ready();
                self.acts(steps)
            }
            // A press on a window that the page closed a moment before asks
            // for nothing any more.
            Ok(ToPage::Press(press)) if self.window() == Window::Open => {
                vec![Act::Press(press)]
            }
            Ok(ToPage::Press(_)) => Vec::new(),
            Ok(ToPage::Draw(face)) => vec![Act::Draw(face)],
            Ok(ToPage::Broken) => self.broke(load),
        }
    }

    /// Sends a message, if there is a panel to read it. One that comes later
    /// learns it all from `Open`.
    fn tell(&self, message: ToPanel) -> Vec<Act> {
        if self.door.listens() {
            vec![Act::Send(message)]
        } else {
            Vec::new()
        }
    }

    /// `Open` becomes the message, as the door knows all that is in it.
    // Book ch. 13 (iterators): `filter_map` leaves out what gives `None`.
    fn acts(&self, steps: Vec<Step>) -> Vec<Act> {
        let act = |step| match step {
            Step::Open => {
                let view = self.view.clone()?;
                Some(Act::Send(ToPanel::Open {
                    lang: self.lang,
                    view,
                }))
            }
            step => Some(Act::File(step)),
        };
        steps.into_iter().filter_map(act).collect()
    }

    /// A door with `window` on the screen and nothing behind it
    /// (`?group=load-wait`).
    #[cfg(debug_assertions)]
    pub fn made_up(window: Window) -> GroupDoor {
        GroupDoor {
            door: FileDoor::made_up(window),
            ..GroupDoor::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::protocol::{ClientMsg, ServerMsg};
    use lambdaria_shared::study::GroupRefusal;

    use super::*;
    use crate::file_door::{LIMIT_MS, Why};
    use crate::study::group::Screen;
    use crate::ui::group::tests::{LIA, RAFA, arena, lobby, members};
    use crate::ui::group::view_of;

    /// The door and the groups it follows, as the page has them.
    struct Page {
        door: GroupDoor,
        groups: Groups,
    }

    impl Page {
        /// What the page does after every change of the groups.
        fn follow(&mut self, now: f64) -> Vec<Act> {
            self.door.show(view_of(&self.groups, None), now)
        }

        fn open(&self) -> Act {
            let view = view_of(&self.groups, None).expect("a window is open");
            let lang = self.door.lang;
            Act::Send(ToPanel::Open { lang, view })
        }
    }

    /// The player's lobby came at 0, and the file is on the way.
    fn waiting() -> Page {
        let mut page = Page {
            door: GroupDoor::default(),
            groups: lobby(&[LIA, RAFA]),
        };
        let load = [Act::File(Step::Load(1)), Act::File(Step::Timer)];
        assert_eq!(page.follow(0.0), load);
        assert_eq!(page.door.window(), Window::Waiting { since: 0.0 });
        page
    }

    /// The lobby on the screen.
    fn open() -> Page {
        let mut page = waiting();
        let open = page.open();
        assert_eq!(page.door.said(1, Ok(ToPage::Ready)), [open]);
        assert_eq!(page.door.window(), Window::Open);
        page
    }

    /// Leaves as the lobby's button does, and says what the server gets.
    fn leave(page: &mut Page) -> Option<ClientMsg> {
        let press = Press::Leave;
        let acts = page.door.said(2, Ok(ToPage::Press(press)));
        assert_eq!(acts, [Act::Press(press)]);
        page.groups.leave()
    }

    #[test]
    fn only_a_window_that_opens_downloads_anything() {
        // Signs in the arena and no window: nothing to draw.
        let mut page = Page {
            door: GroupDoor::default(),
            groups: arena(&[(RAFA, 2, true)]),
        };
        let mut acts = page.follow(0.0);
        acts.extend(page.door.lang(Lang::En));
        acts.extend(page.door.retry(0.0));
        acts.extend(page.door.cancel(&mut page.groups));
        page.door.tick(1e9);
        assert_eq!(acts, []);
        assert_eq!(page.door.window(), Window::Shut);
        // Each of the windows does.
        page.groups.show_list();
        assert!(page.follow(1.0).contains(&Act::File(Step::Load(1))));
    }

    #[test]
    fn the_panel_opens_on_the_last_view_and_in_the_last_language() {
        let mut page = waiting();
        assert_eq!(page.door.lang(Lang::En), []);
        page.groups.on_server(&members(&[LIA]));
        assert_eq!(page.follow(5.0), []);
        let open = page.open();
        assert_eq!(
            page.door.said(1, Ok(ToPage::Ready)),
            std::slice::from_ref(&open)
        );
        let Act::Send(ToPanel::Open { lang, view }) = open else {
            panic!("{open:?}");
        };
        assert_eq!(lang, Lang::En);
        assert_eq!(view.lobby.map(|lobby| lobby.members.len()), Some(1));
    }

    #[test]
    fn an_open_panel_hears_of_every_change() {
        let mut page = open();
        assert!(page.door.shows(&view_of(&page.groups, None)));
        page.groups.on_server(&members(&[LIA]));
        assert!(!page.door.shows(&view_of(&page.groups, None)));
        let view = view_of(&page.groups, None).unwrap();
        assert_eq!(page.follow(5.0), [Act::Send(ToPanel::View { view })]);
        let lang = Lang::En;
        assert_eq!(page.door.lang(lang), [Act::Send(ToPanel::Lang { lang })]);
        page.groups.close();
        assert_eq!(page.follow(6.0), [Act::Send(ToPanel::Close)]);
        assert_eq!(page.door.window(), Window::Shut);
        // The same file opens the next one at once.
        assert!(page.groups.show_lobby());
        let open = page.open();
        assert_eq!(page.follow(7.0), [open]);
    }

    #[test]
    fn a_press_counts_only_while_its_window_is_open() {
        let press = Press::Start;
        let said = || Ok(ToPage::Press(press));
        let mut page = open();
        assert_eq!(page.door.said(1, said()), [Act::Press(press)]);
        // Of an older try, or of a window that the page closed.
        assert_eq!(page.door.said(0, said()), []);
        page.groups.close();
        page.follow(1.0);
        assert_eq!(page.door.said(1, said()), []);
    }

    /// Closing the window that waits is not leaving the group.
    #[test]
    fn a_file_that_comes_after_the_close_opens_nothing() {
        let mut page = waiting();
        // Nothing to tell.
        let closed = [Act::File(Step::FocusBack)];
        assert_eq!(page.door.cancel(&mut page.groups), closed);
        assert_eq!(page.follow(1.0), []);
        assert_eq!(page.door.said(1, Ok(ToPage::Ready)), []);
        assert_eq!(page.door.window(), Window::Shut);
        // It was not downloaded in vain, and the group is there.
        assert!(page.groups.show_lobby());
        let open = page.open();
        assert_eq!(page.follow(9.0), [open]);
    }

    #[test]
    fn a_file_that_is_slow_offers_a_retry_with_the_group_still_there() {
        let mut page = waiting();
        page.door.tick(LIMIT_MS - 1.0);
        assert_eq!(page.door.window(), Window::Waiting { since: 0.0 });
        page.door.tick(LIMIT_MS);
        assert_eq!(page.door.window(), Window::Failed(Why::Slow));
        // The groups go on changing behind the window.
        page.groups.on_server(&members(&[RAFA, LIA]));
        assert_eq!(page.follow(LIMIT_MS + 1.0), []);
        let again = [
            Act::File(Step::Load(2)),
            Act::File(Step::Timer),
            Act::File(Step::FocusDialog),
        ];
        assert_eq!(page.door.retry(LIMIT_MS + 2.0), again);
        // The first file arrives at last: the second one counts.
        assert_eq!(page.door.said(1, Ok(ToPage::Ready)), []);
        let open = page.open();
        assert_eq!(page.door.said(2, Ok(ToPage::Ready)), [open]);
        assert_eq!(leave(&mut page), Some(ClientMsg::LeaveGroup));
    }

    #[test]
    fn a_blocked_file_offers_a_retry_and_then_leaving_works() {
        let mut page = waiting();
        assert_eq!(page.door.broke(1), [Act::File(Step::Forget)]);
        assert_eq!(page.door.window(), Window::Failed(Why::Broken));
        assert!(page.door.retry(1.0).contains(&Act::File(Step::Load(2))));
        let open = page.open();
        assert_eq!(page.door.said(2, Ok(ToPage::Ready)), [open]);
        assert_eq!(leave(&mut page), Some(ClientMsg::LeaveGroup));
        assert_eq!(page.follow(2.0), [Act::Send(ToPanel::Close)]);
    }

    /// A panic in the open panel: the page still has the group.
    #[test]
    fn a_panel_that_breaks_comes_back_to_the_same_group() {
        let mut page = open();
        let broken = page.door.said(1, Ok(ToPage::Broken));
        assert_eq!(broken, [Act::File(Step::Forget)]);
        assert_eq!(page.door.window(), Window::Failed(Why::Broken));
        assert!(page.door.retry(1.0).contains(&Act::File(Step::Load(2))));
        let open = page.open();
        assert_eq!(page.door.said(2, Ok(ToPage::Ready)), [open]);
        assert_eq!(leave(&mut page), Some(ClientMsg::LeaveGroup));
    }

    /// Closed after a failure, the next window asks for the file again.
    #[test]
    fn a_failed_window_that_was_closed_tries_again_when_the_group_is_opened() {
        let mut page = waiting();
        page.door.broke(1);
        page.door.cancel(&mut page.groups);
        assert_eq!(page.follow(1.0), []);
        assert!(page.groups.show_lobby());
        assert!(page.follow(2.0).contains(&Act::File(Step::Load(2))));
    }

    #[test]
    fn another_version_asks_for_a_new_page_and_never_tries_again() {
        for unread in [Unread::OtherVersion(2), Unread::Unknown] {
            let mut page = waiting();
            let acts = page.door.said(1, Err(unread));
            assert_eq!(acts, [Act::File(Step::Forget)]);
            assert_eq!(page.door.window(), Window::Failed(Why::OtherVersion));
            assert_eq!(page.door.retry(1.0), []);
            // Closed and opened again, it says the same.
            page.door.cancel(&mut page.groups);
            page.follow(2.0);
            assert!(page.groups.show_lobby());
            assert_eq!(page.follow(3.0), []);
            assert_eq!(page.door.window(), Window::Failed(Why::OtherVersion));
        }
        // One odd message of a panel that listens takes nothing away.
        let mut page = open();
        assert_eq!(page.door.said(1, Err(Unread::Unknown)), []);
        assert_eq!(page.door.window(), Window::Open);
    }

    #[test]
    fn a_connection_lost_while_the_file_loads_is_told_by_the_panel() {
        let mut page = waiting();
        assert_eq!(page.groups.connection_lost(false), None);
        assert_eq!(page.follow(1.0), []);
        let open = page.open();
        assert_eq!(
            page.door.said(1, Ok(ToPage::Ready)),
            std::slice::from_ref(&open)
        );
        let Act::Send(ToPanel::Open { view, .. }) = open else {
            panic!("{open:?}");
        };
        assert!(matches!(view.screen, Screen::Lost(_)));
    }

    /// No window said it yet, so closing the one that waits must not hide
    /// it.
    #[test]
    fn a_connection_lost_while_the_file_loads_is_told_after_a_close_too() {
        let mut page = waiting();
        page.groups.connection_lost(false);
        page.follow(1.0);
        let told = [Act::File(Step::FocusBack), Act::Tell(Notice::Lost)];
        assert_eq!(page.door.cancel(&mut page.groups), told);
        assert_eq!(page.follow(2.0), []);
        assert_eq!(page.door.window(), Window::Shut);
    }

    #[test]
    fn a_group_that_ends_while_the_file_loads_leaves_no_window() {
        let mut page = waiting();
        let reason = GroupRefusal::Removed;
        let notice = page.groups.on_server(&ServerMsg::GroupRefused {
            reason: reason.clone(),
            line: None,
        });
        assert_eq!(notice, Some(Notice::Refused(reason)));
        assert_eq!(page.follow(1.0), []);
        assert_eq!(page.door.window(), Window::Shut);
        // The file comes late and opens nothing.
        assert_eq!(page.door.said(1, Ok(ToPage::Ready)), []);
        assert_eq!(page.door.window(), Window::Shut);
    }

    #[test]
    fn the_page_draws_the_pictures_of_the_panel() {
        let face = Face {
            canvas: "group-face-1".into(),
            look: crate::ui::group::tests::look(),
            width: 32,
            height: 48,
            zoom: 1,
        };
        let mut page = open();
        let said = page.door.said(1, Ok(ToPage::Draw(face.clone())));
        assert_eq!(said, [Act::Draw(face)]);
    }
}
