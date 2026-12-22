+++
title = "Genéricos e variância"
npc = "Mestre Dário Varia"
hello = [
  "Bem-vindo. Um tipo genérico é uma forma com um buraco, e quem a usa decide o que entra nele.",
  "Vamos ver como o buraco é preenchido, como limitá-lo, quem pode substituir quem, e o que sobra desse buraco quando o programa roda.",
]
after = "Bom. Quem produz é `out`, quem consome é `in`, e o que o compilador sabe nem sempre existe na execução."

[techniques.producers-are-out-consumers-are-in]
name = "Produtores são `out`, consumidores são `in`"
desc = "Um tipo que só entrega valores de `T` pode ser `out T`, e então `Fonte<String>` serve onde se pede `Fonte<Any>`. Um tipo que só recebe valores de `T` pode ser `in T`, e o sentido se inverte. Quem faz as duas coisas, como `MutableList`, fica fixo."

[techniques.bounds-say-what-a-type-needs]
name = "Limites dizem o que um tipo precisa"
desc = "Um limite como `T : Comparable<T>` diz o que `T` precisa saber fazer, e só então o corpo pode usar isso. Com mais de um limite, use `where`."

[techniques.erasure-hides-type-arguments-at-runtime]
name = "O apagamento esconde argumentos de tipo na execução"
desc = "Na JVM, `List<String>` e `List<Int>` são a mesma classe quando o programa roda. Um cast para `List<T>` não checa nada, e o erro aparece só quando alguém lê um elemento."
+++

# Classes e funções genéricas

- Uma classe genérica tem um parâmetro de tipo, como `Bau<T>`.
- Quem a usa decide o `T`, e o compilador o confere em cada uso.
- Uma função também pode ter o próprio `<T>`.

## ideia.md

```md
# Classes e funções genéricas
- `class Bau<T>` declara um parâmetro de tipo. Dentro da classe, `T` é um tipo como outro qualquer.
- `Bau("tocha")` fixa `T` em `String`. O compilador infere o tipo a partir do argumento.
- `abrir()` devolve um `T`, então `bau.abrir().length` compila sem cast quando `T` é `String`.
- Uma função genérica põe o `<T>` antes do nome: `fun <T> primeiroOu(...)`.
- Quando a lista é vazia, o `T` não sai do argumento. Aí escreva `emptyList<Int>()` ou deixe outro argumento decidir.
- O mesmo código serve para qualquer `T`, e cada uso continua checado pelo compilador.
- Veja a documentação do Kotlin, "Generics: in, out, where".
```

```notes
3 = "O argumento `\"tocha\"` decide o `T`."
4 = "Sem cast: o tipo de retorno já é `String`."
5 = "O `<T>` de uma função fica antes do nome."
6 = "Uma lista vazia não diz o `T`, então se escreve o tipo."
```

## bau.kt

```kotlin
class Bau<T>(private var conteudo: T) {
    fun abrir(): T = conteudo

    fun trocar(novo: T) {
        conteudo = novo
    }
}

fun <T> primeiroOu(itens: List<T>, padrao: T): T =
    if (itens.isEmpty()) padrao else itens[0]

fun main() {
    val tocha = Bau("tocha")
    println(tocha.abrir().length)
    val ouro = Bau(30)
    ouro.trocar(45)
    println(ouro.abrir() + 1)
    println(primeiroOu(listOf("mapa", "chave"), "nada"))
    println(primeiroOu(emptyList<Int>(), 0))
}
```

```output
5
46
mapa
0
```

```notes
1 = "`T` é escolhido por quem cria o `Bau`."
5 = "`novo` precisa ter o mesmo `T` do baú."
9 = "Uma função com o próprio `<T>`."
14 = "`T` é `String`, então `length` existe."
17 = "`T` é `Int`, então a soma funciona."
19 = "Sem argumentos, o tipo vai escrito: `emptyList<Int>()`."
```

# Limites e where

- Um `T` solto só tem o que todo valor tem.
- Um limite superior, `T : Comparable<T>`, diz o que `T` precisa saber.
- Com mais de um limite, a cláusula `where` os lista.

## ideia.md

```md
# Limites e where
- Sem limite, `T` só tem `toString()`, `equals` e `hashCode`. Comparar dois `T` com `>` não compila.
- `fun <T : Comparable<T>> maior(...)` diz que `T` sabe se comparar consigo mesmo. Agora `a > b` compila.
- `maior(3, 9)` e `maior("ana", "bia")` servem, porque `Int` e `String` são `Comparable`.
- Um tipo que não é `Comparable` é recusado na chamada, não dentro da função.
- Para dois limites ou mais, use `where T : Nomeado, T : Pesado`. O `T` precisa cumprir todos.
- O limite é o contrato: ele diz ao chamador o que passar e ao corpo o que usar.
- Veja em Lambdaria: sem link de Kotlin. Compare com o `T: Serialize` de `encode`, em `crates/shared/src/protocol.rs`. Veja a documentação do Kotlin, "Generics: in, out, where".
```

```notes
3 = "O limite deixa o corpo usar `>`."
6 = "`where` junta todos os limites de `T`."
```

## limites.kt

```kotlin
fun <T : Comparable<T>> maior(a: T, b: T): T = if (a > b) a else b

interface Nomeado {
    val nome: String
}

interface Pesado {
    val peso: Int
}

class Pedra(override val nome: String, override val peso: Int) : Nomeado, Pesado

fun <T> resumo(coisa: T): String where T : Nomeado, T : Pesado =
    "${coisa.nome} pesa ${coisa.peso}"

fun main() {
    println(maior(3, 9))
    println(maior("ana", "bia"))
    println(resumo(Pedra("granito", 12)))
}
```

```output
9
bia
granito pesa 12
```

```notes
1 = "O limite `Comparable<T>` libera o `>`."
13 = "`where` pede os dois contratos ao mesmo tempo."
19 = "`Pedra` cumpre os dois limites."
```

## incidente-limite.log

{{quiz:c2-incident-1}}

# Variância na declaração

- `out T` diz que o tipo só entrega `T`, e `in T` que só recebe.
- Por isso um `List<String>` é um `List<Any>`.
- Um `MutableList<String>` não é um `MutableList<Any>`.

## ideia.md

```md
# Variância na declaração
- `Fonte<out T>` promete que `T` só aparece como saída. Então `Fonte<String>` vale onde se pede `Fonte<Any>`.
- `Destino<in T>` promete que `T` só aparece como entrada. Então `Destino<Any>` vale onde se pede `Destino<String>`.
- Quem aceita qualquer `Any` aceita também uma `String`: por isso o sentido se inverte.
- O `List<out E>` da biblioteca só lê, então `List<String>` é um `List<Any>`.
- `MutableList<E>` lê e escreve, então fica fixo: nenhum dos dois sentidos é seguro.
- Se fosse permitido, alguém guardaria um `Int` por uma visão `MutableList<Any>`, e o dono da lista de `String` quebraria.
- Veja a documentação do Kotlin, "Generics: in, out, where".
```

```notes
2 = "`out`: o tipo só entrega valores de `T`."
3 = "`in`: o tipo só recebe valores de `T`."
6 = "Escrever é o que impede a variância numa lista mutável."
```

```panel
kind = "table"
title = "Variância"
header = ["Declarado como", "Sentido"]
rows = [
  ["`out T`", "produtor: `Fonte<String>` é uma `Fonte<Any>`"],
  ["`in T`", "consumidor: `Destino<Any>` é um `Destino<String>`"],
  ["sem marca", "fixo: nenhum sentido vale"],
]
```

## variancia.kt

```kotlin
interface Fonte<out T> {
    fun pegar(): T
}

interface Destino<in T> {
    fun guardar(item: T)
}

class FonteTexto(private val texto: String) : Fonte<String> {
    override fun pegar(): String = texto
}

class Diario : Destino<Any> {
    override fun guardar(item: Any) {
        println("guardou $item")
    }
}

fun main() {
    val nomes: List<String> = listOf("ana", "bia")
    val coisas: List<Any> = nomes
    println(coisas.size)
    val fonte: Fonte<Any> = FonteTexto("mapa")
    println(fonte.pegar())
    val destino: Destino<String> = Diario()
    destino.guardar("chave")
}
```

```output
2
mapa
guardou chave
```

```notes
1 = "`out T`: `T` só sai, pelo retorno."
5 = "`in T`: `T` só entra, pelo parâmetro."
21 = "Um `List<String>` entra num `List<Any>`."
23 = "`FonteTexto` serve como `Fonte<Any>`."
25 = "O `Diario` aceita `Any`, então aceita `String`."
```

## recusa.kt

```kotlin
fun main() {
    val nomes: MutableList<String> = mutableListOf("ana")
    val coisas: MutableList<Any> = nomes
    coisas.add(42)
    println(nomes[0].length)
}
```

```output
recusa.kt:3:36: error: initializer type mismatch: expected 'MutableList<Any>', actual 'MutableList<String>'.
    val coisas: MutableList<Any> = nomes
                                   ^^^^^
```

```notes
3 = "Recusado: uma lista mutável não troca de tipo."
```

## incidente-variancia.log

{{quiz:c3-incident-1}}

# Variância no uso e projeções

- `out` e `in` também valem num ponto de uso: `MutableList<out T>`.
- Uma projeção com `*` diz que o argumento não importa.
- Você lê o que entrega, e só escreve o que o tipo permite.

## ideia.md

```md
# Variância no uso e projeções
- Uma classe como `MutableList` não pode ser `out`, mas uma função pode pedir só a leitura: `MutableList<out T>`.
- `MutableList<in T>` pede só a escrita: aceita uma lista de `T` ou de um tipo mais geral.
- `mover(origem: MutableList<out T>, destino: MutableList<in T>)` lê de um lado e escreve no outro.
- `MutableList<*>` é uma projeção estrela: o argumento existe, mas você não o conhece.
- Num `MutableList<*>`, ler dá `Any?`, e escrever é recusado, porque o compilador não sabe qual tipo cabe.
- Use `*` quando só o tamanho ou a identidade importam.
- Veja a documentação do Kotlin, "Generics: in, out, where".
```

```notes
2 = "No uso, `out` limita a lista à leitura."
4 = "A função lê de um lado e escreve no outro."
6 = "O que se lê é `Any?`, e nada se escreve."
```

## projecoes.kt

```kotlin
fun <T> mover(origem: MutableList<out T>, destino: MutableList<in T>) {
    for (item in origem) {
        destino.add(item)
    }
}

fun contar(lista: MutableList<*>): Int = lista.size

fun main() {
    val nomes = mutableListOf("ana", "bia")
    val tudo = mutableListOf<Any>(1)
    mover(nomes, tudo)
    println(tudo)
    println(contar(nomes))
    val qualquer: MutableList<*> = nomes
    println(qualquer[0])
}
```

```output
[1, ana, bia]
2
ana
```

```notes
1 = "Lê com `out`, escreve com `in`."
7 = "Uma estrela basta para contar."
12 = "`tudo` aceita as `String` por ser `MutableList<Any>`."
16 = "Ler de uma estrela dá `Any?`."
```

# Extra: apagamento de tipos

- Na JVM, o argumento de tipo some quando o programa roda.
- `List<String>` e `List<Int>` viram a mesma classe.
- Um cast para `List<T>` não tem como conferir os elementos.

## ideia.md

```md
# Extra: apagamento de tipos
- O compilador usa `T` para conferir o código, mas o bytecode guarda só a classe: é o apagamento.
- `lista is List<String>` não compila, porque a execução não tem como distinguir de `List<Int>`. `lista is List<*>` compila.
- `lista as List<T>` compila com um aviso de cast não checado, e não confere elemento nenhum.
- O erro aparece depois, quando alguém lê um elemento com o tipo errado e o compilador insere um cast.
- Esse `ClassCastException` aponta para a leitura, longe do cast que mentiu. Procure o cast não checado.
- Para checar de verdade, confira cada elemento: `lista.filterIsInstance<String>()`.
- Veja a documentação do Kotlin, "Generics: in, out, where".
```

```notes
3 = "`is List<*>` é o que a execução consegue provar."
4 = "O cast não confere nenhum elemento."
6 = "A queda vem da leitura, não do cast."
```

## apagamento.kt

```kotlin
fun main() {
    val textos: List<String> = ArrayList()
    val numeros: List<Int> = ArrayList()
    println(textos.javaClass == numeros.javaClass)
    val mistura: List<Any> = listOf("a", 1, "b")
    println(mistura is List<*>)
    println(mistura.filterIsInstance<String>())
}
```

```output
true
true
[a, b]
```

```notes
4 = "As duas listas têm a mesma classe na execução."
6 = "Só a forma da lista pode ser checada."
7 = "Esta checa cada elemento."
```

## queda_tardia.kt

```kotlin
fun <T> lerTodos(brutos: List<Any>): List<T> {
    @Suppress("UNCHECKED_CAST")
    return brutos as List<T>
}

fun main() {
    val nomes: List<String> = lerTodos(listOf(1, 2, 3))
    println(nomes.size)
    val primeiro: String = nomes[0]
    println(primeiro)
}
```

```output
3
Exception in thread "main" java.lang.ClassCastException: class java.lang.Integer cannot be cast to class java.lang.String (java.lang.Integer and java.lang.String are in module java.base of loader 'bootstrap')
	at Queda_tardiaKt.main(queda_tardia.kt:9)
	at Queda_tardiaKt.main(queda_tardia.kt)
```

```notes
3 = "O cast passa: ele não olha os elementos."
8 = "O tamanho funciona, e o erro ainda não aconteceu."
9 = "A queda vem na leitura, depois do cast."
```

## incidente-queda.log

{{quiz:c5-incident-1}}

## armadilha-lista.kt

{{quiz:c5-trap-1}}
