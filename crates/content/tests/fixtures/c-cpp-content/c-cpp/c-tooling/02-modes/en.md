+++
title = "Modes"
npc = "Master Rita"
hello = ["Let us compile."]
after = "Now it runs."
+++

# Examples

- Each file is one example.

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
#include <threads.h>

static int counter = 0;

static void* work(void* unused) {
    counter = 1;
    return unused;
}

int main(void) {
    pthread_t worker;
    pthread_create(&worker, nullptr, work, nullptr);
    // Long enough for the worker to be done: it always writes first.
    thrd_sleep(&(struct timespec){.tv_nsec = 200'000'000}, nullptr);
    counter = 2;
    pthread_join(worker, nullptr);
    printf("done %d\n", counter);
}
```

```output
TODO
```
