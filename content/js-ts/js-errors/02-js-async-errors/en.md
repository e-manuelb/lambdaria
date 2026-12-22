+++
title = "Errors in async code"
npc = "Master Corvin Tallow"
hello = [
  "Welcome to the courier hall. Every promise is a sealed letter that arrives later, and some of them arrive as bad news.",
  "Today you learn who opens the bad news, what happens when nobody does, and how to deliver a whole bag when one letter is lost.",
]
after = "Well delivered. Await what you start, ask `allSettled` when a part may fail, and put a `catch` on what runs in the background."

[techniques.await-every-promise-you-start]
name = "Await every promise you start"
desc = "A `try` only sees a rejection that is awaited inside it. A call without `await` fails somewhere else, and an `async` callback in `forEach` is never awaited. Await it, or use `for...of`."

[techniques.allsettled-for-partial-failure]
name = "`Promise.allSettled` for partial failure"
desc = "`Promise.all` rejects at the first failure and drops the other results. When a part may fail and the rest still matters, `Promise.allSettled` reports every outcome, and you sort out the failed ones."

[techniques.catch-background-promises]
name = "Put a `catch` on background promises"
desc = "A rejection nobody handles ends the process. For a call you do not await, attach `.catch` with a log. `process.on('unhandledRejection')` is only a last-resort log, not a fix."
+++

# Rejections and await

- A rejected promise is the async form of a thrown error.
- `.catch` handles it, and so does `await` inside `try`.
- An `async` function turns every throw into a rejection.

## idea.md

```md
# Rejections and await
- A promise ends fulfilled with a value or rejected with a reason. A rejection is the async form of a thrown error.
- `.then(f)` runs `f` on success. `.catch(g)` runs `g` on failure. `.finally(h)` runs `h` on both, and passes the result along.
- An `async` function always returns a promise. A `throw` inside it becomes a rejection.
- `await` unwraps a promise: it gives the value, or throws the reason on that line, so a `try` around it can catch.
- The reason can be anything, as with `throw`, so type it as `unknown` and narrow it. Reject with an `Error`.
- Code after a chain runs first: the handlers wait for the next turn.
- See MDN, "Using promises" and "async function".
```

```notes
4 = "A throw in an `async` function rejects its promise."
5 = "`await` turns a rejection back into a throw."
6 = "Same rule as `catch` in the last master."
7 = "Handlers always run later."
```

## rejected.ts

```typescript
function openGate(ok: boolean): Promise<string> {
  return new Promise((resolve, reject) => {
    if (ok) resolve("open");
    else reject(new Error("gate stuck"));
  });
}
openGate(false)
  .then((v) => console.log("then", v))
  .catch((e: Error) => console.log("catch", e.message))
  .finally(() => console.log("finally"));
console.log("sync end");
```

```output
sync end
catch gate stuck
finally
```

```notes
4 = "`reject` is the async `throw`."
8 = "Skipped: the promise failed."
9 = "The failure is handled here."
11 = "The synchronous line comes first."
```

## try.ts

```typescript
async function fetchGate(ok: boolean): Promise<string> {
  if (!ok) throw new Error("gate stuck");
  return "open";
}
async function enter(ok: boolean): Promise<string> {
  try {
    const state = await fetchGate(ok);
    return `entered: ${state}`;
  } catch (e) {
    return `blocked: ${e instanceof Error ? e.message : String(e)}`;
  } finally {
    console.log("done", ok);
  }
}
console.log(await enter(true));
console.log(await enter(false));
```

```output
done true
entered: open
done false
blocked: gate stuck
```

```notes
2 = "The throw becomes a rejected promise."
7 = "`await` rethrows the reason here, inside the `try`."
10 = "`catch` sees it as an ordinary throw."
16 = "Top-level `await` works in a module."
```

# The missing await

- A call without `await` is not covered by the `try` around it.
- Its rejection surfaces later, somewhere else.
- `return await` inside `try` keeps the `catch` in play.

## idea.md

```md
# The missing await
- `try` and `catch` only see what is thrown while the block runs. A rejection arrives later, so it is caught only if the block awaits it.
- `charge();` without `await` starts the work and moves on. The `try` finishes, the function returns, and the rejection has no handler.
- That rejection is unhandled: next chapter, it ends the process.
- `return promise` inside `try` also skips the `catch`: the promise leaves the function before it settles. `return await promise` keeps it inside.
- `forEach` ignores what its callback returns. With an `async` callback, nobody awaits the promises, and the loop ends first. Use `for...of` with `await`, or `Promise.all` on a `map`.
- A linter rule for floating promises finds these. See MDN, "async function".
```

```notes
2 = "Only what is awaited in the block is covered."
3 = "No handler is attached to this promise."
5 = "One word more, and the `catch` works."
6 = "The callback's promise is thrown away."
```

## no_await.ts

```typescript
async function charge(): Promise<void> {
  throw new Error("card declined");
}
async function checkout(): Promise<string> {
  try {
    charge();
    return "paid";
  } catch (e) {
    return "failed";
  }
}
console.log(await checkout());
console.log("end");
```

```output
paid
end
no_await.ts:2
  throw new Error("card declined");
        ^

Error: card declined
    at charge (no_await.ts:2:9)
    at checkout (no_await.ts:6:5)
    at no_await.ts:12:19
    at ModuleJobSync.run (node:internal/modules/esm/module_job:679:46)
    at node:internal/modules/run_main:199:19
    at async asyncRunEntryPointWithESMLoader (node:internal/modules/run_main:105:5)

Node.js v26.15.0
```

```notes
6 = "No `await`: the `try` cannot see the failure."
7 = "The function says paid before the failure arrives."
13 = "The rejection is reported after the program's last line."
```

## return.ts

```typescript
async function charge(): Promise<string> {
  throw new Error("card declined");
}
async function viaReturn(): Promise<string> {
  try {
    return charge();
  } catch {
    return "caught";
  }
}
async function viaAwait(): Promise<string> {
  try {
    return await charge();
  } catch {
    return "caught";
  }
}
console.log(await viaAwait());
console.log(await viaReturn().catch((e: Error) => `escaped: ${e.message}`));
```

```output
caught
escaped: card declined
```

```notes
6 = "The promise leaves before it fails: the `catch` is skipped."
13 = "`await` keeps the wait inside the `try`."
19 = "The caller gets the rejection instead."
```

## trap_foreach.ts

{{quiz:c2-trap-1}}

## incident_paid.log

{{quiz:c2-incident-1}}

# Unhandled rejections

- A rejection nobody handles ends the process with exit code 1.
- Stdout lines before it stay printed.
- `process.on('unhandledRejection')` is a last-resort log.

## idea.md

```md
# Unhandled rejections
- A rejected promise with no handler by the time the microtasks settle is an unhandled rejection. By default Node 15 and later prints the error and exits with code 1.
- What the program printed before stays printed. The crash can arrive after the last line.
- `process.on('unhandledRejection', fn)` runs `fn` instead of crashing. Using it to hide the problem is dangerous: the program goes on in an unknown state.
- Use it only to log, then shut the process down. The real fix is a handler on the promise.
- For background work you do not await ("fire and forget"), attach `.catch` right there, with a log.
- The flag `--unhandled-rejections` changes the default. See the Node.js docs, "Process".
- In Lambdaria's tool `tools/dev/chat-bot.mjs`, top-level `await` surrounds each `fetch`, so a failure stops the script in line.
```

```notes
2 = "The crash is the default."
3 = "Printed lines are not undone."
4 = "A handler hides the crash, not the cause."
6 = "`.catch` goes on the call that is not awaited."
```

## crash.ts

```typescript
async function sendMail(to: string): Promise<void> {
  throw new Error(`mail server refused ${to}`);
}
sendMail("ana");
console.log("order saved");
```

```output
order saved
crash.ts:2
  throw new Error(`mail server refused ${to}`);
        ^

Error: mail server refused ana
    at sendMail (crash.ts:2:9)
    at crash.ts:4:1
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
4 = "Not awaited and not caught: fire and forget."
5 = "This runs first and stays on the screen."
```

## hook.ts

```typescript
async function sendMail(to: string): Promise<void> {
  throw new Error(`mail server refused ${to}`);
}
process.on("unhandledRejection", (reason) => {
  console.log("last resort:", reason instanceof Error ? reason.message : reason);
});
sendMail("ana").catch((e: Error) => console.log("handled:", e.message));
sendMail("bo");
await new Promise((resolve) => setTimeout(resolve, 10));
console.log("still running");
```

```output
handled: mail server refused ana
last resort: mail server refused bo
still running
```

```notes
4 = "Runs only for rejections nobody handled."
7 = "This one has its own `catch`."
8 = "This one does not: the handler logs it and the program goes on."
10 = "The process did not stop: that is the danger."
```

## incident_crash.log

{{quiz:c3-incident-1}}

# allSettled

- `Promise.all` rejects as soon as one promise rejects.
- `Promise.allSettled` waits for all and reports each outcome.
- Check each `status` before using a result.

## idea.md

```md
# allSettled
- `Promise.all(list)` fulfills with all the values, or rejects with the first reason. The other results are lost, even those that succeeded.
- `Promise.allSettled(list)` never rejects. It fulfills with one record per promise: `{ status: "fulfilled", value }` or `{ status: "rejected", reason }`.
- Use `all` when every part is needed, or the result is worthless without one. Use `allSettled` when parts may fail on their own: a dashboard with many widgets, a batch of emails.
- Look at `status` to tell them apart. In TypeScript, a test on `status` narrows to `value` or `reason`.
- `reason` is `any`: narrow it as in `catch`.
- Decide what a partial result means: show what worked, retry what failed, or fail the whole.
- See MDN, "Promise.allSettled()".
```

```notes
2 = "The first failure wins, and the rest is dropped."
3 = "One record per promise, in order."
4 = "Pick by what a failure means to the whole."
5 = "A test on `status` narrows the type."
```

## all.ts

```typescript
const wait = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));
async function widget(name: string, ok: boolean): Promise<string> {
  await wait(1);
  if (!ok) throw new Error(`${name} is down`);
  return `${name} ok`;
}
const jobs = [widget("map", true), widget("chat", false), widget("shop", true)];
try {
  console.log(await Promise.all(jobs));
} catch (e) {
  console.log("all rejected:", (e as Error).message);
}
const outcomes = await Promise.allSettled(jobs);
console.log(outcomes.map((o) => o.status));
```

```output
all rejected: chat is down
[ 'fulfilled', 'rejected', 'fulfilled' ]
```

```notes
7 = "One failing job among three."
9 = "`all` fails as a whole, and the two values are gone."
13 = "`allSettled` still has all three outcomes."
```

## partial.ts

```typescript
async function load(id: number): Promise<number> {
  if (id % 2 === 0) throw new RangeError(`item ${id} is missing`);
  return id * 10;
}
const results = await Promise.allSettled([1, 2, 3, 4].map(load));
const loaded: number[] = [];
const failed: string[] = [];
for (const r of results) {
  if (r.status === "fulfilled") loaded.push(r.value);
  else failed.push(r.reason instanceof Error ? r.reason.message : String(r.reason));
}
console.log(loaded, failed);
```

```output
[ 10, 30 ] [ 'item 2 is missing', 'item 4 is missing' ]
```

```notes
5 = "A promise for each id; none of them can reject the whole."
9 = "Test `status` first: now `r.value` exists."
10 = "The other branch has `r.reason`."
```

## incident_panel.log

{{quiz:c4-incident-1}}

# Extra: await using

- `await using` and `Symbol.asyncDispose` are `using` for cleanup that waits.
- The dispose method returns a promise, and the scope waits for it.
- Resources are released in reverse order.

## idea.md

```md
# Extra: await using
- Some cleanup has to wait: flushing a buffer, closing a connection. `await using x = resource` calls `[Symbol.asyncDispose]()` and awaits its promise when the scope ends.
- It works in an `async` function or a module. It runs whether the block returns or throws.
- With several, they are released in reverse order, and each one finishes before the next starts.
- The thrown error still reaches the `catch` after the cleanup is done.
- A plain `using` with an async method would not wait: its promise would be dropped, and an error in it would be unhandled.
- See MDN, "await using" and "Symbol.asyncDispose".
```

```notes
2 = "The scope waits for the cleanup to finish."
4 = "Reverse order, one at a time."
5 = "The error arrives after the cleanup."
```

## async_dispose.ts

```typescript
class Conn {
  readonly name: string;
  constructor(name: string) {
    this.name = name;
  }
  async [Symbol.asyncDispose](): Promise<void> {
    await new Promise((r) => setTimeout(r, 1));
    console.log("closed", this.name);
  }
}
async function query(): Promise<void> {
  await using a = new Conn("a");
  await using b = new Conn("b");
  console.log("querying");
  throw new Error("query failed");
}
await query().catch((e: Error) => console.log(e.message));
```

```output
querying
closed b
closed a
query failed
```

```notes
6 = "The cleanup method is `async`."
7 = "Each close really waits."
13 = "`await using`, not `using`."
17 = "The `catch` only runs after both are closed."
```
