+++
title = "Collections and their contracts"
npc = "Master Dalva Shelf"
hello = [
  "Every collection makes a promise. Some keep order, others only keep things fast.",
  "Whoever demands what was never promised finds out in production.",
]
after = "Good. Pick by the promise, size it when you know the size, and never trust drawer order."

[techniques.csharp-size-the-list-up-front]
name = "Size the list up front"
desc = "If you know how many items are coming, ask for the room once and avoid copies on the way."

[techniques.csharp-one-lookup-with-try-get-value]
name = "One lookup with TryGetValue"
desc = "Ask and take the value in one operation, without `ContainsKey` followed by the indexer."

[techniques.csharp-comparer-in-the-constructor]
name = "Comparer in the constructor"
desc = "Say once, when creating the dictionary or set, when two keys are the same."

[techniques.csharp-order-before-you-show]
name = "Order before you show"
desc = "The order of a `Dictionary` is not a promise. Sort the output or use a type that keeps order."

[techniques.csharp-frozen-for-read-mostly-data]
name = "Freeze what is only read"
desc = "Data read often and never changed fits a frozen collection."
+++

# Arrays and lists

- An array has a fixed size.
- A list grows when it fills up.
- `Count` and `Capacity` are different things.

## ideia.md

```md
# Arrays and lists
- An array `int[]` is born with a size and keeps it.
- A `List<T>` keeps its items in an inner array: `Count` counts the items, `Capacity` is the reserved room.
- When the room runs out, it creates a bigger array and copies everything. Today the size doubles.
- `[1, 2, 3]` is a collection expression; `..` spreads the items of another collection into it.
- In C# 15, `with(capacity: n)` as the first element reserves the room.
- See the .NET docs, "Collection expressions".
```

```notes
3 = "`Count` is what exists; `Capacity` is what fits."
```

## Growth.cs

```csharp
var points = new List<int>();
for (int i = 1; i <= 9; i++)
{
    points.Add(i);
    if (i is 1 or 5 or 9)
    {
        Console.WriteLine($"{points.Count} {points.Capacity}");
    }
}
```

```output
1 4
5 8
9 16
```

```notes
4 = "Some calls copy the whole array."
```

## Reserve.cs

```csharp
int[] morning = [1, 2];
List<int> day = [with(capacity: 20), .. morning, 3];
Console.WriteLine($"{day.Count} {day.Capacity}");
```

```output
3 20
```

```notes
2 = "Room for 20, with 3 items inside."
```

# Dictionaries

- `TryGetValue` looks up only once.
- The comparer says when keys are equal.
- Order is not a promise.

## ideia.md

```md
# Dictionaries
- `d[key] = v` creates or replaces. Reading `d[key]` without the key throws `KeyNotFoundException`.
- `TryGetValue` answers `true` or `false` and hands the value over in the `out`.
- `TryAdd` writes only if the key is not there. `Keys` lists the keys.
- By default, `"Grape"` and `"grape"` are different keys. `StringComparer.OrdinalIgnoreCase` in the constructor changes that.
- The `foreach` order is not part of the contract: sort with `OrderBy` before showing.
- See the .NET docs, "Dictionary<TKey,TValue> class".
```

```notes
2 = "Reading a missing key throws; writing to it creates the entry."
```

## Stock.cs

```csharp
var stock = new Dictionary<string, int> { ["grape"] = 8, ["kiwi"] = 3 };
if (stock.TryGetValue("grape", out var boxes))
{
    Console.WriteLine($"grape: {boxes}");
}
Console.WriteLine(stock.TryGetValue("fig", out _));
foreach (var pair in stock.OrderBy(p => p.Key))
{
    Console.WriteLine($"{pair.Key}={pair.Value}");
}
```

```output
grape: 8
False
grape=8
kiwi=3
```

```notes
2 = "One lookup: the answer and the value."
7 = "Order chosen by the code, not the collection."
```

## Colors.cs

```csharp
var exact = new Dictionary<string, int> { ["Blue"] = 1 };
var loose = new Dictionary<string, int>(StringComparer.OrdinalIgnoreCase) { ["Blue"] = 1 };
Console.WriteLine(exact.ContainsKey("blue"));
Console.WriteLine(loose.ContainsKey("blue"));
```

```output
False
True
```

```notes
2 = "The rule applies to every operation of this dictionary."
```

## incident-flags.log

{{quiz:c2-incident-1}}

# Other collections

- A set holds no repeats.
- Queue, stack and priority decide who leaves.
- Some types keep order.

## ideia.md

```md
# Other collections
- `HashSet<T>` holds items with no repeats; `Add` returns `false` if the item is already there, and `Remove` takes it out.
- `Queue<T>`: first in, first out.
- `Stack<T>`: last in, first out.
- `PriorityQueue<TElement, TPriority>`: the lowest priority leaves first; ties have no guaranteed order.
- `SortedDictionary` walks in key order.
- `OrderedDictionary<TKey, TValue>` walks in insertion order.
- See the .NET docs, "Collections".
- The same idea in Lambdaria's Rust: `crates/shared/src/progress.rs` uses `BTreeMap` and `BTreeSet` to walk in a fixed order.
```

```notes
2 = "`Add` answers whether the item was new."
```

## Lines.cs

```csharp
var queue = new Queue<string>(["Ana", "Rui"]);
var stack = new Stack<string>(["Ana", "Rui"]);
Console.WriteLine($"{queue.Dequeue()} {stack.Pop()}");
```

```output
Ana Rui
```

```notes
3 = "Same input, opposite ways out."
```

## Urgency.cs

```csharp
var calls = new PriorityQueue<string, int>();
calls.Enqueue("change bulb", 5);
calls.Enqueue("burst pipe", 1);
Console.WriteLine(calls.Dequeue());
```

```output
burst pipe
```

```notes
3 = "Smaller number, more urgent."
```

## incident-desk.log

{{quiz:c3-incident-1}}

## incident-report.log

{{quiz:c3-incident-2}}

# Changing and freezing

- Do not change the list you are walking.
- `RemoveAll` removes safely.
- Frozen and immutable collections do not change.

## ideia.md

```md
# Changing and freezing
- Adding to or removing from a `List<T>` during a `foreach` over it throws `InvalidOperationException`.
- To remove by condition, use `RemoveAll`, or walk a copy.
- `FrozenDictionary` is built once, reads fast and accepts no change. It comes from `ToFrozenDictionary()`.
- `ImmutableList<T>` never changes: `Add` returns another list.
- Use them for data read by many and changed by nobody.
- See the .NET docs, "System.Collections.Frozen namespace".
```

```notes
2 = "The error shows up on the next step of the `foreach`."
```

## Cart.cs

```csharp
var cart = new List<string> { "bread", "milk" };
try
{
    foreach (var item in cart)
    {
        cart.Add(item + " extra");
    }
}
catch (InvalidOperationException)
{
    Console.WriteLine("list changed inside the loop");
}
cart.RemoveAll(item => item.EndsWith("extra"));
Console.WriteLine(cart.Count);
```

```output
list changed inside the loop
2
```

```notes
6 = "The first turn changes it; the second fails."
```

## Table.cs

```csharp
using System.Collections.Frozen;
using System.Collections.Immutable;

var codes = new Dictionary<string, string> { ["PE"] = "Recife" }.ToFrozenDictionary();
var days = ImmutableList.Create("mon");
var more = days.Add("tue");
Console.WriteLine($"{codes["PE"]} {days.Count} {more.Count}");
```

```output
Recife 1 2
```

```notes
6 = "The original list stays as it was."
```

## trap-prices.cs

{{quiz:c4-trap-1}}

## trap-list.cs

{{quiz:c4-trap-2}}

# Extra: inside the dictionary

- The hash picks the bucket.
- `Equals` confirms the key.
- A bad hash makes it all slow.

## ideia.md

```md
# Extra: inside the dictionary
- A `Dictionary` or `HashSet` splits its keys into buckets by the number from `GetHashCode`.
- On lookup, only the right bucket is examined, and `Equals` confirms the key.
- If many keys share a hash, the lookup compares them one by one. The result is still right, only slow.
- Keys that `Equals` calls equal must have the same hash.
- Build the hash from the same fields as equality, with `HashCode.Combine`. A `record` already does that.
- See the .NET docs, about `GetHashCode`.
```

```notes
4 = "Many keys in one bucket become a line."
```

## Buckets.cs

```csharp
var good = new Counter(n => n);
var bad = new Counter(n => 7);
foreach (var comparer in new[] { good, bad })
{
    var set = new HashSet<int>(comparer);
    for (int i = 0; i < 100; i++)
    {
        set.Add(i);
    }
    Console.WriteLine(comparer.Comparisons);
}

class Counter(Func<int, int> hash) : IEqualityComparer<int>
{
    public int Comparisons { get; private set; }

    public bool Equals(int x, int y)
    {
        Comparisons++;
        return x == y;
    }

    public int GetHashCode(int n) => hash(n);
}
```

```output
0
4950
```

```notes
2 = "Every number lands in the same bucket."
```

## incident-import.log

{{quiz:c5-incident-1}}
