+++
title = "Hello"
npc = "Master Carlos"
hello = ["Let's run C#."]
after = "Now you run C#."
+++

# C# programs

- Each example runs on the pinned .NET.

## Hello.cs

```csharp
var name = "Lambdaria";
Console.WriteLine($"Hello, {name}!");
Console.WriteLine($"{name.Length} letters");
```

```output
Hello, Lambdaria!
9 letters
```

## Crash.cs

```csharp
static int Take(int[] items, int i) => items[i];

var items = new[] { 1, 2, 3 };
Console.WriteLine("before");
Console.WriteLine(Take(items, 5));
```

```output
before
Unhandled exception. System.IndexOutOfRangeException: Index was outside the bounds of the array.
   at Program.<<Main>$>g__Take|0_0(Int32[] items, Int32 i) in /home/ana/Crash.cs:line 1
   at Program.<Main>$(String[] args) in /home/ana/Crash.cs:line 5
```

## Typo.cs

```csharp
Console.WriteLine(Price);
```

```output
Typo.cs(1,19): error CS0103: The name 'Price' does not exist in the current context
```

## Format.cs

```csharp
using System.Globalization;

var value = 1234.56;
Console.WriteLine(value.ToString("N2", new CultureInfo("pt-BR")));
Console.WriteLine(value.ToString("N2", new CultureInfo("en-US")));
```

```output
1.234,56
1,234.56
```
