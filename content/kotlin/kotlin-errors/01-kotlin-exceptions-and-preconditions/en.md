+++
title = "Exceptions and preconditions"
npc = "Master Zacarias Rede"
hello = [
  "Ah, a traveler. Sit down, and mind the crash of the kettle: something always falls over in this trade.",
  "Failure is not a shame. Hiding it is. Let's learn to throw, to catch, and to say what went wrong.",
]
after = "Well done. Your failures now say who, where and why, and your doors close behind you."

[techniques.catch-the-specific-exception]
name = "Catch the exception you expect"
desc = "A `catch` names the one failure you know how to handle, such as `NumberFormatException`. A `catch (e: Exception)` also swallows your own bugs, and the program goes on with a wrong answer."

[techniques.pass-the-cause-when-rethrowing]
name = "Pass the cause when rethrowing"
desc = "When you catch one exception and throw another, give the old one as the second argument, so the log keeps a \"Caused by\" line that leads back to the real failure."

[techniques.use-closes-on-every-path]
name = "`use` closes on every path"
desc = "`resource.use { ... }` closes the resource when the block ends, by returning or by throwing. A `close()` written after the work is skipped when the work throws."

[techniques.require-for-arguments-check-for-state]
name = "`require` for arguments, `check` for state"
desc = "`require` throws `IllegalArgumentException` for a bad input, and `check` and `error` throw `IllegalStateException` for a wrong state. The type tells the reader whose fault it is."
+++

# Throw and the stack trace

- `throw` stops a function and hands an exception to its caller.
- An exception nobody catches ends the program, prints a stack trace and exits with code 1.
- A new exception can carry the old one as its cause.

## ideia.md

```md
# Throw and the stack trace
- `throw` stops the current function and hands an exception to the caller, and on up, until a `catch` takes it.
- If no `catch` takes it, the program ends: type, message and stack trace go to stderr, and the exit code is 1.
- The stack trace lists the calls, innermost first, each with a file and a line.
- `catch (e: T)` takes `T` and its subtypes, such as a `RuntimeException` and those below it. `e.message` is the text given at the `throw`.
- When you catch one exception and throw another, pass the old one as the cause: `throw OrderFailed("...", e)`. Without it, the log hides what really failed.
- Compare Lambdaria's Rust: `main` in `crates/content/src/main.rs` returns an `ExitCode`, the explicit form of the 0 or 1 a program ends with.
- See the Kotlin docs, "Exceptions".
```

```notes
3 = "The exit code is what a script or a CI job sees."
6 = "The cause travels inside the new exception."
```

## throwing.kt

```kotlin
fun parseAge(text: String): Int {
    val age = text.toInt()
    if (age < 0) {
        throw IllegalArgumentException("age cannot be negative: $age")
    }
    return age
}

fun main() {
    println(parseAge("12"))
    println(parseAge("-4"))
    println("never printed")
}
```

```output
12
Exception in thread "main" java.lang.IllegalArgumentException: age cannot be negative: -4
	at ThrowingKt.parseAge(throwing.kt:4)
	at ThrowingKt.main(throwing.kt:11)
	at ThrowingKt.main(throwing.kt)
```

```notes
4 = "`throw` leaves `parseAge` here, and nothing after it runs."
11 = "No `catch` anywhere, so the program ends on this call."
```

## cause.kt

```kotlin
class OrderFailed(message: String, cause: Throwable? = null) : Exception(message, cause)

fun save(id: Int) {
    throw IllegalStateException("disk full")
}

fun place(id: Int) {
    try {
        save(id)
    } catch (e: IllegalStateException) {
        throw OrderFailed("could not save order $id", e)
    }
}

fun main() {
    try {
        place(7)
    } catch (e: OrderFailed) {
        println(e.message)
        println(e.cause?.message)
    }
}
```

```output
could not save order 7
disk full
```

```notes
1 = "A custom exception hands its cause up to `Exception`."
11 = "The new error keeps the old one as its second argument."
20 = "The cause is still there, one step down."
```

## incident-order.log

{{quiz:c1-incident-1}}

# No checked exceptions, and try as an expression

- Kotlin never forces you to catch or declare an exception.
- `try` gives a value, and so does `throw`, whose type is `Nothing`.
- Catch the type you expect, not `Exception`.

## ideia.md

```md
# No checked exceptions, and try as an expression
- Kotlin has no checked exceptions: a function does not declare what it throws, and no caller is forced to catch.
- `try` is an expression. Its value is the last expression of the `try` block, or of the `catch` block that ran.
- `throw` is an expression too, of type `Nothing`, so `value ?: throw ...` is a valid line.
- A function declared `: Nothing` never returns, and the compiler knows that code after it is not reached.
- Several `catch` clauses are tried in order, so put the narrow type before the broad one.
- `catch (e: Exception)` also takes your own bugs, such as a bad index, and turns them into a normal-looking answer.
- Catch the type you can handle, and let the rest travel.
- See the Kotlin docs, "Exceptions".
```

```notes
2 = "Nothing in the signature warns the caller."
3 = "The `try` itself is the value of the line."
4 = "A `throw` fits where a value is expected."
7 = "A broad `catch` is a way to hide a mistake."
```

## expressions.kt

```kotlin
fun fail(message: String): Nothing = throw IllegalStateException(message)

fun main() {
    val a = try { "42".toInt() } catch (e: NumberFormatException) { 0 }
    val b = try { "4x2".toInt() } catch (e: NumberFormatException) { 0 }
    println(a + b)
    val ports = mapOf("http" to 80)
    val http: Int = ports["http"] ?: fail("no port for http")
    println(http)
    val ftp: Int = ports["ftp"] ?: fail("no port for ftp")
    println(ftp)
}
```

```output
42
80
Exception in thread "main" java.lang.IllegalStateException: no port for ftp
	at ExpressionsKt.fail(expressions.kt:1)
	at ExpressionsKt.main(expressions.kt:10)
	at ExpressionsKt.main(expressions.kt)
```

```notes
1 = "`Nothing` says this function always throws."
5 = "The `catch` gives `0`, and the `try` still has a value."
10 = "The missing key makes `fail` run, and the program ends."
```

## unchecked.kt

```kotlin
import java.io.File
import java.io.IOException

fun firstLine(path: String): String = File(path).readLines().first()

fun main() {
    try {
        println(firstLine("/no/such/file.txt"))
    } catch (e: IOException) {
        println("could not read: ${e::class.simpleName}")
    }
}
```

```output
could not read: FileNotFoundException
```

```notes
4 = "No `throws` here: reading can fail, and the compiler does not ask."
9 = "The caller catches only because it chose to."
```

## specific.kt

```kotlin
val raw = listOf("7", "x", "9")

fun broad(i: Int): Int =
    try { raw[i].toInt() } catch (e: Exception) { -1 }

fun narrow(i: Int): Int =
    try { raw[i].toInt() } catch (e: NumberFormatException) { -1 }

fun main() {
    println(broad(1))
    println(broad(5))
    println(narrow(1))
    try {
        println(narrow(5))
    } catch (e: IndexOutOfBoundsException) {
        println("a bug surfaced: ${e::class.simpleName}")
    }
}
```

```output
-1
-1
-1
a bug surfaced: ArrayIndexOutOfBoundsException
```

```notes
4 = "`Exception` takes a bad index as well as a bad number."
11 = "Index 5 does not exist, yet this prints `-1`."
14 = "With the narrow `catch`, the bad index is not hidden."
```

## trap-catch.kt

{{quiz:c2-trap-1}}

# finally and use

- `finally` runs whether the `try` ends normally, by `return` or by an exception.
- `use` closes a `Closeable` when its block ends.
- A plain `close()` after the work is skipped when the work throws.

## ideia.md

```md
# finally and use
- `finally` runs after the `try` and any `catch`, on a normal end, on a `return` and on an exception.
- Use it for cleanup that must happen: release, unlock, close.
- `use` is for anything `Closeable`: `resource.use { ... }` closes it when the block ends, by returning or by throwing.
- A `close()` written after the work is skipped when the work throws, and the resource leaks.
- A leaked file handle stays open until the process ends, and the system has only so many.
- Prefer `use` to a hand-written `try`/`finally` when the thing has a `close()`.
- See the Kotlin docs, "Exceptions".
```

```notes
2 = "Cleanup that runs on every path."
6 = "The leak stays quiet until the limit is hit."
```

## cleanup.kt

```kotlin
class Lamp(val name: String) : java.io.Closeable {
    init {
        println("$name lit")
    }

    override fun close() {
        println("$name out")
    }
}

fun main() {
    try {
        println("work")
        throw IllegalStateException("gust")
    } catch (e: IllegalStateException) {
        println("caught ${e.message}")
    } finally {
        println("finally runs")
    }
    Lamp("porch").use { println("inside ${it.name}") }
    try {
        Lamp("cellar").use { throw IllegalStateException("trapdoor") }
    } catch (e: IllegalStateException) {
        println("after: ${e.message}")
    }
}
```

```output
work
caught gust
finally runs
porch lit
inside porch
porch out
cellar lit
cellar out
after: trapdoor
```

```notes
1 = "`Closeable` is the contract `use` relies on."
17 = "The `finally` runs after the `catch`."
20 = "`use` closes the lamp when the block ends."
22 = "The block throws, and `use` still closes the lamp first."
```

## early_return.kt

```kotlin
fun pick(items: List<String>): String {
    try {
        return items.first()
    } finally {
        println("cleanup")
    }
}

fun main() {
    println(pick(listOf("rope")))
    try {
        pick(emptyList())
    } catch (e: NoSuchElementException) {
        println("empty: ${e.message}")
    }
}
```

```output
cleanup
rope
cleanup
empty: List is empty.
```

```notes
3 = "The `return` is ready, and `finally` still runs first."
12 = "The empty list throws, and `finally` runs again on the way out."
```

## incident-file.log

{{quiz:c3-incident-1}}

# require, check and error

- `require` and `requireNotNull` throw `IllegalArgumentException`.
- `check` and `error` throw `IllegalStateException`.
- Use `require` for what the caller gave, and `check` for what the object holds.

## ideia.md

```md
# require, check and error
- `require(condition) { message }` throws `IllegalArgumentException` when the condition is false. Use it for the arguments a caller gave.
- `requireNotNull(value) { message }` does the same for `null`, and gives back the value as non-null.
- `check(condition) { message }` throws `IllegalStateException`. Use it for what the object holds: a state that should be true here.
- `error(message)` throws `IllegalStateException` at once, for a branch that should not happen.
- Without a message block, the message is a stock phrase, so write one.
- After `require(x != null)`, the compiler smart casts `x` to non-null.
- The exception type tells the reader whose fault it is: the caller's, or the code's own.
- See the Kotlin docs, "Exceptions".
```

```notes
2 = "A bad argument is the caller's fault."
4 = "A bad state is the object's own problem."
7 = "A check the compiler understands."
```

## preconditions.kt

```kotlin
fun show(step: () -> Unit) {
    try {
        step()
    } catch (e: RuntimeException) {
        println("${e::class.simpleName}: ${e.message}")
    }
}

fun main() {
    val seats = 0
    val guest: String? = null
    show { require(seats > 0) { "no seats left" } }
    show { require(seats > 0) }
    show { requireNotNull(guest) }
    show { check(seats > 0) { "gate not open" } }
    show { error("gate jammed") }
}
```

```output
IllegalArgumentException: no seats left
IllegalArgumentException: Failed requirement.
IllegalArgumentException: Required value was null.
IllegalStateException: gate not open
IllegalStateException: gate jammed
```

```notes
12 = "An argument problem, with our own message."
13 = "No message block gives a stock phrase."
14 = "A `null` where a value was required."
15 = "A state problem has another type."
16 = "`error` is a `check` that always fails."
```

## required_value.kt

```kotlin
fun greet(name: String?): String {
    val safe = requireNotNull(name) { "name is missing" }
    return "hello " + safe.uppercase()
}

fun shout(name: String?): String {
    require(name != null) { "name is missing" }
    return name.uppercase()
}

fun main() {
    println(greet("ana"))
    println(shout("bo"))
    try {
        greet(null)
    } catch (e: IllegalArgumentException) {
        println(e.message)
    }
}
```

```output
hello ANA
BO
name is missing
```

```notes
2 = "The result of `requireNotNull` is a `String`, not a `String?`."
8 = "After `require`, `name` is smart cast to `String`."
15 = "A `null` here ends in the exception."
```

## incident-bridge.log

{{quiz:c4-incident-1}}

# Extra: exceptions or return values

- An expected failure, such as bad user input, fits a return value.
- `toIntOrNull`, `getOrNull` and `firstOrNull` return `null` instead of throwing.
- A broken rule of the code fits an exception.

## ideia.md

```md
# Extra: exceptions or return values
- Some failures are expected: a typed number that is not a number, a key that is missing. A return value says it without a `try`.
- `toIntOrNull()`, `getOrNull(i)` and `firstOrNull { ... }` give `null` when there is nothing to give.
- `toInt()`, `list[i]` and `first()` throw instead. Use them when a failure would mean a bug.
- A function whose failure is part of its answer can return a nullable type, and the caller must look at it.
- A broken rule, such as an argument that was never allowed, is for `require`.
- Bad input is an answer to give. A bug is a stop to make.
- See the Kotlin docs, "Exceptions".
```

```notes
6 = "A rule for the code to keep, not a result to return."
7 = "The two kinds of failure get two tools."
```

## expected.kt

```kotlin
fun main() {
    println("42".toIntOrNull())
    println("4x".toIntOrNull())
    val ids = listOf(4, 8)
    println(ids.getOrNull(1))
    println(ids.getOrNull(7))
    println(mapOf("a" to 1)["b"])
    println(ids.firstOrNull { it > 10 })
    println("3.5".toDoubleOrNull() ?: 0.0)
}
```

```output
42
null
8
null
null
null
3.5
```

```notes
3 = "No exception: the failure is the `null`."
6 = "Index 7 is out of range, and `null` is the answer."
9 = "`?:` gives a default for the missing case."
```

## choice.kt

```kotlin
fun parseLevel(text: String): Int? {
    val n = text.toIntOrNull() ?: return null
    return if (n in 1..9) n else null
}

fun levelName(level: Int): String {
    require(level in 1..9) { "level out of range: $level" }
    return "L$level"
}

fun main() {
    for (input in listOf("3", "x", "12")) {
        val level = parseLevel(input)
        println(if (level == null) "bad input: $input" else levelName(level))
    }
    println(levelName(0))
}
```

```output
L3
bad input: x
bad input: 12
Exception in thread "main" java.lang.IllegalArgumentException: level out of range: 0
	at ChoiceKt.levelName(choice.kt:7)
	at ChoiceKt.main(choice.kt:16)
	at ChoiceKt.main(choice.kt)
```

```notes
1 = "Typed text can be wrong, so the function answers `null`."
7 = "A level that should never arrive here is a bug, so it throws."
16 = "The code itself breaks its rule, and the program stops."
```
