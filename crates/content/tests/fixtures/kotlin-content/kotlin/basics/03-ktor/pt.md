+++
title = "Uma rota"
npc = "Mestra Kotlina"
hello = ["Um servidor de teste, sem rede."]
after = "Agora você testa uma rota."
+++

# Rotas

- `testApplication` sobe o servidor só na memória.

## rota.kt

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
            get("/ola") { call.respondText("Olá do Ktor") }
        }
    }
    val response = client.get("/ola")
    println(response.status)
    println(response.bodyAsText())
}
```

```output
200 OK
Olá do Ktor
```
