+++
title = "Scaling: vertical, horizontal and stateless"
npc = "Dispatcher Conceição Carga"
hello = [
  "Seven o'clock peak. Everybody yells: switch on another turbine!",
  "But if the transmission line is just one, a new turbine only heats up.",
]
after = "Before switching on another turbine, check how much the line can take."

[techniques.littles-law]
name = "Little's Law"
desc = "In use at the same time = arrival rate × time each one takes; an instance's throughput is sized by this calculation."

[techniques.pods-times-pool]
name = "Pods times pool"
desc = "The sum of instances × pool must fit in max_connections minus the reserved ones; the autoscaling ceiling comes from the database."

[techniques.amdahl-ceiling]
name = "Amdahl's ceiling"
desc = "With a serial fraction s, the maximum gain is 1/s, no matter how many machines you add; shrink what they all fight over."
+++

# Where the queue forms

- Vertical is a bigger machine: no code changes, but with a ceiling and a single point of failure. Horizontal is identical copies, and it requires a stateless instance.
- Little's Law: in use = arrival × time. 800 req/s × 50 ms = 40 connections.
- An instance delivers the smaller of CPU and pool. More copies only help if they multiply the saturated layer.

## ideia.md

```md
# More machines, the same bottleneck
- Burger joint: four grill cooks don't help with **a single cashier**. Look where the queue forms.
- **Vertical**: a bigger machine, with more **CPU** (Central Processing Unit) and memory. Doesn't change code.
- **Horizontal**: identical copies behind a load balancer. Database, cache and queue receive the sum of all of them.
- **Little's Law**: in use = arrival × time. 800 req/s × 50 ms = 40 connections.
- Practical order: application horizontal; database vertical, then index, cache and replica. Sharding last.
```

```notes
5 = "Each connection is reused 20 times per second: that's why the calculation multiplies, not divides."
```

```panel
kind = "table"
title = "Vertical or horizontal"
header = ["", "Vertical", "Horizontal"]
rows = [
  ["Cost", "grows faster than capacity", "linear"],
  ["Ceiling", "there is a machine bigger than all", "no practical ceiling"],
  ["Failure", "single point", "tolerates losing one"],
  ["Requires", "nothing", "stateless instance"],
]
```

## Little.java

```java
import java.util.Locale;

public class Little {
    public static void main(String[] args) {
        var us = Locale.US;
        double lambda = 800; // req/s
        double w = 0.050;    // s holding the connection
        System.out.printf(us, "connections in use: %.0f%n",
            lambda * w);

        int cores = 2;
        double cpuPerReq = 0.020; // 20 ms of CPU
        int pool = 10;
        double cpu = cores / cpuPerReq;
        double connections = pool / w;
        System.out.printf(us,
            "instance CPU: %.0f req/s%n", cpu);
        System.out.printf(us,
            "instance pool: %.0f req/s%n", connections);
        System.out.printf(us,
            "the instance delivers: %.0f req/s"
            + " (limit: %s)%n",
            Math.min(cpu, connections),
            cpu < connections ? "CPU" : "pool");
    }
}
```

```output
connections in use: 40
instance CPU: 100 req/s
instance pool: 200 req/s
the instance delivers: 100 req/s (limit: CPU)
```

```notes
9 = "L = λ × W: items in progress = arrival rate × time each one takes."
15 = "L ÷ W: a pool of 10 at 50 ms handles at most 200 req/s. The instance delivers the smaller number."
```

```python name=little.py
arrival = 800  # req/s
hold = 0.050  # s holding the connection
print(f"connections in use: {arrival * hold:.0f}")

cores = 2  # one worker process per core
cpu_per_req = 0.020  # 20 ms of CPU
pool = 10  # connections of the whole instance
cpu = cores / cpu_per_req
connections = pool / hold
limit = "CPU" if cpu < connections else "pool"
print(f"instance CPU: {cpu:.0f} req/s")
print(f"instance pool: {connections:.0f} req/s")
print(
    f"the instance delivers: {min(cpu, connections):.0f} req/s"
    f" (limit: {limit})"
)
```

```output
connections in use: 40
instance CPU: 100 req/s
instance pool: 200 req/s
the instance delivers: 100 req/s (limit: CPU)
```

```notes
3 = "L = λ × W: items in progress = arrival rate × time each one takes."
9 = "L ÷ W: a pool of 10 at 50 ms handles at most 200 req/s. The instance delivers the smaller number."
```

```go name=little.go
package main

import "fmt"

func main() {
	lambda := 800.0 // req/s
	w := 0.050      // s holding the connection
	fmt.Printf("connections in use: %.0f\n", lambda*w)

	cores := 2.0
	cpuPerReq := 0.020 // 20 ms of CPU
	pool := 10.0
	cpu := cores / cpuPerReq
	connections := pool / w
	limit := "pool"
	if cpu < connections {
		limit = "CPU"
	}
	fmt.Printf("instance CPU: %.0f req/s\n", cpu)
	fmt.Printf("instance pool: %.0f req/s\n", connections)
	fmt.Printf("the instance delivers: %.0f req/s (limit: %s)\n",
		min(cpu, connections), limit)
}
```

```output
connections in use: 40
instance CPU: 100 req/s
instance pool: 200 req/s
the instance delivers: 100 req/s (limit: CPU)
```

```notes
8 = "L = λ × W: items in progress = arrival rate × time each one takes."
14 = "L ÷ W: a pool of 10 at 50 ms handles at most 200 req/s. The instance delivers the smaller number."
```

```typescript name=little.ts
const lambda = 800; // req/s
const w = 0.050; // s holding the connection
console.log(`connections in use: ${(lambda * w).toFixed(0)}`);

const cores = 2;
const cpuPerReq = 0.020; // 20 ms of CPU
const pool = 10;
const cpu = cores / cpuPerReq;
const connections = pool / w;
console.log(`instance CPU: ${cpu.toFixed(0)} req/s`);
console.log(`instance pool: ${connections.toFixed(0)} req/s`);
const limit = cpu < connections ? "CPU" : "pool";
console.log(
  `the instance delivers: ${Math.min(cpu, connections).toFixed(0)} req/s (limit: ${limit})`,
);
```

```output
connections in use: 40
instance CPU: 100 req/s
instance pool: 200 req/s
the instance delivers: 100 req/s (limit: CPU)
```

```notes
3 = "L = λ × W: items in progress = arrival rate × time of each one."
9 = "L ÷ W: a pool of 10 at 50 ms serves at most 200 req/s. The instance delivers the smaller number."
```

```kotlin name=little.kt
import java.util.Locale

fun main() {
    val us = Locale.US
    val lambda = 800.0 // req/s
    val w = 0.050      // s holding the connection
    println("connections in use: %.0f".format(us, lambda * w))

    val cores = 2
    val cpuPerReq = 0.020 // 20 ms of CPU
    val pool = 10
    val cpu = cores / cpuPerReq
    val connections = pool / w
    println("instance CPU: %.0f req/s".format(us, cpu))
    println("instance pool: %.0f req/s".format(us, connections))
    val limit = if (cpu < connections) "CPU" else "pool"
    println("the instance delivers: %.0f req/s (limit: %s)"
        .format(us, minOf(cpu, connections), limit))
}
```

```output
connections in use: 40
instance CPU: 100 req/s
instance pool: 200 req/s
the instance delivers: 100 req/s (limit: CPU)
```

```notes
7 = "L = λ × W: items in progress = arrival rate × time each one takes."
13 = "L ÷ W: a pool of 10 at 50 ms handles at most 200 req/s. The instance delivers the smaller number."
```

```cpp name=little.cpp
#include <algorithm>
#include <print>

int main() {
    double arrival = 800; // req/s
    double hold = 0.050;  // s holding the connection
    std::println("connections in use: {:.0f}", arrival * hold);

    int cores = 2;
    double cpu_per_req = 0.020; // 20 ms of CPU
    int pool = 10;
    double cpu = cores / cpu_per_req;
    double connections = pool / hold;
    std::println("instance CPU: {:.0f} req/s", cpu);
    std::println("instance pool: {:.0f} req/s", connections);
    std::println("the instance delivers: {:.0f} req/s (limit: {})", std::min(cpu, connections),
                 cpu < connections ? "CPU" : "pool");
}
```

```output
connections in use: 40
instance CPU: 100 req/s
instance pool: 200 req/s
the instance delivers: 100 req/s (limit: CPU)
```

```notes
7 = "L = λ × W: items in progress = arrival rate × time each one takes."
13 = "L ÷ W: a pool of 10 at 50 ms handles at most 200 req/s. The instance delivers the smaller number."
```

```ruby name=little.rb
rate = 800 # req/s
hold = 0.050 # s holding the connection
puts "connections in use: #{(rate * hold).round}"

workers = 2 # Puma processes, one per core
cpu_per_req = 0.020 # 20 ms of CPU
pool = 10 # 2 workers x 5 connections
cpu = workers / cpu_per_req
connections = pool / hold
puts "instance CPU: #{cpu.round} req/s"
puts "instance pool: #{connections.round} req/s"
limit = cpu < connections ? "CPU" : "pool"
delivers = [cpu, connections].min.round
puts "the instance delivers: #{delivers} req/s (limit: #{limit})"
```

```output
connections in use: 40
instance CPU: 100 req/s
instance pool: 200 req/s
the instance delivers: 100 req/s (limit: CPU)
```

```notes
3 = "L = λ × W: items in flight = arrival rate × time each one takes."
9 = "L ÷ W: a pool of 10 at 50 ms takes at most 200 req/s. The instance delivers the lower number."
```

## incidente-black-friday.log

{{quiz:c1-incident-1}}

# The sum of the connections

- The pool is per instance and doesn't know about the others: N instances × pool all reach the same database.
- Of PostgreSQL's max_connections 100, 3 belong to the superuser: 97 remain. 10 × 10 no longer fit.
- Ceiling: (maxReplicas + extra pods from the rolling update) × pool + Flyway and jobs ≤ 97. It comes from the database, not from the cluster.
- To fit more: a smaller pool or PgBouncer.

## ideia.md

```md
# The pool is per instance; the database is one
- Each instance opens **its own** pool to the same database. Nobody shares anything on their own.
- Default `max_connections` is 100 in PostgreSQL, 3 for the superuser: **97** are left.
- 10 instances × pool 10 = 100: from the 11th on, the instance starts without a connection.
- The **HPA** (Horizontal Pod Autoscaler) has a ceiling that comes from the database.
- To fit more pods: a smaller pool in each one, or a **PgBouncer** in front, which reuses a few real database connections for many clients.
```

```notes
4 = "Raising max_connections to 1000 costs memory and context switching: each PostgreSQL connection is a process."
```

```panel
kind = "text"
title = "The calculation in YAML"
caption = "The ceiling comes from the database, not from the cluster."
lines = [
  "`hikari.maximum-pool-size: 5` (the default is 10)",
  "`hikari.connection-timeout: 2000` (the default is 30000)",
  "`maxReplicas: 14`: (14 + 4 from maxSurge) × 5 = 90 ≤ 97 - headroom",
]
```

## PodsVsDatabase.java

```java
public class PodsVsDatabase {
    static void test(int n, int pool) {
        int free = 100 - 3; // 3 belong to the superuser
        int requested = n * pool;
        int missing = Math.max(0, requested - free);
        System.out.println(n + " inst. x pool " + pool
            + " ask for " + requested + ", missing " + missing);
    }

    public static void main(String[] args) {
        for (int n : new int[] {8, 10, 12})
            test(n, 10); // HikariCP default
        test(12, 5);     // smaller pool
    }
}
```

```output
8 inst. x pool 10 ask for 80, missing 0
10 inst. x pool 10 ask for 100, missing 3
12 inst. x pool 10 ask for 120, missing 23
12 inst. x pool 5 ask for 60, missing 0
```

```notes
3 = "The 10th instance gets 7 of the pool's 10 connections (3 missing); from the 11th on, none at all."
```

```python name=pods_vs_database.py
def check(processes: int, per_process: int) -> None:
    free = 100 - 3  # 3 belong to the superuser
    requested = processes * per_process
    missing = max(0, requested - free)
    print(
        f"{processes} processes x {per_process} ask for "
        f"{requested}, missing {missing}"
    )


# SQLAlchemy: pool_size=5 + max_overflow=10
for n in (6, 7, 10):
    check(n, 5 + 10)
check(10, 5 + 0)  # max_overflow=0
```

```output
6 processes x 15 ask for 90, missing 0
7 processes x 15 ask for 105, missing 8
10 processes x 15 ask for 150, missing 53
10 processes x 5 ask for 50, missing 0
```

```notes
12 = "Defaults: pool_size 5 plus max_overflow 10, per process."
13 = "The 7th process no longer fits: 105 against 97."
```

```go name=pods_vs_database.go
package main

import "fmt"

func check(n, pool int) {
	free := 100 - 3 // 3 belong to the superuser
	requested := n * pool
	missing := max(0, requested-free)
	fmt.Printf("%d inst. x pool %d ask for %d, missing %d\n",
		n, pool, requested, missing)
}

// pgxpool without pool_max_conns: the greater of 4 and the CPUs
func defaultPool(cpus int) int {
	return max(4, cpus)
}

func main() {
	for _, cpus := range []int{2, 8, 16} {
		check(12, defaultPool(cpus))
	}
	check(12, 5) // pool_max_conns=5
}
```

```output
12 inst. x pool 4 ask for 48, missing 0
12 inst. x pool 8 ask for 96, missing 0
12 inst. x pool 16 ask for 192, missing 95
12 inst. x pool 5 ask for 60, missing 0
```

```notes
15 = "The default pgxpool size grows with the node. database/sql: SetMaxOpenConns and SetMaxIdleConns are different limits."
20 = "The same deploy fits or not by node."
```

```typescript name=pods-vs-database.ts
const FREE = 100 - 3; // 3 belong to the superuser

function check(n: number, max = 10): void { // 10: pg's default
  const requested = n * max;
  const missing = Math.max(0, requested - FREE);
  console.log(`${n} inst. x pool ${max} ask for ${requested}, missing ${missing}`);
}

for (const n of [8, 10, 12]) check(n);
check(12, 5); // smaller pool: new Pool({ max: 5 })
```

```output
8 inst. x pool 10 ask for 80, missing 0
10 inst. x pool 10 ask for 100, missing 3
12 inst. x pool 10 ask for 120, missing 23
12 inst. x pool 5 ask for 60, missing 0
```

```notes
3 = "The pg pool uses max 10 when nobody sets it."
9 = "The 10th instance gets 7 of its pool's 10 connections (3 missing); from the 11th on, none at all."
```

```kotlin name=podsVsDatabase.kt
fun test(n: Int, pool: Int) {
    val free = 100 - 3 // 3 belong to the superuser
    val requested = n * pool
    val missing = (requested - free).coerceAtLeast(0)
    println("$n inst. x pool $pool ask for $requested, missing $missing")
}

fun main() {
    for (n in listOf(8, 10, 12))
        test(n, pool = 10) // HikariCP default
    test(12, pool = 5)     // smaller pool
}
```

```output
8 inst. x pool 10 ask for 80, missing 0
10 inst. x pool 10 ask for 100, missing 3
12 inst. x pool 10 ask for 120, missing 23
12 inst. x pool 5 ask for 60, missing 0
```

```notes
9 = "The 10th instance gets 7 of the pool's 10 connections (3 missing); from the 11th on, none at all."
```

```cpp name=pods_vs_database.cpp
#include <algorithm>
#include <print>

void check(int n, int pool) {
    int free_slots = 100 - 3; // 3 belong to the superuser
    int requested = n * pool;
    int missing = std::max(0, requested - free_slots);
    std::println("{} inst. x pool {} ask for {}, missing {}", n, pool, requested, missing);
}

int main() {
    // libpq has no pool: the size is the one your server opens
    for (int n : {8, 10, 12}) {
        check(n, 10);
    }
    check(12, 5); // smaller pool
}
```

```output
8 inst. x pool 10 ask for 80, missing 0
10 inst. x pool 10 ask for 100, missing 3
12 inst. x pool 10 ask for 120, missing 23
12 inst. x pool 5 ask for 60, missing 0
```

```notes
7 = "The 10th instance gets 7 of the pool's 10 connections (3 missing); from the 11th on, none at all."
```

```ruby name=pods_on_database.rb
FREE = 100 - 3 # 3 belong to the superuser

def check(pods, workers, pool)
  wanted = pods * workers * pool
  missing = [0, wanted - FREE].max
  puts "#{pods} pods x #{workers} worker#{"s" if workers > 1} x pool #{pool} " \
       "want #{wanted}, missing #{missing}"
end

[8, 10, 12].each { check(it, 2, 5) } # pool 5: the default
check(12, 1, 5) # one worker per pod
```

```output
8 pods x 2 workers x pool 5 want 80, missing 0
10 pods x 2 workers x pool 5 want 100, missing 3
12 pods x 2 workers x pool 5 want 120, missing 23
12 pods x 1 worker x pool 5 want 60, missing 0
```

```notes
4 = "In Puma each worker is a process with its own pool: multiply pods, workers and max_connections."
11 = "With one worker per pod, the same 12 pods fit."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-rollout.log

{{quiz:c2-incident-1}}

# Any instance serves

- Stateless: the instance keeps nothing between requests that another one needs. The state lives outside.
- Tomcat's HttpSession sits in memory. Sticky session only picks the destination and hides the problem until the instance goes down.
- Hidden state brings down more: local cache, file on disk, @Scheduled, rate limit and counter in memory.
- With Spring Session, only what goes through setAttribute is sent to Redis.

## ideia.md

```md
# Any instance serves any request
- Waiter with a notepad: the table is stuck with him. Ticket on the kitchen board: any waiter serves it.
- **Stateless**: the instance keeps nothing between requests that another one needs.
- The state lives outside: database, Redis, object storage or a token on the client.
- **Sticky session** only picks the destination: it **hides, doesn't solve**.
```

```notes
4 = "In Spring, Spring Session moves the HttpSession to Redis. With the default save-mode (on-set-attribute), only what goes through setAttribute is written there."
```

```panel
kind = "table"
title = "Hidden state"
header = ["State", "With N instances", "Where to put it"]
rows = [
  ["local cache", "each instance has its own version", "short TTL (Time To Live) or Redis"],
  ["file on disk", "upload on app-2, download on app-3: 404", "S3 (Simple Storage Service)"],
  ["@Scheduled", "the job runs on all of them at the same time", "distributed lock (ShedLock)"],
  ["rate limit in memory", "100 per minute becomes 100 per instance", "counter in Redis"],
  ["counter in memory", "two orders with the same number", "database sequence or UUID (Universally Unique Identifier)"],
]
```

## Cart.java

```java
import java.util.*;

public class Cart {
    static String[] app = {"app-1", "app-2", "app-3"};
    static boolean[] up = {true, true, true};
    static List<Map<String, List<String>>> local =
        List.of(new HashMap<>(), new HashMap<>(),
                new HashMap<>());
    static Map<String, List<String>> redis =
        new HashMap<>();
    static int next = 0, pinned = -1;

    // mode: 0 = memory, 1 = sticky, 2 = Redis
    static int pick(int mode) {
        if (mode == 1 && pinned >= 0 && up[pinned])
            return pinned; // only picks the destination
        int i;
        do {
            i = next;
            next = (next + 1) % 3;
        } while (!up[i]);
        if (mode == 1) pinned = i;
        return i;
    }

    static void add(int mode, String item) {
        int i = pick(mode);
        var store = mode == 2 ? redis : local.get(i);
        var c = store.computeIfAbsent("SESSION=8f3a",
            k -> new ArrayList<>());
        c.add(item);
        System.out.println("POST " + item + " -> "
            + app[i] + "  cart: " + c);
    }

    public static void main(String[] args) {
        String[] names = {"in memory, round robin",
            "in memory, sticky session",
            "external (Redis), round robin"};
        for (int mode = 0; mode < 3; mode++) {
            local.forEach(Map::clear);
            redis.clear();
            up = new boolean[] {true, true, true};
            next = 0; pinned = -1;
            System.out.println("== session "
                + names[mode]);
            add(mode, "coffee");
            add(mode, "filter");
            add(mode, "mug");
            up[0] = false;
            System.out.println("   app-1 went down");
            add(mode, "grinder");
        }
    }
}
```

```output
== session in memory, round robin
POST coffee -> app-1  cart: [coffee]
POST filter -> app-2  cart: [filter]
POST mug -> app-3  cart: [mug]
   app-1 went down
POST grinder -> app-2  cart: [filter, grinder]
== session in memory, sticky session
POST coffee -> app-1  cart: [coffee]
POST filter -> app-1  cart: [coffee, filter]
POST mug -> app-1  cart: [coffee, filter, mug]
   app-1 went down
POST grinder -> app-2  cart: [grinder]
== session external (Redis), round robin
POST coffee -> app-1  cart: [coffee]
POST filter -> app-2  cart: [coffee, filter]
POST mug -> app-3  cart: [coffee, filter, mug]
   app-1 went down
POST grinder -> app-2  cart: [coffee, filter, mug, grinder]
```

```notes
16 = "Sticky only picks the destination, it doesn't copy the session."
28 = "In Redis mode they all read the same place: the cart survives the failure."
```

```python name=cart.py
APPS = ["app-1", "app-2", "app-3"]
SESSION = "SESSION=8f3a"


class Cluster:
    def __init__(self, mode: str):
        self.mode = mode  # "memory", "sticky" or "redis"
        self.up = [True, True, True]
        self.local: list[dict] = [{}, {}, {}]
        self.redis: dict = {}
        self.next = 0
        self.pinned = None

    def pick(self) -> int:
        if self.pinned is not None and self.up[self.pinned]:
            return self.pinned  # only picks the destination
        while True:
            i, self.next = self.next, (self.next + 1) % 3
            if self.up[i]:
                break
        if self.mode == "sticky":
            self.pinned = i
        return i

    def add(self, item: str) -> None:
        i = self.pick()
        store = self.redis if self.mode == "redis" else self.local[i]
        store[SESSION] = store.get(SESSION, ()) + (item,)
        print(f"POST {item} -> {APPS[i]}  cart: {list(store[SESSION])}")


for mode, title in (
    ("memory", "in memory, round robin"),
    ("sticky", "in memory, sticky session"),
    ("redis", "external (Redis), round robin"),
):
    cluster = Cluster(mode)
    print(f"== session {title}")
    for item in ("coffee", "filter", "mug"):
        cluster.add(item)
    cluster.up[0] = False
    print("   app-1 went down")
    cluster.add("grinder")
```

```output
== session in memory, round robin
POST coffee -> app-1  cart: ['coffee']
POST filter -> app-2  cart: ['filter']
POST mug -> app-3  cart: ['mug']
   app-1 went down
POST grinder -> app-2  cart: ['filter', 'grinder']
== session in memory, sticky session
POST coffee -> app-1  cart: ['coffee']
POST filter -> app-1  cart: ['coffee', 'filter']
POST mug -> app-1  cart: ['coffee', 'filter', 'mug']
   app-1 went down
POST grinder -> app-2  cart: ['grinder']
== session external (Redis), round robin
POST coffee -> app-1  cart: ['coffee']
POST filter -> app-2  cart: ['coffee', 'filter']
POST mug -> app-3  cart: ['coffee', 'filter', 'mug']
   app-1 went down
POST grinder -> app-2  cart: ['coffee', 'filter', 'mug', 'grinder']
```

```notes
16 = "Sticky only picks the destination, it doesn't copy the session."
27 = "In Redis mode they all read the same place: the cart survives the failure."
```

```go name=cart.go
package main

import "fmt"

type cluster struct {
	mode   string // "memory", "sticky" or "redis"
	up     [3]bool
	local  [3][]string // one cart per instance
	redis  []string    // one cart for all
	next   int
	pinned int
}

func (c *cluster) pick() int {
	if c.pinned >= 0 && c.up[c.pinned] {
		return c.pinned // only picks the destination
	}
	for {
		i := c.next
		c.next = (c.next + 1) % 3
		if c.up[i] {
			if c.mode == "sticky" {
				c.pinned = i
			}
			return i
		}
	}
}

func (c *cluster) add(item string) {
	i := c.pick()
	store := &c.local[i]
	if c.mode == "redis" {
		store = &c.redis
	}
	*store = append(*store, item)
	fmt.Printf("POST %s -> app-%d  cart: %v\n", item, i+1, *store)
}

func main() {
	modes := [][2]string{
		{"memory", "in memory, round robin"},
		{"sticky", "in memory, sticky session"},
		{"redis", "external (Redis), round robin"},
	}
	for _, m := range modes {
		c := &cluster{mode: m[0], up: [3]bool{true, true, true}, pinned: -1}
		fmt.Println("== session", m[1])
		for _, item := range []string{"coffee", "filter", "mug"} {
			c.add(item)
		}
		c.up[0] = false
		fmt.Println("   app-1 went down")
		c.add("grinder")
	}
}
```

```output
== session in memory, round robin
POST coffee -> app-1  cart: [coffee]
POST filter -> app-2  cart: [filter]
POST mug -> app-3  cart: [mug]
   app-1 went down
POST grinder -> app-2  cart: [filter grinder]
== session in memory, sticky session
POST coffee -> app-1  cart: [coffee]
POST filter -> app-1  cart: [coffee filter]
POST mug -> app-1  cart: [coffee filter mug]
   app-1 went down
POST grinder -> app-2  cart: [grinder]
== session external (Redis), round robin
POST coffee -> app-1  cart: [coffee]
POST filter -> app-2  cart: [coffee filter]
POST mug -> app-3  cart: [coffee filter mug]
   app-1 went down
POST grinder -> app-2  cart: [coffee filter mug grinder]
```

```notes
16 = "Sticky only picks the destination, it doesn't copy the session."
34 = "In Redis mode they all read the same place: the cart survives the failure."
```

```typescript name=cart.ts
type Carts = Map<string, string[]>;

const app = ["app-1", "app-2", "app-3"];
const local: Carts[] = app.map(() => new Map());
const redis: Carts = new Map();
let up = [true, true, true];
let next = 0;
let pinned = -1;

// mode: 0 = memory, 1 = sticky, 2 = Redis
function pick(mode: number): number {
  if (mode === 1 && pinned >= 0 && up[pinned]) return pinned; // only the target
  let i: number;
  do {
    i = next;
    next = (next + 1) % 3;
  } while (!up[i]);
  if (mode === 1) pinned = i;
  return i;
}

function add(mode: number, item: string): void {
  const i = pick(mode);
  const where = mode === 2 ? redis : local[i]!;
  const cart = where.get("SESSION=8f3a") ?? [];
  cart.push(item);
  where.set("SESSION=8f3a", cart);
  console.log(`POST ${item} -> ${app[i]}  cart: [${cart.join(", ")}]`);
}

const names = [
  "in memory, round robin",
  "in memory, sticky session",
  "external (Redis), round robin",
];
for (const [mode, name] of names.entries()) {
  for (const carts of [...local, redis]) carts.clear();
  up = [true, true, true];
  next = 0;
  pinned = -1;
  console.log(`== session ${name}`);
  add(mode, "coffee");
  add(mode, "filter");
  add(mode, "mug");
  up[0] = false;
  console.log("   app-1 went down");
  add(mode, "grinder");
}
```

```output
== session in memory, round robin
POST coffee -> app-1  cart: [coffee]
POST filter -> app-2  cart: [filter]
POST mug -> app-3  cart: [mug]
   app-1 went down
POST grinder -> app-2  cart: [filter, grinder]
== session in memory, sticky session
POST coffee -> app-1  cart: [coffee]
POST filter -> app-1  cart: [coffee, filter]
POST mug -> app-1  cart: [coffee, filter, mug]
   app-1 went down
POST grinder -> app-2  cart: [grinder]
== session external (Redis), round robin
POST coffee -> app-1  cart: [coffee]
POST filter -> app-2  cart: [coffee, filter]
POST mug -> app-3  cart: [coffee, filter, mug]
   app-1 went down
POST grinder -> app-2  cart: [coffee, filter, mug, grinder]
```

```notes
12 = "Sticky only picks the target; it does not copy the session."
24 = "In Redis mode every instance reads the same place: the cart survives the crash."
```

```kotlin name=cart.kt
val apps = listOf("app-1", "app-2", "app-3")
val up = MutableList(3) { true }
val local = List(3) { mutableMapOf<String, MutableList<String>>() }
val redis = mutableMapOf<String, MutableList<String>>()
var next = 0
var pinned: Int? = null

enum class Mode { MEMORY, STICKY, REDIS }

fun pick(mode: Mode): Int {
    // only picks the destination
    pinned?.takeIf { mode == Mode.STICKY && up[it] }
        ?.let { return it }
    var i: Int
    do {
        i = next
        next = (next + 1) % 3
    } while (!up[i])
    if (mode == Mode.STICKY) pinned = i
    return i
}

fun add(mode: Mode, item: String) {
    val i = pick(mode)
    val store = if (mode == Mode.REDIS) redis else local[i]
    val c = store.getOrPut("SESSION=8f3a") { mutableListOf() }
    c += item
    println("POST $item -> ${apps[i]}  cart: $c")
}

fun main() {
    val names = listOf("in memory, round robin",
        "in memory, sticky session",
        "external (Redis), round robin")
    for (mode in Mode.entries) {
        local.forEach { it.clear() }
        redis.clear()
        up.fill(true)
        next = 0
        pinned = null
        println("== session ${names[mode.ordinal]}")
        add(mode, "coffee")
        add(mode, "filter")
        add(mode, "mug")
        up[0] = false
        println("   app-1 went down")
        add(mode, "grinder")
    }
}
```

```output
== session in memory, round robin
POST coffee -> app-1  cart: [coffee]
POST filter -> app-2  cart: [filter]
POST mug -> app-3  cart: [mug]
   app-1 went down
POST grinder -> app-2  cart: [filter, grinder]
== session in memory, sticky session
POST coffee -> app-1  cart: [coffee]
POST filter -> app-1  cart: [coffee, filter]
POST mug -> app-1  cart: [coffee, filter, mug]
   app-1 went down
POST grinder -> app-2  cart: [grinder]
== session external (Redis), round robin
POST coffee -> app-1  cart: [coffee]
POST filter -> app-2  cart: [coffee, filter]
POST mug -> app-3  cart: [coffee, filter, mug]
   app-1 went down
POST grinder -> app-2  cart: [coffee, filter, mug, grinder]
```

```notes
13 = "Sticky only picks the destination, it doesn't copy the session."
25 = "In Redis mode they all read the same place: the cart survives the failure."
```

```cpp name=cart.cpp
#include <array>
#include <cstddef>
#include <optional>
#include <print>
#include <string>
#include <vector>

struct Cluster {
    std::string mode; // "memory", "sticky" or "redis"
    std::array<bool, 3> up{true, true, true};
    std::array<std::vector<std::string>, 3> local{}; // one cart per instance
    std::vector<std::string> redis{};                // one cart for all
    std::size_t next = 0;
    std::optional<std::size_t> pinned{};

    std::size_t pick() {
        if (pinned && up[*pinned]) {
            return *pinned; // only picks the destination
        }
        while (true) {
            std::size_t i = next;
            next = (next + 1) % 3;
            if (up[i]) {
                if (mode == "sticky") {
                    pinned = i;
                }
                return i;
            }
        }
    }

    void add(const std::string& item) {
        std::size_t i = pick();
        auto& cart = mode == "redis" ? redis : local[i];
        cart.push_back(item);
        std::println("POST {} -> app-{}  cart: {}", item, i + 1, cart);
    }
};

int main() {
    const std::array<std::array<std::string, 2>, 3> modes{{
        {"memory", "in memory, round robin"},
        {"sticky", "in memory, sticky session"},
        {"redis", "external (Redis), round robin"},
    }};
    for (const auto& [mode, title] : modes) {
        Cluster cluster{.mode = mode};
        std::println("== session {}", title);
        for (const auto& item : {"coffee", "filter", "mug"}) {
            cluster.add(item);
        }
        cluster.up[0] = false;
        std::println("   app-1 went down");
        cluster.add("grinder");
    }
}
```

```output
== session in memory, round robin
POST coffee -> app-1  cart: ["coffee"]
POST filter -> app-2  cart: ["filter"]
POST mug -> app-3  cart: ["mug"]
   app-1 went down
POST grinder -> app-2  cart: ["filter", "grinder"]
== session in memory, sticky session
POST coffee -> app-1  cart: ["coffee"]
POST filter -> app-1  cart: ["coffee", "filter"]
POST mug -> app-1  cart: ["coffee", "filter", "mug"]
   app-1 went down
POST grinder -> app-2  cart: ["grinder"]
== session external (Redis), round robin
POST coffee -> app-1  cart: ["coffee"]
POST filter -> app-2  cart: ["coffee", "filter"]
POST mug -> app-3  cart: ["coffee", "filter", "mug"]
   app-1 went down
POST grinder -> app-2  cart: ["coffee", "filter", "mug", "grinder"]
```

```notes
18 = "Sticky only picks the destination, it doesn't copy the session."
34 = "In Redis mode they all read the same place: the cart survives the failure."
```

```ruby name=cart.rb
class Balancer
  APPS = %w[app-1 app-2 app-3].freeze

  def initialize(mode)
    @mode = mode # :memory, :sticky or :redis
    @local = Array.new(3) { {} }
    @redis = {}
    @up = [true, true, true]
    @next = 0
    @pinned = nil
  end

  def add(item)
    i = choose
    store = @mode == :redis ? @redis : @local[i]
    cart = store["session:8f3a"] ||= []
    cart << item
    puts "POST #{item} -> #{APPS[i]}  cart: #{cart.join(", ")}"
  end

  def kill(index)
    @up[index] = false
    puts "   #{APPS[index]} went down"
  end

  private

  def choose
    # sticky only picks the destination
    return @pinned if @mode == :sticky && @pinned && @up[@pinned]

    i = @next
    i = (i + 1) % 3 until @up[i]
    @next = (i + 1) % 3
    @pinned = i if @mode == :sticky
    i
  end
end

{ memory: "in memory, round robin",
  sticky: "in memory, sticky session",
  redis: "external (Redis), round robin" }.each do |mode, name|
  puts "== session #{name}"
  balancer = Balancer.new(mode)
  %w[coffee filter mug].each { balancer.add(it) }
  balancer.kill(0)
  balancer.add("grinder")
end
```

```output
== session in memory, round robin
POST coffee -> app-1  cart: coffee
POST filter -> app-2  cart: filter
POST mug -> app-3  cart: mug
   app-1 went down
POST grinder -> app-2  cart: filter, grinder
== session in memory, sticky session
POST coffee -> app-1  cart: coffee
POST filter -> app-1  cart: coffee, filter
POST mug -> app-1  cart: coffee, filter, mug
   app-1 went down
POST grinder -> app-2  cart: grinder
== session external (Redis), round robin
POST coffee -> app-1  cart: coffee
POST filter -> app-2  cart: coffee, filter
POST mug -> app-3  cart: coffee, filter, mug
   app-1 went down
POST grinder -> app-2  cart: coffee, filter, mug, grinder
```

```notes
30 = "Sticky only picks the destination; it does not copy the session."
15 = "In Redis mode they all read the same place: the cart survives the crash."
```

## armadilha.java

{{quiz:c3-trap-1}}

## incidente-upload.log

{{quiz:c3-incident-1}}

# The part that doesn't scale

- Amdahl: with parallel fraction p, the gain is 1 / ((1 - p) + p / N). The ceiling is 1 / (1 - p): 5% serial never goes past 20x.
- The serial part is what all the instances fight over: a hot row, a global lock, a single write primary.
- To scale further, I shrink the serial part: I partition, enqueue, and read from replicas and from cache.

## ideia.md

```md
# The single elevator
- Moving house with 10 friends: carrying boxes gets 10x faster. But there is only one elevator.
- **Amdahl's Law**: with parallel fraction p, the gain with N machines is 1 / ((1 - p) + p / N).
- With N infinite, the ceiling is 1 / (1 - p): **5% serial never goes past 20x**.
- The serial part is what they all fight over: a hot row, a global lock, a single write primary, a single queue consumer.
- To scale further, **shrink the serial part**.
```

```notes
3 = "Gunther's Universal Scalability Law adds the cost of coordination: the curve can go down."
```

```panel
kind = "bars"
title = "Gain with 95% parallel"
caption = "Ceiling: 20x."
unit = "x"
items = [
  { label = "N=2", value = 1.9, color = "ok", text = "1.90x" },
  { label = "N=4", value = 3.48, color = "ok", text = "3.48x" },
  { label = "N=8", value = 5.93, color = "ok", text = "5.93x" },
  { label = "N=16", value = 9.14, color = "acento", text = "9.14x" },
  { label = "N=64", value = 15.42, color = "acento", text = "15.42x" },
  { label = "N=1024", value = 19.64, color = "erro", text = "19.64x" },
]
```

## Amdahl.java

```java
import java.util.Locale;

public class Amdahl {
    public static void main(String[] args) {
        var us = Locale.US;
        double p = 0.95; // 95% parallelizes, 5% is serial
        for (int n : new int[] {16, 1024})
            System.out.printf(us, "N=%d: %.2fx%n", n,
                1 / ((1 - p) + p / n));
        System.out.printf(us, "ceiling: %.0fx%n",
            1 / (1 - p));
    }
}
```

```output
N=16: 9.14x
N=1024: 19.64x
ceiling: 20x
```

```notes
10 = "64 times more machines than 16 yield only double: the serial part rules."
```

```python name=amdahl.py
p = 0.95  # 95% parallelizes, 5% is serial
for n in (16, 1024):
    gain = 1 / ((1 - p) + p / n)
    print(f"N={n}: {gain:.2f}x")
print(f"ceiling: {1 / (1 - p):.0f}x")
```

```output
N=16: 9.14x
N=1024: 19.64x
ceiling: 20x
```

```notes
2 = "64 times more machines than 16 yield only double: the serial part rules."
```

```go name=amdahl.go
package main

import "fmt"

func main() {
	p := 0.95 // 95% parallelizes, 5% is serial
	for _, n := range []float64{16, 1024} {
		gain := 1 / ((1 - p) + p/n)
		fmt.Printf("N=%.0f: %.2fx\n", n, gain)
	}
	fmt.Printf("ceiling: %.0fx\n", 1/(1-p))
}
```

```output
N=16: 9.14x
N=1024: 19.64x
ceiling: 20x
```

```notes
8 = "64 times more machines than 16 yield only double: the serial part rules."
```

```typescript name=amdahl.ts
const p = 0.95; // 95% parallelizes, 5% is serial

for (const n of [16, 1024]) {
  const gain = 1 / ((1 - p) + p / n);
  console.log(`N=${n}: ${gain.toFixed(2)}x`);
}
console.log(`ceiling: ${(1 / (1 - p)).toFixed(0)}x`);
```

```output
N=16: 9.14x
N=1024: 19.64x
ceiling: 20x
```

```notes
3 = "64 times more machines than 16 yield only about double: the serial part rules."
```

```kotlin name=amdahl.kt
import java.util.Locale

fun main() {
    val us = Locale.US
    val p = 0.95 // 95% parallelizes, 5% is serial
    for (n in listOf(16, 1024))
        println("N=%d: %.2fx".format(us, n, 1 / ((1 - p) + p / n)))
    println("ceiling: %.0fx".format(us, 1 / (1 - p)))
}
```

```output
N=16: 9.14x
N=1024: 19.64x
ceiling: 20x
```

```notes
6 = "64 times more machines than 16 yield only double: the serial part rules."
```

```cpp name=amdahl.cpp
#include <print>

int main() {
    double p = 0.95; // 95% parallelizes, 5% is serial
    for (int n : {16, 1024}) {
        double gain = 1 / ((1 - p) + p / n);
        std::println("N={}: {:.2f}x", n, gain);
    }
    std::println("ceiling: {:.0f}x", 1 / (1 - p));
}
```

```output
N=16: 9.14x
N=1024: 19.64x
ceiling: 20x
```

```notes
6 = "64 times more machines than 16 yield only double: the serial part rules."
```

```ruby name=amdahl.rb
p = 0.95 # 95% runs in parallel, 5% is serial

[16, 1024].each do |n|
  gain = 1 / ((1 - p) + (p / n))
  puts "N=#{n}: #{format("%.2f", gain)}x"
end
puts "ceiling: #{(1 / (1 - p)).round}x"
```

```output
N=16: 9.14x
N=1024: 19.64x
ceiling: 20x
```

```notes
3 = "64 times more machines than 16 only double the gain: the serial part rules."
```

## incidente-linha-quente.log

{{quiz:c4-incident-1}}

# Going deeper: what the interviewer digs into

- The HPA decides in seconds, but the new pod only helps after a minute or more: headroom or a metric that rises before CPU.
- Flapping is stopped in the behavior: stabilization window and policies on scale-down.
- A Kafka consumer scales by lag; maxReplicas above the partitions creates idle consumers.
- PgBouncer in transaction mode breaks PgJDBC's named prepared statement.

## sinais.md

```md
# The autoscaling signals
- The new pod only helps after it is scheduled, pulls the image, starts the **JVM** (Java Virtual Machine), passes readiness and warms up the **JIT** (Just-In-Time): a minute or more. Meanwhile, the old ones hold alone: that's why you leave headroom, with a higher `minReplicas` or a lower CPU target.
- **Flapping**: removes a pod, adds a pod. The `scaleDown` stabilization window (300 s) and the policies hold it back. Scale-up stays fast.
- A Kafka consumer scales by **lag**, not by CPU, with **KEDA** (Kubernetes Event-driven Autoscaling).
- `maxReplicas` above the number of partitions creates idle consumers.
```

```notes
2 = "The startup CPU enters the average and asks for more pods. JEP (JDK Enhancement Proposal) 483, in Java 24, shortens startup."
```

```panel
kind = "text"
title = "The HPA behavior"
caption = "Up at once, down slowly."
lines = [
  "`scaleDown.stabilizationWindowSeconds: 300`",
  "`scaleDown.policies: 1 pod per 60 s`",
  "`scaleUp.stabilizationWindowSeconds: 0`",
]
```

## incidente-hpa.log

{{quiz:c5-incident-1}}

## incidente-pgbouncer.log

{{quiz:c5-incident-2}}
