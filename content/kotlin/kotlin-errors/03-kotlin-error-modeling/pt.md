+++
title = "Modelando erros"
npc = "Mestra Odile Fenn"
hello = [
  "Bem-vindo ao balcão de reclamações. Nem toda reclamação é igual, e um bom balcão sabe quais responder e quais escalar.",
  "Vamos dar a cada falha a sua forma, separar um bug de uma recusa esperada e levar o motivo até o log.",
]
after = "Bom. Falha esperada é valor, bug é throw, e a causa viaja junto com o erro."

[techniques.sealed-type-for-expected-failures]
name = "Um tipo sealed para falhas esperadas"
desc = "Quando a falha faz parte da história normal, como esgotado ou não encontrado, devolva um tipo sealed cujos casos dizem o que aconteceu. Quem chama precisa tratar todos os casos, e o compilador confere."

[techniques.keep-the-cause-when-you-wrap]
name = "Guarde a causa ao embrulhar"
desc = "Ao transformar uma exceção em outra, passe a original como `cause`. O log mostra então a cadeia inteira. Na fronteira, mande a quem chama uma mensagem segura e guarde os detalhes para o log."

[techniques.bugs-throw-failures-return]
name = "Bug lança, falha esperada devolve"
desc = "Um erro de quem chama, como um valor negativo, é bug: `require` lança e ninguém tenta se recuperar. Uma recusa que o usuário pode causar, como falta de saldo, volta como valor."
+++

# Um tipo de resultado sealed

- Uma operação que pode falhar de modos conhecidos pode devolver um tipo sealed.
- Cada caso diz o que aconteceu e carrega os próprios dados.
- O `when` sobre o resultado precisa cobrir todos os casos.

## ideia.md

```md
# Um tipo de resultado sealed
- Uma reserva pode terminar de três modos: ingressos, esgotado ou espetáculo desconhecido. O tipo da função deve dizer isso.
- `sealed interface Reserva` lista os casos. `Reservada` carrega um código, `Esgotado` diz quantos lugares restam e `Desconhecido` não precisa de dado.
- A função devolve uma `Reserva`. Ela não lança exceção para algo que acontece todo dia.
- Quem lê o resultado com `when` precisa cobrir todos os casos, ou o código não compila.
- Um caso novo, digamos `Fechado`, quebra todo `when` que o ignora. O compilador lista os lugares a atualizar.
- Um `null` sozinho não diz por que falhou. Um caso diz.
- Veja a documentação do Kotlin, "Sealed classes and interfaces".
```

```notes
3 = "`Esgotado` carrega o que quem chama precisa para explicar a recusa."
4 = "O tipo de retorno lista todos os modos de a chamada terminar."
6 = "Sem `else`, um caso novo é erro de compilação aqui."
```

## reserva.kt

```kotlin
sealed interface Reserva
data class Reservada(val codigo: String, val lugares: Int) : Reserva
data class Esgotado(val restam: Int) : Reserva
data object Desconhecido : Reserva

class Bilheteria(private val livres: MutableMap<String, Int>) {
    fun reservar(espetaculo: String, lugares: Int): Reserva {
        val restam = livres[espetaculo] ?: return Desconhecido
        if (lugares > restam) return Esgotado(restam)
        livres[espetaculo] = restam - lugares
        return Reservada("$espetaculo-$lugares", lugares)
    }
}

fun descrever(resultado: Reserva): String = when (resultado) {
    is Reservada -> "ingresso ${resultado.codigo} para ${resultado.lugares}"
    is Esgotado -> "restam so ${resultado.restam}"
    Desconhecido -> "espetaculo inexistente"
}

fun main() {
    val bilheteria = Bilheteria(mutableMapOf("lanternas" to 4))
    println(descrever(bilheteria.reservar("lanternas", 3)))
    println(descrever(bilheteria.reservar("lanternas", 3)))
    println(descrever(bilheteria.reservar("fantoches", 1)))
}
```

```output
ingresso lanternas-3 para 3
restam so 1
espetaculo inexistente
```

```notes
1 = "Os três modos de uma reserva terminar."
7 = "O tipo de retorno promete uma `Reserva`, nunca uma exceção."
8 = "Retorno antecipado: espetáculo desconhecido é um caso, não uma queda."
15 = "Sem `else`: os três casos estão listados."
```

## incidente-pedidos.log

{{quiz:c1-incident-1}}

# Erros de domínio e bugs

- Erro de domínio é algo que o usuário pode causar: sem lugares, sem saldo.
- Bug é algo que quem chama errou: um valor negativo.
- Erro de domínio devolve. Bug lança.

## ideia.md

```md
# Erros de domínio e bugs
- Pergunte quem pode consertar. Se o usuário pode causar jogando normalmente, é erro de domínio. Devolva como um caso.
- Se só um erro de programador pode causar, é bug. Lance, e deixe aparecer.
- `require(valor > 0) { "..." }` confere um argumento e lança `IllegalArgumentException` com aquela mensagem. Seu par `check` é para o estado do objeto e lança `IllegalStateException`.
- Devolver um caso para um bug o esconde: o programa segue com um valor errado, e ninguém vê o erro.
- Lançar para um erro de domínio obriga todo chamador a conhecer um `catch` que o tipo não mostra.
- Uma boa função tem os dois: `require` no topo para bugs, e um resultado sealed para o que pode mesmo acontecer.
- Veja a documentação do Kotlin, "Exceptions".
```

```notes
2 = "O teste é quem pode causar, não o quão grave parece."
3 = "Um bug lançado é um bug visto."
4 = "`require` é para argumentos, e lança diante de um ruim."
```

```panel
kind = "table"
title = "Devolver ou lançar"
header = ["Situação", "Como termina"]
rows = [
  ["O usuário pede mais que o permitido", "devolve um caso"],
  ["Quem chama passa um argumento impossível", "`require` lança"],
  ["Algo que já foi feito", "devolve um caso"],
]
```

## defeitos.kt

```kotlin
sealed interface Estorno
data class Estornado(val valor: Int) : Estorno
data object JaEstornado : Estorno
data class AcimaDoLimite(val limite: Int) : Estorno

class Livro(private val pago: Int) {
    private var estornado = false

    fun estornar(valor: Int): Estorno {
        require(valor > 0) { "valor deve ser positivo, veio $valor" }
        if (estornado) return JaEstornado
        if (valor > pago) return AcimaDoLimite(pago)
        estornado = true
        return Estornado(valor)
    }
}

fun main() {
    val livro = Livro(50)
    println(livro.estornar(20))
    println(livro.estornar(20))
    val outro = Livro(50)
    println(outro.estornar(80))
    try {
        outro.estornar(-5)
    } catch (e: IllegalArgumentException) {
        println("bug: ${e.message}")
    }
}
```

```output
Estornado(valor=20)
JaEstornado
AcimaDoLimite(limite=50)
bug: valor deve ser positivo, veio -5
```

```notes
10 = "Um valor negativo é erro de quem chama: lança."
11 = "Um segundo estorno pode acontecer no uso real: devolve."
12 = "Pedir demais também é um caso normal."
26 = "O catch aqui só mostra a mensagem. Um programa real deixaria aparecer."
```

## incidente-lotado.log

{{quiz:c2-incident-1}}

# Mapeando erros numa fronteira

- Na borda do programa, um erro vira um status e uma mensagem.
- A mensagem é para quem chama e precisa ser segura.
- A causa fica na exceção, para o log.

## ideia.md

```md
# Mapeando erros numa fronteira
- Na fronteira, como um handler HTTP, cada caso sealed vira um status e uma mensagem.
- `paraResposta` transforma `Invalido` em 400 e `Ausente` em 404 com um `when` sem `else`.
- Ao embrulhar uma exceção, passe a original: `ErroDeLoja(mensagem, e)`. Essa é a `cause`.
- Sem a causa, o log mostra só a mensagem nova.
- Percorra a cadeia com `generateSequence(e) { it.cause }`, ou leia `e.cause` direto.
- A resposta ao cliente diz pouco. O log guarda tudo.
- Uma mensagem com senha, token ou caminho vaza isso para quem ler a resposta.
- Veja a documentação do Kotlin, "Exceptions".
```

```notes
3 = "Um status e uma mensagem segura para cada caso."
4 = "O `e` entra como a causa."
7 = "O cliente lê uma mensagem curta, o log lê a cadeia."
8 = "Um segredo numa mensagem vai para todo leitor."
```

## fronteira.kt

```kotlin
sealed interface Falha
data class Invalido(val campo: String) : Falha
data class Ausente(val id: Int) : Falha

class ErroDeLoja(mensagem: String, causa: Throwable) : Exception(mensagem, causa)

data class Resposta(val status: Int, val mensagem: String)

fun paraResposta(falha: Falha): Resposta = when (falha) {
    is Invalido -> Resposta(400, "${falha.campo} invalido")
    is Ausente -> Resposta(404, "item ${falha.id} nao encontrado")
}

fun lerQtd(texto: String): Int =
    try {
        texto.trim().toInt()
    } catch (e: NumberFormatException) {
        throw ErroDeLoja("nao deu para ler a quantidade", e)
    }

fun cadeia(e: Throwable): String =
    generateSequence(e) { it.cause }.joinToString(" <- ") { it.javaClass.simpleName }

fun tratar(texto: String): Resposta =
    try {
        Resposta(200, "qtd ${lerQtd(texto)}")
    } catch (e: ErroDeLoja) {
        println("log: ${e.message}, ${cadeia(e)}")
        Resposta(500, "nao deu para ler o pedido")
    }

fun main() {
    println(paraResposta(Invalido("quantidade")))
    println(paraResposta(Ausente(7)))
    println(tratar("12"))
    println(tratar("12x"))
}
```

```output
Resposta(status=400, mensagem=quantidade invalido)
Resposta(status=404, mensagem=item 7 nao encontrado)
Resposta(status=200, mensagem=qtd 12)
log: nao deu para ler a quantidade, ErroDeLoja <- NumberFormatException
Resposta(status=500, mensagem=nao deu para ler o pedido)
```

```notes
9 = "Cada caso sealed vira um status."
18 = "A `NumberFormatException` é a `cause` da nova."
22 = "A cadeia vai da exceção mais nova à mais antiga."
28 = "O log recebe a cadeia."
29 = "O cliente recebe uma mensagem sem detalhe."
```

## incidente-causa.log

{{quiz:c3-incident-1}}

## armadilha-vazamento.kt

{{quiz:c3-trap-1}}

# Throws para Java e documentar falhas

- Kotlin não tem exceções verificadas, mas quem chama de Java tem.
- `@Throws` põe a exceção na assinatura do método.
- Um comentário de documentação diz a todos os outros o que pode falhar.

## ideia.md

```md
# @Throws e documentar falhas
- Uma função Kotlin que lança `IOException` não diz isso no bytecode. Um `catch (IOException e)` em Java em volta dela é recusado, porque o compilador não vê nada para pegar.
- `@Throws(IOException::class)` põe a cláusula `throws` no método compilado. Quem chama de Kotlin não é obrigado a tratar.
- O Java lê isso por reflexão também: `exceptionTypes` lista as exceções declaradas, e fica vazia sem a anotação.
- Use em funções que código Java vai chamar e que podem lançar uma exceção verificada.
- A assinatura não mostra toda falha, então escreva. No KDoc, `@throws IOException quando ...`, e no texto, quais casos um resultado sealed pode devolver.
- Quem lê deve achar as falhas na documentação, sem ler o corpo.
- Veja a documentação do Kotlin, "Calling Kotlin from Java".
```

```notes
3 = "A anotação muda o método compilado, não quem chama de Kotlin."
4 = "A chamada de reflexão mostra o que um chamador Java enxerga."
```

## lanca.kt

```kotlin
import java.io.IOException

class Portao {
    /**
     * Abre o portao.
     * @throws IOException quando a trava nao responde.
     */
    @Throws(IOException::class)
    fun abrir(senha: String): String {
        if (senha != "coruja") throw IOException("a trava nao respondeu")
        return "aberto"
    }

    fun fechar(): String = "fechado"
}

fun main() {
    val portao = Portao::class.java
    println(portao.getMethod("abrir", String::class.java).exceptionTypes.map { it.simpleName })
    println(portao.getMethod("fechar").exceptionTypes.size)
    println(Portao().abrir("coruja"))
}
```

```output
[IOException]
0
aberto
```

```notes
6 = "A documentação diz quando falha, em palavras."
8 = "`@Throws` vem logo antes da função."
19 = "Um chamador Java enxerga a `IOException` aqui."
20 = "Sem anotação, nenhuma exceção declarada."
```

# Extra: juntando erros de validação

- Parar no primeiro erro faz o usuário consertar uma coisa por tentativa.
- Uma validação pode juntar todos os problemas e devolvê-los de uma vez.
- O resultado é `Valido` com o valor ou `Invalido` com a lista.

## ideia.md

```md
# Extra: juntando erros de validação
- Um formulário com três campos ruins deve responder com três problemas, não um.
- Um `Checagem<T>` sealed tem `Valido(valor)` e `Invalido(problemas)`. A lista pode ter muitas entradas.
- A função mantém uma `mutableListOf<String>()`, soma um problema por regra que falhou e decide no fim.
- Não dê `return` no primeiro problema e não lance: o usuário causou, e quer a lista inteira.
- Com a lista vazia e o valor lido, monte o objeto. Ler com `toIntOrNull` dá `null` em vez de exceção.
- Compare `load_tree`, que junta um `Vec<ContentError>` em vez de parar no primeiro, em `crates/content/src/lesson.rs` e `crates/content/src/error.rs`.
- Veja a documentação do Kotlin, "Sealed classes and interfaces".
```

```notes
4 = "Toda regra que falha soma à lista, e nenhuma para a função."
5 = "Um retorno antecipado ou um throw esconderia os outros problemas."
```

## validacao.kt

```kotlin
sealed interface Checagem<out T>
data class Valido<T>(val valor: T) : Checagem<T>
data class Invalido(val problemas: List<String>) : Checagem<Nothing>

data class Cadastro(val nome: String, val idade: Int)

fun validar(nome: String, idadeTexto: String): Checagem<Cadastro> {
    val problemas = mutableListOf<String>()
    if (nome.isBlank()) problemas += "nome vazio"
    val idade = idadeTexto.toIntOrNull()
    if (idade == null) problemas += "idade nao e numero"
    else if (idade < 13) problemas += "idade minima 13"
    if (problemas.isNotEmpty() || idade == null) return Invalido(problemas)
    return Valido(Cadastro(nome, idade))
}

fun main() {
    println(validar("Ana", "20"))
    println(validar("", "x"))
    println(validar("Bo", "9"))
}
```

```output
Valido(valor=Cadastro(nome=Ana, idade=20))
Invalido(problemas=[nome vazio, idade nao e numero])
Invalido(problemas=[idade minima 13])
```

```notes
1 = "`out T` faz `Invalido` caber em qualquer `Checagem<T>`."
8 = "Uma lista para todos os problemas."
13 = "So agora retorna, com tudo o que achou."
14 = "`idade` é um `Int` aqui, porque o caso `null` já retornou."
```
