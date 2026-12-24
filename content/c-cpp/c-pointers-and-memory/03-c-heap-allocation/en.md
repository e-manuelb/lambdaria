+++
title = "The heap: malloc and free"
npc = "Master Bento Celeiro"
hello = [
  "In the barn, whoever takes a sack brings the sack back. Only once.",
  "Let's learn to ask, use and return.",
]
after = "The barn is in order. For every request, know who returns it."

[techniques.c-check-every-allocation]
name = "Check every allocation"
desc = "Compare the pointer with `nullptr` before the first use and have an error path."

[techniques.c-realloc-into-a-temporary]
name = "`realloc` into a temporary"
desc = "Keep the return in another variable: if it fails, the old block is still yours."

[techniques.c-one-owner-frees-once]
name = "One owner frees, once"
desc = "Every block has one party in charge, written in the function's contract; the others only borrow it."

+++

# Ask and give back

- `malloc` and `calloc` reserve; `free` gives back.
- Both can fail.
- `malloc` does not zero.

## idea.md

```md
# Ask and give back
- A heap block lives until someone calls `free`, not until the function ends.
- `malloc(n)` reserves `n` bytes of indeterminate content; `calloc(count, size)` reserves and zeroes.
- Both return `nullptr` when they cannot. Test before using.
- Write `malloc(count * sizeof *p)`: the size follows the pointer's type.
- See cppreference, "malloc".
```

## blocks.c

```c
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    size_t count = 4;
    int* squares = malloc(count * sizeof *squares);
    int* hits = calloc(count, sizeof *hits);
    if (squares == nullptr || hits == nullptr) {
        free(squares);
        free(hits);
        return 1;
    }
    for (size_t i = 0; i < count; i++) {
        squares[i] = (int)(i * i);
    }
    for (size_t i = 0; i < count; i++) {
        printf("%d/%d ", squares[i], hits[i]);
    }
    printf("\n");
    free(squares);
    free(hits);
    return 0;
}
```

```output
0/0 1/0 4/0 9/0
```

```notes
10 = "`free(nullptr)` does nothing, so the error path may free both."
```

# Who owns it

- The contract says who frees.
- A borrower does not free.
- A local's address dies with the function.

## idea.md

```md
# Who owns it
- Every allocation has an owner: who must call `free`, exactly once.
- A function that returns a new block says so in its contract comment: "the caller frees it".
- Whoever receives a pointer only to read it borrows it: it does not free it, nor keep it for later without saying so.
- Local variables stop existing at `return`; returning the address of one hands out a dead pointer.
- The same idea in Rust is `Drop`: the owner frees by itself.
```

## shout.c

```c
#include <ctype.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

// Returns a capitalized copy; the caller frees it.
static char* shout(const char* word) {
    size_t len = strlen(word);
    char* copy = malloc(len + 1);
    if (copy == nullptr) {
        return nullptr;
    }
    for (size_t i = 0; i <= len; i++) {
        copy[i] = (char)toupper((unsigned char)word[i]);
    }
    return copy;
}

int main(void) {
    char* loud = shout("harbor");
    if (loud == nullptr) {
        return 1;
    }
    puts(loud);
    free(loud);
    return 0;
}
```

```output
HARBOR
```

```notes
13 = "`<=` copies the terminator too."
```

## incident_report.log

{{quiz:c2-incident-1}}

# After `free`

- A freed block is no longer yours.
- Freeing twice is an error.
- ASan points out both.

## idea.md

```md
# After `free`
- After `free(p)`, `p` still holds the old address, but reading or writing there is use-after-free.
- Calling `free` again on the same block is a double free.
- Both are undefined behavior; the allocator may already have handed the block to another part of the program.
- ASan reports `heap-use-after-free` and `double-free`, with the stack of the error.
- See SEI CERT C, `MEM30-C`.
```

## used_after.c

```c
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    int* lives = malloc(sizeof *lives);
    if (lives == nullptr) {
        return 1;
    }
    *lives = 3;
    free(lives);
    printf("freed\n");
    printf("%d\n", *lives);
    return 0;
}
```

```output
freed
=================================================================
==N==ERROR: AddressSanitizer: heap-use-after-free on address 0x0 at pc 0x0 bp 0x0 sp 0x0
READ of size 4 at 0x0 thread T0
    #0 0x0 in main used_after.c:12:20
    ...

0x0 is located 0 bytes inside of 4-byte region [0x0,0x0)
freed by thread T0 here:
    #0 0x0 in free /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:51:3
    #1 0x0 in main used_after.c:10:5
    ...

previously allocated by thread T0 here:
    #0 0x0 in malloc /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:109:3
    #1 0x0 in main used_after.c:5:18
    ...

SUMMARY: AddressSanitizer: heap-use-after-free used_after.c:12:20 in main
```

```notes
12 = "The address is the same; the right to use it is over."
```

## incident_load.log

{{quiz:c3-incident-1}}

# Leaks and growth

- A block with no owner leaks.
- `realloc` can fail.
- Check the multiplication.

## idea.md

```md
# Leaks and growth
- A block nobody can reach any more and that was never freed is a leak; LeakSanitizer lists it when the program ends.
- `realloc(p, n)` may move the block. If it fails, it returns `nullptr` and the old block stays valid.
- So the return goes into a temporary variable, and replaces the pointer only after the test.
- `count * size` may wrap and ask for a block that is too small; `calloc` checks the product, and `ckd_mul` does it for `realloc`.
- See the Clang docs, "LeakSanitizer", and SEI CERT C, `MEM31-C`.
```

## forgotten.c

```c
#include <stdio.h>
#include <stdlib.h>

static void greet(void) {
    char* buf = malloc(64);
    if (buf == nullptr) {
        return;
    }
    snprintf(buf, 64, "hello");
    puts(buf);
}

int main(void) {
    greet();
    return 0;
}
```

```output
hello

=================================================================
==N==ERROR: LeakSanitizer: detected memory leaks

Direct leak of 64 byte(s) in 1 object(s) allocated from:
    #0 0x0 in malloc /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:109:3
    #1 0x0 in greet forgotten.c:5:17
    #2 0x0 in main forgotten.c:14:5
    ...

SUMMARY: AddressSanitizer: 64 byte(s) leaked in 1 allocation(s).
```

```notes
11 = "The function ends and the only pointer to the block goes with it."
```

## grow.c

```c
#include <stdckdint.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    size_t cap = 2;
    size_t len = 0;
    int* v = malloc(cap * sizeof *v);
    if (v == nullptr) {
        return 1;
    }
    for (int value = 1; value <= 5; value++) {
        if (len == cap) {
            size_t bytes;
            int* bigger = nullptr;
            if (!ckd_mul(&bytes, cap * 2, sizeof *v)) {
                bigger = realloc(v, bytes);
            }
            if (bigger == nullptr) {
                free(v);
                return 1;
            }
            v = bigger;
            cap *= 2;
        }
        v[len++] = value;
    }
    printf("len %zu, cap %zu, last %d\n", len, cap, v[len - 1]);
    free(v);
    return 0;
}
```

```output
len 5, cap 8, last 5
```

```notes
23 = "Only now is the old pointer replaced."
```

## trap_journal.c

{{quiz:c4-trap-1}}

## incident_service.log

{{quiz:c4-incident-1}}

# Under `malloc`

- The allocator takes memory from the kernel in batches.
- The block may be larger than asked.
- `MALLOC_PERTURB_` dirties memory on purpose.

## idea.md

```md
# Under `malloc`
- `malloc` is a library: it asks the kernel for regions with `brk` or `mmap` and slices them into blocks.
- `free` gives the block back to the allocator, which usually keeps it for the next request instead of returning it to the system.
- glibc rounds requests up. The spare room, which `malloc_usable_size` shows, is not yours: use what you asked for.
- The `MALLOC_PERTURB_` variable makes glibc fill handed-out and freed blocks with a pattern, which exposes reads of stale memory.
- Under ASan it is ASan that allocates, so this example runs with optimization only.
```

## spare.c

```c
#include <malloc.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    char* one = malloc(1);
    char* forty = malloc(40);
    if (one == nullptr || forty == nullptr) {
        return 1;
    }
    printf("1 -> %zu\n", malloc_usable_size(one));
    printf("40 -> %zu\n", malloc_usable_size(forty));
    free(one);
    free(forty);
    return 0;
}
```

```output
1 -> 24
40 -> 40
```

```notes
11 = "A request for 1 byte still takes a minimum block."
```
