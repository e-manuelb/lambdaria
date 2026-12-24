+++
title = "Projects, namespaces and access"
npc = "Master Caetano Rilho"
hello = [
  "Welcome to the yard. One file was a fine boat; now we build a harbor.",
  "Every type gets an address, and every door says who may open it.",
]
after = "Good. Keep what is yours inside the assembly, give each file one address, and let the references point one way."

[techniques.internal-for-what-other-assemblies-must-not-use]
name = "`internal` for what stays inside"
desc = "Make a type or member `public` only when another assembly must use it. What is `internal` can be renamed or removed without breaking anyone outside."

[techniques.one-file-scoped-namespace-per-file]
name = "One file-scoped namespace per file"
desc = "Start each file of a project with `namespace Shop.Orders;`. Every type in the file has that one address, with no extra indentation."

[techniques.project-references-point-one-way]
name = "Let references point one way"
desc = "Two projects cannot reference each other. Move what both need into a third project that each of them references."
+++

# From a file to a project

- A project is a `.csproj` file and the sources beside it.
- The project file holds the build settings.
- Projects build into assemblies.

## ideia.md

```md
# From a file to a project
- `dotnet project convert Tool.cs` creates a folder `Tool` with `Tool.csproj` and a copy of the source. The original file stays where it was.
- Inside that folder, `dotnet run` builds every `.cs` file of the folder and its subfolders.
- A build produces an assembly, a `.dll` or an executable.
- `OutputType` `Exe` makes a program; without it the result is a library for other projects.
- `TargetFramework` chooses the .NET version. `Nullable` turns on warnings about missing values.
- `ImplicitUsings` adds common `using` lines, such as `System`, so `Console` works with no line of your own.
- See the .NET docs, "MSBuild project SDKs" and "File-based apps".
```

```notes
2 = "The file you converted is left alone."
```

## commands.sh

```bash
dotnet project convert Tool.cs
cd Tool
dotnet run
```

```notes
1 = "Creates the folder and the project file."
```

## Tool.xml

```xml
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net11.0</TargetFramework>
    <ImplicitUsings>enable</ImplicitUsings>
    <Nullable>enable</Nullable>
  </PropertyGroup>
</Project>
```

```notes
3 = "A program, not a library."
```

# Namespaces and using

- A namespace is the address of a type.
- `using` lets you write the short name.
- Two equal short names are ambiguous.

## ideia.md

```md
# Namespaces and using
- `namespace Shop.Orders;` at the top of a file (a file-scoped namespace) places every type of the file there. The other form wraps the types in braces.
- The full name `Shop.Orders.Cart` always works. `using Shop.Orders;` at the top of the file lets you write `Cart`.
- `global using` applies to every file of the project. `using` directives come before the statements.
- If two namespaces in use have a type with the same name, writing that name is error CS0104. An alias, `using Sheet = Shop.Print.Page;`, picks one.
- A file with top-level statements cannot use the file-scoped form, so the example uses braces.
- See the .NET docs, "Namespaces" and "using directive".
```

```notes
2 = "One address for the whole file."
5 = "An alias ends the doubt."
```

## Cart.cs

```csharp
namespace Shop.Orders;

public class Cart
{
    public int Items { get; set; }
}
```

```notes
1 = "A file of a project: no braces needed."
```

## Pages.cs

```csharp
using Shop.Print;
using Sheet = Shop.Web.Page;

Page paper = new Page();
Sheet screen = new Sheet();
Console.WriteLine(paper.Kind);
Console.WriteLine(screen.Kind);

namespace Shop.Print
{
    class Page
    {
        public string Kind => "paper";
    }
}

namespace Shop.Web
{
    class Page
    {
        public string Kind => "screen";
    }
}
```

```output
paper
screen
```

```notes
2 = "`Sheet` means the web one."
```

## incident-clash.log

{{quiz:c2-incident-1}}

# Who may use it

- Access modifiers say who can see a type or member.
- `internal` stops at the assembly.
- The default is the narrower choice.

## ideia.md

```md
# Who may use it
- `public`: any code that references the assembly. `internal`: only code in the same assembly. A top-level type with no modifier is `internal`.
- `private`: only inside the class, the default for members. `protected`: the class and the classes that inherit from it (island 2).
- `file` (C# 11) on a top-level type: only code in that source file.
- Making something `public` is a promise: once others use it, changing it breaks them.
- Code that reaches what it may not see fails with error CS0122.
- See the .NET docs, "Access modifiers".
```

```notes
5 = "A public member is hard to take back."
```

## Vault.cs

```csharp
Vault vault = new Vault();
Console.WriteLine(vault.Open("blue"));

public class Vault
{
    private int _coins = 30;
    public int Open(string word) => word == Secret.Word ? _coins : 0;
}

file static class Secret
{
    public static string Word => "blue";
}
```

```output
30
```

```notes
10 = "Only this file can name it."
```

## trap-billing.cs

{{quiz:c3-trap-1}}

## incident-library.log

{{quiz:c3-incident-1}}

# Layouts and references

- A solution lists projects.
- A project reference lets one project use another.
- Tests can be given access to internals.

## ideia.md

```md
# Layouts and references
- A common layout puts the code under `src/` and the tests under `tests/`, one folder per project.
- A `.slnx` file, the XML solution file, lists projects so that one command builds them all.
- `<ProjectReference>` lets a project use the `public` types of another. A project also sees what the referenced one references.
- References cannot form a loop.
- `<InternalsVisibleTo Include="Shop.Tests" />`, written in the project that owns the types, lets the assembly named `Shop.Tests` see its `internal` ones.
- See the .NET docs, "Solution files (.slnx)".
```

```notes
4 = "The reference goes in the project that needs the types."
6 = "The owner grants the access."
```

## tree.txt

```text
Shop.slnx
src/
  Shop/Shop.csproj
  Shop.Web/Shop.Web.csproj
tests/
  Shop.Tests/Shop.Tests.csproj
```

## Shop.xml

```xml
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <TargetFramework>net11.0</TargetFramework>
  </PropertyGroup>
  <ItemGroup>
    <InternalsVisibleTo Include="Shop.Tests" />
  </ItemGroup>
</Project>
```

```notes
6 = "The test assembly may now see internals."
```

## incident-cycle.log

{{quiz:c4-incident-1}}

# Extra: names and comments

- Namespaces usually follow the folders and the assembly.
- `///` comments document what others call.

## ideia.md

```md
# Names and comments
- A usual name is `Company.Product.Area`, in PascalCase, matching the assembly and the folders. It is a convention: the compiler takes what the `namespace` line says.
- A comment that starts with `///` and uses tags such as `<summary>` is an XML documentation comment. Editors show it where the member is used.
- The compiler never checks whether the words are true.
- See the .NET docs, "XML documentation comments" and "Namespace naming guidelines".
```

```notes
4 = "Keep the words true by hand."
```

## Fee.cs

```csharp
Console.WriteLine(Fee.InCents(3));

static class Fee
{
    /// <summary>Returns the fee in cents for a number of days.</summary>
    public static int InCents(int days) => days * 250;
}
```

```output
750
```

```notes
5 = "An editor shows this at each call."
```
