+++
title = "JSON and untrusted input"
npc = "Master Iara Crivo"
hello = [
  "Everything that reaches my sieve was written by a stranger.",
  "Some strangers are careless. Some are clever. I treat them the same.",
]
after = "Parse, check, then trust: in that order, and never one for the other."

[techniques.cpp-validate-after-parsing]
name = "Validate after parsing"
desc = "Text that parses may still be wrong: check presence, type and range before using a value."

[techniques.cpp-check-a-length-field]
name = "Check a length field before trusting it"
desc = "Compare a declared length with the bytes you have and with a maximum, before reading or allocating."

[techniques.cpp-answer-400-to-bad-json]
name = "Bad JSON gets a 400"
desc = "Catch the parse error, or ask for no exception, and tell the client that the mistake is in its request."

+++

# Reading and writing JSON

- `parse` turns text into a tree.
- `at` reads a field.
- `dump` turns it back into text.

## idea.md

```md
# Reading and writing JSON
- nlohmann/json is a single header, `json.hpp`, and its type is `nlohmann::json`. This island uses version 3.12.
- `json::parse(text)` builds a value that may be an object, an array, a string, a number, a boolean or null.
- `at("code")` reads a field and throws if it is not there; `value("note", "none")` gives a default instead.
- `contains("code")` asks whether a field is there.
- `get<T>()` converts a value to a C++ type.
- `dump()` serializes; object keys come out in alphabetical order.
- See it in Lambdaria: compare the serde types in `crates/shared/src/protocol.rs`.
- See the nlohmann/json documentation, "Parsing and exceptions" and "Arbitrary types conversions".
```

## read_parcel.cpp

```cpp
#include "json.hpp"
#include <print>
#include <string>

using json = nlohmann::json;

int main() {
    const std::string text = R"({"code":"A7","weight":3,"tags":["glass","urgent"]})";
    json parcel = json::parse(text);

    const std::string code = parcel.at("code").get<std::string>();
    const int weight = parcel.at("weight").get<int>();
    const std::string note = parcel.value("note", "none");
    std::println("{} weighs {} kg, note: {}", code, weight, note);

    for (const auto& tag : parcel.at("tags")) {
        std::println("tag {}", tag.get<std::string>());
    }

    parcel["paid"] = true;
    parcel.erase("tags");
    std::println("{}", parcel.dump());
    return 0;
}
```

```output
A7 weighs 3 kg, note: none
tag glass
tag urgent
{"code":"A7","paid":true,"weight":3}
```

# When the text is wrong

- Parsing can fail.
- A bad body is the client's fault.
- Errors have ids.

## idea.md

```md
# When the text is wrong
- By default `parse` throws `json::parse_error`, with an `id` and the `byte` where it stopped.
- `parse(text, nullptr, false)` does not throw: it returns a value for which `is_discarded()` is true.
- `json::accept(text)` only answers whether the text is valid JSON.
- A wrong type throws `type_error`, and a missing key read with `at` throws `out_of_range`.
- In a server, a body that does not parse is answered with 400, not left to become a 500.
```

## three_ways.cpp

```cpp
#include "json.hpp"
#include <print>
#include <string>

using json = nlohmann::json;

void try_parse(const std::string& text) {
    try {
        const json data = json::parse(text);
        std::println("parsed: {}", data.dump());
    } catch (const json::parse_error& error) {
        std::println("parse_error {} at byte {}", error.id, error.byte);
    }
}

int main() {
    const std::string broken = R"({"seats": 2,})";
    try_parse(R"({"seats": 2})");
    try_parse(broken);

    const json quiet = json::parse(broken, nullptr, false);
    std::println("discarded: {}", quiet.is_discarded());
    std::println("accept: {}", json::accept(broken));

    const json data = json::parse(R"({"seats": "two"})");
    try {
        std::println("{}", data.at("seats").get<int>());
    } catch (const json::type_error& error) {
        std::println("type_error {}", error.id);
    }
    try {
        std::println("{}", data.at("row").get<int>());
    } catch (const json::out_of_range& error) {
        std::println("out_of_range {}", error.id);
    }
    return 0;
}
```

```output
parsed: {"seats":2}
parse_error 101 at byte 13
discarded: true
accept: false
type_error 302
out_of_range 403
```

## incident_errors.log

{{quiz:c2-incident-1}}

# Types and validation

- `from_json` fills your struct.
- Parsed is not the same as valid.
- Check before you use.

## idea.md

```md
# Types and validation
- Define `from_json` and `to_json` next to your struct, and the library converts with `get<Transfer>()` or assignment.
- A conversion checks little: a number with a fraction becomes an `int` by cutting it off, and an integer too big for `int` loses its high bits. A floating-point number outside the range of `int` is undefined behavior.
- After parsing, check that each field is there, has the right type and is in the allowed range.
- `contains`, `is_null`, `is_string`, `is_number` and `is_number_integer` answer those questions without throwing.
- `operator[]` on a key that is missing creates a null in a value you can change; on a `const` value it is a mistake that `at` would have reported.
```

## typed_transfer.cpp

```cpp
#include "json.hpp"
#include <print>
#include <string>

using json = nlohmann::json;

struct Transfer {
    std::string to;
    int cents;
};

void from_json(const json& data, Transfer& transfer) {
    data.at("to").get_to(transfer.to);
    data.at("cents").get_to(transfer.cents);
}

void to_json(json& data, const Transfer& transfer) {
    data = json{{"to", transfer.to}, {"cents", transfer.cents}};
}

bool is_valid(const json& data) {
    if (!data.is_object() || !data.contains("to") || !data.contains("cents")) {
        return false;
    }
    if (!data.at("to").is_string() || !data.at("cents").is_number_integer()) {
        return false;
    }
    const auto cents = data.at("cents").get<long long>();
    return cents > 0 && cents <= 1'000'000;
}

int main() {
    const char* samples[] = {
        R"({"to":"ana","cents":250})",
        R"({"to":"ana","cents":2.9})",
        R"({"to":"ana","cents":-500})",
    };
    for (const char* text : samples) {
        const json data = json::parse(text);
        const Transfer transfer = data.get<Transfer>();
        const json back = transfer;
        std::println("converted {} valid {}", back.dump(), is_valid(data));
    }
    return 0;
}
```

```output
converted {"cents":250,"to":"ana"} valid true
converted {"cents":2,"to":"ana"} valid false
converted {"cents":-500,"to":"ana"} valid false
```

## trap_billing.cpp

{{quiz:c3-trap-1}}

# Binary messages

- A header says how long.
- The header may lie.
- Check, then copy.

## idea.md

```md
# Binary messages
- A common format puts the length first and the body after it. Here, two bytes, the higher one first.
- The length comes from the other side: it can be larger than what arrived, or huge on purpose.
- Before copying, check that the header is complete, that the length fits in the bytes you have and that it is below your maximum.
- Write the check as `length > size - 2`, after `size >= 2`: a sum such as `2 + length` can overflow.
- The SEI CERT C rule INT04-C says the same: limit integers that come from outside.
```

## unchecked_frame.cpp

```cpp
#include <cstddef>
#include <cstdio>
#include <cstring>
#include <print>
#include <string>
#include <vector>

std::string read_frame(const std::vector<unsigned char>& frame) {
    const std::size_t length = (std::size_t{frame[0]} << 8) | frame[1];
    std::string body(length, '\0');
    std::memcpy(body.data(), frame.data() + 2, length);
    return body;
}

int main() {
    const std::vector<unsigned char> honest{0, 2, 'o', 'k'};
    std::println("{}", read_frame(honest));
    std::fflush(stdout);
    const std::vector<unsigned char> lying{0, 90, 'o', 'k'};
    std::println("{}", read_frame(lying));
    return 0;
}
```

```output
ok
=================================================================
==N==ERROR: AddressSanitizer: heap-buffer-overflow on address 0x0 at pc 0x0 bp 0x0 sp 0x0
READ of size 90 at 0x0 thread T0
    #0 0x0 in __asan_memcpy /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_interceptors_memintrinsics.cpp:65:3
    #1 0x0 in read_frame(std::__1::vector<unsigned char, std::__1::allocator<unsigned char>> const&) unchecked_frame.cpp:11:5
    #2 0x0 in main unchecked_frame.cpp:20:24
    ...

0x0 is located 0 bytes after 4-byte region [0x0,0x0)
allocated by thread T0 here:
    ...
    #8 0x0 in std::__1::vector<unsigned char, std::__1::allocator<unsigned char>>::vector[abi:nqe230108](std::initializer_list<unsigned char>) $LLVM/bin/../include/c++/v1/__vector/vector.h:276:5
    #9 0x0 in main unchecked_frame.cpp:19:38
    ...

SUMMARY: AddressSanitizer: heap-buffer-overflow unchecked_frame.cpp:11:5 in read_frame(std::__1::vector<unsigned char, std::__1::allocator<unsigned char>> const&)
```

## checked_frame.cpp

```cpp
#include <cstddef>
#include <optional>
#include <print>
#include <string>
#include <vector>

constexpr std::size_t max_body = 4096;

std::optional<std::string> read_frame(const std::vector<unsigned char>& frame) {
    if (frame.size() < 2) {
        return std::nullopt;
    }
    const std::size_t length = (std::size_t{frame[0]} << 8) | frame[1];
    if (length > max_body || length > frame.size() - 2) {
        return std::nullopt;
    }
    const auto first = frame.begin() + 2;
    return std::string(first, first + static_cast<std::ptrdiff_t>(length));
}

int main() {
    const std::vector<std::vector<unsigned char>> frames{
        {0, 2, 'o', 'k'}, {0, 90, 'o', 'k'}, {255, 255}, {0}};
    for (const auto& frame : frames) {
        const auto body = read_frame(frame);
        std::println("{} bytes: {}", frame.size(), body ? *body : "refused");
    }
    return 0;
}
```

```output
4 bytes: ok
4 bytes: refused
2 bytes: refused
1 bytes: refused
```

```notes
7 = "A maximum of our own, whatever the header says."
```

## incident_frame.log

{{quiz:c4-incident-1}}

# Limits on size and depth

- Small input, deep tree.
- Refuse before parsing.
- A callback sees the depth.

## idea.md

```md
# Limits on size and depth
- A short text can describe thousands of nested arrays, and every value parsed takes memory.
- Refuse a body by its size before parsing it.
- `parse` accepts a callback that receives the current depth at each step; throwing from it stops the work.
- Never reserve memory from a number that the client declared: use what really arrived.
```

## depth_limit.cpp

```cpp
#include "json.hpp"
#include <cstddef>
#include <print>
#include <stdexcept>
#include <string>

using json = nlohmann::json;

constexpr std::size_t max_bytes = 1024;
constexpr int max_depth = 8;

const char* check(const std::string& text) {
    if (text.size() > max_bytes) {
        return "too large";
    }
    const auto guard = [](int depth, json::parse_event_t, json&) {
        if (depth > max_depth) {
            throw std::length_error("too deep");
        }
        return true;
    };
    try {
        return json::parse(text, guard, false).is_discarded() ? "not JSON" : "accepted";
    } catch (const std::length_error&) {
        return "too deep";
    }
}

int main() {
    const std::string nested = std::string(40, '[') + std::string(40, ']');
    const std::string huge = '"' + std::string(5000, 'x') + '"';
    for (const std::string& text : {std::string("[[1]]"), nested, huge, std::string("[1")}) {
        std::println("{} bytes: {}", text.size(), check(text));
    }
    return 0;
}
```

```output
5 bytes: accepted
80 bytes: too deep
5002 bytes: too large
2 bytes: not JSON
```

## incident_booking.log

{{quiz:c5-incident-1}}
