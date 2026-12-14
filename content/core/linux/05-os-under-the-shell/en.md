+++
title = "What the kernel does under the shell"
npc = "Master Gate"
hello = [
  "Every command you type ends at one door, and the kernel keeps the key.",
  "Learn what it does behind that door and the strange nights get shorter.",
]
after = "The shell only asks. The kernel decides, and it leaves a trail."

[techniques.strace-the-errno]
name = "Read the syscall and its errno"
desc = "A program that fails with a vague message still asked the kernel something: strace shows the failed call and the errno that explains it."

[techniques.rss-not-vsz]
name = "RSS, not VSZ"
desc = "The OOM killer weighs the memory a process holds in RAM (RSS). A huge VSZ is address space, not a victim."

[techniques.fsync-before-trust]
name = "Flush before you trust"
desc = "A write that returned is in the page cache, not on disk. Write a temp file, sync it, then rename it over the old one."

[[further_reading]]
title = "Operating Systems: Three Easy Pieces"
author = "Remzi H. Arpaci-Dusseau and Andrea C. Arpaci-Dusseau"
chapter = "chapters 4-7 (processes and scheduling), 13-15 (address spaces) and 39-40 (files and directories)"
+++

# The only door

- A program in user mode cannot touch disk, network or other processes: it asks the kernel through a system call.
- Every library function that does I/O ends in a syscall: open, read, write, close, clone, execve, mmap.
- A failed call returns -1 and an errno; the program prints its text.
- When a message is vague, strace shows the calls, and the failed one is the clue.

## ideia.md

```md
# One door into the kernel
A program runs in **user mode**: it can compute, but it cannot read a disk, send a packet or start a process by itself.
For that it makes a **system call** (**syscall**): the CPU switches to the kernel, which checks the request, does the work and returns.
- Files use `openat`, `read`, `write` and `close`; processes use `clone` and `execve`; memory uses `mmap`.
- A failed call returns -1 and sets an **errno**, such as `ENOENT` (no such file) or `EACCES` (permission denied). The program prints its text.
The list is in `syscalls(2)`; the codes are in `errno(3)`.
```

```notes
3 = "The kernel checks once, in one place: a library cannot skip a permission rule."
```

## strace.sh

```bash
# Transcript: strace needs ptrace and its call list changes with libc and kernel
echo hello > note.txt
strace -e trace=openat,read,write cat note.txt 2>&1 >/dev/null | tail -n 5
```

```output
openat(AT_FDCWD, "note.txt", O_RDONLY)  = 3
read(3, "hello\n", 131072)              = 6
write(1, "hello\n", 6)                  = 6
read(3, "", 131072)                     = 0
+++ exited with 0 +++
```

```notes
3 = "Each line is one syscall. The file got descriptor 3 because 0, 1 and 2 were taken; read returning 0 is the end of the file."
```

## errno.sh

```bash
cat /no/such/file
echo "exit: $?"
ls /root
echo "exit: $?"
echo "hello" > note.txt
chmod 000 note.txt
cat note.txt
echo "exit: $?"
```

```output
cat: /no/such/file: No such file or directory
exit: 1
ls: cannot open directory '/root': Permission denied
exit: 2
cat: note.txt: Permission denied
exit: 1
```

```notes
1 = "The kernel answered ENOENT; cat printed its text."
3 = "Same door, other errno: EACCES. The program decides the exit code, not the kernel."
```

## incidente-strace.log

{{quiz:c1-incident-1}}

# Who gets the CPU

- The scheduler gives each runnable task a short slice of CPU and switches between them.
- A task is runnable (R), sleeping (S), stopped (T) or waiting for the disk (D). Sleeping costs no CPU.
- Load average counts tasks in R and D: compare it with the cores.
- A thread is a task sharing memory with its siblings; a lock waits in the kernel, in a futex.

## ideia.md

```md
# Runnable, sleeping, waiting
The kernel keeps a list of **tasks**: processes and threads. It gives each **runnable** one a short slice of CPU, then switches: a **context switch**.
- `R`: wants a CPU. `S`: waits for a timer, pipe or lock, using none. `T`: paused by a signal. `D`: waiting for the disk, uninterruptible.
- **Load average** is the mean number of tasks in `R` or `D` over 1, 5 and 15 minutes. Compare it with the cores: 8 is idle on 16 cores and a queue on 2.
- `nice` (-20 to 19) nudges priority; it does not cap CPU.
- A **thread** is a task sharing memory with its process siblings: `ls /proc/<pid>/task` lists them.
- A thread waiting for a lock sleeps in the kernel through a **futex** and costs nothing until woken.
```

```notes
5 = "A higher number means lower priority; a negative value needs root."
```

## estados.sh

```bash
sleep 3 &
pid=$!
sleep 0.3
echo "waiting on a timer: $(ps -o stat= -p "$pid")"
kill -STOP "$pid"
sleep 0.3
echo "stopped by a signal: $(ps -o stat= -p "$pid")"
kill -CONT "$pid"
kill "$pid"
wait "$pid" 2>/dev/null
echo "nice of a normal shell: $(ps -o ni= -p $$ | tr -d ' ')"
nice -n 7 bash -c 'echo "nice of a polite one: $(ps -o ni= -p $$ | tr -d " ")"'
```

```output
waiting on a timer: S
stopped by a signal: T
nice of a normal shell: 0
nice of a polite one: 7
```

```notes
4 = "Asleep: it asked the kernel to wake it later and left the CPU."
11 = "The ni column is the nice value; $$ is this shell's PID."
```

## carga.sh

```bash
# Transcript: load and thread counts depend on the machine
uptime
nproc
ls /proc/$(pgrep -o java)/task | wc -l
```

```output
 14:22:05 up 12 days,  3:41,  2 users,  load average: 7.82, 6.15, 3.20
4
37
```

```notes
2 = "Load 7.82 on 4 cores: about two tasks per core, rising for 15 minutes."
4 = "37 tasks in one JVM: its threads."
```

## incidente-carga.log

{{quiz:c2-incident-1}}

# Memory that is not there

- Each process has its own address space; the kernel maps pages (4 KiB) to RAM only when touched.
- VSZ is the space mapped; RSS is what sits in RAM now.
- The page cache keeps file data in spare RAM; swap is disk used when RAM runs short.
- With memory and swap gone, the OOM killer kills the top scorer, mostly by RSS.

## ideia.md

```md
# Pages, not bytes
Each process has its own **address space**, split into **pages** (4 KiB). A page gets real RAM only when touched.
- **VSZ** (`VmSize`) is everything mapped. **RSS** (`VmRSS`) is what is in RAM now.
- The **page cache** keeps recently read files in spare RAM. `free` counts it as `available`: it can be dropped at once.
- **Swap** is slow disk used when RAM runs short.
- With both gone, the **OOM killer** scores each process, mainly by RSS plus swap, shifted by `oom_score_adj`, and sends SIGKILL to the top one. The line goes to `dmesg`.
```

```notes
6 = "oom_score_adj runs from -1000 (never kill) to 1000 (kill first)."
```

## memoria.sh

```bash
echo "page size: $(getconf PAGESIZE) bytes"
rss() { awk '/^VmRSS/ {print $2}' /proc/$$/status; }
vsz() { awk '/^VmSize/ {print $2}' /proc/$$/status; }
before=$(rss)
big=$(head -c 30000000 /dev/zero | tr '\0' x)
after=$(rss)
echo "string length: ${#big}"
[ $((after - before)) -gt 20000 ] && echo "RSS grew by more than 20 MB"
[ "$(vsz)" -gt "$after" ] && echo "VSZ is larger than RSS"
echo 500 > /proc/$$/oom_score_adj
echo "oom_score_adj: $(cat /proc/$$/oom_score_adj)"
```

```output
page size: 4096 bytes
string length: 30000000
RSS grew by more than 20 MB
VSZ is larger than RSS
oom_score_adj: 500
```

```notes
5 = "A 30 MB string is touched pages, so it counts in RSS."
10 = "Raising your own oom_score_adj is allowed; lowering needs privilege."
```

## oom.sh

```bash
# Transcript: needs a machine that is really out of memory, and sudo for dmesg
sudo dmesg -T | grep -i 'killed process'
```

```output
[Sat Dec 12 03:14:07 2026] Out of memory: Killed process 4127 (java) total-vm:9437184kB, anon-rss:3821004kB, file-rss:0kB, shmem-rss:0kB, UID:1000 pgtables:7860kB oom_score_adj:0
```

## memoria-top.sh

{{quiz:c3-trap-1}}

## incidente-oom.log

{{quiz:c3-incident-1}}

# Names, inodes and blocks

- A file is an inode (owner, mode, size, blocks); its name lives in a directory table.
- A rename on one file system only edits that table.
- Inodes are finite: df -i counts them, df -h counts blocks.
- A write lands in the page cache first; to replace a file safely, write a temp file, sync it, rename it.
- flock locks between processes while the file stays open.

## ideia.md

```md
# A name is a table entry
A file is an **inode**: owner, mode, size and the list of blocks. Its name lives elsewhere: a **directory** is a table of name and inode number.
- `mv` inside one file system edits table entries and copies no data.
- A file system has a fixed number of inodes. `df -i` shows them; `df -h` shows blocks. Millions of tiny files can fill one and not the other.
- `write` returns once the data is in the **page cache**; a crash before the flush loses it. `fsync` (or `sync file`) waits for the disk.
- To replace a file safely: write a temp file in the same directory, `sync` it, then `mv` it over the old name. A rename is atomic: readers see the old file or the new one.
- `flock` locks an open file; others wait or fail. It is released when the descriptor closes.
```

```notes
6 = "The temp file must be on the same file system, or the rename is a copy."
7 = "The lock is advisory: every program must ask for it."
```

## inodes.sh

```bash
echo "ada" > a.txt
ln a.txt b.txt
ln -s a.txt c.txt
[ "$(stat -c %i a.txt)" = "$(stat -c %i b.txt)" ] && echo "a and b: same inode"
[ "$(stat -c %i a.txt)" != "$(stat -c %i c.txt)" ] && echo "c: its own inode (a symlink)"
stat -c '%n links=%h' a.txt
rm a.txt
cat b.txt
stat -c '%n links=%h' b.txt
cat c.txt
```

```output
a and b: same inode
c: its own inode (a symlink)
a.txt links=2
ada
b.txt links=1
cat: c.txt: No such file or directory
```

```notes
2 = "A hard link is a second table entry for the same inode."
8 = "The data survives: the inode still has one name."
```

## flock.sh

```bash
exec 9> job.lock
flock -n 9 && echo "holder: got the lock"
flock -n job.lock true || echo "other process: busy"
exec 9>&-
flock -n job.lock true && echo "other process: got it after release"
```

```output
holder: got the lock
other process: busy
other process: got it after release
```

```notes
1 = "exec with only a redirection opens the file on descriptor 9 for the rest of the script."
4 = "Closing the descriptor is what releases the lock."
```

## trocar-config.sh

{{quiz:c4-trap-1}}

## incidente-disco.log

{{quiz:c4-incident-1}}

# Going deeper: reading /proc

- /proc is the kernel answering in file form: one directory per process and a few system-wide files.
- /proc/self is the process that reads it, so grep sees grep, not your shell.
- status holds the name, state, thread count and the memory fields; meminfo holds the machine's totals.

## proc.md

```md
# The kernel as files
`/proc` is not on disk: the kernel builds each file when you read it.
- `/proc/<pid>/status`: `Name`, `State`, `Threads`, `VmSize`, `VmRSS`, `Cpus_allowed_list`.
- `/proc/<pid>/task/`: one directory per thread. `/proc/<pid>/fd/`: the open descriptors.
- `/proc/meminfo`: `MemTotal`, `MemFree` (untouched), `MemAvailable` (what a new program can get) and `Cached` (the page cache).
- `/proc/self` points at whoever reads it. In `grep Name /proc/self/status`, that is grep.
See `proc(5)` for every field.
```

```notes
5 = "MemFree is small on a healthy machine: unused RAM is wasted RAM, so the kernel fills it with cache."
6 = "A shell that wants its own status uses the variable that holds its PID: /proc/$$/status."
```

## proc.sh

```bash
grep -E '^(Name|State|Threads):' /proc/self/status
total=$(awk '/^MemTotal/ {print $2}' /proc/meminfo)
avail=$(awk '/^MemAvailable/ {print $2}' /proc/meminfo)
[ "$avail" -le "$total" ] && echo "MemAvailable <= MemTotal"
```

```output
Name:	grep
State:	R (running)
Threads:	1
MemAvailable <= MemTotal
```

```notes
1 = "The three lines describe grep itself, not the shell that started it."
```
