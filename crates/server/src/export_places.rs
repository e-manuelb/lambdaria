//! Who may export now: a few accounts at once, and each of them once
//! (ADR 028).

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard};

use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use crate::privacy::PrivacyError;

/// How many exports may run at once. Each may keep one of the pool's 10
/// connections for 20 seconds, so without a cap a few players could leave
/// none for the game. One whose client left counts until it ends.
pub(crate) const EXPORTS_AT_ONCE: usize = 2;

/// The places for the exports that run now: [`EXPORTS_AT_ONCE`] in all, and
/// one for each account, so that no account can take all of them alone.
// Book ch. 16 (shared state): a `Semaphore` is a counter that many requests
// may take from at the same time, and the `Mutex` lets one at a time change
// the set. A clone copies the two `Arc`s, so every clone has the same places.
#[derive(Debug, Clone)]
pub(crate) struct ExportPlaces {
    free: Arc<Semaphore>,
    accounts: Arc<Mutex<HashSet<i64>>>,
}

impl ExportPlaces {
    pub fn new() -> ExportPlaces {
        ExportPlaces {
            free: Arc::new(Semaphore::new(EXPORTS_AT_ONCE)),
            accounts: Arc::default(),
        }
    }

    /// Runs `work`, the export of `account`, in a place of its own. Without
    /// one it is refused at once, never queued.
    ///
    /// `work` gets a task of its own. When the client leaves, this function
    /// is dropped at its `.await`, and the task's handle with it, but that
    /// does not stop the task: PostgreSQL goes on with the query and the
    /// connection stays taken, so the place must stay taken too.
    // Book ch. 10 (trait bounds): `Send + 'static` because the task may move
    // to another thread and may outlive the request, so it borrows nothing.
    pub async fn run<T: Send + 'static>(
        &self,
        account: i64,
        work: impl Future<Output = Result<T, PrivacyError>> + Send + 'static,
    ) -> Result<T, PrivacyError> {
        let place = self.take(account).ok_or(PrivacyError::Busy)?;
        // Book ch. 16 (threads): as for `thread::spawn`, `move` makes the
        // task own what it uses.
        let running = tokio::spawn(async move {
            // Named, as `let _ =` would give the place back right here.
            let _place = place;
            work.await
        });
        // Two errors: the task's own end, then the export's.
        running.await.map_err(|_| PrivacyError::Stopped)?
    }

    /// A place for `account`, or `None` when it has one already or all are
    /// taken.
    fn take(&self, account: i64) -> Option<Place> {
        // Locked until the end of the function, so two requests of one
        // account cannot both find it missing.
        let mut accounts = lock(&self.accounts);
        if accounts.contains(&account) {
            return None;
        }
        // Before the account goes in: at this `?` nothing may stay behind.
        let permit = Arc::clone(&self.free).try_acquire_owned().ok()?;
        accounts.insert(account);
        Some(Place {
            accounts: Arc::clone(&self.accounts),
            account,
            _permit: permit,
        })
    }
}

/// One export's place. Dropping it gives it back.
#[derive(Debug)]
struct Place {
    accounts: Arc<Mutex<HashSet<i64>>>,
    account: i64,
    /// Never read: it gives its own part back when it is dropped.
    _permit: OwnedSemaphorePermit,
}

// Book ch. 15 (`Drop`): this runs when the place goes out of scope: at the end
// of the export, after an error, and in a panic. The fields are dropped after
// it, and the permit with them.
impl Drop for Place {
    fn drop(&mut self) {
        lock(&self.accounts).remove(&self.account);
    }
}

/// The set, also after a panic of somebody who had it locked: one `insert` or
/// `remove` cannot leave it half done. A second panic inside `drop`, while the
/// first one is still going on, would end the whole server.
fn lock(accounts: &Mutex<HashSet<i64>>) -> MutexGuard<'_, HashSet<i64>> {
    accounts.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::time::Duration;

    use tokio::sync::Barrier;
    use tokio::task::JoinSet;

    /// One export for each place, all inside their work at the same moment,
    /// which then ends as `end` says.
    async fn fill(
        places: &ExportPlaces,
        end: fn() -> Result<(), PrivacyError>,
    ) -> Vec<Result<(), PrivacyError>> {
        let all_in = Arc::new(Barrier::new(EXPORTS_AT_ONCE));
        let mut running = JoinSet::new();
        for account in 0..EXPORTS_AT_ONCE as i64 {
            let (places, all_in) = (places.clone(), Arc::clone(&all_in));
            running.spawn(async move {
                let work = async move {
                    all_in.wait().await;
                    end()
                };
                places.run(account, work).await
            });
        }
        // A place that is missing leaves the others waiting at the barrier.
        tokio::time::timeout(Duration::from_secs(20), running.join_all())
            .await
            .expect("every export finds a place")
    }

    #[tokio::test]
    async fn a_panic_gives_the_place_back() {
        let places = ExportPlaces::new();
        for ended in fill(&places, || panic!("the export broke")).await {
            assert!(matches!(ended, Err(PrivacyError::Stopped)), "{ended:?}");
        }
        // The same accounts, in all the places.
        for ended in fill(&places, || Ok(())).await {
            assert!(ended.is_ok(), "{ended:?}");
        }
    }
}
