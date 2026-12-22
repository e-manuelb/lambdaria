+++
title = "Scope functions and DSLs"
npc = "Master Tavio Bloco"
hello = [
  "Welcome. A block of code can run with an object at its side, and five small functions decide how that object is seen and what comes back.",
  "Let's learn to pick the right one, then build a tree with blocks inside blocks, and see how one annotation stops a call from landing on the wrong parent.",
]
after = "Good. Configure with `apply`, observe with `also`, guard the nulls with `?.let`, and mark every builder."

[techniques.apply-to-configure-also-to-observe]
name = "`apply` to configure, `also` to observe"
desc = "Use `apply` to set up a new object and keep it, and `also` to look at an object on the way, such as a log line or a copy to a list. Both give the object back, so the chain goes on."

[techniques.let-with-safe-call-for-nullables]
name = "`let` with `?.` for nullable values"
desc = "Write `value?.let { ... }` to run a block only when the value is not `null`. Inside, `it` is the non-null value, and a `null` skips the block with no check written by hand."

[techniques.dslmarker-stops-scope-leaks]
name = "`@DslMarker` stops scope leaks"
desc = "In a nested builder, a call the inner block lacks can reach the outer receiver and land on the wrong parent. Mark every builder class with a `@DslMarker` annotation and the compiler refuses that call."
+++

# Five scope functions

- A scope function runs a block on an object.
- Two questions pick one: how does the block see the object, and what does the call give back?
- `apply` configures, `also` observes, and `value?.let` guards a `null`.

## ideia.md

```md
# Five scope functions
- A scope function runs a block on an object. Two questions pick the right one.
- How does the block see the object: as `this` (`run`, `with`, `apply`) or as `it` (`let`, `also`)?
- What does the call give back: the block's result (`let`, `run`, `with`) or the object itself (`apply`, `also`)?
- `apply` configures: set the properties, then keep the object. `also` observes: log it or add it somewhere, and the chain goes on.
- `with(obj) { ... }` is `run` with the object as an argument. It reads well when one object is used many times.
- `value?.let { ... }` runs the block only when `value` is not `null`. Inside, `it` is the non-null value.
- When the value is `null`, the whole `?.let` is `null` and the block is skipped.
- See the Kotlin docs, "Scope functions".
```

```notes
4 = "`apply` and `also` give back the object. The others give back the block's result."
8 = "A `null` receiver means the block never runs."
```

```panel
kind = "table"
title = "The five scope functions"
header = ["Function", "Sees the object as", "Gives back"]
rows = [
  ["`let`", "`it`", "the block's result"],
  ["`run`, `with`", "`this`", "the block's result"],
  ["`apply`", "`this`", "the object"],
  ["`also`", "`it`", "the object"],
]
```

## scopes.kt

```kotlin
class Lantern(var oil: Int = 0, var color: String = "white")

fun main() {
    val lantern = Lantern().apply {
        oil = 40
        color = "amber"
    }
    val seen = mutableListOf<String>()
    val same = lantern.also { seen.add("lit ${it.color}") }
    println(seen)
    println(same === lantern)
    val label = with(lantern) { "$color lantern, oil $oil" }
    println(label)
    val left = lantern.run { oil - 15 }
    println(left)
}
```

```output
[lit amber]
true
amber lantern, oil 40
25
```

```notes
4 = "`apply` sets the new object up and gives it back."
9 = "`also` sees the object as `it` and gives the same object back."
12 = "`with` gives back the block's last expression, here a `String`."
14 = "`run` gives back the last expression too, here an `Int`."
```

## nullables.kt

```kotlin
fun findNote(id: Int): String? = if (id == 1) "ward 7" else null

fun main() {
    for (id in listOf(1, 2)) {
        findNote(id)?.let { println("note $id: $it") }
    }
    val shown = findNote(2)?.let { "[$it]" } ?: "none"
    println(shown)
    val count = findNote(1)?.let { it.length }
    println(count)
}
```

```output
note 1: ward 7
none
6
```

```notes
5 = "For id 2 the note is `null`, so the block is skipped."
7 = "`?.let` gives `null` when the value is `null`, and `?:` picks a default."
9 = "With a value, `?.let` gives the block's result."
```

## incident-alert.log

{{quiz:c1-incident-1}}

# Lambdas with receiver

- A lambda with receiver has a type like `Pack.() -> Unit`.
- Inside it, `this` is the receiver and its members need no prefix.
- Nested blocks have several `this`: a bare name goes to the innermost.

## ideia.md

```md
# Lambdas with receiver
- A lambda with receiver has a type like `Pack.() -> Unit`: a function you call on a `Pack`.
- Inside the lambda, `this` is that `Pack`, so you write `add("rope")` with no `pack.` in front.
- `apply`, `run` and `with` take this kind of lambda. `let` and `also` take a plain `(T) -> R` and give you `it`.
- A function that takes a `Pack.() -> Unit` can create the object, call the block on it and return it.
- The type works for values too: `val shout: String.() -> String` is called as `"halt".shout()`.
- Nested blocks have several `this`. A bare name goes to the innermost one that has it.
- To reach an outer one, label the lambda, `apply room@{ ... }`, and write `this@room`.
- See the Kotlin docs, "Scope functions".
```

```notes
2 = "The block runs as if it were a method of the `Pack`."
7 = "In a nested block, `name` means the innermost `this`."
8 = "A label gives the outer receiver a name you can reach."
```

## receiver.kt

```kotlin
class Pack {
    val items = mutableListOf<String>()

    fun add(name: String) {
        items.add(name)
    }
}

fun pack(setup: Pack.() -> Unit): Pack {
    val result = Pack()
    result.setup()
    return result
}

val shout: String.() -> String = { uppercase() + "!" }

fun main() {
    val bag = pack {
        add("rope")
        add("torch")
    }
    println(bag.items)
    println("halt".shout())
    println(shout("go"))
}
```

```output
[rope, torch]
HALT!
GO!
```

```notes
9 = "The parameter is a function you call on a `Pack`."
11 = "The block runs on `result`, as a method would."
15 = "A value can have a receiver type too."
19 = "`add` needs no `pack.`: the block's `this` is a `Pack`."
24 = "A function with a receiver also takes it as the first argument."
```

## nested.kt

```kotlin
class Guard(var name: String)

class Room(var name: String) {
    var guard = Guard("none")
}

fun main() {
    val room = Room("vault").apply room@{
        guard = Guard("Brann").apply {
            name = "$name guards ${this@room.name}"
        }
        name = name.uppercase()
    }
    println(room.name)
    println(room.guard.name)
}
```

```output
VAULT
Brann guards vault
```

```notes
8 = "The label `room@` names the outer receiver."
10 = "The assigned `name` and `$name` are the guard's. `this@room.name` is the room's."
12 = "Out here, `name` is the room's again."
```

## trap-nested.kt

{{quiz:c2-trap-1}}

# A type-safe builder

- A builder takes a block with receiver, creates an object, runs the block and returns it.
- One function per level makes the nesting of the code match the nesting of the data.
- The compiler checks each call, and the standard library has small builders too.

## ideia.md

```md
# A type-safe builder
- A builder is a function that takes a block with receiver, creates an object, runs the block on it and returns it.
- Each level of the tree has its own function: `menu { }` builds a `Menu`, and inside it `section("Soups") { }` builds a `Section`.
- `Menu().apply(build)` does the three steps in one line.
- The nesting in the code is the nesting of the data, and the compiler checks every call: `dish` exists only on a `Section`.
- The library has small builders of its own: `buildString { append("a") }` and `buildList { add(1) }`.
- See the Kotlin docs, "Type-safe builders".
```

```notes
4 = "Create, run the block, return: all in one call."
5 = "A call that the receiver does not have is an error before the program runs."
```

## menu.kt

```kotlin
class Dish(val name: String, val price: Int)

class Section(val title: String) {
    val dishes = mutableListOf<Dish>()

    fun dish(name: String, price: Int) {
        dishes.add(Dish(name, price))
    }
}

class Menu {
    val sections = mutableListOf<Section>()

    fun section(title: String, build: Section.() -> Unit) {
        sections.add(Section(title).apply(build))
    }

    fun render(): String = buildString {
        for (s in sections) {
            appendLine(s.title)
            for (d in s.dishes) appendLine("  ${d.name} ${d.price}")
        }
    }
}

fun menu(build: Menu.() -> Unit): Menu = Menu().apply(build)

fun main() {
    val tavern = menu {
        section("Soups") {
            dish("leek", 4)
            dish("bean", 3)
        }
        section("Roasts") {
            dish("boar", 9)
        }
    }
    print(tavern.render())
}
```

```output
Soups
  leek 4
  bean 3
Roasts
  boar 9
```

```notes
14 = "`section` takes a block whose receiver is a `Section`."
15 = "`apply(build)` creates, fills and keeps the section."
26 = "The top-level builder does the same for the `Menu`."
31 = "`dish` is a member of `Section`, so it works only in this block."
```

## builders.kt

```kotlin
fun main() {
    val squares = buildList {
        for (n in 1..4) add(n * n)
    }
    val line = buildString {
        append("squares:")
        for (s in squares) append(" ").append(s)
    }
    println(line)
}
```

```output
squares: 1 4 9 16
```

```notes
2 = "`buildList` runs the block on a list that grows, then gives it back."
5 = "`buildString` does the same with a string builder."
```

# DslMarker and the leak

- Inside a nested block, a call the inner receiver lacks can reach the outer one.
- It compiles and lands on the wrong parent.
- `@DslMarker` makes the compiler refuse that call.

## ideia.md

```md
# DslMarker and the leak
- A nested block has two receivers: the inner and the outer. A call the inner one lacks goes to the outer one.
- That is the leak: `item("lens")` inside `box { }` compiles, because the `Shelf` around it has an `item`.
- The lens lands on the wrong parent, and nothing warns you.
- `@DslMarker` marks an annotation. Put that annotation on every builder class of the DSL.
- Two receivers with the same marker cannot both be implicit: bare names reach only the innermost.
- The outer receiver is still available when you ask for it by label: `this@shelf.item("lens")`.
- See the Kotlin docs, "Type-safe builders".
```

```notes
2 = "An outer receiver answers any call the inner one lacks."
5 = "The marker is a plain annotation, marked with `@DslMarker`."
7 = "If you mean the outer parent, the label says so."
```

## leak.kt

```kotlin
class Box(val label: String) {
    val tags = mutableListOf<String>()

    fun tag(text: String) {
        tags.add(text)
    }
}

class Shelf(val title: String) {
    val items = mutableListOf<String>()
    val boxes = mutableListOf<Box>()

    fun item(name: String) {
        items.add(name)
    }

    fun box(label: String, build: Box.() -> Unit) {
        boxes.add(Box(label).apply(build))
    }
}

fun shelf(title: String, build: Shelf.() -> Unit): Shelf = Shelf(title).apply(build)

fun main() {
    val tools = shelf("tools") {
        item("saw")
        box("fragile") {
            tag("glass")
            item("lens")
        }
    }
    println(tools.items)
    for (b in tools.boxes) println("${b.label}: ${b.tags}")
}
```

```output
[saw, lens]
fragile: [glass]
```

```notes
29 = "`Box` has no `item`, so the call goes to the shelf around it."
32 = "The lens is on the shelf, not in the box."
33 = "The box holds only its tag."
```

## refused.kt

```kotlin
@DslMarker
annotation class ShopDsl

@ShopDsl
class Box(val label: String) {
    val tags = mutableListOf<String>()

    fun tag(text: String) {
        tags.add(text)
    }
}

@ShopDsl
class Shelf(val title: String) {
    val items = mutableListOf<String>()
    val boxes = mutableListOf<Box>()

    fun item(name: String) {
        items.add(name)
    }

    fun box(label: String, build: Box.() -> Unit) {
        boxes.add(Box(label).apply(build))
    }
}

fun shelf(title: String, build: Shelf.() -> Unit): Shelf = Shelf(title).apply(build)

fun main() {
    val tools = shelf("tools") {
        item("saw")
        box("fragile") {
            tag("glass")
            item("lens")
        }
    }
    println(tools.items)
}
```

```output
refused.kt:34:13: error: 'fun item(name: String): Unit' cannot be called in this context with an implicit receiver. Use an explicit receiver if necessary.
            item("lens")
            ^^^^
```

```notes
1 = "The marker annotation of this DSL."
5 = "Every builder class carries the marker."
34 = "The call that leaked is now refused."
```

## incident-leak.log

{{quiz:c4-incident-1}}

# Extra: operator conventions

- Some function names are operators: `plus` is `+`, `get` is `[ ]`, `invoke` is `( )`.
- They let your type read like a built-in one.
- They mislead when the operator does not mean what the symbol suggests.

## ideia.md

```md
# Operator conventions
- A function marked `operator` with a fixed name gives your type a symbol: `plus` for `+`, `get` for `x[i]`, `invoke` for `x(...)`.
- `a + b` is `a.plus(b)`. `purse["silver"]` is `purse.get("silver")`. `bolt("orc")` is `bolt.invoke("orc")`.
- Use an operator when the symbol means the same as in arithmetic or indexing. `Coins + Coins` is a good one.
- An operator that does something else misleads the reader: a `+` that saves a file hides the work.
- `+=` is the trap. On a `var` holding a read-only list it builds a new list and reassigns the variable.
- On a `val` holding a mutable list it calls `plusAssign` and changes the list in place.
- On a `val` holding a read-only list it does not compile: there is no variable to reassign.
- See the Kotlin docs, "Operator overloading".
```

```notes
3 = "Each symbol is only a call to a function with a fixed name."
6 = "A new list: other names for the old list do not see the change."
7 = "The same list: every name for it sees the change."
```

## operators.kt

```kotlin
data class Coins(val gold: Int, val silver: Int) {
    operator fun plus(other: Coins) = Coins(gold + other.gold, silver + other.silver)

    operator fun get(kind: String): Int = when (kind) {
        "gold" -> gold
        "silver" -> silver
        else -> 0
    }
}

class Spell(val name: String) {
    operator fun invoke(target: String) = "$name hits $target"
}

fun main() {
    val purse = Coins(1, 5) + Coins(2, 7)
    println(purse)
    println(purse["silver"])
    val bolt = Spell("bolt")
    println(bolt("orc"))
}
```

```output
Coins(gold=3, silver=12)
12
bolt hits orc
```

```notes
2 = "`+` calls this function."
4 = "`purse[\"silver\"]` calls this function."
12 = "`bolt(\"orc\")` calls this function."
```

## plus_assign.kt

```kotlin
fun main() {
    var names = listOf("Ana")
    val alias = names
    names += "Bo"
    println(names)
    println(alias)
    val crew = mutableListOf("Cy")
    val view = crew
    crew += "Di"
    println(view)
}
```

```output
[Ana, Bo]
[Ana]
[Cy, Di]
```

```notes
4 = "A new list is built and `names` points to it."
9 = "The mutable list changes in place, so `view` sees `Di`."
```

## incident-notices.log

{{quiz:c5-incident-1}}
