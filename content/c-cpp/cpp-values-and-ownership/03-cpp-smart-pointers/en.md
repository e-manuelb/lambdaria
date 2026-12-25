+++
title = "Smart pointers"
npc = "Master Irene Posse"
hello = [
  "Everything here has an owner. Sometimes one, sometimes several. Never none.",
  "Before you keep an address, ask who will turn off the lights.",
]
after = "Now you can read a signature and tell who owns and who is just passing by."

[techniques.cpp-unique-ownership-by-default]
name = "`unique_ptr` by default"
desc = "Start with a single owner; use `shared_ptr` only when ownership is really shared."

[techniques.cpp-weak-ptr-for-back-links]
name = "`weak_ptr` on the way back"
desc = "In two-way links, make the back link a `weak_ptr`, so that no cycle closes."

[techniques.cpp-raw-pointers-never-own]
name = "Raw pointers never own"
desc = "Use raw pointers and references only to observe, and never call `delete` on them."

+++

# Unique ownership

- Just one owner.
- `make_unique` creates.
- Moving passes it on.

## idea.md

```md
# Unique ownership
- `std::unique_ptr<T>` is the sole owner of an object: when the pointer is destroyed, so is the object.
- `std::make_unique<T>(...)` creates the object with no naked `new`.
- It cannot be copied; ownership passes with `std::move`, and the source becomes empty. `release()` gives up ownership without destroying and returns the pointer.
- The signature states the intent: `unique_ptr<T>` by value takes ownership; `T&` or `T*` only uses.
- See C++ Core Guidelines, `R.20` and `R.32`.
- Compare with Rust: `Box`, `Rc` and `Weak` play similar roles.
```

## ticket.cpp

```cpp
#include <memory>
#include <print>
#include <string>
#include <utility>

struct Ticket {
    std::string seat;
};

static void stamp(const Ticket& ticket) { std::println("checked {}", ticket.seat); }
static void redeem_ticket(std::unique_ptr<Ticket> ticket) {
    std::println("redeemed {}", ticket->seat);
}

int main() {
    auto ticket = std::make_unique<Ticket>("A7");
    stamp(*ticket);
    redeem_ticket(std::move(ticket));
    std::println("still holding: {}", ticket != nullptr);
    return 0;
}
```

```output
checked A7
redeemed A7
still holding: false
```

```notes
11 = "Only looks at the ticket: takes no ownership."
12 = "Taking a `unique_ptr` by value takes ownership."
```

# Shared ownership

- Several owners.
- Reference counting.
- The last one frees.

## idea.md

```md
# Shared ownership
- `std::shared_ptr<T>` allows several owners of one object.
- The owners share a control block with the count; `use_count` shows how many there are.
- Copying adds an owner; destroying or `reset` removes one. At zero, the object is destroyed.
- `std::make_shared<T>(...)` usually allocates the object and the control block at once.
- Make a second owner by copying a `shared_ptr`, never from the raw pointer.
```

## track.cpp

```cpp
#include <memory>
#include <print>
#include <string>

struct Song {
    std::string name;
    ~Song() { std::println("freed {}", name); }
};

int main() {
    {
        auto first = std::make_shared<Song>("tide");
        std::println("{}", first.use_count());
        {
            std::shared_ptr<Song> second = first;
            std::println("{}", first.use_count());
        }
        std::println("{}", first.use_count());
    }
    std::println("end");
    return 0;
}
```

```output
1
2
1
freed tide
end
```

```notes
16 = "Copying a `shared_ptr` adds an owner; there is still one object."
```

## incident_sessions.log

{{quiz:c2-incident-1}}

# Cycles and weak_ptr

- A cycle is never freed.
- `weak_ptr` does not count.
- `lock` to use it.

## idea.md

```md
# Cycles and weak_ptr
- If two objects hold each other with `shared_ptr`, neither count reaches zero: the memory leaks.
- LeakSanitizer, on together with AddressSanitizer on Linux, reports the leak when the program exits.
- `std::weak_ptr<T>` observes without owning: it does not raise the count.
- To use the object, `lock()` returns a `shared_ptr`, empty if the object is gone.
- Pick one side of the link to own; the way back is a `weak_ptr`.
```

## team.cpp

```cpp
#include <memory>
#include <print>
#include <string>

struct Team;

struct Player {
    std::string name;
    std::shared_ptr<Team> team;
};

struct Team {
    std::shared_ptr<Player> captain;
};

int main() {
    auto lia = std::make_shared<Player>("lia");
    auto blue = std::make_shared<Team>();
    blue->captain = lia;
    lia->team = blue;
    std::println("{} {}", lia.use_count(), blue.use_count());
    return 0;
}
```

```output
2 2

=================================================================
==N==ERROR: LeakSanitizer: detected memory leaks

Indirect leak of 64 byte(s) in 1 object(s) allocated from:
    ...
    #7 0x0 in std::__1::shared_ptr<Player> std::__1::make_shared[abi:nqe230108]<Player, char const (&) [4], 0>(char const (&) [4]) $LLVM/bin/../include/c++/v1/__memory/shared_ptr.h:668:10
    #8 0x0 in main team.cpp:17:16
    ...

Indirect leak of 40 byte(s) in 1 object(s) allocated from:
    ...
    #7 0x0 in std::__1::shared_ptr<Team> std::__1::make_shared[abi:nqe230108]<Team, 0>() $LLVM/bin/../include/c++/v1/__memory/shared_ptr.h:668:10
    #8 0x0 in main team.cpp:18:17
    ...

SUMMARY: AddressSanitizer: 104 byte(s) leaked in 2 allocation(s).
```

```notes
20 = "Here the cycle closes: each holds the other."
```

## observer.cpp

```cpp
#include <memory>
#include <print>
#include <string>

struct Sensor {
    std::string name;
};

int main() {
    std::weak_ptr<Sensor> watcher;
    {
        auto sensor = std::make_shared<Sensor>("door");
        watcher = sensor;
        if (std::shared_ptr<Sensor> alive = watcher.lock()) {
            std::println("{} owners {}", alive->name, alive.use_count());
        }
    }
    std::println("gone: {}", watcher.expired());
    return 0;
}
```

```output
door owners 2
gone: true
```

```notes
15 = "`lock` returns a `shared_ptr`, empty if the object is gone."
```

## incident_room.log

{{quiz:c3-incident-1}}

## trap_hub.cpp

{{quiz:c3-trap-1}}

# A raw pointer does not own

- Raw only observes.
- Never `delete` it.
- The owner must live.

## idea.md

```md
# A raw pointer does not own
- A raw pointer or a reference is for using an object without owning it.
- Whoever receives a raw pointer does not call `delete`: that is the owner's job.
- `get()` lends the address held by a `unique_ptr` or `shared_ptr` without changing ownership.
- The lent pointer is valid only while the owner keeps the object alive.
- See C++ Core Guidelines, `R.3`.
```

## library.cpp

```cpp
#include <memory>
#include <print>
#include <string>
#include <vector>

struct Book {
    std::string title;
    bool lent = false;
};

static Book* find_book(const std::vector<std::unique_ptr<Book>>& shelf, const std::string& title) {
    for (const auto& book : shelf) {
        if (book->title == title) {
            return book.get();
        }
    }
    return nullptr;
}

int main() {
    std::vector<std::unique_ptr<Book>> shelf;
    shelf.push_back(std::make_unique<Book>("atlas"));
    if (Book* book = find_book(shelf, "atlas")) {
        book->lent = true;
    }
    std::println("{} {}", shelf[0]->title, shelf[0]->lent);
    return 0;
}
```

```output
atlas true
```

```notes
15 = "`get` lends the address: the vector is still the only owner."
```

## incident_screen.log

{{quiz:c4-incident-1}}

# shared_from_this and cost

- Ask yourself for an owner.
- Only if already owned.
- Sharing has a price.

## idea.md

```md
# shared_from_this and cost
- A class that inherits from `std::enable_shared_from_this<T>` can get a `shared_ptr` to itself with `shared_from_this()`.
- The object must already belong to a `shared_ptr`; otherwise the call throws `std::bad_weak_ptr`.
- `std::shared_ptr<T>(this)` would create a second control block and free the object twice.
- `shared_ptr` costs more than `unique_ptr`: there is the control block, and the count is updated atomically on every copy.
```

## stopwatch.cpp

```cpp
#include <memory>
#include <print>

struct Stopwatch : std::enable_shared_from_this<Stopwatch> {
    std::shared_ptr<Stopwatch> self() { return shared_from_this(); }
};

int main() {
    auto stopwatch = std::make_shared<Stopwatch>();
    auto other = stopwatch->self();
    std::println("{} {}", stopwatch.use_count(), stopwatch == other);
    return 0;
}
```

```output
2 true
```

```notes
5 = "Returns an owner that shares the same control block."
```
