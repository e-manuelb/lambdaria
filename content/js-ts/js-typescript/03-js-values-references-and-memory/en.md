+++
title = "Values, references and memory"
npc = "Master Odile Hanger"
hello = [
  "Hand me your coat and take a ticket. The ticket is not the coat, and that is the whole trick of this room.",
  "Today you learn what a name really holds, how to make a copy that is truly yours, and when memory comes back.",
]
after = "Well kept. Copy before you change what others hold, deep-copy with `structuredClone`, and lock at run time as well as in the types."

[techniques.copy-shared-before-editing]
name = "Copy before changing what others hold"
desc = "An object you received may be held by other code. Make a copy with spread or `Array.from`, change the copy, and return it, or say in the name that the function edits its argument."

[techniques.deep-copy-with-structured-clone]
name = "Deep copy with `structuredClone`"
desc = "Spread copies one level, so inner objects stay shared. Use `structuredClone(value)` when you need a fully separate copy, and remember it throws on functions and drops class methods."

[techniques.freeze-at-runtime-readonly-at-compile-time]
name = "`Object.freeze` at run time, `readonly` in types"
desc = "`readonly` only guides the checker and is erased. `Object.freeze` refuses writes while the program runs, but only one level deep. Use both when a value must not change."
+++

# Copies and shared objects

- A number, string or boolean is copied when you assign it.
- An object or an array is not: the name holds a reference, and `=` copies only the reference.
- `===` on two objects asks "the same object?", not "equal contents?".

## idea.md

```md
# Copies and shared objects
- A primitive (number, string, boolean, `undefined`, `null`) is copied when you assign it.
- An object or array is not copied: the name holds a reference, and `=` copies only that.
- So `const b = a` gives two names for one object, and a change through one shows in the other.
- `===` on objects asks "the same object?", not "the same contents?".
- `const` stops you from reassigning the name, not from changing the object it points to.
- A variable at the top of a module exists once for the whole program, so every request shares it.
- In Lambdaria's Rust, `content/rust/ownership/01-rust-ownership-moves`, a move hands a value over, so two live names cannot share one `String`.
- See MDN, "Working with objects".
```

```notes
2 = "A copied number is yours alone."
3 = "Only the reference travels."
5 = "Identity decides, not contents."
6 = "A `const` object can still change inside."
```

## share.ts

```typescript
type Hero = { name: string; hp: number };
let hp1: number = 10;
let hp2: number = hp1;
hp2 += 5;
console.log(hp1, hp2);
const a: Hero = { name: "Ada", hp: 10 };
const b: Hero = a;
b.hp += 5;
console.log(a.hp, b.hp, a === b);
const c: Hero = { name: "Ada", hp: 15 };
console.log(a === c);
```

```output
10 15
15 15 true
false
```

```notes
1 = "Types only: erased, so Node runs plain JavaScript."
3 = "A number is copied."
8 = "One object, two names: both change."
9 = "`true`: the same object."
11 = "Equal contents, another object."
```

## bag.ts

```typescript
const bag: string[] = ["rope"];
const same: string[] = bag;
same.push("lamp");
console.log(bag);
const other: string[] = ["rope", "lamp"];
console.log(bag === other);
const word: string = "ab";
console.log(word, word.toUpperCase());
```

```output
[ 'rope', 'lamp' ]
false
ab AB
```

```notes
2 = "`const` fixes the name, not the array."
3 = "`push` edits the one shared array."
6 = "Same items, two arrays."
8 = "A string method returns a new string."
```

## incident_module.log

{{quiz:c1-incident-1}}

# Shallow and deep copies

- Spread, `Object.assign` and `Array.from` copy one level only.
- Inner objects stay shared between the original and the copy.
- `structuredClone` copies every level, but not functions or methods.

## idea.md

```md
# Shallow and deep copies
- A shallow copy is a new outer object or array whose inner objects are still the originals.
- Spread (`{ ...obj }`, `[...list]`), `Object.assign({}, obj)` and `Array.from(list)` are all shallow.
- Changing a top-level field stays in the copy. Changing an inner object shows in both.
- `structuredClone(value)` is a deep copy: every inner object is copied too, and cycles are kept.
- It copies `Date`, `Map` and `Set` properly, which `JSON.stringify` and `JSON.parse` do not.
- It cannot copy a function: that throws a `DataCloneError`. A class instance comes back as a plain object, without its prototype and methods.
- A deep copy costs time and memory, so copy only what you will change.
- See MDN, "structuredClone() global function".
```

```notes
3 = "Three shallow tools, one rule."
4 = "Level one is new, level two is shared."
7 = "The type may say `Lamp`, but the value is a plain object."
```

## shallow.ts

```typescript
type Crate = { id: number; items: string[] };
const original: Crate = { id: 1, items: ["rope"] };
const copy: Crate = { ...original };
copy.id = 2;
copy.items.push("lamp");
console.log(original.id, original.items);
const viaAssign: Crate = Object.assign({}, original);
const rows: string[][] = [["a"], ["b"]];
const rowsCopy: string[][] = Array.from(rows);
console.log(viaAssign.items === original.items, rowsCopy[0] === rows[0]);
```

```output
1 [ 'rope', 'lamp' ]
true true
```

```notes
3 = "A new object, but `items` is the same array."
4 = "A top-level field: only the copy changes."
5 = "An inner array: the original sees it too."
10 = "Both copies still share inner arrays."
```

## deep.ts

```typescript
type Save = { hero: string; when: Date; tags: Set<string>; bag: string[] };
const save: Save = { hero: "Ada", when: new Date(0), tags: new Set(["a"]), bag: ["rope"] };
const deep: Save = structuredClone(save);
deep.bag.push("lamp");
console.log(save.bag, deep.bag);
console.log(deep.when instanceof Date, deep.tags.has("a"), deep.when === save.when);
class Lamp {
  lit = true;
  shine(): string {
    return "bright";
  }
}
const lamp: Lamp = structuredClone(new Lamp());
console.log(lamp instanceof Lamp, lamp.lit);
try {
  structuredClone({ run() {} });
} catch (err) {
  console.log(err instanceof Error ? err.name : "other");
}
```

```output
[ 'rope' ] [ 'rope', 'lamp' ]
true true false
false true
DataCloneError
```

```notes
3 = "Every level is copied, so `bag` is a new array."
6 = "`Date` and `Set` survive, and the date is a new object."
13 = "The checker trusts `Lamp`, but this is a plain object."
14 = "`instanceof` shows the prototype is gone."
16 = "A function cannot be cloned."
```

## incident_shallow.log

{{quiz:c2-incident-1}}

# Freeze and readonly

- `Object.freeze` refuses writes while the program runs, one level deep.
- `readonly` and `as const` are checked by the compiler and then erased.
- A `readonly` name can still see changes made through a mutable name.

## idea.md

```md
# Freeze and readonly
- `Object.freeze(obj)` locks `obj` at run time: adding, removing or changing a property fails. In a module the failure is a `TypeError`.
- Freezing is shallow. An object or array inside a frozen object can still change.
- `readonly` on a property, `readonly T[]` (also written `ReadonlyArray<T>`) and `as const` exist only for the compiler. They are erased, so nothing stops a write at run time.
- `readonly` is a view, not a copy: code holding the mutable array can still change what the read-only name sees.
- A type with `readonly` fields is accepted where a type without them is expected, so the checker will not catch every write.
- `as const` makes a literal read-only all the way down and keeps its exact literal types.
- Use both: `readonly` to help the checker, `Object.freeze` to refuse changes at run time.
- See MDN, "Object.freeze()", and the TypeScript Handbook, "Object Types" (readonly).
```

```notes
3 = "A frozen object can still hold a living array."
4 = "Erased: at run time there is no `readonly`."
5 = "A view only shows the array, it does not protect it."
6 = "The compiler lets this through, which is why the run-time lock matters."
```

## freeze.ts

```typescript
type Config = { mode: string };
const options = Object.freeze({ mode: "fast", tags: ["a"] });
options.tags.push("b");
console.log(options.tags, Object.isFrozen(options), Object.isFrozen(options.tags));
function setMode(config: Config, mode: string): void {
  config.mode = mode;
}
setMode(options, "slow");
```

```output
[ 'a', 'b' ] true false
freeze.ts:6
  config.mode = mode;
              ^

TypeError: Cannot assign to read only property 'mode' of object '#<Object>'
    at setMode (freeze.ts:6:15)
    at freeze.ts:8:1
    at #evaluateSync (node:internal/modules/esm/module_job:702:24)
    at ModuleJobSync.runSync (node:internal/modules/esm/module_job:717:43)
    at node:internal/modules/esm/loader:383:11
    at TracingChannel.traceSync (node:diagnostics_channel:557:14)
    at ModuleLoader.importForEntryPoint (node:internal/modules/esm/loader:372:21)
    at Module.executeUserEntryPoint [as runMain] (node:internal/modules/run_main:184:34)
    at node:internal/main/run_main_module:33:47

Node.js v26.15.0
```

```notes
3 = "Allowed: the freeze stops at `options`, not at its array."
4 = "The outer object is frozen, the inner array is not."
6 = "To the checker `config` is writable, so no type error."
8 = "The call passes the type check, and the run-time lock refuses the write."
```

## readonly.ts

```typescript
type Point = { readonly x: number; y: number };
const p: Point = { x: 1, y: 2 };
p.y = 3;
p.x = 4;
const xs: readonly number[] = [1, 2];
xs.push(3);
const dirs = ["n", "s"] as const;
dirs[0] = "e";
```

```output
readonly.ts(4,3): error TS2540: Cannot assign to 'x' because it is a read-only property.
readonly.ts(6,4): error TS2339: Property 'push' does not exist on type 'readonly number[]'.
readonly.ts(8,6): error TS2540: Cannot assign to '0' because it is a read-only property.
```

```notes
3 = "A normal field: allowed."
4 = "A `readonly` field: refused at compile time."
6 = "A read-only array has no `push` in its type."
8 = "`as const` made the elements read-only."
```

## trap_freeze.ts

{{quiz:c3-trap-1}}

# Reachability and WeakMap

- Memory is freed for values that nothing can reach any more.
- A `Map` keeps its keys alive, so a cache keyed by objects grows.
- A `WeakMap` lets its key objects go, and has no `size`.

## idea.md

```md
# Reachability and WeakMap
- JavaScript frees memory for you. The garbage collector keeps every value you can still reach from a running function, a module variable or the global object, and may free the rest.
- A value is reachable if a chain of references leads to it. Setting one name to `null` frees nothing while another reference remains.
- A `Map` holds its keys and values strongly: while the `Map` lives, its key objects stay reachable.
- A `WeakMap` holds its keys weakly. When nothing else reaches a key object, the entry may go too.
- A `WeakMap` accepts only objects (and non-registered symbols) as keys. It has no `size` and cannot be looped over, because the collector decides when entries vanish.
- Use a `WeakMap` for data that belongs to an object and should live as long as it does: counters, caches, notes.
- Never write code that depends on when the collector runs.
- See MDN, "Memory management" and "WeakMap".
```

```notes
3 = "Reachable means some live name can get there."
4 = "While the `Map` is alive, so are its keys."
5 = "Entries follow the key's life."
6 = "No `size`, since the answer would change under you."
```

## reachable.ts

```typescript
let session: { id: number } | null = { id: 7 };
const strong = new Map<object, string>();
strong.set(session, "token");
session = null;
console.log(session, strong.size);
for (const [key, value] of strong) {
  console.log(key, value);
}
```

```output
null 1
{ id: 7 } token
```

```notes
1 = "The `| null` is a type only. `let` and the object are run-time."
4 = "The name is cleared, but the `Map` still holds the object."
6 = "The key is still there, so the object is still reachable."
```

## weak.ts

```typescript
type Player = { name: string };
const visits = new WeakMap<Player, number>();
const ada: Player = { name: "Ada" };
visits.set(ada, 1);
visits.set(ada, (visits.get(ada) ?? 0) + 1);
console.log(visits.get(ada), visits.has({ name: "Ada" }));
console.log("size" in visits, typeof visits.get);
```

```output
2 false
false function
```

```notes
5 = "The entry belongs to the object `ada`, not to the text in it."
6 = "A new literal is a different key, so `has` says `false`."
7 = "There is no `size`: that is the price of weak keys."
```

## incident_memory.log

{{quiz:c4-incident-1}}

# Extra: arguments are passed by sharing

- A call copies the reference into the parameter, not the object.
- Changing the object through the parameter shows for the caller.
- Reassigning the parameter changes nothing outside.

## idea.md

```md
# Extra: arguments are passed by sharing
- A call copies the argument's reference into the parameter. The parameter and the caller's name then point at one object. This is called passing by sharing.
- Changing the object through the parameter (`order.items.push(...)`) changes it for the caller.
- Reassigning the parameter (`order = ...`) only repoints the local name. The caller's name stays as it was.
- A number or string argument is a copy, so a function can never change the caller's number.
- A default value such as `opts = { retries: 3 }` is built again on every call. A default that points at an object defined outside is the same object each time.
- Prefer a function that returns a new value over one that edits its argument. If it must edit, say so in its name.
- See MDN, "Functions".
```

```notes
3 = "The object is shared."
4 = "A new name for the object, nothing more."
5 = "Primitives are copied in, so this is safe."
6 = "Where the default object is created decides who shares it."
```

## args.ts

```typescript
type Order = { items: string[] };
function addTip(order: Order): void {
  order.items.push("tip");
}
function reset(order: Order): void {
  order = { items: [] };
}
function bump(n: number): void {
  n += 1;
}
const order: Order = { items: ["tea"] };
let count = 1;
addTip(order);
reset(order);
bump(count);
console.log(order.items, count);
```

```output
[ 'tea', 'tip' ] 1
```

```notes
3 = "Edits the caller's array."
6 = "Only the local name now points at a new object."
9 = "Only the local copy of the number changes."
```

## defaults.ts

```typescript
type Options = { retries: number };
function fresh(opts: Options = { retries: 3 }): number {
  opts.retries -= 1;
  return opts.retries;
}
const shared: Options = { retries: 3 };
function stale(opts: Options = shared): number {
  opts.retries -= 1;
  return opts.retries;
}
console.log(fresh(), fresh());
console.log(stale(), stale());
```

```output
2 2
2 1
```

```notes
2 = "The default object is created again on every call."
7 = "This default is `shared`, one object for all calls."
12 = "The second call sees what the first one did."
```

## trap_default.ts

{{quiz:c5-trap-1}}

## incident_default.log

{{quiz:c5-incident-1}}
