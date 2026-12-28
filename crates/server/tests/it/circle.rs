//! Lesson circles (M7 Task 4) over real sockets: who is in one, who sees
//! whom, and every way out. The content is the synthetic study fixtures.
//! The full queue of a slow member and the registry itself are tested next
//! to the code, in `src/circle.rs`.
//! Asking for help (M7 Task 7) follows, and who is at which master (M7
//! Task 5) is at the end.
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/it/chat.rs`.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use lambdaria_server::{Settings, progress};
use lambdaria_shared::content::BossId;
use lambdaria_shared::progress::ChapterProgress;
use lambdaria_shared::protocol::{
    CircleMember, CircleRefusal, ClientMsg, Gesture, Lang, MasterId, Pick, PlayerId, PlayerView,
    ServerMsg, StudyStep, decode,
};
use serde::Deserialize;
use sqlx::PgPool;
use tokio_tungstenite::tungstenite::Message;

use crate::support::chat::{
    FRAME_WAIT, Player, account, connect, join, next_msg, progress_and_hidden, send,
};
use crate::support::duel::{duel_catalog, duel_server, duel_settings, entrant};
use crate::support::study::{
    RTT_TRAP_LINE, Recorder, answer_rtt_chapter_1, catalog, m, pick_for, slot, spawn_study_server,
    start, studier, study_settings,
};
use crate::support::world::{
    ARENA_DOOR, ISLAND_DOCK, JVM_MASTER, java_catalog, jvm, play_jvm_master, sail_from_dock,
    walk_to, welcomed, world_settings,
};

/// The first master of the fixtures: open to everyone, guests too.
const OPEN: &str = "round-trip-time";
/// A master on the second island: closed to guests and new accounts.
const CLOSED: &str = "sorting";

async fn server(pool: &PgPool, settings: Settings) -> SocketAddr {
    let catalog = catalog(pool, true).await;
    spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await
}

fn is_circle(msg: &ServerMsg) -> bool {
    matches!(
        msg,
        ServerMsg::Circle { .. }
            | ServerMsg::CircleJoined { .. }
            | ServerMsg::CircleLeft { .. }
            | ServerMsg::CircleMoved { .. }
            | ServerMsg::CircleHelp { .. }
            | ServerMsg::CircleRefused { .. }
    )
}

/// The next circle message, leaving out what the room says meanwhile.
pub(crate) async fn circle_msg(player: &mut Player) -> ServerMsg {
    loop {
        let msg = next_msg(&mut player.client).await;
        if is_circle(&msg) {
            return msg;
        }
    }
}

pub(crate) async fn ask(player: &mut Player, master: &str, chapter: Option<u8>) {
    let master = m(master);
    send(player, ClientMsg::JoinCircle { master, chapter }).await;
}

/// Joins a circle and returns its number and its members.
async fn enter(player: &mut Player, chapter: Option<u8>) -> (u32, Vec<CircleMember>) {
    ask(player, OPEN, chapter).await;
    match circle_msg(player).await {
        ServerMsg::Circle { n, members, .. } => (n, members),
        other => panic!("expected the circle, got {other:?}"),
    }
}

fn ids(members: &[CircleMember]) -> Vec<PlayerId> {
    members.iter().map(|member| member.id).collect()
}

pub(crate) async fn expect_joined(player: &mut Player, who: PlayerId) {
    match circle_msg(player).await {
        ServerMsg::CircleJoined { member } => assert_eq!(member.id, who),
        other => panic!("expected {who:?} to join, got {other:?}"),
    }
}

pub(crate) async fn expect_left(player: &mut Player, who: PlayerId) {
    assert_eq!(circle_msg(player).await, ServerMsg::CircleLeft { id: who });
}

pub(crate) async fn expect_moved(player: &mut Player, id: PlayerId, chapter: u8) {
    let chapter = Some(chapter);
    assert_eq!(
        circle_msg(player).await,
        ServerMsg::CircleMoved { id, chapter }
    );
}

fn refused(reason: CircleRefusal) -> ServerMsg {
    ServerMsg::CircleRefused { reason }
}

#[sqlx::test]
async fn two_plazas_one_circle_in_two_chapters(pool: PgPool) {
    let settings = Settings {
        plaza_cap: 1,
        ..study_settings()
    };
    let addr = server(&pool, settings).await;
    let mut a = join(addr, None, Lang::En).await;
    let mut b = join(addr, None, Lang::En).await;
    assert_ne!(a.room, b.room);

    assert_eq!(enter(&mut a, Some(1)).await.0, 1);
    let (n, members) = enter(&mut b, Some(2)).await;
    assert_eq!((n, ids(&members)), (1, vec![a.id, b.id]));
    assert_eq!(members[0].chapter, Some(1));
    assert_eq!(members[1].chapter, Some(2));
    expect_joined(&mut a, b.id).await;

    // Another chapter of the same lesson keeps the place in the circle.
    ask(&mut b, OPEN, Some(1)).await;
    expect_moved(&mut a, b.id, 1).await;
    let id = b.id;
    expect_moved(&mut b, id, 1).await;

    send(&mut b, ClientMsg::LeaveCircle).await;
    expect_left(&mut a, b.id).await;
}

#[sqlx::test]
async fn portuguese_and_english_are_apart(pool: PgPool) {
    let addr = server(&pool, study_settings()).await;
    let mut pt = join(addr, None, Lang::Pt).await;
    let mut en = join(addr, None, Lang::En).await;
    assert_eq!(ids(&enter(&mut pt, Some(1)).await.1), vec![pt.id]);
    assert_eq!(ids(&enter(&mut en, Some(1)).await.1), vec![en.id]);
}

#[sqlx::test]
async fn only_who_may_study_the_master_joins(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let addr = server(&pool, study_settings()).await;
    let mut ana = join(addr, Some(&cookie), Lang::En).await;
    let mut guest = join(addr, None, Lang::En).await;

    for player in [&mut ana, &mut guest] {
        for (master, chapter) in [
            (CLOSED, Some(1)),
            ("no-such-master", Some(1)),
            (OPEN, Some(9)),
        ] {
            ask(player, master, chapter).await;
            assert_eq!(
                circle_msg(player).await,
                refused(CircleRefusal::NotAllowed),
                "{master} {chapter:?}"
            );
        }
    }
    // Both may study the first island; a member with no chapter only helps.
    assert_eq!(ids(&enter(&mut ana, None).await.1), vec![ana.id]);
    let (_, members) = enter(&mut guest, Some(1)).await;
    assert_eq!(ids(&members), vec![ana.id, guest.id]);
    assert_eq!(members[0].name, "Ana");
    expect_joined(&mut ana, guest.id).await;

    // A refused lesson is still another lesson: the old circle is left.
    ask(&mut guest, CLOSED, Some(1)).await;
    assert_eq!(
        circle_msg(&mut guest).await,
        refused(CircleRefusal::NotAllowed)
    );
    expect_left(&mut ana, guest.id).await;
}

#[sqlx::test]
async fn the_twenty_first_opens_a_second_circle(pool: PgPool) {
    let addr = server(&pool, study_settings()).await;
    let mut players = Vec::new();
    for i in 1..=21 {
        let mut player = join(addr, None, Lang::En).await;
        let (n, members) = enter(&mut player, Some(1)).await;
        let expected = if i <= 20 { (1, i) } else { (2, 1) };
        assert_eq!((n, members.len()), expected);
        players.push(player);
    }
}

#[sqlx::test]
async fn a_mute_hides_one_way_and_a_block_both(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::En, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::En, 0).await;
    let (_, caio) = account(&pool, "Caio", Lang::En, 0).await;
    let addr = server(&pool, study_settings()).await;
    let mut a = join(addr, Some(&ana), Lang::En).await;
    let mut b = join(addr, Some(&bia), Lang::En).await;
    let mut c = join(addr, Some(&caio), Lang::En).await;
    enter(&mut a, Some(1)).await;
    enter(&mut b, Some(1)).await;
    enter(&mut c, Some(1)).await;
    expect_joined(&mut a, b.id).await;
    expect_joined(&mut a, c.id).await;
    expect_joined(&mut b, c.id).await;

    // Ana mutes Bia: Bia is gone for Ana only, at once.
    send(&mut a, ClientMsg::Mute { id: b.id }).await;
    expect_left(&mut a, b.id).await;
    ask(&mut b, OPEN, Some(2)).await;
    let id = b.id;
    expect_moved(&mut b, id, 2).await;
    expect_moved(&mut c, b.id, 2).await;
    // The circle has handled Bia's move, so Caio's comes after it: it is
    // the next thing Ana hears.
    ask(&mut c, OPEN, Some(2)).await;
    expect_moved(&mut a, c.id, 2).await;
    expect_moved(&mut b, c.id, 2).await;
    let id = c.id;
    expect_moved(&mut c, id, 2).await;
    ask(&mut a, OPEN, Some(2)).await;
    expect_moved(&mut b, a.id, 2).await;
    expect_moved(&mut c, a.id, 2).await;
    let id = a.id;
    expect_moved(&mut a, id, 2).await;

    // Caio blocks Bia: neither sees the other.
    send(&mut c, ClientMsg::Block { id: b.id }).await;
    expect_left(&mut c, b.id).await;
    expect_left(&mut b, c.id).await;

    // Joining again, the block is in Bia's list from the start.
    send(&mut b, ClientMsg::LeaveCircle).await;
    let (_, members) = enter(&mut b, Some(1)).await;
    assert_eq!(ids(&members), vec![a.id, b.id]);
    // Caio hears nothing of it: the next thing is Ana's move.
    ask(&mut a, OPEN, Some(1)).await;
    expect_moved(&mut c, a.id, 1).await;
}

#[sqlx::test]
async fn a_new_device_takes_the_old_one_out(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let addr = server(&pool, study_settings()).await;
    let mut watcher = join(addr, None, Lang::En).await;
    enter(&mut watcher, Some(1)).await;
    let mut old = join(addr, Some(&cookie), Lang::En).await;
    enter(&mut old, Some(1)).await;
    expect_joined(&mut watcher, old.id).await;

    let mut new = join(addr, Some(&cookie), Lang::En).await;
    expect_left(&mut watcher, old.id).await;
    let (_, members) = enter(&mut new, Some(1)).await;
    assert_eq!(ids(&members), vec![watcher.id, new.id]);
    expect_joined(&mut watcher, new.id).await;
}

#[sqlx::test]
async fn every_way_out_removes_the_member(pool: PgPool) {
    let addr = server(&pool, study_settings()).await;
    let mut watcher = join(addr, None, Lang::En).await;
    enter(&mut watcher, Some(1)).await;
    let mut other = join(addr, None, Lang::En).await;

    let ways = [
        ClientMsg::LeaveCircle,
        // Closing the lesson.
        ClientMsg::LeaveStudy,
        // A review and a boss fight, even ones that are then refused.
        ClientMsg::StartReview { master: m(OPEN) },
        ClientMsg::StartBoss {
            boss: BossId::new("lag-wraith").unwrap(),
        },
    ];
    for way in ways {
        enter(&mut other, Some(1)).await;
        expect_joined(&mut watcher, other.id).await;
        send(&mut other, way).await;
        expect_left(&mut watcher, other.id).await;
    }

    // Losing the connection, without a goodbye.
    enter(&mut other, Some(1)).await;
    expect_joined(&mut watcher, other.id).await;
    let id = other.id;
    drop(other);
    expect_left(&mut watcher, id).await;

    // Nothing is left behind: alone again, in circle 1.
    send(&mut watcher, ClientMsg::LeaveCircle).await;
    let (n, members) = enter(&mut watcher, Some(1)).await;
    assert_eq!((n, ids(&members)), (1, vec![watcher.id]));
}

#[sqlx::test]
async fn joining_too_fast_is_refused(pool: PgPool) {
    let settings = Settings {
        study_per_second: 1,
        study_burst: 1,
        ..study_settings()
    };
    let addr = server(&pool, settings).await;
    let mut a = join(addr, None, Lang::En).await;
    // Several at once: one token comes back each second, so a stalled
    // runner would have to stall before every one of them to allow all.
    for chapter in [1, 2, 1, 2, 1] {
        ask(&mut a, OPEN, Some(chapter)).await;
    }
    // The refusals and the circle come from different queues, in any order.
    while circle_msg(&mut a).await != refused(CircleRefusal::SlowDown) {}
}

/// Settings in which a second request for help need not wait.
fn no_wait() -> Settings {
    Settings {
        help_every: Duration::ZERO,
        ..study_settings()
    }
}

/// As [`circle_msg`], for a connection that keeps its frames.
pub(crate) async fn heard(rec: &mut Recorder) -> ServerMsg {
    loop {
        let frame = tokio::time::timeout(FRAME_WAIT, rec.client.next())
            .await
            .expect("a frame within FRAME_WAIT");
        let text = match frame {
            Some(Ok(Message::Text(text))) => text.to_string(),
            other => panic!("expected a text frame, got {other:?}"),
        };
        rec.frames.push(format!("< {text}"));
        let msg: ServerMsg = decode(&text).unwrap();
        if is_circle(&msg) {
            return msg;
        }
    }
}

/// Joins the circle and returns its members.
pub(crate) async fn sit(rec: &mut Recorder, chapter: Option<u8>) -> Vec<CircleMember> {
    let master = m(OPEN);
    rec.send(ClientMsg::JoinCircle { master, chapter }).await;
    match heard(rec).await {
        ServerMsg::Circle { members, .. } => members,
        other => panic!("expected the circle, got {other:?}"),
    }
}

fn help(id: PlayerId, step: StudyStep, told: Option<u8>) -> ServerMsg {
    ServerMsg::CircleHelp {
        id,
        step: Some(step),
        told,
    }
}

fn over(id: PlayerId) -> ServerMsg {
    ServerMsg::CircleHelp {
        id,
        step: None,
        told: None,
    }
}

/// `asker` asks, and both it and the one `other` member hear of `step`.
async fn asks(asker: &mut Recorder, other: &mut Recorder, id: PlayerId, step: StudyStep) {
    asker.send(ClientMsg::AskForHelp).await;
    assert_eq!(heard(asker).await, help(id, step, Some(1)));
    assert_eq!(heard(other).await, help(id, step, None));
}

async fn ended(asker: &mut Recorder, other: &mut Recorder, id: PlayerId) {
    assert_eq!(heard(asker).await, over(id));
    assert_eq!(heard(other).await, over(id));
}

#[sqlx::test]
async fn help_names_each_step_and_the_next_one_ends_it(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let done = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    progress::save_chapters(&pool, ana, &m(OPEN), done, None)
        .await
        .unwrap();
    let addr = server(&pool, no_wait()).await;
    let (mut a, id, _) = studier(addr, Some(&cookie)).await;
    let (mut b, b_id, _) = studier(addr, None).await;
    a.ask(start(OPEN, 1)).await;
    sit(&mut a, Some(1)).await;
    sit(&mut b, Some(1)).await;
    assert!(matches!(
        heard(&mut a).await,
        ServerMsg::CircleJoined { member } if member.id == b_id
    ));

    asks(&mut a, &mut b, id, StudyStep::Reading).await;
    let trap = slot("c1-trap-1");
    a.ask(ClientMsg::OpenSlot { slot: trap.clone() }).await;
    ended(&mut a, &mut b, id).await;

    asks(&mut a, &mut b, id, StudyStep::Trap).await;
    // A wrong answer keeps the player on the trap; a right one moves on.
    for line in [1, RTT_TRAP_LINE] {
        a.ask(ClientMsg::AnswerSlot {
            slot: trap.clone(),
            pick: Pick::Line(line),
        })
        .await;
    }
    ended(&mut a, &mut b, id).await;

    let asked = a.ask(ClientMsg::NextQuestion).await;
    asks(&mut a, &mut b, id, StudyStep::Question { n: 1 }).await;
    // Wrong, then right: the same question all along.
    let (question, pick) = pick_for(&asked, false);
    a.ask(ClientMsg::AnswerQuestion { question, pick }).await;
    let again = a.next().await;
    let (question, pick) = pick_for(&again, true);
    a.ask(ClientMsg::AnswerQuestion { question, pick }).await;
    a.ask(ClientMsg::NextQuestion).await;
    ended(&mut a, &mut b, id).await;
    asks(&mut a, &mut b, id, StudyStep::Question { n: 2 }).await;

    // Another chapter. The circle was not told of it: asking says so.
    a.ask(start(OPEN, 2)).await;
    ended(&mut a, &mut b, id).await;
    let incident = slot("c2-incident-1");
    a.ask(ClientMsg::OpenSlot { slot: incident }).await;
    a.send(ClientMsg::AskForHelp).await;
    expect_chapter(&mut a, id, 2).await;
    expect_chapter(&mut b, id, 2).await;
    assert_eq!(heard(&mut a).await, help(id, StudyStep::Incident, Some(1)));
    assert_eq!(heard(&mut b).await, help(id, StudyStep::Incident, None));

    // Nothing of a question, a trap or an incident went through the circle.
    let circle = a
        .received()
        .into_iter()
        .filter(|frame| frame.contains("\"type\":\"circle"));
    for frame in b.received().into_iter().chain(circle) {
        for secret in [
            "What does a round-trip time measure?",
            "Which line makes this RTT negative?",
            "Complete the line so it prints the RTT.",
            "int timeoutMs",
            "c1-q",
            "c2-q",
            "c1-trap",
            "c2-incident",
        ] {
            assert!(!frame.contains(secret), "{secret:?} in {frame}");
        }
    }
}

async fn expect_chapter(rec: &mut Recorder, id: PlayerId, chapter: u8) {
    let chapter = Some(chapter);
    assert_eq!(heard(rec).await, ServerMsg::CircleMoved { id, chapter });
}

#[sqlx::test]
async fn a_guest_asks_and_a_late_arrival_sees_it(pool: PgPool) {
    let addr = server(&pool, study_settings()).await;
    let (mut a, id, _) = studier(addr, None).await;
    a.send(ClientMsg::AskForHelp).await;
    // Outside a circle there is nobody to ask.
    assert_eq!(heard(&mut a).await, refused(CircleRefusal::NotAllowed));
    sit(&mut a, Some(1)).await;
    a.send(ClientMsg::AskForHelp).await;
    assert_eq!(heard(&mut a).await, refused(CircleRefusal::NoChapter));

    a.ask(start(OPEN, 1)).await;
    a.send(ClientMsg::AskForHelp).await;
    assert_eq!(heard(&mut a).await, help(id, StudyStep::Reading, Some(0)));
    let (mut late, ..) = studier(addr, None).await;
    let members = sit(&mut late, None).await;
    assert_eq!(members[0].id, id);
    assert_eq!(members[0].help, Some(StudyStep::Reading));
    assert_eq!(members[1].help, None);
}

#[sqlx::test]
async fn twice_in_a_row_is_too_soon(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let addr = server(&pool, study_settings()).await;
    let (mut a, id, _) = studier(addr, Some(&cookie)).await;
    a.ask(start(OPEN, 1)).await;
    sit(&mut a, Some(1)).await;
    a.send(ClientMsg::AskForHelp).await;
    assert_eq!(heard(&mut a).await, help(id, StudyStep::Reading, Some(0)));
    // At once, after "Got it", and after leaving and coming back.
    for again in 0..3 {
        if again == 1 {
            a.send(ClientMsg::HelpDone).await;
            assert_eq!(heard(&mut a).await, over(id));
        }
        if again == 2 {
            a.send(ClientMsg::LeaveCircle).await;
            sit(&mut a, Some(1)).await;
        }
        a.send(ClientMsg::AskForHelp).await;
        match heard(&mut a).await {
            ServerMsg::CircleRefused {
                reason: CircleRefusal::TooSoon { retry_after_secs },
            } => assert!((1..=120).contains(&retry_after_secs)),
            other => panic!("expected too soon, got {other:?}"),
        }
    }
}

#[sqlx::test]
async fn a_request_ends_in_each_way(pool: PgPool) {
    let addr = server(&pool, no_wait()).await;
    let (mut b, ..) = studier(addr, None).await;
    sit(&mut b, None).await;
    let (mut a, id, _) = studier(addr, None).await;
    answer_rtt_chapter_1(&mut a).await;
    sit(&mut a, Some(1)).await;
    assert!(matches!(
        heard(&mut b).await,
        ServerMsg::CircleJoined { .. }
    ));
    let last = StudyStep::Question { n: 3 };

    // "Got it"; a second one finds nothing to end.
    asks(&mut a, &mut b, id, last).await;
    a.send(ClientMsg::HelpDone).await;
    ended(&mut a, &mut b, id).await;
    a.send(ClientMsg::HelpDone).await;

    // The circle hears of another chapter.
    asks(&mut a, &mut b, id, last).await;
    let master = m(OPEN);
    a.send(ClientMsg::JoinCircle {
        master,
        chapter: None,
    })
    .await;
    ended(&mut a, &mut b, id).await;
    assert_eq!(
        heard(&mut b).await,
        ServerMsg::CircleMoved { id, chapter: None }
    );
    assert_eq!(
        heard(&mut a).await,
        ServerMsg::CircleMoved { id, chapter: None }
    );

    // The chapter is finished; with none open there is no asking.
    a.send(ClientMsg::AskForHelp).await;
    expect_chapter(&mut a, id, 1).await;
    expect_chapter(&mut b, id, 1).await;
    assert_eq!(heard(&mut a).await, help(id, last, Some(1)));
    assert_eq!(heard(&mut b).await, help(id, last, None));
    a.ask(ClientMsg::FinishChapter).await;
    ended(&mut a, &mut b, id).await;
    a.send(ClientMsg::AskForHelp).await;
    assert_eq!(heard(&mut a).await, refused(CircleRefusal::NoChapter));

    // Leaving: the member goes, and the request with it.
    for way in [ClientMsg::LeaveCircle, ClientMsg::LeaveStudy] {
        a.ask(start(OPEN, 1)).await;
        a.send(way).await;
        // `LeaveStudy` closed the circle and the chapter; both come back.
        assert_eq!(heard(&mut b).await, ServerMsg::CircleLeft { id });
        a.ask(start(OPEN, 1)).await;
        sit(&mut a, Some(1)).await;
        assert!(matches!(
            heard(&mut b).await,
            ServerMsg::CircleJoined { .. }
        ));
        asks(&mut a, &mut b, id, StudyStep::Reading).await;
    }

    // Losing the connection.
    drop(a);
    assert_eq!(heard(&mut b).await, ServerMsg::CircleLeft { id });
}

#[sqlx::test]
async fn help_is_not_heard_or_counted_across_a_block(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::En, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::En, 0).await;
    let (_, caio) = account(&pool, "Caio", Lang::En, 0).await;
    let addr = server(&pool, study_settings()).await;
    let (mut a, a_id, _) = studier(addr, Some(&ana)).await;
    let (mut b, b_id, _) = studier(addr, Some(&bia)).await;
    let (mut c, c_id, _) = studier(addr, Some(&caio)).await;
    let (mut d, d_id, _) = studier(addr, None).await;
    a.ask(start(OPEN, 1)).await;
    for rec in [&mut a, &mut b, &mut c, &mut d] {
        sit(rec, Some(1)).await;
    }
    // Each hears of those who came after them.
    for (rec, later) in [(&mut a, 3), (&mut b, 2), (&mut c, 1)] {
        for _ in 0..later {
            assert!(matches!(heard(rec).await, ServerMsg::CircleJoined { .. }));
        }
    }
    // Bia blocks Ana; Ana mutes Caio, who still sees her.
    b.send(ClientMsg::Block { id: a_id }).await;
    assert_eq!(heard(&mut b).await, ServerMsg::CircleLeft { id: a_id });
    assert_eq!(heard(&mut a).await, ServerMsg::CircleLeft { id: b_id });
    a.send(ClientMsg::Mute { id: c_id }).await;
    assert_eq!(heard(&mut a).await, ServerMsg::CircleLeft { id: c_id });

    a.send(ClientMsg::AskForHelp).await;
    assert_eq!(heard(&mut a).await, help(a_id, StudyStep::Reading, Some(1)));
    assert_eq!(heard(&mut c).await, help(a_id, StudyStep::Reading, None));
    assert_eq!(heard(&mut d).await, help(a_id, StudyStep::Reading, None));
    // Bia's next news is Dan's move, so nothing of the request came first.
    d.send(ClientMsg::JoinCircle {
        master: m(OPEN),
        chapter: None,
    })
    .await;
    assert_eq!(
        heard(&mut b).await,
        ServerMsg::CircleMoved {
            id: d_id,
            chapter: None
        }
    );
}

#[sqlx::test]
async fn a_duel_takes_its_players_out_of_the_circle(pool: PgPool) {
    let catalog = duel_catalog(&pool).await;
    let ana = entrant(&pool, "Ana", Lang::En, 3).await;
    let bia = entrant(&pool, "Bia", Lang::En, 3).await;
    let (addr, duels) = duel_server(duel_settings(), &pool, catalog).await;
    let mut watcher = join(addr, None, Lang::En).await;
    enter(&mut watcher, Some(1)).await;
    let mut a = join(addr, Some(&ana.cookie), ana.lang).await;
    let _b = join(addr, Some(&bia.cookie), bia.lang).await;
    enter(&mut a, Some(1)).await;
    expect_joined(&mut watcher, a.id).await;

    duels.start([ana.id, bia.id], false).await.unwrap();
    let id = a.id;
    expect_left(&mut a, id).await;
    expect_left(&mut watcher, id).await;

    // No way back while it lasts.
    ask(&mut a, OPEN, Some(1)).await;
    assert_eq!(circle_msg(&mut a).await, refused(CircleRefusal::NotAllowed));
}

#[sqlx::test]
async fn a_dropped_join_of_another_lesson_still_leaves(pool: PgPool) {
    // One token that never comes back: the second join is always dropped.
    let settings = Settings {
        study_per_second: 0,
        study_burst: 1,
        ..study_settings()
    };
    let addr = server(&pool, settings).await;
    let mut watcher = join(addr, None, Lang::En).await;
    enter(&mut watcher, Some(1)).await;
    let mut a = join(addr, None, Lang::En).await;
    enter(&mut a, Some(1)).await;
    expect_joined(&mut watcher, a.id).await;

    ask(&mut a, CLOSED, Some(1)).await;
    assert_eq!(circle_msg(&mut a).await, refused(CircleRefusal::SlowDown));
    expect_left(&mut watcher, a.id).await;
}

#[sqlx::test]
async fn a_refused_join_of_the_same_lesson_leaves(pool: PgPool) {
    let addr = server(&pool, study_settings()).await;
    let mut watcher = join(addr, None, Lang::En).await;
    enter(&mut watcher, Some(1)).await;
    let mut a = join(addr, None, Lang::En).await;
    enter(&mut a, Some(1)).await;
    expect_joined(&mut watcher, a.id).await;

    // The same master, so only the refusal can take the member out.
    ask(&mut a, OPEN, Some(9)).await;
    assert_eq!(circle_msg(&mut a).await, refused(CircleRefusal::NotAllowed));
    expect_left(&mut watcher, a.id).await;
}

#[sqlx::test]
async fn a_door_and_a_boat_keep_the_circle(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let addr = spawn_study_server(world_settings(), Some(pool.clone()), Some(catalog)).await;
    let mut watcher = join(addr, None, Lang::En).await;
    enter(&mut watcher, Some(1)).await;
    let mut a = join(addr, Some(&cookie), Lang::En).await;
    // The arena door opens only after the JVM's first master. Played before
    // the circle: starting another master's chapter would leave it.
    play_jvm_master(&mut a).await;
    enter(&mut a, Some(1)).await;
    expect_joined(&mut watcher, a.id).await;
    let id = a.id;

    // Each time, a chapter change is what the circle hears next: it would
    // be `CircleLeft` if the way had taken the member out.
    sail_from_dock(&mut a, jvm()).await;
    ask(&mut a, OPEN, Some(2)).await;
    expect_moved(&mut watcher, id, 2).await;

    // The world maps' plaza has no door, so the island's arena door it is.
    walk_to(&mut a, ARENA_DOOR).await;
    send(&mut a, ClientMsg::UseDoor).await;
    welcomed(&mut a).await;
    ask(&mut a, OPEN, Some(1)).await;
    expect_moved(&mut watcher, id, 1).await;
}

#[sqlx::test]
async fn a_guest_does_not_reset_the_wait_by_connecting_again(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool.clone()), Some(catalog)).await;
    let (mut a, id, _) = studier(addr, None).await;
    a.ask(start(OPEN, 1)).await;
    sit(&mut a, Some(1)).await;
    a.send(ClientMsg::AskForHelp).await;
    assert_eq!(heard(&mut a).await, help(id, StudyStep::Reading, Some(0)));
    drop(a);

    // Another guest, as far as the server can tell.
    let (mut again, ..) = studier(addr, None).await;
    again.ask(start(OPEN, 1)).await;
    sit(&mut again, Some(1)).await;
    again.send(ClientMsg::AskForHelp).await;
    loop {
        match heard(&mut again).await {
            ServerMsg::CircleRefused {
                reason: CircleRefusal::TooSoon { .. },
            } => break,
            // The first guest may still be on the way out of the circle.
            ServerMsg::CircleLeft { .. } => {}
            other => panic!("expected too soon, got {other:?}"),
        }
    }

    // The wait is the lesson's: another one is not held up.
    let (mut other, other_id, _) = studier(addr, None).await;
    other.ask(start(JVM_MASTER, 1)).await;
    other
        .send(ClientMsg::JoinCircle {
            master: m(JVM_MASTER),
            chapter: Some(1),
        })
        .await;
    assert!(matches!(heard(&mut other).await, ServerMsg::Circle { .. }));
    other.send(ClientMsg::AskForHelp).await;
    assert_eq!(
        heard(&mut other).await,
        help(other_id, StudyStep::Reading, Some(0))
    );
}

#[sqlx::test]
async fn connecting_again_does_not_reset_the_wait_for_help(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let addr = server(&pool, study_settings()).await;
    let mut watcher = join(addr, None, Lang::En).await;
    enter(&mut watcher, Some(1)).await;

    let (mut a, id, _) = studier(addr, Some(&cookie)).await;
    a.ask(start(OPEN, 1)).await;
    sit(&mut a, Some(1)).await;
    a.send(ClientMsg::AskForHelp).await;
    assert_eq!(heard(&mut a).await, help(id, StudyStep::Reading, Some(1)));
    expect_joined(&mut watcher, id).await;
    assert_eq!(
        circle_msg(&mut watcher).await,
        help(id, StudyStep::Reading, None)
    );
    drop(a);
    expect_left(&mut watcher, id).await;

    let (mut again, ..) = studier(addr, Some(&cookie)).await;
    again.ask(start(OPEN, 1)).await;
    sit(&mut again, Some(1)).await;
    again.send(ClientMsg::AskForHelp).await;
    let msg = heard(&mut again).await;
    assert!(
        matches!(
            msg,
            ServerMsg::CircleRefused {
                reason: CircleRefusal::TooSoon { .. }
            }
        ),
        "{msg:?}"
    );
}

/// The next `Studying`, leaving out everything else.
async fn next_mark(player: &mut Player) -> (PlayerId, Option<MasterId>) {
    loop {
        if let ServerMsg::Studying { id, master } = next_msg(&mut player.client).await {
            return (id, master);
        }
    }
}

/// Joins the circle of `master` and returns the player's own mark. The
/// circle and the room answer in either order, so both are awaited here.
async fn settle(player: &mut Player, master: &str) -> Option<MasterId> {
    ask(player, master, Some(1)).await;
    let (mut sat, mut mark) = (false, None);
    loop {
        match next_msg(&mut player.client).await {
            ServerMsg::Circle { .. } => sat = true,
            ServerMsg::Studying { id, master } if id == player.id => mark = Some(master),
            _ => {}
        }
        if let (true, Some(mark)) = (sat, &mark) {
            return mark.clone();
        }
    }
}

/// The next `StudyCounts`, leaving out everything else.
async fn next_counts(player: &mut Player) -> BTreeMap<MasterId, u32> {
    loop {
        if let ServerMsg::StudyCounts { counts } = next_msg(&mut player.client).await {
            return counts;
        }
    }
}

/// Reads up to the next `Welcome` and what follows it, and returns the
/// players it lists. `player` takes its new id.
async fn arrival(player: &mut Player) -> Vec<PlayerView> {
    loop {
        if let ServerMsg::Welcome { you, players, .. } = next_msg(&mut player.client).await {
            let ServerMsg::ChatAccess { .. } = next_msg(&mut player.client).await else {
                panic!("expected ChatAccess right after the Welcome");
            };
            progress_and_hidden(&mut player.client).await;
            player.id = you;
            return players;
        }
    }
}

/// What the `Welcome` of a new connection says `of` studies.
async fn welcome_mark(addr: SocketAddr, cookie: Option<&str>, of: PlayerId) -> Option<MasterId> {
    let mut client = connect(addr, cookie, Lang::En).await;
    let hello = next_msg(&mut client).await;
    assert!(matches!(hello, ServerMsg::Hello { .. }), "{hello:?}");
    match next_msg(&mut client).await {
        ServerMsg::Welcome { players, .. } => mark_in(&players, of),
        other => panic!("expected a Welcome, got {other:?}"),
    }
}

fn mark_in(players: &[PlayerView], of: PlayerId) -> Option<MasterId> {
    let player = players.iter().find(|p| p.id == of).expect("in the room");
    player.studying.clone()
}

#[sqlx::test]
async fn the_mark_comes_and_goes(pool: PgPool) {
    let addr = server(&pool, study_settings()).await;
    let mut a = join(addr, None, Lang::En).await;
    let mut b = join(addr, None, Lang::En).await;
    assert_eq!(settle(&mut a, OPEN).await, Some(m(OPEN)));
    assert_eq!(next_mark(&mut b).await, (a.id, Some(m(OPEN))));
    assert_eq!(welcome_mark(addr, None, a.id).await, Some(m(OPEN)));

    // Another chapter of the same lesson is no news: the next mark `b`
    // gets is the end of it.
    ask(&mut a, OPEN, Some(2)).await;
    send(&mut a, ClientMsg::LeaveCircle).await;
    assert_eq!(next_mark(&mut b).await, (a.id, None));
    assert_eq!(welcome_mark(addr, None, a.id).await, None);
}

#[sqlx::test]
async fn a_door_in_the_middle_of_a_lesson_keeps_the_mark(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool.clone()), Some(catalog)).await;
    let mut a = join(addr, None, Lang::En).await;
    play_jvm_master(&mut a).await;
    let lesson = Some(m(OPEN));
    assert_eq!(settle(&mut a, OPEN).await, lesson);

    // By boat, then through the island's arena door.
    walk_to(&mut a, crate::support::world::PLAZA_DOCK).await;
    send(&mut a, ClientMsg::Sail { to: jvm() }).await;
    let players = arrival(&mut a).await;
    assert_eq!(mark_in(&players, a.id), lesson);
    a.pos = players.iter().find(|p| p.id == a.id).unwrap().pos;
    walk_to(&mut a, ARENA_DOOR).await;
    send(&mut a, ClientMsg::UseDoor).await;
    assert_eq!(mark_in(&arrival(&mut a).await, a.id), lesson);
}

#[sqlx::test]
async fn a_mute_and_a_block_hide_the_mark(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::En, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::En, 0).await;
    let (_, caio) = account(&pool, "Caio", Lang::En, 0).await;
    let addr = server(&pool, study_settings()).await;
    let mut a = join(addr, Some(&ana), Lang::En).await;
    let mut b = join(addr, Some(&bia), Lang::En).await;
    let mut c = join(addr, Some(&caio), Lang::En).await;
    let (b_id, c_id) = (b.id, c.id);
    let lesson = Some(m(OPEN));
    assert_eq!(settle(&mut b, OPEN).await, lesson);
    for player in [&mut a, &mut c] {
        assert_eq!(next_mark(player).await, (b_id, lesson.clone()));
    }

    // Ana mutes Bia: the mark goes for Ana only, at once.
    send(&mut a, ClientMsg::Mute { id: b_id }).await;
    assert_eq!(next_mark(&mut a).await, (b_id, None));
    send(&mut b, ClientMsg::LeaveCircle).await;
    assert_eq!(next_mark(&mut b).await, (b_id, None));
    assert_eq!(next_mark(&mut c).await, (b_id, None));
    assert_eq!(settle(&mut b, OPEN).await, lesson);
    assert_eq!(next_mark(&mut c).await, (b_id, lesson.clone()));
    // Ana heard nothing of it: her next mark is Caio's.
    assert_eq!(settle(&mut c, OPEN).await, lesson);
    for player in [&mut a, &mut b] {
        assert_eq!(next_mark(player).await, (c_id, lesson.clone()));
    }

    // Caio blocks Bia: neither sees the other's mark.
    send(&mut c, ClientMsg::Block { id: b_id }).await;
    assert_eq!(next_mark(&mut c).await, (b_id, None));
    assert_eq!(next_mark(&mut b).await, (c_id, None));

    // In a `Welcome` too: Ana connects again, with the mute stored.
    let mut client = connect(addr, Some(&ana), Lang::En).await;
    next_msg(&mut client).await;
    let ServerMsg::Welcome { players, .. } = next_msg(&mut client).await else {
        panic!("expected a Welcome");
    };
    assert_eq!(mark_in(&players, b_id), None);
    assert_eq!(mark_in(&players, c_id), lesson);
}

/// The world maps' server, looking at the counts again after `every`.
async fn island_server(pool: &PgPool, every: Duration) -> SocketAddr {
    let catalog = java_catalog(pool).await;
    let settings = Settings {
        study_counts_every: every,
        ..world_settings()
    };
    spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await
}

fn studiers(n: u32) -> BTreeMap<MasterId, u32> {
    BTreeMap::from([(m(JVM_MASTER), n)])
}

async fn join_jvm_lesson(player: &mut Player) {
    ask(player, JVM_MASTER, Some(1)).await;
    let msg = circle_msg(player).await;
    assert!(matches!(msg, ServerMsg::Circle { .. }), "{msg:?}");
}

#[sqlx::test]
async fn the_island_counts_follow_who_studies(pool: PgPool) {
    let addr = island_server(&pool, Duration::from_millis(50)).await;
    let mut a = join(addr, None, Lang::En).await;
    sail_from_dock(&mut a, jvm()).await;

    // Studying from the plaza counts, and a lesson of another island does
    // not.
    let mut b = join(addr, None, Lang::En).await;
    enter(&mut b, Some(1)).await;
    let mut c = join(addr, None, Lang::En).await;
    join_jvm_lesson(&mut c).await;
    assert_eq!(next_counts(&mut a).await, studiers(1));

    // A second one, who then comes to the island and is muted there.
    join_jvm_lesson(&mut b).await;
    assert_eq!(next_counts(&mut a).await, studiers(2));
    sail_from_dock(&mut b, jvm()).await;
    send(&mut a, ClientMsg::Mute { id: b.id }).await;
    assert_eq!(next_counts(&mut a).await, studiers(1));

    send(&mut c, ClientMsg::LeaveCircle).await;
    assert_eq!(next_counts(&mut a).await, BTreeMap::new());
}

#[sqlx::test]
async fn the_counts_come_on_arrival_and_then_wait_for_their_turn(pool: PgPool) {
    // A period no test reaches: whatever comes, comes from arriving.
    let addr = island_server(&pool, Duration::from_secs(3_600)).await;
    let mut b = join(addr, None, Lang::En).await;
    join_jvm_lesson(&mut b).await;
    let mut a = join(addr, None, Lang::En).await;
    sail_from_dock(&mut a, jvm()).await;
    assert_eq!(next_counts(&mut a).await, studiers(1));

    // A change before the period is over is not sent: up to the answer to
    // a move, no counts come.
    send(&mut b, ClientMsg::LeaveCircle).await;
    send(&mut a, ClientMsg::MoveTo { to: ISLAND_DOCK }).await;
    loop {
        match next_msg(&mut a.client).await {
            ServerMsg::Walk { id, .. } if id == a.id => break,
            ServerMsg::StudyCounts { counts } => panic!("counts too soon: {counts:?}"),
            _ => {}
        }
    }
}

/// What a client from before M7 reads of the room: no `Studying`, no
/// counts, and players with no mark.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum OldMsg {
    Welcome { players: Vec<OldPlayer> },
    Gesture { id: PlayerId },
}

#[derive(Debug, Deserialize)]
struct OldPlayer {
    id: PlayerId,
}

/// The next frame an old client understands; it skips the others.
async fn old_msg(client: &mut crate::support::chat::Client) -> OldMsg {
    loop {
        let frame = tokio::time::timeout(FRAME_WAIT, client.next())
            .await
            .expect("a frame within FRAME_WAIT");
        let text = match frame {
            Some(Ok(Message::Text(text))) => text.to_string(),
            other => panic!("expected a text frame, got {other:?}"),
        };
        if let Ok(msg) = decode::<OldMsg>(&text) {
            return msg;
        }
    }
}

#[sqlx::test]
async fn an_m4_5_client_in_the_same_room_keeps_working(pool: PgPool) {
    let addr = server(&pool, study_settings()).await;
    let mut a = join(addr, None, Lang::En).await;
    assert_eq!(settle(&mut a, OPEN).await, Some(m(OPEN)));
    let mut old = connect(addr, None, Lang::En).await;
    let OldMsg::Welcome { players } = old_msg(&mut old).await else {
        panic!("expected a Welcome");
    };
    assert!(players.iter().any(|p| p.id == a.id));
    let me = players.iter().map(|p| p.id).find(|&id| id != a.id).unwrap();

    // The end of the lesson reaches the room, and the old client goes on.
    send(&mut a, ClientMsg::LeaveCircle).await;
    assert_eq!(next_mark(&mut a).await, (a.id, None));
    let wave = ClientMsg::Gesture {
        gesture: Gesture::Wave,
    };
    let text = lambdaria_shared::protocol::encode(&wave);
    old.send(Message::text(text)).await.unwrap();
    loop {
        if let OldMsg::Gesture { id } = old_msg(&mut old).await
            && id == me
        {
            return;
        }
    }
}
