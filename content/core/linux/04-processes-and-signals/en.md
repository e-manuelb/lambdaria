+++
title = "Processes and signals"
npc = "Foreman Nico"
hello = [
  "Every program on this yard is a worker with a badge number and a boss.",
  "Learn who started whom, and how to tell a worker to stop without slamming the gate on its fingers.",
]
after = "Ask first, wait a little, and collect your children before they pile up in the doorway."

[techniques.term-before-kill]
name = "TERM before KILL"
desc = "kill sends TERM, which a program can catch to clean up. Use kill -9 only after TERM had its time and the process is still there."

[techniques.reap-children]
name = "Reap what you start"
desc = "Call wait on every background child: it collects the exit status and clears the zombie entry from the process table."

[techniques.exit-code-128-plus-signal]
name = "Read 128 plus N"
desc = "A status above 128 means a signal killed the process: 143 is TERM, 137 is KILL, 130 is INT."
+++
# A process and what it inherits

- A process is a running program with a PID, a parent, an environment, a working directory and open file descriptors.
- The shell starts a program in two steps: fork copies the shell, exec swaps the program inside the copy. The PID survives the exec.
- A child gets copies. What it changes stays with it, so a variable set in a child never reaches the parent.

## idea.md

```md
# A process and what it inherits
A **process** is a running program. The kernel gives each one a **PID** (process id), remembers its **parent** (the **PPID**) and keeps its environment variables, its working directory and its open **file descriptors**.
To run `ls`, the shell uses two steps: **fork** copies the shell into a child with a new PID, then **exec** replaces the child's program with `ls`. The PID does not change on exec.
The child receives **copies** of the environment, the directory and the descriptors. Changes made in the child never travel back to the parent.
`ps -o` picks the columns to print and `pstree` draws the tree of parents and children.
`/proc/<pid>` shows the same facts as files; see `proc(5)`.
```

```notes
3 = "In a pipeline such as `ls | wc`, the shell forks once per command."
5 = "The `=` after a column name, as in `ps -o ppid=`, removes the header line."
```

```panel
kind = "table"
title = "What a child gets from its parent"
header = ["Part", "In the child"]
rows = [
  ["PID", "new"],
  ["PPID", "the parent's PID"],
  ["Environment", "a copy"],
  ["Working directory", "a copy"],
  ["Descriptors 0, 1, 2", "the same open files"],
]
```

## inherit.sh

```bash
# A process inherits a copy of its parent's environment and working directory
export GREETING=hello
mkdir sub
cd sub
bash -c 'echo "child sees: $GREETING"
echo "child cwd ends in: ${PWD##*/}"
[ "$PPID" -eq "$1" ] && echo "child parent is the script shell"
GREETING=changed' _ "$$"
echo "parent still has: $GREETING"
# a variable set inside a child never travels back up
bash -c 'MYSECRET=42'
echo "MYSECRET is '${MYSECRET-unset}'"
# the three standard descriptors are inherited too
bash -c 'ls /proc/$$/fd' | head -3 | paste -sd' '
```

```output
child sees: hello
child cwd ends in: sub
child parent is the script shell
parent still has: hello
MYSECRET is 'unset'
0 1 2
```

```notes
2 = "`export` puts the variable in the environment that children inherit. Without it the child would see nothing."
8 = "The assignment ends with the child's process."
14 = "Descriptors 0, 1 and 2 are open in the child before it runs a line."
```

## forkexec.sh

```bash
# fork makes a new PID; exec keeps the PID and swaps the program
me=$$
bash -c '[ "$$" -ne "$1" ] && echo "child: new PID"' _ "$me"
bash -c 'exec bash -c "[ \$\$ -eq \$1 ] && echo same PID after exec" _ $$'
# ps -o picks the columns; the = after the name drops the header
ps -o comm= -p "$me"
ps -o ppid= -p "$$" | grep -q '[0-9]' && echo "a parent exists"
```

```output
child: new PID
same PID after exec
bash
a parent exists
```

```notes
4 = "The outer bash runs `exec`: the program changes but the process stays, so both shells report one PID."
6 = "`ps -o comm=` prints only the program name."
```

# Jobs, wait and exit codes

- `cmd &` runs a command in the background. `$!` is its PID, `jobs` lists the jobs and `wait PID` blocks until it ends and returns its status.
- Status 0 is success. When a signal killed the process, the status is 128 plus the signal number: 143 is TERM, 137 is KILL, 130 is INT.
- A bare `wait` returns 0 whatever the jobs did, and a script that never waits can finish before its jobs do.

## idea.md

```md
# Background jobs and what they return
Add `&` and the shell starts the command and keeps going. `$!` holds the PID of the last background command and `jobs` lists them.
**`wait PID`** blocks until that process ends and returns its **exit status**. `wait` with no argument waits for all of them but returns 0 regardless.
A process that ends by itself returns a number from 0 to 255; 0 means success. One **killed by a signal** returns **128 + N**, where N is the signal number: `kill -l 143` prints the name for N = 15.
Only the parent can collect a child's status.
```

```notes
3 = "A bare `wait` is a barrier, not a check: it hides every failure."
```

```panel
kind = "table"
title = "Exit statuses you will meet"
header = ["Status", "Usual meaning"]
rows = [
  ["0", "success"],
  ["1 to 125", "the program's own error codes"],
  ["127", "command not found (set by the shell)"],
  ["130", "ended by INT, Ctrl-C"],
  ["137", "ended by KILL"],
  ["143", "ended by TERM"],
]
```

## wait.sh

```bash
sleep 30 &
pid=$!
jobs
kill "$pid"
wait "$pid"
echo "TERM: $?"

sleep 30 &
kill -KILL $!
wait $! 2>/dev/null
echo "KILL: $?"

bash -c 'exit 3' &
wait $!
echo "plain exit: $?"

kill -l 130
```

```output
[1]+  Running                 sleep 30 &
TERM: 143
KILL: 137
plain exit: 3
INT
```

```notes
2 = "`$!` is the PID of the job just started."
5 = "`wait PID` returns the status of that job: 143 here."
10 = "Bash prints a message for a job killed by KILL, so the example silences it."
17 = "`kill -l` turns a signal number into its name; it accepts 128 + N too."
```

## ci-step.sh

{{quiz:c2-trap-1}}

## incident-ci.log

{{quiz:c2-incident-1}}

# Signals and trap

- A signal is a message the kernel delivers to a process: TERM asks it to stop, INT is Ctrl-C, HUP says the terminal went away, CHLD says a child ended.
- `trap` runs your commands when a signal arrives, and `trap ... EXIT` when the shell leaves.
- Send TERM first and KILL last: KILL cannot be caught and skips every cleanup.

## idea.md

```md
# Asking nicely first
A **signal** is a message to a process. The default action is usually to end it, but a program may **catch** most signals and run its own code first.
- `TERM` asks the program to stop. It is what `kill PID` sends.
- `INT` is Ctrl-C. `HUP` means the terminal closed. `CHLD` tells a parent that a child ended.
- `KILL` (9) and `STOP` cannot be caught or ignored: the kernel acts at once and the program has no chance to clean up.
`trap 'cmd' TERM` installs a handler, and `trap 'cmd' EXIT` runs when the shell leaves for any reason. See `signal(7)`.
So: send `TERM`, wait a moment, check with `kill -0 PID`, and only then send `KILL`.
```

```notes
6 = "In double quotes the shell expands the text when the trap is set, not when it fires."
7 = "`kill -0` sends nothing: it only reports whether the process exists."
```

## trap.sh

```bash
mkfifo ready
(
  trap 'echo "EXIT handler"; rm -f work.tmp' EXIT
  trap 'echo "TERM handler"; exit 143' TERM
  : > work.tmp
  echo up > ready
  while :; do sleep 0.1; done
) &
job=$!
read -r _ < ready
test -e work.tmp && echo "temp file exists"
kill -TERM "$job"
wait "$job"
echo "status: $?"
test -e work.tmp || echo "temp file gone"
```

```output
temp file exists
TERM handler
EXIT handler
status: 143
temp file gone
```

```notes
4 = "`exit 143` in the TERM handler ends the shell, which fires the EXIT trap."
6 = "The FIFO is a handshake: the parent's read blocks until the traps exist, so TERM never arrives early."
```

```panel
kind = "text"
title = "See it in"
lines = [
  "`deploy/staging/install.sh` sets `trap ... EXIT` so no copy of an uploaded key stays behind, whichever way the script ends.",
]
```

## stubborn.sh

```bash
mkfifo ready
(
  trap '' TERM
  echo up > ready
  while :; do sleep 0.1; done
) &
stubborn=$!
read -r _ < ready
kill -TERM "$stubborn"
kill -0 "$stubborn" && echo "still alive after TERM"
kill -KILL "$stubborn"
wait "$stubborn" 2>/dev/null
echo "after KILL: $?"
```

```output
still alive after TERM
after KILL: 137
```

```notes
3 = "An empty trap command makes the shell ignore the signal."
```

## stop.sh

{{quiz:c3-trap-1}}

## incident-restart.log

{{quiz:c3-incident-1}}

# Zombies, orphans and nohup

- A child that has ended stays a zombie, state Z, until its parent calls wait. It uses no CPU and no memory, only a slot in the process table, and `kill -9` cannot remove it.
- An orphan is a child whose parent ended first: the kernel gives it to another process, normally PID 1.
- `nohup` starts a program with HUP ignored, so closing the terminal does not end it. A plain background job dies of HUP.

## idea.md

```md
# Children nobody collected
When a process ends, the kernel keeps its **exit status** until the parent asks for it with `wait`. Until then the child is a **zombie**: state `Z` in `ps`, dead, using no CPU or memory, holding only a slot in the process table.
You cannot kill a zombie, because it is already dead. Make its **parent** call `wait`, or end the parent: PID 1 then adopts the zombie and collects it.
An **orphan** is the opposite case: the parent ends first and the child keeps running. The kernel hands it to another process, normally PID 1.
**`nohup`** starts a program with `HUP` ignored, the signal a closing terminal sends to its jobs. The setting survives exec.
For PID 1 inside a container, see the containers master.
```

## zombie.sh

```bash
# A child that exits stays in the table until its parent calls wait
mkfifo release
bash -c 'bash -c "read -r _ < release" & echo $! > child.pid; exec sleep 5' &
parent=$!
until [ "$(ps -o comm= -p "$parent")" = sleep ]; do sleep 0.05; done
child=$(cat child.pid)
echo go > release
for i in $(seq 40); do
  state=$(ps -o stat= -p "$child")
  [ "${state:0:1}" = Z ] && break
  sleep 0.05
done
echo "child state: ${state:0:1}"
kill -KILL "$child"
state=$(ps -o stat= -p "$child")
echo "after kill -KILL: ${state:0:1}"
kill "$parent"
wait "$parent" 2>/dev/null
echo "parent gone, status $?"
```

```output
child state: Z
after kill -KILL: Z
parent gone, status 143
```

```notes
3 = "The middle bash starts a child that blocks on the FIFO, then execs `sleep`, which never calls wait."
7 = "Opening the FIFO for writing frees the child. It exits now, and its parent will not collect it."
14 = "KILL does nothing to a zombie: the process is already gone, only the table entry is left."
```

## adopt.sh

```bash
# An orphan is adopted; nohup keeps a process alive after SIGHUP
mkfifo release
(
  bash -c 'ps -o ppid= -p $$ > ppid.before; read -r _ < release; ps -o ppid= -p $$ > ppid.after' &
  while [ ! -s ppid.before ]; do sleep 0.05; done
)
echo "parent subshell ended"
echo go > release
for i in $(seq 40); do [ -s ppid.after ] && break; sleep 0.05; done
before=$(cat ppid.before); after=$(cat ppid.after)
[ "$before" -ne "$after" ] && echo "the child got a new parent"
kill -0 "$before" 2>/dev/null || echo "the old parent is gone"

sleep 30 &
plain=$!
nohup sleep 30 >/dev/null 2>&1 </dev/null &
shielded=$!
until [ "$(ps -o comm= -p "$shielded")" = sleep ]; do sleep 0.05; done
kill -HUP "$plain" "$shielded"
wait "$plain" 2>/dev/null
echo "plain sleep: $?"
sleep 0.2
kill -0 "$shielded" && echo "nohup sleep: still running"
kill -TERM "$shielded"
wait "$shielded"
echo "then TERM: $?"
```

```output
parent subshell ended
the child got a new parent
the old parent is gone
plain sleep: 129
nohup sleep: still running
then TERM: 143
```

```notes
4 = "Bash caches `$PPID` at start, so the child reads its parent from `ps` each time."
16 = "`nohup` sets HUP to ignored, then execs the program; the setting survives exec."
18 = "Wait until nohup has become `sleep`: before that, the HUP could hit nohup itself."
```

## incident-zombies.log

{{quiz:c4-incident-1}}

# Going deeper: process groups and Ctrl-C

- A process group is a set of processes the kernel can signal together, and a pipeline is one group.
- Ctrl-C makes the terminal send INT to the foreground group, so every stage of a pipeline gets it, not only the first.
- `kill -TERM -- -PGID` with a negative number signals the whole group. A script without job control keeps its pipelines in its own group.

## idea.md

```md
# One pipeline, one group
Every process belongs to a **process group**, and every group to a **session**. An interactive shell puts each pipeline in a group of its own and tells the terminal which group is in the **foreground**.
When you press Ctrl-C, the terminal sends `INT` to that **whole foreground group**. That is why `sleep 30 | sleep 31` stops entirely: both stages receive the signal, not just the last.
A **negative PID** in `kill` means a group: `kill -TERM -- -1234` reaches every member of group 1234.
A script has no job control unless it runs `set -m`, so its background pipelines share the script's own group.
```

```notes
3 = "A pipeline that ignores INT in one stage keeps running there: each stage decides for itself."
4 = "The `--` stops `kill` from reading the negative number as an option."
```

## groups.sh

```bash
# Without job control a pipeline shares the shell's group; with it, it gets its own
members() { ps -e -o pgid=,comm= | awk -v g="$1" '$1 == g && $2 == "sleep"' | wc -l; }

sleep 30 | sleep 31 &
mine=$(ps -o pgid= -p "$$" | tr -d ' ')
for i in $(seq 40); do [ "$(members "$mine")" = 2 ] && break; sleep 0.05; done
echo "sleeps in the shell's own group: $(members "$mine")"
pkill -TERM -P "$$" sleep
wait 2>/dev/null

(
  set -m
  sleep 30 | sleep 31 &
  group=$(ps -o pgid= -p "$!" | tr -d ' ')
  for i in $(seq 40); do [ "$(members "$group")" = 2 ] && break; sleep 0.05; done
  [ "$group" -ne "$mine" ] && echo "with set -m the pipeline has its own group"
  echo "sleeps in that group: $(members "$group")"
  kill -TERM -- "-$group"
  wait 2>/dev/null
  echo "left after one kill to the group: $(members "$group")"
) 2>/dev/null
```

```output
sleeps in the shell's own group: 2
with set -m the pipeline has its own group
sleeps in that group: 2
left after one kill to the group: 0
```

```notes
12 = "`set -m` turns on job control, as in an interactive shell: each pipeline becomes its own group."
18 = "A negative PID means the whole group, like the terminal's Ctrl-C."
```
