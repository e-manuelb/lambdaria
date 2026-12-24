+++
title = "Methods, classes and properties"
npc = "Master Delfina Arruda"
hello = [
  "Sit. A program that does everything in one long list soon forgets what it was doing.",
  "We will give each job a name, then give the data a home that guards it.",
]
after = "Good. Name the arguments that look alike, keep data behind properties, and give a class what it needs when you create it."

[techniques.named-arguments-for-look-alike-parameters]
name = "Name look-alike arguments"
desc = "When two parameters have the same type, the compiler accepts them swapped. Write `Method(width: 3, height: 4)` so the call says which is which."

[techniques.properties-not-getter-setter-methods]
name = "Properties, not get and set methods"
desc = "Expose data as `{ get; set; }`. A later check goes inside `set`, using `field`, and no caller changes."

[techniques.primary-constructor-for-simple-dependencies]
name = "Primary constructor for what a class uses"
desc = "Write `class Name(string value)` when a class only needs to receive something and use it. Treat the parameter as read only: an assignment stays for the next call."
+++

# Methods

- A method names a job, takes parameters and may return a value.
- Parameters can have a default value.
- Arguments can be passed by name.

## ideia.md

```md
# Methods
- `int Area(int width, int height)` says the type it returns, its name and its parameters. `return` hands the value back. `void` returns nothing.
- `int copies = 1` is an optional parameter: the caller may leave it out. Optional ones come after the required ones.
- A named argument, `height: 4`, may be written in any order. A plain argument cannot follow a named one that is out of its place.
- Two parameters of the same type can be swapped without any error. Naming them shows the intent.
- `params int[] points` accepts any number of values. `int[]` is an array, a row of `int` values. C# 13 allows other collections too.
- A method written among the top-level statements works like any other, and may sit below its calls.
- See the .NET docs, "Methods (C# programming guide)".
```

```notes
2 = "The header: return type, name, parameters."
5 = "The compiler checks types, not meaning."
```

## Area.cs

```csharp
Console.WriteLine(Area(3, 4));
Console.WriteLine(Area(height: 10, width: 2));

int Area(int width, int height)
{
    return width * height;
}
```

```output
12
20
```

```notes
2 = "Named arguments, in the other order."
```

## Banner.cs

```csharp
Announce("lights");
Announce("lights", 2);

void Announce(string word, int times = 1)
{
    for (int i = 0; i < times; i++)
    {
        Console.Write($"{word} ");
    }
    Console.WriteLine();
}
```

```output
lights 
lights lights 
```

```notes
1 = "`times` takes its default, 1."
```

## Sum.cs

```csharp
Console.WriteLine(Sum(2, 3, 5));
Console.WriteLine(Sum());

int Sum(params int[] points)
{
    int total = 0;
    foreach (int point in points)
    {
        total += point;
    }
    return total;
}
```

```output
10
0
```

```notes
2 = "With no values the array is empty."
```

## trap-mail.cs

{{quiz:c1-trap-1}}

# Out values and small functions

- `out` hands back one more value.
- A local function lives inside other code.
- `=>` writes a short body.

## ideia.md

```md
# Out values and small functions
- A parameter marked `out` is filled in by the method, which must assign it on every path before returning.
- The Try pattern returns a `bool` and puts the result in an `out` parameter. `int.TryParse` works this way.
- `out int half` in the call declares the variable right there. It stays usable after the call, even when the answer was `false`.
- A local function is declared inside a method or among the top-level statements. It can read and change the variables declared around it, and sees their value at the moment of the call.
- `=> expression` replaces a body that only returns one value.
- See the .NET docs, "out parameter modifier" and "Local functions".
```

```notes
2 = "Compilers report a path that forgets it."
```

## Half.cs

```csharp
if (TryHalf(10, out int half))
{
    Console.WriteLine($"half is {half}");
}
Console.WriteLine(TryHalf(7, out int other));

bool TryHalf(int number, out int result)
{
    result = number / 2;
    return number % 2 == 0;
}
```

```output
half is 5
False
```

```notes
1 = "`half` exists from here on."
```

## Distance.cs

```csharp
string unit = "km";
Console.WriteLine(Describe(12));
Console.WriteLine(Describe(30));

string Describe(int distance) => $"{distance} {unit} to go";
```

```output
12 km to go
30 km to go
```

```notes
5 = "It reads `unit` from the code around it."
```

## incident-labels.log

{{quiz:c2-incident-1}}

# Classes and properties

- A class groups data with the code that works on it.
- A property reads like a variable and can guard it.
- `field` is the storage behind a property.

## ideia.md

```md
# Classes and properties
- `class Parcel` describes a kind of object, and `new Parcel()` creates one.
- A field is a variable inside the object. Members are `private`, usable only inside the class, unless written `public`.
- `public int Weight { get; set; }` is an auto property: the compiler keeps the storage for you. `private set` lets only the class change it.
- `init` instead of `set` allows a value only while the object is created, as in `new Pet { Name = "Bo" }`.
- When a property needs a rule, write the accessor and use `field` (C# 14). The callers stay the same.
- `text.Trim()` returns the text without outer spaces, and `text.ToUpper()` in capitals.
- See the .NET docs, "Properties" and "The field keyword".
```

```notes
6 = "The setter can change the value before storing it."
```

## Guest.cs

```csharp
Guest first = new Guest { Room = 12 };
first.Name = "  Lia  ";
first.Visit();
first.Visit();
Console.WriteLine($"{first.Name}|{first.Room}|{first.Visits}");

class Guest
{
    public int Room { get; init; }
    public int Visits { get; private set; }
    public string Name
    {
        get;
        set => field = value.Trim();
    } = "";

    public void Visit()
    {
        Visits++;
    }
}
```

```output
Lia|12|2
```

```notes
14 = "The spaces never get stored."
```

## incident-progress.log

{{quiz:c3-incident-1}}

# Constructors and static

- A constructor sets up a new object.
- A primary constructor puts the parameters on the class line.
- `static` belongs to the class, not to one object.

## ideia.md

```md
# Constructors and static
- A constructor has the class name and no return type. It runs when `new` is used.
- `class Badge(string prefix)` is a primary constructor (C# 12). The parameters are visible in the whole class body. A method that uses one keeps it with the object: it is an ordinary variable, not a property, and code can assign it.
- A `static` member exists once for the class and is shared by every object. It is used through the class name.
- A `static class` holds only static members and cannot be created with `new`.
- A static method has no object, so it cannot reach the instance members on its own.
- See the .NET docs, "Primary constructors" and "Static classes and static class members".
```

```notes
3 = "Short, for a class that only receives and uses."
```

## Badge.cs

```csharp
Door door = new Door("north");
Badge badge = new Badge("guest");
Console.WriteLine(door.Sign);
Console.WriteLine(badge.Print("Lia"));
Console.WriteLine(Rules.Limit);

class Door
{
    public string Sign { get; }

    public Door(string side)
    {
        Sign = $"{side} door";
    }
}

class Badge(string prefix)
{
    public string Print(string name) => $"{prefix}: {name}";
}

static class Rules
{
    public static int Limit => 3;
}
```

```output
north door
guest: Lia
3
```

```notes
11 = "A constructor: same name as the class."
17 = "The class line declares the parameter."
```

## incident-mailer.log

{{quiz:c4-incident-1}}

# Extra: why properties

- Properties keep the call site the same when rules arrive.
- An object initializer fills properties at creation.

## ideia.md

```md
# Why properties
- Other languages often write `GetName()` and `SetName()`. C# offers properties: callers write `user.Name`, and a rule can appear later inside the accessor.
- Libraries that read an object, such as serializers, usually look for properties, not for methods or fields.
- In `new Cup { Size = 3 }` the constructor runs first, and only then the listed properties are assigned.
- A property written as `=> expression` stores nothing: it is worked out again on every read.
- See the .NET docs, "Object and collection initializers".
```

```notes
2 = "The caller does not change when the rule does."
```

## Cup.cs

```csharp
Cup cup = new Cup { Color = "red" };
Console.WriteLine(cup.Label);
cup.Color = "blue";
Console.WriteLine(cup.Label);

class Cup
{
    public string Color { get; set; } = "white";
    public string Label => $"{Color} cup";
}
```

```output
red cup
blue cup
```

```notes
1 = "An initializer: no constructor had to be written."
9 = "Computed on each read."
```
