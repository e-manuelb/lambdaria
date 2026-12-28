//! Lesson circles (M7 Task 4) over real sockets: who is in one, who sees
//! whom, and every way out. The content is the synthetic study fixtures.
//! The full queue of a slow member and the registry itself are tested next
//! to the code, in `src/circle.rs`.
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/it/chat.rs`.

use std::net::SocketAddr;

use lambdaria_server::Settings;
use lambdaria_shared::content::BossId;
use lambdaria_shared::protocol::{
    CircleMember, CircleRefusal, ClientMsg, Lang, PlayerId, ServerMsg,
};
use sqlx::PgPool;

use crate::support::chat::{Player, account, join, next_msg, send};
use crate::support::study::{catalog, m, spawn_study_server, study_settings};

/// The first master of the fixtures: open to everyone, guests too.
const OPEN: &str = "round-trip-time";
/// A master on the second island: closed to guests and new accounts.
const CLOSED: &str = "sorting";

async fn server(pool: &PgPool, settings: Settings) -> SocketAddr {
    let catalog = catalog(pool, true).await;
    spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await
}

/// The next circle message, leaving out what the room says meanwhile.
pub(crate) async fn circle_msg(player: &mut Player) -> ServerMsg {
    loop {
        let msg = next_msg(&mut player.client).await;
        if matches!(
            msg,
            ServerMsg::Circle { .. }
                | ServerMsg::CircleJoined { .. }
                | ServerMsg::CircleLeft { .. }
                | ServerMsg::CircleMoved { .. }
                | ServerMsg::CircleRefused { .. }
        ) {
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
