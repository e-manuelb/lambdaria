//! A list the panel reads from the server page by page: the queue, the
//! held reports, the history and the team. Which request counts, what stays on
//! the screen while another is on its way, and what is shown when there is
//! nothing to show is the same for all of them.

use super::ModError;

/// A row of a list the server sends in pages.
// Book ch. 10 (traits): what `Pages` has to know about a row. Book ch. 20
// (associated types): each kind of row says how it is told apart and where
// the page after it starts, so nobody can mix the cursor of one list with
// the rows of another.
pub trait Row: Clone {
    /// How many rows a page has. One with fewer is the last.
    const PAGE: usize;
    type Id: PartialEq;
    /// Where a page starts.
    type After;

    fn id(&self) -> Self::Id;
    /// The start of the page that comes after this row.
    fn after(&self) -> Self::After;
}

/// A page to ask the server for. `A` is the [`Row::After`] of its rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page<A> {
    /// Which request this is. The answer comes back with it.
    pub n: u32,
    /// `None` for the first page.
    pub after: Option<A>,
}

/// What the page on its way is for.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Asking<T> {
    /// The page after the ones shown.
    More,
    /// The list again, page by page, until there are `goal` rows: as many as
    /// are shown. They wait in `fresh`, so the ones on the screen only change
    /// at the end, all at once.
    Refresh { fresh: Vec<T>, goal: usize },
}

/// The rows, in the server's order.
///
/// At most one request is on its way. Each has a number, and only the answer
/// to the last one counts, so one that comes late changes nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pages<T> {
    rows: Vec<T>,
    /// The last page was full, so there may be another.
    more: bool,
    /// The rows come from the server: with none, the list is empty.
    loaded: bool,
    /// Why the last request failed, if it did.
    failed: Option<ModError>,
    /// Somebody waited for "Show 30 more" when it failed.
    more_failed: bool,
    asked: u32,
    waiting: Option<(u32, Asking<T>)>,
    /// Somebody pressed "Refresh", and waits for it.
    wants_refresh: bool,
    /// The same for "Show 30 more".
    wants_more: bool,
}

// Written by hand: a derived one would ask for a `T` with a default too,
// and an empty list needs none.
impl<T> Default for Pages<T> {
    fn default() -> Pages<T> {
        Pages {
            rows: Vec::new(),
            more: false,
            loaded: false,
            failed: None,
            more_failed: false,
            asked: 0,
            waiting: None,
            wants_refresh: false,
            wants_more: false,
        }
    }
}

/// What the list's part of the panel shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    Loading,
    Failed,
    Empty,
    Rows,
}

impl<T: Row> Pages<T> {
    pub fn rows(&self) -> &[T] {
        &self.rows
    }

    pub fn shown(&self) -> Shown {
        match (self.loaded, self.failed) {
            (true, _) if self.rows.is_empty() => Shown::Empty,
            (true, _) => Shown::Rows,
            (false, Some(_)) => Shown::Failed,
            (false, None) => Shown::Loading,
        }
    }

    /// Whether what is shown may be old: the last request failed.
    pub fn stale(&self) -> bool {
        self.loaded && self.failed.is_some()
    }

    /// Why the last request failed, if it did.
    pub fn why(&self) -> Option<ModError> {
        self.failed
    }

    /// Whether that was a press of "Show 30 more": the rows shown are as good
    /// as before it, and only the next ones are missing.
    pub fn more_failed(&self) -> bool {
        self.more_failed
    }

    /// Whether to offer "Show 30 more".
    pub fn has_more(&self) -> bool {
        self.more
    }

    /// Whether "Refresh" is still doing the last press. The refresh of each
    /// minute does not count: nobody asked for it.
    pub fn refreshing(&self) -> bool {
        self.wants_refresh
    }

    pub fn loading_more(&self) -> bool {
        self.wants_more
    }

    /// Whether `n` is the request whose answer still counts.
    pub(super) fn is_waiting_for(&self, n: u32) -> bool {
        self.waiting
            .as_ref()
            .is_some_and(|(waiting, _)| *waiting == n)
    }

    fn send(&mut self, asking: Asking<T>, after: Option<T::After>) -> Page<T::After> {
        self.asked = self.asked.wrapping_add(1);
        self.waiting = Some((self.asked, asking));
        Page {
            n: self.asked,
            after,
        }
    }

    /// Asks for the list again, whatever is on its way: an answer from
    /// before a change does not have it yet.
    pub(super) fn restart(&mut self) -> Page<T::After> {
        // Nothing to look at yet: "failed" gives way to "loading".
        if !self.loaded {
            self.failed = None;
        }
        let goal = self.rows.len();
        self.send(
            Asking::Refresh {
                fresh: Vec::new(),
                goal,
            },
            None,
        )
    }

    /// Asks for the list again, unless something is already on its way.
    pub(super) fn poll(&mut self) -> Option<Page<T::After>> {
        self.waiting.is_none().then(|| self.restart())
    }

    /// "Refresh". With a request on its way, that one goes first.
    pub(super) fn refresh(&mut self) -> Option<Page<T::After>> {
        self.wants_refresh = true;
        self.poll()
    }

    /// "Show 30 more". With a request on its way, that one goes first.
    pub(super) fn more(&mut self) -> Option<Page<T::After>> {
        self.wants_more = self.more;
        if self.waiting.is_some() || !self.more {
            return None;
        }
        let after = self.rows.last().map(T::after);
        Some(self.send(Asking::More, after))
    }

    /// Takes a row out at once. The refresh that follows brings the true
    /// list, if it works.
    pub(super) fn remove(&mut self, id: T::Id) {
        self.rows.retain(|row| row.id() != id);
        // The last one is out. Whether the list is empty is for the server
        // to say.
        self.loaded &= !self.rows.is_empty();
    }

    /// Changes a row at once, as [`Pages::remove`] takes one out.
    pub(super) fn change(&mut self, id: T::Id, change: impl FnOnce(&mut T)) {
        if let Some(row) = self.rows.iter_mut().find(|row| row.id() == id) {
            change(row);
        }
    }

    /// The answer to request `n`. Returns the next page to ask for, if the
    /// refresh is not over or a button was pressed meanwhile.
    pub(super) fn came(
        &mut self,
        n: u32,
        answer: Result<Vec<T>, ModError>,
    ) -> Option<Page<T::After>> {
        // Book ch. 6 (`Option`): `take_if` takes the value out only when it
        // is the one asked about; the answer to an older request stops here.
        let (_, asking) = self.waiting.take_if(|(waiting, _)| *waiting == n)?;
        let page = match answer {
            Ok(page) => page,
            Err(why) => {
                self.failed = Some(why);
                self.more_failed = self.wants_more;
                // The press ends with the failure, or its button would never
                // rest.
                self.wants_refresh = false;
                self.wants_more = false;
                return None;
            }
        };
        let full = page.len() >= T::PAGE;
        match asking {
            Asking::More => {
                add(&mut self.rows, page);
                self.wants_more = false;
            }
            Asking::Refresh { mut fresh, goal } => {
                let last = page.last().map(T::after);
                // A page with nothing new would be asked for again for ever.
                let grew = add(&mut fresh, page);
                if full && grew && fresh.len() < goal {
                    return Some(self.send(Asking::Refresh { fresh, goal }, last));
                }
                self.rows = fresh;
                self.wants_refresh = false;
            }
        }
        self.more = full;
        self.loaded = true;
        self.failed = None;
        self.more_failed = false;
        // At most one of the two presses is still waiting here.
        if self.wants_refresh {
            Some(self.restart())
        } else if self.wants_more {
            self.wants_more = false;
            self.more()
        } else {
            None
        }
    }

    /// Forgets the rows, but not the number of the last request: an answer
    /// still on its way must not pass for a new one.
    pub(super) fn clear(&mut self) {
        // Book ch. 5 (struct update syntax): this field, and the rest as in
        // an empty list.
        *self = Pages {
            asked: self.asked,
            ..Pages::default()
        };
    }
}

/// Adds `page` to `rows`, without the ones that are already there: a change
/// between two requests moves the pages. Whether any was new.
fn add<T: Row>(rows: &mut Vec<T>, page: Vec<T>) -> bool {
    let before = rows.len();
    for new in page {
        if rows.iter().all(|row| row.id() != new.id()) {
            rows.push(new);
        }
    }
    rows.len() > before
}
