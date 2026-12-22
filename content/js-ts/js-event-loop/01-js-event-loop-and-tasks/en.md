+++
title = "The event loop and its queues"
npc = "Mistress Isolde Quillfeather"
hello = [
  "Welcome to the clock tower. There is only one hand on this clock, and it strikes one bell at a time.",
  "Learn who waits in which line, and you will never be surprised by the order of the bells again.",
]
after = "Well timed. Know the order of the lines, keep the slow work off the loop, and give others a turn when you have much to do."

[techniques.predict-order-sync-micro-task]
name = "Predict the order: sync, microtasks, tasks"
desc = "All synchronous code finishes first. Then the whole microtask queue runs, and only then the next task, such as a timer. After each task, the microtasks run again."

[techniques.use-async-apis-in-servers]
name = "Use async APIs on a server"
desc = "A synchronous call such as `readFileSync` holds the only thread, so every request waits. In a handler, use the promise form and `await` it."

[techniques.yield-with-setimmediate]
name = "Yield with `setImmediate`"
desc = "A long job split with promises still starves timers and I/O, because microtasks run before them. Hand the next piece to `setImmediate`, so the loop can serve others in between."
+++

# One thread, one stack

- Your JavaScript runs on one thread.
- A function runs to its end before another starts.
- Callbacks wait until the stack is empty.

## idea.md

```md
# One thread, one stack
- Node runs your JavaScript on one thread, with one call stack. Two of your functions never run at the same instant.
- This is run-to-completion: once a function starts, no callback can cut in. It finishes, its callers finish, and the stack empties.
- Only then does the event loop pick the next callback that is ready.
- `setTimeout(fn, 0)` does not run `fn` now. It asks for `fn` to run later, after the current code is done.
- So shared data cannot change in the middle of a synchronous block, but it can change across an `await`.
- See MDN, "JavaScript execution model".
```

```notes
2 = "One stack means one thing at a time."
3 = "Nothing interrupts a running function."
5 = "Zero milliseconds still means later."
6 = "`await` is where others may get a turn."
```

## stack.ts

```typescript
setTimeout(() => console.log("timer"), 0);
function greet(name: string): void {
  console.log("hello", name);
}
greet("ana");
greet("bo");
console.log("script end");
```

```output
hello ana
hello bo
script end
timer
```

```notes
1 = "Only registers the callback."
5 = "Ordinary calls run at once."
7 = "The last line of the script still beats the timer."
```

## to_the_end.ts

```typescript
let total = 0;
setTimeout(() => console.log("timer sees", total), 0);
for (let i = 1; i <= 100000; i++) {
  total += i;
}
console.log("loop done");
```

```output
loop done
timer sees 5000050000
```

```notes
2 = "Ready at once, but it must wait."
3 = "The loop cannot be interrupted."
```

# Tasks and microtasks

- A task is a timer, I/O or immediate callback.
- A microtask is a promise job or `queueMicrotask`.
- All microtasks run before the next task.

## idea.md

```md
# Tasks and microtasks
- A task (also called a macrotask) is a callback the loop picks from a queue: a timer, a finished read, an incoming request.
- A microtask is smaller and more urgent: the handlers of `.then`, the code after an `await`, and anything given to `queueMicrotask(fn)`.
- When the current code ends, Node empties the whole microtask queue, including microtasks added while it runs. Then it takes one task.
- After that task, the microtask queue is emptied again.
- Microtasks run in the order they were queued, whatever created them.
- See MDN, "Using microtasks in JavaScript with queueMicrotask()".
```

```notes
3 = "Code after `await` is a microtask."
4 = "New microtasks join the same round."
5 = "One task, then microtasks, then the next task."
```

## order.ts

```typescript
setTimeout(() => console.log("timeout"), 0);
queueMicrotask(() => console.log("micro 1"));
Promise.resolve().then(() => console.log("micro 2"));
queueMicrotask(() => console.log("micro 3"));
console.log("sync");
```

```output
sync
micro 1
micro 2
micro 3
timeout
```

```notes
1 = "A task: it goes last."
2 = "Queued first, runs first among microtasks."
5 = "Synchronous code is always first."
```

## between_timers.ts

```typescript
setTimeout(() => {
  console.log("timer A");
  queueMicrotask(() => console.log("micro of A"));
}, 1);
setTimeout(() => {
  console.log("timer B");
  queueMicrotask(() => console.log("micro of B"));
}, 1);
```

```output
timer A
micro of A
timer B
micro of B
```

```notes
3 = "Runs before timer B, though B is also due."
```

## incident_receipt.log

{{quiz:c2-incident-1}}

# Node's extras

- `process.nextTick` runs before promise microtasks in a timer or I/O callback.
- `setImmediate` runs after I/O callbacks.
- Timer versus immediate from the main module has no fixed order.

## idea.md

```md
# Node's extras
- The loop passes through phases: timers, pending callbacks, poll (I/O), check (`setImmediate`) and close.
- `process.nextTick(fn)` has its own queue. In a timer or I/O callback, it runs before promise microtasks. Use it rarely.
- `setImmediate(fn)` runs in the check phase, right after the poll phase. So inside an I/O callback it always comes before a `setTimeout(fn, 0)`.
- From the main module, `setTimeout(fn, 0)` against `setImmediate(fn)` can go either way: it depends on how long Node took to start. Never rely on that order.
- See the Node.js docs, "The Node.js Event Loop" and "Process".
```

```notes
2 = "Five phases, visited again and again."
3 = "A queue ahead of the promises."
4 = "Fixed order inside I/O."
5 = "No fixed order from the main module."
```

## next_tick.ts

```typescript
setTimeout(() => {
  Promise.resolve().then(() => console.log("promise"));
  process.nextTick(() => console.log("tick"));
  console.log("in the timer");
}, 1);
```

```output
in the timer
tick
promise
```

```notes
3 = "Queued second, runs first."
```

## after_io.ts

```typescript
import { readFile } from "node:fs";

readFile(new URL(import.meta.url), () => {
  setTimeout(() => console.log("timeout"), 0);
  setImmediate(() => console.log("immediate"));
});
```

```output
immediate
timeout
```

```notes
3 = "The callback runs in the poll phase."
5 = "The check phase comes next, so this wins."
```

## incident_tick.log

{{quiz:c3-incident-1}}

# Blocking the loop

- While your code runs, nothing else does.
- A timer is a minimum wait, not a promise of time.
- One slow handler delays every request.

## idea.md

```md
# Blocking the loop
- The loop can only pick the next callback when the stack is empty. A long loop, a huge `JSON.parse` or a `readFileSync` keeps it full.
- A delay given to `setTimeout` is the earliest moment, never a guarantee. A busy thread pushes it later.
- On a server, the price is paid by everyone: one slow request delays all the others, even a health check.
- Prefer the promise APIs, such as `readFile` from `node:fs/promises`, which wait outside your thread.
- Pure computation cannot be awaited away. Split it, or move it to a worker (master four).
- Compare with Rust: Tokio offers `spawn_blocking` for work that would stall its async tasks, as around Lambdaria's `crates/server/src/ws.rs`.
```

```notes
2 = "Full stack, frozen loop."
3 = "Minimum delay only."
4 = "One request can freeze the whole service."
5 = "Waiting outside the thread keeps the loop free."
```

## busy_loop.ts

```typescript
setTimeout(() => console.log("10 ms timer"), 10);
const start = Date.now();
while (Date.now() - start < 200) {
  // busy
}
setTimeout(() => console.log("0 ms timer set after the loop"), 0);
console.log("busy loop done");
```

```output
busy loop done
10 ms timer
0 ms timer set after the loop
```

```notes
3 = "200 ms of work, during which no callback runs."
7 = "Printed before the 10 ms timer, long overdue."
```

## trap_route.ts

{{quiz:c4-trap-1}}

## incident_body.log

{{quiz:c4-incident-1}}

# Extra: starving the loop

- Microtasks that queue microtasks never let a task run.
- `await` on a resolved value is still a microtask.
- `setImmediate` gives the loop a turn.

## idea.md

```md
# Extra: starving the loop
- The microtask queue is emptied completely before the loop moves on. A microtask that queues another keeps it full.
- A loop of `await` over values that are already ready has the same effect: each step is a microtask, so timers and I/O wait until the end.
- To let others in, continue the job in a task: `setImmediate(next)`, or `await setImmediate()` from `node:timers/promises`.
- The job takes a bit longer, and the server stays alive.
- See the Node.js docs, "Timers".
```

```notes
2 = "The queue never gets empty."
3 = "Promises alone do not yield."
4 = "A task lets the other phases run."
```

## starved.ts

```typescript
let done = 0;
setImmediate(() => console.log("other work ran at step", done));
function step(): void {
  done++;
  if (done < 100000) queueMicrotask(step);
}
step();
```

```output
other work ran at step 100000
```

```notes
2 = "Waiting for its turn."
5 = "Keeps the microtask queue full until the end."
```

## in_pieces.ts

```typescript
let done = 0;
setImmediate(() => console.log("other work ran at step", done));
function step(): void {
  done++;
  if (done < 100000) setImmediate(step);
}
step();
```

```output
other work ran at step 1
```

```notes
5 = "Each step is a task, so the others get in."
```
