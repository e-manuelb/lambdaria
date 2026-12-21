+++
title = "Inline, reified and sequences"
npc = "Master Ildo Embute"
hello = [
  "Welcome, traveler. In this workshop every call has a price, and the craft is knowing when the price is worth paying.",
  "I will show you what `inline` copies, how `reified` keeps a type alive, and why a long chain can do far more work than it seems.",
]
after = "Well done. You know what the compiler copies, which type survives until run time, and when a chain should go one element at a time."

[techniques.inline-for-lambda-heavy-helpers]
name = "Inline the lambda-heavy helpers"
desc = "A small helper that takes lambdas and is called in a hot place pays for a call and a function object per lambda (a capturing one is new on each run). `inline` copies the helper and the lambda into the caller, and an inline lambda can still `return` from the outer function."

[techniques.reified-instead-of-class-argument]
name = "Use `reified` instead of passing a `Class`"
desc = "An `inline` function with `reified T` can use `T` at run time with `is`, `as` and `T::class`. The caller writes `pick<String>(items)`, not `pick(items, String::class.java)`."

[techniques.sequences-for-long-chains]
name = "Sequences for long chains on big inputs"
desc = "A `List` pipeline runs each step over the whole list and builds a new list at every step. A `Sequence` passes one element at a time through all the steps and can stop early, with no list in between."

[techniques.primitive-arrays-instead-of-boxed]
name = "Primitive arrays instead of boxed ones"
desc = "`List<Int>` and `Array<Int>` hold `Integer` objects, while `IntArray` holds plain `int` values in one block. For a large block of numbers, the primitive array saves memory and the boxing."
+++

# What inline copies

- A call to a function that takes a lambda passes a function object and runs the body behind a call.
- `inline` copies the function body, and the lambda's body, into each place that calls it.
- `javap -c -p` shows the difference: with `inline` the caller holds the copy and makes no call.

## ideia.md

```md
# What inline copies
- A normal call to a function that takes a lambda hands over a function object, and the body runs behind a call.
- `inline` tells the compiler to copy the function's body, and the body of the lambda you pass, into each place that calls it.
- The call and the function object disappear from the caller. The function still exists as a method, for callers that cannot inline it, as the listings show.
- The price is size: every call site gets its own copy, so inline only small helpers that take lambdas.
- A function with no lambda parameter gains little from `inline`.
- Read the two listings side by side: with `inline`, `greet` holds the `println` twice and never calls `twice`. Without it, `greet` builds a function object and calls `twice` with it.
- See the Kotlin docs, "Inline functions".
```

```notes
4 = "The function stays as a method too."
6 = "No lambda parameter, no gain."
```

## copy.kt

```kotlin
inline fun twice(action: () -> Unit) {
    action()
    action()
}

fun greet() {
    twice { println("hi") }
}
```

```output
Compiled from "copy.kt"
public final class CopyKt {
  public static final void twice(kotlin.jvm.functions.Function0<kotlin.Unit>);
    Code:
         0: aload_0
         1: ldc           #10                 // String action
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

  public static final void greet();
    Code:
         0: iconst_0
         1: istore_0
         2: iconst_0
         3: istore_1
         4: ldc           #29                 // String hi
         6: getstatic     #35                 // Field java/lang/System.out:Ljava/io/PrintStream;
         9: swap
        10: invokevirtual #41                 // Method java/io/PrintStream.println:(Ljava/lang/Object;)V
        13: nop
        14: nop
        15: iconst_0
        16: istore_1
        17: ldc           #29                 // String hi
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
1 = "`inline` asks the compiler to copy this body into every caller."
7 = "In the listing, `greet` holds two copies of the `println` and no call to `twice`."
```

## call.kt

```kotlin
fun twice(action: () -> Unit) {
    action()
    action()
}

fun greet() {
    twice { println("hi") }
}
```

```output
Compiled from "call.kt"
public final class CallKt {
  public static final void twice(kotlin.jvm.functions.Function0<kotlin.Unit>);
    Code:
         0: aload_0
         1: ldc           #10                 // String action
         3: invokestatic  #16                 // Method kotlin/jvm/internal/Intrinsics.checkNotNullParameter:(Ljava/lang/Object;Ljava/lang/String;)V
         6: aload_0
         7: invokeinterface #22,  1           // InterfaceMethod kotlin/jvm/functions/Function0.invoke:()Ljava/lang/Object;
        12: pop
        13: aload_0
        14: invokeinterface #22,  1           // InterfaceMethod kotlin/jvm/functions/Function0.invoke:()Ljava/lang/Object;
        19: pop
        20: return

  public static final void greet();
    Code:
         0: invokedynamic #42,  0             // InvokeDynamic #0:invoke:()Lkotlin/jvm/functions/Function0;
         5: invokestatic  #44                 // Method twice:(Lkotlin/jvm/functions/Function0;)V
         8: return

  private static final kotlin.Unit greet$lambda$0();
    Code:
         0: ldc           #46                 // String hi
         2: getstatic     #52                 // Field java/lang/System.out:Ljava/io/PrintStream;
         5: swap
         6: invokevirtual #58                 // Method java/io/PrintStream.println:(Ljava/lang/Object;)V
         9: getstatic     #64                 // Field kotlin/Unit.INSTANCE:Lkotlin/Unit;
        12: areturn
}
```

```notes
1 = "Without `inline`, `twice` is an ordinary method that receives a function object."
7 = "The lambda becomes a function object built by an `invokedynamic`, and `greet` calls `twice` with it."
```

# Returns in inline lambdas

- A `return` inside an inline lambda leaves the function that called it, not only the lambda.
- `return@forEach` leaves only the current turn, and `crossinline` forbids the non-local `return`.
- `noinline` keeps one lambda parameter as a real object, so it can be stored.

## ideia.md

```md
# Returns in inline lambdas
- The lambda you pass to an `inline` function is copied into the caller, so a plain `return` inside it returns from the caller. That is a non-local return.
- The stdlib's `forEach`, `map` and `let` are inline, so they allow it. In `firstNegative`, the `return` ends the whole function as soon as it finds a negative number.
- `return@forEach` leaves only the current turn of the lambda, like `continue` in a loop.
- A lambda that does not run in place, such as one called inside a `Runnable` on another thread, could return after the caller is gone. `crossinline` marks such a parameter, and a `return` inside it is refused by the compiler.
- `noinline` marks a lambda parameter that is not copied. It stays a real object that you can store or pass on, while the other lambda parameters are still inlined.
- Before you write `return` in a lambda, ask which function it leaves.
- See the Kotlin docs, "Inline functions" and "Returns and jumps".
```

```notes
2 = "The `return` is copied into the caller."
5 = "The compiler refuses a `return` that could outlive the caller."
```

## leave.kt

```kotlin
fun firstNegative(values: List<Int>): Int? {
    values.forEach { value ->
        if (value < 0) return value
    }
    return null
}

fun sumNonNegative(values: List<Int>): Int {
    var total = 0
    values.forEach { value ->
        if (value < 0) return@forEach
        total += value
    }
    return total
}

fun main() {
    println(firstNegative(listOf(4, 7, -2, 9)))
    println(firstNegative(listOf(1, 2, 3)))
    println(sumNonNegative(listOf(4, 7, -2, 9)))
}
```

```output
-2
null
20
```

```notes
3 = "This `return` leaves `firstNegative`, not only the lambda."
11 = "`return@forEach` ends only this turn of the lambda."
```

## escape.kt

```kotlin
inline fun runLater(crossinline action: () -> Unit): Runnable {
    return Runnable { action() }
}

fun main() {
    val task = runLater { return }
    task.run()
}
```

```output
escape.kt:6:27: error: 'return' is prohibited here.
    val task = runLater { return }
                          ^^^^^^
```

```notes
1 = "`crossinline` forbids a `return` that leaves the caller."
2 = "The lambda runs later, inside a `Runnable`, maybe after `main` is gone."
6 = "The compiler refuses the `return` here."
```

## keep.kt

```kotlin
val saved = mutableListOf<() -> String>()

inline fun remember(noinline callback: () -> String, build: () -> String): String {
    saved.add(callback)
    return build()
}

fun main() {
    val built = remember({ "first" }) { "second" }
    println(built)
    println(saved.map { it() })
}
```

```output
second
[first]
```

```notes
3 = "`noinline` keeps `callback` as a real object, so it can be stored. `build` is still inlined."
4 = "Storing it is allowed only because it was not inlined."
11 = "The stored lambda runs after `remember` has returned."
```

## trap-return.kt

{{quiz:c2-trap-1}}

# reified instead of a Class

- On the JVM a generic `T` is erased, so `value is T` does not compile.
- The old way passes a `Class<T>` and calls `isInstance` and `cast`.
- `inline fun <reified T>` keeps `T` as a real type in each call site's copy.

## ideia.md

```md
# reified instead of a Class
- On the JVM the `T` of a generic function is erased: inside the body there is no `T` to look at, so `value is T` does not compile, as the compile-only example shows.
- The old fix is to pass the type as a `Class<T>` argument and call `isInstance` and `cast`. Every caller must write `String::class.java`.
- `inline fun <reified T>` keeps `T` as a real type in the copy made at each call site, so `is T`, `as T` and `T::class` work.
- The caller writes `pick<String>(items)`, or lets the compiler infer the type.
- `reified` needs `inline`, because only an inlined body is compiled with the real type. A function that is not inline cannot have a `reified` parameter, and Java cannot call a reified function.
- Compare Lambdaria's Rust: the C1 master `content/rust/performance/01-rust-zero-cost-and-memory-layout` teaches monomorphization, one copy of a generic function for each type. A `reified` function also gets a copy for each call site, and the cost is the same: code size.
- See the Kotlin docs, "Inline functions".
```

```notes
3 = "The `Class` argument is the old way."
5 = "The type is part of the call, in angle brackets."
```

## erased.kt

```kotlin
fun <T> isOfType(value: Any): Boolean = value is T

fun main() {
    println(isOfType<String>("axe"))
}
```

```output
erased.kt:1:50: error: cannot check for instance of erased type 'T (of fun <T> isOfType)'.
fun <T> isOfType(value: Any): Boolean = value is T
                                                 ^
```

```notes
1 = "Without `reified`, `T` is erased: there is nothing to check against."
```

## withclass.kt

```kotlin
fun <T : Any> pick(items: List<Any>, type: Class<T>): List<T> =
    items.filter { type.isInstance(it) }.map { type.cast(it) }

fun main() {
    val bag: List<Any> = listOf("axe", 3, "rope", 9, 2.5)
    println(pick(bag, String::class.java))
    println(pick(bag, Number::class.java))
}
```

```output
[axe, rope]
[3, 9, 2.5]
```

```notes
1 = "The type travels as a `Class` argument."
6 = "Every caller has to write `String::class.java`."
```

## reified.kt

```kotlin
inline fun <reified T> pick(items: List<Any>): List<T> =
    items.filter { it is T }.map { it as T }

inline fun <reified T> nameOf(): String = T::class.simpleName ?: "?"

fun main() {
    val bag: List<Any> = listOf("axe", 3, "rope", 9, 2.5)
    println(pick<String>(bag))
    println(pick<Number>(bag))
    println(nameOf<Double>())
}
```

```output
[axe, rope]
[3, 9, 2.5]
Double
```

```notes
1 = "`reified` is allowed because the function is `inline`: each call gets a copy compiled with the real `T`."
2 = "`is T` and `as T` work in the body."
4 = "`T::class` works too, which a plain `T` could not do."
8 = "The type goes in angle brackets, with no `Class` argument."
```

# Sequence or List

- Each `List` step runs over every element and builds a new list before the next step.
- A `Sequence` is lazy: nothing runs until a terminal operation asks, and each element goes through all the steps.
- Counting the elements each step touches shows the difference without any timing.

## ideia.md

```md
# Sequence or List
- Each step of a `List` pipeline runs over every element and builds a new list before the next step.
- A `Sequence` is lazy: the steps do nothing until a terminal operation such as `toList()`, `first()` or `sum()` asks for elements.
- Then each element goes through all the steps before the next one starts, and the terminal operation can stop early. `take(3)` stops asking after the third result.
- The examples count touches, because counts are the same on every run and timings are not.
- The gain is real for a big input, or when the chain stops early. For a short list, or a chain that must see every element anyway, a `List` is as good and simpler.
- `asSequence()` starts a sequence and `toList()` ends it. With no terminal operation it never runs.
- See the Kotlin docs, "Sequences".
```

```notes
4 = "Per element, not per step."
5 = "Counts, not timings."
```

## eager.kt

```kotlin
fun main() {
    var filterCount = 0
    var mapCount = 0
    val result = (1..1000).toList()
        .filter { filterCount++; it % 2 == 0 }
        .map { mapCount++; it * 3 }
        .take(3)
    println(result)
    println("filter touched $filterCount, map touched $mapCount")
}
```

```output
[6, 12, 18]
filter touched 1000, map touched 500
```

```notes
4 = "`toList()` builds a list of a thousand numbers."
5 = "`filter` builds a list of 500."
6 = "`map` builds another list of 500."
7 = "`take(3)` cuts only after both lists exist."
```

## lazy.kt

```kotlin
fun main() {
    var filterCount = 0
    var mapCount = 0
    val result = (1..1000).asSequence()
        .filter { filterCount++; it % 2 == 0 }
        .map { mapCount++; it * 3 }
        .take(3)
        .toList()
    println(result)
    println("filter touched $filterCount, map touched $mapCount")
}
```

```output
[6, 12, 18]
filter touched 6, map touched 3
```

```notes
4 = "`asSequence()` makes the steps lazy."
5 = "`filter` runs only as far as the third even number."
7 = "`take(3)` stops asking for elements after the third result."
8 = "`toList()` starts the work."
```

## noend.kt

```kotlin
fun main() {
    val steps = sequenceOf(1, 2, 3)
        .filter { println("filter $it"); it != 2 }
        .map { println("map $it"); it * 10 }
    println("pipeline built")
    println(steps.toList())
}
```

```output
pipeline built
filter 1
map 1
filter 2
filter 3
map 3
[10, 30]
```

```notes
3 = "Declaring the steps prints nothing."
6 = "Only `toList()` starts the work, one element at a time."
```

## incident-copies.log

{{quiz:c4-incident-1}}

# Extra: boxing in generic code

- A generic type argument is an object on the JVM, so `List<Int>` holds `Integer` objects.
- `IntArray` is a real `int[]`: one block of plain numbers, with no boxing.
- For a large block of numbers read in loops, prefer the primitive array.

## ideia.md

```md
# Extra: boxing in generic code
- A type argument is always an object on the JVM, so a `List<Int>` holds `Integer` objects, not plain `int` values.
- Putting an `Int` in the list boxes it with `Integer.valueOf`, and reading one out unboxes it with `intValue`. The first listing shows the unboxing in `sumList`, and none in `sumArray`.
- `IntArray` is a real `int[]`: one block of plain numbers, read with `iaload`, with no object per element.
- `Array<Int>` is an `Integer[]`: an array of objects. An `Int?` is boxed too, because a plain `int` cannot be null. The second example prints the JVM class of each.
- For a large block of numbers that you read and write in loops, prefer `IntArray`, `LongArray` or `DoubleArray`, and convert once at the edge with `toIntArray()`.
- For a small list the boxing costs little, and a `List<Int>` stays the clearer choice.
- See the Kotlin docs, "Arrays".
```

```notes
2 = "One object per element."
5 = "`Int?` needs a box to hold null."
```

## boxes.kt

```kotlin
fun sumList(values: List<Int>): Int {
    var total = 0
    for (v in values) total += v
    return total
}

fun sumArray(values: IntArray): Int {
    var total = 0
    for (v in values) total += v
    return total
}
```

```output
Compiled from "boxes.kt"
public final class BoxesKt {
  public static final int sumList(java.util.List<java.lang.Integer>);
    Code:
         0: aload_0
         1: ldc           #10                 // String values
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

  public static final int sumArray(int[]);
    Code:
         0: aload_0
         1: ldc           #10                 // String values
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
3 = "Each element comes out of the list as an `Integer`, and `intValue` unboxes it."
9 = "Each element is read straight from the `int[]` with `iaload`."
```

## arrays.kt

```kotlin
fun main() {
    val plain: Int = 5
    val maybe: Int? = 5
    println(plain.javaClass.name)
    println(maybe!!.javaClass.name)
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
4 = "A plain `Int` is a JVM `int`."
5 = "An `Int?` can hold null, so it is a `java.lang.Integer`."
8 = "An element read from a list is boxed too."
```

## incident-samples.log

{{quiz:c5-incident-1}}

## incident-cast.log

{{quiz:c5-incident-2}}
