+++
title = "SSH and keys"
npc = "Mr. Tranca"
hello = [
  "A lock with two halves: one I hand out to everyone, one that never leaves my pocket.",
  "Who walks in is decided by what you can prove, not by what you remember.",
]
after = "Trust a key once, with your eyes open. After that, let the machines do the checking."

[techniques.key-file-modes]
name = "Key files 0600, .ssh 0700"
desc = "The private key and authorized_keys are readable only by their owner and ~/.ssh is closed to others: ssh ignores a key that is too open and sshd refuses a directory others can write."

[techniques.verify-host-keys]
name = "Verify host keys, never skip them"
desc = "Compare the fingerprint of a new server with a source you trust before answering yes, and never switch the check off to get past a changed-key warning."

[techniques.keys-only-login]
name = "Keys only, passwords off"
desc = "After a key login works in a second session, set PasswordAuthentication no and PermitRootLogin no, so guessing a password never gets in."
+++

# Two halves of a key

- A key pair is two files: the private half stays on your machine, the public half goes to the servers.
- The server never sees the private key: it sends a challenge and your client signs it.
- ed25519 is the modern default: short keys, fast, no size to choose.
- A passphrase encrypts the private file; for a throwaway demo key we leave it empty.

## idea.md

```md
# Prove it without handing it over
`ssh-keygen -t ed25519` writes **two files**: the **private key** and the **public key** (`.pub`, one line).
- The public half can be pasted anywhere. The private half never leaves the machine that made it.
- To log in, the server sends a random challenge; your client **signs** it with the private key. The server checks the signature with the public key.
- A **passphrase** (`-N`) encrypts the private file. Real keys get one.
- The private key is a file, so it follows the permission rules you learned: only its owner may read it.
```

```notes
2 = "The public half can be derived from the private one, so losing the .pub file loses nothing."
5 = "Ssh refuses to use a private key that others can read. Chapter 2 shows the message."
```

```panel
kind = "table"
title = "Which half goes where"
header = ["File", "Lives on", "Secret?"]
rows = [
  ["id_ed25519", "your machine only", "yes"],
  ["id_ed25519.pub", "every server you may log in to", "no"],
]
```

## keypair.sh

```bash
ssh-keygen -t ed25519 -N '' -q -f id_demo
stat -c '%a %n' id_demo id_demo.pub
ssh-keygen -lf id_demo.pub | awk '{print $1, $NF}'
ssh-keygen -y -f id_demo | cut -d' ' -f1,2 > derived
cut -d' ' -f1,2 id_demo.pub | cmp - derived && echo 'public half matches the private file'
cut -d' ' -f1 id_demo.pub
wc -l < id_demo.pub
```

```output
600 id_demo
644 id_demo.pub
256 (ED25519)
public half matches the private file
ssh-ed25519
1
```

```notes
2 = "ssh-keygen picked 0600 for the private file by itself."
4 = "-y prints the public key computed from the private one."
```

```panel
kind = "text"
lines = [
  "The fingerprint is a hash of the public key. We never print it here: it changes on every run.",
]
```

## login.sh

```bash
# Transcript: needs a real server to log in to
ssh -i ~/.ssh/id_demo -o PasswordAuthentication=no deploy@staging.example.com 'whoami && hostname'
```

```output
deploy
staging
```

```notes
2 = "PasswordAuthentication=no makes ssh offer only keys, so a success proves the key works."
```

```panel
kind = "text"
lines = [
  "`ssh-copy-id` appends your public key to the server's `~/.ssh/authorized_keys`. Chapter 2 is about that file.",
]
```

# Who may log in, and the modes that matter

- The server keeps the allowed public keys in ~/.ssh/authorized_keys, one per line.
- sshd refuses the file when it or its directories can be written by group or others.
- ssh ignores a private key that others can read.
- The safe pair is 0700 for ~/.ssh and 0600 for the files.

## idea.md

```md
# A lock others cannot pick
The server lets you in if your key is a line of `~/.ssh/authorized_keys`.
That file decides who enters, so **whoever can write it can add a key** and walk in.
- **sshd** (the server) has `StrictModes` on by default: it refuses the file when it, `~/.ssh` or your home directory can be written by group or others, or belongs to someone else.
- **ssh** (the client) ignores a private key readable by group or others.
- Use `0700` for `~/.ssh` and `0600` for `authorized_keys` and private keys.
The client only sees "Permission denied": the reason is in the server's log.
```

```notes
2 = "A line added by an attacker is a permanent backdoor."
4 = "The owner must be the user, or root."
```

## modes.sh

```bash
ssh-keygen -t ed25519 -N '' -q -f key
mkdir .ssh
cat key.pub >> .ssh/authorized_keys
check() {
  local m
  m=$(stat -c %a "$1")
  if (( 8#$m & 8#022 )); then
    echo "$m $1: sshd refuses"
  else
    echo "$m $1: sshd accepts"
  fi
}
chmod 700 .ssh
chmod 600 .ssh/authorized_keys
check .ssh
check .ssh/authorized_keys
chmod 664 .ssh/authorized_keys
check .ssh/authorized_keys
chmod 600 .ssh/authorized_keys
chmod 770 .ssh
check .ssh
chmod 644 key
ssh-keygen -y -f key 2>&1 | grep -E '^Permissions'
```

```output
700 .ssh: sshd accepts
600 .ssh/authorized_keys: sshd accepts
664 .ssh/authorized_keys: sshd refuses
770 .ssh: sshd refuses
Permissions 0644 for 'key' are too open.
```

```notes
4 = "This function only models the group-or-others-can-write rule. The real sshd also checks the owner."
6 = "8#022 is octal 022: the write bits for group and others."
```

## provision.sh

{{quiz:c2-trap-1}}

## sshd-refused.log

{{quiz:c2-incident-1}}

# The first connection and the known_hosts file

- Your key proves who you are; the host key proves who the server is.
- The first time, ssh shows a fingerprint and saves the answer in ~/.ssh/known_hosts.
- A key that later differs stops the connection: a rebuilt server, or someone in the middle.

## idea.md

```md
# The server has to prove itself too
Every server has a **host key**. Your first connection stores it in `known_hosts`, one line per server (the name may be hashed, so the file does not list your hosts).
- The prompt shows the **fingerprint**: a hash of the host key. Compare it with the one the provider, console or colleague gives you through another channel.
- Later connections must present the same key. A different one stops the connection: either the server was rebuilt or **an impostor is in the way** (a man in the middle).
- `StrictHostKeyChecking=yes` never adds keys by itself and fails on an unknown or changed one. `no` accepts anything and defeats the whole check.
- After a legitimate rebuild, `ssh-keygen -R name` removes the old line.
```

```notes
2 = "Hashed names are on by default in many distributions."
```

```panel
kind = "list"
title = "See it in"
items = [
  "docs/deploy.md, \"Creating STAGING_SSH_KNOWN_HOSTS\": the deploy job carries the server's key line.",
  "deploy/staging/fetch-quiz.sh: it connects with StrictHostKeyChecking=yes and a pinned known_hosts file.",
]
```

## known-hosts.sh

```bash
ssh-keygen -t ed25519 -N '' -q -f hostkey
printf 'srv.example.com %s\n' "$(cut -d' ' -f1,2 hostkey.pub)" > known_hosts
echo "plain name in file: $(grep -c srv.example.com known_hosts)"
ssh-keygen -F srv.example.com -f known_hosts >/dev/null && echo "srv: known"
ssh-keygen -F other.example.com -f known_hosts >/dev/null || echo "other: unknown (exit $?)"
ssh-keygen -H -f known_hosts >/dev/null 2>&1
echo "after hashing, name in file: $(grep -c srv.example.com known_hosts)"
ssh-keygen -F srv.example.com -f known_hosts >/dev/null && echo "srv: still found"
ssh-keygen -R srv.example.com -f known_hosts >/dev/null 2>&1
echo "lines left: $(wc -l < known_hosts)"
```

```output
plain name in file: 1
srv: known
other: unknown (exit 1)
after hashing, name in file: 0
srv: still found
lines left: 0
```

```notes
2 = "A known_hosts line is the name, then the key type and the key."
4 = "-F looks a name up. It returns failure when there is no entry."
6 = "-H hashes the names. Lookups still work, because ssh hashes the name it is looking for."
```

## first-connect.sh

```bash
# Transcript: needs a real server to connect to
ssh deploy@staging.example.com true
```

```output
The authenticity of host 'staging.example.com (203.0.113.10)' can't be established.
ED25519 key fingerprint is SHA256:q1LxO3v0nZ7h9mYk2d8tBfJc5aWuRzEoPpV4sXgHn6A.
This key is not known by any other names.
Are you sure you want to continue connecting (yes/no/[fingerprint])? yes
Warning: Permanently added 'staging.example.com' (ED25519) to the list of known hosts.
```

```notes
2 = "On the server, ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub prints the one to compare."
```

## host-changed.log

{{quiz:c3-incident-1}}

# One name, many hops: config, copies and tunnels

- ~/.ssh/config gives a host a short alias with its user, port and key; the first match wins.
- ProxyJump reaches a host behind a bastion without forwarding your agent.
- scp and rsync copy over the same login; -L opens a local port that leads to one on the server.

## idea.md

```md
# Say it once, in the config
`~/.ssh/config` is a list of `Host` blocks. For each option, the **first** value found wins, so put specific hosts above `Host *`.
- `ProxyJump bastion` goes through a **bastion** (a gateway host) to the target. Your keys stay on your machine.
- `ForwardAgent yes` lets the remote host use your agent: **anyone with root there can sign as you** while you are connected. Use it only where you trust root.
- `IdentitiesOnly yes` offers only the `IdentityFile` you named.
- `scp` and `rsync -e ssh` copy files over the same channel.
- `ssh -L 5433:127.0.0.1:5432 db` listens on your port 5433 and sends it to port 5432 **as seen from the server**.
```

```notes
4 = "The agent holds your unlocked keys; a forwarded socket lets the remote side ask it to sign."
7 = "The second address is resolved on the server, so 127.0.0.1 is the server's own loopback."
```

## config.sh

```bash
cat > config <<'CFG'
Host bastion
  HostName bastion.example.com
  User ops

Host db-*
  User deploy
  ProxyJump bastion
  IdentityFile ~/.ssh/id_deploy
  IdentitiesOnly yes

Host *
  User guest
CFG
for h in bastion db-1; do
  echo "== $h"
  ssh -F config -G "$h" 2>/dev/null | grep -E '^(hostname|user|proxyjump|identitiesonly|forwardagent) '
done
```

```output
== bastion
user ops
hostname bastion.example.com
identitiesonly no
forwardagent no
== db-1
user deploy
hostname db-1
identitiesonly yes
forwardagent no
proxyjump bastion
```

```notes
17 = "-G prints the options ssh would use, without connecting. It is how to debug a config."
```

```panel
kind = "text"
lines = [
  "`db-1` matched `db-*` first, so its user is deploy, not guest. Without a HostName line the alias itself is the name.",
]
```

## tunnel.sh

```bash
# Transcript: needs a real server and a database behind it
scp backup.sql.gz db-1:/srv/backups/
ssh -fN -L 5433:127.0.0.1:5432 db-1
ss -ltn 'sport = :5433'
```

```output
backup.sql.gz                                 100% 1024KB   9.8MB/s   00:00
State  Recv-Q Send-Q Local Address:Port  Peer Address:Port Process
LISTEN 0      128        127.0.0.1:5433       0.0.0.0:*
```

```notes
3 = "-f goes to the background after login and -N runs no remote command: only the tunnel."
```

## too-many-keys.log

{{quiz:c4-incident-1}}

# Going deeper: closing the door

- The checklist: keys only, no root login, a second session open while you change, and sshd -t before the reload.
- fail2ban is a program that reads the auth log and blocks an address after repeated failures. It lowers the noise; it does not fix a weak setup.
- Fewer people able to log in is the best defence: one user per person, keys removed when they leave.

## harden.md

```md
# Harden, then test from a second door
In `/etc/ssh/sshd_config` (or a file in `sshd_config.d/`):
- `PasswordAuthentication no`: only keys.
- `PermitRootLogin no`: nobody logs in as root; they use their own user and `sudo`.
- `AllowUsers` lists who may log in at all.
Before you reload:
- Keep your **current session open** and test a new login in another terminal.
- Run `sshd -t`: it checks the syntax and prints nothing when it is fine.
**fail2ban** watches the log and blocks an address after too many failures. It reduces noise, but it is no substitute for turning passwords off.
```

```notes
5 = "A person who needs administration uses sudo, so the log says who did what."
9 = "A broken sshd_config can stop sshd from starting after the reload. The open session is the way back."
```

```panel
kind = "list"
title = "Checklist"
items = [
  "Key login works from a second session.",
  "PasswordAuthentication no and PermitRootLogin no.",
  "sshd -t passes, then reload.",
  "Departed people lose their line in authorized_keys.",
]
```

## auth-flood.log

{{quiz:c5-incident-1}}
