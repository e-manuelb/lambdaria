+++
title = "Fixtures, fakes and mocks"
npc = "Master Hazel Understudy"
hello = [
  "Every good rehearsal needs a stage that is built before the scene and swept after it, and a stand-in who knows the real actor's lines.",
  "Today you learn to prepare tests with fixtures, to repeat one test over many cases, to replace clocks and services with stand-ins, and to hunt the test that fails only on Tuesdays.",
]
after = "Well rehearsed. Yield fixtures that clean up, one parametrized test instead of five copies, fakes passed in from outside, and mocks that know the real signature."

[techniques.yield-fixtures-clean-up]
name = "Yield fixtures clean up"
desc = "Write setup before `yield` and teardown after it. pytest runs the teardown even when the test fails, so nothing leaks into the next test."

[techniques.parametrize-instead-of-copy-paste]
name = "Parametrize instead of copy-paste"
desc = "Use `@pytest.mark.parametrize` to run one test body over many cases. Each case is reported on its own, so one failure does not hide the others."

[techniques.fakes-behind-an-injected-dependency]
name = "Fakes behind an injected dependency"
desc = "Pass the clock, the sender or the store into the code as an argument. A test then hands in a small fake and controls it, with no patching and no real waiting."

[techniques.autospec-on-every-mock]
name = "Autospec on every mock"
desc = "Build mocks with `create_autospec` or `patch(..., autospec=True)`. A misspelled method or a wrong argument list fails the test instead of passing by accident."

+++

# Fixtures and teardown

- A fixture prepares what a test needs.
- The test asks for it by parameter name.
- Code after `yield` is the teardown.

## ideia.md

```md
# Fixtures and teardown
- `@pytest.fixture` marks a function that builds something a test needs. A test asks for it by naming a parameter after it.
- A fixture can `yield` instead of `return`. The code before `yield` is setup, and the code after it is teardown. Teardown runs even if the test fails.
- The `scope` says how long one value lives: `"function"` (the default) builds it for each test, and `"module"` once per file.
- `tmp_path` is a built-in fixture: a fresh, empty directory for each test, as a `Path`.
- In a failure report, pytest shows what a fixture printed, apart for setup and teardown.
- See the pytest docs, "How to use fixtures".
```

```notes
2 = "The parameter name asks for the fixture."
3 = "Setup, then yield, then teardown."
4 = "Wider scope means shared, and shared means be careful."
5 = "No need to invent temporary folders by hand."
6 = "The report tells which phase printed what."
```

## test_cleanup.py

```python
import pytest


@pytest.fixture
def entries():
    print("open")
    log: list[str] = []
    yield log
    print("closed with", len(log))


def test_write(entries):
    entries.append("move")
    assert len(entries) == 2
```

```output
F                                                                        [100%]
=================================== FAILURES ===================================
__________________________________ test_write __________________________________

entries = ['move']

    def test_write(entries):
        entries.append("move")
>       assert len(entries) == 2
E       AssertionError: assert 1 == 2
E        +  where 1 = len(['move'])

test_cleanup.py:14: AssertionError
---------------------------- Captured stdout setup -----------------------------
open
--------------------------- Captured stdout teardown ---------------------------
closed with 1
=========================== short test summary info ============================
FAILED test_cleanup.py::test_write - AssertionError: assert 1 == 2
1 failed in 0.00s
```

```notes
4 = "Marks the function as a fixture."
8 = "The test receives this value."
9 = "Teardown runs after the test, pass or fail."
12 = "Naming the parameter asks for the fixture."
14 = "This assertion is wrong on purpose, to show the report."
```

## test_scope.py

```python
import pytest

built = []


@pytest.fixture(scope="module")
def rules():
    built.append("rules")
    return {"max_hp": 100}


def test_hp_cap(rules):
    assert rules["max_hp"] == 100


def test_built_once(rules):
    assert built == ["rules"]


def test_save(tmp_path):
    file = tmp_path / "save.txt"
    file.write_text("hp=100")
    assert file.read_text() == "hp=100"
```

```output
...                                                                      [100%]
3 passed in 0.00s
```

```notes
6 = "One value for the whole file."
8 = "Records each time it is built."
17 = "The fixture ran once for two tests."
21 = "A fresh directory, only for this test."
```

# One test, many cases

- `parametrize` feeds one test with a table.
- Every row is a test of its own.
- `ids` give the rows readable names.

## ideia.md

```md
# One test, many cases
- Copying a test to change two numbers gives five places to fix later. `@pytest.mark.parametrize` keeps one body and a table of cases.
- The first argument names the parameters, and the second is the list of rows. Each row is collected and reported as a separate test.
- `ids=[...]` names the rows, so the report says `[limit]` instead of a pile of values.
- Stacking two `parametrize` marks runs every combination.
- `pytest.param(..., marks=pytest.mark.xfail(reason="..."))` marks one row as an expected failure: it is reported as `XFAIL`, not as a broken build.
- See the pytest docs, "How to parametrize fixtures and test functions".
```

```notes
2 = "One body, many rows."
3 = "A failing row does not stop the others."
4 = "Names make the report readable."
5 = "Two marks multiply."
6 = "A known bug stays visible without breaking the run."
```

## test_price.py

```python
import pytest


def price(points: int) -> int:
    return points * 2 if points < 10 else points * 3


@pytest.mark.parametrize(
    ("points", "expected"),
    [(1, 2), (9, 18), (10, 20)],
    ids=["one", "below", "limit"],
)
def test_price(points, expected):
    assert price(points) == expected
```

```output
============================= test session starts ==============================
platform linux -- Python 3.15.2, pytest-9.2.0, pluggy-1.7.0
rootdir: work
collecting ... collected 3 items

test_price.py::test_price[one] PASSED                                    [ 33%]
test_price.py::test_price[below] PASSED                                  [ 66%]
test_price.py::test_price[limit] FAILED                                  [100%]

=================================== FAILURES ===================================
______________________________ test_price[limit] _______________________________

points = 10, expected = 20

    @pytest.mark.parametrize(
        ("points", "expected"),
        [(1, 2), (9, 18), (10, 20)],
        ids=["one", "below", "limit"],
    )
    def test_price(points, expected):
>       assert price(points) == expected
E       assert 30 == 20
E        +  where 30 = price(10)

test_price.py:14: AssertionError
=========================== short test summary info ============================
FAILED test_price.py::test_price[limit] - assert 30 == 20
========================= 1 failed, 2 passed in 0.00s ==========================
```

```notes
9 = "The names of the two parameters."
10 = "Each tuple is one test."
11 = "One name for each row."
14 = "The same body serves every row."
```

## test_grid.py

```python
import pytest


@pytest.mark.parametrize("size", [2, 3])
@pytest.mark.parametrize("piece", ["x", "o"])
def test_row(size, piece):
    assert len(piece * size) == size


@pytest.mark.parametrize(
    "word",
    [
        "level",
        pytest.param("Level", marks=pytest.mark.xfail(reason="case")),
    ],
)
def test_palindrome(word):
    assert word == word[::-1]
```

```output
============================= test session starts ==============================
platform linux -- Python 3.15.2, pytest-9.2.0, pluggy-1.7.0
rootdir: work
collecting ... collected 6 items

test_grid.py::test_row[x-2] PASSED                                       [ 16%]
test_grid.py::test_row[x-3] PASSED                                       [ 33%]
test_grid.py::test_row[o-2] PASSED                                       [ 50%]
test_grid.py::test_row[o-3] PASSED                                       [ 66%]
test_grid.py::test_palindrome[level] PASSED                              [ 83%]
test_grid.py::test_palindrome[Level] XFAIL (case)                        [100%]

========================= 5 passed, 1 xfailed in 0.00s =========================
```

```notes
4 = "Two sizes..."
5 = "...times two pieces gives four tests."
14 = "This row is expected to fail, and says why."
18 = "The comparison is case sensitive."
```

# Fakes, mocks and patches

- Inject what the code depends on.
- A fake is a small working stand-in.
- A mock with a spec knows the real shape.

## ideia.md

```md
# Fakes, mocks and patches
- A test cannot wait thirty seconds, or call a real mail server. Pass the dependency in, and hand the test a stand-in.
- A fake is a tiny working version: a clock that returns the number you set. It is the same idea as the injected clock of Lambdaria's Rust, in `crates/server/src/clock.rs`, and `KeySource` in `crates/server/src/receipt.rs`.
- `monkeypatch` is a fixture that changes an attribute or an environment variable and restores it after the test.
- `unittest.mock.Mock` accepts any method and any arguments. `create_autospec(Mailer, instance=True)` copies the real class, so a wrong name or wrong arguments fail.
- `patch` replaces a name where it is looked up, not where it is defined.
- See the Python docs, "unittest.mock", and the pytest docs, "How to monkeypatch/mock modules and environments".
```

```notes
2 = "Code that receives its tools can be tested."
3 = "Fakes are plain code you control."
4 = "The change is undone for you."
5 = "The spec is what makes a mock honest."
6 = "Patch the name the code actually reads."
```

## test_clock.py

```python
import os


class Cooldown:
    def __init__(self, clock) -> None:
        self.clock = clock
        self.last = None

    def cast(self) -> bool:
        now = self.clock()
        if self.last is not None and now - self.last < 30:
            return False
        self.last = now
        return True


class FakeClock:
    def __init__(self) -> None:
        self.now = 0.0

    def __call__(self) -> float:
        return self.now


def test_cooldown_needs_thirty_seconds():
    clock = FakeClock()
    spell = Cooldown(clock)
    assert spell.cast()
    clock.now = 29.0
    assert not spell.cast()
    clock.now = 30.0
    assert spell.cast()


def test_region_comes_from_the_environment(monkeypatch):
    monkeypatch.setenv("GAME_REGION", "south")
    assert os.environ["GAME_REGION"] == "south"
```

```output
..                                                                       [100%]
2 passed in 0.00s
```

```notes
5 = "The clock comes from outside."
17 = "A fake: a few lines, fully under control."
29 = "Time moves only when the test says so."
36 = "Restored after the test ends."
```

## test_autospec.py

```python
from unittest.mock import Mock, create_autospec

import pytest


class Mailer:
    def send(self, to: str, text: str) -> None:
        raise RuntimeError("real network")


def test_loose_mock_accepts_anything():
    mailer = Mock()
    mailer.sned("ana")
    mailer.sned.assert_called_once_with("ana")


def test_autospec_checks_the_arguments():
    mailer = create_autospec(Mailer, instance=True)
    with pytest.raises(TypeError):
        mailer.send("ana")


def test_autospec_checks_the_name():
    mailer = create_autospec(Mailer, instance=True)
    with pytest.raises(AttributeError):
        mailer.sned("ana", "hi")
```

```output
...                                                                      [100%]
3 passed in 0.00s
```

```notes
12 = "No spec: any name is accepted."
14 = "The test passes although `sned` does not exist."
18 = "The mock copies the signature of `Mailer`."
20 = "One argument is missing."
26 = "A misspelled method is refused."
```

## loose_mock_trap.py

{{quiz:c3-trap-1}}

## patch_incident.log

{{quiz:c3-incident-1}}

# Async tests and routes

- `pytest.mark.anyio` runs an async test.
- Routes can be called without a server.
- Override dependencies for the test only.

## ideia.md

```md
# Async tests and routes
- A plain test function cannot `await`. The AnyIO plugin for pytest runs `async def` tests marked with `@pytest.mark.anyio`.
- The `anyio_backend` fixture picks the event loop: return `"asyncio"` to stay with `asyncio`.
- `httpx.ASGITransport(app=app)` sends requests straight to the FastAPI app, with no port and no server. `AsyncClient` is the async client.
- `TestClient` does the same for plain synchronous tests.
- `app.dependency_overrides[get_season] = ...` swaps a dependency for the test. Clear it afterwards, or the next test inherits the fake.
- See the AnyIO docs, "Testing with AnyIO", and the FastAPI docs, "Testing".
```

```notes
2 = "The mark hands the coroutine to a runner."
3 = "One fixture, one backend."
4 = "In-process: nothing listens on the network."
6 = "Leftover overrides are shared state."
```

## test_async.py

```python
import asyncio

import pytest


@pytest.fixture
def anyio_backend():
    return "asyncio"


async def load_name(player_id: int) -> str:
    await asyncio.sleep(0)
    return f"player-{player_id}"


@pytest.mark.anyio
async def test_load_name():
    assert await load_name(7) == "player-7"
```

```output
.                                                                        [100%]
1 passed in 0.00s
```

```notes
7 = "The fixture names the event loop to use."
16 = "Without the mark, the coroutine is not run as a test."
18 = "The test itself can await."
```

## test_route.py

```python
import httpx
import pytest
from fastapi import Depends, FastAPI

app = FastAPI()


def get_season() -> str:
    raise RuntimeError("real database")


@app.get("/season")
def season(name: str = Depends(get_season)) -> dict[str, str]:
    return {"season": name}


@pytest.fixture
def anyio_backend():
    return "asyncio"


@pytest.mark.anyio
async def test_season_route():
    app.dependency_overrides[get_season] = lambda: "winter"
    transport = httpx.ASGITransport(app=app)
    try:
        async with httpx.AsyncClient(transport=transport, base_url="http://t") as client:
            reply = await client.get("/season")
    finally:
        app.dependency_overrides.clear()
    assert reply.status_code == 200
    assert reply.json() == {"season": "winter"}
```

```output
.                                                                        [100%]
1 passed in 0.00s
```

```notes
9 = "The real dependency would need a database."
24 = "The test supplies the value instead."
25 = "Requests go straight into the app."
30 = "Always undo the override."
```

## route_incident.log

{{quiz:c4-incident-1}}

# Extra: flaky tests

- A flaky test passes and fails on the same code.
- Shared state makes order matter.
- Real sleeps make speed matter.

## ideia.md

```md
# Extra: flaky tests
- A flaky test changes its verdict without any change in the code. Trust in the whole suite goes with it.
- Module-level lists, caches and singletons survive from one test to the next, so a test can depend on who ran before it. Running it alone then gives another result.
- The cure is a fixture that builds a new object for each test.
- Real `sleep` calls make the result depend on machine speed. Inject a clock instead.
- Do not hide a flaky test by rerunning it until it passes: find the shared state.
- See the pytest docs, "Flaky tests".
```

```notes
2 = "Same code, different verdict."
3 = "What one test leaves behind, the next one finds."
4 = "Fresh state for each test."
5 = "A clock you control beats a sleep."
```

## test_shared.py

```python
inventory: list[str] = []


def add(item: str) -> int:
    inventory.append(item)
    return len(inventory)


def test_first_item():
    assert add("potion") == 1


def test_first_sword():
    assert add("sword") == 1
```

```output
.F                                                                       [100%]
=================================== FAILURES ===================================
_______________________________ test_first_sword _______________________________

    def test_first_sword():
>       assert add("sword") == 1
E       AssertionError: assert 2 == 1
E        +  where 2 = add('sword')

test_shared.py:14: AssertionError
=========================== short test summary info ============================
FAILED test_shared.py::test_first_sword - AssertionError: assert 2 == 1
1 failed, 1 passed in 0.00s
```

```notes
1 = "One list for the whole module."
10 = "Passes: the list was empty."
14 = "Fails only because the other test ran first."
```

## test_fresh.py

```python
import pytest


@pytest.fixture
def inventory():
    return []


def add(inventory: list[str], item: str) -> int:
    inventory.append(item)
    return len(inventory)


def test_first_item(inventory):
    assert add(inventory, "potion") == 1


def test_first_sword(inventory):
    assert add(inventory, "sword") == 1
```

```output
..                                                                       [100%]
2 passed in 0.00s
```

```notes
5 = "A new list for every test."
9 = "The function receives the list it changes."
19 = "Now the order does not matter."
```

## order_incident.log

{{quiz:c5-incident-1}}
