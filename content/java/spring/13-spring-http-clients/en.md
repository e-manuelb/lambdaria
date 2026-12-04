+++
title = "HTTP clients in Spring"
npc = "Carter Jerônimo"
hello = [
  "I haul the harvest by cart to the neighboring farms.",
  "I learned early: I never wait at anyone's gate forever.",
  "Not even in the queue at the scale, which only has five pans.",
]
after = "Now you know how long to wait at the gate, in the talk and in the queue. Safe travels."

[techniques.pool-wait-timeout]
name = "Short wait for the pool"
desc = "Limit how long the thread waits for a free connection (Apache waits up to 3 min for one of the 5 per destination) and size the pool by throughput."

[techniques.uri-template]
name = "Variable in the URI template"
desc = "In RestClient, pass the value to uri(\"/quotes/{zip}\", zip) instead of concatenating: the client expands and encodes the variable and keeps the template, which also keeps the per-endpoint metric."

[techniques.upgrade-migrator]
name = "Migrator on upgrade"
desc = "When jumping to Boot 4, run with spring-boot-properties-migrator: a renamed property silently stops being read."
+++

# Which client, and where it comes from

- New synchronous code uses RestClient; RestTemplate works in Framework 7.0, with deprecation in 7.1 and removal in 8.0.
- WebClient only pays off in a reactive application or with streaming, and an API with many endpoints calls for an @HttpExchange interface.
- The client comes from the RestClient.Builder injected by Boot, and the variable goes in the URI template, never concatenated.

## ideia.md

```md
# Four phones, one pattern
- They all speak **HTTP** (Hypertext Transfer Protocol). The **API** (Application Programming Interface) on top is what changes.
- **RestTemplate**: the landline. It works, and the recall notice is already out.
- **RestClient**: the new cell phone. Synchronous and fluent, it is the default.
- **WebClient**: the message center. Reactive.
- **@HttpExchange**: the speed-dial list. You describe the API in an interface.
```

```notes
3 = "Deprecation in 7.1, removal in 8.0. `RestClient.builder(restTemplate)` reuses the configuration."
6 = "Boot 3: each interface became a bean by hand, with `HttpServiceProxyFactory`. In Framework 7, `@ImportHttpServices(group = \"inventory\", types = InventoryClient.class)` registers the group."
```

```panel
kind = "table"
title = "When to use"
header = ["Client", "When"]
rows = [
  ["RestTemplate", "existing code: switch to RestClient"],
  ["RestClient", "default in MVC (Model-View-Controller), with or without virtual threads"],
  ["WebClient", "WebFlux or streaming. In MVC, with `.block()`, it gains nothing"],
  ["`@HttpExchange`", "many endpoints of the same API"],
  ["Feign", "only fixes since Spring Cloud 2022.0: migrate gradually"],
]
```

## TemplatedUri.java

```java
import com.sun.net.httpserver.HttpServer;
import java.net.InetSocketAddress;
import org.springframework.web.client.RestClient;

public class TemplatedUri {
    static volatile String query;

    static void call(RestClient c, String uri,
                     Object... vars) {
        c.get().uri(uri, vars).retrieve()
            .toBodilessEntity();
        int n = query.split("&").length;
        System.out.println(query + " (" + n
            + (n == 1 ? " parameter)"
                      : " parameters)"));
    }

    public static void main(String[] a) throws Exception {
        var srv = HttpServer.create(
            new InetSocketAddress("127.0.0.1", 0), 0);
        srv.createContext("/", t -> {
            query = t.getRequestURI().getRawQuery();
            t.sendResponseHeaders(204, -1);
            t.close();
        });
        srv.start();
        var shipping = RestClient.create("http://127.0.0.1:"
            + srv.getAddress().getPort());
        String name = "Ana & Sons";

        System.out.print("template:     ");
        call(shipping, "/cities?name={n}", name);
        System.out.print("concatenated: ");
        call(shipping, "/cities?name=" + name);
        srv.stop(0);
    }
}
```

```output
template:     name=Ana%20%26%20Sons (1 parameter)
concatenated: name=Ana%20&%20Sons (2 parameters)
```

```notes
27 = "Fine in a standalone test. In a Boot app, inject `RestClient.Builder`: it brings timeouts, metrics and the `traceparent` header, linking the trace to the next service. `create()` skips that."
32 = "RestClient encodes the value: the data's `&` becomes `%26`, a single parameter. As a bonus, the metric gets the tag `uri=/cities`."
34 = "Concatenated, the data's `&` splits parameters, and a `/` would change the route. The metric tag becomes `uri=none`."
```

## incidente-trace.log

{{quiz:c1-incident-1}}

# Three waits, and the third is the pool

- Every client limits three waits: connecting, reading and getting a connection from the pool. Many people forget the third.
- Apache HttpClient 5 has a pool of 5 per destination and waits up to 3 minutes, and the read timeout changes meaning depending on the library.
- In Boot 4 the prefix is spring.http.clients.*; without the migrator, the old one makes the timeouts vanish with no error.

## ideia.md

```md
# Connect, read, wait for the pool
- **Connecting** and **reading** were taught in Networking. The third, the **connection request timeout**, is the wait in the **pool** queue for a free connection.
- **Apache HttpClient 5** has a pool of 5 connections per destination. Whoever finds none free waits up to 3 minutes, and Boot does not change that.
- The **read timeout** changes meaning: in Apache it is the silence between packets; in Spring's JDK factory, the deadline for the whole exchange.
- Boot 4 picks the library from the classpath: Apache, Jetty, Reactor Netty, JDK (Java Development Kit) and HttpURLConnection. Without properties, it sets no timeout.
- Boot 4 prefix: `spring.http.clients.*`. The old `spring.http.client.*` is no longer read.
```

```notes
3 = "The JDK's HttpClient does not limit connections: there is no queue, but nothing holds back the burst against the dependency."
5 = "Adding `httpclient5` to the project for another reason silently switches the client. To force one: `spring.http.clients.imperative.factory`."
```

```panel
kind = "table"
title = "Two libraries"
header = ["", "Read", "Pool"]
rows = [
  ["Apache HttpClient 5", "silence between packets", "5 per destination, 25 in total; wait of up to 3 min"],
  ["JDK HttpClient", "in Spring, deadline for the whole exchange", "no connection limit"],
]
```

## incidente-pool.log

{{quiz:c2-incident-1}}

## ReadTimeout.java

```java
import com.sun.net.httpserver.HttpServer;
import java.net.*;
import java.net.http.*;
import java.time.Duration;
import java.util.concurrent.*;

public class ReadTimeout {
    static URI uri;

    static void run(String name, Callable<byte[]> c) {
        long t0 = System.nanoTime();
        String r;
        try {
            r = "received " + c.call().length + " bytes";
        }
        catch (Exception e) { r = "gave up"; }
        long dt = System.nanoTime() - t0;
        System.out.println(name + ": " + r + " in "
            + Math.round(dt / 1e8) / 10.0 + " s");
    }

    public static void main(String[] a)
            throws Exception {
        // header right away, body drip by drip: 3 s
        var srv = HttpServer.create(
            new InetSocketAddress("127.0.0.1", 0), 0);
        srv.createContext("/", t -> {
            t.sendResponseHeaders(200, 10);
            try (var o = t.getResponseBody()) {
                for (int i = 0; i < 10; i++) {
                    Thread.sleep(300);
                    o.write('x');
                    o.flush();
                }
            } catch (Exception e) { }
        });
        srv.setExecutor(Executors.newCachedThreadPool());
        srv.start();
        uri = URI.create("http://127.0.0.1:"
            + srv.getAddress().getPort() + "/");
        var jdk = HttpClient.newHttpClient();
        var req = HttpRequest.newBuilder(uri).build();
        var body =
            HttpResponse.BodyHandlers.ofByteArray();

        run("silence between packets, 1 s", () -> {
            var c = (HttpURLConnection)
                uri.toURL().openConnection();
            c.setReadTimeout(1000);
            try (var in = c.getInputStream()) {
                return in.readAllBytes();
            }
        });
        run("HttpRequest.timeout, 1 s", () -> jdk.send(
            HttpRequest.newBuilder(uri)
                .timeout(Duration.ofSeconds(1)).build(),
            body).body());
        run("total deadline, 1 s", () -> {
            var f = jdk.sendAsync(req, body);
            try {
                return f.get(1, TimeUnit.SECONDS).body();
            } finally { f.cancel(true); }
        });
        System.exit(0);
    }
}
```

```output
silence between packets, 1 s: received 10 bytes in 3.1 s
HttpRequest.timeout, 1 s: received 10 bytes in 3.1 s
total deadline, 1 s: gave up in 1.0 s
```

```notes
49 = "It is what Apache calls read timeout: the silence between packets. The drip-fed body never trips it."
56 = "It only applies until the header arrives. The body comes after."
61 = "It is what Spring's JDK factory does with the read timeout: a deadline for the whole exchange."
```

# Error, retry and the ambiguous POST

- With retrieve(), 4xx becomes HttpClientErrorException, 5xx becomes HttpServerErrorException, and a network failure becomes ResourceAccessException.
- ResourceAccessException lumps together two opposite cases: refusal or connect timeout (the request never left) and read timeout (unknown result). I decide by the cause.
- A POST is only retried with the Idempotency-Key resent; @Retryable goes on the query, never on the whole payment client class.

## ideia.md

```md
# What the exception says, and what it hides
- 4xx becomes `HttpClientErrorException`, and 5xx becomes `HttpServerErrorException`. Both keep the status and the body.
- An I/O (Input/Output) failure, timeout included, becomes `ResourceAccessException`.
- It lumps two opposite cases together: **refusal or connect timeout**, the request never left; **read timeout**, the request arrived and the result is unknown.
- Decide by the **cause**, not by the outer exception.
- Framework 7's `@Retryable` retries the method when it throws an exception from `includes`. Put on the class, it applies to all its methods.
```

```notes
2 = "`onStatus` turns a status into a domain exception. A 404 for a ZIP code with no coverage is a business rule, not a failure."
```

```panel
kind = "table"
title = "Retry?"
caption = "GET, PUT and DELETE are idempotent. POST only with `Idempotency-Key`, generated once per order and resent on every attempt."
header = ["What happened", "Retry?"]
rows = [
  ["connection refused, connect timeout", "yes: the request never left, even for POST"],
  ["read timeout", "only if idempotent or with a key"],
  ["503 or 429", "yes, with backoff and `Retry-After`"],
  ["500, 502, 504", "only if idempotent"],
  ["400, 401, 403, 404, 409, 422", "no: it fails the same way"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## DoubleCharge.java

```java
import com.sun.net.httpserver.HttpServer;
import java.net.*;
import java.net.http.*;
import java.net.http.HttpRequest.BodyPublishers;
import java.net.http.HttpResponse.BodyHandlers;
import java.time.Duration;
import java.util.*;
import java.util.concurrent.*;

public class DoubleCharge {
    static int charges = 0;
    static Set<String> keys =
        ConcurrentHashMap.newKeySet();

    static void charge(URI uri, String key)
            throws Exception {
        var http = HttpClient.newHttpClient();
        for (int t = 1; t <= 2; t++) { // retries once
            var b = HttpRequest.newBuilder(uri)
                .timeout(Duration.ofSeconds(1))
                .POST(BodyPublishers.noBody());
            if (key != null)
                b.header("Idempotency-Key", key);
            try {
                http.send(b.build(),
                    BodyHandlers.discarding());
                return;
            } catch (HttpTimeoutException e) { }
        }
    }

    public static void main(String[] a)
            throws Exception {
        var srv = HttpServer.create(
            new InetSocketAddress("127.0.0.1", 0), 0);
        srv.createContext("/", t -> {
            String k = t.getRequestHeaders()
                .getFirst("Idempotency-Key");
            if (k == null || keys.add(k))
                charges++;
            try { Thread.sleep(1500); } // slow
            catch (InterruptedException e) { }
            t.sendResponseHeaders(200, -1);
            t.close();
        });
        srv.setExecutor(Executors.newCachedThreadPool());
        srv.start();
        var uri = URI.create("http://127.0.0.1:"
            + srv.getAddress().getPort() + "/charges");

        charge(uri, null);
        System.out.println("no key: charges: "
            + charges);
        charges = 0;
        charge(uri, "order-42");
        System.out.println("with key: charges: "
            + charges);

        srv.stop(0);
        try { charge(uri, null); }
        catch (ConnectException e) {
            System.out.println("server down: "
                + e.getClass().getSimpleName());
        }
        System.exit(0);
    }
}
```

```output
no key: charges: 2
with key: charges: 1
server down: ConnectException
```

```notes
28 = "The request reached the provider: only the response did not come back in time."
39 = "The key is the provider's, not the client's. If it does not support one, do not retry: reconcile by query or webhook."
```

# Deeper: what the interviewer digs into

- Virtual threads move the queue, but do not remove the wait: timeouts stay mandatory, and @ConcurrencyLimit gives a ceiling per dependency.
- A timeout protects my threads; the circuit breaker protects my latency and the dependency. The pool is sized by Little's Law.
- A timeout is proven against a real fake server, not against a mock.

## incidente-virtuais.log

{{quiz:c4-incident-1}}

## ideia.md

```md
# Timeout, breaker and pool size
- **Timeout** protects my threads. **Circuit breaker** protects my latency and the dependency.
- **Little's Law**: busy connections = calls per second × latency. 100/s × 50 ms = 5. With headroom for the p99: 20 to 30.
- The pool is also the dependency's bulkhead. Alert: pending connections above zero, sustained.
- Prove a timeout against a real fake server (WireMock, MockWebServer): it opens a socket, delays, drops and returns 503.
- Mockito and `MockRestServiceServer` never open a socket: they are for mapping request and response.
```

```notes
2 = "The breaker counts failures. Past the threshold, it opens: it does not even try to call and returns an error or fallback right away."
3 = "Little's Law and the breaker states (open, half-open) were already taught in Scale & Observability."
```

```panel
kind = "bars"
title = "Calls to shipping, from 15 s to 40 s of slowness"
unit = "calls"
items = [
  { label = "read timeout only", value = 250.0, color = "erro" },
  { label = "with breaker", value = 12.0, color = "ok" },
]
```

```panel
kind = "bars"
title = "Average checkout"
unit = "ms"
items = [
  { label = "read timeout only", value = 1000.0, color = "erro", text = "1000 ms" },
  { label = "with breaker", value = 48.0, color = "ok", text = "48 ms" },
]
```

## ShippingTimeoutTest.java

{{quiz:c4-trap-1}}
