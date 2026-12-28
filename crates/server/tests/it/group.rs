//! The lobby of a boss group over real sockets (M8 Task 6, ADR 061 and 062):
//! who may open, join, take out and lead, what everyone in the arena sees,
//! and that no way out leaves a sign or a registry entry behind.
//!
//! Nothing here waits a fixed time for a message: each test reads up to the
//! one it expects, and fails after `FRAME_WAIT`.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use futures_util::StreamExt;
use lambdaria_server::content::store::Catalog;
use lambdaria_server::{DuelHandle, GroupsHandle, Settings, app_and_groups, progress};
use lambdaria_shared::friends::{InviteId, InviteKind, InviteRefusal};
use lambdaria_shared::progress::{ChapterProgress, Missing};
use lambdaria_shared::protocol::{
    BossId, BossPick, BossRefusal, ClientMsg, DuelRefusal, GroupId, GroupRefusal, GroupSign, Lang,
    Look, Pick, PlayerId, RoomKind, ServerMsg, StudyRefusal,
};
use serde_json::json;
use sqlx::PgPool;
use tokio::net::TcpListener;

use crate::circle::{ask, circle_msg, expect_joined, expect_left};
use crate::invites::{accept, befriend, call};
use crate::look::{LAST, change, changed};
use crate::support;
use crate::support::chat::{FRAME_WAIT, Player, account, join, next_msg, send};
use crate::support::duel::MASTERS;
use crate::support::study::{m, spawn_study_server};
use crate::support::world::{
    ARENA_DOOR, ARENA_EXIT, JVM_MASTER, java_and_duel_catalog, java_catalog, jvm, play_jvm_master,
    sail_from_dock, walk_to, welcomed, world_settings,
};

const GOLEM: &str = "jvm-golem";
/// The JVM's second boss: whoever fights it must have beaten the golem.
const NULL_POINTER: &str = "jvm-null-pointer";
/// A boss of another island, `core/algorithms`.
const SORT_GOLEM: &str = "sort-golem";
/// What both JVM bosses say to whoever cannot fight them yet.
const LOCKED_LINE: &str = "Learn how code reaches the JVM first.";

fn b(id: &str) -> BossId {
    BossId::new(id).unwrap()
}

/// The server of one test, and a look at its duels and groups.
struct World {
    addr: SocketAddr,
    /// The same server, for a plain HTTP call.
    app: Router,
    duels: DuelHandle,
    groups: GroupsHandle,
    pool: PgPool,
}

impl World {
    async fn start(pool: &PgPool) -> World {
        World::start_with(pool, java_catalog(pool).await).await
    }

    async fn start_with(pool: &PgPool, catalog: Arc<Catalog>) -> World {
        let settings = Settings {
            // Mutes and blocks count as moves, and a test sends many.
            moves_per_second: 1_000,
            look_change_wait: Duration::ZERO,
            ..world_settings()
        };
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        // Book ch. 13: see tests/support/mod.rs for why the server's pool is
        // built before the spawn.
        let (app, duels, groups) =
            app_and_groups(settings, Some(support::server_pool(pool)), Some(catalog));
        let served = app.clone();
        tokio::spawn(async move { axum::serve(listener, served).await.unwrap() });
        World {
            addr,
            app,
            duels,
            groups,
            pool: pool.clone(),
        }
    }

    /// An account that may fight the golem, inside the JVM arena.
    async fn fighter(&self, name: &str) -> Fighter {
        self.fighter_in(name, Lang::En).await
    }

    async fn fighter_in(&self, name: &str, lang: Lang) -> Fighter {
        let (id, cookie) = account(&self.pool, name, lang, 0).await;
        let done = ChapterProgress {
            required_done: 1,
            extra_done: false,
        };
        progress::save_chapters(&self.pool, id, &m(JVM_MASTER), done, None)
            .await
            .unwrap();
        let mut player = join(self.addr, Some(&cookie), lang).await;
        let signs = into_arena(&mut player).await;
        Fighter {
            id,
            cookie,
            player,
            signs,
        }
    }

    /// Finishes the three topics a duel needs, for the account `id`.
    async fn learn_to_duel(&self, id: i64) {
        let done = ChapterProgress {
            required_done: 1,
            extra_done: false,
        };
        for master in &MASTERS[..3] {
            progress::save_chapters(&self.pool, id, &m(master), done, None)
                .await
                .unwrap();
        }
    }

    /// Schedules the account's review of the JVM master, due long ago.
    async fn review_is_due(&self, id: i64) {
        let done = ChapterProgress {
            required_done: 1,
            extra_done: false,
        };
        let long_ago = progress::FirstReview {
            now: 0,
            day: Duration::from_secs(1),
        };
        progress::save_chapters(&self.pool, id, &m(JVM_MASTER), done, Some(long_ago))
            .await
            .unwrap();
    }

    /// Waits until the registry is empty.
    async fn nothing_left(&self) {
        let empty = async {
            while self.groups.open() > 0 {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        };
        tokio::time::timeout(FRAME_WAIT, empty)
            .await
            .expect("every group leaves the registry");
    }
}

/// An account and its player.
struct Fighter {
    id: i64,
    cookie: String,
    player: Player,
    /// The signs the arena showed on arrival.
    signs: Vec<GroupSign>,
}

/// From the plaza to the JVM arena. Returns the signs shown on arrival.
async fn into_arena(player: &mut Player) -> Vec<GroupSign> {
    sail_from_dock(player, jvm()).await;
    walk_to(player, ARENA_DOOR).await;
    send(player, ClientMsg::UseDoor).await;
    let room = welcomed(player).await;
    assert_eq!(room.key, RoomKind::Arena);
    // Right after the hidden list, which `welcomed` read last.
    match next_msg(&mut player.client).await {
        ServerMsg::GroupSigns { signs } => signs,
        other => panic!("expected GroupSigns, got {other:?}"),
    }
}

/// What a member reads of their group.
#[derive(Debug, PartialEq, Eq)]
struct Lobby {
    group: GroupId,
    boss: BossId,
    you: PlayerId,
    /// The leader is always the first, so `lobby` checks it.
    members: Vec<PlayerId>,
}

/// The next `GroupState`, skipping the news of the room. A refusal instead
/// fails the test.
async fn lobby(player: &mut Player) -> Lobby {
    loop {
        match next_msg(&mut player.client).await {
            ServerMsg::GroupState {
                group,
                boss,
                leader,
                you,
                members,
                state,
            } => {
                assert_eq!(state, None, "no fight yet");
                let members: Vec<PlayerId> = members.iter().map(|m| m.id).collect();
                assert_eq!(members.first(), Some(&leader), "the oldest leads");
                return Lobby {
                    group,
                    boss,
                    you,
                    members,
                };
            }
            msg @ ServerMsg::GroupRefused { .. } => panic!("expected GroupState, got {msg:?}"),
            _ => {}
        }
    }
}

/// Reads `GroupState`s until the members are `ids`.
async fn members_are(player: &mut Player, ids: &[PlayerId]) {
    while lobby(player).await.members != ids {}
}

/// Sends `msg` and returns the next `GroupRefused`.
async fn refused(player: &mut Player, msg: ClientMsg) -> (GroupRefusal, Option<String>) {
    send(player, msg).await;
    refusal(player).await
}

async fn refusal(player: &mut Player) -> (GroupRefusal, Option<String>) {
    loop {
        if let ServerMsg::GroupRefused { reason, line } = next_msg(&mut player.client).await {
            return (reason, line);
        }
    }
}

/// The next `GroupSign`.
async fn sign(player: &mut Player) -> GroupSign {
    loop {
        if let ServerMsg::GroupSign { sign } = next_msg(&mut player.client).await {
            return sign;
        }
    }
}

/// The group of the next `GroupSignGone`.
async fn sign_gone(player: &mut Player) -> GroupId {
    loop {
        if let ServerMsg::GroupSignGone { group } = next_msg(&mut player.client).await {
            return group;
        }
    }
}

fn no(reason: GroupRefusal) -> (GroupRefusal, Option<String>) {
    (reason, None)
}

/// Opens a group against `boss` and returns its id.
async fn open(player: &mut Player, boss: &str) -> GroupId {
    send(player, ClientMsg::OpenGroup { boss: b(boss) }).await;
    let lobby = lobby(player).await;
    assert_eq!(
        (lobby.boss, lobby.you, lobby.members),
        (b(boss), player.id, vec![player.id])
    );
    lobby.group
}

/// Joins `group`, and reads up to the state with this player as the last:
/// an older one may still wait from an earlier stay.
async fn enter(player: &mut Player, group: GroupId) {
    send(player, ClientMsg::JoinGroup { group }).await;
    loop {
        let lobby = lobby(player).await;
        assert_eq!((lobby.group, lobby.you), (group, player.id));
        if lobby.members.last() == Some(&player.id) {
            return;
        }
    }
}

#[sqlx::test]
async fn players_gather_and_the_arena_sees_their_sign(pool: PgPool) {
    let world = World::start(&pool).await;
    let (ana, bia) = tokio::join!(world.fighter("Ana"), world.fighter("Bia"));
    let (mut ana, mut bia) = (ana.player, bia.player);

    let group = open(&mut ana, GOLEM).await;
    assert_eq!(world.groups.open(), 1);
    let shown = |leader: PlayerId, players: u8| GroupSign {
        group,
        leader,
        boss: b(GOLEM),
        players,
        open: true,
    };
    assert_eq!(sign(&mut bia).await, shown(ana.id, 1));
    // Alone, the leader cannot start.
    assert_eq!(
        refused(&mut ana, ClientMsg::StartGroup).await,
        no(GroupRefusal::NeedTwo)
    );

    enter(&mut bia, group).await;
    // The sign of two comes from the room, before or after this state from
    // the group: Caio, below, checks it.
    let ids = [ana.id, bia.id];
    members_are(&mut ana, &ids).await;
    assert_eq!(
        refused(&mut bia, ClientMsg::StartGroup).await,
        no(GroupRefusal::NotLeader)
    );

    // Whoever arrives later gets the sign with the room.
    let late = world.fighter("Caio").await;
    assert_eq!(late.signs, [shown(ana.id, 2)]);
    let mut caio = late.player;

    // The leader leaves: the oldest member leads, and the sign moves.
    send(&mut ana, ClientMsg::LeaveGroup).await;
    let ids = [bia.id];
    members_are(&mut bia, &ids).await;
    assert_eq!(sign(&mut caio).await, shown(bia.id, 1));
    assert_eq!(
        refused(&mut ana, ClientMsg::LeaveGroup).await,
        no(GroupRefusal::NoGroup)
    );

    // The last one leaves: no group, no sign, and nothing to join.
    send(&mut bia, ClientMsg::LeaveGroup).await;
    assert_eq!(sign_gone(&mut caio).await, group);
    assert_eq!(
        refused(&mut caio, ClientMsg::JoinGroup { group }).await,
        no(GroupRefusal::NotAvailable)
    );
    world.nothing_left().await;
}

#[sqlx::test]
async fn a_full_group_refuses_and_a_removed_player_stays_out(pool: PgPool) {
    let world = World::start(&pool).await;
    let (ana, bia, caio, davi, eva) = tokio::join!(
        world.fighter("Ana"),
        world.fighter("Bia"),
        world.fighter("Caio"),
        world.fighter("Davi"),
        world.fighter("Eva"),
    );
    let (mut ana, mut bia, mut caio) = (ana.player, bia.player, caio.player);
    let (mut davi, mut eva) = (davi.player, eva.player);
    let group = open(&mut ana, GOLEM).await;
    for player in [&mut bia, &mut caio, &mut davi] {
        enter(player, group).await;
    }
    assert_eq!(
        refused(&mut eva, ClientMsg::JoinGroup { group }).await,
        no(GroupRefusal::NotAvailable)
    );

    // Only the leader takes a player out.
    let remove = ClientMsg::RemoveFromGroup { player: caio.id };
    assert_eq!(
        refused(&mut bia, remove.clone()).await,
        no(GroupRefusal::NotLeader)
    );
    send(&mut ana, remove).await;
    assert_eq!(refusal(&mut caio).await, no(GroupRefusal::Removed));
    let ids = [ana.id, bia.id, davi.id];
    members_are(&mut bia, &ids).await;

    // Their place is free, but not for them, and they are in no group.
    assert_eq!(
        refused(&mut caio, ClientMsg::JoinGroup { group }).await,
        no(GroupRefusal::Removed)
    );
    assert_eq!(
        refused(&mut caio, ClientMsg::LeaveGroup).await,
        no(GroupRefusal::NoGroup)
    );
    enter(&mut eva, group).await;
    let ids = [ana.id, bia.id, davi.id, eva.id];
    members_are(&mut ana, &ids).await;

    for player in [&mut ana, &mut bia, &mut davi, &mut eva] {
        send(player, ClientMsg::LeaveGroup).await;
    }
    assert_eq!(sign_gone(&mut caio).await, group);
    world.nothing_left().await;
}

/// A chapter, a review, a solo fight and the door each leave the group, and
/// the others hear it.
#[sqlx::test]
async fn whatever_a_member_starts_instead_leaves_the_group(pool: PgPool) {
    let world = World::start(&pool).await;
    let (ana, bia) = tokio::join!(world.fighter("Ana"), world.fighter("Bia"));
    world.review_is_due(bia.id).await;
    let (mut ana, mut bia) = (ana.player, bia.player);
    let group = open(&mut ana, GOLEM).await;

    let instead = [
        ClientMsg::StartChapter {
            master: m(JVM_MASTER),
            chapter: 1,
        },
        ClientMsg::StartReview {
            master: m(JVM_MASTER),
        },
        ClientMsg::StartBoss { boss: b(GOLEM) },
    ];
    for msg in instead {
        enter(&mut bia, group).await;
        let ids = [ana.id, bia.id];
        members_are(&mut ana, &ids).await;
        send(&mut bia, msg).await;
        let ids = [ana.id];
        members_are(&mut ana, &ids).await;
        assert_eq!(
            refused(&mut bia, ClientMsg::LeaveGroup).await,
            no(GroupRefusal::NoGroup)
        );
    }

    // The leader goes out through the door, and the group is Bia's.
    enter(&mut bia, group).await;
    walk_to(&mut ana, ARENA_EXIT).await;
    send(&mut ana, ClientMsg::UseDoor).await;
    let room = welcomed(&mut ana).await;
    assert_eq!(room.key, RoomKind::Island);
    let ids = [bia.id];
    members_are(&mut bia, &ids).await;
    // From outside, a group cannot be had.
    assert_eq!(
        refused(&mut ana, ClientMsg::JoinGroup { group }).await,
        no(GroupRefusal::NotInArena)
    );
    walk_to(&mut bia, ARENA_EXIT).await;
    send(&mut bia, ClientMsg::UseDoor).await;
    welcomed(&mut bia).await;
    world.nothing_left().await;
}

/// A start that is refused leaves nothing: who asked is still a member, whom
/// the group answers as one.
#[sqlx::test]
async fn a_refused_start_keeps_the_group(pool: PgPool) {
    let world = World::start(&pool).await;
    let (ana, bia) = tokio::join!(world.fighter("Ana"), world.fighter("Bia"));
    let (mut ana, mut bia) = (ana.player, bia.player);
    let group = open(&mut ana, GOLEM).await;
    enter(&mut bia, group).await;

    send(&mut bia, ClientMsg::StartBoss { boss: b("nobody") }).await;
    let missing = Missing::UnknownBoss;
    assert_eq!(
        boss_refusal(&mut bia).await,
        BossRefusal::Locked { missing }
    );
    still_a_member(&mut bia).await;

    let no_such_chapter = ClientMsg::StartChapter {
        master: m(JVM_MASTER),
        chapter: 9,
    };
    assert_eq!(
        study_refused(&mut bia, no_such_chapter).await,
        StudyRefusal::Locked
    );
    still_a_member(&mut bia).await;

    let not_due = ClientMsg::StartReview {
        master: m(JVM_MASTER),
    };
    assert_eq!(
        study_refused(&mut bia, not_due).await,
        StudyRefusal::OutOfOrder
    );
    still_a_member(&mut bia).await;

    // A door asked for away from its tile is refused as well.
    send(&mut bia, ClientMsg::UseDoor).await;
    still_a_member(&mut bia).await;

    drop((ana, bia));
    world.nothing_left().await;
}

/// Checks that `player` is in a group that somebody else leads: only such a
/// member is refused as `NotLeader`.
async fn still_a_member(player: &mut Player) {
    assert_eq!(
        refused(player, ClientMsg::StartGroup).await,
        no(GroupRefusal::NotLeader)
    );
}

/// Sends `msg` and returns the reason of the next `StudyRefused`.
async fn study_refused(player: &mut Player, msg: ClientMsg) -> StudyRefusal {
    send(player, msg).await;
    loop {
        if let ServerMsg::StudyRefused { reason } = next_msg(&mut player.client).await {
            return reason;
        }
    }
}

/// Opening and joining a group both end a chapter going on. `FinishChapter`
/// tells: too early in a chapter (`OutOfOrder`), and `NoSession` without one.
#[sqlx::test]
async fn a_group_ends_the_chapter_going_on(pool: PgPool) {
    let world = World::start(&pool).await;
    let (ana, bia) = tokio::join!(world.fighter("Ana"), world.fighter("Bia"));
    let (mut ana, mut bia) = (ana.player, bia.player);
    for player in [&mut ana, &mut bia] {
        let chapter = ClientMsg::StartChapter {
            master: m(JVM_MASTER),
            chapter: 1,
        };
        send(player, chapter).await;
        assert_eq!(
            study_refused(player, ClientMsg::FinishChapter).await,
            StudyRefusal::OutOfOrder
        );
    }

    let group = open(&mut ana, GOLEM).await;
    enter(&mut bia, group).await;
    for player in [&mut ana, &mut bia] {
        assert_eq!(
            study_refused(player, ClientMsg::FinishChapter).await,
            StudyRefusal::NoSession
        );
    }
    drop((ana, bia));
    world.nothing_left().await;
}

/// Opening and joining a group both leave the lesson circle.
#[sqlx::test]
async fn a_group_leaves_the_lesson_circle(pool: PgPool) {
    let world = World::start(&pool).await;
    let (ana, bia, caio) = tokio::join!(
        world.fighter("Ana"),
        world.fighter("Bia"),
        world.fighter("Caio"),
    );
    let (mut ana, mut bia, mut caio) = (ana.player, bia.player, caio.player);
    ask(&mut caio, JVM_MASTER, None).await;
    let alone = circle_msg(&mut caio).await;
    assert!(matches!(alone, ServerMsg::Circle { .. }), "{alone:?}");
    for player in [&mut ana, &mut bia] {
        ask(player, JVM_MASTER, None).await;
        expect_joined(&mut caio, player.id).await;
    }

    let group = open(&mut ana, GOLEM).await;
    expect_left(&mut caio, ana.id).await;
    enter(&mut bia, group).await;
    expect_left(&mut caio, bia.id).await;
    drop((ana, bia));
    world.nothing_left().await;
}

/// Joining another group leaves the first one: its other member hears it,
/// and with nobody left its sign goes.
#[sqlx::test]
async fn joining_another_group_leaves_the_first(pool: PgPool) {
    let world = World::start(&pool).await;
    let (ana, bia, caio) = tokio::join!(
        world.fighter("Ana"),
        world.fighter("Bia"),
        world.fighter("Caio"),
    );
    let (mut ana, mut bia, mut caio) = (ana.player, bia.player, caio.player);
    let first = open(&mut ana, GOLEM).await;
    enter(&mut caio, first).await;
    let ids = [ana.id, caio.id];
    members_are(&mut ana, &ids).await;
    let second = open(&mut bia, GOLEM).await;

    enter(&mut ana, second).await;
    let ids = [caio.id];
    members_are(&mut caio, &ids).await;
    enter(&mut caio, second).await;
    assert_eq!(sign_gone(&mut bia).await, first);

    drop((ana, bia, caio));
    world.nothing_left().await;
}

/// No group fights yet (M8 Task 7), so a member's fight messages are refused
/// as `NotAvailable`, not as from somebody with no group.
#[sqlx::test]
async fn fight_messages_in_a_lobby_are_not_available(pool: PgPool) {
    let world = World::start(&pool).await;
    let mut ana = world.fighter("Ana").await.player;
    open(&mut ana, GOLEM).await;
    let fight = [
        ClientMsg::GroupAnswer {
            turn: 1,
            pick: BossPick::Answer(Pick::Option(0)),
        },
        ClientMsg::GroupHelp { turn: 1 },
        ClientMsg::GroupCoffee,
        ClientMsg::GroupReady { turn: 1 },
    ];
    for msg in fight {
        assert_eq!(refused(&mut ana, msg).await, no(GroupRefusal::NotAvailable));
    }
    drop(ana);
    world.nothing_left().await;
}

/// Group messages share the study limit. With no refill, the bucket holds
/// exactly two.
#[tokio::test]
async fn too_many_group_messages_are_slowed_down() {
    let settings = Settings {
        study_per_second: 0,
        study_burst: 2,
        ..world_settings()
    };
    let addr = spawn_study_server(settings, None, None).await;
    let mut guest = join(addr, None, Lang::En).await;
    for reason in [
        GroupRefusal::NoGroup,
        GroupRefusal::NoGroup,
        GroupRefusal::SlowDown,
    ] {
        assert_eq!(refused(&mut guest, ClientMsg::LeaveGroup).await, no(reason));
    }
}

/// The other way round: a group ends the solo fight, but only once it is
/// had. `DrinkCoffee` tells the two apart: at full health it is refused as
/// `NoCoffee` in a fight, and as `NoBattle` without one.
#[sqlx::test]
async fn a_group_ends_the_solo_fight_and_a_refusal_does_not(pool: PgPool) {
    let world = World::start(&pool).await;
    let mut ana = world.fighter("Ana").await.player;
    send(&mut ana, ClientMsg::StartBoss { boss: b(GOLEM) }).await;

    let unknown = refused(&mut ana, ClientMsg::OpenGroup { boss: b("nobody") }).await;
    let missing = Missing::UnknownBoss;
    assert_eq!(unknown, no(GroupRefusal::Locked { missing }));
    assert_eq!(coffee_refused(&mut ana).await, BossRefusal::NoCoffee);

    open(&mut ana, GOLEM).await;
    assert_eq!(coffee_refused(&mut ana).await, BossRefusal::NoBattle);
    send(&mut ana, ClientMsg::LeaveGroup).await;
    world.nothing_left().await;
}

/// The same for a fight ended by joining, seen by an answer to the boss.
#[sqlx::test]
async fn joining_a_group_ends_the_solo_fight(pool: PgPool) {
    let world = World::start(&pool).await;
    let (ana, bia) = tokio::join!(world.fighter("Ana"), world.fighter("Bia"));
    let (mut ana, mut bia) = (ana.player, bia.player);
    let group = open(&mut ana, GOLEM).await;
    let without_a_fight = answer_refused(&mut bia).await;
    assert_eq!(without_a_fight, BossRefusal::NoBattle);

    send(&mut bia, ClientMsg::StartBoss { boss: b(GOLEM) }).await;
    let nobody = GroupId(group.0.wrapping_add(1));
    assert_eq!(
        refused(&mut bia, ClientMsg::JoinGroup { group: nobody }).await,
        no(GroupRefusal::NotAvailable)
    );
    assert_eq!(coffee_refused(&mut bia).await, BossRefusal::NoCoffee);

    enter(&mut bia, group).await;
    assert_eq!(answer_refused(&mut bia).await, without_a_fight);
    drop((ana, bia));
    world.nothing_left().await;
}

/// Going to a friend in the plaza leaves the group behind, sign and count.
#[sqlx::test]
async fn an_accepted_invite_leaves_the_group(pool: PgPool) {
    let world = World::start(&pool).await;
    let (ana, bia, caio) = tokio::join!(
        world.fighter("Ana"),
        world.fighter("Bia"),
        world.fighter("Caio"),
    );
    let bia_id = bia.id;
    let (mut ana, mut bia, mut caio) = (ana.player, bia.player, caio.player);
    let (davi_id, cookie) = account(&pool, "Davi", Lang::En, 0).await;
    let handle = befriend(&pool, davi_id, bia_id).await;
    let mut davi = join(world.addr, Some(&cookie), Lang::En).await;

    let group = open(&mut ana, GOLEM).await;
    enter(&mut bia, group).await;
    let ids = [ana.id, bia.id];
    members_are(&mut ana, &ids).await;
    let invite = call(&mut davi, &mut bia, &handle).await;
    assert_eq!(accept(&mut bia, invite).await, davi.room);

    let ids = [ana.id];
    members_are(&mut ana, &ids).await;
    signs_count(&mut caio, group, &[1, 2, 1]).await;
    assert_eq!(
        refused(&mut bia, ClientMsg::LeaveGroup).await,
        no(GroupRefusal::NoGroup)
    );
    drop(ana);
    assert_eq!(sign_gone(&mut caio).await, group);
    world.nothing_left().await;
}

#[sqlx::test]
async fn a_duel_takes_its_player_out_of_the_group(pool: PgPool) {
    let catalog = java_and_duel_catalog(&pool).await;
    let world = World::start_with(&pool, catalog).await;
    let (ana, bia, caio) = tokio::join!(
        world.fighter("Ana"),
        world.fighter("Bia"),
        world.fighter("Caio"),
    );
    let accounts = [bia.id, caio.id];
    for id in accounts {
        world.learn_to_duel(id).await;
    }
    let (mut ana, mut bia, mut caio) = (ana.player, bia.player, caio.player);
    let group = open(&mut ana, GOLEM).await;
    enter(&mut bia, group).await;
    let ids = [ana.id, bia.id];
    members_are(&mut ana, &ids).await;

    world.duels.start(accounts, true).await.expect("a duel");
    let ids = [ana.id];
    members_are(&mut ana, &ids).await;
    signs_count(&mut caio, group, &[1, 2, 1]).await;
    assert_eq!(
        refused(&mut bia, ClientMsg::LeaveGroup).await,
        no(GroupRefusal::NoGroup)
    );
    drop(ana);
    assert_eq!(sign_gone(&mut caio).await, group);
    world.nothing_left().await;
}

/// Who is in a duel neither opens nor joins a group.
#[sqlx::test]
async fn a_group_waits_until_the_duel_is_over(pool: PgPool) {
    let catalog = java_and_duel_catalog(&pool).await;
    let world = World::start_with(&pool, catalog).await;
    let (ana, bia, caio) = tokio::join!(
        world.fighter("Ana"),
        world.fighter("Bia"),
        world.fighter("Caio"),
    );
    let accounts = [bia.id, caio.id];
    for id in accounts {
        world.learn_to_duel(id).await;
    }
    let (mut ana, mut bia) = (ana.player, bia.player);
    let group = open(&mut ana, GOLEM).await;
    world.duels.start(accounts, true).await.expect("a duel");

    let in_duel = ServerMsg::DuelRefused {
        reason: DuelRefusal::InDuel,
    };
    for msg in [
        ClientMsg::OpenGroup { boss: b(GOLEM) },
        ClientMsg::JoinGroup { group },
    ] {
        send(&mut bia, msg).await;
        assert_eq!(duel_news(&mut bia).await, in_duel);
    }
    assert_eq!(world.groups.open(), 1);
    drop(ana);
    world.nothing_left().await;
}

/// The duel queue and a group exclude each other: a group opened or joined
/// gives the place in the queue up, a refused one does not, and a member is
/// too busy to queue. So nobody is offered a duel while in a group.
#[sqlx::test]
async fn a_group_and_the_duel_queue_exclude_each_other(pool: PgPool) {
    let catalog = java_and_duel_catalog(&pool).await;
    let world = World::start_with(&pool, catalog).await;
    let (ana, bia, caio) = tokio::join!(
        world.fighter("Ana"),
        world.fighter("Bia"),
        world.fighter("Caio"),
    );
    for id in [ana.id, bia.id, caio.id] {
        world.learn_to_duel(id).await;
    }
    let (mut ana, mut bia, mut caio) = (ana.player, bia.player, caio.player);

    queue(&mut ana).await;
    let nobody = ClientMsg::OpenGroup { boss: b("nobody") };
    let missing = Missing::UnknownBoss;
    assert_eq!(
        refused(&mut ana, nobody).await,
        no(GroupRefusal::Locked { missing })
    );
    assert_eq!(world.duels.queued(), 1);
    send(&mut ana, ClientMsg::OpenGroup { boss: b(GOLEM) }).await;
    assert_eq!(duel_news(&mut ana).await, OUT);
    let group = lobby(&mut ana).await.group;
    assert_eq!(world.duels.queued(), 0);

    // Bia waits, with nobody to meet: Ana cannot come back to the queue.
    queue(&mut bia).await;
    send(&mut ana, ClientMsg::JoinDuelQueue).await;
    let busy = ServerMsg::DuelRefused {
        reason: DuelRefusal::Busy,
    };
    assert_eq!(duel_news(&mut ana).await, busy);
    assert_eq!(world.duels.queued(), 1);

    // Caio meets her, and she joins the group instead of accepting.
    send(&mut caio, ClientMsg::JoinDuelQueue).await;
    assert_eq!(duel_news(&mut caio).await, WAITING);
    let found = duel_news(&mut bia).await;
    assert!(matches!(found, ServerMsg::DuelFound { .. }), "{found:?}");
    assert_eq!(duel_news(&mut caio).await, found);
    send(&mut bia, ClientMsg::JoinGroup { group }).await;
    assert_eq!(duel_news(&mut bia).await, OUT);
    let ids = [ana.id, bia.id];
    members_are(&mut ana, &ids).await;
    assert_eq!(duel_news(&mut caio).await, WAITING);
    assert_eq!((world.duels.queued(), world.duels.players()), (1, 0));

    // Out of the group, Ana may queue again, and she meets Caio.
    send(&mut ana, ClientMsg::LeaveGroup).await;
    queue(&mut ana).await;
    let found = duel_news(&mut ana).await;
    assert!(matches!(found, ServerMsg::DuelFound { .. }), "{found:?}");
    assert_eq!(duel_news(&mut caio).await, found);

    drop((ana, bia));
    world.nothing_left().await;
}

/// The next message about a duel invite, or the start of a duel, skipping
/// everything else.
async fn invite_news(player: &mut Player) -> ServerMsg {
    loop {
        let msg = next_msg(&mut player.client).await;
        if matches!(
            msg,
            ServerMsg::Challenged { .. }
                | ServerMsg::ChallengeSent { .. }
                | ServerMsg::InviteSent { .. }
                | ServerMsg::InviteRefused { .. }
                | ServerMsg::DuelStarted { .. }
        ) {
            return msg;
        }
    }
}

/// `from` invites `to`, of the same arena, to a duel; returns the id `to` got.
async fn challenge(from: &mut Player, to: &mut Player) -> InviteId {
    send(from, ClientMsg::InvitePlayer { id: to.id }).await;
    assert_eq!(
        invite_news(from).await,
        ServerMsg::ChallengeSent { id: to.id }
    );
    match invite_news(to).await {
        ServerMsg::Challenged { invite, .. } => invite,
        other => panic!("expected Challenged, got {other:?}"),
    }
}

/// Sends `msg`, which must be refused; `invite` is the one it accepts.
async fn invite_refused(
    player: &mut Player,
    msg: ClientMsg,
    invite: Option<InviteId>,
) -> InviteRefusal {
    send(player, msg).await;
    match invite_news(player).await {
        ServerMsg::InviteRefused {
            invite: about,
            reason,
        } => {
            assert_eq!(about, invite);
            reason
        }
        other => panic!("expected InviteRefused, got {other:?}"),
    }
}

/// A member is as busy as in a duel: they send no duel invite, to a friend or
/// to a player of the arena, and nobody can send them one.
#[sqlx::test]
async fn a_member_neither_sends_nor_gets_a_duel_invite(pool: PgPool) {
    let catalog = java_and_duel_catalog(&pool).await;
    let world = World::start_with(&pool, catalog).await;
    let (ana, bia, caio) = tokio::join!(
        world.fighter("Ana"),
        world.fighter("Bia"),
        world.fighter("Caio"),
    );
    for id in [bia.id, caio.id] {
        world.learn_to_duel(id).await;
    }
    let handle = befriend(&pool, bia.id, caio.id).await;
    let (mut ana, mut bia, mut caio) = (ana.player, bia.player, caio.player);
    let group = open(&mut ana, GOLEM).await;
    enter(&mut bia, group).await;

    let to_friend = ClientMsg::InviteFriend {
        handle,
        kind: InviteKind::Duel,
    };
    for msg in [ClientMsg::InvitePlayer { id: caio.id }, to_friend] {
        let reason = invite_refused(&mut bia, msg, None).await;
        assert_eq!(reason, InviteRefusal::Busy);
        still_a_member(&mut bia).await;
    }
    // What a player in a duel gives as well: Caio is not told which.
    let to_bia = ClientMsg::InvitePlayer { id: bia.id };
    let reason = invite_refused(&mut caio, to_bia, None).await;
    assert_eq!(reason, InviteRefusal::NotAvailable);

    // Out of the group, both ways work again.
    send(&mut bia, ClientMsg::LeaveGroup).await;
    challenge(&mut bia, &mut caio).await;
    challenge(&mut caio, &mut bia).await;

    drop((ana, bia));
    world.nothing_left().await;
}

/// Accepting a duel invite from inside a group starts nothing, and the invite
/// waits for the member to leave.
#[sqlx::test]
async fn a_member_who_accepts_a_duel_invite_stays_in_the_group(pool: PgPool) {
    let catalog = java_and_duel_catalog(&pool).await;
    let world = World::start_with(&pool, catalog).await;
    let (ana, bia, caio) = tokio::join!(
        world.fighter("Ana"),
        world.fighter("Bia"),
        world.fighter("Caio"),
    );
    for id in [bia.id, caio.id] {
        world.learn_to_duel(id).await;
    }
    let (mut ana, mut bia, mut caio) = (ana.player, bia.player, caio.player);
    let invite = challenge(&mut caio, &mut bia).await;
    let group = open(&mut ana, GOLEM).await;
    enter(&mut bia, group).await;

    let accepts = ClientMsg::AcceptInvite { invite };
    let reason = invite_refused(&mut bia, accepts.clone(), Some(invite)).await;
    assert_eq!(reason, InviteRefusal::Busy);
    still_a_member(&mut bia).await;
    assert_eq!(world.duels.players(), 0);

    send(&mut bia, ClientMsg::LeaveGroup).await;
    send(&mut bia, accepts).await;
    let started = invite_news(&mut bia).await;
    assert!(
        matches!(started, ServerMsg::DuelStarted { .. }),
        "{started:?}"
    );

    drop((ana, bia));
    world.nothing_left().await;
}

/// Whoever opens or joins a group takes back the duel invites they had sent,
/// for good: an accept that comes later starts nothing.
#[sqlx::test]
async fn a_group_takes_back_the_duel_invites_sent_before(pool: PgPool) {
    let catalog = java_and_duel_catalog(&pool).await;
    let world = World::start_with(&pool, catalog).await;
    let (ana, bia, caio) = tokio::join!(
        world.fighter("Ana"),
        world.fighter("Bia"),
        world.fighter("Caio"),
    );
    for id in [ana.id, bia.id, caio.id] {
        world.learn_to_duel(id).await;
    }
    let (mut ana, mut bia, mut caio) = (ana.player, bia.player, caio.player);
    let from_ana = challenge(&mut ana, &mut caio).await;
    let from_bia = challenge(&mut bia, &mut caio).await;
    let group = open(&mut ana, GOLEM).await;
    enter(&mut bia, group).await;

    for invite in [from_ana, from_bia] {
        let accepts = ClientMsg::AcceptInvite { invite };
        let reason = invite_refused(&mut caio, accepts, Some(invite)).await;
        assert_eq!(reason, InviteRefusal::Expired);
    }
    assert_eq!(world.duels.players(), 0);
    // Ana still leads, and Bia is still with her.
    still_a_member(&mut bia).await;

    // Leaving does not bring an invite back. The second leave is answered,
    // so the first one was done.
    send(&mut bia, ClientMsg::LeaveGroup).await;
    assert_eq!(
        refused(&mut bia, ClientMsg::LeaveGroup).await,
        no(GroupRefusal::NoGroup)
    );
    let accepts = ClientMsg::AcceptInvite { invite: from_bia };
    let reason = invite_refused(&mut caio, accepts, Some(from_bia)).await;
    assert_eq!(reason, InviteRefusal::Expired);

    drop((ana, bia));
    world.nothing_left().await;
}

const WAITING: ServerMsg = ServerMsg::DuelQueue { waiting: true };
const OUT: ServerMsg = ServerMsg::DuelQueue { waiting: false };

/// Joins the duel queue and reads that it has a place.
async fn queue(player: &mut Player) {
    send(player, ClientMsg::JoinDuelQueue).await;
    assert_eq!(duel_news(player).await, WAITING);
}

/// The next message of the duel queue, skipping everything else.
async fn duel_news(player: &mut Player) -> ServerMsg {
    loop {
        let msg = next_msg(&mut player.client).await;
        if matches!(
            msg,
            ServerMsg::DuelQueue { .. }
                | ServerMsg::DuelFound { .. }
                | ServerMsg::DuelRefused { .. }
        ) {
            return msg;
        }
    }
}

/// Somebody outside the group reads the next signs, all of `group`, with
/// these numbers of players.
async fn signs_count(player: &mut Player, group: GroupId, players: &[u8]) {
    for &expected in players {
        let sign = sign(player).await;
        assert_eq!((sign.group, sign.players), (group, expected));
    }
}

/// A new look reaches the group, and stays for the next one joined.
#[sqlx::test]
async fn a_changed_look_reaches_the_group(pool: PgPool) {
    let world = World::start(&pool).await;
    let (ana, bia) = tokio::join!(world.fighter("Ana"), world.fighter("Bia"));
    let cookie = bia.cookie;
    let (mut ana, mut bia) = (ana.player, bia.player);
    let group = open(&mut ana, GOLEM).await;
    enter(&mut bia, group).await;
    assert_ne!(look_of(&mut ana, bia.id).await, LAST);

    let answer = change(&world.app, &cookie, &json!(LAST)).await;
    assert_eq!(answer, changed());
    assert_eq!(look_of(&mut ana, bia.id).await, LAST);

    send(&mut bia, ClientMsg::LeaveGroup).await;
    let ids = [ana.id];
    members_are(&mut ana, &ids).await;
    enter(&mut bia, group).await;
    assert_eq!(look_of(&mut ana, bia.id).await, LAST);
    drop((ana, bia));
    world.nothing_left().await;
}

/// The look of the member `of` in the next `GroupState` that has them.
async fn look_of(player: &mut Player, of: PlayerId) -> Look {
    loop {
        if let ServerMsg::GroupState { members, .. } = next_msg(&mut player.client).await
            && let Some(member) = members.iter().find(|member| member.id == of)
        {
            return member.look;
        }
    }
}

/// Why the boss does not take an answer.
async fn answer_refused(player: &mut Player) -> BossRefusal {
    let pick = BossPick::Answer(Pick::Option(0));
    send(player, ClientMsg::BossAnswer { pick }).await;
    boss_refusal(player).await
}

async fn coffee_refused(player: &mut Player) -> BossRefusal {
    send(player, ClientMsg::DrinkCoffee).await;
    boss_refusal(player).await
}

async fn boss_refusal(player: &mut Player) -> BossRefusal {
    loop {
        if let ServerMsg::BossRefused { reason, .. } = next_msg(&mut player.client).await {
            return reason;
        }
    }
}

/// A closed tab, and the same account in a second one (ADR 039).
#[sqlx::test]
async fn a_closed_tab_and_a_taken_seat_leave_the_group(pool: PgPool) {
    let world = World::start(&pool).await;
    let (ana, bia, caio) = tokio::join!(
        world.fighter("Ana"),
        world.fighter("Bia"),
        world.fighter("Caio"),
    );
    let ana_cookie = ana.cookie;
    let (mut ana, mut bia, mut caio) = (ana.player, bia.player, caio.player);
    let group = open(&mut ana, GOLEM).await;
    enter(&mut bia, group).await;
    enter(&mut caio, group).await;
    let ids = [ana.id, bia.id, caio.id];
    members_are(&mut ana, &ids).await;

    // Book ch. 15 (Drop): dropping the socket closes it with no goodbye.
    drop(bia);
    let ids = [ana.id, caio.id];
    members_are(&mut ana, &ids).await;

    // The leader's account opens the game again: its old place goes.
    let mut again = join(world.addr, Some(&ana_cookie), Lang::En).await;
    let first_ends = async { while let Some(Ok(_)) = ana.client.next().await {} };
    tokio::time::timeout(FRAME_WAIT, first_ends)
        .await
        .expect("the first connection ends");
    let ids = [caio.id];
    members_are(&mut caio, &ids).await;
    assert_eq!(
        refused(&mut again, ClientMsg::LeaveGroup).await,
        no(GroupRefusal::NoGroup)
    );

    // The last member's tab closes too.
    drop(caio);
    world.nothing_left().await;
}

/// The joiner's own progress counts, as it is in the database at the join.
#[sqlx::test]
async fn a_boss_locked_for_the_joiner_is_refused_until_it_opens(pool: PgPool) {
    let world = World::start(&pool).await;
    let (ana, bia) = tokio::join!(world.fighter("Ana"), world.fighter("Bia"));
    let (ana_id, bia_id) = (ana.id, bia.id);
    let (mut ana, mut bia) = (ana.player, bia.player);
    let golem_first = (
        GroupRefusal::Locked {
            missing: Missing::Bosses(vec![b(GOLEM)]),
        },
        Some(LOCKED_LINE.to_string()),
    );
    let open_it = ClientMsg::OpenGroup {
        boss: b(NULL_POINTER),
    };
    assert_eq!(refused(&mut ana, open_it).await, golem_first);
    assert_eq!(world.groups.open(), 0);

    // Beaten in another tab, say: neither connection was told.
    progress::save_victory(&pool, ana_id, &b(GOLEM))
        .await
        .unwrap();
    let group = open(&mut ana, NULL_POINTER).await;
    assert_eq!(
        refused(&mut bia, ClientMsg::JoinGroup { group }).await,
        golem_first
    );
    progress::save_victory(&pool, bia_id, &b(GOLEM))
        .await
        .unwrap();
    enter(&mut bia, group).await;

    for player in [&mut ana, &mut bia] {
        send(player, ClientMsg::LeaveGroup).await;
    }
    world.nothing_left().await;
}

/// A guest leads and joins on the first island of a track, where a guest may
/// fight alone, and nowhere else. (No guest can enter a later island's arena,
/// so the rule itself is also tested next to `boss::may_fight`.)
#[sqlx::test]
async fn a_guest_joins_on_a_first_island_only(pool: PgPool) {
    let world = World::start(&pool).await;
    let mut guest = join(world.addr, None, Lang::En).await;
    // The plaza is no arena.
    let golem = ClientMsg::OpenGroup { boss: b(GOLEM) };
    assert_eq!(
        refused(&mut guest, golem).await,
        no(GroupRefusal::NotInArena)
    );
    play_jvm_master(&mut guest).await;
    let (signs, ana) = tokio::join!(into_arena(&mut guest), world.fighter("Ana"));
    assert!(signs.is_empty());
    let mut ana = ana.player;

    let elsewhere = ClientMsg::OpenGroup {
        boss: b(SORT_GOLEM),
    };
    assert_eq!(
        refused(&mut guest, elsewhere).await,
        no(GroupRefusal::NotInArena)
    );
    let group = open(&mut guest, GOLEM).await;
    enter(&mut ana, group).await;
    send(&mut guest, ClientMsg::LeaveGroup).await;
    let ids = [ana.id];
    members_are(&mut ana, &ids).await;
    enter(&mut guest, group).await;

    drop((guest, ana));
    world.nothing_left().await;
}

/// The Portuguese and the English arena of one island are two rooms.
#[sqlx::test]
async fn a_group_of_another_arena_is_not_there(pool: PgPool) {
    let world = World::start(&pool).await;
    let mut ana = world.fighter("Ana").await.player;
    let group = open(&mut ana, GOLEM).await;

    let bia = world.fighter_in("Bia", Lang::Pt).await;
    assert!(bia.signs.is_empty());
    let mut bia = bia.player;
    assert_ne!(bia.room, ana.room);
    assert_eq!(
        refused(&mut bia, ClientMsg::JoinGroup { group }).await,
        no(GroupRefusal::NotAvailable)
    );
    // Still Ana's alone.
    send(&mut ana, ClientMsg::LeaveGroup).await;
    world.nothing_left().await;
}

/// A mute or a block, whoever of the two made it, takes the sign away and
/// refuses with the words of a group that is not there; undone, both come
/// back.
#[sqlx::test]
async fn a_mute_or_a_block_either_way_is_refused_alike(pool: PgPool) {
    let world = World::start(&pool).await;
    let (ana, bia) = tokio::join!(world.fighter("Ana"), world.fighter("Bia"));
    let (mut ana, mut bia) = (ana.player, bia.player);
    let group = open(&mut ana, GOLEM).await;
    let shown = sign(&mut bia).await;
    let nobody = GroupId(group.0.wrapping_add(1));
    let not_there = refused(&mut bia, ClientMsg::JoinGroup { group: nobody }).await;
    assert_eq!(not_there, no(GroupRefusal::NotAvailable));

    for by_leader in [true, false] {
        let id = if by_leader { bia.id } else { ana.id };
        for (hide, undo) in [
            (ClientMsg::Mute { id }, ClientMsg::Unmute { id }),
            (ClientMsg::Block { id }, ClientMsg::Unblock { id }),
        ] {
            let case = format!("{hide:?}, by the leader: {by_leader}");
            let by = if by_leader { &mut ana } else { &mut bia };
            send(by, hide).await;
            assert_eq!(sign_gone(&mut bia).await, group, "{case}");
            assert_eq!(
                refused(&mut bia, ClientMsg::JoinGroup { group }).await,
                not_there,
                "{case}"
            );
            let by = if by_leader { &mut ana } else { &mut bia };
            send(by, undo).await;
            assert_eq!(sign(&mut bia).await, shown, "{case}");
        }
    }

    // Nothing of it is left: Bia joins.
    enter(&mut bia, group).await;
    drop((ana, bia));
    world.nothing_left().await;
}
