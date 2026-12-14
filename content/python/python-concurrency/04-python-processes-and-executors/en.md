+++
title = "Processes and executors"
npc = "Master Ottoline Forkwright"
hello = [
  "Mind the sparks. This is the workshop where one worker is never enough, and where the wrong kind of worker is worse than none.",
  "Today you learn to hand work to a pool of threads or of processes, to send it over the wall without breaking it, and to keep a slow job from freezing the loop that serves everybody else.",
]
after = "Well pooled. Threads for waiting, processes for computing, a guard on every pool of processes, and nothing but plain data across the wall."

[techniques.threads-for-io-processes-for-cpu]
name = "Threads for I/O, processes for CPU"
desc = "Work that mostly waits (network, disk) goes to a `ThreadPoolExecutor`. Work that computes in Python goes to a `ProcessPoolExecutor`, where each worker has its own GIL. Size the pool by the cores you have."

[techniques.guard-process-pools-with-main]
name = "Guard process pools with __main__"
desc = "Start a process pool under `if __name__ == \"__main__\":`. A spawned worker imports your file again, and without the guard it would start a pool of its own."

[techniques.only-picklable-work-crosses-processes]
name = "Only picklable work crosses processes"
desc = "Functions, arguments and results are pickled on the way. Use top-level functions and plain data. Send a path, not an open file, and `partial`, not a lambda."

[techniques.blocking-work-off-the-loop-with-executors]
name = "Blocking work off the loop, with executors"
desc = "From a coroutine, `await loop.run_in_executor(...)` or `await asyncio.to_thread(...)` runs blocking work in a pool and leaves the event loop free."
+++

# Executors: threads and processes

- `concurrent.futures` has two pools with one API.
- Threads for work that waits, processes for work that computes.
- `map` keeps the order of the inputs.

## ideia.md

```md
# Executors: threads and processes
- `concurrent.futures` offers two pools with the same API: `ThreadPoolExecutor` and `ProcessPoolExecutor`.
- Threads suit work that waits, such as the network or a disk. Processes suit work that computes in Python: each one has its own interpreter and its own GIL.
- `pool.map(fn, items)` yields the results in the order of `items`, even when a later job finishes first.
- `pool.submit(fn, arg)` returns a `Future` at once. `future.result()` gives the value, or raises again the error the job raised.
- Leave the pool with a `with` block: it waits for every job. Drop a future without reading it, and its failure is never seen.
- More workers than cores does not speed up CPU work: the workers compete for the same cores. `os.process_cpu_count()` tells how many you have.
- See the Python docs, "concurrent.futures".
```

```notes
4 = "`map` returns in input order, whatever finishes first."
7 = "Extra workers only compete for the same cores."
```

## pool_order.py

```python
import threading
from concurrent.futures import ThreadPoolExecutor

finished = []
gate = threading.Event()


def job(name: str) -> str:
    if name == "slow":
        gate.wait(timeout=30)
    finished.append(name)
    if name == "quick":
        gate.set()
    return name.upper()


with ThreadPoolExecutor(max_workers=2) as pool:
    results = list(pool.map(job, ["slow", "quick"]))
print(results)
print(finished)
```

```output
['SLOW', 'QUICK']
['quick', 'slow']
```

```notes
10 = "The slow job waits here until the quick one is done."
13 = "The quick job opens the gate."
18 = "`map` yields results in the order of the inputs."
20 = "The jobs finished in the opposite order."
```

## futures.py

```python
from concurrent.futures import ThreadPoolExecutor


def parse(text: str) -> int:
    return int(text)


with ThreadPoolExecutor(max_workers=2) as pool:
    good = pool.submit(parse, "42")
    bad = pool.submit(parse, "4x")
    print(good.result())
    print(type(bad.exception()).__name__, bad.done())
    try:
        bad.result()
    except ValueError as err:
        print("raised again:", err)
```

```output
42
ValueError True
raised again: invalid literal for int() with base 10: '4x'
```

```notes
9 = "`submit` returns a `Future` at once; a worker runs the call."
12 = "The failed job did not stop the pool. Its error waits in the future."
14 = "`result()` raises the error again, here, in the caller."
```

## process_incident.log

{{quiz:c1-incident-1}}

# Processes for CPU work

- A process has its own memory.
- Arguments and results cross as pickled bytes.
- Start the pool under the `__main__` guard.

## ideia.md

```md
# Processes for CPU work
- A process has its own memory. A worker that changes a global changes its own copy, and the parent never sees it.
- Arguments and results cross between processes as bytes: Python pickles them on one side and unpickles them on the other.
- A start method says how a worker is born. `spawn` starts a fresh interpreter that imports your main file again. `fork` copies the parent. `forkserver` forks from a small helper process.
- The default depends on the system (Python 3.14 moved Linux from `fork` to `forkserver`), so write code that works with `spawn`.
- Because of that import, put everything that starts work under `if __name__ == "__main__":`. Without it, each worker would try to start a pool of its own.
- `multiprocessing.get_context("spawn")` picks a method by name. Pass it as `mp_context` to the pool.
- See the Python docs, "multiprocessing".
```

```notes
5 = "Never rely on the default method."
6 = "The worker imports the file but does not run the guarded block."
```

## primes.py

```python
import os
from concurrent.futures import ProcessPoolExecutor

hits = 0


def count_primes(limit: int) -> int:
    global hits
    hits += 1
    found = 0
    for n in range(2, limit):
        if all(n % d for d in range(2, int(n**0.5) + 1)):
            found += 1
    return found


def other_process(parent: int) -> bool:
    return os.getpid() != parent


if __name__ == "__main__":
    with ProcessPoolExecutor(max_workers=2) as pool:
        print(list(pool.map(count_primes, [10, 100, 1000, 10000])))
        print(pool.submit(other_process, os.getpid()).result())
    print("hits in the parent:", hits)
```

```output
[4, 25, 168, 1229]
True
hits in the parent: 0
```

```notes
9 = "Each worker process changes its own copy of `hits`."
21 = "The guard: a spawned worker imports this file and skips the block."
25 = "The parent never saw a change."
```

## start.py

```python
import multiprocessing as mp
from concurrent.futures import ProcessPoolExecutor

MODE = "slow"


def read_mode() -> str:
    return MODE


if __name__ == "__main__":
    MODE = "fast"
    print("parent:", read_mode())
    context = mp.get_context("spawn")
    with ProcessPoolExecutor(max_workers=1, mp_context=context) as pool:
        print("child:", pool.submit(read_mode).result())
```

```output
parent: fast
child: slow
```

```notes
4 = "The value that every fresh import of this file sees."
12 = "Changed only inside the guard, in the parent."
14 = "Asks for the `spawn` start method by name."
16 = "The child imported the file again and never ran line 12."
```

## no_guard_trap.py

{{quiz:c2-trap-1}}

## counter_incident.log

{{quiz:c2-incident-1}}

# What cannot be pickled

- A pool pickles every function, argument and result.
- A lambda or an open file cannot be pickled.
- Send names and plain data, not handles.

## ideia.md

```md
# What cannot be pickled
- `pickle` turns an object into bytes. A process pool pickles every function, argument and result that crosses.
- A function is pickled by its name: its module and its own name. The other process imports the module and looks the name up. So only top-level functions travel.
- A lambda or a nested function has no such name: the error is a `PicklingError`.
- An open file, a lock, a socket or a database connection holds a handle of the operating system: the error is a `TypeError`, "cannot pickle ...".
- To fix it: use a top-level function, fix some arguments with `functools.partial`, and send a path or some settings, so the worker opens the file or the connection itself.
- Never unpickle bytes from a source you do not trust: it can run code.
- See the Python docs, "pickle".
```

```notes
3 = "Looked up by name, as an import would."
5 = "The traceback names the type that failed."
6 = "The worker builds its own handle."
```

## unpicklable.py

```python
import pickle
import re


def top(x: int) -> int:
    return x + 1


def make():
    def inner(x: int) -> int:
        return x

    return inner


def show(label: str, thing: object) -> None:
    try:
        pickle.dumps(thing)
    except (pickle.PicklingError, TypeError) as err:
        print(label, type(err).__name__, re.sub(r"0x[0-9a-f]+", "0x0", str(err)))
    else:
        print(label, "ok")


show("top level:", top)
show("lambda:", lambda x: x)
show("nested:", make())
with open(__file__) as handle:
    show("open file:", handle)
```

```output
top level: ok
lambda: PicklingError Can't pickle <function <lambda> at 0x0>: it's not found as __main__.<lambda>
nested: PicklingError Can't pickle local object <function make.<locals>.inner at 0x0>
open file: TypeError cannot pickle 'TextIOWrapper' instances
```

```notes
18 = "`pickle.dumps` is what the pool does to everything that crosses."
20 = "The regex hides the memory address, which changes on every run."
25 = "A top-level function is pickled by name."
26 = "A lambda has no name to look up."
27 = "A nested function is not found by name either."
29 = "A file object holds an operating system handle."
```

## fix.py

```python
import pickle
from concurrent.futures import ProcessPoolExecutor
from functools import partial


def scale(factor: int, x: int) -> int:
    return factor * x


def line_count(path: str) -> int:
    with open(path) as handle:
        return len(handle.readlines())


if __name__ == "__main__":
    print(pickle.loads(pickle.dumps(scale)) is scale)
    with ProcessPoolExecutor(max_workers=2) as pool:
        print(list(pool.map(partial(scale, 3), [1, 2, 3])))
        print(pool.submit(line_count, __file__).result())
```

```output
True
[3, 6, 9]
19
```

```notes
16 = "A function travels as a name, and loading it finds the same object."
18 = "`partial` fixes `factor` in a picklable object, with no lambda."
19 = "A path is a plain string. The worker opens the file itself."
```

## pickle_incident.log

{{quiz:c3-incident-1}}

# Executors inside asyncio

- A coroutine that blocks freezes the whole loop.
- `run_in_executor` moves the call to a pool.
- `asyncio.to_thread` is the short form for threads.

## ideia.md

```md
# Executors inside asyncio
- `asyncio.run(main())` runs the loop in one thread. `await` waits without blocking it. A call that blocks, such as a slow read, freezes every task of the loop.
- `await loop.run_in_executor(pool, fn, arg)` runs `fn` in an executor and returns a future the loop can await. `None` as the pool means the default thread pool.
- Pass a `ProcessPoolExecutor` for CPU work. The pickle rules and the `__main__` guard apply as before.
- `run_in_executor` takes positional arguments only. Use `functools.partial` to carry the others.
- `await asyncio.to_thread(fn, *args, **kwargs)` is the short form for the default thread pool, and it accepts keywords.
- `asyncio.gather(*jobs)` runs several awaitables together and returns their results in order.
- Compare: Tokio's `spawn_blocking` moves blocking work off the async threads. It is the same idea as `to_thread`.
- See the Python docs, "asyncio", the section on running blocking code.
```

```notes
3 = "The loop stays free while the pool works."
5 = "Positional only: keywords need `partial`."
7 = "Order follows the jobs, not the finish."
```

## free_loop.py

```python
import asyncio
import threading

gate = threading.Event()


def blocking_read() -> str:
    gate.wait(timeout=30)
    return "disk data"


async def main() -> None:
    loop = asyncio.get_running_loop()
    pending = loop.run_in_executor(None, blocking_read)
    await asyncio.sleep(0)
    print("the loop is still free")
    gate.set()
    print(await pending)
    print(await asyncio.to_thread(len, "hello"))


asyncio.run(main())
```

```output
the loop is still free
disk data
5
```

```notes
8 = "It stands for a slow call: it cannot return before the gate opens."
14 = "`None` means the default thread pool of the loop."
16 = "Printed while the blocking call is still running in a thread."
17 = "Only now can the blocking call finish."
19 = "`to_thread` is the short form."
```

## loop_processes.py

```python
import asyncio
from concurrent.futures import ProcessPoolExecutor
from functools import partial


def checksum(text: str, rounds: int) -> int:
    value = 0
    for _ in range(rounds):
        for char in text:
            value = (value * 31 + ord(char)) % 1_000_003
    return value


async def main() -> None:
    loop = asyncio.get_running_loop()
    with ProcessPoolExecutor(max_workers=2) as pool:
        jobs = [
            loop.run_in_executor(pool, partial(checksum, word, 1000))
            for word in ["alpha", "beta"]
        ]
        print(await asyncio.gather(*jobs))


if __name__ == "__main__":
    asyncio.run(main())
```

```output
[393846, 905695]
```

```notes
18 = "`run_in_executor` takes only positional arguments, so `partial` carries `rounds`."
21 = "`gather` returns the results in the order of the jobs."
24 = "The guard again: the loop and the pool start only in the parent."
```

## loop_incident.log

{{quiz:c4-incident-1}}

# Extra: subinterpreters

- A subinterpreter is an interpreter inside the same process.
- It has its own globals and its own GIL.
- `InterpreterPoolExecutor` uses them as workers.

## ideia.md

```md
# Extra: subinterpreters
- An interpreter holds the state of a Python runtime: its modules, its globals, its built-ins. Since Python 3.14, the standard library module `concurrent.interpreters` (PEP 734) lets one process run several.
- Each interpreter has its own GIL, so two of them can run Python code at the same time in one process, with no new process to start.
- `interpreters.create()` makes one. `interp.exec("code")` runs a text of code in it. `interp.call(fn, *args)` runs a function and returns the result. `interp.close()` ends it.
- They are isolated: a global set in one is not seen by another. A value that crosses is copied. `interpreters.create_queue()` makes a queue made to pass values between them.
- An error in the called function comes back as `interpreters.ExecutionFailed`.
- `InterpreterPoolExecutor` has the same API as the other executors: each worker is a thread that runs its own interpreter.
- Check that the libraries you need work inside a subinterpreter before you choose it: not every extension module does yet.
- See PEP 734 and the Python docs, "concurrent.interpreters".
```

```notes
3 = "Its own GIL is what allows parallel Python code."
5 = "Isolation is the price and the safety."
8 = "Test it with your libraries first."
```

## subinterpreter.py

```python
from concurrent import interpreters


def double(n: int) -> int:
    return n * 2


def boom() -> None:
    raise ValueError("bad input")


if __name__ == "__main__":
    interp = interpreters.create()
    interp.exec("total = 5")
    interp.exec("print('inside:', total)")
    print("in main:", "total" in globals())
    print(interp.call(double, 21))
    try:
        interp.call(boom)
    except interpreters.ExecutionFailed as err:
        print(str(err).splitlines()[0])
    interp.close()
```

```output
inside: 5
in main: False
42
ValueError: bad input
```

```notes
13 = "A new interpreter in the same process, with its own globals."
15 = "The name `total` lives there and only there."
16 = "The main interpreter never got it."
17 = "`call` runs a function inside and returns its result."
20 = "An error inside comes back as `ExecutionFailed`."
```

## interp_pool.py

```python
from concurrent.futures import InterpreterPoolExecutor


def double(n: int) -> int:
    return n * 2


def boom() -> None:
    raise ValueError("bad input")


if __name__ == "__main__":
    with InterpreterPoolExecutor(max_workers=2) as pool:
        print(list(pool.map(double, [1, 2, 3])))
        future = pool.submit(boom)
        error = future.exception()
        print(type(error).__name__, type(error.__cause__).__name__)
```

```output
[2, 4, 6]
ValueError ExecutionFailed
```

```notes
13 = "The same API as the other executors, with interpreters as workers."
17 = "The caller gets the original type. The cause is the interpreter's wrapper."
```
