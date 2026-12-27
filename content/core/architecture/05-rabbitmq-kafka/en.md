+++
title = "Queues and logs: RabbitMQ and Kafka"
npc = "Harbormaster Anacleto"
hello = [
  "On my dock there are two ways to handle a message.",
  "In the queue, the stevedore takes the crate and it leaves the dock. In the logbook, everything is written down, and each island reads at its own pace.",
]
after = "Same order, same key, same boat. That way nothing arrives before its time."

[techniques.partition-key]
name = "Partition key from the id"
desc = "Publish with the key = the entity id: same key, same partition, and the events of that order arrive in order."

[techniques.partitions-cap-parallelism]
name = "Partitions set the parallelism"
desc = "In a consumer group each partition has only one consumer: a consumer beyond the number of partitions sits idle, and more throughput needs more partitions."

[techniques.log-replay]
name = "A log to reread history"
desc = "Whoever needs to read the past uses a log (Kafka) with its own group and auto.offset.reset=earliest; in a queue, what was acknowledged is already gone."
+++

# Queue erases, log keeps

- In a queue, each message goes to one consumer and vanishes on the ack; with no ack, it is redelivered. Two services receiving everything need a queue each.
- In a log, reading does not erase: each consumer group keeps its offset, and a new group can reread what retention still holds.
- A new group with no saved offset starts at latest, the default, seeing only what arrives later. To reread history, earliest.
- I choose by main need: tasks and routing by rule, RabbitMQ; several independent readers and replay, Kafka.

## ideia.md

```md
# Queue erases, log keeps
A **message broker** decouples producers from consumers.
- A **queue** (RabbitMQ) is the registry-office ticket: called, served, gone from the board.
- The broker delivers and waits for the **ack**. Acked, it deletes. No ack, because the consumer crashed, it redelivers.
- Consumers of one queue **compete**: each message goes to just one.
- A **log** (Kafka) is the condo's incident book: each entry gets an **offset** and stays until retention expires (7 days by default), read or not.
- The reader is a **consumer group**, with its own offset. Going back in time is changing the offset.
```

```notes
4 = "Both models need processors that withstand duplicates. Ms. Hildegarda, next on the dock, teaches how."
```

```panel
kind = "table"
title = "The two models"
header = ["", "Queue", "Log"]
rows = [
  ["does reading erase?", "yes, on the ack", "no; only retention erases"],
  ["two services receive everything", "one queue for each", "one group for each"],
  ["a service that arrives later", "new queue: only later ones", "new group: rereads the retained"],
  ["going back in time", "impossible: already erased", "change the offset"],
]
```

## QueueAndLog.java

```java
import java.util.*;

public class QueueAndLog {
    public static void main(String[] args) {
        var msgs = List.of("p1", "p2", "p3", "p4");

        // queue: consumers compete
        Deque<String> queue = new ArrayDeque<>(msgs);
        String[] cons = {"billing", "invoice"};
        int i = 0;
        while (!queue.isEmpty()) {
            String m = queue.poll(); // ack: deletes
            System.out.println("queue " + m + " -> "
                + cons[i++ % 2]);
        }
        System.out.println("queue after: " + queue);

        // log: reading does not erase; offset per group
        Map<String, Integer> offset = new TreeMap<>();
        offset.put("billing", 4);
        offset.put("invoice", 1);
        offset.put("antifraud", 0); // new group
        for (var g : offset.entrySet()) {
            var missing = msgs.subList(g.getValue(),
                msgs.size());
            System.out.println("log " + g.getKey()
                + " still reads " + missing);
        }
    }
}
```

```output
queue p1 -> billing
queue p2 -> invoice
queue p3 -> billing
queue p4 -> invoice
queue after: []
log antifraud still reads [p1, p2, p3, p4]
log billing still reads []
log invoice still reads [p2, p3, p4]
```

```notes
12 = "Here poll delivers and acks in one go. On a broker they are two steps."
22 = "A new group at offset 0 is earliest. The default would start at the end."
```

```kotlin name=queue_and_log.kt
fun main() {
    val msgs = listOf("p1", "p2", "p3", "p4")

    // queue: consumers compete
    val queue = ArrayDeque(msgs)
    val consumers = listOf("billing", "invoice")
    var turn = 0
    while (queue.isNotEmpty()) {
        val msg = queue.removeFirst() // ack: deletes
        println("queue $msg -> ${consumers[turn++ % 2]}")
    }
    println("queue after: $queue")

    // log: reading does not erase; offset per group
    val offsets = sortedMapOf(
        "billing" to 4, "invoice" to 1)
    offsets["antifraud"] = 0 // new group
    for ((group, offset) in offsets) {
        println("log $group still reads " +
            "${msgs.drop(offset)}")
    }
}
```

```output
queue p1 -> billing
queue p2 -> invoice
queue p3 -> billing
queue p4 -> invoice
queue after: []
log antifraud still reads [p1, p2, p3, p4]
log billing still reads []
log invoice still reads [p2, p3, p4]
```

```notes
9 = "Here `removeFirst` delivers and acks in one go. On a broker they are two steps."
17 = "A new group at offset 0 is earliest. The default would start at the end."
```

```python name=queue_and_log.py
from collections import deque
from itertools import cycle

msgs = ["p1", "p2", "p3", "p4"]

# queue: consumers compete
queue = deque(msgs)
consumers = cycle(["billing", "invoice"])
while queue:
    msg = queue.popleft()  # ack: deletes
    print(f"queue {msg} -> {next(consumers)}")
print(f"queue after: {list(queue)}")

# log: reading does not erase; offset per group
offsets = {"billing": 4, "invoice": 1}
offsets["antifraud"] = 0  # new group
for group, offset in sorted(offsets.items()):
    print(f"log {group} still reads {msgs[offset:]}")
```

```output
queue p1 -> billing
queue p2 -> invoice
queue p3 -> billing
queue p4 -> invoice
queue after: []
log antifraud still reads ['p1', 'p2', 'p3', 'p4']
log billing still reads []
log invoice still reads ['p2', 'p3', 'p4']
```

```notes
10 = "Here popleft delivers and acks in one go. On a broker they are two steps."
16 = "A new group at offset 0 is earliest. The default would start at the end."
```

```go name=queue_and_log.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

func main() {
	msgs := []string{"p1", "p2", "p3", "p4"}

	// queue: consumers compete
	queue := make(chan string, len(msgs))
	for _, m := range msgs {
		queue <- m
	}
	close(queue)
	cons := []string{"billing", "invoice"}
	i := 0
	for m := range queue { // ack: deletes
		fmt.Println("queue", m, "->", cons[i%2])
		i++
	}
	fmt.Println("queue after:", len(queue))

	// log: reading does not erase; offset per group
	offset := map[string]int{
		"billing":   4,
		"invoice":   1,
		"antifraud": 0, // new group
	}
	for _, g := range slices.Sorted(maps.Keys(offset)) {
		fmt.Println("log", g, "still reads",
			msgs[offset[g]:])
	}
}
```

```output
queue p1 -> billing
queue p2 -> invoice
queue p3 -> billing
queue p4 -> invoice
queue after: 0
log antifraud still reads [p1 p2 p3 p4]
log billing still reads []
log invoice still reads [p2 p3 p4]
```

```notes
20 = "Range delivers and removes at once. A broker separates delivery and ack."
30 = "A new group at offset 0 is earliest. The default would start at the end."
```

```typescript name=queue-and-log.ts
const msgs = ["p1", "p2", "p3", "p4"];

// queue: consumers compete
const queue = [...msgs];
const cons = ["billing", "invoice"];
let i = 0;
while (queue.length > 0) {
  const m = queue.shift(); // ack: deletes
  console.log(`queue ${m} -> ${cons[i++ % 2]}`);
}
console.log(`queue after: [${queue.join(", ")}]`);

// log: reading does not erase; offset per group
const offset = new Map<string, number>();
offset.set("billing", 4);
offset.set("invoice", 1);
offset.set("antifraud", 0); // new group
for (const g of [...offset.keys()].sort()) {
  const missing = msgs.slice(offset.get(g));
  console.log(`log ${g} still reads [${missing.join(", ")}]`);
}
```

```output
queue p1 -> billing
queue p2 -> invoice
queue p3 -> billing
queue p4 -> invoice
queue after: []
log antifraud still reads [p1, p2, p3, p4]
log billing still reads []
log invoice still reads [p2, p3, p4]
```

```notes
8 = "Here shift delivers and acks in one go. On a broker they are two steps."
17 = "A new group at offset 0 is earliest. The default would start at the end."
```

```panel
kind = "list"
title = "Really going back in time"
items = [
  "`kafka-consumer-groups --reset-offsets --to-earliest`",
  "Moves the group's offset to the start of what is retained.",
]
```

## incidente-antifraude.log

{{quiz:c1-incident-1}}

# RabbitMQ: the exchange routes, the prefetch spreads

- The producer publishes to an exchange with a routing key; the bindings copy the message to each matching queue, and what matches nothing is discarded silently.
- direct compares the whole key; topic matches patterns with * (one word) and # (zero or more); fanout copies to all bound queues.
- Prefetch is how many unacked messages a consumer holds: high gives throughput, low (1 to 10) spreads slow tasks. Spring uses 250.
- No loss: a quorum queue, replicated by Raft, and publisher confirms on the producer.

## ideia.md

```md
# The exchange routes, the prefetch spreads
RabbitMQ speaks **AMQP** (Advanced Message Queuing Protocol). Like the post office: counter, sorting, mailbag.
- The producer publishes to an **exchange** with a **routing key**. The exchange stores nothing.
- The **bindings** ("queue X wants such a key") copy the message to each matching queue. None matched: **discarded silently**.
- **direct**: same key. **topic**: a pattern with `*` (one word) and `#` (zero or more). **fanout**: every bound queue.
- **Prefetch**: how many unacked messages a consumer may hold. The plain AMQP client has no limit; Spring AMQP uses 250.
- No loss: a **quorum queue**, replicated with Raft (mirrored queues left in 4.0), and **publisher confirms** on the producer.
```

```notes
4 = "mandatory=true returns it to the producer; an alternate exchange collects it. Spring's returns is on the Spring island."
```

```python name=ideia.md
# The exchange routes, the prefetch spreads
RabbitMQ speaks **AMQP** (Advanced Message Queuing Protocol). Like the post office: counter, sorting, mailbag.
- The producer publishes to an **exchange** with a **routing key**. The exchange stores nothing.
- The **bindings** ("queue X wants such a key") copy the message to each matching queue. None matched: **discarded silently**.
- **direct**: same key. **topic**: a pattern with `*` (one word) and `#` (zero or more). **fanout**: every bound queue.
- **Prefetch**: how many unacked messages a consumer may hold. pika and aio-pika have no limit until you call `basic_qos` or `set_qos`.
- No loss: a **quorum queue**, replicated with Raft (mirrored queues left in 4.0), and **publisher confirms** on the producer.
```

```notes
4 = "mandatory=True returns it to the producer; an alternate exchange collects it."
```

```panel
kind = "table"
title = "Topic exchange of lab 2"
header = ["binding", "order.created.sp", "order.created"]
rows = [
  ["`order.created.*`", "receives", "no: one word short"],
  ["`*.*.sp`", "receives", "no"],
  ["`payment.#`", "no", "no"],
  ["`#`", "receives", "receives"],
]
```

## Topic.java

```java
import java.util.*;

public class Topic {
    // * = exactly one word; # = zero or more
    static boolean matches(String[] p, int i,
            String[] k, int j) {
        if (i == p.length) return j == k.length;
        if (p[i].equals("#")) {
            for (int t = j; t <= k.length; t++)
                if (matches(p, i + 1, k, t)) return true;
            return false;
        }
        return j < k.length
            && (p[i].equals("*") || p[i].equals(k[j]))
            && matches(p, i + 1, k, j + 1);
    }

    public static void main(String[] a) {
        Map<String, String> binds =
            new LinkedHashMap<>();
        binds.put("order.created.*", "q.invoicing");
        binds.put("*.*.sp", "q.sp");
        binds.put("payment.#", "q.reconciliation");
        binds.put("order.#", "q.audit");
        var keys = List.of("order.created.sp",
            "order.created", "stock.low.mg");
        for (var rk : keys) {
            var queues = new ArrayList<String>();
            binds.forEach((b, q) -> {
                if (matches(b.split("\\."), 0,
                    rk.split("\\."), 0)) queues.add(q);
            });
            System.out.println(rk + " -> " + (queues
                .isEmpty() ? "discarded" : queues));
        }
    }
}
```

```output
order.created.sp -> [q.invoicing, q.sp, q.audit]
order.created -> [q.audit]
stock.low.mg -> discarded
```

```notes
24 = "The # accepts zero or more words. Alone, as in the table, it would catch everything."
34 = "No binding matched: the exchange discards it, and the producer never finds out."
```

```kotlin name=topic.kt
// * = exactly one word; # = zero or more
fun matches(p: List<String>, k: List<String>): Boolean =
    when (p.firstOrNull()) {
        null -> k.isEmpty()
        "#" -> (0..k.size).any {
            matches(p.drop(1), k.drop(it))
        }
        else -> k.isNotEmpty() &&
            (p[0] == "*" || p[0] == k[0]) &&
            matches(p.drop(1), k.drop(1))
    }

fun main() {
    val bindings = mapOf(
        "order.created.*" to "q.invoicing",
        "*.*.sp" to "q.sp",
        "payment.#" to "q.reconciliation",
        "order.#" to "q.audit")
    val keys = listOf("order.created.sp",
        "order.created", "stock.low.mg")
    for (rk in keys) {
        val queues = bindings.filterKeys {
            matches(it.split("."), rk.split("."))
        }.values
        println("$rk -> " + if (queues.isEmpty())
            "discarded" else "$queues")
    }
}
```

```output
order.created.sp -> [q.invoicing, q.sp, q.audit]
order.created -> [q.audit]
stock.low.mg -> discarded
```

```notes
5 = "The # accepts zero or more words. Alone, as in the table, it would catch everything."
26 = "No binding matched: the exchange discards it, and the producer never finds out."
```

```python name=topic.py
# * = exactly one word; # = zero or more
def matches(pattern: list[str], key: list[str]) -> bool:
    match pattern:
        case []:
            return not key
        case ["#", *rest]:
            return any(matches(rest, key[i:])
                       for i in range(len(key) + 1))
        case [word, *rest]:
            return (bool(key) and word in ("*", key[0])
                    and matches(rest, key[1:]))


BINDINGS = {
    "order.created.*": "q.invoicing",
    "*.*.sp": "q.sp",
    "payment.#": "q.reconciliation",
    "order.#": "q.audit",
}

for rk in ["order.created.sp", "order.created",
           "stock.low.mg"]:
    queues = [queue for binding, queue in BINDINGS.items()
              if matches(binding.split("."), rk.split("."))]
    print(f"{rk} -> {queues or 'discarded'}")
```

```output
order.created.sp -> ['q.invoicing', 'q.sp', 'q.audit']
order.created -> ['q.audit']
stock.low.mg -> discarded
```

```notes
7 = "The # accepts zero or more words. Alone, as in the table, it would catch everything."
25 = "No binding matched: the exchange discards it, and the producer never finds out."
```

```go name=topic.go
package main

import (
	"fmt"
	"strings"
)

// * = exactly one word; # = zero or more
func matches(p, k []string) bool {
	if len(p) == 0 {
		return len(k) == 0
	}
	if p[0] == "#" {
		for t := range len(k) + 1 {
			if matches(p[1:], k[t:]) {
				return true
			}
		}
		return false
	}
	return len(k) > 0 &&
		(p[0] == "*" || p[0] == k[0]) &&
		matches(p[1:], k[1:])
}

type binding struct{ pattern, queue string }

func main() {
	binds := []binding{
		{"order.created.*", "q.invoicing"},
		{"*.*.sp", "q.sp"},
		{"payment.#", "q.reconciliation"},
		{"order.#", "q.audit"},
	}
	keys := []string{"order.created.sp",
		"order.created", "stock.low.mg"}
	for _, rk := range keys {
		var queues []string
		for _, b := range binds {
			if matches(strings.Split(b.pattern, "."),
				strings.Split(rk, ".")) {
				queues = append(queues, b.queue)
			}
		}
		if len(queues) == 0 {
			fmt.Println(rk, "-> discarded")
			continue
		}
		fmt.Println(rk, "->", queues)
	}
}
```

```output
order.created.sp -> [q.invoicing q.sp q.audit]
order.created -> [q.audit]
stock.low.mg -> discarded
```

```notes
14 = "The # accepts zero or more words. Alone, as in the table, it would catch everything."
46 = "No binding matched: the exchange discards it, and the producer never finds out."
```

```typescript name=topic.ts
// * = exactly one word; # = zero or more
function matches(p: string[], i: number,
    k: string[], j: number): boolean {
  if (i === p.length) return j === k.length;
  if (p[i] === "#") {
    for (let t = j; t <= k.length; t++)
      if (matches(p, i + 1, k, t)) return true;
    return false;
  }
  return j < k.length
    && (p[i] === "*" || p[i] === k[j])
    && matches(p, i + 1, k, j + 1);
}

const binds = new Map<string, string>();
binds.set("order.created.*", "q.invoicing");
binds.set("*.*.sp", "q.sp");
binds.set("payment.#", "q.reconciliation");
binds.set("order.#", "q.audit");
const keys = ["order.created.sp",
  "order.created", "stock.low.mg"];
for (const rk of keys) {
  const queues: string[] = [];
  binds.forEach((q, b) => {
    if (matches(b.split("."), 0,
      rk.split("."), 0)) queues.push(q);
  });
  console.log(rk + " -> " + (queues.length === 0
    ? "discarded" : `[${queues.join(", ")}]`));
}
```

```output
order.created.sp -> [q.invoicing, q.sp, q.audit]
order.created -> [q.audit]
stock.low.mg -> discarded
```

```notes
19 = "The # accepts zero or more words. Alone, as in the table, it would catch everything."
29 = "No binding matched: the exchange discards it, and the producer never finds out."
```

```panel
kind = "text"
track = "java"
title = "In Spring"
caption = "Publish to the exchange, never straight to the queue."
lines = [
  "`rabbit.convertAndSend(\"orders\",`",
  "`    \"order.paid.sp\", ev);`",
]
```

## incidente-pdf.log

{{quiz:c2-incident-1}}

# Kafka: the key gives the order, the partition gives the ceiling

- A topic is divided into partitions, each one a separate log, and order exists only inside each partition.
- The key picks the partition by hash: same order id, same partition, same order. With no key, there is no order among the events.
- In a consumer group, each partition has only one consumer: the ones beyond the number of partitions sit idle. More throughput needs more partitions.
- Adding partitions changes the divisor: some keys switch partitions and lose their order during the transition.

## ideia.md

```md
# The key gives the order, the partition gives the ceiling
In a restaurant, table 12 always goes through the same register, and each ticket reel has just one cook.
- A topic has **partitions**, each one a separate log. Order holds only **inside** the partition.
- With a key: partition = murmur2(key) % N. Same key, same partition, same order.
- With no key: the **sticky partitioner** spreads by batch, with no order among them.
- In the group, each partition has **only one consumer**. Someone joined or left, the **rebalance** redistributes.
- More partitions later **change the divisor**: some keys switch partitions.
```

```python name=ideia.md
# The key gives the order, the partition gives the ceiling
In a restaurant, table 12 always goes through the same register, and each ticket reel has just one cook.
- A topic has **partitions**, each one a separate log. Order holds only **inside** the partition.
- With a key: partition = murmur2(key) % N. Same key, same partition, same order.
- With no key: aiokafka draws a random partition for each record, with no order among them.
- In the group, each partition has **only one consumer**. Someone joined or left, the **rebalance** redistributes.
- More partitions later **change the divisor**: some keys switch partitions.
```

```panel
kind = "flow"
title = "The path of an event"
caption = "Created, paid and shipped of order-1001 follow the same path, in order."
steps = [
  "`order-1001`",
  "murmur2 % 3",
  "P0",
  "C1",
]
```

## Partitions.java

```java
import java.util.*;

public class Partitions {
    static int partition(String key, int n) {
        return Math.floorMod(key.hashCode(), n);
    }

    // Range: P / C consecutive partitions per
    // consumer; the first ones take one extra
    static Map<String, List<Integer>> range(
            int parts, int cons) {
        Map<String, List<Integer>> out =
            new LinkedHashMap<>();
        int base = parts / cons;
        int extra = parts % cons, p = 0;
        for (int i = 0; i < cons; i++) {
            var ps = new ArrayList<Integer>();
            int n = base + (i < extra ? 1 : 0);
            for (int j = 0; j < n; j++) ps.add(p++);
            out.put("C" + (i + 1), ps);
        }
        return out;
    }

    public static void main(String[] a) {
        String k1 = "order-1001";
        for (var ev : List.of("created", "paid",
                "shipped"))
            System.out.println(k1 + " " + ev
                + " -> P" + partition(k1, 3));

        int changed = 0;
        for (int i = 1001; i <= 1010; i++) {
            String k = "order-" + i;
            if (partition(k, 3) != partition(k, 6))
                changed++;
        }
        System.out.println("from 3 to 6 partitions: "
            + changed + " of 10 keys changed");

        for (int c = 1; c <= 4; c++)
            System.out.println(c + " consumer(s): "
                + range(3, c));
    }
}
```

```output
order-1001 created -> P2
order-1001 paid -> P2
order-1001 shipped -> P2
from 3 to 6 partitions: 5 of 10 keys changed
1 consumer(s): {C1=[0, 1, 2]}
2 consumer(s): {C1=[0, 1], C2=[2]}
3 consumer(s): {C1=[0], C2=[1], C3=[2]}
4 consumer(s): {C1=[0], C2=[1], C3=[2], C4=[]}
```

```notes
5 = "The real producer uses murmur2 on the key bytes, and there order-1001 lands on P0. The idea is the same."
42 = "With 4 consumers and 3 partitions, C4 gets [] and sits idle in the group."
```

```kotlin name=partitions.kt
fun partition(key: String, n: Int) =
    key.hashCode().mod(n)

// Range: P / C consecutive partitions per
// consumer; the first ones take one extra
fun range(parts: Int,
          consumers: Int): Map<String, List<Int>> {
    var next = 0
    return (0..<consumers).associate { i ->
        val extra = if (i < parts % consumers) 1 else 0
        val size = parts / consumers + extra
        "C${i + 1}" to List(size) { next++ }
    }
}

fun main() {
    val order = "order-1001"
    for (ev in listOf("created", "paid", "shipped"))
        println("$order $ev -> P${partition(order, 3)}")

    val changed = (1001..1010).count {
        val k = "order-$it"
        partition(k, 3) != partition(k, 6)
    }
    println("from 3 to 6 partitions: " +
        "$changed of 10 keys changed")

    for (c in 1..4)
        println("$c consumer(s): ${range(3, c)}")
}
```

```output
order-1001 created -> P2
order-1001 paid -> P2
order-1001 shipped -> P2
from 3 to 6 partitions: 5 of 10 keys changed
1 consumer(s): {C1=[0, 1, 2]}
2 consumer(s): {C1=[0, 1], C2=[2]}
3 consumer(s): {C1=[0], C2=[1], C3=[2]}
4 consumer(s): {C1=[0], C2=[1], C3=[2], C4=[]}
```

```notes
2 = "The real producer uses murmur2 on the key bytes: there order-1001 lands on P0. Same idea, with `mod` giving 0 to n-1."
28 = "With 4 consumers and 3 partitions, C4 gets [] and sits idle in the group."
```

```python name=partitions.py
from zlib import crc32


def partition(key: str, n: int) -> int:
    return crc32(key.encode()) % n


# Range: P / C consecutive partitions per
# consumer; the first ones take one extra
def assign(parts: int, consumers: int):
    base, extra = divmod(parts, consumers)
    out, start = {}, 0
    for i in range(consumers):
        size = base + (i < extra)
        out[f"C{i + 1}"] = list(range(start, start + size))
        start += size
    return out


for event in ("created", "paid", "shipped"):
    print(f"order-1001 {event} -> P{partition('order-1001', 3)}")

keys = [f"order-{i}" for i in range(1001, 1011)]
changed = sum(partition(k, 3) != partition(k, 6) for k in keys)
print(f"from 3 to 6 partitions: {changed} of 10 keys changed")

for c in range(1, 5):
    print(f"{c} consumer(s): {assign(3, c)}")
```

```output
order-1001 created -> P0
order-1001 paid -> P0
order-1001 shipped -> P0
from 3 to 6 partitions: 2 of 10 keys changed
1 consumer(s): {'C1': [0, 1, 2]}
2 consumer(s): {'C1': [0, 1], 'C2': [2]}
3 consumer(s): {'C1': [0], 'C2': [1], 'C3': [2]}
4 consumer(s): {'C1': [0], 'C2': [1], 'C3': [2], 'C4': []}
```

```notes
5 = "Not the built-in hash: for str it changes on every run. aiokafka uses murmur2, as Java does; confluent-kafka uses CRC32 by default."
27 = "With 4 consumers and 3 partitions, C4 gets [] and sits idle in the group."
```

```go name=partitions.go
package main

import (
	"fmt"
	"hash/fnv"
)

func partition(key string, n int) int {
	h := fnv.New32a()
	h.Write([]byte(key))
	return int(h.Sum32() % uint32(n))
}

// Range: P / C consecutive partitions per
// consumer; the first ones take one extra
func assign(parts, cons int) [][]int {
	base, extra := parts/cons, parts%cons
	out := make([][]int, cons)
	p := 0
	for i := range cons {
		n := base
		if i < extra {
			n++
		}
		for range n {
			out[i] = append(out[i], p)
			p++
		}
	}
	return out
}

func main() {
	k1 := "order-1001"
	for _, ev := range []string{"created", "paid",
		"shipped"} {
		fmt.Printf("%s %s -> P%d\n", k1, ev,
			partition(k1, 3))
	}

	changed := 0
	for i := 1001; i <= 1010; i++ {
		k := fmt.Sprintf("order-%d", i)
		if partition(k, 3) != partition(k, 6) {
			changed++
		}
	}
	fmt.Printf("from 3 to 6 partitions: "+
		"%d of 10 keys changed\n", changed)

	for c := 1; c <= 4; c++ {
		fmt.Println(c, "consumer(s):", assign(3, c))
	}
}
```

```output
order-1001 created -> P1
order-1001 paid -> P1
order-1001 shipped -> P1
from 3 to 6 partitions: 3 of 10 keys changed
1 consumer(s): [[0 1 2]]
2 consumer(s): [[0 1] [2]]
3 consumer(s): [[0] [1] [2]]
4 consumer(s): [[0] [1] [2] []]
```

```notes
11 = "FNV here. The reference producer uses murmur2 on the key bytes, and each client has its own default: check before mixing producers."
52 = "With 4 consumers and 3 partitions, the fourth gets [] and sits idle in the group."
```

```typescript name=partitions.ts
function partition(key: string, n: number): number {
  let h = 0; // a simple string hash
  for (let i = 0; i < key.length; i++)
    h = (Math.imul(31, h) + key.charCodeAt(i)) | 0;
  return ((h % n) + n) % n;
}

// Range: P / C consecutive partitions per
// consumer; the first ones take one extra
function range(parts: number, cons: number): string {
  const out: string[] = [];
  const base = Math.floor(parts / cons);
  const extra = parts % cons;
  let p = 0;
  for (let i = 0; i < cons; i++) {
    const ps: number[] = [];
    const n = base + (i < extra ? 1 : 0);
    for (let j = 0; j < n; j++) ps.push(p++);
    out.push(`C${i + 1}=[${ps.join(", ")}]`);
  }
  return `{${out.join(", ")}}`;
}

const k1 = "order-1001";
for (const ev of ["created", "paid", "shipped"])
  console.log(`${k1} ${ev} -> P${partition(k1, 3)}`);

let changed = 0;
for (let i = 1001; i <= 1010; i++) {
  const k = `order-${i}`;
  if (partition(k, 3) !== partition(k, 6)) changed++;
}
console.log(`from 3 to 6 partitions: ${changed} of 10 keys changed`);

for (let c = 1; c <= 4; c++)
  console.log(`${c} consumer(s): ${range(3, c)}`);
```

```output
order-1001 created -> P2
order-1001 paid -> P2
order-1001 shipped -> P2
from 3 to 6 partitions: 5 of 10 keys changed
1 consumer(s): {C1=[0, 1, 2]}
2 consumer(s): {C1=[0, 1], C2=[2]}
3 consumer(s): {C1=[0], C2=[1], C3=[2]}
4 consumer(s): {C1=[0], C2=[1], C3=[2], C4=[]}
```

```notes
5 = "Kafka's Java producer uses murmur2 on the key bytes, and there order-1001 lands on P0. The idea is the same."
36 = "With 4 consumers and 3 partitions, C4 gets [] and sits idle in the group."
```

```panel
kind = "text"
track = "java"
title = "In Spring"
caption = "`partitions` is the group's parallelism ceiling."
lines = [
  "`kafka.send(\"orders\", \"order-\" + id, ev);`",
  "`TopicBuilder.name(\"orders\").partitions(6).replicas(3)`",
]
```

```panel
kind = "text"
track = "python"
title = "In Python"
caption = "`num_partitions` is the group's parallelism ceiling."
lines = [
  "`NewTopic(\"orders\", num_partitions=6,`",
  "`    replication_factor=3)`",
  "aiokafka takes the key and the value as `bytes`, unless you set a serializer.",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

# Don't lose, don't get stuck

- With acks=all, the leader confirms only when the in-sync replicas have written. With factor 3 and min.insync.replicas=2, losing two brokers makes the topic refuse writes rather than risk loss.
- Two detectors: the heartbeat catches the dead process (session.timeout.ms, 45 s); max.poll.interval.ms (5 min) catches the live one that is slow between two poll() calls.
- A slow batch gets the consumer kicked out, the commit fails and the batch restarts from zero, in a loop. Fix: smaller batch, timeout on the external call, idempotent handler.
- Delay is lag per partition; alert on lag that only grows.

## ideia.md

```md
# Don't lose, don't get stuck
- Each partition has a **leader** and followers. Those that are up to date form the **ISR** (In-Sync Replicas).
- **acks=all**: the leader confirms only when the ISR has written. **min.insync.replicas** is the minimum to accept the write.
- Since Kafka 3.0, the producer comes with acks=all and **idempotence** on.
- A dead process stops the **heartbeat** and leaves at session.timeout.ms (45 s). A live, slow one leaves at **max.poll.interval.ms** (5 min between two poll() calls).
- **Lag** = log end offset minus the offset the group committed, per partition.
```

```notes
4 = "It only deduplicates retries from the same producer session. Exactly-once is Ms. Hildegarda's."
6 = "Lag in records is not delay in time: it depends on throughput. The alarm is lag that only grows."
```

```python name=ideia.md
# Don't lose, don't get stuck
- Each partition has a **leader** and followers. Those that are up to date form the **ISR** (In-Sync Replicas).
- **acks=all**: the leader confirms only when the ISR has written. **min.insync.replicas** is the minimum to accept the write.
- In aiokafka the producer starts with acks=1 and idempotence off (the Java client turns both on): set `enable_idempotence=True`.
- A dead process stops the **heartbeat** and leaves at session_timeout_ms (10 s in aiokafka). A live, slow one leaves at **max.poll.interval.ms** (5 min between two poll() calls).
- **Lag** = log end offset minus the offset the group committed, per partition.
```

```notes
4 = "It only deduplicates retries from the same producer session. Exactly-once is Ms. Hildegarda's."
6 = "Lag in records is not delay in time: it depends on throughput. The alarm is lag that only grows."
```

```panel
kind = "table"
title = "What I configure"
header = ["config", "default", "what I set"]
rows = [
  ["`acks`", "all", "all"],
  ["`min.insync.replicas`", "1", "2, with factor 3"],
  ["`max.poll.records`", "500", "lower, if the handler calls the network"],
  ["`max.poll.interval.ms`", "5 min", "keep"],
  ["`auto.offset.reset`", "latest", "earliest on a new group that needs the past"],
]
```

```panel
kind = "table"
track = "python"
title = "In aiokafka"
header = ["config", "default"]
rows = [
  ["`acks`", "1"],
  ["`max_poll_records`", "None"],
  ["`enable_auto_commit`", "True"],
]
```

## Batch.java

```java
public class Batch {
    static final long LIMIT_S = 300; // 5 min

    static void batch(String name, int records,
            long msPerRecord) {
        long s = records * msPerRecord / 1000;
        System.out.println(name + ": " + records
            + " x " + msPerRecord + " ms = " + s
            + " s -> "
            + (s > LIMIT_S ? "KICKED OUT" : "ok"));
    }

    public static void main(String[] a) {
        batch("default", 500, 700);
        batch("smaller batch", 50, 700);
        // read timeout of 1 s: the worst case
        batch("timeout only", 500, 1000);
    }
}
```

```output
default: 500 x 700 ms = 350 s -> KICKED OUT
smaller batch: 50 x 700 ms = 35 s -> ok
timeout only: 500 x 1000 ms = 500 s -> KICKED OUT
```

```notes
2 = "It is the default max.poll.interval.ms: the maximum time between two poll() calls."
17 = "The timeout alone is not enough. But with no read timeout, one record can hold the loop forever."
```

```kotlin name=batch.kt
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.minutes

val LIMIT = 5.minutes

fun batch(name: String, records: Int,
          perRecord: Duration) {
    val total = perRecord * records
    val verdict =
        if (total > LIMIT) "KICKED OUT" else "ok"
    println("$name: $records x " +
        "${perRecord.inWholeMilliseconds} ms = " +
        "${total.inWholeSeconds} s -> $verdict")
}

fun main() {
    batch("default", 500, 700.milliseconds)
    batch("smaller batch", 50, 700.milliseconds)
    // read timeout of 1 s: the worst case
    batch("timeout only", 500, 1000.milliseconds)
}
```

```output
default: 500 x 700 ms = 350 s -> KICKED OUT
smaller batch: 50 x 700 ms = 35 s -> ok
timeout only: 500 x 1000 ms = 500 s -> KICKED OUT
```

```notes
5 = "It is the default max.poll.interval.ms: the maximum time between two poll() calls."
21 = "The timeout alone is not enough. But with no read timeout, one record can hold the loop forever."
```

```python name=batch.py
LIMIT_S = 300  # 5 min


def batch(name: str, records: int, ms_per_record: int) -> None:
    seconds = records * ms_per_record // 1000
    verdict = "KICKED OUT" if seconds > LIMIT_S else "ok"
    print(f"{name}: {records} x {ms_per_record} ms"
          f" = {seconds} s -> {verdict}")


batch("default", 500, 700)
batch("smaller batch", 50, 700)
# read timeout of 1 s: the worst case
batch("timeout only", 500, 1000)
```

```output
default: 500 x 700 ms = 350 s -> KICKED OUT
smaller batch: 50 x 700 ms = 35 s -> ok
timeout only: 500 x 1000 ms = 500 s -> KICKED OUT
```

```notes
1 = "In aiokafka, max_poll_interval_ms: the limit between two getmany() calls."
14 = "The timeout alone is not enough."
```

```go name=batch.go
package main

import (
	"fmt"
	"time"
)

const limit = 5 * time.Minute

func batch(name string, records int,
	perRecord time.Duration) {
	total := time.Duration(records) * perRecord
	verdict := "ok"
	if total > limit {
		verdict = "KICKED OUT"
	}
	fmt.Printf("%s: %d x %v = %v -> %s\n", name,
		records, perRecord, total, verdict)
}

func main() {
	batch("default", 500, 700*time.Millisecond)
	batch("smaller batch", 50, 700*time.Millisecond)
	// read timeout of 1 s: the worst case
	batch("timeout only", 500, time.Second)
}
```

```output
default: 500 x 700ms = 5m50s -> KICKED OUT
smaller batch: 50 x 700ms = 35s -> ok
timeout only: 500 x 1s = 8m20s -> KICKED OUT
```

```notes
8 = "5 min is the Java client default. Check your Go library."
25 = "The timeout alone is not enough. But with no read timeout, one record can hold the loop forever."
```

```typescript name=batch.ts
const LIMIT_S = 300; // 5 min

function batch(name: string, records: number,
    msPerRecord: number) {
  const s = Math.floor((records * msPerRecord) / 1000);
  console.log(`${name}: ${records} x ${msPerRecord}`
    + ` ms = ${s} s -> `
    + (s > LIMIT_S ? "KICKED OUT" : "ok"));
}

batch("default", 500, 700);
batch("smaller batch", 50, 700);
// read timeout of 1 s: the worst case
batch("timeout only", 500, 1000);
```

```output
default: 500 x 700 ms = 350 s -> KICKED OUT
smaller batch: 50 x 700 ms = 35 s -> ok
timeout only: 500 x 1000 ms = 500 s -> KICKED OUT
```

```notes
1 = "Default max.poll.interval.ms of the Java client and librdkafka: the longest gap between polls."
14 = "Not enough alone, but without AbortSignal.timeout a slow call holds the consumer for minutes."
```

## incidente-rebalance.log

{{quiz:c4-incident-1}}

# Going deeper: what the interviewer digs into

- With Range (eager), every rebalance stops the group. The CooperativeStickyAssignor moves only what changes owner, and static membership lets the pod restart without a rebalance.
- In Kafka 4.0, KIP-848 has the broker compute the split without stopping the group, but the client must opt in with group.protocol=consumer, and max.poll.interval.ms still applies.
- Retention waits for no one: with an offset before the start of the log, latest jumps to the end and discards the middle. State per key needs cleanup.policy=compact.
- More workers than partitions: more partitions, parallelism inside the consumer, or a queue (RabbitMQ or share group), which loses the order per key.

## rebalance.md

```md
# What stops on deploy
- Classic protocol with **Range** (eager): everyone drops their partitions and waits for the new split.
- The **CooperativeStickyAssignor** revokes only the partitions that change owner.
- **Static membership**: a fixed `group.instance.id`, like the pod name in a StatefulSet. Back before session.timeout.ms, it gets the same partitions, with no rebalance.
- **KIP-848** (KIP: Kafka Improvement Proposal), ready in Kafka 4.0: the broker computes the split, and each member only drops or gains what changed.
- The client must opt in with `group.protocol=consumer`. Session timeout and heartbeat become broker config.
```

```notes
6 = "It migrates without stopping the group, in a rolling restart with the new config. max.poll.interval.ms stays on the client."
```

```python name=rebalance.md
# What stops on deploy
- Classic protocol, eager: everyone drops their partitions and waits for the new split. aiokafka's default assignor is **RoundRobin** (Java's starts with Range).
- aiokafka has no **CooperativeStickyAssignor**: its `StickyPartitionAssignor` keeps the split similar, but everyone still drops everything first.
- **Static membership**: a fixed `group_instance_id`, like the pod name in a StatefulSet. Back before session_timeout_ms, it gets the same partitions, with no rebalance.
- **KIP-848** (KIP: Kafka Improvement Proposal), ready in Kafka 4.0: the broker computes the split, and each member only drops or gains what changed.
- `group.protocol=consumer` is a confluent-kafka setting.
```

```panel
kind = "table"
title = "In a rolling deploy"
header = ["mechanism", "what stops"]
rows = [
  ["Range (eager)", "the whole group, twice per pod"],
  ["CooperativeSticky", "only the partitions that change owner"],
  ["static membership", "nothing, if the pod returns within session.timeout.ms"],
  ["KIP-848", "only what changes, without stopping the group"],
]
```

## incidente-retencao.log

{{quiz:c5-incident-1}}

## share-groups.md

```md
# 6 partitions, 50 workers
In a consumer group, 44 would sit idle. Three ways out:
- **More partitions**: remaps keys and costs resources on the broker.
- **Parallelism inside the consumer**: an internal pool; you keep the order per key and commit only what finished.
- **Queue**: RabbitMQ, or a **share group** in Kafka 4.2+. Each record is locked for 30 s to one consumer and acknowledged one by one; past 5 deliveries, it is archived.
- The price of the share group is the **order**: the same key can run on two consumers at the same time.
```

```panel
kind = "list"
title = "When I still choose RabbitMQ"
items = [
  "headers exchange: routes by header",
  "TTL (Time To Live) and priority per message",
  "native request-reply, with reply_to",
  "single active consumer: order with failover",
  "streams: a log with replay inside RabbitMQ",
]
```
