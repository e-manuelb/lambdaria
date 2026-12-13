+++
title = "Hello, Kotlin"
npc = "Master Kotlina"
hello = ["Let's compile the first program."]
after = "Now you compile and run Kotlin."
+++

# First programs

- A `.kt` file with `fun main` becomes a program.

## hello.kt

```kotlin
fun main() {
    val name = "Kotlin"
    val year = 2016
    println("Hello, $name!")
    println("Stable since $year, ${2026 - year} years ago.")
}
```

```output
Hello, Kotlin!
Stable since 2016, 10 years ago.
```

## stock.kt

```kotlin
fun take(stock: Int, amount: Int): Int {
    check(amount <= stock) { "only $stock left, asked for $amount" }
    return stock - amount
}

fun main() {
    var stock = 5
    stock = take(stock, 3)
    println("stock = $stock")
    stock = take(stock, 4)
    println("stock = $stock")
}
```

```output
stock = 2
Exception in thread "main" java.lang.IllegalStateException: only 2 left, asked for 4
	at StockKt.take(stock.kt:2)
	at StockKt.main(stock.kt:10)
	at StockKt.main(stock.kt)
```

## price.kt

```kotlin
fun main() {
    val price = 10
    price = 12
    val coupon: String? = null
    println(coupon.length)
}
```

```output
price.kt:3:5: error: 'val' cannot be reassigned.
    price = 12
    ^^^^^
price.kt:5:19: error: unsafe call on receiver of nullable type 'String?'. Consider using a safe call '?.' or non-null asserted call '!!.'.
    println(coupon.length)
                  ^
```
