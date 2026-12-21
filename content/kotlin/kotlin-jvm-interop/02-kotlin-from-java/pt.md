+++
title = "Kotlin visto do Java"
npc = "Mestre Nilo Portal"
hello = [
  "Entre, viajante. Você escreveu o Kotlin, e agora um time Java quer chamá-lo. Eles não vão ler o seu código: vão ler a classe que o compilador deixa para trás.",
  "Vou ensinar você a ver essa classe, e a moldá-la com algumas anotações para que o outro lado encontre uma porta, e não uma parede.",
]
after = "Muito bem. Seu Kotlin agora tem uma porta que o Java consegue usar, e uma assinatura que você escolheu de propósito."

[techniques.name-the-file-facade-with-jvmname]
name = "Nomeie a fachada do arquivo com JvmName"
desc = "Funções de nível superior ficam numa classe com o nome do arquivo e Kt no fim. `@file:JvmName(\"Tabela\")` escolhe um nome em que quem chama do Java pode confiar."

[techniques.jvmstatic-for-java-friendly-statics]
name = "Use JvmStatic para estáticos amigáveis ao Java"
desc = "O Java alcança um membro de companion ou object por `Companion` ou `INSTANCE`. `@JvmStatic` cria também um método estático comum, e o Java escreve `Preco.de(...)`."

[techniques.jvmoverloads-for-default-arguments]
name = "Use JvmOverloads para argumentos padrão"
desc = "O Java não tem argumentos padrão. `@JvmOverloads` gera as sobrecargas mais curtas, e quem chama do Java pode omitir os últimos parâmetros."

[techniques.throws-for-java-callers]
name = "Declare Throws para quem chama do Java"
desc = "O Kotlin não escreve `throws`, então o Java não vê nenhum. `@Throws(IOException::class)` o põe na assinatura, e um `catch` Java dessa exceção compila."
+++

# Arquivos, como o Java os vê

- Um arquivo Kotlin com funções de nível superior vira uma classe no bytecode.
- O nome dela é o do arquivo, com maiúscula e `Kt`.
- `@file:JvmName` troca esse nome.

## ideia.md

```md
# Arquivos, como o Java os vê
- Um arquivo Kotlin com funções e propriedades de nível superior não tem classe no código, mas a JVM precisa de uma. O compilador cria uma fachada: o nome do arquivo com a primeira letra maiúscula e `Kt` no fim: `DinheiroKt` para `Dinheiro.kt`.
- Uma função de nível superior é um método estático da fachada, então o Java chama `FachadaKt.precoTotal(...)`. Uma propriedade de nível superior vira um campo estático privado com um getter estático.
- `@file:JvmName("Tabela")` no topo do arquivo renomeia a fachada. O nome antigo deixa de existir, e o código Java que o usava quebra.
- Escolha o nome antes de o Java depender dele: renomear uma fachada depois é uma quebra de compatibilidade.
```

## fachada.kt

```kotlin
fun precoTotal(liquido: Int, imposto: Int): Int = liquido + imposto

val moeda = "EUR"

fun main() {
    val fachada = Class.forName("FachadaKt")
    println(fachada.name)
    fachada.declaredMethods.map { it.name }.filter { it != "main" }.sorted().forEach { println(it) }
}
```

```output
FachadaKt
getMoeda
precoTotal
```

```notes
1 = "Uma função de nível superior vira um método estático."
3 = "Uma propriedade de nível superior ganha um getter estático."
6 = "A fachada leva o nome do arquivo."
```

## Tabela.kt

```kotlin
@file:JvmName("Tabela")

fun celula(linha: Int, coluna: Int): String = "L${linha}C${coluna}"

fun main() {
    println(Class.forName("Tabela").declaredMethods.any { it.name == "celula" })
    println(runCatching { Class.forName("TabelaKt") }.isSuccess)
}
```

```output
true
false
```

```notes
1 = "Esta anotação vem primeiro no arquivo, antes de qualquer declaração."
6 = "O nome novo existe."
7 = "O nome antigo sumiu."
```

## incidente-fachada.log

{{quiz:c1-incident-1}}

# Companions e objetos

- Um `companion object` é um objeto de verdade dentro da classe.
- O Java o alcança por `Companion`.
- `@JvmStatic` acrescenta um método estático comum.

## ideia.md

```md
# Companions e objetos
- Um `companion object` é um objeto guardado na classe. O Java alcança os membros dele por um campo: `Preco.Companion.zero()`.
- `@JvmStatic` num membro do companion cria também um método estático na classe externa, e o Java escreve `Preco.de(...)`. Quem chama do Kotlin não muda nada.
- Um `object` é uma classe com uma só instância, guardada num campo estático chamado `INSTANCE`: `Config.INSTANCE.getNome()`.
- `@JvmStatic` num membro de um object cria um método estático comum: `Config.descrever()`.
```

## companheiro.kt

```kotlin
import java.lang.reflect.Modifier

class Preco(val centavos: Int) {
    companion object {
        fun zero() = Preco(0)

        @JvmStatic
        fun de(centavos: Int) = Preco(centavos)
    }
}

fun nomes(tipo: Class<*>, soEstaticos: Boolean) = tipo.declaredMethods
    .filter { Modifier.isStatic(it.modifiers) == soEstaticos }
    .map { it.name }.sorted()

fun main() {
    println("estaticos em Preco: ${nomes(Preco::class.java, true)}")
    println("em Companion: ${nomes(Preco.Companion::class.java, false)}")
}
```

```output
estaticos em Preco: [de]
em Companion: [de, zero]
```

```notes
5 = "Sem anotação: vive só no companion."
7 = "Com `@JvmStatic`, a classe externa ganha uma cópia estática."
```

## objetos.kt

```kotlin
import java.lang.reflect.Modifier

object Config {
    val nome = "lambdaria"
    @JvmField val limite = 3
    const val VERSAO = 2
    @JvmStatic fun descrever() = "$nome v$VERSAO"
}

fun main() {
    Config::class.java.declaredFields.sortedBy { it.name }.forEach {
        println("${it.name}: ${Modifier.toString(it.modifiers)}")
    }
    println(Config::class.java.declaredMethods.map { it.name }.sorted())
}
```

```output
INSTANCE: public static final
VERSAO: public static final
limite: public static final
nome: private static final
[descrever, getNome]
```

```notes
5 = "`@JvmField` torna este campo público."
6 = "Um `const` é um campo estático público."
7 = "Um método estático, como o Java o vê."
```

## incidente-simbolo.log

{{quiz:c2-incident-1}}

# Padrões e campos

- O Java não tem argumentos padrão.
- `@JvmOverloads` gera as sobrecargas mais curtas.
- `@JvmField` expõe um campo sem getter.

## ideia.md

```md
# Padrões e campos
- O Java não tem argumentos padrão. Uma função Kotlin com padrões é um método com todos os parâmetros, e quem chama do Java precisa passar todos.
- `@JvmOverloads` acrescenta métodos mais curtos, tirando os parâmetros padrão da direita, uma sobrecarga para cada passo. Também funciona em construtores.
- Mais sobrecargas deixam a classe maior, então use onde o Java realmente chama.
- Uma propriedade `val` é um campo privado com um getter. `@JvmField` torna o campo público e tira o getter, o que abre mão da liberdade de mudar depois.
```

## sobrecargas.kt

```kotlin
class Rotulo {
    fun simples(texto: String, tamanho: Int = 12, negrito: Boolean = false) = "$texto/$tamanho/$negrito"

    @JvmOverloads
    fun unido(texto: String, tamanho: Int = 12, negrito: Boolean = false) = "$texto/$tamanho/$negrito"
}

fun formas(nome: String) = Rotulo::class.java.declaredMethods
    .filter { it.name == nome && !it.isSynthetic }
    .map { m -> m.parameterTypes.joinToString(prefix = "(", postfix = ")") { it.simpleName } }
    .sorted()

fun main() {
    println("simples: ${formas("simples")}")
    println("unido: ${formas("unido")}")
}
```

```output
simples: [(String, int, boolean)]
unido: [(String), (String, int), (String, int, boolean)]
```

```notes
2 = "Um método com os três parâmetros."
4 = "Isto pede as sobrecargas mais curtas."
9 = "O auxiliar sintético que preenche os padrões fica de fora."
```

## campos.kt

```kotlin
import java.lang.reflect.Modifier

class Caixa(val comum: Int, @JvmField val cru: Int)

fun main() {
    Caixa::class.java.declaredFields.sortedBy { it.name }.forEach {
        println("${it.name}: ${Modifier.toString(it.modifiers)}")
    }
    println(Caixa::class.java.declaredMethods.map { it.name }.sorted())
}
```

```output
comum: private final
cru: public final
[getComum]
```

```notes
3 = "`comum` tem getter, e `cru` não."
```

## armadilha-padroes.kt

{{quiz:c3-trap-1}}

# Exceções e nulos

- O Kotlin não escreve `throws`, então o Java não vê nenhum.
- `@Throws` o põe na assinatura.
- Um parâmetro não nulo é conferido na porta.

## ideia.md

```md
# Exceções e nulos
- O Kotlin não tem exceções verificadas, então o Java não vê `throws`. Um `catch` Java de uma exceção verificada que o método não declara é erro de compilação.
- `@Throws(IOException::class)` escreve a cláusula `throws` no bytecode. Nada muda em tempo de execução nem para quem chama do Kotlin.
- Um parâmetro não nulo, como `String`, é conferido no início de uma função pública: um nulo vindo do Java para ali, com uma mensagem que nomeia o parâmetro.
- No Java, um parâmetro `String?` é um `String` comum. O `?` só sobrevive como a anotação `@Nullable` (`String` ganha `@NotNull`), e o javac não cria checagem a partir dela.
- `javap -c -p` mostra o `throws` e a chamada de checagem. `javap -v -p` também mostra as anotações.
```

## Portao.kt

```kotlin
import java.io.IOException

class Portao {
    @Throws(IOException::class)
    fun abrir(nome: String): Int = nome.length

    fun espiar(nome: String?): Int = nome?.length ?: 0
}
```

```output
Compiled from "Portao.kt"
public final class Portao {
  public Portao();
    Code:
         0: aload_0
         1: invokespecial #8                  // Method java/lang/Object."<init>":()V
         4: return

  public final int abrir(java.lang.String) throws java.io.IOException;
    Code:
         0: aload_1
         1: ldc           #17                 // String nome
         3: invokestatic  #23                 // Method kotlin/jvm/internal/Intrinsics.checkNotNullParameter:(Ljava/lang/Object;Ljava/lang/String;)V
         6: aload_1
         7: invokevirtual #29                 // Method java/lang/String.length:()I
        10: ireturn

  public final int espiar(java.lang.String);
    Code:
         0: aload_1
         1: dup
         2: ifnull        11
         5: invokevirtual #29                 // Method java/lang/String.length:()I
         8: goto          13
        11: pop
        12: iconst_0
        13: ireturn
}
```

```notes
4 = "`@Throws` copia a exceção para a assinatura."
5 = "Um parâmetro não nulo ganha uma checagem na entrada."
7 = "Um parâmetro anulável não ganha."
```

## contrato.kt

```kotlin
import java.io.IOException

class Portao {
    @Throws(IOException::class)
    fun abrir(nome: String): Int = nome.length
}

fun main() {
    val abrir = Portao::class.java.getMethod("abrir", String::class.java)
    println(abrir.exceptionTypes.toList())
    try {
        abrir.invoke(Portao(), null)
    } catch (e: java.lang.reflect.InvocationTargetException) {
        println(e.cause?.message)
    }
}
```

```output
[class java.io.IOException]
Parameter specified as non-null is null: method Portao.abrir, parameter nome
```

```notes
12 = "O Java pode passar nulo aqui: o Kotlin não impede por tipo."
14 = "A checagem de entrada nomeia o parâmetro."
```

## marcas.kt

```kotlin
import java.io.PrintWriter
import java.io.StringWriter
import java.util.spi.ToolProvider

class Porta {
    fun bater(nome: String?): String? = nome
    fun entrar(nome: String): Int = nome.length
}

fun main() {
    val classes = Porta::class.java.protectionDomain.codeSource.location.path
    val texto = StringWriter()
    val saida = PrintWriter(texto)
    val javap = ToolProvider.findFirst("javap").get()
    javap.run(saida, saida, "-v", "-p", "-cp", classes, "Porta")
    texto.toString().lines().map { it.trim() }
        .dropWhile { !it.startsWith("public final java.lang.String") }
        .takeWhile { !it.startsWith("RuntimeVisibleAnnotations") }
        .filter { line -> listOf("public ", "Runtime", "parameter ", "org.").any { line.startsWith(it) } }
        .forEach { println(it) }
}
```

```output
public final java.lang.String bater(java.lang.String);
RuntimeInvisibleAnnotations:
org.jetbrains.annotations.Nullable
RuntimeInvisibleParameterAnnotations:
parameter 0:
org.jetbrains.annotations.Nullable
public final int entrar(java.lang.String);
RuntimeInvisibleParameterAnnotations:
parameter 0:
org.jetbrains.annotations.NotNull
```

```notes
15 = "`-v` imprime as anotações; só `-c -p` as omite."
```

## incidente-build.log

{{quiz:c4-incident-1}}

# Extra: nomes internal e choques

- `internal` é público para a JVM.
- Duas funções podem colidir numa assinatura JVM.
- `@JvmName` renomeia uma delas.

## ideia.md

```md
# Extra: nomes internal e choques
- A JVM não tem `internal`. Um método de classe marcado `internal` é público no bytecode, com o nome do módulo somado a ele, como em `auditar$main`. Uma função de topo mantém o nome. O Java chama os dois.
- Duas funções que diferem só por um argumento genérico, `List<Int>` e `List<String>`, têm a mesma assinatura JVM, então o Kotlin recusa as duas.
- `@JvmName("totalDeTextos")` dá a uma delas outro nome JVM. Quem chama do Kotlin mantém o nome original.
```

## choque.kt

```kotlin
fun total(itens: List<Int>): Int = itens.sum()

fun total(itens: List<String>): Int = itens.sumOf { it.length }
```

```output
choque.kt:1:1: error: platform declaration clash: The following declarations have the same JVM signature (total(Ljava/util/List;)I):
    fun total(itens: List<Int>): Int defined in root package
    fun total(itens: List<String>): Int defined in root package
fun total(itens: List<Int>): Int = itens.sum()
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
choque.kt:3:1: error: platform declaration clash: The following declarations have the same JVM signature (total(Ljava/util/List;)I):
    fun total(itens: List<Int>): Int defined in root package
    fun total(itens: List<String>): Int defined in root package
fun total(itens: List<String>): Int = itens.sumOf { it.length }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```notes
1 = "As duas funções viram o mesmo método."
```

## nomes.kt

```kotlin
class Livro {
    internal fun auditar() = "ok"

    fun total(itens: List<Int>): Int = itens.sum()

    @JvmName("totalDeTextos")
    fun total(itens: List<String>): Int = itens.sumOf { it.length }
}

fun main() {
    println(Livro::class.java.declaredMethods.map { it.name }.sorted())
}
```

```output
[auditar$main, total, totalDeTextos]
```

```notes
2 = "`internal`: o nome do módulo é somado."
6 = "O nome no Kotlin continua `total`."
```
