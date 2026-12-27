+++
title = "Sockets and file descriptors"
npc = "Master Tito Tomada"
hello = [
  "Everything that goes in or out of a program here passes through a small number.",
  "Learn who holds that number and you know who must give it back.",
]
after = "Every plug has an owner now, and none waits for a voice that will never come."

[techniques.c-close-every-descriptor]
name = "Close every descriptor on every path"
desc = "Give each descriptor one owner, and make every exit of that function close it."

[techniques.c-loop-until-every-byte]
name = "Loop until every byte is read or written"
desc = "One `read` or `write` may move only part of the data: keep the count and call again."

[techniques.c-retry-on-eintr]
name = "Retry on `EINTR`"
desc = "A call cut short by a signal before moving data fails with `EINTR`: call it again, and only for that error."

[techniques.c-timeout-on-every-socket]
name = "A timeout on every socket"
desc = "Set `SO_RCVTIMEO` and `SO_SNDTIMEO`, so a silent peer cannot hold a thread forever."

+++

# File descriptors

- A descriptor is a small number.
- Each open one costs a slot.
- You give it back with `close`.

## idea.md

```md
# File descriptors
- To a Linux program, files, pipes, sockets and the terminal are all reached through a file descriptor, an `int`.
- `open`, `socket`, `pipe` and `accept` hand out the lowest free number. 0, 1 and 2 are usually input, output and errors.
- `close(fd)` frees the number, and the next open may take it. A closed number must not be used again.
- A process has a limit of open descriptors (`ulimit -n`). Each one not closed stays until the process ends.
- `ls /proc/<pid>/fd` lists what a running process holds.
- See it in Lambdaria: there is no C code. Compare `crates/server/src/ws.rs`, which handles WebSocket connections on Tokio's event loop.
- See POSIX, `socket`, `accept`, `read` and `poll`, and man7, "epoll(7)".
```

## descriptors.c

```c
#define _POSIX_C_SOURCE 200809L
#include <fcntl.h>
#include <stdio.h>
#include <unistd.h>

static int count_open(void) {
    int count = 0;
    for (int fd = 0; fd < 64; fd++) {
        if (fcntl(fd, F_GETFD) != -1) {
            count++;
        }
    }
    return count;
}

int main(void) {
    int before = count_open();
    int first = open("/dev/null", O_RDONLY);
    int second = open("/dev/null", O_RDONLY);
    if (first < 0 || second < 0) {
        return 1;
    }
    printf("second is first + %d\n", second - first);
    printf("open now: +%d\n", count_open() - before);
    close(first);
    int third = open("/dev/null", O_RDONLY);
    printf("number reused: %d\n", third == first);
    close(second);
    close(third);
    printf("left open: %d\n", count_open() - before);
    return 0;
}
```

```output
second is first + 1
open now: +2
number reused: 1
left open: 0
```

```notes
9 = "`F_GETFD` fails for a number that is not open."
25 = "The number is free from this line on."
```

## leak.c

```c
#define _POSIX_C_SOURCE 200809L
#include <dirent.h>
#include <fcntl.h>
#include <stdio.h>
#include <unistd.h>

static int count_open_fds(void) {
    DIR* folder = opendir("/proc/self/fd");
    if (folder == nullptr) {
        return -1;
    }
    int total = 0;
    while (readdir(folder) != nullptr) {
        total++;
    }
    closedir(folder);
    return total;
}

int main(void) {
    int before = count_open_fds();
    int held[5];
    for (int i = 0; i < 5; i++) {
        held[i] = open("/dev/null", O_RDONLY);
    }
    printf("open after 5 opens: %d\n", count_open_fds() - before);
    for (int i = 0; i < 2; i++) {
        close(held[i]);
    }
    printf("left open after 2 closes: %d\n", count_open_fds() - before);
    for (int i = 2; i < 5; i++) {
        close(held[i]);
    }
    printf("open after closing all: %d\n", count_open_fds() - before);
    return 0;
}
```

```output
open after 5 opens: 5
left open after 2 closes: 3
open after closing all: 0
```

```notes
8 = "Every entry of this folder is one open descriptor, plus `.` and `..`: compare before and after."
```

## incident_proxy.log

{{quiz:c1-incident-1}}

# A TCP server

- Bind, listen, accept.
- Port 0 asks for any free port.
- `accept` gives a new descriptor.

## idea.md

```md
# A TCP server
- `socket(AF_INET, SOCK_STREAM, 0)` creates a TCP socket.
- `bind` gives it an address and a port; `listen` turns it into one that receives connections.
- Ports and addresses go in network byte order: `htons` for 16 bits, `htonl` for 32 bits.
- Port 0 lets the system choose a free one, and `getsockname` tells which.
- `accept` waits and returns a **new** descriptor for that client. The listening one keeps receiving others.
- The client calls `connect`. After that, `send` and `recv` move bytes in both directions.
- `MSG_NOSIGNAL` makes a `send` to a closed peer return an error instead of killing the process with `SIGPIPE`.
```

## greeting.c

```c
#define _POSIX_C_SOURCE 200809L
#include <netinet/in.h>
#include <pthread.h>
#include <stdio.h>
#include <sys/socket.h>
#include <unistd.h>

static void* greet(void* arg) {
    int listener = *(int*)arg;
    int client = accept(listener, nullptr, nullptr);
    if (client >= 0) {
        if (send(client, "welcome\n", 8, MSG_NOSIGNAL) != 8) {
            puts("send failed");
        }
        close(client);
    }
    return nullptr;
}

int main(void) {
    int listener = socket(AF_INET, SOCK_STREAM, 0);
    struct sockaddr_in address = {.sin_family = AF_INET};
    address.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    address.sin_port = htons(0);
    socklen_t size = sizeof address;
    if (listener < 0 || bind(listener, (struct sockaddr*)&address, size) != 0 ||
        listen(listener, 8) != 0 || getsockname(listener, (struct sockaddr*)&address, &size) != 0) {
        return 1;
    }
    pthread_t server;
    if (pthread_create(&server, nullptr, greet, &listener) != 0) {
        return 1;
    }
    int socket_fd = socket(AF_INET, SOCK_STREAM, 0);
    if (connect(socket_fd, (struct sockaddr*)&address, size) != 0) {
        return 1;
    }
    char chunk[32];
    ssize_t n;
    while ((n = recv(socket_fd, chunk, sizeof chunk, 0)) > 0) {
        fwrite(chunk, 1, (size_t)n, stdout);
    }
    puts(n == 0 ? "server closed" : "recv failed");
    pthread_join(server, nullptr);
    close(socket_fd);
    close(listener);
    return 0;
}
```

```output
welcome
server closed
```

```notes
24 = "Port 0: any free port on the loopback address."
40 = "`recv` returns 0 when the other side has closed."
```

# Partial reads and signals

- A call may move less than asked.
- 0 means the other side closed.
- A signal can cut a call short.

## idea.md

```md
# Partial reads and signals
- TCP carries a stream of bytes, not messages: one `write` may arrive in several `read`s, and two may arrive in one.
- `read` returns what is there, up to the size asked. `write` may also take only part of your buffer.
- To get an exact amount, loop and add up the counts. 0 means no more data will come.
- A signal handled while a call waits makes it fail with `EINTR`, when nothing was moved yet. Nothing is broken: try again.
- Text protocols mark the end of each message, often with a newline, which `memchr` can look for among the bytes received.
- The `SA_RESTART` flag of `sigaction` restarts some calls by itself, not all of them.
```

## read_all.c

```c
#define _POSIX_C_SOURCE 200809L
#include <errno.h>
#include <stdio.h>
#include <sys/socket.h>
#include <unistd.h>

static bool read_exact(int fd, char* out, size_t wanted) {
    size_t got = 0;
    while (got < wanted) {
        ssize_t n = read(fd, out + got, wanted - got);
        if (n == 0) {
            return false;
        }
        if (n < 0) {
            if (errno == EINTR) {
                continue;
            }
            return false;
        }
        printf("read gave %zd\n", n);
        got += (size_t)n;
    }
    return true;
}

int main(void) {
    int ends[2];
    if (socketpair(AF_UNIX, SOCK_STREAM, 0, ends) != 0 || write(ends[0], "ORDER-77", 8) != 8) {
        return 1;
    }
    char text[100] = {0};
    printf("asked 100, got %zd\n", read(ends[1], text, sizeof text - 1));
    if (write(ends[0], "PAID", 4) != 4) {
        return 1;
    }
    close(ends[0]);
    char code[7] = {0};
    printf("complete: %d\n", read_exact(ends[1], code, 6));
    printf("kept: %s\n", code);
    close(ends[1]);
    return 0;
}
```

```output
asked 100, got 8
read gave 4
complete: 0
kept: PAID
```

```notes
16 = "Only `EINTR` is retried."
32 = "A count smaller than asked is normal."
```

## write_all.c

```c
#define _POSIX_C_SOURCE 200809L
#include <errno.h>
#include <fcntl.h>
#include <pthread.h>
#include <stdio.h>
#include <sys/socket.h>
#include <unistd.h>

static char data[1 << 22];
static size_t arrived;

static void* drain(void* arg) {
    int fd = *(int*)arg;
    char chunk[4096];
    ssize_t n;
    while ((n = read(fd, chunk, sizeof chunk)) > 0) {
        arrived += (size_t)n;
    }
    return nullptr;
}

static bool write_all(int fd, const char* from, size_t size) {
    size_t sent = 0;
    while (sent < size) {
        ssize_t n = write(fd, from + sent, size - sent);
        if (n < 0 && errno == EINTR) {
            continue;
        }
        if (n < 0) {
            return false;
        }
        sent += (size_t)n;
    }
    return true;
}

int main(void) {
    int ends[2];
    if (socketpair(AF_UNIX, SOCK_STREAM, 0, ends) != 0 ||
        fcntl(ends[0], F_SETFL, O_NONBLOCK) != 0) {
        return 1;
    }
    ssize_t first = write(ends[0], data, sizeof data);
    if (first < 0 || fcntl(ends[0], F_SETFL, 0) != 0) {
        return 1;
    }
    printf("one write took it all: %d\n", (size_t)first == sizeof data);
    pthread_t reader;
    if (pthread_create(&reader, nullptr, drain, &ends[1]) != 0) {
        return 1;
    }
    bool ok = write_all(ends[0], data + first, sizeof data - (size_t)first);
    close(ends[0]);
    pthread_join(reader, nullptr);
    close(ends[1]);
    printf("everything arrived: %d\n", ok && arrived == sizeof data);
    return 0;
}
```

```output
one write took it all: 0
everything arrived: 1
```

```notes
43 = "Without blocking (`O_NONBLOCK`), a `write` larger than the free space takes what fits and says how much."
```

## interrupted.c

```c
#define _POSIX_C_SOURCE 200809L
#include <errno.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

static int pipe_ends[2];

static void on_alarm(int signal_number) {
    (void)signal_number;
    ssize_t n = write(pipe_ends[1], "x", 1);
    (void)n;
}

int main(void) {
    struct sigaction action = {.sa_handler = on_alarm};
    if (pipe(pipe_ends) != 0 || sigaction(SIGALRM, &action, nullptr) != 0) {
        return 1;
    }
    char byte = 0;
    alarm(1);
    ssize_t n = read(pipe_ends[0], &byte, 1);
    printf("first read: %zd (%s)\n", n, n < 0 ? strerror(errno) : "ok");
    n = read(pipe_ends[0], &byte, 1);
    printf("second read: %zd, got %c\n", n, byte);
    close(pipe_ends[0]);
    close(pipe_ends[1]);
    return 0;
}
```

```output
first read: -1 (Interrupted system call)
second read: 1, got x
```

```notes
22 = "The signal arrives while `read` is waiting."
```

## trap_order.c

{{quiz:c3-trap-1}}

## incident_report.log

{{quiz:c3-incident-1}}

# Timeouts

- A blocking call may wait forever.
- `SO_RCVTIMEO` sets a limit.
- The limit ends as `EAGAIN`.

## idea.md

```md
# Timeouts
- By default `recv` waits until data comes or the connection ends. A peer that vanishes may never end it.
- `SO_RCVTIMEO` limits how long one `recv` waits, and `SO_SNDTIMEO` does the same for `send`. Both take a `struct timeval`.
- When the time runs out with nothing moved, the call returns -1 with `errno` set to `EAGAIN` or `EWOULDBLOCK`.
- The limit belongs to one call, not to a whole message.
- A server usually closes the connection that timed out, and frees the thread.
```

## silent_client.c

```c
#define _POSIX_C_SOURCE 200809L
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/time.h>
#include <unistd.h>

int main(void) {
    int ends[2];
    if (socketpair(AF_UNIX, SOCK_STREAM, 0, ends) != 0) {
        return 1;
    }
    struct timeval limit = {.tv_sec = 0, .tv_usec = 200'000};
    if (setsockopt(ends[1], SOL_SOCKET, SO_RCVTIMEO, &limit, sizeof limit) != 0) {
        return 1;
    }
    char request[64];
    ssize_t n = recv(ends[1], request, sizeof request, 0);
    if (n < 0 && (errno == EAGAIN || errno == EWOULDBLOCK)) {
        printf("gave up: %s\n", strerror(errno));
    }
    close(ends[0]);
    close(ends[1]);
    return 0;
}
```

```output
gave up: Resource temporarily unavailable
```

```notes
14 = "200,000 microseconds, a fifth of a second."
```

## incident_workers.log

{{quiz:c4-incident-1}}

# poll and epoll

- One thread can watch many.
- `poll` says which are ready.
- `epoll` scales better.

## idea.md

```md
# poll and epoll
- A thread per connection is simple, but thousands of waiting threads are expensive.
- `poll` takes a list of descriptors and the events wanted, and sleeps until one is ready or the time, in milliseconds, is over.
- It returns how many are ready, 0 on time-out, -1 on error. Each entry's `revents` says what happened.
- `epoll`, Linux only, keeps the list in the kernel, so each wait does not resend it.
- This "wait, then handle what is ready" loop is the base of every event loop, including Tokio's.
```

## two_sources.c

```c
#define _POSIX_C_SOURCE 200809L
#include <poll.h>
#include <stdio.h>
#include <unistd.h>

int main(void) {
    int orders[2];
    int admin[2];
    if (pipe(orders) != 0 || pipe(admin) != 0 || write(admin[1], "stop", 4) != 4) {
        return 1;
    }
    struct pollfd sources[] = {
        {.fd = orders[0], .events = POLLIN},
        {.fd = admin[0], .events = POLLIN},
    };
    int ready = poll(sources, 2, 1000);
    printf("ready: %d\n", ready);
    for (int i = 0; i < 2; i++) {
        printf("source %d: %s\n", i, (sources[i].revents & POLLIN) != 0 ? "has data" : "quiet");
    }
    close(orders[0]);
    close(orders[1]);
    close(admin[0]);
    close(admin[1]);
    return 0;
}
```

```output
ready: 1
source 0: quiet
source 1: has data
```

```notes
16 = "Waits at most one second, but data is already there."
```
