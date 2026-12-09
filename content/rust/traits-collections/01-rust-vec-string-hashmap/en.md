+++
title = "Vec, String and HashMap"
npc = "Master Dália Almoxarife"
hello = [
  "Mind the shelves, they hold more than they look. A list that grows, text that counts in bytes, and a ledger that finds anything by its label.",
  "Today you learn how a Vec makes room, why a String will not hand you its third letter by number, and how a HashMap keeps a tally without looking twice.",
]
after = "Shelved, counted and found. You know which box holds what, and why the order of the labels is not a promise."

[techniques.reserve-the-capacity]
name = "Reserve the capacity"
desc = "When you know about how many items are coming, start with `Vec::with_capacity(n)`. The block is allocated once, instead of being moved each time it fills up."

[techniques.strings-are-bytes]
name = "Strings are bytes, not chars"
desc = "A `String` is UTF-8: `len()` counts bytes, and a slice must start and end on a char boundary. Walk text with `chars()` or `char_indices()`, and cut it with `get(a..b)` when the offsets are not certain."

[techniques.entry-not-get-then-insert]
name = "`entry` instead of get-then-insert"
desc = "To add to a count or fill a missing key, call `entry(key)` and finish with `or_insert`, `or_default` or `and_modify`. One lookup, and no `insert` that replaces a value by mistake."
+++

# `Vec<T>`: a list that grows

- A `Vec<T>` keeps many values of one type in a block of heap memory, and owns them.
- `len()` counts the items; `capacity()` counts the room before the block must grow.
- `v[i]` panics on a bad index, and `v.get(i)` returns an `Option`.

## ideia.md

```md
# `Vec<T>`: a list that grows
- A `Vec<T>` keeps many values of one type, one after another, in a block of heap memory. It owns them: when the `Vec` is dropped, so are its items.
- `Vec::new()` makes an empty list that has allocated nothing. `push` adds at the end. `pop` takes from the end and returns an `Option`, because the list may be empty.
- `len()` is how many items there are. `capacity()` is how many fit before the block must grow.
- A push into a full block makes the `Vec` allocate a bigger one and move every item. `Vec::with_capacity(n)` reserves room for `n` items at once, so `n` pushes never move them.
- `v[i]` panics when `i` is out of range. `v.get(i)` returns an `Option<&T>`: `None` for a missing item, and no crash.
- Use `v[i]` when the index is known to be valid, and `get` when it comes from a user, a file or a calculation.
- See Rust Book ch. 8.1.
```

## shelf_stock.rs

```rust
fn main() {
    let mut shelf: Vec<u32> = Vec::new();
    println!("{} {}", shelf.len(), shelf.capacity());
    for crate_id in [7, 3, 9, 4] {
        shelf.push(crate_id);
    }
    println!("{:?} {}", shelf, shelf.len());
    let mut roomy = Vec::with_capacity(8);
    let before = roomy.capacity();
    for crate_id in 1..=8 {
        roomy.push(crate_id);
    }
    println!("{} {}", roomy.capacity() == before, before >= 8);
    println!("{:?}", roomy.pop());
}
```

```output
0 0
[7, 3, 9, 4] 4
true true
Some(8)
```

```notes
3 = "A new `Vec` has no room yet: length 0, capacity 0."
5 = "`push` adds each id at the end."
8 = "`with_capacity(8)` reserves room for 8 items first."
13 = "The first `true`: the capacity is the same after 8 pushes, so the block never moved. The second: it was at least 8."
14 = "`pop` returns the last item inside an `Option`."
```

## safe_lookup.rs

```rust
fn main() {
    let ranks = vec![10, 20, 30];
    println!("{:?}", ranks.get(1));
    println!("{:?}", ranks.get(5));
    let third = ranks.get(2).copied().unwrap_or(0);
    println!("{third}");
    let slot = 5;
    println!("{}", ranks[slot]);
}
```

```output
Some(20)
None
30

thread 'main' panicked at safe_lookup.rs:8:25:
index out of bounds: the len is 3 but the index is 5
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
3 = "`get(1)` finds the second item and wraps it in `Some`."
4 = "`get(5)` finds nothing: `None`, and the program goes on."
5 = "`copied` makes an `Option<i32>` from the `Option<&i32>`, and `unwrap_or(0)` gives a default."
8 = "Index 5 on a list of three: the program panics here."
```

## incidente-indice-fora.log

{{quiz:c1-incident-1}}

# `String` is UTF-8 bytes

- A `String` owns text stored as UTF-8 bytes, and `&str` is a borrowed view of them.
- `len()` counts bytes, and `chars()` walks characters.
- A slice must start and end on a char boundary, or the program panics.

## ideia.md

```md
# `String` is UTF-8 bytes
- A `String` owns text, stored as UTF-8 bytes. A `&str` is a borrowed view of such bytes.
- UTF-8 uses 1 byte for the ASCII letters and 2 to 4 bytes for the others: `é` takes 2. So `len()` counts bytes, not letters.
- `s.chars()` walks the characters, and `s.chars().count()` counts them. `s.char_indices()` gives each char with the byte offset where it starts.
- There is no `s[0]`. One number cannot say both "byte" and "char", and finding the nth char means reading from the start. The compiler refuses with error E0277.
- A slice `&s[a..b]` takes byte offsets, and both must sit on char boundaries. Cut inside a char and the program panics: "byte index 4 is not a char boundary".
- `s.get(a..b)` returns `None` for a bad cut, and `s.is_char_boundary(i)` asks first.
- To keep the first n characters, do not slice: `s.chars().take(n).collect::<String>()`.
- Text is also Unicode: a letter with an accent may be one char or two. Rust stops at the char.
- See Rust Book ch. 8.2.
```

## bytes_and_chars.rs

```rust
fn main() {
    let word = "café";
    println!("{} {}", word.len(), word.chars().count());
    for (offset, letter) in word.char_indices() {
        println!("{offset} {letter}");
    }
    println!("{:?}", word.get(0..3));
    println!("{:?}", word.get(0..4));
    println!("{}", word.is_char_boundary(4));
}
```

```output
5 4
0 c
1 a
2 f
3 é
Some("caf")
None
false
```

```notes
3 = "`café` has 5 bytes, because `é` takes two, but only 4 chars."
4 = "`char_indices` gives each char and the byte offset where it starts."
7 = "Bytes 0 to 3 end right before the `é`: a valid cut."
8 = "Byte 4 is the middle of the `é`. `get` returns `None`, where `&word[0..4]` would panic."
9 = "A boundary is an offset where a char starts, or where the text ends."
```

## letters_by_position.rs

```rust
fn main() {
    let word = String::from("café");
    println!("{:?}", word.chars().nth(3));
    println!("{:?}", word.bytes().nth(3));
    println!("{:?}", word.chars().last());
    println!("{}", word.to_uppercase());
    let first_two: String = word.chars().take(2).collect();
    println!("{first_two}");
}
```

```output
Some('é')
Some(195)
Some('é')
CAFÉ
ca
```

```notes
3 = "`chars().nth(3)` counts characters from the start: the fourth one is `é`."
4 = "`bytes().nth(3)` is the fourth byte, 195: the first of the two bytes of `é`."
7 = "`take(2)` keeps two chars and `collect` builds a new `String`: no slice, no panic."
```

## armadilha.rs

{{quiz:c2-trap-1}}

# `HashMap<K, V>`: find by key

- A `HashMap<K, V>` finds a value by its key, however big the map is.
- `insert` replaces the value of an existing key, and `get` returns an `Option`.
- `entry` looks the key up once, and fills it only if it is missing.

## ideia.md

```md
# `HashMap<K, V>`: find by key
- A `HashMap<K, V>` stores pairs, and a key leads to its value fast, however many pairs there are. Keys must implement `Eq` and `Hash`.
- `insert(key, value)` adds a pair. If the key was there, it replaces the value and returns the old one as `Some`, with no warning.
- `get(&key)` returns an `Option<&V>`. `map[&key]` panics on a missing key.
- The map owns its keys and values: a `String` key is moved in, so clone it first if you still need it.
- `entry(key)` finds the slot once. `or_insert(v)` gives a `&mut V` and puts `v` there if the key is new. `or_default()` starts from the default value, and `and_modify(f)` changes an old one.
- Looking up and then inserting is two lookups, and an `insert` in the wrong branch resets a value. To count: `*map.entry(word).or_insert(0) += 1`.
- See Rust Book ch. 8.3.
```

## word_tally.rs

```rust
use std::collections::HashMap;

fn main() {
    let text = "ink pen ink map pen ink";
    let mut tally: HashMap<&str, u32> = HashMap::new();
    for word in text.split_whitespace() {
        *tally.entry(word).or_insert(0) += 1;
    }
    let mut pairs: Vec<_> = tally.iter().collect();
    pairs.sort();
    println!("{pairs:?}");
    println!("{:?} {:?}", tally.get("ink"), tally.get("quill"));
    println!("{:?}", tally.insert("map", 10));
}
```

```output
[("ink", 3), ("map", 1), ("pen", 2)]
Some(3) None
Some(1)
```

```notes
5 = "A map from each word to a count. The keys are `&str` borrowed from `text`."
7 = "`entry` looks the word up once, and `or_insert(0)` starts a new word at 0."
9 = "`iter()` walks the pairs in no promised order, so they are collected..."
10 = "...and sorted: the output is the same on every run."
12 = "`get` returns an `Option<&u32>`: `Some(3)`, or `None` for a word never added."
13 = "`insert` on an existing key replaces the value and returns the old one."
```

## moved_key.rs

```rust
use std::collections::HashMap;

fn main() {
    let mut owners: HashMap<String, u32> = HashMap::new();
    let name = String::from("lia");
    owners.insert(name, 1);
    println!("{name}");
}
```

```output
error[E0382]: borrow of moved value: `name`
 --> moved_key.rs:7:16
  |
5 |     let name = String::from("lia");
  |         ---- move occurs because `name` has type `String`, which does not implement the `Copy` trait
6 |     owners.insert(name, 1);
  |                   ---- value moved here
7 |     println!("{name}");
  |                ^^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
6 |     owners.insert(name.clone(), 1);
  |                       ++++++++

For more information about this error, try `rustc --explain E0382`.
error: could not compile `moved_key` (bin "moved_key") due to 1 previous error
```

```notes
6 = "`insert` takes the `String` key by value: it moves into the map."
7 = "`name` has no value now, so the build stops."
```

## incidente-contagem-zerada.log

{{quiz:c3-incident-1}}

# Sets, ordered maps and the order of a `HashMap`

- A `HashMap` or a `HashSet` promises no order, and the order can change between runs.
- `BTreeMap` and `BTreeSet` keep their keys sorted.
- A set keeps each value once, and `insert` says whether it was new.

## ideia.md

```md
# Sets, ordered maps and the order of a `HashMap`
- A `HashMap` or a `HashSet` promises no iteration order. It depends on a random seed chosen when the program starts, so the next run can print the same pairs in another order.
- For a stable output, collect the keys and sort them, or use a sorted collection.
- `BTreeMap<K, V>` and `BTreeSet<T>` keep their keys sorted, so they need `Ord`. Iteration is in order, and `first_key_value` comes with it.
- A set keeps each value once. `insert` returns `true` if the value was new, `false` if not. `union`, `intersection` and `difference` return iterators over the result.
- See it in Lambdaria: `Progress` in `crates/shared/src/progress.rs` keeps its chapters in a `BTreeMap<MasterId, ChapterProgress>` and its bosses in a `BTreeSet<BossId>`, so its entries always come in the same order.
- See Rust Book ch. 8.3.
```

## sorted_ledger.rs

```rust
use std::collections::{BTreeMap, BTreeSet};

fn main() {
    let mut ledger = BTreeMap::new();
    for (item, qty) in [("rope", 4), ("lamp", 2), ("anvil", 1), ("lamp", 5)] {
        ledger.insert(item, qty);
    }
    println!("{ledger:?}");
    println!("{:?}", ledger.first_key_value());
    let old = BTreeSet::from(["rope", "lamp", "anvil"]);
    let new = BTreeSet::from(["lamp", "chain", "anvil"]);
    println!("{:?}", old.intersection(&new).collect::<Vec<_>>());
    println!("{:?}", new.difference(&old).collect::<Vec<_>>());
}
```

```output
{"anvil": 1, "lamp": 5, "rope": 4}
Some(("anvil", 1))
["anvil", "lamp"]
["chain"]
```

```notes
6 = "`lamp` appears twice: the second `insert` replaces 2 with 5."
8 = "A `BTreeMap` prints its keys sorted, whatever the order of the inserts."
9 = "`first_key_value` gives the smallest key and its value."
12 = "`intersection`: the items in both sets, in order."
13 = "`difference`: the items in `new` that are not in `old`."
```

## hash_order.rs

```rust
use std::collections::{HashMap, HashSet};

fn main() {
    let first = HashMap::from([("a", 1), ("b", 2), ("c", 3)]);
    let second = HashMap::from([("c", 3), ("a", 1), ("b", 2)]);
    println!("{}", first == second);
    let mut keys: Vec<_> = first.keys().copied().collect();
    keys.sort();
    println!("{keys:?}");
    let mut seen = HashSet::new();
    println!("{} {}", seen.insert("rope"), seen.insert("rope"));
    println!("{}", seen.len());
}
```

```output
true
["a", "b", "c"]
true false
1
```

```notes
6 = "Same pairs, built in another order: the maps are equal."
7 = "The keys come out in no promised order..."
8 = "...so they are sorted before they are shown."
11 = "`insert` on a set returns `true` the first time and `false` when the value was there."
```

## incidente-ordem-muda.log

{{quiz:c4-incident-1}}

# Extra: `VecDeque` and choosing a collection

- `VecDeque<T>` is a queue that is fast at both ends.
- Each collection answers a different question.
- Start with a `Vec`, and change when you have a reason.

## ideia.md

```md
# Extra: `VecDeque` and choosing a collection
- A `Vec` is fast at the end and slow at the front: `remove(0)` shifts every other item one place.
- `VecDeque<T>` is a growable ring: `push_back`, `pop_front`, `push_front` and `pop_back` all take the same short time. It is the usual queue, first in and first out.
- A `VecDeque` can be indexed like a `Vec` (`queue[0]`), and iterated in order. Its items may sit in two pieces in memory, so it has no slice of the whole until you call `make_contiguous`.
- Which collection to use depends on the question you ask the most:
  - items in the order they came, grown at the end: `Vec`;
  - a line to wait in: `VecDeque`;
  - the value for a label: `HashMap`;
  - the same, with the labels in order, or a range of labels: `BTreeMap`;
  - "have I seen this before?": `HashSet`, or `BTreeSet` for sorted output.
- Start with a `Vec`. For a short list, running through it with `contains` is often as fast as a hash, and it keeps the order.
- Change when the question changes: many lookups by key, a queue that loses its head, output that must be sorted.
- See Rust Book ch. 8.
```

```panel
kind = "table"
title = "Which collection"
header = ["You need", "Use"]
rows = [
  ["order of arrival", "`Vec`"],
  ["a line to wait in", "`VecDeque`"],
  ["a value by its key", "`HashMap`"],
  ["keys in order, or a range", "`BTreeMap`"],
  ["each value once", "`HashSet`, `BTreeSet`"],
]
```

## order_queue.rs

```rust
use std::collections::VecDeque;

fn main() {
    let mut queue = VecDeque::new();
    queue.push_back("nails");
    queue.push_back("rope");
    queue.push_front("urgent lamp");
    println!("{queue:?}");
    while let Some(order) = queue.pop_front() {
        println!("serving {order}");
        if order == "nails" {
            queue.push_back("nails again");
        }
    }
    println!("{}", queue.len());
}
```

```output
["urgent lamp", "nails", "rope"]
serving urgent lamp
serving nails
serving rope
serving nails again
0
```

```notes
5 = "`push_back` joins the end of the line."
7 = "`push_front` cuts the line: the front is as cheap as the back."
9 = "`pop_front` takes the first in line, or gives `None` when it is empty, and that ends the loop."
12 = "A new order can join while the loop runs: it goes to the back."
```

## pick_one.rs

```rust
use std::collections::BTreeSet;

fn main() {
    let arrivals = ["rope", "lamp", "rope", "chain", "lamp", "rope"];
    let mut as_vec = Vec::new();
    for item in arrivals {
        if !as_vec.contains(&item) {
            as_vec.push(item);
        }
    }
    let as_set: BTreeSet<_> = arrivals.into_iter().collect();
    println!("{as_vec:?}");
    println!("{as_set:?}");
    println!("{}", as_vec.len() == as_set.len());
}
```

```output
["rope", "lamp", "chain"]
{"chain", "lamp", "rope"}
true
```

```notes
7 = "`contains` on a `Vec` reads item by item. For a short list, that is fine."
11 = "`collect` into a `BTreeSet` drops the repeats and sorts what is left."
12 = "The `Vec` keeps the order of arrival."
13 = "The set shows the same items sorted: another order, the same count."
```
