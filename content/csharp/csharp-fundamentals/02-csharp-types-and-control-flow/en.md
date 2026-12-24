+++
title = "Values, limits and choices"
npc = "Master Anselmo Vitral"
hello = [
  "Every value has a type, and every type has a limit. Know yours.",
  "We will count past the limit on purpose, then make the program say so instead of lying.",
]
after = "Good. Guard the arithmetic that matters, keep money in decimal, and never trust text from outside."

[techniques.checked-where-wrapping-is-a-bug]
name = "Check where wrapping would be a bug"
desc = "Integer arithmetic wraps without a word. Put `checked(...)` around the sums that must not wrap, so overflow throws."

[techniques.csharp-money-in-decimal]
name = "Money in decimal"
desc = "`double` counts in base two, so 0.1 is not exact. Use `decimal`, written with `m`, for money, and `double` for measurements."

[techniques.tryparse-for-outside-input]
name = "TryParse for text from outside"
desc = "Text typed by people or sent by another program can be wrong. `int.TryParse` answers `false` instead of throwing; test the answer before using the number."

[techniques.switch-expression-covers-every-case]
name = "Let the switch cover every case"
desc = "A switch expression tries its arms from the top and returns a value. Add a `_` arm for the rest, and read warning CS8509 as a case you forgot."
+++

# Types and variables

- Every variable has one type, fixed when it is declared.
- `var` takes the type from the value.
- Whole number division keeps only the whole part.

## ideia.md

```md
# Types and variables
- `int` and `long` hold whole numbers, `byte` 0 to 255, `double` decimals, `bool` true or false, `char` one character.
- `var x = 5;` takes the type from the value. The variable stays an `int` for good.
- `const int Seats = 40;` is fixed when the program is compiled and can never be assigned again.
- `/` between two whole numbers keeps the whole part, and `%` gives the remainder.
- `int.MaxValue` is the largest `int`.
- `string` holds text and `decimal` exact amounts. Write the type instead of `var` when the value does not show it.
- See the .NET docs, "Integral numeric types" and "Floating-point numeric types".
```

```notes
3 = "`var` is not a type of its own: the compiler picks one."
5 = "The fraction is cut off, not rounded."
```

## Types.cs

```csharp
byte level = 200;
long population = 8_000_000_000;
bool open = true;
char grade = 'B';
var name = "Ines";
Console.WriteLine($"{level} {population} {open} {grade} {name}");
Console.WriteLine(int.MaxValue);
```

```output
200 8000000000 True B Ines
2147483647
```

```notes
2 = "Underscores only help the reader."
4 = "A `char` takes single quotes."
5 = "`var` makes this a `string`."
```

## Divide.cs

```csharp
const int BoxSize = 6;
var eggs = 20;
Console.WriteLine(eggs / BoxSize);
Console.WriteLine(eggs % BoxSize);
```

```output
3
2
```

```notes
3 = "Three full boxes."
4 = "Two eggs are left over."
```

# Past the limit

- Integer arithmetic wraps around by default, with no error.
- `checked` turns overflow into an exception.
- Overflow among constants does not compile.

## ideia.md

```md
# Past the limit
- Adding past the limit of an `int` wraps to the lowest values, silently.
- `checked(...)` or a `checked { ... }` block throws `OverflowException` instead. Only the arithmetic written inside is checked.
- `+=` on a `byte` converts the sum back to `byte`, so it wraps too.
- The compiler works out constant expressions itself, and overflow there is an error, CS0220.
- A program can catch the exception with `try` and `catch`. Island 4 covers exceptions.
- See the .NET docs, "The checked and unchecked statements".
```

```notes
2 = "No error, no warning: just a wrong number."
5 = "The build stops, long before any user runs the program."
```

## Wrap.cs

```csharp
int score = int.MaxValue;
score = score + 1;
Console.WriteLine(score);
```

```output
-2147483648
```

```notes
2 = "One more than the maximum wraps to the minimum."
```

## Guarded.cs

```csharp
int score = int.MaxValue;
try
{
    score = checked(score + 1);
}
catch (OverflowException)
{
    Console.WriteLine("too big");
}
Console.WriteLine(score);
```

```output
too big
2147483647
```

```notes
4 = "The sum throws, so `score` is never assigned."
6 = "`catch` runs only when that exception happens."
```

## incident-stock.log

{{quiz:c2-incident-1}}

# Money and outside text

- `double` is for measurements and `decimal` for money.
- Small types widen on their own; narrowing needs a cast.
- `TryParse` answers `false` for bad text.

## ideia.md

```md
# Money and outside text
- `double` counts in base two, so `0.1 + 0.2` is not exactly `0.3`. `decimal`, with the suffix `m`, counts in base ten.
- An `int` becomes a `long` or a `double` on its own. The other way needs a cast, `(int)x`, which drops the fraction.
- A cast to a smaller whole number type can also lose the value itself.
- `int.Parse(text)` throws for bad text. `int.TryParse(text, out int n)` returns `false` and sets `n` to 0.
- `out` marks a variable that the call fills in.
- See the .NET docs, "Built-in numeric conversions".
```

```notes
2 = "The difference is tiny and shows up in comparisons and totals."
5 = "Read the `bool` before trusting the number."
```

## Money.cs

```csharp
double a = 0.1 + 0.2;
decimal b = 0.1m + 0.2m;
Console.WriteLine(a == 0.3);
Console.WriteLine(b == 0.3m);
```

```output
False
True
```

```notes
3 = "The binary sum is a hair above 0.3."
4 = "In base ten the sum is exact."
```

## Convert.cs

```csharp
double weight = 9.8;
int whole = (int)weight;
long wide = whole;
Console.WriteLine($"{whole} {wide}");
bool ok = int.TryParse("42", out int count);
Console.WriteLine($"{ok} {count}");
bool bad = int.TryParse("x", out int other);
Console.WriteLine($"{bad} {other}");
```

```output
9 9
True 42
False 0
```

```notes
2 = "The cast cuts the fraction: it does not round."
3 = "Widening needs no cast."
```

## trap-blocks.cs

{{quiz:c3-trap-1}}

## incident-invoice.log

{{quiz:c3-incident-1}}

# Choosing and repeating

- `if`, `for`, `foreach` and `while` steer the program.
- A switch expression returns a value.
- A label lets `break` and `continue` reach an outer loop.

## ideia.md

```md
# Choosing and repeating
- `for` counts, `foreach` walks over each item, `while` repeats as long as its test is true.
- `score switch { > 9 => "a", _ => "b" }` returns a value. Arms are tried from the top, and `_` matches the rest.
- An arm that can never be reached is a compile error, CS8510.
- A switch expression that misses a value draws warning CS8509, and throws if that value arrives.
- `switch` also exists as a statement, with `case` and `break`.
- `break` leaves the closest loop and `continue` goes to its next turn. In C# 15, `break rows;` and `continue rows;` act on the loop labelled `rows:`.
- See the .NET docs, "switch expression" and "What's new in C# 15".
- See it in Lambdaria: no C# code. Compare `crates/shared/src/path.rs`, where Rust checks each tile step.
```

```notes
3 = "Order matters: the first arm that matches wins."
7 = "Before C# 15, people used a flag or a `goto` for this."
```

## Loops.cs

```csharp
foreach (char letter in "ab")
{
    Console.Write(letter);
}
for (int i = 0; i < 3; i++)
{
    Console.Write(i);
}
int left = 2;
while (left > 0)
{
    Console.Write("!");
    left--;
}
Console.WriteLine();
```

```output
ab012!!
```

```notes
1 = "A `string` can be walked one `char` at a time."
13 = "Without this the loop would never end."
```

## Level.cs

```csharp
int score = 7;
string level = score switch
{
    > 9 => "gold",
    > 5 => "silver",
    _ => "bronze",
};
Console.WriteLine(level);
```

```output
silver
```

```notes
5 = "The first test that is true gives the value."
6 = "The catch-all arm."
```

## Labels.cs

```csharp
rows: for (int row = 0; row < 3; row++)
{
    foreach (char seat in "AB")
    {
        if (row == 1)
        {
            continue rows;
        }
        Console.WriteLine($"{row}{seat}");
    }
}
```

```output
0A
0B
2A
2B
```

```notes
1 = "The label names the outer loop."
7 = "This moves on to the next row, not the next seat."
```

## incident-status.log

{{quiz:c4-incident-1}}

# Extra: bigger and stricter

- `BigInteger` grows as far as memory allows.
- A setting can check all integer arithmetic.
- `unchecked` lets one expression wrap.

## ideia.md

```md
# Bigger and stricter
- `BigInteger`, from `System.Numerics`, holds whole numbers of any size, and costs more time and memory.
- `#:property CheckForOverflowUnderflow=true` at the top of a file-based app checks all integer arithmetic. A project sets it in its `.csproj`.
- With checking on, `unchecked(...)` still lets one expression wrap.
- See the .NET docs, "System.Numerics.BigInteger".
```

```notes
2 = "Use it when no fixed size is enough."
3 = "A line that starts with `#:` configures a single-file program."
```

## Big.cs

```csharp
using System.Numerics;

BigInteger huge = long.MaxValue;
huge = huge * 10;
Console.WriteLine(huge);
```

```output
92233720368547758070
```

```notes
3 = "Starts at the largest `long`."
4 = "Ten times more, and it still fits."
```

## Enabled.cs

```csharp
int max = int.MaxValue;
checked
{
    Console.WriteLine(unchecked(max + 1));
}
```

```output
-2147483648
```

```notes
2 = "Arithmetic written in this block is checked."
4 = "The sum is allowed to wrap, so the lowest value is printed."
```

## project.xml

```xml
<PropertyGroup>
  <CheckForOverflowUnderflow>true</CheckForOverflowUnderflow>
</PropertyGroup>
```

```notes
2 = "The same setting, inside a `.csproj` file."
```
