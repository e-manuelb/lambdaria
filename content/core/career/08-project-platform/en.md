+++
title = "Project: container, Kubernetes and CI/CD"
npc = "Amara Nwosu"
hello = [
  "Server room. Mind the cables, and mind the defaults.",
  "Defaults pick your heap, your GC and your replica count. Unless you pick them yourself.",
]
after = "Every flag you set on purpose is an answer you can defend."

[techniques.ask-for-g1]
name = "Ask for G1"
desc = "Below 2 CPUs or 1,792 MB the JVM picks Serial; in a small pod, set -XX:+UseG1GC on purpose."

[techniques.hpa-owns-replicas]
name = "HPA owns replicas"
desc = "With an HPA, remove replicas from the Deployment; otherwise every kubectl apply resets the pod count."

[techniques.pin-actions-by-sha]
name = "Pin actions by SHA"
desc = "uses: points to the full commit SHA, with the version in a comment; a tag can be moved, a SHA cannot."
+++

# The JVM inside the pod

- Final image: only the JRE and the layered jar, run as a numeric UID.
- No flag: heap = 25% of the limit (247 MB in 1 GB). MaxRAMPercentage=75 gives 742 MB.
- Under 2 CPUs or 1,792 MB the JVM picks Serial: ask for G1 and fix ActiveProcessorCount.
- The kernel kills by the whole container, not the heap: a fixed -Xmx near the limit means OOMKilled.

## ideia.md

```md
# The JVM inside the pod
Multi-stage build: the final image holds only the **JRE** (Java Runtime Environment) and the layered jar.
It runs with a numeric **UID** (User ID): `USER 10001`, not root.
With no flags, the **JVM** (Java Virtual Machine) gives the heap 25% of the container limit.
Set `-XX:MaxRAMPercentage=75`, never a fixed `-Xmx`: near the limit it causes OOMKilled (Out Of Memory killed) with heap to spare.
Under 2 **CPUs** (Central Processing Units) or 1,792 MB the JVM picks Serial: ask for `-XX:+UseG1GC`.
With no CPU limit the JVM sees the whole node: set `-XX:ActiveProcessorCount=2`.
```

```notes
2 = "Moving house: the cement mixer stays behind. Dependencies go at the bottom of the truck: they change least."
3 = "`runAsNonRoot` only checks a numeric UID. With a name, Kubernetes cannot verify it."
4 = "Outside a container it would be 25% of the machine RAM."
```

```panel
kind = "table"
title = "Measured in a container, JDK (Java Development Kit) 25.0.4"
caption = "Copy and MarkSweepCompact are the names of the Serial collector."
header = ["Limit", "Flags", "CPUs", "Max heap", "Collector"]
rows = [
  ["1 GB, 0.5 CPU", "none", "1", "247 MB", "Serial"],
  ["1 GB, 0.5 CPU", "MaxRAMPercentage=75", "1", "742 MB", "Serial"],
  ["1 GB, 0.5 CPU", "75 + ActiveProcessorCount=2", "2", "742 MB", "Serial"],
  ["2 GB, 2 CPUs", "MaxRAMPercentage=75", "2", "1,536 MB", "G1"],
  ["1 GB, 0.5 CPU", "75 + ActiveProcessorCount=2 + UseG1GC", "2", "768 MB", "G1"],
]
```

## Ergonomics.java

```java
public class Ergonomics {
    // server-class: 2+ CPUs and 1792+ MB, else Serial
    static String gc(int cpus, int mb, boolean g1) {
        if (g1) return "G1 (asked for)";
        boolean server = cpus >= 2 && mb >= 1792;
        return server ? "G1" : "Serial";
    }

    static void pod(String flags, int cpus, int mb,
                    boolean g1) {
        System.out.printf("%-17s %d CPU %4d MB -> %s%n",
            flags, cpus, mb, gc(cpus, mb, g1));
    }

    public static void main(String[] args) {
        pod("(none)", 1, 1024, false);
        pod("ProcessorCount=2", 2, 1024, false);
        pod("(none), 2G pod", 2, 2048, false);
        pod("+UseG1GC", 2, 1024, true);
    }
}
```

```output
(none)            1 CPU 1024 MB -> Serial
ProcessorCount=2  2 CPU 1024 MB -> Serial
(none), 2G pod    2 CPU 2048 MB -> G1
+UseG1GC          2 CPU 1024 MB -> G1 (asked for)
```

```notes
5 = "This is the threshold the JVM uses to consider itself a server machine."
21 = "Seeing 2 CPUs is not enough: memory is still below the threshold."
```

## incidente-oom.log

{{quiz:c1-incident-1}}

# Go inside the pod {track=go}

- Final image: only the static binary, run as a numeric UID.
- GOMAXPROCS follows the CPU limit, not the request.
- No heap ceiling by default: set GOMEMLIMIT.
- The kernel kills by the whole container; GOMEMLIMIT is a soft goal.

## ideia.md

```md
# Go inside the pod
Multi-stage build: with `CGO_ENABLED=0` the binary is static, so the final image needs only the binary.
It runs with a numeric **UID** (User ID): `USER 10001`, not root.
`GOMAXPROCS`, how many threads run Go code at once, follows the CPU limit of the container (`go 1.25` or later in go.mod), rounded up; a limit below 2 still gives 2. With no limit it is the number of **CPUs** (Central Processing Units) of the node.
The **GC** (Garbage Collector) aims to run again when the heap grows `GOGC` percent (default 100) over what survived. By itself it ignores the container limit.
`GOMEMLIMIT` gives the runtime a soft ceiling: set it 5-10% under the limit. It covers only memory the Go runtime manages.
```

```notes
2 = "With `scratch`, copy the CA certificates to call HTTPS."
3 = "`runAsNonRoot` only checks a numeric UID. With a name, Kubernetes cannot verify it."
6 = "Near the ceiling the GC runs far more often."
```

```panel
kind = "table"
title = "GOMAXPROCS by default (Go 1.27, node with 8 CPUs)"
header = ["CPU limit", "GOMAXPROCS"]
rows = [
  ["none", "8"],
  ["500m", "2"],
  ["2500m", "3"],
  ["4", "4"],
]
```

## memory_limit.go

```go
package main

import (
	"fmt"
	"runtime/debug"
)

const mib = 1 << 20

// next GC goal: live heap plus GOGC percent,
// capped by the soft memory limit
func goal(live, gogc int, limit int64) int {
	next := live + live*gogc/100
	return int(min(int64(next), limit/mib))
}

func main() {
	limit := debug.SetMemoryLimit(-1) // only reads it
	fmt.Println("GOMEMLIMIT:", limit/mib, "MiB")
	for _, live := range []int{200, 410} {
		free := live + live
		fmt.Printf("live %d: no limit %d, limit %d\n",
			live, free, goal(live, 100, limit))
	}
}
```

```output
GOMEMLIMIT: 700 MiB
live 200: no limit 400, limit 400
live 410: no limit 820, limit 700
```

```notes
14 = "A simplified goal."
18 = "Negative only reads the limit."
```

## incidente-gc.log

{{quiz:c1-incident-3}}

# Liveness restarts, readiness removes

- Liveness asks "is this process broken beyond repair?": if it fails, the kubelet restarts the container. Readiness asks "should I get traffic now?": if it fails, the pod leaves the Service and keeps running.
- Liveness never looks at the database or any external system: with the DB down, every pod would restart together and come back opening connections at once.
- The startup probe gives the app time to boot before liveness starts counting.
- Putting the DB in readiness is an ADR choice: with it the client sees a refusal at the edge; without it the error goes up and the circuit breaker handles it.

## ideia.md

```md
# Three probes, three effects
**Liveness** restarts the container. **Readiness** takes the pod out of the Service. **Startup** waits for the boot.
Liveness only looks at internal state, never the database.
In Spring Boot: `/actuator/health/liveness` and `/actuator/health/readiness`, exposed over **HTTP** (Hypertext Transfer Protocol).
The database in readiness is a choice for an **ADR** (Architecture Decision Record).
```

```notes
3 = "Condo: the doorman (Service, readiness) stops visitors at a broken door; the caretaker (kubelet, liveness) fixes it. A broken elevator is no reason to break into every apartment."
4 = "Plain `/actuator/health` aggregates every indicator, the database one included."
```

```go name=ideia.go
// Three probes, three effects
package main

// Liveness restarts; readiness removes
// from the Service; startup waits for boot.
// Liveness only looks at internal state, not the DB.
// In net/http: GET
// /healthz/live just answers 200; /healthz/ready
// may ping a dependency. The probes use
// HTTP
// (Hypertext Transfer Protocol).
// DB in readiness: an ADR
// (Architecture Decision
// Record) call.
```

```notes
6 = "No dependency restarts."
9 = "Pinging the database is not liveness."
```

```panel
kind = "table"
title = "Three probes"
header = ["Probe", "Question", "If it fails", "Spring path"]
rows = [
  ["Liveness", "Is it broken beyond repair?", "Container restarts", "/actuator/health/liveness"],
  ["Readiness", "Should it get traffic now?", "Leaves the Service, keeps running", "/actuator/health/readiness"],
  ["Startup", "Has it finished booting?", "Container restarts after 24 x 5 s", "/actuator/health/liveness"],
]
```

```panel
kind = "table"
track = "go"
title = "Probe paths in Go (yours to write)"
header = ["Probe", "Path"]
rows = [
  ["Liveness", "/healthz/live"],
  ["Readiness", "/healthz/ready"],
  ["Startup", "/healthz/live"],
]
```

## Probes.java

```java
public class Probes {
    static final int PERIOD = 10, LIMIT = 3, POOL = 10;
    static final int DOWN = 40; // DB out from 0 to 40 s

    // second when liveness kills the pod, or -1
    static int killedAt(boolean looksAtDb) {
        int fails = 0;
        for (int t = PERIOD; t <= DOWN; t += PERIOD) {
            boolean ok = !looksAtDb || t >= DOWN;
            fails = ok ? 0 : fails + 1;
            if (fails == LIMIT) return t;
        }
        return -1;
    }

    public static void main(String[] args) {
        System.out.println("A: liveness checks the DB");
        int k = killedAt(true);
        for (int p = 1; p <= 3; p++)
            System.out.println("pod-" + p
                + " restarted at " + k + " s");
        System.out.println("at " + (k + 1)
            + " s: 3 pods x " + POOL + " conns = "
            + 3 * POOL + " at once");
        System.out.println("B: liveness internal,"
            + " readiness checks the DB");
        int n = killedAt(false) < 0 ? 0 : 3;
        System.out.println("restarts: " + n);
        System.out.println("out of Service "
            + PERIOD + " s to " + DOWN + " s");
    }
}
```

```output
A: liveness checks the DB
pod-1 restarted at 30 s
pod-2 restarted at 30 s
pod-3 restarted at 30 s
at 31 s: 3 pods x 10 conns = 30 at once
B: liveness internal, readiness checks the DB
restarts: 0
out of Service 10 s to 40 s
```

```notes
11 = "Period x threshold = 30 s until the restart."
24 = "These 30 connections are what knocks down the freshly promoted primary."
```

```go name=probes.go
package main

import "fmt"

const (
	period, limit, pool = 10, 3, 10
	down                = 40 // DB out from 0 to 40 s
)

// second when liveness kills the pod, or -1
func killedAt(looksAtDB bool) int {
	fails := 0
	for t := period; t <= down; t += period {
		if !looksAtDB || t >= down {
			fails = 0
		} else {
			fails++
		}
		if fails == limit {
			return t
		}
	}
	return -1
}

func main() {
	fmt.Println("A: liveness checks the DB")
	k := killedAt(true)
	for p := 1; p <= 3; p++ {
		fmt.Printf("pod-%d restarted at %d s\n", p, k)
	}
	fmt.Printf("at %d s: 3 pods x %d conns = %d at once\n",
		k+1, pool, 3*pool)
	fmt.Println("B: liveness internal," +
		" readiness checks the DB")
	restarts := 0
	if killedAt(false) >= 0 {
		restarts = 3
	}
	fmt.Println("restarts:", restarts)
	fmt.Printf("out of Service %d s to %d s\n",
		period, down)
}
```

```output
A: liveness checks the DB
pod-1 restarted at 30 s
pod-2 restarted at 30 s
pod-3 restarted at 30 s
at 31 s: 3 pods x 10 conns = 30 at once
B: liveness internal, readiness checks the DB
restarts: 0
out of Service 10 s to 40 s
```

```notes
6 = "Period x threshold = 30 s until the restart."
32 = "30 connections knock down the primary."
```

```panel
kind = "text"
title = "Simplified model"
lines = [
  "The manifest has other numbers (liveness every 10 s, readiness every 5 s). Here only the effect matters.",
]
```

## incidente-liveness.log

{{quiz:c2-incident-1}}

# Shutting down without dropping requests

- The pod leaves the endpoints at the same time shutdown starts; a 10 s preStop holds SIGTERM until traffic stops arriving.
- SIGTERM starts Spring graceful shutdown, which finishes in-flight requests with a timeout per phase: web, Kafka listeners, relay.
- terminationGracePeriodSeconds counts from the start of the preStop and must cover the preStop plus every phase, or SIGKILL lands mid-shutdown.
- An exec-form ENTRYPOINT makes the app PID 1, so it receives SIGTERM; in shell form, sh swallows the signal.
- Rolling update with maxUnavailable 0, proved with k6 running during a rollout restart: zero errors.

## ideia.md

```md
# Shutting down in order
Rolling update with `maxUnavailable: 0`: capacity never drops.
Leaving the endpoints is asynchronous: `preStop` sleeps 10 s so traffic stops first.
Then **SIGTERM** (signal terminate): Spring drains per phase, `timeout-per-shutdown-phase` 20 s (default 30).
The grace period counts from the preStop start: 60 s in the manifest (default 30). Past it, **SIGKILL** (signal kill, sinal de morte imediata).
`ENTRYPOINT ["java", ...]` in exec form makes java **PID** (Process ID) 1, so it receives the signal.
```

```notes
4 = "It is PER PHASE: add the worst cases of all phases."
```

```go name=ideia.go
// Shutting down in order
package main

// Rolling update with maxUnavailable: 0:
// capacity never drops.
// Leaving the endpoints is asynchronous: preStop sleeps
// 10 s so traffic stops first.
// Then SIGTERM (signal terminate). The app catches it
// with signal.NotifyContext and calls Server.Shutdown,
// which stops accepting and waits for the requests in
// flight, for as long as its context allows (20 s).
// Then it stops the Kafka consumer and the relay.
// The grace period counts from the preStop start: 60 s
// in the manifest (default 30). Past it, SIGKILL
// (signal kill).
// ENTRYPOINT ["/app"] in exec form makes the binary PID
// (Process ID) 1,
// so it receives the signal.
// Order: Terminating, with the endpoints leaving in
// parallel; preStop 10 s; SIGTERM; HTTP drain; Kafka;
// relay; SIGKILL only past the grace period.
```

```notes
8 = "With no handler, SIGTERM ends a Go program at once, requests in flight included."
11 = "ListenAndServe returns ErrServerClosed as soon as Shutdown starts: wait for Shutdown before leaving main."
12 = "Each step has its own deadline: add the worst cases of all of them."
```

```panel
kind = "flow"
title = "From kubectl rollout to SIGKILL"
steps = [
  "Pod marked Terminating",
  ["Leaves the endpoints", "in parallel, takes a few s"],
  ["preStop 10 s", "traffic stops arriving"],
  ["SIGTERM", "Spring stops accepting connections"],
  ["Spring phases", "web, Kafka, relay"],
  ["SIGKILL", "only past the grace period"],
]
```

## Desligamento.java

```java
public class Desligamento {
    static void run(String name, int pre, int ep,
                    int req, int tps, int other,
                    int grace) {
        int sigterm = Math.min(pre, grace);
        int drained = sigterm + Math.min(req, tps);
        int end = drained + other;
        System.out.print(name + ": ");
        if (ep > sigterm)
            System.out.println("refused between "
                + sigterm + " s and " + ep + " s");
        else if (end > grace)
            System.out.println("SIGKILL at " + grace
                + " s, shutdown needed " + end + " s");
        else
            System.out.println("SIGTERM " + sigterm
                + " s, done " + end + " s, "
                + (grace - end) + " s to spare");
    }

    public static void main(String[] args) {
        run("manifest", 10, 3, 2, 20, 3, 60);
        run("preStop 0", 0, 3, 2, 20, 3, 60);
        run("req 15, other 25", 10, 3, 15, 20, 25, 45);
    }
}
```

```output
manifest: SIGTERM 10 s, done 15 s, 45 s to spare
preStop 0: refused between 0 s and 3 s
req 15, other 25: SIGKILL at 45 s, shutdown needed 50 s
```

```notes
5 = "The grace period counts from the start, preStop included."
9 = "Illustrative value: in your cluster, measure it with k6."
```

```go name=shutdown.go
package main

import "fmt"

func run(name string,
	pre, ep, req, tps, other, grace int) {
	sigterm := min(pre, grace)
	drained := sigterm + min(req, tps)
	end := drained + other
	fmt.Print(name + ": ")
	switch {
	case ep > sigterm:
		fmt.Printf("refused between %d s and %d s\n",
			sigterm, ep)
	case end > grace:
		fmt.Printf("SIGKILL at %d s, needed %d s\n",
			grace, end)
	default:
		fmt.Printf("SIGTERM %d s, done %d s, "+
			"%d s to spare\n", sigterm, end, grace-end)
	}
}

func main() {
	run("manifest", 10, 3, 2, 20, 3, 60)
	run("preStop 0", 0, 3, 2, 20, 3, 60)
	run("req 15, other 25", 10, 3, 15, 20, 25, 45)
}
```

```output
manifest: SIGTERM 10 s, done 15 s, 45 s to spare
preStop 0: refused between 0 s and 3 s
req 15, other 25: SIGKILL at 45 s, needed 50 s
```

```notes
7 = "The grace period counts from the start, preStop included."
25 = "Illustrative values: in your cluster, measure them with k6."
```

## armadilha.dockerfile

{{quiz:c3-trap-1}}

# Who owns the number: HPA, tag and pipeline

- With an HPA, the Deployment has no replicas: the HPA owns it, scaling by the percentage of the CPU request. With no request, it does nothing.
- Memory limit equals request; CPU has a request and no limit, so the app is not throttled at boot.
- CI tests every PR; only the merge to main publishes the image, tagged sha-<commit>, never latest, so rollback is the previous tag.
- The token starts with permissions: {} and each job asks only for what it uses: only the image job has packages: write.
- Actions are pinned by full SHA, with Dependabot proposing the new one: a tag can be moved, a SHA cannot.

## ideia.md

```md
# Nothing changes unless you decide
The **HPA** (Horizontal Pod Autoscaler) owns the replicas, not the Deployment.
Utilization is a % of the CPU request: 500m at 70% means 350m.
Memory: limit = request. CPU: request, no limit.
**CI** (Continuous Integration) tests each **PR** (Pull Request); only main publishes `sha-<commit>`.
`permissions: {}` at the top; `packages: write` only in the image job.
Pin actions by full **SHA** (Secure Hash Algorithm) plus Dependabot. No `pull_request_target` with fork code.
```

```notes
5 = "With latest the rollout does not notice the new image, and rollback has nowhere to go back to."
7 = "Factory: each batch has a number, each tool has a seal. A tag is a label you can peel off; a SHA is the seal."
```

```panel
kind = "table"
title = "Job | trigger | permissions"
header = ["Job", "Triggers on", "Permissions"]
rows = [
  ["tests", "PR and main", "contents: read"],
  ["manifests", "PR and main", "contents: read"],
  ["image", "push to main only", "contents: read + packages: write"],
]
```

## armadilha.yaml

{{quiz:c4-trap-1}}

## incidente-action.log

{{quiz:c4-incident-1}}

# Deeper: what the interviewer digs

- CPU is compressible: short on it, the pod slows down (CFS throttling). Memory is not: past the limit, OOMKilled. So only memory gets a limit.
- OOMKilled with heap to spare: compare the container working set with the heap, find what grew (in Java, with NMT), then lower the heap ceiling (MaxRAMPercentage) or raise the limit.
- An operator is a controller with CRDs: operations knowledge as code. Here they run in the cluster to learn state on Kubernetes; a small company would use the managed service, and the ADR says so.
- On a PostgreSQL failover the pooled connections break and some requests fail, no pod restarts, and the outbox guarantees no event is lost.

## recursos.md

```md
# Compressible and not
CPU is compressible; memory is not. That is why memory has a limit and CPU does not.
The **CFS** (Completely Fair Scheduler) cuts CPU in short windows: a JIT runtime like the JVM suffers at boot (**JIT**, Just-In-Time compiler, and class loading) and in the GC (Garbage Collector).
The CPU request still guarantees a slice, picks the node and is the HPA base.
Exception: a multi-team cluster with a hard quota.
```

```go name=recursos.go
// Compressible and not
package main

// CPU is compressible; memory is not. That is why
// memory has a limit
// and CPU does not.
// The CFS (Completely Fair Scheduler) cuts CPU in short
// windows: with a CPU limit, a burst of goroutines and
// the GC (Garbage Collector) wait for the next window.
// The CPU request guarantees a slice and
// is the HPA base.
// Exception: a multi-team cluster
// with a hard quota.
```

```panel
kind = "table"
title = "CPU x Memory"
header = ["", "When it runs short", "In this project"]
rows = [
  ["CPU", "Slows down (throttling)", "Request, no limit"],
  ["Memory", "OOMKilled", "Limit = request"],
]
```

## incidente-throttling.log

{{quiz:c5-incident-1}}

## memoria-fora-do-heap.md

```md
# Memory outside the heap
Compare the container working set (`container_memory_working_set_bytes`) with the heap.
In Java, **NMT** (Native Memory Tracking) breaks it down: Heap, Class, Thread, Code, GC, Other.
```

```go name=memoria-fora-do-heap.go
// Memory outside the heap
package main

// Compare the container working set
// (container_memory_working_set_bytes) with the heap.
// In Go, runtime/metrics splits what the runtime holds
// under /memory/classes/: heap objects, goroutine
// stacks, GC metadata and more. A pprof heap profile
// says which code allocated what is still live.
// Memory from cgo or mmap is in neither.
```

```panel
kind = "list"
track = "java"
title = "Commands (Java)"
items = [
  "`-XX:NativeMemoryTracking=summary`",
  "`jcmd 1 VM.native_memory summary`",
  "Use a debug image: the JRE does not ship jcmd.",
]
```

```panel
kind = "list"
track = "go"
title = "Commands (Go)"
items = [
  "runtime/metrics: /memory/classes/heap/objects:bytes and .../stacks:bytes.",
  "`go tool pprof http://localhost:6060/debug/pprof/heap`",
  "Expose pprof on an internal port only.",
]
```

## incidente-failover.log

{{quiz:c5-incident-2}}
