+++
title = "Spring Cloud"
npc = "Miller Evaristo Cata-Vento"
hello = [
  "My weathervane tells where the wind blows from. But the valley got a new tower.",
  "It already knows where every mill is. Two towers only confuse the carters.",
]
after = "Keep what the tower doesn't do, and retire the rest. The wind will thank you."

[techniques.cluster-service]
name = "Service instead of Eureka"
desc = "In Kubernetes, call the Service's DNS name: kube-proxy only sends to ready pods, with no stale list in the client."

[techniques.records-do-not-refresh]
name = "A record does not reload"
desc = "@ConfigurationProperties with constructor binding, like a record, is not rebound on refresh; use a class with setters, or @Value in a @RefreshScope bean."

[techniques.boot-release-train]
name = "Train matched to Boot"
desc = "Pick the Spring Cloud release train by the Boot version (Boot 4.1: 2025.1.x from 2025.1.2 on) and import the BOM."
+++

# Who knows where the service is

- With Eureka, each client keeps the list. In Kubernetes, it just resolves the Service name and the node forwards.
- An instance that dies of OOM: 150 to 335 s with Eureka, about 2 s with a Service.
- Inside the cluster, Eureka duplicates discovery. It is only worth it with services outside the cluster or legacy in migration.

## ideia.md

```md
# Logical name × real name
- Eureka: `http://payments` is a name only Spring understands. The RestClient from a `@LoadBalanced` builder swaps the name for the **IP** (Internet Protocol) of an instance, in round robin.
- Kubernetes: `http://payments:8080` is real **DNS** (Domain Name System), with a plain RestClient.
- The list lives in each client, renewed by three caches. With a Service, it lives in no one: the rules are on the node.
Printed phone book × the switchboard's single number.
If the instance dies of **OOM** (Out Of Memory), Eureka takes minutes to forget it. The Service, about 2 s.
```

```notes
4 = "30 s heartbeat and 90 s lease. kube-proxy only uses the pods marked as ready."
```

```panel
kind = "table"
title = "Who does what"
header = ["Piece", "What it does", "In Kubernetes"]
rows = [
  ["Gateway", "entry point", "Gateway API or Ingress"],
  ["Config + Bus", "central configuration", "ConfigMap and Secret"],
  ["Eureka, Consul", "instance registry", "Service, EndpointSlice, DNS"],
  ["LoadBalancer", "picks the instance", "kube-proxy or mesh"],
]
```

## WhoStillCalls.java

```java
public class WhoStillCalls {
    // Eureka and LoadBalancer defaults (s)
    static final int HEARTBEAT = 30, LEASE = 90;
    static final int EVICTION = 60;
    static final int CACHES = 30 + 30 + 35;
    // Kubernetes default readiness probe (s)
    static final int PERIOD = 10, FAILURES = 3;
    static final int TIMEOUT = 1;
    static final int PROPAGATE = 2; // illustrative

    static void row(String scenario, int a, int b) {
        System.out.printf("  %-15s %3d to %3d s%n",
            scenario, a, b);
    }

    public static void main(String[] args) {
        System.out.println("Eureka + LoadBalancer:");
        row("clean shutdown", 0, CACHES);
        row("dies (OOM)", 2 * LEASE - HEARTBEAT,
              2 * LEASE + EVICTION + CACHES);
        System.out.println("  hung            "
            + "stays UP: heartbeat keeps going");
        System.out.println("Kubernetes Service:");
        row("dies (OOM)", 0, PROPAGATE);
        int m = TIMEOUT + (FAILURES - 1) * PERIOD;
        row("hung", m, m + PERIOD + PROPAGATE);
    }
}
```

```output
Eureka + LoadBalancer:
  clean shutdown    0 to  95 s
  dies (OOM)      150 to 335 s
  hung            stays UP: heartbeat keeps going
Kubernetes Service:
  dies (OOM)        0 to   2 s
  hung             21 to  33 s
```

```notes
5 = "Server cache (30 s), client fetch (30 s) and LoadBalancer (35 s): 95 s showing instances that already left."
19 = "The lease expires 2 × 90 s after the last heartbeat. Eviction only runs every 60 s."
```

```panel
kind = "flow"
title = "A call with Eureka"
steps = [
  "Orders calls `http://payments`",
  "The LoadBalancer looks at the cached list",
  "The DiscoveryClient holds the copy of the registry",
  "Round robin picks `payments-2`",
  "The connection goes straight to the IP, no proxy",
]
```

## incidente-deploy.log

{{quiz:c1-incident-1}}

# Alive is not healthy

- The heartbeat comes from another thread: a hung instance stays UP in Eureka. The readiness probe pulls it in 21 to 33 s.
- Until then, the client's timeout and circuit breaker limit the damage. Only the app knows what is idempotent.
- kube-proxy picks the pod per connection. With HTTP/2 and gRPC, a few long connections concentrate the load.

## incidente-travada.log

{{quiz:c2-incident-1}}

## ideia.md

```md
# What the infrastructure does, and what stays in the app
- The readiness probe hits the **HTTP** (Hypertext Transfer Protocol) server and pulls the pod in 21 to 33 s.
- Timeout, retry with judgment and circuit breaker stay in the app: only it knows what is idempotent and what plan B is.
- kube-proxy picks the pod per **connection**. The client's LoadBalancer and the mesh pick per **request**.
- With keep-alive, HTTP/2 or **gRPC** (gRPC Remote Procedure Calls), the next calls go to the same pod.
```

```notes
3 = "In Spring: `circuitBreakerFactory.create(\"payments\").run(call, error -> planB)`. The breaker states are in Scale & Observability."
```

```panel
kind = "flow"
title = "A call in Kubernetes"
steps = [
  "Orders calls `http://payments:8080`",
  "The cluster DNS resolves the Service",
  "The connection goes out to the ClusterIP",
  "kube-proxy swaps the destination for a ready pod",
  "The packet reaches `payments-2`",
]
```

## PerConnection.java

```java
import java.util.Arrays;
import java.util.Random;

public class PerConnection {
    static final int PODS = 6, CLIENTS = 3;
    static final int CALLS = 300; // per client

    static int[] perConnection(Random draw) {
        var pod = new int[PODS];
        for (int c = 0; c < CLIENTS; c++) {
            // kube-proxy decides here, once
            int chosen = draw.nextInt(PODS);
            pod[chosen] += CALLS;
        }
        return pod;
    }

    static int[] perRequest() {
        var pod = new int[PODS];
        for (int i = 0; i < CLIENTS * CALLS; i++)
            pod[i % PODS]++;
        return pod;
    }

    public static void main(String[] args) {
        System.out.println("per connection: " + Arrays
            .toString(perConnection(new Random(3))));
        System.out.println("per request:    " + Arrays
            .toString(perRequest()));
    }
}
```

```output
per connection: [300, 0, 600, 0, 0, 0]
per request:    [150, 150, 150, 150, 150, 150]
```

```notes
12 = "Each client draws a pod once, when it opens the connection. All of its 300 calls go there."
26 = "Two clients landed on the 3rd pod: 600 calls on it, 300 on the 1st and none on four. That is gRPC with an overloaded pod."
```

# Configuration that changes without a restart

- The client reads the configuration at startup. Changing it in Git changes nothing: the refresh reloads the Environment and recreates the @RefreshScope beans.
- A record with @ConfigurationProperties is not rebound, and @RefreshScope on the bean that receives it does not help.
- In Kubernetes, ConfigMap and Secret with a rollout are more predictable. Config Server is worth it with history in a shared Git.

## ideia.md

```md
# Read at startup, refresh later
- The **Config Server** (`@EnableConfigServer`) serves Git per application and profile.
- The client reads at startup: `spring.config.import=optional:configserver:...`. Without `optional:`, it does not start with the server down.
- Changing Git changes nothing. `POST /actuator/refresh` reloads the Environment, rebinds the mutable `@ConfigurationProperties` and discards the `@RefreshScope` beans.
- The **Bus** carries this to every instance over RabbitMQ or Kafka: `/actuator/busrefresh`.
- In Kubernetes, the usual way is **ConfigMap** and Secret. A new value calls for a **rollout**: the pods start again already with it, more predictable than a hot refresh. Config Server is worth it for the history in Git, shared with whatever runs outside the cluster.
Notice board: nobody rereads it alone. Someone tells one room, or sounds the loudspeaker.
```

```notes
4 = "`@RefreshScope` is a lazy proxy: the real object is thrown away and built again on the next call. The HikariDataSource is never reloaded."
```

```panel
kind = "flow"
title = "From commit to new bean"
steps = [
  "Commit in Git",
  "`POST /actuator/busrefresh`",
  "Event in RabbitMQ or Kafka",
  "Refresh on each instance",
  "Bean recreated on next use",
]
```

## RefreshScope.java

```java
import java.math.BigDecimal;
import java.util.*;
import java.util.function.Supplier;

public class RefreshScope {
    record Limit(BigDecimal max) {}
    static Map<String, String> env = new HashMap<>();

    static BigDecimal read() {
        return new BigDecimal(env.get("shop.limit"));
    }

    // @RefreshScope: keeps the recipe, not the object
    static class Scope<T> {
        final Supplier<T> recipe;
        T target;
        Scope(Supplier<T> recipe) {
            this.recipe = recipe;
        }
        T get() {
            if (target == null) target = recipe.get();
            return target;
        }
        void refresh() { target = null; }
    }

    public static void main(String[] args) {
        env.put("shop.limit", "1000");
        var singleton = new Limit(read()); // at startup
        var plain = singleton;
        var withValue = new Scope<>(() -> read());
        var withRecord = new Scope<>(() -> singleton);
        System.out.println("before: " + plain.max()
            + " / " + withValue.get()
            + " / " + withRecord.get().max());

        env.put("shop.limit", "5000");
        withValue.refresh();
        withRecord.refresh();
        System.out.println("after: " + plain.max()
            + " / " + withValue.get()
            + " / " + withRecord.get().max());
    }
}
```

```output
before: 1000 / 1000 / 1000
after: 1000 / 5000 / 1000
```

```notes
6 = "A record is immutable: `@ConfigurationProperties` binds it through the constructor, once. The refresh only rebinds classes with setters."
24 = "Discards the target, does not rebuild it right away. The next call builds it again."
31 = "The `@Value` one: rereads the Environment every time the scope builds the bean."
32 = "Recreated, but with the same singleton record built at startup. That is why it stays 1000."
```

## armadilha.java

{{quiz:c3-trap-1}}

# The entry point and the version train

- A route has an id, a uri, predicates and filters. WebFlux runs on Netty; WebMVC, on Tomcat or Jetty, with blocking filters.
- Routing, TLS and a simple limit fit in a Gateway API controller. The Gateway pays off with domain logic.
- The Spring Cloud train is chosen by Boot, via the BOM. A mismatched train blows up at startup, not at compile time.

## ideia.md

```md
# Route, flavor and train
- The route has **predicates** (is the request for this route?) and **filters** (what changes along the way). `lb://` goes through the LoadBalancer.
- **WebFlux**: Netty, reactive. **WebMVC**: Tomcat or Jetty, plain filters, pairs well with virtual threads.
- Routes live in `spring.cloud.gateway.server.webflux.routes` or `webmvc.routes`.
- Path, **TLS** (Transport Layer Security) and a simple limit: a Gateway API controller. Domain logic, like token relay in a **BFF** (Backend for Frontend): Gateway.
- The train's **BOM** (Bill of Materials) pins versions tested together. Boot 4.1 uses 2025.1.x, from 2025.1.2 on.
```

```notes
4 = "In 5.0 the old keys left even the metadata: the route is silently ignored. Fix the warnings while still on 2025.0."
5 = "Ingress NGINX maintenance ended in March 2026. A new project goes with Gateway API."
```

```panel
kind = "table"
title = "Anatomy of a route"
header = ["Piece", "Example"]
rows = [
  ["uri", "`lb://payments`"],
  ["predicates", "`Path=/api/payments/**`"],
  ["filters", "`StripPrefix=1`, `CircuitBreaker=payments`"],
]
```

## incidente-subida.log

{{quiz:c4-incident-1}}

# Deeper: what the interviewer digs into

- The lease expires 2 × 90 s after the last heartbeat. With eviction and the caches, the worst case goes past 5 minutes.
- Below 85% of the expected renewals, Eureka stops evicting: it assumes a network partition. In a zone outage, the dead ones stay on the list.
- A feature flag that the product team flips is not config: the refresh rereads everything and does not release gradually. That is what a flag service is for.

## incidente-zona.log

{{quiz:c5-incident-1}}

## flags.md

```md
# A flag in Git is not a feature flag
- `spring-cloud-config-monitor` exposes `/monitor` for the Git webhook. With the Bus, the refresh reaches the affected applications.
- It is coarse: it rereads the whole Environment, recreates every `@RefreshScope`, and each flip goes through commit and review.
- There is no gradual release, like 10% of users.
- Unleash, LaunchDarkly or OpenFeature evaluate the flag per request.
```

```panel
kind = "list"
title = "Spring Cloud Kubernetes as a bridge"
items = [
  "`spring.config.import=kubernetes:` reads ConfigMaps and Secrets through the API.",
  "`POD` mode: the client picks the pod, per request. `SERVICE` mode: hands the choice back to kube-proxy.",
  "The service account needs read permission.",
]
```

```panel
kind = "table"
title = "Gateway: WebFlux or WebMVC"
caption = "Both are maintained and read routes from properties: only the prefix changes."
header = ["", "Server WebFlux", "Server WebMVC"]
rows = [
  ["Base", "Netty, reactive; the original", "Tomcat or Jetty, servlet"],
  ["Filters", "reactive", "blocking, with virtual threads"],
  ["Rate limiting", "RequestRateLimiter with Redis", "Bucket4j"],
]
```
