+++
title = "Gradle builds and modules"
npc = "Master Aldo Travado"
hello = [
  "Welcome, traveler. A build that works only on my machine is a rumor, not a build. Here we write down every version and every rule, so the next person gets the same result.",
  "I will teach you to read the files of a Gradle build, to keep versions in one place, to split code into modules with doors that close, and to freeze the build so it does not change under your feet.",
]
after = "Well done. Your versions are written down in one place, your modules keep their insides to themselves, and your build gives the same result tomorrow."

[techniques.one-version-catalog-for-the-build]
name = "One version catalog for the whole build"
desc = "Versions and coordinates live in `gradle/libs.versions.toml`, and the modules use accessors such as `libs.ktor.server.core`. A family of libraries shares one `version.ref`, so one edit moves them all."

[techniques.internal-for-a-modules-inside]
name = "Use `internal` for a module's insides"
desc = "`internal` makes a declaration visible only inside its module, and `implementation` keeps a dependency out of the consumers' classpath. What is not part of the contract stays out of reach."

[techniques.commit-the-gradle-wrapper]
name = "Commit the Gradle wrapper"
desc = "`gradlew`, `gradlew.bat` and the `gradle/wrapper/` folder go into the repository, so everyone builds with the Gradle version named in `gradle-wrapper.properties`. Nobody installs Gradle, and upgrading is one reviewed line."

[techniques.lock-dependency-versions]
name = "Lock the dependency versions"
desc = "A dynamic version such as `3.6.+` is decided on the day of the build. Fix the versions, and freeze the whole resolution with `gradle.lockfile`, committed, so a library cannot change under the same commit."
+++

# Settings and build files

- A Gradle build is Kotlin code in files: `settings.gradle.kts` first, then one `build.gradle.kts` per module.
- A dependency is a coordinate, `group:name:version`, and the version can be fixed or dynamic.
- Gradle files and commands are not run in this lesson: they are shown without an output.

## ideia.md

````md
# Settings and build files
- A Gradle build is code, in Kotlin. `settings.gradle.kts` runs first and says which modules exist. Each module has a `build.gradle.kts` that says how to build it.
- In `settings.gradle.kts`, `rootProject.name` names the build and `include(":core:domain")` adds a module. A path with colons is a folder path: `:core:domain` lives in `core/domain`. The second example does that mapping.
- In `build.gradle.kts`, `plugins { }` says what the module can do, `repositories { }` where to download from and `dependencies { }` what it needs, each one under a configuration such as `implementation` or `testImplementation`.
- A dependency is a coordinate, `group:name:version`. The version is the part that bites: `1.11.0` is fixed, while `1.+` and `latest.release` are dynamic and ask the repository at build time. The first example tells them apart.
- The `.kts` files and the `gradle` commands are not run here, since the examples of this lesson are plain `kotlinc` programs. They appear as `text` blocks, without an output.

```text
// settings.gradle.kts
rootProject.name = "shop"
include(":app", ":core:domain")
```

```text
// build.gradle.kts of :app
plugins {
    kotlin("jvm") version "2.5.0"
}

repositories {
    mavenCentral()
}

dependencies {
    implementation("io.ktor:ktor-server-core:3.6.2")
    testImplementation(kotlin("test"))
}
```

- See the Kotlin docs, "Gradle".
````

```notes
2 = "The build files are Kotlin, the language you already know."
3 = "Each colon in the path is one folder level."
5 = "A dynamic version is decided when the build runs, not when it was written."
```

## coordinate.kt

```kotlin
data class Coordinate(val group: String, val name: String, val version: String) {
    val isDynamic: Boolean
        get() = version.contains('+') || version.startsWith("latest.")
}

fun parse(notation: String): Coordinate {
    val parts = notation.split(":")
    require(parts.size == 3) { "expected group:name:version, got '$notation'" }
    return Coordinate(parts[0], parts[1], parts[2])
}

fun main() {
    val notations = listOf(
        "org.jetbrains.kotlinx:kotlinx-coroutines-core:1.11.0",
        "io.ktor:ktor-server-core:3.+",
        "org.slf4j:slf4j-simple:latest.release",
        "org.slf4j:slf4j-api",
    )
    for (notation in notations) {
        try {
            val coordinate = parse(notation)
            val kind = if (coordinate.isDynamic) "dynamic" else "fixed"
            println("${coordinate.name}: ${coordinate.version} is $kind")
        } catch (e: IllegalArgumentException) {
            println("error: ${e.message}")
        }
    }
}
```

```output
kotlinx-coroutines-core: 1.11.0 is fixed
ktor-server-core: 3.+ is dynamic
slf4j-simple: latest.release is dynamic
error: expected group:name:version, got 'org.slf4j:slf4j-api'
```

```notes
3 = "The `+` and `latest.` forms are the dynamic ones."
8 = "A coordinate without a version is refused here."
```

## included.kt

```kotlin
fun directoryOf(path: String): String = path.removePrefix(":").replace(':', '/')

fun parentOf(path: String): String = path.substringBeforeLast(':').ifEmpty { "(root)" }

fun main() {
    val included = listOf(":app", ":core", ":core:domain", ":core:storage")
    for (path in included) {
        println("$path -> folder ${directoryOf(path)}, parent ${parentOf(path)}")
    }
}
```

```output
:app -> folder app, parent (root)
:core -> folder core, parent (root)
:core:domain -> folder core/domain, parent :core
:core:storage -> folder core/storage, parent :core
```

```notes
1 = "The leading colon goes, and the other colons become slashes."
```

# Version catalogs

- A catalog is one file with every version and coordinate of the build.
- A module uses an entry through an accessor: the alias `ktor-server-core` becomes `libs.ktor.server.core`.
- Libraries of the same family share one version entry, so one edit moves them all.

## ideia.md

````md
# Version catalogs
- A version catalog is a file, `gradle/libs.versions.toml`, that holds the versions and the coordinates of the whole build in one place. Gradle reads it by default and every module can use it.
- `[versions]` names a version once. `[libraries]` lists coordinates, and `version.ref` points to a name in `[versions]`. `[plugins]` does the same for plugins.
- The build refers to an entry through an accessor that Gradle generates: the alias `ktor-server-core` becomes `libs.ktor.server.core`, dashes turned into dots. The first example shows the mapping and the resolved coordinate.
- Two libraries of one family share one `version.ref`, so they cannot drift apart. The second example edits one version and both libraries move (the newer version in it is made up).
- A typo in an accessor is a build error, and the IDE completes the names. A coordinate written as a string in some `build.gradle.kts` gets none of that.
- The catalog and the build files are not run here: they are `text` blocks.

```text
# gradle/libs.versions.toml
[versions]
kotlin = "2.5.0"
ktor = "3.6.2"

[libraries]
ktor-server-core = { module = "io.ktor:ktor-server-core", version.ref = "ktor" }
ktor-server-netty = { module = "io.ktor:ktor-server-netty", version.ref = "ktor" }
kotlin-test = { module = "org.jetbrains.kotlin:kotlin-test", version.ref = "kotlin" }

[plugins]
kotlin-jvm = { id = "org.jetbrains.kotlin.jvm", version.ref = "kotlin" }
```

```text
// build.gradle.kts
plugins {
    alias(libs.plugins.kotlin.jvm)
}

dependencies {
    implementation(libs.ktor.server.core)
    implementation(libs.ktor.server.netty)
    testImplementation(libs.kotlin.test)
}
```

- See the Kotlin docs, "Configure a Gradle project".
````

```notes
3 = "The version is written once, and each library points to it."
4 = "The alias becomes a dotted accessor."
5 = "One name for the family: the versions cannot drift apart."
```

## catalog.kt

```kotlin
data class Library(val group: String, val name: String, val versionRef: String)

fun accessor(alias: String): String = "libs." + alias.replace('-', '.')

fun main() {
    val versions = mapOf("ktor" to "3.6.2", "coroutines" to "1.11.0")
    val libraries = mapOf(
        "ktor-server-core" to Library("io.ktor", "ktor-server-core", "ktor"),
        "ktor-server-netty" to Library("io.ktor", "ktor-server-netty", "ktor"),
        "coroutines-core" to Library("org.jetbrains.kotlinx", "kotlinx-coroutines-core", "coroutines"),
    )
    for ((alias, library) in libraries) {
        val version = versions.getValue(library.versionRef)
        println("${accessor(alias)} -> ${library.group}:${library.name}:$version")
    }
}
```

```output
libs.ktor.server.core -> io.ktor:ktor-server-core:3.6.2
libs.ktor.server.netty -> io.ktor:ktor-server-netty:3.6.2
libs.coroutines.core -> org.jetbrains.kotlinx:kotlinx-coroutines-core:1.11.0
```

```notes
3 = "Dashes become dots."
13 = "Each library looks its version up by name."
```

## bump.kt

```kotlin
data class Library(val group: String, val name: String, val versionRef: String)

fun render(versions: Map<String, String>, libraries: List<Library>): List<String> =
    libraries.map { "${it.group}:${it.name}:${versions.getValue(it.versionRef)}" }

fun main() {
    val libraries = listOf(
        Library("io.ktor", "ktor-server-core", "ktor"),
        Library("io.ktor", "ktor-server-netty", "ktor"),
    )
    val before = mapOf("ktor" to "3.6.2")
    val after = before + ("ktor" to "3.6.3")
    println("before:")
    render(before, libraries).forEach { println("  $it") }
    println("after one edit:")
    render(after, libraries).forEach { println("  $it") }
}
```

```output
before:
  io.ktor:ktor-server-core:3.6.2
  io.ktor:ktor-server-netty:3.6.2
after one edit:
  io.ktor:ktor-server-core:3.6.3
  io.ktor:ktor-server-netty:3.6.3
```

```notes
12 = "One edit to the catalog entry."
16 = "Both libraries moved."
```

## incident-depot.log

{{quiz:c2-incident-1}}

# Modules, api and internal

- `implementation` keeps a dependency to this module, and `api` passes it on to consumers.
- `internal` is the same idea in the code: visible inside the module only.

## ideia.md

````md
# Modules, api and internal
- A build with modules splits the code into parts that depend on each other: `:app` uses `:core`. In a `build.gradle.kts`, `implementation(project(":core"))` makes `:core` available to this module only.
- `api(project(":model"))` also hands `:model` to whoever depends on this module (the `api` configuration comes with the `java-library` plugin). Prefer `implementation`: a consumer sees only what you expose on purpose. The third example computes both classpaths of a small graph.
- `internal` is the same idea in the code: visible in its own module and nowhere else. A module is a set of Kotlin sources compiled together, in Gradle one source set of one project.
- One file is one module for `kotlinc`, so the first example imports an `internal` class of a pinned library instead, and the compiler refuses it from another module. The message names the file where the class is declared.
- `private` is narrower (the class or the file) and `public` is the default.
- Compare Lambdaria's Rust: the root `Cargo.toml` lists the workspace members, as `include` lists modules, and `pub(crate)` in `crates/server/src/lib.rs` plays the role of `internal`.
- The `build.gradle.kts` below is not run here.

```text
// build.gradle.kts of :core
plugins {
    `java-library`
    kotlin("jvm")
}

dependencies {
    api(project(":model"))
    implementation(project(":storage"))
}
```

- See the Kotlin docs, "Configure a Gradle project".
````

```notes
2 = "Only this module sees `:core`."
3 = "`api` exposes the dependency to consumers."
4 = "Visible in the module and nowhere else."
```

## outside.kt

```kotlin
import kotlinx.coroutines.internal.Symbol

fun main() {
    val mark = Symbol("DONE")
    println(mark)
}
```

```output
outside.kt:1:36: error: cannot access 'class Symbol : Any': it is internal in file.
import kotlinx.coroutines.internal.Symbol
                                   ^^^^^^
outside.kt:4:16: error: cannot access 'class Symbol : Any': it is internal in file.
    val mark = Symbol("DONE")
               ^^^^^^
```

```notes
1 = "The class is `internal` in another module."
4 = "The use is refused too."
```

## visibility.kt

```kotlin
class Ledger {
    private val entries = mutableListOf<Int>()

    internal fun record(amount: Int) {
        entries.add(amount)
    }

    fun total(): Int = entries.sum()
}

internal fun audit(ledger: Ledger): String = "audited total ${ledger.total()}"

fun main() {
    val ledger = Ledger()
    ledger.record(40)
    ledger.record(2)
    println(audit(ledger))
}
```

```output
audited total 42
```

```notes
2 = "`private` is open to this class only."
4 = "`internal` is open to the rest of this module."
```

## classpath.kt

```kotlin
enum class Kind { API, IMPLEMENTATION }

data class Edge(val target: String, val kind: Kind)

val graph = mapOf(
    "app" to listOf(Edge("core", Kind.IMPLEMENTATION)),
    "core" to listOf(Edge("model", Kind.API), Edge("storage", Kind.IMPLEMENTATION)),
    "model" to emptyList(),
    "storage" to listOf(Edge("driver", Kind.API)),
    "driver" to emptyList(),
)

fun exposed(module: String): List<String> =
    graph.getValue(module).filter { it.kind == Kind.API }.flatMap { listOf(it.target) + exposed(it.target) }

fun everything(module: String): List<String> =
    graph.getValue(module).flatMap { listOf(it.target) + everything(it.target) }

fun compileClasspath(module: String): List<String> =
    graph.getValue(module).flatMap { listOf(it.target) + exposed(it.target) }

fun main() {
    println("app compiles against: ${compileClasspath("app")}")
    println("app runs with: ${everything("app")}")
    println("core compiles against: ${compileClasspath("core")}")
}
```

```output
app compiles against: [core, model]
app runs with: [core, model, storage, driver]
core compiles against: [model, storage, driver]
```

```notes
7 = "`model` is exposed with `api`, `storage` is not."
19 = "The compile classpath adds only what each dependency exposes."
24 = "At run time everything must be there."
```

## incident-maps.log

{{quiz:c3-incident-1}}

# The wrapper and locked versions

- The wrapper pins the Gradle version, and a lock file pins every library, until someone changes them on purpose.
- A dynamic version is decided on the day of the build.

## ideia.md

````md
# The wrapper and locked versions
- The Gradle wrapper is a script plus a small jar in the repository. `./gradlew build` downloads the Gradle named in `gradle/wrapper/gradle-wrapper.properties`. The third example reads it.
- Create it once with `gradle wrapper --gradle-version <version>`, then commit `gradlew`, `gradlew.bat` and the whole `gradle/wrapper/` folder.
- A dynamic version (`3.6.+`) is decided by the repository on the day of the build. The first example resolves one on two days.
- A lock file freezes the whole resolution, your libraries' dependencies too. `./gradlew dependencies --write-locks` writes `gradle.lockfile`, and you commit it. The second example refreshes a lock on purpose.
- Compare Lambdaria: the root `Cargo.lock` (ADR 001) pins every crate, and `crates/content/data/kotlin-examples/` has `lock.txt`.
- Not run here.

```bash
gradle wrapper --gradle-version <version>
./gradlew dependencies --write-locks
```

```text
// build.gradle.kts
dependencyLocking {
    lockAllConfigurations()
}
```

- See the Kotlin docs, "Gradle".
````

```notes
2 = "The script fetches the Gradle the project asks for."
4 = "The same commit can build differently a week later."
5 = "The lock covers the libraries of your libraries too."
```

## dynamic.kt

```kotlin
fun parts(version: String): List<Int> = version.split(".").map { it.toInt() }

val byNumber = Comparator<String> { a, b ->
    val left = parts(a)
    val right = parts(b)
    left.indices.map { left[it].compareTo(right[it]) }.firstOrNull { it != 0 } ?: 0
}

fun resolve(requested: String, available: List<String>): String {
    if (!requested.endsWith(".+")) return requested
    val prefix = requested.removeSuffix("+")
    return available.filter { it.startsWith(prefix) }.maxWithOrNull(byNumber)
        ?: error("nothing matches $requested")
}

fun main() {
    val monday = listOf("3.5.0", "3.6.1", "3.6.2")
    val friday = monday + "3.6.3"
    for (requested in listOf("3.6.+", "3.6.2")) {
        println("$requested: monday ${resolve(requested, monday)}, friday ${resolve(requested, friday)}")
    }
}
```

```output
3.6.+: monday 3.6.2, friday 3.6.3
3.6.2: monday 3.6.2, friday 3.6.2
```

```notes
10 = "A fixed version resolves to itself."
12 = "A dynamic request takes the newest match."
18 = "A new release appeared in the meantime."
```

## locked.kt

```kotlin
fun weight(version: String): Long = version.split(".").fold(0L) { total, part -> total * 1000 + part.toLong() }

fun resolve(requested: String, available: List<String>, lock: Map<String, String>): String {
    lock[requested]?.let { return it }
    val prefix = requested.removeSuffix("+")
    return available.filter { it.startsWith(prefix) }.maxBy { weight(it) }
}

fun main() {
    val monday = listOf("3.6.1", "3.6.2")
    val friday = monday + "3.6.3"
    val lock = mapOf("3.6.+" to resolve("3.6.+", monday, emptyMap()))
    println("lock written on monday: $lock")
    println("friday, with the lock: ${resolve("3.6.+", friday, lock)}")
    println("friday, lock refreshed on purpose: ${resolve("3.6.+", friday, emptyMap())}")
}
```

```output
lock written on monday: {3.6.+=3.6.2}
friday, with the lock: 3.6.2
friday, lock refreshed on purpose: 3.6.3
```

```notes
4 = "A locked request is answered by the lock first."
14 = "The new release changes nothing."
```

## wrapper.kt

```kotlin
val properties = """
    distributionBase=GRADLE_USER_HOME
    distributionUrl=https\://services.gradle.org/distributions/gradle-9.0.0-bin.zip
    zipStoreBase=GRADLE_USER_HOME
""".trimIndent()

fun gradleVersion(text: String): String? {
    val line = text.lines().firstOrNull { it.startsWith("distributionUrl=") } ?: return null
    return Regex("gradle-(.+)-bin\\.zip").find(line)?.groupValues?.get(1)
}

fun main() {
    println("pinned Gradle: ${gradleVersion(properties)}")
    println("no wrapper file: ${gradleVersion("distributionBase=GRADLE_USER_HOME")}")
}
```

```output
pinned Gradle: 9.0.0
no wrapper file: null
```

```notes
3 = "The Gradle version is a line of this file."
14 = "No wrapper file, no pinned version."
```

## trap-dynamic.kt

{{quiz:c4-trap-1}}

## incident-dynamic.log

{{quiz:c4-incident-1}}

# Extra: the JVM toolchain and compiler options

- The toolchain names the JDK that builds the module, apart from the JDK that runs Gradle.
- Compiler options go into `compilerOptions`, in the Kotlin extension of `build.gradle.kts`.
- Set them in the build file, so every machine compiles the same way.

## ideia.md

````md
# Extra: the JVM toolchain and compiler options
- The toolchain names the JDK that builds the module, apart from the JDK that runs Gradle. `kotlin { jvmToolchain(21) }` asks for JDK 21 to compile Kotlin and Java and to run the module's tests.
- Gradle looks for a matching JDK on the machine. With the foojay resolver plugin in `settings.gradle.kts` it can also download one; without it, a missing JDK fails the build. The example imitates the choice, and does not run Gradle.
- `jvmTarget` is the bytecode level the compiler writes. With a toolchain it follows from it, so set it by hand only to aim at an older JVM than the one that builds.
- The Kotlin compiler's options live in `compilerOptions { }`. `allWarningsAsErrors` turns every warning into an error, and `progressiveMode` turns on the next language rules early.
- Write all of this in the build file and commit it: a setting that lives on one machine is a build that differs.
- Not run here: the build file is a `text` block.

```text
// build.gradle.kts
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

kotlin {
    jvmToolchain(21)
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_17)
        allWarningsAsErrors.set(true)
        progressiveMode.set(true)
    }
}
```

- See the Kotlin docs, "Compiler options in the Kotlin Gradle plugin".
````

```notes
2 = "The JDK that builds comes from the build file, not from the machine."
4 = "The bytecode level follows the toolchain unless set."
5 = "A new warning now breaks the build."
```

## toolchain.kt

```kotlin
data class Jdk(val feature: Int, val vendor: String)

fun pick(requested: Int, installed: List<Jdk>): String {
    val found = installed.firstOrNull { it.feature == requested }
    return if (found != null) "use ${found.vendor} ${found.feature}" else "no JDK $requested here: download one"
}

fun main() {
    val installed = listOf(Jdk(17, "temurin"), Jdk(25, "temurin"))
    for (requested in listOf(17, 21, 25)) {
        println("toolchain $requested: ${pick(requested, installed)}")
    }
}
```

```output
toolchain 17: use temurin 17
toolchain 21: no JDK 21 here: download one
toolchain 25: use temurin 25
```

```notes
4 = "Only an exact match counts as installed."
10 = "One build file asks, and each machine answers."
```

