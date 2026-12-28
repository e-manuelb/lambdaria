+++
title = "Builds, linking and CMake"
npc = "Master Benício Argamassa"
hello = [
  "Every brick here was baked alone. Somebody still has to join them into a wall.",
  "Come see what the mortar does, and what it lets pass without a word.",
]
after = "The wall stands. Now you know which brick to blame when it does not."

[techniques.cpp-one-definition-per-symbol]
name = "One definition per symbol"
desc = "A function or variable is defined exactly once in the program, or marked `inline` when its definition must live in a header."

[techniques.cpp-targets-not-global-flags]
name = "Targets and `target_link_libraries`, not global flags"
desc = "Put include paths, flags and dependencies on the target that needs them, so nothing else inherits them by accident."

[techniques.cpp-pin-dependency-versions]
name = "Pin dependency versions"
desc = "Name each dependency by something that cannot move, and upgrade it in a commit of its own."

[techniques.cpp-harden-release-builds]
name = "Hardening flags in release builds"
desc = "Build the release with fortified library calls, a stack protector and a position-independent executable."
+++

# Units and the linker

- Each file is compiled alone.
- The linker joins the pieces.
- A promise needs a body.

## idea.md

```md
# Units and the linker
- A `.cpp` file with its headers pasted in is a translation unit. The compiler turns each one into an object file.
- A declaration says that a name exists. A definition gives it a body or storage.
- The linker matches every name that one object uses with the object that defines it.
- In C++ the symbol carries the parameter types, so two overloads are two symbols.
- `undefined reference` means a name was used and nobody defined it.
- See cppreference, "Definitions and ODR".
```

```panel
kind = "flow"
title = "From sources to program"
steps = [["`main.cpp` to `main.o`", "`price.cpp` to `price.o`"], "linker", "program"]
```

## overloads.cpp

```cpp
#include <print>

int fare(int stops) { return stops * 4; }

double fare(double km) { return km * 1.5; }

int main() {
    std::println("{}", fare(3));
    std::println("{}", fare(3.0));
    return 0;
}
```

```output
12
4.5
```

```notes
3 = "Same name, other parameter type: another function for the linker."
```

## missing_member.cpp

```cpp
struct Meter {
    int km = 0;
    int price() const;
};

int main() {
    const Meter meter{4};
    return meter.price();
}
```

```output
/usr/bin/ld: /tmp/missing_member-3a12cf.o: in function `main':
missing_member.cpp:(.text+0x1b): undefined reference to `Meter::price() const'
clang++: error: linker command failed with exit code 1 (use -v to see invocation)
```

```notes
3 = "Declared here, defined nowhere. The compiler trusts it; the linker cannot."
```

# Libraries and the ODR

- A library is compiled code.
- Static is copied; shared is loaded.
- One program, one definition.

## idea.md

```md
# Libraries and the ODR
- A static library (`.a`) is a bag of object files. The linker copies what it needs into the executable.
- A shared library (`.so`) stays outside and is loaded when the program starts; many programs can use one copy.
- The objects that go into a shared library must be compiled as position-independent code (`-fPIC`).
- The one definition rule (ODR): a non-inline function or variable is defined once in the whole program.
- A class, an `inline` function or a template may be defined in several units, as long as the definitions are the same.
- Across units, a broken ODR needs no diagnostic: the program is ill formed and what it does is not guaranteed.
- `#pragma once` keeps a header from being pasted twice into one unit.
- See cppreference, "Definitions and ODR".
```

## libraries.sh

```bash
# static library: an archive of object files
clang++ -c price.cpp -o price.o
ar rcs libprice.a price.o
clang++ main.o libprice.a -o shop
# shared libraries the program will load when it starts
ldd ./shop
```

```notes
3 = "`ar` packs objects into an archive."
6 = "`ldd` lists the shared libraries the program needs."
```

## redefinition.cpp

```cpp
struct Price {
    int cents = 0;
};

struct Price {
    int cents = 0;
    int tax = 0;
};

int main() { return 0; }
```

```output
redefinition.cpp:5:8: error: redefinition of 'Price'
    5 | struct Price {
      |        ^
redefinition.cpp:1:8: note: previous definition is here
    1 | struct Price {
      |        ^
1 error generated.
```

```notes
5 = "Inside one unit the compiler sees both. Across two units, nobody has to."
```

## trap_header.cpp

{{quiz:c2-trap-1}}

## incident_totals.log

{{quiz:c2-incident-1}}

# CMake targets

- A target is one thing built.
- Settings belong to targets.
- Tools read the commands.

## idea.md

```md
# CMake targets
- `add_library` and `add_executable` declare targets.
- `target_link_libraries(app PRIVATE price)` says that `app` uses `price`.
- `PUBLIC` settings reach the target and those who link to it; `PRIVATE` ones stay in the target; `INTERFACE` ones reach only the users.
- `add_compile_options` acts on targets created after it, in that folder and below.
- `-Werror` turns every compiler warning into an error.
- With Makefile or Ninja generators, `-DCMAKE_EXPORT_COMPILE_COMMANDS=ON` writes `compile_commands.json`.
- See the CMake manual "cmake-buildsystem(7)". Compare the workspace in the `Cargo.toml` at the root of Lambdaria.
```

## CMakeLists.txt

```text
cmake_minimum_required(VERSION 3.28)
project(shop CXX)

add_library(price price.cpp)
target_include_directories(price PUBLIC include)

add_executable(shop main.cpp)
target_link_libraries(shop PRIVATE price)
target_compile_options(shop PRIVATE -Wall -Wextra)
```

```notes
5 = "Whoever links to `price` also gets this include folder."
9 = "A warning option only for our own target."
```

## missing_header.cpp

```cpp
#include "price/price.h"

int main() { return price_of(2); }
```

```output
missing_header.cpp:1:10: fatal error: 'price/price.h' file not found
    1 | #include "price/price.h"
      |          ^~~~~~~~~~~~~~~
1 error generated.
```

```notes
1 = "No include folder was given for it: the job of `target_include_directories`."
```

# Dependencies

- Other people's code has versions.
- A name can move.
- Upgrade on purpose.

## idea.md

```md
# Dependencies
- `FetchContent` downloads a dependency when CMake configures, and builds it with the project.
- vcpkg and Conan are package managers; each reads a file that lists what the project needs.
- A pin names exact content: a full commit hash, or an archive URL with its `URL_HASH`.
- A branch moves with every push, and even a tag can be moved.
- An upgrade is a commit of its own, built and tested.
- See the CMake manual, "FetchContent".
```

## dependencies.cmake

```text
include(FetchContent)
FetchContent_Declare(
  money
  URL https://example.invalid/money-2.1.0.tar.gz
  URL_HASH SHA256=${MONEY_SHA256}
)
FetchContent_MakeAvailable(money)
```

```notes
5 = "The SHA-256 of the exact archive wanted."
```

## version_guard.cpp

```cpp
// In a real project this number comes from the library's own header.
#define MONEY_MAJOR 1

static_assert(MONEY_MAJOR == 2, "this service needs money 2.x");

int main() { return 0; }
```

```output
version_guard.cpp:4:15: error: static assertion failed due to requirement '1 == 2': this service needs money 2.x
    4 | static_assert(MONEY_MAJOR == 2, "this service needs money 2.x");
      |               ^~~~~~~~~~~~~~~~
version_guard.cpp:2:21: note: expanded from macro 'MONEY_MAJOR'
    2 | #define MONEY_MAJOR 1
      |                     ^
1 error generated.
```

```notes
4 = "Stops the build early when the wrong major version is found."
```

## incident_build.log

{{quiz:c4-incident-1}}

# Extra: hardening

- A release build can defend itself.
- Flags limit the damage.
- The bug is still there.

## idea.md

```md
# Extra: hardening
- `-D_FORTIFY_SOURCE=3` makes glibc check calls such as `strcpy` and `memcpy` when the compiler can tell the size of the destination. It needs an optimized build.
- `-fstack-protector-strong` puts a guard value in risky stack frames and checks it before the function returns.
- `-fPIE -pie` builds an executable that can be loaded at a random address.
- These stop or hinder an attack; they do not fix the code. Sanitizers are what you use to find the bug.
- See the Clang "Compiler User's Manual".
```

## name_tag.cpp

```cpp
#include <cstdio>
#include <cstring>

static void print_tag(const char* name) {
    char label[8];
    std::strcpy(label, name);
    std::puts(label);
}

int main(int argc, char** argv) {
    print_tag(argc > 1 ? argv[1] : "maria-clara");
    return 0;
}
```

```output
=================================================================
==N==ERROR: AddressSanitizer: stack-buffer-overflow on address 0x0 at pc 0x0 bp 0x0 sp 0x0
WRITE of size 12 at 0x0 thread T0
    #0 0x0 in strcpy /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_interceptors.cpp:642:5
    #1 0x0 in print_tag(char const*) name_tag.cpp:6:5
    #2 0x0 in main name_tag.cpp:11:5
    ...

Address 0x0 is located in stack of thread T0 at offset 40 in frame
    #0 0x0 in print_tag(char const*) name_tag.cpp:4

  This frame has 1 object(s):
    [32, 40) 'label' (line 5) <== Memory access at offset 40 overflows this variable
HINT: this may be a false positive if your program uses some custom stack unwind mechanism, swapcontext or vfork
      (longjmp and C++ exceptions *are* supported)
SUMMARY: AddressSanitizer: stack-buffer-overflow name_tag.cpp:6:5 in print_tag(char const*)
```

```notes
5 = "`label` has room for 7 characters and the end mark."
```

## name_tag_release.cpp

```cpp
#include <cstdio>
#include <cstring>

static void print_tag(const char* name) {
    char label[8];
    std::strcpy(label, name);
    std::puts(label);
}

int main(int argc, char** argv) {
    print_tag(argc > 1 ? argv[1] : "maria-clara");
    return 0;
}
```

```output
*** buffer overflow detected ***: terminated
Aborted
```

```notes
6 = "Same code, built with `-O2 -D_FORTIFY_SOURCE=3`: the copy is checked and the process stops."
```

## incident_release.log

{{quiz:c5-incident-1}}
