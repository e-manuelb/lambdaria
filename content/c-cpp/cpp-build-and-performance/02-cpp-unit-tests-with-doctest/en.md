+++
title = "Unit tests"
npc = "Master Iolanda Coador"
hello = [
  "Flour goes through my sieve before it goes into the bread. Code goes through a test.",
  "Sit down. We will find out what your sieve lets pass.",
]
after = "A fine sieve now. Run it every day, or it is just a ring on the wall."

[techniques.cpp-test-every-fixed-bug]
name = "A test for every bug fixed"
desc = "Before closing a bug, write a test that fails with the old code and passes with the fix."

[techniques.cpp-seam-for-clock-and-network]
name = "A seam instead of a real clock or network"
desc = "Let the code receive the time or the service from outside, so the test decides what it answers."
+++

# Test cases

- A test calls and compares.
- `CHECK(x)` passes when `x` is true. Otherwise it records a failure and goes on to the next line.
- `WARN` only reports: the test case still passes.
- A fixed bug earns a test.

## idea.md

```md
# Test cases
- `TEST_CASE("name") { ... }` is a named block of assertions.
- `DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN` makes doctest write `main` for you.
- `CHECK` records a failure and goes on to the next line.
- `REQUIRE` records it and leaves the test case: use it when the next lines make no sense without it.
- A bug that was fixed can come back. A test that fails with the old code tells you when it does.
- See the doctest documentation, "Assertion macros".
```

## price_test.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"

static int ticket_price(int age) { return age < 12 ? 5 : 10; }

TEST_CASE("children pay half") {
    CHECK(ticket_price(11) == 5);
    CHECK(ticket_price(12) == 10);
}
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
===============================================================================
[doctest] test cases: 1 | 1 passed | 0 failed | 0 skipped
[doctest] assertions: 2 | 2 passed | 0 failed |
[doctest] Status: SUCCESS!
```

```notes
8 = "Both sides of the limit are checked."
```

## checks_test.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"
#include <print>

TEST_CASE("the two kinds of assertion") {
    const int boxes = 3;
    CHECK(boxes == 4);
    std::println("still here after CHECK");
    REQUIRE(boxes == 5);
    std::println("still here after REQUIRE");
}
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
===============================================================================
checks_test.cpp:5:
TEST CASE:  the two kinds of assertion

checks_test.cpp:7: ERROR: CHECK( boxes == 4 ) is NOT correct!
  values: CHECK( 3 == 4 )

still here after CHECK
checks_test.cpp:9: FATAL ERROR: REQUIRE( boxes == 5 ) is NOT correct!
  values: REQUIRE( 3 == 5 )

===============================================================================
[doctest] test cases: 1 | 0 passed | 1 failed | 0 skipped
[doctest] assertions: 2 | 0 passed | 2 failed |
[doctest] Status: FAILURE!
```

```notes
7 = "Fails, and the test case goes on."
9 = "Fails, and nothing after it runs in this test case."
```

## incident_coupon.log

{{quiz:c1-incident-1}}

# Subcases and tables

- Subcases share a setup.
- A table holds many inputs.
- Say which row failed.

## idea.md

```md
# Subcases and tables
- A `SUBCASE` is a branch inside a test case.
- doctest runs the test case again from the top for each subcase, so each one starts from a fresh setup.
- `MESSAGE(x)` prints a value from inside a test.
- A table test keeps inputs and expected values in rows and checks them in one loop.
- `CAPTURE(x)` adds the value of `x` to the failure message.
- See the doctest documentation, "Test cases".
```

## subcases_test.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"
#include <print>

TEST_CASE("account") {
    std::println("open with 100");
    int balance = 100;
    SUBCASE("deposit") {
        balance += 50;
        CHECK(balance == 150);
    }
    SUBCASE("withdraw") {
        balance -= 30;
        CHECK(balance == 70);
    }
}
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
open with 100
open with 100
===============================================================================
[doctest] test cases: 1 | 1 passed | 0 failed | 0 skipped
[doctest] assertions: 2 | 2 passed | 0 failed |
[doctest] Status: SUCCESS!
```

```notes
6 = "Printed twice: once for each subcase."
```

## table_test.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"

static int late_fee(int days) { return days > 3 ? days * 2 : 0; }

TEST_CASE("late fee table") {
    struct Row {
        int days;
        int fee;
    };
    const Row rows[] = {{0, 0}, {3, 6}, {10, 20}};
    for (const Row& row : rows) {
        CAPTURE(row.days);
        CHECK(late_fee(row.days) == row.fee);
    }
}
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
===============================================================================
table_test.cpp:6:
TEST CASE:  late fee table

table_test.cpp:14: ERROR: CHECK( late_fee(row.days) == row.fee ) is NOT correct!
  values: CHECK( 0 == 6 )
  logged: row.days := 3

===============================================================================
[doctest] test cases: 1 | 0 passed | 1 failed | 0 skipped
[doctest] assertions: 3 | 2 passed | 1 failed |
[doctest] Status: FAILURE!
```

```notes
4 = "The table says 3 days already pay; this code starts on day 4."
13 = "Puts the failing row in the message."
```

# Seams and fakes

- Real time cannot be chosen.
- A seam lets the test choose.
- A fake answers as told.

## idea.md

```md
# Seams and fakes
- A test must give the same result on every run.
- The clock, the network and random numbers change between runs.
- A seam is a place where the caller can put something else: a parameter, or a small interface.
- A fake is a tiny implementation whose answers the test sets.
- The real clock or service is plugged in only by the production code.
- Compare the injectable clock in `crates/server/src/clock.rs`.
```

## hour_seam_test.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"

// The hour comes in as an argument; the caller reads the real clock.
static int toll_cents(int hour) { return hour < 6 || hour >= 22 ? 300 : 500; }

TEST_CASE("night toll starts at 22h") {
    CHECK(toll_cents(21) == 500);
    CHECK(toll_cents(22) == 300);
    CHECK(toll_cents(5) == 300);
}
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
===============================================================================
[doctest] test cases: 1 | 1 passed | 0 failed | 0 skipped
[doctest] assertions: 3 | 3 passed | 0 failed |
[doctest] Status: SUCCESS!
```

```notes
5 = "The function never asks what time it is."
```

## fake_rates_test.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"
#include <optional>

struct RateSource {
    virtual ~RateSource() = default;
    virtual std::optional<int> cents_per_dollar() const = 0;
};

struct FakeRates : RateSource {
    std::optional<int> answer;
    std::optional<int> cents_per_dollar() const override { return answer; }
};

static int to_cents(int dollars, const RateSource& source) {
    return dollars * source.cents_per_dollar().value_or(0);
}

TEST_CASE("conversion with a fake rate source") {
    FakeRates rates;
    rates.answer = 525;
    CHECK(to_cents(2, rates) == 1050);
    rates.answer = std::nullopt;
    CHECK(to_cents(2, rates) == 0);
}
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
===============================================================================
[doctest] test cases: 1 | 1 passed | 0 failed | 0 skipped
[doctest] assertions: 2 | 2 passed | 0 failed |
[doctest] Status: SUCCESS!
```

```notes
10 = "Stands in for a service on the network."
24 = "The failure path is as easy to test as the success."
```

## trap_coupon.cpp

{{quiz:c3-trap-1}}

## incident_flaky.log

{{quiz:c3-incident-1}}

# Tests and sanitizers

- Green is not the same as safe.
- Sanitizers watch each access.
- Run the tests under them.

## idea.md

```md
# Tests and sanitizers
- A passing test says only that each assertion held.
- A wrong memory access that does not change an asserted value goes unseen.
- AddressSanitizer stops the run at the bad access; UndefinedBehaviorSanitizer reports operations such as signed overflow.
- Build the tests with `-fsanitize=address,undefined` and run them in CI.
- See the Clang documentation, "AddressSanitizer".
```

## copy_test.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"
#include <cstring>
#include <string_view>

static char* copy_of(const char* name) {
    char* copy = new char[std::strlen(name)];
    std::strcpy(copy, name);
    return copy;
}

TEST_CASE("the copy has the same text") {
    char* copy = copy_of("rosa");
    CHECK(std::string_view(copy) == "rosa");
    delete[] copy;
}
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
===============================================================================
[doctest] test cases: 1 | 1 passed | 0 failed | 0 skipped
[doctest] assertions: 1 | 1 passed | 0 failed |
[doctest] Status: SUCCESS!
```

```notes
7 = "No room for the end mark. Built with `-O2`, the test still passes."
```

## copy_test_asan.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"
#include <cstring>
#include <string_view>

static char* copy_of(const char* name) {
    char* copy = new char[std::strlen(name)];
    std::strcpy(copy, name);
    return copy;
}

TEST_CASE("the copy has the same text") {
    char* copy = copy_of("rosa");
    CHECK(std::string_view(copy) == "rosa");
    delete[] copy;
}
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
=================================================================
==N==ERROR: AddressSanitizer: heap-buffer-overflow on address 0x0 at pc 0x0 bp 0x0 sp 0x0
WRITE of size 5 at 0x0 thread T0
    #0 0x0 in strcpy /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_interceptors.cpp:642:5
    #1 0x0 in copy_of(char const*) copy_test_asan.cpp:8:5
    #2 0x0 in DOCTEST_ANON_FUNC_12() copy_test_asan.cpp:13:18
    ...

0x0 is located 0 bytes after 4-byte region [0x0,0x0)
allocated by thread T0 here:
    #0 0x0 in operator new[](unsigned long) /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_new_delete.cpp:111:37
    #1 0x0 in copy_of(char const*) copy_test_asan.cpp:7:18
    #2 0x0 in DOCTEST_ANON_FUNC_12() copy_test_asan.cpp:13:18
    ...

SUMMARY: AddressSanitizer: heap-buffer-overflow copy_test_asan.cpp:8:5 in copy_of(char const*)
```

```notes
8 = "Same test, built with sanitizers: the write past the end is reported."
```

## incident_import.log

{{quiz:c4-incident-1}}

# Extra: CTest and CI

- The process reports the result.
- CTest runs the test programs.
- CI runs CTest.

## idea.md

```md
# Extra: CTest and CI
- A doctest program returns 0 when everything passed, and another code when something failed.
- `add_test` registers a command; CTest runs each one and judges it by how the process ends.
- A CI job builds the project and runs `ctest --output-on-failure` on every push.
- With your own `main`, a `doctest::Context` can choose which test cases run.
- See the CMake manual, "ctest(1)".
```

## tests.cmake

```text
enable_testing()
add_executable(tests tests.cpp)
add_test(NAME unit COMMAND tests)
# in the CI job, after the build
# ctest --output-on-failure
```

```notes
3 = "The name is what CTest prints; the command is the program."
```

## filter_test.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT
#include "doctest.h"
#include <print>

TEST_CASE("unit: one plus one") { CHECK(1 + 1 == 2); }

TEST_CASE("slow: whole catalog") { CHECK(1000 * 1000 == 1000000); }

int main() {
    doctest::Context context;
    context.setOption("test-case", "unit*");
    const int result = context.run();
    std::println("exit code {}", result);
    return result;
}
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
===============================================================================
[doctest] test cases: 1 | 1 passed | 0 failed | 1 skipped
[doctest] assertions: 1 | 1 passed | 0 failed |
[doctest] Status: SUCCESS!
exit code 0
```

```notes
11 = "Only the test cases whose name starts with `unit` run."
```
