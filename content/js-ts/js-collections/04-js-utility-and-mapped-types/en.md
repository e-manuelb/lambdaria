+++
title = "Utility and mapped types"
npc = "Master Orlen Vasque"
hello = [
  "Come in. A good type is not typed twice: it is built from another one, so the two cannot drift apart.",
  "Today you will derive types, transform them key by key, and make the compiler read your strings.",
]
after = "Good. Derive instead of copying, patch with a patch type, and let templates guard the names."

[techniques.derive-types-from-their-source]
name = "Derive types from their source"
desc = "Build a type from the one that already exists with `Pick`, `Omit`, `ReturnType` or a mapped type, instead of retyping its fields. When the source changes, every derived type follows and `tsc` flags what no longer fits."

[techniques.partial-is-for-patches]
name = "`Partial` is for patches"
desc = "Use `Partial<T>` for an update that names only what changes, and merge it into the stored record. Never save a `Partial` as the whole record: the keys it left out are written as missing."

[techniques.template-literals-for-names]
name = "Template literal types for names"
desc = "Type event names and routes as template literal types built from small unions. A misspelled name then fails in `tsc`, and `infer` can pull the parameters out of a route."
+++

# Utility types

- A utility type builds a new type from an existing one.
- `Partial` makes keys optional, `Pick` keeps some, `Omit` drops some.
- `ReturnType` and `Awaited` read the types of functions and promises.

## ideia.md

```md
# Utility types
- A utility type builds a type from another one, so the new type follows its source.
- `Pick<T, K>` keeps the listed keys. `Omit<T, K>` drops them.
- `Partial<T>` makes every key optional, `Required<T>` mandatory, `Readonly<T>` write-protected.
- `Partial` fits a patch: the caller names only what changes. It does not fit a full replacement.
- `ReturnType<F>` and `Parameters<F>` read a function's type, as in `ReturnType<typeof fn>`. `Awaited<T>` unwraps a promise.
- All of them are erased before Node runs the file. See the TS Handbook, "Utility Types".
```

```notes
2 = "Both take the keys as string literal types."
4 = "A patch is a `Partial`. A stored record is not."
5 = "`typeof fn` in a type position takes the type of a value that exists."
6 = "Erased: they only exist for `tsc`."
```

## utilities.ts

```typescript
type Player = { id: number; name: string; level: number; guild: string };

type Summary = Pick<Player, "id" | "name">;
type NewPlayer = Omit<Player, "id">;
type Patch = Partial<Player>;

function applyPatch(player: Readonly<Player>, patch: Patch): Player {
  return { ...player, ...patch };
}

const ada: Player = { id: 1, name: "Ada", level: 4, guild: "maps" };
const summary: Summary = { id: ada.id, name: ada.name };
const fresh: NewPlayer = { name: "Bo", level: 1, guild: "keys" };
console.log(summary);
console.log(fresh);
console.log(applyPatch(ada, { level: 5 }));
```

```output
{ id: 1, name: 'Ada' }
{ name: 'Bo', level: 1, guild: 'keys' }
{ id: 1, name: 'Ada', level: 5, guild: 'maps' }
```

```notes
1 = "Every `type` line is erased. Only the function body and the `const` and `console.log` lines run."
3 = "`Pick` keeps `id` and `name` and nothing else."
4 = "`Omit` drops `id`: a new player has none yet."
7 = "`Readonly` makes `tsc` refuse writes to `player` inside the function."
```

## derived.ts

```typescript
async function loadPlayer(id: number, withGuild: boolean) {
  return { id, name: "Ada", guild: withGuild ? "maps" : null };
}

type Loaded = Awaited<ReturnType<typeof loadPlayer>>;
type Args = Parameters<typeof loadPlayer>;

const args: Args = [7, true];
const loaded: Loaded = await loadPlayer(...args);
console.log(args);
console.log(loaded);
```

```output
[ 7, true ]
{ id: 7, name: 'Ada', guild: 'maps' }
```

```notes
5 = "`ReturnType` gives the promise and `Awaited` the object inside it."
9 = "The top-level `await` is runtime. The annotation is erased."
```

## incident-partial.log

{{quiz:c1-incident-1}}

# Mapped types

- `[K in keyof T]` visits every key of `T`.
- The value type is yours to choose.
- `as` renames a key or drops it.

## ideia.md

```md
# Mapped types
- `{ [K in keyof T]: X }` builds an object type with the same keys as `T` and `X` as each value type.
- `T[K]` is the type of key `K` in `T`. Reuse it to keep the original value types.
- A `readonly` or `?` in front adds the modifier to every key. A `-` in front removes it.
- `as` after the key remaps it: a template literal renames it, and `never` drops it.
- Mapped types are the base of `Partial`, `Pick` and `Readonly`. Each one is a few lines.
- `Readonly` is shallow: it protects the keys, not what the values hold. See the TS Handbook, "Mapped Types".
```

```notes
2 = "The value type is any type, built from `K` and `T[K]` if you wish."
4 = "`-readonly` and `-?` are valid forms."
5 = "`never` as the new key removes the key from the result."
7 = "A readonly array field can still be changed through its methods unless it is typed as `readonly string[]`."
```

## mapped.ts

```typescript
type Stock = { maps: number; keys: number };

type Low<T> = { [K in keyof T]: boolean };
type Getters<T> = {
  [K in keyof T as `get${Capitalize<string & K>}`]: () => T[K];
};

const stock: Stock = { maps: 4, keys: 0 };
const low: Low<Stock> = { maps: stock.maps < 2, keys: stock.keys < 2 };
const reader: Getters<Stock> = {
  getMaps: () => stock.maps,
  getKeys: () => stock.keys,
};
console.log(low);
console.log(reader.getKeys());
```

```output
{ maps: false, keys: true }
0
```

```notes
1 = "Types only, like every `type` line. The object literals below are the runtime part."
3 = "Same keys as `Stock`, every value a boolean."
5 = "`as` renames each key: `maps` becomes `getMaps`."
```

## frozen.ts

```typescript
type Frozen<T> = { readonly [K in keyof T]: T[K] };
type Config = { limit: number; tags: string[] };

const config: Frozen<Config> = { limit: 3, tags: ["a"] };
config.tags.push("b");
config.limit = 4;
```

```output
frozen.ts(6,8): error TS2540: Cannot assign to 'limit' because it is a read-only property.
```

```notes
5 = "Accepted: the key `tags` is protected, but the array it holds is not."
6 = "Refused: `limit` is read-only."
```

## incident-shallow.log

{{quiz:c2-incident-1}}

# Conditional types and infer

- `A extends B ? X : Y` picks a type from a test.
- `infer` names a piece of the tested type.
- A conditional over a union runs once per member.

## ideia.md

```md
# Conditional types and infer
- `T extends U ? X : Y` is `X` when `T` fits `U`, and `Y` otherwise. It is decided by `tsc`, not at run time.
- `infer N` inside the test names a piece of `T` and makes it usable in `X`.
- `ReturnType` and `Awaited` are written this way.
- With a bare type parameter, the test runs once for each member of a union and joins the results.
- To test the union as a whole, wrap both sides: `[T] extends [U]`.
- Use it for small questions about a type. See the TS Handbook, "Conditional Types".
```

```notes
3 = "`infer` only appears after `extends`, inside the test."
5 = "A distributive conditional: `A | B` becomes the result for `A` joined with the result for `B`."
6 = "Square brackets switch the distribution off."
```

## conditional.ts

```typescript
type ElementOf<T> = T extends readonly (infer U)[] ? U : T;
type NameOf<T> = T extends { name: infer N } ? N : "none";

function first<T extends readonly unknown[]>(list: T): ElementOf<T> | undefined {
  return list[0] as ElementOf<T> | undefined;
}

const a: NameOf<{ name: "Ada"; level: 3 }> = "Ada";
const b: NameOf<{ level: 3 }> = "none";
const c: ElementOf<number[]> = first([10, 20]) ?? 0;
console.log(a, b, c);
```

```output
Ada none 10
```

```notes
1 = "`infer U` names the element type of an array."
2 = "An object with a `name` gives its type. Any other gives the text `none`."
5 = "The cast is erased. It tells `tsc` what the conditional cannot work out inside the function."
10 = "`ElementOf<number[]>` is `number`."
```

## distributive.ts

```typescript
type Wrap<T> = T extends unknown ? T[] : never;
type Whole<T> = [T] extends [unknown] ? T[] : never;

const each: Wrap<string | number> = ["a"];
const once: Whole<string | number> = ["a", 1];
const bad: Wrap<string | number> = ["a", 1];
```

```output
distributive.ts(6,7): error TS2322: Type '(string | number)[]' is not assignable to type 'string[] | number[]'.
  Type '(string | number)[]' is not assignable to type 'string[]'.
    Type 'string | number' is not assignable to type 'string'.
      Type 'number' is not assignable to type 'string'.
```

```notes
1 = "`T` is bare, so the test runs for `string` and for `number` and joins: `string[] | number[]`."
2 = "Wrapped in brackets, the union is tested as one: `(string | number)[]`."
5 = "Accepted: a mixed array is one array of the union."
6 = "Refused: `Wrap` wants an array of only strings or only numbers."
```

# Template literal types

- A template literal type builds string types.
- Unions inside it multiply out.
- `infer` can take a route apart.

## ideia.md

```md
# Template literal types
- A string type may be a template: `` `${A}:${B}` `` is every text of that shape.
- Each union inside the template multiplies out: two entities and two actions give four names.
- A function that takes that type refuses any other string, so a typo stops at `tsc`.
- With `infer`, a type can read a string: `` `/maps/:${infer P}` `` captures what follows the colon.
- `Capitalize`, `Lowercase` and `Uppercase` change the case of a string type.
- Types do not exist at run time: a string built from a variable is plain `string`. See the TS Handbook, "Template Literal Types".
```

```notes
3 = "`${\"map\" | \"pin\"}:added` gives `map:added` and `pin:added`."
4 = "The error appears at the call, before the program runs."
5 = "`infer` captures a piece of the string, as in the conditional types."
7 = "A cast or a `string` variable bypasses the check."
```

## routes.ts

```typescript
type Entity = "map" | "pin";
type Action = "added" | "removed";
type EventName = `${Entity}:${Action}`;

type Params<S extends string> = S extends `${string}:${infer P}/${infer Rest}`
  ? P | Params<`/${Rest}`>
  : S extends `${string}:${infer P}`
    ? P
    : never;

const counts: Record<EventName, number> = {
  "map:added": 0,
  "map:removed": 0,
  "pin:added": 0,
  "pin:removed": 0,
};

function emit(event: EventName): void {
  counts[event] += 1;
}

function build<R extends string>(route: R, params: Record<Params<R>, string | number>): string {
  let path: string = route;
  for (const [name, value] of Object.entries(params)) {
    path = path.replace(`:${name}`, String(value));
  }
  return path;
}

emit("map:added");
emit("pin:added");
emit("pin:added");
console.log(counts);
console.log(build("/maps/:id/pins/:pin", { id: 12, pin: 3 }));
```

```output
{ 'map:added': 1, 'map:removed': 0, 'pin:added': 2, 'pin:removed': 0 }
/maps/12/pins/3
```

```notes
3 = "Four names: the two unions multiplied out."
5 = "`Params` reads a route and gives the names after each colon."
11 = "`Record<EventName, number>` needs exactly those four keys."
23 = "The only parameter names allowed are `id` and `pin`."
24 = "Runtime: `Object.entries` lists the pairs that were passed."
```

## events.ts

```typescript
type EventName = `${"map" | "pin"}:${"added" | "removed"}`;

function emit(event: EventName): void {
  console.log(event);
}

emit("pin:removed");
emit("pin:remove");
emit("tag:added");
```

```output
events.ts(8,6): error TS2345: Argument of type '"pin:remove"' is not assignable to parameter of type '"map:added" | "map:removed" | "pin:added" | "pin:removed"'.
events.ts(9,6): error TS2345: Argument of type '"tag:added"' is not assignable to parameter of type '"map:added" | "map:removed" | "pin:added" | "pin:removed"'.
```

```notes
8 = "One letter short: refused."
9 = "An unknown entity: refused."
```

## incident-route.log

{{quiz:c4-incident-1}}

# Extra: keep types readable

- A named type reads better than a deep stack of utilities.
- An `interface` keeps its name in messages.
- Derive when it saves work, and stop when it hides meaning.

## ideia.md

```md
# Extra: keep types readable
- Each utility is easy alone. Five stacked in one line are not, and nobody can say what the result is.
- Give a useful combination a name once: `type Patch<T> = Partial<Omit<T, "id">>`.
- An `interface` with `extends` keeps its name in error messages. Long intersections and mapped types often print in full.
- Use a plain `interface` for a plain object that is written once and read often.
- Derive only when the derived type must follow the source. A type used once may be written out.
- The editor shows the final shape of a type when you hover over it.
```

```notes
3 = "A name documents the intent, and the compiler checks the body."
4 = "The message for an interface names it. Compare the next example."
7 = "Hover before you write a tenth utility around a type."
```

## legible.ts

```typescript
interface Base {
  id: number;
  name: string;
}

interface Mage extends Base {
  mana: number;
}

type Patch<T extends { id: number }> = Partial<Omit<T, "id">>;

function update(mage: Mage, patch: Patch<Mage>): Mage {
  return { ...mage, ...patch };
}

console.log(update({ id: 1, name: "Ada", mana: 5 }, { mana: 9 }));
```

```output
{ id: 1, name: 'Ada', mana: 9 }
```

```notes
1 = "Types only. The function body and the last line are the runtime part."
11 = "One named helper. Every call site reads `Patch<Mage>`."
```

## message.ts

```typescript
interface Mage {
  id: number;
  mana: number;
}

type Draft = Required<Omit<Partial<Mage>, "id">> & { kind: string };

const a: Mage = { id: 1 };
const b: Draft = { mana: 3 };
```

```output
message.ts(8,7): error TS2741: Property 'mana' is missing in type '{ id: number; }' but required in type 'Mage'.
message.ts(9,7): error TS2322: Type '{ mana: number; }' is not assignable to type 'Draft'.
  Property 'kind' is missing in type '{ mana: number; }' but required in type '{ kind: string; }'.
```

```notes
7 = "Three utilities and an intersection in one line."
8 = "The message names `Mage`."
9 = "The message points at the unnamed part `{ kind: string; }`, not at a name you wrote."
```

## trap-copy.ts

{{quiz:c5-trap-1}}
