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
==================
WARNING: ThreadSanitizer: data race (pid=N)
  Write of size 4 at 0x0 by thread T2:
    #0 work race.c:7:12 (app+0x0)

  Previous write of size 4 at 0x0 by thread T1:
    #0 work race.c:7:12 (app+0x0)

  Location is global 'counter' of size 4 at 0x0 (app+0x0)

  Thread T2 (tid=N, running) created by main thread at:
    #0 pthread_create /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/tsan/rtl/tsan_interceptors_posix.cpp:1082:3 (app+0x0)
    #1 main race.c:15:5 (app+0x0)

  Thread T1 (tid=N, finished) created by main thread at:
    #0 pthread_create /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/tsan/rtl/tsan_interceptors_posix.cpp:1082:3 (app+0x0)
    #1 main race.c:14:5 (app+0x0)

SUMMARY: ThreadSanitizer: data race race.c:7:12 in work
==================
ThreadSanitizer: reported 1 warnings
```
