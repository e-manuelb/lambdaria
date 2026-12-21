+++
title = "Inline, reified e sequências"
npc = "Mestre Ildo Embute"
hello = [
  "Seja bem-vindo, viajante. Nesta oficina toda chamada tem um preço, e o ofício é saber quando vale a pena pagá-lo.",
  "Vou lhe mostrar o que o `inline` copia, como o `reified` mantém um tipo vivo e por que uma cadeia longa pode fazer muito mais trabalho do que parece.",
]
after = "Muito bem. Você sabe o que o compilador copia, que tipo sobrevive até a execução e quando uma cadeia deve andar um elemento por vez."

[techniques.inline-for-lambda-heavy-helpers]
name = "Use `inline` nos auxiliares cheios de lambdas"
desc = "Um auxiliar pequeno que recebe lambdas, chamado num ponto quente, paga uma chamada e um objeto de função por lambda (uma que captura é nova a cada execução). `inline` copia o auxiliar e a lambda para dentro de quem chama, e uma lambda inline ainda pode dar `return` na função de fora."

[techniques.reified-instead-of-class-argument]
name = "Use `reified` em vez de passar uma `Class`"
desc = "Uma função `inline` com `reified T` usa o `T` em tempo de execução com `is`, `as` e `T::class`. Quem chama escreve `escolher<String>(itens)`, e não `escolher(itens, String::class.java)`."

[techniques.sequences-for-long-chains]
name = "Sequências para cadeias longas em entradas grandes"
desc = "Uma cadeia de `List` percorre a lista inteira em cada passo e cria uma lista nova a cada um. Uma `Sequence` leva um elemento de cada vez por todos os passos e pode parar cedo, sem lista no meio."

[techniques.primitive-arrays-instead-of-boxed]
name = "Arranjos primitivos em vez de encaixotados"
desc = "`List<Int>` e `Array<Int>` guardam objetos `Integer`, enquanto `IntArray` guarda valores `int` simples num só bloco. Para um bloco grande de números, o arranjo primitivo poupa memória e o encaixotamento."
+++

# O que o inline copia

- Chamar uma função que recebe uma lambda passa um objeto de função e roda o corpo atrás de uma chamada.
- `inline` copia o corpo da função, e o corpo da lambda, para cada lugar que a chama.
- `javap -c -p` mostra a diferença: com `inline` quem chama guarda a cópia e não faz chamada.

## ideia.md

```md
# O que o inline copia
- Uma chamada comum a uma função que recebe uma lambda entrega um objeto de função, e o corpo roda atrás de uma chamada.
- `inline` manda o compilador copiar o corpo da função, e o corpo da lambda que você passa, para cada lugar que a chama.
- A chamada e o objeto de função somem de quem chama. A função continua existindo como método, para quem não puder embuti-la, como as listagens mostram.
- O preço é o tamanho: cada ponto de chamada ganha a própria cópia, então embuta só auxiliares pequenos que recebem lambdas.
- Uma função sem parâmetro lambda ganha pouco com `inline`.
- Leia as duas listagens lado a lado: com `inline`, `saudar` guarda o `println` duas vezes e nunca chama `duasVezes`. Sem ele, `saudar` cria um objeto de função e chama `duasVezes` com ele.
- Veja a documentação do Kotlin, "Inline functions".
```

```notes
4 = "A função continua como método também."
6 = "Sem parâmetro lambda, sem ganho."
```

## copia.kt

```kotlin
inline fun duasVezes(acao: () -> Unit) {
    acao()
    acao()
}

fun saudar() {
    duasVezes { println("oi") }
}
```

```output
Compiled from "copia.kt"
public final class CopiaKt {
  public static final void duasVezes(kotlin.jvm.functions.Function0<kotlin.Unit>);
    Code:
         0: aload_0
         1: ldc           #10                 // String acao
         3: invokestatic  #16                 // Method kotlin/jvm/internal/Intrinsics.checkNotNullParameter:(Ljava/lang/Object;Ljava/lang/String;)V
         6: iconst_0
         7: istore_1
         8: aload_0
         9: invokeinterface #22,  1           // InterfaceMethod kotlin/jvm/functions/Function0.invoke:()Ljava/lang/Object;
        14: pop
        15: aload_0
        16: invokeinterface #22,  1           // InterfaceMethod kotlin/jvm/functions/Function0.invoke:()Ljava/lang/Object;
        21: pop
        22: return

  public static final void saudar();
    Code:
         0: iconst_0
         1: istore_0
         2: iconst_0
         3: istore_1
         4: ldc           #29                 // String oi
         6: getstatic     #35                 // Field java/lang/System.out:Ljava/io/PrintStream;
         9: swap
        10: invokevirtual #41                 // Method java/io/PrintStream.println:(Ljava/lang/Object;)V
        13: nop
        14: nop
        15: iconst_0
        16: istore_1
        17: ldc           #29                 // String oi
        19: getstatic     #35                 // Field java/lang/System.out:Ljava/io/PrintStream;
        22: swap
        23: invokevirtual #41                 // Method java/io/PrintStream.println:(Ljava/lang/Object;)V
        26: nop
        27: nop
        28: nop
        29: return
}
```

```notes
1 = "`inline` pede que o compilador copie este corpo em cada quem chama."
7 = "Na listagem, `saudar` guarda duas cópias do `println` e nenhuma chamada a `duasVezes`."
```

## chamada.kt

```kotlin
fun duasVezes(acao: () -> Unit) {
    acao()
    acao()
}

fun saudar() {
    duasVezes { println("oi") }
}
```

```output
Compiled from "chamada.kt"
public final class ChamadaKt {
  public static final void duasVezes(kotlin.jvm.functions.Function0<kotlin.Unit>);
    Code:
         0: aload_0
         1: ldc           #10                 // String acao
         3: invokestatic  #16                 // Method kotlin/jvm/internal/Intrinsics.checkNotNullParameter:(Ljava/lang/Object;Ljava/lang/String;)V
         6: aload_0
         7: invokeinterface #22,  1           // InterfaceMethod kotlin/jvm/functions/Function0.invoke:()Ljava/lang/Object;
        12: pop
        13: aload_0
        14: invokeinterface #22,  1           // InterfaceMethod kotlin/jvm/functions/Function0.invoke:()Ljava/lang/Object;
        19: pop
        20: return

  public static final void saudar();
    Code:
         0: invokedynamic #42,  0             // InvokeDynamic #0:invoke:()Lkotlin/jvm/functions/Function0;
         5: invokestatic  #44                 // Method duasVezes:(Lkotlin/jvm/functions/Function0;)V
         8: return

  private static final kotlin.Unit saudar$lambda$0();
    Code:
         0: ldc           #46                 // String oi
         2: getstatic     #52                 // Field java/lang/System.out:Ljava/io/PrintStream;
         5: swap
         6: invokevirtual #58                 // Method java/io/PrintStream.println:(Ljava/lang/Object;)V
         9: getstatic     #64                 // Field kotlin/Unit.INSTANCE:Lkotlin/Unit;
        12: areturn
}
```

```notes
1 = "Sem `inline`, `duasVezes` é um método comum que recebe um objeto de função."
7 = "A lambda vira um objeto de função criado por um `invokedynamic`, e `saudar` chama `duasVezes` com ele."
```

# Retornos em lambdas inline

- Um `return` dentro de uma lambda inline sai da função que a chamou, não só da lambda.
- `return@forEach` sai só da volta atual, e `crossinline` proíbe o `return` não local.
- `noinline` mantém um parâmetro lambda como objeto de verdade, que pode ser guardado.

## ideia.md

```md
# Retornos em lambdas inline
- A lambda que você passa a uma função `inline` é copiada para quem chama, então um `return` simples dentro dela retorna de quem chama. Isso é um retorno não local.
- `forEach`, `map` e `let` da stdlib são inline, e por isso permitem. Em `primeiroNegativo`, o `return` encerra a função inteira assim que acha um número negativo.
- `return@forEach` sai só da volta atual da lambda, como um `continue` num laço.
- Uma lambda que não roda no lugar, como uma chamada dentro de um `Runnable` em outra thread, poderia retornar depois que quem chama já foi embora. `crossinline` marca esse parâmetro, e um `return` dentro dele é recusado pelo compilador.
- `noinline` marca um parâmetro lambda que não é copiado. Ele continua um objeto de verdade, que dá para guardar ou repassar, enquanto os outros parâmetros lambda seguem embutidos.
- Antes de escrever `return` numa lambda, pergunte de qual função ele sai.
- Veja a documentação do Kotlin, "Inline functions" e "Returns and jumps".
```

```notes
2 = "O `return` é copiado para quem chama."
5 = "O compilador recusa um `return` que poderia sobreviver a quem chama."
```

## saida.kt

```kotlin
fun primeiroNegativo(valores: List<Int>): Int? {
    valores.forEach { valor ->
        if (valor < 0) return valor
    }
    return null
}

fun somarSemNegativos(valores: List<Int>): Int {
    var total = 0
    valores.forEach { valor ->
        if (valor < 0) return@forEach
        total += valor
    }
    return total
}

fun main() {
    println(primeiroNegativo(listOf(4, 7, -2, 9)))
    println(primeiroNegativo(listOf(1, 2, 3)))
    println(somarSemNegativos(listOf(4, 7, -2, 9)))
}
```

```output
-2
null
20
```

```notes
3 = "Este `return` sai de `primeiroNegativo`, não só da lambda."
11 = "`return@forEach` encerra só esta volta da lambda."
```

## escapa.kt

```kotlin
inline fun rodarDepois(crossinline acao: () -> Unit): Runnable {
    return Runnable { acao() }
}

fun main() {
    val tarefa = rodarDepois { return }
    tarefa.run()
}
```

```output
escapa.kt:6:32: error: 'return' is prohibited here.
    val tarefa = rodarDepois { return }
                               ^^^^^^
```

```notes
1 = "`crossinline` proíbe um `return` que saia de quem chama."
2 = "A lambda roda depois, dentro de um `Runnable`, talvez quando `main` já acabou."
6 = "O compilador recusa o `return` aqui."
```

## guarda.kt

```kotlin
val guardadas = mutableListOf<() -> String>()

inline fun lembrar(noinline retorno: () -> String, montar: () -> String): String {
    guardadas.add(retorno)
    return montar()
}

fun main() {
    val montado = lembrar({ "primeiro" }) { "segundo" }
    println(montado)
    println(guardadas.map { it() })
}
```

```output
segundo
[primeiro]
```

```notes
3 = "`noinline` mantém `retorno` como objeto de verdade, então pode ser guardado. `montar` continua embutida."
4 = "Guardar só é permitido porque ele não foi embutido."
11 = "A lambda guardada roda depois que `lembrar` já retornou."
```

## armadilha-retorno.kt

{{quiz:c2-trap-1}}

# reified em vez de uma Class

- Na JVM um `T` genérico é apagado, então `valor is T` não compila.
- O jeito antigo passa uma `Class<T>` e chama `isInstance` e `cast`.
- `inline fun <reified T>` mantém o `T` como tipo de verdade na cópia de cada ponto de chamada.

## ideia.md

```md
# reified em vez de uma Class
- Na JVM o `T` de uma função genérica é apagado: dentro do corpo não há `T` para olhar, então `valor is T` não compila, como o exemplo só de compilação mostra.
- O conserto antigo é passar o tipo como um argumento `Class<T>` e chamar `isInstance` e `cast`. Todo chamador precisa escrever `String::class.java`.
- `inline fun <reified T>` mantém o `T` como tipo de verdade na cópia feita em cada ponto de chamada, e assim `is T`, `as T` e `T::class` funcionam.
- Quem chama escreve `escolher<String>(itens)`, ou deixa o compilador inferir o tipo.
- `reified` exige `inline`, porque só um corpo embutido é compilado com o tipo real. Uma função que não é inline não pode ter parâmetro `reified`, e o Java não consegue chamar uma função reificada.
- Compare com o Rust do Lambdaria: o mestre C1 `content/rust/performance/01-rust-zero-cost-and-memory-layout` ensina a monomorfização, uma cópia da função genérica para cada tipo. Uma função `reified` também ganha uma cópia para cada ponto de chamada, e o custo é o mesmo: tamanho de código.
- Veja a documentação do Kotlin, "Inline functions".
```

```notes
3 = "O argumento `Class` é o jeito antigo."
5 = "O tipo faz parte da chamada, entre os sinais de menor e maior."
```

## apagado.kt

```kotlin
fun <T> ehDoTipo(valor: Any): Boolean = valor is T

fun main() {
    println(ehDoTipo<String>("machado"))
}
```

```output
apagado.kt:1:50: error: cannot check for instance of erased type 'T (of fun <T> ehDoTipo)'.
fun <T> ehDoTipo(valor: Any): Boolean = valor is T
                                                 ^
```

```notes
1 = "Sem `reified`, o `T` é apagado: não há contra o que comparar."
```

## comclasse.kt

```kotlin
fun <T : Any> escolher(itens: List<Any>, tipo: Class<T>): List<T> =
    itens.filter { tipo.isInstance(it) }.map { tipo.cast(it) }

fun main() {
    val saco: List<Any> = listOf("machado", 3, "corda", 9, 2.5)
    println(escolher(saco, String::class.java))
    println(escolher(saco, Number::class.java))
}
```

```output
[machado, corda]
[3, 9, 2.5]
```

```notes
1 = "O tipo viaja como um argumento `Class`."
6 = "Todo chamador precisa escrever `String::class.java`."
```

## reificado.kt

```kotlin
inline fun <reified T> escolher(itens: List<Any>): List<T> =
    itens.filter { it is T }.map { it as T }

inline fun <reified T> nomeDe(): String = T::class.simpleName ?: "?"

fun main() {
    val saco: List<Any> = listOf("machado", 3, "corda", 9, 2.5)
    println(escolher<String>(saco))
    println(escolher<Number>(saco))
    println(nomeDe<Double>())
}
```

```output
[machado, corda]
[3, 9, 2.5]
Double
```

```notes
1 = "`reified` é permitido porque a função é `inline`: cada chamada ganha uma cópia compilada com o `T` real."
2 = "`is T` e `as T` funcionam no corpo."
4 = "`T::class` também funciona, o que um `T` comum não permitiria."
8 = "O tipo vai entre os sinais de menor e maior, sem argumento `Class`."
```

# Sequence ou List

- Cada passo de uma `List` percorre todos os elementos e cria uma lista nova antes do passo seguinte.
- Uma `Sequence` é preguiçosa: nada roda até uma operação terminal pedir, e cada elemento passa por todos os passos.
- Contar os elementos que cada passo toca mostra a diferença sem nenhuma medida de tempo.

## ideia.md

```md
# Sequence ou List
- Cada passo de uma cadeia de `List` percorre todos os elementos e cria uma lista nova antes do passo seguinte.
- Uma `Sequence` é preguiçosa: os passos não fazem nada até uma operação terminal como `toList()`, `first()` ou `sum()` pedir elementos.
- Aí cada elemento passa por todos os passos antes de o próximo começar, e a operação terminal pode parar cedo. `take(3)` para de pedir depois do terceiro resultado.
- Os exemplos contam toques, porque as contagens são iguais em toda execução e os tempos não são.
- O ganho é real numa entrada grande, ou quando a cadeia para cedo. Numa lista curta, ou numa cadeia que precisa ver tudo, uma `List` basta e é mais simples.
- `asSequence()` inicia uma sequência e `toList()` a encerra. Sem operação terminal, ela nunca roda.
- Veja a documentação do Kotlin, "Sequences".
```

```notes
4 = "Por elemento, não por passo."
5 = "Contagens, não medidas de tempo."
```

## ansiosa.kt

```kotlin
fun main() {
    var contaFiltro = 0
    var contaMapa = 0
    val resultado = (1..1000).toList()
        .filter { contaFiltro++; it % 2 == 0 }
        .map { contaMapa++; it * 3 }
        .take(3)
    println(resultado)
    println("filter tocou $contaFiltro, map tocou $contaMapa")
}
```

```output
[6, 12, 18]
filter tocou 1000, map tocou 500
```

```notes
4 = "`toList()` cria uma lista de mil números."
5 = "`filter` cria uma lista de 500."
6 = "`map` cria outra lista de 500."
7 = "`take(3)` corta só depois de as duas listas existirem."
```

## preguicosa.kt

```kotlin
fun main() {
    var contaFiltro = 0
    var contaMapa = 0
    val resultado = (1..1000).asSequence()
        .filter { contaFiltro++; it % 2 == 0 }
        .map { contaMapa++; it * 3 }
        .take(3)
        .toList()
    println(resultado)
    println("filter tocou $contaFiltro, map tocou $contaMapa")
}
```

```output
[6, 12, 18]
filter tocou 6, map tocou 3
```

```notes
4 = "`asSequence()` torna os passos preguiçosos."
5 = "`filter` roda só até o terceiro número par."
7 = "`take(3)` para de pedir elementos depois do terceiro resultado."
8 = "`toList()` inicia o trabalho."
```

## semfim.kt

```kotlin
fun main() {
    val passos = sequenceOf(1, 2, 3)
        .filter { println("filter $it"); it != 2 }
        .map { println("map $it"); it * 10 }
    println("fila montada")
    println(passos.toList())
}
```

```output
fila montada
filter 1
map 1
filter 2
filter 3
map 3
[10, 30]
```

```notes
3 = "Declarar os passos não imprime nada."
6 = "Só o `toList()` inicia o trabalho, um elemento por vez."
```

## incidente-copias.log

{{quiz:c4-incident-1}}

# Extra: encaixotamento em código genérico

- Um argumento de tipo genérico é um objeto na JVM, então `List<Int>` guarda objetos `Integer`.
- `IntArray` é um `int[]` de verdade: um bloco de números simples, sem encaixotamento.
- Para um bloco grande de números lido em laços, prefira o arranjo primitivo.

## ideia.md

```md
# Extra: encaixotamento em código genérico
- Um argumento de tipo é sempre um objeto na JVM, então uma `List<Int>` guarda objetos `Integer`, não valores `int` simples.
- Pôr um `Int` na lista o encaixota com `Integer.valueOf`, e ler um o desencaixota com `intValue`. A primeira listagem mostra o desencaixotamento em `somarLista`, e nenhum em `somarArranjo`.
- `IntArray` é um `int[]` de verdade: um bloco de números simples, lido com `iaload`, sem um objeto por elemento.
- `Array<Int>` é um `Integer[]`: um arranjo de objetos. Um `Int?` também é encaixotado, porque um `int` simples não pode ser nulo. O segundo exemplo imprime a classe JVM de cada um.
- Para um bloco grande de números que você lê e escreve em laços, prefira `IntArray`, `LongArray` ou `DoubleArray`, e converta uma vez na borda com `toIntArray()`.
- Para uma lista pequena o encaixotamento custa pouco, e uma `List<Int>` continua sendo a escolha mais clara.
- Veja a documentação do Kotlin, "Arrays".
```

```notes
2 = "Um objeto por elemento."
5 = "`Int?` precisa de uma caixa para guardar nulo."
```

## caixas.kt

```kotlin
fun somarLista(valores: List<Int>): Int {
    var total = 0
    for (v in valores) total += v
    return total
}

fun somarArranjo(valores: IntArray): Int {
    var total = 0
    for (v in valores) total += v
    return total
}
```

```output
Compiled from "caixas.kt"
public final class CaixasKt {
  public static final int somarLista(java.util.List<java.lang.Integer>);
    Code:
         0: aload_0
         1: ldc           #10                 // String valores
         3: invokestatic  #16                 // Method kotlin/jvm/internal/Intrinsics.checkNotNullParameter:(Ljava/lang/Object;Ljava/lang/String;)V
         6: iconst_0
         7: istore_1
         8: aload_0
         9: invokeinterface #22,  1           // InterfaceMethod java/util/List.iterator:()Ljava/util/Iterator;
        14: astore_2
        15: aload_2
        16: invokeinterface #28,  1           // InterfaceMethod java/util/Iterator.hasNext:()Z
        21: ifeq          44
        24: aload_2
        25: invokeinterface #32,  1           // InterfaceMethod java/util/Iterator.next:()Ljava/lang/Object;
        30: checkcast     #34                 // class java/lang/Number
        33: invokevirtual #38                 // Method java/lang/Number.intValue:()I
        36: istore_3
        37: iload_1
        38: iload_3
        39: iadd
        40: istore_1
        41: goto          15
        44: iload_1
        45: ireturn

  public static final int somarArranjo(int[]);
    Code:
         0: aload_0
         1: ldc           #10                 // String valores
         3: invokestatic  #16                 // Method kotlin/jvm/internal/Intrinsics.checkNotNullParameter:(Ljava/lang/Object;Ljava/lang/String;)V
         6: iconst_0
         7: istore_1
         8: iconst_0
         9: istore_2
        10: aload_0
        11: arraylength
        12: istore_3
        13: iload_2
        14: iload_3
        15: if_icmpge     34
        18: aload_0
        19: iload_2
        20: iaload
        21: istore        4
        23: iload_1
        24: iload         4
        26: iadd
        27: istore_1
        28: iinc          2, 1
        31: goto          13
        34: iload_1
        35: ireturn
}
```

```notes
3 = "Cada elemento sai da lista como um `Integer`, e `intValue` o desencaixota."
9 = "Cada elemento é lido direto do `int[]` com `iaload`."
```

## arranjos.kt

```kotlin
fun main() {
    val simples: Int = 5
    val talvez: Int? = 5
    println(simples.javaClass.name)
    println(talvez!!.javaClass.name)
    println(intArrayOf(1, 2).javaClass.simpleName)
    println(arrayOf(1, 2).javaClass.simpleName)
    println(listOf(1, 2)[0].javaClass.name)
}
```

```output
int
java.lang.Integer
int[]
Integer[]
java.lang.Integer
```

```notes
4 = "Um `Int` simples é um `int` da JVM."
5 = "Um `Int?` pode guardar nulo, então é um `java.lang.Integer`."
8 = "Um elemento lido de uma lista também é encaixotado."
```

## incidente-amostras.log

{{quiz:c5-incident-1}}

## incidente-conversao.log

{{quiz:c5-incident-2}}
