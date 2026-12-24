+++
title = "Classes and RAII"
npc = "Master Caio Chaveiro"
hello = [
  "This house locks its own doors. Whoever opens one does not have to remember it.",
  "Let's teach an object to tidy up after itself.",
]
after = "Every door closed on the way out, and nobody had to say a word."

[techniques.cpp-release-in-the-destructor]
name = "Release in the destructor"
desc = "Acquire in the constructor and release in the destructor, so that every way out of the scope releases."

[techniques.cpp-delete-copies-of-owners]
name = "Delete copies of owners"
desc = "A class that owns a resource deletes its copy constructor and copy assignment, and is passed by reference."

[techniques.cpp-unique-ptr-with-deleter]
name = "`unique_ptr` with a deleter"
desc = "Wrap a C handle in `std::unique_ptr` and name the function that closes it in a deleter type."

+++

# From C to C++

- Same machine, new tools.
- `std::println` formats by `{}`.
- `std::string` owns its text.

## idea.md

```md
# From C to C++
- A C++ program is built with `clang++ -std=c++23 -stdlib=libc++`; pointers, integers and the heap work as in C.
- `std::println` comes from `<print>` and fills each `{}` with the next argument, checking the types while compiling.
- `std::string` owns its characters: it grows, is copied with `=` and frees its memory by itself.
- `std::to_string` turns a number into text, and `+` joins strings.
- See cppreference, "std::println".
```

## badge.cpp

```cpp
#include <print>
#include <string>

int main() {
    std::string name = "Ada";
    std::string badge = name + " #" + std::to_string(7);
    name += " L.";
    std::println("{} has {} chars", badge, badge.size());
    std::println("name is now {}", name);
    return 0;
}
```

```output
Ada #7 has 6 chars
name is now Ada L.
```

```notes
7 = "`badge` holds its own characters, so it does not change here."
```

# Constructors and destructors

- A class bundles data and functions.
- The constructor runs at birth.
- The destructor runs at the end.

## idea.md

```md
# Constructors and destructors
- A `class` holds data members and member functions; what follows `private:` is out of reach from outside.
- The constructor has the class's name and runs when the object is created; `~Name()` is the destructor.
- A local object is destroyed when the scope that declared it ends, at the `}` or at a `return`.
- Several objects of one scope are destroyed in the reverse order of their construction.
- `static` locals are different: they live until the program ends.
```

## stages.cpp

```cpp
#include <print>

class Step {
  public:
    Step(const char* label) : label_(label) { std::println("open {}", label_); }
    ~Step() { std::println("close {}", label_); }

  private:
    const char* label_;
};

static void visit(bool leave_early) {
    Step gate("gate");
    Step lamp("lamp");
    if (leave_early) {
        return;
    }
    std::println("inside");
}

int main() {
    visit(false);
    std::println("--");
    visit(true);
    return 0;
}
```

```output
open gate
open lamp
inside
close lamp
close gate
--
open gate
open lamp
close lamp
close gate
```

```notes
16 = "Leaving here still runs both destructors, `lamp` first."
```

## incident_shutdown.log

{{quiz:c2-incident-1}}

# RAII

- The object holds the resource.
- Destroying it releases.
- A copy would release twice.

## idea.md

```md
# RAII
- RAII (resource acquisition is initialization): the constructor takes the resource, the destructor gives it back.
- There is no `goto cleanup`: the release runs on every way out of the scope.
- A plain copy of such an object copies the handle, and two destructors would release the same thing.
- `File(const File&) = delete;` and the same for `operator=` turn that mistake into a compile error.
- To lend the object to a function, pass a reference, `File&`.
- See C++ Core Guidelines, `R.1`.
```

## file.cpp

```cpp
#include <cstdio>
#include <print>

class File {
  public:
    File(const char* path) : handle_(std::fopen(path, "r")) {}
    ~File() {
        if (handle_ != nullptr) {
            std::fclose(handle_);
            std::println("closed");
        }
    }
    File(const File&) = delete;
    File& operator=(const File&) = delete;

    bool is_open() const { return handle_ != nullptr; }
    bool read_line(char* into, int n) { return std::fgets(into, n, handle_) != nullptr; }

  private:
    std::FILE* handle_;
};

static bool seed() {
    std::FILE* out = std::fopen("notes.txt", "w");
    if (out == nullptr) {
        return false;
    }
    bool written = std::fputs("oak\n", out) != EOF;
    return std::fclose(out) == 0 && written;
}

static bool show() {
    File in("notes.txt");
    if (!in.is_open()) {
        return false;
    }
    char line[16];
    if (!in.read_line(line, sizeof line)) {
        return false;
    }
    std::print("{}", line);
    return true;
}

int main() {
    if (!seed()) {
        return 1;
    }
    bool shown = show();
    std::println("shown: {}", shown);
    return 0;
}
```

```output
oak
closed
shown: true
```

```notes
33 = "No `fclose` in sight in `show`: leaving it runs the destructor."
```

## copy_file.cpp

```cpp
#include <cstdio>

class File {
  public:
    File(const char* path) : handle_(std::fopen(path, "r")) {}
    ~File() {
        if (handle_ != nullptr) {
            std::fclose(handle_);
        }
    }
    File(const File&) = delete;
    File& operator=(const File&) = delete;

  private:
    std::FILE* handle_;
};

int main() {
    File first("notes.txt");
    File second = first;
    return 0;
}
```

```output
copy_file.cpp:20:10: error: call to deleted constructor of 'File'
   20 |     File second = first;
      |          ^        ~~~~~
copy_file.cpp:11:5: note: 'File' has been explicitly marked deleted here
   11 |     File(const File&) = delete;
      |     ^
1 error generated.
```

```notes
20 = "The compiler refuses the second owner."
```

## incident_pool.log

{{quiz:c3-incident-1}}

## trap_label.cpp

{{quiz:c3-trap-1}}

# `unique_ptr` for C handles

- A ready-made owner.
- The deleter says how to close.
- Members then need no destructor.

## idea.md

```md
# `unique_ptr` for C handles
- `std::unique_ptr<T, Deleter>` owns a pointer and calls the deleter once, when it is destroyed or reassigned.
- A deleter is anything callable with a `T*`: usually a type with `operator()(T*)`, or a function pointer type such as `decltype(&fn)`. It is not called for a null pointer.
- `reset()` calls the deleter right away and leaves the owner empty.
- `get()` lends the raw pointer and keeps the ownership; `release()` gives the ownership away.
- A class made only of members that clean up by themselves needs no destructor: the "rule of zero".
- A `unique_ptr` cannot be copied, so the compiler generates no copy for a class with a `unique_ptr` member.
- See cppreference, "std::unique_ptr".
```

## handle.cpp

```cpp
#include <cstdio>
#include <memory>
#include <print>
#include <string>

struct CloseFile {
    void operator()(std::FILE* file) const {
        std::println("closing");
        std::fclose(file);
    }
};

using FileHandle = std::unique_ptr<std::FILE, CloseFile>;

struct Journal {
    std::string owner;
    FileHandle file;
};

int main() {
    Journal journal{"bia", FileHandle(std::fopen("journal.txt", "w"))};
    if (!journal.file) {
        return 1;
    }
    std::fputs("first line\n", journal.file.get());
    std::println("{} wrote a line", journal.owner);
    return 0;
}
```

```output
bia wrote a line
closing
```

```notes
9 = "A deleter cannot report a failed `fclose`: for data that must be saved, close and check it yourself."
25 = "`get()` lends the handle to the C function."
```

## incident_upload.log

{{quiz:c4-incident-1}}

# Explicit and initializer lists

- One-argument constructors convert.
- `explicit` forbids it.
- Members are built in order.

## idea.md

```md
# Explicit and initializer lists
- A constructor with one parameter also works as a conversion: a number may silently become your type.
- `explicit` allows only the written form, such as `Port(8080)`.
- The list after `:` builds each member directly; `const` members cannot be assigned in the constructor body, and references cannot be bound there: their value comes from this list or from an initializer in the declaration.
- Members are built in the order they are declared in the class, whatever the order of the list.
- See C++ Core Guidelines, `C.46`.
```

## explicit.cpp

```cpp
#include <print>

class Port {
  public:
    explicit Port(int number) : number_(number) {}
    int number() const { return number_; }

  private:
    const int number_;
};

static void listen_on(Port port) { std::println("listening on {}", port.number()); }

int main() {
    listen_on(8080);
    return 0;
}
```

```output
explicit.cpp:15:5: error: no matching function for call to 'listen_on'
   15 |     listen_on(8080);
      |     ^~~~~~~~~
explicit.cpp:12:13: note: candidate function not viable: no known conversion from 'int' to 'Port' for 1st argument
   12 | static void listen_on(Port port) { std::println("listening on {}", port.number()); }
      |             ^         ~~~~~~~~~
1 error generated.
```

```notes
15 = "An `int` is not turned into a `Port` behind your back."
```
