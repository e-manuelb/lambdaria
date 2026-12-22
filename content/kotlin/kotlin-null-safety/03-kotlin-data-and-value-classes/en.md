+++
title = "Data classes, equality and boxing"
npc = "Master Teodoro Valor"
hello = [
  "Welcome to the weighing room. Here we ask what a value is, and when two of them are the same.",
  "Some things are worth their content. Others are worth only their name. Learn which is which.",
]
after = "Well weighed. Compare by content, mark your ids with their own types, and the scales will not lie to you."

[techniques.data-class-for-values]
name = "Data class for values"
desc = "Declare a class that only carries values as `data class`, so `equals`, `hashCode`, `toString` and `copy` follow its properties. Keep those properties `val`."

[techniques.equals-for-content]
name = "== for content, === for identity"
desc = "Use `==` to ask whether two values are equal. Keep `===` for the rare question of whether two names hold the very same object, and never use it on numbers or ids."

[techniques.value-class-ids]
name = "Value classes for ids"
desc = "Wrap an id in an `@JvmInline value class`, so a function that wants a `PlayerId` rejects an `ItemId` at compile time, with no extra object at run time."
+++

# Data classes

- `data` before a class asks the compiler to write `equals`, `hashCode`, `toString` and `copy`.
- They follow the properties of the primary constructor.
- Destructuring reads those properties in order.

## ideia.md

```md
# Data classes
- Write `data` before a class with a primary constructor, and the compiler builds members from its properties.
- `toString` prints the name and each property: `Loot(name=Ruby, gold=50)`.
- `equals` and `hashCode` compare the properties, so two objects with the same values are equal.
- `copy` makes a new object and changes only the properties you name. The original stays as it was.
- Destructuring, `val (name, gold) = loot`, reads the properties in constructor order, not by name.
- A property declared in the class body takes no part in any of this.
- See the Kotlin docs, "Data classes".
```

```notes
6 = "The order is the constructor's. Swap the names and the values swap too."
7 = "Only the primary constructor counts for `equals`, `hashCode`, `copy` and `toString`."
```

## loot.kt

```kotlin
data class Loot(val name: String, val gold: Int)

fun main() {
    val a = Loot("Ruby", 50)
    val b = Loot("Ruby", 50)
    println(a)
    println(a == b)
    println(a.hashCode() == b.hashCode())
    val bigger = a.copy(gold = 80)
    println(bigger)
    val (name, gold) = bigger
    println("$name is worth $gold")
}
```

```output
Loot(name=Ruby, gold=50)
true
true
Loot(name=Ruby, gold=80)
Ruby is worth 80
```

```notes
1 = "One word, `data`, and the four members follow the two properties."
8 = "Equal objects must also have the same hash code."
9 = "A new object: `a` keeps its 50."
11 = "Destructuring takes `name` first and `gold` second."
```

## incident-cart.log

{{quiz:c1-incident-1}}

# Equality

- `==` asks whether the contents are equal, and `===` whether it is the same object.
- A plain class inherits an `equals` that is identity.
- Override `equals` and `hashCode` together, or use `data`.

## ideia.md

```md
# Equality
- `a == b` calls `a.equals(b)`, and it is safe when `a` is `null`. It asks: same content?
- `a === b` asks: the same object in memory? It cannot be overridden.
- A plain class inherits `equals` from `Any`, and that one is identity. Two `Plain(1)` objects differ.
- A class can override `equals` and `hashCode` together. Equal objects must give the same hash code.
- A data class writes both for you.
- Use `==` for ids, names and amounts. Ask `===` only when the question is truly about one object.
- Compare Lambdaria's Rust: `MasterId` in `crates/shared/src/content.rs` derives `PartialEq`, so equality is by content there too.
- See the Kotlin docs, "Equality".
```

```notes
4 = "Without an override, the inherited `equals` only says whether it is the same object."
5 = "Two objects that are equal but hash differently break every hash-based collection."
```

## equality.kt

```kotlin
class Plain(val id: Int)

class Custom(val id: Int) {
    override fun equals(other: Any?): Boolean = other is Custom && other.id == id
    override fun hashCode(): Int = id
}

data class Tag(val id: Int)

fun main() {
    println(Plain(1) == Plain(1))
    println(Custom(1) == Custom(1))
    println(Tag(1) == Tag(1))
    val first = Tag(1)
    val same = first
    println(first === same)
    println(Tag(1) === Tag(1))
}
```

```output
false
true
true
true
false
```

```notes
1 = "No `equals` here: two `Plain(1)` are never equal."
4 = "`other is Custom` first, then the content. This is what `data` writes for you."
5 = "Always override this together with `equals`."
11 = "Different objects, same inherited identity: false."
16 = "Same object under two names: true."
17 = "Equal content, but two objects: false."
```

## incident-ids.log

{{quiz:c2-incident-1}}

# Boxing

- A non-null `Int` is a primitive where it can be. An `Int?` is a boxed object.
- `===` on boxed numbers compares the boxes, so use `==`.
- `IntArray` holds primitives. `Array<Int>` holds one box per slot.

## ideia.md

```md
# Boxing
- A non-null `Int` is a plain JVM `int` where it can be. An `Int?` needs room for `null`, so it is a boxed `Integer` object.
- Boxing allocates. Two boxes that both hold 1000 are two objects.
- `==` on two `Int?` compares the numbers. `===` compares the boxes, and says `false` for large values.
- The JVM caches the boxes of small numbers, -128 to 127. That is a detail of the platform, not a rule to use.
- `IntArray` is an `int[]`: the values sit side by side. `Array<Int>` is an `Integer[]`: one object per slot.
- Choose `IntArray` for many numbers, and `Array<Int>` only when an API asks for it.
- Never compare numbers with `===`.
- See the Kotlin docs, "Equality" and "Arrays".
```

```notes
2 = "Every `Int?` that holds a number carries the cost of a box."
5 = "So `===` on small numbers can say `true` and on large ones `false`. Do not depend on it."
```

## boxes.kt

```kotlin
fun big(): Int? = 1000
fun small(): Int? = 7

fun main() {
    val a = big()
    val b = big()
    println(a == b)
    println(a === b)
    println(small() === small())
    val plain = intArrayOf(1, 2, 3)
    val boxed = arrayOf(1, 2, 3)
    println(plain.javaClass.simpleName)
    println(boxed.javaClass.simpleName)
}
```

```output
true
false
true
int[]
Integer[]
```

```notes
1 = "The `Int?` return type forces a box each time."
7 = "Content: both are 1000."
8 = "Two boxes outside the small cache: not the same object."
9 = "7 is inside the cache, so both calls share one box."
12 = "An `int[]`, with no boxes."
13 = "An `Integer[]`, one box per slot."
```

## incident-memory.log

{{quiz:c3-incident-1}}

# Value classes

- `@JvmInline value class` wraps one value in a type of its own.
- At run time it is usually just the wrapped value.
- Two wrappers of the same type underneath are still different types.

## ideia.md

```md
# Value classes
- A `value class` has exactly one `val` in its primary constructor. On the JVM, write `@JvmInline` before it.
- To the compiler it is a new type: a `PlayerId` is not an `Int` and not an `ItemId`.
- At run time it is usually just the wrapped `Int`, with no extra object. Used as `PlayerId?` or as `Any`, it is boxed again.
- Its `equals`, `hashCode` and `toString` follow the wrapped value, as in a data class.
- It cannot be extended, and it cannot keep other state in its body.
- Use it for ids: a function that takes a `PlayerId` rejects an `ItemId` before the program runs.
- Compare Lambdaria's Rust: `MasterId` and `BossId` in `crates/shared/src/content.rs` are newtypes, so a boss id cannot be passed where a master id is expected.
- See the Kotlin docs, "Inline value classes".
```

```notes
4 = "No allocation in the common case. The safety is paid at compile time."
7 = "Two plain `Int` parameters would accept either id, in either order."
```

## ids.kt

```kotlin
@JvmInline
value class PlayerId(val raw: Int)

@JvmInline
value class ItemId(val raw: Int)

fun describe(owner: PlayerId, item: ItemId) = "player ${owner.raw} owns item ${item.raw}"

fun main() {
    val owner = PlayerId(7)
    val item = ItemId(7)
    println(describe(owner, item))
    println(owner == PlayerId(7))
    println(owner)
}
```

```output
player 7 owns item 7
true
PlayerId(raw=7)
```

```notes
1 = "The annotation asks for the unboxed form on the JVM."
7 = "The parameters have two distinct types, even though both wrap an `Int`."
13 = "`==` compares the wrapped values."
14 = "`toString` shows the class and its property."
```

## ids_mixed.kt

```kotlin
@JvmInline
value class PlayerId(val raw: Int)

@JvmInline
value class ItemId(val raw: Int)

fun describe(owner: PlayerId, item: ItemId) = "player ${owner.raw} owns item ${item.raw}"

fun main() {
    println(describe(ItemId(7), PlayerId(7)))
}
```

```output
ids_mixed.kt:10:22: error: argument type mismatch: actual type is 'ItemId', but 'PlayerId' was expected.
    println(describe(ItemId(7), PlayerId(7)))
                     ^^^^^^^^^
ids_mixed.kt:10:33: error: argument type mismatch: actual type is 'PlayerId', but 'ItemId' was expected.
    println(describe(ItemId(7), PlayerId(7)))
                                ^^^^^^^^^^^
```

```notes
10 = "The arguments are in the wrong order, and the compiler refuses."
```

# Extra: a var as a key

- A hash set files each element by its `hashCode`.
- A data class takes its hash from its properties, even a `var`.
- Change the property after adding it, and the set looks in the wrong place.

## ideia.md

```md
# A var as a key
- A `HashSet` and a `HashMap` store an element in a slot chosen by its `hashCode`.
- In a data class, `hashCode` comes from the constructor's properties. A `var` among them can change.
- Change the object after adding it, and its hash code changes while it stays in the old slot.
- `contains` then looks in the new slot, finds nothing and says `false`. The object is still in the set, and `size` still counts it.
- Fixes: declare the properties `val` and use `copy` to change one, or never change an object that is a key.
- See the Kotlin docs, "Data classes".
```

```notes
4 = "The slot was chosen once, at `add`. Nothing moves the object afterwards."
6 = "An immutable key cannot be lost this way."
```

## mutable_key.kt

```kotlin
data class Cell(var x: Int, var y: Int)

fun main() {
    val seen = HashSet<Cell>()
    val cell = Cell(1, 2)
    seen.add(cell)
    println(seen.contains(cell))
    cell.x = 5
    println(seen.contains(cell))
    println(seen.size)
    println(seen.any { it == cell })
}
```

```output
true
false
1
true
```

```notes
1 = "Both properties are `var`, and both feed `hashCode`."
9 = "The set looks in the slot of the new hash and finds nothing."
11 = "A scan with `==` still finds it: the object never left."
```

## trap-key.kt

{{quiz:c5-trap-1}}
