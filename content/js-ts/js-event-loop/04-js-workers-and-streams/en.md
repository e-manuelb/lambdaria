+++
title = "Workers and streams"
npc = "Master Barnaby Sluice"
hello = [
  "Welcome to the watermill. Heavy grain goes to the other wheel, and water flows only as fast as the channel takes it.",
  "Today you learn to hire a second wheel and to stop pouring when the channel is full.",
]
after = "Well ground. Send heavy work to a worker, move big buffers instead of copying them, and let a pipeline pace your streams."

[techniques.move-cpu-work-to-a-worker]
name = "Move CPU work to a worker"
desc = "Pure computation blocks the loop even inside an `async` function. Run it in a `Worker` from `node:worker_threads` and receive the result as a message."

[techniques.transfer-large-buffers-to-workers]
name = "Transfer large buffers"
desc = "`postMessage` copies by default. List an `ArrayBuffer` in the transfer list to move it without copying; the sender loses access to it."

[techniques.respect-backpressure-with-pipeline]
name = "Respect backpressure"
desc = "`write` returns `false` when the buffer is full. Wait for `drain`, or use `pipeline`, which paces the source and also closes streams on errors."
+++

# Workers

- A worker runs JavaScript on another thread.
- One file can be both sides, told apart by `isMainThread`.
- They talk only through messages.

## idea.md

```md
# Workers
- `new Worker(url)` from `node:worker_threads` starts another JavaScript engine instance with its own event loop and memory.
- `new URL(import.meta.url)` points at the current file, so one file holds both sides.
- `isMainThread` tells which side you are on. The worker gets input in `workerData`.
- `parentPort.postMessage(x)` sends a result back; the main thread listens for `message`.
- Workers suit CPU work. For waiting on I/O, async functions are enough.
- See the Node.js docs, "Worker threads".
```

```notes
2 = "Another engine, another heap."
3 = "The same file runs twice."
```

## sum_worker.ts

```typescript
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";

function sum(limit: number): number {
  let total = 0;
  for (let i = 1; i <= limit; i++) total += i;
  return total;
}
if (isMainThread) {
  const worker = new Worker(new URL(import.meta.url), { workerData: 1000000 });
  worker.on("message", (total) => console.log("sum", total));
  console.log("main stays free");
} else {
  parentPort!.postMessage(sum(workerData));
}
```

```output
main stays free
sum 500000500000
```

```notes
9 = "This file, started again as a worker."
11 = "Printed first: the sum runs elsewhere."
```

## in_order.ts

```typescript
import { once } from "node:events";
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";

async function run(word: string): Promise<string> {
  const worker = new Worker(new URL(import.meta.url), { workerData: word });
  const [reply] = await once(worker, "message");
  return reply;
}
if (isMainThread) {
  console.log(await Promise.all(["sail", "oar"].map(run)));
} else {
  parentPort!.postMessage(workerData.toUpperCase());
}
```

```output
[ 'SAIL', 'OAR' ]
```

```notes
10 = "The main thread prints, so the order is fixed."
```

## incident_hash.log

{{quiz:c1-incident-1}}

# Copy, transfer and share

- Messages are copied by default.
- A transfer moves a buffer without copying.
- `SharedArrayBuffer` is shared, and needs `Atomics`.

## idea.md

```md
# Copy, transfer and share
- `postMessage(data)` sends a structured clone: a copy. For a 500 MB buffer, the copy costs time and memory on the sending thread.
- `postMessage(data, [buffer])` transfers the `ArrayBuffer`. The sender's copy becomes detached, with `byteLength` zero.
- A `SharedArrayBuffer` is seen by both threads at once; nothing is copied.
- Plain reads and writes on shared memory can race. `Atomics.add` changes a number as one indivisible step.
- Prefer messages; share memory only when you must.
- See MDN, "SharedArrayBuffer" and "Atomics".
```

```notes
2 = "A copy, unless you say otherwise."
3 = "The sender gives it up."
5 = "No lost updates."
```

## transfer.ts

```typescript
import { MessageChannel } from "node:worker_threads";

const { port1, port2 } = new MessageChannel();
const copied = new ArrayBuffer(8);
const moved = new ArrayBuffer(8);
port1.postMessage(copied);
port1.postMessage(moved, [moved]);
console.log(copied.byteLength, moved.byteLength);
port2.close();
```

```output
8 0
```

```notes
7 = "The transfer list moves ownership."
8 = "The moved buffer is now empty."
```

## shared_counter.ts

```typescript
import { once } from "node:events";
import { Worker, isMainThread, workerData } from "node:worker_threads";

if (isMainThread) {
  const hits = new Int32Array(new SharedArrayBuffer(4));
  const workers = [1, 2].map(() => new Worker(new URL(import.meta.url), { workerData: hits }));
  await Promise.all(workers.map((w) => once(w, "exit")));
  console.log(Atomics.load(hits, 0));
} else {
  for (let i = 0; i < 100000; i++) Atomics.add(workerData, 0, 1);
}
```

```output
200000
```

```notes
5 = "Both workers see the same memory."
10 = "Atomic add loses no count."
```

## incident_copy.log

{{quiz:c2-incident-1}}

# Streams and backpressure

- Streams move data in chunks.
- `write` returns `false` when the buffer is full.
- Wait for `drain` before writing more.

## idea.md

```md
# Streams and backpressure
- A readable stream produces chunks, a writable consumes them, a transform does both.
- Each writable has a buffer limit, `highWaterMark`.
- `write(chunk)` returns `false` once the buffer reaches it. The chunk is still accepted.
- A producer that ignores `false` piles chunks in memory when the consumer is slow.
- After `false`, wait for the `drain` event, for example with `once` from `node:events`.
- See the Node.js docs, "Stream" and "Backpressuring in Streams".
```

```notes
4 = "A hint, not an error."
6 = "`drain` means there is room again."
```

## full_buffer.ts

```typescript
import { once } from "node:events";
import { Writable } from "node:stream";

const slow = new Writable({
  highWaterMark: 4,
  write(_chunk, _encoding, done) {
    setTimeout(done, 10);
  },
});
console.log(slow.write("ab"));
console.log(slow.write("cd"));
await once(slow, "drain");
console.log("drained", slow.writableLength);
```

```output
true
false
drained 0
```

```notes
5 = "Room for four bytes."
11 = "The second write reaches the limit."
12 = "Wait for space."
```

## trap_flood.ts

{{quiz:c3-trap-1}}

## incident_memory.log

{{quiz:c3-incident-1}}

# Pipeline and iteration

- `pipeline` connects streams and handles backpressure.
- It rejects and destroys everything on error.
- `for await` reads a stream chunk by chunk.

## idea.md

```md
# Pipeline and iteration
- `await pipeline(source, transform, sink)` from `node:stream/promises` moves data only as fast as the slowest step.
- If any step fails, the promise rejects and all the streams are destroyed, so no file handle stays open.
- `a.pipe(b)` paces the data too, but does not forward errors or clean up.
- A `Transform` changes each chunk in a `transform` method.
- A readable is also async iterable: `for await (const chunk of stream)`.
- See the Node.js docs, "Stream".
```

```notes
2 = "The slowest step sets the pace."
3 = "One failure cleans up all."
```

## shout.ts

```typescript
import { Readable, Transform, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";

const upper = new Transform({
  transform(chunk, _encoding, done) {
    done(null, chunk.toString().toUpperCase());
  },
});
const sink = new Writable({
  write(chunk, _encoding, done) {
    console.log(chunk.toString());
    done();
  },
});
await pipeline(Readable.from(["oak", "elm"]), upper, sink);
console.log("finished");
```

```output
OAK
ELM
finished
```

```notes
15 = "Source, transform, sink: in order."
```

## read_lines.ts

```typescript
import { Readable } from "node:stream";

let size = 0;
for await (const chunk of Readable.from(["ab", "cde"])) {
  console.log(chunk);
  size += chunk.length;
}
console.log("total", size);
```

```output
ab
cde
total 5
```

```notes
4 = "One chunk at a time, with no `drain` to manage."
```

# Extra: web streams and processes

- Node also has the web `ReadableStream`.
- A child process runs another program.
- A worker shares the process; a child does not.

## idea.md

```md
# Extra: web streams and processes
- Web streams (`ReadableStream`, `WritableStream`, `TransformStream`) are the browser standard, and Node has them as globals. `fetch` bodies are web streams.
- `for await` works on them too.
- `spawn` and `execFile` from `node:child_process` run another program with its own memory. Its crash does not take yours down. `exec` runs a shell line, so never put user text in it.
- Use a worker for your own JavaScript computation, and a child process for another tool or for isolation.
- In Lambdaria's `tools/worldmap/bake.mjs`, `spawn` starts a headless browser.
- See the Node.js docs, "Web Streams API" and "Child process".
```

```notes
2 = "The same idea, another standard."
4 = "Separate memory, separate crash."
```

## web_stream.ts

```typescript
const stream = new ReadableStream<string>({
  start(controller) {
    controller.enqueue("x");
    controller.enqueue("y");
    controller.close();
  },
});
for await (const part of stream) console.log(part);
```

```output
x
y
```

```notes
8 = "Web streams iterate too."
```
