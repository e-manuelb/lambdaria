+++
title = "Exceptions"
npc = "Master Ivo Netting"
hello = [
  "When something breaks, the program does not guess. It jumps to whoever promised to answer.",
  "Promise only what you can keep. A catch that hides a failure is a lie told to the next shift.",
]
after = "Good. Catch what you can handle, keep the trail and the cause, and refuse bad input at the door."

[techniques.csharp-catch-only-what-you-can-handle]
name = "Catch only what you can handle"
desc = "Name the exception you know how to answer and let the rest travel up."

[techniques.csharp-throw-keeps-the-stack-trace]
name = "throw; keeps the stack trace"
desc = "To pass an exception on, write `throw;`. `throw ex;` restarts the trail at your line."

[techniques.csharp-when-filter-instead-of-rethrow]
name = "A when filter instead of catch and rethrow"
desc = "Decide in the `catch` header whether the block applies. What fails the test keeps flying untouched."

[techniques.csharp-keep-the-inner-exception]
name = "Keep the inner exception"
desc = "When you wrap an error, hand the original to the new exception's constructor."

[techniques.csharp-guard-clauses-at-the-public-edge]
name = "Guard clauses at the public edge"
desc = "Check arguments first, before any state changes, with the `ThrowIf` helpers."
+++

# Throw and catch

- `throw` leaves the current line at once.
- `catch` receives it; `finally` always closes.
- Nobody catches: the program dies.

## ideia.md

```md
# Throw and catch
- `throw new InvalidOperationException("...")` stops the method and searches the callers for a matching `catch`.
- The `finally` block runs whether the `try` ends normally, by `return` or by an exception that someone catches.
- With no `catch` anywhere, the runtime prints `Unhandled exception.`, the stack trace and ends with exit code 134 on Linux and macOS.
- The stack trace lists the methods from the throw up to the start.
- See the .NET docs, "Exceptions and exception handling".
- Compare: in the Rust track, the master "Panic or Result"; in the Java track, the master "Exceptions".
```

```notes
2 = "A `catch` of the right type receives it."
3 = "`finally` is for what must happen anyway."
```

## Locker.cs

```csharp
try
{
    Console.WriteLine("open locker");
    Take(0);
    Console.WriteLine("close locker");
}
catch (InvalidOperationException problem)
{
    Console.WriteLine(problem.Message);
}
finally
{
    Console.WriteLine("lights off");
}

static void Take(int keys)
{
    if (keys == 0)
    {
        throw new InvalidOperationException("no key left");
    }
}
```

```output
open locker
no key left
lights off
```

```notes
5 = "Skipped: the exception left the block first."
20 = "The method ends here."
```

## Alarm.cs

```csharp
Ring(0);

static void Ring(int minutes)
{
    if (minutes == 0)
    {
        throw new InvalidOperationException("no time set");
    }
}
```

```output
Unhandled exception. System.InvalidOperationException: no time set
   at Program.<<Main>$>g__Ring|0_0(Int32 minutes) in Alarm.cs:line 7
   at Program.<Main>$(String[] args) in Alarm.cs:line 1
```

```notes
1 = "Nothing catches it."
```

# Types and filters

- Catch by type, specific first.
- `when` adds a condition to a `catch`.
- What matches no `catch` keeps going.

## ideia.md

```md
# Types and filters
- Every exception derives from `Exception`; `ArgumentException`, `InvalidOperationException` and `IOException` are common branches.
- The clauses are tried top to bottom and the first that matches runs.
- `catch (T e) when (condition)` runs the block only when the condition is true; otherwise the search continues.
- The filter is checked before the stack unwinds, so the trail is still whole.
- Catch only what you can actually answer.
- See the .NET docs, "Exception-handling statements".
```

```notes
3 = "The order of the clauses matters."
4 = "No rethrow needed."
```

## Reading.cs

```csharp
foreach (var text in new[] { "12", "x1", "99999999999" })
{
    try
    {
        Console.WriteLine(int.Parse(text));
    }
    catch (FormatException)
    {
        Console.WriteLine("not a number");
    }
    catch (OverflowException)
    {
        Console.WriteLine("too big");
    }
}
```

```output
12
not a number
too big
```

```notes
7 = "One clause per known failure."
```

## Filter.cs

```csharp
foreach (var file in new[] { "notes.tmp", "ledger.db" })
{
    try
    {
        throw new IOException(file);
    }
    catch (IOException e) when (e.Message.EndsWith(".tmp"))
    {
        Console.WriteLine($"skip {e.Message}");
    }
    catch (IOException e)
    {
        Console.WriteLine($"report {e.Message}");
    }
}
```

```output
skip notes.tmp
report ledger.db
```

```notes
7 = "The condition decides if this clause applies."
```

## incident-queue.log

{{quiz:c2-incident-1}}

## trap-sensors.cs

{{quiz:c2-trap-1}}

# Passing it on

- `throw;` keeps the trail.
- `throw ex;` starts a new one.
- Wrapping adds meaning, and keeps the cause.

## ideia.md

```md
# Passing it on
- Inside a `catch`, `throw;` sends the same exception on with its stack trace.
- `throw e;` treats it as new at that line, and the original method vanishes from the trail.
- The analyzer warns about that line (CA2200). The example turns the warning off to show the effect.
- To add context, throw a new exception and pass the old one as the second argument: it becomes `InnerException`.
- Whoever reads the log sees both.
- See the .NET docs, "Creating and throwing exceptions".
```

```notes
2 = "The same exception, the same trail."
4 = "The original stays reachable."
```

## Rethrow.cs

```csharp
#pragma warning disable CA2200
Show(() => Depot.Forward());
Show(() => Depot.Restart());

static void Show(Action action)
{
    try
    {
        action();
    }
    catch (IOException e)
    {
        var first = e.StackTrace!.Split('\n')[0].Trim();
        Console.WriteLine(first.Split(" in ")[0]);
    }
}

static class Depot
{
    static void Read() => throw new IOException("disk");

    public static void Forward()
    {
        try { Read(); }
        catch (IOException) { throw; }
    }

    public static void Restart()
    {
        try { Read(); }
        catch (IOException e) { throw e; }
    }
}
```

```output
at Depot.Read()
at Depot.Restart()
```

```notes
25 = "The trail still starts in `Read`."
31 = "The trail starts again here."
```

## Wrap.cs

```csharp
try
{
    Load();
}
catch (InvalidOperationException e)
{
    Console.WriteLine(e.Message);
    Console.WriteLine(e.InnerException?.Message);
}

static void Load()
{
    try
    {
        throw new FormatException("line 3 is not a number");
    }
    catch (FormatException cause)
    {
        throw new InvalidOperationException("cannot load prices", cause);
    }
}
```

```output
cannot load prices
line 3 is not a number
```

```notes
19 = "The cause travels inside."
```

## incident-checkout.log

{{quiz:c3-incident-1}}

# Your own exceptions and guards

- A class of your own names the failure.
- Guards refuse bad arguments first.
- `ThrowIf` helpers write the message.

## ideia.md

```md
# Your own exceptions and guards
- A custom exception derives from `Exception` and carries the data the handler needs, such as an id.
- A guard checks an argument at the start of a public method, before anything changes.
- `ArgumentNullException.ThrowIfNull(x)` and `ArgumentException.ThrowIfNullOrEmpty(s)` name the argument for you.
- `ArgumentOutOfRangeException.ThrowIfNegative(n)` rejects values below zero.
- See the .NET docs, "Best practices for exceptions".
```

```notes
2 = "The type says what went wrong."
3 = "Refuse early, before changing anything."
```

## Seats.cs

```csharp
try
{
    Book(3, 5);
}
catch (SoldOutException e)
{
    Console.WriteLine($"{e.Message}: {e.Free} left");
}

static void Book(int free, int wanted)
{
    if (wanted > free)
    {
        throw new SoldOutException(free);
    }
}

class SoldOutException(int free) : Exception("not enough seats")
{
    public int Free => free;
}
```

```output
not enough seats: 3 left
```

```notes
18 = "The base class takes the message."
20 = "Data for whoever catches it."
```

## Guards.cs

```csharp
string?[] names = ["Ana", null];
foreach (var name in names)
{
    try
    {
        Greet(name);
    }
    catch (ArgumentException e)
    {
        Console.WriteLine($"{e.GetType().Name}: {e.ParamName}");
    }
}

static void Greet(string? name)
{
    ArgumentException.ThrowIfNullOrEmpty(name);
    Console.WriteLine($"hello, {name}");
}
```

```output
hello, Ana
ArgumentNullException: name
```

```notes
16 = "A null and an empty text are refused here."
```

## incident-settings.log

{{quiz:c4-incident-1}}

# Extra: cost and rethrowing later

- A throw costs far more than a return.
- Keep exceptions for the unusual.
- `ExceptionDispatchInfo` carries a trail.

## ideia.md

```md
# Extra: cost and rethrowing later
- Creating and unwinding an exception collects a stack trace, so it is much slower than returning a value. Do not use one for an everyday answer.
- `ExceptionDispatchInfo.Capture(e)` keeps an exception to be thrown later.
- Calling `Throw()` on it raises the same object and keeps the earlier trail.
- See the .NET docs, "ExceptionDispatchInfo class".
```

```notes
2 = "A lookup that often fails should not throw."
```

## Later.cs

```csharp
using System.Runtime.ExceptionServices;

ExceptionDispatchInfo? saved = null;
try
{
    Weigh();
}
catch (InvalidOperationException e)
{
    saved = ExceptionDispatchInfo.Capture(e);
}

Console.WriteLine("scales cleaned");
try
{
    saved?.Throw();
}
catch (InvalidOperationException e)
{
    Console.WriteLine(e.StackTrace!.Contains("Weigh"));
}

static void Weigh() => throw new InvalidOperationException("scale off");
```

```output
scales cleaned
True
```

```notes
10 = "Store it instead of handling it."
16 = "The same object, with its earlier trail."
```
