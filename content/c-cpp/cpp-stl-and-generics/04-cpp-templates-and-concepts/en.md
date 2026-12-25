+++
title = "Templates and concepts"
npc = "Master Duarte Carimbo"
hello = [
  "One stamp, many pieces: you design it once and the compiler stamps one for each type.",
  "But a stamp with no rule marks anything. Let us give yours some rules.",
]
after = "Your templates now say what they accept."

[techniques.cpp-constrain-template-parameters-with-a-concept]
name = "Constrain templates with a concept"
desc = "State in the signature which types the template accepts."

[techniques.cpp-constexpr-for-tables-known-at-compile-time]
name = "`constexpr` for fixed tables"
desc = "Compute at compile time what is already known at compile time."

[techniques.cpp-templates-for-algorithms-virtual-for-runtime-choice]
name = "Template or virtual"
desc = "A template when the type is known at compile time; a virtual function when the choice arrives at run time."

+++

# Function and class templates

- One mould, many types.
- The compiler deduces the type.
- Classes too.

## idea.md

```md
# Function and class templates
- `template <typename T>` before a function makes a mould: `T` is filled in at each use.
- In a call, the compiler deduces `T` from the arguments; you can also name it by hand, as in `larger<double>(2, 2.5)`.
- Two arguments of the same `T` must deduce the same type.
- For a class, `template <typename T> struct Box` is used as `Box<int>`.
- See cppreference, "Templates".
```

## labels.cpp

```cpp
#include <print>
#include <string>

template <typename T> T larger(T a, T b) { return a < b ? b : a; }

template <typename T> struct Drawer {
    T item;
    void show() const { std::println("drawer: {}", item); }
};

int main() {
    std::println("{}", larger(3, 9));
    std::println("{}", larger<double>(2, 2.5));
    Drawer<std::string>{"stamps"}.show();
    return 0;
}
```

```output
9
2.5
drawer: stamps
```

```notes
4 = "The same body serves any `T` that has `<`."
```

# Instantiation and headers

- One copy per type.
- The body lives in the header.
- Virtual chooses at run time.

## idea.md

```md
# Instantiation and headers
- Each set of arguments used produces an instantiation: real code, compiled on its own.
- To instantiate, the compiler needs the body; so templates usually live in headers, and each file that includes them compiles them.
- Many types and many files mean slow builds and a larger binary.
- A template settles the type at compile time; a `virtual` function settles it at run time, which lets different objects share one container.
- See cppreference, "Template instantiation".
```

## counter_per_type.cpp

```cpp
#include <print>

template <typename T> int next_ticket() {
    static int n = 0;
    return ++n;
}

int main() {
    std::println("{}", next_ticket<int>());
    std::println("{}", next_ticket<int>());
    std::println("{}", next_ticket<long>());
    return 0;
}
```

```output
1
2
1
```

```notes
4 = "Each instantiation has its own `static`."
```

## incident_build.log

{{quiz:c2-incident-1}}

## incident_plugins.log

{{quiz:c2-incident-2}}

# Concepts

- The rule goes in the signature.
- `requires` and the short form.
- The error points at the rule.

## idea.md

```md
# Concepts
- A concept is a predicate on types, evaluated at compile time: `std::integral<T>`, `std::floating_point<T>`.
- It goes in as `template <std::integral T>`, in a `requires` clause, or in the short form `void f(std::integral auto x)`.
- You can define your own: `concept Name = requires(T t) { t.area(); };`.
- The library has others, such as `std::regular`: copyable, default constructible and comparable with `==`.
- With a concept, the error says which requirement the type fails, at the call site.
- Compare with the trait bounds of `rust-generics-traits`.
- See cppreference, "Constraints and concepts".
```

## areas.cpp

```cpp
#include <concepts>
#include <print>

template <typename T>
concept HasArea = requires(const T& t) {
    { t.area() } -> std::convertible_to<int>;
};

struct Bed {
    int side;
    int area() const { return side * side; }
};

static void announce(const HasArea auto& thing) { std::println("{}", thing.area()); }

int main() {
    announce(Bed{3});
    return 0;
}
```

```output
9
```

```notes
14 = "Accepts only types that satisfy the concept."
```

## duplicates.cpp

```cpp
#include <concepts>

struct Badge {
    int number;
};

template <typename T> bool repeated(T a, T b) { return a == b; }

template <std::equality_comparable T> bool repeated_checked(T a, T b) { return a == b; }

int main() {
    repeated(Badge{7}, Badge{7});
    repeated_checked(Badge{7}, Badge{7});
    return 0;
}
```

```output
duplicates.cpp:13:5: error: no matching function for call to 'repeated_checked'
   13 |     repeated_checked(Badge{7}, Badge{7});
      |     ^~~~~~~~~~~~~~~~
duplicates.cpp:9:44: note: candidate template ignored: constraints not satisfied [with T = Badge]
    9 | template <std::equality_comparable T> bool repeated_checked(T a, T b) { return a == b; }
      |                                            ^
duplicates.cpp:9:11: note: because 'Badge' does not satisfy 'equality_comparable'
    9 | template <std::equality_comparable T> bool repeated_checked(T a, T b) { return a == b; }
      |           ^
$LLVM/bin/../include/c++/v1/__concepts/equality_comparable.h:39:31: note: because '__weakly_equality_comparable_with<Badge, Badge>' evaluated to false
   39 | concept equality_comparable = __weakly_equality_comparable_with<_Tp, _Tp>;
      |                               ^
$LLVM/bin/../include/c++/v1/__concepts/equality_comparable.h:32:13: note: because '__t == __u' would be invalid: invalid operands to binary expression ('const __libcpp_remove_reference_t<Badge>' (aka 'const Badge') and 'const __libcpp_remove_reference_t<Badge>' (aka 'const Badge'))
   32 |       { __t == __u } -> __boolean_testable;
      |             ^
duplicates.cpp:7:58: error: invalid operands to binary expression ('Badge' and 'Badge')
    7 | template <typename T> bool repeated(T a, T b) { return a == b; }
      |                                                        ~ ^  ~
duplicates.cpp:12:5: note: in instantiation of function template specialization 'repeated<Badge>' requested here
   12 |     repeated(Badge{7}, Badge{7});
      |     ^
2 errors generated.
```

```notes
7 = "No rule: the error is inside the body."
9 = "With the rule: the error is at the call and names the concept."
```

## trap_bill.cpp

{{quiz:c3-trap-1}}

## incident_compile.log

{{quiz:c3-incident-1}}

# constexpr and consteval

- Computed at compile time.
- `constexpr` may, `consteval` must.
- Ready-made tables.

## idea.md

```md
# constexpr and consteval
- A `constexpr` function may run at compile time or at run time, depending on the use.
- It runs at compile time when the result is demanded there: in a `constexpr` variable, a `std::array` size, a `static_assert`.
- A `consteval` function can only be called with values known at compile time.
- A `constexpr` table comes ready in the binary, with no cost at startup.
- See cppreference, "constexpr specifier".
```

## table_of_squares.cpp

```cpp
#include <array>
#include <cstddef>
#include <print>

static constexpr std::array<int, 5> squares() {
    std::array<int, 5> table{};
    for (std::size_t i = 0; i < table.size(); i++) {
        table[i] = static_cast<int>(i * i);
    }
    return table;
}

int main() {
    constexpr auto ready = squares();
    static_assert(ready[4] == 16);
    std::println("{}", ready[3]);
    return 0;
}
```

```output
9
```

```notes
15 = "Checked at compile time."
```

## incident_startup.log

{{quiz:c4-incident-1}}

# Variadic templates

- Any number of arguments.
- `...` is a pack.
- A fold joins them all.

## idea.md

```md
# Variadic templates
- `template <typename... Ts>` accepts zero or more types; together they are a pack.
- A fold expression applies an operator across the whole pack: `(args + ...)`.
- `sizeof...(args)` says how many elements the pack has.
- A fold over the comma operator does something for each argument, in order.
```

## roll_call.cpp

```cpp
#include <print>

template <typename... Ts> void roll_call(const Ts&... names) {
    std::println("{} present", sizeof...(names));
    (std::println("- {}", names), ...);
}

int main() {
    roll_call("Lia", "Roy", 7);
    return 0;
}
```

```output
3 present
- Lia
- Roy
- 7
```

```notes
5 = "One `println` per argument, left to right."
```
