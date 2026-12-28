+++
title = "Local-first and sync"
npc = "Copyist Baltazar Rascunho"
hello = [
  "I write in my own book first. The great ledger can wait for the courier.",
  "The hard part is not the writing. It is when two of us wrote at once.",
]
after = "Keep the copy, send the changes, and agree on how they join before they meet."

[techniques.write-local-first]
name = "Write locally first"
desc = "Save the change on the device and on the screen, and let a background sync send it."

[techniques.resend-without-doubling]
name = "Resend without doubling"
desc = "Give each change an id, so it can be sent again and applied once."

[techniques.merge-in-any-order]
name = "Merge in any order"
desc = "Choose a merge that gives the same result whatever the order and however often it runs."

[techniques.let-the-server-decide]
name = "Let the server decide"
desc = "Keep rules that span all copies, such as limits and permissions, on the server."
+++

# The device has its own copy

- **Local-first**: the app reads and writes a database on the device, and a **sync engine** carries changes to the server.
- The screen answers without waiting for the network, and works offline.
- The price: several copies that can differ for a while.

## idea.md

```md
# Your own book first
- A read cache helps with reading. A local-first copy also **accepts writes**, even offline.
- The screen reads from the local database, such as SQLite or IndexedDB, so it never waits for a round trip.
- A **sync engine** runs apart from the screen: it sends local changes and fetches the others'.
- It pays off most where people edit often and the signal is poor.
- The server does not go away: it stores, shares and checks. It stops being on the path of every click.
```

```notes
3 = "What the user sees is the local copy, so sync bugs look like the app changing its mind."
```

```panel
kind = "flow"
title = "A change, step by step"
steps = [
  "save locally",
  "show it",
  "keep it as pending",
  "send when there is a network",
  "clear it when the server confirms",
]
```

## Outbox.java

```java
import java.util.*;

public class Outbox {
    public static void main(String[] args) {
        var screen = new ArrayList<String>();
        var pending = new ArrayDeque<String>();
        var server = new ArrayList<String>();
        for (var item : List.of("milk", "eggs")) {
            screen.add(item);
            pending.add(item);
        }
        System.out.println("offline: screen=" + screen + " server=" + server);
        // the network is back
        while (!pending.isEmpty()) {
            server.add(pending.peek());
            pending.remove();
        }
        System.out.println("online:  screen=" + screen + " server=" + server);
    }
}
```

```output
offline: screen=[milk, eggs] server=[]
online:  screen=[milk, eggs] server=[milk, eggs]
```

```notes
10 = "The change is visible at once and waits to be sent."
16 = "Forget a change only after the server has taken it."
```

```kotlin name=outbox.kt
fun main() {
    val screen = mutableListOf<String>()
    val pending = ArrayDeque<String>()
    val server = mutableListOf<String>()
    for (item in listOf("milk", "eggs")) {
        screen.add(item)
        pending.add(item)
    }
    println("offline: screen=$screen server=$server")
    // the network is back
    while (pending.isNotEmpty()) {
        server.add(pending.first())
        pending.removeFirst()
    }
    println("online:  screen=$screen server=$server")
}
```

```output
offline: screen=[milk, eggs] server=[]
online:  screen=[milk, eggs] server=[milk, eggs]
```

```notes
7 = "The change is visible at once and waits to be sent."
13 = "Forget a change only after the server has taken it."
```

```go name=outbox.go
package main

import "fmt"

func main() {
	var screen, pending, server []string
	for _, item := range []string{"milk", "eggs"} {
		screen = append(screen, item)
		pending = append(pending, item)
	}
	fmt.Printf("offline: screen=%v server=%v\n", screen, server)
	// the network is back
	for len(pending) > 0 {
		server = append(server, pending[0])
		pending = pending[1:]
	}
	fmt.Printf("online:  screen=%v server=%v\n", screen, server)
}
```

```output
offline: screen=[milk eggs] server=[]
online:  screen=[milk eggs] server=[milk eggs]
```

```notes
9 = "The change is visible at once and waits to be sent."
15 = "Forget a change only after the server has taken it."
```

```typescript name=outbox.ts
const screen: string[] = [];
const pending: string[] = [];
const server: string[] = [];
const show = (list: string[]): string => `[${list.join(", ")}]`;

for (const item of ["milk", "eggs"]) {
  screen.push(item);
  pending.push(item);
}
console.log(`offline: screen=${show(screen)} server=${show(server)}`);
// the network is back
while (pending.length > 0) {
  server.push(pending[0]!);
  pending.shift();
}
console.log(`online:  screen=${show(screen)} server=${show(server)}`);
```

```output
offline: screen=[milk, eggs] server=[]
online:  screen=[milk, eggs] server=[milk, eggs]
```

```notes
7 = "The change is visible at once and waits to be sent."
14 = "Forget a change only after the server has taken it."
```

```python name=outbox.py
from collections import deque

screen, server = [], []
pending = deque()
for item in ["milk", "eggs"]:
    screen.append(item)
    pending.append(item)
print(f"offline: screen={screen} server={server}")
# the network is back
while pending:
    server.append(pending[0])
    pending.popleft()
print(f"online:  screen={screen} server={server}")
```

```output
offline: screen=['milk', 'eggs'] server=[]
online:  screen=['milk', 'eggs'] server=['milk', 'eggs']
```

```notes
6 = "The change is visible at once and waits to be sent."
12 = "Forget a change only after the server has taken it."
```

```ruby name=outbox.rb
screen = []
pending = []
server = []
%w[milk eggs].each do |item|
  screen << item
  pending << item
end
puts "offline: screen=#{screen} server=#{server}"
# the network is back
while (item = pending.first)
  server << item
  pending.shift
end
puts "online:  screen=#{screen} server=#{server}"
```

```output
offline: screen=["milk", "eggs"] server=[]
online:  screen=["milk", "eggs"] server=["milk", "eggs"]
```

```notes
6 = "The change is visible at once and waits to be sent."
12 = "Forget a change only after the server has taken it."
```

## incidente-tela-parada.log

{{quiz:c1-incident-1}}

# Sending changes safely

- Each change has an **id made on the device**, so a repeated send does not repeat the effect.
- The server numbers the changes, and a device asks for what came after its **cursor**.
- After fetching, pending changes are applied again on top: **rebase**.

## idea.md

```md
# Send, fetch, apply again
- The network can drop at any moment, even after the server got the change. So devices send again.
- The server keeps the ids it has applied and does not apply one twice.
- Send **what was done**, such as "add 2", not only the final value, so that two people's changes can both count.
- Show a change before the server confirms it (**optimistic** update).
- After a pull, start from the server's state and apply the still pending changes on top.
```

```notes
4 = "A final value hides intent: two devices that both set it to 7 keep only one change."
```

```panel
kind = "table"
title = "Two ways to send"
header = ["Send", "Two devices add 1 to 5"]
rows = [
  ["The new value (6)", "ends at 6"],
  ["The operation (+1)", "ends at 7"],
]
```

## Rebase.java

```java
import java.util.*;

public class Rebase {
    record Add(String id, int amount) {}

    static int screen(int confirmed, List<Add> pending) {
        for (var op : pending) confirmed += op.amount();
        return confirmed;
    }

    public static void main(String[] args) {
        var pending = new ArrayList<Add>();
        pending.add(new Add("p1", 2));
        pending.add(new Add("p2", 1));
        System.out.println("before pull: " + screen(5, pending));
        // pull: 5 + 4 from another device + p1, already applied
        var acknowledged = Set.of("p1");
        pending.removeIf(op -> acknowledged.contains(op.id()));
        System.out.println("after pull:  " + screen(11, pending));
    }
}
```

```output
before pull: 8
after pull:  12
```

```notes
7 = "The screen is the confirmed value plus what is still pending."
18 = "Changes the server already holds leave the pending list."
```

```kotlin name=rebase.kt
data class Add(val id: String, val amount: Int)

fun screen(confirmed: Int, pending: List<Add>): Int =
    confirmed + pending.sumOf { it.amount }

fun main() {
    val pending = mutableListOf(Add("p1", 2), Add("p2", 1))
    println("before pull: ${screen(5, pending)}")
    // pull: 5 + 4 from another device + p1, already applied
    val acknowledged = setOf("p1")
    pending.removeAll { it.id in acknowledged }
    println("after pull:  ${screen(11, pending)}")
}
```

```output
before pull: 8
after pull:  12
```

```notes
4 = "The screen is the confirmed value plus what is still pending."
11 = "Changes the server already holds leave the pending list."
```

```go name=rebase.go
package main

import (
	"fmt"
	"slices"
)

type Add struct {
	ID     string
	Amount int
}

func screen(confirmed int, pending []Add) int {
	for _, op := range pending {
		confirmed += op.Amount
	}
	return confirmed
}

func main() {
	pending := []Add{{"p1", 2}, {"p2", 1}}
	fmt.Println("before pull:", screen(5, pending))
	// pull: 5 + 4 from another device + p1, already applied
	acknowledged := map[string]bool{"p1": true}
	pending = slices.DeleteFunc(pending, func(op Add) bool {
		return acknowledged[op.ID]
	})
	fmt.Println("after pull: ", screen(11, pending))
}
```

```output
before pull: 8
after pull:  12
```

```notes
15 = "The screen is the confirmed value plus what is still pending."
25 = "Changes the server already holds leave the pending list."
```

```typescript name=rebase.ts
type Add = { id: string; amount: number };

function screen(confirmed: number, pending: Add[]): number {
  for (const op of pending) confirmed += op.amount;
  return confirmed;
}

let pending: Add[] = [];
pending.push({ id: "p1", amount: 2 });
pending.push({ id: "p2", amount: 1 });
console.log(`before pull: ${screen(5, pending)}`);
// pull: 5 + 4 from another device + p1, already applied
const acknowledged = new Set(["p1"]);
pending = pending.filter((op) => !acknowledged.has(op.id));
console.log(`after pull:  ${screen(11, pending)}`);
```

```output
before pull: 8
after pull:  12
```

```notes
4 = "The screen is the confirmed value plus what is still pending."
14 = "Changes the server already holds leave the pending list."
```

```python name=rebase.py
from dataclasses import dataclass

@dataclass(frozen=True)
class Add:
    id: str
    amount: int

def screen(confirmed, pending):
    return confirmed + sum(op.amount for op in pending)

pending = [Add("p1", 2), Add("p2", 1)]
print(f"before pull: {screen(5, pending)}")
# pull: 5 + 4 from another device + p1, already applied
acknowledged = {"p1"}
pending = [op for op in pending if op.id not in acknowledged]
print(f"after pull:  {screen(11, pending)}")
```

```output
before pull: 8
after pull:  12
```

```notes
9 = "The screen is the confirmed value plus what is still pending."
15 = "Changes the server already holds leave the pending list."
```

```ruby name=rebase.rb
Add = Data.define(:id, :amount)

def screen(confirmed, pending)
  confirmed + pending.sum(&:amount)
end

pending = [Add.new(id: "p1", amount: 2), Add.new(id: "p2", amount: 1)]
puts "before pull: #{screen(5, pending)}"
# pull: 5 + 4 from another device + p1, already applied
acknowledged = Set["p1"]
pending.reject! { acknowledged.include?(it.id) }
puts "after pull:  #{screen(11, pending)}"
```

```output
before pull: 8
after pull:  12
```

```notes
4 = "The screen is the confirmed value plus what is still pending."
11 = "Changes the server already holds leave the pending list."
```

## incidente-buraco.log

{{quiz:c2-incident-1}}

# When two copies changed the same thing

- Deciding by time (**last write wins**) is simple and can drop an edit, as seen in Consistency and consensus.
- Merging field by field keeps edits that touch different fields.
- A **CRDT** is built so that replicas that got the same changes end up equal.

## idea.md

```md
# Join without asking who was first
- A good merge gives the same result in any order, and running it again changes nothing.
- A **grow-only counter**: each replica counts its own additions, and merging keeps the highest number per replica.
- One common **set with removals** marks each addition with its own tag, and a removal drops the tags it has seen.
- Some collaborative text editors use sequence CRDTs, which give every character a stable position; others use Operational Transformation.
- A removed item often leaves a **tombstone**, a mark saying it was removed, so old copies do not bring it back.
```

```notes
2 = "Order and repetition do not matter when merge is commutative, associative and idempotent."
```

```panel
kind = "table"
title = "Choosing a conflict rule"
header = ["Rule", "Good for", "Loses"]
rows = [
  ["Last write wins", "a status, a setting", "the other edit"],
  ["Field by field", "forms, records", "edits to the same field"],
  ["CRDT", "counters, sets, text", "rules across items"],
]
```

## Counter.java

```java
import java.util.*;

public class Counter {
    static Map<String, Integer> merge(Map<String, Integer> a,
                                      Map<String, Integer> b) {
        var out = new TreeMap<>(a);
        b.forEach((replica, n) -> out.merge(replica, n, Math::max));
        return out;
    }

    static int total(Map<String, Integer> counter) {
        return counter.values().stream().mapToInt(n -> n).sum();
    }

    public static void main(String[] args) {
        var phone = Map.of("phone", 3);
        var laptop = Map.of("laptop", 2);
        var once = merge(phone, laptop);
        System.out.println(once + " = " + total(once));
        var again = merge(once, phone);
        System.out.println(again + " = " + total(again));
        System.out.println(merge(laptop, phone).equals(once));
    }
}
```

```output
{laptop=2, phone=3} = 5
{laptop=2, phone=3} = 5
true
```

```notes
7 = "Each replica only raises its own number, so the highest one is the newest."
20 = "Merging what was already merged changes nothing."
```

```kotlin name=counter.kt
fun merge(a: Map<String, Int>, b: Map<String, Int>): Map<String, Int> {
    val out = a.toSortedMap()
    for ((replica, n) in b) out.merge(replica, n, ::maxOf)
    return out
}

fun total(counter: Map<String, Int>) = counter.values.sum()

fun main() {
    val phone = mapOf("phone" to 3)
    val laptop = mapOf("laptop" to 2)
    val once = merge(phone, laptop)
    println("$once = ${total(once)}")
    val again = merge(once, phone)
    println("$again = ${total(again)}")
    println(merge(laptop, phone) == once)
}
```

```output
{laptop=2, phone=3} = 5
{laptop=2, phone=3} = 5
true
```

```notes
3 = "Each replica only raises its own number, so the highest one is the newest."
14 = "Merging what was already merged changes nothing."
```

```go name=counter.go
package main

import (
	"fmt"
	"maps"
)

func merge(a, b map[string]int) map[string]int {
	out := maps.Clone(a)
	for replica, n := range b {
		out[replica] = max(out[replica], n)
	}
	return out
}

func total(counter map[string]int) int {
	sum := 0
	for _, n := range counter {
		sum += n
	}
	return sum
}

func main() {
	phone := map[string]int{"phone": 3}
	laptop := map[string]int{"laptop": 2}
	once := merge(phone, laptop)
	fmt.Println(once, "=", total(once))
	again := merge(once, phone)
	fmt.Println(again, "=", total(again))
	fmt.Println(maps.Equal(merge(laptop, phone), once))
}
```

```output
map[laptop:2 phone:3] = 5
map[laptop:2 phone:3] = 5
true
```

```notes
11 = "Each replica only raises its own number, so the highest one is the newest."
29 = "Merging what was already merged changes nothing."
```

```typescript name=counter.ts
type Counter = Map<string, number>;

function merge(a: Counter, b: Counter): Counter {
  const out = new Map(a);
  for (const [replica, n] of b) {
    out.set(replica, Math.max(out.get(replica) ?? 0, n));
  }
  return out;
}

function total(counter: Counter): number {
  return [...counter.values()].reduce((sum, n) => sum + n, 0);
}

function show(counter: Counter): string {
  const parts = [...counter].sort().map(([replica, n]) => `${replica}=${n}`);
  return `{${parts.join(", ")}}`;
}

const phone: Counter = new Map([["phone", 3]]);
const laptop: Counter = new Map([["laptop", 2]]);
const once = merge(phone, laptop);
console.log(`${show(once)} = ${total(once)}`);
const again = merge(once, phone);
console.log(`${show(again)} = ${total(again)}`);
console.log(show(merge(laptop, phone)) === show(once));
```

```output
{laptop=2, phone=3} = 5
{laptop=2, phone=3} = 5
true
```

```notes
6 = "Each replica only raises its own number, so the highest one is the newest."
24 = "Merging what was already merged changes nothing."
```

```python name=counter.py
def merge(a, b):
    out = dict(a)
    for replica, n in b.items():
        out[replica] = max(out.get(replica, 0), n)
    return out

def show(counter):
    parts = ", ".join(f"{r}={n}" for r, n in sorted(counter.items()))
    return f"{{{parts}}} = {sum(counter.values())}"

phone = {"phone": 3}
laptop = {"laptop": 2}
once = merge(phone, laptop)
print(show(once))
print(show(merge(once, phone)))
print(merge(laptop, phone) == once)
```

```output
{laptop=2, phone=3} = 5
{laptop=2, phone=3} = 5
True
```

```notes
4 = "Each replica only raises its own number, so the highest one is the newest."
15 = "Merging what was already merged changes nothing."
```

```ruby name=counter.rb
def merge(one, two)
  one.merge(two) { |_replica, x, y| [x, y].max }
end

def show(counter)
  parts = counter.sort.map { |replica, n| "#{replica}=#{n}" }
  "{#{parts.join(", ")}} = #{counter.values.sum}"
end

phone = { "phone" => 3 }
laptop = { "laptop" => 2 }
once = merge(phone, laptop)
puts show(once)
puts show(merge(once, phone))
puts merge(laptop, phone) == once
```

```output
{laptop=2, phone=3} = 5
{laptop=2, phone=3} = 5
true
```

```notes
2 = "Each replica only raises its own number, so the highest one is the newest."
14 = "Merging what was already merged changes nothing."
```

## armadilha.java

{{quiz:c3-trap-1}}

# What the server must still decide

- A rule that needs to see everything, such as the last free seat, cannot be decided on a device.
- The server checks who may change what, on every push.
- Devices can stay old for a long time, and keep old data.

## idea.md

```md
# Limits of the local copy
- Two offline devices can both take the last seat. Accept it as **pending** and let the server confirm.
- A device is not trusted: the server checks permission for each change, not just once at sign-in.
- Send a device only the data its user may see.
- Old app versions can keep sending old shapes of data for months.
- Tombstones and the change log cannot grow forever, so decide how long they are kept.
```

```panel
kind = "list"
title = "Ask before going local-first"
items = [
  "Can two people change this at once, and what should happen?",
  "Which rules need to see every copy?",
  "How long can a device stay offline?",
]
```

## incidente-prazo.log

{{quiz:c4-incident-1}}
