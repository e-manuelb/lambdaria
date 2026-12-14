+++
title = "Exceptions and Error objects"
npc = "Master Odalys Finch"
hello = [
  "Welcome to the bell tower. When something breaks in Lambdaria, a bell rings, and a good bell says who rang it and from which floor.",
  "Today you learn what to throw, how to catch it without losing the trail, and how to put things away even when the stairs collapse.",
]
after = "Well rung. Throw an `Error` and keep its cause, narrow what a `catch` gives you, and release what you opened."

[techniques.throw-error-objects-with-cause]
name = "Throw an `Error` and keep its cause"
desc = "A thrown string has no stack and no name. Throw an `Error` or a subclass, and when you wrap a failure pass the original as `cause`, so the trail is not cut."

[techniques.narrow-unknown-in-catch]
name = "Narrow what `catch` gives you"
desc = "In strict TypeScript the caught value is `unknown`, because anything can be thrown. Check it with `instanceof Error` before you read `message`, and handle other values on purpose."

[techniques.release-with-using-or-finally]
name = "Release in `finally` or with `using`"
desc = "Cleanup that sits after the risky line is skipped when it throws. Put it in `finally`, or declare the resource with `using` so `Symbol.dispose` runs when the scope ends."
+++

# Throw and the stack

- `throw` ends the function and hands a value to the nearest `catch`.
- With no `catch`, Node prints the error and exits with code 1.
- The stack lists the calls still open, newest first.

## idea.md

```md
# Throw and the stack
- `throw` stops the function at once and hands a value to the nearest `catch` above it. If no `catch` exists, Node prints the error and ends the process with exit code 1.
- The output starts with the file and line that threw, then the message, then the stack: one `at` line for each call still open, newest first.
- The stack is recorded when the `Error` is created, not where it is caught.
- Anything can be thrown, but a string or a number has no stack and no `name`. Throw an `Error` so the trail comes along.
- What the program printed before the failure stays printed.
- See the Node.js docs, "Errors".
```

```notes
2 = "The top of the output names the line that threw."
3 = "The stack is read from the top frame down."
4 = "Created where it is thrown, so build it there."
5 = "A string carries no trail."
```

## boom.ts

```typescript
function parseLevel(text: string): number {
  const level = Number(text);
  if (Number.isNaN(level)) {
    throw new Error(`not a level: ${text}`);
  }
  return level;
}
function enter(text: string): void {
  console.log("entering", parseLevel(text));
}
enter("3");
enter("three");
console.log("done");
```

```output
entering 3
boom.ts:4
    throw new Error(`not a level: ${text}`);
          ^

Error: not a level: three
    at parseLevel (boom.ts:4:11)
    at enter (boom.ts:9:27)
    at boom.ts:12:1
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
1 = "Types only: Node erases them and runs plain JavaScript."
4 = "The line the header of the output points to."
12 = "The second call throws, so line 13 never runs."
```

## text.ts

```typescript
function attempt(thrower: () => void): void {
  try {
    thrower();
  } catch (e) {
    const stack = (e as { stack?: string }).stack;
    console.log(typeof e, stack?.split("\n")[0]);
  }
}
attempt(() => {
  throw "disk full";
});
attempt(() => {
  throw new Error("disk full");
});
```

```output
string undefined
object Error: disk full
```

```notes
5 = "Types only: a promise to the checker, nothing is checked at run time."
6 = "The first line of a stack is the name and the message."
10 = "A string: no stack at all."
13 = "An `Error`: the stack starts with its name."
```

# Subclasses and cause

- `name` and `message` describe the failure; subclasses give it a type.
- `instanceof` tells subclasses apart.
- `cause` carries the failure underneath.

## idea.md

```md
# Subclasses and cause
- `new Error(message)` has a `message`, a `name` and a `stack`. A subclass with `extends Error` lets callers ask `instanceof` which kind of failure it is.
- Set `this.name` in the constructor, because the inherited one says just `Error`. The first line of the stack and `String(err)` use it.
- Add fields for what a handler needs, such as a slot number.
- Wrapping a failure: `new Error(message, { cause })` stores the original in `cause`.
- Throw a new error without a `cause` and the original is gone: its message, its type and its stack.
- Keep the wrapper's message for the reader of the log, and the cause for whoever debugs.
- See MDN, "Error" and "Error: cause".
```

```notes
2 = "The default name is `Error`."
3 = "Fields go on the object."
4 = "The original travels with the new error."
5 = "Without `cause`, the trail ends here."
```

## classes.ts

```typescript
class SaveError extends Error {
  readonly slot: number;
  constructor(message: string, slot: number, options?: ErrorOptions) {
    super(message, options);
    this.name = "SaveError";
    this.slot = slot;
  }
}
const err = new SaveError("slot is full", 2);
console.log(err.name, err.message, err.slot);
console.log(err instanceof SaveError, err instanceof Error);
console.log(String(err));
console.log(err.stack?.split("\n")[0]);
```

```output
SaveError slot is full 2
true true
SaveError: slot is full
SaveError: slot is full
```

```notes
2 = "A field: types only here, the value is set on line 6."
5 = "Without this line the name would be `Error`."
11 = "A `SaveError` is also an `Error`."
12 = "`String` joins the name and the message."
```

## cause.ts

```typescript
function readSlot(raw: string): unknown {
  try {
    return JSON.parse(raw);
  } catch (cause) {
    throw new Error("slot 2 is unreadable", { cause });
  }
}
try {
  readSlot("{bad");
} catch (e) {
  if (e instanceof Error) {
    console.log(e.message);
    console.log(e.cause instanceof SyntaxError);
    console.log((e.cause as Error).name);
  }
}
```

```output
slot 2 is unreadable
true
SyntaxError
```

```notes
5 = "The original error rides along as `cause`."
12 = "The wrapper is the error you caught."
13 = "The first failure is still there, with its type."
```

## incident_cause.log

{{quiz:c2-incident-1}}

# try, catch, finally

- `finally` runs whether or not the code threw.
- In strict TypeScript the caught value is `unknown`.
- `instanceof Error` narrows it.

## idea.md

```md
# try, catch, finally
- `catch` runs when the `try` block throws. `finally` runs after both, even when `try` or `catch` ends with `return`.
- Put cleanup in `finally`: closing, unlocking, stopping a timer.
- Anything can be thrown, so in strict TypeScript the caught value is `unknown`. Reading `e.message` is an error until you narrow it.
- `e instanceof Error` narrows to an error. Handle strings and other values in their own branches, or rethrow them.
- A `catch` that logs and goes on treats the failure as handled. Only do that when it is true.
- If you cannot fix it here, let it pass up: rethrow, or do not catch.
- See MDN, "try...catch".
```

```notes
2 = "Both paths pass through `finally`."
4 = "`unknown` forces the check."
5 = "One test, then `message` is safe to read."
6 = "Logging is not handling."
```

## finally.ts

```typescript
function run(fail: boolean): string {
  try {
    console.log("try");
    if (fail) throw new Error("x");
    return "ok";
  } catch {
    console.log("catch");
    return "failed";
  } finally {
    console.log("finally");
  }
}
console.log(run(false));
console.log(run(true));
```

```output
try
finally
ok
try
catch
finally
failed
```

```notes
5 = "The return value waits until `finally` has run."
7 = "`catch` without a name, when the value is not needed."
10 = "Runs on both paths, after the `return` is decided."
```

## unknown.ts

```typescript
try {
  JSON.parse("{");
} catch (e) {
  console.log(e.message);
}
```

```output
unknown.ts(4,15): error TS18046: 'e' is of type 'unknown'.
```

```notes
4 = "The caught value is `unknown`: reading `message` is refused."
```

## narrow.ts

```typescript
function describe(e: unknown): string {
  if (e instanceof Error) return `${e.name}: ${e.message}`;
  if (typeof e === "string") return `text: ${e}`;
  return `other: ${String(e)}`;
}
for (const thrown of [new RangeError("too far"), "oops", 42, null]) {
  try {
    throw thrown;
  } catch (e) {
    console.log(describe(e));
  }
}
```

```output
RangeError: too far
text: oops
other: 42
other: null
```

```notes
2 = "After this test, `e` is an `Error`."
4 = "Everything else gets its own branch."
8 = "Four different values, one handler."
```

## trap_continues.ts

{{quiz:c3-trap-1}}

# using and AggregateError

- `using` runs `Symbol.dispose` when the scope ends, even on a throw.
- Resources are released in reverse order.
- `AggregateError` holds several errors in `errors`.

## idea.md

```md
# using and AggregateError
- `using name = resource` registers the object's `[Symbol.dispose]()` method. It runs when the block ends, normally or by a throw.
- With several `using` in one block, they are released in reverse order, last opened first.
- It does the job of a `finally`, with the opening and the closing side by side.
- `await using` and `Symbol.asyncDispose` are the same idea for cleanup that must wait; the next master shows them.
- `AggregateError` holds a list in `errors` plus a `message`. Use it when several failures happen and you want to report all of them as one.
- `Promise.any` rejects with an `AggregateError` when every promise fails.
- See MDN, "using" and "AggregateError".
```

```notes
2 = "Runs even when the block throws."
3 = "Reverse order, like a stack."
7 = "Many failures, one error."
```

## dispose.ts

```typescript
class Lamp {
  readonly name: string;
  constructor(name: string) {
    this.name = name;
    console.log("light", name);
  }
  [Symbol.dispose](): void {
    console.log("snuff", this.name);
  }
}
function tour(): void {
  using hall = new Lamp("hall");
  using cellar = new Lamp("cellar");
  console.log("walking");
  throw new Error("trapdoor");
}
try {
  tour();
} catch (e) {
  console.log(e instanceof Error ? e.message : e);
}
```

```output
light hall
light cellar
walking
snuff cellar
snuff hall
trapdoor
```

```notes
2 = "Types only; the field is set in the constructor."
7 = "The method that `using` calls at the end of the scope."
13 = "Opened first, closed last."
16 = "The throw comes after the walking, before the lamps are snuffed."
20 = "The lamps were out before the `catch` ran."
```

## aggregate.ts

```typescript
const problems: Error[] = [];
for (const text of ["4", "x", "9", "y"]) {
  try {
    if (Number.isNaN(Number(text))) throw new TypeError(`not a number: ${text}`);
  } catch (e) {
    problems.push(e as Error);
  }
}
const all = new AggregateError(problems, `${problems.length} bad values`);
console.log(all.name, all.message);
for (const p of all.errors) console.log("-", p.message);
try {
  await Promise.any([Promise.reject(new Error("a")), Promise.reject(new Error("b"))]);
} catch (e) {
  console.log(e instanceof AggregateError, (e as AggregateError).errors.length);
}
```

```output
AggregateError 2 bad values
- not a number: x
- not a number: y
true 2
```

```notes
1 = "Collect the failures instead of stopping at the first."
9 = "One error that carries the list."
11 = "Each original error is in `errors`."
13 = "When every promise fails, `Promise.any` rejects with this type."
```

## incident_file.log

{{quiz:c4-incident-1}}

# Extra: errors as values

- Some failures are expected and are returned, not thrown.
- `Number.parseInt` gives `NaN` and `Map.get` gives `undefined`.
- Check the value before you use it.

## idea.md

```md
# Extra: errors as values
- Not every failure is an emergency. A missing key or a bad number is a normal result that the caller expects.
- `Number.parseInt("x")` returns `NaN` and does not throw. `Map.get` returns `undefined` for a missing key. `indexOf` returns `-1`.
- These values do not stop the program. `NaN` flows through arithmetic and comes out the other side as `NaN`.
- Check at once with `Number.isNaN`, `=== undefined` or `-1`, and decide there.
- Throw for what the caller cannot reasonably expect or fix here; return a value for what it can.
- In Lambdaria's Rust, `ExitCode` in `crates/content/src/main.rs` turns a failure into a process exit code. Tool scripts such as `tools/atlas/export.mjs` do it by hand: a small `fail` helper writes to `console.error` and calls `process.exit(1)`.
- See MDN, "parseInt()" and "Map".
```

```notes
2 = "Three common ways to say \"not found\"."
3 = "`NaN` spreads quietly."
4 = "Decide at the point of the call."
6 = "Same goal in Rust, and in a Node script."
```

## values.ts

```typescript
const qty = Number.parseInt("12 apples", 10);
const bad = Number.parseInt("apples", 10);
console.log(qty, bad, bad * 2 + 1, Number.isNaN(bad));
const stock = new Map<string, number>([["rope", 3]]);
console.log(stock.get("rope"), stock.get("lamp"));
console.log(["a", "b"].indexOf("z"));
```

```output
12 NaN NaN true
3 undefined
-1
```

```notes
2 = "No throw: `NaN` comes back."
3 = "The `NaN` survives the arithmetic."
5 = "A missing key gives `undefined`."
6 = "Not found is `-1`."
```

## missing.ts

```typescript
const prices = new Map<string, number>([["rope", 4]]);
function priceOf(item: string): number {
  const price = prices.get(item);
  if (price === undefined) {
    throw new RangeError(`no price for ${item}`);
  }
  return price;
}
console.log(priceOf("rope"));
try {
  priceOf("lamp");
} catch (e) {
  console.log(e instanceof RangeError, (e as Error).message);
}
```

```output
4
true no price for lamp
```

```notes
3 = "Checked at once, in the same place."
5 = "Here the caller has no price to go on, so the function throws."
```

## incident_nan.log

{{quiz:c5-incident-1}}
