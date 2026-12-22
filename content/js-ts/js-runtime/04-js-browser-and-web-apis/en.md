+++
title = "The browser and the shared Web APIs"
npc = "Master Celeste Vidraça"
hello = [
  "Two windows onto one language: the browser paints a page, Node answers a socket.",
  "Today you learn which tools live on both sides of the glass, and which only on one.",
]
after = "Clear glass. Ask which runtime you are in before you call an API, and keep slow work away from the single thread."

[techniques.check-which-runtime-has-the-api]
name = "Check which runtime has the API"
desc = "`window` and `document` belong to the browser. Code that also runs on a server must not touch them while loading."

[techniques.delegate-events-to-a-parent]
name = "Delegate events to a parent"
desc = "One listener on a container handles its children, present and future, by looking at where the event started."

[techniques.use-the-async-api-for-slow-work]
name = "Use the async API for slow work"
desc = "A call ending in `Sync` holds the only JavaScript thread. The promise or callback form lets other work run meanwhile."
+++

# The browser's loop and the screen

- One thread runs scripts and paints.
- Tasks, then microtasks, then a frame.
- Long work freezes the page.

## idea.md

```md
# The browser's loop and the screen
- A page's JavaScript runs on one thread, the same one that handles clicks and draws the screen.
- The loop takes a task (a click, a timer), runs it to the end, then empties the microtask queue (promise reactions).
- Between tasks the browser may render: recalculate styles, compute layout (positions and sizes), then paint pixels.
- `requestAnimationFrame(fn)` asks for `fn` to run right before the next frame is drawn, so it suits animation.
- A task that takes too long delays both clicks and frames. Split it, or move it to a Web Worker.
- A microtask that keeps queuing microtasks never lets the loop reach rendering.
- These examples need a page, so they are not run here. See MDN, "Window: requestAnimationFrame() method".
```

```notes
2 = "Only one thread."
4 = "Layout before paint."
```

## frame.js

```javascript
const box = document.querySelector("#box");
let x = 0;

function step() {
  x += 4;
  box.style.transform = `translateX(${x}px)`;
  if (x < 200) requestAnimationFrame(step);
}

requestAnimationFrame(step);
```

```notes
7 = "Ask for the next frame."
```

## slices.js

```javascript
const rows = loadRows();

function paintSlice(from) {
  const end = Math.min(from + 500, rows.length);
  for (let i = from; i < end; i++) paintRow(rows[i]);
  if (end < rows.length) setTimeout(() => paintSlice(end), 0);
}

paintSlice(0);
```

```notes
7 = "Yield between slices."
```

# The DOM and events

- The page is a tree of nodes.
- Events travel up it.
- One parent can serve many children.

## idea.md

```md
# The DOM and events
- The DOM is the browser's tree of objects built from the HTML. Scripts read and change it.
- `document.querySelector(css)` finds the first matching element. `createElement` and `append` add new ones.
- `addEventListener(type, handler)` registers a function for an event, without replacing others.
- Most events bubble: after the target, they visit its parent, then the grandparent, up to the document.
- `event.target` is where it started. `event.currentTarget` is the element whose listener is running.
- `closest(css)` climbs from an element to the nearest ancestor that matches, itself included.
- `preventDefault()` cancels the browser's own action, such as sending a form. It does not stop bubbling.
- `textContent` inserts text as text. `innerHTML` parses it as markup, which is unsafe with user input.
```

```notes
5 = "They travel upward."
9 = "Never for user text."
```

## build.js

```javascript
const list = document.querySelector("#tasks");

for (const title of ["water plants", "feed cat"]) {
  const item = document.createElement("li");
  item.textContent = title;
  item.dataset.title = title;
  list.append(item);
}
```

```notes
6 = "Text, not markup."
```

## delegate.js

```javascript
const list = document.querySelector("#tasks");

list.addEventListener("click", (event) => {
  const item = event.target.closest("li");
  if (item === null || !list.contains(item)) return;
  item.classList.toggle("done");
  console.log("toggled", item.dataset.title);
});
```

```notes
3 = "A single listener."
4 = "Climb to the item."
```

## form.js

```javascript
const form = document.querySelector("#signup");

form.addEventListener("submit", (event) => {
  event.preventDefault();
  const data = new FormData(form);
  console.log("name:", data.get("name"));
});

form.addEventListener("input", () => {
  form.querySelector("button").disabled = false;
});
```

```notes
4 = "No page reload."
```

## trap_menu.js

{{quiz:c2-trap-1}}

# Web APIs that Node shares

- `URL`, `fetch` and streams work in Node.
- Events and copies too.
- The same names, no import.

## idea.md

```md
# Web APIs that Node shares
- Node offers many browser APIs as globals, so one module can often run on both sides.
- `URL` parses an address. Its `searchParams` reads and writes the query, encoding values for you.
- `TextEncoder` turns a string into UTF-8 bytes, and `TextDecoder` turns bytes back.
- `structuredClone(value)` makes a deep copy that keeps `Set`, `Map` and `Date`. Functions cannot be copied.
- `EventTarget` gives any object `addEventListener` and `dispatchEvent`. Dispatch calls the listeners at once.
- `fetch` resolves as soon as the response headers arrive. A 404 is still a resolved response: check `ok`.
- A response `body` is a web stream. `pipeThrough` sends it through a transform, and `for await` reads it.
- See MDN, "structuredClone", and the Node.js docs, "Globals".
```

```notes
4 = "Bytes, not characters."
7 = "Check the status yourself."
```

## address.ts

```typescript
const url = new URL("/search?q=green tea&page=2", "http://shop.test");

console.log(url.pathname);
console.log(url.searchParams.get("q"));
console.log(url.search);
url.searchParams.set("page", "3");
console.log(url.href);

const bytes = new TextEncoder().encode("né");
console.log(bytes.length);
console.log(new TextDecoder().decode(bytes));
```

```output
/search
green tea
?q=green%20tea&page=2
http://shop.test/search?q=green+tea&page=3
3
né
```

```notes
7 = "Only this part changes."
11 = "Two bytes for the accented letter."
```

## copy.ts

```typescript
const order = { id: 7, items: new Set(["tea"]), at: new Date(0) };
const twin = structuredClone(order);
twin.items.add("jam");
console.log(order.items.size, twin.items.size);
console.log(twin.at instanceof Date);

const shop = new EventTarget();
shop.addEventListener("sold", (event) => {
  console.log("sold", (event as CustomEvent<string>).detail);
});
shop.dispatchEvent(new CustomEvent("sold", { detail: "tea" }));
console.log("after dispatch");
```

```output
1 2
true
sold tea
after dispatch
```

```notes
2 = "A deep copy."
12 = "Listeners already ran."
```

## loopback.ts

```typescript
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";

const server = createServer((_req, res) => {
  res.end("first line\nsecond line\n");
});
await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
const { port } = server.address() as AddressInfo;

const response = await fetch(`http://127.0.0.1:${port}/`);
console.log(response.status, response.ok);
let text = "";
const decoder = new TextDecoderStream();
for await (const chunk of response.body!.pipeThrough(decoder)) {
  text += chunk;
}
console.log(text.trim().split("\n").length);
server.close();
```

```output
200 true
2
```

```notes
7 = "Any free port, this machine only."
15 = "Bytes become text."
```

## pipe.ts

```typescript
const source = new ReadableStream<string>({
  start(controller) {
    controller.enqueue("tea");
    controller.enqueue("jam");
    controller.close();
  },
});
const shout = new TransformStream<string, string>({
  transform(word, controller) {
    controller.enqueue(word.toUpperCase());
  },
});

for await (const word of source.pipeThrough(shout)) {
  console.log(word);
}
```

```output
TEA
JAM
```

```notes
12 = "One word in, one word out."
```

## incident_copy.log

{{quiz:c3-incident-1}}

# The thread pool

- Some slow work leaves the main thread.
- Sync calls do not.
- The pool has four threads by default.

## idea.md

```md
# The thread pool
- Node runs your JavaScript on one thread. A library called libuv runs the event loop around it.
- Some work goes to a small pool of extra threads: file reads and writes, `dns.lookup`, and heavy `crypto` calls such as `pbkdf2`.
- Network sockets do not use the pool: the operating system tells the loop when data is ready.
- The pool has 4 threads by default. `UV_THREADPOOL_SIZE` changes that and is read at startup.
- With the pool full, the next job waits in line, even if it is a tiny file read.
- A `Sync` function, such as `readFileSync`, does the work on the main thread. Nothing else runs until it returns.
- Sync calls are fine in a startup script or a command line tool, not while serving requests.
- See the Node.js docs, "Don't Block the Event Loop (or the Worker Pool)".
```

```notes
3 = "Off the main thread."
6 = "A queue can form."
7 = "Holds everything."
```

## blocking.ts

```typescript
import { pbkdf2Sync } from "node:crypto";

setImmediate(() => console.log("next request"));

const key = pbkdf2Sync("secret", "salt", 200_000, 32, "sha256");
console.log("key ready", key.length);
```

```output
key ready 32
next request
```

```notes
5 = "The thread stays busy here."
```

## pooled.ts

```typescript
import { pbkdf2 } from "node:crypto";

pbkdf2("secret", "salt", 200_000, 32, "sha256", (error, key) => {
  if (error !== null) throw error;
  console.log("key ready", key.length);
});
setImmediate(() => console.log("next request"));
console.log("registered");
```

```output
registered
next request
key ready 32
```

```notes
3 = "Runs in the pool."
7 = "Gets its turn first."
```

## files.ts

```typescript
import { readFileSync } from "node:fs";
import { readFile, writeFile } from "node:fs/promises";

await writeFile("menu.txt", "tea\njam\n");

setImmediate(() => console.log("timers may run"));
const now = readFileSync("menu.txt", "utf8");
console.log("sync read", now.length);

const later = readFile("menu.txt", "utf8");
console.log("asked");
console.log("async read", (await later).length);
```

```output
sync read 8
asked
timers may run
async read 8
```

```notes
7 = "Blocks until read."
10 = "Returns a promise at once."
```

## incident_health.log

{{quiz:c4-incident-1}}

# Extra: what runs where

- Browser, Node, edge.
- Not every global is everywhere.
- Read the compatibility table.

## idea.md

```md
# Extra: what runs where
- The language (arrays, promises, classes) is the same everywhere. The globals around it depend on the host.
- Only in a browser page: `window`, `document` and the DOM.
- Only in Node and similar servers: `process`, `Buffer` and `node:` modules such as `node:fs`.
- In both: `URL`, `fetch`, `structuredClone`, `AbortController`, `TextEncoder` and web streams.
- Edge runtimes run close to users with a smaller set, often without a file system.
- Web Workers have their own thread and no DOM.
- To check an API, read the compatibility table on its MDN page, or the Node.js docs, "Globals".
- `typeof name` is safe for a global that does not exist, while reading the name throws.
- Lambdaria's design prototypes in `docs/superpowers/specs/assets/`, such as `top-down-village.html`, are browser JavaScript drawing on a canvas. The Rust client reimplements them.
```

```notes
3 = "Page only."
9 = "The safe question."
```

## where.ts

```typescript
console.log("window:", typeof window);
console.log("document:", typeof document);
console.log("fetch:", typeof fetch);
console.log("process:", typeof process);
console.log("URL:", typeof URL);
```

```output
window: undefined
document: undefined
fetch: function
process: object
URL: function
```

```notes
1 = "No error, just a string."
```

## detect.ts

```typescript
function storageKind(): string {
  const scope = globalThis as { document?: unknown };
  return scope.document === undefined ? "file" : "browser storage";
}

console.log(storageKind());
```

```output
file
```

```notes
2 = "Ask at call time."
```

## commands.sh

```bash
set -e
# the Web APIs that are globals in this Node
node -e "console.log(typeof fetch, typeof document)"
# four pool threads by default; the variable must be set before start
UV_THREADPOOL_SIZE=8 node server.js
```

## incident_server.log

{{quiz:c5-incident-1}}

## trap_prices.ts

{{quiz:c5-trap-1}}
