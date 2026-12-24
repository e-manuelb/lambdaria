+++
title = "Undefined behavior"
npc = "Master Ísis Névoa"
hello = [
  "In the mist, the map promises nothing. Whoever steps off it cannot complain about the ground.",
  "Let's light the lanterns before walking.",
]
after = "The mist is still there; now you know where it starts."

[techniques.c-overflow-checked-size-computations]
name = "Overflow-checked size computations"
desc = "Before allocating or indexing, compute the size with `ckd_mul` or compare without adding, and reject what does not fit."

[techniques.c-run-tests-under-asan-and-ubsan]
name = "Run tests under ASan and UBSan"
desc = "Sanitizers turn a silent error into a report, but only in code the tests execute."

[techniques.c-nullptr-after-free]
name = "Set a pointer to `nullptr` after `free` when it lives on"
desc = "A long-lived pointer should not keep the address of a dead block."

+++

# Three kinds of not defined

- Implementation-defined: documented.
- Unspecified: one of several options.
- Undefined: no guarantee at all.

## idea.md

```md
# Three kinds of not defined
- Implementation-defined: each compiler and platform chooses and documents, such as whether `char` is signed.
- Unspecified: there are a few valid options and none is promised, such as the order in which a call's arguments are evaluated.
- Undefined (UB): the standard requires nothing; the whole program loses its guarantees.
- Only the first can be looked up in a manual and relied on.
- See C23, "Terms and definitions", and SEI CERT C, `MSC15-C`.
```

## choices.c

```c
#include <limits.h>
#include <stdio.h>

int main(void) {
    printf("char signed: %d\n", CHAR_MIN < 0);
    printf("-8 >> 1 = %d\n", -8 >> 1);
    printf("int: %zu bytes\n", sizeof(int));
    return 0;
}
```

```output
char signed: 1
-8 >> 1 = -4
int: 4 bytes
```

```notes
6 = "Values of this machine and compiler, documented by them."
```

# The compiler counts on you

- The optimizer assumes there is no UB.
- A test may vanish.
- The sanitizer shows the cause.

## idea.md

```md
# The compiler counts on you
- When optimizing, the compiler may suppose the program never does UB and simplify from there.
- As overflowing an `int` is UB, `x + 1 > x` may become just `true`.
- The same code may behave one way without optimization and another with `-O2`.
- Running with the sanitizers shows the operation the standard does not define.
- A `volatile` read keeps the compiler from finding out the value before the run.
```

## optimized.c

```c
#include <limits.h>
#include <stdio.h>

static bool has_room(int used) { return used + 1 > used; }

int main(void) {
    volatile int source = INT_MAX;
    printf("%d\n", has_room(source));
    return 0;
}
```

```output
1
```

```notes
4 = "With `-O2` it prints 1, even at the largest `int`."
```

## watched.c

```c
#include <limits.h>
#include <stdio.h>

static bool has_room(int used) { return used + 1 > used; }

int main(void) {
    volatile int source = INT_MAX;
    printf("%d\n", has_room(source));
    return 0;
}
```

```output
watched.c:4:46: runtime error: signed integer overflow: 2147483647 + 1 cannot be represented in type 'int'
SUMMARY: UndefinedBehaviorSanitizer: undefined-behavior watched.c:4:46
```

```notes
4 = "The same program, now with the sanitizer pointing at the sum."
```

## trap_copy.c

{{quiz:c2-trap-1}}

## incident_release.log

{{quiz:c2-incident-1}}

# No value and wrong type

- Reading a local with no value is a bug.
- `-Wall` finds many cases.
- Reread bytes with `memcpy`.

## idea.md

```md
# No value and wrong type
- A local variable or a `malloc` block starts with no defined value; reading it before writing is a bug.
- When the path with no write is visible, clang warns.
- Strict aliasing: an object may only be accessed through its own type (or a character type). Casting the pointer to another type and reading is UB.
- To see the bytes of a value as another type, copy them with `memcpy`.
```

## value_warning.c

```c
static int bonus(int level) {
    int extra;
    if (level > 10) {
        extra = 5;
    }
    return extra;
}

int main(void) { return bonus(20) - 5; }
```

```output
value_warning.c:3:9: warning: variable 'extra' is used uninitialized whenever 'if' condition is false [-Wsometimes-uninitialized]
    3 |     if (level > 10) {
      |         ^~~~~~~~~~
value_warning.c:6:12: note: uninitialized use occurs here
    6 |     return extra;
      |            ^~~~~
value_warning.c:3:5: note: remove the 'if' if its condition is always true
    3 |     if (level > 10) {
      |     ^~~~~~~~~~~~~~~
value_warning.c:2:14: note: initialize the variable 'extra' to silence this warning
    2 |     int extra;
      |              ^
      |               = 0
1 warning generated.
```

```notes
3 = "With `level` 10 or less, `extra` never gets a value."
```

## bit_pattern.c

```c
#include <stdint.h>
#include <stdio.h>
#include <string.h>

int main(void) {
    float price = 1.5f;
    uint32_t bits = 0;
    memcpy(&bits, &price, sizeof bits);
    printf("%08x\n", bits);
    return 0;
}
```

```output
3fc00000
```

```notes
8 = "A byte by byte copy is allowed for any type."
```

# Order and dead addresses

- Modifying and using with no order is UB.
- There is a warning for the visible cases.
- A freed pointer becomes `nullptr`.

## idea.md

```md
# Order and dead addresses
- Modifying a variable and using it in the same expression with no order between the two is UB: `seats[turn] = turn++`.
- clang warns with `-Wunsequenced`. Split it into two statements.
- MemorySanitizer is another clang tool, aimed at reads of uninitialized memory, which ASan does not report.
- After `free`, a pointer that lives on, such as a field or a global, gets `nullptr`: the next test works and a second `free` does nothing.
```

## order_warning.c

```c
int main(void) {
    int turn = 0;
    int seats[4] = {0};
    seats[turn] = turn++;
    return seats[0];
}
```

```output
order_warning.c:4:23: warning: unsequenced modification and access to 'turn' [-Wunsequenced]
    4 |     seats[turn] = turn++;
      |           ~~~~        ^
1 warning generated.
```

```notes
4 = "Which value of `turn` picks the slot? The standard does not say."
```

## session.c

```c
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static char* token = nullptr;

static void close_session(void) {
    free(token);
    token = nullptr;
}

int main(void) {
    token = strdup("ana-42");
    close_session();
    close_session();
    printf("open: %d\n", token != nullptr);
    return 0;
}
```

```output
open: 0
```

```notes
9 = "The global stops pointing at the dead block."
```

## incident_session.log

{{quiz:c4-incident-1}}

# Why it exists, and the net

- UB lets the compiler go fast.
- Sanitizers only see what runs.
- Production may add defenses.

## idea.md

```md
# Why it exists, and the net
- UB exists so that C can run on very different machines and the compiler can optimize without checking every operation.
- ASan and UBSan check the execution: what the tests do not execute is not checked.
- Hardened builds add defenses in production, such as `-D_FORTIFY_SOURCE=3` and `-fstack-protector-strong`.
- Those defenses limit the damage; they do not fix the bug.
```

## shifting.c

```c
#include <stdio.h>

static int flag(int bit) { return 1 << bit; }

int main(void) {
    printf("%d\n", flag(3));
    printf("%d\n", flag(40));
    return 0;
}
```

```output
8
shifting.c:3:37: runtime error: shift exponent 40 is too large for 32-bit type 'int'
SUMMARY: UndefinedBehaviorSanitizer: undefined-behavior shifting.c:3:37
```

```notes
3 = "Only the call with 40 goes past the limit, and only it produces a report."
```

## incident_advisory.log

{{quiz:c5-incident-1}}
