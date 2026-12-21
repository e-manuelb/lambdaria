+++
title = "Kotlin seen from Java"
npc = "Master Nilo Portal"
hello = [
  "Come in, traveler. You wrote the Kotlin, and now a Java team wants to call it. They will not read your code: they will read the class that the compiler leaves behind.",
  "I will teach you to see that class, and to shape it with a few annotations so that the other side finds a door, and not a wall.",
]
after = "Well done. Your Kotlin now has a door that Java can use, and a signature you chose on purpose."

[techniques.name-the-file-facade-with-jvmname]
name = "Name the file facade with JvmName"
desc = "Top-level functions live in a class named after the file, with Kt at the end. `@file:JvmName(\"Tables\")` picks a name that Java callers can rely on."

[techniques.jvmstatic-for-java-friendly-statics]
name = "Use JvmStatic for Java-friendly statics"
desc = "A companion or object member is reached by Java through `Companion` or `INSTANCE`. `@JvmStatic` also makes a plain static method, so Java writes `Price.of(...)`."

[techniques.jvmoverloads-for-default-arguments]
name = "Use JvmOverloads for default arguments"
desc = "Java has no default arguments. `@JvmOverloads` generates the shorter overloads, so a Java caller can leave out the trailing parameters."

[techniques.throws-for-java-callers]
name = "Declare Throws for Java callers"
desc = "Kotlin writes no `throws`, so Java sees none. `@Throws(IOException::class)` puts it in the signature, and a Java `catch` of that exception compiles."
+++

# Files, as Java sees them

- A Kotlin file with top-level functions becomes a class in the bytecode.
- Its name is the file name, with a capital and `Kt`.
- `@file:JvmName` replaces that name.

## ideia.md

```md
# Files, as Java sees them
- A Kotlin file with top-level functions and properties has no class in its source, but the JVM needs one. The compiler builds a facade: the file name with a capital first letter and `Kt` at the end: `MoneyKt` for `Money.kt`.
- A top-level function is a static method of the facade, so Java calls `FacadeKt.totalPrice(...)`. A top-level property becomes a private static field with a static getter.
- `@file:JvmName("Tables")` at the top of the file renames the facade. The old name stops existing, so any Java code that used it breaks.
- Choose the name before Java depends on it: renaming a facade later is a breaking change.
```

## facade.kt

```kotlin
fun totalPrice(net: Int, tax: Int): Int = net + tax

val currency = "EUR"

fun main() {
    val facade = Class.forName("FacadeKt")
    println(facade.name)
    facade.declaredMethods.map { it.name }.filter { it != "main" }.sorted().forEach { println(it) }
}
```

```output
FacadeKt
getCurrency
totalPrice
```

```notes
1 = "A top-level function becomes a static method."
3 = "A top-level property gets a static getter."
6 = "The facade is named after the file."
```

## Tables.kt

```kotlin
@file:JvmName("Tables")

fun cell(row: Int, col: Int): String = "R${row}C${col}"

fun main() {
    println(Class.forName("Tables").declaredMethods.any { it.name == "cell" })
    println(runCatching { Class.forName("TablesKt") }.isSuccess)
}
```

```output
true
false
```

```notes
1 = "This annotation goes first in the file, before any declaration."
6 = "The new name exists."
7 = "The old name is gone."
```

## incident-facade.log

{{quiz:c1-incident-1}}

# Companions and objects

- A `companion object` is a real object inside the class.
- Java reaches it through `Companion`.
- `@JvmStatic` adds a plain static method.

## ideia.md

```md
# Companions and objects
- A `companion object` is an object stored in the class. Java reaches its members through a field: `Price.Companion.zero()`.
- `@JvmStatic` on a companion member also creates a static method on the outer class, so Java writes `Price.of(...)`. Kotlin callers do not change.
- An `object` is a class with one instance, kept in a static field called `INSTANCE`: `Config.INSTANCE.getName()`.
- `@JvmStatic` on an object member makes a plain static method: `Config.describe()`.
```

## companion.kt

```kotlin
import java.lang.reflect.Modifier

class Price(val cents: Int) {
    companion object {
        fun zero() = Price(0)

        @JvmStatic
        fun of(cents: Int) = Price(cents)
    }
}

fun names(type: Class<*>, onlyStatic: Boolean) = type.declaredMethods
    .filter { Modifier.isStatic(it.modifiers) == onlyStatic }
    .map { it.name }.sorted()

fun main() {
    println("static on Price: ${names(Price::class.java, true)}")
    println("on Companion: ${names(Price.Companion::class.java, false)}")
}
```

```output
static on Price: [of]
on Companion: [of, zero]
```

```notes
5 = "No annotation: it lives only on the companion."
7 = "With `@JvmStatic`, the outer class gets a static copy."
```

## objects.kt

```kotlin
import java.lang.reflect.Modifier

object Config {
    val name = "lambdaria"
    @JvmField val limit = 3
    const val VERSION = 2
    @JvmStatic fun describe() = "$name v$VERSION"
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
VERSION: public static final
limit: public static final
name: private static final
[describe, getName]
```

```notes
5 = "`@JvmField` makes this field public."
6 = "A `const` is a public static field."
7 = "A static method, as Java sees it."
```

## incident-symbol.log

{{quiz:c2-incident-1}}

# Defaults and fields

- Java has no default arguments.
- `@JvmOverloads` generates the shorter overloads.
- `@JvmField` exposes a field without a getter.

## ideia.md

```md
# Defaults and fields
- Java does not have default arguments. A Kotlin function with defaults is one method with every parameter, and a Java caller must pass them all.
- `@JvmOverloads` adds shorter methods, dropping the default parameters from the right, one overload for each step. It also works on constructors.
- More overloads mean a bigger class, so use it where Java really calls.
- A `val` property is a private field with a getter. `@JvmField` makes the field public and drops the getter, which gives up the freedom to change it later.
```

## overloads.kt

```kotlin
class Label {
    fun plain(text: String, size: Int = 12, bold: Boolean = false) = "$text/$size/$bold"

    @JvmOverloads
    fun joined(text: String, size: Int = 12, bold: Boolean = false) = "$text/$size/$bold"
}

fun shapes(name: String) = Label::class.java.declaredMethods
    .filter { it.name == name && !it.isSynthetic }
    .map { m -> m.parameterTypes.joinToString(prefix = "(", postfix = ")") { it.simpleName } }
    .sorted()

fun main() {
    println("plain: ${shapes("plain")}")
    println("joined: ${shapes("joined")}")
}
```

```output
plain: [(String, int, boolean)]
joined: [(String), (String, int), (String, int, boolean)]
```

```notes
2 = "One method with all three parameters."
4 = "This asks for the shorter overloads."
9 = "The synthetic helper that fills in defaults is left out."
```

## fields.kt

```kotlin
import java.lang.reflect.Modifier

class Box(val plain: Int, @JvmField val raw: Int)

fun main() {
    Box::class.java.declaredFields.sortedBy { it.name }.forEach {
        println("${it.name}: ${Modifier.toString(it.modifiers)}")
    }
    println(Box::class.java.declaredMethods.map { it.name }.sorted())
}
```

```output
plain: private final
raw: public final
[getPlain]
```

```notes
3 = "`plain` has a getter, and `raw` does not."
```

## trap-defaults.kt

{{quiz:c3-trap-1}}

# Exceptions and nulls

- Kotlin writes no `throws`, so Java sees none.
- `@Throws` puts it in the signature.
- A non-null parameter is checked at the door.

## ideia.md

```md
# Exceptions and nulls
- Kotlin has no checked exceptions, so Java sees no `throws`. A Java `catch` of a checked exception that the method does not declare is a compile error.
- `@Throws(IOException::class)` writes the `throws` clause into the bytecode. Nothing changes at run time or for Kotlin callers.
- A non-null parameter, like `String`, is checked at the start of a public function: a null from Java stops there, with a message that names the parameter.
- In Java, a `String?` parameter is a plain `String`. The `?` survives only as a `@Nullable` annotation (`String` gets `@NotNull`), and javac adds no check for it.
- `javap -c -p` shows `throws` and the check call. `javap -v -p` also shows the annotations.
```

## Gate.kt

```kotlin
import java.io.IOException

class Gate {
    @Throws(IOException::class)
    fun open(name: String): Int = name.length

    fun peek(name: String?): Int = name?.length ?: 0
}
```

```output
Compiled from "Gate.kt"
public final class Gate {
  public Gate();
    Code:
         0: aload_0
         1: invokespecial #8                  // Method java/lang/Object."<init>":()V
         4: return

  public final int open(java.lang.String) throws java.io.IOException;
    Code:
         0: aload_1
         1: ldc           #17                 // String name
         3: invokestatic  #23                 // Method kotlin/jvm/internal/Intrinsics.checkNotNullParameter:(Ljava/lang/Object;Ljava/lang/String;)V
         6: aload_1
         7: invokevirtual #29                 // Method java/lang/String.length:()I
        10: ireturn

  public final int peek(java.lang.String);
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
4 = "`@Throws` copies the exception to the signature."
5 = "A non-null parameter gets a check on entry."
7 = "A nullable parameter does not."
```

## contract.kt

```kotlin
import java.io.IOException

class Gate {
    @Throws(IOException::class)
    fun open(name: String): Int = name.length
}

fun main() {
    val open = Gate::class.java.getMethod("open", String::class.java)
    println(open.exceptionTypes.toList())
    try {
        open.invoke(Gate(), null)
    } catch (e: java.lang.reflect.InvocationTargetException) {
        println(e.cause?.message)
    }
}
```

```output
[class java.io.IOException]
Parameter specified as non-null is null: method Gate.open, parameter name
```

```notes
12 = "Java may pass null here: Kotlin cannot stop it by type."
14 = "The entry check names the parameter."
```

## marks.kt

```kotlin
import java.io.PrintWriter
import java.io.StringWriter
import java.util.spi.ToolProvider

class Door {
    fun knock(name: String?): String? = name
    fun enter(name: String): Int = name.length
}

fun main() {
    val classes = Door::class.java.protectionDomain.codeSource.location.path
    val text = StringWriter()
    val out = PrintWriter(text)
    val javap = ToolProvider.findFirst("javap").get()
    javap.run(out, out, "-v", "-p", "-cp", classes, "Door")
    text.toString().lines().map { it.trim() }
        .dropWhile { !it.startsWith("public final java.lang.String") }
        .takeWhile { !it.startsWith("RuntimeVisibleAnnotations") }
        .filter { line -> listOf("public ", "Runtime", "parameter ", "org.").any { line.startsWith(it) } }
        .forEach { println(it) }
}
```

```output
public final java.lang.String knock(java.lang.String);
RuntimeInvisibleAnnotations:
org.jetbrains.annotations.Nullable
RuntimeInvisibleParameterAnnotations:
parameter 0:
org.jetbrains.annotations.Nullable
public final int enter(java.lang.String);
RuntimeInvisibleParameterAnnotations:
parameter 0:
org.jetbrains.annotations.NotNull
```

```notes
15 = "`-v` prints the annotations; `-c -p` alone leaves them out."
```

## incident-build.log

{{quiz:c4-incident-1}}

# Extra: internal names and clashes

- `internal` is public for the JVM.
- Two functions can clash on one JVM signature.
- `@JvmName` renames one of them.

## ideia.md

```md
# Extra: internal names and clashes
- The JVM has no `internal`. A method of a class marked `internal` is public in the bytecode, with the module name added to it, as in `audit$main`. A top-level one keeps its name. Java can call both.
- Two functions that differ only by a generic argument, `List<Int>` and `List<String>`, have the same JVM signature, so Kotlin refuses both.
- `@JvmName("totalOfText")` gives one of them another JVM name. Kotlin callers keep the original name.
```

## clash.kt

```kotlin
fun total(items: List<Int>): Int = items.sum()

fun total(items: List<String>): Int = items.sumOf { it.length }
```

```output
clash.kt:1:1: error: platform declaration clash: The following declarations have the same JVM signature (total(Ljava/util/List;)I):
    fun total(items: List<Int>): Int defined in root package
    fun total(items: List<String>): Int defined in root package
fun total(items: List<Int>): Int = items.sum()
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
clash.kt:3:1: error: platform declaration clash: The following declarations have the same JVM signature (total(Ljava/util/List;)I):
    fun total(items: List<Int>): Int defined in root package
    fun total(items: List<String>): Int defined in root package
fun total(items: List<String>): Int = items.sumOf { it.length }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```notes
1 = "Both functions erase to the same method."
```

## names.kt

```kotlin
class Ledger {
    internal fun audit() = "ok"

    fun total(items: List<Int>): Int = items.sum()

    @JvmName("totalOfText")
    fun total(items: List<String>): Int = items.sumOf { it.length }
}

fun main() {
    println(Ledger::class.java.declaredMethods.map { it.name }.sorted())
}
```

```output
[audit$main, total, totalOfText]
```

```notes
2 = "`internal`: the module name is added."
6 = "The Kotlin name stays `total`."
```
