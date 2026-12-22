+++
title = "HTTP with Node's core"
npc = "Master Caetano Soleira"
hello = [
  "Come in, the door is open. Every service starts with somebody listening on the inside.",
  "Today you raise a server with nothing but what Node ships, read what comes in and answer without leaving anyone waiting.",
]
after = "Well served. Limit what comes in, end every response and tell the truth in the status code."

[techniques.cap-the-request-body]
name = "Cap the request body"
desc = "A request body comes in chunks, as large as the client likes. Count the bytes while you read and answer 413 once it passes the limit."

[techniques.always-end-the-response]
name = "Always end the response"
desc = "Without `res.end`, the client waits until it gives up. Every path of the handler, the error path included, must finish the response."

[techniques.one-error-handler-with-real-status]
name = "One error handler, real status codes"
desc = "Keep the `catch` in one place and answer with the right code: 4xx when the request is wrong, 500 when the fault is yours, with no details leaked."
+++

# A server in a few lines

- `createServer` takes a function that runs on each request.
- `listen(0, "127.0.0.1")` asks for a free port on this machine only.
- `server.close` stops accepting connections.

## idea.md

```md
# A server in a few lines
- `node:http` ships with Node. `createServer(handler)` calls the handler with `req` (what arrived) and `res` (what you send back).
- `listen(0, "127.0.0.1")` lets the system pick a free port and accepts local connections only. `server.address()` tells which one.
- `res.end(text)` sends and finishes the response.
- `fetch`, also built in, plays the client.
- `server.close()` stops accepting new connections. Without it, the process stays up.
- Compare with Lambdaria's Axum routes in `crates/server/src/content/routes.rs`, and see the client in `tools/dev/chat-bot.mjs`.
- See the Node.js docs, "HTTP" and "Anatomy of an HTTP Transaction".
```

```notes
3 = "Port 0 avoids clashes between tests."
4 = "`end` sends and closes the response."
6 = "Closing lets the process exit."
```

## hello_server.ts

```typescript
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";

const server = createServer((req, res) => {
  res.end(`hello, ${req.method} ${req.url}`);
});
await new Promise<void>((ok) => server.listen(0, "127.0.0.1", ok));
const { port } = server.address() as AddressInfo;

const response = await fetch(`http://127.0.0.1:${port}/table`);
console.log(response.status, await response.text());
server.close();
```

```output
200 hello, GET /table
```

```notes
2 = "A type only: gone before it runs."
7 = "`listen` uses a callback; wrap it in a promise."
12 = "Without `close`, the program never ends."
```

# Bodies as streams

- The request body arrives in chunks.
- Count the bytes and set a limit.
- Past the limit: answer 413.

## idea.md

```md
# Bodies as streams
- `req` is a readable stream: the body arrives in chunks, and `for await` hands them over one by one.
- `res` is a writable stream: `res.write` sends a chunk and `res.end` finishes.
- The client decides the body size. With no limit, one request can take all the memory.
- Count the bytes and stop keeping them past the cap. Reading on and discarding leaves the connection in order.
- `JSON.parse` throws on bad text: treat that as the client's error.
- The `content-length` header helps to refuse early, but it may be missing or lie. When missing it is `undefined`, and `Number(undefined)` is `NaN`.
```

```notes
2 = "Each turn of the loop is one chunk."
4 = "The size comes from outside."
5 = "Keep only up to the cap."
7 = "A hint, not a guarantee."
```

## read_body.ts

```typescript
import { createServer, type IncomingMessage } from "node:http";
import type { AddressInfo } from "node:net";

const CAP = 64;
async function readBody(req: IncomingMessage): Promise<string | null> {
  const chunks: Buffer[] = [];
  let total = 0;
  for await (const chunk of req as AsyncIterable<Buffer>) {
    total += chunk.length;
    if (total <= CAP) chunks.push(chunk);
  }
  return total <= CAP ? Buffer.concat(chunks).toString() : null;
}

const server = createServer(async (req, res) => {
  const body = await readBody(req);
  if (body === null) res.statusCode = 413;
  res.end(body ?? "too large");
});
await new Promise<void>((ok) => server.listen(0, "127.0.0.1", ok));
const { port } = server.address() as AddressInfo;

for (const body of ["bread and coffee", "x".repeat(500)]) {
  const r = await fetch(`http://127.0.0.1:${port}`, { method: "POST", body });
  console.log(r.status, await r.text());
}
server.close();
```

```output
200 bread and coffee
413 too large
```

```notes
8 = "`req` is iterable: one chunk per turn."
10 = "Past the cap, nothing more is kept."
17 = "413: content too large."
```

## incident_memory.log

{{quiz:c2-incident-1}}

# Status, headers and routes by hand

- The status code says what happened.
- `Content-Type` says what the body is.
- Without a framework, routing is an `if`.

## idea.md

```md
# Status, headers and routes by hand
- 2xx worked, 4xx the request is wrong, 5xx the server failed.
- `res.writeHead(status, headers)` sends the status line and headers before the body.
- Once the body starts, the status cannot change.
- `Content-Type: application/json` tells the client how to read the body.
- An unknown route is 404. A wrong method on a known route is 405, with the `Allow` header. `Accept`, in turn, comes with the request and is about formats.
- Every path needs `res.end`, or the client is left waiting.
- See MDN, "HTTP response status codes".
```

```notes
3 = "Status first, body after."
6 = "404 and 405 say different things."
7 = "It holds for every `if`."
```

## routes.ts

```typescript
import { createServer, type ServerResponse } from "node:http";
import type { AddressInfo } from "node:net";

function send(res: ServerResponse, status: number, data: unknown): void {
  res.writeHead(status, { "content-type": "application/json" });
  res.end(JSON.stringify(data));
}
const server = createServer((req, res) => {
  if (req.url !== "/bells") return send(res, 404, { error: "not found" });
  if (req.method !== "GET") {
    res.setHeader("allow", "GET");
    return send(res, 405, { error: "method not allowed" });
  }
  send(res, 200, { bells: 3 });
});
await new Promise<void>((ok) => server.listen(0, "127.0.0.1", ok));
const { port } = server.address() as AddressInfo;

const cases = [["GET", "/bells"], ["DELETE", "/bells"], ["GET", "/none"]];
for (const [method, path] of cases) {
  const r = await fetch(`http://127.0.0.1:${port}${path}`, { method });
  console.log(r.status, r.headers.get("allow"), await r.text());
}
server.close();
```

```output
200 null {"bells":3}
405 GET {"error":"method not allowed"}
404 null {"error":"not found"}
```

```notes
5 = "Headers and status in one go."
9 = "`return` ensures one response per request."
11 = "405 tells what is accepted."
```

## trap_stock.ts

{{quiz:c3-trap-1}}

## incident_waiting.log

{{quiz:c3-incident-1}}

# What a framework adds

- A route table instead of `if`s.
- One place handles errors.
- Validation, serialization and tests come ready.

## idea.md

```md
# What a framework adds
- With a few routes, the `if` is enough. With dozens, each repeats body reading, validation, JSON and error handling.
- A route table plus a single `catch` is already the start of a framework.
- The `catch` tells a client error (4xx) from your own fault (500).
- The message of an internal error goes to the log, never to the client.
- A framework like Fastify brings routing, validation, serialization, an error handler and tests without opening a port.
- The next masters use those pieces.
```

```notes
3 = "Less repetition, less forgetting."
5 = "Internal details stay on the server."
```

## no_framework.ts

```typescript
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";

class RequestError extends Error {
  status = 400;
}
type Route = (query: URLSearchParams) => unknown;
const routes = new Map<string, Route>([
  ["GET /double", (query) => {
    const n = Number(query.get("n"));
    if (!Number.isInteger(n)) throw new RequestError("n must be an integer");
    return { double: n * 2 };
  }],
  ["GET /broken", () => JSON.parse("{")],
]);
const server = createServer((req, res) => {
  const url = new URL(req.url ?? "/", "http://local");
  try {
    const route = routes.get(`${req.method} ${url.pathname}`);
    if (!route) return res.writeHead(404).end("not found");
    res.end(JSON.stringify(route(url.searchParams)));
  } catch (e) {
    const theirs = e instanceof RequestError;
    res.writeHead(theirs ? e.status : 500).end(theirs ? e.message : "internal error");
  }
});
await new Promise<void>((ok) => server.listen(0, "127.0.0.1", ok));
const { port } = server.address() as AddressInfo;
for (const path of ["/double?n=21", "/double?n=hi", "/broken"]) {
  const r = await fetch(`http://127.0.0.1:${port}${path}`);
  console.log(r.status, await r.text());
}
server.close();
```

```output
200 {"double":42}
400 n must be an integer
500 internal error
```

```notes
14 = "A programming fault, simulated."
21 = "The route only returns data."
24 = "Only the client's error shows its message."
```

# Extra: keep-alive and closing

- Connections stay open for the next request.
- `close` waits for requests in progress.
- `closeAllConnections` cuts what is left.

## idea.md

```md
# Extra: keep-alive and closing
- In HTTP/1.1 the connection stays open after the response, for the next request to use. That is keep-alive.
- `server.close(cb)` stops accepting new connections, closes idle ones and calls `cb` only when the busy ones finish.
- A request that gets no response holds up the closing forever.
- `server.closeAllConnections()` drops them all, busy or not: the last resort, after a deadline.
- `server.closeIdleConnections()` closes only the idle ones.
- See the Node.js docs, "HTTP".
```

```notes
3 = "Busy ones hold up `close`."
5 = "It cuts midway: set a deadline first."
```

## closing.ts

```typescript
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";

const server = createServer((req, res) => {
  if (req.url === "/fast") res.end("done");
});
await new Promise<void>((ok) => server.listen(0, "127.0.0.1", ok));
const { port } = server.address() as AddressInfo;
console.log(await (await fetch(`http://127.0.0.1:${port}/fast`)).text());

const arrived = new Promise((ok) => server.once("request", ok));
const stuck = fetch(`http://127.0.0.1:${port}/stuck`).catch(() => "cut");
await arrived;
server.close(() => console.log("closed"));
setTimeout(() => {
  console.log("deadline hit");
  server.closeAllConnections();
}, 200);
console.log(await stuck);
```

```output
done
deadline hit
closed
cut
```

```notes
5 = "The `/stuck` route never answers."
14 = "`close` keeps waiting."
17 = "The deadline cuts what is left."
```

## incident_deploy.log

{{quiz:c5-incident-1}}
