+++
title = "Flow e canais"
npc = "Mestra Orla Vazante"
hello = [
  "Bem-vindo ao vau. Aqui a água não espera por você: ela corre quando alguém abre a comporta, e corre de novo para cada pessoa que pede.",
  "Um Flow é um fluxo que só roda quando é coletado. Um Channel é um cano em que um lado entrega e o outro lado pega. Deixe-me mostrar qual segura água e qual só segura uma promessa.",
]
after = "Bom. Colete de propósito, guarde o estado num lugar só e nunca monte um cano que possa crescer sem limite."

[techniques.cold-flow-runs-per-collector]
name = "Um flow frio roda uma vez por coletor"
desc = "Um bloco `flow { ... }` não faz nada até alguém coletá-lo, e ele recomeça para cada coletor. Um efeito colateral dentro dele se repete, então compartilhe o resultado quando ele deve acontecer uma vez só."

[techniques.stateflow-for-state-sharedflow-for-events]
name = "`StateFlow` para estado, `SharedFlow` para eventos"
desc = "Um `StateFlow` sempre guarda um valor atual e mantém só o último, o que serve para estado. Um `SharedFlow` distribui eventos e guarda o que o `replay` e o buffer dizem, o que serve para coisas que aconteceram."

[techniques.bound-every-queue]
name = "Limite toda fila"
desc = "Um `Channel` ou um buffer sem limite nunca faz um produtor rápido esperar, então um consumidor lento deixa a fila crescer até a memória acabar. Dê uma capacidade, ou use conflate, para o produtor desacelerar ou os valores velhos serem descartados."
+++

# Um flow frio

- Um bloco `flow { ... }` é uma receita: montá-lo não roda nada.
- `collect` inicia o bloco, e cada coletor inicia a própria execução.
- Um efeito colateral dentro do bloco acontece uma vez por coletor.

## ideia.md

```md
# Um flow frio
- `flow { ... }` monta um `Flow<T>`, um fluxo de valores que o `emit` entrega um de cada vez.
- Montar o flow não roda nada. O bloco começa quando alguém chama `collect`, e é por isso que um `Flow` é chamado de frio.
- Cada `collect` inicia o bloco de novo, desde o topo. Dois coletores são duas execuções, e duas cópias de qualquer efeito colateral dentro dele.
- `collect` é uma função `suspend`, então roda dentro de uma corrotina, e retorna quando o flow termina.
- Há outros construtores: `flowOf(1, 2, 3)` e `listOf(...).asFlow()` transformam valores que você já tem num flow.
- `toList()` e `first()` também coletam: eles iniciam o bloco, e por isso disparam os efeitos colaterais dele.
- Para rodar o trabalho uma vez e dar o resultado a muitos leitores, colete uma vez e guarde a lista, ou use um flow quente (capítulo 3).
- Veja a documentação do Kotlin, "Asynchronous Flow".
```

```notes
2 = "Nada rodou ainda: isto só monta a receita."
3 = "Um coletor inicia o bloco, e cada coletor inicia a própria execução."
4 = "`collect` suspende até o flow terminar."
7 = "`toList()` coleta, então um efeito colateral se repete aqui também."
```

## fria.kt

```kotlin
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.runBlocking

fun leituras() = flow {
    println("flow comeca")
    emit(10)
    println("depois do 10")
    emit(20)
}

fun main() = runBlocking {
    val fluxo = leituras()
    println("flow montado")
    fluxo.collect { println("recebi $it") }
    println("pronto")
}
```

```output
flow montado
flow comeca
recebi 10
depois do 10
recebi 20
pronto
```

```notes
4 = "O bloco é só uma receita até alguém coletar."
5 = "Esta linha roda depois que o `collect` começa, não quando o flow é montado."
13 = "O flow é montado aqui e nada é impresso."
14 = "`collect` inicia o bloco, e as linhas se intercalam em ordem."
```

## duas_vezes.kt

```kotlin
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.toList
import kotlinx.coroutines.runBlocking

var chamadas = 0

fun placares() = flow {
    chamadas++
    println("busca #$chamadas")
    emit(5)
    emit(7)
}

fun main() = runBlocking {
    val fluxo = placares()
    println(fluxo.toList())
    println(fluxo.toList())
    println("buscas: $chamadas")
}
```

```output
busca #1
[5, 7]
busca #2
[5, 7]
buscas: 2
```

```notes
8 = "A contagem sobe dentro do bloco, então roda por coletor."
16 = "O primeiro coletor inicia o bloco."
17 = "O segundo coletor o inicia de novo."
```

## armadilha-duas-coletas.kt

{{quiz:c1-trap-1}}

# Operadores e flowOn

- `map`, `filter`, `take` e `onEach` mudam um flow sem rodá-lo.
- `catch` trata um erro que vem de cima, nunca um do coletor.
- `flowOn` move o trabalho de cima para outro dispatcher.

## ideia.md

```md
# Operadores e flowOn
- `map`, `filter`, `take` e `onEach` devolvem cada um um novo flow. Nada roda até um `collect` no fim da cadeia.
- Cada valor passa pela cadeia inteira antes de o próximo começar.
- `take(n)` para o flow depois de `n` valores, e ele cancela a origem, então a origem não emite mais.
- `onEach` roda um efeito colateral para cada valor e passa o valor adiante. Serve bem para logs.
- `catch { ... }` trata uma exceção lançada acima dele. Ele não vê uma lançada dentro do `collect`, nem abaixo dele.
- Dentro do `catch` você pode dar `emit` num valor reserva.
- `flowOn(dispatcher)` muda onde o código acima dele roda. O coletor mantém o próprio contexto, e os valores chegam na mesma ordem.
- Ponha o `flowOn` depois do trabalho pesado, e nunca use `withContext` em volta de um `emit`: um flow deve emitir no contexto do seu coletor.
- Veja a documentação do Kotlin, "Asynchronous Flow".
```

```notes
3 = "Os valores passam pela cadeia inteira, um de cada vez."
4 = "`take` cancela a origem depois de `n` valores."
6 = "Um `catch` só vê o que vem de cima dele."
9 = "`flowOn` move o código acima dele, não o coletor."
```

## operadores.kt

```kotlin
import kotlinx.coroutines.flow.asFlow
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.flow.take
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    (1..10).asFlow()
        .onEach { println("origem $it") }
        .filter { it % 2 == 0 }
        .map { it * 10 }
        .take(2)
        .collect { println("resultado $it") }
}
```

```output
origem 1
origem 2
resultado 20
origem 3
origem 4
resultado 40
```

```notes
9 = "`asFlow` transforma uma faixa num flow."
10 = "`onEach` registra cada valor e o passa adiante."
11 = "Os números ímpares param aqui."
13 = "`take(2)` cancela a origem depois do segundo resultado."
```

## salto_de_thread.kt

```kotlin
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.flowOn
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val chamador = Thread.currentThread()
    val simples = flow { emit(Thread.currentThread() === chamador) }
    val movido = flow { emit(Thread.currentThread() === chamador) }.flowOn(Dispatchers.Default)
    println("origem simples na thread de quem chama: ${simples.first()}")
    println("origem movida na thread de quem chama: ${movido.first()}")
    movido.collect { println("coletor na thread de quem chama: ${Thread.currentThread() === chamador}") }
}
```

```output
origem simples na thread de quem chama: true
origem movida na thread de quem chama: false
coletor na thread de quem chama: true
```

```notes
9 = "Sem `flowOn`, o bloco roda na thread do coletor."
10 = "`flowOn` move o bloco para um worker do `Default`."
13 = "O coletor nunca se move."
```

## pega_acima.kt

```kotlin
import kotlinx.coroutines.flow.catch
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val arriscado = flow {
        emit(1)
        throw IllegalStateException("sensor perdido")
    }
    arriscado
        .catch {
            println("pegou: ${it.message}")
            emit(-1)
        }
        .collect { println("valor $it") }
    try {
        flowOf(1, 2)
            .catch { println("nunca impresso") }
            .collect { check(it < 2) { "coletor falhou em $it" } }
    } catch (e: IllegalStateException) {
        println("fora do catch: ${e.message}")
    }
}
```

```output
valor 1
pegou: sensor perdido
valor -1
fora do catch: coletor falhou em 2
```

```notes
9 = "O erro começa acima, então o `catch` o vê."
14 = "`emit` dá ao coletor um valor reserva."
20 = "Um `catch` acima desta linha não vê este coletor."
21 = "A falha saiu pelo `try` de fora."
```

# StateFlow e SharedFlow

- Um flow quente roda por conta própria, haja ou não quem colete.
- `StateFlow` guarda um valor atual, e ele conflata.
- `SharedFlow` distribui eventos, com `replay` para coletores atrasados.

## ideia.md

```md
# StateFlow e SharedFlow
- Um flow quente existe antes de um coletor chegar. Muitos coletores o compartilham, e nenhum deles o inicia.
- `MutableStateFlow(inicial)` sempre guarda um valor. Leia com `.value`, escreva com `.value = x`.
- Um `StateFlow` é conflatado: um coletor lento vê o último valor, não cada mudança. Escrever um valor igual é ignorado.
- Um coletor novo de um `StateFlow` recebe o valor atual na hora. Isso o torna um bom lugar para estado, como um placar.
- `MutableSharedFlow` não tem valor atual. Com o `replay = 0` padrão, um evento emitido sem coletor se perde.
- `replay = n` guarda os últimos `n` eventos para cada coletor atrasado. `replayCache` mostra quais são.
- Escolha `StateFlow` para o que é verdade agora, e `SharedFlow` para o que aconteceu.
- Um flow quente nunca termina, então cancele a corrotina que o coleta.
- Veja a documentação do Kotlin, "Asynchronous Flow".
```

```notes
3 = "Um `StateFlow` sempre tem um valor."
4 = "A conflação descarta as mudanças do meio."
7 = "`replayCache` é o que um coletor atrasado vai receber."
8 = "`StateFlow` é estado, `SharedFlow` são eventos."
```

## estado.kt

```kotlin
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.yield

fun main() = runBlocking {
    val placar = MutableStateFlow(0)
    val vigia = launch { placar.collect { println("vi $it") } }
    yield()
    placar.value = 1
    placar.value = 2
    placar.value = 3
    yield()
    placar.value = 3
    yield()
    println("leitor tardio: ${placar.value}")
    vigia.cancel()
}
```

```output
vi 0
vi 3
leitor tardio: 3
```

```notes
7 = "Um `StateFlow` começa com um valor."
9 = "`yield` deixa o vigia rodar e ver o primeiro valor."
10 = "Três escritas rápidas, sem `yield` entre elas."
14 = "O mesmo valor de novo é ignorado."
17 = "Um flow quente nunca termina, então o vigia é cancelado."
```

## compartilhado.kt

```kotlin
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.take
import kotlinx.coroutines.flow.toList
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val simples = MutableSharedFlow<String>()
    simples.emit("cedo")
    println("replay simples: ${simples.replayCache}")
    val guardado = MutableSharedFlow<String>(replay = 2)
    guardado.emit("a")
    guardado.emit("b")
    guardado.emit("c")
    println("replay guardado: ${guardado.replayCache}")
    println("coletor tardio: ${guardado.take(2).toList()}")
}
```

```output
replay simples: []
replay guardado: [b, c]
coletor tardio: [b, c]
```

```notes
7 = "Com `replay = 0`, um evento sem coletor se perde."
10 = "`replay = 2` guarda os dois últimos eventos."
15 = "Um coletor tardio recebe os eventos reenviados."
```

# Channel

- Um `Channel` passa um valor de quem envia para quem recebe.
- A capacidade decide quando o `send` precisa esperar.
- Um canal fechado encerra o laço `for` de quem recebe.

## ideia.md

```md
# Channel
- `Channel<T>()` é um cano entre corrotinas: `send` põe um valor, `receive` tira um.
- A capacidade padrão é zero, um encontro marcado (rendezvous): `send` espera por um receptor, e `receive` espera por um emissor.
- `Channel<T>(n)` tem um buffer de `n`. `send` só espera quando o buffer está cheio.
- `Channel.UNLIMITED` nunca faz o `send` esperar, então um produtor rápido faz a fila crescer sem nada que o pare.
- `trySend` nunca espera: ele diz na hora se o valor entrou.
- `close()` diz que não vêm mais valores. Um laço `for (x in canal)` lê o que sobrou, depois termina.
- Vários workers podem ler o mesmo canal. Cada valor vai para exatamente um deles: fan-out.
- Compare com o Rust do Lambdaria: uma sala é uma task que lê comandos de um canal (`crates/server/src/room.rs`, ADR 010). A caixa de entrada é ilimitada porque quem envia é limitado, e a saída de cada membro é limitada.
- Veja a documentação do Kotlin, "Channels".
```

## capacidade.kt

```kotlin
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val encontro = Channel<Int>()
    println("encontro: ${encontro.trySend(1).isSuccess}")
    val comBuffer = Channel<Int>(2)
    println("com buffer: ${(1..4).map { comBuffer.trySend(it).isSuccess }}")
    val ilimitado = Channel<Int>(Channel.UNLIMITED)
    println("ilimitado aceitou: ${(1..1000).count { ilimitado.trySend(it).isSuccess }}")
}
```

```output
encontro: false
com buffer: [true, true, false, false]
ilimitado aceitou: 1000
```

```notes
5 = "Nenhum receptor está esperando, então o valor é recusado."
7 = "Um buffer de dois aceita dois valores, depois recusa."
9 = "O canal ilimitado aceita todos os valores."
```


## leque.kt

```kotlin
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val tarefas = Channel<Int>()
    val resultados = mutableListOf<Int>()
    coroutineScope {
        repeat(3) {
            launch { for (n in tarefas) resultados.add(n * n) }
        }
        for (n in 1..9) tarefas.send(n)
        tarefas.close()
    }
    println("quantos: ${resultados.size}")
    println("ordenado: ${resultados.sorted()}")
}
```

```output
quantos: 9
ordenado: [1, 4, 9, 16, 25, 36, 49, 64, 81]
```

```notes
10 = "Três workers leem do mesmo canal."
11 = "Cada tarefa vai para um worker, nunca para dois."
14 = "`close` encerra o laço de cada worker depois da última tarefa."
17 = "Qual worker pegou qual tarefa pode variar, então só o resultado ordenado aparece."
```

## incidente-memoria.log

{{quiz:c4-incident-1}}

# Extra: contrapressão com buffer e conflate

- Um coletor lento freia um flow rápido por padrão.
- `buffer` deixa a origem correr à frente, numa fila.
- `conflate` descarta os valores do meio e guarda o último.

## ideia.md

```md
# Extra: contrapressão com buffer e conflate
- Por padrão, um flow e o coletor dele se revezam: a origem não pode emitir o próximo valor até o coletor terminar com o último.
- `buffer(n)` põe uma fila entre eles, então a origem corre à frente enquanto o coletor está ocupado. A fila tem um limite, e a origem espera quando ela enche.
- `conflate()` nunca faz a origem esperar. Quando o coletor atrasa, os valores do meio são descartados e ele recebe o último.
- Use `buffer` quando todo valor importa, e `conflate` quando só o último importa, como uma barra de progresso.
- `buffer()` sem argumento tem um tamanho padrão, e `buffer(Channel.UNLIMITED)` traz de volta a fila sem limite do capítulo 4.
- Descartar é uma escolha, então diga isso no código: `conflate` é uma palavra que o leitor consegue ver.
- Veja a documentação do Kotlin, "Asynchronous Flow".
```

```notes
2 = "Padrão: a origem espera o coletor."
3 = "`buffer(n)` tem um limite, e a origem espera quando ele enche."
4 = "`conflate` descarta valores e nunca espera."
6 = "`UNLIMITED` tem o mesmo perigo de um canal."
```

## amortecer.kt

```kotlin
import kotlinx.coroutines.flow.buffer
import kotlinx.coroutines.flow.conflate
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.yield

fun numeros() = flow {
    for (i in 1..4) {
        println("emite $i")
        emit(i)
    }
}

fun main() = runBlocking {
    println("-- simples")
    numeros().collect {
        println("leva $it")
        yield()
    }
    println("-- buffer")
    numeros().buffer(10).collect {
        println("leva $it")
        yield()
    }
    println("-- conflate")
    val vistos = mutableListOf<Int>()
    numeros().conflate().collect {
        yield()
        vistos.add(it)
    }
    println("vistos: $vistos")
}
```

```output
-- simples
emite 1
leva 1
emite 2
leva 2
emite 3
leva 3
emite 4
leva 4
-- buffer
emite 1
emite 2
emite 3
emite 4
leva 1
leva 2
leva 3
leva 4
-- conflate
emite 1
emite 2
emite 3
emite 4
vistos: [1, 4]
```

```notes
9 = "A origem imprime antes de cada valor ser entregue."
21 = "`buffer(10)` deixa a origem correr à frente do coletor."
27 = "`conflate()` descarta valores para os quais o coletor chegou tarde."
```

## incidente-cotacoes.log

{{quiz:c5-incident-1}}

## incidente-alertas.log

{{quiz:c5-incident-2}}
