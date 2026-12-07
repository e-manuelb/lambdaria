//! A local smoke test of the study protocol (M3 Task 10, ADR 030): signs
//! in with the dev login, plays one chapter end to end over the WebSocket
//! with one wrong answer to every slot and question on the way, and
//! records every frame in and out.
//!
//! It plays like QA would: it reads the right answers from a local
//! checkout of `lambdaria-quiz` (`--quiz`), never from the server, and
//! then checks the capture: no right line, filled line or answer field in
//! any frame before the right answer it belongs to.
//!
//! With `--flow receipts` it smokes the guest receipts instead (M3
//! Task 11, ADR 031): a guest plays the chapter and keeps the receipt of
//! its `ChapterDone`; a new guest connection sends it back
//! (`GuestProgress`) and must see the chapter in `Progress`; then a new
//! dev-login account claims it twice (`POST /me/progress/claim`, with the
//! client's `Origin`), and an account connection must show the chapter.
//! MACs are cut to their first 8 hex digits in the capture.
//!
//! ```text
//! # a server built with `--features dev-login`, `LAMBDARIA_LOGIN_ALLOWLIST='*'`,
//! # and a content version imported with the quiz:
//! cargo run -p lambdaria-server --example study_smoke -- \
//!     --addr 127.0.0.1:8080 --quiz <lambdaria-quiz> --out capture.txt \
//!     [--master how-the-internet-works] [--chapter 1] \
//!     [--flow receipts --origin <LAMBDARIA_CLIENT_ORIGIN>]
//! ```
//!
//! The capture holds real quiz text: keep it out of the repository and of
//! any public place (ADR 004).

use std::path::PathBuf;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use lambdaria_content::quiz::{self, QuestionKind, QuizMaster};
use lambdaria_shared::account::TERMS_VERSION;
use lambdaria_shared::content::{Lang, MasterId, SlotId};
use lambdaria_shared::protocol::{
    ClientMsg, Pick, QuestionView, Receipt, ServerMsg, SlotView, decode, encode,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;
type Error = Box<dyn std::error::Error>;

/// Below the study limit of 5 messages a second (ADR 030).
const PACE: Duration = Duration::from_millis(300);

struct Args {
    addr: String,
    quiz: PathBuf,
    out: PathBuf,
    master: String,
    chapter: u8,
    /// `study` (the default) or `receipts`.
    flow: String,
    /// The client origin the claim is sent from (`--flow receipts`).
    origin: String,
}

fn parse_args() -> Result<Args, Error> {
    let mut args = Args {
        addr: "127.0.0.1:8080".to_string(),
        quiz: PathBuf::new(),
        out: PathBuf::from("study-smoke.txt"),
        master: "how-the-internet-works".to_string(),
        chapter: 1,
        flow: "study".to_string(),
        origin: String::new(),
    };
    let list: Vec<String> = std::env::args().skip(1).collect();
    for pair in list.chunks(2) {
        let [flag, value] = pair else {
            return Err("every flag needs a value".into());
        };
        match flag.as_str() {
            "--addr" => args.addr = value.clone(),
            "--quiz" => args.quiz = PathBuf::from(value),
            "--out" => args.out = PathBuf::from(value),
            "--master" => args.master = value.clone(),
            "--chapter" => args.chapter = value.parse()?,
            "--flow" => args.flow = value.clone(),
            "--origin" => args.origin = value.clone(),
            other => return Err(format!("unknown flag {other}").into()),
        }
    }
    if args.quiz.as_os_str().is_empty() {
        return Err("--quiz <lambdaria-quiz checkout> is required".into());
    }
    Ok(args)
}

/// One plain HTTP/1.1 request; returns the status line and the headers.
async fn http(addr: &str, request: String) -> Result<String, Error> {
    Ok(http_full(addr, request).await?.0)
}

/// One plain HTTP/1.1 request; returns the head (status line and headers)
/// and the body.
async fn http_full(addr: &str, request: String) -> Result<(String, String), Error> {
    let mut stream = TcpStream::connect(addr).await?;
    stream.write_all(request.as_bytes()).await?;
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).await?;
    let text = String::from_utf8_lossy(&answer).to_string();
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
    Ok((head.to_string(), body.to_string()))
}

/// Signs in the fake user `login` and finishes its profile as `name`;
/// returns the session cookie (`name=value`).
async fn dev_login(addr: &str, login: &str, name: &str) -> Result<String, Error> {
    let head = http(
        addr,
        format!(
            "GET /auth/dev?login={login} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
        ),
    )
    .await?;
    let cookie = head
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("set-cookie")
                .then(|| value.trim().split(';').next().unwrap_or_default().to_string())
        })
        .ok_or("no Set-Cookie from /auth/dev: is the server built with dev-login and the allowlist set?")?;
    let body = format!(
        r#"{{"name":"{name}","lang":"en","track":"java","accept_terms":"{TERMS_VERSION}"}}"#
    );
    let head = http(
        addr,
        format!(
            "POST /me/profile HTTP/1.1\r\nHost: {addr}\r\nCookie: {cookie}\r\n\
             Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        ),
    )
    .await?;
    println!("profile: {}", head.lines().next().unwrap_or_default());
    Ok(cookie)
}

/// The WebSocket and every frame through it.
struct Recorder {
    socket: Socket,
    frames: Vec<String>,
}

impl Recorder {
    async fn send(&mut self, msg: ClientMsg) -> Result<(), Error> {
        tokio::time::sleep(PACE).await;
        let text = encode(&msg);
        self.frames.push(format!("> {text}"));
        self.socket.send(Message::text(text)).await?;
        Ok(())
    }

    /// The next frame that `wanted` accepts; every frame is recorded.
    async fn until(&mut self, wanted: impl Fn(&ServerMsg) -> bool) -> Result<ServerMsg, Error> {
        loop {
            let frame = tokio::time::timeout(Duration::from_secs(5), self.socket.next())
                .await?
                .ok_or("the server closed the connection")??;
            let Message::Text(text) = frame else {
                continue;
            };
            self.frames.push(format!("< {text}"));
            let msg: ServerMsg = decode(&text).map_err(|e| e.to_string())?;
            if let ServerMsg::StudyRefused { reason } = msg {
                return Err(format!("refused: {reason:?}").into());
            }
            if wanted(&msg) {
                return Ok(msg);
            }
        }
    }

    async fn study(&mut self, msg: ClientMsg) -> Result<ServerMsg, Error> {
        self.send(msg).await?;
        self.until(is_study).await
    }
}

fn is_study(msg: &ServerMsg) -> bool {
    matches!(
        msg,
        ServerMsg::ChapterStarted { .. }
            | ServerMsg::SlotOpened { .. }
            | ServerMsg::SlotResult { .. }
            | ServerMsg::QuestionAsked { .. }
            | ServerMsg::QuestionResult { .. }
            | ServerMsg::ChapterDone { .. }
    )
}

/// The right pick and a wrong one for the slot `id`.
fn slot_picks(master: &QuizMaster, id: &SlotId, view: &SlotView) -> Result<(Pick, Pick), Error> {
    if let Some(trap) = master.traps.iter().find(|trap| trap.slot == id.as_str()) {
        let wrong = if trap.line == 1 { 2 } else { 1 };
        return Ok((Pick::Line(trap.line), Pick::Line(wrong)));
    }
    let incident = master
        .incidents
        .iter()
        .find(|incident| incident.slot == id.as_str())
        .ok_or("slot not in the quiz")?;
    let SlotView::Incident { options, .. } = view else {
        return Err("an incident slot opened as a trap".into());
    };
    let wrong = (0..options.len() as u8)
        .find(|&i| i != incident.answer)
        .ok_or("an incident with one option")?;
    Ok((Pick::Option(incident.answer), Pick::Option(wrong)))
}

/// The right pick and a wrong one for a question as asked now.
fn question_picks(
    master: &QuizMaster,
    id: &str,
    view: &QuestionView,
) -> Result<(Pick, Pick), Error> {
    let question = master
        .questions
        .iter()
        .find(|question| question.id.as_str() == id)
        .ok_or("question not in the quiz")?;
    let texts = master
        .texts
        .get(&Lang::En)
        .or_else(|| master.texts.get(&Lang::Pt))
        .ok_or("no quiz text")?;
    let text = texts.data.questions.get(id).ok_or("no question text")?;
    match (question.kind, view) {
        (QuestionKind::Bug { line }, _) => {
            let wrong = if line == 1 { 2 } else { 1 };
            Ok((Pick::Line(line), Pick::Line(wrong)))
        }
        (
            QuestionKind::Choice { answer } | QuestionKind::Complete { answer },
            QuestionView::Choice { options, .. } | QuestionView::Complete { options, .. },
        ) => {
            let right_text = &text.options[usize::from(answer)];
            let at = options
                .iter()
                .position(|option| option == right_text)
                .ok_or("the right option is not shown")?;
            let wrong = (0..options.len()).find(|&i| i != at).ok_or("one option")?;
            Ok((Pick::Option(at as u8), Pick::Option(wrong as u8)))
        }
        _ => Err("question kind and view do not match".into()),
    }
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let args = parse_args()?;
    let quiz =
        quiz::load_tree(&args.quiz).map_err(|errors| format!("{} quiz errors", errors.len()))?;
    let quiz_master = quiz
        .masters
        .iter()
        .find(|master| master.master.as_str() == args.master)
        .ok_or("master not in the quiz")?;

    if args.flow == "receipts" {
        return receipts_flow(&args, quiz_master).await;
    }

    let cookie = dev_login(&args.addr, "smoke-study", "SmokeStudy").await?;
    let mut rec = connect(&args.addr, Some(&cookie)).await?;
    let result = play(&mut rec, &args, quiz_master, true).await.map(|_| ());
    let check = check_capture(&rec.frames, quiz_master);
    let mut capture = rec.frames.join("\n");
    capture.push_str("\n\n# answer-key check\n");
    match &check {
        Ok(lines) => capture.push_str(&lines.join("\n")),
        Err(error) => capture.push_str(&format!("FAILED: {error}")),
    }
    capture.push('\n');
    std::fs::write(&args.out, capture)?;
    result?;
    for line in check? {
        println!("{line}");
    }
    println!(
        "capture: {} frames in {}",
        rec.frames.len(),
        args.out.display()
    );
    Ok(())
}

/// A WebSocket to the server, with the session cookie if any (a guest
/// without one).
async fn connect(addr: &str, cookie: Option<&str>) -> Result<Recorder, Error> {
    let mut request = format!("ws://{addr}/ws?lang=en").into_client_request()?;
    if let Some(cookie) = cookie {
        request.headers_mut().insert("cookie", cookie.parse()?);
    }
    let (socket, _) = connect_async(request).await?;
    Ok(Recorder {
        socket,
        frames: Vec::new(),
    })
}

/// Plays the chapter: every slot (wrong, then right), every question
/// (wrong, then right), finish. Returns the `ChapterDone`. An account
/// gets a `Progress` after `Welcome` and after `ChapterDone`; a guest
/// gets neither.
async fn play(
    rec: &mut Recorder,
    args: &Args,
    master: &QuizMaster,
    account: bool,
) -> Result<ServerMsg, Error> {
    if account {
        let first = rec
            .until(|msg| matches!(msg, ServerMsg::Progress { .. }))
            .await?;
        println!("joined; progress before: {first:?}");
    } else {
        rec.until(|msg| matches!(msg, ServerMsg::Welcome { .. }))
            .await?;
        println!("joined as a guest");
    }
    let started = rec
        .study(ClientMsg::StartChapter {
            master: MasterId::new(args.master.clone())?,
            chapter: args.chapter,
        })
        .await?;
    let ServerMsg::ChapterStarted {
        slots, questions, ..
    } = started
    else {
        return Err(format!("expected ChapterStarted, got {started:?}").into());
    };
    println!("started: {} slots, {questions} questions", slots.len());
    for slot in slots {
        let opened = rec
            .study(ClientMsg::OpenSlot { slot: slot.clone() })
            .await?;
        let ServerMsg::SlotOpened { view, .. } = &opened else {
            return Err(format!("expected SlotOpened, got {opened:?}").into());
        };
        let (right, wrong) = slot_picks(master, &slot, view)?;
        for (pick, expect) in [(wrong, false), (right, true)] {
            let result = rec
                .study(ClientMsg::AnswerSlot {
                    slot: slot.clone(),
                    pick,
                })
                .await?;
            match result {
                ServerMsg::SlotResult { right, .. } if right == expect => {}
                other => return Err(format!("unexpected {other:?}").into()),
            }
        }
        println!("slot {slot}: wrong, then right");
    }
    for _ in 0..questions {
        let mut asked = rec.study(ClientMsg::NextQuestion).await?;
        for expect in [false, true] {
            let ServerMsg::QuestionAsked { id, view, .. } = &asked else {
                return Err(format!("expected QuestionAsked, got {asked:?}").into());
            };
            let id = id.clone();
            let (right, wrong) = question_picks(master, id.as_str(), view)?;
            let pick = if expect { right } else { wrong };
            let result = rec
                .study(ClientMsg::AnswerQuestion {
                    question: id.clone(),
                    pick,
                })
                .await?;
            match result {
                ServerMsg::QuestionResult { right, .. } if right == expect => {}
                other => return Err(format!("unexpected {other:?}").into()),
            }
            if !expect {
                // A wrong answer brings the same question again.
                asked = rec.until(is_study).await?;
            }
            println!("question {id}: {}", if expect { "right" } else { "wrong" });
        }
    }
    let done = rec.study(ClientMsg::FinishChapter).await?;
    println!("finished: {}", cut_macs(&format!("{done:?}")));
    if account {
        let progress = rec
            .until(|msg| matches!(msg, ServerMsg::Progress { .. }))
            .await?;
        println!("progress after: {progress:?}");
    }
    Ok(done)
}

/// `--flow receipts`: guest play, receipts back on a new connection, then
/// the claim on a new account, twice. Writes the capture with the MACs
/// cut, and fails on the first step that does not hold.
async fn receipts_flow(args: &Args, master: &QuizMaster) -> Result<(), Error> {
    if args.origin.is_empty() {
        return Err("--flow receipts needs --origin <LAMBDARIA_CLIENT_ORIGIN>".into());
    }
    let mut capture: Vec<String> = Vec::new();
    let result = receipts_steps(args, master, &mut capture).await;
    if let Err(error) = &result {
        capture.push(format!("FAILED: {error}"));
    }
    let mut text = cut_macs(&capture.join("\n"));
    text.push('\n');
    std::fs::write(&args.out, text)?;
    println!("capture: {}", args.out.display());
    result
}

async fn receipts_steps(
    args: &Args,
    master: &QuizMaster,
    capture: &mut Vec<String>,
) -> Result<(), Error> {
    let chapter_of = |progress: &ServerMsg| match progress {
        ServerMsg::Progress { progress } => progress
            .progress
            .chapters
            .get(&MasterId::new(args.master.clone()).ok()?)
            .copied(),
        _ => None,
    };

    // 1. A guest plays the chapter and keeps the receipt.
    capture.push("# 1. guest plays the chapter".to_string());
    let mut guest = connect(&args.addr, None).await?;
    let done = play(&mut guest, args, master, false).await;
    capture.append(&mut guest.frames);
    let receipt: Receipt = match done? {
        ServerMsg::ChapterDone {
            receipt: Some(receipt),
            ..
        } => receipt,
        other => return Err(format!("no receipt in {other:?}").into()),
    };
    drop(guest);

    // 2. A new guest connection sends it back.
    capture.push("\n# 2. new guest connection sends the receipt back".to_string());
    let mut back = connect(&args.addr, None).await?;
    back.until(|msg| matches!(msg, ServerMsg::Welcome { .. }))
        .await?;
    back.send(ClientMsg::GuestProgress {
        receipts: vec![receipt.clone()],
    })
    .await?;
    let restored = back
        .until(|msg| matches!(msg, ServerMsg::Progress { .. }))
        .await?;
    capture.append(&mut back.frames);
    let restored = chapter_of(&restored).ok_or("the chapter is not in the guest's Progress")?;
    capture.push(format!("=> guest progress restored: {restored:?}"));
    drop(back);

    // 3. A new account claims it, twice.
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs()
        % 100_000;
    let login = format!("smoke-receipts-{stamp}");
    capture.push(format!(
        "\n# 3. dev login as {login}, then the claim, twice"
    ));
    let cookie = dev_login(&args.addr, &login, &format!("Receipts{stamp}")).await?;
    let body = serde_json::json!({ "receipts": [receipt] }).to_string();
    for attempt in ["first", "second"] {
        let request = format!(
            "POST /me/progress/claim HTTP/1.1\r\nHost: {addr}\r\nCookie: <session>\r\n\
             Origin: {origin}\r\nContent-Type: application/json\r\nContent-Length: {len}\r\n\
             Connection: close\r\n\r\n{body}",
            addr = args.addr,
            origin = args.origin,
            len = body.len(),
        );
        capture.push(format!("> ({attempt} claim)\n{request}"));
        let (head, answer) = http_full(&args.addr, request.replace("<session>", &cookie)).await?;
        let status = head.lines().next().unwrap_or_default().to_string();
        capture.push(format!("< {status}\n{answer}"));
        println!("{attempt} claim: {status} {answer}");
        if !status.contains(" 200 ") || !answer.contains("\"merged\":1") {
            return Err(format!("{attempt} claim: {status} {answer}").into());
        }
    }

    // 4. The account shows the chapter.
    capture.push("\n# 4. account connection".to_string());
    let mut account = connect(&args.addr, Some(&cookie)).await?;
    let progress = account
        .until(|msg| matches!(msg, ServerMsg::Progress { .. }))
        .await?;
    capture.append(&mut account.frames);
    let claimed = chapter_of(&progress).ok_or("the chapter is not in the account's Progress")?;
    capture.push(format!("=> account progress: {claimed:?}"));
    println!("account progress: {claimed:?}");
    Ok(())
}

/// `text` with every `"mac":"<hex>"` cut to its first 8 digits.
fn cut_macs(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    // Both the JSON form and the `Debug` form of a receipt.
    while let Some(at) = ["\"mac\":\"", "mac: \""]
        .iter()
        .filter_map(|needle| rest.find(needle).map(|at| (at, needle.len())))
        .min()
    {
        let (at, len) = at;
        let start = at + len;
        out.push_str(&rest[..start]);
        let hex_len = rest[start..]
            .find(|c: char| !c.is_ascii_hexdigit())
            .unwrap_or(rest.len() - start);
        let keep = hex_len.min(8);
        out.push_str(&rest[start..start + keep]);
        if hex_len > keep {
            out.push_str("...");
        }
        rest = &rest[start + hex_len..];
    }
    out.push_str(rest);
    out
}

/// Checks the capture: before the right answer to a slot or question, no
/// server frame carries its key (a trap's line, a filled line), and no
/// frame ever has an answer field. Returns the report lines.
fn check_capture(frames: &[String], master: &QuizMaster) -> Result<Vec<String>, Error> {
    let received: Vec<(usize, ServerMsg, &str)> = frames
        .iter()
        .enumerate()
        .filter_map(|(i, frame)| {
            let text = frame.strip_prefix("< ")?;
            Some((i, decode::<ServerMsg>(text).ok()?, text))
        })
        .collect();
    let mut report = Vec::new();
    for (_, msg, text) in &received {
        // Study frames only: a room's name has a `key` of its own.
        let fields: &[&str] = if is_study(msg) {
            &["\"answer\"", "\"key\""]
        } else {
            &[]
        };
        for field in fields {
            if text.contains(field) {
                return Err(format!("{field} in a frame: {text}").into());
            }
        }
        match msg {
            ServerMsg::SlotResult { right, line, .. } if line.is_some() && !right => {
                return Err(format!("a line in a wrong slot result: {text}").into());
            }
            ServerMsg::QuestionResult { right, filled, .. } if filled.is_some() && !right => {
                return Err(format!("a filled line in a wrong result: {text}").into());
            }
            _ => {}
        }
    }
    report.push("no study frame has an answer or key field".to_string());
    report.push("lines and filled lines only in right results".to_string());
    for trap in &master.traps {
        let solved = received.iter().find(|(_, msg, _)| {
            matches!(msg, ServerMsg::SlotResult { slot, right: true, .. } if slot.as_str() == trap.slot)
        });
        let Some((at, _, _)) = solved else { continue };
        let needle = format!("\"line\":{}", trap.line);
        if received
            .iter()
            .any(|(i, _, text)| i < at && text.contains(&needle))
        {
            return Err(format!("trap {}'s line before it was solved", trap.slot).into());
        }
        report.push(format!(
            "trap {}: its line only in the right result",
            trap.slot
        ));
    }
    for (at, msg, _) in &received {
        let ServerMsg::QuestionResult {
            id,
            right: true,
            filled: Some(filled),
            ..
        } = msg
        else {
            continue;
        };
        if received
            .iter()
            .any(|(i, _, text)| i < at && text.contains(filled.trim()))
        {
            return Err(format!("{id}'s filled line before the right answer").into());
        }
        report.push(format!("{id}: filled line only in the right result"));
    }
    for (at, msg, _) in &received {
        if let ServerMsg::QuestionAsked { id, n, .. } = msg {
            let first = received
                .iter()
                .find(|(_, msg, _)| matches!(msg, ServerMsg::QuestionAsked { id: other, .. } if other == id))
                .map(|(i, _, _)| *i);
            if first == Some(*at) {
                report.push(format!(
                    "{id} (question {n}): first sent when asked, frame {at}"
                ));
            }
        }
    }
    Ok(report)
}
