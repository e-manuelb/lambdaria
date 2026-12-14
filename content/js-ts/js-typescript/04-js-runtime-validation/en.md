+++
title = "What the types cannot see"
npc = "Master Ilário Penedo"
hello = [
  "Sit down. Types are a promise you make to yourself, and data from outside never signed it.",
  "We will take what arrives as text, check it at the door, and only then give it a type.",
]
after = "Good. Whatever comes from outside is unknown until a check says otherwise."

[techniques.treat-parsed-json-as-unknown]
name = "Treat parsed JSON as `unknown`"
desc = "`JSON.parse` returns `any`, which turns the checker off for everything it touches. Put the result in an `unknown` variable, so the compiler forces a check before any property is read."

[techniques.validate-once-at-the-boundary]
name = "Validate once, at the boundary"
desc = "Check data where it enters the program (a request body, an environment variable, a file) with a schema, and pass the typed result inward. Inside, the types can be trusted, and no check is repeated."

[techniques.brand-ids-that-must-not-mix]
name = "Brand ids that must not mix"
desc = "Two ids that are both strings are interchangeable to the checker. Give each a brand, and make one function that checks and creates it, so an order id can no longer go where a user id is expected."
+++

# Parsed data is unknown

- `JSON.parse` returns `any`, and `any` switches the checker off.
- A typed function fed that value still gets whatever the text held.
- `unknown` forces a check before use.

## ideia.md

```md
# Parsed data is unknown
- `JSON.parse` returns `any`. A value of type `any` is accepted everywhere, so a wrong shape travels through typed code until it breaks.
- Types are erased before the run. `qty * price` multiplies whatever is there: a missing field gives `NaN`.
- `unknown` accepts every value but allows nothing until it is narrowed with `typeof`, `in` or a type guard.
- Put the parsed value in an `unknown` variable, and the compiler asks for the check.
- A guard `value is Order` must check every field of the type. One that checks less is a lie the compiler believes.
- Compare, in Lambdaria's Rust, `crates/shared/src/protocol.rs`: serde decodes `ClientMsg` and refuses what does not fit.
- See the TS Handbook, "Everyday Types", and Node.js docs, "Modules: TypeScript".
```

```notes
3 = "Erased before the run: only the text's data is left."
4 = "`unknown` takes any value in, and lets nothing out."
6 = "The guard must check every field it promises."
```

## trust.ts

```typescript
type Order = { id: string; qty: number; price: number };

function total(order: Order): number {
  return order.qty * order.price;
}

const body = JSON.parse('{"id":"a1","qty":2}');
console.log(total(body));
console.log(body.price);
```

```output
NaN
undefined
```

```notes
1 = "Types only: erased when Node strips the file."
3 = "`: Order` and `: number` are erased. Line 4 is the JavaScript that runs."
8 = "`NaN`: a number times `undefined`."
```

## unknown.ts

```typescript
type Order = { id: string; qty: number; price: number };

const data: unknown = JSON.parse('{"id":"a1","qty":2,"price":5}');
console.log(data.qty);

function isOrder(value: unknown): value is Order {
  if (typeof value !== "object" || value === null) return false;
  return (
    "id" in value && typeof value.id === "string" &&
    "qty" in value && typeof value.qty === "number" &&
    "price" in value && typeof value.price === "number"
  );
}

if (isOrder(data)) {
  console.log(data.qty * data.price);
}
```

```output
unknown.ts(4,13): error TS18046: 'data' is of type 'unknown'.
```

```notes
3 = "`: unknown` is erased."
4 = "Reading a property of `unknown` is refused."
6 = "`value is Order` is a promise the body must keep."
9 = "Each test narrows `value` one field further."
```

## trap-json.ts

{{quiz:c1-trap-1}}

## incident-nan.log

{{quiz:c1-incident-1}}

# A schema at the door

- A Zod schema describes the shape, and checks it at run time.
- `safeParse` returns a result, `parse` throws.
- `z.infer` gives the type from the schema.

## ideia.md

```md
# A schema at the door
- A Zod schema (`z.object`, `z.string`, `z.number`) is a run-time value that checks data. Pinned version: Zod 4.6.7.
- `safeParse(x)` returns `{ success: true, data }` or `{ success: false, error }`. `parse(x)` returns the data or throws a `ZodError`.
- `error.issues` lists every problem: `path` says where, `message` says what.
- `z.infer<typeof schema>` is the type the schema accepts, so type and check come from one definition.
- An object schema drops unknown keys, and `.default(...)` fills a missing one.
- Only the `data` of a successful result is typed. The input stays unchecked.
- See Zod docs, "Basic usage".
```

```notes
3 = "One result shape to branch on, or a throw."
4 = "`path` is a list of keys."
5 = "Change the schema and the type follows."
6 = "A misspelled key is lost quietly."
```

## schema.ts

```typescript
import { z } from "zod";

const OrderSchema = z.object({
  id: z.string(),
  qty: z.number().int().positive(),
  price: z.number(),
});
type Order = z.infer<typeof OrderSchema>;

function total(order: Order): number {
  return order.qty * order.price;
}

const good = OrderSchema.safeParse(JSON.parse('{"id":"a1","qty":2,"price":5}'));
if (good.success) {
  console.log(total(good.data));
}
const bad = OrderSchema.safeParse(JSON.parse('{"id":"a1","qty":"2"}'));
if (!bad.success) {
  for (const issue of bad.error.issues) {
    console.log(issue.path.join("."), "->", issue.message);
  }
}
```

```output
10
qty -> Invalid input: expected number, received string
price -> Invalid input: expected number, received undefined
```

```notes
3 = "The schema is JavaScript: it runs the check."
8 = "Types only: `Order` is erased."
15 = "`success` tells TypeScript which result this is."
18 = "`qty` is text and `price` is missing: both are reported."
```

## defaults.ts

```typescript
import { z } from "zod";

const Settings = z.object({
  port: z.number().int(),
  mode: z.enum(["dev", "prod"]).default("dev"),
});

const parsed = Settings.parse({ port: 8080, extra: true });
console.log(parsed);

try {
  Settings.parse({ port: "8080" });
} catch (error) {
  if (error instanceof z.ZodError) {
    console.log(error.issues.length, error.issues[0]?.code);
  }
}
```

```output
{ port: 8080, mode: 'dev' }
1 invalid_type
```

```notes
5 = "A missing `mode` becomes `\"dev\"`."
8 = "`extra` is not in the schema, so it is dropped."
```

## trap-ignored.ts

{{quiz:c2-trap-1}}

## incident-stripped.log

{{quiz:c2-incident-1}}

# satisfies and annotations

- An annotation fixes a variable's type to what you wrote.
- `satisfies` checks the value against a type, and keeps the narrower type it has.
- Both are erased: only the check differs.

## ideia.md

```md
# `satisfies` and annotations
- `const x: T = value` checks `value` against `T`, and then `x` has the type `T`. Anything narrower the value had is forgotten.
- `value satisfies T` checks the same way, but `x` keeps the type the value has. This arrived in TypeScript 4.9.
- For a configuration object, `satisfies` gives both: a typo in a key is an error, and each property keeps its own type (a string stays a string, a list stays a list).
- `satisfies` never changes the value, and it leaves no trace at run time.
- It does not validate data from outside: a literal in your own file is the case it fits.
- See the TypeScript 4.9 release notes, "The satisfies Operator".
```

```notes
2 = "The annotation says what the name can hold, not what it does hold."
3 = "The checking is the same, the resulting type is not."
5 = "Neither one exists after the types are stripped."
```

```panel
kind = "table"
title = "Same value, two types"
header = ["Written as", "Checked against the type", "Type of `colors.ok`"]
rows = [
  ["`const colors: Palette = {...}`", "yes", "`string | number[]`"],
  ["`const colors = {...} satisfies Palette`", "yes", "`string`"],
]
```

## config.ts

```typescript
type Palette = Record<"ok" | "warn" | "fail", string | number[]>;

const colors = {
  ok: "green",
  warn: [255, 200, 0],
  fail: "red",
} satisfies Palette;

console.log(colors.ok.toUpperCase());
console.log(colors.warn.join(","));
```

```output
GREEN
255,200,0
```

```notes
1 = "Types only: the line is erased. `Record` makes one key for each name in the union."
7 = "Types only: `satisfies Palette` disappears, and the object stays as written."
9 = "`colors.ok` is a `string`, so `toUpperCase` is allowed."
10 = "`colors.warn` is a `number[]`, so `join` is allowed."
```

## annotation.ts

```typescript
type Palette = Record<"ok" | "warn" | "fail", string | number[]>;

const annotated: Palette = { ok: "green", warn: [255, 200, 0], fail: "red" };
console.log(annotated.ok.toUpperCase());

const typo = { ok: "green", warn: [255, 200, 0], faill: "red" } satisfies Palette;
```

```output
annotation.ts(4,26): error TS2339: Property 'toUpperCase' does not exist on type 'string | number[]'.
  Property 'toUpperCase' does not exist on type 'number[]'.
annotation.ts(6,50): error TS2561: Object literal may only specify known properties, but 'faill' does not exist in type 'Palette'. Did you mean to write 'fail'?
```

```notes
3 = "The annotation keeps only `string | number[]` for each key."
4 = "So a string method is refused here, though the value is a string."
6 = "`satisfies` still checks the keys: `faill` is not in `Palette`, and `fail` is missing."
```

# Ids that do not mix

- Two ids that are both strings fit each other's slot.
- A brand is a type-only tag that tells them apart.
- One function checks the text and creates the branded value.

## ideia.md

```md
# Ids that do not mix
- `type UserId = string` is only another name for `string`, so any string fits, an order id included.
- A brand adds a tag: `string & { readonly brand: "UserId" }`. No real string has that property, so only a value made as a `UserId` fits.
- The brand exists only in the types. At run time the id is a plain string.
- One function creates the brand: it checks the text, then uses `as` once. That `as` is where you tell the compiler to trust you, so the check goes right above it.
- Zod can brand a schema: `z.string().brand<"UserId">()`.
- Compare, in Rust: a one-field tuple struct such as `struct UserId(String)` is the same idea.
- See the TS Handbook, "Everyday Types" (type assertions).
```

```notes
2 = "An alias is another name, not a new type."
3 = "The tag is for the checker only."
5 = "Keep the check and the `as` together."
```

## brand.ts

```typescript
type UserId = string & { readonly brand: "UserId" };
type OrderId = string & { readonly brand: "OrderId" };

function userId(raw: string): UserId {
  if (!raw.startsWith("u-")) throw new Error(`not a user id: ${raw}`);
  return raw as UserId;
}

function orderId(raw: string): OrderId {
  if (!raw.startsWith("o-")) throw new Error(`not an order id: ${raw}`);
  return raw as OrderId;
}

function loadUser(id: UserId): string {
  return `user ${id}`;
}

console.log(loadUser(userId("u-17")));
console.log(orderId("o-9"), typeof orderId("o-9"));
try {
  userId("o-9");
} catch (error) {
  console.log(String(error));
}
```

```output
user u-17
o-9 string
Error: not a user id: o-9
```

```notes
1 = "Types only. The brand is erased: the ids stay plain strings."
6 = "`as UserId` is erased too. The real check is the `if` above."
18 = "A branded id is used like any string."
19 = "`typeof` says `string`: nothing was added."
```

## mix.ts

```typescript
type UserId = string & { readonly brand: "UserId" };
type OrderId = string & { readonly brand: "OrderId" };

declare function orderId(raw: string): OrderId;

function loadUser(id: UserId): string {
  return `user ${id}`;
}

loadUser(orderId("o-9"));
loadUser("u-17");
```

```output
mix.ts(10,10): error TS2345: Argument of type 'OrderId' is not assignable to parameter of type 'UserId'.
  Type 'OrderId' is not assignable to type '{ readonly brand: "UserId"; }'.
    Types of property 'brand' are incompatible.
      Type '"OrderId"' is not assignable to type '"UserId"'.
mix.ts(11,10): error TS2345: Argument of type 'string' is not assignable to parameter of type 'UserId'.
  Type 'string' is not assignable to type '{ readonly brand: "UserId"; }'.
```

```notes
4 = "`declare` says the function exists without writing its body: it is types only."
10 = "An order id in a user id slot is refused."
11 = "So is a plain string: only the creating function makes a `UserId`."
```

## incident-ids.log

{{quiz:c4-incident-1}}

# Extra: where the boundary is

- The boundary is every place where data enters your program.
- Check it there, once, and pass typed values inward.
- Environment variables are always text.

## ideia.md

```md
# Where the boundary is
- Data enters a program in a few places: an HTTP body, query strings, environment variables, files, a database row, a message from another service.
- At each one, the value is `unknown` until a schema accepts it. Right after the schema, the value has a real type.
- Validate once there. Functions inside take the typed value and do not check again: they trust the types, because the door did the work.
- Environment variables are always strings. `z.coerce.number()` converts the text to a number first, then checks it. The value `"8080"` becomes `8080`.
- A failed check at the boundary is a reply to the sender (a 400, a refused start), not an exception in the middle of the program.
- Compare, in Lambdaria's Rust, `crates/shared/src/protocol.rs`: a message is decoded into `ClientMsg` when it arrives, and the rest of the code only sees that type.
```

```notes
4 = "Validating twice is not safer, it only hides which layer owns the rule."
5 = "Without the conversion, `PORT + 1` would join text: `\"80801\"`."
6 = "The caller gets a clear answer instead of a crash several calls later."
```

```panel
kind = "flow"
title = "From the wire to typed code"
steps = ["raw text", "`JSON.parse` as `unknown`", "schema `safeParse`", "typed `data`", "functions inside"]
```

## env.ts

```typescript
import { z } from "zod";

const Env = z.object({
  PORT: z.coerce.number().int().min(1).max(65535),
  MODE: z.enum(["dev", "prod"]),
});

const fromEnv = { PORT: "8080", MODE: "dev" };
const env = Env.parse(fromEnv);
console.log(env.PORT + 1, env.MODE);
console.log(Env.safeParse({ PORT: "eighty", MODE: "dev" }).success);
```

```output
8081 dev
false
```

```notes
4 = "`coerce` converts the text first, then the checks run on the number."
8 = "No types here: this is a plain JavaScript object, and every value in it is text."
10 = "The sum is a number, because `PORT` is one now."
```

## edge.ts

```typescript
import { z } from "zod";

const Body = z.object({
  userId: z.string().brand<"UserId">(),
  qty: z.number().int().positive(),
});
type BodyData = z.infer<typeof Body>;

function price(order: BodyData): number {
  return order.qty * 4;
}

function handle(raw: string): string {
  let json: unknown;
  try {
    json = JSON.parse(raw);
  } catch {
    return "400 not json";
  }
  const parsed = Body.safeParse(json);
  if (!parsed.success) return "400 bad body";
  return `200 total ${price(parsed.data)}`;
}

console.log(handle('{"userId":"u-1","qty":3}'));
console.log(handle('{"userId":"u-1","qty":"3"}'));
console.log(handle("not json"));
```

```output
200 total 12
400 bad body
400 not json
```

```notes
7 = "`BodyData` is erased. `userId` in it has the brand."
10 = "`price` does no checking: its input was checked at the door."
14 = "`let json: unknown` has no value yet. The `: unknown` part is erased."
22 = "Only `parsed.data` is passed on. The raw `json` stays here."
```

## incident-env.log

{{quiz:c5-incident-1}}
