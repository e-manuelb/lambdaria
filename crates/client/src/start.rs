//! How the page starts: what each answer of `GET /me` leads to, and when to
//! ask again. The decisions are plain Rust, tested on the host; `app.rs`
//! asks and shows.
//!
//! The browser's cookie, not the button pressed, decides who the server
//! takes the player for. So nobody joins "as a guest" before the server said
//! that this browser has no account (board row 949), or that it is banned.

use crate::api::{ApiError, Me, MeAnswer, get_me};
use crate::net::backoff_ms;
use crate::ui::{Screen, screen_for};

/// How long the start waits for the first answer before the entry screen
/// shows anyway: a server that hangs is no reason for an empty page.
pub const FIRST_ANSWER_MS: u32 = 8_000;

/// How long the start stays silent before it says "Connecting…": a quick
/// answer needs no word, and one that flashes by only distracts.
pub const CONNECTING_MS: u32 = 1_000;

/// What an answer of `GET /me` leads to.
// Book ch. 6 (enums): the decision is a value, so a test can read it and
// only `app.rs` carries it out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// This screen shows. It may be the one already there.
    Show(Screen),
    /// Into the game as this account.
    Join(Box<Me>),
    /// Into the game as a guest, as the player asked.
    Guest,
}

/// The step after `answer`, with `now` on the page. `wants_guest`: the
/// player already pressed "Play as a guest" and waits for this answer.
pub fn next_step(answer: &Result<MeAnswer, ApiError>, now: &Screen, wants_guest: bool) -> Step {
    match (answer, screen_for(answer)) {
        // No answer changes nothing, except that the page stops waiting for
        // the first one.
        (Err(_), entry) => Step::Show(match now {
            Screen::Loading => entry,
            other => other.clone(),
        }),
        (Ok(MeAnswer::SignedIn(me)), Screen::Plaza) => Step::Join(me.clone()),
        // A guest for sure: nobody is signed in.
        (Ok(_), Screen::Entry) if wants_guest => Step::Guest,
        // A banned account, or one with old terms, visits as a guest, asked on
        // the screen that says why: from anywhere else, the player reads that
        // first.
        (Ok(_), screen @ (Screen::Ban | Screen::Terms)) if wants_guest && *now == screen => {
            Step::Guest
        }
        (Ok(_), screen) => Step::Show(screen),
    }
}

/// The step after the form for a new name, saved or left for later: the
/// first login if it is still to do, else the game.
pub fn after_rename(me: Me) -> Step {
    if me.needs_profile {
        Step::Show(Screen::FirstLogin(Box::new(me)))
    } else {
        Step::Join(Box::new(me))
    }
}

/// The step after the player accepted the new terms, with the account as the
/// server saved it: whatever would have come without them.
pub fn after_terms(me: Me) -> Step {
    next_step(&Ok(MeAnswer::SignedIn(Box::new(me))), &Screen::Terms, false)
}

/// Whether the page starts over when the room takes the player for somebody
/// else than the page does (`signed_in`), and the server says it is `me`: the
/// player signed in on another tab, or the terms changed while the page was
/// open. A ban has its own way to start over.
pub fn starts_over(signed_in: bool, me: &Me) -> bool {
    me.ban.is_none() && (!signed_in || me.needs_terms)
}

/// What the page says after `waited` milliseconds without the first answer:
/// nothing at first, and then that it is connecting.
pub fn connecting_key(waited: u32) -> Option<&'static str> {
    (waited >= CONNECTING_MS).then_some("status-connecting")
}

/// What a player who waits is told, if anything: `waiting` for the answer
/// to "Play as a guest", and `silent` when the last request failed.
pub fn waiting_key(waiting: bool, silent: bool) -> Option<&'static str> {
    match (waiting, silent) {
        (true, true) => Some("entry-no-answer"),
        (true, false) => Some("status-connecting"),
        (false, _) => None,
    }
}

/// Asks `GET /me` until the server answers, waiting longer after each
/// failure. `still` says whether anybody still waits for the answer, and
/// `failed` hears each failure.
// Book ch. 13 (closures as arguments): the callers differ only in these two.
pub async fn ask_me(
    base: &str,
    still: impl Fn() -> bool,
    failed: impl Fn(ApiError),
) -> Option<MeAnswer> {
    let mut attempt = 0;
    loop {
        let answer = get_me(base).await;
        if !still() {
            return None;
        }
        match answer {
            Ok(answer) => return Some(answer),
            Err(error) => failed(error),
        }
        sleep_ms(backoff_ms(attempt)).await;
        if !still() {
            return None;
        }
        attempt += 1;
    }
}

/// Waits `ms` milliseconds without stopping the page.
pub async fn sleep_ms(ms: u32) {
    use wasm_bindgen_futures::JsFuture;
    use web_sys::js_sys::Promise;

    // Book ch. 17 (async): a JavaScript `Promise` that the browser's timer
    // resolves, awaited as a Rust future.
    let promise = Promise::new(&mut |done, _| {
        if let Some(window) = web_sys::window() {
            let ms = i32::try_from(ms).unwrap_or(i32::MAX);
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&done, ms);
        }
    });
    let _ = JsFuture::from(promise).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sanction::tests::ban;

    fn me(needs_profile: bool, banned: bool) -> Box<Me> {
        Box::new(Me {
            login: "lia-dev".to_string(),
            name: None,
            lang: None,
            track: None,
            needs_profile,
            needs_terms: false,
            ban: banned.then(|| ban(90)),
            mute: None,
            role: None,
            appeals: Vec::new(),
            reports_news: 0,
            name_reset: None,
        })
    }

    const SIGNED_OUT: Result<MeAnswer, ApiError> = Ok(MeAnswer::SignedOut {
        login_available: true,
    });

    /// Board row 949: a player with a cookie, whose first `/me` failed, was
    /// shown the entry screen and joined as the account while the page took
    /// them for a guest.
    #[test]
    fn nobody_joins_as_a_guest_before_the_server_answers() {
        for wants_guest in [false, true] {
            for error in [ApiError::Network, ApiError::Status(500)] {
                let failed = Err(error);
                // The entry screen shows, but the game does not start.
                assert_eq!(
                    next_step(&failed, &Screen::Loading, wants_guest),
                    Step::Show(Screen::Entry)
                );
                for now in [Screen::Entry, Screen::Ban] {
                    let step = next_step(&failed, &now, wants_guest);
                    assert_eq!(step, Step::Show(now));
                }
            }
            // The cookie is an account's: it joins as the account, also
            // after "Play as a guest".
            let account = Ok(MeAnswer::SignedIn(me(false, false)));
            assert_eq!(
                next_step(&account, &Screen::Entry, wants_guest),
                Step::Join(me(false, false))
            );
        }
        // Only the server's word makes a guest.
        assert_eq!(next_step(&SIGNED_OUT, &Screen::Entry, true), Step::Guest);
        assert_eq!(
            next_step(&SIGNED_OUT, &Screen::Loading, false),
            Step::Show(Screen::Entry)
        );
    }

    /// M9 Task 15: the moderator's message is read before anything that saves
    /// a name or starts the game, but after a ban.
    #[test]
    fn a_reset_name_is_asked_for_before_the_game() {
        let reset = |needs_profile, banned| {
            let mut me = me(needs_profile, banned);
            me.name_reset = Some("Escolha outro nome.".to_string());
            me
        };
        for needs_profile in [false, true] {
            let answer = Ok(MeAnswer::SignedIn(reset(needs_profile, false)));
            let form = Step::Show(Screen::Rename(reset(needs_profile, false)));
            // Also after "Play as a guest", and when a ban is over.
            for (now, wants_guest) in [
                (Screen::Loading, false),
                (Screen::Entry, true),
                (Screen::Ban, false),
                (Screen::Ban, true),
            ] {
                assert_eq!(next_step(&answer, &now, wants_guest), form);
            }
            let banned = Ok(MeAnswer::SignedIn(reset(needs_profile, true)));
            assert_eq!(
                next_step(&banned, &Screen::Loading, false),
                Step::Show(Screen::Ban)
            );
            // Banned while the form was open.
            let now = Screen::Rename(reset(needs_profile, false));
            assert_eq!(next_step(&banned, &now, false), Step::Show(Screen::Ban));
        }
        // "Later" keeps the message for the next load, and goes on.
        assert_eq!(
            after_rename(*reset(false, false)),
            Step::Join(reset(false, false))
        );
        assert_eq!(
            after_rename(*reset(true, false)),
            Step::Show(Screen::FirstLogin(reset(true, false)))
        );
    }

    /// M9 Task 19: one thing at a time, each once the one before is done.
    #[test]
    fn new_terms_come_after_a_ban_and_before_the_forms() {
        let mut account = me(true, true);
        account.needs_terms = true;
        account.name_reset = Some("Escolha outro nome.".to_string());
        let next = |account: &Me, now: Screen| {
            let answer = Ok(MeAnswer::SignedIn(Box::new(account.clone())));
            next_step(&answer, &now, false)
        };
        assert_eq!(next(&account, Screen::Loading), Step::Show(Screen::Ban));
        account.ban = None;
        assert_eq!(next(&account, Screen::Ban), Step::Show(Screen::Terms));
        // Accepted: the server's new answer leads on.
        account.needs_terms = false;
        let form = Step::Show(Screen::Rename(account.clone()));
        assert_eq!(after_terms((*account).clone()), form);
        account.name_reset = None;
        let first = Step::Show(Screen::FirstLogin(account.clone()));
        assert_eq!(after_terms((*account).clone()), first);
        account.needs_profile = false;
        assert_eq!(after_terms((*account).clone()), Step::Join(account));
    }

    #[test]
    fn old_terms_play_as_a_guest_only_from_their_own_screen() {
        let mut account = me(false, false);
        account.needs_terms = true;
        let answer = Ok(MeAnswer::SignedIn(account));
        assert_eq!(next_step(&answer, &Screen::Terms, true), Step::Guest);
        // Pressed on the entry screen: the player reads of the terms first.
        for now in [Screen::Loading, Screen::Entry, Screen::Ban] {
            assert_eq!(
                next_step(&answer, &now, true),
                Step::Show(Screen::Terms),
                "{now:?}"
            );
        }
        assert_eq!(
            next_step(&answer, &Screen::Terms, false),
            Step::Show(Screen::Terms)
        );
        // No answer: nobody is a guest yet, and the screen stays.
        let failed = Err(ApiError::Network);
        assert_eq!(
            next_step(&failed, &Screen::Terms, true),
            Step::Show(Screen::Terms)
        );
    }

    #[test]
    fn a_page_that_took_the_player_for_somebody_else_starts_over() {
        // Signed in on another tab.
        assert!(starts_over(false, &me(false, false)));
        // The room and the page only disagree for a moment.
        assert!(!starts_over(true, &me(false, false)));
        // The terms changed under an open page.
        let mut old_terms = me(false, false);
        old_terms.needs_terms = true;
        assert!(starts_over(true, &old_terms));
        // A ban leaves with its own notice.
        for signed_in in [false, true] {
            let mut banned = me(false, true);
            banned.needs_terms = true;
            assert!(!starts_over(signed_in, &banned));
        }
    }

    #[test]
    fn a_player_who_waits_is_told_so() {
        assert_eq!(waiting_key(true, false), Some("status-connecting"));
        assert_eq!(waiting_key(true, true), Some("entry-no-answer"));
        for silent in [false, true] {
            assert_eq!(waiting_key(false, silent), None);
        }
    }

    #[test]
    fn a_ban_goes_before_the_first_login() {
        for needs_profile in [false, true] {
            let banned = Ok(MeAnswer::SignedIn(me(needs_profile, true)));
            assert_eq!(
                next_step(&banned, &Screen::Loading, false),
                Step::Show(Screen::Ban)
            );
            assert_eq!(next_step(&banned, &Screen::Ban, true), Step::Guest);
            // Pressed on the entry screen, before anybody knew of the ban:
            // the player reads of it first.
            assert_eq!(
                next_step(&banned, &Screen::Entry, true),
                Step::Show(Screen::Ban)
            );
        }
        // The ban over, the game starts where it would have.
        let over = Ok(MeAnswer::SignedIn(me(true, false)));
        assert_eq!(
            next_step(&over, &Screen::Ban, false),
            Step::Show(Screen::FirstLogin(me(true, false)))
        );
        let over = Ok(MeAnswer::SignedIn(me(false, false)));
        assert_eq!(
            next_step(&over, &Screen::Ban, false),
            Step::Join(me(false, false))
        );
        assert_eq!(
            next_step(&SIGNED_OUT, &Screen::Ban, false),
            Step::Show(Screen::Entry)
        );
    }
}
