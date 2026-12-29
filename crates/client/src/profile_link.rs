//! What the page and the profile say to each other, as `project_link.rs`
//! does for the project panel. Plain Rust, tested on the host.
//!
//! The profile makes its own requests: the people hidden, the reports, the
//! look, the download and the end of the account. What travels is what the
//! page has from somewhere else (the room, the project screen, the content),
//! and what only the page can do: its theme also draws the canvas, its
//! notices stand over the game, and it is the one that leaves.
//!
//! The page may have been loaded before a deploy and the profile after it, so
//! three things must stay as they are in every version: the two functions of
//! `bin/profile.rs` (`start` and `hear`), the `v` around each message, and
//! that the profile says something ([`ToPage::Ready`]) as it starts.

use lambdaria_shared::Lang;
use lambdaria_shared::build::BuildProfile;
use lambdaria_shared::protocol::Look;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::api::HiddenKind;
use crate::envelope::{self, Unread};
use crate::panel_link::{IslandName, LessonName};
use crate::theme::Choice;
use crate::ui::catalog::Load;
use crate::ui::profile::Path;

/// The version of the messages. It grows when one changes.
pub const VERSION: u32 = 1;

/// The names of the content that a report may speak of, in the player's
/// language. Empty until the outline is here.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Names {
    pub islands: Vec<IslandName>,
    pub lessons: Vec<LessonName>,
}

/// All the profile needs to draw itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Opening {
    pub lang: Lang,
    /// The display name in the game.
    pub name: String,
    /// The user name at GitHub. It says whose profile it is: another account
    /// never finds what this one did.
    pub login: String,
    /// The colours the player chose.
    pub choice: Choice,
    /// How far the player's track is, or `None` without a track.
    pub path: Option<Load<Path>>,
    /// The account's own build profile, once the page has it.
    pub project: Option<BuildProfile>,
    /// Whether the account has a role in the moderation.
    pub moderates: bool,
    /// How many answers to reports are new.
    pub news: u32,
    /// The saved look, once the room said it.
    pub look: Option<Look>,
    /// The system asks for less motion.
    pub calm: bool,
    pub names: Names,
}

/// What the page tells the profile. Nothing here gives a right: the server
/// checks every request.
// Book ch. 6 (enums): one variant per message, with the data it carries.
// `tag` puts the variant's name in the field `kind` of the JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ToPanel {
    /// Open, on the first tab.
    // Book ch. 15 (`Box<T>`): an enum is as large as its largest variant. In
    // a box the opening is only a pointer, and the other messages stay small.
    Open {
        opening: Box<Opening>,
    },
    /// Who plays, as the server just told the page.
    Account {
        login: String,
    },
    /// The player changed the language.
    Lang {
        lang: Lang,
    },
    /// The answer to [`ToPage::Theme`]: the choice now on the page, and
    /// whether the browser kept it for the next visit.
    Theme {
        choice: Choice,
        kept: bool,
    },
    /// The outline or the progress arrived.
    Path {
        path: Option<Load<Path>>,
    },
    /// The project screen changed.
    Project {
        project: Option<BuildProfile>,
    },
    Moderates {
        moderates: bool,
    },
    News {
        news: u32,
    },
    /// The room said how the player looks.
    Look {
        look: Look,
    },
    Names {
        names: Names,
    },
    /// Escape was pressed: one step back.
    Escape,
    /// Off the screen, whatever is on it. A request on its way goes on.
    Close,
}

/// Why the page has to leave for the entry screen, which says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// The session ended: the server answered 401.
    Expired,
    SignedOut,
    /// "Delete my account" went through.
    Deleted,
}

/// What the profile tells the page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ToPage {
    /// It is loaded and listens: the page may send `Open`.
    Ready,
    /// It is gone from the screen: the page takes the focus back.
    Closed,
    /// The session is over.
    Leave { why: Why },
    /// Somebody is no longer muted or blocked: the page says so.
    Undone { hidden: HiddenKind, name: String },
    /// The player chose these colours.
    Theme { choice: Choice },
    /// "Moderation" was pressed.
    Moderation,
    /// Answers to reports were read.
    ReportsRead,
    /// A panic: the program stopped, and hears nothing more.
    Broken,
}

/// Writes a message for the other side.
pub fn write<T: Serialize>(message: &T) -> String {
    envelope::write(VERSION, message)
}

/// Reads a message of the other side: `read::<ToPanel>` in the profile and
/// `read::<ToPage>` in the page.
pub fn read<T: DeserializeOwned>(text: &str) -> Result<T, Unread> {
    envelope::read(VERSION, text)
}

#[cfg(test)]
pub mod tests {
    use lambdaria_shared::content::{IslandRef, MasterId, Track};
    use serde_json::{Value, json};

    use super::*;

    /// How Ana looks.
    pub const LOOK: Look = Look {
        hair: 1,
        hair_color: 2,
        skin: 3,
        shirt: 4,
        cap: true,
        glasses: false,
        beard: false,
    };

    /// Ana opens her profile, and the page knows nothing else yet.
    pub fn opening(login: &str) -> Opening {
        Opening {
            lang: Lang::Pt,
            name: "Ana".into(),
            login: login.into(),
            choice: Choice::Auto,
            path: None,
            project: None,
            moderates: false,
            news: 0,
            look: None,
            calm: false,
            names: Names::default(),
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

    fn names() -> (Names, Value) {
        let names = Names {
            islands: vec![IslandName {
                island: IslandRef::new(Track::Python, "python-basics").unwrap(),
                name: "Primeiros passos".into(),
            }],
            lessons: vec![LessonName {
                master: MasterId::new("python-variables").unwrap(),
                title: "Variáveis".into(),
            }],
        };
        let sent = json!({
            "islands": [{ "island": "python/python-basics", "name": "Primeiros passos" }],
            "lessons": [{ "master": "python-variables", "title": "Variáveis" }],
        });
        (names, sent)
    }

    fn look() -> Value {
        json!({
            "hair": 1, "hair_color": 2, "skin": 3, "shirt": 4,
            "cap": true, "glasses": false, "beard": false,
        })
    }

    #[test]
    fn an_opening_travels() {
        let first = Box::new(opening("ana"));
        travels(
            ToPanel::Open { opening: first },
            json!({ "kind": "open", "opening": {
                "lang": "pt", "name": "Ana", "login": "ana", "choice": "auto",
                "path": null, "project": null, "moderates": false, "news": 0,
                "look": null, "calm": false, "names": { "islands": [], "lessons": [] },
            }}),
        );
        let (names, named) = names();
        let full = Opening {
            lang: Lang::En,
            choice: Choice::Night,
            path: Some(Load::Ready(Path {
                track: Track::Rust,
                done: 2,
                total: 9,
            })),
            project: Some(BuildProfile {
                project_xp: 40,
                ..BuildProfile::default()
            }),
            moderates: true,
            news: 3,
            look: Some(LOOK),
            calm: true,
            names,
            ..opening("ana")
        };
        travels(
            ToPanel::Open {
                opening: Box::new(full),
            },
            json!({ "kind": "open", "opening": {
                "lang": "en", "name": "Ana", "login": "ana", "choice": "night",
                "path": { "ready": { "track": "rust", "done": 2, "total": 9 } },
                "project": { "project_xp": 40 }, "moderates": true, "news": 3,
                "look": look(), "calm": true, "names": named,
            }}),
        );
    }

    #[test]
    fn what_the_page_says_travels() {
        let login = "ana".to_string();
        travels(
            ToPanel::Account { login },
            json!({ "kind": "account", "login": "ana" }),
        );
        travels(
            ToPanel::Lang { lang: Lang::En },
            json!({ "kind": "lang", "lang": "en" }),
        );
        travels(
            ToPanel::Theme {
                choice: Choice::Light,
                kept: false,
            },
            json!({ "kind": "theme", "choice": "light", "kept": false }),
        );
        for (path, sent) in [
            (None, Value::Null),
            (Some(Load::Loading), json!("loading")),
            (Some(Load::Failed), json!("failed")),
        ] {
            travels(
                ToPanel::Path { path },
                json!({ "kind": "path", "path": sent }),
            );
        }
        travels(
            ToPanel::Project { project: None },
            json!({ "kind": "project", "project": null }),
        );
        travels(
            ToPanel::Moderates { moderates: true },
            json!({ "kind": "moderates", "moderates": true }),
        );
        travels(
            ToPanel::News { news: 2 },
            json!({ "kind": "news", "news": 2 }),
        );
        travels(
            ToPanel::Look { look: LOOK },
            json!({ "kind": "look", "look": look() }),
        );
        let (names, named) = names();
        travels(
            ToPanel::Names { names },
            json!({ "kind": "names", "names": named }),
        );
        travels(ToPanel::Escape, json!({ "kind": "escape" }));
        travels(ToPanel::Close, json!({ "kind": "close" }));
    }

    #[test]
    fn what_the_profile_says_travels() {
        travels(ToPage::Ready, json!({ "kind": "ready" }));
        travels(ToPage::Closed, json!({ "kind": "closed" }));
        for (why, word) in [
            (Why::Expired, "expired"),
            (Why::SignedOut, "signed_out"),
            (Why::Deleted, "deleted"),
        ] {
            travels(
                ToPage::Leave { why },
                json!({ "kind": "leave", "why": word }),
            );
        }
        for (hidden, word) in [(HiddenKind::Mute, "mute"), (HiddenKind::Block, "block")] {
            let name = "Gabi".to_string();
            travels(
                ToPage::Undone { hidden, name },
                json!({ "kind": "undone", "hidden": word, "name": "Gabi" }),
            );
        }
        travels(
            ToPage::Theme {
                choice: Choice::Night,
            },
            json!({ "kind": "theme", "choice": "night" }),
        );
        travels(ToPage::Moderation, json!({ "kind": "moderation" }));
        travels(ToPage::ReportsRead, json!({ "kind": "reports_read" }));
        travels(ToPage::Broken, json!({ "kind": "broken" }));
    }

    #[test]
    fn a_text_that_cannot_be_read_says_why() {
        for text in ["", "{}", "[]", r#"{"message":{"kind":"ready"}}"#] {
            assert_eq!(read::<ToPage>(text), Err(Unread::Broken), "{text}");
        }
        let newer = VERSION + 1;
        let text = format!(r#"{{"v":{newer},"message":{{"kind":"ready"}}}}"#);
        assert_eq!(read::<ToPage>(&text), Err(Unread::OtherVersion(newer)));
        let text = format!(r#"{{"v":{VERSION},"message":{{"kind":"sing"}}}}"#);
        assert_eq!(read::<ToPage>(&text), Err(Unread::Unknown));
    }
}
