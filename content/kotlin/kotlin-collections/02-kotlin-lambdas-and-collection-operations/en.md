+++
title = "Lambdas and collection operations"
npc = "Master Ivo Dobra"
hello = [
  "Welcome to the counting house. Here nobody writes a loop for a job a single word can do.",
  "A lambda is a small function you hand to another one. Let me show you what a list can do once it has one.",
]
after = "Good. Say what you want from the list, and let the library walk it."

[techniques.group-by-over-manual-map]
name = "`groupBy` instead of a hand-filled map"
desc = "To sort a list into buckets by a key, call `groupBy`. It gives the map of key to list in one line, with no mutable map and no check for a missing bucket."

[techniques.fold-for-an-accumulated-value]
name = "`fold` for an accumulated value"
desc = "When a result grows as you walk a list, use `fold` with a start value. The running value is the lambda's first parameter, and it may have another type than the elements."

[techniques.named-function-references]
name = "References to named functions"
desc = "When a function already does the job, pass `::name` instead of wrapping it in a lambda. Keep the lambda for a body that is new."
+++

# Function types and lambdas

- A function is a value, and its type lists what goes in and what comes out.
- A lambda is a function written in place, with `it` for a single parameter.
- A lambda that comes last goes after the parentheses.

## ideia.md

```md
# Function types and lambdas
- A function is a value too. Its type lists the parameters and the result: `(Int) -> Int`.
- A lambda is a function written in place: `{ n -> n * 2 }`. Its last expression is the result, with no `return`.
- With one parameter you may skip the name and write `it`: `{ it * 2 }`.
- If the last parameter of a function is itself a function, the lambda goes after the parentheses. That is a trailing lambda, as in `repeat(2) { ... }`.
- When the lambda is the only argument, the parentheses go away: `prices.map { it + 5 }`.
- Use `it` for short bodies. Name the parameter when the body grows, so the reader can follow it.
- See the Kotlin docs, "Higher-order functions and lambdas".
```

```notes
3 = "The last expression is the result."
5 = "A trailing lambda goes after the parentheses."
6 = "With one argument, the parentheses disappear."
```

## lambdas.kt

```kotlin
fun main() {
    val twice: (Int) -> Int = { n -> n * 2 }
    val greet = { name: String -> "hello, $name" }
    val addTax: (Int, Int) -> Int = { price, rate -> price + price * rate / 100 }
    println(twice(21))
    println(greet("Mira"))
    println(addTax(200, 15))
    val prices = listOf(40, 15, 90)
    println(prices.map { it + 5 })
    repeat(2) { round -> println("round $round") }
    println(prices.any { it > 80 })
}
```

```output
42
hello, Mira
230
[45, 20, 95]
round 0
round 1
true
```

```notes
2 = "The type on the left says what goes in and what comes out."
3 = "With no declared type, the parameter needs its own type."
4 = "Two parameters, one result."
9 = "`it` names the single parameter."
10 = "A trailing lambda, with a parameter name of your own."
```

# map, filter, flatMap and first

- `map` gives one result per element, and `filter` keeps the matches.
- `flatMap` joins the lists a lambda gives into one list.
- `first` throws when nothing matches, and `firstOrNull` gives `null`.

## ideia.md

```md
# map, filter, flatMap and first
- `map` builds a new list with one result per element, taken from the lambda.
- `filter` keeps the elements for which the lambda gives `true`. The original list stays as it was.
- `flatMap` runs a lambda that gives a list for each element, then joins all of them into one flat list.
- `first { ... }` gives the first element that matches. If none matches, it throws a `NoSuchElementException`.
- `firstOrNull { ... }` gives `null` instead, so the caller must handle the missing case, often with `?:`.
- `first()` with no lambda throws on an empty list too. When a list may be empty, choose `firstOrNull`.
- See the Kotlin docs, "Collection transformation operations".
```

```notes
5 = "`first` throws when nothing matches."
6 = "`firstOrNull` gives `null`, and the caller decides."
7 = "An empty list is a miss too."
```

## orders.kt

```kotlin
class Order(val table: Int, val dishes: List<String>)

fun main() {
    val orders = listOf(
        Order(1, listOf("soup", "bread")),
        Order(2, listOf("stew")),
        Order(3, emptyList()),
    )
    val tables = orders.map { it.table }
    val served = orders.filter { it.dishes.isNotEmpty() }
    val dishes = orders.flatMap { it.dishes }
    println(tables)
    println(served.size)
    println(dishes)
    println(orders.first { it.table > 1 }.table)
    println(orders.firstOrNull { it.table > 5 })
    println(orders.firstOrNull { it.table > 5 }?.table ?: -1)
}
```

```output
[1, 2, 3]
2
[soup, bread, stew]
2
null
-1
```

```notes
9 = "`map` gives one table number per order."
10 = "`filter` keeps the orders with a dish."
11 = "`flatMap` joins the dish lists into one."
15 = "`first` finds the first match, and this one exists."
16 = "No table is above 5, so `firstOrNull` gives `null`."
17 = "`?:` turns the missing case into a value."
```

## first_crash.kt

```kotlin
fun main() {
    val orders = listOf("soup", "stew")
    val late = orders.filter { it.length > 8 }
    println(late.first())
}
```

```output
Exception in thread "main" java.util.NoSuchElementException: List is empty.
	at kotlin.collections.CollectionsKt___CollectionsKt.first(_Collections.kt:226)
	at First_crashKt.main(first_crash.kt:4)
	at First_crashKt.main(first_crash.kt)
```

```notes
3 = "No order is that long, so `late` is empty."
4 = "`first` on an empty list throws."
```

## incident-first.log

{{quiz:c2-incident-1}}

## trap-first.kt

{{quiz:c2-trap-1}}

# fold, groupBy, associate and partition

- `sumOf` adds up what the lambda gives for each element.
- `fold` walks the list with a running value, and `groupBy` sorts it into buckets.
- `associate` builds a map, and `partition` splits a list in two.

## ideia.md

```md
# fold, groupBy, associate and partition
- `sumOf { ... }` adds up what the lambda gives for each element. It is the short form of the most common sum.
- `fold(start) { acc, item -> ... }` walks the list with a running value. It begins at `start`, and each call gives the next value. The last one is the result.
- The running value may have another type than the elements: fold sales into a `String` or a `Map`.
- `groupBy { ... }` gives a `Map` from each key to the list of elements with that key. It replaces a loop that fills a mutable map by hand.
- `mapValues` turns each list of a grouped map into one value, such as a total.
- `associate { key to value }` builds a `Map` with one entry per element. A repeated key keeps the last value.
- `partition { ... }` splits a list in two at once: the elements that match, and the rest.
- Compare Lambdaria's Rust: the iterator chains in `crates/content/src/check.rs`, such as `.iter().filter(...)` and `.map(...)`, say the same thing: describe the step, and let the library do the walking.
- See the Kotlin docs, "Collection transformation operations".
```

```notes
3 = "`fold` needs a start value, and the lambda gives the next one."
5 = "`groupBy` replaces the hand-filled map."
7 = "A repeated key keeps the last value."
```

```panel
kind = "table"
title = "Collection operations"
header = ["Call", "Gives"]
rows = [
  ["`sumOf { ... }`", "the sum of a number per element"],
  ["`fold(start) { acc, x -> ... }`", "one accumulated value"],
  ["`groupBy { ... }`", "a map from key to list"],
  ["`associate { k to v }`", "a map, one entry per element"],
  ["`partition { ... }`", "two lists: matches and the rest"],
]
```

## ledger.kt

```kotlin
class Sale(val shop: String, val amount: Int)

fun main() {
    val sales = listOf(Sale("north", 30), Sale("south", 20), Sale("north", 50), Sale("east", 10))
    println(sales.sumOf { it.amount })
    println(sales.fold(100) { acc, sale -> acc - sale.amount })
    val initials = sales.fold("") { acc, sale -> acc + sale.shop.first() }
    println(initials)
    val manual = mutableMapOf<String, MutableList<Sale>>()
    for (sale in sales) {
        manual.getOrPut(sale.shop) { mutableListOf() }.add(sale)
    }
    val grouped = sales.groupBy { it.shop }
    println(manual.keys == grouped.keys)
    println(grouped.mapValues { entry -> entry.value.sumOf { it.amount } })
}
```

```output
110
-10
nsne
true
{north=80, south=20, east=10}
```

```notes
5 = "`sumOf` adds the amount of each sale."
6 = "`fold` starts at 100 and takes each amount off."
7 = "The running value can be a `String`."
9 = "The long way: a mutable map filled by hand."
13 = "`groupBy` does the same in one line."
14 = "Same keys, same order."
15 = "`mapValues` turns each list into a total."
```

## split.kt

```kotlin
class Sale(val shop: String, val amount: Int)

fun main() {
    val sales = listOf(Sale("north", 30), Sale("south", 20), Sale("north", 50), Sale("east", 10))
    val (big, small) = sales.partition { it.amount >= 30 }
    println("${big.size} big, ${small.size} small")
    val byShop = sales.associate { it.shop to it.amount }
    println(byShop)
}
```

```output
2 big, 2 small
{north=50, south=20, east=10}
```

```notes
5 = "`partition` gives two lists at once."
7 = "The second north sale replaces the first: the last value stays."
```

# Function references and captured variables

- `::name` passes a function you already wrote.
- A lambda captures a `var` itself, not a copy of it.
- A lambda with a side effect gives a different answer on each call.

## ideia.md

```md
# Function references and captured variables
- `::isBig` is a reference to a function you already wrote. `prices.filter(::isBig)` works like `prices.filter { isBig(it) }`.
- A reference to a member names the type: `String::length`, `String::uppercase`. The element is the receiver.
- Use a reference when the function already has a good name. Use a lambda when the body is a new idea.
- A lambda can read and change a `var` of the code around it. It captures the variable itself, not a copy of its value.
- So a lambda with a side effect gives a different result each time it runs.
- Calling it twice in one expression runs the side effect twice. Call it once and keep the result in a `val`.
- See the Kotlin docs, "Higher-order functions and lambdas".
```

```notes
2 = "The function is passed by name, with no wrapper."
5 = "A lambda changes the variable itself."
7 = "Two calls, two side effects."
```

## refs.kt

```kotlin
fun isBig(price: Int) = price > 50

fun main() {
    val prices = listOf(40, 15, 90, 70)
    println(prices.filter(::isBig))
    val names = listOf("ash", "birch")
    println(names.map(String::length))
    println(names.map(String::uppercase))
    names.forEach(::println)
}
```

```output
[90, 70]
[3, 5]
[ASH, BIRCH]
ash
birch
```

```notes
5 = "`::isBig` replaces `{ isBig(it) }`."
7 = "`String::length` is called on each name."
9 = "`::println` receives each element."
```

## capture.kt

```kotlin
fun main() {
    val prices = listOf(40, 15, 90)
    var count = 0
    prices.forEach { if (it > 30) count++ }
    println(count)
    var fee = 0
    val charge = { fee += 10; fee }
    val bill = charge() + charge()
    println(bill)
    println(fee)
}
```

```output
2
30
20
```

```notes
4 = "The lambda changes `count`, the variable itself."
7 = "Each call adds 10 to `fee`."
8 = "Two calls in one line: the side effect runs twice."
10 = "`fee` is 20, because it changed twice."
```

## incident-capture.log

{{quiz:c4-incident-1}}

# Extra: your own higher-order functions

- A function that takes a function, or gives one back, is a higher-order function.
- When the function parameter comes last, the caller can use a trailing lambda.
- A returned lambda keeps the values it needs.

## ideia.md

```md
# Extra: your own higher-order functions
- A function that takes a function, or gives one back, is a higher-order function.
- Put the function parameter last: `fun applyTwice(n: Int, step: (Int) -> Int)`. The caller can then use a trailing lambda.
- A function can give a lambda back. The lambda keeps alive the values it uses, such as `percent`, after the call ends.
- Each call of `discount(10)` builds its own function, with its own `percent`.
- A function value is an ordinary value: it fits in a `val`, in a list and in a `Map`.
- See the Kotlin docs, "Higher-order functions and lambdas".
```

```notes
3 = "The lambda keeps `percent` after the call returns."
4 = "Each call makes a new function."
```

## higher.kt

```kotlin
fun applyTwice(n: Int, step: (Int) -> Int): Int = step(step(n))

fun discount(percent: Int): (Int) -> Int = { price -> price - price * percent / 100 }

fun main() {
    println(applyTwice(3) { it * 2 })
    val tenOff = discount(10)
    val halfOff = discount(50)
    println(tenOff(200))
    println(halfOff(200))
    println(listOf(100, 40).map(tenOff))
    val rules = mapOf("sale" to halfOff, "club" to tenOff)
    println(rules.getValue("club")(80))
}
```

```output
12
180
100
[90, 36]
72
```

```notes
1 = "The last parameter is a function, so a trailing lambda fits."
3 = "The result is a function type, and the lambda keeps `percent`."
7 = "Each call builds its own function."
12 = "Functions are values, so they fit in a map."
```

## incident-retry.log

{{quiz:c5-incident-1}}
