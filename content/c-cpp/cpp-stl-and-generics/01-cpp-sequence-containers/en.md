+++
title = "Sequence containers and invalidation"
npc = "Master Amélia Prateleira"
hello = [
  "Everything on its shelf. The trouble starts when the whole shelf moves.",
  "Before you keep an address, ask who can still move the shelves.",
]
after = "Now you know when an address still holds and when it only seems to."

[techniques.cpp-reserve-when-size-is-known]
name = "Reserve when the size is known"
desc = "Call `reserve` before filling a `std::vector` whose size you already know."

[techniques.cpp-never-hold-an-iterator-across-growth]
name = "Never hold an iterator across growth"
desc = "After a `push_back`, `insert` or `erase`, get the iterator, pointer or reference again."

[techniques.cpp-erase-if-instead-of-erase-loop]
name = "`std::erase_if` instead of a loop"
desc = "To remove by a condition, use `std::erase_if` instead of `erase` inside a loop."

[techniques.cpp-harden-libcxx-in-test-builds]
name = "Hardened libc++ in test builds"
desc = "Turn on libc++ hardening mode in debug and test builds."

+++

# std::vector: size and capacity

- Contiguous elements.
- Capacity is the headroom.
- `reserve` avoids moves.

## idea.md

```md
# std::vector: size and capacity
- `std::vector` keeps its elements in one contiguous block on the heap.
- `size()` is how many elements exist; `capacity()` is how many fit in the current block.
- When nothing else fits, the vector asks for a larger block, carries the elements over and frees the old one. The standard does not fix the growth factor.
- `shrink_to_fit()` asks the vector to give the headroom back; the standard does not force it.
- `reserve(n)` guarantees room for at least `n` elements without changing the size.
- `resize(n)` is different: it changes the size and creates elements.
- See cppreference, "std::vector".
```

## seats.cpp

```cpp
#include <print>
#include <vector>

int main() {
    std::vector<int> seats;
    seats.reserve(4);
    std::println("size: {}", seats.size());

    std::size_t promised = seats.capacity();
    for (int i = 1; i <= 4; i++) {
        seats.push_back(i * 10);
    }
    std::println("same block: {}", seats.capacity() == promised);

    seats.push_back(50);
    std::println("size: {}", seats.size());
    std::println("grew: {}", seats.capacity() > promised);
    return 0;
}
```

```output
size: 0
same block: true
size: 5
grew: true
```

```notes
6 = "Reserves room; the size stays zero."
```

## incident_startup.log

{{quiz:c1-incident-1}}

# Invalidation

- Growth moves everything.
- Old addresses die.
- Get them again.

## idea.md

```md
# Invalidation
- Iterators, pointers and references to elements point into the vector's block.
- If a `push_back` or `insert` reallocates, all of them stop being valid.
- Without reallocation, `insert` and `erase` still invalidate everything from the changed position on.
- An index stays a number: you can keep it and index again later.
- AddressSanitizer reports a read in the old block as `heap-use-after-free`.
- In Rust the same idea does not even compile: see the extra chapter of `rust-borrowing`.
- See cppreference, "Iterator invalidation".
```

## playlist.cpp

```cpp
#include <print>
#include <string>
#include <vector>

int main() {
    std::vector<std::string> songs{"opening of the first party night", "chorus"};
    for (auto it = songs.begin(); it != songs.end(); ++it) {
        if (it->starts_with("opening")) {
            songs.push_back("encore: opening");
        }
    }
    std::println("{}", songs.size());
    return 0;
}
```

```output
=================================================================
==N==ERROR: AddressSanitizer: heap-use-after-free on address 0x0 at pc 0x0 bp 0x0 sp 0x0
READ of size 1 at 0x0 thread T0
    ...
    #4 0x0 in std::__1::basic_string<char, std::__1::char_traits<char>, std::__1::allocator<char>>::starts_with[abi:nqe230108](char const*) const $LLVM/bin/../include/c++/v1/string:2010:12
    #5 0x0 in main playlist.cpp:8:17
    ...

0x0 is located 24 bytes inside of 48-byte region [0x0,0x0)
freed by thread T0 here:
    ...
    #9 0x0 in std::__1::vector<std::__1::basic_string<char, std::__1::char_traits<char>, std::__1::allocator<char>>, std::__1::allocator<std::__1::basic_string<char, std::__1::char_traits<char>, std::__1::allocator<char>>>>::push_back[abi:nqe230108](std::__1::basic_string<char, std::__1::char_traits<char>, std::__1::allocator<char>>&&) $LLVM/bin/../include/c++/v1/__vector/vector.h:466:90
    #10 0x0 in main playlist.cpp:9:19
    ...

previously allocated by thread T0 here:
    ...
    #8 0x0 in std::__1::vector<std::__1::basic_string<char, std::__1::char_traits<char>, std::__1::allocator<char>>, std::__1::allocator<std::__1::basic_string<char, std::__1::char_traits<char>, std::__1::allocator<char>>>>::vector[abi:nqe230108](std::initializer_list<std::__1::basic_string<char, std::__1::char_traits<char>, std::__1::allocator<char>>>) $LLVM/bin/../include/c++/v1/__vector/vector.h:276:5
    #9 0x0 in main playlist.cpp:6:30
    ...

SUMMARY: AddressSanitizer: heap-use-after-free playlist.cpp:8:17 in main
```

```notes
9 = "If the vector reallocates here, `it` and the earlier `end()` are no longer valid."
```

## trap_enrolment.cpp

{{quiz:c2-trap-1}}

## incident_label.log

{{quiz:c2-incident-1}}

# at, [] and hardened libc++

- `[]` does not check.
- `at` throws.
- Hardening stops the run.

## idea.md

```md
# at, [] and hardened libc++
- `v[i]` does not check the index: out of bounds is undefined behavior.
- `v.at(i)` checks and throws `std::out_of_range`.
- libc++ has hardening modes, chosen with the `_LIBCPP_HARDENING_MODE` macro.
- In `FAST` mode, an out-of-bounds `[]` stops the program instead of reading whatever is there.
- Use `FAST` or `DEBUG` mode in debug and test builds.
- See the libc++ docs, "Hardening Modes".
```

## with_at.cpp

```cpp
#include <print>
#include <stdexcept>
#include <vector>

int main() {
    std::vector<int> floors{2, 4, 6};
    try {
        std::println("{}", floors.at(3));
    } catch (const std::out_of_range&) {
        std::println("no such floor");
    }
    return 0;
}
```

```output
no such floor
```

## hardened.cpp

```cpp
#include <print>
#include <vector>

int main() {
    std::vector<int> floors{2, 4, 6};
    std::size_t wanted = floors.size();
    std::println("reading {}", wanted);
    std::println("{}", floors[wanted]);
    return 0;
}
```

```output
reading 3
Illegal instruction
```

```notes
8 = "The index equals the size: one past the last."
```

## incident_report.log

{{quiz:c3-incident-1}}

# array, deque, string and erase_if

- Each has its use.
- Different invalidation rules.
- `erase_if` removes in one pass.

## idea.md

```md
# array, deque, string and erase_if
- `std::array<T, N>` has a fixed size and allocates nothing on the heap: nothing makes it move.
- `std::deque` inserts cheaply at both ends. Inserting at an end invalidates iterators, but not references to the elements.
- `std::string` is a container of characters: modifying it can invalidate what points into it.
- `std::remove_if` only shifts the survivors forward, without shrinking the container.
- Each `erase` in the middle of a vector shifts the rest; inside a loop, the cost grows with the square of the size.
- `std::erase_if(c, condition)` walks once and returns how many left.
```

## order_queue.cpp

```cpp
#include <array>
#include <deque>
#include <print>
#include <string>
#include <vector>

int main() {
    std::array<int, 3> tills{1, 2, 3};
    std::deque<std::string> line{"Dave"};
    std::string& head = line.front();
    line.push_front("Vera");
    line.push_back("Noel");
    std::println("{} {} {}", tills.size(), line.front(), head);

    std::vector<int> grades{3, 9, 4, 8, 2};
    auto gone = std::erase_if(grades, [](int grade) { return grade < 5; });
    std::println("{} {}", gone, grades.size());
    return 0;
}
```

```output
3 Vera Dave
3 2
```

```notes
12 = "The reference stays on the same element despite the insertion at the front."
```

## incident_cleanup.log

{{quiz:c4-incident-1}}

# std::vector<bool>

- One bit per value.
- `[]` returns a proxy.
- Generic code can trip on it.

## idea.md

```md
# std::vector<bool>
- `std::vector<bool>` is a specialization that stores each value in one bit.
- There is no addressable `bool`, so `v[i]` on a non-const vector returns a proxy object.
- That is why it breaks the rules of the other containers and surprises generic code.
- When you need real elements, `std::vector<char>` is a way out.
```

## lamps.cpp

```cpp
#include <print>
#include <vector>

int main() {
    std::vector<bool> lamps{true, false, true};
    bool copy = lamps[1];
    lamps.flip();
    std::println("{} {} {}", copy, bool(lamps[0]), bool(lamps[1]));
    return 0;
}
```

```output
false false true
```

```notes
6 = "Converting to `bool` copies the value of the bit."
```
