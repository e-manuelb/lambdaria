+++
title = "Analytics storage"
npc = "Census Taker Honório Colunata"
hello = [
  "I count whole towns and never open a single house twice.",
  "Ask one question of a million rows, and see how little needs reading.",
]
after = "Keep the fact in one place. Everything else you can count again."

[techniques.store-by-column]
name = "Store by column"
desc = "For reports over many rows and few fields, keep each column together and sorted so it compresses."

[techniques.skip-by-layout]
name = "Skip by layout"
desc = "Partition and order the data as it is filtered, so whole folders and groups are never read."

[techniques.give-data-an-owner]
name = "Give the data an owner"
desc = "Each dataset has someone who answers for its meaning, shape and quality."

[techniques.rebuild-from-the-record]
name = "Rebuild from the record"
desc = "Treat copies as derived: fix the source and replace the slice, never patch the copy."
+++

# Rows or columns

- The application's database reads and writes a few whole rows at a time (**OLTP**, online transaction processing).
- A report reads a few columns of millions of rows (**OLAP**, online analytical processing).
- A **column store** keeps each column together, so a report reads only what it asks for.

## idea.md

```md
# Lay the data out for the question
- In a **row** layout, all the fields of one record sit together: good to fetch or change one order.
- In a **column** layout, all values of one field sit together: summing a column skips the others.
- Values of one column look alike, so they **compress** well: a dictionary for repeated words, or "BR, 4 times" (run-length).
- Sorting the data before writing makes the runs longer.
- The price: rebuilding a whole row touches many places, and changing one row in place is expensive.
- How a row database writes to disk is in Storage (B-tree and LSM), in Algorithms.
```

```panel
kind = "table"
title = "Two layouts"
header = ["", "Row", "Column"]
rows = [
  ["Good at", "one record, many fields", "many records, few fields"],
  ["Updates", "cheap", "costly"],
  ["Typical use", "the application", "reports"],
]
```

## Runs.java

```java
import java.util.*;

public class Runs {
    static int runs(List<String> column) {
        int runs = 0;
        String previous = null;
        for (var value : column) {
            if (!value.equals(previous)) runs++;
            previous = value;
        }
        return runs;
    }

    public static void main(String[] args) {
        var country = new ArrayList<>(List.of(
            "BR", "PT", "DE", "BR", "PT", "DE", "BR", "BR", "PT"));
        System.out.println("as it arrived: " + runs(country) + " runs");
        Collections.sort(country);
        System.out.println("sorted:        " + runs(country) + " runs");
    }
}
```

```output
as it arrived: 8 runs
sorted:        3 runs
```

```notes
8 = "A new run starts only when the value changes."
18 = "Equal values end up side by side."
```

```kotlin name=runs.kt
fun runs(column: List<String>): Int {
    var total = 0
    var previous: String? = null
    for (value in column) {
        if (value != previous) total++
        previous = value
    }
    return total
}

fun main() {
    val country = mutableListOf(
        "BR", "PT", "DE", "BR", "PT", "DE", "BR", "BR", "PT")
    println("as it arrived: ${runs(country)} runs")
    country.sort()
    println("sorted:        ${runs(country)} runs")
}
```

```output
as it arrived: 8 runs
sorted:        3 runs
```

```notes
5 = "A new run starts only when the value changes."
15 = "Equal values end up side by side."
```

```go name=runs.go
package main

import (
	"fmt"
	"slices"
)

func countRuns(column []string) int {
	runs := 0
	for i, value := range column {
		if i == 0 || value != column[i-1] {
			runs++
		}
	}
	return runs
}

func main() {
	country := []string{"BR", "PT", "DE", "BR", "PT", "DE", "BR", "BR", "PT"}
	fmt.Printf("as it arrived: %d runs\n", countRuns(country))
	slices.Sort(country)
	fmt.Printf("sorted:        %d runs\n", countRuns(country))
}
```

```output
as it arrived: 8 runs
sorted:        3 runs
```

```notes
11 = "A new run starts only when the value changes."
21 = "Equal values end up side by side."
```

```typescript name=runs.ts
function countRuns(column: string[]): number {
  let runs = 0;
  let previous: string | undefined;
  for (const value of column) {
    if (value !== previous) runs++;
    previous = value;
  }
  return runs;
}

const country = ["BR", "PT", "DE", "BR", "PT", "DE", "BR", "BR", "PT"];
console.log(`as it arrived: ${countRuns(country)} runs`);
country.sort();
console.log(`sorted:        ${countRuns(country)} runs`);
```

```output
as it arrived: 8 runs
sorted:        3 runs
```

```notes
5 = "A new run starts only when the value changes."
13 = "Equal values end up side by side."
```

```python name=runs.py
from itertools import groupby

def count_runs(column):
    # groupby only joins equal neighbours
    return sum(1 for _ in groupby(column))

country = ["BR", "PT", "DE", "BR", "PT", "DE", "BR", "BR", "PT"]
print(f"as it arrived: {count_runs(country)} runs")
country.sort()
print(f"sorted:        {count_runs(country)} runs")
```

```output
as it arrived: 8 runs
sorted:        3 runs
```

```notes
5 = "A new run starts only when the value changes."
9 = "Equal values end up side by side."
```

```ruby name=runs.rb
def count_runs(column)
  # chunk_while keeps equal neighbors together
  column.chunk_while { |a, b| a == b }.count
end

country = %w[BR PT DE BR PT DE BR BR PT]
puts "as it arrived: #{count_runs(country)} runs"
country.sort!
puts "sorted:        #{count_runs(country)} runs"
```

```output
as it arrived: 8 runs
sorted:        3 runs
```

```notes
3 = "A run ends when the value changes."
8 = "Equal values end up side by side."
```

## incidente-edicoes.log

{{quiz:c1-incident-1}}

# Read less from the files

- Analytical files, such as Parquet, are split into **row groups**, each with statistics per column.
- A query skips the groups and folders that cannot hold what it wants.
- How the data was written decides how much can be skipped.

## idea.md

```md
# Skip before you read
- **Partitioning** splits files into folders by a column, often the date: `sales/day=2026-03-17/`. A filter on that column opens only its folders.
- Each row group stores the **minimum and maximum** of its columns. If the value sought is outside that range, the group is not read.
- The range helps only when similar values were written together.
- Too many small files cost more to list and open than to read; a job that **compacts** them into larger ones fixes it.
- A column with millions of values is a poor partition key: it creates millions of tiny folders.
```

## RowGroups.java

```java
import java.util.*;

public class RowGroups {
    static void find(String label, int[][] groups, int day) {
        int opened = 0;
        for (var group : groups) {
            int min = Arrays.stream(group).min().getAsInt();
            int max = Arrays.stream(group).max().getAsInt();
            if (day >= min && day <= max) opened++;
        }
        System.out.println(label + ": opened " + opened + " of " + groups.length);
    }

    public static void main(String[] args) {
        find("by day", new int[][] {
            {1, 4, 6, 9}, {11, 14, 17, 19}, {21, 23, 26, 29}}, 17);
        find("mixed ", new int[][] {
            {1, 14, 26, 9}, {11, 4, 17, 29}, {21, 23, 6, 19}}, 17);
    }
}
```

```output
by day: opened 1 of 3
mixed : opened 3 of 3
```

```notes
9 = "The range only says the value may be inside."
```

```kotlin name=row_groups.kt
fun find(label: String, groups: List<IntArray>, day: Int) {
    var opened = 0
    for (group in groups) {
        val min = group.min()
        val max = group.max()
        if (day in min..max) opened++
    }
    println("$label: opened $opened of ${groups.size}")
}

fun main() {
    find("by day", listOf(
        intArrayOf(1, 4, 6, 9), intArrayOf(11, 14, 17, 19),
        intArrayOf(21, 23, 26, 29)), 17)
    find("mixed ", listOf(
        intArrayOf(1, 14, 26, 9), intArrayOf(11, 4, 17, 29),
        intArrayOf(21, 23, 6, 19)), 17)
}
```

```output
by day: opened 1 of 3
mixed : opened 3 of 3
```

```notes
6 = "The range only says the value may be inside."
```

```go name=row_groups.go
package main

import (
	"fmt"
	"slices"
)

func find(label string, groups [][]int, day int) {
	opened := 0
	for _, group := range groups {
		if day >= slices.Min(group) && day <= slices.Max(group) {
			opened++
		}
	}
	fmt.Printf("%s: opened %d of %d\n", label, opened, len(groups))
}

func main() {
	find("by day", [][]int{{1, 4, 6, 9}, {11, 14, 17, 19}, {21, 23, 26, 29}}, 17)
	find("mixed ", [][]int{{1, 14, 26, 9}, {11, 4, 17, 29}, {21, 23, 6, 19}}, 17)
}
```

```output
by day: opened 1 of 3
mixed : opened 3 of 3
```

```notes
11 = "The range only says the value may be inside."
```

```typescript name=row-groups.ts
function find(label: string, groups: number[][], day: number): void {
  let opened = 0;
  for (const group of groups) {
    const min = Math.min(...group);
    const max = Math.max(...group);
    if (day >= min && day <= max) opened++;
  }
  console.log(`${label}: opened ${opened} of ${groups.length}`);
}

find("by day", [[1, 4, 6, 9], [11, 14, 17, 19], [21, 23, 26, 29]], 17);
find("mixed ", [[1, 14, 26, 9], [11, 4, 17, 29], [21, 23, 6, 19]], 17);
```

```output
by day: opened 1 of 3
mixed : opened 3 of 3
```

```notes
6 = "The range only says the value may be inside."
```

```python name=row_groups.py
def find(label, groups, day):
    opened = 0
    for group in groups:
        if min(group) <= day <= max(group):
            opened += 1
    print(f"{label}: opened {opened} of {len(groups)}")

find("by day", [[1, 4, 6, 9], [11, 14, 17, 19], [21, 23, 26, 29]], 17)
find("mixed ", [[1, 14, 26, 9], [11, 4, 17, 29], [21, 23, 6, 19]], 17)
```

```output
by day: opened 1 of 3
mixed : opened 3 of 3
```

```notes
4 = "The range only says the value may be inside."
```

```ruby name=row_groups.rb
def find(label, groups, day)
  opened = groups.count do |group|
    Range.new(*group.minmax).cover?(day)
  end
  puts "#{label}: opened #{opened} of #{groups.size}"
end

find("by day", [[1, 4, 6, 9], [11, 14, 17, 19], [21, 23, 26, 29]], 17)
find("mixed ", [[1, 14, 26, 9], [11, 4, 17, 29], [21, 23, 6, 19]], 17)
```

```output
by day: opened 1 of 3
mixed : opened 3 of 3
```

```notes
3 = "A range only says maybe."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-consulta.log

{{quiz:c2-incident-1}}

# Warehouse, lake and mesh

- A **warehouse** takes data already shaped and checked.
- A **data lake** keeps raw files of any shape and leaves the reading to whoever comes.
- **Data mesh** is about who owns the data, not where it is stored.

## idea.md

```md
# Where analysts read
- **Warehouse**: the schema is checked **on write**. Queries are trustworthy; a new shape means changing the load first.
- **Lake**: cheap object storage, schema applied **on read**. Anything gets in, and a changed field may go unnoticed.
- A lake with no catalog and no owner turns into a swamp: nobody knows what a file means.
- **Lakehouse**: table formats such as Apache Iceberg or Delta Lake add transactions and schema to files in the lake.
- **Data mesh**: each business domain publishes its data as a **product**, with an owner, on a shared platform, under rules agreed by all. It is a way of organizing teams.
```

```panel
kind = "table"
title = "Where the schema is checked"
header = ["Place", "Checked", "Risk"]
rows = [
  ["Warehouse", "on write", "slow to take something new"],
  ["Lake", "on read", "bad data found late"],
  ["Lakehouse", "on write, over files", "another layer to run"],
]
```

## RawFiles.java

```java
import java.util.*;

public class RawFiles {
    public static void main(String[] args) {
        var files = List.of(
            "order=1;total=30", "order=2;total=20", "order=3;amount=50");
        int sum = 0;
        for (var line : files)
            for (var pair : line.split(";"))
                if (pair.startsWith("total="))
                    sum += Integer.parseInt(pair.substring(6));
        System.out.println("orders: " + files.size() + ", total: " + sum);
    }
}
```

```output
orders: 3, total: 50
```

```notes
6 = "The third file was written with a renamed field."
11 = "Nothing fails; the sum is just smaller."
```

```kotlin name=raw_files.kt
fun main() {
    val files = listOf(
        "order=1;total=30", "order=2;total=20", "order=3;amount=50")
    var sum = 0
    for (line in files)
        for (pair in line.split(";"))
            if (pair.startsWith("total="))
                sum += pair.removePrefix("total=").toInt()
    println("orders: ${files.size}, total: $sum")
}
```

```output
orders: 3, total: 50
```

```notes
3 = "The third file was written with a renamed field."
9 = "Nothing fails; the sum is just smaller."
```

```go name=raw_files.go
package main

import (
	"fmt"
	"strconv"
	"strings"
)

func main() {
	files := []string{"order=1;total=30", "order=2;total=20", "order=3;amount=50"}
	sum := 0
	for _, line := range files {
		for pair := range strings.SplitSeq(line, ";") {
			if text, ok := strings.CutPrefix(pair, "total="); ok {
				value, err := strconv.Atoi(text)
				if err != nil {
					panic(err)
				}
				sum += value
			}
		}
	}
	fmt.Printf("orders: %d, total: %d\n", len(files), sum)
}
```

```output
orders: 3, total: 50
```

```notes
10 = "The third file was written with a renamed field."
14 = "Nothing fails; the sum is just smaller."
```

```typescript name=raw-files.ts
const files = ["order=1;total=30", "order=2;total=20", "order=3;amount=50"];
let sum = 0;
for (const line of files) {
  for (const pair of line.split(";")) {
    if (pair.startsWith("total=")) {
      sum += Number(pair.slice("total=".length));
    }
  }
}
console.log(`orders: ${files.length}, total: ${sum}`);
```

```output
orders: 3, total: 50
```

```notes
1 = "The third file was written with a renamed field."
6 = "Nothing fails; the sum is just smaller."
```

```python name=raw_files.py
files = ["order=1;total=30", "order=2;total=20", "order=3;amount=50"]
total = 0
for line in files:
    record = dict(pair.split("=") for pair in line.split(";"))
    total += int(record.get("total", 0))
print(f"orders: {len(files)}, total: {total}")
```

```output
orders: 3, total: 50
```

```notes
1 = "The third file was written with a renamed field."
5 = "Nothing fails; the sum is just smaller."
```

```ruby name=raw_files.rb
files = ["order=1;total=30", "order=2;total=20", "order=3;amount=50"]
total = files.sum do |line|
  record = line.split(";").to_h { it.split("=") }
  record["total"].to_i
end
puts "orders: #{files.size}, total: #{total}"
```

```output
orders: 3, total: 50
```

```notes
1 = "The third file was written with a renamed field."
4 = "Nothing fails; the sum is just smaller."
```

## incidente-pastas.log

{{quiz:c3-incident-1}}

# Record and derived

- The **system of record** holds the fact first; everything else is **derived** from it.
- Derived data can be thrown away and built again.
- A job that replaces its slice can run twice without harm.

## idea.md

```md
# One place says what is true
- For each fact, name its **system of record**: the orders database for orders, the ledger for money.
- Warehouse tables, search indexes, caches and reports are **derived**. They may lag, and they never correct the source.
- Because they can be rebuilt, keep the raw input and the code that transforms it.
- A batch job that fails is run again. If it **replaces** the slice it produces (a day, a month), the second run gives the same result.
- Keeping a derived copy up to date event by event is in Logs, CDC and stream processing.
```

## Rerun.java

```java
import java.util.*;

public class Rerun {
    public static void main(String[] args) {
        var records = List.of(30, 20);
        var appended = new ArrayList<Integer>();
        var replaced = new ArrayList<Integer>();
        for (int run = 1; run <= 2; run++) {
            appended.addAll(records);
            replaced.clear();
            replaced.addAll(records);
        }
        System.out.println("append:  " + appended);
        System.out.println("replace: " + replaced);
    }
}
```

```output
append:  [30, 20, 30, 20]
replace: [30, 20]
```

```notes
8 = "The same day is processed twice."
10 = "Replacing means removing the slice and writing it again."
```

```kotlin name=rerun.kt
fun main() {
    val records = listOf(30, 20)
    val appended = mutableListOf<Int>()
    val replaced = mutableListOf<Int>()
    repeat(2) {
        appended.addAll(records)
        replaced.clear()
        replaced.addAll(records)
    }
    println("append:  $appended")
    println("replace: $replaced")
}
```

```output
append:  [30, 20, 30, 20]
replace: [30, 20]
```

```notes
5 = "The same day is processed twice."
7 = "Replacing means removing the slice and writing it again."
```

```go name=rerun.go
package main

import "fmt"

func main() {
	records := []int{30, 20}
	var appended, replaced []int
	for run := 1; run <= 2; run++ {
		appended = append(appended, records...)
		replaced = append(replaced[:0], records...)
	}
	fmt.Println("append: ", appended)
	fmt.Println("replace:", replaced)
}
```

```output
append:  [30 20 30 20]
replace: [30 20]
```

```notes
8 = "The same day is processed twice."
10 = "Replacing means removing the slice and writing it again."
```

```typescript name=rerun.ts
const records = [30, 20];
const appended: number[] = [];
const replaced: number[] = [];
for (let run = 1; run <= 2; run++) {
  appended.push(...records);
  replaced.length = 0;
  replaced.push(...records);
}
console.log(`append:  [${appended.join(", ")}]`);
console.log(`replace: [${replaced.join(", ")}]`);
```

```output
append:  [30, 20, 30, 20]
replace: [30, 20]
```

```notes
4 = "The same day is processed twice."
6 = "Replacing means removing the slice and writing it again."
```

```python name=rerun.py
records = [30, 20]
appended = []
replaced = []
for run in range(2):
    appended.extend(records)
    replaced.clear()
    replaced.extend(records)
print(f"append:  {appended}")
print(f"replace: {replaced}")
```

```output
append:  [30, 20, 30, 20]
replace: [30, 20]
```

```notes
4 = "The same day is processed twice."
6 = "Replacing means removing the slice and writing it again."
```

```ruby name=rerun.rb
records = [30, 20]
appended = []
replaced = []
2.times do
  appended.concat(records)
  replaced.replace(records)
end
puts "append:  #{appended}"
puts "replace: #{replaced}"
```

```output
append:  [30, 20, 30, 20]
replace: [30, 20]
```

```notes
4 = "Same day, twice."
6 = "Remove the slice, write again."
```

```panel
kind = "flow"
title = "From the record to the report"
caption = "Data flows one way."
steps = [
  "system of record",
  "raw copy",
  "transform",
  "derived table",
  "report",
]
```

## incidente-correcao.log

{{quiz:c4-incident-1}}
