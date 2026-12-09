//! The islands this browser has visited (spec 12.1, M4 plan choice 7),
//! kept under [`KEY`] in `localStorage`.
//!
//! It is only a flag for the dock panel ("Visited", "Quick return"): the
//! server ignores it, and losing it changes nothing but that label. So
//! every storage problem is logged and the game goes on as if nothing had
//! been visited.
//!
//! Plain Rust over the [`Store`] seam, tested on the host.

use lambdaria_shared::content::IslandRef;

use crate::storage::{StorageError, Store};

/// The `localStorage` key. The `v1` lets a later format live next to it.
pub const KEY: &str = "lambdaria.visited.v1";

/// The most islands kept: more than every track's 8-island curriculum
/// together (11 × 8), so in practice nothing is ever dropped; the cap
/// only keeps an edited value from growing without end.
pub const MAX_VISITED: usize = 96;

/// The islands visited, oldest first.
// Book ch. 8 (vectors): a `Vec` keeps the order the islands were visited
// in, so the cap can drop the oldest; with at most 96 short keys, looking
// one up by walking the list costs nothing worth a `HashSet`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Visited {
    islands: Vec<IslandRef>,
}

impl Visited {
    /// `islands` in that order (oldest first), each once, the newest
    /// [`MAX_VISITED`] kept.
    pub fn from_list(islands: Vec<IslandRef>) -> Visited {
        let mut visited = Visited::default();
        for island in islands {
            visited.add(island);
        }
        visited
    }

    /// Whether `island` was visited.
    pub fn contains(&self, island: &IslandRef) -> bool {
        self.islands.contains(island)
    }

    /// Marks `island` visited, as the newest. Returns whether anything
    /// changed (an island visited again moves to the end).
    pub fn add(&mut self, island: IslandRef) -> bool {
        if self.islands.last() == Some(&island) {
            return false;
        }
        // Book ch. 8 (vectors): `retain` drops the older entry in place,
        // so each island is in the list once.
        self.islands.retain(|kept| kept != &island);
        self.islands.push(island);
        if self.islands.len() > MAX_VISITED {
            let extra = self.islands.len() - MAX_VISITED;
            self.islands.drain(..extra);
        }
        true
    }

    /// How many islands are kept.
    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.islands.len()
    }

    /// Whether no island is kept.
    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.islands.is_empty()
    }

    /// The stored text: a JSON list of island keys, `["java/jvm"]`.
    pub fn to_json(&self) -> String {
        // A list of plain strings always serializes.
        serde_json::to_string(&self.islands).unwrap_or_default()
    }

    /// Reads the stored text back. Text this client did not write is
    /// `BadData`.
    pub fn from_json(text: &str) -> Result<Visited, StorageError> {
        // Book ch. 9 (`map_err` and `?`): a parse error becomes our own
        // error type, which the caller logs before going on.
        let list: Vec<IslandRef> = serde_json::from_str(text).map_err(|_| StorageError::BadData)?;
        Ok(Visited::from_list(list))
    }
}

/// The islands stored in `store`. Nothing stored is none visited.
pub fn load(store: &impl Store) -> Result<Visited, StorageError> {
    match store.get(KEY)? {
        Some(text) => Visited::from_json(&text),
        None => Ok(Visited::default()),
    }
}

/// Adds `island` to what `store` keeps, and returns what is kept now.
/// Unreadable stored data is replaced: the flags are only a label.
pub fn add(store: &mut impl Store, island: IslandRef) -> Result<Visited, StorageError> {
    // Book ch. 9 (recovering from an error): unreadable data counts as
    // nothing visited; any other error is the caller's to log.
    let mut visited = match load(store) {
        Ok(visited) => visited,
        Err(StorageError::BadData) => Visited::default(),
        Err(error) => return Err(error),
    };
    if visited.add(island) {
        store.set(KEY, &visited.to_json())?;
    }
    Ok(visited)
}

pub use browser::{remember, stored};

/// The calls on the browser's storage. Not unit-tested: each only joins
/// the pure functions above to `storage::Browser`, and logs what failed.
mod browser {
    use lambdaria_shared::content::IslandRef;

    use super::{Visited, add, load};
    use crate::storage::{Browser, warn};

    const WHAT: &str = "visited islands";

    /// The islands visited in this browser.
    // Book ch. 9 (error handling): storage errors are not fatal; a blocked
    // or unreadable storage is logged and counts as nothing visited.
    pub fn stored() -> Visited {
        match Browser::open().and_then(|store| load(&store)) {
            Ok(visited) => visited,
            Err(error) => {
                warn(WHAT, error);
                Visited::default()
            }
        }
    }

    /// Marks `island` visited in this browser, and returns what is kept
    /// now. `local` is what the game already knows: if the storage fails,
    /// the flag still shows for this visit.
    pub fn remember(island: IslandRef, local: &Visited) -> Visited {
        match Browser::open().and_then(|mut store| add(&mut store, island.clone())) {
            Ok(visited) => visited,
            Err(error) => {
                warn(WHAT, error);
                let mut kept = local.clone();
                kept.add(island);
                kept
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::content::Track;

    use super::*;
    use crate::storage::Memory;

    fn isl(track: Track, id: &str) -> IslandRef {
        IslandRef::new(track, id).unwrap()
    }

    #[test]
    fn visited_round_trip_and_cap() {
        let mut store = Memory::default();
        assert!(load(&store).unwrap().is_empty(), "nothing stored yet");

        let jvm = isl(Track::Java, "jvm");
        let net = isl(Track::Core, "networking");
        add(&mut store, jvm.clone()).unwrap();
        let kept = add(&mut store, net.clone()).unwrap();
        assert!(kept.contains(&jvm) && kept.contains(&net));
        assert_eq!(
            store.values.get(KEY).map(String::as_str),
            Some(r#"["java/jvm","core/networking"]"#)
        );
        // Read back as written; a second visit keeps one entry.
        assert_eq!(load(&store).unwrap(), kept);
        let again = add(&mut store, jvm.clone()).unwrap();
        assert_eq!(again.len(), 2);
        assert_eq!(
            store.values.get(KEY).map(String::as_str),
            Some(r#"["core/networking","java/jvm"]"#)
        );

        // The cap keeps the newest.
        let many: Vec<IslandRef> = (0..MAX_VISITED + 5)
            .map(|i| isl(Track::Rust, &format!("island-{i}")))
            .collect();
        let capped = Visited::from_list(many);
        assert_eq!(capped.len(), MAX_VISITED);
        assert!(!capped.contains(&isl(Track::Rust, "island-4")));
        assert!(capped.contains(&isl(Track::Rust, "island-5")));
        assert!(capped.contains(&isl(Track::Rust, &format!("island-{}", MAX_VISITED + 4))));

        // Unreadable data is not fatal: `load` says so, `add` starts over.
        store
            .values
            .insert(KEY.to_string(), "{not json".to_string());
        assert_eq!(load(&store), Err(StorageError::BadData));
        let fresh = add(&mut store, jvm.clone()).unwrap();
        assert_eq!(fresh.len(), 1);

        // A full storage is the caller's to log.
        store.fail_writes = true;
        assert_eq!(add(&mut store, net), Err(StorageError::Write));
    }
}
