+++
title = "Ledger and reconciliation"
npc = "Ms. Razão"
hello = [
  "In this notary's office, nothing gets erased. Nothing.",
  "Leave the eraser at the door and pick up the pen. I'll show you why.",
]
after = "Made a mistake? Post a reversal. Erasers are forbidden here."

[techniques.double-entry]
name = "Double-entry"
desc = "Every entry has legs that sum to zero, and the balance is their sum."

[techniques.reversal-entry]
name = "Reversal entry"
desc = "Fixes the ledger with a new line of inverted legs, without editing or deleting."

[techniques.reconciliation]
name = "Reconciliation"
desc = "Ledger against statement every day; each difference becomes an explained entry or an open item."
+++

# The entry that sums to zero

- Every entry has two or more legs that sum to zero, per currency: money only changes accounts.
- Debit is positive and credit is negative. Assets and expenses grow with debits, liabilities and revenue with credits.
- The customer's wallet is a liability: it is money the company owes them, and the asset on the other side is the bank.

## ideia.md

```md
# The entry that sums to zero
- Money neither appears nor vanishes. Like buckets with a gauge: taking 1 liter from one is putting 1 liter into the other.
- Each entry has two or more **legs**, and their sum is **zero**, per currency.
- Our convention: **debit positive**, **credit negative**.
- Assets and expenses grow with debits. Liabilities and revenue, with credits.
- Ana's wallet is a **liability**: it is money we owe her. The bank is the asset on the other side.
- Amounts as a **64-bit integer** of cents: that way "sums to zero" is exact arithmetic.
```

```notes
6 = "The sum of the wallets is customer money we hold. In Europe, the law requires protecting it separately (safeguarding)."
7 = "With floating point, balanced legs can sum to 1e-17. The why is in Mr. Centavo's lesson."
```

```panel
kind = "table"
title = "The four kinds of account"
header = ["Kind", "What it is", "Grows with", "Example"]
rows = [
  ["Asset", "what the company has", "debit", "money in the bank"],
  ["Liability", "what the company owes", "credit", "customer wallet"],
  ["Revenue", "what the company earns", "credit", "fees"],
  ["Expense", "what the company spends", "debit", "acquirer fee"],
]
```

## Ledger.java

```java
import java.util.*;

public class Ledger {
    // debit +, credit -, in cents
    record Leg(String account, long cents) {}
    static List<List<Leg>> journal = new ArrayList<>();

    static void post(Leg... legs) {
        long sum = 0;
        for (Leg l : legs) sum += l.cents();
        if (sum != 0) throw new IllegalArgumentException(
            "unbalanced, sum " + sum);
        journal.add(List.of(legs)); // append only
    }

    static long balance(String account) {
        return journal.stream().flatMap(List::stream)
            .filter(l -> l.account().equals(account))
            .mapToLong(Leg::cents).sum();
    }

    static Leg p(String account, long c) {
        return new Leg(account, c);
    }

    public static void main(String[] args) {
        // Ana deposits; pix-7: 30.00 and fee 1.00
        post(p("bank", 10_000), p("ana", -10_000));
        post(p("ana", 3_100), p("bruno", -3_000),
               p("fees", -100));
        try {
            post(p("bank", 500), p("fees", -400));
        } catch (IllegalArgumentException e) {
            var msg = e.getMessage();
            System.out.println("rejected: " + msg);
        }
        System.out.println("journal: " + journal.size());
        var accounts = List.of("bank", "ana",
            "bruno", "fees");
        for (var a : accounts)
            System.out.println(a + ": " + balance(a));
    }
}
```

```output
rejected: unbalanced, sum 100
journal: 2
bank: 10000
ana: -6900
bruno: -3000
fees: -100
```

```notes
29 = "Three legs, sum zero: 3,100 - 3,000 - 100."
41 = "Negative is credit: the company owes Ana, and the books close at zero."
```

```kotlin name=ledger.kt
// debit +, credit -, in cents
data class Leg(val account: String, val cents: Long)

val journal = mutableListOf<List<Leg>>()

fun post(vararg legs: Leg) {
    val sum = legs.sumOf { it.cents }
    require(sum == 0L) { "unbalanced, sum $sum" }
    journal.add(legs.toList()) // append only
}

fun balance(account: String): Long =
    journal.flatten()
        .filter { it.account == account }
        .sumOf { it.cents }

fun p(account: String, c: Long) = Leg(account, c)

fun main() {
    // Ana deposits; pix-7: 30.00 and fee 1.00
    post(p("bank", 10_000), p("ana", -10_000))
    post(p("ana", 3_100), p("bruno", -3_000),
         p("fees", -100))
    try {
        post(p("bank", 500), p("fees", -400))
    } catch (e: IllegalArgumentException) {
        println("rejected: ${e.message}")
    }
    println("journal: ${journal.size}")
    for (a in listOf("bank", "ana", "bruno", "fees"))
        println("$a: ${balance(a)}")
}
```

```output
rejected: unbalanced, sum 100
journal: 2
bank: 10000
ana: -6900
bruno: -3000
fees: -100
```

```notes
22 = "Three legs, sum zero: 3,100 - 3,000 - 100."
30 = "Negative is credit: the company owes Ana, and the books close at zero."
```

```python name=ledger.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Leg:  # debit +, credit -, in cents
    account: str
    cents: int


journal = []


def post(*legs):
    total = sum(p.cents for p in legs)
    if total != 0:
        raise ValueError(f"unbalanced, sum {total}")
    journal.append(legs)  # append only


def balance(account):
    return sum(p.cents
               for legs in journal for p in legs
               if p.account == account)


p = Leg
# Ana deposits; pix-7: 30.00 and fee 1.00
post(p("bank", 10_000), p("ana", -10_000))
post(p("ana", 3_100), p("bruno", -3_000),
     p("fees", -100))
try:
    post(p("bank", 500), p("fees", -400))
except ValueError as error:
    print(f"rejected: {error}")
print(f"journal: {len(journal)}")
for a in ["bank", "ana", "bruno", "fees"]:
    print(f"{a}: {balance(a)}")
```

```output
rejected: unbalanced, sum 100
journal: 2
bank: 10000
ana: -6900
bruno: -3000
fees: -100
```

```notes
30 = "Three legs, sum zero: 3,100 - 3,000 - 100."
36 = "Negative is credit: the company owes Ana, and the books close at zero."
```

```go name=ledger.go
package main

import (
	"fmt"
	"slices"
)

// debit +, credit -, in cents
type Leg struct {
	account string
	cents   int64
}

var journal [][]Leg

func post(legs ...Leg) error {
	var sum int64
	for _, l := range legs {
		sum += l.cents
	}
	if sum != 0 {
		return fmt.Errorf("unbalanced, sum %d", sum)
	}
	journal = append(journal, slices.Clone(legs)) // append only
	return nil
}

func balance(account string) (total int64) {
	for _, entry := range journal {
		for _, l := range entry {
			if l.account == account {
				total += l.cents
			}
		}
	}
	return total
}

func must(err error) {
	if err != nil {
		panic(err)
	}
}

func main() {
	// Ana deposits; pix-7: 30.00 and fee 1.00
	must(post(Leg{"bank", 10_000}, Leg{"ana", -10_000}))
	must(post(Leg{"ana", 3_100}, Leg{"bruno", -3_000},
		Leg{"fees", -100}))
	err := post(Leg{"bank", 500}, Leg{"fees", -400})
	if err != nil {
		fmt.Println("rejected:", err)
	}
	fmt.Println("journal:", len(journal))
	for _, a := range []string{"bank", "ana", "bruno", "fees"} {
		fmt.Printf("%s: %d\n", a, balance(a))
	}
}
```

```output
rejected: unbalanced, sum 100
journal: 2
bank: 10000
ana: -6900
bruno: -3000
fees: -100
```

```notes
49 = "Three legs, sum zero: 3,100 - 3,000 - 100."
56 = "Negative is credit: the company owes Ana, and the books close at zero."
```

```typescript name=ledger.ts
// debit +, credit -, in cents
type Leg = Readonly<{ account: string; v: bigint }>;
const journal: (readonly Leg[])[] = [];

function post(...legs: Leg[]) {
  const sum = legs.reduce((s, l) => s + l.v, 0n);
  if (sum !== 0n)
    throw new Error("unbalanced, sum " + sum);
  journal.push(Object.freeze(legs)); // append only
}

function balance(account: string) {
  return journal.flat()
    .filter((l) => l.account === account)
    .reduce((s, l) => s + l.v, 0n);
}

const p = (account: string, v: bigint) => ({ account, v });

// Ana deposits; pix-7: 30.00 and a 1.00 fee
post(p("bank", 10_000n), p("ana", -10_000n));
post(p("ana", 3_100n), p("bruno", -3_000n),
  p("fees", -100n));
try {
  post(p("bank", 500n), p("fees", -400n));
} catch (e) {
  if (e instanceof Error)
    console.log("rejected: " + e.message);
}
console.log("journal: " + journal.length);
for (const a of ["bank", "ana", "bruno", "fees"])
  console.log(a + ": " + balance(a));
```

```output
rejected: unbalanced, sum 100
journal: 2
bank: 10000
ana: -6900
bruno: -3000
fees: -100
```

```notes
23 = "Three legs, sum zero: 3,100 - 3,000 - 100."
32 = "Negative is credit: the company owes Ana, and the books close at zero."
```

```csharp name=Ledger.cs
// debit +, credit -, in cents
var journal = new List<Leg[]>(); // append only

// Ana deposits; pix-7: 30.00 and fee 1.00
Post(P("bank", 10_000), P("ana", -10_000));
Post(P("ana", 3_100), P("bruno", -3_000),
    P("fees", -100));
try
{
    Post(P("bank", 500), P("fees", -400));
}
catch (ArgumentException e)
{
    Console.WriteLine($"rejected: {e.Message}");
}
Console.WriteLine($"journal: {journal.Count}");
foreach (var a in new[] { "bank", "ana", "bruno", "fees" })
    Console.WriteLine($"{a}: {Balance(a)}");

void Post(params Leg[] legs)
{
    var sum = legs.Sum(l => l.Cents);
    if (sum != 0)
        throw new ArgumentException($"unbalanced, sum {sum}");
    journal.Add(legs);
}

long Balance(string account) =>
    journal.SelectMany(legs => legs)
        .Where(l => l.Account == account)
        .Sum(l => l.Cents);

static Leg P(string account, long cents) => new(account, cents);

record Leg(string Account, long Cents);
```

```output
rejected: unbalanced, sum 100
journal: 2
bank: 10000
ana: -6900
bruno: -3000
fees: -100
```

```notes
7 = "Three legs, sum zero: 3,100 - 3,000 - 100."
17 = "Negative is credit: the company owes Ana, and the books close at zero."
```

# Nothing gets erased

- The journal only grows: a mistake is fixed with a reversal, a new entry with inverted legs.
- The stored balance is a projection of the journal, and a job checks that it matches. The same id with the same content is a retry; with other content, an error.
- A manual balance adjustment breaks the projection: the right fix is an explained entry.

## ideia.md

```md
# Nothing gets erased
- The journal is **append-only**: the ledger only grows. A mistake becomes a **reversal**, a new entry with inverted legs.
- The stored balance is a shortcut, a **projection** of the legs. A job checks that it matches the sum of the journal.
- Every entry has a **unique id**: a retry with the same id returns what already exists.
- A manual balance adjustment (an `UPDATE` in **SQL**, Structured Query Language) breaks the projection. Fix it with an explained entry.
```

```notes
5 = "So it doesn't happen again, take direct write access to the tables away from people: `REVOKE UPDATE, DELETE`. Only the ledger service writes."
```

```panel
kind = "flow"
title = "A mistake and the fix"
steps = [
  "fee-err: bruno +200",
  "fee-err-reversal: bruno -200",
  "balance back",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## ImmutableLedger.java

```java
import java.util.*;

public class ImmutableLedger {
    record Leg(String account, long v) {}

    static Map<String, List<Leg>> journal =
        new LinkedHashMap<>();
    static Map<String, Long> balances = new HashMap<>();

    static void post(String id, Leg... legs) {
        var fresh = List.of(legs);
        var old = journal.get(id);
        if (old != null) {
            if (old.equals(fresh)) return;
            throw new IllegalStateException(
                "id " + id + " with other content");
        }
        journal.put(id, fresh);
        for (var l : fresh)
            balances.merge(l.account(), l.v(), Long::sum);
    }

    static void reverse(String id) {
        var inv = journal.get(id).stream()
            .map(l -> new Leg(l.account(), -l.v()))
            .toArray(Leg[]::new);
        post(id + "-reversal", inv);
    }

    static String check() {
        var calc = new HashMap<String, Long>();
        for (var e : journal.values())
            for (var l : e)
                calc.merge(l.account(), l.v(), Long::sum);
        for (var a : calc.keySet())
            if (!calc.get(a).equals(balances.get(a)))
                return "projection diverged at " + a;
        return "ok";
    }

    public static void main(String[] args) {
        var pix = new Leg[] {
            new Leg("ana", 3_100),
            new Leg("bruno", -3_000),
            new Leg("fees", -100)};
        post("pix-7", pix);
        post("pix-7", pix);
        System.out.println("journal: " + journal.size());

        post("fee-err", new Leg("bruno", 200),
            new Leg("fees", -200));
        reverse("fee-err");
        System.out.println("journal: " + journal.size());
        System.out.println("check: " + check());

        balances.put("bruno", -3_200L); // support adjusts
        System.out.println("check: " + check());
    }
}
```

```output
journal: 1
journal: 3
check: ok
check: projection diverged at bruno
```

```notes
15 = "The same id with other content is a bug in the caller, not a retry."
30 = "The seed of the nightly invariants job: recompute from the journal and compare."
```

```kotlin name=immutable_ledger.kt
data class Leg(val account: String, val v: Long)

val journal = mutableMapOf<String, List<Leg>>()
val balances = mutableMapOf<String, Long>()

fun post(id: String, vararg legs: Leg) {
    val fresh = legs.toList()
    val old = journal[id]
    if (old != null) {
        check(old == fresh) { "id $id with other content" }
        return
    }
    journal[id] = fresh
    for (l in fresh)
        balances.merge(l.account, l.v, Long::plus)
}

fun reverse(id: String) {
    val inverted = journal.getValue(id)
        .map { it.copy(v = -it.v) }
        .toTypedArray()
    post("$id-reversal", *inverted)
}

fun verify(): String {
    val calc = journal.values.flatten()
        .groupBy { it.account }
        .mapValues { (_, ls) -> ls.sumOf { it.v } }
    val bad = calc.keys
        .firstOrNull { calc[it] != balances[it] }
    return if (bad == null) "ok"
    else "projection diverged at $bad"
}

fun main() {
    val pix = arrayOf(
        Leg("ana", 3_100),
        Leg("bruno", -3_000),
        Leg("fees", -100))
    post("pix-7", *pix)
    post("pix-7", *pix)
    println("journal: ${journal.size}")

    post("fee-err", Leg("bruno", 200), Leg("fees", -200))
    reverse("fee-err")
    println("journal: ${journal.size}")
    println("check: ${verify()}")

    balances["bruno"] = -3_200 // support adjusts
    println("check: ${verify()}")
}
```

```output
journal: 1
journal: 3
check: ok
check: projection diverged at bruno
```

```notes
10 = "The same id with other content is a bug in the caller, not a retry. `check` throws IllegalStateException."
25 = "The seed of the nightly invariants job: recompute from the journal and compare."
```

```python name=immutable_ledger.py
from collections import defaultdict
from dataclasses import dataclass


@dataclass(frozen=True)
class Leg:
    account: str
    v: int


journal = {}
balances = defaultdict(int)


def post(id, *legs):
    if id in journal:
        if journal[id] != legs:
            raise ValueError(
                f"id {id} with other content")
        return
    journal[id] = legs
    for p in legs:
        balances[p.account] += p.v


def reverse(id):
    inv = [Leg(p.account, -p.v) for p in journal[id]]
    post(f"{id}-reversal", *inv)


def check():
    calc = defaultdict(int)
    for legs in journal.values():
        for p in legs:
            calc[p.account] += p.v
    for account, v in calc.items():
        if v != balances[account]:
            return f"projection diverged at {account}"
    return "ok"


pix = [Leg("ana", 3_100),
       Leg("bruno", -3_000),
       Leg("fees", -100)]
post("pix-7", *pix)
post("pix-7", *pix)
print(f"journal: {len(journal)}")

post("fee-err", Leg("bruno", 200),
     Leg("fees", -200))
reverse("fee-err")
print(f"journal: {len(journal)}")
print(f"check: {check()}")

balances["bruno"] = -3_200  # support adjusts
print(f"check: {check()}")
```

```output
journal: 1
journal: 3
check: ok
check: projection diverged at bruno
```

```notes
17 = "The same id with other content is a bug in the caller, not a retry."
31 = "The seed of the nightly invariants job: recompute from the journal and compare."
```

```go name=immutable_ledger.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

type Leg struct {
	account string
	v       int64
}

var journal = map[string][]Leg{}
var balances = map[string]int64{}

func post(id string, legs ...Leg) error {
	if old, ok := journal[id]; ok {
		if slices.Equal(old, legs) {
			return nil
		}
		return fmt.Errorf("id %s with other content", id)
	}
	journal[id] = slices.Clone(legs)
	for _, l := range legs {
		balances[l.account] += l.v
	}
	return nil
}

func reverse(id string) error {
	var inverted []Leg
	for _, l := range journal[id] {
		inverted = append(inverted, Leg{l.account, -l.v})
	}
	return post(id+"-reversal", inverted...)
}

func check() string {
	calc := map[string]int64{}
	for _, legs := range journal {
		for _, l := range legs {
			calc[l.account] += l.v
		}
	}
	for _, a := range slices.Sorted(maps.Keys(calc)) {
		if calc[a] != balances[a] {
			return "projection diverged at " + a
		}
	}
	return "ok"
}

func must(err error) {
	if err != nil {
		panic(err)
	}
}

func main() {
	pix := []Leg{
		{"ana", 3_100},
		{"bruno", -3_000},
		{"fees", -100},
	}
	must(post("pix-7", pix...))
	must(post("pix-7", pix...))
	fmt.Println("journal:", len(journal))

	must(post("fee-err", Leg{"bruno", 200}, Leg{"fees", -200}))
	must(reverse("fee-err"))
	fmt.Println("journal:", len(journal))
	fmt.Println("check:", check())

	balances["bruno"] = -3_200 // support tweak
	fmt.Println("check:", check())
}
```

```output
journal: 1
journal: 3
check: ok
check: projection diverged at bruno
```

```notes
22 = "The same id with other content is a bug in the caller, not a retry."
39 = "The seed of the nightly invariants job: recompute from the journal and compare."
```

```typescript name=immutable_ledger.ts
type Leg = Readonly<{ account: string; v: bigint }>;
const journal = new Map<string, readonly Leg[]>();
const balances = new Map<string, bigint>();

const add = (m: Map<string, bigint>, l: Leg) =>
  m.set(l.account, (m.get(l.account) ?? 0n) + l.v);

function post(id: string, ...legs: Leg[]) {
  const old = journal.get(id);
  if (old) {
    const same = old.length === legs.length
      && old.every((a, i) =>
        a.account === legs[i]!.account
        && a.v === legs[i]!.v);
    if (same) return;
    throw new Error("id " + id + " with other content");
  }
  journal.set(id, Object.freeze(legs));
  for (const l of legs) add(balances, l);
}

function reverse(id: string) {
  const inverse = journal.get(id)!
    .map((l) => ({ account: l.account, v: -l.v }));
  post(id + "-reversal", ...inverse);
}

function check() {
  const calc = new Map<string, bigint>();
  for (const entry of journal.values())
    for (const l of entry) add(calc, l);
  for (const [account, v] of calc)
    if (balances.get(account) !== v)
      return "projection diverged at " + account;
  return "ok";
}

const p = (account: string, v: bigint) => ({ account, v });
const pix = [p("ana", 3_100n), p("bruno", -3_000n),
  p("fees", -100n)];
post("pix-7", ...pix);
post("pix-7", ...pix);
console.log("journal: " + journal.size);

post("fee-bug", p("bruno", 200n),
  p("fees", -200n));
reverse("fee-bug");
console.log("journal: " + journal.size);
console.log("check: " + check());

balances.set("bruno", -3_200n); // support adjusts
console.log("check: " + check());
```

```output
journal: 1
journal: 3
check: ok
check: projection diverged at bruno
```

```notes
16 = "The same id with other content is a bug in the caller, not a retry."
28 = "The seed of the nightly invariants job: recompute from the journal and compare."
```

```csharp name=ImmutableLedger.cs
var journal = new OrderedDictionary<string, Leg[]>();
var balances = new Dictionary<string, long>();

Leg[] pix = [new("ana", 3_100), new("bruno", -3_000),
    new("fees", -100)];
Post("pix-7", pix);
Post("pix-7", pix);
Console.WriteLine($"journal: {journal.Count}");

Post("fee-err", new Leg("bruno", 200), new Leg("fees", -200));
Reverse("fee-err");
Console.WriteLine($"journal: {journal.Count}");
Console.WriteLine($"check: {Check()}");

balances["bruno"] = -3_200; // support tweak
Console.WriteLine($"check: {Check()}");

void Post(string id, params Leg[] legs)
{
    if (journal.TryGetValue(id, out var old))
    {
        if (old.SequenceEqual(legs)) return;
        throw new InvalidOperationException(
            $"id {id} with other content");
    }
    journal.Add(id, [.. legs]);
    foreach (var l in legs)
        balances[l.Account] = balances.GetValueOrDefault(l.Account) + l.V;
}

void Reverse(string id)
{
    var inverted = journal[id]
        .Select(l => l with { V = -l.V })
        .ToArray();
    Post(id + "-reversal", inverted);
}

string Check()
{
    var calc = journal.Values.SelectMany(legs => legs)
        .GroupBy(l => l.Account)
        .ToDictionary(g => g.Key, g => g.Sum(l => l.V));
    foreach (var a in calc.Keys.Order(StringComparer.Ordinal))
        if (calc[a] != balances[a])
            return "projection diverged at " + a;
    return "ok";
}

record Leg(string Account, long V);
```

```output
journal: 1
journal: 3
check: ok
check: projection diverged at bruno
```

```notes
22 = "Records compare by value, so this compares leg by leg. The same id with other content is a bug in the caller, not a retry."
39 = "The seed of the nightly invariants job: recompute from the journal and compare."
```

## incidente-ajuste.log

{{quiz:c2-incident-1}}

# The ledger in the database, under concurrency

- Legs and balance are written in the same transaction, and the entry's primary key makes idempotency hold across pods.
- Against a negative balance, the check goes inside the UPDATE or under SELECT FOR UPDATE, never in a loose SELECT before it.
- A lock in code does not solve it with more than one instance: the database is what serializes.

## ideia.md

```md
# The ledger in the database
- Four tables: **accounts**, **entries**, **legs** and **balances**, the projection.
- Legs and balance are written in the **same transaction**: either the whole entry goes in, or nothing does.
- The balance check goes **inside the UPDATE** or under `SELECT FOR UPDATE`. Never in a loose SELECT before it.
- A lock in code (a mutex) only holds inside one process. With two pods, each has its own lock: the database is what serializes.
- The entry's **primary key** makes idempotency hold across pods.
- The `CHECK` is the last line of defense. `REVOKE UPDATE, DELETE` protects the journal.
```

```panel
kind = "table"
title = "The tables"
header = ["Table", "Columns", "Rule"]
rows = [
  ["`entries`", "`id`", "primary key: unique id"],
  ["`legs`", "`entry`, `account`, `cents`, `currency`", "`INSERT` only"],
  ["`balances`", "`account`, `cents`", "projection, in the same transaction"],
]
```

## incidente-saldo-negativo.log

{{quiz:c3-incident-1}}

## LedgerJdbc.java

```java
import org.springframework.dao.DuplicateKeyException;
import org.springframework.jdbc.core.simple.JdbcClient;
import org.springframework.jdbc.datasource.*;
import org.springframework.transaction.support.*;

public class LedgerJdbc {
    record P(String account, long v) {}

    static final String MOVE =
        "UPDATE balances SET cents = cents + ? "
        + "WHERE account = ? "
        + "AND (kind <> 'LIABILITY' OR cents + ? <= 0)";

    static JdbcClient db;
    static TransactionTemplate tx;

    static final String ENTRY =
        "INSERT INTO entries VALUES (?)";
    static final String LEG =
        "INSERT INTO legs VALUES (?, ?, ?)";

    static long count(String tab, String col, String id) {
        var sql = "SELECT count(*) FROM " + tab
            + " WHERE " + col + " = ?";
        return db.sql(sql).param(id)
            .query(Long.class).single();
    }

    static String post(String id, P... legs) {
        try {
            tx.executeWithoutResult(s -> {
                db.sql(ENTRY).param(id).update();
                for (var p : legs) {
                    db.sql(LEG)
                        .params(id, p.account(), p.v())
                        .update();
                    int n = db.sql(MOVE)
                        .params(p.v(), p.account(), p.v())
                        .update();
                    if (n == 0)
                        throw new IllegalStateException();
                }
            });
            return id + ": posted";
        } catch (IllegalStateException e) {
            long n = count("legs", "entry", id);
            return id + ": rejected, " + n
                + " legs stored";
        } catch (DuplicateKeyException e) {
            long n = count("entries", "id", id);
            return id + " again: already existed, " + n
                + " entry";
        }
    }

    public static void main(String[] args) {
        var ds = new DriverManagerDataSource(
            "jdbc:h2:mem:ledger;DB_CLOSE_DELAY=-1");
        db = JdbcClient.create(ds);
        tx = new TransactionTemplate(
            new DataSourceTransactionManager(ds));
        for (var s : new String[] {
            "CREATE TABLE entries("
                + "id VARCHAR PRIMARY KEY)",
            "CREATE TABLE legs(entry VARCHAR, "
                + "account VARCHAR, cents BIGINT)",
            "CREATE TABLE balances("
                + "account VARCHAR PRIMARY KEY, "
                + "kind VARCHAR, cents BIGINT)",
            "INSERT INTO balances VALUES "
                + "('bank', 'ASSET', 10000), "
                + "('ana', 'LIABILITY', -10000), "
                + "('bruno', 'LIABILITY', 0), "
                + "('fees', 'REVENUE', 0)"})
            db.sql(s).update();

        var pix = new P[] {
            new P("ana", 3_100), new P("bruno", -3_000),
            new P("fees", -100)};
        System.out.println(post("pix-7", pix));
        System.out.println(post("withdrawal-9",
            new P("ana", 8_000), new P("bank", -8_000)));
        System.out.println(post("pix-7", pix));
    }
}
```

```output
pix-7: posted
withdrawal-9: rejected, 0 legs stored
pix-7 again: already existed, 1 entry
```

```notes
12 = "Liability: debiting the wallet moves the raw balance up toward zero. Going past zero is a negative customer balance."
40 = "Zero rows updated: the exception rolls back the whole transaction, and no leg stays stored."
49 = "The primary key rejects the repeated id. That holds across pods."
```

```kotlin name=ledger_jdbc.kt
import java.sql.Connection
import java.sql.DriverManager
import java.sql.SQLException

data class P(val account: String, val v: Long)

const val MOVE =
    "UPDATE balances SET cents = cents + ? " +
    "WHERE account = ? " +
    "AND (kind <> 'LIABILITY' OR cents + ? <= 0)"
const val ENTRY = "INSERT INTO entries VALUES (?)"
const val LEG = "INSERT INTO legs VALUES (?, ?, ?)"

fun Connection.run(sql: String, vararg args: Any): Int =
    prepareStatement(sql).use { st ->
        args.forEachIndexed { i, a -> st.setObject(i + 1, a) }
        st.executeUpdate()
    }

fun Connection.count(tab: String, col: String, id: String) =
    prepareStatement(
        "SELECT count(*) FROM $tab WHERE $col = ?"
    ).use { st ->
        st.setString(1, id)
        st.executeQuery().run { next(); getLong(1) }
    }

fun Connection.post(id: String, vararg legs: P): String =
    try {
        run(ENTRY, id)
        for (p in legs) {
            run(LEG, id, p.account, p.v)
            val n = run(MOVE, p.v, p.account, p.v)
            check(n == 1)
        }
        commit()
        "$id: posted"
    } catch (e: IllegalStateException) {
        rollback()
        val n = count("legs", "entry", id)
        "$id: rejected, $n legs stored"
    } catch (e: SQLException) {
        rollback()
        if (e.sqlState != "23505") throw e // duplicate key
        val n = count("entries", "id", id)
        "$id again: already existed, $n entry"
    }

fun main() {
    val url = System.getenv("JDBC_DATABASE_URL")
    DriverManager.getConnection(url).use { db ->
        for (s in listOf(
            "CREATE TEMP TABLE entries(id text PRIMARY KEY)",
            "CREATE TEMP TABLE legs(entry text, " +
                "account text, cents bigint)",
            "CREATE TEMP TABLE balances(" +
                "account text PRIMARY KEY, " +
                "kind text, cents bigint)",
            "INSERT INTO balances VALUES " +
                "('bank', 'ASSET', 10000), " +
                "('ana', 'LIABILITY', -10000), " +
                "('bruno', 'LIABILITY', 0), " +
                "('fees', 'REVENUE', 0)"
        )) db.run(s)
        db.autoCommit = false

        val pix = arrayOf(
            P("ana", 3_100), P("bruno", -3_000),
            P("fees", -100))
        println(db.post("pix-7", *pix))
        println(db.post("withdrawal-9",
            P("ana", 8_000), P("bank", -8_000)))
        println(db.post("pix-7", *pix))
    }
}
```

```output
pix-7: posted
withdrawal-9: rejected, 0 legs stored
pix-7 again: already existed, 1 entry
```

```notes
10 = "Liability: debiting the wallet moves the raw balance up toward zero. Going past zero is a negative customer balance."
34 = "Zero rows updated: the exception leads to `rollback`, and no leg stays stored."
44 = "The primary key rejects the repeated id (PostgreSQL error 23505). That holds across pods."
65 = "From here on, nothing is written until `commit`."
```

```python name=ledger_sql.py
import os

from sqlalchemy import create_engine, text
from sqlalchemy.exc import IntegrityError

MOVE = text(
    "UPDATE balances SET cents = cents + :v "
    "WHERE account = :account "
    "AND (kind <> 'LIABILITY' OR cents + :v <= 0)")
ENTRY = text("INSERT INTO entries VALUES (:id)")
LEG = text(
    "INSERT INTO legs VALUES (:id, :account, :v)")

engine = create_engine(os.environ["DATABASE_URL"])


class NoFunds(Exception):
    pass


def count(tab, col, id):
    sql = text(f"SELECT count(*) FROM {tab} "
               f"WHERE {col} = :id")
    with engine.connect() as db:
        return db.scalar(sql, {"id": id})


def post(id, *legs):
    try:
        with engine.begin() as db:  # one transaction
            db.execute(ENTRY, {"id": id})
            for account, v in legs:
                data = dict(id=id, account=account, v=v)
                db.execute(LEG, data)
                if db.execute(MOVE, data).rowcount == 0:
                    raise NoFunds()
        return f"{id}: posted"
    except NoFunds:
        n = count("legs", "entry", id)
        return f"{id}: rejected, {n} legs stored"
    except IntegrityError as error:
        if error.orig.args[0]["C"] != "23505":
            raise  # only duplicate key
        n = count("entries", "id", id)
        return (f"{id} again: already existed, "
                f"{n} entry")


with engine.begin() as db:
    for sql in [
        "CREATE TABLE entries(id text PRIMARY KEY)",
        "CREATE TABLE legs(entry text, "
        "account text, cents bigint)",
        "CREATE TABLE balances(account text PRIMARY KEY, "
        "kind text, cents bigint)",
        "INSERT INTO balances VALUES "
        "('bank', 'ASSET', 10000), "
        "('ana', 'LIABILITY', -10000), "
        "('bruno', 'LIABILITY', 0), "
        "('fees', 'REVENUE', 0)",
    ]:
        db.exec_driver_sql(sql)

pix = [("ana", 3_100), ("bruno", -3_000),
       ("fees", -100)]
print(post("pix-7", *pix))
print(post("withdrawal-9",
           ("ana", 8_000), ("bank", -8_000)))
print(post("pix-7", *pix))
```

```output
pix-7: posted
withdrawal-9: rejected, 0 legs stored
pix-7 again: already existed, 1 entry
```

```notes
9 = "Liability: debiting the wallet moves the raw balance up toward zero. Going past zero is a negative customer balance."
36 = "Zero rows updated: the exception leaves the `begin()` block, which rolls everything back. No leg stays stored."
42 = "The primary key rejects the repeated id (PostgreSQL error 23505). That holds across pods."
```

```go name=ledger_jdbc.go
package main

import (
	"context"
	"errors"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgconn"
)

type P struct {
	account string
	v       int64
}

const move = `UPDATE balances SET cents = cents + $1
WHERE account = $2
AND (kind <> 'LIABILITY' OR cents + $1 <= 0)`

const entrySQL = "INSERT INTO entries VALUES ($1)"
const legSQL = "INSERT INTO legs VALUES ($1, $2, $3)"

var errNoFunds = errors.New("no funds")

func must(err error) {
	if err != nil {
		panic(err)
	}
}

func count(ctx context.Context, db *pgx.Conn,
	tab, col, id string) (n int64) {
	q := "SELECT count(*) FROM " + tab + " WHERE " + col + " = $1"
	must(db.QueryRow(ctx, q, id).Scan(&n))
	return n
}

func post(ctx context.Context, db *pgx.Conn,
	id string, legs ...P) string {
	err := pgx.BeginFunc(ctx, db, func(tx pgx.Tx) error {
		if _, err := tx.Exec(ctx, entrySQL, id); err != nil {
			return err
		}
		for _, p := range legs {
			_, err := tx.Exec(ctx, legSQL, id, p.account, p.v)
			if err != nil {
				return err
			}
			tag, err := tx.Exec(ctx, move, p.v, p.account)
			if err != nil {
				return err
			}
			if tag.RowsAffected() == 0 {
				return errNoFunds
			}
		}
		return nil
	})
	var pgErr *pgconn.PgError
	switch {
	case errors.Is(err, errNoFunds):
		n := count(ctx, db, "legs", "entry", id)
		return fmt.Sprintf("%s: rejected, %d legs stored", id, n)
	case errors.As(err, &pgErr) && pgErr.Code == "23505":
		n := count(ctx, db, "entries", "id", id)
		return fmt.Sprintf("%s again: already existed, %d entry", id, n)
	}
	must(err)
	return id + ": posted"
}

func main() {
	ctx := context.Background()
	db, err := pgx.Connect(ctx, os.Getenv("DATABASE_URL"))
	must(err)
	defer db.Close(ctx)
	for _, s := range []string{
		"CREATE TEMP TABLE entries(id text PRIMARY KEY)",
		"CREATE TEMP TABLE legs(entry text, " +
			"account text, cents bigint)",
		"CREATE TEMP TABLE balances(" +
			"account text PRIMARY KEY, " +
			"kind text, cents bigint)",
		"INSERT INTO balances VALUES " +
			"('bank', 'ASSET', 10000), " +
			"('ana', 'LIABILITY', -10000), " +
			"('bruno', 'LIABILITY', 0), " +
			"('fees', 'REVENUE', 0)",
	} {
		_, err := db.Exec(ctx, s)
		must(err)
	}

	pix := []P{{"ana", 3_100}, {"bruno", -3_000}, {"fees", -100}}
	fmt.Println(post(ctx, db, "pix-7", pix...))
	fmt.Println(post(ctx, db, "withdrawal-9",
		P{"ana", 8_000}, P{"bank", -8_000}))
	fmt.Println(post(ctx, db, "pix-7", pix...))
}
```

```output
pix-7: posted
withdrawal-9: rejected, 0 legs stored
pix-7 again: already existed, 1 entry
```

```notes
20 = "Liability: debiting the wallet moves the raw balance up toward zero. Going past zero is a negative customer balance."
42 = "`pgx.BeginFunc` commits when the function returns nil and rolls back when it returns an error."
56 = "Zero rows updated: the error rolls back the whole transaction, and no leg stays stored."
66 = "The primary key rejects the repeated id (PostgreSQL error 23505). That holds across pods."
```

```typescript name=ledger_pg.ts
import pg from "pg";

type P = { account: string; v: bigint };
class NoFunds extends Error {}

const MOVE =
  "UPDATE balances SET cents = cents + $1 "
  + "WHERE account = $2 "
  + "AND (kind <> 'LIABILITY' OR cents + $1 <= 0)";

// a single client: the transaction lives on it
const db = new pg.Client({
  connectionString: process.env["DATABASE_URL"] });
await db.connect();

async function count(table: string, col: string,
    id: string) {
  const r = await db.query(
    `SELECT count(*) AS n FROM ${table}`
    + ` WHERE ${col} = $1`, [id]);
  return r.rows[0].n;
}

async function post(id: string, ...legs: P[]) {
  await db.query("BEGIN");
  try {
    await db.query(
      "INSERT INTO entries VALUES ($1)", [id]);
    for (const l of legs) {
      await db.query(
        "INSERT INTO legs VALUES ($1, $2, $3)",
        [id, l.account, l.v]);
      const r = await db.query(MOVE, [l.v, l.account]);
      if (r.rowCount === 0) throw new NoFunds();
    }
    await db.query("COMMIT");
    return id + ": posted";
  } catch (e) {
    await db.query("ROLLBACK");
    if (e instanceof NoFunds) {
      const n = await count("legs", "entry", id);
      return `${id}: rejected, ${n} legs stored`;
    }
    if (e instanceof pg.DatabaseError
        && e.code === "23505") {
      const n = await count("entries", "id", id);
      return `${id} again: already existed, ${n} entry`;
    }
    throw e;
  }
}

for (const sql of [
  "CREATE TEMP TABLE entries(id TEXT PRIMARY KEY)",
  "CREATE TEMP TABLE legs(entry TEXT, "
    + "account TEXT, cents BIGINT)",
  "CREATE TEMP TABLE balances(account TEXT PRIMARY KEY, "
    + "kind TEXT, cents BIGINT)",
  "INSERT INTO balances VALUES "
    + "('bank', 'ASSET', 10000), "
    + "('ana', 'LIABILITY', -10000), "
    + "('bruno', 'LIABILITY', 0), "
    + "('fees', 'REVENUE', 0)",
]) await db.query(sql);

const p = (account: string, v: bigint) => ({ account, v });
const pix = [p("ana", 3_100n), p("bruno", -3_000n),
  p("fees", -100n)];
console.log(await post("pix-7", ...pix));
console.log(await post("withdrawal-9",
  p("ana", 8_000n), p("bank", -8_000n)));
console.log(await post("pix-7", ...pix));
await db.end();
```

```output
pix-7: posted
withdrawal-9: rejected, 0 legs stored
pix-7 again: already existed, 1 entry
```

```notes
9 = "Liability: debiting the wallet moves the raw balance up toward zero. Going past zero is a negative customer balance."
34 = "Zero rows updated: the exception rolls back the whole transaction, and no leg stays stored."
45 = "The primary key rejects the repeated id with code 23505. That holds across pods."
```

```csharp name=LedgerNpgsql.cs
#:package Npgsql
using Npgsql;

const string Move = """
    UPDATE balances SET cents = cents + @v
    WHERE account = @account
    AND (kind <> 'LIABILITY' OR cents + @v <= 0)
    """;

// one connection: the temp tables live in it
await using var source = NpgsqlDataSource.Create(
    Environment.GetEnvironmentVariable("ConnectionStrings__Default")!);
await using var db = await source.OpenConnectionAsync();

await Run("""
    CREATE TEMP TABLE entries(id text PRIMARY KEY);
    CREATE TEMP TABLE legs(entry text, account text, cents bigint);
    CREATE TEMP TABLE balances(account text PRIMARY KEY,
        kind text, cents bigint);
    INSERT INTO balances VALUES
        ('bank', 'ASSET', 10000), ('ana', 'LIABILITY', -10000),
        ('bruno', 'LIABILITY', 0), ('fees', 'REVENUE', 0);
    """);

Leg[] pix = [new("ana", 3_100), new("bruno", -3_000),
    new("fees", -100)];
Console.WriteLine(await Post("pix-7", pix));
Console.WriteLine(await Post("withdrawal-9",
    new("ana", 8_000), new("bank", -8_000)));
Console.WriteLine(await Post("pix-7", pix));

async Task<string> Post(string id, params Leg[] legs)
{
    try
    {
        await using var tx = await db.BeginTransactionAsync();
        await Run("INSERT INTO entries VALUES (@id)", ("id", id));
        foreach (var leg in legs)
        {
            await Run("INSERT INTO legs VALUES (@id, @account, @v)",
                ("id", id), ("account", leg.Account), ("v", leg.V));
            var changed = await Run(Move,
                ("account", leg.Account), ("v", leg.V));
            if (changed == 0)
                throw new InvalidOperationException("no funds");
        }
        await tx.CommitAsync();
        return $"{id}: posted";
    }
    catch (InvalidOperationException)
    {
        var n = await Count("legs", "entry", id);
        return $"{id}: rejected, {n} legs stored";
    }
    catch (PostgresException e)
        when (e.SqlState == PostgresErrorCodes.UniqueViolation)
    {
        var n = await Count("entries", "id", id);
        return $"{id} again: already existed, {n} entry";
    }
}

async Task<int> Run(string sql, params (string, object)[] values)
{
    await using var command = new NpgsqlCommand(sql, db);
    foreach (var (name, value) in values)
        command.Parameters.AddWithValue(name, value);
    return await command.ExecuteNonQueryAsync();
}

async Task<long> Count(string table, string column, string id)
{
    await using var command = new NpgsqlCommand(
        $"SELECT count(*) FROM {table} WHERE {column} = @id", db);
    command.Parameters.AddWithValue("id", id);
    return (long)(await command.ExecuteScalarAsync())!;
}

record Leg(string Account, long V);
```

```output
pix-7: posted
withdrawal-9: rejected, 0 legs stored
pix-7 again: already existed, 1 entry
```

```notes
7 = "The balance rule sits in the UPDATE: zero rows changed means no funds."
36 = "Leaving the block without a commit disposes the transaction, which rolls it back."
56 = "The primary key of `entries` turns a repeated id into an error, even across pods."
```

# Reconciliation: the ledger against the bank

- Reconciling is matching the ledger with the bank statement and the acquirer report, by reference and amount, every day.
- Four groups are left: matched, only in the ledger, only in the bank, and different amount.
- A difference is never resolved by editing the ledger: it becomes an explained entry or stays in suspense, with an owner and a deadline.

## ideia.md

```md
# Ledger against the world
- Reconciling is matching the ledger with the bank statement and the acquirer report, by **reference** and **amount**, every day.
- Like checking your card statement against your receipts: what is extra, missing or different becomes an open item.
- The difference is **never** resolved by editing the ledger: it becomes an explained entry, or stays in the transit account (**suspense**), with an owner and a deadline.
- A growing suspense is a sign that reconciliation is failing: it is an alert, not a dashboard.
```

```notes
2 = "The reference is the end-to-end id of the Pix (Brazil's instant payment system) or the payment id at the acquirer."
```

```panel
kind = "table"
title = "The four groups"
header = ["Group", "Typical cause", "What to do"]
rows = [
  ["Matched", "same reference and amount", "nothing"],
  ["Only in the ledger", "delay, or lost money", "wait for the deadline, then investigate"],
  ["Only in the bank", "chargeback, fee, unidentified deposit", "explained entry"],
  ["Different amount", "fee, rounding, exchange rate", "suspense with an owner until explained"],
]
```

## Reconciliation.java

```java
import java.util.*;

public class Reconciliation {
    record Line(String ref, long cents) {}

    public static void main(String[] args) {
        var ledger = new LinkedHashMap<String, Long>();
        ledger.put("dep-1", 10_000L);
        ledger.put("fee-1", -50L);
        ledger.put("dep-2", 5_000L);
        var statement = List.of(
            new Line("dep-1", 10_000),
            new Line("fee-1", -55),
            new Line("chargeback-9", -2_500));

        var bank = new LinkedHashMap<String, Long>();
        for (var l : statement)
            bank.merge(l.ref(), l.cents(), Long::sum);

        var ok = new ArrayList<String>();
        var ledgerOnly = new ArrayList<String>();
        var bankOnly = new ArrayList<String>();
        var diff = new ArrayList<String>();
        for (var e : ledger.entrySet()) {
            var b = bank.get(e.getKey());
            if (b == null) ledgerOnly.add(e.getKey());
            else if (b.longValue() != e.getValue())
                diff.add(e.getKey() + " (ledger "
                    + e.getValue() + ", bank "
                    + b + ")");
            else ok.add(e.getKey());
        }
        for (var ref : bank.keySet())
            if (!ledger.containsKey(ref)) bankOnly.add(ref);

        System.out.println("matched:          " + ok);
        System.out.println("only in ledger:   " + ledgerOnly);
        System.out.println("only in bank:     " + bankOnly);
        System.out.println("different amount: " + diff);
    }
}
```

```output
matched:          [dep-1]
only in ledger:   [dep-2]
only in bank:     [chargeback-9]
different amount: [fee-1 (ledger -50, bank -55)]
```

```notes
18 = "The same reference twice in the statement adds up and lands in different amount: that is how a duplicate shows up."
34 = "The bank moved money and the ledger doesn't know."
```

```kotlin name=reconciliation.kt
data class Line(val ref: String, val cents: Long)

fun main() {
    val ledger = mapOf(
        "dep-1" to 10_000L,
        "fee-1" to -50L,
        "dep-2" to 5_000L)
    val statement = listOf(
        Line("dep-1", 10_000),
        Line("fee-1", -55),
        Line("chargeback-9", -2_500))

    val bank = statement.groupBy { it.ref }
        .mapValues { (_, ls) -> ls.sumOf { it.cents } }

    val (found, ledgerOnly) =
        ledger.keys.partition { it in bank }
    val (ok, differ) =
        found.partition { bank[it] == ledger[it] }
    val bankOnly = bank.keys - ledger.keys
    val diff = differ.map {
        "$it (ledger ${ledger[it]}, bank ${bank[it]})"
    }

    println("matched:          $ok")
    println("only in ledger:   $ledgerOnly")
    println("only in bank:     $bankOnly")
    println("different amount: $diff")
}
```

```output
matched:          [dep-1]
only in ledger:   [dep-2]
only in bank:     [chargeback-9]
different amount: [fee-1 (ledger -50, bank -55)]
```

```notes
13 = "The same reference twice in the statement adds up and lands in different amount: that is how a duplicate shows up."
20 = "The bank moved money and the ledger doesn't know."
```

```python name=reconciliation.py
from collections import defaultdict

ledger = {"dep-1": 10_000, "fee-1": -50, "dep-2": 5_000}
statement = [("dep-1", 10_000),
             ("fee-1", -55),
             ("chargeback-9", -2_500)]

bank = defaultdict(int)
for ref, cents in statement:
    bank[ref] += cents

ledger_only = [r for r in ledger if r not in bank]
bank_only = [r for r in bank if r not in ledger]
both = [r for r in ledger if r in bank]
ok = [r for r in both if bank[r] == ledger[r]]
diff = [f"{r} (ledger {ledger[r]}, bank {bank[r]})"
        for r in both if bank[r] != ledger[r]]

print("matched:         ", ok)
print("only in ledger:  ", ledger_only)
print("only in bank:    ", bank_only)
print("different amount:", diff)
```

```output
matched:          ['dep-1']
only in ledger:   ['dep-2']
only in bank:     ['chargeback-9']
different amount: ['fee-1 (ledger -50, bank -55)']
```

```notes
10 = "The same reference twice in the statement adds up and lands in different amount: that is how a duplicate shows up."
13 = "The bank moved money and the ledger doesn't know."
```

```go name=reconciliation.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

type Line struct {
	ref   string
	cents int64
}

func main() {
	ledger := map[string]int64{
		"dep-1": 10_000,
		"fee-1": -50,
		"dep-2": 5_000,
	}
	statement := []Line{
		{"dep-1", 10_000},
		{"fee-1", -55},
		{"chargeback-9", -2_500},
	}

	bank := map[string]int64{}
	for _, l := range statement {
		bank[l.ref] += l.cents
	}

	var ok, ledgerOnly, bankOnly, diff []string
	for _, ref := range slices.Sorted(maps.Keys(ledger)) {
		v := ledger[ref]
		b, found := bank[ref]
		switch {
		case !found:
			ledgerOnly = append(ledgerOnly, ref)
		case b != v:
			diff = append(diff, fmt.Sprintf(
				"%s (ledger %d, bank %d)", ref, v, b))
		default:
			ok = append(ok, ref)
		}
	}
	for _, ref := range slices.Sorted(maps.Keys(bank)) {
		if _, found := ledger[ref]; !found {
			bankOnly = append(bankOnly, ref)
		}
	}

	fmt.Println("matched:         ", ok)
	fmt.Println("only in ledger:  ", ledgerOnly)
	fmt.Println("only in bank:    ", bankOnly)
	fmt.Println("different amount:", diff)
}
```

```output
matched:          [dep-1]
only in ledger:   [dep-2]
only in bank:     [chargeback-9]
different amount: [fee-1 (ledger -50, bank -55)]
```

```notes
28 = "The same reference twice in the statement adds up and lands in different amount: that is how a duplicate shows up."
32 = "Go visits a map in random order: sorting the keys keeps the report the same on every run."
47 = "The bank moved money and the ledger doesn't know."
```

```typescript name=reconciliation.ts
const ledger = new Map([
  ["dep-1", 10_000n],
  ["fee-1", -50n],
  ["dep-2", 5_000n],
]);
const statement: [string, bigint][] = [
  ["dep-1", 10_000n],
  ["fee-1", -55n],
  ["chargeback-9", -2_500n],
];

const bank = new Map<string, bigint>();
for (const [ref, v] of statement)
  bank.set(ref, (bank.get(ref) ?? 0n) + v);

const ok: string[] = [];
const ledgerOnly: string[] = [];
const bankOnly: string[] = [];
const diff: string[] = [];
for (const [ref, v] of ledger) {
  const b = bank.get(ref);
  if (b === undefined) ledgerOnly.push(ref);
  else if (b !== v)
    diff.push(`${ref} (ledger ${v}, bank ${b})`);
  else ok.push(ref);
}
for (const ref of bank.keys())
  if (!ledger.has(ref)) bankOnly.push(ref);

const list = (a: string[]) => "[" + a.join(", ") + "]";
console.log("matched:          " + list(ok));
console.log("only in ledger:   " + list(ledgerOnly));
console.log("only in bank:     " + list(bankOnly));
console.log("different amount: " + list(diff));
```

```output
matched:          [dep-1]
only in ledger:   [dep-2]
only in bank:     [chargeback-9]
different amount: [fee-1 (ledger -50, bank -55)]
```

```notes
14 = "The same reference twice in the statement adds up and lands in different amount: that is how a duplicate shows up."
28 = "The bank moved money and the ledger doesn't know."
```

```csharp name=Reconciliation.cs
var ledger = new OrderedDictionary<string, long>
{
    ["dep-1"] = 10_000,
    ["fee-1"] = -50,
    ["dep-2"] = 5_000,
};
Line[] statement =
[
    new("dep-1", 10_000),
    new("fee-1", -55),
    new("chargeback-9", -2_500),
];

var bank = statement.GroupBy(l => l.Ref)
    .ToDictionary(g => g.Key, g => g.Sum(l => l.Cents));

var matched = new List<string>();
var ledgerOnly = new List<string>();
var diff = new List<string>();
foreach (var (id, cents) in ledger)
{
    if (!bank.TryGetValue(id, out var seen))
        ledgerOnly.Add(id);
    else if (seen != cents)
        diff.Add($"{id} (ledger {cents}, bank {seen})");
    else
        matched.Add(id);
}
var bankOnly = statement.Select(l => l.Ref)
    .Distinct()
    .Where(id => !ledger.ContainsKey(id));

Console.WriteLine($"matched:          [{string.Join(", ", matched)}]");
Console.WriteLine($"only in ledger:   [{string.Join(", ", ledgerOnly)}]");
Console.WriteLine($"only in bank:     [{string.Join(", ", bankOnly)}]");
Console.WriteLine($"different amount: [{string.Join(", ", diff)}]");

record Line(string Ref, long Cents);
```

```output
matched:          [dep-1]
only in ledger:   [dep-2]
only in bank:     [chargeback-9]
different amount: [fee-1 (ledger -50, bank -55)]
```

```notes
14 = "Add up by reference first: the bank may split one operation into two lines."
30 = "A reference that shows up twice in the statement is listed once."
```

## incidente-liquidacao.log

{{quiz:c4-incident-1}}

# Deeper: what the interviewer digs into

- Marketplace: sale, settlement and payout are three entries. A chargeback after the payout leaves the merchant in debt.
- A contended account, like fee revenue, doesn't need a locked balance: sum on demand or split into subaccounts.
- I prove the ledger every day: invariants, external reconciliation and alerts.

## marketplace.md

```md
# Marketplace with split
- **Sale** of 100: receivable +100, payable to merchant -90, commission -10.
- **Settlement**: bank +98 and acquirer fee +2, against receivable -100.
- **Payout**: payable to merchant +90, bank -90.
- **Chargeback** after the payout: bank -100, commission +10, payable to merchant +90.
- The merchant is now **in debt**. It is deducted from future sales or written off as a loss.
```

```notes
6 = "Write-off: debit a loss expense, credit the merchant's account. The report shows what the chargeback cost."
```

```panel
kind = "flow"
title = "The four entries"
steps = [
  "Sale",
  "Settlement",
  "Payout",
  "Chargeback",
]
```

## incidente-conta-disputada.log

{{quiz:c5-incident-1}}

## provar.md

```md
# Prove the ledger every day
- **Invariants**: sum zero per currency, every entry balanced, projection equal to the journal, no orphan leg.
- Then, the external **reconciliation**.
- A broken invariant or a nonzero suspense **wakes someone up**.
```

```panel
kind = "table"
title = "Alternatives"
header = ["Approach", "When it fits", "Risk"]
rows = [
  ["`balance` field with UPDATE", "prototype, points with no monetary value", "no history or audit"],
  ["Your own ledger in Postgres", "most fintechs", "a highly contended account needs design"],
  ["Event sourcing", "the history already is the model", "more complex; the ledger becomes a projection"],
  ["TigerBeetle or ledger as a service", "very high volume", "one more piece and dependency"],
]
```
