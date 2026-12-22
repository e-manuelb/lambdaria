+++
title = "Modeling errors"
npc = "Master Ines Harrow"
hello = [
  "Come in, mind the ledgers. In my office every failure has a name, a shape and a place to go.",
  "Today you learn which failures are answers and which are bugs, how to send them across a border without losing the cause, and how to report every problem at once.",
]
after = "Well filed. Return the failures you expect, map them once at the border with the cause attached, and collect every problem before you answer."

[techniques.result-for-expected-failures]
name = "Return a result for expected failures"
desc = "A failure the caller should plan for (bad input, not found, declined) is part of the answer: return a union with an `ok` tag and narrow it. A bug, such as a broken precondition, still throws."

[techniques.map-errors-at-the-boundary-keep-the-cause]
name = "Map errors once at the boundary, keep the cause"
desc = "At the edge of the program (an HTTP handler, a CLI), turn each error into a status and a safe message in one place. Wrap lower-level errors with `cause`, so the log can follow the whole chain."

[techniques.collect-all-validation-errors]
name = "Collect all validation errors"
desc = "Check every field and gather the problems in a list, instead of stopping at the first. The caller gets everything to fix in one round trip, and an empty list means the input is valid."
+++

# A result as a union

- A failure that is part of the answer can be a value.
- An `ok` tag splits the success from the failure.
- A test on the tag narrows the type.

## idea.md

```md
# A result as a union
- Some failures are normal: a number that does not parse, a name that is missing, a card that is declined. The caller must plan for them.
- Model the answer as a discriminated union: `{ ok: true; value: T } | { ok: false; error: E }`. The tag `ok` tells the two apart.
- The error type `E` can be a small union of its own, with a `kind` tag for each case.
- A test on `ok` narrows the type: the `value` exists only in the success branch.
- The compiler now makes the caller look at the failure before using the value.
- Skipping the check is a type error, not a surprise at run time.
- See the TypeScript Handbook, "Narrowing".
```

```notes
2 = "A failure the caller should expect."
3 = "One tag splits the two cases."
4 = "A `kind` tag inside the error."
5 = "`value` exists only after the check."
```

## result.ts

```typescript
type Result<T, E> = { ok: true; value: T } | { ok: false; error: E };
type QtyError = { kind: "empty" } | { kind: "not_number"; text: string };
function parseQty(text: string): Result<number, QtyError> {
  if (text.trim() === "") return { ok: false, error: { kind: "empty" } };
  const n = Number(text);
  if (Number.isNaN(n)) return { ok: false, error: { kind: "not_number", text } };
  return { ok: true, value: n };
}
for (const t of ["12", "", "x1"]) {
  const r = parseQty(t);
  if (r.ok) console.log("qty", r.value);
  else console.log("error", r.error.kind);
}
```

```output
qty 12
error empty
error not_number
```

```notes
1 = "A generic result: two shapes, one tag."
2 = "The error side is a union too."
4 = "A failure is returned, not thrown."
11 = "After the test, `r.value` is allowed."
12 = "In the other branch, `r.error` is."
```

## forgot.ts

```typescript
type Result<T, E> = { ok: true; value: T } | { ok: false; error: E };
function half(n: number): Result<number, string> {
  if (n % 2 !== 0) return { ok: false, error: "odd" };
  return { ok: true, value: n / 2 };
}
const r = half(8);
console.log(r.value);
```

```output
forgot.ts(7,15): error TS2339: Property 'value' does not exist on type 'Result<number, string>'.
  Property 'value' does not exist on type '{ ok: false; error: string; }'.
```

```notes
7 = "No check on `ok`: the compiler refuses `value`."
```

# What returns, what throws

- An expected failure returns a result.
- A broken precondition is a bug, and it throws.
- Catch only the error you mean to turn into a result.

## idea.md

```md
# What returns, what throws
- Return a result when the caller can do something about the failure: ask again, show a message, try another path.
- Throw when the code is wrong: an index out of range, a precondition that the caller broke, a state that cannot happen. A bug should be loud and carry a stack trace.
- Do not turn a bug into a result. A `{ ok: false }` for a programming mistake hides it.
- When a library throws for a normal case, like `JSON.parse` on user text, catch it at the call and return a result.
- Catch the one kind you expect, with `instanceof`, and rethrow the rest.
- A blanket `catch` that returns a failure swallows bugs.
- See MDN, "SyntaxError".
```

```notes
2 = "The caller can act: return."
3 = "The code is wrong: throw."
4 = "A bug must not look like a normal failure."
6 = "Only the expected kind is caught."
```

## domain.ts

```typescript
type Result<T, E> = { ok: true; value: T } | { ok: false; error: E };
function withdraw(balance: number, amount: number): Result<number, "insufficient"> {
  if (!Number.isInteger(amount) || amount <= 0) {
    throw new RangeError(`bad amount: ${amount}`);
  }
  if (amount > balance) return { ok: false, error: "insufficient" };
  return { ok: true, value: balance - amount };
}
console.log(withdraw(50, 20));
console.log(withdraw(50, 80));
try {
  withdraw(50, -5);
} catch (e) {
  console.log(e instanceof RangeError ? e.name : "other");
}
```

```output
{ ok: true, value: 30 }
{ ok: false, error: 'insufficient' }
RangeError
```

```notes
4 = "A broken precondition: the caller has a bug."
6 = "Not enough money is a normal answer."
12 = "A negative amount throws, as a bug should."
```

## json.ts

```typescript
type Result<T, E> = { ok: true; value: T } | { ok: false; error: E };
function parseJson(text: string): Result<unknown, string> {
  try {
    return { ok: true, value: JSON.parse(text) };
  } catch (e) {
    if (e instanceof SyntaxError) return { ok: false, error: "bad json" };
    throw e;
  }
}
console.log(parseJson('{"a":1}'));
console.log(parseJson("{"));
```

```output
{ ok: true, value: { a: 1 } }
{ ok: false, error: 'bad json' }
```

```notes
4 = "The library throws; here it becomes a value."
6 = "Only a `SyntaxError` is expected."
7 = "Anything else is a bug: rethrow it."
```

## trap_catchall.ts

{{quiz:c2-trap-1}}

# The boundary

- At the edge, each error becomes a status and a message.
- Do that mapping in one place.
- Wrap lower errors with `cause` so the chain survives.

## idea.md

```md
# The boundary
- The boundary is where your code meets the outside: an HTTP handler, a command line, a message consumer. The outside knows nothing of your classes.
- Map every error there, in one function: a not-found error becomes 404, a validation error becomes 400, anything else becomes 500 with a generic message.
- The generic message keeps internal details away from the caller.
- Inside the code, do not map early. Let a lower error rise, or wrap it: `new Error("could not load hero", { cause: e })`.
- With `cause`, the log can walk the chain from the top to the root. A wrap without `cause` cuts it.
- Log the whole chain once, at the boundary. Do not log and rethrow at every level.
- See MDN, "Error: cause".
```

```notes
3 = "One function for the whole map."
4 = "The caller gets a safe message."
5 = "Wrap with `cause`, do not translate yet."
6 = "No `cause`, no root in the log."
```

## boundary.ts

```typescript
class NotFoundError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "NotFoundError";
  }
}
class InvalidError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "InvalidError";
  }
}
function toHttp(e: unknown): { status: number; body: string } {
  if (e instanceof NotFoundError) return { status: 404, body: e.message };
  if (e instanceof InvalidError) return { status: 400, body: e.message };
  return { status: 500, body: "internal error" };
}
const failures = [new NotFoundError("hero 9"), new InvalidError("name is empty"), new TypeError("x is undefined")];
for (const f of failures) console.log(toHttp(f));
```

```output
{ status: 404, body: 'hero 9' }
{ status: 400, body: 'name is empty' }
{ status: 500, body: 'internal error' }
```

```notes
13 = "The one place that knows about status codes."
14 = "Expected errors keep their message."
16 = "A bug gets a generic body: no internals leak."
```

## chain.ts

```typescript
function chain(e: unknown): string[] {
  const lines: string[] = [];
  let cur: unknown = e;
  while (cur instanceof Error) {
    lines.push(`${cur.name}: ${cur.message}`);
    cur = cur.cause;
  }
  return lines;
}
function readRow(): never {
  throw new RangeError("row 7 out of range");
}
function loadHero(): never {
  try {
    readRow();
  } catch (e) {
    throw new Error("could not load hero", { cause: e });
  }
}
try {
  loadHero();
} catch (e) {
  console.log(chain(e));
}
```

```output
[ 'Error: could not load hero', 'RangeError: row 7 out of range' ]
```

```notes
5 = "One line for each link of the chain."
6 = "`cause` points one level down."
17 = "The wrap keeps the original error."
23 = "The log sees both levels."
```

## incident_cause.log

{{quiz:c3-incident-1}}

# Many problems at once

- Check every field and gather the problems in a list.
- An empty list means the input is valid.
- The caller fixes everything in one round trip.

## idea.md

```md
# Many problems at once
- A form with five fields and three mistakes should not need three submits. Stopping at the first problem makes the user pay for each round trip.
- Validate every field, push each problem into a list, and decide at the end.
- A problem has the field name and a message, so the caller can show it next to the right input.
- Return `Result<Clean, Problem[]>`: an empty list becomes a success, a filled one a failure.
- The checks must not depend on each other: a missing name does not hide a bad age.
- Lambdaria's content loader does the same in Rust, see `load_tree` in `crates/content/src/lesson.rs` and its `ContentError`: it gathers a list of errors before it gives up.
```

```notes
2 = "Do not stop at the first problem."
3 = "One list, filled by every check."
4 = "A field and a message for each problem."
5 = "The list decides the result."
```

## collect.ts

```typescript
type Problem = { field: string; message: string };
function validate(input: { name: string; age: number; email: string }): Problem[] {
  const problems: Problem[] = [];
  if (input.name.trim() === "") problems.push({ field: "name", message: "required" });
  if (!Number.isInteger(input.age) || input.age < 0) problems.push({ field: "age", message: "must be a whole number from 0" });
  if (!input.email.includes("@")) problems.push({ field: "email", message: "must contain @" });
  return problems;
}
console.log(validate({ name: "Ana", age: 30, email: "ana@x.io" }));
console.log(validate({ name: "", age: -1, email: "nope" }));
```

```output
[]
[
  { field: 'name', message: 'required' },
  { field: 'age', message: 'must be a whole number from 0' },
  { field: 'email', message: 'must contain @' }
]
```

```notes
3 = "The list starts empty."
4 = "No `return` here: the next check still runs."
7 = "An empty list means valid."
```

## typed.ts

```typescript
type Result<T, E> = { ok: true; value: T } | { ok: false; error: E };
type Problem = { field: string; message: string };
type Signup = { name: string; age: number };
function check(name: string, age: number): Result<Signup, Problem[]> {
  const problems: Problem[] = [];
  if (name === "") problems.push({ field: "name", message: "required" });
  if (age < 18) problems.push({ field: "age", message: "must be 18 or more" });
  if (problems.length > 0) return { ok: false, error: problems };
  return { ok: true, value: { name, age } };
}
const r = check("", 12);
if (!r.ok) for (const p of r.error) console.log(`${p.field}: ${p.message}`);
```

```output
name: required
age: must be 18 or more
```

```notes
4 = "The error side is a list."
8 = "A filled list becomes the failure."
12 = "The caller shows each problem."
```

## incident_form.log

{{quiz:c4-incident-1}}

# Extra: messages and codes

- An error message is read by people and logs.
- Never put a password or a token in it.
- A stable `code` lets callers match without parsing text.

## idea.md

```md
# Extra: messages and codes
- A message ends up in logs, tickets, chats and sometimes on the screen. Treat it as public.
- Do not put secrets in it: a password, a token, a full card number, a key. Name the thing (`user`, `card ending 4242`), never the secret.
- If a call needs details, keep them out of the message: log the safe ones, and drop the rest.
- A message is for people, and its words change. Do not match on it.
- Give errors a stable `code`: a short string like `"HERO_NOT_FOUND"`. Callers use `switch` on the code, and the message can be reworded.
- Treat a code as part of your API: do not rename it lightly.
- Lambdaria's tools keep exit codes stable in the same way: see `ExitCode` in `crates/content/src/main.rs`.
```

```notes
2 = "Think of it as public text."
3 = "Name the thing, never the secret."
5 = "Words change; callers must not depend on them."
6 = "The code is the stable part."
```

## codes.ts

```typescript
class AppError extends Error {
  readonly code: string;
  constructor(code: string, message: string, options?: ErrorOptions) {
    super(message, options);
    this.name = "AppError";
    this.code = code;
  }
}
function describe(e: unknown): string {
  if (!(e instanceof AppError)) return "unexpected";
  switch (e.code) {
    case "HERO_NOT_FOUND":
      return "show: no such hero";
    case "SLOT_FULL":
      return "show: pick another slot";
    default:
      return "show: try again later";
  }
}
console.log(describe(new AppError("HERO_NOT_FOUND", "no hero with id 9")));
console.log(describe(new AppError("SLOT_FULL", "all slots are taken")));
console.log(describe(new AppError("NEW_CODE", "something new")));
console.log(describe(new Error("boom")));
```

```output
show: no such hero
show: pick another slot
show: try again later
unexpected
```

```notes
2 = "A field that never changes meaning."
11 = "The caller matches the code, not the words."
17 = "A new code still has a safe default."
```

## safe.ts

```typescript
function login(user: string, password: string): void {
  if (password.length < 8) {
    throw new Error(`login failed for user ${user}: password too short`);
  }
}
try {
  login("ana", "abc");
} catch (e) {
  console.log((e as Error).message);
}
```

```output
login failed for user ana: password too short
```

```notes
3 = "The message names the user and the rule, not the secret."
```

## trap_secret.ts

{{quiz:c5-trap-1}}

## incident_text.log

{{quiz:c5-incident-1}}
