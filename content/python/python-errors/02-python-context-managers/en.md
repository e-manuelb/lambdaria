+++
title = "Context managers"
npc = "Master Cora Latchkey"
hello = [
  "Welcome to the locksmith's stall. Everything here is borrowed: a key, a lamp, a door held open. The only rule is that it all comes back.",
  "Today you learn the `with` block, which puts things back even when you trip on the way, and how to build your own so nobody has to remember.",
]
after = "Good work. Open with `with`, put away in the same breath, and never trust a destructor to tidy up on time."

[techniques.with-closes-what-it-opens]
name = "`with` closes what it opens"
desc = "Open files, locks and connections in a `with` block, so they are closed or released when the block ends, even on an error or an early `return`. A manual `close()` after the work is skipped when an error comes first."

[techniques.contextmanager-for-a-quick-resource]
name = "`contextmanager` for a quick resource"
desc = "To wrap a resource in a few lines, write a generator with `@contextmanager`: set up, `yield` inside a `try`, and put the cleanup in `finally`, so it runs even when the block raises."

[techniques.exitstack-for-many-resources]
name = "`ExitStack` for many resources"
desc = "When the number of resources is only known at run time, enter each one into an `ExitStack` with `enter_context`. One `with` closes them all, last opened first, even when one of them fails."
+++

# `with` closes the file

- `with open(...) as f:` closes the file when the block ends.
- It also closes when the block raises, returns or breaks.
- A `close()` written by hand is skipped when an error comes first.

## ideia.md

```md
# `with` closes the file
- `open(path)` takes one file descriptor from the system. Each process has a limited number of them.
- `with open(path) as handle:` closes the file when the block ends, whether it ends normally, with `return`, `break` or an exception.
- After the block the name still exists, and `handle.closed` is `True`.
- A `handle.close()` written by hand, after the work, is skipped when an error comes before it.
- Files opened in a loop without `with` pile up until the system refuses the next one, with `OSError`.
- One `with` takes several items: `with open(a) as one, open(b) as two:`. On exit, `two` is closed first and then `one`.
- A file opened for writing also flushes what is pending when it closes.
```

```notes
3 = "The closing does not depend on how the block ends."
5 = "This is the weak spot of the manual version."
6 = "Many open files exhaust the descriptors long before memory."
```

## closes_on_error.py

```python
with open("log.txt", "w") as out:
    out.write("start\n")
print(out.closed)
try:
    with open("log.txt") as src:
        first = src.readline()
        raise ValueError("bad line")
except ValueError as err:
    print("caught", err)
print(src.closed, repr(first))
```

```output
True
caught bad line
True 'start\n'
```

```notes
1 = "The block opens the file and guarantees its closing."
3 = "The name is still alive, but the file is already closed."
7 = "The error leaves the block, and the file is closed on the way out."
10 = "Closed even after the error. The line already read still exists."
```

## manual_close.py

```python
handles = []


def first_line(path):
    src = open(path)
    handles.append(src)
    line = src.readline()
    if not line:
        raise ValueError("empty file")
    src.close()
    return line


open("empty.txt", "w").close()
try:
    first_line("empty.txt")
except ValueError as err:
    print("caught", err)
print(handles[0].closed)
```

```output
caught empty file
False
```

```notes
6 = "The list only lets us look at the file later."
9 = "The error leaves the function before `close`."
19 = "`False`: the file stayed open."
```

## trap_without_with.py

{{quiz:c1-trap-1}}

## incident_files.log

{{quiz:c1-incident-1}}

# `__enter__` and `__exit__`

- `with` calls `__enter__` going in and `__exit__` coming out.
- `as name` receives what `__enter__` returns.
- If `__exit__` returns a true value, the exception is swallowed.

## ideia.md

```md
# `__enter__` and `__exit__`
- A context manager is an object with `__enter__` and `__exit__`. `with` calls the first on entry and the second on exit.
- `with obj as name:` binds `name` to what `__enter__` returns, which is not always `obj`.
- `__exit__(exc_type, exc, tb)` receives the exception data, or three `None` when the block ended well.
- If `__exit__` returns a true value, the exception is suppressed and the program goes on after the block.
- Returning `None` or `False` lets the exception go on. Forgetting the `return` also does.
- Be careful: returning `exc_type` or any non-empty value suppresses too.
- `__exit__` is the place for the cleanup. Suppress only the type of error you expect, and nothing else.
- A `threading.Lock` is a context manager: `with lock:` calls `acquire` on entry and `release` on exit.
```

```notes
3 = "`__enter__` decides what lands in the name after `as`."
5 = "Suppressing is a decision of `__exit__`, through its return value."
9 = "`release` happens even if the block raises."
```

## ticket.py

```python
class Ticket:
    def __init__(self, name):
        self.name = name

    def __enter__(self):
        print("enter", self.name)
        return self

    def __exit__(self, exc_type, exc, tb):
        print("exit", self.name, exc_type.__name__ if exc_type else None)
        return False


with Ticket("a") as ticket:
    print("inside", ticket.name)
try:
    with Ticket("b"):
        raise KeyError("x")
except KeyError:
    print("still raised")
```

```output
enter a
inside a
exit a None
enter b
exit b KeyError
still raised
```

```notes
5 = "Runs when the block starts. What it returns goes to the name after `as`."
9 = "Runs when the block ends. Here it receives `None` when all went well."
11 = "`False`: do not suppress anything."
19 = "The error went through `__exit__` and still reached the `except`."
```

## quiet.py

```python
class Quiet:
    def __enter__(self):
        return self

    def __exit__(self, exc_type, exc, tb):
        return exc_type is ValueError


with Quiet():
    raise ValueError("ignored")
print("after the value error")
with Quiet():
    raise KeyError("loud")
print("never printed")
```

```output
after the value error
Traceback (most recent call last):
  File "quiet.py", line 13, in <module>
    raise KeyError("loud")
KeyError: 'loud'
```

```notes
6 = "Returns a true value only for a `ValueError`: that is the one swallowed."
10 = "The `ValueError` vanishes and the program goes on after the block."
13 = "A `KeyError` is not suppressed and ends the program."
```

## incident_lock.log

{{quiz:c2-incident-1}}

# contextlib: contextmanager, suppress, closing

- `@contextmanager` turns a generator into a context manager.
- `suppress(...)` swallows the types of error you list.
- `closing(obj)` calls `obj.close()` at the end.

## ideia.md

```md
# contextlib: contextmanager, suppress, closing
- `@contextmanager` turns a generator function into a context manager, with no class.
- What comes before the `yield` is the entry. The yielded value goes to `as`. What comes after is the exit.
- With an error in the block, the exception is raised at the `yield`. The cleanup belongs in a `finally`, or it is skipped.
- `suppress(KeyError)` swallows the types of error you list, and only those. Use it for the "if it is not there, fine" case.
- `closing(obj)` makes an object with `close()` but no `__exit__` work in a `with`.
- A `yield` after `try` and before `finally` is the whole recipe of a quick resource.
```

```notes
4 = "The error comes in at the `yield`, so `try` and `finally` go around it."
5 = "Only the listed types are swallowed. The others go on."
```

## quick.py

```python
from contextlib import contextmanager


@contextmanager
def announced(label):
    print("open", label)
    try:
        yield label.upper()
    finally:
        print("close", label)


with announced("gate") as shown:
    print("using", shown)
try:
    with announced("door"):
        raise RuntimeError("jammed")
except RuntimeError as err:
    print("caught", err)
```

```output
open gate
using GATE
close gate
open door
close door
caught jammed
```

```notes
6 = "Everything before the `yield` runs on entry."
8 = "The yielded value goes to the name after `as`."
9 = "`finally` runs on the way out, even with an error in the block."
18 = "The `close` came before the `except`: the cleanup is done first."
```

## helpers.py

```python
from contextlib import closing, suppress

stock = {"apple": 3}
with suppress(KeyError):
    del stock["pear"]
print("went on", stock)


class Pipe:
    def close(self):
        print("pipe closed")


with closing(Pipe()):
    print("using pipe")
```

```output
went on {'apple': 3}
using pipe
pipe closed
```

```notes
4 = "The `KeyError` for the missing pear is swallowed, and the program goes on."
9 = "`Pipe` has `close` but is not a context manager."
14 = "`closing` calls `close` when the block ends."
```

## trap_without_finally.py

{{quiz:c3-trap-1}}

## incident_connection.log

{{quiz:c3-incident-1}}

# ExitStack and async with

- `ExitStack` is a stack of cleanups that you fill as you go.
- `enter_context` enters a manager and registers its exit.
- `async with` is the same idea for waiting code.

## ideia.md

```md
# ExitStack and async with
- When the number of resources is only known at run time, a fixed `with` does not fit. `ExitStack` fits.
- `stack.enter_context(cm)` enters `cm` and registers its exit. `stack.callback(fn, *args)` registers a plain function.
- On leaving the `with ExitStack()`, the cleanups run in reverse order: the last registered runs first.
- If one cleanup raises, the others still run.
- `async with` calls `__aenter__` and `__aexit__`, which may wait (`await`). It only works inside `async def`.
- Many async libraries open connections and sessions with `async with`.
- `ExitStack` has an async twin, `AsyncExitStack`, for the same job.
```

```notes
4 = "The order is the reverse of the registration, like a stack of plates."
6 = "Plain `with` does not wait: `async with` can."
```

## stack.py

```python
from contextlib import ExitStack

names = ["a.txt", "b.txt", "c.txt"]
with ExitStack() as stack:
    files = [stack.enter_context(open(name, "w")) for name in names]
    stack.callback(print, "callback ran")
    for number, handle in enumerate(files):
        handle.write(str(number))
    print([handle.closed for handle in files])
print([handle.closed for handle in files])
```

```output
[False, False, False]
callback ran
[True, True, True]
```

```notes
5 = "One file per name, however many names there are."
6 = "A callback is registered last, so it runs first."
9 = "Inside the block, all of them are still open."
10 = "After the `with`, the stack has closed all of them."
```

## async_with.py

```python
import asyncio


class Session:
    async def __aenter__(self):
        print("open session")
        return self

    async def __aexit__(self, exc_type, exc, tb):
        print("close session")


async def main():
    async with Session():
        await asyncio.sleep(0)
        print("working")


asyncio.run(main())
```

```output
open session
working
close session
```

```notes
5 = "The async version of `__enter__`."
9 = "The async version of `__exit__`."
14 = "`async with` calls the async pair, and the manager may wait."
```

# Extra: try/finally and `__del__`

- `with` is a `try`/`finally` that you do not write.
- `__del__` runs when the last reference goes away, which may be late.
- Do not count on `__del__` to tidy up.

## ideia.md

```md
# Extra: try/finally and `__del__`
- `with lock:` does what `lock.acquire()`, `try:` and `finally: lock.release()` do, in one line that nobody forgets.
- The pair that opens and closes lives in the manager, not in each caller.
- `__del__` runs when CPython drops the last reference, and other Pythons do it later or never.
- Any extra reference postpones it: a list, a cache, a traceback that holds the frame.
- At the end of the program, `__del__` is not guaranteed either.
- For cleanup, use `with`. A `__del__` is for the last resort and never for a plan.
- Rust runs `Drop` at a fixed point, the end of the scope (the C1 master `rust-smart-pointers`). Java has try-with-resources (the Java track's `exceptions`). In Python, `with` plays that role.
```

```notes
4 = "Other implementations may run it much later than CPython."
5 = "Whoever holds one more reference delays the cleanup."
8 = "The three languages solve the same problem with a block."
```

## finally_vs_with.py

```python
import threading

lock = threading.Lock()


def work():
    raise ValueError("boom")


try:
    with lock:
        work()
except ValueError:
    print("with:", lock.locked())
lock.acquire()
try:
    work()
except ValueError:
    print("no finally:", lock.locked())
```

```output
with: False
no finally: True
```

```notes
11 = "`with` released the lock even with the error."
15 = "Acquired by hand, with no `finally`."
19 = "Still locked: nobody released it."
```

## late_del.py

```python
class Handle:
    def __init__(self, name):
        self.name = name

    def __del__(self):
        print("cleanup", self.name)


first = Handle("one")
keeper = [first]
del first
print("name deleted")
keeper.clear()
print("list cleared")
```

```output
name deleted
cleanup one
list cleared
```

```notes
11 = "The name is gone, but the object lives on inside the list."
12 = "No cleanup yet: there is still a reference."
13 = "Only now does the last reference go, and `__del__` runs."
```

## incident_sessions.log

{{quiz:c5-incident-1}}
