+++
title = "Chamando Java a partir do Kotlin"
npc = "Mestre Celso Vau"
hello = [
  "Bem-vindo ao vau, viajante. Numa margem fica o Kotlin, que anota quem pode ser nulo. Na outra fica o Java, que não anotou nada, e tudo o que você precisa está lá.",
  "Vou lhe ensinar a atravessar sem se molhar: a chamar Java como se fosse Kotlin, a distinguir o que o compilador não sabe e a dizer isso em voz alta na borda.",
]
after = "Muito bem. Você atravessa o vau com os tipos escritos, e o que o Java não promete deixa de ser surpresa."

[techniques.annotate-nullability-at-the-java-edge]
name = "Anote a anulabilidade na borda Java"
desc = "No lado Java, `@NullMarked` torna todo tipo sem anotação não nulo e `@Nullable` marca as exceções. O Kotlin lê as anotações e mostra `T` ou `T?` no lugar de um tipo de plataforma."

[techniques.make-platform-types-explicit]
name = "Torne os tipos de plataforma explícitos logo"
desc = "O retorno de um método Java tem o tipo de plataforma `T!`, que o compilador não confere. Escreva `T?` ou `T` onde o valor entra no seu código, e a checagem acontece na borda, não longe dela."

[techniques.sam-conversion-for-java-callbacks]
name = "Use a conversão SAM nos callbacks Java"
desc = "Uma interface Java com um só método abstrato recebe uma lambda do Kotlin, direto ou como `Runnable { ... }`. Não é preciso criar um objeto anônimo."

[techniques.catch-what-java-throws]
name = "Capture o que o Java lança"
desc = "O Kotlin não tem exceções verificadas, então o compilador nunca pede um `try`. Leia o `throws` do método Java e capture as exceções que você sabe tratar, ou elas sobem como exceções comuns."
+++

# Classes Java como o Kotlin as vê

- O Kotlin chama classes do JDK direto, sem camada intermediária e sem `new`.
- Um par getter e setter do Java vira uma propriedade.
- Membros estáticos são chamados pelo nome da classe.

## ideia.md

```md
# Classes Java como o Kotlin as vê
- Toda classe Java no classpath, do JDK ou de uma biblioteca, pode ser importada e usada no Kotlin. São as mesmas classes que o Java usa: não existe camada de conversão.
- Um método Java `getName()` é lido como a propriedade `name`, e um par `getName()` e `setName(...)` é um `var`. Um getter sozinho dá um `val`.
- Um getter booleano escrito `isDaemon()` mantém o nome como a propriedade `isDaemon`, e o setter `setDaemon(...)` escreve nela.
- Um construtor é chamado como uma função, sem `new`: `ArrayList<String>()`.
- Um método ou campo estático é alcançado pela classe: `Integer.parseInt("42")`, `Integer.MAX_VALUE`.
- Um exemplo tem um só arquivo, então a lição não pode trazer um `.java` próprio. Os exemplos usam classes que vêm com o JDK.
- Compare a trilha Java: o mestre `kotlin-for-java` ensina a mesma fronteira do lado do Java.
```

```notes
4 = "`isDaemon()` vira uma propriedade chamada `isDaemon`, não `daemon`."
5 = "Sem `new`: um construtor parece uma chamada de função."
```

## propriedades.kt

```kotlin
import java.io.File

fun main() {
    val operario = Thread { }
    operario.name = "carregador"
    operario.isDaemon = true
    operario.priority = 7
    println("${operario.name} daemon=${operario.isDaemon} prioridade=${operario.priority}")

    val relatorio = File("/var/dados/relatorio.txt")
    println("${relatorio.name} fica em ${relatorio.parent}")
    println("absoluto: ${relatorio.isAbsolute}")
}
```

```output
carregador daemon=true prioridade=7
relatorio.txt fica em /var/dados
absoluto: true
```

```notes
5 = "`setName(...)` se escreve como uma atribuição."
6 = "O getter `is` e seu setter viram um só `var`."
11 = "`getParent()` é lido como a propriedade `parent`."
12 = "`File` só tem o getter `isAbsolute()`, então é uma propriedade só de leitura."
```

## estaticos.kt

```kotlin
import java.time.LocalDate
import java.util.ArrayList

fun main() {
    val total = Integer.parseInt("42") + Integer.MAX_VALUE.toLong()
    println("total: $total")
    println("floorMod: ${Math.floorMod(-7, 3)}")

    val dia = LocalDate.of(2026, 12, 21).dayOfWeek
    println("dia: $dia")

    val nomes = ArrayList<String>()
    nomes.add("Ana")
    nomes.add("Bruno")
    println("nomes: $nomes, tamanho ${nomes.size}")
}
```

```output
total: 2147483689
floorMod: 2
dia: MONDAY
nomes: [Ana, Bruno], tamanho 2
```

```notes
5 = "Membros estáticos se alcançam pelo nome da classe."
9 = "`getDayOfWeek()` é a propriedade `dayOfWeek`."
12 = "`ArrayList` é chamada como uma função, sem `new`."
```

# Tipos de plataforma

- Um tipo Java não diz nada sobre nulo, então o Kotlin o escreve `String!`.
- `T!` é um tipo de plataforma: você pode usá-lo como `T` ou como `T?`, e o compilador não confere qual.
- A checagem acontece onde você escolhe: na atribuição, ou depois, no primeiro uso.

## ideia.md

````md
# Tipos de plataforma
- O código Java não diz ao Kotlin se um valor pode ser nulo. Para um retorno Java `String`, o Kotlin não sabe se o valor é `String` ou `String?`, então dá o tipo `String!`, um tipo de plataforma.
- Você nunca escreve `String!`. Ele aparece em mensagens de erro e em dicas da IDE.
- Com um tipo de plataforma o compilador deixa fazer as duas coisas: chamar `.length` direto, ou usar `?.`. Ele não confere nada, porque não sabe nada.
- Se você declara o tipo, `val zona: String = ...`, o Kotlin insere uma checagem naquela linha, e um nulo para o programa ali com uma `NullPointerException` que nomeia a chamada Java.
- Se você deixa o tipo ser inferido, o valor continua `String!`, e o nulo só estoura quando alguém o desreferencia, talvez em outra função ou em outro arquivo.

```java
// O que o lado Java diz: nada sobre nulo.
public static String getProperty(String key)
```

````

```notes
4 = "As duas formas compilam, porque nada se sabe."
6 = "Um tipo inferido a põe no primeiro uso, onde quer que seja."
```

## plataforma.kt

```kotlin
fun main() {
    val zona = System.getProperty("lambdaria.zona")
    println("zona: $zona")
    println("tamanho: ${zona?.length}")
    println("ou padrao: ${zona ?: "norte"}")
    val casa = System.getProperty("user.home")
    println("casa definida: ${casa != null}")
}
```

```output
zona: null
tamanho: null
ou padrao: norte
casa definida: true
```

```notes
2 = "O tipo de `zona` é `String!`, e a propriedade não está definida."
```

## borda_falha.kt

```kotlin
fun main() {
    println("lendo a zona")
    val zona: String = System.getProperty("lambdaria.zona")
    println("a zona tem ${zona.length} letras")
}
```

```output
lendo a zona
Exception in thread "main" java.lang.NullPointerException: getProperty(...) must not be null
	at Borda_falhaKt.main(borda_falha.kt:3)
	at Borda_falhaKt.main(borda_falha.kt)
```

```notes
3 = "O `String` declarado faz o Kotlin conferir o valor nesta linha."
```

## guardado.kt

```kotlin
class Registro {
    val zona = System.getProperty("lambdaria.zona")

    fun rotulo(): String = "zona-" + zona.uppercase()
}

fun main() {
    val registro = Registro()
    println("registro pronto")
    try {
        println(registro.rotulo())
    } catch (e: NullPointerException) {
        println("falhou depois: ${e::class.simpleName}")
    }
}
```

```output
registro pronto
falhou depois: NullPointerException
```

```notes
2 = "Nenhum tipo é escrito, então a propriedade é `String!`."
4 = "O nulo só aparece aqui, quando `uppercase` é chamado."
```

## armadilha-guardado.kt

{{quiz:c2-trap-1}}

# Anotações de anulabilidade

- `@Nullable` e `@NonNull`, do JSpecify, dizem o que o Java não disse.
- `@NullMarked` torna não nulo todo tipo dentro dele, a menos que marcado.
- O Kotlin as lê e mostra `T?` ou `T` no lugar de `T!`.

## ideia.md

````md
# Anotações de anulabilidade
- O Java pode dizer o que quer com anotações. O JSpecify é um conjunto padrão: `@Nullable` num tipo significa que ele pode ser nulo, `@NonNull` que não pode, e `@NullMarked` numa classe ou pacote torna todo tipo dentro dele não nulo, a menos que marcado com `@Nullable`.
- O Kotlin lê essas anotações. Numa classe `@NullMarked`, um `String` do Java vira `String` no Kotlin, e `@Nullable String` vira `String?`. O tipo de plataforma some.
- Um chamador Kotlin que quebra o contrato recebe um erro do compilador, não uma `NullPointerException` tardia: passar `null` a um parâmetro não nulo é recusado, e usar um resultado `String?` sem checar é recusado.
- As anotações são anotações de tipo, então podem ficar numa parte do tipo: `List<@Nullable String>` é uma lista cujos itens podem ser nulos.
- Anotar exige o código Java. Para uma classe que você não pode mudar, escreva o tipo você mesmo na borda.

```java
import org.jspecify.annotations.NullMarked;
import org.jspecify.annotations.Nullable;

@NullMarked
public class Zones {
    public static @Nullable String find(String id) {
        return id.isEmpty() ? null : id;
    }
}
```

````

```notes
2 = "`@NullMarked` inverte o padrão: sem marca significa não nulo."
3 = "Aqui o tipo anotado é lido como `String` ou `String?`."
4 = "Um erro vira erro de compilação."
```

## alvos.kt

```kotlin
import java.lang.annotation.Target
import org.jspecify.annotations.NonNull
import org.jspecify.annotations.NullMarked
import org.jspecify.annotations.Nullable

fun alvosDe(anotacao: Class<out Annotation>): List<String> =
    anotacao.getAnnotation(Target::class.java).value.map { it.name }

fun main() {
    println("Nullable: ${alvosDe(Nullable::class.java)}")
    println("NonNull: ${alvosDe(NonNull::class.java)}")
    println("NullMarked: ${alvosDe(NullMarked::class.java)}")
}
```

```output
Nullable: [TYPE_USE]
NonNull: [TYPE_USE]
NullMarked: [MODULE, PACKAGE, TYPE, METHOD, CONSTRUCTOR]
```

```notes
```

## borda_tipada.kt

```kotlin
fun zonaOuNula(): String? = System.getProperty("lambdaria.zona")

fun descrever(zona: String?): String = when (zona) {
    null -> "nenhuma zona definida"
    else -> "zona ${zona.uppercase()}"
}

fun main() {
    println(descrever(zonaOuNula()))
    println(descrever("norte"))
}
```

```output
nenhuma zona definida
zona NORTE
```

```notes
1 = "A borda declara `String?`, então o valor Java é conferido aqui."
```

## borda_recusa.kt

```kotlin
fun zonaOuNula(): String? = System.getProperty("lambdaria.zona")

fun main() {
    val zona = zonaOuNula()
    println("a zona tem ${zona.length} letras")
}
```

```output
borda_recusa.kt:5:31: error: unsafe call on receiver of nullable type 'String?'. Consider using a safe call '?.' or non-null asserted call '!!.'.
    println("a zona tem ${zona.length} letras")
                              ^
```

```notes
4 = "O tipo é `String?`, como escrito na borda."
```

## incidente-npe.log

{{quiz:c3-incident-1}}

# Conversões SAM, coleções e exceções

- Uma interface Java com um só método aceita uma lambda do Kotlin.
- Coleções Java chegam como coleções mutáveis do Kotlin, e algumas se recusam a mudar.
- O Kotlin não tem exceções verificadas: nada obriga um `try`.

## ideia.md

```md
# Conversões SAM, coleções e exceções
- Uma interface SAM (método abstrato único), como `Runnable`, `Comparator` ou `Callable`, pode ser escrita como lambda onde um método Java a pede: `Collections.sort(nomes) { a, b -> ... }`.
- Para criar o objeto isolado, nomeie o tipo antes da lambda: `Runnable { ... }`, `Function<String, String> { ... }`.
- O último parâmetro de um método Java pode receber a lambda fora dos parênteses, como em qualquer função Kotlin.
- Um `ArrayList` do Java é uma `MutableList` do Kotlin, e um `HashMap` é um `MutableMap`. A `List` do Kotlin é a visão só de leitura da mesma coisa.
- Uma coleção Java pode se recusar a mudar: `Arrays.asList` permite `set` mas não `add`, e `List.of` não permite nenhum dos dois. As duas são `MutableList` no Kotlin, então a recusa é uma `UnsupportedOperationException` em tempo de execução.
- `HashMap.get` devolve o valor ou `null`, e no Kotlin `mapa[chave]` dá um valor anulável.
- Métodos Java declaram exceções verificadas com `throws`. O Kotlin não as tem: você pode chamar esse método sem `try` e sem `throws`, e a exceção sobe como qualquer outra.
```

```notes
2 = "Lambda no lugar de um objeto, quando a interface tem um só método."
3 = "Um nome de tipo antes da lambda cria o objeto isolado."
6 = "O compilador não vê que uma lista recusa `add`."
8 = "Nada obriga um `try`."
```

## sam.kt

```kotlin
import java.util.Collections
import java.util.concurrent.Callable
import java.util.function.Function

fun main() {
    val nomes = mutableListOf("Carolina", "Ana", "Bruno")
    Collections.sort(nomes) { a, b -> a.length - b.length }
    println("por tamanho: $nomes")

    val tarefa = Runnable { println("rodando a tarefa") }
    tarefa.run()

    val gritar = Function<String, String> { it.uppercase() + "!" }
    println(gritar.apply("ola"))

    val resposta = Callable { 6 * 7 }
    println("callable: ${resposta.call()}")
}
```

```output
por tamanho: [Ana, Bruno, Carolina]
rodando a tarefa
OLA!
callable: 42
```

```notes
7 = "A lambda vira o `Comparator` que `Collections.sort` pede."
10 = "`Runnable { ... }` cria o objeto isolado."
16 = "`Callable` devolve um valor, e a última expressão da lambda é ele."
```

## colecoes.kt

```kotlin
import java.util.Arrays
import java.util.HashMap

fun main() {
    val estoque = HashMap<String, Int>()
    estoque["corda"] = 3
    val lampada: Int? = estoque["lampada"]
    println("lampada: $lampada, corda: ${estoque["corda"]}")

    val fixa: MutableList<String> = Arrays.asList("a", "b")
    fixa[0] = "z"
    println("trocar funciona: $fixa")
    try {
        fixa.add("c")
    } catch (e: UnsupportedOperationException) {
        println("adicionar falhou: ${e::class.simpleName}")
    }

    val selada: MutableList<String> = java.util.List.of("x", "y")
    try {
        selada.add("w")
    } catch (e: UnsupportedOperationException) {
        println("adicionar falhou: ${e::class.simpleName}")
    }
}
```

```output
lampada: null, corda: 3
trocar funciona: [z, b]
adicionar falhou: UnsupportedOperationException
adicionar falhou: UnsupportedOperationException
```

```notes
7 = "`estoque[...]` para uma chave ausente dá `null`, então o tipo é `Int?`."
10 = "`Arrays.asList` tem tamanho fixo."
```

## verificadas.kt

```kotlin
import java.io.IOException
import java.nio.file.Files
import java.nio.file.Path

fun lerPrimeiraLinha(caminho: String): String = Files.readAllLines(Path.of(caminho)).first()

fun main() {
    Thread.sleep(10)
    println("dormiu sem try")
    try {
        println(lerPrimeiraLinha("/inexistente/lambdaria.txt"))
    } catch (e: IOException) {
        println("pegou ${e::class.simpleName}: ${e.message}")
    }
}
```

```output
dormiu sem try
pegou NoSuchFileException: /inexistente/lambdaria.txt
```

```notes
5 = "Isto lê um arquivo e pode lançar `IOException`: nenhum `throws` é escrito."
11 = "Uma subclasse de `IOException` aqui, para um arquivo que não existe."
12 = "O catch é para um caso que você sabe tratar."
```

# Extra: Optional e streams

- Um `Optional` do Java é uma caixa que guarda um valor ou nada.
- Na borda, transforme-o num anulável do Kotlin com `getOrNull()`.
- Um `Stream` do Java funciona no Kotlin, e as coleções do Kotlin muitas vezes fazem o mesmo.

## ideia.md

```md
# Extra: Optional e streams
- Um método Java pode devolver `Optional<T>` em vez de um anulável. No Kotlin ele é um objeto comum, com `isPresent`, `get()`, `orElse(...)` e `map { ... }`.
- `orElse(null)` devolve um tipo de plataforma, `T!`. É um nulo na borda, como no capítulo de tipos de plataforma.
- `getOrNull()`, de `kotlin.jvm.optionals`, transforma o `Optional` direto em `T?`, então a borda fica explícita.
- Uma função Kotlin que devolve `T?` é mais simples que uma que devolve `Optional<T>`: escreva a versão Kotlin para quem chama do Kotlin, e converta a do Java na borda.
- `stream()` numa coleção Java dá um `Stream`, e suas lambdas seguem a regra SAM. `Collectors` e `IntStream` funcionam como no Java.
- As coleções do Kotlin têm `filter`, `map`, `groupBy` e mais, sem `stream()` e sem `collect`. Use um stream Java quando uma API Java pedir um.
```

```notes
3 = "`orElse(null)` devolve `T!`."
4 = "`getOrNull()` dá um `T?`."
6 = "Um pipeline de stream, com uma lambda por etapa."
```

## opcional.kt

```kotlin
import java.util.Optional
import kotlin.jvm.optionals.getOrNull

fun buscarPreco(item: String): Optional<Int> =
    if (item == "corda") Optional.of(30) else Optional.empty()

fun main() {
    val corda = buscarPreco("corda")
    val lampada = buscarPreco("lampada")
    println("corda: ${corda.orElse(-1)}, lampada: ${lampada.orElse(-1)}")

    val nua = lampada.orElse(null)
    println("orElse(null) devolve: $nua")

    val preco: Int? = lampada.getOrNull()
    println("como Int?: $preco")
    println("dobrado: ${corda.map { it * 2 }.getOrNull()}")
}
```

```output
corda: 30, lampada: -1
orElse(null) devolve: null
como Int?: null
dobrado: 60
```

```notes
12 = "`orElse(null)` devolve um tipo de plataforma."
15 = "O tipo é escrito na borda: `Int?`."
17 = "`map` funciona no `Optional`, e `getOrNull()` sai da caixa."
```

## fluxos.kt

```kotlin
import java.util.stream.Collectors
import java.util.stream.IntStream

fun main() {
    val palavras = listOf("lanterna", "corda", "mapa", "bussola")

    val longas = palavras.stream()
        .filter { it.length > 4 }
        .map { it.uppercase() }
        .collect(Collectors.toList())
    println("fluxo: $longas")

    val igual = palavras.filter { it.length > 4 }.map { it.uppercase() }
    println("igual ao Kotlin: ${longas == igual}")

    val soma = IntStream.rangeClosed(1, 5).sum()
    println("soma: $soma")

    val agrupadas = palavras.stream().collect(Collectors.groupingBy { it.length })
    println("agrupadas: ${agrupadas.toSortedMap()}")
}
```

```output
fluxo: [LANTERNA, CORDA, BUSSOLA]
igual ao Kotlin: true
soma: 15
agrupadas: {4=[mapa], 5=[corda], 7=[bussola], 8=[lanterna]}
```

```notes
7 = "Um stream começa com `stream()` e termina num `collect`."
13 = "O mesmo pipeline com as funções do Kotlin dispensa o `collect`."
16 = "`IntStream` é um stream Java de ints primitivos."
19 = "`groupingBy` também recebe uma lambda."
```

## incidente-cupom.log

{{quiz:c5-incident-1}}

## incidente-lista.log

{{quiz:c5-incident-2}}
