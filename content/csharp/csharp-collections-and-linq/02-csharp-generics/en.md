+++
title = "Generics"
npc = "Master Caio Mold"
hello = [
  "One mold serves many types without forgetting which is which.",
  "Ask a type only for what the code uses. The rest is a shackle.",
]
after = "Good. One method instead of three copies, the smallest constraint that works and the read-only view when you only read."

[techniques.csharp-type-parameter-over-object]
name = "A type parameter instead of object"
desc = "`T` keeps the real type, with no casts and no box for values."

[techniques.csharp-smallest-constraint-that-works]
name = "The smallest constraint that works"
desc = "Constrain only what the method body uses."

[techniques.csharp-ask-for-the-read-only-view]
name = "Ask for the read-only view"
desc = "To only read, ask for `IEnumerable<T>` or `IReadOnlyList<T>`, which accept lists of derived types."

[techniques.csharp-generic-math-over-copied-overloads]
name = "Generic math instead of copies"
desc = "One method with `INumber<T>` replaces identical overloads for each numeric type."
+++

# Generic types and methods

- `T` is a type to fill in.
- The compiler infers `T`.
- `default` is the zero value of `T`.

## ideia.md

```md
# Generic types and methods
- `class Pile<T>` and `Swap<T>(...)` leave the type open until it is used.
- `new Pile<int>()` creates a pile of integers only, with no casts; `Pile<int>` and `Pile<string>` are different types.
- In a method, the compiler infers `T` from the arguments, and you may write `Method<long>(5)` to choose.
- `default(T)` is `0` for numbers, `false` for `bool` and `null` for references.
- A method that returns `default` can confuse absence with a real value.
- See the .NET docs, "Generic type parameters".
```

```notes
4 = "At the call, the argument's type fills `T`."
```

## Pile.cs

```csharp
var plates = new Pile<string>();
plates.Put("deep");
plates.Put("flat");
Console.WriteLine(plates.Take());

class Pile<T>
{
    private readonly List<T> _items = [];

    public void Put(T item) => _items.Add(item);

    public T Take()
    {
        var top = _items[^1];
        _items.RemoveAt(_items.Count - 1);
        return top;
    }
}
```

```output
flat
```

```notes
1 = "Here `T` is `string`."
14 = "`^1` is the last item."
```

## Default.cs

```csharp
Show<int>();
Show<bool>();
Show<string>();

static void Show<T>() => Console.WriteLine($"[{default(T)}]");
```

```output
[0]
[False]
[]
```

```notes
3 = "A `null` shows up empty in the text."
```

## incident-sensor.log

{{quiz:c1-incident-1}}

# Constraints

- `where` says what `T` can do.
- Without a constraint, `T` is just an `object`.
- Each constraint opens operations.

## ideia.md

```md
# Constraints
- `where T : IComparable<T>` requires an interface; a base class works too.
- `where T : class` accepts reference types; `struct`, only non-nullable value types; `notnull`, types that are not nullable.
- `where T : new()` requires a public parameterless constructor and allows `new T()`. It goes last.
- A wrong type is reported at compile time. With nullability, `string?` under `class` or `notnull`, and `int?` under `notnull`, only warn (CS8634, CS8714): the program still compiles and runs.
- See the .NET docs, "Constraints on type parameters".
- Compare in the Rust track: the master "Generics and traits" states what `T` must do with trait bounds.
```

```notes
2 = "Without `where`, only the members of `object` exist."
```

## Largest.cs

```csharp
Console.WriteLine(Largest(3, 9));
Console.WriteLine(Largest("kiwi", "fig"));

static T Largest<T>(T a, T b) where T : IComparable<T> =>
    a.CompareTo(b) >= 0 ? a : b;
```

```output
9
kiwi
```

```notes
4 = "The constraint unlocks `CompareTo`."
```

## NoConstraint.cs

```csharp
static T Largest<T>(T a, T b) => a > b ? a : b;

Console.WriteLine(Largest(3, 9));
```

```output
NoConstraint.cs(1,34): error CS0019: Operator '>' cannot be applied to operands of type 'T' and 'T'
```

```notes
1 = "Any `T` could arrive, so there is no `>`."
```

# Variance

- A list of cats is not a list of animals.
- Read-only views accept the derived type.
- Receive-only goes the other way.

## ideia.md

```md
# Variance
- A `List<Cat>` is not a `List<Animal>`: a list accepts writes.
- `IEnumerable<out T>` and `IReadOnlyList<out T>` only hand items out, so a list of cats fits where animals are asked for.
- `Action<in T>` only takes in: an action that handles any animal works as an action for cats.
- `out` marks what comes out; `in`, what goes in.
- Variance applies to reference types.
- See the .NET docs, "Covariance and contravariance in generics".
```

```notes
2 = "If it were allowed, someone could put a dog among the cats."
```

## Shelter.cs

```csharp
List<Cat> cats = [new("Mia"), new("Tom")];
IEnumerable<Animal> animals = cats;
Action<Animal> call = a => Console.WriteLine(a.Name);
Action<Cat> callCat = call;
Console.WriteLine(animals.Count());
callCat(cats[0]);

record Animal(string Name);

record Cat(string Name) : Animal(Name);
```

```output
2
Mia
```

```notes
2 = "Read-only: safe."
4 = "Whoever handles animals handles cats."
```

## trap-payments.cs

{{quiz:c3-trap-1}}

# Generic math

- Interfaces can require static members.
- `INumber<T>` opens arithmetic on `T`.
- One method stands for several copies.

## ideia.md

```md
# Generic math
- A `static abstract` member in an interface is fulfilled by a static member of each type.
- A generic constrained to it writes `T.Member`.
- `INumber<T>`, from `System.Numerics`, gives `+`, `-`, `*`, `/`, comparison and `T.Zero`.
- An `int` literal does not become a `T` by itself: use `T.CreateChecked(value)`.
- So one sum serves `int`, `decimal` and `double`.
- See the .NET docs, "Generic math".
```

```notes
3 = "`T.Name` calls the member of the type itself."
```

## Sum.cs

```csharp
using System.Numerics;

Console.WriteLine(Add([1, 2, 3]));
Console.WriteLine(Add([1.5, 2.5]));

static T Add<T>(T[] values) where T : INumber<T>
{
    var sum = T.Zero;
    foreach (var value in values)
    {
        sum += value;
    }
    return sum;
}
```

```output
6
4
```

```notes
8 = "Zero of the right type."
```

## Unit.cs

```csharp
Console.WriteLine(Label<Meter>(3));
Console.WriteLine(Label<Liter>(2));

static string Label<T>(int n) where T : IUnit => $"{n} {T.Symbol}";

interface IUnit
{
    static abstract string Symbol { get; }
}

class Meter : IUnit
{
    public static string Symbol => "m";
}

class Liter : IUnit
{
    public static string Symbol => "L";
}
```

```output
3 m
2 L
```

```notes
8 = "Each type must have its own."
```

## incident-totals.log

{{quiz:c4-incident-1}}

# Extra: generic or interface

- Value types get their own code.
- References share the same code.
- An interface is enough to mix types.

## ideia.md

```md
# Extra: generic or interface
- The runtime generates separate code for each value type, and one for all references.
- That is why a `List<int>` keeps its numbers without a box.
- A variable of the interface type accepts different types in one list.
- A generic keeps the exact type: a `Coffee` goes in, a `Coffee` comes out.
- If a method only uses the behaviour and returns no item, the interface is enough.
- `ReferenceEquals(a, b)` takes two `object` values and asks whether they are the same object.
- See the .NET docs, "Generics in the runtime".
```

```notes
2 = "For values, the code is specialized, with no box."
```

## Drinks.cs

```csharp
IDrink[] table = [new Coffee(), new Juice()];
foreach (var drink in table)
{
    Serve(drink);
}

static void Serve(IDrink drink) => Console.WriteLine(drink.Name);

interface IDrink
{
    string Name { get; }
}

class Coffee : IDrink
{
    public string Name => "coffee";
}

class Juice : IDrink
{
    public string Name => "juice";
}
```

```output
coffee
juice
```

```notes
1 = "Different types, one list."
7 = "No `T`: it returns nothing."
```

## incident-cache.log

{{quiz:c5-incident-1}}
