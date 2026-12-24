+++
title = "Despachantes e estado compartilhado"
npc = "Mestre Orsa Vento"
hello = [
  "Bem-vindo ao cais ventoso. Toda caixa aqui precisa de um guindaste, e um bom mestre do porto sabe qual guindaste serve a qual caixa.",
  "Hoje você aprende onde as corrotinas rodam, o que acontece quando uma delas trava uma thread e como impedir que muitas mãos estraguem uma só contagem compartilhada.",
]
after = "Muito bem. Ponha a espera pesada no guindaste certo, dê um limite a cada recurso escasso e nunca deixe duas mãos escreverem na mesma contagem sem proteção."

[techniques.pick-the-dispatcher-for-the-work]
name = "Escolha o despachante para o trabalho"
desc = "Use `Dispatchers.Default` para trabalho que calcula e `Dispatchers.IO` para trabalho que espera arquivos, sockets ou banco de dados. `withContext` leva um bloco a outro despachante e traz o valor de volta."

[techniques.blocking-work-goes-to-io]
name = "Trabalho que bloqueia vai para o `Dispatchers.IO`"
desc = "Uma chamada que bloqueia, como `Thread.sleep` ou uma consulta JDBC comum, segura a sua thread e, com poucas threads, trava outras corrotinas. Envolva-a em `withContext(Dispatchers.IO)`, ou use uma API que suspende, como `delay`."

[techniques.bound-a-resource-with-limited-parallelism]
name = "Limite um recurso com `limitedParallelism`"
desc = "`despachante.limitedParallelism(n)` é uma visão que nunca roda mais de `n` corrotinas ao mesmo tempo. Use para um pool de conexões ou um serviço que aceita poucas chamadas, e deixe as demais corrotinas esperarem."

[techniques.guard-shared-state-with-mutex-or-atomic]
name = "Proteja o estado compartilhado com `Mutex` ou um atômico"
desc = "Um `contagem++` simples, vindo de muitas corrotinas num despachante com várias threads, perde atualizações. Use um tipo atômico para um contador, um `Mutex` quando vários valores mudam juntos, ou deixe uma corrotina por vez ser dona do estado."
+++

# Despachantes e withContext

- Um despachante é a parte do contexto de uma corrotina que escolhe as threads.
- `Default` é para trabalho que calcula, `IO` para trabalho que espera, e `Unconfined` é um caso especial.
- `withContext` roda um bloco em outro despachante e devolve o valor dele.

## ideia.md

```md
# Despachantes e withContext
- Uma corrotina roda num despachante, a parte do contexto dela que escolhe as threads.
- `Dispatchers.Default` é um pool dimensionado para trabalho que calcula. `Dispatchers.IO` serve para chamadas que esperam, como arquivos e sockets. Os dois pegam threads emprestadas do mesmo pool compartilhado.
- `Dispatchers.Unconfined` começa na thread de quem chamou. Depois de uma pausa, continua na thread que a retomou, então serve para casos especiais, não para código de aplicação.
- `withContext(despachante) { ... }` roda o bloco nesse despachante, espera e devolve o valor do bloco.
- Quando o bloco termina, quem chamou segue no próprio despachante.
- `runBlocking` roda na thread que o chamou. Aqui é a `main`.
- Veja a documentação do Kotlin, "Coroutine context and dispatchers".
```

```notes
3 = "`Default` e `IO` são dois nomes sobre um só pool de threads."
4 = "`Unconfined` segue a thread que o retoma."
5 = "`withContext` devolve o valor do seu bloco."
6 = "Quem chamou volta ao próprio despachante depois."
```

## onde_roda.kt

```kotlin
import kotlinx.coroutines.*

fun lugar(): String {
    val nome = Thread.currentThread().name
    return when {
        nome == "main" -> "principal"
        nome.startsWith("DefaultDispatcher-worker") -> "pool"
        else -> "outro"
    }
}

fun main() = runBlocking {
    println("inicio: ${lugar()}")
    println("default: ${withContext(Dispatchers.Default) { lugar() }}")
    println("io: ${withContext(Dispatchers.IO) { lugar() }}")
    println("volta: ${lugar()}")
}
```

```output
inicio: principal
default: pool
io: pool
volta: principal
```

```notes
13 = "`runBlocking` roda na `main`."
14 = "O bloco roda no pool compartilhado."
15 = "`IO` usa o mesmo pool, com espaço para crescer."
16 = "Depois do `withContext`, quem chamou volta à `main`."
```

## unconfinado.kt

```kotlin
import kotlinx.coroutines.*

fun lugar(): String {
    val nome = Thread.currentThread().name
    return when {
        nome == "main" -> "principal"
        nome.startsWith("DefaultDispatcher-worker") -> "pool"
        else -> "outro"
    }
}

fun main() = runBlocking {
    val tarefa = launch(Dispatchers.Unconfined) {
        println("antes da pausa: ${lugar()}")
        delay(10)
        println("depois da pausa: ${lugar()}")
    }
    tarefa.join()
}
```

```output
antes da pausa: principal
depois da pausa: outro
```

```notes
13 = "`Unconfined` começa na thread de quem chamou."
15 = "A pausa deixa a corrotina sair dessa thread."
16 = "Ela retoma numa thread do temporizador, não na `main`."
```

# Uma chamada que bloqueia dentro de uma corrotina

- Uma chamada bloqueante segura a sua thread.
- Com uma só thread, a próxima corrotina espera a chamada inteira.
- `withContext(Dispatchers.IO)` tira a chamada dali.

## ideia.md

```md
# Uma chamada que bloqueia dentro de uma corrotina
- Uma corrotina que chama `Thread.sleep`, lê com `java.io` simples ou espera o banco segura a sua thread.
- `delay` é diferente: ele suspende a corrotina e libera a thread.
- O `runBlocking` tem uma só thread, então uma segunda corrotina nem começa até a primeira largar.
- Quando uma chamada precisa bloquear, mude-a de lugar: `withContext(Dispatchers.IO) { ... }`. A thread de quem chamou fica livre.
- Os exemplos imprimem só a ordem das linhas.
- Compare com o Rust do Lambdaria: `tokio::task::spawn_blocking` faz o mesmo papel, e o `hold_the_clock` em `crates/server/tests/support/chat.rs` o usa para uma espera bloqueante.
- Veja a documentação do Kotlin, "Coroutine context and dispatchers".
```

```notes
3 = "`delay` pausa a corrotina sem segurar uma thread."
4 = "Com uma thread, uma chamada bloqueante para todo o resto."
5 = "A solução é levar a chamada bloqueante para o `IO`."
7 = "`spawn_blocking` é a contraparte em Rust."
```

## bloqueio.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking<Unit> {
    launch {
        println("lenta: inicio")
        Thread.sleep(100)
        println("lenta: fim")
    }
    launch { println("rapida: rodou") }
}
```

```output
lenta: inicio
lenta: fim
rapida: rodou
```

```notes
6 = "`Thread.sleep` segura a única thread."
9 = "Esta corrotina espera o sleep inteiro acima."
```

## movido.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking<Unit> {
    launch {
        println("lenta: inicio")
        withContext(Dispatchers.IO) { Thread.sleep(100) }
        println("lenta: fim")
    }
    launch { println("rapida: rodou") }
}
```

```output
lenta: inicio
rapida: rodou
lenta: fim
```

```notes
6 = "O sleep agora bloqueia uma thread do pool de IO."
9 = "A `main` está livre, então isto roda enquanto o sleep continua."
```

## incidente-travado.log

{{quiz:c2-incident-1}}

## armadilha-sleep.kt

{{quiz:c2-trap-1}}

# limitedParallelism para um recurso limitado

- `limitedParallelism(n)` cria uma visão que roda no máximo `n` corrotinas ao mesmo tempo.
- Ela não cria threads: pega emprestadas as do despachante de onde veio.
- As corrotinas acima do limite esperam a vez.

## ideia.md

```md
# limitedParallelism para um recurso limitado
- Alguns recursos aceitam poucos usuários por vez: um pool de quatro conexões de banco, ou um serviço que aceita duas chamadas ao mesmo tempo.
- `despachante.limitedParallelism(n)` dá uma visão desse despachante. Ela nunca roda mais de `n` das suas corrotinas no mesmo instante.
- A visão não cria threads próprias. Ela pega emprestadas as do despachante de onde veio.
- Uma corrotina acima do limite não é descartada. Ela espera até haver uma vaga livre.
- `Dispatchers.IO.limitedParallelism(n)` serve para chamadas bloqueantes a um só recurso. Com `n = 1`, o trabalho roda uma peça por vez.
- Uma corrotina pausada, por exemplo num `delay`, não ocupa uma vaga.
- Veja a documentação do Kotlin, "Coroutine context and dispatchers".
```

```notes
3 = "A visão limita quantas rodam ao mesmo tempo."
4 = "Ela pega threads emprestadas, não cria nenhuma."
5 = "As corrotinas extras esperam; nenhuma se perde."
6 = "Uma por vez é um limite de 1."
```

## pico.kt

```kotlin
import kotlinx.coroutines.*
import java.util.concurrent.atomic.AtomicInteger

suspend fun picoDe(despachante: CoroutineDispatcher): Int {
    val rodando = AtomicInteger(0)
    val pico = AtomicInteger(0)
    coroutineScope {
        repeat(6) {
            launch(despachante) {
                pico.accumulateAndGet(rodando.incrementAndGet()) { a, b -> maxOf(a, b) }
                Thread.sleep(100)
                rodando.decrementAndGet()
            }
        }
    }
    return pico.get()
}

fun main() = runBlocking {
    val dois = Dispatchers.IO.limitedParallelism(2)
    println("limitado a 2, pico no maximo 2: ${picoDe(dois) <= 2}")
    println("IO puro, pico acima de 2: ${picoDe(Dispatchers.IO) > 2}")
}
```

```output
limitado a 2, pico no maximo 2: true
IO puro, pico acima de 2: true
```

```notes
10 = "Cada corrotina conta quantas estão rodando agora."
11 = "A chamada bloqueante ocupa uma vaga."
20 = "Uma visão do `IO` com espaço para duas."
21 = "Seis corrotinas, nunca mais de duas ao mesmo tempo."
22 = "Sem a visão, o `IO` roda mais delas juntas."
```

## um_por_vez.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking {
    val unico = Dispatchers.IO.limitedParallelism(1)
    val tarefas = listOf("a", "b", "c").map { nome ->
        launch(unico) {
            println("$nome: inicio")
            Thread.sleep(20)
            println("$nome: fim")
        }
    }
    tarefas.joinAll()
}
```

```output
a: inicio
a: fim
b: inicio
b: fim
c: inicio
c: fim
```

```notes
4 = "Um limite de 1 significa uma corrotina por vez."
6 = "Cada corrotina só começa quando a anterior termina."
```

## incidente-login.log

{{quiz:c3-incident-1}}

# Estado mutável compartilhado

- Corrotinas num despachante com várias threads rodam ao mesmo tempo.
- `contagem++` é ler, somar e escrever, então duas delas podem perder uma atualização.
- Um tipo atômico ou um `Mutex` torna a atualização segura.

## ideia.md

```md
# Estado mutável compartilhado
- Num despachante com várias threads, as corrotinas rodam de verdade ao mesmo tempo. Se todas mudam uma variável, algumas mudanças podem se perder.
- `contagem++` são três passos: ler, somar, escrever. Duas corrotinas podem ler o mesmo número, e então uma das duas escritas some.
- `@Volatile` torna uma escrita visível às outras threads, mas não faz do `contagem++` um passo só.
- `Mutex` deixa uma corrotina por vez entrar num bloco. `mutex.withLock { ... }` suspende em vez de bloquear, e destrava mesmo se o bloco lançar.
- `AtomicInteger.incrementAndGet()` faz uma pequena mudança num passo só, sem trava. Para um único contador, é a ferramenta mais simples.
- Use um `Mutex` quando vários valores precisam mudar juntos.
- Veja a documentação do Kotlin, "Shared mutable state and concurrency".
```

```notes
3 = "Ler, somar, escrever: três passos que podem se misturar."
4 = "`@Volatile` não conserta o `contagem++`."
5 = "`withLock` suspende a corrotina que espera, não bloqueia uma thread."
6 = "Um atômico dá um passo seguro, sem trava."
```

## perdida.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking {
    var contagem = 0
    withContext(Dispatchers.Default) {
        repeat(100) {
            launch { repeat(10_000) { contagem++ } }
        }
    }
    println("perdeu atualizacoes: ${contagem < 1_000_000}")
}
```

```output
perdeu atualizacoes: true
```

```notes
4 = "Uma variável simples compartilhada por todas as corrotinas."
7 = "Cada corrotina soma 10.000 vezes, num despachante com várias threads."
10 = "O total deveria ser 1.000.000, mas atualizações se perderam."
```

## segura.kt

```kotlin
import kotlinx.coroutines.*
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import java.util.concurrent.atomic.AtomicInteger

fun main() = runBlocking {
    val trava = Mutex()
    var travado = 0
    val atomico = AtomicInteger(0)
    withContext(Dispatchers.Default) {
        repeat(100) {
            launch {
                repeat(10_000) {
                    trava.withLock { travado++ }
                    atomico.incrementAndGet()
                }
            }
        }
    }
    println("com Mutex: $travado")
    println("com atomico: ${atomico.get()}")
}
```

```output
com Mutex: 1000000
com atomico: 1000000
```

```notes
14 = "Só uma corrotina por vez roda esta atualização."
15 = "O atômico faz o mesmo trabalho num passo só."
20 = "Os dois contadores chegam ao total completo."
```

## incidente-ingressos.log

{{quiz:c4-incident-1}}

# Extra: confinamento de thread, e por que synchronized não serve

- Deixe só uma corrotina por vez mexer no estado, e ele não precisa de trava.
- `limitedParallelism(1)` dá isso.
- `synchronized` e um ponto de suspensão não combinam.

## ideia.md

```md
# Extra: confinamento de thread, e por que synchronized não serve
- Um terceiro jeito de proteger uma variável é deixar só uma corrotina por vez mexer nela. Rode todo acesso em `Dispatchers.Default.limitedParallelism(1)`, e um `var` simples fica seguro ali.
- Essa visão promete uma corrotina por vez, não uma thread fixa, e isso basta: cada acesso enxerga o anterior.
- Uma forma grossa envolve um bloco inteiro em `withContext(unico)`. Uma forma mais fina confina só o acesso ao estado.
- `synchronized` segura um monitor preso a uma thread e bloqueia todas as outras threads que o querem.
- Um ponto de suspensão dentro do `synchronized` deixaria a corrotina retomar noutra thread, ainda com uma trava que pertence à primeira. O compilador recusa.
- Use um `Mutex` para um bloco que pode suspender. `synchronized` serve ao redor de um bloco curto que nunca suspende.
- Compare com o Rust do Lambdaria: uma sala é uma task do Tokio que é dona dos seus membros e recebe comandos de um canal (`crates/server/src/room.rs`, ADR 010). É confinamento em escala maior, sem trava em volta do estado.
- Veja a documentação do Kotlin, "Shared mutable state and concurrency".
```

```notes
2 = "O `var` simples é seguro porque os acessos nunca se sobrepõem."
5 = "`synchronized` bloqueia threads, não corrotinas."
6 = "O compilador impede a mistura."
8 = "Uma task de sala é a mesma ideia no servidor."
```

## confinado.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking {
    val unico = Dispatchers.Default.limitedParallelism(1)
    var contagem = 0
    coroutineScope {
        repeat(100) {
            launch(unico) { repeat(10_000) { contagem++ } }
        }
    }
    println("contagem: $contagem")
}
```

```output
contagem: 1000000
```

```notes
4 = "Uma corrotina por vez nesta visão."
8 = "Um incremento simples, e nenhuma atualização se perde."
```

## trava_pausa.kt

```kotlin
import kotlinx.coroutines.*

val trava = Any()

suspend fun atualizar() {
    synchronized(trava) {
        delay(10)
    }
}

fun main() = runBlocking { atualizar() }
```

```output
trava_pausa.kt:7:9: error: the 'delay' suspension point is inside a critical section.
        delay(10)
        ^^^^^
```

```notes
6 = "Uma trava é segurada aqui."
7 = "Um ponto de suspensão dentro dela: o compilador recusa."
```
