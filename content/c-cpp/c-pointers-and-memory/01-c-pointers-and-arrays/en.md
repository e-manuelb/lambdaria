+++
title = "Pointers and arrays"
npc = "Master Ciro Seta"
hello = [
  "A pointer is an arrow: it says where the thing is, not what it is.",
  "Come follow the arrows, and count the squares before you step.",
]
after = "Good walk. Whoever carries a pointer carries the length too."

[techniques.c-pass-a-length-with-every-pointer]
name = "Pass a length with every pointer"
desc = "A pointer does not say how many elements exist: the function receives the count too and respects that limit."

[techniques.c-const-for-read-only-data]
name = "`const` for data a function only reads"
desc = "Declare the parameter as a pointer to `const`: the contract is in the signature and the compiler enforces it."

[techniques.c-check-nullptr-at-the-boundary]
name = "Check for `nullptr` at the boundary"
desc = "A function that takes pointers from outside tests them before use and returns a clear error."

+++

# Addresses and pointers

- `&` gives the address of a variable.
- `*` reads or writes through the pointer.
- That is how a function changes the caller's value.

## idea.md

```md
# Addresses and pointers
- `int hp = 10;` stores a value somewhere in memory; `&hp` is the address of that place.
- `int* p = &hp;` stores the address. The type `int*` reads: pointer to `int`.
- `*p` is the pointed-to object: you can read it and write it.
- C passes arguments by copy. To change a variable of the caller, the function receives its address.
- See the C23 standard, "Pointer declarators".
```

## swap.c

```c
#include <stdio.h>

static void swap(int* a, int* b) {
    int held = *a;
    *a = *b;
    *b = held;
}

int main(void) {
    int left = 3;
    int right = 8;
    swap(&left, &right);
    printf("%d %d\n", left, right);
    return 0;
}
```

```output
8 3
```

```notes
12 = "The function receives both addresses, so the swap shows up here."
```

# Arrays and decay

- An array turns into a pointer in most expressions.
- As a parameter, the size is lost.
- Pass the length along.

## idea.md

```md
# Arrays and decay
- `int v[5];` reserves five `int` in a row. Where `v` is declared, `sizeof v` gives the bytes of the whole array.
- In most expressions `v` turns into a pointer to its first element: this is decay.
- A parameter written `int v[]` or `int v[5]` is really an `int*`; there `sizeof v` measures the pointer (8 bytes on x86-64).
- `sizeof v / sizeof v[0]` counts elements only where the array is still an array.
- The usual C contract is a pair: pointer and length, the latter as `size_t`.
- The same idea in Rust is the slice, which carries its length.
```

## measure.c

```c
#include <stddef.h>
#include <stdio.h>

static int sum(const int* values, size_t count) {
    int total = 0;
    for (size_t i = 0; i < count; i++) {
        total += values[i];
    }
    return total;
}

int main(void) {
    int scores[5] = {4, 8, 15, 16, 23};
    size_t count = sizeof scores / sizeof scores[0];
    printf("bytes %zu, items %zu\n", sizeof scores, count);
    printf("sum %d\n", sum(scores, count));
    return 0;
}
```

```output
bytes 20, items 5
sum 66
```

```notes
14 = "Here the array is still an array: the division works."
```

## decayed.c

```c
#include <stdio.h>

static void report(int seats[6]) { printf("%zu\n", sizeof(seats)); }

int main(void) {
    int seats[6] = {0};
    report(seats);
    return 0;
}
```

```output
decayed.c:3:58: warning: sizeof on array function parameter will return size of 'int *' instead of 'int[6]' [-Wsizeof-array-argument]
    3 | static void report(int seats[6]) { printf("%zu\n", sizeof(seats)); }
      |                                                          ^
decayed.c:3:24: note: declared here
    3 | static void report(int seats[6]) { printf("%zu\n", sizeof(seats)); }
      |                        ^
1 warning generated.
```

```notes
3 = "The `6` in the brackets is neither checked nor kept."
```

## incident_stock.log

{{quiz:c2-incident-1}}

# Pointer arithmetic and bounds

- `p + i` moves `i` elements.
- The position just past the end is only a marker.
- C does not check bounds; ASan does.

## idea.md

```md
# Pointer arithmetic and bounds
- `p + i` points `i` elements ahead, not `i` bytes. `v[i]` is the same as `*(v + i)`.
- Subtracting two pointers into the same array gives the distance in elements; print it with `%td`.
- It is valid to form and compare the pointer just past the last element. Reading or writing through it is not.
- Out of bounds the behavior is undefined, and without a tool the program may even look right.
- AddressSanitizer stops right there and reports `stack-buffer-overflow`, with the kind of access and its size.
- See SEI CERT C, `ARR30-C`, and the Clang docs, "AddressSanitizer".
```

## walk.c

```c
#include <stdio.h>

int main(void) {
    int floors[4] = {10, 20, 30, 40};
    const int* p = floors;
    const int* end = floors + 4;
    printf("third %d\n", *(p + 2));
    while (p < end) {
        printf("%d ", *p);
        p++;
    }
    printf("\ndistance %td\n", end - floors);
    return 0;
}
```

```output
third 30
10 20 30 40
distance 4
```

```notes
6 = "One past the last: good for stopping, never for reading."
```

## outside.c

```c
#include <stdio.h>

int main(void) {
    int temps[3] = {21, 23, 19};
    int slot = 3;
    printf("reading\n");
    printf("%d\n", temps[slot]);
    return 0;
}
```

```output
reading
outside.c:7:20: runtime error: index 3 out of bounds for type 'int[3]'
SUMMARY: UndefinedBehaviorSanitizer: undefined-behavior outside.c:7:20
```

```notes
7 = "The valid indexes go from 0 to 2."
```

## trap_laps.c

{{quiz:c3-trap-1}}

## incident_parser.log

{{quiz:c3-incident-1}}

# `const` and `nullptr`

- `const int*` forbids writing to the target.
- `nullptr` means: points at nothing.
- Test at the function's door.

## idea.md

```md
# `const` and `nullptr`
- `const int* p` does not allow writing through `p`; the pointer itself may be retargeted.
- `int* const p` is the opposite: the pointer cannot be retargeted, but the target can be written.
- A parameter that is only read is declared as a pointer to `const`.
- `nullptr` is the value of a pointer with no target. Dereferencing it is undefined behavior.
- A function that accepts outside pointers tests each one before use and reports failure through its return.
```

## boundary.c

```c
#include <stddef.h>
#include <stdio.h>

static bool average(const int* v, size_t n, int* out) {
    if (v == nullptr || out == nullptr || n == 0) {
        return false;
    }
    int total = 0;
    for (size_t i = 0; i < n; i++) {
        total += v[i];
    }
    *out = total / (int)n;
    return true;
}

int main(void) {
    int marks[3] = {4, 6, 8};
    int m = 0;
    bool ok = average(marks, 3, &m);
    printf("%d %d\n", ok, m);
    printf("%d\n", average(nullptr, 0, &m));
    return 0;
}
```

```output
1 6
0
```

```notes
5 = "Three unusable inputs, tested before anything else."
```

## incident_lookup.log

{{quiz:c4-incident-1}}

# Pointer to pointer

- `argv` is an array of pointers.
- `argv[argc]` is `nullptr`.
- To change a pointer, pass its address.

## idea.md

```md
# Pointer to pointer
- An array of strings is an array of pointers to `char`.
- `main` can take `int argc` and `char* argv[]`. `argv[0]` is the program name, and `argc` counts it.
- After the last argument comes a `nullptr`: `argv[argc]`.
- A `T**` parameter receives the address of a `T*`, and through it the function replaces the caller's pointer.
```

## arguments.c

```c
#include <stdio.h>

int main(int argc, char* argv[]) {
    printf("argc %d, null end: %d\n", argc, argv[argc] == nullptr);
    const char* menu[] = {"start", "load", "quit", nullptr};
    for (const char** item = menu; *item != nullptr; item++) {
        printf("%s\n", *item);
    }
    return 0;
}
```

```output
argc 1, null end: 1
start
load
quit
```

```notes
6 = "`item` is a pointer to the current pointer."
```
