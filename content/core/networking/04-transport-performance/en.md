+++
title = "Transport and performance"
npc = "Master Dora Maré"
hello = [
  "The tide doesn't care how wide the channel is, newcomer. A boat that leaves slow arrives slow.",
  "Before you buy a bigger dock, count how many times the boat must cross, and how much it may carry each time.",
]
after = "Wide channel, slow boat, long trip: name which one is costing you before you pay for any of them."

[techniques.fit-first-flight]
name = "Fit the first flight"
desc = "A new connection starts with a small window of about 14 KB. Keep the first response and the handshake inside it, compress, and reuse warm connections."

[techniques.h3-with-tcp-fallback]
name = "HTTP/3 beside HTTP/2"
desc = "Offer HTTP/3 where UDP gets through and keep HTTP/2 over TCP listening for the clients that can't reach it."

[techniques.resume-tls-sessions]
name = "Resume TLS sessions"
desc = "Session tickets let a returning client skip the certificate and the heavy math. All instances share the ticket key, rotated on a schedule, and the chain sent is short."

[techniques.window-fits-the-pipe]
name = "The window fits the pipe"
desc = "Throughput is at most window / RTT. On a long fast path, let the window reach the bandwidth-delay product, or split the transfer over parallel connections."

[[further_reading]]
title = "High Performance Browser Networking"
author = "Ilya Grigorik"
+++

# The first flight

- TCP starts small and doubles its window every round trip: slow start.
- The first flight is about 10 segments, close to 14 KB. A response that fits in it takes one round trip.
- Fewer bytes and a warm connection help a short transfer. A faster link doesn't.

## ideia.md

```md
# The first flight
**TCP** doesn't know how much the path can carry, so a new connection starts small.
The **congestion window** is how much data may be in flight, not yet confirmed.
**Slow start**: the window begins at about 10 segments and doubles each round trip while nothing is lost.
A **segment** carries about 1,460 bytes, so the **first flight** is about 14 KB.
A response that fits in the first flight arrives in one round trip. Each doubling after that costs another.
So **compress** the response and trim what isn't needed: fewer bytes can mean one round trip less.
A **warm connection** keeps the window it grew, so the pool saves slow start too.
A lost packet makes TCP shrink the window: it reads loss as congestion.
```

```notes
4 = "Ten segments is the common default in current systems. The value can be configured."
8 = "A connection that sat idle for a while may be sent back to a small window."
```

## SlowStart.java

```java
public class SlowStart {
    static final int MSS = 1460;
    static final int INIT_WINDOW = 10;
    static final int WARM_WINDOW = 64;
    static final int RTT_MS = 50;
    static final int SETUP_RTTS = 2;

    static int rounds(int bytes, int window) {
        int rounds = 0;
        long sent = 0;
        while (sent < bytes) {
            sent += (long) window * MSS;
            window *= 2;
            rounds++;
        }
        return rounds;
    }

    public static void main(String[] args) {
        int[] sizes = {8_000, 14_000, 15_000, 60_000, 200_000};
        System.out.println("bytes   new connection   warm connection");
        for (int bytes : sizes) {
            int cold = rounds(bytes, INIT_WINDOW);
            int warm = rounds(bytes, WARM_WINDOW);
            System.out.printf("%-7d %d RTT, %3d ms      %d RTT, %3d ms%n",
                bytes, cold, (SETUP_RTTS + cold) * RTT_MS,
                warm, warm * RTT_MS);
        }
    }
}
```

```output
bytes   new connection   warm connection
8000    1 RTT, 150 ms      1 RTT,  50 ms
14000   1 RTT, 150 ms      1 RTT,  50 ms
15000   2 RTT, 200 ms      1 RTT,  50 ms
60000   3 RTT, 250 ms      1 RTT,  50 ms
200000  4 RTT, 300 ms      2 RTT, 100 ms
```

```notes
3 = "The first flight: 10 segments of 1,460 bytes, about 14,600 bytes."
6 = "TCP handshake plus the TLS 1.3 handshake: two round trips before the request."
13 = "Slow start: the window doubles every round trip. The model has no loss and no receiver limit."
```

```python name=slow_start.py
MSS = 1460
INIT_WINDOW = 10
WARM_WINDOW = 64
RTT_MS = 50
SETUP_RTTS = 2


def rounds(size: int, window: int) -> int:
    count = 0
    sent = 0
    while sent < size:
        sent += window * MSS
        window *= 2
        count += 1
    return count


print("bytes   new connection   warm connection")
for size in (8_000, 14_000, 15_000, 60_000, 200_000):
    cold = rounds(size, INIT_WINDOW)
    warm = rounds(size, WARM_WINDOW)
    print(f"{size:<7} {cold} RTT, {(SETUP_RTTS + cold) * RTT_MS:3} ms"
          f"      {warm} RTT, {warm * RTT_MS:3} ms")
```

```output
bytes   new connection   warm connection
8000    1 RTT, 150 ms      1 RTT,  50 ms
14000   1 RTT, 150 ms      1 RTT,  50 ms
15000   2 RTT, 200 ms      1 RTT,  50 ms
60000   3 RTT, 250 ms      1 RTT,  50 ms
200000  4 RTT, 300 ms      2 RTT, 100 ms
```

```notes
2 = "The first flight: 10 segments of 1,460 bytes, about 14,600 bytes."
5 = "TCP handshake plus the TLS 1.3 handshake: two round trips before the request."
13 = "Slow start: the window doubles every round trip. The model has no loss and no receiver limit."
```

```go name=slow_start.go
package main

import "fmt"

const (
	mss        = 1460
	initWindow = 10
	warmWindow = 64
	rttMs      = 50
	setupRTTs  = 2
)

func rounds(size, window int) int {
	n := 0
	for sent := 0; sent < size; window *= 2 {
		sent += window * mss
		n++
	}
	return n
}

func main() {
	fmt.Println("bytes   new connection   warm connection")
	for _, size := range []int{8_000, 14_000, 15_000, 60_000, 200_000} {
		cold := rounds(size, initWindow)
		warm := rounds(size, warmWindow)
		fmt.Printf("%-7d %d RTT, %3d ms      %d RTT, %3d ms\n",
			size, cold, (setupRTTs+cold)*rttMs,
			warm, warm*rttMs)
	}
}
```

```output
bytes   new connection   warm connection
8000    1 RTT, 150 ms      1 RTT,  50 ms
14000   1 RTT, 150 ms      1 RTT,  50 ms
15000   2 RTT, 200 ms      1 RTT,  50 ms
60000   3 RTT, 250 ms      1 RTT,  50 ms
200000  4 RTT, 300 ms      2 RTT, 100 ms
```

```notes
7 = "The first flight: 10 segments of 1,460 bytes, about 14,600 bytes."
10 = "TCP handshake plus the TLS 1.3 handshake: two round trips before the request."
15 = "Slow start: the window doubles every round trip. The model has no loss and no receiver limit."
```

```typescript name=slow_start.ts
const MSS = 1460;
const INIT_WINDOW = 10;
const WARM_WINDOW = 64;
const RTT_MS = 50;
const SETUP_RTTS = 2;

function rounds(size: number, window: number): number {
  let count = 0;
  for (let sent = 0; sent < size; window *= 2) {
    sent += window * MSS;
    count++;
  }
  return count;
}

console.log("bytes   new connection   warm connection");
for (const size of [8_000, 14_000, 15_000, 60_000, 200_000]) {
  const cold = rounds(size, INIT_WINDOW);
  const warm = rounds(size, WARM_WINDOW);
  const first = String((SETUP_RTTS + cold) * RTT_MS).padStart(3);
  const again = String(warm * RTT_MS).padStart(3);
  console.log(`${String(size).padEnd(7)} ${cold} RTT, ${first} ms` +
    `      ${warm} RTT, ${again} ms`);
}
```

```output
bytes   new connection   warm connection
8000    1 RTT, 150 ms      1 RTT,  50 ms
14000   1 RTT, 150 ms      1 RTT,  50 ms
15000   2 RTT, 200 ms      1 RTT,  50 ms
60000   3 RTT, 250 ms      1 RTT,  50 ms
200000  4 RTT, 300 ms      2 RTT, 100 ms
```

```notes
2 = "The first flight: 10 segments of 1,460 bytes, about 14,600 bytes."
5 = "TCP handshake plus the TLS 1.3 handshake: two round trips before the request."
9 = "Slow start: the window doubles every round trip. The model has no loss and no receiver limit."
```

```kotlin name=slow_start.kt
import java.util.Locale

const val MSS = 1460
const val INIT_WINDOW = 10
const val WARM_WINDOW = 64
const val RTT_MS = 50
const val SETUP_RTTS = 2

fun rounds(size: Int, window: Int): Int =
    generateSequence(window.toLong()) { it * 2 }
        .runningFold(0L) { sent, segments -> sent + segments * MSS }
        .indexOfFirst { it >= size }

fun main() {
    println("bytes   new connection   warm connection")
    for (size in listOf(8_000, 14_000, 15_000, 60_000, 200_000)) {
        val cold = rounds(size, INIT_WINDOW)
        val warm = rounds(size, WARM_WINDOW)
        println(
            "%-7d %d RTT, %3d ms      %d RTT, %3d ms".format(
                Locale.ROOT, size, cold, (SETUP_RTTS + cold) * RTT_MS,
                warm, warm * RTT_MS,
            )
        )
    }
}
```

```output
bytes   new connection   warm connection
8000    1 RTT, 150 ms      1 RTT,  50 ms
14000   1 RTT, 150 ms      1 RTT,  50 ms
15000   2 RTT, 200 ms      1 RTT,  50 ms
60000   3 RTT, 250 ms      1 RTT,  50 ms
200000  4 RTT, 300 ms      2 RTT, 100 ms
```

```notes
4 = "The first flight: 10 segments of 1,460 bytes, about 14,600 bytes."
7 = "TCP handshake plus the TLS 1.3 handshake: two round trips before the request."
10 = "Slow start: the window doubles every round trip. The model has no loss and no receiver limit."
```

```php name=slow_start.php
<?php

declare(strict_types=1);

const MSS = 1460;
const INITIAL_WINDOW = 10;
const WARM_WINDOW = 64;
const RTT_MS = 50;
const OPENING_RTTS = 2;

function rounds(int $bytes, int $window): int
{
    $rounds = 0;
    $sent = 0;
    while ($sent < $bytes) {
        $sent += $window * MSS;
        $window *= 2;
        $rounds++;
    }
    return $rounds;
}

echo "bytes   new connection    warm connection\n";
foreach ([8_000, 14_000, 15_000, 60_000, 200_000] as $bytes) {
    $cold = rounds($bytes, INITIAL_WINDOW);
    $warm = rounds($bytes, WARM_WINDOW);
    printf("%-7d %d RTT, %3d ms      %d RTT, %3d ms\n",
        $bytes, $cold, (OPENING_RTTS + $cold) * RTT_MS,
        $warm, $warm * RTT_MS);
}
```

```output
bytes   new connection    warm connection
8000    1 RTT, 150 ms      1 RTT,  50 ms
14000   1 RTT, 150 ms      1 RTT,  50 ms
15000   2 RTT, 200 ms      1 RTT,  50 ms
60000   3 RTT, 250 ms      1 RTT,  50 ms
200000  4 RTT, 300 ms      2 RTT, 100 ms
```

```notes
6 = "The first burst: 10 segments of 1,460 bytes, about 14,600 bytes."
9 = "TCP handshake plus the TLS 1.3 one: two round trips before the request."
17 = "Slow start: the window doubles every round trip. The model has no loss and no receiver limit."
```

```ruby name=slow_start.rb
MSS = 1460
INIT_WINDOW = 10
WARM_WINDOW = 64
RTT_MS = 50
SETUP_RTTS = 2

def rounds(bytes, window)
  sent = 0
  (1..).find do
    sent += window * MSS
    window *= 2
    sent >= bytes
  end
end

puts "bytes   new connection   warm connection"
[8_000, 14_000, 15_000, 60_000, 200_000].each do |bytes|
  cold = rounds(bytes, INIT_WINDOW)
  warm = rounds(bytes, WARM_WINDOW)
  puts format("%<bytes>-7d %<cold>d RTT, %<cold_ms>3d ms      " \
              "%<warm>d RTT, %<warm_ms>3d ms",
              bytes:, cold:, cold_ms: (SETUP_RTTS + cold) * RTT_MS,
              warm:, warm_ms: warm * RTT_MS)
end
```

```output
bytes   new connection   warm connection
8000    1 RTT, 150 ms      1 RTT,  50 ms
14000   1 RTT, 150 ms      1 RTT,  50 ms
15000   2 RTT, 200 ms      1 RTT,  50 ms
60000   3 RTT, 250 ms      1 RTT,  50 ms
200000  4 RTT, 300 ms      2 RTT, 100 ms
```

```notes
2 = "The first flight: 10 segments of 1,460 bytes, about 14,600 bytes."
5 = "TCP handshake plus the TLS 1.3 handshake: two round trips before the request."
11 = "Slow start: the window doubles every round trip. The model has no loss and no receiver limit."
```

## incidente-relatorio.log

{{quiz:c1-incident-1}}

# One queue, one stall

- Head-of-line blocking: one late item holds back everything behind it.
- HTTP/2 puts many streams on one TCP connection, and TCP delivers in order: one lost packet stalls every stream.
- QUIC orders each stream on its own: a loss stalls only that stream.

## ideia.md

```md
# One queue, one stall
**Head-of-line blocking**: an item that arrives late holds back everything queued behind it.
**HTTP/1.1**: one response at a time on a connection. A slow one blocks the rest, so browsers open several connections.
**HTTP/2**: many **streams** share one connection, and their responses interleave.
But **TCP** hands bytes to the application **in order**. After a lost packet, everything behind it waits for the resend, in every stream.
**QUIC**, the transport under HTTP/3, orders each stream on its own: a loss stalls only that stream.
A stall costs at least **one RTT**: time to notice the loss and get the resend.
On a clean path the difference is invisible. On a lossy one it shows in the slowest requests.
```

```notes
5 = "TCP sees one byte stream. It doesn't know where one HTTP/2 stream ends and the next begins."
```

## HeadOfLine.java

```java
import java.util.*;

public class HeadOfLine {
    static final int ONE_WAY_MS = 25;
    static final int RTT_MS = 50;

    record Packet(char stream, int sentAt, boolean lost) {
        int arrival() {
            return sentAt + ONE_WAY_MS + (lost ? RTT_MS : 0);
        }
    }

    public static void main(String[] args) {
        List<Packet> wire = new ArrayList<>();
        int sentAt = 0;
        for (int seq = 1; seq <= 4; seq++) {
            for (char stream : new char[]{'A', 'B', 'C'}) {
                boolean lost = stream == 'B' && seq == 2;
                wire.add(new Packet(stream, sentAt++, lost));
            }
        }
        Map<Character, Integer> oneQueue = new TreeMap<>();
        Map<Character, Integer> perStream = new TreeMap<>();
        Map<Character, Integer> lastOfStream = new HashMap<>();
        int running = 0;
        for (Packet p : wire) {
            running = Math.max(running, p.arrival());
            oneQueue.put(p.stream(), running);
            int prev = lastOfStream.getOrDefault(p.stream(), 0);
            int done = Math.max(prev, p.arrival());
            lastOfStream.put(p.stream(), done);
            perStream.put(p.stream(), done);
        }
        System.out.println("stream  one queue  queue per stream");
        for (char s : oneQueue.keySet())
            System.out.printf("%c       %4d ms    %4d ms%n",
                s, oneQueue.get(s), perStream.get(s));
    }
}
```

```output
stream  one queue  queue per stream
A         79 ms      34 ms
B         79 ms      79 ms
C         79 ms      36 ms
```

```notes
18 = "Only the second packet of stream B is lost. It arrives one RTT late."
27 = "One queue: nothing is delivered before everything sent earlier has arrived."
30 = "One queue per stream: wait only for this stream's earlier packets."
```

```python name=head_of_line.py
from dataclasses import dataclass

ONE_WAY_MS = 25
RTT_MS = 50


@dataclass(frozen=True)
class Packet:
    stream: str
    sent_at: int
    lost: bool

    @property
    def arrival(self) -> int:
        resend = RTT_MS if self.lost else 0
        return self.sent_at + ONE_WAY_MS + resend


wire: list[Packet] = []
for seq in range(1, 5):
    for stream in "ABC":
        lost = stream == "B" and seq == 2
        wire.append(Packet(stream, len(wire), lost))

one_queue: dict[str, int] = {}
per_stream: dict[str, int] = {}
running = 0
for p in wire:
    running = max(running, p.arrival)
    one_queue[p.stream] = running
    per_stream[p.stream] = max(per_stream.get(p.stream, 0), p.arrival)

print("stream  one queue  queue per stream")
for s in sorted(one_queue):
    print(f"{s}       {one_queue[s]:4} ms    {per_stream[s]:4} ms")
```

```output
stream  one queue  queue per stream
A         79 ms      34 ms
B         79 ms      79 ms
C         79 ms      36 ms
```

```notes
22 = "Only the second packet of stream B is lost. It arrives one RTT late."
29 = "One queue: nothing is delivered before everything sent earlier has arrived."
31 = "One queue per stream: wait only for this stream's earlier packets."
```

```go name=head_of_line.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

const (
	oneWayMs = 25
	rttMs    = 50
)

type packet struct {
	stream rune
	sentAt int
	lost   bool
}

func (p packet) arrival() int {
	if p.lost {
		return p.sentAt + oneWayMs + rttMs
	}
	return p.sentAt + oneWayMs
}

func main() {
	var wire []packet
	for seq := 1; seq <= 4; seq++ {
		for _, stream := range "ABC" {
			lost := stream == 'B' && seq == 2
			wire = append(wire, packet{stream, len(wire), lost})
		}
	}
	oneQueue := map[rune]int{}
	perStream := map[rune]int{}
	running := 0
	for _, p := range wire {
		running = max(running, p.arrival())
		oneQueue[p.stream] = running
		perStream[p.stream] = max(perStream[p.stream], p.arrival())
	}
	fmt.Println("stream  one queue  queue per stream")
	for _, s := range slices.Sorted(maps.Keys(oneQueue)) {
		fmt.Printf("%c       %4d ms    %4d ms\n",
			s, oneQueue[s], perStream[s])
	}
}
```

```output
stream  one queue  queue per stream
A         79 ms      34 ms
B         79 ms      79 ms
C         79 ms      36 ms
```

```notes
31 = "Only the second packet of stream B is lost. It arrives one RTT late."
39 = "One queue: nothing is delivered before everything sent earlier has arrived."
41 = "One queue per stream: wait only for this stream's earlier packets."
```

```typescript name=head_of_line.ts
const ONE_WAY_MS = 25;
const RTT_MS = 50;

interface Packet {
  stream: string;
  sentAt: number;
  lost: boolean;
}

function arrival(p: Packet): number {
  return p.sentAt + ONE_WAY_MS + (p.lost ? RTT_MS : 0);
}

const wire: Packet[] = [];
for (let seq = 1; seq <= 4; seq++) {
  for (const stream of "ABC") {
    const lost = stream === "B" && seq === 2;
    wire.push({ stream, sentAt: wire.length, lost });
  }
}

const oneQueue = new Map<string, number>();
const perStream = new Map<string, number>();
let running = 0;
for (const p of wire) {
  running = Math.max(running, arrival(p));
  oneQueue.set(p.stream, running);
  const before = perStream.get(p.stream) ?? 0;
  perStream.set(p.stream, Math.max(before, arrival(p)));
}

console.log("stream  one queue  queue per stream");
for (const s of [...oneQueue.keys()].sort()) {
  const inLine = String(oneQueue.get(s)).padStart(4);
  const own = String(perStream.get(s)).padStart(4);
  console.log(`${s}       ${inLine} ms    ${own} ms`);
}
```

```output
stream  one queue  queue per stream
A         79 ms      34 ms
B         79 ms      79 ms
C         79 ms      36 ms
```

```notes
17 = "Only the second packet of stream B is lost. It arrives one RTT late."
26 = "One queue: nothing is delivered before everything sent earlier has arrived."
29 = "One queue per stream: wait only for this stream's earlier packets."
```

```kotlin name=head_of_line.kt
import java.util.Locale

const val ONE_WAY_MS = 25
const val RTT_MS = 50

data class Packet(val stream: Char, val sentAt: Int, val lost: Boolean) {
    val arrival get() = sentAt + ONE_WAY_MS + if (lost) RTT_MS else 0
}

fun main() {
    val wire = (1..4)
        .flatMap { seq -> "ABC".map { it to seq } }
        .mapIndexed { sentAt, (stream, seq) ->
            Packet(stream, sentAt, lost = stream == 'B' && seq == 2)
        }
    val oneQueue = mutableMapOf<Char, Int>()
    var running = 0
    for (p in wire) {
        running = maxOf(running, p.arrival)
        oneQueue[p.stream] = running
    }
    val perStream = wire.groupBy { it.stream }
        .mapValues { (_, packets) -> packets.maxOf { it.arrival } }
    println("stream  one queue  queue per stream")
    for ((stream, ms) in oneQueue) {
        println(
            "%c       %4d ms    %4d ms".format(
                Locale.ROOT, stream, ms, perStream[stream],
            )
        )
    }
}
```

```output
stream  one queue  queue per stream
A         79 ms      34 ms
B         79 ms      79 ms
C         79 ms      36 ms
```

```notes
14 = "Only the second packet of stream B is lost. It arrives one RTT late."
19 = "One queue: nothing is delivered before everything sent earlier has arrived."
22 = "One queue per stream: wait only for this stream's earlier packets."
```

```php name=head_of_line.php
<?php

declare(strict_types=1);

const ONE_WAY_MS = 25;
const RTT_MS = 50;

$wire = [];
$sentAt = 0;
for ($seq = 1; $seq <= 4; $seq++) {
    foreach (["A", "B", "C"] as $stream) {
        $lost = $stream === "B" && $seq === 2;
        $arrival = $sentAt++ + ONE_WAY_MS + ($lost ? RTT_MS : 0);
        $wire[] = [$stream, $arrival];
    }
}
$oneQueue = $perStream = ["A" => 0, "B" => 0, "C" => 0];
$current = 0;
foreach ($wire as [$stream, $arrival]) {
    $current = max($current, $arrival);
    $oneQueue[$stream] = $current;
    $perStream[$stream] = max($perStream[$stream] ?? 0, $arrival);
}
echo "stream  one queue  per-stream queue\n";
foreach ($oneQueue as $stream => $ms) {
    printf("%s       %4d ms    %4d ms\n", $stream, $ms, $perStream[$stream]);
}
```

```output
stream  one queue  per-stream queue
A         79 ms      34 ms
B         79 ms      79 ms
C         79 ms      36 ms
```

```notes
12 = "Only stream B's second packet is lost. It arrives one RTT late."
20 = "One queue: nothing is delivered before everything sent earlier has arrived."
22 = "One queue per stream: it waits only for this stream's earlier packets."
```

```ruby name=head_of_line.rb
ONE_WAY_MS = 25
RTT_MS = 50

Packet = Data.define(:stream, :sent_at, :lost) do
  def arrival = sent_at + ONE_WAY_MS + (lost ? RTT_MS : 0)
end

sends = (1..4).to_a.product(%w[A B C])
wire = sends.map.with_index do |(seq, stream), i|
  Packet.new(stream:, sent_at: i, lost: stream == "B" && seq == 2)
end

one_queue = {}
per_stream = Hash.new(0)
current = 0
wire.each do |p|
  current = [current, p.arrival].max
  one_queue[p.stream] = current
  per_stream[p.stream] = [per_stream[p.stream], p.arrival].max
end

puts "stream  one queue  queue per stream"
one_queue.each do |stream, ms|
  puts format("%<stream>s       %<one>4d ms    %<each>4d ms",
              stream:, one: ms, each: per_stream[stream])
end
```

```output
stream  one queue  queue per stream
A         79 ms      34 ms
B         79 ms      79 ms
C         79 ms      36 ms
```

```notes
10 = "Only the second packet of stream B is lost. It arrives one RTT late."
17 = "One queue: nothing is delivered before everything sent earlier has arrived."
19 = "One queue per stream: wait only for this stream's earlier packets."
```

## incidente-celular.log

{{quiz:c2-incident-1}}

# HTTP/2, HTTP/3 and the fallback

- HTTP/2 uses one connection per origin and compresses repeated headers.
- HTTP/3 runs on QUIC, over UDP: one handshake instead of two, and a connection id that outlives an address change.
- UDP can be blocked, so HTTP/2 over TCP stays as the fallback.

## ideia.md

```md
# HTTP/2, HTTP/3 and the fallback
**HTTP/2** keeps one connection per origin and sends many requests on it as streams.
**Header compression**: headers repeated on every request, such as cookies, travel as short references.
**HTTP/3** runs over **QUIC**, which is built on UDP.
QUIC joins the transport and TLS 1.3 handshakes into **one**: a new connection is ready after 1 RTT, against 2 for TCP plus TLS.
A QUIC connection has a **connection id**, so a phone that moves from Wi-Fi to mobile data keeps its connection.
Some networks block or throttle UDP, so a client that can't reach HTTP/3 must use HTTP/2 over TCP.
Keep **both**: HTTP/3 where it works, HTTP/2 over TCP as the **fallback**.
```

```notes
3 = "HTTP/2 names this HPACK. HTTP/3 uses a variant called QPACK."
5 = "TLS 1.3 is part of QUIC, not a layer added on top."
```

## incidente-udp.log

{{quiz:c3-incident-1}}

# The price of TLS

- A full handshake costs round trips and CPU: 1 RTT in TLS 1.3, 2 in TLS 1.2.
- A session ticket lets a returning client skip the certificate. Instances behind a balancer share the ticket key.
- The certificate chain travels in the first flight: extras cost bytes and can cost a round trip.

## ideia.md

```md
# The price of TLS
A full **TLS handshake** costs round trips and CPU: 1 RTT in TLS 1.3, 2 in TLS 1.2.
The server sends its **certificate chain**: its own certificate plus the **intermediates**, but not the root, which clients already hold.
Those bytes fill the first flight. A chain that is too big, or has extras, uses up the window and may cost one more round trip.
**Session resumption**: after a handshake, the server hands out a **session ticket**, a sealed note with the session's secrets.
A returning client sends it back and skips the certificate check and the public-key math.
In TLS 1.2 that saves a round trip. In TLS 1.3 it saves bytes and CPU, and the handshake still takes 1 RTT.
The ticket is sealed with a **ticket key**. Instances behind a balancer must **share** it, or a ticket from one is useless on another.
Rotate the ticket key on a schedule: a key kept for weeks lets anyone who steals it read old recorded sessions.
```

```notes
7 = "0-RTT, from How the internet works, goes further and accepts replay."
9 = "A stolen long-lived key weakens forward secrecy."
```

```panel
kind = "table"
title = "What resumption saves"
header = ["Version", "Full handshake", "Resumed"]
rows = [
  ["TLS 1.2", "2 RTT", "1 RTT"],
  ["TLS 1.3", "1 RTT", "1 RTT, fewer bytes, less CPU"],
]
```

## armadilha.sh

{{quiz:c4-trap-1}}

## incidente-cadeia.log

{{quiz:c4-incident-1}}

# Latency, bandwidth and the window

- Bandwidth is how much passes per second. Latency is how long one trip takes.
- The sender can't have more than one window of unconfirmed data in flight, so throughput is at most window / RTT.
- To fill a long fast path, the window must reach the bandwidth-delay product.

## ideia.md

```md
# Latency, bandwidth and the window
**Bandwidth**: how many bits per second the link carries. **Latency**: how long one trip takes.
A short transfer is bound by latency. A large one is bound by bandwidth, if the window lets it.
The sender can't have more unconfirmed data in flight than the **window**. So throughput is at most **window / RTT**.
The **bandwidth-delay product** is bandwidth × RTT: the bytes that must be in flight to keep the link full.
If the window is smaller than that, the link sits partly empty, however fast it is.
Fixes: let the window grow, with larger buffers, or split the transfer over **parallel connections**, each with its own window.
Parallel connections cost memory and compete with each other for the same path.
```

```notes
5 = "A 100 Mbit/s link with 40 ms of RTT: 12.5 MB/s × 0.04 s = 500 KB in flight."
```

```panel
kind = "table"
title = "Short or bulk"
header = ["Transfer", "Bound by", "What helps"]
rows = [
  ["A 5 KB API call", "latency", "fewer round trips"],
  ["A 2 GB copy between regions", "the window", "bigger window, parallel connections"],
]
```

## Window.java

```java
import java.util.Locale;

public class Window {
    static final long WINDOW_BYTES = 65_536;
    static final long LINK_MBIT = 1_000;

    public static void main(String[] args) {
        int[] rtts = {1, 20, 80, 150};
        System.out.println("rtt     needed window   throughput");
        for (int rtt : rtts) {
            double needed = LINK_MBIT * 1e6 / 8 * rtt / 1000;
            double limit = WINDOW_BYTES * 8.0 / (rtt / 1000.0) / 1e6;
            System.out.printf(Locale.ROOT, "%3d ms  %8.0f KB     %6.1f Mbit/s%n",
                rtt, needed / 1024, Math.min(LINK_MBIT, limit));
        }
    }
}
```

```output
rtt     needed window   throughput
  1 ms       122 KB      524.3 Mbit/s
 20 ms      2441 KB       26.2 Mbit/s
 80 ms      9766 KB        6.6 Mbit/s
150 ms     18311 KB        3.5 Mbit/s
```

```notes
4 = "Illustrative: a fixed 64 KB window."
12 = "Window / RTT: the ceiling of one connection, whatever the link."
```

```python name=window.py
WINDOW_BYTES = 65_536
LINK_MBIT = 1_000

print("rtt     needed window   throughput")
for rtt in (1, 20, 80, 150):
    needed = LINK_MBIT * 1e6 / 8 * rtt / 1000
    limit = WINDOW_BYTES * 8 / (rtt / 1000) / 1e6
    print(f"{rtt:3} ms  {needed / 1024:8.0f} KB     "
          f"{min(LINK_MBIT, limit):6.1f} Mbit/s")
```

```output
rtt     needed window   throughput
  1 ms       122 KB      524.3 Mbit/s
 20 ms      2441 KB       26.2 Mbit/s
 80 ms      9766 KB        6.6 Mbit/s
150 ms     18311 KB        3.5 Mbit/s
```

```notes
1 = "Illustrative: a fixed 64 KB window."
7 = "Window / RTT: the ceiling of one connection, whatever the link."
```

```go name=window.go
package main

import "fmt"

const (
	windowBytes = 65_536
	linkMbit    = 1_000.0
)

func main() {
	fmt.Println("rtt     needed window   throughput")
	for _, rtt := range []int{1, 20, 80, 150} {
		seconds := float64(rtt) / 1000
		needed := linkMbit * 1e6 / 8 * seconds
		limit := windowBytes * 8 / seconds / 1e6
		fmt.Printf("%3d ms  %8.0f KB     %6.1f Mbit/s\n",
			rtt, needed/1024, min(linkMbit, limit))
	}
}
```

```output
rtt     needed window   throughput
  1 ms       122 KB      524.3 Mbit/s
 20 ms      2441 KB       26.2 Mbit/s
 80 ms      9766 KB        6.6 Mbit/s
150 ms     18311 KB        3.5 Mbit/s
```

```notes
6 = "Illustrative: a fixed 64 KB window."
15 = "Window / RTT: the ceiling of one connection, whatever the link."
```

```typescript name=window.ts
const WINDOW_BYTES = 65_536;
const LINK_MBIT = 1_000;

console.log("rtt     needed window   throughput");
for (const rtt of [1, 20, 80, 150]) {
  const needed = (LINK_MBIT * 1e6 / 8) * rtt / 1000;
  const limit = WINDOW_BYTES * 8 / (rtt / 1000) / 1e6;
  const kb = (needed / 1024).toFixed(0).padStart(8);
  const mbit = Math.min(LINK_MBIT, limit).toFixed(1).padStart(6);
  const ms = String(rtt).padStart(3);
  console.log(`${ms} ms  ${kb} KB     ${mbit} Mbit/s`);
}
```

```output
rtt     needed window   throughput
  1 ms       122 KB      524.3 Mbit/s
 20 ms      2441 KB       26.2 Mbit/s
 80 ms      9766 KB        6.6 Mbit/s
150 ms     18311 KB        3.5 Mbit/s
```

```notes
1 = "Illustrative: a fixed 64 KB window."
7 = "Window / RTT: the ceiling of one connection, whatever the link."
```

```kotlin name=window.kt
import java.util.Locale

const val WINDOW_BYTES = 65_536
const val LINK_MBIT = 1_000.0

fun main() {
    println("rtt     needed window   throughput")
    for (rtt in listOf(1, 20, 80, 150)) {
        val seconds = rtt / 1000.0
        val needed = LINK_MBIT * 1e6 / 8 * seconds
        val limit = WINDOW_BYTES * 8 / seconds / 1e6
        println(
            "%3d ms  %8.0f KB     %6.1f Mbit/s".format(
                Locale.ROOT, rtt, needed / 1024, minOf(LINK_MBIT, limit),
            )
        )
    }
}
```

```output
rtt     needed window   throughput
  1 ms       122 KB      524.3 Mbit/s
 20 ms      2441 KB       26.2 Mbit/s
 80 ms      9766 KB        6.6 Mbit/s
150 ms     18311 KB        3.5 Mbit/s
```

```notes
3 = "Illustrative: a fixed 64 KB window."
11 = "Window / RTT: the ceiling of one connection, whatever the link."
```

```php name=window.php
<?php

declare(strict_types=1);

const WINDOW_BYTES = 65_536;
const LINK_MBIT = 1_000;

echo "rtt     window needed    throughput\n";
foreach ([1, 20, 80, 150] as $rtt) {
    $needed = LINK_MBIT * 1e6 / 8 * $rtt / 1000;
    $limit = WINDOW_BYTES * 8 / ($rtt / 1000) / 1e6;
    printf("%3d ms  %8.0f KB     %6.1f Mbit/s\n",
        $rtt, $needed / 1024, min(LINK_MBIT, $limit));
}
```

```output
rtt     window needed    throughput
  1 ms       122 KB      524.3 Mbit/s
 20 ms      2441 KB       26.2 Mbit/s
 80 ms      9766 KB        6.6 Mbit/s
150 ms     18311 KB        3.5 Mbit/s
```

```notes
5 = "Illustrative: a fixed 64 KB window."
11 = "Window / RTT: the ceiling of one connection, whatever the link."
```

```ruby name=window.rb
WINDOW_BYTES = 65_536
LINK_MBIT = 1_000

puts "rtt     needed window   throughput"
[1, 20, 80, 150].each do |rtt|
  needed = LINK_MBIT * 1e6 / 8 * rtt / 1000
  limit = WINDOW_BYTES * 8 / (rtt / 1000.0) / 1e6
  puts format("%<rtt>3d ms  %<kb>8.0f KB     %<mbit>6.1f Mbit/s",
              rtt:, kb: needed / 1024, mbit: [LINK_MBIT, limit].min)
end
```

```output
rtt     needed window   throughput
  1 ms       122 KB      524.3 Mbit/s
 20 ms      2441 KB       26.2 Mbit/s
 80 ms      9766 KB        6.6 Mbit/s
150 ms     18311 KB        3.5 Mbit/s
```

```notes
1 = "Illustrative: a fixed 64 KB window."
7 = "Window / RTT: the ceiling of one connection, whatever the link."
```

## incidente-replicacao.log

{{quiz:c5-incident-1}}
