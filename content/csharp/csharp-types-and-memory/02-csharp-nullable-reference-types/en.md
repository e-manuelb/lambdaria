+++
title = "The null the compiler follows"
npc = "Master Otávio Prisma"
hello = [
  "`null` is an absence dressed up as a reference. Here it has to introduce itself.",
  "The compiler warns. Half the craft is reading the warning; the other half is not gagging it by force.",
]
after = "Good. Zero warnings, `?` where it may be absent, a check at the entrance and `!` only with proof."

[techniques.zero-nullable-warnings]
name = "Zero nullable warnings"
desc = "Each warning is a possible `null`. Fix them all and make the build fail with `<WarningsAsErrors>nullable</WarningsAsErrors>`."

[techniques.question-mark-on-absent-references]
name = "? on every reference that may be absent"
desc = "If a value may not exist, declare `string?`. The type tells the truth and the compiler demands the handling."

[techniques.check-at-the-edge-trust-inside]
name = "Check at the edge, trust inside"
desc = "JSON, the database and old libraries can hand you `null`. Check there, once, and pass on types without `?`."

[techniques.null-forgiving-only-with-proof]
name = "! only with proof"
desc = "`!` silences the warning and checks nothing. Use it only when a comment shows why the value is not `null`."
+++

# May be absent or not

- `string` promises a text.
- `string?` accepts `null`.
- The compiler warns when the promise fails.

## ideia.md

```md
# May be absent or not
- With the nullable context on, as in single-file programs, `string` says "there is always a text" and `string?` says "it may be `null`".
- Using a member of something that may be `null` raises warning CS8602.
- Storing a value that may be `null` in a `string` variable raises warning CS8600.
- The compiler follows the path of the code: after a test against `null`, it knows there is a value.
- They are warnings, not errors: the program is still built, and the `null` reaches production.
- See the .NET docs, "Nullable reference types".
```

```notes
3 = "Without the `?`, the variable should not receive `null`."
7 = "An ignored warning becomes an exception later."
```

## Warning.cs

```csharp
string? nickname = Find("z");
Console.WriteLine(nickname.Length);

static string? Find(string key) => key == "a" ? "Annie" : null;
```

```output
Warning.cs(2,19): warning CS8602: Dereference of a possibly null reference.
```

```notes
2 = "Here `nickname` may be `null`."
```

## Store.cs

```csharp
string fixedName = Find("z");
Console.WriteLine(fixedName);

static string? Find(string key) => key == "a" ? "Annie" : null;
```

```output
Store.cs(1,20): warning CS8600: Converting null literal or possible null value to non-nullable type.
```

```notes
1 = "`fixedName` promised a text that may not come."
```

## Test.cs

```csharp
string? nickname = Find("a");
if (nickname is null)
{
    Console.WriteLine("no nickname");
    return;
}
Console.WriteLine(nickname.Length);

static string? Find(string key) => key == "a" ? "Annie" : null;
```

```output
5
```

```notes
2 = "After this block the compiler knows there is a text."
7 = "No warning."
```

## incident-shipping.log

{{quiz:c1-incident-1}}

# The operators

- `?.` stops on `null`.
- `??` gives a fallback.
- `!` only silences the warning.

## ideia.md

```md

# The operators
- `a?.Length` is `null` when `a` is `null`, instead of throwing.
- `a ?? "x"` uses `"x"` when `a` is `null`. `a ??= "x"` assigns only in that case.
- `is null` and `is not null` test without going through operators the class may have redefined.
- `a!` tells the compiler "trust me". Nothing is checked at run time: if it was `null`, the failure comes anyway.
- Use `!` only with a proof, and write the proof in a comment.
- See the .NET docs, "Resolve nullable warnings".
```

```notes
3 = "The right side is computed only if the left is `null`."
5 = "The `!` produces no instruction."
```

## Operators.cs

```csharp
string? city = null;
Console.WriteLine(city?.Length ?? -1);
city ??= "Recife";
city ??= "Natal";
Console.WriteLine(city);
Console.WriteLine(city is not null);
```

```output
-1
Recife
True
```

```notes
2 = "No text, no length: the fallback comes."
4 = "There was a value already: nothing changes."
```

## Silenced.cs

```csharp
string? empty = null;
try
{
    Console.WriteLine(empty!.Length);
}
catch (NullReferenceException)
{
    Console.WriteLine("the ! did not protect");
}
```

```output
the ! did not protect
```

```notes
4 = "The warning is gone, the `null` stayed."
```

## trap-contacts.cs

{{quiz:c2-trap-1}}

# Complete objects

- A field with no value raises CS8618.
- `required` obliges the creator.
- A constructor also solves it.

## ideia.md

```md
# Complete objects
- A `string` property that no constructor fills raises warning CS8618.
- Three ways out: an initial value, a constructor that takes everything, or `required`.
- `required` obliges whoever creates the object to set the property in the initializer `new() { ... }`. Forgetting it is a compile error, CS9035.
- If absence is normal, declare `string?` and handle it.
- `""` as an initial value silences the warning but creates an object with a false datum.
- See the .NET docs, "required modifier".
```

```notes
3 = "The check happens at compile time."
6 = "An empty text passes as valid."
```

## Incomplete.cs

```csharp
var reader = new Reader();
Console.WriteLine(reader.Name);

class Reader
{
    public string Name { get; set; }
}
```

```output
Incomplete.cs(6,19): warning CS8618: Non-nullable property 'Name' must contain a non-null value when exiting constructor. Consider adding the 'required' modifier or declaring the property as nullable.
```

```notes
6 = "Nobody guarantees a value for `Name`."
```

## Forgotten.cs

```csharp
var reader = new Reader();
Console.WriteLine(reader.Name);

class Reader
{
    public required string Name { get; set; }
}
```

```output
Forgotten.cs(1,18): error CS9035: Required member 'Reader.Name' must be set in the object initializer or attribute constructor.
```

```notes
1 = "The initializer is missing."
```

## Complete.cs

```csharp
var reader = new Reader { Name = "Lia" };
var author = new Author("Rui");
Console.WriteLine($"{reader.Name} {author.Name} {author.Site ?? "-"}");

class Reader
{
    public required string Name { get; set; }
}

class Author(string name)
{
    public string Name { get; } = name;
    public string? Site { get; set; }
}
```

```output
Lia Rui -
```

```notes
1 = "`required` satisfied."
13 = "Site is truly optional."
```

# Values and helpers

- `int?` is a `Nullable<int>`.
- `HasValue` says whether there is a number.
- Attributes teach the compiler.

## ideia.md

```md

# Values and helpers
- `int?` is the struct `Nullable<int>`: a number or nothing. `HasValue` tells, `Value` hands it over and throws if it is empty.
- `??` and `GetValueOrDefault()` give a fallback.
- Adding to an empty `int?` gives empty.
- A method returning `bool` can put `[NotNullWhen(true)]` on the `out` parameter: when it answers `true`, the value is not `null`.
- `[MaybeNull]` says a generic return may be `null`.
- These attributes come from `System.Diagnostics.CodeAnalysis`.
- See the .NET docs, "Attributes for null-state static analysis".
```

```notes
4 = "Absence spreads through the sum."
5 = "The compiler now trusts the `true`."
```

## Numbers.cs

```csharp
int? age = null;
int? sum = age + 1;
Console.WriteLine(sum.HasValue);
Console.WriteLine(age.GetValueOrDefault());
Console.WriteLine(age ?? 18);
age = 30;
Console.WriteLine(age.Value);
```

```output
False
0
18
30
```

```notes
2 = "Empty plus one is still empty."
4 = "The default of `int` is 0."
```

## Helper.cs

```csharp
using System.Diagnostics.CodeAnalysis;

if (TryFind("a", out var name))
{
    Console.WriteLine(name.Length);
}

static bool TryFind(string key, [NotNullWhen(true)] out string? value)
{
    value = key == "a" ? "Annie" : null;
    return value is not null;
}
```

```output
5
```

```notes
5 = "No warning: the attribute ties `true` to the value."
8 = "The parameter is `string?`, but holds text when `true`."
```

## incident-order.log

{{quiz:c4-incident-1}}

# Extra: the edge

- The compiler only sees your code.
- Outside data may come empty.
- Warnings can become errors.

## ideia.md

```md

# The edge
- `string` in a type read from JSON does not stop the field from arriving absent or `null`: the reader fills in what came.
- Database columns that accept `NULL` ask for `string?` in the code.
- Libraries without annotations raise no warning and can still return `null`.
- So check at the edge, once, and pass inside only guaranteed values.
- Run `Edge.cs` in a console project: as a single file, `dotnet run Edge.cs`, this JSON reading throws.
- In a project, `<WarningsAsErrors>nullable</WarningsAsErrors>` makes every nullable warning fail the build.
- See the .NET docs, "Nullable reference types", about the context.
```

```notes
2 = "The type is an intention, not a filter."
6 = "So new warnings do not pile up."
```

## Edge.cs

```csharp
using System.Text.Json;

var options = new JsonSerializerOptions(JsonSerializerDefaults.Web);
var read = JsonSerializer.Deserialize<Signup>("{}", options);
Console.WriteLine(read?.Email is null ? "no email" : read.Email);

record Signup(string Email);
```

```output
no email
```

```notes
4 = "The JSON has no such field."
7 = "The type promises text, the value is `null`."
```

## project.xml

```xml
<PropertyGroup>
  <WarningsAsErrors>nullable</WarningsAsErrors>
</PropertyGroup>
```

```notes
2 = "All nullable warnings become errors."
```

## incident-profile.log

{{quiz:c5-incident-1}}
