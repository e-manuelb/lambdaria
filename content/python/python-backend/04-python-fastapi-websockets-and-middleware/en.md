+++
title = "WebSockets and Middleware"
npc = "Master Cordelia Wirewood"
hello = [
  "Quiet, please. Every wire in this hall stays open until someone hangs up, and I keep track of each one. A forgotten wire is a leak, and a leak does not announce itself.",
  "Today you build the live side of a service: sockets that talk both ways, rooms that clean up after themselves, middleware that never writes a secret to a log, and a limit for those who talk too much.",
]
after = "Well wired. Take every socket out of the room when it leaves, keep secrets out of the logs, and let a token bucket slow the ones who shout."

[techniques.remove-socket-on-disconnect]
name = "Remove the socket on disconnect"
desc = "Add the socket to the room after `accept` and take it out in a `finally` block, so a disconnect or an error always removes it. A socket left in the set leaks memory and breaks the next broadcast."

[techniques.no-secrets-in-request-logs]
name = "No secrets in request logs"
desc = "Log the method, path, status and a request id, and redact `Authorization`, cookies and API keys by name. A log line is copied, searched and kept for months, so a token written there is a leaked token."

[techniques.token-bucket-rate-limit]
name = "Token bucket rate limit"
desc = "Keep a bucket of tokens that refills over time. Each request takes one, and an empty bucket answers 429. Pass the clock in, so a test can move time without sleeping."

+++

# A WebSocket endpoint, tested in-process

- `@app.websocket` turns a function into a socket endpoint.
- `accept`, `receive` and `send` move messages both ways.
- `TestClient` opens a socket in the same process.

## ideia.md

```md
# A WebSocket endpoint
- `@app.websocket("/path")` registers a function that receives a `WebSocket`. Nothing flows until you call `await ws.accept()`.
- `receive_text`, `receive_json`, `send_text` and `send_json` move one message per call. The connection stays open until someone closes it.
- When the client leaves, the next `receive` raises `WebSocketDisconnect`, and its `code` says why. 1000 is a normal close.
- `await ws.close(code=..., reason=...)` ends the connection from the server. Codes from 4000 up are yours to define.
- `client.websocket_connect("/path")` opens a socket in the same process, with no server and no port. Use it in a `with` block.
```

```notes
2 = "Nothing flows before accept."
3 = "One message per call, in order."
4 = "A leaving client becomes an exception."
5 = "The server can close and say why."
6 = "A with block, like a file."
```

## echo.py

```python
from fastapi import FastAPI, WebSocket
from fastapi.testclient import TestClient

app = FastAPI()


@app.websocket("/echo")
async def echo(ws: WebSocket) -> None:
    await ws.accept()
    text = await ws.receive_text()
    await ws.send_text(f"you said: {text}")
    data = await ws.receive_json()
    await ws.send_json({"got": data, "keys": sorted(data)})


client = TestClient(app)
with client.websocket_connect("/echo") as ws:
    ws.send_text("hello")
    print(ws.receive_text())
    ws.send_json({"hero": "ana", "level": 7})
    print(ws.receive_json())
```

```output
you said: hello
{'got': {'hero': 'ana', 'level': 7}, 'keys': ['hero', 'level']}
```

```notes
9 = "The handshake: the client waits for it."
10 = "Waits for one text message."
13 = "A dict goes out as JSON."
17 = "The with block opens and closes the socket."
18 = "The client has the same verbs."
```

## disconnect.py

```python
from fastapi import FastAPI, WebSocket, WebSocketDisconnect
from fastapi.testclient import TestClient

app = FastAPI()
events: list[str] = []


@app.websocket("/listen")
async def listen(ws: WebSocket) -> None:
    await ws.accept()
    try:
        while True:
            text = await ws.receive_text()
            events.append(f"got {text}")
    except WebSocketDisconnect as exc:
        events.append(f"left with code {exc.code}")


@app.websocket("/vip")
async def vip(ws: WebSocket) -> None:
    await ws.accept()
    await ws.send_text("welcome")
    await ws.close(code=4001, reason="vip only")


client = TestClient(app)
with client.websocket_connect("/listen") as ws:
    ws.send_text("a")
    ws.send_text("b")
print(events)

with client.websocket_connect("/vip") as ws:
    print(ws.receive_text())
    try:
        ws.receive_text()
    except WebSocketDisconnect as exc:
        print(exc.code, exc.reason)
```

```output
['got a', 'got b', 'left with code 1000']
welcome
4001 vip only
```

```notes
12 = "Loops until the client leaves."
15 = "A leaving client ends the wait with an exception."
16 = "Code 1000 is a normal close."
23 = "The server closes with its own code."
30 = "Both messages and the close were seen by now."
37 = "The client sees the code and the reason."
```


# Rooms and disconnects

- A room is a set of sockets.
- Broadcast sends to each one.
- `finally` removes the socket, always.

## ideia.md

```md
# Rooms and disconnects
- A room is a set of sockets. Add the socket after `accept`, then loop on `receive_text` while the client stays.
- To broadcast, send to each socket in turn. Loop over `list(room)`, because a handler can change the set meanwhile.
- Remove the socket in `finally`. A normal close raises `WebSocketDisconnect`, but a crash or a failed send leaves the same mess.
- A socket left in the set after its client went away is a leak: memory grows and the next send to it fails.
- `ws.client_state` tells whether a socket is still `CONNECTED` or already `DISCONNECTED`.
```

```notes
2 = "The room is only a set."
3 = "A copy: the set may change during the loop."
4 = "Always, even after a crash."
5 = "A leak that nobody sees."
6 = "The state a leftover socket reports."
```

## room.py

```python
from fastapi import FastAPI, WebSocket, WebSocketDisconnect
from fastapi.testclient import TestClient

app = FastAPI()


class Room:
    def __init__(self) -> None:
        self.sockets: set[WebSocket] = set()

    async def broadcast(self, text: str) -> None:
        for ws in list(self.sockets):
            await ws.send_text(text)


room = Room()


@app.websocket("/room/{name}")
async def join(ws: WebSocket, name: str) -> None:
    await ws.accept()
    room.sockets.add(ws)
    await room.broadcast(f"{name} joined")
    try:
        while True:
            text = await ws.receive_text()
            await room.broadcast(f"{name}: {text}")
    except WebSocketDisconnect:
        pass
    finally:
        room.sockets.discard(ws)


client = TestClient(app)
with client.websocket_connect("/room/ana") as ana:
    print(ana.receive_text())
    with client.websocket_connect("/room/bruno") as bruno:
        print(ana.receive_text())
        print(bruno.receive_text())
        bruno.send_text("hi all")
        print(ana.receive_text())
        print(bruno.receive_text())
        print(len(room.sockets))
    print(len(room.sockets))
print(len(room.sockets))
```

```output
ana joined
bruno joined
bruno joined
bruno: hi all
bruno: hi all
2
1
0
```

```notes
9 = "The room is only a set."
12 = "A copy, so the set can change meanwhile."
22 = "Join after accept."
31 = "Out of the room whatever happened."
43 = "Both are inside."
44 = "Bruno's handler already ended."
45 = "Ana left too: the room is empty."
```

## leak.py

```python
from fastapi import FastAPI, WebSocket, WebSocketDisconnect
from fastapi.testclient import TestClient

app = FastAPI()
leaky: set[WebSocket] = set()
clean: set[WebSocket] = set()


@app.websocket("/leaky")
async def leaky_route(ws: WebSocket) -> None:
    await ws.accept()
    leaky.add(ws)
    try:
        await ws.receive_text()
    except WebSocketDisconnect:
        pass


@app.websocket("/clean")
async def clean_route(ws: WebSocket) -> None:
    await ws.accept()
    clean.add(ws)
    try:
        await ws.receive_text()
    except WebSocketDisconnect:
        pass
    finally:
        clean.discard(ws)


client = TestClient(app)
for _ in range(3):
    with client.websocket_connect("/leaky"):
        pass
    with client.websocket_connect("/clean"):
        pass
print(len(leaky), len(clean))
print(sorted({ws.client_state.name for ws in leaky}))
```

```output
3 0
['DISCONNECTED']
```

```notes
12 = "Added and never removed."
28 = "Removed even on an error."
37 = "Three dead sockets stay in the first set."
38 = "They still say disconnected."
```

## dead_sockets_incident.log

{{quiz:c2-incident-1}}


# Middleware: request ids and safe logs

- `@app.middleware` wraps every request.
- A request id ties the lines together.
- Redact secrets by name.

## ideia.md

```md
# Middleware: request ids and safe logs
- `@app.middleware("http")` wraps each request. Code before `await call_next(request)` sees the request, code after it sees the response.
- A request id ties together the lines of one request. Reuse the incoming `x-request-id` header when the caller sent one, otherwise make a new id.
- Store it in `request.state` for the route, and in a response header for the client.
- A log line is copied, searched and kept for months. Log the method, path, status and the id.
- Never log `Authorization`, cookies or API keys, and never dump every header. Redact by name, from a set you control.
```

```notes
2 = "Before and after the route."
3 = "Reuse the caller's id or make one."
4 = "The route reads it from here."
5 = "Months of copies: log little."
6 = "Redact by name, from your own set."
```

## request_id.py

```python
import itertools

from fastapi import FastAPI, Request
from fastapi.testclient import TestClient

app = FastAPI()
counter = itertools.count(1)


@app.middleware("http")
async def add_request_id(request: Request, call_next):
    request_id = request.headers.get("x-request-id") or f"req-{next(counter)}"
    request.state.request_id = request_id
    response = await call_next(request)
    response.headers["x-request-id"] = request_id
    return response


@app.get("/ping")
def ping(request: Request) -> dict[str, str]:
    return {"id": request.state.request_id}


client = TestClient(app)
first = client.get("/ping")
print(first.headers["x-request-id"], first.json())
second = client.get("/ping")
print(second.headers["x-request-id"], second.json())
traced = client.get("/ping", headers={"x-request-id": "from-gateway-7"})
print(traced.headers["x-request-id"], traced.json())
```

```output
req-1 {'id': 'req-1'}
req-2 {'id': 'req-2'}
from-gateway-7 {'id': 'from-gateway-7'}
```

```notes
12 = "Reuse the caller's id or make one."
13 = "The route reads it from here."
14 = "The route runs inside this call."
15 = "The client gets the id back."
```

## safe_log.py

```python
import logging

from fastapi import FastAPI, Request
from fastapi.testclient import TestClient

lines: list[str] = []


class ListHandler(logging.Handler):
    def emit(self, record: logging.LogRecord) -> None:
        lines.append(record.getMessage())


log = logging.getLogger("access")
log.addHandler(ListHandler())
log.setLevel(logging.INFO)

SECRET_HEADERS = {"authorization", "cookie", "x-api-key"}


def safe_headers(request: Request) -> dict[str, str]:
    return {
        name: "[redacted]" if name in SECRET_HEADERS else value
        for name, value in sorted(request.headers.items())
        if name in SECRET_HEADERS or name.startswith("x-")
    }


app = FastAPI()


@app.middleware("http")
async def access_log(request: Request, call_next):
    response = await call_next(request)
    log.info("%s %s %s %s", request.method, request.url.path, response.status_code, safe_headers(request))
    return response


@app.get("/me")
def me() -> dict[str, str]:
    return {"name": "ana"}


client = TestClient(app)
client.get("/me", headers={"authorization": "Bearer abc123", "x-trace": "t-1"})
print(lines[0])
```

```output
GET /me 200 {'authorization': '[redacted]', 'x-trace': 't-1'}
```

```notes
18 = "Lowercase names, as Starlette gives them."
23 = "The secret value never reaches the log."
25 = "Only these headers are listed at all."
35 = "One line per request, after the response."
```

## authorization_log_trap.py

{{quiz:c3-trap-1}}

## token_in_log_incident.log

{{quiz:c3-incident-1}}


# A rate limit and message size

- A token bucket refills over time.
- An empty bucket answers 429.
- Close a socket that sends too much.

## ideia.md

```md
# A rate limit and message size
- A token bucket holds up to `capacity` tokens and refills at a steady rate. Each request takes one token, and with none left the answer is 429.
- A full bucket allows a burst, and the refill rate sets the long-run speed.
- Take the clock as a parameter. A test moves a fake clock and checks the result, with no `sleep`.
- A dependency in `dependencies=[Depends(limit)]` runs before the route and raises `HTTPException(429)` when the bucket is empty.
- On a WebSocket, check the size of each message and close with code 1009 before using it.
```

```notes
2 = "A burst is allowed, then the rate rules."
3 = "A full bucket is a burst."
4 = "A fake clock keeps tests fast."
5 = "Runs before the route."
6 = "1009 means message too big."
```

## bucket.py

```python
from collections.abc import Callable

from fastapi import Depends, FastAPI, HTTPException
from fastapi.testclient import TestClient


class TokenBucket:
    def __init__(self, capacity: int, per_second: float, clock: Callable[[], float]) -> None:
        self.capacity = capacity
        self.per_second = per_second
        self.clock = clock
        self.tokens = float(capacity)
        self.last = clock()

    def take(self) -> bool:
        now = self.clock()
        self.tokens = min(self.capacity, self.tokens + (now - self.last) * self.per_second)
        self.last = now
        if self.tokens >= 1:
            self.tokens -= 1
            return True
        return False


now = [0.0]
bucket = TokenBucket(capacity=3, per_second=1.0, clock=lambda: now[0])


def limit() -> None:
    if not bucket.take():
        raise HTTPException(status_code=429, detail="slow down")


app = FastAPI()


@app.get("/roll", dependencies=[Depends(limit)])
def roll() -> dict[str, str]:
    return {"result": "ok"}


client = TestClient(app)
print([client.get("/roll").status_code for _ in range(5)])
now[0] = 2.0
print([client.get("/roll").status_code for _ in range(3)])
now[0] = 100.0
print([client.get("/roll").status_code for _ in range(4)])
```

```output
[200, 200, 200, 429, 429]
[200, 200, 429]
[200, 200, 200, 429]
```

```notes
12 = "Starts full: a burst is allowed."
17 = "Refill by elapsed time, never past capacity."
19 = "A whole token is needed."
26 = "The clock is injected: a fake one here."
31 = "Empty bucket, so 429."
37 = "The check runs before the route."
44 = "Two seconds later, two tokens are back."
46 = "A long wait refills to capacity, not beyond."
```

## size_limit.py

```python
from fastapi import FastAPI, WebSocket
from fastapi.testclient import TestClient
from starlette.websockets import WebSocketDisconnect

MAX_CHARS = 20

app = FastAPI()


@app.websocket("/chat")
async def chat(ws: WebSocket) -> None:
    await ws.accept()
    while True:
        text = await ws.receive_text()
        if len(text) > MAX_CHARS:
            await ws.close(code=1009, reason="message too big")
            return
        await ws.send_text(f"ok {len(text)}")


client = TestClient(app)
with client.websocket_connect("/chat") as ws:
    ws.send_text("short")
    print(ws.receive_text())
    ws.send_text("x" * MAX_CHARS)
    print(ws.receive_text())
    ws.send_text("x" * (MAX_CHARS + 1))
    try:
        ws.receive_text()
    except WebSocketDisconnect as exc:
        print(exc.code, exc.reason)
```

```output
ok 5
ok 20
1009 message too big
```

```notes
15 = "Checked before the message is used."
16 = "1009 means message too big."
25 = "Exactly at the limit still passes."
```

## flood_incident.log

{{quiz:c4-incident-1}}


# Extra: lifespan and slow clients

- `lifespan` runs code at startup and shutdown.
- `with TestClient` starts it.
- One slow socket can stall a broadcast.

## ideia.md

```md
# Extra: lifespan and slow clients
- `FastAPI(lifespan=...)` takes an async context manager: code before `yield` runs at startup, code after it at shutdown.
- `with TestClient(app) as client:` runs the lifespan. Without the `with`, it does not run.
- At shutdown, close the sockets still open with code 1001 ("going away"), so clients know to reconnect.
- Sending to sockets one after another lets one slow client hold up the whole broadcast.
- Send to all at once with `asyncio.gather`, put a timeout on each send with `asyncio.wait_for`, and drop the sockets that time out.
```

```notes
2 = "Before yield is startup, after it is shutdown."
3 = "Only the with block runs it."
4 = "1001 tells clients the server is leaving."
5 = "Each send waits for the previous one."
6 = "Slow sockets are dropped, not waited for."
```

## lifespan.py

```python
from contextlib import asynccontextmanager

from fastapi import FastAPI, WebSocket
from fastapi.testclient import TestClient
from starlette.websockets import WebSocketDisconnect

events: list[str] = []


@asynccontextmanager
async def lifespan(app: FastAPI):
    app.state.sockets = set()
    events.append("startup")
    yield
    events.append(f"shutdown with {len(app.state.sockets)} open")


app = FastAPI(lifespan=lifespan)


@app.websocket("/live")
async def live(ws: WebSocket) -> None:
    await ws.accept()
    app.state.sockets.add(ws)
    try:
        await ws.receive_text()
    except WebSocketDisconnect:
        pass
    finally:
        app.state.sockets.discard(ws)


events.append("before client")
with TestClient(app) as client:
    events.append("client ready")
    with client.websocket_connect("/live") as ws:
        ws.send_text("hi")
events.append("after client")
print(events)
```

```output
['before client', 'startup', 'client ready', 'shutdown with 0 open', 'after client']
```

```notes
12 = "Startup: build the shared state."
14 = "Everything before runs at startup, after it at shutdown."
15 = "Runs when the app stops."
34 = "The with block starts the lifespan."
38 = "The shutdown already ran."
```

## slow_client.py

```python
import asyncio


class FakeSocket:
    def __init__(self, name: str, delay: float) -> None:
        self.name = name
        self.delay = delay
        self.received: list[str] = []

    async def send_text(self, text: str) -> None:
        await asyncio.sleep(self.delay)
        self.received.append(text)


async def broadcast_in_turn(sockets: list[FakeSocket], text: str) -> None:
    for ws in sockets:
        await ws.send_text(text)


async def broadcast_safely(sockets: list[FakeSocket], text: str, timeout: float) -> list[str]:
    async def one(ws: FakeSocket) -> str | None:
        try:
            await asyncio.wait_for(ws.send_text(text), timeout)
        except TimeoutError:
            return ws.name
        return None

    results = await asyncio.gather(*(one(ws) for ws in sockets))
    return [name for name in results if name]


async def main() -> None:
    sockets = [FakeSocket("slow", 0.5), FakeSocket("fast", 0.0)]
    started = asyncio.get_running_loop().time()
    task = asyncio.create_task(broadcast_in_turn(sockets, "tick"))
    await asyncio.sleep(0.1)
    print("fast after 0.1 s:", sockets[1].received)
    await task
    print("took 0.5 s or more:", asyncio.get_running_loop().time() - started >= 0.5)

    sockets = [FakeSocket("slow", 0.5), FakeSocket("fast", 0.0)]
    dropped = await broadcast_safely(sockets, "tick", timeout=0.1)
    print("dropped:", dropped, "fast:", sockets[1].received, "slow:", sockets[0].received)


asyncio.run(main())
```

```output
fast after 0.1 s: []
took 0.5 s or more: True
dropped: ['slow'] fast: ['tick'] slow: []
```

```notes
16 = "Each send waits for the previous one."
23 = "Gives up on one socket after the timeout."
28 = "All sends run together."
37 = "Fast is still empty: it waits behind slow."
42 = "A short timeout: only slow is dropped."
```

## slow_client_incident.log

{{quiz:c5-incident-1}}
