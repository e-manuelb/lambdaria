//! What the HUD shows over the game: the wave and dance buttons, how many
//! players are in the room, the door's notice and where the plates point.
//! The scene works it out each frame and hands it to the Leptos view
//! (`ui/hud.rs`) only when it changes.
//!
//! The buttons follow the server: a gesture is active once the server has
//! sent it back (`ServerMsg::Gesture` reaches the sender too), never just
//! because a button was pressed (ADR 020).
//!
//! Pure logic, no browser APIs, so it is tested on the host.

use std::cell::Cell;

use lambdaria_shared::protocol::Gesture;

use crate::render::topdown::sprite::WAVE_MS;

/// The server takes 2 gestures a second from a connection and closes one
/// that keeps sending more (ADR 020). The buttons never send faster than
/// this, so mashing a key is harmless.
pub const GESTURE_GAP_MS: f64 = 600.0;

/// One gesture button.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Button {
    /// Stays down: the gesture is going on.
    pub active: bool,
    pub disabled: bool,
}

/// What the notice of a door says.
// Book ch. 8 (hash maps): `Hash` with `Eq` lets a value be a key; the view
// keys the notice's element by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DoorNotice {
    /// The server is taking long to answer.
    Opening,
    /// It did not open. The number is the refusal's own
    /// (`door::Refusals`), so the same door refused twice is two notices.
    Refused(u32),
}

/// Everything the HUD view draws. Whole numbers only, so comparing two of
/// them tells whether anything on screen changed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Hud {
    pub wave: Button,
    pub dance: Button,
    /// How much of the wave is left, in hundredths: the bar under the wave
    /// button drains from 100 to 0 over the wave's 3 seconds.
    pub wave_left: u8,
    /// How many players are in your room, you included; `None` before the
    /// first `Welcome`.
    pub here: Option<u32>,
    /// The door's notice, while it shows.
    pub door: Option<DoorNotice>,
    /// Where the boat's hint points ("Click the boat to travel"), in CSS
    /// pixels, while the player is near the boat (M4 Task 10).
    pub boat_hint: Option<(i32, i32)>,
    /// Where the arena door's plate points, in CSS pixels, while the
    /// player is near the island's arena door (M4 Task 14).
    pub door_plate: Option<(i32, i32)>,
    /// Where the arena's sign (the boss on the dais and the hint) points,
    /// in CSS pixels, inside the arena (M4 Task 14).
    pub arena_sign: Option<(i32, i32)>,
    /// How far the boat got, from 0 to 100, while it is at sea (M4 Task
    /// 12): the crossing band shows.
    pub crossing: Option<u8>,
    /// The island's band shows, just after landing on an island.
    pub arrival: bool,
}

/// What your own player is doing, as far as the buttons care.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct You {
    /// The server has said who you are (`Welcome`).
    pub known: bool,
    /// The gesture going on and how long ago it began.
    pub gesture: Option<(Gesture, f64)>,
    /// The server has you seated.
    pub seated: bool,
}

/// The buttons for `you`. `door` is whether a door trip is on, which
/// disables both. Seated, you can wave but not dance (the reference of
/// Task 3, and the seated pose of Task 8, which waves but never dances).
pub fn buttons(you: You, door: bool) -> (Button, Button, u8) {
    let off = !you.known || door;
    // Book ch. 19 (destructuring): `Some((Gesture::Wave, t))` takes the
    // tuple apart and binds the elapsed time in the same pattern.
    let wave_left = match you.gesture {
        Some((Gesture::Wave, t)) => {
            let left = (1.0 - t / WAVE_MS).clamp(0.0, 1.0);
            (left * 100.0).ceil() as u8
        }
        _ => 0,
    };
    let wave = Button {
        active: wave_left > 0,
        disabled: off,
    };
    let dance = Button {
        active: matches!(you.gesture, Some((Gesture::Dance, _))) && !you.seated,
        disabled: off || you.seated,
    };
    (wave, dance, wave_left)
}

/// Whether pressing `gesture`'s button should send it: not while it is
/// disabled, and not a dance that is already going on (it lasts until you
/// walk; there is nothing to restart).
pub fn should_send(gesture: Gesture, hud: &Hud) -> bool {
    match gesture {
        Gesture::Wave => !hud.wave.disabled,
        Gesture::Dance => !hud.dance.disabled && !hud.dance.active,
    }
}

/// The reviews badge on the Backpack button (M3 Task 18): the number of
/// masters whose review is due, "9+" above 9, nothing at 0. A guest has
/// no reviews (they are for accounts), so no badge either.
pub fn review_badge(due: usize, guest: bool) -> Option<String> {
    if guest {
        return None;
    }
    // The chat button's counter reads the same way: up to 9, then "9+".
    crate::chat_log::badge(u32::try_from(due).unwrap_or(u32::MAX))
}

/// Keeps gestures at least `GESTURE_GAP_MS` apart.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GestureGate {
    last_ms: f64,
}

impl Default for GestureGate {
    fn default() -> Self {
        GestureGate {
            last_ms: f64::NEG_INFINITY,
        }
    }
}

impl GestureGate {
    /// Whether a gesture may go out at `now_ms`; if so, it counts as sent.
    pub fn pass(&mut self, now_ms: f64) -> bool {
        if now_ms - self.last_ms < GESTURE_GAP_MS {
            return false;
        }
        self.last_ms = now_ms;
        true
    }
}

/// A gesture asked for, by a button, a key or the player card: `send`
/// runs only while its button is on and the pause of `gate` is over.
/// Returns whether it went out.
// Book ch. 15 (interior mutability): every way to ask shares one gate. A
// `Cell` lets the scene, which they all hold through an `Rc`, change it
// without a `&mut`: `get` copies the gate out and `set` puts it back.
pub fn send_gesture(
    gesture: Gesture,
    hud: &Hud,
    gate: &Cell<GestureGate>,
    now_ms: f64,
    send: impl FnOnce() -> bool,
) -> bool {
    let mut next = gate.get();
    // A gesture that did not go out (no connection) starts no pause.
    let sent = should_send(gesture, hud) && next.pass(now_ms) && send();
    if sent {
        gate.set(next);
    }
    sent
}

#[cfg(test)]
mod tests {
    use super::*;

    const YOU: You = You {
        known: true,
        gesture: None,
        seated: false,
    };

    #[test]
    fn the_wave_bar_drains_over_three_seconds() {
        let at = |t: f64| {
            buttons(
                You {
                    gesture: Some((Gesture::Wave, t)),
                    ..YOU
                },
                false,
            )
        };
        let (wave, dance, left) = at(0.0);
        assert_eq!((wave.active, dance.active, left), (true, false, 100));
        assert_eq!(at(1500.0).2, 50);
        assert_eq!(at(WAVE_MS - 1.0).2, 1, "still on until the very end");
        let (wave, _, left) = at(WAVE_MS);
        assert_eq!((wave.active, left), (false, 0));
    }

    #[test]
    fn dance_stays_on_and_is_off_while_seated() {
        let dancing = You {
            gesture: Some((Gesture::Dance, 60_000.0)),
            ..YOU
        };
        let (wave, dance, _) = buttons(dancing, false);
        assert!(dance.active && !dance.disabled && !wave.active);
        let seated = You {
            seated: true,
            ..dancing
        };
        let (wave, dance, _) = buttons(seated, false);
        assert!(dance.disabled && !dance.active);
        assert!(!wave.disabled, "a seated player still waves");
    }

    #[test]
    fn nothing_before_welcome_or_during_a_door() {
        for (you, door) in [(You::default(), false), (YOU, true)] {
            let (wave, dance, _) = buttons(you, door);
            assert!(wave.disabled && dance.disabled);
        }
    }

    #[test]
    fn badge_counts_due_reviews() {
        assert_eq!(review_badge(0, false), None);
        assert_eq!(review_badge(1, false).as_deref(), Some("1"));
        assert_eq!(review_badge(9, false).as_deref(), Some("9"));
        assert_eq!(review_badge(10, false).as_deref(), Some("9+"));
        assert_eq!(review_badge(42, false).as_deref(), Some("9+"));
        // A guest never has a badge (the server sends no reviews anyway).
        assert_eq!(review_badge(3, true), None);
    }

    #[test]
    fn only_useful_gestures_are_sent_and_never_too_fast() {
        let mut hud = Hud::default();
        assert!(should_send(Gesture::Wave, &hud));
        assert!(should_send(Gesture::Dance, &hud));
        hud.dance.active = true;
        assert!(!should_send(Gesture::Dance, &hud), "already dancing");
        hud.wave.disabled = true;
        assert!(!should_send(Gesture::Wave, &hud));

        let mut gate = GestureGate::default();
        assert!(gate.pass(0.0));
        assert!(!gate.pass(GESTURE_GAP_MS - 1.0));
        assert!(gate.pass(GESTURE_GAP_MS));
    }
}
