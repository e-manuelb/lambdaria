+++
title = "WebSockets e plugins"
npc = "Mestra Tarsila Cabo"
hello = [
  "Bem-vindo ao escritório do porto. Cada navio que atraca mantém uma linha aberta conosco, e tudo que se diz nessa linha vai parar no diário de bordo.",
  "Um WebSocket é essa linha aberta: uma corrotina por navio, uma sala que todos escutam e um diário que nunca pode guardar um segredo. Deixe-me mostrar como manter as linhas ocupadas sem deixar um navio lento travar os outros.",
]
after = "Bom. Uma corrotina por sessão, uma sala que nunca espera pelo mais lento, nada secreto no log e um limite para o que um cliente pode enviar."

[techniques.one-coroutine-per-websocket-session]
name = "Uma corrotina por sessão WebSocket"
desc = "Cada sessão WebSocket roda na própria corrotina, e as variáveis locais dela pertencem só a ela. Para alcançar as outras sessões, ela passa por uma sala compartilhada, um `SharedFlow`, e a sala nunca deve esperar por uma sessão lenta."

[techniques.never-log-secrets]
name = "Nunca registre segredos"
desc = "Uma linha de log sobrevive à requisição, e muita gente pode lê-la. Um cookie, um token ou uma senha nunca entra nela, então o `CallLogging` recebe um `format` que cita só o que é seguro: o método, o caminho e o status."

[techniques.limit-rate-and-frame-size]
name = "Limite a taxa e o tamanho do quadro"
desc = "O plugin `RateLimit` recusa um cliente que pede demais, e o `maxFrameSize` fecha uma sessão que manda um quadro grande demais. Um servidor sem limite deixa um cliente usar tudo o que tem."
+++

# O plugin WebSockets

- `install(WebSockets)` deixa uma rota promover uma requisição HTTP a sessão.
- `incoming` entrega os quadros que o cliente manda, e `send` escreve para o cliente.
- `testApplication` roda tudo em memória, com um cliente que fala WebSocket.

## ideia.md

```md
# O plugin WebSockets
- Um WebSocket começa como uma requisição HTTP que o servidor promove. Depois disso, os dois lados podem enviar a qualquer momento.
- `install(WebSockets)` liga o recurso, e `webSocket("/caminho") { ... }` dentro de `routing` declara o endpoint.
- O bloco é uma sessão. `incoming` é o canal de `Frame`s vindos do cliente, `outgoing` é o canal para o cliente, e `send("texto")` escreve um quadro de texto nele.
- Um quadro de texto é um `Frame.Text`, e `readText()` dá a string dele. Há outros quadros: binário, ping, pong e close.
- `for (frame in incoming)` termina quando o cliente fecha, então o código depois do laço é onde a sessão se despede.
- Qualquer lado pode fechar com um `CloseReason`, um código mais uma mensagem. `closeReason` diz ao outro lado o motivo.
- O cliente de teste também precisa de `install(WebSockets)`, no próprio `createClient`. Nenhuma porta é aberta.
- Compare com o Rust do Lambdaria: o endpoint `/ws` é uma tarefa por cliente conectado (`crates/server/src/ws.rs`, ADR 010).
- Veja a documentação do Ktor, "WebSockets".
```

```notes
3 = "O servidor precisa do plugin, e o cliente de teste também."
4 = "`incoming` é um canal, como no capítulo sobre canais."
6 = "O laço termina sozinho quando o cliente sai."
7 = "O código de fechamento diz por que a sessão acabou."
```

## eco.kt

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
            webSocket("/eco") {
                for (quadro in incoming) {
                    if (quadro is Frame.Text) send("eco: ${quadro.readText()}")
                }
            }
        }
    }
    val cliente = createClient { install(ClientWebSockets) }
    cliente.webSocket("/eco") {
        send("ping")
        println((incoming.receive() as Frame.Text).readText())
        send("de novo")
        println((incoming.receive() as Frame.Text).readText())
    }
    println("fechado")
}
```

```output
eco: ping
eco: de novo
fechado
```

```notes
11 = "O plugin entra primeiro no servidor."
13 = "Cada execução deste bloco é uma sessão."
14 = "Cada quadro que o cliente manda chega aqui."
20 = "O cliente de teste tem o próprio plugin."
21 = "O bloco do cliente é o lado dele da sessão."
```

## despedida.kt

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
    val acabou = CompletableDeferred<Unit>()
    application {
        install(WebSockets)
        routing {
            webSocket("/porta") {
                for (quadro in incoming) {
                    val texto = (quadro as? Frame.Text)?.readText() ?: continue
                    if (texto == "sair") close(CloseReason(CloseReason.Codes.NORMAL, "ate logo"))
                    else send("visto: $texto")
                }
                println("servidor: laco acabou")
                acabou.complete(Unit)
            }
        }
    }
    val cliente = createClient { install(ClientWebSockets) }
    cliente.webSocket("/porta") {
        send("ola")
        println((incoming.receive() as Frame.Text).readText())
        send("sair")
        val motivo = closeReason.await()
        acabou.await()
        println("cliente: ${motivo?.knownReason} ${motivo?.message}")
    }
    println("pronto")
}
```

```output
visto: ola
servidor: laco acabou
cliente: NORMAL ate logo
pronto
```

```notes
17 = "Quadros que não são texto são pulados."
18 = "O servidor fecha com um código e uma mensagem."
21 = "O laço acabou, então a sessão terminou."
31 = "O cliente lê por que o servidor fechou."
```

# Uma sala para muitas sessões

- Cada sessão é uma corrotina própria, com variáveis locais próprias.
- Um `SharedFlow` é a sala: uma sessão emite, todas as sessões coletam.
- Uma sessão lenta não pode travar as outras.

## ideia.md

```md
# Uma sala para muitas sessões
- Cada sessão roda na própria corrotina. Um `var` declarado dentro do bloco `webSocket` pertence só àquela sessão.
- Para falar com as outras sessões, compartilhe algo fora do bloco. Um `MutableSharedFlow<String>` é uma sala: `emit` envia a todos que coletam.
- Dentro de cada sessão, `launch { sala.collect { send(it) } }` repassa a sala para aquele cliente, enquanto o laço em `incoming` lê o que o cliente diz.
- Cancele o job de repasse quando a sessão acabar, ou ele continua inscrito à toa.
- `emit` suspende enquanto um coletor está atrasado e o buffer está cheio. Um cliente lento trava então quem envia, e todo cliente que espera esse emissor.
- Dê um buffer à sala com `extraBufferCapacity` e escolha o `onBufferOverflow`: `DROP_OLDEST` mantém a sala andando, e o cliente lento perde as mensagens mais antigas.
- `tryEmit` nunca suspende: devolve `false` quando o valor não cabe.
- Compare com o Rust do Lambdaria: cada membro tem uma caixa de saída limitada, e a sala nunca espera por ela (`crates/server/src/room.rs`, ADR 010).
- Veja a documentação do Ktor, "WebSockets".
```

```notes
2 = "Uma variável local do bloco é privada da sessão."
3 = "Um `SharedFlow` é a sala."
4 = "Uma corrotina repassa a sala, e o laço em `incoming` lê o cliente."
6 = "`emit` suspende quando o buffer está cheio."
7 = "`DROP_OLDEST` mantém a sala andando."
```

## sala.kt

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
    val sala = MutableSharedFlow<String>(extraBufferCapacity = 16)
    application {
        install(WebSockets)
        routing {
            webSocket("/sala") {
                val repasse = launch { sala.collect { send(it) } }
                for (quadro in incoming) {
                    if (quadro is Frame.Text) sala.emit(quadro.readText())
                }
                repasse.cancel()
            }
        }
    }
    val cliente = createClient { install(ClientWebSockets) }
    coroutineScope {
        val bia = launch {
            cliente.webSocket("/sala") {
                println("bia recebeu: ${(incoming.receive() as Frame.Text).readText()}")
            }
        }
        cliente.webSocket("/sala") {
            sala.subscriptionCount.first { it == 2 }
            send("ola sala")
            val ouvido = (incoming.receive() as Frame.Text).readText()
            bia.join()
            println("ana recebeu: $ouvido")
        }
    }
}
```

```output
bia recebeu: ola sala
ana recebeu: ola sala
```

```notes
14 = "A sala: um buffer de 16 deixa o `emit` voltar na hora."
19 = "A corrotina própria desta sessão repassa a sala ao cliente dela."
21 = "O que um cliente diz vai para todas as sessões."
23 = "Quando a sessão acaba, ela sai da sala."
35 = "Espera até as duas sessões estarem na sala."
```

## conta.kt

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
            webSocket("/conta") {
                var mensagens = 0
                for (quadro in incoming) {
                    if (quadro is Frame.Text) send("#${++mensagens} ${quadro.readText()}")
                }
            }
        }
    }
    val cliente = createClient { install(ClientWebSockets) }
    for ((nome, palavras) in listOf("ana" to listOf("a", "b", "c"), "bia" to listOf("x"))) {
        cliente.webSocket("/conta") {
            for (p in palavras) {
                send(p)
                println("$nome: ${(incoming.receive() as Frame.Text).readText()}")
            }
        }
    }
}
```

```output
ana: #1 a
ana: #2 b
ana: #3 c
bia: #1 x
```

```notes
14 = "Declarada dentro do bloco: um contador para cada sessão."
16 = "Uma sessão nova recomeça em 1."
22 = "Duas sessões, uma depois da outra."
```

## cliente_lento.kt

```kotlin
import kotlinx.coroutines.*
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.flow.MutableSharedFlow

fun main() = runBlocking {
    val portao = CompletableDeferred<Unit>()
    val estrito = MutableSharedFlow<Int>(extraBufferCapacity = 2)
    val lento1 = launch { estrito.collect { portao.await() } }
    val perde = MutableSharedFlow<Int>(extraBufferCapacity = 2, onBufferOverflow = BufferOverflow.DROP_OLDEST)
    val lento2 = launch { perde.collect { portao.await() } }
    yield()
    println("estrito: ${(1..6).map { estrito.tryEmit(it) }}")
    println("perde: ${(1..6).map { perde.tryEmit(it) }}")
    lento1.cancel()
    lento2.cancel()
}
```

```output
estrito: [true, true, false, false, false, false]
perde: [true, true, true, true, true, true]
```

```notes
6 = "O portão nunca abre, então os coletores nunca terminam um valor."
7 = "A política de estouro padrão suspende."
9 = "Esta sala descarta o valor mais antigo."
12 = "Dois cabem, depois o buffer enche e `tryEmit` diz `false`."
```

## incidente-cliente-lento.log

{{quiz:c2-incident-1}}

# Logs sem segredos

- `CallLogging` escreve uma linha de log para cada chamada, via SLF4J.
- A linha padrão tem o método, a URI e o status.
- Um `format` próprio decide o que entra, e um segredo nunca entra.

## ideia.md

```md
# Logs sem segredos
- `install(CallLogging)` escreve uma linha para cada requisição. Ele registra via SLF4J, então a linha vai para onde o backend do logger mandar.
- A mensagem padrão tem o status, o método, a URI com a query string e o tempo gasto.
- Uma query string pode conter um token, e um header ou um cookie pode conter uma sessão. Se chega a um log, todo mundo que lê o log pode usá-lo.
- `format { call -> ... }` troca a mensagem. Cite só o que é seguro: o método, o caminho e o status.
- `filter { call -> ... }` pula chamadas que você não quer registrar, como um health check.
- `logger` escolhe o logger SLF4J, `level` o nível, e `mdc` acrescenta um campo a toda linha de uma chamada, como um id de requisição.
- `call.application.log` é o logger do app. O que se escreve ali é tão público quanto o resto do log.
- Veja a documentação do Ktor, "Call logging".
```

```notes
3 = "`call.request.uri` inclui a query string, então um token nela é registrado."
4 = "Um cookie que chega a um log pode ser usado por quem o lê."
5 = "`format` é onde você escolhe o que é seguro escrever."
6 = "`filter` deixa o ruído de fora."
```

## registro.kt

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
    logsParaStdout()
    testApplication {
        application {
            install(CallLogging) {
                logger = LoggerFactory.getLogger("porto")
                format { chamada -> "${chamada.request.httpMethod.value} ${chamada.request.uri} -> ${chamada.response.status()}" }
            }
            routing {
                get("/entrar") { call.respondText("bem-vinda") }
            }
        }
        client.get("/entrar?usuaria=ana&token=s3cr3t")
    }
}

fun logsParaStdout() {
    System.setProperty("org.slf4j.simpleLogger.logFile", "System.out")
    System.setProperty("org.slf4j.simpleLogger.showDateTime", "false")
    System.setProperty("org.slf4j.simpleLogger.showThreadName", "false")
    System.setProperty("org.slf4j.simpleLogger.defaultLogLevel", "warn")
    System.setProperty("org.slf4j.simpleLogger.log.porto", "info")
}
```

```output
INFO porto - GET /entrar?usuaria=ana&token=s3cr3t -> 200 OK
```

```notes
15 = "O SLF4J escolhe o logger pelo nome."
16 = "`uri` tem a query string, token incluído."
22 = "O token viaja na URL."
26 = "Só para as linhas de log aparecerem na saída."
```

## formato.kt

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
    logsParaStdout()
    testApplication {
        application {
            install(CallLogging) {
                logger = LoggerFactory.getLogger("porto")
                filter { it.request.path() != "/saude" }
                format { chamada -> "${chamada.request.httpMethod.value} ${chamada.request.path()} -> ${chamada.response.status()}" }
            }
            routing {
                get("/entrar") { call.respondText("bem-vinda") }
                get("/saude") { call.respondText("ok") }
            }
        }
        client.get("/saude")
        client.get("/entrar?usuaria=ana&token=s3cr3t") { header("Cookie", "sessao=abc123") }
    }
}

fun logsParaStdout() {
    System.setProperty("org.slf4j.simpleLogger.logFile", "System.out")
    System.setProperty("org.slf4j.simpleLogger.showDateTime", "false")
    System.setProperty("org.slf4j.simpleLogger.showThreadName", "false")
    System.setProperty("org.slf4j.simpleLogger.defaultLogLevel", "warn")
    System.setProperty("org.slf4j.simpleLogger.log.porto", "info")
}
```

```output
INFO porto - GET /entrar -> 200 OK
```

```notes
17 = "O health check nem é registrado."
18 = "`path()` deixa a query string de fora."
25 = "Nenhuma linha de log para esta chamada."
26 = "O cookie é enviado, e o logger nunca o lê."
```

## armadilha-cookie-no-log.kt

{{quiz:c3-trap-1}}

# Limites: taxa e tamanho do quadro

- `RateLimit` conta as requisições de cada chave e responde `429` quando uma chave passa do limite.
- `maxFrameSize` fecha uma sessão WebSocket que manda um quadro grande demais.
- Os dois põem o limite no servidor, onde o cliente não pode discutir.

## ideia.md

```md
# Limites: taxa e tamanho do quadro
- `install(RateLimit) { register { rateLimiter(limit = 3, refillPeriod = 60.seconds) } }` dá a cada chave 3 requisições, e mais uma a cada período de reposição.
- `rateLimit { ... }` em volta de rotas aplica o limitador a elas. Uma chamada acima do limite recebe `429 Too Many Requests`, com um header `Retry-After`.
- Por padrão a chave é o endereço do cliente. `requestKey { call -> ... }` escolhe outra, como um id de conta lido da chamada.
- Cada chave tem o próprio balde: um cliente barulhento não gasta a vez de outro.
- Um WebSocket tem a própria guarda: `install(WebSockets) { maxFrameSize = 64 }` fecha uma sessão que manda um quadro com mais de 64 bytes, com o código `TOO_BIG`.
- Um limite é uma escolha com um número. Escolha-o pelo que um cliente real precisa, não pelo que o servidor aguentaria num dia bom.
- Compare com o Rust do Lambdaria: um balde de fichas por conexão, e uma conexão que fica acima do limite é fechada (`crates/server/src/limit.rs`).
- Veja a documentação do Ktor, "Rate limiting" e "WebSockets".
```

```notes
2 = "O limitador é um balde de fichas para cada chave."
3 = "Acima do limite é `429`."
4 = "Escolha a chave com `requestKey`."
6 = "Uma sessão que manda um quadro grande demais é fechada."
```

## limite.kt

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
                requestKey { chamada -> chamada.request.headers["X-Jogador"] ?: "anonimo" }
            }
        }
        routing {
            rateLimit {
                get("/ping") { call.respondText("pong") }
            }
        }
    }
    for (jogador in listOf("ana", "ana", "ana", "bia")) {
        val resposta = client.get("/ping") { header("X-Jogador", jogador) }
        println("$jogador: ${resposta.status}")
    }
}
```

```output
ana: 200 OK
ana: 200 OK
ana: 429 Too Many Requests
bia: 200 OK
```

```notes
14 = "Duas requisições por chave, repostas devagar."
15 = "O balde é escolhido pelo header do jogador."
19 = "Só as rotas de dentro são limitadas."
24 = "Ana pede três vezes, Bia uma."
```

## quadro_grande.kt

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
            webSocket("/nota") {
                for (quadro in incoming) {
                    if (quadro is Frame.Text) send("guardei ${quadro.readText().length}")
                }
            }
        }
    }
    val cliente = createClient { install(ClientWebSockets) }
    cliente.webSocket("/nota") {
        send("curto")
        println((incoming.receive() as Frame.Text).readText())
        send("x".repeat(40))
        val motivo = closeReason.await()
        println("fechado: ${motivo?.knownReason}")
    }
}
```

```output
guardei 5
fechado: TOO_BIG
```

```notes
11 = "Nenhum quadro acima de 16 bytes é aceito."
22 = "Um quadro pequeno passa."
24 = "40 bytes passam do limite."
25 = "O servidor fechou a sessão com `TOO_BIG`."
```

# Extra: fechar as sessões no desligamento

- Um servidor que vai parar deve avisar as sessões, não cortá-las.
- `ApplicationStopping` é o evento levantado quando a aplicação começa a parar.
- Feche cada sessão com `GOING_AWAY`, para o cliente saber que deve reconectar.

## ideia.md

```md
# Extra: fechar as sessões no desligamento
- Quando um servidor para, todo WebSocket aberto seria cortado. O cliente vê um fim abrupto e não distingue uma queda de um deploy.
- Guarde um conjunto das sessões vivas. Uma sessão se adiciona quando começa e se remove quando acaba.
- `monitor.subscribe(ApplicationStopping) { ... }` roda o seu código quando a parada começa, antes de o motor cair.
- Nesse código, feche cada sessão com `CloseReason(CloseReason.Codes.GOING_AWAY, "reiniciando")`. Um cliente que vê `GOING_AWAY` reconecta na hora.
- `embeddedServer(Netty, port = 8080) { ... }.start(wait = true)` é a entrada de verdade, e `stop(gracePeriodMillis, timeoutMillis)` dá tempo para as sessões saírem. Os exemplos nunca abrem uma porta.
- O período de graça também é um limite: uma sessão que não sai a tempo é cortada.
- Veja a documentação do Ktor, "Server engines" e "WebSockets".
```

```notes
3 = "Toda sessão se adiciona e se remove."
4 = "`ApplicationStopping` roda antes de o motor cair."
5 = "`GOING_AWAY` avisa o cliente que o servidor está saindo."
```

## encerrar.kt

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
    val vivas = ConcurrentHashMap.newKeySet<DefaultWebSocketServerSession>()
    val saiu = CompletableDeferred<Unit>()
    application {
        install(WebSockets)
        monitor.subscribe(ApplicationStopping) {
            runBlocking {
                vivas.forEach { it.close(CloseReason(CloseReason.Codes.GOING_AWAY, "reiniciando")) }
            }
        }
        routing {
            webSocket("/viva") {
                vivas.add(this)
                try {
                    send("pronta")
                    for (quadro in incoming) { }
                } finally {
                    vivas.remove(this)
                    saiu.complete(Unit)
                }
            }
        }
    }
    val cliente = createClient { install(ClientWebSockets) }
    cliente.webSocket("/viva") {
        incoming.receive()
        println("sessoes: ${vivas.size}")
        application.monitor.raise(ApplicationStopping, application)
        val motivo = closeReason.await()
        println("cliente: ${motivo?.knownReason} ${motivo?.message}")
    }
    saiu.await()
    println("sessoes restantes: ${vivas.size}")
}
```

```output
sessoes: 1
cliente: GOING_AWAY reiniciando
sessoes restantes: 0
```

```notes
13 = "Um conjunto das sessões vivas."
17 = "Roda quando a aplicação começa a parar."
19 = "O código de fechamento diz ao cliente que volte depois."
24 = "A sessão se registra."
29 = "E sempre se desregistra, mesmo com erro."
39 = "O teste levanta o evento que uma parada de verdade levantaria."
```

## incidente-binario.log

{{quiz:c5-incident-1}}

## incidente-tentativas.log

{{quiz:c5-incident-2}}
