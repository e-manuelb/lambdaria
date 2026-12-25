+++
title = "Maps, sets and hashing"
npc = "Master Gil Fichário"
hello = [
  "File by name and you find fast. File by accident and you also find things: blank cards.",
  "Tell me what you need: order, speed or both.",
]
after = "Now every drawer has a reason, and none opens by itself."

[techniques.cpp-ordered-map-when-order-matters]
name = "`std::map` when order matters"
desc = "If the output or a search depends on key order, use `std::map` or `std::set`."

[techniques.cpp-sort-before-printing-unordered]
name = "Sort before printing"
desc = "The order of an unordered container is no contract: copy and sort before showing it."

[techniques.cpp-look-up-without-inserting]
name = "Look up without inserting"
desc = "To query, use `find` or `contains`; to insert only when missing, `try_emplace`."

+++

# std::map and std::set

- Keys in order.
- Logarithmic search.
- Stable nodes.

## idea.md

```md
# std::map and std::set
- `std::map<K, V>` keeps pairs sorted by key; `std::set<K>` keeps unique keys in order.
- Searching, inserting and erasing cost logarithmic time.
- Order allows range questions: `lower_bound(k)` returns the first element whose key is not less than `k`.
- Inserting invalidates no iterator or reference to the other elements.
- There are unordered versions, `std::unordered_map` and `std::unordered_set`, covered next.
- Compare with `BTreeMap` and `HashMap` in `crates/server/src/rooms.rs`.
- See cppreference, "std::map".
```

## hall_schedule.cpp

```cpp
#include <map>
#include <print>
#include <set>
#include <string>

int main() {
    std::map<int, std::string> schedule{{14, "rehearsal"}, {9, "class"}, {19, "show"}};
    for (const auto& [hour, event] : schedule) {
        std::println("{}h {}", hour, event);
    }
    auto next = schedule.lower_bound(10);
    std::println("after 10: {}", next->second);

    std::set<std::string> halls{"north", "south", "north"};
    std::println("halls: {}", halls.size());
    return 0;
}
```

```output
9h class
14h rehearsal
19h show
after 10: rehearsal
halls: 2
```

```notes
11 = "The first hour greater than or equal to 10."
```

## incident_auctions.log

{{quiz:c1-incident-1}}

# std::unordered_map

- Lookup by hash.
- No promised order.
- Your own key needs a hash.

## idea.md

```md
# std::unordered_map
- `std::unordered_map` spreads the keys into buckets by hash; on average a lookup costs constant time.
- The iteration order is unspecified and may change between library versions or after a rehash.
- For your own key, provide a hash type with `operator()` and an `operator==`.
- Equal keys must have equal hashes.
- A rehash invalidates iterators, but not references to the elements.
- See cppreference, "std::unordered_map".
```

## chairs.cpp

```cpp
#include <algorithm>
#include <print>
#include <unordered_map>
#include <utility>
#include <vector>

struct Chair {
    int row;
    int number;
    bool operator==(const Chair&) const = default;
};

struct ChairHash {
    std::size_t operator()(const Chair& c) const {
        return static_cast<std::size_t>(c.row) * 1000 + static_cast<std::size_t>(c.number);
    }
};

int main() {
    std::unordered_map<Chair, int, ChairHash> price;
    price[{2, 7}] = 40;
    price[{1, 3}] = 60;
    std::vector<std::pair<int, int>> rows;
    for (const auto& [chair, value] : price) {
        rows.emplace_back(chair.row, value);
    }
    std::ranges::sort(rows);
    for (const auto& [row, value] : rows) {
        std::println("{} {}", row, value);
    }
    return 0;
}
```

```output
1 60
2 40
```

```notes
27 = "Sort before printing: the map promises no order."
```

## incident_export.log

{{quiz:c2-incident-1}}

# Looking up without inserting

- `[]` may insert.
- `find` only looks.
- `try_emplace` does not overwrite.

## idea.md

```md
# Looking up without inserting
- `m[k]` returns the value for the key; if it is missing, it inserts a value-initialized one.
- `find(k)` returns an iterator, equal to `end()` when the key is absent.
- `contains(k)` answers yes or no.
- `try_emplace(k, args...)` builds the value only if the key is missing, and says whether it inserted.
- `[]` is not available on a `const` map.
```

## loyalty_points.cpp

```cpp
#include <map>
#include <print>
#include <string>

int main() {
    std::map<std::string, int> points{{"bea", 12}};
    std::println("{}", points.contains("leo"));
    auto [where, added] = points.try_emplace("bea", 99);
    std::println("{} {}", added, where->second);
    if (auto it = points.find("bea"); it != points.end()) {
        std::println("balance {}", it->second);
    }
    std::println("accounts: {}", points.size());
    return 0;
}
```

```output
false
false 12
balance 12
accounts: 1
```

```notes
8 = "The key exists: nothing changes."
```

## trap_catalogue.cpp

{{quiz:c3-trap-1}}

## incident_memory.log

{{quiz:c3-incident-1}}

# std::flat_map

- Sorted and contiguous.
- Great for reading.
- Inserting shifts.

## idea.md

```md
# std::flat_map
- `std::flat_map` (C++23, `<flat_map>`) offers the interface of an ordered map over contiguous sequences: one for keys and one for values.
- Lookup is a binary search with good memory locality.
- Inserting or erasing in the middle shifts elements: linear cost.
- As with a vector, inserting may invalidate iterators and references.
- It suits tables built once and read many times.
- See cppreference, "std::flat_map".
```

## fares.cpp

```cpp
#include <flat_map>
#include <print>

int main() {
    std::flat_map<int, int> fare{{30, 9}, {10, 4}, {20, 6}};
    fare.insert({15, 5});
    for (const auto& [km, value] : fare) {
        std::println("{} {}", km, value);
    }
    std::println("{}", fare.keys().front());
    return 0;
}
```

```output
10 4
15 5
20 6
30 9
10
```

# Heterogeneous lookup and collisions

- Look up without building a string.
- Transparent comparator.
- Hashes can be attacked.

## idea.md

```md
# Heterogeneous lookup and collisions
- On a plain `std::map<std::string, V>`, `find` with a `std::string_view` does not compile: the key would have to become a `std::string`.
- With the `std::less<>` comparator, the map compares directly against other types.
- On an `unordered_map`, the same takes a transparent hash and equality.
- Whoever picks the keys can force many collisions on a predictable hash, and each lookup then walks a huge bucket.
- Defences: a hash with a secret seed, a cap on keys per request, or an ordered map.
```

## greetings.cpp

```cpp
#include <functional>
#include <map>
#include <print>
#include <string>
#include <string_view>

int main() {
    std::map<std::string, std::string, std::less<>> greeting{{"pt", "olá"}, {"en", "hello"}};
    std::string_view header = "en;q=0.9";
    auto it = greeting.find(header.substr(0, 2));
    std::println("{}", it->second);
    return 0;
}
```

```output
hello
```

```notes
10 = "`std::less<>` lets you search with a view."
```

## incident_form.log

{{quiz:c5-incident-1}}
