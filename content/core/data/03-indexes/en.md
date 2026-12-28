+++
title = "Indexes"
npc = "Guardian Clotilde of the Book Spines"
hello = [
  "I know the order of the spines by heart: aisle, shelf, rack. In three steps I reach any volume.",
  "But my order only helps if you ask from the start of it, never from the middle.",
]
after = "Before you create an index, bring the query. The column order comes from it."

[techniques.leading-column]
name = "Filter column first"
desc = "In a composite index, the first column is the one the query filters on; without it, the database scans the whole index."

[techniques.expression-index]
name = "Index on the expression"
desc = "WHERE lower(email) only uses an index created on lower(email); the other way out is to store the value already normalized."

[techniques.covering-index]
name = "INCLUDE to cover"
desc = "Put the columns the query returns in the leaves (INCLUDE), and the database answers with an Index Only Scan, without going to the table."
+++

# Read little: the B-tree and its price

- Without an index, finding a row means reading every 8 KB page of the table: Seq Scan.
- A B-tree holds hundreds of sorted keys per page: 1 million fit in 3 levels, and the search reads 4 pages instead of 12,346.
- The price is on writes: every INSERT writes to every tree; so does UPDATE, except HOT.

## ideia.md

```md
# The database's back-of-book index
To find the moqueca in the cookbook, you open the index at the back, under M.
- In PostgreSQL, the table is a **heap**: 8 KB pages, in no order at all.
- Without an index, the **SQL** (Structured Query Language) query reads every page and discards the rest: **Seq Scan**.
- The **B-tree** is a tree of pages: root, internal nodes and leaves.
- Each leaf holds the **key + the address of the row** in the table.
- Each level multiplies the reach by hundreds: **1 million keys in 3 levels**.
- The price: every **INSERT** writes to all the indexes, and they take up disk.
```

```panel
kind = "bars"
title = "Pages read to find 1 order"
caption = "PostgreSQL 16, 1,000,000 orders. `EXPLAIN` of `WHERE id = 500001`: `Buffers: shared hit=4`."
items = [
  { label = "Seq Scan", value = 12346.0, color = "erro", text = "12,346" },
  { label = "Index Scan", value = 4.0, color = "ok", text = "3 from the index + 1 from the table" },
]
```

## IndexSearch.java

```java
import java.util.*;

public class IndexSearch {
    static final int ROWS = 81;  // per page
    static final int KEYS = 366; // per page

    record Page(long[] keys, Page[] children) {
        boolean leaf() { return children == null; }
    }

    // bottom up: leaves, then internal nodes
    static Page build(long[] sorted) {
        var level = new ArrayList<Page>();
        for (int i = 0; i < sorted.length; i += KEYS)
            level.add(new Page(Arrays.copyOfRange(
                sorted, i, Math.min(i + KEYS,
                sorted.length)), null));
        while (level.size() > 1) {
            var above = new ArrayList<Page>();
            for (int i = 0; i < level.size();
                    i += KEYS) {
                var g = level.subList(i, Math.min(
                    i + KEYS, level.size()));
                long[] sep = g.stream()
                    .mapToLong(p -> p.keys()[0])
                    .toArray();
                above.add(new Page(sep,
                    g.toArray(Page[]::new)));
            }
            level = above;
        }
        return level.get(0);
    }

    static int pagesToFind(Page p, long k) {
        int reads = 0;
        while (true) {
            reads++;
            int pos = Arrays.binarySearch(
                p.keys(), k);
            if (p.leaf()) return pos >= 0 ? reads : -1;
            int c = pos >= 0 ? pos : -pos - 2;
            p = p.children()[Math.max(c, 0)];
        }
    }

    public static void main(String[] args) {
        Locale.setDefault(Locale.US);
        int n = 1_000_000;
        long[] ids = new long[n];
        for (int i = 0; i < n; i++) ids[i] = i + 1;
        int pages = (n + ROWS - 1) / ROWS;
        System.out.printf("Table: %,d rows"
            + " in %,d pages%n", n, pages);
        int h = pagesToFind(
            build(ids), 500_000);
        System.out.printf("B-tree: %d levels%n", h);
        System.out.printf("Index Scan: %d + 1"
            + " = %d pages%n", h, h + 1);
    }
}
```

```output
Table: 1,000,000 rows in 12,346 pages
B-tree: 3 levels
Index Scan: 3 + 1 = 4 pages
```

```notes
5 = "Measured on `orders_pkey`: 1 million keys in ~2,745 pages."
39 = "In each page, binary search picks the right child: one page read per level."
```

```python name=index_search.py
from bisect import bisect_left, bisect_right
from typing import NamedTuple

ROWS = 81   # rows per page
KEYS = 366  # keys per page

class Page(NamedTuple):
    keys: list
    children: list | None = None  # None: a leaf

def build(ids):
    # bottom up: leaves, then internal nodes
    level = [Page(ids[i:i + KEYS])
             for i in range(0, len(ids), KEYS)]
    while len(level) > 1:
        groups = [level[i:i + KEYS]
                  for i in range(0, len(level), KEYS)]
        level = [Page([p.keys[0] for p in g], g)
                 for g in groups]
    return level[0]

def pages_to_find(page, key):
    reads = 1
    while page.children is not None:
        child = bisect_right(page.keys, key) - 1
        page = page.children[max(child, 0)]
        reads += 1
    pos = bisect_left(page.keys, key)
    found = (pos < len(page.keys)
             and page.keys[pos] == key)
    return reads if found else None

n = 1_000_000
ids = list(range(1, n + 1))
pages = (n + ROWS - 1) // ROWS
print(f"Table: {n:,} rows in {pages:,} pages")
h = pages_to_find(build(ids), 500_000)
print(f"B-tree: {h} levels")
print(f"Index Scan: {h} + 1 = {h + 1} pages")
```

```output
Table: 1,000,000 rows in 12,346 pages
B-tree: 3 levels
Index Scan: 3 + 1 = 4 pages
```

```notes
5 = "Measured on `orders_pkey`: 1 million keys in ~2,745 pages."
25 = "In each page, binary search (`bisect`) picks the right child: one page read per level."
```

```go name=index_search.go
package main

import (
	"fmt"
	"slices"
)

const (
	rowsPerPage = 81
	keysPerPage = 366
)

type Page struct {
	keys     []int
	children []*Page // nil in a leaf
}

// bottom up: leaves, then internal nodes
func build(sorted []int) *Page {
	var level []*Page
	for chunk := range slices.Chunk(sorted, keysPerPage) {
		level = append(level, &Page{keys: chunk})
	}
	for len(level) > 1 {
		var above []*Page
		for group := range slices.Chunk(level, keysPerPage) {
			sep := make([]int, len(group))
			for i, p := range group {
				sep[i] = p.keys[0]
			}
			above = append(above, &Page{sep, group})
		}
		level = above
	}
	return level[0]
}

func pagesToFind(p *Page, k int) int {
	reads := 0
	for {
		reads++
		pos, found := slices.BinarySearch(p.keys, k)
		if p.children == nil {
			if found {
				return reads
			}
			return -1
		}
		if !found {
			pos--
		}
		p = p.children[max(pos, 0)]
	}
}

// thousands writes n with a separator every 3 digits.
func thousands(n int) string {
	s := fmt.Sprint(n)
	for i := len(s) - 3; i > 0; i -= 3 {
		s = s[:i] + "," + s[i:]
	}
	return s
}

func main() {
	n := 1_000_000
	ids := make([]int, n)
	for i := range ids {
		ids[i] = i + 1
	}
	pages := (n + rowsPerPage - 1) / rowsPerPage
	fmt.Printf("Table: %s rows in %s pages\n",
		thousands(n), thousands(pages))
	h := pagesToFind(build(ids), 500_000)
	fmt.Printf("B-tree: %d levels\n", h)
	fmt.Printf("Index Scan: %d + 1 = %d pages\n", h, h+1)
}
```

```output
Table: 1,000,000 rows in 12,346 pages
B-tree: 3 levels
Index Scan: 3 + 1 = 4 pages
```

```notes
10 = "Measured on `orders_pkey`: 1 million keys in ~2,745 pages."
42 = "In each page, binary search picks the right child: one page read per level."
```

```typescript name=index-search.ts
const ROWS = 81; // per page
const KEYS = 366; // per page

type Page = { keys: number[]; children: Page[] | null };

// bottom up: leaves, then internal nodes
function build(sorted: number[]): Page {
  let level: Page[] = [];
  for (let i = 0; i < sorted.length; i += KEYS)
    level.push(
      { keys: sorted.slice(i, i + KEYS), children: null });
  while (level.length > 1) {
    const above: Page[] = [];
    for (let i = 0; i < level.length; i += KEYS) {
      const g = level.slice(i, i + KEYS);
      above.push(
        { keys: g.map((p) => p.keys[0]), children: g });
    }
    level = above;
  }
  return level[0];
}

// position of the largest key <= k
function position(keys: number[], k: number): number {
  let low = 0;
  let high = keys.length;
  while (low < high) {
    const mid = (low + high) >> 1;
    if (keys[mid] <= k) low = mid + 1;
    else high = mid;
  }
  return low - 1;
}

function pagesToFind(p: Page, k: number): number {
  let reads = 0;
  while (true) {
    reads++;
    const pos = position(p.keys, k);
    if (p.children === null)
      return p.keys[pos] === k ? reads : -1;
    p = p.children[Math.max(pos, 0)];
  }
}

const n = 1_000_000;
const ids = Array.from({ length: n }, (_, i) => i + 1);
const pages = Math.ceil(n / ROWS);
const f = (v: number) => v.toLocaleString("en-US");
console.log(`Table: ${f(n)} rows in ${f(pages)} pages`);
const h = pagesToFind(build(ids), 500_000);
console.log(`B-tree: ${h} levels`);
console.log(`Index Scan: ${h} + 1 = ${h + 1} pages`);
```

```output
Table: 1,000,000 rows in 12,346 pages
B-tree: 3 levels
Index Scan: 3 + 1 = 4 pages
```

```notes
2 = "Measured on `orders_pkey`: 1 million keys in ~2,745 pages."
40 = "In each page, binary search picks the right child: one page read per level."
```

```kotlin name=index_search.kt
import java.util.Locale

const val ROWS = 81 // per page
const val KEYS = 366 // per page

class Page(val keys: IntArray, val children: List<Page>?)

// bottom up: leaves, then internal nodes
fun build(sorted: IntArray): Page {
    var level = sorted.asList().chunked(KEYS)
        .map { Page(it.toIntArray(), null) }
    while (level.size > 1) {
        level = level.chunked(KEYS).map { group ->
            val firsts =
                IntArray(group.size) { group[it].keys[0] }
            Page(firsts, group)
        }
    }
    return level.single()
}

fun pagesToFind(root: Page, k: Int): Int {
    var page = root
    var reads = 0
    while (true) {
        reads++
        // not found: binarySearch returns -(insertion) - 1
        val i = page.keys.binarySearch(k)
        val children = page.children
            ?: return if (i >= 0) reads else -1
        page = children[maxOf(if (i >= 0) i else -i - 2, 0)]
    }
}

fun f(v: Int) =
    "%,d".format(Locale.US, v)

fun main() {
    val n = 1_000_000
    val ids = IntArray(n) { it + 1 }
    val pages = (n + ROWS - 1) / ROWS
    println("Table: ${f(n)} rows in ${f(pages)} pages")
    val h = pagesToFind(build(ids), 500_000)
    println("B-tree: $h levels")
    println("Index Scan: $h + 1 = ${h + 1} pages")
}
```

```output
Table: 1,000,000 rows in 12,346 pages
B-tree: 3 levels
Index Scan: 3 + 1 = 4 pages
```

```notes
4 = "Measured on `orders_pkey`: 1 million keys in ~2,745 pages."
31 = "In each page, binary search picks the right child: one page read per level."
```

```php name=index_search.php
<?php

declare(strict_types=1);

const ROWS = 81;  // per page
const KEYS = 366; // per page

final readonly class Page
{
    /**
     * @param list<int> $keys
     * @param list<Page> $children
     */
    public function __construct(
        public array $keys, public array $children = []) {}
}

// bottom up: leaves, then internal nodes
/** @param list<int> $sorted */
function build(array $sorted): Page
{
    $level = array_map(fn (array $keys) => new Page($keys),
        array_chunk($sorted, KEYS));
    while (count($level) > 1) {
        $level = array_map(fn (array $group) => new Page(
            array_map(fn (Page $p) => $p->keys[0], $group),
            $group), array_chunk($level, KEYS));
    }
    return $level[0];
}

// position of the last key <= $key (or -1)
/** @param list<int> $keys */
function search(array $keys, int $key): int
{
    $low = 0;
    $high = count($keys) - 1;
    while ($low <= $high) {
        $middle = intdiv($low + $high, 2);
        if ($keys[$middle] <= $key) {
            $low = $middle + 1;
        } else {
            $high = $middle - 1;
        }
    }
    return $high;
}

function pagesToFind(Page $page, int $key): int
{
    $reads = 1;
    while ($page->children !== []) {
        $page = $page->children[max(search($page->keys, $key), 0)];
        $reads++;
    }
    $position = search($page->keys, $key);
    return $position >= 0 && $page->keys[$position] === $key
        ? $reads : -1;
}

$n = 1_000_000;
$pages = intdiv($n + ROWS - 1, ROWS);
echo "Table: ", number_format($n), " rows in ",
    number_format($pages), " pages\n";
$height = pagesToFind(build(range(1, $n)), 500_000);
echo "B-tree: ", $height, " levels\n";
echo "Index Scan: ", $height, " + 1 = ",
    $height + 1, " pages\n";
```

```output
Table: 1,000,000 rows in 12,346 pages
B-tree: 3 levels
Index Scan: 3 + 1 = 4 pages
```

```notes
6 = "Measured on `orders_pkey`: 1 million keys in ~2,745 pages."
53 = "In each page, binary search picks the right child: one page read per level, as for `where email = 'ana@x.com'`."
```

```panel
kind = "table"
title = "The height grows as a log of base ~366"
caption = "Pages read. Multiplying the table by 366 adds one level."
header = ["Rows", "Index", "Seq Scan"]
rows = [
  ["1 thousand", "3", "13"],
  ["1 million", "4", "12,346"],
  ["100 million", "5", "1.2 million"],
  ["10 billion", "5", "123 million"],
]
```

## incidente-carga.log

{{quiz:c1-incident-1}}

# Column order rules

- An index (a, b) is sorted by a and, within each a, by b: it only descends straight when the query fixes the 1st column.
- Equality columns first, then the range or sort column: that way the index hands rows over in order, without a Sort.
- "Index Scan" in the plan is not enough: I check the Buffers. Scanning the whole index also shows up as Index Scan.
- In Spring, @Table(indexes) only counts when Hibernate generates the schema; in production the index is born in a migration.

## ideia.md

```md
# The phone book
Finding "Silva, Ana" is easy; finding "all the Anas" means reading the whole book.
- **Composite** index `(a, b)`: sorted by `a` and, within each `a`, by `b`.
- Only whoever fixes the **1st column** descends straight (leftmost prefix).
- Rule: **equality first, range or sort after**.
```

```notes
4 = "PostgreSQL 18 has skip scan when the 1st column has few distinct values. It doesn't replace the right order."
```

```panel
kind = "table"
title = "Does the index (customer_id, created_at) help?"
header = ["Query", "Helps?"]
rows = [
  ["`customer_id = ?`", "yes, descends"],
  ["`customer_id = ? AND created_at >= ?`", "yes, reads a stretch"],
  ["`customer_id = ? ORDER BY created_at DESC LIMIT 5`", "yes, no Sort: 8 pages, 0.010 ms"],
  ["only `created_at` between 10:00 and 10:05", "no: 3,840 pages, 16.8 ms"],
]
```

## CompositeIndex.java

```java
import java.util.*;

public class CompositeIndex {
    static final long M = 1_000_000; // room for the id

    public static void main(String[] args) {
        int n = 100_000;
        var custHour = new TreeSet<Long>(); // B-tree
        var hourCust = new TreeSet<Long>();
        for (long id = 0; id < n; id++) {
            long cust = id % 1000, hour = id % 24;
            custHour.add((cust * 100 + hour) * M + id);
            hourCust.add((hour * 10_000 + cust) * M + id);
        }
        System.out.println("Seq Scan: " + (n + 80) / 81
            + " pages, " + n + " rows read");
        // (customer_id, hour) WHERE customer_id = 42
        var a = custHour.subSet(4200 * M, 4300 * M);
        System.out.println("(customer, hour) customer=42: "
            + a.size() + " entries read");
        // (customer_id, hour) WHERE hour = 10:
        // the 10s are scattered, reads everything
        int reads = 0, found = 0;
        for (long k : custHour) {
            reads++;
            if (k / M % 100 == 10) found++;
        }
        System.out.println("(customer, hour) hour=10: "
            + reads + " read, " + found + " found");
        // (hour, customer_id) WHERE hour = 10
        var c = hourCust.subSet(100_000 * M, 110_000 * M);
        System.out.println("(hour, customer) hour=10: "
            + c.size() + " read");
    }
}
```

```output
Seq Scan: 1235 pages, 100000 rows read
(customer, hour) customer=42: 100 entries read
(customer, hour) hour=10: 100000 read, 4167 found
(hour, customer) hour=10: 4167 read
```

```notes
18 = "Descend and read a contiguous stretch: that's what an Index Scan does."
24 = "Without the 1st column, there's no stretch: it reads everything."
```

```python name=composite_index.py
from bisect import bisect_left

n = 100_000
# a sorted list of tuples plays the B-tree
cust_hour = sorted((i % 1000, i % 24, i)
                   for i in range(n))
hour_cust = sorted((i % 24, i % 1000, i)
                   for i in range(n))

def stretch(index, first):
    # the entries that start with `first`
    lo = bisect_left(index, (first,))
    hi = bisect_left(index, (first + 1,))
    return index[lo:hi]

print(f"Seq Scan: {(n + 80) // 81} pages, "
      f"{n} rows read")
# (customer_id, hour) WHERE customer_id = 42
print("(customer, hour) customer=42: "
      f"{len(stretch(cust_hour, 42))} entries read")
# (customer_id, hour) WHERE hour = 10:
# the 10s are scattered, reads everything
found = sum(hour == 10 for _, hour, _ in cust_hour)
print(f"(customer, hour) hour=10: "
      f"{len(cust_hour)} read, {found} found")
# (hour, customer_id) WHERE hour = 10
print("(hour, customer) hour=10: "
      f"{len(stretch(hour_cust, 10))} read")
```

```output
Seq Scan: 1235 pages, 100000 rows read
(customer, hour) customer=42: 100 entries read
(customer, hour) hour=10: 100000 read, 4167 found
(hour, customer) hour=10: 4167 read
```

```notes
13 = "Tuples compare column by column: the entries of one first value are contiguous."
23 = "Without the 1st column, there's no stretch: it reads everything."
```

```go name=composite_index.go
package main

import (
	"fmt"
	"slices"
)

const m = 1_000_000 // room for the id

// stretch returns the keys in [from, to) of a sorted index.
func stretch(index []int, from, to int) []int {
	lo, _ := slices.BinarySearch(index, from)
	hi, _ := slices.BinarySearch(index, to)
	return index[lo:hi]
}

func main() {
	n := 100_000
	var custHour, hourCust []int // sorted, like a B-tree's leaves
	for id := range n {
		cust, hour := id%1000, id%24
		custHour = append(custHour, (cust*100+hour)*m+id)
		hourCust = append(hourCust, (hour*10_000+cust)*m+id)
	}
	slices.Sort(custHour)
	slices.Sort(hourCust)
	fmt.Println("Seq Scan:", (n+80)/81, "pages,", n, "rows read")
	// (customer_id, hour) WHERE customer_id = 42
	a := stretch(custHour, 4200*m, 4300*m)
	fmt.Println("(customer, hour) customer=42:", len(a), "entries read")
	// (customer_id, hour) WHERE hour = 10:
	// the 10s are scattered, reads everything
	reads, found := 0, 0
	for _, k := range custHour {
		reads++
		if k/m%100 == 10 {
			found++
		}
	}
	fmt.Println("(customer, hour) hour=10:", reads, "read,", found, "found")
	// (hour, customer_id) WHERE hour = 10
	c := stretch(hourCust, 100_000*m, 110_000*m)
	fmt.Println("(hour, customer) hour=10:", len(c), "read")
}
```

```output
Seq Scan: 1235 pages, 100000 rows read
(customer, hour) customer=42: 100 entries read
(customer, hour) hour=10: 100000 read, 4167 found
(hour, customer) hour=10: 4167 read
```

```notes
29 = "Descend and read a contiguous stretch: that's what an Index Scan does."
34 = "Without the 1st column, there's no stretch: it reads everything."
```

```typescript name=composite-index.ts
const M = 1_000_000; // room for the id
const n = 100_000;

const custHour: number[] = []; // B-tree
const hourCust: number[] = [];
for (let id = 0; id < n; id++) {
  const cust = id % 1000;
  const hour = id % 24;
  custHour.push((cust * 100 + hour) * M + id);
  hourCust.push((hour * 10_000 + cust) * M + id);
}
custHour.sort((x, y) => x - y);
hourCust.sort((x, y) => x - y);

// first position with key >= k, without scanning
function firstAt(keys: number[], k: number): number {
  let low = 0;
  let high = keys.length;
  while (low < high) {
    const mid = (low + high) >> 1;
    if (keys[mid] < k) low = mid + 1;
    else high = mid;
  }
  return low;
}
const stretch = (keys: number[], from: number, to: number) =>
  keys.slice(firstAt(keys, from), firstAt(keys, to));

console.log(`Seq Scan: ${Math.ceil(n / 81)} pages, `
  + `${n} rows read`);
// (customer_id, hour) WHERE customer_id = 42
const a = stretch(custHour, 4200 * M, 4300 * M);
console.log(`(customer, hour) customer=42: `
  + `${a.length} entries read`);
// (customer_id, hour) WHERE hour = 10:
// the 10s are scattered, reads everything
let reads = 0;
let found = 0;
for (const k of custHour) {
  reads++;
  if (Math.floor(k / M) % 100 === 10) found++;
}
console.log(`(customer, hour) hour=10: `
  + `${reads} read, ${found} found`);
// (hour, customer_id) WHERE hour = 10
const c = stretch(hourCust, 100_000 * M, 110_000 * M);
console.log(`(hour, customer) hour=10: ${c.length} read`);
```

```output
Seq Scan: 1235 pages, 100000 rows read
(customer, hour) customer=42: 100 entries read
(customer, hour) hour=10: 100000 read, 4167 found
(hour, customer) hour=10: 4167 read
```

```notes
32 = "Descend and read a contiguous stretch: that's what an Index Scan does."
39 = "Without the 1st column, there's no stretch: it reads everything."
```

```kotlin name=composite_index.kt
const val M = 1_000_000L // room for the id

// first position with key >= k, without scanning
// (keys are unique, so binarySearch is exact)
fun LongArray.firstAt(k: Long): Int {
    val i = binarySearch(k)
    return if (i >= 0) i else -i - 1
}

fun LongArray.stretch(from: Long, to: Long): LongArray =
    copyOfRange(firstAt(from), firstAt(to))

fun main() {
    val n = 100_000
    // B-tree: the keys kept in order
    val custHour = LongArray(n) {
        ((it % 1000) * 100L + it % 24) * M + it
    }.apply { sort() }
    val hourCust = LongArray(n) {
        ((it % 24) * 10_000L + it % 1000) * M + it
    }.apply { sort() }

    println("Seq Scan: ${(n + 80) / 81} pages, "
        + "$n rows read")
    // (customer_id, hour) WHERE customer_id = 42
    val a = custHour.stretch(4200 * M, 4300 * M)
    println("(customer, hour) customer=42: "
        + "${a.size} entries read")
    // (customer_id, hour) WHERE hour = 10:
    // the 10s are scattered, reads everything
    var reads = 0
    val found = custHour.count {
        reads++
        it / M % 100 == 10L
    }
    println("(customer, hour) hour=10: "
        + "$reads read, $found found")
    // (hour, customer_id) WHERE hour = 10
    val c = hourCust.stretch(100_000 * M, 110_000 * M)
    println("(hour, customer) hour=10: ${c.size} read")
}
```

```output
Seq Scan: 1235 pages, 100000 rows read
(customer, hour) customer=42: 100 entries read
(customer, hour) hour=10: 100000 read, 4167 found
(hour, customer) hour=10: 4167 read
```

```notes
26 = "Descend and read a contiguous stretch: that's what an Index Scan does."
32 = "Without the 1st column, there's no stretch: it reads everything."
```

```php name=composite_index.php
<?php

declare(strict_types=1);

const ID_ROOM = 1_000_000; // room for the id

// first position with a key >= $key
/** @param list<int> $index */
function seek(array $index, int $key): int
{
    $low = 0;
    $high = count($index);
    while ($low < $high) {
        $middle = intdiv($low + $high, 2);
        if ($index[$middle] < $key) {
            $low = $middle + 1;
        } else {
            $high = $middle;
        }
    }
    return $low;
}

$n = 100_000;
$customerHour = [];
$hourCustomer = [];
for ($id = 0; $id < $n; $id++) {
    $customer = $id % 1000;
    $hour = $id % 24;
    $customerHour[] = ($customer * 100 + $hour) * ID_ROOM + $id;
    $hourCustomer[] = ($hour * 10_000 + $customer) * ID_ROOM + $id;
}
sort($customerHour); // the order of a B-tree
sort($hourCustomer);

echo "Seq Scan: ", intdiv($n + 80, 81), " pages, ",
    $n, " rows read\n";
// (customer_id, hour) WHERE customer_id = 42
$entries = seek($customerHour, 4300 * ID_ROOM)
    - seek($customerHour, 4200 * ID_ROOM);
echo "(customer, hour) customer=42: ",
    $entries, " entries read\n";
// (customer_id, hour) WHERE hour = 10:
// the 10s are scattered, reads everything
$reads = 0;
$found = 0;
foreach ($customerHour as $key) {
    $reads++;
    if (intdiv($key, ID_ROOM) % 100 === 10) {
        $found++;
    }
}
echo "(customer, hour) hour=10: ",
    $reads, " read, ", $found, " found\n";
// (hour, customer_id) WHERE hour = 10
$stretch = seek($hourCustomer, 110_000 * ID_ROOM)
    - seek($hourCustomer, 100_000 * ID_ROOM);
echo "(hour, customer) hour=10: ", $stretch, " read\n";
```

```output
Seq Scan: 1235 pages, 100000 rows read
(customer, hour) customer=42: 100 entries read
(customer, hour) hour=10: 100000 read, 4167 found
(hour, customer) hour=10: 4167 read
```

```notes
33 = "A sorted list has the order of a B-tree: two descents mark off a contiguous stretch."
47 = "Without the 1st column, there's no stretch: it reads everything."
```

## incidente-relatorio.log

{{quiz:c2-incident-1}}

# The planner decides: selectivity and EXPLAIN

- The planner estimates how many rows the filter passes and picks the cheapest plan.
- Via the index, each row is a random jump (cost 4 vs 1): with many rows, Seq Scan wins.
- In EXPLAIN (ANALYZE, BUFFERS) I compare estimated vs actual, Index Cond vs Filter, and Buffers.
- Slow query: find it by total time in pg_stat_statements, read the plan, change one thing, recheck.

## ideia.md

```md
# The avenue or the side streets
The maps app takes side streets to the bakery, the avenue across the city.
- **Selectivity**: how many rows the filter passes, estimated from statistics (`ANALYZE`, autovacuum).
- A sequential page costs **1**; a random one costs **4** (`random_page_cost`).
- **Bitmap Scan**: the index marks pages and the table is read in physical order, each page once.
```

```panel
kind = "table"
title = "Estimated cost by fraction of rows"
caption = "Lowest cost wins. At 1%, the Bitmap already touched 6,938 of 12,346 pages."
header = ["Rows", "Bitmap", "Index", "Seq"]
rows = [
  ["0.09%", "**3,507**", "4,513", "24,846"],
  ["1%", "**13,048**", "31,893", "24,846"],
  ["35%", "24,848", "60,920", "**24,846**"],
]
```

## incidente-status.log

{{quiz:c3-incident-1}}

## plano-anotado.log

```log
# where customer_id = 4242, index on customer_id
Bitmap Heap Scan on orders
  (cost=4.51..47.66 rows=11) (actual rows=9)
  Heap Blocks: exact=9
  Buffers: shared hit=9 read=3
  ->  Bitmap Index Scan on idx_orders_customer
        (cost=0.00..4.51 rows=11)
        Index Cond: (customer_id = 4242)
        Buffers: shared read=3
Execution Time: 0.056 ms
```

```notes
1 = "`EXPLAIN (ANALYZE, BUFFERS)` output. Find the culprit by total time in `pg_stat_statements`: 5 ms × 1 million calls beats one 2 s query."
3 = "`cost` = startup..total. `rows=11` estimated vs 9 actual: good estimate."
5 = "`hit` = PostgreSQL cache; `read` = request to the operating system."
6 = "The most indented node runs first."
8 = "Index Cond filters in the index; Filter, after reading the row."
9 = "Root, internal, leaf: the height."
```

# When the index doesn't help, and the ones that do

- The index stores the raw column, in order: a function on the column, a cast, LIKE with a leading % or skipping the 1st column hide that order.
- The way out: write the query as the index is, or create the index as the query asks, like lower(email).
- A partial index stores only the rows of a fixed WHERE; INCLUDE puts in the leaves what the query returns, for an Index Only Scan.

## ideia.md

```md
# Write the index the way the query asks
- They hide the order: a **function** on the column, a type **cast**, `LIKE` with a **leading %**, **skipping the 1st column**.
- **Expression**: `(lower(email))`. Serves `lower(email)` queries.
- **Partial**: `(created_at) WHERE status = 'PENDING'` stores only 9% of the table.
- **INCLUDE**: `(customer_id, created_at) INCLUDE (amount)` covers the query (**covering index**): **Index Only Scan**.
- In PostgreSQL every index points to the row in the heap.
```

```notes
5 = "High Heap Fetches in the plan: stale visibility map. VACUUM keeps it fresh."
6 = "In MySQL's InnoDB the table lives in the primary key (clustered); secondary indexes point to it."
```

```panel
kind = "table"
title = "Measured on the page"
header = ["Case", "Before", "After"]
rows = [
  ["`lower(email) = ?`", "Seq Scan, 182 ms", "index on `lower(email)`: 0.02 ms"],
  ["`select created_at, amount`", "Bitmap: 3 + 9 pages", "Index Only Scan: 4 pages, `Heap Fetches: 0`"],
]
```

## incidente-login.log

{{quiz:c4-incident-1}}

## armadilha.sql

{{quiz:c4-trap-1}}

# Going deeper: pagination, counting and what the interviewer digs into

- OFFSET produces and throws away the skipped rows: page 5000 is slow even with an index.
- Keyset: WHERE (created_at, id) < (:c, :id) with an index (created_at, id). The id breaks ties; you lose the jump to page N, you gain stability.
- An exact count(*) is a scan because of MVCC: show an estimate or just "has next".
- A unique e-mail among active users only is a partial unique index WHERE deleted_at IS NULL.

## incidente-paginacao.log

{{quiz:c5-incident-1}}

## keyset.md

```md
# Keyset: start from where you stopped
`SELECT * FROM orders`
`WHERE (created_at, id) < (:lastCreatedAt, :lastId)`
`ORDER BY created_at DESC, id DESC LIMIT 50;`
In Spring Data 3: `Window<Order> findFirst50ByOrderByCreatedAtDescIdDesc(ScrollPosition pos)`, with `ScrollPosition.keyset()`.
```

```notes
3 = "Plan: `Index Scan Backward`, `Index Cond: (ROW(created_at, id) < ROW(...))`. The id breaks ties: created_at isn't unique, and without it rows are skipped or repeated."
4 = "With OFFSET, an insert during scrolling pushes everything: duplicates or gaps. With keyset, it doesn't."
```

```panel
kind = "list"
title = "What comes up most"
items = [
  "**HOT**: `fillfactor = 90` leaves room in the page, but only applies to new pages. Compare `n_tup_hot_upd` with `n_tup_upd`.",
  "**Correlated columns** (city and country): `CREATE STATISTICS` and `ANALYZE`.",
  "**Partial unique index**: uniqueness only holds among the rows that enter the index. And in UNIQUE, NULL is not equal to another NULL: (1, NULL) goes in twice.",
  "**Leaving the B-tree**: GIN (Generalized Inverted Index) for jsonb and arrays, BRIN (Block Range Index) for logs by date, GiST (Generalized Search Tree) for non-overlapping ranges.",
]
```
