+++
title = "Mocks, timers and fakes"
npc = "Master Amaro Pêndulo"
hello = [
  "Listen to the pendulum. A test that waits for the real clock is a test nobody wants to run.",
  "Today time moves when you say so, and the world outside answers with your own words.",
]
after = "On the beat. Replace what you cannot control, give every test its own state, and let no test depend on the clock on the wall."

[techniques.mock-the-timers-not-the-wait]
name = "Mock the timers, not the wait"
desc = "`mock.timers` moves a fake clock with `tick`, so a ten second timeout is tested in no time and always the same way."

[techniques.pass-the-clock-as-a-parameter]
name = "Inject the clock"
desc = "Code that receives `now` as a parameter can be tested at any instant, with no patching of globals."

[techniques.give-each-test-fresh-state]
name = "Give each test fresh state"
desc = "Build the objects inside the test or in `beforeEach`. State that survives from one test to the next makes order matter."
+++

# Mock functions and methods

- `t.mock.fn` records calls.
- `t.mock.method` replaces a method.
- It is restored after the test.

## idea.md

```md
# Mock functions and methods
- A mock is a stand-in you control, so a test never sends a real message or charges a real card.
- `t.mock.fn(impl)` creates a function that runs `impl` and remembers each call.
- `t.mock.method(object, name, impl)` replaces one method of an existing object.
- With no implementation, `t.mock.method` records calls and the original method still runs.
- `mock.callCount()` says how many calls happened. `mock.calls[i]` holds `arguments` and `result`.
- Mocks made through `t.mock` are restored when the test ends. The imported `mock` object is not reset by itself.
- Check what matters: that the message went out once, to the right person.
- See the Node.js docs, "Test runner", section on mocking.
```

```notes
2 = "No real world."
6 = "Restored for you."
```

## mocks.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

const mailer = {
  send(to: string): string { throw new Error("no network in tests"); },
};
const notify = (names: string[]) => names.map((n) => mailer.send(n));

test("notifies every name", (t) => {
  const send = t.mock.method(mailer, "send", () => "queued");
  assert.deepStrictEqual(notify(["ana", "bia"]), ["queued", "queued"]);
  assert.equal(send.mock.callCount(), 2);
  assert.deepStrictEqual(send.mock.calls[1]?.arguments, ["bia"]);
});
test("the real method is back", () => {
  assert.throws(() => mailer.send("ana"), /no network/);
});
test("records a callback", (t) => {
  const double = t.mock.fn((n: number) => n * 2);
  double(5);
  assert.equal(double.mock.calls[0]?.result, 10);
});
```

```output
✔ notifies every name (0ms)
✔ the real method is back (0ms)
✔ records a callback (0ms)
ℹ tests 3
ℹ suites 0
ℹ pass 3
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
10 = "Replaced for this test only."
13 = "What it was called with."
16 = "The real one again."
```

## sequence.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

test("answers differently on each call", (t) => {
  const next = t.mock.fn(() => "sold out");
  next.mock.mockImplementationOnce(() => "fresh");

  assert.equal(next(), "fresh");
  assert.equal(next(), "sold out");
});
```

```output
✔ answers differently on each call (0ms)
ℹ tests 1
ℹ suites 0
ℹ pass 1
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
6 = "Only for the next call."
```

## incident_calls.log

{{quiz:c1-incident-1}}

# Fake time

- `mock.timers` owns the clock.
- `tick` moves it forward.
- No real waiting.

## idea.md

```md
# Fake time
- A test that waits ten real seconds is slow, and on a busy machine it can fail for no reason.
- `t.mock.timers.enable({ apis: ["setTimeout"] })` replaces the timer functions with fake ones.
- `t.mock.timers.tick(ms)` advances the fake clock and runs the callbacks that became due.
- Due timers run in the order of their time. A timer created by a callback counts from that moment, so it may need another `tick`.
- Enable before the code creates its timer: a timer already created keeps real time.
- Add `"Date"` to `apis`, with `now`, to control `Date.now()` and `new Date()` too.
- Test both sides of the deadline: one millisecond before, and exactly at it.
```

```notes
3 = "Fake from here on."
5 = "Order matters."
```

## timeout.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

function expire(ms: number, onExpire: () => void) {
  setTimeout(onExpire, ms);
}

test("releases the table after 10 s", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const release = t.mock.fn();
  expire(10_000, release);
  t.mock.timers.tick(9_999);
  assert.equal(release.mock.callCount(), 0);
  t.mock.timers.tick(1);
  assert.equal(release.mock.callCount(), 1);
});
test("the date follows the fake clock", (t) => {
  t.mock.timers.enable({ apis: ["Date"], now: 0 });
  t.mock.timers.tick(60_000);
  assert.equal(new Date().toISOString(), "1970-01-01T00:01:00.000Z");
});
```

```output
✔ releases the table after 10 s (0ms)
✔ the date follows the fake clock (0ms)
ℹ tests 2
ℹ suites 0
ℹ pass 2
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
9 = "Before the timer exists."
12 = "Not yet."
14 = "Now it is due."
```

## heartbeat.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

function heartbeat(beat: () => void) {
  const timer = setInterval(beat, 1_000);
  return () => clearInterval(timer);
}

test("beats once per second until stopped", (t) => {
  t.mock.timers.enable({ apis: ["setInterval"] });
  const beat = t.mock.fn();
  const stop = heartbeat(beat);

  t.mock.timers.tick(1_000);
  t.mock.timers.tick(1_000);
  stop();
  t.mock.timers.tick(5_000);

  assert.equal(beat.mock.callCount(), 2);
});
```

```output
✔ beats once per second until stopped (0ms)
ℹ tests 1
ℹ suites 0
ℹ pass 1
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
10 = "Intervals are faked too."
16 = "After this, silence."
```

## trap_wait.test.ts

{{quiz:c2-trap-1}}

# Injected clocks and fakes

- Pass the clock in.
- A fake is a small real object.
- Prefer it to patching modules.

## idea.md

```md
# Injected clocks and fakes
- Instead of calling `Date.now()` inside, the code receives a function that returns the time.
- Production passes `Date.now`, a test passes a variable it controls.
- A fake is a tiny implementation of an interface, such as a `find` that answers from two entries.
- `mock.module` can replace an import, but it is experimental and needs `--experimental-test-module-mocks`.
- A parameter is visible in the signature. A patched module is hidden magic.
- Lambdaria does this in Rust: `Clock` in `crates/server/src/clock.rs` has a manual mode, and `KeySource` in `receipt.rs` is a trait.
```

```notes
2 = "Time as a parameter."
5 = "Still experimental."
```

## clock.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

type Clock = () => number;
const makeTokens = (now: Clock) => ({
  issue: (ttl: number) => now() + ttl,
  valid: (exp: number) => now() < exp,
});

test("expires exactly at the deadline", () => {
  let time = 1_000;
  const tokens = makeTokens(() => time);
  const exp = tokens.issue(60);
  time = 1_059;
  assert.equal(tokens.valid(exp), true);
  time = 1_060;
  assert.equal(tokens.valid(exp), false);
});

interface KeyStore { find(id: string): string | undefined }
const owner = (store: KeyStore, id: string) => store.find(id) ?? "nobody";

test("a fake store is a few lines", () => {
  const fake: KeyStore = { find: (id) => (id === "k1" ? "ana" : undefined) };
  assert.equal(owner(fake, "k1"), "ana");
  assert.equal(owner(fake, "k2"), "nobody");
});
```

```output
✔ expires exactly at the deadline (0ms)
✔ a fake store is a few lines (0ms)
ℹ tests 2
ℹ suites 0
ℹ pass 2
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
5 = "The clock comes from outside."
16 = "Move time by hand."
24 = "No library needed."
```

## outbox.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

interface Mailer { send(to: string): void }

class Outbox {
  sent: string[] = [];
  send(to: string) { this.sent.push(to); }
}

const welcome = (mailer: Mailer, names: string[]) =>
  names.forEach((name) => mailer.send(name));

test("the fake remembers what was sent", () => {
  const outbox = new Outbox();
  welcome(outbox, ["ana", "bia"]);
  assert.deepStrictEqual(outbox.sent, ["ana", "bia"]);
});
```

```output
✔ the fake remembers what was sent (0ms)
ℹ tests 1
ℹ suites 0
ℹ pass 1
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
6 = "A fake with a memory."
```

## incident_clock.log

{{quiz:c3-incident-1}}

# Testing routes with inject

- `inject` needs no port.
- Build the app in the test.
- Close it afterwards.

## idea.md

```md
# Testing routes with inject
- A `buildApp()` function that returns the app without calling `listen` is what a test needs.
- `await app.inject({ method, url, payload })` runs the request through routes, hooks and validation.
- A handler that throws becomes a 500 answer, and `inject` still resolves.
- The answer has `statusCode`, `json()`, `body` and `headers`.
- Pass dependencies to `buildApp`, such as the stock, so each test gets its own.
- `t.after(() => app.close())` closes it even when an assertion fails.
- See the Fastify docs, "Testing".
```

```notes
2 = "Build, do not listen."
6 = "Cleanup that always runs."
```

## routes.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";
import Fastify from "fastify";

function buildApp(stock: Map<string, number>) {
  const app = Fastify();
  app.post<{ Params: { id: string } }>("/shelves/:id/take", async (req, reply) => {
    const left = stock.get(req.params.id) ?? 0;
    if (left === 0) return reply.code(409).send({ error: "empty" });
    stock.set(req.params.id, left - 1);
    return { left: left - 1 };
  });
  return app;
}

test("takes until the shelf is empty", async (t) => {
  const app = buildApp(new Map([["a1", 1]]));
  t.after(() => app.close());
  const url = "/shelves/a1/take";
  const first = await app.inject({ method: "POST", url });
  assert.equal(first.statusCode, 200);
  assert.deepStrictEqual(first.json(), { left: 0 });
  const second = await app.inject({ method: "POST", url });
  assert.equal(second.statusCode, 409);
});
```

```output
✔ takes until the shelf is empty (0ms)
ℹ tests 1
ℹ suites 0
ℹ pass 1
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
5 = "The state comes in."
18 = "Closed even on failure."
20 = "No port is opened."
```

## schema.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";
import Fastify from "fastify";

const schema = {
  querystring: {
    type: "object",
    required: ["size"],
    properties: { size: { type: "integer" } },
  },
};

test("refuses a missing query field", async (t) => {
  const app = Fastify();
  app.get("/cups", { schema }, async () => ({ ok: true }));
  t.after(() => app.close());

  const bad = await app.inject({ url: "/cups" });
  const good = await app.inject({ url: "/cups?size=2" });

  assert.equal(bad.statusCode, 400);
  assert.equal(good.statusCode, 200);
});
```

```output
✔ refuses a missing query field (0ms)
ℹ tests 1
ℹ suites 0
ℹ pass 1
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
5 = "The route's contract."
21 = "Validation ran, no handler."
```

## incident_routes.log

{{quiz:c4-incident-1}}

# Extra: what makes tests flaky

- A flaky test passes and fails with the same code.
- Shared state, real time and order are usual causes.
- Randomise the order to find them.

## idea.md

```md
# Extra: what makes tests flaky
- A module-level variable lives as long as the file, so one test leaves something for the next.
- `beforeEach(fn)` runs before each test and is a good place to build fresh objects.
- `--test-randomize` runs tests in random order, and `--test-random-seed` repeats a given order.
- Real network, real clock and fixed ports are other sources of luck.
- Rerunning until it passes hides the bug. Find what the test depends on.
```

```notes
3 = "A fresh start each time."
6 = "Luck is not a fix."
```

## commands.sh

```bash
set -e
# random order, to expose hidden dependencies
node --test --test-randomize
# repeat one order, using the seed printed by the runner
node --test --test-random-seed=1234
```

```notes
5 = "Same order again."
```

## fresh.test.ts

```typescript
import { beforeEach, test } from "node:test";
import assert from "node:assert/strict";

let cart: string[];

beforeEach(() => {
  cart = [];
});

test("adds bread", () => {
  cart.push("bread");
  assert.equal(cart.length, 1);
});
test("adds milk", () => {
  cart.push("milk");
  assert.equal(cart.length, 1);
});
```

```output
✔ adds bread (0ms)
✔ adds milk (0ms)
ℹ tests 2
ℹ suites 0
ℹ pass 2
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
6 = "Rebuilt before every test."
```
