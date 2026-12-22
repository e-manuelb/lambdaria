+++
title = "Fundamentos de corrotinas"
npc = "Mestre Teo Brisa"
hello = [
  "Bem-vindo ao pátio de revezamento. Aqui o corredor nunca fica parado esperando: passa o bastão adiante e volta quando a pista está livre.",
  "Uma corrotina é esse corredor. Deixe-me mostrar como iniciar uma, como esperar o que ela traz e como manter cada corredor dentro de um pátio que sabe o nome dele.",
]
after = "Bom. Aguarde o que você inicia, mantenha cada corrotina dentro de um escopo e não deixe rodar nada que ninguém possui."

[techniques.await-every-async]
name = "Aguarde todo `async`"
desc = "Um `async` devolve um `Deferred`, e a resposta só é usada quando você chama `await()`. Uma resposta que ninguém aguarda é um aviso que ninguém lê: o trabalho roda e o resultado é ignorado. Use `launch` quando não há resultado."

[techniques.scope-the-work-to-its-owner]
name = "Dê ao trabalho um escopo com dono"
desc = "Inicie corrotinas dentro de `coroutineScope` ou de um escopo que um objeto possui e cancela. O `GlobalScope` não tem dono, então o trabalho dele sobrevive à requisição que o começou."

[techniques.launch-for-effects-async-for-values]
name = "`launch` para efeitos, `async` para valores"
desc = "Escolha o construtor pelo que você precisa de volta. `launch` devolve um `Job` e serve ao trabalho feito pelo efeito. `async` devolve um `Deferred<T>` e serve a um valor que você vai aguardar."
+++

# suspend, runBlocking e delay

- Uma função `suspend` pode pausar e retomar depois, sem bloquear a thread dela.
- `delay` é a pausa de uma corrotina, e `runBlocking` inicia a primeira.
- Uma chamada `suspend` precisa de uma corrotina em volta.

## ideia.md

```md
# suspend, runBlocking e delay
- Uma função `suspend` pode pausar no meio e retomar depois de onde parou. Enquanto está pausada, a thread dela fica livre para outro trabalho.
- `delay(ms)` é a pausa de uma corrotina. Ao contrário de `Thread.sleep`, ela não prende a thread enquanto espera.
- Uma função `suspend` só pode ser chamada por outra função `suspend` ou por uma corrotina. O código comum não pode chamá-la.
- `runBlocking { ... }` inicia uma corrotina a partir de código comum, como o `main`, e bloqueia essa thread até o bloco terminar.
- `suspend` é uma palavra-chave da linguagem. `delay` e `runBlocking` vêm da biblioteca `kotlinx.coroutines`.
- Use `runBlocking` no topo de um programa ou num teste, e quase nunca dentro de outro código.
- Veja a documentação do Kotlin, "Coroutines basics".
```

```notes
2 = "`suspend` marca uma função que pode pausar."
3 = "`delay` pausa a corrotina, não a thread."
4 = "Uma corrotina precisa cercar a chamada `suspend`."
5 = "`runBlocking` é a ponte a partir do código comum."
```

## primeiro.kt

```kotlin
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking

suspend fun buscarNivel(id: Int): Int {
    delay(50)
    return id * 10
}

fun main() = runBlocking {
    println("antes")
    val nivel = buscarNivel(4)
    println("nivel $nivel")
    println("depois")
}
```

```output
antes
nivel 40
depois
```

```notes
4 = "`suspend` deixa esta função pausar."
5 = "A corrotina espera aqui, e a thread fica livre."
9 = "`runBlocking` roda a corrotina e espera por ela."
11 = "Uma chamada `suspend`, feita de dentro de uma corrotina."
```

## sem_suspend.kt

```kotlin
import kotlinx.coroutines.delay

suspend fun buscarNivel(id: Int): Int {
    delay(50)
    return id * 10
}

fun main() {
    println(buscarNivel(4))
}
```

```output
sem_suspend.kt:9:13: error: suspend function 'suspend fun buscarNivel(id: Int): Int' can only be called from a coroutine or another suspend function.
    println(buscarNivel(4))
            ^^^^^^^^^^^
```

```notes
9 = "O `main` é código comum, então a chamada é recusada."
```

# launch, Job, async e await

- `launch` inicia trabalho pelo efeito e devolve um `Job`.
- `async` inicia trabalho por um valor e devolve um `Deferred`, que você aguarda com `await`.
- Um `Deferred` nunca aguardado perde a resposta.

## ideia.md

```md
# launch, Job, async e await
- `launch { ... }` inicia uma corrotina e devolve um `Job`. Serve ao trabalho feito pelo efeito, sem resultado.
- `job.join()` suspende até o job terminar, e `isCompleted` diz se ele terminou.
- `async { ... }` inicia uma corrotina que tem resultado e devolve um `Deferred<T>`, que é um `Job` que carrega um valor.
- `await()` suspende até o valor ficar pronto e o entrega. Se a corrotina falhou, `await()` lança a exceção dela.
- Dois `async` iniciados um depois do outro rodam juntos, então as esperas se sobrepõem.
- Um `async` que nunca é aguardado tem uma resposta que ninguém lê. O escopo ainda espera o trabalho, mas o seu código nunca usa o resultado.
- Veja a documentação do Kotlin, "Coroutines basics" e "Composing suspending functions".
```

```notes
2 = "Um `Job` é a alça para a corrotina."
5 = "`await` entrega o valor, ou a exceção."
7 = "Uma resposta não aguardada se perde."
```

## relatorio.kt

```kotlin
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val job = launch {
        delay(100)
        println("relatorio pronto")
    }
    println("relatorio pedido, pronto: ${job.isCompleted}")
    job.join()
    println("relatorio unido, pronto: ${job.isCompleted}")
}
```

```output
relatorio pedido, pronto: false
relatorio pronto
relatorio unido, pronto: true
```

```notes
6 = "`launch` inicia o trabalho e retorna na hora."
10 = "O job ainda está rodando aqui."
11 = "`join` espera até o job terminar."
```

## precos.kt

```kotlin
import kotlinx.coroutines.async
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking

suspend fun preco(item: String): Int {
    delay(100)
    return item.length * 3
}

fun main() = runBlocking {
    val mapa = async { preco("mapa") }
    val bussola = async { preco("bussola") }
    println("os dois comecaram")
    println(mapa.await() + bussola.await())
}
```

```output
os dois comecaram
33
```

```notes
11 = "`async` inicia o trabalho e devolve um `Deferred`."
12 = "Os dois já estão rodando aqui."
14 = "`await` entrega cada valor."
```

## trap-nao-aguardado.kt

{{quiz:c2-trap-1}}

## incidente-pagina.log

{{quiz:c2-incident-1}}

# Concorrência estruturada

- Uma corrotina iniciada num escopo é filha desse escopo.
- `coroutineScope` só retorna quando todos os filhos terminam.
- Um filho que falha cancela os irmãos, e a falha chega a quem chamou.

## ideia.md

```md
# Concorrência estruturada
- Toda corrotina tem um pai. Uma corrotina iniciada dentro de um escopo é filha do job desse escopo.
- `coroutineScope { ... }` é uma função `suspend` que só retorna quando todos os filhos terminam. A última expressão dela é o resultado.
- Um escopo nunca termina antes dos filhos, então nenhum trabalho fica rodando sem dono.
- Quando um filho falha, o escopo cancela os outros filhos e depois lança a exceção a quem chamou.
- Assim, um `try` em volta do `coroutineScope` pega a falha de qualquer filho.
- Um filho cancelado para no próximo ponto de suspensão, como um `delay`.
- Veja a documentação do Kotlin, "Coroutines basics", a parte sobre concorrência estruturada.
```

```notes
4 = "Nenhum filho sobrevive ao escopo."
5 = "Uma falha cancela os irmãos."
6 = "Um só `try` cobre todos os filhos."
```

## espera.kt

```kotlin
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking

suspend fun carregarPartes(): Int = coroutineScope {
    launch {
        delay(150)
        println("parte A pronta")
    }
    launch {
        delay(50)
        println("parte B pronta")
    }
    println("partes iniciadas")
    7
}

fun main() = runBlocking {
    println("inicio")
    val total = carregarPartes()
    println("tudo pronto: $total")
}
```

```output
inicio
partes iniciadas
parte B pronta
parte A pronta
tudo pronto: 7
```

```notes
6 = "O escopo espera pelos dois filhos."
16 = "A última expressão é o valor do escopo."
21 = "Esta linha só roda depois das duas partes."
```

## falha.kt

```kotlin
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking

fun main() = runBlocking<Unit> {
    try {
        coroutineScope {
            launch {
                try {
                    delay(1000)
                    println("parte lenta pronta")
                } finally {
                    println("parte lenta parada")
                }
            }
            launch {
                delay(50)
                throw IllegalStateException("parte falhou")
            }
        }
    } catch (e: IllegalStateException) {
        println("pegou: ${e.message}")
    }
}
```

```output
parte lenta parada
pegou: parte falhou
```

```notes
9 = "Uma irmã lenta, esperando bastante."
12 = "A irmã foi cancelada, então a linha lenta nunca rodou."
19 = "Este filho falha primeiro."
22 = "O escopo lança a falha a quem chamou."
```

# Corrotinas e threads

- Uma thread é um recurso pesado, e uma corrotina é um objeto leve.
- 10.000 corrotinas podem esperar numa só thread.
- `awaitAll` entrega os resultados na ordem da lista.

## ideia.md

```md
# Corrotinas e threads
- Uma thread é um recurso do sistema operacional com pilha própria, e um programa só aguenta um certo número delas.
- Uma corrotina é um objeto. Ela roda numa thread quando tem trabalho a fazer e devolve a thread enquanto espera.
- Dentro do `runBlocking`, os filhos dividem a thread do `runBlocking`, então 10.000 deles não precisam de thread nova.
- `awaitAll()` espera uma lista de `Deferred` e entrega os valores na ordem da lista, não na ordem em que terminaram.
- Assim a saída pode ser ordenada por projeto, e não por sorte de tempo.
- Compare com o Rust do Lambdaria: `crates/server/src/ws.rs` roda uma task do Tokio por cliente conectado, e o laço do `handle` usa `tokio::select!` para esperar o que vier primeiro: um quadro, uma mensagem da sala ou o prazo de ociosidade. Uma corrotina do Kotlin faz o papel de uma task do Tokio. O `kotlinx.coroutines` tem um `select` para o mesmo tipo de espera, mas um `async` por tarefa e o `awaitAll` cobrem a maioria dos casos.
- Veja a documentação do Kotlin, "Coroutines basics".
```

```notes
4 = "Muitas corrotinas podem dividir uma thread."
5 = "`awaitAll` mantém a ordem da lista."
```

## muitas.kt

```kotlin
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val tarefas = (1..10_000).map { n ->
        async {
            delay(100)
            n * 2
        }
    }
    val resultados = tarefas.awaitAll()
    println(resultados.size)
    println(resultados.take(5))
    println(resultados.last())
    println(resultados.sum())
}
```

```output
10000
[2, 4, 6, 8, 10]
20000
100010000
```

```notes
7 = "10.000 corrotinas, todas esperando juntas."
13 = "Os valores voltam na ordem da lista."
```

## uma_thread.kt

```kotlin
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val ids = (1..10_000).map { async { delay(10); Thread.currentThread().id } }.awaitAll()
    println("corrotinas: ${ids.size}")
    println("threads usadas: ${ids.toSet().size}")
}
```

```output
corrotinas: 10000
threads usadas: 1
```

```notes
7 = "Cada corrotina informa a thread em que rodou."
9 = "As dez mil rodaram numa única thread."
```

## incidente-rastreador.log

{{quiz:c4-incident-1}}

# Extra: GlobalScope e por que escopos o substituem

- O `GlobalScope` não tem dono, então ninguém espera o trabalho dele.
- O compilador o marca como delicado.
- Tenha um escopo próprio e cancele-o quando o dono terminar.

## ideia.md

```md
# Extra: GlobalScope e por que escopos o substituem
- O `GlobalScope` vive o programa inteiro, e nada espera as corrotinas iniciadas nele.
- Uma corrotina iniciada ali não tem pai no seu código. Ninguém a espera, e ninguém a cancela quando quem chamou termina.
- O compilador o marca com `@DelicateCoroutinesApi` e avisa a cada uso, a menos que um `@OptIn` diga que foi de propósito. Um build que transforma avisos em erros o recusa.
- Quando o `main` termina, a JVM sai, e uma corrotina global que ainda esperava se perde.
- Tenha um escopo próprio: `coroutineScope` para trabalho dentro de uma chamada, ou um `CoroutineScope(Job())` guardado por um objeto que chama `cancel()` quando termina.
- Trabalho que sobrevive à requisição e não tem quem o cancele é um vazamento: ocupa memória e ainda pode gravar.
- Veja a documentação do Kotlin, "Coroutines basics", e a página da API do `GlobalScope`.
```

```notes
5 = "Uma corrotina global se perde quando o programa sai."
6 = "Um escopo com dono pode ser cancelado."
7 = "Trabalho sem dono continua rodando."
```

## delicada.kt

```kotlin
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

fun main() {
    GlobalScope.launch {
        delay(100)
        println("salvo")
    }
}
```

```output
error: warnings found and -Werror specified
delicada.kt:6:5: warning: this is a delicate API and its use requires care. Make sure you fully read and understand documentation of the declaration that is marked as a delicate API.
    GlobalScope.launch {
    ^^^^^^^^^^^
```

```notes
6 = "Sem um opt-in, isto é um aviso, e um erro com `-Werror`."
```

## foge.kt

```kotlin
import kotlinx.coroutines.DelicateCoroutinesApi
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking

@OptIn(DelicateCoroutinesApi::class)
fun main() = runBlocking {
    GlobalScope.launch {
        delay(300)
        println("trabalho global pronto")
    }
    launch {
        delay(50)
        println("trabalho filho pronto")
    }
    println("requisicao termina")
}
```

```output
requisicao termina
trabalho filho pronto
```

```notes
9 = "Uma corrotina global: ninguém espera por ela."
13 = "Uma filha: o `runBlocking` espera por ela."
```

## dono.kt

```kotlin
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val escopo = CoroutineScope(Job())
    val job = escopo.launch {
        try {
            delay(1000)
            println("trabalho terminou")
        } finally {
            println("trabalho parou com o dono")
        }
    }
    delay(100)
    println("requisicao termina")
    escopo.cancel()
    job.join()
}
```

```output
requisicao termina
trabalho parou com o dono
```

```notes
9 = "Um escopo guardado pelo dono do trabalho."
15 = "O trabalho para em vez de vazar."
20 = "Quando o dono termina, ele cancela o escopo."
```

## incidente-global.log

{{quiz:c5-incident-1}}
