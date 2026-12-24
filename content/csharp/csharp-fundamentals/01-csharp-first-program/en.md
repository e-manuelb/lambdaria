+++
title = "From one file to a running program"
npc = "Master Ottilia Brume"
hello = [
  "Come in. In C#, one file and one command are enough to start.",
  "We will write, print, and let the compiler point at our mistakes. It points very precisely.",
]
after = "Well done. Read the place the compiler names, send failures to the error stream, and say how you want a value shown."

[techniques.read-compiler-message-place]
name = "Read where the compiler points"
desc = "A message reads `File.cs(line,column): error CODE: text`. Go to that line and column, fix the first error and build again: later ones often came from it."

[techniques.report-failure-stderr-exit-code]
name = "Report failure with the stream and the exit code"
desc = "Write the problem with `Console.Error.WriteLine` and end with a non-zero code, for example `return 1;`. Then `>` carries only the data, and whatever runs the program sees that it failed."

[techniques.format-specifiers-in-interpolation]
name = "Say how to show a value"
desc = "Inside `$\"...\"`, write `{value,width:format}`: `N2` for two decimals, `yyyy-MM-dd` for a date. The letters are case sensitive, and the culture decides the separators."
+++

# A first program

- A C# program can be one file of statements.
- `dotnet run Hello.cs` builds the file and runs it.
- Statements run from top to bottom.

## ideia.md

```md
# A first program
- A program can be a single `.cs` file with statements written at the top level: no class and no `Main` needed.
- `dotnet run Hello.cs` builds the file and runs it. These lessons use .NET 11.
- `Console.WriteLine` writes a value to the terminal, then a line break.
- Text goes between double quotes. Without quotes, C# works the expression out.
- `int count = 3;` declares a variable for a whole number, and `string name = "Ada";` one for text.
- Writing `count = 5;` later replaces the value. What was already printed stays as it was.
- Each statement ends with `;`. Upper and lower case are different: `count` and `Count` are two names.
- See the .NET docs, "File-based apps" and "Top-level statements".
```

```notes
2 = "No class around the statements: the compiler adds what is needed."
6 = "`int` holds whole numbers, `string` holds text."
```

## Hello.cs

```csharp
Console.WriteLine("lantern ready");
Console.WriteLine(4 * 6);
Console.WriteLine("4 * 6");
```

```output
lantern ready
24
4 * 6
```

```notes
2 = "No quotes: the multiplication is worked out."
3 = "Quotes: these characters are printed as they are."
```

## Order.cs

```csharp
Console.WriteLine("open the gate");
string keeper = "Ada";
Console.WriteLine(keeper);
Console.WriteLine("close the gate");
```

```output
open the gate
Ada
close the gate
```

```notes
2 = "The variable exists from this line on."
4 = "The last statement. After it the program ends."
```

# Writing output

- `Console.Write` adds no line break.
- `$"...{x:N2}..."` puts formatted values into text.
- `Console.Error` is a second output, for errors.

## ideia.md

```md
# Writing output
- `$` before the quotes makes an interpolated string: each `{...}` is replaced by the value inside.
- After a colon comes a format: `{price:N2}` shows two decimals, `{day:yyyy-MM-dd}` shows a date.
- Format letters are case sensitive: in a date, `MM` is the month.
- After a comma comes a width: `{name,-8}` pads on the right, `{quantity,4}` pads on the left.
- The separators depend on the culture. Setting `CultureInfo.CurrentCulture` fixes it for every machine.
- `Console.Error.WriteLine` writes to the error stream. `>` saves only the normal output into a file.
- See the .NET docs, "String interpolation".
```

```notes
2 = "Without `$`, the braces are ordinary characters."
6 = "Here the lesson uses the culture `en-US`."
```

## Receipt.cs

```csharp
using System.Globalization;

CultureInfo.CurrentCulture = CultureInfo.GetCultureInfo("en-US");
string item = "rope";
int quantity = 3;
double price = 1250.5;
DateTime day = new DateTime(2026, 3, 7);
Console.WriteLine($"{item,-8}{quantity,4} units");
Console.WriteLine($"total: {price * quantity:N2}");
Console.WriteLine($"date: {day:yyyy-MM-dd}");
```

```output
rope       3 units
total: 3,751.50
date: 2026-03-07
```

```notes
3 = "The culture is chosen here, so every computer prints the same."
6 = "`double` holds a number with decimals."
7 = "`DateTime` holds a date: year, month, day."
8 = "`-8` fills to the right of the text, `4` to the left of the number."
```

## Streams.cs

```csharp
Console.Write("loading");
Console.Write("...");
Console.WriteLine(" ready");
Console.Error.WriteLine("warning: low fuel");
Console.WriteLine("bye");
```

```output
loading... ready
bye
```

```notes
2 = "`Write` leaves the cursor on the same line."
4 = "This goes to the error stream, so the output above does not have it."
```

## incident-name.log

{{quiz:c2-incident-1}}

# The compiler as a teacher

- The whole file is compiled before anything runs.
- A message gives file, line, column, code and text.
- An error stops the build. A warning does not.

## ideia.md

```md
# The compiler as a teacher
- `dotnet run` compiles first. With one error, nothing runs, not even the first line.
- `dotnet build Hello.cs` only compiles and lists what it found.
- A message reads `File.cs(line,column): error CODE: text`. Start with the first one.
- The code, such as `CS0103`, can be searched in the documentation.
- C# does not turn text into a number on its own: text cannot be stored in an `int`.
- A warning reports something suspicious and the build goes on, unless the build sets `TreatWarningsAsErrors`.
- See the .NET docs, "C# compiler messages".
```

```notes
4 = "Line first, then column."
7 = "With that setting, a warning stops the build like an error."
```

## Undeclared.cs

```csharp
int boats = 4;
Console.WriteLine(boats);
Console.WriteLine(boat);
```

```output
Undeclared.cs(3,19): error CS0103: The name 'boat' does not exist in the current context
```

```notes
3 = "One letter is missing, so this is a name nobody declared."
```

## Mismatch.cs

```csharp
int doors = "two";
Console.WriteLine(doors);
```

```output
Mismatch.cs(1,13): error CS0029: Cannot implicitly convert type 'string' to 'int'
```

```notes
1 = "The column points at the value, not at the variable."
```

## Semicolon.cs

```csharp
Console.WriteLine("east")
Console.WriteLine("west");
```

```output
Semicolon.cs(1,26): error CS1002: ; expected
```

```notes
1 = "The column is just after the `)`, where `;` belongs."
```

## incident-build.log

{{quiz:c3-incident-1}}

# One layout, one exit code

- `dotnet format` gives code one layout.
- A program ends with an exit code: 0 means success.
- A failure goes to `Console.Error` and returns non-zero.

## ideia.md

```md
# One layout, one exit code
- The usual C# layout puts braces on their own lines and indents with four spaces.
- `dotnet format` rewrites a project to that layout. With `--verify-no-changes` it only checks, and fails if something differs.
- A program that reaches its end finishes with exit code 0: success.
- `return 1;` at the top level ends with code 1. Then every path must return a number, so end with `return 0;`.
- `Environment.Exit(1)` ends at once, skipping what follows. `Environment.ExitCode = 1;` only stores the code, and the program goes on.
- Scripts and CI read the exit code, not the text.
- See the .NET docs, "dotnet format".
- In Lambdaria, `cargo fmt --check` does this for Rust.
```

```notes
3 = "A check changes no file."
7 = "Automation decides by the number."
```

## Tidy.cs

```csharp
int lamps = 3;
if (lamps > 2)
{
    Console.WriteLine("bright enough");
}
else
{
    Console.WriteLine("too dark");
}
```

```output
bright enough
```

```notes
2 = "`if` picks a block, `else` the other."
3 = "Braces on their own lines, four spaces inside."
```

## Check.cs

```csharp
int found = 3;
int expected = 3;
if (found < expected)
{
    Console.Error.WriteLine($"error: {expected - found} missing");
    return 1;
}
Console.WriteLine("all files present");
return 0;
```

```output
all files present
```

```notes
5 = "The problem goes to the error stream."
6 = "Code 1 means failure."
9 = "Every path returns a number."
```

## trap-export.cs

{{quiz:c4-trap-1}}

## incident-ci.log

{{quiz:c4-incident-1}}

# Extra: what dotnet run does

- `dotnet run` builds a project behind the scenes.
- An unchanged build is reused.
- `dotnet project convert` makes the project visible.

## ideia.md

```md
# What dotnet run does
- `dotnet run Hello.cs` generates a project behind the scenes, compiles it into a cache folder and runs the result.
- While nothing changes, the cached build is reused, so the next run starts sooner.
- `dotnet project convert Hello.cs` creates a folder with a `.csproj` file and the source.
- `Environment.Version` is the version of the runtime that is running the program.
- See the .NET docs, "File-based apps".
```

```notes
2 = "You never see this project unless you convert."
4 = "Projects come back in the fourth master."
```

```panel
kind = "flow"
title = "From source to running"
steps = ["`.cs` file", "hidden project", "compile", "the runtime runs it"]
```

## Version.cs

```csharp
Console.WriteLine(Environment.Version.Major);
```

```output
11
```

```notes
1 = "The major version of the .NET runtime in use."
```

## commands.sh

```bash
dotnet run Hello.cs
dotnet build Hello.cs
dotnet project convert Hello.cs
dotnet format Hello --verify-no-changes
```

```notes
1 = "Compiles and runs."
2 = "Only compiles."
3 = "Creates the folder `Hello` with a project."
4 = "Checks the layout of that project."
```
