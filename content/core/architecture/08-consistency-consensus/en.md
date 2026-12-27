+++
title = "Consistency and consensus"
npc = "Scrutineer Zuleica"
hello = [
  "On this island, nothing counts until the votes are counted.",
  "Three lighthouses agreed? Then it is decided.",
]
after = "Whoever loses the majority stops writing. On purpose."

[techniques.odd-cluster]
name = "Odd cluster"
desc = "3 or 5 nodes, never 4: the fourth node can't survive one more failure and still slows replication."

[techniques.fencing-token]
name = "Fencing token"
desc = "Each lock ownership gets an increasing number, and the storage refuses a write with a token lower than the highest it has seen."

[techniques.vector-clock]
name = "Vector clock"
desc = "One counter per replica shows when two writes were concurrent, instead of silently losing one."
+++

# What did the database promise

- A consistency model is the promise about what I read after writing: from linearizable to eventual.
- A unique username, a lock and a balance that authorizes a payment need linearizable. Catalog, likes and feed tolerate stale reads.
- Read-your-writes: I see what I wrote. Monotonic reads: I don't go back in time. The fix is to route the session.
- The C in ACID is a database rule; the C in CAP is linearizability. Strict serializable is serializable respecting the clock.

## ideia.md

```md
# What did the database promise
Scoreboard: in the stadium, the goal at once; on TV, seconds later; in a friend's app, before the card that came first.
- **Linearizable**: looks like a single copy. The write finished, everyone reads the new value.
- **Causal**: cause before effect. Nobody sees the answer before the question.
- **Session**: one user only. **Read-your-writes**: I see what I wrote. **Monotonic reads**: I don't go back in time.
- **Eventual**: if the writes stop, the replicas end up equal.
Climbing the ladder costs: the write waits for other machines.
The C in **ACID** (Atomicity, Consistency, Isolation, Durability) is the database's rule, like a constraint.
The C in **CAP** (Consistency, Availability, Partition tolerance) is linearizability.
```

```notes
8 = "**Serializable**, at most the I in ACID: transactions are equivalent to running one at a time, in some order, not the clock's. Plus linearizable: strict serializable."
```

```panel
kind = "table"
title = "From the strongest promise to the weakest"
header = ["Model", "Promises", "Where it shows up", "Cost"]
rows = [
  ["Linearizable", "reads the last completed write", "etcd, lock, unique name", "majority on every operation"],
  ["Causal", "effect never before cause", "vector clock, comment feed", "tracking dependencies"],
  ["Read-your-writes", "the user sees what they wrote", "session pinned to a replica", "route by session"],
  ["Eventual", "with no new write, it converges", "asynchronous replicas, cache", "app handles stale data"],
]
```

## ReplicaSession.java

```java
import java.util.List;

public class ReplicaSession {
    record Replica(String name, int version) {}

    // the primary already has v2 of the address
    static List<Replica> replicas = List.of(
        new Replica("A", 2),  // up to date
        new Replica("B", 1)); // behind
    static int turn = 0;

    // load balancer: each read goes to one replica
    static Replica roundRobin() {
        return replicas.get(turn++ % replicas.size());
    }

    // pinned session: same user, same replica
    static Replica ofSession(String userId) {
        int i = Math.floorMod(userId.hashCode(),
            replicas.size());
        return replicas.get(i);
    }

    static int seen = 0;
    static void read(String how, Replica r) {
        String warning = r.version() < seen
            ? "  <- went back in time" : "";
        seen = r.version();
        System.out.println(how + ": " + r.name()
            + " v" + r.version() + warning);
    }

    public static void main(String[] args) {
        read("round-robin", roundRobin());
        read("round-robin", roundRobin());
        seen = 0;
        for (int i = 0; i < 2; i++)
            read("session u-42", ofSession("u-42"));
    }
}
```

```output
round-robin: A v2
round-robin: B v1  <- went back in time
session u-42: A v2
session u-42: A v2
```

```notes
14 = "The balancer ignores the user: the 2nd refresh lands on the lagging replica."
19 = "Pinned to B, it would read v1 twice: stale, but not going back."
24 = "Another way: remember the last version seen and read only from an up-to-date replica. The Library did this with the **WAL** (Write-Ahead Log)."
```

```kotlin name=replica_session.kt
data class Replica(val name: String, val version: Int)

// the primary already has v2 of the address
val replicas = listOf(
    Replica("A", 2),  // up to date
    Replica("B", 1))  // behind
var turn = 0

// load balancer: each read goes to one replica
fun roundRobin() =
    replicas[turn++ % replicas.size]

// pinned session: same user, same replica
fun ofSession(userId: String) =
    replicas[userId.hashCode().mod(replicas.size)]

var seen = 0
fun read(how: String, r: Replica) {
    val warning = if (r.version < seen)
        "  <- went back in time" else ""
    seen = r.version
    println("$how: ${r.name} v${r.version}$warning")
}

fun main() {
    repeat(2) { read("round-robin", roundRobin()) }
    seen = 0
    repeat(2) { read("session u-42", ofSession("u-42")) }
}
```

```output
round-robin: A v2
round-robin: B v1  <- went back in time
session u-42: A v2
session u-42: A v2
```

```notes
11 = "The balancer ignores the user: the 2nd refresh lands on the lagging replica."
15 = "Pinned to B, it would read v1 twice: stale, but not going back."
19 = "Another way: remember the last version seen and read only from an up-to-date replica. The Library did this with the **WAL** (Write-Ahead Log)."
```

```python name=replica_session.py
from itertools import cycle
from typing import NamedTuple
from zlib import crc32


class Replica(NamedTuple):
    name: str
    version: int


# the primary already has v2 of the address
REPLICAS = [Replica("A", 2),  # up to date
            Replica("B", 1)]  # behind

# load balancer: each read goes to one replica
round_robin = cycle(REPLICAS)


# pinned session: same user, same replica
def of_session(user_id: str) -> Replica:
    return REPLICAS[crc32(user_id.encode()) % len(REPLICAS)]


seen = 0


def read(how: str, r: Replica) -> None:
    global seen
    warning = "  <- went back in time" if r.version < seen else ""
    seen = r.version
    print(f"{how}: {r.name} v{r.version}{warning}")


read("round-robin", next(round_robin))
read("round-robin", next(round_robin))
seen = 0
for _ in range(2):
    read("session u-42", of_session("u-42"))
```

```output
round-robin: A v2
round-robin: B v1  <- went back in time
session u-42: A v2
session u-42: A v2
```

```notes
16 = "The balancer ignores the user: the 2nd refresh lands on the lagging replica."
21 = "Pinned to B: stale, but never going back. crc32 matches across processes."
30 = "Or keep the last version seen and read only up-to-date replicas, as the Library did with the **WAL** (Write-Ahead Log)."
```

```go name=replica_session.go
package main

import (
	"fmt"
	"hash/crc32"
)

type replica struct {
	name    string
	version int
}

// the primary already has v2 of the address
var replicas = []replica{
	{"A", 2}, // up to date
	{"B", 1}, // behind
}

var turn, seen int

// load balancer: each read goes to one replica
func roundRobin() replica {
	r := replicas[turn%len(replicas)]
	turn++
	return r
}

// pinned session: same user, same replica
func ofSession(userID string) replica {
	i := int(crc32.ChecksumIEEE([]byte(userID)))
	return replicas[i%len(replicas)]
}

func read(how string, r replica) {
	warning := ""
	if r.version < seen {
		warning = "  <- went back in time"
	}
	seen = r.version
	fmt.Printf("%s: %s v%d%s\n",
		how, r.name, r.version, warning)
}

func main() {
	read("round-robin", roundRobin())
	read("round-robin", roundRobin())
	seen = 0
	for range 2 {
		read("session u-42", ofSession("u-42"))
	}
}
```

```output
round-robin: A v2
round-robin: B v1  <- went back in time
session u-42: A v2
session u-42: A v2
```

```notes
23 = "The balancer ignores the user: the 2nd refresh lands on the lagging replica."
31 = "Pinned to B, it would read v1 twice: stale, but not going back."
39 = "Another way: remember the last version seen and read only from an up-to-date replica. The Library did this with the **WAL** (Write-Ahead Log)."
```

```typescript name=replica-session.ts
type Replica = { name: string; version: number };

// the primary already has v2 of the address
const replicas: Replica[] = [
  { name: "A", version: 2 }, // up to date
  { name: "B", version: 1 }, // behind
];
let turn = 0;

// load balancer: each read goes to one replica
function roundRobin(): Replica {
  return replicas[turn++ % replicas.length];
}

// pinned session: same user, same replica
function ofSession(userId: string): Replica {
  let h = 0; // a simple string hash
  for (let i = 0; i < userId.length; i++)
    h = (Math.imul(31, h) + userId.charCodeAt(i)) | 0;
  const n = replicas.length;
  return replicas[((h % n) + n) % n];
}

let seen = 0;
function read(how: string, r: Replica) {
  const warning = r.version < seen
    ? "  <- went back in time" : "";
  seen = r.version;
  console.log(`${how}: ${r.name} v${r.version}${warning}`);
}

read("round-robin", roundRobin());
read("round-robin", roundRobin());
seen = 0;
for (let i = 0; i < 2; i++)
  read("session u-42", ofSession("u-42"));
```

```output
round-robin: A v2
round-robin: B v1  <- went back in time
session u-42: A v2
session u-42: A v2
```

```notes
12 = "The balancer ignores the user: the 2nd refresh lands on the lagging replica."
17 = "Pinned to B, it would read v1 twice: stale, but not going back."
24 = "Another way: remember the last version seen and read only from an up-to-date replica. The Library did this with the **WAL** (Write-Ahead Log)."
```

## incidente-refresh.log

{{quiz:c1-incident-1}}

# Quorum and concurrent writes

- With N replicas, the write waits for W acknowledgements and the read queries R. If R + W > N, the groups intersect and the reader gets the highest version.
- Quorum is not a transaction and not linearizable: a refused write may already be stored in part, and concurrent writes still collide.
- A wall clock does not order events across machines. LWW silently discards a write; the vector clock shows the concurrency, and then it is a conflict to resolve.

## ideia.md

```md
# Quorum: the groups intersect
Assembly of 9: with 5 votes, two ballots have someone in common.
- N replicas. The write waits for **W** acknowledgements; the read queries **R**.
- **R + W > N**: every read group intersects the write group, and the reader gets the highest version.
- High W: the write tolerates fewer failures. High R: the read gets fragile.
```

```notes
4 = "This is the model of Dynamo and Cassandra with QUORUM on write and read."
```

## QuorumReplicas.java

```java
import java.util.ArrayList;
import java.util.List;

public class QuorumReplicas {
    record V(int version, String value) {}
    static class Replica {
        boolean up = true;
        V data = new V(1, "shipping=R$ 20");
    }
    static List<Replica> rs = new ArrayList<>();

    // writes in order until W replicas acknowledge
    static boolean write(int w) {
        int acks = 0;
        for (Replica r : rs) {
            if (acks == w) break;
            if (!r.up) continue;
            r.data = new V(2, "shipping=R$ 25");
            acks++;
        }
        return acks == w;
    }

    // worst case: starts with the lagging ones, at the end
    static V read(int r) {
        V highest = null;
        int answered = 0;
        for (int i = rs.size() - 1;
                i >= 0 && answered < r; i--) {
            Replica rep = rs.get(i);
            if (!rep.up) continue;
            V d = rep.data;
            if (highest == null
                    || d.version() > highest.version())
                highest = d;
            answered++;
        }
        return answered == r ? highest : null;
    }

    static void scenario(int w, int r, boolean r3Up) {
        rs.clear();
        for (int i = 0; i < 3; i++)
            rs.add(new Replica());
        rs.get(2).up = r3Up; // is r3 up?
        boolean ok = write(w);
        V got = read(r);
        String sign = r + w > 3 ? " > " : " <= ";
        System.out.println("W=" + w + " R=" + r
            + " (R+W" + sign + "N): "
            + (ok ? "" : "write REFUSED, ")
            + got.value()
            + (got.version() == 2 ? " new"
                                  : " OLD"));
    }

    public static void main(String[] args) {
        System.out.println("N=3, writes v2, reads:");
        scenario(1, 1, true);
        scenario(2, 1, true);
        scenario(2, 2, true);
        scenario(1, 3, true);
        System.out.println("r3 down:");
        scenario(2, 2, false);
        scenario(3, 1, false);
    }
}
```

```output
N=3, writes v2, reads:
W=1 R=1 (R+W <= N): shipping=R$ 20 OLD
W=2 R=1 (R+W <= N): shipping=R$ 20 OLD
W=2 R=2 (R+W > N): shipping=R$ 25 new
W=1 R=3 (R+W > N): shipping=R$ 25 new
r3 down:
W=2 R=2 (R+W > N): shipping=R$ 25 new
W=3 R=1 (R+W > N): write REFUSED, shipping=R$ 25 new
```

```notes
28 = "The read starts with the lagging replicas: it is the worst case. With R + W > N, it still reaches one that has v2."
65 = "Write REFUSED, but r1 and r2 already stored v2, and the read finds it. Quorum is not a transaction."
```

```kotlin name=quorum_replicas.kt
data class Stored(val version: Int, val value: String)

class Replica(var up: Boolean = true) {
    var data = Stored(1, "shipping=R$ 20")
}

// writes in order until W replicas acknowledge
fun write(rs: List<Replica>, w: Int): Boolean {
    val acked = rs.filter { it.up }.take(w)
    acked.forEach {
        it.data = Stored(2, "shipping=R$ 25")
    }
    return acked.size == w
}

// worst case: starts with the lagging ones, at the end
fun read(rs: List<Replica>, r: Int): Stored {
    val answered = rs.asReversed()
        .filter { it.up }.take(r)
    check(answered.size == r) { "no read quorum" }
    return answered.map { it.data }.maxBy { it.version }
}

fun scenario(w: Int, r: Int, r3Up: Boolean = true) {
    val rs = List(3) { Replica() }
    rs[2].up = r3Up // is r3 up?
    val ok = write(rs, w)
    val got = read(rs, r)
    val sign = if (r + w > 3) ">" else "<="
    val refused = if (ok) "" else "write REFUSED, "
    val age = if (got.version == 2) "new" else "OLD"
    println("W=$w R=$r (R+W $sign N): " +
        "$refused${got.value} $age")
}

fun main() {
    println("N=3, writes v2, reads:")
    scenario(1, 1)
    scenario(2, 1)
    scenario(2, 2)
    scenario(1, 3)
    println("r3 down:")
    scenario(2, 2, r3Up = false)
    scenario(3, 1, r3Up = false)
}
```

```output
N=3, writes v2, reads:
W=1 R=1 (R+W <= N): shipping=R$ 20 OLD
W=2 R=1 (R+W <= N): shipping=R$ 20 OLD
W=2 R=2 (R+W > N): shipping=R$ 25 new
W=1 R=3 (R+W > N): shipping=R$ 25 new
r3 down:
W=2 R=2 (R+W > N): shipping=R$ 25 new
W=3 R=1 (R+W > N): write REFUSED, shipping=R$ 25 new
```

```notes
18 = "The read starts with the lagging replicas: it is the worst case. With R + W > N, it still reaches one that has v2."
30 = "Write REFUSED, but r1 and r2 already stored v2, and the read finds it. Quorum is not a transaction."
```

```python name=quorum_replicas.py
from dataclasses import dataclass


@dataclass
class Replica:
    up: bool = True
    version: int = 1
    value: str = "shipping=R$ 20"


# writes in order until W replicas acknowledge
def write(replicas: list[Replica], w: int) -> bool:
    acks = 0
    for r in (r for r in replicas if r.up):
        if acks == w:
            break
        r.version, r.value = 2, "shipping=R$ 25"
        acks += 1
    return acks == w


# worst case: starts with the lagging ones, at the end
def read(replicas: list[Replica], r: int) -> Replica:
    answers = [x for x in reversed(replicas) if x.up][:r]
    return max(answers, key=lambda x: x.version)


def scenario(w: int, r: int, r3_up: bool = True) -> None:
    replicas = [Replica(), Replica(), Replica(up=r3_up)]
    refused = "" if write(replicas, w) else "write REFUSED, "
    got = read(replicas, r)
    sign = " > " if r + w > 3 else " <= "
    age = " new" if got.version == 2 else " OLD"
    print(f"W={w} R={r} (R+W{sign}N): {refused}{got.value}{age}")


print("N=3, writes v2, reads:")
for w, r in [(1, 1), (2, 1), (2, 2), (1, 3)]:
    scenario(w, r)
print("r3 down:")
scenario(2, 2, r3_up=False)
scenario(3, 1, r3_up=False)
```

```output
N=3, writes v2, reads:
W=1 R=1 (R+W <= N): shipping=R$ 20 OLD
W=2 R=1 (R+W <= N): shipping=R$ 20 OLD
W=2 R=2 (R+W > N): shipping=R$ 25 new
W=1 R=3 (R+W > N): shipping=R$ 25 new
r3 down:
W=2 R=2 (R+W > N): shipping=R$ 25 new
W=3 R=1 (R+W > N): write REFUSED, shipping=R$ 25 new
```

```notes
24 = "The read starts with the lagging replicas: it is the worst case. With R + W > N, it still reaches one that has v2."
30 = "Write REFUSED, but r1 and r2 already stored v2, and the read finds it. Quorum is not a transaction."
```

```go name=quorum_replicas.go
package main

import "fmt"

type value struct {
	version int
	text    string
}

type replica struct {
	up   bool
	data value
}

var rs []*replica

// writes in order until W replicas acknowledge
func write(w int) bool {
	acks := 0
	for _, r := range rs {
		if acks == w {
			break
		}
		if !r.up {
			continue
		}
		r.data = value{2, "shipping=R$ 25"}
		acks++
	}
	return acks == w
}

// worst case: starts with the lagging ones, at the end
func read(r int) value {
	var highest value
	answered := 0
	for i := len(rs) - 1; i >= 0 && answered < r; i-- {
		if !rs[i].up {
			continue
		}
		if d := rs[i].data; d.version > highest.version {
			highest = d
		}
		answered++
	}
	return highest
}

func scenario(w, r int, r3Up bool) {
	rs = nil
	for range 3 {
		old := value{1, "shipping=R$ 20"}
		rs = append(rs, &replica{true, old})
	}
	rs[2].up = r3Up // is r3 up?
	ok := write(w)
	got := read(r)
	sign, refused, age := " <= ", "", " OLD"
	if r+w > 3 {
		sign = " > "
	}
	if !ok {
		refused = "write REFUSED, "
	}
	if got.version == 2 {
		age = " new"
	}
	fmt.Printf("W=%d R=%d (R+W%sN): %s%s%s\n",
		w, r, sign, refused, got.text, age)
}

func main() {
	fmt.Println("N=3, writes v2, reads:")
	scenario(1, 1, true)
	scenario(2, 1, true)
	scenario(2, 2, true)
	scenario(1, 3, true)
	fmt.Println("r3 down:")
	scenario(2, 2, false)
	scenario(3, 1, false)
}
```

```output
N=3, writes v2, reads:
W=1 R=1 (R+W <= N): shipping=R$ 20 OLD
W=2 R=1 (R+W <= N): shipping=R$ 20 OLD
W=2 R=2 (R+W > N): shipping=R$ 25 new
W=1 R=3 (R+W > N): shipping=R$ 25 new
r3 down:
W=2 R=2 (R+W > N): shipping=R$ 25 new
W=3 R=1 (R+W > N): write REFUSED, shipping=R$ 25 new
```

```notes
37 = "The read starts with the lagging replicas: it is the worst case. With R + W > N, it still reaches one that has v2."
63 = "Write REFUSED, but r1 and r2 already stored v2, and the read finds it. Quorum is not a transaction."
```

```typescript name=quorum-replicas.ts
type V = { version: number; value: string };
type Replica = { up: boolean; data: V };
let rs: Replica[] = [];

// writes in order until W replicas acknowledge
function write(w: number): boolean {
  let acks = 0;
  for (const r of rs) {
    if (acks === w) break;
    if (!r.up) continue;
    r.data = { version: 2, value: "shipping=R$ 25" };
    acks++;
  }
  return acks === w;
}

// worst case: starts with the lagging ones, at the end
function read(r: number): V | null {
  let highest: V | null = null;
  let answered = 0;
  for (let i = rs.length - 1;
      i >= 0 && answered < r; i--) {
    const rep = rs[i];
    if (!rep.up) continue;
    const d = rep.data;
    if (highest === null || d.version > highest.version)
      highest = d;
    answered++;
  }
  return answered === r ? highest : null;
}

function scenario(w: number, r: number, r3Up: boolean) {
  rs = [];
  for (let i = 0; i < 3; i++)
    rs.push({ up: true,
      data: { version: 1, value: "shipping=R$ 20" } });
  rs[2].up = r3Up; // is r3 up?
  const ok = write(w);
  const got = read(r)!;
  const sign = r + w > 3 ? " > " : " <= ";
  console.log(`W=${w} R=${r} (R+W${sign}N): `
    + (ok ? "" : "write REFUSED, ")
    + got.value
    + (got.version === 2 ? " new" : " OLD"));
}

console.log("N=3, writes v2, reads:");
scenario(1, 1, true);
scenario(2, 1, true);
scenario(2, 2, true);
scenario(1, 3, true);
console.log("r3 down:");
scenario(2, 2, false);
scenario(3, 1, false);
```

```output
N=3, writes v2, reads:
W=1 R=1 (R+W <= N): shipping=R$ 20 OLD
W=2 R=1 (R+W <= N): shipping=R$ 20 OLD
W=2 R=2 (R+W > N): shipping=R$ 25 new
W=1 R=3 (R+W > N): shipping=R$ 25 new
r3 down:
W=2 R=2 (R+W > N): shipping=R$ 25 new
W=3 R=1 (R+W > N): write REFUSED, shipping=R$ 25 new
```

```notes
21 = "The read starts with the lagging replicas: it is the worst case. With R + W > N, it still reaches one that has v2."
55 = "Write REFUSED, but r1 and r2 already stored v2, and the read finds it. Quorum is not a transaction."
```

## VectorClock.java

```java
import java.util.Arrays;

public class VectorClock {
    // one counter per replica
    record VC(int[] v) {
        VC tick(int i) {
            int[] x = v.clone();
            x[i]++;
            return new VC(x);
        }
        VC merge(VC o, int i) {
            int[] x = new int[v.length];
            for (int k = 0; k < x.length; k++)
                x[k] = Math.max(v[k], o.v[k]);
            x[i]++;
            return new VC(x);
        }
        // no position greater and one smaller
        boolean isBefore(VC o) {
            boolean smaller = false;
            for (int k = 0; k < v.length; k++) {
                if (v[k] > o.v[k]) return false;
                if (v[k] < o.v[k]) smaller = true;
            }
            return smaller;
        }
        public String toString() {
            return Arrays.toString(v);
        }
    }

    static void show(String na, VC a,
                     String nb, VC b) {
        String r = "CONCURRENT: conflict";
        if (a.isBefore(b)) r = na + " before " + nb;
        if (b.isBefore(a)) r = nb + " before " + na;
        System.out.println(na + " and " + nb
            + ": " + r);
    }

    public static void main(String[] args) {
        // replica 0 writes "1 T-shirt"
        VC base = new VC(new int[2]).tick(0);
        // replica 1 receives that write
        VC r1 = base.merge(new VC(new int[2]), 1);
        VC a = base.tick(0); // 0: adds a cap
        VC b = r1.tick(1);   // 1: removes the T-shirt
        System.out.println("a (cap)      = " + a);
        System.out.println("b (T-shirt)  = " + b);
        show("a", a, "b", b);
        VC c = a.merge(b, 0); // merges both
        System.out.println("c (merge)    = " + c);
        show("a", a, "c", c);
        show("b", b, "c", c);
    }
}
```

```output
a (cap)      = [2, 0]
b (T-shirt)  = [1, 2]
a and b: CONCURRENT: conflict
c (merge)    = [3, 2]
a and c: a before c
b and c: b before c
```

```notes
4 = "The Lamport clock is a single counter: if a caused b, L(a) < L(b). The converse doesn't hold, so it can't find concurrency."
50 = "Each one has a greater position: neither saw the other. By the wall clock, one of them would silently vanish."
```

```kotlin name=vector_clock.kt
// one counter per replica
data class VC(val v: List<Int>) {
    fun tick(i: Int) = VC(v.mapIndexed { k, n ->
        if (k == i) n + 1 else n
    })

    fun merge(o: VC, i: Int) =
        VC(v.zip(o.v) { x, y -> maxOf(x, y) }).tick(i)

    // no position greater and one smaller
    fun isBefore(o: VC) =
        v.indices.none { v[it] > o.v[it] } &&
            v.indices.any { v[it] < o.v[it] }

    override fun toString() = "$v"
}

fun show(na: String, a: VC, nb: String, b: VC) {
    val relation = when {
        a.isBefore(b) -> "$na before $nb"
        b.isBefore(a) -> "$nb before $na"
        else -> "CONCURRENT: conflict"
    }
    println("$na and $nb: $relation")
}

fun main() {
    val zero = VC(listOf(0, 0))
    // replica 0 writes "1 T-shirt"
    val base = zero.tick(0)
    // replica 1 receives that write
    val r1 = base.merge(zero, 1)
    val a = base.tick(0) // 0: adds a cap
    val b = r1.tick(1)   // 1: removes the T-shirt
    println("a (cap)      = $a")
    println("b (T-shirt)  = $b")
    show("a", a, "b", b)
    val c = a.merge(b, 0) // merges both
    println("c (merge)    = $c")
    show("a", a, "c", c)
    show("b", b, "c", c)
}
```

```output
a (cap)      = [2, 0]
b (T-shirt)  = [1, 2]
a and b: CONCURRENT: conflict
c (merge)    = [3, 2]
a and c: a before c
b and c: b before c
```

```notes
2 = "The Lamport clock is a single counter: if a caused b, L(a) < L(b). The converse doesn't hold, so it can't find concurrency."
22 = "Each one has a greater position: neither saw the other. By the wall clock, one of them would silently vanish."
```

```python name=vector_clock.py
# one counter per replica, in a tuple
Clock = tuple[int, ...]


def tick(clock: Clock, i: int) -> Clock:
    return tuple(c + (k == i) for k, c in enumerate(clock))


def merge(a: Clock, b: Clock, i: int) -> Clock:
    return tick(tuple(map(max, a, b)), i)


# no position greater and one smaller
def is_before(a: Clock, b: Clock) -> bool:
    return a != b and all(x <= y for x, y in zip(a, b))


def show(na: str, a: Clock, nb: str, b: Clock) -> None:
    result = "CONCURRENT: conflict"
    if is_before(a, b):
        result = f"{na} before {nb}"
    elif is_before(b, a):
        result = f"{nb} before {na}"
    print(f"{na} and {nb}: {result}")


base = tick((0, 0), 0)  # replica 0 writes "1 T-shirt"
r1 = merge(base, (0, 0), 1)  # replica 1 receives that write
a = tick(base, 0)  # 0: adds a cap
b = tick(r1, 1)    # 1: removes the T-shirt
print(f"a (cap)      = {a}")
print(f"b (T-shirt)  = {b}")
show("a", a, "b", b)
c = merge(a, b, 0)  # merges both
print(f"c (merge)    = {c}")
show("a", a, "c", c)
show("b", b, "c", c)
```

```output
a (cap)      = (2, 0)
b (T-shirt)  = (1, 2)
a and b: CONCURRENT: conflict
c (merge)    = (3, 2)
a and c: a before c
b and c: b before c
```

```notes
6 = "A tuple never changes: each step builds a new clock. The Lamport clock is a single counter and can't find concurrency."
33 = "Each one has a greater position: neither saw the other. By the wall clock, one of them would silently vanish."
```

```go name=vector_clock.go
package main

import (
	"fmt"
	"slices"
)

// one counter per replica
type vc []int

func (v vc) tick(i int) vc {
	x := slices.Clone(v)
	x[i]++
	return x
}

func (v vc) merge(o vc, i int) vc {
	x := slices.Clone(v)
	for k := range x {
		x[k] = max(x[k], o[k])
	}
	x[i]++
	return x
}

// no position greater and one smaller
func (v vc) isBefore(o vc) bool {
	smaller := false
	for k := range v {
		if v[k] > o[k] {
			return false
		}
		if v[k] < o[k] {
			smaller = true
		}
	}
	return smaller
}

func show(na string, a vc, nb string, b vc) {
	r := "CONCURRENT: conflict"
	if a.isBefore(b) {
		r = na + " before " + nb
	}
	if b.isBefore(a) {
		r = nb + " before " + na
	}
	fmt.Printf("%s and %s: %s\n", na, nb, r)
}

func main() {
	// replica 0 writes "1 T-shirt"
	base := vc{0, 0}.tick(0)
	// replica 1 receives that write
	r1 := base.merge(vc{0, 0}, 1)
	a := base.tick(0) // 0: adds a cap
	b := r1.tick(1)   // 1: removes the T-shirt
	fmt.Println("a (cap)      =", a)
	fmt.Println("b (T-shirt)  =", b)
	show("a", a, "b", b)
	c := a.merge(b, 0) // merges both
	fmt.Println("c (merge)    =", c)
	show("a", a, "c", c)
	show("b", b, "c", c)
}
```

```output
a (cap)      = [2 0]
b (T-shirt)  = [1 2]
a and b: CONCURRENT: conflict
c (merge)    = [3 2]
a and c: a before c
b and c: b before c
```

```notes
9 = "The Lamport clock is a single counter: if a caused b, L(a) < L(b). The converse doesn't hold, so it can't find concurrency."
60 = "Each one has a greater position: neither saw the other. By the wall clock, one of them would silently vanish."
```

```typescript name=vector-clock.ts
// one counter per replica
type VC = number[];

function tick(v: VC, i: number): VC {
  const x = [...v];
  x[i]++;
  return x;
}

function merge(a: VC, b: VC, i: number): VC {
  return tick(a.map((n, k) => Math.max(n, b[k])), i);
}

// no position greater and one smaller
function isBefore(a: VC, b: VC): boolean {
  let smaller = false;
  for (let k = 0; k < a.length; k++) {
    if (a[k] > b[k]) return false;
    if (a[k] < b[k]) smaller = true;
  }
  return smaller;
}

const text = (v: VC) => `[${v.join(", ")}]`;

function show(na: string, a: VC, nb: string, b: VC) {
  let r = "CONCURRENT: conflict";
  if (isBefore(a, b)) r = `${na} before ${nb}`;
  if (isBefore(b, a)) r = `${nb} before ${na}`;
  console.log(`${na} and ${nb}: ${r}`);
}

// replica 0 writes "1 T-shirt"
const base = tick([0, 0], 0);
// replica 1 receives that write
const r1 = merge(base, [0, 0], 1);
const a = tick(base, 0); // 0: adds a cap
const b = tick(r1, 1);   // 1: removes the T-shirt
console.log("a (cap)      = " + text(a));
console.log("b (T-shirt)  = " + text(b));
show("a", a, "b", b);
const c = merge(a, b, 0); // merges both
console.log("c (merge)    = " + text(c));
show("a", a, "c", c);
show("b", b, "c", c);
```

```output
a (cap)      = [2, 0]
b (T-shirt)  = [1, 2]
a and b: CONCURRENT: conflict
c (merge)    = [3, 2]
a and c: a before c
b and c: b before c
```

```notes
1 = "The Lamport clock is a single counter: if a caused b, L(a) < L(b). The converse doesn't hold, so it can't find concurrency."
41 = "Each one has a greater position: neither saw the other. By the wall clock, one of them would silently vanish."
```

```panel
kind = "text"
title = "Last write wins"
lines = [
  "**LWW** (Last Write Wins) keeps the highest timestamp. Cassandra does this per column.",
  "It converges, but silently discards a write, and what decides which one is the skew between clocks.",
]
```

# Majority, term and leader

- Consensus: agreeing on the same sequence of commands with some machines down. Raft uses one leader per term.
- Without a heartbeat, the follower becomes a candidate in the next term. Each node votes once per term, only for a log as up to date as its own.
- Committed is the entry in a majority of the logs. Majorities intersect: one leader per term, and the new one has everything committed.
- Saw a higher term, obeys. Without a majority, stops writing: 3 or 5 nodes, never 4, in different zones.

## ideia.md

```md
# Only what the majority copied counts
On call: the coordinator vanished? Whoever notices first asks for votes.
- **Election**: the follower with no heartbeat becomes a candidate, adds 1 to the **term** and asks for votes.
- **Replication**: the client talks only to the leader, which sends the command on.
- **Commit**: an entry in a majority of the logs becomes committed and is never undone.
- Saw a higher term? Obeys and goes back to being a follower.
```

```notes
3 = "Drawn between 150 and 300 ms in the paper: two candidates at once become rare."
5 = "Found in etcd, which stores Kubernetes state; in KRaft, Kafka's only mode since 4.0; in Consul."
```

```panel
kind = "flow"
title = "One round of Raft"
steps = [
  "follower",
  "candidate",
  "leader",
  "AppendEntries",
  "commit",
]
```

## Voting.java

```java
public class Voting {
    static int majority(int n) {
        return n / 2 + 1;
    }

    // end of the log: term and index of the last
    record Node(String id, int term,
                int index) {}

    // n1, the leader, went down. Entry 3 is in
    // n0, n1 and n2: majority, so committed.
    static Node[] alive = {
        new Node("n0", 1, 3), new Node("n2", 1, 3),
        new Node("n3", 1, 2), new Node("n4", 1, 2)};

    // election rule: is the candidate's log at
    // least as up to date as mine?
    static boolean upToDate(Node cand, Node me) {
        return cand.term() > me.term()
            || (cand.term() == me.term()
                && cand.index() >= me.index());
    }

    static void election(Node cand, int term) {
        int votes = 1; // votes for itself
        for (Node me : alive) {
            if (me == cand) continue;
            if (upToDate(cand, me)) votes++;
            else System.out.println("  " + me.id()
                + " denies: " + cand.id()
                + "'s log is behind");
        }
        System.out.println("term " + term
            + ": " + cand.id() + " has " + votes
            + " of 5 -> " + (votes >= majority(5)
                ? "LEADER" : "loses"));
    }

    public static void main(String[] args) {
        for (int n = 3; n <= 5; n++)
            System.out.println("N=" + n
                + ": majority " + majority(n)
                + ", tolerates " + (n - majority(n))
                + " failure(s)");
        election(alive[3], 2); // n4, without entry 3
        election(alive[0], 3); // n0, up to date

        // n1 comes back thinking it leads term 1
        int mine = 1, fromMessage = 3;
        if (fromMessage > mine)
            System.out.println("n1 sees term "
                + fromMessage + ": becomes follower");
    }
}
```

```output
N=3: majority 2, tolerates 1 failure(s)
N=4: majority 3, tolerates 1 failure(s)
N=5: majority 3, tolerates 2 failure(s)
  n0 denies: n4's log is behind
  n2 denies: n4's log is behind
term 2: n4 has 2 of 5 -> loses
term 3: n0 has 4 of 5 -> LEADER
n1 sees term 3: becomes follower
```

```notes
28 = "In Raft, the vote is also one per term; omitted here. The full simulation is on the page."
43 = "N=4 tolerates 1 failure, same as N=3: the fourth node only adds latency."
50 = "No arguing: updates the term and becomes a follower."
```

```kotlin name=voting.kt
fun majority(n: Int) = n / 2 + 1

// end of the log: term and index of the last
data class Node(val id: String, val term: Int,
                val index: Int)

// n1, the leader, went down. Entry 3 is in
// n0, n1 and n2: majority, so committed.
val alive = listOf(
    Node("n0", 1, 3), Node("n2", 1, 3),
    Node("n3", 1, 2), Node("n4", 1, 2))

// election rule: is the candidate's log at
// least as up to date as mine?
fun upToDate(cand: Node, me: Node) = compareValuesBy(
    cand, me, Node::term, Node::index) >= 0

fun election(cand: Node, term: Int) {
    val (yes, no) = (alive - cand)
        .partition { upToDate(cand, it) }
    for (me in no) println("  ${me.id} denies: " +
        "${cand.id}'s log is behind")
    val votes = yes.size + 1 // votes for itself
    val result =
        if (votes >= majority(5)) "LEADER" else "loses"
    println("term $term: ${cand.id} has $votes " +
        "of 5 -> $result")
}

fun main() {
    for (n in 3..5)
        println("N=$n: majority ${majority(n)}, " +
            "tolerates ${n - majority(n)} failure(s)")
    election(alive[3], term = 2) // n4, without entry 3
    election(alive[0], term = 3) // n0, up to date

    // n1 comes back thinking it leads term 1
    val mine = 1
    val fromMessage = 3
    if (fromMessage > mine)
        println("n1 sees term $fromMessage: " +
            "becomes follower")
}
```

```output
N=3: majority 2, tolerates 1 failure(s)
N=4: majority 3, tolerates 1 failure(s)
N=5: majority 3, tolerates 2 failure(s)
  n0 denies: n4's log is behind
  n2 denies: n4's log is behind
term 2: n4 has 2 of 5 -> loses
term 3: n0 has 4 of 5 -> LEADER
n1 sees term 3: becomes follower
```

```notes
19 = "In Raft, the vote is also one per term; omitted here. The full simulation is on the page."
33 = "N=4 tolerates 1 failure, same as N=3: the fourth node only adds latency."
40 = "No arguing: updates the term and becomes a follower."
```

```python name=voting.py
from typing import NamedTuple


def majority(n: int) -> int:
    return n // 2 + 1


# end of the log: term and index of the last
class Node(NamedTuple):
    id: str
    term: int
    index: int


# n1, the leader, went down. Entry 3 is in
# n0, n1 and n2: majority, so committed.
ALIVE = [Node("n0", 1, 3), Node("n2", 1, 3),
         Node("n3", 1, 2), Node("n4", 1, 2)]


# election rule: is the candidate's log at
# least as up to date as mine?
def up_to_date(cand: Node, me: Node) -> bool:
    return (cand.term, cand.index) >= (me.term, me.index)


def election(cand: Node, term: int) -> None:
    votes = 1  # votes for itself
    for me in ALIVE:
        if me == cand:
            continue
        if up_to_date(cand, me):
            votes += 1
        else:
            print(f"  {me.id} denies: {cand.id}'s log is behind")
    result = "LEADER" if votes >= majority(5) else "loses"
    print(f"term {term}: {cand.id} has {votes} of 5 -> {result}")


for n in range(3, 6):
    print(f"N={n}: majority {majority(n)},"
          f" tolerates {n - majority(n)} failure(s)")
election(ALIVE[3], 2)  # n4, without entry 3
election(ALIVE[0], 3)  # n0, up to date

# n1 comes back thinking it leads term 1
mine, from_message = 1, 3
if from_message > mine:
    print(f"n1 sees term {from_message}: becomes follower")
```

```output
N=3: majority 2, tolerates 1 failure(s)
N=4: majority 3, tolerates 1 failure(s)
N=5: majority 3, tolerates 2 failure(s)
  n0 denies: n4's log is behind
  n2 denies: n4's log is behind
term 2: n4 has 2 of 5 -> loses
term 3: n0 has 4 of 5 -> LEADER
n1 sees term 3: becomes follower
```

```notes
24 = "Tuples compare item by item: the term decides, the index breaks the tie. In Raft, the vote is also one per term; omitted here."
40 = "N=4 tolerates 1 failure, like N=3."
48 = "Updates the term and follows."
```

```go name=voting.go
package main

import "fmt"

func majority(n int) int {
	return n/2 + 1
}

// end of the log: term and index of the last
type node struct {
	id          string
	term, index int
}

// n1, the leader, went down. Entry 3 is in
// n0, n1 and n2: majority, so committed.
var alive = []*node{
	{"n0", 1, 3}, {"n2", 1, 3},
	{"n3", 1, 2}, {"n4", 1, 2}}

// election rule: is the candidate's log at
// least as up to date as mine?
func upToDate(cand, me *node) bool {
	return cand.term > me.term ||
		(cand.term == me.term &&
			cand.index >= me.index)
}

func election(cand *node, term int) {
	votes := 1 // votes for itself
	for _, me := range alive {
		if me == cand {
			continue
		}
		if upToDate(cand, me) {
			votes++
		} else {
			fmt.Println("  " + me.id + " denies: " +
				cand.id + "'s log is behind")
		}
	}
	result := "loses"
	if votes >= majority(5) {
		result = "LEADER"
	}
	fmt.Printf("term %d: %s has %d of 5 -> %s\n",
		term, cand.id, votes, result)
}

func main() {
	for n := 3; n <= 5; n++ {
		fmt.Printf("N=%d: majority %d, "+
			"tolerates %d failure(s)\n",
			n, majority(n), n-majority(n))
	}
	election(alive[3], 2) // n4, without entry 3
	election(alive[0], 3) // n0, up to date

	// n1 comes back thinking it leads term 1
	mine, fromMessage := 1, 3
	if fromMessage > mine {
		fmt.Printf("n1 sees term %d: "+
			"becomes follower\n", fromMessage)
	}
}
```

```output
N=3: majority 2, tolerates 1 failure(s)
N=4: majority 3, tolerates 1 failure(s)
N=5: majority 3, tolerates 2 failure(s)
  n0 denies: n4's log is behind
  n2 denies: n4's log is behind
term 2: n4 has 2 of 5 -> loses
term 3: n0 has 4 of 5 -> LEADER
n1 sees term 3: becomes follower
```

```notes
35 = "In Raft, the vote is also one per term; omitted here. The full simulation is on the page."
54 = "N=4 tolerates 1 failure, same as N=3: the fourth node only adds latency."
61 = "No arguing: updates the term and becomes a follower."
```

```typescript name=voting.ts
function majority(n: number): number {
  return Math.floor(n / 2) + 1;
}

// end of the log: term and index of the last
type RaftNode = { id: string; term: number; index: number };

// n1, the leader, went down. Entry 3 is in
// n0, n1 and n2: majority, so committed.
const alive: RaftNode[] = [
  { id: "n0", term: 1, index: 3 },
  { id: "n2", term: 1, index: 3 },
  { id: "n3", term: 1, index: 2 },
  { id: "n4", term: 1, index: 2 },
];

// election rule: is the candidate's log at
// least as up to date as mine?
function upToDate(cand: RaftNode, me: RaftNode): boolean {
  return cand.term > me.term
    || (cand.term === me.term
      && cand.index >= me.index);
}

function election(cand: RaftNode, term: number) {
  let votes = 1; // votes for itself
  for (const me of alive) {
    if (me === cand) continue;
    if (upToDate(cand, me)) votes++;
    else console.log(`  ${me.id} denies: `
      + `${cand.id}'s log is behind`);
  }
  const result = votes >= majority(5) ? "LEADER" : "loses";
  console.log(`term ${term}: ${cand.id} has ${votes}`
    + ` of 5 -> ${result}`);
}

for (let n = 3; n <= 5; n++)
  console.log(`N=${n}: majority ${majority(n)}, `
    + `tolerates ${n - majority(n)} failure(s)`);
election(alive[3], 2); // n4, without entry 3
election(alive[0], 3); // n0, up to date

// n1 comes back thinking it leads term 1
const mine = 1, fromMessage = 3;
if (fromMessage > mine)
  console.log(`n1 sees term ${fromMessage}: becomes follower`);
```

```output
N=3: majority 2, tolerates 1 failure(s)
N=4: majority 3, tolerates 1 failure(s)
N=5: majority 3, tolerates 2 failure(s)
  n0 denies: n4's log is behind
  n2 denies: n4's log is behind
term 2: n4 has 2 of 5 -> loses
term 3: n0 has 4 of 5 -> LEADER
n1 sees term 3: becomes follower
```

```notes
28 = "In Raft, the vote is also one per term; omitted here. The full simulation is on the page."
39 = "N=4 tolerates 1 failure, same as N=3: the fourth node only adds latency."
46 = "No arguing: updates the term and becomes a follower."
```

## incidente-zona.log

{{quiz:c3-incident-1}}

# Expiring lock and fencing token

- A lock with a TTL assumes the owner finishes before expiry. A GC pause, a frozen virtual machine or a slow network break that unnoticed.
- A longer TTL or Redlock only changes how long a pause must be to fail.
- The fence lives in the resource: each ownership gets an increasing token, which travels with the write, and the storage refuses a token lower than the highest it has seen.
- In the database it is an UPDATE with WHERE seen_token <= :token. No row changed? I lost ownership and stop.

## ideia.md

```md
# The lock is a promise in time
- Whoever paused doesn't know it paused: on waking up, it follows the code as if nothing happened.
- **Fencing token**: each ownership gets an increasing number, like Raft's term.
- The token goes along with the write. The resource refuses a token lower than the highest it has seen.
```

```panel
kind = "table"
title = "Attempts that are not enough"
header = ["Attempt", "Why it is not enough"]
rows = [
  ["longer TTL (Time To Live)", "it only asks for a longer pause"],
  ["Redlock", "it protects the lock, not the write: the pause remains"],
  ["checking the lock before writing", "the pause can fall between the check and the write"],
]
```

## incidente-cobranca.log

{{quiz:c4-incident-1}}

## armadilha.java

{{quiz:c4-trap-1}}

## FencingToken.java

```java
public class FencingToken {
    static class LockService {
        long next = 33;
        long grant(String who) {
            long token = next++; // grows
            System.out.println("lock for " + who
                + ", token " + token);
            return token;
        }
    }

    // the fence lives in the resource, not in the lock
    static class Storage {
        long highestSeen = 0;
        void write(String who, long token) {
            if (token < highestSeen) {
                System.out.println("REFUSED: "
                    + who + " came with " + token
                    + ", already saw " + highestSeen);
                return;
            }
            highestSeen = token;
            System.out.println(who
                + " wrote the batch with " + token);
        }
    }

    public static void main(String[] args) {
        var lock = new LockService();
        var storage = new Storage();
        long a = lock.grant("A");
        System.out.println("A pauses 41 s:"
            + " the lock expires");
        long b = lock.grant("B");
        storage.write("B", b);
        storage.write("A", a); // A wakes up and tries
    }
}
```

```output
lock for A, token 33
A pauses 41 s: the lock expires
lock for B, token 34
B wrote the batch with 34
REFUSED: A came with 33, already saw 34
```

```notes
5 = "In real life, etcd grants it, and the key's revision serves as the token."
16 = "In the database: UPDATE ... SET seen_token = :token WHERE id = :id AND seen_token <= :token. Zero rows affected: I lost ownership."
```

```kotlin name=fencing_token.kt
class LockService {
    private var next = 33L

    fun grant(who: String): Long {
        val token = next++ // grows
        println("lock for $who, token $token")
        return token
    }
}

// the fence lives in the resource, not in the lock
class Storage {
    private var highestSeen = 0L

    fun write(who: String, token: Long) {
        if (token >= highestSeen) {
            highestSeen = token
            println("$who wrote the batch with $token")
        } else {
            println("REFUSED: $who came with " +
                "$token, already saw $highestSeen")
        }
    }
}

fun main() {
    val lock = LockService()
    val storage = Storage()
    val a = lock.grant("A")
    println("A pauses 41 s: the lock expires")
    val b = lock.grant("B")
    storage.write("B", b)
    storage.write("A", a) // A wakes up and tries
}
```

```output
lock for A, token 33
A pauses 41 s: the lock expires
lock for B, token 34
B wrote the batch with 34
REFUSED: A came with 33, already saw 34
```

```notes
5 = "In real life, etcd grants it, and the key's revision serves as the token."
16 = "In the database: UPDATE ... SET seen_token = :token WHERE id = :id AND seen_token <= :token. Zero rows affected: I lost ownership."
```

```python name=fencing_token.py
from itertools import count


class LockService:
    def __init__(self) -> None:
        self._tokens = count(33)  # only grows

    def grant(self, who: str) -> int:
        token = next(self._tokens)
        print(f"lock for {who}, token {token}")
        return token


# the fence lives in the resource, not in the lock
class Storage:
    highest_seen = 0

    def write(self, who: str, token: int) -> None:
        if token < self.highest_seen:
            print(f"REFUSED: {who} came with {token},"
                  f" already saw {self.highest_seen}")
            return
        self.highest_seen = token
        print(f"{who} wrote the batch with {token}")


lock, storage = LockService(), Storage()
a = lock.grant("A")
print("A pauses 41 s: the lock expires")
b = lock.grant("B")
storage.write("B", b)
storage.write("A", a)  # A wakes up and tries
```

```output
lock for A, token 33
A pauses 41 s: the lock expires
lock for B, token 34
B wrote the batch with 34
REFUSED: A came with 33, already saw 34
```

```notes
6 = "In real life, etcd grants it, and the key's revision serves as the token."
19 = "In the database: UPDATE ... SET seen_token = :token WHERE id = :id AND seen_token <= :token. Zero rows affected: I lost ownership."
```

```go name=fencing_token.go
package main

import "fmt"

type lockService struct{ next int64 }

func (l *lockService) grant(who string) int64 {
	token := l.next // grows
	l.next++
	fmt.Printf("lock for %s, token %d\n", who, token)
	return token
}

// the fence lives in the resource, not in the lock
type storage struct{ highestSeen int64 }

func (s *storage) write(who string, token int64) {
	if token < s.highestSeen {
		fmt.Printf("REFUSED: %s came with %d, "+
			"already saw %d\n",
			who, token, s.highestSeen)
		return
	}
	s.highestSeen = token
	fmt.Printf("%s wrote the batch with %d\n",
		who, token)
}

func main() {
	lock := &lockService{next: 33}
	store := &storage{}
	a := lock.grant("A")
	fmt.Println("A pauses 41 s: the lock expires")
	b := lock.grant("B")
	store.write("B", b)
	store.write("A", a) // A wakes up and tries
}
```

```output
lock for A, token 33
A pauses 41 s: the lock expires
lock for B, token 34
B wrote the batch with 34
REFUSED: A came with 33, already saw 34
```

```notes
8 = "In real life, etcd grants it."
18 = "In the database: UPDATE ... SET seen_token = :token WHERE id = :id AND seen_token <= :token. Zero rows affected: I lost ownership."
```

```typescript name=fencing-token.ts
class LockService {
  next = 33;
  grant(who: string): number {
    const token = this.next++; // grows
    console.log(`lock for ${who}, token ${token}`);
    return token;
  }
}

// the fence lives in the resource, not in the lock
class Storage {
  highestSeen = 0;
  write(who: string, token: number) {
    if (token < this.highestSeen) {
      console.log(`REFUSED: ${who} came with ${token}, `
        + `already saw ${this.highestSeen}`);
      return;
    }
    this.highestSeen = token;
    console.log(`${who} wrote the batch with ${token}`);
  }
}

const lock = new LockService();
const storage = new Storage();
const a = lock.grant("A");
console.log("A pauses 41 s: the lock expires");
const b = lock.grant("B");
storage.write("B", b);
storage.write("A", a); // A wakes up and tries
```

```output
lock for A, token 33
A pauses 41 s: the lock expires
lock for B, token 34
B wrote the batch with 34
REFUSED: A came with 33, already saw 34
```

```notes
4 = "In real life, etcd grants it, and the key's revision serves as the token."
14 = "In the database: UPDATE ... SET seen_token = :token WHERE id = :id AND seen_token <= :token. Zero rows affected: I lost ownership."
```

# Going deeper: what the interviewer digs into

- Pre-Vote and CheckQuorum stop a node on a flaky network from toppling a healthy leader by raising the term nonstop.
- An isolated leader still thinks it is the leader. ReadIndex confirms leadership with the majority before reading; in etcd, --consistency=s asks for a local read, which may be stale.
- Membership changes one at a time: the new node joins as a learner with no vote, is promoted, and only then does the old one leave.
- FLP: without a timing assumption, nobody guarantees that consensus terminates. Raft always keeps safety and depends on a timeout only for liveness.
- With several leaders, LWW silently loses a write. A CRDT converges without coordination, but doesn't guarantee a global invariant, like balance >= 0 or a unique name.

## incidente-mandato.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# Reads, members and the theoretical limit
- An isolated leader still thinks it is the leader and may answer a stale read.
- **ReadIndex**: before reading, the leader exchanges a heartbeat with the majority. The **lease** saves the round trip, but depends on clocks with bounded skew.
- On taking over, the leader writes a **no-op**: without a committed entry of its own term, it doesn't know how far the commit goes.
- etcd reads linearizable by default. `etcdctl get --consistency=s` reads local: fast and maybe stale.
- Membership change, one at a time: the new node joins as a **learner**, with no vote, is promoted, and only then does the old one leave.
- **FLP** (Fischer, Lynch and Paterson): without a timing assumption, nobody guarantees that consensus terminates.
```

```notes
7 = "Raft never decides wrong (safety), with any delay. It can only be left without a leader for a while (liveness), which depends on a timeout."
```

```panel
kind = "list"
title = "Conflict with several leaders"
items = [
  "**LWW**: the highest timestamp stays. It silently loses a write.",
  "Keep both versions (siblings) and let the application merge them on read.",
  "**CRDT** (Conflict-free Replicated Data Type): counter, set, collaborative text. It merges in any order.",
  "Each replica accepts the write on its own: nothing stops two replicas from, together, breaking a limit.",
]
```

```panel
kind = "text"
title = "Consistent prefix"
lines = [
  "Whoever reads sees the writes in the order they happened. It breaks when related writes land in different partitions, each replicating at its own pace.",
  "Defense: related writes in the same partition. Without that, causal metadata, such as version vectors.",
]
```
