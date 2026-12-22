+++
title = "Modes"
npc = "Mestre Rita"
hello = ["Vamos compilar."]
after = "Agora roda."
+++

# Exemplos

- Cada arquivo é um exemplo.

## speed.c

```c
#include <stdio.h>

int main(void) {
    long sum = 0;
    for (int i = 1; i <= 1000; i++) {
        sum += i;
    }
    printf("sum = %ld\n", sum);
}
```

```output
sum = 500500
```

## crash.c

```c
#include <stdio.h>

int main(void) {
    int* volatile nothing = nullptr;
    printf("before\n");
    printf("%d\n", *nothing);
}
```

```output
before
Segmentation fault
```

## race.c

```c
#include <pthread.h>
#include <stdio.h>

static int counter = 0;

static void* work(void* unused) {
    counter++;
    return unused;
}

int main(void) {
    pthread_t first;
    pthread_t second;
    pthread_create(&first, nullptr, work, nullptr);
    pthread_create(&second, nullptr, work, nullptr);
    pthread_join(first, nullptr);
    pthread_join(second, nullptr);
    printf("done %d\n", counter > 0);
}
```

```output
TODO
```
