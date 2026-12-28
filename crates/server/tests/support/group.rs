//! Helpers for the group fight tests (M8 Task 7): content with enough
//! questions for four players, and a player that reads every frame and fails
//! if one tells the right answer before the result.
//!
//! Every text here is invented. The words `TMARKER`, `QMARKER`, `OMARKER`
//! and `WMARKER` mark attacks, questions, options and explanations, so a test
//! can look for them in frames and logs. The right option of every question
//! ends with [`RIGHT_WORD`], and [`Isle::attacks`] has the right technique of
//! every attack: the tests know the answers without asking the server.

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use futures_util::StreamExt;
use lambdaria_server::content::store::Catalog;
use lambdaria_server::progress;
use lambdaria_shared::content::BossId;
use lambdaria_shared::group::{EXTRA_PER_PLAYER, MAX_PLAYERS};
use lambdaria_shared::progress::ChapterProgress;
use lambdaria_shared::protocol::{
    BattleState, BossPick, BossView, ClientMsg, GroupId, GroupRefusal, GroupSign, Lang, Pick,
    QuestionId, QuestionView, RoomKind, ServerMsg, decode,
};
use lambdaria_shared::world::Place;
use serde_json::Value;
use sqlx::PgPool;
use tokio_tungstenite::tungstenite::Message;

use super::chat::{FRAME_WAIT, Player, account, join, next_msg, send};
use super::duel::write;
use super::study::m;
use super::world::{
    ARENA_DOOR, JVM_MASTER, island, java_trees, jvm, load, next_own, sail_from_dock, walk_to,
    welcomed,
};

pub const GOLEM: &str = "jvm-golem";
/// The JVM's last boss, for who has beaten the golem: beating it opens the
/// next island, [`NEXT_ISLAND`].
pub const NULL_POINTER: &str = "jvm-null-pointer";
pub const NEXT_ISLAND: &str = "java/spring";

/// The boss of [`LIGHTHOUSE`], as strong as the golem.
pub const FOG_KEEPER: &str = "fog-keeper";

/// An island of these tests, with one master, whose four techniques are the
/// right ones of the four attacks its bosses have.
struct Isle {
    /// The island, as `track/id`.
    key: &'static str,
    /// The master's folder, and its id.
    folder: &'static str,
    master: &'static str,
    /// Each attack with its right technique. A boss may have only the first
    /// ones.
    attacks: [(&'static str, &'static str); 4],
}

/// The first island of the Java track. Sailing there puts an account on that
/// track, so everybody who fights here reads the Java versions.
const JVM: Isle = Isle {
    key: "java/jvm",
    folder: "01-java-code-to-jvm",
    master: JVM_MASTER,
    attacks: [
        ("cold-start", "warm-up-before-ready"),
        ("full-queue", "drain-the-queue"),
        ("lost-page", "keep-a-copy"),
        ("slow-lamp", "trim-the-wick"),
    ],
};

/// The first island of the core. The core is no track, so everybody keeps
/// their own: only on such an island can a group have players of several.
const LIGHTHOUSE: Isle = Isle {
    key: "core/lighthouse",
    folder: "01-keep-the-light-on",
    master: "keep-the-light-on",
    attacks: [
        ("dark-lens", "polish-the-glass"),
        ("thick-fog", "sound-the-horn"),
        ("high-tide", "raise-the-dock"),
        ("torn-chart", "draw-it-again"),
    ],
};

/// A boss's own questions. The JVM's last boss has the first one only.
const PHASE2: [&str; 2] = ["p2-1", "p2-2"];
/// How the right option of every question ends.
const RIGHT_WORD: &str = "alpha";
/// Questions of a master's only chapter: what a full group needs.
const QUESTIONS: usize = EXTRA_PER_PLAYER * (MAX_PLAYERS - 1);
/// In the options that only players of the Rust track read.
pub const RUST_WORD: &str = "rusty";

/// The words that must not reach a log.
pub const MARKERS: [&str; 4] = ["TMARKER", "QMARKER", "OMARKER", "WMARKER"];

/// The four options of the question `id`, with the right one at `answer`.
fn options(id: &str, extra: &str, answer: usize) -> String {
    let words = [RIGHT_WORD, "bravo", "charlie", "delta"];
    let options: Vec<String> = (0..words.len())
        .map(|place| {
            let word = words[(place + words.len() - answer) % words.len()];
            format!("\"OMARKER {id} {extra}{word}\"")
        })
        .collect();
    format!("[{}]", options.join(", "))
}

/// Writes the question `id` into the file with the keys (`meta`) and the one
/// with the texts. Players of the Rust track read other options, with the
/// right one in another place.
fn question(meta: &mut String, text: &mut String, table: &str, id: &str) {
    let chapter = if table == "questions" {
        "chapter = 1\n"
    } else {
        ""
    };
    meta.push_str(&format!(
        "\n[[{table}]]\nid = \"{id}\"\n{chapter}type = \"choice\"\nanswer = 0\ntag = \"neutral\"\n"
    ));
    text.push_str(&format!(
        "\n[{table}.{id}]\nq = \"QMARKER of {id}?\"\noptions = {}\nwhy = \"WMARKER of {id}.\"\n",
        options(id, "", 0)
    ));
    meta.push_str(&format!(
        "\n[[{table}.variants]]\ntrack = \"rust\"\nanswer = 2\ntag = \"rust\"\n"
    ));
    text.push_str(&format!(
        "\n[{table}.{id}.variants.rust]\nq = \"QMARKER of {id}, in Rust?\"\noptions = {}\n\
         why = \"WMARKER of {id}, in Rust.\"\n",
        options(id, &format!("{RUST_WORD} "), 2)
    ));
}

/// What a boss says as the fight starts, the one text here that is not the
/// same in both languages.
pub const START_EN: &str = "We start.";
pub const START_PT: &str = "Vamos lá.";

/// Writes a boss of `isle`, with its first `attacks` and the first `phase2`
/// of [`PHASE2`].
fn write_boss(quiz: &Path, isle: &Isle, id: &str, after: &[&str], attacks: usize, phase2: usize) {
    let mut meta = format!(
        "id = \"{id}\"\nisland = \"{}\"\nrequires = [\"{}\"]\nrequires_bosses = {after:?}\n",
        isle.key, isle.master
    );
    let mut text = format!(
        "name = \"The {id}\"\n\n[lines]\nstart = \"{START_EN}\"\nphase2 = \"Now answer.\"\n\
         defeat = \"I lost.\"\nvictory = \"I won.\"\nlocked = \"Learn first.\"\n"
    );
    for (attack, right) in &isle.attacks[..attacks] {
        meta.push_str(&format!(
            "\n[[attacks]]\nid = \"{attack}\"\nformat = \"log\"\nright = \"{right}\"\n"
        ));
        text.push_str(&format!(
            "\n[attacks.{attack}]\nname = \"Attack {attack}\"\ntitle = \"TMARKER title\"\n\
             text = \"TMARKER of {attack}\"\nwhy = \"WMARKER of {attack}.\"\n"
        ));
    }
    for item in &PHASE2[..phase2] {
        question(&mut meta, &mut text, "phase2", item);
    }
    let folder = quiz.join("bosses").join(id);
    write(&folder.join("meta.toml"), &meta);
    // Almost the same text in both languages: most of these tests read
    // English.
    write(&folder.join("en.toml"), &text);
    write(&folder.join("pt.toml"), &text.replace(START_EN, START_PT));
}

/// Writes the master of `isle`: a lesson of one chapter that teaches its
/// techniques, and the questions of that chapter.
fn write_master(content: &Path, quiz: &Path, isle: &Isle) {
    let folder = Path::new(isle.key).join(isle.folder);
    let techniques = isle.attacks.map(|(_, right)| right);
    write(
        &content.join(&folder).join("meta.toml"),
        &format!(
            "id = \"{}\"\norder = 1\ntechniques = {techniques:?}\n\n\
             [[chapters]]\nindex = 1\n\n\
             [[chapters.files]]\nname = \"idea.md\"\nrole = \"idea\"\nlang = \"md\"\n",
            isle.master
        ),
    );
    let mut lesson = "+++\ntitle = \"An invented lesson\"\nnpc = \"Builder Jo\"\n\
                      hello = [\"Welcome.\"]\nafter = \"Well done.\"\n"
        .to_string();
    for technique in techniques {
        lesson.push_str(&format!(
            "\n[techniques.{technique}]\nname = \"Do {technique}\"\ndesc = \"An invented move.\"\n"
        ));
    }
    lesson.push_str("+++\n\n# Idea\n\n- Read this.\n\n## idea.md\n\n```md\nOne idea.\n```\n");
    for file in ["en.md", "pt.md"] {
        write(&content.join(&folder).join(file), &lesson);
    }

    let mut meta = format!("master = \"{}\"\n", isle.master);
    let mut text = String::new();
    for n in 1..=QUESTIONS {
        question(&mut meta, &mut text, "questions", &format!("c1-q{n}"));
    }
    write(&quiz.join(&folder).join("meta.toml"), &meta);
    for file in ["en.toml", "pt.toml"] {
        write(&quiz.join(&folder).join(file), &text);
    }
}

/// Puts [`LIGHTHOUSE`] before the other islands of the core. As the first
/// one it is open to everybody: no test has to store a victory over another
/// island's boss, which would be among those it counts.
fn write_lighthouse(content: &Path) {
    let core = content.join("core");
    // The importer wants the orders of a track to be 1, 2, 3...
    for (id, order, boss) in [
        ("lighthouse", 1, FOG_KEEPER),
        ("networking", 2, "lag-wraith"),
        ("algorithms", 3, "sort-golem"),
    ] {
        write(
            &core.join(id).join("island.toml"),
            &format!("id = \"{id}\"\norder = {order}\nbosses = [\"{boss}\"]\n"),
        );
    }
    for (file, name) in [("en.toml", "Lighthouse"), ("pt.toml", "Farol")] {
        write(
            &core.join("lighthouse").join(file),
            &format!("name = \"{name}\"\nintro = \"Invented, for the group fights.\"\n"),
        );
    }
}

/// The Java fixtures with other bosses and questions on the JVM island, and
/// one more island in the core, [`LIGHTHOUSE`]. The golem and the fog keeper
/// have 4 attacks and 2 questions, the JVM's last boss one of each, and each
/// island's master lends up to 9 more. Every question has a Rust version.
pub async fn group_catalog(pool: &PgPool) -> Arc<Catalog> {
    let (content, quiz) = java_trees();
    write_lighthouse(&content);
    for isle in [&JVM, &LIGHTHOUSE] {
        write_master(&content, &quiz, isle);
    }
    write_boss(&quiz, &JVM, GOLEM, &[], 4, 2);
    write_boss(&quiz, &JVM, NULL_POINTER, &[GOLEM], 1, 1);
    write_boss(&quiz, &LIGHTHOUSE, FOG_KEEPER, &[], 4, 2);
    load(pool, &content, &quiz).await
}

/// From the plaza to the JVM arena. Returns the signs shown on arrival.
pub async fn into_arena(player: &mut Player) -> Vec<GroupSign> {
    into_arena_of(player, jvm()).await
}

/// From the plaza to the arena of the island `to`. The JVM's map and the
/// generic one, which is every other island's, have the boat and the arena
/// door on the same tiles.
async fn into_arena_of(player: &mut Player, to: Place) -> Vec<GroupSign> {
    sail_from_dock(player, to).await;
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

pub fn boss(id: &str) -> BossId {
    BossId::new(id).unwrap()
}

/// Every choice of `view`, as a player picks it, with its text.
fn choices(view: &BossView) -> Vec<(BossPick, String)> {
    match view {
        BossView::Attack { options, .. } => options
            .iter()
            .map(|id| (BossPick::Technique(id.clone()), id.to_string()))
            .collect(),
        BossView::Question {
            view: QuestionView::Choice { options, .. },
            ..
        } => (0u8..)
            .zip(options)
            .map(|(place, text)| (BossPick::Answer(Pick::Option(place)), text.clone()))
            .collect(),
        BossView::Question { .. } => panic!("these fixtures have choices only, got {view:?}"),
    }
}

/// Whether the choice with this `text` is the right one of `view`.
fn is_right(view: &BossView, text: &str) -> bool {
    match view {
        BossView::Attack { id, .. } => [JVM, LIGHTHOUSE]
            .iter()
            .any(|isle| isle.attacks.contains(&(id.as_str(), text))),
        BossView::Question { .. } => text.ends_with(RIGHT_WORD),
    }
}

/// The right pick of `view`, or a wrong one.
pub fn pick(view: &BossView, right: bool) -> BossPick {
    choices(view)
        .into_iter()
        .find(|(_, text)| is_right(view, text) == right)
        .expect("every item has a right and a wrong choice")
        .0
}

/// Where the right choice of `view` is shown.
pub fn right_place(view: &BossView) -> usize {
    choices(view)
        .iter()
        .position(|(_, text)| is_right(view, text))
        .expect("the right choice is shown")
}

/// Every key a `GroupTurn` may have, at any depth.
const TURN_KEYS: [&str; 25] = [
    "v", "msg", "type", "turn", "target", "seconds", "view", "n", "of", "phase", "can_help",
    "kind", "id", "format", "name", "title", "text", "options", "ticket", "q", "snippet", "lang",
    "severity", "body", "lender",
];

/// Calls `found` with every key of `value`, at any depth.
fn keys(value: &Value, found: &mut impl FnMut(&str)) {
    match value {
        Value::Object(fields) => {
            for (key, value) in fields {
                found(key);
                keys(value, found);
            }
        }
        Value::Array(items) => {
            for value in items {
                keys(value, found);
            }
        }
        _ => {}
    }
}

/// How `frame` tells the right answer, or `None` if it does not. `asked` is
/// the item being played: until its result, nobody may know. A `GroupResult`
/// may say everything.
pub fn leak(asked: Option<&BossView>, frame: &str) -> Option<String> {
    let msg: ServerMsg = decode(frame).unwrap();
    if let ServerMsg::GroupResult { .. } = msg {
        return None;
    }
    if frame.contains("WMARKER") {
        return Some("the explanation".to_string());
    }
    if let ServerMsg::GroupTurn { view, .. } = &msg {
        // No field that the protocol does not have: decoding drops those.
        let mut unknown = None;
        keys(&serde_json::from_str(frame).unwrap(), &mut |key: &str| {
            if !TURN_KEYS.contains(&key) {
                unknown = Some(format!("the field {key}"));
            }
        });
        // Nothing sets a choice apart: each text is there once.
        let apart = choices(view)
            .into_iter()
            .find(|(_, text)| frame.matches(&format!("\"{text}\"")).count() != 1)
            .map(|(_, text)| format!("{text} is not shown once"));
        return unknown.or(apart);
    }
    let asked = asked?;
    if let ServerMsg::GroupHelped { removed, .. } = &msg {
        return (*removed == pick(asked, true)).then(|| "a help took the right one".to_string());
    }
    choices(asked)
        .into_iter()
        .find(|(_, text)| is_right(asked, text) && frame.contains(text.as_str()))
        .map(|(_, text)| format!("{text} outside the turn"))
}

/// One player of a group fight. [`Raider::next`] checks every frame with
/// [`leak`], so no test here can miss one.
pub struct Raider {
    /// `None` for a guest.
    pub account: Option<i64>,
    pub player: Player,
    /// The item being played, until its result.
    asked: Option<BossView>,
}

impl Raider {
    /// An account that may fight the golem, inside the JVM arena, in the
    /// rooms in English. The sail there made it a Java player, whatever its
    /// track was: for another one, see [`Raider::join_core`].
    pub async fn join(addr: SocketAddr, pool: &PgPool, name: &str) -> Raider {
        Raider::join_in(Lang::En, addr, pool, name).await
    }

    /// [`Raider::join`] in the rooms in `lang`.
    pub async fn join_in(lang: Lang, addr: SocketAddr, pool: &PgPool, name: &str) -> Raider {
        let (id, cookie) = account(pool, name, lang, 0).await;
        Raider::enter(addr, pool, id, &cookie, lang, &JVM).await
    }

    /// An account that studies `track` and may fight the fog keeper, inside
    /// the arena of the core's first island, in the rooms in English. A sail
    /// to the core leaves the track as it is.
    pub async fn join_core(addr: SocketAddr, pool: &PgPool, name: &str, track: &str) -> Raider {
        let (id, cookie) = account(pool, name, Lang::En, 0).await;
        // Before the player connects: the server reads the track then.
        sqlx::query("UPDATE accounts SET track = $2 WHERE id = $1")
            .bind(id)
            .bind(track)
            .execute(pool)
            .await
            .unwrap();
        Raider::enter(addr, pool, id, &cookie, Lang::En, &LIGHTHOUSE).await
    }

    /// The account `id`, signed in with `cookie`, finishes the master of
    /// `isle` and goes into the arena there.
    async fn enter(
        addr: SocketAddr,
        pool: &PgPool,
        id: i64,
        cookie: &str,
        lang: Lang,
        isle: &Isle,
    ) -> Raider {
        let done = ChapterProgress {
            required_done: 1,
            extra_done: false,
        };
        progress::save_chapters(pool, id, &m(isle.master), done, None)
            .await
            .unwrap();
        let mut player = join(addr, Some(cookie), lang).await;
        into_arena_of(&mut player, Place::Island(island(isle.key))).await;
        Raider {
            account: Some(id),
            player,
            asked: None,
        }
    }

    /// A guest who plays the JVM master's chapter, which opens the arena.
    pub async fn guest(addr: SocketAddr) -> Raider {
        let mut player = join(addr, None, Lang::En).await;
        let chapter = ClientMsg::StartChapter {
            master: m(JVM_MASTER),
            chapter: 1,
        };
        send(&mut player, chapter).await;
        let started = next_own(&mut player).await;
        let ServerMsg::ChapterStarted { questions, .. } = started else {
            panic!("expected ChapterStarted, got {started:?}");
        };
        for _ in 0..questions {
            send(&mut player, ClientMsg::NextQuestion).await;
            let asked = next_own(&mut player).await;
            let ServerMsg::QuestionAsked { id, view, .. } = asked else {
                panic!("expected a question, got {asked:?}");
            };
            let question = id.clone();
            let BossPick::Answer(pick) = pick(&BossView::Question { id, view }, true) else {
                panic!("a question has answers");
            };
            send(&mut player, ClientMsg::AnswerQuestion { question, pick }).await;
            let result = next_own(&mut player).await;
            assert!(
                matches!(result, ServerMsg::QuestionResult { right: true, .. }),
                "{result:?}"
            );
        }
        send(&mut player, ClientMsg::FinishChapter).await;
        let done = next_own(&mut player).await;
        assert!(matches!(done, ServerMsg::ChapterDone { .. }), "{done:?}");
        into_arena(&mut player).await;
        Raider {
            account: None,
            player,
            asked: None,
        }
    }

    pub async fn send(&mut self, msg: ClientMsg) {
        send(&mut self.player, msg).await;
    }

    /// The next message about the fight, the progress or a report, skipping
    /// the rest after looking for a leak in it.
    pub async fn next(&mut self) -> ServerMsg {
        loop {
            let frame = tokio::time::timeout(FRAME_WAIT, self.player.client.next())
                .await
                .expect("a frame within FRAME_WAIT");
            let text = match frame {
                Some(Ok(Message::Text(text))) => text.to_string(),
                other => panic!("expected a text frame, got {other:?}"),
            };
            if let Some(leak) = leak(self.asked.as_ref(), &text) {
                panic!("a frame tells the answer, {leak}: {text}");
            }
            let msg: ServerMsg = decode(&text).unwrap();
            match &msg {
                ServerMsg::GroupTurn { view, .. } => self.asked = Some(view.clone()),
                ServerMsg::GroupResult { reveal, .. } => {
                    // What `leak` looked for was the right answer indeed.
                    let asked = self.asked.take().expect("a result follows its turn");
                    assert_eq!(*reveal, pick(&asked, true), "of {asked:?}");
                }
                _ => {}
            }
            if is_fight(&msg) {
                return msg;
            }
        }
    }

    /// Reads up to a message that `wanted` accepts. A refusal on the way
    /// fails the test.
    // Book ch. 13 (closures): `impl Fn` takes any function or closure that
    // looks at a message and says yes or no.
    pub async fn until(&mut self, wanted: impl Fn(&ServerMsg) -> bool) -> ServerMsg {
        loop {
            let msg = self.next().await;
            if wanted(&msg) {
                return msg;
            }
            assert!(!matches!(msg, ServerMsg::GroupRefused { .. }), "{msg:?}");
        }
    }

    /// Why the next refused message was refused.
    pub async fn refusal(&mut self) -> GroupRefusal {
        let refused = self
            .until(|msg| matches!(msg, ServerMsg::GroupRefused { .. }))
            .await;
        match refused {
            ServerMsg::GroupRefused { reason, .. } => reason,
            other => panic!("expected GroupRefused, got {other:?}"),
        }
    }

    /// Sends `msg` and returns why it is refused.
    pub async fn refused(&mut self, msg: ClientMsg) -> GroupRefusal {
        self.send(msg).await;
        self.refusal().await
    }

    /// Reads up to a state of the group with `players` in it, and returns
    /// the battle's.
    pub async fn group_of(&mut self, players: usize) -> Option<BattleState> {
        let wanted = |msg: &ServerMsg| match msg {
            ServerMsg::GroupState { members, .. } => members.len() == players,
            _ => false,
        };
        match self.until(wanted).await {
            ServerMsg::GroupState { state, .. } => state,
            other => panic!("expected GroupState, got {other:?}"),
        }
    }

    /// Reads up to the end of the fight.
    pub async fn over(&mut self) -> ServerMsg {
        self.until(|msg| matches!(msg, ServerMsg::GroupOver { .. }))
            .await
    }

    /// Reads up to the group being a lobby again.
    pub async fn lobby(&mut self) {
        self.until(|msg| matches!(msg, ServerMsg::GroupState { state: None, .. }))
            .await;
    }
}

/// What [`Raider::next`] returns. The arena's signs come from the room, at a
/// time of their own.
fn is_fight(msg: &ServerMsg) -> bool {
    matches!(
        msg,
        ServerMsg::BossStarted { .. }
            | ServerMsg::GroupState { .. }
            | ServerMsg::GroupTurn { .. }
            | ServerMsg::GroupHelped { .. }
            | ServerMsg::GroupResult { .. }
            | ServerMsg::GroupPassed { .. }
            | ServerMsg::GroupCoffeeDrunk { .. }
            | ServerMsg::GroupWaiting { .. }
            | ServerMsg::GroupOver { .. }
            | ServerMsg::GroupRefused { .. }
            | ServerMsg::Progress { .. }
            | ServerMsg::IslandOpened { .. }
            | ServerMsg::QuestionReported
            | ServerMsg::QuestionReportRefused { .. }
    )
}

/// The first one opens a group against `against`, and the others join it.
pub async fn gather(raiders: &mut [Raider], against: &str) -> GroupId {
    let open = ClientMsg::OpenGroup {
        boss: boss(against),
    };
    raiders[0].send(open).await;
    let opened = raiders[0]
        .until(|msg| matches!(msg, ServerMsg::GroupState { .. }))
        .await;
    let ServerMsg::GroupState { group, .. } = opened else {
        panic!("expected GroupState, got {opened:?}");
    };
    for joining in 1..raiders.len() {
        let here = &mut raiders[..=joining];
        here[joining].send(ClientMsg::JoinGroup { group }).await;
        for raider in here {
            raider.group_of(joining + 1).await;
        }
    }
    group
}

/// The first one, who leads, starts the fight. Returns its first state.
pub async fn start(raiders: &mut [Raider]) -> BattleState {
    start_and_listen(raiders).await.0
}

/// [`start`], and what the boss says first.
pub async fn start_and_listen(raiders: &mut [Raider]) -> (BattleState, String) {
    raiders[0].send(ClientMsg::StartGroup).await;
    let mut first = None;
    for raider in raiders {
        let started = raider
            .until(|msg| matches!(msg, ServerMsg::BossStarted { .. }))
            .await;
        if let ServerMsg::BossStarted { state, lines, .. } = started {
            first = Some((state, lines.expect("the boss has lines").start));
        }
    }
    first.expect("somebody is in the group")
}

/// A turn, as everyone read it.
#[derive(Debug)]
pub struct Asked {
    pub turn: u32,
    /// Who must answer, as an index of the players given to [`asked`].
    pub by: usize,
    pub seconds: Option<u32>,
    pub view: BossView,
    /// The master that lent an extra question.
    pub lender: Option<String>,
    /// Whether each player may help.
    pub can_help: Vec<bool>,
}

/// Everyone here reads the next turn, which is the same for all of them.
pub async fn asked(raiders: &mut [Raider]) -> Asked {
    let ids: Vec<_> = raiders.iter().map(|raider| raider.player.id).collect();
    let mut all: Option<Asked> = None;
    for raider in raiders {
        let msg = raider
            .until(|msg| matches!(msg, ServerMsg::GroupTurn { .. }))
            .await;
        let ServerMsg::GroupTurn {
            turn,
            target,
            seconds,
            view,
            can_help,
            lender,
            ..
        } = msg
        else {
            panic!("expected GroupTurn, got {msg:?}");
        };
        let by = ids.iter().position(|id| *id == target);
        let by = by.expect("the target is in the fight");
        match &mut all {
            None => {
                all = Some(Asked {
                    turn,
                    by,
                    seconds,
                    view,
                    lender,
                    can_help: vec![can_help],
                });
            }
            Some(all) => {
                assert_eq!(
                    (turn, by, seconds, &view, &lender),
                    (all.turn, all.by, all.seconds, &all.view, &all.lender)
                );
                all.can_help.push(can_help);
            }
        }
    }
    all.expect("somebody is in the fight")
}

/// The player of the turn answers it, and everyone reads the result.
pub async fn answer(raiders: &mut [Raider], asked: &Asked, right: bool) -> BattleState {
    let turn = asked.turn;
    let pick = pick(&asked.view, right);
    let msg = ClientMsg::GroupAnswer { turn, pick };
    raiders[asked.by].send(msg).await;
    let by = raiders[asked.by].player.id;
    let mut after = None;
    for raider in raiders {
        let result = raider
            .until(|msg| matches!(msg, ServerMsg::GroupResult { .. }))
            .await;
        let ServerMsg::GroupResult {
            turn: ended,
            by: who,
            right: was_right,
            state,
            ..
        } = result
        else {
            panic!("expected GroupResult, got {result:?}");
        };
        assert_eq!((ended, who, was_right), (turn, by, right));
        after = Some(state);
    }
    after.expect("somebody is in the fight")
}

/// Everyone here presses "Continue".
pub async fn read_on(raiders: &mut [Raider], turn: u32) {
    for raider in raiders {
        raider.send(ClientMsg::GroupReady { turn }).await;
    }
}

/// Plays from the next turn to the end. `right` says how each player, by
/// their index, answers. Coffees are drunk when the health is low. Returns
/// the turns.
pub async fn play(raiders: &mut [Raider], right: impl Fn(usize) -> bool) -> Vec<Asked> {
    let mut turns = Vec::new();
    let mut coffees = 0..raiders.len();
    loop {
        let now = asked(raiders).await;
        let state = answer(raiders, &now, right(now.by)).await;
        let turn = now.turn;
        turns.push(now);
        if state.boss_life == 0 || state.hp == 0 {
            return turns;
        }
        // Book ch. 13 (iterators): the range is an iterator, so each player
        // is taken once, and drinks one coffee.
        if state.hp <= 50
            && let Some(thirsty) = coffees.next()
        {
            raiders[thirsty].send(ClientMsg::GroupCoffee).await;
            for raider in &mut *raiders {
                raider
                    .until(|msg| matches!(msg, ServerMsg::GroupCoffeeDrunk { .. }))
                    .await;
            }
        }
        read_on(raiders, turn).await;
    }
}

/// The question a turn asked; `None` for an attack.
pub fn question_of(asked: &Asked) -> Option<&QuestionId> {
    match &asked.view {
        BossView::Question { id, .. } => Some(id),
        BossView::Attack { .. } => None,
    }
}
