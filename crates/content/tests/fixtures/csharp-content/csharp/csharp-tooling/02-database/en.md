+++
title = "Database"
npc = "Master Carlos"
hello = ["Let's run C#."]
after = "Now you run C#."
+++

# C# programs

- Each example gets a fresh database.

## Heroes.cs

```csharp
#:package Npgsql

using Npgsql;

var connection = Environment.GetEnvironmentVariable("ConnectionStrings__Default")!;
await using var source = NpgsqlDataSource.Create(connection);
await using (var create = source.CreateCommand("CREATE TABLE heroes (name text)"))
{
    await create.ExecuteNonQueryAsync();
}
await using (var insert = source.CreateCommand("INSERT INTO heroes VALUES ('Ana'), ('Bia')"))
{
    await insert.ExecuteNonQueryAsync();
}
await using var count = source.CreateCommand("SELECT count(*) FROM heroes");
Console.WriteLine(await count.ExecuteScalarAsync());
```

```output
2
```
