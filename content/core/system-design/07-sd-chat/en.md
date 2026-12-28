+++
title = "Real-time chat"
npc = "Caretaker Adamastor Interfone"
hello = [
  "This building has ten million intercoms connected at the same time.",
  "I'm the one who numbers the messages, from the caretaker's office. A resident's clock has no say here.",
]
after = "A numbered message doesn't get lost and doesn't cut the line."

[techniques.server-sequence]
name = "Conversation owner's sequence"
desc = "A single writer per conversation numbers the messages; the phone's clock is only for display."

[techniques.cursor-per-device]
name = "Per-device cursor"
desc = "Delivered and read mean \"up to seq X\" per device; one device's read goes to the others as an event."

[techniques.gateway-presence-lease]
name = "Presence via the gateway"
desc = "The gateway marks online and offline from the connection and renews a lease of its own, instead of one heartbeat per user."
+++

# The limit is the open connection

- Chat is bound by connections, not messages: 46 thousand messages/s fit on a few nodes, while 10 million connections become ~100 stateful gateways.
- WebSocket, because sending and receiving share the same connection.
- Cheap presence: one lease per gateway, not one heartbeat per user.

## ideia.md

```md
# Chat: the number that rules is connections
- 50 million users a day, 40 messages each: ~23 thousand/s, 46 thousand at peak.
- 20% online at once is 10 million connections. At 100 thousand per gateway, about 100 **stateful** servers.
- Writing 46 thousand messages/s fits on a few nodes. Holding 10 million connections doesn't.
- Hence **WebSocket**: an upgrade of **HTTP** (Hypertext Transfer Protocol), with sending and receiving on the same connection.
- **SSE** (Server-Sent Events) only receives, and sending would go through a separate POST.
```

```notes
2 = "A year of messages, at 200 bytes and 3 replicas, goes past 400 TB: partition the storage from the start."
5 = "**RFC** (Request for Comments) 6455 defines this upgrade."
```

```panel
kind = "table"
title = "How the server speaks first"
header = ["Technique", "For chat"]
rows = [
  ["Polling", "delay of up to N s and lots of empty requests"],
  ["Long polling", "works, but reopens a request on every message"],
  ["SSE", "good for receiving; sending goes through POST"],
  ["WebSocket", "the default: everything on the same connection"],
]
```

## Capacity.java

```java
public class Capacity {
    public static void main(String[] args) {
        long active = 50_000_000L;
        long perUser = 40; // messages per day
        long avg = active * perUser / 86_400;
        long peak = avg * 2;
        long online = active / 5; // 20% online
        long gateways = online / 100_000;
        System.out.println("msgs/s: avg " + avg
            + ", peak " + peak);
        System.out.println(online + " connections, "
            + gateways + " gateways");
        // heartbeat per user: online / interval
        System.out.println("heartbeat 30 s: "
            + online / 30 + " writes/s");
        System.out.println("heartbeat 5 s: "
            + online / 5 + " writes/s");
        // lease: one write per gateway and interval
        System.out.println("lease per gateway: "
            + gateways / 30 + " writes/s");
    }
}
```

```output
msgs/s: avg 23148, peak 46296
10000000 connections, 100 gateways
heartbeat 30 s: 333333 writes/s
heartbeat 5 s: 2000000 writes/s
lease per gateway: 3 writes/s
```

```notes
18 = "The gateway already knows the connection is alive from the WebSocket ping/pong: it needs no write per user."
19 = "If the gateway dies, the lease expires and all its users go offline at once."
```

```python name=capacity.py
active = 50_000_000
per_user = 40  # messages per day
avg = active * per_user // 86_400
peak = avg * 2
online = active // 5  # 20% online
gateways = online // 100_000
print(f"msgs/s: avg {avg}, peak {peak}")
print(f"{online} connections, {gateways} gateways")
# heartbeat per user: online / interval
print(f"heartbeat 30 s: {online // 30} writes/s")
print(f"heartbeat 5 s: {online // 5} writes/s")
# lease: one write per gateway and interval
print(f"lease per gateway: {gateways // 30} writes/s")
```

```output
msgs/s: avg 23148, peak 46296
10000000 connections, 100 gateways
heartbeat 30 s: 333333 writes/s
heartbeat 5 s: 2000000 writes/s
lease per gateway: 3 writes/s
```

```notes
10 = "The gateway already knows the connection is alive from the WebSocket ping/pong: it needs no write per user."
13 = "If the gateway dies, the lease expires and all its users go offline at once."
```

```typescript name=capacity.ts
const active = 50_000_000;
const perUser = 40; // messages per day
const avg = Math.floor((active * perUser) / 86_400);
const peak = avg * 2;
const online = active / 5; // 20% online
const gateways = online / 100_000;
console.log(`msgs/s: avg ${avg}, peak ${peak}`);
console.log(
  `${online} connections, ${gateways} gateways`,
);

// heartbeat per user: online / interval
const perSecond = (seconds: number, senders: number): number =>
  Math.floor(senders / seconds);
for (const s of [30, 5]) {
  console.log(
    `heartbeat ${s} s: ${perSecond(s, online)} writes/s`,
  );
}
// lease: one write per gateway and interval
console.log(
  `lease per gateway: ${perSecond(30, gateways)} writes/s`,
);
```

```output
msgs/s: avg 23148, peak 46296
10000000 connections, 100 gateways
heartbeat 30 s: 333333 writes/s
heartbeat 5 s: 2000000 writes/s
lease per gateway: 3 writes/s
```

```notes
15 = "The gateway already knows the connection is alive from the WebSocket ping/pong: it needs no write per user."
22 = "If the gateway dies, the lease expires and all its users go offline at once."
```

```kotlin name=capacity.kt
fun main() {
    val active = 50_000_000L
    val perUser = 40 // messages per day
    val avg = active * perUser / 86_400
    val peak = avg * 2
    val online = active / 5 // 20% online
    val gateways = online / 100_000
    println("msgs/s: avg $avg, peak $peak")
    println("$online connections, $gateways gateways")
    // heartbeat per user: online / interval
    println("heartbeat 30 s: ${online / 30} writes/s")
    println("heartbeat 5 s: ${online / 5} writes/s")
    // lease: one write per gateway and interval
    println("lease per gateway: ${gateways / 30} writes/s")
}
```

```output
msgs/s: avg 23148, peak 46296
10000000 connections, 100 gateways
heartbeat 30 s: 333333 writes/s
heartbeat 5 s: 2000000 writes/s
lease per gateway: 3 writes/s
```

```notes
11 = "The gateway already knows the connection is alive from the WebSocket ping/pong: it needs no write per user."
14 = "If the gateway dies, the lease expires and all its users go offline at once."
```

```go name=capacity.go
package main

import "fmt"

func main() {
	active := 50_000_000
	perUser := 40 // messages per day
	avg := active * perUser / 86_400
	peak := avg * 2
	online := active / 5 // 20% online
	gateways := online / 100_000
	fmt.Printf("msgs/s: avg %d, peak %d\n", avg, peak)
	fmt.Printf("%d connections, %d gateways\n",
		online, gateways)
	// heartbeat per user: online / interval
	fmt.Printf("heartbeat 30 s: %d writes/s\n",
		online/30)
	fmt.Printf("heartbeat 5 s: %d writes/s\n",
		online/5)
	// lease: one write per gateway and interval
	fmt.Printf("lease per gateway: %d writes/s\n",
		gateways/30)
}
```

```output
msgs/s: avg 23148, peak 46296
10000000 connections, 100 gateways
heartbeat 30 s: 333333 writes/s
heartbeat 5 s: 2000000 writes/s
lease per gateway: 3 writes/s
```

```notes
19 = "The gateway already knows the connection is alive from the WebSocket ping/pong: it needs no write per user."
22 = "If the gateway dies, the lease expires and all its users go offline at once."
```

```ruby name=capacity.rb
active = 50_000_000
per_user = 40 # messages per day
avg = active * per_user / 86_400
peak = avg * 2
online = active / 5 # 20% online
gateways = online / 100_000
puts "msgs/s: avg #{avg}, peak #{peak}"
puts "#{online} connections, #{gateways} gateways"
# heartbeat per user: online / interval
[30, 5].each do |seconds|
  puts "heartbeat #{seconds} s: #{online / seconds} writes/s"
end
# lease: one write per gateway and interval
puts "lease per gateway: #{gateways / 30} writes/s"
```

```output
msgs/s: avg 23148, peak 46296
10000000 connections, 100 gateways
heartbeat 30 s: 333333 writes/s
heartbeat 5 s: 2000000 writes/s
lease per gateway: 3 writes/s
```

```notes
10 = "The gateway already knows the connection is alive from the WebSocket ping/pong: it needs no write per user."
14 = "If the gateway dies, the lease expires and all its users go offline at once."
```

```csharp name=capacity.cs
const long Active = 50_000_000;
const long PerUser = 40; // messages per day

var avg = Active * PerUser / 86_400;
var peak = avg * 2;
var online = Active / 5; // 20% online
var gateways = online / 100_000;
Console.WriteLine($"msgs/s: avg {avg}, peak {peak}");
Console.WriteLine(
    $"{online} connections, {gateways} gateways");

// heartbeat per user: online / interval
foreach (var seconds in (int[])[30, 5])
{
    Console.WriteLine(
        $"heartbeat {seconds} s: {online / seconds} writes/s");
}

// lease: one write per gateway and interval
Console.WriteLine(
    $"lease per gateway: {gateways / 30} writes/s");
```

```output
msgs/s: avg 23148, peak 46296
10000000 connections, 100 gateways
heartbeat 30 s: 333333 writes/s
heartbeat 5 s: 2000000 writes/s
lease per gateway: 3 writes/s
```

```notes
13 = "The gateway already knows the connection is alive from the WebSocket ping/pong: it needs no write per user."
21 = "If the gateway dies, the lease expires and all its users go offline at once."
```

```panel
kind = "bars"
title = "Presence writes per second"
caption = "Presence is best effort: strong consistency isn't worth it."
unit = "writes/s"
items = [
  { label = "heartbeat 5 s", value = 2000000.0, color = "erro", text = "2 million" },
  { label = "heartbeat 30 s", value = 333333.0, color = "num", text = "333 thousand" },
  { label = "lease per gateway", value = 3.0, color = "ok", text = "3" },
]
```

# Which gateway the device is on

- The gateway only holds connections; the chat service stores, numbers and publishes to the recipient's gateway, found in the session registry.
- With no open connection, a push goes out. In Spring, several pods need an external broker or pub/sub per gateway.
- Gateway down: clients reconnect with backoff and jitter, sync from the last seq, and registry entries expire by TTL (Time To Live).

## ideia.md

```md
# The gateway only holds connections
- The chat service stores, numbers and publishes to the gateway where the recipient is, found in a session registry (device → gateway) in Redis.
- It's Slack's split: Gateway Servers with the connections, Channel Servers with the conversation state, in a Java system.
- With no open connection, the message waits on the server and the recipient gets a push.
- The message is stored once and delivered N times.
- Gateway down: its connections die with it. Clients reconnect to others, with backoff and jitter, and ask for what they missed since the last number seen.
```

```notes
3 = "The load balancer must be layer 7, with WebSocket upgrade and an idle timeout above the heartbeat (as on the Architecture island)."
```

```panel
kind = "flow"
title = "The message from A to B"
steps = [
  "Phone A",
  "Gateway 1",
  "Chat service",
  "pub/sub",
  "Gateway 7",
  "push",
]
```

## incidente-broker.log

{{quiz:c2-incident-1}}

# The order comes from the server

- Order is per conversation: a single owner numbers 1, 2, 3 on write. The phone's clock only displays.
- The id generated on the device makes a resend idempotent: it returns the same seq.
- The receiver shows by seq, holds what arrives after a gap and, if it doesn't close, asks for everything after the last seq seen.

## ideia.md

```md
# The order comes from the server
- Each conversation has an owner that numbers the messages. Like numbered letters: 14 arrived without 13, wait and ask.
- The id generated on the device makes sending idempotent: the resend returns the same seq.
- At the recipient, the one that came early waits in a buffer, and a gap that doesn't close becomes "after seq X".
- On an owner change, the new one reads the last stored seq, and an epoch bars the old owner.
```

```notes
2 = "The database doesn't number: Cassandra has no monotonic sequence. Simple alternative: INCR in Redis per conversation, accepting gaps."
5 = "It's the fencing from the Architecture island: a write with an old epoch is refused."
```

## armadilha.java

{{quiz:c3-trap-1}}

## MessageOrder.java

```java
import java.util.*;

public class MessageOrder {
    record Msg(long seq, String id, String text) {}

    static class Conversation {
        final List<Msg> log = new ArrayList<>();
        final Map<String, Msg> byId = new HashMap<>();

        Msg receive(String id, String text) {
            return byId.computeIfAbsent(id, k -> {
                var m = new Msg(log.size() + 1, id, text);
                log.add(m);
                return m;
            });
        }

        List<Msg> since(long seq) {
            return log.stream()
                .filter(m -> m.seq() > seq).toList();
        }
    }

    static class Screen {
        final List<String> shown = new ArrayList<>();
        final TreeMap<Long, Msg> waiting = new TreeMap<>();
        long last = 0;

        void arrived(Msg m) {
            if (m.seq() <= last) return;
            waiting.put(m.seq(), m);
            while (waiting.containsKey(last + 1)) {
                var p = waiting.remove(last + 1);
                shown.add(p.seq() + ":" + p.text());
                last = p.seq();
            }
        }
    }

    public static void main(String[] args) {
        var c = new Conversation();
        var b = new Screen();
        var m1 = c.receive("a-1", "hi");
        var re = c.receive("a-1", "hi"); // resend
        System.out.println("resend: seq " + re.seq()
            + ", log " + c.log.size());
        b.arrived(m1);
        var m2 = c.receive("a-2", "how are you?");
        var m3 = c.receive("a-3", "lunch?");
        b.arrived(m3); // early
        System.out.println("gap: " + b.shown
            + " waiting " + b.waiting.keySet());
        b.arrived(m2);
        b.arrived(m3); // duplicate
        System.out.println(b.shown);
        c.receive("a-4", "12:30"); // B was offline
        for (var m : c.since(b.last)) b.arrived(m);
        System.out.println("sync: " + b.shown);
    }
}
```

```output
resend: seq 1, log 1
gap: [1:hi] waiting [3]
[1:hi, 2:how are you?, 3:lunch?]
sync: [1:hi, 2:how are you?, 3:lunch?, 4:12:30]
```

```notes
11 = "Same client id, same seq: the resend creates no message."
18 = "It's the same request as someone coming out of a tunnel: everything after the last seq seen."
32 = "It shows only what closes the gap; the rest keeps waiting."
```

```python name=message_order.py
from dataclasses import dataclass, field


@dataclass(frozen=True)
class Msg:
    seq: int
    id: str
    text: str


@dataclass
class Conversation:
    log: list[Msg] = field(default_factory=list)
    by_id: dict[str, Msg] = field(default_factory=dict)

    def receive(self, id: str, text: str) -> Msg:
        if id not in self.by_id:
            m = Msg(len(self.log) + 1, id, text)
            self.log.append(m)
            self.by_id[id] = m
        return self.by_id[id]

    def since(self, seq: int) -> list[Msg]:
        return [m for m in self.log if m.seq > seq]


@dataclass
class Screen:
    shown: list[str] = field(default_factory=list)
    waiting: dict[int, Msg] = field(default_factory=dict)
    last: int = 0

    def arrived(self, m: Msg) -> None:
        if m.seq <= self.last:
            return
        self.waiting[m.seq] = m
        while self.last + 1 in self.waiting:
            p = self.waiting.pop(self.last + 1)
            self.shown.append(f"{p.seq}:{p.text}")
            self.last = p.seq


c, b = Conversation(), Screen()
m1 = c.receive("a-1", "hi")
re = c.receive("a-1", "hi")  # resend
print(f"resend: seq {re.seq}, log {len(c.log)}")
b.arrived(m1)
m2 = c.receive("a-2", "how are you?")
m3 = c.receive("a-3", "lunch?")
b.arrived(m3)  # early
print(f"gap: {b.shown} waiting {list(b.waiting)}")
b.arrived(m2)
b.arrived(m3)  # duplicate
print(b.shown)
c.receive("a-4", "12:30")  # B was offline
for m in c.since(b.last):
    b.arrived(m)
print(f"sync: {b.shown}")
```

```output
resend: seq 1, log 1
gap: ['1:hi'] waiting [3]
['1:hi', '2:how are you?', '3:lunch?']
sync: ['1:hi', '2:how are you?', '3:lunch?', '4:12:30']
```

```notes
17 = "Same client id, same seq: the resend creates no message."
23 = "It's the same request as someone coming out of a tunnel: everything after the last seq seen."
37 = "It shows only what closes the gap; the rest keeps waiting."
```

```typescript name=message-order.ts
type Msg = { seq: number; id: string; text: string };

class Conversation {
  readonly log: Msg[] = [];
  readonly byId = new Map<string, Msg>();

  receive(id: string, text: string): Msg {
    return this.byId.getOrInsertComputed(id, () => {
      const m = { seq: this.log.length + 1, id, text };
      this.log.push(m);
      return m;
    });
  }

  since(seq: number): Msg[] {
    return this.log.filter((m) => m.seq > seq);
  }
}

class Screen {
  readonly shown: string[] = [];
  readonly waiting = new Map<number, Msg>();
  last = 0;

  arrived(m: Msg): void {
    if (m.seq <= this.last) return;
    this.waiting.set(m.seq, m);
    let p: Msg | undefined;
    while ((p = this.waiting.get(this.last + 1))) {
      this.waiting.delete(p.seq);
      this.shown.push(`${p.seq}:${p.text}`);
      this.last = p.seq;
    }
  }
}

const c = new Conversation();
const b = new Screen();
const m1 = c.receive("a-1", "hi");
const re = c.receive("a-1", "hi"); // resend
console.log(`resend: seq ${re.seq}, log ${c.log.length}`);
b.arrived(m1);
const m2 = c.receive("a-2", "how are you?");
const m3 = c.receive("a-3", "lunch?");
b.arrived(m3); // early
const held = [...b.waiting.keys()].join(", ");
console.log(
  `gap: ${b.shown.join(", ")}; waiting ${held}`,
);
b.arrived(m2);
b.arrived(m3); // duplicate
console.log(b.shown.join(" | "));
c.receive("a-4", "12:30"); // B was offline
for (const m of c.since(b.last)) b.arrived(m);
console.log(`sync: ${b.shown.join(" | ")}`);
```

```output
resend: seq 1, log 1
gap: 1:hi; waiting 3
1:hi | 2:how are you? | 3:lunch?
sync: 1:hi | 2:how are you? | 3:lunch? | 4:12:30
```

```notes
8 = "Same client id, same seq: the resend creates no message."
16 = "It's the same request as someone coming out of a tunnel: everything after the last seq seen."
29 = "It shows only what closes the gap; the rest keeps waiting."
```

```kotlin name=messageOrder.kt
data class Msg(val seq: Long, val id: String, val text: String)

class Conversation {
    val log = mutableListOf<Msg>()
    private val byId = mutableMapOf<String, Msg>()

    fun receive(id: String, text: String): Msg =
        byId.getOrPut(id) {
            Msg(log.size + 1L, id, text).also { log += it }
        }

    fun since(seq: Long) = log.filter { it.seq > seq }
}

class Screen {
    val shown = mutableListOf<String>()
    val waiting = sortedMapOf<Long, Msg>()
    var last = 0L

    fun arrived(m: Msg) {
        if (m.seq <= last) return
        waiting[m.seq] = m
        while (true) {
            val p = waiting.remove(last + 1) ?: break
            shown += "${p.seq}:${p.text}"
            last = p.seq
        }
    }
}

fun main() {
    val c = Conversation()
    val b = Screen()
    val m1 = c.receive("a-1", "hi")
    val re = c.receive("a-1", "hi") // resend
    println("resend: seq ${re.seq}, log ${c.log.size}")
    b.arrived(m1)
    val m2 = c.receive("a-2", "how are you?")
    val m3 = c.receive("a-3", "lunch?")
    b.arrived(m3) // early
    println("gap: ${b.shown} waiting ${b.waiting.keys}")
    b.arrived(m2)
    b.arrived(m3) // duplicate
    println(b.shown)
    c.receive("a-4", "12:30") // B was offline
    c.since(b.last).forEach(b::arrived)
    println("sync: ${b.shown}")
}
```

```output
resend: seq 1, log 1
gap: [1:hi] waiting [3]
[1:hi, 2:how are you?, 3:lunch?]
sync: [1:hi, 2:how are you?, 3:lunch?, 4:12:30]
```

```notes
8 = "Same client id, same seq: the resend creates no message."
12 = "It's the same request as someone coming out of a tunnel: everything after the last seq seen."
24 = "It shows only what closes the gap; the rest keeps waiting."
```

```go name=message_order.go
package main

import (
	"fmt"
	"maps"
	"slices"
	"strings"
)

type msg struct {
	seq      int
	id, text string
}

type conversation struct {
	log  []msg
	byID map[string]msg
}

func (c *conversation) receive(id, text string) msg {
	if old, seen := c.byID[id]; seen {
		return old
	}
	m := msg{len(c.log) + 1, id, text}
	c.log = append(c.log, m)
	c.byID[id] = m
	return m
}

func (c *conversation) since(seq int) []msg {
	return c.log[seq:] // seq n is at index n-1
}

type screen struct {
	shown   []string
	waiting map[int]msg
	last    int
}

func (s *screen) arrived(m msg) {
	if m.seq <= s.last {
		return
	}
	s.waiting[m.seq] = m
	for {
		p, ok := s.waiting[s.last+1]
		if !ok {
			return
		}
		delete(s.waiting, p.seq)
		s.shown = append(s.shown,
			fmt.Sprintf("%d:%s", p.seq, p.text))
		s.last = p.seq
	}
}

func (s *screen) String() string {
	return "[" + strings.Join(s.shown, ", ") + "]"
}

func main() {
	c := &conversation{byID: map[string]msg{}}
	b := &screen{waiting: map[int]msg{}}
	m1 := c.receive("a-1", "hi")
	re := c.receive("a-1", "hi") // resend
	fmt.Printf("resend: seq %d, log %d\n",
		re.seq, len(c.log))
	b.arrived(m1)
	m2 := c.receive("a-2", "how are you?")
	m3 := c.receive("a-3", "lunch?")
	b.arrived(m3) // early
	fmt.Println("gap:", b, "waiting",
		slices.Sorted(maps.Keys(b.waiting)))
	b.arrived(m2)
	b.arrived(m3) // duplicate
	fmt.Println(b)
	c.receive("a-4", "12:30") // B was offline
	for _, m := range c.since(b.last) {
		b.arrived(m)
	}
	fmt.Println("sync:", b)
}
```

```output
resend: seq 1, log 1
gap: [1:hi] waiting [3]
[1:hi, 2:how are you?, 3:lunch?]
sync: [1:hi, 2:how are you?, 3:lunch?, 4:12:30]
```

```notes
21 = "Same client id, same seq: the resend creates no message."
31 = "It's the same request as someone coming out of a tunnel: everything after the last seq seen."
45 = "It shows only what closes the gap; the rest keeps waiting."
```

```ruby name=message_order.rb
Msg = Data.define(:seq, :id, :text)

class Conversation
  attr_reader :log

  def initialize
    @log = []
    @by_id = {}
  end

  def receive(id, text)
    @by_id[id] ||=
      (@log << Msg.new(@log.size + 1, id, text)).last
  end

  # seq n is at index n - 1
  def since(seq) = @log.drop(seq)
end

class Screen
  attr_reader :shown, :waiting, :last

  def initialize
    @shown = []
    @waiting = {}
    @last = 0
  end

  def arrived(msg)
    return if msg.seq <= @last

    @waiting[msg.seq] = msg
    while (p = @waiting.delete(@last + 1))
      @shown << "#{p.seq}:#{p.text}"
      @last = p.seq
    end
  end
end

c = Conversation.new
b = Screen.new
m1 = c.receive("a-1", "hi")
re = c.receive("a-1", "hi") # resend
puts "resend: seq #{re.seq}, log #{c.log.size}"
b.arrived(m1)
m2 = c.receive("a-2", "how are you?")
m3 = c.receive("a-3", "lunch?")
b.arrived(m3) # early
puts "gap: #{b.shown} waiting #{b.waiting.keys}"
b.arrived(m2)
b.arrived(m3) # duplicate
puts b.shown.inspect
c.receive("a-4", "12:30") # B was offline
c.since(b.last).each { b.arrived(it) }
puts "sync: #{b.shown}"
```

```output
resend: seq 1, log 1
gap: ["1:hi"] waiting [3]
["1:hi", "2:how are you?", "3:lunch?"]
sync: ["1:hi", "2:how are you?", "3:lunch?", "4:12:30"]
```

```notes
12 = "Same client id, same seq: the resend creates no message."
17 = "It's the same request as someone coming out of a tunnel: everything after the last seq seen."
33 = "It shows only what closes the gap; the rest keeps waiting."
```

```csharp name=message_order.cs
var chat = new Conversation();
var screen = new Screen();
var m1 = chat.Receive("a-1", "hi");
var again = chat.Receive("a-1", "hi"); // resend
Console.WriteLine(
    $"resend: seq {again.Seq}, log {chat.Count}");

screen.Arrived(m1);
var m2 = chat.Receive("a-2", "how are you?");
var m3 = chat.Receive("a-3", "lunch?");
screen.Arrived(m3); // early
Console.WriteLine($"gap: {screen} waiting " +
    $"[{string.Join(", ", screen.Waiting.Keys)}]");
screen.Arrived(m2);
screen.Arrived(m3); // duplicate
Console.WriteLine(screen);

chat.Receive("a-4", "12:30"); // B was offline
foreach (var m in chat.Since(screen.Last))
{
    screen.Arrived(m);
}
Console.WriteLine($"sync: {screen}");

record Msg(long Seq, string Id, string Text);

class Conversation
{
    private readonly List<Msg> _log = [];
    private readonly Dictionary<string, Msg> _byId = [];

    public int Count => _log.Count;

    public Msg Receive(string id, string text)
    {
        if (!_byId.TryGetValue(id, out var msg))
        {
            msg = new Msg(_log.Count + 1, id, text);
            _byId.Add(id, msg);
            _log.Add(msg);
        }
        return msg;
    }

    public IEnumerable<Msg> Since(long seq) =>
        _log.Where(m => m.Seq > seq);
}

class Screen
{
    private readonly List<string> _shown = [];
    public SortedDictionary<long, Msg> Waiting { get; } = [];
    public long Last { get; private set; }

    public void Arrived(Msg msg)
    {
        if (msg.Seq <= Last)
        {
            return;
        }
        Waiting[msg.Seq] = msg;
        while (Waiting.Remove(Last + 1, out var next))
        {
            _shown.Add($"{next.Seq}:{next.Text}");
            Last = next.Seq;
        }
    }

    public override string ToString() =>
        $"[{string.Join(", ", _shown)}]";
}
```

```output
resend: seq 1, log 1
gap: [1:hi] waiting [3]
[1:hi, 2:how are you?, 3:lunch?]
sync: [1:hi, 2:how are you?, 3:lunch?, 4:12:30]
```

```notes
4 = "Same client id, same seq: the resend creates no message."
19 = "It's the same request as someone coming out of a tunnel: everything after the last seq seen."
62 = "It shows only what closes the gap; the rest keeps waiting."
```

# History and seen per device

- History is wide-column: partition by conversation and time bucket, ordered by seq. "After seq X" becomes a range read on a single partition.
- Seen status is "up to seq X" cursors per device: ✓✓ once a device has confirmed.
- The read cursor goes as an event to the other devices, and the laptop clears its unread counter.

## ideia.md

```md
# History per conversation, seen per device
- **Wide-column** database: partition by conversation and time bucket, descending seq.
- The bucket keeps a very active conversation from becoming an unbounded partition.
- Seen status is "up to seq X" cursors, not one per message. ✓ stored, ✓✓ a device confirmed, read once any device has read.
- Dedupe by client id lives in a table with a 1-day TTL, queried only by the owner: **CQL** (Cassandra Query Language) has no UNIQUE.
```

```notes
2 = "Discord ran this model on Cassandra with 177 nodes and moved to ScyllaDB."
```

```panel
kind = "table"
title = "What each part of the key does"
header = ["Part", "What for"]
rows = [
  ["`conversation_id`", "the whole conversation together"],
  ["`bucket`", "cuts huge partitions"],
  ["`seq DESC`", "the most recent first"],
]
```

## Cursors.java

```java
import java.util.*;

public class Cursors {
    public static void main(String[] args) {
        // B's cursors, per device
        var delivered = new TreeMap<String, Long>(
            Map.of("phone", 2L, "laptop", 0L));
        System.out.println("delivered: " + delivered);
        System.out.println("A sees ✓✓ up to seq "
            + Collections.max(delivered.values()));
        var read = new TreeMap<>(delivered);
        // phone read it: the cursor goes to the laptop
        read.put("laptop", read.get("phone"));
        System.out.println("read: " + read);
    }
}
```

```output
delivered: {laptop=0, phone=2}
A sees ✓✓ up to seq 2
read: {laptop=2, phone=2}
```

```notes
10 = "One device having confirmed is enough: the ✓✓ goes up to the highest cursor."
13 = "The read cursor becomes an event for the other devices and cancels pending pushes."
```

```python name=cursors.py
# B's cursors, per device
delivered = {"phone": 2, "laptop": 0}
print(f"delivered: {delivered}")
print(f"A sees ✓✓ up to seq {max(delivered.values())}")
read = dict(delivered)
# phone read it: the cursor goes to the laptop
read["laptop"] = read["phone"]
print(f"read: {read}")
```

```output
delivered: {'phone': 2, 'laptop': 0}
A sees ✓✓ up to seq 2
read: {'phone': 2, 'laptop': 2}
```

```notes
4 = "One device having confirmed is enough: the ✓✓ goes up to the highest cursor."
7 = "The read cursor becomes an event for the other devices and cancels pending pushes."
```

```typescript name=cursors.ts
// B's cursors, per device
const delivered = { phone: 2, laptop: 0 };
console.log("delivered:", delivered);
const highest = Math.max(...Object.values(delivered));
console.log(`A sees ✓✓ up to seq ${highest}`);
const read = { ...delivered };
// phone read it: the cursor goes to the laptop
read.laptop = read.phone;
console.log("read:", read);
```

```output
delivered: { phone: 2, laptop: 0 }
A sees ✓✓ up to seq 2
read: { phone: 2, laptop: 2 }
```

```notes
4 = "One device having confirmed is enough: the ✓✓ goes up to the highest cursor."
8 = "The read cursor becomes an event for the other devices and cancels pending pushes."
```

```kotlin name=cursors.kt
fun main() {
    // B's cursors, per device
    val delivered = sortedMapOf(
        "phone" to 2L, "laptop" to 0L)
    println("delivered: $delivered")
    println("A sees ✓✓ up to seq ${delivered.values.max()}")
    val read = delivered.toSortedMap()
    // phone read it: the cursor goes to the laptop
    read["laptop"] = read.getValue("phone")
    println("read: $read")
}
```

```output
delivered: {laptop=0, phone=2}
A sees ✓✓ up to seq 2
read: {laptop=2, phone=2}
```

```notes
6 = "One device having confirmed is enough: the ✓✓ goes up to the highest cursor."
9 = "The read cursor becomes an event for the other devices and cancels pending pushes."
```

```go name=cursors.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

func main() {
	// B's cursors, per device
	delivered := map[string]int{
		"phone": 2, "laptop": 0}
	fmt.Println("delivered:", delivered)
	fmt.Println("A sees ✓✓ up to seq",
		slices.Max(slices.Collect(
			maps.Values(delivered))))
	read := maps.Clone(delivered)
	// phone read it: the cursor goes to the laptop
	read["laptop"] = read["phone"]
	fmt.Println("read:", read)
}
```

```output
delivered: map[laptop:0 phone:2]
A sees ✓✓ up to seq 2
read: map[laptop:2 phone:2]
```

```notes
15 = "One device having confirmed is enough: the ✓✓ goes up to the highest cursor."
19 = "The read cursor becomes an event for the other devices and cancels pending pushes."
```

```ruby name=cursors.rb
# B's cursors, per device
delivered = { "phone" => 2, "laptop" => 0 }
puts "delivered: #{delivered}"
puts "A sees ✓✓ up to seq #{delivered.values.max}"
read = delivered.dup
# phone read it: the cursor goes to the laptop
read["laptop"] = read["phone"]
puts "read: #{read}"
```

```output
delivered: {"phone" => 2, "laptop" => 0}
A sees ✓✓ up to seq 2
read: {"phone" => 2, "laptop" => 2}
```

```notes
4 = "One device having confirmed is enough: the ✓✓ goes up to the highest cursor."
7 = "The read cursor becomes an event for the other devices and cancels pending pushes."
```

```csharp name=cursors.cs
// B's cursors, per device
var delivered = new SortedDictionary<string, long>
{
    ["phone"] = 2,
    ["laptop"] = 0,
};
Console.WriteLine($"delivered: {Show(delivered)}");
Console.WriteLine(
    $"A sees ✓✓ up to seq {delivered.Values.Max()}");

var read = new SortedDictionary<string, long>(delivered);
// phone read it: the cursor goes to the laptop
read["laptop"] = read["phone"];
Console.WriteLine($"read: {Show(read)}");

static string Show(SortedDictionary<string, long> cursors)
{
    var pairs = cursors.Select(c => $"{c.Key}={c.Value}");
    return $"{{{string.Join(", ", pairs)}}}";
}
```

```output
delivered: {laptop=0, phone=2}
A sees ✓✓ up to seq 2
read: {laptop=2, phone=2}
```

```notes
9 = "One device having confirmed is enough: the ✓✓ goes up to the highest cursor."
13 = "The read cursor becomes an event for the other devices and cancels pending pushes."
```

# Going deeper: what the interviewer digs into

- Sync on two levels: a per-user inbox cursor says which conversations changed; each conversation's cursor says what to fetch.
- With E2E only the body is encrypted: the envelope stays readable, so dedupe, order and sync keep working.
- Calm presence: publish only transitions, to whoever is watching, with a grace period before publishing offline.

## incidente-reconexao.log

{{quiz:c5-incident-1}}

## e2e.md

```md
# E2E: the server becomes a router of ciphertext
- **E2E** (end-to-end encryption) encrypts only the body. The **envelope** (conversation, devices, client id, seq) stays readable.
- **TLS** (Transport Layer Security) only protects up to the server, which reads everything.
- Server-side search, moderation and link preview are lost, and the metadata still leaks.
- Fan-out moves to the client: one cipher per device. Large groups use Sender Keys.
- New device: another device transfers the history, or it starts empty. It's a product decision.
```

```notes
4 = "Signal's sealed sender hides the sender from the server."
```

```panel
kind = "table"
title = "Signal Protocol, in 3 lines"
header = ["Piece", "What it's for"]
rows = [
  ["prekeys", "opening a session with someone offline"],
  ["Double Ratchet", "forward secrecy: a new key for every message"],
  ["Sender Keys", "encrypting once for a group"],
]
```
