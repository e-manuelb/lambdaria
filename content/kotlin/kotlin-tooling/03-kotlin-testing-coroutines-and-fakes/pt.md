+++
title = "Testando corrotinas, dublês e rotas"
npc = "Mestre Rufino Ponteiro"
hello = [
  "Bem-vindo, viajante. Neste salão ninguém espera o relógio: nós mesmos o movemos, e o teste acaba antes de a chaleira ferver.",
  "Vou lhe mostrar como testar uma corrotina sem dormir, como trocar uma dependência por um dublê pequeno e como chamar uma rota sem abrir porta.",
]
after = "Muito bem. Seus testes agora rodam rápido, rodam igual toda vez e não precisam de relógio real para dizer a verdade."

[techniques.runtest-instead-of-real-sleeps]
name = "Use `runTest` em vez de esperas reais"
desc = "`runTest` roda o teste num relógio virtual, então um `delay(10_000)` não custa nada. Um teste que espera de verdade é lento, e falha quando a máquina está ocupada."

[techniques.fakes-behind-an-interface]
name = "Ponha dublês atrás de uma interface"
desc = "Uma classe que recebe uma interface no construtor pode ser testada com um dublê pequeno que funciona. O teste confere o que sai, não quais chamadas foram feitas."

[techniques.inject-the-clock]
name = "Injete o relógio"
desc = "Passe a hora como um `Clock` em vez de ler a do sistema ou uma global. O teste move um dublê à mão, e nenhum teste deixa a hora mudada para o seguinte."

+++

# Testando com tempo virtual

- `runTest` dá ao corpo do teste um relógio de mentira.
- Um `delay(10_000)` dentro dele não gasta tempo real.
- Um teste que dorme de verdade é lento e frágil.

## ideia.md

```md
# runTest e tempo virtual
- `runTest { ... }` roda um corpo de teste que pode suspender, e lhe dá um relógio de mentira: o tempo virtual.
- Dentro dele, `delay(10_000)` não espera. Quando todas as corrotinas só aguardam o tempo, o relógio do teste salta para o próximo instante e o corpo segue na hora.
- `currentTime`, em milissegundos, lê esse relógio. Ele começa em 0 e só anda com `delay` e com as chamadas `advance...` do próximo capítulo.
- `withTimeout` também é virtual: um limite de 2 segundos se testa sem esperar 2 segundos.
- Use `runTest` no lugar de `runBlocking` com esperas reais. Um `Thread.sleep` num teste só o deixa lento, e um teste que espera o relógio de verdade falha quando a máquina está ocupada.
- `runTest` vem da biblioteca `kotlinx-coroutines-test`, uma dependência de teste.
- Veja a documentação da API do kotlinx-coroutines-test.
```

```notes
3 = "Uma espera virtual não custa tempo real."
5 = "Os prazos andam no mesmo relógio virtual."
```

## tempo_virtual.kt

```kotlin
import kotlinx.coroutines.delay
import kotlinx.coroutines.test.currentTime
import kotlinx.coroutines.test.runTest

suspend fun esperarRevisao(): String {
    delay(10_000)
    return "revisao pronta"
}

fun main() = runTest {
    val resposta = esperarRevisao()
    println("$resposta, relogio virtual em $currentTime ms")
}
```

```output
revisao pronta, relogio virtual em 10000 ms
```

```notes
6 = "O relógio do teste pula esses dez segundos de uma vez."
10 = "`runTest` roda o corpo com o relógio virtual."
12 = "`currentTime` mostra os dez segundos que passaram sem espera real."
```

## EsperaTest.kt

```kotlin
import kotlinx.coroutines.delay
import kotlinx.coroutines.test.currentTime
import kotlinx.coroutines.test.runTest
import kotlin.test.Test
import kotlin.test.assertEquals

suspend fun trancaExpiraApos(minutos: Int): String {
    delay(minutos * 60_000L)
    return "expirada"
}

class EsperaTest {
    @Test
    fun umaHoraDeEsperaNaoGastaTempoReal() = runTest {
        assertEquals("expirada", trancaExpiraApos(60))
        assertEquals(3_600_000L, currentTime)
    }

    @Test
    fun oRelogioComecaEmZero() = runTest {
        assertEquals(0L, currentTime)
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ EsperaTest ✔
│     ├─ oRelogioComecaEmZero() ✔
│     └─ umaHoraDeEsperaNaoGastaTempoReal() ✔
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
14 = "`@Test` com `runTest` como corpo: o teste pode suspender."
16 = "Uma hora de tempo virtual, sem esperar."
```

## prazo_virtual.kt

```kotlin
import kotlinx.coroutines.TimeoutCancellationException
import kotlinx.coroutines.delay
import kotlinx.coroutines.test.currentTime
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.withTimeout

suspend fun parceiroLento(): String {
    delay(30_000)
    return "resposta"
}

fun main() = runTest {
    try {
        withTimeout(2_000) { parceiroLento() }
    } catch (e: TimeoutCancellationException) {
        println("desistiu, relogio virtual em $currentTime ms")
    }
}
```

```output
desistiu, relogio virtual em 2000 ms
```

```notes
14 = "O prazo é virtual: dispara sem espera real."
16 = "O relógio parou no prazo, não nos trinta segundos."
```

## armadilha-dorme.kt

{{quiz:c1-trap-1}}

# Controlando o agendador do teste

- `runTest` enfileira cada `launch` até o teste deixá-lo rodar.
- `advanceUntilIdle`, `advanceTimeBy` e `runCurrent` movem a fila.
- Uma classe recebe o dispatcher pelo construtor, e o teste pode controlá-lo.

## ideia.md

```md
# StandardTestDispatcher e dispatchers injetados
- `runTest` roda o corpo num `StandardTestDispatcher`. Um `launch` dentro dele não começa na hora: espera numa fila até o corpo suspender ou pedir.
- `advanceUntilIdle()` roda tudo o que está na fila, saltando o relógio virtual o quanto for preciso. `runCurrent()` roda só o que vence no instante atual.
- `advanceTimeBy(ms)` anda o relógio. As tarefas que vencem exatamente no novo instante ficam na fila, e `runCurrent()` as roda.
- A fila e o relógio pertencem a um `TestCoroutineScheduler`, que o corpo lê como `testScheduler`.
- Código que cita `Dispatchers.IO` ou `Dispatchers.Default` sai do teste: o `delay` dele é real, e `currentTime` não anda.
- Por isso uma classe recebe o dispatcher pelo construtor. A produção passa `Dispatchers.IO`, e o teste passa `StandardTestDispatcher(testScheduler)`, no mesmo agendador do corpo.
- Veja a documentação da API do kotlinx-coroutines-test.
```

```notes
3 = "Esta roda a fila inteira."
6 = "Um dispatcher fixo no código é invisível ao relógio do teste."
```

## fila_padrao.kt

```kotlin
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.runTest

fun main() = runTest {
    val eventos = mutableListOf<String>()
    launch { eventos += "tarefa rodou" }
    eventos += "corpo do teste segue"
    println("antes: $eventos")
    advanceUntilIdle()
    println("depois: $eventos")
}
```

```output
antes: [corpo do teste segue]
depois: [corpo do teste segue, tarefa rodou]
```

```notes
7 = "O `launch` entra na fila: ainda não roda."
10 = "Agora a fila roda."
```

## avanca.kt

```kotlin
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.currentTime
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest

fun main() = runTest {
    val eventos = mutableListOf<String>()
    launch {
        delay(1_000)
        eventos += "primeiro toque"
        delay(1_000)
        eventos += "segundo toque"
    }
    advanceTimeBy(1_000)
    println("t=$currentTime: $eventos")
    runCurrent()
    println("t=$currentTime: $eventos")
    advanceUntilIdle()
    println("t=$currentTime: $eventos")
}
```

```output
t=1000: []
t=1000: [primeiro toque]
t=2000: [primeiro toque, segundo toque]
```

```notes
17 = "O relógio chega a 1000, mas a tarefa que vence nesse instante fica na fila."
19 = "`runCurrent()` roda o que vence agora."
21 = "O resto roda, e o relógio salta até o fim."
```

## fixo.kt

```kotlin
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.test.currentTime
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.withContext

class Carteiro {
    suspend fun enviar(texto: String): String = withContext(Dispatchers.IO) {
        delay(50)
        "enviou $texto"
    }
}

fun main() = runTest {
    val resultado = Carteiro().enviar("ola")
    println("$resultado, relogio virtual em $currentTime ms")
}
```

```output
enviou ola, relogio virtual em 0 ms
```

```notes
8 = "A classe nomeia o dispatcher, e o teste não alcança."
9 = "Este `delay` esperou 50 ms de verdade."
16 = "O relógio virtual não andou."
```

## injetado.kt

```kotlin
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.delay
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.currentTime
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.withContext

class Carteiro(private val io: CoroutineDispatcher) {
    suspend fun enviar(texto: String): String = withContext(io) {
        delay(5_000)
        "enviou $texto"
    }
}

fun main() = runTest {
    val carteiro = Carteiro(StandardTestDispatcher(testScheduler))
    val resultado = carteiro.enviar("ola")
    println("$resultado, relogio virtual em $currentTime ms")
}
```

```output
enviou ola, relogio virtual em 5000 ms
```

```notes
8 = "O dispatcher entra pelo construtor."
16 = "O dispatcher de teste divide o agendador do corpo."
18 = "Cinco segundos passaram no relógio virtual, sem espera real."
```

# Dublês e um relógio que você move

- Um dublê é uma cópia pequena e funcional de uma dependência, feita para testes.
- A classe testada o recebe por uma interface.
- Um relógio passado à mão vale mais que um relógio guardado numa global.

## ideia.md

```md
# Dublês atrás de interfaces, e o relógio injetado
- Um dublê é uma implementação pequena e funcional feita para testes, como um repositório que guarda os cartões numa lista, ou um relógio que só anda quando o teste o move. Ele fica atrás da mesma `interface` da implementação real.
- A classe testada recebe a interface no construtor: o teste escolhe o dublê, e a produção escolhe o real.
- Uma biblioteca de mocks gera substitutos e confere quais chamadas foram feitas, então seus testes quebram quando o código muda mas o comportamento não. Um dublê se confere pelo que sai dele.
- Código que lê `System.currentTimeMillis()` ou `Instant.now()` tem uma entrada escondida. Passe um `Clock` de fora e mova um dublê à mão: `segundos += 86_400` é um dia.
- Um relógio guardado num `object` é compartilhado por todos os testes, então o resultado depende da ordem em que rodam.
- Compare com o Rust do Lambdaria: `Clock` em `crates/server/src/clock.rs` tem um caso do sistema e um caso manual que só anda com `advance`, e `KeySource` em `crates/server/src/receipt.rs` é um trait de um método só, com chave fixa nos testes.
```

```notes
6 = "Um relógio compartilhado faz o resultado depender da ordem."
```

## AgendaTest.kt

```kotlin
import kotlin.test.Test
import kotlin.test.assertEquals

interface Clock {
    fun now(): Long
}

class RelogioFalso(var segundos: Long) : Clock {
    override fun now() = segundos
}

data class Cartao(val id: String, val venceEm: Long)

interface Repositorio {
    fun todos(): List<Cartao>
}

class RepositorioEmMemoria(private val cartoes: List<Cartao>) : Repositorio {
    override fun todos() = cartoes
}

class Agenda(private val repositorio: Repositorio, private val relogio: Clock) {
    fun vencidos(): List<String> = repositorio.todos().filter { it.venceEm <= relogio.now() }.map { it.id }
}

class AgendaTest {
    private val relogio = RelogioFalso(1_000)
    private val agenda = Agenda(RepositorioEmMemoria(listOf(Cartao("corda", 1_500), Cartao("lampiao", 900))), relogio)

    @Test
    fun soOCartaoAtrasadoVence() {
        assertEquals(listOf("lampiao"), agenda.vencidos())
    }

    @Test
    fun moverORelogioFazOOutroCartaoVencer() {
        relogio.segundos += 600
        assertEquals(listOf("corda", "lampiao"), agenda.vencidos())
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ AgendaTest ✔
│     ├─ moverORelogioFazOOutroCartaoVencer() ✔
│     └─ soOCartaoAtrasadoVence() ✔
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
22 = "`Agenda` recebe as duas dependências no construtor."
37 = "O teste move o tempo à mão, sem esperar."
```

## relogio_estatico.kt

```kotlin
object RelogioGlobal {
    var segundos = 10_000L
}

fun expirou(emitidoEm: Long) = RelogioGlobal.segundos - emitidoEm > 3_600

fun expiraAposDuasHoras(): Boolean {
    RelogioGlobal.segundos += 7_200
    return expirou(10_000)
}

fun reciboRecenteEValido(): Boolean = !expirou(9_500)

fun main() {
    val primeiro = "expiraAposDuasHoras" to ::expiraAposDuasHoras
    val segundo = "reciboRecenteEValido" to ::reciboRecenteEValido
    for (ordem in listOf(listOf(primeiro, segundo), listOf(segundo, primeiro))) {
        RelogioGlobal.segundos = 10_000
        println(ordem.joinToString { (nome, teste) -> "$nome=${if (teste()) "passou" else "FALHOU"}" })
    }
}
```

```output
expiraAposDuasHoras=passou, reciboRecenteEValido=FALHOU
reciboRecenteEValido=passou, expiraAposDuasHoras=passou
```

```notes
1 = "Um relógio para o programa inteiro, compartilhado por todos os testes."
8 = "Este teste deixa o relógio duas horas adiante."
```

## incidente-relogio.log

{{quiz:c3-incident-1}}

# Testando rotas do Ktor dentro de um teste

- `testApplication` roda as rotas na memória dentro de um `@Test`.
- O módulo recebe as dependências como parâmetros.
- O teste passa dublês e confere status e corpo.

## ideia.md

```md
# testApplication dentro de um teste
- `@Test fun nome() = testApplication { ... }` faz do corpo inteiro do teste uma execução do Ktor na memória, sem porta e sem rede.
- `application { module(...) }` instala as rotas, e `client.get("/caminho")` as chama como um cliente de verdade.
- Faça o módulo receber as dependências como parâmetros: `fun Application.module(relogio: Clock)`. O `main` de produção passa as reais, e o teste passa os dublês do capítulo anterior.
- Confira o que um cliente vê: o status e o corpo, não os detalhes internos do tratador.
- Cada `testApplication` monta a própria aplicação, então um teste não deixa nada para o seguinte.
- As chamadas vêm da biblioteca de teste do Ktor, `ktor-server-test-host`, uma dependência de teste.
- Veja a documentação do Ktor, "Testing in Ktor Server".
```

```notes
3 = "O teste escolhe os dublês aqui."
5 = "Status e corpo são o que um cliente vê."
```

## RelogioRotaTest.kt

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

class RelogioFalso(var segundos: Long) : Clock {
    override fun now() = segundos
}

fun Application.modulo(relogio: Clock) {
    routing {
        get("/oferta") {
            val aberta = relogio.now() < 5_000
            call.respondText(if (aberta) "aberta" else "encerrada")
        }
    }
}

class RelogioRotaTest {
    @Test
    fun aOfertaEstaAbertaAntesDoPrazo() = testApplication {
        application { modulo(RelogioFalso(4_999)) }
        assertEquals("aberta", client.get("/oferta").bodyAsText())
    }

    @Test
    fun aOfertaEncerraNoPrazo() = testApplication {
        application { modulo(RelogioFalso(5_000)) }
        assertEquals("encerrada", client.get("/oferta").bodyAsText())
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ RelogioRotaTest ✔
│     ├─ aOfertaEstaAbertaAntesDoPrazo() ✔
│     └─ aOfertaEncerraNoPrazo() ✔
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
19 = "O módulo recebe o relógio como parâmetro."
30 = "O corpo do teste é um `testApplication`: nenhuma porta é aberta."
31 = "O teste instala o módulo com um relógio fixo logo antes do prazo."
32 = "O cliente chama a rota na memória."
```

## LojaRotaTest.kt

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

interface Estoque {
    fun buscar(id: String): String?
}

class EstoqueFalso(private val itens: Map<String, String>) : Estoque {
    override fun buscar(id: String) = itens[id]
}

fun Application.modulo(estoque: Estoque) {
    routing {
        get("/itens/{id}") {
            val nome = estoque.buscar(call.parameters["id"].orEmpty())
            if (nome == null) call.respond(HttpStatusCode.NotFound) else call.respondText(nome)
        }
    }
}

class LojaRotaTest {
    private val estoque = EstoqueFalso(mapOf("7" to "chave de latao"))

    @Test
    fun umItemConhecidoVolta() = testApplication {
        application { modulo(estoque) }
        val resposta = client.get("/itens/7")
        assertEquals(HttpStatusCode.OK, resposta.status)
        assertEquals("chave de latao", resposta.bodyAsText())
    }

    @Test
    fun umItemDesconhecidoNaoEncontrado() = testApplication {
        application { modulo(estoque) }
        assertEquals(HttpStatusCode.NotFound, client.get("/itens/8").status)
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ LojaRotaTest ✔
│     ├─ umItemConhecidoVolta() ✔
│     └─ umItemDesconhecidoNaoEncontrado() ✔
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
17 = "O repositório falso é um mapa atrás da mesma interface do real."
21 = "A rota lê da interface, não de um banco de dados."
37 = "O teste confere o status, como um cliente faria."
44 = "Um item que não está no dublê dá 404."
```

## incidente-pedido.log

{{quiz:c4-incident-1}}

# Extra: testes instáveis e fluxos

- Um teste instável dá resultados diferentes para o mesmo código.
- Relógios reais, estado compartilhado e ordem de threads são as causas de sempre.
- Um fluxo se testa coletando-o sob tempo virtual.

## ideia.md

```md
# Extra: as causas de testes instáveis, e testando fluxos
- Um teste instável passa e falha com o mesmo código. Por trás dele quase sempre há uma entrada que o teste não controla.
- As causas de sempre: o relógio real ou um `Thread.sleep`, estado compartilhado entre testes (um relógio global, um objeto, linhas deixadas num banco), a ordem em que as threads rodam, um `Random` sem semente, uma rede de verdade, e testes que só passam numa ordem.
- As curas seguem das causas: tempo virtual, dependências passadas de fora, um dublê novo para cada teste e um `Random(42)` com semente.
- Sob o `runTest` a ordem das corrotinas é fixa: primeiro pelo tempo virtual, depois pela ordem na fila.
- Para testar um `Flow` que termina, colete-o com `toList()` dentro do `runTest`. Para um que não termina, colete-o em `backgroundScope.launch { ... }`, que o `runTest` cancela no fim.
- O Turbine é uma biblioteca para isso: um bloco `test { }` com `awaitItem()` e `awaitComplete()` espera cada item na sua vez. Ele não roda aqui. As mesmas conferências cabem em `toList()` e `runCurrent()`.
- Veja a documentação da API do kotlinx-coroutines-test.
```

```notes
5 = "A ordem vem dos tempos virtuais e da fila."
6 = "Um fluxo que nunca termina pede um coletor em segundo plano."
```

## ordem_fixa.kt

```kotlin
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.runTest

fun main() = runTest {
    val ordem = mutableListOf<String>()
    launch { delay(20); ordem += "lenta" }
    launch { delay(10); ordem += "rapida" }
    launch { ordem += "imediata" }
    advanceUntilIdle()
    println(ordem)
}
```

```output
[imediata, rapida, lenta]
```

```notes
8 = "Começa primeiro, mas vence por último."
12 = "A ordem vem dos tempos virtuais, em toda execução."
```

## fluxo_lista.kt

```kotlin
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.toList
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.currentTime
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest

fun leituras() = flow {
    emit(21)
    delay(500)
    emit(23)
    delay(500)
    emit(22)
}

fun main() = runTest {
    val todas = leituras().toList()
    println("$todas em $currentTime ms")
    val vistas = mutableListOf<Int>()
    backgroundScope.launch { leituras().collect { vistas += it } }
    runCurrent()
    println("comecou: $vistas")
    advanceTimeBy(501)
    println("depois: $vistas")
}
```

```output
[21, 23, 22] em 1000 ms
comecou: [21]
depois: [21, 23]
```

```notes
19 = "`toList()` coleta o fluxo inteiro, e o tempo virtual passa sem espera."
22 = "Um coletor no escopo de fundo é cancelado quando o teste termina."
25 = "A segunda leitura vence em 500, então já entrou."
```

## incidente-painel.log

{{quiz:c5-incident-1}}
