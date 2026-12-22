+++
title = "Cancellation and timeouts"
npc = "Mistress Odile Hourglass"
hello = [
  "Welcome to the hourglass room. Sand runs out here, and when it does, somebody has to stop working.",
  "Today you learn how to tell work to stop, how long to wait, and how to leave nothing running behind.",
]
after = "Well stopped. Give every wait a limit, hand the signal to whoever does the work, and tidy up when it fires."

[techniques.bound-waits-with-abortsignal-timeout]
name = "Bound every wait with `AbortSignal.timeout`"
desc = "A call with no limit can hang for minutes. Give it a signal from `AbortSignal.timeout`, with a margin of about twenty times the usual time."

[techniques.pass-the-signal-down]
name = "Pass the signal down"
desc = "Giving up on a result does not stop the work. Accept a `signal` in your function and hand it to `fetch`, timers and helpers below."

[techniques.clean-up-on-abort]
name = "Clean up on abort"
desc = "When a signal fires, remove listeners, clear intervals and release handles. A `{ once: true }` listener and a `finally` block keep it tidy."
+++

# Abort and signal

- A controller holds the switch, its signal carries the news.
- `abort(reason)` flips it once.
- Code checks `aborted` or listens for `abort`.

## idea.md

```md
# Abort and signal
- `new AbortController()` gives `controller.signal` and `controller.abort()`.
- After `abort(reason)`, `signal.aborted` is `true` and `signal.reason` holds the reason. Without one, the reason is a `DOMException` named `AbortError`.
- The signal fires an `abort` event, once. A second `abort` does nothing.
- `signal.throwIfAborted()` throws the reason, a handy check between steps of a loop.
- Cancellation is cooperative: nothing stops unless some code looks at the signal.
- See MDN, "AbortController".
```

```notes
3 = "The reason says why."
6 = "Nothing is killed by force."
```

## switch.ts

```typescript
const controller = new AbortController();
const { signal } = controller;
signal.addEventListener("abort", () => console.log("event"));
console.log(signal.aborted);
controller.abort("closing time");
controller.abort("again");
console.log(signal.aborted, signal.reason);
```

```output
false
event
true closing time
```

```notes
3 = "Listeners run at the moment of abort."
6 = "Ignored: the switch was already flipped."
```

## between_steps.ts

```typescript
const stop = new AbortController();
function copy(files: string[], signal: AbortSignal): void {
  for (const file of files) {
    signal.throwIfAborted();
    console.log("copied", file);
    if (file === "b") stop.abort();
  }
}
try {
  copy(["a", "b", "c"], stop.signal);
} catch (e) {
  console.log((e as DOMException).name);
}
```

```output
copied a
copied b
AbortError
```

```notes
4 = "The check stops the next step."
```

# Time limits

- `AbortSignal.timeout(ms)` aborts by itself.
- `AbortSignal.any` joins several signals.
- Leave a wide margin over normal time.

## idea.md

```md
# Time limits
- `AbortSignal.timeout(ms)` returns a signal that aborts after `ms`, with a reason named `TimeoutError`.
- `AbortSignal.any([a, b])` aborts when the first of them does, and takes its reason. Use it to join a user's cancel with a time limit.
- Set the limit far above the usual time, about twenty times, so a slow moment does not fail good calls.
- A limit that is too tight turns load into errors and retries.
- Its timer alone does not keep the process running.
- See MDN, "AbortSignal: timeout() static method" and "AbortSignal: any() static method".
```

```notes
2 = "A named reason tells you it was time."
3 = "First one wins."
4 = "Generous limits, honest failures."
```

## limit.ts

```typescript
import { setTimeout as sleep } from "node:timers/promises";

async function ask(ms: number, limit: number): Promise<void> {
  const signal = AbortSignal.timeout(limit);
  try {
    await sleep(ms, undefined, { signal });
    console.log("answered");
  } catch {
    console.log("gave up:", signal.reason.name);
  }
}
await ask(5, 100);
await ask(400, 20);
```

```output
answered
gave up: TimeoutError
```

```notes
6 = "The wait ends early when the signal fires."
12 = "Twenty times the usual time."
```

## joined.ts

```typescript
const user = new AbortController();
const limit = AbortSignal.timeout(5000);
const signal = AbortSignal.any([user.signal, limit]);
user.abort("user left");
console.log(signal.aborted, signal.reason);
```

```output
true user left
```

```notes
3 = "Either source can stop the work."
```

## trap_race.ts

{{quiz:c2-trap-1}}

## incident_slow.log

{{quiz:c2-incident-1}}

# Passing the signal down

- `fetch` and `node:timers/promises` accept a signal.
- Your own functions should too.
- Without it, giving up does not stop work.

## idea.md

```md
# Passing the signal down
- `fetch(url, { signal })` cancels the request: the connection is closed and the promise rejects with the signal's reason.
- `node:timers/promises` takes `{ signal }` and rejects with an `AbortError`.
- Write functions as `load(id, { signal })`, and give the same signal to every call inside.
- A `Promise.race` against a timer only stops waiting. The loser keeps running and holding resources.
- A server can watch for the client leaving and abort its own work.
- Compare with Lambdaria's `crates/server/src/limit.rs`, which bounds how much each client may ask.
```

```notes
2 = "The network request is really cancelled."
4 = "Every level passes it on."
5 = "Racing is not cancelling."
```

## cancel_fetch.ts

```typescript
import { createServer } from "node:http";

const server = createServer(() => {});
await new Promise<void>((r) => server.listen(0, "127.0.0.1", r));
const { port } = server.address() as { port: number };
try {
  await fetch(`http://127.0.0.1:${port}/`, { signal: AbortSignal.timeout(100) });
} catch (e) {
  console.log((e as Error).name);
}
server.closeAllConnections();
server.close();
```

```output
TimeoutError
```

```notes
3 = "A server that never answers."
7 = "The limit ends the request."
```

## pass_down.ts

```typescript
import { setTimeout as sleep } from "node:timers/promises";

async function step(n: number, signal: AbortSignal): Promise<void> {
  await sleep(100, undefined, { signal });
  console.log("step", n);
}
async function job(signal: AbortSignal): Promise<void> {
  for (let n = 1; n <= 9; n++) await step(n, signal);
}
const controller = new AbortController();
setTimeout(() => controller.abort(), 150);
await job(controller.signal).catch((e: Error) => console.log(e.name));
```

```output
step 1
AbortError
```

```notes
4 = "The deepest wait honours the signal."
8 = "The same signal for every step."
```

## incident_gone.log

{{quiz:c3-incident-1}}

# Cleaning up

- An abort leaves timers and listeners behind.
- Remove them in the handler or `finally`.
- Use `{ once: true }` for one-time listeners.

## idea.md

```md
# Cleaning up
- When you start an interval, open a file or add a listener, decide who stops it.
- `{ once: true }` removes a listener after it runs. If the work ends first, remove it yourself with `removeEventListener`.
- A listener left on a long-lived signal keeps everything it captured in memory.
- Half-done work needs a plan too: delete the partial file or roll back.
- `finally` runs on success, error and abort alike.
- `addEventListener` also takes a `signal` option, which removes the listener when that signal aborts.
```

```notes
3 = "One-time listeners clean themselves."
4 = "Forgotten listeners keep memory."
6 = "One place for every exit."
```

## tick_until.ts

```typescript
function watch(signal: AbortSignal): Promise<number> {
  return new Promise((resolve) => {
    let ticks = 0;
    const id = setInterval(() => ticks++, 5);
    const stop = () => {
      clearInterval(id);
      resolve(ticks);
    };
    signal.addEventListener("abort", stop, { once: true });
  });
}
const ticks = await watch(AbortSignal.any([AbortSignal.timeout(200)]));
console.log(ticks > 0, "stopped");
```

```output
true stopped
```

```notes
6 = "Without it the process would never end."
9 = "Runs at most once."
```

## incident_listeners.log

{{quiz:c4-incident-1}}

# Extra: events and promises

- `EventTarget` dispatches events to listeners.
- `once` turns one event into a promise.
- A promise itself cannot be cancelled.

## idea.md

```md
# Extra: events and promises
- `EventTarget` is the standard base: `addEventListener` and `dispatchEvent`. An `AbortSignal` is one.
- `once` from `node:events` returns a promise for the next event, and accepts a `signal`.
- A promise is only a result that will come. It has no `cancel`: whoever does the work must listen to a signal.
- That is why the signal travels as an argument, next to the data.
- See the Node.js docs, "Globals".
```

```notes
3 = "An event becomes awaitable."
4 = "The producer must cooperate."
```

## bell.ts

```typescript
import { once } from "node:events";

const bell = new EventTarget();
setTimeout(() => bell.dispatchEvent(new Event("ring")), 10);
const [event] = await once(bell, "ring");
console.log(event.type);
```

```output
ring
```

```notes
5 = "Waits for one `ring` only."
```
