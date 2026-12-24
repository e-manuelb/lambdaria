+++
title = "Structs, enums and macros"
npc = "Master Otto Molde"
hello = [
  "Every piece that leaves my forge comes out of a mould. Choose the mould well.",
  "Let's group data, name the choices and keep an eye on the text the preprocessor rewrites.",
]
after = "Well cast. Let the compiler check the mould for you."

[techniques.c-designated-initializers]
name = "Name the fields you initialize"
desc = "`{.name = value}` keeps working when fields are added or reordered; what you leave out is zero."

[techniques.c-switch-on-enum-without-default]
name = "No `default` in a `switch` over an `enum`"
desc = "With every case spelled out, `-Wswitch` points at the switch when the `enum` gains a value."

[techniques.c-static-inline-over-macros]
name = "A `static inline` function instead of a function-like macro"
desc = "A function evaluates each argument once and keeps precedence; a macro only pastes text."
+++

# Structs

- A `struct` groups fields.
- A `struct` is copied like any value.
- A pointer reaches the original.

## ideia.md

```md
# Structs
- `struct Room { int width; int height; };` declares a type, and `.` reads a field.
- A designated initializer names the fields: `{.width = 4}`. Fields you do not name start at zero.
- Assigning a `struct` or passing it to a function copies every field.
- To change the original, pass its address with `&`; inside the function, `->` reaches a field through the pointer.
- See the C23 standard, "Structure and union specifiers".
```

```notes
3 = "An initializer with no names depends on the order of the fields."
```

## room.c

```c
#include <stdio.h>

struct Room {
    int width;
    int height;
    int torches;
};

static void widen(struct Room room) { room.width += 1; }

static void light(struct Room* room) { room->torches += 1; }

int main(void) {
    struct Room hall = {.width = 4, .height = 3};
    widen(hall);
    light(&hall);
    printf("%d %d %d\n", hall.width, hall.height, hall.torches);
    return 0;
}
```

```output
4 3 1
```

```notes
9 = "Changes a copy."
11 = "Changes the caller's struct."
```

## incident_timeout.log

{{quiz:c1-incident-1}}

# Enums and unions

- An `enum` names a set of values.
- `-Wswitch` reports a missing case.
- A tag says which union member is valid.

## ideia.md

```md
# Enums and unions
- `enum Door { OPEN, SHUT };` names integer constants, counting from 0.
- In C23 you may fix the type underneath, as in `enum Door : uint8_t`, and the `enum` takes that size.
- `-Wall` includes `-Wswitch`: a `switch` over an `enum`, with no `default`, warns about a value it does not list.
- A `union` keeps its members in the same memory, so only one holds a value at a time.
- A tagged union is a `struct` with an `enum` saying which member was written; read only that one.
- See the C23 standard, "Enumeration specifiers".
```

```notes
4 = "A `default` case takes every value you did not write."
```

## door.c

```c
#include <stdint.h>
#include <stdio.h>

enum Door : uint8_t { DOOR_OPEN, DOOR_SHUT };

static const char* door_name(enum Door door) {
    switch (door) {
    case DOOR_OPEN:
        return "open";
    case DOOR_SHUT:
        return "shut";
    }
    return "?";
}

int main(void) {
    printf("%s %zu\n", door_name(DOOR_SHUT), sizeof(enum Door));
    return 0;
}
```

```output
shut 1
```

```notes
4 = "One byte instead of the usual four."
```

## missing_case.c

```c
enum Tool { TOOL_PICK, TOOL_ROPE, TOOL_LAMP };

static int weight(enum Tool tool) {
    switch (tool) {
    case TOOL_PICK:
        return 5;
    case TOOL_ROPE:
        return 2;
    }
    return 0;
}

int main(void) { return weight(TOOL_PICK) - 5; }
```

```output
missing_case.c:4:13: warning: enumeration value 'TOOL_LAMP' not handled in switch [-Wswitch]
    4 |     switch (tool) {
      |             ^~~~
missing_case.c:4:13: note: add missing switch cases
    4 |     switch (tool) {
      |             ^
    5 |     case TOOL_PICK:
    6 |         return 5;
    7 |     case TOOL_ROPE:
    8 |         return 2;
    9 |     }
1 warning generated.
```

```notes
4 = "The warning names the value that has no case."
```

## event.c

```c
#include <stdio.h>

enum Kind { KIND_HIT, KIND_LOOT };

struct Event {
    enum Kind kind;
    union {
        int damage;
        const char* item;
    };
};

static void show(struct Event event) {
    switch (event.kind) {
    case KIND_HIT:
        printf("hit for %d\n", event.damage);
        break;
    case KIND_LOOT:
        printf("found %s\n", event.item);
        break;
    }
}

int main(void) {
    show((struct Event){.kind = KIND_HIT, .damage = 7});
    show((struct Event){.kind = KIND_LOOT, .item = "a key"});
    return 0;
}
```

```output
hit for 7
found a key
```

```notes
7 = "Unnamed: its members are reached straight from the struct."
```

## incident_status.log

{{quiz:c2-incident-1}}

# Macros

- A macro pastes text before compiling.
- Parentheses protect the expression.
- A function evaluates once.

## ideia.md

```md
# Macros
- `#define SIZE 8` replaces the name with the text, before the compiler sees the code.
- A function-like macro, such as `#define NAME(x) ...`, pastes the argument's text, not its value.
- Precedence applies to the pasted result: wrap each parameter and the whole body in parentheses.
- An argument that appears twice in the body is evaluated twice, side effects included.
- `static inline` functions have types, evaluate each argument once and are usually just as fast.
- See the C23 standard, "Macro replacement".
```

```notes
2 = "The macro knows nothing about types or values."
```

## twice.c

```c
#include <stdio.h>

#define TWICE(x) x + x
#define TWICE_SAFE(x) ((x) + (x))

int main(void) {
    printf("%d %d\n", 10 * TWICE(3), 10 * TWICE_SAFE(3));
    return 0;
}
```

```output
33 60
```

```notes
3 = "`10 * TWICE(3)` becomes `10 * 3 + 3`."
```

## dice.c

```c
#include <stdio.h>

#define SQUARE(x) ((x) * (x))

static inline int square(int x) { return x * x; }

static int rolls = 0;

static int roll(void) {
    rolls += 1;
    return 4;
}

int main(void) {
    int a = SQUARE(roll());
    printf("%d after %d rolls\n", a, rolls);
    int b = square(roll());
    printf("%d after %d rolls\n", b, rolls);
    return 0;
}
```

```output
16 after 2 rolls
16 after 3 rolls
```

```notes
15 = "The call is pasted twice, so it runs twice."
```

## trap_tiles.c

{{quiz:c3-trap-1}}

## incident_damage.log

{{quiz:c3-incident-1}}

# Layout checks

- `typedef` gives a type another name.
- `static_assert` checks at compile time.
- The compiler may add padding.

## ideia.md

```md
# Layout checks
- `typedef` makes a new name for a type, not a new type.
- `static_assert(condition, "message")` stops the build when the condition is false.
- The compiler leaves gaps (padding) so each field sits on its alignment, so a `struct` can be larger than the sum of its fields.
- `offsetof(Type, field)`, from `<stddef.h>`, gives where a field starts, in bytes.
- See the C23 standard, "Static assertions". Island 8 goes deeper into layout.
```

```notes
2 = "It costs nothing while the program runs."
```

## layout.c

```c
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

typedef struct {
    uint8_t level;
    uint32_t gold;
    uint8_t lives;
} Save;

static_assert(sizeof(Save) == 12, "the save format changed");

int main(void) {
    printf("size %zu\n", sizeof(Save));
    printf("offsets %zu %zu %zu\n", offsetof(Save, level), offsetof(Save, gold),
           offsetof(Save, lives));
    return 0;
}
```

```output
size 12
offsets 0 4 8
```

```notes
11 = "Guards a format that other code depends on."
```

# Extra: X-macros

- One list, many expansions.
- Use macros sparingly.

## ideia.md

```md
# Extra: X-macros
- A list written as `#define LIST X(A) X(B)` can be expanded in several ways.
- Define `X` just before using the list, and `#undef` it right after.
- In a macro, `#name` turns the argument's text into a string.
- The list is the single source: an `enum` and its table of names cannot drift apart.
- Keep this for tables like that; in most code a plain function or array is clearer.
```

```notes
2 = "`#undef` lets the next expansion define `X` again."
```

## colors.c

```c
#include <stdio.h>

#define COLORS X(RED) X(GREEN) X(BLUE)

#define X(name) name,
enum Color { COLORS };
#undef X

#define X(name) #name,
static const char* color_names[] = {COLORS};
#undef X

int main(void) {
    printf("%d %s\n", GREEN, color_names[GREEN]);
    return 0;
}
```

```output
1 GREEN
```

```notes
3 = "The one place where a color is added."
```
