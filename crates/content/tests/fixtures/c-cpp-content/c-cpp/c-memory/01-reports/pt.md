+++
title = "Reports"
npc = "Mestre Rita"
hello = ["Vamos compilar."]
after = "Agora roda."
+++

# Exemplos

- Cada arquivo é um exemplo.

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
TODO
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
TODO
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
TODO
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
TODO
```
