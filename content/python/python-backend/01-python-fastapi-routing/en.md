+++
title = "HTTP with FastAPI"
npc = "Master Rosalind Routewell"
hello = [
  "Knock, knock. Everyone who walks into this hall wants something: a score, a player, a list. My job is to answer each knock with the right page, or the right refusal.",
  "Today you build a small service: routes that read their parameters from type hints, errors that become honest status codes, and shared checks that live in one place.",
]
after = "Well answered. Let the type hints check the input, say no with a real status code, keep shared checks in one dependency, and never block inside an `async def`."

[techniques.test-routes-with-testclient]
name = "Test routes with `TestClient`"
desc = "Call the app in the same process: `TestClient(app).get(\"/path\")` runs the route and gives a real response, with no server and no open port. Check the status and the JSON."

[techniques.type-hints-validate-parameters]
name = "Type hints validate parameters"
desc = "Declare `item_id: int` and FastAPI converts the path or query value and answers 422 when it does not fit. Do not parse by hand: `int(value)` on bad input becomes a 500."

[techniques.httpexception-for-client-errors]
name = "`HTTPException` for client errors"
desc = "When the caller is wrong, `raise HTTPException(status_code=404, detail=...)`. The response carries the real status. A handler that returns a body with the default 200 hides the failure."

[techniques.depends-for-shared-request-logic]
name = "`Depends` for shared request logic"
desc = "Put paging or an auth check in one function and declare it with `Depends`. Every route that lists it runs the check, and a copy forgotten in one route cannot leave it open."

[techniques.no-blocking-calls-in-async-def]
name = "No blocking calls in `async def`"
desc = "An `async def` endpoint runs in the event loop, so `time.sleep` or a blocking driver freezes every request. Use a plain `def`, which runs in a worker thread, or an async call."

+++

# A FastAPI app and TestClient

- `@app.get` and `@app.post` turn a function into a path operation.
- The return value becomes the JSON body.
- `TestClient` calls the app in the same process.

## ideia.md

```md
# A FastAPI app and TestClient
- `app = FastAPI()` is the application. `@app.get("/ping")` registers the function below it as the answer to `GET /ping`. `@app.post(...)` does the same for `POST`.
- The returned `dict` or `list` is turned into JSON, and the status is 200 unless you say otherwise.
- `TestClient(app)` calls the app in the same process, with no server and no port. `client.get("/ping")` returns a response with `status_code` and `json()`.
- A path nobody registered answers 404, and a registered path with another method answers 405.
- With the pins of these lessons, importing `TestClient` prints a deprecation warning on stderr. The examples show only stdout.
- See the FastAPI docs, "First Steps" and "Testing".
```

```notes
2 = "The decorator ties a method and a path to the function."
3 = "The status is 200 by default."
4 = "No server runs: the call goes straight into the app."
5 = "Two different refusals: no path, wrong method."
```

## hello_app.py

```python
from fastapi import FastAPI
from fastapi.testclient import TestClient

app = FastAPI()
PLAYERS = {1: "Ana", 2: "Bruno"}


@app.get("/ping")
def ping() -> dict[str, str]:
    return {"status": "ok"}


@app.get("/players/{player_id}")
def get_player(player_id: int) -> dict[str, object]:
    return {"id": player_id, "name": PLAYERS.get(player_id, "unknown")}


client = TestClient(app)
reply = client.get("/ping")
print(reply.status_code, reply.json())
reply = client.get("/players/2")
print(reply.status_code, reply.json())
print(reply.headers["content-type"])
```

```output
200 {'status': 'ok'}
200 {'id': 2, 'name': 'Bruno'}
application/json
```

```notes
8 = "Registers `ping` for `GET /ping`."
13 = "`{player_id}` is a slot in the path."
14 = "The slot arrives as the argument of the same name."
18 = "The client wraps the app. No port is opened."
20 = "A dict in, JSON out, with status 200."
```

## methods.py

```python
from fastapi import FastAPI
from fastapi.testclient import TestClient

app = FastAPI()
scores: list[int] = []


@app.get("/scores")
def list_scores() -> list[int]:
    return scores


@app.post("/scores")
def add_score(points: int) -> dict[str, int]:
    scores.append(points)
    return {"count": len(scores)}


client = TestClient(app)
print(client.post("/scores", params={"points": 40}).json())
print(client.get("/scores").json())
print(client.get("/missing").status_code)
print(client.delete("/scores").status_code)
```

```output
{'count': 1}
[40]
404
405
```

```notes
8 = "One path, one method: `GET /scores`."
13 = "The same path with `POST` is another operation."
20 = "`params` fills the query string."
22 = "No such path: 404."
23 = "The path exists, the method does not: 405."
```

# Path and query parameters

- A name in the path or an argument with a default is read from the request.
- The type hint converts the value.
- A value that does not fit gives 422 before your code runs.

## ideia.md

```md
# Path and query parameters
- A name in braces in the path, such as `{item_id}`, is a path parameter. Any other argument of the function is a query parameter: `?limit=3`.
- The type hint decides the type: `item_id: int` turns the text `"7"` into the number 7.
- An argument with a default (`limit: int = 10`) is optional. One without a default is required.
- When the value does not fit the type, FastAPI answers 422 and never runs your function. The body lists each problem with its `type`, its `loc` (where it was) and a `msg`.
- `Annotated[int, Query(ge=1, le=50)]` adds bounds, and `str | None = None` makes a parameter optional with no value.
- See the FastAPI docs, "Path Parameters" and "Query Parameters".
```

```notes
2 = "Path or query is decided by the path string."
3 = "The hint is the validation."
5 = "422 comes before the function: bad input stays out."
6 = "Bounds live in the signature, next to the type."
```

## params.py

```python
from fastapi import FastAPI
from fastapi.testclient import TestClient

app = FastAPI()


@app.get("/items/{item_id}")
def read_item(item_id: int, limit: int = 10) -> dict[str, int]:
    return {"item_id": item_id, "limit": limit}


client = TestClient(app)
print(client.get("/items/7?limit=3").json())
print(client.get("/items/7").json())
reply = client.get("/items/abc")
print(reply.status_code)
error = reply.json()["detail"][0]
print(error["type"], error["loc"])
print(error["msg"])
```

```output
{'item_id': 7, 'limit': 3}
{'item_id': 7, 'limit': 10}
422
int_parsing ['path', 'item_id']
Input should be a valid integer, unable to parse string as an integer
```

```notes
8 = "`item_id` is in the path, `limit` is in the query."
13 = "The text `7` arrives as the number 7."
14 = "Without `limit`, the default is used."
15 = "`abc` is not an int: 422."
18 = "The report says where the problem was."
```

## query.py

```python
from typing import Annotated

from fastapi import FastAPI, Query
from fastapi.testclient import TestClient

app = FastAPI()


@app.get("/search")
def search(
    limit: Annotated[int, Query(ge=1, le=50)] = 10,
    tag: str | None = None,
) -> dict[str, object]:
    return {"limit": limit, "tag": tag}


client = TestClient(app)
print(client.get("/search").json())
print(client.get("/search?limit=50&tag=boss").json())
for url in ("/search?limit=0", "/search?limit=51"):
    reply = client.get(url)
    print(reply.status_code, reply.json()["detail"][0]["type"])
print(client.get("/search?limit=2.5").json()["detail"][0]["msg"])
```

```output
{'limit': 10, 'tag': None}
{'limit': 50, 'tag': 'boss'}
422 greater_than_equal
422 less_than_equal
Input should be a valid integer, unable to parse string as an integer
```

```notes
11 = "At least 1 and at most 50."
12 = "Optional, and `None` when missing."
19 = "Both bounds are accepted."
22 = "Out of bounds gives 422, with the broken rule as `type`."
23 = "`2.5` is not an integer."
```

## parse_incident.log

{{quiz:c2-incident-1}}

# Status codes, HTTPException and handlers

- `raise HTTPException` ends the route with a real status.
- `status_code=201` sets the success status.
- An exception handler turns your own error into a response.

## ideia.md

```md
# Status codes, HTTPException and handlers
- `@app.post("/players", status_code=201)` sets the status of a successful answer: 201 means created.
- `raise HTTPException(status_code=404, detail="no such player")` stops the route. The caller gets that status and the body `{"detail": "no such player"}`.
- Use 4xx when the caller is wrong (400, 404, 409, 422) and leave 5xx for your own faults. An uncaught error is a 500.
- `@app.exception_handler(MyError)` registers a function that turns your own exception into a response, so routes can just `raise MyError`.
- A handler must pick the status itself: `JSONResponse(status_code=409, content=...)`. If it forgets, the status is 200 and the client sees success.
- See the FastAPI docs, "Handling Errors".
```

```notes
2 = "Created, not just ok."
3 = "The status and the body come from the exception."
4 = "A 5xx tells the caller it is your problem."
5 = "One handler serves every route that raises the error."
6 = "Say the status in the handler, always."
```

## not_found.py

```python
from fastapi import FastAPI, HTTPException
from fastapi.testclient import TestClient

app = FastAPI()
PLAYERS = {1: "Ana"}


@app.get("/players/{player_id}")
def get_player(player_id: int) -> dict[str, str]:
    if player_id not in PLAYERS:
        raise HTTPException(status_code=404, detail="no such player")
    return {"name": PLAYERS[player_id]}


@app.post("/players", status_code=201)
def create_player(name: str) -> dict[str, str]:
    if not name.strip():
        raise HTTPException(status_code=400, detail="name is empty")
    return {"name": name}


client = TestClient(app)
reply = client.get("/players/9")
print(reply.status_code, reply.json())
reply = client.post("/players", params={"name": "Bea"})
print(reply.status_code, reply.json())
reply = client.post("/players", params={"name": "  "})
print(reply.status_code, reply.json())
```

```output
404 {'detail': 'no such player'}
201 {'name': 'Bea'}
400 {'detail': 'name is empty'}
```

```notes
11 = "The caller asked for something that is not there."
15 = "Success on a create is 201."
17 = "An empty name is the caller's mistake: 400."
24 = "The status and the detail go out together."
```

## handler.py

```python
from fastapi import FastAPI, Request
from fastapi.responses import JSONResponse
from fastapi.testclient import TestClient


class OutOfStock(Exception):
    def __init__(self, item: str) -> None:
        self.item = item


app = FastAPI()


@app.exception_handler(OutOfStock)
def out_of_stock(request: Request, error: OutOfStock) -> JSONResponse:
    return JSONResponse(status_code=409, content={"error": f"{error.item} is sold out"})


@app.post("/buy/{item}")
def buy(item: str) -> dict[str, str]:
    if item == "potion":
        raise OutOfStock(item)
    return {"bought": item}


client = TestClient(app)
reply = client.post("/buy/sword")
print(reply.status_code, reply.json())
reply = client.post("/buy/potion")
print(reply.status_code, reply.json())
```

```output
200 {'bought': 'sword'}
409 {'error': 'potion is sold out'}
```

```notes
6 = "A plain exception of our own."
14 = "Registers the handler for this type."
15 = "The status is chosen here: 409."
20 = "The route only raises."
```

## handler_200_trap.py

{{quiz:c3-trap-1}}

# Depends and APIRouter

- `Depends` runs a function before the route and hands over its result.
- One dependency can serve many routes.
- `APIRouter` groups routes under a prefix.

## ideia.md

```md
# Depends and APIRouter
- A dependency is a plain function. `page: Annotated[dict, Depends(paging)]` makes FastAPI call `paging` for each request and pass the result as `page`.
- The dependency reads its own parameters from the request, so `limit` and `offset` work on every route that uses it, with the same validation.
- A dependency can raise `HTTPException`: the route never runs. This is the place for an auth check, written once.
- `APIRouter(prefix="/admin", dependencies=[Depends(check)])` groups routes and applies the check to all of them. `app.include_router(router)` adds the group.
- In a test, `app.dependency_overrides[original] = replacement` swaps a dependency.
- See the FastAPI docs, "Dependencies" and "Bigger Applications".
```

```notes
2 = "FastAPI calls it per request."
3 = "Written once, validated the same on every route."
4 = "A refusal here stops the route."
5 = "The router carries the check, so no route can forget it."
6 = "Tests replace the real check, not the route."
```

## shared.py

```python
from typing import Annotated

from fastapi import Depends, FastAPI, HTTPException
from fastapi.testclient import TestClient

app = FastAPI()


def paging(limit: int = 2, offset: int = 0) -> dict[str, int]:
    return {"limit": limit, "offset": offset}


Page = Annotated[dict[str, int], Depends(paging)]
NAMES = ["Ana", "Bruno", "Carla", "Davi"]


@app.get("/players")
def players(page: Page) -> list[str]:
    return NAMES[page["offset"] : page["offset"] + page["limit"]]


@app.get("/guilds")
def guilds(page: Page) -> dict[str, int]:
    return page


client = TestClient(app)
print(client.get("/players").json())
print(client.get("/players?offset=2&limit=1").json())
print(client.get("/guilds?limit=5").json())
print(client.get("/players?limit=many").status_code)
```

```output
['Ana', 'Bruno']
['Carla']
{'limit': 5, 'offset': 0}
422
```

```notes
9 = "Reads `limit` and `offset` from the query."
13 = "A name for the dependency, to reuse in signatures."
18 = "The result of `paging` arrives as `page`."
23 = "The second route shares the same logic."
31 = "A bad `limit` is a 422 here too."
```

## router.py

```python
from typing import Annotated

from fastapi import APIRouter, Depends, FastAPI, Header, HTTPException
from fastapi.testclient import TestClient


def require_key(x_key: Annotated[str | None, Header()] = None) -> str:
    if x_key != "open-sesame":
        raise HTTPException(status_code=401, detail="missing or wrong key")
    return x_key


admin = APIRouter(prefix="/admin", dependencies=[Depends(require_key)])


@admin.get("/stats")
def stats() -> dict[str, int]:
    return {"players": 2}


@admin.get("/bans")
def bans() -> list[str]:
    return []


app = FastAPI()
app.include_router(admin)
print(sorted(app.openapi()["paths"]))

client = TestClient(app)
print(client.get("/admin/stats").status_code)
print(client.get("/admin/bans", headers={"X-Key": "open-sesame"}).json())
app.dependency_overrides[require_key] = lambda: "test"
print(client.get("/admin/stats").json())
```

```output
['/admin/bans', '/admin/stats']
401
[]
{'players': 2}
```

```notes
7 = "A header named `x-key` becomes the argument."
9 = "No key, no route: 401."
13 = "Every route of this router gets the check."
28 = "The prefix is added to each path."
31 = "No header: the route was never reached."
33 = "In a test, the check is swapped out."
```

## open_route_incident.log

{{quiz:c4-incident-1}}

# Extra: running with uvicorn, def and async def

- Uvicorn serves the app; the lessons only use `TestClient`.
- A plain `def` route runs in a worker thread.
- An `async def` route runs in the event loop.

## ideia.md

```md
# Extra: running with uvicorn, def and async def
- A real server runs the app. `uvicorn main:app` loads the object `app` from `main.py` and listens on a port. The lessons do not start it: they call the app with `TestClient`.
- A route written with `def` runs in a pool of worker threads, so a blocking call there only holds its own thread.
- A route written with `async def` runs in the event loop, together with every other request. It must only wait with `await`.
- A blocking call inside `async def` (`time.sleep`, a blocking database driver, a file read) freezes all requests until it returns. When the library is not async, use a plain `def`.
- See the FastAPI docs, "Concurrency and async / await".
```

```notes
2 = "Shown here, never run by the lessons."
3 = "Blocking is safe here: only a worker thread waits."
4 = "One loop for every request."
5 = "One blocking line stops them all."
```

## threadpool.py

```python
import threading

from fastapi import FastAPI
from fastapi.testclient import TestClient

app = FastAPI()
seen: dict[str, str] = {}


@app.get("/plain")
def plain() -> None:
    seen["def"] = threading.current_thread().name


@app.get("/async")
async def coroutine() -> None:
    seen["async def"] = threading.current_thread().name


client = TestClient(app)
client.get("/plain")
client.get("/async")
print(seen["def"].startswith("AnyIO worker"))
print(seen["async def"].startswith("AnyIO worker"))
```

```output
True
False
```

```notes
11 = "A plain function: FastAPI sends it to a worker thread."
16 = "A coroutine: it runs in the loop thread."
23 = "The `def` route ran in a worker."
24 = "The `async def` route did not."
```

## blocked.py

```python
import asyncio
import threading
import time

import httpx
from fastapi import FastAPI

app = FastAPI()
log: list[str] = []
gate = threading.Barrier(2, timeout=5)


@app.get("/blocking/{name}")
async def blocking(name: str) -> None:
    log.append(f"{name} start")
    time.sleep(0.05)
    log.append(f"{name} end")


@app.get("/threaded/{name}")
def threaded(name: str) -> None:
    log.append(f"{name} start")
    gate.wait()
    log.append(f"{name} end")


async def call_both(path: str) -> None:
    transport = httpx.ASGITransport(app=app)
    async with httpx.AsyncClient(transport=transport, base_url="http://test") as client:
        await asyncio.gather(client.get(f"{path}/a"), client.get(f"{path}/b"))


asyncio.run(call_both("/blocking"))
print(log)
log.clear()
asyncio.run(call_both("/threaded"))
print(sorted(log[:2]))
print(sorted(log[2:]))
```

```output
['a start', 'a end', 'b start', 'b end']
['a start', 'b start']
['a end', 'b end']
```

```notes
16 = "Blocks the loop: the other request cannot start."
23 = "Waits until both requests are inside, so it only works if they run together."
30 = "Two requests sent at the same time."
34 = "a ends before b starts: they took turns."
37 = "Both started before either ended."
```

## blocked_incident.log

{{quiz:c5-incident-1}}
