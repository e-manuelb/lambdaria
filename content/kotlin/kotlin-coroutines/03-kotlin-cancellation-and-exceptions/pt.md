+++
title = "Cancelamento, prazos e falhas"
npc = "Mestre Quirino Prazo"
hello = [
  "Chegou na hora certa, viajante. Aqui nada roda para sempre: tudo tem prazo, e quem não sabe parar atrapalha a fila inteira.",
  "Vou lhe ensinar a pedir que uma tarefa pare, a medir quanto esperar e a deixar uma falha não derrubar as outras.",
]
after = "Muito bem. Suas tarefas agora sabem parar, esperam só o que devem e falham sem arrastar as vizinhas."

[techniques.check-for-cancellation-in-long-loops]
name = "Olhe o cancelamento nos laços longos"
desc = "Cancelar uma corrotina é um pedido, e quem para é ela. Um laço que só calcula nunca olha, então use `isActive` ou `ensureActive()` a cada volta."

[techniques.bound-slow-calls-with-a-timeout]
name = "Limite a chamada lenta com um prazo"
desc = "`withTimeout` cancela o bloco e lança, e `withTimeoutOrNull` devolve `null`. Sem prazo, as chamadas a uma dependência lenta se acumulam e esgotam o serviço."

[techniques.rethrow-the-cancellation-exception]
name = "Relance a `CancellationException`"
desc = "Um `catch (e: Exception)` também pega o cancelamento e faz o laço seguir. Capture a `CancellationException` antes e relance, e limpe em `finally`, com `NonCancellable` se a limpeza suspende."

[techniques.supervise-independent-children]
name = "Supervisione filhas independentes"
desc = "Num escopo comum, uma filha que falha cancela as irmãs. Com `SupervisorJob` ou `supervisorScope` a falha fica na filha, e o `CoroutineExceptionHandler` a registra."
+++

# Cancelamento cooperativo

- Cancelar uma corrotina é um pedido, não uma ordem.
- As funções `suspend` da biblioteca olham o cancelamento. Um laço que só calcula, não.
- `isActive` e `ensureActive()` fazem o laço olhar.

## ideia.md

```md
# Cancelamento cooperativo
- `job.cancel()` não para uma corrotina à força: ele marca o `Job` como cancelado e pede que ela pare.
- Quem para é a própria corrotina, no próximo ponto em que ela olha. Funções `suspend` da biblioteca, como `delay`, `yield` e `join`, olham e lançam `CancellationException`.
- Um laço que só calcula, sem chamar nenhuma delas, nunca olha: ele roda até o fim mesmo cancelado.
- Uma espera bloqueante comum, como `CountDownLatch.await()`, também não olha o cancelamento.
- `isActive` diz se a corrotina ainda pode seguir, e `while (isActive)` encerra o laço de forma limpa.
- `ensureActive()` lança `CancellationException` se o `Job` foi cancelado, e serve quando o laço tem vários pontos de saída.
- Em trabalho longo, olhe uma vez por volta.
- Veja a documentação do Kotlin, "Cancellation and timeouts".
```

```notes
3 = "A corrotina é quem decide parar, no ponto em que olha."
4 = "Sem olhar, ela roda até o fim."
```

## laco_ignora.kt

```kotlin
import kotlinx.coroutines.*
import java.util.concurrent.CountDownLatch

suspend fun CoroutineScope.cancelarBloqueada(rotulo: String, corpo: suspend CoroutineScope.() -> Unit) {
    val portao = CountDownLatch(1)
    val comecou = CompletableDeferred<Unit>()
    val job = launch(Dispatchers.Default) {
        comecou.complete(Unit)
        portao.await()
        corpo()
    }
    comecou.await()
    job.cancel()
    portao.countDown()
    job.join()
    println("$rotulo: cancelada=${job.isCancelled}")
}

fun main() = runBlocking {
    cancelarBloqueada("laco simples") {
        for (passo in 1..3) println("passo $passo")
    }
}
```

```output
passo 1
passo 2
passo 3
laco simples: cancelada=true
```

```notes
9 = "O trabalhador fica preso numa espera que não olha o cancelamento."
13 = "O cancelamento é pedido aqui, enquanto o trabalhador espera."
21 = "Nada neste laço olha o cancelamento, então os três passos rodam."
```

## laco_respeita.kt

```kotlin
import kotlinx.coroutines.*
import java.util.concurrent.CountDownLatch

suspend fun CoroutineScope.cancelarBloqueada(rotulo: String, corpo: suspend CoroutineScope.() -> Unit) {
    val portao = CountDownLatch(1)
    val comecou = CompletableDeferred<Unit>()
    val job = launch(Dispatchers.Default) {
        comecou.complete(Unit)
        portao.await()
        corpo()
    }
    comecou.await()
    job.cancel()
    portao.countDown()
    job.join()
    println("$rotulo: cancelada=${job.isCancelled}")
}

fun main() = runBlocking {
    cancelarBloqueada("isActive") {
        var passo = 0
        while (isActive && passo < 3) {
            passo++
            println("passo $passo")
        }
    }
    cancelarBloqueada("ensureActive") {
        for (passo in 1..3) {
            ensureActive()
            println("passo $passo")
        }
    }
}
```

```output
isActive: cancelada=true
ensureActive: cancelada=true
```

```notes
22 = "O laço pergunta a cada volta se ainda pode seguir."
29 = "Cancelado, `ensureActive()` lança e o laço termina aqui."
```

## incidente-exportacao.log

{{quiz:c1-incident-1}}

# Prazos com withTimeout

- `withTimeout` cancela o bloco depois do prazo e lança `TimeoutCancellationException`.
- `withTimeoutOrNull` devolve `null` no lugar de lançar.
- Sem prazo, uma dependência lenta prende as chamadas para sempre.

## ideia.md

```md
# Prazos com withTimeout
- `withTimeout(ms) { ... }` roda o bloco e, se ele passa do prazo, cancela o bloco e lança `TimeoutCancellationException`.
- O prazo é só um cancelamento com hora marcada: o bloco precisa suspender para ser cortado, como no capítulo anterior.
- `withTimeoutOrNull(ms) { ... }` não lança: devolve `null` quando o prazo estoura, e o valor do bloco quando não.
- Sem prazo, uma chamada a uma dependência lenta fica esperando, e as novas se somam a ela.
- Compare com o Rust do Lambdaria: `crates/server/src/limit.rs` limita uma conexão com um balde de fichas e fecha a que fica acima do limite por `close_after`: limites por número e por tempo, como um prazo.
- Veja a documentação do Kotlin, "Cancellation and timeouts".
```

```notes
2 = "A exceção do prazo é uma `CancellationException` com mensagem própria."
5 = "Cada chamada sem prazo é mais uma esperando."
```

## prazo.kt

```kotlin
import kotlinx.coroutines.*

suspend fun buscaLenta(): String {
    delay(10_000)
    return "achou"
}

fun main() = runBlocking {
    try {
        withTimeout(50) { buscaLenta() }
    } catch (e: TimeoutCancellationException) {
        println("capturou: ${e.message}")
    }
    val resposta = withTimeoutOrNull(50) { buscaLenta() }
    println("resposta: $resposta")
    val rapida = withTimeoutOrNull(5_000) { "sem espera" }
    println("rapida: $rapida")
}
```

```output
capturou: Timed out waiting for 50 ms
resposta: null
rapida: sem espera
```

```notes
10 = "Passados 50 ms, o bloco é cancelado e `withTimeout` lança."
14 = "`withTimeoutOrNull` devolve `null` em vez de lançar."
16 = "Dentro do prazo, o valor do bloco volta normalmente."
```

## alternativa.kt

```kotlin
import kotlinx.coroutines.*

suspend fun buscarPreco(item: String): Int {
    try {
        delay(10_000)
        return 100
    } finally {
        println("parou de esperar $item")
    }
}

fun main() = runBlocking {
    for (item in listOf("corda", "lampiao")) {
        val preco = withTimeoutOrNull(50) { buscarPreco(item) } ?: -1
        println("$item: $preco")
    }
}
```

```output
parou de esperar corda
corda: -1
parou de esperar lampiao
lampiao: -1
```

```notes
8 = "O prazo cancela a espera, e o `finally` ainda roda."
14 = "O `?:` dá o valor de reserva quando o prazo estoura."
```

## incidente-fila.log

{{quiz:c2-incident-1}}

# CancellationException

- Uma corrotina cancelada termina com `CancellationException`, que não é um erro.
- Um `catch (e: Exception)` também a pega e faz o trabalho seguir.
- A limpeza vai em `finally`, e `NonCancellable` deixa essa limpeza suspender.

## ideia.md

```md
# CancellationException
- O cancelamento viaja como uma `CancellationException`: ela sobe pela corrotina e a encerra como cancelada, sem barulho nem rastro.
- `CancellationException` é uma `IllegalStateException`, logo um `catch (e: Exception)` a pega.
- Se você a pega e segue, a corrotina esquece que foi cancelada: o laço continua e o `Job` não termina.
- Capture `CancellationException` antes do `catch` amplo e relance com `throw e`, ou capture só o tipo que você sabe tratar.
- Para limpar, use `finally`: ele roda no cancelamento também.
- Num `Job` cancelado, qualquer `delay` ou outra suspensão dentro do `finally` lança de novo, e a limpeza para no meio.
- `withContext(NonCancellable) { ... }` deixa a limpeza suspender até o fim. Use-o só para limpar, nunca para o trabalho todo.
- Veja a documentação do Kotlin, "Cancellation and timeouts".
```

```notes
3 = "`Exception` está acima de `CancellationException`."
4 = "Engolida, a corrotina segue como se nada tivesse acontecido."
6 = "O `finally` roda no cancelamento."
7 = "A suspensão num `Job` cancelado lança de novo."
8 = "A limpeza que suspende precisa do `NonCancellable`."
```

## engole.kt

```kotlin
import kotlinx.coroutines.*

suspend fun consultar(rodada: Int) {
    delay(10_000)
    println("rodada $rodada respondeu")
}

fun main() = runBlocking {
    val trabalhador = launch {
        for (rodada in 1..3) {
            try {
                consultar(rodada)
            } catch (e: Exception) {
                println("rodada $rodada falhou, cancelamento: ${e is CancellationException}")
            }
        }
        println("trabalhador seguiu depois do cancelamento")
    }
    yield()
    trabalhador.cancelAndJoin()
    println("cancelado: ${trabalhador.isCancelled}")
}
```

```output
rodada 1 falhou, cancelamento: true
rodada 2 falhou, cancelamento: true
rodada 3 falhou, cancelamento: true
trabalhador seguiu depois do cancelamento
cancelado: true
```

```notes
13 = "`Exception` também pega a `CancellationException`."
17 = "O laço segue mesmo cancelado, porque o cancelamento foi engolido."
```

## relanca.kt

```kotlin
import kotlinx.coroutines.*

suspend fun consultar(rodada: Int) {
    delay(10_000)
    println("rodada $rodada respondeu")
}

fun main() = runBlocking {
    val trabalhador = launch {
        for (rodada in 1..3) {
            try {
                consultar(rodada)
            } catch (e: CancellationException) {
                println("rodada $rodada cancelada, parando")
                throw e
            } catch (e: Exception) {
                println("rodada $rodada falhou")
            }
        }
        println("trabalhador terminou")
    }
    yield()
    trabalhador.cancelAndJoin()
    println("cancelado: ${trabalhador.isCancelled}")
}
```

```output
rodada 1 cancelada, parando
cancelado: true
```

```notes
13 = "O cancelamento é capturado antes do `catch` amplo."
15 = "E relançado, para a corrotina terminar como cancelada."
```

## limpeza.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking {
    val simples = launch {
        try {
            delay(10_000)
        } finally {
            println("simples: fechando")
            delay(10)
            println("simples: fechou")
        }
    }
    yield()
    simples.cancelAndJoin()
    val seguro = launch {
        try {
            delay(10_000)
        } finally {
            withContext(NonCancellable) {
                println("seguro: fechando")
                delay(10)
                println("seguro: fechou")
            }
        }
    }
    yield()
    seguro.cancelAndJoin()
    println("fim")
}
```

```output
simples: fechando
seguro: fechando
seguro: fechou
fim
```

```notes
9 = "Este `delay` lança, porque o `Job` já está cancelado, e a limpeza para aqui."
19 = "`NonCancellable` deixa a limpeza suspender até o fim."
```

## armadilha-engole.kt

{{quiz:c3-trap-1}}

# SupervisorJob e CoroutineExceptionHandler

- Num escopo comum, uma filha que falha cancela as irmãs e o próprio escopo.
- `SupervisorJob` e `supervisorScope` deixam a falha só na filha.
- `CoroutineExceptionHandler` recebe a falha de uma corrotina raiz que ninguém capturou.

## ideia.md

```md
# SupervisorJob e CoroutineExceptionHandler
- Num `coroutineScope` ou num `Job` comum, uma filha que falha cancela as irmãs e depois o escopo, que lança a falha a quem o chamou.
- `supervisorScope { ... }` e `CoroutineScope(SupervisorJob() + ...)` mudam isso: a falha de uma filha não cancela as irmãs nem o escopo.
- Sem o cancelamento em cadeia, a falha precisa de dono. Uma filha lançada com `launch` que falha e não é capturada vai ao `CoroutineExceptionHandler`.
- `CoroutineExceptionHandler { contexto, erro -> ... }` entra no contexto de uma corrotina raiz: a de um `SupervisorJob` ou a filha direta de um `supervisorScope`.
- Num escopo comum, a falha sobe até a raiz, e um manipulador posto numa filha não é chamado.
```

```notes
3 = "Aqui a árvore é cortada: a falha fica na filha."
6 = "O manipulador de uma filha comum nunca é chamado."
```

## irmaos.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking {
    try {
        coroutineScope {
            launch {
                try {
                    delay(10_000)
                } finally {
                    println("irma cancelada")
                }
            }
            launch {
                println("filha falha")
                throw IllegalStateException("estourou")
            }
        }
    } catch (e: IllegalStateException) {
        println("escopo lancou: ${e.message}")
    }
    println("fim")
}
```

```output
filha falha
irma cancelada
escopo lancou: estourou
fim
```

```notes
10 = "A irmã foi cancelada sem culpa nenhuma."
15 = "Uma filha falha, e o escopo cancela as outras."
19 = "O escopo repassa a falha a quem o chamou."
```

## supervisor.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking {
    val aviso = CoroutineExceptionHandler { _, e -> println("tratou: ${e.message}") }
    supervisorScope {
        launch {
            delay(20)
            println("irma terminou")
        }
        launch(aviso) {
            throw IllegalStateException("estourou")
        }
    }
    println("escopo terminou")
}
```

```output
tratou: estourou
irma terminou
escopo terminou
```

```notes
5 = "`supervisorScope` não cancela as irmãs quando uma filha falha."
10 = "A falha desta filha vai ao manipulador dela."
```

## manipulador.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking {
    val aviso = CoroutineExceptionHandler { _, e -> println("manipulador: ${e.message}") }
    val escopo = CoroutineScope(SupervisorJob() + aviso)
    val ruim = escopo.launch { throw IllegalStateException("tarefa 1 falhou") }
    ruim.join()
    val boa = escopo.launch { println("tarefa 2 roda") }
    boa.join()
    println("escopo ativo: ${escopo.isActive}")
    println("tarefa 1 cancelada: ${ruim.isCancelled}")
}
```

```output
manipulador: tarefa 1 falhou
tarefa 2 roda
escopo ativo: true
tarefa 1 cancelada: true
```

```notes
5 = "O `SupervisorJob` mantém o escopo vivo quando uma filha falha."
6 = "A falha desta tarefa vai ao manipulador do escopo."
8 = "A tarefa seguinte roda normalmente."
```

## incidente-irmaos.log

{{quiz:c4-incident-1}}

# Extra: exceções do async e do launch

- `launch` entrega a falha ao pai ou ao manipulador assim que ela acontece.
- `async` guarda a falha e a lança em `await`.
- Num escopo comum, um `async` que falha cancela o pai mesmo sem `await`.

## ideia.md

```md
# Extra: exceções do async e do launch
- Num `launch`, a falha sai na hora: sobe ao pai, ou vai ao manipulador se a corrotina é raiz.
- Num `async`, o resultado é um `Deferred`, e a falha fica guardada nele até o `await()`, que a lança.
- Num `supervisorScope`, o `async` que falha só avisa quem chama `await()`; ninguém mais fica sabendo.
- Num escopo comum, o `async` que falha cancela o pai na hora, mesmo que ninguém chame `await()`.
- Um `try` em volta do `await()` captura a falha, mas o escopo comum falha do mesmo jeito, porque o pai já foi cancelado.
- Por isso um `async` que nunca é esperado pode perder o resultado, ou derrubar o escopo.
- O `CoroutineExceptionHandler` vale para o `launch` raiz. Para um `async`, o `try` em volta do `await()` é quem trata.
- Veja a documentação do Kotlin, "Coroutine exceptions handling".
```

```notes
4 = "A falha espera por quem chama `await()`."
5 = "Sem `supervisor`, a falha sobe sem esperar por `await()`."
```

## async_guarda.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking {
    val aviso = CoroutineExceptionHandler { _, e -> println("manipulador: ${e.message}") }
    supervisorScope {
        val adiada = async { throw IllegalStateException("do async") }
        launch(aviso) { throw IllegalStateException("do launch") }
        yield()
        println("antes do await")
        try {
            adiada.await()
        } catch (e: IllegalStateException) {
            println("await lancou: ${e.message}")
        }
    }
}
```

```output
manipulador: do launch
antes do await
await lancou: do async
```

```notes
6 = "O `async` falha, e nada é dito ainda."
7 = "O `launch` falha, e o manipulador responde na hora."
11 = "Só aqui a falha do `async` aparece."
```

## async_sem_await.kt

```kotlin
import kotlinx.coroutines.*

fun main() = runBlocking {
    try {
        coroutineScope {
            async { throw IllegalStateException("perdida") }
            println("corpo do escopo terminou")
        }
    } catch (e: IllegalStateException) {
        println("escopo lancou: ${e.message}")
    }
}
```

```output
corpo do escopo terminou
escopo lancou: perdida
```

```notes
6 = "Ninguém espera este `async`, e a falha dele chega ao escopo do mesmo jeito."
```
