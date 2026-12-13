+++
title = "Types and control flow"
npc = "Master Heitor Quociente"
hello = [
  "Welcome. In Kotlin every number has a type, and the type decides how far it can go.",
  "Let's walk through the numbers, the characters and the places where a program takes the wrong turn.",
]
after = "Good. Know where a type ends and you will know where your program breaks."

[techniques.int-overflow-is-silent]
name = "`Int` overflow is silent"
desc = "An `Int` that goes past its range wraps around with no error and no warning, and a log with a negative total is how it shows. Use `Long` where a sum can grow."

[techniques.exact-arithmetic-at-the-edges]
name = "Exact arithmetic at the edges"
desc = "Where a number comes from outside, or a result may leave its range, widen with `toLong()` first or use `Math.addExact` and handle the `ArithmeticException`."

[techniques.if-and-when-are-expressions]
name = "`if` and `when` are expressions"
desc = "`if` and `when` give a value. Bind it with `val` instead of assigning in each branch, and use `until` for a range that stops before its end."
+++

# Numbers

- `Int`, `Long`, `Double` and the other number types are separate types. A literal is `Int` or `Double` unless it says otherwise.
- Kotlin does not widen a value you assign: `Int` to `Long` is a call, `toLong()`.
- `toInt()` on a `Double` drops the decimals.

## ideia.md

```md
# Numbers
- Whole numbers are `Byte`, `Short`, `Int` and `Long`. The default is `Int`. A literal too big for an `Int` is a `Long`, and `3L` forces one.
- Decimals are `Float` and `Double`. `2.5` is a `Double`, and `2.5f` is a `Float`.
- An underscore makes a long literal readable: `3_000_000_000L`.
- The type is inferred from the value. An annotation, as in `val hp: Byte = 100`, states it.
- There is no implicit widening. `val big: Long = level` does not compile when `level` is an `Int`.
- Convert with a call: `toLong()`, `toInt()`, `toDouble()`. `2.9.toInt()` is 2: the decimals are dropped, not rounded.
- An operator on a mix of number types gives the wider one: `Int` with `Double` is a `Double`, and `Int` with `Long` is a `Long`.
- See it in Lambdaria: no Kotlin link. Compare Lambdaria's own Rust, where `crates/shared/src/path.rs` converts tile coordinates before doing math. See the Kotlin docs, "Numbers".
```

```notes
5 = "An annotation narrows the type. A `Byte` holds -128 to 127."
6 = "Widening is a visible call. The compiler will not hide it."
7 = "Converting down can lose information, and the call name says so."
```

```panel
kind = "table"
title = "Types to know"
header = ["Type", "Holds"]
rows = [
  ["`Byte`", "-128 to 127"],
  ["`Int`", "about -2.1 billion to 2.1 billion"],
  ["`Long`", "about -9.2e18 to 9.2e18"],
  ["`Double`", "a decimal number"],
]
```

## numbers.kt

```kotlin
fun main() {
    val level = 3
    val hp: Byte = 100
    val coins = 3_000_000_000L
    val pace = 2.5
    val ratio = 1.5f
    val total = level + coins
    val cut = 2.9.toInt()
    val half = level / 2.0
    println("$level $hp $coins $pace $ratio")
    println("$total $cut $half")
}
```

```output
3 100 3000000000 2.5 1.5
3000000003 2 1.5
```

```notes
2 = "No annotation: an integer literal is an `Int`."
3 = "The annotation makes it a `Byte`, which holds up to 127."
4 = "The `L` forces a `Long`. A literal this big would become one anyway."
7 = "An `Int` plus a `Long` is a `Long`: the operator has an overload for the mix."
8 = "Drops the decimals: 2."
9 = "An `Int` divided by a `Double` is a `Double`."
```

## widening.kt

```kotlin
fun main() {
    val level = 3
    val big: Long = level
    println(big)
}
```

```output
widening.kt:3:21: error: initializer type mismatch: expected 'Long', actual 'Int'.
    val big: Long = level
                    ^^^^^
```

```notes
3 = "An `Int` does not become a `Long` on its own. Write `level.toLong()`."
```

# Overflow

- An `Int` has a range, and a result outside it wraps around.
- Nothing warns you: no exception and no message.
- `Math.addExact` throws instead, and a `Long` gives more room.

## ideia.md

```md
# Overflow
- An `Int` holds -2147483648 to 2147483647. `Int.MAX_VALUE` is the top.
- `Int.MAX_VALUE + 1` does not fail. It wraps to `Int.MIN_VALUE`: a wrong number, with no error.
- The symptom is usually a negative total in a report or a log.
- `Math.addExact(a, b)` throws an `ArithmeticException` when the sum does not fit. `multiplyExact` and `toIntExact` do the same.
- Where a sum can grow, widen first with `toLong()`, or keep the whole total in a `Long`.
- Integer division drops the remainder: `7 / 2` is 3, and `-7 / 2` is -3. `%` gives the remainder.
- Order matters: `3 / 4 * 100` is 0, because `3 / 4` is already 0.
- See the Kotlin docs, "Numbers".
```

```notes
3 = "The same wrap happens in a `Long`, only much later."
6 = "Both the exception and the `Long` are visible choices. The silent wrap is the one nobody chose."
8 = "Multiply first and divide last, so the fraction is not lost early."
```

## overflow.kt

```kotlin
fun main() {
    val top = Int.MAX_VALUE
    println(top)
    println(top + 1)
    println(top.toLong() + 1)
    println(Math.addExact(5, 6))
    try {
        Math.addExact(top, 1)
    } catch (e: ArithmeticException) {
        println("caught: ${e.message}")
    }
}
```

```output
2147483647
-2147483648
2147483648
11
caught: integer overflow
```

```notes
4 = "One past the top wraps to the bottom, with no error."
5 = "Widen first and the sum fits."
6 = "When the sum fits, `addExact` gives it."
8 = "This one does not fit, so it throws."
```

## division.kt

```kotlin
fun main() {
    println(7 / 2)
    println(7 % 2)
    println(-7 / 2)
    println(7.0 / 2)
    println(7 / 2.0)
    val percent = 3 / 4 * 100
    val exact = 3 * 100 / 4
    println("$percent $exact")
}
```

```output
3
1
-3
3.5
3.5
0 75
```

```notes
2 = "Two `Int`s give an `Int`: the remainder is dropped."
4 = "Division rounds toward zero, not down."
7 = "`3 / 4` is 0 before the `* 100` runs."
8 = "Multiply first, then divide: 75."
```

## incidente-total.log

{{quiz:c2-incident-1}}

## armadilha-soma.kt

{{quiz:c2-trap-1}}

# Char and String

- A `String` is read by index, from 0. An index past the end throws.
- A `Char` is not a number. `'7'` is a character with the code 55.
- Strings compare by character code, so uppercase comes before lowercase.

## ideia.md

```md
# Char and String
- `word[0]` is the first character and `word[word.length - 1]` the last. `word[word.length]` throws a `StringIndexOutOfBoundsException`.
- A `Char` is written in single quotes. It is a character, not an `Int`.
- `digit.code` is the numeric code of `'7'`, which is 55. `digit.digitToInt()` is the digit, 7.
- `'a' + 1` is `'b'`: a `Char` plus an `Int` is a `Char`. `'d' - 'a'` is 3, an `Int`.
- `'a' == 97` does not compile. A `Char` and an `Int` are different types.
- `<` and `>` on strings compare character by character, by code. `"Zebra" < "apple"` is true.
- For a case-insensitive order, compare `lowercase()` copies, or use `ignoreCase = true`.
- See the Kotlin docs, "Strings".
```

```notes
4 = "Never sum `.code` to get digits: each one carries 48 extra."
6 = "A `Char` and an `Int` never compare without a conversion."
7 = "Capital letters have smaller codes than lowercase ones."
```

## characters.kt

```kotlin
fun main() {
    val word = "Lambdaria"
    val first = word[0]
    val last = word[word.length - 1]
    val digit = '7'
    println("$first $last ${word.length}")
    println("${digit.code} ${digit.digitToInt()}")
    println('a' + 1)
    println('d' - 'a')
    println("apple" < "banana")
    println("Zebra" < "apple")
}
```

```output
L a 9
55 7
b
3
true
true
```

```notes
3 = "Index 0 is the first character."
4 = "The last index is the length minus one."
7 = "55 is the code of the character `'7'`. 7 is the digit."
8 = "A `Char` plus an `Int` is the character that many places on."
9 = "Two `Char`s subtract to an `Int`."
11 = "Uppercase `Z` is code 90. Lowercase `a` is 97."
```

## char_number.kt

```kotlin
fun main() {
    val letter = 'a'
    val code: Int = letter
    println(letter == 97)
}
```

```output
char_number.kt:3:21: error: initializer type mismatch: expected 'Int', actual 'Char'.
    val code: Int = letter
                    ^^^^^^
char_number.kt:4:13: error: operator '==' cannot be applied to 'Char' and 'Int'.
    println(letter == 97)
            ^^^^^^^^^^^^
```

```notes
3 = "A `Char` is not an `Int`. Ask for `letter.code`."
4 = "Comparing a `Char` with an `Int` is refused too."
```

## incidente-ordem.log

{{quiz:c3-incident-1}}

## armadilha-indice.kt

{{quiz:c3-trap-1}}

# Expressions

- `if` and `when` give a value, so they can sit on the right of a `val`.
- `1..4` includes 4, and `1 until 4` stops before it.
- `downTo` and `step` change the walk, and a label lets `break` leave an outer loop.

## ideia.md

```md
# Expressions
- `val s = if (hp > 50) "strong" else "weak"` is an expression. Both branches give a value, and `else` is required.
- `when (hp) { 0 -> "none"; in 1..30 -> "low"; else -> "high" }` picks the first match. With a subject, a branch can be a value or a range.
- `when { ... }` with no subject tests conditions, one per branch.
- `for (i in 1..4)` walks 1, 2, 3 and 4. `1 until 4` walks 1, 2 and 3: the end is out.
- `0..list.size` walks one index too many. Use `0 until list.size`, or `list.indices`.
- `10 downTo 1 step 3` counts down: 10, 7, 4, 1.
- A label, as in `outer@`, lets `break@outer` or `continue@outer` act on an outer loop.
- See the Kotlin docs, "Control flow".
```

```notes
5 = "`..` includes both ends. This is where the off-by-one comes from."
6 = "`indices` is the safe way to walk every valid index."
7 = "`downTo` goes down, and `step` sets the gap."
```

## expressions.kt

```kotlin
fun describe(hp: Int): String = when {
    hp <= 0 -> "down"
    hp in 1..30 -> "weak"
    else -> "ok"
}

fun main() {
    val hp = 35
    val state = if (hp > 50) "strong" else "weak"
    val kind = when (hp) {
        0 -> "none"
        in 1..30 -> "low"
        else -> "high"
    }
    var sum = 0
    for (tile in 1..4) sum += tile
    for (i in 0 until 3) print("$i,")
    println()
    for (i in 10 downTo 1 step 3) print("$i,")
    println()
    outer@ for (row in 0 until 3) {
        for (col in 0 until 3) {
            if (row * col == 2) {
                println("found $row,$col")
                break@outer
            }
        }
    }
    println("$state $kind $sum ${describe(hp)}")
}
```

```output
0,1,2,
10,7,4,1,
found 1,2
weak high 10 ok
```

```notes
1 = "A single expression as the body: `when` gives the return value."
9 = "`if` gives a value, so the result goes straight into `state`."
10 = "`when` with a subject: values and ranges as branches."
16 = "`1..4` includes 4: 1 + 2 + 3 + 4."
17 = "`until` stops before 3: 0, 1 and 2."
19 = "Counts down by 3."
25 = "Leaves the outer loop, not only the inner one."
```

## incidente-intervalo.log

{{quiz:c4-incident-1}}

# Extra: unsigned types and Unit

- `UInt`, `UByte` and the other unsigned types start at 0 and wrap too.
- An unsigned literal ends in `u`.
- A function with no result returns `Unit`, a real value.

## ideia.md

```md
# Unsigned types and Unit
- `UByte`, `UShort`, `UInt` and `ULong` hold only 0 and up. A literal ends in `u`: `200u`.
- A `UByte` holds 0 to 255, and a `UInt` goes to 4294967295.
- Subtracting past zero wraps to the top: `3u - 5u` is 4294967294. There is no negative.
- Converting back is a call too: `sum.toUByte()` keeps the low 8 bits.
- A function with a block body and no `: Type` returns `Unit`. The compiler adds it.
- `Unit` is an object, not nothing. Assign a call to a `val` and it prints as `kotlin.Unit`.
- A function that ends in a statement gives `Unit`, so an `Int` result needs an explicit `return` or `=`.
- See the Kotlin docs, "Unsigned integer types".
```

```notes
4 = "Below zero there is no negative: the count wraps to the top."
7 = "`Unit` is a value. Printing it shows its name."
```

## unsigned.kt

```kotlin
fun main() {
    val small: UByte = 200u
    val sum = small + 100u
    val wrapped = sum.toUByte()
    val big = 4_000_000_000u
    val low = 3u - 5u
    println("$sum $wrapped")
    println("$big $low")
}
```

```output
300 44
4000000000 4294967294
```

```notes
3 = "A `UByte` plus a `UInt` is a `UInt`: 300 fits."
4 = "Back to a `UByte`: only the low 8 bits stay, so 300 becomes 44."
6 = "Below zero it wraps to the top of a `UInt`."
```

## unit_value.kt

```kotlin
fun greet(name: String) {
    println("hello, $name")
}

fun main() {
    val result = greet("Lambdaria")
    println(result)
    println(result is Unit)
}
```

```output
hello, Lambdaria
kotlin.Unit
true
```

```notes
1 = "No return type: it is `Unit`."
6 = "The call has a value, and it is `Unit`."
```
