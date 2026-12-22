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
TODO AddressSanitizer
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
TODO runtime error:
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
TODO LeakSanitizer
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
