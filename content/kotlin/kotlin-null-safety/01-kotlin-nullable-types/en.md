+++
title = "Nullable types"
npc = "Master Odalys Vazio"
hello = [
  "Welcome. Most programs fall over on one thing: a value that was not there.",
  "In Kotlin the type can say so up front. Let's learn to read it, and to answer it.",
]
after = "Good. When the type says it may be missing, you will never be surprised by it."

[techniques.make-the-type-say-absent]
name = "Make the type say \"may be absent\""
desc = "If a value can be missing, declare it `T?`. The compiler then refuses every use that forgets to handle the case, and a plain `T` can be trusted."

[techniques.elvis-for-the-default]
name = "Elvis for the default"
desc = "Use `?:` to give a missing value a default, a `return` or an error right where it is read, and chain `?.` so a null stops the whole chain."

[techniques.double-bang-only-where-null-is-a-bug]
name = "`!!` only where null is a bug"
desc = "`!!` turns a null into a `NullPointerException`. Keep it for places where null would mean a broken program, and use `?:` or `checkNotNull` with a message elsewhere."

[techniques.lateinit-for-injected-fields-only]
name = "`lateinit` for injected fields only"
desc = "`lateinit` is for a property that something else sets before first use. For work that can wait, use `by lazy`, and use `?.let` to run code only when a value exists."
+++

# String and String?

- `String` always holds text. `String?` holds text or `null`.
- The compiler refuses to read through a `String?` until you handle `null`.
- `if (x != null)` makes `x` safe inside the branch.

## ideia.md

```md
# String and String?
- `String` always holds text. `String?` holds text or `null`, and the `?` is part of the type.
- `null` cannot go in a plain `String`: `val name: String = null` does not compile.
- On a `String?`, `.length` does not compile. The compiler asks you to handle `null` first.
- `if (alias != null)` makes `alias` a plain `String` inside the branch.
- `alias == null` and `alias != null` are safe tests. They never throw.
- Printing a `null` shows the word `null`. It is a value, not an error.
- See the Kotlin docs, "Null safety".
```

```notes
2 = "The `?` makes the type a different type."
3 = "A `null` has no `String` to offer."
5 = "After the check, the compiler knows the value is there."
```

## presence.kt

```kotlin
fun main() {
    val name: String = "Mira"
    val nickname: String? = null
    val alias: String? = "Rook"
    println(name.length)
    println(nickname)
    if (alias != null) {
        println(alias.length)
    }
    println(nickname == null)
}
```

```output
4
null
4
true
```

```notes
2 = "A plain `String`: safe to use directly."
3 = "A `String?` may hold `null`, and here it does."
5 = "`name.length` needs no check."
6 = "Printing a null shows `null`."
7 = "The check makes `alias` a plain `String` inside the block."
```

## dereference.kt

```kotlin
fun main() {
    val nickname: String? = null
    println(nickname.length)
}
```

```output
dereference.kt:3:21: error: unsafe call on receiver of nullable type 'String?'. Consider using a safe call '?.' or non-null asserted call '!!.'.
    println(nickname.length)
                    ^
```

```notes
3 = "A `String?` has no `.length` until `null` is handled."
```

# Safe calls and Elvis

- `?.` calls a member only when the receiver is not `null`, and gives `null` otherwise.
- A chain of `?.` gives `null` as soon as one link is `null`.
- `?:` supplies a value for the `null` case.

## ideia.md

```md
# Safe calls and Elvis
- `nickname?.length` is the length when `nickname` has text, and `null` when it does not. Its type is `Int?`.
- A chain such as `guild?.leader?.pet?.name` stops at the first `null`. The rest is skipped, not run.
- `value ?: fallback` is `value` when it is not null, and `fallback` when it is.
- Put the Elvis at the end of a chain to get a plain type back: `guild?.leader?.name ?: "none"` is a `String`.
- The right side may leave the function: `?: return` or `?: error("...")`.
- The right side runs only when needed.
- See the Kotlin docs, "Null safety".
```

```notes
2 = "A skipped link is not an error. It is a `null` that flows on."
5 = "The result is `String`, not `String?`: the default closes the gap."
6 = "Useful for a missing value that should end the function."
```

## chains.kt

```kotlin
class Pet(val name: String)
class Player(val name: String, val pet: Pet?)
class Guild(val leader: Player?)

fun petName(guild: Guild?): String = guild?.leader?.pet?.name ?: "no pet"

fun main() {
    val full = Guild(Player("Mira", Pet("Moss")))
    val noPet = Guild(Player("Rook", null))
    val empty = Guild(null)
    println(petName(full))
    println(petName(noPet))
    println(petName(empty))
    println(petName(null))
    val raw = noPet.leader?.pet?.name
    println(raw)
    val size = empty.leader?.name?.length ?: 0
    println(size)
}
```

```output
Moss
no pet
no pet
no pet
null
0
```

```notes
5 = "One expression: a chain that may stop early, and a default at the end."
11 = "The guild has a leader and a pet."
12 = "The leader has no pet: the chain stops there."
13 = "The guild has no leader: it stops one link earlier."
14 = "A `null` guild stops at the first link."
15 = "Without the Elvis, the result is a `String?`, and it shows `null`."
17 = "A number default for a number result."
```

## incident-receipt.log

{{quiz:c2-incident-1}}

# The double bang

- `!!` says "this is not null, trust me", and throws if it is.
- The throw is a `NullPointerException` with a stack trace.

## ideia.md

```md
# The double bang
- `value!!` is the value when it is not null. When it is null, it throws a `NullPointerException`.
- The compiler stops checking at that point. You took the risk.
- A map read, `prices["scroll"]`, is `Int?`: the key may be missing. Adding `!!` there turns a missing key into a crash.
- The trace names the `!!` line, not the missing key.
- Where null is a bug, fail with a message: `checkNotNull(x) { "..." }` or `x ?: error("...")` throw an `IllegalStateException`.
- Where null is normal, give a default with `?:`.
- See the Kotlin docs, "Null safety".
```

```notes
4 = "The `!!` hides the question: what if the key is not there?"
5 = "A trace with no message makes the cause hard to find."
6 = "An explicit message turns the failure into a clue."
```

## bang.kt

```kotlin
fun main() {
    val prices = mapOf("potion" to 5, "elixir" to 12)
    println(prices["potion"]!! + 1)
    val missing = prices["scroll"]!!
    println(missing)
}
```

```output
6
Exception in thread "main" java.lang.NullPointerException
	at BangKt.main(bang.kt:4)
	at BangKt.main(bang.kt)
```

```notes
3 = "The key exists, so `!!` passes."
4 = "The key is missing: `!!` throws here."
5 = "Never reached."
```

## choice.kt

```kotlin
val prices = mapOf("potion" to 5, "elixir" to 12)

fun priceOf(item: String): Int =
    checkNotNull(prices[item]) { "no price for $item" }

fun priceOrZero(item: String): Int = prices[item] ?: 0

fun main() {
    println(priceOf("elixir"))
    println(priceOrZero("scroll"))
    try {
        priceOf("scroll")
    } catch (e: IllegalStateException) {
        println("caught: ${e.message}")
    }
}
```

```output
12
0
caught: no price for scroll
```

```notes
4 = "A failure that names what was missing."
6 = "Here a missing price is normal, so it gets a default."
14 = "The message tells the reader what to fix."
```

## incidente-npe.log

{{quiz:c3-incident-1}}

## armadilha-mapa.kt

{{quiz:c3-trap-1}}

# lateinit, lazy and let

- `?.let { ... }` runs a block only when the value is not null.
- `lateinit var` is a non-null property set after construction.
- `by lazy` computes a value on first use, then keeps it.

## ideia.md

```md
# lateinit, lazy and let
- `note?.let { ... }` runs the block only when `note` is not null, and inside it is a plain value.
- `lateinit var current: Quest` is a non-null property with no value yet. Another part of the program must set it before it is read.
- Reading a `lateinit` too early throws an `UninitializedPropertyAccessException` that names the property.
- `::current.isInitialized` tests whether it was set, inside the class.
- `lateinit` works only on a `var`, and never on `Int` or the other primitive types.
- `val registry by lazy { ... }` runs the block the first time `registry` is read, and reuses the result.
- Prefer these to a `var x: T? = null` that every reader must check.
- See the Kotlin docs, "Properties" and "Delegated properties".
```

```notes
2 = "Inside the block, `it` is not null."
4 = "The exception names the property: a better clue than a bare null."
7 = "A `val`, computed once, on demand."
```

## scope.kt

```kotlin
class Quest(val title: String)

class Tracker {
    lateinit var current: Quest
    val registry: List<String> by lazy {
        println("loading registry")
        listOf("moss", "ember")
    }

    fun start(title: String) {
        current = Quest(title)
    }

    fun isStarted(): Boolean = ::current.isInitialized
}

fun main() {
    val tracker = Tracker()
    println(tracker.isStarted())
    tracker.start("find the key")
    println(tracker.current.title)
    val note: String? = "rest"
    note?.let { println("note: ${it.uppercase()}") }
    val none: String? = null
    none?.let { println("never printed") }
    println("before registry")
    println(tracker.registry)
    println(tracker.registry.size)
}
```

```output
false
find the key
note: REST
before registry
loading registry
[moss, ember]
2
```

```notes
4 = "No value yet, and the type stays non-null."
5 = "The block has not run: the first read will run it."
14 = "Asks whether `current` was set."
20 = "Set before any read."
23 = "Runs, because `note` has text."
25 = "Skipped, because `none` is null."
27 = "The first read runs the block and prints its line."
28 = "The second read reuses the stored list."
```

## lateinit_fail.kt

```kotlin
class Session {
    lateinit var token: String
}

fun main() {
    val session = Session()
    println("open")
    println(session.token)
}
```

```output
open
Exception in thread "main" kotlin.UninitializedPropertyAccessException: lateinit property token has not been initialized
	at Session.getToken(lateinit_fail.kt:2)
	at Lateinit_failKt.main(lateinit_fail.kt:8)
	at Lateinit_failKt.main(lateinit_fail.kt)
```

```notes
8 = "Read before any set: it throws, and names `token`."
```

## incidente-lateinit.log

{{quiz:c4-incident-1}}

# Extra: where null still gets in

- A value from Java has a platform type: Kotlin does not know if it is null.
- You choose the type you give it.
- A property read during construction, before its line ran, is `null` too.

## ideia.md

```md
# Where null still gets in
- A Java method returns a platform type, written `String!`. Kotlin cannot tell if it may be null, and trusts you.
- `val home: String? = System.getProperty("x")` is the careful choice: the compiler then makes you handle `null`.
- `val home: String = System.getProperty("x")` checks at once, and throws if the value is null, naming the call.
- A property read before its initializer ran holds `null`, even if its type is non-null.
- A call from an initializer to a member that reads a later property shows it.
- Reflection and some deserializers also set fields around the type system.
- Declare the nullable type at the boundary, and keep the inside non-null.
- See the Kotlin docs, "Calling Java from Kotlin".
```

```notes
3 = "The nullable type is an honest answer to a value you cannot vouch for."
4 = "The failure comes at the boundary, with the call named."
5 = "Order of declaration is the order of initialization."
```

## platform.kt

```kotlin
fun main() {
    val raw = System.getProperty("lambdaria.home")
    println(raw)
    println(raw?.length)
    val safe: String? = System.getProperty("lambdaria.home")
    println(safe ?: "unset")
    val strict: String = System.getProperty("lambdaria.home")
    println(strict.length)
}
```

```output
null
null
unset
Exception in thread "main" java.lang.NullPointerException: getProperty(...) must not be null
	at PlatformKt.main(platform.kt:7)
	at PlatformKt.main(platform.kt)
```

```notes
2 = "The type is `String!`: Kotlin lets you use it either way."
5 = "A nullable annotation makes the compiler guard it."
7 = "A non-null annotation checks right here, and fails here."
```

## init_order.kt

```kotlin
class Crate {
    init {
        println("slots: ${count()}")
    }
    val items = listOf("rope", "lantern")

    private fun count(): Int = items.size
}

fun main() {
    Crate()
}
```

```output
Exception in thread "main" java.lang.NullPointerException: Cannot invoke "java.util.List.size()" because "this.items" is null
	at Crate.count(init_order.kt:7)
	at Crate.<init>(init_order.kt:3)
	at Init_orderKt.main(init_order.kt:11)
	at Init_orderKt.main(init_order.kt)
```

```notes
3 = "Runs first, before `items` has its value."
5 = "Too late for the call above."
7 = "Reads `items` while it is still `null`."
```
