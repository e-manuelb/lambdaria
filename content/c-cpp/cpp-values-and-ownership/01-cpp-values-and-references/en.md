+++
title = "Values and references"
npc = "Master Clara Carbono"
hello = [
  "Everything here has an original. And, if you are careless, a heap of copies.",
  "Before you touch it, know which one your hand is on.",
]
after = "Now you know when there is one object and when there are two. That alone prevents half the surprises."

[techniques.cpp-const-reference-for-large-inputs]
name = "`const&` for large inputs"
desc = "Take large read-only values by `const&`, so that no call copies them."

[techniques.cpp-delete-copies-that-must-not-exist]
name = "Delete copies that must not exist"
desc = "Declare `= delete` the copy constructor and copy assignment of a type that must exist only once."

[techniques.cpp-pass-polymorphic-by-reference]
name = "Polymorphic by reference"
desc = "Pass and store polymorphic objects by reference or pointer, so they are never sliced."

+++

# Values and references

- Assigning copies the value.
- `T&` is another name.
- `const T&` only reads.

## idea.md

```md
# Values and references
- Initializing or assigning an object from another copies its value: you get two independent objects, `std::string` and `std::vector` included.
- `T& r = x;` makes `r` another name for `x`. A reference is bound at birth and never switches to another object.
- A `const T&` parameter reads the caller's object without copying and cannot change it.
- Pass small values, such as `int` and `double`, by value; pass large read-only ones by `const&`.
- See C++ Core Guidelines, `F.16`.
- Compare with Rust: there, assigning a `String` moves it, and a copy is written `clone()`.
```

## copies.cpp

```cpp
#include <print>
#include <vector>

static void add_bonus(std::vector<int>& scores) {
    for (int& score : scores) {
        score += 5;
    }
}

static int total(const std::vector<int>& scores) {
    int sum = 0;
    for (int score : scores) {
        sum += score;
    }
    return sum;
}

int main() {
    std::vector<int> first{10, 20};
    std::vector<int> second = first;
    add_bonus(second);
    std::println("first {} second {}", total(first), total(second));
    return 0;
}
```

```output
first 30 second 40
```

```notes
20 = "`second` is another vector, with elements of its own."
```

## trap_prices.cpp

{{quiz:c1-trap-1}}

## incident_upload.log

{{quiz:c1-incident-1}}

# Reference or pointer

- A reference always has a target.
- A pointer may be `nullptr`.
- Use it for "maybe none".

## idea.md

```md
# Reference or pointer
- A reference always refers to an object; a pointer may be `nullptr` and may be pointed at something else later.
- Assigning to a reference copies the value into the object it is bound to.
- For "there may be none", return or take a pointer and check it before use.
- When the object must exist, prefer a reference: there is no empty case to handle.
- A pointer taken with `&` does not own the object and does not free it.
```

## tables.cpp

```cpp
#include <print>
#include <string>
#include <vector>

struct Guest {
    std::string name;
    int table;
};

static Guest* find_guest(std::vector<Guest>& list, const std::string& name) {
    for (Guest& guest : list) {
        if (guest.name == name) {
            return &guest;
        }
    }
    return nullptr;
}

int main() {
    std::vector<Guest> list{{"rui", 2}, {"ana", 5}};
    if (Guest* found = find_guest(list, "ana")) {
        found->table = 7;
    }
    std::println("{}", list[1].table);
    std::println("{}", find_guest(list, "leo") == nullptr);
    return 0;
}
```

```output
7
true
```

```notes
21 = "A pointer may come back empty; the `if` checks before using it."
```

# Copying and the rule of three

- The copy constructor creates.
- Assignment replaces.
- `= delete` forbids.

## idea.md

```md
# Copying and the rule of three
- The copy constructor, `T(const T&)`, creates an object from another; copy assignment, `T& operator=(const T&)`, replaces the value of one that exists.
- If you write neither, the compiler copies member by member.
- The rule of three: a class that needs its own destructor, copy constructor or copy assignment almost always needs all three. With the move operations, next master, they are five.
- Declaring a destructor or a copy also stops the compiler from generating a move.
- `= default` asks for the generated version; `= delete` forbids the use, even in a type that holds no resource.
- See C++ Core Guidelines, `C.21`.
```

## playlist.cpp

```cpp
#include <print>
#include <string>

class Playlist {
  public:
    explicit Playlist(const std::string& title) : title_(title) {}
    Playlist(const Playlist& other) : title_(other.title_ + " (copy)") {
        std::println("copy constructor");
    }
    Playlist& operator=(const Playlist& other) {
        std::println("copy assignment");
        title_ = other.title_;
        return *this;
    }
    const std::string& title() const { return title_; }

  private:
    std::string title_;
};

int main() {
    Playlist road("road");
    Playlist night = road;
    Playlist gym("gym");
    gym = road;
    std::println("{} / {}", night.title(), gym.title());
    return 0;
}
```

```output
copy constructor
copy assignment
road (copy) / road
```

```notes
23 = "A new object: the copy constructor runs."
25 = "`gym` already exists: assignment runs."
```

## scoreboard.cpp

```cpp
#include <print>

class Scoreboard {
  public:
    Scoreboard() = default;
    Scoreboard(const Scoreboard&) = delete;
    Scoreboard& operator=(const Scoreboard&) = delete;

    void score() { goals_++; }
    int goals() const { return goals_; }

  private:
    int goals_ = 0;
};

static void announce(Scoreboard board) { std::println("{} goals", board.goals()); }

int main() {
    Scoreboard match;
    match.score();
    announce(match);
    return 0;
}
```

```output
scoreboard.cpp:21:14: error: call to deleted constructor of 'Scoreboard'
   21 |     announce(match);
      |              ^~~~~
scoreboard.cpp:6:5: note: 'Scoreboard' has been explicitly marked deleted here
    6 |     Scoreboard(const Scoreboard&) = delete;
      |     ^
scoreboard.cpp:16:33: note: passing argument to parameter 'board' here
   16 | static void announce(Scoreboard board) { std::println("{} goals", board.goals()); }
      |                                 ^
1 error generated.
```

```notes
5 = "`= default` asks for the version the compiler would write."
21 = "Passing by value would need a copy."
```

## incident_invoices.log

{{quiz:c3-incident-1}}

# Object slicing

- `virtual` picks at run time.
- Base by value cuts.
- Pass by reference.

## idea.md

```md
# Object slicing
- A `virtual` function called through a base reference or pointer runs the version of the object's real type.
- Initializing or passing a base object from a derived one copies only the base part. That is object slicing.
- A `std::vector<Base>` stores base objects, so it slices too.
- Pass polymorphic types by reference or pointer, and give the base a `virtual` destructor.
```

## vehicles.cpp

```cpp
#include <print>

class Vehicle {
  public:
    virtual ~Vehicle() = default;
    virtual const char* kind() const { return "vehicle"; }
};

class Bike : public Vehicle {
  public:
    const char* kind() const override { return "bike"; }
};

static void by_value(Vehicle vehicle) { std::println("by value: {}", vehicle.kind()); }
static void by_reference(const Vehicle& vehicle) {
    std::println("by reference: {}", vehicle.kind());
}

int main() {
    Bike bike;
    by_value(bike);
    by_reference(bike);
    return 0;
}
```

```output
by value: vehicle
by reference: bike
```

```notes
14 = "The parameter is a plain vehicle, built from the base part alone."
```

## incident_shipping.log

{{quiz:c4-incident-1}}

# const and mutable

- Mark what only reads.
- `const&` calls only `const`.
- `mutable` is the exception.

## idea.md

```md
# const and mutable
- A member function marked `const` after its parameters promises not to change the members.
- Through a `const T&`, only those functions can be called.
- A `mutable` member may change even inside a `const` function: it serves internal bookkeeping, such as a counter or a cache.
- Mark every member function that only reads as `const`.
```

## meter.cpp

```cpp
#include <print>

class Meter {
  public:
    void add(int value) { total_ += value; }
    int total() const {
        reads_++;
        return total_;
    }
    int reads() const { return reads_; }

  private:
    int total_ = 0;
    mutable int reads_ = 0;
};

int main() {
    Meter meter;
    meter.add(4);
    const Meter& screen = meter;
    std::println("{} {}", screen.total(), screen.total());
    std::println("{} reads", screen.reads());
    return 0;
}
```

```output
4 4
2 reads
```

```notes
14 = "It changes inside a `const` function because it is `mutable`."
```
