//! Duels over real sockets (M6 Task 6). No test depends on a tight race:
//! the durations are long unless the clock is what the test is about.

use std::net::SocketAddr;
use std::time::Duration;

use futures_util::StreamExt;
use lambdaria_server::{DuelHandle, Settings, StartError, app_and_duels};
use lambdaria_shared::content::BossId;
use lambdaria_shared::protocol::{
    CLOSE_REASON_REPLACED, ClientMsg, DraftAction, DuelEnding, DuelId, DuelRefusal, DuelScore,
    DuelSide, DuelStage, Gesture, Lang, Pick, ServerMsg,
};
use sqlx::PgPool;
use tokio_tungstenite::tungstenite::Message;

use crate::support::chat::{FRAME_WAIT, join, settings};
use crate::support::duel::{
    Dueler, Entrant, answer, assert_no_leak, duel_catalog, duel_server, duel_settings, entrant,
    free_topic, play_draft, play_round,
};
use crate::support::study::m;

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
