+++
title = "Lint, format and docs"
npc = "Master Lívia Prumo"
hello = [
  "Welcome, traveler. A build that nobody dares to read is a build that lies: I keep the ledger straight, so a single new mark on it is seen at once.",
  "I will teach you to make the compiler's warnings count, to let a tool argue about spaces, and to leave notes that a stranger can read.",
]
after = "Well done. Your warnings now stop the line, your formatter does the nagging, and your public doors carry a sign."

[techniques.warnings-as-errors-in-ci]
name = "Warnings as errors in CI"
desc = "Compile with `-Werror` in CI so the warning count stays at zero and a new warning fails the build at once, instead of drowning in a long log."

[techniques.formatter-in-ci-not-in-review]
name = "Formatter in CI, not in review"
desc = "Let ktlint check the style in CI, and fix it with its formatter. Review is for design and intent, not for spaces and names."

[techniques.kdoc-on-the-public-api]
name = "KDoc on the public API"
desc = "Document what other code calls with KDoc: `@param`, `@return`, `@throws`. Dokka builds the pages from it, and the private inside needs a note only when the why is not obvious."
+++

# Warnings and -Werror

- A warning does not stop the build, so it is easy to ignore.
- `-Werror` makes every warning a failure.
- With zero warnings as the rule, a new one is the only thing on the screen.

## ideia.md

````md
# Warnings and -Werror
- The compiler reports two kinds of diagnostic. `error:` stops the build. `warning:` lets it finish.
- A warning is a real finding: an unchecked cast, a `?.` on a value that is never null, a check that is always true, a deprecated call.
- Not every hint is the compiler's. This command-line compiler gives an unused variable no warning at all: that finding belongs to the IDE and to linters.
- `-Werror` turns every warning into a failure: the build prints `error: warnings found and -Werror specified`, lists the warnings and stops.
- Without it, warnings pile up until nobody reads the log, and a new one hides among the old. With it, the count is zero, so any warning is news.
- Fix the warning instead of silencing it. If the code is right and the compiler cannot know it, say so narrowly (chapter 5).
- In Gradle the same switch is a compiler option. This build file is not run here:

```kotlin
kotlin {
    compilerOptions {
        allWarningsAsErrors.set(true)
    }
}
```

- Compare Lambdaria's Rust: `.github/workflows/ci.yml` runs `cargo clippy --all-targets -- -D warnings`, where `-D warnings` plays the part of `-Werror`.
- See the Kotlin docs, "Compiler options in the Kotlin Gradle plugin".
````

```notes
5 = "Zero is a rule that anyone can check. Ten is a number that everyone gets used to."
```

## warnings.kt

```kotlin
fun firstScore(raw: Any): Int {
    val scores = raw as List<Int>
    return scores.first()
}

fun shout(text: String): String = text.uppercase()

fun tidy(name: String): String {
    val loud = shout(name)?.trim()
    return loud ?: "none"
}

fun isText(name: String): Boolean = name is String

fun main() {
    println(firstScore(listOf(7, 9)))
    println(tidy(" ana "))
    println(isText("ana"))
}
```

```output
error: warnings found and -Werror specified
warnings.kt:2:22: warning: unchecked cast of 'Any' to 'List<Int>'.
    val scores = raw as List<Int>
                     ^^^^^^^^^^^^
warnings.kt:9:27: warning: unnecessary safe call on a receiver of non-null type 'String'.
    val loud = shout(name)?.trim()
                          ^^
warnings.kt:13:37: warning: check for instance is always 'true'.
fun isText(name: String): Boolean = name is String
                                    ^^^^^^^^^^^^^^
```

```notes
2 = "A cast from `Any` to `List<Int>`: the compiler cannot check the element type."
9 = "`shout` never returns null, so the `?.` is useless."
13 = "`name` is already a `String`, so the check is always true."
```

## clean.kt

```kotlin
fun firstScore(raw: List<Int>): Int = raw.first()

fun shout(text: String): String = text.uppercase()

fun tidy(name: String): String = shout(name).trim()

fun main() {
    println(firstScore(listOf(7, 9)))
    println(tidy(" ana "))
}
```

```output
7
ANA
```

```notes
1 = "The parameter has the real type, so no cast is needed."
5 = "A plain call, with nothing for the compiler to warn about."
```

# Conventions, ktlint and detekt

- The coding conventions settle names, spacing and layout.
- ktlint checks style and can rewrite the files. detekt looks for code smells.
- The compiler checks neither, so a machine has to.

## ideia.md

````md
# Conventions, ktlint and detekt
- The Kotlin coding conventions settle the small choices. Types are `PascalCase`, functions and properties are `camelCase`, constants are `UPPER_SNAKE_CASE`. The indent is four spaces, and imports are listed one by one, with no wildcard.
- The compiler checks none of it. The two examples print the same text, one in the conventional style and one in a messy style.
- ktlint is a style checker and formatter. It reports what differs from the conventions, and its formatter rewrites most of it for you.
- detekt is a static analyzer. It looks for smells such as a long function, a magic number or an empty `catch`, and each rule can be tuned or turned off.
- Neither tool is pinned in the examples of this course, so what follows is not run here. These Gradle tasks are named by the plugins, and the names change with the plugin:

```bash
./gradlew ktlintCheck
./gradlew ktlintFormat
./gradlew detekt
```

- A report line has a place, a rule and a message. The layout differs per tool and version, so this outline only shows the parts:

```text
<file>:<line>:<column> <rule id>: <message>
```

- Run the check in CI, and the formatter on your own machine. A style finding then fails the build before a reviewer opens the diff.
- Review is for design and intent. Arguing about a space in a comment wastes it.
- See the Kotlin docs, "Coding conventions".
````

```notes
2 = "The compiler accepts both styles, so only a tool can tell them apart."
14 = "Run in CI, the check is the same for everyone."
```

## style.kt

```kotlin
const val MAX_PARTY_SIZE = 4

data class Hero(val name: String, val level: Int)

class Party {
    private val members = mutableListOf<Hero>()

    fun join(hero: Hero): Boolean {
        if (members.size >= MAX_PARTY_SIZE) return false
        members += hero
        return true
    }

    fun describe(): String = "party of ${members.size} (max $MAX_PARTY_SIZE)"
}

fun main() {
    val party = Party()
    party.join(Hero("Ana", level = 3))
    party.join(Hero("Bia", level = 5))
    println(party.describe())
}
```

```output
party of 2 (max 4)
```

```notes
1 = "A constant in `UPPER_SNAKE_CASE`."
3 = "A type in `PascalCase`, a property in `camelCase`."
```

## messy.kt

```kotlin
import java.util.*
const val maxPartySize=4
data class hero(val Name:String,val Level:Int)
class party_list{
  private val Members=ArrayList<hero>()
  fun Join(h:hero):Boolean{
    if(Members.size>=maxPartySize)return false
    Members.add(h)
    return true
  }
  fun Describe():String="party of ${Members.size} (max $maxPartySize)"
}
fun main(){
    val p=party_list()
    p.Join(hero("Ana",3))
    p.Join(hero("Bia",5))
    println(p.Describe())
}
```

```output
party of 2 (max 4)
```

```notes
1 = "A wildcard import, which the conventions avoid."
3 = "A type in `camelCase`, and properties in `PascalCase`."
4 = "No space before the brace, and a type named like a function."
```

## incident-checkout.log

{{quiz:c2-incident-1}}

# KDoc and Dokka

- KDoc is the comment `/** ... */` before a declaration.
- Tags such as `@param`, `@return` and `@throws` tell a caller what it needs to know.
- Dokka builds documentation pages from it.

## ideia.md

````md
# KDoc and Dokka
- KDoc is a comment that starts with `/**` and sits right before a declaration. The first paragraph is the summary. Block tags follow: `@param name`, `@return`, `@throws Type`, `@property name` for a constructor property, and `@see`.
- `[name]` inside a KDoc links to another declaration. The IDE and Dokka check the link. A plain word is not checked.
- Say what the caller needs: what each argument means and its unit, what comes back, and when it throws. Do not repeat the signature or retell the lines.
- Document the public API, the doors that other modules and other people use. A private helper needs a note only when the why is not obvious.
- To the compiler a KDoc is a comment, so the example prints the same with or without it. The tools read it.
- Dokka turns KDoc into HTML pages. It is not pinned here, so this command is shown and not run. The task name depends on the plugin version:

```bash
./gradlew dokkaHtml
```

- A linter can ask for it: detekt has rules such as `UndocumentedPublicFunction`, which are off until you turn them on.
- See the Kotlin docs, "Document Kotlin code: KDoc" and "Introduction to Dokka".
````

```notes
2 = "The brackets make a link that a tool can follow and check."
4 = "The public API is what other code depends on."
```

## documented.kt

```kotlin
/**
 * A price in cents, kept as a whole number to avoid rounding.
 *
 * @property cents the amount in cents, never negative
 */
data class Price(val cents: Int) {
    init {
        require(cents >= 0) { "cents must not be negative: $cents" }
    }
}

/**
 * Applies a discount to [price].
 *
 * @param price the original price
 * @param percent the discount, from 0 to 100
 * @return the discounted price, rounded down to a whole cent
 * @throws IllegalArgumentException if [percent] is outside 0..100
 */
fun discount(price: Price, percent: Int): Price {
    require(percent in 0..100) { "percent out of range: $percent" }
    return Price(price.cents * (100 - percent) / 100)
}

fun main() {
    println(discount(Price(2599), 10))
    try {
        discount(Price(100), 120)
    } catch (e: IllegalArgumentException) {
        println("rejected: ${e.message}")
    }
}
```

```output
Price(cents=2339)
rejected: percent out of range: 120
```

```notes
4 = "`@property` documents a constructor property."
13 = "A link to the parameter, written in brackets."
16 = "`@return` says what comes back, with its rounding."
17 = "`@throws` names the failure the caller can see."
20 = "The code does what the tag promises: it rejects a value outside the range."
```

# CI: format, lint, test, build

- A pipeline runs the same checks on every pull request.
- Cheap checks go first, so a mistake fails fast.

## ideia.md

````md
# CI: format, lint, test, build
- A pipeline is a list of steps that a machine runs on every pull request.
- The usual order is format check, lint, tests, build, with the cheap steps first.
- Each step is one command that a person can also run locally.
- `-Werror` is not a separate step: it is in the build's compiler options. Here `ktlintCheck` and `detekt` read the source text, so `test` is the first step that compiles the code, and where a new warning fails the build.
- This workflow is an outline and is not run here:

```yaml
steps:
  - uses: actions/checkout@<pinned release>
  - run: ./gradlew ktlintCheck
  - run: ./gradlew detekt
  - run: ./gradlew test
  - run: ./gradlew build
```

- Compare Lambdaria's Rust: the job `ci` in `.github/workflows/ci.yml` runs `cargo fmt --check`, then `cargo clippy --all-targets -- -D warnings`, then `cargo test --workspace` against a PostgreSQL container, and last the client's release build. Formatter, `-D warnings` and tests map to `ktlintCheck`, `-Werror` and `test`.
````

```notes
4 = "The compiler flag lives in the build file, and it acts where the code is compiled."
```

## incident-new-warning.log

{{quiz:c4-incident-1}}

# Extra: @Suppress and @OptIn

- `@Suppress` silences a named warning on what it annotates.
- Small scope and a reason: otherwise it also hides the next warning.
- `@OptIn` is a promise that you know an API is marked as risky.

## ideia.md

````md
# Extra: @Suppress and @OptIn
- `@Suppress("NAME")` silences the warning with that id on the declaration or expression it annotates. `UNCHECKED_CAST` is the id of the cast warning from chapter 1.
- Put it on the smallest thing that carries the warning, and write the reason in a comment: why this cast is safe. The first example silences one local variable and still builds with `-Werror`.
- A `@Suppress` on a class or a file, or with a long list of ids, also hides the warnings that someone adds there later. The tool cannot tell the one you meant from the new one.
- Never use it to turn a build green. If you cannot write why the code is safe, fix the code.
- An API can be marked with an annotation that is itself marked `@RequiresOptIn`. A caller that has not opted in does not compile when the level is `ERROR`, which is the default, and only gets a warning at level `WARNING`.
- `@OptIn(Marker::class)` on the caller says: I know the risk. Put it on the smallest function, not on the whole file.
- The second example opts in and runs. The third forgets, and the compile fails.
- See the Kotlin docs, "Opt-in requirements".
````

```notes
3 = "Wide scope hides future warnings as well."
5 = "The default level makes the missing opt-in an error."
```

## suppress.kt

```kotlin
fun firstScore(raw: Any): Int {
    // The score table is only ever filled with a List<Int>, and a test covers it.
    @Suppress("UNCHECKED_CAST")
    val scores = raw as List<Int>
    return scores.first()
}

fun main() {
    println(firstScore(listOf(7, 9)))
}
```

```output
7
```

```notes
2 = "The reason comes first, so a reader can judge it."
3 = "One id, on one declaration."
```

## opt_in.kt

```kotlin
@RequiresOptIn(message = "The trial API may change without notice.")
annotation class TrialApi

@TrialApi
fun rollTrial(seed: Int): Int = seed * 7 % 10

@OptIn(TrialApi::class)
fun main() {
    println(rollTrial(3))
}
```

```output
1
```

```notes
1 = "A marker annotation: whoever uses a marked API must opt in."
4 = "This function carries the marker."
7 = "The caller opts in, and the code builds."
```

## opt_in_missing.kt

```kotlin
@RequiresOptIn(message = "The trial API may change without notice.")
annotation class TrialApi

@TrialApi
fun rollTrial(seed: Int): Int = seed * 7 % 10

fun main() {
    println(rollTrial(3))
}
```

```output
opt_in_missing.kt:8:13: error: the trial API may change without notice.
    println(rollTrial(3))
            ^^^^^^^^^
```

```notes
8 = "Without the opt-in, the use of a marked function is an error."
```

## trap-suppress.kt

{{quiz:c5-trap-1}}

## incident-freight.log

{{quiz:c5-incident-1}}
