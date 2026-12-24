+++
title = "Disposal and cleanup"
npc = "Master Lia Latch"
hello = [
  "Memory has a collector. Files, sockets and connections only have you.",
  "Borrow it, and write down on the same line when it goes back.",
]
after = "Good. `using` next to the acquisition, `await using` when closing is async, and a `Dispose` that never throws."

[techniques.csharp-using-right-after-acquiring]
name = "using right after acquiring"
desc = "Declare the resource with `using` on the line that opens it, so every way out closes it."

[techniques.csharp-await-using-for-async-resources]
name = "await using for async resources"
desc = "When a type implements `IAsyncDisposable`, `await using` lets it finish its work without blocking."

[techniques.csharp-never-throw-from-dispose]
name = "Never throw from Dispose"
desc = "A `Dispose` that throws replaces the error already in flight. Keep it safe, even when called twice."
+++

# using

- `IDisposable` has one method: `Dispose`.
- `using` calls it on the way out.
- Several resources close in reverse order.

## ideia.md

```md
# using
- A type that holds something the collector cannot release implements `IDisposable`.
- `using (var x = ...) { }` calls `Dispose` when the block ends, even by an exception.
- `using var x = ...;` (C# 8) disposes at the end of the enclosing scope.
- Declarations are disposed in reverse order of creation.
- See the .NET docs, "using statement".
- Compare: in the Rust track, the master "Smart Pointers" shows `Drop`; in the Java track, the technique "try-with-resources".
```

```notes
3 = "The statement form names its scope."
4 = "The declaration form lasts as long as the scope."
```

## Kitchen.cs

```csharp
using var oven = new Tool("oven");
using var pan = new Tool("pan");
Console.WriteLine("cooking");

class Tool(string name) : IDisposable
{
    public void Dispose() => Console.WriteLine($"put away {name}");
}
```

```output
cooking
put away pan
put away oven
```

```notes
1 = "Closed at the end of the file's code."
7 = "Called for you."
```

## Block.cs

```csharp
using (var door = new Door())
{
    Console.WriteLine("inside");
}

Console.WriteLine("outside");

class Door : IDisposable
{
    public void Dispose() => Console.WriteLine("door shut");
}
```

```output
inside
door shut
outside
```

```notes
1 = "The scope is the block."
4 = "`Dispose` runs here."
```

## incident-catalog.log

{{quiz:c1-incident-1}}

# finally and Dispose

- `using` is a `try`/`finally` written for you.
- It runs even when the body throws.
- A throwing `Dispose` hides the first error.

## ideia.md

```md
# finally and Dispose
- `using` expands to `try { ... } finally { x?.Dispose(); }`.
- If the body throws and `Dispose` also throws, the second exception replaces the first: you only see the last one.
- So `Dispose` should not throw, and should be safe to call more than once.
- If closing can fail and the failure matters, give it a method of its own, such as `Commit`.
- See the .NET docs, "Implement a Dispose method".
```

```notes
3 = "The one that arrives last wins."
```

## Masked.cs

```csharp
try
{
    using var link = new Link();
    throw new TimeoutException("reply too slow");
}
catch (Exception e)
{
    Console.WriteLine(e.Message);
}

class Link : IDisposable
{
    public void Dispose() => throw new IOException("close failed");
}
```

```output
close failed
```

```notes
4 = "The real problem."
13 = "It takes the place of the first."
```

## Twice.cs

```csharp
var bell = new Bell();
bell.Dispose();
bell.Dispose();

class Bell : IDisposable
{
    private bool _closed;

    public void Dispose()
    {
        if (_closed)
        {
            return;
        }

        _closed = true;
        Console.WriteLine("bell stored");
    }
}
```

```output
bell stored
```

```notes
11 = "A second call does nothing."
```

## incident-upload.log

{{quiz:c2-incident-1}}

# await using

- Some cleanup has to wait.
- `IAsyncDisposable` offers `DisposeAsync`.
- `await using` awaits it.

## ideia.md

```md
# await using
- Closing a writer or a connection may need to send buffered data, which is input and output.
- `IAsyncDisposable` has `ValueTask DisposeAsync()`.
- `await using var x = ...;` awaits it at the end of the scope, without blocking a thread.
- A `StreamWriter` keeps text in a buffer and writes it when the buffer fills, on `Flush`, or when disposed.
- See the .NET docs, "Implement a DisposeAsync method".
```

```notes
3 = "No thread waits during the close."
```

## Journal.cs

```csharp
await Record();
Console.WriteLine(File.ReadAllText("journal.txt"));
File.Delete("journal.txt");

static async Task Record()
{
    await using var page = new StreamWriter("journal.txt");
    await page.WriteAsync("tide: high");
}
```

```output
tide: high
```

```notes
7 = "At the end of `Record`, the buffer reaches the file."
2 = "Read only after `Record` closed it."
```

## Session.cs

```csharp
await using (var session = new Session())
{
    Console.WriteLine("working");
}

class Session : IAsyncDisposable
{
    public async ValueTask DisposeAsync()
    {
        await Task.Yield();
        Console.WriteLine("session saved");
    }
}
```

```output
working
session saved
```

```notes
8 = "A cleanup that can `await`."
```

## trap-receipts.cs

{{quiz:c3-trap-1}}

## incident-statement.log

{{quiz:c3-incident-1}}

# Owning resources

- A class that owns a resource is disposable.
- `SafeHandle` wraps raw handles.
- Finalizers are rare.

## ideia.md

```md
# Owning resources
- If a class keeps a disposable field that it created, make the class `IDisposable` and dispose the field.
- `ObjectDisposedException.ThrowIf(flag, this)` refuses use after disposal.
- A `SafeHandle` wraps an operating system handle and releases it safely. Prefer it to writing a finalizer.
- A finalizer runs at an unknown time, so it is only a safety net for unmanaged things.
- See the .NET docs, "Cleaning up unmanaged resources".
```

```notes
2 = "Whoever creates it closes it."
4 = "Rarely needed in your code."
```

## Ledger.cs

```csharp
var ledger = new Ledger("ledger.txt");
ledger.Add("flour 2 kg");
ledger.Dispose();
try
{
    ledger.Add("salt");
}
catch (ObjectDisposedException)
{
    Console.WriteLine("already closed");
}

Console.Write(File.ReadAllText("ledger.txt"));
File.Delete("ledger.txt");

sealed class Ledger(string path) : IDisposable
{
    private readonly StreamWriter _writer = new(path);
    private bool _disposed;

    public void Add(string line)
    {
        ObjectDisposedException.ThrowIf(_disposed, this);
        _writer.WriteLine(line);
    }

    public void Dispose()
    {
        _writer.Dispose();
        _disposed = true;
    }
}
```

```output
already closed
flour 2 kg
```

```notes
18 = "Owned by this class."
29 = "Passed on to what it owns."
```

## Borrowed.cs

```csharp
using var shared = new MemoryStream();
new Report(shared).Print();
Console.WriteLine(shared.Length);

sealed class Report(Stream target)
{
    public void Print() => target.WriteByte(1);
}
```

```output
1
```

```notes
5 = "It received the stream, so it does not close it."
```

# Extra: loops and the collector

- The collector frees memory only.
- In a loop, close each turn.
- Put `using` inside, not around.

## ideia.md

```md
# Extra: loops and the collector
- The garbage collector reclaims memory. It does not promise when, and it does not know your files, sockets or database connections are waiting.
- A `using` inside a loop body closes the resource on every turn.
- A `using` around a loop keeps one resource for all of it, which suits a shared connection.
- See the .NET docs, "Cleaning up unmanaged resources".
```

```notes
2 = "Collection does not equal closing."
```

## Turns.cs

```csharp
foreach (var day in new[] { "mon", "tue" })
{
    using var stall = new Stall(day);
    Console.WriteLine($"sell {day}");
}

class Stall(string day) : IDisposable
{
    public void Dispose() => Console.WriteLine($"close {day}");
}
```

```output
sell mon
close mon
sell tue
close tue
```

```notes
3 = "A new one on each turn."
```

## incident-gateway.log

{{quiz:c5-incident-1}}
