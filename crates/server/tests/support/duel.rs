//! Helpers for the duel tests (M6 Task 6): content with enough topics for a
//! duel, two accounts that finished them, and a player that keeps every
//! frame it read.
//!
//! Every text here is invented. The words `QMARKER`, `OMARKER` and
//! `WMARKER` mark questions, options and explanations, so a test can look
//! for them in frames and logs. The right option starts with `Yes` or
//! `Sim`.

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use lambdaria_server::content::import;
use lambdaria_server::content::store::{Catalog, ContentStore};
use lambdaria_server::{DuelHandle, Settings, app_and_duels, progress};
use lambdaria_shared::progress::ChapterProgress;
use lambdaria_shared::protocol::{
    ClientMsg, DraftState, DuelId, DuelResult, DuelScore, DuelSide, DuelStage, Lang, Pick,
    RoundQuestion, ServerMsg, decode, encode,
};
use lambdaria_shared::study::QuestionView;
use sqlx::PgPool;
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::Message;

use super::chat::{Client, FRAME_WAIT, account, connect, join};
use super::study::{m, study_settings, study_trees};

/// The masters of the generated island, one duel topic each.
pub const MASTERS: [&str; 6] = [
    "drill-alpha",
    "drill-bravo",
    "drill-charlie",
    "drill-delta",
    "drill-echo",
    "drill-foxtrot",
];

/// Writes a file of a content or quiz tree, making its folders.
pub(super) fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// Adds a core island with the [`MASTERS`], three questions each, to the
/// content and quiz trees.
pub fn write_island(content: &Path, quiz: &Path) {
    let island = content.join("core/duel-drills");
    write(
        &island.join("island.toml"),
        "id = \"duel-drills\"\norder = 3\nbosses = []\n",
    );
    for (file, name) in [("en.toml", "Drills"), ("pt.toml", "Treinos")] {
        let text = format!("name = \"{name}\"\nintro = \"Invented island for the duel tests.\"\n");
        write(&island.join(file), &text);
    }
    for (at, id) in MASTERS.iter().enumerate() {
        let order = at + 1;
        let folder = format!("{order:02}-{id}");
        let master = island.join(&folder);
        write(
            &master.join("meta.toml"),
            &format!(
                "id = \"{id}\"\norder = {order}\ntechniques = [\"{id}-move\"]\n\n\
                 [[chapters]]\nindex = 1\n\n\
                 [[chapters.files]]\nname = \"idea.md\"\nrole = \"idea\"\nlang = \"md\"\n"
            ),
        );
        for file in ["en.md", "pt.md"] {
            write(
                &master.join(file),
                &format!(
                    "+++\ntitle = \"{id}\"\nnpc = \"Coach {order}\"\nhello = [\"Practice.\"]\n\
                     after = \"Well done.\"\n\n\
                     [techniques.{id}-move]\nname = \"Move {order}\"\ndesc = \"An invented move.\"\n\
                     +++\n\n# Drill {order}\n\n- Practice makes it easier.\n\n\
                     ## idea.md\n\n```md\nPractice again.\n```\n"
                ),
            );
        }
        let questions = quiz.join("core/duel-drills").join(&folder);
        let mut meta = format!("master = \"{id}\"\n");
        let mut en = String::new();
        let mut pt = String::new();
        for n in 1..=3 {
            meta.push_str(&format!(
                "\n[[questions]]\nid = \"c1-q{n}\"\nchapter = 1\ntype = \"choice\"\n\
                 answer = 0\ntag = \"neutral\"\n"
            ));
            en.push_str(&format!(
                "[questions.c1-q{n}]\nq = \"Question QMARKER {n} of {id}?\"\n\
                 options = [\"Yes OMARKER\", \"No OMARKER\"]\nwhy = \"Because WMARKER {n}.\"\n\n"
            ));
            pt.push_str(&format!(
                "[questions.c1-q{n}]\nq = \"Pergunta QMARKER {n} de {id}?\"\n\
                 options = [\"Sim OMARKER\", \"Nao OMARKER\"]\nwhy = \"Porque WMARKER {n}.\"\n\n"
            ));
        }
        write(&questions.join("meta.toml"), &meta);
        write(&questions.join("en.toml"), &en);
        write(&questions.join("pt.toml"), &pt);
    }
}

/// Imports the study fixtures plus the generated island and loads them.
pub async fn duel_catalog(pool: &PgPool) -> Arc<Catalog> {
    let (content, quiz) = study_trees();
    write_island(&content, &quiz);
    import::run(pool, &content, Some(&quiz), None)
        .await
        .expect("the duel fixtures import");
    ContentStore::load_active(pool)
        .await
        .expect("the catalog loads")
}

/// Durations long enough that no test ends by the clock unless it sets a
/// shorter one, and limits that playing quickly does not reach.
pub fn duel_settings() -> Settings {
    let long = Duration::from_secs(120);
    Settings {
        duel_round: long,
        duel_pause: Duration::from_millis(100),
        duel_step: long,
        duel_queue_tick: Duration::from_millis(50),
        moves_per_second: 1_000,
        gestures_per_second: 1_000,
        ..study_settings()
    }
}

/// Starts the real server and returns the handle of its duels.
pub async fn duel_server(
    settings: Settings,
    pool: &PgPool,
    catalog: Arc<Catalog>,
) -> (SocketAddr, DuelHandle) {
    // Book ch. 13: see tests/support/mod.rs for why the pool is built before spawn.
    duel_server_on(settings, super::server_pool(pool), catalog).await
}

/// [`duel_server`] with the server's own pool, for a test that holds its
/// connections.
pub async fn duel_server_on(
    settings: Settings,
    pool: PgPool,
    catalog: Arc<Catalog>,
) -> (SocketAddr, DuelHandle) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (app, duels) = app_and_duels(settings, Some(pool), Some(catalog));
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (addr, duels)
}

/// An account of a duel test.
pub struct Entrant {
    pub id: i64,
    pub cookie: String,
    pub lang: Lang,
}

/// An account that finished the first `masters` of [`MASTERS`].
pub async fn entrant(pool: &PgPool, name: &str, lang: Lang, masters: usize) -> Entrant {
    let (id, cookie) = account(pool, name, lang, 0).await;
    let done = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    for master in &MASTERS[..masters] {
        progress::save_chapters(pool, id, &m(master), done, None)
            .await
            .unwrap();
    }
    Entrant { id, cookie, lang }
}

/// The duel as a [`ServerMsg::DuelSnapshot`] tells it.
#[derive(Debug)]
pub struct Snapshot {
    pub you: DuelSide,
    pub score: DuelScore,
    pub opponent_here: bool,
    pub stage: DuelStage,
}

/// A connection that keeps every duel frame it read, as raw JSON.
pub struct Dueler {
    pub client: Client,
    pub frames: Vec<String>,
}

impl Dueler {
    /// Connects and reads the whole join, so the server knows the seat
    /// before a duel starts.
    pub async fn join(addr: SocketAddr, entrant: &Entrant) -> Dueler {
        let player = join(addr, Some(&entrant.cookie), entrant.lang).await;
        Dueler {
            client: player.client,
            frames: Vec::new(),
        }
    }

    /// Connects again, reading nothing: the duel may arrive among the
    /// frames of the join.
    pub async fn again(addr: SocketAddr, entrant: &Entrant) -> Dueler {
        Dueler {
            client: connect(addr, Some(&entrant.cookie), entrant.lang).await,
            frames: Vec::new(),
        }
    }

    pub async fn send(&mut self, msg: ClientMsg) {
        self.client.send(Message::text(encode(&msg))).await.unwrap();
    }

    /// The next message of a duel, `DuelOpponent` included; presence and
    /// the rest are skipped.
    pub async fn duel(&mut self) -> ServerMsg {
        loop {
            let frame = tokio::time::timeout(FRAME_WAIT, self.client.next())
                .await
                .expect("a frame within FRAME_WAIT");
            let Some(Ok(Message::Text(text))) = frame else {
                panic!("expected a text frame, got {frame:?}");
            };
            let msg: ServerMsg = decode(&text).unwrap();
            if matches!(
                msg,
                ServerMsg::DuelStarted { .. }
                    | ServerMsg::DuelDraftState(_)
                    | ServerMsg::DuelRound(_)
                    | ServerMsg::DuelAnswered
                    | ServerMsg::DuelRoundOver { .. }
                    | ServerMsg::DuelOpponent { .. }
                    | ServerMsg::DuelGesture { .. }
                    | ServerMsg::DuelOver { .. }
                    | ServerMsg::DuelRefused { .. }
                    | ServerMsg::DuelSnapshot { .. }
                    | ServerMsg::DuelQueue { .. }
                    | ServerMsg::DuelFound { .. }
            ) {
                self.frames.push(text.to_string());
                return msg;
            }
        }
    }

    /// [`Dueler::duel`], skipping the news of the opponent's connection.
    pub async fn next(&mut self) -> ServerMsg {
        loop {
            let msg = self.duel().await;
            if !matches!(msg, ServerMsg::DuelOpponent { .. }) {
                return msg;
            }
        }
    }

    /// Joins the queue and reads that it has a place.
    pub async fn queue(&mut self) {
        self.send(ClientMsg::JoinDuelQueue).await;
        assert_eq!(self.next().await, ServerMsg::DuelQueue { waiting: true });
    }

    /// The duel the queue offers this player next.
    pub async fn found(&mut self) -> DuelId {
        match self.next().await {
            ServerMsg::DuelFound { duel, .. } => duel,
            msg => panic!("expected DuelFound, got {msg:?}"),
        }
    }

    /// The side the `DuelStarted` gives this player.
    pub async fn started(&mut self) -> DuelSide {
        match self.next().await {
            ServerMsg::DuelStarted { you, .. } => you,
            msg => panic!("expected DuelStarted, got {msg:?}"),
        }
    }

    pub async fn draft_state(&mut self) -> DraftState {
        match self.next().await {
            ServerMsg::DuelDraftState(state) => state,
            msg => panic!("expected DuelDraftState, got {msg:?}"),
        }
    }

    pub async fn question(&mut self) -> RoundQuestion {
        match self.next().await {
            ServerMsg::DuelRound(question) => question,
            msg => panic!("expected DuelRound, got {msg:?}"),
        }
    }

    pub async fn closed_round(&mut self) -> Closed {
        match self.next().await {
            ServerMsg::DuelRoundOver {
                round,
                yours,
                theirs,
                score,
            } => Closed {
                round,
                yours,
                theirs,
                score,
            },
            msg => panic!("expected DuelRoundOver, got {msg:?}"),
        }
    }

    pub async fn snapshot(&mut self) -> Snapshot {
        match self.next().await {
            ServerMsg::DuelSnapshot {
                you,
                score,
                opponent_here,
                stage,
                ..
            } => Snapshot {
                you,
                score,
                opponent_here,
                stage,
            },
            msg => panic!("expected DuelSnapshot, got {msg:?}"),
        }
    }

    /// Waits until the echo of an own gesture comes back: by then the duel
    /// has read everything this connection sent before it.
    pub async fn sync(&mut self) {
        let gesture = lambdaria_shared::protocol::Gesture::Wave;
        self.send(ClientMsg::DuelGesture { gesture }).await;
        let msg = self.next().await;
        assert!(matches!(msg, ServerMsg::DuelGesture { .. }), "{msg:?}");
    }
}

/// A closed round as one player reads it.
#[derive(Debug)]
pub struct Closed {
    pub round: u8,
    pub yours: Option<DuelResult>,
    pub theirs: Option<DuelResult>,
    pub score: DuelScore,
}

/// The right option of `question`, or a wrong one.
pub fn pick(question: &RoundQuestion, right: bool) -> Pick {
    let QuestionView::Choice { options, .. } = &question.view else {
        panic!("expected a choice question");
    };
    let at = options
        .iter()
        .position(|option| (option.starts_with("Yes") || option.starts_with("Sim")) == right)
        .unwrap();
    Pick::Option(u8::try_from(at).unwrap())
}

/// The message answering `question`.
pub fn answer(question: &RoundQuestion, right: bool) -> ClientMsg {
    ClientMsg::DuelAnswer {
        round: question.round,
        pick: pick(question, right),
    }
}

/// A topic of `state` that nobody banned or picked.
pub fn free_topic(state: &DraftState) -> u8 {
    (0..u8::try_from(state.topics.len()).unwrap())
        .find(|i| !state.banned.contains(i) && !state.picked.contains(i))
        .unwrap()
}

/// Plays the bans and picks from `state` to the end, each step by the
/// player whose turn it is, and returns both first questions.
pub async fn play_draft(
    players: &mut [Dueler; 2],
    sides: [DuelSide; 2],
    mut state: DraftState,
) -> [RoundQuestion; 2] {
    loop {
        let mover = usize::from(state.turn != sides[0]);
        let topic = free_topic(&state);
        let step = state.step;
        players[mover]
            .send(ClientMsg::DuelDraft { step, topic })
            .await;
        // Book ch. 4 (reborrowing): `&mut *` lends the array for this turn
        // of the loop only.
        let [a, b] = &mut *players;
        match (a.next().await, b.next().await) {
            (ServerMsg::DuelDraftState(next), ServerMsg::DuelDraftState(_)) => state = next,
            (ServerMsg::DuelRound(a), ServerMsg::DuelRound(b)) => return [a, b],
            other => panic!("unexpected in the draft: {other:?}"),
        }
    }
}

/// Both answer the open round, the first player first.
pub async fn play_round(
    players: &mut [Dueler; 2],
    questions: &[RoundQuestion; 2],
    right: [bool; 2],
) -> [Closed; 2] {
    let [a, b] = players;
    a.send(answer(&questions[0], right[0])).await;
    let msg = b.next().await;
    assert_eq!(msg, ServerMsg::DuelAnswered);
    b.send(answer(&questions[1], right[1])).await;
    [a.closed_round().await, b.closed_round().await]
}

/// No frame says which option is right, and no explanation leaves before
/// the duel is over.
pub fn assert_no_leak(frames: &[String]) {
    for frame in frames {
        assert!(!frame.contains("\"answer\""), "{frame}");
        match decode::<ServerMsg>(frame).unwrap() {
            ServerMsg::DuelOver { .. } => {}
            ServerMsg::DuelRoundOver { .. }
            | ServerMsg::DuelSnapshot {
                stage: DuelStage::Pause { .. },
                ..
            } => assert!(!frame.contains("WMARKER"), "{frame}"),
            _ => {
                assert!(!frame.contains("WMARKER"), "{frame}");
                assert!(!frame.contains("\"right\""), "{frame}");
            }
        }
    }
}
