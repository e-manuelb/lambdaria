+++
title = "Multitenancy"
npc = "Innkeeper Zulmira Chaves"
hello = [
  "One house, many guests, and no key opens another room.",
  "Tell me what they share and I will tell you what can go wrong.",
]
after = "Every path carries the guest's name. The one that forgets it is the one that leaks."

[techniques.match-isolation-to-tenant]
name = "Match isolation to the tenant"
desc = "Choose shared tables, a schema or a database by what each customer needs and what it costs to operate."

[techniques.carry-the-tenant]
name = "Carry the tenant everywhere"
desc = "Take it from the verified identity and put it in every query, cache key, message and policy."

[techniques.cap-each-tenant]
name = "Cap each tenant"
desc = "Limit rate and concurrency per tenant, serve queues in turns and measure each one."

[techniques.map-tenant-to-shard]
name = "Map each tenant to a shard"
desc = "Keep a directory, so a large customer can be placed or moved without touching the others."
+++

# Where a tenant lives

- A **tenant** is one customer of a system that serves many: a school, a shop, a company.
- Their data can share tables, have a schema each, or have a database each.
- More isolation costs more per tenant; one product may mix the three.

## idea.md

```md
# Share or separate
- **Shared tables**: every row carries a `tenant_id`. Cheapest per tenant, and every query must filter by it.
- **Schema per tenant**: the same tables repeated in one database. A change to the tables runs once per schema.
- **Database per tenant**: the strongest wall and its own backup. Each database brings its own connections, monitoring and cost.
- While a change runs tenant by tenant, different tenants are on different versions of the tables, and the same application serves them all.
- A common mix: small customers share; a large or regulated one gets a database of its own.
```

```panel
kind = "table"
title = "Three layouts"
header = ["Layout", "Gains", "Pays"]
rows = [
  ["Shared tables", "many tenants, low cost", "one missing filter leaks data"],
  ["Schema each", "separate tables", "migrations grow with tenants"],
  ["Database each", "strong wall, own restore", "cost and operation per tenant"],
]
```

## Upgrade.java

```java
import java.util.*;

public class Upgrade {
    public static void main(String[] args) {
        var schemas = new LinkedHashMap<String, Integer>();
        for (var tenant : List.of("acme", "birch", "cobalt", "dune"))
            schemas.put(tenant, 7);
        for (var tenant : schemas.keySet()) {
            if (tenant.equals("cobalt")) {
                System.out.println("V8 failed on " + tenant);
                break;
            }
            schemas.put(tenant, 8);
        }
        System.out.println(schemas);
    }
}
```

```output
V8 failed on cobalt
{acme=8, birch=8, cobalt=7, dune=7}
```

```notes
7 = "One schema per tenant, all at version 7."
11 = "A failure midway leaves two versions running."
```

```kotlin name=upgrade.kt
fun main() {
    val schemas = linkedMapOf<String, Int>()
    for (tenant in listOf("acme", "birch", "cobalt", "dune"))
        schemas[tenant] = 7
    for (tenant in schemas.keys) {
        if (tenant == "cobalt") {
            println("V8 failed on $tenant")
            break
        }
        schemas[tenant] = 8
    }
    println(schemas)
}
```

```output
V8 failed on cobalt
{acme=8, birch=8, cobalt=7, dune=7}
```

```notes
4 = "One schema per tenant, all at version 7."
8 = "A failure midway leaves two versions running."
```

```python name=upgrade.py
schemas: dict[str, int] = {}
for tenant in ["acme", "birch", "cobalt", "dune"]:
    schemas[tenant] = 7
for tenant in schemas:
    if tenant == "cobalt":
        print(f"V8 failed on {tenant}")
        break
    schemas[tenant] = 8
print(schemas)
```

```output
V8 failed on cobalt
{'acme': 8, 'birch': 8, 'cobalt': 7, 'dune': 7}
```

```notes
3 = "One schema per tenant, all at version 7."
7 = "A failure midway leaves two versions running."
```

```typescript name=upgrade.ts
const schemas = new Map<string, number>();
for (const tenant of ["acme", "birch", "cobalt", "dune"])
  schemas.set(tenant, 7);
for (const tenant of schemas.keys()) {
  if (tenant === "cobalt") {
    console.log(`V8 failed on ${tenant}`);
    break;
  }
  schemas.set(tenant, 8);
}
console.log(schemas);
```

```output
V8 failed on cobalt
Map(4) { 'acme' => 8, 'birch' => 8, 'cobalt' => 7, 'dune' => 7 }
```

```notes
3 = "One schema per tenant, all at version 7."
7 = "A failure midway leaves two versions running."
```

```go name=upgrade.go
package main

import "fmt"

func main() {
	tenants := []string{"acme", "birch", "cobalt", "dune"}
	schemas := map[string]int{}
	for _, tenant := range tenants {
		schemas[tenant] = 7
	}
	for _, tenant := range tenants {
		if tenant == "cobalt" {
			fmt.Println("V8 failed on", tenant)
			break
		}
		schemas[tenant] = 8
	}
	fmt.Println(schemas)
}
```

```output
V8 failed on cobalt
map[acme:8 birch:8 cobalt:7 dune:7]
```

```notes
9 = "One schema per tenant, all at version 7."
14 = "A failure midway leaves two versions running."
```

```ruby name=upgrade.rb
schemas = %w[acme birch cobalt dune].to_h { [it, 7] }

schemas.each_key do |tenant|
  if tenant == "cobalt"
    puts "V8 failed on #{tenant}"
    break
  end
  schemas[tenant] = 8
end

puts schemas
```

```output
V8 failed on cobalt
{"acme" => 8, "birch" => 8, "cobalt" => 7, "dune" => 7}
```

```notes
1 = "One schema per tenant, all at version 7."
6 = "A failure midway leaves two versions running."
```

## incidente-cupom.log

{{quiz:c1-incident-1}}

# Carry the tenant everywhere

- The tenant comes from the signed-in identity, never from a client field.
- Queries, caches, files and messages all need it.
- PostgreSQL can enforce the filter itself with **row-level security**.

## idea.md

```md
# One forgotten place is a leak
- Read the tenant from the verified token. An id in the URL is only a request, to be checked.
- The database is not the only copy: a **cache**, a search index, a file path and a queued message all need the tenant too.
- **Row-level security** (RLS): the table carries a policy, and the database adds the condition to every query on that table.
- The policy reads a setting. Set it **per transaction**, since a pooled connection serves many tenants.
- The table's owner skips the policy unless you `FORCE` it; superusers and roles with `BYPASSRLS` always skip it.
- A policy belongs to one table; copies of its rows have their own rules.
```

## InvoiceCache.java

```java
import java.util.*;

public class InvoiceCache {
    record Key(String tenant, int number) {}

    public static void main(String[] args) {
        var byNumber = new HashMap<Integer, String>();
        var byTenant = new HashMap<Key, String>();
        for (var tenant : List.of("acme", "birch")) {
            String invoice = "invoice 1 of " + tenant;
            byNumber.putIfAbsent(1, invoice);
            byTenant.putIfAbsent(new Key(tenant, 1), invoice);
        }
        System.out.println("birch, by number: " + byNumber.get(1));
        System.out.println("birch, by tenant: "
            + byTenant.get(new Key("birch", 1)));
    }
}
```

```output
birch, by number: invoice 1 of acme
birch, by tenant: invoice 1 of birch
```

```notes
11 = "Every tenant has an invoice number 1."
12 = "The tenant is part of the key."
```

```kotlin name=invoice_cache.kt
data class Key(val tenant: String, val number: Int)

fun main() {
    val byNumber = hashMapOf<Int, String>()
    val byTenant = hashMapOf<Key, String>()
    for (tenant in listOf("acme", "birch")) {
        val invoice = "invoice 1 of $tenant"
        byNumber.putIfAbsent(1, invoice)
        byTenant.putIfAbsent(Key(tenant, 1), invoice)
    }
    println("birch, by number: ${byNumber[1]}")
    println("birch, by tenant: ${byTenant[Key("birch", 1)]}")
}
```

```output
birch, by number: invoice 1 of acme
birch, by tenant: invoice 1 of birch
```

```notes
8 = "Every tenant has an invoice number 1."
9 = "The tenant is part of the key."
```

```python name=invoice_cache.py
by_number: dict[int, str] = {}
by_tenant: dict[tuple[str, int], str] = {}
for tenant in ["acme", "birch"]:
    invoice = f"invoice 1 of {tenant}"
    by_number.setdefault(1, invoice)
    by_tenant.setdefault((tenant, 1), invoice)
print("birch, by number:", by_number[1])
print("birch, by tenant:", by_tenant["birch", 1])
```

```output
birch, by number: invoice 1 of acme
birch, by tenant: invoice 1 of birch
```

```notes
5 = "Every tenant has an invoice number 1."
6 = "The tenant is part of the key."
```

```typescript name=invoice-cache.ts
const byNumber = new Map<number, string>();
const byTenant = new Map<string, string>();
const keyOf = (tenant: string, number: number) => `${tenant}:${number}`;

function putIfAbsent<K>(cache: Map<K, string>, key: K, value: string) {
  if (!cache.has(key)) cache.set(key, value);
}

for (const tenant of ["acme", "birch"]) {
  const invoice = `invoice 1 of ${tenant}`;
  putIfAbsent(byNumber, 1, invoice);
  putIfAbsent(byTenant, keyOf(tenant, 1), invoice);
}
console.log(`birch, by number: ${byNumber.get(1)}`);
console.log(`birch, by tenant: ${byTenant.get(keyOf("birch", 1))}`);
```

```output
birch, by number: invoice 1 of acme
birch, by tenant: invoice 1 of birch
```

```notes
11 = "Every tenant has an invoice number 1."
12 = "The tenant is part of the key."
```

```go name=invoice_cache.go
package main

import "fmt"

type key struct {
	tenant string
	number int
}

func main() {
	byNumber := map[int]string{}
	byTenant := map[key]string{}
	for _, tenant := range []string{"acme", "birch"} {
		invoice := "invoice 1 of " + tenant
		if _, found := byNumber[1]; !found {
			byNumber[1] = invoice
		}
		byTenant[key{tenant, 1}] = invoice
	}
	fmt.Println("birch, by number:", byNumber[1])
	fmt.Println("birch, by tenant:", byTenant[key{"birch", 1}])
}
```

```output
birch, by number: invoice 1 of acme
birch, by tenant: invoice 1 of birch
```

```notes
16 = "Every tenant has an invoice number 1."
18 = "The tenant is part of the key."
```

```ruby name=invoice_cache.rb
Key = Data.define(:tenant, :number)

by_number = {}
by_tenant = {}
%w[acme birch].each do |tenant|
  invoice = "invoice 1 of #{tenant}"
  by_number[1] ||= invoice
  by_tenant[Key.new(tenant, 1)] ||= invoice
end

puts "birch, by number: #{by_number[1]}"
puts "birch, by tenant: #{by_tenant[Key.new("birch", 1)]}"
```

```output
birch, by number: invoice 1 of acme
birch, by tenant: invoice 1 of birch
```

```notes
7 = "Every tenant has an invoice number 1."
8 = "The tenant is part of the key."
```

## policy.sql

```sql
ALTER TABLE invoices ENABLE ROW LEVEL SECURITY;

CREATE POLICY one_tenant ON invoices
  USING (tenant_id = current_setting('app.tenant'));

-- at the start of every transaction
BEGIN;
SELECT set_config('app.tenant', 'birch', true);
SELECT number, total FROM invoices;  -- only birch
COMMIT;
```

```notes
4 = "Rows of other tenants do not exist for this query."
8 = "The third argument makes it last only until COMMIT."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-exportacao.log

{{quiz:c2-incident-1}}

# The noisy neighbour

- Tenants that share machines share CPU, connections and queues.
- Limit each one: requests per second, work running at once, storage.
- Watch latency and use per tenant, not only the total.

## idea.md

```md
# One customer, everyone's problem
- A **noisy neighbour** is a tenant whose load slows the others down.
- A **rate limit** bounds how often requests arrive. A **concurrency cap** bounds how many run at once, the bulkhead seen in Resilience, one per tenant.
- With one queue for all, a burst from one tenant goes ahead of everyone. **A queue per tenant**, served in turns, fixes the order (the Job scheduler in System Design uses it).
- Refuse the excess with a clear answer (429), only to the tenant that caused it.
- Without measures per tenant, the total looks fine while one customer suffers.
```

## Turns.java

```java
import java.util.*;

public class Turns {
    public static void main(String[] args) {
        var arrival = new ArrayList<>(Collections.nCopies(100, "acme"));
        arrival.add("birch");
        var queues = new LinkedHashMap<String, Deque<String>>();
        for (var tenant : arrival)
            queues.computeIfAbsent(tenant, t -> new ArrayDeque<>())
                .add(tenant);
        var served = new ArrayList<String>();
        while (served.size() < arrival.size())
            for (var queue : queues.values())
                if (!queue.isEmpty()) served.add(queue.poll());
        System.out.println("one queue:  birch is job "
            + (arrival.indexOf("birch") + 1));
        System.out.println("take turns: birch is job "
            + (served.indexOf("birch") + 1));
    }
}
```

```output
one queue:  birch is job 101
take turns: birch is job 2
```

```notes
6 = "One job of birch arrives behind 100 of acme."
14 = "One job from each tenant, in turn."
```

```kotlin name=turns.kt
fun main() {
    val arrival = MutableList(100) { "acme" }
    arrival.add("birch")
    val queues = linkedMapOf<String, ArrayDeque<String>>()
    for (tenant in arrival)
        queues.getOrPut(tenant) { ArrayDeque() }.add(tenant)
    val served = mutableListOf<String>()
    while (served.size < arrival.size)
        for (queue in queues.values)
            queue.removeFirstOrNull()?.let { served.add(it) }
    println("one queue:  birch is job ${arrival.indexOf("birch") + 1}")
    println("take turns: birch is job ${served.indexOf("birch") + 1}")
}
```

```output
one queue:  birch is job 101
take turns: birch is job 2
```

```notes
3 = "One job of birch arrives behind 100 of acme."
10 = "One job from each tenant, in turn."
```

```python name=turns.py
from collections import deque

arrival = ["acme"] * 100 + ["birch"]
queues: dict[str, deque[str]] = {}
for tenant in arrival:
    queues.setdefault(tenant, deque()).append(tenant)
served: list[str] = []
while len(served) < len(arrival):
    for queue in queues.values():
        if queue:
            served.append(queue.popleft())
print("one queue:  birch is job", arrival.index("birch") + 1)
print("take turns: birch is job", served.index("birch") + 1)
```

```output
one queue:  birch is job 101
take turns: birch is job 2
```

```notes
3 = "One job of birch arrives behind 100 of acme."
9 = "One job from each tenant, in turn."
```

```typescript name=turns.ts
const arrival: string[] = new Array(100).fill("acme");
arrival.push("birch");
const queues = new Map<string, string[]>();
for (const tenant of arrival) {
  const queue = queues.get(tenant) ?? [];
  queues.set(tenant, queue);
  queue.push(tenant);
}
const served: string[] = [];
while (served.length < arrival.length)
  for (const queue of queues.values())
    if (queue.length > 0) served.push(queue.shift()!);
console.log(`one queue:  birch is job ${arrival.indexOf("birch") + 1}`);
console.log(`take turns: birch is job ${served.indexOf("birch") + 1}`);
```

```output
one queue:  birch is job 101
take turns: birch is job 2
```

```notes
2 = "One job of birch arrives behind 100 of acme."
12 = "One job from each tenant, in turn."
```

```go name=turns.go
package main

import (
	"fmt"
	"slices"
)

func main() {
	arrival := append(slices.Repeat([]string{"acme"}, 100), "birch")
	queues := map[string][]string{}
	var order []string // map iteration has no fixed order
	for _, tenant := range arrival {
		if _, found := queues[tenant]; !found {
			order = append(order, tenant)
		}
		queues[tenant] = append(queues[tenant], tenant)
	}
	var served []string
	for len(served) < len(arrival) {
		for _, tenant := range order {
			if queue := queues[tenant]; len(queue) > 0 {
				served = append(served, queue[0])
				queues[tenant] = queue[1:]
			}
		}
	}
	fmt.Println("one queue:  birch is job", slices.Index(arrival, "birch")+1)
	fmt.Println("take turns: birch is job", slices.Index(served, "birch")+1)
}
```

```output
one queue:  birch is job 101
take turns: birch is job 2
```

```notes
9 = "One job of birch arrives behind 100 of acme."
20 = "One job from each tenant, in turn."
```

```ruby name=turns.rb
arrival = Array.new(100, "acme") << "birch"
queues = arrival.group_by(&:itself)

served = []
while served.size < arrival.size
  queues.each_value do |queue|
    served << queue.shift unless queue.empty?
  end
end

puts "one queue:  birch is job #{arrival.index("birch") + 1}"
puts "take turns: birch is job #{served.index("birch") + 1}"
```

```output
one queue:  birch is job 101
take turns: birch is job 2
```

```notes
1 = "One job of birch arrives behind 100 of acme."
7 = "One job from each tenant, in turn."
```

## incidente-fila.log

{{quiz:c3-incident-1}}

# Splitting tenants across shards

- The tenant is often a good shard key.
- A **directory** lets one tenant move alone.

## idea.md

```md
# Who goes where
- Sharding is in Replication, sharding and CAP. Here the key is the tenant.
- **Hash of the tenant id**: nothing to store, but you do not choose where anyone lands.
- **Directory**: a table from tenant to shard, so you choose who goes where.
- A move: copy, pause the tenant's writes, apply changes, point, resume.
- A shard's load is the sum of its tenants' traffic, not their number.
- A tenant bigger than a shard is a case of its own.
```

## Placement.java

```java
import java.util.*;

public class Placement {
    static final Map<String, Integer> traffic =
        Map.of("whale", 900, "acme", 40, "birch", 30, "cobalt", 30);

    static void show(Map<String, Integer> directory) {
        var shards = new TreeMap<Integer, Integer>();
        traffic.forEach((tenant, rps) ->
            shards.merge(directory.get(tenant), rps, Integer::sum));
        System.out.println("requests/s per shard: " + shards);
    }

    public static void main(String[] args) {
        var directory = new HashMap<>(
            Map.of("whale", 1, "acme", 1, "birch", 2, "cobalt", 2));
        show(directory);
        directory.put("acme", 2);
        show(directory);
    }
}
```

```output
requests/s per shard: {1=940, 2=60}
requests/s per shard: {1=900, 2=100}
```

```notes
18 = "The data is copied first; this line only changes the address."
```

```kotlin name=placement.kt
val traffic = mapOf("whale" to 900, "acme" to 40, "birch" to 30, "cobalt" to 30)

fun show(directory: Map<String, Int>) {
    val shards = sortedMapOf<Int, Int>()
    for ((tenant, rps) in traffic)
        shards.merge(directory.getValue(tenant), rps, Int::plus)
    println("requests/s per shard: $shards")
}

fun main() {
    val directory = mutableMapOf("whale" to 1, "acme" to 1, "birch" to 2, "cobalt" to 2)
    show(directory)
    directory["acme"] = 2
    show(directory)
}
```

```output
requests/s per shard: {1=940, 2=60}
requests/s per shard: {1=900, 2=100}
```

```notes
13 = "The data is copied first; this line only changes the address."
```

```python name=placement.py
traffic = {"whale": 900, "acme": 40, "birch": 30, "cobalt": 30}


def show(directory: dict[str, int]) -> None:
    shards: dict[int, int] = {}
    for tenant, rps in traffic.items():
        shard = directory[tenant]
        shards[shard] = shards.get(shard, 0) + rps
    print("requests/s per shard:", dict(sorted(shards.items())))


directory = {"whale": 1, "acme": 1, "birch": 2, "cobalt": 2}
show(directory)
directory["acme"] = 2
show(directory)
```

```output
requests/s per shard: {1: 940, 2: 60}
requests/s per shard: {1: 900, 2: 100}
```

```notes
14 = "The data is copied first; this line only changes the address."
```

```typescript name=placement.ts
const traffic = new Map([
  ["whale", 900], ["acme", 40], ["birch", 30], ["cobalt", 30],
]);

function show(directory: Map<string, number>) {
  const shards = new Map<number, number>();
  for (const [tenant, rps] of traffic) {
    const shard = directory.get(tenant)!;
    shards.set(shard, (shards.get(shard) ?? 0) + rps);
  }
  console.log("requests/s per shard:", shards);
}

const directory = new Map([
  ["whale", 1], ["acme", 1], ["birch", 2], ["cobalt", 2],
]);
show(directory);
directory.set("acme", 2);
show(directory);
```

```output
requests/s per shard: Map(2) { 1 => 940, 2 => 60 }
requests/s per shard: Map(2) { 1 => 900, 2 => 100 }
```

```notes
18 = "The data is copied first; this line only changes the address."
```

```go name=placement.go
package main

import "fmt"

var traffic = map[string]int{"whale": 900, "acme": 40, "birch": 30, "cobalt": 30}

func show(directory map[string]int) {
	shards := map[int]int{}
	for tenant, rps := range traffic {
		shards[directory[tenant]] += rps
	}
	fmt.Println("requests/s per shard:", shards)
}

func main() {
	directory := map[string]int{"whale": 1, "acme": 1, "birch": 2, "cobalt": 2}
	show(directory)
	directory["acme"] = 2
	show(directory)
}
```

```output
requests/s per shard: map[1:940 2:60]
requests/s per shard: map[1:900 2:100]
```

```notes
18 = "The data is copied first; this line only changes the address."
```

```ruby name=placement.rb
TRAFFIC = { "whale" => 900, "acme" => 40, "birch" => 30, "cobalt" => 30 }.freeze

def show(directory)
  shards = Hash.new(0)
  TRAFFIC.each { |tenant, rps| shards[directory.fetch(tenant)] += rps }
  puts "requests/s per shard: #{shards.sort.to_h}"
end

directory = { "whale" => 1, "acme" => 1, "birch" => 2, "cobalt" => 2 }
show(directory)
directory["acme"] = 2
show(directory)
```

```output
requests/s per shard: {1 => 940, 2 => 60}
requests/s per shard: {1 => 900, 2 => 100}
```

```notes
11 = "The data is copied first; this line only changes the address."
```

```panel
kind = "flow"
title = "Moving a tenant"
steps = [
  "copy the rows",
  "pause its writes",
  "apply the changes",
  "point the directory",
  "resume writes",
]
```

## incidente-fatura.log

{{quiz:c4-incident-1}}
