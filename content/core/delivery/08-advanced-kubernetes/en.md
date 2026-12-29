+++
title = "Kubernetes beyond the basics"
npc = "Ms. Grua"
hello = [
  "I swap the container with the ship still docked, without stopping the quay.",
  "I only let go of the old one when the new one is firm on the hook.",
]
after = "New one firm first, old one leaves slowly. And nobody turns off the light with people on deck."

[techniques.readiness-rollout]
name = "Readiness in the rollout"
desc = "With a readiness probe, the pod only joins the Service and counts as available once the application is up, and the old one leaves only after that."

[techniques.cpu-request]
name = "HPA measures by the request"
desc = "The HPA's CPU utilization is usage divided by the request; without requests.cpu, the HPA does not act."

[techniques.prestop-sleep]
name = "preStop before SIGTERM"
desc = "A preStop sleep of a few seconds lets the pod leave the endpoints before the application stops accepting connections."
+++

# Switching versions without taking anyone down

- A rolling update lives between maxSurge (extra pods, rounds up) and maxUnavailable (fewer pods, rounds down).
- Ready means passed readiness: without it, the pod joins the Service while Spring is still starting.
- Liveness restarts and looks only at the process, never the database. Startup holds both back while the JVM boots.

## ideia.md

```md
# Switching without taking anyone down
- In a **rolling update**, the Deployment starts new pods and removes old ones within two numbers.
- **maxSurge**: how many extra pods. Rounds up.
- **maxUnavailable**: how many fewer. Rounds down.
- "Ready" means passed the **readiness**. Only a ready pod counts as available. Without a readiness probe, the container merely starting is enough.
- The **liveness** restarts the stuck one. The **startup** holds both back while the **JVM** (Java Virtual Machine) boots.
```

```notes
2 = "Kubernetes does not go back to the previous version by itself: `kubectl rollout undo` is run by you or the pipeline."
5 = "Spring Boot turns on the liveness and readiness groups by itself when it detects it runs on Kubernetes."
```

```ruby name=ideia.md
# Switching without taking anyone down
- In a **rolling update**, the Deployment starts new pods and removes old ones within two numbers.
- **maxSurge**: how many extra pods. Rounds up.
- **maxUnavailable**: how many fewer. Rounds down.
- "Ready" means passed the **readiness**. Only a ready pod counts as available. Without a readiness probe, the container merely starting is enough.
- The **liveness** restarts the stuck one. The **startup** holds both back while Rails boots.
```

```notes
2 = "Kubernetes does not go back to the previous version by itself: `kubectl rollout undo` is run by you or the pipeline."
5 = "Rails ships the `/up` health route. Point each probe at a route that answers that probe's question."
```

```panel
kind = "table"
title = "The three probes"
header = ["Probe", "Question", "If it fails", "In Spring Boot"]
rows = [
  ["startup", "Is it up yet?", "restarts, after the attempt limit", "liveness path, with more patience"],
  ["readiness", "Can it receive traffic?", "leaves the Service, no restart", "`/actuator/health/readiness`"],
  ["liveness", "Is it stuck?", "restarts the container", "`/actuator/health/liveness`, without checking the database"],
]
```

## Rollout.java

```java
public class Rollout {
    // maxSurge rounds up;
    // maxUnavailable rounds down
    static void limits(int replicas,
                       int surgePct, int unavailPct) {
        int surge = (int) Math.ceil(
            replicas * surgePct / 100.0);
        int unavail = (int) Math.floor(
            replicas * unavailPct / 100.0);
        System.out.printf(
            "%2d replicas (%d%%/%d%%): up to %2d pods,"
            + " at least %2d ready%n",
            replicas, surgePct, unavailPct,
            replicas + surge, replicas - unavail);
    }

    public static void main(String[] args) {
        limits(4, 25, 25);  // the default
        limits(10, 25, 25); // 2.5 becomes 3 and 2
        limits(3, 25, 25);  // 0.75 becomes 1 and 0
        limits(4, 50, 0);   // never below 4
    }
}
```

```output
 4 replicas (25%/25%): up to  5 pods, at least  3 ready
10 replicas (25%/25%): up to 13 pods, at least  8 ready
 3 replicas (25%/25%): up to  4 pods, at least  3 ready
 4 replicas (50%/0%): up to  6 pods, at least  4 ready
```

```notes
20 = "0.75 becomes 1 of surge and 0 unavailable: with 3 replicas, the default never drops below 3 ready."
21 = "maxUnavailable 0 costs extra pods, but never loses capacity."
```

```python name=rollout.py
import math


def limits(replicas: int,
           surge_pct: int, unavail_pct: int) -> None:
    surge = math.ceil(replicas * surge_pct / 100)
    unavail = math.floor(replicas * unavail_pct / 100)
    print(f"{replicas:2d} replicas "
          f"({surge_pct}%/{unavail_pct}%): "
          f"up to {replicas + surge:2d} pods, "
          f"at least {replicas - unavail:2d} ready")


limits(4, 25, 25)  # the default
limits(10, 25, 25)  # 2.5 becomes 3 and 2
limits(3, 25, 25)  # 0.75 becomes 1 and 0
limits(4, 50, 0)  # never below 4
```

```output
 4 replicas (25%/25%): up to  5 pods, at least  3 ready
10 replicas (25%/25%): up to 13 pods, at least  8 ready
 3 replicas (25%/25%): up to  4 pods, at least  3 ready
 4 replicas (50%/0%): up to  6 pods, at least  4 ready
```

```notes
16 = "0.75 becomes 1 of surge and 0 unavailable: with 3 replicas, the default never drops below 3 ready."
17 = "maxUnavailable 0 costs extra pods, but never loses capacity."
```

```go name=rollout.go
package main

import (
	"fmt"
	"math"
)

// maxSurge rounds up;
// maxUnavailable rounds down
func limits(replicas, surgePct, unavailPct int) {
	surge := int(math.Ceil(
		float64(replicas*surgePct) / 100))
	unavail := int(math.Floor(
		float64(replicas*unavailPct) / 100))
	fmt.Printf(
		"%2d replicas (%d%%/%d%%): up to %2d pods,"+
			" at least %2d ready\n",
		replicas, surgePct, unavailPct,
		replicas+surge, replicas-unavail)
}

func main() {
	limits(4, 25, 25)  // the default
	limits(10, 25, 25) // 2.5 becomes 3 and 2
	limits(3, 25, 25)  // 0.75 becomes 1 and 0
	limits(4, 50, 0)   // never below 4
}
```

```output
 4 replicas (25%/25%): up to  5 pods, at least  3 ready
10 replicas (25%/25%): up to 13 pods, at least  8 ready
 3 replicas (25%/25%): up to  4 pods, at least  3 ready
 4 replicas (50%/0%): up to  6 pods, at least  4 ready
```

```notes
25 = "0.75 becomes 1 of surge and 0 unavailable: with 3 replicas, the default never drops below 3 ready."
26 = "maxUnavailable 0 costs extra pods, but never loses capacity."
```

```typescript name=rollout.ts
// maxSurge rounds up;
// maxUnavailable rounds down
function limits(replicas: number,
                surgePct: number, unavailPct: number): void {
  const surge = Math.ceil(replicas * surgePct / 100);
  const unavail = Math.floor(replicas * unavailPct / 100);
  console.log(`${String(replicas).padStart(2)} replicas ` +
    `(${surgePct}%/${unavailPct}%): ` +
    `up to ${String(replicas + surge).padStart(2)} pods, ` +
    `at least ${String(replicas - unavail).padStart(2)} ` +
    "ready");
}

limits(4, 25, 25); // the default
limits(10, 25, 25); // 2.5 becomes 3 and 2
limits(3, 25, 25); // 0.75 becomes 1 and 0
limits(4, 50, 0); // never below 4
```

```output
 4 replicas (25%/25%): up to  5 pods, at least  3 ready
10 replicas (25%/25%): up to 13 pods, at least  8 ready
 3 replicas (25%/25%): up to  4 pods, at least  3 ready
 4 replicas (50%/0%): up to  6 pods, at least  4 ready
```

```notes
16 = "With 3 replicas, 0.75 rounds to 1 extra pod and to 0 unavailable: the default keeps all 3 ready."
17 = "maxUnavailable 0 pays with extra pods and never gives up capacity."
```

```kotlin name=rollout.kt
import kotlin.math.ceil
import kotlin.math.floor

// maxSurge rounds up;
// maxUnavailable rounds down
fun limits(replicas: Int, surgePct: Int, unavailPct: Int) {
    val surge = ceil(replicas * surgePct / 100.0).toInt()
    val unavail = floor(replicas * unavailPct / 100.0).toInt()
    println(("%2d replicas (%d%%/%d%%): up to %2d pods," +
        " at least %2d ready").format(
        replicas, surgePct, unavailPct,
        replicas + surge, replicas - unavail))
}

fun main() {
    limits(4, 25, 25)  // the default
    limits(10, 25, 25) // 2.5 becomes 3 and 2
    limits(3, 25, 25)  // 0.75 becomes 1 and 0
    limits(4, 50, 0)   // never below 4
}
```

```output
 4 replicas (25%/25%): up to  5 pods, at least  3 ready
10 replicas (25%/25%): up to 13 pods, at least  8 ready
 3 replicas (25%/25%): up to  4 pods, at least  3 ready
 4 replicas (50%/0%): up to  6 pods, at least  4 ready
```

```notes
18 = "0.75 becomes 1 of surge and 0 unavailable: with 3 replicas, the default never drops below 3 ready."
19 = "maxUnavailable 0 costs extra pods, but never loses capacity."
```

```ruby name=rollout.rb
# maxSurge rounds up;
# maxUnavailable rounds down
def limits(replicas, surge_pct, unavail_pct)
  surge = (replicas * surge_pct).fdiv(100).ceil
  unavail = (replicas * unavail_pct).fdiv(100).floor
  printf("%2d replicas (%d%%/%d%%): up to %2d pods, " \
         "at least %2d ready\n",
         replicas, surge_pct, unavail_pct,
         replicas + surge, replicas - unavail)
end

limits(4, 25, 25)  # the default
limits(10, 25, 25) # 2.5 becomes 3 and 2
limits(3, 25, 25)  # 0.75 becomes 1 and 0
limits(4, 50, 0)   # never below 4
```

```output
 4 replicas (25%/25%): up to  5 pods, at least  3 ready
10 replicas (25%/25%): up to 13 pods, at least  8 ready
 3 replicas (25%/25%): up to  4 pods, at least  3 ready
 4 replicas (50%/0%): up to  6 pods, at least  4 ready
```

```notes
14 = "0.75 becomes 1 of surge and 0 unavailable: with 3 replicas, the default never drops below 3 ready."
15 = "maxUnavailable 0 costs extra pods, but never loses capacity."
```

```csharp name=Rollout.cs
Limits(4, 25, 25);  // the default
Limits(10, 25, 25); // 2.5 becomes 3 and 2
Limits(3, 25, 25);  // 0.75 becomes 1 and 0
Limits(4, 50, 0);   // never below 4

// maxSurge rounds up;
// maxUnavailable rounds down
static void Limits(int replicas, int surgePct, int unavailPct)
{
    var surge = (int)Math.Ceiling(replicas * surgePct / 100.0);
    var unavail = (int)Math.Floor(replicas * unavailPct / 100.0);
    Console.WriteLine(
        $"{replicas,2} replicas ({surgePct}%/{unavailPct}%): "
        + $"up to {replicas + surge,2} pods, "
        + $"at least {replicas - unavail,2} ready");
}
```

```output
 4 replicas (25%/25%): up to  5 pods, at least  3 ready
10 replicas (25%/25%): up to 13 pods, at least  8 ready
 3 replicas (25%/25%): up to  4 pods, at least  3 ready
 4 replicas (50%/0%): up to  6 pods, at least  4 ready
```

```notes
3 = "0.75 becomes 1 of surge and 0 unavailable: with 3 replicas, the default never drops below 3 ready."
4 = "maxUnavailable 0 costs extra pods, but never loses capacity."
```

```cpp name=rollout.cpp
#include <cmath>
#include <print>

// maxSurge rounds up;
// maxUnavailable rounds down
void limits(int replicas, int surge_pct, int unavailable_pct) {
    int surge = static_cast<int>(std::ceil(replicas * surge_pct / 100.0));
    int unavailable = static_cast<int>(std::floor(replicas * unavailable_pct / 100.0));
    std::print("{:2} replicas ({}%/{}%): ", replicas, surge_pct, unavailable_pct);
    std::println("up to {:2} pods, at least {:2} ready", replicas + surge, replicas - unavailable);
}

int main() {
    limits(4, 25, 25);  // the default
    limits(10, 25, 25); // 2.5 becomes 3 and 2
    limits(3, 25, 25);  // 0.75 becomes 1 and 0
    limits(4, 50, 0);   // never below 4
}
```

```output
 4 replicas (25%/25%): up to  5 pods, at least  3 ready
10 replicas (25%/25%): up to 13 pods, at least  8 ready
 3 replicas (25%/25%): up to  4 pods, at least  3 ready
 4 replicas (50%/0%): up to  6 pods, at least  4 ready
```

```notes
16 = "0.75 becomes 1 of surge and 0 of unavailable: with 3 replicas, the default never drops below 3 ready."
17 = "maxUnavailable 0 costs extra pods, but never loses capacity."
```

## incidente-liveness.log

{{quiz:c1-incident-1}}

# Shutting down without losing a request

- On exit, the pod leaves the endpoints and receives SIGTERM at the same time. If the application closes before the proxies know, requests turn into 502s.
- Safe order: preStop sleep of about 5 s, then graceful shutdown, all inside terminationGracePeriodSeconds. What is left gets SIGKILL.
- Zero downtime also needs a compatible schema, because both versions serve together during the rollout.

## ideia.md

```md
# The right order of shutdown
- On exit, the pod leaves the Service **endpoints** and receives **SIGTERM** (Signal Terminate) at the same time. The proxies are slow to find out.
- A **preStop** with a 5 s sleep holds the SIGTERM during that gap.
- Then, with `server.shutdown=graceful`, Spring refuses new requests and finishes the ones in flight.
- It all fits inside **terminationGracePeriodSeconds** (30 s). What is left gets **SIGKILL** (signal kill).
- Both versions coexist in the rollout: the database schema must be compatible.
```

```notes
2 = "SIGTERM only reaches the JVM if the container's ENTRYPOINT is in exec form. See Containers and twelve factors."
3 = "The native `sleep` action is beta and on by default since Kubernetes 1.30, and stable in 1.34."
```

```ruby name=ideia.md
# The right order of shutdown
- On exit, the pod leaves the Service **endpoints** and receives **SIGTERM** (Signal Terminate) at the same time. The proxies are slow to find out.
- A **preStop** with a 5 s sleep holds the SIGTERM during that gap.
- Then, on SIGTERM, **Puma** stops accepting connections and finishes the requests in flight. `force_shutdown_after` caps that wait.
- It all fits inside **terminationGracePeriodSeconds** (30 s). What is left gets **SIGKILL** (signal kill).
- Both versions coexist in the rollout: the database schema must be compatible.
```

```notes
2 = "SIGTERM only reaches Puma if the container's ENTRYPOINT is in exec form. See Containers and twelve factors."
3 = "The native `sleep` action is beta and on by default since Kubernetes 1.30, and stable in 1.34."
```

```panel
kind = "flow"
title = "The timeline"
caption = "Closing the shop: flip the sign, serve whoever is already inside, turn off the light."
steps = [
  "t = 0",
  "0 to 5 s",
  "5 s",
  "30 s",
]
```

## incidente-502.log

{{quiz:c2-incident-1}}

## pedidos.yaml

```yaml
# excerpt of the Deployment: the pod
spec:
  terminationGracePeriodSeconds: 30
  containers:
    - name: orders
      lifecycle:
        preStop:
          sleep:
            seconds: 5
---
# application.yml: Spring Boot
server:
  shutdown: graceful   # default since Boot 3.4
spring:
  lifecycle:
    timeout-per-shutdown-phase: 20s
```

```notes
1 = "YAML (YAML Ain't Markup Language) is the format of Kubernetes manifests."
16 = "5 s of preStop + 20 s of shutdown fit in the pod's 30 s."
```

```python name=server.py
# pod: grace 30 s, preStop sleep 5 s
import uvicorn

uvicorn.run("orders:app", host="0.0.0.0", port=8000,
            timeout_graceful_shutdown=20)
```

```notes
4 = "On SIGTERM, Uvicorn stops accepting and finishes what is in flight."
5 = "5 + 20 s fit in the 30 s."
```

```typescript name=server.ts
// pod: grace 30 s, preStop sleep 5 s
import Fastify from "fastify";

const app = Fastify();
await app.listen({ host: "0.0.0.0", port: 8000 });

process.once("SIGTERM", () => {
  // a 20 s deadline for what is in flight
  setTimeout(() => process.exit(1), 20_000).unref();
  void app.close();
});
```

```notes
9 = "5 s of preStop plus this 20 s deadline fit in the 30 s."
10 = "app.close() stops taking new connections and waits for the requests in flight."
```

```ruby name=puma.rb
# pod: grace 30 s, preStop sleep 5 s
port 8000
workers 2
threads 5, 5
force_shutdown_after 20
worker_shutdown_timeout 22
```

```notes
5 = "On SIGTERM, Puma stops accepting and finishes what is in flight, for up to 20 s."
6 = "5 s of preStop plus 22 s of worker shutdown fit in the 30 s."
```

```csharp name=Server.cs
#:sdk Microsoft.NET.Sdk.Web
// pod: grace 30 s, preStop sleep 5 s
var builder = WebApplication.CreateBuilder(args);
builder.Services.Configure<HostOptions>(options =>
    options.ShutdownTimeout = TimeSpan.FromSeconds(20));

var app = builder.Build();
app.MapGet("/orders", () => "ok");
app.Run("http://0.0.0.0:8000");
```

```notes
5 = "5 s of preStop plus 20 s of `ShutdownTimeout` (30 s by default) fit in the 30 s."
9 = "On SIGTERM, the host stops accepting and waits for the requests in flight."
```

# Requests, limits and the CPU quota

- The scheduler picks the node by the requests; the limit only acts when usage goes past it.
- CPU above the limit becomes throttling, and latency rises. Memory above it becomes OOMKilled 137.
- In Spring, I measure under load: memory with request equal to the limit, CPU with a realistic request and a high limit or none.

## ideia.md

```md
# Request reserves, limit cuts
- The scheduler picks the node by the **requests**. The **limit** only acts when usage goes past it.
- **CPU** (Central Processing Unit) is compressible: the limit becomes a quota every 100 ms. When it runs out, the thread waits. That is **throttling**.
- **Memory** is not: past the limit, the kernel kills the process, the **OOMKilled** (OOM, Out Of Memory), exit 137.
- The JVM suffers more: the **GC** (Garbage Collector) and the **JIT** (Just-In-Time) burn the quota across several threads.
- In Spring: memory with request equal to the limit; CPU with a realistic request and a high limit or none.
```

```notes
2 = "QoS (Quality of Service): requests equal to limits give Guaranteed, the last to be evicted."
6 = "The heap comes from MaxRAMPercentage, leaving room for what lives outside it. See Containers and twelve factors."
```

```ruby name=ideia.md
# Request reserves, limit cuts
- The scheduler picks the node by the **requests**. The **limit** only acts when usage goes past it.
- **CPU** (Central Processing Unit) is compressible: the limit becomes a quota every 100 ms. When it runs out, the thread waits. That is **throttling**.
- **Memory** is not: past the limit, the kernel kills the process, the **OOMKilled** (OOM, Out Of Memory), exit 137.
- In Ruby, the threads of one process take turns on the **GVL** (Global VM Lock). Puma **workers**, one process each, spend the pod's quota together.
- In Rails: memory with request equal to the limit; CPU with a realistic request and a high limit or none.
```

```notes
2 = "QoS (Quality of Service): requests equal to limits give Guaranteed, the last to be evicted."
6 = "Since Rails 7.2, YJIT is on by default, and its compiled code takes memory too. See Containers and twelve factors."
```

```panel
kind = "table"
title = "Past the limit"
header = ["", "CPU", "Memory"]
rows = [
  ["what happens", "the thread waits for the next period", "the kernel kills the process"],
  ["how it shows up", "latency rises, no error", "restart, no JVM log"],
  ["how to find out", "throttling metrics", "`kubectl describe pod`: OOMKilled, Exit Code: 137"],
]
```

## CpuQuota.java

```java
import java.util.Locale;

public class CpuQuota {
    static final int PERIOD = 100; // ms

    // clock of a job of cpuMs on n threads
    static double clock(double cpuMs, int n,
                        double limit) {
        double quota = limit * PERIOD;
        double left = cpuMs, t = 0;
        while (true) {
            double use = Math.min(quota, left);
            left -= use;
            if (left <= 1e-9) return t + use / n;
            t += PERIOD; // quota ran out: wait
        }
    }

    static void run(String name, double cpuMs,
                    int n, double limit) {
        System.out.printf(Locale.ROOT,
            "%-18s %4.0f ms -> %4.0f ms (limit %.1f)%n",
            name, cpuMs / n, clock(cpuMs, n, limit),
            limit);
    }

    public static void main(String[] args) {
        run("request 120 ms", 120, 1, 0.5);
        run("GC 200 ms, 4 thr.", 200, 4, 1.0);
        run("startup 8 s, 1 CPU", 8000, 4, 1.0);
        run("startup 8 s, 4 CPU", 8000, 4, 4.0);
    }
}
```

```output
request 120 ms      120 ms ->  220 ms (limit 0.5)
GC 200 ms, 4 thr.    50 ms ->  125 ms (limit 1.0)
startup 8 s, 1 CPU 2000 ms -> 7925 ms (limit 1.0)
startup 8 s, 4 CPU 2000 ms -> 2000 ms (limit 4.0)
```

```notes
15 = "Quota ran out: the thread sits idle until the next period. That is what throttling is."
29 = "4 threads burn the quota of 1 CPU in 25 ms of clock time and wait for 75."
```

```python name=cpu_quota.py
PERIOD = 100  # ms


def clock(cpu_ms: float, n: int,
          limit: float) -> float:
    quota = limit * PERIOD
    left, t = cpu_ms, 0.0
    while left > quota + 1e-9:
        left -= quota
        t += PERIOD  # quota ran out: wait
    return t + left / n


for name, cpu_ms, n, limit in [
    ("request 120 ms", 120, 1, 0.5),
    ("NumPy 200 ms, 4thr", 200, 4, 1.0),
    ("import 4 s, 1 thr.", 4000, 1, 0.5),
    ("import 4 s, 1 thr.", 4000, 1, 1.0),
]:
    print(f"{name:<18} {cpu_ms / n:4.0f} ms -> "
          f"{clock(cpu_ms, n, limit):4.0f} ms (limit {limit})")
```

```output
request 120 ms      120 ms ->  220 ms (limit 0.5)
NumPy 200 ms, 4thr   50 ms ->  125 ms (limit 1.0)
import 4 s, 1 thr. 4000 ms -> 7950 ms (limit 0.5)
import 4 s, 1 thr. 4000 ms -> 4000 ms (limit 1.0)
```

```notes
10 = "The thread sits idle until the next period: throttling."
16 = "4 native threads burn the quota in 25 ms and wait 75."
17 = "One thread only throttles with a limit below 1 CPU."
```

```go name=cpu_quota.go
package main

import "fmt"

const period = 100.0 // ms

// clock of a job of cpuMs on n threads
func clock(cpuMs float64, n int, limit float64) float64 {
	quota := limit * period
	left, t := cpuMs, 0.0
	for {
		use := min(quota, left)
		left -= use
		if left <= 1e-9 {
			return t + use/float64(n)
		}
		t += period // quota ran out: wait
	}
}

func run(name string, cpuMs float64, n int, limit float64) {
	fmt.Printf("%-18s %4.0f ms -> %4.0f ms (limit %.1f)\n",
		name, cpuMs/float64(n), clock(cpuMs, n, limit),
		limit)
}

func main() {
	run("request 120 ms", 120, 1, 0.5)
	run("200 ms, 4 threads", 200, 4, 1.0)
	run("report 8 s, 1 CPU", 8000, 4, 1.0)
	run("report 8 s, 4 CPU", 8000, 4, 4.0)
}
```

```output
request 120 ms      120 ms ->  220 ms (limit 0.5)
200 ms, 4 threads    50 ms ->  125 ms (limit 1.0)
report 8 s, 1 CPU  2000 ms -> 7925 ms (limit 1.0)
report 8 s, 4 CPU  2000 ms -> 2000 ms (limit 4.0)
```

```notes
17 = "Quota ran out: the thread sits idle until the next period. That is what throttling is."
29 = "4 threads burn 1 CPU's quota in 25 ms and wait 75. Go 1.25+ lowers the default `GOMAXPROCS`, but never below 2."
```

```typescript name=cpu-quota.ts
const PERIOD = 100; // ms

// wall time of a job of cpuMs on n threads
function clock(cpuMs: number, n: number,
               limit: number): number {
  const quota = limit * PERIOD;
  let left = cpuMs;
  let t = 0;
  while (left > quota + 1e-9) {
    left -= quota;
    t += PERIOD; // quota ran out: wait
  }
  return t + left / n;
}

const jobs: [string, number, number, number][] = [
  ["request 120 ms", 120, 1, 0.5],
  ["scrypt 200 ms, 4th", 200, 4, 1.0],
  ["startup 3 s, 1 th.", 3000, 1, 0.5],
  ["startup 3 s, 1 th.", 3000, 1, 1.0],
];
for (const [name, cpuMs, n, limit] of jobs) {
  const free = (cpuMs / n).toFixed(0).padStart(4);
  const real = clock(cpuMs, n, limit).toFixed(0).padStart(4);
  console.log(`${name.padEnd(18)} ${free} ms -> ` +
    `${real} ms (limit ${limit.toFixed(1)})`);
}
```

```output
request 120 ms      120 ms ->  220 ms (limit 0.5)
scrypt 200 ms, 4th   50 ms ->  125 ms (limit 1.0)
startup 3 s, 1 th. 3000 ms -> 5950 ms (limit 0.5)
startup 3 s, 1 th. 3000 ms -> 3000 ms (limit 1.0)
```

```notes
11 = "With the quota spent, the thread waits for the next period: that wait is throttling."
18 = "4 libuv pool threads spend the quota in 25 ms and then wait 75."
19 = "Work on a single thread is only throttled when the limit is under 1 CPU."
```

```kotlin name=quota.kt
import java.util.Locale

const val PERIOD = 100 // ms

// clock of a job of cpuMs on n threads
fun clock(cpuMs: Double, n: Int, limit: Double): Double {
    val quota = limit * PERIOD
    var left = cpuMs
    var t = 0.0
    while (true) {
        val use = minOf(quota, left)
        left -= use
        if (left <= 1e-9) return t + use / n
        t += PERIOD // quota ran out: wait
    }
}

fun run(name: String, cpuMs: Int, n: Int, limit: Double) {
    val text = "%-18s %4d ms -> %4.0f ms (limit %.1f)"
    println(text.format(Locale.ROOT, name, cpuMs / n,
        clock(cpuMs.toDouble(), n, limit), limit))
}

fun main() {
    run("request 120 ms", 120, 1, 0.5)
    run("GC 200 ms, 4 thr.", 200, 4, 1.0)
    run("startup 8 s, 1 CPU", 8000, 4, 1.0)
    run("startup 8 s, 4 CPU", 8000, 4, 4.0)
}
```

```output
request 120 ms      120 ms ->  220 ms (limit 0.5)
GC 200 ms, 4 thr.    50 ms ->  125 ms (limit 1.0)
startup 8 s, 1 CPU 2000 ms -> 7925 ms (limit 1.0)
startup 8 s, 4 CPU 2000 ms -> 2000 ms (limit 4.0)
```

```notes
14 = "Quota ran out: the thread sits idle until the next period. That is what throttling is."
26 = "4 threads burn the quota of 1 CPU in 25 ms of clock time and wait for 75."
```

```ruby name=cpu_quota.rb
PERIOD = 100 # ms

# clock of a job of cpu_ms on n processes
def clock(cpu_ms, processes, limit)
  quota = limit * PERIOD
  left = cpu_ms.to_f
  waited = 0.0
  while left > quota + 1e-9
    left -= quota
    waited += PERIOD # quota ran out: wait
  end
  waited + (left / processes)
end

def run(name, cpu_ms, processes, limit)
  puts format("%<name>-18s %<free>4.0f ms -> %<real>4.0f ms " \
              "(limit %<limit>.1f)",
              name: name, free: cpu_ms.fdiv(processes),
              real: clock(cpu_ms, processes, limit), limit: limit)
end

run("request 120 ms", 120, 1, 0.5)
run("200 ms, 4 workers", 200, 4, 1.0)
run("boot 4 s, 1 thread", 4000, 1, 0.5)
run("boot 4 s, 1 thread", 4000, 1, 1.0)
```

```output
request 120 ms      120 ms ->  220 ms (limit 0.5)
200 ms, 4 workers    50 ms ->  125 ms (limit 1.0)
boot 4 s, 1 thread 4000 ms -> 7950 ms (limit 0.5)
boot 4 s, 1 thread 4000 ms -> 4000 ms (limit 1.0)
```

```notes
10 = "Quota ran out: the process sits idle until the next period. That is what throttling is."
23 = "4 workers burn the quota of 1 CPU in 25 ms of clock time and wait for 75."
```

```csharp name=CpuQuota.cs
using System.Globalization;

const int Period = 100; // ms

Run("request 120 ms", 120, 1, 0.5);
Run("GC 200 ms, 4 thr.", 200, 4, 1.0);
Run("startup 8 s, 1 CPU", 8000, 4, 1.0);
Run("startup 8 s, 4 CPU", 8000, 4, 4.0);

// clock of a job of cpuMs on n threads
static double Clock(double cpuMs, int n, double limit)
{
    var quota = limit * Period;
    double left = cpuMs, t = 0;
    while (true)
    {
        var use = Math.Min(quota, left);
        left -= use;
        if (left <= 1e-9) return t + use / n;
        t += Period; // quota ran out: wait
    }
}

static void Run(string name, double cpuMs, int n, double limit)
{
    var clock = Clock(cpuMs, n, limit);
    Console.WriteLine(string.Create(CultureInfo.InvariantCulture,
        $"{name,-18} {cpuMs / n,4:F0} ms -> {clock,4:F0} ms "
        + $"(limit {limit:F1})"));
}
```

```output
request 120 ms      120 ms ->  220 ms (limit 0.5)
GC 200 ms, 4 thr.    50 ms ->  125 ms (limit 1.0)
startup 8 s, 1 CPU 2000 ms -> 7925 ms (limit 1.0)
startup 8 s, 4 CPU 2000 ms -> 2000 ms (limit 4.0)
```

```notes
6 = "4 threads burn the quota of 1 CPU in 25 ms of clock time and wait for 75."
20 = "Quota ran out: the thread sits idle until the next period. That is what throttling is."
```

```cpp name=cpu_quota.cpp
#include <algorithm>
#include <print>
#include <string_view>

constexpr double period = 100; // ms

// wall-clock time of a job of cpu_ms on n threads
double wall_time(double cpu_ms, int n, double limit) {
    double quota = limit * period;
    double left = cpu_ms;
    double t = 0;
    while (true) {
        double used = std::min(quota, left);
        left -= used;
        if (left <= 1e-9) {
            return t + used / n;
        }
        t += period; // quota spent: wait
    }
}

void scenario(std::string_view name, double cpu_ms, int n, double limit) {
    std::println("{:<18} {:4.0f} ms -> {:4.0f} ms (limit {:.1f})", name, cpu_ms / n,
                 wall_time(cpu_ms, n, limit), limit);
}

int main() {
    scenario("request 120 ms", 120, 1, 0.5);
    scenario("GC 200 ms, 4 thr.", 200, 4, 1.0);
    scenario("startup 8 s, 1 CPU", 8000, 4, 1.0);
    scenario("startup 8 s, 4 CPU", 8000, 4, 4.0);
}
```

```output
request 120 ms      120 ms ->  220 ms (limit 0.5)
GC 200 ms, 4 thr.    50 ms ->  125 ms (limit 1.0)
startup 8 s, 1 CPU 2000 ms -> 7925 ms (limit 1.0)
startup 8 s, 4 CPU 2000 ms -> 2000 ms (limit 4.0)
```

```notes
18 = "Quota spent: the thread stays stopped until the next period. That is throttling."
29 = "4 threads spend the 1-CPU quota in 25 ms of wall time and wait 75."
```

## incidente-crashloop.log

{{quiz:c3-incident-1}}

# The HPA is a rule of three

- replicas = ceil(current × metric / target), without acting if the ratio is within 10% of 1.
- CPU is measured against the request, not the limit. Without a request, the HPA does not act on CPU.
- Pods not yet ready count as 0% on the way up, and scaling down waits for a 5-minute window.

## ideia.md

```md
# The HPA is a rule of three
- The **HPA** (Horizontal Pod Autoscaler) looks at the metric every 15 s.
- **replicas = ceil(current × metric / target)**. Within 10% of 1, it does nothing.
- CPU is measured against the **request**, not the limit. Without a request, the HPA does not act on CPU.
- On the way up, a pod not yet ready counts as 0%: it does not scale twice for the same load.
- On the way down, it waits 5 min and uses the highest recommendation. All between `minReplicas` and `maxReplicas`.
```

```notes
4 = "When the HPA \"does not scale\", look at the request, `kubectl describe hpa` and maxReplicas before touching the target."
```

```panel
kind = "flow"
title = "The math of one case"
caption = "Supermarket checkout: the register that just opened has not served anyone yet."
steps = [
  "usage",
  "ratio",
  "replicas",
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## HpaCalc.java

```java
import java.util.Locale;

public class HpaCalc {
    static final double TOLERANCE = 0.1;

    // usage and request: millicores per pod
    static void calculate(int ready, int starting,
                          int usage, int request) {
        int target = 70, max = 10;
        int current = ready + starting;
        double util = 100.0 * usage / request;
        double ratio = util / target;
        if (ratio > 1 && starting > 0)
            ratio = util * ready / current / target;
        int n = Math.abs(ratio - 1) <= TOLERANCE
            ? current : (int) Math.ceil(current * ratio);
        System.out.printf(Locale.ROOT,
            "%d+%d pods at %3.0f%%: wants %2d, gets %2d%n",
            ready, starting, util, n,
            Math.min(n, max));
    }

    public static void main(String[] args) {
        calculate(3, 0, 700, 500);
        calculate(4, 0, 370, 250);
        calculate(3, 3, 700, 500);
        calculate(5, 0, 1500, 500);
    }
}
```

```output
3+0 pods at 140%: wants  6, gets  6
4+0 pods at 148%: wants  9, gets  9
3+3 pods at 140%: wants  6, gets  6
5+0 pods at 300%: wants 22, gets 10
```

```notes
13 = "The new pods do not receive traffic yet: counting them as 0% avoids scaling twice."
15 = "Without the 10%, metric noise would make pods go up and down all the time."
```

```python name=hpa_calc.py
import math

TOLERANCE = 0.1


# usage and request: millicores per pod
def calculate(ready: int, starting: int,
              usage: int, request: int) -> None:
    target, maximum = 70, 10
    current = ready + starting
    util = 100 * usage / request
    ratio = util / target
    if ratio > 1 and starting > 0:
        ratio = util * ready / current / target
    if abs(ratio - 1) <= TOLERANCE:
        n = current
    else:
        n = math.ceil(current * ratio)
    print(f"{ready}+{starting} pods at {util:3.0f}%: "
          f"wants {n:2d}, gets {min(n, maximum):2d}")


calculate(3, 0, 700, 500)
calculate(4, 0, 370, 250)
calculate(3, 3, 700, 500)
calculate(5, 0, 1500, 500)
```

```output
3+0 pods at 140%: wants  6, gets  6
4+0 pods at 148%: wants  9, gets  9
3+3 pods at 140%: wants  6, gets  6
5+0 pods at 300%: wants 22, gets 10
```

```notes
13 = "The new pods do not receive traffic yet: counting them as 0% avoids scaling twice."
15 = "Without the 10%, metric noise would make pods go up and down all the time."
```

```go name=hpa_calc.go
package main

import (
	"fmt"
	"math"
)

const tolerance = 0.1

// usage and request: millicores per pod
func calculate(ready, starting, usage, request int) {
	const target, maxPods = 70, 10
	current := ready + starting
	util := 100 * float64(usage) / float64(request)
	ratio := util / target
	if ratio > 1 && starting > 0 {
		ratio = util * float64(ready) / float64(current) / target
	}
	n := current
	if math.Abs(ratio-1) > tolerance {
		n = int(math.Ceil(float64(current) * ratio))
	}
	fmt.Printf("%d+%d pods at %3.0f%%: wants %2d, gets %2d\n",
		ready, starting, util, n, min(n, maxPods))
}

func main() {
	calculate(3, 0, 700, 500)
	calculate(4, 0, 370, 250)
	calculate(3, 3, 700, 500)
	calculate(5, 0, 1500, 500)
}
```

```output
3+0 pods at 140%: wants  6, gets  6
4+0 pods at 148%: wants  9, gets  9
3+3 pods at 140%: wants  6, gets  6
5+0 pods at 300%: wants 22, gets 10
```

```notes
16 = "The new pods do not receive traffic yet: counting them as 0% avoids scaling twice."
20 = "Without the 10%, metric noise would make pods go up and down all the time."
```

```typescript name=hpa-calc.ts
const TOLERANCE = 0.1;

// usage and request: millicores per pod
function calculate(ready: number, starting: number,
                   usage: number, request: number): void {
  const target = 70;
  const max = 10;
  const current = ready + starting;
  const util = 100 * usage / request;
  let ratio = util / target;
  if (ratio > 1 && starting > 0) {
    ratio = util * ready / current / target;
  }
  const n = Math.abs(ratio - 1) <= TOLERANCE
    ? current : Math.ceil(current * ratio);
  console.log(`${ready}+${starting} pods at ` +
    `${util.toFixed(0).padStart(3)}%: ` +
    `wants ${String(n).padStart(2)}, ` +
    `gets ${String(Math.min(n, max)).padStart(2)}`);
}

calculate(3, 0, 700, 500);
calculate(4, 0, 370, 250);
calculate(3, 3, 700, 500);
calculate(5, 0, 1500, 500);
```

```output
3+0 pods at 140%: wants  6, gets  6
4+0 pods at 148%: wants  9, gets  9
3+3 pods at 140%: wants  6, gets  6
5+0 pods at 300%: wants 22, gets 10
```

```notes
12 = "Pods still starting get no traffic, so they count as 0% and the HPA does not scale twice."
14 = "The 10% tolerance keeps metric noise from adding and removing pods all the time."
```

```kotlin name=hpa.kt
import java.util.Locale
import kotlin.math.abs
import kotlin.math.ceil

const val TOLERANCE = 0.1
const val TARGET = 70
const val MAX_PODS = 10

// usage and request: millicores per pod
fun calculate(ready: Int, starting: Int, usage: Int, request: Int) {
    val current = ready + starting
    val util = 100.0 * usage / request
    var ratio = util / TARGET
    if (ratio > 1 && starting > 0)
        ratio = util * ready / current / TARGET
    val n = if (abs(ratio - 1) <= TOLERANCE) current
            else ceil(current * ratio).toInt()
    println("%d+%d pods at %3.0f%%: wants %2d, gets %2d".format(
        Locale.ROOT, ready, starting, util, n, minOf(n, MAX_PODS)))
}

fun main() {
    calculate(3, 0, 700, 500)
    calculate(4, 0, 370, 250)
    calculate(3, 3, 700, 500)
    calculate(5, 0, 1500, 500)
}
```

```output
3+0 pods at 140%: wants  6, gets  6
4+0 pods at 148%: wants  9, gets  9
3+3 pods at 140%: wants  6, gets  6
5+0 pods at 300%: wants 22, gets 10
```

```notes
15 = "The new pods do not receive traffic yet: counting them as 0% avoids scaling twice."
16 = "Without the 10%, metric noise would make pods go up and down all the time."
```

```ruby name=hpa_calc.rb
TOLERANCE = 0.1
TARGET = 70
MAX_PODS = 10

# usage and request: millicores per pod
def calculate(ready, starting, usage, request)
  current = ready + starting
  util = 100.0 * usage / request
  ratio = util / TARGET
  ratio = util * ready / current / TARGET if ratio > 1 && starting.positive?
  wanted = (ratio - 1).abs <= TOLERANCE ? current : (current * ratio).ceil
  puts format("%<ready>d+%<starting>d pods at %<util>3.0f%%: " \
              "wants %<wanted>2d, gets %<got>2d",
              ready: ready, starting: starting, util: util,
              wanted: wanted, got: [wanted, MAX_PODS].min)
end

calculate(3, 0, 700, 500)
calculate(4, 0, 370, 250)
calculate(3, 3, 700, 500)
calculate(5, 0, 1500, 500)
```

```output
3+0 pods at 140%: wants  6, gets  6
4+0 pods at 148%: wants  9, gets  9
3+3 pods at 140%: wants  6, gets  6
5+0 pods at 300%: wants 22, gets 10
```

```notes
10 = "The new pods do not receive traffic yet: counting them as 0% avoids scaling twice."
11 = "Without the 10%, metric noise would make pods go up and down all the time."
```

```csharp name=HpaCalc.cs
const double Tolerance = 0.1;

Calculate(3, 0, 700, 500);
Calculate(4, 0, 370, 250);
Calculate(3, 3, 700, 500);
Calculate(5, 0, 1500, 500);

// usage and request: millicores per pod
static void Calculate(int ready, int starting,
                      int usage, int request)
{
    const int Target = 70, Max = 10;
    var current = ready + starting;
    var util = 100.0 * usage / request;
    var ratio = util / Target;
    if (ratio > 1 && starting > 0)
        ratio = util * ready / current / Target;
    var wanted = Math.Abs(ratio - 1) <= Tolerance
        ? current : (int)Math.Ceiling(current * ratio);
    Console.WriteLine(
        $"{ready}+{starting} pods at {Math.Round(util),3}%: "
        + $"wants {wanted,2}, gets {Math.Min(wanted, Max),2}");
}
```

```output
3+0 pods at 140%: wants  6, gets  6
4+0 pods at 148%: wants  9, gets  9
3+3 pods at 140%: wants  6, gets  6
5+0 pods at 300%: wants 22, gets 10
```

```notes
17 = "The new pods do not receive traffic yet: counting them as 0% avoids scaling twice."
18 = "Without the 10%, metric noise would make pods go up and down all the time."
```

```cpp name=hpa_calc.cpp
#include <algorithm>
#include <cmath>
#include <print>

constexpr double tolerance = 0.1;

// usage and request: millicores per pod
void calculate(int ready, int starting, int usage, int request) {
    int target = 70;
    int max_pods = 10;
    int current = ready + starting;
    double utilization = 100.0 * usage / request;
    double ratio = utilization / target;
    if (ratio > 1 && starting > 0) {
        ratio = utilization * ready / current / target;
    }
    int wanted = current;
    if (std::abs(ratio - 1) > tolerance) {
        wanted = static_cast<int>(std::ceil(current * ratio));
    }
    std::print("{}+{} pods at {:3.0f}%: ", ready, starting, utilization);
    std::println("wants {:2}, gets {:2}", wanted, std::min(wanted, max_pods));
}

int main() {
    calculate(3, 0, 700, 500);
    calculate(4, 0, 370, 250);
    calculate(3, 3, 700, 500);
    calculate(5, 0, 1500, 500);
}
```

```output
3+0 pods at 140%: wants  6, gets  6
4+0 pods at 148%: wants  9, gets  9
3+3 pods at 140%: wants  6, gets  6
5+0 pods at 300%: wants 22, gets 10
```

```notes
15 = "The new pods get no traffic yet: counting them as 0% avoids scaling twice."
18 = "Without the 10%, metric noise would make pods go up and down all the time."
```

# Going deeper: what the interviewer digs into

- The PDB only applies to voluntary eviction through the Eviction API. With minAvailable equal to the replicas, a node upgrade gets stuck.
- An environment variable is read once; a new file does not change Hikari's pool. Safe rotation: two credentials and a rolling restart.
- A service stuck on I/O scales on a per-pod metric or on lag with KEDA, never on latency.

## incidente-drain.log

{{quiz:c5-incident-1}}

## config-viva.md

```md
# Configuration and secret in the pod
- **Environment variable**: read once, when the container starts. Only a restart changes it.
- **Mounted volume**: updates after a while, except with `subPath`.
- Spring Boot reads the folder with `spring.config.import=configtree:/etc/config/`.
- A new file does not change the JVM: the DataSource and Hikari's pool were born with the old password.
- Safe rotation: two valid credentials, a rolling restart, and only then revoke the old one.
- A Secret is just base64: external vault or encryption at rest.
```

```notes
6 = "An annotation with the Secret's checksum on the pod changes the template, and a changed template triggers the rollout."
```

```ruby name=config-viva.md
# Configuration and secret in the pod
- **Environment variable**: read once, when the container starts. Only a restart changes it.
- **Mounted volume**: updates after a while, except with `subPath`.
- Rails can read a mounted file from `config/database.yml`, with ERB, while it boots.
- A new file does not change the running app: the Active Record pool was born with the old password.
- Safe rotation: two valid credentials, a rolling restart, and only then revoke the old one.
- A Secret is just base64: external vault or encryption at rest.
```

```notes
6 = "An annotation with the Secret's checksum on the pod changes the template, and a changed template triggers the rollout."
```

```panel
kind = "list"
title = "The HPA beyond CPU"
items = [
  "**Pods** metric: one per pod, like requests per second, with an AverageValue target. It arrives through the custom metrics API, via an adapter like the Prometheus Adapter.",
  "**External** metric: something from outside, like a queue's lag, usually via KEDA.",
  "Latency is a bad target: more pods do not reduce it proportionally, and if the bottleneck is the database, the HPA scales for nothing.",
]
```
