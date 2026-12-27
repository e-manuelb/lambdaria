//! Lesson circles (M7 Task 3): the people who have the same master's lesson
//! open in the same language. Here are the limits and the shapes their
//! messages carry; the messages themselves are in [`crate::protocol`].
//!
//! Nothing here has room for a question, an option, a pick or a result, so a
//! circle cannot give an answer away.

use serde::{Deserialize, Serialize};

use crate::protocol::{Look, PlayerId};

/// The most people in one circle; the next one starts a second group.
pub const CIRCLE_CAP: usize = 20;

/// Seconds before the same person may ask for help again.
pub const HELP_EVERY_SECS: u64 = 120;

/// Seconds between two "go help" lines one person gets in a room.
pub const HELP_LINE_EVERY_SECS: u64 = 600;

/// Where in a chapter someone asks for help. It names the step and never the
/// question or the slot behind it.
// Book ch. 6 (enums): only a question has a number, so only that variant
// carries one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StudyStep {
    Reading,
    Trap,
    Incident,
    /// Question `n` of the chapter, from 1.
    Question {
        n: u8,
    },
}

/// What a circle shows of one of its members: never progress, answers or
/// mistakes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CircleMember {
    pub id: PlayerId,
    pub name: String,
    pub look: Look,
    /// The chapter they are in, from 1; `None` for someone who only came to
    /// help.
    // Book ch. 6 (Option): "no chapter" is a value of the type, so no number
    // has to stand for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chapter: Option<u8>,
    /// The step they asked for help on, while the request is open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub help: Option<StudyStep>,
}

/// Why a circle message was refused.
// Book ch. 10 (traits): `Deserialize` is derived, and `serde(other)` changes
// what the derived code does with a `"kind"` it does not know.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CircleRefusal {
    /// This player may not study that master (yet).
    NotAllowed,
    /// Asking for help needs a chapter open.
    NoChapter,
    /// Asked for help too recently ([`HELP_EVERY_SECS`]).
    TooSoon { retry_after_secs: u32 },
    /// Over the rate limit; the message was dropped.
    SlowDown,
    /// A reason added by a newer server. It must be a unit variant, and the
    /// last one.
    #[serde(other)]
    Unknown,
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::fmt;

    use serde::de::DeserializeOwned;
    use serde_json::Value;

    use super::*;
    use crate::protocol::{
        ClientMsg, DecodeError, Lang, MasterId, MessageId, PROTOCOL_VERSION, PlayerView, RoomKind,
        RoomName, ServerMsg, TilePos, decode, encode,
    };

    fn master() -> MasterId {
        MasterId::new("paper-boats").unwrap()
    }

    fn look() -> Look {
        Look {
            hair: 1,
            hair_color: 2,
            skin: 3,
            shirt: 4,
            cap: true,
            glasses: false,
            beard: false,
        }
    }

    fn member() -> CircleMember {
        CircleMember {
            id: PlayerId(7),
            name: "Ana".to_string(),
            look: look(),
            chapter: Some(2),
            help: Some(StudyStep::Question { n: 3 }),
        }
    }

    fn helper() -> CircleMember {
        CircleMember {
            chapter: None,
            help: None,
            ..member()
        }
    }

    fn client_messages() -> Vec<ClientMsg> {
        vec![
            ClientMsg::JoinCircle {
                master: master(),
                chapter: Some(2),
            },
            ClientMsg::JoinCircle {
                master: master(),
                chapter: None,
            },
            ClientMsg::LeaveCircle,
            ClientMsg::SayInCircle {
                text: "hello".to_string(),
            },
            ClientMsg::AskForHelp,
            ClientMsg::HelpDone,
        ]
    }

    /// Every message of the server, with each optional field both ways.
    fn server_messages() -> Vec<ServerMsg> {
        let id = PlayerId(7);
        let mut messages = vec![
            ServerMsg::Circle {
                master: master(),
                n: 2,
                members: vec![member(), helper()],
            },
            ServerMsg::CircleJoined { member: member() },
            ServerMsg::CircleLeft { id },
            ServerMsg::CircleMoved {
                id,
                chapter: Some(3),
            },
            ServerMsg::CircleMoved { id, chapter: None },
            ServerMsg::CircleSaid {
                id,
                msg: MessageId(41),
                text: "hello".to_string(),
                at: 1_800_000_000,
            },
            ServerMsg::CircleHelp {
                id,
                step: Some(StudyStep::Trap),
                told: Some(4),
            },
            ServerMsg::CircleHelp {
                id,
                step: None,
                told: None,
            },
            ServerMsg::Studying {
                id,
                master: Some(master()),
            },
            ServerMsg::Studying { id, master: None },
            ServerMsg::StudyCounts {
                counts: BTreeMap::from([(master(), 3)]),
            },
            ServerMsg::HelpWanted {
                id,
                master: master(),
                chapter: Some(2),
            },
            ServerMsg::HelpWanted {
                id,
                master: master(),
                chapter: None,
            },
        ];
        messages.extend(
            [
                CircleRefusal::NotAllowed,
                CircleRefusal::NoChapter,
                CircleRefusal::TooSoon {
                    retry_after_secs: 90,
                },
                CircleRefusal::SlowDown,
                CircleRefusal::Unknown,
            ]
            .map(|reason| ServerMsg::CircleRefused { reason }),
        );
        messages
    }

    fn welcome(studying: Option<MasterId>) -> ServerMsg {
        ServerMsg::Welcome {
            you: PlayerId(7),
            room: RoomName {
                key: RoomKind::Plaza,
                n: 1,
                lang: Lang::En,
                place: None,
            },
            players: vec![PlayerView {
                id: PlayerId(7),
                name: "Ana".to_string(),
                look: look(),
                pos: TilePos { x: 19, y: 14 },
                seat: None,
                studying,
            }],
        }
    }

    /// Checks that `msg` encodes to exactly `wire` and decodes back.
    // Book ch. 10 (trait bounds): one helper works for both message enums.
    fn pinned<T>(msg: T, wire: &str)
    where
        T: Serialize + DeserializeOwned + PartialEq + fmt::Debug,
    {
        assert_eq!(encode(&msg), wire);
        assert_eq!(decode::<T>(wire), Ok(msg));
    }

    #[test]
    fn limits() {
        assert_eq!(CIRCLE_CAP, 20);
        assert_eq!(HELP_EVERY_SECS, 120);
        assert_eq!(HELP_LINE_EVERY_SECS, 600);
    }

    #[test]
    fn a_step_names_no_question_or_slot() {
        for (step, wire) in [
            (StudyStep::Reading, r#"{"kind":"reading"}"#),
            (StudyStep::Trap, r#"{"kind":"trap"}"#),
            (StudyStep::Incident, r#"{"kind":"incident"}"#),
            (StudyStep::Question { n: 3 }, r#"{"kind":"question","n":3}"#),
        ] {
            assert_eq!(serde_json::to_string(&step).unwrap(), wire);
            assert_eq!(serde_json::from_str::<StudyStep>(wire).unwrap(), step);
        }
    }

    #[test]
    fn every_circle_message_round_trips() {
        for msg in client_messages() {
            assert_eq!(decode::<ClientMsg>(&encode(&msg)), Ok(msg));
        }
        for msg in server_messages() {
            assert_eq!(decode::<ServerMsg>(&encode(&msg)), Ok(msg));
        }
    }

    #[test]
    fn circle_wire_format() {
        pinned(
            ClientMsg::JoinCircle {
                master: master(),
                chapter: None,
            },
            r#"{"v":2,"msg":{"type":"join_circle","master":"paper-boats"}}"#,
        );
        pinned(
            ClientMsg::AskForHelp,
            r#"{"v":2,"msg":{"type":"ask_for_help"}}"#,
        );
        pinned(
            ServerMsg::CircleJoined { member: helper() },
            r#"{"v":2,"msg":{"type":"circle_joined","member":{"id":7,"name":"Ana","look":{"hair":1,"hair_color":2,"skin":3,"shirt":4,"cap":true,"glasses":false,"beard":false}}}}"#,
        );
        pinned(
            ServerMsg::CircleHelp {
                id: PlayerId(7),
                step: None,
                told: None,
            },
            r#"{"v":2,"msg":{"type":"circle_help","id":7}}"#,
        );
        pinned(
            ServerMsg::StudyCounts {
                counts: BTreeMap::from([(master(), 3)]),
            },
            r#"{"v":2,"msg":{"type":"study_counts","counts":{"paper-boats":3}}}"#,
        );
    }

    /// The id says who left, the reader included when the server drops them.
    #[test]
    fn circle_left_names_the_player() {
        pinned(
            ServerMsg::CircleLeft { id: PlayerId(7) },
            r#"{"v":2,"msg":{"type":"circle_left","id":7}}"#,
        );
    }

    #[test]
    fn studying_is_left_out_when_empty() {
        let quiet = encode(&welcome(None));
        assert!(!quiet.contains("studying"), "{quiet}");
        assert_eq!(decode::<ServerMsg>(&quiet), Ok(welcome(None)));
        let busy = encode(&welcome(Some(master())));
        assert!(busy.contains(r#""studying":"paper-boats""#), "{busy}");
        assert_eq!(decode::<ServerMsg>(&busy), Ok(welcome(Some(master()))));
    }

    /// ADR 020, replayed with the shapes from before M7.
    #[test]
    fn a_client_without_m7_skips_the_new_messages_and_reads_welcome() {
        #[derive(Debug, Deserialize)]
        #[allow(dead_code)]
        struct OldPlayerView {
            id: PlayerId,
            name: String,
            look: Look,
            pos: TilePos,
        }
        #[derive(Debug, Deserialize)]
        #[serde(tag = "type", rename_all = "snake_case")]
        #[allow(dead_code)]
        enum OldServerMsg {
            Welcome {
                you: PlayerId,
                room: RoomName,
                players: Vec<OldPlayerView>,
            },
        }
        #[derive(Debug, Deserialize)]
        #[serde(tag = "type", rename_all = "snake_case")]
        #[allow(dead_code)]
        enum OldClientMsg {
            Say { text: String },
        }
        assert!(decode::<OldServerMsg>(&encode(&welcome(Some(master())))).is_ok());
        for msg in server_messages() {
            assert!(matches!(
                decode::<OldServerMsg>(&encode(&msg)),
                Err(DecodeError::Malformed)
            ));
        }
        for msg in client_messages() {
            assert!(matches!(
                decode::<OldClientMsg>(&encode(&msg)),
                Err(DecodeError::Malformed)
            ));
        }
        assert_eq!(PROTOCOL_VERSION, 2);
    }

    /// The names of all the fields in `value`, however deep.
    fn field_names(value: &Value, names: &mut BTreeSet<String>) {
        match value {
            Value::Object(map) => {
                for (name, inner) in map {
                    names.insert(name.clone());
                    field_names(inner, names);
                }
            }
            Value::Array(items) => {
                for item in items {
                    field_names(item, names);
                }
            }
            _ => {}
        }
    }

    /// Every field name a circle message may have. A new one, such as a
    /// question, a pick or a result, fails here and has to be judged.
    #[test]
    fn no_circle_message_has_a_field_for_a_question_pick_or_result() {
        let client = client_messages()
            .into_iter()
            .map(|msg| serde_json::to_value(msg).unwrap());
        let server = server_messages()
            .into_iter()
            .map(|msg| serde_json::to_value(msg).unwrap());
        let mut names = BTreeSet::new();
        for value in client.chain(server) {
            field_names(&value, &mut names);
        }
        let allowed = [
            "at",
            "beard",
            "cap",
            "chapter",
            "counts",
            "glasses",
            "hair",
            "hair_color",
            "help",
            "id",
            "kind",
            "look",
            "master",
            "member",
            "members",
            "msg",
            "n",
            "name",
            // The only key of `counts`: a master's id.
            "paper-boats",
            "reason",
            "retry_after_secs",
            "shirt",
            "skin",
            "step",
            "text",
            "told",
            "type",
        ];
        for name in &names {
            assert!(allowed.contains(&name.as_str()), "new field: {name}");
        }
    }

    #[test]
    fn a_newer_refusal_reads_as_unknown() {
        let wire =
            r#"{"v":2,"msg":{"type":"circle_refused","reason":{"kind":"from_the_future","x":1}}}"#;
        assert_eq!(
            decode::<ServerMsg>(wire),
            Ok(ServerMsg::CircleRefused {
                reason: CircleRefusal::Unknown
            })
        );
    }
}
