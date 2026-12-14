+++
title = "Maps, Sets and objects"
npc = "Master Tamsin Rook"
hello = [
  "Welcome to the pigeonholes. Every parcel here has a slot, and every slot has a label that must match exactly.",
  "Today you learn when a label is plain text and when it is the parcel itself, who stands in line first, and which shelf to build.",
]
after = "Well sorted. Use a `Map` for keys that come from outside, key a cache by something stable, and ask a `Set` when the question is \"is it in?\"."

[techniques.map-for-untrusted-keys]
name = "A `Map` for keys that come from outside"
desc = "An object starts with inherited names such as `toString` and `__proto__`, and turns every key into text. Use a `Map` (or `Object.create(null)`) when the keys come from users, files or the network."

[techniques.key-by-a-stable-value]
name = "Key by a stable value, not a fresh object"
desc = "A `Map` or `Set` compares objects by identity, so a new literal never matches. Key a cache by an id or by text built from the fields, or keep the very object you stored."

[techniques.set-for-membership-and-dedupe]
name = "A `Set` for \"is it in?\" and for duplicates"
desc = "`has` on a `Set` answers without walking the list, and `[...new Set(list)]` drops repeats in first-seen order. Build the `Set` once, then ask it many times."
+++

# Map or plain object

- A plain object suits a record with known names; a `Map` suits a dictionary built from data.
- An object turns every key into text and starts with inherited names.
- A `Map` keeps keys as they are and starts empty.

## idea.md

```md
# Map or plain object
- A plain object suits a record with names you wrote, such as `{ name, hp }`. A `Map` suits a dictionary whose keys come from data.
- Object keys are text or symbols. `obj[1]` and `obj["1"]` are one key. A `Map` keeps `1` and `"1"` apart and takes any value, even an object, as a key.
- A plain object starts with inherited names such as `toString`, `constructor` and `__proto__`. Reading `obj["toString"]` finds a function you never set.
- A `Map` starts empty. `get` gives `undefined` for a missing key, `has` tells you whether a key exists, and `size` counts them.
- On an object, count with `Object.keys(obj).length` and test your own keys with `Object.hasOwn(obj, key)`, not `in`.
- Keys that come from users, files or the network belong in a `Map`. `Object.create(null)` is the other fix: an object with no inherited names.
- See MDN, "Map".
```

```notes
3 = "Numbers and text collide in an object."
4 = "Inherited names are found without being set."
5 = "A new `Map` knows only what you add."
7 = "Outside keys: `Map`."
```

## dict.ts

```typescript
const plain: Record<string, number> = {};
plain["apple"] = 3;
console.log(plain["apple"], plain["toString"]);
console.log("constructor" in plain, Object.keys(plain).length);
const safe = new Map<string, number>();
safe.set("apple", 3);
console.log(safe.get("toString"), safe.has("constructor"), safe.size);
```

```output
3 [Function: toString]
true 1
undefined false 1
```

```notes
1 = "Types only: erased, so Node runs plain JavaScript."
3 = "`toString` was never set, yet a function comes back."
4 = "`in` sees inherited names, `Object.keys` only own ones."
7 = "The `Map` knows only the one key you added."
```

## keys.ts

```typescript
const asObject: Record<PropertyKey, string> = {};
asObject[1] = "number";
asObject["1"] = "text";
console.log(Object.keys(asObject), asObject[1]);
const asMap = new Map<number | string, string>();
asMap.set(1, "number");
asMap.set("1", "text");
console.log(asMap.size, asMap.get(1));
const spot = { x: 1, y: 2 };
console.log(String(spot));
```

```output
[ '1' ] text
2 number
[object Object]
```

```notes
2 = "A number key becomes the text `\"1\"`."
3 = "The same key again: the value is overwritten."
6 = "The `Map` keeps number and text apart."
10 = "An object as an object key becomes this text, so all objects would collide."
```

## trap_proto.ts

{{quiz:c1-trap-1}}

# Key equality

- `Map` and `Set` compare keys by SameValueZero: `NaN` equals `NaN`.
- An object key matches only itself, never an object with the same fields.
- A new literal is a new object every time.

## idea.md

```md
# Key equality
- `Map` and `Set` compare keys with SameValueZero: like `===`, except that `NaN` equals `NaN`. `0` and `-0` are one key.
- `includes` on an array uses the same rule, while `indexOf` uses `===` and never finds `NaN`.
- Numbers and strings compare by value. An object compares by identity: two objects with the same fields are two different keys.
- A literal such as `{ x: 1 }` makes a new object every time it runs, so `get({ x: 1 })` never finds what `set({ x: 1 }, ...)` stored.
- Keep the object you stored and pass it back, or build a key from a primitive: an id, or text such as `"1,2"`.
- A cache keyed by freshly built objects never hits, and it keeps growing.
- See MDN, "Keyed collections".
```

```notes
2 = "One rule for `Map`, `Set` and `includes`."
4 = "Identity, not contents."
5 = "A new object on every run."
6 = "Choose a key that stays equal."
```

## equality.ts

```typescript
const nan = Number("oops");
const seen = new Set<number>([nan, 0]);
console.log(seen.has(nan), seen.has(-0), nan === nan);
console.log([nan].includes(nan), [nan].indexOf(nan));
const codes = new Map<number, string>();
codes.set(-0, "zero");
console.log(codes.get(0), Object.is(-0, 0), [...codes.keys()]);
```

```output
true true false
true -1
zero false [ 0 ]
```

```notes
1 = "`Number(\"oops\")` is `NaN`."
3 = "The `Set` finds `NaN`; plain `===` never does."
4 = "`includes` agrees with `Set`; `indexOf` misses it."
6 = "`-0` is stored as `0`."
```

## identity.ts

```typescript
type Pos = { x: number; y: number };
const cells = new Map<Pos, string>();
cells.set({ x: 1, y: 2 }, "gate");
console.log(cells.get({ x: 1, y: 2 }), cells.size);
const gate: Pos = { x: 1, y: 2 };
cells.set(gate, "door");
console.log(cells.get(gate), cells.size);
const byText = new Map<string, string>();
const label = (p: Pos): string => `${p.x},${p.y}`;
byText.set(label(gate), "door");
console.log(byText.get(label({ x: 1, y: 2 })));
```

```output
undefined 1
door 2
door
```

```notes
3 = "This literal is one object, used once."
4 = "A second literal is another object: no match."
7 = "The very object we stored: found."
9 = "A key built from the fields."
11 = "Another object, but the same text: found."
```

## incident_cache.log

{{quiz:c2-incident-1}}

# Order

- A `Map` and a `Set` iterate in insertion order.
- A plain object lists integer-like keys first, in numeric order.
- Setting an existing key keeps its place.

## idea.md

```md
# Order
- A `Map` and a `Set` iterate in insertion order, and that order is guaranteed.
- Setting a key that exists keeps its place. Deleting it and adding it again moves it to the end.
- A plain object orders its keys differently: integer-like keys (such as `"2"` and `"10"`) first, in ascending numeric order, then the other text keys in insertion order, then symbols.
- `"-1"`, `"01"` and `"1.5"` are not integer-like, so they keep insertion order.
- `Object.keys`, `Object.entries`, `for...in` and `JSON.stringify` all follow that order.
- A `Map` keeps number keys in insertion order too, so use one when arrival order matters, as in a ranking.
- In Lambdaria's Rust, `crates/shared/src/progress.rs` keeps chapters in a `BTreeMap` and bosses in a `BTreeSet`, which iterate in key order. A JavaScript `Map` iterates in insertion order instead.
- See MDN, "Keyed collections" and "Object.keys()".
```

```notes
2 = "Updating is not moving."
4 = "Only whole numbers without leading zeros jump the line."
6 = "A `Map` keeps arrival order, even for numbers."
8 = "A sorted collection in Rust, an arrival-ordered one here."
```

## order.ts

```typescript
const stock = new Map<string, number>([["b", 1], ["a", 2], ["c", 3]]);
stock.set("b", 9);
stock.delete("a");
stock.set("a", 4);
console.log([...stock.keys()]);
const tags = new Set(["x", "y"]);
tags.add("x");
tags.add("z");
console.log([...tags]);
```

```output
[ 'b', 'c', 'a' ]
[ 'x', 'y', 'z' ]
```

```notes
2 = "`b` is updated in place."
4 = "`a` was removed, so it comes back last."
8 = "Adding a repeat changes nothing."
```

## integers.ts

```typescript
const shelf: Record<string, string> = { b: "x", 10: "y", a: "z", 2: "w" };
console.log(Object.keys(shelf));
const odd: Record<string, string> = { b: "x", "-1": "m", "01": "n", "7": "q" };
console.log(JSON.stringify(odd));
const ranks = new Map<number, string>([[10, "x"], [2, "y"]]);
console.log([...ranks.keys()]);
```

```output
[ '2', '10', 'b', 'a' ]
{"7":"q","b":"x","-1":"m","01":"n"}
[ 10, 2 ]
```

```notes
1 = "Written as `b, 10, a, 2`."
2 = "The numbers `2` and `10` come first, ascending."
4 = "Only `7` jumps the line; `-1` and `01` do not."
6 = "The `Map` keeps `10` before `2`."
```

## incident_order.log

{{quiz:c3-incident-1}}

# Sets, grouping and entries

- `Set` drops repeats and has `union`, `intersection` and `difference`.
- `Object.groupBy` and `Map.groupBy` gather items by a key.
- `Record<K, V>` types a dictionary in TypeScript.

## idea.md

```md
# Sets, grouping and entries
- `new Set(list)` drops repeats and keeps first-seen order. `[...new Set(list)]` is the usual dedupe.
- `union`, `intersection`, `difference` and `isSubsetOf` need Node 22 or later. Each returns a new set.
- `Object.groupBy(list, fn)` gathers items by the key `fn` returns into an object with no prototype. `Map.groupBy` does it into a `Map`, with any key type.
- `Object.entries(obj)` gives `[key, value]` pairs, and `Object.fromEntries(pairs)` builds an object back. With a repeated key, the last pair wins.
- In TypeScript, `Record<K, V>` has one property for each key in `K`. With a union of names it needs all of them and refuses others. With `string` it is an open dictionary.
- A missing key of a `Record<string, V>` is typed `V` but is `undefined` at run time.
- See MDN, "Set" and "Object.groupBy()", and the TypeScript Handbook, "Utility Types".
```

```notes
3 = "Set operations make a new set."
5 = "Pairs in, object out; the last repeat wins."
6 = "Names in a union: every one is required."
7 = "The type is more hopeful than the run time."
```

## sets.ts

```typescript
const mine = new Set(["rope", "lamp", "map"]);
const yours = new Set(["lamp", "key"]);
console.log(mine.union(yours));
console.log(mine.intersection(yours));
console.log(mine.difference(yours));
console.log(mine.isSubsetOf(yours), new Set(["lamp"]).isSubsetOf(mine));
console.log([...new Set([3, 1, 3, 2, 1])]);
```

```output
Set(4) { 'rope', 'lamp', 'map', 'key' }
Set(1) { 'lamp' }
Set(2) { 'rope', 'map' }
false true
[ 3, 1, 2 ]
```

```notes
3 = "Everything in either set."
4 = "Only what both have."
5 = "In `mine` but not in `yours`."
7 = "Dedupe: repeats go, first-seen order stays."
```

## group.ts

```typescript
type Item = { name: string; kind: string };
const items: Item[] = [
  { name: "rope", kind: "tool" },
  { name: "apple", kind: "food" },
  { name: "lamp", kind: "tool" },
];
const byKind = Object.groupBy(items, (item) => item.kind);
console.log(Object.keys(byKind), byKind.tool?.length, Object.getPrototypeOf(byKind));
const counts = Map.groupBy(items, (item) => item.kind);
console.log(counts.get("tool")?.length, counts.size);
const pairs = Object.entries({ a: 1, b: 2 });
console.log(pairs, Object.fromEntries(pairs.map(([k, v]) => [k, v * 10])));
console.log(Object.fromEntries([["x", 1], ["x", 2]]));
```

```output
[ 'tool', 'food' ] 2 null
2 2
[ [ 'a', 1 ], [ 'b', 2 ] ] { a: 10, b: 20 }
{ x: 2 }
```

```notes
7 = "An object with no prototype, keyed by kind."
8 = "No inherited names, so `toString` is not a group."
9 = "The same grouping into a `Map`."
12 = "Pairs back into an object."
13 = "The same key twice: the last one wins."
```

## record.ts

```typescript
type Slot = "head" | "hand";
const gear: Record<Slot, string> = { head: "cap" };
const open: Record<string, number> = {};
open["any"] = 1;
const none: Record<Slot, string> = { head: "cap", hand: "glove", foot: "boot" };
```

```output
record.ts(2,7): error TS2741: Property 'hand' is missing in type '{ head: string; }' but required in type 'Record<Slot, string>'.
record.ts(5,66): error TS2353: Object literal may only specify known properties, and 'foot' does not exist in type 'Record<Slot, string>'.
```

```notes
1 = "Types only: the whole file is erased."
2 = "A union key makes every slot required."
4 = "`string` keys: any name goes."
5 = "An extra name is refused too."
```

## trap_group.ts

{{quiz:c4-trap-1}}

## incident_entries.log

{{quiz:c4-incident-1}}

# Extra: WeakSet and choosing

- A `WeakSet` marks objects without keeping them alive.
- Pick the collection by the question you ask.
- Build a `Set` or `Map` once instead of searching a list again and again.

## idea.md

```md
# Extra: WeakSet and choosing
- A `WeakSet` holds objects weakly, like the keys of a `WeakMap`: it never keeps one alive, has no `size` and cannot be looped. It only has `add`, `has` and `delete`.
- Use it to mark objects you have seen (visited, already processed) without keeping them in memory.
- Pick by the question. A record with known fields: an object. A dictionary with changing or outside keys: a `Map`. Unique values, or "is it in?": a `Set`. Marks on objects that may go away: a `WeakSet` or `WeakMap`.
- `includes` and `find` on an array look at items one by one. For many lookups, build a `Set` or a `Map` once and ask it.
- Keep an array when you mostly loop, sort or read by position.
- See MDN, "WeakSet".
```

```notes
2 = "No `size`: the collector decides when marks go."
3 = "Four shapes, four questions."
5 = "One build, many fast questions."
```

## watch.ts

```typescript
type Room = { name: string };
const visited = new WeakSet<Room>();
const hall: Room = { name: "hall" };
visited.add(hall);
console.log(visited.has(hall), visited.has({ name: "hall" }));
console.log("size" in visited, "add" in visited);
```

```output
true false
false true
```

```notes
5 = "A look-alike literal is another object: `false`."
6 = "There is no `size` to read."
```

## choose.ts

```typescript
const ids = Array.from({ length: 5 }, (_, i) => i * 2);
const asSet = new Set(ids);
console.log(ids.includes(6), asSet.has(6));
type User = { id: number; name: string };
const users: User[] = [{ id: 1, name: "Ada" }, { id: 2, name: "Bo" }];
const byId = new Map(users.map((u): [number, User] => [u.id, u]));
console.log(users.find((u) => u.id === 2)?.name, byId.get(2)?.name);
```

```output
true true
Bo Bo
```

```notes
2 = "Built once."
6 = "Pairs in, a `Map` keyed by id out."
7 = "Same answer: `find` walks, `get` jumps."
```

## incident_search.log

{{quiz:c5-incident-1}}
