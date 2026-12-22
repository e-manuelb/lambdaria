+++
title = "Lambdas e operações de coleções"
npc = "Mestre Ivo Dobra"
hello = [
  "Bem-vindo à casa de contas. Aqui ninguém escreve um laço para um trabalho que uma palavra só resolve.",
  "Um lambda é uma função pequena que você entrega a outra. Deixe-me mostrar o que uma lista faz quando recebe um.",
]
after = "Bom. Diga o que você quer da lista e deixe a biblioteca percorrê-la."

[techniques.group-by-over-manual-map]
name = "`groupBy` em vez de um mapa preenchido à mão"
desc = "Para separar uma lista em baldes por uma chave, chame `groupBy`. Ele dá o mapa de chave para lista numa linha, sem mapa mutável e sem checar se o balde existe."

[techniques.fold-for-an-accumulated-value]
name = "`fold` para um valor acumulado"
desc = "Quando um resultado cresce enquanto você percorre a lista, use `fold` com um valor inicial. O valor corrente é o primeiro parâmetro do lambda e pode ter outro tipo que o dos elementos."

[techniques.named-function-references]
name = "Referências a funções nomeadas"
desc = "Quando uma função já faz o serviço, passe `::nome` em vez de embrulhá-la num lambda. Guarde o lambda para um corpo que é novo."
+++

# Tipos de função e lambdas

- Uma função é um valor, e o tipo dela diz o que entra e o que sai.
- Um lambda é uma função escrita no lugar, com `it` para um único parâmetro.
- Um lambda que vem por último vai depois dos parênteses.

## ideia.md

```md
# Tipos de função e lambdas
- Uma função também é um valor. O tipo dela lista os parâmetros e o resultado: `(Int) -> Int`.
- Um lambda é uma função escrita no lugar: `{ n -> n * 2 }`. A última expressão é o resultado, sem `return`.
- Com um só parâmetro, você pode omitir o nome e escrever `it`: `{ it * 2 }`.
- Se o último parâmetro de uma função é ele mesmo uma função, o lambda vai depois dos parênteses. É o lambda final, como em `repeat(2) { ... }`.
- Quando o lambda é o único argumento, os parênteses somem: `precos.map { it + 5 }`.
- Use `it` em corpos curtos. Dê nome ao parâmetro quando o corpo crescer, para o leitor acompanhar.
- Veja a documentação do Kotlin, "Higher-order functions and lambdas".
```

```notes
3 = "A última expressão é o resultado."
5 = "Um lambda final vai depois dos parênteses."
6 = "Com um só argumento, os parênteses somem."
```

## lambdas.kt

```kotlin
fun main() {
    val dobro: (Int) -> Int = { n -> n * 2 }
    val saudar = { nome: String -> "ola, $nome" }
    val comImposto: (Int, Int) -> Int = { preco, taxa -> preco + preco * taxa / 100 }
    println(dobro(21))
    println(saudar("Mira"))
    println(comImposto(200, 15))
    val precos = listOf(40, 15, 90)
    println(precos.map { it + 5 })
    repeat(2) { rodada -> println("rodada $rodada") }
    println(precos.any { it > 80 })
}
```

```output
42
ola, Mira
230
[45, 20, 95]
rodada 0
rodada 1
true
```

```notes
2 = "O tipo à esquerda diz o que entra e o que sai."
3 = "Sem tipo declarado, o parâmetro precisa do próprio tipo."
4 = "Dois parâmetros, um resultado."
9 = "`it` nomeia o único parâmetro."
10 = "Um lambda final, com um nome de parâmetro seu."
```

# map, filter, flatMap e first

- `map` dá um resultado por elemento, e `filter` guarda os que combinam.
- `flatMap` junta as listas que um lambda devolve numa lista só.
- `first` lança erro quando nada combina, e `firstOrNull` dá `null`.

## ideia.md

```md
# map, filter, flatMap e first
- `map` monta uma lista nova com um resultado por elemento, tirado do lambda.
- `filter` guarda os elementos para os quais o lambda dá `true`. A lista original continua como estava.
- `flatMap` roda um lambda que dá uma lista para cada elemento e junta todas elas numa lista plana.
- `first { ... }` dá o primeiro elemento que combina. Se nenhum combina, lança uma `NoSuchElementException`.
- `firstOrNull { ... }` dá `null` no lugar, então quem chama precisa tratar o caso que falta, muitas vezes com `?:`.
- `first()` sem lambda também lança erro numa lista vazia. Quando a lista pode estar vazia, escolha `firstOrNull`.
- Veja a documentação do Kotlin, "Collection transformation operations".
```

```notes
5 = "`first` lança erro quando nada combina."
6 = "`firstOrNull` dá `null`, e quem chama decide."
7 = "Uma lista vazia também é um fracasso."
```

## pedidos.kt

```kotlin
class Pedido(val mesa: Int, val pratos: List<String>)

fun main() {
    val pedidos = listOf(
        Pedido(1, listOf("sopa", "pao")),
        Pedido(2, listOf("ensopado")),
        Pedido(3, emptyList()),
    )
    val mesas = pedidos.map { it.mesa }
    val servidos = pedidos.filter { it.pratos.isNotEmpty() }
    val pratos = pedidos.flatMap { it.pratos }
    println(mesas)
    println(servidos.size)
    println(pratos)
    println(pedidos.first { it.mesa > 1 }.mesa)
    println(pedidos.firstOrNull { it.mesa > 5 })
    println(pedidos.firstOrNull { it.mesa > 5 }?.mesa ?: -1)
}
```

```output
[1, 2, 3]
2
[sopa, pao, ensopado]
2
null
-1
```

```notes
9 = "`map` dá o número da mesa de cada pedido."
10 = "`filter` guarda os pedidos que têm um prato."
11 = "`flatMap` junta as listas de pratos numa só."
15 = "`first` acha o primeiro que combina, e este existe."
16 = "Nenhuma mesa passa de 5, então `firstOrNull` dá `null`."
17 = "`?:` transforma o caso que falta num valor."
```

## primeiro_falha.kt

```kotlin
fun main() {
    val pedidos = listOf("sopa", "caldo")
    val atrasados = pedidos.filter { it.length > 8 }
    println(atrasados.first())
}
```

```output
Exception in thread "main" java.util.NoSuchElementException: List is empty.
	at kotlin.collections.CollectionsKt___CollectionsKt.first(_Collections.kt:226)
	at Primeiro_falhaKt.main(primeiro_falha.kt:4)
	at Primeiro_falhaKt.main(primeiro_falha.kt)
```

```notes
3 = "Nenhum pedido tem esse tamanho, então `atrasados` fica vazia."
4 = "`first` numa lista vazia lança erro."
```

## incidente-primeiro.log

{{quiz:c2-incident-1}}

## armadilha-primeiro.kt

{{quiz:c2-trap-1}}

# fold, groupBy, associate e partition

- `sumOf` soma o que o lambda dá para cada elemento.
- `fold` percorre a lista com um valor corrente, e `groupBy` a separa em baldes.
- `associate` monta um mapa, e `partition` parte uma lista em duas.

## ideia.md

```md
# fold, groupBy, associate e partition
- `sumOf { ... }` soma o que o lambda dá para cada elemento. É a forma curta da soma mais comum.
- `fold(inicio) { acc, item -> ... }` percorre a lista com um valor corrente. Ele começa em `inicio`, e cada chamada dá o valor seguinte. O último é o resultado.
- O valor corrente pode ter outro tipo que o dos elementos: dobre vendas numa `String` ou num `Map`.
- `groupBy { ... }` dá um `Map` de cada chave para a lista dos elementos com essa chave. Ele substitui um laço que preenche um mapa mutável à mão.
- `mapValues` transforma cada lista de um mapa agrupado num valor só, como um total.
- `associate { chave to valor }` monta um `Map` com uma entrada por elemento. Uma chave repetida fica com o último valor.
- `partition { ... }` parte uma lista em duas de uma vez: os elementos que combinam e o resto.
- Compare com o Rust do Lambdaria: as cadeias de iteradores em `crates/content/src/check.rs`, como `.iter().filter(...)` e `.map(...)`, dizem o mesmo: descreva o passo e deixe a biblioteca percorrer.
- Veja a documentação do Kotlin, "Collection transformation operations".
```

```notes
3 = "`fold` pede um valor inicial, e o lambda dá o seguinte."
5 = "`groupBy` substitui o mapa preenchido à mão."
7 = "Uma chave repetida fica com o último valor."
```

```panel
kind = "table"
title = "Operações de coleções"
header = ["Chamada", "Dá"]
rows = [
  ["`sumOf { ... }`", "a soma de um número por elemento"],
  ["`fold(inicio) { acc, x -> ... }`", "um valor acumulado"],
  ["`groupBy { ... }`", "um mapa de chave para lista"],
  ["`associate { k to v }`", "um mapa, uma entrada por elemento"],
  ["`partition { ... }`", "duas listas: as que combinam e o resto"],
]
```

## livro_caixa.kt

```kotlin
class Venda(val loja: String, val valor: Int)

fun main() {
    val vendas = listOf(Venda("norte", 30), Venda("sul", 20), Venda("norte", 50), Venda("leste", 10))
    println(vendas.sumOf { it.valor })
    println(vendas.fold(100) { acc, venda -> acc - venda.valor })
    val iniciais = vendas.fold("") { acc, venda -> acc + venda.loja.first() }
    println(iniciais)
    val manual = mutableMapOf<String, MutableList<Venda>>()
    for (venda in vendas) {
        manual.getOrPut(venda.loja) { mutableListOf() }.add(venda)
    }
    val agrupado = vendas.groupBy { it.loja }
    println(manual.keys == agrupado.keys)
    println(agrupado.mapValues { entrada -> entrada.value.sumOf { it.valor } })
}
```

```output
110
-10
nsnl
true
{norte=80, sul=20, leste=10}
```

```notes
5 = "`sumOf` soma o valor de cada venda."
6 = "`fold` começa em 100 e tira cada valor."
7 = "O valor corrente pode ser uma `String`."
9 = "O caminho longo: um mapa mutável preenchido à mão."
13 = "`groupBy` faz o mesmo numa linha."
14 = "As mesmas chaves, na mesma ordem."
15 = "`mapValues` transforma cada lista num total."
```

## divisao.kt

```kotlin
class Venda(val loja: String, val valor: Int)

fun main() {
    val vendas = listOf(Venda("norte", 30), Venda("sul", 20), Venda("norte", 50), Venda("leste", 10))
    val (grandes, pequenas) = vendas.partition { it.valor >= 30 }
    println("${grandes.size} grandes, ${pequenas.size} pequenas")
    val porLoja = vendas.associate { it.loja to it.valor }
    println(porLoja)
}
```

```output
2 grandes, 2 pequenas
{norte=50, sul=20, leste=10}
```

```notes
5 = "`partition` dá duas listas de uma vez."
7 = "A segunda venda do norte substitui a primeira: fica o último valor."
```

# Referências a funções e variáveis capturadas

- `::nome` passa uma função que você já escreveu.
- Um lambda captura a própria `var`, não uma cópia.
- Um lambda com efeito colateral dá uma resposta diferente a cada chamada.

## ideia.md

```md
# Referências a funções e variáveis capturadas
- `::eGrande` é uma referência a uma função que você já escreveu. `precos.filter(::eGrande)` funciona como `precos.filter { eGrande(it) }`.
- Uma referência a um membro nomeia o tipo: `String::length`, `String::uppercase`. O elemento é o receptor.
- Use uma referência quando a função já tem um bom nome. Use um lambda quando o corpo é uma ideia nova.
- Um lambda pode ler e mudar uma `var` do código ao redor. Ele captura a própria variável, não uma cópia do valor.
- Então um lambda com efeito colateral dá um resultado diferente a cada vez que roda.
- Chamá-lo duas vezes na mesma expressão roda o efeito duas vezes. Chame uma vez e guarde o resultado num `val`.
- Veja a documentação do Kotlin, "Higher-order functions and lambdas".
```

```notes
2 = "A função é passada pelo nome, sem embrulho."
5 = "Um lambda muda a própria variável."
7 = "Duas chamadas, dois efeitos."
```

## referencias.kt

```kotlin
fun eGrande(preco: Int) = preco > 50

fun main() {
    val precos = listOf(40, 15, 90, 70)
    println(precos.filter(::eGrande))
    val nomes = listOf("ash", "birch")
    println(nomes.map(String::length))
    println(nomes.map(String::uppercase))
    nomes.forEach(::println)
}
```

```output
[90, 70]
[3, 5]
[ASH, BIRCH]
ash
birch
```

```notes
5 = "`::eGrande` substitui `{ eGrande(it) }`."
7 = "`String::length` é chamada em cada nome."
9 = "`::println` recebe cada elemento."
```

## captura.kt

```kotlin
fun main() {
    val precos = listOf(40, 15, 90)
    var contagem = 0
    precos.forEach { if (it > 30) contagem++ }
    println(contagem)
    var taxa = 0
    val cobrar = { taxa += 10; taxa }
    val conta = cobrar() + cobrar()
    println(conta)
    println(taxa)
}
```

```output
2
30
20
```

```notes
4 = "O lambda muda `contagem`, a própria variável."
7 = "Cada chamada soma 10 a `taxa`."
8 = "Duas chamadas numa linha: o efeito roda duas vezes."
10 = "`taxa` vale 20, porque mudou duas vezes."
```

## incidente-captura.log

{{quiz:c4-incident-1}}

# Extra: suas próprias funções de ordem superior

- Uma função que recebe uma função, ou devolve uma, é de ordem superior.
- Com o parâmetro de função por último, quem chama usa um lambda final.
- Um lambda devolvido guarda os valores de que precisa.

## ideia.md

```md
# Extra: suas próprias funções de ordem superior
- Uma função que recebe uma função, ou devolve uma, é uma função de ordem superior.
- Ponha o parâmetro de função por último: `fun aplicarDuas(n: Int, passo: (Int) -> Int)`. Quem chama pode usar um lambda final.
- Uma função pode devolver um lambda. O lambda mantém vivos os valores que usa, como `percentual`, depois que a chamada termina.
- Cada chamada de `desconto(10)` monta a própria função, com o próprio `percentual`.
- Um valor de função é um valor comum: cabe num `val`, numa lista e num `Map`.
- Veja a documentação do Kotlin, "Higher-order functions and lambdas".
```

```notes
3 = "O lambda guarda `percentual` depois que a chamada volta."
4 = "Cada chamada faz uma função nova."
```

## ordem_superior.kt

```kotlin
fun aplicarDuas(n: Int, passo: (Int) -> Int): Int = passo(passo(n))

fun desconto(percentual: Int): (Int) -> Int = { preco -> preco - preco * percentual / 100 }

fun main() {
    println(aplicarDuas(3) { it * 2 })
    val menosDez = desconto(10)
    val metade = desconto(50)
    println(menosDez(200))
    println(metade(200))
    println(listOf(100, 40).map(menosDez))
    val regras = mapOf("promo" to metade, "clube" to menosDez)
    println(regras.getValue("clube")(80))
}
```

```output
12
180
100
[90, 36]
72
```

```notes
1 = "O último parâmetro é uma função, então um lambda final serve."
3 = "O resultado é um tipo de função, e o lambda guarda `percentual`."
7 = "Cada chamada monta a própria função."
12 = "Funções são valores, então cabem num mapa."
```

## incidente-tentativas.log

{{quiz:c5-incident-1}}
