+++
title = "DNS, domains and hosting"
npc = "Ms. Lúmen"
hello = [
  "Psst, keep it down, the lighthouse is answering.",
  "Every boat asks me the way. I write down the answer with an expiry date.",
]
after = "Expired, ask again. Never expires, lost boat."

[techniques.lower-ttl-first]
name = "Lower the TTL first"
desc = "Days before the migration, a 60 s TTL; wait for the old one to expire and only then change the IP."

[techniques.jvm-dns-ttl]
name = "JVM TTL under control"
desc = "Short networkaddress.cache.ttl, up to 60 s, never -1; failures stay cached for 10 s."

[techniques.alias-at-apex]
name = "ALIAS at the apex"
desc = "The root domain doesn't accept a CNAME; use the provider's ALIAS or CNAME flattening."
+++

# From name to IP, with an expiry date

- The answer comes from a chain: stub, recursive, root, TLD, authoritative. Only the authoritative has the official answer.
- Every answer, even the referrals, stays cached for its TTL. That's why almost nothing goes up to the root.
- DNS doesn't announce changes: everything ends by expiring. "Propagation" is caches expiring.

## ideia.md

```md
# From name to IP, with an expiry date
- **DNS** (Domain Name System) turns a name into an **IP** (Internet Protocol) address.
- Your app asks the operating system's **stub resolver**.
- It asks the **recursive resolver**, which walks the tree: root, **TLD** (Top-Level Domain) and authoritative.
- The root knows the TLDs. The TLD knows the authoritative. Only the authoritative knows the official answer.
- Each answer carries a **TTL** (Time To Live) and stays cached, like the switchboard operator's sticky note.
- Nobody announces a change: everything ends by expiring.
```

```notes
3 = "`/etc/resolv.conf` says which recursive resolver to ask."
4 = "The provider's, the VPC's (Virtual Private Cloud) or a public one like 8.8.8.8."
```

```panel
kind = "table"
title = "Real TTLs at each hop"
caption = "Real output of dig +trace, Oct/2026."
header = ["Who answered", "What it stored", "TTL"]
rows = [
  ["root", "NS (Name Server) of `br.`", "172,800 s"],
  ["`.br`", "the domain's NS", "3,600 s"],
  ["authoritative", "the final record", "60 s"],
]
```

## Resolver.java

```java
import java.util.*;

public class Resolver {
    record Answer(String value, long expiresAt) {}
    // whom it asks, what it stores and the TTL (s)
    static String[][] tree = {
        {"root", "NS of br.", "a.dns.br", "172800"},
        {".br", "NS of example", "ns1.prov", "3600"},
        {"authoritative", "A api", "203.0.113.20", "60"},
    };
    static Map<String, Answer> cache = new HashMap<>();

    static String resolve(long now) {
        List<String> asked = new ArrayList<>();
        String value = null;
        for (String[] level : tree) {
            Answer r = cache.get(level[1]);
            if (r == null || now >= r.expiresAt()) {
                asked.add(level[0]);
                long ttl = Long.parseLong(level[3]);
                r = new Answer(level[2], now + ttl);
                cache.put(level[1], r);
            }
            value = r.value();
        }
        String who = asked.isEmpty()
            ? "nobody (cache)" : asked.toString();
        return value + "  asked " + who;
    }

    public static void main(String[] args) {
        for (long t : new long[] {0, 30, 61, 4000}) {
            System.out.printf("t=%4ds  %s%n",
                t, resolve(t));
        }
    }
}
```

```output
t=   0s  203.0.113.20  asked [root, .br, authoritative]
t=  30s  203.0.113.20  asked nobody (cache)
t=  61s  203.0.113.20  asked [authoritative]
t=4000s  203.0.113.20  asked [.br, authoritative]
```

```notes
6 = "Each line is a referral. The resolver stores even the referrals."
8 = "The .br NS expired at 3,600 s. The root's lasts 2 days: at t=4000 it is still cached."
```

```rust name=resolver.rs
use std::collections::HashMap;

struct Answer {
    value: &'static str,
    expires_at: u64,
}

// whom it asks, what it stores, the answer and the TTL (s)
const TREE: [(&str, &str, &str, u64); 3] = [
    ("root", "NS of br.", "a.dns.br", 172800),
    (".br", "NS of example", "ns1.prov", 3600),
    ("authoritative", "A api", "203.0.113.20", 60),
];

fn resolve(cache: &mut HashMap<&str, Answer>, now: u64) -> String {
    let mut asked = Vec::new();
    let mut value = "";
    for (who, key, answer, ttl) in TREE {
        if cache.get(key).is_none_or(|r| now >= r.expires_at) {
            asked.push(who);
            cache.insert(key, Answer { value: answer, expires_at: now + ttl });
        }
        value = cache[key].value;
    }
    let who = if asked.is_empty() {
        "nobody (cache)".to_string()
    } else {
        format!("[{}]", asked.join(", "))
    };
    format!("{value}  asked {who}")
}

fn main() {
    let mut cache = HashMap::new();
    for t in [0, 30, 61, 4000] {
        println!("t={t:4}s  {}", resolve(&mut cache, t));
    }
}
```

```output
t=   0s  203.0.113.20  asked [root, .br, authoritative]
t=  30s  203.0.113.20  asked nobody (cache)
t=  61s  203.0.113.20  asked [authoritative]
t=4000s  203.0.113.20  asked [.br, authoritative]
```

```notes
11 = "The .br NS expired at 3,600 s. The root's lasts 2 days: at t=4000 it is still cached."
18 = "Each iteration is a referral. The resolver stores even the referrals."
```

```python name=resolver.py
TREE = [
    # whom it asks, what it stores, the answer and the TTL (s)
    ("root", "NS of br.", "a.dns.br", 172800),
    (".br", "NS of example", "ns1.prov", 3600),
    ("authoritative", "A api", "203.0.113.20", 60),
]

Cache = dict[str, tuple[str, int]]  # key -> (answer, expires at)


def resolve(cache: Cache, now: int) -> str:
    asked = []
    value = ""
    for who, key, answer, ttl in TREE:
        if key not in cache or now >= cache[key][1]:
            asked.append(who)
            cache[key] = (answer, now + ttl)
        value = cache[key][0]
    who = f"[{', '.join(asked)}]" if asked else "nobody (cache)"
    return f"{value}  asked {who}"


cache: Cache = {}
for t in (0, 30, 61, 4000):
    print(f"t={t:4}s  {resolve(cache, t)}")
```

```output
t=   0s  203.0.113.20  asked [root, .br, authoritative]
t=  30s  203.0.113.20  asked nobody (cache)
t=  61s  203.0.113.20  asked [authoritative]
t=4000s  203.0.113.20  asked [.br, authoritative]
```

```notes
15 = "Each level is cached on its own, with its own TTL: at t=61 only the A record has expired."
```

```go name=resolver.go
package main

import (
	"fmt"
	"strings"
)

type answer struct {
	value     string
	expiresAt int64
}

// whom it asks, what it stores, the answer and the TTL (s)
var tree = []struct {
	who, key, value string
	ttl             int64
}{
	{"root", "NS of br.", "a.dns.br", 172800},
	{".br", "NS of example", "ns1.prov", 3600},
	{"authoritative", "A api", "203.0.113.20", 60},
}

var cache = map[string]answer{}

func resolve(now int64) string {
	var asked []string
	var value string
	for _, level := range tree {
		r, ok := cache[level.key]
		if !ok || now >= r.expiresAt {
			asked = append(asked, level.who)
			r = answer{level.value, now + level.ttl}
			cache[level.key] = r
		}
		value = r.value
	}
	who := "nobody (cache)"
	if len(asked) > 0 {
		who = "[" + strings.Join(asked, ", ") + "]"
	}
	return value + "  asked " + who
}

func main() {
	for _, t := range []int64{0, 30, 61, 4000} {
		fmt.Printf("t=%4ds  %s\n", t, resolve(t))
	}
}
```

```output
t=   0s  203.0.113.20  asked [root, .br, authoritative]
t=  30s  203.0.113.20  asked nobody (cache)
t=  61s  203.0.113.20  asked [authoritative]
t=4000s  203.0.113.20  asked [.br, authoritative]
```

```notes
18 = "Each line is a referral. The resolver stores even the referrals."
19 = "The .br NS expired at 3,600 s. The root's lasts 2 days: at t=4000 it is still cached."
```

```typescript name=resolver.ts
type Answer = { value: string; expiresAt: number };

// who is asked, what is stored, the answer and the TTL (s)
const tree = [
  ["root", "NS of br.", "a.dns.br", 172800],
  [".br", "NS of lojaexemplo", "ns1.prov", 3600],
  ["authoritative", "A api", "203.0.113.20", 60],
] as const;

const cache = new Map<string, Answer>();

function resolve(now: number): string {
  const asked: string[] = [];
  let value = "";
  for (const [who, key, answer, ttl] of tree) {
    let stored = cache.get(key);
    if (!stored || now >= stored.expiresAt) {
      asked.push(who);
      stored = { value: answer, expiresAt: now + ttl };
      cache.set(key, stored);
    }
    value = stored.value;
  }
  const to = asked.length
    ? `[${asked.join(", ")}]`
    : "nobody (cache)";
  return `${value}  asked ${to}`;
}

for (const t of [0, 30, 61, 4000]) {
  console.log(`t=${String(t).padStart(4)}s  ${resolve(t)}`);
}
```

```output
t=   0s  203.0.113.20  asked [root, .br, authoritative]
t=  30s  203.0.113.20  asked nobody (cache)
t=  61s  203.0.113.20  asked [authoritative]
t=4000s  203.0.113.20  asked [.br, authoritative]
```

```notes
5 = "Each line is a referral. The resolver stores even the referrals."
6 = "The .br NS expired at 3,600 s. The root's lasts 2 days: at t=4000 it is still cached."
```

```kotlin name=resolver.kt
data class Level(val who: String, val key: String,
    val answer: String, val ttl: Long)

data class Answer(val value: String, val expiresAt: Long)

// whom it asks, what it stores, the answer and the TTL (s)
val tree = listOf(
    Level("root", "NS of br.", "a.dns.br", 172800),
    Level(".br", "NS of example", "ns1.prov", 3600),
    Level("authoritative", "A api", "203.0.113.20", 60),
)

fun resolve(cache: MutableMap<String, Answer>, now: Long): String {
    val asked = mutableListOf<String>()
    var value = ""
    for ((who, key, answer, ttl) in tree) {
        var hit = cache[key]
        if (hit == null || now >= hit.expiresAt) {
            asked += who
            hit = Answer(answer, now + ttl)
            cache[key] = hit
        }
        value = hit.value
    }
    val who =
        if (asked.isEmpty()) "nobody (cache)" else "$asked"
    return "$value  asked $who"
}

fun main() {
    val cache = mutableMapOf<String, Answer>()
    for (t in listOf(0, 30, 61, 4000)) {
        val line = resolve(cache, t.toLong())
        println("t=${"%4d".format(t)}s  $line")
    }
}
```

```output
t=   0s  203.0.113.20  asked [root, .br, authoritative]
t=  30s  203.0.113.20  asked nobody (cache)
t=  61s  203.0.113.20  asked [authoritative]
t=4000s  203.0.113.20  asked [.br, authoritative]
```

```notes
7 = "Each line is a referral. The resolver stores even the referrals."
9 = "The .br NS expired at 3,600 s. The root's lasts 2 days: at t=4000 it is still cached."
```

```php name=resolver.php
<?php

declare(strict_types=1);

// who is asked, what it stores and the TTL (s)
const TREE = [
    ["root", "NS of br.", "a.dns.br", 172800],
    [".br", "NS of shopexample", "ns1.prov", 3600],
    ["authoritative", "A api", "203.0.113.20", 60],
];

/** @param array<string, array{string, int}> $cache */
function resolve(array &$cache, int $now): string
{
    $asked = [];
    $value = "";
    foreach (TREE as [$who, $key, $answer, $ttl]) {
        if (!isset($cache[$key]) || $now >= $cache[$key][1]) {
            $asked[] = $who;
            $cache[$key] = [$answer, $now + $ttl];
        }
        $value = $cache[$key][0];
    }
    $list = $asked
        ? "[" . implode(", ", $asked) . "]"
        : "nobody (cache)";
    return "$value  asked $list";
}

$cache = [];
foreach ([0, 30, 61, 4000] as $t) {
    printf("t=%4ds  %s\n", $t, resolve($cache, $t));
}
```

```output
t=   0s  203.0.113.20  asked [root, .br, authoritative]
t=  30s  203.0.113.20  asked nobody (cache)
t=  61s  203.0.113.20  asked [authoritative]
t=4000s  203.0.113.20  asked [.br, authoritative]
```

```notes
18 = "It only asks for what it does not know or what has expired: each answer has its own lifetime."
20 = "Each row is a referral, and the resolver stores it too."
```

```panel
kind = "list"
title = "Measure it on your machine"
items = [
  "`dig +trace +nodnssec www.mercadolivre.com.br`",
  "`dig www.registro.br +noall +answer` twice: the TTL goes down.",
]
```

# The caches that hold on to the old IP

- The JVM ignores the record's TTL: hits for 30 s, failures for 10 s. With -1, forever.
- Worst case for an old IP after the change: record TTL + JVM time.
- DNS is only queried when a connection opens: the pool stays on the old IP until it dies.

## ideia.md

```md
# Who keeps the old IP
- There are layers of cache: **JVM** (Java Virtual Machine), operating system and resolver.
- The ones that respect the TTL expire together: the resolver passes on the TTL already decremented.
- The JVM **ignores the TTL**: 30 s for hits, 10 s for failures, and `-1` is forever.
- The pool doesn't even ask DNS: only when opening a new connection.
```

```notes
4 = "The security manager (which makes it -1) was disabled for good in Java 24, but old images still inherit -1."
5 = "An open connection only goes back to DNS when it dies or is recycled: in HikariCP, by `maxLifetime` (30 min by default)."
```

```panel
kind = "flow"
title = "Who keeps the answer"
caption = "Worst case: record TTL + JVM time."
steps = [
  "App",
  "JVM cache",
  "Operating system",
  "Resolver",
  "Authoritative",
]
```

## DnsCache.java

```java
public class DnsCache {
    record Entry(String ip, long expiresAt) {}

    static String authoritative = "203.0.113.10";
    static final long RECORD_TTL = 300; // set by the owner
    static final long JVM_TTL = 30; // ignores the record
    static Entry resolver, jvm;

    static String left(Entry e, long t) {
        return ", " + (e.expiresAt() - t) + " s left";
    }

    static String resolve(long t) {
        if (jvm != null && t < jvm.expiresAt())
            return jvm.ip() + " ← JVM cache"
                + left(jvm, t);
        String from = "resolver cache";
        if (resolver != null
            && t < resolver.expiresAt())
            from += left(resolver, t);
        else {
            resolver = new Entry(authoritative,
                t + RECORD_TTL);
            from = "asked the authoritative";
        }
        jvm = new Entry(resolver.ip(), t + JVM_TTL);
        return resolver.ip() + " ← " + from;
    }

    public static void main(String[] args) {
        long[] ts = {0, 20, 40, 100, 295, 310, 330};
        long seen = -1;
        for (long t : ts) {
            if (t == 100) {
                authoritative = "198.51.100.20";
                System.out.println("--- IP changed ---");
            }
            String r = resolve(t);
            if (t >= 100 && seen < 0
                && r.startsWith(authoritative)) seen = t;
            System.out.printf("t=%3ds  %s%n", t, r);
        }
        System.out.println("New IP at t=" + seen + "s");
        System.out.println("Worst case: "
            + (RECORD_TTL + JVM_TTL) + " s");
    }
}
```

```output
t=  0s  203.0.113.10 ← asked the authoritative
t= 20s  203.0.113.10 ← JVM cache, 10 s left
t= 40s  203.0.113.10 ← resolver cache, 260 s left
--- IP changed ---
t=100s  203.0.113.10 ← resolver cache, 200 s left
t=295s  203.0.113.10 ← resolver cache, 5 s left
t=310s  203.0.113.10 ← JVM cache, 15 s left
t=330s  198.51.100.20 ← asked the authoritative
New IP at t=330s
Worst case: 330 s
```

```notes
6 = "The JVM's own time, not the record's."
26 = "At t=295 the JVM stored the old IP the resolver still gave. At t=310 the resolver already has the new one; the JVM doesn't."
```

```panel
kind = "list"
title = "How to set it in Spring Boot"
items = [
  "`Security.setProperty(\"networkaddress.cache.ttl\", \"10\")` before `SpringApplication.run`.",
  "Or in the container: `JAVA_TOOL_OPTIONS=\"-Dsun.net.inetaddr.ttl=10\"`.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-failover-banco.log

{{quiz:c2-incident-1}}

# DNS cache in Rust {track=rust}

- The standard library asks the operating system on every call, keeps nothing and hides the TTL.
- A cache lives where you add one: a DNS library or your own code.
- The policy is yours: follow the TTL that is left, cap it, keep failures for seconds.

## ideia.md

```md
# Who keeps the old IP in a Rust service
- `ToSocketAddrs` (used by `TcpStream::connect("host:port")`) asks the **operating system** on every call. The standard library has **no DNS cache** and hides the **TTL**.
- The system and the resolver respect the TTL, as in any language.
- The process only has the cache **your library or code** brings.
- An HTTP client's **pool** keeps connections, not names: DNS is asked only when a connection opens.
- A `SocketAddr` is just a number: nothing in it says when to ask again.
```

```notes
4 = "In `hickory-resolver`: `positive_max_ttl`, and `negative_max_ttl` for failures."
5 = "`reqwest` keeps an idle connection for 90 s by default. A busy one never goes idle."
```

## dns_cache.rs

```rust
const RECORD_TTL: u64 = 300; // set by the owner
const MAX_TTL: u64 = 60; // our own cap, the record may say more

struct Entry {
    ip: &'static str,
    expires_at: u64,
}

impl Entry {
    fn left(&self, t: u64) -> String {
        format!(", {} s left", self.expires_at - t)
    }
}

struct Dns {
    authoritative: &'static str,
    resolver: Option<Entry>,
    app: Option<Entry>,
}

impl Dns {
    fn resolve(&mut self, t: u64) -> String {
        if let Some(e) = self.app.as_ref().filter(|e| t < e.expires_at) {
            return format!("{} ← app cache{}", e.ip, e.left(t));
        }
        let from = match self.resolver.as_ref().filter(|e| t < e.expires_at) {
            Some(e) => format!("resolver cache{}", e.left(t)),
            None => {
                let ip = self.authoritative;
                self.resolver = Some(Entry { ip, expires_at: t + RECORD_TTL });
                "asked the authoritative".to_string()
            }
        };
        let r = self.resolver.as_ref().unwrap();
        // keep what is left of the TTL, up to the cap
        let ttl = (r.expires_at - t).min(MAX_TTL);
        self.app = Some(Entry { ip: r.ip, expires_at: t + ttl });
        format!("{} ← {from}", r.ip)
    }
}

fn main() {
    let mut dns = Dns { authoritative: "203.0.113.10", resolver: None, app: None };
    let mut seen = None;
    for t in [0, 20, 40, 100, 295, 310, 330] {
        if t == 100 {
            dns.authoritative = "198.51.100.20";
            println!("--- IP changed ---");
        }
        let r = dns.resolve(t);
        if t >= 100 && seen.is_none() && r.starts_with(dns.authoritative) {
            seen = Some(t);
        }
        println!("t={t:3}s  {r}");
    }
    println!("New IP at t={}s", seen.unwrap());
    println!("Worst case: {RECORD_TTL} s");
}
```

```output
t=  0s  203.0.113.10 ← asked the authoritative
t= 20s  203.0.113.10 ← app cache, 40 s left
t= 40s  203.0.113.10 ← app cache, 20 s left
--- IP changed ---
t=100s  203.0.113.10 ← resolver cache, 200 s left
t=295s  203.0.113.10 ← resolver cache, 5 s left
t=310s  198.51.100.20 ← asked the authoritative
t=330s  198.51.100.20 ← app cache, 40 s left
New IP at t=310s
Worst case: 300 s
```

```notes
2 = "Our own limit on trusting an answer, like `positive_max_ttl` in `hickory-resolver`."
36 = "The app keeps the TTL that is left, not a fresh one: it expires with the resolver's copy."
45 = "At t=295 the old IP has 5 s left. At t=310 both copies have expired."
```

```panel
kind = "list"
title = "Where to set it"
items = [
  "`hickory-resolver`: `ResolverOpts` with `positive_max_ttl` and `negative_max_ttl`.",
  "`reqwest`: `pool_idle_timeout`; rebuild the client now and then.",
]
```

## armadilha.rs

{{quiz:c2-trap-2}}

## incidente-failover-banco.log

{{quiz:c2-incident-2}}

# DNS cache in Python {track=python}

- The standard library asks the system every time and hides the TTL.
- A cache exists only if you add one.
- Follow the TTL that is left and cap it.

## ideia.md

```md
# Who keeps the old IP in a Python service
- `socket.getaddrinfo` asks the **operating system**. No **DNS cache**, no visible **TTL**.
- The system and the resolver respect the TTL.
- The process only has the cache you bring.
- A **pool** (`httpx.Client`) keeps connections, not names.
- An IP is just a string, with no expiry.
```

```notes
4 = "`dnspython` can cache by TTL."
5 = "A busy connection never goes idle."
```

## dns_cache.py

```python
RECORD_TTL = 300  # set by the owner
MAX_TTL = 60  # our own cap, the record may say more


class Dns:
    def __init__(self, authoritative: str) -> None:
        self.authoritative = authoritative
        self.resolver = ("", 0)  # ip, expires at
        self.app = ("", 0)

    def resolve(self, t: int) -> tuple[str, str]:
        ip, expires_at = self.app
        if t < expires_at:
            return ip, f"app cache, {expires_at - t} s left"
        ip, expires_at = self.resolver
        if t < expires_at:
            source = f"resolver cache, {expires_at - t} s left"
        else:
            ip, expires_at = self.authoritative, t + RECORD_TTL
            self.resolver = (ip, expires_at)
            source = "asked the authoritative"
        # keep what is left of the TTL, up to the cap
        self.app = (ip, t + min(expires_at - t, MAX_TTL))
        return ip, source


dns = Dns("203.0.113.10")
seen = None
for t in (0, 20, 40, 100, 295, 310, 330):
    if t == 100:
        dns.authoritative = "198.51.100.20"
        print("--- IP changed ---")
    ip, source = dns.resolve(t)
    if seen is None and ip == "198.51.100.20":
        seen = t
    print(f"t={t:3}s  {ip} ← {source}")
print(f"New IP at t={seen}s")
print(f"Worst case: {RECORD_TTL} s")
```

```output
t=  0s  203.0.113.10 ← asked the authoritative
t= 20s  203.0.113.10 ← app cache, 40 s left
t= 40s  203.0.113.10 ← app cache, 20 s left
--- IP changed ---
t=100s  203.0.113.10 ← resolver cache, 200 s left
t=295s  203.0.113.10 ← resolver cache, 5 s left
t=310s  198.51.100.20 ← asked the authoritative
t=330s  198.51.100.20 ← app cache, 40 s left
New IP at t=310s
Worst case: 300 s
```

```notes
2 = "Our own cap on trust."
23 = "Keeps the TTL that is left: expires with the resolver's copy."
38 = "At t=310 both copies have expired."
```

## armadilha.py

{{quiz:c2-trap-3}}

## incidente-failover-banco.log

{{quiz:c2-incident-3}}

# DNS cache in Go {track=go}

- Go's `net` package keeps no DNS cache.
- A pooled connection doesn't look the name up again.
- If you cache, cap the time and let the old entry die.

## ideia.md

```md
# Who keeps the old IP in a Go service
- `net.Resolver`'s `LookupHost` asks on every call: no **DNS cache**, no visible **TTL**.
- The operating system and the recursive resolver may cache, and they respect the TTL.
- The process only has the cache you bring.
- `http.Transport` keeps connections, not names: DNS is only asked when it dials.
```

```notes
2 = "The **TTL** (Time To Live) says how long an answer may be kept."
5 = "`http.DefaultTransport` drops connections idle for 90 s."
```

```panel
kind = "list"
title = "Where to set it"
items = [
  "`http.Transport`: `IdleConnTimeout`, `CloseIdleConnections`.",
  "`net.Resolver`: `PreferGo` and `Dial` pick the DNS server.",
]
```

## dns_cache.go

```go
package main

import "fmt"

const (
	recordTTL = 300 // set by the owner
	maxTTL    = 60  // our own cap, the record may say more
)

type entry struct {
	ip        string
	expiresAt int
}

type dns struct {
	authoritative string
	resolver, app entry
}

func (d *dns) resolve(t int) (string, string) {
	if t < d.app.expiresAt {
		return d.app.ip, fmt.Sprintf("app cache, %d s left",
			d.app.expiresAt-t)
	}
	source := "asked the authoritative"
	if t < d.resolver.expiresAt {
		source = fmt.Sprintf("resolver cache, %d s left",
			d.resolver.expiresAt-t)
	} else {
		d.resolver = entry{d.authoritative, t + recordTTL}
	}
	// keep what is left of the TTL, up to the cap
	left := min(d.resolver.expiresAt-t, maxTTL)
	d.app = entry{d.resolver.ip, t + left}
	return d.app.ip, source
}

func main() {
	d := &dns{authoritative: "203.0.113.10"}
	seen := -1
	for _, t := range []int{0, 20, 40, 100, 295, 310, 330} {
		if t == 100 {
			d.authoritative = "198.51.100.20"
			fmt.Println("--- IP changed ---")
		}
		ip, source := d.resolve(t)
		if seen < 0 && ip == "198.51.100.20" {
			seen = t
		}
		fmt.Printf("t=%3ds  %s <- %s\n", t, ip, source)
	}
	fmt.Printf("New IP at t=%ds\n", seen)
	fmt.Printf("Worst case: %d s\n", recordTTL)
}
```

```output
t=  0s  203.0.113.10 <- asked the authoritative
t= 20s  203.0.113.10 <- app cache, 40 s left
t= 40s  203.0.113.10 <- app cache, 20 s left
--- IP changed ---
t=100s  203.0.113.10 <- resolver cache, 200 s left
t=295s  203.0.113.10 <- resolver cache, 5 s left
t=310s  198.51.100.20 <- asked the authoritative
t=330s  198.51.100.20 <- app cache, 40 s left
New IP at t=310s
Worst case: 300 s
```

```notes
33 = "Keeps only the TTL left."
```

## armadilha.go

{{quiz:c2-trap-4}}

## incidente-failover-banco.log

{{quiz:c2-incident-4}}

# DNS cache in TypeScript {track=js-ts}

- Node's `dns.lookup` keeps no cache: every call asks the system.
- A pooled connection does not look the name up again.
- If you cache, set a cap and let the old entry die.

## ideia.md

```md
# Who keeps the old IP in a Node service
- `http`, `net` and `fetch` use `dns.lookup`, which always asks the system: no **DNS cache**, no visible **TTL**.
- The operating system and the resolver may cache, and they respect the TTL.
- `dns.resolve4` talks straight to the DNS server and, with `{ ttl: true }`, shows the TTL.
- The `Agent` keeps connections, not names: DNS is only asked when it opens one.
```

```notes
2 = "The **TTL** (Time To Live) says for how long the answer may stay cached."
5 = "`http.globalAgent` closes connections idle for 5 s."
```

```panel
kind = "list"
title = "Where to tune"
items = [
  "`Agent`: `keepAlive`, `maxFreeSockets`, `destroy()`.",
  "`lookup`: an option of `http.request` and `net.connect`, where your cache plugs in.",
  "`dns.Resolver`: `setServers` picks the DNS server.",
]
```

## dns_cache.ts

```typescript
const recordTtl = 300; // set by the owner
const maxTtl = 60; // our cap, the record may say more

type Entry = { ip: string; expiresAt: number };

let authoritative = "203.0.113.10";
let recursive: Entry = { ip: "", expiresAt: 0 };
let app: Entry = { ip: "", expiresAt: 0 };

function resolve(t: number): [string, string] {
  if (t < app.expiresAt) {
    const left = app.expiresAt - t;
    return [app.ip, `app cache, ${left} s left`];
  }
  let source = "asked the authoritative";
  if (t < recursive.expiresAt) {
    const left = recursive.expiresAt - t;
    source = `resolver cache, ${left} s left`;
  } else {
    const expiresAt = t + recordTtl;
    recursive = { ip: authoritative, expiresAt };
  }
  // keeps the TTL left, up to the cap
  const left = Math.min(recursive.expiresAt - t, maxTtl);
  app = { ip: recursive.ip, expiresAt: t + left };
  return [app.ip, source];
}

let seen: number | undefined;
for (const t of [0, 20, 40, 100, 295, 310, 330]) {
  if (t === 100) {
    authoritative = "198.51.100.20";
    console.log("--- IP changed ---");
  }
  const [ip, source] = resolve(t);
  if (ip === "198.51.100.20") seen ??= t;
  const time = String(t).padStart(3);
  console.log(`t=${time}s  ${ip} <- ${source}`);
}
console.log(`New IP at t=${seen}s`);
console.log(`Worst case: ${recordTtl} s`);
```

```output
t=  0s  203.0.113.10 <- asked the authoritative
t= 20s  203.0.113.10 <- app cache, 40 s left
t= 40s  203.0.113.10 <- app cache, 20 s left
--- IP changed ---
t=100s  203.0.113.10 <- resolver cache, 200 s left
t=295s  203.0.113.10 <- resolver cache, 5 s left
t=310s  198.51.100.20 <- asked the authoritative
t=330s  198.51.100.20 <- app cache, 40 s left
New IP at t=310s
Worst case: 300 s
```

```notes
24 = "Keeps only the TTL left."
```

## armadilha.ts

{{quiz:c2-trap-5}}

## incidente-failover-banco.log

{{quiz:c2-incident-5}}

# DNS cache in Kotlin {track=kotlin}

- Kotlin uses the JVM cache: 30 s for hits, 10 s for failures.
- Set the time before the first lookup.
- An already open connection does not look the name up again.

## ideia.md

```md
# Who keeps the old IP in a Kotlin service
- Kotlin resolves names with `InetAddress`, which has its own **cache**.
- That cache ignores the record's **TTL** (Time To Live): 30 s for hits, 10 s for failures, and `-1` is forever.
- To change the time, set `networkaddress.cache.ttl` before the first lookup.
- On a miss, `getByName` blocks its thread, even on `Dispatchers.Default`.
- `Socket.connect` takes an `InetSocketAddress`: host and port.
```

```notes
4 = "The security manager, which made it -1, was permanently disabled in Java 24."
```

## dns_cache.kt

```kotlin
import java.io.File
import java.net.InetAddress
import java.security.Security

const val NAME = "api.example.com"

fun main() {
    // a private "DNS": the JVM reads names from this file
    val zone = File.createTempFile("zone", ".txt")
    zone.deleteOnExit()
    zone.writeText("203.0.113.10 $NAME\n")
    System.setProperty("jdk.net.hosts.file", zone.path)
    // before the first lookup; the default is 30 s
    Security.setProperty("networkaddress.cache.ttl", "2")

    fun show(moment: String) {
        val ip = InetAddress.getByName(NAME).hostAddress
        println("$moment: $ip")
    }

    show("first lookup")
    zone.writeText("198.51.100.20 $NAME\n")
    println("--- IP changed ---")
    show("right after")
    Thread.sleep(3000)
    show("3 s later")
}
```

```output
first lookup: 203.0.113.10
--- IP changed ---
right after: 203.0.113.10
3 s later: 198.51.100.20
```

```notes
12 = "A JDK test property, not for production."
14 = "Read on first use of the cache. Changing it later has no effect."
```

```panel
kind = "list"
title = "How to set the time"
items = [
  "In the container: `JAVA_TOOL_OPTIONS=\"-Dsun.net.inetaddr.ttl=10\"`.",
]
```

## armadilha.kt

{{quiz:c2-trap-6}}

## incidente-failover-banco.log

{{quiz:c2-incident-6}}

# DNS cache in PHP {track=php}

- Under PHP-FPM, the curl handle and its DNS cache die with the request.
- In a worker that reuses the handle, the cache lasts 120 s, whatever the TTL.
- An open connection does not look the name up.

## ideia.md

```md
# Who keeps the old IP in a PHP service
- PHP has no DNS cache of its own: the system resolves, or libcurl does.
- `curl_init('https://api.example.com')` gives a handle, with its own cache.
- In PHP the lifetime is 120 s (plain curl, 60), not the **TTL** (Time To Live).
- `curl_share_init_persistent` (PHP 8.5) creates a share that outlives the request.
- `CURLOPT_MAXAGE_CONN` limits idle time; `CURLOPT_MAXLIFETIME_CONN`, the connection's age.
```

```notes
2 = "`dns_get_record` returns the TTL."
4 = "`CURLOPT_DNS_CACHE_TIMEOUT` changes the lifetime; `-1` is forever."
```

## dns_cache.php

```php
<?php

declare(strict_types=1);

const RECORD_TTL = 300; // set by the owner
const CURL_TTL = 120;     // PHP default, ignores the record

final class Dns
{
    public string $authoritative = "203.0.113.10";
    /** @var array{string, int} */
    private array $recursive = ["", 0];
    /** @var array{string, int} */
    private array $curl = ["", 0];

    public function resolve(int $t): string
    {
        [$ip, $expiresAt] = $this->curl;
        if ($t < $expiresAt) {
            return "$ip <- curl cache, " . $expiresAt - $t . " s left";
        }
        $source = "asked the authoritative";
        [$ip, $expiresAt] = $this->recursive;
        if ($t < $expiresAt) {
            $source = "recursive cache, " . $expiresAt - $t . " s left";
        } else {
            $this->recursive = [$this->authoritative, $t + RECORD_TTL];
        }
        $this->curl = [$this->recursive[0], $t + CURL_TTL];
        return "{$this->curl[0]} <- $source";
    }
}

$dns = new Dns();
$seen = null;
foreach ([0, 20, 130, 200, 260, 310, 380] as $t) {
    if ($t === 200) {
        $dns->authoritative = "198.51.100.20";
        echo "--- the IP changed ---\n";
    }
    $answer = $dns->resolve($t);
    if (str_starts_with($answer, "198.51.100.20")) {
        $seen ??= $t;
    }
    printf("t=%3ds  %s\n", $t, $answer);
}
echo "new IP at t={$seen}s\n";
echo "Worst case: ", RECORD_TTL + CURL_TTL, " s\n";
```

```output
t=  0s  203.0.113.10 <- asked the authoritative
t= 20s  203.0.113.10 <- curl cache, 100 s left
t=130s  203.0.113.10 <- recursive cache, 170 s left
--- the IP changed ---
t=200s  203.0.113.10 <- curl cache, 50 s left
t=260s  203.0.113.10 <- recursive cache, 40 s left
t=310s  203.0.113.10 <- curl cache, 70 s left
t=380s  198.51.100.20 <- asked the authoritative
new IP at t=380s
Worst case: 420 s
```

```notes
6 = "PHP's curl uses 120 s."
27 = "The recursive resolver honors the owner's TTL."
```


## armadilha.php

{{quiz:c2-trap-7}}

## incidente-failover-banco.log

{{quiz:c2-incident-7}}

# Records and a migration without surprises

- The registrar and the TLD say who answers for the domain. From the zone down, it's all yours.
- A CNAME can't coexist with another record, and the apex has SOA and NS: at the apex, ALIAS or CNAME flattening.
- A migration without surprises: lower the TTL days before, switch, keep the old server until traffic hits zero, raise the TTL.

## ideia.md

```md
# Read the domain from right to left
- In `example.com.br`, **br** is the TLD and **example** is the name you rented.
- The **registrar** tells the TLD which NS answer for it. From there down (api., www.) is your **zone**.
- A **CNAME** (Canonical Name) points one name to another and costs one more resolution.
- A name with a CNAME can't have any other record. The apex has **SOA** (Start of Authority) and NS: no CNAME at the apex.
```

```notes
4 = "Route 53's ALIAS and Cloudflare's flattening resolve the target at the provider and return an A."
```

```panel
kind = "table"
title = "Zone records"
header = ["Type", "What it's for", "Example"]
rows = [
  ["A / AAAA", "name to IPv4 / IPv6", "`api 300 IN A 203.0.113.10`"],
  ["CNAME", "alias to another name", "`www 300 IN CNAME example.netlify.app.`"],
  ["MX", "the domain's e-mail (Mail Exchange)", "`@ 3600 IN MX 10 mx.example.net.`"],
  ["TXT", "free text: verification, SPF, DKIM", "`@ 3600 IN TXT \"v=spf1 ...\"`"],
  ["NS", "who answers for the zone", "`@ 3600 IN NS ns1.example.net.`"],
]
```

## incidente-migracao.log

{{quiz:c3-incident-1}}

# Where the service lives

- Hosting is deciding who takes care of each layer: system, Java, network, TLS, deploy and scale.
- A VPS is cheap but the operations are yours. A PaaS delivers the rest ready, with cost and limits. IaaS and Kubernetes pay off with many services and a platform team.
- On a PaaS, Spring listens on the port from PORT: server.port=${PORT:8080}.

## ideia.md

```md
# Who takes care of what
- Hosting is deciding who takes care of system, Java, network, **TLS** (Transport Layer Security), deploy and scale.
- **VPS** (Virtual Private Server): you take care of everything above the machine.
- **PaaS** (Platform as a Service): you hand over the jar or the image.
- **IaaS** (Infrastructure as a Service): you assemble the pieces.
- Choose by criteria: team, number of services, cost of operating, control.
```

```panel
kind = "table"
title = "Who takes care of what"
header = ["Model", "You take care of", "Watch out for"]
rows = [
  ["VPS", "system, Java, proxy, TLS, backup", "patches and disk are yours; scaling is manual"],
  ["PaaS", "code and configuration", "cost grows with scale; network and time limits"],
  ["IaaS + managed services", "architecture, network, automation", "many pieces; cost hard to predict"],
  ["Managed Kubernetes", "manifests, images, operations", "learning curve"],
  ["Serverless", "just the function", "JVM cold start and duration limit"],
]
```

```panel
kind = "list"
track = "php"
title = "PHP on a PaaS"
items = [
  "PHP-FPM speaks FastCGI, not HTTP: a web server (Nginx, Caddy, FrankenPHP) takes the requests in front.",
  "That server is what the platform sees: its configuration decides where to listen.",
]
```

## incidente-deploy-paas.log

{{quiz:c4-incident-1}}

# Deeper: DNS as a router and in Kubernetes

- DNS failover adds up detection, TTL, JVM cache and pools.
- DNS is a bad load balancer: weights split resolvers, not requests.
- In Kubernetes, ndots:5 multiplies queries, and a headless service returns one record per pod.

## incidente-failover-regiao.log

{{quiz:c5-incident-1}}

## roteamento.md

```md
# Who decides where the traffic goes
- 50/50 **weights** split resolvers, not requests. DNS doesn't know the load.
- **Geo and latency** decide in the answer, by where the resolver is.
- **Anycast** decides in the network: the same IP is announced via **BGP** (Border Gateway Protocol) in several places, with no TTL wait. **CDNs** (Content Delivery Network) use it.
- The **HTTPS** record (**SVCB**, Service Binding) carries the **ALPN** (Application-Layer Protocol Negotiation): the client tries HTTP/3 right on the 1st connection.
```

```notes
4 = "The Global Accelerator in chapter 1's dig is anycast in front of regional endpoints."
5 = "Alias mode (priority 0) works at the apex, where chapter 3's CNAME can't."
```

```panel
kind = "table"
title = "Where the decision is made"
header = ["Mechanism", "Decides"]
rows = [
  ["Geo / latency", "at the authoritative, by the resolver"],
  ["Anycast", "in routing: the same IP in several places"],
]
```

```panel
kind = "list"
track = "php"
title = "In PHP"
items = [
  "There is no JVM cache: in a worker that reuses the handle, count the curl cache (120 s by default).",
  "An open connection stays on the old IP until it closes.",
]
```

## incidente-ndots.log

{{quiz:c5-incident-2}}
