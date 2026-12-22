+++
title = "Result e runCatching"
npc = "Mestra Luma Resgate"
hello = [
  "Bem-vindo ao posto de resgate. Aqui uma falha não é surpresa: é um valor que espera na mesa até alguém lê-lo.",
  "Um bloco try pega a queda. Um Result guarda a queda numa caixa, para você carregá-la, olhá-la e decidir o que fazer. Deixe-me mostrar a caixa.",
]
after = "Bom. Pegue na borda, guarde o motivo e nunca esconda uma falha atrás de um número que parece normal."

[techniques.run-catching-only-at-the-edge]
name = "`runCatching` só na borda"
desc = "Envolva uma chamada em `runCatching` onde a falha vira uma decisão: um padrão, uma mensagem, uma nova tentativa. No fundo do código, deixe a exceção viajar, para ela não virar um valor que ninguém lê."

[techniques.rethrow-cancellation-after-catching]
name = "Relançar o cancelamento depois de pegar"
desc = "`runCatching` pega todo `Throwable`, e `CancellationException` é um deles. Quando um bloco pode ser cancelado, confira isso depois do catch e lance de novo."

[techniques.nullable-return-for-one-reason]
name = "Retorno anulável para um só motivo de falha"
desc = "Quando há uma única forma de errar, como em `toIntOrNull`, devolva `null`. Use `Result` quando quem chama precisa saber o porquê, e um padrão simples só quando a falha também é registrada no log."
+++

# Result, runCatching e getOrNull

- Um `Result<T>` guarda um valor ou uma exceção, e `runCatching` monta um a partir de um bloco.
- `isSuccess`, `getOrNull` e `exceptionOrNull` perguntam o que há dentro.
- `getOrThrow` lança de novo a exceção guardada.

## ideia.md

```md
# Result, runCatching e getOrNull
- Um `Result<T>` guarda ou um valor ou uma exceção, nunca os dois.
- `runCatching { ... }` roda o bloco. Se ele retorna, você recebe `Success(valor)`. Se ele lança, você recebe `Failure(exceção)`.
- `isSuccess` e `isFailure` dizem qual dos dois é.
- `getOrNull()` dá o valor, ou `null` numa falha. `exceptionOrNull()` dá a exceção, ou `null` num sucesso.
- `getOrThrow()` dá o valor, ou lança de novo a exceção guardada, com a causa e o rastro originais.
- Imprimir um `Result` mostra `Success(...)` ou `Failure(...)`, então uma falha é fácil de ver num log.
- Compare com o Rust do Lambdaria: o `AtlasError` em `crates/content/src/error.rs` implementa `From<serde_json::Error>`, e assim o `?` transforma uma falha de biblioteca no erro dele. Kotlin não tem `?`: você lê um `Result` com as chamadas acima.
- Veja a documentação do Kotlin, "Exceptions", e a página da API de `kotlin.Result`.
```

```notes
3 = "`runCatching` transforma um lançamento em `Failure`."
5 = "`getOrNull()` esconde o motivo, então use com cuidado."
6 = "`getOrThrow()` lança a mesma exceção de novo."
```

## leituras.kt

```kotlin
fun lerNivel(texto: String): Int = texto.trim().toInt()

fun main() {
    val bom = runCatching { lerNivel(" 42 ") }
    val ruim = runCatching { lerNivel("alto") }
    println(bom)
    println(ruim)
    println(bom.isSuccess)
    println(ruim.isFailure)
    println(bom.getOrNull())
    println(ruim.getOrNull())
    println(ruim.exceptionOrNull()?.message)
}
```

```output
Success(42)
Failure(java.lang.NumberFormatException: For input string: "alto")
true
true
42
null
For input string: "alto"
```

```notes
4 = "O bloco retorna, então isto é um `Success`."
5 = "`toInt` lança aqui, então isto é um `Failure`."
6 = "Um `Result` imprime o estado e o que guarda."
11 = "Uma falha não tem valor, então `getOrNull` dá `null`."
12 = "A exceção continua disponível, com a mensagem."
```

## desembrulhar_falha.kt

```kotlin
fun main() {
    val nivel = runCatching { "alto".toInt() }
    println("conferido: ${nivel.isFailure}")
    println(nivel.getOrThrow())
}
```

```output
conferido: true
Exception in thread "main" java.lang.NumberFormatException: For input string: "alto"
	at java.base/java.lang.NumberFormatException.forInputString(NumberFormatException.java:67)
	at java.base/java.lang.Integer.parseInt(Integer.java:565)
	at java.base/java.lang.Integer.parseInt(Integer.java:662)
	at Desembrulhar_falhaKt.main(desembrulhar_falha.kt:2)
	at Desembrulhar_falhaKt.main(desembrulhar_falha.kt)
```

```notes
2 = "`toInt` lança aqui, e o rastro vai apontar para esta linha."
4 = "`getOrThrow` lança a exceção guardada de novo."
```

# getOrElse, map, recover e fold

- `getOrElse` e `getOrDefault` dão um valor quando o resultado falhou.
- `map` muda um sucesso e `recover` salva uma falha.
- `fold` transforma qualquer um dos lados numa resposta só.

## ideia.md

```md
# getOrElse, map, recover e fold
- `getOrDefault(x)` dá `x` numa falha. `getOrElse { ... }` roda um lambda numa falha, e ele recebe a exceção.
- `map { ... }` muda o valor de um sucesso. Uma falha passa sem ser tocada.
- `recover { ... }` é o oposto: muda uma falha num sucesso e deixa um sucesso em paz.
- `fold(onSuccess, onFailure)` recebe os dois lados e dá uma resposta só, então todos os casos são tratados num lugar.
- O lambda do `map` não é protegido. Se ele lança, a exceção sai da cadeia. Use `mapCatching` quando esse passo pode lançar.
- Um padrão é uma decisão. Tome-a onde você sabe qual é um bom padrão, e registre no log a falha que o causou.
- Veja a documentação do Kotlin, "Exceptions", e a página da API de `kotlin.Result`.
```

```notes
2 = "`getOrElse` recebe a exceção, `getOrDefault` não."
4 = "`recover` transforma uma falha num valor."
6 = "`map` não é protegido, mas `mapCatching` é."
7 = "Um padrão esconde a falha, então registre no log."
```

```panel
kind = "table"
title = "O que um Result devolve"
header = ["Chamada", "Num sucesso", "Numa falha"]
rows = [
  ["`getOrNull()`", "o valor", "`null`"],
  ["`getOrDefault(x)`", "o valor", "`x`"],
  ["`getOrElse { ... }`", "o valor", "a resposta do lambda"],
  ["`map { ... }`", "um novo sucesso", "a mesma falha"],
  ["`recover { ... }`", "o mesmo sucesso", "um novo sucesso"],
]
```

## portas.kt

```kotlin
fun lerPorta(texto: String): Result<Int> = runCatching { texto.trim().toInt() }

fun main() {
    val certa = lerPorta("8080")
    val errada = lerPorta("oitenta")
    println(certa.map { it + 1 })
    println(errada.map { it + 1 })
    println(errada.getOrDefault(80))
    println(errada.getOrElse { 8000 })
    println(errada.recover { 80 })
    println(certa.fold(onSuccess = { "porta $it" }, onFailure = { "invalida" }))
    println(errada.fold(onSuccess = { "porta $it" }, onFailure = { "invalida: ${it.message}" }))
}
```

```output
Success(8081)
Failure(java.lang.NumberFormatException: For input string: "oitenta")
80
8000
Success(80)
porta 8080
invalida: For input string: "oitenta"
```

```notes
1 = "Uma função pode entregar o `Result` a quem chama."
6 = "`map` muda o sucesso."
7 = "Uma falha atravessa o `map` sem ser tocada."
8 = "`getOrDefault` dá um valor simples."
10 = "`recover` dá um `Success` de novo."
12 = "`fold` trata os dois lados e dá um texto só."
```

## cadeia.kt

```kotlin
fun main() {
    val porta = runCatching { "8080".toInt() }
    val deslocada = porta.mapCatching { 100 / (it - 8080) }
    println(deslocada)
    try {
        porta.map { 100 / (it - 8080) }
    } catch (e: ArithmeticException) {
        println("map nao pegou: ${e.message}")
    }
    println(deslocada.recover { -1 })
}
```

```output
Failure(java.lang.ArithmeticException: / by zero)
map nao pegou: / by zero
Success(-1)
```

```notes
3 = "`mapCatching` guarda o erro da divisão."
6 = "`map` deixa o mesmo erro sair da cadeia."
10 = "`recover` salva a falha guardada."
```

## incidente-padrao.log

{{quiz:c2-incident-1}}

# O que o runCatching também pega

- `runCatching` pega todo `Throwable`, não só `Exception`.
- Isso inclui `CancellationException` e um `Error`.
- Para o cancelamento continuar valendo, lance-o de novo depois do catch.

## ideia.md

```md
# O que o runCatching também pega
- `runCatching` pega todo `Throwable`: uma `Exception`, mas também um `Error` como `AssertionError` ou `StackOverflowError`.
- `CancellationException` também é um `Throwable`. Em código de corrotinas, é assim que um job cancelado fica sabendo que deve parar.
- Um `runCatching` em volta de uma chamada que pode ser cancelada transforma o cancelamento num `Failure`. Se ninguém lança de novo, o trabalho continua quando deveria ter parado.
- Depois do catch, procure por ela e lance de novo: `onFailure { if (it is CancellationException) throw it }`.
- Por isso `runCatching` serve na borda de um programa, onde a falha vira uma decisão, e não em volta de cada chamada.
- A classe fica em `kotlin.coroutines.cancellation`, então um exemplo simples pode lançá-la à mão, sem tempo no meio.
- Veja a documentação do Kotlin, "Exceptions", e "Cancellation and timeouts".
```

```notes
2 = "Um `Error` também é pego."
4 = "Um cancelamento engolido deixa o trabalho continuar."
5 = "Procure por ele e lance de novo."
```

## tudo.kt

```kotlin
import kotlin.coroutines.cancellation.CancellationException

fun parada(): Int = throw CancellationException("job parado")
fun quebrada(): Int = throw AssertionError("invariante ruim")

fun main() {
    val primeira = runCatching { parada() }
    val segunda = runCatching { quebrada() }
    println(primeira.exceptionOrNull() is CancellationException)
    println(segunda.exceptionOrNull() is Error)
    println(segunda.exceptionOrNull()?.message)
    println(primeira.isFailure && segunda.isFailure)
}
```

```output
true
true
invariante ruim
true
```

```notes
7 = "Um cancelamento é pego como qualquer outro lançamento."
8 = "Um `Error` também é pego."
9 = "O cancelamento agora é um valor comum."
```

## relanca.kt

```kotlin
import kotlin.coroutines.cancellation.CancellationException

fun <T> pegando(bloco: () -> T): Result<T> =
    runCatching(bloco).onFailure { if (it is CancellationException) throw it }

fun main() {
    println(pegando { "7".toInt() })
    println(pegando { "x".toInt() }.isFailure)
    try {
        pegando<Int> { throw CancellationException("job parado") }
    } catch (e: CancellationException) {
        println("o cancelamento passou: ${e.message}")
    }
}
```

```output
Success(7)
true
o cancelamento passou: job parado
```

```notes
4 = "Depois do catch, um cancelamento é lançado de novo."
8 = "As outras falhas continuam como um `Result`."
10 = "Um cancelamento sai de `pegando`."
```

## incidente-parada.log

{{quiz:c3-incident-1}}

## armadilha-suspend.kt

{{quiz:c3-trap-1}}

# Retornos anuláveis, a escolha mais leve

- `toIntOrNull` e `getOrNull` dão `null` em vez de uma exceção.
- Quando há uma só forma de errar, `null` basta.
- Quando o motivo importa, devolva um `Result`.

## ideia.md

```md
# Retornos anuláveis, a escolha mais leve
- `toIntOrNull()` dá o número, ou `null` quando o texto não é um número. Sem exceção, sem `try` e sem `Result`.
- A biblioteca padrão tem muitas chamadas assim: `toDoubleOrNull`, `getOrNull`, `firstOrNull` e `singleOrNull`.
- `?:` transforma o `null` num padrão, e `mapNotNull` tira os erros de uma lista.
- Um retorno anulável é a escolha mais leve quando há uma só forma de errar e quem chama não liga para o porquê.
- Quando duas causas são possíveis, `null` não as distingue. Um `Result` guarda a exceção, e com ela a mensagem.
- Dentro do seu código, um erro esperado, como a entrada de um usuário, combina com `null`. Um estado quebrado é um bug e merece uma exceção.
- Veja a documentação do Kotlin, "Null safety", e a página da API de `kotlin.Result`.
```

```notes
6 = "`null` não distingue duas causas."
7 = "Um estado quebrado é um bug, então lance."
```

## leve.kt

```kotlin
fun main() {
    println("42".toIntOrNull())
    println("4x".toIntOrNull())
    println("2.5".toDoubleOrNull())
    val ids = listOf("7", "x", "9")
    println(ids.mapNotNull { it.toIntOrNull() })
    val porta = "abc".toIntOrNull() ?: 8080
    println(porta)
    println(ids.getOrNull(5))
    println(emptyList<Int>().firstOrNull())
}
```

```output
42
null
2.5
[7, 9]
8080
null
null
```

```notes
3 = "Um texto que não é número dá `null`, não um lançamento."
6 = "`mapNotNull` tira os erros."
7 = "`?:` dá um padrão."
9 = "Um índice fora da lista dá `null` com `getOrNull`."
```

## motivo.kt

```kotlin
fun idadeOuNull(texto: String): Int? = texto.toIntOrNull()?.takeIf { it in 0..130 }

fun idadeResult(texto: String): Result<Int> = runCatching {
    val idade = texto.toInt()
    require(idade in 0..130) { "idade fora da faixa: $idade" }
    idade
}

fun main() {
    println(idadeOuNull("200"))
    println(idadeOuNull("abc"))
    println(idadeResult("200").exceptionOrNull()?.message)
    println(idadeResult("abc").exceptionOrNull()?.message)
}
```

```output
null
null
idade fora da faixa: 200
For input string: "abc"
```

```notes
1 = "Os dois erros dão o mesmo `null`."
5 = "`require` lança, e `runCatching` guarda."
11 = "Duas causas, um só `null`."
13 = "O `Result` guarda a causa de cada erro."
```

## incidente-assentos.log

{{quiz:c4-incident-1}}

# Extra: por que Result não é um tipo de erro para APIs públicas

- Um `Result` tem um só lado de erro, e ele é sempre um `Throwable`.
- Quem chama não vê pelo tipo quais falhas podem acontecer.
- Um tipo selado lista os casos, e o `when` confere todos.

## ideia.md

```md
# Extra: por que Result não é um tipo de erro para APIs públicas
- O lado de erro de um `Result` é sempre um `Throwable`. O tipo dele não diz se a falha é um valor inválido ou um saldo que falta.
- Para distinguir as causas, quem chama testa classes com `is`, e o `when` precisa de um `else`. O compilador não avisa que falta um caso.
- `runCatching` também pega bugs e cancelamento, então um `Failure` pode ser um erro esperado ou um engano, e o tipo não diz qual.
- Um tipo selado lista cada falha esperada. Um `when` sobre ele não precisa de `else`, e um caso novo quebra quem o esqueceu.
- Guarde o `Result` para dentro de uma função ou para uma borda, como um `runCatching` num handler. Dê a uma API pública um tipo que nomeia as falhas.
- O próximo mestre constrói esses tipos.
- Veja a documentação do Kotlin, "Sealed classes and interfaces".
```

```notes
3 = "Com `Result`, o `when` precisa de um `else`."
5 = "Um tipo selado não precisa de `else`, e o compilador pega um caso novo."
```

## fraco.kt

```kotlin
sealed interface Debito {
    data class Feito(val sobra: Int) : Debito
    data object SemSaldo : Debito
    data object ValorRuim : Debito
}

fun debitar(saldo: Int, valor: Int): Debito = when {
    valor <= 0 -> Debito.ValorRuim
    valor > saldo -> Debito.SemSaldo
    else -> Debito.Feito(saldo - valor)
}

fun debitarResult(saldo: Int, valor: Int): Result<Int> = runCatching {
    require(valor > 0) { "valor deve ser positivo" }
    check(valor <= saldo) { "dinheiro insuficiente" }
    saldo - valor
}

fun main() {
    val texto = when (val d = debitar(50, 80)) {
        is Debito.Feito -> "sobra ${d.sobra}"
        Debito.SemSaldo -> "sem saldo"
        Debito.ValorRuim -> "valor ruim"
    }
    println(texto)
    val erro = debitarResult(50, 80).exceptionOrNull()
    println(erro)
    val rotulo = when (erro) {
        is IllegalArgumentException -> "valor ruim"
        is IllegalStateException -> "sem saldo"
        else -> "desconhecido"
    }
    println(rotulo)
}
```

```output
sem saldo
java.lang.IllegalStateException: dinheiro insuficiente
sem saldo
```

```notes
1 = "Um tipo selado nomeia cada forma de falhar."
13 = "A versão com `Result` guarda qualquer `Throwable`."
20 = "Sem `else`: o compilador confere todos os casos."
31 = "A versão com `Result` precisa de um `else`."
```
