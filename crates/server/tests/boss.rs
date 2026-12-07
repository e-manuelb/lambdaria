//! The solo boss battle (M3 Task 14, ADR 033), played over the WebSocket
//! against synthetic fixtures (ADR 004): the study fixtures plus
//! `tests/fixtures/boss`, which gives the core's second island a boss.
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/study.rs`; each gets a fresh database with the migrations
//! applied. The battle's numbers are unit-tested in `shared::battle`.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use lambdaria_server::content::import;
use lambdaria_server::content::store::{Catalog, ContentStore};
use lambdaria_server::progress;
use lambdaria_shared::battle::BattleState;
use lambdaria_shared::content::{BossId, IslandRef, TechniqueId};
use lambdaria_shared::progress::{ChapterProgress, Missing, open_islands};
use lambdaria_shared::protocol::{ClientMsg, Lang, Pick, ServerMsg};
use lambdaria_shared::study::{BossPick, BossRefusal, BossView, QuestionView, ReceiptKind};
use sqlx::PgPool;

mod support;

use support::chat::account;
use support::study::{
    Recorder, catalog, copy_tree, m, play_rtt_chapter_1, spawn_study_server, start, studier,
    study_settings, study_trees,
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
    ServerMsg::BossRefused { reason }
}

fn locked(missing: Missing) -> ServerMsg {
    refused(BossRefusal::Locked { missing })
}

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
        } => options,
        other => panic!("expected a choice question turn, got {other:?}"),
    };
    let at = options.iter().position(|option| option == text);
    u8::try_from(at.expect("the option is shown")).unwrap()
}

/// Starts the lag wraith and answers everything right. Returns the
/// `BossOver`.
async fn beat_lag(rec: &mut Recorder) -> ServerMsg {
    let started = rec.ask(start_boss(LAG)).await;
    assert!(
        matches!(started, ServerMsg::BossStarted { .. }),
        "{started:?}"
    );
    let turn = rec.next().await;
    assert!(attack_options(&turn).contains(&t(LAG_RIGHT)));
    let hit = rec.ask(technique(LAG_RIGHT)).await;
    assert!(
        matches!(hit, ServerMsg::BossResult { right: true, .. }),
        "{hit:?}"
    );
    let question = rec.next().await;
    let won = rec.ask(option(shown(&question, LAG_P2_RIGHT))).await;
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
        locked(Missing::Masters(vec![m("round-trip-time")]))
    );
    assert_eq!(
        rec.ask(start_boss("sort-golem")).await,
        locked(Missing::IslandLocked(island("core/algorithms")))
    );
    assert_eq!(
        rec.ask(start_boss("no-such-boss")).await,
        locked(Missing::UnknownBoss)
    );

    // Done on another tab: the progress is read again at `StartBoss`.
    rtt_done(&pool, id).await;
    assert_eq!(
        rec.ask(start_boss(LAG)).await,
        ServerMsg::BossStarted {
            boss: b(LAG),
            state: state(100, 2, 2, 1),
        }
    );
    let turn = rec.next().await;
    assert!(
        matches!(
            turn,
            ServerMsg::BossTurn {
                view: BossView::Attack { .. }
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
    assert_eq!(
        keys,
        BTreeSet::from(["kind", "id", "format", "name", "title", "text", "options"])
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
        rec.ask(start_boss("sort-golem")).await,
        locked(Missing::Masters(vec![m("sorting")]))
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
        locked(Missing::Masters(vec![m("round-trip-time")]))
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
