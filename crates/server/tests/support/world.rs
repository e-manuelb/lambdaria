//! Helpers for the world tests (M4 Task 7, ADR 040): a plaza with a dock
//! next to the built-in islands and arenas (JVM's and the generic ones of
//! M4 Task 17), the Java fixtures imported,
//! and players that walk, sail and go through doors over the WebSocket.

use std::io::{Read, Write};
use std::net::SocketAddr;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use lambdaria_server::Settings;
use lambdaria_server::content::import;
use lambdaria_server::content::store::{Catalog, ContentStore};
use lambdaria_shared::content::IslandRef;
use lambdaria_shared::map::{ARENA_GENERIC, ARENA_JVM, ISLAND_GENERIC, ISLAND_JVM, MapSet, PLAZA};
use lambdaria_shared::path::walk_ms;
use lambdaria_shared::protocol::{ClientMsg, Pick, RoomName, ServerMsg, TilePos};
use lambdaria_shared::world::Place;
use sqlx::PgPool;

use super::chat::{Player, next_msg, progress_and_hidden, send};
use super::content::fixtures;
use super::study::{copy_tree, m, shown_at, study_trees};
use super::temp::TempSubdir;

/// The fixture plaza's spawn and the front tile of its boat.
pub const PLAZA_SPAWN: TilePos = TilePos { x: 5, y: 3 };
pub const PLAZA_DOCK: TilePos = TilePos { x: 5, y: 6 };
/// The JVM island (`island_jvm.map`): where the boat drops a player, the
/// front tile of its boat back, and its arena door with the door's front.
pub const ISLAND_SPAWN: TilePos = TilePos { x: 23, y: 30 };
pub const ISLAND_DOCK: TilePos = TilePos { x: 24, y: 33 };
pub const ARENA_DOOR: TilePos = TilePos { x: 23, y: 8 };
pub const ARENA_DOOR_FRONT: TilePos = TilePos { x: 23, y: 9 };
/// The JVM arena (`arena_jvm.map`): where the door drops a player, and
/// the way out.
pub const ARENA_ENTRY: TilePos = TilePos { x: 5, y: 7 };
pub const ARENA_EXIT: TilePos = TilePos { x: 5, y: 8 };

/// The JVM's first master, the only one its bosses require.
pub const JVM_MASTER: &str = "java-code-to-jvm";
/// The right option of its only question.
const JVM_MASTER_RIGHT: &str = "Bytecode";

/// The maps of the world tests: the fixture plaza with a dock, and the
/// built-in islands and arenas (JVM's and the generic ones), checked
/// together as the game checks its own.
pub fn world_maps() -> &'static MapSet {
    // Book ch. 16 (shared state): `OnceLock` builds the set once for every
    // test of the binary and hands out a `&'static` reference, which is
    // what `Settings::maps` holds.
    static MAPS: OnceLock<MapSet> = OnceLock::new();
    MAPS.get_or_init(|| {
        MapSet::load([
            (PLAZA, include_str!("../fixtures/plaza-dock.map")),
            (
                ISLAND_JVM,
                include_str!("../../../shared/maps/island_jvm.map"),
            ),
            (
                ARENA_JVM,
                include_str!("../../../shared/maps/arena_jvm.map"),
            ),
            (
                ISLAND_GENERIC,
                include_str!("../../../shared/maps/island_generic.map"),
            ),
            (
                ARENA_GENERIC,
                include_str!("../../../shared/maps/arena_generic.map"),
            ),
        ])
        .expect("the world fixtures load")
    })
}

/// The chat tests' settings on the world maps, with a study limit no
/// test reaches by playing quickly.
pub fn world_settings() -> Settings {
    Settings {
        maps: world_maps(),
        study_per_second: 1_000,
        study_burst: 1_000,
        ..super::chat::settings()
    }
}

pub fn island(key: &str) -> IslandRef {
    IslandRef::try_from(key.to_string()).unwrap()
}

pub fn jvm() -> Place {
    Place::Island(island("java/jvm"))
}

/// The study fixtures with the boss and Java fixtures on top
/// (`java/jvm`, the first island of the Java track, then `java/spring`),
/// imported with the quiz, and the active catalog.
pub async fn java_catalog(pool: &PgPool) -> Arc<Catalog> {
    import_java(pool, false, &[]).await
}

/// [`java_catalog`] with the two Java islands swapped: `java/spring`
/// first, `java/jvm` second. JVM is then locked until Spring's bosses are
/// beaten (it has none, so it stays locked), and guests may not go there.
/// It is how a test reaches `SignInToPlay` and `Locked` on JVM itself.
pub async fn locked_catalog(pool: &PgPool) -> Arc<Catalog> {
    import_java(pool, true, &[]).await
}

/// [`java_catalog`] plus the Go and Rust tracks, each with one island,
/// `go/go-basics` and `rust/rust-basics`, made up here (M5 Task 8). Island
/// ids are unique across tracks.
pub async fn three_track_catalog(pool: &PgPool) -> Arc<Catalog> {
    import_java(pool, false, &["go", "rust"]).await
}

/// The first master of the Go and Rust islands in [`lesson_catalog`].
pub const GO_MASTER: &str = "go-channels";
pub const RUST_MASTER: &str = "rust-ownership";

/// [`three_track_catalog`] where the Go and Rust islands have a lesson
/// each, so there are lessons of three tracks to study (M7 Task 6). They
/// are copies of the synthetic Java one under ids of their own.
pub async fn lesson_catalog(pool: &PgPool) -> Arc<Catalog> {
    let (content, quiz) = java_trees();
    for (track, master) in [("go", GO_MASTER), ("rust", RUST_MASTER)] {
        add_track(&content, track);
        let trees: [&Path; 2] = [&content, &quiz];
        for tree in trees {
            let java = tree.join("java/jvm/01-java-code-to-jvm");
            let copy = tree.join(format!("{track}/{track}-basics/01-{master}"));
            copy_tree(&java, &copy);
            for entry in std::fs::read_dir(&copy).unwrap() {
                let file = entry.unwrap().path();
                // Master and technique ids are unique in the whole tree.
                let text = std::fs::read_to_string(&file)
                    .unwrap()
                    .replace(JVM_MASTER, master)
                    .replace("warm-up-before-ready", &format!("{track}-warm-up"));
                std::fs::write(&file, text).unwrap();
            }
        }
    }
    load(pool, &content, &quiz).await
}

/// [`java_catalog`] plus the island of the duel tests: two accounts that
/// finished three of its [`MASTERS`](super::duel::MASTERS) can duel, and
/// fight the JVM's bosses, on the same server (M8 Task 6).
pub async fn java_and_duel_catalog(pool: &PgPool) -> Arc<Catalog> {
    let (content, quiz) = java_trees();
    super::duel::write_island(&content, &quiz);
    load(pool, &content, &quiz).await
}

/// The study fixtures with the boss and Java fixtures on top.
pub(super) fn java_trees() -> (TempSubdir, TempSubdir) {
    let (content, quiz) = study_trees();
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    for extra in ["boss", "java"] {
        copy_tree(&fixtures.join(extra).join("content"), &content);
        copy_tree(&fixtures.join(extra).join("quiz"), &quiz);
    }
    (content, quiz)
}

async fn import_java(pool: &PgPool, jvm_second: bool, tracks: &[&str]) -> Arc<Catalog> {
    let (content, quiz) = java_trees();
    if jvm_second {
        let java = content.join("java");
        std::fs::write(
            java.join("spring/island.toml"),
            "id = \"spring\"\norder = 1\nbosses = []\n",
        )
        .unwrap();
        std::fs::write(
            java.join("jvm/island.toml"),
            "id = \"jvm\"\norder = 2\nbosses = [\"jvm-golem\", \"jvm-null-pointer\"]\n",
        )
        .unwrap();
    }
    for track in tracks {
        add_track(&content, track);
    }
    load(pool, &content, &quiz).await
}

/// A made-up track with one island, `<track>/<track>-basics`.
fn add_track(content: &Path, track: &str) {
    let name = format!("{track}-basics");
    let island = content.join(track).join(&name);
    std::fs::create_dir_all(&island).unwrap();
    let text = "name = \"Made up\"\nintro = \"Synthetic, for the tests.\"\n";
    for lang in ["en.toml", "pt.toml"] {
        std::fs::write(content.join(track).join(lang), text).unwrap();
        std::fs::write(island.join(lang), text).unwrap();
    }
    let id = format!("id = \"{track}\"\n");
    std::fs::write(content.join(track).join("track.toml"), id).unwrap();
    let toml = format!("id = \"{name}\"\norder = 1\nbosses = []\n");
    std::fs::write(island.join("island.toml"), toml).unwrap();
}

/// Imports the trees and loads the active catalog.
pub(super) async fn load(pool: &PgPool, content: &Path, quiz: &Path) -> Arc<Catalog> {
    import::run(pool, content, Some(quiz), None)
        .await
        .expect("the Java fixtures import");
    ContentStore::load_active(pool)
        .await
        .expect("the catalog loads")
}

/// The content crate's track-variant fixtures (the core island `money`,
/// whose master `cents` has Rust variants over Java originals, ADR 035)
/// with the Java fixtures on top, imported with the quiz: an account can
/// play `cents` and sail to `java/jvm` on the same server (M4 Task 8).
pub async fn variants_catalog(pool: &PgPool) -> Arc<Catalog> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let root = std::env::temp_dir().join(format!(
        "lambdaria-world-variants-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let (content, quiz) = (root.join("content"), root.join("quiz"));
    copy_tree(&fixtures().join("variants"), &content);
    copy_tree(&fixtures().join("variants-quiz"), &quiz);
    let java = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/java");
    copy_tree(&java.join("content"), &content);
    copy_tree(&java.join("quiz"), &quiz);
    import::run(pool, &content, Some(&quiz), None)
        .await
        .expect("the variant and Java fixtures import");
    ContentStore::load_active(pool)
        .await
        .expect("the catalog loads")
}

/// `GET /me` on the running server at `addr`, with the session `cookie`:
/// the `track` it answers (`None` for `null`). A plain HTTP/1.1 request on
/// a real socket, as a browser sends it.
pub async fn me_track(addr: SocketAddr, cookie: &str) -> Option<String> {
    let request = format!(
        "GET /me HTTP/1.1\r\nHost: {addr}\r\nCookie: {cookie}\r\nConnection: close\r\n\r\n"
    );
    // Book ch. 16 (threads): the standard library's socket blocks, so it
    // runs on Tokio's blocking pool, away from the server's tasks.
    let answer = tokio::task::spawn_blocking(move || {
        let mut stream = std::net::TcpStream::connect(addr).unwrap();
        stream.write_all(request.as_bytes()).unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        answer
    })
    .await
    .unwrap();
    let (head, body) = answer.split_once("\r\n\r\n").unwrap();
    assert!(head.starts_with("HTTP/1.1 200"), "{head}");
    let me: serde_json::Value = serde_json::from_str(body).unwrap();
    me["track"].as_str().map(str::to_string)
}

/// Walks to `to` with a click, and waits until the walk is over (the
/// server's walking speed plus a margin). Nothing to do for a player already
/// there: the server answers such a click with silence, and waiting for a
/// `Walk` would only time out. A boat back to the plaza lands on the dock's
/// front tile when nobody stands on it.
pub async fn walk_to(player: &mut Player, to: TilePos) {
    if player.pos == to {
        return;
    }
    send(player, ClientMsg::MoveTo { to }).await;
    let path = loop {
        match next_msg(&mut player.client).await {
            ServerMsg::Walk { id, path } if id == player.id => break path,
            ServerMsg::Corrected { pos, .. } => panic!("walk to {to:?} refused at {pos:?}"),
            _ => {}
        }
    };
    assert_eq!(path.last(), Some(&to), "the walk ends where it was asked");
    let ms = walk_ms(player.pos, &path);
    tokio::time::sleep(Duration::from_millis(ms + 150)).await;
    player.pos = to;
}

/// Reads up to the next `Welcome` and what follows it (the chat access,
/// an account's progress, the hidden list), and moves `player` there.
/// Returns the room.
pub async fn welcomed(player: &mut Player) -> RoomName {
    loop {
        match next_msg(&mut player.client).await {
            ServerMsg::Welcome { you, room, players } => {
                let ServerMsg::ChatAccess { .. } = next_msg(&mut player.client).await else {
                    panic!("expected ChatAccess right after the Welcome");
                };
                progress_and_hidden(&mut player.client).await;
                player.id = you;
                player.pos = players.iter().find(|p| p.id == you).unwrap().pos;
                player.room = room.clone();
                return room;
            }
            ServerMsg::SailRefused { reason } => panic!("sail refused: {reason:?}"),
            ServerMsg::DoorRefused { reason } => panic!("door refused: {reason:?}"),
            ServerMsg::InviteRefused { reason, .. } => panic!("invite refused: {reason:?}"),
            ServerMsg::Corrected { pos, .. } => panic!("corrected at {pos:?}"),
            _ => {}
        }
    }
}

/// Sails to `to` and returns the new room.
pub async fn sail(player: &mut Player, to: Place) -> RoomName {
    send(player, ClientMsg::Sail { to }).await;
    welcomed(player).await
}

/// Walks to the dock of the room `player` is in (the plaza's, or the
/// island's) and sails to `to`.
pub async fn sail_from_dock(player: &mut Player, to: Place) -> RoomName {
    let dock = if player.room.place.is_some() {
        ISLAND_DOCK
    } else {
        PLAZA_DOCK
    };
    walk_to(player, dock).await;
    sail(player, to).await
}

/// The next message that is not presence or movement news about others.
pub async fn next_own(player: &mut Player) -> ServerMsg {
    loop {
        let msg = next_msg(&mut player.client).await;
        let news = matches!(
            msg,
            ServerMsg::Joined { .. }
                | ServerMsg::Left { .. }
                | ServerMsg::Walk { .. }
                | ServerMsg::Stood { .. }
                | ServerMsg::Hidden { .. }
                | ServerMsg::Studying { .. }
                | ServerMsg::StudyCounts { .. }
        );
        if !news {
            return msg;
        }
    }
}

/// Plays chapter 1 of the JVM's first master to the end on this
/// connection: for a guest, that is what opens the JVM arena.
pub async fn play_jvm_master(player: &mut Player) {
    send(
        player,
        ClientMsg::StartChapter {
            master: m(JVM_MASTER),
            chapter: 1,
        },
    )
    .await;
    let started = next_own(player).await;
    assert!(
        matches!(started, ServerMsg::ChapterStarted { .. }),
        "{started:?}"
    );
    send(player, ClientMsg::NextQuestion).await;
    let asked = next_own(player).await;
    let question = match &asked {
        ServerMsg::QuestionAsked { id, .. } => id.clone(),
        other => panic!("expected a question, got {other:?}"),
    };
    let pick = Pick::Option(shown_at(&asked, JVM_MASTER_RIGHT));
    send(player, ClientMsg::AnswerQuestion { question, pick }).await;
    let result = next_own(player).await;
    assert!(
        matches!(result, ServerMsg::QuestionResult { right: true, .. }),
        "{result:?}"
    );
    send(player, ClientMsg::FinishChapter).await;
    loop {
        match next_own(player).await {
            ServerMsg::ChapterDone { master_done, .. } => {
                assert!(master_done, "one chapter is the whole master");
                return;
            }
            ServerMsg::Progress { .. } => {}
            other => panic!("expected ChapterDone, got {other:?}"),
        }
    }
}
