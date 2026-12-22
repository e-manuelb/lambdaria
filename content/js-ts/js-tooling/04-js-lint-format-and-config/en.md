+++
title = "Lint, format and config"
npc = "Master Celina Lima"
hello = [
  "Put your work on the glass. A lens does not judge you, it only shows what was already there.",
  "Today the tools read the code before anyone runs it.",
]
after = "Clear and even. Let the machine hold the rules, so that people can talk about what the code does."

[techniques.lint-floating-promises-with-types]
name = "Lint with type information"
desc = "Rules such as `no-floating-promises` need the types to know a call returns a promise. Turn on typed linting and they can."

[techniques.check-formatting-in-ci]
name = "Check the formatting in CI"
desc = "`prettier --check` fails the build on unformatted files instead of rewriting them, so the style never drifts."

[techniques.turn-on-stricter-index-checks]
name = "Turn on stricter index checks"
desc = "`noUncheckedIndexedAccess` makes `list[i]` possibly `undefined`, so the missing case is handled before production finds it."
+++

# The linter and its config

- A linter reads, it does not run.
- The config is a JavaScript file.
- Rules catch likely mistakes.

## idea.md

```md
# The linter and its config
- ESLint reads your source and reports patterns that are probably mistakes.
- The flat config, `eslint.config.js`, exports a list of objects. Later entries win over earlier ones.
- Each entry can choose `files`, add `rules` and set options. `recommended` sets are a sensible start.
- A rule is off, `warn` or `error`. Only errors make the command fail.
- The `--fix` option rewrites the findings that have a safe fix.
- To silence one finding, write `// eslint-disable-next-line rule-name -- reason`.
- See the ESLint docs, "Configuration Files".
```

```notes
3 = "Order matters."
7 = "Narrow, and explained."
```

## eslint.config.js

```javascript
import js from "@eslint/js";
import { defineConfig } from "eslint/config";
import tseslint from "typescript-eslint";

export default defineConfig(
  js.configs.recommended,
  {
    files: ["**/*.ts"],
    extends: [tseslint.configs.recommendedTypeChecked],
    languageOptions: { parserOptions: { projectService: true } },
  },
);
```

```notes
6 = "The base rules."
10 = "Lets rules see types."
```

## finding.ts

```typescript
export function sum(prices: number[]) {
  let total = 0;
  let unit = "coins";
  for (const p of prices) total += p;
  return total;
}
```

```output
finding.ts
  3:7  error  'unit' is never reassigned. Use 'const' instead  prefer-const
  3:7  error  'unit' is assigned a value but never used        @typescript-eslint/no-unused-vars

✖ 2 problems (2 errors, 0 warnings)
  1 error and 0 warnings potentially fixable with the `--fix` option.
```

```notes
3 = "Never changed, never used."
```

## empty.ts

```typescript
export function read(text: string) {
  let value: unknown = null;
  try {
    value = JSON.parse(text);
  } catch {}
  if (true) return value;
}
```

```output
empty.ts
  5:11  error  Empty block statement          no-empty
  6:7   error  Unexpected constant condition  no-constant-condition

✖ 2 problems (2 errors, 0 warnings)
```

```notes
5 = "A failure swallowed in silence."
6 = "This `if` never changes."
```

## trap_disable.ts

{{quiz:c1-trap-1}}

# Typed linting and promises

- Some rules need types.
- A forgotten `await` is found.
- So is an async callback nobody waits for.

## idea.md

```md
# Typed linting and promises
- Without types, a linter cannot know that `save()` returns a promise.
- With `projectService`, rules ask the TypeScript compiler about each expression.
- A typed rule without `projectService` or `project` stops ESLint with a configuration error.
- `no-floating-promises` flags a promise that is neither awaited, returned, caught nor marked with `void`.
- `no-misused-promises` flags an async function given where a `void` callback is expected, such as in `forEach`.
- `void task()` silences the rule without handling a failure. Keep a `.catch` there.
- Typed rules are slower, since they load the whole project.
- See the typescript-eslint docs, "Linting with Type Information" and "no-floating-promises".
```

```notes
3 = "The compiler helps the linter."
6 = "Silent is not handled."
```

## floating.ts

```typescript
const save = (id: string) => Promise.resolve(console.log("saved", id));

export function store(ids: string[]) {
  save("first");
  ids.forEach(async (id) => {
    await save(id);
  });
}
```

```output
floating.ts
  4:3   error  Promises must be awaited, end with a call to .catch, end with a call to .then with a rejection handler or be explicitly marked as ignored with the `void` operator  @typescript-eslint/no-floating-promises
  5:15  error  Promise returned in function argument where a void return was expected                                                                                              @typescript-eslint/no-misused-promises

✖ 2 problems (2 errors, 0 warnings)
```

```notes
4 = "Nobody waits for this one."
5 = "`forEach` ignores the promises."
```

## unsafe.ts

```typescript
export function total(body: string): number {
  const data = JSON.parse(body);
  return data.price * 2;
}

export async function label() {
  return await "ready";
}
```

```output
unsafe.ts
  2:9   error  Unsafe assignment of an `any` value                         @typescript-eslint/no-unsafe-assignment
  3:15  error  Unsafe member access .price on an `any` value               @typescript-eslint/no-unsafe-member-access
  7:10  error  Unexpected `await` of a non-Promise (non-"Thenable") value  @typescript-eslint/await-thenable

✖ 3 problems (3 errors, 0 warnings)
```

```notes
2 = "`JSON.parse` returns `any`."
7 = "Nothing to wait for."
```

## handled.ts

```typescript
const save = async (id: string) => {
  if (id === "") throw new RangeError("empty id");
  return `saved ${id}`;
};

async function store(ids: string[]) {
  const results = await Promise.allSettled(ids.map((id) => save(id)));
  for (const result of results) {
    console.log(result.status === "fulfilled" ? result.value : "failed");
  }
}

await store(["a1", "", "b2"]);
```

```output
saved a1
failed
saved b2
```

```notes
7 = "Every promise is awaited."
9 = "No failure is lost."
```

## incident_crash.log

{{quiz:c2-incident-1}}

# Prettier in CI

- Prettier decides the layout.
- `--check` only reports.
- CI runs the check.

## idea.md

```md
# Prettier in CI
- Prettier reprints code in one style, ending arguments about spaces and commas.
- `prettier --write .` rewrites files. Run it on your machine or on save.
- `prettier --check .` writes nothing and exits with code 1 if a file differs.
- Formatting is not linting: Prettier handles layout, ESLint handles likely mistakes.
- Pin the version, because a new release can change how code is printed.
- See the Prettier docs, "CLI".
```

```notes
3 = "For you."
4 = "For the robot."
```

## menu.ts

```typescript
const menu = {name:"soup", price: 8}
console.log( menu )
export {}
```

```output
Checking formatting...
[warn] menu.ts
[warn] Code style issues found in the above file. Run Prettier with --write to fix.
```

```notes
2 = "Extra spaces, no semicolon."
```

## tidy.ts

```typescript
const menu = { name: "soup", price: 8 };
console.log(menu);
export {};
```

```output
Checking formatting...
All matched files use Prettier code style!
```

```notes
1 = "The same data, formatted."
```

## rules.js

```javascript
export function isOpen(hour) {
  if (hour == "12") {
    debugger;
    return false;
  }
  return hour > 8;
}
```

```output
rules.js
  3:5  error  Unexpected 'debugger' statement  no-debugger

✖ 1 problem (1 error, 0 warnings)
```

```notes
2 = "Loose equality is not a default rule."
3 = "Left behind by accident."
```

## incident_format.log

{{quiz:c3-incident-1}}

# Stricter compiler options

- `strict` is not everything.
- An index may be empty.
- Optional is not undefined.

## idea.md

```md
# Stricter compiler options
- With `strict`, `list[i]` still has the element type, even past the end.
- `noUncheckedIndexedAccess` adds `| undefined` to every index and record access.
- A `for...of` loop visits only existing elements, so its variable keeps the element type.
- Handle it with a check or `??`, which falls back only for `null` or `undefined`. `!` only hides it.
- `exactOptionalPropertyTypes` says `nick?: string` may be absent, but not set to `undefined`.
- The difference shows in `"nick" in user` and in spreads that overwrite a value.
- See the TSConfig Reference.
```

```notes
3 = "Past the end."
5 = "Absent or undefined: not the same."
```

## index.ts

```typescript
const queue: string[] = ["ana"];

const next = queue[1];
console.log(next.toUpperCase());
export {};
```

```output
index.ts(4,13): error TS18048: 'next' is possibly 'undefined'.
```

```notes
3 = "The type now includes `undefined`."
```

## optional.ts

```typescript
interface User {
  name: string;
  nick?: string;
}

export const user: User = { name: "bia", nick: undefined };
```

```output
optional.ts(6,14): error TS2375: Type '{ name: string; nick: undefined; }' is not assignable to type 'User' with 'exactOptionalPropertyTypes: true'. Consider adding 'undefined' to the types of the target's properties.
  Types of property 'nick' are incompatible.
    Type 'undefined' is not assignable to type 'string'.
```

```notes
3 = "May be missing."
6 = "Present, holding undefined."
```

## guarded.ts

```typescript
const queue: string[] = ["ana"];
const prices: Record<string, number> = { soup: 8 };

const next = queue[1];
if (next === undefined) {
  console.log("the queue is empty here");
}
console.log(prices.bread ?? 0);
console.log("soup" in prices, "bread" in prices);
export {};
```

```output
the queue is empty here
0
true false
```

```notes
5 = "Handled, not hidden."
8 = "A fallback for absent keys."
```

## returns.ts

```typescript
export function fee(km: number) {
  if (km <= 10) {
    return 8;
  }
}
```

```output
returns.ts(1,17): error TS7030: Not all code paths return a value.
```

```notes
1 = "A path returns nothing."
```

## incident_undefined.log

{{quiz:c4-incident-1}}

# Extra: the pipeline and the future

- Order the checks by cost.
- Install from the lock.
- Builds and compilers keep changing.

## idea.md

```md
# Extra: the pipeline and the future
- A typical pipeline runs format check, lint, type check and tests, and fails at the first problem.
- Start with `npm ci`, so the tool versions are the ones in the lockfile.
- A new version of a linter may add rules, so upgrade in its own change.
- A bundler joins modules into fewer files, mostly for browsers. A server often does not need one.
- TypeScript 7 rebuilt the compiler as native code, so type checks are much faster. The examples here run on 6.0.
- Lambdaria's own CI runs format, Clippy with warnings as errors, tests and a build, in the same spirit.
```

```notes
2 = "Cheapest first."
4 = "One change at a time."
```

## ci.yml

```yaml
name: ci
on: [pull_request]
jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: actions/setup-node@v6
        with:
          node-version: 26
      # prettier, eslint and typescript are devDependencies: npm ci installs them
      - run: npm ci
      - run: npx prettier --check .
      - run: npx eslint .
      - run: npx tsc --noEmit
      - run: node --test
```

```notes
12 = "Exact versions first."
13 = "Fast checks before slow ones."
```

## pipeline.ts

```typescript
const steps = [
  { name: "format", ok: true },
  { name: "lint", ok: false },
  { name: "types", ok: true },
  { name: "tests", ok: true },
];

for (const step of steps) {
  console.log(`${step.name}: ${step.ok ? "ok" : "failed"}`);
  if (!step.ok) {
    console.log("stopping here");
    break;
  }
}
export {};
```

```output
format: ok
lint: failed
stopping here
```

```notes
8 = "In order."
11 = "Later steps never run."
```

## incident_upgrade.log

{{quiz:c5-incident-1}}
