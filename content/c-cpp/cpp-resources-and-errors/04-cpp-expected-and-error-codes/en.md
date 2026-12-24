+++
title = "Expected and error codes"
npc = "Master Nuno Talvez"
hello = [
  "Not every failure deserves a jump. Some fit in the answer itself.",
  "Read the answer before you use it.",
]
after = "You opened each box before using what was inside. Keep that habit."

[techniques.cpp-check-before-reading]
name = "Check before reading"
desc = "Test an `optional` or an `expected` before `*`, or use a member that checks for you."

[techniques.cpp-expected-for-handled-failures]
name = "`std::expected` for handled failures"
desc = "Return the value or an error that says why, when the caller has to decide what to do."

[techniques.cpp-nodiscard-on-results]
name = "`[[nodiscard]]` on results"
desc = "Mark a result that must be read, so the compiler warns a caller who drops it."

+++

# Maybe a value

- `optional` holds a value or nothing.
- Test it before reading.
- `value_or` gives a fallback.

## idea.md

```md
# Maybe a value
- `std::optional<T>` from `<optional>` holds a `T` or nothing; return `std::nullopt` for nothing.
- `if (found)` or `found.has_value()` asks whether there is a value.
- `*found` reads it without asking: on an empty `optional` that is undefined behavior.
- `value()` asks first and throws `std::bad_optional_access` when empty.
- `value_or(x)` returns the value, or `x` when empty.
- See cppreference, "std::optional".
```

## nickname.cpp

```cpp
#include <optional>
#include <print>
#include <string>

static std::optional<std::string> nickname(const std::string& user) {
    if (user == "bruno") {
        return "bru";
    }
    return std::nullopt;
}

int main() {
    std::optional<std::string> found = nickname("bruno");
    if (found) {
        std::println("hi, {}", *found);
    }
    std::println("hi, {}", nickname("lia").value_or("stranger"));
    return 0;
}
```

```output
hi, bru
hi, stranger
```

```notes
15 = "Read only after the test."
```

## trap_seats.cpp

{{quiz:c1-trap-1}}

## incident_shop.log

{{quiz:c1-incident-1}}

# A value or a reason

- `expected` holds a value or an error.
- The error says why.
- The caller tests and decides.

## idea.md

```md
# A value or a reason
- `std::expected<T, E>` from `<expected>` (C++23) holds either a `T` or an error `E`.
- Return the value itself on success, and `std::unexpected(error)` on failure.
- `if (result)` asks which one it holds; `*result` is the value and `result.error()` the error.
- `result.value()` on an error throws `std::bad_expected_access`.
- An `enum class` as `E` lets the caller treat each cause its own way.
- See cppreference, "std::expected".
```

## withdraw.cpp

```cpp
#include <expected>
#include <print>

enum class Refusal { not_positive, no_funds };

static std::expected<int, Refusal> withdraw(int balance, int amount) {
    if (amount <= 0) {
        return std::unexpected(Refusal::not_positive);
    }
    if (amount > balance) {
        return std::unexpected(Refusal::no_funds);
    }
    return balance - amount;
}

int main() {
    for (int amount : {30, 500, 0}) {
        std::expected<int, Refusal> left = withdraw(100, amount);
        if (left) {
            std::println("left {}", *left);
        } else if (left.error() == Refusal::no_funds) {
            std::println("no funds for {}", amount);
        } else {
            std::println("bad amount {}", amount);
        }
    }
    return 0;
}
```

```output
left 70
no funds for 500
bad amount 0
```

```notes
20 = "The caller picks an action for each cause."
```

## incident_sms.log

{{quiz:c2-incident-1}}

# Chaining steps

- `and_then` runs the next step.
- `transform` changes the value.
- `or_else` handles the error.

## idea.md

```md
# Chaining steps
- `and_then(f)` calls `f` with the value; `f` returns another `expected`.
- `transform(f)` calls `f` with the value; `f` returns a plain value, which gets wrapped.
- `or_else(f)` calls `f` with the error; `f` returns an `expected`, so it can recover.
- When the side a step wants is not there, the step is skipped and the result passes through.
- `std::optional` has the same three, with `or_else` taking no argument.
```

## chain.cpp

```cpp
#include <expected>
#include <print>
#include <string>

using Text = std::expected<std::string, std::string>;

static Text not_blank(const std::string& name) {
    if (name.empty()) {
        return std::unexpected("blank name");
    }
    return name;
}

int main() {
    for (const std::string& name : {std::string("rosa"), std::string()}) {
        Text badge = not_blank(name)
                         .transform([](const std::string& n) { return "[" + n + "]"; })
                         .or_else([](const std::string& why) -> Text { return "[? " + why + "]"; });
        std::println("{}", *badge);
    }
    return 0;
}
```

```output
[rosa]
[? blank name]
```

```notes
18 = "Runs only for the blank name."
```

# Error codes and nodiscard

- `std::errc` names system errors.
- `error_code` carries one.
- `[[nodiscard]]` asks to be read.

## idea.md

```md
# Error codes and nodiscard
- `std::errc` from `<system_error>` names the familiar error numbers, such as `std::errc::no_such_file_or_directory`.
- A `std::error_code` holds a number and its category; it is `false` when there is no error, and `message()` gives the text.
- Many `std::filesystem` functions accept an `std::error_code&` and fill it instead of throwing.
- `std::from_chars` from `<charconv>` returns `ec`, equal to `std::errc{}` on success, and `ptr`, where it stopped. After at least one digit, it stops at the first character that does not fit, which is not an error; with no digit, `ec` is `std::errc::invalid_argument`.
- `[[nodiscard]]` before a declaration makes the compiler warn when the result is dropped.
```

## check_file.cpp

```cpp
#include <cstdint>
#include <filesystem>
#include <print>
#include <system_error>

[[nodiscard]] static std::error_code size_of(const char* path, std::uintmax_t& bytes) {
    std::error_code failed;
    bytes = std::filesystem::file_size(path, failed);
    return failed;
}

int main() {
    std::uintmax_t bytes = 0;
    std::error_code failed = size_of("missing.dat", bytes);
    if (failed) {
        std::println("{}", failed.message());
        std::println("{}", failed == std::errc::no_such_file_or_directory);
    }
    return 0;
}
```

```output
No such file or directory
true
```

## incident_limits.log

{{quiz:c4-incident-1}}

# Choosing per layer

- Exceptions can stay inside.
- A boundary answers with `expected`.
- C APIs use codes.

## idea.md

```md
# Choosing per layer
- A common split: exceptions inside a module, `std::expected` at its boundary, error codes where C code calls or is called.
- An exception must not cross into C code: a function called from C catches everything and returns a code.
- `std::stoi` from `<string>` reads the number at the start of the text and ignores the rest; it throws `std::invalid_argument` when the text does not start with a number, and `std::out_of_range` when the number does not fit an `int`.
- Pick one way per boundary and write it in the signature.
```

## boundary.cpp

```cpp
#include <expected>
#include <print>
#include <stdexcept>
#include <string>

static std::expected<int, std::string> read_age(const std::string& text) {
    try {
        return std::stoi(text);
    } catch (const std::exception&) {
        return std::unexpected("not an age: " + text);
    }
}

int main() {
    for (const char* text : {"41", "old"}) {
        std::expected<int, std::string> age = read_age(text);
        if (age) {
            std::println("{}", *age);
        } else {
            std::println("{}", age.error());
        }
    }
    return 0;
}
```

```output
41
not an age: old
```

```notes
9 = "Whatever `stoi` throws stops here."
```
