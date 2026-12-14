+++
title = "asyncio and structured concurrency"
npc = "Master Ottilie Yieldwright"
hello = [
  "Shh, listen. Do you hear that? Nothing is waiting in this room, and yet everything is slow. One thing is standing still and holding all the others.",
  "Today you learn to write code that gives way to its neighbors: coroutines, tasks and groups that finish together, and how to find the call that blocks the whole loop.",
]
after = "Well awaited. Always await what you create, keep your tasks inside a group, and never let one blocking call hold the loop."

[techniques.always-await-a-coroutine]
name = "Always `await` a coroutine"
desc = "Calling an `async def` function only builds a coroutine. Await it, or hand it to a task. A coroutine that is dropped never runs, and Python only answers with a `RuntimeWarning`."

[techniques.taskgroup-over-loose-tasks]
name = "`TaskGroup` instead of loose tasks"
desc = "Start related tasks inside `async with asyncio.TaskGroup()`. The block waits for all of them, a failure cancels the siblings, and the errors reach you as an `ExceptionGroup`, where a loose task may fail unseen."

[techniques.never-block-the-event-loop]
name = "Never block the event loop"
desc = "One thread runs every task, and a task gives the turn back only at an `await`. A call such as `time.sleep` inside a coroutine stops all the others until it returns."

[techniques.to-thread-for-blocking-calls]
name = "`to_thread` for blocking calls"
desc = "When a call cannot be awaited, run it with `await asyncio.to_thread(func, arg)`. It goes to a worker thread, and the loop keeps serving the other tasks."

+++

# async def, await and asyncio.run

- Calling an `async def` function builds a coroutine and runs nothing.
- `await` runs it and gives the result. `asyncio.run` starts the loop.
- A coroutine never awaited is lost work.

## ideia.md

```md
# async def, await and asyncio.run
- A function written with `async def` is a coroutine function. Calling it does not run the body: it returns a coroutine object.
- `await coro` runs the coroutine to its end and gives its result. It is only allowed inside an `async def`.
- `asyncio.run(main())` starts an event loop, runs `main` to the end and closes the loop.
- A coroutine that has to wait hands the turn back to the loop at its `await`. `await asyncio.sleep(0)` does only that: it lets the others run.
- A coroutine that is created and never awaited does nothing. When the object is dropped, Python warns with `RuntimeWarning: coroutine '...' was never awaited`. Always `await` a coroutine, or make it a task.
- See the Python docs, "Coroutines and Tasks", and PEP 492.
```

```notes
2 = "A call builds an object. The body has not run."
4 = "`run` is the bridge from plain code to the loop."
6 = "The warning is the only sign that work was lost."
```

## greet.py

```python
import asyncio


async def greet(name: str) -> str:
    print("preparing", name)
    await asyncio.sleep(0)
    return f"hello, {name}"


async def main() -> None:
    first = greet("Ana")
    print(type(first).__name__)
    print(await first)


asyncio.run(main())
```

```output
coroutine
preparing Ana
hello, Ana
```

```notes
11 = "Nothing runs yet: `first` is only a coroutine object."
12 = "The type is `coroutine`."
13 = "`await` runs the body now, so the first print comes from here."
16 = "`asyncio.run` starts the loop and runs `main`."
```

## forgotten.py

```python
import asyncio
import warnings


async def save(item: str) -> None:
    print("saved", item)


async def main() -> None:
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        save("a")
        await save("b")
    print(caught[0].category.__name__, caught[0].message)


asyncio.run(main())
```

```output
saved b
RuntimeWarning coroutine 'save' was never awaited
```

```notes
10 = "Record the warnings instead of letting them print."
12 = "Called, never awaited: the body does not run."
13 = "Awaited: the body runs and prints."
```

## forgotten_incident.log

{{quiz:c1-incident-1}}

# create_task and gather

- `create_task` schedules a coroutine to run beside the others.
- Tasks take turns at each `await`.
- `gather` waits for many and keeps the order of the arguments.

## ideia.md

```md
# create_task and gather
- `asyncio.create_task(coro)` schedules the coroutine on the loop and returns a `Task`. It does not start at once: it starts when the current coroutine reaches an `await`.
- `await task` waits for the task and gives its result.
- Tasks take turns. A task runs until an `await` that has to wait, then the loop picks the next ready one.
- `await asyncio.sleep(0)` is a turn with no waiting. The examples use it, so the printed order depends only on the code and never on the clock.
- `asyncio.gather(a(), b(), c())` runs all of them as tasks, waits for all, and returns the results as a list in the order of the arguments, not the order they finished.
- Compare: the Rust server of Lambdaria runs a Tokio task per connection and a `select!` loop inside it, in `crates/server/src/ws.rs`. In both worlds, tasks take turns at the waiting points.
- See the Python docs, "Coroutines and Tasks".
```

```notes
2 = "The task is scheduled by `create_task` and starts at a later `await`."
5 = "Turns are fixed by the code, not by the clock."
7 = "Same idea in another language: waiting points are where tasks switch."
```

## turns.py

```python
import asyncio


async def step(name: str, turns: int) -> str:
    for i in range(turns):
        print(name, i)
        await asyncio.sleep(0)
    return name


async def main() -> None:
    first = asyncio.create_task(step("a", 2))
    second = asyncio.create_task(step("b", 2))
    print("created")
    print(await first, await second)


asyncio.run(main())
```

```output
created
a 0
b 0
a 1
b 1
a b
```

```notes
7 = "Each `await` is a turn: the other task runs now."
12 = "Scheduled, not started: `main` has not reached an `await`."
14 = "`created` prints before any step."
15 = "The first `await` of `main` hands the loop to the tasks."
```

## ordered.py

```python
import asyncio


async def work(name: str, turns: int) -> str:
    for _ in range(turns):
        await asyncio.sleep(0)
    print("done", name)
    return name.upper()


async def main() -> None:
    results = await asyncio.gather(work("slow", 3), work("fast", 1), work("mid", 2))
    print(results)


asyncio.run(main())
```

```output
done fast
done mid
done slow
['SLOW', 'FAST', 'MID']
```

```notes
6 = "Each coroutine takes `turns` turns before it ends."
7 = "The shortest one ends first."
12 = "Three coroutines run together."
13 = "The list follows the arguments, not the finish order."
```

# TaskGroup

- `async with asyncio.TaskGroup()` owns its children.
- The block ends only when every child has ended.
- A failure cancels the siblings and comes out as an `ExceptionGroup`.

## ideia.md

```md
# TaskGroup
- `asyncio.TaskGroup` is structured concurrency: the tasks live inside an `async with` block, and the block does not end until all of them have.
- `group.create_task(coro)` starts a child. After the block, `task.result()` gives each value.
- When a child raises, the group cancels its siblings. Each sibling receives a `CancelledError` at the `await` where it waits.
- The errors leave the block as an `ExceptionGroup`, even when there is only one. A plain `except ValueError` does not catch it: use `except*`.
- A task made with a bare `create_task` and never awaited is a loose task. If it fails, Python only logs `Task exception was never retrieved`, maybe long after.
- Prefer a `TaskGroup` over loose tasks.
- See the Python docs, "Coroutines and Tasks", Task Groups.
```

```notes
2 = "The block is the scope of its children."
3 = "The results are read after the block."
4 = "The sibling is told to stop, not left running."
5 = "One error or many: it is always a group."
6 = "The failure of a loose task may reach nobody."
```

## group_ok.py

```python
import asyncio


async def square(n: int) -> int:
    await asyncio.sleep(0)
    return n * n


async def main() -> None:
    async with asyncio.TaskGroup() as group:
        tasks = [group.create_task(square(n)) for n in (1, 2, 3)]
    print("after the block")
    print([task.result() for task in tasks])


asyncio.run(main())
```

```output
after the block
[1, 4, 9]
```

```notes
10 = "The block ends only when all children are done."
11 = "`group.create_task` starts each child."
12 = "This prints after every child has finished."
13 = "The results are ready here."
```

## group_fail.py

```python
import asyncio


async def patient() -> None:
    try:
        for _ in range(5):
            await asyncio.sleep(0)
        print("patient finished")
    except asyncio.CancelledError:
        print("patient cancelled")
        raise


async def broken() -> None:
    await asyncio.sleep(0)
    raise ValueError("boom")


async def main() -> None:
    try:
        async with asyncio.TaskGroup() as group:
            group.create_task(patient())
            group.create_task(broken())
    except* ValueError as errors:
        print("caught", [str(err) for err in errors.exceptions])


asyncio.run(main())
```

```output
patient cancelled
caught ['boom']
```

```notes
7 = "Each turn is an `await`, where a cancellation can arrive."
9 = "The sibling is cancelled at its `await`."
11 = "Raise it again, so the cancellation goes on."
16 = "The failing child."
24 = "The error comes in a group, so `except*`."
```

## loose_incident.log

{{quiz:c3-incident-1}}

# One thread, one loop

- A single thread runs the loop and all the tasks.
- `time.sleep` inside a coroutine stops them all.
- `asyncio.to_thread` moves a blocking call to a worker thread.

## ideia.md

```md
# One thread, one loop
- The event loop and every task run in one thread. Tasks switch only at an `await`.
- `time.sleep(1)` inside a coroutine does not give the turn back: nothing else runs for that second. Use `await asyncio.sleep(1)`.
- The same holds for any blocking call: a plain file read, a long loop of computing, a library with no `async` support.
- `await asyncio.to_thread(func, arg)` runs a plain function in a worker thread, and the loop goes on meanwhile. Its result is the return value of the function.
- Pass the function and its arguments: `to_thread(f, x)`. Writing `to_thread(f(x))` calls `f` first, inside the loop, and the problem is back.
- `to_thread` helps with calls that wait, such as a file read or a slow service.
- See the Python docs, "Developing with asyncio".
```

```notes
3 = "Order shows it: the loop cannot run others in this second."
6 = "Function and arguments separately, so the call happens in the thread."
7 = "A slow wait moves away; the loop stays free."
```

## frozen.py

```python
import asyncio
import time


async def ticker(log: list[str]) -> None:
    for i in range(3):
        log.append(f"tick {i}")
        await asyncio.sleep(0)


async def blocker(log: list[str]) -> None:
    log.append("block start")
    time.sleep(0.01)
    log.append("block end")


async def main() -> None:
    log: list[str] = []
    await asyncio.gather(ticker(log), blocker(log))
    print(log)


asyncio.run(main())
```

```output
['tick 0', 'block start', 'block end', 'tick 1', 'tick 2']
```

```notes
7 = "The ticker writes one tick, then takes a turn."
13 = "No `await` here: nothing else can run."
19 = "Both coroutines are tasks of the same loop."
20 = "No tick sits between the two block lines."
```

## offload.py

```python
import asyncio
import threading
import time


def slow_double(text: str) -> str:
    print("worker on main thread:", threading.current_thread() is threading.main_thread())
    time.sleep(0.1)
    return text * 2


async def ticker(log: list[str]) -> None:
    for i in range(3):
        log.append(f"tick {i}")
        await asyncio.sleep(0)


async def main() -> None:
    log: list[str] = []
    ticking = asyncio.create_task(ticker(log))
    answer = await asyncio.to_thread(slow_double, "ab")
    log.append(f"answer {answer}")
    print(log)
    print("loop on main thread:", threading.current_thread() is threading.main_thread())


asyncio.run(main())
```

```output
worker on main thread: False
['tick 0', 'tick 1', 'tick 2', 'answer abab']
loop on main thread: True
```

```notes
7 = "This runs in a worker thread, not in the loop thread."
20 = "The ticker is a task of its own."
21 = "The loop is free during this `await`."
23 = "All ticks came before the answer."
24 = "The loop thread is the main thread."
```

## sleep_trap.py

{{quiz:c4-trap-1}}

## freeze_incident.log

{{quiz:c4-incident-1}}

# Extra: async for, async with and async generators

- An async generator has `yield` inside an `async def`.
- `async for` reads it, awaiting each item.
- `async with` can await when it opens and closes.

## ideia.md

```md
# Extra: async for, async with and async generators
- An `async def` that contains `yield` is an async generator. Calling it gives an object that you read with `async for`.
- `async for item in source:` awaits each next item, so the loop can serve other tasks between items.
- `[n async for n in source]` is the comprehension form. It is allowed only inside an `async def`.
- `async with` calls `__aenter__` and `__aexit__`, which can await. As in `with`, the exit runs even when the block raises.
- `contextlib.asynccontextmanager` writes one with `try`, `yield` and `finally`, as `contextmanager` does.
- Use `async with` for what needs an `await` to open or to close, such as a connection taken from a pool.
- See the Python docs, "Asynchronous Generator Functions", and PEP 525.
```

```notes
3 = "Each item may take a turn to arrive."
5 = "Exit runs for errors too, and it can await."
6 = "Same shape as the synchronous version."
```

## countdown.py

```python
import asyncio


async def countdown(start: int):
    while start > 0:
        await asyncio.sleep(0)
        yield start
        start -= 1


async def main() -> None:
    async for n in countdown(3):
        print(n)
    print([n async for n in countdown(2)])


asyncio.run(main())
```

```output
3
2
1
[2, 1]
```

```notes
5 = "The generator waits between items."
7 = "`yield` makes it an async generator."
12 = "`async for` awaits each item."
14 = "The comprehension form."
```

## session.py

```python
import asyncio
from contextlib import asynccontextmanager


@asynccontextmanager
async def connection(name: str):
    print("open", name)
    try:
        yield name
    finally:
        await asyncio.sleep(0)
        print("close", name)


async def main() -> None:
    try:
        async with connection("db") as conn:
            print("using", conn)
            raise RuntimeError("oops")
    except RuntimeError as err:
        print("caught", err)


asyncio.run(main())
```

```output
open db
using db
close db
caught oops
```

```notes
5 = "Turns a generator into an async context manager."
10 = "The cleanup runs even when the block raised."
11 = "An `await` in the cleanup is allowed."
17 = "`async with` opens the connection."
19 = "An error in the block."
```

## pool_incident.log

{{quiz:c5-incident-1}}
