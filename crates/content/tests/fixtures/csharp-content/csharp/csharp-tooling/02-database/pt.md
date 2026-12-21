+++
title = "Banco"
npc = "Mestre Carlos"
hello = ["Vamos rodar C#."]
after = "Agora você roda C#."
+++

# Programas em C#

- Cada exemplo ganha um banco novo.

## Herois.cs

```csharp
#:package Npgsql

using Npgsql;

var connection = Environment.GetEnvironmentVariable("ConnectionStrings__Default")!;
await using var source = NpgsqlDataSource.Create(connection);
await using (var create = source.CreateCommand("CREATE TABLE herois (nome text)"))
{
    await create.ExecuteNonQueryAsync();
}
await using (var insert = source.CreateCommand("INSERT INTO herois VALUES ('Ana'), ('Bia')"))
{
    await insert.ExecuteNonQueryAsync();
}
await using var count = source.CreateCommand("SELECT count(*) FROM herois");
Console.WriteLine(await count.ExecuteScalarAsync());
```

```output
2
```
