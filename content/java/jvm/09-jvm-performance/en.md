+++
title = "JVM performance"
npc = "Engineer Dalva Manômetro"
hello = [
  "Boiler hissing? Nobody here turns a valve on a hunch.",
  "First I read the gauge. Then I find the clogged pipe. Only then do I tighten the nut.",
]
after = "Measure, prove, change one thing and measure again. The boiler thanks you."

[techniques.measure-first]
name = "Measure first"
desc = "RED on the symptoms, USE on the resources; low CPU with high latency is waiting, and calls for a thread dump."

[techniques.flame-graph]
name = "Wide box in the flame graph"
desc = "Width is the fraction of samples with the method on the stack; the widest box is the suspect."

[techniques.max-ram-percentage]
name = "Heap via MaxRAMPercentage"
desc = "In a container the default heap is 25% of the limit; use 50 to 75% and leave room for off-heap memory."
+++

# Measure first

- RED shows the symptom per endpoint and the time of the deploy. USE finds the resource at its limit: CPU, heap, Tomcat pool, Hikari pool.
- High latency with low CPU is a queue: the threads wait, they don't compute. It calls for a thread dump and pool metrics, not a CPU profiler.
- Each symptom has the tool that proves it. I change one thing at a time and measure under the same load.

## ideia.md

```md
# Measure, prove, change one thing
- The alert says "above the **SLO** (Service Level Objective)". Before touching the **JVM** (Java Virtual Machine), measure.
- A doctor runs tests before prescribing. Medicine without a test hides the disease.
- **RED** (Rate, Errors, Duration, at p50 and p99), per endpoint, shows the symptom.
- **USE** (Utilization, Saturation, Errors) finds the resource at its limit: **CPU** (Central Processing Unit), heap, pools.
- Latency = wait in the queue + work. In Java the bottleneck is rarely the CPU.
- Only then do I pick the tool that proves it.
```

```notes
5 = "Hikari with pending connections and Tomcat with every thread busy are saturation, even with CPU at 20%."
```

```panel
kind = "table"
title = "Symptom, evidence, tool"
header = ["Symptom", "Evidence", "Tool"]
rows = [
  ["High CPU", "process CPU", "profiler, flame graph"],
  ["Periodic spikes", "pauses in the collector log", "`-Xlog:gc*`"],
  ["Memory never comes back", "heap floor rising", "histograms, heap dump"],
  ["Low CPU, high latency", "threads waiting", "thread dump, pool metrics"],
  ["Pod restarts with 137", "process memory above the limit", "max heap, **NMT** (Native Memory Tracking)"],
]
```

## Queueing.java

```java
import java.lang.management.ManagementFactory;
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicLong;

public class Queueing {
    public static void main(String[] args)
            throws Exception {
        var mx = ManagementFactory.getThreadMXBean();
        var pool = Executors.newFixedThreadPool(2);
        var cpu = new AtomicLong();
        long arrival = System.nanoTime();
        List<Future<Long>> fs = new ArrayList<>();

        for (int i = 0; i < 8; i++) {
            fs.add(pool.submit(() -> {
                long c0 = mx.getCurrentThreadCpuTime();
                Thread.sleep(500); // the database
                cpu.addAndGet(
                    mx.getCurrentThreadCpuTime() - c0);
                long ms = (System.nanoTime() - arrival)
                    / 1_000_000;
                return Math.round(ms / 500.0) * 500;
            }));
        }
        var lat = new ArrayList<Long>();
        for (var f : fs) lat.add(f.get());
        pool.shutdown();
        Collections.sort(lat);

        System.out.println("latency (ms): " + lat);
        System.out.println("worker CPU: ~"
            + Math.round(cpu.get() / 1e7) * 10 + " ms");
    }
}
```

```output
latency (ms): [500, 500, 1000, 1000, 1500, 1500, 2000, 2000]
worker CPU: ~0 ms
```

```notes
10 = "It is the Hikari or Tomcat pool in miniature."
17 = "CPU time counts only what the thread computed. Waiting costs no CPU."
```

```panel
kind = "text"
title = "The message"
lines = [
  "Latency quadrupled and the CPU didn't even move: the time was queue.",
]
```

## incidente-p99.log

{{quiz:c1-incident-1}}

# Where the CPU goes: flame graph

- A sampling profiler snapshots the stack many times per second. JFR ships with the JVM and runs in production.
- In a flame graph, a box is a method, width is the fraction of samples, the caller sits below, and the x axis is not time.
- I look for the wide plateau and go down to my method. A CPU profiler only sees who computes: for waiting, wall-clock.
- In production I keep JFR recording and run `JFR.dump` when the alert fires.

## ideia.md

```md
# Office snapshots
- The profiler takes many snapshots of the stack per second and adds them up. If 40% of the snapshots show the printer queue, the printer is the problem.
- **JFR** (JDK Flight Recorder) ships with the JVM and was built to run in production.
- In a flame graph, a box is a method, and width is the fraction of samples.
- The x axis is not time. The caller sits below.
- Find the wide plateau and go down. The hot methods list shows only the top of the stack.
- A CPU profiler only snapshots who is computing. To see who waits (database, lock), the mode is **wall-clock**, which snapshots the parked threads too.
```

```notes
5 = "Reading left to right as a timeline is the classic interview mistake."
```

```panel
kind = "bars"
title = "Real samples from the lab (747)"
caption = "Width = fraction of samples. Horizontal order is not time."
unit = "samples"
items = [
  { label = "SlowService.handle", value = 728.0, color = "acento" },
  { label = "Pattern.compile", value = 381.0, color = "erro", text = "381 (51%)" },
  { label = "Matcher.find", value = 323.0, color = "fn", text = "323 (43%)" },
  { label = "Long.parseLong", value = 19.0, color = "ok" },
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-blackfriday.log

{{quiz:c2-incident-1}}

# Memory that never comes back

- The sign is a rising heap floor. A heap almost all live becomes a GC spiral: the service slows long before the OutOfMemoryError.
- Two histograms, some time apart, show what grows. The heap dump shows who holds it: retained size and path to the root.
- The OutOfMemoryError message names the area. Growing the heap during a leak only delays the crash.

## ideia.md

```md
# The warehouse that only fills up
- The **GC** (Garbage Collector) frees less and less: the heap **floor**, the usage right after a collection, rises.
- A heap almost all live becomes a **spiral**: back-to-back collections freeing almost nothing. Slow long before the **OOM** (Out Of Memory).
- Two histograms, some time apart, show what grows. Big in a single snapshot proves nothing.
- The heap dump shows who holds it: retained size and path to the root.
- The OutOfMemoryError message names the area that ran out, not always the heap: `Metaspace` is classes, `unable to create native thread` comes from the operating system.
- In production, keep `-XX:+HeapDumpOnOutOfMemoryError` on, on a volume with space.
```

```notes
3 = "If a leak raises the floor, growing the heap only delays the spiral."
5 = "The GC master explains why a static holds everything. Here we prove who holds it."
```

```panel
kind = "bars"
title = "Old gen in use, every second (real output)"
caption = "In a healthy service it oscillates. Here it only rises."
unit = "MB"
items = [
  { label = "0 s", value = 1.2, color = "ok", text = "1.2" },
  { label = "1 s", value = 24.9, color = "num", text = "24.9" },
  { label = "2 s", value = 71.7, color = "num", text = "71.7" },
  { label = "3 s", value = 141.5, color = "erro", text = "141.5" },
  { label = "4 s", value = 182.1, color = "erro", text = "182.1" },
]
```

## incidente-gc.log

{{quiz:c3-incident-1}}

## incidente-histograma.log

{{quiz:c3-incident-2}}

# The JVM inside the container

- The JVM reads the container limit and uses only 25% as max heap. I set `MaxRAMPercentage` between 50 and 75, leaving room for what lives off the heap.
- OutOfMemoryError is inside the JVM, with a stack trace. OOMKilled is the kernel killing the process, code 137, with nothing in the log. Growing the heap makes the second worse.
- With fewer than 2 CPUs or 1792 MB, JVM 21 picks Serial. I declare the collector and check it with `PrintFlagsFinal`.

## ideia.md

```md
# The rented room
- By default, the JVM uses only 25% of the container limit as max heap: in a 2 GB pod, 512 MB.
- The furniture is the heap. Set `MaxRAMPercentage` between 50 and 75 and leave floor space to walk.
- Off the heap: metaspace, thread stacks, the **JIT** (Just-In-Time) code cache, GC structures and **NIO** (New I/O) and Netty direct buffers.
- Past the limit: the kernel kills the process with **SIGKILL** (Signal Kill), code 137, with nothing in the log.
- Fewer than 2 CPUs or 1792 MB: JVM 21 picks Serial, not **G1** (Garbage-First).
- Off-heap memory is measured with NMT, not guessed.
```

```notes
4 = "300 Tomcat threads with ~1 MB of stack each are already ~300 MB off the heap."
```

```panel
kind = "table"
title = "OutOfMemoryError and OOMKilled"
header = ["", "OutOfMemoryError", "OOMKilled"]
rows = [
  ["Who kills", "the JVM", "the kernel"],
  ["In the log", "stack trace and dump", "nothing"],
  ["Typical cause", "heap full of live objects", "process above the limit"],
  ["Fix", "find who holds it", "`MaxRAMPercentage` and NMT"],
]
```

## Boiler.java

```java
public class Boiler {
    // JVM 21 in a container (rule holds up to JDK 26)
    static String collector(int cpus, int mb) {
        return cpus >= 2 && mb >= 1792
            ? "G1" : "Serial";
    }

    static void pod(int cpus, int mb, int pct) {
        int heap = mb * pct / 100;  // MaxRAMPercentage
        System.out.printf(
            "%d CPU %d MB %d%%: heap %d, rest %d, %s%n",
            cpus, mb, pct, heap, mb - heap,
            collector(cpus, mb));
    }

    public static void main(String[] args) {
        pod(1, 1024, 25);
        pod(2, 2048, 25);
        pod(1, 2048, 25);
        pod(2, 2048, 70);
    }
}
```

```output
1 CPU 1024 MB 25%: heap 256, rest 768, Serial
2 CPU 2048 MB 25%: heap 512, rest 1536, G1
1 CPU 2048 MB 25%: heap 512, rest 1536, Serial
2 CPU 2048 MB 70%: heap 1433, rest 615, G1
```

```notes
4 = "The rule from JDK 9 to 26. JEP (JDK Enhancement Proposal) 523 made G1 the default in JDK 27."
19 = "Spare memory doesn't save you: 1 CPU already drops it to Serial."
```

## incidente-oomkilled.log

{{quiz:c4-incident-1}}

# Deeper: what the interviewer digs into

- The CPU limit in Kubernetes is a quota per 100 ms window, not a speed. Many threads burn the quota early, and the JVM freezes: good average CPU, p99 with spikes.
- Percentiles don't aggregate: add up the histogram buckets. A closed-model test suffers from coordinated omission.
- Fan-out widens the tail: 10 calls hit someone's worst 1% on ~10% of pages.
- Not every stop is GC: safepoints explain "5 ms GC, 300 ms stall".

## incidente-throttling.log

{{quiz:c5-incident-1}}

## medir-latencia.md

```md
# Measuring latency without fooling yourself
- **Closed** model: each user waits for the response. When the server stalls, the tool stops too: that is **coordinated omission**, and the p99 comes out beautiful.
- **Open** model: a fixed arrival rate, like real users.
- Percentiles don't add up: add up the histogram buckets and apply `histogram_quantile`.
- Not every stop is GC: for some operations the JVM brings every thread to a **safepoint**. A thread in a long loop delays the arrival, and that wait is not part of the GC pause.
- Fan-out: 10 parallel calls hit someone's worst 1% on 1 − 0.99^10, about 10% of pages.
```

```notes
3 = "wrk2 with `-R`, or k6's `constant-arrival-rate`."
4 = "A percentile computed on the client (`publishPercentiles`) doesn't aggregate."
```
