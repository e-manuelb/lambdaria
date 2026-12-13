+++
title = "A route"
npc = "Master Kotlina"
hello = ["A test server, without a network."]
after = "Now you test a route."
+++

# Routes

- `testApplication` starts the server in memory only.

## route.kt

```kotlin
import io.ktor.client.request.get
import io.ktor.client.statement.bodyAsText
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.routing
import io.ktor.server.testing.testApplication

fun main() = testApplication {
    application {
        routing {
            get("/hello") { call.respondText("Hello from Ktor") }
        }
    }
    val response = client.get("/hello")
    println(response.status)
    println(response.bodyAsText())
}
```

```output
200 OK
Hello from Ktor
```
