//! The rules of the workshop panel (M4.5 Task 17): when to ask before the
//! download, what this browser remembers, when an exercise may be marked
//! as done. Plain Rust, tested on the host; `ui/workshop.rs` and
//! `ui/ide/workshop.rs` draw it.

use std::time::Duration;

use lambdaria_shared::workshop::{ExerciseView, RunOutcome};

use crate::content::ContentError;
use crate::i18n::Lang;
use crate::storage::{StorageError, Store};

/// What the runtime weighs: the sum of the files in
/// `workshop/python-worker.js`, checked by a test below, and those against
/// the fetched files by `tools/runtimes/selftest.sh`. It is the files' own
/// size; the server compresses them, so fewer bytes travel. The download's
/// progress counts the same bytes.
pub const RUNTIME_BYTES: u64 = 13_530_536;

/// The runtime's version, also in the worker's file addresses (a test
/// compares them). A player who accepted another version is asked again.
const RUNTIME_VERSION: &str = "314.0.8";

/// The `localStorage` keys: the exercises marked as done (a JSON list of
/// ids) and the version of the runtime the player agreed to download.
const DONE_KEY: &str = "lambdaria.workshop.done.v1";
const RUNTIME_KEY: &str = "lambdaria.workshop.runtime.v1";

/// `bytes` in megabytes with one decimal, as `lang` writes it: "13.5" or
/// "13,5".
pub fn megabytes(bytes: u64, lang: Lang) -> String {
    let text = format!("{:.1}", bytes as f64 / 1_000_000.0);
    match lang {
        Lang::Pt => text.replace('.', ","),
        Lang::En => text,
    }
}

/// How long a loading worker may stay silent after `loaded` bytes. It
/// reports while bytes arrive, and the full size only when it has every
/// file; then it starts Python in silence, which takes a slow phone a
/// while.
pub fn stall_limit(loaded: u64) -> Duration {
    if loaded < RUNTIME_BYTES {
        Duration::from_secs(20)
    } else {
        Duration::from_secs(60)
    }
}

/// What opening an exercise does first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opening {
    /// Show the exercise: the runtime is loaded.
    Exercise,
    /// Load the runtime, which the player agreed to before.
    Download,
    /// Ask the player before anything is downloaded.
    Ask,
}

/// `ready`: a worker already has the runtime.
pub fn opening(ready: bool, accepted: bool) -> Opening {
    match (ready, accepted) {
        (true, _) => Opening::Exercise,
        (false, true) => Opening::Download,
        (false, false) => Opening::Ask,
    }
}

/// What this browser remembers of the workshop. It is never sent to the
/// server. When the storage is blocked or full, it lasts until the page
/// closes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kept {
    done: Vec<String>,
    accepted: bool,
}

impl Kept {
    pub fn load(store: &impl Store) -> Result<Kept, StorageError> {
        Ok(Kept {
            done: read_done(store)?,
            accepted: store.get(RUNTIME_KEY)?.as_deref() == Some(RUNTIME_VERSION),
        })
    }

    pub fn is_done(&self, id: &str) -> bool {
        self.done.iter().any(|done| done == id)
    }

    /// How many of `exercises` are done.
    pub fn count_done(&self, exercises: &[ExerciseView]) -> usize {
        exercises.iter().filter(|e| self.is_done(&e.id)).count()
    }

    /// Whether the player agreed to download this version of the runtime.
    pub fn accepted(&self) -> bool {
        self.accepted
    }

    /// Marks `id` as done, here and in `store`.
    pub fn mark_done(&mut self, id: &str, store: &mut impl Store) -> Result<(), StorageError> {
        // Another tab may have marked an exercise since this page opened:
        // its marks are read again, so writing does not lose them. A list
        // that cannot be read is replaced.
        let elsewhere = read_done(store).unwrap_or_default();
        for other in &elsewhere {
            self.mark_on_page(other);
        }
        self.mark_on_page(id);
        // A list of plain strings always serializes.
        let json = serde_json::to_string(&self.done).unwrap_or_default();
        store.set(DONE_KEY, &json)
    }

    /// Marks `id` as done until the page closes.
    pub fn mark_on_page(&mut self, id: &str) {
        if !self.is_done(id) {
            self.done.push(id.to_string());
        }
    }

    /// The player agreed to the download.
    pub fn accept(&mut self) {
        self.accepted = true;
    }

    /// Remembers the agreement for the next visit.
    pub fn save_accepted(store: &mut impl Store) -> Result<(), StorageError> {
        store.set(RUNTIME_KEY, RUNTIME_VERSION)
    }
}

fn read_done(store: &impl Store) -> Result<Vec<String>, StorageError> {
    match store.get(DONE_KEY)? {
        Some(json) => serde_json::from_str(&json).map_err(|_| StorageError::BadData),
        None => Ok(Vec::new()),
    }
}

/// One track's exercises in one language, as far as this page knows. Only
/// `Ready` with an empty list means the track has none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shelf {
    Loading,
    /// It failed, and the player asked for it again.
    Retrying,
    Failed(ContentError),
    Ready(Vec<ExerciseView>),
}

impl Shelf {
    /// Whether the track gets a place in the panel. A list that failed to
    /// load has one too: hiding it would read as "no exercises", and the
    /// "Try again" button is there. It keeps the place while it is tried
    /// again, so nothing disappears under the player's finger.
    pub fn has_place(&self) -> bool {
        match self {
            Shelf::Loading => false,
            Shelf::Retrying | Shelf::Failed(_) => true,
            Shelf::Ready(list) => !list.is_empty(),
        }
    }
}

/// How a run went, from the player's side.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ended {
    Outcome(RunOutcome),
    /// The runtime had to load again (its worker was stopped) and did not.
    LoadFailed,
}

/// The terminal's state.
// Book ch. 6 (enums): a run that ended carries the code that ran, so a
// pass can be compared with what is in the editor now.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum RunState {
    #[default]
    Idle,
    Running,
    Ended {
        code: String,
        ended: Ended,
    },
}

impl RunState {
    /// Whether `code` is what passed every test: the condition to mark the
    /// exercise as done. An edit after a pass locks the button again.
    pub fn passed(&self, code: &str) -> bool {
        matches!(
            self,
            RunState::Ended { code: ran, ended: Ended::Outcome(RunOutcome::Pass { .. }) }
                if ran == code
        )
    }
}

/// An exercise's statement: its title (the first line, `# Title`) and the
/// Markdown under it.
pub fn statement(markdown: &str) -> (&str, &str) {
    // Book ch. 8 (string slices): both parts borrow from `markdown`.
    let (first, rest) = markdown.split_once('\n').unwrap_or((markdown, ""));
    (first.trim_start_matches('#').trim(), rest.trim())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::Memory;

    const WORKER: &str = include_str!("../../workshop/python-worker.js");

    #[test]
    fn runtime_size_is_the_sum_of_the_files() {
        let table = WORKER.split_once("const FILES = {").unwrap().1;
        let table = table.split_once("};").unwrap().0;
        // Book ch. 13 (iterators): each line is `"name": size,`.
        let sizes: Vec<u64> = table
            .lines()
            .filter_map(|line| line.trim().trim_end_matches(',').rsplit_once(": "))
            .map(|(_, size)| size.parse().unwrap())
            .collect();
        assert_eq!(sizes.len(), 5);
        assert_eq!(sizes.iter().sum::<u64>(), RUNTIME_BYTES);
        assert!(WORKER.contains(&format!("\"/runtimes/pyodide/{RUNTIME_VERSION}/\"")));
        assert_eq!(megabytes(RUNTIME_BYTES, Lang::En), "13.5");
        assert_eq!(megabytes(RUNTIME_BYTES, Lang::Pt), "13,5");
    }

    // Printing in an endless loop floods the console, and the page then
    // stops the run far later than the 5 seconds (manual test B2.4).
    #[test]
    fn what_the_player_prints_does_not_reach_the_console() {
        assert!(WORKER.contains("stdout: drop,"));
        assert!(WORKER.contains("stderr: drop,"));
    }

    #[test]
    fn download_prompt_until_accepted() {
        let mut store = Memory::default();
        let mut kept = Kept::load(&store).unwrap();
        assert_eq!(opening(false, kept.accepted()), Opening::Ask);
        kept.accept();
        Kept::save_accepted(&mut store).unwrap();
        assert_eq!(opening(false, kept.accepted()), Opening::Download);
        assert_eq!(opening(true, kept.accepted()), Opening::Exercise);
        // The next visit remembers it...
        assert!(Kept::load(&store).unwrap().accepted());
        // ...but another version of the runtime is another download.
        store.set(RUNTIME_KEY, "1.0.0").unwrap();
        assert!(!Kept::load(&store).unwrap().accepted());
    }

    #[test]
    fn done_mark_stored_locally() {
        let mut store = Memory::default();
        let mut kept = Kept::load(&store).unwrap();
        assert!(!kept.is_done("seat-label"));
        kept.mark_done("seat-label", &mut store).unwrap();
        kept.mark_done("seat-label", &mut store).unwrap();
        assert_eq!(store.values[DONE_KEY], r#"["seat-label"]"#);
        assert!(Kept::load(&store).unwrap().is_done("seat-label"));

        // A mark made in another tab meanwhile is not lost.
        store
            .set(DONE_KEY, r#"["seat-label","ticket-total"]"#)
            .unwrap();
        kept.mark_done("third", &mut store).unwrap();
        assert_eq!(
            store.values[DONE_KEY],
            r#"["seat-label","ticket-total","third"]"#
        );
    }

    #[test]
    fn a_full_or_broken_storage_keeps_the_mark_on_the_page() {
        let mut full = Memory {
            fail_writes: true,
            ..Memory::default()
        };
        let mut kept = Kept::default();
        assert_eq!(
            kept.mark_done("seat-label", &mut full),
            Err(StorageError::Write)
        );
        assert!(kept.is_done("seat-label"));

        let mut broken = Memory::default();
        broken.set(DONE_KEY, "{oops").unwrap();
        assert_eq!(Kept::load(&broken), Err(StorageError::BadData));
        kept.mark_done("ticket-total", &mut broken).unwrap();
        assert!(Kept::load(&broken).unwrap().is_done("ticket-total"));
    }

    #[test]
    fn a_silent_download_is_given_up_long_before_two_minutes() {
        assert_eq!(stall_limit(0), Duration::from_secs(20));
        assert_eq!(stall_limit(RUNTIME_BYTES - 1), Duration::from_secs(20));
        assert_eq!(stall_limit(RUNTIME_BYTES), Duration::from_secs(60));
    }

    #[test]
    fn only_the_code_that_passed_can_be_marked() {
        let ended = |ended| RunState::Ended {
            code: "x = 1".into(),
            ended,
        };
        let pass = ended(Ended::Outcome(RunOutcome::Pass { total: 2 }));
        assert!(pass.passed("x = 1"));
        assert!(!pass.passed("x = 2"), "edited after the pass");
        assert!(!ended(Ended::Outcome(RunOutcome::Timeout)).passed("x = 1"));
        assert!(!ended(Ended::LoadFailed).passed("x = 1"));
        assert!(!RunState::Running.passed("x = 1"));
        assert!(!RunState::Idle.passed(""));
    }

    #[test]
    fn a_failed_list_keeps_its_place_and_an_empty_one_has_none() {
        assert!(!Shelf::Loading.has_place());
        assert!(Shelf::Failed(ContentError::Network).has_place());
        assert!(Shelf::Retrying.has_place());
        assert!(!Shelf::Ready(Vec::new()).has_place());
    }

    #[test]
    fn statement_splits_title_and_text() {
        assert_eq!(
            statement("# Ticket total\n\nWrite `total`.\n"),
            ("Ticket total", "Write `total`.")
        );
        assert_eq!(statement("# Only a title"), ("Only a title", ""));
        assert_eq!(statement(""), ("", ""));
    }
}
