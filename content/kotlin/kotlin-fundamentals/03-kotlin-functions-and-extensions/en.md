+++
title = "Functions and extensions"
npc = "Master Ambrósio Gancho"
hello = [
  "Come in. A good function is small, has a clear name and says what it needs.",
  "Today we write functions, and then we hang new ones on types that are not ours.",
]
after = "Well done. Name the arguments that look alike, and remember who decides which extension runs."

[techniques.named-arguments-for-clarity]
name = "Named arguments for clarity"
desc = "When two parameters share a type, name them at the call: `move(from = 3, to = 8)`. A swapped pair of positional values compiles and does the wrong thing."

[techniques.default-arguments-over-overloads]
name = "Default arguments instead of overloads"
desc = "Give an optional parameter a default value in one function, instead of writing a copy of the function for each count of arguments."

[techniques.extensions-resolved-statically]
name = "Extensions are resolved statically"
desc = "An extension is picked by the declared type of the receiver, and a member of the same signature always wins. Do not expect an extension to override anything."
+++

# Functions

- `fun` declares a function: a name, typed parameters and a return type.
- A block body needs `return`. A single-expression body is written with `=`.
- A function that returns nothing useful returns `Unit`.

## ideia.md

```md
# Functions
- `fun name(param: Type): Result { ... }` declares a function. Every parameter has a type.
- A block body returns with `return`. Its return type is required, unless it is `Unit`.
- A single-expression body is `= expression`. The compiler infers the return type from it.
- A function with no return type returns `Unit`, a value that means "nothing useful".
- A parameter is read-only inside the function: you cannot assign to it.
- A program starts at `fun main`, and a call is `name(arguments)`.
- See the Kotlin docs, "Functions".
```

```notes
3 = "Without a written type, a block body is taken to return `Unit`, and `return` with a value then fails to compile."
5 = "`Unit` is a real value: you can store it, pass it and print it."
```

```panel
kind = "table"
title = "Two bodies, one function"
header = ["Body", "Written as", "Return type"]
rows = [
  ["block", "`{ return a + b }`", "written after the parameters"],
  ["expression", "`= a + b`", "inferred"],
]
```

## functions.kt

```kotlin
fun damage(base: Int, bonus: Int): Int {
    return base + bonus
}

fun doubled(n: Int) = n * 2

fun announce(who: String) {
    println("$who enters the arena")
}

fun main() {
    announce("Ada")
    println(damage(7, 3))
    println(doubled(21))
    val result = announce("Bo")
    println(result)
}
```

```output
Ada enters the arena
10
42
Bo enters the arena
kotlin.Unit
```

```notes
1 = "Block body: the return type `Int` is written after the parameters."
5 = "Single expression: the type `Int` is inferred, so it is not written."
7 = "No return type, so this function returns `Unit`."
15 = "A call to a `Unit` function still gives a value."
16 = "That value prints as `kotlin.Unit`."
```

## unit_mistake.kt

```kotlin
fun add(a: Int, b: Int) {
    return a + b
}

fun main() {
    println(add(2, 3))
}
```

```output
unit_mistake.kt:2:12: error: return type mismatch: expected 'Unit', actual 'Int'.
    return a + b
           ^^^^^
```

```notes
1 = "No `: Int` here, so the function returns `Unit`."
2 = "The compiler points at the value being returned, and it names both types."
```

# Default and named arguments

- A parameter with `= value` is optional: the call may leave it out.
- A call may name its arguments, in any order.
- `vararg` takes any number of values, and `*` spreads an array into it.

## ideia.md

```md
# Default and named arguments
- A parameter with `= value` is optional: the call may leave it out.
- Arguments go by position, or by name: `name = value`. Named ones may come in any order.
- Name the arguments when several parameters share a type: two `Int` can be swapped without any error.
- One default value replaces a pile of overloads: write one function, not three.
- `vararg` lets one parameter take any number of values. Inside the function it is an array.
- The spread operator `*` passes an existing array as the varargs.
- See the Kotlin docs, "Functions".
```

```notes
3 = "Positional arguments first, named ones after: the safe habit."
7 = "The values `10, 20` and then `30` become one list of varargs."
```

## arguments.kt

```kotlin
fun describe(name: String, level: Int = 1, title: String = "novice"): String =
    "$name, level $level, $title"

fun main() {
    println(describe("Ada"))
    println(describe("Bo", 5))
    println(describe("Cy", title = "veteran"))
    println(describe(title = "guide", name = "Di", level = 9))
}
```

```output
Ada, level 1, novice
Bo, level 5, novice
Cy, level 1, veteran
Di, level 9, guide
```

```notes
1 = "`level` and `title` have defaults, so a call may skip them."
7 = "Named arguments skip the middle default without counting positions."
```

## swap.kt

```kotlin
fun move(from: Int, to: Int, amount: Int) = "moved $amount from $from to $to"

fun main() {
    println(move(3, 8, 5))
    println(move(8, 3, 5))
    println(move(from = 3, to = 8, amount = 5))
}
```

```output
moved 5 from 3 to 8
moved 5 from 8 to 3
moved 5 from 3 to 8
```

```notes
5 = "Swapped by mistake: the same three `Int`, no error, another meaning."
6 = "With names, the call reads like a sentence, and a swap is visible."
```

## varargs_list.kt

```kotlin
fun total(label: String, vararg scores: Int): String {
    var sum = 0
    for (s in scores) sum += s
    return "$label: ${scores.size} scores, sum $sum"
}

fun main() {
    println(total("empty"))
    println(total("run", 3, 4, 5))
    val saved = intArrayOf(10, 20)
    println(total("saved", *saved, 30))
}
```

```output
empty: 0 scores, sum 0
run: 3 scores, sum 12
saved: 3 scores, sum 60
```

```notes
1 = "`scores` is an `IntArray` inside the function."
8 = "Zero values are fine: the array is empty."
11 = "`*saved` spreads the array, and `30` comes after it."
```

## incidente-troca.log

{{quiz:c2-incident-1}}

# Top-level and local functions

- A function may sit in a file, outside any class.
- A function may live inside another one, and it sees the outer variables.
- `infix` lets a one-parameter function be called as `a name b`.

## ideia.md

```md
# Top-level and local functions
- A function may sit directly in a file, outside any class. Most Kotlin helpers do.
- A file's top-level functions compile into a class named after the file: `locals.kt` gives `LocalsKt`.
- `private` on a top-level function hides it from other files.
- A function may be declared inside another one. It is visible only there.
- A local function can read and change the outer `var`: it captures the variable, not a copy.
- `infix` lets a function with one parameter be called as `a name b`. It must be a member or an extension.
- Use `infix` for readable pairs, such as `1 shl 4`. Do not use it for actions that change things.
- See the Kotlin docs, "Functions".
```

```notes
3 = "That is the class name you meet in stack traces."
6 = "The outer `var` changes for real, as the next example shows."
7 = "The `Int.` in front of a name makes an extension, the subject of the next chapter."
```

## locals.kt

```kotlin
fun countdown(from: Int): String {
    var log = ""
    fun step(n: Int) {
        log += "$n "
    }
    for (i in from downTo 1) step(i)
    return log.trim()
}

fun main() {
    println(countdown(3))
}
```

```output
3 2 1
```

```notes
3 = "A function declared inside `countdown`. Nothing outside can call it."
4 = "It changes `log`, a variable of the outer function."
6 = "`downTo` counts down: 3, 2, 1."
```

## infix.kt

```kotlin
infix fun Int.plusPercent(pct: Int): Int = this + this * pct / 100

fun main() {
    println(200 plusPercent 15)
    println(200.plusPercent(15))
    println(1 shl 4)
    val pair = "sword" to 3
    println(pair)
}
```

```output
230
230
16
(sword, 3)
```

```notes
1 = "`infix`, one parameter, and a receiver `Int`. Inside, `this` is the left value."
4 = "The infix call and the normal call mean the same."
6 = "`shl` and `to` are infix functions from the standard library."
```

## incident-score.log

{{quiz:c3-incident-1}}

# Extension functions and properties

- `fun Type.name()` adds a function to a type you do not own.
- An extension is resolved at compile time, by the declared type.
- A member of the same signature always wins over an extension.

## ideia.md

```md
# Extension functions and properties
- `fun Type.name()` adds a function to a type you do not own. Inside it, `this` is the receiver.
- `val Type.name: T get() = ...` adds a property. It has no storage, so it needs a getter.
- A call looks like a member call: `"run".shout()`.
- The extension is picked by the declared type of the receiver, at compile time, not by the object at run time.
- A member of the same name and parameters always wins. The extension is never called.
- The compiler only warns about a shadowed extension, so the build still passes.
- An extension reads only the public parts of its type.
- See the Kotlin docs, "Extensions".
```

```notes
5 = "A variable declared as `Any` calls the `Any` extension, even if it holds a `String`."
6 = "The shadowing is silent at run time: the old behavior stays and the new code is dead."
8 = "It is not part of the type, so it cannot reach `private` members."
```

```panel
kind = "table"
title = "Member or extension"
header = ["Question", "Member", "Extension"]
rows = [
  ["Chosen at", "run time", "compile time"],
  ["Can override", "yes, if `open`", "no"],
  ["Wins on a name clash", "always", "never"],
]
```

## extensions.kt

```kotlin
fun String.shout(): String = this.uppercase() + "!"

val String.lastChar: Char
    get() = this[length - 1]

fun main() {
    println("run".shout())
    println("coin".lastChar)
}
```

```output
RUN!
n
```

```notes
1 = "`String.` is the receiver type, and `this` is the string the call is made on."
3 = "A property with only a getter: it is computed at each read."
```

## static.kt

```kotlin
fun Any.kind() = "any"
fun String.kind() = "string"

class Slime {
    fun sound() = "blub"
}

fun Slime.sound() = "grr"

fun main() {
    val a: Any = "hi"
    val s: String = "hi"
    println(a.kind())
    println(s.kind())
    println(Slime().sound())
}
```

```output
any
string
blub
```

```notes
13 = "The same text, declared as `Any`: the `Any` extension runs."
14 = "Declared as `String`: now the `String` extension runs."
15 = "`Slime` has its own `sound`, so the extension `sound` is never called."
```

## member-trap.kt

{{quiz:c4-trap-1}}

# Extra: where extensions live

- An extension is a top-level function, in a file and a package.
- Another package must import it by name.
- An extension on a different receiver type does not apply.

## ideia.md

```md
# Extra: where extensions live
- An extension is a top-level function, so it lives in a file and a package like any other.
- Another package must import it by name: `import arena.text.shout`. Without the import it does not exist there.
- `import ... as name` renames on import. It solves two extensions that share a name.
- A `private` extension is visible only in its file. Use it for helpers.
- Group extensions by receiver in a file named for the type, such as `StringExt.kt`.
- An extension on a different receiver type is not applicable: the compiler reports a receiver type mismatch.
- Do not add an extension for a single call. A local function is enough.
- See the Kotlin docs, "Extensions".
```

```notes
3 = "The standard library's own extensions work this way too, most of them from default imports."
6 = "A name like `StringExt.kt` tells a reader where to look."
```

## imports.kt

```kotlin
import kotlin.math.max as bigger

fun String.shout(): String = uppercase() + "!"

private fun String.whisper(): String = lowercase() + "..."

fun main() {
    println("alert".shout())
    println("ALERT".whisper())
    println(bigger(4, 9))
}
```

```output
ALERT!
alert...
9
```

```notes
1 = "`bigger` is another name for `kotlin.math.max`, only in this file."
5 = "Visible in this file only."
```

## wrong_receiver.kt

```kotlin
fun String.shout(): String = uppercase() + "!"

fun main() {
    println("alert".shout())
    println(42.shout())
}
```

```output
wrong_receiver.kt:5:16: error: candidate 'fun String.shout(): String' is inapplicable because of a receiver type mismatch. Actual receiver type is 'Int'.
    println(42.shout())
               ^^^^^
```

```notes
5 = "`shout` exists, but only for `String`, so the compiler rejects it for an `Int`."
```

## incident-package.log

{{quiz:c5-incident-1}}
