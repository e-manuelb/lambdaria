+++
title = "Coroutine basics"
npc = "Master Teo Brisa"
hello = [
  "Welcome to the relay yard. Here a runner never stands still while he waits: he hands the baton on and comes back when the road is clear.",
  "A coroutine is that runner. Let me show you how to start one, how to wait for what it brings, and how to keep every runner inside a yard that knows his name.",
]
after = "Good. Await what you start, keep every coroutine inside a scope, and let nothing run that no one owns."

[techniques.await-every-async]
name = "Await every `async`"
desc = "An `async` gives back a `Deferred`, and its answer is only used when you call `await()`. An answer that no one awaits is a check nobody reads: the work runs, and its result is ignored. Use `launch` when there is no result."

[techniques.scope-the-work-to-its-owner]
name = "Give the work a scope with an owner"
desc = "Start coroutines inside `coroutineScope` or a scope that an object owns and cancels. `GlobalScope` has no owner, so its work outlives the request that began it."

[techniques.launch-for-effects-async-for-values]
name = "`launch` for effects, `async` for values"
desc = "Pick the builder by what you need back. `launch` returns a `Job` and is for work done for its effect. `async` returns a `Deferred<T>` and is for a value you will await."
+++

# suspend, runBlocking and delay

- A `suspend` function can pause and resume later, without blocking its thread.
- `delay` is the pause of a coroutine, and `runBlocking` starts the first one.
- A `suspend` call needs a coroutine around it.

## ideia.md

```md
# suspend, runBlocking and delay
- A `suspend` function can pause in the middle and resume later where it stopped. While it is paused, its thread is free for other work.
- `delay(ms)` is the pause of a coroutine. Unlike `Thread.sleep`, it does not hold the thread while it waits.
- A `suspend` function can only be called from another `suspend` function or from a coroutine. Ordinary code cannot call it.
- `runBlocking { ... }` starts a coroutine from ordinary code, such as `main`, and blocks that thread until the block ends.
- `suspend` is a keyword of the language. `delay` and `runBlocking` come from the `kotlinx.coroutines` library.
- Use `runBlocking` at the top of a program or in a test, and almost never inside other code.
- See the Kotlin docs, "Coroutines basics".
```

```notes
2 = "`suspend` marks a function that may pause."
3 = "`delay` pauses the coroutine, not the thread."
4 = "A coroutine must surround a `suspend` call."
5 = "`runBlocking` is the bridge from ordinary code."
```

## first.kt

```kotlin
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking

suspend fun fetchLevel(id: Int): Int {
    delay(50)
    return id * 10
}

fun main() = runBlocking {
    println("before")
    val level = fetchLevel(4)
    println("level $level")
    println("after")
}
```

```output
before
level 40
after
```

```notes
4 = "`suspend` lets this function pause."
5 = "The coroutine waits here, and the thread is free."
9 = "`runBlocking` runs the coroutine and waits for it."
11 = "A `suspend` call, made from a coroutine."
```

## plain.kt

```kotlin
import kotlinx.coroutines.delay

suspend fun fetchLevel(id: Int): Int {
    delay(50)
    return id * 10
}

fun main() {
    println(fetchLevel(4))
}
```

```output
plain.kt:9:13: error: suspend function 'suspend fun fetchLevel(id: Int): Int' can only be called from a coroutine or another suspend function.
    println(fetchLevel(4))
            ^^^^^^^^^^
```

```notes
9 = "`main` is ordinary code, so the call is refused."
```

# launch, Job, async and await

- `launch` starts work for its effect and gives a `Job`.
- `async` starts work for a value and gives a `Deferred`, which you `await`.
- A `Deferred` that is never awaited loses its answer.

## ideia.md

```md
# launch, Job, async and await
- `launch { ... }` starts a coroutine and gives back a `Job`. It is for work done for its effect, with no result.
- `job.join()` suspends until the job is complete, and `isCompleted` tells whether it is.
- `async { ... }` starts a coroutine that has a result, and gives back a `Deferred<T>`, which is a `Job` that carries a value.
- `await()` suspends until the value is ready and gives it. If the coroutine failed, `await()` throws its exception.
- Two `async` started one after the other run together, so their waits overlap.
- An `async` that is never awaited has an answer that no one reads. The scope still waits for the work, but your code never uses the result.
- See the Kotlin docs, "Coroutines basics" and "Composing suspending functions".
```

```notes
2 = "A `Job` is a handle to the coroutine."
5 = "`await` gives the value, or the exception."
7 = "An answer that is not awaited is lost."
```

## report.kt

```kotlin
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val job = launch {
        delay(100)
        println("report ready")
    }
    println("report asked, done: ${job.isCompleted}")
    job.join()
    println("report joined, done: ${job.isCompleted}")
}
```

```output
report asked, done: false
report ready
report joined, done: true
```

```notes
6 = "`launch` starts the work and returns at once."
10 = "The job is still running here."
11 = "`join` waits until the job is complete."
```

## prices.kt

```kotlin
import kotlinx.coroutines.async
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking

suspend fun price(item: String): Int {
    delay(100)
    return item.length * 3
}

fun main() = runBlocking {
    val lamp = async { price("lamp") }
    val compass = async { price("compass") }
    println("both started")
    println(lamp.await() + compass.await())
}
```

```output
both started
33
```

```notes
11 = "`async` starts the work and gives a `Deferred`."
12 = "Both are running by now."
14 = "`await` gives each value."
```

## trap-unawaited.kt

{{quiz:c2-trap-1}}

## incident-page.log

{{quiz:c2-incident-1}}

# Structured concurrency

- A coroutine started in a scope is a child of that scope.
- `coroutineScope` returns only when all its children are done.
- A failed child cancels its siblings, and the failure reaches the caller.

## ideia.md

```md
# Structured concurrency
- Every coroutine has a parent. A coroutine started inside a scope is a child of that scope's job.
- `coroutineScope { ... }` is a `suspend` function that returns only when all its children are done. Its last expression is the result.
- A scope never ends before its children, so no work is left running without an owner.
- When a child fails, the scope cancels the other children and then throws the exception to its caller.
- So a `try` around the `coroutineScope` catches the failure of any child.
- A cancelled child stops at its next suspension point, such as a `delay`.
- See the Kotlin docs, "Coroutines basics", the part on structured concurrency.
```

```notes
4 = "No child outlives its scope."
5 = "A failure cancels the siblings."
6 = "One `try` covers every child."
```

## wait.kt

```kotlin
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking

suspend fun loadParts(): Int = coroutineScope {
    launch {
        delay(150)
        println("part A done")
    }
    launch {
        delay(50)
        println("part B done")
    }
    println("parts started")
    7
}

fun main() = runBlocking {
    println("start")
    val total = loadParts()
    println("all done: $total")
}
```

```output
start
parts started
part B done
part A done
all done: 7
```

```notes
6 = "The scope waits for both children."
16 = "The last expression is the value of the scope."
21 = "This line runs only after both parts."
```

## failure.kt

```kotlin
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking

fun main() = runBlocking<Unit> {
    try {
        coroutineScope {
            launch {
                try {
                    delay(1000)
                    println("slow part done")
                } finally {
                    println("slow part stopped")
                }
            }
            launch {
                delay(50)
                throw IllegalStateException("part failed")
            }
        }
    } catch (e: IllegalStateException) {
        println("caught: ${e.message}")
    }
}
```

```output
slow part stopped
caught: part failed
```

```notes
9 = "A slow sibling, waiting a long time."
12 = "The sibling was cancelled, so the slow line never ran."
19 = "This child fails first."
22 = "The scope throws the failure to its caller."
```

# Coroutines and threads

- A thread is a heavy resource, and a coroutine is a light object.
- 10,000 coroutines can wait on one thread.
- `awaitAll` gives the results in list order.

## ideia.md

```md
# Coroutines and threads
- A thread is a resource of the operating system with its own stack, and a program can hold only so many.
- A coroutine is an object. It runs on a thread when it has work to do, and gives the thread back while it waits.
- Inside `runBlocking`, the children share the thread of `runBlocking`, so 10,000 of them need no new thread.
- `awaitAll()` waits for a list of `Deferred` and gives the values in the order of the list, not in the order they finished.
- So the output can be ordered by design, and not by luck of timing.
- Compare Lambdaria's Rust: `crates/server/src/ws.rs` runs one Tokio task per connected client, and its `handle` loop uses `tokio::select!` to wait for whichever comes first: a frame, a room message or the idle deadline. A Kotlin coroutine plays the part of a Tokio task. `kotlinx.coroutines` has a `select` for the same kind of wait, but an `async` per job and `awaitAll` cover most cases.
- See the Kotlin docs, "Coroutines basics".
```

```notes
4 = "Many coroutines can share one thread."
5 = "`awaitAll` keeps the order of the list."
```

## many.kt

```kotlin
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val jobs = (1..10_000).map { n ->
        async {
            delay(100)
            n * 2
        }
    }
    val results = jobs.awaitAll()
    println(results.size)
    println(results.take(5))
    println(results.last())
    println(results.sum())
}
```

```output
10000
[2, 4, 6, 8, 10]
20000
100010000
```

```notes
7 = "10,000 coroutines, all waiting together."
13 = "The values come back in the order of the list."
```

## one_thread.kt

```kotlin
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val ids = (1..10_000).map { async { delay(10); Thread.currentThread().id } }.awaitAll()
    println("coroutines: ${ids.size}")
    println("threads used: ${ids.toSet().size}")
}
```

```output
coroutines: 10000
threads used: 1
```

```notes
7 = "Each coroutine reports the thread it ran on."
9 = "The ten thousand ran on a single thread."
```

## incident-crawler.log

{{quiz:c4-incident-1}}

# Extra: GlobalScope and why scopes replace it

- `GlobalScope` has no owner, so no one waits for its work.
- The compiler marks it as delicate.
- Own a scope, and cancel it when its owner ends.

## ideia.md

```md
# Extra: GlobalScope and why scopes replace it
- `GlobalScope` lives as long as the whole program, and nothing waits for the coroutines started in it.
- A coroutine started there has no parent in your code. No one waits for it, and no one cancels it when the caller is done.
- The compiler marks it with `@DelicateCoroutinesApi` and warns at every use, unless an `@OptIn` says you meant it. A build that turns warnings into errors refuses it.
- When `main` ends, the JVM exits, and a global coroutine that was still waiting is lost.
- Own a scope instead: `coroutineScope` for work inside a call, or a `CoroutineScope(Job())` held by an object that calls `cancel()` when it ends.
- Work that outlives its request and has no one to cancel it is a leak: it holds memory and may still write.
- See the Kotlin docs, "Coroutines basics", and the API page of `GlobalScope`.
```

```notes
5 = "A global coroutine is lost when the program exits."
6 = "An owned scope can be cancelled."
7 = "Work with no owner keeps running."
```

## delicate.kt

```kotlin
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

fun main() {
    GlobalScope.launch {
        delay(100)
        println("saved")
    }
}
```

```output
error: warnings found and -Werror specified
delicate.kt:6:5: warning: this is a delicate API and its use requires care. Make sure you fully read and understand documentation of the declaration that is marked as a delicate API.
    GlobalScope.launch {
    ^^^^^^^^^^^
```

```notes
6 = "Without an opt-in, this is a warning, and an error with `-Werror`."
```

## escape.kt

```kotlin
import kotlinx.coroutines.DelicateCoroutinesApi
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking

@OptIn(DelicateCoroutinesApi::class)
fun main() = runBlocking {
    GlobalScope.launch {
        delay(300)
        println("global work done")
    }
    launch {
        delay(50)
        println("child work done")
    }
    println("request ends")
}
```

```output
request ends
child work done
```

```notes
9 = "A global coroutine: no one waits for it."
13 = "A child: `runBlocking` waits for it."
```

## owner.kt

```kotlin
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val scope = CoroutineScope(Job())
    val job = scope.launch {
        try {
            delay(1000)
            println("work finished")
        } finally {
            println("work stopped with its owner")
        }
    }
    delay(100)
    println("request ends")
    scope.cancel()
    job.join()
}
```

```output
request ends
work stopped with its owner
```

```notes
9 = "A scope held by the owner of the work."
15 = "The work stops instead of leaking."
20 = "When the owner ends, it cancels the scope."
```

## incident-global.log

{{quiz:c5-incident-1}}
