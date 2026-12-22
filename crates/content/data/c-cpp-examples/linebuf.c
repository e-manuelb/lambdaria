/* Linked into every program the runner runs (ADR 034, "C and C++"). A
 * terminal shows stdout line by line; the runner reads it through a file,
 * where the C library keeps it in a buffer that is lost when a sanitizer or a
 * signal ends the program. This makes stdout line buffered, as in a terminal,
 * so the recorded output is what a reader sees. */
#include <stdio.h>

__attribute__((constructor)) static void lambdaria_line_buffer(void) {
    setvbuf(stdout, NULL, _IOLBF, 0);
}
