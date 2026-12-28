//! What the page and the moderation panel say to each other. Plain Rust,
//! tested on the host.
//!
//! The panel is a second program on the same page, with a memory of its own.
//! The two share no signal, only these messages, as JSON text.
//!
//! The page may have been loaded before a deploy and the panel after it, so
//! three things must stay as they are in every version, for an old page to
//! learn from a new panel that the versions differ: the two functions of
//! `bin/moderation.rs` (`start` and `hear`), the `v` of the envelope, and
//! that the panel says something ([`ToPage::Ready`]) as it starts.

use lambdaria_shared::Lang;
use lambdaria_shared::content::{IslandRef, MasterId};
use lambdaria_shared::moderation::Role;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::envelope::{self, Unread};

/// How something went in the panel, for a notice of the page: the finished
/// text, as the page does not have the panel's texts. It comes in both
/// languages, because the player may change theirs while it is on screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelNotice {
    /// Whether it went as asked. It only picks the icon.
    pub done: bool,
    pub pt: String,
    pub en: String,
}

impl PanelNotice {
    pub fn text(&self, lang: Lang) -> &str {
        match lang {
            Lang::Pt => &self.pt,
            Lang::En => &self.en,
        }
    }
}

/// The version of the messages. It grows when one changes. The page and the
/// panel come from the same build, but a page left open across a deploy may
/// load a newer panel, and the two must notice.
pub const VERSION: u32 = 1;

/// What the page tells the panel. Nothing here gives a right: the role only
/// chooses what is drawn, and the server checks every request.
// Book ch. 6 (enums): one variant per message, with the data it carries.
// `tag` puts the variant's name in the field `kind` of the JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ToPanel {
    /// Open on the queue. It carries all the panel needs to draw itself.
    Open {
        lang: Lang,
        /// Whose drafts are shown: another account never finds them.
        login: String,
        role: Role,
        islands: Vec<IslandName>,
        // Book ch. 10 (serde defaults): a page loaded before a deploy does
        // not send the field, and the panel reads it as empty. An older
        // panel skips a field it does not know, so `VERSION` stays.
        #[serde(default)]
        lessons: Vec<LessonName>,
    },
    /// Who plays, as the server just told the page: after a sign-in, or when
    /// a draft waits for the session or the role to come back.
    Account { login: String, role: Option<Role> },
    /// The names of the islands and the titles of the lessons, which may
    /// arrive after the panel opens and change with the language.
    Islands {
        islands: Vec<IslandName>,
        #[serde(default)]
        lessons: Vec<LessonName>,
    },
    /// The player changed the language.
    Lang { lang: Lang },
    /// Escape was pressed: one step back.
    Escape,
    /// Another tab of the account plays now.
    TakenOver,
    /// Close, whatever is on the screen. A draft stays.
    Close,
}

/// The name of an island in the player's language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IslandName {
    pub island: IslandRef,
    pub name: String,
}

/// The title of a master's lesson in the player's language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LessonName {
    pub master: MasterId,
    pub title: String,
}

/// What the panel tells the page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ToPage {
    /// It is loaded and listens: the page may send `Open`.
    Ready,
    /// It is on the screen, over the game.
    Opened,
    /// It is gone from the screen: the page takes the focus back.
    Closed,
    /// Something to show in the page's notices.
    Notice { notice: PanelNotice },
    /// The server said the account has no role any more: the entry of the
    /// menu goes.
    RoleLost,
    /// The server said the session is over.
    SessionLost,
    /// Whether a written decision waits in the panel, open or closed. While
    /// one does, the page keeps the panel and asks who plays before it opens
    /// the menu.
    Draft { kept: bool },
    /// A panic: the program stopped, and hears nothing more.
    Broken,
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
    use lambdaria_shared::content::Track;
    use serde_json::{Value, json};

    use super::*;

    fn notice() -> PanelNotice {
        PanelNotice {
            done: true,
            pt: "Silenciada.".into(),
            en: "Muted.".into(),
        }
    }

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

    #[test]
    fn what_the_page_says_travels() {
        let islands = vec![IslandName {
            island: IslandRef::new(Track::Python, "python-basics").unwrap(),
            name: "Primeiros passos".into(),
        }];
        let named = json!([{ "island": "python/python-basics", "name": "Primeiros passos" }]);
        let lessons = vec![LessonName {
            master: MasterId::new("paper-boats").unwrap(),
            title: "Barcos de papel".into(),
        }];
        let titled = json!([{ "master": "paper-boats", "title": "Barcos de papel" }]);
        travels(
            ToPanel::Open {
                lang: Lang::Pt,
                login: "ana".into(),
                role: Role::Moderator,
                islands: islands.clone(),
                lessons: lessons.clone(),
            },
            json!({
                "kind": "open", "lang": "pt", "login": "ana", "role": "moderator",
                "islands": named, "lessons": titled,
            }),
        );
        for (role, id) in [
            (None, Value::Null),
            (Some(Role::Owner), Value::from("owner")),
        ] {
            let login = "ana".to_string();
            travels(
                ToPanel::Account { login, role },
                json!({ "kind": "account", "login": "ana", "role": id }),
            );
        }
        travels(
            ToPanel::Islands { islands, lessons },
            json!({ "kind": "islands", "islands": named, "lessons": titled }),
        );
        // A page from before the lesson titles were sent.
        let old = json!({ "v": VERSION, "message": { "kind": "islands", "islands": [] } });
        let empty = ToPanel::Islands {
            islands: Vec::new(),
            lessons: Vec::new(),
        };
        assert_eq!(read(&old.to_string()), Ok(empty));
        let old = json!({ "v": VERSION, "message": {
            "kind": "open", "lang": "pt", "login": "ana", "role": "moderator",
            "islands": [],
        } });
        let empty = ToPanel::Open {
            lang: Lang::Pt,
            login: "ana".into(),
            role: Role::Moderator,
            islands: Vec::new(),
            lessons: Vec::new(),
        };
        assert_eq!(read(&old.to_string()), Ok(empty));
        travels(
            ToPanel::Lang { lang: Lang::En },
            json!({ "kind": "lang", "lang": "en" }),
        );
        travels(ToPanel::Escape, json!({ "kind": "escape" }));
        travels(ToPanel::TakenOver, json!({ "kind": "taken_over" }));
        travels(ToPanel::Close, json!({ "kind": "close" }));
    }

    #[test]
    fn what_the_panel_says_travels() {
        travels(ToPage::Ready, json!({ "kind": "ready" }));
        travels(ToPage::Opened, json!({ "kind": "opened" }));
        travels(ToPage::Closed, json!({ "kind": "closed" }));
        travels(
            ToPage::Notice { notice: notice() },
            json!({
                "kind": "notice",
                "notice": { "done": true, "pt": "Silenciada.", "en": "Muted." },
            }),
        );
        travels(ToPage::RoleLost, json!({ "kind": "role_lost" }));
        travels(ToPage::SessionLost, json!({ "kind": "session_lost" }));
        travels(ToPage::Broken, json!({ "kind": "broken" }));
        for kept in [true, false] {
            travels(
                ToPage::Draft { kept },
                json!({ "kind": "draft", "kept": kept }),
            );
        }
    }

    /// A page left open across a deploy may hear a newer panel.
    #[test]
    fn a_message_nobody_knows_is_an_answer() {
        let to_panel = |text: &str| read::<ToPanel>(text);
        for text in [
            "",
            "escape",
            "null",
            "[]",
            "{}",
            r#"{"v":"1"}"#,
            r#"{"v":-1}"#,
        ] {
            assert_eq!(to_panel(text), Err(Unread::Broken), "{text}");
        }
        // The version is what counts, even when the rest looks the same.
        for v in [0, VERSION + 1] {
            let text = json!({ "v": v, "message": { "kind": "escape" } }).to_string();
            assert_eq!(to_panel(&text), Err(Unread::OtherVersion(v)));
            let text = json!({ "v": v, "something": "else" }).to_string();
            assert_eq!(to_panel(&text), Err(Unread::OtherVersion(v)));
        }
        for message in [
            json!(null),
            json!({}),
            json!({ "kind": "dance" }),
            // A message for the other side.
            json!({ "kind": "ready" }),
            // Something missing, or not what it should be.
            json!({ "kind": "lang" }),
            json!({ "kind": "lang", "lang": "fr" }),
            json!({ "kind": "open", "lang": "pt", "login": "ana", "islands": [] }),
            json!({ "kind": "islands", "islands": [{ "island": "nowhere", "name": "" }] }),
        ] {
            let text = json!({ "v": VERSION, "message": message }).to_string();
            assert_eq!(to_panel(&text), Err(Unread::Unknown), "{text}");
        }
        assert_eq!(
            read::<ToPage>(&write(&ToPanel::Escape)),
            Err(Unread::Unknown)
        );
    }

    #[test]
    fn a_notice_is_read_in_the_language_of_the_page() {
        assert_eq!(notice().text(Lang::Pt), "Silenciada.");
        assert_eq!(notice().text(Lang::En), "Muted.");
    }
}
