//! The code a choice question is about reaches the player with it, in a
//! chapter, a review and a boss battle, in both languages (ADR 030, ADR
//! 033). Played over the WebSocket against `tests/fixtures/snippets`, and
//! compared with what the content's own loader reads from the same files.
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/it/study.rs`.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use lambdaria_content::quiz::{self, QuestionText};
use lambdaria_server::Settings;
use lambdaria_server::clock::Clock;
use lambdaria_server::content::import;
use lambdaria_server::content::store::{Catalog, ContentStore};
use lambdaria_shared::content::{BossId, TechniqueId};
use lambdaria_shared::protocol::{ClientMsg, Lang, Pick, ServerMsg};
use lambdaria_shared::study::{BossPick, BossView, QuestionView};
use sqlx::PgPool;

use crate::support::chat::{account, join};
use crate::support::study::{
    RTT_TRAP_LINE, Recorder, copy_tree, m, slot, spawn_study_server, start, study_settings,
    study_trees,
};

const DAY: u64 = 86_400;
/// 2027-01-01T00:00:00Z.
const START: u64 = 1_798_761_600;

/// What a fixture question says in one language.
#[derive(Debug, Clone)]
struct Item {
    /// The text of its right option.
    right: String,
    why: String,
    code: Option<String>,
    /// The language its `meta.toml` names, with code or without.
    lang: Option<String>,
}

/// Every question of the master and of the boss, by language tag and id.
// Book ch. 8 (hash maps) and ch. 3 (tuples): a tuple of two things that
// can be keys is a key too. The tag, since the content and the protocol
// each have a `Lang` of their own.
type Items = BTreeMap<(&'static str, String), Item>;

fn add_items(
    items: &mut Items,
    lang: &'static str,
    questions: &[quiz::Question],
    texts: &BTreeMap<String, QuestionText>,
) {
    for question in questions {
        let text = &texts[question.id.as_str()];
        let answer = question.kind.answer().expect("the fixtures ask choices");
        let item = Item {
            right: text.options[usize::from(answer)].clone(),
            why: text.why.clone(),
            code: text.code.clone(),
            lang: question.lang.clone(),
        };
        items.insert((lang, question.id.as_str().to_string()), item);
    }
}

/// The study fixtures with `tests/fixtures/snippets` on top: the catalog,
/// and the questions as the content's loader reads them.
async fn snippets(pool: &PgPool) -> (Arc<Catalog>, Items) {
    let (content, root) = study_trees();
    let extra = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/snippets");
    copy_tree(&extra.join("quiz"), &root);
    import::run(pool, &content, Some(&root), None)
        .await
        .expect("the snippet fixtures import");
    let catalog = ContentStore::load_active(pool)
        .await
        .expect("the catalog loads");

    let tree = quiz::load_tree(&root).expect("the quiz loads");
    let mut items = Items::new();
    let master = tree
        .masters
        .iter()
        .find(|master| master.master == m("round-trip-time"))
        .expect("the fixture master");
    for (lang, text) in &master.texts {
        add_items(
            &mut items,
            lang.code(),
            &master.questions,
            &text.data.questions,
        );
    }
    let boss = tree
        .bosses
        .iter()
        .find(|boss| boss.id == "lag-wraith")
        .expect("the fixture boss");
    for (lang, text) in &boss.texts {
        add_items(&mut items, lang.code(), &boss.phase2, &text.data.phase2);
    }
    (catalog, items)
}

/// Checks that `view`, just received by `rec`, brings the item's code
/// whole (indents and the last line break too) with its language, and
/// that without code neither is in the JSON. Returns the right pick.
fn check(rec: &Recorder, view: &QuestionView, item: &Item) -> Pick {
    let frame = *rec.received().last().expect("a frame");
    let QuestionView::Choice {
        options,
        snippet,
        lang,
        ..
    } = view
    else {
        panic!("expected a choice, got {view:?}");
    };
    assert_eq!(snippet, &item.code, "{frame}");
    if item.code.is_some() {
        assert_eq!(lang, &item.lang, "{frame}");
    } else {
        assert_eq!(lang, &None, "{frame}");
        for key in ["\"snippet\"", "\"lang\""] {
            assert!(!frame.contains(key), "{key} in {frame}");
        }
    }
    // The code is no way in for the answer.
    assert!(!frame.contains(&item.why), "{frame}");
    let at = options.iter().position(|option| *option == item.right);
    Pick::Option(u8::try_from(at.expect("the right option is shown")).unwrap())
}

/// Answers the three questions of chapter 1, or of its review, checking
/// each. Returns how many came with code.
async fn play_questions(rec: &mut Recorder, items: &Items, lang: Lang) -> usize {
    let mut with_code = 0;
    for _ in 0..3 {
        let asked = rec.ask(ClientMsg::NextQuestion).await;
        let ServerMsg::QuestionAsked { id, view, .. } = &asked else {
            panic!("expected a question, got {asked:?}");
        };
        let item = &items[&(lang.tag(), id.as_str().to_string())];
        with_code += usize::from(item.code.is_some());
        let pick = check(rec, view, item);
        let result = rec
            .ask(ClientMsg::AnswerQuestion {
                question: id.clone(),
                pick,
            })
            .await;
        assert!(
            matches!(result, ServerMsg::QuestionResult { right: true, .. }),
            "{result:?}"
        );
    }
    with_code
}

/// A new account joined in `lang` that has played chapter 1 of
/// `round-trip-time` to its end, its questions checked.
async fn chapter_done(pool: &PgPool, addr: SocketAddr, items: &Items, lang: Lang) -> Recorder {
    let name = match lang {
        Lang::En => "ada",
        Lang::Pt => "bia",
    };
    let (_, cookie) = account(pool, name, lang, 0).await;
    let mut rec = Recorder::new(join(addr, Some(&cookie), lang).await.client);
    rec.ask(start("round-trip-time", 1)).await;
    let trap = slot("c1-trap-1");
    rec.ask(ClientMsg::OpenSlot { slot: trap.clone() }).await;
    rec.ask(ClientMsg::AnswerSlot {
        slot: trap,
        pick: Pick::Line(RTT_TRAP_LINE),
    })
    .await;
    assert_eq!(play_questions(&mut rec, items, lang).await, 2);
    let done = rec.ask(ClientMsg::FinishChapter).await;
    assert!(matches!(done, ServerMsg::ChapterDone { .. }), "{done:?}");
    let progress = rec.next().await;
    assert!(
        matches!(progress, ServerMsg::Progress { .. }),
        "{progress:?}"
    );
    rec
}

#[sqlx::test]
async fn chapter_and_review_choices_bring_their_code(pool: PgPool) {
    let (catalog, items) = snippets(&pool).await;
    let clock = Clock::manual(START);
    let settings = Settings {
        clock: clock.clone(),
        ..study_settings()
    };
    let addr = spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await;

    let mut players = Vec::new();
    for lang in [Lang::En, Lang::Pt] {
        players.push((lang, chapter_done(&pool, addr, &items, lang).await));
    }
    // The first review is due after three days.
    clock.advance(3 * DAY);
    for (lang, mut rec) in players {
        let started = rec
            .ask(ClientMsg::StartReview {
                master: m("round-trip-time"),
            })
            .await;
        assert!(
            matches!(started, ServerMsg::ReviewStarted { .. }),
            "{started:?}"
        );
        assert_eq!(play_questions(&mut rec, &items, lang).await, 2);
        let done = rec.next().await;
        assert!(matches!(done, ServerMsg::ReviewDone { .. }), "{done:?}");
    }
}

#[sqlx::test]
async fn boss_choices_bring_their_code(pool: PgPool) {
    let (catalog, items) = snippets(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    for lang in [Lang::En, Lang::Pt] {
        let mut rec = chapter_done(&pool, addr, &items, lang).await;
        let boss = BossId::new("lag-wraith").unwrap();
        rec.ask(ClientMsg::StartBoss { boss }).await;
        let (mut plain, mut with_code) = (0, 0);
        // Book ch. 19 (patterns): each arm reaches inside the message for
        // the kind of turn it is, or for the end of the fight.
        loop {
            let turn = rec.next().await;
            let pick = match &turn {
                ServerMsg::BossOver { won, .. } => {
                    assert!(won, "{turn:?}");
                    break;
                }
                ServerMsg::BossTurn {
                    view: BossView::Attack { .. },
                    ..
                } => BossPick::Technique(TechniqueId::new("set-timeouts").unwrap()),
                ServerMsg::BossTurn {
                    view: BossView::Question { id, view },
                    ..
                } => {
                    let item = &items[&(lang.tag(), id.as_str().to_string())];
                    match item.code {
                        Some(_) => with_code += 1,
                        None => plain += 1,
                    }
                    BossPick::Answer(check(&rec, view, item))
                }
                other => panic!("expected a turn, got {other:?}"),
            };
            let result = rec.ask(ClientMsg::BossAnswer { pick }).await;
            assert!(
                matches!(result, ServerMsg::BossResult { right: true, .. }),
                "{result:?}"
            );
        }
        assert_eq!((plain, with_code), (1, 4), "{lang:?}");
    }
}
