+++
title = "Logs, CDC and stream processing"
npc = "Timekeeper Zacarias Maré"
hello = [
  "Everything that happens here is written down in order, and nothing is torn out of the book.",
  "Tell me what you do when the page you need was thrown away, or arrives after the day is closed.",
]
after = "Write down what happened, in order. Derive the rest, and make a repeat harmless."

[techniques.compact-by-key]
name = "Compact by key"
desc = "A log that keeps the last record of each key, with a tombstone for a delete, lets a new reader rebuild the current state. Retention alone leaves it only the recent past."

[techniques.capture-from-the-log]
name = "Capture from the log"
desc = "Read changes from the database's own log, after the commit: every version and every delete is seen, and the write path does no extra work. Polling sees neither."

[techniques.join-as-of-event-time]
name = "Join as of the event"
desc = "Enrich an event with the table version valid at the event's time, or carry what is needed inside the event. A lookup of the current row gives a different answer on every replay."

[techniques.watermark-and-lateness]
name = "Watermark and allowed lateness"
desc = "Window by event time. A window closes when the watermark passes its end; later events are counted and dropped, or accepted for a while and corrected."

[techniques.deterministic-effect-key]
name = "Effect key from the input"
desc = "Derive the key of an effect from the input (source, partition, offset), never from a random id or a clock. A repeat then hits the same key and changes nothing."

[techniques.outbox-through-the-log]
name = "Outbox through the log"
desc = "Insert the event into an outbox table in the business transaction and let CDC publish it: the type picks the topic, the aggregate id the key, and the event id lets the consumer drop repeats."

[[further_reading]]
title = "Designing Data-Intensive Applications"
author = "Martin Kleppmann"
chapter = "chapter 11"
+++

# The log keeps the state

- This goes deeper than Queue erases, log keeps: what a log can hold on to, and what a new reader gets.
- Retention keeps the recent past; compaction keeps the last value of each key.
- A tombstone is how a delete travels.

## idea.md

```md
# The log keeps the state
- A **partition** is an ordered, append-only sequence, and each record has an **offset**. Order exists only inside one partition: the key picks it.
- **Retention** drops the oldest records by age or size. A new reader sees what is left: the recent past, not the state.
- **Compaction** keeps the last record of each key. A new reader that replays from the start ends with the current value of every key.
- A **tombstone** is a record with a key and no value: "this key is gone". It stays for a while so slow readers see it, then it is dropped.
- Compaction does not renumber: after it the offsets have holes.
- With a compacted log, the log is the source of truth. A cache, a search index or a read model is a **derived view**, rebuilt by replaying from offset 0.
- Compaction fits the latest value per key (profile, price, setting). It does not fit events whose history matters, like payments.
```

```notes
6 = "A reader can ask for any offset; a missing one just means the record was compacted away."
```

```panel
kind = "table"
title = "Two ways to forget"
header = ["", "Retention", "Compaction"]
rows = [
  ["Drops", "the oldest records", "older records of the same key"],
  ["New reader gets", "the recent past", "the last value of every key"],
  ["Fits", "events, telemetry", "profiles, prices, settings"],
]
```

## CompactedLog.java

```java
import java.util.*;

public class CompactedLog {
    record Entry(long offset, String key, String value) {}

    static Map<String, String> replay(List<Entry> log) {
        Map<String, String> state = new TreeMap<>();
        for (Entry e : log) {
            if (e.value() == null) state.remove(e.key());
            else state.put(e.key(), e.value());
        }
        return state;
    }

    public static void main(String[] args) {
        String[][] writes = {
            {"user-1", "ana@old.example"},
            {"user-2", "bia@example"},
            {"user-1", "ana@new.example"},
            {"user-3", "caio@example"},
            {"user-2", null},
        };
        List<Entry> log = new ArrayList<>();
        for (String[] w : writes) log.add(new Entry(log.size(), w[0], w[1]));
        System.out.println("full log   -> " + replay(log));

        // retention: keep only the newest records
        List<Entry> kept = log.subList(3, log.size());
        System.out.println("retention  -> " + replay(kept));

        // compaction: keep the last record of each key
        Map<String, Entry> last = new HashMap<>();
        for (Entry e : log) last.put(e.key(), e);
        List<Entry> compacted = new ArrayList<>(last.values());
        compacted.sort(Comparator.comparingLong(Entry::offset));
        System.out.println("compaction -> " + replay(compacted));
        for (Entry e : compacted)
            System.out.println("  offset " + e.offset() + " " + e.key() + " = " + e.value());
    }
}
```

```output
full log   -> {user-1=ana@new.example, user-3=caio@example}
retention  -> {user-3=caio@example}
compaction -> {user-1=ana@new.example, user-3=caio@example}
  offset 2 user-1 = ana@new.example
  offset 3 user-3 = caio@example
  offset 4 user-2 = null
```

```notes
28 = "Retention: only the newest two records are left, so user-1 is lost."
33 = "Compaction: the last record of each key wins. The tombstone stays until its delete retention ends."
```

```kotlin name=compacted_log.kt
data class Entry(val offset: Int, val key: String, val value: String?)

fun replay(log: List<Entry>): Map<String, String> {
    val state = sortedMapOf<String, String>()
    for (e in log) {
        if (e.value == null) state.remove(e.key)
        else state[e.key] = e.value
    }
    return state
}

fun main() {
    val writes = listOf(
        "user-1" to "ana@old.example",
        "user-2" to "bia@example",
        "user-1" to "ana@new.example",
        "user-3" to "caio@example",
        "user-2" to null,
    )
    val log = writes.mapIndexed { i, (k, v) -> Entry(i, k, v) }
    println("full log   -> ${replay(log)}")

    // retention: keep only the newest records
    val kept = log.drop(3)
    println("retention  -> ${replay(kept)}")

    // compaction: keep the last record of each key
    val last = log.associateBy { it.key }.values
    val compacted = last.sortedBy { it.offset }
    println("compaction -> ${replay(compacted)}")
    for (e in compacted)
        println("  offset ${e.offset} ${e.key} = ${e.value}")
}
```

```output
full log   -> {user-1=ana@new.example, user-3=caio@example}
retention  -> {user-3=caio@example}
compaction -> {user-1=ana@new.example, user-3=caio@example}
  offset 2 user-1 = ana@new.example
  offset 3 user-3 = caio@example
  offset 4 user-2 = null
```

```notes
24 = "Retention: only the newest two records are left, so user-1 is lost."
28 = "Compaction: the last record of each key wins. The tombstone stays until its delete retention ends."
```

```python name=compacted_log.py
from typing import NamedTuple


class Entry(NamedTuple):
    offset: int
    key: str
    value: str | None


def replay(log: list[Entry]) -> dict[str, str]:
    state: dict[str, str] = {}
    for e in log:
        if e.value is None:
            state.pop(e.key, None)
        else:
            state[e.key] = e.value
    return dict(sorted(state.items()))


writes = [
    ("user-1", "ana@old.example"),
    ("user-2", "bia@example"),
    ("user-1", "ana@new.example"),
    ("user-3", "caio@example"),
    ("user-2", None),
]
log = [Entry(offset, k, v) for offset, (k, v) in enumerate(writes)]
print("full log   ->", replay(log))

# retention: keep only the newest records
kept = log[3:]
print("retention  ->", replay(kept))

# compaction: keep the last record of each key
last = {e.key: e for e in log}
compacted = sorted(last.values(), key=lambda e: e.offset)
print("compaction ->", replay(compacted))
for e in compacted:
    print(f"  offset {e.offset} {e.key} = {e.value}")
```

```output
full log   -> {'user-1': 'ana@new.example', 'user-3': 'caio@example'}
retention  -> {'user-3': 'caio@example'}
compaction -> {'user-1': 'ana@new.example', 'user-3': 'caio@example'}
  offset 2 user-1 = ana@new.example
  offset 3 user-3 = caio@example
  offset 4 user-2 = None
```

```notes
31 = "Retention: only the newest two records are left, so user-1 is lost."
35 = "Compaction: the last record of each key wins. The tombstone stays until its delete retention ends."
```

```typescript name=compacted-log.ts
type Entry = { offset: number; key: string; value: string | null };

function replay(log: Entry[]): Map<string, string> {
  const state = new Map<string, string>();
  for (const e of log) {
    if (e.value === null) state.delete(e.key);
    else state.set(e.key, e.value);
  }
  return state;
}

const writes: [string, string | null][] = [
  ["user-1", "ana@old.example"],
  ["user-2", "bia@example"],
  ["user-1", "ana@new.example"],
  ["user-3", "caio@example"],
  ["user-2", null],
];
const log: Entry[] = [];
for (const [key, value] of writes) log.push({ offset: log.length, key, value });
console.log("full log   ->", replay(log));

// retention: keep only the newest records
const kept = log.slice(3);
console.log("retention  ->", replay(kept));

// compaction: keep the last record of each key
const last = new Map<string, Entry>();
for (const e of log) last.set(e.key, e);
const compacted = [...last.values()].sort((a, b) => a.offset - b.offset);
console.log("compaction ->", replay(compacted));
for (const e of compacted)
  console.log(`  offset ${e.offset} ${e.key} = ${e.value}`);
```

```output
full log   -> Map(2) { 'user-1' => 'ana@new.example', 'user-3' => 'caio@example' }
retention  -> Map(1) { 'user-3' => 'caio@example' }
compaction -> Map(2) { 'user-1' => 'ana@new.example', 'user-3' => 'caio@example' }
  offset 2 user-1 = ana@new.example
  offset 3 user-3 = caio@example
  offset 4 user-2 = null
```

```notes
24 = "Retention: only the newest two records are left, so user-1 is lost."
29 = "Compaction: the last record of each key wins. The tombstone stays until its delete retention ends."
```

```go name=compacted_log.go
package main

import (
	"cmp"
	"fmt"
	"maps"
	"slices"
)

type Entry struct {
	Offset     int
	Key, Value string
	Tombstone  bool // "this key is gone"
}

func replay(log []Entry) map[string]string {
	state := map[string]string{}
	for _, e := range log {
		if e.Tombstone {
			delete(state, e.Key)
		} else {
			state[e.Key] = e.Value
		}
	}
	return state
}

func main() {
	log := []Entry{
		{0, "user-1", "ana@old.example", false},
		{1, "user-2", "bia@example", false},
		{2, "user-1", "ana@new.example", false},
		{3, "user-3", "caio@example", false},
		{4, "user-2", "", true},
	}
	fmt.Println("full log   ->", replay(log))

	// retention: keep only the newest records
	kept := log[3:]
	fmt.Println("retention  ->", replay(kept))

	// compaction: keep the last record of each key
	last := map[string]Entry{}
	for _, e := range log {
		last[e.Key] = e
	}
	compacted := slices.SortedFunc(maps.Values(last), func(a, b Entry) int {
		return cmp.Compare(a.Offset, b.Offset)
	})
	fmt.Println("compaction ->", replay(compacted))
	for _, e := range compacted {
		value := e.Value
		if e.Tombstone {
			value = "(tombstone)"
		}
		fmt.Println("  offset", e.Offset, e.Key, "=", value)
	}
}
```

```output
full log   -> map[user-1:ana@new.example user-3:caio@example]
retention  -> map[user-3:caio@example]
compaction -> map[user-1:ana@new.example user-3:caio@example]
  offset 2 user-1 = ana@new.example
  offset 3 user-3 = caio@example
  offset 4 user-2 = (tombstone)
```

```notes
39 = "Retention: only the newest two records are left, so user-1 is lost."
45 = "Compaction: the last record of each key wins. The tombstone stays until its delete retention ends."
```

```ruby name=compacted_log.rb
Entry = Data.define(:offset, :key, :value)

def replay(log)
  state = log.each_with_object({}) do |e, live|
    if e.value.nil?
      live.delete(e.key)
    else
      live[e.key] = e.value
    end
  end
  state.sort.to_h
end

writes = [
  ["user-1", "ana@old.example"],
  ["user-2", "bia@example"],
  ["user-1", "ana@new.example"],
  ["user-3", "caio@example"],
  ["user-2", nil]
]
log = writes.map.with_index { |(key, value), i| Entry.new(i, key, value) }
puts "full log   -> #{replay(log)}"

# retention: keep only the newest records
kept = log.drop(3)
puts "retention  -> #{replay(kept)}"

# compaction: keep the last record of each key
compacted = log.to_h { [it.key, it] }.values.sort_by(&:offset)
puts "compaction -> #{replay(compacted)}"
compacted.each { puts "  offset #{it.offset} #{it.key} = #{it.value.inspect}" }
```

```output
full log   -> {"user-1" => "ana@new.example", "user-3" => "caio@example"}
retention  -> {"user-3" => "caio@example"}
compaction -> {"user-1" => "ana@new.example", "user-3" => "caio@example"}
  offset 2 user-1 = "ana@new.example"
  offset 3 user-3 = "caio@example"
  offset 4 user-2 = nil
```

```notes
26 = "Retention: only the newest two records are left, so user-1 is lost."
30 = "Compaction: the last record of each key wins. The tombstone stays until its delete retention ends."
```

## trap-tombstone.txt

{{quiz:c1-trap-1}}

# Change data capture

- This goes deeper than Who confirms the COMMIT: a tool that reads the log and turns it into events.
- Polling misses what the log sees.
- A new connector takes a snapshot at a log position, then streams from it.

## idea.md

```md
# Change data capture
- **Polling**: `updated_at > last`. It never sees a delete, sees only the last version of a row changed twice, and skips a row committed late with an old stamp.
- **Trigger**: copies each change into a table, inside the write transaction. It sees everything and slows every write.
- **Log-based CDC**: reads the database's own WAL after the commit. No work in the write path, every version, every delete, in commit order.
- A **change event** carries the key, the operation (create, update, delete), the row `before` and `after`, and the **position** in the log.
- A new connector starts with a **snapshot**: a consistent read of the tables, tied to a log position. It then streams from that same position, with no gap.
- It saves its position after publishing: a restart repeats a few events.
```

```panel
kind = "table"
title = "Three ways to capture"
header = ["", "Polling", "Trigger", "Log-based"]
rows = [
  ["Sees deletes", "no", "yes", "yes"],
  ["Sees every version", "no", "yes", "yes"],
  ["Cost on the write", "none", "inside the transaction", "none"],
]
```

## PollVsLog.java

```java
import java.util.*;

public class PollVsLog {
    record Row(String name, String plan, long updatedAt) {}
    record Change(long pos, String op, String id, String before, String after) {}

    static Map<String, Row> table = new TreeMap<>();
    static List<Change> wal = new ArrayList<>();
    static long clock = 0;

    static void write(String id, String plan) {
        Row old = table.get(id);
        table.put(id, new Row(id, plan, ++clock));
        wal.add(new Change(wal.size() + 1, old == null ? "c" : "u", id,
                old == null ? null : old.plan(), plan));
    }

    static void delete(String id) {
        Row old = table.remove(id);
        clock++;
        wal.add(new Change(wal.size() + 1, "d", id, old.plan(), null));
    }

    public static void main(String[] args) {
        write("acme", "free");
        write("zeta", "free");
        long lastPoll = clock;
        int lastPos = wal.size();

        write("acme", "pro");       // the same row changes twice
        write("acme", "team");
        delete("zeta");             // and a row disappears

        System.out.println("polling updated_at > " + lastPoll + ":");
        for (Row r : table.values())
            if (r.updatedAt() > lastPoll)
                System.out.println("  " + r.name() + " -> " + r.plan());

        System.out.println("reading the log after position " + lastPos + ":");
        for (Change c : wal.subList(lastPos, wal.size()))
            System.out.println("  #" + c.pos() + " " + c.op() + " " + c.id()
                    + " " + c.before() + " -> " + c.after());
    }
}
```

```output
polling updated_at > 2:
  acme -> team
reading the log after position 2:
  #3 u acme free -> pro
  #4 u acme pro -> team
  #5 d zeta free -> null
```

```notes
35 = "Polling reads the table as it is now: one row, the last version, and no sign of the delete."
40 = "The log keeps all three changes, with before and after, in commit order."
```

```kotlin name=poll_vs_log.kt
data class Row(val name: String, val plan: String, val updatedAt: Long)

data class Change(
    val pos: Int, val op: String, val id: String,
    val before: String?, val after: String?,
)

val table = sortedMapOf<String, Row>()
val wal = mutableListOf<Change>()
var clock = 0L

fun write(id: String, plan: String) {
    val old = table[id]
    table[id] = Row(id, plan, ++clock)
    val op = if (old == null) "c" else "u"
    wal += Change(wal.size + 1, op, id, old?.plan, plan)
}

fun delete(id: String) {
    val old = table.remove(id)!!
    clock++
    wal += Change(wal.size + 1, "d", id, old.plan, null)
}

fun main() {
    write("acme", "free")
    write("zeta", "free")
    val lastPoll = clock
    val lastPos = wal.size

    write("acme", "pro")        // the same row changes twice
    write("acme", "team")
    delete("zeta")              // and a row disappears

    println("polling updatedAt > $lastPoll:")
    for (r in table.values)
        if (r.updatedAt > lastPoll)
            println("  ${r.name} -> ${r.plan}")

    println("reading the log after position $lastPos:")
    for (c in wal.drop(lastPos))
        println("  #${c.pos} ${c.op} ${c.id} ${c.before} -> ${c.after}")
}
```

```output
polling updatedAt > 2:
  acme -> team
reading the log after position 2:
  #3 u acme free -> pro
  #4 u acme pro -> team
  #5 d zeta free -> null
```

```notes
36 = "Polling reads the table as it is now: one row, the last version, and no sign of the delete."
41 = "The log keeps all three changes, with before and after, in commit order."
```

```python name=poll_vs_log.py
from dataclasses import dataclass


@dataclass
class Row:
    name: str
    plan: str
    updated_at: int


@dataclass
class Change:
    pos: int
    op: str
    id: str
    before: str | None
    after: str | None


table: dict[str, Row] = {}
wal: list[Change] = []
clock = 0


def write(id: str, plan: str) -> None:
    global clock
    old = table.get(id)
    clock += 1
    table[id] = Row(id, plan, clock)
    op, before = ("u", old.plan) if old else ("c", None)
    wal.append(Change(len(wal) + 1, op, id, before, plan))


def delete(id: str) -> None:
    global clock
    old = table.pop(id)
    clock += 1
    wal.append(Change(len(wal) + 1, "d", id, old.plan, None))


write("acme", "free")
write("zeta", "free")
last_poll, last_pos = clock, len(wal)

write("acme", "pro")        # the same row changes twice
write("acme", "team")
delete("zeta")              # and a row disappears

print(f"polling updated_at > {last_poll}:")
for r in table.values():
    if r.updated_at > last_poll:
        print(f"  {r.name} -> {r.plan}")

print(f"reading the log after position {last_pos}:")
for c in wal[last_pos:]:
    print(f"  #{c.pos} {c.op} {c.id} {c.before} -> {c.after}")
```

```output
polling updated_at > 2:
  acme -> team
reading the log after position 2:
  #3 u acme free -> pro
  #4 u acme pro -> team
  #5 d zeta free -> None
```

```notes
50 = "Polling reads the table as it is now: one row, the last version, and no sign of the delete."
55 = "The log keeps all three changes, with before and after, in commit order."
```

```typescript name=poll-vs-log.ts
type Row = { name: string; plan: string; updatedAt: number };
type Change = {
  pos: number; op: string; id: string;
  before: string | null; after: string | null;
};

const table = new Map<string, Row>();
const wal: Change[] = [];
let clock = 0;

function write(id: string, plan: string) {
  const old = table.get(id);
  table.set(id, { name: id, plan, updatedAt: ++clock });
  wal.push({ pos: wal.length + 1, op: old ? "u" : "c", id,
    before: old?.plan ?? null, after: plan });
}

function remove(id: string) {
  const old = table.get(id)!;
  table.delete(id);
  clock++;
  wal.push({ pos: wal.length + 1, op: "d", id, before: old.plan, after: null });
}

write("acme", "free");
write("zeta", "free");
const lastPoll = clock;
const lastPos = wal.length;

write("acme", "pro");       // the same row changes twice
write("acme", "team");
remove("zeta");             // and a row disappears

console.log(`polling updatedAt > ${lastPoll}:`);
for (const r of table.values())
  if (r.updatedAt > lastPoll)
    console.log(`  ${r.name} -> ${r.plan}`);

console.log(`reading the log after position ${lastPos}:`);
for (const c of wal.slice(lastPos))
  console.log(`  #${c.pos} ${c.op} ${c.id} ${c.before} -> ${c.after}`);
```

```output
polling updatedAt > 2:
  acme -> team
reading the log after position 2:
  #3 u acme free -> pro
  #4 u acme pro -> team
  #5 d zeta free -> null
```

```notes
35 = "Polling reads the table as it is now: one row, the last version, and no sign of the delete."
40 = "The log keeps all three changes, with before and after, in commit order."
```

```go name=poll_vs_log.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

type Row struct {
	Plan      string
	UpdatedAt int
}

type Change struct {
	Pos           int
	Op, ID        string
	Before, After string
}

var (
	table = map[string]Row{}
	wal   []Change
	clock int
)

func write(id, plan string) {
	old, found := table[id]
	clock++
	table[id] = Row{plan, clock}
	op, before := "c", "(none)"
	if found {
		op, before = "u", old.Plan
	}
	wal = append(wal, Change{len(wal) + 1, op, id, before, plan})
}

func remove(id string) {
	old := table[id]
	delete(table, id)
	clock++
	wal = append(wal, Change{len(wal) + 1, "d", id, old.Plan, "(none)"})
}

func main() {
	write("acme", "free")
	write("zeta", "free")
	lastPoll, lastPos := clock, len(wal)

	write("acme", "pro") // the same row changes twice
	write("acme", "team")
	remove("zeta") // and a row disappears

	fmt.Println("polling updatedAt >", lastPoll)
	for _, id := range slices.Sorted(maps.Keys(table)) {
		if row := table[id]; row.UpdatedAt > lastPoll {
			fmt.Println(" ", id, "->", row.Plan)
		}
	}

	fmt.Println("reading the log after position", lastPos)
	for _, c := range wal[lastPos:] {
		fmt.Printf("  #%d %s %s %s -> %s\n", c.Pos, c.Op, c.ID, c.Before, c.After)
	}
}
```

```output
polling updatedAt > 2
  acme -> team
reading the log after position 2
  #3 u acme free -> pro
  #4 u acme pro -> team
  #5 d zeta free -> (none)
```

```notes
55 = "Polling reads the table as it is now: one row, the last version, and no sign of the delete."
61 = "The log keeps all three changes, with before and after, in commit order."
```

```ruby name=poll_vs_log.rb
Row = Data.define(:name, :plan, :updated_at)
Change = Data.define(:pos, :op, :id, :before, :after)

class Database
  attr_reader :rows, :wal, :clock

  def initialize
    @rows = {}
    @wal = []
    @clock = 0
  end

  def write(name, plan)
    old = @rows[name]
    @rows[name] = Row.new(name, plan, @clock += 1)
    record(old ? "u" : "c", name, old&.plan, plan)
  end

  def delete(name)
    old = @rows.delete(name)
    @clock += 1
    record("d", name, old.plan, nil)
  end

  private

  def record(kind, name, before, after)
    @wal << Change.new(@wal.size + 1, kind, name, before, after)
  end
end

db = Database.new
db.write("acme", "free")
db.write("zeta", "free")
last_poll = db.clock
last_pos = db.wal.size

db.write("acme", "pro") # the same row changes twice
db.write("acme", "team")
db.delete("zeta") # and a row disappears

puts "polling updated_at > #{last_poll}:"
db.rows.values.select { it.updated_at > last_poll }
  .each { puts "  #{it.name} -> #{it.plan}" }

puts "reading the log after position #{last_pos}:"
db.wal.drop(last_pos).each do |c|
  puts "  ##{c.pos} #{c.op} #{c.id} #{c.before} -> #{c.after || "(none)"}"
end
```

```output
polling updated_at > 2:
  acme -> team
reading the log after position 2:
  #3 u acme free -> pro
  #4 u acme pro -> team
  #5 d zeta free -> (none)
```

```notes
43 = "Polling reads the table as it is now: one row, the last version, and no sign of the delete."
47 = "The log keeps all three changes, with before and after, in commit order."
```

## incident-warehouse.txt

{{quiz:c2-incident-1}}

# Stream and table, two faces

- A table is a stream folded; a stream is a table's changes.
- A processor keeps its state locally and a changelog gets it back.
- A join with a table gives a different answer on a replay, unless it looks up the version of that time.

## idea.md

```md
# Stream and table, two faces
- A **stream** is the sequence of changes. A **table** is the state after all of them: fold the stream, the last value of each key wins, a tombstone deletes.
- The other way round, each change to a table is an event. That stream is its **changelog**; CDC is the changelog of a database.
- A **materialized view** is a result kept up to date by applying each event, not recomputed: a total per customer, a count per page.
- A processor keeps that state in local memory or disk and writes each change of it to a changelog topic. After a crash a new instance replays the changelog and has the state back. A standby copy shortens the wait.
- A **stream-table join** enriches an event with a row of a table. The answer depends on which version of the row is read.
- A lookup of the row "as it is now" gives another answer when the same events are replayed. Look up the version valid at the event's time, or carry what you need inside the event.
```

```panel
kind = "flow"
title = "Round trip"
steps = [
  "changes (stream)",
  "fold by key",
  "table",
  "each update",
  "changelog (stream)",
]
```

## Duality.java

```java
import java.util.*;

public class Duality {
    record Change(long time, String key, String value) {}
    record Click(long time, String user) {}

    static List<Change> changelog = List.of(
        new Change(1, "u1", "free"), new Change(1, "u2", "free"),
        new Change(5, "u1", "pro"), new Change(7, "u2", null));
    static List<Click> clicks = List.of(new Click(2, "u1"), new Click(6, "u1"));

    // a table is the changelog folded: the last value of each key wins
    static Map<String, String> table(long upTo) {
        Map<String, String> state = new TreeMap<>();
        for (Change c : changelog) {
            if (c.time() > upTo) break;
            if (c.value() == null) state.remove(c.key());
            else state.put(c.key(), c.value());
        }
        return state;
    }

    public static void main(String[] args) {
        System.out.println("table at the end: " + table(Long.MAX_VALUE));
        System.out.println("live, table as of the click:");
        for (Click k : clicks)
            System.out.println("  t=" + k.time() + " " + k.user() + " " + table(k.time()).get(k.user()));
        System.out.println("replay, table as it is now:");
        for (Click k : clicks)
            System.out.println("  t=" + k.time() + " " + k.user() + " " + table(Long.MAX_VALUE).get(k.user()));
    }
}
```

```output
table at the end: {u1=pro}
live, table as of the click:
  t=2 u1 free
  t=6 u1 pro
replay, table as it is now:
  t=2 u1 pro
  t=6 u1 pro
```

```notes
13 = "The table at any moment is the changelog folded up to that moment."
30 = "A replay that reads the table as it is now gives the click at t=2 a plan it did not have."
```

```kotlin name=duality.kt
data class Change(val time: Long, val key: String, val value: String?)
data class Click(val time: Long, val user: String)

val changelog = listOf(
    Change(1, "u1", "free"), Change(1, "u2", "free"),
    Change(5, "u1", "pro"), Change(7, "u2", null),
)
val clicks = listOf(Click(2, "u1"), Click(6, "u1"))

// a table is the changelog folded: the last value of each key wins
fun table(upTo: Long): Map<String, String> {
    val state = sortedMapOf<String, String>()
    for (c in changelog) {
        if (c.time > upTo) break
        if (c.value == null) state.remove(c.key)
        else state[c.key] = c.value
    }
    return state
}

fun main() {
    println("table at the end: ${table(Long.MAX_VALUE)}")
    println("live, table as of the click:")
    for (k in clicks)
        println("  t=${k.time} ${k.user} ${table(k.time)[k.user]}")
    println("replay, table as it is now:")
    for (k in clicks)
        println("  t=${k.time} ${k.user} ${table(Long.MAX_VALUE)[k.user]}")
}
```

```output
table at the end: {u1=pro}
live, table as of the click:
  t=2 u1 free
  t=6 u1 pro
replay, table as it is now:
  t=2 u1 pro
  t=6 u1 pro
```

```notes
11 = "The table at any moment is the changelog folded up to that moment."
28 = "A replay that reads the table as it is now gives the click at t=2 a plan it did not have."
```

```python name=duality.py
import math
from typing import NamedTuple


class Change(NamedTuple):
    time: int
    key: str
    value: str | None


class Click(NamedTuple):
    time: int
    user: str


changelog = [
    Change(1, "u1", "free"), Change(1, "u2", "free"),
    Change(5, "u1", "pro"), Change(7, "u2", None),
]
clicks = [Click(2, "u1"), Click(6, "u1")]


# a table is the changelog folded: the last value of each key wins
def table(up_to: float) -> dict[str, str]:
    state: dict[str, str] = {}
    for c in changelog:
        if c.time > up_to:
            break
        if c.value is None:
            state.pop(c.key, None)
        else:
            state[c.key] = c.value
    return state


print("table at the end:", table(math.inf))
print("live, table as of the click:")
for k in clicks:
    print(f"  t={k.time} {k.user} {table(k.time)[k.user]}")
print("replay, table as it is now:")
for k in clicks:
    print(f"  t={k.time} {k.user} {table(math.inf)[k.user]}")
```

```output
table at the end: {'u1': 'pro'}
live, table as of the click:
  t=2 u1 free
  t=6 u1 pro
replay, table as it is now:
  t=2 u1 pro
  t=6 u1 pro
```

```notes
24 = "The table at any moment is the changelog folded up to that moment."
42 = "A replay that reads the table as it is now gives the click at t=2 a plan it did not have."
```

```typescript name=duality.ts
type Change = { time: number; key: string; value: string | null };
type Click = { time: number; user: string };

const changelog: Change[] = [
  { time: 1, key: "u1", value: "free" }, { time: 1, key: "u2", value: "free" },
  { time: 5, key: "u1", value: "pro" }, { time: 7, key: "u2", value: null },
];
const clicks: Click[] = [{ time: 2, user: "u1" }, { time: 6, user: "u1" }];

// a table is the changelog folded: the last value of each key wins
function table(upTo: number): Map<string, string> {
  const state = new Map<string, string>();
  for (const c of changelog) {
    if (c.time > upTo) break;
    if (c.value === null) state.delete(c.key);
    else state.set(c.key, c.value);
  }
  return state;
}

console.log("table at the end:", table(Infinity));
console.log("live, table as of the click:");
for (const k of clicks)
  console.log(`  t=${k.time} ${k.user} ${table(k.time).get(k.user)}`);
console.log("replay, table as it is now:");
for (const k of clicks)
  console.log(`  t=${k.time} ${k.user} ${table(Infinity).get(k.user)}`);
```

```output
table at the end: Map(1) { 'u1' => 'pro' }
live, table as of the click:
  t=2 u1 free
  t=6 u1 pro
replay, table as it is now:
  t=2 u1 pro
  t=6 u1 pro
```

```notes
11 = "The table at any moment is the changelog folded up to that moment."
27 = "A replay that reads the table as it is now gives the click at t=2 a plan it did not have."
```

```go name=duality.go
package main

import (
	"fmt"
	"math"
)

type Change struct {
	Time       int
	Key, Value string
	Deleted    bool
}

type Click struct {
	Time int
	User string
}

var changelog = []Change{
	{1, "u1", "free", false}, {1, "u2", "free", false},
	{5, "u1", "pro", false}, {7, "u2", "", true},
}

var clicks = []Click{{2, "u1"}, {6, "u1"}}

// a table is the changelog folded: the last value of each key wins
func table(upTo int) map[string]string {
	state := map[string]string{}
	for _, c := range changelog {
		if c.Time > upTo {
			break
		}
		if c.Deleted {
			delete(state, c.Key)
		} else {
			state[c.Key] = c.Value
		}
	}
	return state
}

func main() {
	fmt.Println("table at the end:", table(math.MaxInt))
	fmt.Println("live, table as of the click:")
	for _, k := range clicks {
		fmt.Println("  t =", k.Time, k.User, table(k.Time)[k.User])
	}
	fmt.Println("replay, table as it is now:")
	for _, k := range clicks {
		fmt.Println("  t =", k.Time, k.User, table(math.MaxInt)[k.User])
	}
}
```

```output
table at the end: map[u1:pro]
live, table as of the click:
  t = 2 u1 free
  t = 6 u1 pro
replay, table as it is now:
  t = 2 u1 pro
  t = 6 u1 pro
```

```notes
27 = "The table at any moment is the changelog folded up to that moment."
50 = "A replay that reads the table as it is now gives the click at t=2 a plan it did not have."
```

```ruby name=duality.rb
Change = Data.define(:time, :key, :value)
Click = Data.define(:time, :user)

CHANGELOG = [
  Change.new(1, "u1", "free"), Change.new(1, "u2", "free"),
  Change.new(5, "u1", "pro"), Change.new(7, "u2", nil)
].freeze
CLICKS = [Click.new(2, "u1"), Click.new(6, "u1")].freeze

# a table is the changelog folded: the last value of each key wins
def table(up_to)
  CHANGELOG.take_while { it.time <= up_to }.each_with_object({}) do |c, state|
    c.value ? state[c.key] = c.value : state.delete(c.key)
  end
end

puts "table at the end: #{table(Float::INFINITY)}"
puts "live, table as of the click:"
CLICKS.each { puts "  t=#{it.time} #{it.user} #{table(it.time)[it.user]}" }
puts "replay, table as it is now:"
CLICKS.each do |click|
  puts "  t=#{click.time} #{click.user} #{table(Float::INFINITY)[click.user]}"
end
```

```output
table at the end: {"u1" => "pro"}
live, table as of the click:
  t=2 u1 free
  t=6 u1 pro
replay, table as it is now:
  t=2 u1 pro
  t=6 u1 pro
```

```notes
12 = "The table at any moment is the changelog folded up to that moment."
21 = "A replay that reads the table as it is now gives the click at t=2 a plan it did not have."
```

## trap-join.txt

{{quiz:c3-trap-1}}

# Windows over time

- Event time is when it happened; processing time is when the processor sees it.
- A window closes when the watermark passes its end.
- A late event is dropped, corrected or set aside.

## idea.md

```md
# Windows over time
- **Event time** is in the record: when it happened. **Processing time** is when the processor sees it. Slow phones, retries and replays pull them apart.
- Window by processing time and a replay of last week lands in one window. Window by event time.
- **Tumbling**: fixed size, no overlap. **Hopping**: fixed size, moving by a smaller step, so an event sits in several. **Session**: closes after a gap with no event of that key, so its length varies.
- Events arrive out of order. A **watermark** says: nothing older than this is expected. A common one is the highest event time seen, minus an allowed delay.
- A window emits when the watermark passes its end.
- A **late** event comes after that: drop it and count the drops, accept it for an **allowed lateness** and emit a correction, or send it to a side output.
- A longer delay gives more complete results and later answers.
```

```panel
kind = "table"
title = "Which window"
header = ["Window", "Size", "Overlap", "Fits"]
rows = [
  ["Tumbling", "fixed", "none", "counts per minute"],
  ["Hopping", "fixed", "yes", "moving average"],
  ["Session", "varies", "none", "a visit"],
]
```

## Windows.java

```java
import java.util.*;

public class Windows {
    static final long SIZE = 10;
    static final long DELAY = 5;

    public static void main(String[] args) {
        long[] arrivals = {3, 12, 8, 17, 21, 5, 26};
        Map<Long, Integer> counts = new TreeMap<>();
        Set<Long> closed = new HashSet<>();
        long maxTime = Long.MIN_VALUE;

        for (long t : arrivals) {
            long start = t - t % SIZE;
            if (closed.contains(start)) {
                System.out.println("t=" + t + " is late, window [" + start + "," + (start + SIZE) + ") is closed: dropped");
                continue;
            }
            counts.merge(start, 1, Integer::sum);
            maxTime = Math.max(maxTime, t);
            long watermark = maxTime - DELAY;
            for (long s : new ArrayList<>(counts.keySet())) {
                if (s + SIZE <= watermark && closed.add(s))
                    System.out.println("watermark " + watermark + ": emit [" + s + "," + (s + SIZE) + ") count=" + counts.get(s));
            }
        }
        for (long s : counts.keySet())
            if (!closed.contains(s))
                System.out.println("still open: [" + s + "," + (s + SIZE) + ") count=" + counts.get(s));
    }
}
```

```output
watermark 12: emit [0,10) count=2
t=5 is late, window [0,10) is closed: dropped
watermark 21: emit [10,20) count=2
still open: [20,30) count=2
```

```notes
16 = "t=5 belongs to a window that already emitted. Here it is dropped and reported."
21 = "The watermark trails the newest event time by the allowed delay."
```

```kotlin name=windows.kt
const val SIZE = 10L
const val DELAY = 5L

fun main() {
    val arrivals = longArrayOf(3, 12, 8, 17, 21, 5, 26)
    val counts = sortedMapOf<Long, Int>()
    val closed = mutableSetOf<Long>()
    var maxTime = Long.MIN_VALUE

    for (t in arrivals) {
        val start = t - t % SIZE
        if (start in closed) {
            println("t=$t is late, window [$start,${start + SIZE}) is closed: dropped")
            continue
        }
        counts.merge(start, 1, Int::plus)
        maxTime = maxOf(maxTime, t)
        val watermark = maxTime - DELAY
        for ((s, n) in counts) {
            if (s + SIZE <= watermark && closed.add(s))
                println("watermark $watermark: emit [$s,${s + SIZE}) count=$n")
        }
    }
    for ((s, n) in counts)
        if (s !in closed)
            println("still open: [$s,${s + SIZE}) count=$n")
}
```

```output
watermark 12: emit [0,10) count=2
t=5 is late, window [0,10) is closed: dropped
watermark 21: emit [10,20) count=2
still open: [20,30) count=2
```

```notes
12 = "t=5 belongs to a window that already emitted. Here it is dropped and reported."
18 = "The watermark trails the newest event time by the allowed delay."
```

```python name=windows.py
SIZE = 10
DELAY = 5

arrivals = [3, 12, 8, 17, 21, 5, 26]
counts: dict[int, int] = {}
closed: set[int] = set()
max_time = 0

for t in arrivals:
    start = t - t % SIZE
    if start in closed:
        print(f"t={t} is late, window [{start},{start + SIZE}) "
              "is closed: dropped")
        continue
    counts[start] = counts.get(start, 0) + 1
    max_time = max(max_time, t)
    watermark = max_time - DELAY
    for s, count in sorted(counts.items()):
        if s + SIZE <= watermark and s not in closed:
            closed.add(s)
            print(f"watermark {watermark}: emit [{s},{s + SIZE}) "
                  f"count={count}")
for s, count in sorted(counts.items()):
    if s not in closed:
        print(f"still open: [{s},{s + SIZE}) count={count}")
```

```output
watermark 12: emit [0,10) count=2
t=5 is late, window [0,10) is closed: dropped
watermark 21: emit [10,20) count=2
still open: [20,30) count=2
```

```notes
11 = "t=5 belongs to a window that already emitted. Here it is dropped and reported."
17 = "The watermark trails the newest event time by the allowed delay."
```

```typescript name=windows.ts
const SIZE = 10;
const DELAY = 5;

const arrivals = [3, 12, 8, 17, 21, 5, 26];
const counts = new Map<number, number>();
const closed = new Set<number>();
let maxTime = -Infinity;

for (const t of arrivals) {
  const start = t - (t % SIZE);
  if (closed.has(start)) {
    console.log(`t=${t} is late, window [${start},${start + SIZE}) is closed: dropped`);
    continue;
  }
  counts.set(start, (counts.get(start) ?? 0) + 1);
  maxTime = Math.max(maxTime, t);
  const watermark = maxTime - DELAY;
  for (const [s, count] of counts) {
    if (s + SIZE <= watermark && !closed.has(s)) {
      closed.add(s);
      console.log(`watermark ${watermark}: emit [${s},${s + SIZE}) count=${count}`);
    }
  }
}
for (const [s, count] of counts)
  if (!closed.has(s))
    console.log(`still open: [${s},${s + SIZE}) count=${count}`);
```

```output
watermark 12: emit [0,10) count=2
t=5 is late, window [0,10) is closed: dropped
watermark 21: emit [10,20) count=2
still open: [20,30) count=2
```

```notes
12 = "t=5 belongs to a window that already emitted. Here it is dropped and reported."
17 = "The watermark trails the newest event time by the allowed delay."
```

```go name=windows.go
package main

import (
	"fmt"
	"maps"
	"math"
	"slices"
)

const (
	size  = 10
	delay = 5
)

func main() {
	arrivals := []int{3, 12, 8, 17, 21, 5, 26}
	counts := map[int]int{}
	closed := map[int]bool{}
	maxTime := math.MinInt

	for _, t := range arrivals {
		start := t - t%size
		if closed[start] {
			fmt.Printf("t=%d is late, window [%d,%d) is closed: dropped\n", t, start, start+size)
			continue
		}
		counts[start]++
		maxTime = max(maxTime, t)
		watermark := maxTime - delay
		for _, s := range slices.Sorted(maps.Keys(counts)) {
			if s+size <= watermark && !closed[s] {
				closed[s] = true
				fmt.Printf("watermark %d: emit [%d,%d) count=%d\n", watermark, s, s+size, counts[s])
			}
		}
	}
	for _, s := range slices.Sorted(maps.Keys(counts)) {
		if !closed[s] {
			fmt.Printf("still open: [%d,%d) count=%d\n", s, s+size, counts[s])
		}
	}
}
```

```output
watermark 12: emit [0,10) count=2
t=5 is late, window [0,10) is closed: dropped
watermark 21: emit [10,20) count=2
still open: [20,30) count=2
```

```notes
24 = "t=5 belongs to a window that already emitted. Here it is dropped and reported."
29 = "The watermark trails the newest event time by the allowed delay."
```

```ruby name=windows.rb
SIZE = 10
DELAY = 5

counts = Hash.new(0)
closed = Set.new
max_time = 0

[3, 12, 8, 17, 21, 5, 26].each do |t|
  start = t - (t % SIZE)
  if closed.include?(start)
    puts "t=#{t} is late, window [#{start},#{start + SIZE}) is closed: dropped"
    next
  end
  counts[start] += 1
  max_time = [max_time, t].max
  watermark = max_time - DELAY
  counts.sort.each do |s, n|
    next unless s + SIZE <= watermark && closed.add?(s)

    puts "watermark #{watermark}: emit [#{s},#{s + SIZE}) count=#{n}"
  end
end

counts.except(*closed).sort.each do |s, n|
  puts "still open: [#{s},#{s + SIZE}) count=#{n}"
end
```

```output
watermark 12: emit [0,10) count=2
t=5 is late, window [0,10) is closed: dropped
watermark 21: emit [10,20) count=2
still open: [20,30) count=2
```

```notes
10 = "t=5 belongs to a window that already emitted. Here it is dropped and reported."
16 = "The watermark trails the newest event time by the allowed delay."
```

## incident-late.txt

{{quiz:c4-incident-1}}

# Once, in practice

- This goes deeper than Exactly-once: how far Kafka goes: what a pipeline does so the effect, not the delivery, happens once.
- A crash between write and saved position repeats work.
- Commit together, write by key, or dedupe; the key comes from the input.

## idea.md

```md
# Once, in practice
- A processor reads, computes, writes and saves its position. A crash between the write and the save repeats everything since the last saved position.
- Three ways to make a repeat harmless:
- **Commit together**: the output and the new position in one atomic step, or a checkpoint of state and positions, with the output released when the checkpoint completes.
- **Idempotent sink**: write by a key, so a repeat overwrites with the same value.
- **Dedupe**: remember the ids already applied.
- The key is **deterministic**: made from the input (source, partition, offset), not from a random id, a clock or an attempt counter. Otherwise every attempt is a new effect.
- The computation is deterministic too: the same input gives the same output, or a repeat writes another value under the same key.
- An effect outside your control, such as a payment, needs a key the provider honors.
```

```panel
kind = "flow"
title = "Where the repeat comes from"
steps = [
  "read offsets 3 to 4",
  "write the effects",
  "crash",
  "restart at saved position 3",
  "read offsets 3 to 4 again",
]
```

## Replay.java

```java
import java.util.*;

public class Replay {
    static int committed = 0;                       // the saved input position
    static int attempt = 0;                         // counts every effect made
    static List<String> appendSink = new ArrayList<>();
    static Map<String, Integer> upsertSink = new TreeMap<>();
    static Map<String, Integer> randomKeySink = new TreeMap<>();

    static void run(int[] amounts, int crashAfter) {
        for (int offset = committed; offset < amounts.length; offset++) {
            appendSink.add("credit " + amounts[offset]);
            upsertSink.put("p0:" + offset, amounts[offset]);
            randomKeySink.put("effect-" + (++attempt), amounts[offset]);
            if (offset == crashAfter) return;       // dies before the next checkpoint
            if ((offset + 1) % 3 == 0) committed = offset + 1;
        }
    }

    public static void main(String[] args) {
        int[] amounts = {10, 20, 30, 40, 50, 60};
        run(amounts, 4);                            // crash after offset 4
        System.out.println("restart from position " + committed);
        run(amounts, -1);
        System.out.println("append sink    : " + appendSink.size() + " credits");
        System.out.println("offset key     : " + upsertSink.size() + " credits");
        System.out.println("per-attempt key: " + randomKeySink.size() + " credits");
    }
}
```

```output
restart from position 3
append sink    : 8 credits
offset key     : 6 credits
per-attempt key: 8 credits
```

```notes
13 = "The key is built from the input position: the repeat lands on the same entry."
14 = "A key from a counter changes on every attempt, so the repeat is a new effect."
```

```kotlin name=replay.kt
var committed = 0                           // the saved input position
var attempt = 0                             // counts every effect made
val appendSink = mutableListOf<String>()
val upsertSink = sortedMapOf<String, Int>()
val randomKeySink = sortedMapOf<String, Int>()

fun run(amounts: IntArray, crashAfter: Int) {
    for (offset in committed until amounts.size) {
        appendSink += "credit ${amounts[offset]}"
        upsertSink["p0:$offset"] = amounts[offset]
        randomKeySink["effect-${++attempt}"] = amounts[offset]
        if (offset == crashAfter) return    // dies before the next checkpoint
        if ((offset + 1) % 3 == 0) committed = offset + 1
    }
}

fun main() {
    val amounts = intArrayOf(10, 20, 30, 40, 50, 60)
    run(amounts, 4)                         // crash after offset 4
    println("restart from position $committed")
    run(amounts, -1)
    println("append sink    : ${appendSink.size} credits")
    println("offset key     : ${upsertSink.size} credits")
    println("per-attempt key: ${randomKeySink.size} credits")
}
```

```output
restart from position 3
append sink    : 8 credits
offset key     : 6 credits
per-attempt key: 8 credits
```

```notes
10 = "The key is built from the input position: the repeat lands on the same entry."
11 = "A key from a counter changes on every attempt, so the repeat is a new effect."
```

```python name=replay.py
committed = 0                           # the saved input position
attempt = 0                             # counts every effect made
append_sink: list[str] = []
upsert_sink: dict[str, int] = {}
random_key_sink: dict[str, int] = {}


def run(amounts: list[int], crash_after: int) -> None:
    global committed, attempt
    for offset in range(committed, len(amounts)):
        append_sink.append(f"credit {amounts[offset]}")
        upsert_sink[f"p0:{offset}"] = amounts[offset]
        attempt += 1
        random_key_sink[f"effect-{attempt}"] = amounts[offset]
        if offset == crash_after:
            return                      # dies before the next checkpoint
        if (offset + 1) % 3 == 0:
            committed = offset + 1


amounts = [10, 20, 30, 40, 50, 60]
run(amounts, 4)                         # crash after offset 4
print("restart from position", committed)
run(amounts, -1)
print(f"append sink    : {len(append_sink)} credits")
print(f"offset key     : {len(upsert_sink)} credits")
print(f"per-attempt key: {len(random_key_sink)} credits")
```

```output
restart from position 3
append sink    : 8 credits
offset key     : 6 credits
per-attempt key: 8 credits
```

```notes
12 = "The key is built from the input position: the repeat lands on the same entry."
14 = "A key from a counter changes on every attempt, so the repeat is a new effect."
```

```typescript name=replay.ts
let committed = 0;                       // the saved input position
let attempt = 0;                         // counts every effect made
const appendSink: string[] = [];
const upsertSink = new Map<string, number>();
const randomKeySink = new Map<string, number>();

function run(amounts: number[], crashAfter: number) {
  for (let offset = committed; offset < amounts.length; offset++) {
    appendSink.push(`credit ${amounts[offset]}`);
    upsertSink.set(`p0:${offset}`, amounts[offset]);
    randomKeySink.set(`effect-${++attempt}`, amounts[offset]);
    if (offset === crashAfter) return;       // dies before the next checkpoint
    if ((offset + 1) % 3 === 0) committed = offset + 1;
  }
}

const amounts = [10, 20, 30, 40, 50, 60];
run(amounts, 4);                             // crash after offset 4
console.log(`restart from position ${committed}`);
run(amounts, -1);
console.log(`append sink    : ${appendSink.length} credits`);
console.log(`offset key     : ${upsertSink.size} credits`);
console.log(`per-attempt key: ${randomKeySink.size} credits`);
```

```output
restart from position 3
append sink    : 8 credits
offset key     : 6 credits
per-attempt key: 8 credits
```

```notes
10 = "The key is built from the input position: the repeat lands on the same entry."
11 = "A key from a counter changes on every attempt, so the repeat is a new effect."
```

```go name=replay.go
package main

import "fmt"

var (
	committed     int // the saved input position
	attempt       int // counts every effect made
	appendSink    []string
	upsertSink    = map[string]int{}
	randomKeySink = map[string]int{}
)

func run(amounts []int, crashAfter int) {
	for offset := committed; offset < len(amounts); offset++ {
		appendSink = append(appendSink, fmt.Sprint("credit ", amounts[offset]))
		upsertSink[fmt.Sprint("p0:", offset)] = amounts[offset]
		attempt++
		randomKeySink[fmt.Sprint("effect-", attempt)] = amounts[offset]
		if offset == crashAfter {
			return // dies before the next checkpoint
		}
		if (offset+1)%3 == 0 {
			committed = offset + 1
		}
	}
}

func main() {
	amounts := []int{10, 20, 30, 40, 50, 60}
	run(amounts, 4) // crash after offset 4
	fmt.Println("restart from position", committed)
	run(amounts, -1)
	fmt.Println("append sink    :", len(appendSink), "credits")
	fmt.Println("offset key     :", len(upsertSink), "credits")
	fmt.Println("per-attempt key:", len(randomKeySink), "credits")
}
```

```output
restart from position 3
append sink    : 8 credits
offset key     : 6 credits
per-attempt key: 8 credits
```

```notes
16 = "The key is built from the input position: the repeat lands on the same entry."
18 = "A key from a counter changes on every attempt, so the repeat is a new effect."
```

```ruby name=replay.rb
class Job
  attr_reader :committed, :append_sink, :offset_sink, :attempt_sink

  def initialize
    @committed = 0 # the saved input position
    @attempt = 0 # counts every effect made
    @append_sink = []
    @offset_sink = {}
    @attempt_sink = {}
  end

  def run(amounts, crash_after = nil)
    (committed...amounts.size).each do |offset|
      @append_sink << "credit #{amounts[offset]}"
      @offset_sink["p0:#{offset}"] = amounts[offset]
      @attempt_sink["effect-#{@attempt += 1}"] = amounts[offset]
      break if offset == crash_after # dies before the next checkpoint

      @committed = offset + 1 if ((offset + 1) % 3).zero?
    end
  end
end

amounts = [10, 20, 30, 40, 50, 60]
job = Job.new
job.run(amounts, 4) # crash after offset 4
puts "restart from position #{job.committed}"
job.run(amounts)
puts "append sink    : #{job.append_sink.size} credits"
puts "offset key     : #{job.offset_sink.size} credits"
puts "per-attempt key: #{job.attempt_sink.size} credits"
```

```output
restart from position 3
append sink    : 8 credits
offset key     : 6 credits
per-attempt key: 8 credits
```

```notes
15 = "The key is built from the input position: the repeat lands on the same entry."
16 = "A key from a counter changes on every attempt, so the repeat is a new effect."
```

## trap-effect-key.txt

{{quiz:c5-trap-1}}

# The outbox, read by CDC

- This goes deeper than Write and notify: what changes when the log does the relay.
- The outbox event is a contract; a raw table is not.
- Type picks the topic, aggregate id the key, event id the dedupe.

## idea.md

```md
# The outbox, read by CDC
- The dual write, the outbox and the polling relay went deep in Write and notify. Here, only what changes when CDC is the relay.
- The application inserts the event into `outbox` in the same transaction as the business row. The connector reads that insert from the WAL and publishes. No polling query, no `published_at` to update.
- The row can be deleted in the same transaction: the insert is already in the log, and the table stays small.
- Columns: `id` (unique event id), `aggregate_type`, `aggregate_id`, `type`, `payload`. The type picks the topic, `aggregate_id` is the message key, and the payload goes out as it is.
- Capturing the business tables directly is not the same. Consumers then depend on your columns, and a rename breaks them. The outbox event is a contract you design and version.
- The order is the commit order in the log, not the order of the `id` values.
- The connector saves its position after publishing, so a restart repeats some events. The consumer drops repeats by the event `id`.
- Operating the connector and its replication slot is in Going deeper: what the interviewer digs into, in that master.
```

```panel
kind = "table"
title = "Two ways to publish"
header = ["", "Raw table CDC", "Outbox through CDC"]
rows = [
  ["Consumers see", "your columns", "an event you designed"],
  ["A column rename", "breaks them", "stays inside"],
  ["Message key", "the row key", "aggregate id"],
]
```

## outbox.sql

```sql
-- One transaction: the business row and the event
BEGIN;
INSERT INTO orders (id, customer_id, total)
VALUES (812, 7, 120.00);
INSERT INTO outbox (id, aggregate_type, aggregate_id, type, payload)
VALUES ('evt-0001', 'order', '812', 'OrderPlaced',
        '{"orderId": 812, "total": 120.00}');
-- the insert is in the WAL already: the row can go
DELETE FROM outbox WHERE id = 'evt-0001';
COMMIT;
```

```notes
5 = "The connector turns this insert into an event: the type picks the topic and aggregate_id the key."
9 = "Deleting here does not lose the event: the log recorded the insert before the delete."
```

## incident-schema.txt

{{quiz:c6-incident-1}}
