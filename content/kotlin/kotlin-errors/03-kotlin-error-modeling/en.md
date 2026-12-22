+++
title = "Modeling errors"
npc = "Master Odile Fenn"
hello = [
  "Welcome to the complaints desk. Not every complaint is the same, and a good desk knows which ones to answer and which ones to escalate.",
  "Let's learn to give each failure its own shape, to tell a bug from an expected refusal, and to carry the reason all the way to the log.",
]
after = "Good. Expected failures are values, bugs are throws, and the cause travels with the error."

[techniques.sealed-type-for-expected-failures]
name = "A sealed type for expected failures"
desc = "When a failure is part of the normal story, such as sold out or not found, return a sealed type whose cases say what happened. The caller has to handle every case, and the compiler checks it."

[techniques.keep-the-cause-when-you-wrap]
name = "Keep the cause when you wrap"
desc = "When you turn one exception into another, pass the original as the `cause`. The log then shows the whole chain. At the boundary, send the caller a safe message and keep the details for the log."

[techniques.bugs-throw-failures-return]
name = "Bugs throw, expected failures return"
desc = "A mistake in the caller, such as a negative amount, is a bug: `require` throws and nobody tries to recover. A refusal the user can cause, such as no balance, comes back as a value."
+++

# A sealed result type

- An operation that can fail in known ways can return a sealed type.
- Each case says what happened and carries its own data.
- The `when` over the result must cover every case.

## ideia.md

```md
# A sealed result type
- A booking can end in three ways: tickets, sold out, or an unknown show. The function's type should say so.
- `sealed interface Booking` lists the cases. `Booked` carries a code, `SoldOut` says how many seats are left, and `UnknownShow` needs no data.
- The function returns a `Booking`. It does not throw for something that happens every day.
- A caller that reads the result with `when` must cover every case, or the code does not compile.
- A new case, say `Closed`, breaks every `when` that ignores it. The compiler lists the places to update.
- A bare `null` cannot say why it failed. A case can.
- See the Kotlin docs, "Sealed classes and interfaces".
```

```notes
3 = "`SoldOut` carries what the caller needs to explain the refusal."
4 = "The return type lists every way the call can end."
6 = "Without `else`, a new case is a compile error here."
```

## booking.kt

```kotlin
sealed interface Booking
data class Booked(val code: String, val seats: Int) : Booking
data class SoldOut(val left: Int) : Booking
data object UnknownShow : Booking

class Box(private val free: MutableMap<String, Int>) {
    fun book(show: String, seats: Int): Booking {
        val left = free[show] ?: return UnknownShow
        if (seats > left) return SoldOut(left)
        free[show] = left - seats
        return Booked("$show-$seats", seats)
    }
}

fun describe(result: Booking): String = when (result) {
    is Booked -> "ticket ${result.code} for ${result.seats}"
    is SoldOut -> "only ${result.left} left"
    UnknownShow -> "no such show"
}

fun main() {
    val box = Box(mutableMapOf("lanterns" to 4))
    println(describe(box.book("lanterns", 3)))
    println(describe(box.book("lanterns", 3)))
    println(describe(box.book("puppets", 1)))
}
```

```output
ticket lanterns-3 for 3
only 1 left
no such show
```

```notes
1 = "The three ways a booking can end."
7 = "The return type promises a `Booking`, never an exception."
8 = "Early return: an unknown show is a case, not a crash."
15 = "No `else`: all three cases are listed."
```

## incident-orders.log

{{quiz:c1-incident-1}}

# Domain errors vs bugs

- A domain error is something the user can cause: no seats, no balance.
- A bug is something the caller got wrong: a negative amount.
- A domain error returns. A bug throws.

## ideia.md

```md
# Domain errors vs bugs
- Ask who can fix it. If the user can cause it by playing normally, it is a domain error. Return it as a case.
- If only a programmer's mistake can cause it, it is a bug. Throw, and let it surface.
- `require(amount > 0) { "..." }` checks an argument and throws `IllegalArgumentException` with that message. Its twin `check` is for the object's state and throws `IllegalStateException`.
- Returning a case for a bug hides it: the program goes on with a wrong value, and nobody sees the mistake.
- Throwing for a domain error forces every caller to know about a `catch` that the type does not show.
- A good function has both: `require` at the top for bugs, and a sealed result for what can really happen.
- See the Kotlin docs, "Exceptions".
```

```notes
2 = "The test is who can cause it, not how bad it feels."
3 = "A bug thrown is a bug seen."
4 = "`require` is for arguments, and it throws on a bad one."
```

```panel
kind = "table"
title = "Return or throw"
header = ["Situation", "How it ends"]
rows = [
  ["The user asks for more than allowed", "returns a case"],
  ["The caller passes an impossible argument", "`require` throws"],
  ["A thing already done", "returns a case"],
]
```

## bugs.kt

```kotlin
sealed interface Refund
data class Refunded(val amount: Int) : Refund
data object AlreadyRefunded : Refund
data class OverLimit(val limit: Int) : Refund

class Ledger(private val paid: Int) {
    private var refunded = false

    fun refund(amount: Int): Refund {
        require(amount > 0) { "amount must be positive, got $amount" }
        if (refunded) return AlreadyRefunded
        if (amount > paid) return OverLimit(paid)
        refunded = true
        return Refunded(amount)
    }
}

fun main() {
    val ledger = Ledger(50)
    println(ledger.refund(20))
    println(ledger.refund(20))
    val other = Ledger(50)
    println(other.refund(80))
    try {
        other.refund(-5)
    } catch (e: IllegalArgumentException) {
        println("bug: ${e.message}")
    }
}
```

```output
Refunded(amount=20)
AlreadyRefunded
OverLimit(limit=50)
bug: amount must be positive, got -5
```

```notes
10 = "A negative amount is the caller's mistake: it throws."
11 = "A second refund can happen in real use: it returns."
12 = "Asking for too much is also a normal case."
26 = "The catch here only shows the message. A real program would let it surface."
```

## incident-sold-out.log

{{quiz:c2-incident-1}}

# Mapping errors at a boundary

- At the edge of the program, an error becomes a status and a message.
- The message is for the caller and must be safe.
- The cause stays in the exception, for the log.

## ideia.md

```md
# Mapping errors at a boundary
- At the boundary, such as an HTTP handler, each sealed case becomes a status and a message.
- `toReply` turns `BadInput` into 400 and `Missing` into 404 with a `when` that has no `else`.
- When you wrap an exception, pass the original: `StoreException(message, e)`. That is the `cause`.
- Without the cause, the log shows only the new message.
- Walk the chain with `generateSequence(e) { it.cause }`, or read `e.cause` directly.
- The client reply says little. The log keeps everything.
- A message with a password, a token or a path leaks it to whoever reads the reply.
- See the Kotlin docs, "Exceptions".
```

```notes
3 = "A status and a safe message for each case."
4 = "`e` goes in as the cause."
7 = "The client reads a short message, the log reads the chain."
8 = "A secret in a message goes to every reader."
```

## boundary.kt

```kotlin
sealed interface Failure
data class BadInput(val field: String) : Failure
data class Missing(val id: Int) : Failure

class StoreException(message: String, cause: Throwable) : Exception(message, cause)

data class Reply(val status: Int, val message: String)

fun toReply(failure: Failure): Reply = when (failure) {
    is BadInput -> Reply(400, "invalid ${failure.field}")
    is Missing -> Reply(404, "item ${failure.id} not found")
}

fun loadQty(raw: String): Int =
    try {
        raw.trim().toInt()
    } catch (e: NumberFormatException) {
        throw StoreException("cannot read quantity", e)
    }

fun chain(e: Throwable): String =
    generateSequence(e) { it.cause }.joinToString(" <- ") { it.javaClass.simpleName }

fun handle(raw: String): Reply =
    try {
        Reply(200, "qty ${loadQty(raw)}")
    } catch (e: StoreException) {
        println("log: ${e.message}, ${chain(e)}")
        Reply(500, "could not read the request")
    }

fun main() {
    println(toReply(BadInput("quantity")))
    println(toReply(Missing(7)))
    println(handle("12"))
    println(handle("12x"))
}
```

```output
Reply(status=400, message=invalid quantity)
Reply(status=404, message=item 7 not found)
Reply(status=200, message=qty 12)
log: cannot read quantity, StoreException <- NumberFormatException
Reply(status=500, message=could not read the request)
```

```notes
9 = "Each sealed case becomes a status."
18 = "The `NumberFormatException` is the `cause` of the new one."
22 = "The chain goes from the newest exception to the oldest."
28 = "The log gets the chain."
29 = "The client gets a message with no detail."
```

## incident-cause.log

{{quiz:c3-incident-1}}

## trap-leak.kt

{{quiz:c3-trap-1}}

# Throws for Java and documenting failures

- Kotlin has no checked exceptions, but Java callers do.
- `@Throws` puts the exception in the method's signature.
- A doc comment tells everyone else what can fail.

## ideia.md

```md
# @Throws and documenting failures
- A Kotlin function that throws `IOException` does not say so in the bytecode. A Java `catch (IOException e)` around it is refused, because the compiler sees nothing to catch.
- `@Throws(IOException::class)` adds the `throws` clause to the compiled method. Kotlin callers are not forced to catch it.
- Java reads it by reflection too: `exceptionTypes` lists the declared exceptions, and is empty without the annotation.
- Use it on functions that Java code will call and that can throw a checked exception.
- The signature cannot show every failure, so write them down. In KDoc, `@throws IOException when ...`, and in the text, which cases a sealed result can return.
- A reader should find the failures in the doc, without reading the body.
- See the Kotlin docs, "Calling Kotlin from Java".
```

```notes
3 = "The annotation changes the compiled method, not Kotlin callers."
4 = "The reflection call shows what a Java caller sees."
```

## throws.kt

```kotlin
import java.io.IOException

class Gate {
    /**
     * Opens the gate.
     * @throws IOException when the lock does not answer.
     */
    @Throws(IOException::class)
    fun open(code: String): String {
        if (code != "owl") throw IOException("lock did not answer")
        return "open"
    }

    fun close(): String = "closed"
}

fun main() {
    val gate = Gate::class.java
    println(gate.getMethod("open", String::class.java).exceptionTypes.map { it.simpleName })
    println(gate.getMethod("close").exceptionTypes.size)
    println(Gate().open("owl"))
}
```

```output
[IOException]
0
open
```

```notes
6 = "The doc says when it fails, in words."
8 = "`@Throws` goes just before the function."
19 = "A Java caller sees the `IOException` here."
20 = "No annotation, no declared exception."
```

# Extra: collecting validation errors

- Stopping at the first error makes the user fix one thing per try.
- A validation can gather every problem and return them together.
- The result is `Valid` with the value or `Invalid` with the list.

## ideia.md

```md
# Extra: collecting validation errors
- A form with three bad fields should answer with three problems, not one.
- A sealed `Check<T>` has `Valid(value)` and `Invalid(problems)`. The list can hold many entries.
- The function keeps a `mutableListOf<String>()`, adds a problem for each failed rule, and decides at the end.
- Do not `return` at the first problem, and do not throw: the user caused it, and wants the full list.
- After the list is empty and the value was parsed, build the object. Parsing with `toIntOrNull` gives `null` instead of an exception.
- Compare `load_tree`, which collects a `Vec<ContentError>` instead of stopping at the first one, in `crates/content/src/lesson.rs` and `crates/content/src/error.rs`.
- See the Kotlin docs, "Sealed classes and interfaces".
```

```notes
4 = "Every failed rule adds to the list, and none stops the function."
5 = "An early return or a throw would hide the other problems."
```

## validation.kt

```kotlin
sealed interface Check<out T>
data class Valid<T>(val value: T) : Check<T>
data class Invalid(val problems: List<String>) : Check<Nothing>

data class Signup(val name: String, val age: Int)

fun validate(name: String, ageText: String): Check<Signup> {
    val problems = mutableListOf<String>()
    if (name.isBlank()) problems += "name is empty"
    val age = ageText.toIntOrNull()
    if (age == null) problems += "age is not a number"
    else if (age < 13) problems += "age must be 13 or more"
    if (problems.isNotEmpty() || age == null) return Invalid(problems)
    return Valid(Signup(name, age))
}

fun main() {
    println(validate("Ana", "20"))
    println(validate("", "x"))
    println(validate("Bo", "9"))
}
```

```output
Valid(value=Signup(name=Ana, age=20))
Invalid(problems=[name is empty, age is not a number])
Invalid(problems=[age must be 13 or more])
```

```notes
1 = "`out T` lets `Invalid` fit any `Check<T>`."
8 = "One list for all the problems."
13 = "Only now it returns, with everything found."
14 = "`age` is an `Int` here, because the `null` case already returned."
```
