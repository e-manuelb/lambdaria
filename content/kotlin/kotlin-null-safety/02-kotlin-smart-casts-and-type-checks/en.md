+++
title = "Smart casts and type checks"
npc = "Master Cassio Verifica"
hello = [
  "Welcome. A value of a general type is a closed box, and the compiler wants proof before you open it.",
  "Let's see how a check becomes that proof, when the compiler refuses it, and what a cast costs when you guess wrong.",
]
after = "Good. Check first, cast softly, and let the impossible branch end the function."

[techniques.smart-cast-needs-a-stable-value]
name = "A smart cast needs a stable value"
desc = "The compiler trusts an `is` check only where nothing can change the value in between. Copy a `var` property or a property with a getter into a local `val`, then check and use the copy."

[techniques.safe-cast-instead-of-failing-cast]
name = "`as?` instead of a failing cast"
desc = "A value you did not build, such as a parsed payload, may hold any type. Use `as?` and handle the missing case, because `as` throws a `ClassCastException` on the first surprise."

[techniques.nothing-ends-the-branch]
name = "`Nothing` ends the branch"
desc = "End the bad branch with `?: return`, `?: throw` or `error(...)`. The compiler knows nothing runs past a `Nothing`, so the good branch keeps a clean type."
+++

# Is and smart casts

- `is` asks if a value has a type, and `!is` asks the opposite.
- Inside the check, the compiler treats the value as that type: a smart cast.
- It works in `if`, in `when` and on the right of `&&`.

## ideia.md

```md
# Is and smart casts
- A parameter of type `Any` can hold any value. To use it as a `String`, check first: `signal is String`.
- Inside `if (signal is String)`, `signal.length` compiles. The compiler remembers the check: that is a smart cast.
- It also works on the right of `&&`: `signal is String && signal.isNotEmpty()`.
- `when (signal)` takes `is Int` and `is Boolean` as branches, and each branch sees the narrower type.
- `!is` is the opposite. After `if (item !is String) return`, the rest of the function sees a `String`.
- The check changes what the compiler believes. It converts nothing, and the value is the same object.
- See the Kotlin docs, "Type checks and casts".
```

```notes
3 = "The check proves the type, so `signal.length` needs no cast."
5 = "Each branch sees the narrower type."
6 = "An early exit makes the rest of the function a `String`."
```

```panel
kind = "table"
title = "Type checks"
header = ["Written as", "Meaning"]
rows = [
  ["`x is T`", "true when `x` has type `T`"],
  ["`x !is T`", "true when it does not"],
  ["`when (x) { is T -> ... }`", "a branch for each type"],
]
```

## signals.kt

```kotlin
fun describe(signal: Any): String {
    if (signal is String && signal.isNotEmpty()) {
        return "text of ${signal.length} chars"
    }
    return when (signal) {
        is Int -> "number ${signal + 1}"
        is Boolean -> if (signal) "on" else "off"
        else -> "something else"
    }
}

fun shout(item: Any): String {
    if (item !is String) return "?"
    return item.uppercase()
}

fun main() {
    println(describe("torch"))
    println(describe(41))
    println(describe(true))
    println(describe(2.5))
    println(shout("hey"))
    println(shout(3))
}
```

```output
text of 5 chars
number 42
on
something else
HEY
?
```

```notes
2 = "On the right of `&&`, `signal` is already a `String`."
6 = "`signal` is an `Int` in this branch, so `+ 1` works."
13 = "After this early return, `item` is a `String`."
```

# When the compiler refuses

- A smart cast needs a value that cannot change between the check and the use.
- A `var` property and a property with a custom getter can change, so the compiler refuses.
- Copy the value into a local `val` and check the copy.

## ideia.md

```md
# When the compiler refuses
- A smart cast is safe only if nothing can change the value after the check.
- A local `val` is stable. A `val` property of the same module with no custom getter is stable too.
- A `var` property is not: another piece of code may assign it between the check and the use.
- A property with a custom getter is not: the getter may give a different value on each read.
- A `val` property from another module is not either, because that module may change it later without your code being rebuilt.
- The error reads "smart cast to 'String' is impossible". The fix is a local copy: `val label = door.label`, then check `label`.
- See the Kotlin docs, "Type checks and casts".
```

```notes
4 = "A `var` can be assigned again after the check."
5 = "A getter may run different code on each read."
7 = "The local copy cannot change, so the check holds."
```

## refused.kt

```kotlin
class Door(var label: Any) {
    val kind: Any
        get() = label
}

fun main() {
    val door = Door("north")
    if (door.label is String) {
        println(door.label.length)
    }
    if (door.kind is String) {
        println(door.kind.length)
    }
}
```

```output
refused.kt:9:17: error: smart cast to 'String' is impossible, because 'label' is a mutable property that could be mutated concurrently.
        println(door.label.length)
                ^^^^^^^^^^
refused.kt:12:17: error: smart cast to 'String' is impossible, because 'kind' is a property that has an open or custom getter.
        println(door.kind.length)
                ^^^^^^^^^
```

```notes
1 = "`label` is a `var` property: it can change at any time."
3 = "`kind` has a custom getter, so each read may differ."
9 = "Refused: the check cannot be trusted on a `var` property."
12 = "Refused again: a getter is not stable."
```

## local_copy.kt

```kotlin
class Door(var label: Any)

fun main() {
    val door = Door("north")
    val label = door.label
    if (label is String) {
        println(label.length)
    }
}
```

```output
5
```

```notes
5 = "A local `val` is read once and never changes."
6 = "The check on the copy is trusted."
```

# As, as? and ClassCastException

- `as` casts or throws a `ClassCastException`.
- `as?` gives `null` when the type is wrong, and never throws.
- Use `as?` for a value you did not build.

## ideia.md

```md
# As, as? and ClassCastException
- `value as Int` is a cast that trusts you. If the value is not an `Int`, it throws a `ClassCastException`.
- The message names both classes: "class java.lang.String cannot be cast to class java.lang.Integer".
- `value as? Int` is the safe cast. It gives the `Int`, or `null` when the type is wrong.
- A value that came from outside, such as a parsed payload, can hold any type. Prefer `as?` and handle `null`.
- A smart cast after `is` is checked by the compiler. An `as` is checked only when it runs.
- A thrown `ClassCastException` often shows far from the data that was wrong, so read the stack trace for the line of the cast.
- See the Kotlin docs, "Type checks and casts".
```

```notes
2 = "The compiler cannot prove it, so a wrong guess fails at run time."
4 = "`null` is the answer for a value that does not fit."
6 = "An `as` is checked only when it runs."
```

## casts.kt

```kotlin
fun levelOf(raw: Any): Int? = raw as? Int

fun main() {
    val inputs: List<Any> = listOf(7, "7", 7.0)
    for (raw in inputs) {
        println("$raw -> ${levelOf(raw)}")
    }
    val hard = inputs[1]
    try {
        val level = hard as Int
        println(level)
    } catch (e: ClassCastException) {
        println("caught: ${e.message}")
    }
}
```

```output
7 -> 7
7 -> null
7.0 -> null
caught: class java.lang.String cannot be cast to class java.lang.Integer (java.lang.String and java.lang.Integer are in module java.base of loader 'bootstrap')
```

```notes
1 = "The safe cast turns a wrong type into `null`."
10 = "The same value cast with `as` throws."
13 = "The message names the class it found and the class you asked for."
```

## cast_crash.kt

```kotlin
fun levelOf(raw: Any): Int = raw as Int

fun main() {
    println(levelOf(7))
    println(levelOf("7"))
}
```

```output
7
Exception in thread "main" java.lang.ClassCastException: class java.lang.String cannot be cast to class java.lang.Integer (java.lang.String and java.lang.Integer are in module java.base of loader 'bootstrap')
	at Cast_crashKt.levelOf(cast_crash.kt:1)
	at Cast_crashKt.main(cast_crash.kt:5)
	at Cast_crashKt.main(cast_crash.kt)
```

```notes
1 = "The failing cast: the trace points here."
5 = "The caller that passed the wrong type."
```

## incident-cast.log

{{quiz:c3-incident-1}}

## trap-payload.kt

{{quiz:c3-trap-1}}

# Any, Unit and Nothing

- `Any` is the type every other type belongs to.
- `Unit` is the result of a function with nothing to give.
- `Nothing` is the type of an expression that never finishes, so it ends a branch.

## ideia.md

```md
# Any, Unit and Nothing
- `Any` is the root of every type. It has only what every value has: `toString()`, `equals` and `hashCode`.
- A function with no result returns `Unit`, a real value with one instance.
- `Nothing` has no value. A function that always throws can say `: Nothing`.
- `throw` itself has type `Nothing`, and so do `return`, `TODO()` and `error(...)`.
- `raw as? Int ?: return 0` leaves the function when the cast fails. After that line the value is a plain `Int`.
- `?: throw IllegalArgumentException(...)` and `?: error("...")` work the same way. `error` throws an `IllegalStateException`.
- The compiler knows nothing runs after a `Nothing`, so the good branch keeps its type with no `null` left.
- See the Kotlin docs, "Exceptions".
```

```notes
6 = "An early exit when the cast fails. The rest sees an `Int`."
7 = "`throw` and `error` give the same clean type."
8 = "No branch continues past a `Nothing`."
```

```panel
kind = "table"
title = "Three special types"
header = ["Type", "Role"]
rows = [
  ["`Any`", "the top: every value is one"],
  ["`Unit`", "the result of a function with nothing to return"],
  ["`Nothing`", "never gives a value: it throws or leaves"],
]
```

## never.kt

```kotlin
fun fail(why: String): Nothing {
    throw IllegalStateException(why)
}

fun levelOf(raw: Any): Int {
    val level = raw as? Int ?: fail("not a level: $raw")
    return level * 10
}

fun label(raw: Any): String {
    val text = raw as? String ?: return "none"
    return text.uppercase()
}

fun count(raw: Any): Int =
    raw as? Int ?: throw IllegalArgumentException("no count in $raw")

fun main() {
    println(levelOf(4))
    println(label("gate"))
    println(label(5))
    println(count(8))
    try {
        levelOf("four")
    } catch (e: IllegalStateException) {
        println("caught: ${e.message}")
    }
    try {
        count("many")
    } catch (e: IllegalArgumentException) {
        println("caught: ${e.message}")
    }
}
```

```output
40
GATE
none
8
caught: not a level: four
caught: no count in many
```

```notes
1 = "`Nothing` says the function never returns normally."
6 = "`fail` is a `Nothing`, so `level` is an `Int`."
11 = "`return` ends the function when the cast fails."
16 = "`throw` also has type `Nothing`."
```

## incident-refusal.log

{{quiz:c4-incident-1}}

# Extra: TODO and Nothing in inference

- `TODO()` marks code to write later, and it throws when it runs.
- Its type is `Nothing`, so it fits where any type is wanted.
- In an `if`, a `Nothing` branch lets the other branch decide the type.

## ideia.md

```md
# TODO and Nothing in inference
- `TODO("text")` throws a `NotImplementedError` with the message "An operation is not implemented: text".
- Its type is `Nothing`, so `return TODO()` compiles in a function that must give an `Int`.
- A `Nothing` fits every type. It is a subtype of all of them.
- In `if (ready) 5 else error("...")`, the compiler joins `Int` and `Nothing` and gets `Int`.
- `NotImplementedError` is an `Error`, not an `Exception`: a plain `catch (e: Exception)` does not catch it.
- A `TODO()` left in a branch that runs in production fails at that moment, so search for it before a release.
- See the Kotlin docs, "Exceptions".
```

```notes
5 = "The `Nothing` branch does not widen the type."
6 = "`catch (e: Exception)` would let this one through."
```

## pending.kt

```kotlin
fun bonus(level: Int): Int {
    if (level < 10) return 0
    return TODO("bonus for veterans")
}

fun main() {
    println(bonus(3))
    val ready = true
    val power = if (ready) 5 else error("not ready")
    println(power + 1)
    try {
        bonus(12)
    } catch (e: NotImplementedError) {
        println("caught: ${e.message}")
    }
}
```

```output
0
6
caught: An operation is not implemented: bonus for veterans
```

```notes
3 = "`TODO` has type `Nothing`, so it fits where an `Int` is wanted."
9 = "`power` is an `Int`: the `error` branch adds no type."
13 = "A `NotImplementedError` needs its own `catch`."
```

## incident-pending.log

{{quiz:c5-incident-1}}
