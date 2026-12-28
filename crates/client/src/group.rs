//! The windows of a group as a program of their own (`bin/group.rs`): it draws
//! itself in an element the page keeps for it, and talks to the page with the
//! messages of `group_link.rs`. What it shows is in `ui/group/windows.rs`.
//!
//! It owns no state of a group: [`Signals`] holds what the page last said. The
//! page has the connection and the groups, so nothing is lost when this program
//! is late or stops.
//!
//! The program has its own memory. It shares with the page the HTML document
//! and the styles, and no Rust value.

use std::cell::Cell;
use std::rc::Rc;

use leptos::mount::mount_to;
use leptos::prelude::*;
use web_sys::js_sys::Function;

use crate::group_link::{Face, ToPage, ToPanel, read, write};
use crate::i18n::{self, Lang};
use crate::study::group::View;
use crate::ui::catalog::Drawer;
use crate::ui::group::windows::{Actions, GroupWindows};
use crate::ui::player_card::DrawPortrait;
use crate::{page_talk, ui};

/// The id of the element the page keeps for the panel (`app.rs`).
pub const PLACE_ID: &str = "group";

/// How the ids of the panel's parts start (`ui::parts::set_id_prefix`).
const PART_IDS: &str = "group-ui";

/// What the page changes in the panel.
// Book ch. 4 (ownership): the signals are small `Copy` handles, so the whole
// can be copied out of the `Cell` below and used after it.
#[derive(Clone, Copy)]
struct Signals {
    lang: RwSignal<Lang>,
    /// What the open window shows, or `None` with no window open.
    shows: RwSignal<Option<View>>,
}

// Book ch. 15 (interior mutability): JavaScript calls `open_group` and
// `tell_group` as plain functions, so what they share stands outside of both.
thread_local! {
    static SIGNALS: Cell<Option<Signals>> = const { Cell::new(None) };
    /// The number of the last canvas made for a face.
    static FACES: Cell<u32> = const { Cell::new(0) };
}

/// Puts the panel on the page, closed, and tells the page that it listens.
pub fn open_group(say: Function) {
    i18n::group::use_texts();
    ui::parts::set_id_prefix(PART_IDS);
    let place = page_talk::place(PLACE_ID);
    page_talk::begin(say, write(&ToPage::Broken));
    let mounted = mount_to(place, || {
        // In here, so they belong to the panel's root and live as long.
        let signals = Signals::new();
        SIGNALS.set(Some(signals));
        let actions = Actions {
            press: Callback::new(|press| tell_page(&ToPage::Press { press })),
            draw: drawer(),
        };
        view! { <GroupWindows lang=signals.lang shows=signals.shows actions=actions /> }
    });
    // Book ch. 15 (Drop): dropping this value would take the panel off the
    // page, and it stays until the page is gone.
    mounted.forget();
    // The last thing: the page may answer before this call comes back.
    tell_page(&ToPage::Ready);
}

/// One message from the page. What this version cannot read is left alone:
/// the page finds out from `Ready` that the versions differ.
pub fn tell_group(text: &str) {
    if let Some(signals) = SIGNALS.get()
        && let Ok(message) = read(text)
    {
        signals.hear(message);
    }
}

fn tell_page(message: &ToPage) {
    page_talk::say(&write(message));
}

/// Has the page draw each face: only its program has the code of the sprites.
fn drawer() -> Drawer {
    let draw: DrawPortrait = Rc::new(|canvas, look, (width, height), zoom| {
        let n = FACES.get().wrapping_add(1);
        FACES.set(n);
        let face = Face {
            canvas: format!("group-face-{n}"),
            look: *look,
            width,
            height,
            zoom,
        };
        canvas.set_id(&face.canvas);
        // On the next frame the canvas is on the page, where the other
        // program looks for its id.
        request_animation_frame(move || tell_page(&ToPage::Draw(face)));
    });
    StoredValue::new_local(draw)
}

impl Signals {
    fn new() -> Signals {
        Signals {
            lang: RwSignal::new(Lang::default()),
            shows: RwSignal::new(None),
        }
    }

    fn hear(self, message: ToPanel) {
        // Book ch. 6 (match): every message has its arm, or this does not
        // compile.
        match message {
            ToPanel::Open { lang, view } => {
                self.lang.set(lang);
                self.shows.set(Some(view));
            }
            // Only `Open` opens a window.
            ToPanel::View { view } => {
                if self.shows.with_untracked(Option::is_some) {
                    self.shows.set(Some(view));
                }
            }
            ToPanel::Lang { lang } => self.lang.set(lang),
            ToPanel::Close => self.shows.set(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::group::tests::{LIA, RAFA, lobby, view};

    #[test]
    fn the_windows_show_what_the_page_last_said() {
        let owner = Owner::new();
        owner.set();
        let signals = Signals::new();
        let (two, one) = (view(&lobby(&[LIA, RAFA])), view(&lobby(&[LIA])));
        // A change that comes with nothing open opens nothing.
        signals.hear(ToPanel::View { view: two.clone() });
        assert_eq!(signals.shows.get_untracked(), None);

        signals.hear(ToPanel::Open {
            lang: Lang::En,
            view: two.clone(),
        });
        assert_eq!(signals.lang.get_untracked(), Lang::En);
        assert_eq!(signals.shows.get_untracked(), Some(two));
        signals.hear(ToPanel::View { view: one.clone() });
        assert_eq!(signals.shows.get_untracked(), Some(one));
        signals.hear(ToPanel::Lang { lang: Lang::Pt });
        assert_eq!(signals.lang.get_untracked(), Lang::Pt);
        signals.hear(ToPanel::Close);
        assert_eq!(signals.shows.get_untracked(), None);
    }
}
