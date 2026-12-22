+++
title = "Coleções"
npc = "Mestra Berenice Estante"
hello = [
  "Entre, e cuidado com as prateleiras. Tudo o que você vai carregar na vida é uma coleção de alguma coisa.",
  "O truque é saber quem pode mudá-la. Vamos aprender a dizer isso no tipo.",
]
after = "Muito bem. Agora suas listas só mudam quando você quer."

[techniques.expose-list-keep-mutable-private]
name = "Exponha `List`, guarde `MutableList` privada"
desc = "Uma classe guarda sua `MutableList` numa propriedade `private` e mostra ao mundo uma `List`. Quem chama pode ler, e só a classe decide quando ela muda."

[techniques.read-only-is-not-immutable]
name = "Somente leitura não é imutável"
desc = "Uma `List` só impede a mudança por aquele nome. Se outro nome aponta para a mesma lista, ela ainda pode mudar, então entregue uma cópia com `toList()` quando quem chama precisa de uma foto fixa."

[techniques.getorput-instead-of-check-then-put]
name = "`getOrPut` em vez de testar e depois guardar"
desc = "Para criar um valor no primeiro uso, peça `getOrPut(chave) { ... }`: uma chamada acha o valor, ou o constrói, guarda e devolve. `getOrElse` não guarda nada."
+++

# List, Set e Map

- `List` mantém a ordem e aceita repetidos, `Set` não tem repetidos, `Map` liga chaves a valores.
- `listOf`, `setOf` e `mapOf` dão coleções somente de leitura.
- `mutableListOf`, `mutableSetOf` e `mutableMapOf` dão coleções que podem mudar.

## ideia.md

```md
# List, Set e Map
- Uma `List` mantém a ordem que você deu e aceita repetidos. Um `Set` não guarda repetidos. Um `Map` liga cada chave a um valor.
- `listOf`, `setOf` e `mapOf` constroem coleções somente de leitura: você pode lê-las, e não há `add` para chamar.
- `mutableListOf`, `mutableSetOf` e `mutableMapOf` constroem `MutableList`, `MutableSet` e `MutableMap`, que podem mudar.
- Uma leitura de mapa com `[chave]` é anulável, porque a chave pode faltar.
- `add` num `MutableSet` diz se o elemento era novo.
- Dê a um valor o tipo somente de leitura quando ninguém deve mudá-lo.
- Veja a documentação do Kotlin, "Collections overview".
```

```notes
4 = "O tipo diz quem pode mudar."
5 = "O mesmo resultado anulável de qualquer busca que pode falhar."
6 = "Um repetido não entra no conjunto, e a resposta avisa."
```

## mochila.kt

```kotlin
fun main() {
    val itens: List<String> = listOf("corda", "lanterna", "corda")
    val unicos: Set<String> = setOf("corda", "lanterna", "corda")
    val estoque: Map<String, Int> = mapOf("corda" to 2, "lanterna" to 1)
    println(itens.size)
    println(unicos.size)
    println(estoque["corda"])
    println(estoque["tocha"])
    val mochila: MutableList<String> = mutableListOf("corda")
    mochila.add("tocha")
    mochila.removeAt(0)
    println(mochila)
    val codigos = mutableSetOf(3, 5)
    println(codigos.add(5))
    println(codigos.add(7))
    val registro = mutableMapOf("corda" to 2)
    registro["tocha"] = 1
    println(registro)
}
```

```output
3
2
2
null
[tocha]
false
true
{corda=2, tocha=1}
```

```notes
2 = "Uma `List` somente de leitura: três entradas, uma repetida."
3 = "O conjunto descarta o repetido."
8 = "Uma chave que não existe dá `null`."
9 = "Uma `MutableList` é a que pode crescer e encolher."
14 = "Já estava no conjunto: `false`."
17 = "Um mapa escrito com `[chave] = valor`."
```

## sem_add.kt

```kotlin
fun main() {
    val itens: List<String> = listOf("corda", "lanterna")
    itens.add("tocha")
}
```

```output
sem_add.kt:3:11: error: unresolved reference 'add' on receiver of type 'List<String>'.
    itens.add("tocha")
          ^^^
```

```notes
3 = "Uma `List` não tem `add`: o compilador para aqui."
```

# Somente leitura não é imutável

- Uma `List` é um jeito de olhar sem mudar, não uma lista congelada.
- Devolver a própria `MutableList` como `List` entrega uma visão viva.
- Guarde-a `private`, e copie para uma foto fixa.

## ideia.md

```md
# Somente leitura não é imutável
- Uma `List` não tem `add`, mas é só um jeito de olhar. Outro nome para a mesma lista ainda pode mudá-la.
- Uma classe que devolve a própria lista tipada como `List` entrega uma visão viva: mudanças posteriores aparecem para todo chamador.
- Um cast de volta, como `visto as MutableList<String>`, alcança os métodos que mudam.
- Guarde a `MutableList` `private` e exponha uma `List`.
- Para uma foto fixa, devolva uma cópia com `toList()`.
- Um getter que devolve a própria `MutableList` deixa qualquer chamador esvaziá-la.
- Veja a documentação do Kotlin, "Collections overview".
```

```notes
2 = "Somente leitura descreve o nome, não a lista."
3 = "Nenhuma cópia foi feita: quem chama e a classe dividem uma lista."
7 = "O getter entrega a coisa de verdade."
```

## vazamento.kt

```kotlin
class Grupo {
    private val membros = mutableListOf("Ana", "Bo")
    val lista: List<String> get() = membros

    fun entrar(nome: String) {
        membros.add(nome)
    }
}

fun main() {
    val grupo = Grupo()
    val visto = grupo.lista
    println(visto)
    grupo.entrar("Cy")
    println(visto)
    (visto as MutableList<String>).add("Dee")
    println(grupo.lista)
    val foto = grupo.lista.toList()
    grupo.entrar("Eli")
    println(foto)
}
```

```output
[Ana, Bo]
[Ana, Bo, Cy]
[Ana, Bo, Cy, Dee]
[Ana, Bo, Cy, Dee]
```

```notes
2 = "A única lista que muda, mantida privada."
3 = "Tipada como `List`, mas é o mesmo objeto."
12 = "`visto` é um nome somente de leitura para a lista viva."
14 = "A classe mudou sua lista, e `visto` mostra."
16 = "Um cast de volta alcança `add` na mesma lista."
18 = "`toList()` tira uma cópia agora."
20 = "`Eli` entrou depois: a cópia não acompanhou."
```

## incidente-lista.log

{{quiz:c2-incident-1}}

## armadilha-getter.kt

{{quiz:c2-trap-1}}

# Montando coleções

- `buildList { ... }` preenche uma lista entre chaves e a devolve somente de leitura.
- `getOrElse` devolve um padrão e não guarda nada.
- `getOrPut` devolve o valor guardado, ou constrói, guarda e devolve um.

## ideia.md

```md
# Montando coleções
- `listOf(...)` constrói uma lista somente de leitura a partir de valores que você já tem. `buildList { ... }` preenche uma entre chaves e a devolve como uma `List` somente de leitura.
- `mutableMapOf<K, V>()` começa um mapa vazio que você preenche depois.
- `mapa.getOrElse(chave) { padrao }` dá o padrão quando a chave falta, e não guarda nada.
- `mapa.getOrPut(chave) { valor }` dá o valor guardado, ou roda o bloco, guarda o resultado e o devolve.
- Para criar um grupo no primeiro uso, escreva `grupos.getOrPut(chave) { mutableListOf() }.add(item)`.
- Testar a chave, depois guardar, depois ler de novo dá três passos, e cada um pode errar.
- As chaves guardam código que roda só quando é preciso.
- Veja a documentação do Kotlin, "Collections overview".
```

```notes
3 = "O tipo do mapa vazio diz como é um grupo."
4 = "Um padrão que não é guardado: o mapa fica como estava."
6 = "Uma chamada acha ou cria o grupo, e o grupo é guardado."
```

## montagem.kt

```kotlin
fun main() {
    val base = listOf(1, 2, 3)
    val emoldurada = buildList {
        add(0)
        addAll(base)
        add(base.size)
    }
    println(emoldurada)
    val estoque = mutableMapOf("corda" to 2)
    println(estoque.getOrElse("tocha") { 0 })
    println(estoque)
    val caixas = mutableMapOf<String, MutableList<String>>()
    caixas.getOrPut("norte") { mutableListOf() }.add("corda")
    caixas.getOrPut("norte") { mutableListOf() }.add("lampiao")
    caixas.getOrPut("sul") { mutableListOf() }.add("rede")
    println(caixas)
}
```

```output
[0, 1, 2, 3, 3]
0
{corda=2}
{norte=[corda, lampiao], sul=[rede]}
```

```notes
4 = "Dentro das chaves, `add` preenche a lista em construção."
10 = "Uma chave que falta dá o padrão: `0`."
11 = "O mapa não tem `tocha`: nada foi guardado."
13 = "A primeira chamada constrói o grupo `norte`."
14 = "A segunda o acha e soma na mesma lista."
```

## perdido.kt

```kotlin
fun main() {
    val caixas = mutableMapOf<String, MutableList<String>>()
    caixas.getOrElse("norte") { mutableListOf() }.add("corda")
    println(caixas)
    println(caixas.size)
    caixas.getOrPut("norte") { mutableListOf() }.add("corda")
    println(caixas)
}
```

```output
{}
0
{norte=[corda]}
```

```notes
3 = "A lista padrão é nova, e o mapa nunca a guarda."
4 = "A `corda` foi para uma lista que ninguém segura, e o mapa continua vazio."
6 = "`getOrPut` guarda a lista, e o item fica."
```

## incidente-rotas.log

{{quiz:c3-incident-1}}

# Ordem nas coleções

- Uma `List` mantém a ordem que você deu, e um mapa feito com `mapOf` mantém a ordem de inserção.
- `sortedMapOf` mantém as chaves ordenadas, e `sortedBy` ordena uma lista por uma chave.
- A ordem de um `HashMap` não é uma promessa.

## ideia.md

```md
# Ordem nas coleções
- Uma `List` mantém a ordem que você deu. `mapOf` e `setOf` mantêm a ordem de inserção também.
- `sortedMapOf` mantém as chaves ordenadas, seja qual for a ordem em que você as deu. `toSortedMap()` transforma qualquer mapa num desses.
- `sortedBy { ... }` devolve uma lista nova ordenada por uma chave que você calcula. Itens com chaves iguais mantêm a ordem antiga.
- `sorted()` ordena pelos próprios itens.
- Um `HashMap` (como `hashMapOf`) não promete ordem: ela pode mudar entre execuções e versões. Não o imprima nem teste contra ele.
- Se a ordem importa para quem lê, torne-a explícita: ordene, ou escolha um mapa que diga qual é a sua ordem.
- Veja a documentação do Kotlin, "Collections overview".
```

```notes
2 = "A ordem vem de como o mapa foi construído."
4 = "Uma lista nova: a original não muda."
7 = "Ordene primeiro, e a ordem passa a ser um fato."
```

## ordem.kt

```kotlin
fun main() {
    val etiquetas = mapOf("b" to 2, "a" to 1, "c" to 3)
    println(etiquetas)
    val ordenado = sortedMapOf("b" to 2, "a" to 1, "c" to 3)
    println(ordenado)
    println(etiquetas.toSortedMap())
    val nomes = listOf("Musgo", "Brasa", "Era", "Torre")
    println(nomes.sortedBy { it.length })
    println(nomes.sorted())
    val espalhado = hashMapOf("b" to 2, "a" to 1, "c" to 3)
    println(espalhado.toSortedMap())
}
```

```output
{b=2, a=1, c=3}
{a=1, b=2, c=3}
{a=1, b=2, c=3}
[Era, Musgo, Brasa, Torre]
[Brasa, Era, Musgo, Torre]
{a=1, b=2, c=3}
```

```notes
3 = "Ordem de inserção: `b`, `a`, `c`."
5 = "As chaves saem ordenadas."
8 = "`it` é cada nome aqui. `Musgo` fica antes de `Brasa`: tamanhos iguais mantêm a ordem."
11 = "Ordene um mapa de hash antes de mostrá-lo."
```

## incidente-exportacao.log

{{quiz:c4-incident-1}}

# Extra: ArrayDeque e como escolher

- `ArrayDeque` adiciona e remove nas duas pontas.
- `removeFirstOrNull` responde `null` para um deque vazio.
- Escolha a coleção pela pergunta que você vai fazer a ela.

## ideia.md

```md
# Extra: ArrayDeque e como escolher
- `ArrayDeque` adiciona e remove nas duas pontas: `addFirst`, `addLast`, `removeFirst`, `removeLast`.
- Uma fila é `addLast` para entrar e `removeFirst` para sair. Uma pilha é `addLast` para entrar e `removeLast` para sair.
- `removeFirst()` num deque vazio lança uma `NoSuchElementException`. `removeFirstOrNull()` dá `null`.
- Tirar da frente de uma `MutableList` longa desloca todos os outros itens. Um deque não faz isso.
- Escolha pela pergunta: ordem e repetidos, `List`. Está dentro? `Set`. Achar por chave, `Map`. As duas pontas, `ArrayDeque`. Chaves em ordem, um mapa ordenado.
- `toSet()` descarta repetidos e mantém a ordem em que apareceram.
- Veja a documentação do Kotlin, "Collections overview".
```

```notes
4 = "Um deque vazio é falha para uma chamada, e `null` para a outra."
6 = "A escolha segue a pergunta que você mais faz."
```

## fila.kt

```kotlin
fun main() {
    val fila = ArrayDeque<String>()
    fila.addLast("Ana")
    fila.addLast("Bo")
    fila.addFirst("Cy")
    println(fila)
    println(fila.removeFirst())
    println(fila.removeLast())
    println(fila)
    println(fila.removeFirstOrNull())
    println(fila.removeFirstOrNull())
}
```

```output
[Cy, Ana, Bo]
Cy
Bo
[Ana]
Ana
null
```

```notes
5 = "`Cy` pula para a frente."
7 = "A frente sai primeiro."
8 = "O fim sai pelo outro lado."
11 = "Vazio agora: `null`, sem falha."
```

## escolha.kt

```kotlin
fun main() {
    val vistos = listOf(3, 1, 3, 2, 1)
    val uma = vistos.toSet()
    println(uma)
    println(3 in uma)
    println(vistos.distinct().size == uma.size)
    val vazio = ArrayDeque<Int>()
    println(vazio.firstOrNull())
    println(vazio.removeFirst())
}
```

```output
[3, 1, 2]
true
true
null
Exception in thread "main" java.util.NoSuchElementException: ArrayDeque is empty.
	at kotlin.collections.ArrayDeque.removeFirst(ArrayDeque.kt:147)
	at EscolhaKt.main(escolha.kt:9)
	at EscolhaKt.main(escolha.kt)
```

```notes
4 = "A ordem de chegada sobrevive: `3`, `1`, `2`."
5 = "Testar se está dentro é para isso que serve um conjunto."
9 = "A forma que lança, num deque vazio."
```
