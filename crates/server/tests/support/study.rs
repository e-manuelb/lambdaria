//! Helpers for the study tests (M3 Task 10): the synthetic fixtures with a
//! second island, a server with the content loaded, and a client that
//! records every frame it gets, to check what was sent when.

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use futures_util::{SinkExt, StreamExt};
use lambdaria_server::content::import;
use lambdaria_server::content::store::{Catalog, ContentStore};
use lambdaria_server::{Settings, app_with_content};
use lambdaria_shared::content::{MasterId, QuestionId, SlotId};
use lambdaria_shared::protocol::{
    ClientMsg, Lang, Pick, PlayerId, ProgressView, QuestionView, ServerMsg, StudyRefusal, decode,
    encode,
};
use sqlx::PgPool;
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::Message;

use super::chat::{Client, FRAME_WAIT, join};
use super::content::fixtures;
use super::temp::{TempDir, TempSubdir};

/// The content and quiz trees of the study tests, in a new temporary
/// directory: the content crate's fixtures plus
/// `tests/fixtures/study` (a second core island, Algorithms, with the
/// master `sorting`).
///
/// The directory is removed when both values are dropped, so keep them
/// for as long as something reads the files.
pub fn study_trees() -> (TempSubdir, TempSubdir) {
    let root = Arc::new(TempDir::new("lambdaria-study"));
    let extra = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/study");
    for tree in ["content", "quiz"] {
        copy_tree(&fixtures().join(tree), &root.join(tree));
        copy_tree(&extra.join(tree), &root.join(tree));
    }
    (
        TempSubdir::new(&root, "content"),
        TempSubdir::new(&root, "quiz"),
    )
}

/// Copies `from` into `to`, merging with what is there (a file already
/// there is replaced).
pub fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// Imports the study trees, with the quiz or without it, and loads the
/// active catalog.
pub async fn catalog(pool: &PgPool, with_quiz: bool) -> Arc<Catalog> {
    let (content, quiz) = study_trees();
    let quiz = with_quiz.then_some(quiz.as_path());
    import::run(pool, &content, quiz, None)
        .await
        .expect("the study fixtures import");
    ContentStore::load_active(pool)
        .await
        .expect("the catalog loads")
}

/// The chat tests' settings, with a study limit no test reaches by
/// playing quickly (a whole chapter is a burst of about twenty
/// messages). `study_flood_closes_with_1008` keeps the real limit.
pub fn study_settings() -> Settings {
    Settings {
        study_per_second: 1_000,
        study_burst: 1_000,
        ..super::chat::settings()
    }
}

/// Starts the real server, with the catalog, on a random port.
pub async fn spawn_study_server(
    settings: Settings,
    pool: Option<PgPool>,
    catalog: Option<Arc<Catalog>>,
) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    // Book ch. 13: see tests/support/mod.rs for why the pool is built before spawn.
    let pool = pool.as_ref().map(super::server_pool);
    tokio::spawn(async move {
        axum::serve(listener, app_with_content(settings, pool, catalog))
            .await
            .unwrap();
    });
    addr
}

pub fn m(id: &str) -> MasterId {
    MasterId::new(id).unwrap()
}

pub fn slot(id: &str) -> SlotId {
    SlotId::new(id).unwrap()
}

pub fn qid(id: &str) -> QuestionId {
    QuestionId::new(id).unwrap()
}

/// A study client that keeps every frame it sent and got, in order, as
/// raw JSON: `> ` for the client's, `< ` for the server's.
pub struct Recorder {
    pub client: Client,
    pub frames: Vec<String>,
}

impl Recorder {
    pub fn new(client: Client) -> Recorder {
        Recorder {
            client,
            frames: Vec::new(),
        }
    }

    pub async fn send(&mut self, msg: ClientMsg) {
        let text = encode(&msg);
        self.frames.push(format!("> {text}"));
        self.client.send(Message::text(text)).await.unwrap();
    }

    /// The next study frame (presence, chat and the rest are recorded but
    /// skipped), failing after [`FRAME_WAIT`] instead of hanging.
    pub async fn next(&mut self) -> ServerMsg {
        loop {
            let frame = tokio::time::timeout(FRAME_WAIT, self.client.next())
                .await
                .expect("a frame within FRAME_WAIT");
            let text = match frame {
                Some(Ok(Message::Text(text))) => text.to_string(),
                other => panic!("expected a text frame, got {other:?}"),
            };
            self.frames.push(format!("< {text}"));
            let msg: ServerMsg = decode(&text).unwrap();
            if is_study(&msg) {
                return msg;
            }
        }
    }

    /// Sends `msg` and returns the next study frame.
    pub async fn ask(&mut self, msg: ClientMsg) -> ServerMsg {
        self.send(msg).await;
        self.next().await
    }

    /// The server frames only, in order.
    pub fn received(&self) -> Vec<&str> {
        self.frames
            .iter()
            .filter_map(|frame| frame.strip_prefix("< "))
            .collect()
    }
}

/// The study, review and boss frames, the progress snapshot that follows
/// `ChapterDone`, `ReviewDone` and a won `BossOver`, `IslandOpened`, and the
/// answers to a question report.
pub fn is_study(msg: &ServerMsg) -> bool {
    matches!(
        msg,
        ServerMsg::ChapterStarted { .. }
            | ServerMsg::SlotOpened { .. }
            | ServerMsg::SlotResult { .. }
            | ServerMsg::QuestionAsked { .. }
            | ServerMsg::QuestionResult { .. }
            | ServerMsg::ChapterDone { .. }
            | ServerMsg::StudyRefused { .. }
            | ServerMsg::Progress { .. }
            | ServerMsg::ReviewStarted { .. }
            | ServerMsg::ReviewDone { .. }
            | ServerMsg::BossStarted { .. }
            | ServerMsg::BossTurn { .. }
            | ServerMsg::BossResult { .. }
            | ServerMsg::BossCoffee { .. }
            | ServerMsg::BossOver { .. }
            | ServerMsg::BossRefused { .. }
            | ServerMsg::IslandOpened { .. }
            | ServerMsg::QuestionReported
            | ServerMsg::QuestionReportRefused { .. }
    )
}

/// Where the option `text` is shown in a `QuestionAsked`.
pub fn shown_at(asked: &ServerMsg, text: &str) -> u8 {
    let options = match asked {
        ServerMsg::QuestionAsked {
            view: QuestionView::Choice { options, .. } | QuestionView::Complete { options, .. },
            ..
        } => options,
        other => panic!("expected a question with options, got {other:?}"),
    };
    let at = options.iter().position(|option| option == text);
    u8::try_from(at.expect("the option is shown")).unwrap()
}

/// The right answers of chapter 1 of `round-trip-time`, from the
/// synthetic fixture (English): the trap's line, then each question's
/// right option text or bug line.
pub const RTT_TRAP_LINE: u16 = 3;
/// The trap's hint, sent only after a wrong answer.
pub const RTT_TRAP_HINT: &str = "Three of what?";
/// A distinctive text of each of the trap's two panels.
pub const RTT_TRAP_PANEL_TEXTS: [&str; 2] = ["Time units", "A number alone carries none."];
pub const RTT_Q1_RIGHT: &str = "The time from sending a request to receiving its reply";
pub const RTT_Q1_WRONG: &str = "Only the time from client to server";
pub const RTT_Q2_LINE: u16 = 4;
pub const RTT_Q3_RIGHT: &str = "-";
pub const RTT_Q3_WRONG: &str = "+";
/// The completed line of `c1-q3`.
pub const RTT_Q3_FILLED: &str = "long rtt = replyAt - sentAt;";

/// The pick for the question `asked` of chapter 1 of `round-trip-time`, right
/// or wrong, and the question's id.
pub fn pick_for(asked: &ServerMsg, right: bool) -> (QuestionId, Pick) {
    let ServerMsg::QuestionAsked { id, .. } = asked else {
        panic!("expected a question, got {asked:?}");
    };
    let pick = match (id.as_str(), right) {
        ("c1-q1", true) => Pick::Option(shown_at(asked, RTT_Q1_RIGHT)),
        ("c1-q1", false) => Pick::Option(shown_at(asked, RTT_Q1_WRONG)),
        ("c1-q2", true) => Pick::Line(RTT_Q2_LINE),
        ("c1-q2", false) => Pick::Line(1),
        ("c1-q3", true) => Pick::Option(shown_at(asked, RTT_Q3_RIGHT)),
        ("c1-q3", false) => Pick::Option(shown_at(asked, RTT_Q3_WRONG)),
        (other, _) => panic!("round-trip-time asked {other}"),
    };
    (id.clone(), pick)
}

/// Plays chapter 1 of `round-trip-time` to the end, with one wrong answer
/// to the trap and to each question with options on the way, and finishes
/// it. Returns the `ChapterDone`.
pub async fn play_rtt_chapter_1(rec: &mut Recorder) -> ServerMsg {
    answer_rtt_chapter_1(rec).await;
    rec.ask(ClientMsg::FinishChapter).await
}

/// Starts chapter 1 of `round-trip-time` and answers all of it right in
/// the end (as [`play_rtt_chapter_1`]), but does not finish it.
pub async fn answer_rtt_chapter_1(rec: &mut Recorder) {
    let started = rec
        .ask(ClientMsg::StartChapter {
            master: m("round-trip-time"),
            chapter: 1,
        })
        .await;
    assert_eq!(
        started,
        ServerMsg::ChapterStarted {
            master: m("round-trip-time"),
            chapter: 1,
            slots: vec![slot("c1-trap-1")],
            questions: 3,
        }
    );
    let opened = rec
        .ask(ClientMsg::OpenSlot {
            slot: slot("c1-trap-1"),
        })
        .await;
    assert!(matches!(opened, ServerMsg::SlotOpened { .. }), "{opened:?}");
    let wrong = rec
        .ask(ClientMsg::AnswerSlot {
            slot: slot("c1-trap-1"),
            pick: Pick::Line(1),
        })
        .await;
    assert!(
        matches!(wrong, ServerMsg::SlotResult { right: false, .. }),
        "{wrong:?}"
    );
    let right = rec
        .ask(ClientMsg::AnswerSlot {
            slot: slot("c1-trap-1"),
            pick: Pick::Line(RTT_TRAP_LINE),
        })
        .await;
    assert!(
        matches!(right, ServerMsg::SlotResult { right: true, .. }),
        "{right:?}"
    );

    // c1-q1: wrong, then right in the new order.
    let asked = rec.ask(ClientMsg::NextQuestion).await;
    let pick = Pick::Option(shown_at(&asked, RTT_Q1_WRONG));
    answer(rec, "c1-q1", pick, false).await;
    let again = rec.next().await;
    let pick = Pick::Option(shown_at(&again, RTT_Q1_RIGHT));
    answer(rec, "c1-q1", pick, true).await;

    // c1-q2, a bug question.
    let asked = rec.ask(ClientMsg::NextQuestion).await;
    assert!(
        matches!(
            asked,
            ServerMsg::QuestionAsked {
                view: QuestionView::Bug { .. },
                ..
            }
        ),
        "{asked:?}"
    );
    answer(rec, "c1-q2", Pick::Line(1), false).await;
    rec.next().await;
    answer(rec, "c1-q2", Pick::Line(RTT_Q2_LINE), true).await;

    // c1-q3, a complete question: wrong, then right.
    let asked = rec.ask(ClientMsg::NextQuestion).await;
    let pick = Pick::Option(shown_at(&asked, RTT_Q3_WRONG));
    answer(rec, "c1-q3", pick, false).await;
    let again = rec.next().await;
    let pick = Pick::Option(shown_at(&again, RTT_Q3_RIGHT));
    answer(rec, "c1-q3", pick, true).await;
}

/// Answers the question asked now and checks the result's `right`.
async fn answer(rec: &mut Recorder, id: &str, pick: Pick, expect_right: bool) {
    let result = rec
        .ask(ClientMsg::AnswerQuestion {
            question: qid(id),
            pick,
        })
        .await;
    match result {
        ServerMsg::QuestionResult { right, .. } => assert_eq!(right, expect_right, "{id}"),
        other => panic!("expected a QuestionResult for {id}, got {other:?}"),
    }
}

/// Joins with the cookie (a guest without one) in English, and wraps the
/// connection in a recorder. Also returns the player's id and the
/// progress snapshot it got after the `Welcome`.
pub async fn studier(
    addr: std::net::SocketAddr,
    cookie: Option<&str>,
) -> (Recorder, PlayerId, Option<ProgressView>) {
    let player = join(addr, cookie, Lang::En).await;
    (Recorder::new(player.client), player.id, player.progress)
}

pub fn refused(reason: StudyRefusal) -> ServerMsg {
    ServerMsg::StudyRefused { reason }
}

pub fn start(master: &str, chapter: u8) -> ClientMsg {
    ClientMsg::StartChapter {
        master: m(master),
        chapter,
    }
}

/// The router with the catalog, to send HTTP requests to without a
/// socket. Its receipts key is the same as a server's on the same
/// database: both read it from `server_keys`.
pub fn study_router(pool: &PgPool, catalog: Arc<Catalog>) -> axum::Router {
    app_with_content(study_settings(), Some(pool.clone()), Some(catalog))
}

/// Starts the real server like [`spawn_study_server`], and also returns
/// its router, so an HTTP request sent with [`claim`] reaches the same
/// state (rooms, seats) as the server's WebSocket connections.
pub async fn spawn_study_app(pool: &PgPool, catalog: Arc<Catalog>) -> (SocketAddr, axum::Router) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let app = app_with_content(
        study_settings(),
        Some(super::server_pool(pool)),
        Some(catalog),
    );
    // Book ch. 16 (shared state): a clone of the router shares its state,
    // which is behind `Arc`s.
    let served = app.clone();
    tokio::spawn(async move {
        axum::serve(listener, served).await.unwrap();
    });
    (addr, app)
}

/// `POST /me/progress/claim` with `body`, the cookie and the `Origin`, if
/// any. Returns the status and the body.
pub async fn claim(
    app: &axum::Router,
    cookie: Option<&str>,
    origin: Option<&str>,
    body: &str,
) -> (axum::http::StatusCode, String) {
    use axum::body::Body;
    use axum::http::{Request, header};
    use tower::ServiceExt;

    let mut request =
        Request::post("/me/progress/claim").header(header::CONTENT_TYPE, "application/json");
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    if let Some(origin) = origin {
        request = request.header(header::ORIGIN, origin);
    }
    let request = request.body(Body::from(body.to_string())).unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

/// Plays chapter 1 of `round-trip-time` as a new guest and returns the
/// receipt its `ChapterDone` carries.
pub async fn guest_receipt(addr: SocketAddr) -> lambdaria_shared::study::Receipt {
    let (mut rec, ..) = studier(addr, None).await;
    match play_rtt_chapter_1(&mut rec).await {
        ServerMsg::ChapterDone {
            receipt: Some(receipt),
            ..
        } => receipt,
        other => panic!("expected a ChapterDone with a receipt, got {other:?}"),
    }
}
