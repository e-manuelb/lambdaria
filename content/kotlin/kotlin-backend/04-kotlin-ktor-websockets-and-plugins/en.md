+++
title = "WebSockets and plugins"
npc = "Master Tarsila Cabo"
hello = [
  "Welcome to the harbor office. Every ship that docks keeps a line open to us, and everything said on that line ends up in the logbook.",
  "A WebSocket is that open line: one coroutine per ship, a room that everyone listens to, and a logbook that must never hold a secret. Let me show you how to keep the lines busy without letting one slow ship block the rest.",
]
after = "Good. One coroutine per session, a room that never waits for the slowest, nothing secret in the log, and a limit on what a client may send."

[techniques.one-coroutine-per-websocket-session]
name = "One coroutine per WebSocket session"
desc = "Each WebSocket session runs in its own coroutine, and its local variables belong to it alone. To reach the other sessions it goes through a shared room, a `SharedFlow`, and the room must never wait for a slow session."

[techniques.never-log-secrets]
name = "Never log secrets"
desc = "A log line outlives the request, and many people can read it. A cookie, a token or a password never goes in it, so `CallLogging` gets a `format` that names only what is safe: the method, the path and the status."

[techniques.limit-rate-and-frame-size]
name = "Limit the rate and the frame size"
desc = "The `RateLimit` plugin refuses a client that asks too often, and `maxFrameSize` closes a session that sends a frame that is too big. A server with no limit lets one client use everything it has."
+++

# The WebSockets plugin

- `install(WebSockets)` lets a route upgrade an HTTP request to a session.
- `incoming` gives the frames the client sends, and `send` writes to the client.
- `testApplication` runs it all in memory, with a client that speaks WebSocket.

## ideia.md

```md
# The WebSockets plugin
- A WebSocket starts as an HTTP request that the server upgrades. After that, both sides can send at any time.
- `install(WebSockets)` turns the feature on, and `webSocket("/path") { ... }` inside `routing` declares the endpoint.
- The block is one session. `incoming` is the channel of `Frame`s from the client, `outgoing` is the channel to the client, and `send("text")` writes a text frame to it.
- A text frame is a `Frame.Text`, and `readText()` gives its string. There are other frames: binary, ping, pong and close.
- `for (frame in incoming)` ends when the client closes, so the code after the loop is where the session says goodbye.
- Either side may close with a `CloseReason`, a code plus a message. `closeReason` tells the other side why.
- The test client needs `install(WebSockets)` too, on its own `createClient`. No port is opened.
- Compare Lambdaria's Rust: the `/ws` endpoint is one task per connected client (`crates/server/src/ws.rs`, ADR 010).
- See the Ktor docs, "WebSockets".
```

```notes
3 = "The server needs the plugin, and so does the test client."
4 = "`incoming` is a channel, as in the chapter on channels."
6 = "The loop ends on its own when the client leaves."
7 = "The close code says why the session ended."
```

## echo.kt

```kotlin
import io.ktor.client.plugins.websocket.WebSockets as ClientWebSockets
import io.ktor.client.plugins.websocket.webSocket
import io.ktor.server.application.*
import io.ktor.server.routing.*
import io.ktor.server.testing.*
import io.ktor.server.websocket.*
import io.ktor.websocket.*

fun main() = testApplication {
    application {
        install(WebSockets)
        routing {
            webSocket("/echo") {
                for (frame in incoming) {
                    if (frame is Frame.Text) send("echo: ${frame.readText()}")
                }
            }
        }
    }
    val client = createClient { install(ClientWebSockets) }
    client.webSocket("/echo") {
        send("ping")
        println((incoming.receive() as Frame.Text).readText())
        send("again")
        println((incoming.receive() as Frame.Text).readText())
    }
    println("closed")
}
```

```output
echo: ping
echo: again
closed
```

```notes
11 = "The plugin goes on the server first."
13 = "One run of this block is one session."
14 = "Each frame the client sends arrives here."
20 = "The test client has its own plugin."
21 = "The client block is the client's side of the session."
```

## farewell.kt

```kotlin
import io.ktor.client.plugins.websocket.WebSockets as ClientWebSockets
import io.ktor.client.plugins.websocket.webSocket
import io.ktor.server.application.*
import io.ktor.server.routing.*
import io.ktor.server.testing.*
import io.ktor.server.websocket.*
import io.ktor.websocket.*
import kotlinx.coroutines.CompletableDeferred

fun main() = testApplication {
    val ended = CompletableDeferred<Unit>()
    application {
        install(WebSockets)
        routing {
            webSocket("/door") {
                for (frame in incoming) {
                    val text = (frame as? Frame.Text)?.readText() ?: continue
                    if (text == "leave") close(CloseReason(CloseReason.Codes.NORMAL, "see you"))
                    else send("seen: $text")
                }
                println("server: loop ended")
                ended.complete(Unit)
            }
        }
    }
    val client = createClient { install(ClientWebSockets) }
    client.webSocket("/door") {
        send("hello")
        println((incoming.receive() as Frame.Text).readText())
        send("leave")
        val reason = closeReason.await()
        ended.await()
        println("client: ${reason?.knownReason} ${reason?.message}")
    }
    println("done")
}
```

```output
seen: hello
server: loop ended
client: NORMAL see you
done
```

```notes
17 = "Frames that are not text are skipped."
18 = "The server closes with a code and a message."
21 = "The loop ended, so the session is over."
31 = "The client reads why the server closed."
```

# A room for many sessions

- Each session is its own coroutine, with its own local variables.
- A `SharedFlow` is the room: one session emits, every session collects.
- A slow session must not stall the others.

## ideia.md

```md
# A room for many sessions
- Every session runs in its own coroutine. A `var` declared inside the `webSocket` block belongs to that session alone.
- To talk to the other sessions, share something outside the block. A `MutableSharedFlow<String>` is a room: `emit` sends to everyone who collects.
- Inside each session, `launch { room.collect { send(it) } }` forwards the room to that client, while the loop on `incoming` reads what the client says.
- Cancel the forwarding job when the session ends, or it stays subscribed for nothing.
- `emit` suspends while a collector is behind and the buffer is full. One slow client then stalls the sender, and every client that waits for that sender.
- Give the room a buffer with `extraBufferCapacity`, and choose `onBufferOverflow`: `DROP_OLDEST` keeps the room moving, and the slow client loses the oldest messages.
- `tryEmit` never suspends: it returns `false` when the value does not fit.
- Compare Lambdaria's Rust: each member has a bounded outbox, and the room never waits for it (`crates/server/src/room.rs`, ADR 010).
- See the Ktor docs, "WebSockets".
```

```notes
2 = "A local variable in the block is private to the session."
3 = "A `SharedFlow` is the room."
4 = "One coroutine forwards the room, and the loop on `incoming` reads the client."
6 = "`emit` suspends when the buffer is full."
7 = "`DROP_OLDEST` keeps the room moving."
```

## room.kt

```kotlin
import io.ktor.client.plugins.websocket.WebSockets as ClientWebSockets
import io.ktor.client.plugins.websocket.webSocket
import io.ktor.server.application.*
import io.ktor.server.routing.*
import io.ktor.server.testing.*
import io.ktor.server.websocket.*
import io.ktor.websocket.*
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch

fun main() = testApplication {
    val room = MutableSharedFlow<String>(extraBufferCapacity = 16)
    application {
        install(WebSockets)
        routing {
            webSocket("/room") {
                val forward = launch { room.collect { send(it) } }
                for (frame in incoming) {
                    if (frame is Frame.Text) room.emit(frame.readText())
                }
                forward.cancel()
            }
        }
    }
    val client = createClient { install(ClientWebSockets) }
    coroutineScope {
        val bea = launch {
            client.webSocket("/room") {
                println("bea got: ${(incoming.receive() as Frame.Text).readText()}")
            }
        }
        client.webSocket("/room") {
            room.subscriptionCount.first { it == 2 }
            send("hello room")
            val heard = (incoming.receive() as Frame.Text).readText()
            bea.join()
            println("ana got: $heard")
        }
    }
}
```

```output
bea got: hello room
ana got: hello room
```

```notes
14 = "The room: a buffer of 16 lets `emit` return at once."
19 = "This session's own coroutine forwards the room to its client."
21 = "What a client says goes to every session."
23 = "When the session ends, it leaves the room."
35 = "Wait until both sessions are in the room."
```

## count.kt

```kotlin
import io.ktor.client.plugins.websocket.WebSockets as ClientWebSockets
import io.ktor.client.plugins.websocket.webSocket
import io.ktor.server.application.*
import io.ktor.server.routing.*
import io.ktor.server.testing.*
import io.ktor.server.websocket.*
import io.ktor.websocket.*

fun main() = testApplication {
    application {
        install(WebSockets)
        routing {
            webSocket("/count") {
                var messages = 0
                for (frame in incoming) {
                    if (frame is Frame.Text) send("#${++messages} ${frame.readText()}")
                }
            }
        }
    }
    val client = createClient { install(ClientWebSockets) }
    for ((name, words) in listOf("ana" to listOf("a", "b", "c"), "bea" to listOf("x"))) {
        client.webSocket("/count") {
            for (w in words) {
                send(w)
                println("$name: ${(incoming.receive() as Frame.Text).readText()}")
            }
        }
    }
}
```

```output
ana: #1 a
ana: #2 b
ana: #3 c
bea: #1 x
```

```notes
14 = "Declared inside the block: one counter for each session."
16 = "A new session starts again at 1."
22 = "Two sessions, one after the other."
```

## slow_client.kt

```kotlin
import kotlinx.coroutines.*
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.flow.MutableSharedFlow

fun main() = runBlocking {
    val gate = CompletableDeferred<Unit>()
    val strict = MutableSharedFlow<Int>(extraBufferCapacity = 2)
    val slow1 = launch { strict.collect { gate.await() } }
    val lossy = MutableSharedFlow<Int>(extraBufferCapacity = 2, onBufferOverflow = BufferOverflow.DROP_OLDEST)
    val slow2 = launch { lossy.collect { gate.await() } }
    yield()
    println("strict: ${(1..6).map { strict.tryEmit(it) }}")
    println("lossy: ${(1..6).map { lossy.tryEmit(it) }}")
    slow1.cancel()
    slow2.cancel()
}
```

```output
strict: [true, true, false, false, false, false]
lossy: [true, true, true, true, true, true]
```

```notes
6 = "The gate never opens, so the collectors never finish a value."
7 = "The default overflow policy suspends."
9 = "This room drops the oldest value instead."
12 = "Two fit, then the buffer is full and `tryEmit` says `false`."
```

## incident-slow-client.log

{{quiz:c2-incident-1}}

# Logs without secrets

- `CallLogging` writes one log line for each call, through SLF4J.
- The default line has the method, the URI and the status.
- A custom `format` decides what goes in, and a secret never does.

## ideia.md

```md
# Logs without secrets
- `install(CallLogging)` writes a line for each request. It logs through SLF4J, so the line goes wherever the logger backend sends it.
- The default message has the status, the method, the URI with its query string, and the time taken.
- A query string can hold a token, and a header or a cookie can hold a session. If it reaches a log, everybody who reads the log can use it.
- `format { call -> ... }` replaces the message. Name only what is safe: the method, the path and the status.
- `filter { call -> ... }` skips calls you do not want logged, such as a health check.
- `logger` picks the SLF4J logger, `level` the level, and `mdc` adds a field to every line of a call, such as a request id.
- `call.application.log` is the logger of the app. What is written there is as public as the rest of the log.
- See the Ktor docs, "Call logging".
```

```notes
3 = "`call.request.uri` includes the query string, so a token in it is logged."
4 = "A cookie that reaches a log can be used by whoever reads it."
5 = "`format` is where you choose what is safe to write."
6 = "`filter` keeps the noise out."
```

## logging.kt

```kotlin
import io.ktor.client.request.get
import io.ktor.server.application.*
import io.ktor.server.plugins.calllogging.CallLogging
import io.ktor.server.request.*
import io.ktor.server.response.respondText
import io.ktor.server.routing.*
import io.ktor.server.testing.*
import org.slf4j.LoggerFactory

fun main() {
    logsToStdout()
    testApplication {
        application {
            install(CallLogging) {
                logger = LoggerFactory.getLogger("harbor")
                format { call -> "${call.request.httpMethod.value} ${call.request.uri} -> ${call.response.status()}" }
            }
            routing {
                get("/login") { call.respondText("welcome") }
            }
        }
        client.get("/login?user=ana&token=s3cr3t")
    }
}

fun logsToStdout() {
    System.setProperty("org.slf4j.simpleLogger.logFile", "System.out")
    System.setProperty("org.slf4j.simpleLogger.showDateTime", "false")
    System.setProperty("org.slf4j.simpleLogger.showThreadName", "false")
    System.setProperty("org.slf4j.simpleLogger.defaultLogLevel", "warn")
    System.setProperty("org.slf4j.simpleLogger.log.harbor", "info")
}
```

```output
INFO harbor - GET /login?user=ana&token=s3cr3t -> 200 OK
```

```notes
15 = "SLF4J picks the logger by name."
16 = "`uri` has the query string, token included."
22 = "The token travels in the URL."
26 = "Only so the log lines show up in the output."
```

## format.kt

```kotlin
import io.ktor.client.request.get
import io.ktor.client.request.header
import io.ktor.server.application.*
import io.ktor.server.plugins.calllogging.CallLogging
import io.ktor.server.request.*
import io.ktor.server.response.respondText
import io.ktor.server.routing.*
import io.ktor.server.testing.*
import org.slf4j.LoggerFactory

fun main() {
    logsToStdout()
    testApplication {
        application {
            install(CallLogging) {
                logger = LoggerFactory.getLogger("harbor")
                filter { it.request.path() != "/health" }
                format { call -> "${call.request.httpMethod.value} ${call.request.path()} -> ${call.response.status()}" }
            }
            routing {
                get("/login") { call.respondText("welcome") }
                get("/health") { call.respondText("ok") }
            }
        }
        client.get("/health")
        client.get("/login?user=ana&token=s3cr3t") { header("Cookie", "session=abc123") }
    }
}

fun logsToStdout() {
    System.setProperty("org.slf4j.simpleLogger.logFile", "System.out")
    System.setProperty("org.slf4j.simpleLogger.showDateTime", "false")
    System.setProperty("org.slf4j.simpleLogger.showThreadName", "false")
    System.setProperty("org.slf4j.simpleLogger.defaultLogLevel", "warn")
    System.setProperty("org.slf4j.simpleLogger.log.harbor", "info")
}
```

```output
INFO harbor - GET /login -> 200 OK
```

```notes
17 = "The health check is not logged at all."
18 = "`path()` leaves the query string out."
25 = "No log line for this call."
26 = "The cookie is sent, and never read by the logger."
```

## trap-cookie-in-log.kt

{{quiz:c3-trap-1}}

# Limits: rate and frame size

- `RateLimit` counts requests for each key and answers `429` when a key is over.
- `maxFrameSize` closes a WebSocket session that sends a frame that is too big.
- Both put the limit in the server, where the client cannot argue with it.

## ideia.md

```md
# Limits: rate and frame size
- `install(RateLimit) { register { rateLimiter(limit = 3, refillPeriod = 60.seconds) } }` gives every key 3 requests, then one more each refill period.
- `rateLimit { ... }` around routes applies the limiter to them. A call over the limit gets `429 Too Many Requests`, with a `Retry-After` header.
- By default the key is the client's address. `requestKey { call -> ... }` chooses another, such as an account id read from the call.
- Each key has its own bucket: one noisy client does not use up another one's turns.
- A WebSocket has its own guard: `install(WebSockets) { maxFrameSize = 64 }` closes a session that sends a frame over 64 bytes, with the code `TOO_BIG`.
- A limit is a choice with a number. Pick it from what a real client needs, not from what the server could bear on a good day.
- Compare Lambdaria's Rust: a token bucket for each connection, and a connection that stays over its limit is closed (`crates/server/src/limit.rs`).
- See the Ktor docs, "Rate limiting" and "WebSockets".
```

```notes
2 = "The limiter is a bucket of tokens for each key."
3 = "Over the limit means `429`."
4 = "Pick the key with `requestKey`."
6 = "A session that sends a frame that is too big is closed."
```

## limit.kt

```kotlin
import io.ktor.client.request.get
import io.ktor.client.request.header
import io.ktor.server.application.*
import io.ktor.server.plugins.ratelimit.*
import io.ktor.server.response.respondText
import io.ktor.server.routing.*
import io.ktor.server.testing.*
import kotlin.time.Duration.Companion.seconds

fun main() = testApplication {
    application {
        install(RateLimit) {
            register {
                rateLimiter(limit = 2, refillPeriod = 60.seconds)
                requestKey { call -> call.request.headers["X-Player"] ?: "anonymous" }
            }
        }
        routing {
            rateLimit {
                get("/ping") { call.respondText("pong") }
            }
        }
    }
    for (player in listOf("ana", "ana", "ana", "bea")) {
        val response = client.get("/ping") { header("X-Player", player) }
        println("$player: ${response.status}")
    }
}
```

```output
ana: 200 OK
ana: 200 OK
ana: 429 Too Many Requests
bea: 200 OK
```

```notes
14 = "Two requests for each key, refilled slowly."
15 = "The bucket is chosen by the player header."
19 = "Only the routes inside are limited."
24 = "Ana asks three times, Bea once."
```

## big_frame.kt

```kotlin
import io.ktor.client.plugins.websocket.WebSockets as ClientWebSockets
import io.ktor.client.plugins.websocket.webSocket
import io.ktor.server.application.*
import io.ktor.server.routing.*
import io.ktor.server.testing.*
import io.ktor.server.websocket.*
import io.ktor.websocket.*

fun main() = testApplication {
    application {
        install(WebSockets) { maxFrameSize = 16 }
        routing {
            webSocket("/note") {
                for (frame in incoming) {
                    if (frame is Frame.Text) send("stored ${frame.readText().length}")
                }
            }
        }
    }
    val client = createClient { install(ClientWebSockets) }
    client.webSocket("/note") {
        send("short")
        println((incoming.receive() as Frame.Text).readText())
        send("x".repeat(40))
        val reason = closeReason.await()
        println("closed: ${reason?.knownReason}")
    }
}
```

```output
stored 5
closed: TOO_BIG
```

```notes
11 = "No frame over 16 bytes is accepted."
22 = "A small frame passes."
24 = "40 bytes is over the limit."
25 = "The server closed the session with `TOO_BIG`."
```

# Extra: closing sessions on shutdown

- A server that stops should tell its sessions, not cut them.
- `ApplicationStopping` is the event raised when the application starts to stop.
- Close each session with `GOING_AWAY`, so a client knows to reconnect.

## ideia.md

```md
# Extra: closing sessions on shutdown
- When a server stops, every open WebSocket would be cut. The client sees an abrupt end and cannot tell a crash from a deploy.
- Keep a set of the live sessions. A session adds itself when it starts and removes itself when it ends.
- `monitor.subscribe(ApplicationStopping) { ... }` runs your code when the stop begins, before the engine goes down.
- In that code, close every session with `CloseReason(CloseReason.Codes.GOING_AWAY, "restarting")`. A client that sees `GOING_AWAY` reconnects at once.
- `embeddedServer(Netty, port = 8080) { ... }.start(wait = true)` is the real entry point, and `stop(gracePeriodMillis, timeoutMillis)` gives the sessions time to leave. The examples never open a port.
- The grace period is a limit too: a session that does not leave in time is cut.
- See the Ktor docs, "Server engines" and "WebSockets".
```

```notes
3 = "Every session adds itself and removes itself."
4 = "`ApplicationStopping` runs before the engine goes down."
5 = "`GOING_AWAY` tells the client the server is leaving."
```

## drain.kt

```kotlin
import io.ktor.client.plugins.websocket.WebSockets as ClientWebSockets
import io.ktor.client.plugins.websocket.webSocket
import io.ktor.server.application.*
import io.ktor.server.routing.*
import io.ktor.server.testing.*
import io.ktor.server.websocket.*
import io.ktor.websocket.*
import java.util.concurrent.ConcurrentHashMap
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.runBlocking

fun main() = testApplication {
    val live = ConcurrentHashMap.newKeySet<DefaultWebSocketServerSession>()
    val gone = CompletableDeferred<Unit>()
    application {
        install(WebSockets)
        monitor.subscribe(ApplicationStopping) {
            runBlocking {
                live.forEach { it.close(CloseReason(CloseReason.Codes.GOING_AWAY, "restarting")) }
            }
        }
        routing {
            webSocket("/live") {
                live.add(this)
                try {
                    send("ready")
                    for (frame in incoming) { }
                } finally {
                    live.remove(this)
                    gone.complete(Unit)
                }
            }
        }
    }
    val client = createClient { install(ClientWebSockets) }
    client.webSocket("/live") {
        incoming.receive()
        println("sessions: ${live.size}")
        application.monitor.raise(ApplicationStopping, application)
        val reason = closeReason.await()
        println("client: ${reason?.knownReason} ${reason?.message}")
    }
    gone.await()
    println("sessions left: ${live.size}")
}
```

```output
sessions: 1
client: GOING_AWAY restarting
sessions left: 0
```

```notes
13 = "A set of the live sessions."
17 = "Runs when the application starts to stop."
19 = "The close code tells the client to come back later."
24 = "The session registers itself."
29 = "And always unregisters, even on an error."
39 = "The test raises the event that a real stop would raise."
```

## incident-binary.log

{{quiz:c5-incident-1}}

## incident-guessing.log

{{quiz:c5-incident-2}}
