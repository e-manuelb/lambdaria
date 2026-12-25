+++
title = "Algorithms and ranges"
npc = "Master Sara Peneira"
hello = [
  "Do not write the loop the library already wrote. Say what you want, and the sieve does the rest.",
  "Just beware: a crooked ordering rule bends everything that goes through it.",
]
after = "Now your loops have names, and your orders make sense."

[techniques.cpp-range-algorithm-instead-of-raw-loop]
name = "An algorithm instead of a raw loop"
desc = "Use the library algorithm that already says what you want to do."

[techniques.cpp-comparator-must-be-strict-weak-order]
name = "Comparators are strict weak orders"
desc = "A comparator must answer `false` for an element against itself and stay consistent."

[techniques.cpp-materialize-a-view-read-twice]
name = "Materialize what you read twice"
desc = "If a costly result will be read more than once, store it in a container."

+++

# The classic algorithms

- Iterator pairs.
- A name for each intent.
- Predicates are lambdas.

## idea.md

```md
# The classic algorithms
- `<algorithm>` has functions that take a range as a pair of iterators: `first` and `last`, with `last` excluded.
- `std::sort` sorts, `std::find_if` finds the first element that passes the predicate, `std::count_if` counts those that pass.
- `std::find_if` returns `last` when nothing passes: check before reading.
- `std::max_element` and `std::min_element` return an iterator to the largest and the smallest.
- `rbegin()` and `rend()` give iterators that walk the container from back to front.
- `std::accumulate` lives in `<numeric>`, and the type of the initial value is the type of the sum.
- See cppreference, "Algorithms library".
```

## parcels.cpp

```cpp
#include <algorithm>
#include <numeric>
#include <print>
#include <vector>

int main() {
    std::vector<int> weights{12, 3, 25, 8};
    std::sort(weights.begin(), weights.end());
    auto big = std::find_if(weights.begin(), weights.end(), [](int p) { return p > 10; });
    if (big != weights.end()) {
        std::println("{}", *big);
    }
    auto evens = std::count_if(weights.begin(), weights.end(), [](int p) { return p % 2 == 0; });
    std::println("{}", evens);
    std::println("{}", std::accumulate(weights.begin(), weights.end(), 0));
    return 0;
}
```

```output
12
2
48
```

```notes
9 = "`find_if` returns an iterator, not a value."
```

## incident_receipts.log

{{quiz:c1-incident-1}}

# std::ranges and projections

- The whole container.
- A projection picks the field.
- Less to get wrong.

## idea.md

```md
# std::ranges and projections
- The `std::ranges` versions take the container directly, without `begin` and `end`.
- A projection is applied to each element before comparing: a pointer to member, such as `&Athlete::time`, is enough.
- `{}` in the comparator slot uses the default order, `std::ranges::less`.
- See cppreference, "Constrained algorithms".
```

## race.cpp

```cpp
#include <algorithm>
#include <print>
#include <string>
#include <vector>

struct Athlete {
    std::string name;
    int time;
};

int main() {
    std::vector<Athlete> heat{{"Sol", 61}, {"Ed", 58}, {"Gil", 64}};
    std::ranges::sort(heat, std::ranges::greater{}, &Athlete::time);
    std::println("{}", heat.front().name);
    auto found = std::ranges::find(heat, 58, &Athlete::time);
    if (found != heat.end()) {
        std::println("{}", found->name);
    }
    return 0;
}
```

```output
Gil
Ed
```

```notes
13 = "Decreasing order by time."
```

# Lazy views

- Nothing is computed early.
- Chain with `|`.
- `ranges::to` materializes.

## idea.md

```md
# Lazy views
- `std::views::filter`, `transform` and `take` build a view over another range, without copying the elements.
- A view is lazy: the work happens when someone walks it, one element at a time.
- Nothing is stored: each time an element is read, the transformation runs again.
- `std::ranges::to<std::vector>()` (C++23) copies the result into a container.
- Compare with the iterator chains of `rust-iterators-closures`.
- See cppreference, "Ranges library".
```

## order_of_work.cpp

```cpp
#include <print>
#include <ranges>
#include <vector>

int main() {
    std::vector<int> read{1, 2, 3, 4};
    auto even = [](int n) {
        std::println("test {}", n);
        return n % 2 == 0;
    };
    auto double_it = [](int n) { return n * 2; };
    auto evens = read | std::views::filter(even) | std::views::transform(double_it);
    std::println("ready");
    for (int n : evens) {
        std::println("got {}", n);
    }
    return 0;
}
```

```output
ready
test 1
test 2
got 4
test 3
test 4
got 8
```

```notes
12 = "Only builds the view."
```

## incident_invoices.log

{{quiz:c3-incident-1}}

# Comparators

- `comp(a, a)` is false.
- The order is consistent.
- Breaking it is undefined.

## idea.md

```md
# Comparators
- `sort` requires a strict weak order: `comp(a, a)` is false; if `comp(a, b)` is true, `comp(b, a)` is false; and the relation is transitive.
- "Neither comes before the other" means equivalent, and equivalence must be transitive too.
- `std::partial_sort` sorts only the beginning of the range, up to a middle iterator.
- A comparator that breaks this makes the behavior of `sort` undefined: it may give a wrong result or read outside the vector.
- The libc++ `DEBUG` hardening mode checks part of these rules while sorting.
- Among equivalents, `sort` does not promise arrival order; `stable_sort` does.
- See cppreference, "Compare (named requirement)".
```

## by_last_digit.cpp

```cpp
#include <algorithm>
#include <print>
#include <vector>

int main() {
    std::vector<int> tickets{21, 34, 52, 13, 45};
    std::sort(tickets.begin(), tickets.end(), [](int a, int b) { return a % 10 != b % 10; });
    for (int ticket : tickets) {
        std::println("{}", ticket);
    }
    return 0;
}
```

```output
comp_ref_type.h:47: libc++ Hardening assertion !__comp_(__l, __r) failed: Comparator does not induce a strict weak ordering
Aborted
```

```notes
7 = "It answers true both ways: it is not an order."
```

## trap_deliveries.cpp

{{quiz:c4-trap-1}}

## incident_offers.log

{{quiz:c4-incident-1}}

# Temporary ranges

- A view of a variable only refers to it.
- Temporaries die.
- `dangling` warns at compile time.

## idea.md

```md
# Temporary ranges
- A `std::ranges` algorithm that receives a temporary container and would return an iterator returns `std::ranges::dangling`.
- `dangling` cannot be dereferenced, so the mistake shows up at compile time.
- That protection covers iterators returned by the algorithms; a view over a local container still depends on it staying alive.
```

## lowest_price.cpp

```cpp
#include <algorithm>
#include <print>
#include <vector>

static std::vector<int> prices() { return {31, 17, 26}; }

int main() {
    auto lowest = std::ranges::min_element(prices());
    std::println("{}", *lowest);
    return 0;
}
```

```output
lowest_price.cpp:9:24: error: indirection requires pointer operand ('borrowed_iterator_t<std::vector<int, std::allocator<int>>>' (aka 'dangling') invalid)
    9 |     std::println("{}", *lowest);
      |                        ^~~~~~~
1 error generated.
```

```notes
9 = "The error is here: there is no iterator to read."
```
