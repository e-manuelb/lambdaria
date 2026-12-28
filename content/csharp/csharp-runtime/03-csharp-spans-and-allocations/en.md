+++
title = "Spans, pools and allocations"
npc = "Master Otávio Offcut"
hello = [
  "Every new object is a plank you will have to sweep up later.",
  "Count the planks first. Then decide which ones you really needed.",
]
after = "Well cut. Count, slice without copying, give back what you borrow."

[techniques.csharp-count-allocations-before-optimizing]
name = "Count allocations before optimizing"
desc = "Read the allocation counter around the code, and change what really allocates."

[techniques.csharp-span-instead-of-substring]
name = "Span instead of Substring"
desc = "A span looks into the original text, so a parser reads fields without copying them."

[techniques.csharp-rent-and-always-return]
name = "Rent, and always return"
desc = "An array from `ArrayPool` goes back once, on every path, when nobody uses it any more."

[techniques.csharp-measure-linq-in-hot-loops]
name = "Measure LINQ in the hottest loop"
desc = "Boxing, closures and queries allocate out of sight: measure before keeping them there."
+++

# Count before you cut

- The runtime counts bytes.
- Measure before changing.
- Start with the biggest.

## idea.md

```md
# Counting allocations
- `GC.GetAllocatedBytesForCurrentThread()` is the total of bytes the current thread has ever allocated.
- Read it before and after, and subtract.
- The first run may pay for setup that happens only once: run it once outside the measure.
- The exact number changes with the runtime and the build. Compare with zero, or between two versions.
- A small allocation run thousands of times can weigh more than a big one run once.
- See the .NET docs, "GC.GetAllocatedBytesForCurrentThread Method".
```

```notes
3 = "The difference is what the code allocated."
```

## Count.cs

```csharp
var name = "harbor";
var length = 0;
var upper = "";
byte[] block = [];

var reading = Measure(() => length = name.Length);
var copying = Measure(() => upper = name.ToUpperInvariant());
var filling = Measure(() => block = new byte[10_000]);

Console.WriteLine(reading == 0);
Console.WriteLine(copying > 0);
Console.WriteLine(filling >= 10_000);

static long Measure(Action action)
{
    action();
    var before = GC.GetAllocatedBytesForCurrentThread();
    action();
    return GC.GetAllocatedBytesForCurrentThread() - before;
}
```

```output
True
True
True
```

```notes
6 = "Reading a length creates nothing."
7 = "A new string."
16 = "Warm up before measuring."
```

## incident-report.log

{{quiz:c1-incident-1}}

# Slices without copies

- A span is a window.
- Nothing is copied.
- `stackalloc` uses the stack.

## idea.md

```md
# Spans
- `Substring` builds a new string on every call.
- `text.AsSpan()` gives a `ReadOnlySpan<char>`: a look at the same characters.
- `Span<T>` does the same over an array, and lets you write to it.
- A range on a span copies nothing. On an array or a string it builds another one.
- Many `Parse` and `TryParse` methods accept a span.
- Compare text in spans with `SequenceEqual`; `==` asks whether both point at the same memory.
- `stackalloc` takes a small space on the stack, gone when the method returns. Use small, fixed sizes, outside loops.
- See the .NET docs, "Memory<T> and Span<T> usage guidelines".
- Compare: the slices `&[T]` and `&str` in the Rust master `rust-borrowing`.
```

```notes
3 = "A window, not a copy."
```

## Slices.cs

```csharp
var line = "lot=7;crates=42";
var rest = line.AsSpan();
var cut = rest.IndexOf(';');
var lot = int.Parse(rest[4..cut]);
var crates = int.Parse(rest[(cut + 8)..]);
Console.WriteLine($"{lot} {crates}");

Span<char> buffer = stackalloc char[16];
crates.TryFormat(buffer, out var written);
Console.WriteLine(buffer[..written].ToString());

int[] scores = [10, 20, 30, 40];
var middle = scores.AsSpan(1, 2);
middle[0] = 99;
Console.WriteLine(scores[1]);
```

```output
7 42
42
99
```

```notes
4 = "`rest[4..cut]` builds no string."
8 = "Sixteen characters on the stack."
14 = "Writing to the slice changes the array."
```

## incident-import.log

{{quiz:c2-incident-1}}

# Borrow and give back

- Arrays can be reused.
- Return exactly once.
- `Memory<T>` crosses `await`.

## idea.md

```md
# Pools
- `ArrayPool<T>.Shared.Rent(n)` lends an array with at least `n` slots, often more.
- Keep how much you wrote and use only that part.
- `Return` gives the array back. Without `clearArray: true`, its content stays.
- Return in `finally`, once, and do not touch the array afterwards.
- A span does not survive an `await`; `Memory<T>` and `ReadOnlyMemory<T>` do.
- `+=` on a string builds another one each turn; `StringBuilder` gathers in chunks.
- See the .NET docs, "ArrayPool<T> Class".
```

```notes
2 = "At least, not exactly."
```

## Rental.cs

```csharp
using System.Buffers;
using System.Text;

var pool = ArrayPool<byte>.Shared;
var buffer = pool.Rent(1000);
try
{
    Console.WriteLine(buffer.Length >= 1000);
    var count = Encoding.UTF8.GetBytes("seal 88", buffer);
    await SendAsync(buffer.AsMemory(0, count));
}
finally
{
    pool.Return(buffer);
}

static async Task SendAsync(ReadOnlyMemory<byte> data)
{
    await Task.Yield();
    Console.WriteLine(data.Length);
}
```

```output
True
7
```

```notes
10 = "Only the written part."
14 = "Goes back even on an exception."
17 = "`Memory` can go into an async method."
```

## Join.cs

```csharp
using System.Text;

var joined = "";
var glued = Measure(() =>
{
    var text = "";
    for (var i = 0; i < 500; i++)
    {
        text += "x";
    }

    joined = text;
});

var built = Measure(() =>
{
    var builder = new StringBuilder();
    for (var i = 0; i < 500; i++)
    {
        builder.Append('x');
    }

    joined = builder.ToString();
});

Console.WriteLine(joined.Length);
Console.WriteLine(built < glued);

static long Measure(Action action)
{
    var before = GC.GetAllocatedBytesForCurrentThread();
    action();
    return GC.GetAllocatedBytesForCurrentThread() - before;
}
```

```output
500
True
```

```notes
9 = "A new string per turn."
```

## trap-collector.cs

{{quiz:c3-trap-1}}

## incident-replies.log

{{quiz:c3-incident-1}}

# Allocations you did not write

- Boxing creates objects.
- So do captures and queries.
- Measure in the hot loop.

## idea.md

```md
# Hidden ones
- Putting an `int` in an `object` boxes it: a new object.
- `params int[]` builds an array on each call with loose arguments; `params ReadOnlySpan<int>` needs none.
- A lambda that uses an outside variable (a closure) needs an object to hold the capture.
- LINQ builds iterators and delegates; `ToList` and a fully read `OrderBy` also build buffers.
- None of this is an error. In code that runs all the time, measure and, if it weighs, write the loop.
- See the .NET docs, "Avoid memory allocations and data copies".
```

```notes
6 = "First the number, then the change."
```

## Hidden.cs

```csharp
object kept = "";
var total = 0;
var limit = 2;
int[] sizes = [1, 2, 3, 4];

var boxing = Measure(() => kept = limit);
var array = Measure(() => total = WithArray(limit, limit));
var span = Measure(() => total = WithSpan(limit, limit));
var query = Measure(() => total = sizes.Where(s => s > limit).Sum());
var loop = Measure(() =>
{
    total = 0;
    foreach (var size in sizes)
    {
        if (size > limit)
        {
            total += size;
        }
    }
});

Console.WriteLine($"boxing {boxing > 0}");
Console.WriteLine($"params array {array > 0}");
Console.WriteLine($"params span {span > 0}");
Console.WriteLine($"query {query > 0}");
Console.WriteLine($"loop {loop > 0}");

int WithArray(params int[] values)
{
    kept = values;
    return values.Length;
}

static int WithSpan(params ReadOnlySpan<int> values) => values.Length;

static long Measure(Action action)
{
    action();
    var before = GC.GetAllocatedBytesForCurrentThread();
    action();
    return GC.GetAllocatedBytesForCurrentThread() - before;
}
```

```output
boxing True
params array True
params span False
query True
loop False
```

```notes
6 = "The integer goes into a box."
9 = "Capturing `limit` and querying allocate."
10 = "The same work, no allocation."
```

## incident-tick.log

{{quiz:c4-incident-1}}

# Extra: stack-only structs

- `ref struct` stays on the stack.
- It can hold spans.
- Pipelines manage buffers.

## idea.md

```md
# `ref struct`
- A `ref struct`, like `Span<T>` itself, lives only on the stack.
- It cannot be a field of a class, be boxed or be captured by a lambda.
- Since C# 13 it can be declared in an async method, but it cannot cross an `await`.
- A `ref struct` is still a struct: assigning it or passing it by value copies it.
- `System.IO.Pipelines` reads a stream into reused blocks and keeps what is left of an incomplete message.
- See the .NET docs, "ref struct types" and "System.IO.Pipelines".
```

```notes
3 = "The rules protect the memory it looks at."
```

## Fields.cs

```csharp
var cursor = new Cursor("a1,b22,c333");
while (cursor.TryNext(out var field))
{
    Console.WriteLine(field.Length);
}

ref struct Cursor(ReadOnlySpan<char> text)
{
    private ReadOnlySpan<char> _rest = text;

    public bool TryNext(out ReadOnlySpan<char> field)
    {
        if (_rest.IsEmpty)
        {
            field = default;
            return false;
        }

        var comma = _rest.IndexOf(',');
        field = comma < 0 ? _rest : _rest[..comma];
        _rest = comma < 0 ? default : _rest[(comma + 1)..];
        return true;
    }
}
```

```output
2
3
4
```

```notes
7 = "A struct holding a span."
21 = "Moves on without copying text."
```
