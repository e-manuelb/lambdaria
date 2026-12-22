+++
title = "Cancellation, timeouts and failures"
npc = "Master Quirino Prazo"
hello = [
  "You came at the right time, traveler. Nothing here runs forever: everything has a deadline, and whoever cannot stop holds up the whole line.",
  "I will teach you to ask a task to stop, to measure how long to wait, and to keep one failure from taking the others down.",
]
after = "Well done. Your tasks now know how to stop, wait only as long as they should, and fail without dragging their neighbors."

[techniques.check-for-cancellation-in-long-loops]
name = "Check for cancellation in long loops"
desc = "Cancelling a coroutine is a request, and the coroutine is the one that stops. A loop that only computes never looks, so use `isActive` or `ensureActive()` on every turn."

[techniques.bound-slow-calls-with-a-timeout]
name = "Bound a slow call with a timeout"
desc = "`withTimeout` cancels the block and throws, and `withTimeoutOrNull` returns `null`. Without a timeout, calls to a slow dependency pile up and exhaust the service."

[techniques.rethrow-the-cancellation-exception]
name = "Rethrow the `CancellationException`"
desc = "A `catch (e: Exception)` also takes the cancellation and lets the loop go on. Catch `CancellationException` first and rethrow it, and clean up in `finally`, with `NonCancellable` if the cleanup suspends."

[techniques.supervise-independent-children]
name = "Supervise independent children"
desc = "In a plain scope, a failed child cancels its siblings. With `SupervisorJob` or `supervisorScope` the failure stays in the child, and the `CoroutineExceptionHandler` records it."
+++

# Cooperative cancellation

- Cancelling a coroutine is a request, not an order.
- Library `suspend` functions look for cancellation. A loop that only computes does not.
- `isActive` and `ensureActive()` make a loop look.

## ideia.md

```md
# Cooperative cancellation
- `job.cancel()` does not stop a coroutine by force: it marks the `Job` as cancelled and asks it to stop.
- The coroutine itself stops, at the next point where it looks. Library `suspend` functions such as `delay`, `yield` and `join` look, and throw `CancellationException`.
- A loop that only computes, without calling any of them, never looks: it runs to the end even when cancelled.
- A plain blocking wait, such as `CountDownLatch.await()`, does not look at cancellation either.
- `isActive` says whether the coroutine may still go on, and `while (isActive)` ends a loop cleanly.
- `ensureActive()` throws `CancellationException` if the `Job` was cancelled, and fits a loop with several exit points.
- In long work, look once per turn.
- See the Kotlin docs, "Cancellation and timeouts".
```

```notes
3 = "The coroutine decides to stop, at the point where it looks."
4 = "Without looking, it runs to the end."
```

## ignores.kt

```kotlin
import kotlinx.coroutines.*
import java.util.concurrent.CountDownLatch

suspend fun CoroutineScope.cancelWhileBlocked(label: String, body: suspend CoroutineScope.() -> Unit) {
    val gate = CountDownLatch(1)
    val started = CompletableDeferred<Unit>()
    val job = launch(Dispatchers.Default) {
        started.complete(Unit)
        gate.await()
        body()
    }
    started.await()
    job.cancel()
    gate.countDown()
    job.join()
    println("$label: cancelled=${job.isCancelled}")
}

fun main() = runBlocking {
    cancelWhileBlocked("plain loop") {
        for (step in 1..3) println("step $step")
    }
}
```

```output
step 1
step 2
step 3
plain loop: cancelled=true
```

```notes
9 = "The worker is stuck in a wait that does not look at cancellation."
13 = "The cancellation is requested here, while the worker waits."
21 = "Nothing in this loop looks at cancellation, so all three steps run."
```

## respects.kt

```kotlin
import kotlinx.coroutines.*
import java.util.concurrent.CountDownLatch

suspend fun CoroutineScope.cancelWhileBlocked(label: String, body: suspend CoroutineScope.() -> Unit) {
    val gate = CountDownLatch(1)
    val started = CompletableDeferred<Unit>()
    val job = launch(Dispatchers.Default) {
        started.complete(Unit)
        gate.await()
        body()
    }
    started.await()
    job.cancel()
    gate.countDown()
    job.join()
    println("$label: cancelled=${job.isCancelled}")
}

fun main() = runBlocking {
    cancelWhileBlocked("isActive") {
        var step = 0
        while (isActive && step < 3) {
            step++
            println("step $step")
        }
    }
    cancelWhileBlocked("ensureActive") {
        for (step in 1..3) {
            ensureActive()
            println("step $step")
        }
    }
}
```

```output
isActive: cancelled=true
ensureActive: cancelled=true
```

```notes
22 = "The loop asks on every turn whether it may go on."
29 = "Once cancelled, `ensureActive()` throws and the loop ends here."
```

## incident-export.log

{{quiz:c1-incident-1}}

# Deadlines with withTimeout

- `withTimeout` cancels the block after the deadline and throws `TimeoutCancellationException`.
- `withTimeoutOrNull` returns `null` instead of throwing.
- Without a deadline, a slow dependency holds calls forever.

## ideia.md

```md
# Deadlines with withTimeout
- `withTimeout(ms) { ... }` runs the block and, if it passes the deadline, cancels the block and throws `TimeoutCancellationException`.
- A deadline is only a cancellation with a set time: the block must suspend to be cut, as in the previous chapter.
- `withTimeoutOrNull(ms) { ... }` does not throw: it returns `null` when the deadline passes, and the block's value when it does not.
- Without a deadline, a call to a slow dependency keeps waiting, and new calls add up behind it.
- Compare Lambdaria's Rust: `crates/server/src/limit.rs` limits a connection with a token bucket and closes one that stays over the limit for `close_after`: limits by count and by time, as a deadline is.
- See the Kotlin docs, "Cancellation and timeouts".
```

```notes
2 = "The deadline's exception is a `CancellationException` with its own message."
5 = "Every call without a deadline is one more waiting."
```

## deadline.kt

```kotlin
import kotlinx.coroutines.*

suspend fun slowLookup(): String {
    delay(10_000)
    return "found"
}

fun main() = runBlocking {
    try {
        withTimeout(50) { slowLookup() }
    } catch (e: TimeoutCancellationException) {
        println("caught: ${e.message}")
    }
    val answer = withTimeoutOrNull(50) { slowLookup() }
    println("answer: $answer")
    val quick = withTimeoutOrNull(5_000) { "no wait" }
    println("quick: $quick")
}
```

```output
caught: Timed out waiting for 50 ms
answer: null
quick: no wait
```

```notes
10 = "After 50 ms the block is cancelled and `withTimeout` throws."
14 = "`withTimeoutOrNull` returns `null` instead of throwing."
16 = "Within the deadline, the block's value comes back as usual."
```

## fallback.kt

```kotlin
import kotlinx.coroutines.*

suspend fun fetchPrice(item: String): Int {
    try {
        delay(10_000)
        return 100
    } finally {
        println("stopped waiting for $item")
    }
}

fun main() = runBlocking {
    for (item in listOf("rope", "lantern")) {
        val price = withTimeoutOrNull(50) { fetchPrice(item) } ?: -1
        println("$item: $price")
    }
}
```

```output
stopped waiting for rope
rope: -1
stopped waiting for lantern
lantern: -1
```

```notes
8 = "The deadline cancels the wait, and the `finally` still runs."
14 = "The `?:` gives the fallback value when the deadline passes."
```

## incident-pileup.log

{{quiz:c2-incident-1}}

# CancellationException

- A cancelled coroutine ends with `CancellationException`, which is not an error.
- A `catch (e: Exception)` also takes it and lets the work go on.
- Cleanup goes in `finally`, and `NonCancellable` lets that cleanup suspend.

## ideia.md

```md
# CancellationException
- Cancellation travels as a `CancellationException`: it climbs through the coroutine and ends it as cancelled, with no noise and no trace.
- `CancellationException` is an `IllegalStateException`, so a `catch (e: Exception)` takes it.
- If you catch it and go on, the coroutine forgets it was cancelled: the loop continues and the `Job` does not end.
- Catch `CancellationException` before the broad `catch` and rethrow it with `throw e`, or catch only the type you know how to handle.
- To clean up, use `finally`: it runs on cancellation too.
- In a cancelled `Job`, any `delay` or other suspension inside the `finally` throws again, and the cleanup stops halfway.
- `withContext(NonCancellable) { ... }` lets the cleanup suspend to the end. Use it only to clean up, never for the whole work.
- See the Kotlin docs, "Cancellation and timeouts".
```

```notes
3 = "`Exception` sits above `CancellationException`."
4 = "Swallowed, the coroutine goes on as if nothing had happened."
6 = "The `finally` runs on cancellation."
7 = "A suspension in a cancelled `Job` throws again."
8 = "A cleanup that suspends needs `NonCancellable`."
```

## swallows.kt

```kotlin
import kotlinx.coroutines.*

suspend fun query(round: Int) {
    delay(10_000)
    println("round $round answered")
}

fun main() = runBlocking {
    val worker = launch {
        for (round in 1..3) {
            try {
                query(round)
            } catch (e: Exception) {
                println("round $round failed, cancellation: ${e is CancellationException}")
            }
        }
        println("worker went on after the cancel")
    }
    yield()
    worker.cancelAndJoin()
    println("cancelled: ${worker.isCancelled}")
}
```

```output
round 1 failed, cancellation: true
round 2 failed, cancellation: true
round 3 failed, cancellation: true
worker went on after the cancel
cancelled: true
```

```notes
13 = "`Exception` also takes the `CancellationException`."
17 = "The loop goes on although cancelled, because the cancellation was swallowed."
```

## rethrows.kt

```kotlin
import kotlinx.coroutines.*

suspend fun query(round: Int) {
    delay(10_000)
    println("round $round answered")
}

fun main() = runBlocking {
    val worker = launch {
        for (round in 1..3) {
            try {
                query(round)
            } catch (e: CancellationException) {
                println("round $round cancelled, stopping")
                throw e
            } catch (e: Exception) {
                println("round $round failed")
            }
        }
        println("worker finished")
    }
    yield()
    worker.cancelAndJoin()
    println("cancelled: ${worker.isCancelled}")
}
```

```output
round 1 cancelled, stopping
cancelled: true
```

```notes
13 = "The cancellation is caught before the broad `catch`."
15 = "And rethrown, so the coroutine ends as cancelled."
```

## cleanup.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking {
    val plain = launch {
        try {
            delay(10_000)
        } finally {
            println("plain: closing")
            delay(10)
            println("plain: closed")
        }
    }
    yield()
    plain.cancelAndJoin()
    val safe = launch {
        try {
            delay(10_000)
        } finally {
            withContext(NonCancellable) {
                println("safe: closing")
                delay(10)
                println("safe: closed")
            }
        }
    }
    yield()
    safe.cancelAndJoin()
    println("end")
}
```

```output
plain: closing
safe: closing
safe: closed
end
```

```notes
9 = "This `delay` throws, because the `Job` is already cancelled, and the cleanup stops here."
19 = "`NonCancellable` lets the cleanup suspend to the end."
```

## trap-swallows.kt

{{quiz:c3-trap-1}}

# SupervisorJob and CoroutineExceptionHandler

- In a plain scope, a failed child cancels its siblings and the scope itself.
- `SupervisorJob` and `supervisorScope` keep the failure in the child only.
- `CoroutineExceptionHandler` receives the failure of a root coroutine that nobody caught.

## ideia.md

```md
# SupervisorJob and CoroutineExceptionHandler
- In a `coroutineScope` or a plain `Job`, a failed child cancels its siblings and then the scope, which throws the failure to its caller.
- `supervisorScope { ... }` and `CoroutineScope(SupervisorJob() + ...)` change that: a child's failure cancels neither its siblings nor the scope.
- Without the chain of cancellation, the failure needs an owner. A child started with `launch` that fails and is not caught goes to the `CoroutineExceptionHandler`.
- `CoroutineExceptionHandler { context, error -> ... }` goes in the context of a root coroutine: one of a `SupervisorJob`, or a direct child of a `supervisorScope`.
- In a plain scope, the failure climbs to the root, and a handler placed on a child is not called.
```

```notes
3 = "Here the tree is cut: the failure stays in the child."
6 = "A plain child's handler is never called."
```

## siblings.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking {
    try {
        coroutineScope {
            launch {
                try {
                    delay(10_000)
                } finally {
                    println("sibling cancelled")
                }
            }
            launch {
                println("child fails")
                throw IllegalStateException("blew up")
            }
        }
    } catch (e: IllegalStateException) {
        println("scope threw: ${e.message}")
    }
    println("end")
}
```

```output
child fails
sibling cancelled
scope threw: blew up
end
```

```notes
10 = "The sibling was cancelled through no fault of its own."
15 = "One child fails, and the scope cancels the others."
19 = "The scope passes the failure on to its caller."
```

## supervisor.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking {
    val notice = CoroutineExceptionHandler { _, e -> println("handled: ${e.message}") }
    supervisorScope {
        launch {
            delay(20)
            println("sibling finished")
        }
        launch(notice) {
            throw IllegalStateException("blew up")
        }
    }
    println("scope finished")
}
```

```output
handled: blew up
sibling finished
scope finished
```

```notes
5 = "`supervisorScope` does not cancel the siblings when a child fails."
10 = "This child's failure goes to its handler."
```

## handler.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking {
    val notice = CoroutineExceptionHandler { _, e -> println("handler: ${e.message}") }
    val scope = CoroutineScope(SupervisorJob() + notice)
    val bad = scope.launch { throw IllegalStateException("task 1 failed") }
    bad.join()
    val good = scope.launch { println("task 2 runs") }
    good.join()
    println("scope active: ${scope.isActive}")
    println("task 1 cancelled: ${bad.isCancelled}")
}
```

```output
handler: task 1 failed
task 2 runs
scope active: true
task 1 cancelled: true
```

```notes
5 = "The `SupervisorJob` keeps the scope alive when a child fails."
6 = "This task's failure goes to the scope's handler."
8 = "The next task runs normally."
```

## incident-siblings.log

{{quiz:c4-incident-1}}

# Extra: exceptions from async and launch

- `launch` hands the failure to the parent or the handler as soon as it happens.
- `async` keeps the failure and throws it at `await`.
- In a plain scope, a failed `async` cancels the parent even without `await`.

## ideia.md

```md
# Extra: exceptions from async and launch
- In a `launch`, the failure comes out at once: it climbs to the parent, or goes to the handler if the coroutine is a root.
- In an `async`, the result is a `Deferred`, and the failure stays inside it until `await()`, which throws it.
- In a `supervisorScope`, a failed `async` only tells whoever calls `await()`; nobody else finds out.
- In a plain scope, a failed `async` cancels the parent at once, even if nobody calls `await()`.
- A `try` around `await()` catches the failure there, but the plain scope fails all the same, because the parent was already cancelled.
- So an `async` that is never awaited can lose its result, or take the scope down.
- The `CoroutineExceptionHandler` works for a root `launch`. For an `async`, the `try` around `await()` is what handles it.
- See the Kotlin docs, "Coroutine exceptions handling".
```

```notes
4 = "The failure waits for whoever calls `await()`."
5 = "Without a supervisor, the failure climbs without waiting for `await()`."
```

## async_holds.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking {
    val notice = CoroutineExceptionHandler { _, e -> println("handler: ${e.message}") }
    supervisorScope {
        val deferred = async { throw IllegalStateException("from async") }
        launch(notice) { throw IllegalStateException("from launch") }
        yield()
        println("before await")
        try {
            deferred.await()
        } catch (e: IllegalStateException) {
            println("await threw: ${e.message}")
        }
    }
}
```

```output
handler: from launch
before await
await threw: from async
```

```notes
6 = "The `async` fails, and nothing is said yet."
7 = "The `launch` fails, and the handler answers at once."
11 = "Only here does the `async` failure show up."
```

## async_unawaited.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking {
    try {
        coroutineScope {
            async { throw IllegalStateException("lost") }
            println("scope body finished")
        }
    } catch (e: IllegalStateException) {
        println("scope threw: ${e.message}")
    }
}
```

```output
scope body finished
scope threw: lost
```

```notes
6 = "Nobody awaits this `async`, and its failure reaches the scope all the same."
```
