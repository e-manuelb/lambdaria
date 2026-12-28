+++
title = "How the internet works"
npc = "Mr. Bento Estiva"
hello = [
  "Hey, newcomer! A packet doesn't fly on its own, you know.",
  "Before you unload, you've got to find the dock, tie up the boat and check the seal.",
]
after = "Count the trips, not the weight. Every round trip is waiting."

[techniques.count-round-trips]
name = "Count round trips"
desc = "Network time is RTT times the waits: TCP, TLS (1 in 1.3, 2 in 1.2) and the request."

[techniques.shared-http-client]
name = "Shared HTTP client"
desc = "One client per destination, with a pool and keep-alive, so only the first call pays for TCP and TLS."

[techniques.refused-is-not-timeout]
name = "Refused is not timeout"
desc = "A fast refusal usually points to no process on the port; a timeout usually points to packets vanishing in the network."
+++

# The round-trip math

- A new connection pays for DNS, TCP and TLS before HTTP, and each step waits one RTT.
- Latency is RTT × waits + server: 3 RTT on a new connection with TLS 1.3, 1 on a reused one.
- If the dependency moves far away, I cut round trips: join, batch, parallel, cache or data close by.

## ideia.md

```md
# The round-trip math
- **DNS** (Domain Name System) swaps the name for the IP (Internet Protocol).
- **TCP** (Transmission Control Protocol) opens the connection.
- **TLS** (Transport Layer Security) encrypts and proves who the server is.
- Only then does **HTTP** (Hypertext Transfer Protocol) ask. Over TLS, it's **HTTPS** (HTTP Secure).
Each step waits one round trip, the **RTT** (Round-Trip Time). Only TLS 1.2 waits 2.
**Latency = RTT × waits + server time.** More bandwidth doesn't shorten the distance.
```

```notes
6 = "Light in fiber travels about 200 km per ms: a database 2,000 km away costs at least 20 ms."
7 = "A 1 KB response crosses the wire in microseconds: going from 1 to 10 Gbit/s barely changes the call."
```

```panel
kind = "bars"
title = "Measured with curl to Wikipedia (TLS 1.3)"
caption = "1st byte at 136 ms, RTT of ~34 ms: about 11 ms of the HTTP was the server. The model below ignores DNS and the server."
unit = "ms"
stacked = true
items = [
  { label = "DNS", value = 15.5, color = "tipo", text = "15.5 ms" },
  { label = "TCP", value = 33.8, color = "fn", text = "33.8 ms" },
  { label = "TLS", value = 41.1, color = "ok", text = "41.1 ms" },
  { label = "HTTP", value = 45.2, color = "acento", text = "45.2 ms" },
]
```

## FirstByte.java

```java
public class FirstByte {
    static final int RTT = 34; // ms, round trip

    // ttfb = TTFB, Time To First Byte
    // (time until the 1st byte) = RTT x waits
    static int ttfb(int tcp, int tls, int http) {
        return RTT * (tcp + tls + http);
    }

    public static void main(String[] args) {
        System.out.println("new, TLS 1.3: "
            + ttfb(1, 1, 1) + " ms");
        System.out.println("new, TLS 1.2: "
            + ttfb(1, 2, 1) + " ms");
        System.out.println("reused: "
            + ttfb(0, 0, 1) + " ms");
    }
}
```

```output
new, TLS 1.3: 102 ms
new, TLS 1.2: 136 ms
reused: 34 ms
```

```notes
14 = "In TLS 1.2 the client waits to learn the chosen cipher before sending the key. In 1.3, the key already goes in the 1st packet."
```

```rust name=first_byte.rs
const RTT: u32 = 34; // ms, round trip

// ttfb = TTFB, Time To First Byte
// (time until the 1st byte) = RTT x waits
fn ttfb(tcp: u32, tls: u32, http: u32) -> u32 {
    RTT * (tcp + tls + http)
}

fn main() {
    println!("new, TLS 1.3: {} ms", ttfb(1, 1, 1));
    println!("new, TLS 1.2: {} ms", ttfb(1, 2, 1));
    println!("reused: {} ms", ttfb(0, 0, 1));
}
```

```output
new, TLS 1.3: 102 ms
new, TLS 1.2: 136 ms
reused: 34 ms
```

```notes
11 = "In TLS 1.2 the client waits to learn the chosen cipher before sending the key. In 1.3, the key already goes in the 1st packet."
```

```python name=first_byte.py
RTT = 34  # ms, round trip


# ttfb = TTFB, Time To First Byte
# (time until the 1st byte) = RTT x waits
def ttfb(tcp: int, tls: int, http: int) -> int:
    return RTT * (tcp + tls + http)


print(f"new, TLS 1.3: {ttfb(1, 1, 1)} ms")
print(f"new, TLS 1.2: {ttfb(1, 2, 1)} ms")
print(f"reused: {ttfb(0, 0, 1)} ms")
```

```output
new, TLS 1.3: 102 ms
new, TLS 1.2: 136 ms
reused: 34 ms
```

```notes
11 = "In TLS 1.2 the client waits to learn the chosen cipher before sending the key. In 1.3, the key already goes in the 1st packet."
```

```go name=first_byte.go
package main

import "fmt"

const rtt = 34 // ms, round trip

// ttfb = TTFB, Time To First Byte
// (time until the 1st byte) = rtt x waits
func ttfb(tcp, tls, http int) int {
	return rtt * (tcp + tls + http)
}

func main() {
	fmt.Println("new, TLS 1.3:", ttfb(1, 1, 1), "ms")
	fmt.Println("new, TLS 1.2:", ttfb(1, 2, 1), "ms")
	fmt.Println("reused:", ttfb(0, 0, 1), "ms")
}
```

```output
new, TLS 1.3: 102 ms
new, TLS 1.2: 136 ms
reused: 34 ms
```

```notes
15 = "In TLS 1.2 the client waits to learn the chosen cipher before sending the key. In 1.3, the key already goes in the 1st packet."
```

```typescript name=first_byte.ts
const rtt = 34; // ms, round trip

// TTFB (Time To First Byte): time until the 1st byte
function ttfb(tcp: number, tls: number, http: number): number {
  return rtt * (tcp + tls + http);
}

console.log(`new, TLS 1.3: ${ttfb(1, 1, 1)} ms`);
console.log(`new, TLS 1.2: ${ttfb(1, 2, 1)} ms`);
console.log(`reused: ${ttfb(0, 0, 1)} ms`);
```

```output
new, TLS 1.3: 102 ms
new, TLS 1.2: 136 ms
reused: 34 ms
```

```notes
9 = "In TLS 1.2 the client waits to learn the chosen cipher before sending the key. In 1.3, the key already goes in the 1st packet."
```

```kotlin name=first_byte.kt
const val RTT = 34 // ms, round trip

// ttfb = TTFB, Time To First Byte
// (time until the 1st byte) = RTT x waits
fun ttfb(tcp: Int, tls: Int, http: Int): Int =
    RTT * (tcp + tls + http)

fun main() {
    println("new, TLS 1.3: ${ttfb(1, 1, 1)} ms")
    println("new, TLS 1.2: ${ttfb(1, 2, 1)} ms")
    println("reused: ${ttfb(0, 0, 1)} ms")
}
```

```output
new, TLS 1.3: 102 ms
new, TLS 1.2: 136 ms
reused: 34 ms
```

```notes
10 = "In TLS 1.2 the client waits to learn the chosen cipher before sending the key. In 1.3, the key already goes in the 1st packet."
```

```php name=first_byte.php
<?php

declare(strict_types=1);

const RTT = 34; // ms, round trip

// ttfb = TTFB, Time To First Byte
// (time until the 1st byte) = RTT x waits
function ttfb(int $tcp, int $tls, int $http): int
{
    return RTT * ($tcp + $tls + $http);
}

echo "new, TLS 1.3: ", ttfb(tcp: 1, tls: 1, http: 1), " ms\n";
echo "new, TLS 1.2: ", ttfb(tcp: 1, tls: 2, http: 1), " ms\n";
echo "reused: ", ttfb(tcp: 0, tls: 0, http: 1), " ms\n";
```

```output
new, TLS 1.3: 102 ms
new, TLS 1.2: 136 ms
reused: 34 ms
```

```notes
11 = "In TLS 1.2 the client waits to learn the chosen cipher before sending the key. In 1.3, the key already goes in the 1st packet."
```

```panel
kind = "list"
title = "Measure it on your machine"
items = [
  "`curl -so /dev/null -w 'dns=%{time_namelookup} tcp=%{time_connect} tls=%{time_appconnect} ttfb=%{time_starttransfer}\\n' https://www.wikipedia.org/`",
  "Each time is cumulative from the start: subtract the previous one to get each step.",
]
```

## incidente-regiao.log

{{quiz:c1-incident-1}}

# The error names the layer

- The exception names the layer: DNS, TCP, TLS or application.
- Refused comes instantly: nobody listens, so I check the process. Connect timeout is silence: I check the network.
- HTTP is stateless: the session rides in the cookie or token, and any instance serves.

## ideia.md

```md
# Each layer handles one part
- **IP** is the building's address: carries packets between machines, no guarantee.
- The **port** is the apartment: picks the program that receives.
- **TCP** is registered mail: numbers, confirms and resends what got lost.
- **UDP** (User Datagram Protocol) sends loose, no connection or handshake: DNS, voice, video, games.
- On top, HTTP/1.1 is **text**: start line, headers, blank line and body.
- HTTP is **stateless**: the session is the cookie or token resent on every request.
```

```notes
6 = "`Host` picks one of several sites on the same IP. `Content-Length` gives the body size in bytes, and the connection can stay open."
7 = "So any instance behind the load balancer serves the next request, if state lives outside it. A connection isn't a session."
```

```panel
kind = "table"
title = "Request and response side by side"
caption = "Just text, line by line, inside the TCP connection. HTTP/2 sends the same in binary frames."
header = ["Request", "Response"]
rows = [
  ["`GET /orders/42 HTTP/1.1`", "`HTTP/1.1 200 OK`"],
  ["`Host: shop.example.com`", "`Content-Type: application/json`"],
  ["`Cookie: SESSION=8f3a...`", "`Content-Length: 9`"],
  ["(blank line)", "(blank line)"],
  ["(no body in a GET)", "`{\"id\":42}`"],
]
```

## Refused.java

```java
import java.net.*;

public class Refused {
    public static void main(String[] a) throws Exception {
        var ip = InetAddress.getLoopbackAddress();
        int port;
        try (var srv = new ServerSocket(0, 50, ip)) {
            port = srv.getLocalPort();
            try (var s = new Socket(ip, port)) {
                System.out.println("up: connected");
            }
        } // server closed: nobody listens anymore

        var target = new InetSocketAddress(ip, port);
        try (var s = new Socket()) {
            s.connect(target, 2000); // connect timeout
        } catch (ConnectException e) {
            System.out.println("down: "
                + e.getClass().getSimpleName());
            System.out.println("msg: " + e.getMessage());
        }
    }
}
```

```output
up: connected
down: ConnectException
msg: Connection refused
```

```notes
17 = "Instant, without waiting 2 s: the destination answered with a TCP RST (reset). Nobody listens on the port."
```

```rust name=refused.rs
use std::net::{TcpListener, TcpStream};

fn main() {
    let target = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let r = TcpStream::connect_timeout(&target, std::time::Duration::from_secs(2));
    println!("{:?}", r.unwrap_err().kind());
}
```

```output
ConnectionRefused
```

```notes
5 = "At once, not after 2 s: RST. That separates refused from timeout."
```

```python name=refused.py
import socket

with socket.create_server(("127.0.0.1", 0)) as server:
    target = server.getsockname()
    with socket.create_connection(target):
        print("up: connected")
# server closed: nobody listens anymore

try:
    socket.create_connection(target, timeout=2)  # connect timeout
except ConnectionRefusedError as e:
    print(f"down: {type(e).__name__}")
    print(f"msg: {e.strerror}")
```

```output
up: connected
down: ConnectionRefusedError
msg: Connection refused
```

```notes
11 = "Other layers: `socket.gaierror` (DNS), `TimeoutError` (silence), `ssl.SSLError` (TLS)."
```

```go name=refused.go
package main

import (
	"errors"
	"fmt"
	"net"
	"syscall"
	"time"
)

func main() {
	srv, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		panic(err)
	}
	addr := srv.Addr().String()
	up, err := net.Dial("tcp", addr)
	if err != nil {
		panic(err)
	}
	fmt.Println("up: connected")
	up.Close()
	srv.Close() // server closed: nobody listens anymore

	_, err = net.DialTimeout("tcp", addr, 2*time.Second)
	var op *net.OpError
	if errors.As(err, &op) {
		fmt.Println("down:", op.Op)
		fmt.Println("msg:", op.Err)
	}
	fmt.Println("refused:", errors.Is(err, syscall.ECONNREFUSED))
}
```

```output
up: connected
down: dial
msg: connect: connection refused
refused: true
```

```notes
25 = "Instant: a TCP RST (reset) came back."
```

```typescript name=refused.ts
import { once } from "node:events";
import { connect, createServer } from "node:net";
import type { AddressInfo } from "node:net";

const server = createServer().listen(0, "127.0.0.1");
await once(server, "listening");
const { port } = server.address() as AddressInfo;

const connection = connect(port, "127.0.0.1");
await once(connection, "connect");
console.log("up: connected");
connection.destroy();
server.close(); // server closed: nobody listens anymore

const other = connect({ port, host: "127.0.0.1" });
other.setTimeout(2000, () =>
  other.destroy(new Error("timed out")),
);
try {
  await once(other, "connect");
} catch (error) {
  const { syscall, code } = error as NodeJS.ErrnoException;
  console.log("down:", syscall);
  console.log("code:", code);
}
```

```output
up: connected
down: connect
code: ECONNREFUSED
```

```notes
16 = "The deadline is ours: `setTimeout` counts silence on the socket, and `destroy` gives up the attempt."
```

```kotlin name=refused.kt
import java.net.*

fun main() {
    val ip = InetAddress.getLoopbackAddress()
    val port = ServerSocket(0, 50, ip).use { server ->
        Socket(ip, server.localPort).use {
            println("up: connected")
        }
        server.localPort
    } // server closed: nobody listens anymore

    val target = InetSocketAddress(ip, port)
    try {
        Socket().use { it.connect(target, 2000) } // connect timeout
    } catch (e: ConnectException) {
        println("down: ${e.javaClass.simpleName}")
    }
}
```

```output
up: connected
down: ConnectException
```

```notes
14 = "Instant, without waiting 2 s: the destination answered with a TCP RST (reset). Nobody listens on the port."
```

```php name=refused.php
<?php

declare(strict_types=1);

$server = stream_socket_server("tcp://127.0.0.1:0")
    ?: throw new RuntimeException("no server");
$target = "tcp://" . stream_socket_get_name($server, false);

if (stream_socket_client($target, timeout: 2) !== false) {
    echo "up: connected\n";
}
fclose($server); // server closed: nobody listens anymore

$client = @stream_socket_client($target, $code, $message, 2); // connect timeout
if ($client === false) {
    echo "down: $message\n";
    echo "code: $code\n";
}
```

```output
up: connected
down: Connection refused
code: 111
```

```notes
14 = "At once, not after 2 s: a TCP RST (reset) came back. Returns `false`, no exception; `@` hides the warning. 111 is `ECONNREFUSED` on Linux."
```

```panel
kind = "table"
title = "The exception names the layer"
header = ["Exception", "Layer", "What happened"]
rows = [
  ["`UnknownHostException`", "DNS", "DNS didn't find the IP"],
  ["`ConnectException`", "TCP", "refused: nobody listening on the port"],
  ["`SocketTimeoutException: Connect timed out`, `HttpConnectTimeoutException`", "TCP", "connect timeout: silence until the deadline"],
  ["`SSLHandshakeException`", "TLS", "the handshake failed, e.g. certificate"],
  ["`SocketTimeoutException: Read timed out`, `HttpTimeoutException`", "response", "the server was slow"],
  ["status 4xx/5xx", "application", "the server returned an error"],
]
```

## incidente-deploy.log

{{quiz:c2-incident-1}}

# Reuse the connection

- A new connection pays for TCP and TLS; the pool pays that once per connection, not per request.
- In Java the pool lives inside the HttpClient, so I create one client per destination, as a @Bean, and never one per call.
- HTTP/1.1 blocks on the slow response, HTTP/2 blocks on TCP, HTTP/3 over QUIC doesn't block on the transport.

## ideia.md

```md
# Opening a connection is expensive: reuse it
- **Keep-alive**: the connection stays open after the response. The next call pays for neither TCP nor TLS.
- **Pool**: the client keeps open connections and pays the handshake once per connection, not per request.
- The pool lives inside the client: **one HttpClient or RestClient per destination**, as a `@Bean`.
- **HTTP/1.1**: one response at a time on each connection. **HTTP/2**: several streams **multiplexed** on one.
- **HTTP/3**: runs over QUIC, on UDP, and removes the blocking HTTP/2 still has in TCP.
```

```notes
5 = "If the 1st response is slow, the others on the connection wait behind it: **head-of-line blocking**."
```

```panel
kind = "table"
title = "The three versions"
caption = "The semantics are the same in all three, defined in RFC (Request for Comments) 9110; the transport changes."
header = ["Version", "Where it blocks"]
rows = [
  ["HTTP/1.1", "in the application: a slow response blocks the connection; so it opens several"],
  ["HTTP/2", "in TCP: one lost packet holds up every stream"],
  ["HTTP/3", "doesn't block in the transport; UDP blocked on some networks"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## Connections.java

```java
import com.sun.net.httpserver.HttpServer;
import java.net.*;
import java.net.http.*;
import java.util.*;

public class Connections {
    static Set<Integer> ports =
        Collections.synchronizedSet(new HashSet<>());

    public static void main(String[] a) throws Exception {
        var srv = HttpServer.create(
            new InetSocketAddress("127.0.0.1", 0), 0);
        srv.createContext("/", t -> {
            ports.add(t.getRemoteAddress().getPort());
            t.sendResponseHeaders(200, -1);
            t.close();
        });
        srv.start();
        var req = HttpRequest.newBuilder(URI.create(
            "http://127.0.0.1:"
            + srv.getAddress().getPort() + "/")).build();
        var discard = HttpResponse.BodyHandlers.discarding();

        for (int i = 0; i < 8; i++)
            HttpClient.newHttpClient().send(req, discard);
        System.out.println("new client per call: "
            + ports.size() + " connections");

        ports.clear();
        var http = HttpClient.newHttpClient();
        for (int i = 0; i < 8; i++) http.send(req, discard);
        System.out.println("one shared client: "
            + ports.size() + " connection");
        srv.stop(0);
    }
}
```

```output
new client per call: 8 connections
one shared client: 1 connection
```

```notes
14 = "Each TCP connection uses a different source port on the client: counting ports is counting connections."
25 = "The trap in practice: 8 clients, 8 empty pools, 8 connections."
```

```rust name=connections.rs
use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

fn serve(srv: TcpListener, connections: Arc<AtomicUsize>) {
    for s in srv.incoming() {
        connections.fetch_add(1, Ordering::SeqCst);
        thread::spawn(move || handle(s.unwrap()));
    }
}

fn handle(mut s: TcpStream) {
    let mut reader = BufReader::new(s.try_clone().unwrap());
    let mut line = String::new();
    while reader.read_line(&mut line).unwrap_or(0) > 0 {
        if line == "\r\n" {
            s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n").unwrap();
        }
        line.clear();
    }
}

struct Client {
    addr: SocketAddr,
    connection: Option<BufReader<TcpStream>>, // the pool, of just one
}

impl Client {
    fn new(addr: SocketAddr) -> Client {
        Client { addr, connection: None }
    }

    fn get(&mut self) {
        let addr = self.addr;
        let c = self.connection.get_or_insert_with(|| {
            BufReader::new(TcpStream::connect(addr).unwrap())
        });
        c.get_mut().write_all(b"GET / HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
        let mut line = String::new();
        while line != "\r\n" {
            line.clear();
            c.read_line(&mut line).unwrap();
        }
    }
}

fn main() {
    let srv = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = srv.local_addr().unwrap();
    let connections = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&connections);
    thread::spawn(move || serve(srv, counter));

    for _ in 0..8 {
        Client::new(addr).get();
    }
    let n = connections.swap(0, Ordering::SeqCst);
    println!("new client per call: {n} connections");

    let mut http = Client::new(addr);
    for _ in 0..8 {
        http.get();
    }
    let n = connections.load(Ordering::SeqCst);
    println!("one shared client: {n} connection");
}
```

```output
new client per call: 8 connections
one shared client: 1 connection
```

```notes
9 = "The server counts every accepted connection: each `TcpStream::connect` is a new TCP connection."
57 = "The trap in practice: 8 clients, 8 empty pools, 8 connections."
```

```python name=connections.py
import http.client
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

ports: set[int] = set()


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"  # keeps the connection open

    def do_GET(self) -> None:
        ports.add(self.client_address[1])
        self.send_response(200)
        self.send_header("Content-Length", "0")
        self.end_headers()

    def log_message(self, *args: object) -> None:
        pass


def get(client: http.client.HTTPConnection) -> None:
    client.request("GET", "/")
    client.getresponse().read()


server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
threading.Thread(target=server.serve_forever, daemon=True).start()

clients = [http.client.HTTPConnection(*server.server_address) for _ in range(8)]
for client in clients:
    get(client)
print(f"new client per call: {len(ports)} connections")

ports.clear()
shared = http.client.HTTPConnection(*server.server_address)
for _ in range(8):
    get(shared)
print(f"one shared client: {len(ports)} connection")
server.shutdown()
```

```output
new client per call: 8 connections
one shared client: 1 connection
```

```notes
9 = "The default is HTTP/1.0, which closes after each response. Keep-alive needs 1.1."
12 = "Each TCP connection uses a different source port on the client: counting ports is counting connections."
29 = "`HTTPConnection` is one connection: 8 objects, 8 connections, even against the same host."
```

```go name=connections.go
package main

import (
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"sync"
)

func get(c *http.Client, url string) {
	r, err := c.Get(url)
	if err != nil {
		panic(err)
	}
	io.Copy(io.Discard, r.Body) // read it all, or no reuse
	r.Body.Close()
}

func main() {
	var mu sync.Mutex
	ports := map[string]bool{}
	srv := httptest.NewServer(http.HandlerFunc(
		func(w http.ResponseWriter, r *http.Request) {
			mu.Lock()
			defer mu.Unlock()
			ports[r.RemoteAddr] = true
		}))
	defer srv.Close()

	for range 8 {
		get(&http.Client{Transport: &http.Transport{}}, srv.URL)
	}
	fmt.Println("new transport per call:", len(ports), "connections")

	clear(ports)
	shared := &http.Client{Transport: &http.Transport{}}
	for range 8 {
		get(shared, srv.URL)
	}
	fmt.Println("one shared client:", len(ports), "connection")
}
```

```output
new transport per call: 8 connections
one shared client: 1 connection
```

```notes
27 = "Each TCP connection uses a different source port on the client: counting ports is counting connections."
32 = "A new `Transport` is a new, empty pool: 8 calls, 8 connections. A `&http.Client{}` with no `Transport` would share `http.DefaultTransport`."
37 = "The calls here run one after another."
```

```typescript name=connections.ts
import { once } from "node:events";
import { Agent, createServer, get } from "node:http";
import type { AddressInfo } from "node:net";

const ports = new Set<number | undefined>();
const server = createServer((req, res) => {
  ports.add(req.socket.remotePort);
  res.end("ok");
}).listen(0, "127.0.0.1");
await once(server, "listening");
const { port } = server.address() as AddressInfo;

function fetchOnce(agent: Agent): Promise<void> {
  return new Promise((done, fail) => {
    get({ port, host: "127.0.0.1", agent }, (res) => {
      res.resume(); // read it all, or no reuse
      res.on("end", done);
    }).on("error", fail);
  });
}

for (let i = 0; i < 8; i++) {
  const fresh = new Agent({ keepAlive: true });
  await fetchOnce(fresh);
  fresh.destroy();
}
console.log(`new agent per call: ${ports.size} connections`);

ports.clear();
const shared = new Agent({ keepAlive: true });
for (let i = 0; i < 8; i++) await fetchOnce(shared);
console.log(`one shared agent: ${ports.size} connection`);

shared.destroy();
server.close();
```

```output
new agent per call: 8 connections
one shared agent: 1 connection
```

```notes
7 = "Each TCP connection uses a different source port on the client: counting ports is counting connections."
23 = "A new `Agent` is a new, empty pool: 8 calls, 8 connections. A `get` with no `agent` would share `http.globalAgent`."
30 = "The calls here run one after another. Parallel calls open more connections, and `maxSockets` caps them per host."
```

```kotlin name=connections.kt
import com.sun.net.httpserver.HttpServer
import java.net.*
import java.net.http.*
import java.util.concurrent.ConcurrentHashMap

fun main() {
    val ports = ConcurrentHashMap.newKeySet<Int>()
    val server = HttpServer.create(InetSocketAddress("127.0.0.1", 0), 0)
    server.createContext("/") {
        ports.add(it.remoteAddress.port)
        it.sendResponseHeaders(200, -1)
        it.close()
    }
    server.start()
    val url = "http://127.0.0.1:${server.address.port}/"
    val request = HttpRequest.newBuilder(URI.create(url)).build()
    val discard = HttpResponse.BodyHandlers.discarding()

    repeat(8) { HttpClient.newHttpClient().send(request, discard) }
    println("new client per call: ${ports.size} connections")

    ports.clear()
    val http = HttpClient.newHttpClient()
    repeat(8) { http.send(request, discard) }
    println("one shared client: ${ports.size} connection")
    server.stop(0)
}
```

```output
new client per call: 8 connections
one shared client: 1 connection
```

```notes
10 = "Each TCP connection uses a different source port on the client: counting ports is counting connections."
19 = "The trap in practice: 8 clients, 8 empty pools, 8 connections."
```

```php name=connections.php
<?php

declare(strict_types=1);

/** @param resource $server */
function serve($server): void
{
    // one connection at a time, until the client closes it
    while ($connection = stream_socket_accept($server)) {
        while (($line = fgets($connection)) !== false) {
            if ($line === "\r\n") { // blank line: the request ended
                fwrite($connection, "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok");
            }
        }
    }
}

function client(string $url): CurlHandle
{
    $http = curl_init($url) ?: throw new RuntimeException("no curl");
    curl_setopt($http, CURLOPT_RETURNTRANSFER, true);
    return $http;
}

function get(CurlHandle $http): int
{
    curl_exec($http);
    return curl_getinfo($http, CURLINFO_NUM_CONNECTS);
}

$server = stream_socket_server("tcp://127.0.0.1:0")
    ?: throw new RuntimeException("no server");
$url = "http://" . stream_socket_get_name($server, false) . "/";
$pid = pcntl_fork();
if ($pid === 0) {
    serve($server);
    exit(0);
}

$opened = 0;
for ($i = 0; $i < 8; $i++) {
    $opened += get(client($url));
}
echo "new client per call: $opened connections\n";

$opened = 0;
$shared = client($url);
for ($i = 0; $i < 8; $i++) {
    $opened += get($shared);
}
echo "one shared client: $opened connection\n";

posix_kill($pid, SIGKILL);
pcntl_waitpid($pid, $status);
```

```output
new client per call: 8 connections
one shared client: 1 connection
```

```notes
20 = "A new `CurlHandle` starts with its own empty connection cache: 8 handles, 8 connections."
28 = "How many new connections this transfer had to open. 0 means it reused one."
47 = "Under PHP-FPM a handle dies with the request. PHP 8.5 adds `curl_share_init_persistent` to keep connections across requests."
```

# Deadlines and incidents

- Every client has a connect and read timeout below its caller's deadline; without them, a slow partner holds the threads.
- In Java it's a RestClient @Bean, and a network failure arrives as ResourceAccessException, apart from 4xx and 5xx.
- Retry only on an idempotent request.

## incidente-1.log

{{quiz:c4-incident-1}}

## HttpClientConfig.java

```java
import com.sun.net.httpserver.HttpServer;
import java.net.InetSocketAddress;
import java.net.http.HttpClient;
import java.time.Duration;
import java.util.concurrent.Executors;
import org.springframework.http.client.*;
import org.springframework.web.client.*;

public class HttpClientConfig {
    // in Spring Boot: a @Bean, created once
    static RestClient shipping(String url) {
        var http = HttpClient.newBuilder()
            .connectTimeout(Duration.ofSeconds(2))
            .build();
        var f = new JdkClientHttpRequestFactory(http);
        f.setReadTimeout(Duration.ofSeconds(1));
        return RestClient.builder()
            .baseUrl(url)
            .requestFactory(f)
            .build();
    }

    public static void main(String[] a)
            throws Exception {
        var srv = HttpServer.create(
            new InetSocketAddress("127.0.0.1", 0), 0);
        srv.createContext("/", t -> {
            if (t.getRequestURI().getPath()
                    .equals("/slow")) pause(3000);
            byte[] b = "R$ 19.90".getBytes();
            t.sendResponseHeaders(200, b.length);
            t.getResponseBody().write(b);
            t.close();
        });
        srv.setExecutor(Executors
            .newVirtualThreadPerTaskExecutor());
        srv.start();
        var shipping = shipping("http://127.0.0.1:"
            + srv.getAddress().getPort());

        System.out.println("fast: " + shipping.get()
            .uri("/fast").retrieve()
            .body(String.class));
        long t0 = System.nanoTime();
        try {
            shipping.get().uri("/slow").retrieve()
                .body(String.class);
        } catch (ResourceAccessException e) {
            long s = Math.round(
                (System.nanoTime() - t0) / 1e9);
            System.out.println("slow: gave up after "
                + s + " s");
            System.out.println("cause: " + e.getCause()
                .getClass().getSimpleName());
        }
        srv.stop(0);
    }

    static void pause(int ms) {
        try { Thread.sleep(ms); }
        catch (InterruptedException e) {}
    }
}
```

```output
fast: R$ 19.90
slow: gave up after 1 s
cause: HttpTimeoutException
```

```notes
13 = "**Connect timeout**: bounds opening the connection, the TCP and, with HTTPS, the TLS."
16 = "**Read timeout**: the response deadline, counted until the body is read."
48 = "An input/output failure (timeout, refused, reset) lands here, with the cause inside. Status 4xx and 5xx arrive as `RestClientResponseException`."
```

```rust name=http_client.rs
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread;
use std::time::{Duration, Instant};

fn serve(srv: TcpListener) {
    for s in srv.incoming() {
        thread::spawn(move || handle(s.unwrap()));
    }
}

fn handle(mut s: TcpStream) {
    let mut reader = BufReader::new(s.try_clone().unwrap());
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    if line.contains("/slow") {
        thread::sleep(Duration::from_millis(3000));
    }
    let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Length: 8\r\n\r\nR$ 19.90");
}

struct Shipping {
    addr: SocketAddr,
}

impl Shipping {
    fn get(&self, path: &str) -> io::Result<String> {
        let mut s = TcpStream::connect_timeout(&self.addr, Duration::from_secs(2))?;
        s.set_read_timeout(Some(Duration::from_secs(1)))?;
        write!(s, "GET {path} HTTP/1.1\r\nHost: shipping\r\nConnection: close\r\n\r\n")?;
        let mut response = String::new();
        s.read_to_string(&mut response)?;
        Ok(response.rsplit("\r\n\r\n").next().unwrap().to_string())
    }
}

fn main() {
    let srv = TcpListener::bind("127.0.0.1:0").unwrap();
    let shipping = Shipping { addr: srv.local_addr().unwrap() };
    thread::spawn(move || serve(srv));

    println!("fast: {}", shipping.get("/fast").unwrap());
    let t0 = Instant::now();
    if let Err(e) = shipping.get("/slow") {
        let s = t0.elapsed().as_secs_f64().round();
        println!("slow: gave up in {s} s");
        println!("cause: {:?}", e.kind());
    }
}
```

```output
fast: R$ 19.90
slow: gave up in 1 s
cause: WouldBlock
```

```notes
28 = "**Connect timeout**: bounds the TCP and, over HTTPS, the TLS."
29 = "**Read timeout**: deadline of each read. Expires as `WouldBlock` on Unix, `TimedOut` on Windows."
47 = "An input/output failure (timeout, refused, reset) arrives as an `io::Error`; the `ErrorKind` says which."
```

```python name=http_client.py
import http.client
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


class Shipping:
    def __init__(self, host: str, port: int) -> None:
        self.host, self.port = host, port

    def get(self, path: str) -> str:
        conn = http.client.HTTPConnection(self.host, self.port, timeout=2)
        try:
            conn.connect()
            conn.sock.settimeout(1)
            conn.request("GET", path)
            return conn.getresponse().read().decode()
        finally:
            conn.close()


class Handler(BaseHTTPRequestHandler):
    def do_GET(self) -> None:
        if self.path == "/slow":
            time.sleep(3)
        body = b"R$ 19.90"
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args: object) -> None:
        pass


server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
threading.Thread(target=server.serve_forever, daemon=True).start()
shipping = Shipping(*server.server_address)

print(f"fast: {shipping.get('/fast')}")
t0 = time.monotonic()
try:
    shipping.get("/slow")
except OSError as e:
    print(f"slow: gave up after {round(time.monotonic() - t0)} s")
    print(f"cause: {type(e).__name__}")
```

```output
fast: R$ 19.90
slow: gave up after 1 s
cause: TimeoutError
```

```notes
12 = "**Connect timeout**: bounds the TCP and, over HTTPS, the TLS."
15 = "**Read timeout**: the deadline of each blocking read, not of the whole response."
44 = "4xx and 5xx don't raise: check `status`."
```

```go name=http_client.go
package main

import (
	"context"
	"errors"
	"fmt"
	"io"
	"net"
	"net/http"
	"net/http/httptest"
	"time"
)

// in a real service: created once, at startup
func shippingClient() *http.Client {
	dialer := &net.Dialer{Timeout: 2 * time.Second}
	return &http.Client{
		Timeout: time.Second,
		Transport: &http.Transport{
			DialContext: dialer.DialContext,
		},
	}
}

func get(c *http.Client, url string) (string, error) {
	r, err := c.Get(url)
	if err != nil {
		return "", err
	}
	defer r.Body.Close()
	b, err := io.ReadAll(r.Body)
	return string(b), err
}

func main() {
	srv := httptest.NewServer(http.HandlerFunc(
		func(w http.ResponseWriter, r *http.Request) {
			if r.URL.Path == "/slow" {
				select {
				case <-time.After(3 * time.Second):
				case <-r.Context().Done(): // client left
					return
				}
			}
			io.WriteString(w, "R$ 19.90")
		}))
	defer srv.Close()
	shipping := shippingClient()

	price, err := get(shipping, srv.URL+"/fast")
	if err != nil {
		panic(err)
	}
	fmt.Println("fast:", price)
	if _, err := get(shipping, srv.URL+"/slow"); err != nil {
		var ne net.Error
		fmt.Println("slow: gave up, limit", shipping.Timeout)
		fmt.Println("timeout:", errors.As(err, &ne) && ne.Timeout())
		fmt.Println("deadline:",
			errors.Is(err, context.DeadlineExceeded))
	}
}
```

```output
fast: R$ 19.90
slow: gave up, limit 1s
timeout: true
deadline: true
```

```notes
16 = "**Connect timeout**: the dialer bounds opening the TCP connection. The TLS handshake has its own, `TLSHandshakeTimeout`."
18 = "**Total deadline**: `Client.Timeout` counts connecting, redirects and reading the body."
56 = "An expired deadline lands in `err`, and it answers as a timeout and as `context.DeadlineExceeded`. A 4xx or 5xx is not an error: check `StatusCode`."
```

```typescript name=http_client.ts
import { once } from "node:events";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";

const limitMs = 1000;

async function fetchText(url: string): Promise<string> {
  const res = await fetch(url, {
    signal: AbortSignal.timeout(limitMs),
  });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.text();
}

const server = createServer((req, res) => {
  const delay = req.url === "/slow" ? 3000 : 0;
  const timer = setTimeout(
    () => res.end("R$ 19.90"),
    delay,
  );
  res.on("close", () => clearTimeout(timer));
}).listen(0, "127.0.0.1");
await once(server, "listening");
const { port } = server.address() as AddressInfo;
const base = `http://127.0.0.1:${port}`;

console.log("fast:", await fetchText(`${base}/fast`));
try {
  await fetchText(`${base}/slow`);
} catch (error) {
  console.log(`slow: gave up, limit ${limitMs} ms`);
  console.log("error:", (error as Error).name);
}
server.close();
```

```output
fast: R$ 19.90
slow: gave up, limit 1000 ms
error: TimeoutError
```

```notes
8 = "**Connect timeout**: Node's `fetch` already gives up connecting after about 10 s."
9 = "**Total deadline**: the signal counts connecting, redirects and reading the body."
11 = "A 4xx or 5xx does not reject the promise: check `ok`. An expired deadline rejects with `TimeoutError`."
```

```kotlin name=http_client.kt
import com.sun.net.httpserver.HttpServer
import java.net.*
import java.net.http.*
import java.time.Duration
import java.util.concurrent.Executors

// in a real service: created once, at startup
val http: HttpClient = HttpClient.newBuilder()
    .connectTimeout(Duration.ofSeconds(2))
    .build()

fun quote(url: String): String {
    val request = HttpRequest.newBuilder(URI.create(url))
        .timeout(Duration.ofSeconds(1))
        .build()
    val text = HttpResponse.BodyHandlers.ofString()
    return http.send(request, text).body()
}

fun main() {
    val server = HttpServer.create(
        InetSocketAddress("127.0.0.1", 0), 0)
    server.createContext("/") {
        val path = it.requestURI.path
        if (path == "/slow") Thread.sleep(3000)
        val bytes = "R$ 19.90".toByteArray()
        it.sendResponseHeaders(200, bytes.size.toLong())
        it.responseBody.flush() // headers leave now
        if (path == "/stall") Thread.sleep(2000)
        it.responseBody.write(bytes)
        it.close()
    }
    server.executor =
        Executors.newVirtualThreadPerTaskExecutor()
    server.start()
    val base = "http://127.0.0.1:${server.address.port}"

    println("fast: ${quote("$base/fast")}")
    var t0 = System.nanoTime()
    fun seconds() = Math.round((System.nanoTime() - t0) / 1e9)
    try {
        quote("$base/slow")
    } catch (e: HttpTimeoutException) {
        println("slow: gave up after ${seconds()} s")
        println("error: ${e.javaClass.simpleName}")
    }
    t0 = System.nanoTime()
    val late = quote("$base/stall")
    println("slow body: $late after ${seconds()} s")
    server.stop(0)
}
```

```output
fast: R$ 19.90
slow: gave up after 1 s
error: HttpTimeoutException
slow body: R$ 19.90 after 2 s
```

```notes
9 = "**Connect timeout**: bounds opening a new connection, TCP and, over HTTPS, TLS. A reused connection skips it."
14 = "**Response deadline**: counts until status and headers arrive, not the body. In JDK 25, a later stall raises nothing."
43 = "A 4xx or 5xx does not throw: check `statusCode()`."
```

```php name=http_client.php
<?php

declare(strict_types=1);

// in a long-running worker: created once and reused
function shippingClient(): CurlHandle
{
    $http = curl_init() ?: throw new RuntimeException("no curl");
    curl_setopt_array($http, [
        CURLOPT_RETURNTRANSFER => true,
        CURLOPT_CONNECTTIMEOUT_MS => 500,
        CURLOPT_TIMEOUT => 1,
    ]);
    return $http;
}

/** @param resource $server */
function serve($server): void
{
    while ($connection = stream_socket_accept($server)) {
        $start = (string) fgets($connection);
        while (!in_array(fgets($connection), ["\r\n", false], true)) {
            // skip the headers
        }
        if (str_contains($start, "/slow")) {
            sleep(3);
        }
        $body = 'R$ 19.90';
        fwrite($connection, "HTTP/1.1 200 OK\r\nConnection: close\r\n"
            . "Content-Length: " . strlen($body) . "\r\n\r\n$body");
        fclose($connection);
    }
}

$server = stream_socket_server("tcp://127.0.0.1:0")
    ?: throw new RuntimeException("no server");
$base = "http://" . stream_socket_get_name($server, false);
$pid = pcntl_fork();
if ($pid === 0) {
    serve($server);
    exit(0);
}

$shipping = shippingClient();
curl_setopt($shipping, CURLOPT_URL, "$base/fast");
echo "fast: ", curl_exec($shipping), "\n";

curl_setopt($shipping, CURLOPT_URL, "$base/slow");
$t0 = hrtime(true);
if (curl_exec($shipping) === false) {
    echo "slow: gave up after ", round((hrtime(true) - $t0) / 1e9), " s\n";
    echo "error: ", curl_strerror(curl_errno($shipping)), "\n";
}

posix_kill($pid, SIGKILL);
pcntl_waitpid($pid, $status);
```

```output
fast: R$ 19.90
slow: gave up after 1 s
error: Timeout was reached
```

```notes
11 = "**Connect timeout**: bounds opening the connection: name lookup, TCP and, over HTTPS, TLS."
12 = "**Total deadline**: counts connecting, sending and reading the whole response."
50 = "A network failure returns `false`, and `curl_errno` says which. A 4xx or 5xx is not a failure: check `CURLINFO_RESPONSE_CODE`."
```

```panel
kind = "table"
title = "The two deadlines"
caption = "`/slow` takes 3 s; the 1 s read timeout gives up in 1 s."
header = ["Deadline", "Without it"]
rows = [
  ["connect", "the OS gives up after ~2 min, resending SYN (synchronize); Node fetch: ~10 s"],
  ["read", "it waits minutes, or forever"],
]
```

## incidente-2.log

{{quiz:c4-incident-2}}

# Going deeper: what the interviewer digs into

- Whoever closes first leaves the source port in TIME_WAIT for 60 s: only ~470 new connections per second per destination. The fix is the pool, not the kernel.
- 0-RTT saves the TLS round trip but accepts replay: only safe requests, like GET.
- HTTP/3 is discovered, not negotiated, falls back to TCP if UDP is blocked and, in the HttpClient, only works from JDK 26, as an opt-in.

## incidente-portas.log

{{quiz:c5-incident-1}}

## protocolos.md

```md
# 0-RTT, HTTP/3 and what goes in the clear
- **0-RTT**: a returning client sends the request along with the 1st TLS 1.3 packet.
- The risk is **replay**: the request may be repeated. Only safe requests, like GET.
- **HTTP/3** is discovered, not negotiated: `Alt-Svc: h3=":443"` in the response or an HTTPS DNS record.
- With UDP blocked on 443, the client falls back to TCP: HTTP/2 must keep working.
- The JDK (Java Development Kit) HttpClient speaks HTTP/3 only from JDK 26; in the LTS (Long-Term Support) 21 and 25, it doesn't.
- **SNI** (Server Name Indication) goes unencrypted in the 1st packet: it says which site on the IP the client wants.
```

```notes
2 = "The key comes from the previous connection's session ticket, a PSK (Pre-Shared Key). No ticket, no 0-RTT; over TCP, the TCP handshake still happens."
4 = "HTTP/2 is agreed inside TLS, through ALPN. HTTP/3 runs on UDP, so the client must know beforehand."
7 = "Anyone in the middle sees only the IP, the port and the SNI. It's what the server uses to pick the certificate."
```

```panel
kind = "list"
title = "HTTP/2 in production"
items = [
  "Behind an **L4** (Layer 4) load balancer, the long connection sticks to one backend: new pods get no traffic.",
  "Limit of ~100 streams per connection: past that, the client queues or opens another.",
  "`server.http2.enabled=true` gives h2c, HTTP/2 without TLS, when TLS terminates at the proxy.",
  "Rapid Reset: the attacker opens and cancels streams nonstop. The defense is keeping the server up to date.",
]
```
