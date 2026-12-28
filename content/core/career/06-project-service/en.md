+++
title = "Project: the charges service"
npc = "Margot Lefèvre"
hello = [
  "Welcome to the project floors. Up here we build, not just read.",
  "Your first deep-dive question will be about retries. Let's earn that answer.",
]
after = "One commit per criterion, diary up to date. Next floor: events."

[techniques.canonical-body-hash]
name = "Canonical body hash"
desc = "Store a SHA-256 of the body with sorted fields next to the key; same key with another body gets 422."

[techniques.count-rows-not-409s]
name = "Count rows, not 409s"
desc = "Don't assert counts that depend on timing: 409 or replay depends on when each request arrives. Assert the row count."

[techniques.build-diary]
name = "Keep a build diary"
desc = "Write in docs/diario.md what broke, how long it took and every measurement; the interview story comes from it."
+++

# One intent, one charge

- The client sends one Idempotency-Key per user intent; the server stores status, response and a body hash next to it.
- Same key: done gives replay, in progress gives 409, different body gives 422, missing key gives 400.
- Keys are scoped per client and expire after about a day.

## ideia.md

```md
# One intent, one charge
Like the reference number at a notary's office: same number, same receipt.
The **API** (Application Programming Interface) client sends a **UUID** (Universally Unique Identifier) per user intent, in the `Idempotency-Key` header of the **HTTP** (Hypertext Transfer Protocol) request. It is an **IETF** (Internet Engineering Task Force) draft, not a standard yet.
Next to the key I store the state, status and response, and the **SHA**-256 (Secure Hash Algorithm) of the body as **JSON** (JavaScript Object Notation) with sorted fields.
Same key, four possible answers: see the table.
Keys are per client and expire after about 24 h; a job deletes them.
```

```notes
4 = "Fields in order and no spaces. Java's 32-bit String.hashCode() collides."
6 = "Two clients can generate the same key by chance. The expiry limits the table size."
```

```go name=ideia.go
// One intent, one charge
package main

// Like the reference number at a notary's office:
// same number, same receipt.
// The API (Application Programming Interface) client
// sends a UUID (Universally Unique Identifier) per user
// intent, in the Idempotency-Key header of the HTTP
// (Hypertext Transfer Protocol) request.
// It is an IETF (Internet Engineering Task Force)
// draft, not a standard
// yet.
// Next to the key: state, status,
// response and the
// SHA-256 (Secure Hash Algorithm) of the body as JSON
// (JavaScript Object Notation) with sorted fields.
// Same key, four possible answers: see the table.
// Keys are per client and expire after about 24 h;
// a job deletes them.
```

```notes
16 = "json.Marshal sorts map keys; struct fields keep declaration order. maps.Keys gives an iterator, slices.Collect a slice."
```

```python name=ideia.md
# One intent, one charge
Like the reference number at a notary's office: same number, same receipt.
The **API** (Application Programming Interface) client sends a **UUID** (Universally Unique Identifier) per user intent, in the `Idempotency-Key` header of the **HTTP** (Hypertext Transfer Protocol) request. It is an **IETF** (Internet Engineering Task Force) draft, not a standard yet.
Next to the key I store the state, status and response, and the **SHA**-256 (Secure Hash Algorithm) of the body as **JSON** (JavaScript Object Notation) with sorted fields.
Same key, four possible answers: see the table.
Keys are per client and expire after about 24 h; a job deletes them.
```

```notes
4 = "Fields in order and no spaces. Python's `hash()` of a `str` changes from one process to the next, so never store it."
6 = "Two clients can generate the same key by chance. The expiry limits the table size."
```

```typescript name=ideia.md
# One intent, one charge
Like the reference number at a notary's office: same number, same receipt.
The **API** (Application Programming Interface) client sends a **UUID** (Universally Unique Identifier) per user intent, in the `Idempotency-Key` header of the **HTTP** (Hypertext Transfer Protocol) request. It is an **IETF** (Internet Engineering Task Force) draft, not a standard yet.
Next to the key I store the state, status and response, and the **SHA**-256 (Secure Hash Algorithm) of the body as **JSON** (JavaScript Object Notation) with sorted fields.
Same key, four possible answers: see the table.
Keys are per client and expire after about 24 h; a job deletes them.
```

```notes
4 = "`JSON.stringify` writes keys in the order the object holds them, not in alphabetical order. Keep money in integer cents, and check which JavaScript type each database column arrives as."
6 = "Two clients can generate the same key by chance. The expiry limits the table size."
```

```kotlin name=ideia.md
# One intent, one charge
Like the reference number at a notary's office: same number, same receipt.
The **API** (Application Programming Interface) client sends a **UUID** (Universally Unique Identifier) per user intent, in the `Idempotency-Key` header of the **HTTP** (Hypertext Transfer Protocol) request. It is an **IETF** (Internet Engineering Task Force) draft, not a standard yet.
Next to the key I store the state, status and response, and the **SHA**-256 (Secure Hash Algorithm) of the body as **JSON** (JavaScript Object Notation) with sorted fields.
Same key, four possible answers: see the table.
Keys are per client and expire after about 24 h; a job deletes them.
```

```notes
4 = "Fields in order and no spaces. Kotlin's `String.hashCode()` is 32-bit and collides."
6 = "Two clients can generate the same key by chance. The expiry limits the table size."
```

```panel
kind = "table"
title = "Same key, which answer?"
caption = "Errors go out as application/problem+json, **RFC** (Request for Comments) 9457."
header = ["Situation", "Status"]
rows = [
  ["No key", "400"],
  ["Done, same body: replay", "201, same id"],
  ["First still in progress", "409"],
  ["Different body", "422"],
]
```

## incidente-boleto.log

{{quiz:c1-incident-1}}

## Charges.java

```java
import java.security.MessageDigest;
import java.util.*;

public class Charges {
    record Key(String hash, String resp) {}
    static Map<String, Key> keys = new HashMap<>();
    static int rows = 0;

    // SHA-256 of the body with sorted fields
    static String hash(Map<?, ?> b) throws Exception {
        var md = MessageDigest.getInstance("SHA-256");
        String canon = new TreeMap<>(b).toString();
        return HexFormat.of().formatHex(
            md.digest(canon.getBytes()));
    }

    // phase 1: short commit, key IN_PROGRESS
    static String phase1(Map<?, ?> b) throws Exception {
        String h = hash(b);
        Key old = keys.putIfAbsent("k1", new Key(h, null));
        if (old == null) return "owner";
        if (!old.hash().equals(h)) return "422";
        if (old.resp() == null) return "409";
        return "replay " + old.resp();
    }

    // phase 2: charge + outbox + key DONE, one commit
    static String phase2() {
        String r = "201 id=" + (++rows);
        keys.put("k1", new Key(keys.get("k1").hash(), r));
        return r;
    }

    public static void main(String[] a) throws Exception {
        var body = Map.of("debtor", "d-42", "cents", 159);
        var swap = Map.of("cents", 159, "debtor", "d-42");
        var other = Map.of("debtor", "d-42", "cents", 999);
        System.out.println("first:  " + phase1(body));
        System.out.println("click2: " + phase1(body));
        System.out.println("commit: " + phase2());
        System.out.println("retry:  " + phase1(swap));
        System.out.println("other:  " + phase1(other));
        System.out.println("charges in DB: " + rows);
    }
}
```

```output
first:  owner
click2: 409
commit: 201 id=1
retry:  replay 201 id=1
other:  422
charges in DB: 1
```

```notes
20 = "Here the map plays the role of the database unique key. In chapter 2 this becomes INSERT ... ON CONFLICT."
28 = "Why two phases is chapter 3."
35 = "Money as cents in a long: double cannot hold 0.10 exactly. BigDecimal works too, never built from a double."
36 = "Fields in another order, same hash: replay, not 422."
```

```go name=charges.go
package main

import (
	"crypto/sha256"
	"encoding/json"
	"fmt"
	"sync"
)

type key struct{ hash, resp string }

var (
	keys sync.Map
	rows int
)

// SHA-256 of the body with sorted fields
func bodyHash(raw string) string {
	var body map[string]any
	json.Unmarshal([]byte(raw), &body)
	canon, _ := json.Marshal(body)
	return fmt.Sprintf("%x", sha256.Sum256(canon))
}

// phase 1: short commit, key IN_PROGRESS
func phase1(raw string) string {
	h := bodyHash(raw)
	v, found := keys.LoadOrStore("k1", key{hash: h})
	if !found {
		return "owner"
	}
	old := v.(key)
	if old.hash != h {
		return "422"
	}
	if old.resp == "" {
		return "409"
	}
	return "replay " + old.resp
}

// phase 2: charge + outbox + key DONE, one commit
func phase2() string {
	rows++
	r := fmt.Sprintf("201 id=%d", rows)
	v, _ := keys.Load("k1")
	keys.Store("k1", key{v.(key).hash, r})
	return r
}

func main() {
	body := `{"debtor":"d-42","cents":159}`
	swapped := `{"cents":159,"debtor":"d-42"}`
	other := `{"debtor":"d-42","cents":999}`
	fmt.Println("first: ", phase1(body))
	fmt.Println("click2:", phase1(body))
	fmt.Println("commit:", phase2())
	fmt.Println("retry: ", phase1(swapped))
	fmt.Println("other: ", phase1(other))
	fmt.Println("charges in DB:", rows)
}
```

```output
first:  owner
click2: 409
commit: 201 id=1
retry:  replay 201 id=1
other:  422
charges in DB: 1
```

```notes
28 = "sync.Map stands in for the database unique key (chapter 2)."
52 = "Integer cents: float64 cannot hold 0.10."
53 = "Reordered fields, same hash: replay."
```

```python name=charges.py
import hashlib
import json

keys: dict[str, tuple[str, str | None]] = {}
rows = 0


# SHA-256 of the body with sorted fields
def body_hash(body: dict) -> str:
    canon = json.dumps(body, sort_keys=True,
                       separators=(",", ":"))
    return hashlib.sha256(canon.encode()).hexdigest()


# phase 1: short commit, key IN_PROGRESS
def phase1(body: dict) -> str:
    digest = body_hash(body)
    mine = (digest, None)
    stored = keys.setdefault("k1", mine)
    if stored is mine:
        return "owner"
    old_digest, answer = stored
    if old_digest != digest:
        return "422"
    return "409" if answer is None else f"replay {answer}"


# phase 2: charge + outbox + key DONE, one commit
def phase2() -> str:
    global rows
    rows += 1
    answer = f"201 id={rows}"
    keys["k1"] = (keys["k1"][0], answer)
    return answer


body = {"debtor": "d-42", "cents": 159}
swapped = {"cents": 159, "debtor": "d-42"}
other = {"debtor": "d-42", "cents": 999}
print("first: ", phase1(body))
print("click2:", phase1(body))
print("commit:", phase2())
print("retry: ", phase1(swapped))
print("other: ", phase1(other))
print("charges in DB:", rows)
```

```output
first:  owner
click2: 409
commit: 201 id=1
retry:  replay 201 id=1
other:  422
charges in DB: 1
```

```notes
10 = "`sort_keys` also sorts the nested objects."
19 = "The dict plays the database unique key. In chapter 2 this becomes INSERT ... ON CONFLICT."
39 = "Money as integer cents: a `float` cannot hold 0.10 exactly."
```

```typescript name=cobrancas.ts
import { createHash } from "node:crypto";

type Entry = { hash: string; resp?: string };
type Body = Record<string, unknown>;

const keys = new Map<string, Entry>();
let rows = 0;

// SHA-256 of the body with its fields sorted
function bodyHash(raw: string): string {
  const body = JSON.parse(raw) as Body;
  const names = Object.keys(body).sort();
  const canon = names.map((n) => [n, body[n]]);
  return createHash("sha256")
    .update(JSON.stringify(canon))
    .digest("hex");
}

// phase 1: short commit, key IN_PROGRESS
function phase1(raw: string): string {
  const hash = bodyHash(raw);
  const old = keys.get("k1");
  if (!old) {
    keys.set("k1", { hash });
    return "owner";
  }
  if (old.hash !== hash) return "422";
  if (!old.resp) return "409";
  return `replay ${old.resp}`;
}

// phase 2: charge + outbox + DONE key, one commit
function phase2(): string {
  rows++;
  const resp = `201 id=${rows}`;
  keys.get("k1")!.resp = resp;
  return resp;
}

const body = `{"debtor":"d-42","cents":159}`;
const swapped = `{"cents":159,"debtor":"d-42"}`;
const other = `{"debtor":"d-42","cents":999}`;
console.log("first:  ", phase1(body));
console.log("click2: ", phase1(body));
console.log("commit: ", phase2());
console.log("retry:  ", phase1(swapped));
console.log("other:  ", phase1(other));
console.log("charges in DB:", rows);
```

```output
first:   owner
click2:  409
commit:  201 id=1
retry:   replay 201 id=1
other:   422
charges in DB: 1
```

```notes
12 = "Sorted pairs: the order the client used no longer matters. This body is flat."
36 = "The `!` only silences the compiler: phase 1 created the key."
```

```kotlin name=charges.kt
import java.security.MessageDigest

data class Key(val hash: String, val resp: String? = null)

val keys = HashMap<String, Key>()
var rows = 0

// SHA-256 of the body with sorted fields
fun bodyHash(body: Map<String, Any>): String {
    val md = MessageDigest.getInstance("SHA-256")
    val canon = body.toSortedMap().toString()
    return md.digest(canon.toByteArray())
        .joinToString("") { "%02x".format(it) }
}

// phase 1: short commit, key IN_PROGRESS
fun phase1(body: Map<String, Any>): String {
    val hash = bodyHash(body)
    val old = keys.putIfAbsent("k1", Key(hash))
        ?: return "owner"
    if (old.hash != hash) return "422"
    return old.resp?.let { "replay $it" } ?: "409"
}

// phase 2: charge + outbox + key DONE, one commit
fun phase2(): String {
    val resp = "201 id=${++rows}"
    keys["k1"] = keys.getValue("k1").copy(resp = resp)
    return resp
}

fun main() {
    val body = mapOf("debtor" to "d-42", "cents" to 159)
    val swapped = mapOf("cents" to 159, "debtor" to "d-42")
    val other = mapOf("debtor" to "d-42", "cents" to 999)
    println("first:  ${phase1(body)}")
    println("click2: ${phase1(body)}")
    println("commit: ${phase2()}")
    println("retry:  ${phase1(swapped)}")
    println("other:  ${phase1(other)}")
    println("charges in DB: $rows")
}
```

```output
first:  owner
click2: 409
commit: 201 id=1
retry:  replay 201 id=1
other:  422
charges in DB: 1
```

```notes
19 = "Here the map plays the role of the database unique key. In chapter 2 this becomes INSERT ... ON CONFLICT."
16 = "Why two phases is chapter 3."
33 = "Integer cents: `Double` cannot hold 0.10 exactly."
34 = "Same hash: replay."
```

# The database breaks the tie

- Check-then-insert has a race window; the unique key and INSERT ... ON CONFLICT DO NOTHING close it.
- One affected row means I own the key; zero means I read it and answer 409, 422 or replay.
- A lock or an in-memory map only protects one process, not three replicas.

## ideia.md

```md
# The database breaks the tie
Between the **SQL** (Structured Query Language) SELECT and the INSERT there is a window: two requests pass together. Sequential tests pass; a double click fails.
The primary key is (client_id, key). `INSERT ... ON CONFLICT DO NOTHING` reports the affected rows.
1 row: I own the key and process. 0 rows: I read the existing row and answer 409, 422 or replay.
Saving the key only after processing duplicates too: both process, and the second only fails at the end.
A lock or map in the app protects one process; only the database sees every replica.
```

```notes
3 = "In Spring, JdbcClient.sql(...).update() returns the affected rows: 1 or 0."
```

```go name=ideia.go
// The database breaks the tie
package main

// Between the SQL (Structured Query Language) SELECT
// and the INSERT there is a window: two requests pass
// together. Sequential tests pass;
// a double click fails.
// The primary key is (client_id, key).
// INSERT ... ON CONFLICT DO NOTHING reports the
// affected rows.
// 1 row: I own the key and process.
// 0 rows: I read the row and answer 409, 422 or replay.
// Saving the key after processing duplicates too:
// both process before one fails.
// An app lock protects one process;
// the database sees every replica.
```

```notes
10 = "In pgx, RowsAffected() of the Exec result says 1 or 0."
```

```python name=ideia.md
# The database breaks the tie
Between the **SQL** (Structured Query Language) SELECT and the INSERT there is a window: two requests pass together. Sequential tests pass; a double click fails.
The primary key is (client_id, key). `INSERT ... ON CONFLICT DO NOTHING` reports the affected rows.
1 row: I own the key and process. 0 rows: I read the existing row and answer 409, 422 or replay.
Saving the key only after processing duplicates too: both process, and the second only fails at the end.
A lock or map in the app protects one process; only the database sees every replica.
```

```notes
3 = "In SQLAlchemy, `insert()` from `sqlalchemy.dialects.postgresql` has `on_conflict_do_nothing()`, and the result's `rowcount` is 1 or 0."
```

```typescript name=ideia.md
# The database breaks the tie
Between the **SQL** (Structured Query Language) SELECT and the INSERT there is a window: two requests pass together. Sequential tests pass; a double click fails.
The primary key is (client_id, key). `INSERT ... ON CONFLICT DO NOTHING` reports the affected rows.
1 row: I own the key and process. 0 rows: I read the existing row and answer 409, 422 or replay.
Saving the key only after processing duplicates too: both process, and the second only fails at the end.
A lock or map in the app protects one process; only the database sees every replica.
```

```notes
3 = "With `pg`, the affected rows come in `result.rowCount`: 1 or 0."
```

```kotlin name=ideia.md
# The database breaks the tie
Between the **SQL** (Structured Query Language) SELECT and the INSERT there is a window: two requests pass together. Sequential tests pass; a double click fails.
The primary key is (client_id, key). `INSERT ... ON CONFLICT DO NOTHING` reports the affected rows.
1 row: I own the key and process. 0 rows: I read the existing row and answer 409, 422 or replay.
Saving the key only after processing duplicates too: both process, and the second only fails at the end.
A lock or map in the app protects one process; only the database sees every replica.
```

```notes
3 = "With JDBC, `executeUpdate()` returns the affected rows: 1 or 0."
```

```panel
kind = "flow"
title = "Two requests, same millisecond"
steps = [
  "A: INSERT key → 1 row",
  "B: INSERT key → 0 rows",
  ["B: SELECT key", "IN_PROGRESS → 409"],
  "A: processes and finishes",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-replicas.log

{{quiz:c2-incident-1}}

# Two phases and the stuck key

- One transaction prevents duplicates, but the second insert blocks on the unique index and holds a pooled connection.
- Phase 1 commits the key as in progress; phase 2 writes charge, outbox and done in one commit; the provider call goes between.
- A stuck key is released in finally, or reclaimed by an update that only one request can win.

## ideia.md

```md
# Two phases, one stuck key
One transaction does not duplicate, but the second insert waits on the unique index: no fast 409, and a pooled connection stays held.
Phase 1: insert the key IN_PROGRESS and COMMIT. Whoever arrives next sees it at once: 409.
Phase 2: charge + outbox + key DONE in one COMMIT, so a charge never exists with its key in progress. The **PSP** (Payment Service Provider) call goes between, outside any transaction.
The price is a stuck key. Exception: release it in `finally`. Dead process: reclaim with an UPDATE that only one request wins.
```

```notes
5 = "Reclaiming renews updated_at; the \"stuck N seconds\" test reads that field, so a second reclaimer no longer matches."
```

```go name=ideia.go
// Two phases, one stuck key
package main

// One transaction does not duplicate, but the second
// insert waits on the unique index, holding a
// pooled connection.
// Phase 1: insert the key IN_PROGRESS and COMMIT.
// Whoever arrives next sees it at once: 409.
// Phase 2: charge, outbox and key DONE
// in one COMMIT.
// The PSP (Payment Service Provider) call goes between,
// outside any
// tx.
// The price is a stuck key.
// On error: release it with defer.
// Dead process: reclaim with an UPDATE that only one
// request wins.
```

```notes
17 = "Reclaiming renews updated_at, so a second reclaimer no longer matches."
```

```panel
kind = "flow"
title = "Where the provider call fits"
steps = [
  "Phase 1: INSERT key IN_PROGRESS → COMMIT",
  ["call PSP", "no transaction open"],
  "Phase 2: charge + outbox + key DONE → COMMIT",
]
```

## incidente-pool.log

{{quiz:c3-incident-1}}

## DuasFases.java

```java
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;

public class DuasFases {
    record Row(boolean done) {}
    static Map<String, Row> keys =
        new ConcurrentHashMap<>();
    static AtomicInteger charges =
        new AtomicInteger();

    static int create(String key, boolean fail)
            throws Exception {
        var mine = new Row(false);
        var old = keys.putIfAbsent(key, mine);
        if (old != null) return old.done() ? 201 : 409;
        try {
            Thread.sleep(50); // PSP call, no transaction
            if (fail) throw new IllegalStateException();
            charges.incrementAndGet();
            keys.put(key, new Row(true));
            return 201;
        } catch (IllegalStateException e) {
            return 503;
        } finally {
            keys.remove(key, mine);
        }
    }

    public static void main(String[] a) throws Exception {
        try (var ex = Executors
                .newVirtualThreadPerTaskExecutor()) {
            var fs = new ArrayList<Future<Integer>>();
            for (int i = 0; i < 20; i++)
                fs.add(ex.submit(
                    () -> create("k1", false)));
            var by = new TreeMap<Integer, Integer>();
            for (var f : fs)
                by.merge(f.get(), 1, Integer::sum);
            System.out.println(by);
        }
        System.out.println("charges: " + charges);
        System.out.println("phase 2 fails: "
            + create("k2", true));
        System.out.println("retry, same key: "
            + create("k2", false));
        System.out.println("charges: " + charges);
    }
}
```

```output
{201=1, 409=19}
charges: 1
phase 2 fails: 503
retry, same key: 201
charges: 2
```

```notes
15 = "Phase 1: a short transaction, already committed."
26 = "Removes only if the row is still mine. Without it, the client gets 409 forever."
```

```go name=two_phases.go
package main

import (
	"fmt"
	"sync"
	"sync/atomic"
	"time"
)

type row struct{ done bool }

var (
	keys    sync.Map
	charges atomic.Int64
)

func create(key string, fail bool) int {
	mine := &row{}
	old, loaded := keys.LoadOrStore(key, mine)
	if loaded {
		if old.(*row).done {
			return 201
		}
		return 409
	}
	defer keys.CompareAndDelete(key, mine)
	time.Sleep(50 * time.Millisecond) // PSP, no transaction
	if fail {
		return 503
	}
	charges.Add(1)
	keys.Store(key, &row{done: true})
	return 201
}

func main() {
	codes := make(chan int, 20)
	var wg sync.WaitGroup
	for range 20 {
		wg.Go(func() { codes <- create("k1", false) })
	}
	wg.Wait()
	close(codes)
	by := map[int]int{}
	for c := range codes {
		by[c]++
	}
	fmt.Println(by)
	fmt.Println("charges:", charges.Load())
	fmt.Println("phase 2 fails:", create("k2", true))
	fmt.Println("retry, same key:", create("k2", false))
	fmt.Println("charges:", charges.Load())
}
```

```output
map[201:1 409:19]
charges: 1
phase 2 fails: 503
retry, same key: 201
charges: 2
```

```notes
19 = "Phase 1: short, already committed."
26 = "Removes only my row, on every return; else 409 forever."
```

```python name=two_phases.py
import asyncio
from collections import Counter
from dataclasses import dataclass


@dataclass(frozen=True)
class Row:
    done: bool


keys: dict[str, Row] = {}
charges = 0


async def create(key: str, fail: bool) -> int:
    global charges
    mine = Row(done=False)
    old = keys.setdefault(key, mine)
    if old is not mine:
        return 201 if old.done else 409
    try:
        await asyncio.sleep(0.05)  # PSP call, no transaction
        if fail:
            raise ConnectionError("PSP down")
        charges += 1
        keys[key] = Row(done=True)
        return 201
    except ConnectionError:
        return 503
    finally:
        if keys.get(key) is mine:
            del keys[key]


async def main() -> None:
    codes = await asyncio.gather(
        *(create("k1", False) for _ in range(20)))
    print(dict(sorted(Counter(codes).items())))
    print("charges:", charges)
    print("phase 2 fails:", await create("k2", True))
    print("retry, same key:", await create("k2", False))
    print("charges:", charges)


asyncio.run(main())
```

```output
{201: 1, 409: 19}
charges: 1
phase 2 fails: 503
retry, same key: 201
charges: 2
```

```notes
18 = "Phase 1: a short transaction, already committed. There is no `await` before it, so no other task gets in between."
30 = "Deletes only if the row is still mine and unfinished. Without it, the client gets 409 forever."
```

```typescript name=duas-fases.ts
import { setTimeout as sleep } from "node:timers/promises";

const keys = new Map<string, "IN_PROGRESS" | "DONE">();
let charges = 0;
let pspDown = false;

async function callPsp(): Promise<boolean> {
  await sleep(5);
  return !pspDown;
}

async function create(key: string): Promise<number> {
  // phase 1: atomic on one thread, no await inside
  if (keys.has(key)) {
    return keys.get(key) === "DONE" ? 201 : 409;
  }
  keys.set(key, "IN_PROGRESS");
  // between: the provider call, no transaction open
  if (!(await callPsp())) {
    keys.delete(key); // free the key so a retry can run
    return 503;
  }
  // phase 2: charge + outbox + DONE, one commit
  charges++;
  keys.set(key, "DONE");
  return 201;
}

const clicks = Array.from({ length: 20 }, () => create("k1"));
const count: Record<number, number> = {};
for (const status of await Promise.all(clicks)) {
  count[status] = (count[status] ?? 0) + 1;
}
console.log(count);
console.log("charges:", charges);

pspDown = true;
console.log("phase 2 fails:", await create("k2"));
pspDown = false;
console.log("retry, same key:", await create("k2"));
console.log("charges:", charges);
```

```output
{ '201': 1, '409': 19 }
charges: 1
phase 2 fails: 503
retry, same key: 201
charges: 2
```

```notes
14 = "No `await` between the check and the write, so no other request runs in between. This holds inside one process only."
20 = "A failed call must not leave the key stuck."
```

```kotlin name=two_phases.kt
import java.io.IOException
import java.util.concurrent.ConcurrentHashMap
import kotlinx.coroutines.*

class Row(val done: Boolean)

val keys = ConcurrentHashMap<String, Row>()
var charges = 0

suspend fun create(key: String, fail: Boolean): Int {
    val mine = Row(done = false)
    val old = keys.putIfAbsent(key, mine)
    if (old != null) return if (old.done) 201 else 409
    return try {
        delay(50) // PSP call, no transaction
        if (fail) throw IOException("PSP down")
        charges++
        keys[key] = Row(done = true)
        201
    } catch (e: IOException) {
        503
    } finally {
        keys.remove(key, mine)
    }
}

fun main() = runBlocking {
    val codes = List(20) { async { create("k1", false) } }
        .awaitAll()
    println(codes.groupingBy { it }.eachCount().toSortedMap())
    println("charges: $charges")
    println("phase 2 fails: ${create("k2", true)}")
    println("retry, same key: ${create("k2", false)}")
    println("charges: $charges")
}
```

```output
{201=1, 409=19}
charges: 1
phase 2 fails: 503
retry, same key: 201
charges: 2
```

```notes
12 = "Phase 1: already committed."
23 = "Removes only my row."
```

# Prove it against real PostgreSQL

- I test against PostgreSQL in Testcontainers because ON CONFLICT and locking are database behavior; H2 can pass while production fails.
- Twenty tasks with one key, released by a latch; I assert one row, not how many 409s.
- I watched the test fail against the naive check-then-insert before trusting it.

## ideia.md

```md
# Prove it against the real database
I test with PostgreSQL in Testcontainers, not H2: ON CONFLICT, unique keys under concurrency and the migrations are PostgreSQL behavior.
In Spring Boot, `@ServiceConnection` wires the container to the DataSource with one annotation.
The test: 20 concurrent threads, one key, released by a latch; then count the rows in the database.
I assert the invariant (one row, one charge id), not how many 409s: that depends on timing.
Then I make the test fail on the naive version. A test I never saw fail proves nothing.
What broke, with the numbers, goes in docs/diario.md: that is the interview story.
```

```notes
3 = "The container URL, user and password become the DataSource. The container is reused across classes."
5 = "Whoever arrives after the first finished gets a replay, not 409."
```

```go name=ideia.go
// Prove it against the real database
package main

// I test with PostgreSQL in Testcontainers, not a fake:
// ON CONFLICT, unique keys under concurrency and the
// migrations are PostgreSQL behavior.
// In testcontainers-go, postgres.Run starts the
// container and ConnectionString gives pgx the address.
// The test: 20 goroutines, one key, released by closing
// a channel; then count the rows in the database.
// I assert the invariant (one row, one charge id),
// not how many 409s: that depends on timing.
// Then I make the test fail on the naive version.
// A test I never saw fail proves nothing.
// What broke, with the numbers,
// goes in docs/diario.md:
// that is the interview story.
```

```notes
7 = "Start it once, in TestMain."
12 = "Late arrivals get a replay."
```

```python name=ideia.md
# Prove it against the real database
I test with PostgreSQL in Testcontainers, not SQLite: ON CONFLICT, unique keys under concurrency and the migrations are PostgreSQL behavior.
In pytest, a session-scoped fixture starts the container, and the app gets its URL from it.
The test: 20 concurrent threads, one key, released together by a barrier; then count the rows in the database.
I assert the invariant (one row, one charge id), not how many 409s: that depends on timing.
Then I make the test fail on the naive version. A test I never saw fail proves nothing.
What broke, with the numbers, goes in docs/diario.md: that is the interview story.
```

```notes
3 = "`PostgresContainer` comes from the `testcontainers` package; override the FastAPI dependency that opens the session."
5 = "Whoever arrives after the first finished gets a replay, not 409."
```

```typescript name=ideia.md
# Prove it against the real database
I test with PostgreSQL in Testcontainers, not an in-memory stand-in: ON CONFLICT, unique keys under concurrency and the migrations are PostgreSQL behavior.
`PostgreSqlContainer` starts it, and the app gets its connection URL.
The test: 20 concurrent requests, one key, sent together; then count the rows in the database.
I assert the invariant (one row, one charge id), not how many 409s: that depends on timing.
Then I make the test fail on the naive version. A test I never saw fail proves nothing.
What broke, with the numbers, goes in docs/diario.md: that is the interview story.
```

```notes
3 = "It comes from `@testcontainers/postgresql`; `getConnectionUri()` goes to `new pg.Pool`."
5 = "Whoever arrives after the first finished gets a replay, not 409."
```

```kotlin name=ideia.md
# Prove it against the real database
I test with PostgreSQL in Testcontainers, not H2: ON CONFLICT, unique keys under concurrency and the migrations are PostgreSQL behavior.
Exposed connects to the container's URL.
The test: 20 concurrent threads, one key, released by a latch; then count the rows in the database.
I assert the invariant (one row, one charge id), not how many 409s: that depends on timing.
Then I make the test fail on the naive version. A test I never saw fail proves nothing.
What broke, with the numbers, goes in docs/diario.md: that is the interview story.
```

```notes
3 = "`PostgreSQLContainer` is Java, called from Kotlin."
```

```panel
kind = "list"
title = "Interleaving varies, the invariant does not"
items = [
  "Can assert: 1 row, 1 charge id.",
  "Cannot assert: the exact number of 409s.",
]
```

## VerFalhar.java

```java
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.function.Consumer;

public class VerFalhar {
    static int run(Consumer<AtomicInteger> op)
            throws Exception {
        var rows = new AtomicInteger();
        var go = new CountDownLatch(1);
        try (var ex = Executors
                .newVirtualThreadPerTaskExecutor()) {
            for (int i = 0; i < 20; i++)
                ex.submit(() -> {
                    go.await(); // all leave together
                    op.accept(rows);
                    return null;
                });
            go.countDown();
        }
        return rows.get();
    }

    public static void main(String[] a) throws Exception {
        var m1 = new ConcurrentHashMap<String, Boolean>();
        int n = run(rows -> {
            if (!m1.containsKey("k")) { // check...
                pause(); // the race window
                m1.put("k", true); // ...then insert
                rows.incrementAndGet();
            }
        });
        System.out.println(n > 1
            ? "naive: duplicates found"
            : "naive: no duplicate");

        var m2 = new ConcurrentHashMap<String, Boolean>();
        int r = run(rows -> {
            if (m2.putIfAbsent("k", true) == null)
                rows.incrementAndGet();
        });
        System.out.println("atomic: rows=" + r);
    }

    static void pause() {
        try { Thread.sleep(20); }
        catch (InterruptedException e) { }
    }
}
```

```output
naive: duplicates found
atomic: rows=1
```

```notes
15 = "All wait here and leave together. Without it, the first finish before the last start."
27 = "This is the existsByKey + save from chapter 2."
```

```go name=see_it_fail.go
package main

import (
	"fmt"
	"sync"
	"sync/atomic"
	"time"
)

func run(op func(rows *atomic.Int64)) int64 {
	var rows atomic.Int64
	start := make(chan struct{})
	var wg sync.WaitGroup
	for range 20 {
		wg.Go(func() {
			<-start // all leave together
			op(&rows)
		})
	}
	close(start)
	wg.Wait()
	return rows.Load()
}

func main() {
	var naive, safe sync.Map
	n := run(func(rows *atomic.Int64) {
		if _, ok := naive.Load("k"); !ok { // check...
			time.Sleep(20 * time.Millisecond) // the window
			naive.Store("k", true)            // ...then insert
			rows.Add(1)
		}
	})
	if n > 1 {
		fmt.Println("naive: duplicates found")
	} else {
		fmt.Println("naive: no duplicate")
	}

	r := run(func(rows *atomic.Int64) {
		if _, ok := safe.LoadOrStore("k", true); !ok {
			rows.Add(1)
		}
	})
	fmt.Println("atomic: rows =", r)
}
```

```output
naive: duplicates found
atomic: rows = 1
```

```notes
16 = "All wait here and leave together."
28 = "SELECT then INSERT of chapter 2: the pair is unsafe."
```

```python name=see_it_fail.py
import threading
import time
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor


def run(operation: Callable[[list[int]], None]) -> int:
    rows: list[int] = []
    gate = threading.Barrier(20)

    def worker() -> None:
        gate.wait()  # all leave together
        operation(rows)

    with ThreadPoolExecutor(max_workers=20) as pool:
        for _ in range(20):
            pool.submit(worker)
    return len(rows)


naive_keys: dict[str, object] = {}


def naive(rows: list[int]) -> None:
    if "k" not in naive_keys:  # check...
        time.sleep(0.02)  # the race window
        naive_keys["k"] = True  # ...then insert
        rows.append(1)


safe_keys: dict[str, object] = {}


def atomic(rows: list[int]) -> None:
    mine = object()
    if safe_keys.setdefault("k", mine) is mine:
        rows.append(1)


print("naive: duplicates found" if run(naive) > 1
      else "naive: no duplicate")
print(f"atomic: rows={run(atomic)}")
```

```output
naive: duplicates found
atomic: rows=1
```

```notes
12 = "All wait here and leave together. Without it, the first finish before the last start."
25 = "This is the lookup followed by the insert from chapter 2."
```

```typescript name=ver-falhar.ts
import { setTimeout as sleep } from "node:timers/promises";

// each request checks the key, then saves it
async function naive(seen: Set<string>): Promise<number> {
  if (seen.has("k1")) return 0;
  await sleep(1); // the database round trip
  seen.add("k1");
  return 1; // one row written
}

// check and write in one step, like ON CONFLICT
async function atomic(seen: Set<string>): Promise<number> {
  const before = seen.size;
  seen.add("k1");
  const wrote = seen.size - before;
  await sleep(1);
  return wrote;
}

type Create = (seen: Set<string>) => Promise<number>;

async function fire(create: Create): Promise<number> {
  const seen = new Set<string>();
  const calls = Array.from({ length: 20 }, () => create(seen));
  const rows = await Promise.all(calls);
  return rows.reduce((sum, n) => sum + n, 0);
}

const dirty = (await fire(naive)) > 1;
console.log(dirty
  ? "naive: duplicates found" : "naive: ok");
const single = await fire(atomic);
console.log(`atomic: rows=${single}`);
```

```output
naive: duplicates found
atomic: rows=1
```

```notes
6 = "Every request checks before any of them writes."
13 = "No `await` until the write is done: one step, as far as other requests can tell."
```

```kotlin name=see_it_fail.kt
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CountDownLatch
import java.util.concurrent.atomic.AtomicInteger
import kotlin.concurrent.thread

fun race(op: (AtomicInteger) -> Unit): Int {
    val rows = AtomicInteger()
    val gate = CountDownLatch(1)
    val all = List(20) {
        thread {
            gate.await() // all leave together
            op(rows)
        }
    }
    gate.countDown()
    all.forEach { it.join() }
    return rows.get()
}

fun main() {
    val m1 = ConcurrentHashMap<String, Boolean>()
    val n = race { rows ->
        if (!m1.containsKey("k")) { // check...
            Thread.sleep(20) // the race window
            m1["k"] = true // ...then insert
            rows.incrementAndGet()
        }
    }
    println(
        if (n > 1) "naive: duplicates found"
        else "naive: no duplicate")

    val m2 = ConcurrentHashMap<String, Boolean>()
    val r = race { rows ->
        if (m2.putIfAbsent("k", true) == null)
            rows.incrementAndGet()
    }
    println("atomic: rows=$r")
}
```

```output
naive: duplicates found
atomic: rows=1
```

```notes
11 = "All leave together."
23 = "Chapter 2's lookup, then insert."
```

## incidente-ci.log

{{quiz:c4-incident-1}}

# Deeper: Spring Boot 4 and what the interviewer digs

- Boot 4 split auto-configuration into modules: without spring-boot-starter-flyway, the library is on the classpath but nothing runs it.
- Flyway owns the schema; Hibernate only validates.
- I answer what changed in Boot 4 with the thing that bit me, not a list.

## incidente-flyway.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# What changed in Boot 4, with one story
Auto-configuration is modular now: one module and one starter per technology.
Flyway needs `spring-boot-starter-flyway`, plus `flyway-database-postgresql`. `flyway-core` alone is just a jar.
Underneath: Spring Framework 7, Jakarta EE 11, Jackson 3. New: `RestTestClient`, `@Retryable` and `@ConcurrencyLimit` in the core.
Flyway owns the schema; Hibernate only validates (`ddl-auto: validate`).
`problemdetails.enabled=true` changes only the errors **MVC** (Model-View-Controller) handles itself; `@RestControllerAdvice` keeps the domain exceptions.
In an interview, answer with the thing that bit you, not a list.
```

```panel
kind = "table"
title = "Boot 3 → Boot 4"
header = ["Boot 3", "Boot 4"]
rows = [
  ["flyway-core", "spring-boot-starter-flyway"],
  ["TestRestTemplate / WebTestClient", "RestTestClient"],
  ["Resilience4j for simple retry", "@Retryable in the core"],
]
```

# Deeper: upgrades, migrations and what the interviewer digs {track=go}

- The go line in go.mod picks the language version and the runtime defaults: a newer toolchain alone does not switch them on.
- SQL files embedded with go:embed are only bytes: the code must apply them before the server listens.
- I answer what changed in an upgrade with the thing that bit me, not a list.

## incidente-lembretes.log

{{quiz:c5-incident-3}}

## ideia.md

```md
# What changed in an upgrade, with one story
The `go` line in go.mod decides the language version and the runtime defaults of the module. A newer toolchain or image alone keeps the old ones.
Since Go 1.22, each iteration of a `for` loop has its own variable. With an older `go` line, closures made in the loop still share one.
`//go:embed migrations/*.sql` puts the SQL files inside the binary, as an `embed.FS`. Nothing runs them by itself: at startup, apply in order the ones not yet recorded in a version table.
With several replicas, take a PostgreSQL advisory lock (`pg_advisory_lock`) before migrating.
In an interview, answer with the thing that bit you, not a list.
```

```panel
kind = "table"
title = "What an upgrade does not change by itself"
header = ["You changed", "Still the same"]
rows = [
  ["the image to golang:1.27", "the go line in go.mod"],
  ["the go line in go.mod", "module versions in require"],
  ["a file in migrations/", "the database, until code applies it"],
]
```

# Deeper: upgrades, Alembic and what the interviewer digs {track=python}

- Pydantic 2 is a rewrite: names and validation rules changed, so old payloads need tests.
- Alembic keeps the schema history in versioned scripts; SQLAlchemy models alone do not change an existing database.
- I answer what changed in an upgrade with the thing that bit me, not a list.

## incidente-alembic.log

{{quiz:c5-incident-2}}

## ideia.md

```md
# Upgrades that bite, with one story
Pydantic 2 changes rules and names: `.dict()` became `model_dump()`.
In FastAPI, `lifespan` replaces the deprecated `on_event`.
**Alembic** keeps one script per schema change; `alembic upgrade head` applies the pending ones.
`alembic revision --autogenerate` compares models and database and writes a draft: read it before using it.
In an interview, answer with the thing that bit you, not a list.
```

```panel
kind = "table"
title = "Pydantic 1 → 2"
header = ["Pydantic 1", "Pydantic 2"]
rows = [
  [".dict()", "model_dump()"],
  ["@validator", "@field_validator"],
  ["orm_mode", "from_attributes"],
  ["BaseSettings in pydantic", "the pydantic-settings package"],
]
```

# Deeper: types at runtime and what the interviewer digs {track=js-ts}

- Node 26 runs a .ts file by erasing the types: nothing is checked there, so type checking is a separate CI step.
- Node only erases: TypeScript syntax that would need new JavaScript makes it refuse the file.
- At runtime the body is whatever the client sent: give each route a JSON Schema.
- A validator has options of its own: send a bad body and look at what the handler gets.

## incidente-ts.log

{{quiz:c5-incident-4}}

## ideia.md

```md
# Types are gone, data is not
Node 26 runs a `.ts` file by stripping the types: none of them is checked while it runs.
`tsc` and Node answer different questions, so **CI** (Continuous Integration) runs `tsc --noEmit` too.
A type on the request body is a promise nobody checks. A JSON Schema on the route is checked on every request.
By default Fastify's validator edits what it validates. Send it wrong values in a test and read what the handler really gets.
In an interview, answer with the thing that bit you, not a list.
```

```panel
kind = "table"
title = "Who looks at the types"
header = ["Step", "What it does with types"]
rows = [
  ["the editor and `tsc`", "checks them"],
  ["Node running a .ts file", "erases them"],
  ["a JSON Schema on the route", "checks the data, at runtime"],
]
```

# Deeper: swapping libraries and what the interviewer digs {track=kotlin}

- A library swap is an upgrade too: the new one has its own defaults, so compare real bodies before and after.
- Ktor runs no migrations for you: call Flyway yourself, before the server starts.
- I answer what changed in an upgrade with the thing that bit me, not a list.

## incidente-json.log

{{quiz:c5-incident-5}}

## ideia.md

```md
# What changed in a swap, with one story
Moving from Jackson to kotlinx.serialization can keep the classes and still change the rules.
What `Json` writes and what it accepts are settings, such as `encodeDefaults`, `ignoreUnknownKeys` and `explicitNulls`.
Ktor's `json()` and a `Json { }` of your own do not start from the same settings.
Exposed 1.0 moved its packages to `org.jetbrains.exposed.v1`.
**Flyway** owns the schema, and Ktor's `embeddedServer` does not call it for you.
In an interview, answer with the thing that bit you, not a list.
```

```panel
kind = "table"
title = "Check before and after a swap"
header = ["What", "How"]
rows = [
  ["response bodies", "save real ones and diff them"],
  ["requests of old clients", "replay them on the new code"],
  ["the database schema", "migrate a copy first"],
]
```
