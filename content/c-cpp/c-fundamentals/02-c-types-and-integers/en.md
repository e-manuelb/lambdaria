+++
title = "Types, integers and conversions"
npc = "Master Odete Medida"
hello = [
  "Here we weigh and measure. A number is only good inside the container that holds it.",
  "Let's see what fits in each type, what spills over and what changes on the way.",
]
after = "Well measured. Before you add, ask whether the result fits."

[techniques.c-fixed-width-types-on-the-wire]
name = "Fixed-width types for sizes on the wire"
desc = "What leaves the process, by network or file, uses `uint32_t`, `int64_t` and the like: the size does not change from machine to machine."

[techniques.c-checked-arithmetic-ckd]
name = "Checked arithmetic with `ckd_add` and `ckd_mul`"
desc = "When computing a size or total from outside, use `<stdckdint.h>` and test the return before using the result."

[techniques.c-never-compare-signed-with-unsigned]
name = "Never compare signed with unsigned"
desc = "Convert only after checking the sign, or keep both sides in one type: `-Wsign-compare` points these cases out."
+++

# Types and sizes

- The size of `int` and `long` depends on the platform.
- Here it is x86-64 Linux (LP64).
- `<stdint.h>` gives fixed widths.

## ideia.md

```md
# Types and sizes
- On x86-64 Linux (LP64): `char` is 1 byte, `int` 4, `long` 8, `size_t` 8 and `double` 8.
- `sizeof` gives the size in bytes, typed `size_t`; print it with `%zu`.
- `<stdint.h>` defines `int32_t`, `uint32_t`, `uint8_t`, `int64_t` and others, of exact width.
- `unsigned`, alone or before a type, means no sign: only values from zero up.
- To print those types, `<inttypes.h>` brings macros such as `PRId64` and `PRIu32`, which go between the pieces of the text.
- Use fixed widths for what is written to a file or sent over the network.
- See cppreference, "Fixed width integer types".
```

```notes
2 = "On other systems `long` can be 4 bytes, so do not assume."
```

## sizes.c

```c
#include <inttypes.h>
#include <stdio.h>

int main(void) {
    printf("char %zu, int %zu, long %zu\n", sizeof(char), sizeof(int), sizeof(long));
    printf("size_t %zu, double %zu\n", sizeof(size_t), sizeof(double));
    int64_t coins = 5000000000;
    printf("coins: %" PRId64 "\n", coins);
    return 0;
}
```

```output
char 1, int 4, long 8
size_t 8, double 8
coins: 5000000000
```

```notes
7 = "Five billion does not fit in 32 bits."
```

# Integer overflow

- Signed overflow is UB.
- Unsigned wraps, by definition.
- The sanitizer shows where it overflowed.

## ideia.md

```md
# Integer overflow
- Going past the limit of a signed integer is UB: the compiler may assume it never happens.
- With `-fsanitize=undefined`, the run prints a `runtime error` naming line and column. With `UBSAN_OPTIONS=halt_on_error=1`, as in these runs, it stops there.
- Unsigned integers compute modulo 2 to the width: after the maximum comes 0, and before 0 comes the maximum.
- `<limits.h>` provides `INT_MAX`, `INT_MIN` and `UINT_MAX`.
- Unsigned is for bits and sizes. It is not a promise of "never negative".
- See SEI CERT C, INT30-C and INT32-C, and the Clang docs, "UndefinedBehaviorSanitizer".
```

```notes
3 = "The sanitizer only catches what really runs."
```

## overflow.c

```c
#include <limits.h>
#include <stdio.h>

int main(void) {
    int points = INT_MAX;
    printf("adding one\n");
    points += 1;
    printf("%d\n", points);
    return 0;
}
```

```output
adding one
overflow.c:7:12: runtime error: signed integer overflow: 2147483647 + 1 cannot be represented in type 'int'
SUMMARY: UndefinedBehaviorSanitizer: undefined-behavior overflow.c:7:12
```

```notes
7 = "With `halt_on_error=1`, the program stops here: the last line never comes out."
```

## wraparound.c

```c
#include <limits.h>
#include <stdint.h>
#include <stdio.h>

int main(void) {
    unsigned tokens = UINT_MAX;
    tokens += 1;
    uint8_t level = 250;
    level += 10;
    printf("%u %d\n", tokens, level);
    return 0;
}
```

```output
0 4
```

```notes
9 = "260 does not fit in 8 bits: the conversion keeps the remainder, 4. Not UB."
```

## incident_balance.log

{{quiz:c2-incident-1}}

# Promotions and conversions

- Small types become `int` before the math.
- Mixing signed and unsigned converts the signed side.
- Integer division cuts toward zero.

## ideia.md

```md
# Promotions and conversions
- `char`, `short`, `uint8_t` and the like are promoted to `int` before any math (integer promotions).
- When one operand is `int` and the other `unsigned int`, the `int` is converted to `unsigned int` (usual arithmetic conversions).
- A negative converted this way becomes a huge number.
- `/` between integers drops the fraction, toward zero. `%` takes the sign of the first operand.
- `-Wsign-compare`, turned on by `-Wextra`, warns about comparing signed with unsigned.
- See the C23 standard, "Usual arithmetic conversions".
- See it in Lambdaria: the tile math in `crates/shared/src/path.rs` uses `checked_add_signed` and returns `None` when it does not fit.
```

```notes
3 = "The conversion says nothing at run time: the value just changes."
```

## mixing.c

```c
#include <stdio.h>

int main(void) {
    int balance = -1;
    unsigned limit = 1;
    printf("balance below limit? %d\n", balance < limit);
    printf("17 / 5 = %d, remainder %d\n", 17 / 5, 17 % 5);
    return 0;
}
```

```output
balance below limit? 0
17 / 5 = 3, remainder 2
```

```notes
6 = "`-1` became `unsigned` before the comparison. The 0 means false."
```

## sign_warning.c

```c
static int fits(int request, unsigned seats) {
    bool yes = request < seats;
    return yes;
}

int main(void) {
    int answer = fits(2, 4);
    return answer - 1;
}
```

```output
sign_warning.c:2:24: warning: comparison of integers of different signs: 'int' and 'unsigned int' [-Wsign-compare]
    2 |     bool yes = request < seats;
      |                ~~~~~~~ ^ ~~~~~
1 warning generated.
```

```notes
2 = "The warning points at the comparison and both types. Fix it before trusting the result."
```

## incident_countdown.log

{{quiz:c3-incident-1}}

# Help from C23

- `bool`, `true`, `false` and `nullptr` are part of the language.
- `constexpr` and digit separators.
- `<stdckdint.h>` checks overflow.

## ideia.md

```md
# Help from C23
- In C23, `bool`, `true`, `false` and `nullptr` are words of the language, with no `#include`.
- `constexpr int SEATS = 8;` creates a compile-time constant, usable where a fixed value is required.
- The apostrophe separates digits: `1'000'000` is one million.
- `<stdckdint.h>` brings `ckd_add`, `ckd_sub` and `ckd_mul`. The first argument is the address of the result.
- They return `true` when the result did not fit; the stored value is then the truncated one.
- See cppreference, "ckd_add".
```

```notes
6 = "Test the return: the result alone does not say whether it overflowed."
```

## new_features.c

```c
#include <stdio.h>

int main(void) {
    constexpr int SEATS = 8;
    bool full = SEATS > 4;
    int* owner = nullptr;
    int budget = 1'500'000;
    printf("%d %d %d %d\n", SEATS, full, owner == nullptr, budget);
    return 0;
}
```

```output
8 1 1 1500000
```

```notes
6 = "`nullptr` is a pointer that points at nothing."
```

## checked.c

```c
#include <stdckdint.h>
#include <stdint.h>
#include <stdio.h>

int main(void) {
    int32_t vault = 2'000'000'000;
    int32_t total = 0;
    if (ckd_add(&total, vault, vault)) {
        printf("did not fit\n");
    } else {
        printf("total %d\n", total);
    }
    return 0;
}
```

```output
did not fit
```

```notes
8 = "The sum passes `INT32_MAX`, and the function says so instead of causing UB."
```

## trap_size.c

{{quiz:c4-trap-1}}

# Extra: floating point

- `double` stores fractions in base 2.
- Many decimals have no exact form.
- Money goes in an integer.

## ideia.md

```md
# Extra: floating point
- `double` and `float` store numbers in base 2, and values such as 0.1 are approximate.
- Sums pile up those errors. Compare with a tolerance, using `fabs` from `<math.h>`, not with `==`.
- Money is stored as an integer, in cents for example. Never in a `double`.
- `-ffast-math` lets the compiler reorder floating-point math: faster, and the result can change.
- See the C23 standard, "Integer types", for the limits of the integers that hold the cents.
```

```notes
4 = "A count of cents adds up exactly."
```

## money.c

```c
#include <stdio.h>

int main(void) {
    double sum = 0.1 + 0.2;
    printf("%.17f %d\n", sum, sum == 0.3);
    long cents = 10 + 20;
    printf("%ld cents\n", cents);
    return 0;
}
```

```output
0.30000000000000004 0
30 cents
```

```notes
5 = "The last number is 0: the sum is not equal to 0.3."
```

## incident_invoice.log

{{quiz:c5-incident-1}}
