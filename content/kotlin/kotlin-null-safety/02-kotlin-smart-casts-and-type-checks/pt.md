+++
title = "Smart casts e checagem de tipos"
npc = "Mestre Cássio Verifica"
hello = [
  "Bem-vindo. Um valor de tipo geral é uma caixa fechada, e o compilador quer uma prova antes de você abri-la.",
  "Vamos ver como uma checagem vira essa prova, quando o compilador a recusa e quanto custa um cast quando você erra o palpite.",
]
after = "Bom. Cheque primeiro, converta com jeito e deixe o ramo impossível terminar a função."

[techniques.smart-cast-needs-a-stable-value]
name = "Um smart cast pede um valor estável"
desc = "O compilador confia numa checagem `is` só onde nada pode mudar o valor no meio. Copie uma propriedade `var`, ou com getter, para um `val` local, e cheque e use a cópia."

[techniques.safe-cast-instead-of-failing-cast]
name = "`as?` em vez de um cast que falha"
desc = "Um valor que você não construiu, como um payload lido de fora, pode ter qualquer tipo. Use `as?` e trate o caso que falta, porque `as` lança uma `ClassCastException` na primeira surpresa."

[techniques.nothing-ends-the-branch]
name = "`Nothing` termina o ramo"
desc = "Termine o ramo ruim com `?: return`, `?: throw` ou `error(...)`. O compilador sabe que nada roda depois de um `Nothing`, então o ramo bom mantém um tipo limpo."
+++

# Is e smart casts

- `is` pergunta se um valor tem um tipo, e `!is` pergunta o contrário.
- Dentro da checagem, o compilador trata o valor como esse tipo: um smart cast.
- Funciona em `if`, em `when` e à direita de `&&`.

## ideia.md

```md
# Is e smart casts
- Um parâmetro do tipo `Any` pode guardar qualquer valor. Para usá-lo como `String`, cheque primeiro: `sinal is String`.
- Dentro de `if (sinal is String)`, `sinal.length` compila. O compilador lembra da checagem: isso é um smart cast.
- Também vale à direita de `&&`: `sinal is String && sinal.isNotEmpty()`.
- `when (sinal)` aceita `is Int` e `is Boolean` como ramos, e cada ramo enxerga o tipo mais estreito.
- `!is` é o contrário. Depois de `if (item !is String) return`, o resto da função enxerga uma `String`.
- A checagem muda o que o compilador acredita. Ela não converte nada, e o valor é o mesmo objeto.
- Veja a documentação do Kotlin, "Type checks and casts".
```

```notes
3 = "A checagem prova o tipo, então `sinal.length` não pede cast."
5 = "Cada ramo enxerga o tipo mais estreito."
6 = "Uma saída antecipada faz o resto da função ser uma `String`."
```

```panel
kind = "table"
title = "Checagens de tipo"
header = ["Escrito como", "Significa"]
rows = [
  ["`x is T`", "verdadeiro quando `x` tem o tipo `T`"],
  ["`x !is T`", "verdadeiro quando não tem"],
  ["`when (x) { is T -> ... }`", "um ramo para cada tipo"],
]
```

## sinais.kt

```kotlin
fun descrever(sinal: Any): String {
    if (sinal is String && sinal.isNotEmpty()) {
        return "texto de ${sinal.length} letras"
    }
    return when (sinal) {
        is Int -> "numero ${sinal + 1}"
        is Boolean -> if (sinal) "ligado" else "desligado"
        else -> "outra coisa"
    }
}

fun gritar(item: Any): String {
    if (item !is String) return "?"
    return item.uppercase()
}

fun main() {
    println(descrever("tocha"))
    println(descrever(41))
    println(descrever(true))
    println(descrever(2.5))
    println(gritar("oi"))
    println(gritar(3))
}
```

```output
texto de 5 letras
numero 42
ligado
outra coisa
OI
?
```

```notes
2 = "À direita de `&&`, `sinal` já é uma `String`."
6 = "`sinal` é um `Int` neste ramo, então `+ 1` funciona."
13 = "Depois desta saída antecipada, `item` é uma `String`."
```

# Quando o compilador recusa

- Um smart cast pede um valor que não pode mudar entre a checagem e o uso.
- Uma propriedade `var` e uma propriedade com getter próprio podem mudar, então o compilador recusa.
- Copie o valor para um `val` local e cheque a cópia.

## ideia.md

```md
# Quando o compilador recusa
- Um smart cast só é seguro se nada pode mudar o valor depois da checagem.
- Um `val` local é estável. Uma propriedade `val` do mesmo módulo, sem getter próprio, também é.
- Uma propriedade `var` não é: outro trecho de código pode atribuí-la entre a checagem e o uso.
- Uma propriedade com getter próprio não é: o getter pode dar um valor diferente a cada leitura.
- Uma propriedade `val` de outro módulo também não é, porque aquele módulo pode mudá-la depois sem o seu código ser recompilado.
- O erro diz "smart cast to 'String' is impossible". A solução é uma cópia local: `val rotulo = porta.rotulo`, e checar `rotulo`.
- Veja a documentação do Kotlin, "Type checks and casts".
```

```notes
4 = "Um `var` pode ser atribuído de novo depois da checagem."
5 = "Um getter pode rodar código diferente a cada leitura."
7 = "A cópia local não muda, então a checagem vale."
```

## recusa.kt

```kotlin
class Porta(var rotulo: Any) {
    val tipo: Any
        get() = rotulo
}

fun main() {
    val porta = Porta("norte")
    if (porta.rotulo is String) {
        println(porta.rotulo.length)
    }
    if (porta.tipo is String) {
        println(porta.tipo.length)
    }
}
```

```output
recusa.kt:9:17: error: smart cast to 'String' is impossible, because 'rotulo' is a mutable property that could be mutated concurrently.
        println(porta.rotulo.length)
                ^^^^^^^^^^^^
recusa.kt:12:17: error: smart cast to 'String' is impossible, because 'tipo' is a property that has an open or custom getter.
        println(porta.tipo.length)
                ^^^^^^^^^^
```

```notes
1 = "`rotulo` é uma propriedade `var`: pode mudar a qualquer hora."
3 = "`tipo` tem getter próprio, então cada leitura pode diferir."
9 = "Recusado: a checagem não vale numa propriedade `var`."
12 = "Recusado de novo: um getter não é estável."
```

## copia_local.kt

```kotlin
class Porta(var rotulo: Any)

fun main() {
    val porta = Porta("norte")
    val rotulo = porta.rotulo
    if (rotulo is String) {
        println(rotulo.length)
    }
}
```

```output
5
```

```notes
5 = "Um `val` local é lido uma vez e nunca muda."
6 = "A checagem na cópia vale."
```

# As, as? e ClassCastException

- `as` converte ou lança uma `ClassCastException`.
- `as?` dá `null` quando o tipo está errado, e nunca lança.
- Use `as?` para um valor que você não construiu.

## ideia.md

```md
# As, as? e ClassCastException
- `valor as Int` é um cast que confia em você. Se o valor não é um `Int`, ele lança uma `ClassCastException`.
- A mensagem cita as duas classes: "class java.lang.String cannot be cast to class java.lang.Integer".
- `valor as? Int` é o cast seguro. Ele dá o `Int`, ou `null` quando o tipo está errado.
- Um valor que veio de fora, como um payload lido, pode ter qualquer tipo. Prefira `as?` e trate o `null`.
- Um smart cast depois de `is` é checado pelo compilador. Um `as` só é checado quando roda.
- Uma `ClassCastException` lançada costuma aparecer longe do dado errado, então leia o stack trace atrás da linha do cast.
- Veja a documentação do Kotlin, "Type checks and casts".
```

```notes
2 = "O compilador não consegue provar, então um palpite errado falha na execução."
4 = "`null` é a resposta para um valor que não serve."
6 = "Um `as` só é checado quando roda."
```

## conversoes.kt

```kotlin
fun nivelDe(bruto: Any): Int? = bruto as? Int

fun main() {
    val entradas: List<Any> = listOf(7, "7", 7.0)
    for (bruto in entradas) {
        println("$bruto -> ${nivelDe(bruto)}")
    }
    val dificil = entradas[1]
    try {
        val nivel = dificil as Int
        println(nivel)
    } catch (e: ClassCastException) {
        println("capturou: ${e.message}")
    }
}
```

```output
7 -> 7
7 -> null
7.0 -> null
capturou: class java.lang.String cannot be cast to class java.lang.Integer (java.lang.String and java.lang.Integer are in module java.base of loader 'bootstrap')
```

```notes
1 = "O cast seguro transforma um tipo errado em `null`."
10 = "O mesmo valor convertido com `as` lança."
13 = "A mensagem cita a classe que achou e a classe que você pediu."
```

## cast_queda.kt

```kotlin
fun nivelDe(bruto: Any): Int = bruto as Int

fun main() {
    println(nivelDe(7))
    println(nivelDe("7"))
}
```

```output
7
Exception in thread "main" java.lang.ClassCastException: class java.lang.String cannot be cast to class java.lang.Integer (java.lang.String and java.lang.Integer are in module java.base of loader 'bootstrap')
	at Cast_quedaKt.nivelDe(cast_queda.kt:1)
	at Cast_quedaKt.main(cast_queda.kt:5)
	at Cast_quedaKt.main(cast_queda.kt)
```

```notes
1 = "O cast que falha: o trace aponta para cá."
5 = "O chamador que passou o tipo errado."
```

## incidente-cast.log

{{quiz:c3-incident-1}}

## armadilha-payload.kt

{{quiz:c3-trap-1}}

# Any, Unit e Nothing

- `Any` é o tipo a que todos os outros pertencem.
- `Unit` é o resultado de uma função sem nada a dar.
- `Nothing` é o tipo de uma expressão que nunca termina, então ela encerra um ramo.

## ideia.md

```md
# Any, Unit e Nothing
- `Any` é a raiz de todos os tipos. Ele só tem o que todo valor tem: `toString()`, `equals` e `hashCode`.
- Uma função sem resultado devolve `Unit`, um valor de verdade com uma única instância.
- `Nothing` não tem valor. Uma função que sempre lança pode declarar `: Nothing`.
- O próprio `throw` tem tipo `Nothing`, e também `return`, `TODO()` e `error(...)`.
- `bruto as? Int ?: return 0` sai da função quando o cast falha. Depois dessa linha o valor é um `Int` simples.
- `?: throw IllegalArgumentException(...)` e `?: error("...")` funcionam igual. `error` lança uma `IllegalStateException`.
- O compilador sabe que nada roda depois de um `Nothing`, então o ramo bom mantém o tipo, sem `null` sobrando.
- Veja a documentação do Kotlin, "Exceptions".
```

```notes
6 = "Uma saída antecipada quando o cast falha. O resto enxerga um `Int`."
7 = "`throw` e `error` dão o mesmo tipo limpo."
8 = "Nenhum ramo continua depois de um `Nothing`."
```

```panel
kind = "table"
title = "Três tipos especiais"
header = ["Tipo", "Papel"]
rows = [
  ["`Any`", "o topo: todo valor é um"],
  ["`Unit`", "o resultado de uma função sem nada a devolver"],
  ["`Nothing`", "nunca dá um valor: lança ou sai"],
]
```

## nunca.kt

```kotlin
fun falhar(motivo: String): Nothing {
    throw IllegalStateException(motivo)
}

fun nivelDe(bruto: Any): Int {
    val nivel = bruto as? Int ?: falhar("nao e um nivel: $bruto")
    return nivel * 10
}

fun rotulo(bruto: Any): String {
    val texto = bruto as? String ?: return "nenhum"
    return texto.uppercase()
}

fun contagem(bruto: Any): Int =
    bruto as? Int ?: throw IllegalArgumentException("sem contagem em $bruto")

fun main() {
    println(nivelDe(4))
    println(rotulo("portao"))
    println(rotulo(5))
    println(contagem(8))
    try {
        nivelDe("quatro")
    } catch (e: IllegalStateException) {
        println("capturou: ${e.message}")
    }
    try {
        contagem("muitos")
    } catch (e: IllegalArgumentException) {
        println("capturou: ${e.message}")
    }
}
```

```output
40
PORTAO
nenhum
8
capturou: nao e um nivel: quatro
capturou: sem contagem em muitos
```

```notes
1 = "`Nothing` diz que a função nunca retorna normalmente."
6 = "`falhar` é um `Nothing`, então `nivel` é um `Int`."
11 = "`return` encerra a função quando o cast falha."
16 = "`throw` também tem tipo `Nothing`."
```

## incidente-recusa.log

{{quiz:c4-incident-1}}

# Extra: TODO e Nothing na inferência

- `TODO()` marca código a escrever depois, e lança quando roda.
- O tipo dele é `Nothing`, então serve onde qualquer tipo é esperado.
- Num `if`, um ramo `Nothing` deixa o outro ramo decidir o tipo.

## ideia.md

```md
# TODO e Nothing na inferência
- `TODO("texto")` lança uma `NotImplementedError` com a mensagem "An operation is not implemented: texto".
- O tipo dele é `Nothing`, então `return TODO()` compila numa função que deve dar um `Int`.
- Um `Nothing` serve em todo tipo. Ele é subtipo de todos.
- Em `if (pronto) 5 else error("...")`, o compilador junta `Int` e `Nothing` e fica com `Int`.
- `NotImplementedError` é um `Error`, não uma `Exception`: um `catch (e: Exception)` simples não a pega.
- Um `TODO()` esquecido num ramo que roda em produção falha nesse momento, então procure por ele antes de um release.
- Veja a documentação do Kotlin, "Exceptions".
```

```notes
5 = "O ramo `Nothing` não alarga o tipo."
6 = "`catch (e: Exception)` deixaria esta passar."
```

## pendente.kt

```kotlin
fun bonus(nivel: Int): Int {
    if (nivel < 10) return 0
    return TODO("bonus dos veteranos")
}

fun main() {
    println(bonus(3))
    val pronto = true
    val poder = if (pronto) 5 else error("nao esta pronto")
    println(poder + 1)
    try {
        bonus(12)
    } catch (e: NotImplementedError) {
        println("capturou: ${e.message}")
    }
}
```

```output
0
6
capturou: An operation is not implemented: bonus dos veteranos
```

```notes
3 = "`TODO` tem tipo `Nothing`, então serve onde um `Int` é esperado."
9 = "`poder` é um `Int`: o ramo `error` não soma tipo."
13 = "Uma `NotImplementedError` pede o próprio `catch`."
```

## incidente-pendente.log

{{quiz:c5-incident-1}}
