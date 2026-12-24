+++
title = "From source file to running program"
npc = "Master Bento Alicerce"
hello = [
  "Welcome to the building site. Nothing stands here before it gets past the compiler.",
  "Let's raise a first program and learn to read what the compiler answers.",
]
after = "A good foundation. When the compiler complains, start with the first complaint."

[techniques.c-fix-first-diagnostic-first]
name = "Read the first compiler diagnostic first"
desc = "Fix the first message the compiler prints and build again: the later ones often come from the same cause."

[techniques.c-errors-to-stderr-nonzero-exit]
name = "Errors to stderr, with a non-zero exit code"
desc = "A failure writes to `stderr` and ends with a code other than zero. That is how the caller of the program finds out."

[techniques.c-warnings-on-and-fixed]
name = "Compile with `-Wall -Wextra` and fix every warning"
desc = "Turn warnings on from day one and let none pile up: an ignored warning hides the next one."
+++

# A program in C

- Execution starts at `int main(void)`.
- `#include <stdio.h>` brings the declaration of `printf`.
- The `return` value of `main` is the exit code.

## ideia.md

```md
# A program in C
- `#include <stdio.h>` declares the input and output functions, such as `printf`.
- Execution starts at `int main(void)`. The `void` says it takes no parameters.
- `printf` writes text. Each `%d` is replaced by the next integer argument.
- `printf` does not break the line by itself: the `\n` does.
- `return` in `main` ends the program. The number becomes the exit code, and 0 means success.
- Reaching the closing `}` of `main` without `return` is the same as `return 0;`.
- See cppreference, "Main function" and "printf, fprintf".
- See it in Lambdaria: there is no C code. Compare `crates/server/src/main.rs`, the entry point in Rust.
```

```notes
2 = "Without the `include`, the compiler does not know `printf` and rejects the call."
6 = "The shell and scripts read this number to decide whether to go on."
```

## first.c

```c
#include <stdio.h>

int main(void) {
    printf("Welcome, Lambdaria!\n");
    printf("2 + 3 = %d\n", 2 + 3);
    return 0;
}
```

```output
Welcome, Lambdaria!
2 + 3 = 5
```

```notes
3 = "Every program has exactly one `main` function."
5 = "The first argument is the text with `%d`; the second is the value that goes in its place."
```

## end_of_main.c

```c
#include <stdio.h>

int main(void) {
    printf("gate ");
    printf("open\n");
    return 0;
    printf("gate closed\n");
}
```

```output
gate open
```

```notes
5 = "Both texts come out on one line, because only the second has `\n`."
7 = "Never runs: the program already ended at the `return`."
```

# The default command

- The track builds and runs with a single command.
- Warnings and sanitizers are always on.
- `&&` runs the program only if the build works.

## ideia.md

```md
# The default command
- The command is `clang -std=c23 -Wall -Wextra -g -fsanitize=address,undefined -o app division.c && ./app`.
- `clang` is the compiler, and `-std=c23` picks the version of the language.
- `-Wall -Wextra` turns on a large set of warnings. Despite the name, not all of them.
- `-g` keeps file names and line numbers in the program, for the reports.
- `-fsanitize=address,undefined` adds checks for memory errors, which end the program, and for undefined behavior (UB), which is reported and may go on. These lessons run with `UBSAN_OPTIONS=halt_on_error=1`, which stops at the first report.
- `-o app` names the executable, and `./app` runs it.
- `&&` runs the right side only if the left one ends with code 0.
- See the Clang docs, "Clang Compiler User's Manual".
```

```notes
4 = "With warnings off, the compiler silently accepts many suspicious things."
6 = "The checks make the program slower, and they are there to find mistakes during development."
```

```panel
kind = "table"
title = "The command, part by part"
header = ["Part", "What for"]
rows = [
  ["`-std=c23`", "language version"],
  ["`-Wall -Wextra`", "warnings"],
  ["`-g`", "file and line in reports"],
  ["`-fsanitize=address,undefined`", "checks while running"],
  ["`-o app`", "name of the executable"],
]
```

## division.c

```c
#include <stdio.h>

int main(void) {
    int coins = 100;
    int players = 0;
    printf("splitting %d coins\n", coins);
    printf("each one gets %d\n", coins / players);
    return 0;
}
```

```output
splitting 100 coins
division.c:7:40: runtime error: division by zero
SUMMARY: UndefinedBehaviorSanitizer: undefined-behavior division.c:7:40
```

```notes
7 = "Dividing an integer by zero is UB. The sanitizer names the line and column, and `halt_on_error=1` stops the program there."
```

# The compiler teaches

- A diagnostic names the file, the line, the column and the reason.
- An `error` blocks the executable; a `warning` does not.
- Always start with the first one.

## ideia.md

```md
# The compiler teaches
- The shape is `file:line:column: error: reason`, followed by the source and a `^` at the exact spot.
- Read the first diagnostic first: a single slip can produce several more below it.
- A name that was not declared gives `use of undeclared identifier`.
- In C23, calling a function with no declaration before it is an error.
- A `warning` still lets the program be built, but it almost always points at a real mistake. Fix them all.
- See the Clang docs, "Clang Compiler User's Manual".
```

```notes
2 = "Often the cause is a little before the marked spot, such as at the end of the line above."
6 = "If you let one warning stay, you soon stop noticing the next one."
```

## missing_semicolon.c

```c
int main(void) {
    int health = 10
    return health;
}
```

```output
missing_semicolon.c:2:20: error: expected ';' at end of declaration
    2 |     int health = 10
      |                    ^
      |                    ;
1 error generated.
```

```notes
2 = "The `;` is missing. The `^` appears right after the `10`."
```

## leftover.c

```c
int main(void) {
    int health = 10;
    int bonus = 5;
    return health - 10;
}
```

```output
leftover.c:3:9: warning: unused variable 'bonus' [-Wunused-variable]
    3 |     int bonus = 5;
      |         ^~~~~
1 warning generated.
```

```notes
3 = "Declared and never used: the program is built, and the warning shows the leftover."
```

## trap_condition.c

{{quiz:c3-trap-1}}

## incident_include.log

{{quiz:c3-incident-1}}

# Output and exit codes

- Results go to `stdout`; errors go to `stderr`.
- Failed: end with a code other than zero.
- `exit` ends the program from any function.

## ideia.md

```md
# Output and exit codes
- `printf` writes to `stdout`. `fprintf(stderr, ...)` writes to `stderr`, the channel for errors and logs.
- Redirecting `stdout` to a file does not take `stderr` along.
- `return 1;` in `main` says something failed. `<stdlib.h>` defines `EXIT_FAILURE` and `EXIT_SUCCESS`.
- `exit(code)`, from `<stdlib.h>`, ends at once, from any function: the rest of it and of its caller never runs.
- Before leaving, `exit` still flushes the pending `stdout` text.
- See cppreference, "printf, fprintf".
- See it in Lambdaria: compare `cargo clippy -- -D warnings` in `.github/workflows/ci.yml`, where a Rust warning fails CI.
```

```notes
3 = "A `|` or a `>` takes only `stdout`."
5 = "Use `exit` sparingly: the caller of the function gets no chance to react."
```

## failure.c

```c
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    printf("opening the vault\n");
    fprintf(stderr, "error: key missing\n");
    return EXIT_FAILURE;
}
```

```output
opening the vault
exit status 1
```

```notes
6 = "Goes to `stderr`, so it is not in the output above, which is `stdout`."
7 = "In this track, `EXIT_FAILURE` is 1, and the last line shows the code."
```

## early_exit.c

```c
#include <stdio.h>
#include <stdlib.h>

static void check_level(int level) {
    if (level < 1) {
        exit(2);
    }
    printf("level %d accepted\n", level);
}

int main(void) {
    check_level(4);
    check_level(0);
    printf("done\n");
    return 0;
}
```

```output
level 4 accepted
exit status 2
```

```notes
6 = "The program ends here. `main` never gets to write `done`."
```

## trap_exit.c

{{quiz:c4-trap-1}}

## incident_cron.log

{{quiz:c4-incident-1}}

# Extra: the stages of a build

- A single command hides four stages.
- Each stage can fail for a reason of its own.

## ideia.md

```md
# The stages of a build
- Preprocessing: handles the lines that start with `#`, and `include` becomes the header's text.
- Compiling: turns that text into assembly, and syntax and type errors come out here.
- Assembling: turns the assembly into an object file, with machine code.
- Linking: the linker joins the objects and libraries and resolves every function used.
- `-E` stops after the preprocessor, `-S` stops at assembly and `-c` stops at the object.
- A program of several files compiles each `.c` on its own and links the objects at the end.
- See the Clang docs, "Clang Compiler User's Manual".
```

```notes
5 = "A function that is declared, but defined in no object, gets through compiling and fails here."
```

```panel
kind = "table"
title = "From text to executable"
header = ["Stage", "Input", "Output"]
rows = [
  ["preprocessing", "`.c` and headers", "expanded C text"],
  ["compiling", "expanded text", "`.s`"],
  ["assembling", "`.s`", "`.o`"],
  ["linking", "`.o` and libraries", "executable"],
]
```

## stages.sh

```bash
clang -std=c23 -E map.c -o map.i
clang -std=c23 -S map.c -o map.s
clang -std=c23 -c map.c -o map.o
clang map.o -o app
```

```notes
1 = "Open the `.i` to see the text the compiler really reads."
4 = "Only the linker works here."
```

## incident_link.log

{{quiz:c5-incident-1}}
