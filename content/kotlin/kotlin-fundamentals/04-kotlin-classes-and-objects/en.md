+++
title = "Classes, properties and objects"
npc = "Master Valéria Forma"
hello = [
  "Welcome to the mold shop. Here we shape the things the program will hold.",
  "A good class decides who may read it, who may change it and who may extend it.",
]
after = "Good. Close every door you do not need, and the ones left open will be easy to guard."

[techniques.keep-state-behind-accessors]
name = "Keep state behind accessors"
desc = "Make a property `private set`, or give it a custom setter, so the class checks every change. A public `var` lets any code break the rules."

[techniques.final-by-default]
name = "Final by default"
desc = "Leave a class and its members final. Write `open` only where a subclass is meant to change the behavior, and prefer an interface for a shared contract."

[techniques.no-open-calls-in-init]
name = "No open calls in init"
desc = "Do not call an `open` member from a constructor or an `init` block: the subclass's override runs before the subclass is initialized."
+++

# Classes and constructors

- A primary constructor sits in the class header, and `val` or `var` parameters become properties.
- `init` blocks run each time an object is built.
- A constructor is called like a function, with no `new`.

## ideia.md

```md
# Classes and constructors
- A class header can hold the primary constructor: `class Player(val name: String)`.
- A `val` or `var` before a parameter makes it a property. Without either, it is only a parameter.
- Properties are public by default, and a `val` has no setter.
- A parameter may have a default value, and a call may name its arguments.
- Property initializers and `init` blocks run in the order they are written, each time an object is built.
- You call the constructor like a function: `Player("Ada")`.
- See the Kotlin docs, "Classes".
```

```notes
5 = "A default value lets a call leave the argument out."
6 = "Initializers and `init` blocks share one order: top to bottom."
```

```panel
kind = "table"
title = "What a constructor parameter becomes"
header = ["Written as", "Becomes"]
rows = [
  ["`name: String`", "only a parameter, visible in `init` and initializers"],
  ["`val name: String`", "a read-only property"],
  ["`var hp: Int`", "a read-write property"],
]
```

## player.kt

```kotlin
class Player(val name: String, var hp: Int = 10) {
    val tag = name.uppercase()

    init {
        println("new player: $name with $hp hp")
    }

    fun hit(damage: Int) {
        hp -= damage
    }
}

fun main() {
    val ada = Player("Ada")
    ada.hit(4)
    println("${ada.tag} has ${ada.hp} hp")
    val bob = Player(hp = 3, name = "Bob")
    println(bob.name + " " + bob.hp)
}
```

```output
new player: Ada with 10 hp
ADA has 6 hp
new player: Bob with 3 hp
Bob 3
```

```notes
1 = "`val` and `var` in the header make properties. `hp` has a default, so a call may omit it."
2 = "A property initializer runs in the constructor and may use the parameters."
4 = "The `init` block runs when the object is built, after the initializer above it."
17 = "Named arguments may come in any order."
```

# Accessors and private set

- A property is a stored value plus a getter, and a `var` also has a setter.
- Inside a custom setter, `field` is the stored value.
- `private set` keeps reads public and writes inside the class.

## ideia.md

```md
# Accessors and private set
- A property has a getter, and a `var` has a setter too. The default ones read and write the stored value.
- A custom `set` can check or fix a new value. Inside it, `field` is the stored value.
- Writing `hp = value` inside the setter of `hp` calls the setter again, forever. Write `field = value`.
- A property with only a `get` stores nothing: it is computed on each read.
- `private set` keeps the property readable by everyone and writable by the class only.
- A public `var` with no check lets any code break the class's rules.
- See the Kotlin docs, "Properties".
```

```notes
3 = "A setter is a function, so it is the place to enforce a rule."
4 = "Assigning to the property itself here would recurse."
6 = "Reading is still public; it is only the writing that is closed."
```

## hero.kt

```kotlin
class Hero(val name: String) {
    var hp: Int = 10
        set(value) {
            field = value.coerceIn(0, 100)
        }

    var hits = 0
        private set

    val alive: Boolean
        get() = hp > 0

    fun hit(damage: Int) {
        hits += 1
        hp -= damage
    }
}

fun main() {
    val hero = Hero("Ada")
    hero.hit(4)
    hero.hit(50)
    println("hp=${hero.hp} hits=${hero.hits} alive=${hero.alive}")
    hero.hp = 500
    println("hp=${hero.hp}")
}
```

```output
hp=0 hits=2 alive=false
hp=100
```

```notes
3 = "Every write to `hp` goes through it, even from inside the class."
4 = "`field` is the stored value. `coerceIn` clamps it into the range."
8 = "Anyone can read `hits`, but only `Hero` can write it."
11 = "No stored value: `alive` is computed on each read."
24 = "The setter clamps 500 to 100."
```

## hero_setter.kt

```kotlin
class Hero {
    var hits = 0
        private set
}

fun main() {
    val hero = Hero()
    hero.hits = 5
    println(hero.hits)
}
```

```output
hero_setter.kt:8:10: error: cannot access 'hits': it is private in 'Hero'.
    hero.hits = 5
         ^^^^
```

```notes
8 = "Rejected: the setter is private, and this is outside the class."
```

## trap-public.kt

{{quiz:c2-trap-1}}

## incident-hp.log

{{quiz:c2-incident-1}}

# Final by default

- A class and each of its members are final unless marked `open`.
- `override` replaces an `open` or abstract member.
- An `abstract` class cannot be built, and an `interface` may carry default bodies.

## ideia.md

```md
# Final by default
- A class is final: no one can inherit from it unless it is `open`. Each member follows the same rule.
- `override` marks a member that replaces an inherited one, and the compiler requires it.
- An overriding member stays open for the next subclass, unless you write `final override`.
- An `abstract` class leaves members without a body for its subclasses, and cannot be built itself.
- An `interface` declares members and may give them default bodies. A class extends one class and may implement many interfaces.
- Every `open` member is a promise to the subclasses. Open on purpose.
- See the Kotlin docs, "Classes" and "Interfaces".
```

```notes
4 = "So an override can be overridden again. `final override` closes it."
6 = "Interfaces carry no stored state, which is why a class may implement many."
```

```panel
kind = "table"
title = "Three ways to share behavior"
header = ["Kind", "Can be built", "Per class"]
rows = [
  ["`open class`", "yes", "extend one"],
  ["`abstract class`", "no", "extend one"],
  ["`interface`", "no", "implement many"],
]
```

## enemy_final.kt

```kotlin
class Enemy(val name: String)

class Boss(name: String) : Enemy(name)

fun main() {
    println(Boss("Orc").name)
}
```

```output
enemy_final.kt:3:28: error: this type is final, so it cannot be extended.
class Boss(name: String) : Enemy(name)
                           ^^^^^
```

```notes
1 = "No `open`, so `Enemy` is final."
3 = "The compiler rejects the subclass here."
```

## enemies.kt

```kotlin
interface Named {
    val label: String
    fun describe() = "I am $label"
}

abstract class Enemy(val name: String) : Named {
    abstract fun attack(): Int
    open fun taunt() = "$name growls"
    override val label: String get() = "enemy $name"
}

class Orc(name: String) : Enemy(name) {
    override fun attack() = 7
    override fun taunt() = super.taunt() + " loudly"
}

class Slime(name: String) : Enemy(name) {
    override fun attack() = 2
}

fun main() {
    val enemies = listOf(Orc("Grok"), Slime("Blob"))
    for (e in enemies) {
        println("${e.describe()}: ${e.attack()} / ${e.taunt()}")
    }
}
```

```output
I am enemy Grok: 7 / Grok growls loudly
I am enemy Blob: 2 / Blob growls
```

```notes
3 = "A default body in an interface."
7 = "No body: every subclass must implement it."
8 = "`open` allows an override. Without it, `taunt` would be final."
14 = "`super` calls the parent's version."
24 = "`describe` comes from the interface. Each object answers `attack` and `taunt` with its own override."
```

## trap-override.kt

{{quiz:c3-trap-1}}

# Objects and visibility

- `object` declares one instance. `companion object` holds what belongs to the class.
- A private constructor plus a factory controls how objects are made.
- `private`, `protected`, `internal` and `public` decide who sees a member.

## ideia.md

```md
# Objects and visibility
- `object Clock { ... }` declares a class and its single instance. It is created on first use.
- A `companion object` holds what belongs to the class, called as `Level.of(1)`. A property there exists once, not once per instance.
- A `private constructor` with a factory in the companion lets the class validate before it builds.
- `public` is the default. `private` is the class (or the file, at the top level). `protected` adds the subclasses. `internal` is the whole module.
- Compare Lambdaria's Rust: `MasterId` in `crates/shared/src/content.rs` keeps its field private and offers `new`, which checks the id. A private constructor and a factory do the same job here.
- See the Kotlin docs, "Object declarations and expressions" and "Visibility modifiers".
```

```notes
3 = "The companion is shared by every `Level`, so its state is not per object."
5 = "The module is one compilation unit, such as a Gradle subproject."
```

```panel
kind = "table"
title = "Who sees it"
header = ["Modifier", "Visible to"]
rows = [
  ["`public`", "everyone, the default"],
  ["`internal`", "the same module"],
  ["`protected`", "the class and its subclasses"],
  ["`private`", "the class, or the file at the top level"],
]
```

## level.kt

```kotlin
class Level private constructor(val number: Int, val name: String) {
    companion object {
        const val MAX = 3
        private var created = 0

        fun of(number: Int): Level {
            require(number in 1..MAX) { "level $number is out of range" }
            created += 1
            return Level(number, "L$number")
        }

        fun count() = created
    }
}

object Clock {
    var ticks = 0
    fun tick() = ++ticks
}

fun main() {
    val a = Level.of(1)
    val b = Level.of(3)
    Clock.tick()
    Clock.tick()
    println("${a.name} ${b.name} created=${Level.count()} ticks=${Clock.ticks}")
    try {
        Level.of(9)
    } catch (e: IllegalArgumentException) {
        println(e.message)
    }
}
```

```output
L1 L3 created=2 ticks=2
level 9 is out of range
```

```notes
1 = "The constructor is private: only the class and its companion can call it."
3 = "A `const val` is a compile-time constant."
4 = "`created` exists once, in the companion, not in each `Level`."
7 = "`require` throws `IllegalArgumentException` when its condition is false."
16 = "One instance, created on first use."
```

## level_private.kt

```kotlin
class Level private constructor(val number: Int)

fun main() {
    val level = Level(1)
    println(level.number)
}
```

```output
level_private.kt:4:17: error: cannot access 'constructor(number: Int): Level': it is private in 'Level'.
    val level = Level(1)
                ^^^^^
```

```notes
4 = "A private constructor cannot be called from outside the class."
```

## incident-ids.log

{{quiz:c4-incident-1}}

# Extra: initialization order

- Building an object runs the parent first, then the child, each top to bottom.
- A parent that calls an `open` member in `init` runs the child's override too early.

## ideia.md

```md
# Initialization order
- Building an object runs the parent's constructor, initializers and `init` blocks first. Then the child's run, each in the order written.
- If the parent's `init` calls an `open` member, the child's override runs while the child's properties are not set yet.
- Those properties hold their default: `null` for a reference, `0` for a number, `false` for a boolean. A `String` that the type says is never null can be seen as `null`.
- The compiler does not stop it, because the code is legal.
- Fixes: do not call an `open` member from `init`; make the member final; or expose a function the caller runs after the object is built.
- See the Kotlin docs, "Classes".
```

```notes
4 = "Even a property that cannot be null in its type can be null for a moment here."
6 = "A final member would be safe to call, because no subclass can change it."
```

```panel
kind = "flow"
title = "Order of construction"
steps = [
  "Child(...) is called",
  "Base properties and init blocks",
  "Child properties and init blocks",
  "the object is ready",
]
```

## init_order.kt

```kotlin
open class Base {
    init {
        println("Base init: ${describe()}")
    }

    open fun describe() = "base"
}

class Child : Base() {
    private val label = "child"
    private var count = 5

    init {
        println("Child init: ${describe()}")
    }

    override fun describe() = "$label/$count"
}

fun main() {
    Child()
}
```

```output
Base init: null/0
Child init: child/5
```

```notes
3 = "Runs first, and calls the child's `describe`."
10 = "Not set yet when `Base` runs."
17 = "Reads `label` and `count`: `null` and `0` while `Base` is still building."
```

## incident-half-built.log

{{quiz:c5-incident-1}}
