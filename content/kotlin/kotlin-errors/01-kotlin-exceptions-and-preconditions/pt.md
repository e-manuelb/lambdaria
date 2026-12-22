+++
title = "Exceções e pré-condições"
npc = "Mestre Zacarias Rede"
hello = [
  "Ah, um viajante. Sente-se, e cuidado com o estrondo da chaleira: sempre há algo que cai neste ofício.",
  "Falhar não é vergonha. Esconder a falha é. Vamos aprender a lançar, a capturar e a dizer o que deu errado.",
]
after = "Muito bem. Suas falhas agora dizem quem, onde e por quê, e suas portas se fecham atrás de você."

[techniques.catch-the-specific-exception]
name = "Capture a exceção que você espera"
desc = "Um `catch` nomeia a única falha que você sabe tratar, como `NumberFormatException`. Um `catch (e: Exception)` engole também os seus próprios bugs, e o programa segue com uma resposta errada."

[techniques.pass-the-cause-when-rethrowing]
name = "Passe a causa ao relançar"
desc = "Ao capturar uma exceção e lançar outra, dê a antiga como segundo argumento, para o log guardar uma linha \"Caused by\" que leva de volta à falha real."

[techniques.use-closes-on-every-path]
name = "`use` fecha em todo caminho"
desc = "`recurso.use { ... }` fecha o recurso quando o bloco termina, por retorno ou por exceção. Um `close()` escrito depois do trabalho é pulado quando o trabalho lança."

[techniques.require-for-arguments-check-for-state]
name = "`require` para argumentos, `check` para estado"
desc = "`require` lança `IllegalArgumentException` para uma entrada ruim, e `check` e `error` lançam `IllegalStateException` para um estado errado. O tipo diz a quem lê de quem é a culpa."
+++

# Lançar e o rastro da pilha

- `throw` interrompe uma função e entrega uma exceção a quem chamou.
- Uma exceção que ninguém captura encerra o programa, imprime o rastro da pilha e sai com código 1.
- Uma exceção nova pode levar a antiga como causa.

## ideia.md

```md
# Lançar e o rastro da pilha
- `throw` interrompe a função atual e entrega uma exceção a quem chamou, e assim por diante, até um `catch` pegá-la.
- Se nenhum `catch` a pega, o programa termina: tipo, mensagem e rastro da pilha vão para o stderr, e o código de saída é 1.
- O rastro da pilha lista as chamadas, a mais interna primeiro, cada uma com arquivo e linha.
- `catch (e: T)` pega `T` e seus subtipos, como uma `RuntimeException` e as que vêm abaixo dela. `e.message` é o texto dado no `throw`.
- Ao capturar uma exceção e lançar outra, passe a antiga como causa: `throw PedidoFalhou("...", e)`. Sem ela, o log esconde o que falhou de verdade.
- Compare com o Rust do Lambdaria: o `main` em `crates/content/src/main.rs` devolve um `ExitCode`, a forma explícita do 0 ou 1 com que um programa termina.
- Veja a documentação do Kotlin, "Exceptions".
```

```notes
3 = "O código de saída é o que um script ou o CI enxerga."
6 = "A causa viaja dentro da exceção nova."
```

## lancamento.kt

```kotlin
fun lerIdade(texto: String): Int {
    val idade = texto.toInt()
    if (idade < 0) {
        throw IllegalArgumentException("idade nao pode ser negativa: $idade")
    }
    return idade
}

fun main() {
    println(lerIdade("12"))
    println(lerIdade("-4"))
    println("nunca impresso")
}
```

```output
12
Exception in thread "main" java.lang.IllegalArgumentException: idade nao pode ser negativa: -4
	at LancamentoKt.lerIdade(lancamento.kt:4)
	at LancamentoKt.main(lancamento.kt:11)
	at LancamentoKt.main(lancamento.kt)
```

```notes
4 = "O `throw` sai de `lerIdade` aqui, e nada depois dele roda."
11 = "Nenhum `catch` em lugar algum, então o programa termina nesta chamada."
```

## causa.kt

```kotlin
class PedidoFalhou(message: String, cause: Throwable? = null) : Exception(message, cause)

fun salvar(id: Int) {
    throw IllegalStateException("disco cheio")
}

fun fazer(id: Int) {
    try {
        salvar(id)
    } catch (e: IllegalStateException) {
        throw PedidoFalhou("nao salvou o pedido $id", e)
    }
}

fun main() {
    try {
        fazer(7)
    } catch (e: PedidoFalhou) {
        println(e.message)
        println(e.cause?.message)
    }
}
```

```output
nao salvou o pedido 7
disco cheio
```

```notes
1 = "Uma exceção própria repassa a causa para `Exception`."
11 = "O erro novo guarda o antigo como segundo argumento."
20 = "A causa continua lá, um passo abaixo."
```

## incidente-pedido.log

{{quiz:c1-incident-1}}

# Sem exceções verificadas, e try como expressão

- O Kotlin nunca obriga a capturar nem a declarar uma exceção.
- `try` dá um valor, e `throw` também, com o tipo `Nothing`.
- Capture o tipo que você espera, não `Exception`.

## ideia.md

```md
# Sem exceções verificadas, e try como expressão
- O Kotlin não tem exceções verificadas: a função não declara o que lança, e ninguém que chama é obrigado a capturar.
- `try` é uma expressão. Seu valor é a última expressão do bloco `try`, ou do bloco `catch` que rodou.
- `throw` também é uma expressão, do tipo `Nothing`, então `valor ?: throw ...` é uma linha válida.
- Uma função declarada `: Nothing` nunca retorna, e o compilador sabe que o código depois dela não é alcançado.
- Vários `catch` são testados em ordem, então ponha o tipo estreito antes do largo.
- `catch (e: Exception)` pega também os seus próprios bugs, como um índice ruim, e os transforma numa resposta de aparência normal.
- Capture o tipo que você sabe tratar, e deixe o resto viajar.
- Veja a documentação do Kotlin, "Exceptions".
```

```notes
2 = "Nada na assinatura avisa quem chama."
3 = "O próprio `try` é o valor da linha."
4 = "Um `throw` cabe onde se espera um valor."
7 = "Um `catch` largo é um jeito de esconder um erro."
```

## expressoes.kt

```kotlin
fun falhar(mensagem: String): Nothing = throw IllegalStateException(mensagem)

fun main() {
    val a = try { "42".toInt() } catch (e: NumberFormatException) { 0 }
    val b = try { "4x2".toInt() } catch (e: NumberFormatException) { 0 }
    println(a + b)
    val portas = mapOf("http" to 80)
    val http: Int = portas["http"] ?: falhar("sem porta para http")
    println(http)
    val ftp: Int = portas["ftp"] ?: falhar("sem porta para ftp")
    println(ftp)
}
```

```output
42
80
Exception in thread "main" java.lang.IllegalStateException: sem porta para ftp
	at ExpressoesKt.falhar(expressoes.kt:1)
	at ExpressoesKt.main(expressoes.kt:10)
	at ExpressoesKt.main(expressoes.kt)
```

```notes
1 = "`Nothing` diz que esta função sempre lança."
5 = "O `catch` dá `0`, e o `try` continua com um valor."
10 = "A chave que falta faz `falhar` rodar, e o programa termina."
```

## sem_checked.kt

```kotlin
import java.io.File
import java.io.IOException

fun primeiraLinha(caminho: String): String = File(caminho).readLines().first()

fun main() {
    try {
        println(primeiraLinha("/nao/existe/arquivo.txt"))
    } catch (e: IOException) {
        println("nao leu: ${e::class.simpleName}")
    }
}
```

```output
nao leu: FileNotFoundException
```

```notes
4 = "Sem `throws`: ler pode falhar, e o compilador não pergunta."
9 = "Quem chama captura só porque escolheu."
```

## especifica.kt

```kotlin
val bruto = listOf("7", "x", "9")

fun largo(i: Int): Int =
    try { bruto[i].toInt() } catch (e: Exception) { -1 }

fun estreito(i: Int): Int =
    try { bruto[i].toInt() } catch (e: NumberFormatException) { -1 }

fun main() {
    println(largo(1))
    println(largo(5))
    println(estreito(1))
    try {
        println(estreito(5))
    } catch (e: IndexOutOfBoundsException) {
        println("um bug apareceu: ${e::class.simpleName}")
    }
}
```

```output
-1
-1
-1
um bug apareceu: ArrayIndexOutOfBoundsException
```

```notes
4 = "`Exception` pega um índice ruim tanto quanto um número ruim."
11 = "O índice 5 não existe, e mesmo assim isto imprime `-1`."
14 = "Com o `catch` estreito, o índice ruim não fica escondido."
```

## armadilha-captura.kt

{{quiz:c2-trap-1}}

# finally e use

- `finally` roda quando o `try` termina normalmente, por `return` ou por exceção.
- `use` fecha um `Closeable` quando o bloco termina.
- Um `close()` solto depois do trabalho é pulado quando o trabalho lança.

## ideia.md

```md
# finally e use
- `finally` roda depois do `try` e de qualquer `catch`, num fim normal, num `return` e numa exceção.
- Use-o para a limpeza que precisa acontecer: soltar, destravar, fechar.
- `use` serve para qualquer `Closeable`: `recurso.use { ... }` o fecha quando o bloco termina, por retorno ou por exceção.
- Um `close()` escrito depois do trabalho é pulado quando o trabalho lança, e o recurso vaza.
- Um arquivo aberto que vazou fica aberto até o processo acabar, e o sistema só tem alguns.
- Prefira `use` a um `try`/`finally` escrito à mão quando a coisa tem um `close()`.
- Veja a documentação do Kotlin, "Exceptions".
```

```notes
2 = "Uma limpeza que roda em todo caminho."
6 = "O vazamento fica quieto até o limite chegar."
```

## limpeza.kt

```kotlin
class Lampiao(val nome: String) : java.io.Closeable {
    init {
        println("$nome acesa")
    }

    override fun close() {
        println("$nome apagada")
    }
}

fun main() {
    try {
        println("trabalho")
        throw IllegalStateException("rajada")
    } catch (e: IllegalStateException) {
        println("capturou ${e.message}")
    } finally {
        println("finally roda")
    }
    Lampiao("varanda").use { println("dentro ${it.nome}") }
    try {
        Lampiao("porao").use { throw IllegalStateException("alcapao") }
    } catch (e: IllegalStateException) {
        println("depois: ${e.message}")
    }
}
```

```output
trabalho
capturou rajada
finally roda
varanda acesa
dentro varanda
varanda apagada
porao acesa
porao apagada
depois: alcapao
```

```notes
1 = "`Closeable` é o contrato em que `use` se apoia."
17 = "O `finally` roda depois do `catch`."
20 = "`use` apaga o lampião quando o bloco termina."
22 = "O bloco lança, e `use` ainda apaga o lampião antes."
```

## retorno.kt

```kotlin
fun escolher(itens: List<String>): String {
    try {
        return itens.first()
    } finally {
        println("limpeza")
    }
}

fun main() {
    println(escolher(listOf("corda")))
    try {
        escolher(emptyList())
    } catch (e: NoSuchElementException) {
        println("vazia: ${e.message}")
    }
}
```

```output
limpeza
corda
limpeza
vazia: List is empty.
```

```notes
3 = "O `return` está pronto, e o `finally` ainda roda antes."
12 = "A lista vazia lança, e o `finally` roda de novo na saída."
```

## incidente-arquivo.log

{{quiz:c3-incident-1}}

# require, check e error

- `require` e `requireNotNull` lançam `IllegalArgumentException`.
- `check` e `error` lançam `IllegalStateException`.
- Use `require` para o que quem chamou deu, e `check` para o que o objeto guarda.

## ideia.md

```md
# require, check e error
- `require(condicao) { mensagem }` lança `IllegalArgumentException` quando a condição é falsa. Use-o para os argumentos que quem chamou deu.
- `requireNotNull(valor) { mensagem }` faz o mesmo para `null`, e devolve o valor como não nulo.
- `check(condicao) { mensagem }` lança `IllegalStateException`. Use-o para o que o objeto guarda: um estado que deveria ser verdadeiro aqui.
- `error(mensagem)` lança `IllegalStateException` na hora, para um ramo que não deveria acontecer.
- Sem o bloco de mensagem, a mensagem é uma frase pronta, então escreva uma.
- Depois de `require(x != null)`, o compilador faz o smart cast de `x` para não nulo.
- O tipo da exceção diz a quem lê de quem é a culpa: de quem chamou, ou do próprio código.
- Veja a documentação do Kotlin, "Exceptions".
```

```notes
2 = "Um argumento ruim é culpa de quem chamou."
4 = "Um estado ruim é problema do próprio objeto."
7 = "Uma verificação que o compilador entende."
```

## precondicoes.kt

```kotlin
fun mostrar(passo: () -> Unit) {
    try {
        passo()
    } catch (e: RuntimeException) {
        println("${e::class.simpleName}: ${e.message}")
    }
}

fun main() {
    val vagas = 0
    val convidado: String? = null
    mostrar { require(vagas > 0) { "sem vagas" } }
    mostrar { require(vagas > 0) }
    mostrar { requireNotNull(convidado) }
    mostrar { check(vagas > 0) { "portao fechado" } }
    mostrar { error("portao emperrado") }
}
```

```output
IllegalArgumentException: sem vagas
IllegalArgumentException: Failed requirement.
IllegalArgumentException: Required value was null.
IllegalStateException: portao fechado
IllegalStateException: portao emperrado
```

```notes
12 = "Um problema de argumento, com a nossa mensagem."
13 = "Sem bloco de mensagem, sai uma frase pronta."
14 = "Um `null` onde se exigia um valor."
15 = "Um problema de estado tem outro tipo."
16 = "`error` é um `check` que sempre falha."
```

## valor_exigido.kt

```kotlin
fun saudar(nome: String?): String {
    val seguro = requireNotNull(nome) { "falta o nome" }
    return "ola " + seguro.uppercase()
}

fun gritar(nome: String?): String {
    require(nome != null) { "falta o nome" }
    return nome.uppercase()
}

fun main() {
    println(saudar("ana"))
    println(gritar("bo"))
    try {
        saudar(null)
    } catch (e: IllegalArgumentException) {
        println(e.message)
    }
}
```

```output
ola ANA
BO
falta o nome
```

```notes
2 = "O resultado de `requireNotNull` é uma `String`, não uma `String?`."
8 = "Depois do `require`, `nome` passa por smart cast para `String`."
15 = "Um `null` aqui acaba na exceção."
```

## incidente-ponte.log

{{quiz:c4-incident-1}}

# Extra: exceções ou valores de retorno

- Uma falha esperada, como entrada ruim de um usuário, cabe num valor de retorno.
- `toIntOrNull`, `getOrNull` e `firstOrNull` devolvem `null` em vez de lançar.
- Uma regra quebrada do código cabe numa exceção.

## ideia.md

```md
# Extra: exceções ou valores de retorno
- Algumas falhas são esperadas: um número digitado que não é número, uma chave que falta. Um valor de retorno diz isso sem um `try`.
- `toIntOrNull()`, `getOrNull(i)` e `firstOrNull { ... }` dão `null` quando não há nada a dar.
- `toInt()`, `lista[i]` e `first()` lançam. Use-os quando uma falha significaria um bug.
- Uma função cuja falha faz parte da resposta pode devolver um tipo anulável, e quem chama precisa olhar para ele.
- Uma regra quebrada, como um argumento que nunca foi permitido, é coisa de `require`.
- Entrada ruim é uma resposta a dar. Um bug é uma parada a fazer.
- Veja a documentação do Kotlin, "Exceptions".
```

```notes
6 = "Uma regra para o código cumprir, não um resultado a devolver."
7 = "Os dois tipos de falha ganham duas ferramentas."
```

## esperado.kt

```kotlin
fun main() {
    println("42".toIntOrNull())
    println("4x".toIntOrNull())
    val ids = listOf(4, 8)
    println(ids.getOrNull(1))
    println(ids.getOrNull(7))
    println(mapOf("a" to 1)["b"])
    println(ids.firstOrNull { it > 10 })
    println("3.5".toDoubleOrNull() ?: 0.0)
}
```

```output
42
null
8
null
null
null
3.5
```

```notes
3 = "Nenhuma exceção: a falha é o `null`."
6 = "O índice 7 está fora da faixa, e `null` é a resposta."
9 = "`?:` dá um padrão para o caso que falta."
```

## escolha.kt

```kotlin
fun lerNivel(texto: String): Int? {
    val n = texto.toIntOrNull() ?: return null
    return if (n in 1..9) n else null
}

fun nomeDoNivel(nivel: Int): String {
    require(nivel in 1..9) { "nivel fora da faixa: $nivel" }
    return "N$nivel"
}

fun main() {
    for (entrada in listOf("3", "x", "12")) {
        val nivel = lerNivel(entrada)
        println(if (nivel == null) "entrada ruim: $entrada" else nomeDoNivel(nivel))
    }
    println(nomeDoNivel(0))
}
```

```output
N3
entrada ruim: x
entrada ruim: 12
Exception in thread "main" java.lang.IllegalArgumentException: nivel fora da faixa: 0
	at EscolhaKt.nomeDoNivel(escolha.kt:7)
	at EscolhaKt.main(escolha.kt:16)
	at EscolhaKt.main(escolha.kt)
```

```notes
1 = "Texto digitado pode estar errado, então a função responde `null`."
7 = "Um nível que nunca deveria chegar aqui é um bug, então lança."
16 = "O próprio código quebra a sua regra, e o programa para."
```
