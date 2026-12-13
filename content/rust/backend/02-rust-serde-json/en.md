+++
title = "Serde and JSON"
npc = "Master Aurélio Malote"
hello = [
  "Welcome to the Pouch Agency. Everything that crosses this counter becomes text in an envelope, travels, and has to come back exactly as it was, even when the sender is from another era.",
  "Today you learn to tie Rust types to JSON with serde, to settle names and optional fields, to tag enums, and to version the envelope without breaking whoever still uses the old format.",
]
after = "Seal holds. The text came back as the right type, no field vanished without notice, and the old client kept reading."

[techniques.derive-and-parse-into-types]
name = "Derive, and parse into types"
desc = "`#[derive(Serialize, Deserialize)]` ties a type to JSON. Parse the input straight into a type of your own, and let field and type errors show up at the edge, instead of spreading `Value` through the program."

[techniques.state-the-field-contract]
name = "State the field contract"
desc = "Use `rename_all` for names, `default` for a missing field, `skip_serializing_if` for what is empty, and `deny_unknown_fields` when silently ignoring a key would hide a mistake."

[techniques.tag-enums-and-version-envelopes]
name = "Tag enums and version the envelope"
desc = "Choose on purpose how an enum looks in JSON (`tag`, `content` or `untagged`), and wrap every message in an envelope with a version. A new field is born with `default`, so the old client stays valid."
+++

# Derive and `serde_json`

- `#[derive(Serialize, Deserialize)]` ties a struct to JSON.
- `to_string` writes the text, and `from_str` reads it into a type and returns a `Result`.
- `Value` accepts any JSON, but a type of yours refuses what does not fit.

## ideia.md

```md
# Derive and `serde_json`
- `serde` keeps two subjects apart: your type and the text format. `#[derive(Serialize, Deserialize)]` writes the code that joins them, and `serde_json` is the JSON format.
- `serde_json::to_string(&value)` returns the text. `serde_json::from_str::<T>(text)` returns `Result<T, Error>`, where `T` is the type you want back. The first example writes a struct and reads it back.
- Every field must be serializable too. `u32`, `String`, `Vec<T>`, `Option<T>` and your own types with `derive` already are, and a field without the trait is a compile error, not a surprise at run time.
- A field's name becomes the JSON key. A key that is left over in the text is ignored by default, and a missing one is an error unless you say otherwise (next chapter).
- `serde_json::Value` holds any JSON, untyped. It is fine for peeking at something unknown, but it postpones the error: in the second example, text where a number was wanted passes as a `Value` and is refused as a `u32`.
- The error from `from_str` says what it expected, what it found, the line and the column. Treat it as an ordinary value: return it to the caller or answer the client, instead of an `unwrap` on input that came from outside.
- See it in Lambdaria: `encode` and `decode` in `crates/shared/src/protocol.rs` wrap `to_string` and `from_str`, and `decode` returns a `DecodeError` instead of panicking.
- See the Rust Book, ch. 10.
```

## parcel_round_trip.rs

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Parcel {
    code: u32,
    destination: String,
    weight_g: u32,
}

fn main() {
    let package = Parcel { code: 17, destination: String::from("High Harbor"), weight_g: 480 };
    let text = serde_json::to_string(&package).unwrap();
    println!("{text}");
    let back: Parcel = serde_json::from_str(&text).unwrap();
    println!("{back:?}");
}
```

```output
{"code":17,"destination":"High Harbor","weight_g":480}
Parcel { code: 17, destination: "High Harbor", weight_g: 480 }
```

```notes
3 = "`derive` writes the code that ties this struct to JSON."
12 = "`to_string` writes the text, and the keys are the field names."
14 = "`from_str` returns a `Result`, and the annotated type says what to read."
```

## wrong_type.rs

```rust
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
struct Parcel {
    code: u32,
    destination: String,
}

fn main() {
    let text = r#"{"code": "17", "destination": "High Harbor"}"#;
    let loose: Value = serde_json::from_str(text).unwrap();
    println!("loose: {}", loose["code"]);
    match serde_json::from_str::<Parcel>(text) {
        Ok(parcel) => println!("{parcel:?}"),
        Err(error) => println!("error: {error}"),
    }
}
```

```output
loose: "17"
error: invalid type: string "17", expected u32 at line 1 column 13
```

```notes
12 = "As a `Value`, any JSON is accepted, even text where a number was wanted."
14 = "As `Parcel`, the same text is refused, with the field, the type and the position."
```

# Names, defaults and extra fields

- `rename_all` and `rename` adjust the JSON keys without changing the Rust names.
- `default` fills in a missing field, and `skip_serializing_if` leaves out what is empty.
- `deny_unknown_fields` refuses an unknown key instead of ignoring it.

## ideia.md

```md
# Names, defaults and extra fields
- Rust uses `snake_case` and a lot of JSON uses `camelCase`. `#[serde(rename_all = "camelCase")]` translates every key of the struct, and `rename` changes just one. The Rust name stays.
- When reading, a missing field is an error, unless it is an `Option<T>` or has `#[serde(default)]`. `default` uses the type's `Default`, and `default` with a path calls your function, like `default_boxes`.
- When writing, `skip_serializing_if` with `Option::is_none` or `Vec::is_empty` leaves the key out when the value is empty. `default` reads it back as empty.
- By default, a key the struct does not know is ignored without a word. That lets the reader accept new fields, but it hides typos: in the last example `wieght_g` vanishes and its value is never read.
- `#[serde(deny_unknown_fields)]` makes the read fail and list the expected keys. Use it where your own code controls the input, such as a config file, and an extra key is almost always a mistake. Do not use it where the sender may be newer than you.
- See it in Lambdaria: `RoomName` in `crates/shared/src/protocol.rs` keeps `place` with `default` and `skip_serializing_if`, so old and new senders understand each other.
```

## names_and_defaults.rs

```rust
use serde::Deserialize;

fn default_boxes() -> u32 {
    1
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Order {
    postal_code: String,
    #[serde(default)]
    urgent: bool,
    #[serde(default = "default_boxes")]
    boxes: u32,
}

fn main() {
    let short = r#"{"postalCode": "40010"}"#;
    let full = r#"{"postalCode": "40010", "urgent": true, "boxes": 3}"#;
    println!("{:?}", serde_json::from_str::<Order>(short).unwrap());
    println!("{:?}", serde_json::from_str::<Order>(full).unwrap());
}
```

```output
Order { postal_code: "40010", urgent: false, boxes: 1 }
Order { postal_code: "40010", urgent: true, boxes: 3 }
```

```notes
8 = "`rename_all` turns the keys of `postal_code` into `postalCode`."
11 = "Without the key, `urgent` becomes `false`, the `Default` of `bool`."
13 = "`default` with a path calls your function when the key is missing."
```

## skip_empty.rs

```rust
use serde::Serialize;

#[derive(Serialize)]
struct Receipt {
    code: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    stamps: Vec<String>,
    #[serde(rename = "paid")]
    settled: bool,
}

fn main() {
    let empty = Receipt { code: 5, note: None, stamps: vec![], settled: true };
    let full = Receipt {
        code: 6,
        note: Some(String::from("fragile")),
        stamps: vec![String::from("A"), String::from("B")],
        settled: false,
    };
    println!("{}", serde_json::to_string(&empty).unwrap());
    println!("{}", serde_json::to_string(&full).unwrap());
}
```

```output
{"code":5,"paid":true}
{"code":6,"note":"fragile","stamps":["A","B"],"paid":false}
```

```notes
6 = "With `None`, the `note` key is not even written."
8 = "An empty vector is left out too."
10 = "`rename` changes only this key: `settled` comes out as `paid`."
```

## unknown_field.rs

```rust
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Loose {
    code: u32,
    weight_g: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Strict {
    code: u32,
    weight_g: u32,
}

fn main() {
    let text = r#"{"code": 9, "weight_g": 300, "wieght_g": 450}"#;
    println!("{:?}", serde_json::from_str::<Loose>(text).map_err(|e| e.to_string()));
    println!("{:?}", serde_json::from_str::<Strict>(text).map_err(|e| e.to_string()));
}
```

```output
Ok(Loose { code: 9, weight_g: 300 })
Err("unknown field `wieght_g`, expected `code` or `weight_g` at line 1 column 39")
```

```notes
4 = "This struct ignores keys it does not know, so `wieght_g` passes without a word."
10 = "With `deny_unknown_fields` the read fails and lists the expected keys."
```

# Enums: tagging styles

- The external style, the default, writes the variant name as a key.
- `tag` puts the name inside the object, and `tag` with `content` keeps it apart from the data.
- `untagged` writes no name at all and tries each variant, in order.

## ideia.md

```md
# Enums: tagging styles
- An enum has to say which variant the JSON carries. `serde` has four styles, and changing it changes the JSON every client reads.
- External, the default: `{"Delivered":{"code":8}}`, and a variant with no data becomes just the string `"Lost"`. The first example shows both shapes.
- Internal, `#[serde(tag = "kind")]`: the name goes in a `kind` key next to the fields. It only accepts struct and data-less variants, not a tuple variant with a single number.
- Adjacent, `tag = "kind", content = "data"`: the name and the data sit in two keys, `{"kind":"weight","data":480}`. It accepts variants of any shape.
- Untagged, `#[serde(untagged)]`: nothing marks the variant. `serde` tries each in order and keeps the first that fits, so the order matters, and the error is vague, as the last example shows.
- `rename_all = "snake_case"` applies to variant names too. A tag that does not exist gives `unknown variant`, with the list of known ones, and that is the error a server can turn into an invalid-message reply.
- See it in Lambdaria: `ClientMsg` and `ServerMsg` in `crates/shared/src/protocol.rs` use `#[serde(tag = "type", rename_all = "snake_case")]`.
- See the Rust Book, ch. 6.
```

## internal_tag.rs

```rust
use serde::Serialize;

#[derive(Serialize)]
enum Plain {
    Delivered { code: u32 },
    Lost,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Internal {
    Delivered { code: u32 },
    Lost,
}

fn main() {
    println!("{}", serde_json::to_string(&Plain::Delivered { code: 8 }).unwrap());
    println!("{}", serde_json::to_string(&Plain::Lost).unwrap());
    println!("{}", serde_json::to_string(&Internal::Delivered { code: 8 }).unwrap());
    println!("{}", serde_json::to_string(&Internal::Lost).unwrap());
}
```

```output
{"Delivered":{"code":8}}
"Lost"
{"kind":"delivered","code":8}
{"kind":"lost"}
```

```notes
4 = "Default: the variant name becomes the key, or just a string when there is no data."
10 = "`tag` puts the name in a `kind` key, inside the same object."
```

## adjacent_tag.rs

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "data", rename_all = "snake_case")]
enum Notice {
    Weight(u32),
    Destination(String),
    Close,
}

fn main() {
    for notice in [Notice::Weight(480), Notice::Destination(String::from("South Quay")), Notice::Close] {
        let text = serde_json::to_string(&notice).unwrap();
        let back: Notice = serde_json::from_str(&text).unwrap();
        println!("{text} -> {back:?}");
    }
}
```

```output
{"kind":"weight","data":480} -> Weight(480)
{"kind":"destination","data":"South Quay"} -> Destination("South Quay")
{"kind":"close"} -> Close
```

```notes
4 = "`tag` and `content` split the name and the data into two keys."
6 = "A tuple variant with a single number fits here, which `tag` alone does not accept."
8 = "A variant with no data writes only the tag."
```

## untagged.rs

```rust
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Command {
    Open { door: u8 },
    Close { door: u8 },
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Reading {
    Number(i64),
    Text(String),
}

fn main() {
    let unknown = r#"{"kind": "lock", "door": 2}"#;
    println!("{:?}", serde_json::from_str::<Command>(unknown).map_err(|e| e.to_string()));
    println!("{:?}", serde_json::from_str::<Reading>("42").map_err(|e| e.to_string()));
    println!("{:?}", serde_json::from_str::<Reading>(r#""forty""#).map_err(|e| e.to_string()));
    println!("{:?}", serde_json::from_str::<Reading>("[42]").map_err(|e| e.to_string()));
}
```

```output
Err("unknown variant `lock`, expected `open` or `close` at line 1 column 15")
Ok(Number(42))
Ok(Text("forty"))
Err("data did not match any variant of untagged enum Reading")
```

```notes
4 = "A tag outside the list gives `unknown variant` and shows the known ones."
11 = "`untagged` writes and reads no tag: it tries each variant in order."
22 = "No variant fits, and the error does not say which field failed."
```

# Versioned envelopes and compatibility

- An envelope `{ v, msg }` lets you read the version before deciding how to read the rest.
- `IgnoredAny` reads the header without keeping the message.
- A new field must be born with `default`, or the old client breaks.

## ideia.md

```md
# Versioned envelopes and compatibility
- Readers and writers rarely upgrade together. An envelope, `{"v":2,"msg":{...}}`, puts the version in a fixed place and the message inside, and `Envelope<T>` fits any message type.
- Two passes avoid the wrong error. The first reads `Envelope<IgnoredAny>`: it checks that `msg` is valid JSON, but keeps nothing. If `v` is not the expected one, refuse the version. Only then does the second pass read `Envelope<Message>`.
- Without them, a future message with an unknown variant would look malformed, hiding the version problem. In the last example, the `track` message is refused by version with `v` 3 and by shape with `v` 2.
- Backward: data from the old version stays readable if the change only adds. A new field gets `#[serde(default)]` (or is an `Option`), and `V2` reads the text without `insured`.
- Forward: the old reader ignores the key it does not know, as `V1` does. `deny_unknown_fields` on a type that crosses versions takes this tolerance away.
- A new required field, like `priority` in `V3`, makes old JSON fail with `missing field`. If the change is not just an addition, raise `v`.
- See it in Lambdaria: `Envelope`, `decode` and `PROTOCOL_VERSION` in `crates/shared/src/protocol.rs` (ADR 002) make these two passes.
- See the Rust Book, ch. 10.
```

## versioned_envelope.rs

```rust
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

const VERSION: u16 = 2;

#[derive(Debug, Serialize, Deserialize)]
struct Envelope<T> {
    v: u16,
    msg: T,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Message {
    Post { code: u32 },
    Cancel { code: u32 },
}

fn read(text: &str) -> Result<Message, String> {
    let header: Envelope<IgnoredAny> = serde_json::from_str(text).map_err(|_| "malformed".to_string())?;
    if header.v != VERSION {
        return Err(format!("version {} not supported", header.v));
    }
    let envelope: Envelope<Message> = serde_json::from_str(text).map_err(|_| "malformed".to_string())?;
    Ok(envelope.msg)
}

fn main() {
    let outgoing = Envelope { v: VERSION, msg: Message::Post { code: 31 } };
    println!("{}", serde_json::to_string(&outgoing).unwrap());
    println!("{:?}", read(r#"{"v":2,"msg":{"kind":"cancel","code":31}}"#));
    println!("{:?}", read(r#"{"v":3,"msg":{"kind":"track","code":31}}"#));
    println!("{:?}", read(r#"{"v":2,"msg":{"kind":"track","code":31}}"#));
}
```

```output
{"v":2,"msg":{"kind":"post","code":31}}
Ok(Cancel { code: 31 })
Err("version 3 not supported")
Err("malformed")
```

```notes
20 = "First pass: checks `v` and that `msg` is JSON, keeping nothing."
32 = "Version 3: refused by version, though the variant does not exist."
```

## old_client.rs

```rust
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct V1 {
    code: u32,
    destination: String,
}

#[derive(Debug, Deserialize)]
struct V2 {
    code: u32,
    destination: String,
    #[serde(default)]
    insured: bool,
}

#[derive(Debug, Deserialize)]
struct V3 {
    code: u32,
    destination: String,
    priority: u8,
}

fn main() {
    let old = r#"{"code": 4, "destination": "New Town"}"#;
    let new = r#"{"code": 4, "destination": "New Town", "insured": true}"#;
    println!("{:?}", serde_json::from_str::<V1>(new).map_err(|e| e.to_string()));
    println!("{:?}", serde_json::from_str::<V2>(old).map_err(|e| e.to_string()));
    println!("{:?}", serde_json::from_str::<V3>(old).map_err(|e| e.to_string()));
}
```

```output
Ok(V1 { code: 4, destination: "New Town" })
Ok(V2 { code: 4, destination: "New Town", insured: false })
Err("missing field `priority` at line 1 column 38")
```

```notes
4 = "`V1` is the old reader: it ignores the `insured` key, which it does not know."
13 = "`default` lets `V2` read JSON written before `insured` existed."
21 = "`V3` requires the new key, and the old JSON fails with `missing field`."
```

## armadilha.rs

{{quiz:c4-trap-1}}

# Extra: borrowed reading and `flatten`

- A `&str` field can point into the input text, with no copy.
- An escape in the JSON forces a copy, and `Cow` with `#[serde(borrow)]` accepts both cases.
- `flatten` merges the fields of a struct, or of a map, into the same object.

## ideia.md

```md
# Extra: borrowed reading and `flatten`
- `from_str` accepts a type with a reference: `struct Label<'a> { name: &'a str }`. The `&str` points inside the input text, with no allocation, so `Label` cannot outlive the text. It is the opposite of `DeserializeOwned`, which `decode` asks for because the result must not depend on the text it received.
- You can only borrow when the text in the JSON equals the bytes. With an escape (`\"`, `\n`, `\u00e9`) the text has to be rebuilt, and there is no contiguous piece of the original to point at. The read fails with "expected a borrowed string", as the first example shows for a name with quotes.
- `Cow<'a, str>` with `#[serde(borrow)]` solves it: it borrows when it can (`Cow::Borrowed`) and allocates only when there is an escape (`Cow::Owned`). The example checks that.
- Borrowing pays when the input text lives long enough and the copy is costly, as in batch processing. For a message handed to another task, the owned type is simpler.
- `#[serde(flatten)]` on a field brings its keys up to the parent's level. A flattened struct, like `seal`, reuses a group of fields across types. A flattened `BTreeMap<String, Value>` collects the keys left over, and writing returns them in order.
- Two cautions: `flatten` does not combine with `deny_unknown_fields`, and the leftovers map hides a typo, like the ignored key of chapter 2.
- See the Rust Book, ch. 10.
```

## borrowed_text.rs

```rust
use serde::Deserialize;
use std::borrow::Cow;

#[derive(Debug, Deserialize)]
struct Label<'a> {
    name: &'a str,
}

#[derive(Debug, Deserialize)]
struct Owner<'a> {
    #[serde(borrow)]
    name: Cow<'a, str>,
}

fn main() {
    let plain = r#"{"name": "Ana"}"#;
    let escaped = r#"{"name": "Ana \"Zeke\""}"#;
    match serde_json::from_str::<Label>(plain) {
        Ok(label) => println!("{label:?}"),
        Err(error) => println!("error: {error}"),
    }
    match serde_json::from_str::<Label>(escaped) {
        Ok(label) => println!("{label:?}"),
        Err(error) => println!("error: {error}"),
    }
    for text in [plain, escaped] {
        let owner: Owner = serde_json::from_str(text).unwrap();
        let borrowed = matches!(owner.name, Cow::Borrowed(_));
        println!("{} borrowed: {borrowed}", owner.name);
    }
}
```

```output
Label { name: "Ana" }
error: invalid type: string "Ana \"Zeke\"", expected a borrowed string at line 1 column 23
Ana borrowed: true
Ana "Zeke" borrowed: false
```

```notes
6 = "A `&str` points into the input text, with no copy."
11 = "`borrow` lets the `Cow` point into the text when it can."
22 = "The escape in the JSON prevents pointing at the original, and the read fails."
28 = "`Cow::Borrowed` without an escape, `Cow::Owned` with one."
```

## flattened_fields.rs

```rust
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Serialize, Deserialize)]
struct Seal {
    stamp: String,
    inspector: u32,
}

#[derive(Debug, Serialize, Deserialize)]
struct Record {
    code: u32,
    #[serde(flatten)]
    seal: Seal,
    #[serde(flatten)]
    extras: BTreeMap<String, Value>,
}

fn main() {
    let text = r#"{"code": 12, "stamp": "NORTH", "inspector": 77, "color": "blue", "batch": 3}"#;
    let record: Record = serde_json::from_str(text).unwrap();
    println!("{record:?}");
    println!("{}", serde_json::to_string(&record).unwrap());
}
```

```output
Record { code: 12, seal: Seal { stamp: "NORTH", inspector: 77 }, extras: {"batch": Number(3), "color": String("blue")} }
{"code":12,"stamp":"NORTH","inspector":77,"batch":3,"color":"blue"}
```

```notes
14 = "`flatten` brings `stamp` and `inspector` up to the same level as `code`."
16 = "The flattened map collects the keys left over."
23 = "`color` and `batch` stayed in the map, and are written back."
```

## incidente-campo.log

{{quiz:c5-incident-1}}
