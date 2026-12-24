+++
title = "Strings and buffers"
npc = "Master Lia Cordel"
hello = [
  "A C string is a cord with a knot at the end. Without the knot, nobody knows where to stop.",
  "Let's measure the cord before winding it on the spool.",
]
after = "Well tied. Before you copy, ask if it fits."

[techniques.c-snprintf-and-check-truncation]
name = "`snprintf` and check for truncation"
desc = "Build text with the buffer size and compare the return with that size before using the result."

[techniques.c-never-a-user-string-as-format]
name = "Never a user string as a format"
desc = "The format is always your own literal; what comes from outside goes in as a `%s` argument."

[techniques.c-memmove-for-overlapping-regions]
name = "`memmove` when regions may overlap"
desc = "Shifting data inside one buffer calls for `memmove`; `memcpy` is only valid for separate areas."

+++

# What a string is

- It is a `char` array ending in `'\0'`.
- `strlen` walks to that byte.
- The terminator takes a place.

## idea.md

```md
# What a string is
- A string is a run of `char` with a zero byte, `'\0'`, marking the end.
- The literal `"ping"` takes 5 bytes: four letters and the terminator.
- `strlen` counts the bytes before the `'\0'`, walking one by one. Calling it on every pass of a loop repeats that walk.
- `sizeof` of a `char` array measures the array, including whatever is left after the terminator.
- The same idea in Rust is `String`, which stores the length instead of a terminator.
```

## length.c

```c
#include <stdio.h>
#include <string.h>

int main(void) {
    char word[] = "tower";
    printf("%zu %zu\n", strlen(word), sizeof word);
    word[2] = '\0';
    printf("%s %zu\n", word, strlen(word));
    return 0;
}
```

```output
5 6
to 2
```

```notes
7 = "A zero in the middle shortens the string, not the array."
```

# Buffer overflow

- `strcpy` does not know the destination's size.
- `strncpy` may leave no terminator.
- ASan shows the overflow.

## idea.md

```md
# Buffer overflow
- `strcpy(dst, src)` copies up to the `'\0'` of `src`, whether or not it fits in `dst`.
- `strcat` finds the end of `dst` and carries on from there, with the same risk.
- `strncpy` caps the bytes, but writes no `'\0'` when the source does not fit: the result is not a string.
- The destination needs `strlen(src) + 1` bytes.
- See SEI CERT C, `STR31-C`.
```

## tight.c

```c
#include <stdio.h>
#include <string.h>

int main(void) {
    char tag[4];
    const char* name = "dragon";
    printf("copying\n");
    strcpy(tag, name);
    printf("%s\n", tag);
    return 0;
}
```

```output
copying
=================================================================
==N==ERROR: AddressSanitizer: stack-buffer-overflow on address 0x0 at pc 0x0 bp 0x0 sp 0x0
WRITE of size 7 at 0x0 thread T0
    #0 0x0 in strcpy /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_interceptors.cpp:642:5
    #1 0x0 in main tight.c:8:5
    ...

Address 0x0 is located in stack of thread T0 at offset 36 in frame
    #0 0x0 in main tight.c:4

  This frame has 1 object(s):
    [32, 36) 'tag' (line 5) <== Memory access at offset 36 overflows this variable
HINT: this may be a false positive if your program uses some custom stack unwind mechanism, swapcontext or vfork
      (longjmp and C++ exceptions *are* supported)
SUMMARY: AddressSanitizer: stack-buffer-overflow tight.c:8:5 in main
```

```notes
8 = "Seven bytes into a space of four."
```

## no_end.c

```c
#include <stdio.h>
#include <string.h>

int main(void) {
    char tag[4];
    strncpy(tag, "dragon", sizeof tag);
    bool ended = memchr(tag, '\0', sizeof tag) != nullptr;
    printf("has end: %d\n", ended);
    return 0;
}
```

```output
has end: 0
```

```notes
7 = "`memchr` looks for the zero only within the four bytes."
```

## trap_username.c

{{quiz:c2-trap-1}}

## incident_header.log

{{quiz:c2-incident-1}}

# `snprintf` and truncation

- It takes the destination size.
- It returns what the full text would need.
- Compare before trusting it.

## idea.md

```md
# `snprintf` and truncation
- `snprintf(dst, n, ...)` writes at most `n - 1` characters and always closes with `'\0'` when `n` is above zero.
- The return is the length the complete text would have, not counting the terminator; it is negative on error.
- The text was cut when the return is greater than or equal to `n`.
- Cut text is different text: half a path or half a command points at something else.
- See cppreference, "snprintf".
```

## label.c

```c
#include <stdio.h>

int main(void) {
    char label[10];
    int need = snprintf(label, sizeof label, "%s-%d", "server", 12345);
    bool cut = need >= (int)sizeof label;
    printf("%s needed=%d cut=%d\n", label, need, cut);
    return 0;
}
```

```output
server-12 needed=12 cut=1
```

```notes
5 = "Twelve characters wanted, nine kept."
```

## incident_cleanup.log

{{quiz:c3-incident-1}}

# Copies, lengths and formats

- `memmove` accepts overlap.
- A length from outside gets checked.
- The format is always a literal.

## idea.md

```md
# Copies, lengths and formats
- `memcpy(dst, src, n)` requires areas that do not overlap; if they do, the behavior is undefined.
- `memmove` does the same copy and also works when the areas cross.
- A length read from input is checked against the destination before any copy.
- `printf(text)` uses `text` as the format: every `%` inside it becomes an order, and `%p` or `%s` read what was never passed.
- Write `printf("%s", text)`. The `-Wformat-security` warning points at the mistake.
- See SEI CERT C, `FIO30-C`, and cppreference, "memmove".
```

## shift.c

```c
#include <stdio.h>
#include <string.h>

int main(void) {
    char queue[] = "abcdef";
    memmove(queue + 2, queue, 4);
    printf("%s\n", queue);
    return 0;
}
```

```output
ababcd
```

```notes
6 = "Source and destination cross on two bytes."
```

## format_warning.c

```c
#include <stdio.h>

static void record(const char* message) { printf(message); }

int main(void) {
    record("ready\n");
    return 0;
}
```

```output
format_warning.c:3:50: warning: format string is not a string literal (potentially insecure) [-Wformat-security]
    3 | static void record(const char* message) { printf(message); }
      |                                                  ^~~~~~~
format_warning.c:3:50: note: treat the string as an argument to avoid this
    3 | static void record(const char* message) { printf(message); }
      |                                                  ^
      |                                                  "%s",
1 warning generated.
```

```notes
3 = "It works with this text, and invites trouble with the next."
```

## incident_nickname.log

{{quiz:c4-incident-1}}

# Bytes and letters

- `char` is a byte, not a letter.
- In UTF-8 one letter may take several.
- Cutting by byte may split a letter.

## idea.md

```md
# Bytes and letters
- In UTF-8 an ASCII character takes 1 byte; the others take 2 to 4.
- `strlen` returns bytes, not letters.
- Continuation bytes start with the bits `10`; counting the others counts code points.
- In C the code can write those bytes with `\xNN`, which keeps the file in ASCII.
```

## letters.c

```c
#include <stdio.h>
#include <string.h>

int main(void) {
    const char* name = "Jo\xc3\xa3o";
    int letters = 0;
    for (const char* p = name; *p != '\0'; p++) {
        if ((*p & 0xC0) != 0x80) {
            letters++;
        }
    }
    printf("%zu bytes, %d letters\n", strlen(name), letters);
    return 0;
}
```

```output
5 bytes, 4 letters
```

```notes
8 = "Only the byte that starts a character counts."
```
