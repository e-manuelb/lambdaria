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
