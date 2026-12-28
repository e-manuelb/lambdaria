+++
title = "SQL à mão com Dapper e Npgsql"
npc = "Mestre Tadeu Alavanca"
hello = [
  "SQL escrito por você é SQL que você responde por ele. Valor vai em parâmetro, nunca colado no texto.",
  "Conexão é emprestada. Quem não devolve deixa a fila inteira esperando.",
]
after = "Bom. Parâmetros, transações do tamanho do caso de uso, conexões devolvidas e consultas com prazo."

[techniques.csharp-parameterize-sql]
name = "Parâmetros, nunca SQL colado"
desc = "Valores vindos de fora vão em parâmetros; o texto do SQL fica fixo."

[techniques.csharp-one-transaction-per-use-case]
name = "Uma transação por caso de uso"
desc = "O que só faz sentido junto é gravado junto, ou não é gravado."

[techniques.csharp-dispose-connections]
name = "Devolva a conexão"
desc = "`await using` devolve a conexão ao pool em qualquer saída do bloco."

[techniques.csharp-bound-command-time]
name = "Dê prazo às consultas"
desc = "Um tempo limite e o token do pedido impedem que uma consulta segure a conexão para sempre."
+++

# O data source e as conexões

- O `NpgsqlDataSource` entrega conexões.
- Um para o app inteiro.
- Conexão, comando e leitor são descartáveis.

## ideia.md

```md
# O data source e as conexões
- Npgsql é o driver do PostgreSQL para .NET.
- `NpgsqlDataSource.Create` recebe a string de conexão; crie um só e reaproveite.
- `OpenConnectionAsync` empresta uma conexão; descartá-la a devolve.
- `await using` descarta no fim do bloco, mesmo quando sai uma exceção.
- `ExecuteNonQueryAsync` para comandos, `ExecuteReaderAsync` para linhas.
- `ExecuteScalarAsync` devolve o primeiro valor como `object`, contendo o tipo .NET que corresponde ao tipo PostgreSQL da coluna.
- Em uma API, `construtor.Services.AddSingleton(NpgsqlDataSource.Create(texto))` deixa o data source disponível aos handlers.
- Na sua máquina, um app de um arquivo supõe AOT nativo, que o Dapper não suporta: acrescente `#:property PublishAot=false`. O jogo já faz isso.
- Referência: documentação do Npgsql, "Basic usage".
```

```notes
3 = "O data source é o dono do pool."
```

## Estacao.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Npgsql
using Npgsql;

var construtor = WebApplication.CreateBuilder(args);
var texto = construtor.Configuration.GetConnectionString("Default")!;
await using var fonte = NpgsqlDataSource.Create(texto);

await using var conexao = await fonte.OpenConnectionAsync();
await using (var criar = new NpgsqlCommand(
    "create table leituras (hora int, graus int); insert into leituras values (6, 14), (12, 27)", conexao))
{
    await criar.ExecuteNonQueryAsync();
}

await using var consulta = new NpgsqlCommand("select hora, graus from leituras order by hora", conexao);
await using var leitor = await consulta.ExecuteReaderAsync();
while (await leitor.ReadAsync())
{
    Console.WriteLine($"{leitor.GetInt32(0)}h {leitor.GetInt32(1)}°");
}
```

```output
6h 14°
12h 27°
```

```notes
6 = "A string de conexão vem da configuração."
18 = "Uma linha por vez."
```

# Parâmetros e mapeamento

- Valor nunca é colado no SQL.
- `@nome` marca um parâmetro.
- O Dapper transforma linhas em objetos.

## ideia.md

```md
# Parâmetros e mapeamento
- Com o texto montado por interpolação, o que o usuário digita vira parte do comando: injeção de SQL.
- Um parâmetro viaja separado do SQL, então nunca é lido como comando.
- Dapper é um pacote pequeno que estende a conexão com `QueryAsync<T>` e `ExecuteAsync`.
- Os parâmetros vêm de um objeto anônimo: `new { nome }` preenche `@nome`.
- As colunas casam com o construtor do record pelo nome, sem diferenciar maiúsculas.
- `QuerySingleOrDefaultAsync<T>` espera no máximo uma linha e devolve o padrão quando não há nenhuma.
- Referência: documentação do pacote `Dapper` no NuGet.
```

```notes
3 = "A separação é o que protege, não o escape."
```

## Busca.cs

```csharp
#:package Npgsql
#:package Dapper
using Dapper;
using Npgsql;

await using var fonte = NpgsqlDataSource.Create(Environment.GetEnvironmentVariable("ConnectionStrings__Default")!);
await using var conexao = await fonte.OpenConnectionAsync();
await conexao.ExecuteAsync("""
    create table socios (id int, nome text);
    insert into socios values (1, 'Ana'), (2, 'Bruno'), (3, 'Carla')
    """);

var digitado = "x' or '1'='1";
var colado = await conexao.QueryAsync<Socio>($"select id, nome from socios where nome = '{digitado}'");
Console.WriteLine($"colado: {colado.Count()}");

var separado = await conexao.QueryAsync<Socio>("select id, nome from socios where nome = @nome", new { nome = digitado });
Console.WriteLine($"parâmetro: {separado.Count()}");

var um = await conexao.QuerySingleOrDefaultAsync<Socio>("select id, nome from socios where id = @id", new { id = 2 });
Console.WriteLine(um);

record Socio(int Id, string Nome);
```

```output
colado: 3
parâmetro: 0
Socio { Id = 2, Nome = Bruno }
```

```notes
14 = "O texto digitado virou parte do comando."
17 = "Aqui ele é só um valor."
```

## armadilha-pedidos.cs

{{quiz:c2-trap-1}}

# Muitos ids e transações

- Uma consulta para a lista inteira.
- A transação agrupa os passos.
- Sem commit, nada fica.

## ideia.md

```md
# Muitos ids e transações
- Uma consulta por id faz tantas idas ao banco quantos forem os ids.
- `where id = any(@ids)` recebe um array como um único parâmetro do PostgreSQL.
- O Npgsql envia arrays nativos, e o Dapper os repassa sem reescrever o SQL.
- `BeginTransactionAsync` abre a transação; `CommitAsync` confirma.
- Descartar uma transação sem commit desfaz tudo o que ela fez.
- A transação cobre o caso de uso inteiro: nem um comando a menos.
- Referência: documentação do PostgreSQL, "Arrays".
```

```notes
3 = "Um array, um parâmetro."
```

## Lista.cs

```csharp
#:package Npgsql
#:package Dapper
using Dapper;
using Npgsql;

await using var fonte = NpgsqlDataSource.Create(Environment.GetEnvironmentVariable("ConnectionStrings__Default")!);
await using var conexao = await fonte.OpenConnectionAsync();
await conexao.ExecuteAsync("""
    create table pecas (id int primary key, nome text);
    insert into pecas values (1, 'eixo'), (2, 'pino'), (3, 'mola'), (4, 'aro')
    """);

int[] pedidas = [4, 1, 3];
var idas = 0;
foreach (var id in pedidas)
{
    await conexao.QuerySingleAsync<string>("select nome from pecas where id = @id", new { id });
    idas++;
}
Console.WriteLine($"laço: {idas} comandos");

var nomes = await conexao.QueryAsync<string>(
    "select nome from pecas where id = any(@ids) order by id", new { ids = pedidas });
Console.WriteLine($"um comando: {string.Join(", ", nomes)}");
```

```output
laço: 3 comandos
um comando: eixo, mola, aro
```

```notes
15 = "Três ids, três comandos."
22 = "Os três de uma vez."
```

## Cofres.cs

```csharp
#:package Npgsql
#:package Dapper
using Dapper;
using Npgsql;

await using var fonte = NpgsqlDataSource.Create(Environment.GetEnvironmentVariable("ConnectionStrings__Default")!);
await using var conexao = await fonte.OpenConnectionAsync();
await conexao.ExecuteAsync("""
    create table cofres (dono text primary key, moedas int check (moedas >= 0));
    insert into cofres values ('Ana', 10), ('Bruno', 2)
    """);

await Transferir("Ana", "Bruno", 4);
await Transferir("Bruno", "Ana", 50);

foreach (var linha in await conexao.QueryAsync<string>("select dono || ' ' || moedas from cofres order by dono"))
{
    Console.WriteLine(linha);
}

async Task Transferir(string de, string para, int valor)
{
    await using var transacao = await conexao.BeginTransactionAsync();
    try
    {
        await conexao.ExecuteAsync(
            "update cofres set moedas = moedas + @valor where dono = @para", new { valor, para }, transacao);
        await conexao.ExecuteAsync(
            "update cofres set moedas = moedas - @valor where dono = @de", new { valor, de }, transacao);
        await transacao.CommitAsync();
    }
    catch (PostgresException erro)
    {
        Console.WriteLine($"recusada {erro.SqlState}");
    }
}
```

```output
recusada 23514
Ana 6
Bruno 6
```

```notes
23 = "Sem o commit, o descarte desfaz."
29 = "O `check` da tabela recusa saldo negativo."
```

## incidente-estoque.log

{{quiz:c3-incident-1}}

# Prazos e o pool

- Consulta sem prazo pode esperar demais.
- O pool é pequeno e compartilhado.
- Cancelar o pedido deve parar o banco.

## ideia.md

```md
# Prazos e o pool
- Cada comando tem um tempo limite, `commandTimeout` no Dapper, em segundos; o padrão do Npgsql é 30, e 0 desliga.
- Um `CancellationToken` chega ao Dapper dentro de um `CommandDefinition`.
- Numa API, o token do pedido é cancelado quando o cliente desiste.
- Fechar uma conexão a devolve ao pool, pronta para o próximo.
- `Maximum Pool Size` limita quantas existem; `Timeout` é quanto se espera por uma livre.
- Aumentar o pool não conserta conexão esquecida: só adia a falta.
- Referência: documentação do Npgsql, "Connection pooling".
```

```notes
5 = "O pool vive no data source."
```

## Limites.cs

```csharp
#:package Npgsql
#:package Dapper
using Dapper;
using Npgsql;

await using var fonte = NpgsqlDataSource.Create(Environment.GetEnvironmentVariable("ConnectionStrings__Default")!);
await using var conexao = await fonte.OpenConnectionAsync();

try
{
    await conexao.ExecuteAsync("select pg_sleep(30)", commandTimeout: 1);
}
catch (NpgsqlException erro) when (erro.InnerException is TimeoutException)
{
    Console.WriteLine("prazo do comando");
}

using var cancelar = new CancellationTokenSource(TimeSpan.FromMilliseconds(100));
try
{
    await conexao.ExecuteAsync(new CommandDefinition("select pg_sleep(30)", cancellationToken: cancelar.Token));
}
catch (OperationCanceledException)
{
    Console.WriteLine("cancelado");
}

Console.WriteLine(await conexao.ExecuteScalarAsync<int>("select 1"));
```

```output
prazo do comando
cancelado
1
```

```notes
11 = "Um segundo é muito menos que trinta."
21 = "O token interrompe a consulta no servidor."
```

## Piscina.cs

```csharp
#:package Npgsql
using Npgsql;

var texto = Environment.GetEnvironmentVariable("ConnectionStrings__Default")! + ";Maximum Pool Size=1;Timeout=1";
await using var fonte = NpgsqlDataSource.Create(texto);

var primeira = await fonte.OpenConnectionAsync();
try
{
    await using var segunda = await fonte.OpenConnectionAsync();
}
catch (NpgsqlException)
{
    Console.WriteLine("sem conexão livre");
}

await primeira.DisposeAsync();
await using var terceira = await fonte.OpenConnectionAsync();
Console.WriteLine(terceira.State);
```

```output
sem conexão livre
Open
```

```notes
4 = "Um pool de uma conexão só, para ver o efeito."
17 = "Devolvida, a conexão serve de novo."
```

## incidente-pool.log

{{quiz:c4-incident-1}}

## incidente-relatorio.log

{{quiz:c4-incident-2}}

# Extra: EF Core ou Dapper

- Os dois podem conviver.
- Escolha por consulta, não por gosto.
- Carga em massa tem caminho próprio.

## ideia.md

```md
# Extra: EF Core ou Dapper
- O EF Core paga o seu preço em escritas com várias entidades, migrações e consultas escritas em LINQ.
- O Dapper é bom quando o SQL é o que importa: relatórios, recursos do PostgreSQL, caminhos quentes.
- Dapper roda sobre a conexão do contexto, obtida com `Database.GetDbConnection`, mas não enxerga o que ainda não foi salvo.
- Para muitas linhas, `COPY` é bem mais rápido que um `insert` por vez.
- No Npgsql, `BeginBinaryImportAsync` abre o `COPY` e `CompleteAsync` confirma a carga.
- Compare: as consultas com parâmetros do `sqlx` em `crates/server/src/auth/session.rs`, no Lambdaria.
```

```notes
3 = "A mistura é comum e tem uma pegadinha."
```

## Carga.cs

```csharp
#:package Npgsql
using Npgsql;

await using var fonte = NpgsqlDataSource.Create(Environment.GetEnvironmentVariable("ConnectionStrings__Default")!);
await using var conexao = await fonte.OpenConnectionAsync();
await using (var criar = new NpgsqlCommand("create table medidas (n int)", conexao))
{
    await criar.ExecuteNonQueryAsync();
}

await using (var copia = await conexao.BeginBinaryImportAsync("copy medidas (n) from stdin (format binary)"))
{
    for (var n = 1; n <= 1000; n++)
    {
        await copia.StartRowAsync();
        await copia.WriteAsync(n);
    }

    await copia.CompleteAsync();
}

await using var contar = new NpgsqlCommand("select sum(n) from medidas", conexao);
Console.WriteLine(await contar.ExecuteScalarAsync());
```

```output
500500
```

```notes
11 = "Um fluxo de dados, não mil comandos."
```
