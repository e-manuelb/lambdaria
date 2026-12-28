+++
title = "Payments system"
npc = "Structural Engineer Graciete Viga"
hello = [
  "Hard hat on. This building is the money one.",
  "The load here is small. What brings it down is a badly supported beam at the PSP.",
]
after = "Worked out the PSP quota? Then you can go up to the slab."

[techniques.psp-outside-transaction]
name = "PSP outside the transaction"
desc = "Lock the key in a short transaction, call the PSP with no transaction open and write the result in another: with a slow PSP, the pool doesn't run dry."

[techniques.psp-quota-for-auth]
name = "PSP quota only for authorization"
desc = "At peak, the PSP quota is kept for authorization, which has a customer on the screen; payouts, reversals and lookups leave the request and run at the average pace."

[techniques.webhook-inbox]
name = "Webhook: write and reply"
desc = "The endpoint verifies, writes the event to the inbox and replies 2xx right away; workers process at their own pace."
+++

# Correctness before throughput

- Ten million a day is ~580 payments/s at peak: the challenge is never charging twice, not throughput.
- The ceiling comes from outside: the PSP quota is per account and doesn't grow with more machines.
- Only authorization stays synchronous; payouts, reversals and status lookups go through a queue.

## ideia.md

```md
# Payments: the problem is correctness
- 10 million a day is ~116/s. At a 5x peak, ~580/s. Postgres can take it.
- A payment in 3 s is acceptable. A duplicate charge or a lost record is not.
- The ceiling comes from outside: the **PSP** (Payment Service Provider) quota is per account.
- The PSP stores the card and gives you a token. That takes you out of most of **PCI DSS** (Payment Card Industry Data Security Standard).
- The **API** (Application Programming Interface) saturates first: 200 threads ÷ 0.5 s = 400/s per instance.
```

```notes
2 = "That is 30 million ledger entries a day, kept for years by tax requirement."
6 = "It's Little's law from the Plant: threads ÷ wait time."
```

```typescript name=ideia.md
# Payments: the problem is correctness
- 10 million a day is ~116/s. At a 5x peak, ~580/s. Postgres can take it.
- A payment in 3 s is acceptable. A duplicate charge or a lost record is not.
- The ceiling comes from outside: the **PSP** (Payment Service Provider) quota is per account.
- The PSP stores the card and gives you a token. That takes you out of most of **PCI DSS** (Payment Card Industry Data Security Standard).
- The **API** (Application Programming Interface) saturates first: 200 connections to the PSP ÷ 0.5 s = 400/s per instance.
```

```notes
2 = "That is 30 million ledger entries a day, kept for years by tax requirement."
6 = "It's Little's law from the Plant: calls in flight ÷ wait time. Node has no thread per request: here the ceiling is the connections."
```

```go name=ideia.md
# Payments: the problem is correctness
- 10 million a day is ~116/s. At a 5x peak, ~580/s. Postgres can take it.
- A payment in 3 s is acceptable. A duplicate charge or a lost record is not.
- The ceiling comes from outside: the **PSP** (Payment Service Provider) quota is per account.
- The PSP stores the card and gives you a token. That takes you out of most of **PCI DSS** (Payment Card Industry Data Security Standard).
- The **API** (Application Programming Interface) saturates first: 200 calls to the PSP in flight ÷ 0.5 s = 400/s per instance.
```

```notes
2 = "That is 30 million ledger entries a day, kept for years by tax requirement."
6 = "It's Little's law from the Plant: calls in flight ÷ wait time. In Go, `Transport.MaxConnsPerHost` can cap the connections to the PSP."
```

```ruby name=ideia.md
# Payments: the problem is correctness
- 10 million a day is ~116/s. At a 5x peak, ~580/s. Postgres can take it.
- A payment in 3 s is acceptable. A duplicate charge or a lost record is not.
- The ceiling comes from outside: the **PSP** (Payment Service Provider) quota is per account.
- The PSP stores the card and gives you a token. That takes you out of most of **PCI DSS** (Payment Card Industry Data Security Standard).
- The **API** (Application Programming Interface) saturates first: 200 Puma threads ÷ 0.5 s = 400/s per instance.
```

```notes
2 = "That is 30 million ledger entries a day, kept for years by tax requirement."
6 = "Little's law from the Plant: threads ÷ wait time. In Puma, that's processes × threads: waiting on the PSP, a thread releases the GVL but stays busy."
```

```csharp name=ideia.md
# Payments: the problem is correctness
- 10 million a day is ~116/s. At a 5x peak, ~580/s. Postgres can take it.
- A payment in 3 s is acceptable. A duplicate charge or a lost record is not.
- The ceiling comes from outside: the **PSP** (Payment Service Provider) quota is per account.
- The PSP stores the card and gives you a token. That takes you out of most of **PCI DSS** (Payment Card Industry Data Security Standard).
- The **API** (Application Programming Interface) saturates first: 200 calls to the PSP in flight ÷ 0.5 s = 400/s per instance.
```

```notes
2 = "That is 30 million ledger entries a day, kept for years by tax requirement."
6 = "It's Little's law from the Plant: calls in flight ÷ wait time. `await` holds no thread, and `HttpClient` only caps connections per server with `MaxConnectionsPerServer`."
```

```panel
kind = "table"
title = "Must have x can give up"
header = ["Must have", "Can give up"]
rows = [
  ["Never charge twice", "Seconds of latency"],
  ["Never lose a record", "Instant reply on payouts and reversals"],
  ["Full audit trail", "Throughput: it's small"],
]
```

## PspCapacity.java

```java
public class PspCapacity {
    // assumptions from the page (illustrative)
    static final double THREADS = 200;
    static final double WAIT = 0.5; // s at the PSP
    static final double QUOTA = 1_000; // req/s
    static final double OTHERS = 0.5; // per pay.
    static final double PEAK = 5;

    static void p(String name, double v) {
        System.out.printf("%-28s %4.0f pay/s%n", name, v);
    }

    public static void main(String[] args) {
        double average = 10_000_000 / 86_400.0;
        double peak = average * PEAK;
        p("average", average);
        p("peak", peak);
        // Little's law: threads / wait
        p("API, per instance", THREADS / WAIT);
        // computed: quota / PSP calls
        // per payment at peak
        double sync = QUOTA / (1 + OTHERS);
        double queue = QUOTA / (1 + OTHERS / PEAK);
        p("PSP ceiling, all synchronous", sync);
        p("PSP ceiling, rest on queue", queue);
        // 8 writes per payment, 10 thousand/s
        p("database", 10_000 / 8.0);
        System.out.printf("headroom over peak: "
            + "sync %d%%, with queue %d%%%n",
            Math.round((sync / peak - 1) * 100),
            Math.round((queue / peak - 1) * 100));
    }
}
```

```output
average                       116 pay/s
peak                          579 pay/s
API, per instance             400 pay/s
PSP ceiling, all synchronous  667 pay/s
PSP ceiling, rest on queue    909 pay/s
database                     1250 pay/s
headroom over peak: sync 15%, with queue 57%
```

```notes
22 = "At peak, each payment spends 1 authorization + 0.5 other calls: 1,000 ÷ 1.5."
23 = "With a queue, the other calls move at the average pace: ~0.1 per payment at peak, 1,000 ÷ 1.1."
```

```python name=psp_capacity.py
# assumptions from the page (illustrative)
THREADS = 200
WAIT = 0.5  # s at the PSP
QUOTA = 1_000  # req/s
OTHERS = 0.5  # per pay.
PEAK = 5


def p(name: str, v: float) -> None:
    print(f"{name:<28} {v:4.0f} pay/s")


average = 10_000_000 / 86_400
peak = average * PEAK
p("average", average)
p("peak", peak)
# Little's law: threads / wait
p("API, per instance", THREADS / WAIT)
# computed: quota / PSP calls
# per payment at peak
sync = QUOTA / (1 + OTHERS)
queue = QUOTA / (1 + OTHERS / PEAK)
p("PSP ceiling, all synchronous", sync)
p("PSP ceiling, rest on queue", queue)
# 8 writes per payment, 10 thousand/s
p("database", 10_000 / 8)
print(f"headroom over peak: "
      f"sync {sync / peak - 1:.0%}, "
      f"with queue {queue / peak - 1:.0%}")
```

```output
average                       116 pay/s
peak                          579 pay/s
API, per instance             400 pay/s
PSP ceiling, all synchronous  667 pay/s
PSP ceiling, rest on queue    909 pay/s
database                     1250 pay/s
headroom over peak: sync 15%, with queue 57%
```

```notes
21 = "At peak, each payment spends 1 authorization + 0.5 other calls: 1,000 ÷ 1.5."
22 = "With a queue, the other calls move at the average pace: ~0.1 per payment at peak, 1,000 ÷ 1.1."
```

```typescript name=psp-capacity.ts
// assumptions from the page (illustrative)
const CONNECTIONS = 200; // to the PSP, per instance
const WAIT = 0.5; // s at the PSP
const QUOTA = 1_000; // req/s
const OTHERS = 0.5; // per pay.
const PEAK = 5;

const show = (name: string, v: number): void => {
  const value = v.toFixed(0).padStart(4);
  console.log(`${name.padEnd(28)} ${value} pay/s`);
};

const average = 10_000_000 / 86_400;
const peak = average * PEAK;
show("average", average);
show("peak", peak);
// Little's law: in flight / wait
show("API, per instance", CONNECTIONS / WAIT);
// computed: quota / PSP calls
// per payment at peak
const sync = QUOTA / (1 + OTHERS);
const queue = QUOTA / (1 + OTHERS / PEAK);
show("PSP ceiling, all synchronous", sync);
show("PSP ceiling, rest on queue", queue);
// 8 writes per payment, 10 thousand/s
show("database", 10_000 / 8);

const headroom = (ceiling: number): string =>
  `${Math.round((ceiling / peak - 1) * 100)}%`;
console.log(
  `headroom over peak: sync ${headroom(sync)}, ` +
    `with queue ${headroom(queue)}`,
);
```

```output
average                       116 pay/s
peak                          579 pay/s
API, per instance             400 pay/s
PSP ceiling, all synchronous  667 pay/s
PSP ceiling, rest on queue    909 pay/s
database                     1250 pay/s
headroom over peak: sync 15%, with queue 57%
```

```notes
21 = "At peak, each payment spends 1 authorization + 0.5 other calls: 1,000 ÷ 1.5."
22 = "With a queue, the other calls move at the average pace: ~0.1 per payment at peak, 1,000 ÷ 1.1."
```

```kotlin name=pspCapacity.kt
import java.util.Locale
import kotlin.math.roundToInt

// assumptions from the page (illustrative)
const val THREADS = 200.0
const val WAIT = 0.5 // s at the PSP
const val QUOTA = 1_000.0 // req/s
const val OTHERS = 0.5 // per pay.
const val PEAK = 5

fun row(name: String, v: Double) =
    println("%-28s %4.0f pay/s".format(Locale.US, name, v))

fun main() {
    val average = 10_000_000 / 86_400.0
    val peak = average * PEAK
    row("average", average)
    row("peak", peak)
    // Little's law: threads / wait
    row("API, per instance", THREADS / WAIT)
    // quota / PSP calls per payment at peak
    val sync = QUOTA / (1 + OTHERS)
    val queue = QUOTA / (1 + OTHERS / PEAK)
    row("PSP ceiling, all synchronous", sync)
    row("PSP ceiling, rest on queue", queue)
    // 8 writes per payment, 10 thousand/s
    row("database", 10_000 / 8.0)
    fun headroom(ceiling: Double) =
        ((ceiling / peak - 1) * 100).roundToInt()
    println("headroom over peak: sync " +
        "${headroom(sync)}%, with queue ${headroom(queue)}%")
}
```

```output
average                       116 pay/s
peak                          579 pay/s
API, per instance             400 pay/s
PSP ceiling, all synchronous  667 pay/s
PSP ceiling, rest on queue    909 pay/s
database                     1250 pay/s
headroom over peak: sync 15%, with queue 57%
```

```notes
22 = "At peak, each payment spends 1 authorization + 0.5 other calls: 1,000 ÷ 1.5."
23 = "With a queue, the other calls move at the average pace: ~0.1 per payment at peak, 1,000 ÷ 1.1."
```

```go name=psp_capacity.go
package main

import "fmt"

// assumptions from the page (illustrative)
const (
	inFlight   = 200.0 // calls to the PSP
	wait       = 0.5   // s at the PSP
	quota      = 1_000.0
	others     = 0.5 // per pay.
	peakFactor = 5.0
)

func p(name string, v float64) {
	fmt.Printf("%-28s %4.0f pay/s\n", name, v)
}

func main() {
	average := 10_000_000 / 86_400.0
	peak := average * peakFactor
	p("average", average)
	p("peak", peak)
	// Little's law: in flight / wait
	p("API, per instance", inFlight/wait)
	// computed: quota / PSP calls
	// per payment at peak
	allSync := quota / (1 + others)
	queued := quota / (1 + others/peakFactor)
	p("PSP ceiling, all synchronous", allSync)
	p("PSP ceiling, rest on queue", queued)
	// 8 writes per payment, 10 thousand/s
	p("database", 10_000/8.0)
	fmt.Printf("headroom over peak: "+
		"sync %.0f%%, with queue %.0f%%\n",
		(allSync/peak-1)*100,
		(queued/peak-1)*100)
}
```

```output
average                       116 pay/s
peak                          579 pay/s
API, per instance             400 pay/s
PSP ceiling, all synchronous  667 pay/s
PSP ceiling, rest on queue    909 pay/s
database                     1250 pay/s
headroom over peak: sync 15%, with queue 57%
```

```notes
27 = "At peak, each payment spends 1 authorization + 0.5 other calls: 1,000 ÷ 1.5."
28 = "With a queue, the other calls move at the average pace: ~0.1 per payment at peak, 1,000 ÷ 1.1."
```

```ruby name=psp_capacity.rb
# assumptions from the page (illustrative)
THREADS = 200
WAIT = 0.5 # s at the PSP
QUOTA = 1_000 # req/s
OTHERS = 0.5 # per pay.
PEAK = 5

def report(name, rate)
  line = "%<name>-28s %<rate>4.0f pay/s"
  puts format(line, name:, rate:)
end

average = 10_000_000 / 86_400.0
peak = average * PEAK
report("average", average)
report("peak", peak)
# Little's law: threads / wait
report("API, per instance", THREADS / WAIT)
# computed: quota / PSP calls
# per payment at peak
sync = QUOTA / (1 + OTHERS)
queued = QUOTA / (1 + (OTHERS / PEAK))
report("PSP ceiling, all synchronous", sync)
report("PSP ceiling, rest on queue", queued)
# 8 writes per payment, 10 thousand/s
report("database", 10_000 / 8.0)
spare = ->(ceiling) { (((ceiling / peak) - 1) * 100).round }
puts "headroom over peak: " \
     "sync #{spare.call(sync)}%, " \
     "with queue #{spare.call(queued)}%"
```

```output
average                       116 pay/s
peak                          579 pay/s
API, per instance             400 pay/s
PSP ceiling, all synchronous  667 pay/s
PSP ceiling, rest on queue    909 pay/s
database                     1250 pay/s
headroom over peak: sync 15%, with queue 57%
```

```notes
21 = "At peak, each payment spends 1 authorization + 0.5 other calls: 1,000 ÷ 1.5."
22 = "With a queue, the other calls move at the average pace: ~0.1 per payment at peak, 1,000 ÷ 1.1."
```

```csharp name=psp_capacity.cs
// assumptions from the page (illustrative)
const double InFlight = 200; // calls to PSP
const double Wait = 0.5;    // s at the PSP
const double Quota = 1_000; // req/s
const double Others = 0.5;  // per payment
const double Peak = 5;

void P(string name, double v) =>
    Console.WriteLine($"{name,-28} {v,4:F0} pay/s");

var average = 10_000_000 / 86_400.0;
var peak = average * Peak;
P("average", average);
P("peak", peak);
// Little's law: calls in flight / wait
P("API, per instance", InFlight / Wait);
// computed: quota / PSP calls
// per payment at peak
var sync = Quota / (1 + Others);
var queued = Quota / (1 + Others / Peak);
P("PSP ceiling, all sync", sync);
P("PSP ceiling, rest queued", queued);
// 8 writes per payment, 10 thousand/s
P("database", 10_000 / 8.0);
var slackSync = Math.Round((sync / peak - 1) * 100);
var slackQueue = Math.Round((queued / peak - 1) * 100);
Console.WriteLine($"headroom over peak: sync {slackSync}%, "
    + $"with queue {slackQueue}%");
```

```output
average                       116 pay/s
peak                          579 pay/s
API, per instance             400 pay/s
PSP ceiling, all sync         667 pay/s
PSP ceiling, rest queued      909 pay/s
database                     1250 pay/s
headroom over peak: sync 15%, with queue 57%
```

```notes
19 = "At peak, each payment spends 1 authorization + 0.5 other calls: 1,000 ÷ 1.5."
20 = "With a queue, the other calls move at the average pace: ~0.1 per payment at peak, 1,000 ÷ 1.1."
```

```panel
kind = "bars"
title = "What limits, in payments/s"
caption = "All synchronous leaves only 15% headroom over peak. With a queue, 57%."
unit = "pay/s"
items = [
  { label = "average", value = 116.0, color = "ok", text = "116" },
  { label = "peak", value = 579.0, color = "acento", text = "579" },
  { label = "sync ceiling", value = 667.0, color = "erro", text = "667" },
  { label = "queue ceiling", value = 909.0, color = "tipo", text = "909" },
]
```

## incidente-blackfriday.log

{{quiz:c1-incident-1}}

# The key crosses the boundary

- One key per payment intent, locked by the INSERT on the primary key (merchant_id, key), never by a SELECT first.
- A completed repeat returns the stored response, one in progress gets 409, a different body gets 422.
- The service sends the PSP another key, a stable one: the internal payment id.

## ideia.md

```md
# The key crosses the boundary
- Repeats come from three places: the client after a timeout, the double click and **the service itself** calling the PSP.
- One key per payment **intent**, not per tap. It's scoped per merchant: primary key `(merchant_id, key)`.
- The lock is the `INSERT` under the primary key. Never a `SELECT` first.
- The PSP gets another key: the `paymentId`, created in the same transaction that locks the client's key.
```

```notes
5 = "The client's key expires in ~24 h and may come back. The payment id is yours and never changes."
```

```panel
kind = "table"
title = "The outcomes of a repeat"
header = ["Arrived", "Response"]
rows = [
  ["same key and body, completed", "`201` with the stored response"],
  ["same key, still in progress", "`409 Conflict`"],
  ["same key, different body", "`422`"],
  ["card declined", "`402`, stored with the key"],
  ["timeout at the PSP", "`202 PENDING`"],
]
```

## incidente-retry.log

{{quiz:c2-incident-1}}

## KeyAtPsp.java

```java
import java.util.*;

public class KeyAtPsp {
    static final Map<String, String> psp =
        new HashMap<>();
    static int charges;

    // PSP that honors the key: repeated, returns the charge
    static String charge(String key) {
        if (key == null) return "ch_" + ++charges;
        return psp.computeIfAbsent(key,
            k -> "ch_" + ++charges);
    }

    static void scenario(String name, String key) {
        charges = 0;
        psp.clear();
        charge(key);                // timeout
        String retry = charge(key); // service retries
        System.out.println(name + ": charges "
            + charges + ", retry " + retry);
    }

    record Key(String body, boolean ready) {}
    static final Map<String, Key> keys =
        new HashMap<>();

    static String receive(String k, String body) {
        var before = keys.putIfAbsent(k,
            new Key(body, false));
        if (before == null) return "charge";
        if (!before.body().equals(body)) return "422";
        return before.ready() ? "201 stored" : "409";
    }

    public static void main(String[] a) {
        scenario("no key", null);
        scenario("with paymentId", "pay_81");
        System.out.println(receive("k1", "100"));
        System.out.println(receive("k1", "100"));
        keys.put("k1", new Key("100", true));
        System.out.println(receive("k1", "100"));
        System.out.println(receive("k1", "999"));
    }
}
```

```output
no key: charges 2, retry ch_2
with paymentId: charges 1, retry ch_1
charge
409
201 stored
422
```

```notes
29 = "In the database, it's `INSERT ... ON CONFLICT DO NOTHING`: zero rows inserted means it lost the race."
32 = "The different body is checked before the state: the same key with another request is a client error."
```

```python name=key_at_psp.py
from typing import NamedTuple

psp: dict[str, str] = {}
charges = 0


def new_charge() -> str:
    global charges
    charges += 1
    return f"ch_{charges}"


# PSP that honors the key: repeated, returns the charge
def charge(key: str | None) -> str:
    if key is None:
        return new_charge()
    if key not in psp:
        psp[key] = new_charge()
    return psp[key]


def scenario(name: str, key: str | None) -> None:
    global charges
    charges = 0
    psp.clear()
    charge(key)  # timeout
    retry = charge(key)  # service retries
    print(f"{name}: charges {charges}, retry {retry}")


class Key(NamedTuple):
    body: str
    ready: bool


keys: dict[str, Key] = {}


def receive(k: str, body: str) -> str:
    new = Key(body, False)
    before = keys.setdefault(k, new)
    if before is new:
        return "charge"
    if before.body != body:
        return "422"
    return "201 stored" if before.ready else "409"


scenario("no key", None)
scenario("with paymentId", "pay_81")
print(receive("k1", "100"))
print(receive("k1", "100"))
keys["k1"] = Key("100", True)
print(receive("k1", "100"))
print(receive("k1", "999"))
```

```output
no key: charges 2, retry ch_2
with paymentId: charges 1, retry ch_1
charge
409
201 stored
422
```

```notes
41 = "In the database, it's `INSERT ... ON CONFLICT DO NOTHING`: zero rows inserted means it lost the race."
44 = "The different body is checked before the state: the same key with another request is a client error."
```

```typescript name=key-at-psp.ts
const psp = new Map<string, string>();
let charges = 0;
const newCharge = (): string => `ch_${++charges}`;

// PSP that honors the key: repeated, returns the charge
function charge(key?: string): string {
  if (key === undefined) return newCharge();
  return psp.getOrInsertComputed(key, newCharge);
}

function scenario(name: string, key?: string): void {
  charges = 0;
  psp.clear();
  charge(key); // timeout
  const retry = charge(key); // service retries
  console.log(
    `${name}: charges ${charges}, retry ${retry}`,
  );
}

type Key = { body: string; ready: boolean };
const keys = new Map<string, Key>();

function receive(k: string, body: string): string {
  const before = keys.get(k);
  if (!before) {
    keys.set(k, { body, ready: false });
    return "charge";
  }
  if (before.body !== body) return "422";
  return before.ready ? "201 stored" : "409";
}

scenario("no key");
scenario("with paymentId", "pay_81");
console.log(receive("k1", "100"));
console.log(receive("k1", "100"));
keys.set("k1", { body: "100", ready: true });
console.log(receive("k1", "100"));
console.log(receive("k1", "999"));
```

```output
no key: charges 2, retry ch_2
with paymentId: charges 1, retry ch_1
charge
409
201 stored
422
```

```notes
25 = "No `await` between `get` and `set`: nothing runs in between in this process. In the database, it's `INSERT ... ON CONFLICT DO NOTHING`."
30 = "The different body is checked before the state: the same key with another request is a client error."
```

```kotlin name=keyAtPsp.kt
val psp = mutableMapOf<String, String>()
var charges = 0

fun newCharge() = "ch_${++charges}"

// PSP that honors the key: repeated, returns the charge
fun charge(key: String?): String =
    if (key == null) newCharge()
    else psp.getOrPut(key) { newCharge() }

fun scenario(name: String, key: String?) {
    charges = 0
    psp.clear()
    charge(key) // timeout
    val retry = charge(key) // service retries
    println("$name: charges $charges, retry $retry")
}

data class Key(val body: String, val ready: Boolean = false)

val keys = mutableMapOf<String, Key>()

fun receive(k: String, body: String): String {
    val before = keys.putIfAbsent(k, Key(body))
        ?: return "charge"
    return when {
        before.body != body -> "422"
        before.ready -> "201 stored"
        else -> "409"
    }
}

fun main() {
    scenario("no key", null)
    scenario("with paymentId", "pay_81")
    println(receive("k1", "100"))
    println(receive("k1", "100"))
    keys["k1"] = Key("100", ready = true)
    println(receive("k1", "100"))
    println(receive("k1", "999"))
}
```

```output
no key: charges 2, retry ch_2
with paymentId: charges 1, retry ch_1
charge
409
201 stored
422
```

```notes
24 = "In the database, it's `INSERT ... ON CONFLICT DO NOTHING`: zero rows inserted means it lost the race."
27 = "The different body is checked before the state: the same key with another request is a client error."
```

```go name=key_at_psp.go
package main

import (
	"fmt"
	"sync"
)

var (
	psp     = map[string]string{}
	charges int
)

func newCharge() string {
	charges++
	return fmt.Sprintf("ch_%d", charges)
}

// PSP that honors the key: repeated, returns the charge
func chargeOnce(key string) string {
	if key == "" {
		return newCharge()
	}
	if _, ok := psp[key]; !ok {
		psp[key] = newCharge()
	}
	return psp[key]
}

func scenario(name, key string) {
	charges = 0
	clear(psp)
	chargeOnce(key)          // timeout
	retry := chargeOnce(key) // service retries
	fmt.Printf("%s: charges %d, retry %s\n",
		name, charges, retry)
}

type record struct {
	payload string
	ready   bool
}

var (
	mu   sync.Mutex
	keys = map[string]record{}
)

func receive(k, payload string) string {
	mu.Lock()
	defer mu.Unlock()
	before, seen := keys[k]
	if !seen {
		keys[k] = record{payload: payload}
		return "charge"
	}
	if before.payload != payload {
		return "422"
	}
	if before.ready {
		return "201 stored"
	}
	return "409"
}

func main() {
	scenario("no key", "")
	scenario("with paymentId", "pay_81")
	fmt.Println(receive("k1", "100"))
	fmt.Println(receive("k1", "100"))
	keys["k1"] = record{"100", true}
	fmt.Println(receive("k1", "100"))
	fmt.Println(receive("k1", "999"))
}
```

```output
no key: charges 2, retry ch_2
with paymentId: charges 1, retry ch_1
charge
409
201 stored
422
```

```notes
51 = "The mutex makes lookup and write one step. In the database, `INSERT ... ON CONFLICT DO NOTHING` does that: the primary key picks the winner."
56 = "The different body is checked before the state: the same key with another request is a client error."
```

```ruby name=key_at_psp.rb
require "concurrent"

# PSP that honors the key: repeated, returns the charge
class Psp
  attr_reader :charges

  def initialize
    @by_key = Concurrent::Map.new
    @charges = 0
  end

  def charge(key)
    return new_charge if key.nil?

    @by_key.compute_if_absent(key) { new_charge }
  end

  private

  def new_charge = "ch_#{@charges += 1}"
end

def scenario(name, key)
  psp = Psp.new
  psp.charge(key) # timeout
  retried = psp.charge(key) # service retries
  puts "#{name}: charges #{psp.charges}, " \
       "retry #{retried}"
end

Key = Data.define(:body, :ready)
KEYS = Concurrent::Map.new

def receive(key, body)
  fresh = Key.new(body:, ready: false)
  before = KEYS.put_if_absent(key, fresh)
  return "charge" if before.nil?
  return "422" if before.body != body

  before.ready ? "201 stored" : "409"
end

scenario("no key", nil)
scenario("with payment_id", "pay_81")
puts receive("k1", "100")
puts receive("k1", "100")
KEYS["k1"] = Key.new(body: "100", ready: true)
puts receive("k1", "100")
puts receive("k1", "999")
```

```output
no key: charges 2, retry ch_2
with payment_id: charges 1, retry ch_1
charge
409
201 stored
422
```

```notes
36 = "`put_if_absent` returns nil to whoever inserted. In the database, it's `INSERT ... ON CONFLICT DO NOTHING`: zero rows means it lost the race."
38 = "The different body is checked before the state: the same key with another request is a client error."
```

```csharp name=key_at_psp.cs
using System.Collections.Concurrent;

var psp = new Dictionary<string, string>();
var charges = 0;

// PSP that honors the key: repeated, returns the charge
string Charge(string? key)
{
    if (key is null) return "ch_" + ++charges;
    if (!psp.TryGetValue(key, out var charge))
        psp[key] = charge = "ch_" + ++charges;
    return charge;
}

void Scenario(string name, string? key)
{
    charges = 0;
    psp.Clear();
    Charge(key);             // timeout
    var retry = Charge(key); // service repeats
    Console.WriteLine($"{name}: charges {charges}, "
        + $"retry {retry}");
}

var keys = new ConcurrentDictionary<string, Key>();

string Receive(string k, string body)
{
    if (keys.TryAdd(k, new Key(body, false)))
        return "charge";
    var before = keys[k];
    if (before.Body != body) return "422";
    return before.Done ? "201 stored" : "409";
}

Scenario("no key", null);
Scenario("with paymentId", "pay_81");
Console.WriteLine(Receive("k1", "100"));
Console.WriteLine(Receive("k1", "100"));
keys["k1"] = new Key("100", true);
Console.WriteLine(Receive("k1", "100"));
Console.WriteLine(Receive("k1", "999"));

record Key(string Body, bool Done);
```

```output
no key: charges 2, retry ch_2
with paymentId: charges 1, retry ch_1
charge
409
201 stored
422
```

```notes
29 = "`TryAdd` returns false to whoever arrived second. In the database, the primary key does it: with EF Core, `SaveChangesAsync` then throws `DbUpdateException`."
32 = "The different body is checked before the state: the same key with another request is a client error."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Three steps, and the timeout that says nothing

- A short transaction locks the key, the PSP is called with no transaction, another short transaction writes payment, ledger, outbox and response.
- A decline is a result (402 stored); a failure before sending releases the key; anything else is unknown: PENDING and 202.
- A timeout never becomes FAILED by assumption, or the customer pays again.

## ideia.md

```md
# Three steps, and the PSP in the middle
1. Short transaction: lock the key and create the payment `CREATED`.
2. Call the PSP, with no transaction open.
3. Short transaction: write payment, ledger, outbox and response together.
The PSP's **HTTP** (Hypertext Transfer Protocol) client decides the outcome by the exception.
Inside the transaction, a slow PSP holds pool connections. And the rollback doesn't undo the charge.
```

```notes
2 = "The payment is born before the call: if the service dies, recovery finds the paymentId and knows which key to repeat."
```

```go name=ideia.md
# Three steps, and the PSP in the middle
1. Short transaction: lock the key and create the payment `CREATED`.
2. Call the PSP, with no transaction open.
3. Short transaction: write payment, ledger, outbox and response together.
The PSP's **HTTP** (Hypertext Transfer Protocol) client decides the outcome by the returned error.
Inside the transaction, a slow PSP holds pool connections. And the rollback doesn't undo the charge.
```

```notes
2 = "The payment is born before the call: if the service dies, recovery finds the paymentId and knows which key to repeat."
```

```csharp name=ideia.md
# Three steps, and the PSP in the middle
1. Short transaction: lock the key and create the payment `CREATED`.
2. Call the PSP, with no transaction open.
3. Short transaction: write payment, ledger, outbox and response together.
The PSP's **HTTP** (Hypertext Transfer Protocol) client decides the outcome by the exception: an answer slower than `HttpClient.Timeout` shows up as `TaskCanceledException`.
In EF Core, a transaction runs from `BeginTransactionAsync` to `CommitAsync` and keeps its pool connection: a slow PSP in between holds it. And the rollback doesn't undo the charge.
```

```notes
2 = "The payment is born before the call: if the service dies, recovery finds the paymentId and knows which key to repeat."
```

```panel
kind = "flow"
title = "Who holds the database connection"
steps = [
  "short tx",
  "PSP, no tx",
  "short tx",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## Outcome.java

```java
public class Outcome {
    sealed interface PspResult {}
    record Approved() implements PspResult {}
    record Declined() implements PspResult {}
    record NotSent() implements PspResult {}
    record Unknown() implements PspResult {}

    // payment status, HTTP, key state
    static String handle(PspResult r) {
        return switch (r) {
            case Approved a ->
                "CAPTURED 201 COMPLETED";
            case Declined x ->
                "FAILED 402 COMPLETED";
            case NotSent n ->
                "CANCELED error, key deleted";
            case Unknown d ->
                "PENDING 202 IN_PROGRESS";
        };
    }

    public static void main(String[] args) {
        var all = new PspResult[] {
            new Approved(), new Declined(),
            new NotSent(), new Unknown()};
        for (var r : all)
            System.out.printf("%-12s %s%n",
                r.getClass().getSimpleName(), handle(r));
    }
}
```

```output
Approved     CAPTURED 201 COMPLETED
Declined     FAILED 402 COMPLETED
NotSent      CANCELED error, key deleted
Unknown      PENDING 202 IN_PROGRESS
```

```notes
15 = "Nothing left: releasing the key lets the customer try again."
17 = "The PSP decides: retry with the same key, webhook or reconciliation."
```

```python name=outcome.py
class Approved: pass
class Declined: pass
class NotSent: pass
class Unknown: pass


PspResult = Approved | Declined | NotSent | Unknown


# payment status, HTTP, key state
def handle(r: PspResult) -> str:
    match r:
        case Approved():
            return "CAPTURED 201 COMPLETED"
        case Declined():
            return "FAILED 402 COMPLETED"
        case NotSent():
            return "CANCELED error, key deleted"
        case Unknown():
            return "PENDING 202 IN_PROGRESS"


for r in (Approved(), Declined(), NotSent(),
          Unknown()):
    print(f"{type(r).__name__:<12} {handle(r)}")
```

```output
Approved     CAPTURED 201 COMPLETED
Declined     FAILED 402 COMPLETED
NotSent      CANCELED error, key deleted
Unknown      PENDING 202 IN_PROGRESS
```

```notes
17 = "Nothing left: releasing the key lets the customer try again."
19 = "The PSP decides: retry with the same key, webhook or reconciliation."
```

```typescript name=outcome.ts
type PspResult =
  | { kind: "Approved" }
  | { kind: "Declined" }
  | { kind: "NotSent" }
  | { kind: "Unknown" };

// payment status, HTTP, key state
function handle(r: PspResult): string {
  switch (r.kind) {
    case "Approved":
      return "CAPTURED 201 COMPLETED";
    case "Declined":
      return "FAILED 402 COMPLETED";
    case "NotSent":
      return "CANCELED error, key deleted";
    case "Unknown":
      return "PENDING 202 IN_PROGRESS";
  }
}

const all: PspResult[] = [
  { kind: "Approved" },
  { kind: "Declined" },
  { kind: "NotSent" },
  { kind: "Unknown" },
];
for (const r of all) {
  console.log(`${r.kind.padEnd(12)} ${handle(r)}`);
}
```

```output
Approved     CAPTURED 201 COMPLETED
Declined     FAILED 402 COMPLETED
NotSent      CANCELED error, key deleted
Unknown      PENDING 202 IN_PROGRESS
```

```notes
15 = "Nothing left: releasing the key lets the customer try again."
17 = "The PSP decides: retry with the same key, webhook or reconciliation."
```

```kotlin name=outcome.kt
sealed interface PspResult
data object Approved : PspResult
data object Declined : PspResult
data object NotSent : PspResult
data object Unknown : PspResult

// payment status, HTTP, key state
fun handle(r: PspResult): String = when (r) {
    Approved -> "CAPTURED 201 COMPLETED"
    Declined -> "FAILED 402 COMPLETED"
    NotSent -> "CANCELED error, key deleted"
    Unknown -> "PENDING 202 IN_PROGRESS"
}

fun main() {
    val all = listOf(
        Approved, Declined, NotSent, Unknown)
    for (r in all)
        println("%-12s %s".format(r, handle(r)))
}
```

```output
Approved     CAPTURED 201 COMPLETED
Declined     FAILED 402 COMPLETED
NotSent      CANCELED error, key deleted
Unknown      PENDING 202 IN_PROGRESS
```

```notes
11 = "Nothing left: releasing the key lets the customer try again."
12 = "The PSP decides: retry with the same key, webhook or reconciliation."
```

```go name=outcome.go
package main

import "fmt"

type result string

const (
	approved result = "Approved"
	declined result = "Declined"
	notSent  result = "NotSent"
	unknown  result = "Unknown"
)

// payment status, HTTP, key state
func handle(r result) string {
	switch r {
	case approved:
		return "CAPTURED 201 COMPLETED"
	case declined:
		return "FAILED 402 COMPLETED"
	case notSent:
		return "CANCELED error, key deleted"
	default: // unknown, and anything new
		return "PENDING 202 IN_PROGRESS"
	}
}

func main() {
	all := []result{
		approved, declined, notSent, unknown}
	for _, r := range all {
		fmt.Printf("%-12s %s\n", r, handle(r))
	}
}
```

```output
Approved     CAPTURED 201 COMPLETED
Declined     FAILED 402 COMPLETED
NotSent      CANCELED error, key deleted
Unknown      PENDING 202 IN_PROGRESS
```

```notes
21 = "Nothing left: releasing the key lets the customer try again."
23 = "The PSP decides: retry with the same key, webhook or reconciliation."
```

```ruby name=outcome.rb
Approved = Data.define
Declined = Data.define
NotSent = Data.define
Unknown = Data.define

# payment status, HTTP, key state
def handle(result)
  case result
  in Approved then "CAPTURED 201 COMPLETED"
  in Declined then "FAILED 402 COMPLETED"
  in NotSent then "CANCELED error, key deleted"
  in Unknown then "PENDING 202 IN_PROGRESS"
  end
end

kinds = [Approved, Declined, NotSent, Unknown]
kinds.each do |kind|
  puts "#{kind.name.ljust(12)} #{handle(kind.new)}"
end
```

```output
Approved     CAPTURED 201 COMPLETED
Declined     FAILED 402 COMPLETED
NotSent      CANCELED error, key deleted
Unknown      PENDING 202 IN_PROGRESS
```

```notes
11 = "Nothing left: releasing the key lets the customer try again."
12 = "The PSP decides: retry with the same key, webhook or reconciliation."
```

```csharp name=outcome.cs
// payment status, HTTP, key state
string Handle(PspResult r) => r switch
{
    Approved => "CAPTURED 201 COMPLETED",
    Declined => "FAILED 402 COMPLETED",
    NotSent => "CANCELED error, key deleted",
    Unknown => "PENDING 202 IN_PROGRESS",
    _ => throw new InvalidOperationException(),
};

PspResult[] all =
    [new Approved(), new Declined(),
     new NotSent(), new Unknown()];
foreach (var r in all)
    Console.WriteLine(
        $"{r.GetType().Name,-12} {Handle(r)}");

abstract record PspResult;
record Approved : PspResult;
record Declined : PspResult;
record NotSent : PspResult;
record Unknown : PspResult;
```

```output
Approved     CAPTURED 201 COMPLETED
Declined     FAILED 402 COMPLETED
NotSent      CANCELED error, key deleted
Unknown      PENDING 202 IN_PROGRESS
```

```notes
6 = "Nothing left: releasing the key lets the customer try again."
7 = "The PSP decides: retry with the same key, webhook or reconciliation."
```

```panel
kind = "table"
title = "The exception tells the outcome"
caption = "It's the Harbor's table of exceptions by layer, now with money at stake."
header = ["HTTP client failure", "Outcome"]
rows = [
  ["couldn't connect", "not sent: release the key"],
  ["read timeout", "unknown: PENDING"],
  ["PSP 402 response", "declined: FAILED"],
]
```

## incidente-pool.log

{{quiz:c3-incident-1}}

# The truth arrives later

- If the service dies after the PSP charges and before the commit, a job resumes the stuck key by repeating the same call with the same key.
- Daily reconciliation is the last net: "charged at the PSP, missing from the ledger".
- The webhook is the final truth: the endpoint writes to the inbox and replies 2xx; every transition is conditional.

## ideia.md

```md
# The PSP doesn't take part in your transaction
- **2PC** (two-phase commit) with the PSP is a weak sign: it doesn't join your transaction.
- Net 1: a job that resumes stuck keys and repeats the **same** call with the **same** key.
- Net 2: daily reconciliation. The webhook confirms the rest through the inbox.
- Every transition is conditional: `UPDATE ... SET status = :new WHERE id = :id AND status = :expected`.
```

```notes
3 = "If the order should not go on, refund: void only exists before capture."
```

```panel
kind = "flow"
title = "How the truth arrives"
steps = [
  "PENDING / IN_PROGRESS",
  "recovery job",
  "webhook through the inbox",
  "reconciliation the next day",
]
```

## incidente-conciliacao.log

{{quiz:c4-incident-1}}

## Recovery.java

```java
import java.util.*;
import java.util.concurrent.atomic.*;

public class Recovery {
    static final Map<String, String> psp =
        new HashMap<>();
    static int charges = 3; // ch_1 to ch_3 exist
    static final AtomicReference<String> status =
        new AtomicReference<>("PENDING");

    static String charge(String key) {
        return psp.computeIfAbsent(key,
            k -> "ch_" + ++charges);
    }

    // UPDATE payment SET status = :new
    //   WHERE id = :id AND status = :expected
    static int transition(String expected, String next) {
        return status.compareAndSet(expected, next)
            ? 1 : 0;
    }

    public static void main(String[] a) {
        psp.put("pay_3", "ch_3"); // charged and crashed
        // job: same call, same key
        String ch = charge("pay_3");
        transition("PENDING", "CAPTURED");
        System.out.println("recovered: pay_3 -> " + ch
            + " (no new charge)");
        // late webhook: AUTHORIZED
        int rows = transition("PENDING", "AUTHORIZED");
        System.out.println("webhook AUTHORIZED: " + rows
            + " rows, status stays " + status.get());
    }
}
```

```output
recovered: pay_3 -> ch_3 (no new charge)
webhook AUTHORIZED: 0 rows, status stays CAPTURED
```

```notes
26 = "Returns ch_3, not ch_4: the PSP recognizes the key and hands back the charge already made."
31 = "Zero rows: the status is no longer PENDING. The late event is ignored and doesn't undo the CAPTURED."
```

```python name=recovery.py
psp: dict[str, str] = {}
charges = 3  # ch_1 to ch_3 exist
status = "PENDING"


def charge(key: str) -> str:
    global charges
    if key not in psp:
        charges += 1
        psp[key] = f"ch_{charges}"
    return psp[key]


# UPDATE payment SET status = :new
#   WHERE id = :id AND status = :expected
def transition(expected: str, new: str) -> int:
    global status
    if status != expected:
        return 0
    status = new
    return 1


psp["pay_3"] = "ch_3"  # charged and crashed
# job: same call, same key
ch = charge("pay_3")
transition("PENDING", "CAPTURED")
print(f"recovered: pay_3 -> {ch} (no new charge)")
# late webhook: AUTHORIZED
rows = transition("PENDING", "AUTHORIZED")
print(f"webhook AUTHORIZED: {rows} rows, "
      f"status stays {status}")
```

```output
recovered: pay_3 -> ch_3 (no new charge)
webhook AUTHORIZED: 0 rows, status stays CAPTURED
```

```notes
26 = "Returns ch_3, not ch_4: the PSP recognizes the key and hands back the charge already made."
30 = "Zero rows: the status is no longer PENDING. The late event is ignored and doesn't undo the CAPTURED."
```

```typescript name=recovery.ts
const psp = new Map<string, string>();
let charges = 3; // ch_1 to ch_3 exist

const charge = (key: string): string =>
  psp.getOrInsertComputed(key, () => `ch_${++charges}`);

type Status = "PENDING" | "AUTHORIZED" | "CAPTURED";
const payment: { status: Status } = { status: "PENDING" };

// UPDATE payment SET status = :new
//   WHERE id = :id AND status = :expected
function transition(expected: Status, next: Status): number {
  if (payment.status !== expected) return 0;
  payment.status = next;
  return 1;
}

psp.set("pay_3", "ch_3"); // charged and crashed
// job: same call, same key
const ch = charge("pay_3");
transition("PENDING", "CAPTURED");
console.log(`recovered: pay_3 -> ${ch} (no new charge)`);
// late webhook: AUTHORIZED
const rows = transition("PENDING", "AUTHORIZED");
console.log(
  `webhook AUTHORIZED: ${rows} rows, ` +
    `status stays ${payment.status}`,
);
```

```output
recovered: pay_3 -> ch_3 (no new charge)
webhook AUTHORIZED: 0 rows, status stays CAPTURED
```

```notes
20 = "Returns ch_3, not ch_4: the PSP recognizes the key and hands back the charge already made."
24 = "Zero rows: the status is no longer PENDING. The late event is ignored and doesn't undo the CAPTURED."
```

```kotlin name=recovery.kt
import java.util.concurrent.atomic.AtomicReference

val psp = mutableMapOf<String, String>()
var charges = 3 // ch_1 to ch_3 exist
val status = AtomicReference("PENDING")

fun charge(key: String): String =
    psp.getOrPut(key) { "ch_${++charges}" }

// UPDATE payment SET status = :new
//   WHERE id = :id AND status = :expected
fun transition(expected: String, next: String): Int =
    if (status.compareAndSet(expected, next)) 1 else 0

fun main() {
    psp["pay_3"] = "ch_3" // charged and crashed
    // job: same call, same key
    val ch = charge("pay_3")
    transition("PENDING", "CAPTURED")
    println("recovered: pay_3 -> $ch (no new charge)")
    // late webhook: AUTHORIZED
    val rows = transition("PENDING", "AUTHORIZED")
    println("webhook AUTHORIZED: $rows rows, " +
        "status stays ${status.get()}")
}
```

```output
recovered: pay_3 -> ch_3 (no new charge)
webhook AUTHORIZED: 0 rows, status stays CAPTURED
```

```notes
18 = "Returns ch_3, not ch_4: the PSP recognizes the key and hands back the charge already made."
22 = "Zero rows: the status is no longer PENDING. The late event is ignored and doesn't undo the CAPTURED."
```

```go name=recovery.go
package main

import (
	"fmt"
	"sync/atomic"
)

var (
	psp     = map[string]string{}
	charges = 3 // ch_1 to ch_3 exist
	status  atomic.Value
)

func chargeKey(key string) string {
	if _, ok := psp[key]; !ok {
		charges++
		psp[key] = fmt.Sprintf("ch_%d", charges)
	}
	return psp[key]
}

// UPDATE payment SET status = :new
//
//	WHERE id = :id AND status = :expected
func transition(expected, next string) int {
	if status.CompareAndSwap(expected, next) {
		return 1
	}
	return 0
}

func main() {
	status.Store("PENDING")
	psp["pay_3"] = "ch_3" // charged and crashed
	// job: same call, same key
	ch := chargeKey("pay_3")
	transition("PENDING", "CAPTURED")
	fmt.Printf("recovered: pay_3 -> %s"+
		" (no new charge)\n", ch)
	// late webhook: AUTHORIZED
	rows := transition("PENDING", "AUTHORIZED")
	fmt.Printf("webhook AUTHORIZED: %d rows, "+
		"status stays %v\n", rows, status.Load())
}
```

```output
recovered: pay_3 -> ch_3 (no new charge)
webhook AUTHORIZED: 0 rows, status stays CAPTURED
```

```notes
36 = "Returns ch_3, not ch_4: the PSP recognizes the key and hands back the charge already made."
41 = "Zero rows: the status is no longer PENDING. The late event is ignored and doesn't undo the CAPTURED."
```

```ruby name=recovery.rb
require "concurrent"

psp = Concurrent::Map.new
charges = 3 # ch_1 to ch_3 exist
status = Concurrent::AtomicReference.new(:PENDING)

charge = lambda do |key|
  psp.compute_if_absent(key) { "ch_#{charges += 1}" }
end

# UPDATE payments SET status = :next
#   WHERE id = :id AND status = :expected
transition = lambda do |expected, next_status|
  status.compare_and_set(expected, next_status) ? 1 : 0
end

psp["pay_3"] = "ch_3" # charged and crashed
# job: same call, same key
id = charge.call("pay_3")
transition.call(:PENDING, :CAPTURED)
puts "recovered: pay_3 -> #{id} (no new charge)"
# late webhook: AUTHORIZED
rows = transition.call(:PENDING, :AUTHORIZED)
puts "webhook AUTHORIZED: #{rows} rows, " \
     "status stays #{status.get}"
```

```output
recovered: pay_3 -> ch_3 (no new charge)
webhook AUTHORIZED: 0 rows, status stays CAPTURED
```

```notes
19 = "Returns ch_3, not ch_4: the PSP recognizes the key and hands back the charge already made."
23 = "Zero rows: the status is no longer PENDING. The late event is ignored and doesn't undo the CAPTURED."
```

```csharp name=recovery.cs
using System.Collections.Concurrent;

var psp = new Dictionary<string, string>();
var charges = 3; // ch_1 to ch_3 exist
var status = new ConcurrentDictionary<string, string>();
status["pay_3"] = "PENDING";

string Charge(string key)
{
    if (!psp.TryGetValue(key, out var charge))
        psp[key] = charge = "ch_" + ++charges;
    return charge;
}

// UPDATE payment SET status = :new
//   WHERE id = :id AND status = :expected
int Transition(string expected, string next) =>
    status.TryUpdate("pay_3", next, expected) ? 1 : 0;

psp["pay_3"] = "ch_3"; // charged and died
// job: same call, same key
var ch = Charge("pay_3");
Transition("PENDING", "CAPTURED");
Console.WriteLine($"recovered: pay_3 -> {ch} "
    + "(no new charge)");
// late webhook: AUTHORIZED
var rows = Transition("PENDING", "AUTHORIZED");
Console.WriteLine($"webhook AUTHORIZED: {rows} rows, "
    + $"status stays {status["pay_3"]}");
```

```output
recovered: pay_3 -> ch_3 (no new charge)
webhook AUTHORIZED: 0 rows, status stays CAPTURED
```

```notes
22 = "Returns ch_3, not ch_4: the PSP recognizes the key and hands back the charge already made."
27 = "Zero rows: the status is no longer PENDING. The late event is ignored and doesn't undo the CAPTURED."
```

# The ledger doesn't lock by itself

- Summing the entries and inserting the debit if it fits is write skew; not even REPEATABLE READ in PostgreSQL prevents it.
- The lock is a materialized balance per account, updated in the same transaction: conditional UPDATE, FOR UPDATE or SERIALIZABLE with retry.
- The ledger is the truth and the audit trail; the locked row is what serializes the debits.

## ideia.md

```md
# Ledger is history, materialized balance is the lock
- The ledger keeps the history and the audit trail. It doesn't stop a concurrent debit.
- The materialized balance, in the same transaction, serializes the debits.
- A partial reversal follows the same mold: the sum of the refunds doesn't exceed the captured amount.
```

```notes
2 = "Two purchases sum the balance, each in its own snapshot, and insert different rows: nothing conflicts, not even in REPEATABLE READ. That's write skew."
4 = "Two simultaneous partial refunds read the same sum and both fit: the same bug, in another table."
```

```panel
kind = "table"
title = "Three locks"
header = ["Lock", "When"]
rows = [
  ["`UPDATE ... WHERE balance >= :v`", "the default: zero rows = insufficient"],
  ["`SELECT ... FOR UPDATE`", "the rule needs to read first"],
  ["`SERIALIZABLE` + retry", "the database aborts one; error 40001"],
]
```

## incidente-carteira.log

{{quiz:c5-incident-1}}

# Going deeper: what the interviewer digs into

- One payment per order is a business rule: an intent created on the server and a partial unique index on order_id.
- Real reconciliation matches item by item over a window of days, three ways: ledger, PSP report and bank statement.
- A signed webhook: HMAC (Hash-based Message Authentication Code) over the raw bytes, constant-time comparison and a timestamp with tolerance.

## incidente-dia1.log

{{quiz:c6-incident-1}}

## indice-parcial.sql

```sql
create unique index uq_payment_order_active
  on payment (order_id)
  where status in ('CREATED', 'REQUIRES_ACTION',
                   'PENDING', 'AUTHORIZED',
                   'CAPTURED', 'SETTLED', 'PAID');
```

```notes
3 = "FAILED, CANCELED and EXPIRED are left out: trying again is allowed."
```

```panel
kind = "list"
title = "Idempotency doesn't cover this"
items = [
  "Two tabs make two keys: the key is per request.",
  "The payment intent is born on the server, one per order.",
  "Pix (Brazil's instant payment system) paid twice: the second one is reversed automatically.",
]
```

## particionar.md

```md
# Ledger partitioned by account
- Each merchant transaction stays atomic in one shard.
- What crosses shards goes through a compensation account (**clearing**), settled asynchronously.
- Reconciliation checks that the clearings sum to zero.
```

```panel
kind = "flow"
title = "Platform fee"
steps = [
  "entry in the merchant's shard, against the clearing",
  "async process",
  "platform shard",
  "reconciliation: clearings sum to 0",
]
```

```panel
kind = "list"
title = "Webhook signature"
items = [
  "The PSP sends an **HMAC** (Hash-based Message Authentication Code) of the timestamp plus the body, byte by byte.",
  "Deserializing and reserializing the JSON changes spaces and field order: the calculation runs over the raw bytes received, before any parse.",
]
```
