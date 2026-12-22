+++
title = "Hidden classes and inline caches"
npc = "Master Otília Molde"
hello = [
  "Every object you make gets poured into a mould. You never see the mould, but the engine does.",
  "Today we count moulds, and learn why one is better than twenty.",
]
after = "Same fields, same order, one kind of thing in each list. Keep your shapes steady and the engine keeps its promises."

[techniques.initialize-all-fields-in-constructor]
name = "Give every field a value up front"
desc = "A constructor or factory assigns every property, using `null` for what is unknown, instead of adding some only in certain cases."

[techniques.keep-property-order-stable]
name = "Keep one property order"
desc = "Objects that carry the same fields are built with those fields in the same sequence, for example through a single factory."

[techniques.avoid-delete-on-hot-objects]
name = "Do not delete from busy objects"
desc = "To empty a field, assign `null` or copy the object without it. Removing the property can push the object into slow storage."

[techniques.keep-one-element-kind]
name = "Keep one kind of element"
desc = "An array gets values of one sort and no holes: fill it with `push`, and keep sentinels such as strings out of number lists."
+++

# Object shapes

- V8 gives each object a shape.
- Same fields in the same order share it.
- Order and fields matter.

## idea.md

```md
# Object shapes
- JavaScript lets any object have any property, at any moment.
- V8 still wants to read a property fast, so it keeps a hidden description of each object: its shape.
- V8 calls that description a map, or hidden class. It is not the `Map` collection.
- The shape says which properties exist, in which order, and where each value is stored.
- Objects built with the same names, added in the same order, can share one shape.
- A different order, or one more name, gives another shape.
- Sharing is cheap: the engine learns one layout and reuses it.
- The test-only `%HaveSameMap(a, b)` asks whether two objects share a shape.
- A Rust struct fixes its layout at compile time; here it is worked out while the program runs.
- See the V8 blog, "Fast properties in V8".
```

```notes
3 = "The hidden description."
10 = "Fixed early versus found late."
```

```panel
kind = "table"
title = "Same shape or not"
header = ["Built how", "Shares a shape?"]
rows = [
  ["same names, same order", "it can"],
  ["same names, other order", "no"],
  ["one extra name", "no"],
]
```

## shapes.js

```javascript
const same = (a, b) => %HaveSameMap(a, b);

const first = { weight: 3, city: 7 };
const second = { weight: 9, city: 2 };
const swapped = { city: 2, weight: 9 };
const extra = { weight: 1, city: 1, paid: 1 };

console.log("same order:", same(first, second));
console.log("swapped order:", same(first, swapped));
console.log("one more field:", same(first, extra));
console.log(Object.keys(swapped));
```

```output
same order: true
swapped order: false
one more field: false
[ 'city', 'weight' ]
```

```notes
1 = "A test-only native, on only with `--allow-natives-syntax`. Never ship it."
5 = "Same names, other order."
11 = "Order is remembered."
```

## grow.js

```javascript
function empty() {
  return {};
}

const a = empty();
const b = empty();
console.log("both empty:", %HaveSameMap(a, b));
a.id = 1;
console.log("after a.id:", %HaveSameMap(a, b));
b.id = 2;
console.log("after b.id:", %HaveSameMap(a, b));
a.size = 4;
b.tag = 5;
console.log("different names:", %HaveSameMap(a, b));
```

```output
both empty: true
after a.id: false
after b.id: true
different names: false
```

```notes
8 = "a moves to a new shape."
10 = "b follows the same path."
```

## incident_deopt.log

{{quiz:c1-incident-1}}

# Delete and dictionary mode

- `delete` removes a property.
- It can leave the object in slow storage.
- Assigning `null` keeps the shape family.

## idea.md

```md
# Delete and dictionary mode
- Adding a property moves an object from one shape to the next, along a path V8 remembers.
- `delete` walks against that path, and V8 usually gives up on it.
- The object then switches to dictionary mode: its properties live in a private hash table.
- Reads still work, but they have to search, and the engine stops sharing a layout for it.
- Putting the property back does not by itself undo the change.
- To empty a field, assign `null`: the name stays and the object stays fast.
- When the name must disappear, build a new object without it, with a rest pattern.
- The test-only `%HasFastProperties(o)` says whether an object still uses the fast layout.
- This matters for objects that hot code reads again and again, not for a settings object read once.
- See MDN, "delete".
```

```notes
4 = "Slow storage."
8 = "A copy, not a removal."
```

```panel
kind = "table"
title = "Emptying a field"
header = ["You write", "The name stays?"]
rows = [
  ["`o.x = null`", "yes"],
  ["`delete o.x`", "no"],
  ["`const { x, ...rest } = o`", "yes in `o`, no in `rest`"],
]
```

## delete.js

```javascript
const parcel = { id: 1, weight: 4, note: 0 };
console.log("fast:", %HasFastProperties(parcel));

delete parcel.weight;
console.log("fast after delete:", %HasFastProperties(parcel));
console.log(Object.keys(parcel));

parcel.weight = 4;
console.log("fast after putting it back:", %HasFastProperties(parcel));
console.log(Object.keys(parcel));
```

```output
fast: true
fast after delete: false
[ 'id', 'note' ]
fast after putting it back: false
[ 'id', 'note', 'weight' ]
```

```notes
4 = "The object leaves the fast layout."
10 = "The name returns at the end of the list."
```

## keep.js

```javascript
const box = { id: 1, note: "fragile" };
box.note = null;
console.log("fast:", %HasFastProperties(box));
console.log("note" in box, Object.keys(box).length);

const source = { id: 2, note: "glass" };
const { note, ...clean } = source;
console.log("copy fast:", %HasFastProperties(clean));
console.log("note" in clean, note);
console.log("source keeps:", "note" in source);
```

```output
fast: true
true 2
copy fast: true
false glass
source keeps: true
```

```notes
2 = "Empty, but still there."
7 = "Everything except note."
```

## trap_delete.js

{{quiz:c2-trap-1}}

## incident_cache.log

{{quiz:c2-incident-1}}

# Inline caches

- Each property access remembers shapes.
- One shape is the cheapest case.
- Many shapes make it give up.

## idea.md

```md
# Inline caches
- Every place in your code that reads `item.price` is a call site of its own.
- At that site, V8 remembers which shapes arrived and where `price` was for each. That memory is an inline cache.
- One shape seen: monomorphic. The read is a shape check and a jump to the slot.
- A few shapes: polymorphic. The engine checks them one by one.
- Many shapes: megamorphic. The site stops remembering them and uses a slower general lookup.
- Optimized code is built on those memories, so a new shape can force a deoptimization.
- The fix is at the producer: build objects through one factory, with one order.
- At the border, copy outside data into your own shape before the hot loop reads it.
- We cannot print the cache itself, but we can count how many shapes reach a site.
```

```notes
3 = "Per access, not per object."
9 = "Where the fix goes."
```

```panel
kind = "table"
title = "What one access site has seen"
header = ["State", "Shapes seen"]
rows = [
  ["monomorphic", "one"],
  ["polymorphic", "a few"],
  ["megamorphic", "many"],
]
```

## count.js

```javascript
function countShapes(items) {
  const seen = [];
  for (const item of items) {
    if (!seen.some((other) => %HaveSameMap(other, item))) seen.push(item);
  }
  return seen.length;
}

const ticket = (price, seat) => ({ price, seat });
const tidy = [ticket(5, 1), ticket(8, 2), ticket(9, 3)];
const loose = [{ price: 5, seat: 1 }, { seat: 2, price: 8 }, { price: 9 }];

console.log("factory:", countShapes(tidy));
console.log("by hand:", countShapes(loose));
```

```output
factory: 1
by hand: 3
```

```notes
4 = "Keep one sample per shape."
9 = "One place decides the order."
11 = "Three shapes for one idea."
```

## border.js

```javascript
const readPrice = (ticket) => ticket.price;

const incoming = [
  { price: 5, seat: 1 },
  { seat: 2, price: 8 },
];
const own = incoming.map((t) => ({ price: t.price, seat: t.seat }));

console.log("raw:", %HaveSameMap(incoming[0], incoming[1]));
console.log("own:", %HaveSameMap(own[0], own[1]));
console.log("total:", own.reduce((sum, t) => sum + readPrice(t), 0));
```

```output
raw: false
own: true
total: 13
```

```notes
1 = "One access site."
7 = "Your own order, whatever came in."
```

## incident_shapes.log

{{quiz:c3-incident-1}}

# Array element kinds

- Arrays have a kind of their own.
- Kinds only get more general.
- Holes are a kind too.

## idea.md

```md
# Array element kinds
- V8 also tracks what an array holds, to store it compactly.
- Only small integers: the most specific kind. Add a decimal and it becomes a doubles array.
- Add a string, or an object, and it becomes an array of anything.
- These moves go one way. Removing the odd value does not bring the old kind back.
- An array with no gaps is packed. One with a missing index is holey.
- `new Array(3)` starts holey, and filling every slot by index keeps it so.
- Holey reads need an extra check, because a missing slot sends the lookup elsewhere.
- Start with `[]` and `push`, and keep markers such as `"n/a"` out of number lists.
- Natives such as `%HasHoleyElements` and `%HasDoubleElements` tell us the kind.
- See the V8 blog, "Elements kinds in V8".
```

```notes
5 = "No way back."
7 = "Born with holes."
```

```panel
kind = "flow"
title = "Kinds only move one way"
steps = ["small integers", "doubles", "anything"]
```

## kinds.js

```javascript
function kind(list) {
  if (%HasSmiElements(list)) return "small integers";
  if (%HasDoubleElements(list)) return "doubles";
  if (%HasObjectElements(list)) return "anything";
  return "other";
}

const loads = [4, 8, 15];
console.log(kind(loads));
loads.push(2.5);
console.log(kind(loads));
loads.push("heavy");
console.log(kind(loads));
loads.pop();
loads.pop();
console.log(kind(loads), loads);
```

```output
small integers
doubles
anything
anything [ 4, 8, 15 ]
```

```notes
2 = "Smi means a small integer."
16 = "Only integers left, same kind as before."
```

## holes.js

```javascript
const form = (list) => (%HasHoleyElements(list) ? "holey" : "packed");

const built = [];
for (let i = 0; i < 3; i++) built.push(i);
console.log("pushed:", form(built));

const sized = new Array(3);
sized[0] = 1;
sized[1] = 2;
sized[2] = 3;
console.log("pre-sized:", form(sized));

built[6] = 9;
console.log("after a gap:", form(built), built.length);
```

```output
pushed: packed
pre-sized: holey
after a gap: holey 7
```

```notes
4 = "Grows without gaps."
10 = "Full now, still marked holey."
13 = "Indexes 3 to 5 are missing."
```

## trap_holes.js

{{quiz:c4-trap-1}}

## incident_readings.log

{{quiz:c4-incident-1}}

# Extra: fields in the constructor

- A class is not a shape.
- Conditional fields split shapes.
- Assign everything, every time.

## idea.md

```md
# Extra: fields in the constructor
- A class does not promise one shape: the shape follows the assignments that really run.
- An `if` that adds a property creates two families of objects from one class.
- A method that adds a property later splits them again.
- The plain rule: the constructor assigns every field, in one order, with `null` for "not yet".
- Class field declarations do this for you, because they run for every new object.
- Do not contort cold code for this. Profile first, then fix the objects in the hot path.
```

```notes
2 = "What runs decides."
5 = "The simple rule."
```

```panel
kind = "flow"
title = "A constructor that keeps one shape"
steps = ["list every field", "assign each one", "use `null` for unknown", "change values later, not names"]
```

## optional.js

```javascript
class Crate {
  constructor(id, label) {
    this.id = id;
    if (label !== undefined) this.label = label;
  }
}

class Chest {
  constructor(id, label = null) {
    this.id = id;
    this.label = label;
  }
}

console.log("Crate:", %HaveSameMap(new Crate(1, "a"), new Crate(2)));
console.log("Chest:", %HaveSameMap(new Chest(1, "a"), new Chest(2)));
```

```output
Crate: false
Chest: true
```

```notes
4 = "Sometimes there, sometimes not."
9 = "A default fills the gap."
```

## fields.js

```javascript
class Boat {
  name = "";
  crew = 0;
  cargo = null;
}

const tug = new Boat();
const barge = new Boat();
barge.cargo = "salt";

console.log("same shape:", %HaveSameMap(tug, barge));
console.log(Object.keys(tug));
```

```output
same shape: true
[ 'name', 'crew', 'cargo' ]
```

```notes
2 = "Declared once, set for every boat."
9 = "A new value, not a new property."
```
