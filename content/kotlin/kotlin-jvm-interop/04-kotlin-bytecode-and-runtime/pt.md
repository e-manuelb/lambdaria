+++
title = "Bytecode e o runtime da JVM"
npc = "Mestra Benedita Quente"
hello = [
  "Entre, viajante. Tudo o que você escreve aqui acaba como algo que a JVM lê, e quem nunca olhou isso só adivinha.",
  "Vou lhe ensinar a ler o que o compilador escreveu, a saber o que o runtime acrescenta e a não confiar numa medida tirada cedo demais.",
]
after = "Muito bem. Você lê o bytecode antes de adivinhar, e só mede depois que o runtime esquentou."

[techniques.read-the-bytecode-before-guessing]
name = "Leia o bytecode antes de adivinhar"
desc = "Quando você não sabe o que uma construção custa ou o que o Java vai enxergar, `javap -c -p` mostra o que o compilador escreveu. Olhe antes de discutir de memória."

[techniques.measure-after-warm-up]
name = "Meça depois do aquecimento"
desc = "O JIT só compila o código quente depois de ele rodar muitas vezes, então a primeira execução é lenta e não diz nada do regime estável. Rode rodadas de aquecimento, descarte-as e só então meça várias rodadas."

[techniques.ship-the-kotlin-runtime-once]
name = "Entregue o runtime do Kotlin uma vez só"
desc = "A biblioteca padrão do Kotlin é um jar de que o programa precisa no classpath, e uma cópia basta. Empacotá-la ou sombreá-la duas vezes deixa o jar maior e dá mais trabalho ao carregador de classes."
+++

# Lendo a saída do javap

- `javap -c -p` imprime as instruções de uma classe compilada, um método por vez.
- A JVM trabalha numa pilha, com posições locais numeradas: `iload_1` lê a posição 1, `imul` multiplica os dois valores do topo.
- Um `if` e um `for` são ambos saltos, e um laço de intervalo sobre `Int` não cria objeto `IntRange`.

## ideia.md

```md
# Lendo a saída do javap
- `javap -c -p` imprime uma classe compilada. `-c` mostra as instruções de cada método, e `-p` inclui os membros privados.
- Um método é uma lista de instruções, cada uma com seu deslocamento. As variáveis locais ficam em posições numeradas: num método estático os parâmetros ocupam as primeiras posições, depois vêm as locais.
- A JVM calcula numa pilha. `iload_0` empilha a posição 0, `imul` pega os dois valores do topo e empilha o produto, `istore_2` desempilha para a posição 2, e `ireturn` devolve o topo. A primeira letra é o tipo: `i` para int, `a` para objeto.
- Um comentário depois de `//` diz o que a instrução usa, como um método, um campo ou um texto.
- Um salto como `if_icmple 17` vai para a instrução no deslocamento 17 quando o teste vale. Um `if` é um teste com um salto, e um `for` é um teste com um salto para trás.
- Leia do topo, um método por vez, e procure uma instrução só quando precisar dela.
- Veja a documentação do Kotlin, "Get started with Kotlin/JVM".
```

```notes
3 = "Posições, deslocamentos e uma pilha: três coisas a acompanhar."
6 = "Um salto diz o deslocamento para onde vai."
```

## conta.kt

```kotlin
fun total(preco: Int, quantidade: Int): Int {
    val subtotal = preco * quantidade
    return if (subtotal > 100) subtotal - 10 else subtotal
}
```

```output
Compiled from "conta.kt"
public final class ContaKt {
  public static final int total(int, int);
    Code:
         0: iload_0
         1: iload_1
         2: imul
         3: istore_2
         4: iload_2
         5: bipush        100
         7: if_icmple     17
        10: iload_2
        11: bipush        10
        13: isub
        14: goto          18
        17: iload_2
        18: ireturn
}
```

```notes
2 = "O produto é um `imul` sobre dois ints, guardado numa posição local."
3 = "O `if` vira uma comparação com 100 e dois saltos: `if_icmple` e `goto`."
```

## laco.kt

```kotlin
fun somarAte(limite: Int): Int {
    var total = 0
    for (i in 1..limite) total += i
    return total
}
```

```output
Compiled from "laco.kt"
public final class LacoKt {
  public static final int somarAte(int);
    Code:
         0: iconst_0
         1: istore_1
         2: iconst_1
         3: istore_2
         4: iload_2
         5: iload_0
         6: if_icmpgt     24
         9: iload_1
        10: iload_2
        11: iadd
        12: istore_1
        13: iload_2
        14: iload_0
        15: if_icmpeq     24
        18: iinc          2, 1
        21: goto          9
        24: iload_1
        25: ireturn
}
```

```notes
3 = "O intervalo vira um contador e uma comparação, sem objeto `IntRange`."
```

# No que data classes, companions e when compilam

- Uma `data class` é uma classe comum, e o compilador escreve seus getters, `copy`, `toString`, `hashCode` e `equals`.
- Um `companion object` é uma classe aninhada e um campo estático `Companion`, e `const val` é um campo estático simples.
- Um `when` sobre um tipo selado é uma cadeia de testes `instanceof`.

## ideia.md

```md
# No que data classes, companions e when compilam
- Uma `data class` é uma classe comum. O compilador escreve seus membros: os getters, `componentN`, `copy`, `toString`, `hashCode` e `equals`, como a primeira listagem mostra.
- `copy` tem um gêmeo, `copy$default`, que preenche os argumentos que você deixou de fora a partir do objeto atual.
- Um `companion object` vira uma classe aninhada `Ajuste$Companion` e um campo estático `Companion` que guarda sua única instância. Uma chamada como `Ajuste.padrao()` passa por esse campo.
- Um `const val` vira um campo estático simples, sem getter, e um construtor privado continua privado, com um construtor extra sintético que deixa o companion chamá-lo.
- Um `when` sobre uma classe selada vira uma cadeia de testes `instanceof`, um por ramo. Sem nenhum casamento, o método termina numa chamada que lança `NoWhenBranchMatchedException`.
- Isso é o que o Java enxerga: `getX()`, `Ajuste.Companion.padrao()` e nomes de classe com `$`. O próximo mestre mostra como moldá-los.
- Veja a documentação do Kotlin, "Get started with Kotlin/JVM".
```

```notes
3 = "`copy$default` é onde os argumentos padrão são preenchidos."
6 = "Um teste por ramo."
```

## Ladrilho.kt

```kotlin
data class Ladrilho(val x: Int, val y: Int)
```

```output
Compiled from "Ladrilho.kt"
public final class Ladrilho {
  private final int x;

  private final int y;

  public Ladrilho(int, int);
    Code:
         0: aload_0
         1: invokespecial #9                  // Method java/lang/Object."<init>":()V
         4: aload_0
         5: iload_1
         6: putfield      #13                 // Field x:I
         9: aload_0
        10: iload_2
        11: putfield      #16                 // Field y:I
        14: return

  public final int getX();
    Code:
         0: aload_0
         1: getfield      #13                 // Field x:I
         4: ireturn

  public final int getY();
    Code:
         0: aload_0
         1: getfield      #16                 // Field y:I
         4: ireturn

  public final int component1();
    Code:
         0: aload_0
         1: getfield      #13                 // Field x:I
         4: ireturn

  public final int component2();
    Code:
         0: aload_0
         1: getfield      #16                 // Field y:I
         4: ireturn

  public final Ladrilho copy(int, int);
    Code:
         0: new           #2                  // class Ladrilho
         3: dup
         4: iload_1
         5: iload_2
         6: invokespecial #28                 // Method "<init>":(II)V
         9: areturn

  public static Ladrilho copy$default(Ladrilho, int, int, int, java.lang.Object);
    Code:
         0: iload_3
         1: iconst_1
         2: iand
         3: ifeq          11
         6: aload_0
         7: getfield      #13                 // Field x:I
        10: istore_1
        11: iload_3
        12: iconst_2
        13: iand
        14: ifeq          22
        17: aload_0
        18: getfield      #16                 // Field y:I
        21: istore_2
        22: aload_0
        23: iload_1
        24: iload_2
        25: invokevirtual #32                 // Method copy:(II)LLadrilho;
        28: areturn

  public java.lang.String toString();
    Code:
         0: new           #36                 // class java/lang/StringBuilder
         3: dup
         4: invokespecial #37                 // Method java/lang/StringBuilder."<init>":()V
         7: ldc           #39                 // String Ladrilho(x=
         9: invokevirtual #43                 // Method java/lang/StringBuilder.append:(Ljava/lang/String;)Ljava/lang/StringBuilder;
        12: aload_0
        13: getfield      #13                 // Field x:I
        16: invokevirtual #46                 // Method java/lang/StringBuilder.append:(I)Ljava/lang/StringBuilder;
        19: ldc           #48                 // String , y=
        21: invokevirtual #43                 // Method java/lang/StringBuilder.append:(Ljava/lang/String;)Ljava/lang/StringBuilder;
        24: aload_0
        25: getfield      #16                 // Field y:I
        28: invokevirtual #46                 // Method java/lang/StringBuilder.append:(I)Ljava/lang/StringBuilder;
        31: bipush        41
        33: invokevirtual #51                 // Method java/lang/StringBuilder.append:(C)Ljava/lang/StringBuilder;
        36: invokevirtual #53                 // Method java/lang/StringBuilder.toString:()Ljava/lang/String;
        39: areturn

  public int hashCode();
    Code:
         0: aload_0
         1: getfield      #13                 // Field x:I
         4: invokestatic  #59                 // Method java/lang/Integer.hashCode:(I)I
         7: istore_1
         8: iload_1
         9: bipush        31
        11: imul
        12: aload_0
        13: getfield      #16                 // Field y:I
        16: invokestatic  #59                 // Method java/lang/Integer.hashCode:(I)I
        19: iadd
        20: istore_1
        21: iload_1
        22: ireturn

  public boolean equals(java.lang.Object);
    Code:
         0: aload_0
         1: aload_1
         2: if_acmpne     7
         5: iconst_1
         6: ireturn
         7: aload_1
         8: instanceof    #2                  // class Ladrilho
        11: ifne          16
        14: iconst_0
        15: ireturn
        16: aload_1
        17: checkcast     #2                  // class Ladrilho
        20: astore_2
        21: aload_0
        22: getfield      #13                 // Field x:I
        25: aload_2
        26: getfield      #13                 // Field x:I
        29: if_icmpeq     34
        32: iconst_0
        33: ireturn
        34: aload_0
        35: getfield      #16                 // Field y:I
        38: aload_2
        39: getfield      #16                 // Field y:I
        42: if_icmpeq     47
        45: iconst_0
        46: ireturn
        47: iconst_1
        48: ireturn
}
```

```notes
1 = "Uma linha de código dá o construtor, os getters, `componentN`, `copy`, `toString`, `hashCode` e `equals`."
```

## Ajuste.kt

```kotlin
class Ajuste private constructor(val tentativas: Int) {
    companion object {
        const val TENTATIVAS_PADRAO = 3

        fun padrao(): Ajuste = Ajuste(TENTATIVAS_PADRAO)
    }
}
```

```output
Compiled from "Ajuste.kt"
public final class Ajuste {
  private final int tentativas;

  public static final Ajuste$Companion Companion;

  public static final int TENTATIVAS_PADRAO;

  private Ajuste(int);
    Code:
         0: aload_0
         1: invokespecial #9                  // Method java/lang/Object."<init>":()V
         4: aload_0
         5: iload_1
         6: putfield      #13                 // Field tentativas:I
         9: return

  public final int getTentativas();
    Code:
         0: aload_0
         1: getfield      #13                 // Field tentativas:I
         4: ireturn

  public Ajuste(int, kotlin.jvm.internal.DefaultConstructorMarker);
    Code:
         0: aload_0
         1: iload_1
         2: invokespecial #20                 // Method "<init>":(I)V
         5: return

  static {};
    Code:
         0: new           #25                 // class Ajuste$Companion
         3: dup
         4: aconst_null
         5: invokespecial #28                 // Method Ajuste$Companion."<init>":(Lkotlin/jvm/internal/DefaultConstructorMarker;)V
         8: putstatic     #32                 // Field Companion:LAjuste$Companion;
        11: return
}
```

```notes
1 = "O construtor continua privado, e um sintético deixa o companion chamá-lo."
2 = "O companion vira a classe `Ajuste$Companion` e o campo estático `Companion`."
3 = "`const val` é um campo estático simples, sem getter."
```

## descricao.kt

```kotlin
sealed class Forma
class Circulo(val raio: Int) : Forma()
class Quadrado(val lado: Int) : Forma()

fun descrever(forma: Forma): String = when (forma) {
    is Circulo -> "circulo"
    is Quadrado -> "quadrado"
}
```

```output
Compiled from "descricao.kt"
public final class DescricaoKt {
  public static final java.lang.String descrever(Forma);
    Code:
         0: aload_0
         1: ldc           #9                  // String forma
         3: invokestatic  #15                 // Method kotlin/jvm/internal/Intrinsics.checkNotNullParameter:(Ljava/lang/Object;Ljava/lang/String;)V
         6: aload_0
         7: astore_1
         8: aload_1
         9: instanceof    #17                 // class Circulo
        12: ifeq          20
        15: ldc           #19                 // String circulo
        17: goto          45
        20: aload_1
        21: instanceof    #21                 // class Quadrado
        24: ifeq          32
        27: ldc           #23                 // String quadrado
        29: goto          45
        32: aload_1
        33: invokestatic  #29                 // Method kotlin/internal/ThrowNoWhenBranchMatchedExceptionKt.throwNoWhenBranchMatchedException:(Ljava/lang/Object;)Ljava/lang/Void;
        36: pop
        37: new           #31                 // class kotlin/KotlinNothingValueException
        40: dup
        41: invokespecial #35                 // Method kotlin/KotlinNothingValueException."<init>":()V
        44: athrow
        45: areturn
}
```

```notes
5 = "O `when` vira uma cadeia de testes `instanceof`."
8 = "Sem casamento, o método termina numa chamada que lança `NoWhenBranchMatchedException`."
```

# Lambdas e a biblioteca padrão

- Uma lambda que não é embutida compila para um `invokedynamic`, e seu corpo para um método estático privado.
- `-Xlambdas=class` pede a forma mais antiga, uma classe gerada, para comparar.
- A biblioteca padrão do Kotlin é um jar no classpath, e o programa precisa de uma cópia dela.

## ideia.md

```md
# Lambdas e a biblioteca padrão
- No Kotlin atual, uma lambda que não é embutida compila para um `invokedynamic`: a JVM liga o ponto de chamada na primeira execução. Depois, uma lambda que captura ganha um objeto de função novo a cada execução; as outras são reaproveitadas. O corpo vira um método estático privado da classe do arquivo, aqui `somarBonus$lambda$0`, e um valor capturado como `bonus` chega a ele.
- A opção `-Xlambdas=class`, usada no segundo exemplo, pede a forma antiga: uma classe gerada, aqui `LambdaclasseKt$somarBonus$1`, cujo construtor recebe o valor capturado.
- A biblioteca padrão do Kotlin não faz parte da JVM. Ela é um jar, `kotlin-stdlib`, e o programa a precisa no classpath em tempo de execução. O terceiro exemplo imprime a versão e o jar que achou.
- Entregue um fat jar com uma cópia dela: duas só o engordam.
- Veja a documentação do Kotlin, "Get started with Kotlin/JVM".
```

```notes
2 = "Forma padrão."
3 = "Forma mais antiga, para comparar."
```

## lambda.kt

```kotlin
fun duasVezes(f: (Int) -> Int): Int = f(f(1))

fun somarBonus(): Int {
    val bonus = 5
    return duasVezes { it + bonus }
}
```

```output
Compiled from "lambda.kt"
public final class LambdaKt {
  public static final int duasVezes(kotlin.jvm.functions.Function1<? super java.lang.Integer, java.lang.Integer>);
    Code:
         0: aload_0
         1: ldc           #10                 // String f
         3: invokestatic  #16                 // Method kotlin/jvm/internal/Intrinsics.checkNotNullParameter:(Ljava/lang/Object;Ljava/lang/String;)V
         6: aload_0
         7: aload_0
         8: iconst_1
         9: invokestatic  #22                 // Method java/lang/Integer.valueOf:(I)Ljava/lang/Integer;
        12: invokeinterface #28,  2           // InterfaceMethod kotlin/jvm/functions/Function1.invoke:(Ljava/lang/Object;)Ljava/lang/Object;
        17: invokeinterface #28,  2           // InterfaceMethod kotlin/jvm/functions/Function1.invoke:(Ljava/lang/Object;)Ljava/lang/Object;
        22: checkcast     #30                 // class java/lang/Number
        25: invokevirtual #34                 // Method java/lang/Number.intValue:()I
        28: ireturn

  public static final int somarBonus();
    Code:
         0: iconst_5
         1: istore_0
         2: iload_0
         3: invokedynamic #54,  0             // InvokeDynamic #0:invoke:(I)Lkotlin/jvm/functions/Function1;
         8: invokestatic  #56                 // Method duasVezes:(Lkotlin/jvm/functions/Function1;)I
        11: ireturn

  private static final int somarBonus$lambda$0(int, int);
    Code:
         0: iload_1
         1: iload_0
         2: iadd
         3: ireturn
}
```

```notes
4 = "O `bonus` capturado é passado ao método da lambda como argumento."
5 = "Esta lambda não é embutida: um `invokedynamic` a cria, e seu corpo é o método privado `somarBonus$lambda$0`."
```

## lambdaclasse.kt

```kotlin
fun duasVezes(f: (Int) -> Int): Int = f(f(1))

fun somarBonus(): Int {
    val bonus = 5
    return duasVezes { it + bonus }
}
```

```output
Compiled from "lambdaclasse.kt"
public final class LambdaclasseKt {
  public static final int duasVezes(kotlin.jvm.functions.Function1<? super java.lang.Integer, java.lang.Integer>);
    Code:
         0: aload_0
         1: ldc           #10                 // String f
         3: invokestatic  #16                 // Method kotlin/jvm/internal/Intrinsics.checkNotNullParameter:(Ljava/lang/Object;Ljava/lang/String;)V
         6: aload_0
         7: aload_0
         8: iconst_1
         9: invokestatic  #22                 // Method java/lang/Integer.valueOf:(I)Ljava/lang/Integer;
        12: invokeinterface #28,  2           // InterfaceMethod kotlin/jvm/functions/Function1.invoke:(Ljava/lang/Object;)Ljava/lang/Object;
        17: invokeinterface #28,  2           // InterfaceMethod kotlin/jvm/functions/Function1.invoke:(Ljava/lang/Object;)Ljava/lang/Object;
        22: checkcast     #30                 // class java/lang/Number
        25: invokevirtual #34                 // Method java/lang/Number.intValue:()I
        28: ireturn

  public static final int somarBonus();
    Code:
         0: iconst_5
         1: istore_0
         2: new           #38                 // class LambdaclasseKt$somarBonus$1
         5: dup
         6: iload_0
         7: invokespecial #42                 // Method LambdaclasseKt$somarBonus$1."<init>":(I)V
        10: checkcast     #24                 // class kotlin/jvm/functions/Function1
        13: invokestatic  #44                 // Method duasVezes:(Lkotlin/jvm/functions/Function1;)I
        16: ireturn
}
```

```notes
5 = "Com `-Xlambdas=class` a mesma lambda vira uma classe gerada, criada com `new`."
```

## biblioteca.kt

```kotlin
fun main() {
    println("Kotlin ${KotlinVersion.CURRENT}")
    val jar = Unit::class.java.protectionDomain.codeSource.location.path.substringAfterLast('/')
    println(jar)
}
```

```output
Kotlin 2.5.0
kotlin-stdlib-2.5.0.jar
```

```notes
2 = "`KotlinVersion.CURRENT` vem da biblioteca, não do seu código."
3 = "`Unit` vive na biblioteca padrão, e esta linha pergunta qual jar a carregou."
```

## incidente-arranque.log

{{quiz:c3-incident-1}}

# O JIT e o aquecimento

- A JVM começa um método num interpretador e só o compila para código de máquina quando ele roda muito.
- Uma primeira medida mede sobretudo esse aquecimento, e diz pouco sobre o código.
- Uma medida justa roda rodadas de aquecimento, descarta-as e mede várias rodadas depois.

## ideia.md

```md
# O JIT e o aquecimento
- A JVM começa um método no interpretador e conta quantas vezes ele roda. Um método quente é compilado pelo JIT para código de máquina, e um muito quente é recompilado com mais otimização.
- Assim o mesmo código fica mais rápido enquanto o programa roda. As primeiras chamadas são lentas: incluem carregar classes, interpretar e o trabalho do próprio compilador.
- Uma medida tirada uma vez, no começo, mede sobretudo esse aquecimento, não o seu código.
- Uma medida justa descarta rodadas de aquecimento, mede várias rodadas e lê um valor do meio, não o melhor nem o primeiro.
- O resultado do trabalho medido precisa ser usado, aqui numa soma de controle. Se ninguém lê o resultado, o compilador pode eliminar o trabalho, e você não mede nada.
- Estes exemplos não imprimem tempos, que mudam a cada execução. Eles imprimem o que é estável: as rodadas e a soma de controle.
- Para benchmarks de verdade, use uma ferramenta como o JMH, que cuida do aquecimento, dos forks e do código morto. Ele não é executado aqui.
```

```notes
3 = "As primeiras chamadas pagam o carregamento e a interpretação."
7 = "Saídas iguais em toda execução: por isso nenhum tempo é impresso."
```

## fria.kt

```kotlin
fun trabalho(n: Int): Long {
    var acc = 0L
    for (i in 1..n) acc += i.toLong() * i % 7
    return acc
}

fun main() {
    val inicio = System.nanoTime()
    val resultado = trabalho(200_000)
    val amostras = listOf(System.nanoTime() - inicio)
    println("amostras: ${amostras.size}")
    println("soma de controle: $resultado")
}
```

```output
amostras: 1
soma de controle: 400001
```

```notes
8 = "O relógio começa antes da primeira chamada, quando `trabalho` nunca rodou."
10 = "Uma amostra é tudo o que há, sem nada com que comparar."
```

## aquecida.kt

```kotlin
fun trabalho(n: Int): Long {
    var acc = 0L
    for (i in 1..n) acc += i.toLong() * i % 7
    return acc
}

fun main() {
    repeat(5) { trabalho(200_000) }
    val amostras = mutableListOf<Long>()
    var controle = 0L
    repeat(5) {
        val inicio = System.nanoTime()
        controle += trabalho(200_000)
        amostras.add(System.nanoTime() - inicio)
    }
    println("rodadas de aquecimento: 5")
    println("rodadas medidas: ${amostras.size}")
    println("soma de controle: $controle")
}
```

```output
rodadas de aquecimento: 5
rodadas medidas: 5
soma de controle: 2000005
```

```notes
8 = "Aquecimento: o resultado é descartado e nada é cronometrado."
13 = "O resultado entra na soma de controle, então o trabalho não pode ser pulado."
14 = "Cinco amostras, todas de rodadas depois do aquecimento."
```

## armadilha-fria.kt

{{quiz:c4-trap-1}}

# Extra: outros alvos do Kotlin

- O Kotlin também compila para código nativo, WebAssembly e JavaScript, além da JVM.
- O Kotlin Multiplatform compartilha código entre alvos, e cada alvo mantém seu próprio conjunto de fontes.
- O que muda é o runtime, não a linguagem.

## ideia.md

````md
# Extra: outros alvos do Kotlin
- O Kotlin compila para mais do que a JVM: Kotlin/JVM, que esta trilha usa, Kotlin/Native para código de máquina sem JVM, Kotlin/Wasm para WebAssembly e Kotlin/JS para JavaScript.
- O Kotlin Multiplatform compartilha código entre alvos. O código compartilhado, em `commonMain`, só pode usar a biblioteca padrão do Kotlin e bibliotecas que existam para todos os alvos. Cada alvo tem seu próprio conjunto de fontes para o que é diferente.
- `expect` declara no código comum o que um alvo precisa fornecer, e `actual` o fornece em cada alvo.
- O exemplo é Kotlin simples que não cita nenhuma classe da JVM, então o mesmo código poderia ser compilado para qualquer alvo. Aqui ele roda na JVM, como todos os exemplos.
- O que muda é o runtime, não a linguagem. Sem JVM não há `javap` nem aquecimento do JIT como o que vimos, e cada alvo tem o seu jeito de medir e de entregar.
- O arquivo de build de um projeto multiplataforma parece com o abaixo. Ele não é executado aqui.

```text
// build.gradle.kts
plugins {
    kotlin("multiplatform") version "2.5.0"
}

kotlin {
    jvm()
    js { browser() }
    linuxX64()
}
```

- Compare com o Rust do Lambdaria: o passo "Report .wasm size" de `.github/workflows/ci.yml` compila o cliente para o navegador e escreve no resumo do job o tamanho do `.wasm`, simples e com `gzip -9`, e a ADR 037 fixa um teto para o tamanho comprimido. É o mesmo hábito de medir depois do aquecimento: medir o que é entregue, do mesmo jeito toda vez.
- Veja a documentação do Kotlin, "Kotlin Multiplatform".
````

```notes
5 = "O código comum não cita nenhuma classe da JVM."
7 = "Não é executado aqui."
```

## comum.kt

```kotlin
fun descreverCarrinho(itens: List<Pair<String, Int>>): String =
    buildString {
        for ((nome, qtd) in itens) {
            append(nome).append(" x").append(qtd).append('\n')
        }
        append("total de itens: ").append(itens.sumOf { it.second })
    }

fun main() {
    println(descreverCarrinho(listOf("corda" to 2, "lanterna" to 1)))
}
```

```output
corda x2
lanterna x1
total de itens: 3
```

```notes
1 = "Nada aqui cita uma classe da JVM, então o mesmo arquivo poderia ser compilado para outro alvo."
2 = "`buildString` e `sumOf` fazem parte da biblioteca padrão comum."
```

## incidente-ramo.log

{{quiz:c5-incident-1}}

## incidente-latencia.log

{{quiz:c5-incident-2}}
