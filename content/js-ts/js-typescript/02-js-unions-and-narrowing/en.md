+++
title = "Unions and narrowing"
npc = "Master Tobias Quintela"
hello = [
  "Come in. A value that may be one of three things is a door with three rooms behind it, and the checker wants to know which one you opened.",
  "Today you will list the possibilities, narrow them one by one, and make the compiler count them for you.",
]
after = "Good. Ask the value what it is, and let the compiler remind you when a new case shows up."

[techniques.narrow-before-you-use]
name = "Narrow a union before you use it"
desc = "A value of type `A | B` only allows what both have. Test it with `typeof`, `in`, `instanceof` or `===`, and inside the branch it has one type. Test for `undefined` with `!== undefined`, not with truthiness, which also drops `0` and `\"\"`."

[techniques.tag-unions-and-close-the-switch]
name = "Tag unions and close the switch"
desc = "Give each member of a union a literal `type` field, and `switch` on it. End the `switch` with a call that takes a `never` parameter: when someone adds a member and forgets its case, the program stops compiling."

[techniques.guard-instead-of-cast]
name = "Guard external data instead of casting it"
desc = "`as` only tells the checker to look away. Keep outside data as `unknown`, and prove its shape with a guard (`value is T`) or an assertion function (`asserts value is T`) that really tests the fields."
+++

# Union and literal types

- A union says a value is one of several types, and a literal type is a single value.
- With `strict`, `undefined` is its own member: a missing value must be written in the type.

## ideia.md

```md
# Union and literal types
- `A | B` is a union: the value is an `A` or a `B`. Until you check which, you may use only what both have.
- A literal type has exactly one value: `"red"` or `3`. A union of literals is a closed list, such as `"red" | "green" | "off"`, and the checker refuses any other text.
- With `strict` on (`strictNullChecks`), `undefined` and `null` belong to no other type. A value that may be missing says so: `number | undefined`.
- `Map.get`, an optional property (`label?: string`) and `Array.prototype.find` all give a type with `undefined` in it. Reading `.length` of it is a compile error until you check.
- A union exists only in the types. At run time there is just the value, so nothing checks it unless your code does.
- See the TypeScript Handbook, "Everyday Types".
```

```notes
3 = "One value per literal type."
5 = "That is why `Map.get` has an `undefined` in its type."
6 = "Types are erased: the program that runs has no unions."
```

## status.ts

```typescript
type Lamp = "red" | "green" | "off";

function flip(lamp: Lamp): Lamp {
  if (lamp === "red") return "green";
  if (lamp === "green") return "off";
  return "red";
}

const levels: (number | undefined)[] = [3, undefined, 7];
console.log(flip("red"), flip("green"), flip("off"));
console.log(levels.length, levels[1]);
```

```output
green off red
3 undefined
```

```notes
1 = "Types only: this line is erased before Node runs the file."
3 = "The two `: Lamp` annotations are erased too. The function and its `if` lines are plain JavaScript."
9 = "The annotation is erased. The array literal is what runs."
```

## missing.ts

```typescript
const prices = new Map<string, number>([["tea", 4]]);
const price = prices.get("tea");
console.log(price.toFixed(2));
const mode: "fast" | "safe" = "slow";
```

```output
missing.ts(3,13): error TS18048: 'price' is possibly 'undefined'.
missing.ts(4,7): error TS2322: Type '"slow"' is not assignable to type '"fast" | "safe"'.
```

```notes
2 = "`get` may find nothing, so `price` is `number | undefined`."
3 = "The checker refuses to read a method of a possible `undefined`."
4 = "A literal union is a closed list, and `\"slow\"` is not on it."
```

## incidente-balcao.log

{{quiz:c1-incident-1}}

# Narrowing

- Tests like `typeof` and `in` split a union inside each branch.
- Truthiness narrows too, but it cannot tell a missing value from `0`.

## ideia.md

```md
# Narrowing
- The checker follows your `if`. Inside a branch it knows more, and that is called narrowing.
- `typeof x === "string"` narrows to a string, and `x === null` or `x === undefined` removes that member. The test `x === y` narrows both sides to the types they share.
- `"gold" in obj` keeps the union members that have a `gold` property. `x instanceof Date` keeps the class instances.
- A `catch` variable is `unknown` under `strict`. Test it with `error instanceof Error` before reading `.message`.
- After a branch that returns, the rest of the function has the members that were left.
- Truthiness (`if (x)`) also narrows, but it drops `0`, `""` and `NaN` along with `undefined`. To ask "is it there", write `x !== undefined`.
- Narrowing is checker only. The tests themselves are ordinary JavaScript and run.
- See the TypeScript Handbook, "Narrowing".
```

```notes
2 = "The `if` is what the checker follows, not the comments or names."
4 = "`in` suits object types that have different properties."
5 = "In `strict`, a caught error is `unknown`."
7 = "A `0` or an empty text passes `!== undefined` and fails `if (x)`."
```

## guards.ts

```typescript
function describe(value: string | number | Date | null): string {
  if (value === null) return "nothing";
  if (typeof value === "string") return value.toUpperCase();
  if (typeof value === "number") return value.toFixed(1);
  return "year " + value.getUTCFullYear();
}
console.log(describe(null), describe("map"), describe(2));
console.log(describe(new Date(0)));
```

```output
nothing MAP 2.0
year 1970
```

```notes
1 = "Only the annotations are erased. Every test below is real JavaScript."
5 = "Three members are gone, so `value` is a `Date` here."
```

## keys.ts

```typescript
type Chest = { gold: number };
type Net = { fish: string[] };

function count(find: Chest | Net): number {
  if ("gold" in find) return find.gold;
  return find.fish.length;
}

function why(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function same(a: string | number, b: string | boolean): string {
  return a === b ? a.toUpperCase() : "different";
}
console.log(count({ gold: 5 }), count({ fish: ["a", "b"] }));
console.log(why(new Error("lost")), why("raw"), same("x", "x"));
```

```output
5 2
lost raw X
```

```notes
5 = "`in` tests a property name at run time and narrows."
10 = "`instanceof Error` makes the unknown a real `Error`."
14 = "Equal values share a type, so both are strings in the true branch."
```

## armadilha-tentativas.ts

{{quiz:c2-trap-1}}

# Discriminated unions

- A literal field shared by all members tells them apart.
- A `switch` on it can be made to fail the build when a case is missing.

## ideia.md

```md
# Discriminated unions
- Give every member a field with a different literal value, such as `type: "say"`. That field is the tag. A `switch` on it narrows each `case` to its own member.
- Each branch may use that member's other fields: `msg.text` in the `"say"` case, and no other.
- With a declared return type, a `switch` that does not cover every member fails to compile: the function could return nothing.
- `never` is the type with no values. After every case has run, the leftover is `never`. A function that takes a `never` parameter and throws accepts only that leftover, so a new member makes the call fail to compile.
- The same idea in Lambdaria's Rust: `ClientMsg` and `ServerMsg` in `crates/shared/src/protocol.rs` are enums tagged by `type`, and a `match` must cover each variant.
- See the TypeScript Handbook, "Narrowing" (discriminated unions).
```

```notes
2 = "The tag is an ordinary field with a literal type."
3 = "The checker lets only that member's fields through."
5 = "No value has type `never`, so the call refuses any leftover."
```

## events.ts

```typescript
type Msg =
  | { type: "ping"; nonce: number }
  | { type: "say"; text: string }
  | { type: "move"; x: number; y: number };

function show(msg: Msg): string {
  switch (msg.type) {
    case "ping":
      return "ping " + msg.nonce;
    case "say":
      return "say " + msg.text;
    case "move":
      return "move to " + msg.x + "," + msg.y;
  }
}
console.log(show({ type: "ping", nonce: 7 }));
console.log(show({ type: "move", x: 2, y: 5 }));
```

```output
ping 7
move to 2,5
```

```notes
1 = "A type alias: erased."
7 = "A plain `switch`. The checker narrows `msg` in each `case`."
13 = "Only `x` and `y` exist in this member."
```

## exhaustive.ts

```typescript
type Msg =
  | { type: "ping"; nonce: number }
  | { type: "say"; text: string }
  | { type: "leave" };

function assertNever(value: never): never {
  throw new Error("unhandled " + JSON.stringify(value));
}

function show(msg: Msg): string {
  switch (msg.type) {
    case "ping":
      return "ping " + msg.nonce;
    case "say":
      return "say " + msg.text;
    default:
      return assertNever(msg);
  }
}
```

```output
exhaustive.ts(17,26): error TS2345: Argument of type '{ type: "leave"; }' is not assignable to parameter of type 'never'.
```

```notes
6 = "The `never` parameter accepts nothing, so the call below compiles only when no member is left."
17 = "`leave` has no case: its type reaches the call, and the build stops."
```

## incidente-status.log

{{quiz:c3-incident-1}}

# Guards, assertions and as

- A type guard and an assertion function prove a type with a real test.
- `as` proves nothing.

## ideia.md

```md
# Guards, assertions and `as`
- `JSON.parse` returns `any`. Keep what comes from outside as `unknown`, and check it before you use it.
- A function with the return type `value is Card` is a type guard: where it returns `true`, the checker treats `value` as a `Card`.
- The checker trusts that promise and does not verify the body. A guard that tests too little lies to every caller.
- A function with the return type `asserts value is number` is an assertion function: it returns only when the value has that type, and it throws otherwise.
- `value as Card` is a cast. It checks nothing and emits no code, so the checker believes you and a wrong shape fails later, far from the cast.
- Prefer a guard at the edge of the program, and `as` only when you have proof the checker cannot see.
- See the TypeScript Handbook, "Narrowing" (type predicates, assertion functions).
```

```notes
4 = "The type is a promise. Only a real test in the body keeps it true."
5 = "The assertion function throws instead of returning `false`."
6 = "A cast is erased: no check runs at run time."
```

## guard.ts

```typescript
type Card = { id: number; title: string };

function isCard(value: unknown): value is Card {
  return (
    typeof value === "object" &&
    value !== null &&
    "id" in value &&
    typeof value.id === "number" &&
    "title" in value &&
    typeof value.title === "string"
  );
}

function assertCount(value: unknown): asserts value is number {
  if (typeof value !== "number") throw new TypeError("count must be a number");
}

const data: unknown = JSON.parse('{"id": 7, "title": "map"}');
if (isCard(data)) console.log(data.title.toUpperCase());
console.log(isCard(JSON.parse("[1]")));
const raw: unknown = JSON.parse('{"count": "3"}').count;
try {
  assertCount(raw);
  console.log(raw + 1);
} catch (error) {
  console.log(String(error));
}
```

```output
MAP
false
TypeError: count must be a number
```

```notes
3 = "`value is Card` is erased. The tests inside the body are what run."
14 = "`asserts value is number` is erased. The `if` and the `throw` run."
19 = "After the guard returns true, `data` is a `Card`."
23 = "The assertion threw, so the sum on line 24 never ran."
```

## cast.ts

```typescript
type Card = { id: number; title: string };

const card = JSON.parse('{"id": 7}') as Card;
console.log(card.title.toUpperCase());
```

```output
cast.ts:4
console.log(card.title.toUpperCase());
                       ^

TypeError: Cannot read properties of undefined (reading 'toUpperCase')
    at cast.ts:4:24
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
3 = "`as Card` is erased. The program that runs has no `Card` and no check."
4 = "The checker allowed this line, and the crash comes here, away from the cast."
```

## armadilha-resposta.ts

{{quiz:c4-trap-1}}

# Extra: never and states that cannot be written

- Model each state with only its own fields.
- Then an invalid state does not compile.

## ideia.md

```md
# Extra: `never` and states that cannot be written
- A type with optional fields for every state, such as `{ state: string; receipt?: string; tracking?: string }`, accepts nonsense: a shipped order with no tracking.
- A union with one object per state fixes this: each member holds exactly the fields that its state needs.
- Write the checker's work as types, and the cases you forget become compile errors instead of production bugs.
- `never` is also what a branch gets when every member was ruled out. If it shows up where you expected a type, a test removed too much.
- A function typed `never` never returns: it throws, or it loops forever. A `void` function does return, only with no useful value.
- See the TypeScript Handbook, "Everyday Types" (unions) and "More on Functions" (`never`).
```

```notes
2 = "Many optional fields: many invalid combinations."
3 = "Only the tag and the fields that state needs."
```

## order.ts

```typescript
type Order =
  | { state: "open" }
  | { state: "paid"; receipt: string }
  | { state: "shipped"; receipt: string; tracking: string };

function label(order: Order): string {
  if (order.state === "open") return "waiting for payment";
  if (order.state === "paid") return "paid, receipt " + order.receipt;
  return "on the way, tracking " + order.tracking;
}
console.log(label({ state: "open" }));
console.log(label({ state: "paid", receipt: "r-41" }));
console.log(label({ state: "shipped", receipt: "r-41", tracking: "t-9" }));
```

```output
waiting for payment
paid, receipt r-41
on the way, tracking t-9
```

```notes
2 = "Only the tag, in this state."
9 = "Eliminated twice, so `order` is the shipped member and `tracking` exists."
```

## invalid.ts

```typescript
type Order =
  | { state: "open" }
  | { state: "paid"; receipt: string }
  | { state: "shipped"; receipt: string; tracking: string };

const a: Order = { state: "shipped", receipt: "r-41" };
const b: Order = { state: "open", receipt: "r-41" };
```

```output
invalid.ts(6,7): error TS2322: Type '{ state: "shipped"; receipt: string; }' is not assignable to type 'Order'.
  Property 'tracking' is missing in type '{ state: "shipped"; receipt: string; }' but required in type '{ state: "shipped"; receipt: string; tracking: string; }'.
invalid.ts(7,35): error TS2353: Object literal may only specify known properties, and 'receipt' does not exist in type '{ state: "open"; }'.
```

```notes
6 = "Shipped without tracking: refused."
7 = "A receipt in the open state: refused too."
```

## incidente-pedido.log

{{quiz:c5-incident-1}}
