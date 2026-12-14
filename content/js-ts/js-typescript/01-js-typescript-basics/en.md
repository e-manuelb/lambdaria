+++
title = "TypeScript on top of Node"
npc = "Master Ilka Rovena"
hello = [
  "Welcome to the workshop. Here the program is the same, but every value wears a label.",
  "Node will run it without reading the labels, so a second tool has to read them. We will meet both.",
]
after = "Good. Run the checker before you run the program, and keep to the syntax Node can strip."

[techniques.check-types-before-running]
name = "Check the types before running"
desc = "Node strips the types and never checks them. Run `tsc --noEmit` over the whole project, in the editor and in CI, so a type error stops the work before the program starts."

[techniques.unknown-instead-of-any]
name = "`unknown` instead of `any`"
desc = "Type a value you cannot vouch for as `unknown`. The compiler then demands a check before any use, while `any` switches the checking off for that value and everything it touches."

[techniques.erasable-replacements-for-enum]
name = "Erasable replacements for `enum`"
desc = "Use a union of literals or an `as const` object instead of `enum`, and plain fields instead of parameter properties. They are plain types or plain JavaScript, so Node runs them as written."
+++

# The same program, with types

- A `.ts` file runs with `node price.ts`.
- Node removes the types and runs what is left.
- Node does not check them.

## ideia.md

```md
# The same program, with types
- `node price.ts` runs a TypeScript file. Node blanks out the annotations and runs the JavaScript that remains.
- A `.js` twin of the program would print the same. Only the labels differ.
- Erased: `type` declarations, annotations after a name (`: number`) and `import type`. Runtime: every statement, call and value.
- Node does not look for mistakes. A wrong type runs just the same, until the code breaks.
- Blanking keeps every line and column in place, so a stack trace points at the line you wrote.
- Node 26 does this by default. See the Node.js docs, "Modules: TypeScript".
```

```notes
3 = "Same output as the plain JavaScript version."
4 = "Types only live in the source. They are gone when the program runs."
6 = "That is why no source map is needed here."
```

## price.ts

```typescript
type Item = { name: string; cents: number };

function total(items: Item[]): number {
  let sum = 0;
  for (const item of items) {
    sum += item.cents;
  }
  return sum;
}

const cart: Item[] = [
  { name: "map", cents: 450 },
  { name: "key", cents: 1250 },
];
console.log(total(cart));
console.log(`total: ${(total(cart) / 100).toFixed(2)}`);
```

```output
1700
total: 17.00
```

```notes
1 = "Types only: this line disappears before the run."
3 = "`: Item[]` and `: number` are erased. The `function` and its body are runtime JavaScript."
5 = "A normal loop: this is runtime."
11 = "`: Item[]` is erased. The array literal is real."
```

## strip.ts

```typescript
import { stripTypeScriptTypes } from "node:module";

const source = `function double(n: number): number {
  return n * 2;
}`;
const js = stripTypeScriptTypes(source);
console.log(js.replaceAll(" ", "."));
```

```output
function.double(n........).........{
..return.n.*.2;
}
```

```notes
1 = "A runtime import. This Node function is marked experimental, so it also warns on stderr."
3 = "The text to strip. Its first line holds two annotations."
7 = "Each space shows as a dot, so the blanks that replaced the types are visible."
```

# Checking with tsc

- `tsc --noEmit` checks and writes nothing.
- `strict` turns on the strict family of checks.
- A type error is a message from `tsc`, not from Node.

## ideia.md

```md
# Checking with tsc
- `tsc --noEmit` reads the files and prints every type error. It writes no `.js` and runs nothing.
- The project's `tsconfig.json` sets the rules. The runner's one is shown here once: `strict`, `noEmit` and `erasableSyntaxOnly` matter most.
- `strict` is a group of checks. One of them, `strictNullChecks`, makes `undefined` a value you must handle.
- Each message holds the file, line and column, a code such as `TS2345`, and the reason.
- A program with type errors still runs under Node. Only `tsc` complains. See the TSConfig Reference, "strict".
```

```notes
3 = "These three options are the ones to read first."
5 = "The first part of a message says where: `file(line,column)`."
6 = "Both tools are needed: Node runs, `tsc` checks. Node ignores the file."
```

## tsconfig.json

```json
{
  "compilerOptions": {
    "strict": true,
    "noEmit": true,
    "target": "esnext",
    "module": "nodenext",
    "moduleResolution": "nodenext",
    "erasableSyntaxOnly": true,
    "verbatimModuleSyntax": true
  }
}
```

```notes
3 = "Every strict check at once."
4 = "Check only. Write nothing."
8 = "Refuses TypeScript that Node cannot strip."
9 = "`import type` becomes mandatory for type-only imports."
```

## wrong-type.ts

```typescript
function applyDiscount(cents: number, percent: number): number {
  return cents - (cents * percent) / 100;
}

console.log(applyDiscount(2000, "10"));
```

```output
wrong-type.ts(5,33): error TS2345: Argument of type 'string' is not assignable to parameter of type 'number'.
```

```notes
5 = "The call passes text where line 1 asks for a number. `tsc` flags the argument."
```

## strict-null.ts

```typescript
const names = ["ada", "bo"];
const found = names.find((n) => n.startsWith("c"));
console.log(found.toUpperCase());
```

```output
strict-null.ts(3,13): error TS18048: 'found' is possibly 'undefined'.
```

```notes
2 = "`find` returns the element or `undefined`. The type says so."
3 = "Under `strict`, calling a method on that result is refused."
```

## incident-excluded.log

{{quiz:c2-incident-1}}

# Annotations and inference

- The compiler infers most types.
- `any` turns the checks off. `unknown` keeps them.
- Annotate what leaves a file.

## ideia.md

```md
# Annotations and inference
- `const label = "map"` needs no annotation: the compiler infers `string` from the value.
- Annotate where there is nothing to infer from: parameters, and the return type of an exported function.
- An exported signature is a contract. Written down, it does not drift when the body changes.
- `any` accepts everything and allows every operation on it. Types stop checking wherever `any` flows.
- `JSON.parse` returns `any`, so its result slips past the checker.
- `unknown` accepts everything, but allows nothing until you narrow it, for instance with `typeof`.
- Prefer `unknown` for values you cannot vouch for. See the TS Handbook, "Everyday Types".
```

```notes
2 = "Inferred from the value. Nothing is written by hand."
3 = "A parameter has no value to infer from."
6 = "`JSON.parse` is typed to give back `any`."
7 = "After a `typeof` check, the value is narrowed inside the `if`."
```

## inferred.ts

```typescript
const label = "map";
let count = 3;
const tags = ["a", "b"];

export function describe(item: string, qty: unknown): string {
  if (typeof qty === "number") {
    return `${qty} x ${item}`;
  }
  return `? x ${item}`;
}

console.log(typeof label, typeof count, tags.length);
console.log(describe(label, count));
console.log(describe(label, "3"));
```

```output
string number 2
3 x map
? x map
```

```notes
1 = "No annotation: inferred as `string`. Every annotation in this file is erased, and the rest is runtime."
2 = "Inferred as `number`. `let` allows a new number later."
5 = "The annotations are erased. The `export` stays: it is runtime."
6 = "A real `typeof` check at run time. It is also what narrows the type."
```

## loose.ts

```typescript
const raw: unknown = JSON.parse('{"qty": 2}');
const loose: any = JSON.parse('{"qty": 2}');
console.log(loose.qty.toFixed(1));
console.log(raw.qty);
```

```output
loose.ts(4,13): error TS18046: 'raw' is of type 'unknown'.
```

```notes
2 = "`any`: no check on this value, ever."
3 = "Accepted. A wrong field name here would be accepted too."
4 = "Refused: nothing allows a property on `unknown` before a check."
```

## trap-any.ts

{{quiz:c3-trap-1}}

# Only what Node can strip

- `erasableSyntaxOnly` refuses what is not a pure type.
- `enum`, `namespace` and parameter properties make real code.
- Each has a plain replacement.

## ideia.md

```md
# Only what Node can strip
- Stripping only blanks things out. Syntax that needs generated code cannot run under Node.
- `erasableSyntaxOnly` makes `tsc` refuse it: `enum`, a `namespace` that holds values, and parameter properties (`constructor(private x: T)`).
- Replace an `enum` with a union of literals (`"red" | "blue"`), or an `as const` object when you need values at run time.
- Replace a parameter property with a field plus an assignment in the constructor.
- `import type` marks an import as types only, and `verbatimModuleSyntax` requires it. A name such as `PathLike` from `node:fs` exists only as a type, so a plain import of it stops Node. See the TSConfig Reference, "erasableSyntaxOnly".
```

```notes
3 = "All three show up as errors in the next example."
4 = "An `as const` object is runtime JavaScript, and its type can be derived."
6 = "A type-only import is erased entirely."
```

## refused.ts

```typescript
enum Color {
  Red,
  Blue,
}

namespace Tools {
  export const version = 2;
}

class Cart {
  constructor(private items: string[]) {}
}
```

```output
refused.ts(1,6): error TS1294: This syntax is not allowed when 'erasableSyntaxOnly' is enabled.
refused.ts(6,11): error TS1294: This syntax is not allowed when 'erasableSyntaxOnly' is enabled.
refused.ts(11,15): error TS1294: This syntax is not allowed when 'erasableSyntaxOnly' is enabled.
```

```notes
1 = "An `enum` is not a type only: it builds an object when it runs."
6 = "A namespace with a value does the same."
11 = "`private items` declares a field and assigns it, so it is not a pure annotation."
```

## erasable.ts

```typescript
import { statSync } from "node:fs";
import type { Stats } from "node:fs";

type Color = "red" | "blue";
const Level = { low: 1, high: 2 } as const;
type Level = (typeof Level)[keyof typeof Level];

class Cart {
  items: string[];
  constructor(items: string[]) {
    this.items = items;
  }
}

const paint: Color = "red";
const top: Level = Level.high;
const here: Stats = statSync(".");
console.log(paint, top, Level.low);
console.log(new Cart(["map"]).items.length, here.isDirectory());
```

```output
red 2 1
1 true
```

```notes
1 = "Runtime: `statSync` is a real function."
2 = "Erased. It brings in a type only."
4 = "A union of literals: types only, erased."
5 = "A plain object. `as const` is erased, the object stays."
6 = "The same name as the object, as a type: erased."
9 = "A plain field declaration. The `: string[]` annotation is erased; the field stays."
11 = "The assignment is runtime code, written by hand."
```

## incident-syntax.log

{{quiz:c4-incident-1}}

# Extra: what the types do not do

- Types never change what runs.
- `tsc` can emit `.js`, and bundlers also strip types.
- A cast does not convert anything.

## ideia.md

```md
# Extra: what the types do not do
- Erasing types must not change behavior. A program without its types does the same thing.
- A cast (`as number`) is a promise to the checker. It converts nothing and checks nothing.
- `tsc` without `--noEmit` writes `.js` files. Run those with `node`, or give them to a bundler.
- Bundlers and other runtimes also strip the types, and each has its own list of accepted syntax. Node's list is the shortest.
- Data from outside arrives as text or JSON. Its true shape is known only at run time.
- See the Node.js docs, "Modules: TypeScript".
```

```notes
3 = "The checker believes the cast. Nobody tests it."
4 = "Emitting is a build step. Node's stripping needs none."
6 = "Types cannot describe data that has not arrived yet."
```

## lie.ts

```typescript
function double(n: number): number {
  return n + n;
}

const fromJson = JSON.parse('"21"') as number;
console.log(double(fromJson));
console.log(typeof fromJson);
```

```output
2121
string
```

```notes
5 = "`as number` is erased. The value stays the text `21`."
6 = "`+` on two texts joins them. The annotation did not stop it."
```

## emit.sh

```bash
npx tsc --noEmit false --outDir dist
node dist/price.js
```

```notes
1 = "Writes the `.js` files into `dist`."
2 = "Runs the emitted JavaScript."
```

## trap-json.ts

{{quiz:c5-trap-1}}

## incident-runtime.log

{{quiz:c5-incident-1}}
