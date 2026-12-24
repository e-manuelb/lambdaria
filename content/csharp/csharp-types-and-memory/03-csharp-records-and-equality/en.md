+++
title = "When two values are the same"
npc = "Master Irene Facetas"
hello = [
  "Two cards with the same data. Are they the same card? It depends on whom you ask.",
  "Here you choose the answer: by address or by content. And then you leave the key alone.",
]
after = "Good. Data with value equality becomes a `record`, the mandatory is `required` and the key never changes."

[techniques.records-for-value-data]
name = "Records for data with value equality"
desc = "A `record` compares field by field and generates `ToString` and `with`. Use it when the content, not the object, is the identity."

[techniques.required-instead-of-half-built-object]
name = "required instead of a half-built object"
desc = "Mark with `required` what the object needs to make sense. The compiler refuses an incomplete creation."

[techniques.never-mutate-a-dictionary-key]
name = "Never mutate a dictionary key"
desc = "A dictionary finds a key by its hash. If the content changes after insertion, the lookup fails. Use immutable keys."
+++

# record

- A `record` compares by value.
- `with` creates a changed copy.
- It knows how to show itself.

## ideia.md

```md

# record
- `record Card(string Name, int Level);` declares a class with properties that are read-only after creation, a constructor and value equality.
- `==` and `Equals` compare the data, not the addresses.
- `ToString` lists the properties, good for logs.
- Deconstruction splits the record into variables: `var (name, level) = card;`.
- `card with { Level = 2 }` copies and changes only what is written.
- Compare with Rust: `Lang`, in `crates/shared/src/lang.rs`, derives `PartialEq`, `Eq` and `Hash`.
- See the .NET docs, "Records".
```

```notes
3 = "A plain `class` would compare the addresses."
6 = "The original is not touched."
```

## Cards.cs

```csharp
var a = new Card("Nina", 1);
var b = new Card("Nina", 1);
var c = a with { Level = 2 };
Console.WriteLine($"{a == b} {ReferenceEquals(a, b)}");
Console.WriteLine(c);
var (name, level) = c;
Console.WriteLine($"{name} {level}");

record Card(string Name, int Level);
```

```output
True False
Card { Name = Nina, Level = 2 }
Nina 2
```

```notes
4 = "Same data, different objects."
5 = "`ToString` is generated."
```

# record struct and init

- A `record struct` is a value.
- `init` works only at creation.
- `required` demands what is missing.

## ideia.md

```md
# record struct and init
- A `record struct` is a `record` copied like a struct. Its properties can be changed.
- A `readonly record struct` is the same with no changes allowed: the common choice for small values.
- `init` is a `set` that works only while the object is created. After that it is compile error CS8852.
- `required` on an `init` property forces it to be filled: the object is born complete or not at all.
- Immutable is easier to share: nobody changes what you saw.
- See the .NET docs, "init keyword".
```

```notes
3 = "Common for coordinates, money and identifiers."
5 = "`init` opens the door only at creation."
```

## Point.cs

```csharp
var origin = new Point(0, 0);
var step = origin with { X = 3 };
var loose = new Cursor(1, 1);
var other = loose;
other.X = 7;
Console.WriteLine($"{origin.X} {step.X} {loose.X} {other.X}");

readonly record struct Point(int X, int Y);

record struct Cursor(int X, int Y);
```

```output
0 3 1 7
```

```notes
2 = "A changed copy, the original stays."
5 = "A plain `record struct` allows changes."
```

## Plate.cs

```csharp
var plate = new Plate { Code = "K7" };
plate.Code = "M2";

class Plate
{
    public required string Code { get; init; }
}
```

```output
Plate.cs(2,1): error CS8852: Init-only property or indexer 'Plate.Code' can only be assigned in an object initializer, or on 'this' or 'base' in an instance constructor or an 'init' accessor.
```

```notes
2 = "After creation, `init` accepts no write."
6 = "Mandatory and fixed."
```

# Equals and GetHashCode

- `==` on a class compares addresses.
- Your own equality asks for both.
- `IEquatable<T>` makes it plain.

## ideia.md

```md
# Equals and GetHashCode
- On a `class`, `==` and `Equals` compare references unless you say otherwise.
- When you override `Equals`, override `GetHashCode` too: equal objects must have the same hash. The compiler warns with CS0659.
- The hash only picks the drawer. `Equals` confirms inside it.
- Different values may share a hash, but equal values can never have different hashes.
- `IEquatable<T>` offers a typed `Equals`, with no conversion.
- A `record` comes with all of this.
- See the .NET docs, "Equality comparisons".
```

```notes
3 = "The collection relies on this pair."
4 = "First the drawer, then the comparison."
```

## Stamps.cs

```csharp
var a = new Stamp("BR");
var b = new Stamp("BR");
Console.WriteLine($"{a == b} {a.Equals(b)}");
var seen = new HashSet<Stamp> { a };
Console.WriteLine(seen.Contains(b));

class Stamp(string country) : IEquatable<Stamp>
{
    public string Country { get; } = country;
    public bool Equals(Stamp? other) => other is not null && other.Country == Country;
    public override bool Equals(object? obj) => Equals(obj as Stamp);
    public override int GetHashCode() => Country.GetHashCode();
}
```

```output
False True
True
```

```notes
3 = "`==` still compares addresses: it was not overridden."
5 = "The set uses the hash and `Equals`."
```

## trap-coupon.cs

{{quiz:c3-trap-1}}

## incident-orders.log

{{quiz:c3-incident-1}}

# Keys that change

- The hash is computed on insertion.
- Changing the data loses the key.
- A key should be immutable.

## ideia.md

```md

# Keys that change
- On insertion, a `Dictionary` or `HashSet` computes the key's hash and stores it in the matching drawer.
- If a field used in the hash changes later, the lookup searches another drawer.
- The item is still there, counted in `Count`, but it is not found.
- A `record` with `set` suffers too: the hash comes from the current fields.
- Use immutable keys: `string`, numbers, `readonly record struct`.
- If you must change it, remove, change and insert again.
- See the .NET docs, about `Dictionary<TKey,TValue>`.
```

```notes
4 = "Gone to the lookup, present in the collection."
7 = "Order matters: take it out first."
```

## Key.cs

```csharp
var room = new Room { Number = 1 };
var taken = new HashSet<Room> { room };
room.Number = 2;
Console.WriteLine(taken.Contains(room));
Console.WriteLine(taken.Count);

record Room
{
    public int Number { get; set; }
}
```

```output
False
1
```

```notes
3 = "The hash changed after it was stored."
4 = "The lookup goes to the wrong drawer."
```

## incident-booking.log

{{quiz:c4-incident-1}}

# Extra: collections inside

- A list field compares the address.
- `EqualityComparer<T>.Create` builds one.
- A dictionary accepts yours.

## ideia.md

```md

# Collections inside
- The equality of a `record` compares each field with the default comparer of the field's type.
- For a `List<T>`, that default is the reference: lists with the same items are "different".
- To compare the items, use `SequenceEqual` or override `Equals` and `GetHashCode` in the record.
- `EqualityComparer<T>.Create(equals, hash)` creates a comparer from two functions, and it can go to a `HashSet` or `Dictionary`.
- `ToList()` makes a new list with the same items.
- See the .NET docs, "EqualityComparer<T>".
```

```notes
3 = "Same content, different objects."
5 = "Whoever uses the collection picks the comparer."
```

## Teams.cs

```csharp
var a = new Team("A", new List<string> { "Bia" });
var b = new Team("A", new List<string> { "Bia" });
Console.WriteLine($"{a == b} {a.Members.SequenceEqual(b.Members)}");

var byName = EqualityComparer<Team>.Create(
    (x, y) => x!.Name == y!.Name,
    t => t.Name.GetHashCode());
var teams = new HashSet<Team>(byName) { a, b };
Console.WriteLine(teams.Count);

record Team(string Name, List<string> Members);
```

```output
False True
1
```

```notes
3 = "The record compares the two lists by reference."
6 = "`!` is safe here: the set gets no `null` in this example."
```

## incident-cache.log

{{quiz:c5-incident-1}}
