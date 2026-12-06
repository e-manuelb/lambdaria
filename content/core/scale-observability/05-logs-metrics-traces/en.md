+++
title = "Logs, metrics and traces"
npc = "Mr. Ezequiel Fiação"
hello = [
  "See that cable? I know where it comes from and where it goes.",
  "A label on each end. Without a label, it's just wire in the dark.",
]
after = "Same number from start to finish. That way every defect has an address."

[techniques.percentile-not-average]
name = "Percentile, not average"
desc = "Latency is read at the p99 of a histogram summed across instances; the average hides the slow calls."

[techniques.propagate-traceparent]
name = "Propagate the traceparent"
desc = "An HTTP client created by the builder injects the traceparent, and the next service continues the same trace."

[techniques.low-cardinality-tags]
name = "Few-valued tags"
desc = "A metric tag has only a few values (method, status, route); the order id goes in the span or the log."
+++

# Three signals, one id

- A metric alerts, a trace shows where, a log explains why, and the trace id links the three.
- In a synchronous chain the caller inherits the slowness: I look for the span that spends the time by itself.
- Time inside the service, with no external call: I open the profiler.

## ideia.md

```md
# Metric alerts, trace shows, log explains
- **Metric**: did it get worse? By how much? Cheap and aggregated, good for alerting.
- **Trace**: where, among the services, the time went.
- **Log**: why. Expensive detail that grows with traffic.
- What links the three is the same **trace id** in every span and every log line.
- Automatic **instrumentation**: Spring measures HTTP and JDBC (Java Database Connectivity). Manual: the business operation.
```

```notes
3 = "Spans form a tree: the caller's time includes its children's. The cause is the span that spends the time by itself."
5 = "Monitoring answers what you predicted (\"did the CPU pass 80%?\"). Observability answers what you didn't, by crossing the signals."
```

```panel
kind = "table"
title = "The signals in Spring Boot 3"
header = ["Signal", "Answers", "Cost", "Tool"]
rows = [
  ["Metric", "did it get worse? by how much?", "low and fixed", "Micrometer + Actuator"],
  ["Trace", "where did the time go?", "medium, with sampling", "Micrometer Tracing + OpenTelemetry"],
  ["Log", "what happened?", "high, grows with traffic", "SLF4J + Logback, traceId in the MDC (Mapped Diagnostic Context)"],
  ["Profile", "which line did the CPU go to?", "low, with sampling", "JFR (Java Flight Recorder)"],
]
```

## incidente-checkout.log

{{quiz:c1-incident-1}}

# The trace id travels in the header

- The trace id is the same at every hop; only the parent span changes.
- It travels in the traceparent and lives in a ThreadLocal: a thread switch or a client created with new splits the trace.
- I always take the HTTP client from the injected builder. With Kafka, I turn observation-enabled on in the template and the listener.

## ideia.md

```md
# The trace id travels in the header
- The 1st service creates the **trace id**. Each operation becomes a **span**, with the id of its parent span.
- When it calls the next one, the instrumentation injects the `traceparent` header: `00-<trace id>-<parent span>-<flags>`. It is the W3C (World Wide Web Consortium) standard.
- Like package tracking: if a hub swaps the label, tracking stops there.
- Inside the service the context lives in a **ThreadLocal**: a new thread is born without it.
- In **Kafka** the traceparent goes in the message headers. In Spring Kafka, the observation that writes and reads those headers comes turned off on the template and the listener.
```

```panel
kind = "flow"
title = "The same trace, three hops"
steps = [
  "gateway creates the trace",
  "orders",
  "payments",
]
```

## Traceparent.java

```java
import java.util.*;

public class Traceparent {
    record Ctx(String trace, String span) {
        String header() {
            return "00-" + trace + "-" + span + "-01";
        }
        static Ctx read(Map<String, String> h) {
            var tp = h.get("traceparent");
            if (tp == null) return null;
            var p = tp.split("-");
            return new Ctx(p[1], p[2]);
        }
    }

    static final String[] CHAIN =
        {"gateway", "orders", "payments"};
    static final Random rnd = new Random(7);
    static final ThreadLocal<Ctx> mdc =
        new ThreadLocal<>();

    static String hex(int n) {
        var sb = new StringBuilder();
        for (int i = 0; i < n; i++)
            sb.append("%02x".formatted(rnd.nextInt(256)));
        return sb.toString();
    }

    static void hop(int i, Map<String, String> h,
                    boolean propagate) {
        var parent = Ctx.read(h);
        var trace = parent != null ? parent.trace() : hex(16);
        mdc.set(new Ctx(trace, hex(8)));
        System.out.println("[" + CHAIN[i] + "] trace="
            + trace.substring(0, 8) + " received");
        if (i == CHAIN.length - 1) return;
        var out = new HashMap<String, String>();
        if (propagate || i != 1)
            out.put("traceparent", mdc.get().header());
        hop(i + 1, out, propagate);
    }

    public static void main(String[] args) {
        System.out.println("with header:");
        hop(0, Map.of(), true);
        System.out.println("orders without header:");
        hop(0, Map.of(), false);
    }
}
```

```output
with header:
[gateway] trace=bba3bf02 received
[orders] trace=bba3bf02 received
[payments] trace=bba3bf02 received
orders without header:
[gateway] trace=1af97047 received
[orders] trace=1af97047 received
[payments] trace=c7020afc received
```

```notes
6 = "Version 00, 32-hex trace id, 16-hex parent span, 01 = sampled."
19 = "The role of the MDC. An executor thread is born without it: see the JVM logs master."
38 = "The classic bug: orders calls without the header, e.g. with a client created with new."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Metrics: percentile and cardinality

- I read latency at the p99: the average hides the tail.
- To sum instances, I publish the histogram and compute the percentile on the server.
- A metric tag has only a few values; ids go in the span or the log.

## ideia.md

```md
# The average lies, too many tags bring it down
- **Micrometer** is Spring's metrics facade, as SLF4J is for logs. It has **counter** (only goes up), **gauge** (goes up and down) and **timer**.
- The timer publishes only count, sum and max. Buckets come only with `percentiles-histogram`. The registry exports to Prometheus, Datadog or OTLP (OpenTelemetry Protocol).
- **Percentiles don't add up**: the average of the p99s is not the p99. Publish the buckets and the server computes it.
- Each combination of **tags** is a series. A good tag has few values. Ids go in the span or the log.
```

```notes
5 = "Default dashboard per service: RED, that is, rate, errors and duration of http.server.requests."
```

```panel
kind = "table"
title = "Series of http.server.requests"
caption = "Each series with its histogram buckets."
header = ["Tag", "Series"]
rows = [
  ["`uri=/orders/{id}/pay`", "3"],
  ["`uri=/orders/88123/pay`", "7,323"],
]
```

## LatencyMeter.java

```java
import java.util.Arrays;

public class LatencyMeter {
    static long pct(long[] sorted, double p) {
        int i = (int) Math.ceil(p * sorted.length) - 1;
        return sorted[i];
    }

    public static void main(String[] args) {
        // 100 readings: 97 fast, 3 slow
        long[] ms = new long[100];
        for (int i = 0; i < 100; i++)
            ms[i] = i < 97 ? 180 + i % 10 : 1500;

        long[] sorted = ms.clone();
        Arrays.sort(sorted);
        double average = Arrays.stream(ms)
            .average().orElse(0);

        System.out.printf("average %.0f ms%n", average);
        for (int p : new int[] {50, 95, 99})
            System.out.println("p" + p + "   "
                + pct(sorted, p / 100.0) + " ms");
    }
}
```

```output
average 224 ms
p50   184 ms
p95   189 ms
p99   1500 ms
```

```notes
6 = "It is the exact percentile because we have every reading. Prometheus only has buckets and estimates."
20 = "3 slow ones in 100 raise the average by only 40 ms. The p99 shows 1.5 s."
```

## incidente-prometheus.log

{{quiz:c3-incident-1}}

# Wiring it into Spring Boot without losing the trace

- An Observation gives me a timer and a span at once; what has many values goes as highCardinality, only on the span.
- Boot's default keeps 10% of traces, decided at the head: an error may be left out.
- To keep every error, I send 100% to the Collector and do tail sampling.

## ideia.md

```md
# Observation: a timer and a span at once
- In Spring Boot 3, an **Observation** becomes a timer and a span. `lowCardinality` becomes a tag on the metric and on the span. `highCardinality` goes only to the span.
- Micrometer Tracing bridges to **OpenTelemetry**, which exports over OTLP to a **Collector**. Switching to Jaeger, Tempo or Datadog doesn't touch the code.
- traceId and spanId enter the MDC by themselves. With `logging.structured.format.console=ecs` (Boot 3.4+), the log comes out as JSON (JavaScript Object Notation) in the ECS (Elastic Common Schema) format, and the trace id becomes a field.
- Boot keeps **10%** of traces, decided at the start, without knowing whether it will error.
```

```notes
3 = "Dependencies: micrometer-tracing-bridge-otel and opentelemetry-exporter-otlp."
5 = "The alternative is tail sampling: the service sends everything and the Collector decides after seeing the whole trace."
```

```panel
kind = "table"
title = "Properties that matter"
header = ["Property", "What for"]
rows = [
  ["`management.endpoints.web.exposure.include`", "exposes `/actuator/prometheus`"],
  ["`management.tracing.sampling.probability`", "fraction kept (default 0.1)"],
  ["`management.otlp.tracing.endpoint`", "where the OTLP goes (the Collector)"],
  ["`logging.structured.format.console`", "log as JSON (Boot 3.4+)"],
]
```

## incidente-sem-trace.log

{{quiz:c4-incident-1}}

## armadilha.java

{{quiz:c4-trap-1}}

# Going deeper: what the interviewer digs into

- Prometheus's p99 is estimated inside the bucket: I alert on the fraction above an SLO threshold.
- Without rate the quantile looks since boot; without sum by le it doesn't sum instances.
- Tail sampling needs the whole trace in one Collector: I route by trace id first.

## incidente-painel.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# From the alert to the request, and keeping every error
- Prometheus's p99 is **estimated**: it interpolates inside the bucket. Put SLO (Service Level Objective) thresholds at 300ms and 2s and alert on the fraction above the threshold: it is an exact count.
- **Exemplars**: the bucket stores the trace id of a request that fell into it, and Grafana shows points that open the trace. They require a feature flag and OpenMetrics scraping.
- **Tail sampling**: the services follow the traceparent (parent-based sampler) and the Collector decides after seeing the whole trace: errors, over 1 s, 5% of the rest.
- All the spans of a trace must reach the same Collector: the 1st layer routes by trace id, the 2nd samples.
```

```notes
5 = "Round robin would scatter a trace's spans, and each replica would decide on pieces."
```

```panel
kind = "flow"
title = "Tail sampling"
steps = [
  "services (parent-based, 100%)",
  "Collector, layer 1",
  "Collector, layer 2",
  "Tempo or Jaeger",
]
```
