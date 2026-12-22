+++
title = "Unit tests with kotlin.test"
npc = "Master Lívia Asserta"
hello = [
  "Come in, traveler. Code that nobody proves only looks right, and here we check every little thing before we trust it.",
  "I will teach you to write a test that breaks when it should, to read the report when it does, and not to let a test lie for you.",
]
after = "Well done. Your tests now demand what they promise, have a single subject, and speak plainly when they fail."

[techniques.assertfailswith-instead-of-try-fail]
name = "Use `assertFailsWith` instead of `try` and `fail`"
desc = "To prove a call throws, `assertFailsWith<Type> { ... }` fails if nothing is thrown or the type is another one. A `try` with a wide `catch` and a `fail` can pass without proving anything."

[techniques.one-behavior-per-test]
name = "One behavior per test"
desc = "Each test proves one thing, with a name that says it and the steps arrange, act and assert. In a test that packs several, the first assertion that fails hides the others."
+++

# Your first test

- A test is a function marked `@Test` that checks a result.
- `assertEquals(expected, actual)` compares the two and fails if they differ.
- The console report shows each test as passed or failed.

## ideia.md

```md
# Your first test
- A unit test runs a small piece of the code and checks the result. If the check fails, the test fails, and the test program ends with exit code 1.
- The `kotlin.test` library brings `@Test`, which marks the test function, and the assertions: `assertEquals(expected, actual)`, `assertTrue(condition)` and others. Underneath, it uses JUnit 5 to find and run the tests.
- Put the expected value first and the actual one second: in the report, the failure message says `expected` and `but was`, in that order.
- Each `@Test` runs on a new instance of the class, and the order between tests is not guaranteed. A test must not depend on another.
- The console report draws a tree: a `✔` beside each test that passed and a `✘` beside the one that failed, and then counts of what was found, run and successful.
- The tests run here through the JUnit console launcher, and the test program exits with 0 when all of them pass.
- See the Kotlin docs, "Test code using JUnit in JVM".
```

```notes
2 = "`@Test` and `assertEquals` come from `kotlin.test`."
3 = "The order matters for reading a failure: expected first."
4 = "Each test has its own instance of the class."
```

## ChestTest.kt

```kotlin
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

fun totalWeight(weights: List<Int>): Int = weights.sum()

class ChestTest {
    @Test
    fun sumsTheWeights() {
        assertEquals(12, totalWeight(listOf(5, 4, 3)))
    }

    @Test
    fun emptyChestWeighsZero() {
        assertEquals(0, totalWeight(emptyList()))
    }

    @Test
    fun oneItemWeightIsPositive() {
        assertTrue(totalWeight(listOf(8)) > 0)
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ ChestTest ✔
│     ├─ emptyChestWeighsZero() ✔
│     ├─ sumsTheWeights() ✔
│     └─ oneItemWeightIsPositive() ✔
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Test run finished after 0 ms
[         4 containers found      ]
[         0 containers skipped    ]
[         4 containers started    ]
[         0 containers aborted    ]
[         4 containers successful ]
[         0 containers failed     ]
[         3 tests found           ]
[         0 tests skipped         ]
[         3 tests started         ]
[         0 tests aborted         ]
[         3 tests successful      ]
[         0 tests failed          ]
```

```notes
7 = "The test class groups the chest's tests."
8 = "`@Test` marks the function as a test."
10 = "Expected first, actual second."
20 = "`assertTrue` checks a condition."
```

## trap-no-assert.kt

{{quiz:c1-trap-1}}

## incident-refund.log

{{quiz:c1-incident-1}}

# assertFailsWith and assertNotNull

- `assertFailsWith<Type> { ... }` proves that the block throws.
- `assertNotNull(value)` fails if the value is `null`.
- A `try` with `fail` and a wide `catch` can pass without proving anything.

## ideia.md

```md
# assertFailsWith and assertNotNull
- `assertFailsWith<IllegalArgumentException> { ... }` runs the block and fails if it does not throw, or if it throws another type, such as `IllegalStateException`. When it passes, it returns the exception, and you check the message.
- The manual way is a `try` with `fail("should throw")` at the end. `fail` throws an `AssertionError`, and a `catch (e: Throwable)` takes it: the test passes without proving anything.
- `assertNotNull(value)` fails if the value is `null`. After it, the compiler knows the variable is not null, and you use it without `?.` or `!!`.
- See the Kotlin docs, "Test code using JUnit in JVM".
```

```notes
2 = "Fails if nothing is thrown, and returns the exception when it throws."
3 = "`fail` throws an `AssertionError`, which a `Throwable` takes."
4 = "After it, the variable is treated as non-null."
```

## LimitTest.kt

```kotlin
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertNotNull

fun splitWeight(weight: Int, parts: Int): Int {
    require(parts > 0) { "parts must be positive" }
    return weight / parts
}

fun weightOf(item: String, table: Map<String, Int>): Int? = table[item]

class LimitTest {
    private val table = mapOf("sword" to 7, "shield" to 9)

    @Test
    fun rejectsZeroParts() {
        val error = assertFailsWith<IllegalArgumentException> { splitWeight(10, 0) }
        assertEquals("parts must be positive", error.message)
    }

    @Test
    fun findsTheSwordWeight() {
        val weight = weightOf("sword", table)
        assertNotNull(weight)
        assertEquals(14, weight * 2)
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ LimitTest ✔
│     ├─ rejectsZeroParts() ✔
│     └─ findsTheSwordWeight() ✔
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Test run finished after 0 ms
[         4 containers found      ]
[         0 containers skipped    ]
[         4 containers started    ]
[         0 containers aborted    ]
[         4 containers successful ]
[         0 containers failed     ]
[         2 tests found           ]
[         0 tests skipped         ]
[         2 tests started         ]
[         0 tests aborted         ]
[         2 tests successful      ]
[         0 tests failed          ]
```

```notes
18 = "The returned exception lets you check the message."
24 = "After `assertNotNull`, `weight` is an `Int`, with no `?` or `!!`."
```

## TryAndFailTest.kt

```kotlin
import kotlin.test.Test
import kotlin.test.assertFailsWith
import kotlin.test.fail

fun splitWeight(weight: Int, parts: Int): Int = weight / parts.coerceAtLeast(1)

class TryAndFailTest {
    @Test
    fun withTryAndFail() {
        try {
            splitWeight(10, 0)
            fail("should reject zero parts")
        } catch (e: Throwable) {
        }
    }

    @Test
    fun withAssertFailsWith() {
        assertFailsWith<IllegalArgumentException> { splitWeight(10, 0) }
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ TryAndFailTest ✔
│     ├─ withAssertFailsWith() ✘ Expected an exception of class java.lang.IllegalArgumentException to be thrown, but was completed successfully with the result: <10>.
│     └─ withTryAndFail() ✔
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Failures (1):
  JUnit Jupiter:TryAndFailTest:withAssertFailsWith()
    MethodSource [className = 'TryAndFailTest', methodName = 'withAssertFailsWith', methodParameterTypes = '']
    => org.opentest4j.AssertionFailedError: Expected an exception of class java.lang.IllegalArgumentException to be thrown, but was completed successfully with the result: <10>.
       org.junit.jupiter.api.AssertionUtils.fail(AssertionUtils.java:38)
       org.junit.jupiter.api.Assertions.fail(Assertions.java:138)
       kotlin.test.junit5.JUnit5Asserter.fail(JUnitSupport.kt:56)
       kotlin.test.AssertionsKt__AssertionsImplKt.checkResultIsFailure(AssertionsImpl.kt:20)
       kotlin.test.AssertionsKt.checkResultIsFailure(Unknown Source)
       TryAndFailTest.withAssertFailsWith(TryAndFailTest.kt:19)
       java.base/java.lang.reflect.Method.invoke(Method.java:565)
       java.base/java.util.ArrayList.forEach(ArrayList.java:1604)
       java.base/java.util.ArrayList.forEach(ArrayList.java:1604)

Test run finished after 0 ms
[         4 containers found      ]
[         0 containers skipped    ]
[         4 containers started    ]
[         0 containers aborted    ]
[         4 containers successful ]
[         0 containers failed     ]
[         2 tests found           ]
[         0 tests skipped         ]
[         2 tests started         ]
[         0 tests aborted         ]
[         1 tests successful      ]
[         1 tests failed          ]
```

```notes
5 = "This version of `splitWeight` no longer rejects zero parts."
11 = "`fail` throws an `AssertionError`."
12 = "The wide `catch` swallows it, and the test goes green."
19 = "`assertFailsWith` sees that nothing was thrown and fails."
```

## incident-swallowed.log

{{quiz:c2-incident-1}}

# Names, steps and one subject per test

- A name between backticks says in a sentence what the test proves.
- Arrange, act and assert, in that order and kept apart.
- A test proves one behavior: if the name needs an "and", they are two tests.

## ideia.md

```md
# Names, steps and one subject per test
- Kotlin accepts a function name with spaces, written between backticks, as in the examples below. The report shows the whole name, and a failure already says what broke without opening the code.
- Arrange, act, assert: first build the data, then call the thing under test once, and last check. A blank line between the steps already makes this visible.
- One test, one behavior. In a test that checks three things, the first assertion that fails stops the test, and the other two do not run: the report shows one problem and hides the rest.
- If the name can only be written with an "and" or a "then", split the test in two.
- With small tests, the report lists each failure apart, and the failure points at the exact behavior.
- Backtick names are only for test code, and the JVM accepts them without forbidden characters such as `.` and `;`.
- See the Kotlin docs, "Test code using JUnit in JVM".
```

```notes
2 = "The name between backticks becomes the report's sentence."
3 = "Three steps: arrange, act, assert."
4 = "The first assertion that fails hides the others."
```

## OrderTest.kt

```kotlin
import kotlin.test.Test
import kotlin.test.assertEquals

class Order {
    private val items = mutableListOf<Pair<String, Int>>()

    fun add(name: String, price: Int) {
        items.add(name to price)
    }

    fun total(): Int = items.sumOf { it.second }

    fun count(): Int = items.size
}

class OrderTest {
    @Test
    fun `new order starts empty`() {
        val order = Order()

        val count = order.count()

        assertEquals(0, count)
    }

    @Test
    fun `total adds the item prices`() {
        val order = Order()
        order.add("rope", 3)
        order.add("lantern", 9)

        val total = order.total()

        assertEquals(12, total)
    }

    @Test
    fun `repeated item counts twice`() {
        val order = Order()
        order.add("torch", 2)
        order.add("torch", 2)

        val count = order.count()

        assertEquals(2, count)
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ OrderTest ✔
│     ├─ total adds the item prices() ✔
│     ├─ new order starts empty() ✔
│     └─ repeated item counts twice() ✔
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Test run finished after 0 ms
[         4 containers found      ]
[         0 containers skipped    ]
[         4 containers started    ]
[         0 containers aborted    ]
[         4 containers successful ]
[         0 containers failed     ]
[         3 tests found           ]
[         0 tests skipped         ]
[         3 tests started         ]
[         0 tests aborted         ]
[         3 tests successful      ]
[         0 tests failed          ]
```

```notes
18 = "The name between backticks says what the test proves."
19 = "Arrange: build the data."
21 = "Act: call the thing under test, once."
23 = "Assert: one check for one behavior."
```

## PileUpTest.kt

```kotlin
import kotlin.test.Test
import kotlin.test.assertEquals

class Order {
    private val items = mutableListOf<Pair<String, Int>>()

    fun add(name: String, price: Int) {
        items.add(name to price)
    }

    fun total(): Int = items.sumOf { it.second }

    fun count(): Int = items.size
}

class PileUpTest {
    @Test
    fun `order works`() {
        val order = Order()
        assertEquals(0, order.count())
        order.add("rope", 3)
        assertEquals(2, order.count())
        assertEquals(30, order.total())
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ PileUpTest ✔
│     └─ order works() ✘ expected: <2> but was: <1>
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Failures (1):
  JUnit Jupiter:PileUpTest:order works()
    MethodSource [className = 'PileUpTest', methodName = 'order works', methodParameterTypes = '']
    => org.opentest4j.AssertionFailedError: expected: <2> but was: <1>
       org.junit.jupiter.api.AssertionFailureBuilder.build(AssertionFailureBuilder.java:151)
       org.junit.jupiter.api.AssertionFailureBuilder.buildAndThrow(AssertionFailureBuilder.java:132)
       org.junit.jupiter.api.AssertEquals.failNotEqual(AssertEquals.java:197)
       org.junit.jupiter.api.AssertEquals.assertEquals(AssertEquals.java:182)
       org.junit.jupiter.api.Assertions.assertEquals(Assertions.java:1156)
       kotlin.test.junit5.JUnit5Asserter.assertEquals(JUnitSupport.kt:32)
       kotlin.test.AssertionsKt__AssertionsKt.assertEquals(Assertions.kt:83)
       kotlin.test.AssertionsKt.assertEquals(Unknown Source)
       kotlin.test.AssertionsKt__AssertionsKt.assertEquals$default(Assertions.kt:82)
       kotlin.test.AssertionsKt.assertEquals$default(Unknown Source)
       [...]

Test run finished after 0 ms
[         4 containers found      ]
[         0 containers skipped    ]
[         4 containers started    ]
[         0 containers aborted    ]
[         4 containers successful ]
[         0 containers failed     ]
[         1 tests found           ]
[         0 tests skipped         ]
[         1 tests started         ]
[         0 tests aborted         ]
[         0 tests successful      ]
[         1 tests failed          ]
```

```notes
18 = "One test covers three behaviors."
22 = "This assertion fails and stops the test."
23 = "This one would fail too, but it never runs."
```

# Reading a failing test

- A failing test shows `✘`, what was expected and what came.
- The report names the class and the method, and then come the stack lines.
- The end of the report counts the tests, and the exit code is 1.

## ideia.md

```md
# Reading a failing test
- Start with the tree: the `✘` sits beside the test that failed, and the text on the same line already says `expected: <12> but was: <11>`.
- The message you pass to the assertion, such as `"cost of level 3"`, comes before the expected and the actual: it says which case this is.
- Then the `Failures` section repeats the test with its class and method, and the stack. The first stack lines belong to the test library; look for the line of your own file, such as `FailureTest.kt:14`, to find the assertion that failed. The `[...]` marks cut lines.
- At the end, the counts tell tests found, started, successful and failed. A test that failed and one that never ran show up on different lines.
- The test program exits with code 1 when any test fails, and that is what turns a CI step red.
- When you fix it, change the code and not the test: the failing test is usually right.
- See the Kotlin docs, "Test code using JUnit in JVM".
```

```notes
2 = "`expected` and `but was` show the two values."
3 = "The message passed to the assertion says which case this is."
4 = "The line of your file in the stack points at the assertion."
5 = "The counts at the end add up what was found and what failed."
```

## FailureTest.kt

```kotlin
import kotlin.test.Test
import kotlin.test.assertEquals

fun repairCost(level: Int): Int = level * level + 2

class FailureTest {
    @Test
    fun levelOneCosts3() {
        assertEquals(3, repairCost(1))
    }

    @Test
    fun levelThreeCosts12() {
        assertEquals(12, repairCost(3), "cost of level 3")
    }

    @Test
    fun levelZeroCosts2() {
        assertEquals(2, repairCost(0))
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ FailureTest ✔
│     ├─ levelZeroCosts2() ✔
│     ├─ levelThreeCosts12() ✘ cost of level 3 ==> expected: <12> but was: <11>
│     └─ levelOneCosts3() ✔
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Failures (1):
  JUnit Jupiter:FailureTest:levelThreeCosts12()
    MethodSource [className = 'FailureTest', methodName = 'levelThreeCosts12', methodParameterTypes = '']
    => org.opentest4j.AssertionFailedError: cost of level 3 ==> expected: <12> but was: <11>
       org.junit.jupiter.api.AssertionFailureBuilder.build(AssertionFailureBuilder.java:151)
       org.junit.jupiter.api.AssertionFailureBuilder.buildAndThrow(AssertionFailureBuilder.java:132)
       org.junit.jupiter.api.AssertEquals.failNotEqual(AssertEquals.java:197)
       org.junit.jupiter.api.AssertEquals.assertEquals(AssertEquals.java:182)
       org.junit.jupiter.api.Assertions.assertEquals(Assertions.java:1156)
       kotlin.test.junit5.JUnit5Asserter.assertEquals(JUnitSupport.kt:32)
       kotlin.test.AssertionsKt__AssertionsKt.assertEquals(Assertions.kt:83)
       kotlin.test.AssertionsKt.assertEquals(Unknown Source)
       FailureTest.levelThreeCosts12(FailureTest.kt:14)
       java.base/java.lang.reflect.Method.invoke(Method.java:565)
       [...]

Test run finished after 0 ms
[         4 containers found      ]
[         0 containers skipped    ]
[         4 containers started    ]
[         0 containers aborted    ]
[         4 containers successful ]
[         0 containers failed     ]
[         3 tests found           ]
[         0 tests skipped         ]
[         3 tests started         ]
[         0 tests aborted         ]
[         2 tests successful      ]
[         1 tests failed          ]
```

```notes
13 = "The message says which case failed, and the real result is 11."
```

# Extra: setup, fixtures and parameterized tests

- `@BeforeTest` runs before each test and builds the starting point.
- A function that builds test data is a fixture.
- Many similar cases call for a parameterized test, or a loop with a message.

## ideia.md

````md
# Extra: setup, fixtures and parameterized tests
- `@BeforeTest` marks a function that runs before each test, and `@AfterTest` one that runs after. Use the first to build the starting point; the second only to release what was opened.
- Since each test has a new instance of the class, what `@BeforeTest` builds arrives fresh in every test, and no test sees what another one touched.
- A fixture is a ready-made piece of data or an object that several tests use. The simplest form is a function, like `backpackWithTorch()` in the example, that returns a new object on every call.
- In Gradle, files that more than one test module uses live in a source set of their own. The configuration below is not run here:

```text
// build.gradle.kts of the module that offers the fixtures
plugins {
    `java-test-fixtures`
}
// use in another module: testImplementation(testFixtures(project(":core")))
```

- A parameterized test runs the same test for several cases, and the report lists each case. On the JVM that is JUnit's `@ParameterizedTest`, from the `junit-jupiter-params` library. It is not among the libraries pinned here, so the snippet below is not run:

```text
@ParameterizedTest
@ValueSource(ints = [1, 2, 3])
fun levelCostsMoreThanZero(level: Int) {
    assertTrue(repairCost(level) > 0)
}
```

- Without the library, a loop in the test with a message in each assertion covers several cases, but the first one that fails stops the loop, and the report shows a single test.
- Compare with Lambdaria's Rust: `crates/content/tests/it/` has one file per subject (`lessons.rs`, `quiz.rs`, `run.rs`), `common/mod.rs` with helpers (`copy_dir`, `fresh_dir`) and `../fixtures/`: each test copies the fixture into a new folder, edits the copy and checks the exact errors.
- See the Kotlin docs, "Test code using JUnit in JVM".
````

```notes
2 = "`@BeforeTest` runs before each test."
4 = "A fixture is a ready-made test object, here a function."
12 = "The Gradle configuration is shown and not run."
```

## SetupTest.kt

```kotlin
import kotlin.test.BeforeTest
import kotlin.test.Test
import kotlin.test.assertEquals

class Backpack {
    val items = mutableListOf<String>()

    fun store(item: String) {
        items.add(item)
    }
}

fun backpackWithTorch(): Backpack = Backpack().also { it.store("torch") }

class SetupTest {
    private lateinit var backpack: Backpack

    @BeforeTest
    fun prepare() {
        backpack = backpackWithTorch()
    }

    @Test
    fun startsWithTheTorch() {
        assertEquals(listOf("torch"), backpack.items)
    }

    @Test
    fun storingAddsOne() {
        backpack.store("rope")
        assertEquals(listOf("torch", "rope"), backpack.items)
    }

    @Test
    fun storingEachItemAddsOne() {
        for ((index, item) in listOf("rope", "potion", "map").withIndex()) {
            backpack.store(item)
            assertEquals(index + 2, backpack.items.size, "after storing $item")
        }
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ SetupTest ✔
│     ├─ startsWithTheTorch() ✔
│     ├─ storingAddsOne() ✔
│     └─ storingEachItemAddsOne() ✔
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Test run finished after 0 ms
[         4 containers found      ]
[         0 containers skipped    ]
[         4 containers started    ]
[         0 containers aborted    ]
[         4 containers successful ]
[         0 containers failed     ]
[         3 tests found           ]
[         0 tests skipped         ]
[         3 tests started         ]
[         0 tests aborted         ]
[         3 tests successful      ]
[         0 tests failed          ]
```

```notes
11 = "The fixture returns a new backpack on every call."
17 = "Runs before each test and leaves a fresh backpack."
23 = "The first test sees only the torch, with nothing another test touched."
```

## incident-voucher.log

{{quiz:c5-incident-1}}
