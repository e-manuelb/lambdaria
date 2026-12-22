+++
title = "Promises and async/await"
npc = "Master Fennick Oarsman"
hello = [
  "Welcome to the ferry dock. Every boat I send out comes back with a promise: a parcel, or a reason there is none.",
  "Today you learn when to send boats one by one, when to send them all, and how many the dock can take.",
]
after = "Good crossing. Start together what does not depend, take the first good answer when any will do, and never launch more boats than the dock can hold."

[techniques.start-independent-work-together]
name = "Start independent work together"
desc = "If two calls do not need each other, start both before awaiting, for example with `Promise.all`. Awaiting one after the other adds their times."

[techniques.take-the-first-success-with-any]
name = "Take the first success with `Promise.any`"
desc = "When several sources can answer and one good answer is enough, `Promise.any` ignores failures until all fail. `Promise.race` would take the first failure too."

[techniques.cap-concurrency-with-a-pool]
name = "Cap concurrency with a pool"
desc = "For many tasks, run a fixed number of workers that take the next item when free. Starting everything at once can flood a database or a service."
+++

# States and chains

- A promise is pending, fulfilled or rejected.
- Each `then` returns a new promise.
- An `async` function always returns a promise.

## idea.md

```md
# States and chains
- A promise starts pending and settles once: fulfilled with a value or rejected with a reason. It never changes after that.
- `p.then(f)` returns a new promise, fulfilled with what `f` returns. If `f` returns a promise, the chain waits for it.
- A value returned from an `async` function arrives wrapped in a promise, even a plain number.
- Calling an `async` function runs it at once until the first `await`; the rest is scheduled later.
- See MDN, "Using promises".
```

```notes
3 = "A chain is a line of new promises."
5 = "Work starts when you call, not when you await."
```

## chain.ts

```typescript
const step = Promise.resolve(2);
step
  .then((n) => n * 10)
  .then((n) => Promise.resolve(n + 1))
  .then((n) => console.log("result", n));
console.log("still", step);
```

```output
still Promise { 2 }
result 21
```

```notes
3 = "Returns a new promise of 20."
4 = "A returned promise is waited for."
6 = "The first promise still holds 2."
```

## wrapped.ts

```typescript
async function level(): Promise<number> {
  console.log("inside");
  return 7;
}
const result = level();
console.log("after call", result instanceof Promise);
console.log(await result);
```

```output
inside
after call true
7
```

```notes
2 = "Runs during the call."
5 = "The call gives a promise, not 7."
```

# One by one or together

- `await` in a row runs tasks in sequence.
- Start first, await later, to run them together.
- `Promise.all` keeps the input order.

## idea.md

```md
# One by one or together
- `const a = await x(); const b = await y();` starts `y` only after `x` is done. The times add up.
- If `y` does not need `a`, start both first: `const [a, b] = await Promise.all([x(), y()])`. The total is about the slower one.
- `Promise.all` gives the values in the order of the list, whatever finished first.
- It rejects at the first failure, while the others keep running.
- Sequence is right when a step needs the last result, or when the order of effects matters.
- In Lambdaria's tool `tools/worldmap/bake.mjs`, a small promise-based `sleep` spaces out polling, one try after another, on purpose.
```

```notes
2 = "Waiting in a row adds the times."
3 = "Both are already running when awaited."
4 = "Order of the list, not of finishing."
```

## in_sequence.ts

```typescript
import { setTimeout as sleep } from "node:timers/promises";

async function job(name: string, ms: number): Promise<string> {
  console.log("start", name);
  await sleep(ms);
  console.log("end", name);
  return name;
}
await job("map", 100);
await job("bag", 5);
```

```output
start map
end map
start bag
end bag
```

```notes
9 = "The bag waits for the whole map."
```

## together.ts

```typescript
import { setTimeout as sleep } from "node:timers/promises";

async function job(name: string, ms: number): Promise<string> {
  console.log("start", name);
  await sleep(ms);
  console.log("end", name);
  return name;
}
const both = await Promise.all([job("map", 100), job("bag", 5)]);
console.log(both);
```

```output
start map
start bag
end bag
end map
[ 'map', 'bag' ]
```

```notes
9 = "Both calls start before the wait."
10 = "The order follows the list."
```

## trap_loop.ts

{{quiz:c2-trap-1}}

## incident_page.log

{{quiz:c2-incident-1}}

# Race, any and resolvers

- `race` follows the first to settle.
- `any` follows the first to fulfill.
- `withResolvers` hands you the two switches.

## idea.md

```md
# Race, any and resolvers
- `Promise.race(list)` settles like the first promise that settles, success or failure.
- `Promise.any(list)` fulfills with the first success. It ignores failures, and rejects with an `AggregateError` only when all fail.
- In both, the losers keep running; nothing stops them.
- `Promise.withResolvers()` returns `{ promise, resolve, reject }`, for when an event elsewhere must finish the promise.
- Use `any` for mirrors or replicas, and `race` to set a limit against a rejecting timer.
- See MDN, "Promise".
```

```notes
2 = "First to settle, good or bad."
3 = "Only all failing makes it fail."
4 = "No winner cancels the rest."
```

## first_one.ts

```typescript
import { setTimeout as sleep } from "node:timers/promises";

async function mirror(ms: number, ok: boolean): Promise<string> {
  await sleep(ms);
  if (!ok) throw new Error(`mirror ${ms} down`);
  return `mirror ${ms}`;
}
const list = () => [mirror(5, false), mirror(100, true)];
console.log(await Promise.race(list()).catch((e: Error) => e.message));
console.log(await Promise.any(list()));
```

```output
mirror 5 down
mirror 100
```

```notes
9 = "The fast failure wins the race."
10 = "`any` waits for a success."
```

## resolvers.ts

```typescript
const { promise, resolve } = Promise.withResolvers<string>();
promise.then((v) => console.log("got", v));
setTimeout(() => resolve("parcel"), 10);
console.log("waiting");
```

```output
waiting
got parcel
```

```notes
1 = "The switches live outside the executor."
3 = "Something else finishes the promise."
```

## incident_mirror.log

{{quiz:c3-incident-1}}

# A limit for many tasks

- Starting 10,000 calls at once floods the target.
- A pool runs a fixed number at a time.
- Each worker takes the next item when free.

## idea.md

```md
# A limit for many tasks
- `Promise.all(ids.map(load))` calls `load` for every id immediately. With thousands of ids, the database or the service gets them all.
- A pool keeps only `limit` calls in flight. Write `limit` small loops that share one index.
- Each loop takes the next position, awaits the work, and repeats until the list ends.
- Store each result at its position, so the output keeps the input order.
- Pick the limit from what the target can take, such as the size of a connection pool.
- Libraries do this too; the idea is the same.
```

```notes
2 = "Everything is called at once."
3 = "A fixed number of loops."
5 = "Results stay in order."
```

## pool.ts

```typescript
import { setTimeout as sleep } from "node:timers/promises";

let active = 0;
let peak = 0;
async function load(id: number): Promise<number> {
  peak = Math.max(peak, ++active);
  await sleep(5);
  active--;
  return id * 2;
}
async function pooled(ids: number[], limit: number): Promise<number[]> {
  const out: number[] = [];
  let next = 0;
  async function worker(): Promise<void> {
    while (next < ids.length) {
      const i = next++;
      out[i] = await load(ids[i]!);
    }
  }
  await Promise.all(Array.from({ length: limit }, worker));
  return out;
}
console.log(await pooled([1, 2, 3, 4, 5, 6, 7], 3), "peak", peak);
```

```output
[
   2,  4,  6, 8,
  10, 12, 14
] peak 3
```

```notes
16 = "One thread: no two loops take the same index."
20 = "Three workers, never more."
```

## incident_flood.log

{{quiz:c4-incident-1}}

# Extra: callbacks to promises

- `promisify` wraps a callback function.
- Many `node:` modules already ship promise APIs.
- Prefer the shipped one when it exists.

## idea.md

```md
# Extra: callbacks to promises
- Old Node APIs take a callback `(err, value)` as the last argument.
- `promisify(fn)` from `node:util` returns a function that returns a promise: it rejects with `err`, or fulfills with `value`.
- It only fits that callback shape. For others, build the promise with `new Promise`.
- `node:fs/promises`, `node:timers/promises` and `node:stream/promises` are ready-made.
- See the Node.js docs, "Util".
```

```notes
2 = "The error comes first."
3 = "`err` rejects, `value` fulfills."
```

## promisified.ts

```typescript
import { promisify } from "node:util";

function find(id: number, done: (err: Error | null, name?: string) => void): void {
  if (id === 1) done(null, "Ana");
  else done(new Error(`no hero ${id}`));
}
const findAsync = promisify(find);
console.log(await findAsync(1));
console.log(await findAsync(2).catch((e: Error) => e.message));
```

```output
Ana
no hero 2
```

```notes
7 = "Same work, now awaitable."
```
