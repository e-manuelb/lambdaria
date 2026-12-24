+++
title = "Contracts, inheritance and unions"
npc = "Master Caio Lapidar"
hello = [
  "Many types, one question: who does what? There are three ways to answer.",
  "The last one is new: a closed list of cases, with the compiler counting them one by one.",
]
after = "Good. Sealed by default, `override` rather than hiding, and a union instead of a type flag."

[techniques.sealed-by-default]
name = "Sealed by default"
desc = "Mark classes `sealed` and open only those built for inheritance. Nobody starts depending on a point you did not plan."

[techniques.union-with-exhaustive-switch]
name = "A union with an exhaustive switch"
desc = "When a value is one of a few cases, declare a union and handle each with no `_`. A new case becomes a warning on every `switch`."

[techniques.override-rather-than-hide]
name = "override rather than hide"
desc = "To change inherited behaviour, use `virtual` and `override`. `new` only hides: a call through the base type ignores your method."
+++

# Interfaces

- An interface is a contract.
- A class can have several.
- It can carry a default method.

## ideia.md

```md
# Interfaces
- An interface lists what a type can do, without saying how.
- Whoever uses the interface need not know the concrete type.
- An explicit implementation, `int IMeasure.Value()`, is visible only through the interface. It helps when two contracts share a name.
- An interface method may have a body: it is the default, used by whoever writes none.
- That default is also visible only through the interface.
- By convention the name starts with `I`.
- See the .NET docs, "Interfaces".
```

```notes
2 = "The contract separates the what from the how."
5 = "Adding a method this way does not break existing implementers."
```

## Alarms.cs

```csharp
IAlarm[] alarms = [new Bell(), new Siren()];
foreach (var alarm in alarms)
{
    Console.WriteLine($"{alarm.Ring()} {alarm.Volume()}");
}

interface IAlarm
{
    string Ring();
    int Volume() => 5;
}

class Bell : IAlarm
{
    public string Ring() => "ding";
}

class Siren : IAlarm
{
    public string Ring() => "wee";
    public int Volume() => 9;
}
```

```output
ding 5
wee 9
```

```notes
10 = "A default method."
21 = "The siren replaces the default."
```

## incident-discount.log

{{quiz:c1-incident-1}}

# Inheritance

- `virtual` opens, `override` replaces.
- `new` only hides.
- `sealed` closes.

## ideia.md

```md

# Inheritance
- `class Cat : Animal` inherits the members of `Animal`. `abstract` marks a class that is never created directly, or a method with no body.
- Only a `virtual` or `abstract` method can be replaced with `override`: the call follows the real type of the object.
- `new` hides the base method: through a variable of the base type, the base one runs.
- Hiding without writing `new` raises warning CS0108.
- `base.Method()` calls the inherited version.
- `sealed` stops another class from inheriting. Seal by default and open on purpose.
- See the .NET docs, "Inheritance".
```

```notes
3 = "The choice happens at run time."
4 = "The choice uses the type of the variable."
```

## Pets.cs

```csharp
Animal pet = new Cat();
Console.WriteLine($"{pet.Speak()} {pet.Walk()}");
Cat cat = (Cat)pet;
Console.WriteLine(cat.Walk());

class Animal
{
    public virtual string Speak() => "...";
    public string Walk() => "walks";
}

sealed class Cat : Animal
{
    public override string Speak() => "meow, " + base.Speak();
    public new string Walk() => "jumps";
}
```

```output
meow, ... walks
jumps
```

```notes
2 = "`Speak` follows the object; `Walk` follows the variable."
15 = "`new` says the hiding was on purpose."
```

## Silent.cs

```csharp
Console.WriteLine(new Cat().Walk());

class Animal
{
    public string Walk() => "walks";
}

class Cat : Animal
{
    public string Walk() => "jumps";
}
```

```output
Silent.cs(10,19): warning CS0108: 'Cat.Walk()' hides inherited member 'Animal.Walk()'. Use the new keyword if hiding was intended.
```

```notes
10 = "No `new` and no `override`: the compiler is suspicious."
```

## trap-fee.cs

{{quiz:c2-trap-1}}

# Patterns

- `is` tests and declares.
- `switch` matches shapes.
- Lists match too.

## ideia.md

```md
# Patterns
- `thing is Cat c` tests the type and creates the variable at once.
- A property pattern, `{ Age: > 3 }`, looks inside the object.
- Relational patterns use `<` and `>`, and `and`, `or`, `not` combine.
- List patterns match the shape of an array: `[var a, .., var z]`.
- A `switch` tests from top to bottom.
- See the .NET docs, "Pattern matching overview".
```

```notes
2 = "No cast written."
5 = "The two dots accept any amount."
```

## Inputs.cs

```csharp
object[] inputs = [7, "hi", new[] { 1, 2, 3 }, -4, 2.5];
foreach (var item in inputs)
{
    Console.WriteLine(item switch
    {
        int n and > 0 => "positive",
        int => "other integer",
        string { Length: < 3 } => "short",
        int[] and [var a, .., var z] => $"{a} to {z}",
        _ => "?",
    });
}
```

```output
positive
short
1 to 3
other integer
?
```

```notes
6 = "Type and condition together."
9 = "First and last of the array."
```

# Unions

- A union is a closed list.
- The `switch` must cover it all.
- `closed` closes a hierarchy.

## ideia.md

```md

# Unions
- `union Delivery(Post, Counter, Bike);` is a value holding exactly one of the three types. It is from C# 15.
- Each case converts to the union by itself, and the `switch` looks at the value inside.
- With every case written, no `_` is needed. If one is missing, the compiler warns with CS8509.
- Avoid `_` here: it hides the new case.
- A `closed record` base does the same for inheritance: only types declared with it derive, and the `switch` can be complete.
- See the .NET docs, "Union types" and "What's new in C# 15".
```

```notes
2 = "Three types with no common base."
5 = "A `_` would take the new case without complaining."
```

## Deliveries.cs

```csharp
Delivery[] queue = [new Post(3), new Counter()];
foreach (var delivery in queue)
{
    Console.WriteLine(delivery switch
    {
        Post p => $"post in {p.Days} days",
        Counter => "pick up at the counter",
    });
}

record Post(int Days);
record Counter;
union Delivery(Post, Counter);
```

```output
post in 3 days
pick up at the counter
```

```notes
13 = "The list of cases is the whole union."
```

## Missing.cs

```csharp
Delivery delivery = new Counter();
Console.WriteLine(delivery switch
{
    Post => "post",
    Counter => "counter",
});

record Post;
record Counter;
record Bike;
union Delivery(Post, Counter, Bike);
```

```output
Missing.cs(2,28): warning CS8509: The switch expression does not handle all possible values of its input type (it is not exhaustive). For example, the pattern 'Bike' is not covered.
```

```notes
11 = "`Bike` joined the union and the `switch` does not know."
```

## Closed.cs

```csharp
Signal signal = new Green();
Console.WriteLine(signal switch
{
    Green => "go",
    Red => "stop",
});

closed record Signal;
sealed record Green : Signal;
sealed record Red : Signal;
```

```output
go
```

```notes
8 = "Nobody outside can create another signal."
```

## incident-billing.log

{{quiz:c4-incident-1}}

# Extra: extend and compose

- Extension members add methods.
- To compose is to have a field.
- To inherit is to be.

## ideia.md

```md

# Extend and compose
- An `extension(string text)` block in a static class adds members to a type you do not control. It is from C# 14.
- The call looks like a method of the type itself.
- The member cannot see the private fields of the type.
- Composition: the class keeps another in a field and uses what it offers. It tends to break less than a deep inheritance tree.
- Inherit when the new type really is a case of the old one.
- See the .NET docs, "Extension members".
```

```notes
2 = "Without inheriting and without altering the type."
5 = "Swapping the part does not touch a tree."
```

## Extension.cs

```csharp
Console.WriteLine("ana".Shout());
Console.WriteLine("ana".Size);

static class TextExtensions
{
    extension(string text)
    {
        public string Shout() => text.ToUpper() + "!";
        public int Size => text.Length;
    }
}
```

```output
ANA!
3
```

```notes
2 = "Properties can be added too."
```

## Composition.cs

```csharp
var report = new Report(new Header("Sales"));
Console.WriteLine(report.Text(3));

sealed class Header(string title)
{
    public string Line => $"== {title} ==";
}

sealed class Report(Header header)
{
    public string Text(int total) => $"{header.Line} total {total}";
}
```

```output
== Sales == total 3
```

```notes
9 = "It has a header, it is not a header."
```

## incident-report.log

{{quiz:c5-incident-1}}
