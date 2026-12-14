+++
title = "Threads and the GIL"
npc = "Master Iolanthe Weft"
hello = [
  "Pull one thread and the whole cloth moves. Here every thread is mine to count, and none of them is allowed to guess.",
  "Today you start threads and wait for them, learn what the GIL really lets them do, mend a race with a lock, and pass work along a queue.",
]
after = "Well woven. Join before you read, keep CPU work off threads, lock every shared update, and let a queue carry the work."

[techniques.join-before-reading-results]
name = "Join threads before reading results"
desc = "A thread's result exists only after it finishes. Call `join()` on every thread, then read what they wrote, and print in a fixed order instead of from inside the threads."

[techniques.threads-for-waiting-not-computing]
name = "Threads for I/O, processes for CPU"
desc = "A thread that waits lets go of the GIL, so waits overlap. Pure Python computing holds the GIL, so more threads add no speed: use processes or a free-threaded build."

[techniques.lock-around-shared-updates]
name = "A `Lock` around shared updates"
desc = "`counter += 1` is read, add and write. Wrap every read-modify-write of shared data in `with lock:`, with one lock for all the threads that touch it."

[techniques.queue-between-producer-and-consumer]
name = "A `Queue` between producer and consumer"
desc = "Pass work through a `queue.Queue` instead of a shared list. It does its own locking, keeps the order, and a sentinel or an `Event` tells the consumer to stop."
+++

# Threads: start and join

- `Thread` builds, `start()` runs, `join()` waits.
- A result is safe to read only after the `join()`.
- A thread that fails does not tell the caller.

## ideia.md

```md
# Threads: start and join
- `threading.Thread(target=fn, args=(...))` builds a thread. `start()` begins it, and `join()` waits until it ends.
- Threads share the memory of the program, so a thread can write into a list that the main thread owns.
- Read a result only after `join()`. Before it, the thread may not have written anything yet.
- Do not print from several threads. Give each thread its own slot, join them all, then print in slot order.
- An exception that nothing catches inside a thread ends only that thread. `join()` still returns normally.
- Compare: in Rust, `join` hands the thread's result, or its panic, back to the caller. See the Rust track master `rust-threads-send-sync`.
- See the Python docs, "threading".
```

```notes
3 = "A thread writes where the main thread can see it: that is both the use and the danger."
4 = "No `join()` yet means no guarantee that the result is there."
5 = "Slots keep the order fixed, whichever thread ends first."
```

## fetch_all.py

```python
import threading


def prepare(item, slot, results):
    results[slot] = f"{item}: ready"


items = ["rope", "lamp", "map"]
results = [None] * len(items)
threads = []
for slot, item in enumerate(items):
    thread = threading.Thread(target=prepare, args=(item, slot, results))
    thread.start()
    threads.append(thread)

for thread in threads:
    thread.join()

for line in results:
    print(line)
print(sum(t.is_alive() for t in threads), "threads still running")
```

```output
rope: ready
lamp: ready
map: ready
0 threads still running
```

```notes
5 = "Each thread writes its own slot, so no two threads touch the same place."
12 = "`target` is the function and `args` its arguments. Nothing runs yet."
13 = "`start()` begins the thread."
17 = "`join()` waits until the thread ends. Read `results` only after it."
20 = "Printing happens here, in slot order, so speed never changes the output."
```

## thread_error.py

```python
import threading

caught = []


def record(args):
    caught.append((args.thread.name, args.exc_type.__name__, str(args.exc_value)))


threading.excepthook = record


def risky():
    raise ValueError("lantern broke")


worker = threading.Thread(target=risky, name="worker-1")
worker.start()
worker.join()
print("join returned normally")
print(caught)
```

```output
join returned normally
[('worker-1', 'ValueError', 'lantern broke')]
```

```notes
10 = "`excepthook` runs in the failing thread. By default it prints a traceback to stderr."
14 = "This error ends the worker thread, not the program."
19 = "`join()` returns as if all went well: the caller is not told."
```

## incident_results.log

{{quiz:c1-incident-1}}

# The GIL: I/O-bound and CPU-bound

- The GIL lets one thread run Python bytecode at a time.
- A waiting thread lets go of it, so waits overlap.
- Pure Python computing does not speed up with threads.

## ideia.md

```md
# The GIL: I/O-bound and CPU-bound
- CPython has a global interpreter lock, the GIL: only one thread runs Python bytecode at any moment.
- The running thread is asked to hand the lock over after a switch interval, 5 ms by default (`sys.getswitchinterval()`).
- A thread that waits on a sleep, a socket, a lock or a queue lets go of the GIL while it waits, so other threads run.
- I/O-bound work spends most of its time waiting. Threads help, because the waits overlap.
- CPU-bound work spends it computing in Python. Eight jobs of a million steps are still eight million steps, run one after another: eight threads gain nothing.
- For CPU-bound work use processes (a later master), or a free-threaded build (the extra chapter).
- See the Python docs, "Glossary", global interpreter lock.
```

```notes
2 = "Only one thread holds it at a time. The others wait their turn."
4 = "A blocked thread is not running Python, so it does not need the lock."
7 = "Processes get one GIL each."
```

## turns.py

```python
import sys
import threading

print(sys.getswitchinterval())
sys.setswitchinterval(0.01)
print(sys.getswitchinterval())

gate = threading.Barrier(4)
arrived = []


def wait_at_gate(name):
    arrived.append(name)
    gate.wait()


threads = [threading.Thread(target=wait_at_gate, args=(n,)) for n in "abcd"]
for thread in threads:
    thread.start()
for thread in threads:
    thread.join()
print(sorted(arrived), "passed the gate together")
```

```output
0.005
0.01
['a', 'b', 'c', 'd'] passed the gate together
```

```notes
4 = "After this many seconds the running thread is asked to give the GIL up."
14 = "A thread blocked here does not hold the GIL, so the others can still run."
22 = "The barrier opens only when four threads wait at once."
```

## incident_resize.log

{{quiz:c2-incident-1}}

# Races and Lock

- `counter += 1` is several instructions.
- A thread switch between them loses an update.
- `with lock:` lets one thread at a time through.

## ideia.md

```md
# Races and Lock
- `counter += 1` is one line, but `dis` shows that it reads the value, adds one and writes it back: separate instructions.
- A thread switch can land between the read and the write. Two threads read 7 and both write 8: one update is lost.
- Whether it happens depends on timing, version and load. A program can pass its tests for months and fail in production. Reason about the race: do not count on printing it.
- A `Lock` lets one thread at a time into a block. `with lock:` takes it and always releases it, even on an error.
- Every thread that touches the shared value must use the same lock, and reads that feed a write too.
- Keep the locked block short: no I/O and no waiting inside it.
- The GIL does not make `+=` safe. See the Python docs, "threading", Lock Objects.
```

```notes
2 = "Read, add, write: three steps that another thread can split."
3 = "The lost update is explained, not printed: it does not appear on every run."
5 = "`with` frees the lock on every path, as in the context managers master."
6 = "Two different locks protect nothing from each other."
```

## steps.py

```python
import dis

counter = 0


def bump():
    global counter
    counter += 1


dis.dis(bump)
```

```output
  6           RESUME                   0

  8           LOAD_GLOBAL              0 (counter)
              LOAD_SMALL_INT           1
              BINARY_OP               13 (+=)
              STORE_GLOBAL             0 (counter)
              LOAD_COMMON_CONSTANT     7 (None)
              RETURN_VALUE
```

```notes
8 = "One line of source, but read, add and write are separate instructions."
11 = "`dis.dis` prints the bytecode of the function: what the interpreter runs."
```

## with_lock.py

```python
import threading

counter = 0
lock = threading.Lock()


def bump_many(times):
    global counter
    for _ in range(times):
        with lock:
            counter += 1


threads = [threading.Thread(target=bump_many, args=(10_000,)) for _ in range(4)]
for thread in threads:
    thread.start()
for thread in threads:
    thread.join()
print(counter)
```

```output
40000
```

```notes
4 = "One lock, shared by every thread that touches `counter`."
10 = "Only one thread at a time gets past this line. The others wait."
11 = "Read, add and write now happen with no other thread in between."
19 = "Always 40000: four threads, 10 000 updates each."
```

## unlocked_trap.py

{{quiz:c3-trap-1}}

## incident_lost.log

{{quiz:c3-incident-1}}

# Queue and Event

- `queue.Queue` passes work between threads and locks itself.
- `get()` waits while the queue is empty.
- A sentinel or an `Event` tells a consumer to stop.

## ideia.md

```md
# Queue and Event
- `queue.Queue` is a first-in, first-out line between threads. It does its own locking: `put` adds, `get` takes.
- `get()` waits while the queue is empty. Producers and consumers talk through it, instead of sharing a list.
- To stop a consumer, put a sentinel such as `None` in the queue, or use a `threading.Event`.
- `stop.set()` flips an `Event` for every thread that checks `stop.is_set()`. Pair it with `get(timeout=...)` so the loop wakes up to check.
- `task_done()` marks an item as handled, and `join()` on the queue waits until every item is done.
- Compare: Lambdaria's server gives each room one task that owns the state and receives messages in an inbox (ADR 010, `crates/server/src/room.rs`). It is the same idea, in Rust.
- See the Python docs, "queue".
```

```notes
2 = "No lock of yours is needed around `put` and `get`."
3 = "A blocked `get()` is the usual reason a worker never exits."
5 = "Waking up on a timeout lets the thread notice the event."
```

## pipeline.py

```python
import queue
import threading

jobs = queue.Queue()
squares = []


def producer():
    for n in range(1, 6):
        jobs.put(n)
    jobs.put(None)


def consumer():
    while True:
        n = jobs.get()
        if n is None:
            break
        squares.append(n * n)


workers = [threading.Thread(target=producer), threading.Thread(target=consumer)]
for worker in workers:
    worker.start()
for worker in workers:
    worker.join()
print(squares)
```

```output
[1, 4, 9, 16, 25]
```

```notes
10 = "`put` adds to the back. The queue does its own locking."
11 = "`None` is the sentinel: nothing else is coming."
16 = "`get` waits when the queue is empty, and returns items in the order they were put."
18 = "The sentinel ends the loop, and with it the thread."
27 = "One producer and one consumer keep the order: first in, first out."
```

## stop_event.py

```python
import queue
import threading

inbox = queue.Queue()
stop = threading.Event()
handled = []


def worker():
    while not stop.is_set():
        try:
            name = inbox.get(timeout=0.05)
        except queue.Empty:
            continue
        handled.append(name.upper())
        inbox.task_done()


thread = threading.Thread(target=worker)
thread.start()
for name in ["ana", "bo", "cy"]:
    inbox.put(name)
inbox.join()
stop.set()
thread.join()
print(handled, thread.is_alive())
```

```output
['ANA', 'BO', 'CY'] False
```

```notes
10 = "The loop checks the event before each turn."
12 = "After 0.05 s with nothing to take, `get` raises `Empty` and the loop checks `stop` again."
16 = "Tells the queue that this item is fully handled."
23 = "`join()` on a queue waits until every item put was marked done."
24 = "`set()` flips the event for every thread that watches it."
```

## incident_stuck.log

{{quiz:c4-incident-1}}

# Extra: free-threaded CPython

- A free-threaded build runs without the GIL.
- PEP 703 made it possible and PEP 779 made it supported.
- Locks and queues stay necessary.

## ideia.md

```md
# Extra: free-threaded CPython
- PEP 703 made the GIL optional, and PEP 779 made the free-threaded build officially supported (Python 3.14).
- It is a separate build, with its own interpreter. `sys._is_gil_enabled()` says whether the GIL is on, and `Py_GIL_DISABLED` says which build it is.
- In that build threads run Python code on several cores at once, so CPU-bound threads can finally speed up.
- Your code keeps its rules. A race that the GIL hid by luck can show up there, so locks and queues stay.
- An extension module that does not declare support can turn the GIL back on when it is imported.
- The Python of these lessons is the usual build: the examples run with the GIL.
- See the Python docs, "Python support for free threading", and PEP 703.
```

```notes
3 = "The question goes to the running interpreter, not to the machine."
5 = "No GIL does not mean no races: it only removes a mask."
7 = "That is why the examples show what this build answers."
```

## build.py

```python
import sys
import sysconfig

print("GIL enabled:", sys._is_gil_enabled())
print("free-threaded build:", sysconfig.get_config_var("Py_GIL_DISABLED"))
print(sys.version_info[:2])
```

```output
GIL enabled: True
free-threaded build: 0
(3, 15)
```

```notes
4 = "`sys._is_gil_enabled()` tells whether the GIL is on in this running interpreter."
5 = "The value is 1 in a free-threaded build and 0 in the usual one."
```

## try_gil_off.py

```python
import subprocess
import sys

result = subprocess.run(
    [sys.executable, "-X", "gil=0", "-c", "print('started')"],
    capture_output=True,
    text=True,
)
print("failed:", result.returncode != 0)
print("stdout:", repr(result.stdout))
print(result.stderr.splitlines()[0])
```

```output
failed: True
stdout: ''
Fatal Python error: config_read_gil: Disabling the GIL is not supported by this build
```

```notes
5 = "`-X gil=0` asks a new interpreter to run without the GIL."
11 = "The usual build refuses to start with that option, and says so."
```
