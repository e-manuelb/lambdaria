//! What the page and the project panel say to each other, as `panel_link.rs`
//! does for the moderation panel. Plain Rust, tested on the host.
//!
//! The panel makes its own requests and keeps its own drafts. Only what both
//! sides show travels: the account's project screen (the HUD, the profile and
//! the panel must agree on it) and the tracks with exercises (the HUD shows
//! the button for them).
//!
//! The page may have been loaded before a deploy and the panel after it, so
//! three things must stay as they are in every version: the two functions of
//! `bin/project.rs` (`start` and `hear`), the `v` around each message, and
//! that the panel says something ([`ToPage::Ready`]) as it starts.

use lambdaria_shared::Lang;
use lambdaria_shared::build::BuildScreen;
use lambdaria_shared::content::Track;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::envelope::{self, Unread};
use crate::panel_link::IslandName;

/// The version of the messages. It grows when one changes.
pub const VERSION: u32 = 1;

/// What the page tells the panel. Nothing here gives a right: the server
/// checks every request.
// Book ch. 6 (enums): one variant per message, with the data it carries.
// `tag` puts the variant's name in the field `kind` of the JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ToPanel {
    /// Open. It carries all the panel needs to draw itself.
    Open {
        lang: Lang,
        /// Whose panel it is: another account never finds what this one
        /// typed.
        login: String,
        /// The account's own track, shown first.
        mine: Option<Track>,
        islands: Vec<IslandName>,
        screen: BuildScreen,
        /// The tracks with exercises, as far as the page knows.
        benches: Vec<Track>,
    },
    /// Who plays, as the server just told the page.
    Account { login: String },
    /// The names of the islands, which may arrive after the panel opens and
    /// change with the language.
    Islands { islands: Vec<IslandName> },
    /// The player changed the language.
    Lang { lang: Lang },
    /// The page asked the server again, and this is new.
    Screen { screen: BuildScreen },
    /// The same for the tracks with exercises.
    Benches { benches: Vec<Track> },
    /// Escape was pressed: one step back.
    Escape,
    /// Close, whatever is on the screen. What was typed stays.
    Close,
}

/// What the panel tells the page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ToPage {
    /// It is loaded and listens: the page may send `Open`.
    Ready,
    /// It is gone from the screen: the page takes the focus back.
    Closed,
    /// An answer of the server changed the project screen.
    Screen { screen: BuildScreen },
    /// A list of exercises arrived, and these are the tracks that have one.
    Benches { benches: Vec<Track> },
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
    use lambdaria_shared::content::IslandRef;
    use serde_json::{Value, json};

    use super::*;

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

    fn screen() -> BuildScreen {
        BuildScreen {
            available_tracks: vec![Track::Rust],
            ..BuildScreen::default()
        }
    }

    #[test]
    fn what_the_page_says_travels() {
        let islands = vec![IslandName {
            island: IslandRef::new(Track::Python, "python-basics").unwrap(),
            name: "Primeiros passos".into(),
        }];
        let named = json!([{ "island": "python/python-basics", "name": "Primeiros passos" }]);
        for (mine, id) in [(None, Value::Null), (Some(Track::Java), json!("java"))] {
            travels(
                ToPanel::Open {
                    lang: Lang::Pt,
                    login: "ana".into(),
                    mine,
                    islands: islands.clone(),
                    screen: screen(),
                    benches: vec![Track::Python],
                },
                json!({
                    "kind": "open", "lang": "pt", "login": "ana", "mine": id,
                    "islands": named, "screen": { "available_tracks": ["rust"] },
                    "benches": ["python"],
                }),
            );
        }
        let login = "ana".to_string();
        travels(
            ToPanel::Account { login },
            json!({ "kind": "account", "login": "ana" }),
        );
        travels(
            ToPanel::Islands { islands },
            json!({ "kind": "islands", "islands": named }),
        );
        travels(
            ToPanel::Lang { lang: Lang::En },
            json!({ "kind": "lang", "lang": "en" }),
        );
        travels(
            ToPanel::Screen { screen: screen() },
            json!({ "kind": "screen", "screen": { "available_tracks": ["rust"] } }),
        );
        travels(
            ToPanel::Benches {
                benches: vec![Track::Python, Track::Java],
            },
            json!({ "kind": "benches", "benches": ["python", "java"] }),
        );
        travels(ToPanel::Escape, json!({ "kind": "escape" }));
        travels(ToPanel::Close, json!({ "kind": "close" }));
    }

    #[test]
    fn what_the_panel_says_travels() {
        travels(ToPage::Ready, json!({ "kind": "ready" }));
        travels(ToPage::Closed, json!({ "kind": "closed" }));
        travels(
            ToPage::Screen { screen: screen() },
            json!({ "kind": "screen", "screen": { "available_tracks": ["rust"] } }),
        );
        travels(
            ToPage::Benches {
                benches: vec![Track::Python],
            },
            json!({ "kind": "benches", "benches": ["python"] }),
        );
        travels(ToPage::Broken, json!({ "kind": "broken" }));
    }

    #[test]
    fn a_text_that_cannot_be_read_says_why() {
        for text in ["", "{}", "[1]", r#"{"message":{"kind":"ready"}}"#] {
            assert_eq!(read::<ToPage>(text), Err(Unread::Broken), "{text}");
        }
        let newer = VERSION + 1;
        let text = format!(r#"{{"v":{newer},"message":{{"kind":"ready"}}}}"#);
        assert_eq!(read::<ToPage>(&text), Err(Unread::OtherVersion(newer)));
        let text = format!(r#"{{"v":{VERSION},"message":{{"kind":"sing"}}}}"#);
        assert_eq!(read::<ToPage>(&text), Err(Unread::Unknown));
    }
}
