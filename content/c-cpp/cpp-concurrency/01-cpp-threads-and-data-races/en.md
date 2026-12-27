+++
title = "Threads and data races"
npc = "Master Nara Fuso"
hello = [
  "Every wheel in this mill turns on its own. The work is knowing when each one stops.",
  "Let go of a thread without holding its end and you come back to undo knots.",
]
after = "Now every thread has an owner, and no two touch the same spot without an agreement."

[techniques.cpp-jthread-so-no-thread-is-forgotten]
name = "`jthread` so no thread is forgotten"
desc = "Prefer `std::jthread`: its destructor joins, on early returns and exceptions too."

[techniques.cpp-run-tests-under-thread-sanitizer]
name = "Run tests under ThreadSanitizer"
desc = "Build the tests with `-fsanitize=thread` so a data race shows up as a report."

[techniques.cpp-share-data-read-only]
name = "Share data read-only"
desc = "Between threads, shared data is read-only; each thread writes to its own place."

+++

# std::thread and join

- Each thread runs a function.
- `join` waits for the end.
- Without join or detach, the program dies.

## idea.md

```md
# std::thread
- `std::thread t(f, args...)` starts running `f` on another thread.
- `t.join()` blocks until the function ends.
- `t.joinable()` says whether the object still owns a thread that was neither joined nor detached.
- Destroying a `std::thread` that is still joinable calls `std::terminate`.
- See cppreference, "std::thread".
```

## ovens.cpp

```cpp
#include <functional>
#include <print>
#include <thread>

void bake(int loaves, int& baked) {
    for (int i = 0; i < loaves; ++i) {
        ++baked;
    }
}

int main() {
    int first = 0;
    int second = 0;
    std::thread a(bake, 300, std::ref(first));
    std::thread b(bake, 200, std::ref(second));
    a.join();
    b.join();
    std::println("{} {}", first, second);
    return 0;
}
```

```output
300 200
```

```notes
14 = "Arguments are copied; `std::ref` passes a reference."
```

## no_join.cpp

```cpp
#include <cstdlib>
#include <exception>
#include <print>
#include <thread>

void on_terminate() {
    std::println("terminate called");
    std::_Exit(3);
}

int main() {
    std::set_terminate(on_terminate);
    {
        std::thread helper([] {});
    }
    std::println("never printed");
    return 0;
}
```

```output
terminate called
exit status 3
```

```notes
15 = "The block ends with the thread still joinable, even if its function already returned."
```

# std::jthread

- The destructor joins.
- `detach` lets the thread go.
- Declaration order matters.

## idea.md

```md
# std::jthread
- `std::jthread` (C++20) calls `join` in its destructor, also when the block exits by exception.
- Local objects are destroyed in reverse order of declaration.
- `detach()` separates the thread from the object: nobody waits for it anymore.
- A detached thread keeps using what it captured, even after the owner is gone.
- See cppreference, "std::jthread".
```

## shipments.cpp

```cpp
#include <print>
#include <thread>
#include <vector>

int main() {
    std::vector<int> weights(3, 0);
    {
        std::vector<std::jthread> crew;
        for (int i = 0; i < 3; ++i) {
            crew.emplace_back([&weights, i] { weights[i] = (i + 1) * 10; });
        }
    }
    for (int weight : weights) {
        std::println("{}", weight);
    }
    return 0;
}
```

```output
10
20
30
```

```notes
6 = "The vector has its final size before any thread starts."
12 = "Here the three destructors have already joined."
```

## trap_report.cpp

{{quiz:c2-trap-1}}

## incident_shutdown.log

{{quiz:c2-incident-1}}

# Data races

- Two threads, one object, one write.
- It is undefined behavior.
- ThreadSanitizer points at the lines.

## idea.md

```md
# Data race
- A data race happens when two threads access the same object, at least one writes, they are not both atomic, and nothing orders them.
- It is undefined behavior: the result may look right for years.
- Creating a thread and joining it order memory: what came before is visible.
- A pause with `sleep_for` orders nothing between threads.
- `-fsanitize=thread` watches the run and reports both accesses.
- See cppreference, "Memory model", and the Clang docs, "ThreadSanitizer".
```

## sales.cpp

```cpp
#include <chrono>
#include <print>
#include <thread>

int sold = 0;

int main() {
    std::thread website([] { sold = sold + 1; });
    std::thread counter([] {
        std::this_thread::sleep_for(std::chrono::milliseconds(200));
        sold = sold + 1;
    });
    website.join();
    counter.join();
    std::println("{}", sold);
    return 0;
}
```

```output
==================
WARNING: ThreadSanitizer: data race (pid=N)
  Write of size 4 at 0x0 by thread T2:
    #0 main::$_1::operator()() const sales.cpp:11:14 (app+0x0)
    ...

  Previous write of size 4 at 0x0 by thread T1:
    #0 main::$_0::operator()() const sales.cpp:8:35 (app+0x0)
    ...

  As if synchronized via sleep:
    ...
    #1 std::__1::this_thread::sleep_for(std::__1::chrono::duration<long long, std::__1::ratio<1l, 1000000000l>> const&) <null> (libc++.so.1+0x0)
    #2 main::$_1::operator()() const sales.cpp:10:9 (app+0x0)
    ...

  Location is global 'sold' of size 4 at 0x0 (app+0x0)

  Thread T2 (tid=N, running) created by main thread at:
    ...
    #2 std::__1::thread::thread[abi:nqe230108]<main::$_1, 0>(main::$_1&&) $LLVM/bin/../include/c++/v1/__thread/thread.h:227:16 (app+0x0)
    #3 main sales.cpp:9:17 (app+0x0)

  Thread T1 (tid=N, finished) created by main thread at:
    ...
    #2 std::__1::thread::thread[abi:nqe230108]<main::$_0, 0>(main::$_0&&) $LLVM/bin/../include/c++/v1/__thread/thread.h:227:16 (app+0x0)
    #3 main sales.cpp:8:17 (app+0x0)

SUMMARY: ThreadSanitizer: data race sales.cpp:11:14 in main::$_1::operator()() const
==================
ThreadSanitizer: reported 1 warnings
```

```notes
10 = "The pause only fixes which access the report names second; the race remains."
```

## incident_count.log

{{quiz:c3-incident-1}}

# Sharing safely

- Shared reading is safe.
- Each thread writes to its own place.
- Add it all up after the join.

## idea.md

```md
# No contention
- Several threads may read the same object as long as nobody changes it meanwhile.
- Marking as `const` what the threads only read records the intent of the code.
- Distinct objects, such as two elements of a vector (but not of `vector<bool>`), may be written by different threads.
- Combine results after the join and print in a fixed order.
- In Rust the compiler rejects much of this sharing (`Send` and `Sync`); in C++ the checking is yours.
```

## quote.cpp

```cpp
#include <cstddef>
#include <print>
#include <thread>
#include <vector>

int sum(const std::vector<int>& prices, std::size_t from, std::size_t to) {
    int total = 0;
    for (std::size_t i = from; i < to; ++i) {
        total += prices[i];
    }
    return total;
}

int main() {
    const std::vector<int> prices{12, 7, 30, 1};
    int left = 0;
    int right = 0;
    {
        std::jthread a([&] { left = sum(prices, 0, 2); });
        std::jthread b([&] { right = sum(prices, 2, 4); });
    }
    std::println("{} + {} = {}", left, right, left + right);
    return 0;
}
```

```output
19 + 31 = 50
```

```notes
19 = "Each thread writes only its own variable."
```

## incident_shards.log

{{quiz:c4-incident-1}}

# The layer underneath

- C11 has `<threads.h>`.
- POSIX has pthreads.
- In C, joining is manual.

## idea.md

```md
# Threads in C
- `thrd_create` takes the function and a `void*` argument; the function returns `int`.
- `thrd_join(t, &code)` waits and can hand back the returned `int`.
- `thrd_detach(t)` gives up waiting.
- There is no destructor: a forgotten join is on you.
- On Linux, `std::thread` is built on top of pthreads.
```

## table.c

```c
#include <stdio.h>
#include <threads.h>

static int serve(void* arg) {
    int* dishes = arg;
    *dishes += 1;
    return 0;
}

int main(void) {
    int dishes = 7;
    thrd_t helper;
    if (thrd_create(&helper, serve, &dishes) != thrd_success) {
        return 1;
    }
    thrd_join(helper, nullptr);
    printf("%d\n", dishes);
    return 0;
}
```

```output
8
```

```notes
16 = "Only after the join is it safe to read `dishes`."
```
