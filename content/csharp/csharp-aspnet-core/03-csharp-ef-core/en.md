+++
title = "EF Core with PostgreSQL"
npc = "Master Iara Registry"
hello = [
  "You write in C#, the database answers in SQL. Skip reading the translation and you pay later.",
  "One query inside a loop looks harmless. A hundred of them do not.",
]
after = "Good. Reads without tracking, relations loaded at once and conflicts that show up instead of vanishing."

[techniques.csharp-no-tracking-for-reads]
name = "`AsNoTracking` for reads"
desc = "What will only be read does not need to be tracked by the context."

[techniques.csharp-include-or-project]
name = "Project or use `Include`"
desc = "Bring related data in the query itself, never with one query per item of a loop."

[techniques.csharp-concurrency-token]
name = "Detect the lost write"
desc = "A concurrency token, such as `xmin`, makes the save fail if the row changed."

[techniques.csharp-one-context-per-unit-of-work]
name = "One context per unit of work"
desc = "A `DbContext` is short-lived and single-flow: never shared between tasks."
+++

# The context and the tables

- A `DbContext` is the door to the database.
- Classes become tables, properties become columns.
- Nothing is written before `SaveChanges`.

## ideia.md

```md
# The context and the tables
- EF Core is an ORM; the `Npgsql.EntityFrameworkCore.PostgreSQL` package connects it to PostgreSQL through `UseNpgsql`.
- A `DbSet<T>` is a table; an `Id` property becomes the primary key.
- The connection string comes from configuration: `GetConnectionString("Default")` reads `ConnectionStrings:Default`.
- `Add` only takes note in the context; `SaveChangesAsync` sends the SQL.
- `EnsureCreatedAsync` creates the tables in a database that has none yet: fine for examples and tests, it does not update a schema.
- In a real project, the schema evolves with migrations, C# files kept in version control.
- On your machine, a single-file app assumes native AOT, which EF Core does not support: add `#:property PublishAot=false`. The game already does.
- Reference: .NET docs, "Entity Framework Core overview"; and the Npgsql EF Core provider docs.
- Compare: Lambdaria's `crates/server/src/db.rs` and `crates/server/migrations/`; in the Java track, "Spring Data JPA in depth".
```

```notes
3 = "`Id` is the convention for the key."
```

## Nursery.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Npgsql.EntityFrameworkCore.PostgreSQL
using Microsoft.EntityFrameworkCore;

var builder = WebApplication.CreateBuilder(args);
builder.Logging.ClearProviders();
var connection = builder.Configuration.GetConnectionString("Default");
builder.Services.AddDbContext<Nursery>(options => options.UseNpgsql(connection));
var app = builder.Build();

using var scope = app.Services.CreateScope();
var db = scope.ServiceProvider.GetRequiredService<Nursery>();
await db.Database.EnsureCreatedAsync();

db.Seedlings.Add(new Seedling { Species = "oak", Height = 30 });
db.Seedlings.Add(new Seedling { Species = "cedar", Height = 55 });
var written = await db.SaveChangesAsync();
Console.WriteLine($"written: {written}");
foreach (var seedling in await db.Seedlings.OrderBy(s => s.Height).ToListAsync())
{
    Console.WriteLine($"{seedling.Id} {seedling.Species} {seedling.Height}");
}

class Seedling
{
    public int Id { get; set; }
    public string Species { get; set; } = "";
    public int Height { get; set; }
}

class Nursery(DbContextOptions<Nursery> options) : DbContext(options)
{
    public DbSet<Seedling> Seedlings => Set<Seedling>();
}
```

```output
written: 2
1 oak 30
2 cedar 55
```

```notes
8 = "The context is registered as scoped."
13 = "Creates the tables of the example's empty database."
```

## migrations.sh

```bash
dotnet tool install --global dotnet-ef
dotnet ef migrations add Initial
dotnet ef database update
```

```notes
2 = "Runs in a project with a `.csproj`; writes the migration files."
```

# Queries translated to SQL

- LINQ over a `DbSet` becomes SQL.
- Not all C# has a translation.
- Tracking costs; reading does not need it.

## ideia.md

```md
# Queries translated to SQL
- The query only reaches the database when enumerated: `ToListAsync`, `CountAsync`, `FirstAsync`.
- `ToQueryString` shows the SQL that would be sent.
- A method of yours inside `Where` has no SQL: EF Core throws `InvalidOperationException` instead of filtering in memory.
- After `AsEnumerable` or `ToListAsync`, the rest runs in your process.
- The context tracks every entity it returns, to know what to write later.
- `AsNoTracking` turns tracking off: less memory and less work on reads.
- A projection into loose values, with `Select`, tracks nothing.
- Reference: .NET docs, "Efficient querying" and "Tracking vs. no-tracking queries".
```

```notes
4 = "Better an error than loading the whole table without telling."
```

## Translation.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Npgsql.EntityFrameworkCore.PostgreSQL
using Microsoft.EntityFrameworkCore;

var options = new DbContextOptionsBuilder<Nursery>()
    .UseNpgsql(Environment.GetEnvironmentVariable("ConnectionStrings__Default"))
    .Options;
using var db = new Nursery(options);
await db.Database.EnsureCreatedAsync();

var minimum = 40;
var query = db.Seedlings
    .Where(s => s.Height >= minimum)
    .OrderBy(s => s.Species)
    .Select(s => s.Species);
Console.WriteLine(query.ToQueryString());

try
{
    await db.Seedlings.Where(s => Rules.Rare(s.Species)).ToListAsync();
}
catch (InvalidOperationException)
{
    Console.WriteLine("does not translate");
}

static class Rules
{
    public static bool Rare(string species) => species.Length < 4;
}

class Seedling
{
    public int Id { get; set; }
    public string Species { get; set; } = "";
    public int Height { get; set; }
}

class Nursery(DbContextOptions<Nursery> options) : DbContext(options)
{
    public DbSet<Seedling> Seedlings => Set<Seedling>();
}
```

```output
-- @minimum='40'
SELECT s."Species"
FROM "Seedlings" AS s
WHERE s."Height" >= @minimum
ORDER BY s."Species"
does not translate
```

```notes
16 = "Shows the SQL without running the query."
20 = "`Rare` is C# code: the database does not know it."
```

## Tracking.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Npgsql.EntityFrameworkCore.PostgreSQL
using Microsoft.EntityFrameworkCore;

var options = new DbContextOptionsBuilder<Nursery>()
    .UseNpgsql(Environment.GetEnvironmentVariable("ConnectionStrings__Default"))
    .Options;
using (var setup = new Nursery(options))
{
    await setup.Database.EnsureCreatedAsync();
    setup.Seedlings.AddRange(new Seedling { Species = "oak" }, new Seedling { Species = "cedar" });
    await setup.SaveChangesAsync();
}

using var db = new Nursery(options);
await db.Seedlings.AsNoTracking().ToListAsync();
Console.WriteLine(db.ChangeTracker.Entries().Count());

var seedlings = await db.Seedlings.ToListAsync();
Console.WriteLine(db.ChangeTracker.Entries().Count());

seedlings[0].Height = 90;
Console.WriteLine(await db.SaveChangesAsync());

class Seedling
{
    public int Id { get; set; }
    public string Species { get; set; } = "";
    public int Height { get; set; }
}

class Nursery(DbContextOptions<Nursery> options) : DbContext(options)
{
    public DbSet<Seedling> Seedlings => Set<Seedling>();
}
```

```output
0
2
1
```

```notes
16 = "Read without tracking."
22 = "The change is detected because the seedling is tracked."
```

## incident-export.log

{{quiz:c2-incident-1}}

# Relations and N+1

- One query per item blows up the total.
- `Include` brings the relation along.
- Projection brings only what the screen shows.

## ideia.md

```md
# Relations and N+1
- N+1 is one query for the list and one more for each of its items.
- With ten rows nobody notices; with a thousand, the page takes seconds.
- `Include` loads the relation in the same trip to the database.
- `Select` builds the result with what the screen uses, counts included, and the database does the math.
- There is lazy loading, through proxies, which has to be turned on; inside a loop, it produces N+1 without a single line that looks like a query.
- A `DbCommandInterceptor` sees each command: good for counting in tests.
- Reference: .NET docs, "Loading related data" and "Interceptors".
```

```notes
6 = "The query hides behind a property."
```

## Beds.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Npgsql.EntityFrameworkCore.PostgreSQL
using Microsoft.EntityFrameworkCore;
using Microsoft.EntityFrameworkCore.Diagnostics;
using System.Data.Common;

var counter = new Counter();
var options = new DbContextOptionsBuilder<Nursery>()
    .UseNpgsql(Environment.GetEnvironmentVariable("ConnectionStrings__Default"))
    .AddInterceptors(counter)
    .Options;
using (var setup = new Nursery(options))
{
    await setup.Database.EnsureCreatedAsync();
    foreach (var name in new[] { "north", "south", "east" })
    {
        setup.Beds.Add(new Bed { Name = name, Seedlings = { new Seedling(), new Seedling() } });
    }

    await setup.SaveChangesAsync();
}

using var db = new Nursery(options);
counter.Total = 0;
foreach (var bed in await db.Beds.ToListAsync())
{
    await db.Seedlings.Where(s => s.BedId == bed.Id).ToListAsync();
}
Console.WriteLine($"loop: {counter.Total}");

db.ChangeTracker.Clear();
counter.Total = 0;
await db.Beds.Include(b => b.Seedlings).ToListAsync();
Console.WriteLine($"Include: {counter.Total}");

counter.Total = 0;
var summary = await db.Beds
    .OrderBy(b => b.Name)
    .Select(b => new { b.Name, Total = b.Seedlings.Count })
    .ToListAsync();
Console.WriteLine($"projection: {counter.Total}");
Console.WriteLine(string.Join(" ", summary.Select(r => $"{r.Name}={r.Total}")));

class Counter : DbCommandInterceptor
{
    public int Total { get; set; }

    public override ValueTask<InterceptionResult<DbDataReader>> ReaderExecutingAsync(
        DbCommand command, CommandEventData data, InterceptionResult<DbDataReader> result,
        CancellationToken token = default)
    {
        Total++;
        return ValueTask.FromResult(result);
    }
}

class Bed
{
    public int Id { get; set; }
    public string Name { get; set; } = "";
    public List<Seedling> Seedlings { get; } = [];
}

class Seedling
{
    public int Id { get; set; }
    public int BedId { get; set; }
}

class Nursery(DbContextOptions<Nursery> options) : DbContext(options)
{
    public DbSet<Bed> Beds => Set<Bed>();
    public DbSet<Seedling> Seedlings => Set<Seedling>();
}
```

```output
loop: 4
Include: 1
projection: 1
east=2 north=2 south=2
```

```notes
27 = "One trip to the database per bed."
31 = "Forgets what was already loaded."
48 = "Called before each asynchronous query."
```

## trap-report.cs

{{quiz:c3-trap-1}}

## incident-invoices.log

{{quiz:c3-incident-1}}

# Saving, transactions and conflicts

- `SaveChanges` is all or nothing.
- An explicit transaction joins several steps.
- `xmin` reports who wrote in between.

## ideia.md

```md
# Saving, transactions and conflicts
- Each `SaveChangesAsync` runs in a transaction: if one command fails, none stays.
- `BeginTransactionAsync` opens a transaction that covers several saves, until `CommitAsync` or `RollbackAsync`.
- Unprotected, whoever writes last wins and the other change vanishes.
- Optimistic concurrency locks nothing: on save, it checks that the row is the one that was read.
- In PostgreSQL, `xmin` is a system column that changes on each update; a `uint` property with `IsRowVersion` uses it as the token.
- The comparison uses the version the context kept when reading.
- When the row changed, `DbUpdateConcurrencyException` comes out: read again and decide.
- Reference: .NET docs, "Handling concurrency conflicts".
```

```notes
5 = "Nothing to lock: only compare."
```

## Atomic.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Npgsql.EntityFrameworkCore.PostgreSQL
using Microsoft.EntityFrameworkCore;

var options = new DbContextOptionsBuilder<Nursery>()
    .UseNpgsql(Environment.GetEnvironmentVariable("ConnectionStrings__Default"))
    .Options;
using (var setup = new Nursery(options))
{
    await setup.Database.EnsureCreatedAsync();
}

using (var batch = new Nursery(options))
{
    batch.Tags.Add(new Tag { Code = "A1" });
    batch.Tags.Add(new Tag { Code = "A1" });
    try
    {
        await batch.SaveChangesAsync();
    }
    catch (DbUpdateException)
    {
        Console.WriteLine("duplicate");
    }
}

using var db = new Nursery(options);
Console.WriteLine(await db.Tags.CountAsync());

await using (var transaction = await db.Database.BeginTransactionAsync())
{
    db.Tags.Add(new Tag { Code = "B1" });
    await db.SaveChangesAsync();
    Console.WriteLine(await db.Tags.CountAsync());
    await transaction.RollbackAsync();
}
Console.WriteLine(await db.Tags.CountAsync());

class Tag
{
    public int Id { get; set; }
    public string Code { get; set; } = "";
}

class Nursery(DbContextOptions<Nursery> options) : DbContext(options)
{
    public DbSet<Tag> Tags => Set<Tag>();

    protected override void OnModelCreating(ModelBuilder model) =>
        model.Entity<Tag>().HasIndex(t => t.Code).IsUnique();
}
```

```output
duplicate
0
1
0
```

```notes
30 = "From here on, everything can be undone."
50 = "The unique index refuses a repeated code."
```

## Conflict.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Npgsql.EntityFrameworkCore.PostgreSQL
using Microsoft.EntityFrameworkCore;

var options = new DbContextOptionsBuilder<Nursery>()
    .UseNpgsql(Environment.GetEnvironmentVariable("ConnectionStrings__Default"))
    .Options;
using (var setup = new Nursery(options))
{
    await setup.Database.EnsureCreatedAsync();
    setup.Pots.Add(new Pot { Liters = 5 });
    await setup.SaveChangesAsync();
}

using var first = new Nursery(options);
using var second = new Nursery(options);
var a = await first.Pots.SingleAsync();
var b = await second.Pots.SingleAsync();

a.Liters = 8;
await first.SaveChangesAsync();
b.Liters = 3;
try
{
    await second.SaveChangesAsync();
}
catch (DbUpdateConcurrencyException)
{
    Console.WriteLine("conflict");
}

using var reader = new Nursery(options);
Console.WriteLine((await reader.Pots.SingleAsync()).Liters);

class Pot
{
    public int Id { get; set; }
    public int Liters { get; set; }
    public uint Version { get; set; }
}

class Nursery(DbContextOptions<Nursery> options) : DbContext(options)
{
    public DbSet<Pot> Pots => Set<Pot>();

    protected override void OnModelCreating(ModelBuilder model) =>
        model.Entity<Pot>().Property(p => p.Version).IsRowVersion();
}
```

```output
conflict
8
```

```notes
18 = "Both read the same version."
47 = "`xmin` becomes the concurrency token."
```

## incident-prices.log

{{quiz:c4-incident-1}}

# Extra: one context at a time

- A context serves one operation at a time.
- Per request, the scoped registration is enough.
- Parallel work needs separate contexts.

## ideia.md

```md
# Extra: one context at a time
- A `DbContext` is not thread-safe; a second operation before the first one ends throws `InvalidOperationException`.
- In an API, the scoped context gives one per request.
- To run in parallel, `AddDbContextFactory` hands out a new context on each `CreateDbContextAsync`.
- A long-lived context piles up entities and hands back the ones it already read.
- Compiled queries, with `EF.CompileAsyncQuery`, keep the translation of a very frequent query.
- `AsSplitQuery` fetches each included collection with its own query, without multiplying rows in a single result.
```

```notes
2 = "The rule holds even without threads: not waiting is enough."
```

## Busy.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Npgsql.EntityFrameworkCore.PostgreSQL
using Microsoft.EntityFrameworkCore;

var options = new DbContextOptionsBuilder<Nursery>()
    .UseNpgsql(Environment.GetEnvironmentVariable("ConnectionStrings__Default"))
    .Options;
using var db = new Nursery(options);
await db.Database.EnsureCreatedAsync();

var slow = db.Database.ExecuteSqlRawAsync("select pg_sleep(1)");
try
{
    await db.Seedlings.CountAsync();
}
catch (InvalidOperationException)
{
    Console.WriteLine("context busy");
}
await slow;
Console.WriteLine(await db.Seedlings.CountAsync());

class Seedling
{
    public int Id { get; set; }
}

class Nursery(DbContextOptions<Nursery> options) : DbContext(options)
{
    public DbSet<Seedling> Seedlings => Set<Seedling>();
}
```

```output
context busy
0
```

```notes
11 = "Started and not awaited."
```
