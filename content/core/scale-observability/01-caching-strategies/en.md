+++
title = "Caching strategies"
npc = "Duty Officer Jandira Pico"
hello = [
  "On call, nobody walks down to the turbine for every question.",
  "We write the value down and trust it for a while. The danger is the note expiring at noon sharp.",
]
after = "Now the database needle doesn't peak when the hot key expires."

[techniques.single-flight]
name = "Single-flight on reload"
desc = "When the hot key expires, only one request goes to the database; the others wait for the same result (in Java, the same CompletableFuture)."

[techniques.delete-on-write]
name = "Delete the key on write"
desc = "Write to the database and delete the cache key; rewriting the value lets the older write win the race."

[techniques.negative-cache]
name = "Short negative cache"
desc = "Remember for a short time that the id doesn't exist, or every lookup for it goes through the cache to the database."
+++

# A copy with an expiry date

- Cache-aside: I read the cache; on a miss, I fetch from the database and write with a TTL. The database stays the source of truth.
- The TTL is the longest delay the business accepts; deleting the key on write shortens it.
- The database feels the misses: from a 90% to a 99% hit rate, its load drops 10 times.
- Caffeine is a copy per instance, no network. Redis is one copy, a network trip away.

## ideia.md

```md
# A copy with an expiry date
- **Cache-aside**: the application is in charge. It looks in the cache; found it, it answers (a hit).
- Not found (a **miss**)? It fetches from the database, writes with a **TTL** (Time To Live) and answers.
- The cache only keeps what was already asked for. The database stays the source of truth.
- Price changed? The TTL is the only limit. Or the write **deletes the key**, and the next reader fetches the new price.
- It's the price sheet on the bakery counter: good until noon.
- **The database feels the misses, not the hits.**
```

```notes
3 = "TTL = the longest delay the business accepts, not a magic number."
7 = "At 10,000 reads/s, each extra hit-rate point cuts database load."
```

```panel
kind = "flow"
title = "One read in cache-aside"
steps = [
  "GET product:42",
  "miss",
  "SELECT on the database",
  "SET product:42 ... EX 300",
  "answers",
]
```

```panel
kind = "bars"
title = "10,000 reads/s: what reaches the database"
caption = "Nine points divide the load by ten."
unit = "reads/s"
items = [
  { label = "90% hit rate", value = 1000.0, color = "erro", text = "1,000" },
  { label = "99% hit rate", value = 100.0, color = "ok", text = "100" },
]
```

## CacheAside.java

```java
import java.util.*;

public class CacheAside {
    record Entry(String value, long expiresAt) {}
    static Map<String, Entry> cache = new HashMap<>();
    static String database = "19.90";
    static long now = 0; // "pretend" seconds

    static String read(String id, long ttl) {
        var e = cache.get(id);
        if (e != null && now < e.expiresAt())
            return e.value() + " (cache)";
        cache.put(id, new Entry(database, now + ttl));
        return database + " (database)";
    }

    static void step(long t, String note) {
        now = t;
        System.out.println("t=" + t + "s  "
            + read("42", 60) + note);
    }

    public static void main(String[] args) {
        step(0, "");
        step(10, "");
        database = "21.90"; // nobody deleted the key
        step(30, "  <- stale data");
        step(61, "");
        database = "18.90";
        cache.remove("42"); // the write deletes the key
        step(70, "  <- invalidated");
    }
}
```

```output
t=0s  19.90 (database)
t=10s  19.90 (cache)
t=30s  19.90 (cache)  <- stale data
t=61s  21.90 (database)
t=70s  18.90 (database)  <- invalidated
```

```notes
26 = "The database changed and nobody deleted the key: the TTL is the only limit on stale data."
30 = "Invalidation: the next reader misses and fetches the new value."
```

```python name=cache_aside.py
from typing import NamedTuple


class Entry(NamedTuple):
    value: str
    expires_at: int


cache: dict[str, Entry] = {}
database = {"42": "19.90"}
now = 0  # "pretend" seconds


def read(item_id: str, ttl: int = 60) -> str:
    entry = cache.get(item_id)
    if entry and now < entry.expires_at:
        return f"{entry.value} (cache)"
    value = database[item_id]
    cache[item_id] = Entry(value, now + ttl)
    return f"{value} (database)"


def step(t: int, note: str = "") -> None:
    global now
    now = t
    print(f"t={t}s  {read('42')}{note}")


step(0)
step(10)
database["42"] = "21.90"  # nobody deleted the key
step(30, "  <- stale data")
step(61)
database["42"] = "18.90"
del cache["42"]  # the write deletes the key
step(70, "  <- invalidated")
```

```output
t=0s  19.90 (database)
t=10s  19.90 (cache)
t=30s  19.90 (cache)  <- stale data
t=61s  21.90 (database)
t=70s  18.90 (database)  <- invalidated
```

```notes
31 = "The database changed and nobody deleted the key: the TTL is the only limit on stale data."
35 = "Invalidation: the next reader misses and fetches the new value."
```

```go name=cache_aside.go
package main

import "fmt"

type entry struct {
	value     string
	expiresAt int
}

var (
	cache    = map[string]entry{}
	database = "19.90"
	now      int // "pretend" seconds
)

func read(id string, ttl int) string {
	if e, ok := cache[id]; ok && now < e.expiresAt {
		return e.value + " (cache)"
	}
	cache[id] = entry{database, now + ttl}
	return database + " (database)"
}

func step(t int, note string) {
	now = t
	fmt.Printf("t=%ds  %s%s\n", t, read("42", 60), note)
}

func main() {
	step(0, "")
	step(10, "")
	database = "21.90" // nobody deleted the key
	step(30, "  <- stale data")
	step(61, "")
	database = "18.90"
	delete(cache, "42") // the write deletes the key
	step(70, "  <- invalidated")
}
```

```output
t=0s  19.90 (database)
t=10s  19.90 (cache)
t=30s  19.90 (cache)  <- stale data
t=61s  21.90 (database)
t=70s  18.90 (database)  <- invalidated
```

```notes
32 = "The database changed and nobody deleted the key: the TTL is the only limit on stale data."
36 = "Invalidation: the next reader misses and fetches the new value."
```

```typescript name=cache-aside.ts
type Entry = { value: string; expiresAt: number };

const cache = new Map<string, Entry>();
let database = "19.90";
let now = 0; // "pretend" seconds

function read(id: string, ttl = 60): string {
  const entry = cache.get(id);
  if (entry && now < entry.expiresAt) {
    return `${entry.value} (cache)`;
  }
  cache.set(id, { value: database, expiresAt: now + ttl });
  return `${database} (database)`;
}

function step(t: number, note = ""): void {
  now = t;
  console.log(`t=${t}s  ${read("42")}${note}`);
}

step(0);
step(10);
database = "21.90"; // nobody deleted the key
step(30, "  <- stale data");
step(61);
database = "18.90";
cache.delete("42"); // the write deletes the key
step(70, "  <- invalidated");
```

```output
t=0s  19.90 (database)
t=10s  19.90 (cache)
t=30s  19.90 (cache)  <- stale data
t=61s  21.90 (database)
t=70s  18.90 (database)  <- invalidated
```

```notes
23 = "The database changed and nobody deleted the key: the TTL is the only limit on stale data."
27 = "Invalidation: the next reader misses and fetches the new value."
```

```kotlin name=cacheAside.kt
data class Entry(val value: String, val expiresAt: Int)

val cache = mutableMapOf<String, Entry>()
var database = "19.90"
var now = 0 // "pretend" seconds

fun read(id: String, ttl: Int = 60): String {
    cache[id]?.takeIf { now < it.expiresAt }
        ?.let { return "${it.value} (cache)" }
    cache[id] = Entry(database, now + ttl)
    return "$database (database)"
}

fun step(t: Int, note: String = "") {
    now = t
    println("t=${t}s  ${read("42")}$note")
}

fun main() {
    step(0)
    step(10)
    database = "21.90" // nobody deleted the key
    step(30, "  <- stale data")
    step(61)
    database = "18.90"
    cache.remove("42") // the write deletes the key
    step(70, "  <- invalidated")
}
```

```output
t=0s  19.90 (database)
t=10s  19.90 (cache)
t=30s  19.90 (cache)  <- stale data
t=61s  21.90 (database)
t=70s  18.90 (database)  <- invalidated
```

```notes
22 = "The database changed and nobody deleted the key: the TTL is the only limit on stale data."
26 = "Invalidation: the next reader misses and fetches the new value."
```

```cpp name=cache_aside.cpp
#include <print>
#include <string>
#include <unordered_map>

struct Entry {
    std::string value;
    int expires_at;
};

std::unordered_map<std::string, Entry> cache;
std::string database = "19.90";
int now = 0; // "pretend" seconds

std::string read(const std::string& id, int ttl) {
    if (auto e = cache.find(id); e != cache.end() && now < e->second.expires_at) {
        return e->second.value + " (cache)";
    }
    cache[id] = {database, now + ttl};
    return database + " (database)";
}

void step(int t, const std::string& note = "") {
    now = t;
    std::println("t={}s  {}{}", t, read("42", 60), note);
}

int main() {
    step(0);
    step(10);
    database = "21.90"; // nobody deleted the key
    step(30, "  <- stale data");
    step(61);
    database = "18.90";
    cache.erase("42"); // the write deletes the key
    step(70, "  <- invalidated");
}
```

```output
t=0s  19.90 (database)
t=10s  19.90 (cache)
t=30s  19.90 (cache)  <- stale data
t=61s  21.90 (database)
t=70s  18.90 (database)  <- invalidated
```

```notes
15 = "The database changed and nobody deleted the key: the TTL is the only limit on stale data."
34 = "Invalidation: the next reader misses and fetches the new value."
```

```ruby name=cache_aside.rb
Entry = Struct.new(:value, :expires_at)

class Prices
  attr_reader :cache, :database

  def initialize
    @cache = {}
    @database = { "42" => "19.90" }
  end

  def read(id, now, ttl: 60)
    entry = cache[id]
    return "#{entry.value} (cache)" if entry && now < entry.expires_at

    cache[id] = Entry.new(database[id], now + ttl)
    "#{database[id]} (database)"
  end

  def step(now, note = "")
    puts "t=#{now}s  #{read("42", now)}#{note}"
  end
end

prices = Prices.new
prices.step(0)
prices.step(10)
prices.database["42"] = "21.90" # nobody deleted the key
prices.step(30, "  <- stale data")
prices.step(61)
prices.database["42"] = "18.90"
prices.cache.delete("42") # the write deletes the key
prices.step(70, "  <- invalidated")
```

```output
t=0s  19.90 (database)
t=10s  19.90 (cache)
t=30s  19.90 (cache)  <- stale data
t=61s  21.90 (database)
t=70s  18.90 (database)  <- invalidated
```

```notes
27 = "The database changed and nobody deleted the key: the TTL is the only limit on stale data."
31 = "Invalidation: the next reader misses and fetches the new value."
```

```panel
kind = "table"
title = "Where the cache lives"
header = ["", "Caffeine", "Redis"]
rows = [
  ["Where", "inside the JVM (Java Virtual Machine)", "a separate process"],
  ["Cost", "no network", "one network trip"],
  ["Copies", "one per instance", "a single shared one"],
]
```

## incidente-promocao.log

{{quiz:c1-incident-1}}

# When the hot key expires

- A hot key that expires sends every request to the database: rate × query time. 2,000 req/s × 100 ms = 200 identical queries.
- Single-flight: one recomputes, the others wait. In an instance, a CompletableFuture per key; across instances, SET NX PX.
- Jitter spreads expirations, serving stale trades delay for no peak, and a negative cache blocks nonexistent ids.

## ideia.md

```md
# Stampede: everyone hits the database at once
- The hot key expires or is deleted. Until the 1st reload finishes, **every** request misses.
- The math: **rate × query time**. 2,000 req/s × 100 ms = 200 identical queries.
- **Single-flight**: only one recomputes; the others wait for the same result.
- **Serve stale** while recomputing: seconds of old data instead of a peak.
- **Jitter**: a TTL with random variation, so keys created together don't expire together.
- **Negative cache**: remember for a short time that the id doesn't exist.
```

```notes
4 = "@Cacheable(sync = true) only holds with a local cache (Caffeine). With the default RedisCacheManager, since Spring Data Redis 3.4, it synchronizes nothing."
```

```panel
kind = "table"
title = "Each defense, its problem"
header = ["Defense", "Problem"]
rows = [
  ["single-flight", "many recompute the same key"],
  ["serve stale and recompute", "peak the moment it expires"],
  ["TTL with jitter", "thousands of keys expiring together"],
  ["negative cache", "nonexistent id goes through the cache"],
]
```

## Stampede.java

```java
import java.util.*;

public class Stampede {
    record Entry(String value, long expiresAt) {}
    static final long TTL = 60_000, DATABASE = 100;
    static Map<String, Entry> cache =
        new HashMap<>();
    static Map<String, Long> readyAt =
        new HashMap<>();
    static int queries;

    // simulated clock: t in ms
    static void read(String k, long t, boolean sf) {
        Long p = readyAt.get(k);
        if (p != null && t >= p) { // back from the database
            cache.put(k, new Entry("9.90", p + TTL));
            readyAt.remove(k);
        }
        Entry e = cache.get(k);
        if (e != null && t < e.expiresAt()) return;
        // single-flight: wait for the reload in flight
        if (sf && readyAt.containsKey(k)) return;
        queries++; // goes to the database (100 ms)
        readyAt.putIfAbsent(k, t + DATABASE);
    }

    public static void main(String[] args) {
        for (boolean sf : new boolean[] {false, true}) {
            cache.clear(); readyAt.clear();
            queries = 0;
            // 1,000 req/s; the hot key expired
            for (long t = 0; t < 1000; t++)
                read("storefront", t, sf);
            String mode = sf ? "single-flight"
                : "no protection";
            System.out.println(mode
                + ": database trips = " + queries);
        }
    }
}
```

```output
no protection: database trips = 100
single-flight: database trips = 1
```

```notes
22 = "Whoever arrives during the reload waits, and doesn't go to the database."
23 = "1,000 req/s × 100 ms = 100 trips with no protection."
24 = "With a CompletableFuture per key, ConcurrentHashMap's computeIfAbsent runs the function only if the key is missing: whoever arrives later gets the same future."
```

```python name=stampede.py
import asyncio

queries = 0
in_flight: dict[str, asyncio.Task] = {}


async def query() -> str:
    global queries
    queries += 1
    await asyncio.sleep(0.1)  # the database takes 100 ms
    return "9.90"


async def read(key: str, single_flight: bool) -> str:
    if not single_flight:
        return await query()
    task = in_flight.get(key)
    if task is None:  # first to arrive: starts the reload
        task = asyncio.create_task(query())
        in_flight[key] = task
        task.add_done_callback(lambda _: in_flight.pop(key))
    return await task


async def main() -> None:
    global queries
    for single_flight in (False, True):
        queries = 0
        # the hot key expired: 100 requests before the reload
        await asyncio.gather(
            *(read("storefront", single_flight) for _ in range(100))
        )
        mode = "single-flight" if single_flight else "no protection"
        print(f"{mode}: database trips = {queries}")


asyncio.run(main())
```

```output
no protection: database trips = 100
single-flight: database trips = 1
```

```notes
17 = "No await between get and storing the task, so one event loop needs no lock."
19 = "This covers one process. Across workers and instances, SET NX PX in Redis."
22 = "Later callers await the same task."
```

```go name=stampede.go
package main

import (
	"fmt"
	"sync"
	"sync/atomic"

	"golang.org/x/sync/singleflight"
)

var queries atomic.Int64

// the database answers only when release is closed
func query(release <-chan struct{}) string {
	queries.Add(1)
	<-release
	return "9.90"
}

func main() {
	release := make(chan struct{})
	var wg sync.WaitGroup
	for range 100 { // the hot key expired: 100 requests
		wg.Go(func() { query(release) })
	}
	close(release)
	wg.Wait()
	fmt.Println("no protection: database trips =", queries.Load())

	queries.Store(0)
	release = make(chan struct{})
	var group singleflight.Group
	var replies []<-chan singleflight.Result
	for range 100 {
		ch := group.DoChan("storefront", func() (any, error) {
			return query(release), nil
		})
		replies = append(replies, ch)
	}
	close(release) // the database answers
	for _, ch := range replies {
		<-ch
	}
	fmt.Println("single-flight: database trips =", queries.Load())
}
```

```output
no protection: database trips = 100
single-flight: database trips = 1
```

```notes
24 = "Each request queries on its own."
35 = "DoChan registers before returning; later calls share. One process only."
```

```typescript name=stampede.ts
import { setTimeout as sleep } from "node:timers/promises";

let queries = 0;
const inFlight = new Map<string, Promise<string>>();

async function loadPrice(): Promise<string> {
  queries++;
  await sleep(100); // the database takes 100 ms
  return "9.90";
}

function read(key: string, singleFlight: boolean): Promise<string> {
  if (!singleFlight) return loadPrice();
  let pending = inFlight.get(key);
  if (!pending) { // first to arrive: reloads
    pending = loadPrice().finally(() => inFlight.delete(key));
    inFlight.set(key, pending);
  }
  return pending;
}

for (const singleFlight of [false, true]) {
  queries = 0;
  // the hot key expired: 100 requests before the reload
  await Promise.all(
    Array.from({ length: 100 }, () => read("storefront", singleFlight)),
  );
  const mode = singleFlight ? "single-flight" : "unprotected";
  console.log(`${mode}: database trips = ${queries}`);
}
```

```output
unprotected: database trips = 100
single-flight: database trips = 1
```

```notes
15 = "There is no await between the get and the set: on a single thread, nobody gets in between."
19 = "Later callers get the same promise. It covers one process; across instances, SET NX PX in Redis."
```

```kotlin name=stampede.kt
import kotlinx.coroutines.*

var queries = 0
val inFlight = mutableMapOf<String, Deferred<String>>()

suspend fun query(): String {
    queries++
    delay(100) // the database takes 100 ms
    return "9.90"
}

fun CoroutineScope.read(
    key: String,
    singleFlight: Boolean,
): Deferred<String> {
    if (!singleFlight) return async { query() }
    return inFlight.getOrPut(key) { // first to arrive
        async { query() }.also { reload ->
            reload.invokeOnCompletion { inFlight.remove(key) }
        }
    }
}

fun main() = runBlocking {
    for (singleFlight in listOf(false, true)) {
        queries = 0
        // the hot key expired: 100 requests before the reload
        List(100) { read("window", singleFlight) }.awaitAll()
        val mode =
            if (singleFlight) "single-flight" else "no protection"
        println("$mode: database trips = $queries")
    }
}
```

```output
no protection: database trips = 100
single-flight: database trips = 1
```

```notes
17 = "One thread here (runBlocking). With several, this map is not enough."
28 = "1,000 req/s × 100 ms = 100 trips with no protection."
```

```cpp name=stampede.cpp
#include <atomic>
#include <chrono>
#include <future>
#include <mutex>
#include <print>
#include <string>
#include <unordered_map>
#include <vector>

std::atomic<int> queries = 0;
std::mutex guard;
std::unordered_map<std::string, std::shared_future<std::string>> in_flight;

// the database answers only when release is ready
std::string query(std::shared_future<void> release) {
    ++queries;
    release.wait();
    return "9.90";
}

std::shared_future<std::string> read(const std::string& key, std::shared_future<void> release) {
    std::lock_guard lock(guard);
    auto& flight = in_flight[key];
    if (!flight.valid() || flight.wait_for(std::chrono::seconds(0)) ==
                               std::future_status::ready) { // first to arrive: starts the reload
        flight = std::async(std::launch::async, query, release).share();
    }
    return flight;
}

int main() {
    for (bool single_flight : {false, true}) {
        queries = 0;
        std::promise<void> release;
        auto ready = release.get_future().share();
        std::vector<std::shared_future<std::string>> replies;
        for (int i = 0; i < 100; ++i) { // the hot key expired: 100 requests
            replies.push_back(single_flight ? read("storefront", ready)
                                            : std::async(std::launch::async, query, ready).share());
        }
        release.set_value(); // the database answers
        for (auto& reply : replies) {
            reply.wait();
        }
        const auto mode = single_flight ? "single-flight" : "no protection";
        std::println("{}: database trips = {}", mode, queries.load());
    }
}
```

```output
no protection: database trips = 100
single-flight: database trips = 1
```

```notes
23 = "operator[] leaves an empty future for a new key; the mutex makes checking and starting one step."
41 = "All 100 requests arrive before the database answers."
```

```ruby name=stampede.rb
class Storefront
  attr_reader :queries

  def initialize(single_flight)
    @single_flight = single_flight
    @queries = 0
    @lock = Mutex.new
    @in_flight = {}
  end

  def query
    @lock.synchronize { @queries += 1 }
    sleep 0.5 # the database is slow
    "9.90"
  end

  def read(key)
    return query unless @single_flight

    flight = @lock.synchronize do
      @in_flight[key] ||= Thread.new do
        query
      ensure
        @lock.synchronize { @in_flight.delete(key) }
      end
    end
    flight.value
  end
end

[false, true].each do |single_flight|
  storefront = Storefront.new(single_flight)
  # the hot key expired: 100 requests before the reload
  100.times.map { Thread.new { storefront.read("home") } }.each(&:join)
  mode = single_flight ? "single-flight" : "no protection"
  puts "#{mode}: database trips = #{storefront.queries}"
end
```

```output
no protection: database trips = 100
single-flight: database trips = 1
```

```notes
21 = "Only the first creates the Thread. Concurrent::Map#compute_if_absent does likewise."
24 = "ensure removes it: no permanent cache."
13 = "sleep releases the GVL (Global VM Lock): others miss meanwhile."
```

## incidente-jitter.log

{{quiz:c2-incident-1}}

# Writing without leaving stale data

- On write, I write to the database and delete the key: rewriting the cache lets the older write win.
- With @CacheEvict inside @Transactional, the evict waits for the commit (transactionAware), or a reader rewrites the stale value.
- Write-through writes to both before answering. Write-behind writes only to the cache and loses the queue if it dies: never for money.

## ideia.md

```md
# The read is the same; the write changes
- **Cache-aside + DEL**: writes to the database and deletes the key. The cache just cools down.
- **Write-through**: writes to the cache and the database before answering. Reads always fresh, writes slower.
- **Write-behind**: writes only to the cache; the database gets it later, in a batch. Fast, but the queue vanishes if the cache goes down.
- **Delete > rewrite**: with two writes together, the older one can arrive last and stay until the TTL.
- It's the tab notebook (cache) and the ledger (database).
```

```notes
2 = "DEL doesn't close everything: whoever read the old value before the UPDATE and writes after the DEL leaves it until the TTL. Rare; the TTL is the net."
```

```panel
kind = "table"
title = "Tab notebook and ledger"
header = ["Strategy", "The write waits for", "If the cache goes down", "Good for"]
rows = [
  ["cache-aside + DEL", "the database (2 trips)", "it just cools down", "almost everything"],
  ["write-through", "cache and database", "nothing is lost", "reads that can't be wrong"],
  ["write-behind", "only the cache", "the queue vanishes", "counter, metric"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## incidente-commit.log

{{quiz:c3-incident-1}}

# @Cacheable under the hood

- @Cacheable works through a proxy in front of the bean: a call via this skips it, with no error or warning.
- Zero hits? I check the internal call, then @EnableCaching, method visibility, a stable key and the TTL.
- The fix is to move the method to another bean; a test that counts trips to the repository catches this on day 1.

## CacheProxy.java

```java
import java.lang.reflect.Proxy;
import java.util.HashMap;
import java.util.Map;

public class CacheProxy {
    interface Catalog {
        String price(long id); // @Cacheable
        String cart(long... ids);
    }

    static class CatalogImpl implements Catalog {
        int trips = 0;
        public String price(long id) {
            trips++; // the expensive part: SELECT on the database
            return "R$ " + (10 + id) + ".90";
        }
        public String cart(long... ids) {
            var sb = new StringBuilder();
            for (long id : ids)
                sb.append(this.price(id)).append(" ");
            return sb.toString();
        }
    }

    // what Spring generates: an object in front of the bean
    static Catalog withCache(CatalogImpl target) {
        Map<Object, Object> cache = new HashMap<>();
        return (Catalog) Proxy.newProxyInstance(
            Catalog.class.getClassLoader(),
            new Class<?>[] {Catalog.class},
            (proxy, m, args) -> {
                if (!m.getName().equals("price"))
                    return m.invoke(target, args);
                return cache.computeIfAbsent(args[0],
                    k -> target.price((Long) k));
            });
    }

    public static void main(String[] args) {
        var real = new CatalogImpl();
        var bean = withCache(real); // the injected one
        bean.price(1); bean.price(1); bean.price(1);
        System.out.println("3 outside calls: trips = "
            + real.trips);
        real.trips = 0;
        bean.cart(1, 1, 1);
        System.out.println("cart(1, 1, 1): trips = "
            + real.trips + "  <- via this");
    }
}
```

```output
3 outside calls: trips = 1
cart(1, 1, 1): trips = 3  <- via this
```

```notes
20 = "this is the real object, not the proxy. The proxy is AOP (Aspect-Oriented Programming), and @Transactional is applied by the same mechanism."
28 = "It's what Spring generates: by interface here, by subclass (CGLIB, Code Generation Library) in Boot."
```

```panel
kind = "list"
title = "Zero hits: the order of the check"
items = [
  "Internal call via `this`.",
  "`@EnableCaching` turned on.",
  "`public` method (Spring 6: protected and package-private too; `private` and `final` never).",
  "Key with no mutable or random part.",
  "A `null` value or an exception doesn't write (`disableCachingNullValues`).",
  "TTL and eviction in Redis.",
]
```

## incidente-zero-hits.log

{{quiz:c4-incident-1}}

# @lru_cache under the hood {track=python}

- @lru_cache swaps the function for a wrapper that keeps results in a dict keyed by the arguments, one dict per process.
- In a method, self is one of the arguments. There is no TTL: an entry leaves by maxsize or cache_clear().
- A hit hands back the very object that was stored. I check with cache_info() before trusting the cache.

## shipping.py

```python
from functools import lru_cache


@lru_cache(maxsize=128)
def shipping(zip_code: str, weight: int) -> int:
    print(f"  computing {zip_code} {weight}")
    return 10 + weight


print(shipping("50000", 2))
print(shipping("50000", 2))
print(shipping("50000", weight=2))  # another key
info = shipping.cache_info()
print(f"hits={info.hits} misses={info.misses}")
shipping.cache_clear()
print(f"currsize={shipping.cache_info().currsize}")
```

```output
  computing 50000 2
12
12
  computing 50000 2
12
hits=1 misses=2
currsize=0
```

```notes
4 = "maxsize=128 is also the default: past it, the entry used longest ago leaves. @cache has no limit."
12 = "The key follows the way the call was written: positional and by name are two entries."
```

```panel
kind = "list"
title = "Zero hits: what to check"
items = [
  "The arguments that make up the key.",
  "How long the object in self lives.",
  "How many processes serve the requests.",
]
```

## incident-quote.log

{{quiz:c4-incident-2}}

# Cache wrappers under the hood {track=go}

- Go has no cache annotation: a cache is a type that I write around the call.
- Embedding promotes methods, with no virtual dispatch: Cart still calls the Price of Catalog, never the one in Cached.
- To fix it, the cart receives a small interface, and I hand it the wrapper.
- A wrapper can also be a function that takes a function and returns one of the same type, and wrappers stack.

## cache_wrapper.go

```go
package main

import "fmt"

type Catalog struct {
	trips int
}

func (c *Catalog) Price(id int) string {
	c.trips++ // the expensive part: SELECT on the database
	return fmt.Sprintf("R$ %d.90", 10+id)
}

func (c *Catalog) Cart(ids ...int) []string {
	var lines []string
	for _, id := range ids {
		lines = append(lines, c.Price(id))
	}
	return lines
}

// Cached embeds the catalog and overrides Price
type Cached struct {
	*Catalog
	prices map[int]string
}

func (c Cached) Price(id int) string {
	if p, ok := c.prices[id]; ok {
		return p
	}
	p := c.Catalog.Price(id)
	c.prices[id] = p
	return p
}

func main() {
	inner := &Catalog{}
	cached := Cached{inner, map[int]string{}}
	cached.Price(1)
	cached.Price(1)
	cached.Price(1)
	fmt.Println("3 outside calls: trips =", inner.trips)
	inner.trips = 0
	cached.Cart(1, 1, 1)
	fmt.Println("Cart(1, 1, 1): trips =", inner.trips, " <- inner Price")
}
```

```output
3 outside calls: trips = 1
Cart(1, 1, 1): trips = 3  <- inner Price
```

```notes
24 = "Cached gets Cart from the embedded pointer, so it looks like it inherits."
17 = "Here c is a *Catalog: it knows nothing about Cached, so this call skips the cache."
```

```panel
kind = "list"
title = "Zero hits: what to check"
items = [
  "Which type the caller holds: the wrapper or the inner one.",
  "Which receiver each internal call uses.",
  "Whether the wrapper is built once and shared.",
]
```

## incident-translated-page.log

{{quiz:c4-incident-3}}

# Inside memoize {track=js-ts}

- JS has no built-in cache annotation: memoize is a function that takes a function and returns another, with a Map in a closure, one per process. Only callers of the returned function go through the cache.
- A Map compares keys that are objects by reference, not by content.
- The Map stores exactly what the function returned; the wrapper does not look inside it.
- No TTL and no limit: whoever wants them writes them into the wrapper.

## memoize.ts

```typescript
function memoize<V>(fn: (id: number) => V): (id: number) => V {
  const stored = new Map<number, V>(); // one Map per wrapper
  return (id) => {
    if (!stored.has(id)) stored.set(id, fn(id));
    return stored.get(id)!;
  };
}

let trips = 0;

function price(id: number): string {
  trips++; // the expensive part: SELECT in the database
  return `R$ ${10 + id},90`;
}

const cachedPrice = memoize(price);

function cart(...ids: number[]): string[] {
  return ids.map((id) => price(id));
}

cachedPrice(1);
cachedPrice(1);
cachedPrice(1);
console.log(`3 calls from outside: trips = ${trips}`);
trips = 0;
cart(1, 1, 1);
console.log(`cart(1, 1, 1): trips = ${trips}  <- calls price`);
```

```output
3 calls from outside: trips = 1
cart(1, 1, 1): trips = 3  <- calls price
```

```notes
16 = "cachedPrice is another function: price stays the same."
19 = "This call goes straight to price, bypassing the wrapper."
```

## incident-fee.log

{{quiz:c4-incident-4}}

# Caching by delegation {track=kotlin}

- `by` generates the members the class does not override: each one only forwards the call to the inner object.
- Inside the inner object, this is itself: the internal call does not go through the caching price().
- Call through the wrapper, or also override the member that uses the other.
- A map key is compared by equals and hashCode. A null result deserves care.

## delegatingCache.kt

```kotlin
interface Catalog {
    fun price(id: Int): String
    fun cart(vararg ids: Int): List<String>
}

class DbCatalog : Catalog {
    var trips = 0

    override fun price(id: Int): String {
        trips++ // the expensive part: a database SELECT
        return "R$ ${10 + id},90"
    }

    override fun cart(vararg ids: Int) =
        ids.map { price(it) } // the same as this.price(it)
}

class Cached(private val target: Catalog) : Catalog by target {
    private val prices = mutableMapOf<Int, String>()

    override fun price(id: Int) =
        prices.getOrPut(id) { target.price(id) }
}

fun main() {
    val real = DbCatalog()
    val catalog: Catalog = Cached(real)
    repeat(3) { catalog.price(1) }
    println("3 outside calls: trips = ${real.trips}")
    real.trips = 0
    catalog.cart(1, 1, 1)
    println("cart(1, 1, 1): trips = ${real.trips}  <- via this")
}
```

```output
3 outside calls: trips = 1
cart(1, 1, 1): trips = 3  <- via this
```

```notes
18 = "cart() was not overridden: the compiler generates a forward to target.cart()."
15 = "Here this is the inner object, not the wrapper."
```

```panel
kind = "list"
title = "Zero hits: what to check"
items = [
  "Who calls: from outside, through the wrapper, or from inside, via `this`.",
  "Whether the wrapper overrides the called member or only forwards it.",
  "The key: what the map compares.",
  "A `null` result: what the cache does with it.",
  "TTL and eviction: `mutableMapOf` does neither on its own.",
]
```

## incident-route-fare.log

{{quiz:c4-incident-5}}

# A hand-written cache decorator {track=c-cpp}

- Here the cache is a type derived from the catalog: its price() checks a map before asking the base.
- A non-virtual function is chosen by the static type: code inside the base runs the base version, even on a derived object.
- A map hashes and compares keys as the key type it declares says, not as you read them in a log.
- std::unordered_map never expires or evicts on its own. A test that counts database trips shows what the cache really saves.

## cache_decorator.cpp

```cpp
#include <print>
#include <string>
#include <unordered_map>
#include <vector>

struct Catalog {
    int trips = 0;

    std::string price(int id) {
        ++trips; // the expensive part: SELECT on the database
        return "R$ " + std::to_string(10 + id) + ".90";
    }

    std::vector<std::string> cart(const std::vector<int>& ids) {
        std::vector<std::string> lines;
        for (int id : ids) {
            lines.push_back(price(id));
        }
        return lines;
    }
};

// same name, but Catalog::price is not virtual
struct Cached : Catalog {
    std::unordered_map<int, std::string> prices;

    std::string price(int id) {
        auto [entry, is_new] = prices.try_emplace(id);
        if (is_new) {
            entry->second = Catalog::price(id);
        }
        return entry->second;
    }
};

int main() {
    Cached cached;
    cached.price(1);
    cached.price(1);
    cached.price(1);
    std::println("3 outside calls: trips = {}", cached.trips);
    cached.trips = 0;
    cached.cart({1, 1, 1});
    std::println("cart(1, 1, 1): trips = {}  <- Catalog::price", cached.trips);
}
```

```output
3 outside calls: trips = 1
cart(1, 1, 1): trips = 3  <- Catalog::price
```

```notes
17 = "Here price is Catalog::price: the base knows nothing about the derived one."
28 = "try_emplace inserts only for a new key and says whether it did."
```

```panel
kind = "list"
title = "Zero hits: what to check"
items = [
  "Who calls: from outside, through the cached type, or from inside the base.",
  "Whether the called member is `virtual` and the derived one says `override`.",
  "The key type: what the map compares.",
  "Expiry and eviction: `std::unordered_map` does neither.",
]
```

## incident-shipping.log

{{quiz:c4-incident-6}}

# Who goes through the cache {track=ruby}

- A SimpleDelegator is another object in front: only callers that go through it get what it redefines.
- A prepended module comes before the class in method lookup: a call on self goes through it too, and super reaches the original.
- `||=` computes again when the stored value is nil or false.
- The cache lives in an @ivar: it lasts as long as the object, and each process has its own.

## delegated_cache.rb

```ruby
require "delegate"

class Catalog
  attr_accessor :trips

  def initialize
    @trips = 0
  end

  def price(id)
    @trips += 1 # the expensive part: SELECT in the database
    "R$ #{10 + id}.90"
  end

  def cart(*ids) = ids.map { price(it) }
end

class Cached < SimpleDelegator
  def price(id)
    @prices ||= {}
    @prices[id] ||= __getobj__.price(id)
  end
end

module PriceCache
  def price(id)
    @prices ||= {}
    @prices[id] ||= super
  end
end

class CatalogWithModule < Catalog
  prepend PriceCache
end

[Cached.new(Catalog.new), CatalogWithModule.new].each do |catalog|
  puts catalog.class.name
  3.times { catalog.price(1) }
  puts "  3 calls from outside: trips = #{catalog.trips}"
  catalog.trips = 0
  catalog.cart(2, 2, 2)
  puts "  cart(2, 2, 2): trips = #{catalog.trips}"
end
```

```output
Cached
  3 calls from outside: trips = 1
  cart(2, 2, 2): trips = 3
CatalogWithModule
  3 calls from outside: trips = 1
  cart(2, 2, 2): trips = 1
```

```notes
15 = "Inside Catalog, self is the Catalog itself: the SimpleDelegator is not in the way."
33 = "In CatalogWithModule.ancestors, PriceCache comes before CatalogWithModule and Catalog."
```

```panel
kind = "list"
title = "Zero hits: what to check"
items = [
  "Who calls: from outside, through the wrapper, or from inside, on `self`.",
  "How long the object that holds `@prices` lives.",
  "The type of the key: `1` and `\"1\"` are different keys in a Hash.",
]
```

## incident-hits.log

{{quiz:c4-incident-7}}

# Full memory and the single thread

- Redis comes with no limit and noeviction: for a cache, I set maxmemory and allkeys-lru or allkeys-lfu, and put a TTL on every key.
- LRU loses the hot keys in a scan; LFU resists and forgets gradually.
- One thread runs the commands: each one is atomic, and a slow one (KEYS *) blocks everyone. I use SCAN.
- A cache is an optimization: a cache error becomes a trip to the database, not a 500.

## LruLfuEviction.java

```java
import java.util.*;

public class LruLfuEviction {
    // LRU: accessOrder=true moves the key that was read to the end
    static class Lru<K, V> extends LinkedHashMap<K, V> {
        final int cap;
        final List<K> evicted = new ArrayList<>();
        Lru(int cap) {
            super(16, 0.75f, true);
            this.cap = cap;
        }
        @Override
        protected boolean removeEldestEntry(
                Map.Entry<K, V> eldest) {
            boolean remove = size() > cap;
            if (remove) evicted.add(eldest.getKey());
            return remove;
        }
    }

    // naive LFU: removes the least used
    static class Lfu<K> {
        final int cap;
        final Map<K, Integer> uses =
            new LinkedHashMap<>();
        final List<K> evicted = new ArrayList<>();
        Lfu(int cap) { this.cap = cap; }
        boolean access(K k) {
            if (uses.containsKey(k)) {
                uses.merge(k, 1, Integer::sum);
                return true;
            }
            if (uses.size() == cap) {
                K v = Collections.min(uses.entrySet(),
                    Map.Entry.comparingByValue())
                    .getKey();
                uses.remove(v);
                evicted.add(v);
            }
            uses.put(k, 1);
            return false;
        }
    }

    public static void main(String[] args) {
        // A and B sell the most; a report reads C, D, E, F
        String seq = "A B A B A B C D E F A B";
        var lru = new Lru<String, String>(4);
        var lfu = new Lfu<String>(4);
        int hl = 0, hf = 0;
        for (String k : seq.split(" ")) {
            if (lru.get(k) != null) hl++;
            else lru.put(k, "data of " + k);
            if (lfu.access(k)) hf++;
        }
        System.out.println("LRU: " + hl
            + " hits; evicted " + lru.evicted);
        System.out.println("LFU: " + hf
            + " hits; evicted " + lfu.evicted);
    }
}
```

```output
LRU: 4 hits; evicted [A, B, C, D]
LFU: 6 hits; evicted [C, D]
```

```notes
9 = "true = access order: get moves the key to the end."
13 = "LRU in a few lines: a common question in a coding interview."
```

```python name=lru_lfu_eviction.py
from collections import OrderedDict


class Lru:  # move_to_end marks the key just used
    def __init__(self, cap: int):
        self.cap = cap
        self.data: OrderedDict[str, None] = OrderedDict()
        self.evicted: list[str] = []

    def access(self, key: str) -> bool:
        if key in self.data:
            self.data.move_to_end(key)
            return True
        self.data[key] = None
        if len(self.data) > self.cap:
            oldest, _ = self.data.popitem(last=False)
            self.evicted.append(oldest)
        return False


class Lfu:  # naive: removes the least used
    def __init__(self, cap: int):
        self.cap = cap
        self.uses: dict[str, int] = {}
        self.evicted: list[str] = []

    def access(self, key: str) -> bool:
        if key in self.uses:
            self.uses[key] += 1
            return True
        if len(self.uses) == self.cap:
            victim = min(self.uses, key=self.uses.get)
            del self.uses[victim]
            self.evicted.append(victim)
        self.uses[key] = 1
        return False


# A and B sell the most; a report reads C, D, E, F
seq = "A B A B A B C D E F A B".split()
for name, cache in (("LRU", Lru(4)), ("LFU", Lfu(4))):
    hits = sum(cache.access(k) for k in seq)
    print(f"{name}: {hits} hits; evicted {cache.evicted}")
```

```output
LRU: 4 hits; evicted ['A', 'B', 'C', 'D']
LFU: 6 hits; evicted ['C', 'D']
```

```notes
16 = "last=False takes from the front: the key used longest ago."
32 = "min walks every key, O(n). Fine for a lesson, not for a big cache."
```

```go name=lru_lfu_eviction.go
package main

import (
	"container/list"
	"fmt"
	"slices"
	"strings"
)

// LRU: the front of the list holds the key just used
type lru struct {
	capacity int
	order    *list.List
	items    map[string]*list.Element
	evicted  []string
}

func (c *lru) access(key string) bool {
	if e, ok := c.items[key]; ok {
		c.order.MoveToFront(e)
		return true
	}
	c.items[key] = c.order.PushFront(key)
	if c.order.Len() > c.capacity {
		old := c.order.Remove(c.order.Back()).(string)
		delete(c.items, old)
		c.evicted = append(c.evicted, old)
	}
	return false
}

// naive LFU: removes the least used
type lfu struct {
	capacity int
	keys     []string // arrival order, for ties
	uses     map[string]int
	evicted  []string
}

func (c *lfu) access(key string) bool {
	if _, ok := c.uses[key]; ok {
		c.uses[key]++
		return true
	}
	if len(c.uses) == c.capacity {
		victim := slices.MinFunc(c.keys, func(a, b string) int {
			return c.uses[a] - c.uses[b]
		})
		i := slices.Index(c.keys, victim)
		c.keys = slices.Delete(c.keys, i, i+1)
		delete(c.uses, victim)
		c.evicted = append(c.evicted, victim)
	}
	c.keys = append(c.keys, key)
	c.uses[key] = 1
	return false
}

func main() {
	// A and B sell the most; a report reads C, D, E, F
	seq := strings.Fields("A B A B A B C D E F A B")
	recent := &lru{capacity: 4, order: list.New(),
		items: map[string]*list.Element{}}
	frequent := &lfu{capacity: 4, uses: map[string]int{}}
	hitsRecent, hitsFrequent := 0, 0
	for _, k := range seq {
		if recent.access(k) {
			hitsRecent++
		}
		if frequent.access(k) {
			hitsFrequent++
		}
	}
	fmt.Println("LRU:", hitsRecent, "hits; evicted", recent.evicted)
	fmt.Println("LFU:", hitsFrequent, "hits; evicted", frequent.evicted)
}
```

```output
LRU: 4 hits; evicted [A B C D]
LFU: 6 hits; evicted [C D]
```

```notes
20 = "The key just used goes to the front; the back of the list is what LRU removes."
46 = "MinFunc walks every key, O(n). Fine for a lesson, not for a big cache."
```

```typescript name=lru-lfu-eviction.ts
class Lru { // a Map keeps insertion order
  readonly data = new Map<string, true>();
  readonly evicted: string[] = [];
  readonly capacity: number;
  constructor(capacity: number) { this.capacity = capacity; }

  access(key: string): boolean {
    const found = this.data.delete(key);
    this.data.set(key, true); // back to the end
    if (this.data.size > this.capacity) {
      const [oldest] = this.data.keys();
      this.data.delete(oldest!);
      this.evicted.push(oldest!);
    }
    return found;
  }
}

class Lfu { // naive: removes the least used
  readonly uses = new Map<string, number>();
  readonly evicted: string[] = [];
  readonly capacity: number;
  constructor(capacity: number) { this.capacity = capacity; }

  access(key: string): boolean {
    const uses = this.uses.get(key);
    if (uses !== undefined) {
      this.uses.set(key, uses + 1);
      return true;
    }
    if (this.uses.size === this.capacity) {
      const [victim] = [...this.uses].sort((a, b) => a[1] - b[1])[0]!;
      this.uses.delete(victim);
      this.evicted.push(victim);
    }
    this.uses.set(key, 1);
    return false;
  }
}

// A and B sell more; a report reads C, D, E, F
const seq = "A B A B A B C D E F A B".split(" ");
for (const [name, cache] of [["LRU", new Lru(4)], ["LFU", new Lfu(4)]] as const) {
  const hits = seq.filter((key) => cache.access(key)).length;
  console.log(`${name}: ${hits} hits; evicted [${cache.evicted.join(", ")}]`);
}
```

```output
LRU: 4 hits; evicted [A, B, C, D]
LFU: 6 hits; evicted [C, D]
```

```notes
9 = "Deleting and setting again moves the key to the end: a Map keeps insertion order."
32 = "The sort copies and orders every key. Fine for the lesson, not for a large cache."
```

```kotlin name=lruLfuEviction.kt
// LRU: accessOrder = true moves the key just read to the end
class Lru(private val cap: Int) :
    LinkedHashMap<String, Unit>(16, 0.75f, true) {
    val evicted = mutableListOf<String>()

    fun access(key: String): Boolean {
        if (get(key) != null) return true
        put(key, Unit)
        return false
    }

    override fun removeEldestEntry(
        eldest: MutableMap.MutableEntry<String, Unit>,
    ) = (size > cap).also { if (it) evicted += eldest.key }
}

// naive LFU: drops the least used
class Lfu(private val cap: Int) {
    private val uses = mutableMapOf<String, Int>()
    val evicted = mutableListOf<String>()

    fun access(key: String): Boolean {
        uses[key]?.let {
            uses[key] = it + 1
            return true
        }
        if (uses.size == cap) {
            val victim = uses.minBy { it.value }.key
            uses -= victim
            evicted += victim
        }
        uses[key] = 1
        return false
    }
}

fun main() {
    // A and B sell the most; a report reads C, D, E, F
    val sequence = "A B A B A B C D E F A B".split(" ")
    val lru = Lru(4)
    val lfu = Lfu(4)
    val lruHits = sequence.count { lru.access(it) }
    val lfuHits = sequence.count { lfu.access(it) }
    println("LRU: $lruHits hits; evicted ${lru.evicted}")
    println("LFU: $lfuHits hits; evicted ${lfu.evicted}")
}
```

```output
LRU: 4 hits; evicted [A, B, C, D]
LFU: 6 hits; evicted [C, D]
```

```notes
3 = "true = access order: get moves the key to the end."
14 = "LRU in a few lines: a common question in a coding interview."
```

```cpp name=lru_lfu_eviction.cpp
#include <algorithm>
#include <cstddef>
#include <list>
#include <print>
#include <string_view>
#include <unordered_map>
#include <vector>

struct Lru { // the front of the list is the key just used
    std::size_t capacity;
    std::list<char> order{};
    std::unordered_map<char, std::list<char>::iterator> where{};
    std::vector<char> evicted{};

    bool access(char key) {
        if (auto it = where.find(key); it != where.end()) {
            order.splice(order.begin(), order, it->second);
            return true;
        }
        order.push_front(key);
        where[key] = order.begin();
        if (order.size() > capacity) {
            evicted.push_back(order.back());
            where.erase(order.back());
            order.pop_back();
        }
        return false;
    }
};

struct Use {
    char key;
    int count;
};

struct Lfu { // naive: removes the least used
    std::size_t capacity;
    std::vector<Use> uses{}; // arrival order, for ties
    std::vector<char> evicted{};

    bool access(char key) {
        if (auto it = std::ranges::find(uses, key, &Use::key); it != uses.end()) {
            ++it->count;
            return true;
        }
        if (uses.size() == capacity) {
            auto victim = std::ranges::min_element(uses, {}, &Use::count);
            evicted.push_back(victim->key);
            uses.erase(victim);
        }
        uses.push_back({key, 1});
        return false;
    }
};

int main() {
    // A and B sell the most; a report reads C, D, E, F
    constexpr std::string_view sequence = "ABABABCDEFAB";
    Lru lru{.capacity = 4};
    Lfu lfu{.capacity = 4};
    int lru_hits = 0;
    int lfu_hits = 0;
    for (char key : sequence) {
        lru_hits += lru.access(key);
        lfu_hits += lfu.access(key);
    }
    std::println("LRU: {} hits; evicted {}", lru_hits, lru.evicted);
    std::println("LFU: {} hits; evicted {}", lfu_hits, lfu.evicted);
}
```

```output
LRU: 4 hits; evicted ['A', 'B', 'C', 'D']
LFU: 6 hits; evicted ['C', 'D']
```

```notes
17 = "splice moves the node to the front without copying, and the stored iterator stays valid."
47 = "min_element returns the first smallest: among equal counts, the oldest arrival leaves."
```

```ruby name=lru_lfu_eviction.rb
class Lru
  attr_reader :evicted

  def initialize(cap)
    @cap = cap
    @data = {} # Hash keeps insertion order
    @evicted = []
  end

  def access(key)
    hit = @data.delete(key)
    @data[key] = true # back to the end
    @evicted << @data.shift.first if @data.size > @cap
    hit
  end
end

# Naive LFU: drops the least used
class Lfu
  attr_reader :evicted

  def initialize(cap)
    @cap = cap
    @uses = {}
    @evicted = []
  end

  def access(key)
    hit = @uses.key?(key)
    if !hit && @uses.size == @cap
      victim, = @uses.min_by { |_, times| times }
      @uses.delete(victim)
      @evicted << victim
    end
    @uses[key] = @uses.fetch(key, 0) + 1
    hit
  end
end

# A and B sell the most; a report reads C, D, E, F
sequence = "A B A B A B C D E F A B".split
{ "LRU" => Lru.new(4), "LFU" => Lfu.new(4) }.each do |name, cache|
  hits = sequence.count { cache.access(it) }
  puts "#{name}: #{hits} hits; evicted #{cache.evicted.join(", ")}"
end
```

```output
LRU: 4 hits; evicted A, B, C, D
LFU: 6 hits; evicted C, D
```

```notes
11 = "Deleting and inserting again moves the read key to the end of the Hash order."
13 = "shift removes the oldest pair: LRU from what Hash already guarantees."
```

```panel
kind = "table"
title = "A cache redis.conf"
caption = "Redis's LRU (Least Recently Used) is approximate: it samples 5 keys and removes the oldest."
header = ["Line", "Effect"]
rows = [
  ["`maxmemory 2gb`", "sets the limit (the default is no limit)"],
  ["`maxmemory-policy allkeys-lfu`", "removes the least used (LFU, Least Frequently Used)"],
  ["`volatile-*`", "only removes keys with a TTL"],
  ["no policy: `noeviction`", "the default: at the limit, it refuses writes with an error"],
]
```

```panel
kind = "text"
title = "The single thread"
lines = [
  "One thread runs the commands, one at a time: each one is atomic with no lock.",
  "A slow command blocks every client. `KEYS *` scans the whole database; `SCAN` walks in chunks.",
]
```

## incidente-oom.log

{{quiz:c5-incident-1}}

# Going deeper: what the interviewer digs into

- Lock across instances: SET NX PX with a token; the release checks the token in one atomic operation on the server.
- A lock with a lifetime serves efficiency; for correctness, a fencing token or the database enforcing it.
- Caffeine in front of Redis multiplies the copies: short local TTL, and pub/sub only as a notice.
- In Redis Cluster a key lives on a single node: a hot key doesn't scale with more nodes.

## lock.md

```md
# Lock in Redis: three pieces
- `SET lock:k <token> NX PX 10000`.
- **NX**: only one wins. **PX**: lets go by itself if the owner dies. **Token**: a UUID (Universally Unique Identifier) says who took it.
- Releasing with a plain `DEL` deletes someone else's lock. `GET` + `DEL` on the client leaves a window.
- The lifetime is the limit: a 15 s GC (Garbage Collector) pause goes past the 10 s, and two become owners.
- Recomputing a cache: double work. Charging a batch: needs a **fencing token** or the database enforcing it.
```

```notes
4 = "Redis 8.4: DELEX lock:k IFEQ token. Valkey 9: DELIFEQ lock:k token. Before them, a Lua script."
```

```panel
kind = "flow"
title = "The fencing token blocks the old owner"
caption = "Redlock (majority of 5 nodes) doesn't give a fencing token; the debate is in Consistency and consensus."
steps = [
  "A takes the lock (token 33)",
  "A stalls for 15 s",
  "the 10 s lock expires",
  "B takes it (token 34)",
  "A wakes up and writes",
]
```

## incidente-replica.log

{{quiz:c6-incident-1}}

## incidente-chave-quente.log

{{quiz:c6-incident-2}}
