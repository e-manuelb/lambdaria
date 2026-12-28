//! What the page and the program with a group's windows say to each other, as
//! `project_link.rs` does for the project panel. Plain Rust, tested on the
//! host.
//!
//! Who owns what: the page owns all of the state. It has the connection, it
//! keeps the groups (`study/group.rs`) and it decides which window is open.
//! The panel gets a [`View`] of that and draws it, and says which button was
//! pressed ([`Press`]). It asks the server for nothing.
//!
//! The fight of a group (M8 Task 9) comes the same way: what it shows is one
//! more field of [`View`], and its buttons are more variants of [`Press`].
//! Whoever adds one, or changes a type of `study/group/view.rs`, raises
//! [`VERSION`].
//!
//! The page may have been loaded before a deploy and the panel after it, so
//! three things must stay as they are in every version: the two functions of
//! `bin/group.rs` (`start` and `hear`), the `v` around each message, and
//! that the panel says something ([`ToPage::Ready`]) as it starts.

use lambdaria_shared::Lang;
use lambdaria_shared::protocol::{GroupId, Look, PlayerId};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::envelope::{self, Unread};
use crate::study::group::View;

/// The version of the messages. It grows when one changes.
pub const VERSION: u32 = 1;

/// What the page tells the panel.
// Book ch. 6 (enums): one variant per message, with the data it carries.
// `tag` puts the variant's name in the field `kind` of the JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ToPanel {
    /// Open. It carries all the panel needs to draw itself.
    Open { lang: Lang, view: View },
    /// The open window shows this now, whole: a panel never has to put
    /// pieces together.
    View { view: View },
    /// The player changed the language.
    Lang { lang: Lang },
    /// No window about groups is open.
    Close,
}

/// What the panel tells the page.
// Without `tag` the name of the variant goes around its data, as in
// `{"press":"start"}`. With it, `serde` must first keep the whole message
// aside, as `kind` may come last, and the code for that would be in the page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToPage {
    /// It is loaded and listens: the page may send `Open`.
    Ready,
    /// The player pressed something. The page does it, or not: the panel
    /// changes nothing by itself.
    Press(Press),
    /// A canvas waits for a player's picture.
    Draw(Face),
    /// A panic: the program stopped, and hears nothing more.
    Broken,
}

/// The buttons of the windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Press {
    Join(GroupId),
    /// The row of the player's own group.
    ShowSign(GroupId),
    Start,
    Leave,
    /// "Remove" beside a member, which asks first.
    AskRemove(PlayerId),
    /// Yes to that question.
    Remove,
    /// The X, the veil, "Back" and "Cancel".
    Close,
    /// "Chat": the group stays, and the room's chat opens.
    Chat,
}

/// A picture of a player for the page to draw. The code that draws the
/// sprites is large and the page has it already, so the panel only makes the
/// canvas: the two programs share the document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Face {
    /// The id of the canvas.
    pub canvas: String,
    pub look: Look,
    pub width: u32,
    pub height: u32,
    pub zoom: u32,
}

/// Writes a message for the other side.
pub fn write<T: Serialize>(message: &T) -> String {
    envelope::write(VERSION, message)
}

/// Reads a message of the other side: `read::<ToPanel>` in the panel and
/// `read::<ToPage>` in the page.
pub fn read<T: DeserializeOwned>(text: &str) -> Result<T, Unread> {
    envelope::read(VERSION, text)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::ui::group::tests::{CAIO, DUDA, LIA, RAFA, arena, lobby, look, view};

    /// Each message travels as `fields` and comes back the same.
    fn travels<T>(message: T, fields: Value)
    where
        T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let text = write(&message);
        let sent: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(sent, json!({ "v": VERSION, "message": fields }));
        assert_eq!(read(&text), Ok(message));
    }

    /// Every window, as the page writes it, comes back the same.
    #[test]
    fn every_window_travels() {
        let list = {
            let mut groups = arena(&[(RAFA, 2, true), (DUDA, 4, true), (CAIO, 3, false)]);
            groups.show_list();
            groups
        };
        let joining = {
            let mut groups = arena(&[(RAFA, 2, true)]);
            groups.show_sign(GroupId(RAFA.0));
            assert!(groups.join(GroupId(RAFA.0)).is_some());
            groups
        };
        let removing = {
            let mut groups = lobby(&[LIA, DUDA]);
            groups.ask_remove(DUDA);
            groups
        };
        let new_leader = {
            let mut groups = lobby(&[RAFA, LIA]);
            groups.on_server(&crate::ui::group::tests::members(&[LIA]));
            groups
        };
        let lost = {
            let mut groups = lobby(&[LIA, RAFA]);
            groups.connection_lost(false);
            groups
        };
        for groups in [list, joining, removing, new_leader, lost] {
            let view = view(&groups);
            let open = ToPanel::Open {
                lang: Lang::Pt,
                view: view.clone(),
            };
            assert_eq!(read(&write(&open)), Ok(open));
            let now = ToPanel::View { view };
            assert_eq!(read(&write(&now)), Ok(now));
        }
    }

    #[test]
    fn what_the_page_says_travels() {
        let view = View {
            screen: crate::study::group::Screen::List,
            signs: Vec::new(),
            lobby: None,
            asked: None,
            bosses: Vec::new(),
        };
        let fields = json!({
            "screen": "list", "signs": [], "lobby": null, "asked": null, "bosses": [],
        });
        travels(
            ToPanel::Open {
                lang: Lang::Pt,
                view: view.clone(),
            },
            json!({ "kind": "open", "lang": "pt", "view": fields }),
        );
        travels(
            ToPanel::View { view },
            json!({ "kind": "view", "view": fields }),
        );
        travels(
            ToPanel::Lang { lang: Lang::En },
            json!({ "kind": "lang", "lang": "en" }),
        );
        travels(ToPanel::Close, json!({ "kind": "close" }));
    }

    #[test]
    fn what_the_panel_says_travels() {
        travels(ToPage::Ready, json!("ready"));
        for (press, name) in [
            (Press::Join(GroupId(70)), json!({ "join": 70 })),
            (Press::ShowSign(GroupId(70)), json!({ "show_sign": 70 })),
            (Press::Start, json!("start")),
            (Press::Leave, json!("leave")),
            (Press::AskRemove(PlayerId(3)), json!({ "ask_remove": 3 })),
            (Press::Remove, json!("remove")),
            (Press::Close, json!("close")),
            (Press::Chat, json!("chat")),
        ] {
            travels(ToPage::Press(press), json!({ "press": name }));
        }
        let face = Face {
            canvas: "group-face-1".into(),
            look: look(),
            width: 32,
            height: 48,
            zoom: 1,
        };
        travels(
            ToPage::Draw(face),
            json!({ "draw": {
                "canvas": "group-face-1",
                "look": serde_json::to_value(look()).unwrap(),
                "width": 32, "height": 48, "zoom": 1,
            } }),
        );
        travels(ToPage::Broken, json!("broken"));
    }

    #[test]
    fn a_text_that_cannot_be_read_says_why() {
        for text in ["", "{}", "[]", r#"{"message":"ready"}"#] {
            assert_eq!(read::<ToPage>(text), Err(Unread::Broken), "{text}");
        }
        let newer = VERSION + 1;
        let text = format!(r#"{{"v":{newer},"message":"ready"}}"#);
        assert_eq!(read::<ToPage>(&text), Err(Unread::OtherVersion(newer)));
        let text = format!(r#"{{"v":{VERSION},"message":"sing"}}"#);
        assert_eq!(read::<ToPage>(&text), Err(Unread::Unknown));
    }
}
