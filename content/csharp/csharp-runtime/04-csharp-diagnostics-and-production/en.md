+++
title = "Diagnostics and production"
npc = "Master Guiomar Watch"
hello = [
  "Out there, no debugger is waiting for you.",
  "Measure, watch, and know how to stop without losing what was on its way.",
]
after = "Good watch. Now the system tells what it is doing."

[techniques.csharp-benchmark-with-benchmarkdotnet]
name = "Benchmark with BenchmarkDotNet"
desc = "A number with an error margin, taken from a Release build, before choosing the code."

[techniques.csharp-emit-metrics-and-traces]
name = "Emit metrics and traces"
desc = "Counters say how much, traces say which way, without a new tag value per request."

[techniques.csharp-drain-before-shutdown]
name = "Drain before shutting down"
desc = "Stop accepting, finish what started, and leave before the deadline runs out."
+++

# Measure, do not guess

- One stopwatch misleads.
- Measure in Release.
- Read the error.

## idea.md

```md
# Measuring
- The first call pays for JIT compilation: a `Stopwatch` used once measures that too.
- BenchmarkDotNet repeats, warms up and works out the margin. Run it with `dotnet run -c Release`.
- `[GlobalSetup]` prepares data outside the measured method.
- `[MemoryDiagnoser]` shows how much is allocated.
- Return the result, so the JIT does not throw the work away.
- Read `Mean` together with `Error`.
- Compare: the `.wasm` size step of `.github/workflows/ci.yml` (ADR 037), the same habit of measuring what ships.
- See the BenchmarkDotNet documentation.
```

```notes
3 = "Without Release, the number means little."
```

## setup.sh

```bash
dotnet add package BenchmarkDotNet --version 0.16.0-preview.2
dotnet run -c Release
```

```notes
1 = "A version that runs on .NET 11."
```

## JoinBenchmarks.cs

```csharp
using System.Text;
using BenchmarkDotNet.Attributes;
using BenchmarkDotNet.Running;

BenchmarkRunner.Run<JoinBenchmarks>();

[MemoryDiagnoser]
public class JoinBenchmarks
{
    private string[] _words = [];

    [GlobalSetup]
    public void Prepare() => _words = Enumerable.Repeat("crate", 100).ToArray();

    [Benchmark(Baseline = true)]
    public string Concatenation()
    {
        var text = "";
        foreach (var word in _words)
        {
            text += word;
        }

        return text;
    }

    [Benchmark]
    public string Builder()
    {
        var builder = new StringBuilder();
        foreach (var word in _words)
        {
            builder.Append(word);
        }

        return builder.ToString();
    }
}
```

```notes
12 = "Outside the measure."
15 = "The others are compared with this one."
```

## result.txt

```text
| Method        | Mean       | Error    | StdDev   | Ratio | Gen0   | Gen1   | Allocated | Alloc Ratio |
| Concatenation | 2,481.4 ns | 49.10 ns | 41.00 ns |  1.00 | 6.3324 | 0.0153 |  51.73 KB |        1.00 |
| Builder       |   316.5 ns |  2.27 ns |  2.02 ns |  0.13 | 0.2961 | 0.0005 |   2.42 KB |        0.05 |
```

```notes
3 = "About an eighth of the time."
```

## trap-parsing.cs

{{quiz:c1-trap-1}}

## incident-stopwatch.log

{{quiz:c1-incident-1}}

# Look inside a running process

- Counters show.
- A trace points.
- A dump freezes.

## idea.md

```md
# Tools
- `dotnet-counters` reads the runtime numbers: `monitor` shows them live, `collect` writes a file.
- `dotnet-trace` records what the process did, to see where the time went.
- `dotnet-dump` keeps the memory and threads of one instant; good for a stuck process.
- Install with `dotnet tool install --global` and the tool name.
- See the .NET docs, "dotnet-counters" and "dotnet-trace".
```

## commands.sh

```bash
dotnet-counters ps
dotnet-counters collect --process-id 4131 --format csv -o night.csv --duration 00:00:05 --counters System.Runtime
dotnet-trace collect --process-id 4131
dotnet-dump collect --process-id 4131
```

```notes
1 = "Lists the processes."
2 = "4131 stands for the process id."
```

## night.csv

```text
Timestamp,Provider,Counter Name,Counter Type,Mean/Increment
12/28/2026 01:30:48,System.Runtime,dotnet.thread_pool.thread.count ({thread}),Metric,2
12/28/2026 01:30:48,System.Runtime,dotnet.thread_pool.queue.length ({work_item}),Metric,0
12/28/2026 01:30:48,System.Runtime,dotnet.gc.heap.total_allocated (By / 1 sec),Rate,37917304
12/28/2026 01:30:48,System.Runtime,dotnet.gc.collections ({collection} / 1 sec)[gc.heap.generation=gen0],Rate,4
12/28/2026 01:30:48,System.Runtime,dotnet.process.memory.working_set (By),Metric,59850752
```

```notes
4 = "Bytes allocated per second."
```

## stuck.txt

```text
// excerpt of a dump on Linux, with columns and frames cut
$ dotnet-dump analyze core
> syncblk
MonitorHeld Recursion  Owning Thread Info  SyncBlock Owner
          1         1  98   6              System.Object
> clrstack -all
OS Thread Id: 0x98
System.Threading.Thread.Sleep(Int32)
Program+<>c__DisplayClass0_0.<<Main>$>b__1() [Stuck.cs @ 4]
OS Thread Id: 0x99
System.Threading.Monitor.Enter(System.Object)
Program.<<Main>$>g__Charge|0_0(System.Object) [Stuck.cs @ 11]
OS Thread Id: 0x9a
System.Threading.Monitor.Enter(System.Object)
Program.<<Main>$>g__Charge|0_0(System.Object) [Stuck.cs @ 11]
```

```notes
5 = "One thread holds the lock."
12 = "Another waits to get in."
```

## incident-statement.log

{{quiz:c2-incident-1}}

# Metrics and traces

- A counter adds.
- A trace follows.
- Tags cost.

## idea.md

```md
# Signals
- A `Meter` creates the instruments. A `Counter` only adds; an `UpDownCounter` goes up and down.
- `CreateObservableGauge` asks for the current value when someone collects, such as the number of open connections.
- `ActivitySource` opens a piece of a trace. With nobody listening, `StartActivity` returns `null`.
- Each combination of tag values becomes a series: keep the values few.
- OpenTelemetry collects these signals and sends them on.
- See the .NET docs, "Creating metrics".
```

## Meters.cs

```csharp
using System.Diagnostics;
using System.Diagnostics.Metrics;

var meter = new Meter("Shop.Orders");
var orders = meter.CreateCounter<int>("orders.placed");
var placed = 0;

using var reader = new MeterListener();
reader.InstrumentPublished = (instrument, listener) =>
{
    if (instrument.Meter.Name == "Shop.Orders")
    {
        listener.EnableMeasurementEvents(instrument);
    }
};
reader.SetMeasurementEventCallback<int>((instrument, value, tags, state) => placed += value);
reader.Start();

var source = new ActivitySource("Shop.Orders");
var spans = new List<string>();
using var spy = new ActivityListener
{
    ShouldListenTo = origin => origin.Name == "Shop.Orders",
    Sample = (ref ActivityCreationOptions<ActivityContext> _) => ActivitySamplingResult.AllData,
    ActivityStopped = activity => spans.Add(activity.OperationName),
};
ActivitySource.AddActivityListener(spy);

for (var id = 1; id <= 3; id++)
{
    using var span = source.StartActivity("charge");
    span?.SetTag("order.id", id);
    orders.Add(1, new KeyValuePair<string, object?>("method", "pix"));
}

Console.WriteLine($"orders {placed}");
Console.WriteLine($"spans {spans.Count}");
```

```output
orders 3
spans 3
```

```notes
32 = "`?.` covers the case with no listener."
```

## incident-dashboard.log

{{quiz:c3-incident-1}}

# Health and a clean stop

- Alive is not ready.
- Finish what started.
- Respect the deadline.

## idea.md

```md
# Health and shutdown
- There are two questions: does the process respond? Can it take requests?
- The liveness answer should not depend on the database.
- On `SIGTERM` the host stops accepting and waits for work in progress, up to `HostOptions.ShutdownTimeout` (30 s by default).
- `docker stop` waits 10 s by default before killing.
- The signal must reach the app: use the list form of `ENTRYPOINT`.
- In a shell script, `exec` puts the next program in the place of the shell.
- See the .NET docs, "Health checks in ASP.NET Core".
```

## Health.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using Microsoft.AspNetCore.Diagnostics.HealthChecks;
using Microsoft.AspNetCore.TestHost;
using Microsoft.Extensions.Diagnostics.HealthChecks;

var builder = WebApplication.CreateBuilder(args);
builder.Logging.ClearProviders();
builder.WebHost.UseTestServer();
builder.Services.AddHealthChecks()
    .AddCheck("database", () => HealthCheckResult.Unhealthy(), tags: ["ready"]);
var app = builder.Build();

app.MapHealthChecks("/health/live", new HealthCheckOptions { Predicate = _ => false });
app.MapHealthChecks("/health/ready", new HealthCheckOptions
{
    Predicate = check => check.Tags.Contains("ready"),
});

await app.StartAsync();
var client = app.GetTestClient();
foreach (var path in new[] { "/health/live", "/health/ready" })
{
    var reply = await client.GetAsync(path);
    Console.WriteLine($"{path} {(int)reply.StatusCode}");
}

await app.StopAsync();
```

```output
/health/live 200
/health/ready 503
```

```notes
2 = "The game already pins the version. On your machine, write `#:package Microsoft.AspNetCore.TestHost@11.0.1`."
14 = "No check: it only shows the app answers."
```

## Drain.cs

```csharp
using System.Threading.Channels;

var jobs = Channel.CreateUnbounded<int>();
var done = 0;
var worker = Task.Run(async () =>
{
    await foreach (var job in jobs.Reader.ReadAllAsync())
    {
        await Task.Delay(10);
        done++;
    }
});

for (var job = 1; job <= 5; job++)
{
    jobs.Writer.TryWrite(job);
}

jobs.Writer.Complete();
await worker;
Console.WriteLine($"done {done} of 5");
```

```output
done 5 of 5
```

```notes
19 = "Nothing new comes in; the rest gets done."
```

## Dockerfile

```text
FROM mcr.microsoft.com/dotnet/aspnet:11.0
WORKDIR /app
COPY publish/ .
ENTRYPOINT ["dotnet", "Shop.dll"]
```

```notes
4 = "List form: the app receives the signal."
```

## incident-deploy.log

{{quiz:c4-incident-1}}

# Extra: exporting and comparing

- Export the signals.
- Count the comparisons.
- Index first.

## idea.md

```md
# More
- An OpenTelemetry exporter takes metrics and traces to a collector, over OTLP.
- Searching a list compares item by item; a `HashSet` goes by the hash.
- `ToDictionary` builds an index by key before a loop of searches.
- See the .NET docs, "Add distributed tracing instrumentation".
```

## Lookups.cs

```csharp
var ids = Enumerable.Range(1, 1000).ToList();
var counter = new Counting();
var index = new HashSet<int>(ids, counter);

counter.Calls = 0;
ids.Contains(1000, counter);
Console.WriteLine($"list {counter.Calls}");

counter.Calls = 0;
index.Contains(1000);
Console.WriteLine($"set {counter.Calls}");

class Counting : IEqualityComparer<int>
{
    public int Calls;

    public bool Equals(int left, int right)
    {
        Calls++;
        return left == right;
    }

    public int GetHashCode(int value) => value;
}
```

```output
list 1000
set 1
```

```notes
6 = "The last item is the list's worst case."
```
