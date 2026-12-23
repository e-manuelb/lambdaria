+++
title = "Containers and twelve factors"
npc = "Master Amarra"
hello = [
  "Each container has its own door and its own seal, but the ship is one.",
  "Stack it right: the heavy and still at the bottom, what changes on top.",
]
after = "Nothing is kept inside the container. What matters comes from outside."

[techniques.layer-order]
name = "What changes least goes at the bottom"
desc = "In the Dockerfile, pom and dependencies before the code, so changing a class doesn't download the dependencies again."

[techniques.entrypoint-exec]
name = "ENTRYPOINT in exec form"
desc = "With [\"java\", ...] the JVM is PID 1 and receives the SIGTERM; in shell form, sh doesn't pass the signal on."

[techniques.config-in-environment]
name = "Config and secrets from outside"
desc = "URL and password arrive through a variable at runtime, never through ENV in the Dockerfile."
+++

# A process with fences

- A container is a Linux process that shares the host's kernel, not a virtual machine.
- Namespaces isolate what it sees; cgroups limit how much it uses. Go over the memory limit and the kernel kills it.
- The image is read-only and shared; each container has its own writable layer, which disappears with it.

## ideia.md

```md
# A process with fences
A container is an **ordinary process** that shares the host's kernel.
- **Namespaces** isolate: it sees only its own processes, network, files and hostname. The app is **PID** (Process Identifier) 1 in its own tree.
- **cgroups** limit: memory and **CPU** (Central Processing Unit).
At the memory limit, the kernel reclaims the file cache and, with nothing left, kills the process: **OOMKilled** (**OOM**, Out Of Memory).
The image is read-only. Each container gets its own writable layer, which disappears with it.
```

```notes
3 = "The names: PID, network, mount, hostname and user. A Kubernetes pod is containers sharing the network one, hence the same IP."
```

```panel
kind = "table"
title = "Virtual machine × container"
header = ["", "Virtual machine", "Container"]
rows = [
  ["Isolates", "a whole system, with its own kernel", "a process, with its own view"],
  ["Starts in", "seconds to minutes", "milliseconds to seconds, like a process"],
  ["Security boundary", "strong: hypervisor", "thinner: shared kernel"],
  ["Memory limit", "the machine sees only what it was given", "cgroup: go over and the kernel kills"],
]
```

## cgroup.sh

```bash
# Transcript: needs Docker, which the CI sandbox does not have
docker run --rm -m 1g --cpus=2 eclipse-temurin:21-jre \
  sh -c 'cat /sys/fs/cgroup/memory.max;
  cat /sys/fs/cgroup/cpu.max;
  echo Shell PID: $$'
```

```output
1073741824
200000 100000
Shell PID: 1
```

```notes
4 = "200 ms of CPU every 100 ms: 2 CPUs. It's the quota the JVM will read in ch. 3."
5 = "PID namespace: the container's first process is 1. Keep that in mind for ch. 4."
```

```panel
kind = "text"
lines = [
  "`-m 1g` and `--cpus=2` become kernel files: 1 GiB in `memory.max`.",
]
```

# Layers and build cache

- Each instruction becomes a layer; the first one that changes invalidates all the ones above it.
- That's why pom.xml and dependencies go before the code, and Spring Boot's layered jar pushes ~12 kB instead of 21 MB.
- Multi-stage ships only the JRE; whatever goes into a layer, ENV and ARG included, stays in the image history.

## ideia.md

```md
# What changes least goes at the bottom
Each instruction becomes a **layer**, shared on disk, in the registry and on the network. The cache works as a chain.
Order: `pom.xml` and dependencies, then `src`.
Spring Boot splits the jar into `dependencies`, `spring-boot-loader`, `snapshot-dependencies` and `application` (`java -Djarmode=tools -jar app.jar extract --layers`).
**Multi-stage:** compile with Maven and a JDK (Java Development Kit) in one stage and ship only the **JRE** (Java Runtime Environment).
Whoever pulls the image reads the metadata too: `ENV` and `ARG` show up in `docker history`. A secret goes in only when the container runs.
```

```notes
4 = "The old -Djarmode=layertools is deprecated."
```

```panel
kind = "bars"
title = "What goes in the push after changing one class"
caption = "Measured with docker history, Spring Boot 3.5 with starter-web. In a service with JPA and Kafka the dependencies layer grows; the application one stays small."
unit = "kB"
items = [
  { label = "Fat jar", value = 20980.0, color = "erro", text = "20.98 MB" },
  { label = "Application layer", value = 12.3, color = "ok", text = "12.3 kB" },
]
```

## Layers.java

```java
import java.util.*;

public class Layers {
    // Dockerfile instruction and what it reads
    record Step(String text, String reads) {}

    static void build(String name, List<Step> dockerfile,
            String changed) {
        int rebuilt = 0;
        var sb = new StringBuilder();
        boolean cache = true;
        for (Step s : dockerfile) {
            // lost the cache: the ones above redo
            cache = cache && !s.reads().contains(changed);
            if (!cache) rebuilt++;
            sb.append(cache ? "  CACHE " : "  REDO  ")
              .append(s.text()).append('\n');
        }
        System.out.println(name + ", changed " + changed
            + ": " + rebuilt + " of " + dockerfile.size());
        System.out.print(sb);
    }

    public static void main(String[] a) {
        var allTogether = List.of(
            new Step("FROM maven:3.9", "base"),
            new Step("COPY . .", "pom src"),
            new Step("RUN mvn package", ""));
        var layers = List.of(
            new Step("FROM temurin:21-jre", "base"),
            new Step("COPY dependencies/", "pom"),
            new Step("COPY spring-boot-loader/", ""),
            new Step("COPY snapshot-deps/", ""),
            new Step("COPY application/", "src"));
        build("COPY . . first", allTogether, "src");
        build("Boot layers", layers, "src");
        build("Boot layers", layers, "pom");
    }
}
```

```output
COPY . . first, changed src: 2 of 3
  CACHE FROM maven:3.9
  REDO  COPY . .
  REDO  RUN mvn package
Boot layers, changed src: 1 of 5
  CACHE FROM temurin:21-jre
  CACHE COPY dependencies/
  CACHE COPY spring-boot-loader/
  CACHE COPY snapshot-deps/
  REDO  COPY application/
Boot layers, changed pom: 4 of 5
  CACHE FROM temurin:21-jre
  REDO  COPY dependencies/
  REDO  COPY spring-boot-loader/
  REDO  COPY snapshot-deps/
  REDO  COPY application/
```

```notes
14 = "Lose the cache once and you lose it for everything above, even layers with identical content."
28 = "RUN doesn't look at files: only at the command text and the layer below."
```

## Dockerfile

{{quiz:c2-trap-1}}

# The JVM inside the limit

- Since JDK 10 the JVM reads the cgroup limit, and the default maximum heap is 25% of it.
- Metaspace, stacks, code cache and direct buffers live outside the heap and count against the same limit: I start at 50 to 75% and leave headroom.
- OutOfMemoryError is the JVM giving up; OOMKilled, exit 137, is the kernel with SIGKILL, with no line in the log.
- Below ~1.8 GB or 2 CPUs the JVM picks the Serial GC (up to JDK 26): I check with -Xlog:gc.

## ideia.md

```md
# Ask how much fits in the room
The **JVM** (Java Virtual Machine) picks heap and **GC** (Garbage Collector) threads from what it sees.
Before JDK 10 it saw the host: a 1 GiB container on a 64 GiB host got a 16 GiB heap.
Today the default is **25% of the limit** (`MaxRAMPercentage`).
What lives **outside the heap** counts against the limit too.
The default wastes; 90% blows up at the peak.
```

```notes
2 = "Below 2 CPUs or ~1.8 GB it uses the Serial GC: one thread, everything stopped. G1 is requested with -XX:+UseG1GC."
4 = "In a very small container MinRAMPercentage, 50%, applies: 256 MiB gives a 126 MiB heap."
5 = "Measure with -XX:NativeMemoryTracking=summary and jcmd <pid> VM.native_memory."
```

```panel
kind = "table"
title = "Measured on Temurin 21, docker run -m 1g --cpus=2"
caption = "Pass the option without touching the ENTRYPOINT: env JAVA_TOOL_OPTIONS=-XX:MaxRAMPercentage=75 in the Deployment."
header = ["What", "Result"]
rows = [
  ["CPUs seen", "2"],
  ["Memory seen", "1024 MiB"],
  ["Maximum heap, default", "247 MiB (25% → 256 MiB)"],
  ["With MaxRAMPercentage=75", "768 MiB"],
]
```

## Fits.java

```java
public class Fits {
    static final int LIMIT = 1024; // MiB
    static final int OUTSIDE = 200; // outside the heap

    static String verdict(int sum) {
        int diff = LIMIT - sum;
        if (diff < 0)
            return "over the limit: OOMKilled";
        if (diff > 256) return "fits, but " + diff
            + " MiB paid for and unused";
        return "fits, " + diff + " MiB to spare";
    }

    public static void main(String[] args) {
        for (int pct : new int[] {25, 75, 90}) {
            int heap = LIMIT * pct / 100;
            int sum = heap + OUTSIDE;
            System.out.println(pct + "%: heap " + heap
                + " + outside " + OUTSIDE + " = " + sum);
            System.out.println("    " + verdict(sum));
        }
    }
}
```

```output
25%: heap 256 + outside 200 = 456
    fits, but 568 MiB paid for and unused
75%: heap 768 + outside 200 = 968
    fits, 56 MiB to spare
90%: heap 921 + outside 200 = 1121
    over the limit: OOMKilled
```

```notes
8 = "It only shows up at the peak, when the heap grows to its maximum."
17 = "The GC only cleans the heap; it doesn't know the rest counts against the same limit."
```

## incidente-oom.log

{{quiz:c3-incident-1}}

# Disposable and stateless

- Twelve-factor is an app in many copies, switched on and off at any time. In Java, III, VI, IX and XI are the ones that break.
- Config and secrets come from the environment, sessions go to a backing service, logs go out on stdout.
- ENTRYPOINT in exec form makes the JVM PID 1 so it receives the SIGTERM; in shell form, sh swallows the signal.
- The Deployment keeps N disposable pods; the Service gives the ready ones a stable name.

## ideia.md

```md
# A rental car, not a personal car
Heroku, 2011: many copies, no pet machines.
- **III** config in the environment. **VI** stateless.
- **XI** logs are a stream on stdout.
- **IX** disposable: starts fast and, on **SIGTERM** (Signal Terminate), finishes what is in flight.
- The SIGTERM goes to PID 1. With `ENTRYPOINT` in shell form (no brackets), PID 1 is `/bin/sh`, which doesn't pass the signal on.
In Kubernetes, the **Deployment** keeps N pods and the **Service** gives a stable name (`http://orders:8080`), only to ready pods.
```

```notes
5 = "server.shutdown=graceful is the default since Boot 3.4; spring.lifecycle.timeout-per-shutdown-phase sets the deadline."
```

```panel
kind = "table"
title = "The four that break most"
caption = "The other eight are on the page; V belongs to the CI/CD master."
header = ["Factor", "Breaks like this", "In Spring Boot"]
rows = [
  ["III", "application-prod.properties in the jar", "`SPRING_DATASOURCE_URL` or `${DB_URL}`"],
  ["VI", "cart in the HttpSession", "Spring Session with Redis"],
  ["IX", "a deploy drops requests", "graceful + exec ENTRYPOINT"],
  ["XI", "/var/log/app.log", "`logging.structured.format.console=ecs`: **JSON** (JavaScript Object Notation) on stdout, Boot 3.4+"],
]
```

## Dockerfile

{{quiz:c4-trap-1}}

## incidente-email.log

{{quiz:c4-incident-1}}

# Going deeper: what the interviewer digs into

- A CPU request becomes a weight; a limit becomes a quota. Since JDK 19 the JVM reads only the quota: with no limit, it sees all the node's cores.
- Hardened image: numeric user, distroless, read-only root with a writable /tmp, no capabilities.
- With no shell, I plan the debugging up front: internal Actuator, continuous JFR and kubectl debug.
- To start faster, from cheap to costly: CDS, AOT cache, CRaC and native image.

## incidente-cpu.log

{{quiz:c5-incident-1}}

## endurecer.md

```md
# Hard image, planned debugging
- Numeric `USER` or distroless `nonroot` (`runAsNonRoot` only checks a number).
- **Distroless:** no shell or package manager, which removes most **CVE** (Common Vulnerabilities and Exposures) alerts.
- `readOnlyRootFilesystem` + `emptyDir` on `/tmp`. `drop ALL` capabilities. `RUN --mount=type=secret`.
- No shell: Actuator threaddump/heapdump on an internal management port, continuous **JFR** (Java Flight Recorder), `kubectl debug --target` with a JDK image and `jcmd`.
```

```panel
kind = "table"
title = "Starting faster"
header = ["Option", "Cost"]
rows = [
  ["**CDS** (Class Data Sharing), training with `-Dspring.context.exit=onRefresh`", "one build step"],
  ["**AOT** (Ahead-Of-Time) cache: JEP 483 in JDK 24, `-XX:AOTCacheOutput` in 25", "same JVM and classpath in production"],
  ["**CRaC** (Coordinated Restore at Checkpoint)", "JDK with CRaC on Linux; environment secrets go into the snapshot"],
  ["GraalVM native image", "reflection with hints, long build"],
]
```

```panel
kind = "list"
title = "arm64 nodes"
items = [
  "Multi-architecture image: an index with one variant per platform, under the same tag. Each node pulls its own.",
  "Java bytecode is the same. What breaks is the native library inside a dependency (compression codec, native TLS) with no aarch64 build, and only when the class tries to load it.",
]
```
