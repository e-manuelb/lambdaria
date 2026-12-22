+++
title = "HTTP with Ktor"
npc = "Master Caio Marés"
hello = [
  "Welcome to the gate of the guild hall. Every visitor knocks with a method and a path, and someone has to decide which door opens.",
  "Ktor is that doorkeeper. I will show you how to lay out the doors, read what the visitor carries, answer with the right status, and test the whole hall without opening a single real port.",
]
after = "Good. Test every route in memory, turn each failure into a true status, and check what a visitor sends before you use it."

[techniques.test-routes-with-testapplication]
name = "Test routes with `testApplication`"
desc = "`testApplication` runs your module in memory and gives you a client that calls it, with no port and no network. Call the route as a client would and check the status and the body, so a test is fast and does not depend on the machine."

[techniques.statuspages-turns-errors-into-responses]
name = "`StatusPages` turns errors into responses"
desc = "Install `StatusPages` and map each exception to a status and a short message in one place. A handler that answers 200 for a failure hides it from the client and from the logs. An unknown error becomes a 500 with a safe message."

[techniques.validate-parameters-at-the-route]
name = "Validate parameters at the route"
desc = "A path or query parameter is text from outside. Convert it and check it at the route, and answer 400 when it is missing or wrong. Never use `!!` on a parameter: a missing one would crash with a 500."
+++

# A module and the routing DSL

- A Ktor application is an extension function on `Application`, often called `module`.
- `routing { get("/path") { ... } }` maps a method and a path to a handler.
- `testApplication` calls the module in memory, with no port.

## ideia.md

```md
# A module and the routing DSL
- A Ktor application is a function that configures an `Application`. By habit it is an extension, `fun Application.module()`.
- `routing { ... }` opens the routing block. Inside it, `get`, `post` and `delete` map an HTTP method and a path to a handler.
- A handler is a lambda with a `call` in scope. `call.respondText("pong")` answers the request.
- A handler is a `suspend` lambda, so it can call other `suspend` functions.
- `testApplication { application { module() } }` runs the module in memory, and `client` calls it like a real client. No port is opened.
- A path that no route matches gets 404. A path that exists but not for that method gets 405.
- An extension function needs a receiver: `module()` alone, from a plain `main`, does not compile.
- See the Ktor docs, "Routing" and "Testing in Ktor Server".
```

```notes
2 = "A module is an extension on `Application`."
3 = "`routing` holds the map of the doors."
6 = "The test client calls the module in memory."
7 = "A wrong path is 404, and a wrong method is 405."
8 = "`module` needs an `Application` to configure."
```

## hello.kt

```kotlin
import io.ktor.client.request.get
import io.ktor.client.statement.bodyAsText
import io.ktor.server.application.Application
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.routing
import io.ktor.server.testing.testApplication

fun Application.module() {
    routing {
        get("/ping") { call.respondText("pong") }
        get("/") { call.respondText("Guild hall") }
    }
}

fun main() = testApplication {
    application { module() }
    val ok = client.get("/ping")
    println("${ok.status}: ${ok.bodyAsText()}")
    val missing = client.get("/nothing")
    println(missing.status)
}
```

```output
200 OK: pong
404 Not Found
```

```notes
9 = "The module is an extension on `Application`."
11 = "One route: the method and the path."
16 = "`testApplication` runs it with no port."
17 = "The module goes into the test application."
18 = "The client calls the route in memory."
20 = "No route matches this path."
```

## verbs.kt

```kotlin
import io.ktor.client.request.delete
import io.ktor.client.request.get
import io.ktor.client.request.post
import io.ktor.server.application.Application
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.post
import io.ktor.server.routing.routing
import io.ktor.server.testing.testApplication

fun Application.module() {
    routing {
        get("/oath") { call.respondText("read the oath") }
        post("/oath") { call.respondText("oath signed") }
    }
}

fun main() = testApplication {
    application { module() }
    println(client.get("/oath").status)
    println(client.post("/oath").status)
    println(client.delete("/oath").status)
}
```

```output
200 OK
200 OK
405 Method Not Allowed
```

```notes
13 = "The same path, with the method `get`."
14 = "The same path, with the method `post`."
22 = "No route for `delete`, so the answer is a 405."
```

## lonely.kt

```kotlin
import io.ktor.server.application.Application
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.routing

fun Application.module() {
    routing {
        get("/ping") { call.respondText("pong") }
    }
}

fun main() {
    module()
}
```

```output
lonely.kt:13:5: error: unresolved reference 'module'.
    module()
    ^^^^^^
```

```notes
13 = "There is no `Application` here to configure."
```

# Path and query parameters

- `call.parameters["id"]` reads a path parameter, and it is text or null.
- `call.request.queryParameters` reads the part after `?`.
- Convert and check each parameter, and answer 400 when it is wrong.

## ideia.md

```md
# Path and query parameters
- A path like `/quests/{id}` has a parameter. `call.parameters["id"]` gives it as a `String?`.
- A query like `?level=3` is read with `call.request.queryParameters["level"]`. It is also a `String?`.
- A parameter is text, and it may be missing. `toIntOrNull()` turns it into a number, or into `null` when it is not one.
- Check the value, and answer 400 Bad Request when it is wrong. `return@get` leaves the handler after the answer.
- Never write `!!` on a parameter. A request without it would throw, and the client would see a 500.
- Compare Lambdaria's Axum routes in `crates/server/src/content/routes.rs`: `router()` maps `/content/master/{master_id}` with `get`, and the handler takes `Path` for the id and `Query` for `?lang=`. An unknown master is a 404.
- See the Ktor docs, "Routing".
```

```notes
2 = "A path parameter is a `String?`."
3 = "A query parameter is a `String?` too."
4 = "`toIntOrNull` gives `null` for a bad number."
5 = "A wrong value gets a 400, then the handler ends."
6 = "`!!` on a missing parameter would be a 500."
```

## params.kt

```kotlin
import io.ktor.client.request.get
import io.ktor.client.statement.bodyAsText
import io.ktor.server.application.Application
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.routing
import io.ktor.server.testing.testApplication

fun Application.module() {
    routing {
        get("/quests/{id}") {
            val id = call.parameters["id"]
            call.respondText("quest $id")
        }
        get("/search") {
            val level = call.request.queryParameters["level"] ?: "any"
            call.respondText("level $level")
        }
    }
}

fun main() = testApplication {
    application { module() }
    println(client.get("/quests/7").bodyAsText())
    println(client.get("/search?level=3").bodyAsText())
    println(client.get("/search").bodyAsText())
}
```

```output
quest 7
level 3
level any
```

```notes
11 = "`{id}` is a path parameter."
12 = "It arrives as text."
16 = "A query parameter, with a default when it is missing."
```

## validate.kt

```kotlin
import io.ktor.client.request.get
import io.ktor.client.statement.bodyAsText
import io.ktor.http.HttpStatusCode
import io.ktor.server.application.Application
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.routing
import io.ktor.server.testing.testApplication

fun Application.module() {
    routing {
        get("/quests/{id}") {
            val id = call.parameters["id"]?.toIntOrNull()
            if (id == null || id < 1) {
                call.respondText("id must be a positive number", status = HttpStatusCode.BadRequest)
                return@get
            }
            call.respondText("quest $id")
        }
    }
}

fun main() = testApplication {
    application { module() }
    for (path in listOf("/quests/7", "/quests/abc", "/quests/0")) {
        val response = client.get(path)
        println("$path -> ${response.status}: ${response.bodyAsText()}")
    }
}
```

```output
/quests/7 -> 200 OK: quest 7
/quests/abc -> 400 Bad Request: id must be a positive number
/quests/0 -> 400 Bad Request: id must be a positive number
```

```notes
13 = "A bad number becomes `null`, with no exception."
14 = "A missing, wrong or non-positive id."
15 = "The answer carries the 400 status."
16 = "The handler ends here."
```

## incident-missing.log

{{quiz:c2-incident-1}}

# call.respond, status codes and StatusPages

- `call.respond(status, message)` sets the status and the body.
- A status code tells the client what happened: 201, 204, 400, 404, 500.
- `StatusPages` maps exceptions to responses in one place.

## ideia.md

```md
# call.respond, status codes and StatusPages
- `call.respond(HttpStatusCode.Created, "quest created")` sets the status and the body in one call.
- The status says what happened: 201 Created, 204 No Content, 400 Bad Request, 404 Not Found, 500 Internal Server Error.
- A 2xx status means success and a 4xx means the client was wrong. A 5xx means the server failed.
- `install(StatusPages) { ... }` is a plugin. In it, `exception<T> { call, cause -> ... }` answers when a handler throws a `T`.
- `status(HttpStatusCode.NotFound) { call, status -> ... }` answers for a status that the routes left unanswered.
- An exception that no handler maps would become a bare 500. Map `Throwable` once, with a safe message that does not show the cause.
- A handler that catches an error and answers 200 hides the failure from the client, from the monitoring and from the logs.
- See the Ktor docs, "Status pages".
```

```notes
2 = "One call sets both the status and the body."
5 = "`exception<T>` turns a throw into an answer."
6 = "`status` answers for a status left unanswered."
7 = "Map `Throwable` and keep the cause out of the body."
8 = "A 200 on an error lies to every client."
```

## status.kt

```kotlin
import io.ktor.client.request.delete
import io.ktor.client.request.get
import io.ktor.client.request.post
import io.ktor.http.HttpStatusCode
import io.ktor.server.application.Application
import io.ktor.server.response.respond
import io.ktor.server.routing.delete
import io.ktor.server.routing.get
import io.ktor.server.routing.post
import io.ktor.server.routing.routing
import io.ktor.server.testing.testApplication

fun Application.module() {
    routing {
        post("/quests") { call.respond(HttpStatusCode.Created, "quest created") }
        delete("/quests/{id}") { call.respond(HttpStatusCode.NoContent) }
        get("/quests/{id}") { call.respond(HttpStatusCode.NotFound, "no such quest") }
    }
}

fun main() = testApplication {
    application { module() }
    println(client.post("/quests").status)
    println(client.delete("/quests/3").status)
    println(client.get("/quests/3").status)
}
```

```output
201 Created
204 No Content
404 Not Found
```

```notes
15 = "201: something was created."
16 = "204: done, and no body to send."
17 = "404: there is no such quest."
```

## pages.kt

```kotlin
import io.ktor.client.request.get
import io.ktor.client.statement.bodyAsText
import io.ktor.http.HttpStatusCode
import io.ktor.server.application.Application
import io.ktor.server.application.install
import io.ktor.server.plugins.statuspages.StatusPages
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.routing
import io.ktor.server.testing.testApplication

fun Application.module() {
    install(StatusPages) {
        exception<IllegalArgumentException> { call, cause ->
            call.respondText("bad request: ${cause.message}", status = HttpStatusCode.BadRequest)
        }
        exception<Throwable> { call, _ ->
            call.respondText("something went wrong", status = HttpStatusCode.InternalServerError)
        }
    }
    routing {
        get("/quests/{id}") {
            val id = requireNotNull(call.parameters["id"]?.toIntOrNull()) { "id must be a number" }
            call.respondText("quest $id")
        }
        get("/crash") { error("the ledger is locked") }
    }
}

fun main() = testApplication {
    application { module() }
    for (path in listOf("/quests/5", "/quests/xyz", "/crash")) {
        val response = client.get(path)
        println("$path -> ${response.status}: ${response.bodyAsText()}")
    }
}
```

```output
/quests/5 -> 200 OK: quest 5
/quests/xyz -> 400 Bad Request: bad request: id must be a number
/crash -> 500 Internal Server Error: something went wrong
```

```notes
13 = "`StatusPages` is a plugin, installed once."
14 = "An `IllegalArgumentException` becomes a 400."
17 = "Any other `Throwable` becomes a 500."
18 = "The message is safe: it does not show the cause."
23 = "`requireNotNull` throws an `IllegalArgumentException`."
26 = "This throws, and the handler above answers."
```

## trap-ok-error.kt

{{quiz:c3-trap-1}}

# Route groups and the order of plugins

- `route("/api") { ... }` groups routes under a prefix.
- `install` adds a plugin, and plugins run in the order they were installed.
- A plugin can be installed on one route only.

## ideia.md

```md
# Route groups and the order of plugins
- `route("/api") { ... }` gives its routes a common prefix. Groups can be nested.
- Inside a group, `get { ... }` with no path answers the prefix itself.
- A group keeps the module readable: each part of the API lives in its own block.
- `install(Plugin)` adds behavior around every call. Plugins that look at a call run in the order of the `install` lines.
- `createApplicationPlugin` makes a plugin, and its `onCall` block runs for every call.
- A plugin installed inside a `route` block, with `createRouteScopedPlugin`, runs only for the calls to that route.
- Install first the plugin that must see the call first, such as logging, and then the ones that depend on it.
- See the Ktor docs, "Routing" and "Custom plugins".
```

```notes
3 = "A group with no path answers its own prefix."
5 = "Plugins run in the order of `install`."
6 = "`onCall` runs for every call."
7 = "A route-scoped plugin sees only its own route."
```

## group.kt

```kotlin
import io.ktor.client.request.get
import io.ktor.client.statement.bodyAsText
import io.ktor.server.application.Application
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.route
import io.ktor.server.routing.routing
import io.ktor.server.testing.testApplication

fun Application.module() {
    routing {
        get("/") { call.respondText("hall") }
        route("/api") {
            route("/quests") {
                get { call.respondText("all quests") }
                get("/{id}") { call.respondText("quest ${call.parameters["id"]}") }
            }
            get("/health") { call.respondText("ok") }
        }
    }
}

fun main() = testApplication {
    application { module() }
    for (path in listOf("/api/quests", "/api/quests/4", "/api/health", "/quests")) {
        val response = client.get(path)
        println("$path -> ${response.status}: ${response.bodyAsText()}")
    }
}
```

```output
/api/quests -> 200 OK: all quests
/api/quests/4 -> 200 OK: quest 4
/api/health -> 200 OK: ok
/quests -> 404 Not Found:
```

```notes
13 = "Everything inside lives under `/api`."
14 = "A group inside a group: `/api/quests`."
15 = "No path: this answers `/api/quests`."
16 = "The full path is `/api/quests/{id}`."
```

## order.kt

```kotlin
import io.ktor.client.request.get
import io.ktor.server.application.Application
import io.ktor.server.application.createApplicationPlugin
import io.ktor.server.application.install
import io.ktor.server.request.uri
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.routing
import io.ktor.server.testing.testApplication

val First = createApplicationPlugin("First") {
    onCall { call -> println("first saw ${call.request.uri}") }
}

val Second = createApplicationPlugin("Second") {
    onCall { call -> println("second saw ${call.request.uri}") }
}

fun Application.module() {
    install(First)
    install(Second)
    routing {
        get("/hi") { call.respondText("hello") }
    }
}

fun main() = testApplication {
    application { module() }
    client.get("/hi")
    println("done")
}
```

```output
first saw /hi
second saw /hi
done
```

```notes
12 = "A plugin that reacts to every call."
20 = "Installed first, so it runs first."
21 = "Installed second, so it runs second."
```

## scoped.kt

```kotlin
import io.ktor.client.request.get
import io.ktor.server.application.Application
import io.ktor.server.application.createRouteScopedPlugin
import io.ktor.server.application.install
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.route
import io.ktor.server.routing.routing
import io.ktor.server.testing.testApplication

val AdminAudit = createRouteScopedPlugin("AdminAudit") {
    onCall { println("audit: admin call") }
}

fun Application.module() {
    routing {
        get("/open") { call.respondText("open to all") }
        route("/admin") {
            install(AdminAudit)
            get("/panel") { call.respondText("panel") }
        }
    }
}

fun main() = testApplication {
    application { module() }
    client.get("/open")
    println("open called")
    client.get("/admin/panel")
    println("panel called")
}
```

```output
open called
audit: admin call
panel called
```

```notes
11 = "A plugin that lives on one route."
19 = "Installed in the group, not in the application."
```

## incident-payroll.log

{{quiz:c4-incident-1}}

# Extra: embeddedServer and the engine

- `embeddedServer(Netty, port = 8080) { module() }` builds a real server.
- The engine, such as Netty, is what listens on the port.
- Nothing listens until you call `start`, and the examples never do.

## ideia.md

```md
# Extra: embeddedServer and the engine
- In production, `embeddedServer(Netty, port = 8080) { module() }` builds a server that will listen on a port.
- The engine, here Netty, is the part that accepts connections and turns them into calls. Your module does not know which engine runs it.
- `embeddedServer` only builds the server. The port opens when you call `start`, and `start(wait = true)` keeps `main` alive.
- A test does not need an engine to listen. `testApplication` sends the call straight into the module, which is why it is fast and uses no port.
- Because the module is the same function, a route that passes the test runs the same in production.
- The examples of this course never call `start`, so no port is opened.
- See the Ktor docs, "Server configuration in code".
```

```notes
3 = "The engine is the part that listens."
4 = "The port opens only at `start`."
5 = "A test skips the engine and calls the module."
6 = "The module is the same in both worlds."
```

## engine.kt

```kotlin
import io.ktor.server.application.Application
import io.ktor.server.engine.embeddedServer
import io.ktor.server.netty.Netty
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.routing

fun Application.module() {
    routing {
        get("/ping") { call.respondText("pong") }
    }
}

fun main() {
    val server = embeddedServer(Netty, port = 8080) { module() }
    println("engine: ${server.engine::class.simpleName}")
    println("started: no")
}
```

```output
engine: NettyApplicationEngine
started: no
```

```notes
15 = "The server is built, but the port is not open."
16 = "The engine is Netty's."
17 = "`start` was never called."
```

## incident-roster.log

{{quiz:c5-incident-1}}
