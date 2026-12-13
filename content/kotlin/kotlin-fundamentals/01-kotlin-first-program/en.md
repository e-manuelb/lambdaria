+++
title = "From kotlinc to a running program"
npc = "Master Violeta Compilada"
hello = [
  "Welcome to the lilac workshop. Here a program is one file and one command.",
  "Let's compile it, run it, and learn to read what the compiler tells you.",
]
after = "Good. When the compiler complains, start at the top. It is usually right."

[techniques.read-the-first-diagnostic]
name = "Read the first diagnostic first"
desc = "Fix the first error the compiler prints and compile again: the next ones are often fallout from the same cause. Treat a warning as an error that has not happened yet."

[techniques.val-by-default]
name = "val by default, var when it must change"
desc = "Declare with `val` and switch to `var` only for a value that really changes. The compiler then rejects every accidental reassignment."

[techniques.templates-not-concatenation]
name = "Templates instead of concatenation"
desc = "Write `\"Hello, $name\"` and `${expr}` instead of gluing strings with `+`. Send errors to `System.err`, not to stdout."
+++

# A first program

- A Kotlin program starts at `fun main`.
- `println` prints a line of text.
- `kotlinc` compiles to a jar, and `java -jar` runs it.

## ideia.md

```md
# A first program
- A program starts at `fun main`, which may take `args: Array<String>`.
- `println` prints a line, and `print` prints without the line break.
- `kotlinc main.kt -include-runtime -d main.jar` compiles the file into a jar.
- `java -jar main.jar` runs the jar.
- The top-level functions of `main.kt` become static methods of a class named `MainKt`.
- A line needs no `;` at the end.
- See it in Lambdaria: it has no Kotlin code. Compare Lambdaria's own first program, the server's `main` in `crates/server/src/main.rs`. See the Kotlin docs, "Basic syntax".
```

```notes
4 = "`-include-runtime` puts the Kotlin library inside the jar. The extra chapter shows why that matters."
5 = "The name comes from the file: `main.kt` gives `MainKt`, which is the class `java` starts."
```

## main.kt

```kotlin
fun main(args: Array<String>) {
    println("Hello, Lambdaria!")
    println(2 + 3)
    println(args.size)
}
```

```output
Hello, Lambdaria!
5
0
```

```notes
1 = "`args` holds the command-line arguments. It is optional: `fun main()` also starts a program."
3 = "Arithmetic is an expression, and `println` prints its value."
4 = "No arguments were given, so the size is 0."
```

# Values

- `val` is assigned once. `var` can change.
- The compiler infers the type, and you may write it.
- `const val` is a constant known at compile time.

## ideia.md

```md
# Values
- `val` declares a name that is assigned once. `var` declares one that can change.
- Start with `val`. Switch to `var` only when the value really changes.
- The compiler infers the type: `val score = 10` is an `Int`.
- You may write the type: `val score: Int = 10`. It is required when there is no initial value.
- `val` fixes the name, not the object behind it: a mutable object can still change inside.
- `const val` is a constant known at compile time. It is `UPPER_CASE`, at the top level or in an `object`.
- See the Kotlin docs, "Basic syntax".
```

```notes
2 = "A `val` tells the reader that the name never points elsewhere."
4 = "Without an initial value, the compiler has nothing to infer from."
6 = "Only numbers, `Boolean`, `Char` and `String` can be `const`."
```

```panel
kind = "table"
title = "val, var or const val"
header = ["Keyword", "Reassign?", "Value known when"]
rows = [
  ["`val`", "no", "the program runs"],
  ["`var`", "yes", "the program runs"],
  ["`const val`", "no", "the program compiles"],
]
```

## values.kt

```kotlin
const val MAX_LIVES = 3

fun main() {
    val name = "Ada"
    var lives = MAX_LIVES
    lives -= 1
    val score: Int = 10
    val half = score / 2.0
    println(name)
    println(lives)
    println(half)
}
```

```output
Ada
2
5.0
```

```notes
1 = "The type `Int` is inferred. The name is `UPPER_CASE` by convention."
5 = "A `var`, because the next line changes it."
7 = "The type is written out. The compiler would infer the same `Int`."
8 = "An `Int` divided by a `Double` gives a `Double`, so `half` is 5.0."
```

## armadilha.kt

{{quiz:c2-trap-1}}

# Reading the compiler

- A diagnostic has a place, `error:` or `warning:`, and a message.
- Read the first diagnostic first, then compile again.
- A warning does not stop the build.

## ideia.md

```md
# Reading the compiler
- A diagnostic reads `file:line:column: error: message`, then the code line and a caret under the spot.
- `error:` stops the build. `warning:` does not, but it often points at a real mistake.
- Read the first diagnostic first. Fix it and compile again: the next ones may be fallout from the same cause.
- One misspelled declaration can break every line that uses the name.
- An example that must not compile is shown with `kotlinc` alone: no jar, only the diagnostics.
- `-Werror` turns every warning into a failure.
- See the Kotlin docs, "Kotlin command-line compiler".
```

```notes
3 = "Many errors share one root. After the first fix, the list is often shorter or empty."
5 = "No jar is written. What you read is what the compiler said."
```

## no_var.kt

```kotlin
fun main() {
    val lives = 3
    lives = lives - 1
    println(lives)
}
```

```output
no_var.kt:3:5: error: 'val' cannot be reassigned.
    lives = lives - 1
    ^^^^^
```

```notes
3 = "The caret points at the assignment. The message names the cause: a `val` cannot be reassigned."
```

## two_errors.kt

```kotlin
fun main() {
    val hpp = 10
    val bonus = 2
    println(hp)
    val total = hp + bonus
}
```

```output
two_errors.kt:4:13: error: unresolved reference 'hp'.
    println(hp)
            ^^
two_errors.kt:5:17: error: unresolved reference 'hp'.
    val total = hp + bonus
                ^^
```

```notes
2 = "The root cause: the name is written `hpp` here and `hp` below."
4 = "The first error. Everything after it is fallout from the same slip."
5 = "The second error, with the same cause."
```

## warning.kt

```kotlin
fun main() {
    val letter = 'a'
    println(letter.toInt())
}
```

```output
error: warnings found and -Werror specified
warning.kt:3:20: warning: 'fun toInt(): Int' is deprecated. Conversion of Char to Number is deprecated. Use Char.code property instead.
    println(letter.toInt())
                   ^^^^^
```

```notes
3 = "A warning about a deprecated function. Alone it would not stop the build; `-Werror` makes it fail."
```

## incidente-erros.log

{{quiz:c3-incident-1}}

# String templates

- `$name` and `${expr}` put values inside a string.
- A raw string between `"""` spans lines.
- Errors go to `System.err`, not to stdout.

## ideia.md

```md
# String templates
- `$name` inserts a variable, and `${expr}` inserts any expression.
- `"$name.length"` inserts `name` and then the plain text `.length`. Use `${name.length}`.
- `\$` writes a literal dollar sign.
- A raw string between `"""` keeps its line breaks and needs no escapes.
- `trimIndent()` removes the indentation shared by the lines of a raw string.
- `println` writes to stdout. `System.err.println` writes to stderr, the channel for errors.
- Redirecting stdout to a file does not capture stderr.
- See the Kotlin docs, "Strings".
```

```notes
2 = "The template stops at the first character that cannot be part of a name. The dot ends it."
5 = "Without it, the spaces used to indent the code would be part of the text."
7 = "A pipe or a redirect takes stdout. stderr still reaches the terminal."
```

```panel
kind = "table"
title = "Which template"
header = ["Written", "Inserts"]
rows = [
  ["`$name`", "the variable"],
  ["`${name.length}`", "the expression's value"],
  ["`\\$name`", "the text `$name`"],
]
```

## texts.kt

```kotlin
fun main() {
    val name = "Ada"
    val items = listOf("map", "key")
    println("Hello, $name!")
    println("$name holds ${items.size} items")
    println("price: \$5, size: ${name.length}")
    val card = """
        Name: $name
        Items: ${items.joinToString(", ")}
    """.trimIndent()
    println(card)
    System.err.println("warning: low light")
}
```

```output
Hello, Ada!
Ada holds 2 items
price: $5, size: 3
Name: Ada
Items: map, key
```

```notes
5 = "`${items.size}` is an expression, so it needs the braces."
6 = "`\\$` is a literal dollar sign."
7 = "A raw string. Each line is indented in the code, but not in the text."
10 = "`trimIndent` removes the 8 spaces the lines share."
12 = "This goes to stderr, so it is not in the output above."
```

## armadilha-modelo.kt

{{quiz:c4-trap-1}}

## incidente-stdout.log

{{quiz:c4-incident-1}}

# Extra: what the jar holds

- A `.kt` file becomes a class named after the file.
- A jar is a zip of `.class` files plus a manifest.
- `-include-runtime` adds the Kotlin library to the jar.

## ideia.md

```md
# What the jar holds
- `hello.kt` becomes the class `HelloKt`. Each top-level function becomes a static method of it.
- A jar is a zip of `.class` files and a `META-INF/MANIFEST.MF` that names the `Main-Class`.
- `-include-runtime` also copies the Kotlin standard library into the jar.
- Without it the jar is small but cannot run alone: `java` fails at the first Kotlin class it needs.
- The failure is `NoClassDefFoundError`, and it appears at start, not at compile time.
- `javap -c -p` prints a compiled class, to see what the compiler wrote.
- A stack trace names the class and the Kotlin file and line: `CrashKt.main(crash.kt:3)`.
- See the Kotlin docs, "Kotlin command-line compiler".
```

```notes
2 = "`kotlinc` can also write the manifest's `Main-Class` for you, when it finds a `main`."
4 = "A jar for other programs to use would leave the library out and depend on it instead."
6 = "`-p` includes private members. Without it, the listing shows only the public ones."
```

```panel
kind = "flow"
title = "From file to process"
steps = ["`hello.kt`", "`kotlinc`", "`HelloKt.class` in a jar", "`java -jar`", "the JVM starts `HelloKt.main`"]
```

## hello.kt

```kotlin
fun main() {
    println("Hello")
}
```

```output
Compiled from "hello.kt"
public final class HelloKt {
  public static final void main();
    Code:
         0: ldc           #8                  // String Hello
         2: getstatic     #14                 // Field java/lang/System.out:Ljava/io/PrintStream;
         5: swap
         6: invokevirtual #20                 // Method java/io/PrintStream.println:(Ljava/lang/Object;)V
         9: return

  public static void main(java.lang.String[]);
    Code:
         0: invokestatic  #23                 // Method main:()V
         3: return
}
```

```notes
1 = "This single function becomes two methods, as the listing shows."
2 = "The call to `println` becomes a call to `System.out.println`, as the listing shows."
```

## crash.kt

```kotlin
fun main() {
    println("start")
    error("no lives left")
}
```

```output
start
Exception in thread "main" java.lang.IllegalStateException: no lives left
	at CrashKt.main(crash.kt:3)
	at CrashKt.main(crash.kt)
```

```notes
3 = "`error` throws an `IllegalStateException` with this message."
```

## incidente-runtime.log

{{quiz:c5-incident-1}}
