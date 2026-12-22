+++
title = "Reports"
npc = "Master Rita"
hello = ["Let us compile."]
after = "Now it runs."
+++

# Examples

- Each file is one example.

## uaf.c

```c
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    int* coins = malloc(sizeof *coins);
    *coins = 10;
    printf("coins: %d\n", *coins);
    free(coins);
    printf("coins: %d\n", *coins);
}
```

```output
coins: 10
=================================================================
==N==ERROR: AddressSanitizer: heap-use-after-free on address 0x0 at pc 0x0 bp 0x0 sp 0x0
READ of size 4 at 0x0 thread T0
    #0 0x0 in main uaf.c:9:27
    ...

0x0 is located 0 bytes inside of 4-byte region [0x0,0x0)
freed by thread T0 here:
    #0 0x0 in free /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:51:3
    #1 0x0 in main uaf.c:8:5
    ...

previously allocated by thread T0 here:
    #0 0x0 in malloc /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:109:3
    #1 0x0 in main uaf.c:5:18
    ...

SUMMARY: AddressSanitizer: heap-use-after-free uaf.c:9:27 in main
```

## past.c

```c
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    int* coins = calloc(4, sizeof *coins);
    printf("last: %d\n", coins[3]);
    printf("past: %d\n", coins[4]);
    free(coins);
}
```

```output
last: 0
=================================================================
==N==ERROR: AddressSanitizer: heap-buffer-overflow on address 0x0 at pc 0x0 bp 0x0 sp 0x0
READ of size 4 at 0x0 thread T0
    #0 0x0 in main past.c:7:26
    ...

0x0 is located 0 bytes after 16-byte region [0x0,0x0)
allocated by thread T0 here:
    #0 0x0 in calloc /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:116:3
    #1 0x0 in main past.c:5:18
    ...

SUMMARY: AddressSanitizer: heap-buffer-overflow past.c:7:26 in main
```

## overflow.c

```c
#include <limits.h>
#include <stdio.h>

int main(void) {
    int total = INT_MAX;
    printf("adding one\n");
    total += 1;
    printf("%d\n", total);
}
```

```output
adding one
overflow.c:7:11: runtime error: signed integer overflow: 2147483647 + 1 cannot be represented in type 'int'
SUMMARY: UndefinedBehaviorSanitizer: undefined-behavior overflow.c:7:11
```

## leak.c

```c
#include <stdio.h>
#include <stdlib.h>

static void forget(void) {
    char* name = malloc(16);
    snprintf(name, 16, "Rita");
    printf("%s\n", name);
}

int main(void) { forget(); }
```

```output
Rita

=================================================================
==N==ERROR: LeakSanitizer: detected memory leaks

Direct leak of 16 byte(s) in 1 object(s) allocated from:
    #0 0x0 in malloc /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:109:3
    #1 0x0 in forget leak.c:5:18
    #2 0x0 in main leak.c:10:18
    ...

SUMMARY: AddressSanitizer: 16 byte(s) leaked in 1 allocation(s).
```

## memcheck.c

```c
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    int* list = malloc(4 * sizeof *list);
    list[0] = 1;
    printf("first: %d\n", list[0]);
}
```

```output
first: 1
==N==
==N== HEAP SUMMARY:
==N==     in use at exit: 16 bytes in 1 blocks
==N==   total heap usage: 2 allocs, 1 frees, 4,112 bytes allocated
==N==
==N== 16 bytes in 1 blocks are definitely lost in loss record 1 of 1
==N==    at 0x0: malloc (in /usr/libexec/valgrind/vgpreload_memcheck-amd64-linux.so)
==N==    by 0x0: main (memcheck.c:5)
==N==
==N== LEAK SUMMARY:
==N==    definitely lost: 16 bytes in 1 blocks
==N==    indirectly lost: 0 bytes in 0 blocks
==N==      possibly lost: 0 bytes in 0 blocks
==N==    still reachable: 0 bytes in 0 blocks
==N==         suppressed: 0 bytes in 0 blocks
==N==
==N== For lists of detected and suppressed errors, rerun with: -s
==N== ERROR SUMMARY: 1 errors from 1 contexts (suppressed: 0 from 0)
```
