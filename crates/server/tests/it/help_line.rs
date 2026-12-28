//! The line a request for help puts in the room (M7 Task 8) over real
//! sockets: who reads it, what the asker is told, and that every way the
//! request ends takes it down, wherever the reader is by then.
//!
//! A line that must not come is checked with no timing: see
//! [`reads_nothing`].
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/it/chat.rs`.

use std::net::SocketAddr;
use std::time::Duration;

use futures_util::SinkExt;
use lambdaria_server::clock::Clock;
use lambdaria_server::{DuelHandle, Settings, progress};
use lambdaria_shared::content::BossId;
use lambdaria_shared::progress::ChapterProgress;
use lambdaria_shared::protocol::{
    ClientMsg, Gesture, Lang, PlayerId, ServerMsg, StudyStep, encode,
};
use sqlx::PgPool;
use tokio_tungstenite::tungstenite::Message;

use crate::circle::{ask, circle_msg, heard, sit};
use crate::support::chat::{Client, Player, account, join, next_msg, send};
use crate::support::duel::{MASTERS, duel_server};
use crate::support::study::{
    Recorder, answer_rtt_chapter_1, m, play_rtt_chapter_1, slot, start, studier,
};
use crate::support::world::{
    ARENA_DOOR, JVM_MASTER, java_and_duel_catalog, jvm, next_own, play_jvm_master, sail_from_dock,
    walk_to, welcomed, world_settings,
};

/// The master asked about: one required chapter.
const OPEN: &str = "round-trip-time";
const DAY: u64 = 86_400;
/// Where the tests that move the clock start it: 2027-01-01T00:00:00Z.
const START: u64 = 1_798_761_600;

/// No waits between requests or between lines, so that only the rule a test
/// is about can keep a line away.
fn settings() -> Settings {
    Settings {
        help_every: Duration::ZERO,
        help_line_every: Duration::ZERO,
        moves_per_second: 1_000,
        gestures_per_second: 1_000,
        ..world_settings()
    }
}

async fn server(pool: &PgPool, settings: Settings) -> (SocketAddr, DuelHandle) {
    let catalog = java_and_duel_catalog(pool).await;
    duel_server(settings, pool, catalog).await
}

async fn finished(pool: &PgPool, account: i64, masters: &[&str]) {
    let done = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    for master in masters {
        progress::save_chapters(pool, account, &m(master), done, None)
            .await
            .unwrap();
    }
}

/// An account that finished `masters`: its id and cookie.
async fn learned(pool: &PgPool, name: &str, masters: &[&str]) -> (i64, String) {
    let (id, cookie) = account(pool, name, Lang::En, 0).await;
    finished(pool, id, masters).await;
    (id, cookie)
}

/// Someone who may read a line about [`OPEN`].
async fn reader(pool: &PgPool, addr: SocketAddr, name: &str) -> Player {
    let (_, cookie) = learned(pool, name, &[OPEN]).await;
    join(addr, Some(&cookie), Lang::En).await
}

/// Opens chapter 1 of [`OPEN`] and its circle, ready to ask.
async fn seated(rec: &mut Recorder) {
    rec.ask(start(OPEN, 1)).await;
    sit(rec, Some(1)).await;
}

async fn asker(addr: SocketAddr, cookie: Option<&str>) -> (Recorder, PlayerId) {
    let (mut rec, id, _) = studier(addr, cookie).await;
    seated(&mut rec).await;
    (rec, id)
}

/// Asks for help and returns how many people the asker is told were told.
async fn raise(asker: &mut Recorder) -> u8 {
    asker.send(ClientMsg::AskForHelp).await;
    loop {
        match heard(asker).await {
            ServerMsg::CircleHelp {
                step: Some(_),
                told: Some(told),
                ..
            } => return told,
            ServerMsg::CircleRefused { reason } => panic!("refused: {reason:?}"),
            _ => {}
        }
    }
}

fn line(id: PlayerId, chapter: Option<u8>) -> ServerMsg {
    ServerMsg::HelpWanted {
        id,
        master: m(OPEN),
        chapter,
    }
}

/// The next line, or end of a line, leaving out everything else.
async fn wanted(client: &mut Client) -> ServerMsg {
    loop {
        let msg = next_msg(client).await;
        if matches!(msg, ServerMsg::HelpWanted { .. }) {
            return msg;
        }
    }
}

/// Waves, and returns the lines that came before the wave of `id` itself.
async fn lines_until_wave(client: &mut Client, id: PlayerId) -> Vec<ServerMsg> {
    let wave = ClientMsg::Gesture {
        gesture: Gesture::Wave,
    };
    client.send(Message::text(encode(&wave))).await.unwrap();
    let mut lines = Vec::new();
    loop {
        match next_msg(client).await {
            ServerMsg::Gesture { id: from, .. } if from == id => return lines,
            msg @ ServerMsg::HelpWanted { .. } => lines.push(msg),
            _ => {}
        }
    }
}

/// The request just raised did not reach `reader`. No sleeping: once the
/// asker hears their own wave, the room has passed the request on, so it is
/// ahead of the reader's next wave in the reader's queue.
async fn reads_nothing(
    asker: &mut Recorder,
    asker_id: PlayerId,
    reader: &mut Client,
    reader_id: PlayerId,
) {
    lines_until_wave(&mut asker.client, asker_id).await;
    assert_eq!(lines_until_wave(reader, reader_id).await, []);
}

#[sqlx::test]
async fn who_finished_the_master_reads_the_line_and_can_go(pool: PgPool) {
    let (addr, _) = server(&pool, settings()).await;
    let mut ana = reader(&pool, addr, "Ana").await;
    let (mut a, id) = asker(addr, None).await;
    // Whoever reads the line is not among those the asker is told of.
    assert_eq!(raise(&mut a).await, 0);
    assert_eq!(wanted(&mut ana.client).await, line(id, Some(1)));

    // "Go help": the line names the lesson, and nobody moves.
    ask(&mut ana, OPEN, None).await;
    let ServerMsg::Circle { members, .. } = circle_msg(&mut ana).await else {
        panic!("expected the circle");
    };
    assert_eq!(members[0].id, id);
    assert_eq!(members[0].help, Some(StudyStep::Reading));
}

#[sqlx::test]
async fn a_guest_reads_nothing_even_after_the_master(pool: PgPool) {
    let (addr, _) = server(&pool, settings()).await;
    let guest = join(addr, None, Lang::En).await;
    let guest_id = guest.id;
    let mut guest = Recorder::new(guest.client);
    let done = play_rtt_chapter_1(&mut guest).await;
    assert!(
        matches!(
            done,
            ServerMsg::ChapterDone {
                master_done: true,
                ..
            }
        ),
        "{done:?}"
    );
    let (mut a, id) = asker(addr, None).await;
    raise(&mut a).await;
    reads_nothing(&mut a, id, &mut guest.client, guest_id).await;
}

#[sqlx::test]
async fn who_has_not_finished_the_master_reads_nothing(pool: PgPool) {
    let (addr, _) = server(&pool, settings()).await;
    let (_, cookie) = learned(&pool, "Ana", &[JVM_MASTER]).await;
    let mut ana = join(addr, Some(&cookie), Lang::En).await;
    let (mut a, id) = asker(addr, None).await;
    raise(&mut a).await;
    reads_nothing(&mut a, id, &mut ana.client, ana.id).await;
}

#[sqlx::test]
async fn who_has_a_chapter_open_reads_nothing(pool: PgPool) {
    let (addr, _) = server(&pool, settings()).await;
    let mut ana = reader(&pool, addr, "Ana").await;
    send(&mut ana, start(OPEN, 1)).await;
    let started = next_own(&mut ana).await;
    assert!(
        matches!(started, ServerMsg::ChapterStarted { .. }),
        "{started:?}"
    );
    let (mut a, id) = asker(addr, None).await;
    raise(&mut a).await;
    reads_nothing(&mut a, id, &mut ana.client, ana.id).await;
}

#[sqlx::test]
async fn who_is_reviewing_reads_nothing(pool: PgPool) {
    let clock = Clock::manual(START);
    let settings = Settings {
        clock: clock.clone(),
        ..settings()
    };
    let (addr, _) = server(&pool, settings).await;
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let ana = join(addr, Some(&cookie), Lang::En).await;
    let ana_id = ana.id;
    let mut ana = Recorder::new(ana.client);
    play_rtt_chapter_1(&mut ana).await;
    clock.advance(3 * DAY);
    ana.send(ClientMsg::StartReview { master: m(OPEN) }).await;
    loop {
        match ana.next().await {
            ServerMsg::ReviewStarted { .. } => break,
            ServerMsg::Progress { .. } => {}
            other => panic!("expected the review, got {other:?}"),
        }
    }
    let (mut a, id) = asker(addr, None).await;
    raise(&mut a).await;
    reads_nothing(&mut a, id, &mut ana.client, ana_id).await;
}

#[sqlx::test]
async fn who_fights_a_boss_reads_nothing(pool: PgPool) {
    let (addr, _) = server(&pool, settings()).await;
    let mut ana = reader(&pool, addr, "Ana").await;
    let boss = BossId::new("lag-wraith").unwrap();
    send(&mut ana, ClientMsg::StartBoss { boss }).await;
    let started = next_own(&mut ana).await;
    assert!(
        matches!(started, ServerMsg::BossStarted { .. }),
        "{started:?}"
    );
    let (mut a, id) = asker(addr, None).await;
    raise(&mut a).await;
    reads_nothing(&mut a, id, &mut ana.client, ana.id).await;
}

#[sqlx::test]
async fn who_is_in_a_duel_reads_nothing(pool: PgPool) {
    let (addr, duels) = server(&pool, settings()).await;
    let masters = [OPEN, MASTERS[0], MASTERS[1], MASTERS[2]];
    let (ana_account, ana_cookie) = learned(&pool, "Ana", &masters).await;
    let (bia_account, bia_cookie) = learned(&pool, "Bia", &masters).await;
    let mut ana = join(addr, Some(&ana_cookie), Lang::En).await;
    let _bia = join(addr, Some(&bia_cookie), Lang::En).await;
    duels
        .start([ana_account, bia_account], false)
        .await
        .unwrap();
    let (mut a, id) = asker(addr, None).await;
    raise(&mut a).await;
    reads_nothing(&mut a, id, &mut ana.client, ana.id).await;
}

/// Sails to the JVM island and goes through its arena door.
async fn into_arena(player: &mut Player) {
    sail_from_dock(player, jvm()).await;
    walk_to(player, ARENA_DOOR).await;
    send(player, ClientMsg::UseDoor).await;
    welcomed(player).await;
}

#[sqlx::test]
async fn who_waits_in_a_boss_group_reads_nothing(pool: PgPool) {
    let (addr, _) = server(&pool, settings()).await;
    let (_, cookie) = learned(&pool, "Ana", &[OPEN, JVM_MASTER]).await;
    let mut ana = join(addr, Some(&cookie), Lang::En).await;
    into_arena(&mut ana).await;
    let boss = BossId::new("jvm-golem").unwrap();
    send(&mut ana, ClientMsg::OpenGroup { boss }).await;
    loop {
        match next_msg(&mut ana.client).await {
            ServerMsg::GroupState { .. } => break,
            ServerMsg::GroupRefused { reason, .. } => panic!("refused: {reason:?}"),
            _ => {}
        }
    }
    // The asker goes there too, to be in the same room.
    let mut guest = join(addr, None, Lang::En).await;
    play_jvm_master(&mut guest).await;
    into_arena(&mut guest).await;
    let id = guest.id;
    let mut a = Recorder::new(guest.client);
    seated(&mut a).await;
    raise(&mut a).await;
    reads_nothing(&mut a, id, &mut ana.client, ana.id).await;
}

#[sqlx::test]
async fn who_came_to_a_circle_to_help_reads_nothing(pool: PgPool) {
    let (addr, _) = server(&pool, settings()).await;
    let mut ana = reader(&pool, addr, "Ana").await;
    ask(&mut ana, OPEN, None).await;
    let msg = circle_msg(&mut ana).await;
    assert!(matches!(msg, ServerMsg::Circle { .. }), "{msg:?}");
    let (mut a, id) = asker(addr, None).await;
    // Ana hears of it in the circle, so she is counted there.
    assert_eq!(raise(&mut a).await, 1);
    reads_nothing(&mut a, id, &mut ana.client, ana.id).await;
}

/// Waits for the room's new hidden list: the mute or block is in place.
async fn hidden(player: &mut Player) {
    while !matches!(next_msg(&mut player.client).await, ServerMsg::Hidden { .. }) {}
}

#[sqlx::test]
async fn who_muted_the_asker_reads_nothing(pool: PgPool) {
    let (addr, _) = server(&pool, settings()).await;
    let mut ana = reader(&pool, addr, "Ana").await;
    let (mut a, id) = asker(addr, None).await;
    send(&mut ana, ClientMsg::Mute { id }).await;
    hidden(&mut ana).await;
    raise(&mut a).await;
    reads_nothing(&mut a, id, &mut ana.client, ana.id).await;
}

#[sqlx::test]
async fn who_the_asker_blocked_reads_nothing(pool: PgPool) {
    let (addr, _) = server(&pool, settings()).await;
    let mut ana = reader(&pool, addr, "Ana").await;
    let (_, cookie) = account(&pool, "Bia", Lang::En, 0).await;
    let (mut a, id) = asker(addr, Some(&cookie)).await;
    a.send(ClientMsg::Block { id: ana.id }).await;
    hidden(&mut ana).await;
    raise(&mut a).await;
    reads_nothing(&mut a, id, &mut ana.client, ana.id).await;
}

#[sqlx::test]
async fn a_mute_takes_down_the_line_already_shown(pool: PgPool) {
    let (addr, _) = server(&pool, settings()).await;
    let mut ana = reader(&pool, addr, "Ana").await;
    let (mut a, id) = asker(addr, None).await;
    raise(&mut a).await;
    assert_eq!(wanted(&mut ana.client).await, line(id, Some(1)));
    send(&mut ana, ClientMsg::Mute { id }).await;
    assert_eq!(wanted(&mut ana.client).await, line(id, None));
}

#[sqlx::test]
async fn one_line_in_ten_minutes_even_after_connecting_again(pool: PgPool) {
    let settings = Settings {
        help_line_every: Settings::default().help_line_every,
        ..settings()
    };
    let (addr, _) = server(&pool, settings).await;
    let (_, cookie) = learned(&pool, "Ana", &[OPEN]).await;
    let mut ana = join(addr, Some(&cookie), Lang::En).await;
    let (mut a, a_id) = asker(addr, None).await;
    raise(&mut a).await;
    assert_eq!(wanted(&mut ana.client).await, line(a_id, Some(1)));

    let (mut b, b_id) = asker(addr, None).await;
    raise(&mut b).await;
    reads_nothing(&mut b, b_id, &mut ana.client, ana.id).await;

    drop(ana);
    let mut ana = join(addr, Some(&cookie), Lang::En).await;
    raise(&mut b).await;
    reads_nothing(&mut b, b_id, &mut ana.client, ana.id).await;
}

#[sqlx::test]
async fn a_line_not_read_does_not_start_the_ten_minutes(pool: PgPool) {
    let settings = Settings {
        help_line_every: Settings::default().help_line_every,
        ..settings()
    };
    let (addr, _) = server(&pool, settings).await;
    let mut ana = reader(&pool, addr, "Ana").await;
    send(&mut ana, start(OPEN, 1)).await;
    let started = next_own(&mut ana).await;
    assert!(
        matches!(started, ServerMsg::ChapterStarted { .. }),
        "{started:?}"
    );
    let (mut a, id) = asker(addr, None).await;
    raise(&mut a).await;
    reads_nothing(&mut a, id, &mut ana.client, ana.id).await;

    // Her own wave coming back shows the chapter is closed by now.
    send(&mut ana, ClientMsg::LeaveStudy).await;
    lines_until_wave(&mut ana.client, ana.id).await;
    raise(&mut a).await;
    assert_eq!(wanted(&mut ana.client).await, line(id, Some(1)));
}

/// A request read by two: `near` stays in the asker's room and `far`, who
/// got the line there too, has sailed away since.
struct Scene {
    a: Recorder,
    id: PlayerId,
    near: Player,
    far: Player,
}

/// How the asker is set before asking.
enum Ready {
    /// Chapter 1 just open.
    Reading,
    /// Chapter 1 all answered, not finished.
    Answered,
}

async fn scene(pool: &PgPool, addr: SocketAddr, cookie: Option<&str>, ready: Ready) -> Scene {
    let mut near = reader(pool, addr, "Ana").await;
    let mut far = reader(pool, addr, "Bia").await;
    let (mut a, id, _) = studier(addr, cookie).await;
    match ready {
        Ready::Reading => {
            a.ask(start(OPEN, 1)).await;
        }
        Ready::Answered => answer_rtt_chapter_1(&mut a).await,
    }
    sit(&mut a, Some(1)).await;
    raise(&mut a).await;
    for player in [&mut near, &mut far] {
        assert_eq!(wanted(&mut player.client).await, line(id, Some(1)));
    }
    sail_from_dock(&mut far, jvm()).await;
    Scene { a, id, near, far }
}

/// Both readers are told that the request of `id` is over.
async fn both_told(id: PlayerId, near: &mut Player, far: &mut Player) {
    for player in [near, far] {
        assert_eq!(wanted(&mut player.client).await, line(id, None));
    }
}

/// A guest asks, then does `way`: both readers are told it is over.
async fn a_guest_ends_it(pool: PgPool, ready: Ready, way: ClientMsg) {
    let (addr, _) = server(&pool, settings()).await;
    let mut s = scene(&pool, addr, None, ready).await;
    s.a.send(way).await;
    both_told(s.id, &mut s.near, &mut s.far).await;
}

#[sqlx::test]
async fn got_it_ends_the_line(pool: PgPool) {
    a_guest_ends_it(pool, Ready::Reading, ClientMsg::HelpDone).await;
}

#[sqlx::test]
async fn the_next_step_ends_the_line(pool: PgPool) {
    let slot = slot("c1-trap-1");
    a_guest_ends_it(pool, Ready::Reading, ClientMsg::OpenSlot { slot }).await;
}

#[sqlx::test]
async fn another_chapter_in_the_circle_ends_the_line(pool: PgPool) {
    let way = ClientMsg::JoinCircle {
        master: m(OPEN),
        chapter: None,
    };
    a_guest_ends_it(pool, Ready::Reading, way).await;
}

#[sqlx::test]
async fn leaving_the_circle_ends_the_line(pool: PgPool) {
    a_guest_ends_it(pool, Ready::Reading, ClientMsg::LeaveCircle).await;
}

#[sqlx::test]
async fn leaving_the_lesson_ends_the_line(pool: PgPool) {
    a_guest_ends_it(pool, Ready::Reading, ClientMsg::LeaveStudy).await;
}

#[sqlx::test]
async fn finishing_the_chapter_ends_the_line(pool: PgPool) {
    a_guest_ends_it(pool, Ready::Answered, ClientMsg::FinishChapter).await;
}

#[sqlx::test]
async fn disconnecting_ends_the_line(pool: PgPool) {
    let (addr, _) = server(&pool, settings()).await;
    let Scene {
        a,
        id,
        mut near,
        mut far,
    } = scene(&pool, addr, None, Ready::Reading).await;
    drop(a);
    both_told(id, &mut near, &mut far).await;
}

#[sqlx::test]
async fn a_new_request_replaces_the_line(pool: PgPool) {
    let (addr, _) = server(&pool, settings()).await;
    let mut s = scene(&pool, addr, None, Ready::Reading).await;
    raise(&mut s.a).await;
    both_told(s.id, &mut s.near, &mut s.far).await;
    // Only the asker's room hears the new one.
    assert_eq!(wanted(&mut s.near.client).await, line(s.id, Some(1)));
}

#[sqlx::test]
async fn a_boss_fight_ends_the_line(pool: PgPool) {
    let (addr, _) = server(&pool, settings()).await;
    let (_, cookie) = learned(&pool, "Caio", &[OPEN]).await;
    let mut s = scene(&pool, addr, Some(&cookie), Ready::Reading).await;
    let boss = BossId::new("lag-wraith").unwrap();
    s.a.send(ClientMsg::StartBoss { boss }).await;
    both_told(s.id, &mut s.near, &mut s.far).await;
}

#[sqlx::test]
async fn a_duel_ends_the_line(pool: PgPool) {
    let (addr, duels) = server(&pool, settings()).await;
    let masters = [MASTERS[0], MASTERS[1], MASTERS[2]];
    let (caio, cookie) = learned(&pool, "Caio", &masters).await;
    let (dani, other) = learned(&pool, "Daniela", &masters).await;
    let _dani = join(addr, Some(&other), Lang::En).await;
    let mut s = scene(&pool, addr, Some(&cookie), Ready::Reading).await;
    duels.start([caio, dani], false).await.unwrap();
    both_told(s.id, &mut s.near, &mut s.far).await;
}

#[sqlx::test]
async fn another_device_ends_the_line(pool: PgPool) {
    let (addr, _) = server(&pool, settings()).await;
    let (_, cookie) = account(&pool, "Caio", Lang::En, 0).await;
    let mut s = scene(&pool, addr, Some(&cookie), Ready::Reading).await;
    let _new = join(addr, Some(&cookie), Lang::En).await;
    both_told(s.id, &mut s.near, &mut s.far).await;
}
