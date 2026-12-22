+++
title = "Testing coroutines, fakes and routes"
npc = "Master Rufino Ponteiro"
hello = [
  "Welcome, traveler. In this hall nobody waits for the clock: we move it ourselves, and the test ends before the kettle boils.",
  "I will show you how to test a coroutine without sleeping, how to swap a dependency for a small fake, and how to call a route without opening a port.",
]
after = "Well done. Your tests now run fast, run the same way every time, and need no real clock to tell the truth."

[techniques.runtest-instead-of-real-sleeps]
name = "Use `runTest` instead of real sleeps"
desc = "`runTest` runs the test on a virtual clock, so a `delay(10_000)` costs nothing. A test that waits for real is slow, and it fails when the machine is busy."

[techniques.fakes-behind-an-interface]
name = "Put fakes behind an interface"
desc = "A class that receives an interface in its constructor can be tested with a small fake that works. The test checks what comes out, not which calls were made."

[techniques.inject-the-clock]
name = "Inject the clock"
desc = "Pass the time in as a `Clock` instead of reading the system's or a global one. The test moves a fake by hand, and no test leaves the time changed for the next."

+++

# Testing with virtual time

- `runTest` gives a test body a clock that is made up.
- `delay(10_000)` inside it takes no real time.
- A test that sleeps for real is slow and fragile.

## ideia.md

```md
# runTest and virtual time
- `runTest { ... }` runs a test body that may suspend, and gives it a clock that is made up: virtual time.
- Inside it, `delay(10_000)` does not wait. When every coroutine is only waiting for time, the test clock jumps to the next moment and the body goes on at once.
- `currentTime`, in milliseconds, reads that clock. It starts at 0 and moves only through `delay` and the `advance...` calls of the next chapter.
- `withTimeout` is virtual too: a limit of 2 seconds is tested without waiting 2 seconds.
- Use `runTest` instead of `runBlocking` with real waits. A `Thread.sleep` in a test only makes it slow, and a test that waits for the real clock fails when the machine is busy.
- `runTest` comes from the `kotlinx-coroutines-test` library, a test dependency.
- See the kotlinx-coroutines-test API docs.
```

```notes
3 = "A virtual wait costs no real time."
5 = "Deadlines run on the same virtual clock."
```

## virtual_time.kt

```kotlin
import kotlinx.coroutines.delay
import kotlinx.coroutines.test.currentTime
import kotlinx.coroutines.test.runTest

suspend fun waitForReview(): String {
    delay(10_000)
    return "review done"
}

fun main() = runTest {
    val answer = waitForReview()
    println("$answer, virtual clock at $currentTime ms")
}
```

```output
review done, virtual clock at 10000 ms
```

```notes
6 = "The test clock jumps over these ten seconds at once."
10 = "`runTest` runs the body with the virtual clock."
12 = "`currentTime` shows the ten seconds that passed with no real wait."
```

## WaitTest.kt

```kotlin
import kotlinx.coroutines.delay
import kotlinx.coroutines.test.currentTime
import kotlinx.coroutines.test.runTest
import kotlin.test.Test
import kotlin.test.assertEquals

suspend fun lockExpiresAfter(minutes: Int): String {
    delay(minutes * 60_000L)
    return "expired"
}

class WaitTest {
    @Test
    fun anHourOfWaitingTakesNoRealTime() = runTest {
        assertEquals("expired", lockExpiresAfter(60))
        assertEquals(3_600_000L, currentTime)
    }

    @Test
    fun theClockStartsAtZero() = runTest {
        assertEquals(0L, currentTime)
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ WaitTest ✔
│     ├─ anHourOfWaitingTakesNoRealTime() ✔
│     └─ theClockStartsAtZero() ✔
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Test run finished after 0 ms
[         4 containers found      ]
[         0 containers skipped    ]
[         4 containers started    ]
[         0 containers aborted    ]
[         4 containers successful ]
[         0 containers failed     ]
[         2 tests found           ]
[         0 tests skipped         ]
[         2 tests started         ]
[         0 tests aborted         ]
[         2 tests successful      ]
[         0 tests failed          ]
```

```notes
14 = "`@Test` with `runTest` as the body: the test may suspend."
16 = "One hour of virtual time, with no wait."
```

## virtual_timeout.kt

```kotlin
import kotlinx.coroutines.TimeoutCancellationException
import kotlinx.coroutines.delay
import kotlinx.coroutines.test.currentTime
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.withTimeout

suspend fun slowPartner(): String {
    delay(30_000)
    return "answer"
}

fun main() = runTest {
    try {
        withTimeout(2_000) { slowPartner() }
    } catch (e: TimeoutCancellationException) {
        println("gave up, virtual clock at $currentTime ms")
    }
}
```

```output
gave up, virtual clock at 2000 ms
```

```notes
14 = "The deadline is virtual: it fires without a real wait."
16 = "The clock stopped at the deadline, not at the thirty seconds."
```

## trap-sleeps.kt

{{quiz:c1-trap-1}}

# Controlling the test scheduler

- `runTest` queues each `launch` until the test lets it run.
- `advanceUntilIdle`, `advanceTimeBy` and `runCurrent` move the queue.
- A class takes its dispatcher in the constructor, so the test can control it.

## ideia.md

```md
# StandardTestDispatcher and injected dispatchers
- `runTest` runs its body on a `StandardTestDispatcher`. A `launch` inside it does not start at once: it waits in a queue until the body suspends or asks.
- `advanceUntilIdle()` runs everything in the queue, jumping the virtual clock as far as needed. `runCurrent()` runs only what is due at the current time.
- `advanceTimeBy(ms)` moves the clock forward. Tasks due exactly at the new time stay queued, and `runCurrent()` runs them.
- The queue and the clock belong to a `TestCoroutineScheduler`, which the body reads as `testScheduler`.
- Code that names `Dispatchers.IO` or `Dispatchers.Default` leaves the test: its `delay` is real, and `currentTime` does not move.
- So a class receives its dispatcher in the constructor. Production passes `Dispatchers.IO`, and the test passes `StandardTestDispatcher(testScheduler)`, on the same scheduler as the body.
- See the kotlinx-coroutines-test API docs.
```

```notes
3 = "This one runs the whole queue."
6 = "A hard-coded dispatcher is invisible to the test clock."
```

## queued.kt

```kotlin
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.runTest

fun main() = runTest {
    val events = mutableListOf<String>()
    launch { events += "worker ran" }
    events += "test body continues"
    println("before: $events")
    advanceUntilIdle()
    println("after: $events")
}
```

```output
before: [test body continues]
after: [test body continues, worker ran]
```

```notes
7 = "The `launch` is queued: it does not run yet."
10 = "Now the queue runs."
```

## steps.kt

```kotlin
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.currentTime
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest

fun main() = runTest {
    val events = mutableListOf<String>()
    launch {
        delay(1_000)
        events += "first tick"
        delay(1_000)
        events += "second tick"
    }
    advanceTimeBy(1_000)
    println("t=$currentTime: $events")
    runCurrent()
    println("t=$currentTime: $events")
    advanceUntilIdle()
    println("t=$currentTime: $events")
}
```

```output
t=1000: []
t=1000: [first tick]
t=2000: [first tick, second tick]
```

```notes
17 = "The clock reaches 1000, but the task due exactly then stays queued."
19 = "`runCurrent()` runs what is due now."
21 = "The rest runs, and the clock jumps to the end."
```

## fixed.kt

```kotlin
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.test.currentTime
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.withContext

class Mailer {
    suspend fun send(text: String): String = withContext(Dispatchers.IO) {
        delay(50)
        "sent $text"
    }
}

fun main() = runTest {
    val result = Mailer().send("hello")
    println("$result, virtual clock at $currentTime ms")
}
```

```output
sent hello, virtual clock at 0 ms
```

```notes
8 = "The class names its dispatcher, and the test cannot reach it."
9 = "This `delay` really waited 50 ms."
16 = "The virtual clock did not move."
```

## injected.kt

```kotlin
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.delay
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.currentTime
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.withContext

class Mailer(private val io: CoroutineDispatcher) {
    suspend fun send(text: String): String = withContext(io) {
        delay(5_000)
        "sent $text"
    }
}

fun main() = runTest {
    val mailer = Mailer(StandardTestDispatcher(testScheduler))
    val result = mailer.send("hello")
    println("$result, virtual clock at $currentTime ms")
}
```

```output
sent hello, virtual clock at 5000 ms
```

```notes
8 = "The dispatcher comes in through the constructor."
16 = "The test dispatcher shares the scheduler of the body."
18 = "Five seconds passed on the virtual clock, with no real wait."
```

# Fakes and a clock you can move

- A fake is a small working copy of a dependency, made for tests.
- The class under test receives it through an interface.
- A clock passed in by hand beats a clock stored in a global.

## ideia.md

```md
# Fakes behind interfaces, and the injected clock
- A fake is a small working implementation made for tests, such as a store that keeps its cards in a list, or a clock that moves only when the test moves it. It sits behind the same `interface` as the real one.
- The class under test receives the interface in its constructor: the test picks the fake, and production picks the real one.
- A mocking library generates stand-ins and checks which calls were made, so its tests break when the code changes but the behavior does not. A fake is checked by what comes out.
- Code that reads `System.currentTimeMillis()` or `Instant.now()` has a hidden input. Pass a `Clock` in, and move a fake by hand: `seconds += 86_400` is a day.
- A clock kept in an `object` is shared by all tests, so the result depends on the order they run in.
- Compare Lambdaria's Rust: `Clock` in `crates/server/src/clock.rs` has a system case and a manual case that moves only with `advance`, and `KeySource` in `crates/server/src/receipt.rs` is a one-method trait with a fixed key in tests.
```

```notes
6 = "A shared clock makes the result depend on the order."
```

## AgendaTest.kt

```kotlin
import kotlin.test.Test
import kotlin.test.assertEquals

interface Clock {
    fun now(): Long
}

class FakeClock(var seconds: Long) : Clock {
    override fun now() = seconds
}

data class Card(val id: String, val dueAt: Long)

interface CardStore {
    fun all(): List<Card>
}

class InMemoryStore(private val cards: List<Card>) : CardStore {
    override fun all() = cards
}

class Agenda(private val store: CardStore, private val clock: Clock) {
    fun due(): List<String> = store.all().filter { it.dueAt <= clock.now() }.map { it.id }
}

class AgendaTest {
    private val clock = FakeClock(1_000)
    private val agenda = Agenda(InMemoryStore(listOf(Card("rope", 1_500), Card("lamp", 900))), clock)

    @Test
    fun onlyTheOverdueCardIsDue() {
        assertEquals(listOf("lamp"), agenda.due())
    }

    @Test
    fun movingTheClockMakesTheOtherCardDue() {
        clock.seconds += 600
        assertEquals(listOf("rope", "lamp"), agenda.due())
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ AgendaTest ✔
│     ├─ movingTheClockMakesTheOtherCardDue() ✔
│     └─ onlyTheOverdueCardIsDue() ✔
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Test run finished after 0 ms
[         4 containers found      ]
[         0 containers skipped    ]
[         4 containers started    ]
[         0 containers aborted    ]
[         4 containers successful ]
[         0 containers failed     ]
[         2 tests found           ]
[         0 tests skipped         ]
[         2 tests started         ]
[         0 tests aborted         ]
[         2 tests successful      ]
[         0 tests failed          ]
```

```notes
22 = "`Agenda` receives both dependencies in its constructor."
37 = "The test moves time by hand, with no wait."
```

## static_clock.kt

```kotlin
object GlobalClock {
    var seconds = 10_000L
}

fun isExpired(issuedAt: Long) = GlobalClock.seconds - issuedAt > 3_600

fun expiresAfterTwoHours(): Boolean {
    GlobalClock.seconds += 7_200
    return isExpired(10_000)
}

fun recentReceiptIsValid(): Boolean = !isExpired(9_500)

fun main() {
    val first = "expiresAfterTwoHours" to ::expiresAfterTwoHours
    val second = "recentReceiptIsValid" to ::recentReceiptIsValid
    for (order in listOf(listOf(first, second), listOf(second, first))) {
        GlobalClock.seconds = 10_000
        println(order.joinToString { (name, test) -> "$name=${if (test()) "pass" else "FAIL"}" })
    }
}
```

```output
expiresAfterTwoHours=pass, recentReceiptIsValid=FAIL
recentReceiptIsValid=pass, expiresAfterTwoHours=pass
```

```notes
1 = "One clock for the whole program, shared by every test."
8 = "This test leaves the clock two hours ahead."
```

## incident-clock.log

{{quiz:c3-incident-1}}

# Testing Ktor routes in a test

- `testApplication` runs the routes in memory inside a `@Test`.
- The module takes its dependencies as parameters.
- The test passes fakes and checks status and body.

## ideia.md

```md
# testApplication inside a test
- `@Test fun name() = testApplication { ... }` makes the whole test body an in-memory Ktor run, with no port and no network.
- `application { module(...) }` installs the routes, and `client.get("/path")` calls them like a real client.
- Make the module take its dependencies as parameters: `fun Application.module(clock: Clock)`. The production `main` passes the real ones, and the test passes the fakes of the previous chapter.
- Check what a client sees: the status and the body, not the internals of the handler.
- Each `testApplication` builds its own application, so one test leaves nothing behind for the next.
- The calls come from Ktor's test host library, `ktor-server-test-host`, a test dependency.
- See the Ktor docs, "Testing in Ktor Server".
```

```notes
3 = "The test chooses the fakes here."
5 = "Status and body are what a client sees."
```

## ClockRouteTest.kt

```kotlin
import io.ktor.client.request.get
import io.ktor.client.statement.bodyAsText
import io.ktor.server.application.Application
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.routing
import io.ktor.server.testing.testApplication
import kotlin.test.Test
import kotlin.test.assertEquals

interface Clock {
    fun now(): Long
}

class FakeClock(var seconds: Long) : Clock {
    override fun now() = seconds
}

fun Application.module(clock: Clock) {
    routing {
        get("/offer") {
            val open = clock.now() < 5_000
            call.respondText(if (open) "open" else "closed")
        }
    }
}

class ClockRouteTest {
    @Test
    fun theOfferIsOpenBeforeTheDeadline() = testApplication {
        application { module(FakeClock(4_999)) }
        assertEquals("open", client.get("/offer").bodyAsText())
    }

    @Test
    fun theOfferClosesAtTheDeadline() = testApplication {
        application { module(FakeClock(5_000)) }
        assertEquals("closed", client.get("/offer").bodyAsText())
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ ClockRouteTest ✔
│     ├─ theOfferClosesAtTheDeadline() ✔
│     └─ theOfferIsOpenBeforeTheDeadline() ✔
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Test run finished after 0 ms
[         4 containers found      ]
[         0 containers skipped    ]
[         4 containers started    ]
[         0 containers aborted    ]
[         4 containers successful ]
[         0 containers failed     ]
[         2 tests found           ]
[         0 tests skipped         ]
[         2 tests started         ]
[         0 tests aborted         ]
[         2 tests successful      ]
[         0 tests failed          ]
```

```notes
19 = "The module takes the clock as a parameter."
30 = "The test body is a `testApplication`: no port is opened."
31 = "The test installs the module with a clock fixed just before the deadline."
32 = "The client calls the route in memory."
```

## StoreRouteTest.kt

```kotlin
import io.ktor.client.request.get
import io.ktor.client.statement.bodyAsText
import io.ktor.http.HttpStatusCode
import io.ktor.server.application.Application
import io.ktor.server.response.respond
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.routing
import io.ktor.server.testing.testApplication
import kotlin.test.Test
import kotlin.test.assertEquals

interface ItemStore {
    fun find(id: String): String?
}

class FakeStore(private val items: Map<String, String>) : ItemStore {
    override fun find(id: String) = items[id]
}

fun Application.module(store: ItemStore) {
    routing {
        get("/items/{id}") {
            val name = store.find(call.parameters["id"].orEmpty())
            if (name == null) call.respond(HttpStatusCode.NotFound) else call.respondText(name)
        }
    }
}

class StoreRouteTest {
    private val store = FakeStore(mapOf("7" to "brass key"))

    @Test
    fun aKnownItemComesBack() = testApplication {
        application { module(store) }
        val response = client.get("/items/7")
        assertEquals(HttpStatusCode.OK, response.status)
        assertEquals("brass key", response.bodyAsText())
    }

    @Test
    fun anUnknownItemIsNotFound() = testApplication {
        application { module(store) }
        assertEquals(HttpStatusCode.NotFound, client.get("/items/8").status)
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ StoreRouteTest ✔
│     ├─ anUnknownItemIsNotFound() ✔
│     └─ aKnownItemComesBack() ✔
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Test run finished after 0 ms
[         4 containers found      ]
[         0 containers skipped    ]
[         4 containers started    ]
[         0 containers aborted    ]
[         4 containers successful ]
[         0 containers failed     ]
[         2 tests found           ]
[         0 tests skipped         ]
[         2 tests started         ]
[         0 tests aborted         ]
[         2 tests successful      ]
[         0 tests failed          ]
```

```notes
17 = "The fake store is a map behind the same interface as the real one."
21 = "The route reads from the interface, not from a database."
37 = "The test checks the status, as a client would."
44 = "An item that is not in the fake gives a 404."
```

## incident-order.log

{{quiz:c4-incident-1}}

# Extra: flaky tests and flows

- A flaky test gives different results for the same code.
- Real clocks, shared state and thread order are the usual causes.
- A flow is tested by collecting it under virtual time.

## ideia.md

```md
# Extra: the causes of flaky tests, and testing flows
- A flaky test passes and fails on the same code. Behind it there is almost always an input that the test does not control.
- The usual causes: the real clock or a `Thread.sleep`, state shared between tests (a global clock, an object, rows left in a database), the order in which threads run, a `Random` without a seed, a real network, and tests that only pass in one order.
- The cures follow from the causes: virtual time, dependencies passed in, a fresh fake for each test, and a seeded `Random(42)`.
- Under `runTest` the order of coroutines is fixed: first by virtual time, then by the order in the queue.
- To test a `Flow` that ends, collect it with `toList()` inside `runTest`. For one that does not end, collect it in `backgroundScope.launch { ... }`, which `runTest` cancels at the end.
- Turbine is a library for this: a `test { }` block with `awaitItem()` and `awaitComplete()` waits for each item in turn. It is not run here. The same checks fit in `toList()` and `runCurrent()`.
- See the kotlinx-coroutines-test API docs.
```

```notes
5 = "The order comes from the virtual times and the queue."
6 = "A flow that never ends needs a background collector."
```

## fixed_order.kt

```kotlin
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.runTest

fun main() = runTest {
    val order = mutableListOf<String>()
    launch { delay(20); order += "slow" }
    launch { delay(10); order += "fast" }
    launch { order += "immediate" }
    advanceUntilIdle()
    println(order)
}
```

```output
[immediate, fast, slow]
```

```notes
8 = "Started first, but due last."
12 = "The order comes from the virtual times, on every run."
```

## flow_list.kt

```kotlin
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.toList
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.currentTime
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest

fun readings() = flow {
    emit(21)
    delay(500)
    emit(23)
    delay(500)
    emit(22)
}

fun main() = runTest {
    val all = readings().toList()
    println("$all at $currentTime ms")
    val seen = mutableListOf<Int>()
    backgroundScope.launch { readings().collect { seen += it } }
    runCurrent()
    println("started: $seen")
    advanceTimeBy(501)
    println("later: $seen")
}
```

```output
[21, 23, 22] at 1000 ms
started: [21]
later: [21, 23]
```

```notes
19 = "`toList()` collects the whole flow, and virtual time passes with no wait."
22 = "A collector in the background scope is cancelled when the test ends."
25 = "The second reading is due at 500, so it is in by now."
```

## incident-board.log

{{quiz:c5-incident-1}}
