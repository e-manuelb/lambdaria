+++
title = "Expected failures as values"
npc = "Master Noa Ledger"
hello = [
  "A wrong password is not a disaster. It is an answer.",
  "Put the answer in the return type, and the caller cannot pretend it never happened.",
]
after = "Good. Try for what often fails, a union when the reason matters, one log entry per failure and fields you can search."

[techniques.csharp-try-pattern-for-expected-failures]
name = "The Try pattern for expected failures"
desc = "Return `bool` and hand the value out, when failing is ordinary and needs no explanation."

[techniques.csharp-union-result-for-validation]
name = "A union result instead of an exception"
desc = "When the caller needs the reason, return a union of success and failure and let the `switch` cover both."

[techniques.csharp-handle-an-error-once]
name = "Handle an error once"
desc = "Each failure is logged by one layer or thrown onward, never both."

[techniques.csharp-structured-log-properties]
name = "Structured log properties"
desc = "Pass values as template arguments, not as glued text, so they can be searched."
+++

# The Try pattern

- `bool TryX(..., out T value)`.
- `false` is a normal answer.
- The model is `int.TryParse`.

## ideia.md

```md
# The Try pattern
- When failing is part of normal use, such as reading what a person typed, return `false` instead of throwing.
- The `out` value is only meaningful when the method returns `true`.
- `Dictionary.TryGetValue` and `int.TryParse` follow the same shape.
- Name it `TryX`, so callers know it does not throw for bad input.
- See the .NET docs, "Best practices for exceptions".
- Compare: in the Rust track, "Designing error types" and "The `?` operator and conversions"; in this game, `crates/content/src/error.rs` writes error enums by hand.
```

```notes
2 = "Return a flag for the ordinary miss."
```

## Ages.cs

```csharp
foreach (var typed in new[] { "34", "thirty" })
{
    if (int.TryParse(typed, out var age))
    {
        Console.WriteLine($"age {age}");
    }
    else
    {
        Console.WriteLine($"not a number: {typed}");
    }
}
```

```output
age 34
not a number: thirty
```

```notes
3 = "No exception on bad input."
```

## Shelf.cs

```csharp
var found = TryFind("salt", out var place);
Console.WriteLine($"{found} {place}");
found = TryFind("gold", out place);
Console.WriteLine($"{found} {place}");

static bool TryFind(string item, out int shelf)
{
    shelf = item == "salt" ? 3 : 0;
    return shelf != 0;
}
```

```output
True 3
False 0
```

```notes
8 = "Shelf 0 stands for absent."
```

# A result as a union

- Sometimes `false` is not enough.
- A union carries the reason.
- The `switch` must cover each case.

## ideia.md

```md
# A result as a union
- A union such as `union Booking(Booked, Refused);` returns either one of the types.
- The failure is data: a code for programs and a message for people.
- A `switch` with every case needs no `_`, and a new case is flagged at each `switch`.
- Keep internal details out of messages sent to users.
- See the .NET docs, "Union types".
```

```notes
2 = "Code for programs, text for people."
```

## Booking.cs

```csharp
foreach (var seats in new[] { 2, 9 })
{
    Console.WriteLine(Book(seats) switch
    {
        Booked b => $"booked {b.Seats}",
        Refused r => $"{r.Code}: {r.Message}",
    });
}

static Booking Book(int seats) =>
    seats <= 4 ? new Booked(seats) : new Refused("TOO_MANY", "at most 4 seats");

record Booked(int Seats);
record Refused(string Code, string Message);
union Booking(Booked, Refused);
```

```output
booked 2
TOO_MANY: at most 4 seats
```

```notes
11 = "Each case converts to the union."
15 = "Exactly one of the two."
```

## incident-api.log

{{quiz:c2-incident-1}}

# Which failure is which

- Bad input: tell the caller.
- A broken promise: throw.
- Exceptions for the exceptional.

## ideia.md

```md
# Which failure is which
- Ask who can act. A customer can fix an empty name, so report it as a value.
- A state that should be impossible is a bug in your code: throw, and let it surface.
- Throwing to steer ordinary flow makes it hard to tell a mistake from a normal answer.
- Report all the problems of a form at once when you can.
- See the .NET docs, "Best practices for exceptions".
```

```notes
2 = "Who can fix it decides the form."
```

## Form.cs

```csharp
var problems = Check("", -1);
Console.WriteLine(string.Join(", ", problems));

static List<string> Check(string name, int age)
{
    var found = new List<string>();
    if (name.Length == 0)
    {
        found.Add("name is empty");
    }

    if (age < 0)
    {
        found.Add("age is negative");
    }

    return found;
}
```

```output
name is empty, age is negative
```

```notes
4 = "The answer says what is wrong."
17 = "Both problems come back."
```

## Phase.cs

```csharp
Console.WriteLine(Next(Phase.Open));
Console.WriteLine(Next(Phase.Paid));

static Phase Next(Phase phase) => phase switch
{
    Phase.Open => Phase.Paid,
    Phase.Paid => Phase.Sent,
    _ => throw new InvalidOperationException($"no step after {phase}"),
};

enum Phase { Open, Paid, Sent }
```

```output
Paid
Sent
```

```notes
8 = "Reaching this means a bug."
```

## trap-coupons.cs

{{quiz:c3-trap-1}}

# Logging once

- `ILogger` records what happened.
- Name each value in the template.
- One layer logs a failure.

## ideia.md

```md
# Logging once
- A template such as `"order {OrderId} paid"` keeps `OrderId` as a separate field that a search can use.
- Text glued with `+` or `$"..."` is only a sentence.
- Levels: `Debug`, `Information`, `Warning`, `Error`.
- If a method logs and rethrows, every layer above adds another copy of the same failure.
- Pass the exception object to the logger, not only its message.
- See the .NET docs, "Logging in .NET" and "High-performance logging".
```

```notes
1 = "The name in braces is a field."
```

## Till.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
using var factory = LoggerFactory.Create(b => b.AddSimpleConsole(o => o.SingleLine = true));
var log = factory.CreateLogger("Till");
var total = 40;
log.LogInformation("sale of {Total} coins", total);
log.LogWarning("drawer {Drawer} is open", 2);
```

```output
info: Till[0] sale of 40 coins
warn: Till[0] drawer 2 is open
```

```notes
2 = "Disposing it at the end writes what is pending."
5 = "`Total` stays a field."
```

## Top.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
using var factory = LoggerFactory.Create(b => b.AddSimpleConsole(o => o.SingleLine = true));
var log = factory.CreateLogger("Jobs");

try
{
    Sync();
}
catch (IOException e)
{
    log.LogError("sync failed: {Reason}", e.Message);
}

static void Sync() => Fetch();

static void Fetch() => throw new IOException("host unreachable");
```

```output
fail: Jobs[0] sync failed: host unreachable
```

```notes
14 = "Lower layers only let it pass."
11 = "One entry, at the top."
```

## incident-orders.log

{{quiz:c4-incident-1}}

## incident-search.log

{{quiz:c4-incident-2}}

# Extra: many failures at once

- Parallel work can fail in several places.
- `AggregateException` holds them all.
- Throwing costs more than returning.

## ideia.md

```md
# Extra: many failures at once
- `Task.WaitAll` waits for several tasks and, if any fail, throws one `AggregateException` whose `InnerExceptions` lists every failure.
- In a loop that runs very often, a failure that is expected should be a value: each throw builds a stack trace.
- Island 5 goes further with tasks.
- See the .NET docs, "Exception handling (Task Parallel Library)".
```

```notes
2 = "One exception that carries the rest."
```

## Both.cs

```csharp
var scale = Task.Run(() => throw new IOException("scale"));
var printer = Task.Run(() => throw new TimeoutException("printer"));
try
{
    Task.WaitAll(scale, printer);
}
catch (AggregateException all)
{
    foreach (var name in all.InnerExceptions.Select(x => x.Message).Order())
    {
        Console.WriteLine(name);
    }
}
```

```output
printer
scale
```

```notes
9 = "Sorted: the arrival order may vary."
```
