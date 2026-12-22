+++
title = "Generics and variance"
npc = "Master Dario Varia"
hello = [
  "Welcome. A generic type is a shape with a hole in it, and whoever uses it decides what goes in the hole.",
  "Let's see how the hole is filled, how to limit it, who may stand in for whom, and what is left of that hole when the program runs.",
]
after = "Good. A producer is `out`, a consumer is `in`, and what the compiler knows does not always exist at run time."

[techniques.producers-are-out-consumers-are-in]
name = "Producers are `out`, consumers are `in`"
desc = "A type that only hands out values of `T` can be `out T`, and then `Source<String>` fits where a `Source<Any>` is asked for. A type that only takes in values of `T` can be `in T`, and the direction flips. A type that does both, like `MutableList`, stays fixed."

[techniques.bounds-say-what-a-type-needs]
name = "Bounds say what a type needs"
desc = "A bound such as `T : Comparable<T>` says what `T` must be able to do, and only then may the body use it. With more than one bound, use `where`."

[techniques.erasure-hides-type-arguments-at-runtime]
name = "Erasure hides type arguments at run time"
desc = "On the JVM, `List<String>` and `List<Int>` are the same class when the program runs. A cast to `List<T>` checks nothing, and the error shows up only when someone reads an element."
+++

# Generic classes and functions

- A generic class has a type parameter, like `Chest<T>`.
- Whoever uses it picks the `T`, and the compiler checks it at every use.
- A function can also have its own `<T>`.

## ideia.md

```md
# Generic classes and functions
- `class Chest<T>` declares a type parameter. Inside the class, `T` is a type like any other.
- `Chest("torch")` fixes `T` as `String`. The compiler infers the type from the argument.
- `open()` returns a `T`, so `chest.open().length` compiles with no cast when `T` is `String`.
- A generic function puts the `<T>` before the name: `fun <T> firstOr(...)`.
- When the list is empty, `T` does not come from the argument. Then write `emptyList<Int>()` or let another argument decide.
- The same code serves any `T`, and each use is still checked by the compiler.
- See the Kotlin docs, "Generics: in, out, where".
```

```notes
3 = "The argument `\"torch\"` decides the `T`."
4 = "No cast: the return type is already `String`."
5 = "A function's `<T>` goes before the name."
6 = "An empty list does not tell the `T`, so the type is written."
```

## chest.kt

```kotlin
class Chest<T>(private var content: T) {
    fun open(): T = content

    fun swap(next: T) {
        content = next
    }
}

fun <T> firstOr(items: List<T>, fallback: T): T =
    if (items.isEmpty()) fallback else items[0]

fun main() {
    val torch = Chest("torch")
    println(torch.open().length)
    val gold = Chest(30)
    gold.swap(45)
    println(gold.open() + 1)
    println(firstOr(listOf("map", "key"), "nothing"))
    println(firstOr(emptyList<Int>(), 0))
}
```

```output
5
46
map
0
```

```notes
1 = "`T` is picked by whoever creates the `Chest`."
5 = "`next` must have the same `T` as the chest."
9 = "A function with its own `<T>`."
14 = "`T` is `String`, so `length` exists."
17 = "`T` is `Int`, so the sum works."
19 = "With no arguments, the type is written: `emptyList<Int>()`."
```

# Bounds and where

- A bare `T` has only what every value has.
- An upper bound, `T : Comparable<T>`, says what `T` must be able to do.
- With more than one bound, a `where` clause lists them.

## ideia.md

```md
# Bounds and where
- With no bound, `T` has only `toString()`, `equals` and `hashCode`. Comparing two `T` with `>` does not compile.
- `fun <T : Comparable<T>> larger(...)` says `T` can compare itself with itself. Now `a > b` compiles.
- `larger(3, 9)` and `larger("ann", "bob")` work, because `Int` and `String` are `Comparable`.
- A type that is not `Comparable` is refused at the call, not inside the function.
- For two bounds or more, use `where T : Named, T : Heavy`. The `T` must meet all of them.
- The bound is the contract: it tells the caller what to pass and the body what to use.
- See in Lambdaria: no Kotlin link. Compare the `T: Serialize` of `encode`, in `crates/shared/src/protocol.rs`. See the Kotlin docs, "Generics: in, out, where".
```

```notes
3 = "The bound lets the body use `>`."
6 = "`where` gathers all the bounds of `T`."
```

## bounds.kt

```kotlin
fun <T : Comparable<T>> larger(a: T, b: T): T = if (a > b) a else b

interface Named {
    val name: String
}

interface Heavy {
    val weight: Int
}

class Rock(override val name: String, override val weight: Int) : Named, Heavy

fun <T> summary(thing: T): String where T : Named, T : Heavy =
    "${thing.name} weighs ${thing.weight}"

fun main() {
    println(larger(3, 9))
    println(larger("ann", "bob"))
    println(summary(Rock("granite", 12)))
}
```

```output
9
bob
granite weighs 12
```

```notes
1 = "The `Comparable<T>` bound unlocks `>`."
13 = "`where` asks for both contracts at once."
19 = "`Rock` meets both bounds."
```

## incident-bound.log

{{quiz:c2-incident-1}}

# Declaration-site variance

- `out T` says the type only hands out `T`, and `in T` that it only takes it in.
- That is why a `List<String>` is a `List<Any>`.
- A `MutableList<String>` is not a `MutableList<Any>`.

## ideia.md

```md
# Declaration-site variance
- `Source<out T>` promises `T` appears only as output. So `Source<String>` fits where a `Source<Any>` is asked for.
- `Sink<in T>` promises `T` appears only as input. So `Sink<Any>` fits where a `Sink<String>` is asked for.
- Whoever accepts any `Any` also accepts a `String`: that is why the direction flips.
- The library's `List<out E>` only reads, so a `List<String>` is a `List<Any>`.
- `MutableList<E>` reads and writes, so it stays fixed: neither direction is safe.
- If it were allowed, someone could store an `Int` through a `MutableList<Any>` view, and the owner of the `String` list would break.
- See the Kotlin docs, "Generics: in, out, where".
```

```notes
2 = "`out`: the type only hands out values of `T`."
3 = "`in`: the type only takes in values of `T`."
6 = "Writing is what blocks variance on a mutable list."
```

```panel
kind = "table"
title = "Variance"
header = ["Declared as", "Direction"]
rows = [
  ["`out T`", "producer: `Source<String>` is a `Source<Any>`"],
  ["`in T`", "consumer: `Sink<Any>` is a `Sink<String>`"],
  ["no mark", "fixed: neither direction holds"],
]
```

## variance.kt

```kotlin
interface Source<out T> {
    fun take(): T
}

interface Sink<in T> {
    fun store(item: T)
}

class TextSource(private val text: String) : Source<String> {
    override fun take(): String = text
}

class Journal : Sink<Any> {
    override fun store(item: Any) {
        println("stored $item")
    }
}

fun main() {
    val names: List<String> = listOf("ann", "bob")
    val things: List<Any> = names
    println(things.size)
    val source: Source<Any> = TextSource("map")
    println(source.take())
    val sink: Sink<String> = Journal()
    sink.store("key")
}
```

```output
2
map
stored key
```

```notes
1 = "`out T`: `T` only leaves, as a return value."
5 = "`in T`: `T` only enters, as a parameter."
21 = "A `List<String>` goes into a `List<Any>`."
23 = "`TextSource` works as a `Source<Any>`."
25 = "The `Journal` accepts `Any`, so it accepts `String`."
```

## refusal.kt

```kotlin
fun main() {
    val names: MutableList<String> = mutableListOf("ann")
    val things: MutableList<Any> = names
    things.add(42)
    println(names[0].length)
}
```

```output
refusal.kt:3:36: error: initializer type mismatch: expected 'MutableList<Any>', actual 'MutableList<String>'.
    val things: MutableList<Any> = names
                                   ^^^^^
```

```notes
3 = "Refused: a mutable list does not change type."
```

## incident-variance.log

{{quiz:c3-incident-1}}

# Use-site variance and projections

- `out` and `in` also work at a use site: `MutableList<out T>`.
- A projection with `*` says the argument does not matter.
- You read what it hands out, and write only what the type allows.

## ideia.md

```md
# Use-site variance and projections
- A class like `MutableList` cannot be `out`, but a function can ask for reading only: `MutableList<out T>`.
- `MutableList<in T>` asks for writing only: it takes a list of `T` or of a more general type.
- `move(from: MutableList<out T>, to: MutableList<in T>)` reads from one side and writes to the other.
- `MutableList<*>` is a star projection: the argument exists, but you do not know it.
- On a `MutableList<*>`, reading gives `Any?`, and writing is refused, because the compiler does not know which type fits.
- Use `*` when only the size or the identity matters.
- See the Kotlin docs, "Generics: in, out, where".
```

```notes
2 = "At the use site, `out` limits the list to reading."
4 = "The function reads from one side and writes to the other."
6 = "What you read is `Any?`, and nothing is written."
```

## projections.kt

```kotlin
fun <T> move(from: MutableList<out T>, to: MutableList<in T>) {
    for (item in from) {
        to.add(item)
    }
}

fun count(list: MutableList<*>): Int = list.size

fun main() {
    val names = mutableListOf("ann", "bob")
    val all = mutableListOf<Any>(1)
    move(names, all)
    println(all)
    println(count(names))
    val anything: MutableList<*> = names
    println(anything[0])
}
```

```output
[1, ann, bob]
2
ann
```

```notes
1 = "Reads with `out`, writes with `in`."
7 = "One star is enough to count."
12 = "`all` takes the `String`s because it is a `MutableList<Any>`."
16 = "Reading from a star gives `Any?`."
```

# Extra: type erasure

- On the JVM, the type argument disappears when the program runs.
- `List<String>` and `List<Int>` become the same class.
- A cast to `List<T>` has no way to check the elements.

## ideia.md

```md
# Extra: type erasure
- The compiler uses `T` to check the code, but the bytecode keeps only the class: that is erasure.
- `list is List<String>` does not compile, because the runtime cannot tell it from `List<Int>`. `list is List<*>` compiles.
- `list as List<T>` compiles with an unchecked cast warning, and checks no element at all.
- The error comes later, when someone reads an element with the wrong type and the compiler inserts a cast.
- That `ClassCastException` points at the read, far from the cast that lied. Look for the unchecked cast.
- To really check, test each element: `list.filterIsInstance<String>()`.
- See the Kotlin docs, "Generics: in, out, where".
```

```notes
3 = "`is List<*>` is what the runtime can prove."
4 = "The cast checks no element."
6 = "The fall comes from the read, not from the cast."
```

## erasure.kt

```kotlin
fun main() {
    val texts: List<String> = ArrayList()
    val numbers: List<Int> = ArrayList()
    println(texts.javaClass == numbers.javaClass)
    val mixed: List<Any> = listOf("a", 1, "b")
    println(mixed is List<*>)
    println(mixed.filterIsInstance<String>())
}
```

```output
true
true
[a, b]
```

```notes
4 = "Both lists have the same class at run time."
6 = "Only the shape of the list can be checked."
7 = "This one checks each element."
```

## late_fall.kt

```kotlin
fun <T> readAll(raw: List<Any>): List<T> {
    @Suppress("UNCHECKED_CAST")
    return raw as List<T>
}

fun main() {
    val names: List<String> = readAll(listOf(1, 2, 3))
    println(names.size)
    val first: String = names[0]
    println(first)
}
```

```output
3
Exception in thread "main" java.lang.ClassCastException: class java.lang.Integer cannot be cast to class java.lang.String (java.lang.Integer and java.lang.String are in module java.base of loader 'bootstrap')
	at Late_fallKt.main(late_fall.kt:9)
	at Late_fallKt.main(late_fall.kt)
```

```notes
3 = "The cast passes: it does not look at the elements."
8 = "The size works, and the error has not happened yet."
9 = "The fall comes at the read, after the cast."
```

## incident-fall.log

{{quiz:c5-incident-1}}

## trap-list.kt

{{quiz:c5-trap-1}}
