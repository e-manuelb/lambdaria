+++
title = "Calling Java from Kotlin"
npc = "Master Celso Vau"
hello = [
  "Welcome to the ford, traveler. On one bank is Kotlin, which writes down who may be null. On the other is Java, which wrote down nothing, and everything you need is over there.",
  "I will teach you to cross without getting wet: to call Java as if it were Kotlin, to tell what the compiler does not know, and to say it out loud at the edge.",
]
after = "Well done. You cross the ford with your types written down, and what Java does not promise stops being a surprise."

[techniques.annotate-nullability-at-the-java-edge]
name = "Annotate nullability at the Java edge"
desc = "On the Java side, `@NullMarked` makes every unannotated type non-null and `@Nullable` marks the exceptions. Kotlin reads them and shows `T` or `T?` instead of a platform type."

[techniques.make-platform-types-explicit]
name = "Make platform types explicit at once"
desc = "A Java return value has the platform type `T!`, which the compiler does not check. Write `T?` or `T` where the value enters your code, so the check happens at the edge and not far away."

[techniques.sam-conversion-for-java-callbacks]
name = "Use SAM conversion for Java callbacks"
desc = "A Java interface with one abstract method takes a Kotlin lambda, directly or as `Runnable { ... }`. No anonymous object is needed."

[techniques.catch-what-java-throws]
name = "Catch what Java throws"
desc = "Kotlin has no checked exceptions, so the compiler never asks for a `try`. Read the Java method's `throws` and catch the exceptions you can handle, or they climb as ordinary exceptions."
+++

# Java classes as Kotlin sees them

- Kotlin calls JDK classes directly, with no wrapper and no `new`.
- A Java getter and setter pair becomes a property.
- Static members are called through the class name.

## ideia.md

```md
# Java classes as Kotlin sees them
- Every Java class on the classpath, from the JDK or from a library, can be imported and used from Kotlin. The classes are the same ones Java uses: there is no conversion layer.
- A Java method `getName()` is read as the property `name`, and a pair `getName()` and `setName(...)` is a `var`. A getter alone gives a `val`.
- A boolean getter written `isDaemon()` keeps its name as the property `isDaemon`, and its setter `setDaemon(...)` writes to it.
- A constructor is called like a function, without `new`: `ArrayList<String>()`.
- A static method or field is reached through the class: `Integer.parseInt("42")`, `Integer.MAX_VALUE`.
- An example has one file, so a lesson cannot ship its own `.java` file. The examples use classes that come with the JDK.
- Compare the Java track: its master `kotlin-for-java` teaches the same boundary from the Java side.
```

```notes
4 = "`isDaemon()` becomes a property called `isDaemon`, not `daemon`."
5 = "No `new`: a constructor looks like a function call."
```

## properties.kt

```kotlin
import java.io.File

fun main() {
    val worker = Thread { }
    worker.name = "loader"
    worker.isDaemon = true
    worker.priority = 7
    println("${worker.name} daemon=${worker.isDaemon} priority=${worker.priority}")

    val report = File("/var/data/report.txt")
    println("${report.name} lives in ${report.parent}")
    println("absolute: ${report.isAbsolute}")
}
```

```output
loader daemon=true priority=7
report.txt lives in /var/data
absolute: true
```

```notes
5 = "`setName(...)` is written as an assignment."
6 = "The `is` getter and its setter become one `var`."
11 = "`getParent()` is read as the property `parent`."
12 = "`File` has only the getter `isAbsolute()`, so it is a read-only property."
```

## statics.kt

```kotlin
import java.time.LocalDate
import java.util.ArrayList

fun main() {
    val total = Integer.parseInt("42") + Integer.MAX_VALUE.toLong()
    println("total: $total")
    println("floorMod: ${Math.floorMod(-7, 3)}")

    val day = LocalDate.of(2026, 12, 21).dayOfWeek
    println("day: $day")

    val names = ArrayList<String>()
    names.add("Ana")
    names.add("Bruno")
    println("names: $names, size ${names.size}")
}
```

```output
total: 2147483689
floorMod: 2
day: MONDAY
names: [Ana, Bruno], size 2
```

```notes
5 = "Static members are reached through the class name."
9 = "`getDayOfWeek()` is the property `dayOfWeek`."
12 = "`ArrayList` is called like a function, with no `new`."
```

# Platform types

- A Java type says nothing about null, so Kotlin writes it `String!`.
- `T!` is a platform type: you may use it as `T` or as `T?`, and the compiler does not check which.
- The check happens where you pick: at the assignment, or later, on the first use.

## ideia.md

````md
# Platform types
- Java code does not tell Kotlin whether a value can be null. For a Java return type `String`, Kotlin does not know if the value is `String` or `String?`, so it gives the type `String!`, a platform type.
- You never write `String!`. You see it in error messages and in IDE hints.
- With a platform type the compiler lets you do both: call `.length` directly, or use `?.`. It checks nothing, because it knows nothing.
- If you declare the type yourself, `val zone: String = ...`, Kotlin inserts a check at that line, and a null stops the program there with a `NullPointerException` that names the Java call.
- If you let the type be inferred, the value stays `String!`, and a null only blows up when something dereferences it, perhaps in another function or another file.

```java
// What the Java side says: nothing about null.
public static String getProperty(String key)
```

````

```notes
4 = "Both ways compile, because nothing is known."
6 = "An inferred type puts it on the first use, wherever that is."
```

## platform.kt

```kotlin
fun main() {
    val zone = System.getProperty("lambdaria.zone")
    println("zone: $zone")
    println("length: ${zone?.length}")
    println("or default: ${zone ?: "north"}")
    val home = System.getProperty("user.home")
    println("home is set: ${home != null}")
}
```

```output
zone: null
length: null
or default: north
home is set: true
```

```notes
2 = "The type of `zone` is `String!`, and the property is not set."
```

## edge_fails.kt

```kotlin
fun main() {
    println("reading the zone")
    val zone: String = System.getProperty("lambdaria.zone")
    println("zone has ${zone.length} letters")
}
```

```output
reading the zone
Exception in thread "main" java.lang.NullPointerException: getProperty(...) must not be null
	at Edge_failsKt.main(edge_fails.kt:3)
	at Edge_failsKt.main(edge_fails.kt)
```

```notes
3 = "The declared `String` makes Kotlin check the value on this line."
```

## kept.kt

```kotlin
class Registry {
    val zone = System.getProperty("lambdaria.zone")

    fun label(): String = "zone-" + zone.uppercase()
}

fun main() {
    val registry = Registry()
    println("registry ready")
    try {
        println(registry.label())
    } catch (e: NullPointerException) {
        println("failed later: ${e::class.simpleName}")
    }
}
```

```output
registry ready
failed later: NullPointerException
```

```notes
2 = "No type is written, so the property is `String!`."
4 = "The null only shows up here, when `uppercase` is called."
```

## trap-kept.kt

{{quiz:c2-trap-1}}

# Nullability annotations

- `@Nullable` and `@NonNull` from JSpecify say what Java did not.
- `@NullMarked` makes every type inside non-null unless marked.
- Kotlin reads them and shows `T?` or `T` instead of `T!`.

## ideia.md

````md
# Nullability annotations
- Java can say what it means with annotations. JSpecify is one standard set: `@Nullable` on a type means it may be null, `@NonNull` means it cannot, and `@NullMarked` on a class or package makes every type inside non-null unless it is marked `@Nullable`.
- Kotlin reads these annotations. In a `@NullMarked` class, a Java `String` becomes Kotlin `String`, and `@Nullable String` becomes `String?`. The platform type is gone.
- A Kotlin caller that breaks the contract gets a compiler error, not a late `NullPointerException`: passing `null` to a non-null parameter is refused, and using a `String?` result without a check is refused.
- The annotations are type annotations, so they can sit on a part of a type: `List<@Nullable String>` is a list whose items may be null.
- Annotating needs the Java code. For a class you cannot change, write the type yourself at the edge.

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
2 = "`@NullMarked` flips the default: unmarked means non-null."
3 = "Here the annotated type is read as `String` or `String?`."
4 = "A mistake becomes a compile error."
```

## targets.kt

```kotlin
import java.lang.annotation.Target
import org.jspecify.annotations.NonNull
import org.jspecify.annotations.NullMarked
import org.jspecify.annotations.Nullable

fun targetsOf(annotation: Class<out Annotation>): List<String> =
    annotation.getAnnotation(Target::class.java).value.map { it.name }

fun main() {
    println("Nullable: ${targetsOf(Nullable::class.java)}")
    println("NonNull: ${targetsOf(NonNull::class.java)}")
    println("NullMarked: ${targetsOf(NullMarked::class.java)}")
}
```

```output
Nullable: [TYPE_USE]
NonNull: [TYPE_USE]
NullMarked: [MODULE, PACKAGE, TYPE, METHOD, CONSTRUCTOR]
```

```notes
```

## edge_typed.kt

```kotlin
fun zoneOrNull(): String? = System.getProperty("lambdaria.zone")

fun describe(zone: String?): String = when (zone) {
    null -> "no zone set"
    else -> "zone ${zone.uppercase()}"
}

fun main() {
    println(describe(zoneOrNull()))
    println(describe("north"))
}
```

```output
no zone set
zone NORTH
```

```notes
1 = "The edge declares `String?`, so the Java value is checked here."
```

## edge_refused.kt

```kotlin
fun zoneOrNull(): String? = System.getProperty("lambdaria.zone")

fun main() {
    val zone = zoneOrNull()
    println("zone has ${zone.length} letters")
}
```

```output
edge_refused.kt:5:29: error: unsafe call on receiver of nullable type 'String?'. Consider using a safe call '?.' or non-null asserted call '!!.'.
    println("zone has ${zone.length} letters")
                            ^
```

```notes
4 = "The type is `String?`, as written at the edge."
```

## incident-npe.log

{{quiz:c3-incident-1}}

# SAM conversions, collections and exceptions

- A Java interface with one method accepts a Kotlin lambda.
- Java collections arrive as Kotlin mutable collections, and some of them refuse to change.
- Kotlin has no checked exceptions: nothing forces a `try`.

## ideia.md

```md
# SAM conversions, collections and exceptions
- A SAM interface (single abstract method), such as `Runnable`, `Comparator` or `Callable`, can be written as a lambda where a Java method asks for it: `Collections.sort(names) { a, b -> ... }`.
- To build the object by itself, name the type before the lambda: `Runnable { ... }`, `Function<String, String> { ... }`.
- The last parameter of a Java method can take the lambda outside the parentheses, as for any Kotlin function.
- A Java `ArrayList` is a Kotlin `MutableList`, and a `HashMap` is a `MutableMap`. Kotlin's own `List` is the read-only view of the same thing.
- A Java collection may refuse to change: `Arrays.asList` allows `set` but not `add`, and `List.of` allows neither. Both are `MutableList` in Kotlin, so the refusal is an `UnsupportedOperationException` at run time.
- `HashMap.get` returns the value or `null`, and in Kotlin `map[key]` gives a nullable value.
- Java methods declare checked exceptions with `throws`. Kotlin does not have them: you may call such a method with no `try` and no `throws`, and the exception climbs like any other.
```

```notes
2 = "Lambda in place of an object, when the interface has one method."
3 = "A type name before the lambda builds the object by itself."
6 = "The compiler cannot see that a list refuses `add`."
8 = "Nothing forces a `try`."
```

## sam.kt

```kotlin
import java.util.Collections
import java.util.concurrent.Callable
import java.util.function.Function

fun main() {
    val names = mutableListOf("Carolina", "Ana", "Bruno")
    Collections.sort(names) { a, b -> a.length - b.length }
    println("by length: $names")

    val job = Runnable { println("running the job") }
    job.run()

    val shout = Function<String, String> { it.uppercase() + "!" }
    println(shout.apply("hello"))

    val answer = Callable { 6 * 7 }
    println("callable: ${answer.call()}")
}
```

```output
by length: [Ana, Bruno, Carolina]
running the job
HELLO!
callable: 42
```

```notes
7 = "The lambda becomes the `Comparator` that `Collections.sort` asks for."
10 = "`Runnable { ... }` builds the object by itself."
16 = "`Callable` returns a value, and the lambda's last expression is it."
```

## collections.kt

```kotlin
import java.util.Arrays
import java.util.HashMap

fun main() {
    val stock = HashMap<String, Int>()
    stock["rope"] = 3
    val lamp: Int? = stock["lamp"]
    println("lamp: $lamp, rope: ${stock["rope"]}")

    val fixed: MutableList<String> = Arrays.asList("a", "b")
    fixed[0] = "z"
    println("set works: $fixed")
    try {
        fixed.add("c")
    } catch (e: UnsupportedOperationException) {
        println("add failed: ${e::class.simpleName}")
    }

    val sealed: MutableList<String> = java.util.List.of("x", "y")
    try {
        sealed.add("w")
    } catch (e: UnsupportedOperationException) {
        println("add failed: ${e::class.simpleName}")
    }
}
```

```output
lamp: null, rope: 3
set works: [z, b]
add failed: UnsupportedOperationException
add failed: UnsupportedOperationException
```

```notes
7 = "`stock[...]` for a missing key gives `null`, so the type is `Int?`."
10 = "`Arrays.asList` has a fixed size."
```

## checked.kt

```kotlin
import java.io.IOException
import java.nio.file.Files
import java.nio.file.Path

fun readFirstLine(path: String): String = Files.readAllLines(Path.of(path)).first()

fun main() {
    Thread.sleep(10)
    println("slept with no try")
    try {
        println(readFirstLine("/nonexistent/lambdaria.txt"))
    } catch (e: IOException) {
        println("caught ${e::class.simpleName}: ${e.message}")
    }
}
```

```output
slept with no try
caught NoSuchFileException: /nonexistent/lambdaria.txt
```

```notes
5 = "This reads a file and may throw an `IOException`: no `throws` is written."
11 = "A subclass of `IOException` here, for a file that is not there."
12 = "The catch is for a case you can handle."
```

# Extra: Optional and streams

- A Java `Optional` is a box that holds a value or nothing.
- At the edge, turn it into a Kotlin nullable with `getOrNull()`.
- A Java `Stream` works from Kotlin, and Kotlin collections often do the same.

## ideia.md

```md
# Extra: Optional and streams
- A Java method may return `Optional<T>` instead of a nullable. From Kotlin it is an ordinary object with `isPresent`, `get()`, `orElse(...)` and `map { ... }`.
- `orElse(null)` hands back a platform type, `T!`. It is a null at the edge, as in the platform types chapter.
- `getOrNull()`, from `kotlin.jvm.optionals`, turns the `Optional` into `T?` directly, so the edge is explicit.
- A Kotlin function that returns `T?` is simpler than one that returns `Optional<T>`: write the Kotlin one for Kotlin callers, and convert Java's at the edge.
- `stream()` on a Java collection gives a `Stream`, and its lambdas follow the SAM rule. `Collectors` and `IntStream` work as in Java.
- Kotlin collections have `filter`, `map`, `groupBy` and more, without `stream()` and without `collect`. Use a Java stream when a Java API asks for one.
```

```notes
3 = "`orElse(null)` returns `T!`."
4 = "`getOrNull()` gives a `T?`."
6 = "A stream pipeline with a lambda per step."
```

## optional.kt

```kotlin
import java.util.Optional
import kotlin.jvm.optionals.getOrNull

fun findPrice(item: String): Optional<Int> =
    if (item == "rope") Optional.of(30) else Optional.empty()

fun main() {
    val rope = findPrice("rope")
    val lamp = findPrice("lamp")
    println("rope: ${rope.orElse(-1)}, lamp: ${lamp.orElse(-1)}")

    val bare = lamp.orElse(null)
    println("orElse(null) gives: $bare")

    val price: Int? = lamp.getOrNull()
    println("as Int?: $price")
    println("doubled: ${rope.map { it * 2 }.getOrNull()}")
}
```

```output
rope: 30, lamp: -1
orElse(null) gives: null
as Int?: null
doubled: 60
```

```notes
12 = "`orElse(null)` returns a platform type."
15 = "The type is written at the edge: `Int?`."
17 = "`map` works on the `Optional`, and `getOrNull()` leaves the box."
```

## streams.kt

```kotlin
import java.util.stream.Collectors
import java.util.stream.IntStream

fun main() {
    val words = listOf("lantern", "rope", "map", "compass")

    val long = words.stream()
        .filter { it.length > 3 }
        .map { it.uppercase() }
        .collect(Collectors.toList())
    println("stream: $long")

    val same = words.filter { it.length > 3 }.map { it.uppercase() }
    println("same as Kotlin: ${long == same}")

    val sum = IntStream.rangeClosed(1, 5).sum()
    println("sum: $sum")

    val grouped = words.stream().collect(Collectors.groupingBy { it.length })
    println("grouped: ${grouped.toSortedMap()}")
}
```

```output
stream: [LANTERN, ROPE, COMPASS]
same as Kotlin: true
sum: 15
grouped: {3=[map], 4=[rope], 7=[lantern, compass]}
```

```notes
7 = "A stream starts with `stream()` and ends with a `collect`."
13 = "The same pipeline with Kotlin's own functions needs no `collect`."
16 = "`IntStream` is a Java stream of primitive ints."
19 = "`groupingBy` takes a lambda too."
```

## incident-coupon.log

{{quiz:c5-incident-1}}

## incident-list.log

{{quiz:c5-incident-2}}
