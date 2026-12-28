//! One sort for the lists of the whole client.
//!
//! Why not `sort_by_key` at each place: a generic function is compiled once
//! for every type and closure it is used with, so each call put a whole copy
//! of the standard library's sort in the `.wasm` that every player downloads
//! (ADR 037). Here each place only turns its items into plain numbers, and
//! the numbers are sorted by `sort_keys`, which is not generic: one copy.

/// What an item is sorted by: four numbers, compared field by field, the
/// smaller first. A field that is not needed is 0, and a negated field puts
/// the larger first.
pub type Key = [i64; 4];

/// The indices `0..len` in the order of their keys. Equal keys keep the
/// order of their indices, as with the standard library's stable sorts.
// Book ch. 10 (generics): the compiler writes one copy of this function for
// each closure type (monomorphization), so it does as little as possible.
// Book ch. 13 (closures): every closure has a type of its own, and
// `impl Fn(usize) -> Key` accepts any that turns an index into a key.
pub fn order_by(len: usize, key: impl Fn(usize) -> Key) -> Vec<usize> {
    let mut keys: Vec<[i64; 5]> = (0..len)
        .map(|i| {
            let [a, b, c, d] = key(i);
            // The index comes last: it decides only between equal keys.
            [a, b, c, d, i as i64]
        })
        .collect();
    sort_keys(&mut keys);
    indices(&keys)
}

/// `items` in the order of their keys; equal keys keep the order they had.
pub fn sorted<T>(items: Vec<T>, key: impl Fn(&T) -> Key) -> Vec<T> {
    let order = order_by(items.len(), |i| key(&items[i]));
    // Book ch. 4 (ownership): an item cannot be moved out of the middle of a
    // vector, but `take` moves it out of an `Option` and leaves `None`. So
    // nothing is cloned, and `T` needs no `Clone`.
    let mut items: Vec<Option<T>> = items.into_iter().map(Some).collect();
    order.into_iter().filter_map(|i| items[i].take()).collect()
}

/// The only copy of the sort. No two keys are equal, as each ends with its
/// own index, so the smaller unstable sort gives the same order as a stable
/// one. `inline(never)` keeps the compiler from copying it into its callers.
#[inline(never)]
fn sort_keys(keys: &mut [[i64; 5]]) {
    keys.sort_unstable();
}

/// The index at the end of each key. Not generic either: one copy.
fn indices(keys: &[[i64; 5]]) -> Vec<usize> {
    keys.iter().map(|key| key[4] as usize).collect()
}

/// Made-up numbers for the tests that compare an order with the standard
/// library's: the same seed (not 0) always gives the same numbers.
#[cfg(test)]
pub struct Dice(pub u64);

#[cfg(test)]
impl Dice {
    /// A number from `from` up to, but not including, `to`.
    pub fn roll(&mut self, from: i32, to: i32) -> i32 {
        // A xorshift generator: three shifts mix the bits well enough here.
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        from + (self.0 % u64::from(to.abs_diff(from))) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_items_and_one_item() {
        assert!(order_by(0, |_| [0; 4]).is_empty());
        assert_eq!(order_by(1, |_| [7, 0, 0, 0]), [0]);
        assert!(sorted(Vec::<String>::new(), |_| [0; 4]).is_empty());
        assert_eq!(sorted(vec!["one"], |_| [7, 0, 0, 0]), ["one"]);
    }

    #[test]
    fn equal_keys_keep_their_order() {
        assert_eq!(order_by(50, |_| [3; 4]), (0..50).collect::<Vec<usize>>());
        let words = vec!["bb", "a", "cc", "d", "aa"];
        let by_length = sorted(words, |word| [word.len() as i64, 0, 0, 0]);
        assert_eq!(by_length, ["a", "d", "bb", "cc", "aa"]);
    }

    #[test]
    fn negative_keys_and_the_ends_of_i64() {
        let keys: [Key; 6] = [
            [0, i64::MAX, 0, 0],
            [i64::MAX, 0, 0, 0],
            [-1, 0, 0, 0],
            [i64::MIN, 0, 0, 0],
            [0, i64::MIN, 0, 1],
            [0, i64::MIN, 0, -1],
        ];
        assert_eq!(order_by(keys.len(), |i| keys[i]), [3, 2, 5, 4, 0, 1]);
    }

    #[test]
    fn items_that_cannot_be_cloned_are_moved() {
        // No `Clone` here on purpose.
        #[derive(Debug, PartialEq)]
        struct Ticket(i64);
        let tickets = vec![Ticket(2), Ticket(-5), Ticket(1)];
        assert_eq!(
            sorted(tickets, |ticket| [-ticket.0, 0, 0, 0]),
            [Ticket(2), Ticket(1), Ticket(-5)]
        );
    }

    #[test]
    fn same_order_as_the_standard_stable_sort() {
        let mut dice = Dice(1364);
        for _ in 0..300 {
            // Few different values, so most lists have many ties.
            let list: Vec<(i32, i32)> = (0..dice.roll(0, 90))
                .map(|_| (dice.roll(-3, 4), dice.roll(-2, 3)))
                .collect();
            let key = |&(a, b): &(i32, i32)| [i64::from(a), -i64::from(b), 0, 0];

            let mut expected: Vec<usize> = (0..list.len()).collect();
            expected.sort_by_key(|&i| (list[i].0, -list[i].1));
            assert_eq!(order_by(list.len(), |i| key(&list[i])), expected);

            // With its place in the list, each item can be told from its ties.
            let items: Vec<(usize, (i32, i32))> = list.into_iter().enumerate().collect();
            let mut expected = items.clone();
            expected.sort_by_key(|&(_, (a, b))| (a, -b));
            assert_eq!(sorted(items, |(_, pair)| key(pair)), expected);
        }
    }
}
