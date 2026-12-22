+++
title = "Result and runCatching"
npc = "Master Luma Resgate"
hello = [
  "Welcome to the rescue post. Here a failure is not a surprise: it is a value that waits on the table until someone reads it.",
  "A try block catches a fall. A Result keeps the fall in a box, so you can carry it, look at it, and decide what to do. Let me show you the box.",
]
after = "Good. Catch at the edge, keep the reason, and never hide a failure behind a number that looks fine."

[techniques.run-catching-only-at-the-edge]
name = "`runCatching` only at the edge"
desc = "Wrap a call in `runCatching` where a failure becomes a decision: a default, a message, a retry. Deep inside the code, let the exception travel, so it is not turned into a value no one reads."

[techniques.rethrow-cancellation-after-catching]
name = "Rethrow cancellation after catching"
desc = "`runCatching` catches every `Throwable`, and `CancellationException` is one of them. When a block may be cancelled, check for it after the catch and throw it again."

[techniques.nullable-return-for-one-reason]
name = "A nullable return for one reason to fail"
desc = "When there is a single way to miss, like `toIntOrNull`, return `null`. Use `Result` when the caller needs to know why, and a plain default only when the failure is also logged."
+++

# Result, runCatching and getOrNull

- A `Result<T>` holds a value or an exception, and `runCatching` builds one from a block.
- `isSuccess`, `getOrNull` and `exceptionOrNull` ask what is inside.
- `getOrThrow` throws the stored exception again.

## ideia.md

```md
# Result, runCatching and getOrNull
- A `Result<T>` holds either a value or an exception, never both.
- `runCatching { ... }` runs the block. If it returns, you get `Success(value)`. If it throws, you get `Failure(exception)`.
- `isSuccess` and `isFailure` tell which one it is.
- `getOrNull()` gives the value, or `null` on a failure. `exceptionOrNull()` gives the exception, or `null` on a success.
- `getOrThrow()` gives the value, or throws the stored exception again, with its original cause and trace.
- Printing a `Result` shows `Success(...)` or `Failure(...)`, so a failure is easy to see in a log.
- Compare Lambdaria's Rust: `AtlasError` in `crates/content/src/error.rs` implements `From<serde_json::Error>`, so `?` turns a library failure into its own error. Kotlin has no `?`: you read a `Result` with the calls above.
- See the Kotlin docs, "Exceptions", and the API page of `kotlin.Result`.
```

```notes
3 = "`runCatching` turns a throw into a `Failure`."
5 = "`getOrNull()` hides the reason, so use it with care."
6 = "`getOrThrow()` throws the same exception again."
```

## readings.kt

```kotlin
fun parseLevel(text: String): Int = text.trim().toInt()

fun main() {
    val good = runCatching { parseLevel(" 42 ") }
    val bad = runCatching { parseLevel("high") }
    println(good)
    println(bad)
    println(good.isSuccess)
    println(bad.isFailure)
    println(good.getOrNull())
    println(bad.getOrNull())
    println(bad.exceptionOrNull()?.message)
}
```

```output
Success(42)
Failure(java.lang.NumberFormatException: For input string: "high")
true
true
42
null
For input string: "high"
```

```notes
4 = "The block returns, so this is a `Success`."
5 = "`toInt` throws here, so this is a `Failure`."
6 = "A `Result` prints its state and what it holds."
11 = "A failure has no value, so `getOrNull` gives `null`."
12 = "The exception stays available, with its message."
```

## unwrap_crash.kt

```kotlin
fun main() {
    val level = runCatching { "high".toInt() }
    println("checked: ${level.isFailure}")
    println(level.getOrThrow())
}
```

```output
checked: true
Exception in thread "main" java.lang.NumberFormatException: For input string: "high"
	at java.base/java.lang.NumberFormatException.forInputString(NumberFormatException.java:67)
	at java.base/java.lang.Integer.parseInt(Integer.java:565)
	at java.base/java.lang.Integer.parseInt(Integer.java:662)
	at Unwrap_crashKt.main(unwrap_crash.kt:2)
	at Unwrap_crashKt.main(unwrap_crash.kt)
```

```notes
2 = "`toInt` throws here, and the trace will point at this line."
4 = "`getOrThrow` throws the stored exception again."
```

# getOrElse, map, recover and fold

- `getOrElse` and `getOrDefault` give a value when the result failed.
- `map` changes a success and `recover` rescues a failure.
- `fold` turns either side into one answer.

## ideia.md

```md
# getOrElse, map, recover and fold
- `getOrDefault(x)` gives `x` on a failure. `getOrElse { ... }` runs a lambda on a failure, and it receives the exception.
- `map { ... }` changes the value of a success. A failure passes through untouched.
- `recover { ... }` is the opposite: it changes a failure into a success, and leaves a success alone.
- `fold(onSuccess, onFailure)` takes both sides and gives one answer, so every case is handled in one place.
- The lambda of `map` is not guarded. If it throws, the exception leaves the chain. Use `mapCatching` when that step may throw.
- A default is a decision. Make it where you know what a good default is, and log the failure that caused it.
- See the Kotlin docs, "Exceptions", and the API page of `kotlin.Result`.
```

```notes
2 = "`getOrElse` gets the exception, `getOrDefault` does not."
4 = "`recover` turns a failure into a value."
6 = "`map` is not guarded, but `mapCatching` is."
7 = "A default hides the failure, so log it."
```

```panel
kind = "table"
title = "What a Result gives back"
header = ["Call", "On a success", "On a failure"]
rows = [
  ["`getOrNull()`", "the value", "`null`"],
  ["`getOrDefault(x)`", "the value", "`x`"],
  ["`getOrElse { ... }`", "the value", "the lambda's answer"],
  ["`map { ... }`", "a new success", "the same failure"],
  ["`recover { ... }`", "the same success", "a new success"],
]
```

## ports.kt

```kotlin
fun parsePort(text: String): Result<Int> = runCatching { text.trim().toInt() }

fun main() {
    val ok = parsePort("8080")
    val bad = parsePort("eighty")
    println(ok.map { it + 1 })
    println(bad.map { it + 1 })
    println(bad.getOrDefault(80))
    println(bad.getOrElse { 8000 })
    println(bad.recover { 80 })
    println(ok.fold(onSuccess = { "port $it" }, onFailure = { "invalid" }))
    println(bad.fold(onSuccess = { "port $it" }, onFailure = { "invalid: ${it.message}" }))
}
```

```output
Success(8081)
Failure(java.lang.NumberFormatException: For input string: "eighty")
80
8000
Success(80)
port 8080
invalid: For input string: "eighty"
```

```notes
1 = "A function can hand the `Result` to its caller."
6 = "`map` changes the success."
7 = "A failure goes through `map` untouched."
8 = "`getOrDefault` gives a plain value."
10 = "`recover` gives a `Success` again."
12 = "`fold` handles both sides and gives one text."
```

## chain.kt

```kotlin
fun main() {
    val port = runCatching { "8080".toInt() }
    val shifted = port.mapCatching { 100 / (it - 8080) }
    println(shifted)
    try {
        port.map { 100 / (it - 8080) }
    } catch (e: ArithmeticException) {
        println("map did not catch: ${e.message}")
    }
    println(shifted.recover { -1 })
}
```

```output
Failure(java.lang.ArithmeticException: / by zero)
map did not catch: / by zero
Success(-1)
```

```notes
3 = "`mapCatching` stores the division error."
6 = "`map` lets the same error leave the chain."
10 = "`recover` rescues the stored failure."
```

## incident-default.log

{{quiz:c2-incident-1}}

# What runCatching also catches

- `runCatching` catches every `Throwable`, not only `Exception`.
- That includes `CancellationException` and an `Error`.
- To keep cancellation working, throw it again after the catch.

## ideia.md

```md
# What runCatching also catches
- `runCatching` catches every `Throwable`: an `Exception`, but also an `Error` such as `AssertionError` or `StackOverflowError`.
- `CancellationException` is a `Throwable` too. In coroutine code it is how a cancelled job learns it must stop.
- A `runCatching` around a call that can be cancelled turns the cancellation into a `Failure`. If nobody throws it again, the work goes on when it should have stopped.
- After the catch, look for it and throw it again: `onFailure { if (it is CancellationException) throw it }`.
- This is why `runCatching` fits at the edge of a program, where a failure becomes a decision, and not around every call.
- The class lives in `kotlin.coroutines.cancellation`, so a plain example can throw it by hand, with no timing involved.
- See the Kotlin docs, "Exceptions", and "Cancellation and timeouts".
```

```notes
2 = "An `Error` is caught too."
4 = "A swallowed cancellation lets work run on."
5 = "Look for it, and throw it again."
```

## everything.kt

```kotlin
import kotlin.coroutines.cancellation.CancellationException

fun stopped(): Int = throw CancellationException("job stopped")
fun broken(): Int = throw AssertionError("bad invariant")

fun main() {
    val first = runCatching { stopped() }
    val second = runCatching { broken() }
    println(first.exceptionOrNull() is CancellationException)
    println(second.exceptionOrNull() is Error)
    println(second.exceptionOrNull()?.message)
    println(first.isFailure && second.isFailure)
}
```

```output
true
true
bad invariant
true
```

```notes
7 = "A cancellation is caught like any other throw."
8 = "An `Error` is caught as well."
9 = "The cancellation is now a plain value."
```

## rethrow.kt

```kotlin
import kotlin.coroutines.cancellation.CancellationException

fun <T> catching(block: () -> T): Result<T> =
    runCatching(block).onFailure { if (it is CancellationException) throw it }

fun main() {
    println(catching { "7".toInt() })
    println(catching { "x".toInt() }.isFailure)
    try {
        catching<Int> { throw CancellationException("job stopped") }
    } catch (e: CancellationException) {
        println("cancellation went through: ${e.message}")
    }
}
```

```output
Success(7)
true
cancellation went through: job stopped
```

```notes
4 = "After the catch, a cancellation is thrown again."
8 = "Other failures stay as a `Result`."
10 = "A cancellation leaves `catching`."
```

## incident-stop.log

{{quiz:c3-incident-1}}

## trap-suspend.kt

{{quiz:c3-trap-1}}

# Nullable returns, the lighter choice

- `toIntOrNull` and `getOrNull` give `null` instead of an exception.
- When there is one way to miss, `null` is enough.
- When the reason matters, return a `Result`.

## ideia.md

```md
# Nullable returns, the lighter choice
- `toIntOrNull()` gives the number, or `null` when the text is not a number. There is no exception, no `try` and no `Result`.
- The standard library has many such calls: `toDoubleOrNull`, `getOrNull`, `firstOrNull` and `singleOrNull`.
- `?:` turns the `null` into a default, and `mapNotNull` drops the misses from a list.
- A nullable return is the lighter choice when there is a single way to miss, and the caller does not care why.
- When two causes are possible, `null` cannot tell them apart. A `Result` keeps the exception, and with it the message.
- Inside your own code, an expected miss, like user input, is a good fit for `null`. A broken state is a bug, and it deserves an exception.
- See the Kotlin docs, "Null safety", and the API page of `kotlin.Result`.
```

```notes
6 = "`null` cannot tell two causes apart."
7 = "A broken state is a bug, so throw."
```

## lighter.kt

```kotlin
fun main() {
    println("42".toIntOrNull())
    println("4x".toIntOrNull())
    println("2.5".toDoubleOrNull())
    val ids = listOf("7", "x", "9")
    println(ids.mapNotNull { it.toIntOrNull() })
    val port = "abc".toIntOrNull() ?: 8080
    println(port)
    println(ids.getOrNull(5))
    println(emptyList<Int>().firstOrNull())
}
```

```output
42
null
2.5
[7, 9]
8080
null
null
```

```notes
3 = "A text that is not a number gives `null`, not a throw."
6 = "`mapNotNull` drops the misses."
7 = "`?:` gives a default."
9 = "An index out of range gives `null` with `getOrNull`."
```

## reason.kt

```kotlin
fun ageOrNull(text: String): Int? = text.toIntOrNull()?.takeIf { it in 0..130 }

fun ageResult(text: String): Result<Int> = runCatching {
    val age = text.toInt()
    require(age in 0..130) { "age out of range: $age" }
    age
}

fun main() {
    println(ageOrNull("200"))
    println(ageOrNull("abc"))
    println(ageResult("200").exceptionOrNull()?.message)
    println(ageResult("abc").exceptionOrNull()?.message)
}
```

```output
null
null
age out of range: 200
For input string: "abc"
```

```notes
1 = "Both misses give the same `null`."
5 = "`require` throws, and `runCatching` stores it."
11 = "Two causes, one `null`."
13 = "The `Result` keeps the cause of each miss."
```

## incident-seats.log

{{quiz:c4-incident-1}}

# Extra: why Result is not an error type for public APIs

- A `Result` has one error side, and it is always a `Throwable`.
- The caller cannot see from the type which failures can happen.
- A sealed type lists the cases, and `when` checks them all.

## ideia.md

```md
# Extra: why Result is not an error type for public APIs
- The error side of a `Result` is always a `Throwable`. Its type does not say whether the failure is a bad amount or a missing balance.
- To tell causes apart, the caller tests classes with `is`, and `when` needs an `else`. The compiler cannot say that a case is missing.
- `runCatching` also catches bugs and cancellation, so a `Failure` can be an expected miss or a mistake, and the type does not tell.
- A sealed type lists every expected failure. A `when` over it needs no `else`, and a new case breaks the callers that forgot it.
- Keep `Result` for the inside of a function or for an edge, like a `runCatching` in a handler. Give a public API a type that names its failures.
- The next master builds such types.
- See the Kotlin docs, "Sealed classes and interfaces".
```

```notes
3 = "With `Result`, `when` needs an `else`."
5 = "A sealed type needs no `else`, and a new case is caught by the compiler."
```

## weak.kt

```kotlin
sealed interface Debit {
    data class Done(val left: Int) : Debit
    data object NoFunds : Debit
    data object BadAmount : Debit
}

fun debit(balance: Int, amount: Int): Debit = when {
    amount <= 0 -> Debit.BadAmount
    amount > balance -> Debit.NoFunds
    else -> Debit.Done(balance - amount)
}

fun debitResult(balance: Int, amount: Int): Result<Int> = runCatching {
    require(amount > 0) { "amount must be positive" }
    check(amount <= balance) { "not enough money" }
    balance - amount
}

fun main() {
    val text = when (val d = debit(50, 80)) {
        is Debit.Done -> "left ${d.left}"
        Debit.NoFunds -> "no funds"
        Debit.BadAmount -> "bad amount"
    }
    println(text)
    val err = debitResult(50, 80).exceptionOrNull()
    println(err)
    val label = when (err) {
        is IllegalArgumentException -> "bad amount"
        is IllegalStateException -> "no funds"
        else -> "unknown"
    }
    println(label)
}
```

```output
no funds
java.lang.IllegalStateException: not enough money
no funds
```

```notes
1 = "A sealed type names each way to fail."
13 = "The `Result` version stores any `Throwable`."
20 = "No `else`: the compiler checks every case."
31 = "The `Result` version needs an `else`."
```
