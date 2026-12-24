+++
title = "Cancellation, timeouts and limits"
npc = "Master Ludovic Lapse"
hello = [
  "Sit down, but do not get comfortable. Every call you make to the outside world has a deadline, even if you never wrote it down.",
  "Today you learn to stop a task cleanly, to give every remote call a time limit, to let a cancellation pass instead of eating it, and to keep a flood of work from drowning you.",
]
after = "Well held. Put a limit on every wait, let cancellation go through, and make the fast side wait for the slow one."

[techniques.timeout-on-every-remote-call]
name = "A timeout on every remote call"
desc = "Wrap each call to another service in `asyncio.timeout` or `wait_for`. Without a limit, one slow dependency holds every caller for as long as it likes."

[techniques.reraise-cancelled-error]
name = "Re-raise `CancelledError`"
desc = "Catch `CancelledError` only to clean up, then `raise` it again. A handler that swallows it makes a task impossible to stop, and hangs timeouts and shutdowns."

[techniques.semaphore-bounds-concurrency]
name = "A `Semaphore` bounds concurrency"
desc = "Take a slot with `async with sem:` around each call. At most `n` run at once, and the others wait without blocking the loop."

[techniques.queue-maxsize-backpressure]
name = "A bounded queue gives backpressure"
desc = "Create the queue with `maxsize`. When it is full, `put` waits, so a fast producer slows down instead of filling the memory."

[techniques.cancel-cleanup-in-finally]
name = "Cleanup in `finally`"
desc = "Close what a task opened in `finally`. It runs when the task ends, fails or is cancelled, so a cancellation leaves nothing behind."

+++

# Cancelling a task

- `task.cancel()` asks a task to stop.
- `CancelledError` is raised at the task's current `await`.
- Cleanup goes in `finally`.

## ideia.md

```md
# Cancelling a task
- `task.cancel()` only asks. The task stops when its next `await` raises `CancelledError`.
- A task that never reaches an `await` cannot be interrupted there. A task cancelled before it starts never runs its body.
- Close what the task opened in `finally`. It runs whether the task ends, fails or is cancelled.
- To react to a cancellation, catch `CancelledError`, then `raise` it again.
- Awaiting a cancelled task raises `CancelledError` in the waiter. `task.cancelled()` tells whether the task ended by cancellation.
- See the Python docs, "Coroutines and Tasks".
```

```notes
2 = "Only a request: nothing stops until an `await`."
3 = "A body that never started has nothing to clean."
4 = "The cleanup runs in every ending."
5 = "Catch it only to react, then raise it again."
```

## miner.py

```python
import asyncio


async def dig() -> None:
    try:
        print("digging")
        await asyncio.sleep(10)
        print("never printed")
    except asyncio.CancelledError:
        print("cancelled at the await")
        raise
    finally:
        print("lamp put out")


async def main() -> None:
    task = asyncio.create_task(dig())
    await asyncio.sleep(0)
    task.cancel()
    try:
        await task
    except asyncio.CancelledError:
        print("main saw it:", task.cancelled())


asyncio.run(main())
```

```output
digging
cancelled at the await
lamp put out
main saw it: True
```

```notes
7 = "The task is suspended here, and the error arrives here."
11 = "Raised again, so the task really ends as cancelled."
13 = "Runs in every ending, cancellation included."
19 = "Asks the task to stop."
```

## cancel_early.py

```python
import asyncio


async def job() -> None:
    try:
        print("running")
        await asyncio.sleep(1)
    finally:
        print("cleanup")


async def main() -> None:
    task = asyncio.create_task(job())
    task.cancel()
    await asyncio.gather(task, return_exceptions=True)
    print(task.cancelled(), task.done())


asyncio.run(main())
```

```output
True True
```

```notes
14 = "Cancelled before it had a chance to start."
15 = "The cancelled task comes back as an error in the list."
16 = "Neither `running` nor `cleanup` was printed: the body never began."
```

# Timeouts

- `asyncio.timeout(seconds)` bounds a block.
- `asyncio.wait_for(coro, timeout)` bounds one call.
- Both raise `TimeoutError` when the time is up.

## ideia.md

```md
# Timeouts
- A remote call with no limit waits as long as the other side wants. Put a limit on every one.
- `async with asyncio.timeout(2):` cancels the block when 2 seconds pass, and the `async with` raises `TimeoutError`.
- `await asyncio.wait_for(call(), timeout=2)` does the same for one awaitable.
- Inside the block the task sees a `CancelledError`, so `finally` runs. Only outside the block does it become `TimeoutError`.
- A timeout works only at an `await`. A call that blocks the thread cannot be interrupted.
- In examples, keep a wide margin: a 0.05 s limit around a 2 s wait.
- See the Python docs, "Coroutines and Tasks".
```

```notes
3 = "The block is the unit that gets the deadline."
4 = "One call gets its own limit."
5 = "Two different errors: one inside, one outside."
```

## deadline.py

```python
import asyncio


async def slow_call() -> str:
    await asyncio.sleep(2)
    return "late"


async def main() -> None:
    try:
        async with asyncio.timeout(0.05):
            await slow_call()
    except TimeoutError:
        print("block gave up")
    try:
        print(await asyncio.wait_for(slow_call(), timeout=0.05))
    except TimeoutError:
        print("wait_for gave up")
    async with asyncio.timeout(1) as scope:
        await asyncio.sleep(0)
    print("expired:", scope.expired())


asyncio.run(main())
```

```output
block gave up
wait_for gave up
expired: False
```

```notes
11 = "The block may last 0.05 s; the call needs 2 s."
16 = "`wait_for` bounds just this call."
19 = "A fast block: the limit is far away."
21 = "The deadline never fired."
```

## inside_outside.py

```python
import asyncio


async def fetch() -> str:
    try:
        await asyncio.sleep(2)
        return "data"
    except asyncio.CancelledError:
        print("inside:", "CancelledError")
        raise
    finally:
        print("connection closed")


async def main() -> None:
    try:
        async with asyncio.timeout(0.05):
            await fetch()
    except TimeoutError as err:
        print("outside:", type(err).__name__)
        print(type(err.__cause__).__name__)


asyncio.run(main())
```

```output
inside: CancelledError
connection closed
outside: TimeoutError
CancelledError
```

```notes
8 = "Inside, the task sees a cancellation."
12 = "The cleanup ran before the timeout surfaced."
19 = "Outside the block it is a `TimeoutError`."
21 = "The original `CancelledError` is kept as the cause."
```

## dependency_incident.log

{{quiz:c2-incident-1}}

# Never swallow cancellation

- `CancelledError` is a `BaseException`, not an `Exception`.
- A broad `except` that eats it makes a task impossible to stop.
- `asyncio.shield` protects an inner task from an outer cancel.

## ideia.md

```md
# Never swallow cancellation
- `CancelledError` derives from `BaseException`, so `except Exception` lets it pass.
- `except BaseException`, or a bare `except:`, catches it. If the handler does not `raise`, the task ignores the cancellation and keeps going.
- Timeouts, `TaskGroup` and shutdown all work by cancelling. A task that swallows it hangs them.
- Catch `CancelledError` only to clean up, then `raise`.
- `await asyncio.shield(task)` protects `task` when the caller is cancelled. The caller gets the `CancelledError`, and the inner task keeps running.
- Use `shield` sparingly. The inner task still needs its own owner and its own limit.
- See the Python docs, "Coroutines and Tasks".
```

```notes
2 = "The wrong class family for it."
3 = "Swallowing is a missing `raise`."
6 = "The outer task is cancelled, the inner one is not."
```

## swallowed.py

```python
import asyncio


async def stubborn() -> str:
    try:
        await asyncio.sleep(2)
    except BaseException:
        print("swallowed")
    return "done anyway"


async def main() -> None:
    task = asyncio.create_task(stubborn())
    await asyncio.sleep(0)
    task.cancel()
    print(await task)
    print(task.cancelled())
    print([c.__name__ for c in asyncio.CancelledError.__mro__])
    print(issubclass(asyncio.CancelledError, Exception))


asyncio.run(main())
```

```output
swallowed
done anyway
False
['CancelledError', 'BaseException', 'object']
False
```

```notes
7 = "Catches the cancellation as well."
9 = "No `raise`: the task goes on as if nothing happened."
17 = "Not cancelled: it ended with a value."
19 = "It is not an `Exception`, so `except Exception` would miss it."
```

## shield.py

```python
import asyncio


async def save(gate: asyncio.Event) -> str:
    await gate.wait()
    return "saved"


async def caller(inner: asyncio.Task[str]) -> None:
    await asyncio.shield(inner)


async def main() -> None:
    gate = asyncio.Event()
    inner = asyncio.create_task(save(gate))
    outer = asyncio.create_task(caller(inner))
    await asyncio.sleep(0)
    outer.cancel()
    await asyncio.gather(outer, return_exceptions=True)
    print("outer cancelled:", outer.cancelled())
    print("inner done:", inner.done())
    gate.set()
    print(await inner)


asyncio.run(main())
```

```output
outer cancelled: True
inner done: False
saved
```

```notes
10 = "The caller waits for `inner` through the shield."
18 = "Cancels only the caller."
21 = "The inner task survived the cancel."
22 = "Releases the inner task, which finishes normally."
```

## trap_eats.py

{{quiz:c3-trap-1}}

## shutdown_incident.log

{{quiz:c3-incident-1}}

# Limiting concurrency

- `Semaphore(n)` lets at most `n` tasks into a block.
- `Queue(maxsize=n)` makes a producer wait when the queue is full.
- That waiting is called backpressure.

## ideia.md

```md
# Limiting concurrency
- Starting a task per item is easy, and a thousand calls at once can crush a database or a remote API.
- `asyncio.Semaphore(5)` holds a counter. `async with sem:` takes a slot, and the sixth task waits until one is free.
- `asyncio.Queue(maxsize=n)` has a bounded size. `await q.put(x)` waits while the queue is full.
- Without `maxsize` the queue has no limit: a fast producer fills memory.
- Backpressure is the slow side telling the fast side to wait.
- Together with a timeout: the slot and the queue bound how many, the timeout bounds how long.
- See the Python docs, "Synchronization Primitives" and "Queues".
```

```notes
4 = "The wait is a normal `await`: the loop keeps serving others."
5 = "The default is unbounded."
```

## limit.py

```python
import asyncio


async def main() -> None:
    sem = asyncio.Semaphore(2)
    running = 0
    peak = 0

    async def call(n: int) -> int:
        nonlocal running, peak
        async with sem:
            running += 1
            peak = max(peak, running)
            await asyncio.sleep(0)
            running -= 1
            return n * 10

    results = await asyncio.gather(*(call(n) for n in range(6)))
    print(results)
    print("peak:", peak)


asyncio.run(main())
```

```output
[0, 10, 20, 30, 40, 50]
peak: 2
```

```notes
5 = "Two slots."
11 = "The sixth task cannot enter until one leaves."
13 = "Records how many were inside at the same time."
20 = "Never above the limit."
```

## bounded_queue.py

```python
import asyncio


async def main() -> None:
    q: asyncio.Queue[str] = asyncio.Queue(maxsize=2)
    await q.put("a")
    await q.put("b")
    print("full:", q.full())
    third = asyncio.create_task(q.put("c"))
    await asyncio.sleep(0)
    print("third done:", third.done())
    print("got", await q.get())
    await third
    print("third done:", third.done(), "size:", q.qsize())


asyncio.run(main())
```

```output
full: True
third done: False
got a
third done: True size: 2
```

```notes
5 = "Room for two items."
9 = "The third `put` has to wait."
11 = "Still waiting: the queue is full."
13 = "A free place lets the producer go on."
```

## queue_incident.log

{{quiz:c4-incident-1}}

# Extra: graceful shutdown

- Stop taking new work, finish what is in progress, then cancel the rest.
- `gather(..., return_exceptions=True)` waits for every cancelled task.
- `Queue.join()` waits until every item is done.

## ideia.md

```md
# Extra: graceful shutdown
- A service that is stopped abruptly leaves half-done work. Shut it down in steps.
- First stop the intake. Then let the workers finish: workers call `q.task_done()` per item, and `await q.join()` returns when all are done.
- Then cancel the workers, which are waiting at an `await q.get()` with nothing left to do.
- Cancelling does not wait. Run `await asyncio.gather(*tasks, return_exceptions=True)` so every `finally` has run before the program ends.
- Wrap the drain in `asyncio.timeout`: a worker that does not finish in time is cancelled.
- Without `return_exceptions=True`, the first `CancelledError` is raised in your shutdown code.
- Compare: Lambdaria's server keeps its rate limits in `crates/server/src/limit.rs` and uses `tokio::time::timeout` in `crates/server/src/ws.rs`; the same ideas, in Rust.
- See the Python docs, "Coroutines and Tasks" (timeouts and cancellation) and "Queues".
```

```notes
3 = "Waits for the items, not for the workers."
5 = "Waits until every `finally` has run."
6 = "The last line of defense against a stuck worker."
```

## shutdown.py

```python
import asyncio


async def worker(name: str, log: list[str]) -> None:
    try:
        await asyncio.sleep(10)
    finally:
        log.append(f"{name} cleaned up")


async def main() -> None:
    log: list[str] = []
    tasks = [asyncio.create_task(worker(f"w{i}", log)) for i in range(3)]
    await asyncio.sleep(0)
    for task in tasks:
        task.cancel()
    results = await asyncio.gather(*tasks, return_exceptions=True)
    print(log)
    print([type(r).__name__ for r in results])


asyncio.run(main())
```

```output
['w0 cleaned up', 'w1 cleaned up', 'w2 cleaned up']
['CancelledError', 'CancelledError', 'CancelledError']
```

```notes
7 = "Each worker cleans up when cancelled."
16 = "Cancelling is only a request."
17 = "Waits for all of them, without raising."
19 = "Each result is the cancellation itself."
```

## drain.py

```python
import asyncio


async def worker(q: asyncio.Queue[int], done: list[int]) -> None:
    while True:
        item = await q.get()
        done.append(item * item)
        q.task_done()


async def main() -> None:
    q: asyncio.Queue[int] = asyncio.Queue()
    done: list[int] = []
    workers = [asyncio.create_task(worker(q, done)) for _ in range(2)]
    for n in range(1, 5):
        q.put_nowait(n)
    await q.join()
    for w in workers:
        w.cancel()
    await asyncio.gather(*workers, return_exceptions=True)
    print(sorted(done))
    print([w.cancelled() for w in workers])


asyncio.run(main())
```

```output
[1, 4, 9, 16]
[True, True]
```

```notes
8 = "Marks the item as finished."
17 = "Returns when every item has been marked."
19 = "Now the idle workers can be cancelled."
22 = "Both ended by cancellation."
```

## deploy_incident.log

{{quiz:c5-incident-1}}
