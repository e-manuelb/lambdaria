+++
title = "Transactions, ACID and isolation"
npc = "Clerk Tibúrcio"
hello = [
  "Everything recorded here goes first into my logbook, in ink. If the candle goes out, the book saves me.",
  "Now, two scribes touching the same balance at the same time... only the right isolation holds that.",
]
after = "Reading, deciding and writing with separate hands loses deposits. Put the rule in the UPDATE itself."

[techniques.atomic-update]
name = "Rule inside the UPDATE"
desc = "In SQL's UPDATE, balance = balance + x or WHERE balance >= :amount makes the database decide on the newest version, in READ COMMITTED; check the affected rows."

[techniques.optimistic-lock]
name = "Version in WHERE"
desc = "The UPDATE only goes through if the version is still the one read; 0 rows is a conflict, and the application rereads and decides again (in JPA, @Version)."

[techniques.serializable-retry]
name = "SERIALIZABLE with retry"
desc = "A rule that depends on several rows (write skew) is only stopped by SERIALIZABLE; error 40001 asks you to repeat the whole transaction."
+++

# All or nothing: the log saves you

- A and D come from the log written before the data: COMMIT only answers after the WAL's fsync.
- C is what I declared in the schema; a business rule without a constraint is mine.
- Without a transaction, each command commits alone, and a crash in the middle splits the money.

## ideia.md

```md
# All or nothing: the log saves you
Registry office: everything goes in ink into the logbook before it moves to the index cards.
**ACID** (Atomicity, Consistency, Isolation, Durability) are four promises.
**A and D** come from the **WAL** (Write-Ahead Log): the change goes to the log before the data pages.
**I** is configurable: the subject of chapter 2.
**C** is only what you declared: primary key, foreign key, UNIQUE, CHECK, NOT NULL.
Without a transaction (autocommit), each UPDATE is a transaction.
```

```notes
4 = "COMMIT waits for the log's fsync, not the pages'. After a crash, the database replays the log and ignores what has no COMMIT."
6 = "CHECK (balance >= 0) becomes a database rule. Without it, \"balance never negative\" lives only in your code, and depends on isolation."
```

```panel
kind = "flow"
title = "The path of a COMMIT"
steps = [
  "UPDATE",
  "COMMIT",
  "log fsync",
  "OK to client",
  "data pages",
]
```

## WalAtomicity.java

```java
import java.util.*;

public class WalAtomicity {
    // type: UPDATE (account = value) or COMMIT
    record LogEntry(int tx, String type,
                    String account, int value) {}

    static class Bank {
        Map<String, Integer> disk =
            new TreeMap<>(Map.of("ana", 100,
                                 "bia", 100));
        Map<String, Integer> memory =
            new TreeMap<>(disk);
        List<LogEntry> logMem = new ArrayList<>();
        List<LogEntry> logOnDisk = new ArrayList<>();

        void update(int tx, String a, int v) {
            logMem.add(new LogEntry(tx, "UPDATE", a, v));
            memory.put(a, v); // the page comes later
        }
        void commit(int tx) {
            logMem.add(new LogEntry(tx, "COMMIT", "", 0));
            logOnDisk.addAll(logMem); // log fsync
            logMem.clear();
        }
        void crash() { memory.clear(); logMem.clear(); }
        void recover() {
            var ok = new HashSet<Integer>();
            for (var r : logOnDisk)
                if (r.type().equals("COMMIT"))
                    ok.add(r.tx());
            memory.putAll(disk);
            for (var r : logOnDisk)
                if (r.type().equals("UPDATE")
                        && ok.contains(r.tx()))
                    memory.put(r.account(), r.value());
        }
    }

    public static void main(String[] args) {
        var b1 = new Bank();
        b1.update(1, "ana", 70);
        b1.crash(); b1.recover();
        System.out.println("before COMMIT: "
            + b1.memory);

        var b2 = new Bank();
        b2.update(2, "ana", 70);
        b2.update(2, "bia", 130);
        b2.commit(2);
        System.out.println("disk at crash: "
            + b2.disk);
        b2.crash(); b2.recover();
        System.out.println("after COMMIT: "
            + b2.memory);

        var b3 = new Bank(); // autocommit
        b3.update(3, "ana", 70); b3.commit(3);
        b3.crash(); b3.recover(); // bia never ran
        int total = b3.memory.get("ana")
            + b3.memory.get("bia");
        System.out.println("autocommit: " + b3.memory
            + " total " + total);
    }
}
```

```output
before COMMIT: {ana=100, bia=100}
disk at crash: {ana=100, bia=100}
after COMMIT: {ana=70, bia=130}
autocommit: {ana=70, bia=100} total 170
```

```notes
23 = "Durability: COMMIT's OK only goes out after this."
27 = "Atomicity: only transactions with a COMMIT in the log are replayed. The rest vanishes entirely."
```

```python name=wal_atomicity.py
from typing import NamedTuple

class LogEntry(NamedTuple):
    tx: int
    kind: str  # UPDATE (account = value) or COMMIT
    account: str = ""
    value: int = 0

class Bank:
    def __init__(self):
        self.disk = {"ana": 100, "bia": 100}
        self.memory = dict(self.disk)
        self.log_mem, self.log_on_disk = [], []

    def update(self, tx, account, value):
        self.log_mem.append(
            LogEntry(tx, "UPDATE", account, value))
        self.memory[account] = value  # page comes later

    def commit(self, tx):
        self.log_mem.append(LogEntry(tx, "COMMIT"))
        self.log_on_disk += self.log_mem  # log fsync
        self.log_mem.clear()

    def crash(self):
        self.memory.clear()
        self.log_mem.clear()

    def recover(self):
        ok = {r.tx for r in self.log_on_disk
              if r.kind == "COMMIT"}
        self.memory = dict(self.disk)
        for r in self.log_on_disk:
            if r.kind == "UPDATE" and r.tx in ok:
                self.memory[r.account] = r.value

b1 = Bank()
b1.update(1, "ana", 70)
b1.crash()
b1.recover()
print(f"before COMMIT: {b1.memory}")

b2 = Bank()
b2.update(2, "ana", 70)
b2.update(2, "bia", 130)
b2.commit(2)
print(f"disk at crash: {b2.disk}")
b2.crash()
b2.recover()
print(f"after COMMIT: {b2.memory}")

b3 = Bank()  # autocommit
b3.update(3, "ana", 70)
b3.commit(3)
b3.crash()
b3.recover()  # bia never ran
total = sum(b3.memory.values())
print(f"autocommit: {b3.memory} total {total}")
```

```output
before COMMIT: {'ana': 100, 'bia': 100}
disk at crash: {'ana': 100, 'bia': 100}
after COMMIT: {'ana': 70, 'bia': 130}
autocommit: {'ana': 70, 'bia': 100} total 170
```

```notes
24 = "Durability: COMMIT's OK only goes out after this."
32 = "Atomicity: only transactions with a COMMIT in the log are replayed. The rest vanishes entirely."
```

```go name=wal_atomicity.go
package main

import (
	"fmt"
	"maps"
)

// Kind: UPDATE (account = value) or COMMIT
type Entry struct {
	Tx      int
	Kind    string
	Account string
	Value   int
}

type Bank struct {
	disk, memory   map[string]int
	logMem, logOnD []Entry
}

func newBank() *Bank {
	disk := map[string]int{"ana": 100, "bia": 100}
	return &Bank{disk: disk, memory: maps.Clone(disk)}
}

func (b *Bank) update(tx int, account string, v int) {
	b.logMem = append(b.logMem, Entry{tx, "UPDATE", account, v})
	b.memory[account] = v // the page comes later
}

func (b *Bank) commit(tx int) {
	b.logMem = append(b.logMem, Entry{Tx: tx, Kind: "COMMIT"})
	b.logOnD = append(b.logOnD, b.logMem...) // log fsync
	b.logMem = nil
}

func (b *Bank) crash() {
	clear(b.memory)
	b.logMem = nil
}

func (b *Bank) recover() {
	ok := map[int]bool{}
	for _, e := range b.logOnD {
		if e.Kind == "COMMIT" {
			ok[e.Tx] = true
		}
	}
	maps.Copy(b.memory, b.disk)
	for _, e := range b.logOnD {
		if e.Kind == "UPDATE" && ok[e.Tx] {
			b.memory[e.Account] = e.Value
		}
	}
}

func main() {
	b1 := newBank()
	b1.update(1, "ana", 70)
	b1.crash()
	b1.recover()
	fmt.Println("before COMMIT:", b1.memory)

	b2 := newBank()
	b2.update(2, "ana", 70)
	b2.update(2, "bia", 130)
	b2.commit(2)
	fmt.Println("disk at crash:", b2.disk)
	b2.crash()
	b2.recover()
	fmt.Println("after COMMIT:", b2.memory)

	b3 := newBank() // autocommit
	b3.update(3, "ana", 70)
	b3.commit(3)
	b3.crash()
	b3.recover() // bia never ran
	total := b3.memory["ana"] + b3.memory["bia"]
	fmt.Println("autocommit:", b3.memory, "total", total)
}
```

```output
before COMMIT: map[ana:100 bia:100]
disk at crash: map[ana:100 bia:100]
after COMMIT: map[ana:70 bia:130]
autocommit: map[ana:70 bia:100] total 170
```

```notes
33 = "Durability: COMMIT's OK only goes out after this."
42 = "Atomicity: only transactions with a COMMIT in the log are replayed. The rest vanishes entirely."
```

```typescript name=wal-atomicity.ts
// type: UPDATE (account = value) or COMMIT
type LogEntry =
  | { tx: number; type: "UPDATE"; account: string; value: number }
  | { tx: number; type: "COMMIT" };

class Bank {
  disk = new Map([["ana", 100], ["bia", 100]]);
  memory = new Map(this.disk);
  logMem: LogEntry[] = [];
  logOnDisk: LogEntry[] = [];

  update(tx: number, c: string, v: number): void {
    this.logMem.push(
      { tx, type: "UPDATE", account: c, value: v });
    this.memory.set(c, v); // the page comes later
  }
  commit(tx: number): void {
    this.logMem.push({ tx, type: "COMMIT" });
    this.logOnDisk.push(...this.logMem); // log fsync
    this.logMem = [];
  }
  crash(): void {
    this.memory.clear();
    this.logMem = [];
  }
  recover(): void {
    const ok = new Set<number>();
    for (const r of this.logOnDisk)
      if (r.type === "COMMIT") ok.add(r.tx);
    this.memory = new Map(this.disk);
    for (const r of this.logOnDisk)
      if (r.type === "UPDATE" && ok.has(r.tx))
        this.memory.set(r.account, r.value);
  }
}

const show = (m: Map<string, number>): string =>
  JSON.stringify(Object.fromEntries(m));

const b1 = new Bank();
b1.update(1, "ana", 70);
b1.crash();
b1.recover();
console.log(`before COMMIT: ${show(b1.memory)}`);

const b2 = new Bank();
b2.update(2, "ana", 70);
b2.update(2, "bia", 130);
b2.commit(2);
console.log(`disk at crash: ${show(b2.disk)}`);
b2.crash();
b2.recover();
console.log(`after COMMIT: ${show(b2.memory)}`);

const b3 = new Bank(); // autocommit
b3.update(3, "ana", 70);
b3.commit(3);
b3.crash();
b3.recover(); // bia never ran
const total = [...b3.memory.values()]
  .reduce((s, v) => s + v, 0);
console.log(`autocommit: ${show(b3.memory)} total ${total}`);
```

```output
before COMMIT: {"ana":100,"bia":100}
disk at crash: {"ana":100,"bia":100}
after COMMIT: {"ana":70,"bia":130}
autocommit: {"ana":70,"bia":100} total 170
```

```notes
19 = "Durability: COMMIT's OK only goes out after this."
29 = "Atomicity: only transactions with a COMMIT in the log are replayed. The rest vanishes entirely."
```

```kotlin name=wal_atomicity.kt
sealed interface Entry {
    val tx: Int
}
data class Update(
    override val tx: Int, val account: String, val value: Int,
) : Entry
data class Commit(override val tx: Int) : Entry

class Bank {
    val disk = sortedMapOf("ana" to 100, "bia" to 100)
    val memory = disk.toSortedMap()
    private val logInMemory = mutableListOf<Entry>()
    private val logOnDisk = mutableListOf<Entry>()

    fun update(tx: Int, account: String, value: Int) {
        logInMemory += Update(tx, account, value)
        memory[account] = value // the page comes later
    }

    fun commit(tx: Int) {
        logInMemory += Commit(tx)
        logOnDisk += logInMemory // log fsync
        logInMemory.clear()
    }

    fun crash() {
        memory.clear()
        logInMemory.clear()
    }

    fun recover() {
        val committed = logOnDisk.filterIsInstance<Commit>()
            .map { it.tx }.toSet()
        memory.putAll(disk)
        logOnDisk.filterIsInstance<Update>()
            .filter { it.tx in committed }
            .forEach { memory[it.account] = it.value }
    }
}

fun main() {
    val first = Bank()
    first.update(1, "ana", 70)
    first.crash()
    first.recover()
    println("before COMMIT: ${first.memory}")

    val second = Bank()
    second.update(2, "ana", 70)
    second.update(2, "bia", 130)
    second.commit(2)
    println("disk at crash: ${second.disk}")
    second.crash()
    second.recover()
    println("after COMMIT: ${second.memory}")

    val third = Bank() // autocommit
    third.update(3, "ana", 70)
    third.commit(3)
    third.crash()
    third.recover() // bia never ran
    val total = third.memory.values.sum()
    println("autocommit: ${third.memory} total $total")
}
```

```output
before COMMIT: {ana=100, bia=100}
disk at crash: {ana=100, bia=100}
after COMMIT: {ana=70, bia=130}
autocommit: {ana=70, bia=100} total 170
```

```notes
22 = "The `COMMIT` returns only after the log is on disk; the data page can wait."
```

```php name=wal_atomicity.php
<?php

declare(strict_types=1);

final readonly class LogEntry
{
    public function __construct(public int $tx,
        public string $type, public string $account = "",
        public int $value = 0) {}
}

final class Bank
{
    /** @var array<string, int> */
    public array $disk = ["ana" => 100, "bia" => 100];
    /** @var array<string, int> */
    public array $memory = ["ana" => 100, "bia" => 100];
    /** @var list<LogEntry> */
    private array $logInMemory = [];
    /** @var list<LogEntry> */
    private array $logOnDisk = [];

    public function update(int $tx, string $account, int $v): void
    {
        $this->logInMemory[] =
            new LogEntry($tx, "UPDATE", $account, $v);
        $this->memory[$account] = $v; // the page comes later
    }

    public function commit(int $tx): void
    {
        $this->logInMemory[] = new LogEntry($tx, "COMMIT");
        array_push($this->logOnDisk, ...$this->logInMemory);
        $this->logInMemory = []; // log fsync done
    }

    public function crashAndRecover(): void
    {
        $this->logInMemory = [];
        $this->memory = $this->disk; // an array is copied
        $committed = [];
        foreach ($this->logOnDisk as $r) {
            if ($r->type === "COMMIT") {
                $committed[$r->tx] = true;
            }
        }
        foreach ($this->logOnDisk as $r) {
            if ($r->type === "UPDATE" && isset($committed[$r->tx])) {
                $this->memory[$r->account] = $r->value;
            }
        }
    }
}

$first = new Bank();
$first->update(1, "ana", 70);
$first->crashAndRecover();
echo "before COMMIT: ", json_encode($first->memory), "\n";

$second = new Bank();
$second->update(2, "ana", 70);
$second->update(2, "bia", 130);
$second->commit(2);
echo "disk at crash: ", json_encode($second->disk), "\n";
$second->crashAndRecover();
echo "after COMMIT: ", json_encode($second->memory), "\n";

$third = new Bank(); // autocommit
$third->update(3, "ana", 70);
$third->commit(3);
$third->crashAndRecover(); // bia never ran
echo "autocommit: ", json_encode($third->memory),
    " total ", array_sum($third->memory), "\n";
```

```output
before COMMIT: {"ana":100,"bia":100}
disk at crash: {"ana":100,"bia":100}
after COMMIT: {"ana":70,"bia":130}
autocommit: {"ana":70,"bia":100} total 170
```

```notes
33 = "Durability: COMMIT's OK only goes out after this."
40 = "A PHP array is a value: this makes a copy of the disk, and writing to memory leaves the disk alone."
```

## incidente-autocommit.log

{{quiz:c1-incident-1}}

# What each level lets through

- With MVCC each transaction reads from its own snapshot, and readers don't block writers.
- READ COMMITTED takes the snapshot at each command; REPEATABLE READ, once, at the 1st command.
- Lost update passes in READ COMMITTED and becomes 40001 in REPEATABLE READ; only SERIALIZABLE stops write skew.
- In READ COMMITTED, SET balance = balance + x is safe: the UPDATE that waited reevaluates on the new version.

## ideia.md

```md
# What each level lets through
Perfect isolation would mean running one at a time. The weaker levels trade safety for speed.
**MVCC** (Multiversion Concurrency Control): the UPDATE creates a new version of the row.
Each transaction reads from its own **snapshot**, like the schedule copy taken in the morning. Readers don't block writers.
**READ COMMITTED**: a new snapshot at each command. **REPEATABLE READ**: one snapshot per transaction.
PostgreSQL's default is READ COMMITTED. The default is almost never the safest.
**SERIALIZABLE** is **SSI** (Serializable Snapshot Isolation): it aborts one with 40001.
```

```notes
5 = "That's why two reads in the same READ COMMITTED transaction can return different values."
6 = "Spring doesn't change this: @Transactional without isolation uses the database default."
7 = "Write skew: each transaction reads several rows, decides and changes a different row. With no contested row, only SSI notices."
```

```panel
kind = "table"
title = "Anomaly x level, in PostgreSQL 16"
caption = "READ UNCOMMITTED runs as READ COMMITTED. MySQL and Oracle behave differently under the same name."
header = ["Anomaly", "READ COMMITTED", "REPEATABLE READ", "SERIALIZABLE"]
rows = [
  ["dirty read", "no", "no", "no"],
  ["non-repeatable read", "yes", "no", "no"],
  ["lost update", "yes", "40001", "40001"],
  ["write skew", "yes", "yes", "40001"],
]
```

## TwoDeposits.java

```java
public class TwoDeposits {
    static int balance, version;

    static void reset() { balance = 100; version = 1; }

    // REPEATABLE READ: did the row change after
    // my snapshot? The database aborts with 40001.
    static String writeRR(int snapshot, int newValue) {
        if (version != snapshot) return "ERROR 40001";
        balance = newValue;
        version++;
        return "UPDATE 1";
    }

    public static void main(String[] args) {
        reset(); // READ COMMITTED, read and write
        int a = balance, b = balance; // both read 100
        balance = a + 30;  // A's deposit
        balance = b + 50;  // B writes over the 100
        System.out.println("RC read and write: " + balance);

        reset(); // UPDATE ... SET balance = balance + x
        balance = balance + 30;
        balance = balance + 50; // reevaluates the new version
        System.out.println("RC balance + x:    " + balance);

        reset(); // REPEATABLE READ, read and write
        int snapshotA = version, snapshotB = version;
        a = balance;
        b = balance;
        String ra = writeRR(snapshotA, a + 30);
        String rb = writeRR(snapshotB, b + 50);
        System.out.println("RR A: " + ra + ", B: " + rb);
        System.out.println("RR balance: " + balance
            + " (B repeats the whole transaction)");
    }
}
```

```output
RC read and write: 150
RC balance + x:    180
RR A: UPDATE 1, B: ERROR 40001
RR balance: 130 (B repeats the whole transaction)
```

```notes
19 = "B computed from the stale 100: the row lock only made B wait. A's deposit of 30 vanishes without an error."
24 = "In READ COMMITTED the database reevaluates on the new version. In REPEATABLE READ, this same line would also give 40001."
```

```python name=two_deposits.py
balance, version = 100, 1

def reset():
    global balance, version
    balance, version = 100, 1

# REPEATABLE READ: did the row change after
# my snapshot? The database aborts with 40001.
def write_rr(snapshot, new_value):
    global balance, version
    if version != snapshot:
        return "ERROR 40001"
    balance, version = new_value, version + 1
    return "UPDATE 1"

reset()  # READ COMMITTED, read and write
a = b = balance  # both read 100
balance = a + 30  # A's deposit
balance = b + 50  # B writes over the 100
print(f"RC read and write: {balance}")

reset()  # UPDATE ... SET balance = balance + x
balance = balance + 30
balance = balance + 50  # reevaluates the new version
print(f"RC balance + x:    {balance}")

reset()  # REPEATABLE READ, read and write
snapshot_a = snapshot_b = version
a = b = balance
ra = write_rr(snapshot_a, a + 30)
rb = write_rr(snapshot_b, b + 50)
print(f"RR A: {ra}, B: {rb}")
print(f"RR balance: {balance}"
      " (B repeats the whole transaction)")
```

```output
RC read and write: 150
RC balance + x:    180
RR A: UPDATE 1, B: ERROR 40001
RR balance: 130 (B repeats the whole transaction)
```

```notes
22 = "B computed from the stale 100: the row lock only makes B wait. A's deposit of 30 vanishes without an error."
27 = "In READ COMMITTED the database reevaluates on the new version. In REPEATABLE READ, this same line would also give 40001."
```

```go name=two_deposits.go
package main

import "fmt"

var balance, version int

func reset() { balance, version = 100, 1 }

// REPEATABLE READ: did the row change after
// my snapshot? The database aborts with 40001.
func writeRR(snapshot, newValue int) string {
	if version != snapshot {
		return "ERROR 40001"
	}
	balance = newValue
	version++
	return "UPDATE 1"
}

func main() {
	reset()                  // READ COMMITTED, read and write
	a, b := balance, balance // both read 100
	balance = a + 30         // A's deposit
	balance = b + 50         // B writes over the 100
	fmt.Println("RC read and write:", balance)

	reset() // UPDATE ... SET balance = balance + x
	balance = balance + 30
	balance = balance + 50 // reevaluates the new version
	fmt.Println("RC balance + x:   ", balance)

	reset() // REPEATABLE READ, read and write
	snapshotA, snapshotB := version, version
	a = balance
	b = balance
	ra := writeRR(snapshotA, a+30)
	rb := writeRR(snapshotB, b+50)
	fmt.Println("RR A: " + ra + ", B: " + rb)
	fmt.Println("RR balance:", balance,
		"(B repeats the whole transaction)")
}
```

```output
RC read and write: 150
RC balance + x:    180
RR A: UPDATE 1, B: ERROR 40001
RR balance: 130 (B repeats the whole transaction)
```

```notes
24 = "B computed from the stale 100: the row lock only made B wait. A's deposit of 30 vanishes without an error."
29 = "In READ COMMITTED the database reevaluates on the new version. In REPEATABLE READ, this same line would also give 40001."
```

```typescript name=two-deposits.ts
let balance = 100;
let version = 1;

function reset(): void {
  balance = 100;
  version = 1;
}

// REPEATABLE READ: did the row change after
// my snapshot? The database aborts with 40001.
function writeRR(snapshot: number, newValue: number): string {
  if (version !== snapshot) return "ERROR 40001";
  balance = newValue;
  version++;
  return "UPDATE 1";
}

reset(); // READ COMMITTED, read and write
let a = balance;
let b = balance; // both read 100
balance = a + 30; // A's deposit
balance = b + 50; // B writes over the 100
console.log(`RC read and write: ${balance}`);

reset(); // UPDATE ... SET balance = balance + x
balance = balance + 30;
balance = balance + 50; // reevaluates the new version
console.log(`RC balance + x:    ${balance}`);

reset(); // REPEATABLE READ, read and write
const snapshotA = version;
const snapshotB = version;
a = balance;
b = balance;
const ra = writeRR(snapshotA, a + 30);
const rb = writeRR(snapshotB, b + 50);
console.log(`RR A: ${ra}, B: ${rb}`);
console.log(`RR balance: ${balance}`
  + " (B repeats the whole transaction)");
```

```output
RC read and write: 150
RC balance + x:    180
RR A: UPDATE 1, B: ERROR 40001
RR balance: 130 (B repeats the whole transaction)
```

```notes
22 = "B computed from the stale 100: the row lock only made B wait. A's deposit of 30 vanishes without an error."
27 = "In READ COMMITTED the database reevaluates on the new version. In REPEATABLE READ, this same line would also give 40001."
```

```kotlin name=two_deposits.kt
class Account {
    var balance = 100
    var version = 1
        private set

    // REPEATABLE READ: did the row change after
    // my snapshot? The database aborts with 40001.
    fun writeRR(snapshot: Int, newBalance: Int): String {
        if (version != snapshot) return "ERROR 40001"
        balance = newBalance
        version++
        return "UPDATE 1"
    }
}

fun main() {
    var account = Account() // READ COMMITTED, read and write
    var a = account.balance
    var b = account.balance // both read 100
    account.balance = a + 30 // A's deposit
    account.balance = b + 50 // B writes over the 100
    println("RC read and write: ${account.balance}")

    account = Account() // UPDATE ... SET balance = balance + x
    account.balance += 30
    account.balance += 50 // reevaluates the new version
    println("RC balance + x:    ${account.balance}")

    account = Account() // REPEATABLE READ, read and write
    val snapshotA = account.version
    val snapshotB = account.version
    a = account.balance
    b = account.balance
    val resultA = account.writeRR(snapshotA, a + 30)
    val resultB = account.writeRR(snapshotB, b + 50)
    println("RR A: $resultA, B: $resultB")
    println("RR balance: ${account.balance}" +
        " (B repeats the whole transaction)")
}
```

```output
RC read and write: 150
RC balance + x:    180
RR A: UPDATE 1, B: ERROR 40001
RR balance: 130 (B repeats the whole transaction)
```

```notes
9 = "REPEATABLE READ refuses to write over a change the snapshot never saw."
21 = "B writes a value computed from a stale read: A's deposit disappears."
```

```php name=two_deposits.php
<?php

declare(strict_types=1);

final class Account
{
    public int $balance = 100;
    public int $version = 1;

    // REPEATABLE READ: did the row change after
    // my snapshot? The database aborts with 40001.
    public function writeRR(int $snapshot, int $value): string
    {
        if ($this->version !== $snapshot) {
            return "ERROR 40001";
        }
        $this->balance = $value;
        $this->version++;
        return "UPDATE 1";
    }
}

$account = new Account(); // READ COMMITTED, read and write
$a = $account->balance;
$b = $account->balance; // both read 100
$account->balance = $a + 30; // A's deposit
$account->balance = $b + 50; // B writes over it
echo "RC read and write: ", $account->balance, "\n";

$account = new Account(); // SET balance = balance + x
$account->balance += 30;
$account->balance += 50; // reevaluates the new version
echo "RC balance + x:    ", $account->balance, "\n";

$account = new Account(); // REPEATABLE READ
$snapshotA = $account->version;
$snapshotB = $account->version;
$a = $account->balance;
$b = $account->balance;
$resultA = $account->writeRR($snapshotA, $a + 30);
$resultB = $account->writeRR($snapshotB, $b + 50);
echo "RR A: ", $resultA, ", B: ", $resultB, "\n";
echo "RR balance: ", $account->balance,
    " (B repeats the whole transaction)\n";
```

```output
RC read and write: 150
RC balance + x:    180
RR A: UPDATE 1, B: ERROR 40001
RR balance: 130 (B repeats the whole transaction)
```

```notes
27 = "B computed from the stale 100: the row lock only made B wait. A's deposit of 30 vanishes without an error."
32 = "In READ COMMITTED the database reevaluates on the new version. In REPEATABLE READ, this same line would also give 40001."
```

## armadilha.sql

{{quiz:c2-trap-1}}

# Read, decide, write: the four ways out

- @Transactional in READ COMMITTED doesn't protect read, decide, write: two pods approve the same balance.
- First, the rule in the UPDATE's WHERE, checking the affected rows.
- FOR UPDATE if conflict is frequent; @Version if it's rare or spans requests; SERIALIZABLE for a rule over several rows.
- Optimistic lock doesn't wait: 0 rows becomes an exception. The pessimistic one is the one that waits.

## ideia.md

```md
# Four ways out, in order of preference
Airplane lavatory: lock the door, or a "version 7" note that whoever arrives checks.
1. **Conditional UPDATE**: the rule in the WHERE; 0 affected rows = denied.
2. **FOR UPDATE** (pessimistic): locks the row on read, and the second one waits.
3. **@Version** (optimistic): the UPDATE only goes through if the version is still the one read.
4. **SERIALIZABLE** with retry: the database detects and aborts with 40001.
In **JPA** (Jakarta Persistence API), @Lock(PESSIMISTIC_WRITE) generates the FOR UPDATE.
```

```notes
4 = "When locking several rows, lock in a fixed order, by id, to avoid deadlock."
5 = "Hibernate adds 1 on each UPDATE and checks it in the WHERE. 0 rows becomes ObjectOptimisticLockingFailureException."
```

```panel
kind = "table"
title = "When to use each one"
header = ["Strategy", "When", "Cost"]
rows = [
  ["Conditional UPDATE", "the rule fits in one command", "check the affected rows"],
  ["FOR UPDATE", "frequent conflict, long logic", "queue; deadlock out of order"],
  ["@Version", "rare conflict, or form and If-Match", "retry becomes a storm under contention"],
  ["SERIALIZABLE", "rule over several rows (write skew)", "retry everywhere"],
]
```

## incidente-saque-duplo.log

{{quiz:c3-incident-1}}

## Withdrawals.java

```java
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.locks.ReentrantLock;

public class Withdrawals {
    static class Account {
        int balance = 100, version = 1;
        // the row lock, which FOR UPDATE takes
        final ReentrantLock row = new ReentrantLock();
        // UPDATE account SET balance = ?, version = version + 1
        //  WHERE id = 1 AND version = ?
        synchronized int write(int newValue, int read) {
            if (version != read) return 0;
            balance = newValue;
            version++;
            return 1;
        }
    }

    public static void main(String[] x)
            throws Exception {
        // 1) unprotected: both read, then both write
        var c = new Account();
        int readA = c.balance, readB = c.balance;
        if (readA >= 100) c.balance = readA - 100;
        if (readB >= 100) c.balance = readB - 100;
        System.out.println("unprotected: balance "
            + c.balance + ", R$ 200 left");

        // 2) pessimistic: SELECT ... FOR UPDATE
        var p = new Account();
        var aLocked = new CountDownLatch(1);
        var a = new Thread(() -> {
            p.row.lock();
            try {
                aLocked.countDown();
                while (!p.row.hasQueuedThreads())
                    Thread.onSpinWait(); // B in the queue
                if (p.balance >= 100) p.balance -= 100;
                System.out.println("pessimistic: A withdrew,"
                    + " COMMIT releases the lock");
            } finally { p.row.unlock(); }
        });
        var b = new Thread(() -> {
            try { aLocked.await(); }
            catch (InterruptedException e) { return; }
            System.out.println("pessimistic: B waits");
            p.row.lock();
            try {
                System.out.println("pessimistic: B reads "
                    + p.balance + ", withdrawal "
                    + (p.balance >= 100 ? "ok" : "denied"));
            } finally { p.row.unlock(); }
        });
        a.start(); b.start(); a.join(); b.join();

        // 3) optimistic: both read version 1
        var o = new Account();
        int bA = o.balance, vA = o.version;
        int bB = o.balance, vB = o.version;
        System.out.println("optimistic: A writes version="
            + vA + " → " + o.write(bA - 100, vA)
            + " row");
        int n = o.write(bB - 100, vB);
        System.out.println("optimistic: B writes version="
            + vB + " → " + n + " rows");
        if (n == 0) System.out.println(
            "optimistic: B rereads " + o.balance + ", withdrawal "
            + (o.balance >= 100 ? "ok" : "denied"));
    }
}
```

```output
unprotected: balance 0, R$ 200 left
pessimistic: B waits
pessimistic: A withdrew, COMMIT releases the lock
pessimistic: B reads 0, withdrawal denied
optimistic: A writes version=1 → 1 row
optimistic: B writes version=1 → 0 rows
optimistic: B rereads 0, withdrawal denied
```

```notes
47 = "B sits here until A's COMMIT, and then reads the row's new version."
63 = "0 rows: JPA throws the exception, and the application rereads and decides. Nobody waited."
```

```python name=withdrawals.py
from threading import Event, Lock, Thread

class Account:
    def __init__(self):
        self.balance, self.version = 100, 1
        self.row = Lock()  # the row lock of FOR UPDATE
        self._write = Lock()

    # UPDATE account SET balance = ?,
    #  version = version + 1 WHERE id = 1 AND version = ?
    def write(self, new_value, read):
        with self._write:
            if self.version != read:
                return 0
            self.balance = new_value
            self.version += 1
            return 1

# 1) unprotected: both read, then both write
c = Account()
read_a = read_b = c.balance
if read_a >= 100:
    c.balance = read_a - 100
if read_b >= 100:
    c.balance = read_b - 100
print(f"unprotected: balance {c.balance}, R$ 200 left")

# 2) pessimistic: SELECT ... FOR UPDATE
p = Account()
a_locked, b_waiting = Event(), Event()

def client_a():
    with p.row:
        a_locked.set()
        b_waiting.wait()  # B is about to queue
        if p.balance >= 100:
            p.balance -= 100
        print("pessimistic: A withdrew,"
              " COMMIT releases the lock")

def client_b():
    a_locked.wait()
    print("pessimistic: B waits")
    b_waiting.set()
    with p.row:
        ok = "ok" if p.balance >= 100 else "denied"
        print(f"pessimistic: B reads {p.balance},"
              f" withdrawal {ok}")

threads = [Thread(target=client_a), Thread(target=client_b)]
for t in threads:
    t.start()
for t in threads:
    t.join()

# 3) optimistic: both read version 1
o = Account()
bal_a, v_a = o.balance, o.version
bal_b, v_b = o.balance, o.version
print(f"optimistic: A writes version={v_a} →"
      f" {o.write(bal_a - 100, v_a)} row")
n = o.write(bal_b - 100, v_b)
print(f"optimistic: B writes version={v_b} → {n} rows")
if n == 0:
    ok = "ok" if o.balance >= 100 else "denied"
    print(f"optimistic: B rereads {o.balance},"
          f" withdrawal {ok}")
```

```output
unprotected: balance 0, R$ 200 left
pessimistic: B waits
pessimistic: A withdrew, COMMIT releases the lock
pessimistic: B reads 0, withdrawal denied
optimistic: A writes version=1 → 1 row
optimistic: B writes version=1 → 0 rows
optimistic: B rereads 0, withdrawal denied
```

```notes
47 = "B stops at `with p.row` until A's COMMIT, and then reads the row's new version."
64 = "0 rows: with `version_id_col`, SQLAlchemy raises `StaleDataError`, and the application rereads and decides. Nobody waited."
```

```go name=withdrawals.go
package main

import (
	"fmt"
	"sync"
)

type Account struct {
	balance, version int
	// the row lock, which FOR UPDATE takes
	row sync.Mutex
}

// UPDATE account SET balance = ?, version = version + 1
//
//	WHERE id = 1 AND version = ?
func (a *Account) write(newValue, read int) int {
	if a.version != read {
		return 0
	}
	a.balance = newValue
	a.version++
	return 1
}

func newAccount() *Account { return &Account{balance: 100, version: 1} }

func result(balance int) string {
	if balance >= 100 {
		return "ok"
	}
	return "denied"
}

func main() {
	// 1) unprotected: both read, then both write
	c := newAccount()
	readA, readB := c.balance, c.balance
	if readA >= 100 {
		c.balance = readA - 100
	}
	if readB >= 100 {
		c.balance = readB - 100
	}
	fmt.Printf("unprotected: balance %d, R$ 200 left\n", c.balance)

	// 2) pessimistic: SELECT ... FOR UPDATE
	p := newAccount()
	aLocked, bWaiting := make(chan struct{}), make(chan struct{})
	var wg sync.WaitGroup
	wg.Go(func() {
		p.row.Lock()
		defer p.row.Unlock()
		close(aLocked)
		<-bWaiting // B is on its way to the lock
		if p.balance >= 100 {
			p.balance -= 100
		}
		fmt.Println("pessimistic: A withdrew, COMMIT releases the lock")
	})
	wg.Go(func() {
		<-aLocked
		fmt.Println("pessimistic: B waits")
		close(bWaiting)
		p.row.Lock()
		defer p.row.Unlock()
		fmt.Printf("pessimistic: B reads %d, withdrawal %s\n",
			p.balance, result(p.balance))
	})
	wg.Wait()

	// 3) optimistic: both read version 1
	o := newAccount()
	bA, vA := o.balance, o.version
	bB, vB := o.balance, o.version
	fmt.Printf("optimistic: A writes version=%d → %d row\n",
		vA, o.write(bA-100, vA))
	n := o.write(bB-100, vB)
	fmt.Printf("optimistic: B writes version=%d → %d rows\n", vB, n)
	if n == 0 {
		fmt.Printf("optimistic: B rereads %d, withdrawal %s\n",
			o.balance, result(o.balance))
	}
}
```

```output
unprotected: balance 0, R$ 200 left
pessimistic: B waits
pessimistic: A withdrew, COMMIT releases the lock
pessimistic: B reads 0, withdrawal denied
optimistic: A writes version=1 → 1 row
optimistic: B writes version=1 → 0 rows
optimistic: B rereads 0, withdrawal denied
```

```notes
65 = "B sits here until A's COMMIT, and then reads the row's new version."
78 = "0 rows is no error: check the count and reread."
```

```typescript name=withdrawals.ts
// the row lock, which FOR UPDATE takes
class Lock {
  #tail: Promise<void> = Promise.resolve();

  async acquire(): Promise<() => void> {
    const previous = this.#tail;
    const { promise, resolve } = Promise.withResolvers<void>();
    this.#tail = promise;
    await previous;
    return resolve;
  }
}

class Account {
  balance = 100;
  version = 1;
  row = new Lock();
  // UPDATE account SET balance = ?, version = version + 1
  //  WHERE id = 1 AND version = ?
  write(newValue: number, read: number): number {
    if (this.version !== read) return 0;
    this.balance = newValue;
    this.version++;
    return 1;
  }
}

const network = () => new Promise((ok) => setImmediate(ok));
const withdrawal = (s: number) => (s >= 100 ? "ok" : "denied");

// 1) unprotected: both read, then both write
const c = new Account();
async function unprotected(): Promise<void> {
  const seen = c.balance;
  await network();
  if (seen >= 100) c.balance = seen - 100;
}
await Promise.all([unprotected(), unprotected()]);
console.log(`unprotected: balance ${c.balance},`
  + " R$ 200 left");

// 2) pessimistic: SELECT ... FOR UPDATE
const p = new Account();
async function withdrawA(): Promise<void> {
  const release = await p.row.acquire();
  await network();
  if (p.balance >= 100) p.balance -= 100;
  console.log("pessimistic: A withdrew,"
    + " COMMIT releases the lock");
  release();
}
async function withdrawB(): Promise<void> {
  console.log("pessimistic: B waits");
  const release = await p.row.acquire();
  console.log(`pessimistic: B reads ${p.balance}, `
    + `withdrawal ${withdrawal(p.balance)}`);
  release();
}
await Promise.all([withdrawA(), withdrawB()]);

// 3) optimistic: both read version 1
const o = new Account();
const bA = o.balance, vA = o.version;
const bB = o.balance, vB = o.version;
console.log(`optimistic: A writes version=${vA} → `
  + `${o.write(bA - 100, vA)} row`);
const n = o.write(bB - 100, vB);
console.log(`optimistic: B writes version=${vB} → `
  + `${n} rows`);
if (n === 0)
  console.log(`optimistic: B rereads ${o.balance}, `
    + `withdrawal ${withdrawal(o.balance)}`);
```

```output
unprotected: balance 0, R$ 200 left
pessimistic: B waits
pessimistic: A withdrew, COMMIT releases the lock
pessimistic: B reads 0, withdrawal denied
optimistic: A writes version=1 → 1 row
optimistic: B writes version=1 → 0 rows
optimistic: B rereads 0, withdrawal denied
```

```notes
54 = "B stays at this `await` until A's COMMIT, and then reads the row's new version."
67 = "0 rows: the application has to check the count, then reread and decide. Nobody waited."
```

```kotlin name=withdrawals.kt
import java.util.concurrent.CountDownLatch
import java.util.concurrent.locks.ReentrantLock
import kotlin.concurrent.thread
import kotlin.concurrent.withLock

class Account {
    var balance = 100
    var version = 1
        private set
    // the row lock, which FOR UPDATE takes
    val row = ReentrantLock()

    @Synchronized
    fun write(newBalance: Int, read: Int): Int {
        if (version != read) return 0
        balance = newBalance
        version++
        return 1
    }
}

fun verdict(balance: Int) = if (balance >= 100) "ok" else "denied"

fun main() {
    // 1) unprotected: both read, then both write
    val plain = Account()
    val readA = plain.balance
    val readB = plain.balance
    if (readA >= 100) plain.balance = readA - 100
    if (readB >= 100) plain.balance = readB - 100
    println("unprotected: balance ${plain.balance}, R$ 200 left")

    // 2) pessimistic: SELECT ... FOR UPDATE
    val locked = Account()
    val aLocked = CountDownLatch(1)
    val a = thread {
        locked.row.withLock {
            aLocked.countDown()
            while (!locked.row.hasQueuedThreads())
                Thread.onSpinWait() // B in the queue
            if (locked.balance >= 100) locked.balance -= 100
            println("pessimistic: A withdrew," +
                " COMMIT releases the lock")
        }
    }
    val b = thread {
        aLocked.await()
        println("pessimistic: B waits")
        locked.row.withLock {
            println("pessimistic: B reads ${locked.balance}," +
                " withdrawal ${verdict(locked.balance)}")
        }
    }
    a.join()
    b.join()

    // 3) optimistic: both read version 1
    val versioned = Account()
    val balanceA = versioned.balance
    val versionA = versioned.version
    val balanceB = versioned.balance
    val versionB = versioned.version
    val first = versioned.write(balanceA - 100, versionA)
    println("optimistic: A writes version=$versionA → $first row")
    val second = versioned.write(balanceB - 100, versionB)
    println("optimistic: B writes version=$versionB → $second rows")
    if (second == 0) println(
        "optimistic: B rereads ${versioned.balance}," +
            " withdrawal ${verdict(versioned.balance)}")
}
```

```output
unprotected: balance 0, R$ 200 left
pessimistic: B waits
pessimistic: A withdrew, COMMIT releases the lock
pessimistic: B reads 0, withdrawal denied
optimistic: A writes version=1 → 1 row
optimistic: B writes version=1 → 0 rows
optimistic: B rereads 0, withdrawal denied
```

```notes
15 = "Zero rows: someone changed it first."
30 = "Same old balance: the first write is lost."
```

```php name=withdrawals.php
<?php

declare(strict_types=1);

final class Account
{
    public int $balance = 100;
    public int $version = 1;
    private bool $locked = false;
    /** @var list<Fiber<mixed, mixed, mixed, mixed>> */
    private array $queue = [];

    // the row lock, which FOR UPDATE takes
    public function lock(): void
    {
        if ($this->locked) {
            $this->queue[] = Fiber::getCurrent()
                ?? throw new LogicException("no fiber");
            Fiber::suspend();
        }
        $this->locked = true;
    }

    public function commit(): void
    {
        $this->locked = false;
        array_shift($this->queue)?->resume();
    }

    // UPDATE account SET balance = ?, version = version + 1
    //  WHERE id = 1 AND version = ?
    public function write(int $value, int $read): int
    {
        if ($this->version !== $read) {
            return 0;
        }
        $this->balance = $value;
        $this->version++;
        return 1;
    }
}

// 1) unprotected: both read, then both write
$c = new Account();
$readA = $c->balance;
$readB = $c->balance;
if ($readA >= 100) {
    $c->balance = $readA - 100;
}
if ($readB >= 100) {
    $c->balance = $readB - 100;
}
echo "unprotected: balance ", $c->balance, ", R$ 200 left\n";

// 2) pessimistic: SELECT ... FOR UPDATE
$p = new Account();
$a = new Fiber(function () use ($p): void {
    $p->lock();
    Fiber::suspend(); // B arrives now
    if ($p->balance >= 100) {
        $p->balance -= 100;
    }
    echo "pessimistic: A withdrew, COMMIT releases the lock\n";
    $p->commit();
});
$b = new Fiber(function () use ($p): void {
    echo "pessimistic: B waits\n";
    $p->lock();
    echo "pessimistic: B reads ", $p->balance, ", withdrawal ",
        $p->balance >= 100 ? "ok" : "denied", "\n";
    $p->commit();
});
$a->start();
$b->start();
$a->resume();

// 3) optimistic: both read version 1
$o = new Account();
[$balanceA, $versionA] = [$o->balance, $o->version];
[$balanceB, $versionB] = [$o->balance, $o->version];
echo "optimistic: A writes version=", $versionA, " → ",
    $o->write($balanceA - 100, $versionA), " row\n";
$rows = $o->write($balanceB - 100, $versionB);
echo "optimistic: B writes version=", $versionB, " → ",
    $rows, " rows\n";
if ($rows === 0) {
    echo "optimistic: B rereads ", $o->balance, ", withdrawal ",
        $o->balance >= 100 ? "ok" : "denied", "\n";
}
```

```output
unprotected: balance 0, R$ 200 left
pessimistic: B waits
pessimistic: A withdrew, COMMIT releases the lock
pessimistic: B reads 0, withdrawal denied
optimistic: A writes version=1 → 1 row
optimistic: B writes version=1 → 0 rows
optimistic: B rereads 0, withdrawal denied
```

```notes
59 = "A Fiber pauses only where the code says: same interleaving every run."
83 = "0 rows: the application rereads and decides. Nobody waited."
```

# @Transactional without surprises

- @Transactional is a proxy: it takes a connection, turns autocommit off, calls the method and does COMMIT or ROLLBACK.
- Rollback only on RuntimeException and Error; checked ones commit, unless I declare rollbackFor.
- REQUIRED joins the transaction and falls with it; REQUIRES_NEW opens another, on another connection, and commits alone.
- Short transaction: no HTTP, email or queue inside, or the pool runs dry.

## ideia.md

```md
# @Transactional without surprises
Meeting: **REQUIRED** calls the person in; **REQUIRES_NEW** decides in the next room and signs right away.
The proxy takes a connection from the pool, does setAutoCommit(false), calls the method and does COMMIT or ROLLBACK.
By default ROLLBACK only on RuntimeException and Error. A checked exception commits.
The transaction holds the connection and locks until the end: keep it short.
isolation only counts where the physical transaction begins.
```

```notes
2 = "If the exception leaves a REQUIRED method, the regular transaction is marked rollback-only, even if the caller catches it."
3 = "this.method() doesn't go through the proxy: see the AOP, events, @Async and @Scheduled master."
4 = "rollbackFor = Exception.class if the rule is to undo."
5 = "In REQUIRES_NEW, the outer one stays suspended with its connection and locks; the new one takes another connection from the pool."
```

```panel
kind = "table"
title = "The two propagations that cause bugs"
header = ["Propagation", "One exists", "None exists", "Typical use"]
rows = [
  ["REQUIRED (default)", "joins it", "opens one", "almost everything"],
  ["REQUIRES_NEW", "suspends and opens another, on another connection", "opens one", "audit, attempt log"],
]
```

## incidente-rollback-only.log

{{quiz:c4-incident-1}}

## armadilha.java

{{quiz:c4-trap-1}}

# Session and transaction without surprises {track=python}

- The Session opens the transaction on first use; `with session.begin():` does COMMIT at the end of the block and ROLLBACK if any exception leaves it.
- A function that receives the session works in the caller's transaction; a new `Session(engine)` takes another connection and commits on its own.
- `begin_nested()` is a SAVEPOINT: it can undo one step and keep the rest.
- Short transaction: no HTTP, email or queue inside, or the pool runs dry.

## ideia.md

```md
# Session and transaction without surprises
In SQLAlchemy 2.1 the transaction belongs to the **Session**: there is no annotation on the method.
`session.add` only marks the object. `flush()` sends the pending SQL, and the transaction goes on.
`with Session(engine) as session, session.begin():` COMMIT at the end, ROLLBACK on an exception. Python has no checked exceptions.
`session.begin_nested()` opens a **SAVEPOINT**: an exception leaving its block undoes only what was done inside.
The transaction holds a pool connection and row locks until it ends: keep it short.
By default the pool keeps 5 connections and opens 10 extra; after that, a request waits up to 30 s.
```

```notes
2 = "The Session begins the transaction on its own at the first use (autobegin); calling `begin()` after that raises `InvalidRequestError`."
6 = "`create_engine` takes `pool_size`, `max_overflow` and `pool_timeout`."
```

```panel
kind = "table"
title = "Three ways to call a step"
header = ["Call", "Where it runs"]
rows = [
  ["pass the `session`", "the same transaction"],
  ["`session.begin_nested()`", "a savepoint inside it"],
  ["a new `Session(engine)`", "another connection and transaction"],
]
```

## incidente-rollback-only.log

{{quiz:c4-incident-2}}

## armadilha.py

{{quiz:c4-trap-2}}

# Transactions in pgx without surprises {track=go}

- The pool opens a transaction with Begin, or with BeginTx and pgx.TxOptions to choose the level.
- Only what goes through the returned tx belongs to it.
- BeginFunc commits on nil and rolls back on error or panic.
- By hand: defer tx.Rollback, and check what Commit returns.

## ideia.md

```md
# One move, one handle
pool.Begin, pool.BeginTx -> a pgx.Tx
pgx.BeginFunc: nil commits, an error undoes
tx.Exec: inside the transaction
pool.Exec: possibly another connection
A failed command aborts the whole tx (25P02).
tx.Begin inside a tx creates a savepoint.
Whoever holds the tx signs the whole move.
```

```notes
7 = "Rolling it back undoes only what came after it."
```

## incidente-reserva.log

{{quiz:c4-incident-3}}

## armadilha.go

{{quiz:c4-trap-3}}

# Transactions with pg without surprises {track=js-ts}

- BEGIN, COMMIT and ROLLBACK are plain queries: all of them go through one client, taken with pool.connect().
- pool.query uses whichever connection is free: it isn't part of my transaction.
- A failed statement aborts the transaction: until the ROLLBACK, the rest fails.
- Short transaction: no HTTP, email or queue inside; release in finally.

## ideia.md

```md
# The transaction lives in the connection
pool.connect() -> one client, for me
BEGIN ... COMMIT / ROLLBACK: ordinary queries
client.query: inside the transaction
pool.query: whichever connection is free
A failed command aborts the tx (25P02).
SAVEPOINT s / ROLLBACK TO s: undo one step
A second BEGIN opens nothing: just a warning.
finally: client.release()
```

```notes
6 = "COMMIT on an aborted transaction throws nothing: the result has `command` equal to `ROLLBACK`."
7 = "Rolling back to the savepoint takes the transaction out of the aborted state."
```

```panel
kind = "table"
title = "Where the query runs"
header = ["Call", "Where it runs"]
rows = [
  ["`client.query`", "in the transaction open on that client"],
  ["`pool.query`", "on another connection, committing by itself"],
]
```

## incidente-bonus.log

{{quiz:c4-incident-4}}

## armadilha.ts

{{quiz:c4-trap-4}}

# Exposed transactions without surprises {track=kotlin}

- `transaction { }` commits when the block ends normally and rolls back if an exception leaves it. Kotlin has no checked exceptions: nothing forces a `catch`.
- A `transaction` inside another joins the outer one by default; `inTopLevelTransaction` opens a separate one, which commits on its own.
- A database failure (`SQLException`) makes Exposed run the whole block again, up to 3 attempts by default.
- Short transaction: no HTTP, email or queue inside.

## ideia.md

```md
# Exposed transactions without surprises
In Exposed 1.6 the transaction is the **block**: there is no annotation and no proxy.
The block is BEGIN and its normal end is COMMIT; an exception that leaves it is a ROLLBACK.
A nested `transaction { }` uses the outer's connection: the COMMIT comes only at the end of the outer block.
With `useNestedTransactions = true`, the nested block becomes a **SAVEPOINT** and can be undone alone.
`inTopLevelTransaction { }` takes another connection: what it writes stays even if the outer block fails.
`maxAttempts` sets how many times the block may run; 1 turns the repetition off.
The transaction holds its connection and row locks until it ends: keep it short.
```

```notes
4 = "You set it in `DatabaseConfig`, when calling `Database.connect`."
6 = "The default for the whole database is `defaultMaxAttempts`, in `DatabaseConfig`."
```

```panel
kind = "table"
title = "Three ways to write a step"
header = ["Call", "Where it runs"]
rows = [
  ["`transaction { }` inside another", "the same transaction"],
  ["the same, with `useNestedTransactions`", "a savepoint inside it"],
  ["`inTopLevelTransaction { }`", "another connection and transaction"],
]
```

## incidente-fatura.log

{{quiz:c4-incident-5}}

## armadilha.kt

{{quiz:c4-trap-5}}

# PDO transactions without surprises {track=php}

- After `beginTransaction()`, the transaction belongs to the PDO object, not to the code that opened it: only `commit()` or `rollBack()` ends it.
- PDO has no nested transaction: a second `beginTransaction()` throws. In Laravel, a `DB::transaction` inside another becomes a savepoint.
- `DB::transaction` commits when the closure returns and rolls back when it throws; `attempts` runs it again after a deadlock.
- Short transaction: no HTTP, email or queue inside.

## ideia.md

```md
# PDO transactions without surprises
In PDO the transaction is yours to end: there is no annotation and no proxy.
`beginTransaction()` turns autocommit off; `commit()` keeps what was written and `rollBack()` throws it away.
Until one of them runs, every statement sent through that object is part of the same transaction.
A second `beginTransaction()` on the same object throws a PDOException.
`DB::transaction` in Laravel commits when the closure returns and rolls back when it throws.
Nested, through `DB::transaction` or `beginTransaction()`, Laravel creates a **SAVEPOINT** instead.
Its second argument, `attempts`, runs the closure again after a deadlock or a serialization failure.
The transaction holds its connection and row locks until it ends: keep it short.
```

```notes
3 = "With autocommit on, which is the default, each statement is committed by itself."
8 = "The default is 1: no repetition. The closure may run more than once, so it must not send email."
```

```panel
kind = "table"
title = "Two transactions in a row"
header = ["Call", "What happens"]
rows = [
  ["`beginTransaction()` twice on a PDO", "PDOException"],
  ["`DB::transaction` inside another", "a savepoint inside it"],
  ["`DB::transaction($work, attempts: 3)`", "runs again after a deadlock"],
]
```

## incidente-cobranca.log

{{quiz:c4-incident-6}}

## armadilha.php

{{quiz:c4-trap-6}}

# Going deeper: what the interviewer digs into

- FOR UPDATE doesn't lock a row that doesn't exist: I materialize the conflict with UNIQUE, EXCLUDE or by locking the room.
- The 40001 retry lives outside the proxy and repeats the whole transaction; side effects go after the commit.
- A long transaction holds the xmin horizon: VACUUM stops and the tables bloat.

## incidente-reserva-dupla.log

{{quiz:c5-incident-1}}

## Retry.java

```java
import java.util.function.Supplier;

public class Retry {
    static class Error40001 extends RuntimeException {}

    static int commits, emails;

    // the "database": the first 2 COMMITs give 40001
    static void commit() {
        if (++commits <= 2) throw new Error40001();
    }

    // the whole transaction: write, notify, commit
    static String reserve(boolean afterCommit) {
        // ... insert into reservation ...
        if (!afterCommit) emails++; // already sent
        commit();
        if (afterCommit) emails++;  // only if committed
        return "  attempt " + commits + ": COMMIT";
    }

    static <T> T execute(Supplier<T> tx) {
        for (int i = 1; ; i++) {
            try { return tx.get(); }
            catch (Error40001 e) {
                System.out.println("  attempt " + i
                    + ": 40001, ROLLBACK");
                if (i == 3) throw e;
            }
        }
    }

    public static void main(String[] a) {
        for (boolean ac : new boolean[] {false, true}) {
            commits = 0;
            emails = 0;
            System.out.println(ac
                ? "email after the commit:"
                : "email inside the transaction:");
            System.out.println(
                execute(() -> reserve(ac)));
            System.out.println("  emails: " + emails);
        }
    }
}
```

```output
email inside the transaction:
  attempt 1: 40001, ROLLBACK
  attempt 2: 40001, ROLLBACK
  attempt 3: COMMIT
  emails: 3
email after the commit:
  attempt 1: 40001, ROLLBACK
  attempt 2: 40001, ROLLBACK
  attempt 3: COMMIT
  emails: 1
```

```notes
18 = "That's what @TransactionalEventListener(phase = AFTER_COMMIT) does. Outbox is the robust version: see guaranteed delivery."
23 = "The retry unit is the whole transaction, called from outside the proxy. After the error, PostgreSQL only accepts ROLLBACK."
```

```python name=retry.py
class SerializationFailure(Exception):
    pass  # SQLSTATE 40001

commits = emails = 0

# the "database": the first 2 COMMITs give 40001
def commit():
    global commits
    commits += 1
    if commits <= 2:
        raise SerializationFailure

# the whole transaction: write, notify, commit
def reserve(after_commit):
    global emails
    # ... insert into reservation ...
    if not after_commit:
        emails += 1  # already sent
    commit()
    if after_commit:
        emails += 1  # only if committed
    return f"  attempt {commits}: COMMIT"

def execute(tx):
    for i in (1, 2, 3):
        try:
            return tx()
        except SerializationFailure:
            print(f"  attempt {i}: 40001, ROLLBACK")
            if i == 3:
                raise

for after in (False, True):
    commits = emails = 0
    print("email after the commit:" if after
          else "email inside the transaction:")
    print(execute(lambda: reserve(after)))
    print(f"  emails: {emails}")
```

```output
email inside the transaction:
  attempt 1: 40001, ROLLBACK
  attempt 2: 40001, ROLLBACK
  attempt 3: COMMIT
  emails: 3
email after the commit:
  attempt 1: 40001, ROLLBACK
  attempt 2: 40001, ROLLBACK
  attempt 3: COMMIT
  emails: 1
```

```notes
24 = "With SQLAlchemy, the session's `after_commit` event runs only after a real COMMIT. Outbox is the robust version."
31 = "The retry unit is the whole transaction. After the error, PostgreSQL only accepts ROLLBACK. To raise the level of one transaction only: `session.connection(execution_options={\"isolation_level\": \"SERIALIZABLE\"})`."
```

```go name=retry.go
package main

import (
	"errors"
	"fmt"
)

var err40001 = errors.New("40001")

var commits, emails int

// the "database": the first 2 COMMITs give 40001
func commit() error {
	commits++
	if commits <= 2 {
		return err40001
	}
	return nil
}

// the whole transaction: write, notify, commit
func reserve(afterCommit bool) (string, error) {
	// ... insert into reservation ...
	if !afterCommit {
		emails++ // already sent
	}
	if err := commit(); err != nil {
		return "", err
	}
	if afterCommit {
		emails++ // only if committed
	}
	return fmt.Sprintf("  attempt %d: COMMIT", commits), nil
}

func execute(tx func() (string, error)) (result string, err error) {
	for i := 1; i <= 3; i++ {
		result, err = tx()
		if !errors.Is(err, err40001) {
			break
		}
		fmt.Printf("  attempt %d: 40001, ROLLBACK\n", i)
	}
	return result, err
}

func main() {
	for _, afterCommit := range []bool{false, true} {
		commits, emails = 0, 0
		if afterCommit {
			fmt.Println("email after the commit:")
		} else {
			fmt.Println("email inside the transaction:")
		}
		result, err := execute(func() (string, error) {
			return reserve(afterCommit)
		})
		if err != nil {
			fmt.Println(err)
		}
		fmt.Println(result)
		fmt.Println("  emails:", emails)
	}
}
```

```output
email inside the transaction:
  attempt 1: 40001, ROLLBACK
  attempt 2: 40001, ROLLBACK
  attempt 3: COMMIT
  emails: 3
email after the commit:
  attempt 1: 40001, ROLLBACK
  attempt 2: 40001, ROLLBACK
  attempt 3: COMMIT
  emails: 1
```

```notes
37 = "The retry unit is the whole transaction, starting again from BEGIN. After the error, the old one can only be rolled back."
30 = "Sent only after COMMIT worked, so a retry doesn't send it again. Outbox is the robust version: see guaranteed delivery."
```

```typescript name=retry.ts
class Error40001 extends Error {}

let commits = 0;
let emails = 0;

// the "database": the first 2 COMMITs give 40001
function commit(): void {
  if (++commits <= 2) throw new Error40001();
}

// the whole transaction: write, notify, commit
function reserve(afterCommit: boolean): string {
  // ... insert into reservation ...
  if (!afterCommit) emails++; // already sent
  commit();
  if (afterCommit) emails++; // only if committed
  return `  attempt ${commits}: COMMIT`;
}

function execute<T>(tx: () => T): T {
  for (let i = 1; ; i++) {
    try {
      return tx();
    } catch (e) {
      if (!(e instanceof Error40001)) throw e;
      console.log(`  attempt ${i}: 40001, ROLLBACK`);
      if (i === 3) throw e;
    }
  }
}

for (const ac of [false, true]) {
  commits = 0;
  emails = 0;
  console.log(ac
    ? "email after the commit:"
    : "email inside the transaction:");
  console.log(execute(() => reserve(ac)));
  console.log(`  emails: ${emails}`);
}
```

```output
email inside the transaction:
  attempt 1: 40001, ROLLBACK
  attempt 2: 40001, ROLLBACK
  attempt 3: COMMIT
  emails: 3
email after the commit:
  attempt 1: 40001, ROLLBACK
  attempt 2: 40001, ROLLBACK
  attempt 3: COMMIT
  emails: 1
```

```notes
16 = "Send only after COMMIT returns. Outbox is the robust version: see guaranteed delivery."
21 = "The retry unit is the whole transaction, BEGIN included. After the error, PostgreSQL only accepts ROLLBACK."
```

```kotlin name=retry.kt
class SerializationFailure : RuntimeException() // SQLSTATE 40001

var commits = 0
var emails = 0

// the "database": the first 2 COMMITs give 40001
fun commit() {
    if (++commits <= 2) throw SerializationFailure()
}

// the whole transaction: write, notify, commit
fun reserve(afterCommit: Boolean): String {
    // ... insert into reservation ...
    if (!afterCommit) emails++ // already sent
    commit()
    if (afterCommit) emails++ // only if committed
    return "  attempt $commits: COMMIT"
}

fun <T> execute(transaction: () -> T): T {
    var attempt = 1
    while (true) {
        try {
            return transaction()
        } catch (e: SerializationFailure) {
            println("  attempt $attempt: 40001, ROLLBACK")
            if (attempt++ == 3) throw e
        }
    }
}

fun main() {
    for (afterCommit in listOf(false, true)) {
        commits = 0
        emails = 0
        println(
            if (afterCommit) "email after the commit:"
            else "email inside the transaction:")
        println(execute { reserve(afterCommit) })
        println("  emails: $emails")
    }
}
```

```output
email inside the transaction:
  attempt 1: 40001, ROLLBACK
  attempt 2: 40001, ROLLBACK
  attempt 3: COMMIT
  emails: 3
email after the commit:
  attempt 1: 40001, ROLLBACK
  attempt 2: 40001, ROLLBACK
  attempt 3: COMMIT
  emails: 1
```

```notes
14 = "A rollback does not call the email back."
24 = "What runs again is the whole transaction, never only the `COMMIT`."
```

```php name=retry.php
<?php

declare(strict_types=1);

// SQLSTATE 40001: the transaction must run again
final class SerializationFailure extends RuntimeException {}

final class Database
{
    public int $commits = 0;
    public int $emails = 0;

    // the first 2 COMMITs give 40001
    public function commit(): void
    {
        if (++$this->commits <= 2) {
            throw new SerializationFailure();
        }
    }
}

// the whole transaction: write, notify, commit
function reserve(Database $db, bool $afterCommit): string
{
    // ... insert into reservation ...
    if (!$afterCommit) {
        $db->emails++; // already sent
    }
    $db->commit();
    if ($afterCommit) {
        $db->emails++; // only if committed
    }
    return "  attempt {$db->commits}: COMMIT";
}

/** @param Closure(): string $transaction */
function runWithRetries(Closure $transaction): string
{
    for ($i = 1; ; $i++) {
        try {
            return $transaction();
        } catch (SerializationFailure $e) {
            echo "  attempt $i: 40001, ROLLBACK\n";
            if ($i === 3) {
                throw $e;
            }
        }
    }
}

foreach ([false, true] as $afterCommit) {
    $db = new Database();
    echo $afterCommit
        ? "email after the commit:\n"
        : "email inside the transaction:\n";
    echo runWithRetries(fn () => reserve($db, $afterCommit)), "\n";
    echo "  emails: {$db->emails}\n";
}
```

```output
email inside the transaction:
  attempt 1: 40001, ROLLBACK
  attempt 2: 40001, ROLLBACK
  attempt 3: COMMIT
  emails: 3
email after the commit:
  attempt 1: 40001, ROLLBACK
  attempt 2: 40001, ROLLBACK
  attempt 3: COMMIT
  emails: 1
```

```notes
5 = "With PDO, the SQLSTATE arrives in `$e->errorInfo[0]` of the `PDOException`; MySQL InnoDB also sends `40001` on a deadlock."
27 = "An e-mail has no ROLLBACK: this one goes out on every attempt."
```

```panel
kind = "list"
track = "java"
title = "In Spring"
items = [
  "`@Retryable(includes = ConcurrencyFailureException.class, maxRetries = 3)` on a facade bean, which calls the `@Transactional` bean.",
  "It's from Spring Framework 7, enabled with `@EnableResilientMethods`. Before, the Spring Retry library.",
]
```

## banco-segurado.md

```md
# The transaction that holds the database
An open snapshot stops the database from deleting versions it can still see: that's the **xmin horizon**.
A long transaction holds the horizon, VACUUM stops cleaning and the tables swell (**bloat**).
**idle in transaction**: a transaction open with no command. Almost always, a remote call inside @Transactional.
```

```panel
kind = "table"
title = "Symptom, where to look, defense"
header = ["Symptom", "Where to look", "Defense"]
rows = [
  ["total off by one transfer", "separate queries in READ COMMITTED", "a single snapshot"],
  ["bloat, VACUUM without effect", "`pg_stat_activity`: `xact_start`, `backend_xmin`", "short transactions"],
  ["session stuck with an open transaction", "`idle in transaction` state", "`idle_in_transaction_session_timeout`"],
]
```
