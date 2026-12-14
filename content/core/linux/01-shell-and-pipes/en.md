+++
title = "The shell and pipes"
npc = "Master Dutra"
hello = [
  "Every command you type passes through my hands first.",
  "I read the line, I open the words, I find the tool. Only then does the work start.",
]
after = "Small tools, a pipe between them, and a status you actually look at."

[techniques.quote-every-expansion]
name = "Quote every expansion"
desc = "Write \"$var\" and \"$(cmd)\": unquoted, the result is split at spaces and then matched against file names."

[techniques.set-euo-pipefail]
name = "set -euo pipefail in scripts"
desc = "Stop on the first error, treat unset variables as errors and fail a pipeline when any stage fails."

[techniques.test-status-not-text]
name = "Test the status, not the text"
desc = "Ask the exit status with if, && and ||, or grep -q; do not parse a command's messages to know if it worked."
+++

# A program that reads lines

- The shell is a program (here bash) that reads a line, expands it, finds a program by name and runs it. Every command on this island goes through that loop.
- Reference system for the whole island: Ubuntu 24.04 with bash 5.2. Every output shown was recorded there.
- A name is looked up in the PATH folders, left to right. type tells what a name is; command -v only asks whether it is found.
- A finished program leaves an exit status: 0 is success, anything else is failure. $? holds the last one, and && and || read it.

## idea.md

```md
# A program that reads lines
The **shell** is an ordinary program that loops: read a line, **expand** it, find the program, run it, wait for its **exit status**. This island uses `bash` 5.2 on Ubuntu 24.04.
- A name with no slash is searched in the folders of **PATH**, left to right; the first match wins. `./deploy` has a slash, so nothing is searched.
- `type name` says what it is: a builtin such as `cd` (the shell does it itself), a file, an alias or a function. `command -v name` is the quiet version for scripts.
- Status `0` is success, anything else is failure. `grep` answers 1 for "no match" and 2 for "error".
- `A && B` runs B only if A succeeded; `A || B` runs B only if A failed.
```

```notes
3 = "The shell stops searching at the first match, so a folder put in front of PATH wins over the system one."
5 = "In a script, if grep -q x file reads the status; nobody parses the text."
```

```panel
kind = "table"
title = "Statuses you meet first"
header = ["Status", "Usually means"]
rows = [
  ["0", "success"],
  ["1", "a general failure; for grep, no match"],
  ["2", "misuse or error, such as a file that cannot be read"],
  ["126", "found, but not executable"],
  ["127", "command not found"],
]
```

## path.sh

```bash
mkdir bin
printf '#!/bin/sh\necho hello from greet\n' > bin/greet
chmod +x bin/greet
greet 2>/dev/null || echo "not found, status $?"
PATH="$PWD/bin:$PATH"
type greet
greet
type -t cd
type -t grep
command -v nosuchtool || echo "no such tool"
```

```output
not found, status 127
greet is /home/dev/lab/bin/greet
hello from greet
builtin
file
no such tool
```

```notes
4 = "The message goes to the bin, but the status stays: 127 is \"not found\"."
5 = "A folder in front of PATH is searched first: our greet is found before anything else with that name."
8 = "cd has to be a builtin: a separate program could not change the folder of the shell."
```

## status.sh

```bash
grep -q root /etc/passwd
echo "root: $?"
grep -q nosuchuser /etc/passwd
echo "nosuchuser: $?"
grep -q root /no/such/file 2>/dev/null
echo "unreadable: $?"
grep -q nosuchuser /etc/passwd && echo found || echo missing
```

```output
root: 0
nosuchuser: 1
unreadable: 2
missing
```

```notes
5 = "Status 2: grep could not read the file, which is not the same as \"no match\"."
7 = "B runs after success, C after failure of anything before it. A long chain of them is hard to read: prefer an if."
```

# Quotes decide what gets split

- After expanding a variable, the shell splits an unquoted result at spaces and then matches it against file names (globbing: *, ?, [ab]).
- Double quotes keep the value as one word. Single quotes expand nothing at all.
- The shell expands the pattern, not the program: rm never sees the *. A pattern with no match stays as typed.
- Rule: quote every expansion, "$var" and "$(cmd)".

## idea.md

```md
# Quotes decide what gets split
After a `$var` or `$(cmd)` is expanded, the shell does two more things to an unquoted result: **word splitting** at blanks, then **globbing** against file names.
- `"$name"`: one word, kept whole. `$name`: split into words, then globbed.
- `'single'`: nothing expands. `"double"`: `$var` and `$(cmd)` still expand, but no splitting and no globbing.
- `*.log` is replaced by the sorted list of matching names before the program starts. With no match, bash leaves `*.log` as typed.
**Quote every expansion**, always.
```

```notes
3 = "Splitting uses the characters in IFS (space, tab, newline by default). Quotes switch both steps off."
5 = "The program only sees the result. That is why rm * is dangerous in a folder you did not look at."
```

```panel
kind = "table"
title = "Three ways to write a value"
header = ["Writing", "$HOME and spaces", "* matches files"]
rows = [
  ["bare: word", "expands and splits", "expands"],
  ["double quotes", "expands, kept whole", "stays as typed"],
  ["single quotes", "stays as typed", "stays as typed"],
]
```

## quotes.sh

```bash
mkdir docs && cd docs
touch 'year report.txt' a.log b.log
name='year report.txt'
count() { echo "args: $#"; }
count $name
count "$name"
count *.log
count "*.log"
count *.zip
```

```output
args: 2
args: 1
args: 2
args: 1
args: 1
```

```notes
5 = "Two words: the shell split at the space."
7 = "Two files match, so count receives two words."
8 = "In quotes the star is just a star."
9 = "No .zip files exist: the pattern stays as typed and count receives one word."
```

```panel
kind = "list"
title = "See it in"
items = [
  "deploy/staging/install.sh: line 42, [ ! -s \\\"$incoming/$file\\\" ] quotes both variables, so a name with spaces would still be one word.",
]
```

## purge.sh

{{quiz:c2-trap-1}}

# Small tools in a row

- a | b connects the stdout of a to the stdin of b. stderr is not in the pipe.
- grep, cut, sort (-n for numbers), uniq -c and wc -l are the small tools. xargs turns lines into arguments; names with spaces need find -print0 and xargs -0.
- The status of a pipeline is the status of its last command.

## idea.md

```md
# Small tools in a row
`a | b` sends the **stdout** of `a` to the **stdin** of `b`. **stderr** is a separate channel: it does not go through the pipe.
- `grep pat` keeps matching lines (`-c` counts, `-q` only sets the status). `cut -d' ' -f1` keeps one field.
- `sort` orders as text; `-n` as numbers, `-r` reversed, `-u` without repeats. `uniq -c` counts **adjacent** equal lines, so sort first. `wc -l` counts lines.
- `xargs cmd` reads lines and runs `cmd` with them as arguments. It splits on blanks; for names with spaces use `find ... -print0 | xargs -0 cmd`.
- A pipeline's status is the status of its **last** command.
```

```notes
2 = "Between the two there is a buffer in the kernel: the writer waits when it is full."
4 = "Without a sort before it, uniq -c counts runs, not totals."
```

```panel
kind = "flow"
title = "Reading a count pipeline"
steps = ["grep: keep the lines", "cut: keep the column", "sort: group equal lines", "uniq -c: count each group", "sort -rn: biggest first"]
```

## pipes.sh

```bash
cat > access.log <<'LOG'
10.0.0.7 GET /health 200
10.0.0.9 GET /orders 500
10.0.0.7 POST /orders 201
10.0.0.9 GET /orders 500
10.0.0.4 GET /health 200
10.0.0.9 GET /health 200
LOG
cut -d' ' -f1 access.log | sort | uniq -c | sort -rn
grep -c ' 500$' access.log
grep ' 200$' access.log | wc -l
```

```output
      3 10.0.0.9
      2 10.0.0.7
      1 10.0.0.4
2
3
```

```notes
9 = "Three steps are enough to read who calls most: field one, grouped, counted, then ordered by the count."
10 = "The $ anchors the pattern at the end of the line, so 500 in a path or address would not match."
```

## xargs.sh

```bash
mkdir logs
printf 'one\n' > 'logs/web 1.log'
printf 'two\nthree\n' > logs/db.log
find logs -name '*.log' -print0 | sort -z | xargs -0 wc -l
printf 'logs/web 1.log\nlogs/db.log\n' | xargs -n1 echo item:
```

```output
 2 logs/db.log
 1 logs/web 1.log
 3 total
item: logs/web
item: 1.log
item: logs/db.log
```

```notes
4 = "The NUL byte cannot appear in a file name: it is the one safe separator. sort -z sorts those records."
5 = "Without -0, the blank splits the name in two: the second item is not a file."
```

## sizes.log

{{quiz:c3-incident-1}}

# Fail loudly

- A script goes on after an error, and a pipeline reports only its last stage.
- set -e stops at the first failure (not one tested by if, && or ||); set -u makes an unset variable an error; set -o pipefail fails a pipeline when any stage fails.
- || echo "..." swallows an error: the line succeeds and -e does not fire.

## idea.md

```md
# Fail loudly
A shell goes on after an error unless you tell it not to. Three switches, usually written together as `set -euo pipefail`:
- `-e`: stop at the first command that fails. It does not apply to a command tested by `if`, `&&` or `||`.
- `-u`: using an unset variable is an error, not an empty string.
- `-o pipefail`: a pipeline fails if **any** stage fails, not only the last.
```

```notes
3 = "That exception is how \"cmd || true\" works to ignore a failure on purpose."
5 = "Without it, -e looks at the last stage only and many broken pipelines pass."
```

```panel
kind = "table"
title = "A pipeline of two stages"
header = ["Stage that fails", "Plain status", "With pipefail"]
rows = [
  ["first", "0", "1"],
  ["last", "1", "1"],
  ["none", "0", "0"],
]
```

## strict.sh

```bash
false | true
echo "default: $?"
set -o pipefail
false | true
echo "pipefail: $?"
cat > step.sh <<'SCRIPT'
set -euo pipefail
echo "step 1"
echo data > f.txt
grep -q nothing f.txt
echo "step 2"
SCRIPT
bash step.sh
echo "exit: $?"
cat > unset.sh <<'SCRIPT'
set -u
echo "dir=$BACKUP_DIR"
echo "after"
SCRIPT
bash unset.sh 2>&1
echo "exit: $?"
```

```output
default: 0
pipefail: 1
step 1
exit: 1
unset.sh: line 2: BACKUP_DIR: unbound variable
exit: 1
```

```notes
1 = "The pipeline's status is the status of true, the last stage: 0, although false failed."
10 = "-e stops here: step 2 is never printed."
17 = "-u names the variable. Without it, the script would print an empty dir and go on."
```

```panel
kind = "list"
title = "See it in"
items = [
  "deploy/staging/install.sh, line 25: set -euo pipefail.",
  "deploy/staging/backup.sh is a plain sh script and starts with set -eu (line 37): pipefail is a bash feature.",
]
```

## release.sh

{{quiz:c4-trap-1}}

## nightly.log

{{quiz:c4-incident-1}}

# Going deeper: a script that cleans up

- A small safe script has one shape: bash with set -euo pipefail, quotes everywhere, scratch space from mktemp -d.
- trap '...' EXIT, written right after the scratch folder is made, runs the cleanup when the script ends, even after set -e stopped it.
- shellcheck reads a script and flags unquoted expansions and other classic slips. It is advice, not a guarantee.

## leftovers.log

{{quiz:c5-incident-1}}

## idea.md

```md
# A script that cleans up
A small script that is safe to leave on a server:
- First line `#!/usr/bin/env bash`, then `set -euo pipefail`.
- Every expansion quoted; arguments checked before use.
- Scratch space from `mktemp -d`, never a fixed name like `/tmp/work` that two runs could share.
- `trap 'rm -rf "$tmp"' EXIT` right after creating it: it runs when the script ends, finished or stopped by `-e`.
- `shellcheck script.sh` before committing: it points at unquoted expansions and other classic slips.
```

```notes
6 = "The trap goes right after mktemp, before any work that can fail."
7 = "Install it with apt install shellcheck. It only reads the file; nothing runs."
```

## cleanup.sh

```bash
cat > job.sh <<'SCRIPT'
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
echo "$tmp" > where.txt
echo data > "$tmp/part"
test -f "$tmp/part" && echo "working in a temp dir"
false
echo "never reached"
SCRIPT
bash job.sh
echo "status: $?"
test -e "$(cat where.txt)" || echo "temp dir is gone"
```

```output
working in a temp dir
status: 1
temp dir is gone
```

```notes
4 = "Single quotes: $tmp is expanded when the trap runs, not now."
8 = "set -e stops the script here; the EXIT trap still runs."
```

```panel
kind = "list"
title = "See it in"
items = [
  "deploy/staging/install.sh, line 39: a trap on EXIT removes the files it created if the deploy stops half way.",
  "docs/deploy.md describes the whole staging deploy that this script is part of.",
]
```
