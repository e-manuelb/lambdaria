+++
title = "Memory and garbage collection"
npc = "Master Teodoro Balde"
hello = [
  "Mind the bucket. Everything you pour in stays until someone can no longer reach it.",
  "The collector sweeps for free, but it never guesses what you meant to throw away.",
]
after = "Light bucket. Put a limit on what grows, take back what you registered, tie extra data to its owner and close things yourself."

[techniques.cap-every-cache-size]
name = "Cap every cache"
desc = "A collection fed by outside input gets a maximum size and a rule for which entry leaves."

[techniques.release-listeners-and-timers]
name = "Remove what you register"
desc = "What subscribes to a longer-lived object, such as a listener or an interval, is removed when its owner ends."

[techniques.weakmap-for-object-metadata]
name = "Tie extra data to the object"
desc = "Data about an object goes in a `WeakMap` keyed by that object, so it can leave when the object does."

[techniques.dispose-explicitly-not-by-finalizer]
name = "Close it by hand"
desc = "Files, locks and buffered writes are released by an explicit step in your code. A finalizer is only a safety net."
+++

# The heap and its generations

- Objects live on the heap.
- What can be reached stays.
- Most objects die young.

## idea.md

```md
# The heap and its generations
- The heap is the memory where V8 puts objects, arrays, functions and most strings.
- The collector starts at the roots (the running code, module variables, the global object) and follows every reference. What it finds is kept.
- Whatever it cannot find may be freed, whatever its shape or size.
- New objects go to the young generation, a small space collected often and quickly.
- An object that survives a few of those collections is moved to the old generation, which is collected less often and costs more.
- Orinoco is the name of V8's collector work: much of it runs in parallel or alongside your program, to keep pauses short.
- See MDN, "Memory management".
```

```notes
2 = "Not the same place as local numbers in a running call."
3 = "Roots are the starting points."
5 = "Cheap to clean, because little survives."
6 = "Survivors are promoted."
```

## reach.ts

```typescript
type Node_ = { id: string; refs: Node_[] };
const node = (id: string): Node_ => ({ id, refs: [] });
const app = node("app");
const menu = node("menu");
const dish = node("dish");
const draft = node("draft");
app.refs.push(menu);
menu.refs.push(dish);
draft.refs.push(dish);

function reachable(roots: Node_[]): string[] {
  const seen = new Set<Node_>();
  const queue = [...roots];
  while (queue.length > 0) {
    const next = queue.pop()!;
    if (seen.has(next)) continue;
    seen.add(next);
    queue.push(...next.refs);
  }
  return [...seen].map((n) => n.id).sort();
}

console.log(reachable([app]));
menu.refs.length = 0;
console.log(reachable([app]));
console.log(reachable([app, draft]));
```

```output
[ 'app', 'dish', 'menu' ]
[ 'app', 'menu' ]
[ 'app', 'dish', 'draft', 'menu' ]
```

```notes
1 = "The type is erased. The objects and the walk are run-time."
17 = "A visited object is not walked twice."
23 = "`draft` points at `dish`, but nothing points at `draft`."
26 = "With `draft` as a root, `dish` is found again."
```

## generations.ts

```typescript
type Item = { name: string; age: number; needed: number };
const items: Item[] = [
  { name: "temp", age: 0, needed: 0 },
  { name: "reply", age: 0, needed: 1 },
  { name: "config", age: 0, needed: 9 },
];
let young = [...items];
const old: string[] = [];

for (let round = 1; round <= 3; round++) {
  young = young.filter((item) => item.needed >= round);
  for (const item of young) item.age += 1;
  old.push(...young.filter((i) => i.age === 2).map((i) => i.name));
  young = young.filter((i) => i.age < 2);
  console.log(round, young.map((i) => i.name), old);
}
```

```output
1 [ 'reply', 'config' ] []
2 [] [ 'config' ]
3 [] [ 'config' ]
```

```notes
1 = "A model in plain TypeScript, not V8 itself. `needed` is how long the program still uses it."
11 = "Dead objects simply are not carried over."
13 = "Two survivals and it is promoted."
```

# Common leaks

- A leak is data you no longer want but can still reach.
- Count what you keep.
- Remove what you register.

## idea.md

```md
# Common leaks
- A garbage-collected language still leaks: the collector only frees what is unreachable.
- A `Map` used as a cache grows with every new key unless something removes entries.
- A `Map` remembers insertion order, so its first key is its oldest entry.
- A closure keeps the variables it uses for as long as the function itself is kept.
- `emitter.on` stores your function inside the emitter. `emitter.off` takes out the function you pass, one copy per call.
- `setInterval` keeps its callback, and all it captured, until `clearInterval`.
- Watch counts, not megabytes: `map.size`, `listenerCount`, the number of active timers.
- Lambdaria's Rust does the same with its chat buckets in `crates/server/src/limit.rs`: a bucket that is full again is dropped.
```

```notes
3 = "Growth without an exit."
6 = "The emitter holds your function, and your function holds its data."
8 = "A number you can put in a test."
```

## bounded.ts

```typescript
class Recent<V> {
  private items = new Map<string, V>();
  private readonly limit: number;
  constructor(limit: number) {
    this.limit = limit;
  }
  set(key: string, value: V): void {
    this.items.delete(key);
    this.items.set(key, value);
    if (this.items.size > this.limit) {
      const oldest = this.items.keys().next().value!;
      this.items.delete(oldest);
    }
  }
  keys(): string[] {
    return [...this.items.keys()];
  }
}

const views = new Recent<number>(2);
views.set("home", 1);
views.set("help", 2);
views.set("home", 3);
views.set("cart", 4);
console.log(views.keys());
```

```output
[ 'home', 'cart' ]
```

```notes
3 = "A plain field: parameter properties are not erasable TypeScript."
8 = "Deleting first moves a known key to the end."
10 = "The cap."
11 = "First key, oldest entry."
```

## timers.ts

```typescript
const timers = () =>
  process.getActiveResourcesInfo().filter((r) => r === "Timeout").length;

function watch(name: string): () => void {
  const samples: string[] = [];
  const id = setInterval(() => samples.push(name), 1_000);
  return () => clearInterval(id);
}

console.log("before", timers());
const stopOne = watch("north");
const stopTwo = watch("south");
console.log("watching", timers());
stopOne();
console.log("one stopped", timers());
stopTwo();
console.log("all stopped", timers());
```

```output
before 0
watching 2
one stopped 1
all stopped 0
```

```notes
2 = "Counts the timers still alive."
6 = "The callback keeps `samples` alive."
7 = "Return the way to undo it."
```

## trap_board.ts

{{quiz:c2-trap-1}}

## incident_listeners.log

{{quiz:c2-incident-1}}

# Weak references and finalizers

- `WeakRef` does not keep its target.
- A finalizer may run late, or never.
- Cleanup is your job.

## idea.md

```md
# Weak references and finalizers
- `new WeakRef(object)` holds an object without keeping it alive. `deref()` returns it, or `undefined` once it was collected.
- A target stays for at least the rest of the current turn of the event loop, so a fresh `WeakRef` never vanishes under your feet.
- `FinalizationRegistry` calls you some time after a registered object is collected. It gives no date, and at exit it may not call at all.
- So a finalizer must not be the only thing that saves data or frees a lock.
- Release with `try` and `finally`, or declare the resource with `using`: its `[Symbol.dispose]()` method runs when the block ends.
- The examples force a collection with `--expose-gc` and `global.gc()`. That is a tool for demos, not for production code.
- A `WeakMap` files extra data under an object without keeping that object alive. Its keys must be objects.
- See MDN, "WeakRef" and "FinalizationRegistry".
```

```notes
3 = "Stable for the whole turn."
4 = "A courtesy call, not a promise."
6 = "Runs on every way out, errors too."
```

## weak_ref.ts

```typescript
import { setImmediate as nextTurn } from "node:timers/promises";

let report: { rows: number } | null = { rows: 40 };
const ref = new WeakRef(report);

global.gc!();
console.log("same turn:", ref.deref()?.rows);

report = null;
await nextTurn();
global.gc!();
console.log("later turn:", ref.deref());
```

```output
same turn: 40
later turn: undefined
```

```notes
4 = "Does not keep the object."
6 = "`--expose-gc` provides `gc`. The `!` is erased."
9 = "The last strong reference goes."
12 = "Nothing else reached it."
```

## dispose.ts

```typescript
const log: string[] = [];

class Journal {
  private lines: string[] = [];
  write(line: string): void {
    this.lines.push(line);
  }
  [Symbol.dispose](): void {
    log.push(`flushed ${this.lines.length}`);
  }
}

function save(fail: boolean): void {
  using journal = new Journal();
  journal.write("opened");
  if (fail) throw new Error("disk full");
  journal.write("closed");
}

save(false);
try {
  save(true);
} catch (error) {
  log.push((error as Error).message);
}
console.log(log);
```

```output
[ 'flushed 2', 'flushed 1', 'disk full' ]
```

```notes
8 = "Called by `using`, at the end of the block."
14 = "The release is tied to the scope, not to the collector."
16 = "Even this path flushes first."
24 = "`as Error` is a type only."
```

## incident_export.log

{{quiz:c3-incident-1}}

# Looking at the heap

- Count the live objects.
- Compare two moments.
- A bigger limit only buys time.

## idea.md

```md
# Looking at the heap
- A heap snapshot lists every live object and who references it. Chrome DevTools opens the file.
- Take one, let the program work, take another: what grew between them is the suspect.
- `v8.writeHeapSnapshot()` writes one from your code. It pauses the program, so use it with care.
- `--heapsnapshot-near-heap-limit=1` writes one when the heap is about to run out.
- `--max-old-space-size=N` sets the old generation's limit in megabytes. A higher limit gives more room, not less growth.
- When it is exhausted, Node stops with `JavaScript heap out of memory`. No `try` can catch that.
- `v8.queryObjects(Class, { format: "count" })` runs a full collection and counts the survivors. It is still experimental.
```

```notes
3 = "Two points make a trend."
5 = "A file for after the crash."
8 = "A count you can trust, for tests and debugging."
```

## census.ts

```typescript
import { queryObjects } from "node:v8";

class Ticket {
  readonly id: number;
  constructor(id: number) {
    this.id = id;
  }
}

const open = new Map<number, Ticket>();
const live = () => queryObjects(Ticket, { format: "count" });

for (let id = 1; id <= 6; id++) open.set(id, new Ticket(id));
new Ticket(99);
console.log("after opening:", live());

for (const id of [1, 2, 3, 4]) open.delete(id);
console.log("after closing:", live());
```

```output
after opening: 6
after closing: 2
```

```notes
11 = "Only survivors of a full collection count."
14 = "Nothing keeps this one, so it is not counted."
17 = "Removing from the map frees the ticket."
```

## trend.ts

```typescript
import { queryObjects } from "node:v8";

class Draft {}
const history: Draft[] = [];

function edit(): void {
  const draft = new Draft();
  history.push(draft);
}

for (let round = 1; round <= 3; round++) {
  for (let i = 0; i < 100; i++) edit();
  const live = queryObjects(Draft, { format: "count" });
  console.log("round", round, "live drafts", live);
}
```

```output
round 1 live drafts 100
round 2 live drafts 200
round 3 live drafts 300
```

```notes
8 = "Every edit is remembered forever."
13 = "A count that only climbs points at a leak."
```

## commands.sh

```bash
set -e
# a smaller heap, to make a leak fail sooner while testing
node --max-old-space-size=256 server.ts
# keep a snapshot when the heap is nearly full
node --heapsnapshot-near-heap-limit=1 server.ts
```

```notes
3 = "In megabytes."
5 = "One file, at most."
```

## incident_heap.log

{{quiz:c4-incident-1}}

# Extra: buffers and memory outside the heap

- A `Buffer`'s bytes live outside the V8 heap.
- The heap limit does not count them.
- A slice shares memory.

## idea.md

```md
# Extra: buffers and memory outside the heap
- A `Buffer` is a small object on the heap that points at bytes kept outside it.
- `process.memoryUsage()` reports them as `arrayBuffers` and `external`, apart from `heapUsed`.
- So a process can grow large while the heap looks calm, and `--max-old-space-size` does not limit those bytes.
- `buf.subarray(start, end)` makes no copy: it is a window over the same memory.
- While the window is alive, the whole memory behind it stays alive.
- `Buffer.from(window)` copies only the bytes in the window into new memory.
- See the Node.js docs, "Buffer".
```

```notes
3 = "Look at both numbers."
5 = "Fast, and easy to forget."
7 = "A copy lets the big one go."
```

## outside.ts

```typescript
const heapBefore = process.memoryUsage().heapUsed;
const outsideBefore = process.memoryUsage().arrayBuffers;

const frames = Buffer.alloc(20_000_000);

const after = process.memoryUsage();
console.log(after.arrayBuffers - outsideBefore >= frames.length);
console.log(after.heapUsed - heapBefore < 5_000_000);
```

```output
true
true
```

```notes
4 = "Twenty million bytes."
7 = "They show up outside the heap."
8 = "The heap barely moved. No measured number is printed."
```

## window.ts

```typescript
const upload = Buffer.alloc(1_000_000, "a");

const view = upload.subarray(0, 3);
const copy = Buffer.from(view);
upload[0] = "z".charCodeAt(0);

console.log(view.toString(), copy.toString());
console.log(view.buffer === upload.buffer, copy.buffer === upload.buffer);
```

```output
zaa aaa
true false
```

```notes
3 = "Same memory as `upload`."
4 = "New memory, three bytes of data."
7 = "The window sees the change. The copy does not."
```
