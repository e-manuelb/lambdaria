//! Tests of the moderation rules and of the JSON of the panel's shapes.

// Book ch. 11 (test organization): a long test module can live in its own
// file; `super` is still the module under test, private items included.
use std::fmt::Debug;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use super::*;
use crate::content::IslandRef;

/// Checks that `value` is written as exactly `expected` and reads back equal.
/// The literal JSON is what catches a renamed field: a round trip alone
/// would rename both sides and still pass.
// Book ch. 10 (trait bounds): works for any type that can be written, read,
// compared and printed.
#[track_caller]
fn assert_json<T>(value: T, expected: Value)
where
    T: Serialize + DeserializeOwned + PartialEq + Debug,
{
    assert_eq!(serde_json::to_value(&value).unwrap(), expected);
    // Read from text, as it arrives over the network.
    let read: T = serde_json::from_str(&expected.to_string()).unwrap();
    assert_eq!(read, value);
}

fn message(text: &str) -> ModMessage {
    ModMessage::parse(text).unwrap()
}

#[test]
fn mute_lengths_for_each_role() {
    use SanctionLength::*;

    for role in [Role::Moderator, Role::Owner] {
        assert_eq!(
            lengths(SanctionKind::ChatMute, role),
            [Hour1, Hours24, Days7],
            "{role:?}"
        );
    }
}

#[test]
fn only_the_owner_bans_for_a_year() {
    use SanctionLength::*;

    assert_eq!(
        lengths(SanctionKind::Ban, Role::Moderator),
        [Day1, Days7, Days30]
    );
    assert_eq!(
        lengths(SanctionKind::Ban, Role::Owner),
        [Day1, Days7, Days30, Year1]
    );
    assert!(may_sanction(Role::Owner, SanctionKind::Ban, Year1));
    assert!(!may_sanction(Role::Moderator, SanctionKind::Ban, Year1));
    assert!(may_sanction(Role::Moderator, SanctionKind::Ban, Days30));
}

#[test]
fn mute_never_takes_a_ban_length() {
    use SanctionLength::*;

    for role in [Role::Moderator, Role::Owner] {
        for length in [Day1, Days30, Year1] {
            assert!(
                !may_sanction(role, SanctionKind::ChatMute, length),
                "{role:?} {length:?}"
            );
        }
        // And a ban never takes a length only a mute has.
        for length in [Hour1, Hours24] {
            assert!(
                !may_sanction(role, SanctionKind::Ban, length),
                "{role:?} {length:?}"
            );
        }
    }
}

#[test]
fn lengths_in_seconds() {
    use SanctionLength::*;

    for (length, secs) in [
        (Hour1, 3_600),
        (Hours24, 86_400),
        (Day1, 86_400),
        (Days7, 604_800),
        (Days30, 2_592_000),
        (Year1, 31_536_000),
    ] {
        assert_eq!(length.as_secs(), secs, "{length:?}");
    }
}

#[test]
fn mod_message_is_cleaned_and_bounded() {
    /// The same text through JSON, as a request would bring it.
    fn from_json(raw: &str) -> Result<ModMessage, serde_json::Error> {
        serde_json::from_value(json!(raw))
    }

    let raw = "  be \n kind\u{202E} please ";
    assert_eq!(message(raw).as_str(), "be kind please");
    assert_eq!(from_json(raw).unwrap().as_str(), "be kind please");

    // 300 characters pass even when each takes two bytes; 301 do not.
    let max = "é".repeat(MAX_MOD_MESSAGE_CHARS);
    assert_eq!(max.chars().count(), 300);
    assert_eq!(message(&max).as_str(), max);
    assert_eq!(from_json(&max).unwrap().as_str(), max);
    let over = format!("{max}é");
    assert_eq!(ModMessage::parse(&over), Err(ModMessageError::TooLong));
    assert!(from_json(&over).is_err());

    for blank in ["", "   ", "\n\t", "\u{200B}\u{202E}", " \u{FE0F} "] {
        assert_eq!(
            ModMessage::parse(blank),
            Err(ModMessageError::Empty),
            "{blank:?}"
        );
        assert!(from_json(blank).is_err(), "{blank:?}");
    }

    // The check also holds for a message inside a decision.
    let forged = json!({"type": "reset_name", "message": " "});
    assert!(serde_json::from_value::<Decision>(forged).is_err());
}

#[test]
fn category_ids_are_stable() {
    assert_eq!(
        ReportCategory::ALL.map(ReportCategory::id),
        [
            "harassment",
            "hate",
            "sexual",
            "child_safety",
            "personal_info",
            "spam",
            "name",
            "other",
        ]
    );
    for category in ReportCategory::ALL {
        assert_eq!(ReportCategory::from_id(category.id()), Some(category));
        assert_json(category, json!(category.id()));
    }
    for id in ["", "Hate", "hate ", "childSafety", "child-safety"] {
        assert_eq!(ReportCategory::from_id(id), None, "{id:?}");
    }
}

#[test]
fn other_stored_ids_are_stable() {
    assert_eq!(
        SanctionKind::ALL.map(SanctionKind::id),
        ["chat_mute", "ban"]
    );
    for kind in SanctionKind::ALL {
        assert_eq!(SanctionKind::from_id(kind.id()), Some(kind));
        assert_json(kind, json!(kind.id()));
    }
    assert_eq!(SanctionKind::from_id("Ban"), None);

    assert_eq!(
        ReportStatus::ALL.map(ReportStatus::id),
        ["open", "dismissed", "acted"]
    );
    for status in ReportStatus::ALL {
        assert_eq!(ReportStatus::from_id(status.id()), Some(status));
        assert_json(status, json!(status.id()));
    }
    assert_eq!(ReportStatus::from_id("closed"), None);

    assert_eq!(
        ModAction::ALL.map(ModAction::id),
        [
            "viewed",
            "dismissed",
            "name_reset",
            "sanctioned",
            "lifted",
            "moderator_added",
            "moderator_removed",
            "appeal_decided",
            "held",
            "released",
            "message_hidden",
        ]
    );
    for action in ModAction::ALL {
        assert_eq!(ModAction::from_id(action.id()), Some(action));
        assert_json(action, json!(action.id()));
    }
    assert_eq!(ModAction::from_id(""), None);
}

/// Each `ALL` is written by hand, and `from_id` only finds what is in it.
/// A new variant does not compile here until it gets an arm, and its arm
/// names its slot: `ALL[8]` does not compile while `ALL` has eight slots.
#[test]
fn every_variant_is_in_its_all() {
    // Book ch. 6 (exhaustive match): no `_` arm, so none can be forgotten.
    fn category_slot(category: ReportCategory) -> ReportCategory {
        match category {
            ReportCategory::Harassment => ReportCategory::ALL[0],
            ReportCategory::Hate => ReportCategory::ALL[1],
            ReportCategory::Sexual => ReportCategory::ALL[2],
            ReportCategory::ChildSafety => ReportCategory::ALL[3],
            ReportCategory::PersonalInfo => ReportCategory::ALL[4],
            ReportCategory::Spam => ReportCategory::ALL[5],
            ReportCategory::Name => ReportCategory::ALL[6],
            ReportCategory::Other => ReportCategory::ALL[7],
        }
    }
    fn kind_slot(kind: SanctionKind) -> SanctionKind {
        match kind {
            SanctionKind::ChatMute => SanctionKind::ALL[0],
            SanctionKind::Ban => SanctionKind::ALL[1],
        }
    }
    fn status_slot(status: ReportStatus) -> ReportStatus {
        match status {
            ReportStatus::Open => ReportStatus::ALL[0],
            ReportStatus::Dismissed => ReportStatus::ALL[1],
            ReportStatus::Acted => ReportStatus::ALL[2],
        }
    }
    fn action_slot(action: ModAction) -> ModAction {
        match action {
            ModAction::Viewed => ModAction::ALL[0],
            ModAction::Dismissed => ModAction::ALL[1],
            ModAction::NameReset => ModAction::ALL[2],
            ModAction::Sanctioned => ModAction::ALL[3],
            ModAction::Lifted => ModAction::ALL[4],
            ModAction::ModeratorAdded => ModAction::ALL[5],
            ModAction::ModeratorRemoved => ModAction::ALL[6],
            ModAction::AppealDecided => ModAction::ALL[7],
            ModAction::Held => ModAction::ALL[8],
            ModAction::Released => ModAction::ALL[9],
            ModAction::MessageHidden => ModAction::ALL[10],
        }
    }
    assert_eq!(ReportCategory::ALL.map(category_slot), ReportCategory::ALL);
    assert_eq!(SanctionKind::ALL.map(kind_slot), SanctionKind::ALL);
    assert_eq!(ReportStatus::ALL.map(status_slot), ReportStatus::ALL);
    assert_eq!(ModAction::ALL.map(action_slot), ModAction::ALL);
}

fn room(key: RoomKind, place: Option<&str>, lang: Lang, n: u32) -> ReportPlace {
    let place = place.map(|key| IslandRef::try_from(key.to_string()).unwrap());
    ReportPlace::Room {
        name: RoomName {
            key,
            n,
            lang,
            place,
        },
    }
}

#[test]
fn unknown_place_reads_as_other() {
    for (key, place) in [
        ("plaza:pt:1", room(RoomKind::Plaza, None, Lang::Pt, 1)),
        ("study:en:2", room(RoomKind::StudyRoom, None, Lang::En, 2)),
        (
            "island:java/jvm:pt:1",
            room(RoomKind::Island, Some("java/jvm"), Lang::Pt, 1),
        ),
        (
            "arena:java/jvm:en:2",
            room(RoomKind::Arena, Some("java/jvm"), Lang::En, 2),
        ),
        (
            "plaza:pt:4294967295",
            room(RoomKind::Plaza, None, Lang::Pt, u32::MAX),
        ),
    ] {
        assert_eq!(ReportPlace::from_key(key), place, "{key:?}");
    }

    for key in [
        "",
        ":",
        ":::",
        "plaza",
        "plaza:pt",
        // Unknown kind or language.
        "house:pt:1",
        "Plaza:pt:1",
        "plaza:es:1",
        "plaza::1",
        // Not a room number.
        "plaza:pt:0",
        "plaza:pt:",
        "plaza:pt:one",
        "plaza:pt:-1",
        "plaza:pt:4294967296",
        // `u32::from_str` takes these two, but no room is written so.
        "plaza:pt:+1",
        "plaza:pt:01",
        "plaza:pt: 1",
        // An extra part.
        "plaza:pt:1:2",
        "island:java/jvm:pt:1:2",
        // An island or an arena without its island, or with a bad one.
        "island:pt:1",
        "arena:en:2",
        "island::pt:1",
        "island:jvm:pt:1",
        "island:cobol/jvm:pt:1",
        "island:java/JVM:pt:1",
        // A plaza or a study room with one.
        "plaza:java/jvm:pt:1",
        "study:java/jvm:en:2",
    ] {
        assert_eq!(ReportPlace::from_key(key), ReportPlace::Other, "{key:?}");
    }

    // A direct conversation (ADR 059) has a key of its own, and no other.
    assert_eq!(ReportPlace::from_key("direct"), ReportPlace::Direct);
    assert_eq!(ReportPlace::from_key("direct:1"), ReportPlace::Other);

    // In JSON, a kind of place added later reads as `Other` too, whatever
    // data comes with it.
    let later = json!({"type": "direct_message", "with": {"name": "Ana"}});
    assert_eq!(
        serde_json::from_value::<ReportPlace>(later).unwrap(),
        ReportPlace::Other
    );
}

#[test]
fn a_lesson_chat_has_a_place_of_its_own() {
    let lesson = |lang| ReportPlace::Lesson {
        master: MasterId::new("paper-boats").unwrap(),
        lang,
    };
    for (key, lang) in [
        ("lesson:paper-boats:pt:1:0123456789abcdef", Lang::Pt),
        ("lesson:paper-boats:en:12:0000000000000000", Lang::En),
    ] {
        assert_eq!(ReportPlace::from_key(key), lesson(lang), "{key:?}");
    }

    for key in [
        "lesson",
        "lesson:paper-boats:en:1",
        "lesson:paper-boats:en:1:0123456789abcdef:2",
        "Lesson:paper-boats:en:1:0123456789abcdef",
        "lesson::en:1:0123456789abcdef",
        "lesson:Paper Boats:en:1:0123456789abcdef",
        "lesson:paper-boats:es:1:0123456789abcdef",
        "lesson:paper-boats:en:0:0123456789abcdef",
        "lesson:paper-boats:en:01:0123456789abcdef",
        "lesson:paper-boats:en:1:",
        "lesson:paper-boats:en:1:0123456789abcde",
        "lesson:paper-boats:en:1:0123456789abcdef0",
        "lesson:paper-boats:en:1:0123456789ABCDEF",
        "lesson:paper-boats:en:1:0123456789abcdeg",
        "lesson:paper-boats:en:1:+123456789abcdef",
    ] {
        assert_eq!(ReportPlace::from_key(key), ReportPlace::Other, "{key:?}");
    }

    let place = lesson(Lang::En);
    let json = json!({"type": "lesson", "master": "paper-boats", "lang": "en"});
    assert_eq!(serde_json::to_value(&place).unwrap(), json);
    assert_eq!(serde_json::from_value::<ReportPlace>(json).unwrap(), place);
}

fn ban_view() -> SanctionView {
    SanctionView {
        id: 7,
        kind: SanctionKind::Ban,
        rule: ReportCategory::Hate,
        starts_at: 1_000,
        ends_at: 87_400,
        lifted_at: None,
    }
}

#[test]
fn shapes_round_trip_json() {
    // The decisions a moderator sends.
    assert_json(Decision::Dismiss, json!({"type": "dismiss"}));
    assert_json(
        Decision::ResetName {
            message: message("Pick another name."),
        },
        json!({"type": "reset_name", "message": "Pick another name."}),
    );
    assert_json(
        Decision::Sanction {
            kind: SanctionKind::ChatMute,
            length: SanctionLength::Hours24,
            rule: ReportCategory::PersonalInfo,
            message: message("Do not share addresses."),
        },
        json!({
            "type": "sanction",
            "kind": "chat_mute",
            "length": "hours24",
            "rule": "personal_info",
            "message": "Do not share addresses.",
        }),
    );

    assert_json(Role::Moderator, json!("moderator"));
    assert_json(Role::Owner, json!("owner"));
    for (length, text) in [
        (SanctionLength::Hour1, "hour1"),
        (SanctionLength::Hours24, "hours24"),
        (SanctionLength::Day1, "day1"),
        (SanctionLength::Days7, "days7"),
        (SanctionLength::Days30, "days30"),
        (SanctionLength::Year1, "year1"),
    ] {
        assert_json(length, json!(text));
    }

    // The places.
    assert_json(ReportPlace::Other, json!({"type": "other"}));
    let arena = json!({
        "type": "room",
        "name": {"key": "room-arena", "n": 2, "lang": "en", "place": "java/jvm"},
    });
    assert_json(ReportPlace::from_key("arena:java/jvm:en:2"), arena.clone());

    // The queue, with and without a category.
    let summary = ReportSummary {
        id: 3,
        category: Some(ReportCategory::ChildSafety),
        reported_at: 1_700_000_000,
        place: ReportPlace::from_key("arena:java/jvm:en:2"),
    };
    assert_json(
        summary.clone(),
        json!({
            "id": 3,
            "category": "child_safety",
            "reported_at": 1_700_000_000,
            "place": arena,
        }),
    );
    assert_json(
        ReportSummary {
            category: None,
            place: ReportPlace::Other,
            ..summary
        },
        json!({"id": 3, "reported_at": 1_700_000_000, "place": {"type": "other"}}),
    );

    // Sanctions, active and lifted.
    let ban_json = json!({
        "id": 7,
        "kind": "ban",
        "rule": "hate",
        "starts_at": 1_000,
        "ends_at": 87_400,
    });
    assert_json(ban_view(), ban_json.clone());
    assert_json(
        SanctionView {
            lifted_at: Some(2_000),
            ..ban_view()
        },
        json!({
            "id": 7,
            "kind": "ban",
            "rule": "hate",
            "starts_at": 1_000,
            "ends_at": 87_400,
            "lifted_at": 2_000,
        }),
    );
    assert_json(
        OwnSanction {
            id: 7,
            kind: SanctionKind::Ban,
            rule: ReportCategory::Hate,
            message: "See you tomorrow.".to_string(),
            ends_at: 87_400,
        },
        json!({
            "id": 7,
            "kind": "ban",
            "rule": "hate",
            "message": "See you tomorrow.",
            "ends_at": 87_400,
        }),
    );

    // One report, full and with every optional part missing.
    let detail = ReportDetail {
        id: 3,
        category: Some(ReportCategory::Harassment),
        reported_at: 1_700_000_000,
        place: ReportPlace::Other,
        details: Some("again".to_string()),
        status: ReportStatus::Open,
        held: true,
        message: Some(MessageState::Hidden),
        context: vec![ContextLineView {
            sender: "Bia".to_string(),
            text: "go away".to_string(),
            at: 1_699_999_990,
            reported: true,
        }],
        reported: Some(ReportedPlayer {
            name: "Bia".to_string(),
            account_days: 12,
            sanctions: vec![ban_view()],
        }),
        held_name: None,
        reporter_name: "Ana".to_string(),
        reporter_dismissed: 2,
    };
    assert_json(
        detail.clone(),
        json!({
            "id": 3,
            "category": "harassment",
            "reported_at": 1_700_000_000,
            "place": {"type": "other"},
            "details": "again",
            "status": "open",
            "held": true,
            "message": "hidden",
            "context": [{
                "sender": "Bia",
                "text": "go away",
                "at": 1_699_999_990,
                "reported": true,
            }],
            "reported": {"name": "Bia", "account_days": 12, "sanctions": [ban_json]},
            "reporter_name": "Ana",
            "reporter_dismissed": 2,
        }),
    );
    assert_json(
        ReportDetail {
            reported: None,
            message: None,
            held_name: Some("Bia".into()),
            context: Vec::new(),
            ..detail.clone()
        },
        json!({
            "id": 3,
            "category": "harassment",
            "reported_at": 1_700_000_000,
            "place": {"type": "other"},
            "details": "again",
            "status": "open",
            "held": true,
            "context": [],
            "held_name": "Bia",
            "reporter_name": "Ana",
            "reporter_dismissed": 2,
        }),
    );
    assert_json(
        HeldSummary {
            id: 3,
            reported_at: 1_700_000_000,
            held_at: 1_700_000_500,
            status: ReportStatus::Acted,
            release_deletes: false,
        },
        json!({
            "id": 3,
            "reported_at": 1_700_000_000,
            "held_at": 1_700_000_500,
            "status": "acted",
            "release_deletes": false,
        }),
    );
    assert_json(
        ReportDetail {
            category: None,
            details: None,
            status: ReportStatus::Dismissed,
            held: false,
            message: Some(MessageState::Gone),
            context: Vec::new(),
            reported: None,
            reporter_dismissed: 0,
            ..detail
        },
        json!({
            "id": 3,
            "reported_at": 1_700_000_000,
            "place": {"type": "other"},
            "status": "dismissed",
            "held": false,
            "message": "gone",
            "context": [],
            "reporter_name": "Ana",
            "reporter_dismissed": 0,
        }),
    );

    assert_json(MessageState::Shown, json!("shown"));

    // The history, full and with every optional part missing.
    let entry = HistoryEntry {
        id: 9,
        at: 1_000,
        action: ModAction::Sanctioned,
        actor: Some("Mod".to_string()),
        target: Some("Bia".to_string()),
        report_id: Some(3),
        sanction: Some(ban_view()),
    };
    assert_json(
        entry.clone(),
        json!({
            "id": 9,
            "at": 1_000,
            "action": "sanctioned",
            "actor": "Mod",
            "target": "Bia",
            "report_id": 3,
            "sanction": ban_json,
        }),
    );
    assert_json(
        HistoryEntry {
            actor: None,
            target: None,
            report_id: None,
            sanction: None,
            ..entry
        },
        json!({"id": 9, "at": 1_000, "action": "sanctioned"}),
    );
}

#[test]
fn moderator_shapes_as_json() {
    assert_json(
        ModeratorView {
            handle: "3f2b8c1e-9a4d-4e7b-8c2a-1d0e5f6a7b8c".to_string(),
            name: "Ana".to_string(),
            appointed_at: 1_000,
        },
        json!({
            "handle": "3f2b8c1e-9a4d-4e7b-8c2a-1d0e5f6a7b8c",
            "name": "Ana",
            "appointed_at": 1_000,
        }),
    );
    let request = AppointRequest {
        login: "octocat".to_string(),
        confirm: true,
    };
    assert_json(
        request.clone(),
        json!({"login": "octocat", "confirm": true}),
    );
    assert!(!format!("{request:?}").contains("octocat"));
    assert_json(
        Appointment {
            name: "Ana".to_string(),
            stored: false,
        },
        json!({"name": "Ana", "stored": false}),
    );

    // Leaving `confirm` out never appoints, and a misspelt one is an error.
    let read = serde_json::from_str::<AppointRequest>;
    assert!(!read(r#"{"login": "octocat"}"#).unwrap().confirm);
    for bad in [
        "{}",
        r#"{"confirm": true}"#,
        r#"{"login": "octocat", "confrim": true}"#,
        r#"{"login": "octocat", "confirm": "true"}"#,
    ] {
        assert!(read(bad).is_err(), "{bad}");
    }
}

#[test]
fn appeal_text_is_cleaned_and_bounded() {
    let raw = "  it was \n a joke\u{202E}\0 ";
    assert_eq!(AppealText::parse(raw).unwrap().as_str(), "it was a joke");

    // 500 characters pass, whatever each takes: `é` has two bytes, and the
    // emoji four, or two units in the browser's own count.
    for one in ["é", "🦀"] {
        let max = one.repeat(MAX_APPEAL_CHARS);
        assert_eq!(max.chars().count(), 500);
        assert_eq!(AppealText::parse(&max).unwrap().as_str(), max);
        let over = format!("{max}{one}");
        assert_eq!(AppealText::parse(&over), Err(AppealTextError::TooLong));
    }
    for blank in ["", "   ", "\n\t", "\0", "\u{200B}\u{202E}", " \u{FE0F} "] {
        assert_eq!(
            AppealText::parse(blank),
            Err(AppealTextError::Empty),
            "{blank:?}"
        );
        // The check also holds for a text inside a request.
        let request = json!({"sanction": 7, "text": blank});
        assert!(serde_json::from_value::<AppealRequest>(request).is_err());
    }
}

#[test]
fn appeal_shapes_as_json() {
    assert_eq!(
        AppealOutcome::ALL.map(AppealOutcome::id),
        ["kept", "lifted"]
    );
    for outcome in AppealOutcome::ALL {
        assert_eq!(AppealOutcome::from_id(outcome.id()), Some(outcome));
        assert_json(outcome, json!(outcome.id()));
        assert_json(AppealDecision { outcome }, json!({"outcome": outcome.id()}));
    }
    assert_eq!(AppealOutcome::from_id("Kept"), None);

    let request = AppealRequest {
        sanction: 7,
        text: AppealText::parse("walrus").unwrap(),
    };
    assert_json(request.clone(), json!({"sanction": 7, "text": "walrus"}));
    let waiting = OwnAppeal {
        sanction: 7,
        kind: SanctionKind::Ban,
        sent_at: 1_500,
        outcome: None,
    };
    assert_json(
        waiting.clone(),
        json!({"sanction": 7, "kind": "ban", "sent_at": 1_500}),
    );
    assert_json(
        OwnAppeal {
            outcome: Some(AppealOutcome::Kept),
            ..waiting
        },
        json!({"sanction": 7, "kind": "ban", "sent_at": 1_500, "outcome": "kept"}),
    );
    let entry = AppealEntry {
        id: 7,
        name: "Ana".to_string(),
        sent_at: 1_500,
        text: "walrus".to_string(),
        sanction: ban_view(),
        message: "See you tomorrow.".to_string(),
        report_id: Some(3),
    };
    let view = serde_json::to_value(ban_view()).unwrap();
    let mut json = json!({
        "id": 7,
        "name": "Ana",
        "sent_at": 1_500,
        "text": "walrus",
        "sanction": view,
        "message": "See you tomorrow.",
        "report_id": 3,
    });
    assert_json(entry.clone(), json.clone());
    json.as_object_mut().unwrap().remove("report_id");
    assert_json(
        AppealEntry {
            report_id: None,
            ..entry.clone()
        },
        json,
    );

    // What holds the text never prints it.
    for printed in [
        format!("{:?}", request.text),
        format!("{request:?}"),
        format!("{entry:?}"),
    ] {
        for secret in ["walrus", "Ana", "tomorrow", "7"] {
            assert!(!printed.contains(secret), "{printed}");
        }
    }

    // A request with anything unknown in it is refused.
    let odd = json!({"sanction": 7, "text": "a", "kind": "ban"});
    assert!(serde_json::from_value::<AppealRequest>(odd).is_err());
    for odd in [
        json!({"outcome": "kept", "note": "a"}),
        json!({"outcome": "open"}),
    ] {
        assert!(serde_json::from_value::<AppealDecision>(odd).is_err());
    }
}

#[test]
fn own_report_shapes_as_json() {
    assert_eq!(
        ReportOutcome::ALL.map(ReportOutcome::id),
        ["open", "acted", "not_acted"]
    );
    for outcome in ReportOutcome::ALL {
        assert_eq!(ReportOutcome::from_id(outcome.id()), Some(outcome));
        assert_json(outcome, json!(outcome.id()));
    }
    assert_eq!(ReportOutcome::from_id("dismissed"), None);

    let own = OwnReport {
        id: 3,
        category: Some(ReportCategory::Spam),
        reported_at: 1_000,
        place: ReportPlace::Other,
        details: Some("again".to_string()),
        outcome: ReportOutcome::NotActed,
        new: true,
    };
    assert_json(
        own.clone(),
        json!({
            "id": 3,
            "category": "spam",
            "reported_at": 1_000,
            "place": {"type": "other"},
            "details": "again",
            "outcome": "not_acted",
            "new": true,
        }),
    );
    assert_json(
        OwnReport {
            category: None,
            details: None,
            outcome: ReportOutcome::Open,
            new: false,
            ..own
        },
        json!({
            "id": 3,
            "reported_at": 1_000,
            "place": {"type": "other"},
            "outcome": "open",
            "new": false,
        }),
    );
    assert_json(SeenRequest { ids: vec![3, 1] }, json!({"ids": [3, 1]}));
    for odd in [json!({}), json!({"ids": [1], "all": true}), json!([1])] {
        let read = serde_json::from_value::<SeenRequest>(odd.clone());
        assert!(read.is_err(), "{odd}");
    }
}

/// The page and the server are not updated in the same second: each side
/// reads what the other sent before the category and the mark existed.
#[test]
fn own_report_reads_across_versions() {
    /// The report as it was before.
    #[derive(Debug, PartialEq, Deserialize)]
    struct Before {
        id: i64,
        reported_at: u64,
        place: ReportPlace,
        #[serde(default)]
        details: Option<String>,
        outcome: ReportOutcome,
    }
    let sent_before = json!({
        "id": 3,
        "reported_at": 1_000,
        "place": {"type": "other"},
        "outcome": "acted",
    });
    let read: OwnReport = serde_json::from_value(sent_before).unwrap();
    let expected = OwnReport {
        id: 3,
        category: None,
        reported_at: 1_000,
        place: ReportPlace::Other,
        details: None,
        outcome: ReportOutcome::Acted,
        new: false,
    };
    assert_eq!(read, expected);

    let sent_now = OwnReport {
        category: Some(ReportCategory::Hate),
        new: true,
        ..expected
    };
    let json = serde_json::to_string(&sent_now).unwrap();
    let read: Before = serde_json::from_str(&json).unwrap();
    let expected = Before {
        id: 3,
        reported_at: 1_000,
        place: ReportPlace::Other,
        details: None,
        outcome: ReportOutcome::Acted,
    };
    assert_eq!(read, expected);
}

/// A category is a JSON string and nothing else, on its own and as the
/// rule of a moderator's decision.
#[test]
fn a_category_is_only_ever_a_string() {
    let decision = |rule: Value| {
        serde_json::from_value::<Decision>(json!({
            "type": "sanction",
            "kind": "ban",
            "length": "day1",
            "rule": rule,
            "message": "No spam.",
        }))
    };
    for category in ReportCategory::ALL {
        let id = category.id();
        assert_json(category, json!(id));
        assert!(decision(json!(id)).is_ok(), "{id}");

        let map = json!({ id: null });
        assert!(
            serde_json::from_value::<ReportCategory>(map.clone()).is_err(),
            "{map}"
        );
        assert!(decision(map.clone()).is_err(), "{map}");
    }
    for other in [json!("rude"), json!(["spam"]), json!(5), json!(null)] {
        assert!(decision(other.clone()).is_err(), "{other}");
    }
}

/// Only the ids are read, and only as strings.
#[test]
fn question_ids_are_a_closed_list() {
    let categories = QuestionCategory::ALL.map(QuestionCategory::id);
    assert_eq!(categories, ["wrong_answer", "unclear", "typo", "other"]);
    for category in QuestionCategory::ALL {
        assert_json(category, json!(category.id()));
    }
    let places = QuestionPlace::ALL.map(QuestionPlace::id);
    assert_eq!(places, ["chapter", "review", "boss"]);
    for place in QuestionPlace::ALL {
        assert_json(place, json!(place.id()));
    }
    for other in [
        json!("rude"),
        json!("Typo"),
        json!("Boss"),
        json!({ "typo": null }),
        json!({ "boss": null }),
        json!(null),
        json!(0),
    ] {
        assert!(
            serde_json::from_value::<QuestionCategory>(other.clone()).is_err(),
            "{other}"
        );
        assert!(
            serde_json::from_value::<QuestionPlace>(other.clone()).is_err(),
            "{other}"
        );
    }
}

#[test]
fn question_reports_json() {
    let report = QuestionReportView {
        id: 7,
        place: QuestionPlace::Chapter,
        category: QuestionCategory::Typo,
        reported_at: 1_790_000_000,
        text: Some("A letter is missing.".to_string()),
        same_version: true,
    };
    let bare = QuestionReportView {
        id: 9,
        place: QuestionPlace::Review,
        text: None,
        same_version: false,
        ..report.clone()
    };
    assert_json(
        QuestionReports {
            groups: vec![
                QuestionGroup {
                    source: "round-trip-time".to_string(),
                    question: "c1-q1".to_string(),
                    variant: Some("rust".to_string()),
                    lang: Lang::En,
                    open: 2,
                    reports: vec![report, bare.clone()],
                },
                QuestionGroup {
                    source: "lag-wraith".to_string(),
                    question: "p2-1".to_string(),
                    variant: None,
                    lang: Lang::Pt,
                    open: 3,
                    reports: vec![QuestionReportView {
                        place: QuestionPlace::Boss,
                        ..bare
                    }],
                },
            ],
            more: false,
        },
        json!({
            "groups": [
                {
                    "source": "round-trip-time",
                    "question": "c1-q1",
                    "variant": "rust",
                    "lang": "en",
                    "open": 2,
                    "reports": [
                        {
                            "id": 7,
                            "place": "chapter",
                            "category": "typo",
                            "reported_at": 1_790_000_000,
                            "text": "A letter is missing.",
                            "same_version": true,
                        },
                        {
                            "id": 9,
                            "place": "review",
                            "category": "typo",
                            "reported_at": 1_790_000_000,
                            "same_version": false,
                        },
                    ],
                },
                {
                    "source": "lag-wraith",
                    "question": "p2-1",
                    "lang": "pt",
                    "open": 3,
                    "reports": [{
                        "id": 9,
                        "place": "boss",
                        "category": "typo",
                        "reported_at": 1_790_000_000,
                        "same_version": false,
                    }],
                },
            ],
            "more": false,
        }),
    );
}
