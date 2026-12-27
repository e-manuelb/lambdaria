//! The study protocol's pieces (M3 Task 10, ADR 030): what a player picks
//! as an answer, the views of a trap, an incident and a question as they
//! reach the client, and why the server refuses a study message. Also a
//! guest's signed receipts and the claim on login (M3 Task 11, ADR 031),
//! and the solo boss battle's picks, views and refusals (M3 Task 14,
//! ADR 033), and why a group fight refuses a message (M8 Task 4, ADR 061).
//!
//! The server is the judge. These views carry what the player must see to
//! answer, one item at a time, and nothing more: no type here has a field
//! for a right option, a bug line or a filled-in code line before the
//! player answered (ADR 004). The results of an answer
//! (`ServerMsg::SlotResult`, `ServerMsg::QuestionResult`) are the only
//! place an explanation or a filled line appears, and only after a right
//! answer for the key itself. A boss's right technique or answer appears
//! only in `ServerMsg::BossResult`, or a group's `ServerMsg::GroupResult`,
//! after the player answered.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::content::{BossId, MasterId, QuestionId, TechniqueId};
use crate::lesson::PanelView;
use crate::progress::Missing;

/// The most receipts the server reads from one `GuestProgress` or one
/// claim; the rest are ignored (and counted).
pub const MAX_RECEIPTS: usize = 256;

/// What a guest did, signed by the server (ADR 031): the browser keeps it
/// and sends it back, and the server trusts only what its own key signed.
///
/// `issued_at` is in seconds since the Unix epoch; `mac` is the
/// HMAC-SHA256 of the kind and the time, in lowercase hex. The key never
/// leaves the server, so no type here has a field for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt {
    pub kind: ReceiptKind,
    pub issued_at: u64,
    pub mac: String,
}

/// What a receipt says was done.
// Book ch. 6 (enums): a chapter or a boss victory, each with its own
// data. serde writes it as `{"type":"chapter","master":...}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ReceiptKind {
    /// Chapter `chapter` (from 1) of `master`; `extra` for the extra
    /// chapter.
    Chapter {
        master: MasterId,
        chapter: u8,
        extra: bool,
    },
    /// A boss beaten (issued from M3 Task 14 on).
    Boss { boss: BossId },
}

/// The body of `POST /me/progress/claim`: a guest's receipts, to become
/// the signed-in account's progress.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimRequest {
    pub receipts: Vec<Receipt>,
}

/// The answer of `POST /me/progress/claim`: how many receipts were valid
/// and merged into the account's progress, and how many were ignored
/// (forged, too old, not a guest's island, or over [`MAX_RECEIPTS`]).
/// Claiming the same receipts again gives the same answer and changes
/// nothing: progress only grows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimResult {
    pub merged: u32,
    pub ignored: u32,
}

/// What the player picked: a line of code (a trap or a `bug` question,
/// from 1) or an option (an incident, a `choice` or a `complete`
/// question, from 0, as shown on screen).
// Book ch. 6 (enums): an answer is exactly one of these two, and the
// server's `match` on it must handle both. serde writes it as
// `{"line": 4}` or `{"option": 1}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pick {
    Line(u16),
    Option(u8),
}

/// What a trap or a `bug` question asks for besides a plain bug: a bad
/// practice or a security flaw (the Atlas `natureza`). `None` where it is
/// used means a plain bug.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Nature {
    Practice,
    Security,
}

/// A trap or an incident, as `ServerMsg::SlotOpened` shows it, with the
/// side panels the chapter keeps next to it. Panels are teaching aids in
/// the lesson's kinds (text, list, flow, table, bars): none of them has a
/// field for a right line, a right option, a hint or an explanation.
// No `Eq` here: a `bars` panel holds an `f64`, which is only `PartialEq`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum SlotView {
    /// "Find the line": the code, its language and what kind of line to
    /// find. The line itself is not here.
    Trap {
        code: String,
        lang: String,
        nature: Option<Nature>,
        panels: Vec<PanelView>,
        /// The file name of the player's track variant, when it names its
        /// own (ADR 035); `None` keeps the lesson file's name. Left out of
        /// the JSON when `None`, so a Java player's view is unchanged.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    /// A log with notes by line, then a choice question about it, with
    /// its options in the content's order. The right one is not here.
    Incident {
        log: String,
        #[serde(deserialize_with = "line_keys::deserialize")]
        notes: BTreeMap<u16, String>,
        q: String,
        options: Vec<String>,
        panels: Vec<PanelView>,
        /// As for a trap: the track variant's own file name, if any.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
}

/// Reads a map whose JSON keys are line numbers (`{"2": "..."}`).
// Book ch. 6 (enums) and ch. 10 (traits): `SlotView` and `ServerMsg` are
// internally tagged (`tag = ...`), so serde first buffers their fields to
// find the tag, and a buffered JSON key stays a string. A plain
// `BTreeMap<u16, _>` then refuses the key `"2"`. Here we read the keys as
// strings ourselves and parse each one into a `u16`; writing needs no help,
// since serde already writes `u16` keys as strings.
mod line_keys {
    use std::collections::BTreeMap;

    use serde::de::Error as _;
    use serde::{Deserialize, Deserializer};

    pub fn deserialize<'de, D>(deserializer: D) -> Result<BTreeMap<u16, String>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let by_text = BTreeMap::<String, String>::deserialize(deserializer)?;
        // Book ch. 13 (iterators): `collect` into a `Result` stops at the
        // first key that is not a line number.
        by_text
            .into_iter()
            .map(|(key, note)| {
                let line = key
                    .parse::<u16>()
                    .map_err(|_| D::Error::custom(format!("bad line number {key:?}")))?;
                Ok((line, note))
            })
            .collect()
    }
}

/// A chapter question, as `ServerMsg::QuestionAsked` shows it. The
/// options are in the order of this asking, shuffled by the server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum QuestionView {
    /// Pick the right option.
    Choice {
        q: Option<String>,
        options: Vec<String>,
        /// The code the question is about, shown between the question and
        /// its options. Left out of the JSON when there is none, so a
        /// plain choice looks as it always did.
        // Book ch. 6 (Option) and serde defaults: a field added to a view
        // that old clients already decode. `default` reads a frame
        // without it as `None`, and `skip_serializing_if` leaves the
        // `None` out of the JSON. This field took the place of a
        // `code: bool`, and both sides cope: serde ignores a field it does
        // not know, and an older client reads the missing flag as `false`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        snippet: Option<String>,
        /// The language of `snippet`, and of the options that are code.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lang: Option<String>,
    },
    /// Click the line with the bug (or the bad practice, or the flaw).
    Bug {
        q: Option<String>,
        code: String,
        lang: Option<String>,
        nature: Option<Nature>,
    },
    /// Pick the option that fills the blank (`____`) in the code.
    Complete {
        q: Option<String>,
        code: String,
        lang: Option<String>,
        options: Vec<String>,
    },
}

/// Why a study message was refused. Nothing changed on the server.
// Book ch. 6 (enums with match): the server picks exactly one reason, and
// the client's `match` must say something for each of them. serde writes
// each as a string, `"out_of_order"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StudyRefusal {
    /// The master's island is not open for this player, or the master or
    /// the chapter is not in the content.
    Locked,
    /// Not yet: an earlier chapter is not done, the current question is
    /// not answered right yet (or there is no next one), something of
    /// the chapter is still unanswered when finishing, or the master's
    /// review is not due (also when another tab of the same account
    /// finished that review first: it counted there).
    OutOfOrder,
    /// Guests play only the first island of each track, and have no
    /// spaced reviews.
    SignInToPlay,
    /// The content was imported without the quiz: lessons can be read,
    /// but nothing can be judged.
    AssessmentUnavailable,
    /// An answer to a slot or a question that is not open or asked now,
    /// or that was already answered right.
    NotAsked,
    /// A study message other than `StartChapter` (or `StartReview`) with
    /// no chapter going on, or `FinishChapter` during a review.
    NoSession,
    /// Over the study rate limit; the message was dropped.
    SlowDown,
    /// The server could not read or save the study state (a database
    /// error). Nothing changed, and the player may try again.
    // Added after the first clients shipped: an older client cannot
    // decode a frame with it and ignores the frame, as it does for any
    // unknown message.
    ServerError,
}

impl StudyRefusal {
    /// Every reason, so the logs can count each one.
    pub const ALL: [StudyRefusal; 8] = [
        StudyRefusal::Locked,
        StudyRefusal::OutOfOrder,
        StudyRefusal::SignInToPlay,
        StudyRefusal::AssessmentUnavailable,
        StudyRefusal::NotAsked,
        StudyRefusal::NoSession,
        StudyRefusal::SlowDown,
        StudyRefusal::ServerError,
    ];

    /// The reason as written on the wire, for the logs.
    pub fn as_str(self) -> &'static str {
        match self {
            StudyRefusal::Locked => "locked",
            StudyRefusal::OutOfOrder => "out_of_order",
            StudyRefusal::SignInToPlay => "sign_in_to_play",
            StudyRefusal::AssessmentUnavailable => "assessment_unavailable",
            StudyRefusal::NotAsked => "not_asked",
            StudyRefusal::NoSession => "no_session",
            StudyRefusal::SlowDown => "slow_down",
            StudyRefusal::ServerError => "server_error",
        }
    }
}

/// How a boss's phase 1 attack card looks: a stack trace, a log or a
/// support ticket (the Atlas `formato`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AttackFormat {
    Stack,
    Log,
    Ticket,
}

/// What the player picked in a boss fight: a technique against a phase 1
/// attack, or an answer to a phase 2 question (a line, or an option as
/// shown). Also what `ServerMsg::BossResult` reveals as the right one.
// Book ch. 6 (enums): serde writes it as `{"technique": "set-timeouts"}`
// or `{"answer": {"option": 1}}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BossPick {
    Technique(TechniqueId),
    Answer(Pick),
}

/// The boss's item to answer now, as `ServerMsg::BossTurn` shows it. The
/// right technique or answer is not here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BossView {
    /// A phase 1 attack card: "Which technique solves it?". `options` are
    /// at most 8 techniques, shuffled; the right one is always among them,
    /// as in the Atlas.
    Attack {
        id: String,
        format: AttackFormat,
        name: String,
        title: String,
        text: String,
        options: Vec<TechniqueId>,
        /// The ticket's header, for a `ticket` attack (M4); left out of
        /// the JSON otherwise. `text` stays the whole text, as before.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ticket: Option<TicketView>,
    },
    /// A phase 2 item: a question, with its options shuffled for this
    /// asking.
    Question { id: QuestionId, view: QuestionView },
}

/// What a boss says at each moment of a fight, in the player's language,
/// as `ServerMsg::BossStarted` carries it (M4). None of these is an
/// answer: they are the boss's taunts. The `locked` line travels alone, in
/// `ServerMsg::BossRefused`.
// Book ch. 5 (structs): a plain struct with named fields is the wire
// shape; serde writes it as `{"start": ..., "phase2": ..., ...}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BossLines {
    /// Said when the fight starts.
    pub start: String,
    /// Said when the attacks are over and phase 2 begins.
    pub phase2: String,
    /// Said by the boss when the player beats it.
    pub defeat: String,
    /// Said by the boss when the player's health runs out.
    pub victory: String,
}

/// The header of a `ticket` attack card, as the content writes it at the
/// start of the attack's text (`"INC-6120 · SEV-2 · Customers get 403..."`):
/// the ticket's id and its severity, each when the text has it, and the
/// text after them. Nothing here says which technique solves it.
// Book ch. 5 (structs): the wire shape of the card's header. Book ch. 6
// (Option): a ticket may have an id, a severity, both or neither.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TicketView {
    /// The ticket's id, such as `INC-6120` or `TICKET-377`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The severity, such as `SEV-2`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub severity: Option<String>,
    /// The text after the header: the attack's `text` without the key and
    /// the severity.
    pub body: String,
}

/// Why a boss message was refused. Nothing changed on the server.
// Book ch. 6 (enums): `Locked` carries what is missing; the others are
// plain names. serde writes the plain ones as strings (`"no_coffee"`) and
// `Locked` as `{"locked": {"missing": ...}}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BossRefusal {
    /// The boss is not in the content, its island is not open, or its
    /// masters or bosses are not done yet.
    Locked { missing: Missing },
    /// Guests fight only the bosses of the first island of each track.
    SignInToPlay,
    /// The content was imported without the quiz: nothing can be judged.
    AssessmentUnavailable,
    /// An answer or a coffee with no fight going on.
    NoBattle,
    /// No coffee left, or health is already full.
    NoCoffee,
    /// Over the study rate limit, which boss messages share; the message
    /// was dropped.
    SlowDown,
    /// The server could not save the victory (a database error). The
    /// fight is over and nothing was recorded; it may be fought again.
    ServerError,
    /// A `BossAnswer` the current item did not offer: a technique not
    /// among the attack's buttons, a pick of the other phase's kind, an
    /// option past the last one shown, or a line outside the code. Nothing
    /// changed: no health was lost and the item is still to answer.
    // Added after the first boss clients shipped: an older client cannot
    // decode a frame with it (there is no catch-all variant) and drops the
    // frame, as it does for any unknown message.
    InvalidPick,
}

/// Why a group message was refused, which changed nothing on the server.
/// [`GroupRefusal::Removed`] and [`GroupRefusal::Away`] also reach a player
/// who sent nothing, and so does [`GroupRefusal::ServerError`] when a victory
/// cannot be saved.
// Book ch. 6 (enums): `Locked` carries data and the others do not. serde
// writes each as an object with its name in `"kind"`: `{"kind":"removed"}`,
// `{"kind":"locked","missing":...}`. `BossRefusal` writes plain strings
// instead, which leaves an older client no way to read a newer reason.
// Book ch. 10 (traits): no `Copy` here, because `Missing` holds a `Vec`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GroupRefusal {
    /// The boss is locked for this player, as in [`BossRefusal::Locked`].
    Locked { missing: Missing },
    /// Guests fight only the bosses of the first island of each track.
    SignInToPlay,
    /// The content was imported without the quiz: nothing can be judged.
    AssessmentUnavailable,
    /// Not in the arena of the boss's island.
    NotInArena,
    /// The group or the player named cannot be had: gone, full, already
    /// fighting, or a mute or a block between two players. It never says
    /// which, so a mute or a block is not revealed (ADR 027). Also for
    /// starting the fight, or taking a player out, when it already began.
    NotAvailable,
    /// The leader took this player out. Sent when it happens, before the
    /// start, and again if the player tries to join that same group. A
    /// group that is full or already fighting is `NotAvailable`.
    Removed,
    /// The arena has all the open groups it can take.
    TooManyGroups,
    /// A fight in a group starts with two players or more.
    NeedTwo,
    /// Only the leader starts the fight or takes a player out.
    NotLeader,
    /// An answer in another player's turn, or an answer or a "Continue" for
    /// a turn that is not the current one.
    NotYourTurn,
    /// This player cannot help in this turn: it is their own or it ended,
    /// they already helped in it, they have no help left, or no other
    /// option can go.
    CannotHelp,
    /// This player's coffee was drunk, or health is already full.
    NoCoffee,
    /// A pick the item does not offer, or an option a help took away. It
    /// costs nothing, and the item is still to answer.
    InvalidPick,
    /// Not in a group.
    NoGroup,
    /// Over the study rate limit, which group messages share; the message
    /// was dropped.
    SlowDown,
    /// The server could not read or save this player's progress (a database
    /// error). The other players are not affected.
    ServerError,
    /// This player missed [`crate::group::PASSES_BEFORE_OUT`] of their own
    /// turns in a row and is out of the group. Sent to them only: the others
    /// see `GroupPassed`, then a `GroupState` without them.
    Away,
    /// A reason added by a newer server.
    // `serde(other)`: see `DuelRefusal::Unknown`. A unit variant, and last.
    #[serde(other)]
    Unknown,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::Track;
    use crate::lesson::{ChapterView, CodeVariant, FileRoleView, FileView, PanelKindView};

    /// Every object key in `value`, at any depth.
    fn keys(value: &serde_json::Value, out: &mut Vec<String>) {
        match value {
            serde_json::Value::Object(map) => {
                for (key, inner) in map {
                    out.push(key.clone());
                    keys(inner, out);
                }
            }
            serde_json::Value::Array(items) => items.iter().for_each(|item| keys(item, out)),
            _ => {}
        }
    }

    #[test]
    fn no_answer_field_in_shared() {
        // What the client may hold before it answers: a lesson chapter
        // with a track variant and a file with a track's code, a trap, an
        // incident and each kind of question. Track variants (ADR 035)
        // add no key, no line, no explanation and no hint to any of them;
        // those stay on the server (ADR 004).
        let file = FileView {
            name: "Total.java".to_string(),
            role: FileRoleView::Trap,
            lang: "java".to_string(),
            command: None,
            variants: vec![CodeVariant {
                track: Some(Track::Rust),
                lang: "rust".to_string(),
                code: "fn main() {}".to_string(),
                output: None,
                notes: BTreeMap::new(),
                name: Some("total.rs".to_string()),
                command: Some("cargo run --bin total".to_string()),
            }],
            panels: Vec::new(),
            slot: Some(crate::content::SlotId::new("c1-trap").unwrap()),
        };
        let chapter = ChapterView {
            index: 1,
            title: "Java".to_string(),
            summary: Vec::new(),
            extra: false,
            files: vec![file.clone()],
            track: None,
            variants: vec![ChapterView {
                index: 1,
                title: "Rust".to_string(),
                summary: Vec::new(),
                extra: false,
                files: vec![file],
                track: Some(Track::Rust),
                variants: Vec::new(),
            }],
        };
        let views = [
            serde_json::to_value(&chapter).unwrap(),
            serde_json::to_value(SlotView::Trap {
                code: "x".to_string(),
                lang: "rust".to_string(),
                nature: None,
                panels: Vec::new(),
                name: Some("total.rs".to_string()),
            })
            .unwrap(),
            serde_json::to_value(SlotView::Incident {
                log: "log".to_string(),
                notes: BTreeMap::new(),
                q: "q".to_string(),
                options: vec!["a".to_string()],
                panels: Vec::new(),
                name: Some("drift.log".to_string()),
            })
            .unwrap(),
            serde_json::to_value(QuestionView::Choice {
                q: None,
                options: vec!["a".to_string()],
                snippet: Some("a();".to_string()),
                lang: Some("java".to_string()),
            })
            .unwrap(),
            serde_json::to_value(QuestionView::Bug {
                q: None,
                code: "x".to_string(),
                lang: Some("rust".to_string()),
                nature: None,
            })
            .unwrap(),
            serde_json::to_value(QuestionView::Complete {
                q: None,
                code: "x".to_string(),
                lang: Some("rust".to_string()),
                options: vec!["a".to_string()],
            })
            .unwrap(),
        ];
        let mut found = Vec::new();
        views.iter().for_each(|view| keys(view, &mut found));
        for forbidden in ["answer", "key", "line", "right", "why", "hint"] {
            assert!(
                !found.iter().any(|key| key == forbidden),
                "`{forbidden}` in {found:?}"
            );
        }
        // The chapter variant and the choice's snippet did reach the JSON.
        for present in ["track", "snippet"] {
            assert!(found.iter().any(|key| key == present), "{present}");
        }
    }

    #[test]
    fn pick_wire_format() {
        assert_eq!(
            serde_json::to_string(&Pick::Line(4)).unwrap(),
            r#"{"line":4}"#
        );
        assert_eq!(
            serde_json::to_string(&Pick::Option(1)).unwrap(),
            r#"{"option":1}"#
        );
        assert_eq!(
            serde_json::from_str::<Pick>(r#"{"option":2}"#).unwrap(),
            Pick::Option(2)
        );
        // An option index must fit in a `u8`.
        assert!(serde_json::from_str::<Pick>(r#"{"option":300}"#).is_err());
    }

    #[test]
    fn refusal_names_match_the_wire() {
        for reason in StudyRefusal::ALL {
            let wire = serde_json::to_string(&reason).unwrap();
            assert_eq!(wire, format!("\"{}\"", reason.as_str()));
        }
    }

    /// What a client built before a reason existed does with it: the
    /// whole frame fails to decode (`Malformed`, there is no catch-all
    /// variant), and the client's `on_text` drops frames it cannot read.
    /// A new reason is therefore safe to add, but invisible to old tabs.
    #[test]
    fn unknown_refusal_is_malformed() {
        use crate::protocol::{DecodeError, ServerMsg, decode};

        let frame = r#"{"v":2,"msg":{"type":"study_refused","reason":"from_the_future"}}"#;
        assert_eq!(decode::<ServerMsg>(frame), Err(DecodeError::Malformed));
        // The same frame with a known reason decodes.
        let known = frame.replace("from_the_future", "server_error");
        assert_eq!(
            decode::<ServerMsg>(&known),
            Ok(ServerMsg::StudyRefused {
                reason: StudyRefusal::ServerError
            })
        );
    }

    /// An incident with notes survives the trip through `ServerMsg`, whose
    /// `tag = "type"` buffers it (QA, PR #122: chapter 4 died at
    /// `c4-incident-2`).
    #[test]
    fn incident_with_notes_round_trips() {
        use crate::content::SlotId;
        use crate::protocol::{ServerMsg, decode, encode};

        let msg = ServerMsg::SlotOpened {
            slot: SlotId::new("c4-incident-2").unwrap(),
            view: SlotView::Incident {
                log: "l".to_string(),
                notes: [(2, "n".to_string()), (10, "m".to_string())].into(),
                q: "q".to_string(),
                options: vec!["a".to_string(), "b".to_string()],
                panels: vec![list_panel()],
                name: None,
            },
        };
        assert_eq!(decode::<ServerMsg>(&encode(&msg)), Ok(msg));
    }

    fn list_panel() -> PanelView {
        PanelView {
            track: None,
            title: Some("t".to_string()),
            caption: None,
            content: PanelKindView::List {
                items: vec!["i".to_string()],
            },
        }
    }

    /// A trap with panels survives the trip through `ServerMsg` too.
    #[test]
    fn trap_with_panels_round_trips() {
        use crate::content::SlotId;
        use crate::protocol::{ServerMsg, decode, encode};

        let msg = ServerMsg::SlotOpened {
            slot: SlotId::new("c1-trap-1").unwrap(),
            view: SlotView::Trap {
                code: "x".to_string(),
                lang: "java".to_string(),
                nature: None,
                panels: vec![
                    list_panel(),
                    PanelView {
                        track: None,
                        title: None,
                        caption: Some("c".to_string()),
                        content: PanelKindView::Text {
                            lines: vec!["l".to_string()],
                        },
                    },
                ],
                name: Some("wait.rs".to_string()),
            },
        };
        assert_eq!(decode::<ServerMsg>(&encode(&msg)), Ok(msg));
    }

    fn chapter_receipt() -> Receipt {
        Receipt {
            kind: ReceiptKind::Chapter {
                master: MasterId::new("round-trip-time").unwrap(),
                chapter: 1,
                extra: false,
            },
            issued_at: 1_800_000_000,
            mac: "ab01".to_string(),
        }
    }

    #[test]
    fn receipt_wire_format() {
        assert_eq!(
            serde_json::to_string(&chapter_receipt()).unwrap(),
            r#"{"kind":{"type":"chapter","master":"round-trip-time","chapter":1,"extra":false},"issued_at":1800000000,"mac":"ab01"}"#
        );
        let boss = ReceiptKind::Boss {
            boss: BossId::new("lag-wraith").unwrap(),
        };
        assert_eq!(
            serde_json::to_string(&boss).unwrap(),
            r#"{"type":"boss","boss":"lag-wraith"}"#
        );
    }

    /// A receipt inside the internally tagged `ServerMsg` and `ClientMsg`
    /// survives the trip (the buffering that broke incident notes in
    /// PR #122 must not break it).
    #[test]
    fn receipt_round_trips_in_messages() {
        use crate::protocol::{ClientMsg, ServerMsg, decode, encode};

        let done = ServerMsg::ChapterDone {
            master: MasterId::new("round-trip-time").unwrap(),
            chapter: 1,
            master_done: false,
            techniques: Vec::new(),
            receipt: Some(chapter_receipt()),
        };
        assert_eq!(decode::<ServerMsg>(&encode(&done)), Ok(done));
        let back = ClientMsg::GuestProgress {
            receipts: vec![chapter_receipt()],
        };
        assert_eq!(decode::<ClientMsg>(&encode(&back)), Ok(back));
    }

    #[test]
    fn views_wire_format() {
        let trap = SlotView::Trap {
            code: "x".to_string(),
            lang: "java".to_string(),
            nature: Some(Nature::Practice),
            panels: Vec::new(),
            name: None,
        };
        // No `name` key without a variant name: the same JSON as before
        // variants (ADR 035), which an older client reads too.
        assert_eq!(
            serde_json::to_string(&trap).unwrap(),
            r#"{"kind":"trap","code":"x","lang":"java","nature":"practice","panels":[]}"#
        );
        let renamed = SlotView::Trap {
            code: "x".to_string(),
            lang: "rust".to_string(),
            nature: None,
            panels: Vec::new(),
            name: Some("change.rs".to_string()),
        };
        let json = serde_json::to_string(&renamed).unwrap();
        assert_eq!(
            json,
            r#"{"kind":"trap","code":"x","lang":"rust","nature":null,"panels":[],"name":"change.rs"}"#
        );
        assert_eq!(serde_json::from_str::<SlotView>(&json).unwrap(), renamed);
        let incident = SlotView::Incident {
            log: "l".to_string(),
            notes: [(2, "n".to_string())].into(),
            q: "q".to_string(),
            options: vec!["a".to_string()],
            panels: vec![list_panel()],
            name: None,
        };
        assert_eq!(
            serde_json::to_string(&incident).unwrap(),
            r#"{"kind":"incident","log":"l","notes":{"2":"n"},"q":"q","options":["a"],"panels":[{"title":"t","caption":null,"kind":"list","items":["i"]}]}"#
        );
        let choice = QuestionView::Choice {
            q: Some("q".to_string()),
            options: vec!["a".to_string(), "b".to_string()],
            snippet: None,
            lang: None,
        };
        assert_eq!(
            serde_json::to_string(&choice).unwrap(),
            r#"{"kind":"choice","q":"q","options":["a","b"]}"#
        );
        // With a snippet, whole: its indent and its last line break too.
        let with_code = QuestionView::Choice {
            q: None,
            options: vec!["a".to_string()],
            snippet: Some("if (x) {\n    a();\n}\n".to_string()),
            lang: Some("java".to_string()),
        };
        let json = serde_json::to_string(&with_code).unwrap();
        assert_eq!(
            json,
            r#"{"kind":"choice","q":null,"options":["a"],"snippet":"if (x) {\n    a();\n}\n","lang":"java"}"#
        );
        assert_eq!(
            serde_json::from_str::<QuestionView>(&json).unwrap(),
            with_code
        );
    }

    /// The M4 boss fields: a ticket's header, the boss's lines. Each
    /// optional part is left out when empty.
    #[test]
    fn boss_lines_and_ticket_wire_format() {
        let ticket = TicketView {
            id: Some("INC-1".to_string()),
            severity: None,
            body: "b".to_string(),
        };
        assert_eq!(
            serde_json::to_string(&ticket).unwrap(),
            r#"{"id":"INC-1","body":"b"}"#
        );
        let lines = BossLines {
            start: "s".to_string(),
            phase2: "p".to_string(),
            defeat: "d".to_string(),
            victory: "v".to_string(),
        };
        assert_eq!(
            serde_json::to_string(&lines).unwrap(),
            r#"{"start":"s","phase2":"p","defeat":"d","victory":"v"}"#
        );
        let stack = BossView::Attack {
            id: "a".to_string(),
            format: AttackFormat::Stack,
            name: "n".to_string(),
            title: "t".to_string(),
            text: "x".to_string(),
            options: Vec::new(),
            ticket: None,
        };
        assert_eq!(
            serde_json::to_string(&stack).unwrap(),
            r#"{"kind":"attack","id":"a","format":"stack","name":"n","title":"t","text":"x","options":[]}"#
        );
    }

    /// Frames of a server older than the M4 fields still decode: no lines,
    /// no counts (0), no ticket, a choice with no snippet, no line on a
    /// refusal (ADR 020: additive only).
    // Book ch. 11 (tests): the old wire text is pinned as a string, so a
    // change that breaks old frames fails here.
    #[test]
    fn old_boss_frames_still_decode() {
        use crate::protocol::{ServerMsg, decode};

        let started = r#"{"v":2,"msg":{"type":"boss_started","boss":"lag-wraith","state":{"hp":100,"coffees":2,"boss_life":2,"total":2,"phase":1}}}"#;
        let Ok(ServerMsg::BossStarted { lines, .. }) = decode::<ServerMsg>(started) else {
            panic!("expected a BossStarted");
        };
        assert_eq!(lines, None);

        let attack = r#"{"v":2,"msg":{"type":"boss_turn","view":{"kind":"attack","id":"a","format":"ticket","name":"n","title":"t","text":"x","options":["set-timeouts"]}}}"#;
        let Ok(ServerMsg::BossTurn {
            view: BossView::Attack { ticket, .. },
            n,
            of,
            phase,
        }) = decode::<ServerMsg>(attack)
        else {
            panic!("expected an attack turn");
        };
        assert_eq!((ticket, n, of, phase), (None, 0, 0, 0));

        let question = r#"{"v":2,"msg":{"type":"boss_turn","view":{"kind":"question","id":"p2-1","view":{"kind":"choice","q":null,"options":["a"]}}}}"#;
        let Ok(ServerMsg::BossTurn {
            view:
                BossView::Question {
                    view: QuestionView::Choice { snippet, lang, .. },
                    ..
                },
            ..
        }) = decode::<ServerMsg>(question)
        else {
            panic!("expected a question turn");
        };
        assert_eq!((snippet, lang), (None, None));

        // The flag that `snippet` replaced: ignored, and the rest is read.
        let flagged = r#"{"kind":"choice","q":null,"options":["a();"],"code":true,"lang":"java"}"#;
        assert_eq!(
            serde_json::from_str::<QuestionView>(flagged).unwrap(),
            QuestionView::Choice {
                q: None,
                options: vec!["a();".to_string()],
                snippet: None,
                lang: Some("java".to_string()),
            }
        );

        let refused = r#"{"v":2,"msg":{"type":"boss_refused","reason":{"locked":{"missing":"unknown_boss"}}}}"#;
        let Ok(ServerMsg::BossRefused { line, .. }) = decode::<ServerMsg>(refused) else {
            panic!("expected a BossRefused");
        };
        assert_eq!(line, None);
    }

    /// New frames decode with a decoder built before the M4 fields
    /// (replayed here with the old shapes): serde ignores the fields it
    /// does not know, as for every message (none uses
    /// `deny_unknown_fields`).
    #[test]
    fn new_boss_frames_decode_into_old_shapes() {
        use crate::battle::BattleState;
        use crate::protocol::{ServerMsg, encode};

        #[derive(Debug, Deserialize)]
        #[serde(tag = "type", rename_all = "snake_case")]
        #[allow(dead_code, clippy::enum_variant_names)]
        enum OldServerMsg {
            BossStarted { boss: BossId, state: BattleState },
            BossTurn { view: OldBossView },
            BossRefused { reason: BossRefusal },
        }
        #[derive(Debug, Deserialize)]
        #[serde(tag = "kind", rename_all = "snake_case")]
        #[allow(dead_code)]
        enum OldBossView {
            Attack {
                id: String,
                format: AttackFormat,
                name: String,
                title: String,
                text: String,
                options: Vec<TechniqueId>,
            },
            Question {
                id: QuestionId,
                view: OldQuestionView,
            },
        }
        #[derive(Debug, Deserialize)]
        #[serde(tag = "kind", rename_all = "lowercase")]
        #[allow(dead_code)]
        enum OldQuestionView {
            Choice {
                q: Option<String>,
                options: Vec<String>,
            },
        }
        #[derive(Debug, Deserialize)]
        #[allow(dead_code)]
        struct OldEnvelope {
            v: u16,
            msg: OldServerMsg,
        }

        let state = crate::battle::Battle::new(1, 1).state();
        let msgs = [
            ServerMsg::BossStarted {
                boss: BossId::new("lag-wraith").unwrap(),
                state,
                lines: Some(BossLines {
                    start: "s".to_string(),
                    phase2: "p".to_string(),
                    defeat: "d".to_string(),
                    victory: "v".to_string(),
                }),
            },
            ServerMsg::BossTurn {
                view: BossView::Attack {
                    id: "a".to_string(),
                    format: AttackFormat::Ticket,
                    name: "n".to_string(),
                    title: "t".to_string(),
                    text: "INC-1 · x".to_string(),
                    options: vec![TechniqueId::new("set-timeouts").unwrap()],
                    ticket: Some(TicketView {
                        id: Some("INC-1".to_string()),
                        severity: None,
                        body: "x".to_string(),
                    }),
                },
                n: 1,
                of: 1,
                phase: 1,
            },
            ServerMsg::BossTurn {
                view: BossView::Question {
                    id: QuestionId::new("p2-1").unwrap(),
                    view: QuestionView::Choice {
                        q: None,
                        options: vec!["a();".to_string()],
                        snippet: Some("a();".to_string()),
                        lang: Some("java".to_string()),
                    },
                },
                n: 1,
                of: 1,
                phase: 2,
            },
            ServerMsg::BossRefused {
                reason: BossRefusal::Locked {
                    missing: Missing::UnknownBoss,
                },
                line: Some("l".to_string()),
            },
        ];
        for msg in msgs {
            let wire = encode(&msg);
            assert!(serde_json::from_str::<OldEnvelope>(&wire).is_ok(), "{wire}");
        }
    }

    #[test]
    fn boss_wire_format() {
        use crate::content::IslandRef;

        let pick = BossPick::Technique(TechniqueId::new("set-timeouts").unwrap());
        assert_eq!(
            serde_json::to_string(&pick).unwrap(),
            r#"{"technique":"set-timeouts"}"#
        );
        assert_eq!(
            serde_json::to_string(&BossPick::Answer(Pick::Option(1))).unwrap(),
            r#"{"answer":{"option":1}}"#
        );
        assert_eq!(
            serde_json::to_string(&BossRefusal::NoCoffee).unwrap(),
            r#""no_coffee""#
        );
        assert_eq!(
            serde_json::to_string(&BossRefusal::InvalidPick).unwrap(),
            r#""invalid_pick""#
        );
        let locked = BossRefusal::Locked {
            missing: Missing::IslandLocked(
                IslandRef::try_from("core/algorithms".to_string()).unwrap(),
            ),
        };
        assert_eq!(
            serde_json::to_string(&locked).unwrap(),
            r#"{"locked":{"missing":{"island_locked":"core/algorithms"}}}"#
        );
    }

    /// The boss frames survive the trip through the internally tagged
    /// `ServerMsg` and `ClientMsg`.
    #[test]
    fn boss_messages_round_trip() {
        use crate::battle::Battle;
        use crate::protocol::{ClientMsg, ServerMsg, decode, encode};

        let state = Battle::new(1, 1).state();
        let msgs = vec![
            ServerMsg::BossStarted {
                boss: BossId::new("lag-wraith").unwrap(),
                state,
                lines: Some(BossLines {
                    start: "s".to_string(),
                    phase2: "p".to_string(),
                    defeat: "d".to_string(),
                    victory: "v".to_string(),
                }),
            },
            ServerMsg::BossTurn {
                view: BossView::Attack {
                    id: "endless-spinner".to_string(),
                    format: AttackFormat::Ticket,
                    name: "n".to_string(),
                    title: "t".to_string(),
                    text: "TICKET-1 · x".to_string(),
                    options: vec![TechniqueId::new("set-timeouts").unwrap()],
                    ticket: Some(TicketView {
                        id: Some("TICKET-1".to_string()),
                        severity: None,
                        body: "x".to_string(),
                    }),
                },
                n: 1,
                of: 1,
                phase: 1,
            },
            ServerMsg::BossTurn {
                view: BossView::Question {
                    id: QuestionId::new("p2-1").unwrap(),
                    view: QuestionView::Choice {
                        q: None,
                        options: vec!["a".to_string()],
                        snippet: Some("a();".to_string()),
                        lang: Some("java".to_string()),
                    },
                },
                n: 1,
                of: 1,
                phase: 2,
            },
            ServerMsg::BossResult {
                right: false,
                reveal: BossPick::Answer(Pick::Line(3)),
                why: "w".to_string(),
                state,
            },
            ServerMsg::BossCoffee { healed: 25, state },
            ServerMsg::BossOver {
                won: true,
                state,
                receipt: Some(chapter_receipt()),
                boss: Some(BossId::new("lag-wraith").unwrap()),
            },
            ServerMsg::BossRefused {
                reason: BossRefusal::Locked {
                    missing: Missing::Masters(vec![MasterId::new("round-trip-time").unwrap()]),
                },
                line: Some("l".to_string()),
            },
        ];
        for msg in msgs {
            assert_eq!(decode::<ServerMsg>(&encode(&msg)), Ok(msg));
        }
        let client = vec![
            ClientMsg::StartBoss {
                boss: BossId::new("lag-wraith").unwrap(),
            },
            ClientMsg::BossAnswer {
                pick: BossPick::Answer(Pick::Option(0)),
            },
            ClientMsg::DrinkCoffee,
            ClientMsg::LeaveBoss,
        ];
        for msg in client {
            assert_eq!(decode::<ClientMsg>(&encode(&msg)), Ok(msg));
        }
    }

    /// What a client built before the boss existed does with its frames:
    /// they fail to decode (`Malformed`), and the client drops them. It
    /// only gets them after sending `StartBoss`, which it cannot send.
    #[test]
    fn boss_frames_are_malformed_for_an_older_decoder() {
        use crate::protocol::{DecodeError, ServerMsg, decode};

        let frame = r#"{"v":2,"msg":{"type":"boss_from_the_future","state":{}}}"#;
        assert_eq!(decode::<ServerMsg>(frame), Err(DecodeError::Malformed));
    }

    /// What a client built before `InvalidPick` does with it: a decoder
    /// without the variant (replayed here with the old enum) fails on the
    /// whole frame, and the client's `on_text` drops it. The old client
    /// shows nothing new; its fight state is unchanged, as on the server.
    #[test]
    fn invalid_pick_is_unknown_to_an_older_decoder() {
        #[derive(Debug, Deserialize)]
        #[serde(rename_all = "snake_case")]
        #[allow(dead_code)]
        enum OldBossRefusal {
            Locked { missing: Missing },
            SignInToPlay,
            AssessmentUnavailable,
            NoBattle,
            NoCoffee,
            SlowDown,
            ServerError,
        }
        assert!(serde_json::from_str::<OldBossRefusal>(r#""invalid_pick""#).is_err());
        assert!(serde_json::from_str::<OldBossRefusal>(r#""no_coffee""#).is_ok());
    }
}
