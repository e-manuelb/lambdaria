+++
title = "ORM, JPA and the N+1 problem"
npc = "Courier Lépido"
hello = [
  "I used to be the most worn-out courier of the catacombs: one volume per trip, fifty trips per list.",
  "Now I count the trips before I climb the stairs. Come, I'll show you the counter.",
]
after = "Fetched it all at once, and my legs thank you."

[track_titles]
python = "ORM, SQLAlchemy and the N+1 problem"
go = "N+1 with plain queries"
js-ts = "N+1 with node-postgres"
kotlin = "N+1 with the Exposed DSL"
php = "ORM, Eloquent and the N+1 problem"

[techniques.join-fetch]
name = "Fetch together in the use case"
desc = "When the screen will use the association, fetch it together: a small, fixed number of queries instead of 1 + N (in JPA, JOIN FETCH or @EntityGraph)."

[techniques.paginate-ids-first]
name = "Paginate the ids first"
desc = "Paginating over a collection join counts wrong: paginate only the ids, then fetch those orders with their items (in JPA, JOIN FETCH with Pageable also paginates in memory)."

[techniques.open-in-view-off]
name = "No queries in the response"
desc = "What the response uses comes from an explicit fetch or a DTO, with no query and no connection held while the JSON is built (in Spring, spring.jpa.open-in-view=false)."
+++

# One trip to the database per order

- Spring Data generates JPQL, Hibernate generates SQL and in the end it is all JDBC: the SQL that runs depends on the mapping and the methods I call.
- A LAZY collection is a proxy: the query goes out on first use, like size() or iteration, not on getItems().
- Touching each parent's lazy collection in a loop makes 1 + N queries; on a lazy @ManyToOne, N is the number of distinct parents.
- The cost is queries × RTT: I look at the SQL in development and count the queries in a test.

## ideia.md

```md
# One trip to the database per order
- **Spring Data** generates the query from the method name, in **JPQL** (Jakarta Persistence Query Language).
- **JPA** (Jakarta Persistence API) is the **ORM** (Object-Relational Mapping) standard. **Hibernate** implements it and translates JPQL into **SQL** (Structured Query Language).
- In the end, it is all **JDBC** (Java Database Connectivity): pool connection, PreparedStatement, ResultSet.
- A collection (`@OneToMany`) is **LAZY** by default, a proxy: the SELECT goes out when the collection is first used (size, iteration).
- `getItems()` in a loop: 1 query for the list + **N**, one per order.
- Lazy `@ManyToOne`: N is the number of **distinct customers**. The context doesn't fetch the same id twice.
```

```notes
4 = "In dev, `spring.jpa.show-sql=true`. In a test, count the queries (Hibernate statistics)."
6 = "It's like going to the market 30 times for 30 items, instead of taking the cart."
```

```panel
kind = "bars"
title = "Queries with lazy"
caption = "With an RTT (Round-Trip Time) of 1 ms, 1001 queries are 1 s of network alone."
unit = "queries"
items = [
  { label = "N = 10", value = 11.0, color = "ok" },
  { label = "N = 100", value = 101.0, color = "num" },
  { label = "N = 1000", value = 1001.0, color = "erro" },
]
```

## QueryCounter.java

```java
import java.util.*;

public class QueryCounter {
    static int sql = 0; // query counter
    static final List<String> ITEMS =
        List.of("Book", "Mug", "T-shirt");

    static List<Integer> orders() { // 50 orders
        sql++;
        var ids = new ArrayList<Integer>();
        for (int i = 1; i <= 50; i++) ids.add(i);
        return ids;
    }
    static List<String> items(int order) {
        sql++;
        return ITEMS;
    }
    static String customer(int id) {
        sql++;
        return "customer " + id;
    }
    // select o ... join fetch o.items: 150 rows
    static int joinFetch() { sql++; return 50 * 3; }

    public static void main(String[] args) {
        int total = 0;
        for (int o : orders()) // o.getItems() in the loop
            total += items(o).size();
        System.out.println("lazy, items: " + total
            + " items in " + sql + " queries");

        sql = 0; // o.getCustomer(): 5 customers
        var context = new HashMap<Integer, String>();
        for (int o : orders())
            context.computeIfAbsent(o % 5,
                QueryCounter::customer);
        System.out.println("lazy, customer: " + sql
            + " queries (1 + 5 distinct)");

        sql = 0;
        total = joinFetch();
        System.out.println("join fetch: " + total
            + " items in " + sql + " query");
    }
}
```

```output
lazy, items: 150 items in 51 queries
lazy, customer: 6 queries (1 + 5 distinct)
join fetch: 150 items in 1 query
```

```notes
23 = "150 rows in one query: fewer trips, more rows."
35 = "It's the persistence context: a map by id, which is why it's 5 and not 50."
```

## armadilha.java

{{quiz:c1-trap-1}}

# One trip to the database per order {track=python}

- SQLAlchemy builds the SQL from select() and the mapping, and a driver sends it: the queries that run depend on how I declared and used the relationships.
- A relationship is lazy by default (lazy="select"): the query goes out the first time I access the attribute, such as order.items.
- Accessing each parent's relationship in a loop makes 1 + N queries; on a many-to-one, N is the number of distinct parents.
- The cost is queries × RTT: I look at the SQL in development and count the queries in a test.

## ideia.md

```md
# One trip to the database per order
- **SQLAlchemy** is the **ORM** (Object-Relational Mapping): classes are mapped to tables, `select()` becomes **SQL** (Structured Query Language).
- Below it there is a **DB-API** (Python Database API) driver, such as pg8000 or psycopg, over a connection from the **pool**.
- `relationship()` is **lazy** by default: the SELECT goes out on the first access to the attribute.
- `order.items` in a loop: 1 query for the list + **N**, one per order.
- Many-to-one, `order.customer`: N is the number of **distinct customers**. The Session finds the ones it already has by primary key.
```

```notes
4 = "In dev, `create_engine(..., echo=True)` prints the SQL. In a test, count with the `before_cursor_execute` event."
6 = "It's like going to the market 30 times for 30 items, instead of taking the cart."
```

```panel
kind = "bars"
title = "Queries with lazy"
caption = "With an RTT (Round-Trip Time) of 1 ms, 1001 queries are 1 s of network alone."
unit = "queries"
items = [
  { label = "N = 10", value = 11.0, color = "ok" },
  { label = "N = 100", value = 101.0, color = "num" },
  { label = "N = 1000", value = 1001.0, color = "erro" },
]
```

## query_counter.py

```python
import os

from sqlalchemy import (
    ForeignKey, create_engine, event, select)
from sqlalchemy.orm import (
    DeclarativeBase, Mapped, Session,
    joinedload, mapped_column, relationship)

class Base(DeclarativeBase):
    pass

class Customer(Base):
    __tablename__ = "customer"
    id: Mapped[int] = mapped_column(primary_key=True)

class Order(Base):
    __tablename__ = "orders"
    id: Mapped[int] = mapped_column(primary_key=True)
    customer_id: Mapped[int] = mapped_column(
        ForeignKey("customer.id"))
    customer: Mapped[Customer] = relationship()
    items: Mapped[list["Item"]] = relationship()

class Item(Base):
    __tablename__ = "item"
    id: Mapped[int] = mapped_column(primary_key=True)
    order_id: Mapped[int] = mapped_column(
        ForeignKey("orders.id"))

engine = create_engine(os.environ["DATABASE_URL"])
Base.metadata.create_all(engine)
with Session(engine) as session, session.begin():
    session.add_all(
        Customer(id=c) for c in range(1, 6))
    session.add_all(
        Order(id=n, customer_id=n % 5 + 1,
              items=[Item(), Item(), Item()])
        for n in range(1, 51))

sql = []  # every statement sent to the database

@event.listens_for(engine, "before_cursor_execute")
def count(conn, cursor, statement, *args):
    sql.append(statement)

with Session(engine) as session:
    orders = session.scalars(select(Order)).all()
    total = sum(len(o.items) for o in orders)
    print(f"lazy, items: {total} items "
          f"in {len(sql)} queries")

sql.clear()
with Session(engine) as session:
    orders = session.scalars(select(Order)).all()
    buyers = {o.customer.id for o in orders}
    print(f"lazy, customer: {len(sql)} queries "
          f"(1 + {len(buyers)} distinct)")

sql.clear()
with Session(engine) as session:
    orders = session.scalars(
        select(Order).options(joinedload(Order.items))
    ).unique().all()
    total = sum(len(o.items) for o in orders)
    print(f"joinedload: {total} items "
          f"in {len(sql)} query")
```

```output
lazy, items: 150 items in 51 queries
lazy, customer: 6 queries (1 + 5 distinct)
joinedload: 150 items in 1 query
```

```notes
42 = "An engine event: it runs before every statement, lazy loads included."
55 = "Five customers only: the Session's identity map answers the repeats, which is why it's 6 and not 51."
62 = "One query with a JOIN: 150 rows, fewer trips."
```

## armadilha.py

{{quiz:c1-trap-2}}

# Every query in the loop is a trip {track=go}

- pgx runs exactly the SQL I write: there is no ORM and no lazy collection.
- A query inside a loop over a list makes 1 + N queries.
- A map of what was already read brings N down to the distinct values; a JOIN brings it to one.
- The cost is queries × RTT (Round-Trip Time): I count the queries in a test.

## ideia.md

```md
# Every query in the loop is a trip
- No **ORM** (Object-Relational Mapping) here: **pgx** sends the **SQL** (Structured Query Language) I write, when I call it.
- `Query` or `QueryRow` in a loop: 1 query for the list + **N**, one per element.
- A `map` of customers already read makes N the number of **distinct** ones.
- Each query costs an **RTT** (Round-Trip Time), even when the database answers at once.
- A `pgx.QueryTracer` sees every query: in a test, it counts them.
```

```notes
3 = "`QueryRow` looks cheap in the code, but each call crosses the network."
```

## query_count.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
)

// trips counts every statement sent
type trips struct{ n int }

func (t *trips) TraceQueryStart(ctx context.Context, _ *pgx.Conn,
	_ pgx.TraceQueryStartData) context.Context {
	t.n++
	return ctx
}
func (t *trips) TraceQueryEnd(context.Context, *pgx.Conn,
	pgx.TraceQueryEndData) {
}

const schema = `
CREATE TABLE customer (id int PRIMARY KEY, name text);
INSERT INTO customer SELECT g, 'c' || g FROM generate_series(1, 5) g;
CREATE TABLE orders (id int PRIMARY KEY, customer_id int);
INSERT INTO orders SELECT g, g % 5 + 1 FROM generate_series(1, 50) g;
CREATE TABLE item (order_id int, name text);
INSERT INTO item SELECT g, n FROM generate_series(1, 50) g,
  unnest(ARRAY['Book', 'Mug', 'T-shirt']) n`

func main() {
	ctx := context.Background()
	cfg, _ := pgx.ParseConfig(os.Getenv("DATABASE_URL"))
	count := &trips{}
	cfg.Tracer = count
	db, err := pgx.ConnectConfig(ctx, cfg)
	check(err)
	defer db.Close(ctx)
	_, err = db.Exec(ctx, schema)
	check(err)

	count.n = 0
	total := 0
	for _, id := range ints(ctx, db, "SELECT id FROM orders") {
		total += len(ints(ctx, db,
			"SELECT order_id FROM item WHERE order_id = $1", id))
	}
	fmt.Println("in a loop:", total, "items in", count.n, "queries")

	count.n = 0
	names := map[int]string{} // customers already read
	for _, c := range ints(ctx, db, "SELECT customer_id FROM orders") {
		if _, ok := names[c]; !ok {
			var name string
			check(db.QueryRow(ctx,
				"SELECT name FROM customer WHERE id = $1", c).Scan(&name))
			names[c] = name
		}
	}
	fmt.Println("with a map:", count.n, "queries (1 + 5 distinct)")

	count.n = 0
	total = len(ints(ctx, db, `SELECT o.id FROM orders o
		JOIN item i ON i.order_id = o.id`))
	fmt.Println("JOIN:", total, "items in", count.n, "query")
}

func ints(ctx context.Context, db *pgx.Conn, sql string, args ...any) []int {
	rows, err := db.Query(ctx, sql, args...)
	check(err)
	list, err := pgx.CollectRows(rows, pgx.RowTo[int])
	check(err)
	return list
}

func check(err error) {
	if err != nil {
		panic(err)
	}
}
```

```output
in a loop: 150 items in 51 queries
with a map: 6 queries (1 + 5 distinct)
JOIN: 150 items in 1 query
```

```notes
14 = "pgx calls this once for each query sent."
52 = "The map lives for this request only: 5 reads instead of 50."
```

## armadilha.go

{{quiz:c1-trap-3}}

# Every await in the loop is a trip {track=js-ts}

- pg sends exactly the SQL I write: there is no ORM and no lazy collection.
- A query inside a loop over a list makes 1 + N queries.
- Promise.all doesn't lower the count: it only overlaps the trips.
- A Map of what was already read, or a JOIN, lowers the number: I count the queries in a test.

## ideia.md

```md
# Every query in the loop is a trip
No **ORM** (Object-Relational Mapping) here: `pg` sends the **SQL** (Structured Query Language) I write.
`await db.query` in a `for`: 1 query for the list + **N**, one per element.
`Promise.all` sends the same N queries: they just wait together.
A `Map` of customers already read makes N the number of **distinct** ones.
Each query costs an **RTT** (Round-Trip Time), even when the database answers at once.
To count them, I wrap `query` in a function of my own.
```

```notes
4 = "On a single `pg.Client`, the queries still line up, one at a time."
```

## count-queries.ts

```typescript
import pg from "pg";

const schema = `
CREATE TABLE customer (id int PRIMARY KEY, name text);
INSERT INTO customer SELECT g, 'c' || g FROM generate_series(1, 5) g;
CREATE TABLE orders (id int PRIMARY KEY, customer_id int);
INSERT INTO orders SELECT g, g % 5 + 1 FROM generate_series(1, 50) g;
CREATE TABLE item (order_id int, name text);
INSERT INTO item SELECT g, n FROM generate_series(1, 50) g,
  unnest(ARRAY['Book', 'Mug', 'T-shirt']) n`;

const db = new pg.Client({ connectionString: process.env.DATABASE_URL });
await db.connect();
await db.query(schema);

// counts every query sent
let trips = 0;
async function run(sql: string, params: unknown[] = []) {
  trips++;
  return (await db.query(sql, params)).rows;
}

trips = 0;
let total = 0;
for (const order of await run("SELECT id FROM orders")) {
  const items = await run(
    "SELECT * FROM item WHERE order_id = $1", [order.id]);
  total += items.length;
}
console.log(`in a loop: ${total} items in ${trips} queries`);

trips = 0;
const names = new Map<number, string>(); // customers already read
for (const order of await run("SELECT customer_id FROM orders")) {
  const id: number = order.customer_id;
  if (!names.has(id)) {
    const [c] = await run(
      "SELECT name FROM customer WHERE id = $1", [id]);
    names.set(id, c.name);
  }
}
console.log(`with a Map: ${trips} queries (1 + 5 distinct)`);

trips = 0;
total = (await run(`SELECT o.id FROM orders o
  JOIN item i ON i.order_id = o.id`)).length;
console.log(`JOIN: ${total} items in ${trips} query`);
await db.end();
```

```output
in a loop: 150 items in 51 queries
with a Map: 6 queries (1 + 5 distinct)
JOIN: 150 items in 1 query
```

```notes
18 = "Every query goes through here: the counter misses none."
36 = "The Map lives for this request only: 5 reads instead of 50."
```

## armadilha.ts

{{quiz:c1-trap-4}}

# Every query in a loop is a trip {track=kotlin}

- Exposed's DSL loads nothing on its own: every query is one I wrote.
- A query inside a loop over a list makes 1 + N queries.
- A `Query` sends nothing when built: it runs when I iterate it, and again the next time.
- A map of what was already read, or a join, lowers the number: I count the queries in a test.

## ideia.md

```md
# Every query in a loop is a trip
The **DSL** (Domain-Specific Language) of Exposed has no lazy association: each `selectAll` becomes the **SQL** (Structured Query Language) I wrote.
A query inside a `for` is 1 for the list + **N**, one per element.
A `Query` is a description: `toList()` runs it once and keeps the rows.
A `map` of customers already read makes N the number of **distinct** ones.
Each query costs an **RTT** (Round-Trip Time), even when the database answers at once.
To count them, I register a `SqlLogger` with `addLogger`.
```

```notes
4 = "Iterating the same `Query` twice sends the SQL twice."
```

## query_count.kt

```kotlin
import org.jetbrains.exposed.v1.core.*
import org.jetbrains.exposed.v1.core.statements.StatementContext
import org.jetbrains.exposed.v1.jdbc.*
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

object Customers : Table("customer") {
    val id = integer("id")
    val name = varchar("name", 20)
    override val primaryKey = PrimaryKey(id)
}

object Orders : Table("orders") {
    val id = integer("id")
    val customer = integer("customer_id") references Customers.id
    override val primaryKey = PrimaryKey(id)
}

object Items : Table("item") {
    val order = integer("order_id") references Orders.id
    val name = varchar("name", 20)
}

// every statement passes through here
var trips = 0
val counter = object : SqlLogger {
    override fun log(
        context: StatementContext, transaction: Transaction,
    ) { trips++ }
}

fun main() {
    Database.connect(System.getenv("JDBC_DATABASE_URL"))
    transaction {
        SchemaUtils.drop(Items, Orders, Customers)
        SchemaUtils.create(Customers, Orders, Items)
        Customers.batchInsert(1..5) {
            this[Customers.id] = it
            this[Customers.name] = "c$it"
        }
        Orders.batchInsert(1..50) {
            this[Orders.id] = it
            this[Orders.customer] = it % 5 + 1
        }
        val names = listOf("Book", "Mug", "T-shirt")
        Items.batchInsert((1..50).flatMap { o ->
            names.map { o to it }
        }) { (o, n) ->
            this[Items.order] = o
            this[Items.name] = n
        }
    }
    transaction {
        addLogger(counter)

        var total = 0
        for (order in Orders.selectAll()) {
            total += Items.selectAll()
                .where { Items.order eq order[Orders.id] }
                .count().toInt()
        }
        println("in a loop: $total items in $trips queries")

        trips = 0
        val cache = mutableMapOf<Int, String>() // already read
        for (order in Orders.selectAll()) {
            cache.getOrPut(order[Orders.customer]) {
                Customers.selectAll()
                    .where {
                        Customers.id eq order[Orders.customer]
                    }
                    .single()[Customers.name]
            }
        }
        println(
            "with a map: $trips queries (1 + 5 distinct)"
        )

        trips = 0
        total = (Orders innerJoin Items)
            .selectAll().toList().size
        println("join: $total items in $trips query")

        trips = 0
        val query = Orders.selectAll() // nothing sent yet
        val before = trips
        query.forEach { }
        query.forEach { }
        println(
            "Query: $before when built, $trips after 2 loops"
        )
    }
}
```

```output
in a loop: 150 items in 51 queries
with a map: 6 queries (1 + 5 distinct)
join: 150 items in 1 query
Query: 0 when built, 2 after 2 loops
```

```notes
26 = "Exposed calls this for each statement it sends."
66 = "The map lives for this run only: 5 reads instead of 50."
```

## armadilha.kt

{{quiz:c1-trap-5}}

# Every touch of a relation can be a trip {track=php}

- An Eloquent relation is lazy by default: the first read of it runs a query.
- Reading it inside a loop makes 1 + N queries, even for a many-to-one.
- `with()` reads a relation for the whole list with one more query.
- Eloquent doesn't share models by id: two orders of one customer read the customer twice.

## ideia.md

```md
# Every touch of a relation can be a trip
**Eloquent** is Laravel's **ORM** (Object-Relational Mapping): a model is one row, and the **SQL** (Structured Query Language) goes out through **PDO** (PHP Data Objects).
`$order->items` runs its query on the first read and keeps the result in that object.
In a loop: 1 query for the list + **N**, one per order.
`with('items')` asks for all the items at once; `load()` fills a relation of models already in hand.
`withCount('items')` adds a total per order to the list.
Each query costs an **RTT** (Round-Trip Time): `enableQueryLog()` lets me count them.
```

```notes
3 = "A second read of the relation on the same object sends nothing."
```

## query_count.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Illuminate\Database\Capsule\Manager;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasMany;

/** @property-read string $name */
final class Customer extends Model
{
    public $timestamps = false;
}

final class Item extends Model
{
    public $timestamps = false;
}

/**
 * @property-read Customer $customer
 * @property-read Collection<int, Item> $items
 */
final class Order extends Model
{
    public $timestamps = false;

    /** @return BelongsTo<Customer, $this> */
    public function customer(): BelongsTo
    {
        return $this->belongsTo(Customer::class);
    }

    /** @return HasMany<Item, $this> */
    public function items(): HasMany
    {
        return $this->hasMany(Item::class);
    }
}

$capsule = new Manager();
$capsule->addConnection(
    ['driver' => 'sqlite', 'database' => ':memory:']);
$capsule->setAsGlobal();
$capsule->bootEloquent();
$db = $capsule->getConnection();
$db->unprepared('
    create table customers (id integer primary key, name text);
    create table orders (id integer primary key, customer_id int);
    create table items (id integer primary key, order_id int)');
for ($c = 1; $c <= 5; $c++) {
    $db->table('customers')->insert(['id' => $c, 'name' => "C$c"]);
}
for ($o = 1; $o <= 50; $o++) {
    $db->table('orders')->insert(
        ['id' => $o, 'customer_id' => $o % 5 + 1]);
    $db->table('items')->insert([['order_id' => $o],
        ['order_id' => $o], ['order_id' => $o]]);
}

function queries(Closure $work): int
{
    $db = Manager::connection();
    $db->flushQueryLog();
    $db->enableQueryLog();
    $work();
    return count($db->getQueryLog());
}

echo "lazy items, 50 orders: ", queries(function (): void {
    foreach (Order::all() as $order) {
        $order->items->count();
    }
}), " queries\n";

echo "lazy customer, 5 customers: ", queries(function (): void {
    $names = [];
    foreach (Order::all() as $order) {
        $names[] = $order->customer->name;
    }
}), " queries\n";

echo "with('items'): ", queries(function (): void {
    foreach (Order::query()->with('items')->get() as $order) {
        $order->items->count();
    }
}), " queries\n";

$a = Order::query()->findOrFail(1)->customer;
$b = Order::query()->findOrFail(6)->customer;
echo "orders 1 and 6, one customer object: ",
    var_export($a === $b, true), "\n";
```

```output
lazy items, 50 orders: 51 queries
lazy customer, 5 customers: 51 queries
with('items'): 2 queries
orders 1 and 6, one customer object: false
```

```notes
88 = "The list's items come in one query, before the loop."
96 = "Two separate reads: two objects for the same customer row."
```

## armadilha.php

{{quiz:c1-trap-6}}

# Fetch together, without paying another bill

- Everything LAZY in the mapping, and each use case says what to fetch: EAGER can't be turned off per query.
- JOIN FETCH and @EntityGraph bring everything in one query and multiply rows; batch makes 1 + N/batch; a DTO brings only the screen's columns.
- JOIN FETCH of a collection with Pageable paginates in memory: I paginate the ids and then fetch those parents with their children.
- Reports, analytical SQL and bulk work fit JdbcClient with a DTO better; JPA shines at transactional writes of aggregates.

## ideia.md

```md
# Three ways to fetch together
- **JOIN FETCH**: parent and children in one query, but each item becomes a row.
- **@EntityGraph**`(attributePaths = "items")`: the same, as a LEFT JOIN, even on a derived method.
- **Batch fetching**: lazy stays, but each touch loads a batch (`hibernate.default_batch_fetch_size=50`).
- **DTO** (Data Transfer Object): only the screen's columns, with `select new ...OrderSummary(o.id, c.name, size(o.items))`.
- Hibernate team's rule: **everything LAZY**, and each use case says what to fetch.
- SQL that doesn't become an entity (window functions, bulk UPDATE): `JdbcClient` or jOOQ.
```

```notes
2 = "Hibernate 6 returns each order once. Two Lists in the same fetch give MultipleBagFetchException."
6 = "EAGER can't be turned off in a query; fetching together can."
```

```panel
kind = "table"
title = "1000 orders, 3 items each"
header = ["Strategy", "Queries", "Rows", "When to use"]
rows = [
  ["lazy", "1001", "4000", "nobody looks at the items"],
  ["JOIN FETCH", "1", "3000", "the screen uses the items"],
  ["batch of 50", "21", "4000", "pagination, several collections"],
  ["DTO", "1", "1000", "read for a screen or report"],
]
```

## Batches.java

```java
public class Batches {
    static int sql;

    // o.getItems().size() on each order of the page
    static int queries(int n, int batch) {
        sql = 1; // select of the orders
        var loaded = new boolean[n];
        for (int i = 0; i < n; i++) {
            if (loaded[i]) continue;
            sql++; // items of the batch, all at once
            int end = Math.min(i + batch, n);
            for (int j = i; j < end; j++)
                loaded[j] = true;
        }
        return sql;
    }

    // join fetch: orders and items in the same select
    static final int JOIN_FETCH = 1;

    public static void main(String[] a) {
        for (int n : new int[] {10, 100, 1000})
            System.out.printf(
                "N = %4d  lazy: %4d | join fetch: %d"
                + " | batch of 50: %d%n",
                n, queries(n, 1), JOIN_FETCH,
                queries(n, 50));
    }
}
```

```output
N =   10  lazy:   11 | join fetch: 1 | batch of 50: 2
N =  100  lazy:  101 | join fetch: 1 | batch of 50: 3
N = 1000  lazy: 1001 | join fetch: 1 | batch of 50: 21
```

```notes
10 = "On PostgreSQL, Hibernate generates `where order_id = any (?)`."
13 = "Touching one list also loads those of the next orders."
```

## incidente-pagina.log

{{quiz:c2-incident-1}}

# Fetch together, without paying another bill {track=python}

- Relationships stay lazy in the model, and each query says what to load with options(): selectinload, joinedload or raiseload.
- selectinload adds one query per relationship, by the parents' keys, 500 at a time; joinedload uses a single JOIN and multiplies rows, so a collection needs unique().
- With limit(), joinedload wraps the page in a subquery; a join of mine with contains_eager limits rows, not parents. When in doubt, I page the parents and load the children after.
- Reports and bulk work fit a select of columns, or Core, better than entities; the ORM shines at transactional writes.

## ideia.md

```md
# Ways to fetch together
- **selectinload**: after the parents, one `SELECT ... WHERE order_id IN (...)`; 500 parents per query.
- **joinedload**: parent and children in one query, one row per child.
- Two collections with joinedload give **children × children** rows per parent.
- **contains_eager**: fills the collection from a `join()` I wrote, with whatever rows that join returns.
- **raiseload**: the access raises instead of querying.
- Screens and reports: `select(Order.id, Customer.name)` brings rows, not entities.
```

```notes
2 = "Nested relationships chain the loaders: `selectinload(A.bs).selectinload(B.cs)`."
5 = "Filtering the join also filters the collection that gets filled."
```

```panel
kind = "table"
title = "1000 orders, 3 items each"
header = ["Strategy", "Queries", "Rows", "When to use"]
rows = [
  ["lazy", "1001", "4000", "nobody looks at the items"],
  ["joinedload", "1", "3000", "many-to-one, small collection"],
  ["selectinload", "3", "4000", "collections, several of them"],
  ["columns only", "1", "as asked", "read for a screen or report"],
]
```

## loading.py

```python
import os

from sqlalchemy import (
    ForeignKey, create_engine, event, select)
from sqlalchemy.orm import (
    DeclarativeBase, Mapped, Session, joinedload,
    mapped_column, relationship, selectinload)

class Base(DeclarativeBase):
    pass

class Order(Base):
    __tablename__ = "orders"
    id: Mapped[int] = mapped_column(primary_key=True)
    items: Mapped[list["Item"]] = relationship()

class Item(Base):
    __tablename__ = "item"
    id: Mapped[int] = mapped_column(primary_key=True)
    order_id: Mapped[int] = mapped_column(
        ForeignKey("orders.id"), index=True)

engine = create_engine(os.environ["DATABASE_URL"])
Base.metadata.create_all(engine)
with Session(engine) as session, session.begin():
    session.add_all(
        Order(id=n, items=[Item(), Item(), Item()])
        for n in range(1, 1001))

stats = {"queries": 0, "rows": 0}

@event.listens_for(engine, "after_cursor_execute")
def count(conn, cursor, *args):
    stats["queries"] += 1
    stats["rows"] += cursor.rowcount

strategies = {
    "lazy": [],
    "selectinload": [selectinload(Order.items)],
    "joinedload": [joinedload(Order.items)],
}
for name, options in strategies.items():
    stats.update(queries=0, rows=0)
    with Session(engine) as session:
        query = select(Order).options(*options)
        orders = session.scalars(query).unique().all()
        for order in orders:
            len(order.items)
    print(f"{name:12} queries={stats['queries']:<4} "
          f"rows={stats['rows']}")
```

```output
lazy         queries=1001 rows=4000
selectinload queries=3    rows=4000
joinedload   queries=1    rows=3000
```

```notes
32 = "rowcount of a SELECT: the rows that came back."
46 = "With joinedload on a collection, unique() is required: one row per item."
```

## incidente-pagina.log

{{quiz:c2-incident-2}}

# Fetching together in plain SQL {track=go}

- A JOIN brings parents and children in one query, one row per child.
- Two queries keep the parents whole: the page, then the children with = ANY($1), grouped in a map.
- LIMIT over a JOIN counts rows, not parents: I paginate the ids first.
- A second list in the same JOIN multiplies rows: each list gets its own query.

## ideia.md

```md
# Fetching together in plain SQL
- **JOIN**: parent and child in one query; the parent repeats on every row.
- **Two queries**: the parents, then `WHERE order_id = ANY($1)` with their ids.
- pgx sends the slice as one array parameter: one statement for 10 or 1000 ids.
- I group the children in a `map[int][]string` by parent id, to join them in Go.
- For a screen, I select only the columns it shows.
```

```notes
4 = "No string of `$1, $2, $3` to build."
```

## two_queries.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
)

const schema = `
CREATE TABLE orders (id int PRIMARY KEY);
INSERT INTO orders SELECT generate_series(1, 1000);
CREATE TABLE item (order_id int, name text);
INSERT INTO item SELECT g, n FROM generate_series(1, 1000) g,
  unnest(ARRAY['Book', 'Mug', 'T-shirt']) n`

type item struct {
	OrderID int
	Name    string
}

func main() {
	ctx := context.Background()
	db, err := pgx.Connect(ctx, os.Getenv("DATABASE_URL"))
	check(err)
	defer db.Close(ctx)
	_, err = db.Exec(ctx, schema)
	check(err)

	for _, n := range []int{10, 100, 1000} {
		rows, err := db.Query(ctx,
			"SELECT id FROM orders ORDER BY id LIMIT $1", n)
		check(err)
		page, err := pgx.CollectRows(rows, pgx.RowTo[int])
		check(err)
		rows, err = db.Query(ctx, `SELECT order_id, name FROM item
			WHERE order_id = ANY($1)`, page)
		check(err)
		items, err := pgx.CollectRows(rows, pgx.RowToStructByPos[item])
		check(err)

		byOrder := map[int][]string{}
		for _, it := range items {
			byOrder[it.OrderID] = append(byOrder[it.OrderID], it.Name)
		}
		fmt.Printf("N = %4d  loop: %4d queries | ANY: 2 queries,"+
			" %4d item rows, %4d groups\n",
			n, 1+n, len(items), len(byOrder))
	}
}

func check(err error) {
	if err != nil {
		panic(err)
	}
}
```

```output
N =   10  loop:   11 queries | ANY: 2 queries,   30 item rows,   10 groups
N =  100  loop:  101 queries | ANY: 2 queries,  300 item rows,  100 groups
N = 1000  loop: 1001 queries | ANY: 2 queries, 3000 item rows, 1000 groups
```

```notes
38 = "The whole page goes in one parameter."
45 = "One pass over the rows builds the groups."
```

## incidente-pagina.log

{{quiz:c2-incident-3}}

# Fetching together with SQL and a Map {track=js-ts}

- A JOIN brings parents and children in one query, one row per child.
- Two queries keep the parents whole: the page, then the children with = ANY($1), grouped in a Map.
- LIMIT over a JOIN counts rows, not parents: I paginate the ids first.
- A second list in the same JOIN multiplies rows: each list gets its own query.

## ideia.md

```md
# Fetching together with SQL and a Map
**JOIN**: parent and child in one query; the parent repeats on every row.
**Two queries**: the parents, then `WHERE order_id = ANY($1)` with their ids.
`pg` sends the array as one parameter: `[ids]` in the list of values.
I group the children in a `Map` by parent id.
`pg` hands `int8` back as a string: the keys of my `Map` have one type.
```

```notes
4 = "No string of `$1, $2, $3` to build."
```

## two-queries.ts

```typescript
import pg from "pg";

const schema = `
CREATE TABLE orders (id int PRIMARY KEY);
INSERT INTO orders SELECT generate_series(1, 1000);
CREATE TABLE item (order_id int, name text);
INSERT INTO item SELECT g, n FROM generate_series(1, 1000) g,
  unnest(ARRAY['Book', 'Mug', 'T-shirt']) n`;

type Item = { order_id: number; name: string };

const db = new pg.Client({ connectionString: process.env.DATABASE_URL });
await db.connect();
await db.query(schema);

for (const n of [10, 100, 1000]) {
  const page = await db.query<{ id: number }>(
    "SELECT id FROM orders ORDER BY id LIMIT $1", [n]);
  const ids = page.rows.map((r) => r.id);
  const items = await db.query<Item>(
    `SELECT order_id, name FROM item
     WHERE order_id = ANY($1)`, [ids]);

  const byOrder = new Map<number, string[]>();
  for (const it of items.rows) {
    const list = byOrder.get(it.order_id) ?? [];
    list.push(it.name);
    byOrder.set(it.order_id, list);
  }
  console.log(`N = ${String(n).padStart(4)}  loop: `
    + `${String(1 + n).padStart(4)} queries | ANY: 2 queries, `
    + `${String(items.rows.length).padStart(4)} item rows, `
    + `${String(byOrder.size).padStart(4)} groups`);
}
await db.end();
```

```output
N =   10  loop:   11 queries | ANY: 2 queries,   30 item rows,   10 groups
N =  100  loop:  101 queries | ANY: 2 queries,  300 item rows,  100 groups
N = 1000  loop: 1001 queries | ANY: 2 queries, 3000 item rows, 1000 groups
```

```notes
22 = "The whole page goes in one parameter."
25 = "One pass over the rows builds the groups."
```

## incidente-pagina.log

{{quiz:c2-incident-4}}

# Fetching together with the Exposed DSL {track=kotlin}

- `innerJoin` brings parents and children in one query, one row per child.
- Two queries keep the parents whole: the page, then the children with `inList`, grouped with `groupBy`.
- `limit()` over a join counts rows, not parents: I paginate the ids first.
- A second list in the same join multiplies rows: each list gets its own query.

## ideia.md

```md
# Fetching together with the Exposed DSL
**Join**: `innerJoin` uses the key declared with `references`; the parent repeats on every row.
**Two queries**: the parents, then `where { Items.order inList ids }`.
`groupBy` on the result gives a map from the parent id to its children.
`associateBy` builds a map with one row per id.
For a screen, `select(...)` names only the columns it shows.
A column left out of `select` can't be read from the row.
```

```notes
5 = "Reading it throws `IllegalStateException`: the column is not in the record set."
```

```panel
kind = "table"
title = "1000 orders, 3 items each"
header = ["Strategy", "Queries", "Rows", "When to use"]
rows = [
  ["query in a loop", "1001", "4000", "never for a list"],
  ["join", "1", "3000", "one list, no pagination"],
  ["two queries", "2", "4000", "pagination, several lists"],
  ["select columns", "1", "as asked", "read for a screen or report"],
]
```

## two_queries.kt

```kotlin
import org.jetbrains.exposed.v1.core.*
import org.jetbrains.exposed.v1.core.statements.StatementContext
import org.jetbrains.exposed.v1.jdbc.*
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

object Orders : Table("orders") {
    val id = integer("id")
    override val primaryKey = PrimaryKey(id)
}

object Items : Table("item") {
    val order = integer("order_id") references Orders.id
    val name = varchar("name", 20)
}

// every statement passes through here
var trips = 0
val counter = object : SqlLogger {
    override fun log(
        context: StatementContext, transaction: Transaction,
    ) { trips++ }
}

fun main() {
    Database.connect(System.getenv("JDBC_DATABASE_URL"))
    transaction {
        SchemaUtils.drop(Items, Orders)
        SchemaUtils.create(Orders, Items)
        Orders.batchInsert(1..1000) { this[Orders.id] = it }
        val names = listOf("Book", "Mug", "T-shirt")
        Items.batchInsert((1..1000).flatMap { o ->
            names.map { o to it }
        }) { (o, n) ->
            this[Items.order] = o
            this[Items.name] = n
        }
    }
    for (n in listOf(10, 100, 1000)) transaction {
        addLogger(counter)
        trips = 0
        val page = Orders.selectAll().orderBy(Orders.id)
            .limit(n).map { it[Orders.id] }
        val byOrder = Items.selectAll()
            .where { Items.order inList page }
            .groupBy({ it[Items.order] }, { it[Items.name] })
        val rows = byOrder.values.sumOf { it.size }
        println(
            "N = %4d  loop: %4d queries | inList: %d queries,"
                .format(n, 1 + n, trips)
                + " %4d item rows, %4d groups"
                    .format(rows, byOrder.size)
        )
    }
    transaction {
        val joined = (Orders innerJoin Items).selectAll()
            .orderBy(Orders.id).limit(10)
        val found = joined.map { it[Orders.id] }.distinct()
        println("join with limit(10): ${found.size} orders")
    }
}
```

```output
N =   10  loop:   11 queries | inList: 2 queries,   30 item rows,   10 groups
N =  100  loop:  101 queries | inList: 2 queries,  300 item rows,  100 groups
N = 1000  loop: 1001 queries | inList: 2 queries, 3000 item rows, 1000 groups
join with limit(10): 4 orders
```

```notes
44 = "The whole page goes in one query."
45 = "One pass over the rows builds the groups."
58 = "10 rows, not 10 orders: each order has 3 items."
```

## incidente-pagina.log

{{quiz:c2-incident-5}}

# Eager loading with Eloquent {track=php}

- `with()` runs one query per relation, with `IN` on the ids of the list.
- A dot goes deeper: `with('items.product')`.
- A join repeats the parent once per child, so `limit()` counts rows.
- To paginate, I page the parents and load the children of that page with `with()`.

## ideia.md

```md
# Eager loading with Eloquent
**with()**: the list's query, then `select * from items where items.order_id in (...)`.
Eloquent hands each child to its parent by the foreign key.
**join**: one query, one row per child; the parent columns repeat.
`whereHas()` filters the parents by what their children have.
A report that needs plain rows can skip the models with `toBase()`.
```

```panel
kind = "table"
title = "1000 orders, 3 items each"
header = ["Strategy", "Queries", "Rows", "When to use"]
rows = [
  ["query in a loop", "1001", "4000", "never for a list"],
  ["join", "1", "3000", "one list, no pagination"],
  ["`with()`", "2", "4000", "pagination, several lists"],
]
```

## two_queries.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Illuminate\Database\Capsule\Manager;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;

final class Item extends Model
{
    public $timestamps = false;
}

/** @property-read Collection<int, Item> $items */
final class Order extends Model
{
    public $timestamps = false;

    /** @return HasMany<Item, $this> */
    public function items(): HasMany
    {
        return $this->hasMany(Item::class);
    }
}

$capsule = new Manager();
$capsule->addConnection(
    ['driver' => 'sqlite', 'database' => ':memory:']);
$capsule->setAsGlobal();
$capsule->bootEloquent();
$db = $capsule->getConnection();
$db->unprepared('
    create table orders (id integer primary key);
    create table items (id integer primary key, order_id int,
        name text);
    insert into orders (id) values (1), (2), (3);
    insert into items (order_id, name) values
        (1, "pen"), (1, "ink"), (1, "pad"), (2, "map")');

$db->enableQueryLog();
$orders = Order::query()->with('items')
    ->orderBy('id')->limit(2)->get();
foreach ($db->getQueryLog() as ['query' => $sql]) {
    echo str_replace('"', '', $sql), "\n";
}
echo "with: ", $orders->count(), " orders, ",
    $orders->pluck('items')->flatten()->count(), " items\n";

$rows = Order::query()
    ->join('items', 'items.order_id', '=', 'orders.id')
    ->orderBy('orders.id')->limit(2)->get();
echo "join: ", $rows->count(), " rows, ",
    $rows->unique('order_id')->count(), " order\n";
```

```output
select * from orders order by id asc limit 2
select * from items where items.order_id in (1, 2)
with: 2 orders, 4 items
join: 2 rows, 1 order
```

```notes
44 = "Two statements: the orders, then their items with `IN`."
53 = "Here `limit(2)` counts joined rows, not orders."
```

## incidente-pagina.log

{{quiz:c2-incident-6}}

# The context remembers everything

- In the transaction, the persistence context is an id → entity map: the same id returns the same object, with no second SELECT.
- Hibernate keeps a snapshot on load; at flush, before commit, it compares and UPDATEs only what changed. save() on a managed entity is redundant.
- Outside the transaction the entity is detached: changing it generates no SQL, and save() on it becomes a merge, with a SELECT and then an UPDATE.
- Any set on a managed entity becomes an UPDATE at commit, even if I only wanted to format the response.

## ideia.md

```md
# The context remembers everything
- **Identity map**: inside the transaction, one id, one instance.
- **Snapshot**: on load, Hibernate keeps the state of each entity.
- **Flush**: before COMMIT, and before a query that depends on what changed.
- **Dirty checking**: at flush, it compares with the snapshot and UPDATEs only the changed ones.
- States: **transient** (new), **managed** (in the context), **detached** (context closed). There is also removed.
```

```notes
3 = "Changing to the same value generates no UPDATE (checked on Hibernate 6.6)."
5 = "By default the UPDATE writes all columns; @DynamicUpdate writes only the changed ones."
```

```panel
kind = "flow"
title = "The life of an entity"
steps = [
  "new",
  "persist or findById",
  "flush + COMMIT",
  "context closes",
  "save()",
]
```

## PersistenceContext.java

```java
import java.util.*;

public class PersistenceContext {
    static class Customer {
        final long id;
        String name;
        Customer(long id, String name) {
            this.id = id;
            this.name = name;
        }
    }
    static Map<Long, String> table =
        new TreeMap<>(Map.of(1L, "Ana", 2L, "Bia"));
    static void sql(String s) {
        System.out.println("  SQL: " + s);
    }

    static class EntityManager {
        Map<Long, Customer> managed = new HashMap<>();
        Map<Long, String> snapshots = new HashMap<>();

        Customer find(long id) {
            var c = managed.get(id);
            if (c != null) return c;
            sql("select ... where id = " + id);
            c = new Customer(id, table.get(id));
            managed.put(id, c);
            snapshots.put(id, c.name);
            return c;
        }
        Customer merge(Customer detached) {
            var c = find(detached.id);
            c.name = detached.name;
            return c;
        }
        void flush() {
            for (var c : managed.values())
                if (!c.name.equals(snapshots.get(c.id))) {
                    sql("update ... set name = '"
                        + c.name + "'");
                    table.put(c.id, c.name);
                    snapshots.put(c.id, c.name);
                }
        }
        void close() {
            managed.clear();
            snapshots.clear();
        }
    }

    public static void main(String[] args) {
        System.out.println("1) find(1) twice:");
        var em = new EntityManager();
        var a = em.find(1);
        System.out.println("  same instance? "
            + (a == em.find(1)));
        System.out.println("2) setName, without save():");
        a.name = "Ana Souza";
        em.flush();
        System.out.println("3) commit with no change:");
        em.flush();
        System.out.println("  (no UPDATE)");
        System.out.println("4) after the commit:");
        em.close(); // a becomes detached
        a.name = "Ana S.";
        System.out.println("  database: " + table.get(1L));
        System.out.println("5) save() of the detached:");
        var em2 = new EntityManager();
        var b = em2.merge(a);
        System.out.println("  other instance? "
            + (b != a));
        em2.flush();
    }
}
```

```output
1) find(1) twice:
  SQL: select ... where id = 1
  same instance? true
2) setName, without save():
  SQL: update ... set name = 'Ana Souza'
3) commit with no change:
  (no UPDATE)
4) after the commit:
  database: Ana Souza
5) save() of the detached:
  SQL: select ... where id = 1
  other instance? true
  SQL: update ... set name = 'Ana S.'
```

```notes
24 = "Identity map: already in the context, no SQL."
38 = "Dirty checking: compares with the snapshot taken on load."
```

## armadilha.java

{{quiz:c3-trap-1}}

# The Session remembers everything {track=python}

- The Session keeps an identity map: one primary key, one object; get() of an object it already has emits no SQL.
- It tracks what I changed and, at flush, UPDATEs only those columns. Flush happens at commit and, with autoflush, before a query; there is no save().
- commit() expires the objects: the next access reloads them. Outside the Session they are detached, and merge() brings one back.
- Any change to a loaded object becomes SQL at commit, even if I only wanted to format the response.

## ideia.md

```md
# The Session remembers everything
- **Identity map**: inside the Session, one primary key, one instance.
- **Unit of work**: changes are recorded and written at **flush**, in order.
- **Autoflush**: before a query, pending changes are sent.
- **Commit** expires the loaded attributes: reading one reloads it in a new transaction.
- States: **transient**, **pending**, **persistent**, **detached**. There is also deleted.
```

```notes
2 = "get() looks in the map first; the key is the class and the primary key."
5 = "`expire_on_commit=False` turns expiry off."
```

```panel
kind = "flow"
title = "The life of an object"
steps = [
  "transient",
  "add()",
  "flush + commit",
  "Session closes",
  "merge()",
]
```

## persistence_context.py

```python
import os

from sqlalchemy import create_engine, event, select
from sqlalchemy.orm import (
    DeclarativeBase, Mapped, Session, mapped_column)

class Base(DeclarativeBase):
    pass

class Customer(Base):
    __tablename__ = "customer"
    id: Mapped[int] = mapped_column(primary_key=True)
    name: Mapped[str]
    city: Mapped[str]

engine = create_engine(os.environ["DATABASE_URL"])
Base.metadata.create_all(engine)
with Session(engine) as session, session.begin():
    session.add(Customer(id=1, name="Ana", city="Faro"))

@event.listens_for(engine, "before_cursor_execute")
def show(conn, cursor, statement, *args):
    words = statement.split()
    end = words.index("WHERE")
    if words[0] == "SELECT":
        print("  SQL: SELECT ...", *words[end:end + 2])
    else:
        print("  SQL:", *words[:end])

with Session(engine) as session:
    print("1) get(1) twice:")
    a = session.get(Customer, 1)
    print("  same instance?", a is session.get(Customer, 1))
    print("2) new name, then a query:")
    a.name = "Ana Souza"
    session.scalars(select(Customer).where(
        Customer.city == "Faro")).all()
    print("3) commit:")
    session.commit()
    print("4) read the name after the commit:")
    print(" ", a.name)

print("5) closed session:")
a.name = "Ana S."  # a is detached
print("  no SQL")
print("6) merge() in a new session:")
with Session(engine) as session, session.begin():
    b = session.merge(a)
    print("  other instance?", b is not a)
```

```output
1) get(1) twice:
  SQL: SELECT ... WHERE customer.id
  same instance? True
2) new name, then a query:
  SQL: UPDATE customer SET name=%s::VARCHAR
  SQL: SELECT ... WHERE customer.city
3) commit:
4) read the name after the commit:
  SQL: SELECT ... WHERE customer.id
  Ana Souza
5) closed session:
  no SQL
6) merge() in a new session:
  SQL: SELECT ... WHERE customer.id
  other instance? True
  SQL: UPDATE customer SET name=%s::VARCHAR
```

```notes
33 = "Identity map: already there, no SQL."
35 = "Nothing is sent here; the query below flushes first."
48 = "merge() loads the row, copies the state and returns another object."
```

## armadilha.py

{{quiz:c3-trap-2}}

# Rows become copies {track=go}

- pgx keeps no context and no snapshot: each read builds new values.
- Changing a field changes only my struct; the database changes when I send the UPDATE.
- Assigning a struct copies it, and range hands me a copy of each element.
- RowsAffected tells me how many rows a write touched.

## ideia.md

```md
# Rows become copies
- Reading the same id twice sends two queries and builds **two structs**.
- There is no dirty checking: setting a field sends no SQL.
- The write is explicit: `Exec` with `UPDATE`, checking `RowsAffected`.
- In `for _, p := range list`, `p` is a **copy**: to change the element, I use `list[i]`.
- One instance per id is my job: a `map[int]*Customer` scoped to the request.
```

```notes
3 = "Dirty checking is what an ORM does at commit. pgx does not have it."
```

## copies.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
)

type customer struct {
	ID   int
	Name string
}

func find(ctx context.Context, db *pgx.Conn, id int) *customer {
	rows, _ := db.Query(ctx,
		"SELECT id, name FROM customer WHERE id = $1", id)
	c, err := pgx.CollectExactlyOneRow(rows,
		pgx.RowToAddrOfStructByPos[customer])
	check(err)
	return c
}

func main() {
	ctx := context.Background()
	db, err := pgx.Connect(ctx, os.Getenv("DATABASE_URL"))
	check(err)
	defer db.Close(ctx)
	_, err = db.Exec(ctx, `CREATE TABLE customer (id int, name text);
		INSERT INTO customer VALUES (1, 'Ana')`)
	check(err)

	a, b := find(ctx, db, 1), find(ctx, db, 1)
	fmt.Println("same pointer?", a == b)

	a.Name = "Ana Souza"
	fmt.Println("after setting the field:", find(ctx, db, 1).Name)

	tag, err := db.Exec(ctx,
		"UPDATE customer SET name = $1 WHERE id = $2", a.Name, a.ID)
	check(err)
	fmt.Println("after UPDATE:", find(ctx, db, 1).Name,
		"| rows:", tag.RowsAffected())
	fmt.Println("the other copy:", b.Name)
}

func check(err error) {
	if err != nil {
		panic(err)
	}
}
```

```output
same pointer? false
after setting the field: Ana
after UPDATE: Ana Souza | rows: 1
the other copy: Ana
```

```notes
34 = "Two reads, two structs."
40 = "Only this line changes the database."
```

## armadilha.go

{{quiz:c3-trap-3}}

# pg rows are plain objects {track=js-ts}

- pg keeps no context and no snapshot: each read builds new objects.
- Changing a property changes only my object; the database changes when I send the UPDATE.
- Assigning, or copying an array, doesn't duplicate the objects inside it.
- rowCount says how many rows a write touched, and RETURNING hands back the new values.

## ideia.md

```md
# Rows are plain objects
Reading the same id twice sends two queries and builds **two objects**.
There is no dirty checking: setting a property sends no SQL.
The write is explicit: `UPDATE`, checking `rowCount`.
`const b = a` and `[...rows]` share the objects; `{ ...a }` copies only the first level.
`sort` reorders the array itself; `toSorted` returns another one.
One instance per id is my job: a `Map` inside the request.
```

```notes
3 = "Dirty checking is what an ORM does at commit; `pg` doesn't have it."
```

## copies.ts

```typescript
import pg from "pg";

type Customer = { id: number; name: string };

const db = new pg.Client({ connectionString: process.env.DATABASE_URL });
await db.connect();
await db.query(`
CREATE TABLE customer (id int, name text);
INSERT INTO customer VALUES (1, 'Ana')`);

async function find(id: number): Promise<Customer> {
  const r = await db.query<Customer>(
    "SELECT id, name FROM customer WHERE id = $1", [id]);
  return r.rows[0]!;
}

const a = await find(1);
const b = await find(1);
console.log("same object?", a === b);

a.name = "Ana Souza";
console.log("after setting the property:", (await find(1)).name);

const r = await db.query(
  "UPDATE customer SET name = $1 WHERE id = $2", [a.name, a.id]);
console.log("after UPDATE:", (await find(1)).name,
  "| rows:", r.rowCount);
console.log("the other copy:", b.name);
await db.end();
```

```output
same object? false
after setting the property: Ana
after UPDATE: Ana Souza | rows: 1
the other copy: Ana
```

```notes
19 = "Two reads, two objects."
24 = "Only this call changes the database."
```

## armadilha.ts

{{quiz:c3-trap-4}}

# Rows become copies {track=kotlin}

- Exposed's DSL keeps no context and no snapshot: each query builds new rows.
- `copy()` changes only my object; the database changes when I call `update`.
- Two reads can give equal data classes that are not the same object.
- Read, add and write back can lose another request's change: `it[price] = price + 5` computes in the database.

## ideia.md

```md
# Rows become copies
A `ResultRow`, or the data class I build from it, is a photo of the moment of the query.
Nothing watches the object: with no `update`, nothing is written.
`update` returns how many rows it changed: 0 means the condition matched nothing.
A condition in the `where`, such as the old value or a version, detects that someone changed the row.
`updateReturning` hands back the new values in the same statement (PostgreSQL).
```

```notes
3 = "A `val` data class makes this visible: changing it gives another object."
```

## copies.kt

```kotlin
import org.jetbrains.exposed.v1.core.*
import org.jetbrains.exposed.v1.core.statements.StatementContext
import org.jetbrains.exposed.v1.jdbc.*
import org.jetbrains.exposed.v1.jdbc.transactions.transaction
import org.jetbrains.exposed.v1.jdbc.transactions.inTopLevelTransaction

object Products : Table("product") {
    val id = integer("id")
    val price = integer("price")
    override val primaryKey = PrimaryKey(id)
}

data class Product(val id: Int, val price: Int)

fun load(): Product {
    val row = Products.selectAll()
        .where { Products.id eq 1 }.single()
    return Product(row[Products.id], row[Products.price])
}

// another request: its own transaction, commits right away
fun otherAdds5() = inTopLevelTransaction {
    Products.update({ Products.id eq 1 }) {
        it[price] = price + 5
    }
}

fun main() {
    Database.connect(System.getenv("JDBC_DATABASE_URL"))
    transaction {
        SchemaUtils.drop(Products)
        SchemaUtils.create(Products)
        Products.insert {
            it[id] = 1
            it[price] = 10
        }
    }
    val first = transaction {
        val a = load()
        val b = load()
        println(
            "two reads: equal ${a == b}, same ${a === b}"
        )

        val dearer = a.copy(price = 99)
        println("copy ${dearer.price}, database ${load().price}")
        a
    }
    transaction {
        val read = load().price
        otherAdds5()
        Products.update({ Products.id eq 1 }) {
            it[price] = read + 5
        }
        println("read, then write: ${load().price}, not 20")
    }
    transaction {
        otherAdds5()
        Products.update({ Products.id eq 1 }) {
            it[price] = price + 5
        }
        println("computed in the database: ${load().price}")
    }
    println("the object from the start: ${first.price}")
}
```

```output
two reads: equal true, same false
copy 99, database 10
read, then write: 15, not 20
computed in the database: 25
the object from the start: 10
```

```notes
45 = "A new object; the row keeps 10."
53 = "The value was read before the other commit: its 5 is gone."
60 = "`price` here is the column: PostgreSQL adds to the current value."
```

## armadilha.kt

{{quiz:c3-trap-5}}

# Each read builds new models {track=php}

- Eloquent has no persistence context: every read builds a new model.
- A change lives in my object until `save()`.
- `save()` works out what changed by comparing with the values it read.
- `increment()` adds in the database; reading, adding and saving can lose another change.

## ideia.md

```md
# Each read builds new models
A model is a copy of one row, taken at the moment of the query.
Each column becomes a property of it, such as `$p->price`.
Nothing watches it: with no `save()`, nothing is written.
`refresh()` reads the row again into this same object.
`update()` on a model fills the attributes and saves.
```

## copies.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Illuminate\Database\Capsule\Manager;
use Illuminate\Database\Eloquent\Model;

/**
 * @property string $status
 * @property string $note
 */
final class Order extends Model
{
    public $timestamps = false;
    protected $guarded = [];
}

$capsule = new Manager();
$capsule->addConnection(
    ['driver' => 'sqlite', 'database' => ':memory:']);
$capsule->setAsGlobal();
$capsule->bootEloquent();
$db = $capsule->getConnection();
$db->unprepared('
    create table orders (id integer primary key,
        status text, note text)');
Order::query()->create(['status' => 'new', 'note' => '-']);

$first = Order::query()->findOrFail(1);
$second = Order::query()->findOrFail(1);
echo "same object: ",
    var_export($first === $second, true), "\n";

$first->status = 'paid';
$first->save();
echo "second still says: ", $second->status, "\n";

$second->note = 'gift';
$db->enableQueryLog();
$second->save();
foreach ($db->getQueryLog() as ['query' => $sql]) {
    echo str_replace('"', '', $sql), "\n";
}
$second->refresh();
echo "after refresh: ", $second->status, ", ",
    $second->note, "\n";
```

```output
same object: false
second still says: new
update orders set note = ? where id = ?
after refresh: paid, gift
```

```notes
34 = "Same id, two reads, two objects."
46 = "`refresh()` also brings the first object's change."
```

## armadilha.php

{{quiz:c3-trap-6}}

# When the context closes

- LazyInitializationException: a lazy association touched with the context closed, usually in the controller or JSON.
- The fix is to load in the transaction what the use case uses: fetch join, @EntityGraph or DTO. EAGER and open-in-view only hide it.
- Open-in-view, on by default in Spring Boot, holds the connection until the request ends. I turn it off.
- JPA defaults: to-many LAZY, to-one EAGER. I mark @ManyToOne and @OneToOne as LAZY.

## ideia.md

```md
# When the context closes
- **LazyInitializationException**: a proxy touched without a context ("no Session").
- Spring Boot turns **open-in-view** on: the context stays open until the response goes out.
- The price: a hidden SELECT while generating the **JSON** (JavaScript Object Notation) and a connection held all request.
- I turn it off: `spring.jpa.open-in-view=false`. The hidden lazy becomes an exception in the tests.
- Fix: load **in the transaction** what the use case uses: fetch join, `@EntityGraph` or DTO.
```

```notes
3 = "At startup comes the WARN \"spring.jpa.open-in-view is enabled by default\"."
```

```panel
kind = "table"
title = "JPA fetch defaults"
caption = "In JPQL, an EAGER @ManyToOne can still become an extra query per row."
header = ["Annotation", "Default", "What I do"]
rows = [
  ["`@OneToMany`, `@ManyToMany`", "LAZY", "I leave it LAZY"],
  ["`@ManyToOne`, `@OneToOne`", "EAGER", "I mark it LAZY"],
]
```

## incidente-lazy.log

{{quiz:c4-incident-1}}

## incidente-pool.log

{{quiz:c4-incident-2}}

# When the Session closes {track=python}

- DetachedInstanceError: a lazy or expired attribute accessed after the Session closed, often in the response.
- Fix: load inside the Session what the use case uses, with a loader option or a column select, and return plain data.
- A Session holds its connection from the first query until commit, rollback or close. I don't keep a transaction open across a slow call.
- Many-to-one is lazy="select" too. expire_on_commit=False keeps, after the commit, what was already loaded.

## ideia.md

```md
# When the Session closes
- **DetachedInstanceError**: "is not bound to a Session".
- A **Session per request**, opened by a dependency: the connection stays checked out from the first query.
- The price of a long request: the pool (5 + 10 overflow by default) runs out while everyone waits.
- `lazy="raise"` or `raiseload("*")` turn a hidden query into an error in the tests.
- Fix: load **inside the block** what the response uses and convert it to a dict or a schema.
```

```notes
4 = "Default pool: `pool_size=5`, `max_overflow=10`, `pool_timeout=30`."
```

```panel
kind = "table"
title = "Loading strategies declared on the relationship"
header = ["lazy=", "On access", "Use"]
rows = [
  ['`"select"` (default)', "runs a query", "per-query options override it"],
  ['`"selectin"`, `"joined"`', "already loaded", "always needed"],
  ['`"raise"`', "raises", "finding hidden queries"],
]
```

## incidente-lazy.log

{{quiz:c4-incident-3}}

## incidente-pool.log

{{quiz:c4-incident-4}}

# Rows hold a connection {track=go}

- A pool Query keeps one connection until its Rows close.
- An early return does not close them.
- A query inside the loop takes a second connection.
- rows.Err() says whether the list is complete.

## ideia.md

```md
# Rows hold a connection
- `pool.Query` takes a connection and gives it back only when the **Rows** close.
- `defer rows.Close()` right after checking the error covers every `return`.
- `pgx.CollectRows` reads everything and closes: then I can query again.
- `rows.Next()` returns false at the end **and** on failure: `rows.Err()` tells which.
```

```notes
2 = "`QueryRow` gives it back inside `Scan`."
```

## incidente-aninhado.log

{{quiz:c4-incident-5}}

## incidente-pool.log

{{quiz:c4-incident-6}}

# Pool connections are borrowed {track=js-ts}

- pool.query takes a connection, runs and gives it back by itself.
- With pool.connect() the client is mine until release(), which goes in finally.
- Past max, a request waits in line; connectionTimeoutMillis limits that wait.
- An idle connection that drops emits error on the pool: I need a listener.

## ideia.md

```md
# Connections are borrowed
pool.query: borrows, runs, returns
pool.connect: mine until client.release()
release lives in finally, just once
max: 10 connections by default
connectionTimeoutMillis: 0 = wait forever
pool.on("error", ...): error from an idle connection
```

```notes
7 = "With no listener, an emitted `error` takes the Node process down."
```

```panel
kind = "table"
title = "Two ways to query"
header = ["Way", "Who returns the connection"]
rows = [
  ["`pool.query`", "the pool, when the query ends"],
  ["`pool.connect` + `client.query`", "me, with `client.release()`"],
]
```

## incidente-vazamento.log

{{quiz:c4-incident-7}}

## incidente-fila.log

{{quiz:c4-incident-8}}

# When the transaction block closes {track=kotlin}

- A `Query` runs only inside a transaction: iterated outside a transaction, it fails.
- Rows already read, and objects built from them, can leave the block.
- The block holds its connection from the first statement to the end, slow calls included.
- With a full Hikari pool, a new request waits up to `connectionTimeout` and then fails.

## ideia.md

```md
# When the transaction block closes
`transaction { }` returns the last value of the block, and the connection goes back to the pool.
I turn rows into my own objects **inside** the block, with `map` or `toList()`.
HTTP, e-mail and queues go **outside**: before the block, or after it returns.
A nested `transaction { }` joins the outer one and uses the same connection.
`inTopLevelTransaction { }` takes a **second** connection while the first is still held.
```

```panel
kind = "table"
title = "What can leave the block"
header = ["Value", "Used outside"]
rows = [
  ["`Query` not yet iterated", "fails: no transaction"],
  ["`toList()` of rows", "works"],
  ["my data class", "works"],
]
```

## incidente-lazy.log

{{quiz:c4-incident-9}}

## incidente-pool.log

{{quiz:c4-incident-10}}

# The connection and the late query {track=php}

- Laravel connects at the first query, and PHP-FPM drops the connection when the request ends.
- Each busy FPM worker holds its own connection, slow calls included.
- `Model::preventLazyLoading()` outside production turns a forgotten `with()` into an exception.
- `toArray()` and `toJson()` put in the relations already loaded.

## ideia.md

```md
# The connection and the late query
**FPM** (FastCGI Process Manager) runs one request at a time in each worker.
So the connections in use reach `pm.max_children` times the number of machines.
**PostgreSQL** refuses new ones past `max_connections`.
I keep HTTP and e-mail out of the request, or make them short.
`DB::disconnect()` hands a connection back early, say before a slow call.
A pooler in front of PostgreSQL shares few server connections among many clients.
```

```notes
1 = "With `PDO::ATTR_PERSISTENT`, the connection stays with the worker between requests."
```

## incidente-lazy.log

{{quiz:c4-incident-11}}

## incidente-pool.log

{{quiz:c4-incident-12}}

# Going deeper: the context is a cache

- A bulk update in JPQL goes around the context: @Modifying(clearAutomatically = true), and flushAutomatically if there is a pending change.
- readOnly = true with Hibernate sets flush to MANUAL and keeps no snapshots: no dirty checking, less memory and CPU.
- Exporting millions of entities fills the context: Stream with fetch size and clear() in batches, StatelessSession, or a DTO with JdbcClient.
- In an entity: equals by id with a null check, a hashCode that doesn't depend on the id, instanceof and the getter, because the proxy is a subclass.

## incidente-bulk.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# The context grows and doesn't see what goes around it
- `@Transactional(readOnly = true)` with Hibernate: **MANUAL** flush, read-only session, no snapshots, no dirty checking.
- It saves memory and CPU (Central Processing Unit), and calls `Connection.setReadOnly(true)`, a hint to the driver.
- Every loaded entity stays in the context until the end of the transaction: exporting millions ends in OOM (Out Of Memory), the `OutOfMemoryError`.
- Ways out: Stream with fetch size and `entityManager.clear()` every few thousand; `StatelessSession`, which has no context; or a DTO with JdbcClient, which I prefer for exporting.
```

```notes
5 = "On PostgreSQL, the fetch size only applies with autocommit off, that is, inside a transaction."
```

## IdInHash.java

```java
import java.util.*;

public class IdInHash {
    static class ById {
        Long id;
        @Override public boolean equals(Object o) {
            return o instanceof ById p
                && Objects.equals(id, p.id);
        }
        @Override public int hashCode() {
            return Objects.hash(id);
        }
    }

    static class Safe {
        Long id;
        Long getId() { return id; }
        @Override public boolean equals(Object o) {
            if (this == o) return true;
            return o instanceof Safe s
                && id != null && id.equals(s.getId());
        }
        @Override public int hashCode() {
            return getClass().hashCode();
        }
    }

    public static void main(String[] a) {
        var p = new ById();
        var set = new HashSet<ById>();
        set.add(p);  // id still null
        p.id = 42L;  // persist generated the id
        System.out.println("hash of the id: contains = "
            + set.contains(p));

        var s = new Safe();
        var set2 = new HashSet<Safe>();
        set2.add(s);
        s.id = 42L;
        System.out.println("hash of the class: contains = "
            + set2.contains(s));
    }
}
```

```output
hash of the id: contains = false
hash of the class: contains = true
```

```notes
10 = "Lombok's @Data generates equals and hashCode like this, but with all the fields, including lazy associations."
11 = "The hash changes when the id leaves null: the object stays in the old bucket."
20 = "instanceof, not getClass(): Hibernate's proxy (lazy or getReference) is a generated subclass of the entity."
21 = "Through the getter: on the proxy, the id field stays null until it initializes."
24 = "Looks odd, but it doesn't change on persist. It costs only in huge Sets of the same entity."
```

# Going deeper: the Session is a cache {track=python}

- An ORM update() through the Session also updates the loaded objects; text() SQL goes around it, and I refresh or expire afterwards.
- A select of columns returns rows that are not tracked: nothing to flush and less memory.
- Exporting millions of entities: yield_per builds them in batches instead of all at once; better still, select only the columns.
- In an entity, the default equality is identity. If I write __eq__ and __hash__, I use a business key that never changes, not the id generated at flush.

## incidente-bulk.log

{{quiz:c5-incident-2}}

## ideia.md

```md
# The Session does not see what goes around it
- `session.execute(update(Order)...)` synchronizes the objects already loaded.
- `session.execute(text("update ..."))` does not: the objects keep the old values until **expire** or **refresh**.
- The identity map holds clean objects **weakly**: the list you keep is what holds the memory.
- `.all()` builds every object before the loop; `execution_options(yield_per=1000)` goes 1000 at a time.
- To export, I select **columns** and write each row as it comes.
```

```notes
5 = "yield_per also asks the driver for a streaming cursor, where it has one."
```

## id_in_hash.py

```python
import os

from sqlalchemy import create_engine
from sqlalchemy.orm import (
    DeclarativeBase, Mapped, Session, mapped_column)

class Base(DeclarativeBase):
    pass

class ById(Base):
    __tablename__ = "by_id"
    id: Mapped[int] = mapped_column(primary_key=True)

    def __eq__(self, other):
        return (isinstance(other, ById)
                and self.id == other.id)

    def __hash__(self):
        return hash(self.id)

class ByDefault(Base):  # no __eq__, no __hash__
    __tablename__ = "by_default"
    id: Mapped[int] = mapped_column(primary_key=True)

engine = create_engine(os.environ["DATABASE_URL"])
Base.metadata.create_all(engine)

with Session(engine) as session:
    a, b = ById(), ByDefault()
    set_a, set_b = {a}, {b}  # id is still None
    session.add_all([a, b])
    session.flush()  # the database generates the id
    print(f"hash of the id: id={a.id} "
          f"in the set? {a in set_a}")
    print(f"default hash: id={b.id} "
          f"in the set? {b in set_b}")
```

```output
hash of the id: id=1 in the set? False
default hash: id=1 in the set? True
```

```notes
18 = "The hash depends on the id, which is still None before the flush."
30 = "Each set files the object under the hash it has now."
32 = "The id is assigned here, and the object stays in the old bucket."
```

# Large volumes and stale structs {track=go}

- A set-based UPDATE changes rows, not the structs I already read.
- Saving a whole stale struct writes old values back: I update only what I changed.
- CollectRows holds every row; ForEachRow or Next handle one at a time.
- A pgx.Batch sends many statements in one round trip.

## ideia.md

```md
# Large volumes and stale structs
- A slice of structs is a photo of the moment of the query: later writes do not reach it.
- `UPDATE ... WHERE` handles a million rows without bringing any of them.
- **CollectRows** builds the whole slice: millions of rows can end in **OOM** (Out Of Memory).
- `pgx.ForEachRow` scans each row into the same variables and calls my function.
- A **pgx.Batch** queues statements and sends them together: one round trip.
```

```notes
3 = "The count comes back in the command tag."
```

## stream.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
)

const query = "SELECT g::int FROM generate_series(1, 100000) g"

func main() {
	ctx := context.Background()
	db, err := pgx.Connect(ctx, os.Getenv("DATABASE_URL"))
	check(err)
	defer db.Close(ctx)

	rows, err := db.Query(ctx, query)
	check(err)
	all, err := pgx.CollectRows(rows, pgx.RowTo[int])
	check(err)
	fmt.Println("CollectRows: values held at once:", len(all))

	rows, err = db.Query(ctx, query)
	check(err)
	var v, sum int
	tag, err := pgx.ForEachRow(rows, []any{&v}, func() error {
		sum += v // one row at a time
		return nil
	})
	check(err)
	fmt.Println("ForEachRow: rows seen:", tag.RowsAffected(),
		"| sum:", sum)
}

func check(err error) {
	if err != nil {
		panic(err)
	}
}
```

```output
CollectRows: values held at once: 100000
ForEachRow: rows seen: 100000 | sum: 5000050000
```

```notes
21 = "All 100000 values live in the slice."
29 = "`v` is overwritten on each row."
```

## incidente-bulk.log

{{quiz:c5-incident-3}}

# Large volumes and stale objects {track=js-ts}

- A set-based UPDATE changes rows, not the objects I already read.
- Saving a whole stale object writes old values back: I update only what I changed.
- result.rows holds every row: I read large tables in batches, by the last id.
- Many rows go in one statement, with arrays and unnest.

## ideia.md

```md
# Large volumes and stale objects
An object I read is a photo of that moment: later writes don't reach it.
`UPDATE ... WHERE` handles a million rows without bringing any of them.
`db.query` builds the whole `rows`: millions of them can end in **OOM** (Out Of Memory).
In batches: `WHERE id > $1 ORDER BY id LIMIT 1000`, with the last id read.
`INSERT ... SELECT * FROM unnest($1::int[], $2::text[])` takes one array per column.
```

```notes
3 = "`rowCount` says how many rows changed."
```

## keyset-batches.ts

```typescript
import pg from "pg";

const db = new pg.Client({ connectionString: process.env.DATABASE_URL });
await db.connect();
await db.query(`
CREATE TABLE sale (id int PRIMARY KEY);
INSERT INTO sale SELECT generate_series(1, 100000)`);

const all = await db.query("SELECT id FROM sale");
console.log("all at once: rows in memory:", all.rows.length);

let last = 0;
let queries = 0;
let most = 0;
let sum = 0;
while (true) {
  const { rows } = await db.query<{ id: number }>(
    "SELECT id FROM sale WHERE id > $1 ORDER BY id LIMIT 1000",
    [last]);
  queries++;
  if (rows.length === 0) break;
  most = Math.max(most, rows.length);
  for (const r of rows) sum += r.id; // one batch at a time
  last = rows.at(-1)!.id;
}
console.log(`in batches: ${queries} queries, `
  + `at most ${most} rows, sum ${sum}`);
await db.end();
```

```output
all at once: rows in memory: 100000
in batches: 101 queries, at most 1000 rows, sum 5000050000
```

```notes
9 = "All 100000 objects exist at once."
22 = "Never more than one batch in hand."
```

## incidente-envio.log

{{quiz:c5-incident-4}}

# Going deeper: bulk writes and stale values {track=kotlin}

- `update`, `deleteWhere` and raw SQL change rows, not the objects I already read.
- `toList()` holds every row: I read large tables in batches, by the last id.
- `batchInsert` sends many rows as one JDBC batch.
- A data class with a `var` id gets lost in a `HashSet` when the id changes.

## ideia.md

```md
# Going deeper: bulk writes and stale values
An object I read is a photo of that moment: after a bulk write, I read again.
`exec("...")` runs raw SQL; Exposed refreshes nothing of what I hold.
For millions of rows: `where { id greater last }`, `orderBy(id)`, `limit(1000)`.
`batchInsert` uses **JDBC** (Java Database Connectivity) batches.
A data class builds `equals` and `hashCode` from the constructor properties, `var` ones included.
```

```notes
5 = "Equality by id needs a hash that doesn't change, and two objects without an id are not equal."
```

## id_in_hash.kt

```kotlin
data class ByData(var id: Int? = null, val title: String)

class ById(var id: Int? = null) {
    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        return other is ById && id != null && id == other.id
    }

    override fun hashCode() = javaClass.hashCode()
}

fun main() {
    val ticket = ByData(title = "printer") // no id yet
    val set = hashSetOf(ticket)
    ticket.id = 42 // the insert generated the id
    println("data class: contains = ${ticket in set}")

    val other = ById()
    val set2 = hashSetOf(other)
    other.id = 42
    println("hash of the class: contains = ${other in set2}")
}
```

```output
data class: contains = false
hash of the class: contains = true
```

```notes
1 = "The id is a constructor property, so it is part of the hash."
9 = "Looks odd, but it doesn't change when the id arrives."
```

## incidente-bulk.log

{{quiz:c5-incident-5}}

# Going deeper: writing and reading in bulk {track=php}

- A mass `update()` on a query goes straight to the table, without building models.
- `all()` and `get()` build every model before returning; `lazyById()` reads in batches.
- `chunk()` pages by offset, `chunkById()` continues after the last id seen.
- A query's whole result reaches the driver before PHP reads the first row.

## incidente-bulk.log

{{quiz:c5-incident-6}}

## ideia.md

```md
# Models in bulk
`Product::query()->where(...)->update([...])` is one `UPDATE`: no model is read for it.
`lazyById()` and `chunkById()` ask for the next batch after the last id seen.
`cursor()` sends a single query and builds one model at a time.
A filter such as `where('done', false)` goes with any of them.
A model is an object: a new read of the same row gives another one.
As a key of `SplObjectStorage`, what counts is the object, not the row.
```

## model_identity.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Illuminate\Database\Capsule\Manager;
use Illuminate\Database\Eloquent\Model;

/** @property int $id */
final class Tag extends Model
{
    public $timestamps = false;
    protected $guarded = [];
}

$capsule = new Manager();
$capsule->addConnection(
    ['driver' => 'sqlite', 'database' => ':memory:']);
$capsule->setAsGlobal();
$capsule->bootEloquent();
$capsule->getConnection()->unprepared(
    'create table tags (id integer primary key, name text)');

$php = new Tag(['name' => 'php']);
$sql = new Tag(['name' => 'sql']);
echo "unsaved, is(): ", var_export($php->is($sql), true), "\n";

/** @var SplObjectStorage<Tag, string> $seen */
$seen = new SplObjectStorage();
$seen[$php] = 'first';
$php->save();
$sql->save();

echo "after save, same object found: ",
    var_export(isset($seen[$php]), true), "\n";
$loaded = Tag::query()->findOrFail($php->id);
echo "reloaded, same object found: ",
    var_export(isset($seen[$loaded]), true), "\n";
echo "reloaded, is(): ", var_export($loaded->is($php), true), "\n";
```

```output
unsaved, is(): true
after save, same object found: true
reloaded, same object found: false
reloaded, is(): true
```

```notes
27 = "Neither has an id yet, so `is()` says they are the same."
37 = "A new object for the same row: the storage does not know it."
```
