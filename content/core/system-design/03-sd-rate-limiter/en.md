+++
title = "Rate limiter"
npc = "Inspector Marlene Catraca"
hello = [
  "A turnstile inspector judges no one. Just counts, and counts fast.",
  "Whoever goes over quota waits outside. The building stays standing.",
]
after = "Full bucket, a single scoreboard and, if the scoreboard vanishes, the turnstile opens."

[techniques.token-bucket]
name = "Token bucket"
desc = "Token bucket: capacity C and refill r; accepts a burst up to C, guarantees the average r and stores only tokens and an instant."

[techniques.shared-atomic-counter]
name = "Single atomic scoreboard"
desc = "The quota of all instances lives in one scoreboard, in Redis, not in memory per pod; it counts and decides in one step (INCR with TTL in the same MULTI or a Lua script)."

[techniques.fail-open]
name = "Fail-open in the limiter"
desc = "Redis down or slow: short timeout and let it through, with a metric and an alert; fail-closed only on login and SMS sending."
+++

# Window or bucket: how to count the quota

- A fixed window resets at the turn of the minute, and up to double the limit gets through in a few seconds.
- The token bucket stores tokens and the instant of the last count: it accepts a burst up to C and guarantees the average r, with no thread running on the side.
- Token bucket in most APIs; the log is exact and expensive; the weighted counter is the cheap approximation.

## ideia.md

```md
# Four ways to count
The ride turnstile only counts, and counts fast. Like the gym's towel tokens: either they renew at midnight, or the jar fills up slowly.
- **Fixed window**: a counter reset at the turn of the minute.
- **Sliding window with a log**: stores every accepted request. Exact.
- **Sliding window with a counter**: two counters and a weighted average. Approximate: Cloudflare measured 0.003% error.
- **Token bucket**: capacity C, refills r per second. Accepts a burst up to C and guarantees the average r.
```

```notes
3 = "The flaw is at the turn: 10 at 59 s and 10 more at 61 s make 20."
6 = "In any given minute up to C + r×60 get through. \"Never N in any minute\" is the log's contract."
```

```panel
kind = "table"
title = "What each one stores"
caption = "10 million keys with a bucket fit in 1 to 2 GB. The log, at 100 per minute, stores up to 100 entries per key: two orders of magnitude more."
header = ["Algorithm", "Stores per key", "Where it errs"]
rows = [
  ["fixed window", "1 counter", "2× at the turn"],
  ["log", "1 entry per accepted request", "nowhere"],
  ["counter", "2 integers", "approximate"],
  ["bucket", "2 values", "burst up to C"],
]
```

## Limiters.java

```java
public class Limiters {
    static final int LIMIT = 10; // per minute

    // fixed window: the counter resets at the turn
    static long window = -1; static int count;
    static boolean fixed(long t) {
        if (t / 60_000 != window) {
            window = t / 60_000; count = 0;
        }
        if (count >= LIMIT) return false;
        count++;
        return true;
    }

    // bucket of 10 tokens, +1 token every 6 s
    static double tokens = LIMIT; static long last;
    static boolean bucket(long t) {
        tokens = Math.min(LIMIT,
            tokens + (t - last) / 6_000.0);
        last = t;
        if (tokens < 1) return false;
        tokens--;
        return true;
    }

    public static void main(String[] args) {
        // 10 requests at t=59s and 10 at t=61s
        int f = 0, b = 0;
        for (int i = 0; i < 20; i++) {
            long t = i < 10 ? 59_000 : 61_000;
            if (fixed(t)) f++;
            if (bucket(t)) b++;
        }
        System.out.println("minute turn: fixed="
            + f + " bucket=" + b + " of 20");
    }
}
```

```output
minute turn: fixed=20 bucket=10 of 20
```

```notes
18 = "The ceiling is the capacity: without it, an hour of idleness becomes thousands of tokens."
19 = "It refills by the time elapsed, computed on arrival: no scheduler fills the bucket."
```

```python name=limiters.py
LIMIT = 10  # per minute


# fixed window: the counter resets at the turn
class FixedWindow:
    def __init__(self) -> None:
        self.window = -1
        self.count = 0

    def allow(self, t: int) -> bool:
        if t // 60_000 != self.window:
            self.window = t // 60_000
            self.count = 0
        if self.count >= LIMIT:
            return False
        self.count += 1
        return True


# bucket of 10 tokens, +1 token every 6 s
class Bucket:
    def __init__(self) -> None:
        self.tokens = float(LIMIT)
        self.last = 0

    def allow(self, t: int) -> bool:
        self.tokens = min(
            LIMIT, self.tokens + (t - self.last) / 6_000)
        self.last = t
        if self.tokens < 1:
            return False
        self.tokens -= 1
        return True


# 10 requests at t=59s and 10 at t=61s
arrivals = [59_000] * 10 + [61_000] * 10
window, pail = FixedWindow(), Bucket()
fixed = sum(window.allow(t) for t in arrivals)
bucket = sum(pail.allow(t) for t in arrivals)
print(f"minute turn: fixed={fixed} bucket={bucket} of 20")
```

```output
minute turn: fixed=20 bucket=10 of 20
```

```notes
28 = "The ceiling is the capacity: without it, an hour of idleness becomes thousands of tokens."
29 = "It refills by the time elapsed, computed on arrival: no scheduler fills the bucket."
```

```kotlin name=limiters.kt
const val LIMIT = 10 // per minute

// fixed window: the counter resets at the turn
class FixedWindow {
    private var window = -1L
    private var count = 0

    fun allow(t: Long): Boolean {
        if (t / 60_000 != window) {
            window = t / 60_000
            count = 0
        }
        if (count >= LIMIT) return false
        count++
        return true
    }
}

// bucket of 10 tokens, +1 token every 6 s
class Bucket {
    private var tokens = LIMIT.toDouble()
    private var last = 0L

    fun allow(t: Long): Boolean {
        tokens = (tokens + (t - last) / 6_000.0)
            .coerceAtMost(LIMIT.toDouble())
        last = t
        if (tokens < 1) return false
        tokens--
        return true
    }
}

fun main() {
    // 10 requests at t=59s and 10 at t=61s
    val arrivals = List(10) { 59_000L } + List(10) { 61_000L }
    val fixed = arrivals.count(FixedWindow()::allow)
    val bucket = arrivals.count(Bucket()::allow)
    println("minute turn: fixed=$fixed " +
        "bucket=$bucket of 20")
}
```

```output
minute turn: fixed=20 bucket=10 of 20
```

```notes
26 = "The ceiling is the capacity: without it, an hour of idleness becomes thousands of tokens."
27 = "It refills by the time elapsed, computed on arrival: no scheduler fills the bucket."
```

```go name=limiters.go
package main

import "fmt"

const limit = 10 // per minute

// fixed window: the counter resets at the turn
var (
	window = -1
	count  int
)

func fixed(t int) bool {
	if t/60_000 != window {
		window, count = t/60_000, 0
	}
	if count >= limit {
		return false
	}
	count++
	return true
}

// bucket of 10 tokens, +1 token every 6 s
var (
	tokens = float64(limit)
	last   int
)

func bucket(t int) bool {
	tokens = min(limit,
		tokens+float64(t-last)/6_000)
	last = t
	if tokens < 1 {
		return false
	}
	tokens--
	return true
}

func main() {
	// 10 requests at t=59s and 10 at t=61s
	f, b := 0, 0
	for i := range 20 {
		t := 61_000
		if i < 10 {
			t = 59_000
		}
		if fixed(t) {
			f++
		}
		if bucket(t) {
			b++
		}
	}
	fmt.Printf("minute turn: fixed=%d bucket=%d of 20\n",
		f, b)
}
```

```output
minute turn: fixed=20 bucket=10 of 20
```

```notes
31 = "The ceiling is the capacity: without it, an hour of idleness becomes thousands of tokens."
32 = "It refills by the time elapsed, computed on arrival: no scheduler fills the bucket."
```

```typescript name=limiters.ts
const LIMIT = 10; // per minute

// fixed window: the counter resets at the turn
function fixedWindow() {
  let window = -1;
  let count = 0;
  return (t: number) => {
    const current = Math.floor(t / 60_000);
    if (current !== window) [window, count] = [current, 0];
    if (count >= LIMIT) return false;
    count++;
    return true;
  };
}

// bucket of 10 tokens, +1 token every 6 s
function tokenBucket() {
  let tokens = LIMIT;
  let last = 0;
  return (t: number) => {
    tokens = Math.min(
      LIMIT,
      tokens + (t - last) / 6_000,
    );
    last = t;
    if (tokens < 1) return false;
    tokens--;
    return true;
  };
}

// 10 requests at t=59s and 10 at t=61s
const arrivals = [
  ...Array<number>(10).fill(59_000),
  ...Array<number>(10).fill(61_000),
];
const fixed = arrivals.filter(fixedWindow()).length;
const bucket = arrivals.filter(tokenBucket()).length;
console.log(`minute turn: fixed=${fixed} bucket=${bucket} of 20`);
```

```output
minute turn: fixed=20 bucket=10 of 20
```

```notes
21 = "The ceiling is the capacity: without it, an hour of idleness becomes thousands of tokens."
23 = "It refills by the time elapsed, computed on arrival: no scheduler fills the bucket."
```

```ruby name=limiters.rb
LIMIT = 10 # per minute

# fixed window: the counter resets at the turn
class FixedWindow
  def initialize
    @window = nil
    @count = 0
  end

  def allow?(now)
    window = now / 60_000
    @count = 0 if window != @window
    @window = window
    return false if @count >= LIMIT

    @count += 1
    true
  end
end

# bucket of 10 tokens, +1 token every 6 s
class Bucket
  def initialize
    @tokens = LIMIT
    @last = 0
  end

  def allow?(now)
    fresh = (now - @last) / 6_000.0
    @tokens = [LIMIT, @tokens + fresh].min
    @last = now
    return false if @tokens < 1

    @tokens -= 1
    true
  end
end

# 10 requests at t=59s and 10 at t=61s
requests = ([59_000] * 10) + ([61_000] * 10)
fixed = FixedWindow.new
bucket = Bucket.new
f = requests.count { fixed.allow?(it) }
b = requests.count { bucket.allow?(it) }
puts "minute turn: fixed=#{f} bucket=#{b} of 20"
```

```output
minute turn: fixed=20 bucket=10 of 20
```

```notes
30 = "The ceiling is the capacity: without it, an hour of idleness becomes thousands of tokens."
29 = "It refills by the time elapsed, computed on arrival: no scheduler fills the bucket."
```

```csharp name=limiters.cs
// 10 requests at t=59s and 10 at t=61s
List<TimeSpan> arrivals = [
    .. Enumerable.Repeat(TimeSpan.FromSeconds(59), 10),
    .. Enumerable.Repeat(TimeSpan.FromSeconds(61), 10),
];
var window = new FixedWindow(limit: 10);
var pail = new TokenBucket(capacity: 10);
var fixedCount = arrivals.Count(window.Allow);
var bucketCount = arrivals.Count(pail.Allow);
Console.WriteLine(
    $"minute turn: fixed={fixedCount} bucket={bucketCount} of 20");

// fixed window: the counter resets at the turn
sealed class FixedWindow(int limit)
{
    private long _window = -1;
    private int _count;

    public bool Allow(TimeSpan now)
    {
        var current = (long)now.TotalMinutes;
        if (current != _window)
        {
            (_window, _count) = (current, 0);
        }
        if (_count >= limit)
        {
            return false;
        }
        _count++;
        return true;
    }
}

// bucket of 10 tokens, +1 token every 6 s
sealed class TokenBucket(int capacity)
{
    private double _tokens = capacity;
    private TimeSpan _last;

    public bool Allow(TimeSpan now)
    {
        _tokens = Math.Min(
            capacity, _tokens + (now - _last).TotalSeconds / 6);
        _last = now;
        if (_tokens < 1)
        {
            return false;
        }
        _tokens--;
        return true;
    }
}
```

```output
minute turn: fixed=20 bucket=10 of 20
```

```notes
43 = "The ceiling is the capacity: without it, an hour of idleness becomes thousands of tokens."
44 = "It refills by the time elapsed, computed on arrival: no scheduler fills the bucket."
```

```php name=limiters.php
<?php

declare(strict_types=1);

const LIMIT = 10; // per minute

// fixed window: the counter resets at the turn
final class FixedWindow
{
    private int $window = -1;
    private int $count = 0;

    public function allow(int $t): bool
    {
        if (intdiv($t, 60_000) !== $this->window) {
            $this->window = intdiv($t, 60_000);
            $this->count = 0;
        }
        if ($this->count >= LIMIT) {
            return false;
        }
        $this->count++;
        return true;
    }
}

// bucket of 10 tokens, +1 token every 6 s
final class Bucket
{
    private float $tokens = LIMIT;
    private int $last = 0;

    public function allow(int $t): bool
    {
        $this->tokens = min(
            LIMIT,
            $this->tokens + ($t - $this->last) / 6_000,
        );
        $this->last = $t;
        if ($this->tokens < 1) {
            return false;
        }
        $this->tokens--;
        return true;
    }
}

// 10 requests at t=59s and 10 at t=61s
$arrivals = [...array_fill(0, 10, 59_000), ...array_fill(0, 10, 61_000)];
$window = new FixedWindow();
$bucket = new Bucket();
$f = count(array_filter($arrivals, $window->allow(...)));
$b = count(array_filter($arrivals, $bucket->allow(...)));
echo "minute turn: fixed=$f bucket=$b of 20\n";
```

```output
minute turn: fixed=20 bucket=10 of 20
```

```notes
35 = "The ceiling is the capacity: without it, an hour of idleness becomes thousands of tokens."
37 = "It refills by the time elapsed, computed on arrival: no scheduler fills the bucket."
```

# One scoreboard for all instances

- With N pods counting in memory, the quota becomes N × limit. An in-process limiter is per instance.
- The per-client quota lives in Redis, and read, decide and write are one atomic step: a Lua script or INCR with EXPIRE in the same MULTI.
- Loose INCR and EXPIRE leave the key with no TTL if the pod dies between the two.

## ideia.md

```md
# One scoreboard
Four gatehouses, limit of 1,000: each counts its own and 4,000 get in. They need a single scoreboard.
- Splitting the quota by N doesn't work: the load balancer doesn't spread evenly, and N changes.
- The race: **GET**, decide, **SET**. Two requests read the same number.
- The atomic step: a **Lua script** (Redis doesn't interleave commands), or `INCR` and `EXPIRE` in the same `MULTI`.
- Or create the key with a lifetime: `SET key 0 EX 60 NX`, and only then `INCR`.
```

```notes
5 = "Use Redis's own `TIME`, not each gateway's clock."
6 = "In Redis, a key with no TTL never expires. Loose INCR and EXPIRE are two round trips: the pod that dies between them leaves the key with no lifetime."
```

```panel
kind = "flow"
title = "The bucket inside Redis (Lua)"
caption = "The same bucket from ch. 1, now in Redis, in a single round trip."
steps = [
  "HMGET",
  "Refill",
  "Decide",
  "HSET + PEXPIRE",
  "Reply",
]
```

## CountingPods.java

```java
import io.github.resilience4j.ratelimiter.*;
import java.time.Duration;

public class CountingPods {
    static RateLimiter create(String name) {
        var cfg = RateLimiterConfig.custom()
            .limitForPeriod(100)
            .limitRefreshPeriod(Duration.ofMinutes(1))
            .timeoutDuration(Duration.ZERO)
            .build();
        return RateLimiter.of(name, cfg);
    }

    public static void main(String[] args) {
        // 12 pods, each with its own limiter
        var pods = new RateLimiter[12];
        for (int i = 0; i < 12; i++)
            pods[i] = create("pod-" + i);
        int perPod = 0;
        for (int i = 0; i < 1_500; i++) {
            var pod = pods[i % 12]; // round robin
            if (pod.acquirePermission()) perPod++;
        }
        System.out.println("one per pod: "
            + perPod + " accepted");

        // a single scoreboard that every call consults
        var single = create("scoreboard");
        int scoreboard = 0;
        for (int i = 0; i < 1_500; i++)
            if (single.acquirePermission()) scoreboard++;
        System.out.println("single scoreboard: "
            + scoreboard + " accepted");
    }
}
```

```output
one per pod: 1200 accepted
single scoreboard: 100 accepted
```

```notes
21 = "Each pod only knows its own calls: 12 independent counters."
28 = "Here the shared thing is an object in the same JVM (Java Virtual Machine). Between pods, Redis plays that role."
```

```python name=counting_pods.py
from time import monotonic


# in-memory limiter: lives inside one process
class Limiter:
    def __init__(self, limit: int, period: float) -> None:
        self.limit, self.period = limit, period
        self.start, self.used = monotonic(), 0

    def accepts(self) -> bool:
        now = monotonic()
        if now - self.start >= self.period:
            self.start, self.used = now, 0
        if self.used >= self.limit:
            return False
        self.used += 1
        return True


# 12 pods, each with its own limiter
pods = [Limiter(100, 60) for _ in range(12)]
per_pod = sum(
    pods[i % 12].accepts()  # round robin
    for i in range(1_500))
print(f"one per pod: {per_pod} accepted")

# a single scoreboard that every call consults
single = Limiter(100, 60)
scoreboard = sum(single.accepts() for _ in range(1_500))
print(f"single scoreboard: {scoreboard} accepted")
```

```output
one per pod: 1200 accepted
single scoreboard: 100 accepted
```

```notes
21 = "Each pod only knows its own calls: 12 independent counters."
28 = "Here the shared thing is an object in the same process. Between pods, Redis plays that role."
```

```kotlin name=counting_pods.kt
import io.ktor.server.plugins.ratelimit.RateLimiter
import kotlin.time.Duration.Companion.minutes
import kotlinx.coroutines.runBlocking

// the in-memory limiter of Ktor's RateLimit plugin
fun create() =
    RateLimiter.default(limit = 100, refillPeriod = 1.minutes)

suspend fun RateLimiter.accepts() =
    tryConsume() is RateLimiter.State.Available

fun main() = runBlocking {
    // 12 pods, each with its own limiter
    val pods = List(12) { create() }
    var perPod = 0
    repeat(1_500) { i ->
        if (pods[i % 12].accepts()) perPod++ // round robin
    }
    println("one per pod: $perPod accepted")

    // a single scoreboard that every call consults
    val single = create()
    var scoreboard = 0
    repeat(1_500) {
        if (single.accepts()) scoreboard++
    }
    println("single scoreboard: $scoreboard accepted")
}
```

```output
one per pod: 1200 accepted
single scoreboard: 100 accepted
```

```notes
14 = "Each pod only knows its own calls: 12 independent counters. Ktor's plugin, as used here, also counts per instance."
22 = "Here the shared thing is an object in the same JVM (Java Virtual Machine). Between pods, Redis plays that role."
```

```go name=counting_pods.go
package main

import (
	"fmt"
	"sync"
	"time"
)

// up to 100 accepted per minute
type limiter struct {
	mu    sync.Mutex
	start time.Time
	used  int
}

func (l *limiter) allow(now time.Time) bool {
	l.mu.Lock()
	defer l.mu.Unlock()
	if now.Sub(l.start) >= time.Minute {
		l.start, l.used = now, 0
	}
	if l.used >= 100 {
		return false
	}
	l.used++
	return true
}

func main() {
	now := time.Now()
	// 12 pods, each with its own limiter
	var pods [12]limiter
	perPod := 0
	for i := range 1_500 {
		pod := &pods[i%12] // round robin
		if pod.allow(now) {
			perPod++
		}
	}
	fmt.Println("one per pod:", perPod, "accepted")

	// a single scoreboard that every call consults
	var single limiter
	scoreboard := 0
	for range 1_500 {
		if single.allow(now) {
			scoreboard++
		}
	}
	fmt.Println("single scoreboard:", scoreboard, "accepted")
}
```

```output
one per pod: 1200 accepted
single scoreboard: 100 accepted
```

```notes
35 = "Each pod only knows its own calls: 12 independent counters."
43 = "Here the shared thing is an object in the same process. Between pods, Redis plays that role."
```

```typescript name=counting-pods.ts
import fastify from "fastify";
import rateLimit from "@fastify/rate-limit";

// an app whose limit is counted in its own memory
async function create() {
  const app = fastify();
  await app.register(rateLimit, { max: 100, timeWindow: "1 minute" });
  app.get("/", () => "ok");
  return app;
}

type App = Awaited<ReturnType<typeof create>>;
const accepts = async (app: App) => (await app.inject("/")).statusCode === 200;

// 12 pods, each with its own limiter
const pods = await Promise.all(Array.from({ length: 12 }, create));
let perPod = 0;
for (let i = 0; i < 1_500; i++) {
  if (await accepts(pods[i % 12])) perPod++; // round robin
}
console.log(`one per pod: ${perPod} accepted`);

// a single scoreboard that every call consults
const single = await create();
let scoreboard = 0;
for (let i = 0; i < 1_500; i++) {
  if (await accepts(single)) scoreboard++;
}
console.log(`single scoreboard: ${scoreboard} accepted`);
```

```output
one per pod: 1200 accepted
single scoreboard: 100 accepted
```

```notes
19 = "Each pod only knows its own calls: 12 independent counters. Fastify's plugin, with its default store, counts per instance."
24 = "Here the shared thing is an object in the same process. Between pods, Redis plays that role."
```

```ruby name=counting_pods.rb
# 100 calls per one-minute window
class Limiter
  def initialize(limit)
    @limit = limit
    @used = 0
  end

  def allow?
    return false if @used >= @limit

    @used += 1
    true
  end
end

# 12 pods, each with its own limiter
pods = Array.new(12) do
  Limiter.new(100)
end
per_pod = (0...1_500).count do |i|
  pods[i % 12].allow? # round robin
end
puts "one per pod: #{per_pod} accepted"

# a single scoreboard that every call consults
scoreboard = Limiter.new(100)
single = (0...1_500).count { scoreboard.allow? }
puts "single scoreboard: #{single} accepted"
```

```output
one per pod: 1200 accepted
single scoreboard: 100 accepted
```

```notes
18 = "Each pod only knows its own calls: 12 independent counters."
26 = "Here the shared thing is an object in the same Ruby process. Between pods, Redis plays that role."
```

```csharp name=counting_pods.cs
#:sdk Microsoft.NET.Sdk.Web
using System.Threading.RateLimiting;

// 12 pods, each with its own limiter
var pods = Enumerable.Range(0, 12).Select(_ => Create()).ToArray();
var perPod = 0;
for (var i = 0; i < 1_500; i++)
{
    if (Accepts(pods[i % pods.Length])) // round robin
    {
        perPod++;
    }
}
Console.WriteLine($"one per pod: {perPod} accepted");

// a single scoreboard that every call consults
using var single = Create();
var scoreboard = 0;
for (var i = 0; i < 1_500; i++)
{
    if (Accepts(single))
    {
        scoreboard++;
    }
}
Console.WriteLine($"single scoreboard: {scoreboard} accepted");

// the framework's limiter: counts inside this process
static FixedWindowRateLimiter Create() => new(new()
{
    PermitLimit = 100,
    Window = TimeSpan.FromMinutes(1),
});

static bool Accepts(RateLimiter limiter)
{
    using var lease = limiter.AttemptAcquire();
    return lease.IsAcquired;
}
```

```output
one per pod: 1200 accepted
single scoreboard: 100 accepted
```

```notes
5 = "Each pod only knows its own calls: 12 independent counters. ASP.NET Core's rate limiting middleware uses these same in-memory limiters, so it also counts per instance."
17 = "Here the shared thing is an object in the same process. Between pods, Redis plays that role."
```

```php name=counting_pods.php
<?php

declare(strict_types=1);

// in-memory limiter: lives inside one process
final class Limiter
{
    private int $window = 0;
    private int $used = 0;

    public function __construct(
        private readonly int $limit,
        private readonly int $period,
    ) {}

    public function accepts(int $second): bool
    {
        $current = intdiv($second, $this->period);
        if ($current !== $this->window) {
            $this->window = $current;
            $this->used = 0;
        }
        if ($this->used >= $this->limit) {
            return false;
        }
        $this->used++;
        return true;
    }
}

// 12 pods, each with its own limiter
$pods = [];
for ($i = 0; $i < 12; $i++) {
    $pods[] = new Limiter(100, 60);
}
$perPod = 0;
for ($i = 0; $i < 1_500; $i++) {
    if ($pods[$i % 12]->accepts(0)) { // round robin
        $perPod++;
    }
}
echo "one per pod: $perPod accepted\n";

// a single scoreboard that every call consults
$single = new Limiter(100, 60);
$scoreboard = 0;
for ($i = 0; $i < 1_500; $i++) {
    if ($single->accepts(0)) {
        $scoreboard++;
    }
}
echo "single scoreboard: $scoreboard accepted\n";
```

```output
one per pod: 1200 accepted
single scoreboard: 100 accepted
```

```notes
34 = "Each pod only knows its own calls: 12 independent counters. Under PHP-FPM, a PHP object lives only until the request ends."
45 = "Here the shared thing is an object in the same process. Between pods, Redis plays that role."
```

## armadilha.java

{{quiz:c2-trap-1}}

# When the scoreboard fails, and who the client is

- The limiter must not bring down the API: short timeout and fail-open, with a metric and an alert. Fail-closed only on login and SMS sending.
- Over the quota is a 429 with Retry-After; 503 means "I'm full".
- The bucket key is the authenticated client, and the IP is only coarse protection at the edge.

## incidente-redis.log

{{quiz:c3-incident-1}}

## ideia.md

```md
# The edge in Spring
The limit lives in the gateway or in a service filter. On the client side it's useless: the client is the one abusing.
- Over the quota: **429** with `Retry-After`, plus `X-RateLimit-Limit`, `Remaining` and `Reset`.
- The key is the **authenticated principal**. Without login, the real IP.
- The client's plan defines C and r.
```

```notes
3 = "X-RateLimit-* is a convention: the IETF (Internet Engineering Task Force) only has a draft."
4 = "In X-Forwarded-For, `maxTrustedIndex(1)` trusts only our own hop. `trustAll` takes the first IP, which the client forges."
```

```python name=ideia.md
# The edge in FastAPI
The limit lives in the gateway or in a service middleware. On the client side it's useless: the client is the one abusing.
- Over the quota: **429** with `Retry-After`, plus `X-RateLimit-Limit`, `Remaining` and `Reset`.
- The key is the **authenticated principal**. Without login, the real IP.
- The client's plan defines C and r.
```

```notes
3 = "X-RateLimit-* is a convention: the IETF (Internet Engineering Task Force) only has a draft."
4 = "uvicorn's `--forwarded-allow-ips` lists trusted proxies: it reads X-Forwarded-For from the right up to the first IP outside the list. With `*`, it takes the first, forgeable."
```

```go name=ideia.md
# The edge in Go
The limit lives in the gateway or in a service middleware. On the client side it's useless: the client is the one abusing.
- Over the quota: **429** with `Retry-After`, plus `X-RateLimit-Limit`, `Remaining` and `Reset`.
- The key is the **authenticated principal**. Without login, the real IP.
- The client's plan defines C and r.
```

```notes
3 = "X-RateLimit-* is a convention: the IETF (Internet Engineering Task Force) only has a draft."
4 = "r.RemoteAddr is whoever opened the connection: behind a proxy, it is the proxy. In X-Forwarded-For, read from the right, skipping only your own hops; the client can forge the rest."
```

```typescript name=ideia.md
# The edge in Node
The limit lives in the gateway or in a service middleware. On the client side it's useless: the client is the one abusing.
- Over the quota: **429** with `Retry-After`, plus `X-RateLimit-Limit`, `Remaining` and `Reset`.
- The key is the **authenticated principal**. Without login, the real IP.
- The client's plan defines C and r.
```

```notes
3 = "X-RateLimit-* is a convention: the IETF (Internet Engineering Task Force) only has a draft."
4 = "Fastify's `trustProxy` lists your proxies: request.ip is the first address, from the right of X-Forwarded-For, outside the list. With `true`, it takes the first, forgeable."
```

```ruby name=ideia.md
# The edge in Rails
The limit lives in the gateway or in a service middleware. On the client side it's useless: the client is the one abusing.
- Over the quota: **429** with `Retry-After`, plus `X-RateLimit-Limit`, `Remaining` and `Reset`.
- The key is the **authenticated principal**. Without login, the real IP.
- The client's plan defines C and r.
```

```notes
3 = "X-RateLimit-* is a convention: the IETF (Internet Engineering Task Force) only has a draft."
4 = "`request.remote_ip` reads X-Forwarded-For from the right up to the first untrusted IP. By default it trusts private networks and localhost; `trusted_proxies` replaces that list."
```

```csharp name=ideia.md
# The edge in ASP.NET Core
The limit lives in the gateway or in a service middleware. On the client side it's useless: the client is the one abusing.
- Over the quota: **429** with `Retry-After`, plus `X-RateLimit-Limit`, `Remaining` and `Reset`.
- The key is the **authenticated principal**. Without login, the real IP (`Connection.RemoteIpAddress`).
- The client's plan defines C and r.
```

```notes
3 = "X-RateLimit-* is a convention: the IETF (Internet Engineering Task Force) only has a draft. ASP.NET Core's limiter answers 503 by default, with no Retry-After."
4 = "`UseForwardedHeaders` reads X-Forwarded-For from the right, one hop by default, only from `KnownProxies` or `KnownIPNetworks`. Clear both lists and any caller is believed."
```

```php name=ideia.md
# The edge in PHP
The limit lives in the gateway or in a service middleware. On the client side it's useless: the client is the one abusing.
- Over the quota: **429** with `Retry-After`, plus `X-RateLimit-Limit`, `Remaining` and `Reset`.
- The key is the **authenticated principal**. Without login, the real IP (`$_SERVER['REMOTE_ADDR']`).
- The client's plan defines C and r.
```
```notes
3 = "X-RateLimit-* is a convention: the IETF (Internet Engineering Task Force) only has a draft."
4 = "Behind a proxy, REMOTE_ADDR is the proxy's address: nginx's realip module rewrites it, trusting only the `set_real_ip_from` addresses you list."
```

```panel
kind = "table"
track = "java"
title = "RequestRateLimiter (Spring Cloud Gateway)"
caption = "The same C and r from ch. 1, with the Lua script from ch. 2 underneath."
header = ["Parameter", "Means"]
rows = [
  ["`replenishRate`", "r: tokens per second"],
  ["`burstCapacity`", "C: the size of the burst"],
  ["`requestedTokens`", "tokens per request: an expensive search costs more"],
  ["`key-resolver`", "whose bucket it is"],
]
```

# Going deeper: what the interviewer digs into

- Rate doesn't limit work in progress: rate × time = requests in flight. I add a per-client concurrency limit.
- A per-client quota doesn't protect the fleet: load shedding by priority, with 503.
- The limiter has bottlenecks: hot key and multiple regions. Exactness isn't worth the latency.

## incidente-relatorio.log

{{quiz:c4-incident-1}}

## ideia.md

```md
# Slots in flight and a full fleet
- Slots in Redis: `ZREMRANGEBYSCORE` clears the orphans, `ZCARD` counts, `ZADD` enters, `ZREM` leaves. In a Lua script.
- **Load shedding** (Stripe): a slice reserved for critical traffic. Under saturation, drop tests first, then reads, then writes.
- I count refusals by reason (quota, concurrency, shedding) and watch **goodput** and the critical path's latency against the **SLO** (Service Level Objective).
```

```notes
2 = "A borrowed resource has a deadline, like the Metropolis's leases: a dead pod's slot expires on its own."
```

```panel
kind = "list"
title = "Layered key on login"
items = [
  "IPv6 by the /64 prefix, not by the whole address.",
  "Failures per username, against credential stuffing.",
  "A global limit on the endpoint.",
]
```

```panel
kind = "list"
title = "The limiter's own bottlenecks"
items = [
  "**Hot key**: in Redis Cluster each key lives on a single shard. A huge client puts the whole load of its bucket on one node.",
  "**Multiple regions**: a global counter makes every request cross regions, tens of ms more. A counter per region accepts going over the limit for moments.",
  "**Refusing costs**: each refused request is still received, authenticated and looked up in Redis. Volume above capacity is stopped earlier, at the edge.",
]
```
