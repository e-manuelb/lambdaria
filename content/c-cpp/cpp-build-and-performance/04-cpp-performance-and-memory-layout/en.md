+++
title = "Performance and memory layout"
npc = "Master Teodora Gaveta"
hello = [
  "I can tell a badly packed drawer by the sound it makes. Memory is the same.",
  "Before you make anything faster, show me what you counted.",
]
after = "Each thing in its place, and nothing carried twice. Now go measure."

[techniques.cpp-order-fields-to-avoid-padding]
name = "Order fields to avoid padding"
desc = "Declare the members with the largest alignment first, so the gaps between them shrink."

[techniques.cpp-count-allocations-in-hot-paths]
name = "Count allocations in hot paths"
desc = "Count how many times a frequent operation asks for memory, and remove the requests you do not need."

[techniques.cpp-contiguous-containers-first]
name = "Contiguous containers first"
desc = "Start with a container that keeps its elements in one block, and switch only for a measured reason."
+++

# Size, alignment and padding

- Each type has an alignment.
- Gaps fill the difference.
- Order changes the size.

## idea.md

```md
# Size, alignment and padding
- Each type has a size and an alignment: its address is a multiple of the alignment.
- Members sit in declaration order. The compiler leaves unused bytes, called padding, to keep each one aligned.
- The size of a struct is a multiple of its largest alignment, so there may be padding at the end.
- On x86-64 Linux, `bool` takes 1 byte, `int` 4, `double` and pointers 8.
- `offsetof(Type, member)` says where a member starts.
- See cppreference, "Object".
```

```panel
kind = "table"
title = "Loose, on x86-64 Linux"
header = ["Bytes", "What is there"]
rows = [
  ["0", "open"],
  ["1 to 7", "padding"],
  ["8 to 15", "price"],
  ["16", "vip"],
  ["17 to 23", "padding"],
]
```

## layout.cpp

```cpp
#include <cstddef>
#include <print>

struct Loose {
    bool open;
    double price;
    bool vip;
};

struct Tight {
    double price;
    bool open;
    bool vip;
};

int main() {
    std::println("{} {}", sizeof(Loose), offsetof(Loose, price));
    std::println("{} {}", sizeof(Tight), offsetof(Tight, open));
    return 0;
}
```

```output
24 8
16 8
```

```notes
5 = "Three members, 10 bytes of data."
11 = "Same members, largest alignment first."
```

## incident_memory.log

{{quiz:c1-incident-1}}

# Containers and allocations

- A node is one allocation.
- A block holds many elements.
- You can count them.

## idea.md

```md
# Containers and allocations
- `std::vector` keeps its elements in one block of memory.
- `std::list`, `std::set` and `std::map` keep each element in a node of its own, allocated separately.
- Asking for memory costs time, and nodes can end up far apart.
- A program may replace the global `operator new`, and so count the requests.
- Reach for `std::vector` first; change when a measurement says so.
- See the C++ Core Guidelines, "Per.19".
```

## count_allocations.cpp

```cpp
#include <cstdlib>
#include <list>
#include <new>
#include <print>
#include <vector>

static int allocations = 0;

void* operator new(std::size_t size) {
    ++allocations;
    if (void* memory = std::malloc(size)) {
        return memory;
    }
    throw std::bad_alloc{};
}

void operator delete(void* memory) noexcept { std::free(memory); }
void operator delete(void* memory, std::size_t) noexcept { std::free(memory); }

int main() {
    std::vector<int> row;
    row.reserve(100);
    for (int i = 0; i < 100; ++i)
        row.push_back(i);
    std::println("vector: {}", allocations);

    allocations = 0;
    std::list<int> chain;
    for (int i = 0; i < 100; ++i)
        chain.push_back(i);
    std::println("list: {}", allocations);
    return 0;
}
```

```output
vector: 1
list: 100
```

```notes
10 = "Every `new` in the program comes through here."
22 = "One request, before the loop."
```

## incident_requests.log

{{quiz:c2-incident-1}}

# What the optimizer changes

- Debug and release differ.
- Some requests vanish.
- Unused work disappears.

## idea.md

```md
# What the optimizer changes
- At `-O0` the code does what you wrote, step by step. At `-O2` it only has to keep what can be observed.
- The compiler may remove a `new` whose memory nobody uses; Clang 23 does it here.
- libc++ keeps a `std::string` of up to 22 chars inside the object on x86-64: no allocation.
- `-Rpass=inline` makes Clang list the calls it inlined.
- See cppreference, "The as-if rule".
```

## elision.cpp

```cpp
#include <cstdlib>
#include <new>
#include <print>

static int allocations = 0;

void* operator new(std::size_t size) {
    ++allocations;
    if (void* memory = std::malloc(size)) {
        return memory;
    }
    throw std::bad_alloc{};
}

void operator delete(void* memory) noexcept { std::free(memory); }
void operator delete(void* memory, std::size_t) noexcept { std::free(memory); }

int main() {
    for (int i = 0; i < 100; ++i) {
        int* scratch = new int{i};
        delete scratch;
    }
    std::println("{}", allocations);
    return 0;
}
```

```output
100
```

```notes
20 = "Built with the default command, without optimization."
```

## elision_release.cpp

```cpp
#include <cstdlib>
#include <new>
#include <print>

static int allocations = 0;

void* operator new(std::size_t size) {
    ++allocations;
    if (void* memory = std::malloc(size)) {
        return memory;
    }
    throw std::bad_alloc{};
}

void operator delete(void* memory) noexcept { std::free(memory); }
void operator delete(void* memory, std::size_t) noexcept { std::free(memory); }

int main() {
    for (int i = 0; i < 100; ++i) {
        int* scratch = new int{i};
        delete scratch;
    }
    std::println("{}", allocations);
    return 0;
}
```

```output
0
```

```notes
20 = "The same code, built with `-O2`."
```

## rpass.log

```text
$ cat fee.cpp
static int price_with_fee(int cents) { return cents + 50; }

int main() { return price_with_fee(100) == 150 ? 0 : 1; }
$ clang++ -std=c++23 -O2 -Rpass=inline -c fee.cpp
fee.cpp:3:21: remark: '_ZL14price_with_feei' inlined into 'main' with (cost=-15035, threshold=337) at callsite main:0:21; [-Rpass=inline]
    3 | int main() { return price_with_fee(100) == 150 ? 0 : 1; }
      |                     ^
```

```notes
6 = "Clang reports the call to `price_with_fee` on line 3 as inlined into `main`."
```

## incident_bench.log

{{quiz:c3-incident-1}}

# Cache lines

- Memory moves in lines.
- Neighbours arrive together.
- Writers can collide.

## idea.md

```md
# Cache lines
- The processor moves memory between RAM and its caches in blocks called cache lines: 64 bytes on x86-64.
- Data read together is cheapest when it sits together; the processor never fetches a single byte alone.
- Two threads writing to different variables in one line slow each other down: false sharing.
- `alignas(64)` starts an object on a new line, at the price of more memory.
- See cppreference, "alignas".
- Compare with Rust: the lesson `rust-zero-cost-and-memory-layout`.
```

## cache_lines.cpp

```cpp
#include <print>

struct Together {
    long hits;
    long misses;
};

struct Apart {
    alignas(64) long hits;
    alignas(64) long misses;
};

int main() {
    std::println("{} {}", sizeof(Together), sizeof(Apart));
    std::println("{}", alignof(Apart));
    return 0;
}
```

```output
16 128
64
```

```notes
9 = "Each counter gets a line of its own."
```

## sensor.cpp

{{quiz:c4-trap-1}}

# Extra: measuring

- Time depends on the machine.
- Counts repeat.
- A profiler shows where.

## idea.md

```md
# Extra: measuring
- The same program takes different times on different machines and even on two runs: the lessons never print times.
- A count of calls or comparisons is the same on every run.
- `perf record` samples which function is running; `perf report` shows where the samples fell.
- Compile with `-g` so `perf` can tie samples to source lines.
- Change one thing, then measure again.
- See the perf wiki, "Linux kernel profiling with `perf`".
```

## perf.sh

```bash
clang++ -std=c++23 -stdlib=libc++ -O2 -g -fno-omit-frame-pointer -o app app.cpp
perf record -g ./app
perf report
```

```notes
1 = "Keeps the frame pointers that `perf` follows to find the callers."
2 = "Samples the program while it runs; `-g` records who called whom."
```

## count_calls.cpp

```cpp
#include <print>
#include <string_view>

static int calls = 0;

static std::size_t length_of(std::string_view word) {
    ++calls;
    return word.size();
}

int main() {
    const std::string_view word = "bread";
    for (std::size_t i = 0; i < length_of(word); ++i) {
    }
    std::println("in the condition: {}", calls);

    calls = 0;
    const std::size_t length = length_of(word);
    for (std::size_t i = 0; i < length; ++i) {
    }
    std::println("before the loop: {}", calls);
    return 0;
}
```

```output
in the condition: 6
before the loop: 1
```

```notes
13 = "A condition is evaluated before every turn, and once more to leave."
18 = "Asked once and remembered."
```
