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
name = "Version in WHERE (@Version)"
desc = "The UPDATE only goes through if the version is still the one read; 0 rows becomes an exception, and the application rereads and decides again."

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

{{quiz:c4-incident-2}}

## armadilha.go

{{quiz:c4-trap-2}}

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

```panel
kind = "list"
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
