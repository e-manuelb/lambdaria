+++
title = "LINQ"
npc = "Master Nilza Sieve"
hello = [
  "A query is a recipe, not the finished dish.",
  "Always ask when it runs, how many times and where.",
]
after = "Good. Keep the result when you will use it again, group instead of counting by hand and know where the query runs."

[techniques.csharp-materialize-before-reusing]
name = "Keep it before reusing"
desc = "If a query will be walked more than once, build the list once with `ToList` and use the list."

[techniques.csharp-group-instead-of-hand-loops]
name = "Group, do not count by hand"
desc = "`GroupBy`, `CountBy` and `AggregateBy` do in one pass what hand-built loops do with more mistakes."

[techniques.csharp-know-where-the-query-runs]
name = "Know where the query runs"
desc = "`IQueryable` hands the query to a provider; `IEnumerable` runs in your process."
+++

# Filter and transform

- Each operator takes a sequence and gives back another.
- A query reads top to bottom.
- Some operators return a single value.

## ideia.md

```md
# Filter and transform
- LINQ is a set of methods on `IEnumerable<T>`, such as `Where`, `Select` and `OrderBy`, that take lambdas.
- `Where` filters, `Select` transforms, `OrderBy` and `OrderByDescending` sort, `Take(n)` takes the first `n`.
- `First` throws when nothing fits; `FirstOrDefault` returns the type's default, or the value you pass.
- `Any` answers whether one exists; `Sum` adds up; `DefaultIfEmpty` puts a default into an empty sequence.
- See the .NET docs, \"Language Integrated Query (LINQ)\".
```

```notes
2 = "Each operator is a method; the lambda states the rule."
```

## Filter.cs

```csharp
int[] ages = [31, 15, 42, 18];
var adults = ages.Where(a => a >= 18).OrderBy(a => a).Select(a => $"#{a}");
Console.WriteLine(string.Join(" ", adults));
```

```output
#18 #31 #42
```

```notes
2 = "Filter, sort and format, in that order."
```

## Search.cs

```csharp
string[] crew = ["Ana", "Rui"];
Console.WriteLine(crew.First(n => n.StartsWith('R')));
Console.WriteLine(crew.FirstOrDefault(n => n.StartsWith('Z')) ?? "nobody");
Console.WriteLine(crew.Any(n => n.Length > 5));
Console.WriteLine(crew.Sum(n => n.Length));
```

```output
Rui
nobody
False
6
```

```notes
3 = "With no match, a `string` comes back as `null`."
```

# Deferred execution

- Building the query does not run it.
- Each read runs it all again.
- `ToList` takes a snapshot.

## ideia.md

```md
# Deferred execution
- `Where` and `Select` only keep the recipe. Elements flow when someone walks the query.
- `foreach`, `Count`, `Sum`, `Max` or `ToList` walk it. Each one starts from the beginning.
- The query reads the source as it is when walked, not as it was when written.
- `ToList` and `ToArray` keep the result in a new collection, computed once.
- `ElementAt(i)` on a query walks up to position `i`.
```

```notes
3 = "Walking is what fires the query."
```

## Deferred.cs

```csharp
int[] parcels = [1, 2, 3];
var labels = parcels.Select(p =>
{
    Console.WriteLine($"printing {p}");
    return p * 10;
});
Console.WriteLine("query ready");
foreach (var label in labels.Take(2))
{
    Console.WriteLine($"got {label}");
}
```

```output
query ready
printing 1
got 10
printing 2
got 20
```

```notes
7 = "Up to here the lambda has printed nothing."
8 = "One element at a time, and only the two asked for."
```

## Snapshot.cs

```csharp
var prices = new List<int> { 3, 8 };
var live = prices.Where(p => p > 5);
var snapshot = prices.Where(p => p > 5).ToList();
prices.Add(9);
Console.WriteLine($"{live.Count()} {snapshot.Count}");
```

```output
2 1
```

```notes
3 = "`ToList` runs now."
5 = "The live query sees the 9."
```

## trap-quote.cs

{{quiz:c2-trap-1}}

## incident-queue.log

{{quiz:c2-incident-1}}

## incident-notices.log

{{quiz:c2-incident-2}}

# Group and join

- A group has a key and items.
- There are ways to count and add up by key.
- Joins match two sequences.

## ideia.md

```md
# Group and join
- `GroupBy` gives groups, each with a `Key` and its items, in the order the keys first appear.
- `CountBy` and `AggregateBy` (.NET 9) return key and total pairs without building groups.
- `Join` keeps only matching pairs; `LeftJoin` (.NET 10) keeps the whole left side; `FullJoin` (.NET 11) keeps both.
- The missing side arrives as the type's default.
- `ToDictionary` stores by key; `Chunk(n)` cuts into blocks of up to `n`.
- See the .NET docs, \"Standard query operators overview\".
```

```notes
3 = "Counting by key spares you a hand-built dictionary."
```

## Groups.cs

```csharp
(string Item, int Price)[] sales = [("tea", 3), ("pie", 5), ("tea", 4)];
foreach (var group in sales.GroupBy(s => s.Item))
{
    Console.WriteLine($"{group.Key}: {group.Count()}");
}
var totals = sales.AggregateBy(s => s.Item, 0, (sum, s) => sum + s.Price).ToDictionary();
Console.WriteLine($"{totals["tea"]} {totals["pie"]}");
var counts = sales.CountBy(s => s.Item).ToDictionary();
Console.WriteLine($"{counts["tea"]} {sales.Chunk(2).Count()}");
```

```output
tea: 2
pie: 1
7 5
2 2
```

```notes
6 = "A sum per key, starting at 0."
9 = "Three sales in blocks of 2 make two blocks."
```

## Joins.cs

```csharp
(int Id, string Name)[] people = [(1, "Ana"), (2, "Rui")];
(int Owner, string Pet)[] pets = [(1, "Mia"), (3, "Rex")];
var matched = people.Join(pets, p => p.Id, x => x.Owner, (p, x) => $"{p.Name}+{x.Pet}");
var left = people.LeftJoin(pets, p => p.Id, x => x.Owner, (p, x) => $"{p.Name}+{x.Pet ?? "-"}");
var all = people.FullJoin(pets, p => p.Id, x => x.Owner, (p, x) => $"{p.Name ?? "-"}+{x.Pet ?? "-"}");
Console.WriteLine(string.Join(" ", matched));
Console.WriteLine(string.Join(" ", left));
Console.WriteLine(string.Join(" ", all));
```

```output
Ana+Mia
Ana+Mia Rui+-
Ana+Mia Rui+- -+Rex
```

```notes
4 = "Rui has no pet and stays in the list."
```

# Where the query runs

- `IEnumerable` runs the lambda here.
- `IQueryable` keeps the query as data.
- Sometimes a `foreach` says it better.

## ideia.md

```md
# Where the query runs
- Over `IEnumerable<T>`, the lambda is code that runs in your process, item by item.
- Over `IQueryable<T>`, the lambda becomes an expression tree that a provider translates, to SQL in EF Core for example.
- A lambda with a `{ }` block cannot become a tree.
- After `AsEnumerable` or `ToList`, the rest of the query runs in memory.
- If a loop must stop midway and do several things, a `foreach` can be clearer.
- The same chaining idea, without SQL, in Lambdaria: the iterators in `crates/content/src/check.rs`, and in the Java track the \"lambdas-and-streams\" master.
```

```notes
3 = "The tree is data: the provider reads it."
```

## Tree.cs

```csharp
int[] stock = [2, 7, 9];
var here = stock.Where(n => n > 5);
var there = stock.AsQueryable().Where(n => n > 5);
Console.WriteLine(here is IQueryable<int>);
Console.WriteLine(there.Expression);
```

```output
False
System.Int32[].Where(n => (n > 5))
```

```notes
5 = "The lambda shows up as text: it was kept as a tree."
```

## incident-customers.log

{{quiz:c4-incident-1}}

# Extra: query syntax

- There is a form with `from` and `select`.
- It turns into method calls.
- Most operators pull one item at a time.

## ideia.md

```md
# Extra: query syntax
- `from x in xs where ... orderby ... select ...` is another way to write `Where`, `OrderBy` and `Select`.
- The compiler translates it into method calls, in the order of the clauses.
- Not every operator has a keyword: `Count` and `First` stay as methods.
- In LINQ to Objects, operators such as `Where` and `Select` pull from the previous one only when asked for the next item; `OrderBy` has to read them all first. The next master shows how to write an iterator, and its chapter "Closures" shows what a lambda keeps.
```

```notes
2 = "Both forms give the same result."
```

## Syntax.cs

```csharp
string[] fruit = ["pear", "fig", "apple"];
var query =
    from f in fruit
    where f.Length > 3
    orderby f
    select f.ToUpperInvariant();
Console.WriteLine(string.Join(",", query));
```

```output
APPLE,PEAR
```

```notes
4 = "Becomes a `Where`."
```
