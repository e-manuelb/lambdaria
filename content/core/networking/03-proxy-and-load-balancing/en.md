+++
title = "Reverse proxy and load balancing"
npc = "Master Berço"
hello = [
  "Three berths, one ship after another. I'm the one who decides where they dock.",
  "And berth three has an old crane. Sending a ship there just because it's its turn is asking for a queue.",
]
after = "Look at the queue before you send. Blind rotation sinks the dock."

[techniques.fewer-connections]
name = "Fewer connections"
desc = "Sends the request to the instance with the fewest requests in progress, so the slow one doesn't pile up a queue."

[techniques.trusted-proxy-forwarded]
name = "X-Forwarded from the trusted proxy"
desc = "The proxy sends IP and scheme in X-Forwarded-*, and Spring only trusts them when they come from your proxies."

[techniques.liveness-without-db]
name = "Liveness without the database"
desc = "Liveness only asks whether the process is stuck; an external dependency goes, if anywhere, in readiness."
+++

# Two halves: the proxy tells, Spring trusts

- Nginx terminates TLS and forwards to Spring over plain HTTP, on the internal network.
- To Tomcat, whoever connected was Nginx, over http. The client IP, https and domain only arrive in X-Forwarded-*.
- There are two halves: Nginx sends the headers and Spring trusts them. Only one of the two changes nothing.
- The 1st IP in X-Forwarded-For is written by the client. I trust only internal-proxies.

## ideia.md

```md
# The doorman and the two halves
- **Nginx** sits in front, as a **reverse proxy**: it terminates **TLS** (Transport Layer Security) and forwards to Spring.
- To Tomcat, whoever connected was Nginx (10.0.0.5), over `http`.
- The client **IP** (Internet Protocol), the `https` and the domain only arrive in `X-Forwarded-For`, `-Proto` and `-Host`.
- Half 1: Nginx sends (`proxy_set_header ... $scheme`).
- Half 2: Spring trusts (`server.forward-headers-strategy=native`).
```

```notes
2 = "A reverse proxy works for the server. The common (forward) one works for the client."
4 = "`$proxy_add_x_forwarded_for` only appends the IP of whoever connected to the **end** of the list. The start comes from the client, who can send the header already filled in."
6 = "Outside the clouds Boot detects, the default is NONE. The standardized version is `Forwarded`, from RFC (Request for Comments) 7239."
```

```panel
kind = "table"
title = "What Spring sees"
header = ["Question", "Without both halves", "With both"]
rows = [
  ["`getRemoteAddr()`", "10.0.0.5", "200.150.10.7"],
  ["`getScheme()`", "http", "https"],
  ["link built by Spring", "http://10.0.1.11:8080/...", "https://api.example.com/..."],
]
```

```panel
kind = "list"
title = "Whom to trust"
items = [
  "Tomcat's RemoteIpValve only accepts X-Forwarded-* from connections coming from IPs in `internal-proxies`. List only your proxies.",
  "It reads X-Forwarded-For from right to left and stops at the first IP that isn't trusted.",
]
```

## incidente-login.log

{{quiz:c1-incident-1}}

## armadilha.java

{{quiz:c1-trap-1}}

# Two halves: the proxy tells, your code trusts {track=rust}

- Nginx terminates TLS and forwards to your Rust server over plain HTTP. To your code, whoever connected was Nginx.
- The client IP and https only arrive in X-Forwarded-*. Nginx sends them, and your code decides whether to believe them.
- The 1st IP in X-Forwarded-For is written by the client. I walk from right to left and trust only the proxies on my list.

## ideia.md

```md
# The doorman and the two halves
- **Nginx** is the **reverse proxy**: it terminates **TLS** (Transport Layer Security) and forwards to your server.
- To your code, whoever connected was Nginx (10.0.0.5), over `http`: that's what the socket's `peer_addr()` shows.
- The client **IP** (Internet Protocol) and the `https` only arrive in `X-Forwarded-For` and `-Proto`.
- Half 1: Nginx sends (`proxy_set_header ... $scheme`).
- Half 2: your code reads the header, only if the `peer_addr()` is on the list of proxies.
```

```notes
2 = "A reverse proxy works for the server. The common (forward) one works for the client."
4 = "`$proxy_add_x_forwarded_for` only appends the IP of whoever connected to the **end** of the list. The start comes from the client."
```

```panel
kind = "list"
title = "Whom to trust"
items = [
  "Compare the `peer_addr()` with your list. If it isn't there, ignore every X-Forwarded-*.",
  "Read from right to left and stop at the first IP that isn't trusted.",
]
```

## trusted_proxy.rs

```rust
use std::net::IpAddr;

// the only proxies allowed to speak for a client
const PROXIES: [&str; 2] = ["10.0.0.5", "10.0.0.6"];

fn trusted(ip: IpAddr) -> bool {
    PROXIES.iter().any(|p| p.parse() == Ok(ip))
}

// socket: who opened the connection. xff: the X-Forwarded-For.
fn client_ip(socket: IpAddr, xff: &str) -> IpAddr {
    if !trusted(socket) {
        return socket; // not our proxy: the header is fiction
    }
    let mut current = socket;
    for hop in xff.rsplit(',') { // right to left
        match hop.trim().parse() {
            Ok(ip) => current = ip,
            Err(_) => break,
        }
        if !trusted(current) {
            break; // the first one that isn't ours is the client
        }
    }
    current
}

fn main() {
    let proxy: IpAddr = "10.0.0.5".parse().unwrap();
    let direct: IpAddr = "198.51.100.9".parse().unwrap();
    println!("one proxy: {}", client_ip(proxy, "200.150.10.7"));
    println!("client forged: {}", client_ip(proxy, "1.2.3.4, 200.150.10.7"));
    println!("two proxies: {}", client_ip(proxy, "200.150.10.7, 10.0.0.6"));
    println!("no proxy: {}", client_ip(direct, "1.2.3.4"));
}
```

```output
one proxy: 200.150.10.7
client forged: 200.150.10.7
two proxies: 200.150.10.7
no proxy: 198.51.100.9
```

```notes
13 = "Whoever connected isn't one of your proxies: I ignore the whole header."
16 = "The nearest proxy wrote the last item. The ones on the left came from before it, the client included."
22 = "The first IP that isn't trusted is the client. The forged `1.2.3.4` stays behind."
```

## incidente-login.log

{{quiz:c1-incident-2}}

## armadilha.rs

{{quiz:c1-trap-2}}

# Two halves: the proxy tells, your code trusts {track=python}

- Nginx terminates TLS and forwards to your Python server over plain HTTP. To your code, whoever connected was Nginx.
- The client IP and https only arrive in X-Forwarded-*. Nginx sends them, and your code decides whether to believe them.
- The 1st IP in X-Forwarded-For is written by the client. I walk from right to left and trust only the proxies on my list.

## ideia.md

```md
# The doorman and the two halves
- **Nginx** is the **reverse proxy**: it terminates **TLS** (Transport Layer Security) and forwards to your server.
- To your code, whoever connected was Nginx (10.0.0.5), over `http`: in FastAPI, that's `request.client.host`.
- The client **IP** (Internet Protocol) and the `https` only arrive in `X-Forwarded-For` and `-Proto`.
- Half 1: Nginx sends (`proxy_set_header ... $scheme`).
- Half 2: the server reads them, only from the proxies you listed. In `uvicorn`, that list is `--forwarded-allow-ips`.
```

```notes
2 = "A reverse proxy works for the server. The common (forward) one works for the client."
4 = "`$proxy_add_x_forwarded_for` only appends the IP of whoever connected to the **end** of the list. The start comes from the client."
```

```panel
kind = "list"
title = "Whom to trust"
items = [
  "Compare whoever connected with your list. If it isn't there, ignore every X-Forwarded-*.",
  "Read from right to left and stop at the first IP that isn't trusted.",
]
```

## trusted_proxy.py

```python
from ipaddress import ip_address

# the only proxies allowed to speak for a client
PROXIES = {ip_address("10.0.0.5"), ip_address("10.0.0.6")}


# peer: who opened the connection. xff: the X-Forwarded-For.
def client_ip(peer: str, xff: str) -> str:
    current = ip_address(peer)
    if current not in PROXIES:
        return str(current)  # not our proxy: the header is fiction
    for hop in reversed(xff.split(",")):  # right to left
        try:
            current = ip_address(hop.strip())
        except ValueError:
            break
        if current not in PROXIES:
            break  # the first one that isn't ours is the client
    return str(current)


proxy, direct = "10.0.0.5", "198.51.100.9"
print("one proxy:", client_ip(proxy, "200.150.10.7"))
print("client forged:", client_ip(proxy, "1.2.3.4, 200.150.10.7"))
print("two proxies:", client_ip(proxy, "200.150.10.7, 10.0.0.6"))
print("no proxy:", client_ip(direct, "1.2.3.4"))
```

```output
one proxy: 200.150.10.7
client forged: 200.150.10.7
two proxies: 200.150.10.7
no proxy: 198.51.100.9
```

```notes
11 = "Whoever connected isn't one of your proxies: I ignore the whole header."
12 = "The nearest proxy wrote the last item. The ones on the left came from before it, the client included."
18 = "The first IP that isn't trusted is the client. The forged `1.2.3.4` stays behind."
```

## incidente-login.log

{{quiz:c1-incident-3}}

## armadilha.py

{{quiz:c1-trap-3}}

# Two halves: the proxy tells, your code trusts {track=go}

- Nginx terminates TLS and forwards to your Go server over plain HTTP. To your code, whoever connected was Nginx.
- The client IP and https only arrive in X-Forwarded-*. Nginx sends them, and your code decides whether to believe them.
- The 1st IP in X-Forwarded-For is written by the client. I walk from right to left and trust only the proxies on my list.

## ideia.md

```md
# The doorman and the two halves
- **Nginx** is the **reverse proxy**: it terminates **TLS** (Transport Layer Security) and forwards to your server.
- To your code, whoever connected was Nginx (10.0.0.5), over `http`: in Go, that's the IP inside `r.RemoteAddr`.
- The client **IP** (Internet Protocol) and the `https` only arrive in `X-Forwarded-For` and `-Proto`.
- Half 1: Nginx sends (`proxy_set_header ... $scheme`).
- Half 2: your handler reads them, only when the IP in `RemoteAddr` is a proxy you listed.
```

```notes
2 = "A reverse proxy works for the server. The common (forward) one works for the client."
4 = "`$proxy_add_x_forwarded_for` only appends the IP of whoever connected to the **end** of the list. The start comes from the client."
```

```panel
kind = "list"
title = "Whom to trust"
items = [
  "Compare whoever connected with your list. If it isn't there, ignore every X-Forwarded-*.",
  "Read from right to left and stop at the first IP that isn't trusted.",
  "`r.Header.Get` returns only the first header line: `r.Header.Values` returns all of them.",
]
```

## trusted_proxy.go

```go
package main

import (
	"fmt"
	"net/http"
	"net/http/httptest"
	"net/netip"
	"slices"
	"strings"
)

// the only proxies allowed to speak for a client
var proxies = []netip.Addr{
	netip.MustParseAddr("10.0.0.5"),
	netip.MustParseAddr("10.0.0.6"),
}

func clientIP(r *http.Request) netip.Addr {
	peer := netip.MustParseAddrPort(r.RemoteAddr)
	current := peer.Addr() // who opened the connection
	if !slices.Contains(proxies, current) {
		return current // not our proxy: the header is fiction
	}
	xff := strings.Join(r.Header.Values("X-Forwarded-For"), ",")
	for _, hop := range slices.Backward(strings.Split(xff, ",")) {
		ip, err := netip.ParseAddr(strings.TrimSpace(hop))
		if err != nil {
			break
		}
		current = ip
		if !slices.Contains(proxies, current) {
			break // the first one that isn't ours is the client
		}
	}
	return current
}

func request(peer, xff string) *http.Request {
	r := httptest.NewRequest("GET", "/login", nil)
	r.RemoteAddr = peer + ":51000"
	r.Header.Set("X-Forwarded-For", xff)
	return r
}

func main() {
	proxy, direct := "10.0.0.5", "198.51.100.9"
	fmt.Println("one proxy:",
		clientIP(request(proxy, "200.150.10.7")))
	fmt.Println("client forged:",
		clientIP(request(proxy, "1.2.3.4, 200.150.10.7")))
	fmt.Println("two proxies:",
		clientIP(request(proxy, "200.150.10.7, 10.0.0.6")))
	fmt.Println("no proxy:",
		clientIP(request(direct, "1.2.3.4")))
}
```

```output
one proxy: 200.150.10.7
client forged: 200.150.10.7
two proxies: 200.150.10.7
no proxy: 198.51.100.9
```

```notes
22 = "Not your proxy: ignore the header."
25 = "The nearest proxy wrote the last item."
```

## incidente-login.log

{{quiz:c1-incident-4}}

## armadilha.go

{{quiz:c1-trap-4}}

# Two halves: the proxy tells, your code trusts {track=js-ts}

- Nginx terminates TLS and forwards to your Node server in plain HTTP. To your code, the one that connected is Nginx.
- The client's IP and the https only arrive in X-Forwarded-*. Nginx sends them, and your code decides whether to believe them.
- The client writes the 1st IP of X-Forwarded-For. I read from right to left and trust only the proxies on my list.

## ideia.md

```md
# The doorman and the two halves
- **Nginx** is the **reverse proxy**: it terminates **TLS** (Transport Layer Security) and forwards to your server.
- To your code, the one that connected is Nginx (10.0.0.5), over `http`: in Node, it is `req.socket.remoteAddress`.
- The client's **IP** (Internet Protocol) and the `https` only arrive in `X-Forwarded-For` and `-Proto`.
- Half 1: Nginx sends (`proxy_set_header ... $scheme`).
- Half 2: your handler reads, only when `remoteAddress` is a proxy on your list.
```

```notes
2 = "A reverse proxy works for the server. A regular (forward) one works for the client."
5 = "`$proxy_add_x_forwarded_for` only appends the connecting IP to the **end** of the list. The start comes from the client."
```

```panel
kind = "list"
title = "Whom to trust"
items = [
  "Check who connected against your list. If it is not there, ignore every X-Forwarded-*.",
  "Read from right to left and stop at the first IP you do not trust.",
  "In Fastify, `trustProxy` takes the list of your proxies; `true` trusts anyone.",
]
```

## trusted_proxy.ts

```typescript
import { isIP } from "node:net";

// the only proxies allowed to speak for a client
const proxies = new Set(["10.0.0.5", "10.0.0.6"]);

// peer: req.socket.remoteAddress, who opened it
// xff: req.headers["x-forwarded-for"]
function clientIp(peer: string, xff = ""): string {
  if (!proxies.has(peer)) {
    return peer; // not our proxy: header ignored
  }
  let current = peer;
  for (const hop of xff.split(",").reverse()) {
    const ip = hop.trim();
    if (!isIP(ip)) break;
    current = ip;
    if (!proxies.has(current)) {
      break; // the first that is not ours is the client
    }
  }
  return current;
}

const [proxy, direct] = ["10.0.0.5", "198.51.100.9"];
console.log("one proxy:", clientIp(proxy, "200.150.10.7"));
console.log(
  "client forged:",
  clientIp(proxy, "1.2.3.4, 200.150.10.7"),
);
console.log(
  "two proxies:",
  clientIp(proxy, "200.150.10.7, 10.0.0.6"),
);
console.log("no proxy:", clientIp(direct, "1.2.3.4"));
```

```output
one proxy: 200.150.10.7
client forged: 200.150.10.7
two proxies: 200.150.10.7
no proxy: 198.51.100.9
```

```notes
4 = "On a server listening on IPv4 and IPv6, the peer arrives as `::ffff:10.0.0.5`: the list must match that form."
10 = "Not your proxy: ignore the header."
13 = "The nearest proxy wrote the last item."
```

## armadilha.ts

{{quiz:c1-trap-5}}

## incidente-login.log

{{quiz:c1-incident-5}}

# Two halves: the proxy tells, your code trusts {track=kotlin}

- Nginx terminates TLS and forwards to your Kotlin server over plain HTTP. To your code, whoever connected was Nginx.
- The client IP and https only arrive in X-Forwarded-*. Nginx sends them, and your code decides whether to believe them.
- The 1st IP in X-Forwarded-For is written by the client. I walk from right to left and trust only the proxies on my list.

## ideia.md

```md
# The doorman and the two halves
- **Nginx** is the **reverse proxy**: it terminates **TLS** (Transport Layer Security) and forwards to your server.
- To your code, whoever connected was Nginx (10.0.0.5), over `http`: in Ktor, that's `call.request.local.remoteAddress`.
- The client **IP** (Internet Protocol) and the `https` only arrive in `X-Forwarded-For` and `-Proto`.
- Half 1: Nginx sends (`proxy_set_header ... $scheme`).
- Half 2: your code reads the header, only if the `remoteAddress` is on the list of proxies.
```

```notes
2 = "A reverse proxy works for the server. The common (forward) one works for the client."
5 = "`$proxy_add_x_forwarded_for` only appends the IP of whoever connected to the **end** of the list. The start comes from the client."
```

```panel
kind = "list"
title = "Whom to trust"
items = [
  "Compare whoever connected with your list. If it isn't there, ignore every X-Forwarded-*.",
  "Read from right to left and stop at the first IP that isn't trusted.",
]
```

## trusted_proxy.kt

```kotlin
// the only proxies allowed to speak for a client
val proxies = setOf("10.0.0.5", "10.0.0.6")

// remote: who opened the connection. xff: X-Forwarded-For
fun clientIp(remote: String, xff: String?): String {
    if (remote !in proxies) return remote // not our proxy
    val hops = xff.orEmpty().split(',')
        .map(String::trim)
        .filter(String::isNotEmpty)
    // from the right: the first one that isn't ours
    return hops.lastOrNull { it !in proxies } ?: remote
}

fun main() {
    val proxy = "10.0.0.5"
    val forged = "1.2.3.4, 200.150.10.7"
    val chain = "200.150.10.7, 10.0.0.6"
    println("one proxy: ${clientIp(proxy, "200.150.10.7")}")
    println("client forged: ${clientIp(proxy, forged)}")
    println("two proxies: ${clientIp(proxy, chain)}")
    println("no proxy: ${clientIp("198.51.100.9", "1.2.3.4")}")
}
```

```output
one proxy: 200.150.10.7
client forged: 200.150.10.7
two proxies: 200.150.10.7
no proxy: 198.51.100.9
```

```notes
6 = "Whoever connected isn't one of your proxies: I ignore the whole header."
11 = "The nearest proxy wrote the last item. The first IP from the right that isn't yours is the client, and the forged `1.2.3.4` stays behind."
```

## incidente-login.log

{{quiz:c1-incident-6}}

## armadilha.kt

{{quiz:c1-trap-6}}

# Two halves: the proxy tells, your code trusts {track=php}

- Nginx ends TLS and passes the request over HTTP to the PHP server. To your code, Nginx is who connected.
- The client IP and https arrive in $_SERVER as HTTP_X_FORWARDED_FOR and HTTP_X_FORWARDED_PROTO.
- The client writes the 1st IP. I read from right to left and trust only the proxies on my list.

## ideia.md

```md
# The doorman and the two halves
- **Nginx** is the **reverse proxy**: it ends **TLS** (Transport Layer Security) and passes on to your server.
- To PHP, `REMOTE_ADDR` is Nginx (10.0.0.5), and `HTTPS` is not set.
- Each request header becomes an `HTTP_*` entry in `$_SERVER`, even the ones the client makes up.
- Half 1: Nginx sends (`proxy_set_header ... $scheme`).
- Half 2: your code reads the header, only if `REMOTE_ADDR` is on the proxy list.
- With the edge Nginx speaking FastCGI to PHP (`fastcgi_pass`), `REMOTE_ADDR` is already who talked to it.
```

```notes
2 = "A reverse proxy works for the server. The common (forward) one works for the client."
5 = "`$proxy_add_x_forwarded_for` only appends the IP of who connected to the **end** of the list. The start comes from the client."
```

```panel
kind = "list"
title = "Whom to trust"
items = [
  "Compare `REMOTE_ADDR` with your list. If it is not there, ignore every X-Forwarded-*.",
  "Read from right to left and stop at the first IP you do not trust.",
  "Frameworks do this with the list you configure: `framework.trusted_proxies` in Symfony, `trustProxies` in Laravel.",
]
```

## trusted_proxy.php

```php
<?php

declare(strict_types=1);

// the only proxies that may speak for a client
const PROXIES = ["10.0.0.5", "10.0.0.6"];

/** @param array<string, string> $server the $_SERVER of the request */
function clientIp(array $server): string
{
    $current = $server["REMOTE_ADDR"]; // who opened the connection
    if (!in_array($current, PROXIES, true)) {
        return $current; // not our proxy: the header does not count
    }
    $chain = explode(",", $server["HTTP_X_FORWARDED_FOR"] ?? "");
    foreach (array_reverse($chain) as $hop) {
        $ip = trim($hop);
        if (filter_var($ip, FILTER_VALIDATE_IP) === false) {
            break;
        }
        $current = $ip;
        if (!in_array($current, PROXIES, true)) {
            break; // the first one that is not ours is the client
        }
    }
    return $current;
}

/** @return array<string, string> */
function request(string $peer, string $chain): array
{
    return ["REMOTE_ADDR" => $peer, "HTTP_X_FORWARDED_FOR" => $chain];
}

$proxy = "10.0.0.5";
$direct = "198.51.100.9";
echo "one proxy: ",
    clientIp(request($proxy, "200.150.10.7")), "\n";
echo "forged by client: ",
    clientIp(request($proxy, "1.2.3.4, 200.150.10.7")), "\n";
echo "two proxies: ",
    clientIp(request($proxy, "200.150.10.7, 10.0.0.6")), "\n";
echo "no proxy: ",
    clientIp(request($direct, "1.2.3.4")), "\n";
```

```output
one proxy: 200.150.10.7
forged by client: 200.150.10.7
two proxies: 200.150.10.7
no proxy: 198.51.100.9
```

```notes
12 = "Whoever is not your proxy speaks for itself: the header is ignored."
16 = "Right to left: each proxy appends the IP of whoever connected to it."
```


## armadilha.php

{{quiz:c1-trap-7}}

## incidente-login.log

{{quiz:c1-incident-7}}

# 502, 504, 499: who wrote the error

- 500 is from Spring. 502 and 504 are written by the proxy, and the reason is in Nginx's error.log.
- 502: no valid response came. 504: I waited and gave up. 499 only exists in the log: the client gave up.
- The proxy timeout cancels nothing in Spring. Deadlines decrease from the outside in.

## ideia.md

```md
# Who wrote the code
- **500** comes from Spring: the stack trace is in its log.
- **502** and **504** come from the proxy. The reason is in `error.log`.
- 502: no valid response came. 504: the proxy waited and gave up.
- The proxy timeout cancels nothing: the thread and the database connection stay stuck.
- Deadlines decrease from the outside in: client, proxy, app, database.
- Overlong work becomes an **async job**: it answers **202** (Accepted) and the client polls the status.
```

```notes
4 = "Each Nginx timeout defaults to 60 s. `proxy_read_timeout` counts between two reads, not the total."
```

```panel
kind = "table"
title = "The error.log says why"
header = ["Message", "Code", "Look at"]
rows = [
  ["`Connection refused`", "502, right away", "process, deploy, OOM (Out Of Memory)"],
  ["`prematurely closed connection`", "502", "crash or kill midway"],
  ["`timed out ... while reading response header`", "504", "slow endpoint or dependency"],
  ["`timed out ... while connecting`", "504", "machine or pod is gone"],
  ["499 in access.log, empty error.log", "499", "the client gave up"],
]
```

## MiniProxy.java

```java
import com.sun.net.httpserver.*;
import java.io.IOException;
import java.net.*;
import java.net.http.*;
import java.time.Duration;
import java.net.http.HttpResponse.BodyHandlers;

public class MiniProxy {
    static HttpClient http = HttpClient.newHttpClient();

    static HttpServer serve(HttpHandler h)
            throws IOException {
        var s = HttpServer.create(
            new InetSocketAddress("127.0.0.1", 0), 0);
        s.createContext("/", h);
        s.start();
        return s;
    }

    static void resp(HttpExchange ex, int st, String c)
            throws IOException {
        byte[] b = c.getBytes();
        ex.sendResponseHeaders(st, b.length);
        ex.getResponseBody().write(b);
        ex.close();
    }

    static HttpResponse<String> send(HttpRequest q)
            throws Exception {
        return http.send(q, BodyHandlers.ofString());
    }

    static URI url(HttpServer s, String path) {
        return URI.create("http://127.0.0.1:"
            + s.getAddress().getPort() + path);
    }

    public static void main(String[] a) throws Exception {
        var app = serve(ex -> {
            var p = ex.getRequestURI().toString();
            var h = ex.getRequestHeaders();
            var ip = h.getFirst("X-Forwarded-For");
            var pr = h.getFirst("X-Forwarded-Proto");
            if (p.equals("/slow")) sleep(3000);
            resp(ex, 200,
                "app saw IP=" + ip + " proto=" + pr);
        });
        var proxy = serve(ex -> {
            var p = ex.getRequestURI().toString();
            var req = HttpRequest.newBuilder(url(app, p))
                .timeout(Duration.ofSeconds(1))
                .header("X-Forwarded-For", "200.150.10.7")
                .header("X-Forwarded-Proto", "https")
                .build();
            try {
                var r = send(req);
                resp(ex, r.statusCode(), r.body());
            } catch (HttpTimeoutException e) {
                resp(ex, 504, "Gateway Timeout");
            } catch (Exception e) {
                resp(ex, 502, "Bad Gateway: "
                    + e.getClass().getSimpleName());
            }
        });
        call(proxy, "/orders");
        call(proxy, "/slow");
        app.stop(0); // deploy, OOM, crash
        call(proxy, "/orders");
        proxy.stop(0);
    }

    static void call(HttpServer s, String c)
            throws Exception {
        var q = HttpRequest.newBuilder(url(s, c)).build();
        var r = send(q);
        System.out.println(c + " → "
            + r.statusCode() + " | " + r.body());
    }

    static void sleep(long ms) {
        try { Thread.sleep(ms); } catch (Exception e) {}
    }
}
```

```output
/orders → 200 | app saw IP=200.150.10.7 proto=https
/slow → 504 | Gateway Timeout
/orders → 502 | Bad Gateway: ConnectException
```

```notes
51 = "proxy_read_timeout's role: 1 s without a response and it gives up."
58 = "Waited and gave up: 504. The app keeps sleeping its 3 s."
60 = "Refused or went down: 502."
67 = "Deploy, OOM, crash: nobody listens, and the refusal becomes 502."
```

```rust name=mini_proxy.rs
use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

fn read_request(s: &mut TcpStream) -> String {
    let (mut buf, mut b) = (Vec::new(), [0u8; 1]);
    while !buf.ends_with(b"\r\n\r\n") && s.read(&mut b).unwrap_or(0) > 0 {
        buf.push(b[0]);
    }
    String::from_utf8_lossy(&buf).into_owned()
}

fn reply(s: &mut TcpStream, st: u16, body: &str) {
    let r = format!("HTTP/1.1 {st} X\r\nConnection: close\r\n\r\n{body}");
    let _ = s.write_all(r.as_bytes());
}

fn header<'a>(request: &'a str, name: &str) -> &'a str {
    let needle = format!("{}: ", name.to_lowercase());
    request.lines().find(|l| l.to_lowercase().starts_with(&needle))
        .map_or("?", |l| &l[needle.len()..])
}

fn app(listener: TcpListener) {
    for s in listener.incoming().take(2) {
        thread::spawn(move || {
            let mut s = s.unwrap();
            let p = read_request(&mut s);
            if p.starts_with("GET /slow") {
                thread::sleep(Duration::from_secs(3));
            }
            let (ip, pr) = (header(&p, "X-Forwarded-For"), header(&p, "X-Forwarded-Proto"));
            reply(&mut s, 200, &format!("app saw IP={ip} proto={pr}"));
        });
    }
} // the 2nd request arrived: the listener drops here, like a deploy

fn forward(path: &str, app: &str) -> (u16, String) {
    let q = format!("GET {path} HTTP/1.1\r\nX-Forwarded-For: 200.150.10.7\r\n\
                     X-Forwarded-Proto: https\r\nConnection: close\r\n\r\n");
    let mut s = match TcpStream::connect(app) {
        Ok(s) => s,
        Err(e) => return (502, format!("Bad Gateway: {:?}", e.kind())),
    };
    s.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
    s.write_all(q.as_bytes()).unwrap();
    let mut text = String::new();
    match s.read_to_string(&mut text) {
        Ok(_) => (200, text.split("\r\n\r\n").nth(1).unwrap().to_string()),
        Err(e) if e.kind() == ErrorKind::WouldBlock => (504, "Gateway Timeout".into()),
        Err(e) => (502, format!("Bad Gateway: {:?}", e.kind())),
    }
}

fn call(proxy: &str, path: &str) {
    let mut s = TcpStream::connect(proxy).unwrap();
    write!(s, "GET {path} HTTP/1.1\r\n\r\n").unwrap();
    let mut t = String::new();
    s.read_to_string(&mut t).unwrap();
    let (head, body) = t.split_once("\r\n\r\n").unwrap();
    let st = head.split_whitespace().nth(1).unwrap();
    println!("{path} → {st} | {body}");
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let app_addr = listener.local_addr().unwrap().to_string();
    let app_done = thread::spawn(move || app(listener));

    let px = TcpListener::bind("127.0.0.1:0").unwrap();
    let proxy_addr = px.local_addr().unwrap().to_string();
    thread::spawn(move || {
        for s in px.incoming() {
            let mut s = s.unwrap();
            let p = read_request(&mut s);
            let path = p.split_whitespace().nth(1).unwrap().to_string();
            let (st, body) = forward(&path, &app_addr);
            reply(&mut s, st, &body);
        }
    });

    call(&proxy_addr, "/orders");
    call(&proxy_addr, "/slow");
    app_done.join().unwrap(); // deploy, OOM, crash
    call(&proxy_addr, "/orders");
}
```

```output
/orders → 200 | app saw IP=200.150.10.7 proto=https
/slow → 504 | Gateway Timeout
/orders → 502 | Bad Gateway: ConnectionRefused
```

```notes
44 = "Refused or went down: 502."
46 = "proxy_read_timeout's role: 1 s without a response and it gives up."
51 = "Waited and gave up: 504. The app keeps sleeping its 3 s."
85 = "Deploy, OOM, crash: nobody listens, and the refusal becomes 502."
```

```python name=mini_proxy.py
import http.client
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


def serve(handle):
    class Handler(BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            status, text = handle(self.path, self.headers)
            body = text.encode()
            self.send_response(status)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *args: object) -> None:
            pass

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


def send(server, path, headers={}, timeout=None) -> tuple[int, str]:
    host, port = server.server_address
    conn = http.client.HTTPConnection(host, port, timeout=timeout)
    try:
        conn.request("GET", path, headers=headers)
        response = conn.getresponse()
        return response.status, response.read().decode()
    finally:
        conn.close()


def app_handle(path, headers) -> tuple[int, str]:
    if path == "/slow":
        time.sleep(3)
    ip = headers["X-Forwarded-For"]
    proto = headers["X-Forwarded-Proto"]
    return 200, f"app saw IP={ip} proto={proto}"


def proxy_handle(path, headers) -> tuple[int, str]:
    forwarded = {"X-Forwarded-For": "200.150.10.7",
                 "X-Forwarded-Proto": "https"}
    try:
        return send(app, path, forwarded, timeout=1)
    except TimeoutError:
        return 504, "Gateway Timeout"
    except OSError as e:
        return 502, f"Bad Gateway: {type(e).__name__}"


def call(path: str) -> None:
    status, text = send(proxy, path)
    print(f"{path} → {status} | {text}")


app = serve(app_handle)
proxy = serve(proxy_handle)
call("/orders")
call("/slow")
app.shutdown()
app.server_close()  # deploy, OOM, crash
call("/orders")
proxy.shutdown()
```

```output
/orders → 200 | app saw IP=200.150.10.7 proto=https
/slow → 504 | Gateway Timeout
/orders → 502 | Bad Gateway: ConnectionRefusedError
```

```notes
48 = "proxy_read_timeout's role: 1 s without a response and it gives up."
50 = "Waited and gave up: 504. The app keeps sleeping its 3 s."
52 = "Refused or went down: 502."
65 = "Deploy, OOM, crash: nobody listens, and the refusal becomes 502."
```

```go name=mini_proxy.go
package main

import (
	"errors"
	"fmt"
	"io"
	"log"
	"net"
	"net/http"
	"net/http/httptest"
	"net/http/httputil"
	"net/url"
	"time"
)

func app(w http.ResponseWriter, r *http.Request) {
	if r.URL.Path == "/slow" {
		select {
		case <-time.After(3 * time.Second):
		case <-r.Context().Done(): // the proxy gave up
			return
		}
	}
	fmt.Fprintf(w, "app saw IP=%s proto=%s",
		r.Header.Get("X-Forwarded-For"),
		r.Header.Get("X-Forwarded-Proto"))
}

func fail(w http.ResponseWriter, r *http.Request, err error) {
	var timeout net.Error
	if errors.As(err, &timeout) && timeout.Timeout() {
		w.WriteHeader(http.StatusGatewayTimeout)
		io.WriteString(w, "Gateway Timeout")
		return
	}
	var op *net.OpError
	w.WriteHeader(http.StatusBadGateway)
	if errors.As(err, &op) {
		fmt.Fprint(w, "Bad Gateway: ", op.Err)
	}
}

func call(base, path string) {
	r, err := http.Get(base + path)
	if err != nil {
		panic(err)
	}
	defer r.Body.Close()
	b, _ := io.ReadAll(r.Body)
	fmt.Printf("%s -> %d | %s\n", path, r.StatusCode, b)
}

func main() {
	back := httptest.NewServer(http.HandlerFunc(app))
	target, err := url.Parse(back.URL)
	if err != nil {
		log.Fatal(err)
	}
	proxy := httptest.NewServer(&httputil.ReverseProxy{
		Rewrite: func(r *httputil.ProxyRequest) {
			r.SetURL(target)
			r.Out.Header.Set("X-Forwarded-For", "200.150.10.7")
			r.Out.Header.Set("X-Forwarded-Proto", "https")
		},
		Transport: &http.Transport{
			ResponseHeaderTimeout: time.Second,
		},
		ErrorHandler: fail,
	})
	defer proxy.Close()

	call(proxy.URL, "/orders")
	call(proxy.URL, "/slow")
	back.Close() // deploy, OOM, crash
	call(proxy.URL, "/orders")
}
```

```output
/orders -> 200 | app saw IP=200.150.10.7 proto=https
/slow -> 504 | Gateway Timeout
/orders -> 502 | Bad Gateway: connect: connection refused
```

```notes
32 = "Gave up waiting: 504."
37 = "Refused or went down: 502. Without an `ErrorHandler`, `ReverseProxy` answers 502 even for a timeout."
```

```typescript name=mini_proxy.ts
import { once } from "node:events";
import { createServer, request, Server } from "node:http";
import type { AddressInfo } from "node:net";

async function start(server: Server): Promise<number> {
  await once(server.listen(0, "127.0.0.1"), "listening");
  return (server.address() as AddressInfo).port;
}

const internal = createServer((req, res) => {
  const ip = req.headers["x-forwarded-for"];
  const proto = req.headers["x-forwarded-proto"];
  const delay = req.url === "/slow" ? 3000 : 0;
  const timer = setTimeout(
    () => res.end(`app saw IP=${ip} proto=${proto}`),
    delay,
  );
  res.on("close", () => clearTimeout(timer));
});
const target = await start(internal);

const proxy = createServer((req, res) => {
  const out = request({
    host: "127.0.0.1",
    port: target,
    path: req.url,
    agent: false, // a new connection per request
    signal: AbortSignal.timeout(1000),
    headers: {
      "x-forwarded-for": "200.150.10.7",
      "x-forwarded-proto": "https",
    },
  });
  out.on("response", (back) => {
    res.writeHead(back.statusCode!);
    back.pipe(res);
  });
  out.on("error", (error: NodeJS.ErrnoException) => {
    if (error.name === "AbortError") {
      res.writeHead(504).end("Gateway Timeout");
    } else {
      res.writeHead(502).end(`Bad Gateway: ${error.code}`);
    }
  });
  out.end();
});
const base = `http://127.0.0.1:${await start(proxy)}`;

async function call(path: string): Promise<void> {
  const r = await fetch(base + path);
  console.log(`${path} -> ${r.status} | ${await r.text()}`);
}

await call("/orders");
await call("/slow");
internal.close(); // deploy, OOM, crash
await call("/orders");
proxy.close();
```

```output
/orders -> 200 | app saw IP=200.150.10.7 proto=https
/slow -> 504 | Gateway Timeout
/orders -> 502 | Bad Gateway: ECONNREFUSED
```

```notes
40 = "Gave up waiting: 504."
42 = "Refused or went down: 502. A `request` failure arrives in the `error` event, and `code` says why."
```

```kotlin name=mini_proxy.kt
import com.sun.net.httpserver.*
import java.net.*
import java.net.http.*
import java.net.http.HttpResponse.BodyHandlers
import java.time.Duration

val http: HttpClient = HttpClient.newHttpClient()

fun serve(handler: HttpExchange.() -> Unit): HttpServer =
    HttpServer.create(
        InetSocketAddress("127.0.0.1", 0), 0,
    ).apply {
        createContext("/") { it.handler() }
        start()
    }

fun HttpExchange.reply(status: Int, text: String) {
    val bytes = text.toByteArray()
    sendResponseHeaders(status, bytes.size.toLong())
    responseBody.write(bytes)
    close()
}

fun HttpServer.url(path: String): URI =
    URI.create("http://127.0.0.1:${address.port}$path")

fun send(request: HttpRequest): HttpResponse<String> =
    http.send(request, BodyHandlers.ofString())

fun main() {
    val app = serve {
        val ip = requestHeaders.getFirst("X-Forwarded-For")
        val proto = requestHeaders.getFirst("X-Forwarded-Proto")
        if (requestURI.path == "/slow") Thread.sleep(3000)
        reply(200, "app saw IP=$ip proto=$proto")
    }
    val proxy = serve {
        val target = app.url(requestURI.toString())
        val request = HttpRequest.newBuilder(target)
            .timeout(Duration.ofSeconds(1))
            .header("X-Forwarded-For", "200.150.10.7")
            .header("X-Forwarded-Proto", "https")
            .build()
        try {
            val response = send(request)
            reply(response.statusCode(), response.body())
        } catch (e: HttpTimeoutException) {
            reply(504, "Gateway Timeout")
        } catch (e: Exception) {
            val kind = e.javaClass.simpleName
            reply(502, "Bad Gateway: $kind")
        }
    }
    fun call(path: String) {
        val uri = proxy.url(path)
        val r = send(HttpRequest.newBuilder(uri).build())
        println("$path → ${r.statusCode()} | ${r.body()}")
    }
    call("/orders")
    call("/slow")
    app.stop(0) // deploy, OOM, crash
    call("/orders")
    proxy.stop(0)
}
```

```output
/orders → 200 | app saw IP=200.150.10.7 proto=https
/slow → 504 | Gateway Timeout
/orders → 502 | Bad Gateway: ConnectException
```

```notes
40 = "proxy_read_timeout's role: 1 s without the response headers and it gives up."
48 = "Waited and gave up: 504. The app keeps sleeping its 3 s."
51 = "Refused or went down: 502."
61 = "Deploy, OOM, crash: nobody listens, and the refusal becomes 502."
```

```php name=mini_proxy.php
<?php

declare(strict_types=1);

/** @return array{string, int} URL and pid of the child process. */
function serve(Closure $handle): array
{
    $server = stream_socket_server("tcp://127.0.0.1:0")
        ?: throw new RuntimeException("no server");
    $url = "http://" . stream_socket_get_name($server, false);
    $pid = pcntl_fork();
    if ($pid === 0) {
        while ($connection = stream_socket_accept($server, -1)) {
            [, $path] = explode(" ", (string) fgets($connection));
            $headers = [];
            while (($line = trim((string) fgets($connection))) !== "") {
                [$name, $value] = explode(": ", $line, 2);
                $headers[$name] = $value;
            }
            [$status, $body] = $handle($path, $headers);
            fwrite($connection, "HTTP/1.1 $status X\r\nConnection: close\r\n"
                . "Content-Length: " . strlen($body) . "\r\n\r\n$body");
            fclose($connection);
        }
        exit;
    }
    fclose($server); // only the child keeps listening
    return [$url, $pid];
}

/**
 * @param list<string> $headers
 * @return array<mixed>
 */
function send(string $url, array $headers = []): array
{
    $http = curl_init($url) ?: throw new RuntimeException("no curl");
    curl_setopt_array($http, [
        CURLOPT_RETURNTRANSFER => true,
        CURLOPT_HTTPHEADER => $headers,
        CURLOPT_TIMEOUT => 1,
    ]);
    $body = curl_exec($http);
    return [curl_getinfo($http, CURLINFO_RESPONSE_CODE), $body, curl_errno($http)];
}

[$app, $appPid] = serve(function (string $path, array $h): array {
    if ($path === "/slow") {
        sleep(3);
    }
    return [200, "app saw IP={$h['X-Forwarded-For']} proto={$h['X-Forwarded-Proto']}"];
});

[$proxy, $proxyPid] = serve(function (string $path) use ($app): array {
    [$status, $body, $error] = send($app . $path, [
        "X-Forwarded-For: 200.150.10.7",
        "X-Forwarded-Proto: https",
    ]);
    return match ($error) {
        0 => [$status, $body],
        CURLE_OPERATION_TIMEDOUT => [504, "Gateway Timeout"],
        default => [502, "Bad Gateway: " . curl_strerror($error)],
    };
});

function call(string $proxy, string $path): void
{
    $http = curl_init($proxy . $path) ?: throw new RuntimeException("no curl");
    curl_setopt($http, CURLOPT_RETURNTRANSFER, true);
    $body = curl_exec($http);
    $status = curl_getinfo($http, CURLINFO_RESPONSE_CODE);
    echo "$path → $status | $body\n";
}

call($proxy, "/orders");
call($proxy, "/slow");
posix_kill($appPid, SIGKILL); // deploy, OOM, crash
pcntl_waitpid($appPid, $end);
call($proxy, "/orders");
posix_kill($proxyPid, SIGKILL);
pcntl_waitpid($proxyPid, $end);
```

```output
/orders → 200 | app saw IP=200.150.10.7 proto=https
/slow → 504 | Gateway Timeout
/orders → 502 | Bad Gateway: Could not connect to server
```

```notes
11 = "`pcntl_fork`: two processes (CLI only)."
41 = "The `proxy_read_timeout`."
61 = "Gave up: 504, and the app keeps sleeping."
77 = "Nobody listens: the refusal becomes a 502."
```

```panel
kind = "list"
track = "php"
title = "PHP behind Nginx"
items = [
  "With FastCGI, the deadline is `fastcgi_read_timeout`.",
]
```

## incidente-relatorio.log

{{quiz:c2-incident-1}}

# Blind rotation or looking at the queue

- L4 picks the instance when the connection opens and only copies bytes. L7 reads each request, and so it decrypts TLS.
- Round robin doesn't look at load: the slow instance gets the same slice and its queue grows. Least connections sends to whoever has the fewest in progress.
- The average lies: I look at the p99 (the time 99% of requests don't exceed) per instance.
- max_fails removes an instance that fails, not a slow one.

## ideia.md

```md
# The checkout supervisor
- The supervisor sends each customer to the next checkout, in rotation. If checkout 3 is slow, its queue grows.
- **L4** (Layer 4) picks the instance when the **TCP** (Transmission Control Protocol) connection opens and only copies bytes.
- **L7** (Layer 7) reads each request: routing by path, retry, 502 and 504. That's why it decrypts TLS.
- **Round robin**: rotation. **Least connections**: whoever has the fewest in progress. **Hash**: the same client on the same instance.
- `max_fails=3`: 3 errors or timeouts in 10 s take the instance out of the rotation for 10 s. A slow response within the deadline is not a failure.
```

```notes
5 = "Hash pins the client: good for a local cache, bad for balance. \"In progress\" is being served plus the queue."
```

```panel
kind = "bars"
title = "p99 of app-3, 5x slower, 70% load"
caption = "Capacity of app-3: 16 req/s. A third of the traffic: 41 req/s."
unit = "ms"
items = [
  { label = "round robin", value = 97642.0, color = "erro", text = "97,642 ms" },
  { label = "least connections", value = 1243.0, color = "ok", text = "1,243 ms" },
]
```

## LoadBalancer.java

```java
import java.util.*;

public class LoadBalancer {
    // ticks to serve: app-3 is 5x slower
    static final int[] DURATION = {1, 1, 5};

    public static void main(String[] args) {
        run("round robin      ", false);
        run("fewer connections", true);
    }

    static void run(String name, boolean fewer) {
        int[] freeAt = new int[3], count = new int[3];
        int[] worst = new int[3];
        List<List<Integer>> ends = List.of(
            new ArrayList<>(), new ArrayList<>(),
            new ArrayList<>());
        for (int t = 0; t < 60; t++) { // 1 request/tick
            int target = t % 3;        // each one's turn
            if (fewer) for (int i = 0; i < 3; i++)
                if (active(ends.get(i), t)
                    < active(ends.get(target), t)) target = i;
            int end = Math.max(t, freeAt[target])
                + DURATION[target];
            freeAt[target] = end;
            ends.get(target).add(end);
            count[target]++;
            worst[target] = Math.max(worst[target], end - t);
        }
        System.out.println(name + "  requests "
            + Arrays.toString(count) + "  worst wait "
            + Arrays.toString(worst) + " ticks");
    }

    static long active(List<Integer> ends, int t) {
        return ends.stream().filter(f -> f > t).count();
    }
}
```

```output
round robin        requests [20, 20, 20]  worst wait [1, 1, 43] ticks
fewer connections  requests [30, 20, 10]  worst wait [1, 1, 5] ticks
```

```notes
19 = "Round robin: each one's turn, without looking at the load."
20 = "Least connections: switches to whoever has the fewest requests in progress."
28 = "App-3's worst wait explodes under rotation: that's why you look at the p99, not the average."
```

```rust name=load_balancer.rs
// ticks to serve: app-3 is 5x slower
const DURATION: [usize; 3] = [1, 1, 5];

fn active(ends: &[usize], t: usize) -> usize {
    ends.iter().filter(|&&f| f > t).count()
}

fn run(name: &str, fewer: bool) {
    let (mut free_at, mut count, mut worst) = ([0; 3], [0; 3], [0; 3]);
    let mut ends: [Vec<usize>; 3] = Default::default();
    for t in 0..60 { // 1 request/tick
        let mut target = t % 3; // each one's turn
        if fewer {
            for i in 0..3 {
                if active(&ends[i], t) < active(&ends[target], t) {
                    target = i;
                }
            }
        }
        let end = t.max(free_at[target]) + DURATION[target];
        free_at[target] = end;
        ends[target].push(end);
        count[target] += 1;
        worst[target] = worst[target].max(end - t);
    }
    println!("{name}  requests {count:?}  worst wait {worst:?} ticks");
}

fn main() {
    run("round robin      ", false);
    run("fewer connections", true);
}
```

```output
round robin        requests [20, 20, 20]  worst wait [1, 1, 43] ticks
fewer connections  requests [30, 20, 10]  worst wait [1, 1, 5] ticks
```

```notes
12 = "Round robin: each one's turn, without looking at the load."
13 = "Least connections: switches to whoever has the fewest requests in progress."
24 = "App-3's worst wait explodes under rotation: that's why you look at the p99, not the average."
```

```python name=load_balancer.py
# ticks to serve: app-3 is 5x slower
DURATION = [1, 1, 5]


def active(ends: list[int], t: int) -> int:
    return sum(end > t for end in ends)


def run(name: str, fewer: bool) -> None:
    free_at, count, worst = [0] * 3, [0] * 3, [0] * 3
    ends: list[list[int]] = [[], [], []]
    for t in range(60):  # 1 request/tick
        target = t % 3  # each one's turn
        if fewer:
            target = min([target, 0, 1, 2], key=lambda i: active(ends[i], t))
        end = max(t, free_at[target]) + DURATION[target]
        free_at[target] = end
        ends[target].append(end)
        count[target] += 1
        worst[target] = max(worst[target], end - t)
    print(f"{name}  requests {count}  worst wait {worst} ticks")


run("round robin      ", False)
run("fewer connections", True)
```

```output
round robin        requests [20, 20, 20]  worst wait [1, 1, 43] ticks
fewer connections  requests [30, 20, 10]  worst wait [1, 1, 5] ticks
```

```notes
13 = "Round robin: each one's turn, without looking at the load."
15 = "Least connections: switches to whoever has the fewest requests in progress."
25 = "App-3's worst wait explodes under rotation: that's why you look at the p99, not the average."
```

```go name=load_balancer.go
package main

import "fmt"

// ticks to serve: app-3 is 5x slower
var duration = [3]int{1, 1, 5}

func active(ends []int, t int) (n int) {
	for _, end := range ends {
		if end > t {
			n++
		}
	}
	return n
}

func run(name string, fewer bool) {
	var freeAt, count, worst [3]int
	var ends [3][]int
	for t := range 60 { // 1 request/tick
		target := t % 3 // each one's turn
		if fewer {
			for i := range 3 {
				if active(ends[i], t) < active(ends[target], t) {
					target = i
				}
			}
		}
		end := max(t, freeAt[target]) + duration[target]
		freeAt[target] = end
		ends[target] = append(ends[target], end)
		count[target]++
		worst[target] = max(worst[target], end-t)
	}
	fmt.Println(name, " requests", count,
		" worst wait", worst, "ticks")
}

func main() {
	run("round robin      ", false)
	run("fewer connections", true)
}
```

```output
round robin        requests [20 20 20]  worst wait [1 1 43] ticks
fewer connections  requests [30 20 10]  worst wait [1 1 5] ticks
```

```notes
21 = "Round robin: each one's turn, without looking at the load."
24 = "Least connections: switches to whoever has the fewest requests in progress."
33 = "App-3's worst wait explodes under rotation: that's why you look at the p99, not the average."
```

```typescript name=load_balancer.ts
// ticks to serve: app-3 is 5x slower
const duration = [1, 1, 5];

function run(name: string, fewest: boolean): void {
  const ends: number[][] = [[], [], []];
  const freeAt = [0, 0, 0];
  const total = [0, 0, 0];
  const worst = [0, 0, 0];
  for (let t = 0; t < 60; t++) {
    // 1 request per tick
    let target = t % 3; // each one in turn
    if (fewest) {
      const active = ends.map(
        (f) => f.filter((end) => end > t).length,
      );
      const min = Math.min(...active);
      if (active[target] > min) target = active.indexOf(min);
    }
    const end = Math.max(t, freeAt[target]) + duration[target];
    freeAt[target] = end;
    ends[target].push(end);
    total[target]++;
    worst[target] = Math.max(worst[target], end - t);
  }
  const list = (v: number[]) => `[${v.join(", ")}]`;
  console.log(
    `${name} requests ${list(total)}`,
    ` worst wait ${list(worst)} ticks`,
  );
}

run("round robin       ", false);
run("fewer connections ", true);
```

```output
round robin        requests [20, 20, 20]  worst wait [1, 1, 43] ticks
fewer connections  requests [30, 20, 10]  worst wait [1, 1, 5] ticks
```

```notes
11 = "Round robin: each one's turn, without looking at the load."
17 = "Least connections: switches to whoever has the fewest requests in progress."
23 = "App-3's worst wait explodes under rotation: that's why you look at the p99, not the average."
```

```kotlin name=load_balancer.kt
// ticks to serve: app-3 is 5x slower
val duration = intArrayOf(1, 1, 5)

fun run(name: String, fewer: Boolean) {
    val freeAt = IntArray(3)
    val worst = IntArray(3)
    val ends = List(3) { mutableListOf<Int>() }
    for (t in 0 until 60) { // 1 request per tick
        fun active(i: Int) = ends[i].count { it > t }
        val turn = t % 3    // each one's turn
        val target =
            if (!fewer) turn
            else (listOf(turn) + (0..2)).minBy(::active)
        val end = maxOf(t, freeAt[target]) + duration[target]
        freeAt[target] = end
        ends[target] += end
        worst[target] = maxOf(worst[target], end - t)
    }
    val count = ends.map { it.size }
    println("$name  requests $count  " +
        "worst wait ${worst.toList()} ticks")
}

fun main() {
    run("round robin      ", fewer = false)
    run("fewer connections", fewer = true)
}
```

```output
round robin        requests [20, 20, 20]  worst wait [1, 1, 43] ticks
fewer connections  requests [30, 20, 10]  worst wait [1, 1, 5] ticks
```

```notes
10 = "Round robin: each one's turn, without looking at the load."
13 = "Least connections: switches to whoever has the fewest requests in progress."
17 = "App-3's worst wait explodes under rotation: that's why you look at the p99, not the average."
```

```php name=load_balancer.php
<?php

declare(strict_types=1);

// ticks to serve: app-3 is 5x slower
const DURATION = [1, 1, 5];

function run(string $name, bool $least): void
{
    $freeAt = $count = $worst = [0, 0, 0];
    $ends = [[], [], []];
    for ($t = 0; $t < 60; $t++) { // 1 request/tick
        $target = $t % 3;          // each one's turn
        if ($least) {
            $active = array_map(
                fn (array $f): int => count(array_filter($f, fn (int $end): bool => $end > $t)),
                $ends,
            );
            foreach ($active as $i => $n) {
                if ($n < $active[$target]) {
                    $target = $i;
                }
            }
        }
        $end = max($t, $freeAt[$target]) + DURATION[$target];
        $freeAt[$target] = $end;
        $ends[$target][] = $end;
        $count[$target]++;
        $worst[$target] = max($worst[$target], $end - $t);
    }
    echo $name, "  requests [", implode(", ", $count),
        "]  worst wait [", implode(", ", $worst), "] ticks\n";
}

run("round robin      ", false);
run("least connections", true);
```

```output
round robin        requests [20, 20, 20]  worst wait [1, 1, 43] ticks
least connections  requests [30, 20, 10]  worst wait [1, 1, 5] ticks
```

```notes
13 = "Round robin: each one's turn, whatever the load."
14 = "Least connections: switch to whoever has fewer requests in flight."
29 = "app-3's worst wait shoots up under round robin: that is why you watch p99, not the average."
```

## upstream.conf

{{quiz:c3-trap-1}}

# Leaving the rotation without dropping anyone

- The load balancer notices the exit in two ways: passive (errors in real traffic) or active (it calls an endpoint).
- Readiness: "can I receive traffic?". Liveness: "I'm stuck, restart me?". Liveness never depends on the database.
- Deploy without errors: leave the rotation, drain what's in progress, only then stop.

## ideia.md

```md
# Leave, drain, stop
- **Passive**: the load balancer counts failures in real traffic (`max_fails`). **Active**: it calls an endpoint (in Nginx, only in the commercial version).
- **Readiness**: "can I receive traffic?". **Liveness**: "I'm stuck, restart me?".
- Liveness never depends on the database: one outage restarts all the pods together.
- Deploy: leave the rotation, drain what's in progress, stop.
```

```notes
3 = "Spring Boot already builds liveness without external indicators. The probes turn on by themselves on Kubernetes."
```

```panel
kind = "flow"
title = "The deploy order"
steps = [
  "readiness fails / preStop sleep 10",
  "load balancer takes it out of the rotation",
  "SIGTERM (termination signal): graceful finishes what's in progress",
  "process stops",
]
```

```panel
kind = "list"
track = "java"
title = "The YAML essentials (YAML Ain't Markup Language)"
caption = "The exact race between endpoints and SIGTERM is in Kubernetes beyond the basics."
items = [
  "`server.shutdown: graceful` (default since Boot 3.4)",
  "`spring.lifecycle.timeout-per-shutdown-phase: 20s`",
  "`readinessProbe` on `/actuator/health/readiness`",
  "`livenessProbe` on `/actuator/health/liveness`",
  "`terminationGracePeriodSeconds: 40`",
]
```

```panel
kind = "list"
track = "php"
title = "The essentials in PHP-FPM"
items = [
  "In PHP-FPM, the stop step of the flow above uses SIGQUIT, not SIGTERM.",
  "`process_control_timeout = 20s`: without it, SIGQUIT does not wait for requests in flight.",
  "Stop with SIGQUIT (the official image's `STOPSIGNAL`); SIGTERM cuts them at once.",
  "`readinessProbe` on `/health/ready`, `livenessProbe` on `/health/live`",
  "`terminationGracePeriodSeconds: 40`",
]
```

## incidente-deploy.log

{{quiz:c4-incident-1}}

# Deeper: what the interviewer digs into

- L4 doesn't write X-Forwarded-For: the client IP comes back through the PROXY protocol, turned on at both ends.
- gRPC over HTTP/2 through an L4 pins each client to one pod. Consistent hashing moves only the neighbors when N changes.
- Retries multiply across layers: 3 × 3 × 3 = 27.

## incidente-grpc.log

{{quiz:c5-incident-1}}

## ip-e-tls.md

```md
# The IP and TLS with an L4 in front
- L4 doesn't write `X-Forwarded-For`. The IP comes back through the **PROXY protocol**: a header at the start of the connection.
- **Passthrough** reads only the **SNI** (Server Name Indication) and loses everything from L7.
- **Re-encrypting** keeps L7, but `proxy_ssl_verify` and `proxy_ssl_server_name` come turned off.
```

```notes
2 = "v1 is text: `PROXY TCP4 200.150.10.7 10.0.0.5 51234 443`. Turning it on only in Nginx breaks even the health check."
4 = "Without both, Nginx accepts any certificate. For mTLS (mutual TLS), use `proxy_ssl_certificate`."
```

```panel
kind = "table"
title = "TLS all the way to the application"
header = ["Model", "What you lose"]
rows = [
  ["Passthrough", "routing by path, rate limit by URL, request log"],
  ["Re-encrypt", "nothing from L7, but you must verify the certificate"],
]
```

## HashRing.java

```java
import java.util.*;

public class HashRing {
    static long hash(String s) {
        long h = 0xcbf29ce484222325L; // FNV-1a
        for (char c : s.toCharArray()) {
            h ^= c;
            h *= 0x100000001b3L;
        }
        h ^= h >>> 33; // mix the bits
        h *= 0xff51afd7ed558ccdL;
        return h ^ (h >>> 33);
    }

    static TreeMap<Long, Integer> build(int n) {
        var ring = new TreeMap<Long, Integer>();
        for (int s = 0; s < n; s++)
            for (int v = 0; v < 100; v++) // virtual
                ring.put(hash("srv" + s + "#" + v), s);
        return ring;
    }

    static int owner(TreeMap<Long, Integer> a, String k) {
        var e = a.ceilingEntry(hash(k));
        if (e == null) e = a.firstEntry(); // close the ring
        return e.getValue();
    }

    public static void main(String[] args) {
        var with3 = build(3);
        var with4 = build(4);
        int simple = 0, consistent = 0;
        for (int i = 0; i < 10_000; i++) {
            String k = "tenant-" + i;
            if (Math.floorMod(hash(k), 3)
                != Math.floorMod(hash(k), 4)) simple++;
            if (owner(with3, k) != owner(with4, k))
                consistent++;
        }
        System.out.println("hash % N: " + simple / 100
            + "% of the keys moved");
        System.out.println("ring: " + consistent / 100
            + "% moved");
    }
}
```

```output
hash % N: 74% of the keys moved
ring: 24% moved
```

```notes
18 = "This ring is the ketama of Nginx's `hash $tenant consistent`. Envoy's Maglev spreads more evenly."
35 = "With `hash % N`, going from 3 to 4 servers remaps almost everything: the deploy wipes the caches."
37 = "On the ring, only the new server's neighbors change. A giant tenant still overloads its instance: bounded load spills over."
```

```rust name=hash_ring.rs
use std::collections::BTreeMap;

fn hash(s: &str) -> i64 {
    let mut h: u64 = 0xcbf29ce484222325; // FNV-1a
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h ^= h >> 33; // mix the bits
    h = h.wrapping_mul(0xff51afd7ed558ccd);
    (h ^ (h >> 33)) as i64
}

fn build(n: usize) -> BTreeMap<i64, usize> {
    let mut ring = BTreeMap::new();
    for s in 0..n {
        for v in 0..100 { // virtual
            ring.insert(hash(&format!("srv{s}#{v}")), s);
        }
    }
    ring
}

fn owner(a: &BTreeMap<i64, usize>, k: &str) -> usize {
    let mut after = a.range(hash(k)..);
    let (_, s) = after.next().or(a.iter().next()).unwrap(); // close the ring
    *s
}

fn main() {
    let (with3, with4) = (build(3), build(4));
    let (mut simple, mut consistent) = (0, 0);
    for i in 0..10_000 {
        let k = format!("tenant-{i}");
        if hash(&k).rem_euclid(3) != hash(&k).rem_euclid(4) {
            simple += 1;
        }
        if owner(&with3, &k) != owner(&with4, &k) {
            consistent += 1;
        }
    }
    println!("hash % N: {}% of the keys moved", simple / 100);
    println!("ring: {}% moved", consistent / 100);
}
```

```output
hash % N: 74% of the keys moved
ring: 24% moved
```

```notes
14 = "This ring is the ketama of Nginx's `hash $tenant consistent`. Envoy's Maglev spreads more evenly."
35 = "With `hash % N`, going from 3 to 4 servers remaps almost everything: the deploy wipes the caches."
38 = "On the ring, only the new server's neighbors change. A giant tenant still overloads its instance: bounded load spills over."
```

```python name=hash_ring.py
from bisect import bisect_left

MASK = 2**64 - 1  # Python ints don't overflow


def stable_hash(s: str) -> int:
    h = 0xCBF29CE484222325  # FNV-1a
    for byte in s.encode():
        h = ((h ^ byte) * 0x100000001B3) & MASK
    h = ((h ^ (h >> 33)) * 0xFF51AFD7ED558CCD) & MASK  # mix
    return h ^ (h >> 33)


def build(n: int) -> list[tuple[int, int]]:
    return sorted(
        (stable_hash(f"srv{s}#{v}"), s)
        for s in range(n)
        for v in range(100)  # virtual
    )


def owner(ring: list[tuple[int, int]], key: str) -> int:
    i = bisect_left(ring, (stable_hash(key),))
    return ring[i % len(ring)][1]  # close the ring


with3, with4 = build(3), build(4)
simple = consistent = 0
for i in range(10_000):
    key = f"tenant-{i}"
    simple += stable_hash(key) % 3 != stable_hash(key) % 4
    consistent += owner(with3, key) != owner(with4, key)
print(f"hash % N: {simple // 100}% of the keys moved")
print(f"ring: {consistent // 100}% moved")
```

```output
hash % N: 75% of the keys moved
ring: 24% moved
```

```notes
6 = "Built-in `hash()` of a `str` changes on each run of Python, so two processes would disagree."
31 = "With `hash % N`, going from 3 to 4 servers remaps almost everything: the deploy wipes the caches."
32 = "On the ring, only the new server's neighbors change. A giant tenant still overloads its instance: bounded load spills over."
```

```go name=hash_ring.go
package main

import (
	"cmp"
	"fmt"
	"hash/fnv"
	"io"
	"slices"
)

func hash(s string) uint64 {
	f := fnv.New64a()
	io.WriteString(f, s)
	h := f.Sum64()
	h ^= h >> 33 // mix the bits
	h *= 0xff51afd7ed558ccd
	return h ^ (h >> 33)
}

type point struct {
	at     uint64
	server int
}

func build(n int) []point {
	var ring []point
	for s := range n {
		for v := range 100 { // virtual
			key := fmt.Sprintf("srv%d#%d", s, v)
			ring = append(ring, point{hash(key), s})
		}
	}
	slices.SortFunc(ring, func(a, b point) int {
		return cmp.Compare(a.at, b.at)
	})
	return ring
}

func owner(ring []point, key string) int {
	i, _ := slices.BinarySearchFunc(ring, hash(key),
		func(p point, h uint64) int {
			return cmp.Compare(p.at, h)
		})
	return ring[i%len(ring)].server // close the ring
}

func main() {
	with3, with4 := build(3), build(4)
	simple, consistent := 0, 0
	for i := range 10_000 {
		key := fmt.Sprintf("tenant-%d", i)
		if hash(key)%3 != hash(key)%4 {
			simple++
		}
		if owner(with3, key) != owner(with4, key) {
			consistent++
		}
	}
	fmt.Printf("hash %% N: %d%% of the keys moved\n", simple/100)
	fmt.Printf("ring: %d%% moved\n", consistent/100)
}
```

```output
hash % N: 75% of the keys moved
ring: 24% moved
```

```notes
11 = "`hash/maphash` takes a random seed: two instances would disagree. `hash/fnv` gives the same number everywhere."
44 = "On the ring, only the new server's neighbors change. A giant tenant still overloads its instance: bounded load spills over."
52 = "With `hash % N`, going from 3 to 4 servers remaps almost everything: the deploy wipes the caches."
```

```typescript name=hash_ring.ts
import { createHash } from "node:crypto";

// the same number in any process
function hash(text: string): number {
  const digest = createHash("sha1").update(text).digest();
  return digest.readUInt32BE(0);
}

type Point = { at: number; server: number };

function build(n: number): Point[] {
  const ring: Point[] = [];
  for (let s = 0; s < n; s++) {
    for (let v = 0; v < 100; v++) {
      ring.push({ at: hash(`srv${s}#${v}`), server: s });
    }
  }
  return ring.sort((a, b) => a.at - b.at);
}

// 1st point clockwise (binary search)
function owner(ring: Point[], key: string): number {
  const h = hash(key);
  let [lo, hi] = [0, ring.length];
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (ring[mid].at < h) lo = mid + 1;
    else hi = mid;
  }
  return ring[lo % ring.length].server; // wraps around
}

const [with3, with4] = [build(3), build(4)];
let plain = 0;
let steady = 0;
for (let i = 0; i < 10_000; i++) {
  const key = `tenant-${i}`;
  if (hash(key) % 3 !== hash(key) % 4) plain++;
  if (owner(with3, key) !== owner(with4, key)) steady++;
}
const pct = (n: number) => Math.floor(n / 100);
console.log(`hash % N: ${pct(plain)}% of the keys moved`);
console.log(`ring: ${pct(steady)}% moved`);
```

```output
hash % N: 75% of the keys moved
ring: 26% moved
```

```notes
5 = "A hash with a random seed would make two instances disagree. SHA-1 (Secure Hash Algorithm) gives the same number everywhere."
30 = "On the ring, only the new server's neighbors change. A giant tenant still overloads its instance: bounded load spills over."
38 = "With `hash % N`, going from 3 to 4 servers remaps almost everything: the deploy wipes the caches."
```

```kotlin name=hash_ring.kt
import java.util.TreeMap

fun hash(key: String): Long {
    var h = 0xcbf29ce484222325uL // FNV-1a
    for (c in key)
        h = (h xor c.code.toULong()) * 0x100000001b3uL
    h = h xor (h shr 33) // mix the bits
    h *= 0xff51afd7ed558ccduL
    return (h xor (h shr 33)).toLong()
}

fun ring(servers: Int) = TreeMap<Long, Int>().apply {
    for (s in 0 until servers)
        repeat(100) { put(hash("srv$s#$it"), s) } // virtual
}

fun TreeMap<Long, Int>.owner(key: String): Int =
    (ceilingEntry(hash(key)) ?: firstEntry()) // close the ring
        .value

fun main() {
    val with3 = ring(3)
    val with4 = ring(4)
    val keys = List(10_000) { "tenant-$it" }
    val simple = keys.count { hash(it).mod(3) != hash(it).mod(4) }
    val consistent = keys.count {
        with3.owner(it) != with4.owner(it)
    }
    println("hash % N: ${simple / 100}% of the keys moved")
    println("ring: ${consistent / 100}% moved")
}
```

```output
hash % N: 74% of the keys moved
ring: 24% moved
```

```notes
14 = "This ring is the ketama of Nginx's `hash $tenant consistent`. Envoy's Maglev spreads more evenly."
25 = "With `hash % N`, going from 3 to 4 servers remaps almost everything: the deploy wipes the caches."
26 = "On the ring, only the new server's neighbors change. A giant tenant still overloads its instance: bounded load spills over."
```

```php name=hash_ring.php
<?php

declare(strict_types=1);

// 16 hex digits: same input, same value in every process
function spread(string $key): string
{
    return hash("xxh64", $key);
}

/** @return list<array{string, int}> */
function build(int $n): array
{
    $ring = [];
    for ($s = 0; $s < $n; $s++) {
        for ($v = 0; $v < 100; $v++) { // virtual
            $ring[] = [spread("srv$s#$v"), $s];
        }
    }
    usort($ring, fn (array $a, array $b): int => strcmp($a[0], $b[0]));
    return $ring;
}

/** @param list<array{string, int}> $ring */
function owner(array $ring, string $key): int
{
    $point = spread($key);
    $low = 0;
    $high = count($ring);
    while ($low < $high) { // 1st ring point >= key
        $mid = intdiv($low + $high, 2);
        if (strcmp($ring[$mid][0], $point) < 0) {
            $low = $mid + 1;
        } else {
            $high = $mid;
        }
    }
    return $ring[$low % count($ring)][1]; // closes the ring
}

$with3 = build(3);
$with4 = build(4);
$plain = $consistent = 0;
for ($i = 0; $i < 10_000; $i++) {
    $key = "tenant-$i";
    $h = hexdec(substr(spread($key), 0, 8));
    if ($h % 3 !== $h % 4) {
        $plain++;
    }
    if (owner($with3, $key) !== owner($with4, $key)) {
        $consistent++;
    }
}
echo "hash % N: ", intdiv($plain, 100), "% of the keys moved\n";
echo "ring: ", intdiv($consistent, 100), "% moved\n";
```

```output
hash % N: 74% of the keys moved
ring: 20% moved
```

```notes
17 = "This ring is the ketama behind Nginx's `hash $tenant consistent`. Envoy's Maglev spreads more evenly."
47 = "With `hash % N`, going from 3 to 4 servers changes the owner of most keys: the deploy empties the caches."
50 = "On the ring, only the keys the new server takes over change owner. A giant tenant still overloads its instance."
```

```panel
kind = "list"
title = "Affinity and retry"
items = [
  "**Sticky session**: a cookie names the instance. It serves sessions kept in memory, costs balance and loses the session if the instance dies.",
  "Retry across several layers multiplies: client, Nginx and service with 3 attempts each become up to 27 calls, right when the system is weak.",
  "Exponential wait with random variation (**backoff with jitter**) keeps the attempts from all arriving together.",
]
```
