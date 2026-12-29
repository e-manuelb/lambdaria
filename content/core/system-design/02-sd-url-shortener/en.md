+++
title = "URL shortener"
npc = "Building Manager Wanderley Portaria"
hello = [
  "In this building nobody memorizes an address. They memorize the room number.",
  "A bakery ticket never repeats. Want to see how I hand out the numbers?",
]
after = "Take your roll of a thousand tickets. You don't have to call me for every visitor."

[techniques.base62-ranges]
name = "Base62 counter in ranges"
desc = "A unique id becomes base62 text, and each instance reserves 1,000 ids per trip to the sequence: it never collides and doesn't hit the network for every link."

[techniques.redirect-302]
name = "302, not 301"
desc = "With 302, by default, every visit goes through the server: you can count clicks, expire and change the target. A browser may keep a 301."

[techniques.queued-clicks]
name = "Queue the click, don't wait"
desc = "The click's send to Kafka may wait only a few ms (in the Java client, max.block.ms, default 60 s) and drops the click on failure; writing to the database before the 302 multiplies writes by 100."
+++

# The short code: a counter, not a hash

- I don't derive the code from the URL: a unique id becomes base62, and seven characters give 3.5 trillion codes.
- A truncated hash collides much sooner than it looks: collisions ≈ n² ÷ 2N.
- Each instance reserves a range of 1,000 ids, and a counter code is predictable.

## ideia.md

```md
# Counter, not hash
Reads are 100:1. The challenge is generating codes that never collide.
- A truncated **hash** of the **URL** (Uniform Resource Locator), like **MD5** (Message-Digest Algorithm 5): no coordination, but it collides early.
- **Counter + base62**: a unique id becomes text in 0-9, a-z, A-Z. It never collides.
- Each instance reserves a **range** of 1,000 ids: one trip to the database per range.
Careful: a counter code is guessable.
```

```notes
3 = "Birthday paradox: what grows is the pairs. Expected collisions ≈ n² ÷ 2N, with n links and N possible codes."
4 = "Base62 has no +, / or =, unlike base64."
6 = "A short code is not a password: a private target needs a login, and an unpredictable code comes from a secure random generator with a uniqueness check."
```

```panel
kind = "table"
title = "How to generate the code"
header = ["Strategy", "Collision", "Coordination", "Predictable?"]
rows = [
  ["truncated hash", "grows with n²", "none; every write queries the database", "no"],
  ["counter + ranges", "never", "one trip per range", "yes"],
  ["pre-generated keys", "solved beforehand", "a key service", "no"],
  ["Snowflake (64 bits)", "never", "only the machine id", "partly; 11 characters"],
]
```

## Base62.java

```java
public class Base62 {
    static final String A = "0123456789"
        + "abcdefghijklmnopqrstuvwxyz"
        + "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

    static String encode(long n) {
        var sb = new StringBuilder();
        do {
            sb.append(A.charAt((int) (n % 62)));
            n /= 62;
        } while (n > 0);
        return sb.reverse().toString();
    }

    static long sequence = 1; // SEQUENCE in the database
    static long reserve(int size) {
        long start = sequence;  // 1 trip to the database
        sequence += size;
        return start;
    }

    public static void main(String[] args) {
        for (long id : new long[]{61, 62, 1_000_000})
            System.out.println(id + " -> "
                + encode(id));
        long a = reserve(1000);
        long b = reserve(1000);
        System.out.println("api-1: " + a + " to "
            + (a + 999) + ", no network");
        System.out.println("api-2: " + b + " to "
            + (b + 999) + ", no network");
        System.out.println("62^7 = "
            + (long) Math.pow(62, 7));
    }
}
```

```output
61 -> Z
62 -> 10
1000000 -> 4c92
api-1: 1 to 1000, no network
api-2: 1001 to 2000, no network
62^7 = 3521614606208
```

```notes
9 = "The remainder of the division is the least significant digit and comes out first: that's why the reverse."
16 = "In JPA (Jakarta Persistence API) it's the @SequenceGenerator's allocationSize. A restart leaves gaps: on a link, it doesn't matter."
```

```python name=base62.py
from string import ascii_lowercase, ascii_uppercase, digits

A = digits + ascii_lowercase + ascii_uppercase


def encode(n: int) -> str:
    out = []
    while True:
        n, rest = divmod(n, 62)
        out.append(A[rest])
        if n == 0:
            return "".join(reversed(out))


sequence = 1  # SEQUENCE in the database


def reserve(size: int) -> range:
    global sequence
    start = sequence  # 1 trip to the database
    sequence += size
    return range(start, sequence)


for n in (61, 62, 1_000_000):
    print(f"{n} -> {encode(n)}")
a = reserve(1000)
b = reserve(1000)
print(f"api-1: {a[0]} to {a[-1]}, no network")
print(f"api-2: {b[0]} to {b[-1]}, no network")
print(f"62^7 = {62**7}")
```

```output
61 -> Z
62 -> 10
1000000 -> 4c92
api-1: 1 to 1000, no network
api-2: 1001 to 2000, no network
62^7 = 3521614606208
```

```notes
9 = "The remainder of the division is the least significant digit and comes out first."
21 = "In Postgres, a SEQUENCE with INCREMENT BY 1000 hands out one range per nextval. Gaps don't matter."
```

```kotlin name=base62.kt
const val A = "0123456789" +
    "abcdefghijklmnopqrstuvwxyz" +
    "ABCDEFGHIJKLMNOPQRSTUVWXYZ"

fun encode(id: Long): String {
    val sb = StringBuilder()
    var n = id
    do {
        sb.insert(0, A[(n % 62).toInt()])
        n /= 62
    } while (n > 0)
    return sb.toString()
}

var sequence = 1L // SEQUENCE in the database

// 1 trip to the database
fun reserve(size: Int): LongRange {
    val start = sequence
    sequence += size
    return start until sequence
}

fun main() {
    for (id in listOf(61L, 62L, 1_000_000L))
        println("$id -> ${encode(id)}")
    val a = reserve(1000)
    val b = reserve(1000)
    println("api-1: ${a.first} to ${a.last}, no network")
    println("api-2: ${b.first} to ${b.last}, no network")
    println("62^7 = ${(1..7).fold(1L) { p, _ -> p * 62 }}")
}
```

```output
61 -> Z
62 -> 10
1000000 -> 4c92
api-1: 1 to 1000, no network
api-2: 1001 to 2000, no network
62^7 = 3521614606208
```

```notes
9 = "The remainder of the division is the least significant digit and comes out first."
21 = "In JPA (Jakarta Persistence API) it's the @SequenceGenerator's allocationSize. A restart leaves gaps: on a link, it doesn't matter."
```

```go name=base62.go
package main

import (
	"fmt"
	"slices"
)

const alphabet = "0123456789" +
	"abcdefghijklmnopqrstuvwxyz" +
	"ABCDEFGHIJKLMNOPQRSTUVWXYZ"

func encode(n int64) string {
	var b []byte
	for {
		b = append(b, alphabet[n%62])
		n /= 62
		if n == 0 {
			break
		}
	}
	slices.Reverse(b)
	return string(b)
}

var sequence int64 = 1 // SEQUENCE in the database

func reserve(size int64) int64 {
	start := sequence // 1 trip to the database
	sequence += size
	return start
}

func main() {
	for _, id := range []int64{61, 62, 1_000_000} {
		fmt.Println(id, "->", encode(id))
	}
	a := reserve(1000)
	b := reserve(1000)
	fmt.Printf("api-1: %d to %d, no network\n", a, a+999)
	fmt.Printf("api-2: %d to %d, no network\n", b, b+999)
	total := int64(1)
	for range 7 {
		total *= 62
	}
	fmt.Println("62^7 =", total)
}
```

```output
61 -> Z
62 -> 10
1000000 -> 4c92
api-1: 1 to 1000, no network
api-2: 1001 to 2000, no network
62^7 = 3521614606208
```

```notes
15 = "The remainder of the division is the least significant digit and comes out first: that's why slices.Reverse."
27 = "In Postgres, a SEQUENCE with INCREMENT BY 1000 gives one range per nextval. Gaps don't matter."
```

```typescript name=base62.ts
const A = "0123456789" +
  "abcdefghijklmnopqrstuvwxyz" +
  "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

function encode(n: number): string {
  const out: string[] = [];
  do {
    out.push(A.charAt(n % 62));
    n = Math.floor(n / 62);
  } while (n > 0);
  return out.reverse().join("");
}

let sequence = 1; // SEQUENCE in the database
function reserve(size: number) {
  const start = sequence; // 1 trip to the database
  sequence += size;
  return start;
}

for (const id of [61, 62, 1_000_000]) console.log(`${id} -> ${encode(id)}`);
const a = reserve(1000);
const b = reserve(1000);
console.log(`api-1: ${a} to ${a + 999}, no network`);
console.log(`api-2: ${b} to ${b + 999}, no network`);
console.log(`62^7 = ${62 ** 7}`);
```

```output
61 -> Z
62 -> 10
1000000 -> 4c92
api-1: 1 to 1000, no network
api-2: 1001 to 2000, no network
62^7 = 3521614606208
```

```notes
8 = "The remainder of the division is the least significant digit and comes out first."
17 = "In Postgres, a SEQUENCE with INCREMENT BY 1000 hands out one range per nextval. Gaps don't matter."
```

```ruby name=base62.rb
ALPHABET = [*"0".."9", *"a".."z", *"A".."Z"].join

def encode(number)
  digits = +""
  loop do
    number, rest = number.divmod(62)
    digits << ALPHABET[rest]
    break if number.zero?
  end
  digits.reverse
end

# SEQUENCE in the database
class Sequence
  def initialize = @following = 1

  def reserve(size)
    start = @following # 1 trip to the database
    @following += size
    start...@following
  end
end

[61, 62, 1_000_000].each do |id|
  puts "#{id} -> #{encode(id)}"
end
sequence = Sequence.new
%w[api-1 api-2].each do |api|
  range = sequence.reserve(1000)
  puts "#{api}: #{range.min} to #{range.max}, no network"
end
puts "62^7 = #{62**7}"
```

```output
61 -> Z
62 -> 10
1000000 -> 4c92
api-1: 1 to 1000, no network
api-2: 1001 to 2000, no network
62^7 = 3521614606208
```

```notes
6 = "The first remainder is the last digit: hence the reverse."
19 = "In Postgres: a sequence with INCREMENT BY 1000. Gaps don't matter."
```

```csharp name=base62.cs
const string Alphabet = "0123456789"
    + "abcdefghijklmnopqrstuvwxyz"
    + "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

string Encode(long n)
{
    var digits = new Stack<char>();
    do
    {
        digits.Push(Alphabet[(int)(n % 62)]);
        n /= 62;
    } while (n > 0);
    return new string([.. digits]);
}

long sequence = 1; // SEQUENCE in the database
long Reserve(int size)
{
    var start = sequence; // 1 trip to the database
    sequence += size;
    return start;
}

foreach (var id in new long[] { 61, 62, 1_000_000 })
    Console.WriteLine($"{id} -> {Encode(id)}");
var a = Reserve(1000);
var b = Reserve(1000);
Console.WriteLine($"api-1: {a} to {a + 999}, no network");
Console.WriteLine($"api-2: {b} to {b + 999}, no network");
var total = Enumerable.Repeat(62L, 7).Aggregate((p, x) => p * x);
Console.WriteLine($"62^7 = {total}");
```

```output
61 -> Z
62 -> 10
1000000 -> 4c92
api-1: 1 to 1000, no network
api-2: 1001 to 2000, no network
62^7 = 3521614606208
```

```notes
10 = "The first remainder is the last digit: the stack hands them back in reverse order."
16 = "In Postgres: a sequence with INCREMENT BY 1000. Gaps don't matter."
```

```php name=base62.php
<?php

declare(strict_types=1);

const ALPHABET = '0123456789'
    . 'abcdefghijklmnopqrstuvwxyz'
    . 'ABCDEFGHIJKLMNOPQRSTUVWXYZ';

function encode(int $n): string
{
    $digits = '';
    do {
        $digits .= ALPHABET[$n % 62];
        $n = intdiv($n, 62);
    } while ($n > 0);
    return strrev($digits);
}

final class Sequence
{
    private int $next = 1; // SEQUENCE in the database

    public function reserve(int $size): int
    {
        $start = $this->next; // 1 trip to the database
        $this->next += $size;
        return $start;
    }
}

foreach ([61, 62, 1_000_000] as $id) {
    echo "$id -> ", encode($id), "\n";
}
$sequence = new Sequence();
$a = $sequence->reserve(1000);
$b = $sequence->reserve(1000);
echo "api-1: $a to ", $a + 999, ", no network\n";
echo "api-2: $b to ", $b + 999, ", no network\n";
echo '62^7 = ', 62 ** 7, "\n";
```

```output
61 -> Z
62 -> 10
1000000 -> 4c92
api-1: 1 to 1000, no network
api-2: 1001 to 2000, no network
62^7 = 3521614606208
```

```notes
16 = "The first remainder is the last digit: strrev puts them back in order."
26 = "In Postgres: a sequence with INCREMENT BY 1000. Gaps don't matter."
```

```panel
kind = "list"
title = "Why a range and not one id per link"
items = [
  "A `SEQUENCE` or an `INCR` handles tens of thousands of ids/s: throughput is not the reason.",
  "The range takes one network trip and a single point of failure out of every creation.",
]
```

## incidente-boletos.log

{{quiz:c1-incident-1}}

# Reads rule: 302, cache and the click off the path

- Redirecting is the product: cache-aside, Redis first and the database on a miss.
- I use 302, so every visit goes through the server: count, expire and change the target.
- The click goes as an event to Kafka, waiting a few ms at most (max.block.ms in Java), and never becomes a write before the 302.

## ideia.md

```md
# Two paths, one is the product
- **Creating** is rare: id from the range, base62, write.
- **Redirecting** is the product: Redis first and, on a miss, the database, with a **TTL** (Time To Live). That's cache-aside.
- The 404 goes to the cache too, for a short time.
- **302**: every visit comes back to the server. The browser keeps a 301.
- The **click** goes out as an event, without waiting.
```

```notes
2 = "The **API** (Application Programming Interface) takes an id from the reserved range."
4 = "It's the Plant's negative cache. A bot guessing codes never reaches the database."
6 = "In Kafka's Java client, send() returns a future; .get() would wait for the broker. Before that, it waits for the topic metadata up to max.block.ms (default 60,000 ms)."
```

```python name=ideia.md
# Two paths, one is the product
- **Creating** is rare: id from the range, base62, write.
- **Redirecting** is the product: Redis first and, on a miss, the database, with a **TTL** (Time To Live). That's cache-aside.
- The 404 goes to the cache too, for a short time.
- **302**: every visit comes back to the server. The browser keeps a 301.
- The **click** goes out as an event, without waiting.
```

```notes
2 = "The **API** (Application Programming Interface) takes an id from the reserved range."
4 = "It's the Plant's negative cache. A bot guessing codes never reaches the database."
6 = "In aiokafka, await send() returns a future, and awaiting that future would wait for the broker. Before that, send() waits for the topic metadata up to request_timeout_ms (default 40,000 ms)."
```

```go name=ideia.md
# Two paths, one is the product
- **Creating** is rare: id from the range, base62, write.
- **Redirecting** is the product: Redis first and, on a miss, the database, with a **TTL** (Time To Live). That's cache-aside.
- The 404 goes to the cache too, for a short time.
- **302**: every visit comes back to the server. The browser keeps a 301.
- The **click** goes out as an event, without waiting.
```

```notes
2 = "The **API** (Application Programming Interface) takes an id from the reserved range."
4 = "It's the Plant's negative cache. A bot guessing codes never reaches the database."
6 = "In Go, r.Context() is canceled when the handler returns: whatever publishes the click after that needs its own context, with a deadline."
```

```typescript name=ideia.md
# Two paths, one is the product
- **Creating** is rare: id from the range, base62, write.
- **Redirecting** is the product: Redis first and, on a miss, the database, with a **TTL** (Time To Live). That's cache-aside.
- The 404 goes to the cache too, for a short time.
- **302**: every visit comes back to the server. The browser keeps a 301.
- The **click** goes out as an event, without waiting.
```

```notes
2 = "The **API** (Application Programming Interface) takes an id from the reserved range."
4 = "It's the Plant's negative cache. A bot guessing codes never reaches the database."
6 = "In KafkaJS, send() returns a promise that rejects if delivery fails: a rejection nobody handles takes Node down."
```

```ruby name=ideia.md
# Two paths, one is the product
- **Creating** is rare: id from the range, base62, write.
- **Redirecting** is the product: Redis first and, on a miss, the database, with a **TTL** (Time To Live). That's cache-aside.
- The 404 goes to the cache too, for a short time.
- **302**: every visit comes back to the server. The browser keeps a 301.
- The **click** goes out as an event, without waiting.
```

```notes
2 = "The **API** (Application Programming Interface) takes an id from the reserved range."
4 = "It's the Plant's negative cache. A bot guessing codes never reaches the database."
6 = "In WaterDrop, Karafka's producer, produce_sync waits for the broker to confirm; produce_async returns a handle without waiting."
```

```csharp name=ideia.md
# Two paths, one is the product
- **Creating** is rare: id from the range, base62, write.
- **Redirecting** is the product: Redis first and, on a miss, the database, with a **TTL** (Time To Live). That's cache-aside.
- The 404 goes to the cache too, for a short time.
- **302**: every visit comes back to the server. The browser keeps a 301.
- The **click** goes out as an event, without waiting.
```

```notes
2 = "The **API** (Application Programming Interface) takes an id from the reserved range."
4 = "It's the Plant's negative cache. A bot guessing codes never reaches the database."
6 = "In Confluent.Kafka, ProduceAsync returns a Task that completes when the broker answers; Produce only queues and returns."
```

```php name=ideia.md
# Two paths, one is the product
- **Creating** is rare: id from the range, base62, write.
- **Redirecting** is the product: Redis first and, on a miss, the database, with a **TTL** (Time To Live). That's cache-aside.
- The 404 goes to the cache too, for a short time.
- **302**: every visit comes back to the server. The browser keeps a 301.
- The **click** goes out as an event, without waiting.
```
```notes
2 = "The **API** (Application Programming Interface) takes an id from the reserved range."
4 = "It's the Plant's negative cache. A bot guessing codes never reaches the database."
6 = "PHP has no Kafka client built in: the usual one is the php-rdkafka extension, over librdkafka. Under PHP-FPM, fastcgi_finish_request() hands the response to the client and the script keeps running, with the worker still busy."
```

```panel
kind = "flow"
title = "GET /{code}"
caption = "The click goes out to Kafka and an aggregator, without waiting."
steps = [
  "Client",
  "API",
  "Redis",
  "Database",
  "302",
]
```

```panel
kind = "table"
title = "301 × 302"
header = ["", "Does the browser keep it?", "What you lose"]
rows = [
  ["301", "yes, it may", "clicks, and changing or revoking the target"],
  ["302", "no, by default", "nothing: every visit arrives"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## DatabaseLoad.java

```java
public class DatabaseLoad {
    static final int READS = 100_000, CREATES = 1_000;

    // database operations for READS redirects
    static long database(double hitRate, boolean sync) {
        long misses = Math.round(READS * (1 - hitRate));
        long clicks = sync ? READS : 0;
        return misses + clicks + CREATES;
    }

    public static void main(String[] args) {
        System.out.println("no cache, sync click: "
            + database(0, true));
        System.out.println("cache 95%, sync click: "
            + database(0.95, true));
        System.out.println("cache 95%, click queued:  "
            + database(0.95, false));
    }
}
```

```output
no cache, sync click: 201000
cache 95%, sync click: 106000
cache 95%, click queued:  6000
```

```notes
7 = "Every read becomes a write."
17 = "Kafka absorbs it, and the main database only sees misses and creations."
```

```python name=database_load.py
READS = 100_000
CREATES = 1_000


# database operations for READS redirects
def database(hit_rate: float, sync: bool) -> int:
    misses = round(READS * (1 - hit_rate))
    clicks = READS if sync else 0
    return misses + clicks + CREATES


print(f"no cache, sync click: {database(0, sync=True)}")
print(f"cache 95%, sync click: {database(0.95, sync=True)}")
print(f"cache 95%, click queued:  {database(0.95, sync=False)}")
```

```output
no cache, sync click: 201000
cache 95%, sync click: 106000
cache 95%, click queued:  6000
```

```notes
8 = "Every read becomes a write."
14 = "Kafka absorbs it, and the main database only sees misses and creations."
```

```kotlin name=database_load.kt
import kotlin.math.roundToLong

const val READS = 100_000L
const val CREATES = 1_000L

// database operations for READS redirects
fun database(hitRate: Double, sync: Boolean): Long {
    val misses = (READS * (1 - hitRate)).roundToLong()
    val clicks = if (sync) READS else 0L
    return misses + clicks + CREATES
}

fun main() {
    println("no cache, sync click: " +
        database(0.0, sync = true))
    println("cache 95%, sync click: " +
        database(0.95, sync = true))
    println("cache 95%, click queued:  " +
        database(0.95, sync = false))
}
```

```output
no cache, sync click: 201000
cache 95%, sync click: 106000
cache 95%, click queued:  6000
```

```notes
9 = "Every read becomes a write."
19 = "Kafka absorbs it, and the main database only sees misses and creations."
```

```go name=database_load.go
package main

import (
	"fmt"
	"math"
)

const (
	reads   = 100_000
	creates = 1_000
)

// database operations for the redirects
func database(hitRate float64, sync bool) int64 {
	misses := int64(math.Round(reads * (1 - hitRate)))
	var clicks int64
	if sync {
		clicks = reads
	}
	return misses + clicks + creates
}

func main() {
	fmt.Println("no cache, sync click:",
		database(0, true))
	fmt.Println("cache 95%, sync click:",
		database(0.95, true))
	fmt.Println("cache 95%, click queued: ",
		database(0.95, false))
}
```

```output
no cache, sync click: 201000
cache 95%, sync click: 106000
cache 95%, click queued:  6000
```

```notes
18 = "Every read becomes a write."
29 = "Kafka absorbs it, and the main database only sees misses and creations."
```

```typescript name=database-load.ts
const READS = 100_000;
const CREATES = 1_000;

// database operations for READS redirects
function database(hitRate: number, { sync }: { sync: boolean }) {
  const misses = Math.round(READS * (1 - hitRate));
  const clicks = sync ? READS : 0;
  return misses + clicks + CREATES;
}

console.log(`no cache, sync click: ${database(0, { sync: true })}`);
console.log(`cache 95%, sync click: ${database(0.95, { sync: true })}`);
console.log(`cache 95%, click queued:  ${database(0.95, { sync: false })}`);
```

```output
no cache, sync click: 201000
cache 95%, sync click: 106000
cache 95%, click queued:  6000
```

```notes
7 = "Every read becomes a write."
13 = "Kafka absorbs it, and the main database only sees misses and creations."
```

```ruby name=database_load.rb
READS = 100_000
CREATES = 1_000

# database operations for READS redirects
def database(hit_rate, sync:)
  misses = (READS * (1 - hit_rate)).round
  clicks = sync ? READS : 0
  misses + clicks + CREATES
end

puts "no cache, sync click: " \
     "#{database(0, sync: true)}"
puts "cache 95%, sync click: " \
     "#{database(0.95, sync: true)}"
puts "cache 95%, click queued:  " \
     "#{database(0.95, sync: false)}"
```

```output
no cache, sync click: 201000
cache 95%, sync click: 106000
cache 95%, click queued:  6000
```

```notes
7 = "Every read becomes a write."
16 = "Kafka absorbs it, and the main database only sees misses and creations."
```

```csharp name=database_load.cs
const int Reads = 100_000, Creates = 1_000;

// database operations for Reads redirects
long Database(double hitRate, bool sync)
{
    var misses = (long)Math.Round(Reads * (1 - hitRate));
    long clicks = sync ? Reads : 0;
    return misses + clicks + Creates;
}

Console.WriteLine($"no cache, sync click: {Database(0, sync: true)}");
Console.WriteLine($"cache 95%, sync click: {Database(0.95, sync: true)}");
Console.WriteLine($"cache 95%, click queued:  {Database(0.95, sync: false)}");
```

```output
no cache, sync click: 201000
cache 95%, sync click: 106000
cache 95%, click queued:  6000
```

```notes
7 = "Every read becomes a write."
13 = "Kafka absorbs it, and the main database only sees misses and creations."
```

```php name=database_load.php
<?php

declare(strict_types=1);

const READS = 100_000;
const CREATES = 1_000;

// database operations for READS redirects
function database(float $hitRate, bool $sync): int
{
    $misses = (int) round(READS * (1 - $hitRate));
    $clicks = $sync ? READS : 0;
    return $misses + $clicks + CREATES;
}

echo 'no cache, sync click: ', database(0, sync: true), "\n";
echo 'cache 95%, sync click: ', database(0.95, sync: true), "\n";
echo 'cache 95%, click queued:  ', database(0.95, sync: false), "\n";
```

```output
no cache, sync click: 201000
cache 95%, sync click: 106000
cache 95%, click queued:  6000
```

```notes
12 = "Every read becomes a write."
18 = "Kafka absorbs it, and the main database only sees misses and creations."
```

## incidente-kafka.log

{{quiz:c2-incident-1}}

# When the cache goes down or a key heats up

- With a 95% hit rate the database sees 5%. Without Redis, it sees 20 times more: I size for the degraded mode.
- More nodes don't split a hot key: I copy the value with a local cache, replicas or a CDN.
- Deactivating a link means clearing every layer, and the shard is by the code itself.

## incidente-redis.log

{{quiz:c3-incident-1}}

## ideia.md

```md
# Hot key, invalidation, shard
- **Hot key**: a viral link lands whole on one node. More nodes don't help. Copy the value: a local cache of seconds, replicas or a **CDN** (Content Delivery Network).
- **Deactivating** means clearing every layer. Whatever escapes is bounded by the TTL.
- **Shard by code**: every read is a lookup by code. The ring (Library) moves about 1/N of the keys when a shard joins; hash % N, from 3 to 4, moves 75%.
```

```notes
4 = "During the migration, read from the new owner and, if it's missing, from the old one."
```

```panel
kind = "table"
title = "Deactivating: layer by layer"
header = ["Layer", "How to clear", "Worst case"]
rows = [
  ["Redis", "`DEL`", "none"],
  ["local cache", "invalidation event", "TTL of seconds"],
  ["CDN", "purge", "short TTL"],
  ["browser with 301", "impossible", "forever"],
]
```

## HotKey.java

```java
public class HotKey {
    static final int RPS = 200_000; // a viral link

    // the key lives on one node only: the others stay free
    static long busiestNode(int nodes) {
        long[] load = new long[nodes];
        int h = "aZ3k9Qx".hashCode();
        load[Math.floorMod(h, nodes)] = RPS;
        long max = 0;
        for (long c : load) max = Math.max(max, c);
        return max;
    }

    // each instance fetches from Redis once per TTL
    static long redisSees(int instances, int ttlSec) {
        return instances / ttlSec;
    }

    public static void main(String[] args) {
        for (int nodes : new int[] {3, 12})
            System.out.println(nodes + " nodes: busiest "
                + busiestNode(nodes) + " req/s");
        System.out.println("local cache 1 s, 50 pods:");
        System.out.println("  Redis sees " + redisSees(50, 1)
            + " req/s");
    }
}
```

```output
3 nodes: busiest 200000 req/s
12 nodes: busiest 200000 req/s
local cache 1 s, 50 pods:
  Redis sees 50 req/s
```

```notes
23 = "The price: a deactivated link keeps redirecting until the TTL runs out."
```

```python name=hot_key.py
from zlib import crc32

RPS = 200_000  # a viral link


# the key lives on one node only: the others stay free
def busiest_node(nodes: int) -> int:
    load = [0] * nodes
    owner = crc32(b"aZ3k9Qx") % nodes
    load[owner] = RPS
    return max(load)


# each instance fetches from Redis once per TTL
def redis_sees(instances: int, ttl_sec: int) -> int:
    return instances // ttl_sec


for nodes in (3, 12):
    print(f"{nodes} nodes: busiest {busiest_node(nodes)} req/s")
print("local cache 1 s, 50 pods:")
print(f"  Redis sees {redis_sees(50, 1)} req/s")
```

```output
3 nodes: busiest 200000 req/s
12 nodes: busiest 200000 req/s
local cache 1 s, 50 pods:
  Redis sees 50 req/s
```

```notes
16 = "The price: a deactivated link keeps redirecting until the TTL runs out."
```

```kotlin name=hot_key.kt
const val RPS = 200_000L // a viral link

// the key lives on one node only: the others stay free
fun busiestNode(nodes: Int): Long {
    val owner = "aZ3k9Qx".hashCode().mod(nodes)
    val load = LongArray(nodes) { if (it == owner) RPS else 0 }
    return load.max()
}

// each instance fetches from Redis once per TTL
fun redisSees(instances: Int, ttlSec: Int) =
    instances / ttlSec

fun main() {
    for (nodes in listOf(3, 12))
        println("$nodes nodes: busiest " +
            "${busiestNode(nodes)} req/s")
    println("local cache 1 s, 50 pods:")
    println("  Redis sees ${redisSees(50, 1)} req/s")
}
```

```output
3 nodes: busiest 200000 req/s
12 nodes: busiest 200000 req/s
local cache 1 s, 50 pods:
  Redis sees 50 req/s
```

```notes
12 = "The price: a deactivated link keeps redirecting until the TTL runs out."
```

```go name=hot_key.go
package main

import (
	"fmt"
	"hash/fnv"
)

const rps = 200_000 // a viral link

// the key lives on one node only: the others stay free
func busiestNode(nodes int) int {
	load := make([]int, nodes)
	h := fnv.New32a()
	h.Write([]byte("aZ3k9Qx"))
	load[h.Sum32()%uint32(nodes)] = rps
	busiest := 0
	for _, c := range load {
		busiest = max(busiest, c)
	}
	return busiest
}

// each instance fetches from Redis once per TTL
func redisSees(instances, ttlSec int) int {
	return instances / ttlSec
}

func main() {
	for _, nodes := range []int{3, 12} {
		fmt.Printf("%d nodes: busiest %d req/s\n",
			nodes, busiestNode(nodes))
	}
	fmt.Println("local cache 1 s, 50 pods:")
	fmt.Printf("  Redis sees %d req/s\n", redisSees(50, 1))
}
```

```output
3 nodes: busiest 200000 req/s
12 nodes: busiest 200000 req/s
local cache 1 s, 50 pods:
  Redis sees 50 req/s
```

```notes
33 = "The price: a deactivated link keeps redirecting until the TTL runs out."
```

```typescript name=hot-key.ts
import { createHash } from "node:crypto";

const RPS = 200_000; // a viral link

// the key lives on one node only: the others stay free
function busiestNode(nodes: number) {
  const load = new Array<number>(nodes).fill(0);
  const hash = createHash("md5").update("aZ3k9Qx").digest();
  load[hash.readUInt32BE() % nodes] = RPS;
  return Math.max(...load);
}

// each instance fetches from Redis once per TTL
const redisSees = (instances: number, ttlSec: number) => instances / ttlSec;

for (const nodes of [3, 12]) {
  console.log(`${nodes} nodes: busiest ${busiestNode(nodes)} req/s`);
}
console.log("local cache 1 s, 50 pods:");
console.log(`  Redis sees ${redisSees(50, 1)} req/s`);
```

```output
3 nodes: busiest 200000 req/s
12 nodes: busiest 200000 req/s
local cache 1 s, 50 pods:
  Redis sees 50 req/s
```

```notes
14 = "The price: a deactivated link keeps redirecting until the TTL runs out."
```

```ruby name=hot_key.rb
require "zlib"

RPS = 200_000 # a viral link

# the key lives on one node only: the others stay free
def busiest_node(nodes)
  load = Array.new(nodes, 0)
  load[Zlib.crc32("aZ3k9Qx") % nodes] = RPS
  load.max
end

# each instance fetches from Redis once per TTL
def redis_sees(instances, ttl_sec) = instances / ttl_sec

[3, 12].each do |nodes|
  puts "#{nodes} nodes: busiest #{busiest_node(nodes)} req/s"
end
puts "local cache 1 s, 50 pods:"
puts "  Redis sees #{redis_sees(50, 1)} req/s"
```

```output
3 nodes: busiest 200000 req/s
12 nodes: busiest 200000 req/s
local cache 1 s, 50 pods:
  Redis sees 50 req/s
```

```notes
19 = "The price: a deactivated link keeps redirecting until the TTL runs out."
```

```csharp name=hot_key.cs
using System.Buffers.Binary;
using System.Security.Cryptography;
using System.Text;

const long Rps = 200_000; // a viral link

// the key lives on one node only: the others stay free
long BusiestNode(int nodes)
{
    var hash = SHA256.HashData(Encoding.UTF8.GetBytes("aZ3k9Qx"));
    var owner = BinaryPrimitives.ReadUInt32BigEndian(hash) % nodes;
    var load = new long[nodes];
    load[owner] = Rps;
    return load.Max();
}

// each instance fetches from Redis once per TTL
long RedisSees(int instances, int ttlSec) => instances / ttlSec;

foreach (var nodes in new[] { 3, 12 })
    Console.WriteLine($"{nodes} nodes: busiest {BusiestNode(nodes)} req/s");
Console.WriteLine("local cache 1 s, 50 pods:");
Console.WriteLine($"  Redis sees {RedisSees(50, 1)} req/s");
```

```output
3 nodes: busiest 200000 req/s
12 nodes: busiest 200000 req/s
local cache 1 s, 50 pods:
  Redis sees 50 req/s
```

```notes
18 = "The price: a deactivated link keeps redirecting until the TTL runs out."
```

```php name=hot_key.php
<?php

declare(strict_types=1);

const RPS = 200_000; // a viral link

// the key lives on one node only: the others stay free
function busiestNode(int $nodes): int
{
    $load = array_fill(0, $nodes, 0);
    $owner = crc32('aZ3k9Qx') % $nodes;
    $load[$owner] = RPS;
    return max($load);
}

// each instance fetches from Redis once per TTL
function redisSees(int $instances, int $ttlSec): int
{
    return intdiv($instances, $ttlSec);
}

foreach ([3, 12] as $nodes) {
    echo "$nodes nodes: busiest ", busiestNode($nodes), " req/s\n";
}
echo "local cache 1 s, 50 pods:\n";
echo '  Redis sees ', redisSees(50, 1), " req/s\n";
```

```output
3 nodes: busiest 200000 req/s
12 nodes: busiest 200000 req/s
local cache 1 s, 50 pods:
  Redis sees 50 req/s
```

```notes
19 = "The price: a deactivated link keeps redirecting until the TTL runs out."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Going deeper: what the interviewer digs into

- The alias is the same code on the same primary key: it goes in with a conditional write, and the conflict becomes a 409.
- Counter and alias have separate key spaces by construction, and alias creation goes to an owner region.
- Clicks count by event time, and the hot partition is solved by pre-aggregating or salting the key.

## armadilha-alias.java

{{quiz:c4-trap-1}}

## incidente-alias.log

{{quiz:c4-incident-1}}

## fundo.md

```md
# Going deeper
- Two active regions and "last write wins": the alias goes to one of the two, silently.
- Clicks count by event time, with tolerance for lateness (`TimeWindows.ofSizeAndGrace`).
- Viral link: a single partition. More partitions don't help: pre-aggregate per second or salt the key.
- Scanning: the share of 404s by IP and by **ASN** (Autonomous System Number). The deep defense is the unpredictable code.
```

```notes
3 = "Unique visitors use HyperLogLog, already seen in Algorithms."
```

```python name=fundo.md
# Going deeper
- Two active regions and "last write wins": the alias goes to one of the two, silently.
- Clicks count by event time, with tolerance for lateness (a window with a grace period).
- Viral link: a single partition. More partitions don't help: pre-aggregate per second or salt the key.
- Scanning: the share of 404s by IP and by **ASN** (Autonomous System Number). The deep defense is the unpredictable code.
```

```notes
3 = "Unique visitors use HyperLogLog, already seen in Algorithms."
```

```go name=fundo.md
# Going deeper
- Two active regions and "last write wins": the alias goes to one of the two, silently.
- Clicks count by event time, with tolerance for lateness (a window with a grace period).
- Viral link: a single partition. More partitions don't help: pre-aggregate per second or salt the key.
- Scanning: the share of 404s by IP and by **ASN** (Autonomous System Number). The deep defense is the unpredictable code.
```

```notes
3 = "Unique visitors use HyperLogLog, already seen in Algorithms."
```

```typescript name=fundo.md
# Going deeper
- Two active regions and "last write wins": the alias goes to one of the two, silently.
- Clicks count by event time, with tolerance for lateness (a window with a grace period).
- Viral link: a single partition. More partitions don't help: pre-aggregate per second or salt the key.
- Scanning: the share of 404s by IP and by **ASN** (Autonomous System Number). The deep defense is the unpredictable code.
```

```notes
3 = "Unique visitors use HyperLogLog, already seen in Algorithms."
```

```ruby name=fundo.md
# Going deeper
- Two active regions and "last write wins": the alias goes to one of the two, silently.
- Clicks count by event time, with tolerance for lateness (a window with a grace period).
- Viral link: a single partition. More partitions don't help: pre-aggregate per second or salt the key.
- Scanning: the share of 404s by IP and by **ASN** (Autonomous System Number). The deep defense is the unpredictable code.
```

```notes
3 = "Unique visitors use HyperLogLog, already seen in Algorithms."
```

```csharp name=fundo.md
# Going deeper
- Two active regions and "last write wins": the alias goes to one of the two, silently.
- Clicks count by event time, with tolerance for lateness (a window with a grace period).
- Viral link: a single partition. More partitions don't help: pre-aggregate per second or salt the key.
- Scanning: the share of 404s by IP and by **ASN** (Autonomous System Number). The deep defense is the unpredictable code.
```

```notes
3 = "Unique visitors use HyperLogLog, already seen in Algorithms."
```

```php name=fundo.md
# Going deeper
- Two active regions and "last write wins": the alias goes to one of the two, silently.
- Clicks count by event time, with tolerance for lateness (a window with a grace period).
- Viral link: a single partition. More partitions don't help: pre-aggregate per second or salt the key.
- Scanning: the share of 404s by IP and by **ASN** (Autonomous System Number). The deep defense is the unpredictable code.
```
```notes
3 = "Unique visitors use HyperLogLog, already seen in Algorithms."
```

```panel
kind = "list"
title = "Kafka down for 10 min"
items = [
  "The redirect doesn't even notice.",
  "The period's window comes out marked as incomplete, not as a silent drop.",
]
```
