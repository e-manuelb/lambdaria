+++
title = "Collections"
npc = "Master Berenice Estante"
hello = [
  "Come in, and mind the shelves. Everything you will ever carry is a collection of something.",
  "The trick is knowing who may change it. Let's learn to say that in the type.",
]
after = "Well done. Now your lists change only when you mean them to."

[techniques.expose-list-keep-mutable-private]
name = "Expose `List`, keep `MutableList` private"
desc = "A class keeps its `MutableList` in a `private` property and shows the world a `List`. Callers can read it, and only the class decides when it changes."

[techniques.read-only-is-not-immutable]
name = "Read-only is not immutable"
desc = "A `List` only stops you from changing it through that name. If another name points at the same list, it can still change, so hand out a copy with `toList()` when callers need a fixed picture."

[techniques.getorput-instead-of-check-then-put]
name = "`getOrPut` instead of check-then-put"
desc = "To create a value on first use, ask `getOrPut(key) { ... }`: one call finds the value, or builds it, stores it and returns it. `getOrElse` stores nothing."
+++

# List, Set and Map

- `List` keeps order and allows repeats, `Set` has no repeats, `Map` pairs keys with values.
- `listOf`, `setOf` and `mapOf` give read-only collections.
- `mutableListOf`, `mutableSetOf` and `mutableMapOf` give ones that can change.

## ideia.md

```md
# List, Set and Map
- A `List` keeps the order you gave and allows repeats. A `Set` holds no repeats. A `Map` pairs each key with one value.
- `listOf`, `setOf` and `mapOf` build read-only collections: you can read them, and there is no `add` to call.
- `mutableListOf`, `mutableSetOf` and `mutableMapOf` build `MutableList`, `MutableSet` and `MutableMap`, which can change.
- A map read with `[key]` is nullable, because the key may be missing.
- `add` on a `MutableSet` says whether the element was new.
- Type a value as the read-only kind when nobody should change it.
- See the Kotlin docs, "Collections overview".
```

```notes
4 = "The type says who may change it."
5 = "The same nullable result as any lookup that can miss."
6 = "A repeat does not enter a set, and the answer tells you so."
```

## bag.kt

```kotlin
fun main() {
    val items: List<String> = listOf("rope", "lantern", "rope")
    val unique: Set<String> = setOf("rope", "lantern", "rope")
    val stock: Map<String, Int> = mapOf("rope" to 2, "lantern" to 1)
    println(items.size)
    println(unique.size)
    println(stock["rope"])
    println(stock["torch"])
    val bag: MutableList<String> = mutableListOf("rope")
    bag.add("torch")
    bag.removeAt(0)
    println(bag)
    val ids = mutableSetOf(3, 5)
    println(ids.add(5))
    println(ids.add(7))
    val ledger = mutableMapOf("rope" to 2)
    ledger["torch"] = 1
    println(ledger)
}
```

```output
3
2
2
null
[torch]
false
true
{rope=2, torch=1}
```

```notes
2 = "A read-only `List`: three entries, one repeated."
3 = "The set drops the repeat."
8 = "A key that is not there gives `null`."
9 = "A `MutableList` is the one that can grow and shrink."
14 = "Already in the set: `false`."
17 = "A map written with `[key] = value`."
```

## no_add.kt

```kotlin
fun main() {
    val items: List<String> = listOf("rope", "lantern")
    items.add("torch")
}
```

```output
no_add.kt:3:11: error: unresolved reference 'add' on receiver of type 'List<String>'.
    items.add("torch")
          ^^^
```

```notes
3 = "A `List` has no `add`: the compiler stops here."
```

# Read-only is not immutable

- A `List` is a read-only way to look, not a frozen list.
- Returning your own `MutableList` as a `List` hands out a live view.
- Keep it `private`, and copy for a fixed picture.

## ideia.md

```md
# Read-only is not immutable
- A `List` has no `add`, but it is only a way to look. Another name for the same list may still change it.
- A class that returns its own list typed as `List` hands out a live view: later changes show up for every caller.
- A cast back, such as `seen as MutableList<String>`, reaches the changing methods.
- Keep the `MutableList` `private` and expose a `List`.
- For a fixed picture, return a copy with `toList()`.
- A getter that returns the `MutableList` itself lets any caller empty it.
- See the Kotlin docs, "Collections overview".
```

```notes
2 = "Read-only describes the name you hold, not the list."
3 = "No copy was made: the caller and the class share one list."
7 = "The getter hands out the real thing."
```

## leak.kt

```kotlin
class Party {
    private val members = mutableListOf("Ana", "Bo")
    val roster: List<String> get() = members

    fun join(name: String) {
        members.add(name)
    }
}

fun main() {
    val party = Party()
    val seen = party.roster
    println(seen)
    party.join("Cy")
    println(seen)
    (seen as MutableList<String>).add("Dee")
    println(party.roster)
    val frozen = party.roster.toList()
    party.join("Eli")
    println(frozen)
}
```

```output
[Ana, Bo]
[Ana, Bo, Cy]
[Ana, Bo, Cy, Dee]
[Ana, Bo, Cy, Dee]
```

```notes
2 = "The only changeable list, kept private."
3 = "Typed as `List`, but it is the same object."
12 = "`seen` is a read-only name for the live list."
14 = "The class changed its list, and `seen` shows it."
16 = "A cast back reaches `add` on the same list."
18 = "`toList()` takes a copy of the list as it is now."
20 = "`Eli` joined later, and the copy did not follow."
```

## incident-list.log

{{quiz:c2-incident-1}}

## trap-getter.kt

{{quiz:c2-trap-1}}

# Building collections

- `buildList { ... }` fills a list inside braces and gives it back read-only.
- `getOrElse` returns a default and stores nothing.
- `getOrPut` returns the stored value, or builds, stores and returns one.

## ideia.md

```md
# Building collections
- `listOf(...)` builds a read-only list from values you have. `buildList { ... }` fills one inside braces and gives it back as a read-only `List`.
- `mutableMapOf<K, V>()` starts an empty map you fill later.
- `map.getOrElse(key) { default }` gives the default when the key is missing, and stores nothing.
- `map.getOrPut(key) { value }` gives the stored value, or runs the block, stores the result and gives it back.
- To make a group on first use, write `groups.getOrPut(key) { mutableListOf() }.add(item)`.
- Checking the key, then putting, then reading again takes three steps, and each one can go wrong.
- The braces hold code that runs only when it is needed.
- See the Kotlin docs, "Collections overview".
```

```notes
3 = "The type of the empty map says what a group looks like."
4 = "A default that is not stored: the map stays as it was."
6 = "One call finds or creates the group, and the group is stored."
```

## build.kt

```kotlin
fun main() {
    val base = listOf(1, 2, 3)
    val framed = buildList {
        add(0)
        addAll(base)
        add(base.size)
    }
    println(framed)
    val stock = mutableMapOf("rope" to 2)
    println(stock.getOrElse("torch") { 0 })
    println(stock)
    val crates = mutableMapOf<String, MutableList<String>>()
    crates.getOrPut("north") { mutableListOf() }.add("rope")
    crates.getOrPut("north") { mutableListOf() }.add("lamp")
    crates.getOrPut("south") { mutableListOf() }.add("net")
    println(crates)
}
```

```output
[0, 1, 2, 3, 3]
0
{rope=2}
{north=[rope, lamp], south=[net]}
```

```notes
4 = "Inside the braces, `add` fills the list being built."
10 = "A missing key gives the default: `0`."
11 = "The map has no `torch`: nothing was stored."
13 = "The first call builds the `north` group."
14 = "The second finds it and adds to the same list."
```

## lost.kt

```kotlin
fun main() {
    val crates = mutableMapOf<String, MutableList<String>>()
    crates.getOrElse("north") { mutableListOf() }.add("rope")
    println(crates)
    println(crates.size)
    crates.getOrPut("north") { mutableListOf() }.add("rope")
    println(crates)
}
```

```output
{}
0
{north=[rope]}
```

```notes
3 = "The default list is new, and the map never keeps it."
4 = "The `rope` went into a list nobody holds, and the map is still empty."
6 = "`getOrPut` stores the list, so the item stays."
```

## incident-routes.log

{{quiz:c3-incident-1}}

# Order in collections

- A `List` keeps the order you gave, and a map built with `mapOf` keeps insertion order.
- `sortedMapOf` keeps keys sorted, and `sortedBy` sorts a list by a key.
- The order of a `HashMap` is not a promise.

## ideia.md

```md
# Order in collections
- A `List` keeps the order you gave. `mapOf` and `setOf` keep insertion order too.
- `sortedMapOf` keeps its keys sorted, whatever the order you gave. `toSortedMap()` turns any map into one.
- `sortedBy { ... }` returns a new list ordered by a key you compute. Items with equal keys keep their old order.
- `sorted()` orders by the items themselves.
- A `HashMap` (such as `hashMapOf`) promises no order: it may change between runs and versions. Do not print it or test against it.
- If order matters to a reader, make it explicit: sort, or pick a map that says what its order is.
- See the Kotlin docs, "Collections overview".
```

```notes
2 = "The order comes from how the map was built."
4 = "A new list: the original is not changed."
7 = "Sort first, and the order is a fact."
```

## order.kt

```kotlin
fun main() {
    val tags = mapOf("b" to 2, "a" to 1, "c" to 3)
    println(tags)
    val sorted = sortedMapOf("b" to 2, "a" to 1, "c" to 3)
    println(sorted)
    println(tags.toSortedMap())
    val names = listOf("Moss", "Ember", "Ivy", "Rook")
    println(names.sortedBy { it.length })
    println(names.sorted())
    val scattered = hashMapOf("b" to 2, "a" to 1, "c" to 3)
    println(scattered.toSortedMap())
}
```

```output
{b=2, a=1, c=3}
{a=1, b=2, c=3}
{a=1, b=2, c=3}
[Ivy, Moss, Rook, Ember]
[Ember, Ivy, Moss, Rook]
{a=1, b=2, c=3}
```

```notes
3 = "Insertion order: `b`, `a`, `c`."
5 = "Keys come out sorted."
8 = "`it` is each name here. `Moss` stays before `Rook`: equal lengths keep their order."
11 = "Sort a hash map before showing it."
```

## incident-export.log

{{quiz:c4-incident-1}}

# Extra: ArrayDeque and choosing

- `ArrayDeque` adds and removes at both ends.
- `removeFirstOrNull` answers `null` for an empty deque.
- Pick the collection by the question you will ask it.

## ideia.md

```md
# Extra: ArrayDeque and choosing
- `ArrayDeque` adds and removes at both ends: `addFirst`, `addLast`, `removeFirst`, `removeLast`.
- A queue is `addLast` in and `removeFirst` out. A stack is `addLast` in and `removeLast` out.
- `removeFirst()` on an empty deque throws a `NoSuchElementException`. `removeFirstOrNull()` gives `null`.
- Taking from the front of a long `MutableList` shifts every other item. A deque does not.
- Pick by the question: order and repeats, `List`. Is it in? `Set`. Find by key, `Map`. Both ends, `ArrayDeque`. Keys in order, a sorted map.
- `toSet()` drops repeats and keeps the first-seen order.
- See the Kotlin docs, "Collections overview".
```

```notes
4 = "An empty deque is a failure for one call, and a `null` for the other."
6 = "The choice follows the question you ask most."
```

## queue.kt

```kotlin
fun main() {
    val line = ArrayDeque<String>()
    line.addLast("Ana")
    line.addLast("Bo")
    line.addFirst("Cy")
    println(line)
    println(line.removeFirst())
    println(line.removeLast())
    println(line)
    println(line.removeFirstOrNull())
    println(line.removeFirstOrNull())
}
```

```output
[Cy, Ana, Bo]
Cy
Bo
[Ana]
Ana
null
```

```notes
5 = "`Cy` jumps to the front."
7 = "The front leaves first."
8 = "The back leaves from the other side."
11 = "Empty now: `null`, no failure."
```

## choose.kt

```kotlin
fun main() {
    val seen = listOf(3, 1, 3, 2, 1)
    val once = seen.toSet()
    println(once)
    println(3 in once)
    println(seen.distinct().size == once.size)
    val empty = ArrayDeque<Int>()
    println(empty.firstOrNull())
    println(empty.removeFirst())
}
```

```output
[3, 1, 2]
true
true
null
Exception in thread "main" java.util.NoSuchElementException: ArrayDeque is empty.
	at kotlin.collections.ArrayDeque.removeFirst(ArrayDeque.kt:147)
	at ChooseKt.main(choose.kt:9)
	at ChooseKt.main(choose.kt)
```

```notes
4 = "First-seen order survives: `3`, `1`, `2`."
5 = "A membership test is what a set is for."
9 = "The throwing form, on an empty deque."
```
