+++
title = "NoSQL families"
npc = "Surveyor Nívea Trilha"
hello = [
  "A good tunnel is dug where the people walk the most.",
  "First tell me which questions you ask. Then I draw the map.",
]
after = "Embed what travels together. What grows without end gets a tunnel of its own."

[techniques.embed-bounded]
name = "Embed only the bounded"
desc = "Embed what is read together and has a bounded size; what grows without end goes to another collection."

[techniques.atomic-document-op]
name = "One document, one operation"
desc = "In MongoDB, $push and $inc on the same document are atomic, with no multi-document transaction."

[techniques.write-majority]
name = "Write concern majority"
desc = "The write is acknowledged only when the majority of the replica set has it, and it survives a primary switch."
+++

# The question picks the database

- The relational database joins at query time; NoSQL stores data already in the shape of the most frequent question.
- Each family makes one question fly: key-value by the key, document by the aggregate, wide-column by the partition key.
- I start from the access patterns, not the schema. PostgreSQL stays the default in the core, and jsonb covers the flexible part.
- A new question in wide-column is a new table, fed on write, never ALLOW FILTERING.

## ideia.md

```md
# Model by the question, not by fashion
- The relational model, from **SQL** (Structured Query Language), joins at query time.
- **NoSQL** (Not only SQL) stores data in the shape of the most frequent question: the answer is built **on write**.
- **Key-value** finds by the key. **Document** brings the whole aggregate in **JSON** (JavaScript Object Notation).
- **Wide-column** only answers fast with the partition key.
- The price: losing JOIN, transactions across records, free-form queries and, sometimes, strong consistency.
- **PostgreSQL** stays the default of the transactional core.
```

```notes
4 = "`$lookup` on every screen is a sign the model was designed as tables."
7 = "`jsonb` with a GIN (Generalized Inverted Index) index covers the flexible part without leaving the database."
```

```panel
kind = "table"
title = "Each family, one question"
caption = "Graph and time series: know how to recognize them. Day-to-day in Java is document and key-value."
header = ["Family", "Flies", "Hurts"]
rows = [
  ["Key-value (Redis)", "\"session 8f3a?\"", "search outside the key"],
  ["Document (MongoDB)", "\"the whole order 981\"", "report across collections"],
  ["Wide-column (Cassandra)", "\"sensor 12 today\", millions of writes/s", "filter outside the key"],
  ["Graph (Neo4j)", "\"accounts 3 transfers away from this one\"", "summing millions of records"],
  ["Time series (InfluxDB)", "\"latency per minute\"", "changing an old point"],
]
```

## incidente-filtering.log

{{quiz:c1-incident-1}}

# Embed or reference

- In a document database the order flips: I list the questions and how often they run, and design so the most frequent one reads a single document.
- I embed what is read together, belongs to the parent and has a bounded size, like the order items.
- I reference what is shared, changes on its own or grows without limit, like the customer record or the reviews.
- Copying a summary is right when it is a frozen fact, like the price paid, or almost never changes.
- An unbounded array gets slow long before the 16 MiB ceiling: each new entry rewrites the whole document.

## ideia.md

```md
# Embed or reference
- In relational, I normalize and think about queries later. In a document database, the order **flips**: first the questions and how many times they run.
- It is the customer's folder: staple the note, or write "see note 4471".
- **Embed** what is read together, belongs to the parent and has a bounded size: the order items.
- **Reference** what is shared, changes on its own or grows without limit: another collection, with the parent's id.
- **Copy a summary** if it almost never changes or must stay frozen: the price paid is a historical fact, not a reference to the current price.
```

```notes
6 = "The email copied into each order cost 4 writes, and between the 1st and the 4th someone reads the old one. Did the order need the current email?"
```

```panel
kind = "table"
title = "Same order, three models"
caption = "A reference in a document database is relational without the database's help: the application does the JOIN."
header = ["Pattern", "Embedded", "References", "Tables (SQL)"]
rows = [
  ["Order 981 screen", "1 read, 1 round trip", "8 read, 4 round trips", "8 read, 1 round trip (JOIN)"],
  ["Ana changed her email", "4 written", "1 written", "1 written"],
  ["Add item", "1 document, atomic", "2 records, transaction", "2 records, transaction"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## Reviews.java

```java
public class Reviews {
    public static void main(String[] args) {
        long kb = 1024, mb = kb * kb;
        long perReview = 200;  // bytes (assumption)
        long doc = 500;        // product without reviews
        long embedded = 0, separate = 0;
        for (int n = 1; n <= 20_000; n++) {
            doc += perReview;
            embedded += doc;           // rewrites everything
            separate += perReview;     // 1 new doc
            if (n == 1_000 || n == 20_000) {
                System.out.println(n + " reviews:");
                System.out.println("  document: "
                    + doc / kb + " KB");
                System.out.println("  embedded wrote "
                    + embedded / mb + " MB");
                System.out.println("  separate wrote "
                    + separate / kb + " KB");
            }
        }
        long ceiling = 16 * mb;   // 16 MiB per document
        System.out.println("ceiling: "
            + (ceiling - 500) / perReview + " reviews");
        System.out.println("the screen shows 5 and reads "
            + doc / kb + " KB");
    }
}
```

```output
1000 reviews:
  document: 195 KB
  embedded wrote 95 MB
  separate wrote 195 KB
20000 reviews:
  document: 3906 KB
  embedded wrote 38158 MB
  separate wrote 3906 KB
ceiling: 83883 reviews
the screen shows 5 and reads 3906 KB
```

```notes
9 = "Each `$push` rewrites the whole document: the cost of a new review grows with the size of the product."
21 = "16 MiB is the limit of BSON (Binary JSON), the document format. The slowdown comes much earlier."
24 = "The way out: a `reviews` collection with an indexed `productId`, plus a summary on the product."
```

```kotlin name=reviews.kt
const val KB = 1024L
const val MB = KB * KB

fun main() {
    val perReview = 200L // bytes (assumption)
    var doc = 500L       // product without reviews
    var embedded = 0L
    var separate = 0L
    for (n in 1..20_000) {
        doc += perReview
        embedded += doc        // rewrites everything
        separate += perReview  // 1 new doc
        if (n == 1_000 || n == 20_000) {
            println("$n reviews:")
            println("  document: ${doc / KB} KB")
            println("  embedded wrote ${embedded / MB} MB")
            println("  separate wrote ${separate / KB} KB")
        }
    }
    val ceiling = 16 * MB // 16 MiB per document
    val max = (ceiling - 500) / perReview
    println("ceiling: $max reviews")
    println("the screen shows 5 and reads ${doc / KB} KB")
}
```

```output
1000 reviews:
  document: 195 KB
  embedded wrote 95 MB
  separate wrote 195 KB
20000 reviews:
  document: 3906 KB
  embedded wrote 38158 MB
  separate wrote 3906 KB
ceiling: 83883 reviews
the screen shows 5 and reads 3906 KB
```

```notes
11 = "Each `$push` rewrites the whole document: the cost of a new review grows with the size of the product."
20 = "16 MiB is the limit of BSON (Binary JSON), the document format. The slowdown comes much earlier."
23 = "The way out: a `reviews` collection with an indexed `productId`, plus a summary on the product."
```

```python name=reviews.py
KB = 1024
MB = KB * KB
PER_REVIEW = 200  # bytes (assumption)
BASE = 500        # product without reviews

def report(n: int, doc: int,
           embedded: int, separate: int) -> None:
    print(f"{n} reviews:")
    print(f"  document: {doc // KB} KB")
    print(f"  embedded wrote {embedded // MB} MB")
    print(f"  separate wrote {separate // KB} KB")

doc = BASE
embedded = separate = 0
for n in range(1, 20_001):
    doc += PER_REVIEW
    embedded += doc          # rewrites everything
    separate += PER_REVIEW   # 1 new doc
    if n in (1_000, 20_000):
        report(n, doc, embedded, separate)

ceiling = 16 * MB  # 16 MiB per document
print(f"ceiling: {(ceiling - BASE) // PER_REVIEW} reviews")
print(f"the screen shows 5 and reads {doc // KB} KB")
```

```output
1000 reviews:
  document: 195 KB
  embedded wrote 95 MB
  separate wrote 195 KB
20000 reviews:
  document: 3906 KB
  embedded wrote 38158 MB
  separate wrote 3906 KB
ceiling: 83883 reviews
the screen shows 5 and reads 3906 KB
```

```notes
17 = "Each `$push` rewrites the whole document: the cost of a new review grows with the size of the product."
22 = "16 MiB is the limit of BSON (Binary JSON), the document format. The slowdown comes much earlier."
23 = "The way out: a `reviews` collection with an indexed `productId`, plus a summary on the product."
```

```typescript name=reviews.ts
const kb = 1024, mb = kb * kb;
const perReview = 200; // bytes (assumption)
let doc = 500;         // product with no reviews
let embedded = 0, separate = 0;
const whole = (bytes: number, unit: number) =>
  Math.floor(bytes / unit);

for (let n = 1; n <= 20_000; n++) {
  doc += perReview;
  embedded += doc;       // rewrites everything
  separate += perReview; // 1 new doc
  if (n === 1_000 || n === 20_000) {
    console.log(`${n} reviews:`);
    console.log(`  document: ${whole(doc, kb)} KB`);
    console.log(
      `  embedded wrote ${whole(embedded, mb)} MB`);
    console.log(
      `  separate wrote ${whole(separate, kb)} KB`);
  }
}
const limit = 16 * mb; // 16 MiB per document
console.log(
  `ceiling: ${whole(limit - 500, perReview)} reviews`);
console.log(
  `the screen shows 5 and reads ${whole(doc, kb)} KB`);
```

```output
1000 reviews:
  document: 195 KB
  embedded wrote 95 MB
  separate wrote 195 KB
20000 reviews:
  document: 3906 KB
  embedded wrote 38158 MB
  separate wrote 3906 KB
ceiling: 83883 reviews
the screen shows 5 and reads 3906 KB
```

```notes
10 = "Each `$push` rewrites the whole document: the cost of a new review grows with the size of the product."
21 = "16 MiB is the limit of BSON (Binary JSON), the document format. Slowness arrives long before."
25 = "The way out: a `reviews` collection with an indexed `productId`, plus a summary on the product."
```

```go name=reviews.go
package main

import "fmt"

const (
	KB        = 1024
	MB        = KB * KB
	perReview = 200 // bytes (assumption)
	base      = 500 // product without reviews
)

func main() {
	doc, embedded, separate := base, 0, 0
	for n := 1; n <= 20_000; n++ {
		doc += perReview
		embedded += doc       // rewrites everything
		separate += perReview // 1 new doc
		if n == 1_000 || n == 20_000 {
			fmt.Printf("%d reviews:\n", n)
			fmt.Printf("  document: %d KB\n", doc/KB)
			fmt.Printf("  embedded wrote %d MB\n",
				embedded/MB)
			fmt.Printf("  separate wrote %d KB\n",
				separate/KB)
		}
	}
	const ceiling = 16 * MB // 16 MiB per document
	fmt.Printf("ceiling: %d reviews\n",
		(ceiling-base)/perReview)
	fmt.Printf("the screen shows 5 and reads %d KB\n",
		doc/KB)
}
```

```output
1000 reviews:
  document: 195 KB
  embedded wrote 95 MB
  separate wrote 195 KB
20000 reviews:
  document: 3906 KB
  embedded wrote 38158 MB
  separate wrote 3906 KB
ceiling: 83883 reviews
the screen shows 5 and reads 3906 KB
```

```notes
15 = "Each `$push` rewrites the whole document: the cost of a new review grows with the size of the product."
27 = "16 MiB is the limit of BSON (Binary JSON), the document format. The slowdown comes much earlier."
30 = "The way out: a `reviews` collection with an indexed `productId`, plus a summary on the product."
```

```ruby name=reviews.rb
KB = 1024
MB = KB * KB
PER_REVIEW = 200 # bytes (assumption)
BASE = 500 # product without reviews

def report(count, doc, embedded, separate)
  puts "#{count} reviews:"
  puts "  document: #{doc / KB} KB"
  puts "  embedded wrote #{embedded / MB} MB"
  puts "  separate wrote #{separate / KB} KB"
end

doc = BASE
embedded = separate = 0
(1..20_000).each do |n|
  doc += PER_REVIEW
  embedded += doc # rewrites everything
  separate += PER_REVIEW # 1 new doc
  report(n, doc, embedded, separate) if [1_000, 20_000].include?(n)
end

ceiling = 16 * MB # 16 MiB per document
puts "ceiling: #{(ceiling - BASE) / PER_REVIEW} reviews"
puts "the screen shows 5 and reads #{doc / KB} KB"
```

```output
1000 reviews:
  document: 195 KB
  embedded wrote 95 MB
  separate wrote 195 KB
20000 reviews:
  document: 3906 KB
  embedded wrote 38158 MB
  separate wrote 3906 KB
ceiling: 83883 reviews
the screen shows 5 and reads 3906 KB
```

```notes
17 = "Each `$push` rewrites the whole document: the cost of a new review grows with the size of the product."
22 = "16 MiB is the limit of BSON (Binary JSON), the document format. The slowdown comes much earlier."
24 = "The way out: a `reviews` collection with an indexed `productId`, plus a summary on the product."
```

# One document, one operation

- An operation on a single document is atomic: $push and $inc in the same updateOne go together, no transaction.
- Reading, changing in Java and saving it whole loses a neighbor's write: I send $push and $inc to the database, or use @Version.
- Across documents, a multi-document transaction costs more: I embed what changes together.
- A compound index by the ESR rule, checked in explain: IXSCAN with keys examined near the returned.
- In Spring Data MongoDB, @CompoundIndex creates no index since 3.0: the index goes in a migration.

## ideia.md

```md
# One document, one operation
- An operation on a single document is **atomic**, even when it touches several fields.
- Reading, changing in Java and calling `save()` on the whole document **overwrites** what others wrote meanwhile.
- Across documents, a **multi-document transaction**: since 4.0 on a replica set, and it costs more.
- A compound index by the **ESR** rule (Equality, Sort, Range).
- In `explain`, **COLLSCAN** reads the whole collection; **IXSCAN** goes through the index.
```

```notes
4 = "On a sharded cluster, only since 4.2. Modeling to change one document is cheaper."
5 = "`@CompoundIndex` only declares: since Spring Data 3.0, `auto-index-creation` is off."
6 = "Compare keys examined (totalKeysExamined) with returned (nReturned): near 1 to 1 is good."
```

```ruby name=ideia.md
# One document, one operation
- An operation on a single document is **atomic**, even when it touches several fields.
- Changing an array in Ruby and calling `save` sends `$set` with the **whole array**: it **overwrites** whoever wrote in between.
- Across documents, a **multi-document transaction**: available since 4.0 on a replica set, and costs more.
- Compound index by the **ESR** (Equality, Sort, Range) rule.
- In `explain`, **COLLSCAN** reads the whole collection; **IXSCAN** goes through the index.
```

```notes
3 = "In Mongoid, separate `push` and `inc` are two updates; inside `atomically`, they go as one."
4 = "Sharded clusters: only since 4.2. Changing just one document is cheaper."
5 = "In Mongoid, `index` only declares: `rake db:mongoid:create_indexes` creates it, at deploy."
6 = "totalKeysExamined close to nReturned is good."
```

```panel
kind = "table"
title = "ESR: Ana's orders, newest first"
caption = "Equality (customer) first, sort (date) after: the index delivers in order, no in-memory sort."
header = ["Index", "Plan (mongosh)", "Examined"]
rows = [
  ["none", "`SORT <- COLLSCAN`", "4"],
  ["`{ 'customer.id': 1, createdAt: -1 }`", "`FETCH <- IXSCAN`", "3"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## LostItem.java

```java
import java.util.*;

public class LostItem {
    record Order(List<String> items, long total) {
        Order with(String item, long v) {
            var l = new ArrayList<>(items);
            l.add(item);
            return new Order(l, total + v);
        }
    }

    static Order db; // document 981

    public static void main(String[] a) {
        long mug = 4500; // cents
        // two clicks on "Add mug"
        db = fresh();
        var r1 = db; // findById of the 1st click
        var r2 = db; // findById of the 2nd click
        db = r1.with("MUG-01", mug); // save
        db = r2.with("MUG-01", mug); // save
        show("whole save", db);

        db = fresh();
        pushInc("MUG-01", mug);
        pushInc("MUG-01", mug);
        show("push+inc in the db", db);
    }

    // updateOne with $push and $inc: the server
    // applies the change to the current version
    static synchronized void pushInc(
            String item, long v) {
        db = db.with(item, v);
    }

    static Order fresh() {
        return new Order(List.of(
            "COF-500 x2", "FLT-103", "MUG-01"), 11730);
    }

    static void show(String s, Order o) {
        System.out.println(s + ": "
            + o.items().size() + " items, R$ "
            + o.total() / 100 + "."
            + o.total() % 100);
    }
}
```

```output
whole save: 4 items, R$ 162.30
push+inc in the db: 5 items, R$ 207.30
```

```notes
21 = "It is the trap's `findById` + `save`: the 2nd save writes the copy read before the 1st. Expected: 5 items."
32 = "MongoDB guarantees this per document, no lock needed."
```

```kotlin name=lost_item.kt
data class Order(
    val items: List<String>, val total: Long,
) {
    fun with(item: String, v: Long) =
        Order(items + item, total + v)
}

fun fresh() = Order(
    listOf("COF-500 x2", "FLT-103", "MUG-01"), 11730)

var db = fresh() // document 981

// updateOne with $push and $inc: the server
// applies the change to the current version
@Synchronized
fun pushInc(item: String, v: Long) {
    db = db.with(item, v)
}

fun show(s: String, o: Order) {
    println("$s: ${o.items.size} items, " +
        "R$ ${o.total / 100}.${o.total % 100}")
}

fun main() {
    val mug = 4500L // cents
    // two clicks on "Add mug"
    val r1 = db // read of the 1st click
    val r2 = db // read of the 2nd click
    db = r1.with("MUG-01", mug) // write back
    db = r2.with("MUG-01", mug) // write back
    show("whole save", db)

    db = fresh()
    pushInc("MUG-01", mug)
    pushInc("MUG-01", mug)
    show("push+inc in the db", db)
}
```

```output
whole save: 4 items, R$ 162.30
push+inc in the db: 5 items, R$ 207.30
```

```notes
15 = "MongoDB guarantees this per document, no lock needed."
31 = "It is the trap's read and write back: the 2nd write uses the copy read before the 1st. Expected: 5 items."
```

```python name=lost_item.py
from dataclasses import dataclass

@dataclass(frozen=True)
class Order:
    items: tuple[str, ...]
    total: int  # cents

    def with_item(
        self, item: str, value: int
    ) -> "Order":
        return Order((*self.items, item), self.total + value)

def fresh() -> Order:
    return Order(("COF-500 x2", "FLT-103", "MUG-01"), 11730)

db = fresh()  # document 981

# updateOne: $push + $inc
def push_inc(item: str, value: int) -> None:
    global db
    db = db.with_item(item, value)

def show(label: str) -> None:
    whole, cents = divmod(db.total, 100)
    print(f"{label}: {len(db.items)} items, "
          f"R$ {whole}.{cents:02}")

MUG = 4500  # cents
# two clicks on "Add mug"
r1 = db  # 1st click
r2 = db  # 2nd click
db = r1.with_item("MUG-01", MUG)  # replace_one
db = r2.with_item("MUG-01", MUG)  # replace_one
show("whole save")

db = fresh()
push_inc("MUG-01", MUG)
push_inc("MUG-01", MUG)
show("push+inc in the db")
```

```output
whole save: 4 items, R$ 162.30
push+inc in the db: 5 items, R$ 207.30
```

```notes
33 = "The trap: the 2nd writes the old copy. Expected: 5 items."
20 = "Guaranteed per document, no lock."
```

```typescript name=lost-item.ts
type Order = { items: string[]; total: number };

const add = (o: Order, item: string, v: number): Order =>
  ({ items: [...o.items, item], total: o.total + v });

const start = (): Order => ({
  items: ["CAF-500 x2", "FIL-103", "MUG-01"],
  total: 11730,
});

let db = start(); // document 981

// updateOne with $push and $inc: the server
// applies the change to the current version
function pushInc(item: string, v: number) {
  db = add(db, item, v);
}

function show(label: string, o: Order) {
  const cents = String(o.total % 100).padStart(2, "0");
  console.log(`${label}: ${o.items.length} items, R$ `
    + `${Math.floor(o.total / 100)}.${cents}`);
}

const mug = 4500; // cents
// two clicks on "Add mug"
const r1 = db; // findById of the 1st click
const r2 = db; // findById of the 2nd click
db = add(r1, "MUG-01", mug); // save
db = add(r2, "MUG-01", mug); // save
show("whole save", db);

db = start();
pushInc("MUG-01", mug);
pushInc("MUG-01", mug);
show("push+inc in the db", db);
```

```output
whole save: 4 items, R$ 162.30
push+inc in the db: 5 items, R$ 207.30
```

```notes
30 = "The trap again: the 2nd save writes a stale copy."
16 = "Per document, no lock of yours."
```

```go name=lost_item.go
package main

import (
	"fmt"
	"slices"
)

type Order struct {
	items []string
	total int64 // cents
}

func (o Order) with(item string, value int64) Order {
	items := append(slices.Clone(o.items), item)
	return Order{items, o.total + value}
}

var db Order // document 981

// updateOne with $push and $inc: the server
// applies the change to the current version
func pushInc(item string, value int64) {
	db = db.with(item, value)
}

func fresh() Order {
	return Order{[]string{
		"COF-500 x2", "FLT-103", "MUG-01"}, 11730}
}

func show(label string) {
	fmt.Printf("%s: %d items, R$ %d.%02d\n", label,
		len(db.items), db.total/100, db.total%100)
}

func main() {
	const mug int64 = 4500 // cents
	// two clicks on "Add mug"
	db = fresh()
	r1 := db                    // FindOne of the 1st click
	r2 := db                    // FindOne of the 2nd click
	db = r1.with("MUG-01", mug) // ReplaceOne
	db = r2.with("MUG-01", mug) // ReplaceOne
	show("whole save")

	db = fresh()
	pushInc("MUG-01", mug)
	pushInc("MUG-01", mug)
	show("push+inc in the db")
}
```

```output
whole save: 4 items, R$ 162.30
push+inc in the db: 5 items, R$ 207.30
```

```notes
22 = "One `UpdateOne` carries both changes: the item and the total never come apart."
43 = "`FindOne` + `ReplaceOne`: the 2nd writes a stale copy. Expected: 5 items."
```

```ruby name=lost_item.rb
Order = Data.define(:items, :total) do
  def add_item(item, price)
    Order.new(items: [*items, item], total: total + price)
  end
end

LOCK = Mutex.new

def fresh
  Order.new(
    items: ["COF-500 x2", "FLT-103", "MUG-01"], total: 11_730
  )
end

def show(label, order)
  total = order.total
  puts "#{label}: #{order.items.size} items, " \
       "R$ #{total / 100}.#{total % 100}"
end

price = 4500 # cents
# two clicks on "Add mug"
db = {}
db[981] = fresh
r1 = db[981] # find of the 1st click
r2 = db[981] # find of the 2nd click
db[981] = r1.add_item("MUG-01", price) # save
db[981] = r2.add_item("MUG-01", price) # save
show("whole save", db[981])

db[981] = fresh
# updateOne with $push and $inc: the server
# applies the change to the current version
2.times do
  LOCK.synchronize { db[981] = db[981].add_item("MUG-01", price) }
end
show("push+inc in the db", db[981])
```

```output
whole save: 4 items, R$ 162.30
push+inc in the db: 5 items, R$ 207.30
```

```notes
28 = "It is the trap's `find` + `save`: the 2nd save writes the copy read before the 1st. Expected: 5 items."
35 = "Here the `Mutex` plays the server. MongoDB guarantees this per document: your code takes no lock."
```

## incidente-indice.log

{{quiz:c3-incident-1}}

# The acknowledged write that vanished

- In a replica set, the primary writes to the oplog and the secondaries copy it later; the write concern says when the client gets OK.
- With w: 1, the OK comes from the primary alone. If it goes down before replicating, the elected node lacks the write, and the old primary undoes it in the rollback when it returns.
- With w: majority, the OK waits for the majority. Nobody votes for a candidate with a lagging oplog, so the elected node has the write.
- Majority is the default since MongoDB 5.0, except with an arbiter. I make it explicit in the connection, with retryWrites and an idempotent write.

## ideia.md

```md
# The acknowledged write that vanished
- In a **replica set**, the primary writes to the **oplog** (operations log), and the secondaries copy it later.
- The **write concern** says when the client gets OK. With `w: 1`, the primary is enough.
- With `w: "majority"`, the OK waits for the majority: 2 of 3 nodes.
- In the election, nobody votes for a candidate with a lagging oplog: the elected node has what the majority has.
- It is the default since 5.0, except with an arbiter, in a **PSA** (Primary-Secondary-Arbiter).
```

```notes
3 = "Writing with `w: 1` \"for performance\" trades a few milliseconds for orders that can vanish."
```

## WriteConcernReplicaSet.java

```java
import java.util.*;

public class WriteConcernReplicaSet {
    record Node(String name, List<String> oplog) {
        public String toString() {
            return name + oplog;
        }
    }

    public static void main(String[] args) {
        scenario(false);
        scenario(true);
    }

    static void scenario(boolean majority) {
        System.out.println(majority
            ? "== w: majority" : "== w: 1");
        Node a = node("A"), b = node("B"), c = node("C");
        a.oplog().add("990"); // writes on the primary
        if (majority) b.oplog().add("990");
        System.out.println("1. OK to the client: "
            + List.of(a, b, c));
        // 2. A goes down before replicating more
        // 3. election between B and C
        Node elected = b.oplog().size()
            >= c.oplog().size() ? b : c;
        System.out.println("3. elected: " + elected);
        // 4. order 991 enters the new primary
        elected.oplog().add("991");
        // 5. A returns and compares with the primary
        var undone = new ArrayList<>(a.oplog());
        undone.removeAll(elected.oplog());
        System.out.println("5. rollback on A: "
            + (undone.isEmpty() ? "nothing" : undone));
        System.out.println("6. does order 990 exist? "
            + elected.oplog().contains("990"));
    }

    static Node node(String name) {
        return new Node(name,
            new ArrayList<>(List.of("980")));
    }
}
```

```output
== w: 1
1. OK to the client: [A[980, 990], B[980], C[980]]
3. elected: B[980]
5. rollback on A: [990]
6. does order 990 exist? false
== w: majority
1. OK to the client: [A[980, 990], B[980, 990], C[980]]
3. elected: B[980, 990]
5. rollback on A: nothing
6. does order 990 exist? true
```

```notes
20 = "With majority, the OK waits for B to copy: 2 of 3 nodes have 990."
25 = "In real life, whoever has the newest oplog wins because the others refuse the vote to whoever is behind."
33 = "MongoDB keeps what was undone in a separate .bson file. Nobody warns the client."
```

```kotlin name=write_concern_replica_set.kt
data class Node(val name: String) {
    val oplog = mutableListOf("980")
    override fun toString() = "$name$oplog"
}

fun scenario(majority: Boolean) {
    println(if (majority) "== w: majority" else "== w: 1")
    val (a, b, c) = listOf(Node("A"), Node("B"), Node("C"))
    a.oplog += "990" // writes on the primary
    if (majority) b.oplog += "990"
    println("1. OK to the client: ${listOf(a, b, c)}")
    // 2. A goes down before replicating more
    // 3. election between B and C
    val elected = if (b.oplog.size >= c.oplog.size) b else c
    println("3. elected: $elected")
    // 4. order 991 enters the new primary
    elected.oplog += "991"
    // 5. A returns and compares with the primary
    val undone = a.oplog - elected.oplog.toSet()
    println("5. rollback on A: " +
        undone.ifEmpty { "nothing" })
    val exists = "990" in elected.oplog
    println("6. does order 990 exist? $exists")
}

fun main() {
    scenario(majority = false)
    scenario(majority = true)
}
```

```output
== w: 1
1. OK to the client: [A[980, 990], B[980], C[980]]
3. elected: B[980]
5. rollback on A: [990]
6. does order 990 exist? false
== w: majority
1. OK to the client: [A[980, 990], B[980, 990], C[980]]
3. elected: B[980, 990]
5. rollback on A: nothing
6. does order 990 exist? true
```

```notes
10 = "With majority, the OK waits for B to copy: 2 of 3 nodes have 990."
14 = "In real life, whoever has the newest oplog wins because the others refuse the vote to whoever is behind."
19 = "MongoDB keeps what was undone in a separate .bson file. Nobody warns the client."
```

```python name=write_concern_replica_set.py
from dataclasses import dataclass, field

@dataclass
class Node:
    name: str
    oplog: list[int] = field(default_factory=lambda: [980])

    def __repr__(self) -> str:
        return f"{self.name}{self.oplog}"

def scenario(majority: bool) -> None:
    print("== w: majority" if majority else "== w: 1")
    a, b, c = Node("A"), Node("B"), Node("C")
    a.oplog.append(990)  # writes on the primary
    if majority:
        b.oplog.append(990)
    print(f"1. OK to the client: {[a, b, c]}")
    # 2. A goes down before replicating more
    # 3. election between B and C
    elected = max(b, c, key=lambda node: len(node.oplog))
    print(f"3. elected: {elected}")
    # 4. order 991 enters the new primary
    elected.oplog.append(991)
    # 5. A returns and compares
    undone = [
        op for op in a.oplog if op not in elected.oplog
    ]
    print("5. rollback on A:",
          undone or "nothing")
    print("6. does order 990 exist?",
          990 in elected.oplog)

scenario(majority=False)
scenario(majority=True)
```

```output
== w: 1
1. OK to the client: [A[980, 990], B[980], C[980]]
3. elected: B[980]
5. rollback on A: [990]
6. does order 990 exist? False
== w: majority
1. OK to the client: [A[980, 990], B[980, 990], C[980]]
3. elected: B[980, 990]
5. rollback on A: nothing
6. does order 990 exist? True
```

```notes
16 = "With majority, the OK waits for B to copy: 2 of 3 nodes have 990."
20 = "In real life, whoever has the newest oplog wins because the others refuse the vote to whoever is behind."
25 = "MongoDB keeps what was undone in a separate .bson file. Nobody warns the client."
```

```typescript name=write-concern-replica-set.ts
type Member = { name: string; oplog: string[] };

const node = (name: string): Member =>
  ({ name, oplog: ["980"] });
const show = (...ns: Member[]) =>
  "[" + ns.map(n => `${n.name}[${n.oplog.join(", ")}]`)
    .join(", ") + "]";

function scenario(majority: boolean) {
  console.log(majority ? "== w: majority" : "== w: 1");
  const a = node("A"), b = node("B"), c = node("C");
  a.oplog.push("990"); // write on the primary
  if (majority) b.oplog.push("990");
  console.log(`1. OK to the client: ${show(a, b, c)}`);
  // 2. A goes down before replicating more
  // 3. election between B and C
  const elected =
    b.oplog.length >= c.oplog.length ? b : c;
  console.log(`3. elected: ${elected.name}`
    + `[${elected.oplog.join(", ")}]`);
  // 4. order 991 enters the new primary
  elected.oplog.push("991");
  // 5. A returns and compares with the primary
  const undone = a.oplog.filter(
    id => !elected.oplog.includes(id));
  console.log("5. rollback on A: "
    + (undone.length === 0
      ? "nothing" : `[${undone.join(", ")}]`));
  console.log("6. order 990 exists? "
    + elected.oplog.includes("990"));
}

scenario(false);
scenario(true);
```

```output
== w: 1
1. OK to the client: [A[980, 990], B[980], C[980]]
3. elected: B[980]
5. rollback on A: [990]
6. order 990 exists? false
== w: majority
1. OK to the client: [A[980, 990], B[980, 990], C[980]]
3. elected: B[980, 990]
5. rollback on A: nothing
6. order 990 exists? true
```

```notes
13 = "Majority: the OK waits for B."
18 = "Nodes refuse to vote for a lagging one."
26 = "The undone goes to a .bson file."
```

```go name=write_concern_replica_set.go
package main

import (
	"fmt"
	"slices"
)

type Node struct {
	name  string
	oplog []int
}

func (n *Node) String() string {
	return fmt.Sprintf("%s%v", n.name, n.oplog)
}

func scenario(majority bool) {
	if majority {
		fmt.Println("== w: majority")
	} else {
		fmt.Println("== w: 1")
	}
	a, b, c := node("A"), node("B"), node("C")
	a.oplog = append(a.oplog, 990) // on the primary
	if majority {
		b.oplog = append(b.oplog, 990)
	}
	fmt.Println("1. OK to the client:", []*Node{a, b, c})
	// 2. A goes down before replicating more
	// 3. election between B and C
	elected := b
	if len(c.oplog) > len(b.oplog) {
		elected = c
	}
	fmt.Println("3. elected:", elected)
	// 4. order 991 enters the new primary
	elected.oplog = append(elected.oplog, 991)
	// 5. A returns and compares with the primary
	var undone []int
	for _, op := range a.oplog {
		if !slices.Contains(elected.oplog, op) {
			undone = append(undone, op)
		}
	}
	if len(undone) == 0 {
		fmt.Println("5. rollback on A:", "nothing")
	} else {
		fmt.Println("5. rollback on A:", undone)
	}
	fmt.Println("6. does order 990 exist?",
		slices.Contains(elected.oplog, 990))
}

func node(name string) *Node {
	return &Node{name, []int{980}}
}

func main() {
	scenario(false)
	scenario(true)
}
```

```output
== w: 1
1. OK to the client: [A[980 990] B[980] C[980]]
3. elected: B[980]
5. rollback on A: [990]
6. does order 990 exist? false
== w: majority
1. OK to the client: [A[980 990] B[980 990] C[980]]
3. elected: B[980 990]
5. rollback on A: nothing
6. does order 990 exist? true
```

```notes
26 = "With majority, the OK waits for B to copy: 2 of 3 nodes have 990."
32 = "In real life, whoever has the newest oplog wins because the others refuse the vote to whoever is behind."
46 = "MongoDB keeps what was undone in a separate .bson file. Nobody warns the client."
```

```ruby name=write_concern_replica_set.rb
Node = Data.define(:name, :oplog) do
  def to_s = "#{name}[#{oplog.join(", ")}]"
end

def node(name) = Node.new(name: name, oplog: ["980"])

def write(first, second, majority)
  first.oplog << "990" # writes on the primary
  second.oplog << "990" if majority
end

# 2. A goes down before replicating more
# 3. election between B and C
def elect(first, second)
  first.oplog.size >= second.oplog.size ? first : second
end

def roll_back(old, elected)
  undone = old.oplog - elected.oplog
  undone.empty? ? "nothing" : "[#{undone.join(", ")}]"
end

def scenario(majority)
  puts(majority ? "== w: majority" : "== w: 1")
  a, b, c = %w[A B C].map { node(it) }
  write(a, b, majority)
  puts "1. OK to the client: [#{[a, b, c].join(", ")}]"
  elected = elect(b, c)
  puts "3. elected: #{elected}"
  # 4. order 991 enters the new primary
  elected.oplog << "991"
  # 5. A returns and compares with the primary
  puts "5. rollback on A: #{roll_back(a, elected)}"
  puts "6. does order 990 exist? #{elected.oplog.include?("990")}"
end

scenario(false)
scenario(true)
```

```output
== w: 1
1. OK to the client: [A[980, 990], B[980], C[980]]
3. elected: B[980]
5. rollback on A: [990]
6. does order 990 exist? false
== w: majority
1. OK to the client: [A[980, 990], B[980, 990], C[980]]
3. elected: B[980, 990]
5. rollback on A: nothing
6. does order 990 exist? true
```

```notes
9 = "With majority, the OK waits for B to copy: 2 of 3 nodes have 990."
14 = "In real life, whoever has the newest oplog wins because the others refuse the vote to whoever is behind."
19 = "MongoDB keeps what was undone in a separate .bson file. Nobody warns the client."
```

```panel
kind = "flow"
title = "With w: 1"
steps = [
  "A writes 990 and acknowledges",
  "A goes down",
  "B is elected",
  "order 991 continues on B",
  "A returns",
]
```

## incidente-rollback.log

{{quiz:c4-incident-1}}

# Going deeper: what the interviewer digs into

- Cassandra is LSM: the write goes to the commit log and the memtable, and nothing on disk is changed; reads and compaction pay the bill.
- Deleting is writing a tombstone. A queue in Cassandra makes the read cross thousands of them: a warning at 1,000, the query aborted at 100,000.
- The tombstone lives gc_grace_seconds (10 days) so a replica that was down does not resurrect the data; the repair runs within that period.
- A big partition cannot be split: I put a bucket in the key (customer + month, or hash % N) and fan out on read.
- Writing with majority and reading from a secondary can bring the old value, because the default read concern is local. In DynamoDB, the GSI only has eventual reads.

## lsm.md

```md
# Why writing to Cassandra is cheap
- A database with a **B-tree** (PostgreSQL) finds the page on disk and rewrites it in place.
- Cassandra is **LSM** (Log-Structured Merge): it never modifies the disk.
- The write goes to the end of the **commit log** and to a sorted in-memory table, the **memtable**.
- When full, the memtable becomes an **SSTable** (Sorted String Table), immutable.
- **Compaction** merges SSTables and keeps the newest version of each row.
```

```notes
5 = "Reading may need several SSTables. Each one's bloom filter says \"definitely not here\" or \"maybe here\", and avoids opening most of them."
6 = "Write amplification: compaction rewrites the same data several times on disk."
```

```panel
kind = "table"
title = "B-tree vs LSM"
header = ["", "B-tree", "LSM"]
rows = [
  ["Write", "updates the page (random)", "commit log + memtable (sequential)"],
  ["Read", "one path down the tree", "memtable + several SSTables"],
  ["Delete", "removes the entry", "writes a tombstone"],
]
```

## JobQueue.java

```java
import java.util.*;

public class JobQueue {
    static final String DEAD = "tombstone";

    public static void main(String[] a) {
        for (int n : new int[] {500, 50_000, 150_000})
            read(n);
    }

    // n jobs inserted, processed and deleted;
    // 1 new job waits at the head of the queue
    static void read(int n) {
        var partition =
            new TreeMap<Integer, String>();
        for (int id = 0; id < n; id++) {
            partition.put(id, "job"); // INSERT
            partition.put(id, DEAD);  // DELETE
        }
        partition.put(n, "job");
        int dead = 0;
        for (var v : partition.values()) {
            if (v != DEAD) break;
            if (++dead > 100_000) {
                System.out.println(n
                    + ": ERROR query aborted");
                return;
            }
        }
        System.out.println(n + ": "
            + (dead > 1_000 ? "WARN " : "ok ")
            + "1 live, " + dead + " tombstones");
    }
}
```

```output
500: ok 1 live, 500 tombstones
50000: WARN 1 live, 50000 tombstones
150000: ERROR query aborted
```

```notes
18 = "The DELETE does not remove the row: it writes a marker. Only compaction discards it."
24 = "Cassandra's defaults: tombstone_warn_threshold 1,000 (only warns) and tombstone_failure_threshold 100,000 (aborts)."
```

```kotlin name=job_queue.kt
const val DEAD = "tombstone"

// n jobs inserted, processed and deleted;
// 1 new job waits at the head of the queue
fun read(n: Int) {
    val partition = sortedMapOf<Int, String>()
    for (id in 0..<n) {
        partition[id] = "job" // INSERT
        partition[id] = DEAD // DELETE
    }
    partition[n] = "job"
    var dead = 0
    for (v in partition.values) {
        if (v != DEAD) break
        if (++dead > 100_000) {
            println("$n: ERROR query aborted")
            return
        }
    }
    val level = if (dead > 1_000) "WARN" else "ok"
    println("$n: $level 1 live, $dead tombstones")
}

fun main() {
    listOf(500, 50_000, 150_000).forEach(::read)
}
```

```output
500: ok 1 live, 500 tombstones
50000: WARN 1 live, 50000 tombstones
150000: ERROR query aborted
```

```notes
9 = "The DELETE does not remove the row: it writes a marker. Only compaction discards it."
15 = "Cassandra's defaults: tombstone_warn_threshold 1,000 (only warns) and tombstone_failure_threshold 100,000 (aborts)."
```

```python name=job_queue.py
TOMBSTONE = object()

# n jobs inserted, processed and deleted;
# 1 new job waits at the head of the queue
def read(n: int) -> None:
    partition: dict[int, object] = {}
    for job_id in range(n):
        partition[job_id] = "job"       # INSERT
        partition[job_id] = TOMBSTONE   # DELETE
    partition[n] = "job"
    dead = 0
    for _, value in sorted(partition.items()):
        if value is not TOMBSTONE:
            break
        dead += 1
        if dead > 100_000:
            print(f"{n}: ERROR query aborted")
            return
    level = "WARN " if dead > 1_000 else "ok "
    print(f"{n}: {level}1 live, {dead} tombstones")

for n in (500, 50_000, 150_000):
    read(n)
```

```output
500: ok 1 live, 500 tombstones
50000: WARN 1 live, 50000 tombstones
150000: ERROR query aborted
```

```notes
9 = "The DELETE does not remove the row: it writes a marker. Only compaction discards it."
16 = "Cassandra's defaults: tombstone_warn_threshold 1,000 (only warns) and tombstone_failure_threshold 100,000 (aborts)."
```

```typescript name=job-queue.ts
const DEAD = "tombstone";

// n jobs inserted, processed and deleted;
// 1 new job waits at the head of the queue
function read(n: number) {
  const partition = new Map<number, string>();
  for (let id = 0; id < n; id++) {
    partition.set(id, "job"); // INSERT
    partition.set(id, DEAD);  // DELETE
  }
  partition.set(n, "job");
  let dead = 0;
  for (const v of partition.values()) {
    if (v !== DEAD) break;
    if (++dead > 100_000) {
      console.log(`${n}: ERROR query aborted`);
      return;
    }
  }
  console.log(`${n}: ${dead > 1_000 ? "WARN " : "ok "}`
    + `1 live, ${dead} tombstones`);
}

for (const n of [500, 50_000, 150_000]) read(n);
```

```output
500: ok 1 live, 500 tombstones
50000: WARN 1 live, 50000 tombstones
150000: ERROR query aborted
```

```notes
9 = "DELETE does not remove the row: it writes a marker. Only compaction discards it."
15 = "Cassandra defaults: tombstone_warn_threshold 1,000 (warns only) and tombstone_failure_threshold 100,000 (aborts)."
```

```go name=job_queue.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

type State int

const (
	Job State = iota
	Tombstone
)

// n jobs inserted, processed and deleted;
// 1 new job waits at the head of the queue
func read(n int) {
	partition := map[int]State{}
	for id := range n {
		partition[id] = Job       // INSERT
		partition[id] = Tombstone // DELETE
	}
	partition[n] = Job
	dead := 0
	for _, id := range slices.Sorted(maps.Keys(partition)) {
		if partition[id] != Tombstone {
			break
		}
		dead++
		if dead > 100_000 {
			fmt.Printf("%d: ERROR query aborted\n", n)
			return
		}
	}
	level := "ok "
	if dead > 1_000 {
		level = "WARN "
	}
	fmt.Printf("%d: %s1 live, %d tombstones\n",
		n, level, dead)
}

func main() {
	for _, n := range []int{500, 50_000, 150_000} {
		read(n)
	}
}
```

```output
500: ok 1 live, 500 tombstones
50000: WARN 1 live, 50000 tombstones
150000: ERROR query aborted
```

```notes
22 = "The DELETE does not remove the row: it writes a marker. Only compaction discards it."
31 = "Cassandra's defaults: tombstone_warn_threshold 1,000 (only warns) and tombstone_failure_threshold 100,000 (aborts)."
```

```ruby name=job_queue.rb
DEAD = :tombstone

# n jobs inserted, processed and deleted;
# 1 new job waits at the head of the queue
def fill(jobs)
  # the Hash keeps the ids in insertion order
  partition = {}
  jobs.times do |id|
    partition[id] = "job" # INSERT
    partition[id] = DEAD # DELETE
  end
  partition[jobs] = "job"
  partition
end

def scan(partition)
  dead = 0
  partition.each_value do |value|
    break unless value == DEAD

    dead += 1
    break if dead > 100_000
  end
  dead
end

def read(jobs)
  dead = scan(fill(jobs))
  return puts("#{jobs}: ERROR query aborted") if dead > 100_000

  level = dead > 1_000 ? "WARN" : "ok"
  puts "#{jobs}: #{level} 1 live, #{dead} tombstones"
end

[500, 50_000, 150_000].each { read(it) }
```

```output
500: ok 1 live, 500 tombstones
50000: WARN 1 live, 50000 tombstones
150000: ERROR query aborted
```

```notes
10 = "The DELETE does not remove the row: it writes a marker. Only compaction discards it."
22 = "Cassandra's defaults: tombstone_warn_threshold 1,000 (only warns) and tombstone_failure_threshold 100,000 (aborts)."
```

## incidente-zumbi.log

{{quiz:c5-incident-1}}

## consistencia.md

```md
# Reading right after writing
- In MongoDB, the **read preference** picks the node; the **read concern** picks what you see: `local` or `majority`.
- Causal session with read and write concern majority: the secondary waits to catch up with your write.
- In DynamoDB, the table accepts **ConsistentRead**, at twice the read cost. The **GSI** (Global Secondary Index) is updated asynchronously and refuses it.
```
