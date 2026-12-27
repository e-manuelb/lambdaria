+++
title = "Tasks, futures and cancellation"
npc = "Master Baltazar Recado"
hello = [
  "I send the errand and keep the stub: the answer comes back on it, good or bad.",
  "And every messenger must know when to come home.",
]
after = "No task vanishes without an answer, and the house closes with everyone back."

[techniques.cpp-bounded-queue-for-backpressure]
name = "A bounded queue for backpressure"
desc = "Bound the work queue so producers feel it when the pool cannot keep up."

[techniques.cpp-stop-token-in-every-worker-loop]
name = "`stop_token` in every worker loop"
desc = "Every worker loop checks the `stop_token` or waits with it."

[techniques.cpp-join-every-worker-on-shutdown]
name = "Join every worker on shutdown"
desc = "On shutdown, stop accepting, tell the workers and wait for each one to finish."

[techniques.cpp-call-get-on-every-future]
name = "Call `get` on every future"
desc = "Keep the future and call `get`: the task's error arrives through it."

+++

# std::async and futures

- One task, one result.
- Choose the policy.
- `get` once.

## idea.md

```md
# std::async
- `std::async(std::launch::async, f)` runs `f` on another thread and returns a `std::future`.
- With `std::launch::deferred`, `f` runs only when someone asks for the result, on the asker's thread.
- With no policy, the library picks one of the two.
- `get()` waits, returns the value and can be called only once.
- The destructor of a future from `std::async` with `launch::async` waits for the task.
- See cppreference, "std::async".
- Unlike Rust's `async`/`await`, no runtime schedules tasks here: each `launch::async` uses a thread.
```

## estimates.cpp

```cpp
#include <future>
#include <print>

int quote(int meters) { return meters * 25; }

int main() {
    auto wall = std::async(std::launch::async, quote, 4);
    auto later = std::async(std::launch::deferred, [] {
        std::println("computing the roof");
        return 900;
    });
    std::println("before get");
    std::println("{}", wall.get());
    std::println("{}", later.get());
    return 0;
}
```

```output
before get
100
computing the roof
900
```

```notes
8 = "Nothing runs yet: the deferred task waits for `get`."
```

## trap_notices.cpp

{{quiz:c1-trap-1}}

# promise and exceptions

- One end writes.
- The other reads.
- The exception travels too.

## idea.md

```md
# std::promise
- `std::promise<T>` is the writing end; `get_future()` hands out the reading end.
- A promise can only be moved, not copied.
- `set_value` delivers the value; `set_exception(std::current_exception())` delivers the error.
- `get()` rethrows the stored exception on the asking thread, also the one from `std::async`.
- A promise destroyed without an answer makes `get()` throw `std::future_error`.
- See cppreference, "std::promise".
```

## safe.cpp

```cpp
#include <exception>
#include <future>
#include <print>
#include <stdexcept>
#include <thread>

void open(std::promise<int> answer) {
    try {
        throw std::runtime_error("wrong combination");
    } catch (...) {
        answer.set_exception(std::current_exception());
    }
}

int main() {
    std::promise<int> request;
    auto result = request.get_future();
    std::jthread locksmith(open, std::move(request));
    try {
        std::println("{}", result.get());
    } catch (const std::runtime_error& error) {
        std::println("failed: {}", error.what());
    }
    return 0;
}
```

```output
failed: wrong combination
```

```notes
19 = "The promise moves into the thread; the future stays here."
```

## incident_silence.log

{{quiz:c2-incident-1}}

# Thread pool

- Few workers, many tasks.
- A bounded queue.
- Close, then wait.

## idea.md

```md
# Fixed pool
- A pool creates N workers once, and they take tasks from a queue.
- Each worker runs one task at a time, outside the queue lock.
- With a bounded queue, the sender waits when it is full.
- To shut down, mark the queue closed, notify everyone and join.
```

## workshop.cpp

```cpp
#include <condition_variable>
#include <cstddef>
#include <functional>
#include <mutex>
#include <print>
#include <queue>
#include <thread>
#include <vector>

struct Queue {
    std::mutex mutex;
    std::condition_variable changed;
    std::queue<int> parts;
    bool closed = false;
};

void send(Queue& queue, int part) {
    std::unique_lock lock(queue.mutex);
    queue.changed.wait(lock, [&queue] { return queue.parts.size() < 3; });
    queue.parts.push(part);
    queue.changed.notify_all();
}

void work(Queue& queue, std::vector<int>& done) {
    while (true) {
        std::unique_lock lock(queue.mutex);
        queue.changed.wait(lock, [&queue] { return queue.closed || !queue.parts.empty(); });
        if (queue.parts.empty()) {
            return;
        }
        int part = queue.parts.front();
        queue.parts.pop();
        queue.changed.notify_all();
        lock.unlock();
        done[static_cast<std::size_t>(part)] = part * part;
    }
}

int main() {
    Queue queue;
    std::vector<int> done(8, 0);
    {
        std::vector<std::jthread> workers;
        for (int w = 0; w < 3; ++w) {
            workers.emplace_back(work, std::ref(queue), std::ref(done));
        }
        for (int part = 0; part < 8; ++part) {
            send(queue, part);
        }
        std::lock_guard lock(queue.mutex);
        queue.closed = true;
        queue.changed.notify_all();
    }
    int sum = 0;
    for (int value : done) {
        sum += value;
    }
    std::println("{}", sum);
    return 0;
}
```

```output
140
```

```notes
28 = "Empty and closed queue: the worker leaves."
34 = "The task runs without the lock."
```

## incident_memory.log

{{quiz:c3-incident-1}}

# stop_token and shutdown

- Cancelling is asking.
- The worker must look.
- Then join.

## idea.md

```md
# Cooperative cancellation
- If the `std::jthread` function takes a `std::stop_token`, it is passed in automatically.
- `request_stop()` only raises a request; the thread is not interrupted.
- The worker checks `stop_requested()` or waits with `condition_variable_any::wait(lock, token, pred)`.
- The `std::jthread` destructor calls `request_stop()` and then joins.
- See cppreference, "std::stop_token".
```

## watchman.cpp

```cpp
#include <condition_variable>
#include <mutex>
#include <print>
#include <stop_token>
#include <thread>

void watch(std::stop_token token) {
    std::mutex mutex;
    std::condition_variable_any signal;
    std::unique_lock lock(mutex);
    signal.wait(lock, token, [] { return false; });
    std::println("watchman: leaving");
}

int main() {
    std::jthread watchman(watch);
    watchman.request_stop();
    watchman.join();
    std::println("gate closed");
    return 0;
}
```

```output
watchman: leaving
gate closed
```

```notes
11 = "The wait ends when a stop is requested, even with a false predicate."
```

## incident_stop.log

{{quiz:c4-incident-1}}

# Coroutines

- Functions that pause.
- Useful for I/O.
- Someone must resume them.

## idea.md

```md
# Coroutines in C++20
- A coroutine uses `co_await`, `co_yield` or `co_return` and can pause without blocking the thread.
- The language gives the mechanism; what resumes the coroutine comes from a library.
- `co_return` ends the coroutine and delivers the result; `co_yield` delivers a value and pauses.
- What it must remember between pauses lives in its own frame, usually on the heap.
- C++ servers use an event loop library (such as Asio) for many connections on few threads.
```
