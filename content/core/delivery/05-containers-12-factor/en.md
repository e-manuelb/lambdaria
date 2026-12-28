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
desc = "In the Dockerfile, the manifest (pom.xml, pyproject.toml and uv.lock) and dependencies before the code, so a code change doesn't download them all again."

[techniques.entrypoint-exec]
name = "ENTRYPOINT in exec form"
desc = "With [\"java\", ...] or [\"uvicorn\", ...] the app process is PID 1 and receives the SIGTERM; in shell form, sh doesn't pass the signal on."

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
docker run --rm -m 1g --cpus=2 debian:stable-slim \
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
4 = "200 ms of CPU every 100 ms: 2 CPUs. It's the quota the JVM reads and Python's `os.cpu_count()` ignores (ch. 3)."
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
- That's why manifest and dependencies go before the code: a code change pushes a few kB, not tens of MB.
- Multi-stage ships only what runs (the JRE; in Python, the slim image with the venv); whatever goes into a layer, ENV and ARG included, stays in the image history.

## ideia.md

```md
# What changes least goes at the bottom
Each instruction becomes a **layer**, shared on disk, in the registry and on the network. The cache works as a chain.
Order: `pom.xml` (or `pyproject.toml` and `uv.lock`) and dependencies, then `src`.
Spring Boot splits the jar into `dependencies`, `spring-boot-loader`, `snapshot-dependencies` and `application` (`java -Djarmode=tools -jar app.jar extract --layers`).
In Python, `uv sync --no-install-project` in a layer before the code does the same.
**Multi-stage:** compile with Maven and a JDK (Java Development Kit) in one stage and ship only the **JRE** (Java Runtime Environment). In Python, install with uv in one stage and copy the venv into the slim image.
Whoever pulls the image reads the metadata too: `ENV` and `ARG` show up in `docker history`. A secret goes in only when the container runs.
```

```notes
4 = "The old -Djarmode=layertools is deprecated."
```

```panel
kind = "bars"
title = "What goes in the push after changing one class"
caption = "Measured with docker history: Spring Boot 3.5 with starter-web; FastAPI 0.168 with uvicorn on python:3.15-slim, venv built by uv. More libraries grow the dependencies layer."
unit = "kB"
items = [
  { label = "Fat jar", value = 20980.0, color = "erro", text = "20.98 MB" },
  { label = "Application layer", value = 12.3, color = "ok", text = "12.3 kB" },
  { label = "FastAPI dependencies", value = 12000.0, color = "erro", text = "12.0 MB" },
  { label = "FastAPI code", value = 16.4, color = "ok", text = "16.4 kB" },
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

```kotlin name=layers.kt
// Dockerfile instruction and what it reads
data class Step(val text: String, val reads: String)

fun build(name: String, dockerfile: List<Step>, changed: String) {
    var rebuilt = 0
    var cache = true
    val out = buildString {
        for (s in dockerfile) {
            // lost the cache: the ones above redo
            cache = cache && changed !in s.reads
            if (!cache) rebuilt++
            append(if (cache) "  CACHE " else "  REDO  ")
            appendLine(s.text)
        }
    }
    println("$name, changed $changed: $rebuilt of ${dockerfile.size}")
    print(out)
}

fun main() {
    val allTogether = listOf(
        Step("FROM maven:3.9", "base"),
        Step("COPY . .", "pom src"),
        Step("RUN mvn package", ""))
    val layers = listOf(
        Step("FROM temurin:21-jre", "base"),
        Step("COPY dependencies/", "pom"),
        Step("COPY spring-boot-loader/", ""),
        Step("COPY snapshot-deps/", ""),
        Step("COPY application/", "src"))
    build("COPY . . first", allTogether, "src")
    build("Boot layers", layers, "src")
    build("Boot layers", layers, "pom")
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
10 = "Lose the cache once and you lose it for everything above, even layers with identical content."
24 = "RUN doesn't look at files: only at the command text and the layer below."
```

```python name=layers.py
# each step: Dockerfile instruction and what it reads
def build(name: str, dockerfile: list, changed: str) -> None:
    rows = []
    cache = True
    for text, reads in dockerfile:
        # lost the cache: the ones above redo
        cache = cache and changed not in reads
        rows.append(("  CACHE " if cache else "  REDO  ") + text)
    rebuilt = sum("REDO" in row for row in rows)
    print(f"{name}, changed {changed}: "
          f"{rebuilt} of {len(dockerfile)}")
    print("\n".join(rows))


all_together = [
    ("FROM python:3.15-slim", "base"),
    ("COPY . .", "lock src"),
    ("RUN uv sync", ""),
]
layered = [
    ("FROM python:3.15-slim", "base"),
    ("COPY pyproject.toml uv.lock ./", "lock"),
    ("RUN uv sync --no-install-project", ""),
    ("COPY src/ src/", "src"),
]
build("COPY . . first", all_together, "src")
build("deps first", layered, "src")
build("deps first", layered, "lock")
```

```output
COPY . . first, changed src: 2 of 3
  CACHE FROM python:3.15-slim
  REDO  COPY . .
  REDO  RUN uv sync
deps first, changed src: 1 of 4
  CACHE FROM python:3.15-slim
  CACHE COPY pyproject.toml uv.lock ./
  CACHE RUN uv sync --no-install-project
  REDO  COPY src/ src/
deps first, changed lock: 3 of 4
  CACHE FROM python:3.15-slim
  REDO  COPY pyproject.toml uv.lock ./
  REDO  RUN uv sync --no-install-project
  REDO  COPY src/ src/
```

```notes
7 = "Lose the cache once and you lose it for everything above, even layers with identical content."
23 = "RUN doesn't look at files: only at the command text and the layer below."
```

```go name=layers.go
package main

import (
	"fmt"
	"strings"
)

// a Dockerfile instruction and what it reads
type Step struct{ text, reads string }

func build(name string, df []Step, changed string) {
	rebuilt := 0
	var out strings.Builder
	cache := true
	for _, p := range df {
		// cache lost: every layer above rebuilds
		cache = cache && !strings.Contains(p.reads, changed)
		mark := "  CACHE "
		if !cache {
			rebuilt++
			mark = "  REDO  "
		}
		out.WriteString(mark + p.text + "\n")
	}
	fmt.Printf("%s, changed %s: %d of %d\n",
		name, changed, rebuilt, len(df))
	fmt.Print(out.String())
}

func main() {
	allAtOnce := []Step{
		{"FROM golang:1.27", "base"},
		{"COPY . .", "gomod src"},
		{"RUN go build -o /app .", ""},
	}
	layers := []Step{
		{"FROM golang:1.27", "base"},
		{"COPY go.mod go.sum ./", "gomod"},
		{"RUN go mod download", ""},
		{"COPY . .", "gomod src"},
		{"RUN go build -o /app .", ""},
	}
	build("COPY . . first", allAtOnce, "src")
	build("modules first", layers, "src")
	build("modules first", layers, "gomod")
}
```

```output
COPY . . first, changed src: 2 of 3
  CACHE FROM golang:1.27
  REDO  COPY . .
  REDO  RUN go build -o /app .
modules first, changed src: 2 of 5
  CACHE FROM golang:1.27
  CACHE COPY go.mod go.sum ./
  CACHE RUN go mod download
  REDO  COPY . .
  REDO  RUN go build -o /app .
modules first, changed gomod: 4 of 5
  CACHE FROM golang:1.27
  REDO  COPY go.mod go.sum ./
  REDO  RUN go mod download
  REDO  COPY . .
  REDO  RUN go build -o /app .
```

```notes
17 = "Lose the cache once and you lose it for everything above, even layers with identical content."
39 = "RUN doesn't look at files: only at the command and what comes before it."
41 = "With multi-stage, only the binary goes to the final image; with `CGO_ENABLED=0` it is static and runs even on `scratch`."
```

```typescript name=layers.ts
// a Dockerfile instruction and what it reads
type Step = { text: string; reads: string };

function build(name: string, steps: Step[], changed: string): void {
  let cached = true;
  let rebuilt = 0;
  const lines = steps.map(({ text, reads }) => {
    // cache lost: every step above is redone
    cached &&= !reads.includes(changed);
    if (!cached) rebuilt++;
    return `  ${cached ? "CACHE" : "REDO "} ${text}`;
  });
  console.log(`${name}, changed ${changed}: ` +
    `${rebuilt} of ${steps.length}`);
  console.log(lines.join("\n"));
}

const step = (text: string, reads: string): Step => ({ text, reads });

const allTogether = [
  step("FROM node:26-slim", "base"),
  step("COPY . .", "lock src"),
  step("RUN npm ci && npm run build", ""),
];
const depsFirst = [
  step("FROM node:26-slim", "base"),
  step("COPY package*.json ./", "lock"),
  step("RUN npm ci", ""),
  step("COPY . .", "lock src"),
  step("RUN npm run build", ""),
];
build("COPY . . first", allTogether, "src");
build("dependencies first", depsFirst, "src");
build("dependencies first", depsFirst, "lock");
```

```output
COPY . . first, changed src: 2 of 3
  CACHE FROM node:26-slim
  REDO  COPY . .
  REDO  RUN npm ci && npm run build
dependencies first, changed src: 2 of 5
  CACHE FROM node:26-slim
  CACHE COPY package*.json ./
  CACHE RUN npm ci
  REDO  COPY . .
  REDO  RUN npm run build
dependencies first, changed lock: 4 of 5
  CACHE FROM node:26-slim
  REDO  COPY package*.json ./
  REDO  RUN npm ci
  REDO  COPY . .
  REDO  RUN npm run build
```

```notes
9 = "Lose the cache once and you lose it for everything above, even layers with identical content."
28 = "RUN doesn't look at files: only at the command text and the layer below."
```

```cpp name=layers.cpp
#include <print>
#include <string>
#include <vector>

// Dockerfile instruction and what it reads
struct Step {
    std::string text, reads;
};

void build(const std::string& name, const std::vector<Step>& df, const std::string& changed) {
    int rebuilt = 0;
    std::string lines;
    bool cache = true;
    for (const auto& p : df) {
        // lost the cache: the ones above redo
        cache = cache && !p.reads.contains(changed);
        if (!cache)
            rebuilt++;
        lines += (cache ? "  CACHE " : "  REDO  ") + p.text + "\n";
    }
    std::println("{}, changed {}: {} of {}", name, changed, rebuilt, df.size());
    std::print("{}", lines);
}

int main() {
    std::vector<Step> all_together{{"FROM cpp-build:1", "base"},
                                   {"COPY . .", "vcpkg.json src"},
                                   {"RUN vcpkg install && cmake --build b", ""}};
    std::vector<Step> layers{{"FROM cpp-build:1", "base"},
                             {"COPY vcpkg.json .", "vcpkg.json"},
                             {"RUN vcpkg install", ""},
                             {"COPY CMakeLists.txt src/ .", "src"},
                             {"RUN cmake --build b", ""}};
    build("COPY . . first", all_together, "src");
    build("deps first", layers, "src");
    build("deps first", layers, "vcpkg.json");
}
```

```output
COPY . . first, changed src: 2 of 3
  CACHE FROM cpp-build:1
  REDO  COPY . .
  REDO  RUN vcpkg install && cmake --build b
deps first, changed src: 2 of 5
  CACHE FROM cpp-build:1
  CACHE COPY vcpkg.json .
  CACHE RUN vcpkg install
  REDO  COPY CMakeLists.txt src/ .
  REDO  RUN cmake --build b
deps first, changed vcpkg.json: 4 of 5
  CACHE FROM cpp-build:1
  REDO  COPY vcpkg.json .
  REDO  RUN vcpkg install
  REDO  COPY CMakeLists.txt src/ .
  REDO  RUN cmake --build b
```

```notes
16 = "Lose the cache once and you lose it for everything above, even layers with identical content."
31 = "RUN doesn't look at the files: only at its command text, the ARG/ENV in scope and the layer below."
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

# CPython inside the limit {track=python}

- CPython has no maximum heap: memory grows with the objects, until the kernel kills the process at the cgroup limit.
- os.cpu_count() and os.process_cpu_count() don't read the CPU quota: with --cpus=2 they still report the node's cores.
- Each uvicorn worker is a process with its own memory: I set the count from the limit and the measured size of one worker.
- MemoryError is Python failing to get memory; OOMKilled, exit 137, is the kernel with SIGKILL, with no traceback.

## ideia.md

```md
# Ask how much fits in the room
**CPython** (the standard Python interpreter) has no ceiling like the JVM's maximum heap.
It doesn't resize itself to the cgroup: what caps it is the kernel.
`os.cpu_count()` sees the host; `os.process_cpu_count()` (3.13+) sees CPU affinity, not the quota.
Workers multiply memory: each one imports the app again.
The math: (limit − headroom) ÷ one worker at peak.
```

```notes
4 = "`-X cpu_count=2` or `PYTHON_CPU_COUNT=2` override what both functions report."
5 = "uvicorn reads `--workers` or `WEB_CONCURRENCY`; without them, 1 worker."
6 = "Measure one worker under load: its peak RSS (Resident Set Size) is VmHWM in /proc/<pid>/status."
```

```panel
kind = "table"
title = "Measured on CPython 3.15, 14-core host"
caption = "Count workers from the quota, not from what Python reports: env WEB_CONCURRENCY in the Deployment."
header = ["What", "Result"]
rows = [
  ["`os.cpu_count()` with `--cpus=2`", "14"],
  ["`os.process_cpu_count()` with `--cpus=2`", "14"],
  ["With `PYTHON_CPU_COUNT=2`", "2"],
  ["Allocating 300 MiB with `-m 100m`", "exit 137, no MemoryError"],
]
```

## fits.py

```python
LIMIT = 1024  # MiB
WORKER = 180  # MiB, one worker measured at peak


def verdict(total: int) -> str:
    diff = LIMIT - total
    if diff < 0:
        return "over the limit: OOMKilled"
    if diff > 256:
        return f"fits, but {diff} MiB paid for and unused"
    return f"fits, {diff} MiB to spare"


# 29 = 2 x 14 cores + 1, sized by the node
for workers in (2, 5, 29):
    total = workers * WORKER
    print(f"{workers} workers x {WORKER} = {total}")
    print(f"    {verdict(total)}")
```

```output
2 workers x 180 = 360
    fits, but 664 MiB paid for and unused
5 workers x 180 = 900
    fits, 124 MiB to spare
29 workers x 180 = 5220
    over the limit: OOMKilled
```

```notes
2 = "An example figure: measure yours at peak, with the app imported and under load."
15 = "The common formula 2 × cores + 1, fed with `os.cpu_count()` on a 14-core node, asks for 29."
```

## incidente-oom.log

{{quiz:c3-incident-2}}

# Go inside the limit {track=go}

- Go has no maximum heap: with GOGC=100 the heap reaches about twice the live memory before a collection.
- GOMEMLIMIT is a soft ceiling: the runtime does not take it from the cgroup, and it cannot free live memory.
- With go 1.25 or later in go.mod, GOMAXPROCS follows the CPU quota; NumCPU does not.
- OOMKilled, exit 137, is the kernel with SIGKILL: no panic and no stack.

## ideia.md

```md
# Ask how much fits in the room
Go has no ceiling like the JVM's maximum heap.
The **GC** (Garbage Collector) runs as the heap grows: with the default `GOGC=100`, the target is about twice what is live.
`GOMEMLIMIT` (e.g. `900MiB`) makes the GC run before the value is passed. It is a target, not a wall.
It counts the runtime's memory, not the binary or what C code allocates: leave room.
`GOMAXPROCS` is how many threads run Go code at once. With `go 1.25` or later in `go.mod`, the default follows the quota: rounded up, at least 2 on a node with 2 cores or more.
```

```notes
3 = "`GOGC` is how much the heap may grow, in %, before the next collection: lower spends more CPU on GC."
4 = "The runtime does not read the cgroup memory limit: without `GOMEMLIMIT` there is no ceiling."
6 = "`runtime.NumCPU()` counts the cores the process may use, ignoring the quota."
```

```panel
kind = "table"
title = "Measured on Go 1.27, 14-core host"
caption = "Set `GOMEMLIMIT` in the Deployment, below the container limit."
header = ["What", "Result"]
rows = [
  ["`runtime.NumCPU()` with `--cpus=2`", "14"],
  ["`GOMAXPROCS` with `--cpus=2`", "2"],
  ["`GOMAXPROCS` with `--cpus=0.5`", "2"],
  ["300 MiB live, `-m 100m`, `GOMEMLIMIT=80MiB`", "exit 137"],
]
```

## fits.go

```go
package main

import "fmt"

const limit = 1024 // MiB, the container limit

// simplified model: with GOGC=100 the heap reaches about
// twice the live data before the next collection
func peak(live, gomemlimit int) int {
	target := 2 * live
	if gomemlimit > 0 { // 0 = no GOMEMLIMIT
		target = min(target, gomemlimit)
	}
	return max(target, live) // live data cannot be freed
}

func main() {
	for _, c := range []struct{ live, gomemlimit int }{
		{300, 0}, {700, 0}, {700, 920}, {1100, 920},
	} {
		p := peak(c.live, c.gomemlimit)
		fmt.Printf("live %d, GOMEMLIMIT %d: peak %d\n",
			c.live, c.gomemlimit, p)
		if p > limit {
			fmt.Println("    over the limit: OOMKilled")
		} else {
			fmt.Printf("    fits, %d MiB to spare\n", limit-p)
		}
	}
}
```

```output
live 300, GOMEMLIMIT 0: peak 600
    fits, 424 MiB to spare
live 700, GOMEMLIMIT 0: peak 1400
    over the limit: OOMKilled
live 700, GOMEMLIMIT 920: peak 920
    fits, 104 MiB to spare
live 1100, GOMEMLIMIT 920: peak 1100
    over the limit: OOMKilled
```

```notes
10 = "With `GOGC=100`, the GC lets the heap reach close to twice what is live."
14 = "`GOMEMLIMIT` cannot free what the program still uses."
```

## incidente-oom.log

{{quiz:c3-incident-3}}

# Node inside the limit {track=js-ts}

- V8's default heap ceiling is about half the cgroup limit from 1 to 4 GiB. With 256 MiB it is 262 MiB: above the limit itself.
- Buffers and native memory live outside the heap and count against the same limit: I leave headroom.
- os.cpus() lists the node's cores; os.availableParallelism() follows the CPU quota.
- "JavaScript heap out of memory" is V8 giving up; OOMKilled, exit 137, is the kernel with SIGKILL, with no stack trace.

## ideia.md

```md
# Ask how much fits in the room
**V8** (the JavaScript engine inside Node) picks its heap ceiling from the memory it sees.
In a container that is the cgroup limit, not the host's memory.
`--max-old-space-size`, in MiB, sets the ceiling of the old generation by hand.
Every process has its own heap: 4 processes multiply the bill.
The math: (heap + outside) × processes ≤ limit.
```

```notes
4 = "Pass it without touching the ENTRYPOINT: env NODE_OPTIONS=--max-old-space-size=768 in the Deployment."
5 = "A forked child process picks its own ceiling from the same limit: with -m 1g, parent and child both got 536 MiB."
```

```panel
kind = "table"
title = "Measured on Node 26.15.0, docker run"
header = ["What", "Result"]
rows = [
  ["Default heap ceiling, `-m 256m`", "262 MiB"],
  ["Default heap ceiling, `-m 1g`", "536 MiB"],
  ["`os.cpus().length` with `--cpus=2`", "14"],
  ["`os.availableParallelism()` with `--cpus=2`", "2"],
  ["Allocating 300 MiB of Buffers, `-m 100m`, no swap", "exit 137, no JavaScript error"],
]
```

## fits.ts

```typescript
const LIMIT = 1024; // MiB
const OUTSIDE = 200; // Buffers, code and stacks, per process

function verdict(total: number): string {
  const spare = LIMIT - total;
  if (spare < 0) return "over the limit: OOMKilled";
  if (spare > 256) return `fits, but ${spare} MiB paid and unused`;
  return `fits, ${spare} MiB to spare`;
}

// processes, --max-old-space-size of each one
const plans: [number, number][] = [
  [1, 512], [1, 768], [1, 920], [4, 512],
];
for (const [processes, heap] of plans) {
  const total = processes * (heap + OUTSIDE);
  console.log(`${processes} x (${heap} + ${OUTSIDE}) = ${total}`);
  console.log(`    ${verdict(total)}`);
}
```

```output
1 x (512 + 200) = 712
    fits, but 312 MiB paid and unused
1 x (768 + 200) = 968
    fits, 56 MiB to spare
1 x (920 + 200) = 1120
    over the limit: OOMKilled
4 x (512 + 200) = 2848
    over the limit: OOMKilled
```

```notes
2 = "An example figure: measure yours under load, at the peak."
13 = "Heap ceilings you might configure. The last plan repeats the first one in 4 processes."
16 = "Each process brings its own heap and its own share outside it."
```

## incidente-oom.log

{{quiz:c3-incident-4}}

# The JVM inside the limit {track=kotlin}

- Since JDK 10 the JVM reads the cgroup limit, and the default max heap is 25% of it.
- Metaspace, stacks, code cache and direct buffers live outside the heap and count against the same limit: I start at 50 to 75% and leave headroom.
- OutOfMemoryError is the JVM giving up; OOMKilled, exit 137, is the kernel with SIGKILL, with no log line.
- Below ~1.8 GB or 2 CPUs the JVM picks Serial GC (up to JDK 26): I check with -Xlog:gc.
- Coroutines' `Dispatchers.Default` has as many threads as the CPUs the JVM sees, at least 2.

## ideia.md

```md
# Ask how much fits in the room
Backend Kotlin runs on the **JVM** (Java Virtual Machine), which picks heap and **GC** (Garbage Collector) threads from what it sees.
Before JDK 10 it saw the host: a 1 GiB container on a 64 GiB host got a 16 GiB heap.
Today the default is **25% of the limit** (`MaxRAMPercentage`).
Whatever lives **outside the heap** also counts against the limit.
`Runtime.getRuntime()` shows what the JVM sees: `availableProcessors()`, `maxMemory()`, `totalMemory()` and `freeMemory()`.
The default wastes; 90% blows at the peak.
```

```notes
2 = "Below 2 CPUs or ~1.8 GB it uses Serial GC: one thread, everything paused. Ask for G1 with -XX:+UseG1GC."
4 = "In a very small container MinRAMPercentage applies, 50%: 256 MiB give 126 MiB of heap."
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
  ["Max heap, default", "247 MiB (25% → 256 MiB)"],
  ["With MaxRAMPercentage=75", "768 MiB"],
]
```

## fits.kt

```kotlin
const val LIMIT = 1024 // MiB
const val OUTSIDE = 200 // outside the heap

fun verdict(sum: Int): String {
    val diff = LIMIT - sum
    return when {
        diff < 0 -> "over the limit: OOMKilled"
        diff > 256 -> "fits, but $diff MiB paid for and unused"
        else -> "fits, $diff MiB to spare"
    }
}

fun main() {
    for (pct in listOf(25, 75, 90)) {
        val heap = LIMIT * pct / 100
        val sum = heap + OUTSIDE
        println("$pct%: heap $heap + outside $OUTSIDE = $sum")
        println("    ${verdict(sum)}")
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
7 = "It only shows up at the peak, when the heap grows to its maximum."
16 = "The GC only cleans the heap; it doesn't know the rest counts against the same limit."
```

## incidente-oom.log

{{quiz:c3-incident-5}}

# C++ inside the limit {track=c-cpp}

- Past the limit, the kernel kills the process (exit 137): no exception comes and no destructor runs.
- `std::thread::hardware_concurrency()` counts the machine's cores, not the pod's quota: I size pools from configuration or from `cpu.max`.
- Memory counts when it is written: `reserve` alone takes addresses, not RAM.
- `clear()` empties a vector but keeps its capacity.

## ideia.md

```md
# Ask how much fits in the room
- The limit belongs to the cgroup: `memory.max` and `cpu.max` in `/sys/fs/cgroup`.
- There is no garbage collector: what the code doesn't free stays.
- Each thread costs a stack, plus its own buffers.
- Pool size: quota ÷ period, rounded up.
- Loaded code and file cache count too.
```

```panel
kind = "table"
title = "Measured with --cpus=2 --memory=1g"
header = ["What the program looked at", "Value"]
rows = [
  ["`hardware_concurrency()`", "14, the machine's cores"],
  ["`cpu.max`", "`200000 100000`"],
  ["RSS before and after `reserve` of 256 MiB", "6 and 6 MiB"],
  ["RSS after writing the 256 MiB", "262 MiB"],
]
```

## fits.cpp

```cpp
#include <print>
#include <sstream>
#include <string>

const int LIMIT = 1024;    // MiB
const int BASE = 200;      // the idle process
const int PER_WORKER = 16; // stack + buffer

// cpu.max: "quota period"
int cpus(const std::string& cpu_max) {
    std::istringstream in(cpu_max);
    int quota = 0, period = 0;
    in >> quota >> period;
    return (quota + period - 1) / period;
}

void count(int workers) {
    int sum = BASE + workers * PER_WORKER;
    int spare = LIMIT - sum;
    std::println("{} workers: {} + {} x {} = {} MiB", workers, BASE, workers, PER_WORKER, sum);
    if (spare < 0)
        std::println("    over the limit: OOMKilled");
    else
        std::println("    fits, {} MiB to spare", spare);
}

int main() {
    count(64); // one per core of the machine
    count(cpus("200000 100000"));
}
```

```output
64 workers: 200 + 64 x 16 = 1224 MiB
    over the limit: OOMKilled
2 workers: 200 + 2 x 16 = 232 MiB
    fits, 792 MiB to spare
```

```notes
14 = "`200000 100000` is 2 CPUs: 200 ms of CPU every 100 ms period."
28 = "On a 64-core machine, this is the number `hardware_concurrency()` would give, whatever the pod's quota."
```

## incidente-oom.log

{{quiz:c3-incident-6}}

# Disposable and stateless

- Twelve-factor is an app in many copies, switched on and off at any time. In Java or Python, III, VI, IX and XI break.
- Config and secrets come from the environment, sessions go to a backing service, logs go out on stdout.
- ENTRYPOINT in exec form makes the app PID 1 so it receives the SIGTERM; in shell form, sh swallows the signal.
- The Deployment keeps N disposable pods; the Service names the ready ones.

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
5 = "Boot 3.4+ defaults to server.shutdown=graceful; deadline: spring.lifecycle.timeout-per-shutdown-phase. In uvicorn, --timeout-graceful-shutdown."
```

```panel
kind = "table"
title = "The four that break most"
caption = "V belongs to the CI/CD master."
header = ["Factor", "Breaks like this", "In Spring Boot / Python"]
rows = [
  ["III", "application-prod.properties in the jar; `.env` in the image", "`SPRING_DATASOURCE_URL` or `${DB_URL}`; `os.environ[\"DATABASE_URL\"]`"],
  ["VI", "cart in the HttpSession or a dict", "Spring Session with Redis"],
  ["IX", "a deploy drops requests", "graceful + exec ENTRYPOINT"],
  ["XI", "/var/log/app.log", "`logging.structured.format.console=ecs`: **JSON** (JavaScript Object Notation) on stdout, Boot 3.4+; in `logging`, a JSON formatter on a `StreamHandler(sys.stdout)`"],
]
```

## Dockerfile

{{quiz:c4-trap-1}}

## incidente-email.log

{{quiz:c4-incident-1}}

# Going deeper: what the interviewer digs into

- A CPU request becomes a weight; a limit becomes a quota. Since JDK 19 the JVM reads only the quota: with no limit, it sees all the node's cores. CPython's os.cpu_count() reads neither.
- Hardened image: numeric user, distroless, read-only root with a writable /tmp, no capabilities.
- With no shell, I plan the debugging up front: kubectl debug and, in Java, internal Actuator and continuous JFR.
- To start faster: in Java, CDS, AOT cache, CRaC and native image; in Python, .pyc in the build and lazy import.

## incidente-cpu.log

{{quiz:c5-incident-1}}

## endurecer.md

```md
# Hard image, planned debugging
- Numeric `USER` or distroless `nonroot` (`runAsNonRoot` only checks a number).
- **Distroless:** no shell or package manager, which removes most **CVE** (Common Vulnerabilities and Exposures) alerts.
- `readOnlyRootFilesystem` + `emptyDir` on `/tmp`. `drop ALL` capabilities. `RUN --mount=type=secret`.
- No shell: Actuator threaddump/heapdump on an internal management port, continuous **JFR** (Java Flight Recorder), `kubectl debug --target` with a JDK image and `jcmd`.
- In Python: `kubectl debug --target` with the same Python and `SYS_PTRACE`, and `python -m profiling.sampling dump <pid>` (3.15).
- In Python, C extensions can create threads of their own.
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
  ["Python: `.pyc` in the build (`uv sync --compile-bytecode`)", "bigger image"],
  ["Python 3.15: `lazy import`", "an import error only shows up at first use"],
  ["Python: process checkpoint with **CRIU** (Checkpoint/Restore In Userspace)", "Linux only, with extra privileges"],
]
```

```panel
kind = "list"
title = "arm64 nodes"
items = [
  "Multi-architecture image: an index with one variant per platform, under the same tag. Each node pulls its own.",
  "Java bytecode is the same. What breaks is the native library inside a dependency (compression codec, native TLS) with no aarch64 build, and only when the class tries to load it.",
  "A package with native code and no aarch64 wheel gets compiled during the image build, and fails if the image has no compiler.",
]
```
