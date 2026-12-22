//! The process groups that are running now, so that stopping the tool stops
//! them too.
//!
//! Every example and preparation step leads a process group of its own, so
//! Ctrl-C in a terminal (`SIGINT` to the foreground group) no longer reaches
//! it. [`stop_on_signal`] makes the tool pass the stop on.

use std::io;
use std::process::{self, Child, Command};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;

use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;

use super::kill_group;

// Book ch. 16 (shared state): a `Mutex` in a `static` is one list for the
// whole program; `Mutex::new` is `const`, so it needs no setup.
static LIVE: Mutex<Vec<u32>> = Mutex::new(Vec::new());

fn live() -> MutexGuard<'static, Vec<u32>> {
    // A thread that panicked while holding the lock left a usable list.
    LIVE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Starts `command`, which must ask for a process group of its own, and
/// records the group. The lock is held across the start, so a signal cannot
/// fall between the start and the record.
pub(super) fn spawn(command: &mut Command) -> io::Result<Child> {
    let mut live = live();
    let child = command.spawn()?;
    live.push(child.id());
    Ok(child)
}

/// Removes a group that was killed. While a signal is being handled this
/// waits for the process to exit, so no verdict is printed for an example
/// that the signal stopped.
pub(super) fn forget(group: u32) {
    live().retain(|other| *other != group);
}

/// From now on `SIGINT`, `SIGTERM` and `SIGHUP` kill every running group and
/// end the process with the conventional status, 128 plus the signal number.
pub fn stop_on_signal() -> io::Result<()> {
    // `signal-hook` does the part that would need `unsafe`: the real handler
    // only notes the signal, and this thread reads it as ordinary code.
    let mut signals = Signals::new([SIGINT, SIGTERM, SIGHUP])?;
    // Book ch. 16 (threads) and ch. 13 (`move` closures): the thread owns
    // `signals` and sleeps until one arrives.
    thread::spawn(move || {
        if let Some(signal) = signals.forever().next() {
            // Kept until the process ends, so nothing new can start.
            let live = live();
            for group in live.iter() {
                if let Err(err) = kill_group(*group) {
                    eprintln!("error: {err}");
                }
            }
            process::exit(128 + signal);
        }
    });
    Ok(())
}
