+++
title = "Threads, locks and shared state"
npc = "Master Quiteria Padlock"
hello = [
  "Two hands on the same ledger and the sum will not close. Seen that before?",
  "Before protecting it, ask who else writes there.",
]
after = "Good. `lock` or `Interlocked` for what is shared, `SemaphoreSlim` when there is an `await`, and a single order for locks."

[techniques.csharp-lock-or-interlocked]
name = "lock or Interlocked on shared state"
desc = "Every read followed by a write on shared data is done as a single step."

[techniques.csharp-semaphore-around-await]
name = "SemaphoreSlim around await"
desc = "When the critical section has an `await`, use `SemaphoreSlim` and release it in `finally`."

[techniques.csharp-concurrent-collections]
name = "Concurrent collections"
desc = "For a map written by several tasks, use `ConcurrentDictionary` and its atomic operations."

[techniques.csharp-one-lock-order]
name = "One order for the locks"
desc = "Whoever needs two locks always takes them in the same order."
+++

# Threads and the lost count

- The pool reuses threads.
- `x++` is read, add and write.
- Two threads can trip over each other.

## ideia.md

```md
# Threads and the lost count
- The pool keeps threads ready; `Task.Run` and `Parallel.For` use them.
- `counter++` is three steps: read, add and write. Another thread can get in between.
- When two read the same value, one write erases the other: a lost update.
- The error depends on timing, so it hides from tests.
- See the .NET docs, "Managed threading best practices".
- Compare: in the Rust track, "Threads, Send and Sync"; in this game, each room lives in a single task (`crates/server/src/room.rs`).
```

```notes
4 = "The same value read twice."
```

## Counter.cs

```csharp
var sales = 0;
using var together = new Barrier(2);

var first = new Thread(Sell);
var second = new Thread(Sell);
first.Start();
second.Start();
first.Join();
second.Join();

Console.WriteLine($"sales: {sales}");

void Sell()
{
    var seen = sales;
    together.SignalAndWait();
    sales = seen + 1;
}
```

```output
sales: 1
```

```notes
16 = "The barrier forces both to read before writing."
```

## Parts.cs

```csharp
var total = 0;

Parallel.For(1, 101, part => Interlocked.Add(ref total, part));

Console.WriteLine(total);
```

```output
5050
```

```notes
3 = "Each addition happens in one indivisible step."
```

## incident-tickets.log

{{quiz:c1-incident-1}}

# lock and Interlocked

- `lock` protects a section.
- `System.Threading.Lock` is the dedicated type (C# 13).
- `Interlocked` looks after a single number.

## ideia.md

```md
# lock and Interlocked
- Declare a field `private readonly Lock _gate = new();` and use `lock (_gate) { ... }`.
- Protect every access to the same data, reads too, with the same lock.
- `Interlocked.Increment`, `Add` and `CompareExchange` do one atomic operation without a lock.
- If two variables must change together, an `Interlocked` is not enough: use `lock`.
- See the .NET docs, "lock statement".
```

```notes
3 = "A lock only works if everyone respects it."
5 = "Atomic is not the same as consistent."
```

## Safe.cs

```csharp
var safe = new Safe();
Parallel.For(0, 1000, _ => safe.Store(5));
Console.WriteLine($"{safe.Deposits} {safe.Total}");

sealed class Safe
{
    private readonly Lock _gate = new();

    public int Deposits { get; private set; }
    public int Total { get; private set; }

    public void Store(int amount)
    {
        lock (_gate)
        {
            Deposits++;
            Total += amount;
        }
    }
}
```

```output
1000 5000
```

```notes
7 = "An object used only for locking."
14 = "Both numbers change together."
```

## Ticket.cs

```csharp
var number = 100;

var taken = new int[50];
Parallel.For(0, 50, i => taken[i] = Interlocked.Increment(ref number));

Console.WriteLine(taken.Distinct().Count());
Console.WriteLine($"{taken.Min()} {taken.Max()}");
```

```output
50
101 150
```

```notes
4 = "Each one gets a number of its own."
```

## incident-scoreboard.log

{{quiz:c2-incident-1}}

# ConcurrentDictionary

- A plain `Dictionary` does not survive parallel writes.
- The `GetOrAdd` factory can run twice.
- `Lazy<T>` runs once.

## ideia.md

```md
# ConcurrentDictionary
- `Dictionary<TKey,TValue>` is not safe for concurrent writes; its content can be corrupted.
- `ConcurrentDictionary` offers `TryAdd`, `GetOrAdd` and `AddOrUpdate`.
- The factory passed to `GetOrAdd` runs outside any lock: two threads may execute it, but only one value stays.
- A `Lazy<T>` as the value makes the expensive work run once.
- See the .NET docs, "Thread-safe collections".
```

```notes
4 = "Everyone receives the same winner."
```

## Factory.cs

```csharp
using System.Collections.Concurrent;

var prices = new ConcurrentDictionary<string, int>();
using var together = new Barrier(2);
var calls = 0;

var a = new Thread(Find);
var b = new Thread(Find);
a.Start();
b.Start();
a.Join();
b.Join();

Console.WriteLine($"calls: {calls}, entries: {prices.Count}");

void Find() => prices.GetOrAdd("salt", _ =>
{
    together.SignalAndWait();
    return Interlocked.Increment(ref calls);
});
```

```output
calls: 2, entries: 1
```

```notes
18 = "The barrier guarantees both entered the factory."
14 = "Two runs, a single entry."
```

## JustOnce.cs

```csharp
using System.Collections.Concurrent;

var maps = new ConcurrentDictionary<string, Lazy<string>>();
var loads = 0;

Parallel.For(0, 8, _ => maps.GetOrAdd("north", key => new Lazy<string>(() =>
{
    Interlocked.Increment(ref loads);
    return $"map {key}";
})).Value.ToString());

Console.WriteLine($"loads: {loads}");
```

```output
loads: 1
```

```notes
6 = "The `Lazy` may be created many times; only one is kept."
8 = "The expensive work runs in the winner only."
```

## trap-shelf.cs

{{quiz:c3-trap-1}}

## incident-cpu.log

{{quiz:c3-incident-1}}

# Waiting without locking

- There is no `await` inside `lock`.
- `SemaphoreSlim` waits with `WaitAsync`.
- Two locks need an order.

## ideia.md

```md
# Waiting without locking
- The compiler refuses `await` inside `lock` (CS1996): the lock belongs to the thread, and the method may resume on another.
- `SemaphoreSlim(1, 1)` plays the asynchronous lock: `await WaitAsync()` and `Release()` in `finally`.
- Two tasks taking two locks in opposite orders can wait forever: a deadlock.
- The simplest cure is one order, by account number for instance.
- See the .NET docs, "SemaphoreSlim".
```

```notes
3 = "Releasing in `finally` is what keeps the queue from jamming."
4 = "Each holds what the other wants."
```

## Forbidden.cs

```csharp
var gate = new Lock();

lock (gate)
{
    await Task.Delay(10);
}
```

```output
Forbidden.cs(5,5): error CS1996: Cannot await in the body of a lock statement
```

```notes
5 = "The compiler stops here."
```

## Line.cs

```csharp
using var turn = new SemaphoreSlim(1, 1);
var inside = 0;
var most = 0;

await Task.WhenAll(Enumerable.Range(1, 5).Select(_ => ServeAsync()));
Console.WriteLine($"at the same time: {most}");

async Task ServeAsync()
{
    await turn.WaitAsync();
    try
    {
        most = Math.Max(most, Interlocked.Increment(ref inside));
        await Task.Delay(10);
        Interlocked.Decrement(ref inside);
    }
    finally
    {
        turn.Release();
    }
}
```

```output
at the same time: 1
```

```notes
10 = "Whoever comes later waits without holding a thread."
19 = "Runs even if something throws."
```

## Standoff.cs

```csharp
var till = new Lock();
var stock = new Lock();
using var held = new Barrier(2);

var result = new bool[2];
var a = new Thread(() => result[0] = Attempt(till, stock));
var b = new Thread(() => result[1] = Attempt(stock, till));
a.Start();
b.Start();
a.Join();
b.Join();

Console.WriteLine($"{result[0]} {result[1]}");

bool Attempt(Lock first, Lock second)
{
    lock (first)
    {
        held.SignalAndWait();
        var got = second.TryEnter(TimeSpan.FromMilliseconds(50));
        if (got)
        {
            second.Exit();
        }

        held.SignalAndWait();
        return got;
    }
}
```

```output
False False
```

```notes
7 = "The same pair, in the opposite order."
20 = "`TryEnter` with a deadline gives up instead of hanging."
```

## incident-transfer.log

{{quiz:c4-incident-1}}

# Extra: memory and immutables

- A thread may see an old value.
- `volatile` is a narrow tool.
- What does not change needs no lock.

## ideia.md

```md
# Extra: memory and immutables
- The compiler and the processor may reorder reads and writes; locks and `Interlocked` impose a visible order.
- `volatile` only orders one field; it does not make `x++` atomic.
- An immutable object can be read by everyone without a lock; to update, build another and swap the reference.
- Collections from `System.Collections.Immutable` help with that.
```

```notes
3 = "Prefer `lock` while in doubt."
4 = "Whoever was reading keeps the old version."
```

## Version.cs

```csharp
using System.Collections.Immutable;

var menu = ImmutableList.Create("soup", "bread");
var seen = menu;

menu = menu.Add("fish");

Console.WriteLine(string.Join(", ", seen));
Console.WriteLine(string.Join(", ", menu));
```

```output
soup, bread
soup, bread, fish
```

```notes
6 = "`Add` returns a new list."
8 = "The version read did not change."
```

## incident-settings.log

{{quiz:c5-incident-1}}
