//! The solo boss battle (M3 Task 14, ADR 033), played over the WebSocket
//! against synthetic fixtures (ADR 004): the study fixtures plus
//! `tests/fixtures/boss`, which gives the core's second island a boss.
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/it/study.rs`; each gets a fresh database with the migrations
//! applied. The battle's numbers are unit-tested in `shared::battle`.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use futures_util::{SinkExt, StreamExt};

use lambdaria_server::content::import;
use lambdaria_server::content::store::{Catalog, ContentStore};
use lambdaria_server::progress;
use lambdaria_shared::battle::BattleState;
use lambdaria_shared::content::{BossId, IslandRef, TechniqueId};
use lambdaria_shared::progress::{ChapterProgress, Missing, open_islands};
use lambdaria_shared::protocol::{ClientMsg, ErrorCode, Lang, Pick, ServerMsg, decode};
use lambdaria_shared::study::{
    BossLines, BossPick, BossRefusal, BossView, QuestionView, ReceiptKind, TicketView,
};
use sqlx::PgPool;
use tokio_tungstenite::tungstenite::Message;

use crate::support::chat::{FRAME_WAIT, account, join};
use crate::support::study::{
    Recorder, catalog, copy_tree, is_study, m, play_rtt_chapter_1, spawn_study_server, start,
    studier, study_settings, study_trees,
};

/// The fixture boss of the first island: one attack, one phase 2 item.
const LAG: &str = "lag-wraith";
/// The attack's right technique, and the other one `round-trip-time`
/// gives.
const LAG_RIGHT: &str = "set-timeouts";
const LAG_OTHER: &str = "measure-rtt";
const LAG_ATTACK_WHY: &str = "Without a timeout the page waits forever; set one and show an error.";
const LAG_P2_RIGHT: &str = "The wait for the reply";
const LAG_P2_WRONG: &str = "The DNS lookup";
const LAG_P2_WHY: &str =
    "The server's work happens between the request arriving and the reply leaving.";

/// The study fixtures with the boss fixtures on top, imported with the
/// quiz, and the active catalog.
async fn boss_catalog(pool: &PgPool) -> Arc<Catalog> {
    let (content, quiz) = study_trees();
    let extra = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/boss");
    copy_tree(&extra.join("content"), &content);
    copy_tree(&extra.join("quiz"), &quiz);
    import::run(pool, &content, Some(&quiz), None)
        .await
        .expect("the boss fixtures import");
    ContentStore::load_active(pool)
        .await
        .expect("the catalog loads")
}

fn b(id: &str) -> BossId {
    BossId::new(id).unwrap()
}

fn t(id: &str) -> TechniqueId {
    TechniqueId::new(id).unwrap()
}

fn island(key: &str) -> IslandRef {
    IslandRef::try_from(key.to_string()).unwrap()
}

fn start_boss(id: &str) -> ClientMsg {
    ClientMsg::StartBoss { boss: b(id) }
}

fn technique(id: &str) -> ClientMsg {
    ClientMsg::BossAnswer {
        pick: BossPick::Technique(t(id)),
    }
}

fn option(shown: u8) -> ClientMsg {
    ClientMsg::BossAnswer {
        pick: BossPick::Answer(Pick::Option(shown)),
    }
}

fn refused(reason: BossRefusal) -> ServerMsg {
    ServerMsg::BossRefused { reason, line: None }
}

fn locked(missing: Missing) -> ServerMsg {
    refused(BossRefusal::Locked { missing })
}

/// A `Locked` refusal of a boss that exists: it carries the boss's
/// `locked` line (M4).
fn locked_saying(missing: Missing, line: &str) -> ServerMsg {
    ServerMsg::BossRefused {
        reason: BossRefusal::Locked { missing },
        line: Some(line.to_string()),
    }
}

/// The lag wraith's and the sort golem's `locked` lines, in English.
const LAG_LOCKED: &str = "Learn to time a round trip first.";
const SORT_LOCKED: &str = "Learn to sort first.";

fn state(hp: u8, coffees: u8, boss_life: u32, phase: u8) -> BattleState {
    BattleState {
        hp,
        coffees,
        boss_life,
        total: 2,
        phase,
    }
}

/// Stores `round-trip-time` as done for the account: the lag wraith's
/// only requirement.
async fn rtt_done(pool: &PgPool, account: i64) {
    let chapters = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    progress::save_chapters(pool, account, &m("round-trip-time"), chapters, None)
        .await
        .unwrap();
}

async fn victories(pool: &PgPool, account: i64) -> i64 {
    let (n,): (i64,) = sqlx::query_as("SELECT count(*) FROM boss_victories WHERE account_id = $1")
        .bind(account)
        .fetch_one(pool)
        .await
        .unwrap();
    n
}

/// The options of an attack turn.
fn attack_options(turn: &ServerMsg) -> &[TechniqueId] {
    match turn {
        ServerMsg::BossTurn {
            view: BossView::Attack { options, .. },
            ..
        } => options,
        other => panic!("expected an attack turn, got {other:?}"),
    }
}

/// Where the option `text` is shown in a phase 2 question turn.
fn shown(turn: &ServerMsg, text: &str) -> u8 {
    let options = match turn {
        ServerMsg::BossTurn {
            view:
                BossView::Question {
                    view: QuestionView::Choice { options, .. },
                    ..
                },
            ..
        } => options,
        other => panic!("expected a choice question turn, got {other:?}"),
    };
    let at = options.iter().position(|option| option == text);
    u8::try_from(at.expect("the option is shown")).unwrap()
}

/// Starts the lag wraith and answers everything right. Returns the
/// `BossOver`.
async fn beat_lag(rec: &mut Recorder) -> ServerMsg {
    beat(rec, LAG, LAG_RIGHT, LAG_P2_RIGHT).await
}

/// Starts `boss`, whose one attack is beaten by `right` and whose one
/// phase 2 item by the option `p2_right`, and answers everything right.
/// Returns the `BossOver`.
async fn beat(rec: &mut Recorder, boss: &str, right: &str, p2_right: &str) -> ServerMsg {
    let started = rec.ask(start_boss(boss)).await;
    assert!(
        matches!(started, ServerMsg::BossStarted { .. }),
        "{started:?}"
    );
    let turn = rec.next().await;
    assert!(attack_options(&turn).contains(&t(right)));
    let hit = rec.ask(technique(right)).await;
    assert!(
        matches!(hit, ServerMsg::BossResult { right: true, .. }),
        "{hit:?}"
    );
    let question = rec.next().await;
    let won = rec.ask(option(shown(&question, p2_right))).await;
    assert!(
        matches!(won, ServerMsg::BossResult { right: true, .. }),
        "{won:?}"
    );
    rec.next().await
}

#[sqlx::test]
async fn boss_locked_until_masters_done(pool: PgPool) {
    let bosses = boss_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(bosses)).await;
    let (id, cookie) = account(&pool, "ada", Lang::En, 0).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    // Nothing to answer or drink without a fight.
    assert_eq!(
        rec.ask(technique(LAG_RIGHT)).await,
        refused(BossRefusal::NoBattle)
    );
    assert_eq!(
        rec.ask(ClientMsg::DrinkCoffee).await,
        refused(BossRefusal::NoBattle)
    );
    // The boss needs its masters; the next island's boss needs its island.
    assert_eq!(
        rec.ask(start_boss(LAG)).await,
        locked_saying(Missing::Masters(vec![m("round-trip-time")]), LAG_LOCKED)
    );
    assert_eq!(
        rec.ask(start_boss("sort-golem")).await,
        locked_saying(
            Missing::IslandLocked(island("core/algorithms")),
            SORT_LOCKED
        )
    );
    assert_eq!(
        rec.ask(start_boss("no-such-boss")).await,
        locked(Missing::UnknownBoss)
    );

    // Done on another tab: the progress is read again at `StartBoss`.
    rtt_done(&pool, id).await;
    assert!(matches!(
        rec.ask(start_boss(LAG)).await,
        ServerMsg::BossStarted { boss, state: started, .. }
            if boss == b(LAG) && started == state(100, 2, 2, 1)
    ));
    let turn = rec.next().await;
    assert!(
        matches!(
            turn,
            ServerMsg::BossTurn {
                view: BossView::Attack { .. },
                ..
            }
        ),
        "{turn:?}"
    );

    // Content imported without the quiz: nothing can be judged.
    let plain = catalog(&pool, false).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(plain)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;
    assert_eq!(
        rec.ask(start_boss(LAG)).await,
        refused(BossRefusal::AssessmentUnavailable)
    );
}

#[sqlx::test]
async fn options_include_right_technique_at_most_8(pool: PgPool) {
    let catalog = boss_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (id, cookie) = account(&pool, "ada", Lang::En, 0).await;
    rtt_done(&pool, id).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    rec.ask(start_boss(LAG)).await;
    let turn = rec.next().await;
    let ServerMsg::BossTurn {
        view:
            BossView::Attack {
                id: attack,
                name,
                options,
                ..
            },
        ..
    } = &turn
    else {
        panic!("expected an attack turn, got {turn:?}");
    };
    assert_eq!(attack, "endless-spinner");
    assert_eq!(name, "Endless Spinner");
    // The player's techniques of this island, the right one among them,
    // each once, at most 8.
    let set: BTreeSet<&TechniqueId> = options.iter().collect();
    assert_eq!(set.len(), options.len(), "{options:?}");
    assert!(options.len() <= 8);
    assert_eq!(set, BTreeSet::from([&t(LAG_OTHER), &t(LAG_RIGHT)]));

    // Asked again after a wrong answer, the right one is still there.
    rec.ask(technique(LAG_OTHER)).await;
    let again = rec.next().await;
    assert!(attack_options(&again).contains(&t(LAG_RIGHT)));
}

#[sqlx::test]
async fn right_technique_only_in_result(pool: PgPool) {
    let catalog = boss_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (id, cookie) = account(&pool, "ada", Lang::En, 0).await;
    rtt_done(&pool, id).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    rec.ask(start_boss(LAG)).await;
    rec.next().await;
    // The attack turn has exactly the card and the options: nothing says
    // which option is right, and the explanation is not sent yet.
    let turn: serde_json::Value =
        serde_json::from_str(rec.received().last().unwrap()).expect("JSON");
    let keys: BTreeSet<&str> = turn["msg"]["view"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    // The fixture's attack is a ticket: its header (M4) is there too.
    assert_eq!(
        keys,
        BTreeSet::from([
            "kind", "id", "format", "name", "title", "text", "options", "ticket"
        ])
    );
    let before = rec.received().join("\n");
    assert!(!before.contains(LAG_ATTACK_WHY));
    assert!(!before.contains("reveal"));

    // A wrong answer reveals the right technique and the why, and the
    // attack comes back (it is the only one).
    assert_eq!(
        rec.ask(technique(LAG_OTHER)).await,
        ServerMsg::BossResult {
            right: false,
            reveal: BossPick::Technique(t(LAG_RIGHT)),
            why: LAG_ATTACK_WHY.to_string(),
            state: state(75, 2, 2, 1),
        }
    );
    let again = rec.next().await;
    assert!(attack_options(&again).contains(&t(LAG_RIGHT)));
    assert_eq!(
        rec.ask(technique(LAG_RIGHT)).await,
        ServerMsg::BossResult {
            right: true,
            reveal: BossPick::Technique(t(LAG_RIGHT)),
            why: LAG_ATTACK_WHY.to_string(),
            state: state(75, 2, 1, 2),
        }
    );

    // Phase 2: the question carries no key and no why.
    let question = rec.next().await;
    let sent = rec.received().last().unwrap().to_string();
    assert!(!sent.contains(LAG_P2_WHY), "{sent}");
    assert!(!sent.contains("answer"), "{sent}");
    let right_at = shown(&question, LAG_P2_RIGHT);
    assert_eq!(
        rec.ask(option(shown(&question, LAG_P2_WRONG))).await,
        ServerMsg::BossResult {
            right: false,
            reveal: BossPick::Answer(Pick::Option(right_at)),
            why: LAG_P2_WHY.to_string(),
            state: state(50, 2, 1, 2),
        }
    );
    // Asked again, reshuffled; a right answer now wins.
    let question = rec.next().await;
    rec.ask(option(shown(&question, LAG_P2_RIGHT))).await;
    assert!(matches!(
        rec.next().await,
        ServerMsg::BossOver { won: true, .. }
    ));
}

#[sqlx::test]
async fn victory_records_and_opens_next_island(pool: PgPool) {
    let catalog = boss_catalog(&pool).await;
    let outline = catalog.rules_outline().unwrap().clone();
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (id, cookie) = account(&pool, "ada", Lang::En, 0).await;
    rtt_done(&pool, id).await;
    let (mut rec, _, snapshot) = studier(addr, Some(&cookie)).await;
    let before = snapshot.unwrap().progress;
    assert!(!open_islands(&outline, &before).contains(&island("core/algorithms")));

    rec.ask(start_boss(LAG)).await;
    rec.next().await;
    // A wrong answer, then both coffees' rules: the first heals what was
    // lost, the second is refused at full health.
    rec.ask(technique(LAG_OTHER)).await;
    rec.next().await;
    assert_eq!(
        rec.ask(ClientMsg::DrinkCoffee).await,
        ServerMsg::BossCoffee {
            healed: 25,
            state: state(100, 1, 2, 1),
        }
    );
    assert_eq!(
        rec.ask(ClientMsg::DrinkCoffee).await,
        refused(BossRefusal::NoCoffee)
    );
    // The coffee did not use the turn: the attack is still the one to
    // answer.
    rec.ask(technique(LAG_RIGHT)).await;
    let question = rec.next().await;
    rec.ask(option(shown(&question, LAG_P2_RIGHT))).await;
    assert_eq!(
        rec.next().await,
        ServerMsg::BossOver {
            won: true,
            state: state(100, 1, 0, 2),
            receipt: None,
            boss: Some(b(LAG)),
        }
    );
    let ServerMsg::Progress { progress: view } = rec.next().await else {
        panic!("expected the progress after the victory");
    };
    assert!(view.progress.bosses.contains(&b(LAG)));
    assert_eq!(victories(&pool, id).await, 1);
    // Beating the island's only boss opened the next island: its boss now
    // needs only its master.
    assert!(open_islands(&outline, &view.progress).contains(&island("core/algorithms")));
    assert_eq!(
        rec.next().await,
        ServerMsg::IslandOpened {
            island: island("core/algorithms")
        }
    );
    assert_eq!(
        rec.ask(start_boss("sort-golem")).await,
        locked_saying(Missing::Masters(vec![m("sorting")]), SORT_LOCKED)
    );

    // A beaten boss can be fought again; nothing more is recorded.
    assert!(matches!(
        beat_lag(&mut rec).await,
        ServerMsg::BossOver { won: true, .. }
    ));
    let ServerMsg::Progress { progress: again } = rec.next().await else {
        panic!("expected the progress after the second victory");
    };
    assert_eq!(again, view);
    assert_eq!(victories(&pool, id).await, 1);
}

#[sqlx::test]
async fn guest_boss_gives_receipt(pool: PgPool) {
    let catalog = boss_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;

    // A guest finishes the master on this connection, then beats the boss.
    let (mut rec, ..) = studier(addr, None).await;
    let ServerMsg::ChapterDone {
        receipt: Some(chapter),
        ..
    } = play_rtt_chapter_1(&mut rec).await
    else {
        panic!("expected a ChapterDone with a receipt");
    };
    let ServerMsg::BossOver {
        won: true,
        receipt: Some(boss),
        ..
    } = beat_lag(&mut rec).await
    else {
        panic!("expected a won BossOver with a receipt");
    };
    assert_eq!(boss.kind, ReceiptKind::Boss { boss: b(LAG) });
    assert_eq!(boss.mac.len(), 64, "{boss:?}");
    // Nothing is stored for a guest.
    let (rows,): (i64,) = sqlx::query_as("SELECT count(*) FROM boss_victories")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);

    // On a new connection, the receipts bring the victory back.
    let (mut rec, ..) = studier(addr, None).await;
    let ServerMsg::Progress { progress: view } = rec
        .ask(ClientMsg::GuestProgress {
            receipts: vec![chapter, boss],
        })
        .await
    else {
        panic!("expected the progress after GuestProgress");
    };
    assert_eq!(view.progress.bosses, BTreeSet::from([b(LAG)]));
}

#[sqlx::test]
async fn boss_on_other_island_for_guest_is_refused(pool: PgPool) {
    let catalog = boss_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, None).await;
    assert_eq!(
        rec.ask(start_boss("sort-golem")).await,
        refused(BossRefusal::SignInToPlay)
    );
    // The first island's boss is the guest's to earn.
    assert_eq!(
        rec.ask(start_boss(LAG)).await,
        locked_saying(Missing::Masters(vec![m("round-trip-time")]), LAG_LOCKED)
    );
}

#[sqlx::test]
async fn defeat_and_leaving_record_nothing(pool: PgPool) {
    let catalog = boss_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (id, cookie) = account(&pool, "ada", Lang::En, 0).await;
    rtt_done(&pool, id).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    // Four wrong answers: 100 health, 25 each.
    rec.ask(start_boss(LAG)).await;
    rec.next().await;
    for hp in [75, 50, 25] {
        let result = rec.ask(technique(LAG_OTHER)).await;
        assert!(
            matches!(&result, ServerMsg::BossResult { right: false, state, .. } if state.hp == hp),
            "{result:?}"
        );
        rec.next().await;
    }
    rec.ask(technique(LAG_OTHER)).await;
    assert_eq!(
        rec.next().await,
        ServerMsg::BossOver {
            won: false,
            state: state(0, 2, 2, 1),
            receipt: None,
            boss: Some(b(LAG)),
        }
    );
    assert_eq!(
        rec.ask(technique(LAG_RIGHT)).await,
        refused(BossRefusal::NoBattle)
    );

    // Leaving ends the fight.
    rec.ask(start_boss(LAG)).await;
    rec.next().await;
    rec.send(ClientMsg::LeaveBoss).await;
    assert_eq!(
        rec.ask(ClientMsg::DrinkCoffee).await,
        refused(BossRefusal::NoBattle)
    );
    // So does starting a chapter.
    rec.ask(start_boss(LAG)).await;
    rec.next().await;
    assert!(matches!(
        rec.ask(start("round-trip-time", 1)).await,
        ServerMsg::ChapterStarted { .. }
    ));
    assert_eq!(
        rec.ask(technique(LAG_RIGHT)).await,
        refused(BossRefusal::NoBattle)
    );
    assert_eq!(victories(&pool, id).await, 0);
}

/// A pick the current item did not offer is refused with `InvalidPick`
/// (board row 384): no health lost, nothing requeued, no new turn. A
/// valid pick afterwards is judged as usual.
#[sqlx::test]
async fn invalid_pick_is_refused_and_costs_nothing(pool: PgPool) {
    let catalog = boss_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (id, cookie) = account(&pool, "ada", Lang::En, 0).await;
    rtt_done(&pool, id).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    rec.ask(start_boss(LAG)).await;
    let turn = rec.next().await;
    // Phase 1: a technique not among the buttons, and a phase 2 answer.
    assert!(!attack_options(&turn).contains(&t("not-offered")));
    let invalid_attack = [
        technique("not-offered"),
        option(0),
        ClientMsg::BossAnswer {
            pick: BossPick::Answer(Pick::Line(1)),
        },
    ];
    for pick in invalid_attack {
        assert_eq!(rec.ask(pick).await, refused(BossRefusal::InvalidPick));
    }
    // Nothing changed: a valid wrong answer costs only its own 25.
    assert!(matches!(
        rec.ask(technique(LAG_OTHER)).await,
        ServerMsg::BossResult { right: false, state: s, .. } if s == state(75, 2, 2, 1)
    ));
    rec.next().await;
    assert!(matches!(
        rec.ask(technique(LAG_RIGHT)).await,
        ServerMsg::BossResult { right: true, state: s, .. } if s == state(75, 2, 1, 2)
    ));

    // Phase 2, a `choice` question: an option past the last one shown, a
    // line, and a technique.
    let question = rec.next().await;
    let invalid_question = [
        option(99),
        ClientMsg::BossAnswer {
            pick: BossPick::Answer(Pick::Line(1)),
        },
        technique(LAG_RIGHT),
    ];
    for pick in invalid_question {
        assert_eq!(rec.ask(pick).await, refused(BossRefusal::InvalidPick));
    }
    // The same asking is still open: its right option wins.
    assert!(matches!(
        rec.ask(option(shown(&question, LAG_P2_RIGHT))).await,
        ServerMsg::BossResult { right: true, state: s, .. } if s == state(75, 2, 0, 2)
    ));
    assert!(matches!(
        rec.next().await,
        ServerMsg::BossOver { won: true, .. }
    ));
}

/// A boss id longer than `boss::MAX_BOSS_ID_LEN` (64 bytes) is refused as unknown before
/// any lookup (board row 384). The server here has no catalog, so a
/// lookup would answer `AssessmentUnavailable`: `UnknownBoss` proves the
/// long id never got that far.
#[sqlx::test]
async fn long_boss_id_is_unknown_before_lookup(pool: PgPool) {
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), None).await;
    let (_, cookie) = account(&pool, "ada", Lang::En, 0).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    for len in [5000, 65] {
        assert_eq!(
            rec.ask(start_boss(&"a".repeat(len))).await,
            locked(Missing::UnknownBoss),
            "{len}"
        );
    }
    // At the limit, the id goes the normal way.
    assert_eq!(
        rec.ask(start_boss(&"a".repeat(64))).await,
        refused(BossRefusal::AssessmentUnavailable)
    );

    // With the catalog, an unknown id at the limit is `UnknownBoss` from
    // the normal lookup.
    let catalog = boss_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;
    assert_eq!(
        rec.ask(start_boss(&"a".repeat(64))).await,
        locked(Missing::UnknownBoss)
    );
}

/// Sends `text` as is, and returns the next frame that is a study frame
/// or an `Error` (`Recorder::next` skips errors, which would look like no
/// reply at all).
async fn ask_raw(rec: &mut Recorder, text: &str) -> ServerMsg {
    rec.client
        .send(Message::text(text.to_string()))
        .await
        .unwrap();
    loop {
        let frame = tokio::time::timeout(FRAME_WAIT, rec.client.next())
            .await
            .expect("a frame within FRAME_WAIT");
        let Some(Ok(Message::Text(text))) = frame else {
            panic!("expected a text frame, got {frame:?}");
        };
        let msg: ServerMsg = decode(&text).unwrap();
        if is_study(&msg) || matches!(msg, ServerMsg::Error { .. }) {
            return msg;
        }
    }
}

/// `start_boss` follows the rest of the protocol (board row 384): an
/// unknown extra field is ignored, as serde does for every message
/// (none uses `deny_unknown_fields`), and a frame that does not decode
/// gets `Error { BadMessage }`, as any other undecodable frame does.
#[sqlx::test]
async fn start_boss_frames_follow_the_protocol(pool: PgPool) {
    let catalog = boss_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (id, cookie) = account(&pool, "ada", Lang::En, 0).await;
    rtt_done(&pool, id).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    // Unknown fields in the message and in the envelope.
    let extra = [
        r#"{"v":2,"msg":{"type":"start_boss","boss":"lag-wraith","extra":{"a":[1,2]}}}"#,
        r#"{"v":2,"msg":{"extra":true,"type":"start_boss","boss":"lag-wraith"}}"#,
        r#"{"v":2,"msg":{"type":"start_boss","boss":"lag-wraith"},"extra":1}"#,
    ];
    for frame in extra {
        let started = ask_raw(&mut rec, frame).await;
        assert!(
            matches!(
                &started,
                ServerMsg::BossStarted { boss, state: at, .. }
                    if *boss == b(LAG) && *at == state(100, 2, 2, 1)
            ),
            "{frame}: {started:?}"
        );
        rec.next().await;
    }
    // The same for the other study messages, for comparison.
    let chapter =
        r#"{"v":2,"msg":{"type":"start_chapter","master":"round-trip-time","chapter":1,"x":0}}"#;
    assert!(matches!(
        ask_raw(&mut rec, chapter).await,
        ServerMsg::ChapterStarted { .. }
    ));

    // Undecodable: an id that is not kebab-case, no id, a duplicate field.
    let bad = [
        r#"{"v":2,"msg":{"type":"start_boss","boss":"Lag Wraith"}}"#,
        r#"{"v":2,"msg":{"type":"start_boss"}}"#,
        r#"{"v":2,"msg":{"type":"start_boss","boss":"lag-wraith","boss":"lag-wraith"}}"#,
    ];
    for frame in bad {
        assert_eq!(
            ask_raw(&mut rec, frame).await,
            ServerMsg::Error {
                code: ErrorCode::BadMessage
            },
            "{frame}"
        );
    }
}

/// The JVM's bosses (the real content ids, over synthetic fixtures), the
/// technique that beats their attack, and their phase 2 answer.
const JVM_FIRST: &str = "jvm-golem";
const JVM_LAST: &str = "jvm-null-pointer";
const JVM_RIGHT: &str = "warm-up-before-ready";
const JVM_P2_RIGHT: &str = "Bytecode";

/// The boss fixtures with the Java fixtures on top (`tests/fixtures/java`:
/// `java/jvm` with its two bosses, then `java/spring`), imported with
/// the quiz, and the active catalog.
async fn java_catalog(pool: &PgPool) -> Arc<Catalog> {
    let (content, quiz) = study_trees();
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    for extra in ["boss", "java"] {
        copy_tree(&fixtures.join(extra).join("content"), &content);
        copy_tree(&fixtures.join(extra).join("quiz"), &quiz);
    }
    import::run(pool, &content, Some(&quiz), None)
        .await
        .expect("the Java fixtures import");
    ContentStore::load_active(pool)
        .await
        .expect("the catalog loads")
}

/// Asserts that nothing study-related is waiting before the answer to a
/// probe: an `IslandOpened` sent after the last frame read would come
/// first. `DrinkCoffee` with no fight answers `NoBattle` and changes
/// nothing.
async fn assert_nothing_pending(rec: &mut Recorder) {
    assert_eq!(
        rec.ask(ClientMsg::DrinkCoffee).await,
        refused(BossRefusal::NoBattle)
    );
}

/// A won and a lost `BossOver` both name the boss fought.
#[sqlx::test]
async fn boss_over_names_the_boss(pool: PgPool) {
    let catalog = boss_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (id, cookie) = account(&pool, "ada", Lang::En, 0).await;
    rtt_done(&pool, id).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    let ServerMsg::BossOver {
        won: true, boss, ..
    } = beat_lag(&mut rec).await
    else {
        panic!("expected a won BossOver");
    };
    assert_eq!(boss, Some(b(LAG)));
    // The wire carries it too.
    let over = rec
        .received()
        .into_iter()
        .find(|frame| frame.contains("boss_over"))
        .unwrap()
        .to_string();
    assert!(over.contains(r#""boss":"lag-wraith""#), "{over}");
    // The victory's progress and the island it opened.
    assert!(matches!(rec.next().await, ServerMsg::Progress { .. }));
    assert!(matches!(rec.next().await, ServerMsg::IslandOpened { .. }));

    // A defeat: four wrong answers.
    rec.ask(start_boss(LAG)).await;
    rec.next().await;
    for _ in 0..3 {
        rec.ask(technique(LAG_OTHER)).await;
        rec.next().await;
    }
    rec.ask(technique(LAG_OTHER)).await;
    let ServerMsg::BossOver {
        won: false, boss, ..
    } = rec.next().await
    else {
        panic!("expected a lost BossOver");
    };
    assert_eq!(boss, Some(b(LAG)));
}

/// An account beating the JVM's first boss opens nothing; beating its
/// last one opens Spring, announced after the new progress.
#[sqlx::test]
async fn island_opened_after_last_boss(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (id, cookie) = account(&pool, "ada", Lang::En, 0).await;
    let chapters = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    progress::save_chapters(&pool, id, &m("java-code-to-jvm"), chapters, None)
        .await
        .unwrap();
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    let over = beat(&mut rec, JVM_FIRST, JVM_RIGHT, JVM_P2_RIGHT).await;
    assert!(
        matches!(over, ServerMsg::BossOver { won: true, .. }),
        "{over:?}"
    );
    assert!(matches!(rec.next().await, ServerMsg::Progress { .. }));
    assert_nothing_pending(&mut rec).await;

    let over = beat(&mut rec, JVM_LAST, JVM_RIGHT, JVM_P2_RIGHT).await;
    assert!(
        matches!(&over, ServerMsg::BossOver { won: true, boss: Some(boss), .. } if *boss == b(JVM_LAST)),
        "{over:?}"
    );
    let ServerMsg::Progress { progress: view } = rec.next().await else {
        panic!("expected the progress before IslandOpened");
    };
    assert!(view.progress.bosses.contains(&b(JVM_LAST)));
    assert_eq!(
        rec.next().await,
        ServerMsg::IslandOpened {
            island: island("java/spring")
        }
    );
    assert_nothing_pending(&mut rec).await;
}

/// A boss beaten again opens nothing, so no `IslandOpened` is sent.
#[sqlx::test]
async fn no_island_opened_on_refight(pool: PgPool) {
    let catalog = boss_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (id, cookie) = account(&pool, "ada", Lang::En, 0).await;
    rtt_done(&pool, id).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    beat_lag(&mut rec).await;
    assert!(matches!(rec.next().await, ServerMsg::Progress { .. }));
    assert!(matches!(rec.next().await, ServerMsg::IslandOpened { .. }));

    let again = beat_lag(&mut rec).await;
    assert!(
        matches!(again, ServerMsg::BossOver { won: true, .. }),
        "{again:?}"
    );
    assert!(matches!(rec.next().await, ServerMsg::Progress { .. }));
    assert_nothing_pending(&mut rec).await;

    // The same for a guest: the second victory sends no notice.
    let (mut rec, ..) = studier(addr, None).await;
    play_rtt_chapter_1(&mut rec).await;
    beat_lag(&mut rec).await;
    assert!(matches!(rec.next().await, ServerMsg::IslandOpened { .. }));
    beat_lag(&mut rec).await;
    assert_nothing_pending(&mut rec).await;
}

/// A guest's victory that opens an island says so right after the
/// `BossOver` (a guest gets no `Progress` frame there).
#[sqlx::test]
async fn guest_victory_sends_island_opened(pool: PgPool) {
    let catalog = boss_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, None).await;
    play_rtt_chapter_1(&mut rec).await;

    let over = beat_lag(&mut rec).await;
    assert!(
        matches!(
            &over,
            ServerMsg::BossOver { won: true, receipt: Some(_), boss: Some(boss), .. } if *boss == b(LAG)
        ),
        "{over:?}"
    );
    assert_eq!(
        rec.next().await,
        ServerMsg::IslandOpened {
            island: island("core/algorithms")
        }
    );
    assert_nothing_pending(&mut rec).await;
}

// ---------------------------------------------------------------------------
// M4 Task 3: the boss's lines, the turn's counters, a ticket's header and
// a choice's code. None of them is an answer (ADR 004, ADR 033).
// ---------------------------------------------------------------------------

/// The boss fixtures with `tests/fixtures/boss-items` on top: the lag
/// wraith with two attacks (a ticket and a stack trace) and two phase 2
/// items (a plain choice and one with code), imported with the quiz.
async fn items_catalog(pool: &PgPool) -> Arc<Catalog> {
    let (content, quiz) = study_trees();
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    for extra in ["boss", "boss-items"] {
        let tree = fixtures.join(extra);
        if tree.join("content").exists() {
            copy_tree(&tree.join("content"), &content);
        }
        copy_tree(&tree.join("quiz"), &quiz);
    }
    import::run(pool, &content, Some(&quiz), None)
        .await
        .expect("the boss item fixtures import");
    ContentStore::load_active(pool)
        .await
        .expect("the catalog loads")
}

/// The `boss-items` lag wraith: each attack's id, right technique and why,
/// and each phase 2 item's right and wrong option and why (English).
const ITEMS_ATTACKS: [(&str, &str, &str); 2] = [
    (
        "endless-spinner",
        LAG_RIGHT,
        "Without a timeout the page waits forever; set one and show an error.",
    ),
    (
        "slow-echo",
        LAG_OTHER,
        "Measure the round trip before blaming the server.",
    ),
];
const ITEMS_P2: [(&str, &str, &str, &str); 2] = [
    ("p2-1", LAG_P2_RIGHT, LAG_P2_WRONG, LAG_P2_WHY),
    (
        "p2-2",
        "client.call(Duration.ofSeconds(2));",
        "client.call();",
        "A call with a deadline gives up instead of waiting forever.",
    ),
];

/// The right technique of the attack `id` of the `boss-items` wraith, and
/// a wrong one it offers.
fn items_attack(id: &str) -> (&'static str, &'static str) {
    let (_, right, _) = ITEMS_ATTACKS
        .iter()
        .find(|(attack, ..)| *attack == id)
        .expect("a fixture attack");
    let wrong = if *right == LAG_RIGHT {
        LAG_OTHER
    } else {
        LAG_RIGHT
    };
    (right, wrong)
}

/// The right and the wrong option of the phase 2 item `id`.
fn items_question(id: &str) -> (&'static str, &'static str) {
    let (_, right, wrong, _) = ITEMS_P2
        .iter()
        .find(|(item, ..)| *item == id)
        .expect("a fixture item");
    (right, wrong)
}

/// The `n`, `of` and `phase` of a `BossTurn`.
fn counts(turn: &ServerMsg) -> (u8, u8, u8) {
    match turn {
        ServerMsg::BossTurn { n, of, phase, .. } => (*n, *of, *phase),
        other => panic!("expected a turn, got {other:?}"),
    }
}

/// The id of the item a `BossTurn` asks.
fn turn_id(turn: &ServerMsg) -> String {
    match turn {
        ServerMsg::BossTurn {
            view: BossView::Attack { id, .. },
            ..
        } => id.clone(),
        ServerMsg::BossTurn {
            view: BossView::Question { id, .. },
            ..
        } => id.as_str().to_string(),
        other => panic!("expected a turn, got {other:?}"),
    }
}

/// Answers the item `turn` asks, right or wrong, and returns the result.
async fn answer_turn(rec: &mut Recorder, turn: &ServerMsg, right: bool) -> ServerMsg {
    let id = turn_id(turn);
    let msg = match turn {
        ServerMsg::BossTurn {
            view: BossView::Attack { .. },
            ..
        } => {
            let (good, bad) = items_attack(&id);
            technique(if right { good } else { bad })
        }
        _ => {
            let (good, bad) = items_question(&id);
            option(shown(turn, if right { good } else { bad }))
        }
    };
    let result = rec.ask(msg).await;
    assert!(
        matches!(result, ServerMsg::BossResult { right: r, .. } if r == right),
        "{result:?}"
    );
    result
}

/// An account that has done `round-trip-time`, joined in `lang`.
async fn rtt_player(pool: &PgPool, addr: std::net::SocketAddr, name: &str, lang: Lang) -> Recorder {
    let (id, cookie) = account(pool, name, lang, 0).await;
    rtt_done(pool, id).await;
    Recorder::new(join(addr, Some(&cookie), lang).await.client)
}

fn lines(start: &str, phase2: &str, defeat: &str, victory: &str) -> BossLines {
    BossLines {
        start: start.to_string(),
        phase2: phase2.to_string(),
        defeat: defeat.to_string(),
        victory: victory.to_string(),
    }
}

/// `BossStarted` carries the boss's four fight lines in the player's
/// language: English for an English player, Portuguese for a Portuguese
/// one.
// Book ch. 11 (tests): one test per behavior, each over a fresh database
// (`sqlx::test`) and a server of its own.
#[sqlx::test]
async fn boss_started_has_lines_in_player_language(pool: PgPool) {
    let catalog = boss_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;

    let mut en = rtt_player(&pool, addr, "ada", Lang::En).await;
    let ServerMsg::BossStarted { lines: got, .. } = en.ask(start_boss(LAG)).await else {
        panic!("expected a BossStarted");
    };
    assert_eq!(
        got,
        Some(lines(
            "Wait for me. Forever.",
            "You cut me short? Then answer this.",
            "Three seconds... was all I had.",
            "Still waiting? Good.",
        ))
    );

    let mut pt = rtt_player(&pool, addr, "bia", Lang::Pt).await;
    let ServerMsg::BossStarted { lines: got, .. } = pt.ask(start_boss(LAG)).await else {
        panic!("expected a BossStarted");
    };
    assert_eq!(
        got,
        Some(lines(
            "Espere por mim. Para sempre.",
            "Você me cortou? Então responda isto.",
            "Três segundos... era tudo o que eu tinha.",
            "Ainda esperando? Ótimo.",
        ))
    );
    // The `locked` line is not among them: it belongs to a refusal.
    let started = pt.received().last().unwrap().to_string();
    assert!(started.contains("boss_started"), "{started}");
    assert!(!started.contains("medir uma ida e volta"), "{started}");
}

/// A `Locked` refusal of a boss that exists carries its `locked` line in
/// the player's language; an unknown boss and the other refusals carry
/// none, and leave `line` out of the JSON.
#[sqlx::test]
async fn locked_refusal_has_locked_line(pool: PgPool) {
    let catalog = boss_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;

    let (_, cookie) = account(&pool, "ada", Lang::En, 0).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;
    assert_eq!(
        rec.ask(start_boss(LAG)).await,
        locked_saying(Missing::Masters(vec![m("round-trip-time")]), LAG_LOCKED)
    );
    assert_eq!(
        rec.ask(start_boss("no-such-boss")).await,
        locked(Missing::UnknownBoss)
    );
    let unknown = rec.received().last().unwrap().to_string();
    assert!(!unknown.contains("\"line\""), "{unknown}");

    let (_, cookie) = account(&pool, "bia", Lang::Pt, 0).await;
    let mut pt = Recorder::new(join(addr, Some(&cookie), Lang::Pt).await.client);
    assert_eq!(
        pt.ask(start_boss(LAG)).await,
        locked_saying(
            Missing::Masters(vec![m("round-trip-time")]),
            "Aprenda a medir uma ida e volta primeiro."
        )
    );

    // A guest at another island's boss is not `Locked`: no line.
    let (mut guest, ..) = studier(addr, None).await;
    assert_eq!(
        guest.ask(start_boss("sort-golem")).await,
        refused(BossRefusal::SignInToPlay)
    );
}

/// Each turn counts its item within its phase: `n` is the items of the
/// phase beaten so far plus one, so a wrong answer keeps it; `of` is the
/// phase's size; phase 2 starts again from 1.
#[sqlx::test]
async fn turn_counts_items_per_phase(pool: PgPool) {
    let catalog = items_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let mut rec = rtt_player(&pool, addr, "ada", Lang::En).await;

    rec.ask(start_boss(LAG)).await;
    // Phase 1: wrong (the count stays), then right twice.
    let turn = rec.next().await;
    assert_eq!(counts(&turn), (1, 2, 1));
    answer_turn(&mut rec, &turn, false).await;
    let turn = rec.next().await;
    assert_eq!(counts(&turn), (1, 2, 1));
    answer_turn(&mut rec, &turn, true).await;
    let turn = rec.next().await;
    assert_eq!(counts(&turn), (2, 2, 1));
    answer_turn(&mut rec, &turn, true).await;
    // Phase 2, counted on its own.
    let turn = rec.next().await;
    assert_eq!(counts(&turn), (1, 2, 2));
    answer_turn(&mut rec, &turn, false).await;
    let turn = rec.next().await;
    assert_eq!(counts(&turn), (1, 2, 2));
    answer_turn(&mut rec, &turn, true).await;
    let turn = rec.next().await;
    assert_eq!(counts(&turn), (2, 2, 2));
    answer_turn(&mut rec, &turn, true).await;
    assert!(matches!(
        rec.next().await,
        ServerMsg::BossOver { won: true, .. }
    ));
}

/// A `ticket` attack carries its header: the id and the severity the
/// content writes at the start of its text, and the text after them. Its
/// `text` stays whole, for older clients. Other formats carry none.
#[sqlx::test]
async fn ticket_attack_has_header_fields(pool: PgPool) {
    let catalog = items_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let mut rec = rtt_player(&pool, addr, "ada", Lang::En).await;

    rec.ask(start_boss(LAG)).await;
    let mut seen = BTreeSet::new();
    for _ in 0..2 {
        let turn = rec.next().await;
        let ServerMsg::BossTurn {
            view: BossView::Attack {
                id, text, ticket, ..
            },
            ..
        } = &turn
        else {
            panic!("expected an attack, got {turn:?}");
        };
        match id.as_str() {
            "endless-spinner" => {
                assert_eq!(
                    text,
                    "INC-4021 · SEV-2 · The checkout page spins for minutes when the payment service is slow."
                );
                assert_eq!(
                    ticket,
                    &Some(TicketView {
                        id: Some("INC-4021".to_string()),
                        severity: Some("SEV-2".to_string()),
                        body:
                            "The checkout page spins for minutes when the payment service is slow."
                                .to_string(),
                    })
                );
            }
            "slow-echo" => assert_eq!(ticket, &None),
            other => panic!("unexpected attack {other}"),
        }
        seen.insert(id.clone());
        answer_turn(&mut rec, &turn, true).await;
    }
    assert_eq!(seen.len(), 2);

    // The M3 wraith's ticket has an id and no severity.
    let catalog = boss_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let mut rec = rtt_player(&pool, addr, "bia", Lang::En).await;
    rec.ask(start_boss(LAG)).await;
    let turn = rec.next().await;
    let ServerMsg::BossTurn {
        view: BossView::Attack { ticket, .. },
        ..
    } = turn
    else {
        panic!("expected an attack");
    };
    assert_eq!(
        ticket,
        Some(TicketView {
            id: Some("TICKET-1".to_string()),
            severity: None,
            body: "The checkout page spins for minutes when the payment service is slow."
                .to_string(),
        })
    );
}

/// A phase 2 choice that comes with code (the Atlas `codigo`) brings it
/// whole, with its language; a plain choice brings nothing, and its JSON
/// is what it was. No flag says the options are code: the client tells by
/// their line breaks. `tests/it/snippets.rs` checks longer code.
#[sqlx::test]
async fn phase_two_choice_brings_its_code(pool: PgPool) {
    let catalog = items_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let mut rec = rtt_player(&pool, addr, "ada", Lang::En).await;

    rec.ask(start_boss(LAG)).await;
    for _ in 0..2 {
        let turn = rec.next().await;
        answer_turn(&mut rec, &turn, true).await;
    }
    for _ in 0..2 {
        let turn = rec.next().await;
        let raw: serde_json::Value =
            serde_json::from_str(rec.received().last().unwrap()).expect("JSON");
        let ServerMsg::BossTurn {
            view:
                BossView::Question {
                    id,
                    view: QuestionView::Choice { snippet, lang, .. },
                },
            ..
        } = &turn
        else {
            panic!("expected a choice, got {turn:?}");
        };
        let view = raw["msg"]["view"]["view"].as_object().unwrap();
        match id.as_str() {
            "p2-1" => {
                assert_eq!((snippet, lang), (&None, &None));
                assert!(!view.contains_key("snippet") && !view.contains_key("lang"));
            }
            "p2-2" => {
                assert_eq!(snippet.as_deref(), Some("client.call();\n"));
                assert_eq!(lang.as_deref(), Some("java"));
                assert_eq!(view["snippet"], "client.call();\n");
            }
            other => panic!("unexpected item {other}"),
        }
        assert!(!view.contains_key("code"));
        answer_turn(&mut rec, &turn, true).await;
    }
}

/// Every JSON object key in `value`, at any depth.
fn json_keys(value: &serde_json::Value, keys: &mut BTreeSet<String>) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, inner) in map {
                keys.insert(key.clone());
                json_keys(inner, keys);
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                json_keys(item, keys);
            }
        }
        _ => {}
    }
}

/// The capture test of M3, extended to the M4 fields: a whole fight, each
/// item first answered wrong, with a coffee. Every frame before a
/// `BossResult` has only the fields a player needs to answer (the lines,
/// the counters, the ticket's header and a choice's code among them, none
/// of them a key); no item's explanation is sent before its first result;
/// `reveal` travels only in `BossResult`.
#[sqlx::test]
async fn no_key_in_any_frame_before_answer(pool: PgPool) {
    let catalog = items_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let mut rec = rtt_player(&pool, addr, "ada", Lang::En).await;
    let skip = rec.received().len();

    rec.ask(start_boss(LAG)).await;
    let mut answered = BTreeSet::new();
    let mut wrongs = 0;
    let mut coffee = false;
    let over = loop {
        let turn = rec.next().await;
        if matches!(turn, ServerMsg::BossOver { .. }) {
            break turn;
        }
        // Two wrong answers in, a coffee keeps the player standing.
        if wrongs == 2 && !coffee {
            coffee = true;
            assert!(matches!(
                rec.ask(ClientMsg::DrinkCoffee).await,
                ServerMsg::BossCoffee { .. }
            ));
        }
        // The first asking of each item is answered wrong.
        let right = !answered.insert(turn_id(&turn));
        if !right {
            wrongs += 1;
        }
        answer_turn(&mut rec, &turn, right).await;
    };
    assert!(matches!(over, ServerMsg::BossOver { won: true, .. }));
    assert_eq!(wrongs, 4);

    // The fields a frame before an answer may have.
    let allowed: BTreeSet<&str> = BTreeSet::from([
        "v",
        "msg",
        "type",
        "boss",
        "state",
        "hp",
        "coffees",
        "boss_life",
        "total",
        "phase",
        "lines",
        "start",
        "phase2",
        "defeat",
        "victory",
        "view",
        "kind",
        "id",
        "format",
        "name",
        "title",
        "text",
        "options",
        "ticket",
        "severity",
        "body",
        "n",
        "of",
        "q",
        "snippet",
        "lang",
        "healed",
    ]);
    let whys: Vec<&str> = ITEMS_ATTACKS
        .iter()
        .map(|(.., why)| *why)
        .chain(ITEMS_P2.iter().map(|(.., why)| *why))
        .collect();
    let frames: Vec<&str> = rec.received().into_iter().skip(skip).collect();
    let mut results = 0;
    for frame in &frames {
        let value: serde_json::Value = serde_json::from_str(frame).expect("JSON");
        let kind = value["msg"]["type"].as_str().unwrap().to_string();
        if kind == "boss_result" || kind == "boss_over" || kind == "progress" {
            results += usize::from(kind == "boss_result");
            continue;
        }
        // The friend lists arrive at a time of their own and have their own
        // fields (ADR 055). They are still searched for the answers below.
        if !matches!(kind.as_str(), "friends" | "friends_here") {
            let mut keys = BTreeSet::new();
            json_keys(&value, &mut keys);
            for key in &keys {
                assert!(allowed.contains(key.as_str()), "{key} in {frame}");
            }
        }
        assert!(!frame.contains("reveal"), "{frame}");
        for why in &whys {
            assert!(!frame.contains(why), "{frame}");
        }
    }
    // Each why first appears in a result: none before its item's first
    // answer.
    for why in &whys {
        let first = frames.iter().position(|frame| frame.contains(why)).unwrap();
        assert!(frames[first].contains("boss_result"), "{}", frames[first]);
    }
    assert_eq!(results, 8);
}

/// The new frames still decode for a client built before the M4 fields
/// (replayed with the old shapes: serde ignores unknown fields), and the
/// old frames, without them, still decode for the new client.
#[sqlx::test]
async fn old_client_frames_still_decode(pool: PgPool) {
    #[derive(Debug, serde::Deserialize)]
    #[serde(tag = "type", rename_all = "snake_case")]
    #[allow(dead_code, clippy::enum_variant_names)]
    enum OldServerMsg {
        BossStarted { boss: BossId, state: BattleState },
        BossTurn { view: OldBossView },
        BossRefused { reason: BossRefusal },
    }
    #[derive(Debug, serde::Deserialize)]
    #[serde(tag = "kind", rename_all = "snake_case")]
    #[allow(dead_code)]
    enum OldBossView {
        Attack {
            id: String,
            format: lambdaria_shared::study::AttackFormat,
            name: String,
            title: String,
            text: String,
            options: Vec<TechniqueId>,
        },
        Question {
            id: lambdaria_shared::content::QuestionId,
            view: OldChoice,
        },
    }
    #[derive(Debug, serde::Deserialize)]
    #[allow(dead_code)]
    struct OldChoice {
        kind: String,
        q: Option<String>,
        options: Vec<String>,
    }
    #[derive(Debug, serde::Deserialize)]
    #[allow(dead_code)]
    struct OldEnvelope {
        v: u16,
        msg: OldServerMsg,
    }

    let catalog = items_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (_, cookie) = account(&pool, "bia", Lang::En, 0).await;
    let (mut locked_out, ..) = studier(addr, Some(&cookie)).await;
    locked_out.ask(start_boss(LAG)).await;
    let mut rec = rtt_player(&pool, addr, "ada", Lang::En).await;
    rec.ask(start_boss(LAG)).await;
    for _ in 0..4 {
        let turn = rec.next().await;
        answer_turn(&mut rec, &turn, true).await;
    }

    let mut decoded = 0;
    for frame in locked_out.received().into_iter().chain(rec.received()) {
        let value: serde_json::Value = serde_json::from_str(frame).unwrap();
        let kind = value["msg"]["type"].as_str().unwrap();
        if ["boss_started", "boss_turn", "boss_refused"].contains(&kind) {
            let old = serde_json::from_str::<OldEnvelope>(frame);
            assert!(old.is_ok(), "{frame}: {old:?}");
            decoded += 1;
        }
    }
    // One refusal, one start, four turns, and the new fields were there.
    assert_eq!(decoded, 6);
    let all = rec.received().join("\n");
    for field in ["\"lines\"", "\"ticket\"", "\"n\"", "\"snippet\""] {
        assert!(all.contains(field), "{field}");
    }
    assert!(locked_out.received().join("\n").contains("\"line\""));

    // Frames of an older server, without the new fields.
    let old = [
        r#"{"v":2,"msg":{"type":"boss_started","boss":"lag-wraith","state":{"hp":100,"coffees":2,"boss_life":2,"total":2,"phase":1}}}"#,
        r#"{"v":2,"msg":{"type":"boss_turn","view":{"kind":"attack","id":"endless-spinner","format":"ticket","name":"n","title":"t","text":"x","options":["set-timeouts"]}}}"#,
        r#"{"v":2,"msg":{"type":"boss_turn","view":{"kind":"question","id":"p2-1","view":{"kind":"choice","q":null,"options":["a"]}}}}"#,
        r#"{"v":2,"msg":{"type":"boss_refused","reason":{"locked":{"missing":"unknown_boss"}}}}"#,
    ];
    let msgs: Vec<ServerMsg> = old.iter().map(|frame| decode(frame).unwrap()).collect();
    assert!(matches!(
        &msgs[0],
        ServerMsg::BossStarted { lines: None, .. }
    ));
    assert!(matches!(
        &msgs[1],
        ServerMsg::BossTurn {
            view: BossView::Attack { ticket: None, .. },
            n: 0,
            of: 0,
            phase: 0,
        }
    ));
    assert!(matches!(
        &msgs[2],
        ServerMsg::BossTurn {
            view: BossView::Question {
                view: QuestionView::Choice {
                    snippet: None,
                    lang: None,
                    ..
                },
                ..
            },
            ..
        }
    ));
    assert!(matches!(
        &msgs[3],
        ServerMsg::BossRefused { line: None, .. }
    ));
}
