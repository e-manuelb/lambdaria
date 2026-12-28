+++
title = "Git internals"
npc = "Ms. Quilha"
hello = [
  "Every hull that leaves here carries a number burned into it.",
  "Change one rivet and the number changes. And the number of the previous hull goes into the sum.",
]
after = "Labels move all they like. A burned hull, nobody burns again."

[techniques.force-with-lease]
name = "Force-with-lease, never force"
desc = "If you must force a push, use --force-with-lease: it refuses if the remote has commits you haven't seen."

[techniques.revert-on-main]
name = "Revert on what is public"
desc = "To undo a commit that is already on main, git revert creates the inverse commit; reset is for what nobody has pulled."

[techniques.reflog-rescue]
name = "Rescue through the reflog"
desc = "A commit \"lost\" with reset --hard or branch -D is still in the repository and comes back through the HEAD reflog, until garbage collection."
+++

# Snapshots named by hash

- A commit is a snapshot of the whole project: tree, parent, author and message. The diff is computed on the fly.
- The name of every object is the SHA-1 of its content: same content, same blob; one more byte, another name.
- The parent's hash goes into the commit. Changing an old commit changes all the following ones: rewriting means creating new commits.
- Every clone has the whole database, so commit, log and diff work without a network.

## ideia.md

```md
# A commit is a snapshot named by hash
- **Blob**: the content of a file, without a name.
- **Tree**: a folder, with names pointing to blobs or trees.
- **Commit**: the root tree + the parent + author, date and message.
- The name of each object is the **SHA-1** (Secure Hash Algorithm 1) of its own content.
- Every **clone** has the whole database: commit, log and diff work without a network.
```

```notes
6 = "GitHub is just the clone the team treated as official. That is why the reflog is local and a pushed secret has already leaked."
```

```panel
kind = "table"
title = "The three objects of the next example"
caption = "`git hash-object README.md` gives the same `a107215f`."
header = ["Object", "Holds", "Real hash"]
rows = [
  ["blob", "`Charge via Pix`", "`a107215f`"],
  ["tree", "`README.md` points to the blob", "`476eeeb2`"],
  ["commit", "tree + author + message", "`365395d6`"],
]
```

## GitObjects.java

```java
import java.io.ByteArrayOutputStream;
import java.security.MessageDigest;
import java.util.HexFormat;

public class GitObjects {
    // name = SHA-1 of "type size\0content"
    static byte[] sha1(String type, byte[] c)
            throws Exception {
        var b = new ByteArrayOutputStream();
        b.write((type + " " + c.length + "\0")
            .getBytes());
        b.write(c);
        return MessageDigest.getInstance("SHA-1")
            .digest(b.toByteArray());
    }

    static String hex(byte[] b) {
        return HexFormat.of().formatHex(b);
    }

    static String commit(String tree, String parent,
            String msg) throws Exception {
        var who = "Ana Souza <ana@example.com>"
            + " 1700000000 -0300";
        var t = "tree " + tree + "\n"
            + (parent == null ? ""
                : "parent " + parent + "\n")
            + "author " + who + "\n"
            + "committer " + who + "\n"
            + "\n" + msg + "\n";
        return hex(sha1("commit", t.getBytes()));
    }

    public static void main(String[] a)
            throws Exception {
        var blob = sha1("blob",
            "Charge via Pix\n".getBytes());
        var t = new ByteArrayOutputStream();
        t.write("100644 README.md\0".getBytes());
        t.write(blob); // binary hash, not hex
        var tree = hex(sha1("tree", t.toByteArray()));
        var root = commit(tree, null, "First commit");
        System.out.println("blob   " + hex(blob));
        System.out.println("tree   " + tree);
        System.out.println("commit " + root);

        var other = commit(tree, null, "First!");
        var c = commit(tree, root, "C");
        var c2 = commit(tree, other, "C");
        System.out.println("C  " + c);
        System.out.println("C' " + c2);
        System.out.println("C equals C'? "
            + c.equals(c2));
    }
}
```

```output
blob   a107215fcda4d3a4bd693f365a1f0c661db1a0da
tree   476eeeb2bf1020953c053110c94b57634cd19d2d
commit 365395d6ba84a24e0208a13287954c7f4661533a
C  a56abad63236e7a97acc95ebcab4a27d7652493a
C' 7a624c3866b2770e764a91e4a37c7c2f8341ef18
C equals C'? false
```

```notes
6 = "This is what `git hash-object` computes: the type, the size, a zero byte and the content."
27 = "Here the cascade is born: the parent's hash is text inside the commit. New parent, new hash."
40 = "In the tree the hash goes in as binary, 20 bytes, not hexadecimal."
52 = "Same tree, same message, different parents: different commits. This is what rebase does."
```

```kotlin name=git_objects.kt
import java.security.MessageDigest

// name = SHA-1 of "type size\u0000content"
fun sha1(type: String, c: ByteArray): ByteArray {
    val header = "$type ${c.size}\u0000"
    return MessageDigest.getInstance("SHA-1")
        .digest(header.toByteArray() + c)
}

fun commit(tree: String, parent: String?,
        msg: String): String {
    val who = "Ana Souza <ana@example.com>" +
        " 1700000000 -0300"
    val t = buildString {
        append("tree $tree\n")
        if (parent != null) append("parent $parent\n")
        append("author $who\n")
        append("committer $who\n")
        append("\n$msg\n")
    }
    return sha1("commit", t.toByteArray()).toHexString()
}

fun main() {
    val blob = sha1("blob",
        "Charge via Pix\n".toByteArray())
    val entry = "100644 README.md\u0000".toByteArray() +
        blob // binary hash, not hex
    val tree = sha1("tree", entry).toHexString()
    val root = commit(tree, null, "First commit")
    println("blob   ${blob.toHexString()}")
    println("tree   $tree")
    println("commit $root")

    val other = commit(tree, null, "First!")
    val c = commit(tree, root, "C")
    val c2 = commit(tree, other, "C")
    println("C  $c")
    println("C' $c2")
    println("C equals C'? ${c == c2}")
}
```

```output
blob   a107215fcda4d3a4bd693f365a1f0c661db1a0da
tree   476eeeb2bf1020953c053110c94b57634cd19d2d
commit 365395d6ba84a24e0208a13287954c7f4661533a
C  a56abad63236e7a97acc95ebcab4a27d7652493a
C' 7a624c3866b2770e764a91e4a37c7c2f8341ef18
C equals C'? false
```

```notes
5 = "This is what `git hash-object` computes: the type, the size, a zero byte and the content."
16 = "Here the cascade is born: the parent's hash is text inside the commit. New parent, new hash."
28 = "In the tree the hash goes in as binary, 20 bytes, not hexadecimal."
35 = "Same tree, same message, different parents: different commits. This is what rebase does."
```

```python name=git_objects.py
from hashlib import sha1


def name_of(kind: str, body: bytes) -> str:
    # name = SHA-1 of "type size\0content"
    header = f"{kind} {len(body)}\0".encode()
    return sha1(header + body).hexdigest()


def commit(tree: str, parent: str | None, msg: str) -> str:
    who = "Ana Souza <ana@example.com> 1700000000 -0300"
    parents = f"parent {parent}\n" if parent else ""
    text = (f"tree {tree}\n{parents}"
            f"author {who}\ncommitter {who}\n"
            f"\n{msg}\n")
    return name_of("commit", text.encode())


blob = name_of("blob", "Charge via Pix\n".encode())
# in the tree: the blob's 20 raw bytes, not hex text
entry = b"100644 README.md\0" + bytes.fromhex(blob)
tree = name_of("tree", entry)
root = commit(tree, None, "First commit")
print("blob  ", blob)
print("tree  ", tree)
print("commit", root)

other = commit(tree, None, "First!")
c = commit(tree, root, "C")
c2 = commit(tree, other, "C")
print("C ", c)
print("C'", c2)
print("C equals C'?", c == c2)
```

```output
blob   a107215fcda4d3a4bd693f365a1f0c661db1a0da
tree   476eeeb2bf1020953c053110c94b57634cd19d2d
commit 365395d6ba84a24e0208a13287954c7f4661533a
C  a56abad63236e7a97acc95ebcab4a27d7652493a
C' 7a624c3866b2770e764a91e4a37c7c2f8341ef18
C equals C'? False
```

```notes
6 = "This is what `git hash-object` computes: the type, the size, a zero byte and the content."
12 = "Here the cascade is born: the parent's hash is text inside the commit. New parent, new hash."
21 = "In the tree the hash goes in as binary, 20 bytes, not hexadecimal."
30 = "Same tree, same message, different parents: different commits. This is what rebase does."
```

```go name=git_objects.go
package main

import (
	"crypto/sha1"
	"fmt"
)

// name = SHA-1 of "type size\0content"
func objectName(kind string, body []byte) [sha1.Size]byte {
	header := fmt.Sprintf("%s %d\x00", kind, len(body))
	return sha1.Sum(append([]byte(header), body...))
}

func commit(tree, parent, msg string) string {
	who := "Ana Souza <ana@example.com> 1700000000 -0300"
	text := "tree " + tree + "\n"
	if parent != "" {
		text += "parent " + parent + "\n"
	}
	text += "author " + who + "\ncommitter " + who +
		"\n\n" + msg + "\n"
	return fmt.Sprintf("%x", objectName("commit", []byte(text)))
}

func main() {
	blob := objectName("blob", []byte("Charge via Pix\n"))
	// in the tree: the 20 binary bytes, not hex
	entry := append([]byte("100644 README.md\x00"), blob[:]...)
	tree := fmt.Sprintf("%x", objectName("tree", entry))
	root := commit(tree, "", "First commit")
	fmt.Printf("blob   %x\n", blob)
	fmt.Println("tree  ", tree)
	fmt.Println("commit", root)

	other := commit(tree, "", "First!")
	c := commit(tree, root, "C")
	c2 := commit(tree, other, "C")
	fmt.Println("C ", c)
	fmt.Println("C'", c2)
	fmt.Println("C equals C'?", c == c2)
}
```

```output
blob   a107215fcda4d3a4bd693f365a1f0c661db1a0da
tree   476eeeb2bf1020953c053110c94b57634cd19d2d
commit 365395d6ba84a24e0208a13287954c7f4661533a
C  a56abad63236e7a97acc95ebcab4a27d7652493a
C' 7a624c3866b2770e764a91e4a37c7c2f8341ef18
C equals C'? false
```

```notes
10 = "This is what `git hash-object` computes: the type, the size, a zero byte and the content."
18 = "Here the cascade is born: the parent's hash is text inside the commit. New parent, new hash."
28 = "In the tree the hash goes in as binary, 20 bytes, not hexadecimal."
37 = "Same tree, same message, different parents: different commits. This is what rebase does."
```

```typescript name=git-objects.ts
import { createHash } from "node:crypto";

// name = SHA-1 of "type size\0content"
function nameOf(kind: string, body: Buffer): Buffer {
  const header = Buffer.from(`${kind} ${body.length}\0`);
  return createHash("sha1").update(header).update(body).digest();
}

function commit(tree: string, parent: string | null, msg: string) {
  const who = "Ana Souza <ana@example.com> 1700000000 -0300";
  const up = parent ? `parent ${parent}\n` : "";
  const text = `tree ${tree}\n${up}`
    + `author ${who}\ncommitter ${who}\n`
    + `\n${msg}\n`;
  return nameOf("commit", Buffer.from(text)).toString("hex");
}

const blob = nameOf("blob", Buffer.from("Charge via Pix\n"));
// in the tree: the blob's 20 raw bytes, not hex text
const entry = Buffer.concat([Buffer.from("100644 README.md\0"), blob]);
const tree = nameOf("tree", entry).toString("hex");
const root = commit(tree, null, "First commit");
console.log("blob  ", blob.toString("hex"));
console.log("tree  ", tree);
console.log("commit", root);

const other = commit(tree, null, "First!");
const c = commit(tree, root, "C");
const c2 = commit(tree, other, "C");
console.log("C ", c);
console.log("C'", c2);
console.log("C equals C'?", c === c2);
```

```output
blob   a107215fcda4d3a4bd693f365a1f0c661db1a0da
tree   476eeeb2bf1020953c053110c94b57634cd19d2d
commit 365395d6ba84a24e0208a13287954c7f4661533a
C  a56abad63236e7a97acc95ebcab4a27d7652493a
C' 7a624c3866b2770e764a91e4a37c7c2f8341ef18
C equals C'? false
```

```notes
3 = "This is what `git hash-object` computes: the type, the size, a zero byte and the content."
11 = "Here the cascade is born: the parent's hash is text inside the commit. New parent, new hash."
19 = "In the tree the hash goes in as binary, 20 bytes, not hexadecimal."
29 = "Same tree, same message, different parents: different commits. This is what rebase does."
```

```cpp name=git_objects.cpp
#include <array>
#include <bit>
#include <cstdint>
#include <format>
#include <print>
#include <string>

using Hash = std::array<std::uint8_t, 20>;

// SHA-1 by hand: std has none
Hash sha1(std::string m) {
    std::array<std::uint32_t, 5> h{0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0};
    std::uint64_t bits = m.size() * 8;
    m += '\x80';
    while (m.size() % 64 != 56)
        m += '\0';
    for (int s = 56; s >= 0; s -= 8)
        m += static_cast<char>(bits >> s);
    for (std::size_t p = 0; p < m.size(); p += 64) {
        std::uint32_t w[80]{};
        for (int i = 0; i < 64; i++)
            w[i / 4] = w[i / 4] << 8 | static_cast<std::uint8_t>(m[p + i]);
        for (int i = 16; i < 80; i++)
            w[i] = std::rotl(w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16], 1);
        auto [a, b, c, d, e] = h;
        for (int i = 0; i < 80; i++) {
            std::uint32_t f = i < 20   ? ((b & c) | (~b & d)) + 0x5A827999
                              : i < 40 ? (b ^ c ^ d) + 0x6ED9EBA1
                              : i < 60 ? ((b & c) | (b & d) | (c & d)) + 0x8F1BBCDC
                                       : (b ^ c ^ d) + 0xCA62C1D6;
            std::uint32_t t = std::rotl(a, 5) + f + e + w[i];
            e = d, d = c, c = std::rotl(b, 30), b = a, a = t;
        }
        h = {h[0] + a, h[1] + b, h[2] + c, h[3] + d, h[4] + e};
    }
    Hash out{};
    for (int i = 0; i < 20; i++)
        out[i] = static_cast<std::uint8_t>(h[i / 4] >> (24 - 8 * (i % 4)));
    return out;
}

// name = SHA-1 de "type size\0content"
Hash object(const std::string& type, const std::string& c) {
    return sha1(std::format("{} {}", type, c.size()) + '\0' + c);
}

std::string hex(const Hash& h) {
    std::string s;
    for (int b : h)
        s += std::format("{:02x}", b);
    return s;
}

std::string commit(const std::string& tree, const std::string& parent, const std::string& msg) {
    std::string who = "Ana Souza <ana@example.com> 1700000000 -0300";
    std::string t = "tree " + tree + "\n";
    if (!parent.empty())
        t += "parent " + parent + "\n";
    t += "author " + who + "\n";
    t += "committer " + who + "\n";
    t += "\n" + msg + "\n";
    return hex(object("commit", t));
}

int main() {
    Hash blob = object("blob", "Charge via Pix\n");
    std::string t = "100644 README.md";
    t += '\0';
    t.append(blob.begin(), blob.end()); // binary hash, not hex
    std::string tree = hex(object("tree", t));
    std::string root = commit(tree, "", "First commit");
    std::println("blob   {}", hex(blob));
    std::println("tree   {}", tree);
    std::println("commit {}", root);

    std::string other = commit(tree, "", "First!");
    std::string c = commit(tree, root, "C");
    std::string c2 = commit(tree, other, "C");
    std::println("C  {}", c);
    std::println("C' {}", c2);
    std::println("C equals C'? {}", c == c2);
}
```

```output
blob   a107215fcda4d3a4bd693f365a1f0c661db1a0da
tree   476eeeb2bf1020953c053110c94b57634cd19d2d
commit 365395d6ba84a24e0208a13287954c7f4661533a
C  a56abad63236e7a97acc95ebcab4a27d7652493a
C' 7a624c3866b2770e764a91e4a37c7c2f8341ef18
C equals C'? false
```

```notes
44 = "This is what `git hash-object` computes: the type, the size, a zero byte and the content."
58 = "Here the cascade is born: the parent's hash is text inside the commit. New parent, new hash."
69 = "In the tree the hash goes in as binary, 20 bytes, not hexadecimal."
78 = "Same tree, same message, different parents: different commits. This is what rebase does."
```

```panel
kind = "list"
title = "Check in the terminal"
caption = "With the same author and date, Git 2.49 gives exactly these hashes."
items = [
  "`git hash-object README.md` (the blob)",
  "`git write-tree` (the tree)",
  "`git cat-file -p HEAD` (the commit text)",
]
```

# Labels, merge and rebase

- A branch is just a label: a file with the hash of a commit. HEAD says which one I am on.
- Merge creates a commit with two parents. If main hasn't moved, it is a fast-forward: only the label advances.
- Rebase copies my commits onto another base: C becomes C', new hash.
- Rebase only on what nobody has pulled. If you must force, --force-with-lease.

## ideia.md

```md
# A branch is a label; a rebase is a copy
- **Branch**: a 41-byte file in `.git/refs/heads` with the hash of a commit.
- **HEAD** says where I am: `ref: refs/heads/feature/pix`. A new commit moves that label.
- **Merge**: a commit with two parents. If main hasn't moved, it is a **fast-forward**: only the label advances.
- **Rebase**: replays my commits onto another base. New parent, new hash.
- `push --force` replaces the remote's label with yours without looking at what is there. `--force-with-lease` refuses if the remote has commits you haven't seen.
```

```panel
kind = "table"
title = "What each command changes in .git"
caption = "Real hashes, in Git 2.49. Commits are never edited: only the labels change."
header = ["Command", "What changes"]
rows = [
  ["`git switch main`", "only `.git/HEAD`"],
  ["`git merge feature/pix`", "main becomes `eb7ee7c`, a two-parent commit"],
  ["`git rebase main`", "feature/pix becomes `46cbb77`; the original C and D only in the reflog"],
  ["`git merge --ff-only feature/pix`", "main becomes `46cbb77`, with no new commit"],
]
```

## historico.sh

```bash
# Transcript: needs a Git repository with this history
# A, B on main; C, D on feature/pix; E on main
git merge feature/pix
git log --graph --oneline --all
# strategy 2, from the same starting point
git switch feature/pix
git rebase main
git switch main
git merge --ff-only feature/pix
git log --graph --oneline
```

```output
*   eb7ee7c Merge branch 'feature/pix'
|\
| * e520e41 D: Pix webhook
| * 68648b4 C: generate Pix QR
* | 513bda4 E: fix boleto
|/
* e266add B: validate CPF
* eaa3ea0 A: create charge

* 46cbb77 D: Pix webhook
* 11aeb64 C: generate Pix QR
* 513bda4 E: fix boleto
* e266add B: validate CPF
* eaa3ea0 A: create charge
```

```notes
7 = "C, 68648b4, became 11aeb64: same diff, new parent, new hash. The originals stay only in the reflog."
9 = "No new commit: main only advances the label to 46cbb77."
```

## incidente-release.log

{{quiz:c2-incident-1}}

## armadilha.sh

{{quiz:c2-trap-1}}

# Undo without breaking the team

- On what the team has already pulled, I undo with git revert: a new commit, and the normal push goes through. Reset is for commits that are only mine.
- Reverting a merge needs -m 1. To bring the branch back, I first revert the revert.
- A "deleted" commit only lost its label: the reflog finds the hash, until gc prunes it.
- A pushed secret has already leaked: first I revoke and replace it, then I clean the history.

## ideia.md

```md
# Public: new commit. Local: move the label
- **revert**: a commit with the inverse change. The history only grows.
- **reset**: moves the label back. Only for commits that only I have.
- Reverting a merge: `-m 1`, parent 1 is main. The branch's commits stay in the history: revert the revert before merging again.
- The **reflog** is HEAD's diary. Until **gc** (garbage collection) prunes it, the "deleted" commit is there.
```

```notes
5 = "Entries live 90 days by default, 30 for commits no branch can reach. It does not go to the remote."
```

```panel
kind = "table"
title = "Situation and command"
header = ["Situation", "Command"]
rows = [
  ["bad commit on the pulled main", "`git revert <hash>`"],
  ["my last 2 local commits", "`git reset HEAD~2`"],
  ["bad merge on main", "`git revert -m 1 <merge>`"],
  ["lost a commit with reset --hard", "`git reflog` + `git branch rescue <hash>`"],
]
```

## resgate.sh

```bash
# Transcript: the hashes depend on the author and the time of each commit
# main has A, B, C and D (D: Pix webhook)
git reset --hard HEAD~1
git log --oneline
git reflog
git branch rescue 80b419b
git log --oneline rescue
```

```output
HEAD is now at a0a6add C: generate Pix QR
a0a6add C: generate Pix QR
58b5d4d B: validate CPF
cff7e29 A: create charge
a0a6add HEAD@{0}: reset: moving to HEAD~1
80b419b HEAD@{1}: commit: D: Pix webhook
a0a6add HEAD@{2}: commit: C: generate Pix QR
58b5d4d HEAD@{3}: commit: B: validate CPF
cff7e29 HEAD@{4}: commit (initial): A: create charge
80b419b D: Pix webhook
a0a6add C: generate Pix QR
58b5d4d B: validate CPF
cff7e29 A: create charge
```

```notes
5 = "The object never left the database: only the label moved. The reflog keeps the previous hash."
```

## incidente-reset.log

{{quiz:c3-incident-1}}

# Integrate early, in small pieces

- For continuous deploy, trunk-based: branches of hours, small PRs, merge into main every day, a feature flag for what isn't ready.
- A long branch piles up conflict. Integrating early keeps conflicts and bugs small.
- Git only sees text conflicts, not meaning conflicts. The mandatory CI catches the rest.

## ideia.md

```md
# Integrate early, in small pieces
- **Trunk-based**: a branch of hours or a few days, small PR, merge into main every day. A **feature flag** hides what isn't ready.
- A long branch becomes a PR nobody really reviews.
- **GitFlow** only pays off with several versions live at the same time.
- The **protected branch** requires a green check and an approval: the **CI** (Continuous Integration) catches what Git doesn't see.
```

```panel
kind = "table"
title = "Flow and when to use it"
header = ["Flow", "When to use"]
rows = [
  ["Trunk-based", "web service with continuous deploy: the backend default"],
  ["GitHub Flow", "trunk-based with a mandatory PR; small and medium teams"],
  ["GitFlow", "several versions in use: installed app, library"],
]
```

## incidente-flyway.log

{{quiz:c4-incident-1}}

# Going deeper: what the interviewer digs into

- The merge is three-way: it compares the base with each side. A change on one side only goes in by itself; different on both is a conflict.
- Merge, squash and rebase leave main different. After a squash, the colleague uses git rebase --onto.
- Bisect finds the commit that broke it in log2(N) steps; cherry-pick -x takes the fix to the release.

## ThreeWay.java

```java
public class ThreeWay {
    static String[] key =
        {"port", "pool", "log", "retry", "timeout"};
    static String[] base =
        {"8080", "10", "INFO", "3", "3s"};
    static String[] ours =
        {"8080", "20", "INFO", "5", "5s"};
    static String[] theirs =
        {"8080", "10", "DEBUG", "5", "8s"};

    static String merge(String b, String o,
            String t) {
        if (o.equals(t))
            return o + (o.equals(b)
                ? " (nobody touched it)"
                : " (both, same)");
        if (o.equals(b)) return t + " (only them)";
        if (t.equals(b)) return o + " (only us)";
        return "CONFLICT";
    }

    public static void main(String[] a) {
        for (int i = 0; i < key.length; i++)
            System.out.println(key[i] + "="
                + merge(base[i], ours[i], theirs[i]));
    }
}
```

```output
port=8080 (nobody touched it)
pool=20 (only us)
log=DEBUG (only them)
retry=5 (both, same)
timeout=CONFLICT
```

```notes
17 = "Without the base you can't tell who changed it: only comparing with it separates \"only us\" from \"only them\"."
```

```kotlin name=three_way.kt
val keys = listOf("port", "pool", "log", "retry", "timeout")
val base = listOf("8080", "10", "INFO", "3", "3s")
val ours = listOf("8080", "20", "INFO", "5", "5s")
val theirs = listOf("8080", "10", "DEBUG", "5", "8s")

fun merge(b: String, o: String, t: String): String = when {
    o == t && o == b -> "$o (nobody touched it)"
    o == t -> "$o (both, same)"
    o == b -> "$t (only them)"
    t == b -> "$o (only us)"
    else -> "CONFLICT"
}

fun main() {
    for ((i, key) in keys.withIndex())
        println("$key=" + merge(base[i], ours[i], theirs[i]))
}
```

```output
port=8080 (nobody touched it)
pool=20 (only us)
log=DEBUG (only them)
retry=5 (both, same)
timeout=CONFLICT
```

```notes
6 = "Without the base you can't tell who changed it: only comparing with it separates \"only us\" from \"only them\"."
```

```python name=three_way.py
base = {"port": "8080", "pool": "10", "log": "INFO",
        "retry": "3", "timeout": "3s"}
ours = base | {"pool": "20", "retry": "5", "timeout": "5s"}
theirs = base | {"log": "DEBUG", "retry": "5", "timeout": "8s"}


def merge(old: str, mine: str, other: str) -> str:
    if mine == other:
        same = "nobody touched it" if mine == old else "both, same"
        return f"{mine} ({same})"
    if mine == old:
        return f"{other} (only them)"
    if other == old:
        return f"{mine} (only us)"
    return "CONFLICT"


for key, old in base.items():
    print(f"{key}={merge(old, ours[key], theirs[key])}")
```

```output
port=8080 (nobody touched it)
pool=20 (only us)
log=DEBUG (only them)
retry=5 (both, same)
timeout=CONFLICT
```

```notes
11 = "Without the base you can't tell who changed it: only comparing with it separates \"only us\" from \"only them\"."
```

```go name=three_way.go
package main

import "fmt"

var (
	keys   = []string{"port", "pool", "log", "retry", "timeout"}
	base   = []string{"8080", "10", "INFO", "3", "3s"}
	ours   = []string{"8080", "20", "INFO", "5", "5s"}
	theirs = []string{"8080", "10", "DEBUG", "5", "8s"}
)

func merge(b, o, t string) string {
	switch {
	case o == t && o == b:
		return o + " (nobody touched it)"
	case o == t:
		return o + " (both, same)"
	case o == b:
		return t + " (only them)"
	case t == b:
		return o + " (only us)"
	}
	return "CONFLICT"
}

func main() {
	for i, k := range keys {
		fmt.Println(k + "=" + merge(base[i], ours[i], theirs[i]))
	}
}
```

```output
port=8080 (nobody touched it)
pool=20 (only us)
log=DEBUG (only them)
retry=5 (both, same)
timeout=CONFLICT
```

```notes
18 = "Without the base you can't tell who changed it: only comparing with it separates \"only us\" from \"only them\"."
```

```typescript name=three-way.ts
type Config = Record<string, string>;

const base: Config = {
  port: "8080", pool: "10", log: "INFO", retry: "3", timeout: "3s",
};
const ours: Config = { ...base, pool: "20", retry: "5", timeout: "5s" };
const theirs: Config = { ...base, log: "DEBUG", retry: "5", timeout: "8s" };

function merge(old: string, mine: string, other: string): string {
  if (mine === other) {
    const same = mine === old ? "nobody touched it" : "both, same";
    return `${mine} (${same})`;
  }
  if (mine === old) return `${other} (only them)`;
  if (other === old) return `${mine} (only us)`;
  return "CONFLICT";
}

for (const [key, old] of Object.entries(base)) {
  console.log(`${key}=${merge(old, ours[key]!, theirs[key]!)}`);
}
```

```output
port=8080 (nobody touched it)
pool=20 (only us)
log=DEBUG (only them)
retry=5 (both, same)
timeout=CONFLICT
```

```notes
14 = "Without the base you can't tell who changed it: only comparing with it separates \"only us\" from \"only them\"."
```

```cpp name=three_way.cpp
#include <print>
#include <string>

const std::string key[] = {"port", "pool", "log", "retry", "timeout"};
const std::string base[] = {"8080", "10", "INFO", "3", "3s"};
const std::string ours[] = {"8080", "20", "INFO", "5", "5s"};
const std::string theirs[] = {"8080", "10", "DEBUG", "5", "8s"};

std::string merge(const std::string& b, const std::string& o, const std::string& t) {
    if (o == t)
        return o + (o == b ? " (nobody touched it)" : " (both, same)");
    if (o == b)
        return t + " (only them)";
    if (t == b)
        return o + " (only us)";
    return "CONFLICT";
}

int main() {
    for (int i = 0; i < 5; i++)
        std::println("{}={}", key[i], merge(base[i], ours[i], theirs[i]));
}
```

```output
port=8080 (nobody touched it)
pool=20 (only us)
log=DEBUG (only them)
retry=5 (both, same)
timeout=CONFLICT
```

```notes
14 = "Without the base you can't tell who changed it: only comparing with it separates \"only us\" from \"only them\"."
```

```panel
kind = "text"
title = "Why a change on one side never conflicts"
lines = [
  "If only one side differs from the base, the other didn't touch it: Git accepts the change without asking. It only conflicts when both differ from the base and from each other. The default strategy since Git 2.34 is `ort`.",
]
```

## incidente-squash.log

{{quiz:c5-incident-1}}

## bisect.sh

```bash
# Transcript: needs the project's history and its test.sh
git bisect start
git bisect bad HEAD
git bisect good v2.3.0
git bisect run ./test.sh
git bisect reset
```

```output
Bisecting: 5 revisions left to test after this (roughly 3 steps)
running './test.sh'
Bisecting: 2 revisions left to test after this (roughly 2 steps)
running './test.sh'
Bisecting: 0 revisions left to test after this (roughly 1 step)
running './test.sh'
Bisecting: 0 revisions left to test after this (roughly 0 steps)
running './test.sh'
2399821dbd431a2620004fa9c4b923656ce118a3 is the first bad commit
bisect found first bad commit
```

```notes
2 = "Binary search on the history: Git tests the middle and half the candidates drop at each step. About log₂(N) steps."
5 = "0 is good, 1 to 127 is bad and 125 skips a commit that doesn't even compile."
```

```panel
kind = "text"
title = "Taking a fix to another branch"
lines = [
  "`git cherry-pick <hash>` applies the same change as a new commit, with another parent and another hash. The `-x` adds \"cherry picked from commit ...\" and keeps the backport traceable.",
]
```
