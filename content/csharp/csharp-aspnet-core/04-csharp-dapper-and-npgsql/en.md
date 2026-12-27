+++
title = "SQL by hand with Dapper and Npgsql"
npc = "Master Tadeu Lever"
hello = [
  "SQL you write is SQL you answer for. Values go in parameters, never glued into the text.",
  "A connection is a loan. Whoever does not give it back keeps the whole line waiting.",
]
after = "Good. Parameters, transactions the size of the use case, connections returned and queries on a clock."

[techniques.csharp-parameterize-sql]
name = "Parameters, never glued SQL"
desc = "Values from outside go in parameters; the SQL text stays fixed."

[techniques.csharp-one-transaction-per-use-case]
name = "One transaction per use case"
desc = "What only makes sense together is written together, or not at all."

[techniques.csharp-dispose-connections]
name = "Give the connection back"
desc = "`await using` returns the connection to the pool however the block ends."

[techniques.csharp-bound-command-time]
name = "Put queries on a clock"
desc = "A timeout and the request's token keep a query from holding a connection forever."
+++

# The data source and connections

- The `NpgsqlDataSource` hands out connections.
- One for the whole app.
- Connection, command and reader are disposable.

## ideia.md

```md
# The data source and connections
- Npgsql is the PostgreSQL driver for .NET.
- `NpgsqlDataSource.Create` takes the connection string; create only one and reuse it.
- `OpenConnectionAsync` lends a connection; disposing it gives it back.
- `await using` disposes at the end of the block, even when an exception comes out.
- `ExecuteNonQueryAsync` for commands, `ExecuteReaderAsync` for rows.
- `ExecuteScalarAsync` returns the first value as `object`, holding the .NET type that matches the column's PostgreSQL type.
- In an API, `builder.Services.AddSingleton(NpgsqlDataSource.Create(text))` makes the data source available to handlers.
- On your machine, a single-file app assumes native AOT, which Dapper does not support: add `#:property PublishAot=false`. The game already does.
- Reference: Npgsql docs, "Basic usage".
```

```notes
3 = "The data source owns the pool."
```

## Station.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Npgsql
using Npgsql;

var builder = WebApplication.CreateBuilder(args);
var text = builder.Configuration.GetConnectionString("Default")!;
await using var source = NpgsqlDataSource.Create(text);

await using var connection = await source.OpenConnectionAsync();
await using (var create = new NpgsqlCommand(
    "create table readings (hour int, degrees int); insert into readings values (6, 14), (12, 27)", connection))
{
    await create.ExecuteNonQueryAsync();
}

await using var query = new NpgsqlCommand("select hour, degrees from readings order by hour", connection);
await using var reader = await query.ExecuteReaderAsync();
while (await reader.ReadAsync())
{
    Console.WriteLine($"{reader.GetInt32(0)}h {reader.GetInt32(1)}°");
}
```

```output
6h 14°
12h 27°
```

```notes
6 = "The connection string comes from configuration."
18 = "One row at a time."
```

# Parameters and mapping

- A value is never glued into SQL.
- `@name` marks a parameter.
- Dapper turns rows into objects.

## ideia.md

```md
# Parameters and mapping
- With the text built by interpolation, what the user types becomes part of the command: SQL injection.
- A parameter travels apart from the SQL, so it is never read as a command.
- Dapper is a small package that extends the connection with `QueryAsync<T>` and `ExecuteAsync`.
- Parameters come from an anonymous object: `new { name }` fills `@name`.
- Columns match the record's constructor by name, ignoring case.
- `QuerySingleOrDefaultAsync<T>` expects at most one row and returns the default when there is none.
- Reference: the `Dapper` package docs on NuGet.
```

```notes
3 = "The separation protects, not escaping."
```

## Search.cs

```csharp
#:package Npgsql
#:package Dapper
using Dapper;
using Npgsql;

await using var source = NpgsqlDataSource.Create(Environment.GetEnvironmentVariable("ConnectionStrings__Default")!);
await using var connection = await source.OpenConnectionAsync();
await connection.ExecuteAsync("""
    create table members (id int, name text);
    insert into members values (1, 'Ana'), (2, 'Bruno'), (3, 'Carla')
    """);

var typed = "x' or '1'='1";
var glued = await connection.QueryAsync<Member>($"select id, name from members where name = '{typed}'");
Console.WriteLine($"glued: {glued.Count()}");

var apart = await connection.QueryAsync<Member>("select id, name from members where name = @name", new { name = typed });
Console.WriteLine($"parameter: {apart.Count()}");

var one = await connection.QuerySingleOrDefaultAsync<Member>("select id, name from members where id = @id", new { id = 2 });
Console.WriteLine(one);

record Member(int Id, string Name);
```

```output
glued: 3
parameter: 0
Member { Id = 2, Name = Bruno }
```

```notes
14 = "The typed text became part of the command."
17 = "Here it is only a value."
```

## trap-orders.cs

{{quiz:c2-trap-1}}

# Many ids and transactions

- One query for the whole list.
- The transaction groups the steps.
- Without commit, nothing stays.

## ideia.md

```md
# Many ids and transactions
- One query per id makes as many trips to the database as there are ids.
- `where id = any(@ids)` takes an array as a single PostgreSQL parameter.
- Npgsql sends native arrays, and Dapper passes them on without rewriting the SQL.
- `BeginTransactionAsync` opens the transaction; `CommitAsync` confirms it.
- Disposing a transaction without commit undoes everything it did.
- The transaction covers the whole use case: not one command short.
- Reference: PostgreSQL docs, "Arrays".
```

```notes
3 = "One array, one parameter."
```

## Batch.cs

```csharp
#:package Npgsql
#:package Dapper
using Dapper;
using Npgsql;

await using var source = NpgsqlDataSource.Create(Environment.GetEnvironmentVariable("ConnectionStrings__Default")!);
await using var connection = await source.OpenConnectionAsync();
await connection.ExecuteAsync("""
    create table parts (id int primary key, name text);
    insert into parts values (1, 'axle'), (2, 'pin'), (3, 'spring'), (4, 'rim')
    """);

int[] wanted = [4, 1, 3];
var trips = 0;
foreach (var id in wanted)
{
    await connection.QuerySingleAsync<string>("select name from parts where id = @id", new { id });
    trips++;
}
Console.WriteLine($"loop: {trips} commands");

var names = await connection.QueryAsync<string>(
    "select name from parts where id = any(@ids) order by id", new { ids = wanted });
Console.WriteLine($"one command: {string.Join(", ", names)}");
```

```output
loop: 3 commands
one command: axle, spring, rim
```

```notes
15 = "Three ids, three commands."
22 = "All three at once."
```

## Safes.cs

```csharp
#:package Npgsql
#:package Dapper
using Dapper;
using Npgsql;

await using var source = NpgsqlDataSource.Create(Environment.GetEnvironmentVariable("ConnectionStrings__Default")!);
await using var connection = await source.OpenConnectionAsync();
await connection.ExecuteAsync("""
    create table safes (owner text primary key, coins int check (coins >= 0));
    insert into safes values ('Ana', 10), ('Bruno', 2)
    """);

await Transfer("Ana", "Bruno", 4);
await Transfer("Bruno", "Ana", 50);

foreach (var line in await connection.QueryAsync<string>("select owner || ' ' || coins from safes order by owner"))
{
    Console.WriteLine(line);
}

async Task Transfer(string from, string to, int amount)
{
    await using var transaction = await connection.BeginTransactionAsync();
    try
    {
        await connection.ExecuteAsync(
            "update safes set coins = coins + @amount where owner = @to", new { amount, to }, transaction);
        await connection.ExecuteAsync(
            "update safes set coins = coins - @amount where owner = @from", new { amount, from }, transaction);
        await transaction.CommitAsync();
    }
    catch (PostgresException error)
    {
        Console.WriteLine($"refused {error.SqlState}");
    }
}
```

```output
refused 23514
Ana 6
Bruno 6
```

```notes
23 = "Without the commit, disposal undoes."
29 = "The table's `check` refuses a negative balance."
```

## incident-stock.log

{{quiz:c3-incident-1}}

# Timeouts and the pool

- A query without a limit can wait too long.
- The pool is small and shared.
- Cancelling the request should stop the database.

## ideia.md

```md
# Timeouts and the pool
- Each command has a time limit, `commandTimeout` in Dapper, in seconds; the Npgsql default is 30, and 0 turns it off.
- A `CancellationToken` reaches Dapper inside a `CommandDefinition`.
- In an API, the request's token is cancelled when the client gives up.
- Closing a connection returns it to the pool, ready for the next one.
- `Maximum Pool Size` limits how many exist; `Timeout` is how long to wait for a free one.
- Growing the pool does not fix a forgotten connection: it only delays the shortage.
- Reference: Npgsql docs, "Connection pooling".
```

```notes
5 = "The pool lives in the data source."
```

## Limits.cs

```csharp
#:package Npgsql
#:package Dapper
using Dapper;
using Npgsql;

await using var source = NpgsqlDataSource.Create(Environment.GetEnvironmentVariable("ConnectionStrings__Default")!);
await using var connection = await source.OpenConnectionAsync();

try
{
    await connection.ExecuteAsync("select pg_sleep(30)", commandTimeout: 1);
}
catch (NpgsqlException error) when (error.InnerException is TimeoutException)
{
    Console.WriteLine("command timeout");
}

using var cancel = new CancellationTokenSource(TimeSpan.FromMilliseconds(100));
try
{
    await connection.ExecuteAsync(new CommandDefinition("select pg_sleep(30)", cancellationToken: cancel.Token));
}
catch (OperationCanceledException)
{
    Console.WriteLine("cancelled");
}

Console.WriteLine(await connection.ExecuteScalarAsync<int>("select 1"));
```

```output
command timeout
cancelled
1
```

```notes
11 = "One second is far less than thirty."
21 = "The token interrupts the query on the server."
```

## Pool.cs

```csharp
#:package Npgsql
using Npgsql;

var text = Environment.GetEnvironmentVariable("ConnectionStrings__Default")! + ";Maximum Pool Size=1;Timeout=1";
await using var source = NpgsqlDataSource.Create(text);

var first = await source.OpenConnectionAsync();
try
{
    await using var second = await source.OpenConnectionAsync();
}
catch (NpgsqlException)
{
    Console.WriteLine("no free connection");
}

await first.DisposeAsync();
await using var third = await source.OpenConnectionAsync();
Console.WriteLine(third.State);
```

```output
no free connection
Open
```

```notes
4 = "A pool of a single connection, to see the effect."
17 = "Given back, the connection serves again."
```

## incident-pool.log

{{quiz:c4-incident-1}}

## incident-report.log

{{quiz:c4-incident-2}}

# Extra: EF Core or Dapper

- The two can live together.
- Choose per query, not by taste.
- Bulk loads have their own way.

## ideia.md

```md
# Extra: EF Core or Dapper
- EF Core earns its price in writes across several entities, migrations and queries written in LINQ.
- Dapper is good when the SQL is what matters: reports, PostgreSQL features, hot paths.
- Dapper runs over the context's connection, obtained with `Database.GetDbConnection`, but it cannot see what was not saved yet.
- For many rows, `COPY` is much faster than one `insert` at a time.
- In Npgsql, `BeginBinaryImportAsync` opens the `COPY` and `CompleteAsync` confirms the load.
- Compare: the `sqlx` queries with bound parameters in Lambdaria's `crates/server/src/auth/session.rs`.
```

```notes
3 = "The mix is common and has a catch."
```

## Load.cs

```csharp
#:package Npgsql
using Npgsql;

await using var source = NpgsqlDataSource.Create(Environment.GetEnvironmentVariable("ConnectionStrings__Default")!);
await using var connection = await source.OpenConnectionAsync();
await using (var create = new NpgsqlCommand("create table measures (n int)", connection))
{
    await create.ExecuteNonQueryAsync();
}

await using (var copy = await connection.BeginBinaryImportAsync("copy measures (n) from stdin (format binary)"))
{
    for (var n = 1; n <= 1000; n++)
    {
        await copy.StartRowAsync();
        await copy.WriteAsync(n);
    }

    await copy.CompleteAsync();
}

await using var count = new NpgsqlCommand("select sum(n) from measures", connection);
Console.WriteLine(await count.ExecuteScalarAsync());
```

```output
500500
```

```notes
11 = "One stream of data, not a thousand commands."
```
