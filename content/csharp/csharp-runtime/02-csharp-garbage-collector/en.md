+++
title = "The garbage collector"
npc = "Master Graça Broom"
hello = [
  "I sweep the shed every day, but only what no hand is holding.",
  "What you leave tied in a corner, I cannot carry away.",
]
after = "Good. Give the heap a limit, choose the collection mode and let go of what you no longer use."

[techniques.csharp-set-a-gc-heap-limit]
name = "Set a GC heap limit"
desc = "Tell the GC how much memory the heap may use, so that the rest of what runs under the same limit still fits."

[techniques.csharp-server-gc-for-throughput]
name = "Server GC for throughput services"
desc = "In a service that does a lot of work in parallel, turn server GC on: it collects with several threads and heaps."

[techniques.csharp-release-what-caches-and-events-hold]
name = "Release what caches and events hold"
desc = "Unsubscribe from events, bound your caches and use weak references when the data should not keep an object alive."
+++

# Generations

- New objects are generation 0.
- Survivors are promoted.
- Collecting less is cheap.

## idea.md

```md
# Generations
- The **GC** frees on its own the objects the program can no longer reach from its roots (variables, static fields, stacks).
- A new object starts in **generation 0**. If it survives a collection it moves to 1, and later to 2, the oldest (`GC.MaxGeneration`).
- Collecting generation 0 looks at little and is cheap. Collecting generation 2 is a full collection and includes the younger ones.
- The idea comes from a habit: nearly every object dies young.
- `GC.CollectionCount(n)` counts the collections of generation `n`. `GC.Collect` forces one, useful for learning, rare in production.
- See the .NET docs, "Fundamentals of garbage collection".
- Compare: the JVM's generational collector, in the `jvm-gc` master of the Java track.
```

```notes
4 = "Cheap because it is small."
```

## Generations.cs

```csharp
var invoice = new byte[100];

Console.WriteLine(GC.GetGeneration(invoice));
GC.Collect();
Console.WriteLine(GC.GetGeneration(invoice));
GC.Collect();
Console.WriteLine(GC.GetGeneration(invoice));
GC.Collect();
Console.WriteLine(GC.GetGeneration(invoice));

int young = GC.CollectionCount(0);
int full = GC.CollectionCount(2);
GC.Collect(0);
Console.WriteLine($"gen0 +{GC.CollectionCount(0) - young}, gen2 +{GC.CollectionCount(2) - full}");
GC.KeepAlive(invoice);
```

```output
0
1
2
2
gen0 +1, gen2 +0
```

```notes
4 = "Survived: moves up one."
13 = "Only generation 0 is collected."
15 = "Keeps the object alive up to here."
```

# Large objects

- 85,000 bytes is the cut.
- Large ones go to the LOH.
- The LOH goes with generation 2.

## idea.md

```md
# Large objects
- An object of **85,000 bytes or more** goes to the **LOH** (large object heap), not to generation 0.
- The LOH is collected together with generation 2: only in a full collection.
- To the GC, an object on the LOH shows up as generation 2.
- By default the LOH is not compacted, so allocating and dropping many large objects can leave holes.
- The size counts the bytes of the elements plus a small header. In an array the element type changes the math: a `long` or a `double` uses 8 bytes and a `char` uses 2.
- Reusing a large buffer usually beats creating one per request.
- See the .NET docs, "The large object heap on Windows systems" (it applies to every system).
```

```notes
5 = "No compaction means fragmentation."
```

## LargeObject.cs

```csharp
var small = new byte[84_000];
var large = new byte[85_000];

Console.WriteLine($"84,000 bytes: generation {GC.GetGeneration(small)}");
Console.WriteLine($"85,000 bytes: generation {GC.GetGeneration(large)}");
GC.KeepAlive(small);
GC.KeepAlive(large);
```

```output
84,000 bytes: generation 0
85,000 bytes: generation 2
```

```notes
1 = "Below the cut, header included."
2 = "On the LOH from birth."
```

# Modes and limits

- Workstation or server.
- The container limit counts.
- Variables are hexadecimal.

## idea.md

```md
# Modes and limits
- **Workstation GC** is the default of a console app: it collects with few threads, good for little memory.
- **Server GC** uses one heap per logical core and several collection threads. It gives more throughput and uses more memory. ASP.NET Core apps turn it on by default.
- **DATAS**, on by default for server GC since .NET 9, adjusts the number of heaps to the load.
- In a container with a memory limit, the GC by default uses at most 75% of it (or 20 MB, whichever is larger) for the heap.
- `DOTNET_GCHeapHardLimit` and `DOTNET_GCHeapHardLimitPercent` change that ceiling. In `DOTNET_` variables the number is read as **hexadecimal**.
- In `runtimeconfig.template.json` the number is decimal.
- See "Workstation and server garbage collection" and "Runtime configuration options for garbage collection".
```

```notes
6 = "One number, two systems."
```

## Limit.cs

```csharp
using System.Runtime;

var info = GC.GetGCMemoryInfo();
Console.WriteLine($"limit: {info.TotalAvailableMemoryBytes / (1024 * 1024)} MiB");
Console.WriteLine($"server GC: {GCSettings.IsServerGC}");
```

```output
limit: 64 MiB
server GC: False
```

```notes
3 = "What the GC may use."
```

## ServerMode.cs

```csharp
#:property ServerGarbageCollection=true
using System.Runtime;

Console.WriteLine($"server GC: {GCSettings.IsServerGC}");
```

```output
server GC: True
```

```notes
1 = "Turns server GC on in a file-based app."
```

## runtimeconfig.template.json

```json
{
  "configProperties": {
    "System.GC.Server": true,
    "System.GC.HeapHardLimitPercent": 60
  }
}
```

```notes
4 = "Here, 60 means sixty."
```

## incident-memory.log

{{quiz:c3-incident-1}}

## incident-queue.log

{{quiz:c3-incident-2}}

# Leaks with a GC

- Reachable is not collected.
- Events hold subscribers.
- A weak reference does not hold.

## idea.md

```md
# Leaks with a GC
- A GC language still leaks: an object that stays **reachable** is never freed, even if nobody uses it.
- An **event** keeps a reference to each subscriber. If the publisher lives long, the subscriber does too, until `-=`.
- A `static` field is a root: what a static collection keeps leaves only if somebody removes it. An active `Timer` also holds what its callback uses.
- `WeakReference<T>` points at an object without keeping it alive. `TryGetTarget` says whether it is still there.
- `ConditionalWeakTable<K, V>` attaches extra data to an object and does not stop the key from being collected.
- See the .NET docs, "Fundamentals of garbage collection" and "ConditionalWeakTable".
- Compare: `Weak` and `Rc` in the `rust-smart-pointers` master.
```

```notes
3 = "The publisher holds the listener."
```

## EventLeak.cs

```csharp
using System.Runtime.CompilerServices;

var clock = new Clock();
var forgotten = Open(clock, close: false);
var closed = Open(clock, close: true);
clock.Advance();

GC.Collect();
GC.WaitForPendingFinalizers();
GC.Collect();

Console.WriteLine($"never unsubscribed, alive: {forgotten.IsAlive}");
Console.WriteLine($"unsubscribed, alive: {closed.IsAlive}");
GC.KeepAlive(clock);

[MethodImpl(MethodImplOptions.NoInlining)]
static WeakReference Open(Clock clock, bool close)
{
    var panel = new Panel();
    clock.Tick += panel.Refresh;
    if (close)
    {
        clock.Tick -= panel.Refresh;
    }

    return new WeakReference(panel);
}

class Clock
{
    public event Action? Tick;

    public void Advance() => Tick?.Invoke();
}

class Panel
{
    public void Refresh() { }
}
```

```output
never unsubscribed, alive: True
unsubscribed, alive: False
```

```notes
12 = "The publisher still keeps the panel."
23 = "After -=, nobody holds it."
```

## trap-lookups.cs

{{quiz:c4-trap-1}}

## incident-sessions.log

{{quiz:c4-incident-1}}

# Extra: finalization

- A finalizer runs later.
- Dispose is immediate.
- Some regions have no GC.

## idea.md

```md
# Finalization
- A **finalizer** (`~Name()`) runs on its own thread, some time after the object becomes unreachable. There is no schedule.
- An object with a finalizer survives one more collection, which makes it costlier.
- Resources that are not memory, such as files and sockets, call for `IDisposable`: `Dispose` releases them when you call it.
- `GC.SuppressFinalize(this)` says the finalizer is no longer needed.
- `GC.TryStartNoGCRegion(bytes)` asks for no collection while the program allocates up to that total. It is for short, critical stretches.
- See the .NET docs, "Implement a Dispose method".
```

```notes
2 = "The GC picks the time, not you."
```

## Finalizer.cs

```csharp
using System.Runtime.CompilerServices;

Make();
GC.Collect();
GC.WaitForPendingFinalizers();
Console.WriteLine($"finalizers run: {Handle.Finalized}");

Console.WriteLine($"no-GC region: {GC.TryStartNoGCRegion(1_000_000)}");
GC.EndNoGCRegion();

[MethodImpl(MethodImplOptions.NoInlining)]
static void Make() => _ = new Handle();

class Handle
{
    public static int Finalized;

    ~Handle() => Finalized++;
}
```

```output
finalizers run: 1
no-GC region: True
```

```notes
5 = "Waits for the finalizer thread."
8 = "True if the request fits."
```
