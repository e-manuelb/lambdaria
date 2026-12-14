+++
title = "Users, groups and permissions"
npc = "Mr. Joaquim Trinco"
hello = [
  "Every door on this dock has a latch, and the latch only asks one thing: who are you?",
  "Hand out keys by the need, never by the kindness. A master key opens the wrong door one day.",
]
after = "Open only what has to be opened, for whoever has to open it. The rest stays latched."

[techniques.least-privilege-modes]
name = "Least privilege, never 777"
desc = "When access is denied, read the mode, the owner and the user, then give the one group that needs it only the bits it needs; opening the file to everyone is not a fix."

[techniques.service-user-no-shell]
name = "A service user with no shell and no sudo"
desc = "Run each service as its own account with the nologin shell, owning only its data folder; for the one privileged command it needs, write an exact sudo rule."

[techniques.traverse-the-whole-path]
name = "Check every folder on the path"
desc = "A file is reachable only if every folder above it has x for the user, so when a 644 file is denied, look at the folders before the file."
+++

# Who is running this?

- Every process runs as a user and a group, which are numbers; names are a lookup in the system files.
- `id` shows who you are. root is UID 0 and skips the permission checks.
- A service user such as www-data has little power and a shell that refuses logins.
- Extra groups count only for processes started after the change.

## ideia.md

```md
# Users and groups are numbers
- Every process has a **UID** (User Identifier), a **GID** (Group Identifier) and a list of extra groups. The kernel checks the numbers; the names come from `/etc/passwd` and `/etc/group`.
- `id` prints who you are; `id -u` prints only the UID.
- **root** is UID 0: the kernel skips the permission checks for it.
- A **service user**, such as `www-data`, runs one program with little power. Its login shell is `nologin`, so nobody can open a session as it.
- A process keeps the groups it started with. A new group counts from the next login.
```

```notes
2 = "Names are for people. If a user is deleted and its files remain, ls shows the bare number."
4 = "Root is a number, not a person. Whoever runs as UID 0 passes every check."
```

## ids.sh

```bash
echo "user: $(id -un)"
echo "group: $(id -gn)"
echo "uid: $(id -u)"
[ "$(id -u)" -ne 0 ] && echo "not root"
getent passwd root | cut -d: -f1,3,7
getent passwd www-data | cut -d: -f1,3,7
getent group "$(id -gn)" | cut -d: -f1
```

```output
user: dev
group: dev
uid: 1000
not root
root:0:/bin/bash
www-data:33:/usr/sbin/nologin
dev
```

```notes
5 = "The fields are name, UID and login shell: getent reads the same database as /etc/passwd."
6 = "UID 33, and a shell that answers 'This account is currently not available'."
```

```panel
kind = "text"
lines = [
  "A line of `/etc/passwd` has seven fields: name, password marker, UID, GID, comment, home and shell.",
  "Passwords are not in that file: they are hashed in `/etc/shadow`, readable only by root.",
]
```

## other-users.sh

```bash
# Transcript: needs a second user and sudo, which the sandbox does not have
id deploy
sudo -u www-data id
sudo -u www-data -s
```

```output
uid=1001(deploy) gid=1001(deploy) groups=1001(deploy),1002(docker)
uid=33(www-data) gid=33(www-data) groups=33(www-data)
This account is currently not available.
```

```notes
2 = "The primary group is gid; groups lists it again, then the extra ones."
4 = "-s starts the account's shell. nologin prints this message and exits."
```

# Read, write, execute: for whom

- Each file has three sets of bits: owner, group, others. The kernel applies the first set that matches you, and only that one.
- Octal: r is 4, w is 2, x is 1, one digit per set; 640 is rw-, r--, ---.
- On a file, w changes the content. On a folder, w creates, renames and removes names inside, and x lets you in.

## ideia.md

```md
# Read, write, execute: for whom
- Each file has three sets of bits: **owner**, **group** and **others**. The kernel picks one set, the first that matches you (owner, then group, then others), and applies only that one.
- **Octal**: r = 4, w = 2, x = 1, one digit per set. `640` is `rw-` `r--` `---`.
- On a **file**: `r` reads the content, `w` changes it, `x` runs it.
- On a **folder**: `r` lists the names, `w` creates, renames and removes names inside, `x` enters it and reaches what is inside by name.
- `chmod 640 f` sets every set; `chmod g+w f` changes only one.
```

```notes
2 = "Owner with no bits and others with r: the owner is still denied. The kernel does not add the sets together."
5 = "Removing a file edits its folder, not the file. That is why w on the folder decides."
```

## modes.sh

```bash
echo "hello" > report.txt
stat -c '%A %a' report.txt
chmod 640 report.txt
stat -c '%A %a' report.txt
chmod g+w,o+r report.txt
stat -c '%A %a' report.txt
chmod 000 report.txt
cat report.txt 2>&1
chmod u+r report.txt
cat report.txt
mkdir box
echo "inside" > box/note.txt
chmod 400 box
ls box
chmod 100 box
cat box/note.txt
ls box 2>&1
chmod 700 box
```

```output
-rw-r--r-- 644
-rw-r----- 640
-rw-rw-r-- 664
cat: report.txt: Permission denied
hello
note.txt
inside
ls: cannot open directory 'box': Permission denied
```

```notes
5 = "g+w,o+r edits two sets and keeps the others: 640 becomes 664."
14 = "With r only, you can list the names."
17 = "With x only, you can open a known name but not list the folder."
```

## incidente-upload.log

{{quiz:c2-incident-1}}

# umask, chown and why not 777

- New files start from 666 and new folders from 777; the umask removes bits from that start: 022 gives 644 and 755, 077 gives 600 and 700.
- The umask belongs to the process and its children: set it at the top of a script that makes private files.
- chmod 777 lets every user rewrite the file. Find who needs access and give that group what it needs.

## ideia.md

```md
# umask, chown and why not 777
- New files start from `666`, new folders from `777`. The **umask** removes bits from that start: `022` gives `644` and `755`; `077` gives `600` and `700`.
- The umask is inherited by child processes: put it at the top of a script that creates private files, or in a subshell.
- `chown user:group path` changes the owner; only root may give a file away. `chgrp` accepts any group you belong to.
- `chmod 777` lets every user change the file. When access is denied, read the mode, the owner and `id`, then give the one group that needs it `rw`.
```

```notes
2 = "666 has no x, so no umask adds it to a new file."
```

```panel
kind = "text"
title = "See it in"
lines = [
  "`deploy/staging/install.sh` makes its private files in a subshell with `umask 077`; `docs/deploy.md` lists the mode of each one.",
]
```

## umask.sh

```bash
for m in 022 077 002; do
  umask "$m"
  rm -rf d f
  touch f
  mkdir d
  echo "umask $m: file $(stat -c %a f), dir $(stat -c %a d)"
done
umask 022
touch shared
chmod 777 shared
stat -c '%A %a' shared
chgrp "$(id -gn)" shared && echo "group changed"
```

```output
umask 022: file 644, dir 755
umask 077: file 600, dir 700
umask 002: file 664, dir 775
-rwxrwxrwx 777
group changed
```

```notes
12 = "chgrp works because you belong to the group; chown to another user needs root."
```

## chown.sh

```bash
# Transcript: needs sudo and the deploy user, which the sandbox does not have
stat -c '%U:%G %a %n' /srv/app
sudo chown -R deploy:www-data /srv/app
sudo chmod -R u=rwX,g=rX,o= /srv/app
stat -c '%U:%G %a %n' /srv/app /srv/app/index.html
```

```output
root:root 755 /srv/app
deploy:www-data 750 /srv/app
deploy:www-data 640 /srv/app/index.html
```

```notes
4 = "The capital X adds x only to folders: 750 for the folder, 640 for the file."
```

## armadilha-777.sh

{{quiz:c3-trap-1}}

## incidente-umask.log

{{quiz:c3-incident-1}}

# Borrowed power, kept small

- The setuid bit (an s where the owner's x was) makes a program run with its owner's UID. Linux ignores it on scripts.
- sudo runs one command as another user after checking the sudoers rules: write the exact command, not ALL.
- A service runs as its own user, with no shell and no sudo.

## ideia.md

```md
# Borrowed power, kept small
- The **setuid** bit (an `s` where the owner's `x` was) makes a program run with its owner's UID instead of the caller's. `passwd` uses it to change `/etc/shadow`, which only root can write.
- It is attack surface by design, and Linux ignores the bit on scripts.
- `sudo` runs one command as another user after checking the **sudoers** rules. Write the exact command: `deploy ALL=(root) NOPASSWD: /usr/bin/systemctl restart lambdaria`.
- **Least privilege**: the service runs as its own user, with the `nologin` shell and no `sudo`, owning only its data folder. `useradd --system --shell /usr/sbin/nologin` makes one.
```

```notes
4 = "NOPASSWD skips only the password; the rule still limits the command."
```

## setuid.sh

```bash
stat -c '%A %n' /usr/bin/passwd
cat /etc/shadow 2>&1
printf '#!/bin/sh\necho hi\n' > tool.sh
chmod 755 tool.sh
stat -c '%A %a' tool.sh
chmod u+s tool.sh
stat -c '%A %a' tool.sh
chmod u-s tool.sh
stat -c '%A %a' tool.sh
```

```output
-rwsr-xr-x /usr/bin/passwd
cat: /etc/shadow: Permission denied
-rwxr-xr-x 755
-rwsr-xr-x 4755
-rwxr-xr-x 755
```

```notes
7 = "The 4 in 4755 is the setuid digit. Linux ignores the bit on a script anyway."
```

## sudo.sh

```bash
# Transcript: needs sudo and a configured host, which the sandbox does not have
sudo visudo -cf /etc/sudoers.d/deploy
sudo -l -U deploy | tail -n 1
```

```output
/etc/sudoers.d/deploy: parsed OK
    (root) NOPASSWD: /usr/bin/systemctl restart lambdaria
```

```notes
2 = "Check the syntax before leaving: a broken sudoers file can lock everyone out of sudo."
```

## armadilha-servico.sh

{{quiz:c4-trap-1}}

## incidente-sudo.log

{{quiz:c4-incident-1}}

# The whole path counts, and ACLs

- To open /srv/app/index.html you need x on /, /srv and /srv/app, then r on the file. One closed folder blocks everything under it.
- Folder bits and file bits are separate: a 644 file inside a folder without x is out of reach.
- Owner, group and others cannot say "and one more person". An ACL adds named entries, set with setfacl and read with getfacl.
- A + after the mode in ls -l means an ACL exists. Look at it before you debug the plain bits.

## ideia.md

```md
# The whole path counts, and ACLs
- To open `/srv/app/index.html` you need `x` on `/`, `/srv` and `/srv/app`, then `r` on the file. One closed folder blocks everything under it, whatever the file's own mode says.
- When a `644` file is denied, check the folders above it before the file.
- Owner, group and others cannot say "and one more person". An **ACL** (Access Control List) adds named entries: `setfacl -m u:alice:rw file`, read with `getfacl`.
- A `+` after the mode in `ls -l` means an ACL exists. In that listing, the group slot shows the ACL **mask**, the ceiling for every named entry.
```

```notes
2 = "The file keeps 644 the whole time: only the path changed."
4 = "ACLs live in the filesystem's extended attributes. Copying with cp or tar may drop them unless you ask to keep them."
```

## traverse.sh

```bash
mkdir -p srv/app
echo "page" > srv/app/index.txt
stat -c '%a %n' srv/app/index.txt
chmod 600 srv/app
cat srv/app/index.txt 2>&1
stat -c '%a %n' srv/app/index.txt 2>&1
chmod u+x srv/app
cat srv/app/index.txt
chmod 500 srv/app
touch srv/app/other.txt 2>&1
rm srv/app/index.txt 2>&1
chmod 700 srv/app
```

```output
644 srv/app/index.txt
cat: srv/app/index.txt: Permission denied
stat: cannot statx 'srv/app/index.txt': Permission denied
page
touch: cannot touch 'srv/app/other.txt': Permission denied
rm: cannot remove 'srv/app/index.txt': Permission denied
```

```notes
5 = "A 600 folder has no x: the file is 644 and still unreachable."
9 = "A 500 folder has x but no w: no name can be created or removed in it, even by its owner."
```

## acl.sh

```bash
# Transcript: needs the acl package and a second user, which the sandbox does not have
setfacl -m u:alice:rw /srv/app/notes.txt
getfacl -c /srv/app/notes.txt
ls -l /srv/app/notes.txt | cut -d' ' -f1
```

```output
user::rw-
user:alice:rw-
group::r--
mask::rw-
other::r--
-rw-rw-r--+
```

```notes
3 = "Setting a named entry raised the mask to rw-, and ls shows the mask in the group slot."
4 = "The + at the end is the only sign in ls that an ACL exists."
```

## incidente-403.log

{{quiz:c5-incident-1}}
