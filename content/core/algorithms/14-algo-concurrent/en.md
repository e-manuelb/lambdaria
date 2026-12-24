+++
title = "Concurrent structures from the inside"
npc = "Watchmaker Cássia Compara"
hello = [
  "On this floor, eight apprentices write on the same scoreboard at the same time.",
  "With no rule, one spell wipes out another. Come and see how it happens.",
]
after = "Compare before you write. And when the queue gets tight, give each apprentice a sheet of their own."

[techniques.cas-loop]
name = "CAS loop"
desc = "Read, try to write only if the value has not changed and, if another thread wrote first, read again and retry, without blocking anyone (in Java, compareAndSet)."

[techniques.long-adder]
name = "Cells per thread"
desc = "A heavily contended counter adds into separate cells and joins them only on read (in Java, LongAdder); for an exact ID, a single counter (AtomicLong)."

[techniques.atomic-merge]
name = "One call on the map"
desc = "Check and write on a shared map go in one step, never checking and then writing separately (in Java, ConcurrentHashMap with merge or computeIfAbsent)."

[track_titles]
rust = "Concurrent structures in Rust"
python = "Concurrent structures in Python"
go = "Concurrent structures in Go"
kotlin = "Concurrent structures in Kotlin"
js-ts = "Concurrent structures in JavaScript/TypeScript"
+++

# count++ loses updates

- count++ is three steps, read, add and write: two threads read the same value and one write wipes out the other.
- A Spring controller and service are singletons: every mutable field is contended by all the request threads.
- Atomicity and visibility are two problems; volatile solves only visibility, so it doesn't save count++.

## ideia.md

```md
# count++ loses updates
A scoreboard with three doormen. Two look together: "42". Each one writes "43". One person vanishes from the count.
`count++` is that: **read, add, write**. Three steps, and another thread fits between them.
A Spring controller and service are **singletons**: a mutable field is contended by all the request threads.
There are two problems: **atomicity** (the three steps as one) and **visibility** (seeing what the other thread wrote).
`volatile` solves only visibility. count++ still loses increments.
```

```notes
5 = "For atomicity, Java has `AtomicLong` and `LongAdder`: the increment becomes a single operation. The next chapters show how."
6 = "Every read sees the latest write, but read-add-write is still three steps."
```

```panel
kind = "list"
title = "Dangerous state in a singleton"
caption = "The symptom is data that vanishes. It only shows up under load, never in a local test with one thread."
items = [
  "`private long counter` with `counter++`",
  "`HashMap` in a field",
  "`SimpleDateFormat` in a field",
]
```

## Scoreboard.java

```java
public class Scoreboard {
    public static void main(String[] a) {
        // count++ is read, add, write
        long scoreboard = 42;
        long t1 = scoreboard; // t1 reads 42
        long t2 = scoreboard; // t2 reads 42
        scoreboard = t1 + 1;  // t1 writes 43
        scoreboard = t2 + 1;  // t2 writes 43
        System.out.println("unprotected: " + scoreboard);
        System.out.println("expected:    44");
    }
}
```

```output
unprotected: 43
expected:    44
```

```notes
8 = "Written over: t1's increment vanished."
```

```rust name=scoreboard.rs
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};

fn main() {
    // count++ is read, add, write
    let scoreboard = AtomicU64::new(42);
    let t1 = scoreboard.load(SeqCst); // t1 reads 42
    let t2 = scoreboard.load(SeqCst); // t2 reads 42
    scoreboard.store(t1 + 1, SeqCst); // t1 writes 43
    scoreboard.store(t2 + 1, SeqCst); // t2 writes 43
    println!("unprotected: {}", scoreboard.load(SeqCst));
    println!("expected:    44");
}
```

```output
unprotected: 43
expected:    44
```

```notes
9 = "Written over: t1's increment vanished. Each call is atomic; the load-then-store pair is not."
```

```python name=scoreboard.py
# count++ is read, add, write
scoreboard = 42
t1 = scoreboard  # t1 reads 42
t2 = scoreboard  # t2 reads 42
scoreboard = t1 + 1  # t1 writes 43
scoreboard = t2 + 1  # t2 writes 43
print("unprotected:", scoreboard)
print("expected:    44")
```

```output
unprotected: 43
expected:    44
```

```notes
6 = "Written over: t1's increment vanished. The simulation shows the order that threads can fall into."
```

```go name=scoreboard.go
package main

import (
	"fmt"
	"sync/atomic"
)

func main() {
	// count++ is read, add, write
	var scoreboard atomic.Int64
	scoreboard.Store(42)
	t1 := scoreboard.Load()  // t1 reads 42
	t2 := scoreboard.Load()  // t2 reads 42
	scoreboard.Store(t1 + 1) // t1 writes 43
	scoreboard.Store(t2 + 1) // t2 writes 43
	fmt.Println("unprotected:", scoreboard.Load())
	fmt.Println("expected:    44")
}
```

```output
unprotected: 43
expected:    44
```

```notes
15 = "t1's increment vanished: each call is atomic, the pair is not."
```

```typescript name=scoreboard.ts
// count++ is read, add, write
let scoreboard = 42;
const pause = () => new Promise((done) => setImmediate(done));

async function point(): Promise<void> {
  const seen = scoreboard; // both calls read 42
  await pause(); // the other call runs here
  scoreboard = seen + 1; // both write 43
}

await Promise.all([point(), point()]);
console.log("unprotected:", scoreboard);
console.log("expected:    44");
```

```output
unprotected: 43
expected:    44
```

```notes
7 = "The await lets the other call in."
```

```kotlin name=scoreboard.kt
import java.util.concurrent.atomic.AtomicLong

fun main() {
    // count++ is read, add, write
    val scoreboard = AtomicLong(42)
    val t1 = scoreboard.get() // t1 reads 42
    val t2 = scoreboard.get() // t2 reads 42
    scoreboard.set(t1 + 1) // t1 writes 43
    scoreboard.set(t2 + 1) // t2 writes 43
    println("unprotected: ${scoreboard.get()}")
    println("expected:    44")
}
```

```output
unprotected: 43
expected:    44
```

```notes
9 = "t1's increment vanished: each call is atomic, the pair is not."
```

## incidente-contador.log

{{quiz:c1-incident-1}}

# Lock or CAS

- A lock (synchronized) lines the threads up: correct, but whoever waits is stuck.
- CAS writes only if the value is still what I read; it is a processor instruction, and incrementAndGet is a CAS loop.
- A failed CAS writes nothing: the thread reads again and retries. Nobody blocks, but under heavy contention the retries pile up.

## ideia.md

```md
# Lock or CAS
**Lock** (`synchronized`): only whoever holds the pen writes. Correct, but the others stand still in line.
**CAS** (Compare-And-Swap; in Java, `compareAndSet`): "it was 42, I'll put 43". If it changed, I read again.
It is a **CPU** (Central Processing Unit) instruction: compare and swap in one go.
`AtomicLong.incrementAndGet()` is a CAS loop: read, try to write value + 1, repeat if it fails.
No blocking and no context switch: with little contention, much faster than a lock.
```

```notes
4 = "On x86 it is LOCK CMPXCHG: compare and swap in memory in a single step."
```

```panel
kind = "flow"
title = "The incrementAndGet loop"
steps = [
  "read the value",
  "CAS(read, read + 1)",
  "failed",
  "succeeded",
]
```

## Cas.java

```java
import java.util.concurrent.atomic.AtomicLong;

public class Cas {
    static void p(Object o) { System.out.println(o); }

    public static void main(String[] a) {
        // CAS: writes only if it is still what was read
        var at = new AtomicLong(42);
        long l1 = at.get(), l2 = at.get();
        p("t1: " + at.compareAndSet(l1, l1 + 1));
        p("t2: " + at.compareAndSet(l2, l2 + 1));
        l2 = at.get(); // read again and retry
        p("t2: " + at.compareAndSet(l2, l2 + 1));
        p("with CAS: " + at.get());
    }
}
```

```output
t1: true
t2: false
t2: true
with CAS: 44
```

```notes
11 = "false: the value is already 43, not the 42 that t2 read. Nothing was written."
12 = "This is exactly what incrementAndGet does inside, in a loop."
```

# Mutex or atomic {track=rust}

- A lock (Mutex) lines the threads up: correct, but whoever waits is stuck. The data lives inside the Mutex, and you reach it only through the guard.
- CAS writes only if the value is still what I read: compare_exchange returns Ok(old value) or Err(value found). fetch_add does a plain add in one step.
- A failed CAS writes nothing: the loop takes the value from the Err and retries. Nobody blocks, but under heavy contention the retries pile up.

## ideia.md

```md
# Lock or CAS
**Lock** (`Mutex`): only whoever holds the guard writes. Correct, but the others stand still in line.
**CAS** (Compare-And-Swap; in Rust, `compare_exchange`): "it was 42, I'll put 43". If it changed, you get an `Err` with the value found.
It is a **CPU** (Central Processing Unit) instruction: compare and swap in one go.
`fetch_add` is already one atomic step. The CAS loop is for updates that are not an add, such as "set it if it is bigger".
No blocking and no context switch: with little contention, much faster than a lock.
```

```notes
3 = "The Err hands back the value that beat you, so the retry needs no new read."
4 = "On x86 it is LOCK CMPXCHG: compare and swap in memory in a single step."
```

```panel
kind = "flow"
title = "The compare_exchange loop"
steps = [
  "read the value",
  "compare_exchange(read, read + 1)",
  "Err(found): read again from it",
  "Ok: done",
]
```

## cas_loop.rs

```rust
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use std::thread;

fn main() {
    // CAS: writes only if it is still what was read
    let at = AtomicU64::new(42);
    let (l1, mut l2) = (at.load(SeqCst), at.load(SeqCst));
    println!("t1: {:?}", at.compare_exchange(l1, l1 + 1, SeqCst, SeqCst));
    println!("t2: {:?}", at.compare_exchange(l2, l2 + 1, SeqCst, SeqCst));
    l2 = at.load(SeqCst); // read again and retry
    println!("t2: {:?}", at.compare_exchange(l2, l2 + 1, SeqCst, SeqCst));
    println!("with CAS: {}", at.load(SeqCst));

    // 4 threads add 1000 times: CAS loop against a Mutex
    let total = AtomicU64::new(0);
    let locked = Mutex::new(0u64);
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..1000 {
                    let mut seen = total.load(SeqCst);
                    while let Err(now) =
                        total.compare_exchange_weak(seen, seen + 1, SeqCst, SeqCst)
                    {
                        seen = now; // someone wrote first, try again
                    }
                    *locked.lock().unwrap() += 1;
                }
            });
        }
    }); // the scope waits for the 4 threads
    println!("CAS loop: {} of 4000", total.load(SeqCst));
    println!("Mutex: {} of 4000", locked.lock().unwrap());
}
```

```output
t1: Ok(42)
t2: Err(43)
t2: Ok(43)
with CAS: 44
CAS loop: 4000 of 4000
Mutex: 4000 of 4000
```

```notes
10 = "Err(43): the value is already 43, not the 42 that t2 read. Nothing was written."
26 = "The Err carries the current value: no new load needed. The weak version may fail even when equal; inside a loop that is harmless."
```

# Lock, or compare and set {track=python}

- A Lock lines the threads up: correct, but whoever waits is stuck.
- Compare-and-set writes only if the value is still what I read. Python's stdlib has no atomic type with it: you build one with a tiny lock.
- A failed compare-and-set writes nothing: the loop reads again and retries. The slow part of the work stays outside the lock.

## ideia.md

```md
# Lock or compare and set
**Lock** (`threading.Lock`): only whoever holds it goes on. Correct, but the others stand still in line.
The **GIL** (Global Interpreter Lock) does not make `count += 1` one step: a thread switch can fall in the middle.
**CAS** (Compare-And-Swap): "it was 42, I'll put 43". If it changed, I get `False` and read again.
Processors have it as one instruction; in Python, a `compare_and_set` method holds a lock only for the comparison and the write.
```

```notes
3 = "A free-threaded build of CPython can run with the GIL off: the lock is needed there too."
```

```panel
kind = "flow"
title = "The compare_and_set loop"
steps = [
  "read the value",
  "compute the new one",
  "False: read again",
  "True: done",
]
```

## cas_loop.py

```python
from threading import Lock, Thread


class Cell:
    def __init__(self, value):
        self.value = value
        self._lock = Lock()  # plays the part of the CPU's CAS

    def compare_and_set(self, expected, new):
        with self._lock:
            if self.value != expected:
                return False
            self.value = new
            return True


# CAS: writes only if it is still what was read
at = Cell(42)
l1, l2 = at.value, at.value
print("t1:", at.compare_and_set(l1, l1 + 1))
print("t2:", at.compare_and_set(l2, l2 + 1))
l2 = at.value  # read again and retry
print("t2:", at.compare_and_set(l2, l2 + 1))
print("with CAS:", at.value)

# 4 threads add 1000 times each with a CAS loop
total = Cell(0)


def add_many():
    for _ in range(1000):
        seen = total.value
        while not total.compare_and_set(seen, seen + 1):
            seen = total.value  # someone wrote first


threads = [Thread(target=add_many) for _ in range(4)]
for t in threads:
    t.start()
for t in threads:
    t.join()
print(f"CAS loop: {total.value} of 4000")
```

```output
t1: True
t2: False
t2: True
with CAS: 44
CAS loop: 4000 of 4000
```

```notes
21 = "False: the value is already 43, not the 42 that t2 read. Nothing was written."
34 = "Read again after a failure: the next attempt expects the value that is there now."
```

# Lock or CompareAndSwap {track=go}

- A sync.Mutex lines the goroutines up: correct, but whoever waits is parked.
- CompareAndSwap writes only if the value is still what I read, and returns a bool. Add does a plain add in one step.
- A failed CompareAndSwap writes nothing: the loop loads again and retries. Nobody blocks, but under heavy contention the retries pile up.

## ideia.md

```md
# Lock or CAS
**Lock** (`sync.Mutex`): only whoever holds it goes on. Correct, but the other goroutines wait in line.
**CAS** (Compare-And-Swap; in Go, `CompareAndSwap` on an `atomic.Int64`): "it was 42, I'll put 43". If it changed, you get `false`.
It is a **CPU** (Central Processing Unit) instruction: compare and swap in one go.
`Add` is already one atomic step. The CAS loop is for updates that are not an add, such as "set it if it is bigger".
A failed CAS never parks the goroutine; with little contention it costs less than a lock.
```

```notes
3 = "`false` does not say what was found: call `Load` again before the next attempt."
4 = "On x86 it is LOCK CMPXCHG: compare and swap in memory in a single step."
```

```panel
kind = "flow"
title = "The CompareAndSwap loop"
steps = [
  "Load the value",
  "CompareAndSwap(seen, seen + 1)",
  "false: Load again",
  "true: done",
]
```

## cas_loop.go

```go
package main

import (
	"fmt"
	"sync"
	"sync/atomic"
)

func main() {
	// CAS: writes only if it is still what was read
	var at atomic.Int64
	at.Store(42)
	l1, l2 := at.Load(), at.Load()
	fmt.Println("t1:", at.CompareAndSwap(l1, l1+1))
	fmt.Println("t2:", at.CompareAndSwap(l2, l2+1))
	l2 = at.Load() // read again and retry
	fmt.Println("t2:", at.CompareAndSwap(l2, l2+1))
	fmt.Println("with CAS:", at.Load())

	// 4 goroutines add 1000 times: CAS loop against a Mutex
	var total atomic.Int64
	var mu sync.Mutex
	locked := 0
	var wg sync.WaitGroup
	for range 4 {
		wg.Go(func() {
			for range 1000 {
				for {
					seen := total.Load()
					if total.CompareAndSwap(seen, seen+1) {
						break // false: someone wrote first, try again
					}
				}
				mu.Lock()
				locked++
				mu.Unlock()
			}
		})
	}
	wg.Wait() // waits for the 4 goroutines
	fmt.Println("CAS loop:", total.Load(), "of 4000")
	fmt.Println("Mutex:", locked, "of 4000")
}
```

```output
t1: true
t2: false
t2: true
with CAS: 44
CAS loop: 4000 of 4000
Mutex: 4000 of 4000
```

```notes
15 = "false: the value is already 43, not the 42 that t2 read. Nothing was written."
29 = "Loaded on every turn: after a failure, the next attempt expects the value that is there now."
```

# Lock or compare and exchange {track=js-ts}

- In one thread, code with no await needs no lock; across an await, a promise chain works as one.
- Worker threads run in parallel and share only a SharedArrayBuffer, updated with Atomics.
- compareExchange writes only if the value is still what I read, and returns what it found.

## ideia.md

```md
# Lock or compare and exchange
A Node process runs your JavaScript on one **thread**: code with no `await` runs to the end, so it needs no lock.
Across an `await`, another request can run: read, wait and write is a race.
The usual **lock** there is a promise chain: each job starts after the one before it.
**Worker threads** do run in parallel. They copy ordinary objects; only a `SharedArrayBuffer` is shared.
**CAS** (Compare-And-Swap; here, `Atomics.compareExchange`): "if it is 42, write 43". It returns the value it found.
`Atomics.add` is already one atomic step. A CAS loop is for other updates.
```

```notes
4 = "The chain only orders what goes through it: a write made outside it is not held back."
6 = "The write happened if the value returned equals the one you expected."
```

```panel
kind = "flow"
title = "The compareExchange loop"
steps = [
  "Atomics.load the value",
  "compareExchange(seen, seen + 1)",
  "found another: start from it",
  "found seen: done",
]
```

## cas_loop.ts

```typescript
import { once } from "node:events";
import { Worker, isMainThread, workerData } from "node:worker_threads";

function add(slot: Int32Array): void {
  let seen = Atomics.load(slot, 0);
  for (;;) {
    const found = Atomics.compareExchange(slot, 0, seen, seen + 1);
    if (found === seen) return;
    seen = found; // someone wrote first, try again
  }
}

if (isMainThread) {
  // one thread, but await lets others in: a lock
  let tail: Promise<unknown> = Promise.resolve();
  const locked = (job: () => Promise<void>) => {
    const run = tail.then(job);
    tail = run.catch(() => {});
    return run;
  };
  let balance = 42;
  const deposit = async () => {
    const seen = balance;
    await new Promise((done) => setImmediate(done));
    balance = seen + 1;
  };
  await Promise.all([locked(deposit), locked(deposit)]);
  console.log("with the lock:", balance);

  // many threads: workers and shared memory
  const total = new Int32Array(new SharedArrayBuffer(4));
  const workers = [1, 2, 3, 4].map(
    () => new Worker(new URL(import.meta.url), { workerData: total }),
  );
  await Promise.all(workers.map((w) => once(w, "exit")));
  console.log(`CAS loop: ${total[0]} of 4000`);
} else {
  const total = workerData as Int32Array;
  for (let i = 0; i < 1000; i++) add(total);
}
```

```output
with the lock: 44
CAS loop: 4000 of 4000
```

```notes
9 = "The value found becomes the next expected one: no new load."
17 = "Each job is chained after the last one, so the second reads 43."
```

# Lock or CAS {track=kotlin}

- `synchronized` parks the thread that waits; a coroutine `Mutex` suspends the coroutine and frees the thread.
- CAS writes only if the value is still what I read; it is a processor instruction, and `incrementAndGet` is one atomic step.
- A failed CAS writes nothing: the loop reads again and retries. Nobody blocks, but under heavy contention the retries pile up.

## ideia.md

```md
# Lock or CAS
**Lock** (`synchronized`): only whoever holds it goes on. Correct, but the other threads stand still in line.
A coroutine **Mutex** (`withLock`) also lets one in at a time, but who waits gives its thread back.
**CAS** (Compare-And-Swap; on an `AtomicLong`, `compareAndSet`): "it was 42, I'll put 43". If it changed, you get `false`.
It is a **CPU** (Central Processing Unit) instruction: compare and swap in one go.
The CAS loop is for updates that are not an add, such as a multiplication; `updateAndGet { }` is that loop, ready-made.
A failed CAS parks nobody; with little contention it costs less than a lock.
```

```notes
4 = "`false` does not say what was found: read with `get` again before the next attempt."
5 = "On x86 it is LOCK CMPXCHG: compare and swap in memory in a single step."
```

```panel
kind = "flow"
title = "The compareAndSet loop"
steps = [
  "read the value",
  "compareAndSet(seen, seen + 1)",
  "false: read again",
  "true: done",
]
```

## cas_loop.kt

```kotlin
import java.util.concurrent.atomic.AtomicLong
import kotlin.concurrent.thread
import kotlinx.coroutines.*
import kotlinx.coroutines.sync.*

fun main() = runBlocking {
    // CAS: writes only if it is still what was read
    val at = AtomicLong(42)
    val l1 = at.get()
    var l2 = at.get()
    println("t1: ${at.compareAndSet(l1, l1 + 1)}")
    println("t2: ${at.compareAndSet(l2, l2 + 1)}")
    l2 = at.get() // read again and retry
    println("t2: ${at.compareAndSet(l2, l2 + 1)}")
    println("with CAS: ${at.get()}")

    // 4 threads add 1000 times with a CAS loop
    val total = AtomicLong()
    List(4) {
        thread {
            repeat(1000) {
                while (true) {
                    val seen = total.get()
                    if (total.compareAndSet(seen, seen + 1)) break
                    // false: someone wrote first, try again
                }
            }
        }
    }.forEach { it.join() }
    println("CAS loop: ${total.get()} of 4000")

    // 4 coroutines add 1000 times behind one Mutex
    val mutex = Mutex()
    var locked = 0
    coroutineScope {
        repeat(4) {
            launch(Dispatchers.Default) {
                repeat(1000) { mutex.withLock { locked++ } }
            }
        }
    }
    println("Mutex: $locked of 4000")
}
```

```output
t1: true
t2: false
t2: true
with CAS: 44
CAS loop: 4000 of 4000
Mutex: 4000 of 4000
```

```notes
12 = "false: the value is already 43, not the 42 that t2 read. Nothing was written."
23 = "Read on every turn: after a failure, the next attempt expects the value that is there now."
```

# AtomicLong or LongAdder

- With many cores on the same AtomicLong, the cache line bounces between them and most CAS attempts fail: the cost is cache coherence, not the addition.
- LongAdder gives each contending thread its own cell and adds up only on read; sum() is not an atomic snapshot.
- A metric that is written a lot and read little: LongAdder. A unique ID or an exact value right now: AtomicLong or a database sequence.

## ideia.md

```md
# When AtomicLong chokes
Each core's cache holds memory in 64-byte blocks: the **cache line**.
To write, the core must be the exclusive owner of the line, and it invalidates the others' copy.
Every CAS, even a failing one, asks for the line. With many cores, it bounces between them and most CAS attempts fail.
**LongAdder**: starts with a `base` field; when it detects contention, it creates **cells** and each thread adds into its own.
`sum()` walks the cells: cheap, but not an atomic snapshot while writes are going on.
```

```notes
5 = "Each cell has padding so it doesn't share a line with its neighbor: that is the defense against false sharing."
```

```panel
kind = "bars"
title = "8 threads × 1 million, 2-core machine"
caption = "Unprotected took 78 ms and lost 3.8 million. With 64 cores, the gap between AtomicLong and LongAdder grows a lot. Micrometer uses adders."
unit = "ms"
items = [
  { label = "synchronized", value = 478.0, color = "erro" },
  { label = "AtomicLong", value = 101.0, color = "num" },
  { label = "LongAdder", value = 92.0, color = "ok" },
]
```

## Counting.java

```java
import java.util.Set;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;

public class Counting {
    static void p(Object o) { System.out.println(o); }

    public static void main(String[] a) {
        var sum = new LongAdder();   // metric
        var seq = new AtomicLong();  // ID generator
        Set<Long> ids = ConcurrentHashMap.newKeySet();
        try (var ex = Executors
                .newFixedThreadPool(4)) {
            for (int i = 0; i < 4; i++)
                ex.submit(() -> {
                    for (int j = 0; j < 1000; j++) {
                        sum.increment();
                        ids.add(seq.incrementAndGet());
                    }
                });
        } // close() waits for the 4 threads
        p("LongAdder: " + sum.sum() + " of 4000");
        p("Distinct IDs: " + ids.size() + " of 4000");
    }
}
```

```output
LongAdder: 4000 of 4000
Distinct IDs: 4000 of 4000
```

```notes
17 = "increment() returns void: the LongAdder has no way to hand out a unique number on each call."
```

```panel
kind = "table"
title = "Which counter"
header = ["Need", "Use"]
rows = [
  ["a metric that is written a lot, read at each collection", "`LongAdder`"],
  ["next unique ID (Identifier)", "`AtomicLong.incrementAndGet()` or a database sequence"],
]
```

## incidente-ids.log

{{quiz:c3-incident-1}}

# AtomicU64 or per-thread cells {track=rust}

- With many cores on the same AtomicU64, the cache line bounces between them and most attempts wait: the cost is cache coherence, not the addition.
- The std has no LongAdder: you build one, with an array of cells aligned to the cache line, one per thread, summed only on read. The sum is not an atomic snapshot.
- A metric that is written a lot and read little: cells. A unique ID or an exact value right now: a single AtomicU64 with fetch_add, or a database sequence.

## ideia.md

```md
# When AtomicU64 chokes
Each core's cache holds memory in 64-byte blocks: the **cache line**.
To write, the core must be the exclusive owner of the line, and it invalidates the others' copy.
Every `fetch_add` asks for the line. With many cores, it bounces between them.
**Cells**: an array with one `AtomicU64` per thread, each aligned to 64 bytes with `#[repr(align(64))]`.
Each thread adds into its own cell. The read walks the cells: cheap, but not an atomic snapshot while writes are going on.
```

```notes
5 = "Without the alignment, neighboring cells would share a line and the threads would fight over it again: false sharing."
```

```panel
kind = "table"
title = "Which counter"
header = ["Need", "Use"]
rows = [
  ["a metric that is written a lot, read at each collection", "cells aligned per thread, summed on read"],
  ["next unique ID (Identifier)", "`AtomicU64::fetch_add` or a database sequence"],
]
```

## counters.rs

```rust
use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::thread;

// each cell on its own cache line
#[repr(align(64))]
struct Padded(AtomicU64);

fn main() {
    let cells: Vec<Padded> = (0..4).map(|_| Padded(AtomicU64::new(0))).collect(); // metric
    let seq = AtomicU64::new(0); // ID generator
    let ids = Mutex::new(HashSet::new());
    thread::scope(|s| {
        for t in 0..4 {
            let (cells, seq, ids) = (&cells, &seq, &ids);
            s.spawn(move || {
                for _ in 0..1000 {
                    cells[t].0.fetch_add(1, Relaxed);
                    let id = seq.fetch_add(1, Relaxed) + 1;
                    ids.lock().unwrap().insert(id);
                }
            });
        }
    }); // the scope waits for the 4 threads
    let total: u64 = cells.iter().map(|c| c.0.load(Relaxed)).sum();
    println!("Cells: {total} of 4000");
    println!("Distinct IDs: {} of 4000", ids.lock().unwrap().len());
}
```

```output
Cells: 4000 of 4000
Distinct IDs: 4000 of 4000
```

```notes
20 = "fetch_add returns the value before the add: each caller gets a different number. A cell cannot hand one out."
26 = "Exact here because the threads already ended. During the writes, it would not be."
```

## incidente-ids.log

{{quiz:c3-incident-2}}

# One counter, or one per thread {track=python}

- One lock for a counter that every thread writes: they all queue on it, and the queue costs more than the addition.
- One cell per thread (threading.local plus a list of the cells): each thread adds into its own and only the read walks them. The sum is not an atomic snapshot.
- A metric that is written a lot and read little: cells. A unique ID: one counter under a lock, or a database sequence.

## ideia.md

```md
# When one lock chokes
Every `with lock:` on the same counter makes the threads take turns.
**Cells**: each thread gets its own list of one number, kept in `threading.local`.
The list of cells is shared, so registering a new one takes the lock. Adding afterwards does not.
`sum()` walks the cells: cheap, but not an atomic snapshot while writes are going on.
For an exact number at this moment, keep a single counter and read it under the same lock that writes it.
```

```notes
3 = "`threading.local` gives each thread its own attributes under the same object name."
```

```panel
kind = "table"
title = "Which counter"
header = ["Need", "Use"]
rows = [
  ["a metric that is written a lot, read at each collection", "one cell per thread, summed on read"],
  ["next unique ID (Identifier)", "one counter under a lock, or a database sequence"],
]
```

## counters.py

```python
import threading


class CellCounter:
    def __init__(self):
        self._local = threading.local()
        self._cells = []
        self._lock = threading.Lock()  # for the list of cells

    def increment(self):
        cell = getattr(self._local, "cell", None)
        if cell is None:  # first time in this thread
            cell = self._local.cell = [0]
            with self._lock:
                self._cells.append(cell)
        cell[0] += 1

    def sum(self):
        with self._lock:
            return sum(cell[0] for cell in self._cells)


hits = CellCounter()  # metric
next_id = 0  # ID generator
id_lock = threading.Lock()
ids = []


def work():
    global next_id
    for _ in range(1000):
        hits.increment()
        with id_lock:
            next_id += 1
            mine = next_id
        ids.append(mine)


threads = [threading.Thread(target=work) for _ in range(4)]
for t in threads:
    t.start()
for t in threads:
    t.join()
print(f"Cells: {hits.sum()} of 4000")
print(f"Distinct IDs: {len(set(ids))} of 4000")
```

```output
Cells: 4000 of 4000
Distinct IDs: 4000 of 4000
```

```notes
35 = "Taken inside the lock: IDs never repeat. A cell cannot do that."
44 = "Exact here because the threads already ended. During the writes, it would not be."
```

## incidente-stats.log

{{quiz:c3-incident-3}}

# One atomic.Int64, or one cell per worker {track=go}

- Many cores on one atomic.Int64 fight over its cache line: the cost is coherence, not the addition.
- The standard library has no LongAdder: you build one with a padded cell per worker, summed on read. The sum is not an atomic snapshot.
- Written a lot and read little: cells. A unique ID or an exact value now: one atomic.Int64, or a database sequence.

## ideia.md

```md
# When atomic.Int64 chokes
Each core's cache holds memory in 64-byte blocks: the **cache line**.
To write, a core must own the line, invalidating the others' copy.
Every `Add` asks for it, so it bounces between cores.
**Cells**: a slice with one `atomic.Int64` per worker, each followed by 56 spare bytes so that it fills 64.
A goroutine has no ID to pick its cell: pass the worker's index in when you start it.
The read walks the cells: cheap, not atomic.
```

```notes
5 = "Without padding, neighbor cells share a line: false sharing."
```

```panel
kind = "table"
title = "Which counter"
header = ["Need", "Use"]
rows = [
  ["a metric that is written a lot, read at each collection", "padded cells, summed on read"],
  ["next unique ID (Identifier)", "`atomic.Int64` with `Add`, or a database sequence"],
]
```

## counters.go

```go
package main

import (
	"fmt"
	"sync"
	"sync/atomic"
)

// each cell on its own cache line: 8 bytes of count, 56 of padding
type cell struct {
	n atomic.Int64
	_ [56]byte
}

func main() {
	cells := make([]cell, 4) // metric
	var seq atomic.Int64     // ID generator
	var mu sync.Mutex
	ids := map[int64]bool{}
	var wg sync.WaitGroup
	for w := range 4 {
		wg.Go(func() {
			for range 1000 {
				cells[w].n.Add(1)
				id := seq.Add(1)
				mu.Lock()
				ids[id] = true
				mu.Unlock()
			}
		})
	}
	wg.Wait() // waits for the 4 goroutines
	total := int64(0)
	for i := range cells {
		total += cells[i].n.Load()
	}
	fmt.Println("Cells:", total, "of 4000")
	fmt.Println("Distinct IDs:", len(ids), "of 4000")
}
```

```output
Cells: 4000 of 4000
Distinct IDs: 4000 of 4000
```

```notes
25 = "Add returns the new value, unique per call; a cell cannot."
35 = "Exact here: the goroutines already ended."
```

## incidente-cota.log

{{quiz:c3-incident-4}}

# One shared slot, or one per worker {track=js-ts}

- Many workers on one slot fight for its cache line: the cost is coherence, not the addition.
- For a metric written a lot and read little, give each worker a slot of its own and sum on read.
- A unique ID needs one shared slot: Atomics.add hands each caller a different number.

## ideia.md

```md
# When one slot chokes
Each core's cache holds memory in 64-byte blocks: the **cache line**.
To write, a core must own the line, invalidating the others' copy.
**Cells**: one slot per worker in an `Int32Array`, 16 slots apart (64 bytes).
The read walks the cells: cheap, but not a snapshot while workers write.
`Atomics.add` returns the value before the add: each caller gets a different number.
An `Int32Array` holds 32-bit integers; a `BigInt64Array` holds 64-bit ones, as `bigint`.
```

```notes
4 = "Neighbor slots in one line would be fought over again: that is false sharing."
```

```panel
kind = "table"
title = "Which counter"
header = ["Need", "Use"]
rows = [
  ["a metric that is written a lot, read at each collection", "one slot per worker, summed on read"],
  ["next unique ID (Identifier)", "one slot and `Atomics.add`, or a database sequence"],
]
```

## counters.ts

```typescript
import { once } from "node:events";
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";

const STRIDE = 16; // 16 x 4 bytes: one cache line per cell

type Shared = { cells: Int32Array; seq: Int32Array; me: number };

if (isMainThread) {
  const cells = new Int32Array(new SharedArrayBuffer(4 * STRIDE * 4));
  const seq = new Int32Array(new SharedArrayBuffer(4)); // ID generator
  const jobs = [0, 1, 2, 3].map(async (me) => {
    const w = new Worker(new URL(import.meta.url), {
      workerData: { cells, seq, me },
    });
    const [ids] = await once(w, "message");
    return ids as number[];
  });
  const ids = new Set((await Promise.all(jobs)).flat());
  let total = 0;
  for (let me = 0; me < 4; me++) total += Atomics.load(cells, me * STRIDE);
  console.log(`Cells: ${total} of 4000`);
  console.log(`Distinct IDs: ${ids.size} of 4000`);
} else {
  const { cells, seq, me } = workerData as Shared;
  const mine: number[] = [];
  for (let i = 0; i < 1000; i++) {
    Atomics.add(cells, me * STRIDE, 1); // metric
    mine.push(Atomics.add(seq, 0, 1) + 1);
  }
  parentPort!.postMessage(mine);
}
```

```output
Cells: 4000 of 4000
Distinct IDs: 4000 of 4000
```

```notes
28 = "The old value plus one: no two calls get the same ID. A cell cannot do that."
20 = "Exact here: every worker had already sent its result."
```

## incidente-bytes.log

{{quiz:c3-incident-5}}

# AtomicLong or LongAdder {track=kotlin}

- Many cores on one AtomicLong fight over its cache line: the cost is cache coherence, not the addition.
- LongAdder gives contending threads separate cells and adds them up only on read; `sum()` is not an atomic snapshot.
- A metric that is written a lot and read little: LongAdder. A unique ID or an exact value right now: AtomicLong or a database sequence.

## ideia.md

```md
# When AtomicLong chokes
Each core's cache holds memory in 64-byte blocks: the **cache line**.
To write, the core must own the line, and it invalidates the others' copy.
Every CAS, even a failing one, asks for the line. With many cores, it bounces between them.
**LongAdder**: starts with a `base` field; under contention it creates **cells** and threads add into different ones.
`sum()` walks the cells: cheap, but not an atomic snapshot while writes are going on; `reset()` sets them to zero.
Coroutines on `Dispatchers.Default` run on several threads, so they contend like threads.
```

```notes
5 = "Each cell has padding so it doesn't share a line with its neighbor: that is the defense against false sharing."
```

```panel
kind = "table"
title = "Which counter"
header = ["Need", "Use"]
rows = [
  ["a metric that is written a lot, read at each collection", "`LongAdder`"],
  ["next unique ID (Identifier)", "`AtomicLong.incrementAndGet()` or a database sequence"],
]
```

## counters.kt

```kotlin
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.*
import kotlinx.coroutines.*

fun main() {
    val hits = LongAdder() // metric
    val seq = AtomicLong() // ID generator
    val ids = ConcurrentHashMap.newKeySet<Long>()
    runBlocking(Dispatchers.Default) {
        repeat(4) {
            launch {
                repeat(1000) {
                    hits.increment()
                    ids.add(seq.incrementAndGet())
                }
            }
        }
    } // returns when the 4 coroutines end
    println("LongAdder: ${hits.sum()} of 4000")
    println("Distinct IDs: ${ids.size} of 4000")
}
```

```output
LongAdder: 4000 of 4000
Distinct IDs: 4000 of 4000
```

```notes
13 = "`increment()` returns nothing: LongAdder has no way to hand out a unique number on each call."
18 = "`runBlocking` waits for its child coroutines, so both reads are exact."
```

## incidente-ids.log

{{quiz:c3-incident-6}}

# ConcurrentHashMap: lock the slot

- Hashtable and synchronizedMap lock the whole map; ConcurrentHashMap locks only the slot being touched and reads without a lock.
- An empty slot gets its 1st node by CAS; an occupied slot does synchronized only on its 1st node.
- Check and write go in one call (merge, computeIfAbsent, putIfAbsent): containsKey and then put has the same race as count++.

## ideia.md

```md
# Lock the drawer, not the room
A steel filing cabinet with drawers. `Hashtable` locks the room: one clerk at a time, even on different drawers.
**ConcurrentHashMap** (Java 8 onward) is an array of slots (bins), like HashMap.
Empty slot: the 1st node goes in by **CAS**, with no lock. Occupied slot: `synchronized` only on its 1st node.
`get` doesn't lock: the fields are `volatile` and see the latest published write.
Check and write go in **one call**: `merge`, `computeIfAbsent`, `putIfAbsent`.
`size()` is an estimate while writes are going on.
```

```notes
3 = "On resize, the threads that do put help transfer the slots."
6 = "The computeIfAbsent function runs with the slot locked: keep it short, and don't touch the map itself."
```

```panel
kind = "table"
title = "One lock for everything or one per slot"
header = ["", "Hashtable, synchronizedMap", "ConcurrentHashMap"]
rows = [
  ["write on different slots", "one at a time", "in parallel"],
  ["read", "waits for the lock", "no lock"],
  ["empty slot", "locks the map", "CAS, no lock"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## OneFetch.java

```java
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.LongAdder;

public class OneFetch {
    static final LongAdder fetches = new LongAdder();

    static long fetch(String currency) {
        fetches.increment();
        sleep(50); // slow API
        return 545;
    }

    public static void main(String[] a)
            throws Exception {
        var cache =
            new ConcurrentHashMap<String, Long>();
        inParallel(() -> cache
            .computeIfAbsent("EUR", OneFetch::fetch));
        System.out.println("API fetches: "
            + fetches.sum() + " of 8 requests");

        var count =
            new ConcurrentHashMap<Integer, Integer>();
        inParallel(() -> {
            for (int i = 0; i < 100_000; i++)
                count.merge(i % 1_000, 1, Integer::sum);
        });
        int total = count.values().stream()
            .mapToInt(Integer::intValue).sum();
        System.out.printf(Locale.US,
            "merge: %,d of 800,000%n", total);
    }

    // 8 threads start together, as on the page
    static void inParallel(Runnable r)
            throws InterruptedException {
        var start = new CountDownLatch(1);
        var ts = new ArrayList<Thread>();
        for (int i = 0; i < 8; i++) {
            ts.add(Thread.ofPlatform().start(() -> {
                try { start.await(); }
                catch (InterruptedException e) {}
                r.run();
            }));
        }
        start.countDown();
        for (Thread t : ts) t.join();
    }

    static void sleep(int ms) {
        try { Thread.sleep(ms); }
        catch (InterruptedException e) {}
    }
}
```

```output
API fetches: 1 of 8 requests
merge: 800,000 of 800,000
```

```notes
19 = "Atomic per key: the other 7 threads wait for the 1st load and get the same value."
27 = "8 threads × 100,000 over 1,000 keys: no count is lost."
```

# A map shared between threads {track=rust}

- The std has no concurrent map: the plain answer is a Mutex<HashMap> (or RwLock), one lock for the whole map.
- Sharding: a Vec of Mutex<HashMap>, and the key's hash picks the shard. Writes to different shards run in parallel.
- Check and write go in one locked step (entry on a guard you keep): lock, check, lock again and insert has the same race as count++.

## ideia.md

```md
# One lock, or one per shard
A steel filing cabinet with drawers. A `Mutex<HashMap>` locks the room: one clerk at a time, even on different drawers.
The std has no concurrent map: use a `Mutex<HashMap>`, or an `RwLock` when reads dominate.
**Sharding**: a `Vec` of `Mutex<HashMap>`, and the key's hash picks the drawer. Different drawers, in parallel.
The same key must always pick the same shard, or its data splits in two.
Check and write go in **one locked step**: `entry` on a guard you keep, never `contains_key` and then `insert` on two `lock()` calls.
```

```notes
3 = "An RwLock lets readers in together, but a writer still takes the whole map."
6 = "The guard holds the lock until it is dropped: keep it only as long as the check and the write."
```

```panel
kind = "table"
title = "One lock for everything or one per shard"
header = ["", "Mutex<HashMap>", "Sharded"]
rows = [
  ["write on different keys", "one at a time", "in parallel, if in other shards"],
  ["read", "waits for the lock", "waits only for its shard's lock"],
]
```

## armadilha.rs

{{quiz:c4-trap-2}}

## one_fetch.rs

```rust
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use std::thread;
use std::time::Duration;

static FETCHES: AtomicU64 = AtomicU64::new(0);

fn fetch(_currency: &str) -> u64 {
    FETCHES.fetch_add(1, SeqCst);
    thread::sleep(Duration::from_millis(50)); // slow API
    545
}

// 8 threads run the same job together
fn in_parallel(job: impl Fn() + Sync) {
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(&job);
        }
    });
}

fn main() {
    let cache = Mutex::new(HashMap::new());
    in_parallel(|| {
        let mut map = cache.lock().unwrap();
        map.entry("EUR").or_insert_with(|| fetch("EUR"));
    });
    println!("API fetches: {} of 8 requests", FETCHES.load(SeqCst));

    // 8 shards: the key picks the lock
    let shards: Vec<Mutex<HashMap<u32, u32>>> =
        (0..8).map(|_| Mutex::new(HashMap::new())).collect();
    in_parallel(|| {
        for i in 0..100_000 {
            let key = i % 1_000;
            let mut shard = shards[key as usize % 8].lock().unwrap();
            *shard.entry(key).or_insert(0) += 1;
        }
    });
    let total: u32 = shards
        .iter()
        .map(|s| s.lock().unwrap().values().sum::<u32>())
        .sum();
    println!("sharded: {total} of 800000");
}
```

```output
API fetches: 1 of 8 requests
sharded: 800000 of 800000
```

```notes
28 = "Atomic per key: the other 7 threads wait for the lock and find EUR already there."
46 = "8 threads x 100,000 over 1,000 keys: no count is lost."
```

# A dict shared between threads {track=python}

- The stdlib has no concurrent map: a plain dict plus a Lock that you take around every compound step.
- One method call on a dict may be safe on its own; "look, then write" is two calls, and another thread fits between them.
- Check and write go under one `with`: releasing the lock between the two has the same race as count += 1.

## ideia.md

```md
# Lock the whole step
A steel filing cabinet with one key. Whoever looks for a folder and files a new one must keep the key for both.
The stdlib has no concurrent map: share a `dict` and a `threading.Lock`.
`if key not in cache:` and `cache[key] = value` are two steps: they need the **same** `with` block.
`Counter` is a dict too: `count[key] += 1` reads and writes, so it goes under the lock.
```

```notes
3 = "Taking the lock in one `with` and writing in another protects each line, not the pair."
```

```panel
kind = "table"
title = "Compound steps on a shared dict"
header = ["Step", "Under one lock"]
rows = [
  ["load if missing", "check, load and store"],
  ["count one more", "read, add and store"],
]
```

## armadilha.py

{{quiz:c4-trap-3}}

## one_fetch.py

```python
import time
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from threading import Lock

fetches = []


def fetch(currency):
    fetches.append(currency)
    time.sleep(0.05)  # slow API
    return 545


cache = {}
cache_lock = Lock()


def rate(currency):
    with cache_lock:  # check and write, one step
        if currency not in cache:
            cache[currency] = fetch(currency)
        return cache[currency]


with ThreadPoolExecutor(max_workers=8) as pool:
    list(pool.map(rate, ["EUR"] * 8))
print(f"API fetches: {len(fetches)} of 8 requests")

count = Counter()
count_lock = Lock()


def tally(_):
    for i in range(10_000):
        with count_lock:
            count[i % 100] += 1


with ThreadPoolExecutor(max_workers=8) as pool:
    list(pool.map(tally, range(8)))
print(f"tally: {count.total():,} of 80,000")
```

```output
API fetches: 1 of 8 requests
tally: 80,000 of 80,000
```

```notes
20 = "The other 7 threads wait for the 1st load and find the value already there."
36 = "8 threads × 10,000 over 100 keys: no count is lost."
```

# A map shared between goroutines {track=go}

- A plain map is not safe for concurrent writes: the runtime can stop the program with fatal error: concurrent map writes, and recover does not catch it.
- A sync.Mutex beside the map locks the whole map; sync.Map is the ready-made one, and LoadOrStore checks and writes in one call.
- Check and write go in one locked step: lock, check, unlock, lock again and write has the same race as count++.

## ideia.md

```md
# Lock the whole step
A steel filing cabinet with one key. Whoever looks for a folder and files a new one must keep the key for both.
A Go **map** has no protection: two goroutines writing at once is a bug, and the runtime can kill the program.
The usual answer: the map and a `sync.Mutex` side by side, and every access goes through the lock.
**sync.Map** is safe without your lock; its `LoadOrStore` checks and writes in one call.
`if _, ok := cache[key]; !ok` and `cache[key] = value` are two steps: hold the **same** lock across both.
```

```notes
3 = "The message is `fatal error: concurrent map writes`, and `recover` does not catch it."
```

```panel
kind = "table"
title = "Compound steps on a shared map"
header = ["Step", "Under one lock"]
rows = [
  ["load if missing", "check, load and store"],
  ["count one more", "read, add and store"],
]
```

## armadilha.go

{{quiz:c4-trap-4}}

## one_fetch.go

```go
package main

import (
	"fmt"
	"sync"
	"sync/atomic"
	"time"
)

var fetches atomic.Int64

func fetch(currency string) int {
	fetches.Add(1)
	time.Sleep(50 * time.Millisecond) // slow API
	return 545
}

// 8 goroutines run the same job
func inParallel(job func()) {
	var wg sync.WaitGroup
	for range 8 {
		wg.Go(job)
	}
	wg.Wait()
}

func main() {
	var mu sync.Mutex
	cache := map[string]int{}
	inParallel(func() {
		mu.Lock() // check and write, one step
		defer mu.Unlock()
		if _, ok := cache["EUR"]; !ok {
			cache["EUR"] = fetch("EUR")
		}
	})
	fmt.Println("API fetches:", fetches.Load(), "of 8 requests")

	count := map[int]int{}
	inParallel(func() {
		for i := range 100_000 {
			mu.Lock()
			count[i%1_000]++
			mu.Unlock()
		}
	})
	total := 0
	for _, n := range count {
		total += n
	}
	fmt.Println("counted:", total, "of 800000")
}
```

```output
API fetches: 1 of 8 requests
counted: 800000 of 800000
```

```notes
31 = "Held across the check and the fetch: the other 7 goroutines wait and then find EUR."
43 = "8 goroutines x 100,000 over 1,000 keys: no count is lost."
```

# A Map between tasks and threads {track=js-ts}

- A Map lives in one thread: each get or set ends before other code runs, and a worker receives a copy.
- The gap is an await between looking and writing: other requests look too.
- For a slow load, store the promise before any await: later callers wait for the same load.

## ideia.md

```md
# Look and write without a gap
A steel filing cabinet with one clerk. Nobody interrupts her, unless she steps out to fetch a paper.
That is a `Map` in Node: `get` and `set` are safe on their own; an `await` between them is not.
For a slow load, `set` the **promise** before any `await`: later callers find it and wait.
Node has no concurrent `Map` for workers: each one gets a copy.
To share one, a single thread owns it and the others send it messages.
```

```notes
5 = "`postMessage` and `workerData` copy the value: a change in one side is not seen in the other."
```

```panel
kind = "table"
title = "Compound steps on a shared Map"
header = ["Step", "How"]
rows = [
  ["load if missing", "`get`, start the load and `set` the promise, with no `await` in between"],
  ["count one more", "`get` and `set` on one line, with no `await` in between"],
]
```

## armadilha.ts

{{quiz:c4-trap-5}}

## one_fetch.ts

```typescript
import { setTimeout as sleep } from "node:timers/promises";

let fetches = 0;

async function fetchRate(_currency: string): Promise<number> {
  fetches++;
  await sleep(50); // slow API
  return 545;
}

const cache = new Map<string, Promise<number>>();

function rate(currency: string): Promise<number> {
  let pending = cache.get(currency);
  if (pending === undefined) {
    pending = fetchRate(currency);
    cache.set(currency, pending); // no await before this
  }
  return pending;
}

await Promise.all(Array.from({ length: 8 }, () => rate("EUR")));
console.log(`API fetches: ${fetches} of 8 requests`);

const count = new Map<number, number>();
async function tally(): Promise<void> {
  for (let i = 0; i < 1000; i++) {
    const key = i % 10;
    await null; // other tasks run here
    count.set(key, (count.get(key) ?? 0) + 1);
  }
}
await Promise.all(Array.from({ length: 8 }, tally));
const total = [...count.values()].reduce((a, b) => a + b);
console.log(`counted: ${total} of 8000`);
```

```output
API fetches: 1 of 8 requests
counted: 8000 of 8000
```

```notes
17 = "Stored while still pending: the other 7 calls get the same promise."
29 = "The await comes before the read, not between read and write: no count is lost."
```

# ConcurrentHashMap: lock the slot {track=kotlin}

- `mutableMapOf` is not safe between threads; `Collections.synchronizedMap` locks the whole map. ConcurrentHashMap locks only the slot being written and reads without a lock.
- An empty slot gets its 1st node by CAS; an occupied slot does `synchronized` only on its 1st node.
- Check and write go in one call (`merge`, `computeIfAbsent`, `putIfAbsent`): check and then write has the same race as count++.

## ideia.md

```md
# Lock the drawer, not the room
A steel filing cabinet with drawers. `synchronizedMap` locks the room: one clerk at a time, even on different drawers.
Kotlin's `mutableMapOf` gives a `LinkedHashMap`: no protection at all between threads.
**ConcurrentHashMap** is an array of slots (bins). Empty slot: the 1st node goes in by **CAS**, with no lock. Occupied: `synchronized` only on its 1st node.
`get` doesn't lock: the fields are volatile and see the latest published write.
Check and write go in **one call**: `merge`, `computeIfAbsent`, `putIfAbsent`.
`size` is an estimate while writes are going on.
```

```notes
4 = "On resize, the threads that do put help transfer the slots."
6 = "The computeIfAbsent function runs with the slot locked: keep it short, and don't touch the map itself."
```

```panel
kind = "table"
title = "One lock for everything or one per slot"
header = ["", "synchronizedMap", "ConcurrentHashMap"]
rows = [
  ["write on different slots", "one at a time", "in parallel"],
  ["read", "waits for the lock", "no lock"],
  ["empty slot", "locks the map", "CAS, no lock"],
]
```

## armadilha.kt

{{quiz:c4-trap-6}}

## one_fetch.kt

```kotlin
import java.util.concurrent.*
import java.util.concurrent.atomic.LongAdder
import kotlin.concurrent.thread

val fetches = LongAdder()

fun fetch(currency: String): Long {
    fetches.increment()
    Thread.sleep(50) // slow API
    return 545
}

// 8 threads start together
fun inParallel(job: () -> Unit) {
    val start = CountDownLatch(1)
    val threads = List(8) {
        thread {
            start.await()
            job()
        }
    }
    start.countDown()
    threads.forEach { it.join() }
}

fun main() {
    val cache = ConcurrentHashMap<String, Long>()
    inParallel { cache.computeIfAbsent("EUR", ::fetch) }
    println("API fetches: ${fetches.sum()} of 8 requests")

    val count = ConcurrentHashMap<Int, Int>()
    inParallel {
        for (i in 0 until 100_000)
            count.merge(i % 1_000, 1, Int::plus)
    }
    println("merge: ${count.values.sum()} of 800000")
}
```

```output
API fetches: 1 of 8 requests
merge: 800000 of 800000
```

```notes
28 = "Atomic per key: the other 7 threads wait for the 1st load and get the same value."
34 = "8 threads x 100,000 over 1,000 keys: no count is lost."
```

# Deeper: what the interviewer digs into

- The computeIfAbsent function holds the slot: a slow load blocks other keys; the way out is a CompletableFuture per key or Caffeine's AsyncCache.
- A ConcurrentHashMap as a cache removes nothing: it needs a size limit and expiry, which it doesn't have.
- CAS checks the value, not the history: in ABA the value goes back to A and the CAS passes; the fix is a version stamp (AtomicStampedReference).

## incidente-cotacao.log

{{quiz:c5-incident-1}}

## aba.md

```md
# ABA: CAS checks the value, not the history
T1 reads **A**. T2 swaps A for B and then B back for A. T1's CAS sees A and passes.
On a counter it is harmless: 5 is 5.
On a lock-free stack with reused nodes, "the top is still X" doesn't guarantee the same next node: the CAS corrupts the stack.
Fix: a **version stamp** that only grows. `AtomicStampedReference` does the CAS on the reference and the int together.
A story that sounds senior: ConcurrentHashMap was not always per-slot.
```

```notes
6 = "Java 7 had 16 fixed segments with ReentrantLock (concurrencyLevel); Java 8 replaced them with CAS and a lock per slot."
```

```panel
kind = "table"
title = "Pick the structure"
header = ["Need", "Use"]
rows = [
  ["a shared sorted map", "`ConcurrentSkipListMap`"],
  ["a list that is read a lot and rarely changed", "`CopyOnWriteArrayList`"],
  ["a shared map", "`ConcurrentHashMap`, never `Hashtable`"],
]
```

# Deeper: slow loads, caches and ABA {track=rust}

- A slow load inside entry().or_insert_with holds the map's lock: every other key waits. The way out is a cell per key (Arc<OnceLock<V>>) that loads outside the map's lock.
- A HashMap as a cache removes nothing: it needs a size limit and expiry, which the std doesn't have (a crate like moka has both).
- CAS checks the value, not the history: in ABA the value goes back to A and the CAS passes; the fix is a version stamp packed with the value.

## incidente-cotacao.log

{{quiz:c5-incident-2}}

## aba.md

```md
# ABA: CAS checks the value, not the history
T1 reads **A**. T2 swaps A for B and then B back for A. T1's `compare_exchange` sees A and passes.
On a counter it is harmless: 5 is 5.
On a lock-free stack with reused nodes, "the top is still X" doesn't guarantee the same next node: the CAS corrupts the stack.
Fix: a **version stamp** that only grows, packed with the value in one `AtomicU64` (say 32 bits each) and compared together. The std has no stamped reference.
The usual safe way out is not to go lock-free by hand: a `Mutex`, or a tested crate.
```

```notes
4 = "A freed node's address can be handed to a new node: the CAS sees the same address and passes."
5 = "The stamp changes on every write, so A, B, A no longer looks like A."
```

```panel
kind = "table"
title = "Pick the structure"
header = ["Need", "Use"]
rows = [
  ["a shared map", "`Mutex<HashMap>`, sharded when it contends"],
  ["a shared sorted map", "`Mutex<BTreeMap>`"],
  ["a value computed once and read by all", "`OnceLock`"],
]
```

# Deeper: slow loads, caches and versions {track=python}

- A slow load inside the one lock makes every other key wait. The way out: the lock only finds or creates a Future for the key, and the load runs outside it.
- A dict as a cache removes nothing: it needs a size limit and expiry. `functools.lru_cache` limits the size and has no expiry.
- A compare-and-set checks the value, not the history: in ABA the value goes back to A and it passes; the fix is a version number beside the value.

## incidente-cotacao.log

{{quiz:c5-incident-3}}

## versions.md

```md
# ABA: compare and set checks the value, not the history
T1 reads **A**. T2 swaps A for B and then B back for A. T1's `compare_and_set` sees A and passes.
On a counter it is harmless: 5 is 5.
On a free list whose slots are reused, "the head is still slot 7" does not say what slot 7 points to now.
Fix: keep `(value, version)` together and add one to the version on every write; compare both.
```

```notes
4 = "A Future is a box for a result that is not there yet: whoever arrives later waits on it."
```

```panel
kind = "table"
title = "Pick the tool"
header = ["Need", "Use"]
rows = [
  ["a shared map", "`dict` and one `Lock`"],
  ["a value loaded once and awaited by many", "one `Future` per key"],
  ["a bounded memo of a pure function", "`functools.lru_cache`"],
]
```

# Deeper: slow loads, caches and ABA {track=go}

- A slow load under the cache's mutex makes every other key wait. A way out: singleflight (golang.org/x/sync), which runs one load per key in flight, outside that mutex.
- A map as a cache removes nothing: it needs a size limit and expiry, which it doesn't have.
- CAS checks the value, not the history: in ABA the value goes back to A and the CAS passes; the fix is a version stamp packed with the value.

## incidente-cotacao.log

{{quiz:c5-incident-4}}

## aba.md

```md
# ABA: CAS checks the value, not the history
T1 reads **A**. T2 swaps A for B and then B back for A. T1's `CompareAndSwap` sees A and passes.
On a counter it is harmless: 5 is 5.
On a free list that reuses slots, "the head is still slot 7" does not say what slot 7 points to now.
Fix: a **version stamp** that only grows, packed with the value in one `atomic.Uint64` (say 32 bits each) and compared together.
The usual safe way out is not to go lock-free by hand: a `sync.Mutex`, or a tested package.
```

```notes
4 = "Slots are array positions: a freed one can be handed out again under the same number."
5 = "The stamp changes on every write, so A, B, A no longer looks like A."
```

```panel
kind = "table"
title = "Pick the tool"
header = ["Need", "Use"]
rows = [
  ["a shared map", "a map and a `sync.Mutex`"],
  ["a value computed once and read by all", "`sync.OnceValue`"],
  ["a slow load that many ask for at once", "`singleflight.Group`"],
]
```

# Deeper: slow loads, caches and versions {track=js-ts}

- A cached promise that rejects stays in the Map: every later caller gets the same error until you delete it.
- A Map as a cache removes nothing: it needs a size limit and expiry. It keeps keys in insertion order.
- compareExchange checks the value, not the history: in ABA the value goes back to A and it passes.

## incidente-cotacao.log

{{quiz:c5-incident-5}}

## versions.md

```md
# ABA: compare and exchange checks the value, not the history
T1 reads **A**. T2 swaps A for B and then back to A. T1's `compareExchange` sees A and passes.
On a counter it is harmless: 5 is 5.
On a free list that reuses slots, "the head is still slot 7" does not say what slot 7 points to now.
Fix: a **version stamp** that only grows, packed with the value in one `BigInt64Array` slot and compared together.
The usual safe way out is not to go lock-free by hand: let one thread own the structure.
```

```notes
4 = "Slots are array positions: a freed one can be handed out again under the same number."
5 = "The stamp changes on every write, so A, B, A no longer looks like A."
```

```panel
kind = "table"
title = "Pick the tool"
header = ["Need", "Use"]
rows = [
  ["a shared map", "a `Map` in one owner thread"],
  ["a value loaded once and awaited by many", "one promise per key"],
  ["data tied to the life of an object", "`WeakMap`"],
]
```

# Deeper: slow loads, caches and ABA {track=kotlin}

- The computeIfAbsent function holds the slot: a slow load blocks other keys; the way out is a `Deferred` per key (or a CompletableFuture, or Caffeine's AsyncCache).
- A ConcurrentHashMap as a cache removes nothing: it needs a size limit and expiry, which it doesn't have.
- CAS checks the value, not the history: in ABA the value goes back to A and the CAS passes; the fix is a version stamp (AtomicStampedReference).

## incidente-cotacao.log

{{quiz:c5-incident-6}}

## aba.md

```md
# ABA: CAS checks the value, not the history
T1 reads **A**. T2 swaps A for B and then B back for A. T1's CAS sees A and passes.
On a counter it is harmless: 5 is 5.
On a lock-free stack with reused nodes, "the top is still X" doesn't guarantee the same next node: the CAS corrupts the stack.
Fix: a **version stamp** that only grows. `AtomicStampedReference` does the CAS on the reference and the int together.
It compares references, not `equals`: watch out with boxed numbers.
```

```notes
5 = "You read both, `reference` and `stamp`, and the swap asks that both still be there."
```

```panel
kind = "table"
title = "Pick the structure"
header = ["Need", "Use"]
rows = [
  ["a shared sorted map", "`ConcurrentSkipListMap`"],
  ["a list that is read a lot and rarely changed", "`CopyOnWriteArrayList`"],
  ["a shared map", "`ConcurrentHashMap`, never `Hashtable`"],
]
```
