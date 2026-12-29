+++
title = "Notification system"
npc = "Engineer Odília Antena"
hello = [
  "Push, email and SMS for the whole city leave from this tower.",
  "Registered mail doesn't wait behind the flyer truck.",
]
after = "Now the message arrives once, on time, and only for those who want it."

[techniques.topic-per-priority]
name = "Topic per priority"
desc = "On each channel, transactional and marketing go in separate topics and workers: the campaign doesn't delay the verification code."

[techniques.collapse-id]
name = "Collapse-id on the device"
desc = "Every attempt at the same notification carries the same apns-collapse-id (on Android, the same tag), and the device shows only one."

[techniques.delete-dead-tokens]
name = "Delete only dead tokens"
desc = "Delete the push token only on 404 UNREGISTERED (FCM) or 410 (APNs); 429 and 5xx are retried with backoff."
+++

# The code doesn't wait for the campaign

- Whoever generates the event only publishes and gets a 202. The notification service handles preferences, template, channels and retries.
- The peak defines the design, not the average: the queue sits at the center.
- Each channel has its own queue, with separate transactional and marketing topics, because inside a topic there is no priority.

## ideia.md

```md
# The order publishes, the tower sends
Whoever generates the event only publishes and gets a 202. Preferences, template, channels and retries stay in the notification service.
- One queue per **channel**. Inside it, a transactional topic and a marketing one, each with its own workers.
- Inside a topic there is no priority: the **OTP** (One-Time Password) waits behind everything that came in before it.
- The provider quota is contracted: more workers don't raise it. **SMS** (Short Message Service) is the most limited.
- The peak defines the design, not the average.
```

```notes
2 = "The order doesn't wait for the provider: if FCM (Firebase Cloud Messaging) gets slow or goes down, only the notification is delayed."
6 = "50 million a day is ~600/s. A campaign of 10 million in 10 minutes is ~16,700/s: almost 30 times more."
```

```panel
kind = "flow"
title = "The path of a notification"
caption = "Preferences (many reads, few writes) come from a cache with a TTL (Time To Live) of minutes: the LGPD (Brazil's data protection law) opt-out has to take effect fast."
steps = [
  "Event",
  "Notifications",
  "Topic",
  "Workers",
  "Provider",
]
```

## Priority.java

```java
import java.util.List;

public class Priority {
    record Batch(String kind, long count) {}
    static final long SENDS_PER_SEC = 3_333;

    // seconds until the worker reaches the OTP
    static long otpWait(List<Batch> queue) {
        long before = 0;
        for (Batch b : queue) {
            if (b.kind().equals("otp")) break;
            before += b.count();
        }
        return before / SENDS_PER_SEC;
    }

    public static void main(String[] args) {
        var single = List.of(
            new Batch("campaign", 8_000_000),
            new Batch("otp", 1));
        long s = otpWait(single);
        System.out.println("single topic: OTP waits "
            + s + " s (" + s / 60 + " min)");

        var transactional = List.of(new Batch("otp", 1));
        System.out.println("own topic: waits "
            + otpWait(transactional) + " s");
        System.out.println("and the campaign goes on in"
            + " its own topic");
    }
}
```

```output
single topic: OTP waits 2400 s (40 min)
own topic: waits 0 s
and the campaign goes on in its own topic
```

```notes
5 = "3 to 4 workers. More workers don't get past the provider quota."
```

```python name=priority.py
from itertools import takewhile

SENDS_PER_SEC = 3_333


# seconds until the worker reaches the OTP
def otp_wait(queue: list[tuple[str, int]]) -> int:
    ahead = takewhile(lambda batch: batch[0] != "otp", queue)
    return sum(count for _, count in ahead) // SENDS_PER_SEC


s = otp_wait([("campaign", 8_000_000), ("otp", 1)])
print(f"single topic: OTP waits {s} s ({s // 60} min)")

print(f"own topic: waits {otp_wait([('otp', 1)])} s")
print("and the campaign goes on in its own topic")
```

```output
single topic: OTP waits 2400 s (40 min)
own topic: waits 0 s
and the campaign goes on in its own topic
```

```notes
3 = "3 to 4 workers. More workers don't get past the provider quota."
```

```kotlin name=priority.kt
data class Batch(val kind: String, val count: Long)

const val SENDS_PER_SEC = 3_333L

// seconds until the worker reaches the OTP
fun otpWait(queue: List<Batch>): Long {
    val before = queue.takeWhile { it.kind != "otp" }
        .sumOf { it.count }
    return before / SENDS_PER_SEC
}

fun main() {
    val single = listOf(
        Batch("campaign", 8_000_000),
        Batch("otp", 1),
    )
    val s = otpWait(single)
    println("single topic: OTP waits $s s (${s / 60} min)")

    val transactional = listOf(Batch("otp", 1))
    println("own topic: waits ${otpWait(transactional)} s")
    println("and the campaign goes on in its own topic")
}
```

```output
single topic: OTP waits 2400 s (40 min)
own topic: waits 0 s
and the campaign goes on in its own topic
```

```notes
3 = "3 to 4 workers. More workers don't get past the provider quota."
```

```go name=priority.go
package main

import "fmt"

type batch struct {
	kind  string
	count int
}

const sendsPerSec = 3_333

// seconds until the worker reaches the OTP
func otpWait(queue []batch) int {
	before := 0
	for _, b := range queue {
		if b.kind == "otp" {
			break
		}
		before += b.count
	}
	return before / sendsPerSec
}

func main() {
	single := []batch{
		{"campaign", 8_000_000},
		{"otp", 1},
	}
	s := otpWait(single)
	fmt.Printf("single topic: OTP waits %d s (%d min)\n",
		s, s/60)

	transactional := []batch{{"otp", 1}}
	fmt.Printf("own topic: waits %d s\n",
		otpWait(transactional))
	fmt.Println("and the campaign goes on in its own topic")
}
```

```output
single topic: OTP waits 2400 s (40 min)
own topic: waits 0 s
and the campaign goes on in its own topic
```

```notes
10 = "3 to 4 workers. More workers don't get past the provider quota."
```

```typescript name=priority.ts
type Batch = { kind: "campaign" | "otp"; count: number };
const SENDS_PER_SEC = 3_333;

// seconds until the worker reaches the OTP
function otpWait(queue: readonly Batch[]) {
  const otp = queue.findIndex((batch) => batch.kind === "otp");
  const before = queue.slice(0, otp).reduce((sum, b) => sum + b.count, 0);
  return Math.floor(before / SENDS_PER_SEC);
}

const s = otpWait([
  { kind: "campaign", count: 8_000_000 },
  { kind: "otp", count: 1 },
]);
console.log(`single topic: OTP waits ${s} s (${Math.floor(s / 60)} min)`);

console.log(`own topic: waits ${otpWait([{ kind: "otp", count: 1 }])} s`);
console.log("and the campaign goes on in its own topic");
```

```output
single topic: OTP waits 2400 s (40 min)
own topic: waits 0 s
and the campaign goes on in its own topic
```

```notes
2 = "3 to 4 workers. More workers don't get past the provider quota."
```

```ruby name=priority.rb
Batch = Data.define(:kind, :count)
SENDS_PER_SEC = 3_333

# seconds until the worker reaches the OTP
def otp_wait(queue)
  before = queue.take_while { it.kind != :otp }
  before.sum(&:count) / SENDS_PER_SEC
end

campaign = Batch.new(kind: :campaign, count: 8_000_000)
otp = Batch.new(kind: :otp, count: 1)
s = otp_wait([campaign, otp])
puts "single topic: OTP waits #{s} s (#{s / 60} min)"

puts "own topic: waits #{otp_wait([otp])} s"
puts "and the campaign goes on in its own topic"
```

```output
single topic: OTP waits 2400 s (40 min)
own topic: waits 0 s
and the campaign goes on in its own topic
```

```notes
2 = "3 to 4 workers. More workers don't get past the provider quota."
```

```csharp name=priority.cs
const int SendsPerSec = 3_333;

var s = OtpWait([new("campaign", 8_000_000), new("otp", 1)]);
Console.WriteLine($"single topic: OTP waits {s} s ({s / 60} min)");

Console.WriteLine($"own topic: waits {OtpWait([new("otp", 1)])} s");
Console.WriteLine("and the campaign goes on in its own topic");

// seconds until the worker reaches the OTP
static long OtpWait(IEnumerable<Batch> queue) =>
    queue.TakeWhile(b => b.Kind != "otp").Sum(b => b.Count) / SendsPerSec;

record Batch(string Kind, long Count);
```

```output
single topic: OTP waits 2400 s (40 min)
own topic: waits 0 s
and the campaign goes on in its own topic
```

```notes
1 = "3 to 4 workers. More workers don't get past the provider quota."
```

```php name=priority.php
<?php

declare(strict_types=1);

const SENDS_PER_SEC = 3_333;

// seconds until the worker reaches the OTP
/** @param list<array{string, int}> $queue */
function otpWait(array $queue): int
{
    $before = 0;
    foreach ($queue as [$kind, $count]) {
        if ($kind === 'otp') {
            break;
        }
        $before += $count;
    }
    return intdiv($before, SENDS_PER_SEC);
}

$s = otpWait([['campaign', 8_000_000], ['otp', 1]]);
echo "single topic: OTP waits $s s (", intdiv($s, 60), " min)\n";

echo 'own topic: waits ', otpWait([['otp', 1]]), " s\n";
echo "and the campaign goes on in its own topic\n";
```

```output
single topic: OTP waits 2400 s (40 min)
own topic: waits 0 s
and the campaign goes on in its own topic
```

```notes
5 = "3 to 4 workers. More workers don't get past the provider quota."
```

```panel
kind = "bars"
title = "OTP wait"
unit = "s"
items = [
  { label = "single topic", value = 2400.0, color = "erro", text = "2400 s" },
  { label = "own topic", value = 0.0, color = "ok", text = "0 s" },
]
```

## incidente-preferencias.log

{{quiz:c1-incident-1}}

# At least once, shown once

- A provider timeout is an ambiguous failure: at least once, with deduplication at the point that recognizes the repeat.
- Two points: at the worker, the unique key (notification_id, channel); on the device, the collapse-id or the tag.
- The claim is SENDING with a deadline, and SENT only after the 200.

## ideia.md

```md
# Ambiguous failure
Provider timeout: the push may or may not have arrived.
- **At most once**: no resend. It may be lost.
- **At least once**: resend. It may duplicate.
- "Exactly once" doesn't exist on this stretch. Whoever can recognize the repeat deduplicates.
- Kafka redelivers what didn't get its offset committed: a deploy mid-batch, a rebalance.
- On the device, the **collapse-id** or the **tag** show only one.
```

```notes
7 = "APNs (Apple Push Notification service): apns-collapse-id. On Android it's the tag; collapse_key only acts on an offline device."
```

```panel
kind = "table"
title = "Where the copy is stopped"
header = ["Point", "What causes the copy", "What stops it"]
rows = [
  ["worker", "Kafka redelivery", "unique key + SENDING with a deadline"],
  ["device", "retry after a timeout", "collapse-id or tag"],
]
```

## incidente-deploy.log

{{quiz:c2-incident-1}}

## Claim.java

```java
public class Claim {
    enum R { CLAIMED, IN_FLIGHT, ALREADY_SENT }
    enum S { PENDING, SENDING, SENT }

    static S status = S.PENDING;
    static long leaseUntil;

    // UPDATE ... WHERE PENDING
    //   OR (SENDING AND lease_until < now)
    static R claim(long now) {
        if (status == S.SENT) return R.ALREADY_SENT;
        if (status == S.SENDING && leaseUntil >= now)
            return R.IN_FLIGHT;
        status = S.SENDING;
        leaseUntil = now + 120; // 2 minutes
        return R.CLAIMED;
    }

    static void show(String who, long t) {
        System.out.println("t=" + t + " " + who
            + ": " + claim(t));
    }

    public static void main(String[] args) {
        show("worker A", 0); // A dies
        show("redelivery", 30);
        show("worker B", 121);
        status = S.SENT; // SENT only after the 200
        show("redelivery", 200);
    }
}
```

```output
t=0 worker A: CLAIMED
t=30 redelivery: IN_FLIGHT
t=121 worker B: CLAIMED
t=200 redelivery: ALREADY_SENT
```

```notes
9 = "The conditional UPDATE is atomic in the database: only one worker wins."
28 = "SENT only after the provider's 200."
```

```python name=claim.py
from enum import Enum

R = Enum("R", "CLAIMED IN_FLIGHT ALREADY_SENT")
S = Enum("S", "PENDING SENDING SENT")


class Delivery:
    def __init__(self) -> None:
        self.status = S.PENDING
        self.lease_until = 0

    # UPDATE ... WHERE PENDING
    #   OR (SENDING AND lease_until < now)
    def claim(self, now: int) -> R:
        if self.status is S.SENT:
            return R.ALREADY_SENT
        if self.status is S.SENDING and self.lease_until >= now:
            return R.IN_FLIGHT
        self.status = S.SENDING
        self.lease_until = now + 120  # 2 minutes
        return R.CLAIMED


delivery = Delivery()


def show(who: str, t: int) -> None:
    print(f"t={t} {who}: {delivery.claim(t).name}")


show("worker A", 0)  # A dies
show("redelivery", 30)
show("worker B", 121)
delivery.status = S.SENT  # SENT only after the 200
show("redelivery", 200)
```

```output
t=0 worker A: CLAIMED
t=30 redelivery: IN_FLIGHT
t=121 worker B: CLAIMED
t=200 redelivery: ALREADY_SENT
```

```notes
19 = "The conditional UPDATE is atomic in the database: only one worker wins."
34 = "SENT only after the provider's 200."
```

```kotlin name=claim.kt
enum class R { CLAIMED, IN_FLIGHT, ALREADY_SENT }
enum class S { PENDING, SENDING, SENT }

class Delivery {
    var status = S.PENDING
    private var leaseUntil = 0L

    // UPDATE ... WHERE PENDING
    //   OR (SENDING AND lease_until < now)
    fun claim(now: Long): R = when {
        status == S.SENT -> R.ALREADY_SENT
        status == S.SENDING && leaseUntil >= now -> R.IN_FLIGHT
        else -> {
            status = S.SENDING
            leaseUntil = now + 120 // 2 minutes
            R.CLAIMED
        }
    }
}

fun main() {
    val delivery = Delivery()
    fun show(who: String, t: Long) =
        println("t=$t $who: ${delivery.claim(t)}")

    show("worker A", 0) // A dies
    show("redelivery", 30)
    show("worker B", 121)
    delivery.status = S.SENT // SENT only after the 200
    show("redelivery", 200)
}
```

```output
t=0 worker A: CLAIMED
t=30 redelivery: IN_FLIGHT
t=121 worker B: CLAIMED
t=200 redelivery: ALREADY_SENT
```

```notes
14 = "The conditional UPDATE is atomic in the database: only one worker wins."
29 = "SENT only after the provider's 200."
```

```go name=claim.go
package main

import "fmt"

type status string

const (
	pending = status("PENDING")
	sending = status("SENDING")
	sent    = status("SENT")
)

var (
	current    = pending
	leaseUntil int
)

// UPDATE ... WHERE PENDING
//
//	OR (SENDING AND lease_until < now)
func claim(now int) string {
	if current == sent {
		return "ALREADY_SENT"
	}
	if current == sending && leaseUntil >= now {
		return "IN_FLIGHT"
	}
	current = sending
	leaseUntil = now + 120 // 2 minutes
	return "CLAIMED"
}

func show(who string, t int) {
	fmt.Printf("t=%d %s: %s\n", t, who, claim(t))
}

func main() {
	show("worker A", 0) // A dies
	show("redelivery", 30)
	show("worker B", 121)
	current = sent // SENT only after the 200
	show("redelivery", 200)
}
```

```output
t=0 worker A: CLAIMED
t=30 redelivery: IN_FLIGHT
t=121 worker B: CLAIMED
t=200 redelivery: ALREADY_SENT
```

```notes
20 = "The conditional UPDATE is atomic in the database: only one worker wins."
41 = "SENT only after the provider's 200."
```

```typescript name=claim.ts
type Status = "PENDING" | "SENDING" | "SENT";

const delivery = { status: "PENDING" as Status, leaseUntil: 0 };

// UPDATE ... WHERE PENDING
//   OR (SENDING AND lease_until < now)
function claim(now: number) {
  if (delivery.status === "SENT") return "ALREADY_SENT";
  if (delivery.status === "SENDING" && delivery.leaseUntil >= now) {
    return "IN_FLIGHT";
  }
  delivery.status = "SENDING";
  delivery.leaseUntil = now + 120; // 2 minutes
  return "CLAIMED";
}

const show = (who: string, t: number) => console.log(`t=${t} ${who}: ${claim(t)}`);

show("worker A", 0); // A dies
show("redelivery", 30);
show("worker B", 121);
delivery.status = "SENT"; // SENT only after the 200
show("redelivery", 200);
```

```output
t=0 worker A: CLAIMED
t=30 redelivery: IN_FLIGHT
t=121 worker B: CLAIMED
t=200 redelivery: ALREADY_SENT
```

```notes
6 = "The conditional UPDATE is atomic in the database: only one worker wins."
22 = "SENT only after the provider's 200."
```

```ruby name=claim.rb
class Delivery
  def initialize
    @status = :pending
    @lease_until = nil
  end

  # UPDATE ... WHERE PENDING
  #   OR (SENDING AND lease_until < now)
  def claim(now)
    return :ALREADY_SENT if @status == :sent
    return :IN_FLIGHT if busy?(now)

    @status = :sending
    @lease_until = now + 120 # 2 minutes
    :CLAIMED
  end

  def sent!
    @status = :sent
  end

  private

  def busy?(now)
    @status == :sending && @lease_until >= now
  end
end

delivery = Delivery.new
show = ->(who, t) { puts "t=#{t} #{who}: #{delivery.claim(t)}" }
show.call("worker A", 0) # A dies
show.call("redelivery", 30)
show.call("worker B", 121)
delivery.sent! # SENT only after the 200
show.call("redelivery", 200)
```

```output
t=0 worker A: CLAIMED
t=30 redelivery: IN_FLIGHT
t=121 worker B: CLAIMED
t=200 redelivery: ALREADY_SENT
```

```notes
13 = "The conditional UPDATE is atomic in the database: only one worker wins."
34 = "SENT only after the provider's 200."
```

```csharp name=claim.cs
var delivery = new Delivery();
Show("worker A", 0); // A dies
Show("redelivery", 30);
Show("worker B", 121);
delivery.MarkSent(); // SENT only after the 200
Show("redelivery", 200);

void Show(string who, long t) =>
    Console.WriteLine($"t={t} {who}: {delivery.Claim(t)}");

enum ClaimResult { Claimed, InFlight, AlreadySent }

enum Status { Pending, Sending, Sent }

sealed class Delivery
{
    private Status _status = Status.Pending;
    private long _leaseUntil;

    // UPDATE ... WHERE PENDING
    //   OR (SENDING AND lease_until < now)
    public ClaimResult Claim(long now)
    {
        if (_status is Status.Sent)
        {
            return ClaimResult.AlreadySent;
        }
        if (_status is Status.Sending && _leaseUntil >= now)
        {
            return ClaimResult.InFlight;
        }
        (_status, _leaseUntil) = (Status.Sending, now + 120); // 2 minutes
        return ClaimResult.Claimed;
    }

    public void MarkSent() => _status = Status.Sent;
}
```

```output
t=0 worker A: Claimed
t=30 redelivery: InFlight
t=121 worker B: Claimed
t=200 redelivery: AlreadySent
```

```notes
32 = "The conditional UPDATE is atomic in the database: only one worker wins."
5 = "SENT only after the provider's 200."
```

```php name=claim.php
<?php

declare(strict_types=1);

enum ClaimResult
{
    case CLAIMED;
    case IN_FLIGHT;
    case ALREADY_SENT;
}

enum Status
{
    case PENDING;
    case SENDING;
    case SENT;
}

final class Delivery
{
    private Status $status = Status::PENDING;
    private int $leaseUntil = 0;

    // UPDATE ... WHERE PENDING
    //   OR (SENDING AND lease_until < now)
    public function claim(int $now): ClaimResult
    {
        if ($this->status === Status::SENT) {
            return ClaimResult::ALREADY_SENT;
        }
        if ($this->status === Status::SENDING && $this->leaseUntil >= $now) {
            return ClaimResult::IN_FLIGHT;
        }
        $this->status = Status::SENDING;
        $this->leaseUntil = $now + 120; // 2 minutes
        return ClaimResult::CLAIMED;
    }

    public function markSent(): void
    {
        $this->status = Status::SENT;
    }
}

function show(Delivery $delivery, string $who, int $t): void
{
    echo "t=$t $who: {$delivery->claim($t)->name}\n";
}

$delivery = new Delivery();
show($delivery, 'worker A', 0); // A dies
show($delivery, 'redelivery', 30);
show($delivery, 'worker B', 121);
$delivery->markSent(); // SENT only after the 200
show($delivery, 'redelivery', 200);
```

```output
t=0 worker A: CLAIMED
t=30 redelivery: IN_FLIGHT
t=121 worker B: CLAIMED
t=200 redelivery: ALREADY_SENT
```

```notes
26 = "The conditional UPDATE is atomic in the database: only one worker wins."
54 = "SENT only after the provider's 200."
```

```panel
kind = "text"
title = "The claim UPDATE"
lines = [
  "`UPDATE delivery SET status = 'SENDING', lease_until = now() + interval '2 minutes' WHERE notification_id = ? AND channel = 'PUSH' AND (status = 'PENDING' OR (status = 'SENDING' AND lease_until < now()))`",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Failing without blocking the queue

- Retrying on the partition itself blocks whoever comes behind: retry topics free the partition.
- When attempts run out, the message goes to the DLQ, and the replay discards what lost its meaning.
- A permanent error deletes the token (404 on FCM, 410 on APNs); 429 and 5xx retry and never delete.

## Retry.java

```java
import java.util.List;

public class Retry {
    record Msg(String id, int failures) {}
    record Outcome(boolean sent, int t) {}

    // up to 5 attempts; waits 1, 2, 4 and 8 s
    static Outcome attempt(Msg m, int t) {
        for (int i = 0; i < 5; i++) {
            if (i >= m.failures())
                return new Outcome(true, t);
            if (i < 4) t += 1 << i;
        }
        return new Outcome(false, t);
    }

    public static void main(String[] args) {
        var queue = List.of(new Msg("email-A", 3),
            new Msg("otp-B", 0), new Msg("otp-C", 0));

        System.out.println("-- retries on the partition");
        int t = 0;
        for (var m : queue) {
            t = attempt(m, t).t(); // the partition waits
            System.out.println(m.id() + " leaves at t=" + t);
        }
        System.out.println("-- retry topics");
        for (var m : queue) {
            int s = attempt(m, 0).t(); // each in its own
            System.out.println(m.id() + " leaves at t=" + s);
        }
        var d = attempt(new Msg("email-D", 9), 0);
        System.out.println("email-D exhausts: "
            + (d.sent() ? "sent" : "DLT")
            + " at t=" + d.t());
    }
}
```

```output
-- retries on the partition
email-A leaves at t=7
otp-B leaves at t=7
otp-C leaves at t=7
-- retry topics
email-A leaves at t=7
otp-B leaves at t=0
otp-C leaves at t=0
email-D exhausts: DLT at t=15
```

```notes
12 = "In production, add jitter, as in the Citadel, so the workers don't all come back together."
```

```python name=retry.py
from typing import NamedTuple


class Msg(NamedTuple):
    id: str
    failures: int


# up to 5 attempts; waits 1, 2, 4 and 8 s
def attempt(m: Msg, t: int = 0) -> tuple[bool, int]:
    for i in range(5):
        if i >= m.failures:
            return True, t
        if i < 4:
            t += 1 << i
    return False, t


queue = [Msg("email-A", 3), Msg("otp-B", 0), Msg("otp-C", 0)]

print("-- retries on the partition")
t = 0
for m in queue:
    _, t = attempt(m, t)  # the partition waits
    print(f"{m.id} leaves at t={t}")
print("-- retry topics")
for m in queue:  # each in its own
    print(f"{m.id} leaves at t={attempt(m)[1]}")
sent, t = attempt(Msg("email-D", 9))
fate = "sent" if sent else "DLT"
print(f"email-D exhausts: {fate} at t={t}")
```

```output
-- retries on the partition
email-A leaves at t=7
otp-B leaves at t=7
otp-C leaves at t=7
-- retry topics
email-A leaves at t=7
otp-B leaves at t=0
otp-C leaves at t=0
email-D exhausts: DLT at t=15
```

```notes
15 = "In production, add jitter, as in the Citadel, so the workers don't all come back together."
```

```kotlin name=retry.kt
data class Msg(val id: String, val failures: Int)
data class Outcome(val sent: Boolean, val t: Int)

// up to 5 attempts; waits 1, 2, 4 and 8 s
fun attempt(m: Msg, start: Int = 0): Outcome {
    var t = start
    for (i in 0..<5) {
        if (i >= m.failures) return Outcome(true, t)
        if (i < 4) t += 1 shl i
    }
    return Outcome(false, t)
}

fun main() {
    val queue = listOf(Msg("email-A", 3), Msg("otp-B", 0), Msg("otp-C", 0))

    println("-- retries on the partition")
    var t = 0
    for (m in queue) {
        t = attempt(m, t).t // the partition waits
        println("${m.id} leaves at t=$t")
    }
    println("-- retry topics")
    for (m in queue) // each in its own
        println("${m.id} leaves at t=${attempt(m).t}")
    val d = attempt(Msg("email-D", 9))
    val fate = if (d.sent) "sent" else "DLT"
    println("email-D exhausts: $fate at t=${d.t}")
}
```

```output
-- retries on the partition
email-A leaves at t=7
otp-B leaves at t=7
otp-C leaves at t=7
-- retry topics
email-A leaves at t=7
otp-B leaves at t=0
otp-C leaves at t=0
email-D exhausts: DLT at t=15
```

```notes
9 = "In production, add jitter, as in the Citadel, so the workers don't all come back together."
```

```go name=retry.go
package main

import "fmt"

type msg struct {
	id       string
	failures int
}

// up to 5 attempts; waits 1, 2, 4 and 8 s
func attempt(m msg, t int) (bool, int) {
	for i := range 5 {
		if i >= m.failures {
			return true, t
		}
		if i < 4 {
			t += 1 << i
		}
	}
	return false, t
}

func main() {
	queue := []msg{{"email-A", 3},
		{"otp-B", 0}, {"otp-C", 0}}

	fmt.Println("-- retries on the partition")
	t := 0
	for _, m := range queue {
		_, t = attempt(m, t) // the partition waits
		fmt.Printf("%s leaves at t=%d\n", m.id, t)
	}
	fmt.Println("-- retry topics")
	for _, m := range queue {
		_, s := attempt(m, 0) // each in its own
		fmt.Printf("%s leaves at t=%d\n", m.id, s)
	}
	ok, end := attempt(msg{"email-D", 9}, 0)
	fate := "DLT"
	if ok {
		fate = "sent"
	}
	fmt.Printf("email-D exhausts: %s at t=%d\n",
		fate, end)
}
```

```output
-- retries on the partition
email-A leaves at t=7
otp-B leaves at t=7
otp-C leaves at t=7
-- retry topics
email-A leaves at t=7
otp-B leaves at t=0
otp-C leaves at t=0
email-D exhausts: DLT at t=15
```

```notes
17 = "In production, add jitter, as in the Citadel, so the workers don't all come back together."
```

```typescript name=retry.ts
type Msg = { id: string; failures: number };

// up to 5 attempts; waits 1, 2, 4 and 8 s
function attempt({ failures }: Msg, t = 0) {
  for (let i = 0; i < 5; i++) {
    if (i >= failures) return { sent: true, t };
    if (i < 4) t += 1 << i;
  }
  return { sent: false, t };
}

const queue: Msg[] = [
  { id: "email-A", failures: 3 },
  { id: "otp-B", failures: 0 },
  { id: "otp-C", failures: 0 },
];

console.log("-- retries on the partition");
let t = 0;
for (const m of queue) {
  t = attempt(m, t).t; // the partition waits
  console.log(`${m.id} leaves at t=${t}`);
}
console.log("-- retry topics");
for (const m of queue) { // each in its own
  console.log(`${m.id} leaves at t=${attempt(m).t}`);
}
const d = attempt({ id: "email-D", failures: 9 });
console.log(`email-D exhausts: ${d.sent ? "sent" : "DLT"} at t=${d.t}`);
```

```output
-- retries on the partition
email-A leaves at t=7
otp-B leaves at t=7
otp-C leaves at t=7
-- retry topics
email-A leaves at t=7
otp-B leaves at t=0
otp-C leaves at t=0
email-D exhausts: DLT at t=15
```

```notes
7 = "In production, add jitter, as in the Citadel, so the workers don't all come back together."
```

```ruby name=retry.rb
Msg = Data.define(:id, :failures)
Outcome = Data.define(:sent, :t)

# up to 5 attempts; waits 1, 2, 4 and 8 s
def attempt(msg, start)
  t = start
  5.times do |i|
    return Outcome.new(sent: true, t:) if i >= msg.failures

    t += 2**i if i < 4
  end
  Outcome.new(sent: false, t:)
end

queue = [["email-A", 3], ["otp-B", 0], ["otp-C", 0]]
        .map { |id, failures| Msg.new(id:, failures:) }

puts "-- retries on the partition"
clock = 0
queue.each do |msg|
  clock = attempt(msg, clock).t # the partition waits
  puts "#{msg.id} leaves at t=#{clock}"
end
puts "-- retry topics"
queue.each do |msg|
  t = attempt(msg, 0).t # each in its own
  puts "#{msg.id} leaves at t=#{t}"
end
outcome = attempt(Msg.new(id: "email-D", failures: 9), 0)
fate = outcome.sent ? "sent" : "DLT"
puts "email-D exhausts: #{fate} at t=#{outcome.t}"
```

```output
-- retries on the partition
email-A leaves at t=7
otp-B leaves at t=7
otp-C leaves at t=7
-- retry topics
email-A leaves at t=7
otp-B leaves at t=0
otp-C leaves at t=0
email-D exhausts: DLT at t=15
```

```notes
10 = "In production, add jitter, as in the Citadel, so the workers don't all come back together."
```

```csharp name=retry.cs
Msg[] queue = [new("email-A", 3), new("otp-B", 0), new("otp-C", 0)];
Console.WriteLine("-- retries on the partition");
var t = 0;
foreach (var m in queue)
{
    t = Attempt(m, t).Time; // the partition waits
    Console.WriteLine($"{m.Id} leaves at t={t}");
}
Console.WriteLine("-- retry topics");
foreach (var m in queue) // each in its own
{
    Console.WriteLine($"{m.Id} leaves at t={Attempt(m).Time}");
}
var (sent, end) = Attempt(new("email-D", 9));
var fate = sent ? "sent" : "DLT";
Console.WriteLine($"email-D exhausts: {fate} at t={end}");

// up to 5 attempts; waits 1, 2, 4 and 8 s
static (bool Sent, int Time) Attempt(Msg m, int time = 0)
{
    for (var i = 0; i < 5; i++)
    {
        if (i >= m.Failures)
        {
            return (true, time);
        }
        if (i < 4)
        {
            time += 1 << i;
        }
    }
    return (false, time);
}

record Msg(string Id, int Failures);
```

```output
-- retries on the partition
email-A leaves at t=7
otp-B leaves at t=7
otp-C leaves at t=7
-- retry topics
email-A leaves at t=7
otp-B leaves at t=0
otp-C leaves at t=0
email-D exhausts: DLT at t=15
```

```notes
23 = "The simulated send works once `i` reaches `Failures`; before that it fails as a real `HttpClient` send would, with a `StatusCode` in the exception (`NotFound` 404, `Gone` 410)."
29 = "In production, add jitter, as in the Citadel, so the workers don't all come back together."
```

```php name=retry.php
<?php

declare(strict_types=1);

final readonly class Msg
{
    public function __construct(public string $id, public int $failures) {}
}

// up to 5 attempts; waits 1, 2, 4 and 8 s
/** @return array{bool, int} */
function attempt(Msg $m, int $t = 0): array
{
    for ($i = 0; $i < 5; $i++) {
        if ($i >= $m->failures) {
            return [true, $t];
        }
        if ($i < 4) {
            $t += 1 << $i;
        }
    }
    return [false, $t];
}

$queue = [new Msg('email-A', 3), new Msg('otp-B', 0), new Msg('otp-C', 0)];

echo "-- retries on the partition\n";
$t = 0;
foreach ($queue as $m) {
    [, $t] = attempt($m, $t); // the partition waits
    echo "{$m->id} leaves at t=$t\n";
}
echo "-- retry topics\n";
foreach ($queue as $m) { // each in its own
    echo "{$m->id} leaves at t=", attempt($m)[1], "\n";
}
[$sent, $t] = attempt(new Msg('email-D', 9));
$outcome = $sent ? 'sent' : 'DLT';
echo "email-D exhausts: $outcome at t=$t\n";
```

```output
-- retries on the partition
email-A leaves at t=7
otp-B leaves at t=7
otp-C leaves at t=7
-- retry topics
email-A leaves at t=7
otp-B leaves at t=0
otp-C leaves at t=0
email-D exhausts: DLT at t=15
```

```notes
19 = "In production, add jitter, as in the Citadel, so the workers don't all come back together."
```

```panel
kind = "text"
track = "java"
title = "In Spring Kafka"
lines = [
  "`@RetryableTopic(attempts = \"5\", backoff = @Backoff(delay = 1000, multiplier = 2, maxDelay = 60000, random = true))`",
  "Exhausted: the topic with the `-dlt` suffix.",
]
```

## incidente-particao.log

{{quiz:c3-incident-1}}

## ideia.md

```md
# DLQ, dead token, provider down
- When attempts run out, the message goes to the **DLQ** (Dead Letter Queue): it gets out of the way without being lost.
- Reprocessing the DLQ is not blind: discard what lost its meaning, like an OTP from an hour ago.
- A permanent error deletes the token. A transient error retries and never deletes.
- Provider down: the circuit breaker stops insisting and the OTP is diverted to a second provider.
```

```panel
kind = "table"
title = "What the provider answers"
caption = "On logout, delete the device's row."
header = ["Response", "Means", "Action"]
rows = [
  ["FCM 404 UNREGISTERED", "the registration no longer exists", "delete the token"],
  ["FCM 400 INVALID_ARGUMENT", "invalid token or payload", "delete only if the payload is right"],
  ["APNs 410", "the token is no longer valid", "delete the token"],
  ["429 or 5xx", "quota or instability", "retry with backoff"],
]
```

# Going deeper: the 10-million campaign

- The campaign is a record and a paginated job, with a checkpoint per page and a unique key that turns the replay into a no-op.
- A scarce quota is split by priority, not by arrival order. A product rule also creates a peak.
- I alert on the transactional lag in seconds, and every campaign has a kill switch.

## Campaign.java

```java
import java.util.*;

public class Campaign {
    static final int TOTAL = 100, PAGE = 10;
    static Set<String> uniques = new HashSet<>();
    static int duplicates;

    // unique key: campaign + user + channel
    static void publish(int user) {
        if (!uniques.add("c7:" + user + ":push"))
            duplicates++; // becomes a no-op
    }

    // runs pages from start; crashes at user "crash"
    static int run(int start, int crash) {
        int checkpoint = start;
        for (int p = start; p < TOTAL; p += PAGE) {
            for (int u = p; u < p + PAGE; u++) {
                if (u == crash) return checkpoint;
                publish(u);
            }
            checkpoint = p + PAGE; // after each page
        }
        return checkpoint;
    }

    static void scenario(String name, boolean fromZero) {
        uniques.clear();
        duplicates = 0;
        int cp = run(0, 65);
        run(fromZero ? 0 : cp, -1);
        int n = uniques.size();
        System.out.println(name + ": duplicates="
            + duplicates + " received=" + n
            + " skipped=" + (TOTAL - n));
    }

    public static void main(String[] args) {
        scenario("from checkpoint", false);
        scenario("from zero", true);
    }
}
```

```output
from checkpoint: duplicates=5 received=100 skipped=0
from zero: duplicates=65 received=100 skipped=0
```

```notes
10 = "In real life it's a uniqueness constraint in the database. Without it, each duplicate would be a duplicate push."
22 = "In the same transaction as the deliveries, or right after publishing."
```

```python name=campaign.py
TOTAL = 100
PAGE = 10


class Blast:
    def __init__(self) -> None:
        self.uniques: set[str] = set()
        self.duplicates = 0

    # unique key: campaign + user + channel
    def publish(self, user: int) -> None:
        key = f"c7:{user}:push"
        if key in self.uniques:
            self.duplicates += 1  # becomes a no-op
        self.uniques.add(key)

    # runs pages from start; crashes at user "crash"
    def run(self, start: int, crash: int = -1) -> int:
        checkpoint = start
        for p in range(start, TOTAL, PAGE):
            for u in range(p, p + PAGE):
                if u == crash:
                    return checkpoint
                self.publish(u)
            checkpoint = p + PAGE  # after each page
        return checkpoint


def scenario(name: str, from_zero: bool) -> None:
    blast = Blast()
    cp = blast.run(0, crash=65)
    blast.run(0 if from_zero else cp)
    n = len(blast.uniques)
    print(f"{name}: duplicates={blast.duplicates} "
          f"received={n} skipped={TOTAL - n}")


scenario("from checkpoint", from_zero=False)
scenario("from zero", from_zero=True)
```

```output
from checkpoint: duplicates=5 received=100 skipped=0
from zero: duplicates=65 received=100 skipped=0
```

```notes
13 = "In real life it's a uniqueness constraint in the database. Without it, each duplicate would be a duplicate push."
25 = "In the same transaction as the deliveries, or right after publishing."
```

```kotlin name=campaign.kt
const val TOTAL = 100
const val PAGE = 10

class Blast {
    val uniques = mutableSetOf<String>()
    var duplicates = 0

    // unique key: campaign + user + channel
    fun publish(user: Int) {
        if (!uniques.add("c7:$user:push"))
            duplicates++ // becomes a no-op
    }

    // runs pages from start; crashes at user "crash"
    fun run(start: Int, crash: Int = -1): Int {
        var checkpoint = start
        for (p in start until TOTAL step PAGE) {
            for (u in p until p + PAGE) {
                if (u == crash) return checkpoint
                publish(u)
            }
            checkpoint = p + PAGE // after each page
        }
        return checkpoint
    }
}

fun scenario(name: String, fromZero: Boolean) {
    val d = Blast()
    val cp = d.run(0, crash = 65)
    d.run(if (fromZero) 0 else cp)
    val n = d.uniques.size
    println("$name: duplicates=${d.duplicates} " +
        "received=$n skipped=${TOTAL - n}")
}

fun main() {
    scenario("from checkpoint", fromZero = false)
    scenario("from zero", fromZero = true)
}
```

```output
from checkpoint: duplicates=5 received=100 skipped=0
from zero: duplicates=65 received=100 skipped=0
```

```notes
10 = "In real life it's a uniqueness constraint in the database. Without it, each duplicate would be a duplicate push."
22 = "In the same transaction as the deliveries, or right after publishing."
```

```go name=campaign.go
package main

import "fmt"

const (
	total = 100
	page  = 10
)

var (
	uniques    = map[string]bool{}
	duplicates int
)

// unique key: campaign + user + channel
func publish(user int) {
	key := fmt.Sprintf("c7:%d:push", user)
	if uniques[key] {
		duplicates++ // becomes a no-op
	}
	uniques[key] = true
}

// runs pages from start; crashes at user "crash"
func run(start, crash int) int {
	checkpoint := start
	for p := start; p < total; p += page {
		for u := p; u < p+page; u++ {
			if u == crash {
				return checkpoint
			}
			publish(u)
		}
		checkpoint = p + page // after each page
	}
	return checkpoint
}

func scenario(name string, fromZero bool) {
	clear(uniques)
	duplicates = 0
	cp := run(0, 65)
	if fromZero {
		cp = 0
	}
	run(cp, -1)
	n := len(uniques)
	fmt.Printf("%s: duplicates=%d received=%d skipped=%d\n",
		name, duplicates, n, total-n)
}

func main() {
	scenario("from checkpoint", false)
	scenario("from zero", true)
}
```

```output
from checkpoint: duplicates=5 received=100 skipped=0
from zero: duplicates=65 received=100 skipped=0
```

```notes
18 = "In real life it's a uniqueness constraint in the database. Without it, each duplicate would be a duplicate push."
34 = "In the same transaction as the deliveries, or right after publishing."
```

```typescript name=campaign.ts
const TOTAL = 100;
const PAGE = 10;

function blast() {
  const uniques = new Set<string>();
  let duplicates = 0;

  // unique key: campaign + user + channel
  function publish(user: number) {
    const key = `c7:${user}:push`;
    if (uniques.has(key)) duplicates++; // becomes a no-op
    uniques.add(key);
  }

  // runs pages from start; crashes at user "crash"
  function run(start: number, crash = -1) {
    let checkpoint = start;
    for (let p = start; p < TOTAL; p += PAGE) {
      for (let u = p; u < p + PAGE; u++) {
        if (u === crash) return checkpoint;
        publish(u);
      }
      checkpoint = p + PAGE; // after each page
    }
    return checkpoint;
  }

  return { run, totals: () => ({ duplicates, received: uniques.size }) };
}

function scenario(name: string, fromZero: boolean) {
  const { run, totals } = blast();
  const checkpoint = run(0, 65);
  run(fromZero ? 0 : checkpoint);
  const { duplicates, received } = totals();
  console.log(`${name}: duplicates=${duplicates} received=${received} ` +
    `skipped=${TOTAL - received}`);
}

scenario("from checkpoint", false);
scenario("from zero", true);
```

```output
from checkpoint: duplicates=5 received=100 skipped=0
from zero: duplicates=65 received=100 skipped=0
```

```notes
11 = "In real life it's a uniqueness constraint in the database. Without it, each duplicate would be a duplicate push."
23 = "In the same transaction as the deliveries, or right after publishing."
```

```ruby name=campaign.rb
TOTAL = 100
PAGE = 10

class Campaign
  attr_reader :duplicates, :uniques

  def initialize
    @uniques = Set.new
    @duplicates = 0
  end

  # unique key: campaign + user + channel
  def publish(user)
    return if uniques.add?("c7:#{user}:push")

    @duplicates += 1 # becomes a no-op
  end

  # runs pages from start; crashes at user "crash"
  def run(start, crash: nil)
    checkpoint = start
    start.step(TOTAL - 1, PAGE) do |page|
      (page...(page + PAGE)).each do |user|
        return checkpoint if user == crash

        publish(user)
      end
      checkpoint = page + PAGE # after each page
    end
    checkpoint
  end
end

def scenario(name, from_zero:)
  campaign = Campaign.new
  checkpoint = campaign.run(0, crash: 65)
  campaign.run(from_zero ? 0 : checkpoint)
  n = campaign.uniques.size
  puts "#{name}: duplicates=#{campaign.duplicates} " \
       "received=#{n} skipped=#{TOTAL - n}"
end

scenario("from checkpoint", from_zero: false)
scenario("from zero", from_zero: true)
```

```output
from checkpoint: duplicates=5 received=100 skipped=0
from zero: duplicates=65 received=100 skipped=0
```

```notes
14 = "In real life it's a uniqueness constraint in the database. Without it, each duplicate would be a duplicate push."
28 = "In the same transaction as the deliveries, or right after publishing."
```

```csharp name=campaign.cs
Scenario("from checkpoint", fromZero: false);
Scenario("from zero", fromZero: true);

static void Scenario(string name, bool fromZero)
{
    var campaign = new Campaign();
    var checkpoint = campaign.Run(0, crashAt: 65);
    campaign.Run(fromZero ? 0 : checkpoint);
    var n = campaign.Received;
    Console.WriteLine($"{name}: duplicates={campaign.Duplicates} "
        + $"received={n} skipped={Campaign.Total - n}");
}

sealed class Campaign
{
    public const int Total = 100;
    private const int Page = 10;

    private readonly HashSet<string> _uniques = [];

    public int Duplicates { get; private set; }
    public int Received => _uniques.Count;

    // unique key: campaign + user + channel
    private void Publish(int user)
    {
        if (!_uniques.Add($"c7:{user}:push"))
        {
            Duplicates++; // becomes a no-op
        }
    }

    // runs pages from start; crashes at user "crashAt"
    public int Run(int start, int crashAt = -1)
    {
        var checkpoint = start;
        for (var p = start; p < Total; p += Page)
        {
            for (var u = p; u < p + Page; u++)
            {
                if (u == crashAt)
                {
                    return checkpoint;
                }
                Publish(u);
            }
            checkpoint = p + Page; // after each page
        }
        return checkpoint;
    }
}
```

```output
from checkpoint: duplicates=5 received=100 skipped=0
from zero: duplicates=65 received=100 skipped=0
```

```notes
27 = "In real life it's a uniqueness constraint in the database. Without it, each duplicate would be a duplicate push."
47 = "In the same transaction as the deliveries, or right after publishing."
```

```php name=campaign.php
<?php

declare(strict_types=1);

const TOTAL = 100;
const PAGE = 10;

final class Campaign
{
    /** @var array<string, true> */
    private array $uniques = [];
    private int $duplicates = 0;

    // unique key: campaign + user + channel
    private function publish(int $user): void
    {
        $key = "c7:$user:push";
        if (isset($this->uniques[$key])) {
            $this->duplicates++; // becomes a no-op
        }
        $this->uniques[$key] = true;
    }

    // runs pages from start; crashes at user "crashAt"
    public function run(int $start, int $crashAt = -1): int
    {
        $checkpoint = $start;
        for ($p = $start; $p < TOTAL; $p += PAGE) {
            for ($u = $p; $u < $p + PAGE; $u++) {
                if ($u === $crashAt) {
                    return $checkpoint;
                }
                $this->publish($u);
            }
            $checkpoint = $p + PAGE; // after each page
        }
        return $checkpoint;
    }

    public function duplicates(): int
    {
        return $this->duplicates;
    }

    public function received(): int
    {
        return count($this->uniques);
    }
}

function scenario(string $name, bool $fromZero): void
{
    $campaign = new Campaign();
    $checkpoint = $campaign->run(0, crashAt: 65);
    $campaign->run($fromZero ? 0 : $checkpoint);
    $n = $campaign->received();
    echo "$name: duplicates=", $campaign->duplicates(),
        " received=$n skipped=", TOTAL - $n, "\n";
}

scenario('from checkpoint', fromZero: false);
scenario('from zero', fromZero: true);
```

```output
from checkpoint: duplicates=5 received=100 skipped=0
from zero: duplicates=65 received=100 skipped=0
```

```notes
18 = "In real life it's a uniqueness constraint in the database. Without it, each duplicate would be a duplicate push."
35 = "In the same transaction as the deliveries, or right after publishing."
```

## incidente-8h.log

{{quiz:c4-incident-1}}

## ideia.md

```md
# Quota, kill switch, alert
- A quota of 200/s against a demand of 500: a bucket reserved for the OTP. Marketing consumes what's left. Push first, SMS as backup.
- **Kill switch**: a pause flag between pages, and the workers discard the paused campaign.
- Time to drain = lag ÷ consumption rate.
- I alert on the transactional lag in seconds, not in number of messages.
- **FCM** (Firebase Cloud Messaging) topic: devices subscribe and one call makes FCM itself deliver to everyone, without going through my service. It suits a true broadcast.
```

```notes
2 = "It's the rate limiter's token bucket, without re-explaining the algorithm."
5 = "SLI (Service Level Indicator): event until the provider's acceptance. SLO (Service Level Objective): p99 under 5 s."
```

```panel
kind = "table"
title = "What to watch"
header = ["Signal", "Why"]
rows = [
  ["transactional lag, in seconds", "does the code arrive on time?"],
  ["errors per code", "is it the provider or us?"],
  ["DLQ growth", "a failure that doesn't resolve itself"],
  ["opt-out after the campaign", "did the audience like it?"],
]
```
