//! Duels over real sockets (M6 Task 6), and the duel invite (M6 Task 8). No test depends on a tight race:
//! the durations are long unless the clock is what the test is about.

use std::net::SocketAddr;
use std::time::Duration;

use futures_util::StreamExt;
use lambdaria_server::{DuelHandle, Settings, StartError, app_and_duels, progress};
use lambdaria_shared::content::BossId;
use lambdaria_shared::duel::rating::{self, Outcome};
use lambdaria_shared::friends::{InviteId, InviteKind, InviteRefusal};
use lambdaria_shared::progress::ChapterProgress;
use lambdaria_shared::protocol::{
    CLOSE_REASON_REPLACED, ClientMsg, DraftAction, DuelEnding, DuelId, DuelRefusal, DuelScore,
    DuelSide, DuelStage, Gesture, Lang, Pick, PlayerId, RoomName, ServerMsg, TilePos, decode,
    encode,
};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tokio_tungstenite::tungstenite::Message;

use crate::support::chat::{
    FRAME_WAIT, account, hold_the_clock, join, next_hidden, next_msg, pause_clock, send, settings,
    stored,
};
use crate::support::duel::{
    Dueler, Entrant, answer, assert_no_leak, duel_catalog, duel_server, duel_server_on,
    duel_settings, entrant, free_topic, play_draft, play_round,
};
use crate::support::study::m;
use crate::support::world::{walk_to, welcomed};

/// A server, two players who finished `masters` topics, and a duel between
/// them that both have been told of.
struct Table {
    addr: SocketAddr,
    duels: DuelHandle,
    entrants: [Entrant; 2],
    players: [Dueler; 2],
    sides: [DuelSide; 2],
}

async fn table(pool: &PgPool, settings: Settings, masters: usize) -> Table {
    let catalog = duel_catalog(pool).await;
    let entrants = [
        entrant(pool, "Ana", Lang::Pt, masters).await,
        entrant(pool, "Bruno", Lang::En, masters).await,
    ];
    let (addr, duels) = duel_server(settings, pool, catalog).await;
    let mut players = [
        Dueler::join(addr, &entrants[0]).await,
        Dueler::join(addr, &entrants[1]).await,
    ];
    let accounts = [entrants[0].id, entrants[1].id];
    duels.start(accounts, true).await.expect("the duel starts");
    let sides = [players[0].started().await, players[1].started().await];
    assert_ne!(sides[0], sides[1]);
    Table {
        addr,
        duels,
        entrants,
        players,
        sides,
    }
}

/// The `DuelOver` a player reads next.
async fn over(player: &mut Dueler) -> (DuelEnding, DuelScore, usize) {
    match player.next().await {
        ServerMsg::DuelOver {
            ending,
            score,
            missed,
        } => (ending, score, missed.len()),
        msg => panic!("expected DuelOver, got {msg:?}"),
    }
}

/// Waits for the registry to forget every duel.
async fn forgotten(duels: &DuelHandle) {
    let gone = async {
        while duels.players() > 0 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(FRAME_WAIT, gone)
        .await
        .expect("the duel leaves the registry");
}

#[sqlx::test]
async fn two_players_finish_a_duel_with_bans_and_picks(pool: PgPool) {
    let mut table = table(&pool, duel_settings(), 6).await;
    let [a, b] = &mut table.players;
    let state = a.draft_state().await;
    // Not the whole state: each reads the seconds left at its own moment.
    assert_eq!(state.topics, b.draft_state().await.topics);
    assert_eq!(state.topics.len(), 6);
    assert_eq!((state.step, state.action), (0, DraftAction::Ban));
    assert!(state.banned.is_empty() && state.picked.is_empty());

    // Out of turn, a stale step and an unknown topic change nothing: the
    // next state both read is the one after the mover's own choice.
    let mover = usize::from(state.turn != table.sides[0]);
    let choice = ClientMsg::DuelDraft { step: 0, topic: 0 };
    table.players[1 - mover].send(choice.clone()).await;
    table.players[1 - mover].sync().await;
    let _ = table.players[mover].next().await;
    let stale = ClientMsg::DuelDraft { step: 3, topic: 1 };
    table.players[mover].send(stale).await;
    let unknown = ClientMsg::DuelDraft { step: 0, topic: 9 };
    table.players[mover].send(unknown).await;
    table.players[mover].send(choice).await;
    let [a, b] = &mut table.players;
    let state = a.draft_state().await;
    assert_eq!(state, b.draft_state().await);
    assert_eq!((state.step, state.banned.clone()), (1, vec![0]));
    assert_eq!(free_topic(&state), 1);

    let mut questions = play_draft(&mut table.players, table.sides, state).await;
    for round in 0..7 {
        // The same question for both, each in their language.
        assert_eq!(questions[0].round, round);
        assert_eq!(questions[0].topic, questions[1].topic);
        let texts = format!("{:?}{:?}", questions[0].view, questions[1].view);
        assert!(texts.contains("Pergunta") && texts.contains("Question"));

        let [a, b] = play_round(&mut table.players, &questions, [true, false]).await;
        assert_eq!((a.round, b.round), (round, round));
        assert!(
            a.yours
                .is_some_and(|result| result.right && result.points > 0)
        );
        assert_eq!(b.theirs, a.yours);
        assert!(
            b.yours
                .is_some_and(|result| !result.right && result.points == 0)
        );
        assert_eq!(a.score.yours, b.score.theirs);
        if round < 6 {
            let [a, b] = &mut table.players;
            questions = [a.question().await, b.question().await];
        }
    }

    let [a, b] = &mut table.players;
    let (ending, score, missed) = over(a).await;
    assert_eq!((ending, missed), (DuelEnding::Won, 0));
    assert!(score.yours >= 700 && score.theirs == 0);
    let (ending, _, missed) = over(b).await;
    assert_eq!((ending, missed), (DuelEnding::Lost, 7));
    // Forgotten before `DuelOver` was sent.
    assert_eq!(table.duels.players(), 0);
    let last = b.frames.last().unwrap();
    assert!(last.contains("WMARKER"), "the explanations come at the end");
    assert_no_leak(&a.frames);
    assert_no_leak(&b.frames);
}

#[sqlx::test]
async fn with_few_topics_a_duel_starts_at_the_first_round(pool: PgPool) {
    let mut table = table(&pool, duel_settings(), 3).await;
    let [a, b] = &mut table.players;
    let first = a.question().await;
    assert_eq!(first.topic, b.question().await.topic);

    a.send(ClientMsg::DuelGesture {
        gesture: Gesture::Wave,
    })
    .await;
    let gesture = ServerMsg::DuelGesture {
        side: table.sides[0],
        gesture: Gesture::Wave,
    };
    assert_eq!(a.next().await, gesture);
    assert_eq!(b.next().await, gesture);

    b.send(ClientMsg::LeaveDuel).await;
    assert_eq!(over(a).await.0, DuelEnding::WonByForfeit);
    assert_eq!(over(b).await.0, DuelEnding::LostByForfeit);
    assert_eq!(table.duels.players(), 0);
}

#[sqlx::test]
async fn only_the_first_answer_to_the_open_round_counts(pool: PgPool) {
    let mut table = table(&pool, duel_settings(), 3).await;
    let [a, b] = &mut table.players;
    let questions = [a.question().await, b.question().await];

    // Picks that were not offered, then an answer and a second one.
    for pick in [Pick::Option(9), Pick::Line(1)] {
        a.send(ClientMsg::DuelAnswer { round: 0, pick }).await;
    }
    a.send(answer(&questions[0], false)).await;
    a.send(answer(&questions[0], true)).await;
    a.sync().await;
    assert_eq!(b.next().await, ServerMsg::DuelAnswered);
    assert!(matches!(b.next().await, ServerMsg::DuelGesture { .. }));
    b.send(answer(&questions[1], true)).await;
    let closed = a.closed_round().await;
    assert!(closed.yours.is_some_and(|result| !result.right));
    b.closed_round().await;

    let next = [a.question().await, b.question().await];
    // An answer to the round before is dropped.
    a.send(answer(&questions[0], true)).await;
    a.sync().await;
    assert!(matches!(b.next().await, ServerMsg::DuelGesture { .. }));
    b.send(answer(&next[1], true)).await;
    assert_eq!(a.next().await, ServerMsg::DuelAnswered);
    a.send(answer(&next[0], false)).await;
    let closed = a.closed_round().await;
    assert_eq!(closed.round, 1);
    assert!(closed.yours.is_some_and(|result| !result.right));
}

#[sqlx::test]
async fn a_reload_reads_the_duel_as_it_is(pool: PgPool) {
    let settings = Settings {
        // Long, so the pause can be read without a race.
        duel_pause: Duration::from_secs(120),
        ..duel_settings()
    };
    let table = table(&pool, settings, 6).await;
    let [mut a, mut b] = table.players;
    let state = a.draft_state().await;
    b.draft_state().await;

    // During the bans and picks.
    drop(b);
    b = Dueler::again(table.addr, &table.entrants[1]).await;
    let snapshot = b.snapshot().await;
    assert_eq!(snapshot.you, table.sides[1]);
    assert!(snapshot.opponent_here);
    let DuelStage::Draft(again) = snapshot.stage else {
        panic!("expected the draft, got {:?}", snapshot.stage);
    };
    assert_eq!((again.step, again.topics), (0, state.topics.clone()));
    let mut players = [a, b];
    let questions = play_draft(&mut players, table.sides, state).await;
    [a, b] = players;

    // During a round: who answered, never how.
    a.send(answer(&questions[0], true)).await;
    assert_eq!(b.next().await, ServerMsg::DuelAnswered);
    drop(b);
    b = Dueler::again(table.addr, &table.entrants[1]).await;
    let snapshot = b.snapshot().await;
    assert_eq!(
        snapshot.score,
        DuelScore {
            yours: 0,
            theirs: 0
        }
    );
    let DuelStage::Round {
        question,
        answered,
        opponent_answered,
    } = snapshot.stage
    else {
        panic!("expected the round, got {:?}", snapshot.stage);
    };
    assert_eq!((answered, opponent_answered), (false, true));
    // The same question, with the options in the same order.
    assert_eq!(question.view, questions[1].view);
    assert_no_leak(&b.frames);
    b.send(answer(&question, false)).await;
    let closed = a.closed_round().await;
    b.closed_round().await;

    // During the pause.
    drop(a);
    a = Dueler::again(table.addr, &table.entrants[0]).await;
    let snapshot = a.snapshot().await;
    assert_eq!(snapshot.score, closed.score);
    let DuelStage::Pause {
        round,
        yours,
        theirs,
        ..
    } = snapshot.stage
    else {
        panic!("expected the pause, got {:?}", snapshot.stage);
    };
    assert_eq!((round, yours, theirs), (0, closed.yours, closed.theirs));

    a.send(ClientMsg::LeaveDuel).await;
    assert_eq!(over(&mut a).await.0, DuelEnding::LostByForfeit);
    assert_eq!(over(&mut b).await.0, DuelEnding::WonByForfeit);
    assert_no_leak(&a.frames);
    assert_no_leak(&b.frames);
}

#[sqlx::test]
async fn another_device_takes_the_duel_over(pool: PgPool) {
    let table = table(&pool, duel_settings(), 3).await;
    let [mut first, mut other] = table.players;
    first.question().await;
    other.question().await;

    let mut second = Dueler::again(table.addr, &table.entrants[0]).await;
    let snapshot = second.snapshot().await;
    let DuelStage::Round { question, .. } = snapshot.stage else {
        panic!("expected the round, got {:?}", snapshot.stage);
    };
    // The first connection ends as a replaced one, not as a slow one.
    let reason = loop {
        let frame = tokio::time::timeout(FRAME_WAIT, first.client.next())
            .await
            .expect("the server closes the replaced connection");
        match frame {
            Some(Ok(Message::Close(Some(close)))) => break close.reason.to_string(),
            Some(Ok(_)) => {}
            other => panic!("closed without a reason: {other:?}"),
        }
    };
    assert_eq!(reason, CLOSE_REASON_REPLACED);
    second.send(answer(&question, true)).await;
    assert_eq!(other.next().await, ServerMsg::DuelAnswered);
}

#[sqlx::test]
async fn a_player_gone_for_three_rounds_loses(pool: PgPool) {
    let settings = Settings {
        // Time to answer on a slow machine; only the absent player lets it
        // run out.
        duel_round: Duration::from_secs(5),
        ..duel_settings()
    };
    let table = table(&pool, settings, 3).await;
    let [mut a, mut b] = table.players;
    let mut question = a.question().await;
    b.question().await;
    drop(b);
    for round in 0..3 {
        a.send(answer(&question, true)).await;
        let closed = a.closed_round().await;
        assert_eq!((closed.round, closed.theirs), (round, None));
        if round < 2 {
            question = a.question().await;
        }
    }
    assert_eq!(over(&mut a).await.0, DuelEnding::WonByForfeit);
    assert!(a.frames.iter().any(|frame| frame.contains("duel_opponent")));
    assert_eq!(table.duels.players(), 0);
}

#[sqlx::test]
async fn a_winner_who_is_gone_cancels_the_duel(pool: PgPool) {
    let settings = Settings {
        // Time to answer and leave before the silent player's time ends.
        duel_round: Duration::from_secs(5),
        ..duel_settings()
    };
    let table = table(&pool, settings, 3).await;
    let [mut a, mut b] = table.players;
    let mut question = a.question().await;
    b.question().await;
    // `b` stays connected and never answers.
    for _ in 0..2 {
        a.send(answer(&question, true)).await;
        assert_eq!(b.next().await, ServerMsg::DuelAnswered);
        a.closed_round().await;
        b.closed_round().await;
        question = a.question().await;
        b.question().await;
    }
    // `a` answered every round, and leaves before the third one closes.
    a.send(answer(&question, true)).await;
    assert_eq!(b.next().await, ServerMsg::DuelAnswered);
    drop(a);
    b.closed_round().await;
    assert_eq!(over(&mut b).await.0, DuelEnding::Cancelled);
    assert_eq!(table.duels.players(), 0);
}

#[sqlx::test]
async fn a_duel_with_both_players_gone_is_forgotten(pool: PgPool) {
    let settings = Settings {
        duel_round: Duration::from_secs(2),
        ..duel_settings()
    };
    let table = table(&pool, settings, 3).await;
    assert_eq!(table.duels.players(), 2);
    drop(table.players);
    forgotten(&table.duels).await;
}

#[sqlx::test]
async fn the_server_chooses_for_a_player_who_lets_the_time_pass(pool: PgPool) {
    let settings = Settings {
        duel_step: Duration::from_secs(2),
        ..duel_settings()
    };
    let table = table(&pool, settings, 6).await;
    let [mut a, b] = table.players;
    drop(b);
    let mut steps = Vec::new();
    loop {
        match a.next().await {
            ServerMsg::DuelDraftState(state) => steps.push(state.step),
            ServerMsg::DuelRound(question) => {
                assert_eq!(question.round, 0);
                break;
            }
            msg => panic!("unexpected {msg:?}"),
        }
    }
    assert_eq!(steps, [0, 1, 2, 3, 4, 5]);
    a.send(ClientMsg::LeaveDuel).await;
    assert_eq!(over(&mut a).await.0, DuelEnding::LostByForfeit);
    assert_eq!(table.duels.players(), 0);
}

#[sqlx::test]
async fn leaving_during_the_bans_forfeits(pool: PgPool) {
    let mut table = table(&pool, duel_settings(), 6).await;
    let [a, b] = &mut table.players;
    a.draft_state().await;
    b.draft_state().await;
    a.send(ClientMsg::LeaveDuel).await;
    let nothing = DuelScore {
        yours: 0,
        theirs: 0,
    };
    assert_eq!(over(a).await, (DuelEnding::LostByForfeit, nothing, 0));
    assert_eq!(over(b).await, (DuelEnding::WonByForfeit, nothing, 0));
    assert_eq!(table.duels.players(), 0);
}

#[sqlx::test]
async fn nothing_else_starts_beside_a_duel(pool: PgPool) {
    let mut table = table(&pool, duel_settings(), 3).await;
    let accounts = [table.entrants[0].id, table.entrants[1].id];
    assert!(table.duels.in_duel(accounts[0]));
    assert_eq!(
        table.duels.start(accounts, false).await,
        Err(StartError::InDuel)
    );
    let a = &mut table.players[0];
    a.question().await;
    let in_duel = ServerMsg::DuelRefused {
        reason: DuelRefusal::InDuel,
    };
    let master = m("round-trip-time");
    let boss = BossId::new("lag-wraith").unwrap();
    for msg in [
        ClientMsg::StartChapter {
            master: master.clone(),
            chapter: 1,
        },
        ClientMsg::StartReview { master },
        ClientMsg::StartBoss { boss },
        ClientMsg::AcceptDuel { duel: DuelId(1) },
        ClientMsg::JoinDuelQueue,
    ] {
        a.send(msg).await;
        assert_eq!(a.next().await, in_duel);
    }
}

#[sqlx::test]
async fn an_accept_says_why_it_cannot_be(pool: PgPool) {
    let catalog = duel_catalog(&pool).await;
    let ana = entrant(&pool, "Ana", Lang::Pt, 3).await;
    let (addr, _duels) = duel_server(duel_settings(), &pool, catalog).await;
    let refused = |reason| ServerMsg::DuelRefused { reason };
    let accept = ClientMsg::AcceptDuel { duel: DuelId(1) };

    let guest = join(addr, None, Lang::En).await;
    let mut guest = Dueler {
        client: guest.client,
        frames: Vec::new(),
    };
    guest.send(accept.clone()).await;
    assert_eq!(guest.next().await, refused(DuelRefusal::SignInToPlay));

    let mut ana = Dueler::join(addr, &ana).await;
    ana.send(accept.clone()).await;
    assert_eq!(ana.next().await, refused(DuelRefusal::NotAvailable));
    ana.send(ClientMsg::LeaveDuel).await;
    assert_eq!(ana.next().await, refused(DuelRefusal::NotAvailable));
    ana.send(ClientMsg::StartChapter {
        master: m("round-trip-time"),
        chapter: 1,
    })
    .await;
    ana.send(accept).await;
    assert_eq!(ana.next().await, refused(DuelRefusal::Busy));
}

#[sqlx::test]
async fn a_duel_needs_two_players_and_topics_in_common(pool: PgPool) {
    let catalog = duel_catalog(&pool).await;
    let ana = entrant(&pool, "Ana", Lang::Pt, 2).await;
    let bruno = entrant(&pool, "Bruno", Lang::En, 6).await;
    let (_addr, duels) = duel_server(duel_settings(), &pool, catalog).await;
    assert_eq!(
        duels.start([ana.id, bruno.id], true).await,
        Err(StartError::TooFewTopics)
    );
    assert_eq!(
        duels.start([ana.id, ana.id], true).await,
        Err(StartError::NotAvailable)
    );
    assert_eq!(
        duels.start([ana.id, -1], true).await,
        Err(StartError::NotAvailable)
    );
    assert_eq!(duels.players(), 0);

    let (_app, without) = app_and_duels(settings(), None, None);
    assert_eq!(
        without.start([ana.id, bruno.id], true).await,
        Err(StartError::NoContent)
    );
}

#[sqlx::test]
async fn a_shutdown_cancels_the_duels(pool: PgPool) {
    let mut table = table(&pool, duel_settings(), 3).await;
    let [a, b] = &mut table.players;
    a.question().await;
    b.question().await;
    table.duels.shut_down().await;
    assert_eq!(table.duels.players(), 0);
    let [a, b] = &mut table.players;
    assert_eq!(over(a).await.0, DuelEnding::Cancelled);
    assert_eq!(over(b).await.0, DuelEnding::Cancelled);
    let accounts = [table.entrants[0].id, table.entrants[1].id];
    assert_eq!(
        table.duels.start(accounts, true).await,
        Err(StartError::ShuttingDown)
    );
}

// The queue (M6 Task 7).

const WAITING: ServerMsg = ServerMsg::DuelQueue { waiting: true };
const OUT: ServerMsg = ServerMsg::DuelQueue { waiting: false };

/// A server and the named accounts, connected, each with the given number
/// of finished masters.
async fn lobby<const N: usize>(
    pool: &PgPool,
    settings: Settings,
    who: [(&str, usize); N],
) -> (SocketAddr, DuelHandle, [Entrant; N], [Dueler; N]) {
    let catalog = duel_catalog(pool).await;
    let mut entrants = Vec::new();
    for (name, masters) in who {
        entrants.push(entrant(pool, name, Lang::En, masters).await);
    }
    let (addr, duels) = duel_server(settings, pool, catalog).await;
    let mut players = Vec::new();
    for entrant in &entrants {
        players.push(Dueler::join(addr, entrant).await);
    }
    let (Ok(entrants), Ok(players)) = (entrants.try_into(), players.try_into()) else {
        panic!("one entrant and one connection for each name");
    };
    (addr, duels, entrants, players)
}

/// Waits until this many accounts have a place in the queue.
async fn queued(duels: &DuelHandle, expected: usize) {
    tokio::time::timeout(FRAME_WAIT, async {
        while duels.queued() != expected {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the queue reaches the expected size");
}

/// The account finished the master a boss asks for, and its review is due.
async fn finished_with_a_review_due(pool: &PgPool, account: i64) {
    let done = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    let master = m("round-trip-time");
    progress::save_chapters(pool, account, &master, done, None)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO reviews (account_id, master_id, step, due_at)
         VALUES ($1, $2, 0, now() - interval '1 day')",
    )
    .bind(account)
    .bind(master.as_str())
    .execute(pool)
    .await
    .unwrap();
}

async fn hide(pool: &PgPool, sql: &'static str, by: i64, of: i64) {
    sqlx::query(sql)
        .bind(by)
        .bind(of)
        .execute(pool)
        .await
        .unwrap();
}

const BLOCK: &str = "INSERT INTO blocks (blocker_id, blocked_id) VALUES ($1, $2)";
const MUTE: &str = "INSERT INTO mutes (muter_id, muted_id) VALUES ($1, $2)";

#[sqlx::test]
async fn the_queue_names_nobody_until_the_duel_starts(pool: PgPool) {
    let who = [("Ana", 3), ("Bruno", 3)];
    let (_addr, duels, _, [mut a, mut b]) = lobby(&pool, duel_settings(), who).await;
    a.queue().await;
    a.queue().await;
    assert_eq!(duels.queued(), 1, "joining twice is one place");
    b.queue().await;
    let duel = a.found().await;
    assert_eq!(b.found().await, duel);

    // The frame itself: the type, the duel and the seconds, nothing else.
    for player in [&a, &b] {
        let frame = player.frames.last().unwrap();
        let envelope: serde_json::Value = serde_json::from_str(frame).unwrap();
        let fields = envelope["msg"].as_object().unwrap();
        assert_eq!(fields.len(), 3, "{frame}");
        assert_eq!(fields["seconds"], 15);
        assert!(fields.contains_key("duel"), "{frame}");
        assert!(
            !frame.contains("Ana") && !frame.contains("Bruno"),
            "{frame}"
        );
    }

    a.send(ClientMsg::AcceptDuel { duel }).await;
    b.send(ClientMsg::AcceptDuel { duel }).await;
    for (player, opponent) in [(&mut a, "Bruno"), (&mut b, "Ana")] {
        match player.next().await {
            ServerMsg::DuelStarted {
                duel: started,
                opponent: card,
                rated,
                ..
            } => assert_eq!((started, card.name.as_str(), rated), (duel, opponent, true)),
            msg => panic!("expected DuelStarted, got {msg:?}"),
        }
    }
    assert_eq!((duels.players(), duels.queued()), (2, 0));
}

#[sqlx::test]
async fn six_accounts_are_paired_by_topics_mutes_and_blocks(pool: PgPool) {
    // Nobody has finished a duel, so every rating is the first one.
    let who = [
        ("Ana", 6),
        ("Bruno", 6),
        ("Carla", 2),
        ("Daniela", 6),
        ("Eduardo", 6),
        ("Fabiana", 3),
    ];
    let (addr, duels, entrants, mut players) = lobby(&pool, duel_settings(), who).await;
    let [ana, bruno, _, daniela, ..] = entrants.each_ref().map(|entrant| entrant.id);
    hide(&pool, BLOCK, ana, bruno).await;
    hide(&pool, MUTE, daniela, ana).await;
    // A connection reads the stored lists when it opens.
    for i in [0, 1, 3] {
        players[i] = Dueler::join(addr, &entrants[i]).await;
    }
    let [a, b, c, d, e, f] = &mut players;
    // Blocked by Ana, and too few topics: nobody is paired yet.
    a.queue().await;
    b.queue().await;
    c.queue().await;
    // Daniela mutes Ana, so she meets Bruno.
    d.queue().await;
    let first = d.found().await;
    assert_eq!(b.found().await, first);
    // Eduardo passes over Carla and meets Ana at the front.
    e.queue().await;
    let second = e.found().await;
    assert_eq!(a.found().await, second);
    assert_ne!(first, second);
    f.queue().await;
    assert_eq!(duels.queued(), 6);
}

#[sqlx::test]
async fn a_block_given_after_the_offer_stops_the_duel(pool: PgPool) {
    let who = [("Ana", 3), ("Bruno", 3)];
    let (_addr, duels, entrants, [mut a, mut b]) = lobby(&pool, duel_settings(), who).await;
    a.queue().await;
    b.queue().await;
    let duel = a.found().await;
    b.found().await;
    hide(&pool, BLOCK, entrants[1].id, entrants[0].id).await;
    a.send(ClientMsg::AcceptDuel { duel }).await;
    b.send(ClientMsg::AcceptDuel { duel }).await;
    // Both only read that they wait again.
    assert_eq!(a.next().await, WAITING);
    assert_eq!(b.next().await, WAITING);
    assert_eq!((duels.players(), duels.queued()), (0, 2));
}

#[sqlx::test]
async fn declining_leaves_and_the_two_are_not_offered_again_at_once(pool: PgPool) {
    let who = [("Ana", 3), ("Bruno", 3), ("Carla", 3)];
    let (_addr, duels, _, [mut a, mut b, mut c]) = lobby(&pool, duel_settings(), who).await;
    a.queue().await;
    b.queue().await;
    let duel = a.found().await;
    b.found().await;
    a.send(ClientMsg::AcceptDuel { duel }).await;
    // A second join changes nothing, and its answer shows that the accept
    // was read before Bruno declines.
    a.queue().await;
    b.send(ClientMsg::DeclineDuel { duel }).await;
    assert_eq!(b.next().await, OUT);
    assert_eq!(a.next().await, WAITING);
    assert_eq!(duels.queued(), 1);

    // Back at once, Bruno is not offered to Ana: she meets the next one.
    b.queue().await;
    c.queue().await;
    let next = c.found().await;
    assert_eq!(a.found().await, next);
    // An old offer can no longer be answered.
    b.send(ClientMsg::AcceptDuel { duel }).await;
    let refused = ServerMsg::DuelRefused {
        reason: DuelRefusal::NotAvailable,
    };
    assert_eq!(b.next().await, refused);
}

#[sqlx::test]
async fn who_does_not_accept_in_time_leaves(pool: PgPool) {
    let settings = Settings {
        // Time for one player to accept on a slow machine.
        duel_accept: Duration::from_secs(5),
        duel_rematch: Duration::from_secs(1),
        ..duel_settings()
    };
    let who = [("Ana", 3), ("Bruno", 3)];
    let (_addr, duels, _, [mut a, mut b]) = lobby(&pool, settings, who).await;
    a.queue().await;
    b.queue().await;
    let duel = a.found().await;
    b.found().await;
    a.send(ClientMsg::AcceptDuel { duel }).await;
    assert_eq!(a.next().await, WAITING);
    assert_eq!(b.next().await, OUT);
    assert_eq!(duels.queued(), 1);
    b.send(ClientMsg::AcceptDuel { duel }).await;
    let refused = ServerMsg::DuelRefused {
        reason: DuelRefusal::NotAvailable,
    };
    assert_eq!(b.next().await, refused);

    // After the pause the same two are offered to each other again.
    b.queue().await;
    let again = a.found().await;
    assert_eq!(b.found().await, again);
    assert_ne!(again, duel);
}

#[sqlx::test]
async fn leaving_a_lesson_and_a_lost_connection_give_up_the_place(pool: PgPool) {
    // Two topics only, so nobody is paired.
    let who = [("Ana", 2), ("Bruno", 2)];
    let (addr, duels, entrants, [mut a, b]) = lobby(&pool, duel_settings(), who).await;

    a.queue().await;
    a.send(ClientMsg::LeaveDuelQueue).await;
    assert_eq!(a.next().await, OUT);
    assert_eq!(duels.queued(), 0);

    a.queue().await;
    a.send(ClientMsg::StartChapter {
        master: m("round-trip-time"),
        chapter: 1,
    })
    .await;
    assert_eq!(a.next().await, OUT);
    assert_eq!(duels.queued(), 0);
    a.send(ClientMsg::JoinDuelQueue).await;
    let busy = ServerMsg::DuelRefused {
        reason: DuelRefusal::Busy,
    };
    assert_eq!(a.next().await, busy);

    let mut b = b;
    b.queue().await;
    drop(b);
    queued(&duels, 0).await;

    // A newer connection ends the older one, and its place with it.
    let mut b = Dueler::join(addr, &entrants[1]).await;
    b.queue().await;
    let _newer = Dueler::join(addr, &entrants[1]).await;
    queued(&duels, 0).await;
}

#[sqlx::test]
async fn a_lost_connection_during_an_offer_keeps_the_other_waiting(pool: PgPool) {
    let who = [("Ana", 3), ("Bruno", 3)];
    let (_addr, duels, _, [mut a, mut b]) = lobby(&pool, duel_settings(), who).await;
    a.queue().await;
    b.queue().await;
    a.found().await;
    b.found().await;
    drop(b);
    assert_eq!(a.next().await, WAITING);
    assert_eq!(duels.queued(), 1);
}

#[sqlx::test]
async fn a_guest_cannot_join_the_queue(pool: PgPool) {
    let catalog = duel_catalog(&pool).await;
    let (addr, duels) = duel_server(duel_settings(), &pool, catalog).await;
    let guest = join(addr, None, Lang::En).await;
    let mut guest = Dueler {
        client: guest.client,
        frames: Vec::new(),
    };
    guest.send(ClientMsg::JoinDuelQueue).await;
    let refused = ServerMsg::DuelRefused {
        reason: DuelRefusal::SignInToPlay,
    };
    assert_eq!(guest.next().await, refused);
    assert_eq!(duels.queued(), 0);
}

/// What a player does while the duel both accepted is still being read.
enum Quit {
    Leave,
    Decline,
    Drop,
}

/// A pool of one connection for the server. While the test holds it, the
/// server waits, longer than the test reads for and with no time limit of
/// PostgreSQL running.
fn one_connection(pool: &PgPool) -> PgPool {
    PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(FRAME_WAIT * 6)
        .connect_lazy_with(pool.connect_options().as_ref().clone())
}

/// A frame read and answered without the database, so what was sent before
/// it has been handled.
async fn answered(player: &mut Dueler) {
    let duel = DuelId(999);
    player.send(ClientMsg::AcceptDuel { duel }).await;
    let refused = ServerMsg::DuelRefused {
        reason: DuelRefusal::NotAvailable,
    };
    assert_eq!(player.next().await, refused);
}

/// The player at `quitter` quits while the start waits for the database.
/// Either one may: the start does not hold up the connection that caused it.
async fn quitting_while_the_duel_starts(pool: PgPool, quitter: usize, quit: Quit) {
    let catalog = duel_catalog(&pool).await;
    let ana = entrant(&pool, "Ana", Lang::En, 3).await;
    let bruno = entrant(&pool, "Bruno", Lang::En, 3).await;
    let small = one_connection(&pool);
    let (addr, duels) = duel_server_on(duel_settings(), small.clone(), catalog).await;
    let mut players = [
        Dueler::join(addr, &ana).await,
        Dueler::join(addr, &bruno).await,
    ];
    for player in &mut players {
        player.queue().await;
    }
    let duel = players[0].found().await;
    players[1].found().await;
    let held = small.acquire().await.unwrap();
    for player in &mut players {
        player.send(ClientMsg::AcceptDuel { duel }).await;
        answered(player).await;
    }

    let [a, b] = players;
    let (mut leaving, mut staying) = if quitter == 0 { (a, b) } else { (b, a) };
    match quit {
        Quit::Leave => {
            leaving.send(ClientMsg::LeaveDuelQueue).await;
            assert_eq!(leaving.next().await, OUT);
        }
        Quit::Decline => {
            leaving.send(ClientMsg::DeclineDuel { duel }).await;
            assert_eq!(leaving.next().await, OUT);
        }
        Quit::Drop => drop(leaving),
    }
    // The start is still waiting: the other one is told at once.
    assert_eq!(staying.next().await, WAITING);
    queued(&duels, 1).await;
    assert_eq!(duels.players(), 0);
    drop(held);
    // The start goes on now that it has a connection. Nothing tells when it
    // gives up, so watch for a while that no duel shows up. Closing the pool
    // right away would stop the start by itself and hide such a duel.
    for _ in 0..40 {
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        assert_eq!(duels.players(), 0, "no duel after that");
    }
    small.close().await;
}

#[sqlx::test]
async fn leaving_while_the_duel_starts_cancels_it(pool: PgPool) {
    quitting_while_the_duel_starts(pool, 0, Quit::Leave).await;
}

#[sqlx::test]
async fn the_last_to_accept_may_still_decline(pool: PgPool) {
    quitting_while_the_duel_starts(pool, 1, Quit::Decline).await;
}

#[sqlx::test]
async fn a_lost_connection_while_the_duel_starts_cancels_it(pool: PgPool) {
    quitting_while_the_duel_starts(pool, 0, Quit::Drop).await;
}

/// The place goes with the connection, not after the last messages of the
/// player who left were stored.
#[sqlx::test]
async fn a_lost_connection_with_a_line_on_its_way_leaves_at_once(pool: PgPool) {
    let catalog = duel_catalog(&pool).await;
    let ana = entrant(&pool, "Ana", Lang::En, 3).await;
    let small = one_connection(&pool);
    let settings = Settings {
        last_lines: FRAME_WAIT * 4,
        ..duel_settings()
    };
    let (addr, duels) = duel_server_on(settings, small.clone(), catalog).await;
    let mut a = Dueler::join(addr, &ana).await;
    a.queue().await;

    let held = small.acquire().await.unwrap();
    let text = "see you".to_string();
    a.send(ClientMsg::Say { text }).await;
    answered(&mut a).await;
    drop(a);
    queued(&duels, 0).await;
    assert_eq!(stored(&pool).await, 0, "the line is still on its way");

    drop(held);
    let heard = async {
        while stored(&pool).await == 0 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(FRAME_WAIT, heard)
        .await
        .expect("the line was waiting, and is stored");
    small.close().await;
}

/// A review and a boss fight give up the place, like a lesson.
#[sqlx::test]
async fn a_review_and_a_boss_fight_give_up_the_place(pool: PgPool) {
    let who = [("Ana", 2)];
    let (_addr, duels, entrants, [mut a]) = lobby(&pool, duel_settings(), who).await;
    let master = m("round-trip-time");
    finished_with_a_review_due(&pool, entrants[0].id).await;

    let review = ClientMsg::StartReview { master };
    let boss = ClientMsg::StartBoss {
        boss: BossId::new("lag-wraith").unwrap(),
    };
    for (start, stop) in [
        (review, ClientMsg::LeaveStudy),
        (boss, ClientMsg::LeaveBoss),
    ] {
        a.queue().await;
        a.send(start).await;
        assert_eq!(a.next().await, OUT);
        assert_eq!(duels.queued(), 0);
        a.send(stop).await;
    }
}

/// ADR 027: a mute given while waiting counts for the next pairing.
#[sqlx::test]
async fn a_mute_given_while_waiting_keeps_the_two_apart(pool: PgPool) {
    let catalog = duel_catalog(&pool).await;
    let mut entrants = Vec::new();
    for name in ["Ana", "Bruno", "Carla"] {
        entrants.push(entrant(&pool, name, Lang::En, 3).await);
    }
    let (addr, duels) = duel_server(duel_settings(), &pool, catalog).await;
    let (_, _, mut a) = seat(addr, &entrants[0]).await;
    let (b_id, _, mut b) = seat(addr, &entrants[1]).await;
    let (_, _, mut c) = seat(addr, &entrants[2]).await;

    a.queue().await;
    a.send(ClientMsg::Mute { id: b_id }).await;
    // The new list reaches the place in the same turn that sends it here.
    while next_hidden(&mut a.client).await != vec![b_id] {}
    // Bruno's own list says nothing of Ana: a mute goes one way.
    b.queue().await;
    c.queue().await;
    let duel = c.found().await;
    assert_eq!(a.found().await, duel);
    // Nothing was offered to Bruno before this answer.
    b.send(ClientMsg::LeaveDuelQueue).await;
    assert_eq!(b.next().await, OUT);
    assert_eq!(duels.queued(), 2);
}

/// A duel started some other way takes the places at once, before any
/// connection or clock has had a turn.
#[sqlx::test]
async fn a_duel_that_starts_takes_the_waiting_place_at_once(pool: PgPool) {
    let who = [("Ana", 3), ("Bruno", 3)];
    let (_addr, duels, entrants, [mut a, _b]) = lobby(&pool, duel_settings(), who).await;
    a.queue().await;
    duels
        .start([entrants[0].id, entrants[1].id], false)
        .await
        .expect("a duel");
    // The test's runtime has one thread: nothing else ran since.
    assert_eq!(duels.queued(), 0);
    a.started().await;
}

/// M6 plan: each plays in their own language, the account's, wherever their
/// character stands.
#[sqlx::test]
async fn a_visitor_of_another_plaza_duels_in_their_own_language(pool: PgPool) {
    let catalog = duel_catalog(&pool).await;
    let ana = entrant(&pool, "Ana", Lang::Pt, 3).await;
    let bruno = entrant(&pool, "Bruno", Lang::En, 3).await;
    let handle = befriend(&pool, ana.id, bruno.id).await;
    let (addr, _duels) = duel_server(duel_settings(), &pool, catalog).await;
    let (_, a_room, mut a) = seat(addr, &ana).await;
    let mut b = join(addr, Some(&bruno.cookie), Lang::En).await;
    assert_ne!(a_room, b.room);

    a.send(ClientMsg::InviteFriend {
        handle,
        kind: InviteKind::Come,
    })
    .await;
    let invite = loop {
        if let ServerMsg::Invited { invite, .. } = next_msg(&mut b.client).await {
            break invite;
        }
    };
    send(&mut b, ClientMsg::AcceptInvite { invite }).await;
    assert_eq!(welcomed(&mut b).await, a_room);
    let mut b = Dueler {
        client: b.client,
        frames: Vec::new(),
    };

    a.queue().await;
    b.queue().await;
    let duel = a.found().await;
    b.found().await;
    a.send(ClientMsg::AcceptDuel { duel }).await;
    b.send(ClientMsg::AcceptDuel { duel }).await;
    for (player, words) in [(&mut a, "Pergunta QMARKER"), (&mut b, "Question QMARKER")] {
        player.started().await;
        player.question().await;
        let frame = player.frames.last().unwrap();
        assert!(frame.contains(words), "{frame}");
    }
}

// The duel invite (M6 Task 8).

/// The door of the built-in plaza's study room.
const STUDY_DOOR: TilePos = TilePos { x: 10, y: 12 };
/// An invite id the server never gave.
const NO_INVITE: InviteId = InviteId(u32::MAX);

/// A server with no clock short enough to end a connection or an offer when a
/// test moves the clock forward.
async fn invite_server(pool: &PgPool) -> (SocketAddr, DuelHandle) {
    let catalog = duel_catalog(pool).await;
    let settings = Settings {
        idle_timeout: Duration::from_secs(3_600),
        duel_accept: Duration::from_secs(3_600),
        ..duel_settings()
    };
    duel_server(settings, pool, catalog).await
}

/// Connects an entrant, keeping what the join told about where it is.
async fn seat(addr: SocketAddr, entrant: &Entrant) -> (PlayerId, RoomName, Dueler) {
    let player = join(addr, Some(&entrant.cookie), entrant.lang).await;
    let dueler = Dueler {
        client: player.client,
        frames: Vec::new(),
    };
    (player.id, player.room, dueler)
}

/// Two players of the same plaza who finished `masters` topics, connected.
async fn pair(
    pool: &PgPool,
    addr: SocketAddr,
    masters: [usize; 2],
) -> ([Entrant; 2], [PlayerId; 2], [Dueler; 2]) {
    let entrants = [
        entrant(pool, "Ana", Lang::En, masters[0]).await,
        entrant(pool, "Bruno", Lang::En, masters[1]).await,
    ];
    let (a_id, a_room, a) = seat(addr, &entrants[0]).await;
    let (b_id, b_room, b) = seat(addr, &entrants[1]).await;
    assert_eq!(a_room, b_room);
    (entrants, [a_id, b_id], [a, b])
}

/// Makes two accounts friends, and returns the friendship's handle.
async fn befriend(pool: &PgPool, a: i64, b: i64) -> String {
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

/// The next message about invites, or the start of a duel.
async fn news(player: &mut Dueler) -> ServerMsg {
    loop {
        let msg = next_msg(&mut player.client).await;
        // Book ch. 6 (`matches!`): a `match` that only answers yes or no.
        if matches!(
            msg,
            ServerMsg::Invited { .. }
                | ServerMsg::InviteSent { .. }
                | ServerMsg::InviteRefused { .. }
                | ServerMsg::Challenged { .. }
                | ServerMsg::ChallengeSent { .. }
                | ServerMsg::DuelStarted { .. }
        ) {
            return msg;
        }
    }
}

fn refusal(invite: Option<InviteId>, reason: InviteRefusal) -> ServerMsg {
    ServerMsg::InviteRefused { invite, reason }
}

/// Waits until the server has handled everything `player` sent: the answer
/// to an accept of no invite comes after it.
async fn handled(player: &mut Dueler) {
    player
        .send(ClientMsg::AcceptInvite { invite: NO_INVITE })
        .await;
    let last = refusal(Some(NO_INVITE), InviteRefusal::Expired);
    while news(player).await != last {}
}

/// No news of an invite or a duel reached `player` since the last one read.
async fn nothing_came(player: &mut Dueler) {
    player
        .send(ClientMsg::AcceptInvite { invite: NO_INVITE })
        .await;
    let answer = refusal(Some(NO_INVITE), InviteRefusal::Expired);
    assert_eq!(news(player).await, answer);
}

/// `from` invites the player `to_id` of its room; returns the id `to` got.
async fn challenge(from: &mut Dueler, to_id: PlayerId, to: &mut Dueler) -> InviteId {
    from.send(ClientMsg::InvitePlayer { id: to_id }).await;
    assert_eq!(news(from).await, ServerMsg::ChallengeSent { id: to_id });
    match news(to).await {
        ServerMsg::Challenged {
            invite,
            seconds: 120,
            ..
        } => invite,
        msg => panic!("expected Challenged, got {msg:?}"),
    }
}

/// The next `InviteRefused`, as the frame on the wire.
async fn refusal_frame(player: &mut Dueler) -> String {
    loop {
        let frame = tokio::time::timeout(FRAME_WAIT, player.client.next())
            .await
            .expect("a frame within FRAME_WAIT");
        let Some(Ok(Message::Text(text))) = frame else {
            panic!("expected a text frame, got {frame:?}");
        };
        if matches!(decode(&text), Ok(ServerMsg::InviteRefused { .. })) {
            return text.to_string();
        }
    }
}

/// Sends an activity's start and waits until it is going on.
async fn begin(player: &mut Dueler, msg: ClientMsg) {
    player.send(msg).await;
    loop {
        match next_msg(&mut player.client).await {
            ServerMsg::ChapterStarted { .. }
            | ServerMsg::ReviewStarted { .. }
            | ServerMsg::BossStarted { .. } => return,
            msg @ (ServerMsg::StudyRefused { .. } | ServerMsg::BossRefused { .. }) => {
                panic!("{msg:?}")
            }
            _ => {}
        }
    }
}

async fn forward(secs: u64) {
    let _clock = pause_clock();
    let _hold = hold_the_clock();
    tokio::time::advance(Duration::from_secs(secs)).await;
}

/// The "Done when" of the task: two plazas, two languages, one duel.
#[sqlx::test]
async fn a_friend_invite_starts_a_duel_between_two_plazas(pool: PgPool) {
    let (addr, duels) = invite_server(&pool).await;
    let ana = entrant(&pool, "Ana", Lang::Pt, 3).await;
    let bruno = entrant(&pool, "Bruno", Lang::En, 3).await;
    let handle = befriend(&pool, ana.id, bruno.id).await;
    let (_, a_room, mut a) = seat(addr, &ana).await;
    let (_, b_room, mut b) = seat(addr, &bruno).await;
    assert_ne!(a_room, b_room);

    let kind = InviteKind::Duel;
    a.send(ClientMsg::InviteFriend {
        handle: handle.clone(),
        kind,
    })
    .await;
    let sent = ServerMsg::InviteSent {
        handle: handle.clone(),
        kind,
    };
    assert_eq!(news(&mut a).await, sent);
    let invite = match news(&mut b).await {
        ServerMsg::Invited {
            invite,
            handle: from,
            kind: InviteKind::Duel,
            seconds: 120,
        } => {
            assert_eq!(from, handle);
            invite
        }
        msg => panic!("expected a duel invite, got {msg:?}"),
    };
    b.send(ClientMsg::AcceptInvite { invite }).await;
    assert_ne!(a.started().await, b.started().await);
    assert!(duels.in_duel(ana.id) && duels.in_duel(bruno.id));
}

#[sqlx::test]
async fn a_stranger_of_the_room_is_invited_and_may_walk_away(pool: PgPool) {
    let (addr, duels) = invite_server(&pool).await;
    let ana = entrant(&pool, "Ana", Lang::En, 3).await;
    let bruno = entrant(&pool, "Bruno", Lang::En, 3).await;
    let (_, _, mut a) = seat(addr, &ana).await;
    let mut b = join(addr, Some(&bruno.cookie), Lang::En).await;

    a.send(ClientMsg::InvitePlayer { id: b.id }).await;
    assert_eq!(news(&mut a).await, ServerMsg::ChallengeSent { id: b.id });
    let invite = loop {
        if let ServerMsg::Challenged { invite, from, .. } = next_msg(&mut b.client).await {
            assert_eq!(from.name, "Ana");
            break invite;
        }
    };
    // Leaving the room does not cancel it.
    walk_to(&mut b, STUDY_DOOR).await;
    send(&mut b, ClientMsg::UseDoor).await;
    welcomed(&mut b).await;
    send(&mut b, ClientMsg::AcceptInvite { invite }).await;
    a.started().await;
    assert!(duels.in_duel(bruno.id));
}

#[sqlx::test]
async fn guests_neither_invite_nor_are_invited(pool: PgPool) {
    let (addr, _duels) = invite_server(&pool).await;
    let ana = entrant(&pool, "Ana", Lang::En, 3).await;
    let (a_id, _, mut a) = seat(addr, &ana).await;
    let guest = join(addr, None, Lang::En).await;
    let guest_id = guest.id;
    let mut guest = Dueler {
        client: guest.client,
        frames: Vec::new(),
    };

    let as_guest = refusal(None, InviteRefusal::Guest);
    guest.send(ClientMsg::InvitePlayer { id: a_id }).await;
    assert_eq!(news(&mut guest).await, as_guest);
    guest
        .send(ClientMsg::InviteFriend {
            handle: "none".to_string(),
            kind: InviteKind::Duel,
        })
        .await;
    assert_eq!(news(&mut guest).await, as_guest);

    // A guest, oneself and nobody.
    for id in [guest_id, a_id, PlayerId(u32::MAX)] {
        a.send(ClientMsg::InvitePlayer { id }).await;
        let not_available = refusal(None, InviteRefusal::NotAvailable);
        assert_eq!(news(&mut a).await, not_available);
    }
}

/// ADR 027 and R4: a block, a mute, a duel going on and a dismissal are
/// refused with the very same frame.
#[sqlx::test]
async fn every_reason_reads_the_same(pool: PgPool) {
    let (addr, duels) = invite_server(&pool).await;
    let (entrants, ids, [mut a, mut b]) = pair(&pool, addr, [3, 3]).await;
    let [ana, bruno] = [entrants[0].id, entrants[1].id];
    let not_available = encode(&refusal(None, InviteRefusal::NotAvailable));
    let invite_bruno = ClientMsg::InvitePlayer { id: ids[1] };

    for (hidden, by, of) in [
        (BLOCK, ana, bruno),
        (BLOCK, bruno, ana),
        (MUTE, ana, bruno),
        (MUTE, bruno, ana),
    ] {
        hide(&pool, hidden, by, of).await;
        a.send(invite_bruno.clone()).await;
        assert_eq!(refusal_frame(&mut a).await, not_available);
        for table in ["DELETE FROM blocks", "DELETE FROM mutes"] {
            sqlx::query(table).execute(&pool).await.unwrap();
        }
    }
    nothing_came(&mut b).await;

    // In a duel already.
    let caio = entrant(&pool, "Caio", Lang::En, 3).await;
    duels.start([bruno, caio.id], false).await.expect("a duel");
    b.started().await;
    a.send(invite_bruno.clone()).await;
    assert_eq!(refusal_frame(&mut a).await, not_available);
    b.send(ClientMsg::LeaveDuel).await;
    forgotten(&duels).await;

    // Too soon after a dismissal.
    let invite = challenge(&mut a, ids[1], &mut b).await;
    b.send(ClientMsg::DismissInvite { invite }).await;
    handled(&mut b).await;
    nothing_came(&mut a).await;
    a.send(invite_bruno).await;
    assert_eq!(refusal_frame(&mut a).await, not_available);
}

#[sqlx::test]
async fn a_dismissal_says_nothing_and_holds_for_ten_minutes(pool: PgPool) {
    let (addr, _duels) = invite_server(&pool).await;
    let (_, ids, [mut a, mut b]) = pair(&pool, addr, [3, 3]).await;
    let invite = challenge(&mut a, ids[1], &mut b).await;
    b.send(ClientMsg::DismissInvite { invite }).await;
    handled(&mut b).await;
    // Neither now nor when it would have run out.
    nothing_came(&mut a).await;
    forward(121).await;
    nothing_came(&mut a).await;

    a.send(ClientMsg::InvitePlayer { id: ids[1] }).await;
    let not_available = refusal(None, InviteRefusal::NotAvailable);
    assert_eq!(news(&mut a).await, not_available);
    // The other way round is not held, and neither is the one after.
    challenge(&mut b, ids[0], &mut a).await;
    forward(600).await;
    challenge(&mut a, ids[1], &mut b).await;
}

#[sqlx::test]
async fn an_expired_invite_starts_nothing(pool: PgPool) {
    let (addr, duels) = invite_server(&pool).await;
    let (_, ids, [mut a, mut b]) = pair(&pool, addr, [3, 3]).await;
    let invite = challenge(&mut a, ids[1], &mut b).await;
    forward(121).await;
    b.send(ClientMsg::AcceptInvite { invite }).await;
    let expired = refusal(Some(invite), InviteRefusal::Expired);
    assert_eq!(news(&mut b).await, expired);
    assert_eq!(duels.players(), 0);
}

#[sqlx::test]
async fn blocks_and_mutes_are_looked_at_again_on_accept(pool: PgPool) {
    let (addr, duels) = invite_server(&pool).await;
    let (entrants, ids, [mut a, mut b]) = pair(&pool, addr, [3, 3]).await;
    let [ana, bruno] = [entrants[0].id, entrants[1].id];
    let invite = challenge(&mut a, ids[1], &mut b).await;
    hide(&pool, MUTE, ana, bruno).await;
    b.send(ClientMsg::AcceptInvite { invite }).await;
    let not_available = refusal(Some(invite), InviteRefusal::NotAvailable);
    assert_eq!(news(&mut b).await, not_available);
    assert_eq!(duels.players(), 0);

    // The refusal left the invite open.
    sqlx::query("DELETE FROM mutes")
        .execute(&pool)
        .await
        .unwrap();
    b.send(ClientMsg::AcceptInvite { invite }).await;
    a.started().await;
    b.started().await;
}

#[sqlx::test]
async fn too_few_topics_is_said_only_when_nothing_else_applies(pool: PgPool) {
    let (addr, _duels) = invite_server(&pool).await;
    let (entrants, ids, [mut a, _b]) = pair(&pool, addr, [2, 6]).await;
    a.send(ClientMsg::InvitePlayer { id: ids[1] }).await;
    let too_few = refusal(None, InviteRefusal::TooFewTopics);
    assert_eq!(news(&mut a).await, too_few);

    hide(&pool, BLOCK, entrants[1].id, entrants[0].id).await;
    a.send(ClientMsg::InvitePlayer { id: ids[1] }).await;
    let not_available = refusal(None, InviteRefusal::NotAvailable);
    assert_eq!(news(&mut a).await, not_available);
}

#[sqlx::test]
async fn an_invitee_who_is_studying_keeps_the_invite(pool: PgPool) {
    let (addr, duels) = invite_server(&pool).await;
    let (entrants, ids, [mut a, mut b]) = pair(&pool, addr, [3, 3]).await;
    // Bruno finished a master with a boss, and its review is due.
    finished_with_a_review_due(&pool, entrants[1].id).await;
    let master = m("round-trip-time");
    let invite = challenge(&mut a, ids[1], &mut b).await;

    let lesson = ClientMsg::StartChapter {
        master: master.clone(),
        chapter: 1,
    };
    let review = ClientMsg::StartReview { master };
    let boss = ClientMsg::StartBoss {
        boss: BossId::new("lag-wraith").unwrap(),
    };
    for (start, stop) in [
        (lesson, ClientMsg::LeaveStudy),
        (review, ClientMsg::LeaveStudy),
        (boss, ClientMsg::LeaveBoss),
    ] {
        begin(&mut b, start).await;
        b.send(ClientMsg::AcceptInvite { invite }).await;
        let busy = refusal(Some(invite), InviteRefusal::Busy);
        assert_eq!(news(&mut b).await, busy);
        b.send(stop).await;
    }
    nothing_came(&mut a).await;
    assert_eq!(duels.players(), 0);
    b.send(ClientMsg::AcceptInvite { invite }).await;
    a.started().await;
}

/// A duel would drop the sender's lesson, so starting one takes the invite
/// back.
#[sqlx::test]
async fn a_sender_who_starts_a_lesson_takes_the_invite_back(pool: PgPool) {
    let (addr, duels) = invite_server(&pool).await;
    let (_, ids, [mut a, mut b]) = pair(&pool, addr, [3, 3]).await;
    let invite = challenge(&mut a, ids[1], &mut b).await;
    let lesson = ClientMsg::StartChapter {
        master: m("round-trip-time"),
        chapter: 1,
    };
    begin(&mut a, lesson).await;
    b.send(ClientMsg::AcceptInvite { invite }).await;
    let expired = refusal(Some(invite), InviteRefusal::Expired);
    assert_eq!(news(&mut b).await, expired);
    assert_eq!(duels.players(), 0);

    a.send(ClientMsg::InvitePlayer { id: ids[1] }).await;
    assert_eq!(news(&mut a).await, refusal(None, InviteRefusal::Busy));
}

/// Sends a duel invite to the friend under `handle`.
async fn invite_friend(from: &mut Dueler, handle: &str) {
    from.send(ClientMsg::InviteFriend {
        handle: handle.to_string(),
        kind: InviteKind::Duel,
    })
    .await;
}

/// The friend path is judged like the room path: each reason refuses the
/// send itself, and the friend is told nothing.
#[sqlx::test]
async fn a_friend_duel_invite_is_judged_when_sent(pool: PgPool) {
    let (addr, duels) = invite_server(&pool).await;
    let (entrants, _, [mut a, mut b]) = pair(&pool, addr, [3, 3]).await;
    let [ana, bruno] = [entrants[0].id, entrants[1].id];
    let handle = befriend(&pool, ana, bruno).await;
    let not_available = refusal(None, InviteRefusal::NotAvailable);

    for (hidden, by, of) in [
        (BLOCK, ana, bruno),
        (BLOCK, bruno, ana),
        (MUTE, ana, bruno),
        (MUTE, bruno, ana),
    ] {
        hide(&pool, hidden, by, of).await;
        invite_friend(&mut a, &handle).await;
        assert_eq!(news(&mut a).await, not_available);
        for table in ["DELETE FROM blocks", "DELETE FROM mutes"] {
            sqlx::query(table).execute(&pool).await.unwrap();
        }
    }
    nothing_came(&mut b).await;

    // In a duel already.
    let caio = entrant(&pool, "Caio", Lang::En, 3).await;
    duels.start([bruno, caio.id], false).await.expect("a duel");
    b.started().await;
    invite_friend(&mut a, &handle).await;
    assert_eq!(news(&mut a).await, not_available);
    b.send(ClientMsg::LeaveDuel).await;
    forgotten(&duels).await;

    // Too soon after a dismissal, and free again ten minutes later.
    let sent = ServerMsg::InviteSent {
        handle: handle.clone(),
        kind: InviteKind::Duel,
    };
    invite_friend(&mut a, &handle).await;
    assert_eq!(news(&mut a).await, sent);
    let ServerMsg::Invited { invite, .. } = news(&mut b).await else {
        panic!("expected Invited");
    };
    b.send(ClientMsg::DismissInvite { invite }).await;
    handled(&mut b).await;
    invite_friend(&mut a, &handle).await;
    assert_eq!(news(&mut a).await, not_available);
    nothing_came(&mut b).await;
    forward(601).await;
    invite_friend(&mut a, &handle).await;
    assert_eq!(news(&mut a).await, sent);
}

#[sqlx::test]
async fn a_friend_duel_invite_needs_topics_in_common(pool: PgPool) {
    let (addr, _duels) = invite_server(&pool).await;
    let (entrants, _, [mut a, mut b]) = pair(&pool, addr, [2, 6]).await;
    let handle = befriend(&pool, entrants[0].id, entrants[1].id).await;
    invite_friend(&mut a, &handle).await;
    let too_few = refusal(None, InviteRefusal::TooFewTopics);
    assert_eq!(news(&mut a).await, too_few);
    nothing_came(&mut b).await;
}

#[sqlx::test]
async fn a_friend_duel_invite_is_refused_while_studying(pool: PgPool) {
    let (addr, _duels) = invite_server(&pool).await;
    let (entrants, _, [mut a, mut b]) = pair(&pool, addr, [3, 3]).await;
    let handle = befriend(&pool, entrants[0].id, entrants[1].id).await;
    let lesson = ClientMsg::StartChapter {
        master: m("round-trip-time"),
        chapter: 1,
    };
    begin(&mut a, lesson).await;
    invite_friend(&mut a, &handle).await;
    assert_eq!(news(&mut a).await, refusal(None, InviteRefusal::Busy));
    nothing_came(&mut b).await;
}

/// A boss fight gives up the place in the queue and takes the invite back.
#[sqlx::test]
async fn a_sender_who_starts_a_boss_takes_the_invite_back(pool: PgPool) {
    let (addr, duels) = invite_server(&pool).await;
    let (entrants, ids, [mut a, mut b]) = pair(&pool, addr, [3, 3]).await;
    // Ana finished the master the boss asks for.
    let done = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    let master = m("round-trip-time");
    progress::save_chapters(&pool, entrants[0].id, &master, done, None)
        .await
        .unwrap();
    let invite = challenge(&mut a, ids[1], &mut b).await;
    a.queue().await;

    let boss = BossId::new("lag-wraith").unwrap();
    a.send(ClientMsg::StartBoss { boss }).await;
    assert_eq!(a.next().await, OUT);
    assert_eq!(duels.queued(), 0);
    b.send(ClientMsg::AcceptInvite { invite }).await;
    let expired = refusal(Some(invite), InviteRefusal::Expired);
    assert_eq!(news(&mut b).await, expired);
    assert_eq!(duels.players(), 0);
}

#[sqlx::test]
async fn an_inviter_who_left_the_game_starts_nothing(pool: PgPool) {
    let (addr, duels) = invite_server(&pool).await;
    let (_, ids, [mut a, mut b]) = pair(&pool, addr, [3, 3]).await;
    let invite = challenge(&mut a, ids[1], &mut b).await;
    a.client.close(None).await.unwrap();
    // The server drops the socket after giving up the seat.
    let drained = async { while let Some(Ok(_)) = a.client.next().await {} };
    tokio::time::timeout(FRAME_WAIT, drained)
        .await
        .expect("the server closes the connection");
    b.send(ClientMsg::AcceptInvite { invite }).await;
    let not_available = refusal(Some(invite), InviteRefusal::NotAvailable);
    assert_eq!(news(&mut b).await, not_available);
    assert_eq!(duels.players(), 0);
}

/// The friendship and the friend being in the game are looked at again on
/// accept.
#[sqlx::test]
async fn a_friend_who_unfriends_or_leaves_starts_nothing(pool: PgPool) {
    let (addr, duels) = invite_server(&pool).await;
    let (entrants, _, [mut a, mut b]) = pair(&pool, addr, [3, 3]).await;
    let (ana, bruno) = (entrants[0].id, entrants[1].id);
    let kind = InviteKind::Duel;
    for (unfriend, reason) in [
        (true, InviteRefusal::NotAvailable),
        (false, InviteRefusal::FriendOffline),
    ] {
        let handle = befriend(&pool, ana, bruno).await;
        a.send(ClientMsg::InviteFriend { handle, kind }).await;
        let ServerMsg::Invited { invite, .. } = news(&mut b).await else {
            panic!("expected Invited");
        };
        if unfriend {
            sqlx::query("DELETE FROM friendships")
                .execute(&pool)
                .await
                .unwrap();
        } else {
            a.client.close(None).await.unwrap();
            // The server drops the socket after giving up the seat.
            let drained = async { while let Some(Ok(_)) = a.client.next().await {} };
            tokio::time::timeout(FRAME_WAIT, drained)
                .await
                .expect("the server closes the connection");
        }
        b.send(ClientMsg::AcceptInvite { invite }).await;
        assert_eq!(news(&mut b).await, refusal(Some(invite), reason));
    }
    assert_eq!(duels.players(), 0);
}

/// A duel that starts another way takes the invite back, and whoever is in it
/// invites nobody.
#[sqlx::test]
async fn a_sender_who_enters_a_duel_takes_the_invite_back(pool: PgPool) {
    let (addr, duels) = invite_server(&pool).await;
    let (entrants, ids, [mut a, mut b]) = pair(&pool, addr, [3, 3]).await;
    let caio = entrant(&pool, "Caio", Lang::En, 3).await;
    let (_, _, _c) = seat(addr, &caio).await;
    let invite = challenge(&mut a, ids[1], &mut b).await;
    duels
        .start([entrants[0].id, caio.id], false)
        .await
        .expect("a duel");
    a.started().await;

    b.send(ClientMsg::AcceptInvite { invite }).await;
    let expired = refusal(Some(invite), InviteRefusal::Expired);
    assert_eq!(news(&mut b).await, expired);
    a.send(ClientMsg::InvitePlayer { id: ids[1] }).await;
    let not_available = refusal(None, InviteRefusal::NotAvailable);
    assert_eq!(news(&mut a).await, not_available);
}

#[sqlx::test]
async fn two_crossed_invites_start_one_duel(pool: PgPool) {
    let (addr, duels) = invite_server(&pool).await;
    let (_, ids, [mut a, mut b]) = pair(&pool, addr, [3, 3]).await;
    let to_bruno = challenge(&mut a, ids[1], &mut b).await;
    let to_ana = challenge(&mut b, ids[0], &mut a).await;
    a.send(ClientMsg::AcceptInvite { invite: to_ana }).await;
    b.send(ClientMsg::AcceptInvite { invite: to_bruno }).await;
    assert_ne!(a.started().await, b.started().await);
    handled(&mut a).await;
    handled(&mut b).await;
    assert_eq!(duels.players(), 2);
}

#[sqlx::test]
async fn an_invite_takes_both_out_of_the_queue(pool: PgPool) {
    let (addr, duels) = invite_server(&pool).await;
    let (_, ids, [mut a, mut b]) = pair(&pool, addr, [3, 3]).await;
    let caio = entrant(&pool, "Caio", Lang::En, 3).await;
    let (_, _, mut c) = seat(addr, &caio).await;
    // Ana holds an offer with Caio when Bruno accepts her invite.
    a.queue().await;
    c.queue().await;
    a.found().await;
    c.found().await;
    let invite = challenge(&mut a, ids[1], &mut b).await;
    b.send(ClientMsg::AcceptInvite { invite }).await;
    a.started().await;
    b.started().await;
    assert_eq!(c.next().await, WAITING);
    assert_eq!(duels.queued(), 1);
    assert_eq!(duels.players(), 2);
}

/// Extra to the task (QA of M5's invites): going to a friend waits for the
/// duel to end.
#[sqlx::test]
async fn a_come_invite_accepted_in_a_duel_is_refused_as_busy(pool: PgPool) {
    let (addr, duels) = invite_server(&pool).await;
    let (entrants, _, [mut a, _b]) = pair(&pool, addr, [3, 3]).await;
    let (caio, cookie) = account(&pool, "Caio", Lang::En, 0).await;
    let handle = befriend(&pool, entrants[0].id, caio).await;
    let c = join(addr, Some(&cookie), Lang::En).await;
    let mut c = Dueler {
        client: c.client,
        frames: Vec::new(),
    };
    duels
        .start([entrants[0].id, entrants[1].id], false)
        .await
        .expect("a duel");
    a.started().await;

    c.send(ClientMsg::InviteFriend {
        handle,
        kind: InviteKind::Come,
    })
    .await;
    let ServerMsg::Invited { invite, .. } = news(&mut a).await else {
        panic!("expected Invited");
    };
    a.send(ClientMsg::AcceptInvite { invite }).await;
    let busy = refusal(Some(invite), InviteRefusal::Busy);
    assert_eq!(news(&mut a).await, busy);
}

/// Duel invites count against the same limit as the others.
#[sqlx::test]
async fn ten_duel_invites_a_minute(pool: PgPool) {
    let (addr, _duels) = invite_server(&pool).await;
    let ana = entrant(&pool, "Ana", Lang::En, 3).await;
    let (a_id, _, mut a) = seat(addr, &ana).await;
    // A clock that stands still refills nothing while the test runs.
    let _clock = pause_clock();
    let _hold = hold_the_clock();
    for _ in 0..10 {
        a.send(ClientMsg::InvitePlayer { id: a_id }).await;
        let not_available = refusal(None, InviteRefusal::NotAvailable);
        assert_eq!(news(&mut a).await, not_available);
    }
    a.send(ClientMsg::InvitePlayer { id: a_id }).await;
    let slow_down = refusal(
        None,
        InviteRefusal::SlowDown {
            retry_after_secs: 6,
        },
    );
    assert_eq!(news(&mut a).await, slow_down);
}

// The stored rating (M6 Task 13).

/// `(rating, won, drawn, lost)` of the account, if it has a row.
async fn rating_row(pool: &PgPool, account: i64) -> Option<(i32, i32, i32, i32)> {
    sqlx::query_as("SELECT rating, won, drawn, lost FROM duel_ratings WHERE account_id = $1")
        .bind(account)
        .fetch_optional(pool)
        .await
        .unwrap()
}

async fn rating_rows(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM duel_ratings")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn rate(pool: &PgPool, account: i64, rating: i32) {
    sqlx::query("INSERT INTO duel_ratings (account_id, rating) VALUES ($1, $2)")
        .bind(account)
        .bind(rating)
        .execute(pool)
        .await
        .unwrap();
}

/// Plays all seven rounds of a duel with no draft, each player always right
/// or always wrong.
async fn play_out(players: &mut [Dueler; 2], right: [bool; 2]) {
    let [a, b] = &mut *players;
    let mut questions = [a.question().await, b.question().await];
    for round in 0..7 {
        play_round(players, &questions, right).await;
        if round < 6 {
            let [a, b] = &mut *players;
            questions = [a.question().await, b.question().await];
        }
    }
}

/// The second player leaves at the first round: the first one wins.
async fn second_forfeits(players: &mut [Dueler; 2]) {
    let [a, b] = players;
    a.question().await;
    b.question().await;
    b.send(ClientMsg::LeaveDuel).await;
    assert_eq!(over(a).await.0, DuelEnding::WonByForfeit);
    assert_eq!(over(b).await.0, DuelEnding::LostByForfeit);
}

#[sqlx::test]
async fn a_queue_duel_that_is_won_moves_both_ratings(pool: PgPool) {
    let mut table = table(&pool, duel_settings(), 3).await;
    play_out(&mut table.players, [true, false]).await;
    let [a, b] = &mut table.players;
    assert_eq!(over(a).await.0, DuelEnding::Won);
    assert_eq!(over(b).await.0, DuelEnding::Lost);
    // With no duel going on, this only waits for the results to be saved.
    table.duels.shut_down().await;

    let [ana, bruno] = table.entrants.each_ref().map(|entrant| entrant.id);
    assert_eq!(rating_row(&pool, ana).await, Some((1216, 1, 0, 0)));
    assert_eq!(rating_row(&pool, bruno).await, Some((1184, 0, 0, 1)));
}

#[sqlx::test]
async fn a_draw_moves_unequal_ratings_and_counts_for_both(pool: PgPool) {
    let mut table = table(&pool, duel_settings(), 3).await;
    let [ana, bruno] = table.entrants.each_ref().map(|entrant| entrant.id);
    rate(&pool, ana, 1400).await;
    rate(&pool, bruno, 1000).await;
    play_out(&mut table.players, [false, false]).await;
    let [a, b] = &mut table.players;
    assert_eq!(over(a).await.0, DuelEnding::Draw);
    assert_eq!(over(b).await.0, DuelEnding::Draw);
    table.duels.shut_down().await;

    let (higher, lower) = rating::after(1400, 1000, Outcome::Draw);
    assert!(higher < 1400 && lower > 1000);
    let higher = i32::try_from(higher).unwrap();
    let lower = i32::try_from(lower).unwrap();
    assert_eq!(rating_row(&pool, ana).await, Some((higher, 0, 1, 0)));
    assert_eq!(rating_row(&pool, bruno).await, Some((lower, 0, 1, 0)));
}

#[sqlx::test]
async fn a_forfeit_counts_as_a_win(pool: PgPool) {
    let mut table = table(&pool, duel_settings(), 3).await;
    second_forfeits(&mut table.players).await;
    table.duels.shut_down().await;

    let [ana, bruno] = table.entrants.each_ref().map(|entrant| entrant.id);
    assert_eq!(rating_row(&pool, ana).await, Some((1216, 1, 0, 0)));
    assert_eq!(rating_row(&pool, bruno).await, Some((1184, 0, 0, 1)));
}

#[sqlx::test]
async fn a_cancelled_duel_stores_nothing(pool: PgPool) {
    let mut table = table(&pool, duel_settings(), 3).await;
    let [a, b] = &mut table.players;
    a.question().await;
    b.question().await;
    table.duels.shut_down().await;
    let [a, b] = &mut table.players;
    assert_eq!(over(a).await.0, DuelEnding::Cancelled);
    assert_eq!(over(b).await.0, DuelEnding::Cancelled);
    assert_eq!(rating_rows(&pool).await, 0);
}

#[sqlx::test]
async fn an_invited_duel_stores_nothing(pool: PgPool) {
    let (addr, duels) = invite_server(&pool).await;
    let (_, [_, bruno], [mut a, mut b]) = pair(&pool, addr, [3, 3]).await;
    let invite = challenge(&mut a, bruno, &mut b).await;
    b.send(ClientMsg::AcceptInvite { invite }).await;
    a.started().await;
    b.started().await;
    second_forfeits(&mut [a, b]).await;
    duels.shut_down().await;
    assert_eq!(rating_rows(&pool).await, 0);
}

#[sqlx::test]
async fn an_account_deleted_during_a_duel_leaves_both_unrated(pool: PgPool) {
    let mut table = table(&pool, duel_settings(), 3).await;
    sqlx::query("DELETE FROM accounts WHERE id = $1")
        .bind(table.entrants[1].id)
        .execute(&pool)
        .await
        .unwrap();
    second_forfeits(&mut table.players).await;
    table.duels.shut_down().await;
    assert_eq!(rating_rows(&pool).await, 0);
}

#[sqlx::test]
async fn a_failed_save_changes_neither_row(pool: PgPool) {
    let mut table = table(&pool, duel_settings(), 3).await;
    let [ana, bruno] = table.entrants.each_ref().map(|entrant| entrant.id);
    // The rows are changed in the order of the ids, so the other account's
    // change is already made when this one is refused.
    let refused = ana.max(bruno);
    let sql = format!(
        "ALTER TABLE duel_ratings ADD CONSTRAINT refused
         CHECK (account_id <> {refused} OR won + drawn + lost = 0)"
    );
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .execute(&pool)
        .await
        .unwrap();
    // Both players still read their result.
    second_forfeits(&mut table.players).await;
    table.duels.shut_down().await;
    assert_eq!(rating_rows(&pool).await, 0);
}

#[sqlx::test]
async fn two_duels_that_end_at_the_same_moment_are_both_stored(pool: PgPool) {
    let who = [("Ana", 3), ("Bruno", 3), ("Carla", 3), ("Daniela", 3)];
    let (_addr, duels, entrants, [mut a, mut b, mut c, mut d]) =
        lobby(&pool, duel_settings(), who).await;
    let ids = entrants.each_ref().map(|entrant| entrant.id);
    duels.start([ids[0], ids[1]], true).await.unwrap();
    duels.start([ids[2], ids[3]], true).await.unwrap();
    for player in [&mut a, &mut b, &mut c, &mut d] {
        player.started().await;
        player.question().await;
    }
    b.send(ClientMsg::LeaveDuel).await;
    d.send(ClientMsg::LeaveDuel).await;
    for player in [&mut a, &mut b, &mut c, &mut d] {
        over(player).await;
    }
    duels.shut_down().await;

    for (winner, loser) in [(ids[0], ids[1]), (ids[2], ids[3])] {
        assert_eq!(rating_row(&pool, winner).await, Some((1216, 1, 0, 0)));
        assert_eq!(rating_row(&pool, loser).await, Some((1184, 0, 0, 1)));
    }
}

#[sqlx::test]
async fn the_queue_pairs_by_the_stored_rating(pool: PgPool) {
    let catalog = duel_catalog(&pool).await;
    let ana = entrant(&pool, "Ana", Lang::En, 3).await;
    let bruno = entrant(&pool, "Bruno", Lang::En, 3).await;
    let carla = entrant(&pool, "Carla", Lang::En, 3).await;
    rate(&pool, ana.id, 2000).await;
    rate(&pool, carla.id, 2000).await;
    let settings = Settings {
        // The window does not grow while the test runs.
        duel_widen: Duration::from_secs(3_600),
        ..duel_settings()
    };
    let (addr, duels) = duel_server(settings, &pool, catalog).await;
    let mut a = Dueler::join(addr, &ana).await;
    let mut b = Dueler::join(addr, &bruno).await;
    let mut c = Dueler::join(addr, &carla).await;

    // Bruno has no row, so the first rating: too far from Ana's.
    a.queue().await;
    b.queue().await;
    c.queue().await;
    assert_eq!(a.found().await, c.found().await);
    assert_eq!(duels.queued(), 3);
}
