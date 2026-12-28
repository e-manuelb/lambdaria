+++
title = "Sanitizers and static analysis"
npc = "Master Raimundo Lente"
hello = [
  "Everyone says their bread came out fine. I cut it open and look inside.",
  "No program is clean until somebody has looked. Today we look four ways.",
]
after = "Keep the glass handy. What you did not check, you only hoped."

[techniques.cpp-sanitizer-builds-in-ci]
name = "Sanitizer builds in CI"
desc = "Build the tests with sanitizers in the pipeline and run them there, so a bad access stops the merge."

[techniques.cpp-valgrind-when-sanitizers-cannot-run]
name = "Valgrind when sanitizers cannot run"
desc = "When you cannot rebuild the code with instrumentation, run the finished program under Memcheck."

[techniques.cpp-curated-clang-tidy-checks]
name = "clang-tidy with a curated check list"
desc = "Choose the checks the team will act on, and make their findings fail the build."
+++

# The sanitizer matrix

- A sanitizer is added when compiling.
- Each one watches for one family of errors.
- Some cannot share a build.

## idea.md

```md
# The sanitizer matrix
- A sanitizer is a check the compiler builds into the program. It reports only on code that actually runs.
- AddressSanitizer (ASan): bad memory accesses. UndefinedBehaviorSanitizer (UBSan): many undefined operations.
- ThreadSanitizer (TSan): data races. MemorySanitizer (MSan): use of uninitialised memory.
- In Clang, ASan and UBSan share one build. TSan and MSan cannot be combined with ASan, nor with each other.
- MSan needs all the code instrumented, the C++ library included.
- See the Clang documentation, "AddressSanitizer" and "ThreadSanitizer".
```

```panel
kind = "table"
title = "What goes with what"
header = ["Sanitizer", "Flag", "With ASan?"]
rows = [
  ["UndefinedBehaviorSanitizer", "-fsanitize=undefined", "yes"],
  ["ThreadSanitizer", "-fsanitize=thread", "no"],
  ["MemorySanitizer", "-fsanitize=memory", "no"],
]
```

## expired_note.cpp

```cpp
int main() {
    const int* note = nullptr;
    {
        int today = 12;
        note = &today;
    }
    return *note;
}
```

```output
=================================================================
==N==ERROR: AddressSanitizer: stack-use-after-scope on address 0x0 at pc 0x0 bp 0x0 sp 0x0
READ of size 4 at 0x0 thread T0
    #0 0x0 in main expired_note.cpp:7:12
    ...

Address 0x0 is located in stack of thread T0 at offset 32 in frame
    #0 0x0 in main expired_note.cpp:1

  This frame has 1 object(s):
    [32, 36) 'today' (line 4) <== Memory access at offset 32 is inside this variable
HINT: this may be a false positive if your program uses some custom stack unwind mechanism, swapcontext or vfork
      (longjmp and C++ exceptions *are* supported)
SUMMARY: AddressSanitizer: stack-use-after-scope expired_note.cpp:7:12 in main
```

```notes
7 = "The variable's block is closed; its address outlived it."
```

## bad_flag.cpp

```cpp
#include <cstring>
#include <print>

int main() {
    const unsigned char from_file = 2;
    bool paid = false;
    std::memcpy(&paid, &from_file, 1);
    if (paid) {
        std::println("paid");
    }
    return 0;
}
```

```output
bad_flag.cpp:8:9: runtime error: load of value 2, which is not a valid value for type 'bool'
SUMMARY: UndefinedBehaviorSanitizer: undefined-behavior bad_flag.cpp:8:9 
```

```notes
8 = "A `bool` holds 0 or 1; the byte copied here is 2."
```

# Valgrind

- Memcheck needs no rebuild.
- It watches the finished program.
- It is slow.

## idea.md

```md
# Valgrind
- Valgrind runs a normal binary on a simulated processor. Its default tool is Memcheck.
- Memcheck reports invalid accesses, uses of uninitialised values and leaks.
- Build with `-g` to get line numbers.
- The program runs many times slower, so keep the input small.
- Do not run it on a binary already built with ASan.
- See the Valgrind documentation, "Memcheck".
```

## new_seat.cpp

```cpp
#include <print>

struct Seat {
    int row = 0;
    int price;
};

int main() {
    Seat* seat = new Seat;
    if (seat->price > 100) {
        std::println("expensive");
    } else {
        std::println("cheap");
    }
    delete seat;
    return 0;
}
```

```output
==N== Conditional jump or move depends on uninitialised value(s)
==N==    at 0x0: main (new_seat.cpp:10)
==N== 
cheap
==N== 
==N== HEAP SUMMARY:
==N==     in use at exit: 0 bytes in 0 blocks
==N==   total heap usage: 2 allocs, 2 frees, 4,104 bytes allocated
==N== 
==N== All heap blocks were freed -- no leaks are possible
==N== 
==N== Use --track-origins=yes to see where uninitialised values come from
==N== For lists of detected and suppressed errors, rerun with: -s
==N== ERROR SUMMARY: 1 errors from 1 contexts (suppressed: 0 from 0)
```

```notes
10 = "Nobody ever set `price`. ASan and UBSan run this program without a word."
```

## incident_codec.log

{{quiz:c2-incident-1}}

# clang-tidy and -Werror

- clang-tidy reads the source.
- You choose its checks.
- A warning that fails gets fixed.

## idea.md

```md
# clang-tidy and -Werror
- clang-tidy analyses source code without running it, using the same compile flags as the build.
- `--checks=-*,name` starts from nothing and turns on what you name. A `.clang-tidy` file keeps the list.
- `--warnings-as-errors=<checks>` makes the findings of those checks errors.
- `-Werror` does that for compiler warnings.
- A short list the team acts on beats every check switched on.
- Compare `.github/workflows/ci.yml`, where clippy runs with `-D warnings`.
- See the clang-tidy documentation, "Clang-Tidy".
```

## average.cpp

```cpp
double average(int total, int count) {
    const double result = total / count;
    return result;
}

int main() { return average(7, 2) > 3.0 ? 0 : 1; }
```

```output
1 warning generated.
average.cpp:2:27: warning: result of integer division used in a floating point context; possible loss of precision [bugprone-integer-division]
    2 |     const double result = total / count;
      |                           ^
```

```notes
2 = "Seven by two gives 3 here, and only then becomes a `double`."
```

## assign_in_if.cpp

```cpp
int main() {
    int status = 0;
    if (status = 3) {
        return status;
    }
    return 0;
}
```

```output
assign_in_if.cpp:3:16: error: using the result of an assignment as a condition without parentheses [-Werror,-Wparentheses]
    3 |     if (status = 3) {
      |         ~~~~~~~^~~
assign_in_if.cpp:3:16: note: place parentheses around the assignment to silence this warning
    3 |     if (status = 3) {
      |                ^  
      |         (         )
assign_in_if.cpp:3:16: note: use '==' to turn this assignment into an equality comparison
    3 |     if (status = 3) {
      |                ^
      |                ==
1 error generated.
```

```notes
3 = "A warning by default; with `-Werror` there is no program."
```

## incident_ignored.log

{{quiz:c3-incident-1}}

# Fuzzing with libFuzzer

- A fuzzer invents inputs.
- It learns from the code it reaches.
- A finding becomes a test.

## idea.md

```md
# Fuzzing with libFuzzer
- libFuzzer calls your function `LLVMFuzzerTestOneInput` again and again with new bytes.
- It keeps the inputs that reach new code and changes them further.
- Build with `-fsanitize=fuzzer,address`: the fuzzer provides `main`, ASan notices bad accesses.
- It stops at a crash or a sanitizer report and saves the input to a file.
- Run the binary with that file to repeat the failure.
- See the LLVM documentation, "libFuzzer".
```

## fuzz_initials.cpp

```text
#include <cstddef>
#include <cstdint>
#include <string>
#include <string_view>

// From the program under test.
std::string initials(std::string_view name);

extern "C" int LLVMFuzzerTestOneInput(const std::uint8_t* data, std::size_t size) {
    initials({reinterpret_cast<const char*>(data), size});
    return 0;
}
```

```notes
9 = "The fuzzer calls this once per input. It links against `initials` from `initials.cpp`, built without that `main`."
```

## initials.cpp

```cpp
#include <print>
#include <string>
#include <string_view>

std::string initials(std::string_view name) {
    std::string result{name.substr(0, 1)};
    for (std::size_t i = 0; i < name.size(); ++i) {
        if (name[i] == ' ') {
            result += name[i + 1];
        }
    }
    return result;
}

int main() {
    // The input the fuzzer saved: a name that ends in a space.
    const char* saved = new char[4]{'a', 'n', 'a', ' '};
    std::println("{}", initials({saved, 4}));
    delete[] saved;
    return 0;
}
```

```output
=================================================================
==N==ERROR: AddressSanitizer: heap-buffer-overflow on address 0x0 at pc 0x0 bp 0x0 sp 0x0
READ of size 1 at 0x0 thread T0
    #0 0x0 in initials(std::__1::basic_string_view<char, std::__1::char_traits<char>>) initials.cpp:9:23
    #1 0x0 in main initials.cpp:18:24
    ...

0x0 is located 0 bytes after 4-byte region [0x0,0x0)
allocated by thread T0 here:
    #0 0x0 in operator new[](unsigned long) /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_new_delete.cpp:111:37
    #1 0x0 in main initials.cpp:17:25
    ...

SUMMARY: AddressSanitizer: heap-buffer-overflow initials.cpp:9:23 in initials(std::__1::basic_string_view<char, std::__1::char_traits<char>>)
```

```notes
9 = "After the last space there is no next letter."
```

## incident_fuzz.log

{{quiz:c4-incident-1}}

# Extra: a CI matrix

- One job cannot do everything.
- Each job has its own flags.
- Each job runs the tests.

## idea.md

```md
# Extra: a CI matrix
- A matrix runs the same steps once for each set of options.
- A common pair: a debug build with ASan and UBSan, and a release build with hardening.
- Code guarded by macros differs from job to job: a job checks only what its flags compile.
- TSan, when the program has threads, is one more entry.
- A job that fails must block the merge.
- See the GitHub Actions documentation, "Running variations of jobs in a workflow".
```

## ci.yml

```yaml
jobs:
  test:
    runs-on: ubuntu-latest
    strategy:
      matrix:
        flags:
          - "-g -fsanitize=address,undefined -fno-sanitize-recover=all"
          - "-O2 -D_GLIBCXX_ASSERTIONS"
    steps:
      - uses: actions/checkout@v4
      - run: cmake -S . -B build -DCMAKE_CXX_FLAGS="${{ matrix.flags }}"
      - run: cmake --build build
      - run: ctest --test-dir build --output-on-failure
```

```notes
7 = "The first job looks for bad memory use."
8 = "The second is optimized, with the library assertions on."
```

## which_build.cpp

```cpp
#include <print>

int main() {
#if __has_feature(address_sanitizer)
    std::println("ASAN: yes");
#else
    std::println("ASAN: no");
#endif
#ifdef __OPTIMIZE__
    std::println("OPTIMIZED: yes");
#else
    std::println("OPTIMIZED: no");
#endif
    return 0;
}
```

```output
ASAN: yes
OPTIMIZED: no
```

```notes
4 = "Clang's way to ask whether ASan is in this build."
9 = "Defined when the compiler optimizes."
```

## trap_pipeline.sh

{{quiz:c1-trap-1}}
