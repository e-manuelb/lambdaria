+++
title = "Atomics and the memory model"
npc = "Master Iara Centelha"
hello = [
  "A spark crosses whole or not at all. So does an atomic value.",
  "But the spark only lights what you put in order before it.",
]
after = "Now you know what an atomic guarantees, and also what it does not promise."

[techniques.cpp-atomic-for-shared-counters]
name = "`std::atomic` for shared counters"
desc = "For a shared counter or flag, use `std::atomic` instead of a plain type."

[techniques.cpp-publish-with-release-and-acquire]
name = "Acquire/release to publish data"
desc = "Write the data, `store` with release, and load the flag with acquire before reading the data."

[techniques.cpp-read-modify-write-in-one-step]
name = "Read-modify-write in one step"
desc = "Use `fetch_add` or a `compare_exchange_weak` loop, never a `load` followed by a `store`."

+++

# std::atomic and fetch_add

- Indivisible operation.
- No lock for a counter.
- `fetch_add` returns the old value.

## idea.md

```md
# std::atomic
- Operations on `std::atomic<T>` are indivisible and form no data race.
- `fetch_add(n)` adds and returns the previous value; `++` and `+=` are indivisible too.
- `load()` reads and `store(v)` writes; each is indivisible on its own.
- Two indivisible operations in a row do not become one.
- See cppreference, "std::atomic".
- It is the counterpart of Rust's `AtomicUsize`; `next_id` in `crates/server/src/rooms.rs` is an atomic.
```

## turnstile.cpp

```cpp
#include <atomic>
#include <print>
#include <thread>
#include <vector>

int main() {
    std::atomic<int> entries{0};
    {
        std::vector<std::jthread> turnstiles;
        for (int t = 0; t < 4; ++t) {
            turnstiles.emplace_back([&entries] {
                for (int i = 0; i < 10000; ++i) {
                    entries.fetch_add(1);
                }
            });
        }
    }
    std::println("{}", entries.load());
    return 0;
}
```

```output
40000
```

```notes
13 = "Four threads, no mutex, and the total is exact."
```

# compare_exchange

- Swap only if unchanged.
- Failed? `expected` is updated.
- Always in a loop.

## idea.md

```md
# Compare and swap
- `x.compare_exchange_weak(expected, desired)` stores `desired` only if `x` still equals `expected`.
- On failure it writes the current value into `expected`, and you try again.
- The `weak` form may fail for no reason, so it lives in a loop.
- The `strong` form does not fail spuriously and suits a single attempt.
```

## record.cpp

```cpp
#include <atomic>
#include <print>
#include <thread>
#include <vector>

void submit(std::atomic<int>& record, int score) {
    int current = record.load();
    while (score > current && !record.compare_exchange_weak(current, score)) {
    }
}

int main() {
    std::atomic<int> record{0};
    {
        std::vector<std::jthread> runs;
        for (int score : {41, 77, 12, 63}) {
            runs.emplace_back([&record, score] { submit(record, score); });
        }
    }
    std::println("{}", record.load());
    return 0;
}
```

```output
77
```

```notes
8 = "If another thread raised the record, `current` is refreshed and the condition is tested again."
```

## incident_queue.log

{{quiz:c2-incident-1}}

# Release and acquire

- Publishing data.
- Release writes, acquire reads.
- `seq_cst` is the default.

## idea.md

```md
# Memory order
- With no argument, operations use `memory_order_seq_cst`: a single order all threads agree on.
- `store(v, std::memory_order_release)` publishes everything the thread wrote before it.
- A `load(std::memory_order_acquire)` that reads that value then sees those writes.
- The pair covers only what came before the `store`; what comes after is not covered.
- `wait(old)` sleeps while the value is `old`; `notify_one` wakes a sleeper.
- See cppreference, "std::memory_order".
```

## daily_menu.cpp

```cpp
#include <atomic>
#include <print>
#include <string>
#include <thread>

std::string dish;
std::atomic<bool> ready{false};

int main() {
    std::jthread reader([] {
        ready.wait(false, std::memory_order_acquire);
        std::println("today: {}", dish);
    });
    dish = "fish stew";
    ready.store(true, std::memory_order_release);
    ready.notify_one();
    return 0;
}
```

```output
today: fish stew
```

```notes
14 = "The data first."
15 = "Then the signal, with release."
```

## trap_table.cpp

{{quiz:c3-trap-1}}

## incident_config.log

{{quiz:c3-incident-1}}

# relaxed and false sharing

- Only the count matters.
- relaxed orders nothing else.
- Neighbors fight over a line.

## idea.md

```md
# relaxed
- `memory_order_relaxed` keeps the operation indivisible but orders no other reads or writes.
- It suits statistics whose value grants no access to any other data.
- Atomics next to each other on one cache line make cores fight over it: that is false sharing.
- The result stays right, only speed suffers; `alignas(64)` puts the data on different lines.
```

## stats.cpp

```cpp
#include <atomic>
#include <print>
#include <thread>
#include <vector>

struct alignas(64) Slot {
    std::atomic<long> visits{0};
};

int main() {
    std::vector<Slot> slots(2);
    {
        std::jthread a([&] { slots[0].visits.fetch_add(3, std::memory_order_relaxed); });
        std::jthread b([&] { slots[1].visits.fetch_add(4, std::memory_order_relaxed); });
    }
    std::println("{}", slots[0].visits.load() + slots[1].visits.load());
    std::println("{}", alignof(Slot));
    return 0;
}
```

```output
7
64
```

```notes
6 = "Each slot starts on a 64-byte cache line (x86-64)."
16 = "The join already ordered everything: the sum is exact here."
```

## incident_metrics.log

{{quiz:c4-incident-1}}

# Lock-free with care

- Hard to get right.
- Little gain without measuring.
- Start with a mutex.

## idea.md

```md
# Before dropping the lock
- Atomics protect one value per operation; an invariant across two values needs something else.
- `is_always_lock_free` says whether the type needs no internal lock on this platform.
- A lock-free structure must solve ordering, memory reuse and hard testing.
- Measure first: a lightly contended mutex is usually enough (Core Guidelines `CP.100`).
```

## sizes.cpp

```cpp
#include <atomic>
#include <print>

struct Record {
    long fields[8];
};

int main() {
    std::println("int: {}", std::atomic<int>::is_always_lock_free);
    std::println("Record: {}", std::atomic<Record>::is_always_lock_free);
    return 0;
}
```

```output
int: true
Record: false
```

```notes
10 = "At 64 bytes, the library would use a lock inside."
```
