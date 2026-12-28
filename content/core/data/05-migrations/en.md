+++
title = "Migrations"
npc = "Friar Anselmo Lacre"
hello = [
  "Psst. Down here, every record has a number and a seal.",
  "Whoever tears up an old record to rewrite it wakes the whole catacomb.",
]
after = "A sealed record is never touched. Got it wrong? Write the next one."

[techniques.immutable-migration]
name = "An applied migration is immutable"
desc = "A script that already ran is never edited: the checksum catches it, and the fix becomes a new version."

[techniques.lock-timeout]
name = "lock_timeout in the migration"
desc = "The DDL gives up on the lock after a few seconds, the queue behind it moves and the deploy tries again."

[techniques.concurrent-index]
name = "CONCURRENTLY index"
desc = "CREATE INDEX CONCURRENTLY builds the index without blocking INSERT and UPDATE, outside a transaction."
+++

# Sealed record: the schema is code too

- A migration is a versioned script from version N to N+1; Flyway runs only the missing ones, in numeric order, and records them.
- An applied migration is immutable: the checksum flags any edit, and the fix is always a new version.
- In production Flyway changes the schema; Hibernate only validates, because update has no history and no review.

## ideia.md

```md
# Sealed record: the schema is code too
- **DDL** (Data Definition Language) is the SQL (Structured Query Language) that changes tables.
- **Migration**: a script that takes the database from version N to N+1. In Flyway: `V<version>__<description>.sql`.
- On startup, Flyway compares the folder with `flyway_schema_history`, runs what is missing **in numeric order** and records it.
- The history keeps a **checksum** of the whole text, comments included.
- **An applied migration is immutable.** Got it wrong? Write the next version.
- In production, Flyway changes the schema. Hibernate only checks it: `ddl-auto: validate`.
```

```notes
5 = "The checksum ignores only line endings: saving on Windows raises no false alarm."
7 = "Spring Boot runs Flyway before the EntityManagerFactory: Hibernate validates the already migrated schema."
```

```panel
kind = "table"
title = "Who maintains the schema"
caption = "Rollback in production: a new migration, moving forward."
header = ["Tool", "How it describes the change", "Watch out"]
rows = [
  ["Flyway", "numbered SQL: the exact DDL", "you write the rollback yourself"],
  ["Liquibase", "changeSets, declared rollback, many databases", "hides the DDL and the lock"],
  ["`ddl-auto=update`", "compares entities and alters on startup", "no history, never drops or renames"],
]
```

```panel
kind = "text"
track = "java"
title = "application.yml"
lines = [
  "`spring.jpa.hibernate.ddl-auto: validate`",
  "JPA (Jakarta Persistence API): the standard that Hibernate implements.",
]
```

```panel
kind = "text"
track = "ruby"
title = "Rails"
lines = [
  "`bin/rails db:migrate` applies what `schema_migrations` lacks.",
]
```

## Migrations.java

```java
import java.util.TreeMap;
import java.util.zip.CRC32;

public class Migrations {
    static int checksum(String sql) {
        CRC32 crc = new CRC32();
        crc.update(sql.getBytes());
        return (int) crc.getValue();
    }

    public static void main(String[] args) {
        // folder: version -> SQL, in numeric order
        var folder = new TreeMap<Integer, String>();
        folder.put(10, "create index ix on t(c);");
        folder.put(9, "alter table t add c int;");
        folder.put(1, "create table t(id int);");
        // history in the database: version -> checksum
        var history = new TreeMap<Integer, Integer>();
        for (var m : folder.entrySet()) {
            history.put(m.getKey(), checksum(m.getValue()));
            System.out.println("applied V" + m.getKey());
        }
        // someone "fixes" V1, which already ran
        folder.put(1, "create table t(id bigint);");
        for (var m : folder.entrySet()) {
            int stored = history.get(m.getKey());
            if (stored != checksum(m.getValue()))
                System.out.println("REJECTED: V"
                    + m.getKey() + " changed after"
                    + " being applied");
        }
        System.out.println("fix: a new V11");
    }
}
```

```output
applied V1
applied V9
applied V10
REJECTED: V1 changed after being applied
fix: a new V11
```

```notes
6 = "CRC32 (Cyclic Redundancy Check, 32 bits): changes with any single byte."
13 = "As text, \"V10\" would come before \"V9\" (it compares \"1\" with \"9\"). That is why the tool extracts the number from the name."
28 = "In real Flyway: `Migration checksum mismatch for migration version 1`."
```

```kotlin name=migrations.kt
import java.util.zip.CRC32

fun checksum(sql: String): Long =
    CRC32().apply { update(sql.toByteArray()) }.value

fun main() {
    // folder: version -> SQL, in numeric order
    val folder = sortedMapOf(
        10 to "create index ix on t(c);",
        9 to "alter table t add c int;",
        1 to "create table t(id int);",
    )
    // history in the database: version -> checksum
    val history = folder.mapValues { (version, sql) ->
        println("applied V$version")
        checksum(sql)
    }
    // someone "fixes" V1, which already ran
    folder[1] = "create table t(id bigint);"
    folder
        .filter { (v, sql) -> history[v] != checksum(sql) }
        .forEach { (v, _) ->
            println("REJECTED: V$v changed" +
                " after being applied")
        }
    println("fix: a new V11")
}
```

```output
applied V1
applied V9
applied V10
REJECTED: V1 changed after being applied
fix: a new V11
```

```notes
4 = "CRC32 (Cyclic Redundancy Check, 32 bits): changes with any single byte."
8 = "Int key: as text, \"V10\" would come before \"V9\"."
14 = "Instead of SchemaUtils.create, one script per change."
23 = "In real Flyway: `Migration checksum mismatch for migration version 1`."
```

```python name=migrations.py
# revision -> (previous revision, SQL); order here is irrelevant
folder = {
    "9f1c": ("b7e2", "create index ix on t(c)"),
    "4a0d": (None, "create table t(id int)"),
    "b7e2": ("4a0d", "alter table t add c int"),
}

def pending(current):
    # linear chain: each revision has a single next one
    following = {prev: rev for rev, (prev, _) in folder.items()}
    while current in following:
        current = following[current]
        yield current

def upgrade(current):
    for rev in pending(current):
        print(f"applied {rev}: {folder[rev][1]}")
        current = rev
    print("alembic_version:", current)
    return current

print("== empty database")
database = upgrade(None)
print("== next deploy, with one new revision")
folder["c3a8"] = ("9f1c", "alter table t add d text")
database = upgrade(database)
```

```output
== empty database
applied 4a0d: create table t(id int)
applied b7e2: alter table t add c int
applied 9f1c: create index ix on t(c)
alembic_version: 9f1c
== next deploy, with one new revision
applied c3a8: alter table t add d text
alembic_version: c3a8
```

```notes
3 = "The order comes from `down_revision`, not the file name."
10 = "With two heads, `upgrade head` refuses."
19 = "Alembic keeps only the current revision id, no checksum."
```

```typescript name=migrations.ts
import { crc32 } from "node:zlib";

// folder: version -> SQL; insertion order is irrelevant
const folder = new Map<number, string>([
  [10, "create index ix on t(c);"],
  [9, "alter table t add c int;"],
  [1, "create table t(id int);"],
]);
// sorted by version, as numbers
const versions = () =>
  [...folder.keys()].sort((a, b) => a - b);

// history in the database: version -> checksum
const history = new Map<number, number>();
for (const v of versions()) {
  history.set(v, crc32(folder.get(v)!));
  console.log(`applied V${v}`);
}
// someone "fixes" V1, which already ran
folder.set(1, "create table t(id bigint);");
for (const v of versions()) {
  if (history.get(v) !== crc32(folder.get(v)!))
    console.log(`REJECTED: V${v} changed after`
      + " being applied");
}
console.log("fix: a new V11");
```

```output
applied V1
applied V9
applied V10
REJECTED: V1 changed after being applied
fix: a new V11
```

```notes
11 = "Without a comparator, `sort()` gives 1, 10, 9."
16 = "CRC32: any changed byte shows."
23 = "Flyway: `Migration checksum mismatch`."
```

```go name=migrations.go
package main

import (
	"fmt"
	"hash/crc32"
	"maps"
	"slices"
)

func checksum(sql string) uint32 {
	return crc32.ChecksumIEEE([]byte(sql))
}

func main() {
	// folder: version -> SQL; a map has no order
	folder := map[int]string{
		10: "create index ix on t(c);",
		9:  "alter table t add c int;",
		1:  "create table t(id int);",
	}
	// history in the database: version -> checksum
	history := map[int]uint32{}
	for _, v := range slices.Sorted(maps.Keys(folder)) {
		history[v] = checksum(folder[v])
		fmt.Printf("applied V%d\n", v)
	}
	// someone "fixes" V1, which already ran
	folder[1] = "create table t(id bigint);"
	for _, v := range slices.Sorted(maps.Keys(folder)) {
		if history[v] != checksum(folder[v]) {
			fmt.Printf("REJECTED: V%d"+
				" changed after being applied\n", v)
		}
	}
	fmt.Println("fix: a new V11")
}
```

```output
applied V1
applied V9
applied V10
REJECTED: V1 changed after being applied
fix: a new V11
```

```notes
1 = "pgx only sends the SQL I write: a table changes by a migration, a deploy step such as `goose up`."
11 = "CRC32 (Cyclic Redundancy Check, 32 bits): changes with any single byte."
23 = "A map has no order: the versions are sorted as ints."
31 = "goose and golang-migrate keep no checksum: the edit goes unnoticed."
```

```php name=migrations.php
<?php

declare(strict_types=1);

// folder: version => SQL
$folder = [
    10 => "create index ix on t(c);",
    9 => "alter table t add c int;",
    1 => "create table t(id int);",
];
ksort($folder); // numeric order of the versions

// history in the database: version => checksum
$history = [];
foreach ($folder as $version => $sql) {
    $history[$version] = crc32($sql);
    echo "applied V", $version, "\n";
}

// someone "fixes" V1, which already ran
$folder[1] = "create table t(id bigint);";
foreach ($folder as $version => $sql) {
    if ($history[$version] !== crc32($sql)) {
        echo "REJECTED: V", $version,
            " changed after being applied\n";
    }
}
echo "fix: a new V11\n";
```

```output
applied V1
applied V9
applied V10
REJECTED: V1 changed after being applied
fix: a new V11
```

```notes
11 = "Integer keys sort as numbers: 9 comes before 10. As text, \"V10\" would come before \"V9\"."
16 = "`crc32()` gives a 32-bit checksum: changing a single byte of the file changes it."
20 = "Laravel keeps no checksum of a migration: the edit goes unnoticed."
```

```ruby name=migrations.rb
require "zlib"

# folder: version -> SQL; insertion order is irrelevant
folder = {
  10 => "create index ix on t(c);",
  9 => "alter table t add c int;",
  1 => "create table t(id int);"
}
# history in the database: version -> checksum
history = folder.sort.to_h do |version, sql|
  puts "applied V#{version}"
  [version, Zlib.crc32(sql)]
end
# someone "fixes" V1, which already ran
folder[1] = "create table t(id bigint);"
folder.sort.each do |version, sql|
  next if history[version] == Zlib.crc32(sql)

  puts "REJECTED: V#{version} changed after being applied"
end
puts "fix: a new V11"
```

```output
applied V1
applied V9
applied V10
REJECTED: V1 changed after being applied
fix: a new V11
```

```notes
10 = "`sort` orders numbers: 9 before 10. As text, \"V10\" would come first."
17 = "Active Record does not make this check."
```

## incidente-typo.log

{{quiz:c1-incident-1}}

# The queue behind the ALTER

- SELECT and writes coexist; almost every ALTER TABLE asks for ACCESS EXCLUSIVE, which conflicts with everything.
- A request waits for whoever holds the lock and for whoever is ahead in the queue: behind a long transaction, a millisecond ALTER stops the whole API.
- Against the wait: a lock_timeout of a few seconds in every migration, and deploy with retry.

## ideia.md

```md
# The queue behind the ALTER
- Every command takes a table lock. **SELECT**: ACCESS SHARE. **INSERT, UPDATE, DELETE**: ROW EXCLUSIVE. They coexist.
- Almost every **ALTER TABLE** asks for **ACCESS EXCLUSIVE**, which conflicts with everything, SELECT included.
- **The queue rule**: a request waits for whoever holds the lock **and** for whoever is ahead in the queue with a conflicting mode.
- Behind a long transaction, the ALTER waits, and every API (Application Programming Interface) request stops behind it.
- Two costs: the **wait** for the lock (whoever uses the table) and the **duration** of the command (what it does).
- Against the wait: `SET lock_timeout = '3s'` in every migration, via `spring.flyway.init-sqls`, and deploy with retry.
```

```notes
4 = "PostgreSQL does not cancel the report by itself; only a timeout takes someone out of the queue."
```

```panel
kind = "flow"
title = "Who waits for whom"
caption = "Pool of 10 connections, the HikariCP default: gone in seconds."
steps = [
  "report",
  "ALTER",
  "SELECT, INSERT, SELECT",
]
```

```panel
kind = "text"
track = "ruby"
title = "Rails"
lines = [
  "Rails has no `init-sqls`: the limit goes in the migration itself, with `execute`.",
]
```

## LockQueue.java

```java
import java.util.*;

public class LockQueue {
    enum Mode { ACCESS_SHARE, ROW_EXCLUSIVE,
        SHARE_UPDATE_EXCLUSIVE, SHARE,
        ACCESS_EXCLUSIVE }

    // what each mode conflicts with (Postgres docs)
    static Set<Mode> conflicts(Mode m) {
        return switch (m) {
            case ACCESS_SHARE ->
                EnumSet.of(Mode.ACCESS_EXCLUSIVE);
            case ROW_EXCLUSIVE -> EnumSet.of(
                Mode.SHARE, Mode.ACCESS_EXCLUSIVE);
            case SHARE_UPDATE_EXCLUSIVE -> EnumSet.of(
                Mode.SHARE_UPDATE_EXCLUSIVE,
                Mode.SHARE, Mode.ACCESS_EXCLUSIVE);
            case SHARE -> EnumSet.of(
                Mode.ROW_EXCLUSIVE,
                Mode.SHARE_UPDATE_EXCLUSIVE,
                Mode.ACCESS_EXCLUSIVE);
            case ACCESS_EXCLUSIVE ->
                EnumSet.allOf(Mode.class);
        };
    }

    record Request(String who, Mode mode) {}
    static List<Request> held = new ArrayList<>();
    static List<Request> queue = new ArrayList<>();

    // returns the blocker, or null if it runs
    static String blocker(Request r) {
        var c = conflicts(r.mode());
        for (var h : held)
            if (c.contains(h.mode())) return h.who();
        for (var q : queue)
            if (c.contains(q.mode()))
                return q.who() + ", queued";
        return null;
    }

    static void arrive(List<Request> requests) {
        for (var r : requests) {
            String b = blocker(r);
            (b == null ? held : queue).add(r);
            System.out.printf("%-9s %-16s %s%n",
                r.who(), r.mode(),
                b == null ? "runs" : "waits for " + b);
        }
        System.out.println("waiting: "
            + queue.size() + " of 5");
    }

    public static void main(String[] a) {
        System.out.println("== ADD COLUMN");
        arrive(List.of(
            new Request("report", Mode.ACCESS_SHARE),
            new Request("flyway", Mode.ACCESS_EXCLUSIVE),
            new Request("api-1", Mode.ACCESS_SHARE),
            new Request("api-2", Mode.ROW_EXCLUSIVE),
            new Request("api-3", Mode.ACCESS_SHARE)));

        System.out.println("== 3 s later: lock_timeout");
        var flyway = queue.remove(0);
        System.out.println(flyway.who() + "    canceling"
            + " statement due to lock timeout");
        var rest = List.copyOf(queue);
        queue.clear();
        arrive(rest);
    }
}
```

```output
== ADD COLUMN
report    ACCESS_SHARE     runs
flyway    ACCESS_EXCLUSIVE waits for report
api-1     ACCESS_SHARE     waits for flyway, queued
api-2     ROW_EXCLUSIVE    waits for flyway, queued
api-3     ACCESS_SHARE     waits for flyway, queued
waiting: 4 of 5
== 3 s later: lock_timeout
flyway    canceling statement due to lock timeout
api-1     ACCESS_SHARE     runs
api-2     ROW_EXCLUSIVE    runs
api-3     ACCESS_SHARE     runs
waiting: 0 of 5
```

```notes
36 = "The SELECT does not conflict with the report, but it conflicts with the ACCESS EXCLUSIVE requested before it."
65 = "The migration failed, the API did not."
```

```kotlin name=lock_queue.kt
enum class Mode {
    ACCESS_SHARE, ROW_EXCLUSIVE,
    SHARE_UPDATE_EXCLUSIVE, SHARE, ACCESS_EXCLUSIVE;

    // what each mode conflicts with (Postgres docs)
    val conflicts: Set<Mode>
        get() = when (this) {
            ACCESS_SHARE -> setOf(ACCESS_EXCLUSIVE)
            ROW_EXCLUSIVE -> setOf(SHARE, ACCESS_EXCLUSIVE)
            SHARE_UPDATE_EXCLUSIVE -> setOf(
                SHARE_UPDATE_EXCLUSIVE,
                SHARE, ACCESS_EXCLUSIVE)
            SHARE -> setOf(ROW_EXCLUSIVE,
                SHARE_UPDATE_EXCLUSIVE, ACCESS_EXCLUSIVE)
            ACCESS_EXCLUSIVE -> entries.toSet()
        }
}

data class Request(val who: String, val mode: Mode)
val held = mutableListOf<Request>()
val queue = mutableListOf<Request>()

// returns the blocker, or null if it runs
fun blocker(r: Request): String? {
    val c = r.mode.conflicts
    return held.firstOrNull { it.mode in c }?.who
        ?: queue.firstOrNull { it.mode in c }
            ?.let { "${it.who}, queued" }
}

fun arrive(requests: List<Request>) {
    for (r in requests) {
        val b = blocker(r)
        (if (b == null) held else queue).add(r)
        val state = b?.let { "waits for $it" } ?: "runs"
        println("${r.who.padEnd(9)} " +
            "${r.mode.name.padEnd(16)} $state")
    }
    println("waiting: ${queue.size} of 5")
}

fun main() {
    println("== ADD COLUMN")
    arrive(listOf(
        Request("report", Mode.ACCESS_SHARE),
        Request("flyway", Mode.ACCESS_EXCLUSIVE),
        Request("api-1", Mode.ACCESS_SHARE),
        Request("api-2", Mode.ROW_EXCLUSIVE),
        Request("api-3", Mode.ACCESS_SHARE)))

    println("== 3 s later: lock_timeout")
    val flyway = queue.removeFirst()
    println("${flyway.who}    canceling" +
        " statement due to lock timeout")
    val rest = queue.toList()
    queue.clear()
    arrive(rest)
}
```

```output
== ADD COLUMN
report    ACCESS_SHARE     runs
flyway    ACCESS_EXCLUSIVE waits for report
api-1     ACCESS_SHARE     waits for flyway, queued
api-2     ROW_EXCLUSIVE    waits for flyway, queued
api-3     ACCESS_SHARE     waits for flyway, queued
waiting: 4 of 5
== 3 s later: lock_timeout
flyway    canceling statement due to lock timeout
api-1     ACCESS_SHARE     runs
api-2     ROW_EXCLUSIVE    runs
api-3     ACCESS_SHARE     runs
waiting: 0 of 5
```

```notes
27 = "The SELECT does not conflict with the report, but it conflicts with the ACCESS EXCLUSIVE requested before it."
55 = "The migration failed, the API did not."
```

```python name=lock_queue.py
from enum import Enum, auto

class Mode(Enum):
    ACCESS_SHARE = auto()
    ROW_EXCLUSIVE = auto()
    SHARE_UPDATE_EXCLUSIVE = auto()
    SHARE = auto()
    ACCESS_EXCLUSIVE = auto()

# what each mode conflicts with (Postgres docs)
CONFLICTS = {
    Mode.ACCESS_SHARE: {Mode.ACCESS_EXCLUSIVE},
    Mode.ROW_EXCLUSIVE: {
        Mode.SHARE, Mode.ACCESS_EXCLUSIVE},
    Mode.SHARE_UPDATE_EXCLUSIVE: {
        Mode.SHARE_UPDATE_EXCLUSIVE,
        Mode.SHARE, Mode.ACCESS_EXCLUSIVE},
    Mode.SHARE: {
        Mode.ROW_EXCLUSIVE,
        Mode.SHARE_UPDATE_EXCLUSIVE,
        Mode.ACCESS_EXCLUSIVE},
    Mode.ACCESS_EXCLUSIVE: set(Mode),
}

held, queue = [], []

# returns the blocker, or None if it runs
def blocker(mode):
    for who, other in held:
        if other in CONFLICTS[mode]:
            return who
    for who, other in queue:
        if other in CONFLICTS[mode]:
            return who + ", queued"
    return None

def arrive(requests):
    for who, mode in requests:
        b = blocker(mode)
        (held if b is None else queue).append((who, mode))
        state = "runs" if b is None else "waits for " + b
        print(f"{who:<9} {mode.name:<16} {state}")
    print(f"waiting: {len(queue)} of 5")

print("== ADD COLUMN")
arrive([("report", Mode.ACCESS_SHARE),
        ("alembic", Mode.ACCESS_EXCLUSIVE),
        ("api-1", Mode.ACCESS_SHARE),
        ("api-2", Mode.ROW_EXCLUSIVE),
        ("api-3", Mode.ACCESS_SHARE)])

print("== 3 s later: lock_timeout")
who, _ = queue.pop(0)
print(who + "   canceling statement due to lock timeout")
rest = queue[:]
queue.clear()
arrive(rest)
```

```output
== ADD COLUMN
report    ACCESS_SHARE     runs
alembic   ACCESS_EXCLUSIVE waits for report
api-1     ACCESS_SHARE     waits for alembic, queued
api-2     ROW_EXCLUSIVE    waits for alembic, queued
api-3     ACCESS_SHARE     waits for alembic, queued
waiting: 4 of 5
== 3 s later: lock_timeout
alembic   canceling statement due to lock timeout
api-1     ACCESS_SHARE     runs
api-2     ROW_EXCLUSIVE    runs
api-3     ACCESS_SHARE     runs
waiting: 0 of 5
```

```notes
48 = "The SELECT does not conflict with the report, but it does with the ACCESS EXCLUSIVE that asked first."
53 = "The migration failed, the API did not."
47 = "By default, one PostgreSQL `upgrade head` is one transaction."
```

```typescript name=lock-queue.ts
const MODES = ["ACCESS_SHARE", "ROW_EXCLUSIVE",
  "SHARE_UPDATE_EXCLUSIVE", "SHARE",
  "ACCESS_EXCLUSIVE"] as const;
type Mode = typeof MODES[number];

// what each mode conflicts with (Postgres docs)
const CONFLICTS: Record<Mode, readonly Mode[]> = {
  ACCESS_SHARE: ["ACCESS_EXCLUSIVE"],
  ROW_EXCLUSIVE: ["SHARE", "ACCESS_EXCLUSIVE"],
  SHARE_UPDATE_EXCLUSIVE: [
    "SHARE_UPDATE_EXCLUSIVE",
    "SHARE", "ACCESS_EXCLUSIVE"],
  SHARE: ["ROW_EXCLUSIVE",
    "SHARE_UPDATE_EXCLUSIVE", "ACCESS_EXCLUSIVE"],
  ACCESS_EXCLUSIVE: MODES,
};

type Request = { who: string; mode: Mode };
const held: Request[] = [];
let queue: Request[] = [];

// returns the blocker, or null if it runs
function blocker(mode: Mode): string | null {
  const c = CONFLICTS[mode];
  for (const h of held)
    if (c.includes(h.mode)) return h.who;
  for (const q of queue)
    if (c.includes(q.mode))
      return `${q.who}, queued`;
  return null;
}

function arrive(requests: Request[]) {
  for (const r of requests) {
    const b = blocker(r.mode);
    (b === null ? held : queue).push(r);
    const state = b === null ? "runs" : `waits for ${b}`;
    console.log(
      `${r.who.padEnd(9)} ${r.mode.padEnd(16)} ${state}`);
  }
  console.log(`waiting: ${queue.length} of 5`);
}

console.log("== ADD COLUMN");
arrive([
  { who: "report", mode: "ACCESS_SHARE" },
  { who: "migration", mode: "ACCESS_EXCLUSIVE" },
  { who: "api-1", mode: "ACCESS_SHARE" },
  { who: "api-2", mode: "ROW_EXCLUSIVE" },
  { who: "api-3", mode: "ACCESS_SHARE" },
]);

console.log("== 3 s later: lock_timeout");
const migration = queue.shift()!;
console.log(`${migration.who}    canceling`
  + " statement due to lock timeout");
const rest = queue;
queue = [];
arrive(rest);
```

```output
== ADD COLUMN
report    ACCESS_SHARE     runs
migration ACCESS_EXCLUSIVE waits for report
api-1     ACCESS_SHARE     waits for migration, queued
api-2     ROW_EXCLUSIVE    waits for migration, queued
api-3     ACCESS_SHARE     waits for migration, queued
waiting: 4 of 5
== 3 s later: lock_timeout
migration    canceling statement due to lock timeout
api-1     ACCESS_SHARE     runs
api-2     ROW_EXCLUSIVE    runs
api-3     ACCESS_SHARE     runs
waiting: 0 of 5
```

```notes
27 = "The SELECT queues behind the ALTER."
55 = "The migration failed, the API did not."
```

```go name=lock_queue.go
package main

import (
	"fmt"
	"slices"
)

type Mode int

const (
	accessShare Mode = iota
	rowExclusive
	shareUpdateExclusive
	share
	accessExclusive
)

var names = [...]string{"ACCESS_SHARE",
	"ROW_EXCLUSIVE", "SHARE_UPDATE_EXCLUSIVE",
	"SHARE", "ACCESS_EXCLUSIVE"}

// what each mode conflicts with (Postgres docs)
var conflicts = map[Mode][]Mode{
	accessShare:  {accessExclusive},
	rowExclusive: {share, accessExclusive},
	shareUpdateExclusive: {shareUpdateExclusive,
		share, accessExclusive},
	share: {rowExclusive, shareUpdateExclusive,
		accessExclusive},
	accessExclusive: {accessShare, rowExclusive,
		shareUpdateExclusive, share, accessExclusive},
}

type Request struct {
	who  string
	mode Mode
}

var held, queue []Request

// returns the blocker, or "" if it runs
func blocker(r Request) string {
	c := conflicts[r.mode]
	for _, h := range held {
		if slices.Contains(c, h.mode) {
			return h.who
		}
	}
	for _, q := range queue {
		if slices.Contains(c, q.mode) {
			return q.who + ", queued"
		}
	}
	return ""
}

func arrive(requests []Request) {
	for _, r := range requests {
		state := "runs"
		if b := blocker(r); b == "" {
			held = append(held, r)
		} else {
			queue = append(queue, r)
			state = "waits for " + b
		}
		fmt.Printf("%-9s %-16s %s\n",
			r.who, names[r.mode], state)
	}
	fmt.Printf("waiting: %d of 5\n", len(queue))
}

func main() {
	fmt.Println("== ADD COLUMN")
	arrive([]Request{
		{"report", accessShare},
		{"migrate", accessExclusive},
		{"api-1", accessShare},
		{"api-2", rowExclusive},
		{"api-3", accessShare},
	})

	fmt.Println("== 3 s later: lock_timeout")
	migration := queue[0]
	fmt.Println(migration.who + "   canceling" +
		" statement due to lock timeout")
	rest := slices.Clone(queue[1:])
	queue = nil
	arrive(rest)
}
```

```output
== ADD COLUMN
report    ACCESS_SHARE     runs
migrate   ACCESS_EXCLUSIVE waits for report
api-1     ACCESS_SHARE     waits for migrate, queued
api-2     ROW_EXCLUSIVE    waits for migrate, queued
api-3     ACCESS_SHARE     waits for migrate, queued
waiting: 4 of 5
== 3 s later: lock_timeout
migrate   canceling statement due to lock timeout
api-1     ACCESS_SHARE     runs
api-2     ROW_EXCLUSIVE    runs
api-3     ACCESS_SHARE     runs
waiting: 0 of 5
```

```notes
49 = "The SELECT does not conflict with the report, but it does with the ACCESS EXCLUSIVE that asked first."
84 = "The migration failed, the API did not."
```

```php name=lock_queue.php
<?php

declare(strict_types=1);

enum Mode
{
    case ACCESS_SHARE;
    case ROW_EXCLUSIVE;
    case SHARE_UPDATE_EXCLUSIVE;
    case SHARE;
    case ACCESS_EXCLUSIVE;

    // what each mode conflicts with (Postgres docs)
    /** @return list<Mode> */
    public function conflicts(): array
    {
        return match ($this) {
            self::ACCESS_SHARE => [self::ACCESS_EXCLUSIVE],
            self::ROW_EXCLUSIVE => [
                self::SHARE, self::ACCESS_EXCLUSIVE],
            self::SHARE_UPDATE_EXCLUSIVE => [
                self::SHARE_UPDATE_EXCLUSIVE,
                self::SHARE, self::ACCESS_EXCLUSIVE],
            self::SHARE => [self::ROW_EXCLUSIVE,
                self::SHARE_UPDATE_EXCLUSIVE,
                self::ACCESS_EXCLUSIVE],
            self::ACCESS_EXCLUSIVE => self::cases(),
        };
    }
}

final class Table
{
    /** @var array<string, Mode> */
    private array $held = [];
    /** @var array<string, Mode> */
    public array $queue = [];

    // who blocks this mode, or null if it runs
    private function blocker(Mode $mode): ?string
    {
        $conflicts = $mode->conflicts();
        foreach ($this->held as $who => $held) {
            if (in_array($held, $conflicts, true)) {
                return $who;
            }
        }
        foreach ($this->queue as $who => $queued) {
            if (in_array($queued, $conflicts, true)) {
                return "$who, queued";
            }
        }
        return null;
    }

    /** @param array<string, Mode> $requests */
    public function arrive(array $requests): void
    {
        foreach ($requests as $who => $mode) {
            $blocker = $this->blocker($mode);
            if ($blocker === null) {
                $this->held[$who] = $mode;
            } else {
                $this->queue[$who] = $mode;
            }
            printf("%-9s %-16s %s\n", $who, $mode->name,
                $blocker ? "waits for $blocker" : "runs");
        }
        echo "waiting: ", count($this->queue), " of 5\n";
    }
}

$table = new Table();
echo "== ADD COLUMN\n";
$table->arrive([
    "report" => Mode::ACCESS_SHARE,
    "flyway" => Mode::ACCESS_EXCLUSIVE,
    "api-1" => Mode::ACCESS_SHARE,
    "api-2" => Mode::ROW_EXCLUSIVE,
    "api-3" => Mode::ACCESS_SHARE,
]);

echo "== 3 s later: lock_timeout\n";
unset($table->queue["flyway"]);
echo "flyway    canceling statement due to lock timeout\n";
$rest = $table->queue;
$table->queue = [];
$table->arrive($rest);
```

```output
== ADD COLUMN
report    ACCESS_SHARE     runs
flyway    ACCESS_EXCLUSIVE waits for report
api-1     ACCESS_SHARE     waits for flyway, queued
api-2     ROW_EXCLUSIVE    waits for flyway, queued
api-3     ACCESS_SHARE     waits for flyway, queued
waiting: 4 of 5
== 3 s later: lock_timeout
flyway    canceling statement due to lock timeout
api-1     ACCESS_SHARE     runs
api-2     ROW_EXCLUSIVE    runs
api-3     ACCESS_SHARE     runs
waiting: 0 of 5
```

```notes
48 = "The SELECT does not conflict with the report, but it conflicts with the ACCESS EXCLUSIVE requested before it."
84 = "The migration failed, the API did not."
```

```ruby name=lock_queue.rb
# what each mode conflicts with (Postgres docs)
CONFLICTS = {
  access_share: %i[access_exclusive],
  row_exclusive: %i[share access_exclusive],
  share_update_exclusive: %i[share_update_exclusive share access_exclusive],
  share: %i[row_exclusive share_update_exclusive access_exclusive],
  access_exclusive: %i[access_share row_exclusive share_update_exclusive share access_exclusive]
}.freeze

Request = Data.define(:who, :mode)

class LockTable
  attr_reader :queue

  def initialize
    @held = []
    @queue = []
  end

  def arrive(requests)
    requests.each do |request|
      blocker = blocker_of(request.mode)
      (blocker ? @queue : @held) << request
      state = blocker ? "waits for #{blocker}" : "runs"
      puts "#{request.who.ljust(9)} #{request.mode.upcase.to_s.ljust(16)} #{state}"
    end
    puts "waiting: #{@queue.size} of 5"
  end

  private

  # returns the blocker, or nil if it runs
  def blocker_of(mode)
    conflicts = CONFLICTS.fetch(mode)
    holder = @held.find { conflicts.include?(it.mode) }
    return holder.who if holder

    ahead = @queue.find { conflicts.include?(it.mode) }
    "#{ahead.who}, queued" if ahead
  end
end

table = LockTable.new
puts "== ADD COLUMN"
requests = [
  Request.new("report", :access_share),
  Request.new("migration", :access_exclusive),
  Request.new("api-1", :access_share),
  Request.new("api-2", :row_exclusive),
  Request.new("api-3", :access_share)
]
table.arrive(requests)

puts "== 3 s later: lock_timeout"
migration = table.queue.shift
puts "#{migration.who.ljust(9)} canceling statement due to lock timeout"
rest = table.queue.slice!(0..)
table.arrive(rest)
```

```output
== ADD COLUMN
report    ACCESS_SHARE     runs
migration ACCESS_EXCLUSIVE waits for report
api-1     ACCESS_SHARE     waits for migration, queued
api-2     ROW_EXCLUSIVE    waits for migration, queued
api-3     ACCESS_SHARE     waits for migration, queued
waiting: 4 of 5
== 3 s later: lock_timeout
migration canceling statement due to lock timeout
api-1     ACCESS_SHARE     runs
api-2     ROW_EXCLUSIVE    runs
api-3     ACCESS_SHARE     runs
waiting: 0 of 5
```

```notes
23 = "SELECT waits behind the earlier ACCESS EXCLUSIVE."
56 = "Only the migration failed."
```

## incidente-pg-locks.log

{{quiz:c2-incident-1}}

# The DDL that doesn't lock

- Against the duration, I pick the form: ADD COLUMN without a volatile default, DROP and RENAME touch only the catalog; a type change or volatile default rewrites the table under the lock.
- A plain CREATE INDEX takes SHARE and blocks writes for the whole build; CONCURRENTLY blocks nobody, but cannot run in a transaction and goes in its own migration.
- NOT NULL on a big table: CHECK NOT VALID, VALIDATE, then SET NOT NULL, which does not scan.

## ideia.md

```md
# The DDL that doesn't lock
- A strong lock is fine **if it lasts milliseconds**. What hurts is a command scanning or rewriting the table under the lock.
- **Catalog only**: ADD COLUMN without a volatile default (PostgreSQL 11+), DROP COLUMN, RENAME.
- **Rewrites or scans**: ALTER COLUMN TYPE, volatile default, direct SET NOT NULL.
- **Index**: `CREATE INDEX CONCURRENTLY`, alone in a migration, because it cannot run in a transaction.
- **NOT NULL**: `CHECK (col IS NOT NULL) NOT VALID` is instant; `VALIDATE` scans without blocking reads or writes; `SET NOT NULL` reuses the CHECK.
```

```notes
5 = "Flyway runs each migration in a transaction: ALTER plus CREATE INDEX in one file holds ACCESS EXCLUSIVE until the index is done."
6 = "On a million rows, SET NOT NULL took 59 ms scanning and 0.7 ms with the CHECK validated first (PostgreSQL 16)."
```

```panel
kind = "table"
title = "Lock and cost of each DDL"
header = ["Command", "Lock", "Blocks", "Rewrites or scans?"]
rows = [
  ["ADD COLUMN without default", "ACCESS EXCLUSIVE", "all, briefly", "no: catalog only"],
  ["ADD COLUMN DEFAULT clock_timestamp()", "ACCESS EXCLUSIVE", "everything", "rewrites"],
  ["ALTER COLUMN TYPE", "ACCESS EXCLUSIVE", "everything", "rewrites"],
  ["SET NOT NULL", "ACCESS EXCLUSIVE", "everything", "scans, without a valid CHECK"],
  ["CREATE INDEX", "SHARE", "INSERT, UPDATE, DELETE", "scans the whole build"],
  ["CREATE INDEX CONCURRENTLY", "SHARE UPDATE EXCLUSIVE", "only another DDL", "scans twice"],
]
```

```panel
kind = "text"
track = "ruby"
title = "Rails"
lines = [
  "Each migration runs in a transaction; `algorithm: :concurrently` needs `disable_ddl_transaction!`.",
  "There are `validate: false` and `validate_foreign_key`.",
]
```

## armadilha.sql

{{quiz:c3-trap-1}}

## incidente-tipo.log

{{quiz:c3-incident-1}}

# Expand/contract: two versions, one database

- In a rolling update and in a rollback, two versions of the code use the same database: every migration serves the current version and the previous one.
- A breaking change becomes several releases: expand, write to both, backfill, read the new one, contract.
- The backfill runs outside the migration, in short, resumable batches.

## ideia.md

```md
# Expand/contract: two versions, one database
- In a rolling update, new and old serve together; a rollback brings the old one back to the new one's database.
- So **every migration serves two versions**: the one running and the previous one.
- A breaking change (rename, remove, change type) becomes several releases.
- **Expand**: a new, nullable column. The code writes to both. Backfill. Reads move to the new one.
- **Contract**: drop in a later release, when no live version, and no rollback target, uses the old one.
- **Backfill outside the migration**: batches by PK (Primary Key) range, a pause, resumable through `IS NULL`.
- One UPDATE holds row locks and generates WAL (Write-Ahead Log) at once: replicas lag.
- Price: 4 or 5 deploys. Gain: a safe rollback at every step.
```

```notes
4 = "A type change too: a new column, instead of the ALTER COLUMN TYPE of V33."
5 = "Alternative: a trigger in the database copies from one column to the other."
```

```panel
kind = "flow"
title = "The steps"
steps = [
  "expand: nullable column",
  "v2 writes to both",
  "backfill",
  "v3 reads the new one",
  "contract: drop",
]
```

```panel
kind = "text"
title = "One backfill batch (keyset)"
lines = [
  "`UPDATE orders SET amount_cents = (amount * 100)::bigint`",
  "`WHERE id > :last AND id <= :last + 5000`",
  "`AND amount_cents IS NULL;`",
]
```

```panel
kind = "text"
track = "ruby"
title = "Rails"
lines = [
  "`remove_column` with the type can be rolled back, but the column comes back empty.",
]
```

## incidente-rename.log

{{quiz:c4-incident-1}}

## ExpandContract.java

```java
import java.util.List;
import java.util.Set;

public class ExpandContract {
    record Version(String name, List<String> uses,
                   List<String> writes) {}
    static final String V = "amount";
    static final String C = "amount_cents";
    // v2 reads amount, v3 reads amount_cents
    static final Version
        v1 = new Version("v1", List.of(V), List.of(V)),
        v2 = new Version("v2",
            List.of(V, C), List.of(V, C)),
        v3 = new Version("v3",
            List.of(V, C), List.of(V, C)),
        v4 = new Version("v4", List.of(C), List.of(C));

    // null if the version works with the schema
    static String error(Version v, Set<String> cols,
                        Set<String> notNull) {
        for (var c : v.uses())
            if (!cols.contains(c)) return "missing " + c;
        for (var c : notNull)
            if (!v.writes().contains(c))
                return "INSERT without " + c;
        return null;
    }

    static void step(String name, Set<String> cols,
            Set<String> notNull, Version... live) {
        var s = new StringBuilder(
            "%-15s".formatted(name));
        for (var v : live) {
            String e = error(v, cols, notNull);
            s.append(" " + v.name()).append(
                e == null ? " ok" : " BREAKS: " + e);
        }
        System.out.println(s);
    }

    public static void main(String[] a) {
        var vc = Set.of(V, C);
        System.out.println("== a single migration");
        step("V20 converts", Set.of(C), Set.of(C),
            v1, v4);
        System.out.println("== expand/contract");
        step("V20 expand", vc, Set.of(V), v1, v2);
        step("V21 not null", vc, vc, v2, v3);
        step("V22 null amount", vc, Set.of(C), v3, v4);
        step("V23 contract", Set.of(C), Set.of(C), v4);
    }
}
```

```output
== a single migration
V20 converts    v1 BREAKS: missing amount v4 ok
== expand/contract
V20 expand      v1 ok v2 ok
V21 not null    v2 ok v3 ok
V22 null amount v3 ok v4 ok
V23 contract    v4 ok
```

```notes
23 = "A NOT NULL that the version does not write breaks the INSERT: that is why V22 comes before v4."
44 = "v1 runs on the old pods and is the rollback target."
50 = "v3 still writes amount: the contract waits for it to leave the rollback."
```

```kotlin name=expand_contract.kt
const val V = "amount"
const val C = "amount_cents"

data class Version(
    val name: String,
    val uses: Set<String>,
    val writes: Set<String> = uses,
)

// v2 reads amount, v3 reads amount_cents
val v1 = Version("v1", setOf(V))
val v2 = Version("v2", setOf(V, C))
val v3 = Version("v3", setOf(V, C))
val v4 = Version("v4", setOf(C))

// null if the version works with the schema
fun error(v: Version, cols: Set<String>,
          notNull: Set<String>): String? {
    val missing = v.uses.firstOrNull { it !in cols }
    val unset = notNull.firstOrNull { it !in v.writes }
    return missing?.let { "missing $it" }
        ?: unset?.let { "INSERT without $it" }
}

fun step(name: String, cols: Set<String>,
         notNull: Set<String>, vararg live: Version) {
    val states = live.joinToString(" ") { v ->
        val e = error(v, cols, notNull)
        "${v.name} ${e?.let { "BREAKS: $it" } ?: "ok"}"
    }
    println("${name.padEnd(15)} $states")
}

fun main() {
    val vc = setOf(V, C)
    println("== a single migration")
    step("V20 converts", setOf(C), setOf(C), v1, v4)
    println("== expand/contract")
    step("V20 expand", vc, setOf(V), v1, v2)
    step("V21 not null", vc, vc, v2, v3)
    step("V22 null amount", vc, setOf(C), v3, v4)
    step("V23 contract", setOf(C), setOf(C), v4)
}
```

```output
== a single migration
V20 converts    v1 BREAKS: missing amount v4 ok
== expand/contract
V20 expand      v1 ok v2 ok
V21 not null    v2 ok v3 ok
V22 null amount v3 ok v4 ok
V23 contract    v4 ok
```

```notes
11 = "v1 runs on the old pods and is the rollback target."
20 = "A NOT NULL that the version does not write breaks the INSERT: that is why V22 comes before v4."
41 = "v3 still writes amount: the contract waits for it to leave the rollback."
```

```python name=expand_contract.py
from dataclasses import dataclass

@dataclass(frozen=True)
class Version:
    name: str
    uses: tuple[str, ...]
    writes: tuple[str, ...]

V, C = "amount", "amount_cents"
# v2 reads amount, v3 reads amount_cents
v1 = Version("v1", (V,), (V,))
v2 = Version("v2", (V, C), (V, C))
v3 = Version("v3", (V, C), (V, C))
v4 = Version("v4", (C,), (C,))

# None if the version works with the schema
def error(v, cols, not_null):
    for c in v.uses:
        if c not in cols:
            return "missing " + c
    for c in sorted(not_null):
        if c not in v.writes:
            return "INSERT without " + c
    return None

def step(name, cols, not_null, *live):
    parts = [f"{name:<15}"]
    for v in live:
        e = error(v, cols, not_null)
        parts.append(
            f"{v.name} {'ok' if e is None else 'BREAKS: ' + e}")
    print(" ".join(parts))

vc = {V, C}
print("== a single migration")
step("V20 converts", {C}, {C}, v1, v4)
print("== expand/contract")
step("V20 expand", vc, {V}, v1, v2)
step("V21 not null", vc, vc, v2, v3)
step("V22 null amount", vc, {C}, v3, v4)
step("V23 contract", {C}, {C}, v4)
```

```output
== a single migration
V20 converts    v1 BREAKS: missing amount v4 ok
== expand/contract
V20 expand      v1 ok v2 ok
V21 not null    v2 ok v3 ok
V22 null amount v3 ok v4 ok
V23 contract    v4 ok
```

```notes
21 = "A NOT NULL column the version does not write breaks the INSERT: that is why V22 comes before v4."
11 = "v1 runs on the old pods and is the rollback target."
13 = "v3 still writes amount: the contract waits for it to leave the rollback."
```

```typescript name=expand-contract.ts
type Version = {
  name: string;
  uses: string[];
  writes: string[];
};

const V = "amount", C = "amount_cents";
// v2 reads amount, v3 reads amount_cents
const version = (name: string, ...cols: string[]) =>
  ({ name, uses: cols, writes: cols });
const v1 = version("v1", V), v2 = version("v2", V, C),
  v3 = version("v3", V, C), v4 = version("v4", C);

// null if the version works with the schema
function error(v: Version, cols: Set<string>,
    notNull: Set<string>): string | null {
  for (const c of v.uses)
    if (!cols.has(c)) return `missing ${c}`;
  for (const c of notNull)
    if (!v.writes.includes(c))
      return `INSERT without ${c}`;
  return null;
}

function step(name: string, cols: Set<string>,
    notNull: Set<string>, ...live: Version[]) {
  let s = name.padEnd(15);
  for (const v of live) {
    const e = error(v, cols, notNull);
    s += ` ${v.name}`
      + (e === null ? " ok" : ` BREAKS: ${e}`);
  }
  console.log(s);
}

const vc = new Set([V, C]);
const only = (c: string) => new Set([c]);
console.log("== a single migration");
step("V20 converts", only(C), only(C), v1, v4);
console.log("== expand/contract");
step("V20 expand", vc, only(V), v1, v2);
step("V21 not null", vc, vc, v2, v3);
step("V22 null amount", vc, only(C), v3, v4);
step("V23 contract", only(C), only(C), v4);
```

```output
== a single migration
V20 converts    v1 BREAKS: missing amount v4 ok
== expand/contract
V20 expand      v1 ok v2 ok
V21 not null    v2 ok v3 ok
V22 null amount v3 ok v4 ok
V23 contract    v4 ok
```

```notes
19 = "Unwritten NOT NULL breaks INSERT: V22 precedes v4."
11 = "v1: old pods, rollback target."
12 = "v3 still writes amount."
```

```go name=expand_contract.go
package main

import (
	"fmt"
	"slices"
)

type Version struct {
	name         string
	uses, writes []string
}

const V, C = "amount", "amount_cents"

// v2 reads amount, v3 reads amount_cents
var (
	v1 = Version{"v1", []string{V}, []string{V}}
	v2 = Version{"v2", []string{V, C}, []string{V, C}}
	v3 = Version{"v3", []string{V, C}, []string{V, C}}
	v4 = Version{"v4", []string{C}, []string{C}}
)

// "" if the version works with the schema
func problem(v Version, cols, notNull []string) string {
	for _, c := range v.uses {
		if !slices.Contains(cols, c) {
			return "missing " + c
		}
	}
	for _, c := range notNull {
		if !slices.Contains(v.writes, c) {
			return "INSERT without " + c
		}
	}
	return ""
}

func step(name string, cols, notNull []string,
	live ...Version) {
	fmt.Printf("%-15s", name)
	for _, v := range live {
		state := "ok"
		if e := problem(v, cols, notNull); e != "" {
			state = "BREAKS: " + e
		}
		fmt.Print(" ", v.name, " ", state)
	}
	fmt.Println()
}

func main() {
	vc, v, c := []string{V, C}, []string{V}, []string{C}
	fmt.Println("== a single migration")
	step("V20 converts", c, c, v1, v4)
	fmt.Println("== expand/contract")
	step("V20 expand", vc, v, v1, v2)
	step("V21 not null", vc, vc, v2, v3)
	step("V22 null amount", vc, c, v3, v4)
	step("V23 contract", c, c, v4)
}
```

```output
== a single migration
V20 converts    v1 BREAKS: missing amount v4 ok
== expand/contract
V20 expand      v1 ok v2 ok
V21 not null    v2 ok v3 ok
V22 null amount v3 ok v4 ok
V23 contract    v4 ok
```

```notes
30 = "A NOT NULL column the version does not write breaks the INSERT: that is why V22 comes before v4."
17 = "v1 runs on old pods: the rollback target."
19 = "v3 still writes amount: the contract waits."
```

```php name=expand_contract.php
<?php

declare(strict_types=1);

const OLD = "amount";
const NEW_COLUMN = "amount_cents";

final readonly class Version
{
    /**
     * @param list<string> $uses
     * @param list<string> $writes
     */
    public function __construct(public string $name,
        public array $uses, public array $writes) {}

    // null if the version works with the schema
    /**
     * @param list<string> $columns
     * @param list<string> $notNull
     */
    public function error(array $columns, array $notNull): ?string
    {
        $missing = array_diff($this->uses, $columns);
        if ($missing !== []) {
            return "missing " . array_first($missing);
        }
        $unwritten = array_diff($notNull, $this->writes);
        return $unwritten !== []
            ? "INSERT without " . array_first($unwritten) : null;
    }
}

/**
 * @param list<string> $columns
 * @param list<string> $notNull
 */
function step(string $name, array $columns, array $notNull,
    Version ...$live): void
{
    $line = str_pad($name, 15);
    foreach ($live as $version) {
        $error = $version->error($columns, $notNull);
        $line .= " {$version->name} "
            . ($error === null ? "ok" : "BREAKS: $error");
    }
    echo $line, "\n";
}

// v2 reads amount, v3 reads amount_cents
$v1 = new Version("v1", [OLD], [OLD]);
$v2 = new Version("v2", [OLD, NEW_COLUMN], [OLD, NEW_COLUMN]);
$v3 = new Version("v3", [OLD, NEW_COLUMN], [OLD, NEW_COLUMN]);
$v4 = new Version("v4", [NEW_COLUMN], [NEW_COLUMN]);

$both = [OLD, NEW_COLUMN];
echo "== a single migration\n";
step("V20 converts", [NEW_COLUMN], [NEW_COLUMN], $v1, $v4);
echo "== expand/contract\n";
step("V20 expand", $both, [OLD], $v1, $v2);
step("V21 not null", $both, $both, $v2, $v3);
step("V22 null amount", $both, [NEW_COLUMN], $v3, $v4);
step("V23 contract", [NEW_COLUMN], [NEW_COLUMN], $v4);
```

```output
== a single migration
V20 converts    v1 BREAKS: missing amount v4 ok
== expand/contract
V20 expand      v1 ok v2 ok
V21 not null    v2 ok v3 ok
V22 null amount v3 ok v4 ok
V23 contract    v4 ok
```

```notes
26 = "`array_first()` (PHP 8.5) returns the first value."
28 = "A NOT NULL column the version does not write breaks its INSERT: V22 comes before v4."
```

```ruby name=expand_contract.rb
Version = Data.define(:name, :uses, :writes) do
  def self.of(name, *columns) = new(name:, uses: columns, writes: columns)

  # nil if the version works with the schema
  def error(cols, not_null)
    missing = (uses - cols).first
    return "missing #{missing}" if missing

    unset = (not_null - writes).first
    "INSERT without #{unset}" if unset
  end
end

V = "amount".freeze
C = "amount_cents".freeze
# v2 reads amount, v3 reads amount_cents
v1 = Version.of("v1", V)
v2 = Version.of("v2", V, C)
v3 = Version.of("v3", V, C)
v4 = Version.of("v4", C)

def step(name, cols, not_null, *live)
  states = live.map do |v|
    error = v.error(cols, not_null)
    "#{v.name} #{error ? "BREAKS: #{error}" : "ok"}"
  end
  puts "#{name.ljust(15)} #{states.join(" ")}"
end

vc = [V, C]
puts "== a single migration"
step("V20 converts", [C], [C], v1, v4)
puts "== expand/contract"
step("V20 expand", vc, [V], v1, v2)
step("V21 not null", vc, vc, v2, v3)
step("V22 null amount", vc, [C], v3, v4)
step("V23 contract", [C], [C], v4)
```

```output
== a single migration
V20 converts    v1 BREAKS: missing amount v4 ok
== expand/contract
V20 expand      v1 ok v2 ok
V21 not null    v2 ok v3 ok
V22 null amount v3 ok v4 ok
V23 contract    v4 ok
```

```notes
10 = "A NOT NULL the version does not write breaks INSERT."
17 = "v1: old pods and rollback target."
19 = "v3 still writes amount."
```

# Going deeper: what the interviewer digs into

- A CONCURRENTLY that fails leaves the index INVALID, and IF NOT EXISTS hides it: the rewritten script does DROP INDEX CONCURRENTLY IF EXISTS first.
- lock_timeout limits the wait and statement_timeout the duration; the index script uses statement_timeout = 0.
- A slow migration at startup dies by the probe: bigger teams migrate in a Job. Flyway's transactional advisory lock blocks CONCURRENTLY.
- Parallel branches: a CI check, date-and-time versions and renumbering before the merge; outOfOrder in production, no.

## incidente-indice-invalido.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# The migration outside startup
- Five pods start together: Flyway's **advisory lock** lets one migrate; the others wait and find everything done.
- A slow migration at startup holds the pod until the probe kills it midway.
- Bigger teams migrate in a Kubernetes **Job** or a pipeline step, with `spring.flyway.enabled=false` in the application.
- Two timeouts: `lock_timeout` limits the **wait**, `statement_timeout` limits the **duration**.
- A big index can take an hour: a global `statement_timeout` would kill it midway and leave another one INVALID.
```

```notes
6 = "Only in the index script: `SET statement_timeout = 0`, keeping the `lock_timeout`."
```

```panel
kind = "table"
title = "Parallel branches"
caption = "What works: a CI (Continuous Integration) check, date-and-time versions (`V20261103_1412__…`), which make a collision rare, and renumbering before the merge."
header = ["Case", "What Flyway does"]
rows = [
  ["two V31", "refuses a duplicate version and fails on startup"],
  ["V31 enters after V32 was applied", "does not apply it; validate fails: Detected resolved migration not applied to database"],
  ["`outOfOrder=true`", "applies it, and production runs an order that no environment tested"],
]
```

```panel
kind = "text"
track = "ruby"
title = "Rails"
lines = [
  "`db:migrate` runs every version missing from `schema_migrations`, even one older than the last applied.",
]
```

## incidente-concurrently-preso.log

{{quiz:c5-incident-2}}
