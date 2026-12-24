+++
title = "Error codes and cleanup"
npc = "Master Rute Faxina"
hello = [
  "In the workshop, nobody leaves before putting the tools back, even when the job goes wrong.",
  "First we read what failed. Then we tidy up.",
]
after = "Bench clear. Every way out of a function now passes by the broom."

[techniques.c-save-errno-first]
name = "Save `errno` first"
desc = "After a call reports failure, copy `errno` to a local before calling anything else."

[techniques.c-check-fclose-on-writes]
name = "Check `fclose` after writing"
desc = "A written file is only done when `fclose` returns 0: the last bytes may fail to leave the buffer there."

[techniques.c-release-through-one-exit]
name = "Release through one exit"
desc = "Jump to labels at the end of the function that release resources in the reverse order of acquisition."

+++

# Return codes

- The return value says whether it worked.
- The result travels through a pointer.
- The caller checks every time.

## idea.md

```md
# Return codes
- C has no exceptions: a function that may fail says so in its return value.
- When the return is taken by the status, the result goes out through a pointer parameter, an "out-parameter".
- Write to it only on success, after every check passed.
- An `enum` gives each failure a name, and the caller can react to each one.
- See SEI CERT C, `ERR33-C`.
```

## parse_port.c

```c
#include <stdio.h>
#include <stdlib.h>

enum port_error { PORT_OK, PORT_NOT_A_NUMBER, PORT_OUT_OF_RANGE };

static enum port_error parse_port(const char* text, int* port) {
    char* end = nullptr;
    long value = strtol(text, &end, 10);
    if (end == text || *end != '\0') {
        return PORT_NOT_A_NUMBER;
    }
    if (value < 1 || value > 65535) {
        return PORT_OUT_OF_RANGE;
    }
    *port = (int)value;
    return PORT_OK;
}

int main(void) {
    const char* inputs[] = {"8080", "80x", "70000"};
    for (int i = 0; i < 3; i++) {
        int port = 0;
        enum port_error error = parse_port(inputs[i], &port);
        printf("%s: error %d, port %d\n", inputs[i], error, port);
    }
    return 0;
}
```

```output
8080: error 0, port 8080
80x: error 1, port 0
70000: error 2, port 0
```

```notes
15 = "The only write to `port`, reached after both checks."
```

# errno and messages

- `errno` holds the reason of some failures.
- `strerror` turns it into text.
- Read it at once.

## idea.md

```md
# errno and messages
- Many library and system calls report failure in the return value and leave the reason in `errno`.
- `errno` means something only right after such a failure. A call that works is not obliged to clear it.
- Any later call may change it, even a successful `printf`: copy it to a local first.
- `strerror(code)` gives the text; `perror("open")` writes your text plus that message to `stderr`.
- `strtol` answers a number that is too big with a limit value and sets `errno` to `ERANGE`.
- A short read is not always a failure: `feof` and `ferror` tell the end of a stream from an error.
- See cppreference, "errno".
```

## open_missing.c

```c
#include <errno.h>
#include <stdio.h>
#include <string.h>

int main(void) {
    FILE* config = fopen("missing.conf", "r");
    if (config == nullptr) {
        int cause = errno;
        puts("open failed");
        printf("%s (ENOENT: %d)\n", strerror(cause), cause == ENOENT);
        return 0;
    }
    fclose(config);
    return 0;
}
```

```output
open failed
No such file or directory (ENOENT: 1)
```

```notes
8 = "Saved before `puts`, which is also a library call."
```

## incident_rates.log

{{quiz:c2-incident-1}}

# Files and fclose

- Writes go to a buffer first.
- `fclose` sends what is left.
- So `fclose` can fail.

## idea.md

```md
# Files and fclose
- `fopen` returns `nullptr` on failure; every stream you open needs one `fclose`.
- `fwrite` returns how many items it took, and `fputs` returns `EOF` on failure.
- The stream keeps data in a buffer: an accepted write may still be only in memory.
- `fclose` flushes the buffer, so it is where a full disk often shows up. It returns `EOF` then, and the stream is gone anyway.
- On Linux, `/dev/full` behaves as a disk with no room left.
- See cppreference, "fclose".
```

## save_total.c

```c
#include <errno.h>
#include <stdio.h>
#include <string.h>

static bool save_total(const char* path) {
    FILE* out = fopen(path, "w");
    if (out == nullptr) {
        return false;
    }
    int written = fputs("total=42\n", out);
    printf("fputs accepted: %d\n", written != EOF);
    if (fclose(out) != 0) {
        printf("fclose failed: %s\n", strerror(errno));
        return false;
    }
    return written != EOF;
}

int main(void) {
    printf("saved: %d\n", save_total("/dev/full"));
    printf("saved: %d\n", save_total("total.txt"));
    return 0;
}
```

```output
fputs accepted: 1
fclose failed: No space left on device
saved: 0
fputs accepted: 1
saved: 1
```

```notes
12 = "The first time, only this line finds out that nothing was stored."
```

## incident_export.log

{{quiz:c3-incident-1}}

# goto cleanup

- One label per resource.
- Release in reverse order.
- One way out.

## idea.md

```md
# goto cleanup
- A function with several resources has several ways to fail, and each must release what was already taken.
- Put the releases at the end, under labels, in the reverse order of acquisition.
- A failure jumps to the label that matches what it already holds; success falls through all of them.
- An early `return` in the middle skips the labels: what was taken stays taken. LeakSanitizer reports the lost memory.
- `free(nullptr)` does nothing, but `fclose(nullptr)` is not allowed.
```

## count_bytes.c

```c
#include <stdio.h>
#include <stdlib.h>

static bool count_bytes(const char* path) {
    bool ok = false;
    char* buffer = malloc(64);
    if (buffer == nullptr) {
        goto done;
    }
    FILE* input = fopen(path, "r");
    if (input == nullptr) {
        goto free_buffer;
    }
    size_t count = fread(buffer, 1, 64, input);
    if (ferror(input)) {
        goto close_input;
    }
    printf("read %zu bytes\n", count);
    ok = true;
close_input:
    puts("close file");
    fclose(input);
free_buffer:
    puts("free buffer");
    free(buffer);
done:
    return ok;
}

int main(void) {
    FILE* seed = fopen("note.txt", "w");
    if (seed == nullptr) {
        return 1;
    }
    fputs("oak\n", seed);
    if (fclose(seed) != 0) {
        return 1;
    }
    printf("ok: %d\n", count_bytes("note.txt"));
    printf("ok: %d\n", count_bytes("absent.txt"));
    return 0;
}
```

```output
read 4 bytes
close file
free buffer
ok: 1
free buffer
ok: 0
```

```notes
12 = "The file never opened, so the jump lands after the `fclose`."
```

## lost_line.c

```c
#include <stdio.h>
#include <stdlib.h>

static bool greet(const char* name) {
    char* line = malloc(64);
    if (line == nullptr) {
        return false;
    }
    if (name[0] == '\0') {
        return false;
    }
    snprintf(line, 64, "hi, %s", name);
    puts(line);
    free(line);
    return true;
}

int main(void) {
    greet("ana");
    greet("");
    return 0;
}
```

```output
hi, ana

=================================================================
==N==ERROR: LeakSanitizer: detected memory leaks

Direct leak of 64 byte(s) in 1 object(s) allocated from:
    #0 0x0 in malloc /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:109:3
    #1 0x0 in greet lost_line.c:5:18
    #2 0x0 in main lost_line.c:20:5
    ...

SUMMARY: AddressSanitizer: 64 byte(s) leaked in 1 allocation(s).
```

```notes
10 = "This exit forgets `line`."
```

## trap_batch.c

{{quiz:c4-trap-1}}

## incident_descriptors.log

{{quiz:c4-incident-1}}

# Where the pattern stops

- Every user repeats the steps.
- The compiler checks none of them.
- C++ ties release to the object.

## idea.md

```md
# Where the pattern stops
- `goto cleanup` works, but each function that uses a resource writes the release again.
- A new early `return`, added months later, leaks in silence: C does not link an `open` to its `close`.
- `exit` ends the program from inside the function: no line below it runs.
- C++ lets the type say how it is released, and runs that code by itself. That is the next master.
```

## journal.c

```c
#include <stdio.h>

struct journal {
    int lines;
};

static void journal_open(struct journal* log) {
    log->lines = 0;
    puts("open");
}

static void journal_close(const struct journal* log) { printf("close, lines: %d\n", log->lines); }

static bool record_sale(int amount) {
    struct journal log;
    journal_open(&log);
    bool ok = false;
    if (amount <= 0) {
        goto done;
    }
    log.lines++;
    ok = true;
done:
    journal_close(&log);
    return ok;
}

static bool record_refund(int amount) {
    struct journal log;
    journal_open(&log);
    bool ok = false;
    if (amount >= 0) {
        goto done;
    }
    log.lines++;
    ok = true;
done:
    journal_close(&log);
    return ok;
}

int main(void) {
    record_sale(30);
    record_refund(30);
    return 0;
}
```

```output
open
close, lines: 1
open
close, lines: 0
```

```notes
24 = "Written here, and again in the next function."
```
