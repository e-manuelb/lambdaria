+++
title = "JSON com kotlinx.serialization"
npc = "Mestra Pia Tern"
hello = [
  "Bem-vindo à sala de triagem. Toda mensagem que passa por aquela porta é uma carta num envelope, e uma carta que ninguém consegue ler é uma carta perdida.",
  "Deixe-me mostrar como transformar objetos em JSON e de volta, como deixar o formato crescer sem quebrar os leitores antigos e como distinguir um erro barulhento de um silencioso.",
]
after = "Bom. Dê um valor padrão aos campos novos, nomeie cada tipo de mensagem e ignore chaves desconhecidas só quando for de propósito."

[techniques.give-new-fields-a-default]
name = "Dê um valor padrão aos campos novos"
desc = "Um campo acrescentado a uma mensagem que os remetentes antigos não conhecem aparece como ausente no JSON deles. Com um padrão, a mensagem antiga ainda é lida. Sem ele, a leitura falha e todo cliente antigo quebra."

[techniques.one-discriminator-for-many-messages]
name = "Um discriminador para muitas mensagens"
desc = "Quando um canal leva vários tipos de mensagem, ponha-os sob um tipo sealed e dê a cada um um `@SerialName` estável. O JSON passa a nomear o tipo num só campo, e o leitor escolhe a classe certa."

[techniques.ignore-unknown-keys-on-purpose]
name = "Ignore chaves desconhecidas de propósito"
desc = "`ignoreUnknownKeys` deixa o leitor aceitar campos de um remetente mais novo. Ligue onde isso é o plano, como no cabeçalho de versão, e saiba que um erro de digitação numa chave também é ignorado, sem erro nenhum."
+++

# @Serializable e Json

- `@Serializable` torna uma classe legível a partir de JSON e gravável em JSON.
- `Json.encodeToString` escreve o texto, e `decodeFromString` lê de volta.
- Uma classe sem a anotação falha na hora de escrever.

## ideia.md

```md
# @Serializable e Json
- `@Serializable` numa classe pede ao plugin do compilador que escreva o serializador dela. O plugin roda enquanto o código compila, então não precisa de reflexão na execução.
- `Json.encodeToString(valor)` transforma o objeto em texto JSON. As chaves são os nomes das propriedades, na ordem do construtor.
- `Json.decodeFromString<T>(texto)` lê o texto num `T`. O argumento de tipo diz o que construir.
- Um texto com tipo errado, como uma string onde vai um número, lança uma `SerializationException`.
- Toda propriedade da classe também precisa ser serializável: números, strings, listas e outras classes `@Serializable`.
- Uma classe sem a anotação compila, mas escrevê-la lança uma `SerializationException`: nenhum serializador foi encontrado.
- Veja a documentação do Kotlin, "Serialization".
```

```notes
2 = "O plugin escreve o serializador na hora de compilar."
3 = "Nomes de propriedade viram chaves, na ordem do construtor."
4 = "O argumento de tipo diz ao leitor o que construir."
```

## encomenda.kt

```kotlin
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

@Serializable
data class Encomenda(val id: Int, val rotulo: String, val quilos: Double)

fun main() {
    val encomenda = Encomenda(7, "cha", 1.5)
    val texto = Json.encodeToString(encomenda)
    println(texto)
    val volta = Json.decodeFromString<Encomenda>(texto)
    println(volta)
    println(volta == encomenda)
}
```

```output
{"id":7,"rotulo":"cha","quilos":1.5}
Encomenda(id=7, rotulo=cha, quilos=1.5)
true
```

```notes
4 = "A anotação é o que torna `Encomenda` serializável."
9 = "Texto de saída: os nomes das propriedades são as chaves."
11 = "Texto de entrada: o argumento de tipo diz o que construir."
```

## sem_anotacao.kt

```kotlin
import kotlinx.serialization.SerializationException
import kotlinx.serialization.json.Json

data class Caixote(val id: Int)

fun main() {
    try {
        println(Json.encodeToString(Caixote(3)))
    } catch (e: SerializationException) {
        println(e.message?.lines()?.first())
    }
}
```

```output
Serializer for class 'Caixote' is not found.
```

```notes
4 = "Sem `@Serializable` aqui."
8 = "O código compila, e a chamada lança."
10 = "A primeira linha da mensagem nomeia a classe."
```

## incidente-remessa.log

{{quiz:c1-incident-1}}

# Ajustes do Json e valores padrão

- `Json { ... }` monta um leitor e escritor com regras próprias.
- Uma propriedade com valor padrão pode faltar no texto.
- Por padrão, uma chave desconhecida é um erro.

## ideia.md

```md
# Ajustes do Json e valores padrão
- `Json { ... }` monta um `Json` configurado. O objeto `Json` simples tem os padrões rígidos.
- Por padrão, uma chave no texto que a classe não conhece lança erro. `ignoreUnknownKeys = true` a pula.
- Uma propriedade com valor padrão, como `nota: String? = null`, pode faltar no texto. O padrão a preenche.
- Por padrão, uma propriedade igual ao seu padrão fica de fora ao escrever. `encodeDefaults = true` a escreve mesmo assim.
- `explicitNulls = false` deixa o `null` de fora ao escrever e lê uma chave anulável ausente como `null`.
- Um campo novo com padrão é o jeito seguro de fazer a mensagem crescer: o texto antigo ainda é lido.
- `ignoreUnknownKeys` também esconde um erro de digitação numa chave. O campo que você quis mandar é pulado, sem erro.
- Veja a documentação do Kotlin, "Serialization".
```

```notes
3 = "Rígido por padrão: uma chave desconhecida lança."
4 = "Um padrão torna a chave opcional."
5 = "Ao escrever, valores iguais ao padrão ficam de fora."
8 = "A tolerância que ajuda também esconde enganos."
```

## ajustes.kt

```kotlin
import kotlinx.serialization.SerializationException
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

@Serializable
data class Pedido(val id: Int, val item: String, val nota: String? = null, val expresso: Boolean = false)

val tolerante = Json { ignoreUnknownKeys = true }
val completo = Json { encodeDefaults = true; explicitNulls = false }

fun main() {
    val texto = """{"id":1,"item":"lampada","presente":true}"""
    try {
        Json.decodeFromString<Pedido>(texto)
    } catch (e: SerializationException) {
        println("rigido: recusado")
    }
    println("tolerante: " + tolerante.decodeFromString<Pedido>(texto))
    println(Json.decodeFromString<Pedido>("""{"id":2,"item":"chaleira"}"""))
    val pedido = Pedido(3, "vaso")
    println(Json.encodeToString(pedido))
    println(Json { encodeDefaults = true }.encodeToString(pedido))
    println(completo.encodeToString(pedido))
}
```

```output
rigido: recusado
tolerante: Pedido(id=1, item=lampada, nota=null, expresso=false)
Pedido(id=2, item=chaleira, nota=null, expresso=false)
{"id":3,"item":"vaso"}
{"id":3,"item":"vaso","nota":null,"expresso":false}
{"id":3,"item":"vaso","expresso":false}
```

```notes
8 = "Chaves desconhecidas são puladas, não recusadas."
9 = "Escreve os padrões, mas deixa o `null` de fora."
14 = "O `Json` simples recusa `presente`."
19 = "`nota` e `expresso` vêm dos seus padrões."
21 = "Igual ao padrão, então fica de fora."
22 = "Agora os padrões são escritos, com `null`."
23 = "Padrões escritos, o `null` de fora."
```

## incidente-ignorado.log

{{quiz:c2-incident-1}}

# Polimorfismo com sealed

- Um tipo sealed pode levar vários tipos de mensagem num só canal.
- Cada tipo tem um `@SerialName`, e um campo do JSON o nomeia.
- Um nome desconhecido é um erro, não um palpite.

## ideia.md

```md
# Polimorfismo com sealed
- Uma `@Serializable sealed interface` com casos `@Serializable` deixa um canal JSON levar muitos tipos de mensagem.
- O JSON ganha uma chave extra que nomeia o caso. Por padrão é `type`, e `classDiscriminator = "tipo"` a renomeia.
- `@SerialName("mover")` fixa o nome de um caso. Sem ele, o nome é o da classe inteira, e renomear a classe quebra os remetentes antigos.
- Ler como o tipo sealed constrói o caso certo a partir do nome. Um nome desconhecido lança uma `SerializationException`.
- O nome só é escrito quando o tipo estático é o sealed. Escrever um `Mover` como `Mover` simples o deixa de fora.
- Um `when` sobre o tipo sealed ainda precisa listar todos os casos.
- Veja a documentação do Kotlin, "Serialization".
```

```notes
3 = "Uma chave diz qual caso está no texto."
4 = "O nome pertence ao fio, não à classe."
6 = "O nome só é escrito para o tipo estático sealed."
```

## comandos.kt

```kotlin
import kotlinx.serialization.SerialName
import kotlinx.serialization.SerializationException
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

@Serializable
sealed interface Comando

@Serializable @SerialName("mover")
data class Mover(val dx: Int, val dy: Int) : Comando

@Serializable @SerialName("dizer")
data class Dizer(val texto: String) : Comando

@Serializable @SerialName("acenar")
data object Acenar : Comando

val fio = Json { classDiscriminator = "tipo" }

fun descrever(c: Comando): String = when (c) {
    is Mover -> "mover ${c.dx},${c.dy}"
    is Dizer -> "dizer ${c.texto}"
    Acenar -> "acenar"
}

fun main() {
    val todos: List<Comando> = listOf(Mover(1, 0), Dizer("oi"), Acenar)
    val texto = fio.encodeToString(todos)
    println(texto)
    for (c in fio.decodeFromString<List<Comando>>(texto)) println(descrever(c))
    println(fio.encodeToString(Mover(2, 2)))
    try {
        fio.decodeFromString<Comando>("""{"tipo":"dancar"}""")
    } catch (e: SerializationException) {
        println("tipo desconhecido")
    }
}
```

```output
[{"tipo":"mover","dx":1,"dy":0},{"tipo":"dizer","texto":"oi"},{"tipo":"acenar"}]
mover 1,0
dizer oi
acenar
{"dx":2,"dy":2}
tipo desconhecido
```

```notes
7 = "O tipo sealed é todo o vocabulário do canal."
9 = "O nome no fio, fixado à parte da classe."
18 = "A chave que nomeia o caso agora é `tipo`."
23 = "Sem `else`: todos os casos estão listados."
31 = "Tipo estático `Mover`: nenhum `tipo` é escrito."
33 = "Um nome que nenhum caso tem é um erro."
```

## incidente-renome.log

{{quiz:c3-incident-1}}

# Mensagens versionadas

- Envolva cada mensagem num envelope com um número de versão.
- Leia a versão primeiro, depois a mensagem.
- Um remetente mais novo e um leitor mais antigo precisam continuar funcionando.

## ideia.md

```md
# Mensagens versionadas
- Um envelope é `{"v": 2, "msg": {...}}`: uma versão ao lado da carga. O leitor pode olhar o `v` antes de confiar no resto.
- Uma classe pequena só com `v` lê o cabeçalho. Com `ignoreUnknownKeys` ela pula o `msg`, e uma versão que ela não conhece ainda informa o número.
- Depois leia o envelope inteiro como o tipo daquela versão. Uma versão mais nova é recusada com uma resposta clara, não com um erro de leitura.
- Acrescentar um campo com valor padrão é compatível: os remetentes antigos o omitem, e o padrão o preenche.
- Acrescentar um campo sem padrão não é: toda mensagem antiga passa a falhar com um campo ausente.
- Remover ou renomear um campo também quebra leitores. Acrescente o novo, mantenha o antigo por um tempo e suba a versão quando não der.
- Compare o envelope versionado em `crates/shared/src/protocol.rs`, onde `decode` lê a versão primeiro e depois a mensagem (ADR 002).
- Veja a documentação do Kotlin, "Serialization".
```

```notes
3 = "A classe de cabeçalho vê só a versão."
5 = "Um padrão mantém as mensagens antigas legíveis."
6 = "Um campo novo obrigatório quebra todo remetente antigo."
```

## envelope.kt

```kotlin
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

@Serializable
data class Envelope<T>(val v: Int, val msg: T)

@Serializable
data class Cabecalho(val v: Int)

@Serializable
data class Entrar(val nome: String, val idioma: String = "pt")

@Serializable
data class EntrarAntigo(val nome: String)

val json = Json { ignoreUnknownKeys = true }

fun lerEntrar(texto: String): String {
    val cabecalho = json.decodeFromString<Cabecalho>(texto)
    if (cabecalho.v > 2) return "a versao ${cabecalho.v} e nova demais"
    val entrar = json.decodeFromString<Envelope<Entrar>>(texto).msg
    return "${entrar.nome} fala ${entrar.idioma}"
}

fun main() {
    println(lerEntrar("""{"v":1,"msg":{"nome":"Ana"}}"""))
    println(lerEntrar("""{"v":2,"msg":{"nome":"Bo","idioma":"en"}}"""))
    println(lerEntrar("""{"v":3,"msg":{"nome":"Cy","humor":"calmo"}}"""))
    val enviado = json.encodeToString(Envelope(2, Entrar("Di", "fr")))
    println(enviado)
    println(json.decodeFromString<Envelope<EntrarAntigo>>(enviado).msg)
}
```

```output
Ana fala pt
Bo fala en
a versao 3 e nova demais
{"v":2,"msg":{"nome":"Di","idioma":"fr"}}
EntrarAntigo(nome=Di)
```

```notes
8 = "A classe de cabeçalho só conhece a versão."
11 = "`idioma` tem um padrão, então o texto da versão 1 ainda é lido."
16 = "O leitor pula o que não conhece."
20 = "Uma versão mais nova recebe uma resposta clara."
31 = "O leitor antigo descarta `idioma` sem dizer nada."
```

## armadilha-campo.kt

{{quiz:c4-trap-1}}

# Extra: negociação de conteúdo no Ktor

- O plugin `ContentNegotiation` transforma JSON em objetos na rota.
- `call.receive<T>()` lê o corpo, e `call.respond(valor)` escreve um.
- Um teste pode chamar a rota dentro do processo, sem porta.

## ideia.md

```md
# Extra: negociação de conteúdo no Ktor
- `install(ContentNegotiation) { json() }` ensina o servidor a ler e escrever JSON com o kotlinx. O `Json` usado pode ser passado.
- `call.receive<NovaEncomenda>()` lê o corpo na classe. Um corpo que não encaixa vira uma resposta 400.
- `call.respond(valor)` escreve o objeto como JSON e define o tipo de conteúdo.
- `Content-Type: application/json` na requisição é o que escolhe o conversor JSON.
- `testApplication` roda o módulo dentro do processo, e o `client` dele chama rotas por caminho. O cliente precisa do próprio `ContentNegotiation` para enviar objetos.
- Use as mesmas classes `@Serializable` dos dois lados, para que um campo mudado num lugar mude em todos.
- Veja a documentação do Ktor, "Content negotiation and serialization".
```

```notes
2 = "O servidor converte com o JSON do kotlinx."
3 = "Um corpo ruim termina em 400, não em queda."
6 = "O cliente de teste tem o próprio plugin para enviar objetos."
```

## negociacao.kt

```kotlin
import io.ktor.client.call.body
import io.ktor.client.plugins.contentnegotiation.ContentNegotiation as ClientJson
import io.ktor.client.request.get
import io.ktor.client.request.post
import io.ktor.client.request.setBody
import io.ktor.http.ContentType
import io.ktor.http.HttpStatusCode
import io.ktor.http.contentType
import io.ktor.serialization.kotlinx.json.json
import io.ktor.server.application.install
import io.ktor.server.plugins.contentnegotiation.ContentNegotiation
import io.ktor.server.request.receive
import io.ktor.server.response.respond
import io.ktor.server.routing.get
import io.ktor.server.routing.post
import io.ktor.server.routing.routing
import io.ktor.server.testing.testApplication
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.Serializable

@Serializable
data class NovaEncomenda(val rotulo: String, val quilos: Double)

@Serializable
data class Guardada(val id: Int, val rotulo: String, val quilos: Double)

fun main() = runBlocking {
    testApplication {
        application {
            install(ContentNegotiation) { json() }
            routing {
                post("/encomendas") {
                    val corpo = call.receive<NovaEncomenda>()
                    call.respond(HttpStatusCode.Created, Guardada(1, corpo.rotulo, corpo.quilos))
                }
                get("/encomendas/1") {
                    call.respond(Guardada(1, "cha", 1.5))
                }
            }
        }
        val cliente = createClient { install(ClientJson) { json() } }
        val criada = cliente.post("/encomendas") {
            contentType(ContentType.Application.Json)
            setBody(NovaEncomenda("lampada", 2.0))
        }
        println(criada.status)
        println(criada.body<Guardada>())
        println(cliente.get("/encomendas/1").headers["Content-Type"])
        val ruim = cliente.post("/encomendas") {
            contentType(ContentType.Application.Json)
            setBody("""{"rotulo":"lampada"}""")
        }
        println(ruim.status)
    }
}
```

```output
201 Created
Guardada(id=1, rotulo=lampada, quilos=2.0)
application/json
400 Bad Request
```

```notes
30 = "Uma linha instala o conversor JSON."
33 = "O corpo vira uma `NovaEncomenda`."
34 = "A resposta é escrita como JSON, com um status."
41 = "O cliente de teste precisa do próprio conversor para enviar objetos."
46 = "A rota respondeu 201."
48 = "O tipo de conteúdo foi definido por `respond`."
53 = "Um corpo sem `quilos` é um 400, não um 500."
```
