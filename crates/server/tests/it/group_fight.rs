//! The fight of a boss group over real sockets (M8 Task 7, ADR 061 and 062):
//! two, three and four players against one boss, on the real clock and with a
//! real database.
//!
//! Every player is a [`Raider`], which looks for the right answer in each
//! frame it reads before the turn's result, so every test here is also a scan
//! for a leak. The timings themselves are tested with a paused clock in
//! `src/group/fight/tests.rs`, where a member who stops reading is too: over
//! a socket, the system's own buffers would read for them.

// Book ch. 11 (integration tests): this file sees the server as a client
// does, through its public API and its socket.
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use futures_util::future::join_all;
use lambdaria_server::{Settings, progress};
use lambdaria_shared::battle::{BattleState, HP};
use lambdaria_shared::content::IslandRef;
use lambdaria_shared::group::{HELPS, MAX_PLAYERS};
use lambdaria_shared::protocol::{
    BossPick, BossView, ClientMsg, GroupRefusal, GroupSign, Lang, PlayerId, QuestionCategory,
    QuestionId, QuestionPlace, QuestionReportRefusal, QuestionView, ServerMsg, decode,
};
use sqlx::PgPool;

use crate::group::World;
use crate::support::chat::next_msg;
use crate::support::group::{
    Asked, FOG_KEEPER, GOLEM, NEXT_ISLAND, NULL_POINTER, RUST_WORD, Raider, START_EN, START_PT,
    answer, asked, boss, gather, group_catalog, leak, pick, play, question_of, read_on,
    right_place, start, start_and_listen,
};
use crate::support::study::m;
use crate::support::world::{JVM_MASTER, world_settings};

/// A server with the questions of the group fights. Its clocks are the real
/// ones, far longer than a test, unless `settings` shortens them.
async fn serve(pool: &PgPool, settings: Settings) -> World {
    World::serve(pool, group_catalog(pool).await, settings).await
}

/// Players with these names, all on the Java track, inside the JVM arena.
async fn raiders(world: &World, names: &[&str]) -> Vec<Raider> {
    // Book ch. 17 (futures): they all walk to the arena at the same time.
    let joining = names
        .iter()
        .map(|name| Raider::join(world.addr, &world.pool, name));
    join_all(joining).await
}

/// The track stored for the account of `raider`.
async fn stored_track(pool: &PgPool, raider: &Raider) -> String {
    sqlx::query_scalar("SELECT track FROM accounts WHERE id = $1")
        .bind(raider.account.expect("an account"))
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Every victory stored, by account.
async fn victories(pool: &PgPool) -> Vec<(i64, String)> {
    sqlx::query_as("SELECT account_id, boss_id FROM boss_victories ORDER BY account_id, boss_id")
        .fetch_all(pool)
        .await
        .unwrap()
}

/// The victories over `boss_id` of these players and nobody else, as
/// [`victories`] gives them.
fn won_by<'a>(winners: impl IntoIterator<Item = &'a Raider>, boss_id: &str) -> Vec<(i64, String)> {
    let mut rows: Vec<(i64, String)> = winners
        .into_iter()
        .map(|raider| (raider.account.expect("an account"), boss_id.to_string()))
        .collect();
    rows.sort();
    rows
}

/// Reads up to the arena's sign being open, or closed.
async fn sign(raider: &mut Raider, open: bool) -> GroupSign {
    loop {
        if let ServerMsg::GroupSign { sign } = next_msg(&mut raider.player.client).await
            && sign.open == open
        {
            return sign;
        }
    }
}

/// The done-when of the task: four players of three tracks finish a fight,
/// and the victories stored are exactly those that count. They meet on an
/// island of the core: the sail to a track's island would change theirs.
#[sqlx::test]
async fn four_players_of_three_tracks_win_and_only_who_helped_scores(pool: PgPool) {
    let world = serve(&pool, world_settings()).await;
    let tracks = [
        ("Ana", "java"),
        ("Bia", "go"),
        ("Caio", "rust"),
        ("Davi", "java"),
    ];
    let joining = tracks.map(|(name, track)| Raider::join_core(world.addr, &pool, name, track));
    let mut raiders = join_all(joining).await;
    gather(&mut raiders, FOG_KEEPER).await;
    let state = start(&mut raiders).await;
    assert_eq!((state.hp, state.coffees), (HP, 4));

    // Davi never answers right.
    let turns = play(&mut raiders, |by| by != 3).await;

    // The turns go round, and each has its number.
    let first = turns[0].by;
    for (n, turn) in turns.iter().enumerate() {
        assert_eq!(turn.by, (first + n) % MAX_PLAYERS);
        assert_eq!(usize::try_from(turn.turn).unwrap(), n + 1);
        assert_eq!(turn.seconds, Some(120));
        // Everyone but the player asked may help, while there is a help left
        // and an option to spare.
        assert_eq!(turn.can_help, [0, 1, 2, 3].map(|seat| seat != turn.by));
    }
    // Each question is in the version of the track of whoever is asked.
    for turn in &turns {
        if question_of(turn).is_some() {
            let in_rust = format!("{:?}", turn.view).contains(RUST_WORD);
            assert_eq!(in_rust, turn.by == 2, "{:?}", turn.view);
        }
    }
    let was_asked = |by: usize| {
        turns
            .iter()
            .any(|turn| turn.by == by && question_of(turn).is_some())
    };
    assert!(was_asked(2) && was_asked(0), "both versions were asked");
    // The place of an option says nothing: the right one moves around.
    let places: BTreeSet<usize> = turns.iter().map(|turn| right_place(&turn.view)).collect();
    assert!(places.len() > 1, "always at {places:?}");

    for (at, raider) in raiders.iter_mut().enumerate() {
        let ServerMsg::GroupOver {
            won,
            counted,
            state,
            receipt,
        } = raider.over().await
        else {
            unreachable!("`over` returns a GroupOver");
        };
        assert!(won);
        assert_eq!(counted, at != 3);
        assert_eq!(state.boss_life, 0);
        assert_eq!(receipt, None, "an account needs none");
        raider.lobby().await;
    }
    assert_eq!(victories(&pool).await, won_by(&raiders[..3], FOG_KEEPER));
    // Nothing on the way here changed a track: they were three until the end.
    for (raider, (name, track)) in raiders.iter().zip(tracks) {
        assert_eq!(stored_track(&pool, raider).await, track, "{name}");
    }
    drop(raiders);
    world.nothing_left().await;
}

/// A lost fight counts for nobody, the arena sees the sign close and open
/// again, and the next fight starts from the beginning.
#[sqlx::test]
async fn a_lost_fight_stores_nothing_and_the_group_plays_again(pool: PgPool) {
    let world = serve(&pool, world_settings()).await;
    let names = ["Ana", "Bia", "Caio"];
    let mut raiders = raiders(&world, &names).await;
    let mut caio = raiders.pop().expect("three players");
    let group = gather(&mut raiders, GOLEM).await;
    let before = start(&mut raiders).await;

    let closed = sign(&mut caio, false).await;
    assert_eq!((closed.group, closed.players), (group, 2));
    assert_eq!(
        caio.refused(ClientMsg::JoinGroup { group }).await,
        GroupRefusal::NotAvailable
    );

    play(&mut raiders, |_| false).await;
    for raider in &mut raiders {
        let over = raider.over().await;
        assert!(
            matches!(
                over,
                ServerMsg::GroupOver {
                    won: false,
                    counted: false,
                    state: BattleState { hp: 0, .. },
                    receipt: None,
                }
            ),
            "{over:?}"
        );
        raider.lobby().await;
    }
    assert!(victories(&pool).await.is_empty());

    // Caio, refused during the fight, may join now.
    assert_eq!(sign(&mut caio, true).await.group, group);
    caio.send(ClientMsg::JoinGroup { group }).await;
    raiders.push(caio);
    for raider in &mut raiders {
        raider.group_of(3).await;
    }
    let again = start(&mut raiders).await;
    assert_eq!((again.hp, again.coffees, again.phase), (HP, 3, 1));
    assert_eq!(again.boss_life, again.total);
    assert!(
        again.total > before.total,
        "one more player, more questions"
    );
    let turn = asked(&mut raiders).await;
    assert_eq!(turn.turn, 1);
    assert_eq!(turn.can_help, [0, 1, 2].map(|seat| seat != turn.by));
    let state = answer(&mut raiders, &turn, true).await;
    assert_eq!((state.hp, state.boss_life), (HP, again.total - 1));
    drop(raiders);
    world.nothing_left().await;
}

/// The clock: a missed turn passes, a second one in a row is the way out,
/// and the last player left has all the time in the world. Nobody answers
/// while there is a clock, so a slow machine changes nothing.
#[sqlx::test]
async fn who_misses_two_turns_is_out_and_the_last_one_wins_alone(pool: PgPool) {
    let settings = Settings {
        group_turn: Duration::from_secs(1),
        ..world_settings()
    };
    let world = serve(&pool, settings).await;
    let names = ["Ana", "Bia", "Caio"];
    let mut raiders = raiders(&world, &names).await;
    let group = gather(&mut raiders, GOLEM).await;
    start(&mut raiders).await;

    let mut missed: Vec<(PlayerId, Asked)> = Vec::new();
    let mut out = Vec::new();
    while raiders.len() > 1 {
        let now = asked(&mut raiders).await;
        assert_eq!(now.seconds, Some(1));
        let (turn, by) = (now.turn, raiders[now.by].player.id);
        let again = missed.iter().any(|(id, _)| *id == by);
        if again {
            // Their next message is that they are out...
            let mut gone = raiders.remove(now.by);
            let last = gone.next().await;
            assert!(
                matches!(
                    last,
                    ServerMsg::GroupRefused {
                        reason: GroupRefusal::Away,
                        line: None,
                    }
                ),
                "{last:?}"
            );
            // ... and they are: there is nothing to leave, nor a way back.
            assert_eq!(
                gone.refused(ClientMsg::LeaveGroup).await,
                GroupRefusal::NoGroup
            );
            assert_eq!(
                gone.refused(ClientMsg::JoinGroup { group }).await,
                GroupRefusal::NotAvailable
            );
            out.push(gone);
        } else {
            missed.push((by, now));
        }
        // The others hear of the turn, and of the group without them. A
        // refusal here, such as an `Away` meant for the other, would fail.
        let here = raiders.len();
        for raider in &mut raiders {
            let msg = raider
                .until(|msg| matches!(msg, ServerMsg::GroupPassed { .. }))
                .await;
            assert_eq!(msg, ServerMsg::GroupPassed { turn, by });
            if again {
                raider.group_of(here).await;
            }
        }
    }

    // Three missed one turn each, and then two of them another.
    let alone = asked(&mut raiders).await;
    assert_eq!((alone.turn, alone.seconds), (6, None));
    // An answer to the turn they missed is too late, and changes nothing.
    let id = raiders[0].player.id;
    let (_, before) = missed
        .iter()
        .find(|(by, _)| *by == id)
        .expect("everyone missed a turn");
    let late = ClientMsg::GroupAnswer {
        turn: before.turn,
        pick: pick(&before.view, true),
    };
    assert_eq!(raiders[0].refused(late).await, GroupRefusal::NotYourTurn);
    let state = answer(&mut raiders, &alone, true).await;
    // One right answer, and no health lost for the missed turns.
    assert_eq!((state.hp, state.boss_life), (HP, state.total - 1));
    read_on(&mut raiders, alone.turn).await;

    let turns = play(&mut raiders, |_| true).await;
    assert_eq!(turns[0].turn, alone.turn + 1);
    assert!(turns.iter().all(|turn| turn.seconds.is_none()));
    let over = raiders[0].over().await;
    assert!(
        matches!(
            over,
            ServerMsg::GroupOver {
                won: true,
                counted: true,
                ..
            }
        ),
        "{over:?}"
    );
    raiders[0].lobby().await;
    assert_eq!(victories(&pool).await, won_by(&raiders, GOLEM));
    drop((raiders, out));
    world.nothing_left().await;
}

/// Nobody presses "Continue": the next turn comes when the time to read ends.
#[sqlx::test]
async fn a_result_nobody_leaves_ends_by_itself(pool: PgPool) {
    let settings = Settings {
        group_result: Duration::from_secs(1),
        ..world_settings()
    };
    let world = serve(&pool, settings).await;
    let mut raiders = raiders(&world, &["Ana", "Bia"]).await;
    gather(&mut raiders, GOLEM).await;
    start(&mut raiders).await;
    let first = asked(&mut raiders).await;
    answer(&mut raiders, &first, true).await;
    let second = asked(&mut raiders).await;
    assert_eq!((second.turn, second.by), (first.turn + 1, 1 - first.by));
    drop(raiders);
    world.nothing_left().await;
}

/// The boss speaks the language of the room, whatever the server's default.
#[sqlx::test]
async fn a_fight_is_in_the_language_of_its_room(pool: PgPool) {
    let world = serve(&pool, world_settings()).await;
    for (lang, names, words) in [
        (Lang::En, ["Ana", "Bia"], START_EN),
        (Lang::Pt, ["Caio", "Davi"], START_PT),
    ] {
        let joining = names.map(|name| Raider::join_in(lang, world.addr, &pool, name));
        let mut raiders = join_all(joining).await;
        gather(&mut raiders, GOLEM).await;
        let (_, said) = start_and_listen(&mut raiders).await;
        assert_eq!(said, words);
    }
    world.nothing_left().await;
}

/// What comes out of turn, twice or late is refused and changes nothing.
#[sqlx::test]
async fn late_and_repeated_messages_change_nothing(pool: PgPool) {
    let world = serve(&pool, world_settings()).await;
    let mut raiders = raiders(&world, &["Ana", "Bia"]).await;
    gather(&mut raiders, GOLEM).await;
    let before = start(&mut raiders).await;

    let first = asked(&mut raiders).await;
    let (turn, by, other) = (first.turn, first.by, 1 - first.by);
    let right = |turn: u32| ClientMsg::GroupAnswer {
        turn,
        pick: pick(&first.view, true),
    };
    // The right answer, from the wrong player and for a turn to come.
    let not_yours = GroupRefusal::NotYourTurn;
    assert_eq!(raiders[other].refused(right(turn)).await, not_yours);
    assert_eq!(raiders[by].refused(right(turn + 1)).await, not_yours);
    // Nobody helps themselves, nor goes on before a result.
    assert_eq!(
        raiders[by].refused(ClientMsg::GroupHelp { turn }).await,
        GroupRefusal::CannotHelp
    );
    assert_eq!(
        raiders[other].refused(ClientMsg::GroupReady { turn }).await,
        not_yours
    );
    // Nothing to heal: the coffee is kept.
    assert_eq!(
        raiders[other].refused(ClientMsg::GroupCoffee).await,
        GroupRefusal::NoCoffee
    );

    let hurt = answer(&mut raiders, &first, false).await;
    assert_eq!((hurt.hp, hurt.boss_life), (HP - 25, before.boss_life));
    assert_eq!(hurt.coffees, 2);
    // A second answer cannot mend the first, nor a help.
    assert_eq!(raiders[by].refused(right(turn)).await, not_yours);
    assert_eq!(
        raiders[other].refused(ClientMsg::GroupHelp { turn }).await,
        GroupRefusal::CannotHelp
    );

    read_on(&mut raiders, turn).await;
    let second = asked(&mut raiders).await;
    assert_eq!((second.turn, second.by), (turn + 1, other));
    assert_eq!(
        raiders[by].refused(ClientMsg::GroupReady { turn }).await,
        not_yours
    );
    // Their turn, but the number is of the one before.
    assert_eq!(raiders[other].refused(right(turn)).await, not_yours);
    let state = answer(&mut raiders, &second, true).await;
    assert_eq!(
        (state.hp, state.boss_life, state.coffees),
        (hurt.hp, before.boss_life - 1, 2)
    );
    drop(raiders);
    world.nothing_left().await;
}

/// Three helps at the same moment, for a question that can lose two options:
/// two go through, and the third costs nothing.
#[sqlx::test]
async fn helps_at_the_same_moment_take_different_wrong_options(pool: PgPool) {
    let world = serve(&pool, world_settings()).await;
    let names = ["Ana", "Bia", "Caio", "Davi"];
    let mut raiders = raiders(&world, &names).await;
    gather(&mut raiders, GOLEM).await;
    start(&mut raiders).await;
    let now = asked(&mut raiders).await;
    let turn = now.turn;
    for (at, raider) in raiders.iter_mut().enumerate() {
        if at != now.by {
            raider.send(ClientMsg::GroupHelp { turn }).await;
        }
    }

    // Everyone reads the same two helps, in the same order.
    let mut seen = Vec::new();
    for raider in &mut raiders {
        let mut helps = Vec::new();
        for _ in 0..2 {
            let msg = raider
                .until(|msg| matches!(msg, ServerMsg::GroupHelped { .. }))
                .await;
            if let ServerMsg::GroupHelped {
                turn: of,
                by,
                removed,
                ..
            } = msg
            {
                assert_eq!(of, turn);
                helps.push((by, removed));
            }
        }
        seen.push(helps);
    }
    assert!(seen.iter().all(|helps| *helps == seen[0]), "{seen:?}");
    let [(one, gone), (two, also_gone)] = &seen[0][..] else {
        panic!("expected two helps, got {seen:?}");
    };
    assert_ne!(one, two);
    // That neither is the right one, `Raider::next` checked.
    assert_ne!(gone, also_gone);
    let third = raiders
        .iter()
        .enumerate()
        .position(|(at, raider)| at != now.by && ![*one, *two].contains(&raider.player.id))
        .expect("three players helped");
    assert_eq!(raiders[third].refusal().await, GroupRefusal::CannotHelp);

    // An option that went away cannot be picked, and the turn goes on.
    for removed in [gone, also_gone] {
        let pick = removed.clone();
        assert_eq!(
            raiders[now.by]
                .refused(ClientMsg::GroupAnswer { turn, pick })
                .await,
            GroupRefusal::InvalidPick
        );
    }
    answer(&mut raiders, &now, true).await;
    let msg = raiders[0]
        .until(|msg| matches!(msg, ServerMsg::GroupState { .. }))
        .await;
    let ServerMsg::GroupState { members, .. } = msg else {
        unreachable!("`until` returns what was asked for");
    };
    for member in members {
        let helped = [*one, *two].contains(&member.id);
        assert_eq!(member.helps, HELPS - u8::from(helped), "{member:?}");
    }
    drop(raiders);
    world.nothing_left().await;
}

/// Whoever starts a lesson instead leaves the fight, and the others do not
/// wait for them to press "Continue". Nor do they wait for the player asked
/// who closes the tab.
#[sqlx::test]
async fn who_leaves_while_a_result_is_read_is_not_waited_for(pool: PgPool) {
    let world = serve(&pool, world_settings()).await;
    let names = ["Ana", "Caio", "Bia"];
    let mut raiders = raiders(&world, &names).await;
    gather(&mut raiders, GOLEM).await;
    start(&mut raiders).await;
    let now = asked(&mut raiders).await;
    answer(&mut raiders, &now, true).await;

    // Everyone but Bia.
    read_on(&mut raiders[..2], now.turn).await;
    for raider in &mut raiders {
        raider
            .until(|msg| matches!(msg, ServerMsg::GroupWaiting { ready, .. } if ready.len() == 2))
            .await;
    }
    let mut bia = raiders.pop().expect("three players");
    bia.send(ClientMsg::StartChapter {
        master: m(JVM_MASTER),
        chapter: 1,
    })
    .await;
    for raider in &mut raiders {
        raider.group_of(2).await;
    }
    // Without another "Continue", and long before the 30 seconds.
    let next = asked(&mut raiders).await;
    assert_eq!((next.turn, next.seconds), (now.turn + 1, Some(120)));
    assert_eq!(
        bia.refused(ClientMsg::GroupReady { turn: next.turn }).await,
        GroupRefusal::NoGroup
    );
    // The player asked closes the tab: the other one is alone, with no clock.
    drop(raiders.remove(next.by));
    raiders[0].group_of(1).await;
    let last = asked(&mut raiders).await;
    assert_eq!((last.turn, last.seconds), (next.turn + 1, None));
    drop(raiders);
    world.nothing_left().await;
    drop(bia);
}

/// Each stored victory with the moment it was won.
async fn when_won(pool: &PgPool) -> Vec<(i64, String, String)> {
    sqlx::query_as(
        "SELECT account_id, boss_id, first_won_at::text FROM boss_victories
         ORDER BY account_id, boss_id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

/// A victory does what a solo one does, down to the island it opens, and the
/// second one changes nothing.
#[sqlx::test]
async fn a_second_victory_changes_nothing(pool: PgPool) {
    let world = serve(&pool, world_settings()).await;
    let mut raiders = raiders(&world, &["Ana", "Bia"]).await;
    for raider in &raiders {
        let account = raider.account.expect("an account");
        progress::save_victory(&pool, account, &boss(GOLEM))
            .await
            .unwrap();
    }
    gather(&mut raiders, NULL_POINTER).await;
    start(&mut raiders).await;
    play(&mut raiders, |_| true).await;
    let opened = ServerMsg::IslandOpened {
        island: IslandRef::try_from(NEXT_ISLAND.to_string()).unwrap(),
    };
    for raider in &mut raiders {
        raider.over().await;
        let told = raider.next().await;
        let ServerMsg::Progress { progress: view } = told else {
            panic!("expected the progress after the victory, got {told:?}");
        };
        assert!(view.progress.bosses.contains(&boss(NULL_POINTER)));
        assert_eq!(raider.next().await, opened);
        raider.lobby().await;
    }
    let once = when_won(&pool).await;
    assert_eq!(once.len(), 4, "two bosses each");

    start(&mut raiders).await;
    play(&mut raiders, |_| true).await;
    for raider in &mut raiders {
        let over = raider.over().await;
        assert!(
            matches!(
                over,
                ServerMsg::GroupOver {
                    won: true,
                    counted: true,
                    ..
                }
            ),
            "{over:?}"
        );
        // Up to the lobby, nothing opens again.
        loop {
            match raider.next().await {
                ServerMsg::GroupState { state: None, .. } => break,
                ServerMsg::Progress { .. } => {}
                other => panic!("expected the lobby, got {other:?}"),
            }
        }
    }
    assert_eq!(when_won(&pool).await, once);
    drop(raiders);
    world.nothing_left().await;
}

/// One player's save finds its row locked: they alone get an error, and the
/// other one does not wait for it.
#[sqlx::test]
async fn a_save_that_fails_is_that_players_alone(pool: PgPool) {
    let world = serve(&pool, world_settings()).await;
    let mut raiders = raiders(&world, &["Ana", "Bia"]).await;
    gather(&mut raiders, GOLEM).await;
    start(&mut raiders).await;
    // The same row, not committed: Bia's save waits for it until its time
    // limit, 2 seconds.
    let mut locked = pool.begin().await.unwrap();
    sqlx::query("INSERT INTO boss_victories (account_id, boss_id) VALUES ($1, $2)")
        .bind(raiders[1].account)
        .bind(GOLEM)
        .execute(&mut *locked)
        .await
        .unwrap();
    play(&mut raiders, |_| true).await;

    let [ana, bia] = &mut raiders[..] else {
        panic!("two players");
    };
    // Book ch. 17 (`join!`): both are read at the same time, so each moment
    // is when the message came, not when its turn to be read did.
    let ((over, ana_at), (reason, bia_at)) =
        tokio::join!(async { (ana.over().await, Instant::now()) }, async {
            (bia.refusal().await, Instant::now())
        },);
    assert!(
        matches!(
            over,
            ServerMsg::GroupOver {
                won: true,
                counted: true,
                ..
            }
        ),
        "{over:?}"
    );
    assert_eq!(reason, GroupRefusal::ServerError);
    assert!(ana_at < bia_at, "Ana waited for Bia's save");
    locked.rollback().await.unwrap();
    // Both are still in the group.
    for raider in &mut raiders {
        raider.lobby().await;
    }
    assert_eq!(victories(&pool).await, won_by(&raiders[..1], GOLEM));
    // And may fight again.
    start(&mut raiders).await;
    drop(raiders);
    world.nothing_left().await;
}

/// A guest fights beside an account. Their victory is a signed receipt, and
/// nothing of theirs is stored.
#[sqlx::test]
async fn a_guest_wins_a_receipt(pool: PgPool) {
    let world = serve(&pool, world_settings()).await;
    let (ana, guest) = tokio::join!(
        Raider::join(world.addr, &pool, "Ana"),
        Raider::guest(world.addr),
    );
    let mut raiders = vec![ana, guest];
    gather(&mut raiders, GOLEM).await;
    start(&mut raiders).await;
    play(&mut raiders, |_| true).await;
    for raider in &mut raiders {
        let ServerMsg::GroupOver {
            won,
            counted,
            receipt,
            ..
        } = raider.over().await
        else {
            unreachable!("`over` returns a GroupOver");
        };
        assert!(won && counted);
        assert_eq!(receipt.is_some(), raider.account.is_none());
        raider.lobby().await;
    }
    assert_eq!(victories(&pool).await, won_by(&raiders[..1], GOLEM));
    drop(raiders);
    world.nothing_left().await;
}

/// Whoever answered a question may report it, under the master or the boss
/// it came from. The others only read it.
#[sqlx::test]
async fn only_who_answered_a_question_may_report_it(pool: PgPool) {
    let world = serve(&pool, world_settings()).await;
    let mut raiders = raiders(&world, &["Ana", "Bia"]).await;
    gather(&mut raiders, GOLEM).await;
    raiders[0].send(ClientMsg::StartGroup).await;
    let mut fought = None;
    for raider in &mut raiders {
        let started = raider
            .until(|msg| matches!(msg, ServerMsg::BossStarted { .. }))
            .await;
        if let ServerMsg::BossStarted { boss, .. } = started {
            fought = Some(boss);
        }
    }
    let fought = fought.expect("the fight names its boss");
    let turns = play(&mut raiders, |_| true).await;

    // One of the boss's own questions, then an extra one.
    for lent in [false, true] {
        let (by, question, lender) = turns
            .iter()
            .filter(|turn| turn.lender.is_some() == lent)
            .find_map(|turn| Some((turn.by, question_of(turn)?.clone(), turn.lender.clone())))
            .expect("the fight asked both kinds");
        // Only what the messages said, as a client has nothing else.
        let (place, source) = match lender {
            Some(master) => (QuestionPlace::Chapter, master),
            None => (QuestionPlace::Boss, fought.as_str().to_string()),
        };
        let report = ClientMsg::ReportQuestion {
            place,
            source,
            question,
            category: QuestionCategory::Unclear,
            text: None,
        };
        let answered = |msg: &ServerMsg| {
            matches!(
                msg,
                ServerMsg::QuestionReported | ServerMsg::QuestionReportRefused { .. }
            )
        };
        raiders[by].send(report.clone()).await;
        assert_eq!(
            raiders[by].until(answered).await,
            ServerMsg::QuestionReported
        );
        raiders[1 - by].send(report).await;
        assert_eq!(
            raiders[1 - by].until(answered).await,
            ServerMsg::QuestionReportRefused {
                reason: QuestionReportRefusal::NotAnswered,
            }
        );
    }
    drop(raiders);
    world.nothing_left().await;
}

/// The scan of these tests finds each way of telling the answer, and nothing
/// in a clean frame.
#[test]
fn the_scan_finds_a_leak() {
    let frame = |msg: &str| format!(r#"{{"v":2,"msg":{msg}}}"#);
    let turn = |more: &str, text: &str, options: &str| {
        frame(&format!(
            r#"{{"type":"group_turn","turn":3,"target":9,"seconds":120,{more}"view":{{"kind":"attack","id":"full-queue","format":"log","name":"Full queue","title":"T","text":"{text}","options":[{options}]}},"n":2,"of":8,"phase":1,"can_help":true}}"#
        ))
    };
    let options = r#""keep-a-copy","drain-the-queue","trim-the-wick""#;
    let clean = turn("", "The queue is full.", options);
    assert_eq!(leak(None, &clean), None);
    for leaking in [
        turn(r#""right":1,"#, "The queue is full.", options),
        turn("", "WMARKER of full-queue.", options),
        turn(
            "",
            "The queue is full.",
            &format!(r#"{options},"drain-the-queue""#),
        ),
    ] {
        assert!(leak(None, &leaking).is_some(), "missed in {leaking}");
    }

    let Ok(ServerMsg::GroupTurn { view, .. }) = decode(&clean) else {
        panic!("not a turn: {clean}");
    };
    let refused = |line: &str| {
        frame(&format!(
            r#"{{"type":"group_refused","reason":{{"kind":"not_your_turn"}},"line":"{line}"}}"#
        ))
    };
    let helped = |removed: &str| {
        frame(&format!(
            r#"{{"type":"group_helped","turn":3,"by":7,"removed":{{"technique":"{removed}"}},"can_help":false}}"#
        ))
    };
    assert_eq!(leak(Some(&view), &refused("Not now.")), None);
    assert!(leak(Some(&view), &refused("Try drain-the-queue.")).is_some());
    assert_eq!(leak(Some(&view), &helped("keep-a-copy")), None);
    assert!(leak(Some(&view), &helped("drain-the-queue")).is_some());

    // A question's right option too, by its text.
    let question = BossView::Question {
        id: QuestionId::new("c1-q1").unwrap(),
        view: QuestionView::Choice {
            q: None,
            options: vec!["one bravo".to_string(), "one alpha".to_string()],
            snippet: None,
            lang: None,
        },
    };
    assert!(matches!(pick(&question, true), BossPick::Answer(_)));
    assert_ne!(pick(&question, true), pick(&question, false));
    assert_eq!(leak(Some(&question), &refused("It is one bravo.")), None);
    assert!(leak(Some(&question), &refused("It is one alpha.")).is_some());
}
