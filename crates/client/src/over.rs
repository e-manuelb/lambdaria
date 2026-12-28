//! What stands over the game now, and what that decides for the whole map
//! (M4.6 Task 9): when it opens, when it closes, and who takes a key first.
//! No browser here, so the tests ask each rule on its own; `app.rs` fills in
//! [`Over`] from its signals.

/// The screens and windows that can cover the game, except the whole map.
// Book ch. 5 (structs): a new field does not compile until `app.rs` says
// where it comes from, so no window is forgotten.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Over {
    /// The page shows another screen than the game: loading, the start, a ban.
    pub other_screen: bool,
    /// The game went on in another tab.
    pub replaced: bool,
    /// The boat is crossing.
    pub at_sea: bool,
    pub dock: bool,
    pub profile: bool,
    /// The lessons, the backpack, a battle or the project.
    pub lessons: bool,
    /// A player's card or the menu of a chat line.
    pub card: bool,
    pub report: bool,
    pub legal: bool,
    /// The window of a mute or a ban.
    pub sanction: bool,
    /// The moderation panel.
    pub moderation: bool,
    /// The appearance editor of the first sign-in.
    pub first_look: bool,
}

/// What Esc closes, when it is one of the first five.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Esc {
    Legal,
    Sanction,
    /// The appearance editor of the first sign-in, back to its card.
    FirstLook,
    Map,
    /// The dock panel, or first the whole map open over it.
    Dock,
    /// None of them: whatever else is open.
    Rest,
}

impl Over {
    /// Whether the whole map gives way: it closes when one of these comes.
    pub fn any(self) -> bool {
        self != Over::default()
    }

    /// Whether "expand" opens the whole map. Tab still reaches the button
    /// behind some windows, and the map would open under them. Only a card
    /// or a menu gives way to the map.
    pub fn lets_map_open(self) -> bool {
        // Book ch. 5 (struct update): the same windows, without the card.
        let without_card = Over {
            card: false,
            ..self
        };
        !without_card.any()
    }

    /// Whether L, B and P open their windows.
    pub fn frees_letters(self, map_open: bool) -> bool {
        let taken = self.other_screen
            || self.legal
            || self.lessons
            || self.report
            || self.profile
            || self.sanction
            || self.moderation;
        !taken && !map_open
    }

    /// Whether the guest's notice waits for a panel to close.
    pub fn holds_guest_notice(self, map_open: bool) -> bool {
        self.lessons || map_open
    }

    /// Whether the dock is open with no window over it.
    pub fn dock_in_front(self) -> bool {
        let covered = self.legal || self.sanction || self.moderation || self.profile || self.report;
        self.dock && !covered
    }

    /// Who takes Esc.
    pub fn esc(self, map_open: bool) -> Esc {
        if self.legal {
            Esc::Legal
        } else if self.sanction {
            Esc::Sanction
        } else if self.first_look {
            Esc::FirstLook
        } else if map_open {
            Esc::Map
        } else if self.dock && !(self.moderation || self.profile || self.report) {
            // These stand over the dock's panel, so they go first. It can
            // open under them, when the walk to the boat ends.
            Esc::Dock
        } else {
            Esc::Rest
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Over = Over {
        other_screen: false,
        replaced: false,
        at_sea: false,
        dock: false,
        profile: false,
        lessons: false,
        card: false,
        report: false,
        legal: false,
        sanction: false,
        moderation: false,
        first_look: false,
    };

    /// Each thing alone over the game.
    #[rustfmt::skip]
    const EACH: [(&str, Over); 12] = [
        ("other_screen", Over { other_screen: true, ..NONE }),
        ("replaced", Over { replaced: true, ..NONE }),
        ("at_sea", Over { at_sea: true, ..NONE }),
        ("dock", Over { dock: true, ..NONE }),
        ("profile", Over { profile: true, ..NONE }),
        ("lessons", Over { lessons: true, ..NONE }),
        ("card", Over { card: true, ..NONE }),
        ("report", Over { report: true, ..NONE }),
        ("legal", Over { legal: true, ..NONE }),
        ("sanction", Over { sanction: true, ..NONE }),
        ("moderation", Over { moderation: true, ..NONE }),
        ("first_look", Over { first_look: true, ..NONE }),
    ];

    /// The names of what makes `rule` true, alone over the game.
    fn when(rule: impl Fn(Over) -> bool) -> Vec<&'static str> {
        // Book ch. 13 (closures): each test hands in its own rule.
        EACH.iter()
            .filter(|(_, over)| rule(*over))
            .map(|(name, _)| *name)
            .collect()
    }

    #[test]
    fn whole_map_closes_for_each_other_window() {
        assert!(!NONE.any());
        assert_eq!(when(Over::any), EACH.map(|(name, _)| name));
    }

    #[test]
    fn whole_map_opens_over_the_game_or_a_card() {
        assert!(NONE.lets_map_open());
        assert_eq!(when(Over::lets_map_open), ["card"]);
        // A card does not hide what is behind it.
        for (name, over) in EACH {
            let with_card = Over { card: true, ..over };
            assert_eq!(with_card.lets_map_open(), name == "card", "{name}");
        }
    }

    #[test]
    fn letters_wait_for_the_whole_map() {
        assert!(NONE.frees_letters(false));
        assert_eq!(
            when(|over| !over.frees_letters(false)),
            [
                "other_screen",
                "profile",
                "lessons",
                "report",
                "legal",
                "sanction",
                "moderation"
            ]
        );
        assert!(!NONE.frees_letters(true));
    }

    #[test]
    fn guest_notice_waits_for_the_whole_map() {
        assert!(!NONE.holds_guest_notice(false));
        assert_eq!(when(|over| over.holds_guest_notice(false)), ["lessons"]);
        assert!(NONE.holds_guest_notice(true));
    }

    #[test]
    fn esc_closes_the_whole_map_after_the_terms_and_a_sanction() {
        assert_eq!(NONE.esc(true), Esc::Map);
        assert_eq!(NONE.esc(false), Esc::Rest);
        for (name, over) in EACH {
            let (with_map, without) = match name {
                "legal" => (Esc::Legal, Esc::Legal),
                "sanction" => (Esc::Sanction, Esc::Sanction),
                "first_look" => (Esc::FirstLook, Esc::FirstLook),
                "dock" => (Esc::Map, Esc::Dock),
                _ => (Esc::Map, Esc::Rest),
            };
            assert_eq!(over.esc(true), with_map, "{name}");
            assert_eq!(over.esc(false), without, "{name}");
        }
        let both = Over {
            legal: true,
            sanction: true,
            ..NONE
        };
        assert_eq!(both.esc(true), Esc::Legal);
        // The terms, read over the first sign-in.
        let terms = Over {
            legal: true,
            first_look: true,
            ..NONE
        };
        assert_eq!(terms.esc(false), Esc::Legal);
    }

    #[test]
    fn dock_is_in_front_until_a_window_covers_it() {
        assert_eq!(when(Over::dock_in_front), ["dock"]);
        for (name, over) in EACH {
            let with_dock = Over { dock: true, ..over };
            let covers = ["profile", "report", "legal", "sanction", "moderation"];
            assert_eq!(with_dock.dock_in_front(), !covers.contains(&name), "{name}");
        }
    }

    #[test]
    fn esc_closes_what_stands_over_the_dock_first() {
        let dock = Over { dock: true, ..NONE };
        assert_eq!(dock.esc(false), Esc::Dock);
        let legal = Over {
            legal: true,
            ..dock
        };
        assert_eq!(legal.esc(false), Esc::Legal);
        for (name, over) in EACH {
            if ["moderation", "profile", "report"].contains(&name) {
                let with_dock = Over { dock: true, ..over };
                assert_eq!(with_dock.esc(false), Esc::Rest, "{name}");
            }
        }
    }
}
