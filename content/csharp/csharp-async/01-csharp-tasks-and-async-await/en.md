+++
title = "Tasks and async/await"
npc = "Master Jacira Dovecote"
hello = [
  "You send the pigeon and tend to something else. Just do not forget to wait for it to come back.",
  "A `Task` is a promise. Whoever does not wait for it never learns whether it was kept.",
]
after = "Good. `await` all the way up, `async Task` instead of `async void`, and no loose task without an owner."

[techniques.csharp-async-all-the-way]
name = "Async all the way"
desc = "Whoever calls asynchronous code is asynchronous too and uses `await`; it never blocks with `.Result` or `.Wait()`."

[techniques.csharp-async-task-not-void]
name = "async Task, never async void"
desc = "Return a `Task`, so the caller can wait and receive the exception. `async void` is for event handlers only."

[techniques.csharp-await-every-task-you-start]
name = "Await every task you start"
desc = "Every task you start has someone who waits for it and sees its failure."

[techniques.csharp-when-all-for-independent-work]
name = "WhenAll for independent work"
desc = "Start the pieces of work that do not depend on each other and wait for them together with `Task.WhenAll`."
+++

# Task and await

- A `Task` is work in progress.
- `Task<T>` delivers a value at the end.
- `await` waits without holding the thread.

## ideia.md

```md
# Task and await
- An `async` method can use `await` and returns `Task` or `Task<T>`.
- `await` on a `Task<T>` hands you the `T` value.
- By convention the name ends in `Async`.
- In a single-file program, the top level can already use `await`.
- See the .NET docs, "Asynchronous programming with async and await".
- Compare: in the Rust track, "Async and await"; in this game, `crates/server/src/ws.rs` uses Tokio's `async`.
```

```notes
3 = "`await` opens the envelope and takes the value out."
5 = "No hand-written `Main` is needed."
```

## Oven.cs

```csharp
var loaves = await BakeAsync("wheat");
Console.WriteLine(loaves);

static async Task<string> BakeAsync(string flour)
{
    await Task.Delay(30);
    return $"12 {flour} loaves";
}
```

```output
12 wheat loaves
```

```notes
1 = "`loaves` is a `string`, not a `Task<string>`."
4 = "Promises a text."
7 = "Returns the text; the compiler wraps it in the task."
```

## Deliveries.cs

```csharp
var north = DeliverAsync("north", 60);
var south = DeliverAsync("south", 20);

Console.WriteLine(await north);
Console.WriteLine(await south);

static async Task<string> DeliverAsync(string route, int ms)
{
    await Task.Delay(ms);
    return $"route {route} delivered";
}
```

```output
route north delivered
route south delivered
```

```notes
2 = "Both are already running before any wait."
4 = "Printing follows the order of the lines, not of arrival."
```

## incident-receipt.log

{{quiz:c1-incident-1}}

# What await does

- Up to the first incomplete `await`, the method runs right away.
- There it hands the caller a task.
- Later it resumes where it stopped.

## ideia.md

```md
# What await does
- Calling an `async` method already starts running it.
- At an `await` of something unfinished, the method returns a task and the caller carries on.
- If the task has already finished, the `await` goes straight on.
- An exception inside the method is stored in the task and reappears at the `await`.
- .NET 11 brings runtime-async, where the runtime itself suspends the method. In your project it is opt-in: `<Features>runtime-async=on</Features>`.
- See the .NET docs, "What's new in .NET 11".
```

```notes
3 = "No thread sits waiting."
6 = "The examples here use the default, without that option."
```

## Return.cs

```csharp
Console.WriteLine("calling");
var sending = NotifyAsync();
Console.WriteLine("caller goes on");
await sending;
Console.WriteLine("end");

static async Task NotifyAsync()
{
    Console.WriteLine("method started");
    await Task.Delay(50);
    Console.WriteLine("method resumed");
}
```

```output
calling
method started
caller goes on
method resumed
end
```

```notes
9 = "Runs during the call."
10 = "Here the method returns the task."
```

## Deep.cs

```csharp
await ServeAsync();

static async Task ServeAsync()
{
    await CookAsync();
}

static async Task CookAsync()
{
    await LightAsync();
}

static async Task LightAsync()
{
    await Task.Delay(20);
    throw new InvalidOperationException("no firewood");
}
```

```output
Unhandled exception. System.InvalidOperationException: no firewood
   at Program.<<Main>$>g__LightAsync|0_2() in Deep.cs:line 16
   at Program.<<Main>$>g__CookAsync|0_1() in Deep.cs:line 10
   at Program.<<Main>$>g__ServeAsync|0_0() in Deep.cs:line 5
   at Program.<Main>$(String[] args) in Deep.cs:line 1
   at Program.<Main>(String[] args)
```

```notes
16 = "Thrown after an `await`."
1 = "The trace still names who called whom."
```

# Task.WhenAll

- Several waits at once.
- Good for independent I/O.
- Results follow the argument order.

## ideia.md

```md
# Task.WhenAll
- `Task.WhenAll` returns a task that finishes when all of them do.
- Waiting for I/O does not hold one thread per request: concurrency without a thread per job.
- With `Task<T>`, the result is a `T[]` in the order of the arguments.
- If several fail, `await` rethrows only one of them; do not count on which.
- All of them are in `Task.Exception.InnerExceptions`.
- See the .NET docs, "Task-based asynchronous pattern (TAP)".
```

```notes
5 = "Only one exception comes out of the `await`."
6 = "Keep the `WhenAll` task to see the others."
```

## Quotes.cs

```csharp
var prices = await Task.WhenAll(
    QuoteAsync(40, 90),
    QuoteAsync(10, 75));

Console.WriteLine(string.Join(" ", prices));

static async Task<int> QuoteAsync(int ms, int price)
{
    await Task.Delay(ms);
    return price;
}
```

```output
90 75
```

```notes
2 = "Finishes last, yet comes first in the array."
5 = "The order is the order of the call."
```

## Failures.cs

```csharp
var all = Task.WhenAll(
    FailAsync(60, "stock"),
    FailAsync(10, "shipping"));

try
{
    await all;
}
catch (InvalidOperationException)
{
    Console.WriteLine($"await rethrew one of {all.Exception!.InnerExceptions.Count}");
}

foreach (var error in all.Exception!.InnerExceptions.OrderBy(e => e.Message))
{
    Console.WriteLine($"stored: {error.Message}");
}

static async Task FailAsync(int ms, string name)
{
    await Task.Delay(ms);
    throw new InvalidOperationException(name);
}
```

```output
await rethrew one of 2
stored: shipping
stored: stock
```

```notes
1 = "The task is kept before it is awaited."
14 = "Both failures are here."
```

## incident-shopfront.log

{{quiz:c3-incident-1}}

# Blocking and async void

- `.Result` and `.Wait()` hold the thread.
- `async void` cannot be awaited.
- An exception there takes the process down.

## ideia.md

```md
# Blocking and async void
- `.Result`, `.Wait()` and `GetAwaiter().GetResult()` stop the thread until the task ends.
- Under load, stopped threads leave the pool with nobody to work.
- `.Result` and `.Wait()` wrap the failure in `AggregateException`; `await` delivers the original one.
- An `async void` method returns nothing to wait on, and its exception does not go back to the caller.
- Use `async void` only for event handlers.
- See the .NET docs, "Async return types".
```

```notes
4 = "The shape of the error depends on how you wait."
5 = "With no task, there is nowhere to keep the failure."
```

## Blocking.cs

```csharp
try
{
    var total = AddAsync().Result;
}
catch (Exception e)
{
    Console.WriteLine(e.GetType().Name);
}

try
{
    var total = await AddAsync();
}
catch (Exception e)
{
    Console.WriteLine(e.GetType().Name);
}

static async Task<int> AddAsync()
{
    await Task.Delay(20);
    throw new FormatException("invalid part");
}
```

```output
AggregateException
FormatException
```

```notes
3 = "Blocks and wraps."
12 = "Waits and delivers the original."
```

## Loose.cs

```csharp
Ring();
await Task.Delay(5000);
Console.WriteLine("end");

static async void Ring()
{
    await Task.Delay(20);
    throw new InvalidOperationException("cracked bell");
}
```

```output
Unhandled exception. System.InvalidOperationException: cracked bell
   at Program.<<Main>$>g__Ring|0_0() in Loose.cs:line 8
   at System.Threading.Tasks.Task.<>c.<ThrowAsync>b__135_1(Object state)
   at System.Threading.ThreadPoolWorkQueue.Dispatch()
   at System.Threading.PortableThreadPool.WorkerThread.WorkerDoWork(PortableThreadPool threadPoolInstance)
   at System.Threading.PortableThreadPool.WorkerThread.WorkerThreadStart()
   at System.Threading.Thread.StartCallback(Thread* pThread)
```

```notes
2 = "The program never gets to print `end`."
5 = "Nobody can wait for this method."
```

## trap-notice.cs

{{quiz:c4-trap-1}}

## incident-queue.log

{{quiz:c4-incident-1}}

# Extra: ValueTask and context

- `ValueTask` avoids an allocation when the value is ready.
- Await it only once.
- `ConfigureAwait(false)` is about UI and old ASP.NET.

## ideia.md

```md
# Extra: ValueTask and context
- `ValueTask<T>` helps when the result is nearly always ready, as in a cache. Otherwise prefer `Task<T>`.
- A `ValueTask` must be awaited only once.
- UI apps and old ASP.NET have a synchronization context, and `await` returns to it.
- `ConfigureAwait(false)` says not to return; libraries often use it. ASP.NET Core and a console program have no such context.
```

```notes
2 = "Measure before switching."
4 = "Just an idea here; it changes none of these examples."
```

## Pantry.cs

```csharp
var pantry = new Pantry();

var first = pantry.FindAsync("salt");
Console.WriteLine(first.IsCompleted);
Console.WriteLine(await first);

var second = pantry.FindAsync("salt");
Console.WriteLine(second.IsCompleted);
Console.WriteLine(await second);

sealed class Pantry
{
    private readonly Dictionary<string, int> _stored = [];

    public async ValueTask<int> FindAsync(string item)
    {
        if (_stored.TryGetValue(item, out var amount))
        {
            return amount;
        }

        await Task.Delay(30);
        return _stored[item] = item.Length;
    }
}
```

```output
False
4
True
4
```

```notes
4 = "It had to wait."
8 = "Came ready from the cache."
```

## incident-upload.log

{{quiz:c5-incident-1}}
