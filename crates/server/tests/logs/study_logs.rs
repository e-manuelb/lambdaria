//! Study logs carry counts only, never a question, an option, a hint, an
//! explanation, a code line or an account id (M3 Task 10, ADR 030).

use std::time::Duration;

use lambdaria_content::quiz;
use lambdaria_shared::protocol::{ClientMsg, Lang, ServerMsg, StudyRefusal};
use sqlx::PgPool;

use crate::support::capture::capture;
use crate::support::chat::{account, join};
use crate::support::content::{BossNames, distinctive_lines, quiz_strings};
use crate::support::study::{
    Recorder, catalog, m, play_rtt_chapter_1, spawn_study_server, study_settings, study_trees,
};

#[sqlx::test]
async fn study_logs_have_no_text(pool: PgPool) {
    let (_guard, captured) = capture();

    let (_, cookie) = account(&pool, "Anastacia", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let mut rec = Recorder::new(join(addr, Some(&cookie), Lang::En).await.client);
    let mut guest = Recorder::new(join(addr, None, Lang::En).await.client);

    // A whole chapter, with wrong answers on the way, and two refusals.
    assert!(matches!(
        play_rtt_chapter_1(&mut rec).await,
        ServerMsg::ChapterDone { .. }
    ));
    let refused = guest
        .ask(ClientMsg::StartChapter {
            master: m("sorting"),
            chapter: 1,
        })
        .await;
    assert_eq!(
        refused,
        ServerMsg::StudyRefused {
            reason: StudyRefusal::SignInToPlay
        }
    );
    assert!(matches!(
        guest.ask(ClientMsg::FinishChapter).await,
        ServerMsg::StudyRefused {
            reason: StudyRefusal::NoSession
        }
    ));

    // The counts are logged when a connection ends.
    drop((rec, guest));
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    while captured.text().matches("study counts").count() < 2 {
        assert!(
            tokio::time::Instant::now() < deadline,
            "no study counts in the logs:\n{}",
            captured.text()
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let logs = captured.text();
    // The capture works: the counts are there.
    assert!(logs.contains("started=1"), "{logs}");
    assert!(logs.contains("done=1"), "{logs}");
    assert!(logs.contains("sign_in_to_play=1"), "{logs}");
    assert!(logs.contains("no_session=1"), "{logs}");
    // No quiz text: questions, options, code, hints, explanations.
    let (_, quiz_dir) = study_trees();
    let quiz = quiz::load_tree(&quiz_dir).expect("the fixture quiz loads");
    let strings = quiz_strings(&quiz, BossNames::Include);
    for line in distinctive_lines(&strings) {
        assert!(!logs.contains(line), "{line:?} in the logs:\n{logs}");
    }
    // No account name or id field, no master, slot or question id next
    // to a study line. (The id itself is a small number here, which a
    // count may equal, so the field name is what is checked.)
    for line in logs.lines().filter(|l| l.contains("study")) {
        for secret in [
            "Anastacia",
            "account",
            "round-trip-time",
            "c1-trap-1",
            "c1-q",
        ] {
            assert!(!line.contains(secret), "{secret:?} in {line}");
        }
    }
}
