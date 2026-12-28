+++
title = "SQL and the relational model"
npc = "Card Indexer Rosalva"
hello = [
  "Mind the drawer, it squeaks. Every card in this card file has a stamped number, and none repeats.",
  "Want the customer of an order? Follow the number to the other card file. Just don't trust NULL.",
]
after = "A filter on the right-hand side goes in the ON. In the WHERE, rows with no match vanish without a sound."

[techniques.filter-in-on]
name = "Filter in the ON of a LEFT JOIN"
desc = "A condition on the right table goes in the ON; in the WHERE, the rows with no match vanish and the left join becomes an inner."

[techniques.not-exists]
name = "NOT EXISTS in the anti-join"
desc = "To find who has no match, use NOT EXISTS: one NULL in the subquery empties the NOT IN with no error at all."

[techniques.count-column]
name = "count(column) and coalesce"
desc = "In a LEFT JOIN, count(o.id) counts only the matches (0 for who has none) and coalesce(sum(...), 0) turns the NULL into zero."
+++

# Join returns pairs, and NULL doesn't match

- Tables are linked by value: the PK identifies the row and the FK holds the other table's PK. In JPA, @ManyToOne is just the customer_id column.
- NULL is unknown: NULL = NULL is not true, and WHERE and ON only let through what is true.
- Each row of the join is a pair: INNER brings only the pairs, LEFT also the leftovers from the left with NULL, FULL the leftovers from both sides.
- For who has no match, I use NOT EXISTS: a single NULL in the subquery makes NOT IN return zero rows, with no error.

## ideia.md

```md
# Join returns pairs, and NULL doesn't match
- In **SQL** (Structured Query Language), tables are linked by value, not by pointer.
- The **PK** (Primary Key) identifies each row.
- The **FK** (Foreign Key) holds the PK of another table, and the database guarantees it exists.
- **NULL** is unknown: `NULL = NULL` is not true. WHERE and ON only let the true through.
- **INNER** brings only the pairs. **LEFT** also brings the leftovers from the left; **FULL**, those from both sides.
- Each row of the result is **a pair**, not a customer.
```

```notes
4 = "In JPA (Jakarta Persistence API), `@ManyToOne(optional = false)` becomes `customer_id not null references customers(id)`."
5 = "`x NOT IN (1, NULL)` is `x <> 1 AND x <> NULL`: the last is unknown, and the row never passes. `NOT EXISTS` only asks whether a match exists."
```

```panel
kind = "table"
title = "The chapter's data"
caption = "Ana has 2 orders, Bruno 1, Carla none. Order 13 is a guest's."
header = ["customers", "orders (id → customer_id)"]
rows = [
  ["1 Ana", "10 → 1"],
  ["2 Bruno", "11 → 1"],
  ["3 Carla", "12 → 2"],
  ["", "13 → NULL"],
]
```

## HandJoin.java

```java
import java.util.*;

public class HandJoin {
    record Customer(int id, String name) {}
    record Order(int id, Integer customerId) {}
    static final List<Customer> CUSTOMERS = List.of(
        new Customer(1, "Ana"),
        new Customer(2, "Bruno"),
        new Customer(3, "Carla"));
    static final List<Order> ORDERS = List.of(
        new Order(10, 1), new Order(11, 1),
        new Order(12, 2), new Order(13, null));

    static List<String> nestedLoop(String type) {
        var output = new ArrayList<String>();
        var matchedIds = new HashSet<Integer>();
        for (Customer c : CUSTOMERS) {
            boolean found = false;
            for (Order o : ORDERS) {
                if (o.customerId() != null
                        && o.customerId() == c.id()) {
                    output.add(c.name() + " | " + o.id());
                    found = true;
                    matchedIds.add(o.id());
                }
            }
            if (!found && !type.equals("INNER"))
                output.add(c.name() + " | NULL");
        }
        if (type.equals("FULL"))
            for (Order o : ORDERS)
                if (!matchedIds.contains(o.id()))
                    output.add("NULL | " + o.id());
        return output;
    }

    public static void main(String[] args) {
        for (var t : List.of("INNER", "LEFT", "FULL")) {
            var r = nestedLoop(t);
            System.out.println(t + ": " + r.size()
                + " rows");
            r.forEach(l -> System.out.println("  " + l));
        }
    }
}
```

```output
INNER: 3 rows
  Ana | 10
  Ana | 11
  Bruno | 12
LEFT: 4 rows
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
FULL: 5 rows
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
  NULL | 13
```

```notes
20 = "NULL equals nothing, not even another NULL: order 13 never matches."
27 = "The leftover enters once, with NULL on the other side."
```

```python name=hand_join.py
from typing import NamedTuple

class Customer(NamedTuple):
    id: int
    name: str

class Order(NamedTuple):
    id: int
    customer_id: int | None

CUSTOMERS = [Customer(1, "Ana"), Customer(2, "Bruno"),
             Customer(3, "Carla")]
ORDERS = [Order(10, 1), Order(11, 1),
          Order(12, 2), Order(13, None)]

def equals(a, b):
    if a is None or b is None:
        return None  # unknown, as in SQL
    return a == b

def nested_loop(kind):
    output, matched = [], set()
    for c in CUSTOMERS:
        found = False
        for o in ORDERS:
            if equals(o.customer_id, c.id):
                output.append(f"{c.name} | {o.id}")
                matched.add(o.id)
                found = True
        if not found and kind != "INNER":
            output.append(f"{c.name} | NULL")
    if kind == "FULL":
        output += [f"NULL | {o.id}" for o in ORDERS
                   if o.id not in matched]
    return output

for kind in ("INNER", "LEFT", "FULL"):
    rows = nested_loop(kind)
    print(f"{kind}: {len(rows)} rows")
    for row in rows:
        print(f"  {row}")
```

```output
INNER: 3 rows
  Ana | 10
  Ana | 11
  Bruno | 12
LEFT: 4 rows
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
FULL: 5 rows
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
  NULL | 13
```

```notes
22 = "In Python, `None == None` is `True`; in SQL, `NULL = NULL` is unknown. The function has to say so."
```

```go name=hand_join.go
package main

import "fmt"

type Customer struct {
	ID   int
	Name string
}

type Order struct {
	ID         int
	CustomerID *int // nil is the NULL
}

var customers = []Customer{{1, "Ana"}, {2, "Bruno"}, {3, "Carla"}}

func ref(id int) *int { return &id }

var orders = []Order{
	{10, ref(1)}, {11, ref(1)},
	{12, ref(2)}, {13, nil},
}

func nestedLoop(kind string) []string {
	var output []string
	matchedIDs := map[int]bool{}
	for _, c := range customers {
		found := false
		for _, o := range orders {
			if o.CustomerID != nil && *o.CustomerID == c.ID {
				output = append(output, fmt.Sprintf("%s | %d", c.Name, o.ID))
				found = true
				matchedIDs[o.ID] = true
			}
		}
		if !found && kind != "INNER" {
			output = append(output, c.Name+" | NULL")
		}
	}
	if kind == "FULL" {
		for _, o := range orders {
			if !matchedIDs[o.ID] {
				output = append(output, fmt.Sprintf("NULL | %d", o.ID))
			}
		}
	}
	return output
}

func main() {
	for _, kind := range []string{"INNER", "LEFT", "FULL"} {
		rows := nestedLoop(kind)
		fmt.Printf("%s: %d rows\n", kind, len(rows))
		for _, row := range rows {
			fmt.Println("  " + row)
		}
	}
}
```

```output
INNER: 3 rows
  Ana | 10
  Ana | 11
  Bruno | 12
LEFT: 4 rows
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
FULL: 5 rows
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
  NULL | 13
```

```notes
30 = "NULL equals nothing, not even another NULL: order 13 never matches."
36 = "The leftover enters once, with NULL on the other side."
```

```typescript name=hand-join.ts
type Customer = { id: number; name: string };
type Order = { id: number; customerId: number | null };

const CUSTOMERS: Customer[] = [
  { id: 1, name: "Ana" },
  { id: 2, name: "Bruno" },
  { id: 3, name: "Carla" },
];
const ORDERS: Order[] = [
  { id: 10, customerId: 1 },
  { id: 11, customerId: 1 },
  { id: 12, customerId: 2 },
  { id: 13, customerId: null },
];

function nestedLoop(type: string): string[] {
  const output: string[] = [];
  const matchedIds = new Set<number>();
  for (const c of CUSTOMERS) {
    let found = false;
    for (const p of ORDERS) {
      if (p.customerId === c.id) {
        output.push(`${c.name} | ${p.id}`);
        found = true;
        matchedIds.add(p.id);
      }
    }
    if (!found && type !== "INNER")
      output.push(`${c.name} | NULL`);
  }
  if (type === "FULL")
    for (const p of ORDERS)
      if (!matchedIds.has(p.id))
        output.push(`NULL | ${p.id}`);
  return output;
}

for (const t of ["INNER", "LEFT", "FULL"]) {
  const r = nestedLoop(t);
  console.log(`${t}: ${r.length} rows`);
  for (const l of r) console.log(`  ${l}`);
}
```

```output
INNER: 3 rows
  Ana | 10
  Ana | 11
  Bruno | 12
LEFT: 4 rows
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
FULL: 5 rows
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
  NULL | 13
```

```notes
22 = "`null` matches no id, so order 13 never pairs. Careful: in JS `null === null` is `true`; in SQL it isn't."
28 = "The leftover enters once, with NULL on the other side."
```

```kotlin name=hand_join.kt
data class Customer(val id: Int, val name: String)
data class Order(val id: Int, val customerId: Int?)

val customers = listOf(
    Customer(1, "Ana"), Customer(2, "Bruno"),
    Customer(3, "Carla"))
val orders = listOf(
    Order(10, 1), Order(11, 1),
    Order(12, 2), Order(13, null))

fun nestedLoop(type: String): List<String> {
    val matched = mutableSetOf<Int>()
    val rows = customers.flatMap { c ->
        val mine = orders.filter { it.customerId == c.id }
        matched += mine.map { it.id }
        when {
            mine.isNotEmpty() ->
                mine.map { "${c.name} | ${it.id}" }
            type == "INNER" -> emptyList()
            else -> listOf("${c.name} | NULL")
        }
    }
    if (type != "FULL") return rows
    return rows + orders.filter { it.id !in matched }
        .map { "NULL | ${it.id}" }
}

fun main() {
    for (type in listOf("INNER", "LEFT", "FULL")) {
        val rows = nestedLoop(type)
        println("$type: ${rows.size} rows")
        rows.forEach { println("  $it") }
    }
}
```

```output
INNER: 3 rows
  Ana | 10
  Ana | 11
  Bruno | 12
LEFT: 4 rows
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
FULL: 5 rows
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
  NULL | 13
```

```notes
14 = "In Kotlin, `null == null` is `true`; here `c.id` is never null, so order 13 never matches."
20 = "The leftover enters once, with NULL on the other side."
```

```php name=hand_join.php
<?php

declare(strict_types=1);

final readonly class Customer
{
    public function __construct(
        public int $id, public string $name) {}
}

final readonly class Order
{
    public function __construct(
        public int $id, public ?int $customerId) {}
}

/** @return list<string> */
function nestedLoop(string $kind): array
{
    $customers = [new Customer(1, "Ana"),
        new Customer(2, "Bruno"), new Customer(3, "Carla")];
    $orders = [new Order(10, 1), new Order(11, 1),
        new Order(12, 2), new Order(13, null)];
    $output = [];
    $matched = [];
    foreach ($customers as $c) {
        $found = false;
        foreach ($orders as $o) {
            if ($o->customerId === $c->id) {
                $output[] = "{$c->name} | {$o->id}";
                $matched[$o->id] = true;
                $found = true;
            }
        }
        if (!$found && $kind !== "INNER") {
            $output[] = "{$c->name} | NULL";
        }
    }
    if ($kind === "FULL") {
        foreach ($orders as $o) {
            if (!isset($matched[$o->id])) {
                $output[] = "NULL | {$o->id}";
            }
        }
    }
    return $output;
}

foreach (["INNER", "LEFT", "FULL"] as $kind) {
    $rows = nestedLoop($kind);
    echo $kind, ": ", count($rows), " rows\n";
    foreach ($rows as $row) {
        echo "  ", $row, "\n";
    }
}
```

```output
INNER: 3 rows
  Ana | 10
  Ana | 11
  Bruno | 12
LEFT: 4 rows
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
FULL: 5 rows
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
  NULL | 13
```

```notes
29 = "`===` compares type and value: a null customer matches no id, while `null == 0` would be `true`. In SQL, `o.customer_id = c.id` never matches a NULL."
```

```panel
kind = "table"
title = "Who shows up"
caption = "RIGHT is the mirror of LEFT: the database runs it by swapping the sides."
header = ["Join", "Who shows up", "Rows"]
rows = [
  ["INNER", "only the pairs", "3"],
  ["LEFT", "pairs + Carla", "4"],
  ["FULL", "pairs + Carla + order 13", "5"],
]
```

# ON, WHERE and the order SQL follows

- Logical order: FROM and ON, WHERE, GROUP BY, HAVING, SELECT, ORDER BY. The SELECT alias doesn't exist in the WHERE, but exists in the ORDER BY.
- The ON decides who matches and the WHERE filters afterwards: a filter on the right of a LEFT goes in the ON, or the left becomes an inner.
- count(*) counts the LEFT's leftover as 1; count(o.id) ignores NULL and gives 0.
- sum of no rows is NULL, not 0: I use coalesce(sum(...), 0) before the value reaches a BigDecimal.

## ideia.md

```md
# The order SQL follows
- The **logical** order is not the writing order (see beside).
- The alias is born in the SELECT: it doesn't exist in the WHERE, it exists in the ORDER BY.
- The **ON** decides who matches. The **WHERE** filters afterwards, and `NULL > 50` is unknown.
- Aggregates ignore NULL: `sum` with no value gives NULL; `coalesce(x, 0)` turns it into 0. Only `count(*)` counts the row.
```

```panel
kind = "table"
title = "Logical order"
header = ["Order", "Clause", "Consequence"]
rows = [
  ["1", "FROM / JOIN ... ON", "the ON decides who matches"],
  ["2", "WHERE", "no aliases or aggregations"],
  ["3", "GROUP BY", "afterwards, only grouped or aggregated columns"],
  ["4", "HAVING", "filters by sum, count"],
  ["5", "SELECT", "aliases are born here"],
  ["6", "ORDER BY / LIMIT", "uses aliases; without it, order is not guaranteed"],
]
```

## CardJoin.java

```java
import java.util.*;
import java.util.function.Predicate;

public class CardJoin {
    record Order(int id, Integer cust, int amount) {}
    record Row(String name, Order o) {
        public String toString() {
            return name + " | "
                + (o == null ? "NULL" : o.id());
        }
    }
    static final Map<Integer, String> CUST = new TreeMap<>(
        Map.of(1, "Ana", 2, "Bruno", 3, "Carla"));
    static final List<Order> ORDERS = List.of(
        new Order(10, 1, 120), new Order(11, 1, 35),
        new Order(12, 2, 80), new Order(13, null, 42));

    static List<Row> leftJoin(Predicate<Order> on) {
        var r = new ArrayList<Row>();
        CUST.forEach((id, name) -> {
            int before = r.size();
            for (Order o : ORDERS) // NULL never matches
                if (id.equals(o.cust()) && on.test(o))
                    r.add(new Row(name, o));
            if (r.size() == before) // leftover with NULL
                r.add(new Row(name, null));
        });
        return r;
    }

    public static void main(String[] args) {
        System.out.println("ON amount > 50:\n  "
            + leftJoin(o -> o.amount() > 50));
        // WHERE runs later: NULL > 50 is unknown
        System.out.println("WHERE amount > 50:\n  "
            + leftJoin(o -> true).stream().filter(l ->
                l.o() != null && l.o().amount() > 50)
                .toList());
    }
}
```

```output
ON amount > 50:
  [Ana | 10, Bruno | 12, Carla | NULL]
WHERE amount > 50:
  [Ana | 10, Bruno | 12]
```

```notes
37 = "The WHERE runs after the join: for Carla, `NULL > 50` is unknown and the row drops."
```

```python name=card_join.py
from typing import NamedTuple

class Order(NamedTuple):
    id: int
    cust: int | None
    amount: int

CUST = {1: "Ana", 2: "Bruno", 3: "Carla"}
ORDERS = [Order(10, 1, 120), Order(11, 1, 35),
          Order(12, 2, 80), Order(13, None, 42)]

def left_join(on):
    for cid, name in CUST.items():
        found = [o for o in ORDERS
                 if o.cust == cid and on(o)]
        for o in found or [None]:  # leftover: None
            yield name, o

def show(rows):
    return ", ".join(
        f"{name} | {o.id if o else 'NULL'}"
        for name, o in rows)

on_rows = left_join(lambda o: o.amount > 50)
print(f"ON amount > 50:\n  {show(on_rows)}")

# WHERE runs later: NULL > 50 is unknown
where_rows = ((name, o)
              for name, o in left_join(lambda o: True)
              if o is not None and o.amount > 50)
print(f"WHERE amount > 50:\n  {show(where_rows)}")
```

```output
ON amount > 50:
  Ana | 10, Bruno | 12, Carla | NULL
WHERE amount > 50:
  Ana | 10, Bruno | 12
```

```notes
30 = "The WHERE runs after the join. For Carla, `o` is `None`: in Python the filter has to test it before reading `o.amount`."
```

```go name=card_join.go
package main

import (
	"fmt"
	"slices"
	"strings"
)

type Order struct {
	ID, Amount int
	Customer   *int
}

type Row struct {
	Name  string
	Order *Order // nil is the NULL side
}

func (r Row) String() string {
	if r.Order == nil {
		return r.Name + " | NULL"
	}
	return fmt.Sprintf("%s | %d", r.Name, r.Order.ID)
}

var names = []string{"Ana", "Bruno", "Carla"} // ids 1, 2, 3

func ref(id int) *int { return &id }

var orders = []Order{
	{10, 120, ref(1)}, {11, 35, ref(1)},
	{12, 80, ref(2)}, {13, 42, nil},
}

func leftJoin(on func(Order) bool) []Row {
	var result []Row
	for i, name := range names {
		before := len(result)
		for _, o := range orders { // NULL never matches
			if o.Customer != nil && *o.Customer == i+1 && on(o) {
				result = append(result, Row{name, &o})
			}
		}
		if len(result) == before { // leftover with NULL
			result = append(result, Row{name, nil})
		}
	}
	return result
}

func show(rows []Row) string {
	parts := make([]string, len(rows))
	for i, r := range rows {
		parts[i] = r.String()
	}
	return "[" + strings.Join(parts, ", ") + "]"
}

func main() {
	fmt.Println("ON amount > 50:\n  " +
		show(leftJoin(func(o Order) bool { return o.Amount > 50 })))
	// WHERE runs later: NULL > 50 is unknown
	all := leftJoin(func(Order) bool { return true })
	kept := slices.DeleteFunc(all, func(r Row) bool {
		return r.Order == nil || r.Order.Amount <= 50
	})
	fmt.Println("WHERE amount > 50:\n  " + show(kept))
}
```

```output
ON amount > 50:
  [Ana | 10, Bruno | 12, Carla | NULL]
WHERE amount > 50:
  [Ana | 10, Bruno | 12]
```

```notes
65 = "The WHERE runs after the join: for Carla, `NULL > 50` is unknown and the row drops."
```

```typescript name=card-join.ts
type Order = { id: number; cli: number | null; amount: number };
type Row = { name: string; p: Order | null };

const CLI = new Map([[1, "Ana"], [2, "Bruno"], [3, "Carla"]]);
const ORDERS: Order[] = [
  { id: 10, cli: 1, amount: 120 },
  { id: 11, cli: 1, amount: 35 },
  { id: 12, cli: 2, amount: 80 },
  { id: 13, cli: null, amount: 42 },
];

function leftJoin(on: (p: Order) => boolean): Row[] {
  const r: Row[] = [];
  for (const [id, name] of CLI) {
    const before = r.length;
    for (const p of ORDERS) // NULL never matches
      if (p.cli === id && on(p)) r.push({ name, p });
    if (r.length === before) // leftover with NULL
      r.push({ name, p: null });
  }
  return r;
}

const show = (rows: Row[]): string =>
  "[" + rows
    .map((l) => `${l.name} | ${l.p?.id ?? "NULL"}`)
    .join(", ") + "]";

console.log("ON amount > 50:");
console.log(`  ${show(leftJoin((p) => p.amount > 50))}`);
// WHERE runs later: NULL > 50 is unknown
const later = leftJoin(() => true).filter(
  (l) => l.p !== null && l.p.amount > 50,
);
console.log("WHERE amount > 50:");
console.log(`  ${show(later)}`);
```

```output
ON amount > 50:
  [Ana | 10, Bruno | 12, Carla | NULL]
WHERE amount > 50:
  [Ana | 10, Bruno | 12]
```

```notes
33 = "The WHERE runs after the join: Carla has no order, `NULL > 50` is unknown and the row drops."
```

```kotlin name=card_join.kt
data class Order(val id: Int, val customer: Int?, val amount: Int)

data class Row(val name: String, val order: Order?) {
    override fun toString() = "$name | ${order?.id ?: "NULL"}"
}

val customers = mapOf(1 to "Ana", 2 to "Bruno", 3 to "Carla")
val orders = listOf(
    Order(10, 1, 120), Order(11, 1, 35),
    Order(12, 2, 80), Order(13, null, 42))

fun leftJoin(on: (Order) -> Boolean): List<Row> =
    customers.flatMap { (id, name) ->
        orders.filter { it.customer == id && on(it) }
            .map { Row(name, it) }
            .ifEmpty { listOf(Row(name, null)) }
    }

fun main() {
    println("ON amount > 50:\n  ${leftJoin { it.amount > 50 }}")
    // WHERE runs later: NULL > 50 is unknown
    val later = leftJoin { true }.filter { row ->
        row.order?.let { it.amount > 50 } == true
    }
    println("WHERE amount > 50:\n  $later")
}
```

```output
ON amount > 50:
  [Ana | 10, Bruno | 12, Carla | NULL]
WHERE amount > 50:
  [Ana | 10, Bruno | 12]
```

```notes
16 = "`ON` filters before this: no matching order still gives a row."
23 = "Carla's `order` is null: `null == true` is false."
```

```php name=card_join.php
<?php

declare(strict_types=1);

final readonly class Order
{
    public function __construct(public int $id,
        public ?int $customer, public int $amount) {}
}

final readonly class Row
{
    public function __construct(
        public string $name, public ?Order $order) {}
}

/**
 * @param Closure(Order): bool $on
 * @return list<Row>
 */
function leftJoin(Closure $on): array
{
    $customers = [1 => "Ana", 2 => "Bruno", 3 => "Carla"];
    $orders = [new Order(10, 1, 120), new Order(11, 1, 35),
        new Order(12, 2, 80), new Order(13, null, 42)];
    $rows = [];
    foreach ($customers as $id => $name) {
        $mine = array_filter($orders, // null never matches
            fn (Order $o) => $o->customer === $id && $on($o));
        foreach ($mine ?: [null] as $o) { // leftover: null
            $rows[] = new Row($name, $o);
        }
    }
    return $rows;
}

/** @param array<Row> $rows */
function show(array $rows): string
{
    $parts = array_map(fn (Row $r) =>
        "{$r->name} | " . ($r->order->id ?? "NULL"), $rows);
    return "[" . implode(", ", $parts) . "]";
}

$on = leftJoin(fn (Order $o) => $o->amount > 50);
echo "ON amount > 50:\n  ", show($on), "\n";
// WHERE runs later, over the joined rows
$where = array_filter(leftJoin(fn (Order $o) => true),
    fn (Row $r) => $r->order !== null
        && $r->order->amount > 50);
echo "WHERE amount > 50:\n  ", show($where), "\n";
```

```output
ON amount > 50:
  [Ana | 10, Bruno | 12, Carla | NULL]
WHERE amount > 50:
  [Ana | 10, Bruno | 12]
```

```notes
49 = "WHERE runs after the join: Carla drops. For Carla there is no order: test it before reading `->amount`."
```

## armadilha.sql

{{quiz:c2-trap-1}}

## incidente-total.log

{{quiz:c2-incident-1}}

# Normalize: each fact in one place

- Normalizing is storing each fact once, following the functional dependency: what determines what.
- 1NF: one value per cell. 2NF: nothing depends on just a piece of the composite key. 3NF: a non-key column doesn't depend on another.
- Without it: anomalies, an update that forgets a copy, a delete that takes another fact along, an impossible insert.
- I denormalize on purpose, for a measured read or for history. price_paid on the item is not a copy: it is the fact of the sale.

## ideia.md

```md
# Each fact in one place
- **Functional dependency**: A determines B. The sku determines the product name, not the price of a past sale.
- **1NF** (First Normal Form): one value per cell, no lists.
- **2NF**: in a composite key, nothing depends on just a piece of it.
- **3NF**: a non-key column doesn't depend on another non-key one. A UNIQUE column is also a key (**candidate key**).
- Otherwise: update, delete and insert **anomalies**.
- **Denormalizing** copies a fact on purpose: only for a measured read gain, with someone syncing the copies.
```

```panel
kind = "table"
title = "One violation per form"
caption = "In 3NF, the city lives in customers and the order keeps only customer_id."
header = ["Form", "Violation", "Anomaly"]
rows = [
  ["1NF", "`items = \"Mug x3; Cap x1\"` in the order", "\"how many mugs sold?\" requires splitting text"],
  ["2NF", "`product_name` in the item, key `(order_id, sku)`", "renaming needs one update per item; a product with no sale has nowhere to go"],
  ["3NF", "`city` in the order: depends on the customer", "Ana moves and a forgotten row gives two cities; deleting Bruno's order deletes his city"],
]
```

## incidente-preco.txt

{{quiz:c3-incident-1}}

# How the database executes: plan and algorithms

- SQL says what; the planner chooses how from the statistics, and EXPLAIN shows the plan.
- Nested loop with an index wins when one side is small; hash join, many rows by equality; merge join, sorted inputs.
- Neither PostgreSQL nor Hibernate indexes the FK: every queried FK, or one with DELETE on the parent, gets an index in a migration.
- Seq Scan with Filter on the FK: the database read the whole table to find a few rows.

## ideia.md

```md
# How the database executes
- SQL is **declarative**: it says what, not how.
- The **planner** chooses the cheapest plan from the tables' **statistics**.
- The logical order from ch. 2 defines the result, not the work.
- Three join algorithms: **nested loop**, **hash join** and **merge join**.
- **EXPLAIN** shows the chosen plan.
```

```notes
3 = "Old statistics, bad plan: ANALYZE updates them."
```

```panel
kind = "table"
title = "The three algorithms"
header = ["Algorithm", "Wins when", "In EXPLAIN"]
rows = [
  ["Nested loop", "one small side, index on the other", "`Nested Loop`"],
  ["Hash join", "many rows by equality: hash the smaller, probe with the larger", "`Hash Join`"],
  ["Merge join", "inputs already sorted by the key", "`Merge Join`"],
]
```

## JoinCost.java

```java
import java.util.*;

public class JoinCost {
    public static void main(String[] args) {
        int nCust = 1_000, nOrd = 20_000;
        int[] custOfOrder = new int[nOrd];
        for (int i = 0; i < nOrd; i++)
            custOfOrder[i] = 1 + (i % nCust);

        // nested loop without index: each customer
        // walks all the orders
        long comparisons = 0, pairs = 0;
        for (int c = 1; c <= nCust; c++)
            for (int i = 0; i < nOrd; i++) {
                comparisons++;
                if (custOfOrder[i] == c) pairs++;
            }

        // hash join: build with the smaller,
        // probe with the larger
        var hash = new HashSet<Integer>();
        long ops = 0, hashPairs = 0;
        for (int c = 1; c <= nCust; c++) {
            hash.add(c);
            ops++;
        }
        for (int i = 0; i < nOrd; i++) {
            ops++;
            if (hash.contains(custOfOrder[i]))
                hashPairs++;
        }

        var us = Locale.US;
        System.out.printf(us, "Nested loop: %,d"
            + " comparisons, %,d pairs%n",
            comparisons, pairs);
        System.out.printf(us, "Hash join: %,d"
            + " operations, %,d pairs%n",
            ops, hashPairs);
    }
}
```

```output
Nested loop: 20,000,000 comparisons, 20,000 pairs
Hash join: 21,000 operations, 20,000 pairs
```

```notes
10 = "With an index on the inner side, the nested loop doesn't scan: it descends straight in. That's why it wins for 1 customer."
```

```python name=join_cost.py
N_CUST, N_ORD = 1_000, 20_000
cust_of_order = [1 + i % N_CUST for i in range(N_ORD)]

# nested loop without index: each customer
# walks all the orders
comparisons = pairs = 0
for c in range(1, N_CUST + 1):
    for cust in cust_of_order:
        comparisons += 1
        if cust == c:
            pairs += 1

# hash join: build with the smaller,
# probe with the larger
table, ops, hash_pairs = set(), 0, 0
for c in range(1, N_CUST + 1):
    table.add(c)
    ops += 1
for cust in cust_of_order:
    ops += 1
    if cust in table:
        hash_pairs += 1

print(f"Nested loop: {comparisons:,} comparisons,"
      f" {pairs:,} pairs")
print(f"Hash join: {ops:,} operations,"
      f" {hash_pairs:,} pairs")
```

```output
Nested loop: 20,000,000 comparisons, 20,000 pairs
Hash join: 21,000 operations, 20,000 pairs
```

```notes
8 = "With an index on the inner side, the nested loop doesn't scan: it descends straight in. That's why it wins for 1 customer."
```

```go name=join_cost.go
package main

import "fmt"

// thousands writes n with a separator every 3 digits.
func thousands(n int) string {
	s := fmt.Sprint(n)
	for i := len(s) - 3; i > 0; i -= 3 {
		s = s[:i] + "," + s[i:]
	}
	return s
}

func main() {
	nCustomers, nOrders := 1_000, 20_000
	customerOfOrder := make([]int, nOrders)
	for i := range customerOfOrder {
		customerOfOrder[i] = 1 + i%nCustomers
	}

	// nested loop without index: each customer
	// walks all the orders
	comparisons, pairs := 0, 0
	for c := 1; c <= nCustomers; c++ {
		for _, owner := range customerOfOrder {
			comparisons++
			if owner == c {
				pairs++
			}
		}
	}

	// hash join: build with the smaller,
	// probe with the larger
	hash := map[int]bool{}
	ops, hashPairs := 0, 0
	for c := 1; c <= nCustomers; c++ {
		hash[c] = true
		ops++
	}
	for _, owner := range customerOfOrder {
		ops++
		if hash[owner] {
			hashPairs++
		}
	}

	fmt.Printf("Nested loop: %s comparisons, %s pairs\n",
		thousands(comparisons), thousands(pairs))
	fmt.Printf("Hash join: %s operations, %s pairs\n",
		thousands(ops), thousands(hashPairs))
}
```

```output
Nested loop: 20,000,000 comparisons, 20,000 pairs
Hash join: 21,000 operations, 20,000 pairs
```

```notes
21 = "With an index on the inner side, the nested loop doesn't scan: it descends straight in. That's why it wins for 1 customer."
```

```typescript name=join-cost.ts
const nCust = 1_000;
const nOrd = 20_000;
const custOfOrder = Array.from(
  { length: nOrd },
  (_, i) => 1 + (i % nCust),
);

// nested loop without index: each customer
// walks all the orders
let comparisons = 0;
let pairs = 0;
for (let c = 1; c <= nCust; c++)
  for (const owner of custOfOrder) {
    comparisons++;
    if (owner === c) pairs++;
  }

// hash join: build with the smaller,
// probe with the larger
const hash = new Set<number>();
let ops = 0;
let hashPairs = 0;
for (let c = 1; c <= nCust; c++) {
  hash.add(c);
  ops++;
}
for (const owner of custOfOrder) {
  ops++;
  if (hash.has(owner)) hashPairs++;
}

const n = (v: number) => v.toLocaleString("en-US");
console.log(`Nested loop: ${n(comparisons)}`
  + ` comparisons, ${n(pairs)} pairs`);
console.log(`Hash join: ${n(ops)}`
  + ` operations, ${n(hashPairs)} pairs`);
```

```output
Nested loop: 20,000,000 comparisons, 20,000 pairs
Hash join: 21,000 operations, 20,000 pairs
```

```notes
12 = "With an index on the inner side, the nested loop doesn't scan: it descends straight in. That's why it wins for 1 customer."
```

```kotlin name=join_cost.kt
import java.util.Locale

fun main() {
    val customers = 1_000
    val orders = 20_000
    val customerOfOrder = IntArray(orders) { 1 + it % customers }

    // nested loop without index: each customer
    // walks all the orders
    var comparisons = 0L
    var pairs = 0L
    for (c in 1..customers) {
        for (owner in customerOfOrder) {
            comparisons++
            if (owner == c) pairs++
        }
    }

    // hash join: build with the smaller,
    // probe with the larger
    val hash = HashSet<Int>()
    var ops = 0L
    var hashPairs = 0L
    for (c in 1..customers) {
        hash.add(c)
        ops++
    }
    for (owner in customerOfOrder) {
        ops++
        if (owner in hash) hashPairs++
    }

    val us = Locale.US
    println("Nested loop: %,d comparisons, %,d pairs"
        .format(us, comparisons, pairs))
    println("Hash join: %,d operations, %,d pairs"
        .format(us, ops, hashPairs))
}
```

```output
Nested loop: 20,000,000 comparisons, 20,000 pairs
Hash join: 21,000 operations, 20,000 pairs
```

```notes
14 = "With an index on the inner side, the nested loop doesn't scan: it descends straight in. That's why it wins for 1 customer."
```

```php name=join_cost.php
<?php

declare(strict_types=1);

$customers = 1_000;
$orders = 20_000;
$customerOfOrder = [];
for ($i = 0; $i < $orders; $i++) {
    $customerOfOrder[] = 1 + $i % $customers;
}

// nested loop without index: each customer
// walks all the orders
$comparisons = 0;
$pairs = 0;
for ($c = 1; $c <= $customers; $c++) {
    foreach ($customerOfOrder as $customer) {
        $comparisons++;
        if ($customer === $c) {
            $pairs++;
        }
    }
}

// hash join: build with the smaller,
// probe with the larger
$hash = [];
$operations = 0;
$hashPairs = 0;
for ($c = 1; $c <= $customers; $c++) {
    $hash[$c] = true;
    $operations++;
}
foreach ($customerOfOrder as $customer) {
    $operations++;
    if (isset($hash[$customer])) {
        $hashPairs++;
    }
}

echo "Nested loop: ", number_format($comparisons),
    " comparisons, ", number_format($pairs), " pairs\n";
echo "Hash join: ", number_format($operations),
    " operations, ", number_format($hashPairs), " pairs\n";
```

```output
Nested loop: 20,000,000 comparisons, 20,000 pairs
Hash join: 21,000 operations, 20,000 pairs
```

```notes
36 = "`isset()` on an array key is a hash lookup: one operation, however many customers there are."
```

## incidente-fk.log

{{quiz:c4-incident-1}}

# Going deeper: what the interviewer digs into

- A window function computes per group without collapsing the rows. Top-N per group: row_number() in a subquery, filtered outside, because the window runs in the SELECT, after the WHERE.
- With 9000, 9000, 7000: row_number gives 1,2,3, rank 1,1,3 and dense_rank 1,1,2. "First N rows" is row_number with a tiebreaker; "N largest values" is dense_rank. offset 1 doesn't give the 2nd largest value.
- A recursive CTE is anchor + UNION ALL + recursive part. Against a cycle: path in an array or CYCLE, plus a depth limit; UNION doesn't stop if level grows.
- Since PostgreSQL 12, a CTE used once is inlined; MATERIALIZED forces the barrier. NOT IN doesn't become an anti-join: the default is NOT EXISTS. UNION deduplicates and charges for it; UNION ALL only concatenates.

## TopN.java

```java
import java.util.*;

public class TopN {
    record Emp(int id, String name, int sal) {}

    public static void main(String[] args) {
        // already in order by sal desc, id
        var dept = List.of(
            new Emp(1, "Ana", 9000),
            new Emp(2, "Bia", 9000),
            new Emp(3, "Caio", 7000));
        int rank = 0, dense = 0, previous = -1;
        System.out.println("name  sal  row rank dense");
        for (int i = 0; i < dept.size(); i++) {
            var e = dept.get(i);
            int row = i + 1;
            if (e.sal() != previous) {
                rank = row; // skips the tied
                dense++;    // doesn't skip
                previous = e.sal();
            }
            System.out.printf("%-4s %5d %3d %4d %5d%n",
                e.name(), e.sal(), row, rank, dense);
        }
    }
}
```

```output
name  sal  row rank dense
Ana   9000   1    1     1
Bia   9000   2    1     1
Caio  7000   3    3     2
```

```notes
7 = "Without the tiebreaker id in the ORDER BY, which of the 9000s gets the 1 is arbitrary and can change between runs."
```

```python name=top_n.py
from itertools import groupby
from operator import itemgetter

# already in order by sal desc, id
dept = [(1, "Ana", 9000), (2, "Bia", 9000),
        (3, "Caio", 7000)]

print("name  sal  row rank dense")
row = 0
ties = groupby(dept, key=itemgetter(2))
for dense, (sal, group) in enumerate(ties, 1):
    rank = row + 1  # the same for the whole tie
    for _, name, _ in group:
        row += 1
        print(f"{name:<4} {sal:>5} {row:>3}"
              f" {rank:>4} {dense:>5}")
```

```output
name  sal  row rank dense
Ana   9000   1    1     1
Bia   9000   2    1     1
Caio  7000   3    3     2
```

```notes
10 = "`groupby` only groups neighbors: the list has to arrive already sorted by salary."
5 = "The id is the tiebreaker: without it in the ORDER BY, which of the 9000s gets the 1 can change between runs."
```

```go name=top_n.go
package main

import "fmt"

type Emp struct {
	ID     int
	Name   string
	Salary int
}

func main() {
	// already in order by salary desc, id
	dept := []Emp{
		{1, "Ana", 9000},
		{2, "Bia", 9000},
		{3, "Caio", 7000},
	}
	rank, dense, previous := 0, 0, -1
	fmt.Println("name  sal  row rank dense")
	for i, e := range dept {
		row := i + 1
		if e.Salary != previous {
			rank = row // skips the tied
			dense++    // doesn't skip
			previous = e.Salary
		}
		fmt.Printf("%-4s %5d %3d %4d %5d\n",
			e.Name, e.Salary, row, rank, dense)
	}
}
```

```output
name  sal  row rank dense
Ana   9000   1    1     1
Bia   9000   2    1     1
Caio  7000   3    3     2
```

```notes
12 = "Without the tiebreaker id in the ORDER BY, which of the 9000s gets the 1 is arbitrary and can change between runs."
```

```typescript name=top-n.ts
type Emp = { id: number; name: string; sal: number };

// already in order by sal desc, id
const dept: Emp[] = [
  { id: 1, name: "Ana", sal: 9000 },
  { id: 2, name: "Bia", sal: 9000 },
  { id: 3, name: "Caio", sal: 7000 },
];

let rank = 0;
let dense = 0;
let previous = -1;
console.log("name  sal  row rank dense");
dept.forEach((e, i) => {
  const row = i + 1;
  if (e.sal !== previous) {
    rank = row; // skips the tied
    dense++; // doesn't skip
    previous = e.sal;
  }
  const col = (v: number, width: number) =>
    String(v).padStart(width);
  console.log(`${e.name.padEnd(4)} ${col(e.sal, 5)}`
    + ` ${col(row, 3)} ${col(rank, 4)} ${col(dense, 5)}`);
});
```

```output
name  sal  row rank dense
Ana   9000   1    1     1
Bia   9000   2    1     1
Caio  7000   3    3     2
```

```notes
3 = "Without the tiebreaker id in the ORDER BY, which of the 9000s gets the 1 is arbitrary and can change between runs."
```

```kotlin name=top_n.kt
data class Emp(val id: Int, val name: String, val salary: Int)

fun main() {
    // already in order by salary desc, id
    val dept = listOf(
        Emp(1, "Ana", 9000),
        Emp(2, "Bia", 9000),
        Emp(3, "Caio", 7000))
    var row = 0
    println("name  sal  row rank dense")
    val ties = dept.groupBy { it.salary }.values
    for ((index, tied) in ties.withIndex()) {
        val rank = row + 1 // the same for the whole tie
        val dense = index + 1
        for (e in tied) {
            row++
            println("%-4s %5d %3d %4d %5d"
                .format(e.name, e.salary, row, rank, dense))
        }
    }
}
```

```output
name  sal  row rank dense
Ana   9000   1    1     1
Bia   9000   2    1     1
Caio  7000   3    3     2
```

```notes
11 = "`groupBy` keeps the order in which each salary first appears, so the list must already be sorted."
```

```php name=top_n.php
<?php

declare(strict_types=1);

final readonly class Employee
{
    public function __construct(public int $id,
        public string $name, public int $salary) {}
}

$team = [
    new Employee(3, "Caio", 7000),
    new Employee(2, "Bia", 9000),
    new Employee(1, "Ana", 9000),
];
// salary desc, then id: the tie has a fixed order
usort($team, fn (Employee $a, Employee $b) =>
    [$b->salary, $a->id] <=> [$a->salary, $b->id]);

$rank = 0;
$dense = 0;
$previous = null;
echo "name  sal  row rank dense\n";
foreach ($team as $i => $e) {
    $row = $i + 1;
    if ($e->salary !== $previous) {
        $rank = $row; // skips the tied
        $dense++;    // doesn't skip
        $previous = $e->salary;
    }
    printf("%-4s %5d %3d %4d %5d\n",
        $e->name, $e->salary, $row, $rank, $dense);
}
```

```output
name  sal  row rank dense
Ana   9000   1    1     1
Bia   9000   2    1     1
Caio  7000   3    3     2
```

```notes
17 = "The id breaks the tie. Without it, the two 9000s would come out in whatever order they went in."
```

```panel
kind = "text"
title = "Top 2 per department, in SQL"
caption = "The window doesn't collapse the rows, as GROUP BY would. The filter stays outside, in a subquery or CTE (Common Table Expression)."
lines = [
  "`select * from (`",
  "`  select dept, name, salary,`",
  "`    row_number() over (partition by dept`",
  "`      order by salary desc, id) as rn`",
  "`  from emp) t`",
  "`where rn <= 2;`",
]
```

## armadilha.sql

{{quiz:c5-trap-1}}

## incidente-hierarquia.log

{{quiz:c5-incident-1}}
