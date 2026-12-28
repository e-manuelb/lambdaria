+++
title = "The CLR, IL and the JIT"
npc = "Master Amadeu Lathe"
hello = [
  "A part leaves the forge rough and takes its final shape on the lathe, once you know where it will serve.",
  "Your code too: first it becomes IL, then machine code.",
]
after = "Good. Know when code is compiled, warm up before you measure, and publish native only after hearing the warnings."

[techniques.csharp-trim-check-before-native-aot]
name = "Native AOT only after a trimming check"
desc = "Before publishing with Native AOT, fix the trim and AOT warnings and test the published binary, not only `dotnet build`."

[techniques.csharp-warm-up-before-judging]
name = "Warm up before judging speed"
desc = "Let the code run many times before you measure it, so tiered compilation reaches the optimized version."

[techniques.csharp-ready-to-run-for-cold-start]
name = "ReadyToRun for a faster start"
desc = "Publish with ReadyToRun to ship machine code next to the IL, so the JIT does less work at startup."
+++

# From C# to the machine

- The compiler emits IL.
- The JIT compiles at run time.
- Each method, the first time.

## idea.md

```md
# From C# to the machine
- The C# compiler does not emit processor code. It emits **IL** (intermediate language) and metadata, inside a `.dll`.
- The **CLR** is the runtime that loads that file. The **JIT** (just-in-time) compiler turns IL into machine code at run time.
- In general, a method is compiled only when it is first called. The generated code is reused afterwards.
- The machine that runs decides the final code: the JIT knows the processor in front of it.
- In IL, `ldarg.0` pushes the first argument and `ldarg.1` the second.
- An IL disassembler shows what the compiler produced.
- See the .NET docs, "Managed execution process".
- Compare: Lambdaria's server, in Rust, is compiled ahead of time, with `cargo build --release` in `crates/server/Dockerfile`. The Java track's `java-code-to-jvm` master takes a path close to C#'s: bytecode first, JIT at run time.
```

```notes
2 = "Before running, only IL."
```

## FirstCall.cs

```csharp
using System.Runtime;

static long Compiled() => JitInfo.GetCompiledMethodCount(currentThread: true);
static int Twice(int value) => value + value;

Compiled();
long start = Compiled();
int first = Twice(4);
long afterFirst = Compiled();
int second = Twice(5);
long afterSecond = Compiled();

Console.WriteLine($"results: {first} {second}");
Console.WriteLine($"first call compiled something: {afterFirst > start}");
Console.WriteLine($"second call compiled something: {afterSecond > afterFirst}");
```

```output
results: 8 10
first call compiled something: True
second call compiled something: False
```

```notes
3 = "Counts what the JIT compiled on this thread."
8 = "First time: the JIT goes to work."
10 = "The code is already there."
```

## twice.il.txt

```text
// static int Twice(int value) => value + value;
IL_0000: ldarg.0
IL_0001: ldarg.0
IL_0002: add
IL_0003: ret
```

```notes
2 = "Pushes argument 0."
4 = "Adds the two values on top of the stack."
```

# Tiered compilation

- First fast, then good.
- Measuring early misleads.
- The profile guides optimization.

## idea.md

```md
# Tiered compilation
- The first time, the JIT produces code quickly, with few optimizations (tier 0), so the program starts soon.
- A method called many times (30 or more) is recompiled in the background, now optimized (tier 1).
- A long loop can switch versions in the middle of its run (on-stack replacement).
- **Dynamic PGO:** the first tier records which types and paths show up, and the optimized version bets on the common ones.
- That is why the first calls are slower. A measurement taken there measures the JIT too.
- `DOTNET_TieredCompilation=0` turns tiers off: every method is optimized the first time, and startup costs more.
- See the .NET docs, "Tiered compilation".
```

```notes
5 = "Cold code is not the final code."
```

## Warmup.cs

```csharp
var setting = Environment.GetEnvironmentVariable("DOTNET_TieredCompilation") ?? "(not set)";
Console.WriteLine($"DOTNET_TieredCompilation: {setting}");

long warmup = 0;
for (var i = 0; i < 1_000; i++)
{
    warmup += Score(i);
}

long measured = 0;
for (var i = 0; i < 100_000; i++)
{
    measured += Score(i);
}

Console.WriteLine($"warm-up total: {warmup}");
Console.WriteLine($"measured total: {measured}");

static long Score(int number) => number * 31L % 97;
```

```output
DOTNET_TieredCompilation: 0
warm-up total: 48017
measured total: 4800040
```

```notes
5 = "Warm-up: kept out of the timing."
11 = "This is the part you would time."
```

## incident-measurement.log

{{quiz:c2-incident-1}}

# ReadyToRun and Native AOT

- Compiling ahead shortens startup.
- Native AOT has no JIT.
- Trimming code takes care.

## idea.md

```md
# ReadyToRun and Native AOT
- **ReadyToRun** puts machine code in the `.dll`, next to the IL. The JIT stays and the file grows.
- **Native AOT** builds a native executable, with no JIT or .NET install.
- AOT cuts code that looks unused (**trimming**). Reflection over types the compiler cannot see may fail.
- `IL2xxx` (trimming) and `IL3xxx` (AOT) warnings point at those places. `[DynamicallyAccessedMembers]` tells the trimmer which members to keep.
- `JsonSerializerContext` generates JSON serialization at build time, without reflection.
- A file-based app (`dotnet run App.cs`) has `PublishAot` turned on.
- .NET docs: "ReadyToRun deployment overview" and "Native AOT deployment overview".
```

```notes
4 = "What is not seen may vanish."
```

## Shop.csproj

```xml
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net11.0</TargetFramework>
    <PublishReadyToRun>true</PublishReadyToRun>
    <RuntimeIdentifier>linux-x64</RuntimeIdentifier>
  </PropertyGroup>
</Project>
```

```notes
5 = "Machine code next to the IL."
6 = "Native code is for one target."
```

## publish.sh

```bash
# ReadyToRun
dotnet publish -c Release -r linux-x64 -p:PublishReadyToRun=true
# Native AOT
dotnet publish -c Release -r linux-x64 -p:PublishAot=true
```

```notes
4 = "Read the IL warnings and run the binary."
```

## trap-refund.cs

{{quiz:c3-trap-1}}

## incident-startup.log

{{quiz:c3-incident-1}}

## incident-exporter.log

{{quiz:c3-incident-2}}

# Async inside the runtime

- The default is a state machine.
- Runtime-async is opt-in.
- It changes stacks and allocations.

## idea.md

```md
# Async inside the runtime
- With no option set, the C# compiler rewrites each `async` method as a **state machine** in IL.
- .NET 11 has **runtime-async**: the runtime itself suspends and resumes the method. The IL stays close to an ordinary method.
- In your project it is opt-in: `<Features>runtime-async=on</Features>`.
- The `await` call and the `Task` types look the same in the source code.
- The stack of a resumed method loses the `AsyncStateMachineBox` frames, and there are fewer objects per suspension.
- Count allocations in your own case before promising a gain.
- See the .NET docs, "What's new in the .NET 11 runtime".
```

```notes
3 = "Without it, nothing changes."
```

## Machine.cs

```csharp
using System.Reflection;
using System.Runtime.CompilerServices;

var method = ((Func<Task<int>>)Total).Method;
var machine = method.GetCustomAttribute<AsyncStateMachineAttribute>();

Console.WriteLine($"compiler state machine: {machine is not null}");
Console.WriteLine($"total: {await Total()}");

static async Task<int> Total()
{
    await Task.Yield();
    return 42;
}
```

```output
compiler state machine: True
total: 42
```

```notes
5 = "The attribute marks the rewritten method."
```

## stacks.txt

```text
// stack after an await, default build
at Program.<<Main>$>g__Inner|0_0()
at ...AsyncTaskMethodBuilder`1.AsyncStateMachineBox`1.MoveNext(...)
at System.Threading.Tasks.Task.RunContinuations(Object continuationObject)

// same program with runtime-async=on
at Program.<<Main>$>g__Inner|0_0()
at System.Threading.Tasks.Task.RunContinuations(Object continuationObject)
```

```notes
3 = "A frame from the state machine."
```

# Extra: loading assemblies

- A context groups assemblies.
- Some can leave memory.
- References hold the context.

## idea.md

```md
# Loading assemblies
- An **assembly** is a loaded `.dll`, with its types. The runtime loads it inside an `AssemblyLoadContext`.
- The app and its libraries live in the `Default` context, which lasts as long as the process.
- A context with `isCollectible: true` is meant for plugins: call `Unload()` when you are done.
- Unloading is cooperative: it happens later, once nothing references types, objects or threads of the context.
- The same file loaded in two contexts gives two different types.
- Native AOT cannot load new assemblies at run time.
- See the .NET docs, "Understanding AssemblyLoadContext".
```

```notes
4 = "Unload is a request, not a cut."
```

## Contexts.cs

```csharp
using System.Runtime.Loader;

var plugins = new AssemblyLoadContext("plugins", isCollectible: true);

Console.WriteLine($"default context: {AssemblyLoadContext.Default.Name}");
Console.WriteLine($"new context: {plugins.Name}");
Console.WriteLine($"collectible: {plugins.IsCollectible}");
Console.WriteLine($"assemblies in it: {plugins.Assemblies.Count()}");
plugins.Unload();
```

```output
default context: Default
new context: plugins
collectible: True
assemblies in it: 0
```

```notes
3 = "A separate context you can drop."
9 = "Asks for the unload."
```
