+++
title = "Idempotency in payments"
npc = "Kai"
hello = [
  "Hey! Here at Central, every call can arrive twice.",
  "Double click, retry, queue, webhook... Shall we learn to charge just once?",
]
after = "A key is born once, before the first attempt. Tattoo that!"

[techniques.idempotency-key]
name = "Idempotency key"
desc = "One key per operation, stored before charging and resent unchanged on every retry."

[techniques.dedupe-by-event-id]
name = "Dedupe by event_id"
desc = "Keep the id of every processed event and ignore redeliveries."

[techniques.state-machine]
name = "State machine"
desc = "The payment only moves forward, and repeating the same transition does nothing."
+++

# The key that remembers

- In payments, every call can arrive twice. Idempotent means repeating without changing the effect: charging only once.
- The client generates one key per operation and reuses it on every retry. The server stores the key before charging, atomically.
- A repeated key with the same body returns the stored response (replay), one in progress gives 409, and a different body gives 422.

## ideia.md

```md
# The key that remembers
- The app charges R$ 49.90, the response gets lost and it tries again: one charge or two?
- In an **API** (Application Programming Interface), every call can arrive twice: a double click, a retry from the app or from the proxy.
- Like the ticket at a service counter: come back with it and you get the same receipt.
- The client generates **one key per operation**, a **UUID** (Universally Unique Identifier), in the `Idempotency-Key` header of **HTTP** (Hypertext Transfer Protocol). It reuses it on every retry.
- The server stores the key **before** charging, with the hash of the body. After charging, it stores the response.
```

```notes
6 = "Atomic means an INSERT into a table with a unique key, an atomic put-if-absent, or SET NX in Redis: only one succeeds."
```

```panel
kind = "table"
title = "What the server finds"
caption = "The key expires in ~24 h. No key on a payment POST: 400."
header = ["Finds", "Responds"]
rows = [
  ["nothing", "stores \"in progress\" and processes"],
  ["in progress", "409 Conflict"],
  ["completed, same hash", "200 with the stored response"],
  ["different hash", "422"],
]
```

## Idempotency.java

```java
import java.util.*;
import java.util.concurrent.*;

public class Idempotency {
    // null response = still in progress
    record Rec(int bodyHash, String response) {}
    static Map<String, Rec> keys =
        new ConcurrentHashMap<>();
    static int charges = 0;

    static String pay(String key, String body) {
        int h = body.hashCode();
        // store the key BEFORE the effect, atomically
        Rec r = keys.putIfAbsent(key,
            new Rec(h, null));
        if (r != null) {
            if (r.bodyHash() != h)
                return "422 different body";
            if (r.response() == null)
                return "409 in progress";
            return "200 " + r.response() + " (replay)";
        }
        // effect: charge
        String resp = "ch_" + (++charges);
        keys.put(key, new Rec(h, resp));
        return "201 " + resp;
    }

    public static void main(String[] args) {
        // the key is born once, before the 1st attempt
        String key = "k-123";
        System.out.println(pay(key, "amount=4990"));
        System.out.println(pay(key, "amount=4990"));
        System.out.println(pay(key, "amount=9990"));
        System.out.println("charges: " + charges);
    }
}
```

```output
201 ch_1
200 ch_1 (replay)
422 different body
charges: 1
```

```notes
12 = "In real life, the hash is a SHA-256 (Secure Hash Algorithm) of the canonical body."
14 = "Only one thread writes. The other gets the record that already exists."
19 = "Null response: another copy is still processing. The client waits and repeats with the same key."
```

```kotlin name=idempotency.kt
import java.util.concurrent.ConcurrentHashMap

// null response = still in progress
data class Rec(val bodyHash: Int, val response: String?)

val keys = ConcurrentHashMap<String, Rec>()
var charges = 0

fun pay(key: String, body: String): String {
    val h = body.hashCode()
    // store the key BEFORE the effect, atomically
    val r = keys.putIfAbsent(key, Rec(h, null))
    if (r != null) {
        if (r.bodyHash != h) return "422 different body"
        val saved = r.response ?: return "409 in progress"
        return "200 $saved (replay)"
    }
    // effect: charge
    val resp = "ch_${++charges}"
    keys[key] = Rec(h, resp)
    return "201 $resp"
}

fun main() {
    // the key is born once, before the 1st attempt
    val key = "k-123"
    println(pay(key, "amount=4990"))
    println(pay(key, "amount=4990"))
    println(pay(key, "amount=9990"))
    println("charges: $charges")
}
```

```output
201 ch_1
200 ch_1 (replay)
422 different body
charges: 1
```

```notes
10 = "In real life, the hash is a SHA-256 (Secure Hash Algorithm) of the canonical body."
12 = "Only one thread writes. The other gets the record that already exists."
15 = "Null response: another copy is still processing. The client waits and repeats with the same key."
```

```python name=idempotency.py
import hashlib
import threading
from dataclasses import dataclass


@dataclass
class Rec:
    body_hash: str
    response: str | None = None  # None: in progress


keys = {}
lock = threading.Lock()
charges = []


def pay(key, body):
    h = hashlib.sha256(body.encode()).hexdigest()
    # store the key BEFORE the effect, atomically
    with lock:
        r = keys.get(key)
        if r is None:
            new = keys[key] = Rec(h)
    if r is not None:
        if r.body_hash != h:
            return "422 different body"
        if r.response is None:
            return "409 in progress"
        return f"200 {r.response} (replay)"
    charges.append(body)  # effect: charge
    new.response = f"ch_{len(charges)}"
    return f"201 {new.response}"


# the key is born once, before the 1st attempt
key = "k-123"
print(pay(key, "amount=4990"))
print(pay(key, "amount=4990"))
print(pay(key, "amount=9990"))
print(f"charges: {len(charges)}")
```

```output
201 ch_1
200 ch_1 (replay)
422 different body
charges: 1
```

```notes
18 = "SHA-256 (Secure Hash Algorithm) of the body; in real life, of the canonical one."
20 = "Only one thread stores. The other receives the record that already exists."
27 = "No response yet: another copy is processing. The client waits and retries with the same key."
```

```go name=idempotency.go
package main

import (
	"crypto/sha256"
	"fmt"
	"sync"
	"sync/atomic"
)

// empty response = still in progress
type Rec struct {
	bodyHash [32]byte
	response string
}

var keys sync.Map
var charges atomic.Int64

func pay(key, body string) string {
	h := sha256.Sum256([]byte(body))
	// store the key BEFORE the effect, atomically
	v, loaded := keys.LoadOrStore(key, Rec{bodyHash: h})
	if loaded {
		r := v.(Rec)
		if r.bodyHash != h {
			return "422 different body"
		}
		if r.response == "" {
			return "409 in progress"
		}
		return "200 " + r.response + " (replay)"
	}
	// effect: charge
	resp := fmt.Sprintf("ch_%d", charges.Add(1))
	keys.Store(key, Rec{h, resp})
	return "201 " + resp
}

func main() {
	// the key is born once, before the 1st attempt
	key := "k-123"
	fmt.Println(pay(key, "amount=4990"))
	fmt.Println(pay(key, "amount=4990"))
	fmt.Println(pay(key, "amount=9990"))
	fmt.Println("charges:", charges.Load())
}
```

```output
201 ch_1
200 ch_1 (replay)
422 different body
charges: 1
```

```notes
20 = "SHA-256 (Secure Hash Algorithm) of the body. In real life, of its canonical form."
22 = "Only one goroutine writes. The others get the record that already exists."
28 = "Empty response: another copy is still processing. The client waits and repeats with the same key."
```

```typescript name=idempotency.ts
import { createHash } from "node:crypto";

// no response = still in progress
type Rec = { hash: string; response?: string };
const keys = new Map<string, Rec>();
let charges = 0;

async function pay(key: string, body: string) {
  const hash = createHash("sha256")
    .update(body).digest("hex");
  const r = keys.get(key);
  if (r) {
    if (r.hash !== hash) return "422 different body";
    if (!r.response) return "409 in progress";
    return "200 " + r.response + " (replay)";
  }
  // store the key BEFORE the effect, no await between
  keys.set(key, { hash });
  // effect: charge
  const response = await Promise.resolve(
    "ch_" + (++charges));
  keys.set(key, { hash, response });
  return "201 " + response;
}

// the key is born once, before the 1st attempt
const key = "k-123";
console.log(await pay(key, "amount=4990"));
console.log(await pay(key, "amount=4990"));
console.log(await pay(key, "amount=9990"));
console.log("charges: " + charges);
export {};
```

```output
201 ch_1
200 ch_1 (replay)
422 different body
charges: 1
```

```notes
9 = "The hash is SHA-256 (Secure Hash Algorithm). In production, over the canonical body."
14 = "No response: another copy is still processing. The client waits and repeats with the same key."
18 = "With no `await` between `get` and `set`, no other request gets in. That holds for one process only."
```

```csharp name=Idempotency.cs
using System.Collections.Concurrent;
using System.Security.Cryptography;
using System.Text;

var keys = new ConcurrentDictionary<string, Rec>();
var charges = 0;

// the key is born once, before the 1st attempt
var k = "k-123";
Console.WriteLine(Pay(k, "amount=4990"));
Console.WriteLine(Pay(k, "amount=4990"));
Console.WriteLine(Pay(k, "amount=9990"));
Console.WriteLine($"charges: {charges}");

string Pay(string key, string body)
{
    var hash = Convert.ToHexString(
        SHA256.HashData(Encoding.UTF8.GetBytes(body)));
    // store the key BEFORE the effect, atomically
    var mine = new Rec(hash, null);
    if (!keys.TryAdd(key, mine))
    {
        var r = keys[key];
        if (r.BodyHash != hash)
            return "422 different body";
        if (r.Response is null)
            return "409 in progress";
        return $"200 {r.Response} (replay)";
    }
    // effect: charge
    var response = $"ch_{Interlocked.Increment(ref charges)}";
    keys[key] = mine with { Response = response };
    return $"201 {response}";
}

// null response = still in progress
record Rec(string BodyHash, string? Response);
```

```output
201 ch_1
200 ch_1 (replay)
422 different body
charges: 1
```

```notes
18 = "In real life, the hash is a SHA-256 (Secure Hash Algorithm) of the canonical body."
21 = "TryAdd is atomic: only one caller stores. The others read the record that already exists."
26 = "Null response: another copy is still processing. The client waits and repeats with the same key."
```

## armadilha.java

{{quiz:c1-trap-1}}

# A timeout means "I don't know"

- A timeout isn't a failure: the charge may have happened and only the response got lost. I mark it PENDING and query the acquirer before repeating.
- I pass the key to the acquirer; the ledger entry uses an id derived from it.
- The client's key gives the replay; a unique domain constraint is the safety net if the client errs.

## ideia.md

```md
# The failure in the middle
- Worst case: I charged at the acquirer and crashed before storing the response.
- **Pass the key** to the acquirer: Stripe and Adyen dedupe by it. The ledger entry uses an id derived from the key.
- A timeout becomes **PENDING**: query by key and repeat, with the same key, only if it didn't charge.
- A **unique domain constraint**, like one capture per order, is the safety net if the client botches the key.
```

```notes
5 = "Boleto (Brazilian payment slip) and Pix (instant payment) settlement: the nosso número (boleto ID) and the end-to-end id are natural keys already. A file processed twice doesn't settle twice."
```

```panel
kind = "flow"
title = "A crash halfway through"
steps = [
  "store the key: in progress",
  "charge at the acquirer, with the key",
  "the server crashes here",
  "retry with the same key",
  "the acquirer recognizes the key",
]
```

## incidente-timeout.log

{{quiz:c2-incident-1}}

## CrashMidway.java

```java
import java.util.*;
import java.util.concurrent.*;

public class CrashMidway {
    static Map<String, String> acquirer =
        new HashMap<>();
    static Map<String, String> response =
        new ConcurrentHashMap<>();
    static int charges = 0;

    // the acquirer dedupes by the key
    static String charge(String key) {
        return acquirer.computeIfAbsent(key,
            k -> "ch_" + (++charges));
    }

    static String pay(String key, boolean crash) {
        var before = response.putIfAbsent(key, "");
        if (before != null && !before.isEmpty())
            return "200 " + before + " (replay)";
        // new, or in progress from a copy that crashed
        String ch = charge(key);
        if (crash) throw new IllegalStateException();
        response.put(key, ch);
        return "201 " + ch;
    }

    public static void main(String[] args) {
        try {
            pay("k-1", true);
        } catch (IllegalStateException e) {
            System.out.println("1st attempt: crashed "
                + "after charging");
        }
        var r = pay("k-1", false);
        System.out.println("retry: " + r);
        System.out.println("charges at the acquirer: "
            + charges);
    }
}
```

```output
1st attempt: crashed after charging
retry: 201 ch_1
charges at the acquirer: 1
```

```notes
13 = "Without passing the key, the acquirer charges again and the total is 2."
22 = "The key stayed \"in progress\" because the copy crashed. Here the lock's deadline has passed; before it, 409."
```

```kotlin name=crash_midway.kt
import java.util.concurrent.ConcurrentHashMap

val acquirer = mutableMapOf<String, String>()
val response = ConcurrentHashMap<String, String>()
var charges = 0

// the acquirer dedupes by the key
fun charge(key: String): String =
    acquirer.getOrPut(key) { "ch_${++charges}" }

fun pay(key: String, crash: Boolean): String {
    val before = response.putIfAbsent(key, "")
    if (!before.isNullOrEmpty())
        return "200 $before (replay)"
    // new, or in progress from a copy that crashed
    val ch = charge(key)
    check(!crash)
    response[key] = ch
    return "201 $ch"
}

fun main() {
    try {
        pay("k-1", true)
    } catch (e: IllegalStateException) {
        println("1st attempt: crashed after charging")
    }
    println("retry: ${pay("k-1", false)}")
    println("charges at the acquirer: $charges")
}
```

```output
1st attempt: crashed after charging
retry: 201 ch_1
charges at the acquirer: 1
```

```notes
9 = "Without passing the key, the acquirer charges again and the total is 2."
16 = "The key stayed \"in progress\" because the copy crashed. Here the lock's deadline has passed; before it, 409."
```

```python name=crash_midway.py
acquirer = {}
responses = {}


# the acquirer deduplicates by the key
def charge(key):
    return acquirer.setdefault(
        key, f"ch_{len(acquirer) + 1}")


def pay(key, crash):
    before = responses.setdefault(key, "")
    if before:
        return f"200 {before} (replay)"
    # new, or in progress from a copy that crashed
    ch = charge(key)
    if crash:
        raise ConnectionError
    responses[key] = ch
    return f"201 {ch}"


try:
    pay("k-1", True)
except ConnectionError:
    print("1st attempt: crashed after charging")
print(f"retry: {pay('k-1', False)}")
print(f"charges at the acquirer: {len(acquirer)}")
```

```output
1st attempt: crashed after charging
retry: 201 ch_1
charges at the acquirer: 1
```

```notes
7 = "Without the key, the acquirer would charge twice."
16 = "The copy crashed and the lock expired. Before the deadline, 409."
```

```go name=crash_midway.go
package main

import (
	"errors"
	"fmt"
	"sync"
)

var acquirer = map[string]string{}
var response sync.Map
var charges int

var errCrash = errors.New("crashed")

// the acquirer dedupes by the key
func charge(key string) string {
	if ch, ok := acquirer[key]; ok {
		return ch
	}
	charges++
	acquirer[key] = fmt.Sprintf("ch_%d", charges)
	return acquirer[key]
}

func pay(key string, crash bool) (string, error) {
	before, loaded := response.LoadOrStore(key, "")
	if loaded && before != "" {
		return fmt.Sprintf("200 %s (replay)", before), nil
	}
	// new, or in progress from a copy that crashed
	ch := charge(key)
	if crash {
		return "", errCrash
	}
	response.Store(key, ch)
	return "201 " + ch, nil
}

func main() {
	if _, err := pay("k-1", true); err != nil {
		fmt.Println("1st attempt: crashed after charging")
	}
	r, err := pay("k-1", false)
	if err != nil {
		panic(err)
	}
	fmt.Println("retry:", r)
	fmt.Println("charges at the acquirer:", charges)
}
```

```output
1st attempt: crashed after charging
retry: 201 ch_1
charges at the acquirer: 1
```

```notes
17 = "Without passing the key, the acquirer charges again and the total is 2."
30 = "The key stayed \"in progress\" because the copy crashed. Here the lock's deadline has passed; before it, 409."
```

```typescript name=crash_midway.ts
const acquirer = new Map<string, string>();
const responses = new Map<string, string>();
let charges = 0;

// the acquirer deduplicates by the key
function charge(key: string) {
  let ch = acquirer.get(key);
  if (ch === undefined) {
    ch = "ch_" + (++charges);
    acquirer.set(key, ch);
  }
  return ch;
}

function pay(key: string, crash: boolean) {
  const before = responses.get(key);
  if (before) return "200 " + before + " (replay)";
  // new, or in progress from a copy that crashed
  responses.set(key, "");
  const ch = charge(key);
  if (crash) throw new Error("crashed");
  responses.set(key, ch);
  return "201 " + ch;
}

try {
  pay("k-1", true);
} catch {
  console.log("1st attempt: crashed after charging");
}
console.log("retry: " + pay("k-1", false));
console.log("charges at the acquirer: " + charges);
```

```output
1st attempt: crashed after charging
retry: 201 ch_1
charges at the acquirer: 1
```

```notes
7 = "Without passing the key, the acquirer charges again and the total is 2."
20 = "The key stayed \"in progress\" because the copy crashed. Here the lock's deadline has passed; before it, 409."
```

```csharp name=CrashMidway.cs
using System.Collections.Concurrent;

var acquirer = new Dictionary<string, string>();
var responses = new ConcurrentDictionary<string, string>();

try
{
    Pay("k-1", crash: true);
}
catch (InvalidOperationException)
{
    Console.WriteLine("1st attempt: crashed after charging");
}
Console.WriteLine($"retry: {Pay("k-1", crash: false)}");
Console.WriteLine($"charges at the acquirer: {acquirer.Count}");

// the acquirer dedupes by the key
string Charge(string key)
{
    if (!acquirer.TryGetValue(key, out var id))
        acquirer[key] = id = $"ch_{acquirer.Count + 1}";
    return id;
}

string Pay(string key, bool crash)
{
    var before = responses.GetOrAdd(key, "");
    if (before != "")
        return $"200 {before} (replay)";
    // new, or in progress from a copy that crashed
    var charge = Charge(key);
    if (crash)
        throw new InvalidOperationException();
    responses[key] = charge;
    return $"201 {charge}";
}
```

```output
1st attempt: crashed after charging
retry: 201 ch_1
charges at the acquirer: 1
```

```notes
31 = "Without passing the key, the acquirer charges again and the total is 2."
27 = "The key stayed \"in progress\" because the copy crashed. Here the lock's deadline has passed; before it, 409."
```

```panel
kind = "list"
track = "java"
title = "In Spring"
items = [
  "A filter (`OncePerRequestFilter`) or aspect reads the header. No key on a POST: 400.",
  "The key goes into a table with a unique key, in the same transaction as the internal entry.",
  "Redis `SET NX` with a deadline only if losing atomicity with the database is acceptable.",
]
```

```panel
kind = "list"
track = "python"
title = "In FastAPI"
items = [
  "`Header(default=None)` reads the key. A POST without it: 400.",
  "Store it uniquely, with the entry.",
  "A `dict` with `threading.Lock` covers one process only.",
]
```

```panel
kind = "list"
track = "csharp"
title = "In ASP.NET Core"
items = [
  "An endpoint filter (`IEndpointFilter`) or middleware reads the header. No key on a POST: 400.",
  "The key goes into a table with a unique index, in the same transaction as the internal entry.",
  "A `ConcurrentDictionary` covers one process only.",
]
```

# The payment only moves forward

- A payment is a state machine: repeating a transition is nothing to do, and an illegal one throws an exception.
- In the database, the UPDATE carries the expected state in the WHERE: 0 rows affected means someone else did it.
- A webhook arrives at least once, duplicated and out of order: I verify the signature, dedupe by id and keep the id marked only if the transition applied: in the same transaction, or removing it on failure.

## ideia.md

```md
# The payment only moves forward
- Like a parcel in the mail: posted, in transit, delivered. It doesn't go back.
- CREATED, AUTHORIZED, CAPTURED, and the exit REVERSED. Each state declares its **next** ones.
- **Repeating** a transition is "nothing to do". An **illegal transition** throws an exception.
- In the database, the **SQL** (Structured Query Language) `UPDATE` carries the expected state in its condition.
- The **webhook** arrives at least once, duplicated and out of order. Verify the **HMAC** (Hash-based Message Authentication Code) signature, dedupe by id and respond 2xx fast.
```

```notes
6 = "HMAC signature first: without it, anyone can capture a payment with a POST."
```

```panel
kind = "flow"
title = "The states"
caption = "FAILED leaves from CREATED or AUTHORIZED. FAILED and REVERSED are terminal."
steps = [
  "CREATED",
  "AUTHORIZED",
  "CAPTURED",
  "REVERSED",
]
```

```panel
kind = "text"
title = "In the database"
lines = [
  "`UPDATE payment SET status = 'CAPTURED', version = version + 1 WHERE id = ? AND status = 'AUTHORIZED'`",
  "Rows affected 1: I did it. 0: someone did it first, or the state doesn't allow it.",
]
```

## Payment.java

```java
import java.util.*;

public class Payment {
    enum Status {
        CREATED, AUTHORIZED, CAPTURED, FAILED, REVERSED;

        Set<Status> next() {
            return switch (this) {
                case CREATED ->
                    EnumSet.of(AUTHORIZED, FAILED);
                case AUTHORIZED ->
                    EnumSet.of(CAPTURED, FAILED);
                case CAPTURED -> EnumSet.of(REVERSED);
                case FAILED, REVERSED ->
                    EnumSet.noneOf(Status.class);
            };
        }
    }

    Status status = Status.CREATED;
    int version = 0;

    synchronized boolean moveTo(Status target) {
        if (status == target) return false;
        if (!status.next().contains(target))
            throw new IllegalStateException(
                status + " → " + target + " illegal");
        status = target;
        version++;
        return true;
    }

    public static void main(String[] args) {
        var p = new Payment();
        var a = Status.AUTHORIZED;
        System.out.println("CREATED → AUTHORIZED: "
            + p.moveTo(a));
        System.out.println("again: " + p.moveTo(a)
            + ", version " + p.version);
        try {
            p.moveTo(Status.REVERSED);
        } catch (IllegalStateException e) {
            System.out.println(e.getMessage());
        }
    }
}
```

```output
CREATED → AUTHORIZED: true
again: false, version 1
AUTHORIZED → REVERSED illegal
```

```notes
8 = "No default: a new state in the enum becomes a compile error here."
23 = "In production, the database guarantees this, with the conditional UPDATE."
24 = "This is what makes a duplicated webhook harmless."
```

```kotlin name=payment.kt
enum class Status {
    CREATED, AUTHORIZED, CAPTURED, FAILED, REVERSED;

    fun next(): Set<Status> = when (this) {
        CREATED -> setOf(AUTHORIZED, FAILED)
        AUTHORIZED -> setOf(CAPTURED, FAILED)
        CAPTURED -> setOf(REVERSED)
        FAILED, REVERSED -> emptySet()
    }
}

class Payment {
    var status = Status.CREATED
        private set
    var version = 0
        private set

    @Synchronized
    fun moveTo(target: Status): Boolean {
        if (status == target) return false
        check(target in status.next()) {
            "$status → $target illegal"
        }
        status = target
        version++
        return true
    }
}

fun main() {
    val p = Payment()
    val a = Status.AUTHORIZED
    println("CREATED → AUTHORIZED: ${p.moveTo(a)}")
    println("again: ${p.moveTo(a)}, version ${p.version}")
    try {
        p.moveTo(Status.REVERSED)
    } catch (e: IllegalStateException) {
        println(e.message)
    }
}
```

```output
CREATED → AUTHORIZED: true
again: false, version 1
AUTHORIZED → REVERSED illegal
```

```notes
4 = "No `else`: a new state in the enum becomes a compile error here."
18 = "In production, the database guarantees this, with the conditional UPDATE."
20 = "This is what makes a duplicated webhook harmless."
```

```python name=payment.py
import threading
from enum import Enum

Status = Enum("Status", [
    "CREATED", "AUTHORIZED", "CAPTURED",
    "FAILED", "REVERSED"])

NEXT = {
    Status.CREATED: {Status.AUTHORIZED, Status.FAILED},
    Status.AUTHORIZED: {Status.CAPTURED, Status.FAILED},
    Status.CAPTURED: {Status.REVERSED},
    Status.FAILED: set(),
    Status.REVERSED: set(),
}


class Payment:
    def __init__(self):
        self.status = Status.CREATED
        self.version = 0
        self.lock = threading.Lock()

    def move(self, new):
        with self.lock:
            if self.status == new:
                return False
            if new not in NEXT[self.status]:
                raise ValueError(f"{self.status.name} → "
                                 f"{new.name} illegal")
            self.status = new
            self.version += 1
            return True


p = Payment()
a = Status.AUTHORIZED
print(f"CREATED → AUTHORIZED: {p.move(a)}")
print(f"again: {p.move(a)}, version {p.version}")
try:
    p.move(Status.REVERSED)
except ValueError as error:
    print(error)
```

```output
CREATED → AUTHORIZED: True
again: False, version 1
AUTHORIZED → REVERSED illegal
```

```notes
8 = "A state missing from the map raises KeyError: test all."
24 = "In production, the database does it: conditional UPDATE."
26 = "This is what makes a duplicate webhook harmless."
```

```go name=payment.go
package main

import (
	"fmt"
	"slices"
	"sync"
)

var next = map[string][]string{
	"CREATED":    {"AUTHORIZED", "FAILED"},
	"AUTHORIZED": {"CAPTURED", "FAILED"},
	"CAPTURED":   {"REVERSED"},
}

type Payment struct {
	mu      sync.Mutex
	status  string
	version int
}

func (p *Payment) moveTo(to string) (bool, error) {
	p.mu.Lock()
	defer p.mu.Unlock()
	if p.status == to {
		return false, nil
	}
	if !slices.Contains(next[p.status], to) {
		return false, fmt.Errorf("%s → %s illegal", p.status, to)
	}
	p.status = to
	p.version++
	return true, nil
}

func main() {
	p := &Payment{status: "CREATED"}
	ok, _ := p.moveTo("AUTHORIZED")
	fmt.Println("CREATED → AUTHORIZED:", ok)
	ok, _ = p.moveTo("AUTHORIZED")
	fmt.Printf("again: %t, version %d\n", ok, p.version)
	_, err := p.moveTo("REVERSED")
	fmt.Println(err)
}
```

```output
CREATED → AUTHORIZED: true
again: false, version 1
AUTHORIZED → REVERSED illegal
```

```notes
9 = "Nothing leaves FAILED or REVERSED. Go won't flag a state missing from this map."
22 = "The database guarantees this in production, with the conditional UPDATE."
25 = "This makes a duplicated webhook harmless."
```

```typescript name=payment.ts
type Status = "CREATED" | "AUTHORIZED" | "CAPTURED"
  | "FAILED" | "REVERSED";

const NEXT: Record<Status, readonly Status[]> = {
  CREATED: ["AUTHORIZED", "FAILED"],
  AUTHORIZED: ["CAPTURED", "FAILED"],
  CAPTURED: ["REVERSED"],
  FAILED: [],
  REVERSED: [],
};

class Payment {
  status: Status = "CREATED";
  version = 0;

  moveTo(target: Status): boolean {
    if (this.status === target) return false;
    if (!NEXT[this.status].includes(target))
      throw new Error(
        `${this.status} → ${target} illegal`);
    this.status = target;
    this.version++;
    return true;
  }
}

const p = new Payment();
console.log("CREATED → AUTHORIZED: "
  + p.moveTo("AUTHORIZED"));
console.log("again: " + p.moveTo("AUTHORIZED")
  + ", version " + p.version);
try {
  p.moveTo("REVERSED");
} catch (e) {
  if (e instanceof Error) console.log(e.message);
}
```

```output
CREATED → AUTHORIZED: true
again: false, version 1
AUTHORIZED → REVERSED illegal
```

```notes
4 = "`Record<Status, ...>`: a state without a row won't compile."
16 = "In production, a conditional UPDATE guarantees this."
17 = "This is what makes a duplicated webhook harmless."
```

```csharp name=Payment.cs
using System.Diagnostics;

var p = new Payment();
var a = Status.Authorized;
Console.WriteLine($"Created -> Authorized: {p.MoveTo(a)}");
Console.WriteLine($"again: {p.MoveTo(a)}, version {p.Version}");
try
{
    p.MoveTo(Status.Reversed);
}
catch (InvalidOperationException e)
{
    Console.WriteLine(e.Message);
}

enum Status { Created, Authorized, Captured, Failed, Reversed }

class Payment
{
    private readonly Lock _gate = new();
    public Status Status { get; private set; } = Status.Created;
    public int Version { get; private set; }

    static Status[] Next(Status from) => from switch
    {
        Status.Created => [Status.Authorized, Status.Failed],
        Status.Authorized => [Status.Captured, Status.Failed],
        Status.Captured => [Status.Reversed],
        Status.Failed or Status.Reversed => [],
        _ => throw new UnreachableException(),
    };

    public bool MoveTo(Status target)
    {
        lock (_gate)
        {
            if (Status == target)
                return false;
            if (!Next(Status).Contains(target))
                throw new InvalidOperationException(
                    $"{Status} -> {target} illegal");
            Status = target;
            Version++;
            return true;
        }
    }
}
```

```output
Created -> Authorized: True
again: False, version 1
Authorized -> Reversed illegal
```

```notes
30 = "An enum accepts any int, hence the `_` arm."
37 = "This is what makes a duplicated webhook harmless."
```

## incidente-webhook.log

{{quiz:c3-incident-1}}

# Deeper: what the interviewer digs into

- Double charge: I reverse the duplicates, add an alert and compare the key, origin and time of the two.
- To keep it from coming back: a concurrent test with a simulated crash, daily reconciliation and a metric of replays and 409s.
- Kafka's exactly-once only holds inside Kafka: the effect on the database needs an inbox in the same transaction.

## incidente-cobranca-dupla.log

{{quiz:c4-incident-1}}

## ideia.md

```md
# Keeping it from coming back, and the limit of exactly-once
- Three layers: a **test** that repeats the request in parallel and simulates the crash, daily **reconciliation**, and **metrics** of replays and 409s.
- A **history** table: from, to, when and by which event. It settles the dispute.
- Kafka's exactly-once holds **inside Kafka**: read, write and commit the offset.
- Whoever writes to the database can crash after the effect and before the offset commit, and the message comes back. Store the id in the **inbox** table, in the same transaction as the effect.
```

```notes
5 = "Outbox and inbox in detail: master Guaranteed delivery, on the Architecture island."
```
