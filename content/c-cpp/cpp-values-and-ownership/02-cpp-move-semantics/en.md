+++
title = "Move semantics"
npc = "Master Jonas Frete"
hello = [
  "I have carried things from one side to the other for years. The trick is never to carry twice.",
  "And whoever handed the box over does not ask what is inside.",
]
after = "Now you know who takes the contents, when, and what stays behind."

[techniques.cpp-return-by-value-and-trust-elision]
name = "Return by value and trust elision"
desc = "Return locals and temporaries by name or by constructor, without `std::move`."

[techniques.cpp-do-not-read-a-moved-from-object]
name = "Do not read what was moved from"
desc = "After moving an object, only destroy it or assign it a new value."

[techniques.cpp-make-moves-noexcept]
name = "`noexcept` moves"
desc = "Mark move operations `noexcept`, so that containers move instead of copying."

+++

# Rvalue references and moving

- `T&&` binds temporaries.
- Moving takes resources.
- Copying duplicates.

## idea.md

```md
# Rvalue references and moving
- An lvalue expression has a place you will keep using, such as a variable; an rvalue is a value about to vanish, such as a temporary.
- `T&&` is an rvalue reference. The constructor `T(T&&)` and the assignment `T& operator=(T&&)` may take over the source's resources instead of duplicating them.
- `std::string` and `std::vector` already move: they hand over the memory block without copying the elements.
- A class that declares its own destructor or copy gets no generated move, and a "move" silently copies.
- See C++ Core Guidelines, `C.66`.
- Compare with Rust: its moves are checked, and the compiler rejects a later read of the moved variable.
```

## crates.cpp

```cpp
#include <print>
#include <string>
#include <utility>

class Crate {
  public:
    explicit Crate(const std::string& label) : label_(label) {}
    Crate(const Crate& other) : label_(other.label_) { std::println("copied"); }
    Crate(Crate&& other) noexcept : label_(std::move(other.label_)) { std::println("moved"); }
    const std::string& label() const { return label_; }

  private:
    std::string label_;
};

int main() {
    Crate first("books");
    Crate second = first;
    Crate third = std::move(first);
    std::println("{} {}", second.label(), third.label());
    return 0;
}
```

```output
copied
moved
books books
```

```notes
19 = "`first` is still a value you keep: a copy."
20 = "`std::move` lets the move constructor be chosen."
```

## incident_frames.log

{{quiz:c1-incident-1}}

# std::move is a cast

- `std::move` only casts.
- The constructor moves.
- The source still exists.

## idea.md

```md
# std::move is a cast
- `std::move(x)` moves nothing: it casts `x` to an rvalue, which lets the move overload be chosen.
- What takes the contents is the move constructor or move assignment that receives that rvalue.
- A standard library object that was moved from stays valid but holds an unspecified value. Destroy it or assign it a new one; do not count on its contents.
- A `const T` cannot be moved from: `std::move` of it ends in a copy.
```

## cast.cpp

```cpp
#include <print>
#include <string>
#include <utility>

int main() {
    std::string name = "report.pdf";
    std::string&& alias = std::move(name);
    std::println("after the cast: {}", name);

    std::string taken = std::move(alias);
    name = "next.pdf";
    std::println("{} {}", taken, name);
    return 0;
}
```

```output
after the cast: report.pdf
report.pdf next.pdf
```

```notes
7 = "Only the type of the expression changes: nothing was moved."
10 = "Now a move constructor runs and takes the contents."
```

# Use after move

- It compiles and runs.
- The value is not promised.
- `clang-tidy` finds it.

## idea.md

```md
# Use after move
- Reading an object after moving from it compiles without compiler warnings, but the language does not promise what you read.
- The usual mistake: move into a container or a function and keep using the variable.
- `clang-tidy`, with the `bugprone-use-after-move` check, finds the use without running the program.
- Assigning a new value makes the variable usable again.
```

## queue.cpp

```cpp
#include <print>
#include <string>
#include <utility>
#include <vector>

int main() {
    std::vector<std::string> queue;
    std::string message = "gate 4 has moved to gate 9 now";
    queue.push_back(std::move(message));
    std::println("{} characters queued", message.size());
    return 0;
}
```

```output
1 warning generated.
queue.cpp:10:42: warning: 'message' used after it was moved [bugprone-use-after-move]
   10 |     std::println("{} characters queued", message.size());
      |                                          ^
queue.cpp:9:11: note: move occurred here
    9 |     queue.push_back(std::move(message));
      |           ^
```

## incident_token.log

{{quiz:c3-incident-1}}

# Elision and noexcept

- Return by value.
- No `std::move` on return.
- Moves are `noexcept`.

## idea.md

```md
# Elision and noexcept
- `return T(...);` builds the result straight into its destination: no copy and no move. For a local returned by name, the compiler may elide the move; if it does not, it moves.
- `return std::move(local);` blocks that elision and gains nothing.
- When it grows, a `std::vector` carries its elements to a new block. It moves them only if the move constructor is `noexcept` (or there is no copy); otherwise it copies, so it can roll back if something throws.
- Mark move operations that do not throw as `noexcept`.
```

## elision.cpp

```cpp
#include <print>
#include <string>

struct Voucher {
    std::string city;
    Voucher(const std::string& c) : city(c) { std::println("built"); }
    Voucher(const Voucher& other) : city(other.city) { std::println("copied"); }
    Voucher(Voucher&& other) noexcept : city(other.city) { std::println("moved"); }
};

static Voucher issue() { return Voucher("porto"); }

int main() {
    Voucher voucher = issue();
    std::println("{}", voucher.city);
    return 0;
}
```

```output
built
porto
```

```notes
11 = "The object is built right in the caller's variable."
```

## growth.cpp

```cpp
#include <print>
#include <vector>

struct Plain {
    static inline int copies = 0;
    Plain() = default;
    Plain(const Plain&) { copies++; }
    Plain(Plain&&) {}
};

struct Firm {
    static inline int copies = 0;
    Firm() = default;
    Firm(const Firm&) { copies++; }
    Firm(Firm&&) noexcept {}
};

int main() {
    std::vector<Plain> plain;
    std::vector<Firm> firm;
    plain.reserve(2);
    firm.reserve(2);
    for (int i = 0; i < 3; i++) {
        plain.emplace_back();
        firm.emplace_back();
    }
    std::println("plain: {} copies", Plain::copies);
    std::println("firm: {} copies", Firm::copies);
    return 0;
}
```

```output
plain: 2 copies
firm: 0 copies
```

```notes
8 = "No `noexcept`: the vector prefers to copy when it reallocates."
```

## trap_labels.cpp

{{quiz:c4-trap-1}}

## incident_telemetry.log

{{quiz:c4-incident-1}}

# Forwarding with std::forward

- Template `T&&` forwards.
- `std::forward` preserves.
- Forward only once.

## idea.md

```md
# Forwarding with std::forward
- In a template, a `T&&` parameter with deduced `T` is a forwarding reference: it accepts lvalues and rvalues.
- Inside the function the parameter has a name, so it is an lvalue.
- `std::forward<T>(value)` turns it back into an rvalue only if the caller passed an rvalue.
- Use `std::move` when you know you are done with the object; `std::forward` when the caller decides.
```

## forwarding.cpp

```cpp
#include <print>
#include <string>
#include <utility>

static void store(const std::string&) { std::println("copied in"); }
static void store(std::string&&) { std::println("moved in"); }

template <typename T> static void relay(T&& value) { store(std::forward<T>(value)); }

int main() {
    std::string title = "map";
    relay(title);
    relay(std::string("letter"));
    return 0;
}
```

```output
copied in
moved in
```

```notes
8 = "`std::forward` restores the category the argument had."
```
