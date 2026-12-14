+++
title = "Generics"
npc = "Master Ottoline Brandt"
hello = [
  "Ah, a visitor. A box that holds whatever you give it is easy to build. A box that remembers what you gave it is the craft.",
  "Today you will write functions and containers that keep your types, and learn where a type parameter helps and where it only decorates.",
]
after = "Well done. Let the type travel with the value, and ask for a parameter only when it links two places."

[techniques.constrain-with-keyof]
name = "Constrain with extends and keyof"
desc = "When a function reads a field by name, declare `K extends keyof T` and return `T[K]`. A misspelled key then stops the build, and the result has the type of that field. Constrain `T` to the shape the body really needs, not to `object`."

[techniques.type-the-miss-in-generic-containers]
name = "Type the miss in generic containers"
desc = "A generic cache or lookup can fail to find a key, so its `get` returns `V | undefined`, and callers must check. Return `Result<T, E>` when you need to say why it failed."

[techniques.generic-only-when-it-links-types]
name = "Use a generic only when it links types"
desc = "A type parameter earns its place when it appears in two or more spots, such as an argument and the result. One that appears only in the return type is a cast in disguise: return `unknown` and validate."
+++

# Generic functions

- A type parameter is a placeholder that the call fills in.
- Usually the checker infers it from the arguments, so you rarely write it.

## ideia.md

```md
# Generic functions
- `function first<T>(items: T[]): T | undefined` says: whatever the element type is, the result has that same type.
- `T` is a type parameter. It is not a value, and it is erased before Node runs the file.
- At each call the checker infers `T` from the arguments: `first([4, 8])` gives `number | undefined`, and `first(["a"])` gives `string | undefined`.
- A function may have several parameters, such as `pair<A, B>`. Each one is inferred on its own.
- Writing `first<number>(...)` is allowed and fixes `T`, so a wrong argument becomes an error. Leave it out when inference already works.
- Compare `any`: `(items: any[]): any` accepts everything and hands back something the checker no longer tracks. `T` keeps the link.
- See the TypeScript Handbook, "Generics".
```

```notes
3 = "Not a value: erased, like every type."
4 = "Inference reads the arguments of the call."
6 = "An explicit argument is a check, not a conversion."
```

## first.ts

```typescript
function first<T>(items: T[]): T | undefined {
  return items[0];
}

function pair<A, B>(a: A, b: B): [A, B] {
  return [a, b];
}

const n = first([4, 8, 15]);
const s = first(["tea", "rope"]);
const none = first([]);
console.log(n, s, none);
console.log(pair("hp", 30));
```

```output
4 tea undefined
[ 'hp', 30 ]
```

```notes
1 = "Types only: `<T>` and both annotations are erased. The body is plain JavaScript."
5 = "`A` and `B` are inferred apart, so the tuple keeps both types."
10 = "Here `T` is `number`, so `n` is `number | undefined`."
```

## explicit.ts

```typescript
function first<T>(items: T[]): T | undefined {
  return items[0];
}
const a: string | undefined = first([1, 2, 3]);
const b = first<number>(["x"]);
```

```output
explicit.ts(4,7): error TS2322: Type 'number | undefined' is not assignable to type 'string | undefined'.
  Type 'number' is not assignable to type 'string'.
explicit.ts(5,26): error TS2322: Type 'string' is not assignable to type 'number'.
```

```notes
4 = "`T` is `number` from the array, so the result cannot go into a `string`."
5 = "`<number>` fixed `T`, and the text no longer fits."
```

# Constraints and keyof

- `extends` limits what a type parameter may be, so the body can rely on it.
- `keyof T` is the union of the key names, and `T[K]` is the type at one key.

## ideia.md

```md
# Constraints and `keyof`
- A bare `T` can be anything, so the body can do almost nothing with it. `T extends { length: number }` promises a `length`, and now `item.length` compiles.
- `keyof T` is the union of the property names of `T`. For `{ name: string; hp: number }` it is `"name" | "hp"`.
- `K extends keyof T` limits a parameter to real keys, and `T[K]` is the type found at that key.
- So `pluck(hero, "hp")` returns a `number`, and `pluck(hero, "nmae")` does not compile.
- Constrain to what the body needs. `T extends object` hides a missing property: the body must then cast to read it.
- See the TypeScript Handbook, "Keyof Type Operator" and "Indexed Access Types".
```

```notes
5 = "The key decides the result type."
6 = "A loose constraint pushes the work to a cast."
```

## field.ts

```typescript
function pluck<T, K extends keyof T>(item: T, key: K): T[K] {
  return item[key];
}

function longest<T extends { length: number }>(a: T, b: T): T {
  return a.length >= b.length ? a : b;
}

const hero = { name: "Ada", hp: 30 };
console.log(pluck(hero, "name"), pluck(hero, "hp") + 1);
console.log(longest("ox", "bear"), longest([1, 2, 3], [4]));
```

```output
Ada 31
bear [ 1, 2, 3 ]
```

```notes
1 = "The bounds on `K` and the return type `T[K]` are erased. `item[key]` is what runs."
5 = "`extends` here is a type bound, erased as well."
10 = "`pluck(hero, \"hp\")` is a `number`, so adding 1 compiles."
```

## wrong-key.ts

```typescript
function pluck<T, K extends keyof T>(item: T, key: K): T[K] {
  return item[key];
}

const hero = { name: "Ada", hp: 30 };
console.log(pluck(hero, "nmae"));
```

```output
wrong-key.ts(6,25): error TS2345: Argument of type '"nmae"' is not assignable to parameter of type '"name" | "hp"'.
```

```notes
6 = "A typo in the key: the message lists the keys that exist."
```

## armadilha-solta.ts

{{quiz:c2-trap-1}}

## incidente-ordenar.log

{{quiz:c2-incident-1}}

# Generic types and classes

- Types and classes can take type parameters too.
- A container that may not find its key must say so in the type.

## ideia.md

```md
# Generic types and classes
- A class or a type alias can declare parameters: `class Cache<K, V>` and `type Result<T, E>`. Each use fills them in: `Cache<string, number>`.
- Inside the class, `K` and `V` appear in fields and methods, and every method keeps them consistent.
- A lookup may find nothing. Its honest type is `V | undefined`, and the caller must check. A `get` typed `V` lies on every miss.
- `Result<T, E>` is a union with a tag: `{ ok: true; value: T } | { ok: false; error: E }`. Testing `ok` narrows it, as in the last chapter.
- A parameter may have a default, such as `type Box<T = string>`, and then `Box` alone means `Box<string>`.
- Generics are erased: a `Cache<string, number>` and a `Cache<number, string>` are the same class at run time.
- See the TypeScript Handbook, "Generics" (generic classes and types).
- The same idea in Lambdaria's Rust: `T: Serialize` helpers in `crates/shared/src/protocol.rs` are bounded generic functions.
```

```notes
2 = "Both forms take parameters."
4 = "The miss belongs in the type."
5 = "Same tag idea as the unions chapter."
7 = "One class at run time, however many type arguments."
```

## cache.ts

```typescript
class Cache<K, V> {
  #items = new Map<K, V>();

  get(key: K): V | undefined {
    return this.#items.get(key);
  }

  set(key: K, value: V): this {
    this.#items.set(key, value);
    return this;
  }

  get size(): number {
    return this.#items.size;
  }
}

const lengths = new Cache<string, number>();
lengths.set("tea", 3).set("rope", 4);
console.log(lengths.get("rope"), lengths.get("oak"), lengths.size);
```

```output
4 undefined 2
```

```notes
1 = "`<K, V>` is erased. The class is ordinary JavaScript with a `#items` field."
4 = "`V | undefined` is a type only: the real value is whatever `Map.get` gives."
8 = "`this` as a return type lets calls chain, and is erased."
19 = "`Cache<string, number>` is checked here, and gone at run time."
```

## result.ts

```typescript
type Result<T, E> = { ok: true; value: T } | { ok: false; error: E };

function parsePort(text: string): Result<number, string> {
  const port = Number(text);
  if (!Number.isInteger(port) || port < 1 || port > 65535) {
    return { ok: false, error: "bad port: " + text };
  }
  return { ok: true, value: port };
}

for (const text of ["8080", "http"]) {
  const result = parsePort(text);
  console.log(result.ok ? result.value + 1 : result.error);
}
```

```output
8081
bad port: http
```

```notes
1 = "A generic alias: erased."
13 = "Testing `ok` narrows: `value` exists in one branch and `error` in the other."
```

## incidente-cache.log

{{quiz:c3-incident-1}}

# Variance in practice

- A value of a subtype may be used where its supertype is expected.
- Where the value can be written to, that rule is unsound.

## ideia.md

```md
# Variance in practice
- A `Cat` has everything an `Animal` has, so a `Cat` fits where an `Animal` is expected. Arrays follow: `Cat[]` is accepted as `Animal[]`.
- That is safe only for reading. Through the `Animal[]` name, code can push a plain `Animal`, and the original `Cat[]` then holds something without `meow`. The checker allows it anyway.
- `readonly Animal[]` has no `push`, so the same assignment is sound. `string[]` is accepted as `readonly unknown[]` for the same reason.
- Function parameters go the other way. A function that accepts any `Animal` can stand in for one that handles a `Cat`, but not the opposite.
- With `strict`, a property written as `feed: (a: Animal) => void` is checked that way. A method written as `feed(a: Animal): void` is checked more loosely, so a function that needs a `Cat` is accepted by mistake.
- Take parameters as `readonly T[]` when you only read, and use the property form for callbacks.
- See the TypeScript Handbook, "Generics" and "More on Functions".
```

```notes
3 = "The unsound case: a write through the wider type."
4 = "Remove the writes, and the problem goes away."
6 = "`strictFunctionTypes` covers property syntax, not method syntax."
```

## read.ts

```typescript
type Animal = { name: string };
type Cat = { name: string; meow: () => string };

function show(items: readonly Animal[]): string {
  return items.map((item) => item.name).join(",");
}

const cats: Cat[] = [{ name: "Mia", meow: () => "meow" }];
const animals: Animal[] = cats;
animals.push({ name: "Rex" });
console.log(show(cats));
console.log(typeof cats[1].meow);
```

```output
Mia,Rex
undefined
```

```notes
4 = "A `readonly` parameter promises not to write, so `cats` is safe to pass."
9 = "The checker accepts this assignment. It is the unsound step."
10 = "`push` through `animals` writes an `Animal` into the cat list."
12 = "The type says `meow` is a function, and at run time it is not there."
```

## variance.ts

```typescript
type Animal = { name: string };
type Cat = { name: string; meow: () => string };
type AsMethod = { feed(animal: Animal): void };
type AsProperty = { feed: (animal: Animal) => void };

const catFeeder = (cat: Cat): void => {};
const a: AsMethod = { feed: catFeeder };
const b: AsProperty = { feed: catFeeder };

const words: string[] = ["a"];
const view: readonly unknown[] = words;
view.push("b");
```

```output
variance.ts(8,25): error TS2322: Type '(cat: Cat) => void' is not assignable to type '(animal: Animal) => void'.
  Types of parameters 'cat' and 'animal' are incompatible.
    Property 'meow' is missing in type 'Animal' but required in type 'Cat'.
variance.ts(12,6): error TS2339: Property 'push' does not exist on type 'readonly unknown[]'.
```

```notes
7 = "Method syntax: the checker accepts a function that needs a `Cat`. It should not."
8 = "Property syntax: refused, because the parameter would receive any `Animal`."
11 = "`string[]` goes into `readonly unknown[]` without a problem."
12 = "No `push` on a read-only view."
```

# Extra: when not to use a generic

- A type parameter must link two places.
- One that links nothing is a cast, or just noise.

## ideia.md

```md
# Extra: when not to use a generic
- Count where `T` appears. In `first<T>(items: T[]): T | undefined` it is in the argument and the result: it links them.
- If `T` appears once, it links nothing. `size<T extends string>(text: T): number` does the same as `size(text: string)`, with more to read.
- If `T` appears only in the return type, such as `load<T>(text: string): T`, the caller names a type and the body cannot prove it. That is `any` in disguise.
- The honest forms: return `unknown` and validate, or write the shape once in a schema and derive the type from it.
- A generic with no constraint is also a warning. If the body needs to read something, say what, with `extends`.
- Start without a generic. Add one when you write the same function a second time for another type.
- See the TypeScript Handbook, "Generics" (generic constraints).
```

```notes
2 = "A quick test: count the uses."
3 = "A single use adds reading, not safety."
4 = "The type comes from the caller's wish, and nothing checks it."
```

## direct.ts

```typescript
function size<T extends string>(text: T): number {
  return text.length;
}

function sizePlain(text: string): number {
  return text.length;
}

function load<T>(text: string): T {
  return JSON.parse(text);
}

const config = load<{ port: number }>('{"host": "a"}');
console.log(size("rope"), sizePlain("rope"));
console.log(config.port);
```

```output
4 4
undefined
```

```notes
1 = "`T` appears once: it links nothing, and `sizePlain` does the same."
9 = "`T` is only in the result. `JSON.parse` gives `any`, which fits any `T`."
13 = "The caller names a type, and nothing checks it against the data."
15 = "The data had no `port`, so the read gives `undefined`."
```

## disguise.ts

```typescript
function load(text: string): unknown {
  return JSON.parse(text);
}

const config = load('{"host": "a"}');
console.log(config.port);
```

```output
disguise.ts(6,13): error TS18046: 'config' is of type 'unknown'.
```

```notes
1 = "Returning `unknown` says the truth: the shape is not known yet."
6 = "The checker stops the read until the data is validated."
```

## armadilha-ambiente.ts

{{quiz:c5-trap-1}}

## incidente-config.log

{{quiz:c5-incident-1}}
