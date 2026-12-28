+++
title = "The SDK, NuGet and lock files"
npc = "Master Iolanda Plumbline"
hello = [
  "Before the first stone, check the plumb line: which SDK builds this, and which packages go into it.",
  "A build that changes by itself is a wall that moves at night.",
]
after = "Good. Name the SDK, name each version once, keep the lock file honest and listen to the audit."

[techniques.csharp-pin-the-sdk-in-global-json]
name = "Pin the SDK in global.json"
desc = "Commit a `global.json` that names the SDK version and how far it may roll forward, so every machine builds with the SDK you chose."

[techniques.csharp-central-package-versions]
name = "Central package versions"
desc = "Write each package version once, in `Directory.Packages.props`. Projects list only the package names."

[techniques.csharp-locked-restore-in-ci]
name = "Locked restore in CI"
desc = "Commit `packages.lock.json` and restore with `--locked-mode` in CI, so a change in the package graph stops the build."

[techniques.csharp-audit-packages-on-every-build]
name = "Audit packages on every build"
desc = "Keep NuGet audit on, look at transitive packages too, and make serious findings fail the build."
+++

# The SDK and its version

- The SDK builds; the runtime runs.
- `global.json` chooses the SDK.
- Same source, same tools.

## ideia.md

```md
# The SDK and its version
- The SDK has the compiler and the `dotnet` commands. A server that only runs a published app needs the runtime, not the SDK.
- A framework-dependent publish (the default) uses the installed runtime. A self-contained one, `--self-contained` with a runtime id such as `-r linux-x64`, carries the runtime with it.
- SDK `11.0.101` is version 11.0, feature band 1, patch 01. `11.0.205` is in band 2.
- `dotnet` looks for `global.json` in the current folder and then in each folder above it.
- `rollForward` says which other SDK may be used. `disable`: only that exact one. `latestPatch`: the highest installed patch of the same band. `latestFeature`: the highest band and patch of the same 11.0.
- See the .NET docs, "global.json overview".
- Compare: Lambdaria's own C# examples pin their SDK in `crates/content/data/csharp-examples/global.json`.
```

```notes
2 = "Servers can stay smaller."
5 = "Where you run the command matters."
```

## Version.cs

```csharp
using System.Runtime.InteropServices;

var runtime = Environment.Version;
Console.WriteLine($"major: {runtime.Major}");
Console.WriteLine(RuntimeInformation.FrameworkDescription.StartsWith(".NET 11."));
```

```output
major: 11
True
```

```notes
3 = "The version of the runtime running you."
5 = "Is this a .NET 11 runtime?"
```

## commands.sh

```bash
dotnet new console -o Shop
dotnet build
dotnet run
dotnet test
dotnet publish -c Release
dotnet --list-sdks
```

```notes
5 = "Release build, ready to deploy."
6 = "What this machine has."
```

## global.json

```json
{
  "sdk": {
    "version": "11.0.101",
    "rollForward": "disable"
  }
}
```

```notes
3 = "The exact SDK wanted."
```

## incident-pipeline.log

{{quiz:c1-incident-1}}

# Packages and versions

- A project references packages.
- Versions can live in one file.
- One graph, one version of each.

## ideia.md

```md
# Packages and versions
- `PackageReference` adds a NuGet package. A plain version such as `2.1.100` means that one or higher, and restore picks the lowest that satisfies everyone.
- A dependency of your dependency is transitive. The graph has one version of each package.
- A version can also be a floating pattern, which restore resolves to the newest match it finds that day.
- With Central Package Management, `Directory.Packages.props` turns it on and holds each version in a `PackageVersion`. Projects write the reference without a version.
- A project can still ask for another version with `VersionOverride`.
- See the .NET docs, "Central Package Management".
- Compare: the root `Cargo.toml` of this Rust project names shared versions once, under `workspace.dependencies` (ADR 001).
```

```notes
2 = "A minimum, not an exact pin."
5 = "One place to change a version."
```

## Project.xml

```xml
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <TargetFramework>net11.0</TargetFramework>
    <Nullable>enable</Nullable>
    <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
  </PropertyGroup>
  <ItemGroup>
    <PackageReference Include="Dapper" Version="2.1.100" />
  </ItemGroup>
</Project>
```

```notes
3 = "The target .NET."
5 = "Warnings stop the build."
8 = "Without central management."
```

## Directory.Packages.props

```xml
<Project>
  <PropertyGroup>
    <ManagePackageVersionsCentrally>true</ManagePackageVersionsCentrally>
  </PropertyGroup>
  <ItemGroup>
    <PackageVersion Include="Dapper" Version="2.1.100" />
    <PackageVersion Include="Npgsql" Version="11.0.0" />
  </ItemGroup>
</Project>
```

```notes
3 = "Turns central management on."
6 = "The only place with the number."
```

## trap-catalog.xml

{{quiz:c2-trap-1}}

## incident-api.log

{{quiz:c2-incident-1}}

# Lock files

- The lock file records the graph.
- CI can refuse to change it.
- Upgrades are deliberate.

## ideia.md

```md
# Lock files
- Set `RestorePackagesWithLockFile` to `true` and restore writes `packages.lock.json`. Commit it.
- It records the version and the content hash of every package, direct and transitive.
- `dotnet restore --locked-mode` does not rewrite the file: if the project needs something else, restore fails.
- `dotnet restore --force-evaluate` resolves the graph again and rewrites the file.
- `dotnet nuget why <project> <package>` shows the chain of dependencies that brings a package in.
- To upgrade on purpose, change the version, restore, then review and commit the new lock file.
- See the .NET docs, "Locking dependencies".
- Compare: `Cargo.lock` records the resolved graph of a Rust project.
```

```notes
4 = "A failed restore beats a silent change."
```

## lock.sh

```bash
dotnet restore --locked-mode
dotnet nuget why Shop.csproj Npgsql
dotnet restore --force-evaluate
```

```notes
1 = "What CI runs."
2 = "Who brought Npgsql?"
```

## packages.lock.json

```json
{
  "version": 2,
  "dependencies": {
    "net11.0": {
      "Dapper": {
        "type": "Direct",
        "requested": "[2.1.100, )",
        "resolved": "2.1.100",
        "contentHash": "(base64 hash)"
      }
    }
  }
}
```

```notes
8 = "The version that was resolved."
9 = "Checked against the downloaded package."
```

## incident-release.log

{{quiz:c3-incident-1}}

# Audit and supply chain

- Restore checks known vulnerabilities.
- Map each package to a source.
- Read the name before you add it.

## ideia.md

```md
# Audit and supply chain
- NuGet audit runs during restore. A known vulnerability appears as a warning, `NU1901` to `NU1904`, from low to critical.
- A warning does not fail the build unless you turn it into an error, for example with `WarningsAsErrors`.
- A new advisory can arrive with no change in your code, so run restore in CI on a schedule too.
- Package source mapping tells which source may serve each id pattern. The most specific pattern wins.
- A signature shows where a package came from and that it was not altered, not that it is safe.
- A package with a name almost like a famous one may be a trap: typosquatting. Check the author, the downloads and the reserved-prefix mark.
- See the .NET docs, "Auditing package dependencies for security vulnerabilities" and "Package Source Mapping".
```

```notes
4 = "The same commit can turn red later."
```

## nuget.config

```xml
<configuration>
  <packageSources>
    <clear />
    <add key="nuget.org" value="https://api.nuget.org/v3/index.json" />
    <add key="company" value="https://packages.example.com/v3/index.json" />
  </packageSources>
  <packageSourceMapping>
    <packageSource key="company">
      <package pattern="Acme.*" />
    </packageSource>
    <packageSource key="nuget.org">
      <package pattern="*" />
    </packageSource>
  </packageSourceMapping>
</configuration>
```

```notes
9 = "Ids starting with Acme."
12 = "Everything else."
```

## Directory.Build.props

```xml
<Project>
  <PropertyGroup>
    <NuGetAudit>true</NuGetAudit>
    <NuGetAuditMode>all</NuGetAuditMode>
    <NuGetAuditLevel>low</NuGetAuditLevel>
  </PropertyGroup>
</Project>
```

```notes
4 = "Also looks at transitive packages."
```

## incident-report.log

{{quiz:c4-incident-1}}

# Extra: licenses

- Every package has a license.
- Licenses can change between versions.
- Check before you add.

## ideia.md

```md
# Extra: licenses
- The license of a package is on its nuget.org page and in the package's `.nuspec`. Permissive ones include MIT, BSD and Apache-2.0.
- Some popular .NET libraries moved to commercial licenses in a new major version. Each release carries its own terms.
- Transitive packages count too: list them before you ship.
- Read the terms before adding a package and before a major upgrade.
- See the .NET docs, ".nuspec File Reference for NuGet".
```

```notes
3 = "An upgrade can change the terms."
```

## licenses.sh

```bash
dotnet package list --include-transitive
dotnet package list --vulnerable
dotnet package list --outdated
```

```notes
1 = "Direct and transitive."
```
