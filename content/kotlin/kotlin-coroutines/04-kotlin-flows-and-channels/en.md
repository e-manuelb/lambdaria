+++
title = "Flow and channels"
npc = "Master Orla Vazante"
hello = [
  "Welcome to the ford. Here water does not wait for you: it moves when someone opens the gate, and it moves again for each person who asks.",
  "A Flow is a stream that only runs when it is collected. A Channel is a pipe where one side hands over and the other side takes. Let me show you which one holds water, and which one only holds a promise.",
]
after = "Good. Collect on purpose, keep state in one place, and never build a pipe that can grow without a limit."

[techniques.cold-flow-runs-per-collector]
name = "A cold flow runs once per collector"
desc = "A `flow { ... }` block does nothing until someone collects it, and it starts again for each collector. A side effect inside it repeats, so share the result when it must happen once."

[techniques.stateflow-for-state-sharedflow-for-events]
name = "`StateFlow` for state, `SharedFlow` for events"
desc = "A `StateFlow` always holds one current value and keeps only the latest, which fits state. A `SharedFlow` hands out events and keeps what its `replay` and buffer say, which fits things that happened."

[techniques.bound-every-queue]
name = "Bound every queue"
desc = "A `Channel` or a buffer with no limit never makes a fast producer wait, so a slow consumer lets it grow until memory ends. Give it a capacity, or conflate, so the producer slows down or the stale values are dropped."
+++

# A cold flow

- A `flow { ... }` block is a recipe: building it runs nothing.
- `collect` starts the block, and each collector starts its own run.
- A side effect inside the block happens once per collector.

## ideia.md

```md
# A cold flow
- `flow { ... }` builds a `Flow<T>`, a stream of values that `emit` hands out one at a time.
- Building the flow runs nothing. The block starts when someone calls `collect`, and that is why a `Flow` is called cold.
- Each `collect` starts the block again, from the top. Two collectors mean two runs, and two copies of any side effect inside.
- `collect` is a `suspend` function, so it runs inside a coroutine, and it returns when the flow ends.
- Other builders exist: `flowOf(1, 2, 3)` and `listOf(...).asFlow()` turn values you already have into a flow.
- `toList()` and `first()` collect too: they start the block, so they trigger its side effects as well.
- To run the work once and give the result to many readers, collect once and keep the list, or use a hot flow (chapter 3).
- See the Kotlin docs, "Asynchronous Flow".
```

```notes
2 = "Nothing has run yet: this only builds the recipe."
3 = "A collector starts the block, and each collector starts its own run."
4 = "`collect` suspends until the flow ends."
7 = "`toList()` collects, so a side effect repeats here too."
```

## cold.kt

```kotlin
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.runBlocking

fun readings() = flow {
    println("flow starts")
    emit(10)
    println("after 10")
    emit(20)
}

fun main() = runBlocking {
    val stream = readings()
    println("flow built")
    stream.collect { println("got $it") }
    println("done")
}
```

```output
flow built
flow starts
got 10
after 10
got 20
done
```

```notes
4 = "The block is only a recipe until someone collects."
5 = "This line runs after `collect` starts, not when the flow is built."
13 = "The flow is built here and nothing prints."
14 = "`collect` starts the block, and the lines interleave in order."
```

## twice.kt

```kotlin
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.toList
import kotlinx.coroutines.runBlocking

var calls = 0

fun scores() = flow {
    calls++
    println("fetch #$calls")
    emit(5)
    emit(7)
}

fun main() = runBlocking {
    val stream = scores()
    println(stream.toList())
    println(stream.toList())
    println("fetches: $calls")
}
```

```output
fetch #1
[5, 7]
fetch #2
[5, 7]
fetches: 2
```

```notes
8 = "The count is bumped inside the block, so it runs per collector."
16 = "The first collector starts the block."
17 = "The second collector starts it again."
```

## trap-twice.kt

{{quiz:c1-trap-1}}

# Operators and flowOn

- `map`, `filter`, `take` and `onEach` change a flow without running it.
- `catch` handles an error from upstream, never one from the collector.
- `flowOn` moves the upstream work to another dispatcher.

## ideia.md

```md
# Operators and flowOn
- `map`, `filter`, `take` and `onEach` each return a new flow. Nothing runs until a `collect` at the end of the chain.
- Each value goes through the whole chain before the next one starts.
- `take(n)` stops the flow after `n` values, and it cancels the source, so the source emits no more.
- `onEach` runs a side effect for every value and passes the value on. It is good for logs.
- `catch { ... }` handles an exception thrown above it. It does not see one thrown inside `collect`, or below it.
- Inside `catch` you can `emit` a fallback value.
- `flowOn(dispatcher)` changes where the code above it runs. The collector keeps its own context, and the values arrive in the same order.
- Put `flowOn` after the heavy work, and never `withContext` around an `emit`: a flow must emit in the context of its collector.
- See the Kotlin docs, "Asynchronous Flow".
```

```notes
3 = "Values pass through the whole chain, one at a time."
4 = "`take` cancels the source after `n` values."
6 = "A `catch` only sees what comes from above it."
9 = "`flowOn` moves the code above it, not the collector."
```

## operators.kt

```kotlin
import kotlinx.coroutines.flow.asFlow
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.flow.take
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    (1..10).asFlow()
        .onEach { println("source $it") }
        .filter { it % 2 == 0 }
        .map { it * 10 }
        .take(2)
        .collect { println("result $it") }
}
```

```output
source 1
source 2
result 20
source 3
source 4
result 40
```

```notes
9 = "`asFlow` turns a range into a flow."
10 = "`onEach` logs each value and passes it on."
11 = "Odd numbers stop here."
13 = "`take(2)` cancels the source after the second result."
```

## thread_hop.kt

```kotlin
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.flowOn
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val caller = Thread.currentThread()
    val plain = flow { emit(Thread.currentThread() === caller) }
    val moved = flow { emit(Thread.currentThread() === caller) }.flowOn(Dispatchers.Default)
    println("plain upstream on the caller thread: ${plain.first()}")
    println("moved upstream on the caller thread: ${moved.first()}")
    moved.collect { println("collector on the caller thread: ${Thread.currentThread() === caller}") }
}
```

```output
plain upstream on the caller thread: true
moved upstream on the caller thread: false
collector on the caller thread: true
```

```notes
9 = "Without `flowOn`, the block runs on the collector's thread."
10 = "`flowOn` moves the block to a `Default` worker."
13 = "The collector never moves."
```

## catch_up.kt

```kotlin
import kotlinx.coroutines.flow.catch
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val risky = flow {
        emit(1)
        throw IllegalStateException("sensor lost")
    }
    risky
        .catch {
            println("caught: ${it.message}")
            emit(-1)
        }
        .collect { println("value $it") }
    try {
        flowOf(1, 2)
            .catch { println("never printed") }
            .collect { check(it < 2) { "collector failed on $it" } }
    } catch (e: IllegalStateException) {
        println("outside catch: ${e.message}")
    }
}
```

```output
value 1
caught: sensor lost
value -1
outside catch: collector failed on 2
```

```notes
9 = "The error starts upstream, so `catch` sees it."
14 = "`emit` gives the collector a fallback value."
20 = "A `catch` above this line does not see this collector."
21 = "The failure left through the `try` outside."
```

# StateFlow and SharedFlow

- A hot flow runs on its own, whether or not anyone collects.
- `StateFlow` holds one current value, and it conflates.
- `SharedFlow` hands out events, with `replay` for late collectors.

## ideia.md

```md
# StateFlow and SharedFlow
- A hot flow exists before a collector arrives. Many collectors share it, and none of them starts it.
- `MutableStateFlow(initial)` always holds a value. Read it with `.value`, write it with `.value = x`.
- A `StateFlow` is conflated: a slow collector sees the latest value, not every change. A write of an equal value is ignored.
- A new collector of a `StateFlow` gets the current value at once. That makes it a good home for state, like a score.
- `MutableSharedFlow` has no current value. With the default `replay = 0`, an event emitted with no collector is lost.
- `replay = n` keeps the last `n` events for each late collector. `replayCache` shows them.
- Pick `StateFlow` for what is true now, and `SharedFlow` for what happened.
- A hot flow never completes, so cancel the coroutine that collects it.
- See the Kotlin docs, "Asynchronous Flow".
```

```notes
3 = "A `StateFlow` always has a value."
4 = "Conflation drops the changes in between."
7 = "`replayCache` is what a late collector will receive."
8 = "A `StateFlow` is state, a `SharedFlow` is events."
```

## state.kt

```kotlin
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.yield

fun main() = runBlocking {
    val score = MutableStateFlow(0)
    val watcher = launch { score.collect { println("saw $it") } }
    yield()
    score.value = 1
    score.value = 2
    score.value = 3
    yield()
    score.value = 3
    yield()
    println("late reader: ${score.value}")
    watcher.cancel()
}
```

```output
saw 0
saw 3
late reader: 3
```

```notes
7 = "A `StateFlow` starts with a value."
9 = "`yield` lets the watcher run and see the first value."
10 = "Three quick writes, and no `yield` between them."
14 = "The same value again is ignored."
17 = "A hot flow never ends, so the watcher is cancelled."
```

## shared.kt

```kotlin
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.take
import kotlinx.coroutines.flow.toList
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val plain = MutableSharedFlow<String>()
    plain.emit("early")
    println("plain replay: ${plain.replayCache}")
    val kept = MutableSharedFlow<String>(replay = 2)
    kept.emit("a")
    kept.emit("b")
    kept.emit("c")
    println("kept replay: ${kept.replayCache}")
    println("late collector: ${kept.take(2).toList()}")
}
```

```output
plain replay: []
kept replay: [b, c]
late collector: [b, c]
```

```notes
7 = "With `replay = 0`, an event with no collector is lost."
10 = "`replay = 2` keeps the last two events."
15 = "A late collector receives the replayed events."
```

# Channel

- A `Channel` hands a value from a sender to a receiver.
- Its capacity decides when `send` has to wait.
- A closed channel ends the `for` loop of its receiver.

## ideia.md

```md
# Channel
- `Channel<T>()` is a pipe between coroutines: `send` puts a value in, `receive` takes one out.
- The default capacity is zero, a rendezvous: `send` waits for a receiver, and `receive` waits for a sender.
- `Channel<T>(n)` has a buffer of `n`. `send` waits only when the buffer is full.
- `Channel.UNLIMITED` never makes `send` wait, so a fast producer grows the queue with nothing to stop it.
- `trySend` never waits: it says at once whether the value went in.
- `close()` says no more values come. A `for (x in channel)` loop reads what is left, then ends.
- Many workers can read one channel. Each value goes to exactly one of them: fan-out.
- Compare Lambdaria's Rust: a room is a task that reads commands from a channel (`crates/server/src/room.rs`, ADR 010). Its inbox is unbounded because its senders are limited, and each member's outbox is bounded.
- See the Kotlin docs, "Channels".
```

## capacity.kt

```kotlin
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val rendezvous = Channel<Int>()
    println("rendezvous: ${rendezvous.trySend(1).isSuccess}")
    val buffered = Channel<Int>(2)
    println("buffered: ${(1..4).map { buffered.trySend(it).isSuccess }}")
    val unlimited = Channel<Int>(Channel.UNLIMITED)
    println("unlimited accepted: ${(1..1000).count { unlimited.trySend(it).isSuccess }}")
}
```

```output
rendezvous: false
buffered: [true, true, false, false]
unlimited accepted: 1000
```

```notes
5 = "No receiver is waiting, so the value is refused."
7 = "A buffer of two takes two values, then refuses."
9 = "The unlimited channel takes every value."
```


## fan_out.kt

```kotlin
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val jobs = Channel<Int>()
    val results = mutableListOf<Int>()
    coroutineScope {
        repeat(3) {
            launch { for (n in jobs) results.add(n * n) }
        }
        for (n in 1..9) jobs.send(n)
        jobs.close()
    }
    println("count: ${results.size}")
    println("sorted: ${results.sorted()}")
}
```

```output
count: 9
sorted: [1, 4, 9, 16, 25, 36, 49, 64, 81]
```

```notes
10 = "Three workers read from the same channel."
11 = "Each job goes to one worker, never to two."
14 = "`close` ends every worker loop after the last job."
17 = "Which worker took which job may vary, so only the sorted result is shown."
```

## incident-queue.log

{{quiz:c4-incident-1}}

# Extra: backpressure with buffer and conflate

- A slow collector pushes back on a fast flow by default.
- `buffer` lets the source run ahead into a queue.
- `conflate` drops the values in between, and keeps the latest.

## ideia.md

```md
# Extra: backpressure with buffer and conflate
- By default, a flow and its collector take turns: the source cannot emit the next value until the collector is done with the last one.
- `buffer(n)` puts a queue between them, so the source runs ahead while the collector is busy. The queue has a limit, and the source waits when it is full.
- `conflate()` never makes the source wait. When the collector is late, the values in between are dropped and it gets the latest.
- Use `buffer` when every value matters, and `conflate` when only the latest does, like a progress bar.
- `buffer()` with no argument has a default size, and `buffer(Channel.UNLIMITED)` brings back the unbounded queue of chapter 4.
- Dropping is a choice, so say it in the code: `conflate` is a word the reader can see.
- See the Kotlin docs, "Asynchronous Flow".
```

```notes
2 = "Default: the source waits for the collector."
3 = "`buffer(n)` has a limit, and the source waits when it is full."
4 = "`conflate` drops values, and never waits."
6 = "`UNLIMITED` has the same danger as in a channel."
```

## buffering.kt

```kotlin
import kotlinx.coroutines.flow.buffer
import kotlinx.coroutines.flow.conflate
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.yield

fun numbers() = flow {
    for (i in 1..4) {
        println("emit $i")
        emit(i)
    }
}

fun main() = runBlocking {
    println("-- plain")
    numbers().collect {
        println("take $it")
        yield()
    }
    println("-- buffer")
    numbers().buffer(10).collect {
        println("take $it")
        yield()
    }
    println("-- conflate")
    val seen = mutableListOf<Int>()
    numbers().conflate().collect {
        yield()
        seen.add(it)
    }
    println("seen: $seen")
}
```

```output
-- plain
emit 1
take 1
emit 2
take 2
emit 3
take 3
emit 4
take 4
-- buffer
emit 1
emit 2
emit 3
emit 4
take 1
take 2
take 3
take 4
-- conflate
emit 1
emit 2
emit 3
emit 4
seen: [1, 4]
```

```notes
9 = "The source prints before each value is handed over."
21 = "`buffer(10)` lets the source run ahead of the collector."
27 = "`conflate()` drops values the collector was too late for."
```

## incident-feed.log

{{quiz:c5-incident-1}}

## incident-alerts.log

{{quiz:c5-incident-2}}
