+++
title = "What is copied and what is shared"
npc = "Master Dalva Quartzo"
hello = [
  "Two variables. One change. Who feels it? If you cannot answer, the program answers for you.",
  "We will look at what travels whole and what travels only as an address.",
]
after = "Good. Small immutable structs, `ref` only when the change must come back, and no boxes in hot loops."

[techniques.small-immutable-struct]
name = "A struct only for a small immutable value"
desc = "Use `readonly struct` for a small value that never changes, such as a point or a price. The rest is usually a `class`."

[techniques.ref-only-to-change-the-caller]
name = "ref only to change the caller"
desc = "Pass by `ref` when the method must replace the caller's variable. In any other case, return a value."

[techniques.avoid-boxing-in-hot-paths]
name = "No boxing in hot paths"
desc = "Storing a struct in `object` or an interface creates a box with a copy. In loops that run a lot, use generics."
+++

# A copy or the same thing

- A `struct` is copied on assignment.
- A `class` is shared.
- The same holds for arguments.

## ideia.md

```md

# A copy or the same thing
- A `struct` variable holds the value itself. `b = a` copies every field.
- A `class` variable holds a reference. `b = a` makes both point at the same object.
- Passing an argument is like assigning: the method gets a copy of the value or a copy of the reference.
- `int`, `bool`, `double` and `decimal` are structs.
- Compare with Rust, which tells apart moving, copying and borrowing (masters `rust-ownership-moves` and `rust-borrowing`).
- See the .NET docs, "Value types" and "Reference types".
```

```notes
3 = "The copy lives apart: changing one leaves the other alone."
4 = "There is one object, with two variables looking at it."
```

## Copies.cs

```csharp
var home = new Point { X = 1 };
var copy = home;
copy.X = 9;
Console.WriteLine($"{home.X} {copy.X}");

var account = new Account { Balance = 1 };
var same = account;
same.Balance = 9;
Console.WriteLine($"{account.Balance} {same.Balance}");

struct Point
{
    public int X;
}

class Account
{
    public int Balance;
}
```

```output
1 9
9 9
```

```notes
2 = "A copy of every field."
7 = "A copy of the reference only."
```

## Calls.cs

```csharp
var thermometer = new Reading { Degrees = 20 };
var sensor = new Device { Degrees = 20 };
Heat(thermometer, sensor);
Console.WriteLine($"{thermometer.Degrees} {sensor.Degrees}");

static void Heat(Reading reading, Device device)
{
    reading.Degrees += 5;
    device.Degrees += 5;
}

struct Reading
{
    public int Degrees;
}

class Device
{
    public int Degrees;
}
```

```output
20 25
```

```notes
8 = "Changes the copy the method received."
9 = "Changes the object both of them see."
```

# ref, in and out

- `ref` hands over the variable itself.
- `in` hands it over to read only.
- `out` makes the method fill it.

## ideia.md

```md

# ref, in and out
- `ref` makes the parameter another name for the caller's variable. The word appears in the declaration and in the call.
- `in` passes by reference without letting the method assign. It avoids copying a large struct.
- `out` is for returning one more value: the method must assign it before leaving.
- A `ref` local, `ref int x = ref v[0];`, is a nickname for a slot that already exists.
- Without `ref`, the method may replace its own parameter, but the caller never sees it.
- See the .NET docs, "Method parameters".
```

```notes
2 = "Whoever reads the call sees the variable may change."
6 = "The parameter is a new variable with the same content."
```

## References.cs

```csharp
int lives = 3;
WithoutRef(lives);
WithRef(ref lives);
Divide(17, 5, out int rest);
Console.WriteLine($"{lives} {rest}");

static void WithoutRef(int n) => n = 100;
static void WithRef(ref int n) => n++;
static void Divide(int a, int b, out int remainder) => remainder = a % b;
```

```output
4 2
```

```notes
7 = "Only the local parameter gets 100."
8 = "Here it is the caller's own variable."
```

## Nickname.cs

```csharp
int[] grades = [7, 8, 9];
ref int first = ref grades[0];
first = 10;
int loose = grades[1];
loose = 0;
Console.WriteLine($"{grades[0]} {grades[1]}");
```

```output
10 8
```

```notes
2 = "A nickname for slot 0 of the array."
4 = "A copy of the value in slot 1."
```

## incident-retries.log

{{quiz:c2-incident-1}}

# Boxing

- A struct in `object` becomes a copy in a box.
- The box is an object in memory.
- Generics avoid the box.

## ideia.md

```md

# Boxing
- Boxing is storing a struct where an `object` or an interface is expected. The runtime makes a new object and copies the value into it.
- Changing the original variable does not touch the box, and changing the box does not touch the original.
- Unboxing, `(int)box`, copies the value back. The type must be the one that went in, or you get `InvalidCastException`.
- Each box costs memory and work for the garbage collector. In a loop that runs millions of times this adds up.
- `List<int>` stores the numbers directly, with no box. A list of `object` makes one box per number.
- Each boxing makes its own object: `==` between two `object` variables compares the boxes, and `Equals` compares the values inside.
- See the .NET docs, "Boxing and Unboxing".
```

```notes
2 = "The conversion is automatic: nothing in the code warns you."
5 = "The generic knows the exact type of its items."
```

## Box.cs

```csharp
int points = 5;
object box = points;
points = 8;
Console.WriteLine($"{points} {box}");
int back = (int)box;
Console.WriteLine(back);
try
{
    long big = (long)box;
    Console.WriteLine(big);
}
catch (InvalidCastException)
{
    Console.WriteLine("wrong type");
}
```

```output
8 5
5
wrong type
```

```notes
2 = "The box is born here, with a copy of 5."
9 = "The box holds an `int`: taking it straight as `long` fails."
```

## CounterInInterface.cs

```csharp
var counter = new Counter();
ICountable box = counter;
box.Add();
box.Add();
Console.WriteLine($"{counter.Total} {box.Total}");

interface ICountable
{
    int Total { get; }
    void Add();
}

struct Counter : ICountable
{
    public int Total { get; private set; }
    public void Add() => Total++;
}
```

```output
0 2
```

```notes
2 = "The interface gets a copy inside a box."
3 = "The methods change the box, not the variable."
```

## incident-meter.log

{{quiz:c3-incident-1}}

# string and the choice

- `string` is a reference and never changes.
- `==` compares the text.
- Struct: small and immutable.

## ideia.md

```md

# string and the choice
- `string` is a class, but immutable: no method alters the text, they all return another one.
- `==` between texts compares the characters, not the addresses.
- Choose `struct` when the value is small, is one thing (like a point) and does not change after it is made. `readonly struct` makes the compiler enforce that.
- Choose `class` when the object has an identity, changes over its life or is large.
- To "change" an immutable struct, make another one.
- A method such as `Replace` or `ToUpper` hands back a new text, and the old one stays.
- See the .NET docs, "Choosing between class and struct".
```

```notes
2 = "That is why sharing a text is safe."
6 = "The old value stays as it was."
```

## Texts.cs

```csharp
string name = "ana";
string other = name;
other = other.ToUpper();
Console.WriteLine($"{name} {other}");
string built = new string(['a', 'n', 'a']);
Console.WriteLine(name == built);
```

```output
ana ANA
True
```

```notes
3 = "Makes a new text; `name` stays the same."
6 = "Different objects, same text."
```

## Price.cs

```csharp
var full = new Price(80);
var sale = full.With(discount: 15);
Console.WriteLine($"{full.Value} {sale.Value}");

readonly struct Price(int value)
{
    public int Value => value;
    public Price With(int discount) => new(value - discount);
}
```

```output
80 65
```

```notes
5 = "`readonly`: no member may alter the state."
8 = "Instead of changing, it returns another `Price`."
```

## trap-list.cs

{{quiz:c4-trap-1}}

## incident-queue.log

{{quiz:c4-incident-1}}

# Extra: stack, heap and ref struct

- Where a value lives depends on where it is.
- Class objects live on the heap.
- A `ref struct` never leaves the stack.

## ideia.md

```md

# Stack, heap and ref struct
- The stack holds the local variables of each call and is freed when the method returns. The heap holds objects, and the garbage collector picks them up later.
- A struct does not always live on the stack: as a field of a class or an item of an array it sits with that object, on the heap.
- A `ref struct` is a struct that can only live on the stack. The common example is `Span<T>`, a window onto a stretch of memory.
- That is why it cannot be a field of a class or go into an `object` box.
- The runtime island comes back to this.
- `ToArray()` on a span copies the items into a new array, unlike the span itself.
- See the .NET docs, "ref struct types".
```

```notes
3 = "The place follows the owner of the value."
4 = "A `Span<T>` does not copy the stretch: it looks at it."
```

## Window.cs

```csharp
int[] days = [1, 2, 3, 4, 5];
Span<int> middle = days.AsSpan(1, 3);
middle[0] = 40;
Console.WriteLine($"{days[1]} {middle.Length}");
```

```output
40 3
```

```notes
2 = "Three slots of the same array, from the second."
3 = "Writes into the original array."
```
