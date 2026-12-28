+++
title = "Analyzers, formatting and CI"
npc = "Master Ivo Straightedge"
hello = [
  "The compiler reads your code more closely than any reviewer, if you let it speak.",
  "A warning nobody reads is a note thrown in the river.",
]
after = "Good. Read the warning, fix the cause, and let the pipeline refuse what you would refuse."

[techniques.csharp-fix-the-warning-instead-of-hiding-it]
name = "Fix the cause, not the message"
desc = "A warning is a lead on a defect: look into it before thinking of switching it off."

[techniques.csharp-set-rule-severity-in-editorconfig]
name = "Severity written in the repository"
desc = "`.editorconfig` says which rules warn or fail, the same on every machine."

[techniques.csharp-fail-ci-on-new-warnings]
name = "A warning fails the pipeline"
desc = "CI treats warnings as errors, so the count does not grow while nobody looks."

[techniques.csharp-verify-format-in-ci]
name = "Format checked in CI"
desc = "`dotnet format --verify-no-changes` changes nothing and fails when something would change."
+++

# What the analyzers see

- Analyzers run in the build.
- Each rule has a severity.
- Some are silent by default.

## idea.md

```md
# Analyzers
- Roslyn analyzers read your code while it builds.
- `CA` rules look for likely mistakes. Some warn by default.
- Others are only suggestions, such as `CA2016` (a token not passed on).
- `AnalysisLevel` picks which SDK version of the rules applies.
- `.editorconfig` raises or lowers each rule.
- `#pragma warning disable` silences a rule until `restore` or the file ends.
- `CancellationToken.None` says a step must not be cancelled.
- See the .NET docs, "Overview of .NET source code analysis", "Code analysis rule categories" and "Configuration files for code analysis rules".
```

```notes
4 = "Silent until you ask."
```

## Resend.cs

```csharp
try
{
    Deliver();
}
catch (InvalidOperationException error)
{
    Console.WriteLine("failed");
    throw error;
}

static void Deliver() => throw new InvalidOperationException("no courier");
```

```output
Resend.cs(8,5): warning CA2200: Re-throwing caught exception changes stack information (https://learn.microsoft.com/dotnet/fundamentals/code-analysis/quality-rules/ca2200)
```

```notes
8 = "The stack trace starts over here."
```

## .editorconfig

```ini
root = true

[*.cs]
dotnet_diagnostic.CA2016.severity = warning
dotnet_diagnostic.CA2200.severity = error
```

```notes
4 = "Now the build reports it."
5 = "Now the build fails."
```

## incident-export.log

{{quiz:c1-incident-1}}

# Warnings that block

- Nullable warnings have value.
- CI can treat them as errors.
- Silencing is not fixing.

## idea.md

```md
# Warnings as errors
- A nullable warning often points at a real `NullReferenceException`.
- `TreatWarningsAsErrors` turns every warning into a failed build.
- Many teams leave it off locally and on in CI.
- `#pragma warning disable` silences a rule. The behavior stays.
- If you must suppress, name one rule, keep it short and say why.
- See the .NET docs, "Nullable reference types".
```

```notes
5 = "The rule goes quiet, the bug does not."
```

## Visitor.cs

```csharp
var user = Environment.GetEnvironmentVariable("APP_USER");
var city = Environment.GetEnvironmentVariable("APP_CITY");

Greet(user);
Console.WriteLine(city.Length);

static void Greet(string name) => Console.WriteLine(name);
```

```output
Visitor.cs(4,7): warning CS8604: Possible null reference argument for parameter 'name' in 'void Greet(string name)'.
Visitor.cs(5,19): warning CS8602: Dereference of a possibly null reference.
```

```notes
4 = "A possible null goes in."
5 = "A member of a possible null."
```

## Directory.Build.props

```xml
<Project>
  <PropertyGroup>
    <Nullable>enable</Nullable>
    <!-- GitHub Actions sets CI=true -->
    <TreatWarningsAsErrors Condition="'$(CI)' == 'true'">true</TreatWarningsAsErrors>
  </PropertyGroup>
</Project>
```

```notes
5 = "Strict only in the pipeline."
```

## trap-report.cs

{{quiz:c2-trap-1}}

## incident-backlog.log

{{quiz:c2-incident-1}}

# One style, checked

- The file holds the rules.
- The tool applies them.
- CI only verifies.

## idea.md

```md
# Format and style
- `dotnet format` applies the rules of `.editorconfig`.
- `--verify-no-changes` only checks, and fails if a file would change.
- `IDE` rules are about style, `CA` rules about likely defects.
- Style rules join the build only with `EnforceCodeStyleInBuild`.
- Severities go from `none`, which turns a rule off, to `error`.
- Agree on the style once and let the tool argue.
- See the .NET docs, "dotnet format".
```

```notes
3 = "Exit code, not edits."
```

## .editorconfig

```ini
root = true

[*.cs]
indent_style = space
indent_size = 4
csharp_new_line_before_open_brace = all
dotnet_sort_system_directives_first = true
dotnet_diagnostic.IDE0005.severity = warning
```

```notes
8 = "Unused `using` lines."
```

## format.sh

```bash
# rewrite the files
dotnet format
# check only, for CI
dotnet format --verify-no-changes
```

## incident-review.log

{{quiz:c3-incident-1}}

# The pipeline

- Same checks every time.
- Locked restore first.
- Any failure stops it.

## idea.md

```md
# The pipeline
- CI runs the same checks on every change, on a clean machine.
- Restore in locked mode, so versions cannot move on their own.
- Check the format, build with warnings as errors, run the tests.
- A step that fails must fail the job.
- A workflow can have several jobs, and by default they run at the same time.
- A shell pipe ends with the last exit code; bash's `pipefail` changes that.
- Turn NuGet audit warnings into errors too.
- For xUnit v3 on the .NET 10 SDK or later, add `"test": { "runner": "Microsoft.Testing.Platform" }` to `global.json`, or `dotnet test` fails.
- Compare: `.github/workflows/ci.yml` in this game.
```

```notes
5 = "A failed step is a failed job."
```

## ci.yml

```yaml
name: ci
on: [pull_request]
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v5
      - uses: actions/setup-dotnet@v5
        with:
          global-json-file: global.json
      - run: dotnet restore --locked-mode -p:TreatWarningsAsErrors=true
      - run: dotnet format --verify-no-changes --no-restore
      - run: dotnet build --no-restore -warnaserror
      - run: dotnet test --no-build
```

```notes
11 = "Fails if the lock file is out of date."
13 = "No new warnings get in."
```

## incident-release.log

{{quiz:c4-incident-1}}

# Extra: generated code

- Generators work at compile time.
- Less reflection at run time.
- Vet the packages.

## idea.md

```md
# Code that writes code
- A source generator adds C# while you compile.
- `System.Text.Json` can generate the serializer for your types.
- The logging generator does it for log methods.
- Third-party analyzers come as NuGet packages.
- A package of analyzers is code that runs in your build: vet it.
- See the .NET docs, "Source generation in System.Text.Json".
```

```notes
3 = "Written by the compiler."
```

## Serializer.cs

```csharp
using System.Text.Json;
using System.Text.Json.Serialization;

var json = JsonSerializer.Serialize(new Ticket(12, "leak"), Tickets.Default.Ticket);
Console.WriteLine(json);

var back = JsonSerializer.Deserialize(json, Tickets.Default.Ticket);
Console.WriteLine(back);

record Ticket(int Number, string Subject);

[JsonSerializable(typeof(Ticket))]
partial class Tickets : JsonSerializerContext;
```

```output
{"Number":12,"Subject":"leak"}
Ticket { Number = 12, Subject = leak }
```

```notes
4 = "Generated metadata for `Ticket`."
13 = "The generator fills this class."
```
