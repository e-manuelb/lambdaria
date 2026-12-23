//! One account, one live connection (board row 425, ADR 039): a new game
//! connection of an account that already has one takes its place. The
//! old connection is closed with code 4001 and the reason `replaced`, its
//! character leaves the room for everyone, and whatever it was studying or
//! fighting ends with it, unsaved, so nothing is finished twice. Guests
//! are not accounts: each tab stays its own guest.
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/it/chat.rs`; each gets a fresh database with the migrations applied.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use lambdaria_server::content::import;
use lambdaria_server::content::store::{Catalog, ContentStore};
use lambdaria_server::progress;
use lambdaria_shared::content::{BossId, TechniqueId};
use lambdaria_shared::progress::ChapterProgress;
use lambdaria_shared::protocol::{
    CLOSE_REASON_REPLACED, ClientMsg, Lang, PlayerId, ServerMsg, decode, encode,
};
use lambdaria_shared::study::{BossPick, BossRefusal, BossView, QuestionView, StudyRefusal};
use sqlx::PgPool;
use tokio_tungstenite::tungstenite::Message;

use crate::support::chat::{
    Client, FRAME_WAIT, account, connect, join, next_msg, settings, spawn_server,
};
use crate::support::study::{
    Recorder, answer_rtt_chapter_1, catalog, copy_tree, m, play_rtt_chapter_1, refused,
    spawn_study_server, studier, study_settings, study_trees,
};

/// The close code of a replaced connection: the one old clients already
/// treat as "stop, do not reconnect".
const CLOSE_REPLACED: u16 = 4001;

/// How a connection ended: the close code and reason, and every message
/// it got before.
#[derive(Debug)]
struct Ended {
    code: u16,
    reason: String,
    got: Vec<ServerMsg>,
}

/// Reads frames until the server closes the socket. Fails if it stays
/// open and silent for [`FRAME_WAIT`].
async fn ended(client: &mut Client) -> Ended {
    let mut got = Vec::new();
    loop {
        let frame = tokio::time::timeout(FRAME_WAIT, client.next())
            .await
            .expect("the server closes the connection within FRAME_WAIT");
        match frame {
            Some(Ok(Message::Text(text))) => got.push(decode(&text).unwrap()),
            Some(Ok(Message::Close(Some(frame)))) => {
                return Ended {
                    code: frame.code.into(),
                    reason: frame.reason.to_string(),
                    got,
                };
            }
            Some(Ok(Message::Close(None))) | None | Some(Err(_)) => {
                return Ended {
                    code: 1005,
                    reason: String::new(),
                    got,
                };
            }
            Some(Ok(_)) => {}
        }
    }
}

/// Asserts that `client` was replaced, and returns what it got before.
async fn assert_replaced(client: &mut Client) -> Vec<ServerMsg> {
    let end = ended(client).await;
    assert_eq!(
        (end.code, end.reason.as_str()),
        (CLOSE_REPLACED, CLOSE_REASON_REPLACED),
        "{end:?}"
    );
    end.got
}

/// Whether the connection is still open: a ping gets its pong.
async fn alive(client: &mut Client) -> bool {
    let ping = encode(&ClientMsg::Ping { nonce: 77 });
    if client.send(Message::text(ping)).await.is_err() {
        return false;
    }
    loop {
        let frame = tokio::time::timeout(FRAME_WAIT, client.next()).await;
        match frame {
            Ok(Some(Ok(Message::Text(text)))) => {
                if let Ok(ServerMsg::Pong { nonce: 77 }) = decode(&text) {
                    return true;
                }
            }
            Ok(Some(Ok(Message::Ping(_) | Message::Pong(_)))) => {}
            _ => return false,
        }
    }
}

/// The names of the players a new guest finds in the plaza.
async fn names_in_plaza(addr: std::net::SocketAddr) -> Vec<String> {
    let mut client = connect(addr, None, Lang::Pt).await;
    next_msg(&mut client).await; // Hello
    let ServerMsg::Welcome { players, you, .. } = next_msg(&mut client).await else {
        panic!("expected a Welcome");
    };
    players
        .into_iter()
        .filter(|p| p.id != you)
        .map(|p| p.name)
        .collect()
}

/// Reads `client` until it has seen `Left` for `left` and `Joined` for
/// `joined`, in any order. Returns whether the `Joined` was quiet.
async fn sees_swap(client: &mut Client, left: PlayerId, joined: PlayerId) -> bool {
    let (mut saw_left, mut saw_joined) = (false, None);
    while !(saw_left && saw_joined.is_some()) {
        match next_msg(client).await {
            ServerMsg::Left { id } if id == left => saw_left = true,
            ServerMsg::Joined { player, quiet } if player.id == joined => saw_joined = Some(quiet),
            _ => {}
        }
    }
    saw_joined.unwrap_or_default()
}

#[sqlx::test]
async fn newest_connection_wins(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    let mut old = join(addr, Some(&ana), Lang::Pt).await;

    let new = join(addr, Some(&ana), Lang::Pt).await;

    // The old tab is closed with the takeover reason...
    assert_replaced(&mut old.client).await;
    // ...and everyone else sees its character leave and the new one come,
    // quietly: the chat does not announce Ana again (board row 427).
    assert!(sees_swap(&mut b.client, old.id, new.id).await, "quiet");
    // One Ana in the world, one Bia: no ghost.
    let mut names = names_in_plaza(addr).await;
    names.sort();
    assert_eq!(names, ["Ana", "Bia"]);
    // The account that took over stays connected, and so does Bia.
    let mut new = new;
    assert!(alive(&mut new.client).await);
    assert!(alive(&mut b.client).await);
}

/// Taking over again from the first device works the same way: "Play
/// here" is just a new connection.
#[sqlx::test]
async fn play_here_takes_back(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut first = join(addr, Some(&ana), Lang::Pt).await;
    let mut second = join(addr, Some(&ana), Lang::Pt).await;
    assert_replaced(&mut first.client).await;
    let mut again = join(addr, Some(&ana), Lang::Pt).await;
    assert_replaced(&mut second.client).await;
    assert!(alive(&mut again.client).await);
    assert_eq!(names_in_plaza(addr).await, ["Ana"]);
}

/// Only a real arrival is announced (board rows 427, 428): the first
/// connection of an account is, and a reconnect right after it closed is
/// not. (The 30 s window itself is tested in `rooms.rs`, on a paused
/// clock.)
#[sqlx::test]
async fn a_quick_reconnect_is_not_announced(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    let first = join(addr, Some(&ana), Lang::Pt).await;
    let joined = |msg: &ServerMsg, id: PlayerId| match msg {
        ServerMsg::Joined { player, quiet } if player.id == id => Some(*quiet),
        _ => None,
    };
    let first_quiet = loop {
        if let Some(quiet) = joined(&next_msg(&mut b.client).await, first.id) {
            break quiet;
        }
    };
    assert!(!first_quiet, "the first arrival is announced");

    // Ana's tab drops, and she is back at once.
    let first_id = first.id;
    drop(first);
    loop {
        if let ServerMsg::Left { id } = next_msg(&mut b.client).await
            && id == first_id
        {
            break;
        }
    }
    let again = join(addr, Some(&ana), Lang::Pt).await;
    let again_quiet = loop {
        if let Some(quiet) = joined(&next_msg(&mut b.client).await, again.id) {
            break quiet;
        }
    };
    assert!(again_quiet, "a reconnect within 30 s is quiet");
}

/// Several connections of one account opening at the same moment end
/// with exactly one of them open.
#[sqlx::test]
async fn racing_logins_leave_one(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    // Book ch. 17 (futures): `join_all` drives the four opens together.
    let opens = (0..4).map(|_| connect(addr, Some(&ana), Lang::Pt));
    let mut clients = futures_util::future::join_all(opens).await;
    let mut open = 0;
    for client in &mut clients {
        if alive(client).await {
            open += 1;
        }
    }
    assert_eq!(open, 1);
    assert_eq!(names_in_plaza(addr).await, ["Ana"]);
}

/// Each guest tab is its own guest: both stay.
#[sqlx::test]
async fn guest_tabs_both_stay(pool: PgPool) {
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut one = join(addr, None, Lang::Pt).await;
    let mut two = join(addr, None, Lang::Pt).await;
    assert!(alive(&mut one.client).await);
    assert!(alive(&mut two.client).await);
    assert_eq!(names_in_plaza(addr).await.len(), 2);
}

/// How many takeovers [`every_replaced_tab_gets_4001_under_load`] runs.
const TAKEOVERS: usize = 50;

/// How long all those takeovers may take together (board row 882). A limit
/// per frame is not enough there: the old tab keeps pinging, so it keeps
/// getting pongs, and if it is never replaced (say the database is gone,
/// and the new tab joins as a guest) frames arrive forever.
const TAKEOVERS_WAIT: Duration = Duration::from_secs(120);

/// Board row 430: under rapid takeovers, every replaced tab must get the
/// 4001 close frame, never an abrupt end (a browser reports that as 1006
/// and reconnects, knocking the new tab out). Each old tab keeps sending
/// frames while it is replaced, as a busy tab does: the server must still
/// finish the closing handshake instead of dropping the socket with frames
/// unread, which resets the connection and loses the close frame.
#[sqlx::test]
async fn every_replaced_tab_gets_4001_under_load(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut old = join(addr, Some(&ana), Lang::Pt).await.client;
    let mut abrupt = Vec::new();
    let mut round = 0;
    // Book ch. 17 (futures): the whole loop is one `async` block, so one
    // `timeout` can put a deadline on all of it, wherever it is stuck.
    let takeovers = async {
        for n in 0..TAKEOVERS {
            round = n;
            // Book ch. 17 (streams and sinks): `split` gives the sending half
            // to its own task, so the old tab keeps sending while this task
            // reads how it ends.
            let (mut sink, mut stream) = old.split();
            let busy = tokio::spawn(async move {
                let ping = encode(&ClientMsg::Ping { nonce: 1 });
                while sink.send(Message::text(ping.clone())).await.is_ok() {
                    tokio::task::yield_now().await;
                }
            });
            let new = join(addr, Some(&ana), Lang::Pt).await;
            let end = loop {
                let frame = tokio::time::timeout(FRAME_WAIT, stream.next())
                    .await
                    .expect("the server closes the old tab within FRAME_WAIT");
                match frame {
                    Some(Ok(Message::Close(Some(frame)))) => {
                        break Some((u16::from(frame.code), frame.reason.to_string()));
                    }
                    Some(Ok(Message::Close(None))) | None | Some(Err(_)) => break None,
                    Some(Ok(_)) => {}
                }
            };
            busy.abort();
            if end != Some((CLOSE_REPLACED, CLOSE_REASON_REPLACED.to_string())) {
                abrupt.push((round, end));
            }
            old = new.client;
        }
    };
    let finished = tokio::time::timeout(TAKEOVERS_WAIT, takeovers).await;
    assert!(
        finished.is_ok(),
        "the {TAKEOVERS} takeovers did not finish within {TAKEOVERS_WAIT:?}: stuck in \
         takeover {round} (counted from 0), so that old tab was probably never closed; is the \
         database still up?"
    );
    assert!(
        abrupt.is_empty(),
        "{} of {TAKEOVERS} replaced tabs did not get 4001: {abrupt:?}",
        abrupt.len()
    );
}

/// How far the account got in `round-trip-time`.
async fn rtt_required_done(pool: &PgPool, account: i64) -> i64 {
    let (n,): (i64,) = sqlx::query_as(
        "SELECT coalesce(max(required_done), 0)::bigint FROM progress_chapters
         WHERE account_id = $1 AND master_id = 'round-trip-time'",
    )
    .bind(account)
    .fetch_one(pool)
    .await
    .unwrap();
    n
}

/// A chapter going on in the old tab ends with it, unsaved: the new tab
/// has no session to finish, and a `FinishChapter` the old tab sends
/// after the takeover is never judged. The chapter counts once, when it
/// is played again on the new tab.
#[sqlx::test]
async fn chapter_in_old_tab_ends_unsaved(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (mut old, ..) = studier(addr, Some(&cookie)).await;
    answer_rtt_chapter_1(&mut old).await;

    let (mut new, ..) = studier(addr, Some(&cookie)).await;
    // The old tab's finish arrives after the takeover (a race in a real
    // browser). The send may fail if the socket is already closed.
    let _ = old
        .client
        .send(Message::text(encode(&ClientMsg::FinishChapter)))
        .await;
    let got = assert_replaced(&mut old.client).await;
    assert!(
        !got.iter()
            .any(|msg| matches!(msg, ServerMsg::ChapterDone { .. })),
        "{got:?}"
    );
    assert_eq!(rtt_required_done(&pool, ana).await, 0);

    // The session did not move: the new tab has nothing to finish.
    assert_eq!(
        new.ask(ClientMsg::FinishChapter).await,
        refused(StudyRefusal::NoSession)
    );
    // Played again, it counts once.
    let done = play_rtt_chapter_1(&mut new).await;
    assert!(matches!(done, ServerMsg::ChapterDone { .. }), "{done:?}");
    assert_eq!(rtt_required_done(&pool, ana).await, 1);
}

/// The study fixtures with the boss fixtures on top (as in
/// `tests/it/boss.rs`).
async fn boss_catalog(pool: &PgPool) -> Arc<Catalog> {
    let (content, quiz) = study_trees();
    let extra = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/boss");
    copy_tree(&extra.join("content"), &content);
    copy_tree(&extra.join("quiz"), &quiz);
    import::run(pool, &content, Some(&quiz), None)
        .await
        .expect("the boss fixtures import");
    ContentStore::load_active(pool)
        .await
        .expect("the catalog loads")
}

async fn victories(pool: &PgPool, account: i64) -> i64 {
    let (n,): (i64,) = sqlx::query_as("SELECT count(*) FROM boss_victories WHERE account_id = $1")
        .bind(account)
        .fetch_one(pool)
        .await
        .unwrap();
    n
}

const LAG: &str = "lag-wraith";
const LAG_RIGHT: &str = "set-timeouts";
const LAG_P2_RIGHT: &str = "The wait for the reply";

fn boss_answer_technique(id: &str) -> ClientMsg {
    ClientMsg::BossAnswer {
        pick: BossPick::Technique(TechniqueId::new(id).unwrap()),
    }
}

/// The winning answer to the phase 2 question `turn`.
fn winning_option(turn: &ServerMsg) -> ClientMsg {
    let ServerMsg::BossTurn {
        view:
            BossView::Question {
                view: QuestionView::Choice { options, .. },
                ..
            },
        ..
    } = turn
    else {
        panic!("expected a choice question turn, got {turn:?}");
    };
    let at = options.iter().position(|o| o == LAG_P2_RIGHT).unwrap();
    ClientMsg::BossAnswer {
        pick: BossPick::Answer(lambdaria_shared::protocol::Pick::Option(
            u8::try_from(at).unwrap(),
        )),
    }
}

/// Starts the lag wraith and lands the first hit; returns the phase 2
/// question turn, one right answer from victory.
async fn one_hit_from_victory(rec: &mut Recorder) -> ServerMsg {
    let started = rec
        .ask(ClientMsg::StartBoss {
            boss: BossId::new(LAG).unwrap(),
        })
        .await;
    assert!(
        matches!(started, ServerMsg::BossStarted { .. }),
        "{started:?}"
    );
    rec.next().await; // the attack turn
    let hit = rec.ask(boss_answer_technique(LAG_RIGHT)).await;
    assert!(
        matches!(hit, ServerMsg::BossResult { right: true, .. }),
        "{hit:?}"
    );
    rec.next().await
}

/// A fight going on in the old tab ends with it: the winning answer it
/// sends after the takeover is never judged, the new tab has no fight to
/// answer, and the victory is stored once, when won on the new tab.
#[sqlx::test]
async fn fight_in_old_tab_ends_unsaved(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = boss_catalog(&pool).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let chapters = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    progress::save_chapters(&pool, ana, &m("round-trip-time"), chapters, None)
        .await
        .unwrap();
    let (mut old, ..) = studier(addr, Some(&cookie)).await;
    let question = one_hit_from_victory(&mut old).await;

    let (mut new, ..) = studier(addr, Some(&cookie)).await;
    let _ = old
        .client
        .send(Message::text(encode(&winning_option(&question))))
        .await;
    let got = assert_replaced(&mut old.client).await;
    assert!(
        !got.iter()
            .any(|msg| matches!(msg, ServerMsg::BossOver { .. })),
        "{got:?}"
    );
    assert_eq!(victories(&pool, ana).await, 0);

    // The fight did not move to the new tab.
    assert_eq!(
        new.ask(winning_option(&question)).await,
        ServerMsg::BossRefused {
            reason: BossRefusal::NoBattle,
            line: None,
        }
    );
    // Won on the new tab, it is stored once.
    let question = one_hit_from_victory(&mut new).await;
    new.ask(winning_option(&question)).await;
    let over = new.next().await;
    assert!(
        matches!(over, ServerMsg::BossOver { won: true, .. }),
        "{over:?}"
    );
    assert_eq!(victories(&pool, ana).await, 1);
}
