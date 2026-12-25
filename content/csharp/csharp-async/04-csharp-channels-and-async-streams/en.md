+++
title = "Channels and async streams"
npc = "Master Honorio Belt"
hello = [
  "The belt carries the crates from one side to the other. And if the other side tires?",
  "Whoever produces faster than it is consumed fills the warehouse to the roof.",
]
after = "Good. A bounded channel, capped parallelism and an agreed ending for whoever writes and whoever reads."

[techniques.csharp-bounded-channel]
name = "Bounded channel"
desc = "Limit the queue, so a fast producer waits or drops instead of filling memory."

[techniques.csharp-bound-parallelism]
name = "Bounded parallelism"
desc = "When launching many jobs, set `MaxDegreeOfParallelism` to what the destination can take."

[techniques.csharp-end-the-channel-on-both-sides]
name = "End the channel on both sides"
desc = "The writer completes the channel, with the error if any, and a reader that stops warns the writer."
+++

# Channels

- A channel links a producer to a consumer.
- With a capacity, the writer waits.
- `Complete` says it is over.

## ideia.md

```md
# Channels
- `Channel.CreateBounded<T>(n)` creates a queue holding at most `n` items.
- The default mode, `BoundedChannelFullMode.Wait`, makes `WriteAsync` wait for room.
- `Writer.Complete()` says nothing more is coming.
- `await foreach` over `Reader.ReadAllAsync()` ends when the channel is completed and drained.
- See the .NET docs, "System.Threading.Channels library".
- Compare: in the Rust track, "Channels and shared state"; in this game, `crates/server/src/ws.rs` uses Tokio channels.
```

```notes
3 = "The producer waiting is the brake."
4 = "Without it, the consumer waits forever."
```

## Belt.cs

```csharp
using System.Threading.Channels;

var channel = Channel.CreateBounded<int>(2);

var producer = Task.Run(async () =>
{
    for (var crate = 1; crate <= 5; crate++)
    {
        await channel.Writer.WriteAsync(crate);
    }

    channel.Writer.Complete();
});

var sum = 0;
await foreach (var crate in channel.Reader.ReadAllAsync())
{
    sum += crate;
}

await producer;
Console.WriteLine(sum);
```

```output
15
```

```notes
3 = "Only two crates fit at a time."
12 = "The agreed ending."
21 = "Awaiting the producer brings its failure."
```

## Full.cs

```csharp
using System.Threading.Channels;

var channel = Channel.CreateBounded<string>(2);

Console.WriteLine(channel.Writer.TryWrite("one"));
Console.WriteLine(channel.Writer.TryWrite("two"));
Console.WriteLine(channel.Writer.TryWrite("three"));
Console.WriteLine(channel.Reader.Count);
```

```output
True
True
False
2
```

```notes
7 = "With no room, `TryWrite` answers `false` at once."
```

## incident-reader.log

{{quiz:c1-incident-1}}

# Async streams

- `IAsyncEnumerable<T>` delivers bit by bit.
- `await foreach` consumes it.
- The token enters through an attribute.

## ideia.md

```md
# Async streams
- An `async` method returning `IAsyncEnumerable<T>` uses `yield return`.
- It only advances when the consumer asks for the next item.
- The `[EnumeratorCancellation] CancellationToken` parameter receives the token passed to `WithCancellation`.
- See the .NET docs, "Generate and consume async streams".
```

```notes
3 = "The producer pauses while nobody asks."
4 = "That is how the consumer cancels the producer."
```

## Pages.cs

```csharp
await foreach (var page in ReadAsync())
{
    Console.WriteLine($"got {page}");
}

static async IAsyncEnumerable<string> ReadAsync()
{
    for (var n = 1; n <= 3; n++)
    {
        await Task.Delay(10);
        Console.WriteLine($"made {n}");
        yield return $"page {n}";
    }
}
```

```output
made 1
got page 1
made 2
got page 2
made 3
got page 3
```

```notes
12 = "It pauses here until the next is asked for."
```

## Cutoff.cs

```csharp
using System.Runtime.CompilerServices;

using var source = new CancellationTokenSource();

try
{
    await foreach (var n in CountAsync().WithCancellation(source.Token))
    {
        Console.WriteLine(n);
        if (n == 2)
        {
            source.Cancel();
        }
    }
}
catch (OperationCanceledException)
{
    Console.WriteLine("cut");
}

static async IAsyncEnumerable<int> CountAsync([EnumeratorCancellation] CancellationToken token = default)
{
    for (var n = 1; ; n++)
    {
        await Task.Delay(10, token);
        yield return n;
    }
}
```

```output
1
2
cut
```

```notes
7 = "The token travels into the method."
25 = "Once cancelled, this delay throws."
```

## incident-feed.log

{{quiz:c2-incident-1}}

# Capped parallelism

- `Parallel.ForEachAsync` limits how many run.
- `Task.WhenEach` hands over finishers.
- Order before printing.

## ideia.md

```md
# Capped parallelism
- `Task.WhenAll` over a long list starts everything at once.
- `Parallel.ForEachAsync` with `MaxDegreeOfParallelism` keeps at most that many in flight.
- `Task.WhenEach` (.NET 9) yields the tasks as they finish; the order depends on who ends first.
- See the .NET docs, "Parallel.ForEachAsync" and "Task.WhenEach".
```

```notes
3 = "The cap is for the database, the API, the disk."
```

## Batches.cs

```csharp
var gate = new Lock();
var active = 0;
var peak = 0;
using var together = new Barrier(3);
var options = new ParallelOptions { MaxDegreeOfParallelism = 3 };

await Parallel.ForEachAsync(Enumerable.Range(1, 9), options, async (_, token) =>
{
    lock (gate)
    {
        peak = Math.Max(peak, ++active);
    }

    await Task.Run(() => together.SignalAndWait(), token);

    lock (gate)
    {
        active--;
    }
});

Console.WriteLine($"peak {peak}");
```

```output
peak 3
```

```notes
5 = "Never more than three at once."
14 = "Each trio waits to be complete, so the peak shows."
```

## Arrival.cs

```csharp
var trips = new[]
{
    TripAsync("boat", 600),
    TripAsync("ferry", 20),
};

await foreach (var done in Task.WhenEach(trips))
{
    Console.WriteLine(await done);
}

static async Task<string> TripAsync(string name, int ms)
{
    await Task.Delay(ms);
    return $"{name} arrived";
}
```

```output
ferry arrived
boat arrived
```

```notes
7 = "Who finishes first comes out first; the time gap is wide."
```

## incident-database.log

{{quiz:c3-incident-1}}

# Backpressure and shutdown

- An unbounded queue keeps growing.
- Dropping is also a choice.
- When ending, drain.

## ideia.md

```md
# Backpressure and shutdown
- `Channel.CreateUnbounded<T>` accepts everything; if the consumer is slower, memory grows.
- With a capacity, `Wait` makes the producer wait; `DropOldest`, `DropNewest` and `DropWrite` drop.
- A good shutdown: stop accepting, complete the channel and wait for the consumer to finish what is there.
- If the consumer fails, complete the channel with the exception or cancel the producer, or it waits forever.
```

```notes
3 = "Drop only what the business may lose."
5 = "`Writer.Complete(error)` carries the failure across."
```

## Recent.cs

```csharp
using System.Threading.Channels;

var options = new BoundedChannelOptions(3) { FullMode = BoundedChannelFullMode.DropOldest };
var channel = Channel.CreateBounded<int>(options);

for (var reading = 1; reading <= 10; reading++)
{
    channel.Writer.TryWrite(reading);
}

channel.Writer.Complete();

await foreach (var reading in channel.Reader.ReadAllAsync())
{
    Console.Write($"{reading} ");
}
```

```output
8 9 10
```

```notes
3 = "For live measurements, old ones may go."
```

## Drain.cs

```csharp
using System.Threading.Channels;

var channel = Channel.CreateBounded<string>(4);
var consumer = Task.Run(async () =>
{
    var done = 0;
    await foreach (var order in channel.Reader.ReadAllAsync())
    {
        await Task.Delay(10);
        done++;
    }

    return done;
});

foreach (var order in new[] { "a", "b", "c", "d", "e", "f" })
{
    await channel.Writer.WriteAsync(order);
}

channel.Writer.Complete();
Console.WriteLine($"shutting down, done: {await consumer}");
```

```output
shutting down, done: 6
```

```notes
21 = "First close the door."
22 = "Then wait for the last item."
```

## trap-record.cs

{{quiz:c4-trap-1}}

## incident-producer.log

{{quiz:c4-incident-1}}

# Extra: chains of channels

- A stage reads one channel and writes another.
- Each completes its own.
- `Pipelines` is for bytes.

## ideia.md

```md
# Extra: chains of channels
- In a chain, each stage reads from a channel, transforms and writes to the next.
- When its input ends, a stage completes its own output, and the end travels on.
- `System.IO.Pipelines` is a different library, for reading network bytes with little copying; here it is only an idea.
- See the .NET docs, "System.Threading.Channels library".
```

```notes
3 = "Each owner closes what it writes."
```

## Chain.cs

```csharp
using System.Threading.Channels;

var raw = Channel.CreateBounded<int>(2);
var baked = Channel.CreateBounded<string>(2);

var intake = Task.Run(async () =>
{
    foreach (var id in new[] { 1, 2, 3 })
    {
        await raw.Writer.WriteAsync(id);
    }

    raw.Writer.Complete();
});

var oven = Task.Run(async () =>
{
    await foreach (var id in raw.Reader.ReadAllAsync())
    {
        await baked.Writer.WriteAsync($"loaf {id}");
    }

    baked.Writer.Complete();
});

await foreach (var ready in baked.Reader.ReadAllAsync())
{
    Console.WriteLine(ready);
}

await Task.WhenAll(intake, oven);
```

```output
loaf 1
loaf 2
loaf 3
```

```notes
23 = "The end moves on to the next stage."
```
