+++
title = "Bytecode and the JVM runtime"
npc = "Master Benedita Quente"
hello = [
  "Come in, traveler. Everything you write here ends up as something the JVM reads, and whoever has never looked at it only guesses.",
  "I will teach you to read what the compiler wrote, to know what the runtime adds, and not to trust a measurement taken too early.",
]
after = "Well done. You read the bytecode before guessing, and you measure only after the runtime is warm."

[techniques.read-the-bytecode-before-guessing]
name = "Read the bytecode before guessing"
desc = "When you do not know what a construct costs or what Java will see, `javap -c -p` shows what the compiler wrote. Look at it before arguing from memory."

[techniques.measure-after-warm-up]
name = "Measure after warm-up"
desc = "The JIT compiles hot code only after it has run many times, so a first run is slow and says nothing about the steady state. Run warm-up rounds, throw them away, then measure several rounds."

[techniques.ship-the-kotlin-runtime-once]
name = "Ship the Kotlin runtime once"
desc = "The Kotlin standard library is a jar the program needs on its classpath, and one copy is enough. Bundling or shading it twice makes the jar bigger and gives the class loader more to open."
+++

# Reading javap output

- `javap -c -p` prints the instructions of a compiled class, one method at a time.
- The JVM works on a stack, with numbered local slots: `iload_1` reads slot 1, `imul` multiplies the top two values.
- An `if` and a `for` are both jumps, and a range loop over `Int` makes no `IntRange` object.

## ideia.md

```md
# Reading javap output
- `javap -c -p` prints a compiled class. `-c` shows the instructions of each method, and `-p` includes the private members.
- A method is a list of instructions, each with its offset. Local variables live in numbered slots: in a static method the parameters take the first slots, then the locals.
- The JVM computes on a stack. `iload_0` pushes slot 0, `imul` takes the top two values and pushes their product, `istore_2` pops into slot 2, and `ireturn` returns the top. The first letter is the type: `i` for an int, `a` for an object.
- A comment after `//` names what the instruction uses, such as a method, a field or a string.
- A jump such as `if_icmple 17` goes to the instruction at offset 17 when its test holds. An `if` is a test with a jump, and a `for` is a test with a jump back.
- Read from the top, one method at a time, and look up an instruction only when you need it.
- See the Kotlin docs, "Get started with Kotlin/JVM".
```

```notes
3 = "Slots, offsets and a stack: three things to follow."
6 = "A jump names the offset it goes to."
```

## bill.kt

```kotlin
fun total(price: Int, quantity: Int): Int {
    val subtotal = price * quantity
    return if (subtotal > 100) subtotal - 10 else subtotal
}
```

```output
Compiled from "bill.kt"
public final class BillKt {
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
2 = "The product is one `imul` on two ints, stored in a local slot."
3 = "The `if` becomes a comparison with 100 and two jumps: `if_icmple` and `goto`."
```

## loop.kt

```kotlin
fun sumTo(limit: Int): Int {
    var total = 0
    for (i in 1..limit) total += i
    return total
}
```

```output
Compiled from "loop.kt"
public final class LoopKt {
  public static final int sumTo(int);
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
3 = "The range becomes a counter and a comparison, with no `IntRange` object."
```

# What data classes, companions and when compile to

- A `data class` is an ordinary class, and the compiler writes its getters, `copy`, `toString`, `hashCode` and `equals`.
- A `companion object` is a nested class and a static field `Companion`, and `const val` is a plain static field.
- A `when` over a sealed type is a chain of `instanceof` tests.

## ideia.md

```md
# What data classes, companions and when compile to
- A `data class` is an ordinary class. The compiler writes its members: the getters, `componentN`, `copy`, `toString`, `hashCode` and `equals`, as the first listing shows.
- `copy` has a twin, `copy$default`, that fills the arguments you left out from the current object.
- A `companion object` becomes a nested class `Settings$Companion` and a static field `Companion` that holds its one instance. A call such as `Settings.standard()` goes through that field.
- A `const val` becomes a plain static field with no getter, and a private constructor stays private, with a synthetic extra constructor that lets the companion call it.
- A `when` over a sealed class becomes a chain of `instanceof` tests, one per branch. With no match, the method ends in a call that throws `NoWhenBranchMatchedException`.
- This is what Java sees: `getX()`, `Settings.Companion.standard()`, and class names with a `$`. The next master tells how to shape them.
- See the Kotlin docs, "Get started with Kotlin/JVM".
```

```notes
3 = "`copy$default` is where the default arguments are filled."
6 = "One test per branch."
```

## Tile.kt

```kotlin
data class Tile(val x: Int, val y: Int)
```

```output
Compiled from "Tile.kt"
public final class Tile {
  private final int x;

  private final int y;

  public Tile(int, int);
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

  public final Tile copy(int, int);
    Code:
         0: new           #2                  // class Tile
         3: dup
         4: iload_1
         5: iload_2
         6: invokespecial #28                 // Method "<init>":(II)V
         9: areturn

  public static Tile copy$default(Tile, int, int, int, java.lang.Object);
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
        25: invokevirtual #32                 // Method copy:(II)LTile;
        28: areturn

  public java.lang.String toString();
    Code:
         0: new           #36                 // class java/lang/StringBuilder
         3: dup
         4: invokespecial #37                 // Method java/lang/StringBuilder."<init>":()V
         7: ldc           #39                 // String Tile(x=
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
         8: instanceof    #2                  // class Tile
        11: ifne          16
        14: iconst_0
        15: ireturn
        16: aload_1
        17: checkcast     #2                  // class Tile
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
1 = "One line of source gives the constructor, the getters, `componentN`, `copy`, `toString`, `hashCode` and `equals`."
```

## Settings.kt

```kotlin
class Settings private constructor(val retries: Int) {
    companion object {
        const val DEFAULT_RETRIES = 3

        fun standard(): Settings = Settings(DEFAULT_RETRIES)
    }
}
```

```output
Compiled from "Settings.kt"
public final class Settings {
  private final int retries;

  public static final Settings$Companion Companion;

  public static final int DEFAULT_RETRIES;

  private Settings(int);
    Code:
         0: aload_0
         1: invokespecial #9                  // Method java/lang/Object."<init>":()V
         4: aload_0
         5: iload_1
         6: putfield      #13                 // Field retries:I
         9: return

  public final int getRetries();
    Code:
         0: aload_0
         1: getfield      #13                 // Field retries:I
         4: ireturn

  public Settings(int, kotlin.jvm.internal.DefaultConstructorMarker);
    Code:
         0: aload_0
         1: iload_1
         2: invokespecial #20                 // Method "<init>":(I)V
         5: return

  static {};
    Code:
         0: new           #25                 // class Settings$Companion
         3: dup
         4: aconst_null
         5: invokespecial #28                 // Method Settings$Companion."<init>":(Lkotlin/jvm/internal/DefaultConstructorMarker;)V
         8: putstatic     #32                 // Field Companion:LSettings$Companion;
        11: return
}
```

```notes
1 = "The constructor stays private, and a synthetic one lets the companion call it."
2 = "The companion becomes the class `Settings$Companion` and the static field `Companion`."
3 = "`const val` is a plain static field, with no getter."
```

## describe.kt

```kotlin
sealed class Shape
class Circle(val radius: Int) : Shape()
class Square(val side: Int) : Shape()

fun describe(shape: Shape): String = when (shape) {
    is Circle -> "circle"
    is Square -> "square"
}
```

```output
Compiled from "describe.kt"
public final class DescribeKt {
  public static final java.lang.String describe(Shape);
    Code:
         0: aload_0
         1: ldc           #9                  // String shape
         3: invokestatic  #15                 // Method kotlin/jvm/internal/Intrinsics.checkNotNullParameter:(Ljava/lang/Object;Ljava/lang/String;)V
         6: aload_0
         7: astore_1
         8: aload_1
         9: instanceof    #17                 // class Circle
        12: ifeq          20
        15: ldc           #19                 // String circle
        17: goto          45
        20: aload_1
        21: instanceof    #21                 // class Square
        24: ifeq          32
        27: ldc           #23                 // String square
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
5 = "The `when` becomes a chain of `instanceof` tests."
8 = "With no match, the method ends in a call that throws `NoWhenBranchMatchedException`."
```

# Lambdas and the standard library

- A lambda that is not inlined compiles to an `invokedynamic`, and its body to a private static method.
- `-Xlambdas=class` asks for the older shape, a generated class, to compare.
- The Kotlin standard library is a jar on the classpath, and the program needs one copy of it.

## ideia.md

```md
# Lambdas and the standard library
- In current Kotlin, a lambda that is not inlined compiles to an `invokedynamic`: the JVM links the call site on the first run. A capturing lambda then gets a new function object on every run; others are reused. The body becomes a private static method of the file's class, here `addBonus$lambda$0`, and a captured value such as `bonus` is passed to it.
- The flag `-Xlambdas=class` asks for the older shape, shown in the second example: a generated class, here `LambdaclassKt$addBonus$1`, whose constructor takes the captured value.
- The Kotlin standard library is not part of the JVM. It is a jar, `kotlin-stdlib`, and the program needs it on the classpath at run time. The third example prints the version and the jar it found.
- Ship a fat jar with one copy of it: two make the jar bigger.
- See the Kotlin docs, "Get started with Kotlin/JVM".
```

```notes
2 = "Default shape."
3 = "Older shape, to compare."
```

## lambda.kt

```kotlin
fun twice(f: (Int) -> Int): Int = f(f(1))

fun addBonus(): Int {
    val bonus = 5
    return twice { it + bonus }
}
```

```output
Compiled from "lambda.kt"
public final class LambdaKt {
  public static final int twice(kotlin.jvm.functions.Function1<? super java.lang.Integer, java.lang.Integer>);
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

  public static final int addBonus();
    Code:
         0: iconst_5
         1: istore_0
         2: iload_0
         3: invokedynamic #54,  0             // InvokeDynamic #0:invoke:(I)Lkotlin/jvm/functions/Function1;
         8: invokestatic  #56                 // Method twice:(Lkotlin/jvm/functions/Function1;)I
        11: ireturn

  private static final int addBonus$lambda$0(int, int);
    Code:
         0: iload_1
         1: iload_0
         2: iadd
         3: ireturn
}
```

```notes
4 = "The captured `bonus` is passed to the lambda's method as an argument."
5 = "This lambda is not inlined: an `invokedynamic` builds it, and its body is the private method `addBonus$lambda$0`."
```

## lambdaclass.kt

```kotlin
fun twice(f: (Int) -> Int): Int = f(f(1))

fun addBonus(): Int {
    val bonus = 5
    return twice { it + bonus }
}
```

```output
Compiled from "lambdaclass.kt"
public final class LambdaclassKt {
  public static final int twice(kotlin.jvm.functions.Function1<? super java.lang.Integer, java.lang.Integer>);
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

  public static final int addBonus();
    Code:
         0: iconst_5
         1: istore_0
         2: new           #38                 // class LambdaclassKt$addBonus$1
         5: dup
         6: iload_0
         7: invokespecial #42                 // Method LambdaclassKt$addBonus$1."<init>":(I)V
        10: checkcast     #24                 // class kotlin/jvm/functions/Function1
        13: invokestatic  #44                 // Method twice:(Lkotlin/jvm/functions/Function1;)I
        16: ireturn
}
```

```notes
5 = "With `-Xlambdas=class` the same lambda becomes a generated class, created with `new`."
```

## library.kt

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
2 = "`KotlinVersion.CURRENT` comes from the library, not from your code."
3 = "`Unit` lives in the standard library, and this line asks which jar loaded it."
```

## incident-startup.log

{{quiz:c3-incident-1}}

# The JIT and warm-up

- The JVM starts a method in an interpreter and compiles it to machine code only when it runs often.
- A first measurement mostly measures that warm-up, and says little about the code.
- A fair measurement runs warm-up rounds, throws them away, and measures several rounds after.

## ideia.md

```md
# The JIT and warm-up
- The JVM starts a method in an interpreter and counts how often it runs. A hot method is compiled to machine code by the JIT, and a very hot one is compiled again with more optimization.
- So the same code gets faster while the program runs. The first calls are slow: they include loading classes, interpreting, and the compiler's own work.
- A measurement taken once, at the start, mostly measures that warm-up, not your code.
- A fair measurement runs warm-up rounds first and discards them, then measures several rounds and reads a middle value, not the best one and not the first.
- The result of the measured work must be used, here in a checksum. Work whose result nobody reads may be dropped by the compiler, and then you time nothing.
- These examples print no times, which change on every run. They print what is stable: the rounds and the checksum.
- For real benchmarks, use a tool such as JMH, which handles warm-up, forks and dead code. It is not run here.
```

```notes
3 = "The first calls pay for loading and interpreting."
7 = "Equal outputs on every run: that is why no times are printed."
```

## cold.kt

```kotlin
fun work(n: Int): Long {
    var acc = 0L
    for (i in 1..n) acc += i.toLong() * i % 7
    return acc
}

fun main() {
    val start = System.nanoTime()
    val result = work(200_000)
    val samples = listOf(System.nanoTime() - start)
    println("samples: ${samples.size}")
    println("checksum: $result")
}
```

```output
samples: 1
checksum: 400001
```

```notes
8 = "The clock starts before the first call, when `work` has never run."
10 = "One sample is all there is, with nothing to compare it with."
```

## warm.kt

```kotlin
fun work(n: Int): Long {
    var acc = 0L
    for (i in 1..n) acc += i.toLong() * i % 7
    return acc
}

fun main() {
    repeat(5) { work(200_000) }
    val samples = mutableListOf<Long>()
    var checksum = 0L
    repeat(5) {
        val start = System.nanoTime()
        checksum += work(200_000)
        samples.add(System.nanoTime() - start)
    }
    println("warm-up rounds: 5")
    println("measured rounds: ${samples.size}")
    println("checksum: $checksum")
}
```

```output
warm-up rounds: 5
measured rounds: 5
checksum: 2000005
```

```notes
8 = "Warm-up: the result is thrown away and nothing is timed."
13 = "The result goes into the checksum, so the work cannot be skipped."
14 = "Five samples, all from rounds after the warm-up."
```

## trap-cold.kt

{{quiz:c4-trap-1}}

# Extra: other Kotlin targets

- Kotlin also compiles to native code, WebAssembly and JavaScript, besides the JVM.
- Kotlin Multiplatform shares code between targets, and each target keeps its own source set.
- What changes is the runtime, not the language.

## ideia.md

````md
# Extra: other Kotlin targets
- Kotlin compiles to more than the JVM: Kotlin/JVM, which this track uses, Kotlin/Native for machine code with no JVM, Kotlin/Wasm for WebAssembly, and Kotlin/JS for JavaScript.
- Kotlin Multiplatform shares code between targets. The shared code, in `commonMain`, may use only the Kotlin standard library and libraries that exist for every target. Each target has its own source set for what is different.
- `expect` declares in common code what a target must provide, and `actual` supplies it in each target.
- The example is plain Kotlin that names no JVM class, so the same source could be compiled for any target. Here it runs on the JVM, as every example does.
- What changes is the runtime, not the language. Without a JVM there is no `javap` and no JIT warm-up of the kind seen before, and each target has its own way to measure and to ship.
- A build file for a multiplatform project looks like the one below. It is not run here.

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

- Compare Lambdaria's Rust: the step "Report .wasm size" of `.github/workflows/ci.yml` builds the client for the browser and writes the size of the `.wasm`, plain and with `gzip -9`, to the job summary, and ADR 037 sets a ceiling on the compressed size. It is the same habit as measuring after warm-up: measure what ships, the same way every time.
- See the Kotlin docs, "Kotlin Multiplatform".
````

```notes
5 = "Common code names no JVM class."
7 = "Not run here."
```

## common.kt

```kotlin
fun describeCart(items: List<Pair<String, Int>>): String =
    buildString {
        for ((name, qty) in items) {
            append(name).append(" x").append(qty).append('\n')
        }
        append("total items: ").append(items.sumOf { it.second })
    }

fun main() {
    println(describeCart(listOf("rope" to 2, "lantern" to 1)))
}
```

```output
rope x2
lantern x1
total items: 3
```

```notes
1 = "Nothing here names a JVM class, so the same file could be compiled for another target."
2 = "`buildString` and `sumOf` belong to the common standard library."
```

## incident-branch.log

{{quiz:c5-incident-1}}

## incident-latency.log

{{quiz:c5-incident-2}}
