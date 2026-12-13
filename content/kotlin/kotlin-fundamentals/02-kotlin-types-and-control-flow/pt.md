+++
title = "Tipos e controle de fluxo"
npc = "Mestre Heitor Quociente"
hello = [
  "Bem-vindo. Em Kotlin todo número tem um tipo, e o tipo decide até onde ele vai.",
  "Vamos passar pelos números, pelos caracteres e pelos lugares onde o programa pega o caminho errado.",
]
after = "Bom. Saiba onde um tipo termina e você saberá onde o programa quebra."

[techniques.int-overflow-is-silent]
name = "O estouro de `Int` é silencioso"
desc = "Um `Int` que passa da faixa dá a volta sem erro e sem aviso, e um log com total negativo é como isso aparece. Use `Long` onde uma soma pode crescer."

[techniques.exact-arithmetic-at-the-edges]
name = "Aritmética exata nas bordas"
desc = "Onde o número vem de fora, ou o resultado pode sair da faixa, alargue antes com `toLong()` ou use `Math.addExact` e trate a `ArithmeticException`."

[techniques.if-and-when-are-expressions]
name = "`if` e `when` são expressões"
desc = "`if` e `when` dão um valor. Ligue-o com `val` em vez de atribuir em cada ramo, e use `until` para uma faixa que para antes do fim."
+++

# Números

- `Int`, `Long`, `Double` e os outros tipos numéricos são tipos separados. Um literal é `Int` ou `Double`, a menos que diga outra coisa.
- Kotlin não alarga um valor que você atribui: de `Int` para `Long` é uma chamada, `toLong()`.
- `toInt()` num `Double` descarta as casas decimais.

## ideia.md

```md
# Números
- Inteiros são `Byte`, `Short`, `Int` e `Long`. O padrão é `Int`. Um literal grande demais para um `Int` é um `Long`, e `3L` força um.
- Decimais são `Float` e `Double`. `2.5` é um `Double`, e `2.5f` é um `Float`.
- Um sublinhado deixa o literal longo legível: `3_000_000_000L`.
- O tipo é inferido do valor. Uma anotação, como em `val vida: Byte = 100`, o declara.
- Não há alargamento implícito. `val grande: Long = nivel` não compila quando `nivel` é um `Int`.
- Converta com uma chamada: `toLong()`, `toInt()`, `toDouble()`. `2.9.toInt()` é 2: as casas são descartadas, não arredondadas.
- Um operador sobre tipos numéricos misturados dá o mais largo: `Int` com `Double` é `Double`, e `Int` com `Long` é `Long`.
- Veja em Lambdaria: sem link de Kotlin. Compare com o Rust do próprio Lambdaria, onde `crates/shared/src/path.rs` converte coordenadas de tile antes de fazer conta. Veja a documentação do Kotlin, "Numbers".
```

```notes
5 = "Uma anotação estreita o tipo. Um `Byte` guarda de -128 a 127."
6 = "Alargar é uma chamada visível. O compilador não esconde isso."
7 = "Converter para baixo pode perder informação, e o nome da chamada avisa."
```

```panel
kind = "table"
title = "Tipos para conhecer"
header = ["Tipo", "Guarda"]
rows = [
  ["`Byte`", "-128 a 127"],
  ["`Int`", "cerca de -2,1 bilhões a 2,1 bilhões"],
  ["`Long`", "cerca de -9,2e18 a 9,2e18"],
  ["`Double`", "um número decimal"],
]
```

## numeros.kt

```kotlin
fun main() {
    val nivel = 3
    val vida: Byte = 100
    val moedas = 3_000_000_000L
    val ritmo = 2.5
    val razao = 1.5f
    val total = nivel + moedas
    val corte = 2.9.toInt()
    val metade = nivel / 2.0
    println("$nivel $vida $moedas $ritmo $razao")
    println("$total $corte $metade")
}
```

```output
3 100 3000000000 2.5 1.5
3000000003 2 1.5
```

```notes
2 = "Sem anotação: um literal inteiro é um `Int`."
3 = "A anotação o torna um `Byte`, que guarda até 127."
4 = "O `L` força um `Long`. Um literal tão grande viraria um de qualquer jeito."
7 = "Um `Int` mais um `Long` é um `Long`: o operador tem uma sobrecarga para a mistura."
8 = "Descarta as casas decimais: 2."
9 = "Um `Int` dividido por um `Double` é um `Double`."
```

## ampliacao.kt

```kotlin
fun main() {
    val nivel = 3
    val grande: Long = nivel
    println(grande)
}
```

```output
ampliacao.kt:3:24: error: initializer type mismatch: expected 'Long', actual 'Int'.
    val grande: Long = nivel
                       ^^^^^
```

```notes
3 = "Um `Int` não vira `Long` sozinho. Escreva `nivel.toLong()`."
```

# Estouro

- Um `Int` tem uma faixa, e um resultado fora dela dá a volta.
- Nada avisa: nem exceção nem mensagem.
- `Math.addExact` lança uma exceção no lugar, e um `Long` dá mais espaço.

## ideia.md

```md
# Estouro
- Um `Int` guarda de -2147483648 a 2147483647. `Int.MAX_VALUE` é o topo.
- `Int.MAX_VALUE + 1` não falha. Ele dá a volta até `Int.MIN_VALUE`: um número errado, sem erro.
- O sintoma costuma ser um total negativo num relatório ou num log.
- `Math.addExact(a, b)` lança uma `ArithmeticException` quando a soma não cabe. `multiplyExact` e `toIntExact` fazem o mesmo.
- Onde uma soma pode crescer, alargue antes com `toLong()`, ou guarde o total inteiro num `Long`.
- A divisão inteira descarta o resto: `7 / 2` é 3, e `-7 / 2` é -3. O `%` dá o resto.
- A ordem importa: `3 / 4 * 100` é 0, porque `3 / 4` já é 0.
- Veja a documentação do Kotlin, "Numbers".
```

```notes
3 = "Num `Long` a volta é a mesma, bem mais tarde."
6 = "A exceção e o `Long` são escolhas visíveis. A volta silenciosa é a que ninguém escolheu."
8 = "Multiplique primeiro e divida por último, para a fração não se perder cedo."
```

## estouro.kt

```kotlin
fun main() {
    val topo = Int.MAX_VALUE
    println(topo)
    println(topo + 1)
    println(topo.toLong() + 1)
    println(Math.addExact(5, 6))
    try {
        Math.addExact(topo, 1)
    } catch (e: ArithmeticException) {
        println("pegou: ${e.message}")
    }
}
```

```output
2147483647
-2147483648
2147483648
11
pegou: integer overflow
```

```notes
4 = "Um acima do topo volta para o fundo, sem erro."
5 = "Alargue primeiro e a soma cabe."
6 = "Quando a soma cabe, o `addExact` a devolve."
8 = "Esta não cabe, então ele lança."
```

## divisao.kt

```kotlin
fun main() {
    println(7 / 2)
    println(7 % 2)
    println(-7 / 2)
    println(7.0 / 2)
    println(7 / 2.0)
    val percentual = 3 / 4 * 100
    val exato = 3 * 100 / 4
    println("$percentual $exato")
}
```

```output
3
1
-3
3.5
3.5
0 75
```

```notes
2 = "Dois `Int` dão um `Int`: o resto é descartado."
4 = "A divisão arredonda em direção ao zero, não para baixo."
7 = "`3 / 4` é 0 antes de o `* 100` rodar."
8 = "Multiplique primeiro, depois divida: 75."
```

## incidente-total.log

{{quiz:c2-incident-1}}

## armadilha-soma.kt

{{quiz:c2-trap-1}}

# Char e String

- Uma `String` é lida por índice, a partir de 0. Um índice depois do fim lança exceção.
- Um `Char` não é um número. `'7'` é um caractere de código 55.
- Strings comparam pelo código do caractere, então maiúscula vem antes de minúscula.

## ideia.md

```md
# Char e String
- `palavra[0]` é o primeiro caractere e `palavra[palavra.length - 1]` o último. `palavra[palavra.length]` lança uma `StringIndexOutOfBoundsException`.
- Um `Char` se escreve entre aspas simples. É um caractere, não um `Int`.
- `digito.code` é o código numérico de `'7'`, que é 55. `digito.digitToInt()` é o dígito, 7.
- `'a' + 1` é `'b'`: um `Char` mais um `Int` é um `Char`. `'d' - 'a'` é 3, um `Int`.
- `'a' == 97` não compila. Um `Char` e um `Int` são tipos diferentes.
- `<` e `>` em strings comparam caractere a caractere, pelo código. `"Zebra" < "apple"` é verdadeiro.
- Para uma ordem sem diferenciar maiúsculas, compare cópias com `lowercase()`, ou use `ignoreCase = true`.
- Veja a documentação do Kotlin, "Strings".
```

```notes
4 = "Nunca some `.code` para obter dígitos: cada um carrega 48 a mais."
6 = "Um `Char` e um `Int` nunca se comparam sem conversão."
7 = "Letras maiúsculas têm código menor que as minúsculas."
```

## caracteres.kt

```kotlin
fun main() {
    val palavra = "Lambdaria"
    val primeiro = palavra[0]
    val ultimo = palavra[palavra.length - 1]
    val digito = '7'
    println("$primeiro $ultimo ${palavra.length}")
    println("${digito.code} ${digito.digitToInt()}")
    println('a' + 1)
    println('d' - 'a')
    println("apple" < "banana")
    println("Zebra" < "apple")
}
```

```output
L a 9
55 7
b
3
true
true
```

```notes
3 = "O índice 0 é o primeiro caractere."
4 = "O último índice é o tamanho menos um."
7 = "55 é o código do caractere `'7'`. 7 é o dígito."
8 = "Um `Char` mais um `Int` é o caractere que fica essas casas adiante."
9 = "Dois `Char` subtraídos dão um `Int`."
11 = "O `Z` maiúsculo é o código 90. O `a` minúsculo é 97."
```

## char_numero.kt

```kotlin
fun main() {
    val letra = 'a'
    val codigo: Int = letra
    println(letra == 97)
}
```

```output
char_numero.kt:3:23: error: initializer type mismatch: expected 'Int', actual 'Char'.
    val codigo: Int = letra
                      ^^^^^
char_numero.kt:4:13: error: operator '==' cannot be applied to 'Char' and 'Int'.
    println(letra == 97)
            ^^^^^^^^^^^
```

```notes
3 = "Um `Char` não é um `Int`. Peça `letra.code`."
4 = "Comparar um `Char` com um `Int` também é recusado."
```

## incidente-ordem.log

{{quiz:c3-incident-1}}

## armadilha-indice.kt

{{quiz:c3-trap-1}}

# Expressões

- `if` e `when` dão um valor, então podem ficar à direita de um `val`.
- `1..4` inclui o 4, e `1 until 4` para antes dele.
- `downTo` e `step` mudam a caminhada, e um rótulo deixa o `break` sair de um laço externo.

## ideia.md

```md
# Expressões
- `val s = if (vida > 50) "forte" else "fraca"` é uma expressão. Os dois ramos dão um valor, e o `else` é obrigatório.
- `when (vida) { 0 -> "nenhuma"; in 1..30 -> "baixa"; else -> "alta" }` escolhe o primeiro que casa. Com sujeito, um ramo pode ser um valor ou uma faixa.
- `when { ... }` sem sujeito testa condições, uma por ramo.
- `for (i in 1..4)` percorre 1, 2, 3 e 4. `1 until 4` percorre 1, 2 e 3: o fim fica de fora.
- `0..lista.size` percorre um índice a mais. Use `0 until lista.size`, ou `lista.indices`.
- `10 downTo 1 step 3` conta para baixo: 10, 7, 4, 1.
- Um rótulo, como `externo@`, deixa `break@externo` ou `continue@externo` agir num laço externo.
- Veja a documentação do Kotlin, "Control flow".
```

```notes
5 = "`..` inclui as duas pontas. É daqui que vem o erro por um."
6 = "`indices` é o jeito seguro de percorrer todos os índices válidos."
7 = "`downTo` desce, e `step` define o passo."
```

## expressoes.kt

```kotlin
fun descrever(vida: Int): String = when {
    vida <= 0 -> "caiu"
    vida in 1..30 -> "fraca"
    else -> "ok"
}

fun main() {
    val vida = 35
    val estado = if (vida > 50) "forte" else "fraca"
    val tipo = when (vida) {
        0 -> "nenhuma"
        in 1..30 -> "baixa"
        else -> "alta"
    }
    var soma = 0
    for (casa in 1..4) soma += casa
    for (i in 0 until 3) print("$i,")
    println()
    for (i in 10 downTo 1 step 3) print("$i,")
    println()
    externo@ for (linha in 0 until 3) {
        for (coluna in 0 until 3) {
            if (linha * coluna == 2) {
                println("achou $linha,$coluna")
                break@externo
            }
        }
    }
    println("$estado $tipo $soma ${descrever(vida)}")
}
```

```output
0,1,2,
10,7,4,1,
achou 1,2
fraca alta 10 ok
```

```notes
1 = "Uma só expressão como corpo: o `when` dá o valor de retorno."
9 = "`if` dá um valor, então o resultado vai direto para `estado`."
10 = "`when` com sujeito: valores e faixas como ramos."
16 = "`1..4` inclui o 4: 1 + 2 + 3 + 4."
17 = "`until` para antes do 3: 0, 1 e 2."
19 = "Conta para baixo de 3 em 3."
25 = "Sai do laço externo, não só do interno."
```

## incidente-intervalo.log

{{quiz:c4-incident-1}}

# Extra: tipos sem sinal e Unit

- `UInt`, `UByte` e os outros tipos sem sinal começam em 0 e também dão a volta.
- Um literal sem sinal termina em `u`.
- Uma função sem resultado devolve `Unit`, um valor de verdade.

## ideia.md

```md
# Tipos sem sinal e Unit
- `UByte`, `UShort`, `UInt` e `ULong` guardam só de 0 para cima. Um literal termina em `u`: `200u`.
- Um `UByte` guarda de 0 a 255, e um `UInt` vai até 4294967295.
- Subtrair além de zero dá a volta até o topo: `3u - 5u` é 4294967294. Não existe negativo.
- Converter de volta também é uma chamada: `soma.toUByte()` fica com os 8 bits baixos.
- Uma função com corpo em bloco e sem `: Tipo` devolve `Unit`. O compilador o acrescenta.
- `Unit` é um objeto, não o nada. Atribua a chamada a um `val` e ele imprime como `kotlin.Unit`.
- Uma função que termina num comando dá `Unit`, então um resultado `Int` pede `return` explícito ou `=`.
- Veja a documentação do Kotlin, "Unsigned integer types".
```

```notes
4 = "Abaixo de zero não há negativo: a conta dá a volta até o topo."
7 = "`Unit` é um valor. Imprimi-lo mostra o nome."
```

## sem_sinal.kt

```kotlin
fun main() {
    val pequeno: UByte = 200u
    val soma = pequeno + 100u
    val truncado = soma.toUByte()
    val grande = 4_000_000_000u
    val baixo = 3u - 5u
    println("$soma $truncado")
    println("$grande $baixo")
}
```

```output
300 44
4000000000 4294967294
```

```notes
3 = "Um `UByte` mais um `UInt` é um `UInt`: 300 cabe."
4 = "De volta a um `UByte`: só ficam os 8 bits baixos, então 300 vira 44."
6 = "Abaixo de zero ele dá a volta até o topo de um `UInt`."
```

## unidade.kt

```kotlin
fun saudar(nome: String) {
    println("ola, $nome")
}

fun main() {
    val resultado = saudar("Lambdaria")
    println(resultado)
    println(resultado is Unit)
}
```

```output
ola, Lambdaria
kotlin.Unit
true
```

```notes
1 = "Sem tipo de retorno: é `Unit`."
6 = "A chamada tem um valor, e ele é `Unit`."
```
