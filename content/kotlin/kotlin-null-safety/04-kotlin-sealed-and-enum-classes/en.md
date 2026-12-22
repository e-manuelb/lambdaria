+++
title = "Sealed and enum classes"
npc = "Master Orsolya Cais"
hello = [
  "Welcome to the sorting hall. Every parcel here has a lane, and a parcel with no lane is a problem.",
  "A good type lists every case it can be, and makes the compiler count them for you.",
]
after = "Good. When the list of cases is closed, a new case cannot slip past unseen."

[techniques.sealed-over-status-strings]
name = "Sealed instead of a status string"
desc = "Model the states of a thing as a sealed type whose cases carry their own data. A string plus nullable fields lets code write states that must not exist."

[techniques.when-without-else]
name = "when without else over sealed types"
desc = "Leave `else` out of a `when` on a sealed type or an enum. The compiler then refuses the code when a new case appears, instead of sending it to a default."

[techniques.enums-carry-data]
name = "Enums that carry data"
desc = "For a fixed set of constants, give the enum properties and functions, and read all of them from `entries`. Do not keep a parallel table of names and numbers."
+++

# Enum classes

- An enum class is a fixed set of constants, and each one may carry properties.
- `entries` lists them in declaration order.
- An enum may have functions, and `valueOf` finds a constant by name.

## ideia.md

```md
# Enum classes
- `enum class Shipping { STANDARD, EXPRESS }` declares a fixed set of constants. No other value of the type exists.
- Each constant may carry data: the constructor parameters come after its name, `EXPRESS("express", 2)`.
- An enum may have functions. A `;` ends the list of constants when members follow.
- `entries` is the list of all constants, in the order written. It replaces the older `values()`.
- Every constant has a `name` and an `ordinal`, its position. `valueOf("EXPRESS")` finds one by name, and throws if none matches.
- Put the data in the enum, not in a table beside it: a new constant then brings its own data.
- See the Kotlin docs, "Enum classes".
```

```notes
3 = "Each constant calls the constructor, so data and constant stay together."
5 = "`entries` is a list, so `filter` and `map` work on it."
```

## shipping.kt

```kotlin
enum class Shipping(val label: String, val days: Int, val fee: Int) {
    STANDARD("standard", 5, 0),
    EXPRESS("express", 2, 15),
    OVERNIGHT("overnight", 1, 30);

    fun isFasterThan(other: Shipping) = days < other.days
}

fun main() {
    for (option in Shipping.entries) {
        println("${option.name}: ${option.label}, ${option.days} days, fee ${option.fee}")
    }
    val chosen = Shipping.valueOf("EXPRESS")
    println("${chosen.ordinal} ${chosen.isFasterThan(Shipping.STANDARD)}")
    println(Shipping.entries.filter { it.fee < 20 })
}
```

```output
STANDARD: standard, 5 days, fee 0
EXPRESS: express, 2 days, fee 15
OVERNIGHT: overnight, 1 days, fee 30
1 true
[STANDARD, EXPRESS]
```

```notes
1 = "The header lists the data every constant carries."
4 = "The `;` closes the constants, and the members follow."
10 = "`entries` gives the constants in the order written."
13 = "`valueOf` finds a constant by its name."
14 = "`ordinal` is the position, counted from 0."
15 = "The default `toString` of a constant is its `name`."
```

## incident-shipping.log

{{quiz:c1-incident-1}}

# Sealed classes and interfaces

- A sealed type lists all its direct subtypes, and they live in the same package and module.
- Each case may carry its own data.
- Cases are classes, data classes or objects.

## ideia.md

```md
# Sealed classes and interfaces
- `sealed interface Payment` declares a type that only the declaring module can extend. All direct subtypes are known at compile time.
- Each subtype is a class of its own, so each case carries different data. A `data object` is a case with no data.
- An enum has one instance per constant. A sealed type has any number of instances of each case.
- A `sealed class` may hold state and a constructor for its subtypes. A `sealed interface` cannot, and lets a subtype implement several of them.
- A sealed type cannot be built itself, and a subtype outside its package and module is refused.
- See the Kotlin docs, "Sealed classes and interfaces".
```

```notes
3 = "Each case has its own shape: `Card` has a number, `Cash` has nothing."
4 = "Many `Card` objects may exist, one per payment."
```

```panel
kind = "table"
title = "Enum or sealed"
header = ["Question", "Enum", "Sealed"]
rows = [
  ["Instances per case", "exactly one", "as many as needed"],
  ["Data per case", "the same fields for all", "different fields per case"],
  ["Cases known to the compiler", "yes", "yes"],
]
```

## payment.kt

```kotlin
sealed interface Payment

data class Card(val last4: String) : Payment
data class Voucher(val code: String, val value: Int) : Payment
data object Cash : Payment

fun main() {
    val payments: List<Payment> = listOf(Card("4242"), Voucher("SPRING", 20), Cash)
    for (payment in payments) println(payment)
}
```

```output
Card(last4=4242)
Voucher(code=SPRING, value=20)
Cash
```

```notes
1 = "`sealed` closes the list: only this module may add a subtype."
3 = "A case with a card number."
4 = "A case with different data."
5 = "A case that is one single object, with no data."
8 = "All three are `Payment`, so they fit one list."
```

# Exhaustive when

- A `when` used as an expression must cover every case.
- Over a sealed type or an enum, covering all cases needs no `else`.
- Leaving a case out is a compile error.

## ideia.md

```md
# Exhaustive when
- A `when` that gives a value must cover every possible case, or it does not compile.
- Over a sealed type or an enum, the compiler knows the cases. Covering each one is enough, with no `else`.
- Inside a branch `is Card ->`, the value is smart cast to `Card`, so `payment.last4` is allowed.
- A `data object` is matched by its name, with no `is`.
- Add a case to the sealed type, and each such `when` stops compiling until it handles the new case.
- That error is a list of the places to update. An `else` would turn it off.
- Compare Lambdaria's Rust: `ClientMsg` and `ServerMsg` in `crates/shared/src/protocol.rs` are enums, so the set of messages is closed and every `match` over them must handle each one.
- See the Kotlin docs, "Control flow", on `when`.
```

```notes
4 = "The smart cast gives access to the fields of that case."
5 = "An object case is compared by identity, with no `is`."
```

## receipt.kt

```kotlin
sealed interface Payment
data class Card(val last4: String) : Payment
data class Voucher(val code: String, val value: Int) : Payment
data object Cash : Payment

fun describe(payment: Payment): String = when (payment) {
    is Card -> "card ending ${payment.last4}"
    is Voucher -> "voucher ${payment.code} worth ${payment.value}"
    Cash -> "cash"
}

fun main() {
    println(describe(Card("4242")))
    println(describe(Voucher("SPRING", 20)))
    println(describe(Cash))
}
```

```output
card ending 4242
voucher SPRING worth 20
cash
```

```notes
6 = "A `when` as the body: it gives the value of the function."
7 = "`payment` is a `Card` here, so `last4` is visible."
9 = "The last case. No `else`: the three cases are all of them."
```

## when_missing.kt

```kotlin
sealed interface Payment
data class Card(val last4: String) : Payment
data class Voucher(val code: String) : Payment
data object Cash : Payment

fun describe(payment: Payment): String = when (payment) {
    is Card -> "card"
    Cash -> "cash"
}

fun main() {
    println(describe(Cash))
}
```

```output
when_missing.kt:6:42: error: 'when' expression must be exhaustive. Add the 'is Voucher' branch or an 'else' branch.
fun describe(payment: Payment): String = when (payment) {
                                         ^^^^
```

```notes
6 = "A `when` expression over a sealed type, with one case left out."
```

## trap-else.kt

{{quiz:c3-trap-1}}

# Modeling states

- A status string plus nullable fields can hold combinations that mean nothing.
- A sealed type gives each state its own fields.
- A transition is a function from a state to a state.

## ideia.md

```md
# Modeling states
- Common first try: `status: String`, `receipt: String?`, `tracking: String?`. Nothing stops `status = "shipped"` with no receipt.
- With a sealed type, each state carries what it needs: `Paid` has a receipt, and `Shipped` has a receipt and a tracking code.
- A state without a receipt cannot be written as `Shipped`, because the constructor asks for one.
- A transition is a function: it takes a state and returns the next state.
- An event that does not fit the current state returns the same state, or a different case, as the rules say.
- Each transition is an exhaustive `when`, so a new state forces every transition to decide what to do with it.
- See the Kotlin docs, "Sealed classes and interfaces".
```

```notes
2 = "The type allows combinations that mean nothing."
3 = "The shape of `Shipped` demands both fields."
7 = "Every case of the state is decided in one place."
```

```panel
kind = "flow"
title = "Order states"
steps = [
  "Placed",
  "Paid(receipt)",
  "Shipped(receipt, tracking)",
]
```

## order_state.kt

```kotlin
sealed interface OrderState
data object Placed : OrderState
data class Paid(val receipt: String) : OrderState
data class Shipped(val receipt: String, val tracking: String) : OrderState
data object Cancelled : OrderState

fun pay(state: OrderState, receipt: String): OrderState = when (state) {
    Placed -> Paid(receipt)
    is Paid, is Shipped, Cancelled -> state
}

fun ship(state: OrderState, tracking: String): OrderState = when (state) {
    is Paid -> Shipped(state.receipt, tracking)
    Placed, is Shipped, Cancelled -> state
}

fun main() {
    var order: OrderState = Placed
    order = ship(order, "T-1")
    println(order)
    order = pay(order, "R-7")
    order = ship(order, "T-1")
    println(order)
}
```

```output
Placed
Shipped(receipt=R-7, tracking=T-1)
```

```notes
4 = "No `Shipped` exists without a receipt."
7 = "A transition: from one state to the next."
9 = "Every other state stays as it is."
13 = "Only a paid order can ship, and it keeps its receipt."
19 = "Shipping before paying changes nothing."
```

## incident-order.log

{{quiz:c4-incident-1}}

# Extra: sealed, enum or open

- Enum for constants of the same shape, sealed for cases with different data.
- An open hierarchy lets any code add subtypes, so no `when` can be exhaustive.
- An `else` in a `when` hides every case added later.

## ideia.md

```md
# Sealed, enum or open
- Same fields in every case and one instance each: use an `enum class`.
- Different data per case, and the list is yours to control: use a `sealed` type.
- Other modules must add their own kinds: use an `open` class or an interface, and give up exhaustive `when`.
- A `when` over an open type needs an `else`, because the compiler cannot know the cases.
- An `else` over a sealed type or an enum is a choice to stop being told about new cases.
- A new case then falls into the default branch, and the code runs with no error and no warning.
- Prefer naming each case. Write `else` only when a default is the real rule.
- See the Kotlin docs, "Sealed classes and interfaces".
```

```notes
6 = "An `else` here is allowed, and that is the problem."
7 = "The new case silently takes the default's behavior."
```

```panel
kind = "table"
title = "Choosing the hierarchy"
header = ["Need", "Use"]
rows = [
  ["Fixed constants, same fields", "`enum class`"],
  ["Closed cases, different data", "`sealed` type"],
  ["Cases added by other modules", "`open` class or interface"],
]
```

## else_hides.kt

```kotlin
sealed interface Payment
data class Card(val last4: String) : Payment
data object Cash : Payment
data class Voucher(val code: String) : Payment

fun fee(payment: Payment): Int = when (payment) {
    is Card -> 3
    Cash -> 0
    else -> 0
}

fun main() {
    println("${fee(Card("4242"))} ${fee(Cash)} ${fee(Voucher("SPRING"))}")
}
```

```output
3 0 0
```

```notes
4 = "The newest case, added after `fee` was written."
9 = "`else` takes `Voucher`, and the compiler stays silent."
13 = "A voucher pays no fee, and nothing said so on purpose."
```

## incident-role.log

{{quiz:c5-incident-1}}
