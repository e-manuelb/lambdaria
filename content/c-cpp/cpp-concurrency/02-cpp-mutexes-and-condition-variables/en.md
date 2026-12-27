+++
title = "Mutexes and condition variables"
npc = "Master Otávio Cadeado"
hello = [
  "One key, one vault, one at a time. Whoever carries two keys must agree on the order.",
  "And whoever waits at the door should ask, on waking, whether the thing really arrived.",
]
after = "Each key opens one piece of data, and nobody sleeps waiting for a call that already went by."

[techniques.cpp-mutex-guards-data-not-code]
name = "A mutex guards data, not code"
desc = "Say which data each mutex protects and lock on every read and write of it."

[techniques.cpp-scoped-lock-for-several-mutexes]
name = "`scoped_lock` for more than one mutex"
desc = "Lock two or more mutexes together with one `std::scoped_lock`."

[techniques.cpp-one-global-lock-order]
name = "One global lock order"
desc = "When locking in steps, follow the same order everywhere in the program."

[techniques.cpp-wait-with-a-predicate]
name = "Wait with a predicate"
desc = "Give `wait` a condition over the state, to cover spurious wakeups."

[techniques.cpp-notify-after-changing-state]
name = "Notify after the change"
desc = "Change the state with the mutex held, and only then call `notify_one` or `notify_all`."

+++

# std::mutex and lock_guard

- One owner at a time.
- `lock_guard` unlocks by itself.
- The mutex lives next to the data.

## idea.md

```md
# std::mutex
- Only one thread at a time holds a `std::mutex`; the others wait in `lock()`.
- `std::lock_guard` locks when created and unlocks when destroyed, even on an exception.
- Protection exists only if everyone who touches the data locks the same mutex.
- Keep the mutex next to the data it protects, in the same class.
- In Lambdaria a `Mutex` guards the map of plazas in `crates/server/src/rooms.rs`; in Rust the mutex wraps the data itself.
- `std::mutex` is not recursive: locking it again in the same thread is undefined behavior.
- See cppreference, "std::mutex".
```

## box_office.cpp

```cpp
#include <mutex>
#include <print>
#include <thread>
#include <vector>

class BoxOffice {
  public:
    void sell() {
        std::lock_guard lock(mutex_);
        ++sold_;
    }
    int sold() {
        std::lock_guard lock(mutex_);
        return sold_;
    }

  private:
    std::mutex mutex_;
    int sold_ = 0;
};

int main() {
    BoxOffice office;
    {
        std::vector<std::jthread> lines;
        for (int line = 0; line < 4; ++line) {
            lines.emplace_back([&office] {
                for (int i = 0; i < 1000; ++i) {
                    office.sell();
                }
            });
        }
    }
    std::println("{}", office.sold());
    return 0;
}
```

```output
4000
```

```notes
9 = "The lock lasts until the end of the block."
13 = "Reading also locks the same mutex."
```

## incident_coupons.log

{{quiz:c1-incident-1}}

# Two mutexes

- Opposite orders can freeze everything.
- `scoped_lock` locks them together.
- TSan sees the inversion.

## idea.md

```md
# Deadlock
- Deadlock: each thread holds one mutex and waits for the one the other holds.
- A single cycle in the locking orders is enough for the risk to exist.
- `std::scoped_lock lock(a, b)` locks several mutexes without deadlocking.
- If locks are taken in steps, adopt one order for the whole program.
- ThreadSanitizer reports `lock-order-inversion` even when the run did not freeze.
- See cppreference, "std::scoped_lock", and the C++ Core Guidelines, `CP.20` and `CP.21`.
```

## inversion.cpp

```cpp
#include <mutex>
#include <thread>

std::mutex vault;
std::mutex ledger;

int main() {
    std::thread deposit([] {
        std::lock_guard first(vault);
        std::lock_guard second(ledger);
    });
    deposit.join();
    std::thread audit([] {
        std::lock_guard first(ledger);
        std::lock_guard second(vault);
    });
    audit.join();
    return 0;
}
```

```output
==================
WARNING: ThreadSanitizer: lock-order-inversion (potential deadlock) (pid=N)
  Cycle in lock order graph: M0 (0x0) => M1 (0x0) => M0

  Mutex M1 acquired here while holding mutex M0 in thread T1:
    ...
    #1 std::__1::mutex::lock() <null> (libc++.so.1+0x0)
    #2 main::$_0::operator()() const inversion.cpp:10:25 (app+0x0)
    ...

    HINT: use TSAN_OPTIONS=second_deadlock_stack=1 to get more informative warning message

  Mutex M0 acquired here while holding mutex M1 in thread T2:
    ...
    #1 std::__1::mutex::lock() <null> (libc++.so.1+0x0)
    #2 main::$_1::operator()() const inversion.cpp:15:25 (app+0x0)
    ...

  Thread T1 (tid=N, finished) created by main thread at:
    ...
    #2 std::__1::thread::thread[abi:nqe230108]<main::$_0, 0>(main::$_0&&) $LLVM/bin/../include/c++/v1/__thread/thread.h:227:16 (app+0x0)
    #3 main inversion.cpp:8:17 (app+0x0)

  Thread T2 (tid=N, running) created by main thread at:
    ...
    #2 std::__1::thread::thread[abi:nqe230108]<main::$_1, 0>(main::$_1&&) $LLVM/bin/../include/c++/v1/__thread/thread.h:227:16 (app+0x0)
    #3 main inversion.cpp:13:17 (app+0x0)

SUMMARY: ThreadSanitizer: lock-order-inversion (potential deadlock) ($LLVM/lib/x86_64-unknown-linux-gnu/libc++.so.1+0x0) in std::__1::mutex::lock()
==================
ThreadSanitizer: reported 1 warnings
```

```notes
12 = "One thread at a time: it does not freeze, but the reversed order is recorded."
```

## transfer.cpp

```cpp
#include <mutex>
#include <print>
#include <thread>

struct Account {
    std::mutex mutex{};
    int balance = 0;
};

void transfer(Account& from, Account& to, int amount) {
    std::scoped_lock lock(from.mutex, to.mutex);
    from.balance -= amount;
    to.balance += amount;
}

int main() {
    Account ana{.balance = 100};
    Account bento{.balance = 100};
    {
        std::jthread a([&] { transfer(ana, bento, 30); });
        std::jthread b([&] { transfer(bento, ana, 10); });
    }
    std::println("{} {}", ana.balance, bento.balance);
    return 0;
}
```

```output
80 120
```

```notes
11 = "Both mutexes are locked together, in whatever order is safe."
```

## incident_frozen.log

{{quiz:c2-incident-1}}

# Condition variables

- Wait without spinning.
- The predicate decides.
- Change, then notify.

## idea.md

```md
# std::condition_variable
- `cv.wait(lock)` releases the mutex, sleeps and locks it again on waking; the lock is a `std::unique_lock`.
- The thread may wake without anyone having notified it (spurious wakeup).
- `cv.wait(lock, pred)` is the same as `while (!pred()) cv.wait(lock);`.
- A notification is not stored: if nobody is asleep, it is lost.
- Change the state with the mutex held, then call `notify_one` or `notify_all`.
- See cppreference, "std::condition_variable", and the Core Guidelines, `CP.42`.
```

## kitchen.cpp

```cpp
#include <condition_variable>
#include <mutex>
#include <print>
#include <thread>

std::mutex door;
std::condition_variable bell;
bool dish_ready = false;

int main() {
    std::jthread waiter([] {
        std::unique_lock lock(door);
        bell.wait(lock, [] { return dish_ready; });
        std::println("waiter takes the dish");
    });
    {
        std::lock_guard lock(door);
        dish_ready = true;
    }
    bell.notify_one();
    return 0;
}
```

```output
waiter takes the dish
```

```notes
13 = "Works even if the notification comes first: the predicate is checked before sleeping."
```

## trap_desk.cpp

{{quiz:c3-trap-1}}

# Bounded queue

- Fixed capacity.
- Two conditions, two signals.
- The fast producer waits.

## idea.md

```md
# Bounded queue
- A bounded queue has room for N items.
- `push` waits for space; `pop` waits for an item.
- Each condition has its own variable, so each signal wakes the right side.
- `notify_one` wakes one thread; `notify_all` wakes all that are waiting.
- The limit slows down a producer that is faster than the consumer.
- It plays the role a bounded channel plays in Rust.
```

## belt.cpp

```cpp
#include <condition_variable>
#include <cstddef>
#include <mutex>
#include <print>
#include <queue>
#include <thread>

class Belt {
  public:
    explicit Belt(std::size_t slots) : slots_(slots) {}

    void put(int box) {
        std::unique_lock lock(mutex_);
        has_space_.wait(lock, [this] { return queue_.size() < slots_; });
        queue_.push(box);
        has_item_.notify_one();
    }

    int take() {
        std::unique_lock lock(mutex_);
        has_item_.wait(lock, [this] { return !queue_.empty(); });
        int box = queue_.front();
        queue_.pop();
        has_space_.notify_one();
        return box;
    }

  private:
    std::size_t slots_;
    std::queue<int> queue_;
    std::mutex mutex_;
    std::condition_variable has_space_;
    std::condition_variable has_item_;
};

int main() {
    Belt belt(2);
    std::jthread producer([&belt] {
        for (int box = 1; box <= 5; ++box) {
            belt.put(box);
        }
    });
    int sum = 0;
    for (int i = 0; i < 5; ++i) {
        sum += belt.take();
    }
    std::println("sum: {}", sum);
    return 0;
}
```

```output
sum: 15
```

```notes
15 = "The producer sleeps here when the belt is full."
```

## incident_signal.log

{{quiz:c4-incident-1}}

# shared_mutex

- Many readers together.
- One writer alone.
- For read-mostly data.

## idea.md

```md
# std::shared_mutex
- `std::shared_mutex` allows many readers at once or a single writer.
- Readers use `std::shared_lock`; the writer uses `std::unique_lock`.
- Under `shared_lock` you only read: writing there is a data race.
- It costs more than a plain mutex and pays off only with many reads and few writes.
```

## menu.cpp

```cpp
#include <mutex>
#include <print>
#include <shared_mutex>
#include <thread>

class Menu {
  public:
    int price() const {
        std::shared_lock lock(mutex_);
        return price_;
    }
    void update(int next) {
        std::unique_lock lock(mutex_);
        price_ = next;
    }

  private:
    mutable std::shared_mutex mutex_;
    int price_ = 18;
};

int main() {
    Menu menu;
    menu.update(21);
    int a = 0;
    int b = 0;
    {
        std::jthread one([&] { a = menu.price(); });
        std::jthread two([&] { b = menu.price(); });
    }
    std::println("{} {}", a, b);
    return 0;
}
```

```output
21 21
```

```notes
18 = "`mutable` lets a `const` method lock the mutex."
```
