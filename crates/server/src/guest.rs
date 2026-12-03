//! Random names and looks for guests (ADR 012). Players can't type names in
//! M1, so every name comes from a fixed, safe list.

use std::hash::{BuildHasher, RandomState};

use lambdaria_shared::protocol::Look;

/// Animals spelled the same in Portuguese and English, so a name reads
/// right for every player in the plaza whatever their language.
const ANIMALS: [&str; 14] = [
    "Alpaca", "Anaconda", "Bonobo", "Condor", "Dingo", "Flamingo", "Hamster", "Iguana", "Jaguar",
    "Panda", "Piranha", "Puma", "Tapir", "Zebra",
];

/// A guest name such as "Panda 42": an animal and a number from 10 to 99.
/// Two guests may get the same name; their `PlayerId`s still differ.
pub fn name() -> String {
    let animal = ANIMALS[below(ANIMALS.len())];
    format!("{animal} {}", 10 + below(90))
}

/// A random look, every index below its count in [`Look`].
pub fn look() -> Look {
    let pick = |count: u8| below(usize::from(count)) as u8;
    Look {
        hair: pick(Look::HAIR_STYLES),
        hair_color: pick(Look::HAIR_COLORS),
        skin: pick(Look::SKIN_TONES),
        shirt: pick(Look::SHIRT_COLORS),
        // One guest in four wears each extra.
        cap: below(4) == 0,
        glasses: below(4) == 0,
        beard: below(4) == 0,
    }
}

/// A random number below `n` (which must not be 0).
///
/// `RandomState` is the random seed behind `HashMap`: each new one hashes
/// differently, so hashing a fixed value gives a fresh number each call
/// without a random-number dependency. It is fine for names and looks, not
/// for anything secret.
fn below(n: usize) -> usize {
    let random = RandomState::new().hash_one(0u8);
    (random % n as u64) as usize
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::protocol::MAX_NAME_CHARS;

    use super::*;

    #[test]
    fn names_are_short_and_from_the_list() {
        for _ in 0..1_000 {
            let name = name();
            assert!(name.chars().count() <= MAX_NAME_CHARS, "{name}");
            let (animal, number) = name.split_once(' ').unwrap();
            assert!(ANIMALS.contains(&animal), "{name}");
            let number: u32 = number.parse().unwrap();
            assert!((10..=99).contains(&number), "{name}");
        }
    }

    #[test]
    fn looks_stay_in_range() {
        for _ in 0..1_000 {
            let look = look();
            assert!(look.hair < Look::HAIR_STYLES);
            assert!(look.hair_color < Look::HAIR_COLORS);
            assert!(look.skin < Look::SKIN_TONES);
            assert!(look.shirt < Look::SHIRT_COLORS);
        }
    }

    #[test]
    fn names_vary() {
        let names: std::collections::HashSet<String> = (0..200).map(|_| name()).collect();
        assert!(names.len() > 50, "only {} distinct names", names.len());
    }
}
