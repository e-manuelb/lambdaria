//! What the appearance editor knows (M5 Task 2): the look being put
//! together, the one the server has, where the preview faces, and how the
//! last save went. No page here, so all of it is tested on the host; the
//! drawing is `ui/look_editor.rs`.

use lambdaria_shared::protocol::Look;

use crate::api::LookRefusal;
use crate::render::topdown::sprite::Heading;
use crate::ui::icon::Icon;

/// The parts of a look picked from a row of options: one is always chosen.
/// The other three are on or off ([`Extra`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Hair,
    HairColor,
    Skin,
    Shirt,
}

impl Part {
    pub const ALL: [Part; 4] = [Part::Hair, Part::HairColor, Part::Skin, Part::Shirt];

    /// The Fluent key of its title. Its radio buttons share it as their name.
    pub fn key(self) -> &'static str {
        match self {
            Part::Hair => "look-hair",
            Part::HairColor => "look-hair-color",
            Part::Skin => "look-skin",
            Part::Shirt => "look-shirt",
        }
    }

    /// How many options it has.
    pub fn count(self) -> u8 {
        match self {
            Part::Hair => Look::HAIR_STYLES,
            Part::HairColor => Look::HAIR_COLORS,
            Part::Skin => Look::SKIN_TONES,
            Part::Shirt => Look::SHIRT_COLORS,
        }
    }

    /// The Fluent key of option `n`. The skin tones share one, with a number.
    pub fn option_key(self, n: u8) -> String {
        match self {
            Part::Hair => {
                let style = ["short", "long", "bun", "bald"][usize::from(n % Look::HAIR_STYLES)];
                format!("look-hair-{style}")
            }
            Part::Skin => "look-skin-n".to_string(),
            Part::HairColor | Part::Shirt => format!("{}-{n}", self.key()),
        }
    }

    /// Its place in `look`, to read or to change.
    // Book ch. 4 (references): it lends the one field out of the whole look,
    // so one row of options works for all four parts.
    pub fn of(self, look: &mut Look) -> &mut u8 {
        match self {
            Part::Hair => &mut look.hair,
            Part::HairColor => &mut look.hair_color,
            Part::Skin => &mut look.skin,
            Part::Shirt => &mut look.shirt,
        }
    }

    /// Which of its options `look` has.
    pub fn in_look(self, mut look: Look) -> u8 {
        *self.of(&mut look)
    }
}

/// The parts that are worn or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extra {
    Cap,
    Glasses,
    Beard,
}

impl Extra {
    pub const ALL: [Extra; 3] = [Extra::Cap, Extra::Glasses, Extra::Beard];

    /// The Fluent key of its name.
    pub fn key(self) -> &'static str {
        match self {
            Extra::Cap => "look-cap",
            Extra::Glasses => "look-glasses",
            Extra::Beard => "look-beard",
        }
    }

    /// Its place in `look`.
    pub fn of(self, look: &mut Look) -> &mut bool {
        match self {
            Extra::Cap => &mut look.cap,
            Extra::Glasses => &mut look.glasses,
            Extra::Beard => &mut look.beard,
        }
    }

    /// Whether `look` has it.
    pub fn in_look(self, mut look: Look) -> bool {
        *self.of(&mut look)
    }
}

/// The Fluent keys of the facings, in the order of [`Heading::ALL`].
pub const FACINGS: [&str; Heading::ALL.len()] = [
    "look-facing-front",
    "look-facing-front-right",
    "look-facing-right",
    "look-facing-back-right",
    "look-facing-back",
    "look-facing-back-left",
    "look-facing-left",
    "look-facing-front-left",
];

/// Whether some shirt colours are drawn as a dress on `look`
/// (`sprite::wears_dress`), which the editor says before it surprises.
pub fn may_wear_dress(look: &Look) -> bool {
    matches!(look.hair, 1 | 2) && !look.beard
}

/// A look with every part drawn by lot. `roll(n)` gives a number below `n`.
// Book ch. 13 (closures): the caller brings the chance. The game passes the
// browser's, and a test one that it knows. `FnMut`, as a dice may count.
pub fn random_look(mut roll: impl FnMut(u8) -> u8) -> Look {
    Look {
        hair: roll(Look::HAIR_STYLES),
        hair_color: roll(Look::HAIR_COLORS),
        skin: roll(Look::SKIN_TONES),
        shirt: roll(Look::SHIRT_COLORS),
        cap: roll(2) == 1,
        glasses: roll(2) == 1,
        beard: roll(2) == 1,
    }
}

/// The line over "Save look".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Note {
    /// There are choices only this player sees.
    Unsaved,
    Saved,
    Refused(LookRefusal),
}

impl Note {
    /// Its Fluent key and its mark.
    pub fn face(self) -> (&'static str, Icon) {
        match self {
            Note::Unsaved => ("look-unsaved", Icon::Info),
            Note::Saved => ("look-saved", Icon::Check),
            Note::Refused(LookRefusal::Wait) => ("look-error-wait", Icon::Hourglass),
            Note::Refused(LookRefusal::Network) => ("look-error-network", Icon::Offline),
            // Signed out never shows: the page leaves for the entry screen.
            Note::Refused(LookRefusal::Other | LookRefusal::SignedOut) => {
                ("look-error-generic", Icon::Warn)
            }
        }
    }
}

/// A save on its way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Sending {
    look: Look,
    /// The editor started over meanwhile: the answer is about choices that
    /// are no longer on the screen.
    stale: bool,
    /// The player chose again meanwhile, maybe back to the saved look.
    later: bool,
}

/// The editor's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LookEdit {
    /// The look on the screen.
    draft: Look,
    /// The look the server has; `None` until it said so, and for a player
    /// who has none yet.
    saved: Option<Look>,
    /// Where the preview faces: an index of [`Heading::ALL`].
    facing: usize,
    /// Standing or walking, once the player picked one.
    walking: Option<bool>,
    /// The system asks for less motion: the preview starts standing.
    calm: bool,
    sending: Option<Sending>,
    /// How the last save went, until the next choice.
    outcome: Option<Result<(), LookRefusal>>,
}

impl LookEdit {
    /// An editor that starts at `draft`. `calm`: the system asks for less
    /// motion.
    pub fn new(draft: Look, calm: bool) -> LookEdit {
        LookEdit {
            draft,
            saved: None,
            facing: 0,
            walking: None,
            calm,
            sending: None,
            outcome: None,
        }
    }

    /// Whether the server said how the player looks. Until then the draft is
    /// nobody's look, and the profile does not show it. The first sign-in
    /// does: a new player has none yet, and starts from chance.
    pub fn known(&self) -> bool {
        self.saved.is_some()
    }

    pub fn draft(&self) -> Look {
        self.draft
    }

    /// Changes the draft. What was said of the last one no longer holds.
    pub fn choose(&mut self, change: impl FnOnce(&mut Look)) {
        change(&mut self.draft);
        self.outcome = None;
        if let Some(sending) = &mut self.sending {
            sending.later = true;
        }
    }

    pub fn facing(&self) -> usize {
        self.facing
    }

    pub fn face(&mut self, facing: usize) {
        self.facing = facing % Heading::ALL.len();
    }

    /// Turns the preview one step: `left` is the character's way round on
    /// the button of that side.
    pub fn turn(&mut self, left: bool) {
        // One step back is seven forward, so the number never goes below 0.
        let step = if left { 1 } else { Heading::ALL.len() - 1 };
        self.face(self.facing + step);
    }

    pub fn walking(&self) -> bool {
        self.walking.unwrap_or(!self.calm)
    }

    pub fn walk(&mut self, walking: bool) {
        self.walking = Some(walking);
    }

    /// Whether there are choices the server does not have.
    pub fn dirty(&self) -> bool {
        self.saved.is_some_and(|saved| saved != self.draft)
    }

    pub fn is_sending(&self) -> bool {
        self.sending.is_some()
    }

    /// The server said how the player looks now (`Welcome`, `LookChanged`).
    /// Choices in progress stay; without any, the draft follows. The room may
    /// hear of a save before its answer comes, so what was chosen since then
    /// stays too, even if it is the look saved until now.
    pub fn follow(&mut self, look: Look) {
        let later = self.sending.is_some_and(|sending| sending.later);
        if !self.dirty() && !later {
            self.draft = look;
        }
        if self.saved != Some(look) {
            self.saved = Some(look);
            self.outcome = None;
        }
    }

    /// "Cancel": back to the look the server has.
    pub fn cancel(&mut self) {
        if let Some(saved) = self.saved {
            self.draft = saved;
        }
        self.outcome = None;
    }

    /// As the window opens: the saved look, from the front. A save may still
    /// be on its way from before the window closed. Only its answer ends it,
    /// so a second one cannot start, but it has nothing to say here. `calm`
    /// is asked again: the system's choice may have changed.
    pub fn start_over(&mut self, calm: bool) {
        self.cancel();
        self.facing = 0;
        self.walking = None;
        self.calm = calm;
        if let Some(sending) = &mut self.sending {
            sending.stale = true;
            sending.later = false;
        }
    }

    /// "Save look": the look to send, or `None` when there is nothing to
    /// save or a save is on its way.
    pub fn start_save(&mut self) -> Option<Look> {
        if !self.dirty() || self.is_sending() {
            return None;
        }
        self.sending = Some(Sending {
            look: self.draft,
            stale: false,
            later: false,
        });
        self.outcome = None;
        Some(self.draft)
    }

    /// The answer to the save. The choices stay, whatever it is.
    pub fn answered(&mut self, answer: Result<(), LookRefusal>) {
        // Book ch. 6 (Option): `take` leaves `None` behind, so the save is
        // over also when its answer has nothing to change.
        let Some(sent) = self.sending.take().filter(|sent| !sent.stale) else {
            return;
        };
        if answer.is_ok() {
            self.saved = Some(sent.look);
        }
        self.outcome = Some(answer);
    }

    /// The line to show now.
    pub fn note(&self) -> Option<Note> {
        if self.is_sending() {
            return None;
        }
        match (self.dirty(), self.outcome) {
            (true, Some(Err(why))) => Some(Note::Refused(why)),
            (true, _) => Some(Note::Unsaved),
            (false, Some(Ok(()))) => Some(Note::Saved),
            (false, _) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::topdown::sprite::wears_dress;

    const START: Look = Look {
        hair: 0,
        hair_color: 2,
        skin: 2,
        shirt: 1,
        cap: false,
        glasses: false,
        beard: false,
    };

    /// An editor of a player whose look is [`START`].
    fn editor() -> LookEdit {
        let mut edit = LookEdit::new(START, false);
        edit.follow(START);
        edit
    }

    /// The same, with a new shirt picked.
    fn changed() -> LookEdit {
        let mut edit = editor();
        edit.choose(|look| look.shirt = 4);
        edit
    }

    #[test]
    fn the_editor_reaches_every_field_and_no_other() {
        let mut look = START;
        for part in Part::ALL {
            *part.of(&mut look) = part.count() - 1;
        }
        for extra in Extra::ALL {
            *extra.of(&mut look) = true;
        }
        assert!(look.in_range());
        // Written out: a field added to `Look` stops this from compiling.
        let last = Look {
            hair: 3,
            hair_color: 5,
            skin: 7,
            shirt: 7,
            cap: true,
            glasses: true,
            beard: true,
        };
        assert_eq!(look, last);
    }

    #[test]
    fn a_random_look_is_always_one_the_server_takes() {
        assert_eq!(random_look(|_| 0).shirt, 0);
        let highest = random_look(|n| n - 1);
        assert!(highest.in_range() && highest.cap && highest.glasses && highest.beard);
        // Each part has a roll of its own.
        let mut rolls = Vec::new();
        random_look(|n| {
            rolls.push(n);
            0
        });
        assert_eq!(rolls, [4, 6, 8, 8, 2, 2, 2]);
    }

    #[test]
    fn eight_turns_go_all_the_way_round() {
        let mut edit = editor();
        for left in [true, false] {
            let mut seen = Vec::new();
            for _ in Heading::ALL {
                edit.turn(left);
                seen.push(edit.facing());
            }
            assert_eq!(edit.facing(), 0);
            seen.sort_unstable();
            assert_eq!(seen, [0, 1, 2, 3, 4, 5, 6, 7]);
        }
        edit.turn(true);
        assert_eq!(FACINGS[edit.facing()], "look-facing-front-right");
        edit.turn(false);
        edit.turn(false);
        assert_eq!(FACINGS[edit.facing()], "look-facing-front-left");
    }

    #[test]
    fn less_motion_starts_standing_until_the_player_asks() {
        assert!(LookEdit::new(START, false).walking());
        let mut edit = LookEdit::new(START, true);
        assert!(!edit.walking());
        edit.walk(true);
        assert!(edit.walking());
        edit.start_over(true);
        assert!(!edit.walking());
        // The system's choice changed since the last opening.
        edit.start_over(false);
        assert!(edit.walking());
        edit.start_over(true);
        assert!(!edit.walking());
    }

    #[test]
    fn opening_again_faces_the_front() {
        let mut edit = editor();
        edit.face(3);
        edit.start_over(false);
        assert_eq!(FACINGS[edit.facing()], "look-facing-front");
    }

    #[test]
    fn the_dress_hint_shows_when_a_colour_would_be_a_dress() {
        for hair in 0..Look::HAIR_STYLES {
            for beard in [false, true] {
                let look = |shirt| Look {
                    hair,
                    beard,
                    shirt,
                    ..START
                };
                let some = (0..Look::SHIRT_COLORS).any(|shirt| wears_dress(&look(shirt)));
                assert_eq!(may_wear_dress(&look(0)), some, "{hair} {beard}");
            }
        }
    }

    #[test]
    fn choices_wait_for_save_and_cancel_drops_them() {
        let mut edit = editor();
        assert!(!edit.dirty());
        assert_eq!((edit.note(), edit.start_save()), (None, None));
        edit.choose(|look| look.shirt = 4);
        assert!(edit.dirty());
        assert_eq!(edit.note(), Some(Note::Unsaved));
        edit.cancel();
        assert_eq!((edit.draft(), edit.note()), (START, None));
        // Picked back by hand: nothing to save either.
        edit.choose(|look| look.shirt = 4);
        edit.choose(|look| look.shirt = START.shirt);
        assert!(!edit.dirty());
    }

    #[test]
    fn one_save_at_a_time() {
        let mut edit = changed();
        assert_eq!(edit.start_save(), Some(edit.draft()));
        assert!(edit.is_sending());
        assert_eq!((edit.note(), edit.start_save()), (None, None));
        edit.answered(Ok(()));
        assert!(!edit.is_sending() && !edit.dirty());
        assert_eq!(edit.note(), Some(Note::Saved));
        // The next choice takes the line away.
        edit.choose(|look| look.cap = true);
        assert_eq!(edit.note(), Some(Note::Unsaved));
    }

    #[test]
    fn a_refused_save_keeps_the_choices_and_can_be_sent_again() {
        for (why, key) in [
            (LookRefusal::Wait, "look-error-wait"),
            (LookRefusal::Network, "look-error-network"),
            (LookRefusal::Other, "look-error-generic"),
        ] {
            let mut edit = changed();
            let draft = edit.draft();
            edit.start_save();
            edit.answered(Err(why));
            assert_eq!(edit.draft(), draft);
            assert_eq!(edit.note().map(|note| note.face().0), Some(key));
            assert_eq!(edit.start_save(), Some(draft));
        }
    }

    /// The room hears of the new look before the save is answered, or after,
    /// or twice.
    #[test]
    fn the_rooms_word_on_your_own_save_changes_nothing_else() {
        let mut edit = changed();
        let sent = edit.start_save().expect("choices to save");
        edit.follow(sent);
        assert!(edit.is_sending());
        edit.answered(Ok(()));
        assert_eq!(edit.note(), Some(Note::Saved));
        edit.follow(sent);
        assert_eq!(edit.note(), Some(Note::Saved));
    }

    /// The same account saved a look in another tab.
    #[test]
    fn a_look_saved_elsewhere_keeps_the_choices_in_progress() {
        let other = Look { skin: 6, ..START };
        let mut edit = editor();
        edit.follow(other);
        assert_eq!((edit.draft(), edit.dirty()), (other, false));
        let mut edit = changed();
        let draft = edit.draft();
        edit.follow(other);
        assert_eq!((edit.draft(), edit.dirty()), (draft, true));
        edit.cancel();
        assert_eq!(edit.draft(), other);
    }

    #[test]
    fn a_choice_made_while_saving_is_still_unsaved_after() {
        let mut edit = changed();
        edit.start_save();
        edit.choose(|look| look.beard = true);
        edit.answered(Ok(()));
        assert!(edit.draft().beard);
        assert_eq!(edit.note(), Some(Note::Unsaved));
    }

    /// The shirt is on its way and the player takes the old one again. The
    /// room's word and the answer come in either order.
    #[test]
    fn going_back_while_saving_is_a_choice_that_stays() {
        for room_first in [true, false] {
            let mut edit = changed();
            let sent = edit.start_save().expect("choices to save");
            edit.choose(|look| look.shirt = START.shirt);
            if room_first {
                edit.follow(sent);
                assert_eq!(edit.draft(), START);
                edit.answered(Ok(()));
            } else {
                edit.answered(Ok(()));
                edit.follow(sent);
            }
            assert_eq!(edit.draft(), START, "room first: {room_first}");
            assert_eq!(edit.note(), Some(Note::Unsaved), "{room_first}");
            assert_eq!(edit.start_save(), Some(START), "{room_first}");
        }
        // The window opened again: what was chosen in the last one is gone.
        let mut edit = changed();
        let sent = edit.start_save().expect("choices to save");
        edit.choose(|look| look.shirt = START.shirt);
        edit.start_over(false);
        edit.follow(sent);
        assert_eq!((edit.draft(), edit.dirty()), (sent, false));
    }

    /// The window closed and opened again before the answer.
    #[test]
    fn an_answer_to_the_last_window_says_nothing_in_this_one() {
        for answer in [Ok(()), Err(LookRefusal::Network)] {
            let mut edit = changed();
            edit.start_save();
            edit.start_over(false);
            assert!(edit.is_sending(), "a second save cannot start");
            edit.answered(answer);
            assert!(!edit.is_sending());
            assert_eq!((edit.draft(), edit.note()), (START, None));
        }
        // And one nobody waits for.
        let mut edit = editor();
        edit.answered(Ok(()));
        assert_eq!(edit.note(), None);
    }

    /// A first look has no saved one to go back to.
    #[test]
    fn a_first_look_is_never_unsaved() {
        let mut edit = LookEdit::new(START, false);
        edit.choose(|look| look.hair = 3);
        assert!(!edit.dirty());
        assert_eq!((edit.note(), edit.start_save()), (None, None));
        assert_eq!(edit.draft().hair, 3);
    }
}
