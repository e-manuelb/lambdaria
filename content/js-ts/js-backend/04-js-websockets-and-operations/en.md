+++
title = "WebSockets and operations"
npc = "Master Silvana Farol"
hello = [
  "Come up. From the lighthouse we talk to many boats at once, and not all of them answer.",
  "Today the conversation stays open: you look after the slow ones, the silent ones, what goes into the logbook and when to close.",
]
after = "Lamp lit and logbook clean. Cut whoever falls behind, hide the secrets and drain before leaving."

[techniques.drop-clients-that-fall-behind]
name = "Drop clients that fall behind"
desc = "Before sending, check `bufferedAmount`. Whoever piled up too much is disconnected instead of swelling memory."

[techniques.drain-on-shutdown]
name = "Graceful shutdown drains"
desc = "On `SIGTERM`, stop accepting, wait for what is running, with a deadline, and close the pool last."

[techniques.redact-secrets-from-logs]
name = "Redact secrets from logs"
desc = "Configure `redact` for the fields holding passwords and tokens. The log says what happened without handing over the key."
+++

# A WebSocket server

- The connection stays open both ways.
- `ws` is the server, Node ships a client.
- Messages are usually JSON.

## idea.md

```md
# A WebSocket server
- `new WebSocketServer({ port: 0, host: "127.0.0.1" })` opens the server. `wss.address()` tells the port.
- The `connection` event hands over one socket per client.
- `ws.on("message", (data) => ...)` receives a `Buffer`, and `ws.send(text)` replies.
- The socket sends with `send`. It has no `write` as HTTP's `res` does.
- `new WebSocket(url)` is global in Node, with `onopen` and `onmessage`, as in the browser.
- Treat a message as untrusted input: `JSON.parse` can throw.
- See the `ws` README, "Usage examples".
- See `tools/dev/chat-bot.mjs`, a WebSocket client. Compare with `crates/server/src/ws.rs`, `room.rs` and `limit.rs`.
```

```notes
3 = "One socket per client."
7 = "It can throw."
```

## echo.ts

```typescript
import { WebSocketServer } from "ws";

const wss = new WebSocketServer({ port: 0, host: "127.0.0.1" });
wss.on("connection", (ws) => {
  ws.on("message", (data) => {
    const { name } = JSON.parse(String(data)) as { name: string };
    ws.send(JSON.stringify({ hello: name }));
  });
});
wss.on("listening", () => {
  const { port } = wss.address() as { port: number };
  const client = new WebSocket(`ws://127.0.0.1:${port}`);
  client.onopen = () => client.send(JSON.stringify({ name: "Nina" }));
  client.onmessage = (e) => {
    console.log(e.data);
    client.close();
    wss.close();
  };
});
```

```output
{"hello":"Nina"}
```

```notes
6 = "`data` is a `Buffer`."
12 = "Node's global client."
```

# Telling the room

- Send to whoever is open.
- `bufferedAmount` is what has not left yet.
- Drop whoever piles up.

## idea.md

```md
# Telling the room
- A room is a `Set` of sockets. Remove the socket on the `close` event.
- Send only if `ws.readyState === ws.OPEN`.
- `send` does not block: what the network did not take stays in process memory.
- `bufferedAmount` says how many bytes wait to leave on that socket.
- Above a limit, call `ws.terminate()`, which cuts with no goodbye.
- Whoever was dropped can reconnect and ask for the current state.
- See the `ws` README, "Usage examples".
```

```notes
4 = "A slow network turns into memory."
6 = "A hard cut."
```

## room.ts

```typescript
type Socket = {
  name: string;
  bufferedAmount: number;
  send(m: string): void;
  terminate(): void;
};
const LIMIT = 1_000;
const fake = (name: string, stuck: number): Socket => ({
  name,
  bufferedAmount: stuck,
  send: (m) => console.log(name, "gets", m),
  terminate: () => console.log(name, "cut"),
});
const room = new Set([fake("ana", 0), fake("beto", 5_000), fake("cida", 20)]);

function tell(m: string) {
  for (const s of room) {
    if (s.bufferedAmount > LIMIT) {
      s.terminate();
      room.delete(s);
    } else s.send(m);
  }
}
tell("high tide");
console.log(room.size);
```

```output
ana gets high tide
beto cut
cida gets high tide
2
```

```notes
7 = "The cap on stuck bytes."
19 = "Cut and take out of the room."
```

## incident_slow.log

{{quiz:c2-incident-1}}

# Who is gone

- A dead connection may not say so.
- Send `ping` and wait for `pong`.
- No answer, cut it.

## idea.md

```md
# Who is gone
- If the cable drops, the server may not get `close` for a long time.
- Every interval, mark the socket as silent and send `ws.ping()`.
- The client answers `pong` on its own, and the `pong` marks the socket alive.
- On the next round, whoever is still silent gets `terminate()`.
- When closing the server, stop the interval, or the process does not exit.
- See the `ws` README, "How to detect and close broken connections".
```

```notes
3 = "Mark, ask and wait."
6 = "The timer keeps the process up."
```

## heartbeat.ts

```typescript
import { WebSocketServer, WebSocket } from "ws";

const wss = new WebSocketServer({ port: 0, host: "127.0.0.1" });
const alive = new WeakSet<WebSocket>();
wss.on("connection", (ws) => {
  alive.add(ws);
  ws.on("pong", () => alive.add(ws));
  ws.on("close", () => console.log("closed, left", wss.clients.size));
});
const round = setInterval(() => {
  for (const ws of wss.clients) {
    if (!alive.has(ws)) {
      ws.terminate();
      clearInterval(round);
      wss.close();
      continue;
    }
    alive.delete(ws);
    ws.ping();
  }
}, 100);
wss.on("listening", () => {
  const { port } = wss.address() as { port: number };
  new WebSocket(`ws://127.0.0.1:${port}`, { autoPong: false });
});
```

```output
closed, left 0
```

```notes
12 = "Silent since the last round."
24 = "A client that does not answer."
```

## incident_ghost.log

{{quiz:c3-incident-1}}

# Logs and rate limits

- Fastify logs with `pino`.
- `redact` hides fields.
- A limit holds back excess.

## idea.md

```md
# Logs and rate limits
- `Fastify({ logger: true })` turns on `pino`: one JSON line per event.
- Use `req.log` so the line carries the request's `reqId`.
- `logger: { redact: [...] }` swaps the values of listed paths for `[Redacted]`.
- Headers such as `authorization` and `cookie` are secrets.
- `@fastify/rate-limit` takes `max` and `timeWindow` and answers 429 when exceeded.
- The default counter lives in the memory of a single process.
- See the Fastify docs, "Logging", and the `@fastify/rate-limit` README.
```

```notes
4 = "Path by path."
7 = "Each instance counts apart."
```

## logbook.ts

```typescript
import Fastify from "fastify";
import rateLimit from "@fastify/rate-limit";

const app = Fastify({
  logger: {
    level: "warn",
    base: null,
    timestamp: false,
    redact: ["headers.authorization"],
    stream: { write: (line: string) => process.stdout.write(line) },
  },
});
await app.register(rateLimit, { max: 2, timeWindow: "1 minute" });
app.get("/signal", async (req) => {
  req.log.warn({ headers: { authorization: req.headers.authorization } }, "request");
  return "ok";
});
for (let i = 0; i < 3; i++) {
  const r = await app.inject({ url: "/signal", headers: { authorization: "Bearer s3cr3t" } });
  console.log(r.statusCode);
}
```

```output
{"level":40,"reqId":"req-1","headers":{"authorization":"[Redacted]"},"msg":"request"}
200
{"level":40,"reqId":"req-2","headers":{"authorization":"[Redacted]"},"msg":"request"}
200
429
```

```notes
9 = "The token comes out masked."
13 = "Two per minute."
```

## trap_log.ts

{{quiz:c4-trap-1}}

# Extra: shutting down well

- `SIGTERM` asks you to leave.
- Stop accepting and drain.
- Close the database last.

## idea.md

```md
# Extra: shutting down well
- Orchestrators send `SIGTERM` and, after a deadline, kill the process.
- `process.once("SIGTERM", ...)` swaps the immediate exit for your own cleanup.
- `await app.close()` stops accepting and waits for requests in progress.
- A keep-alive connection that answered after `close` still holds the process: send `connection: close`.
- Close WebSocket sockets with a code, such as 1001, and then the database pool.
- Have a deadline of your own, shorter than the orchestrator's.
- See the Node.js docs, "Process".
```

```notes
3 = "Without this, the process dies at once."
6 = "Order: intake first, database after."
```

## clean_exit.ts

```typescript
import Fastify from "fastify";

const app = Fastify();
app.get("/slow", async () => {
  await new Promise((r) => setTimeout(r, 100));
  console.log("answering");
  return "delivered";
});
let closing = false;
app.addHook("onSend", async (_req, reply, body) => {
  if (closing) reply.header("connection", "close");
  return body;
});
app.addHook("onClose", async () => console.log("pool closed"));
process.once("SIGTERM", async () => {
  closing = true;
  console.log("leaving");
  await app.close();
  console.log("bye:", await request);
});
const url = await app.listen({ port: 0, host: "127.0.0.1" });
const request = fetch(`${url}/slow`).then((r) => r.text());
setTimeout(() => process.kill(process.pid, "SIGTERM"), 30);
await request;
```

```output
leaving
answering
pool closed
bye: delivered
```

```notes
11 = "Without this, keep-alive holds the exit."
14 = "Here `pool.end()` would go."
```

## incident_exit.log

{{quiz:c5-incident-1}}
