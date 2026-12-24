+++
title = "Exceptions and safety"
npc = "Master Lia Rede"
hello = [
  "Some failures jump. You had better know where they land.",
  "On the way down, everything you own must still be put away.",
]
after = "You fell, and the floor was clean. That is how a safe landing looks."

[techniques.cpp-catch-by-const-reference]
name = "Catch by `const` reference"
desc = "Write handlers as `catch (const T&)`, so the handler sees the very object that was thrown."

[techniques.cpp-destructors-never-throw]
name = "Destructors never throw"
desc = "Handle inside the destructor whatever may fail there; offer a member such as `close()` to who wants to know."

[techniques.cpp-build-then-swap]
name = "Build aside, then swap"
desc = "Do every step that may throw on new data, and change the object only with steps that cannot throw."

+++

# Throw and catch

- `throw` jumps to a handler.
- A matching `catch` receives it.
- Locals are destroyed on the way.

## idea.md

```md
# Throw and catch
- `throw` raises an object, usually one of the standard exception types such as `std::invalid_argument`.
- `try { ... } catch (const T& name) { ... }` handles what is thrown inside the block, directly or in the functions it calls.
- On the way to the handler the stack unwinds: every local of the scopes being left is destroyed.
- The rest of the `try` block is skipped, and after the handler the program goes on below it.
- `throw;` inside a handler passes the same exception on to an outer one.
- If no handler exists, `std::terminate` ends the program, and destructors may not run.
```

## unwind.cpp

```cpp
#include <print>
#include <stdexcept>

struct Lamp {
    const char* name;
    ~Lamp() { std::println("off: {}", name); }
};

static int share(int total, int people) {
    Lamp hall{"hall"};
    if (people == 0) {
        throw std::invalid_argument("nobody to share with");
    }
    return total / people;
}

int main() {
    try {
        Lamp door{"door"};
        std::println("{}", share(10, 2));
        std::println("{}", share(10, 0));
        std::println("not reached");
    } catch (const std::invalid_argument& error) {
        std::println("caught: {}", error.what());
    }
    std::println("still running");
    return 0;
}
```

```output
off: hall
5
off: hall
off: door
caught: nobody to share with
still running
```

```notes
23 = "By now both lamps are already off."
```

# The exception family

- `std::exception` is the base.
- `what()` gives the message.
- Handlers are tried in order.

## idea.md

```md
# The exception family
- The standard types derive from `std::exception`, and `what()` returns the message.
- `<stdexcept>` has `std::runtime_error`, with `std::overflow_error` under it, and `std::logic_error`, with `std::invalid_argument` and `std::out_of_range` under it.
- Your own type derives from one of them and hands the message to the base constructor.
- Handlers are tried in the order written, and the first that matches wins.
- A handler for a base type also matches every type derived from it.
- See C++ Core Guidelines, `E.15`.
```

## stock.cpp

```cpp
#include <print>
#include <stdexcept>

class OutOfStock : public std::runtime_error {
  public:
    explicit OutOfStock(int missing) : std::runtime_error("out of stock"), missing_(missing) {}
    int missing() const { return missing_; }

  private:
    int missing_;
};

static void order(int asked) {
    try {
        if (asked <= 0) {
            throw std::invalid_argument("bad amount");
        }
        if (asked > 3) {
            throw OutOfStock(asked - 3);
        }
        std::println("sent {}", asked);
    } catch (const OutOfStock& error) {
        std::println("{}: {} short", error.what(), error.missing());
    } catch (const std::exception& error) {
        std::println("refused: {}", error.what());
    }
}

int main() {
    order(2);
    order(5);
    order(0);
    return 0;
}
```

```output
sent 2
out of stock: 2 short
refused: bad amount
```

```notes
22 = "The specific handler comes first."
```

## trap_ticket.cpp

{{quiz:c2-trap-1}}

## incident_payments.log

{{quiz:c2-incident-1}}

# noexcept

- `noexcept` is a promise.
- Breaking it ends the program.
- Destructors make it by default.

## idea.md

```md
# noexcept
- `noexcept` after the parameter list promises that no exception leaves the function.
- If one tries to, `std::terminate` is called: a `catch` further out is never reached.
- The expression `noexcept(f())` is `true` when the declaration makes that promise; it does not run `f` or read its body.
- A destructor is `noexcept` unless declared otherwise.
- `catch (...)` matches any exception.
```

## promise.cpp

```cpp
#include <cstdio>
#include <cstdlib>
#include <exception>
#include <print>
#include <stdexcept>

static void write_out() { throw std::runtime_error("disk gone"); }
static void save() noexcept { write_out(); }

static void last_words() {
    std::println("terminate called");
    std::fflush(stdout);
    std::_Exit(0);
}

int main() {
    std::set_terminate(last_words);
    try {
        save();
    } catch (const std::exception&) {
        std::println("caught");
    }
    return 0;
}
```

```output
terminate called
```

```notes
19 = "The handler is there, and it never gets the exception."
```

## incident_report.log

{{quiz:c3-incident-1}}

# Exception safety

- Basic: nothing leaks.
- Strong: all or nothing.
- Nothrow: cannot fail.

## idea.md

```md
# Exception safety
- The basic guarantee: after a failure nothing leaks and the object is still usable, but it may have changed.
- The strong guarantee: the operation either happens completely or leaves everything as it was.
- The nothrow guarantee: the operation never throws, like the `swap` of two vectors with the default allocator.
- One way to the strong guarantee: build the new state in a local, then `swap` it in as the last step.
- See C++ Core Guidelines, `E.12`.
```

## roster.cpp

```cpp
#include <print>
#include <stdexcept>
#include <string>
#include <vector>

class Roster {
  public:
    void add_all(const std::vector<std::string>& more) {
        std::vector<std::string> next = names_;
        for (const std::string& name : more) {
            if (name.empty()) {
                throw std::invalid_argument("empty name");
            }
            next.push_back(name);
        }
        names_.swap(next);
    }
    std::size_t size() const { return names_.size(); }

  private:
    std::vector<std::string> names_;
};

int main() {
    Roster roster;
    roster.add_all({"ana", "bia"});
    try {
        roster.add_all({"caio", ""});
    } catch (const std::invalid_argument& error) {
        std::println("refused: {}", error.what());
    }
    std::println("{} names", roster.size());
    return 0;
}
```

```output
refused: empty name
2 names
```

```notes
16 = "Reached only when every name was accepted."
```

## incident_trade.log

{{quiz:c4-incident-1}}

# Without exceptions

- Some codebases turn them off.
- `throw` no longer compiles.
- Failures become return values.

## idea.md

```md
# Without exceptions
- `-fno-exceptions` turns exceptions off; `throw`, `try` and `catch` in your own code become compile errors.
- Some codebases build this way, for size or by policy, and report every failure through return values.
- The usual Linux toolchains unwind with tables: a `try` through which nothing is thrown costs almost no run time, the tables make the binary larger, and a real `throw` is far slower than a `return`.
- A constructor cannot return a value, so such code often uses a factory function that returns success or failure.
- Exceptions are meant for failures that are rare; a failure that is part of normal work fits a return value, the next master's subject.
```

## no_throw.cpp

```cpp
#include <stdexcept>

static int half(int value) {
    if (value % 2 != 0) {
        throw std::invalid_argument("odd");
    }
    return value / 2;
}

int main() { return half(4) == 2 ? 0 : 1; }
```

```output
no_throw.cpp:5:9: error: cannot use 'throw' with exceptions disabled
    5 |         throw std::invalid_argument("odd");
      |         ^
1 error generated.
```
