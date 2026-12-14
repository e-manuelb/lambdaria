+++
title = "Files, directories and streams"
npc = "Plumber Bica"
hello = [
  "Everything that moves in this house moves through a pipe, and every pipe has a number.",
  "Learn where each one goes, because water that leaves by the wrong door floods the wrong room.",
]
after = "Say where the errors go, and never trust a name that has been deleted."

[techniques.redirect-stderr-explicitly]
name = "Say where stderr goes"
desc = "Errors travel on descriptor 2. Redirect it on purpose, with 2>&1 after the file, or it slips past your log."

[techniques.find-print0-xargs0]
name = "Filenames end at NUL"
desc = "Pipe find -print0 into xargs -0, so a name with spaces stays one argument."

[techniques.deleted-open-file-holds-disk]
name = "A deleted open file still holds disk"
desc = "rm removes a name, not the data: while a process keeps the file open the space stays used until it closes it."
+++

# One tree, many kinds of file

- A Linux system has one tree starting at `/`, with no drive letters. Everything is reached by a path.
- `/etc` is configuration, `/var/log` is logs that outlive a reboot, `/tmp` is scratch that may be cleared at boot.
- `/proc` looks like files but the kernel writes them when you read. "Everything is a file" means the same read and write calls work on all of it.

## idea.md

```md
# One tree, many kinds of file
A Linux system has **one tree**, rooted at `/`. A path names every place in it.
- `/etc`: configuration. `/var/log`: logs that must survive a reboot. `/tmp`: scratch space that may be emptied at boot.
- `/proc` shows live data about the **kernel** (the core of the operating system) and its processes as if it were files. Nothing is stored: the kernel makes the text when you read.
**"Everything is a file"** means one set of calls, `open`, `read` and `write`, works on files, devices, pipes and `/proc` alike.
The limit: they are not all data on a disk. A device such as `/dev/null` is a door into the kernel, and a pipe holds data only until someone reads it.
```

```notes
4 = "Try `cat /proc/uptime` twice: the number differs because the kernel computes it each time."
5 = "Same verbs, different behavior: you can append to a log, but not to `/proc`."
```

```panel
kind = "table"
title = "Where things live"
header = ["Path", "What it holds", "Survives reboot?"]
rows = [
  ["/etc", "configuration", "yes"],
  ["/var/log", "logs", "yes"],
  ["/tmp", "scratch files", "not guaranteed"],
  ["/proc", "live kernel and process data", "no: it is not stored"],
]
```

## tree.sh

```bash
mkdir -p site/etc site/var/log
echo 'port=8080' > site/etc/app.conf
echo 'started' > site/var/log/app.log
find site -type f | sort
cat site/etc/app.conf
cat /proc/self/comm
[ -c /dev/null ] && echo "/dev/null is a device, not a disk file"
wc -c < /dev/null
```

```output
site/etc/app.conf
site/var/log/app.log
port=8080
cat
/dev/null is a device, not a disk file
0
```

```notes
4 = "`find` walks the tree under `site`; `sort` fixes the order, so the output is the same on every machine."
6 = "`/proc/self` is the process that opens it: `cat` here. The kernel produced this text on the spot."
7 = "`-c` tests for a character device. `/dev/null` is not data on disk."
8 = "Reading `/dev/null` always gives zero bytes."
```

```panel
kind = "text"
lines = [
  "See it in: `deploy/staging/backup.sh` makes its scratch folder with `mktemp -d` (under `/tmp`), and `deploy/staging/install.sh` mounts a config folder at `/etc/caddy`.",
]
```

# Three streams and where they go

- Each process starts with three open descriptors: 0 is stdin, 1 is stdout, 2 is stderr.
- `>` truncates, `>>` appends, `2>` redirects only errors, and `/dev/null` swallows everything sent to it.
- `2>&1` copies where 1 points at that moment, so it goes after `> file`, not before.

## idea.md

```md
# Three streams and where they go
Every process starts with three open **file descriptors**, numbers it uses to refer to open files: `0` is **stdin**, `1` is **stdout**, `2` is **stderr**.
Programs print results on 1 and complaints on 2. On a terminal both reach the screen, but they are two streams.
- `>` points 1 at a file and empties it first. `>>` appends. `2>` points 2 at a file.
- `2>&1` means "point 2 where 1 points **now**". The shell reads redirections left to right, so `> file 2>&1` sends both to the file, while `2>&1 > file` sends the errors to the old stdout and only results to the file.
- `/dev/null` accepts every write and keeps nothing.
A pipe `|` carries only stdout. A command that fails in silence usually had its stderr sent somewhere you did not look.
```

```notes
5 = "Left to right: after `> file`, descriptor 1 is the file, and `2>&1` copies that."
6 = "`> /dev/null` alone hides results but still shows errors."
7 = "Only stdout goes through the pipe. For both: `cmd 2>&1 | other`."
```

## streams.sh

```bash
talk() { echo "to stdout"; echo "to stderr" >&2; }
echo "--- > file 2>&1"
talk > both.txt 2>&1
wc -l < both.txt
echo "--- 2>&1 > file"
talk 2>&1 > only-out.txt
wc -l < only-out.txt
echo "--- > /dev/null"
talk > /dev/null
echo one > log.txt
echo two >> log.txt
echo three > log.txt
cat log.txt
```

```output
--- > file 2>&1
2
--- 2>&1 > file
to stderr
1
--- > /dev/null
to stderr
three
```

```notes
3 = "File first, then `2>&1`: both lines land in `both.txt`."
6 = "Order reversed: the error goes to the old stdout, the screen. The file gets one line."
9 = "Only stdout is discarded. The error still shows."
12 = "`>` empties the file before writing, so only `three` is left."
```

## incident-deploy.log

{{quiz:c2-incident-1}}

# Here-docs, tee and find

- A here-doc feeds a block of text to a command; quoting the delimiter turns off expansion inside it.
- `tee` copies stdin to stdout and to a file, `-a` to append.
- `find` selects files by name, type and age, `stat` prints facts about one file, and `-print0` with `xargs -0` keeps names with spaces whole.

## idea.md

```md
# Here-docs, tee and find
A **here-doc** (`<<'EOF'`) gives a command several lines of text. With the delimiter quoted, `$HOME` stays literal; without quotes, the shell expands it first.
`tee file` writes stdin to the file **and** passes it on. `tee -a` appends instead of truncating.
`find` walks a tree and tests each entry: `-name`, `-type f`, `-newer other`. It reads its options left to right, and an action such as `-delete` runs for every entry that reached it: `-delete -name '*.old'` deletes **everything** before the name test is looked at.
`stat -c '%s %n' file` prints chosen facts: size, name.
Names may hold spaces or newlines. `find ... -print0` ends each name with a NUL byte and `xargs -0` splits on it, so one name stays one argument.
```

```notes
4 = "The order of `find`'s tests and actions is the order of the work: put the filters first."
6 = "A plain pipe splits names at spaces; NUL cannot appear inside a name."
```

## files.sh

```bash
cat > deploy.env <<'EOF2'
HOST=server
MODE=staging
EOF2
wc -c < deploy.env
echo "KEEP=yes" | tee -a deploy.env | tr a-z A-Z
wc -l < deploy.env
mkdir logs
printf 'aaaa' > logs/old.log
printf 'bb' > 'logs/two words.log'
printf 'cccccc' > logs/new.log
touch -d '2026-01-01 00:00 UTC' logs/old.log
touch -d '2026-03-01 00:00 UTC' logs/new.log 'logs/two words.log'
find logs -name '*.log' -newer logs/old.log | sort
stat -c '%s bytes: %n' logs/old.log
find logs -name '*.log' | xargs wc -c 2>&1 | grep -c 'No such'
find logs -name '*.log' -print0 | xargs -0 wc -c | tail -n 1
```

```output
25
KEEP=YES
3
logs/new.log
logs/two words.log
4 bytes: logs/old.log
2
12 total
```

```notes
1 = "Quoted delimiter: nothing inside is expanded."
6 = "`tee -a` appends and still lets the line flow on to `tr`."
14 = "`-newer` compares modification times, which we set with `touch -d`."
16 = "Split at the space: `wc` is asked for `logs/two` and `words.log`, which do not exist."
17 = "With NUL separators the name stays whole."
```

## purge.sh

{{quiz:c3-trap-1}}

# Names, links and deleted files

- A directory is a list of names that point to data; a hard link is a second name for the same data, a symlink is a small file holding a path.
- `rm` removes one name. The data goes only when the last name is gone and no process has it open.
- A deleted file that a process still holds open keeps using disk, and `df` still counts it.

## idea.md

```md
# Names, links and deleted files
A file's data lives under an **inode**, a record the kernel keeps. A directory entry is just a name that points to an inode.
- A **hard link** (`ln a b`) is a second name for the same inode. Edit through one name and the other sees it. Hard links cannot cross file systems.
- A **symbolic link** (`ln -s a b`) is a tiny file containing the path `a`. If `a` goes away, the link **dangles**.
- `rm` unlinks one name. The space is freed only when no name is left **and** no process has the file open.
A service that opened its log, then had it deleted, keeps writing into the invisible file. `df` shows the disk full while `du` finds nothing to blame.
```

```notes
5 = "Removing a name is not removing the data."
```

## links.sh

```bash
echo data > original.txt
ln original.txt hard.txt
ln -s original.txt soft.txt
stat -c '%h names for the file' original.txt
[ "$(stat -c %i original.txt)" = "$(stat -c %i hard.txt)" ] && echo "hard: same inode"
[ "$(stat -c %i original.txt)" != "$(stat -c %i soft.txt)" ] && echo "soft: its own file"
rm original.txt
cat hard.txt
cat soft.txt
readlink soft.txt
```

```output
2 names for the file
hard: same inode
soft: its own file
data
cat: soft.txt: No such file or directory
original.txt
```

```notes
5 = "Same inode number, so the same file. We compare instead of printing the number."
9 = "The symlink follows a path that no longer exists."
```

## open-delete.sh

```bash
head -c 1000 /dev/zero > big.dat
exec 3< big.dat
rm big.dat
[ -e big.dat ] || echo "the name is gone"
wc -c <&3
readlink /proc/$$/fd/3
exec 3<&-
```

```output
the name is gone
1000
/home/dev/lab/big.dat (deleted)
```

```notes
3 = "The name is removed; the data stays while descriptor 3 lives."
6 = "The kernel shows where it points, marked as deleted."
```

## incident-disk.log

{{quiz:c4-incident-1}}

# Going deeper: logs that rotate

- Rotation renames `app.log` to `app.log.1` and creates a new `app.log`. A process that kept the old file open keeps writing to the renamed one.
- `tail -f` follows the open file, `tail -F` follows the name, so it survives rotation.
- Many daemons reopen their log on `HUP`.

## idea.md

```md
# Going deeper: logs that rotate
**Rotation** keeps logs from growing forever: rename `app.log` to `app.log.1`, create an empty `app.log`.
- A program holding a descriptor does not know about the rename: it keeps writing into `app.log.1`.
- Fix: ask it to reopen its log. Many daemons do this on **HUP**, a signal sent with `kill -HUP`.
- `tail -f` follows the open file; after a rotation it keeps watching `app.log.1`. `tail -F` follows the **name** and switches to the new file. In `less`, `+F` does the same as `tail -f`.
```

```notes
5 = "Use `-F` for a log that rotates: with `-f` the monitor stays on the renamed file."
```

## rotate.sh

```bash
exec 3>>app.log
echo "before rotation" >&3
mv app.log app.log.1
echo "after rotation" >&3
ls app.log*
cat app.log.1
exec 3>&-
exec 3>>app.log
echo "after reopen" >&3
exec 3>&-
cat app.log
```

```output
app.log.1
before rotation
after rotation
after reopen
```

```notes
3 = "Rotation by rename: the open descriptor follows the file, not the name."
5 = "Only the renamed file exists: the app wrote there."
8 = "Reopen: descriptor 3 now points at a new `app.log`."
```

## incident-rotate.log

{{quiz:c5-incident-1}}
