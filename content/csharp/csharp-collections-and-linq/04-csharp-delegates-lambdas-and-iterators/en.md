+++
title = "Delegates, lambdas and iterators"
npc = "Master Joaquim Hook"
hello = [
  "A function is a value too: you can keep it, pass it and chain it.",
  "Just do not forget what it carries along.",
]
after = "Good. Know what the lambda holds, drop the events you subscribed to and hand out items only when asked."

[techniques.csharp-closures-capture-variables]
name = "A closure holds the variable"
desc = "The lambda reads the variable when called, not a copy of its value from creation time."

[techniques.csharp-unsubscribe-what-you-subscribe]
name = "Unsubscribe what you subscribe"
desc = "The publisher holds the subscriber. Remove it with `-=` when the subscriber leaves."

[techniques.csharp-yield-to-produce-on-demand]
name = "`yield` to produce on demand"
desc = "An iterator hands out one item at a time, only when asked, and cleanup runs when the enumerator is disposed."
+++

# Delegates and lambdas

- A delegate is a type for functions.
- `Func`, `Action` and `Predicate` cover the common cases.
- A method by name works too.

## ideia.md

```md
# Delegates and lambdas
- A delegate holds a reference to code that can be called.
- `Func<A, R>` takes `A` and returns `R`; the last type is always the return. `Action<A>` returns nothing. `Predicate<A>` returns `bool`.
- A lambda `n => n * 2` creates a delegate. So does a method name without parentheses.
- `+=` chains delegates. The call runs all of them, but a chain with a return value hands back only the last one.
- See the .NET docs, \"Delegates\" and \"Lambda expressions\".
```

```notes
3 = "The last type of `Func` is the return."
```

## Functions.cs

```csharp
Func<int, int> twice = n => n * 2;
Action<string> note = text => Console.WriteLine($"> {text}");
Predicate<int> even = n => n % 2 == 0;
note($"{twice(21)} {even(3)}");
int[] lots = [1, 4, 6];
Console.WriteLine(Array.FindAll(lots, even).Length);
```

```output
> 42 False
2
```

```notes
6 = "The delegate is passed as an argument."
```

## Method.cs

```csharp
string[] words = ["a", "b"];
Func<string, string> upper = Raise;
Console.WriteLine(string.Join("", words.Select(upper)));

static string Raise(string s) => s.ToUpperInvariant();
```

```output
AB
```

```notes
2 = "No parentheses: it keeps the method, it does not call it."
```

## incident-rules.log

{{quiz:c1-incident-1}}

# Closures

- A lambda sees the outer variables.
- It holds the variable, not the value.
- `for` and `foreach` behave differently.

## ideia.md

```md
# Closures
- A lambda that uses outer variables captures them: that is a closure.
- It reads the variable when it runs. The variable lives as long as the delegate does.
- In a `for`, there is one variable for the whole loop, and it ends at the final value.
- In a `foreach`, each pass has its own variable.
- To keep the value of one pass, copy it to a variable declared inside the loop.
- Compare with the `rust-iterators-closures` master: in Rust, a closure borrows or moves what it captures, and the compiler checks it.
```

```notes
2 = "To capture is to keep the variable."
```

## Counter.cs

```csharp
var next = MakeCounter();
Console.WriteLine($"{next()} {next()} {next()}");

static Func<int> MakeCounter()
{
    int total = 0;
    return () => ++total;
}
```

```output
1 2 3
```

```notes
6 = "The variable outlives the method."
```

## Loops.cs

```csharp
var fromFor = new List<Func<int>>();
for (int i = 0; i < 3; i++) fromFor.Add(() => i);
var fromEach = new List<Func<int>>();
foreach (var i in new[] { 0, 1, 2 }) fromEach.Add(() => i);
Console.WriteLine(string.Join(" ", fromFor.Select(f => f())));
Console.WriteLine(string.Join(" ", fromEach.Select(f => f())));
```

```output
3 3 3
0 1 2
```

```notes
2 = "Three lambdas, one variable `i`."
```

## trap-rooms.cs

{{quiz:c2-trap-1}}

# Events

- An event is a delegate only its owner raises.
- Subscribe with `+=`, leave with `-=`.
- The publisher holds the subscriber.

## ideia.md

```md
# Events
- `event` leaves outsiders only subscribe (`+=`) and unsubscribe (`-=`). Only the declaring class raises it.
- The usual shape is `event EventHandler<T>`, with the sender and some data.
- `Opened?.Invoke(...)` does nothing if nobody subscribed.
- While the subscription exists, the publisher references the subscriber, and the collector cannot free it.
- To unsubscribe, use the same method or delegate variable used to subscribe.
- See the .NET docs, \"Events\".
```

```notes
4 = "One more reference keeps the object."
```

## Door.cs

```csharp
var door = new Door();
EventHandler<string> greet = (_, who) => Console.WriteLine($"hi {who}");
door.Opened += greet;
door.Open("Ana");
door.Opened -= greet;
door.Open("Rui");
Console.WriteLine("end");

class Door
{
    public event EventHandler<string>? Opened;

    public void Open(string who) => Opened?.Invoke(this, who);
}
```

```output
hi Ana
end
```

```notes
5 = "After `-=`, nobody listens."
13 = "Only the class raises the event."
```

## incident-panel.log

{{quiz:c3-incident-1}}

# Iterators

- `yield return` hands out an item and pauses.
- Nothing runs until someone asks.
- Your own type can work in `foreach`.

## ideia.md

```md
# Iterators
- A method with `yield return` is an iterator: it pauses at each item and resumes there on the next request.
- Calling the method does not run the body. The body starts at the first request, and each new walk starts over.
- `yield break` ends the sequence. An iterator does not use `return value`.
- For your own type to work in `foreach`, implement `IEnumerable<T>`, ideally with `yield`.
- See the .NET docs, \"Iterators\" and \"yield statement\".
```

```notes
2 = "The pause is at the `yield return`."
```

## Steps.cs

```csharp
foreach (var n in Count())
{
    Console.WriteLine($"got {n}");
    if (n == 2) break;
}

static IEnumerable<int> Count()
{
    for (int i = 1; ; i++)
    {
        Console.WriteLine($"making {i}");
        yield return i;
    }
}
```

```output
making 1
got 1
making 2
got 2
```

```notes
9 = "An endless loop that only advances on demand."
```

## Tree.cs

```csharp
var root = new Node(2, new Node(1), new Node(3));
Console.WriteLine(string.Join(" ", root));

class Node(int value, Node? left = null, Node? right = null) : IEnumerable<int>
{
    public IEnumerator<int> GetEnumerator()
    {
        foreach (var v in left ?? Enumerable.Empty<int>()) yield return v;
        yield return value;
        foreach (var v in right ?? Enumerable.Empty<int>()) yield return v;
    }

    System.Collections.IEnumerator System.Collections.IEnumerable.GetEnumerator() => GetEnumerator();
}
```

```output
1 2 3
```

```notes
9 = "Left, the node's value, right."
```

# Extra: the enumerator

- `foreach` disposes the enumerator.
- That is when `finally` runs.
- Local function or lambda.

## ideia.md

```md
# Extra: the enumerator
- `foreach` calls `GetEnumerator`, then `MoveNext`, and at the end `Dispose`, even after `break` or an exception.
- In an iterator, `finally` runs when the sequence ends or when the enumerator is disposed.
- Whoever calls `GetEnumerator` by hand must dispose the enumerator.
- A local function has a name, can call itself and use `yield`; a lambda cannot use `yield`.
```

```notes
2 = "`Dispose` is what triggers cleanup."
```

## Cleanup.cs

```csharp
foreach (var line in Lines())
{
    Console.WriteLine(line);
    break;
}
Console.WriteLine("after");

static IEnumerable<string> Lines()
{
    try
    {
        yield return "one";
        yield return "two";
    }
    finally
    {
        Console.WriteLine("closed");
    }
}
```

```output
one
closed
after
```

```notes
4 = "Leaving midway still disposes the enumerator."
```

## incident-files.log

{{quiz:c5-incident-1}}
