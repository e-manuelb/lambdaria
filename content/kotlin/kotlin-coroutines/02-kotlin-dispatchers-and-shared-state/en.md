+++
title = "Dispatchers and shared state"
npc = "Master Orsa Vento"
hello = [
  "Welcome to the windy dock. Every crate here needs a crane, and a good harbour master knows which crane fits which crate.",
  "Today you learn where coroutines run, what happens when one of them blocks a thread, and how to keep many hands from spoiling one shared tally.",
]
after = "Well done. Put the heavy waiting on the right crane, give each scarce resource a limit, and never let two hands write the same tally unguarded."

[techniques.pick-the-dispatcher-for-the-work]
name = "Pick the dispatcher for the work"
desc = "Use `Dispatchers.Default` for work that computes and `Dispatchers.IO` for work that waits on files, sockets or a database. `withContext` moves a block to another dispatcher and brings the value back."

[techniques.blocking-work-goes-to-io]
name = "Blocking work goes to `Dispatchers.IO`"
desc = "A blocking call such as `Thread.sleep` or a plain JDBC query keeps its thread, and with few threads it stalls other coroutines. Wrap it in `withContext(Dispatchers.IO)`, or use a suspending API such as `delay`."

[techniques.bound-a-resource-with-limited-parallelism]
name = "Bound a resource with `limitedParallelism`"
desc = "`dispatcher.limitedParallelism(n)` is a view that never runs more than `n` coroutines at once. Use it for a pool of connections or a service that takes only a few calls, and let the extra coroutines wait."

[techniques.guard-shared-state-with-mutex-or-atomic]
name = "Guard shared state with a `Mutex` or an atomic"
desc = "A plain `count++` from many coroutines on a multi-threaded dispatcher loses updates. Use an atomic type for one counter, a `Mutex` when several values change together, or let one coroutine at a time own the state."
+++

# Dispatchers and withContext

- A dispatcher is the part of a coroutine's context that picks the threads.
- `Default` is for work that computes, `IO` for work that waits, and `Unconfined` is a special case.
- `withContext` runs a block on another dispatcher and gives back its value.

## ideia.md

```md
# Dispatchers and withContext
- A coroutine runs on a dispatcher, the part of its context that picks the threads.
- `Dispatchers.Default` is a pool sized for work that computes. `Dispatchers.IO` is meant for calls that wait, such as files and sockets. Both borrow threads from the same shared pool.
- `Dispatchers.Unconfined` starts in the caller's thread. After a pause it continues in whatever thread resumed it, so it is for special cases, not for app code.
- `withContext(dispatcher) { ... }` runs the block on that dispatcher, waits, and gives back the block's value.
- When the block ends, the caller goes on in its own dispatcher.
- `runBlocking` runs on the thread that called it. Here that is `main`.
- See the Kotlin docs, "Coroutine context and dispatchers".
```

```notes
3 = "`Default` and `IO` are two names over one pool of threads."
4 = "`Unconfined` follows the thread that resumes it."
5 = "`withContext` returns the value of its block."
6 = "The caller comes back to its own dispatcher afterwards."
```

## where_it_runs.kt

```kotlin
import kotlinx.coroutines.*

fun place(): String {
    val name = Thread.currentThread().name
    return when {
        name == "main" -> "main"
        name.startsWith("DefaultDispatcher-worker") -> "pool"
        else -> "other"
    }
}

fun main() = runBlocking {
    println("start: ${place()}")
    println("default: ${withContext(Dispatchers.Default) { place() }}")
    println("io: ${withContext(Dispatchers.IO) { place() }}")
    println("back: ${place()}")
}
```

```output
start: main
default: pool
io: pool
back: main
```

```notes
13 = "`runBlocking` runs on `main`."
14 = "The block runs on the shared pool."
15 = "`IO` uses the same pool, with room to grow."
16 = "After `withContext`, the caller is back on `main`."
```

## unconfined.kt

```kotlin
import kotlinx.coroutines.*

fun place(): String {
    val name = Thread.currentThread().name
    return when {
        name == "main" -> "main"
        name.startsWith("DefaultDispatcher-worker") -> "pool"
        else -> "other"
    }
}

fun main() = runBlocking {
    val job = launch(Dispatchers.Unconfined) {
        println("before the pause: ${place()}")
        delay(10)
        println("after the pause: ${place()}")
    }
    job.join()
}
```

```output
before the pause: main
after the pause: other
```

```notes
13 = "`Unconfined` starts in the caller's thread."
15 = "The pause lets the coroutine leave that thread."
16 = "It resumes on a thread of the timer, not on `main`."
```

# A blocking call inside a coroutine

- A blocking call keeps its thread.
- With one thread, the next coroutine waits for the whole call.
- `withContext(Dispatchers.IO)` moves the call away.

## ideia.md

```md
# A blocking call inside a coroutine
- A coroutine that calls `Thread.sleep`, reads with plain `java.io` or waits on a JDBC query holds its thread.
- `delay` is different: it suspends the coroutine and frees the thread.
- `runBlocking` has one thread, so a second coroutine cannot start until the first lets go.
- When a call must block, move it: `withContext(Dispatchers.IO) { ... }`. The caller's thread stays free.
- The examples print only the order of lines.
- Compare Lambdaria's Rust: `tokio::task::spawn_blocking` does the same job, and `hold_the_clock` in `crates/server/tests/support/chat.rs` uses it for a blocking wait.
- See the Kotlin docs, "Coroutine context and dispatchers".
```

```notes
3 = "`delay` pauses the coroutine without holding a thread."
4 = "With one thread, one blocking call stops everything else."
5 = "The fix is to move the blocking call to `IO`."
7 = "`spawn_blocking` is the Rust counterpart."
```

## blocking.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking<Unit> {
    launch {
        println("slow: start")
        Thread.sleep(100)
        println("slow: end")
    }
    launch { println("quick: ran") }
}
```

```output
slow: start
slow: end
quick: ran
```

```notes
6 = "`Thread.sleep` holds the only thread."
9 = "This coroutine waits for the whole sleep above."
```

## moved.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking<Unit> {
    launch {
        println("slow: start")
        withContext(Dispatchers.IO) { Thread.sleep(100) }
        println("slow: end")
    }
    launch { println("quick: ran") }
}
```

```output
slow: start
quick: ran
slow: end
```

```notes
6 = "The sleep now blocks a thread of the IO pool."
9 = "`main` is free, so this runs while the sleep goes on."
```

## incident-stalled.log

{{quiz:c2-incident-1}}

## trap-sleep.kt

{{quiz:c2-trap-1}}

# limitedParallelism for a bounded resource

- `limitedParallelism(n)` makes a view that runs at most `n` coroutines at once.
- It creates no threads: it borrows them from the dispatcher it came from.
- Coroutines above the limit wait their turn.

## ideia.md

```md
# limitedParallelism for a bounded resource
- Some resources take only a few users at a time: a pool of four database connections, or a service that accepts two calls at once.
- `dispatcher.limitedParallelism(n)` gives a view of that dispatcher. It never runs more than `n` of its coroutines at the same moment.
- The view creates no threads of its own. It borrows them from the dispatcher it came from.
- A coroutine above the limit is not dropped. It waits until a slot is free.
- `Dispatchers.IO.limitedParallelism(n)` fits blocking calls to one resource. With `n = 1`, the work runs one piece at a time.
- A coroutine that is paused, for example in `delay`, does not keep a slot.
- See the Kotlin docs, "Coroutine context and dispatchers".
```

```notes
3 = "The view caps how many run at once."
4 = "It borrows threads, it does not create any."
5 = "Extra coroutines wait; none is lost."
6 = "One at a time is a limit of 1."
```

## peak.kt

```kotlin
import kotlinx.coroutines.*
import java.util.concurrent.atomic.AtomicInteger

suspend fun peakOf(dispatcher: CoroutineDispatcher): Int {
    val running = AtomicInteger(0)
    val peak = AtomicInteger(0)
    coroutineScope {
        repeat(6) {
            launch(dispatcher) {
                peak.accumulateAndGet(running.incrementAndGet()) { a, b -> maxOf(a, b) }
                Thread.sleep(100)
                running.decrementAndGet()
            }
        }
    }
    return peak.get()
}

fun main() = runBlocking {
    val two = Dispatchers.IO.limitedParallelism(2)
    println("limited to 2, peak at most 2: ${peakOf(two) <= 2}")
    println("plain IO, peak above 2: ${peakOf(Dispatchers.IO) > 2}")
}
```

```output
limited to 2, peak at most 2: true
plain IO, peak above 2: true
```

```notes
10 = "Each coroutine counts how many are running now."
11 = "The blocking call holds a slot."
20 = "A view of `IO` with room for two."
21 = "Six coroutines, never more than two at once."
22 = "Without the view, `IO` runs more of them together."
```

## one_at_a_time.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking {
    val single = Dispatchers.IO.limitedParallelism(1)
    val jobs = listOf("a", "b", "c").map { name ->
        launch(single) {
            println("$name: start")
            Thread.sleep(20)
            println("$name: end")
        }
    }
    jobs.joinAll()
}
```

```output
a: start
a: end
b: start
b: end
c: start
c: end
```

```notes
4 = "A limit of 1 means one coroutine at a time."
6 = "Each coroutine starts only when the one before ends."
```

## incident-login.log

{{quiz:c3-incident-1}}

# Shared mutable state

- Coroutines on a multi-threaded dispatcher run at the same time.
- `count++` is read, add and write, so two of them can lose an update.
- An atomic type or a `Mutex` makes the update safe.

## ideia.md

```md
# Shared mutable state
- On a dispatcher with several threads, coroutines really run at the same time. If they all change one variable, some changes can be lost.
- `count++` is three steps: read, add, write. Two coroutines can read the same number, and then one of the two writes is gone.
- `@Volatile` makes a write visible to other threads, but it does not make `count++` one step.
- `Mutex` lets one coroutine at a time into a block. `mutex.withLock { ... }` suspends instead of blocking, and it unlocks even if the block throws.
- `AtomicInteger.incrementAndGet()` makes one small change in one step, with no lock. For a single counter it is the simplest tool.
- Use a `Mutex` when several values must change together.
- See the Kotlin docs, "Shared mutable state and concurrency".
```

```notes
3 = "Read, add, write: three steps that can interleave."
4 = "`@Volatile` does not fix `count++`."
5 = "`withLock` suspends the waiting coroutine, it does not block a thread."
6 = "An atomic gives one safe step with no lock."
```

## lost.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking {
    var count = 0
    withContext(Dispatchers.Default) {
        repeat(100) {
            launch { repeat(10_000) { count++ } }
        }
    }
    println("lost some updates: ${count < 1_000_000}")
}
```

```output
lost some updates: true
```

```notes
4 = "A plain variable shared by every coroutine."
7 = "Each coroutine adds 10,000 times, on a multi-threaded dispatcher."
10 = "The total should be 1,000,000, but updates were lost."
```

## safe.kt

```kotlin
import kotlinx.coroutines.*
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import java.util.concurrent.atomic.AtomicInteger

fun main() = runBlocking {
    val mutex = Mutex()
    var locked = 0
    val atomic = AtomicInteger(0)
    withContext(Dispatchers.Default) {
        repeat(100) {
            launch {
                repeat(10_000) {
                    mutex.withLock { locked++ }
                    atomic.incrementAndGet()
                }
            }
        }
    }
    println("with Mutex: $locked")
    println("with atomic: ${atomic.get()}")
}
```

```output
with Mutex: 1000000
with atomic: 1000000
```

```notes
14 = "Only one coroutine at a time runs this update."
15 = "The atomic does the same job in one step."
20 = "Both counters reach the full total."
```

## incident-tickets.log

{{quiz:c4-incident-1}}

# Extra: thread confinement, and why synchronized does not fit

- Let only one coroutine at a time touch the state, and it needs no lock.
- `limitedParallelism(1)` gives that.
- `synchronized` and a suspension point do not mix.

## ideia.md

```md
# Extra: thread confinement, and why synchronized does not fit
- A third way to protect a variable is to let only one coroutine at a time touch it. Run every access on `Dispatchers.Default.limitedParallelism(1)`, and a plain `var` is safe there.
- That view promises one coroutine at a time, not one fixed thread, and that is enough: each access sees the one before it.
- A coarse form wraps a whole block in `withContext(single)`. A finer form confines only the access to the state.
- `synchronized` holds a monitor tied to a thread, and it blocks every other thread that wants it.
- A suspension point inside `synchronized` would let the coroutine resume on another thread, still holding a lock owned by the first one. The compiler refuses it.
- Use a `Mutex` for a block that may suspend. `synchronized` is fine around a short block that never suspends.
- Compare Lambdaria's Rust: a room is a Tokio task that owns its members and takes commands from a channel (`crates/server/src/room.rs`, ADR 010). It is confinement at a larger scale, with no lock around the state.
- See the Kotlin docs, "Shared mutable state and concurrency".
```

```notes
2 = "The plain `var` is safe because the accesses never overlap."
5 = "`synchronized` blocks threads, not coroutines."
6 = "The compiler stops the mix."
8 = "A room task is the same idea in the server."
```

## confined.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking {
    val single = Dispatchers.Default.limitedParallelism(1)
    var count = 0
    coroutineScope {
        repeat(100) {
            launch(single) { repeat(10_000) { count++ } }
        }
    }
    println("count: $count")
}
```

```output
count: 1000000
```

```notes
4 = "One coroutine at a time on this view."
8 = "A plain increment, and no update is lost."
```

## locked_pause.kt

```kotlin
import kotlinx.coroutines.*

val lock = Any()

suspend fun update() {
    synchronized(lock) {
        delay(10)
    }
}

fun main() = runBlocking { update() }
```

```output
locked_pause.kt:7:9: error: the 'delay' suspension point is inside a critical section.
        delay(10)
        ^^^^^
```

```notes
6 = "A lock is held here."
7 = "A suspension point inside it: the compiler refuses."
```
