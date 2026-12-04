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

```panel
kind = "list"
title = "Affinity and retry"
items = [
  "**Sticky session**: a cookie names the instance. It serves sessions kept in memory, costs balance and loses the session if the instance dies.",
  "Retry across several layers multiplies: client, Nginx and service with 3 attempts each become up to 27 calls, right when the system is weak.",
  "Exponential wait with random variation (**backoff with jitter**) keeps the attempts from all arriving together.",
]
```
