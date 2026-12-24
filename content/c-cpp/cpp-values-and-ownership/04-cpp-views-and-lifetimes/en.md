+++
title = "Views and lifetimes"
npc = "Master Elias Luneta"
hello = [
  "Through the spyglass you see the tower. Is it still there? The glass does not know.",
  "Whoever only looks must know how long there is something to look at.",
]
after = "Now you distrust every address that lasts longer than its owner."

[techniques.cpp-views-for-parameters-not-storage]
name = "Views for parameters only"
desc = "Use `string_view` and `span` to read during a call; to keep the data, copy it into an owning type."

[techniques.cpp-capture-by-value-when-outliving]
name = "Capture by value when it outlives"
desc = "If the lambda outlives the scope, capture by value what it uses."

[techniques.cpp-never-return-a-reference-to-a-local]
name = "Never return a reference to a local"
desc = "Return locals by value, never by reference, pointer or view."

+++

# string_view and span

- They look, not own.
- Great as parameters.
- No data is copied.

## idea.md

```md
# string_view and span
- `std::string_view` is an address and a length over characters that belong to someone else.
- `std::span<T>` does the same for a contiguous sequence, such as an array or a `std::vector`.
- As parameters, they accept several sources without copying.
- They do not keep the data alive: the owner must outlast the view.
- Use `std::span<const T>` when the function only reads.
- See C++ Core Guidelines, `SL.str.2` and `R.14`.
- Compare with Rust: its borrow checker verifies lifetimes when the program is compiled.
```

## averages.cpp

```cpp
#include <print>
#include <span>
#include <string>
#include <string_view>
#include <vector>

static int vowels(std::string_view text) {
    int total = 0;
    for (char letter : text) {
        if (std::string_view("aeiou").contains(letter)) {
            total++;
        }
    }
    return total;
}

static int sum(std::span<const int> numbers) {
    int total = 0;
    for (int number : numbers) {
        total += number;
    }
    return total;
}

int main() {
    std::string city = "aveiro";
    std::vector<int> scores{7, 8, 9};
    int fixed[2] = {1, 2};
    std::println("{} {}", vowels(city), vowels("porto"));
    std::println("{} {}", sum(scores), sum(fixed));
    return 0;
}
```

```output
4 2
24 3
```

```notes
8 = "Accepts a `std::string`, a literal and another view, without copying characters."
18 = "`span` is the same idea for a contiguous sequence."
```

## incident_audit.log

{{quiz:c1-incident-1}}

# A view of a temporary

- A temporary dies early.
- The view dangles.
- ASan reports it.

## idea.md

```md
# A view of a temporary
- A temporary is destroyed at the end of the full expression that created it, unless it is bound directly to a `const T&` or `T&&`, which extends its lifetime.
- A view of it, kept in a variable, is left pointing at freed memory.
- The compiler warns in some cases, not all: when the view passes through a function, it may stay silent.
- AddressSanitizer reports the read at run time as `heap-use-after-free` when the text was on the heap.
- Keep a `std::string` when the text has to last.
```

## folder.cpp

```cpp
#include <print>
#include <string>
#include <string_view>

static std::string path_for(const std::string& file) {
    return "shared-documents-of-the-whole-team/" + file;
}

static std::string_view folder_name_of(std::string_view path) {
    return path.substr(0, path.find('/'));
}

int main() {
    std::string_view folder = folder_name_of(path_for("minutes.txt"));
    std::println("{}", folder);
    return 0;
}
```

```output
=================================================================
==N==ERROR: AddressSanitizer: heap-use-after-free on address 0x0 at pc 0x0 bp 0x0 sp 0x0
READ of size 34 at 0x0 thread T0
    ...
    #24 0x0 in void std::__1::println[abi:nqe230108]<std::__1::basic_string_view<char, std::__1::char_traits<char>>&>(std::__1::basic_format_string<char, std::__1::type_identity<std::__1::basic_string_view<char, std::__1::char_traits<char>>&>::type>, std::__1::basic_string_view<char, std::__1::char_traits<char>>&) $LLVM/bin/../include/c++/v1/print:353:3
    #25 0x0 in main folder.cpp:15:5
    ...

0x0 is located 0 bytes inside of 48-byte region [0x0,0x0)
freed by thread T0 here:
    #0 0x0 in operator delete(void*, unsigned long) /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_new_delete.cpp:187:3
    #1 0x0 in main folder.cpp:14:31
    ...

previously allocated by thread T0 here:
    #0 0x0 in operator new(unsigned long) /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_new_delete.cpp:109:35
    ...

SUMMARY: AddressSanitizer: heap-use-after-free folder.cpp:15:5 in main
```

```notes
14 = "The temporary `std::string` dies at the end of this line."
```

## trap_reader.cpp

{{quiz:c2-trap-1}}

# A reference to a local

- A local dies on exit.
- Never return it by `&`.
- Return the value.

## idea.md

```md
# A reference to a local
- A local variable is destroyed when the function ends.
- Returning a reference, pointer or view of it leaves the caller with no object.
- Clang warns with `-Wreturn-stack-address`.
- Return by value: elision and moving, from the previous master, make that cheap.
- See C++ Core Guidelines, `F.43`.
```

## label.cpp

```cpp
#include <print>
#include <string>

static const std::string& label(int number) {
    std::string text = "box " + std::to_string(number);
    return text;
}

int main() {
    std::println("{}", label(3));
    return 0;
}
```

```output
label.cpp:6:12: warning: reference to stack memory associated with local variable 'text' returned [-Wreturn-stack-address]
    6 |     return text;
      |            ^~~~
1 warning generated.
```

## incident_leaderboard.log

{{quiz:c3-incident-1}}

# Captures that outlive

- `[&]` copies nothing.
- `[x]` copies the value.
- Escaping lambdas copy.

## idea.md

```md
# Captures that outlive
- A lambda captures variables by reference, `[&x]`, or by value, `[x]`.
- By reference, it depends on the original variable staying alive.
- If the lambda is stored, returned or run later, capture by value.
- The copy is made when the lambda is created; later changes to the variable do not reach it.
- See C++ Core Guidelines, `F.53`.
```

## alarm.cpp

```cpp
#include <functional>
#include <print>

static std::function<int()> schedule() {
    int minutes = 15;
    std::function<int()> reminder = [&minutes] { return minutes; };
    return reminder;
}

int main() {
    auto reminder = schedule();
    std::println("{}", reminder());
    return 0;
}
```

```output
=================================================================
==N==ERROR: AddressSanitizer: stack-use-after-return on address 0x0 at pc 0x0 bp 0x0 sp 0x0
READ of size 4 at 0x0 thread T0
    #0 0x0 in schedule()::$_0::operator()() const alarm.cpp:6:57
    ...
    #7 0x0 in main alarm.cpp:12:24
    ...

Address 0x0 is located in stack of thread T0 at offset 32 in frame
    #0 0x0 in schedule() alarm.cpp:4

  This frame has 1 object(s):
    [32, 36) 'minutes' (line 5) <== Memory access at offset 32 is inside this variable
HINT: this may be a false positive if your program uses some custom stack unwind mechanism, swapcontext or vfork
      (longjmp and C++ exceptions *are* supported)
SUMMARY: AddressSanitizer: stack-use-after-return alarm.cpp:6:57 in schedule()::$_0::operator()() const
```

```notes
6 = "The lambda keeps only the address of the local variable."
```

## alarm_copy.cpp

```cpp
#include <functional>
#include <print>

static std::function<int()> schedule() {
    int minutes = 15;
    std::function<int()> reminder = [minutes] { return minutes; };
    minutes = 30;
    return reminder;
}

int main() {
    auto reminder = schedule();
    std::println("{}", reminder());
    return 0;
}
```

```output
15
```

```notes
6 = "The lambda takes its own copy, made at this moment."
```

## incident_scheduler.log

{{quiz:c4-incident-1}}

# clang::lifetimebound

- Annotate the parameter.
- More warnings.
- Not everything.

## idea.md

```md
# clang::lifetimebound
- `[[clang::lifetimebound]]` on a parameter says the result may point into the argument.
- With it, Clang warns when the result is kept from a temporary.
- It is a Clang annotation, not part of the standard.
- It helps find mistakes but changes no lifetime.
```

## hint.cpp

```cpp
#include <print>
#include <string>

static const std::string& first_of(const std::string& a [[clang::lifetimebound]]) { return a; }

int main() {
    const std::string& name = first_of(std::string("attendance list"));
    std::println("{}", name);
    return 0;
}
```

```output
hint.cpp:7:40: warning: temporary bound to local reference 'name' will be destroyed at the end of the full-expression [-Wdangling]
    7 |     const std::string& name = first_of(std::string("attendance list"));
      |                                        ^~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
1 warning generated.
```
