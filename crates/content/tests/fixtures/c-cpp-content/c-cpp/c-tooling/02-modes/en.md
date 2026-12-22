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
==================
WARNING: ThreadSanitizer: data race (pid=N)
  Write of size 4 at 0x0 by main thread:
    #0 main race.c:17:13 (app+0x0)

  Previous write of size 4 at 0x0 by thread T1:
    #0 work race.c:8:13 (app+0x0)

  Location is global 'counter' of size 4 at 0x0 (app+0x0)

  Thread T1 (tid=N, finished) created by main thread at:
    #0 pthread_create /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/tsan/rtl/tsan_interceptors_posix.cpp:1082:3 (app+0x0)
    #1 main race.c:14:5 (app+0x0)

SUMMARY: ThreadSanitizer: data race race.c:17:13 in main
==================
ThreadSanitizer: reported 1 warnings
```
