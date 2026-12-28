//! Invites between friends, "come to where I am" (M5 Task 8, F8 of the M5 plan),
//! over the WebSocket. Expiry, the limit per pair and the recipient check of
//! the store are also tested without sockets in `invites.rs`.
//!
//! The content is synthetic. The tests need a PostgreSQL through
//! `DATABASE_URL`, as in `chat.rs`.

use std::time::Duration;

use futures_util::StreamExt;
use lambdaria_server::{Settings, progress};
use lambdaria_shared::content::BossId;
use lambdaria_shared::friends::{InviteId, InviteKind, InviteRefusal};
use lambdaria_shared::progress::ChapterProgress;
use lambdaria_shared::protocol::{
    ClientMsg, Lang, RoomKind, RoomName, SailRefusal, ServerMsg, TilePos,
};
use lambdaria_shared::world::{Barred, Place};
use sqlx::PgPool;

use crate::circle::{ask, circle_msg, expect_joined, expect_left};
use crate::support::chat::{
    FRAME_WAIT, Player, account, hold_the_clock, join, next_frame, next_msg, pause_clock, send,
    settings, spawn_server,
};
use crate::support::study::{m, spawn_study_server};
use crate::support::world::{
    ARENA_DOOR, ARENA_EXIT, JVM_MASTER, PLAZA_DOCK, island, java_catalog, jvm, next_own,
    sail_from_dock, three_track_catalog, walk_to, welcomed, world_settings,
};

/// The door of the built-in plaza's study room.
const STUDY_DOOR: TilePos = TilePos { x: 10, y: 12 };
/// Off every map, so a walk there is always refused.
const NOWHERE: TilePos = TilePos { x: 500, y: 500 };

/// `base` with no limit or deadline a quick test could reach.
fn roomy(base: Settings) -> Settings {
    Settings {
        moves_per_second: 1_000,
        idle_timeout: Duration::from_secs(3_600),
        ..base
    }
}

/// Makes `a` and `b` friends, and returns the friendship's handle.
pub(crate) async fn befriend(pool: &PgPool, a: i64, b: i64) -> String {
    sqlx::query_scalar(
        "INSERT INTO friendships (low_id, high_id) VALUES (LEAST($1, $2), GREATEST($1, $2))
         RETURNING handle::text",
    )
    .bind(a)
    .bind(b)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn stored_track(pool: &PgPool, account: i64) -> String {
    sqlx::query_scalar("SELECT track FROM accounts WHERE id = $1")
        .bind(account)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Sends an invite, and returns what the server answers the sender.
async fn invite(from: &mut Player, handle: &str) -> ServerMsg {
    let msg = ClientMsg::InviteFriend {
        handle: handle.to_string(),
        kind: InviteKind::Come,
    };
    send(from, msg).await;
    loop {
        let msg = next_msg(&mut from.client).await;
        if matches!(
            msg,
            ServerMsg::InviteSent { .. } | ServerMsg::InviteRefused { .. }
        ) {
            return msg;
        }
    }
}

/// `from` invites the friend `to`, under `handle`; returns the id `to` got.
pub(crate) async fn call(from: &mut Player, to: &mut Player, handle: &str) -> InviteId {
    let sent = invite(from, handle).await;
    assert!(matches!(sent, ServerMsg::InviteSent { .. }), "{sent:?}");
    loop {
        if let ServerMsg::Invited {
            invite,
            handle: from_handle,
            seconds,
            ..
        } = next_msg(&mut to.client).await
        {
            assert_eq!((from_handle.as_str(), seconds), (handle, 120));
            return invite;
        }
    }
}

pub(crate) async fn accept(player: &mut Player, invite: InviteId) -> RoomName {
    send(player, ClientMsg::AcceptInvite { invite }).await;
    welcomed(player).await
}

/// The reason of the next `InviteRefused`, which must be about `invite`.
async fn refusal(player: &mut Player, invite: InviteId) -> InviteRefusal {
    loop {
        match next_msg(&mut player.client).await {
            ServerMsg::InviteRefused {
                invite: about,
                reason,
            } => {
                assert_eq!(about, Some(invite));
                return reason;
            }
            ServerMsg::Welcome { room, .. } => panic!("moved to {room:?}"),
            _ => {}
        }
    }
}

async fn refused(player: &mut Player, invite: InviteId) -> InviteRefusal {
    send(player, ClientMsg::AcceptInvite { invite }).await;
    refusal(player, invite).await
}

/// The player is in the room they were in, on the same tile: a walk that
/// cannot be is corrected to it, with no `Welcome` before.
async fn still_at(player: &mut Player) {
    send(player, ClientMsg::MoveTo { to: NOWHERE }).await;
    loop {
        match next_msg(&mut player.client).await {
            ServerMsg::Corrected { pos, .. } => {
                assert_eq!(pos, player.pos);
                return;
            }
            msg @ (ServerMsg::Welcome { .. } | ServerMsg::InviteRefused { .. }) => {
                panic!("expected to stay put: {msg:?}")
            }
            _ => {}
        }
    }
}

/// Closes the connection and waits for the server to drop the socket, which
/// it does after giving up the account's seat.
async fn leave_game(mut player: Player) {
    player.client.close(None).await.unwrap();
    let drained = async { while let Some(Ok(_)) = player.client.next().await {} };
    tokio::time::timeout(FRAME_WAIT, drained)
        .await
        .expect("the server closes the connection");
}

async fn through(player: &mut Player, door: TilePos) -> RoomName {
    walk_to(player, door).await;
    send(player, ClientMsg::UseDoor).await;
    welcomed(player).await
}

/// The island, the arena (arriving on the island in front of it) and the
/// plaza, each where the inviter is at the moment of the accept.
#[sqlx::test]
async fn accepting_goes_where_the_inviter_is_now(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let (ana_id, ana_cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let (bia_id, bia_cookie) = account(&pool, "Bia", Lang::En, 0).await;
    let handle = befriend(&pool, ana_id, bia_id).await;
    // The arena opens once the island's master is done.
    let done = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    progress::save_chapters(&pool, bia_id, &m(JVM_MASTER), done, None)
        .await
        .unwrap();
    let settings = roomy(world_settings());
    let url = spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await;
    let mut ana = join(url, Some(&ana_cookie), Lang::En).await;
    let mut bia = join(url, Some(&bia_cookie), Lang::En).await;
    let mut watcher = join(url, None, Lang::En).await;
    let plaza = ana.room.clone();

    // Sent from the plaza; the inviter sails away before the accept.
    let first = call(&mut bia, &mut ana, &handle).await;
    let island_room = sail_from_dock(&mut bia, jvm()).await;
    assert_eq!(accept(&mut ana, first).await, island_room);
    // The plaza saw her leave, and she is in one room: the new one.
    loop {
        if next_msg(&mut watcher.client).await == (ServerMsg::Left { id: ana.id }) {
            break;
        }
    }
    still_at(&mut ana).await;
    assert_eq!(stored_track(&pool, ana_id).await, "java", "as a sail does");
    // A used invite is gone.
    assert_eq!(refused(&mut ana, first).await, InviteRefusal::Expired);

    sail_from_dock(&mut ana, Place::Plaza).await;
    let arena = through(&mut bia, ARENA_DOOR).await;
    assert_eq!(arena.key, RoomKind::Arena);
    let second = call(&mut bia, &mut ana, &handle).await;
    assert_eq!(accept(&mut ana, second).await, island_room);

    through(&mut bia, ARENA_EXIT).await;
    sail_from_dock(&mut bia, Place::Plaza).await;
    let third = call(&mut bia, &mut ana, &handle).await;
    assert_eq!(accept(&mut ana, third).await, plaza);
    still_at(&mut ana).await;
}

/// The study room of a plaza already at its cap: between two players of one
/// plaza it is never full.
#[sqlx::test]
async fn accepting_goes_into_the_study_room(pool: PgPool) {
    let (ana_id, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia_id, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    let handle = befriend(&pool, ana_id, bia_id).await;
    let settings = Settings {
        plaza_cap: 2,
        ..roomy(settings())
    };
    let url = spawn_server(settings, Some(pool.clone())).await;
    let mut ana = join(url, Some(&ana_cookie), Lang::Pt).await;
    let mut bia = join(url, Some(&bia_cookie), Lang::Pt).await;

    let study = through(&mut bia, STUDY_DOOR).await;
    let id = call(&mut bia, &mut ana, &handle).await;
    assert_eq!(accept(&mut ana, id).await, study);
    assert_eq!(study.key, RoomKind::StudyRoom);
    still_at(&mut ana).await;

    // Already there: the accept is answered with the same room, nobody
    // moves, and the invite is used up.
    let again = call(&mut bia, &mut ana, &handle).await;
    let before = (ana.id, ana.pos);
    assert_eq!(accept(&mut ana, again).await, study);
    assert_eq!((ana.id, ana.pos), before);
    still_at(&mut ana).await;
    assert_eq!(refused(&mut ana, again).await, InviteRefusal::Expired);
}

/// An invite into a plaza of the other language leaves the lesson circle;
/// one in the same language keeps it.
#[sqlx::test]
async fn the_circle_is_left_when_the_language_changes(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let (ana_id, ana_cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let (bia_id, bia_cookie) = account(&pool, "Bia", Lang::En, 0).await;
    let (_, caio_cookie) = account(&pool, "Caio", Lang::En, 0).await;
    let (duda_id, duda_cookie) = account(&pool, "Duda", Lang::Pt, 0).await;
    let with_bia = befriend(&pool, ana_id, bia_id).await;
    let with_duda = befriend(&pool, ana_id, duda_id).await;
    let settings = roomy(world_settings());
    let url = spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await;
    let mut ana = join(url, Some(&ana_cookie), Lang::En).await;
    let mut bia = join(url, Some(&bia_cookie), Lang::En).await;
    let mut caio = join(url, Some(&caio_cookie), Lang::En).await;
    let mut duda = join(url, Some(&duda_cookie), Lang::Pt).await;

    for player in [&mut ana, &mut caio] {
        ask(player, JVM_MASTER, Some(1)).await;
        let msg = circle_msg(player).await;
        assert!(matches!(msg, ServerMsg::Circle { .. }), "{msg:?}");
    }
    expect_joined(&mut ana, caio.id).await;

    // The control: a voyage to a friend in the same language keeps it.
    sail_from_dock(&mut bia, jvm()).await;
    let id = call(&mut bia, &mut ana, &with_bia).await;
    accept(&mut ana, id).await;
    ask(&mut caio, JVM_MASTER, None).await;
    let moved = ServerMsg::CircleMoved {
        id: caio.id,
        chapter: None,
    };
    for player in [&mut ana, &mut caio] {
        assert_eq!(circle_msg(player).await, moved);
    }

    let id = call(&mut duda, &mut ana, &with_duda).await;
    send(&mut ana, ClientMsg::AcceptInvite { invite: id }).await;
    let ana_in_game = ana.id;
    expect_left(&mut ana, ana_in_game).await;
    assert_eq!(welcomed(&mut ana).await, duda.room);
    expect_left(&mut caio, ana_in_game).await;
}

#[sqlx::test]
async fn java_and_two_other_tracks(pool: PgPool) {
    let catalog = three_track_catalog(&pool).await;
    let (ana_id, ana_cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let (bia_id, bia_cookie) = account(&pool, "Bia", Lang::En, 0).await;
    let handle = befriend(&pool, ana_id, bia_id).await;
    // Spring, Java's second island, is open to Bia alone.
    for boss in ["jvm-golem", "jvm-null-pointer"] {
        progress::save_victory(&pool, bia_id, &BossId::new(boss).unwrap())
            .await
            .unwrap();
    }
    let settings = roomy(world_settings());
    let url = spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await;
    let mut ana = join(url, Some(&ana_cookie), Lang::En).await;
    let mut bia = join(url, Some(&bia_cookie), Lang::En).await;
    let spring = Place::Island(island("java/spring"));

    // The island is locked for Ana: the refusal says what is missing, as
    // the boat does.
    walk_to(&mut ana, PLAZA_DOCK).await;
    let to = spring.clone();
    send(&mut ana, ClientMsg::Sail { to }).await;
    let missing = loop {
        if let ServerMsg::SailRefused { reason } = next_own(&mut ana).await {
            let SailRefusal::Locked(missing) = reason else {
                panic!("expected a locked island, got {reason:?}");
            };
            break missing;
        }
    };
    sail_from_dock(&mut bia, spring.clone()).await;
    let locked = call(&mut bia, &mut ana, &handle).await;
    let barred = Barred::Locked(missing);
    assert_eq!(
        refused(&mut ana, locked).await,
        InviteRefusal::Locked { barred }
    );
    still_at(&mut ana).await;
    assert_eq!(stored_track(&pool, ana_id).await, "rust", "nothing changed");

    for (key, track) in [("go/go-basics", "go"), ("rust/rust-basics", "rust")] {
        sail_from_dock(&mut bia, Place::Plaza).await;
        let room = sail_from_dock(&mut bia, Place::Island(island(key))).await;
        let id = call(&mut bia, &mut ana, &handle).await;
        assert_eq!(accept(&mut ana, id).await, room);
        still_at(&mut ana).await;
        assert_eq!(stored_track(&pool, ana_id).await, track);
    }
}

/// Two accepts at once for the last place of a plaza: one gets it, the other
/// stays where it was, and the counts of both plazas follow.
#[sqlx::test]
async fn the_last_place_goes_to_one_of_two(pool: PgPool) {
    let (bia_id, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (ana_id, ana_cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let (caio_id, caio_cookie) = account(&pool, "Caio", Lang::En, 0).await;
    let to_ana = befriend(&pool, bia_id, ana_id).await;
    let to_caio = befriend(&pool, bia_id, caio_id).await;
    let settings = Settings {
        plaza_cap: 2,
        ..roomy(settings())
    };
    let url = spawn_server(settings, Some(pool.clone())).await;
    let mut bia = join(url, Some(&bia_cookie), Lang::Pt).await;
    let mut ana = join(url, Some(&ana_cookie), Lang::En).await;
    let mut caio = join(url, Some(&caio_cookie), Lang::En).await;

    let ana_invite = call(&mut bia, &mut ana, &to_ana).await;
    let caio_invite = call(&mut bia, &mut caio, &to_caio).await;
    // Both are on their way before either answer is read.
    send(&mut ana, ClientMsg::AcceptInvite { invite: ana_invite }).await;
    send(
        &mut caio,
        ClientMsg::AcceptInvite {
            invite: caio_invite,
        },
    )
    .await;
    let mut arrived = 0;
    for (player, id) in [(&mut ana, ana_invite), (&mut caio, caio_invite)] {
        loop {
            match next_msg(&mut player.client).await {
                ServerMsg::Welcome { room, .. } => {
                    assert_eq!(room, bia.room);
                    arrived += 1;
                    break;
                }
                ServerMsg::InviteRefused { invite, reason } => {
                    assert_eq!((invite, reason), (Some(id), InviteRefusal::PlaceFull));
                    still_at(player).await;
                    break;
                }
                _ => {}
            }
        }
    }
    assert_eq!(arrived, 1);
    // The winner left a place behind in the English plaza, and took the
    // last one of Bia's.
    let english = join(url, None, Lang::En).await;
    assert_eq!(english.room.n, 1);
    let portuguese = join(url, None, Lang::Pt).await;
    assert_eq!(portuguese.room.n, 2);
}

#[sqlx::test]
async fn an_inviter_who_is_offline(pool: PgPool) {
    let (ana_id, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia_id, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    let handle = befriend(&pool, ana_id, bia_id).await;
    let url = spawn_server(roomy(settings()), Some(pool.clone())).await;
    let mut ana = join(url, Some(&ana_cookie), Lang::Pt).await;

    let to_nobody = invite(&mut ana, &handle).await;
    let reason = InviteRefusal::FriendOffline;
    assert_eq!(
        to_nobody,
        ServerMsg::InviteRefused {
            invite: None,
            reason: reason.clone()
        }
    );

    let mut bia = join(url, Some(&bia_cookie), Lang::Pt).await;
    let id = call(&mut bia, &mut ana, &handle).await;
    leave_game(bia).await;
    assert_eq!(refused(&mut ana, id).await, reason);
    still_at(&mut ana).await;

    // The invite stayed open: it works once the friend is back.
    let mut bia = join(url, Some(&bia_cookie), Lang::Pt).await;
    through(&mut bia, STUDY_DOOR).await;
    assert_eq!(accept(&mut ana, id).await, bia.room);
}

#[sqlx::test]
async fn busy_keeps_the_invite(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let (ana_id, ana_cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let (bia_id, bia_cookie) = account(&pool, "Bia", Lang::En, 0).await;
    let handle = befriend(&pool, ana_id, bia_id).await;
    // The boss Ana will fight is open to her.
    let done = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    progress::save_chapters(&pool, ana_id, &m(JVM_MASTER), done, None)
        .await
        .unwrap();
    let settings = roomy(world_settings());
    let url = spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await;
    let mut ana = join(url, Some(&ana_cookie), Lang::En).await;
    let mut bia = join(url, Some(&bia_cookie), Lang::En).await;
    let island_room = sail_from_dock(&mut bia, jvm()).await;
    let id = call(&mut bia, &mut ana, &handle).await;

    let chapter = ClientMsg::StartChapter {
        master: m(JVM_MASTER),
        chapter: 1,
    };
    send(&mut ana, chapter).await;
    assert_eq!(refused(&mut ana, id).await, InviteRefusal::Busy);
    still_at(&mut ana).await;

    send(&mut ana, ClientMsg::LeaveStudy).await;
    // A boss fight is busy too.
    let boss = BossId::new("jvm-golem").unwrap();
    send(&mut ana, ClientMsg::StartBoss { boss }).await;
    loop {
        match next_msg(&mut ana.client).await {
            ServerMsg::BossStarted { .. } => break,
            msg @ ServerMsg::BossRefused { .. } => panic!("{msg:?}"),
            _ => {}
        }
    }
    assert_eq!(refused(&mut ana, id).await, InviteRefusal::Busy);
    send(&mut ana, ClientMsg::LeaveBoss).await;
    assert_eq!(accept(&mut ana, id).await, island_room);
}

/// Blocked or no longer friends between the invite and the accept.
#[sqlx::test]
async fn the_friendship_is_checked_again(pool: PgPool) {
    let (ana_id, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia_id, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (caio_id, caio_cookie) = account(&pool, "Caio", Lang::Pt, 0).await;
    let with_bia = befriend(&pool, ana_id, bia_id).await;
    let with_caio = befriend(&pool, ana_id, caio_id).await;
    let url = spawn_server(roomy(settings()), Some(pool.clone())).await;
    let mut ana = join(url, Some(&ana_cookie), Lang::Pt).await;
    let mut bia = join(url, Some(&bia_cookie), Lang::Pt).await;
    let mut caio = join(url, Some(&caio_cookie), Lang::Pt).await;
    through(&mut bia, STUDY_DOOR).await;
    through(&mut caio, STUDY_DOOR).await;

    let from_bia = call(&mut bia, &mut ana, &with_bia).await;
    let from_caio = call(&mut caio, &mut ana, &with_caio).await;
    let handle = with_bia.clone();
    send(&mut bia, ClientMsg::BlockFriend { handle }).await;
    // The block is stored by the time her list no longer has Ana.
    loop {
        if let ServerMsg::Friends(lists) = next_frame(&mut bia.client).await
            && lists.friends.is_empty()
        {
            break;
        }
    }
    let reason = InviteRefusal::NotAvailable;
    sqlx::query("DELETE FROM friendships WHERE handle::text = $1")
        .bind(&with_caio)
        .execute(&pool)
        .await
        .unwrap();

    for id in [from_bia, from_caio] {
        assert_eq!(refused(&mut ana, id).await, reason);
    }
    still_at(&mut ana).await;
}

/// A block row alone, with the friendship still there, is enough to refuse.
#[sqlx::test]
async fn a_block_refuses_by_itself(pool: PgPool) {
    let (ana_id, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia_id, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    let handle = befriend(&pool, ana_id, bia_id).await;
    let url = spawn_server(roomy(settings()), Some(pool.clone())).await;
    let mut ana = join(url, Some(&ana_cookie), Lang::Pt).await;
    let mut bia = join(url, Some(&bia_cookie), Lang::Pt).await;
    through(&mut bia, STUDY_DOOR).await;
    let id = call(&mut bia, &mut ana, &handle).await;

    sqlx::query("INSERT INTO blocks (blocker_id, blocked_id) VALUES ($1, $2)")
        .bind(ana_id)
        .bind(bia_id)
        .execute(&pool)
        .await
        .unwrap();

    assert_eq!(refused(&mut ana, id).await, InviteRefusal::NotAvailable);
    still_at(&mut ana).await;
    let sent = invite(&mut bia, &handle).await;
    assert_eq!(
        sent,
        ServerMsg::InviteRefused {
            invite: None,
            reason: InviteRefusal::NotAvailable
        }
    );
}

#[sqlx::test]
async fn an_invite_lasts_two_minutes(pool: PgPool) {
    let (ana_id, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia_id, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    let handle = befriend(&pool, ana_id, bia_id).await;
    let url = spawn_server(roomy(settings()), Some(pool.clone())).await;
    let mut ana = join(url, Some(&ana_cookie), Lang::Pt).await;
    let mut bia = join(url, Some(&bia_cookie), Lang::Pt).await;
    through(&mut bia, STUDY_DOOR).await;
    let id = call(&mut bia, &mut ana, &handle).await;

    {
        let _clock = pause_clock();
        let _hold = hold_the_clock();
        tokio::time::advance(Duration::from_secs(121)).await;
    }
    assert_eq!(refused(&mut ana, id).await, InviteRefusal::Expired);
    still_at(&mut ana).await;
}

/// Dismissing says nothing to anybody, and a newer invite replaces the one
/// before it.
#[sqlx::test]
async fn dismiss_and_replace(pool: PgPool) {
    let (ana_id, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia_id, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    let handle = befriend(&pool, ana_id, bia_id).await;
    let url = spawn_server(roomy(settings()), Some(pool.clone())).await;
    let mut ana = join(url, Some(&ana_cookie), Lang::Pt).await;
    let mut bia = join(url, Some(&bia_cookie), Lang::Pt).await;
    through(&mut bia, STUDY_DOOR).await;

    let dismissed = call(&mut bia, &mut ana, &handle).await;
    send(&mut ana, ClientMsg::DismissInvite { invite: dismissed }).await;
    still_at(&mut ana).await;
    still_at(&mut bia).await;
    assert_eq!(refused(&mut ana, dismissed).await, InviteRefusal::Expired);

    let old = call(&mut bia, &mut ana, &handle).await;
    let new = call(&mut bia, &mut ana, &handle).await;
    assert_eq!(refused(&mut ana, old).await, InviteRefusal::Expired);
    assert_eq!(accept(&mut ana, new).await, bia.room);
}

/// Only a friend can be invited, only an account can invite, and at most ten
/// times a minute.
#[sqlx::test]
async fn who_may_invite(pool: PgPool) {
    let (ana_id, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia_id, _) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (caio_id, _) = account(&pool, "Caio", Lang::Pt, 0).await;
    let (duda_id, _) = account(&pool, "Duda", Lang::Pt, 0).await;
    let mine = befriend(&pool, ana_id, bia_id).await;
    let others = befriend(&pool, caio_id, duda_id).await;
    let url = spawn_server(roomy(settings()), Some(pool.clone())).await;
    let mut ana = join(url, Some(&ana_cookie), Lang::Pt).await;
    let mut guest = join(url, None, Lang::Pt).await;
    let answer = |reason| ServerMsg::InviteRefused {
        invite: None,
        reason,
    };

    assert_eq!(
        invite(&mut guest, &mine).await,
        answer(InviteRefusal::Guest)
    );
    let id = InviteId(1);
    assert_eq!(refused(&mut guest, id).await, InviteRefusal::Guest);
    // A clock that stands still refills nothing while the test runs.
    let _clock = pause_clock();
    let _hold = hold_the_clock();
    for handle in [others.as_str(), "not-a-handle"] {
        let not_available = answer(InviteRefusal::NotAvailable);
        assert_eq!(invite(&mut ana, handle).await, not_available);
    }
    for _ in 2..10 {
        let offline = answer(InviteRefusal::FriendOffline);
        assert_eq!(invite(&mut ana, &mine).await, offline);
    }
    let slow = answer(InviteRefusal::SlowDown {
        retry_after_secs: 6,
    });
    assert_eq!(invite(&mut ana, &mine).await, slow);
}
