+++
title = "HTTP com Ktor"
npc = "Mestre Caio Marés"
hello = [
  "Bem-vindo ao portão do salão da guilda. Todo visitante bate com um método e um caminho, e alguém precisa decidir qual porta se abre.",
  "O Ktor é esse porteiro. Vou mostrar como montar as portas, ler o que o visitante traz, responder com o status certo e testar o salão inteiro sem abrir uma única porta de rede de verdade.",
]
after = "Bom. Teste cada rota em memória, transforme cada falha num status verdadeiro e confira o que o visitante manda antes de usar."

[techniques.test-routes-with-testapplication]
name = "Teste rotas com `testApplication`"
desc = "O `testApplication` roda o seu módulo em memória e dá um cliente que o chama, sem porta e sem rede. Chame a rota como um cliente faria e confira o status e o corpo, assim o teste é rápido e não depende da máquina."

[techniques.statuspages-turns-errors-into-responses]
name = "`StatusPages` transforma erros em respostas"
desc = "Instale o `StatusPages` e mapeie cada exceção para um status e uma mensagem curta num só lugar. Um handler que responde 200 para uma falha a esconde do cliente e dos logs. Um erro desconhecido vira um 500 com mensagem segura."

[techniques.validate-parameters-at-the-route]
name = "Valide parâmetros na rota"
desc = "Um parâmetro de caminho ou de consulta é texto de fora. Converta e confira na rota, e responda 400 quando faltar ou estiver errado. Nunca use `!!` num parâmetro: se faltar, ele quebra com um 500."
+++

# Um módulo e a DSL de rotas

- Uma aplicação Ktor é uma função de extensão de `Application`, em geral chamada `modulo`.
- `routing { get("/caminho") { ... } }` liga um método e um caminho a um handler.
- O `testApplication` chama o módulo em memória, sem porta.

## ideia.md

```md
# Um módulo e a DSL de rotas
- Uma aplicação Ktor é uma função que configura uma `Application`. Por hábito ela é uma extensão, `fun Application.modulo()`.
- `routing { ... }` abre o bloco de rotas. Dentro dele, `get`, `post` e `delete` ligam um método HTTP e um caminho a um handler.
- Um handler é uma lambda com um `call` no escopo. `call.respondText("pong")` responde a requisição.
- Um handler é uma lambda `suspend`, então pode chamar outras funções `suspend`.
- `testApplication { application { modulo() } }` roda o módulo em memória, e o `client` o chama como um cliente de verdade. Nenhuma porta é aberta.
- Um caminho que nenhuma rota atende recebe 404. Um caminho que existe, mas não para aquele método, recebe 405.
- Uma função de extensão precisa de um receptor: `modulo()` sozinho, num `main` comum, não compila.
- Veja a documentação do Ktor, "Routing" e "Testing in Ktor Server".
```

```notes
2 = "Um módulo é uma extensão de `Application`."
3 = "`routing` guarda o mapa das portas."
6 = "O cliente de teste chama o módulo em memória."
7 = "Caminho errado é 404, e método errado é 405."
8 = "`modulo` precisa de uma `Application` para configurar."
```

## ola.kt

```kotlin
import io.ktor.client.request.get
import io.ktor.client.statement.bodyAsText
import io.ktor.server.application.Application
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.routing
import io.ktor.server.testing.testApplication

fun Application.modulo() {
    routing {
        get("/ping") { call.respondText("pong") }
        get("/") { call.respondText("Salao da guilda") }
    }
}

fun main() = testApplication {
    application { modulo() }
    val certo = client.get("/ping")
    println("${certo.status}: ${certo.bodyAsText()}")
    val ausente = client.get("/nada")
    println(ausente.status)
}
```

```output
200 OK: pong
404 Not Found
```

```notes
9 = "O módulo é uma extensão de `Application`."
11 = "Uma rota: o método e o caminho."
16 = "O `testApplication` roda tudo sem porta."
17 = "O módulo entra na aplicação de teste."
18 = "O cliente chama a rota em memória."
20 = "Nenhuma rota atende este caminho."
```

## verbos.kt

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

fun Application.modulo() {
    routing {
        get("/juramento") { call.respondText("ler o juramento") }
        post("/juramento") { call.respondText("juramento assinado") }
    }
}

fun main() = testApplication {
    application { modulo() }
    println(client.get("/juramento").status)
    println(client.post("/juramento").status)
    println(client.delete("/juramento").status)
}
```

```output
200 OK
200 OK
405 Method Not Allowed
```

```notes
13 = "O mesmo caminho, com o método `get`."
14 = "O mesmo caminho, com o método `post`."
22 = "Não há rota para `delete`, então a resposta é 405."
```

## sozinha.kt

```kotlin
import io.ktor.server.application.Application
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.routing

fun Application.modulo() {
    routing {
        get("/ping") { call.respondText("pong") }
    }
}

fun main() {
    modulo()
}
```

```output
sozinha.kt:13:5: error: unresolved reference 'modulo'.
    modulo()
    ^^^^^^
```

```notes
13 = "Não há `Application` aqui para configurar."
```

# Parâmetros de caminho e de consulta

- `call.parameters["id"]` lê um parâmetro de caminho, que é texto ou nulo.
- `call.request.queryParameters` lê a parte depois do `?`.
- Converta e confira cada parâmetro, e responda 400 quando estiver errado.

## ideia.md

```md
# Parâmetros de caminho e de consulta
- Um caminho como `/missoes/{id}` tem um parâmetro. `call.parameters["id"]` o entrega como `String?`.
- Uma consulta como `?nivel=3` se lê com `call.request.queryParameters["nivel"]`. Também é um `String?`.
- Um parâmetro é texto, e pode faltar. `toIntOrNull()` o transforma em número, ou em `null` quando não é um.
- Confira o valor e responda 400 Bad Request quando estiver errado. `return@get` sai do handler depois da resposta.
- Nunca escreva `!!` num parâmetro. Uma requisição sem ele lançaria uma exceção, e o cliente veria um 500.
- Compare as rotas Axum do Lambdaria em `crates/server/src/content/routes.rs`: o `router()` liga `/content/master/{master_id}` com `get`, e o handler recebe `Path` para o id e `Query` para o `?lang=`. Um mestre desconhecido é 404.
- Veja a documentação do Ktor, "Routing".
```

```notes
2 = "Um parâmetro de caminho é um `String?`."
3 = "Um parâmetro de consulta também é um `String?`."
4 = "`toIntOrNull` dá `null` para um número ruim."
5 = "Um valor errado recebe 400, e o handler termina."
6 = "`!!` num parâmetro ausente seria um 500."
```

## parametros.kt

```kotlin
import io.ktor.client.request.get
import io.ktor.client.statement.bodyAsText
import io.ktor.server.application.Application
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.routing
import io.ktor.server.testing.testApplication

fun Application.modulo() {
    routing {
        get("/missoes/{id}") {
            val id = call.parameters["id"]
            call.respondText("missao $id")
        }
        get("/busca") {
            val nivel = call.request.queryParameters["nivel"] ?: "qualquer"
            call.respondText("nivel $nivel")
        }
    }
}

fun main() = testApplication {
    application { modulo() }
    println(client.get("/missoes/7").bodyAsText())
    println(client.get("/busca?nivel=3").bodyAsText())
    println(client.get("/busca").bodyAsText())
}
```

```output
missao 7
nivel 3
nivel qualquer
```

```notes
11 = "`{id}` é um parâmetro de caminho."
12 = "Ele chega como texto."
16 = "Um parâmetro de consulta, com padrão quando falta."
```

## validar.kt

```kotlin
import io.ktor.client.request.get
import io.ktor.client.statement.bodyAsText
import io.ktor.http.HttpStatusCode
import io.ktor.server.application.Application
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.routing
import io.ktor.server.testing.testApplication

fun Application.modulo() {
    routing {
        get("/missoes/{id}") {
            val id = call.parameters["id"]?.toIntOrNull()
            if (id == null || id < 1) {
                call.respondText("id deve ser um numero positivo", status = HttpStatusCode.BadRequest)
                return@get
            }
            call.respondText("missao $id")
        }
    }
}

fun main() = testApplication {
    application { modulo() }
    for (caminho in listOf("/missoes/7", "/missoes/abc", "/missoes/0")) {
        val resposta = client.get(caminho)
        println("$caminho -> ${resposta.status}: ${resposta.bodyAsText()}")
    }
}
```

```output
/missoes/7 -> 200 OK: missao 7
/missoes/abc -> 400 Bad Request: id deve ser um numero positivo
/missoes/0 -> 400 Bad Request: id deve ser um numero positivo
```

```notes
13 = "Um número ruim vira `null`, sem exceção."
14 = "Um id ausente, errado ou não positivo."
15 = "A resposta leva o status 400."
16 = "O handler termina aqui."
```

## incidente-faltou.log

{{quiz:c2-incident-1}}

# call.respond, códigos de status e StatusPages

- `call.respond(status, mensagem)` define o status e o corpo.
- Um código de status diz ao cliente o que aconteceu: 201, 204, 400, 404, 500.
- O `StatusPages` mapeia exceções para respostas num só lugar.

## ideia.md

```md
# call.respond, códigos de status e StatusPages
- `call.respond(HttpStatusCode.Created, "missao criada")` define o status e o corpo numa só chamada.
- O status diz o que aconteceu: 201 Created, 204 No Content, 400 Bad Request, 404 Not Found, 500 Internal Server Error.
- Um status 2xx é sucesso e um 4xx quer dizer que o cliente errou. Um 5xx quer dizer que o servidor falhou.
- `install(StatusPages) { ... }` é um plugin. Dentro dele, `exception<T> { call, cause -> ... }` responde quando um handler lança um `T`.
- `status(HttpStatusCode.NotFound) { call, status -> ... }` responde por um status que as rotas deixaram sem resposta.
- Uma exceção que nenhum handler mapeia viraria um 500 seco. Mapeie `Throwable` uma vez, com uma mensagem segura que não mostra a causa.
- Um handler que captura o erro e responde 200 esconde a falha do cliente, do monitoramento e dos logs.
- Veja a documentação do Ktor, "Status pages".
```

```notes
2 = "Uma chamada define o status e o corpo."
5 = "`exception<T>` transforma um throw numa resposta."
6 = "`status` responde por um status sem resposta."
7 = "Mapeie `Throwable` e deixe a causa fora do corpo."
8 = "Um 200 num erro mente para todo cliente."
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

fun Application.modulo() {
    routing {
        post("/missoes") { call.respond(HttpStatusCode.Created, "missao criada") }
        delete("/missoes/{id}") { call.respond(HttpStatusCode.NoContent) }
        get("/missoes/{id}") { call.respond(HttpStatusCode.NotFound, "missao inexistente") }
    }
}

fun main() = testApplication {
    application { modulo() }
    println(client.post("/missoes").status)
    println(client.delete("/missoes/3").status)
    println(client.get("/missoes/3").status)
}
```

```output
201 Created
204 No Content
404 Not Found
```

```notes
15 = "201: algo foi criado."
16 = "204: feito, e sem corpo para enviar."
17 = "404: não existe essa missão."
```

## paginas.kt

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

fun Application.modulo() {
    install(StatusPages) {
        exception<IllegalArgumentException> { call, causa ->
            call.respondText("requisicao ruim: ${causa.message}", status = HttpStatusCode.BadRequest)
        }
        exception<Throwable> { call, _ ->
            call.respondText("algo deu errado", status = HttpStatusCode.InternalServerError)
        }
    }
    routing {
        get("/missoes/{id}") {
            val id = requireNotNull(call.parameters["id"]?.toIntOrNull()) { "id deve ser um numero" }
            call.respondText("missao $id")
        }
        get("/falha") { error("o livro-caixa esta trancado") }
    }
}

fun main() = testApplication {
    application { modulo() }
    for (caminho in listOf("/missoes/5", "/missoes/xyz", "/falha")) {
        val resposta = client.get(caminho)
        println("$caminho -> ${resposta.status}: ${resposta.bodyAsText()}")
    }
}
```

```output
/missoes/5 -> 200 OK: missao 5
/missoes/xyz -> 400 Bad Request: requisicao ruim: id deve ser um numero
/falha -> 500 Internal Server Error: algo deu errado
```

```notes
13 = "O `StatusPages` é um plugin, instalado uma vez."
14 = "Uma `IllegalArgumentException` vira um 400."
17 = "Qualquer outro `Throwable` vira um 500."
18 = "A mensagem é segura: não mostra a causa."
23 = "`requireNotNull` lança uma `IllegalArgumentException`."
26 = "Isto lança, e o handler acima responde."
```

## armadilha-erro-200.kt

{{quiz:c3-trap-1}}

# Grupos de rotas e a ordem dos plugins

- `route("/api") { ... }` agrupa rotas sob um prefixo.
- `install` adiciona um plugin, e os plugins rodam na ordem em que foram instalados.
- Um plugin pode ser instalado numa só rota.

## ideia.md

```md
# Grupos de rotas e a ordem dos plugins
- `route("/api") { ... }` dá às suas rotas um prefixo comum. Os grupos podem ser aninhados.
- Dentro de um grupo, `get { ... }` sem caminho responde ao próprio prefixo.
- Um grupo mantém o módulo legível: cada parte da API vive no seu próprio bloco.
- `install(Plugin)` adiciona um comportamento em volta de toda chamada. Os plugins que olham a chamada rodam na ordem das linhas `install`.
- `createApplicationPlugin` cria um plugin, e o bloco `onCall` dele roda a cada chamada.
- Um plugin instalado dentro de um bloco `route`, com `createRouteScopedPlugin`, roda só para as chamadas daquela rota.
- Instale primeiro o plugin que deve ver a chamada primeiro, como o log, e depois os que dependem dele.
- Veja a documentação do Ktor, "Routing" e "Custom plugins".
```

```notes
3 = "Um grupo sem caminho responde ao próprio prefixo."
5 = "Os plugins rodam na ordem do `install`."
6 = "`onCall` roda a cada chamada."
7 = "Um plugin de rota só vê a própria rota."
```

## grupo.kt

```kotlin
import io.ktor.client.request.get
import io.ktor.client.statement.bodyAsText
import io.ktor.server.application.Application
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.route
import io.ktor.server.routing.routing
import io.ktor.server.testing.testApplication

fun Application.modulo() {
    routing {
        get("/") { call.respondText("salao") }
        route("/api") {
            route("/missoes") {
                get { call.respondText("todas as missoes") }
                get("/{id}") { call.respondText("missao ${call.parameters["id"]}") }
            }
            get("/saude") { call.respondText("ok") }
        }
    }
}

fun main() = testApplication {
    application { modulo() }
    for (caminho in listOf("/api/missoes", "/api/missoes/4", "/api/saude", "/missoes")) {
        val resposta = client.get(caminho)
        println("$caminho -> ${resposta.status}: ${resposta.bodyAsText()}")
    }
}
```

```output
/api/missoes -> 200 OK: todas as missoes
/api/missoes/4 -> 200 OK: missao 4
/api/saude -> 200 OK: ok
/missoes -> 404 Not Found:
```

```notes
13 = "Tudo aqui dentro vive sob `/api`."
14 = "Um grupo dentro de um grupo: `/api/missoes`."
15 = "Sem caminho: isto responde `/api/missoes`."
16 = "O caminho completo é `/api/missoes/{id}`."
```

## ordem.kt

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

val Primeiro = createApplicationPlugin("Primeiro") {
    onCall { call -> println("primeiro viu ${call.request.uri}") }
}

val Segundo = createApplicationPlugin("Segundo") {
    onCall { call -> println("segundo viu ${call.request.uri}") }
}

fun Application.modulo() {
    install(Primeiro)
    install(Segundo)
    routing {
        get("/oi") { call.respondText("ola") }
    }
}

fun main() = testApplication {
    application { modulo() }
    client.get("/oi")
    println("pronto")
}
```

```output
primeiro viu /oi
segundo viu /oi
pronto
```

```notes
12 = "Um plugin que reage a toda chamada."
20 = "Instalado primeiro, então roda primeiro."
21 = "Instalado depois, então roda depois."
```

## restrito.kt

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

val AuditoriaAdmin = createRouteScopedPlugin("AuditoriaAdmin") {
    onCall { println("auditoria: chamada admin") }
}

fun Application.modulo() {
    routing {
        get("/aberta") { call.respondText("aberta a todos") }
        route("/admin") {
            install(AuditoriaAdmin)
            get("/painel") { call.respondText("painel") }
        }
    }
}

fun main() = testApplication {
    application { modulo() }
    client.get("/aberta")
    println("aberta chamada")
    client.get("/admin/painel")
    println("painel chamado")
}
```

```output
aberta chamada
auditoria: chamada admin
painel chamado
```

```notes
11 = "Um plugin que vive numa só rota."
19 = "Instalado no grupo, não na aplicação."
```

## incidente-folha.log

{{quiz:c4-incident-1}}

# Extra: embeddedServer e o motor

- `embeddedServer(Netty, port = 8080) { modulo() }` monta um servidor de verdade.
- O motor, como o Netty, é o que escuta na porta.
- Nada escuta até você chamar `start`, e os exemplos nunca chamam.

## ideia.md

```md
# Extra: embeddedServer e o motor
- Em produção, `embeddedServer(Netty, port = 8080) { modulo() }` monta um servidor que vai escutar numa porta.
- O motor, aqui o Netty, é a parte que aceita conexões e as transforma em chamadas. O seu módulo não sabe qual motor o roda.
- O `embeddedServer` só monta o servidor. A porta abre quando você chama `start`, e `start(wait = true)` mantém o `main` vivo.
- Um teste não precisa que um motor escute. O `testApplication` manda a chamada direto para o módulo, por isso é rápido e não usa porta.
- Como o módulo é a mesma função, uma rota que passa no teste roda igual em produção.
- Os exemplos deste curso nunca chamam `start`, então nenhuma porta é aberta.
- Veja a documentação do Ktor, "Server configuration in code".
```

```notes
3 = "O motor é a parte que escuta."
4 = "A porta só abre no `start`."
5 = "Um teste pula o motor e chama o módulo."
6 = "O módulo é o mesmo nos dois mundos."
```

## motor.kt

```kotlin
import io.ktor.server.application.Application
import io.ktor.server.engine.embeddedServer
import io.ktor.server.netty.Netty
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.routing

fun Application.modulo() {
    routing {
        get("/ping") { call.respondText("pong") }
    }
}

fun main() {
    val servidor = embeddedServer(Netty, port = 8080) { modulo() }
    println("motor: ${servidor.engine::class.simpleName}")
    println("iniciado: nao")
}
```

```output
motor: NettyApplicationEngine
iniciado: nao
```

```notes
15 = "O servidor é montado, mas a porta não está aberta."
16 = "O motor é o do Netty."
17 = "O `start` nunca foi chamado."
```

## incidente-escala.log

{{quiz:c5-incident-1}}
