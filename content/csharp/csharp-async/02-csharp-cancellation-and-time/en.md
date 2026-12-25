+++
title = "Cancellation, timeouts and time"
npc = "Master Evaristo Chime"
hello = [
  "When the bell rings, work stops. But only for those who are listening.",
  "Cancelling is a polite request. Pass the message on, or nobody receives it.",
]
after = "Good. The token goes all the way down, every remote call has a deadline, the clock is injected and every loop knows how it ends."

[techniques.csharp-pass-the-token-down]
name = "Pass the token down"
desc = "Every method that receives a `CancellationToken` hands it to the calls it makes."

[techniques.csharp-timeout-on-remote-calls]
name = "A deadline on every remote call"
desc = "No wait on another machine is endless: give it a limit and handle the expiry."

[techniques.csharp-inject-time-provider]
name = "Inject the TimeProvider"
desc = "The code receives its clock from outside, and a test advances a fake clock without waiting."

[techniques.csharp-know-how-each-loop-ends]
name = "Know how each loop ends"
desc = "A background loop has a known end: the token, the closed channel or the condition."
+++

# Asking to stop

- A `CancellationTokenSource` cancels.
- A `CancellationToken` warns the listeners.
- Cancelling does not kill the thread.

## ideia.md

```md
# Asking to stop
- Whoever orders the stop uses a `CancellationTokenSource` and calls `Cancel`.
- Whoever works receives the `Token` and checks it: `IsCancellationRequested` or `ThrowIfCancellationRequested()`.
- The second one throws `OperationCanceledException`.
- Many APIs accept the token and give up by themselves. `Task.Delay` throws `TaskCanceledException`, which derives from `OperationCanceledException`.
- See the .NET docs, "Cancellation in managed threads".
- Compare: in the Rust track, "Async and await"; in this game, `crates/server/src/ws.rs` uses Tokio timeouts.
```

```notes
2 = "The owner of the request."
5 = "Catch the base type and you get both."
```

## Stop.cs

```csharp
using var source = new CancellationTokenSource();

try
{
    for (var batch = 1; batch <= 10; batch++)
    {
        source.Token.ThrowIfCancellationRequested();
        Console.WriteLine($"batch {batch}");
        if (batch == 3)
        {
            source.Cancel();
        }
    }
}
catch (OperationCanceledException)
{
    Console.WriteLine("stopped");
}
```

```output
batch 1
batch 2
batch 3
stopped
```

```notes
7 = "The check happens at the start of each turn."
11 = "It only raises a flag; the loop has to look."
```

## Sleep.cs

```csharp
using var source = new CancellationTokenSource();
source.Cancel();

try
{
    await Task.Delay(1000, source.Token);
}
catch (OperationCanceledException error)
{
    Console.WriteLine(error.GetType().Name);
}
```

```output
TaskCanceledException
```

```notes
6 = "Token already cancelled: it gives up without waiting."
8 = "The base type covers the specific exception."
```

## incident-report.log

{{quiz:c1-incident-1}}

# Deadlines

- `CancelAfter` cancels by itself.
- `WaitAsync` stops waiting.
- Tokens can be linked.

## ideia.md

```md
# Deadlines
- `new CancellationTokenSource(TimeSpan)` or `CancelAfter` fire the cancellation at the set time.
- `task.WaitAsync(TimeSpan)` throws `TimeoutException` when time runs out, but the original operation goes on.
- `CreateLinkedTokenSource` joins the caller's token to your deadline: either one cancels.
- See the .NET docs, "Task cancellation".
```

```notes
2 = "The work itself gets the warning."
3 = "Gives up waiting, not the work."
```

## Wait.cs

```csharp
var slow = FetchAsync();

try
{
    await slow.WaitAsync(TimeSpan.FromMilliseconds(50));
}
catch (TimeoutException)
{
    Console.WriteLine("gave up waiting");
}

Console.WriteLine(await slow);

static async Task<string> FetchAsync()
{
    await Task.Delay(1500);
    return "the fetch finished anyway";
}
```

```output
gave up waiting
the fetch finished anyway
```

```notes
5 = "A limit of 50 ms for the one who waits."
12 = "The task kept running."
```

## Linked.cs

```csharp
using var request = new CancellationTokenSource();
using var linked = CancellationTokenSource.CreateLinkedTokenSource(request.Token);
linked.CancelAfter(TimeSpan.FromMilliseconds(50));

try
{
    await Task.Delay(3000, linked.Token);
}
catch (OperationCanceledException)
{
    Console.WriteLine($"linked {linked.IsCancellationRequested}");
    Console.WriteLine($"request {request.IsCancellationRequested}");
}
```

```output
linked True
request False
```

```notes
2 = "If the request is cancelled, so is this one."
3 = "The deadline applies to the child only."
```

## incident-quote.log

{{quiz:c2-incident-1}}

# Injected time

- `TimeProvider` is the clock.
- `FakeTimeProvider` moves when you say.
- Tests need not wait.

## ideia.md

```md
# Injected time
- `TimeProvider.System` is the real clock; `GetUtcNow()` reads the time.
- Take a `TimeProvider` in the constructor instead of reading `DateTime.UtcNow`.
- In tests, the package `Microsoft.Extensions.TimeProvider.Testing` gives `FakeTimeProvider`: `Advance` moves the time.
- `Task.Delay(delay, clock)` waits by the given clock.
- See the .NET docs, "TimeProvider".
- Compare: the injected clock in `crates/server/src/clock.rs`.
```

```notes
4 = "Only the test moves the hands."
```

## Coupon.cs

```csharp
#:package Microsoft.Extensions.TimeProvider.Testing
using Microsoft.Extensions.Time.Testing;

var clock = new FakeTimeProvider();
var coupon = new Coupon(clock, TimeSpan.FromMinutes(30));
Console.WriteLine(coupon.IsValid());
clock.Advance(TimeSpan.FromMinutes(31));
Console.WriteLine(coupon.IsValid());

sealed class Coupon(TimeProvider clock, TimeSpan life)
{
    private readonly DateTimeOffset _end = clock.GetUtcNow() + life;

    public bool IsValid() => clock.GetUtcNow() < _end;
}
```

```output
True
False
```

```notes
7 = "Half an hour passes in an instant."
12 = "The end is computed once, at creation."
```

## Alarm.cs

```csharp
#:package Microsoft.Extensions.TimeProvider.Testing
using Microsoft.Extensions.Time.Testing;

var clock = new FakeTimeProvider();
var wait = Task.Delay(TimeSpan.FromHours(1), clock);
Console.WriteLine(wait.IsCompleted);
clock.Advance(TimeSpan.FromHours(1));
await wait;
Console.WriteLine(wait.IsCompleted);
```

```output
False
True
```

```notes
5 = "One hour on the fake clock."
7 = "The test does not sleep."
```

## incident-tests.log

{{quiz:c3-incident-1}}

# Down the whole chain

- Pass the token to each call.
- `PeriodicTimer` repeats without piling up.
- Every loop needs an exit.

## ideia.md

```md
# Down the whole chain
- Taking a token and not using it is a promise not kept.
- HTTP, database and channel APIs have versions that accept the token.
- `PeriodicTimer.WaitForNextTickAsync(token)` waits for the next tick; once cancelled, it throws `OperationCanceledException`.
- A background loop should leave through the token, and whoever ends it waits for the task to finish.
- See the .NET docs, "Task cancellation".
```

```notes
3 = "Each layer hands the token to the next."
5 = "Ending means asking and waiting."
```

## Patrol.cs

```csharp
using var source = new CancellationTokenSource();
using var ticker = new PeriodicTimer(TimeSpan.FromMilliseconds(20));
var rounds = 0;

try
{
    while (await ticker.WaitForNextTickAsync(source.Token))
    {
        rounds++;
        Console.WriteLine($"round {rounds}");
        if (rounds == 3)
        {
            source.Cancel();
        }
    }
}
catch (OperationCanceledException)
{
    Console.WriteLine("patrol over");
}
```

```output
round 1
round 2
round 3
patrol over
```

```notes
7 = "Waits for the tick or the warning."
17 = "The exit goes through here."
```

## Letter.cs

```csharp
using var source = new CancellationTokenSource(TimeSpan.FromMilliseconds(50));

try
{
    await OrderAsync(source.Token);
}
catch (OperationCanceledException)
{
    Console.WriteLine("kitchen told");
}

static Task OrderAsync(CancellationToken token) => CookAsync(token);

static async Task CookAsync(CancellationToken token)
{
    await Task.Delay(3000, token);
    Console.WriteLine("dish ready");
}
```

```output
kitchen told
```

```notes
12 = "It only passes it on, and that is enough."
16 = "Whoever really waits uses the token."
```

## trap-delivery.cs

{{quiz:c4-trap-1}}

## incident-shutdown.log

{{quiz:c4-incident-1}}

# Extra: cooperative

- A thread cannot be killed safely.
- `Register` warns older code.
- Cancelling is cooperating.

## ideia.md

```md
# Extra: cooperative
- Modern .NET does not support `Thread.Abort`: the call throws `PlatformNotSupportedException`. A thread stopped halfway would leave data half written.
- So the code cooperates: it looks at the token at safe points.
- `token.Register(action)` runs an action at the moment of cancellation, for APIs that take no token.
- Dispose the registration when you no longer need it.
- See the .NET docs, "Cancellation in managed threads".
```

```notes
4 = "Useful to close an old connection, for instance."
```

## Register.cs

```csharp
using var source = new CancellationTokenSource();
using var registration = source.Token.Register(() => Console.WriteLine("door shut"));

Console.WriteLine("before");
source.Cancel();
Console.WriteLine("after");
```

```output
before
door shut
after
```

```notes
2 = "The action is kept until cancellation."
5 = "It runs inside this call."
```
