+++
title = "Functions, headers and linkage"
npc = "Master Lia Passagem"
hello = [
  "Every bridge here has two ends: the one who calls and the one who answers.",
  "Let's see what crosses between them, and which names the other files are allowed to see.",
]
after = "Good crossing. Show your neighbours only what they need."

[techniques.c-unsigned-only-for-bits-and-sizes]
name = "Unsigned only for bits and sizes"
desc = "A quantity that takes part in math, or may be handed a negative, is signed: `unsigned` turns -1 into a huge number without a word."

[techniques.c-declare-once-in-a-header]
name = "Declare once, in a header both sides include"
desc = "Do not copy a declaration by hand: the file that defines and the files that call include the same `.h`, so the compiler can check them."

[techniques.c-static-for-file-private]
name = "`static` on what only this file uses"
desc = "A helper or variable private to a `.c` gets `static`, and no other file can see it or clash with it."
+++

# Functions and arguments

- A function is declared before it is used.
- Arguments are passed by value.
- Each argument is converted to the parameter's type.

## ideia.md

```md
# Functions and arguments
- A prototype, such as `int twice(int n);`, gives the name, the parameter types and the return type, before the first call.
- `void` as the return type means nothing comes back.
- A parameter is a copy: changing it does not change the caller's variable. To hand a result back, use `return`.
- The value passed is converted to the parameter's type, often in silence: a `double` loses its fraction, and a negative in an `unsigned` becomes huge.
- So use a signed type for quantities, and keep `unsigned` for bit masks and sizes.
- See cppreference, "Function declarators".
```

```notes
4 = "`-Wall -Wextra` does not warn about every conversion."
```

## by_value.c

```c
#include <stdio.h>

static int doubled(int coins);

int main(void) {
    int purse = 25;
    int bigger = doubled(purse);
    printf("purse %d, result %d\n", purse, bigger);
    return 0;
}

static int doubled(int coins) {
    coins = coins * 2;
    return coins;
}
```

```output
purse 25, result 50
```

```notes
3 = "The prototype lets `main` call a function that is defined further down."
13 = "Changes only the copy."
```

## conversion.c

```c
#include <stdio.h>

static void show_floor(int floor) { printf("floor %d\n", floor); }

static void show_mask(unsigned mask) { printf("door open: %u\n", mask & 1u); }

int main(void) {
    double height = 3.9;
    show_floor(height);
    show_mask(5u);
    return 0;
}
```

```output
floor 3
door open: 1
```

```notes
9 = "3.9 becomes 3 on the way in."
5 = "A bit mask is a natural use of `unsigned`."
```

# Headers

- A `.h` holds declarations.
- A `.c` holds definitions.
- An include guard stops a second copy.

## ideia.md

```md
# Headers
- A declaration says that a name exists; a definition creates it. A name has one definition in the whole program.
- The `.h` carries the prototypes; the matching `.c` defines the functions and includes its own header.
- `#include "file.h"` pastes the text of your own file; `<...>` is for system headers.
- An include guard (`#ifndef`, `#define`, `#endif`) or `#pragma once` makes a second paste of the same header empty.
- The compiler sees one `.c` at a time: it only knows what that file and its headers say.
- See the C23 standard, "Linkages of identifiers".
```

```notes
4 = "`#pragma once` is not in the standard, but the common compilers accept it."
```

## ticket.h

```c
#ifndef TICKET_H
#define TICKET_H

int ticket_price(int age);

#endif
```

```notes
1 = "If the name is already defined, everything up to `#endif` is skipped."
```

## ticket.c

```c
#include "ticket.h"

int ticket_price(int age) { return age < 12 ? 5 : 10; }
```

```notes
1 = "Including its own header lets the compiler compare the two."
```

## trap_prototype.c

{{quiz:c2-trap-1}}

# Linkage

- `static` keeps a name inside its file.
- `extern` points at a definition elsewhere.
- The linker joins the names.

## ideia.md

```md
# Linkage
- By default, a function and a global variable have external linkage: any `.c` of the program may use them.
- With `static` in front, the name belongs to that file only.
- `extern int count;` declares a variable that is defined in some file; it reserves no space.
- A declared name that no object defines gives `undefined reference` at link time. Two definitions of the same name give `multiple definition`.
- See cppreference, "Storage-class specifiers".
- See it in Lambdaria: compare `pub` and the modules in `crates/shared/src/lib.rs`, where nothing is public unless it says so.
```

```notes
3 = "Without `static`, a helper is visible to the whole program."
```

## visits.c

```c
#include <stdio.h>

static int visits = 0;

static void enter(void) { visits += 1; }

int main(void) {
    enter();
    enter();
    printf("visits: %d\n", visits);
    return 0;
}
```

```output
visits: 2
```

```notes
3 = "Only this file can reach `visits`."
```

## no_definition.c

```c
int tax_of(int price);

int main(void) { return tax_of(100); }
```

```output
/usr/bin/ld: no_definition.o: in function `main':
no_definition.c:(.text+0x15): undefined reference to `tax_of'
clang: error: linker command failed with exit code 1 (use -v to see invocation)
```

```notes
1 = "The compiler accepts the promise; the linker asks who keeps it."
```

## incident_setting.log

{{quiz:c3-incident-1}}

## incident_helper.log

{{quiz:c3-incident-2}}

# `static` locals and the stack

- A `static` local lives for the whole run.
- Each call gets a new frame.
- Recursion needs a stop.

## ideia.md

```md
# `static` locals and the stack
- A common local variable is born in the call and dies at the return.
- A `static` local is initialized only once and keeps its value from one call to the next.
- Each call takes a frame on the stack, with its parameters and locals.
- A function may call itself (recursion). Every path must reach a case that returns without calling again.
- The stack is limited: recursion that is too deep ends the program.
- See the C23 standard, "Function calls".
```

```notes
3 = "The scope is still the function: outside it, the name does not exist."
```

## serial.c

```c
#include <stdio.h>

static int next_serial(void) {
    static int serial = 500;
    serial += 1;
    return serial;
}

int main(void) {
    printf("%d\n", next_serial());
    printf("%d\n", next_serial());
    return 0;
}
```

```output
501
502
```

```notes
4 = "Runs once, not on every call."
```

## factorial.c

```c
#include <stdio.h>

static long factorial(int n) {
    if (n <= 1) {
        return 1;
    }
    return n * factorial(n - 1);
}

int main(void) {
    printf("%ld\n", factorial(5));
    return 0;
}
```

```output
120
```

```notes
4 = "The case that stops the recursion."
```

## incident_total.log

{{quiz:c4-incident-1}}

# Extra: no namespaces

- C has one set of external names.
- A prefix does the job.

## ideia.md

```md
# Extra: no namespaces
- C has no namespaces: all external names of the program share one set, the libraries included.
- The convention is a prefix for the module, such as `order_total` and `order_add`.
- A file-private name needs no prefix, but a short, clear one still helps.
- See it in Lambdaria: compare the modules of `crates/shared/src/lib.rs`, which keep equal names apart in Rust.
```

```notes
2 = "The prefix also tells the reader where to look."
```

## order.c

```c
#include <stdio.h>

static int order_total(int items) { return items * 7; }

static int cart_total(int items) { return items * 7 + 3; }

int main(void) {
    printf("%d %d\n", order_total(2), cart_total(2));
    return 0;
}
```

```output
14 17
```

```notes
3 = "The prefix says which module each total belongs to."
```
