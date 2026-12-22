+++
title = "Diagnosing a sick server"
npc = "Master Sonda"
hello = [
  "A sick ship does not tell you where it hurts. You ask it, one question at a time.",
  "Do not grab the first wrench. First ask what changed, then ask each part how it is doing.",
]
after = "Change, then CPU, memory, disk, network. In that order, and with notes."

[techniques.start-from-what-changed]
name = "Start from what changed"
desc = "Before any tool, list what changed near the first symptom: a deploy, a config edit, a job, the traffic. Most incidents follow a change."

[techniques.check-df-inodes]
name = "Check df -i when df -h says there is space"
desc = "A disk can be out of inodes with bytes to spare. If writes fail with free space, df -i tells you."

[techniques.find-port-holder]
name = "Find who holds the port before changing it"
desc = "With 'Address already in use', ss -ltnp names the process on the port. Learn what it is before changing the port or killing it."

[[further_reading]]
title = "Systems Performance"
author = "Brendan Gregg"
chapter = "chapter 2 (methodologies)"
+++

# Ask what changed, then ask each resource

- A sick server is only a symptom: slow, down or failing. Before any tool, I ask what changed near the first sign: a deploy, a config edit, a new job, a traffic spike, a full disk.
- Then I walk each resource with USE: utilization (how busy), saturation (work waiting), errors (things that failed).
- The resources are CPU, memory, disk and network. Processes and logs show who is behind the numbers.
- I write down times while I look: the notes become the timeline of the incident.

## idea.md

```md
# Ask what changed, then ask each resource
A symptom is not a cause. First question: **what changed** around the first sign? A deploy, a config edit, a cron job, the traffic, a certificate date. Most incidents have a change behind them, and the list of changes is the cheapest lead.
Then, for each resource, **USE**:
- **Utilization:** how much of it is busy.
- **Saturation:** work waiting for it (a queue).
- **Errors:** operations that failed.
Do not restart first. A restart wipes the evidence: memory, open files, the process that was misbehaving.
Write the time of every finding.
```

```panel
kind = "table"
title = "USE, resource by resource"
header = ["Resource", "Utilization", "Saturation", "Errors"]
rows = [
  ["CPU", "`top`: percent busy", "load above the core count", "rare"],
  ["Memory", "`free -h`: used", "swap growing, OOM", "OOM kill in the kernel log"],
  ["Disk", "`df -h`: percent used", "writes slow, queue", "`No space left on device`"],
  ["Network", "traffic against the link", "connections piling up", "`Address already in use`, refused"],
]
```

## first-minute.sh

```bash
# Transcript: the numbers belong to a real server, not to the lesson's temp dir
uptime
nproc
free -h
df -h /
systemctl --failed --no-pager
```

```output
 14:32:07 up 41 days,  3:12,  1 user,  load average: 7.82, 6.95, 4.10
4
               total        used        free      shared  buff/cache   available
Mem:           7.8Gi       4.1Gi       311Mi       1.0Mi       3.7Gi       3.7Gi
Swap:          2.0Gi          0B       2.0Gi
Filesystem      Size  Used Avail Use% Mounted on
/dev/vda1        40G   38G     0 100% /
  UNIT LOAD ACTIVE SUB DESCRIPTION

0 loaded units listed.
```

```notes
2 = "Load 7.82 on 4 cores: saturation. Several tasks per core waiting."
4 = "Free memory is low, but available is high: not the problem. Ch. 2 shows why."
5 = "38G of 40G used, none available: the rest is what ext4 reserves for root."
```

```panel
kind = "text"
lines = [
  "Five commands, ten seconds, and two findings: a CPU queue and a root disk at 100%.",
  "They may be one problem: tasks blocked writing to a full disk raise the load.",
]
```

# CPU, memory and who is using them

- The load average counts tasks that want the CPU or wait on the disk. Above the core count (`nproc`) there is a queue.
- In memory I read available, not free: idle memory lends itself to the cache.
- When memory really runs out, the kernel kills a process and leaves a line in its log: `dmesg`.

## idea.md

```md
# Load, memory and the kernel's last resort
**Load average** (three numbers: 1, 5 and 15 minutes) counts tasks running or waiting. Compare with the cores from `nproc`. High load with a quiet CPU points to a wait on disk.
**Memory:** in `free -h`, look at **available**. A small **free** with a large **buff/cache** is healthy. Trouble looks like swap growing.
At the limit, the kernel's **OOM killer** picks a process and sends it `SIGKILL`. The process cannot catch it, so its own log is silent. The proof is in the kernel log: `dmesg`.
`ps -eo pid,stat,rss,comm --sort=-rss` lists the biggest first. A `Z` in the stat is a **zombie**: it holds no memory, only a slot, until its parent calls `wait`.
```

## cpu-mem.sh

```bash
# Transcript: it needs a real server's processes and kernel log, and sudo for dmesg
ps -eo pid,stat,rss,comm --sort=-rss | head -4
ps -eo pid,ppid,stat,comm | awk '$3 ~ /^Z/'
sudo dmesg -T | grep -i 'out of memory'
```

```output
    PID STAT   RSS COMMAND
   2214 Sl  3318784 java
    881 Ssl  112340 node
      1 Ss    13056 systemd
   3071  2214 Z    worker <defunct>
[Mon Dec 14 03:12:44 2026] Out of memory: Killed process 4411 (java) total-vm:9120044kB, anon-rss:6890112kB, file-rss:0kB, shmem-rss:0kB, UID:998 pgtables:13280kB oom_score_adj:0
```

```notes
2 = "RSS in KiB: java uses about 3.2 GiB."
3 = "The zombie's parent is 2214: it never called wait."
4 = "The killed process (4411) is gone; 2214 is the copy systemd started afterwards."
```

## oom.log

{{quiz:c2-incident-1}}

# Disk: bytes, inodes and files nobody names

- A full disk is out of bytes (`df -h`) or out of inodes (`df -i`). With free bytes and "No space left on device", I check the inodes.
- `du` and `find -size +100k` find the big files.
- If `df` says full and `du` finds little, a deleted file is still open. To free a live log, I truncate it.

## idea.md

```md
# Two ways to run out of disk
`df -h` counts **bytes**; `df -i` counts **inodes**, the records that name each file. A directory with millions of tiny files can use every inode with bytes to spare, and then writes fail with "No space left on device".
`du -b` sums bytes; `find dir -type f -size +100k` lists the big files.
If `df` shows a full disk and `du` finds far less, look for a **deleted but open** file: `rm` removes the name, but the space stays while a process holds the file. `lsof +L1` lists them; `ls -l /proc/<pid>/fd` marks them `(deleted)`.
To free a live log: `: > file` truncates it, `rm` does not free it. Or restart the holder.
```

## disk.sh

```bash
mkdir -p var/log/app var/cache
head -c 300000 /dev/zero > var/log/app/access.log
head -c 40000 /dev/zero > var/log/app/error.log
head -c 1500 /dev/zero > var/cache/index.tmp
echo "biggest files:"
du -b var/log/app/* var/cache/* | sort -rn | head -2
echo "over 100k:"
find var -type f -size +100k
echo "under 100k:"
find var -type f -size -100k | sort
```

```output
biggest files:
300000	var/log/app/access.log
40000	var/log/app/error.log
over 100k:
var/log/app/access.log
under 100k:
var/cache/index.tmp
var/log/app/error.log
```

## held.sh

```bash
head -c 100000 /dev/zero > app.log
exec 3<> app.log
rm app.log
ls app.log 2>&1 | sed 's/^ls: //'
echo "still held:"
readlink /proc/$$/fd/3
echo "bytes still on disk: $(wc -c < /proc/$$/fd/3)"
: > /proc/$$/fd/3
echo "after truncating through the fd: $(wc -c < /proc/$$/fd/3)"
exec 3>&-
if [ -e /proc/$$/fd/3 ]; then echo open; else echo "fd closed"; fi
```

```output
cannot access 'app.log': No such file or directory
still held:
/home/dev/lab/app.log (deleted)
bytes still on disk: 100000
after truncating through the fd: 0
fd closed
```

```notes
2 = "The shell plays the service: fd 3 keeps the file open."
3 = "The name is gone, but the 100000 bytes remain."
```

## cleanup.sh

{{quiz:c3-trap-1}}

## inodes.log

{{quiz:c3-incident-1}}

# Ports, logs and the first error

- A service that dies at start with "Address already in use" is a port conflict: someone else holds the port.
- `ss -ltnp` lists the listening TCP sockets with their process: l for listening, t for TCP, n for numbers, p for the process.
- I learn who it is before I touch anything. An old copy of the same service is the usual suspect, and it deserves a clean stop.
- `journalctl -u name --since 03:00 | grep ERROR` shows the app's errors. I read the first error, because the last ones are often its echo.

## idea.md

```md
# Who holds the port, and what did the log say first
"Address already in use" means another process listens on the port. **Do not change the port first**: you may leave the real holder untouched and break a client.
`ss -ltnp 'sport = :8080'`: **l**istening, **t**cp, **n**umeric, **p**rocess.
Then decide: if it is an old copy, stop it with `TERM` and wait; if it is something else, change the port deliberately.
For the logs, `journalctl -u orders --since 03:00 --no-pager | grep ERROR` filters the errors of one unit since 03:00.
Read from the **first** error: the lines after it are often consequences.
```

```notes
3 = "Without sudo, ss does not name other users' processes."
```

## ports.sh

```bash
# Transcript: it needs a real listening service, and sudo to name another user's process
sudo ss -ltnp 'sport = :8080'
```

```output
State  Recv-Q Send-Q Local Address:Port Peer Address:Port Process
LISTEN 0      4096         0.0.0.0:8080      0.0.0.0:*     users:(("java",pid=3987,fd=61))
```

```notes
2 = "The Process column names the holder: java, pid 3987."
```

## logs.sh

```bash
# Transcript: the journal exists only on a real systemd host
journalctl -u orders --since 03:00 --no-pager | grep ERROR
```

```output
Dec 14 03:12:39 server orders[4411]: ERROR write /var/log/orders/app.log: No space left on device
Dec 14 03:12:40 server orders[4411]: ERROR health check failed: cannot write session file
```

## free-port.sh

{{quiz:c4-trap-1}}

## restart-loop.log

{{quiz:c4-incident-1}}

# Going deeper: the incident note

- The incident note is how the next person learns from tonight. It has a timeline, a cause, a fix and a follow-up.
- The timeline is facts with times. A guess is marked as a guess.
- The cause names the mechanism, not a person. The follow-up has an owner and a date.

## note.md

```md
# The note that the next person reads
- **Timeline:** one line per fact, with time and time zone: 03:12 first error in the journal; 03:20 on-call paged; 03:41 log truncated.
- **Impact:** who noticed what, and for how long.
- **Cause:** the mechanism, in one sentence. Not "bad luck", not a name.
- **Fix:** what was done to stop the damage, and what is still a patch.
- **Follow-up:** an action, an owner and a date: "alert at 80% disk: Ana, Friday".
Mark guesses as guesses. Blame teaches nobody; the mechanism does.
```

## draft-note.log

{{quiz:c5-incident-1}}
