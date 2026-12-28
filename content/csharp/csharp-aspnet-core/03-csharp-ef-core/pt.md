+++
title = "EF Core com PostgreSQL"
npc = "Mestra Iara Cartório"
hello = [
  "Você escreve em C#, o banco responde em SQL. Quem não olha a tradução paga a conta depois.",
  "Uma consulta dentro de um laço parece inocente. Cem delas, nem tanto.",
]
after = "Bom. Leituras sem rastreio, relações carregadas de uma vez e conflitos que aparecem em vez de sumir."

[techniques.csharp-no-tracking-for-reads]
name = "`AsNoTracking` em leituras"
desc = "O que só vai ser lido não precisa ser rastreado pelo contexto."

[techniques.csharp-include-or-project]
name = "Projete ou use `Include`"
desc = "Traga o relacionado na própria consulta, nunca com uma consulta por item de um laço."

[techniques.csharp-concurrency-token]
name = "Detecte a escrita perdida"
desc = "Um token de concorrência, como o `xmin`, faz a gravação falhar se a linha mudou."

[techniques.csharp-one-context-per-unit-of-work]
name = "Um contexto por unidade de trabalho"
desc = "Um `DbContext` é curto, de um só fluxo: nunca compartilhado entre tarefas."
+++

# O contexto e as tabelas

- Um `DbContext` é a porta para o banco.
- Classes viram tabelas, propriedades viram colunas.
- Nada é gravado antes do `SaveChanges`.

## ideia.md

```md
# O contexto e as tabelas
- O EF Core é um ORM; o pacote `Npgsql.EntityFrameworkCore.PostgreSQL` o liga ao PostgreSQL com `UseNpgsql`.
- Um `DbSet<T>` é uma tabela; uma propriedade `Id` vira a chave primária.
- A string de conexão vem da configuração: `GetConnectionString("Default")` lê `ConnectionStrings:Default`.
- `Add` só anota no contexto; `SaveChangesAsync` manda o SQL.
- `EnsureCreatedAsync` cria as tabelas num banco que ainda não tem nenhuma: serve para exemplos e testes, não atualiza um esquema.
- Em um projeto de verdade, o esquema evolui com migrações, arquivos C# que entram no controle de versão.
- Na sua máquina, um app de um arquivo supõe AOT nativo, que o EF Core não suporta: acrescente `#:property PublishAot=false`. O jogo já faz isso.
- Referência: documentação do .NET, "Entity Framework Core overview"; e a do provedor Npgsql para EF Core.
- Compare: `crates/server/src/db.rs` e `crates/server/migrations/` do Lambdaria; na trilha Java, "Spring Data JPA a fundo".
```

```notes
3 = "O `Id` é a convenção para a chave."
```

## Viveiro.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Npgsql.EntityFrameworkCore.PostgreSQL
using Microsoft.EntityFrameworkCore;

var construtor = WebApplication.CreateBuilder(args);
construtor.Logging.ClearProviders();
var conexao = construtor.Configuration.GetConnectionString("Default");
construtor.Services.AddDbContext<Viveiro>(opcoes => opcoes.UseNpgsql(conexao));
var app = construtor.Build();

using var escopo = app.Services.CreateScope();
var banco = escopo.ServiceProvider.GetRequiredService<Viveiro>();
await banco.Database.EnsureCreatedAsync();

banco.Mudas.Add(new Muda { Especie = "ipê", Altura = 30 });
banco.Mudas.Add(new Muda { Especie = "cedro", Altura = 55 });
var gravadas = await banco.SaveChangesAsync();
Console.WriteLine($"gravadas: {gravadas}");
foreach (var muda in await banco.Mudas.OrderBy(m => m.Altura).ToListAsync())
{
    Console.WriteLine($"{muda.Id} {muda.Especie} {muda.Altura}");
}

class Muda
{
    public int Id { get; set; }
    public string Especie { get; set; } = "";
    public int Altura { get; set; }
}

class Viveiro(DbContextOptions<Viveiro> opcoes) : DbContext(opcoes)
{
    public DbSet<Muda> Mudas => Set<Muda>();
}
```

```output
gravadas: 2
1 ipê 30
2 cedro 55
```

```notes
8 = "O contexto é registrado como scoped."
13 = "Cria as tabelas do banco vazio do exemplo."
```

## migracoes.sh

```bash
dotnet tool install --global dotnet-ef
dotnet ef migrations add Inicial
dotnet ef database update
```

```notes
2 = "Roda num projeto com `.csproj`; gera os arquivos da migração."
```

# Consultas traduzidas em SQL

- LINQ sobre um `DbSet` vira SQL.
- Nem todo C# tem tradução.
- Rastrear custa; leitura não precisa.

## ideia.md

```md
# Consultas traduzidas em SQL
- A consulta só vai ao banco quando é enumerada: `ToListAsync`, `CountAsync`, `FirstAsync`.
- `ToQueryString` mostra o SQL que seria enviado.
- Um método seu dentro do `Where` não tem SQL: o EF Core lança `InvalidOperationException` em vez de filtrar na memória.
- Depois de `AsEnumerable` ou `ToListAsync`, o resto roda no seu processo.
- O contexto rastreia cada entidade que devolve, para saber o que gravar depois.
- `AsNoTracking` desliga o rastreio: menos memória e menos trabalho em leituras.
- Uma projeção para valores soltos, com `Select`, não rastreia nada.
- Referência: documentação do .NET, "Efficient querying" e "Tracking vs. no-tracking queries".
```

```notes
4 = "Melhor um erro do que carregar a tabela inteira sem avisar."
```

## Traducao.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Npgsql.EntityFrameworkCore.PostgreSQL
using Microsoft.EntityFrameworkCore;

var opcoes = new DbContextOptionsBuilder<Viveiro>()
    .UseNpgsql(Environment.GetEnvironmentVariable("ConnectionStrings__Default"))
    .Options;
using var banco = new Viveiro(opcoes);
await banco.Database.EnsureCreatedAsync();

var minimo = 40;
var consulta = banco.Mudas
    .Where(m => m.Altura >= minimo)
    .OrderBy(m => m.Especie)
    .Select(m => m.Especie);
Console.WriteLine(consulta.ToQueryString());

try
{
    await banco.Mudas.Where(m => Regras.Rara(m.Especie)).ToListAsync();
}
catch (InvalidOperationException)
{
    Console.WriteLine("não traduz");
}

static class Regras
{
    public static bool Rara(string especie) => especie.Length < 4;
}

class Muda
{
    public int Id { get; set; }
    public string Especie { get; set; } = "";
    public int Altura { get; set; }
}

class Viveiro(DbContextOptions<Viveiro> opcoes) : DbContext(opcoes)
{
    public DbSet<Muda> Mudas => Set<Muda>();
}
```

```output
-- @minimo='40'
SELECT m."Especie"
FROM "Mudas" AS m
WHERE m."Altura" >= @minimo
ORDER BY m."Especie"
não traduz
```

```notes
16 = "Mostra o SQL sem executar a consulta."
20 = "`Rara` é código C#: o banco não a conhece."
```

## Rastreio.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Npgsql.EntityFrameworkCore.PostgreSQL
using Microsoft.EntityFrameworkCore;

var opcoes = new DbContextOptionsBuilder<Viveiro>()
    .UseNpgsql(Environment.GetEnvironmentVariable("ConnectionStrings__Default"))
    .Options;
using (var preparo = new Viveiro(opcoes))
{
    await preparo.Database.EnsureCreatedAsync();
    preparo.Mudas.AddRange(new Muda { Especie = "ipê" }, new Muda { Especie = "cedro" });
    await preparo.SaveChangesAsync();
}

using var banco = new Viveiro(opcoes);
await banco.Mudas.AsNoTracking().ToListAsync();
Console.WriteLine(banco.ChangeTracker.Entries().Count());

var mudas = await banco.Mudas.ToListAsync();
Console.WriteLine(banco.ChangeTracker.Entries().Count());

mudas[0].Altura = 90;
Console.WriteLine(await banco.SaveChangesAsync());

class Muda
{
    public int Id { get; set; }
    public string Especie { get; set; } = "";
    public int Altura { get; set; }
}

class Viveiro(DbContextOptions<Viveiro> opcoes) : DbContext(opcoes)
{
    public DbSet<Muda> Mudas => Set<Muda>();
}
```

```output
0
2
1
```

```notes
16 = "Lidas sem rastreio."
22 = "A mudança é detectada porque a muda é rastreada."
```

## incidente-exportacao.log

{{quiz:c2-incident-1}}

# Relações e o N+1

- Uma consulta por item explode o total.
- `Include` traz a relação junto.
- Projeção traz só o que a tela mostra.

## ideia.md

```md
# Relações e o N+1
- N+1 é uma consulta para a lista e mais uma para cada item dela.
- Com dez linhas ninguém nota; com mil, a página demora segundos.
- `Include` carrega a relação na mesma ida ao banco.
- `Select` monta o resultado com o que a tela usa, inclusive contagens, e o banco faz a conta.
- Existe o carregamento preguiçoso, por proxies, que precisa ser ligado; dentro de um laço, ele produz o N+1 sem nenhuma linha que pareça uma consulta.
- Um `DbCommandInterceptor` enxerga cada comando: bom para contar em testes.
- Referência: documentação do .NET, "Loading related data" e "Interceptors".
```

```notes
6 = "A consulta fica escondida atrás de uma propriedade."
```

## Canteiros.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Npgsql.EntityFrameworkCore.PostgreSQL
using Microsoft.EntityFrameworkCore;
using Microsoft.EntityFrameworkCore.Diagnostics;
using System.Data.Common;

var contador = new Contador();
var opcoes = new DbContextOptionsBuilder<Viveiro>()
    .UseNpgsql(Environment.GetEnvironmentVariable("ConnectionStrings__Default"))
    .AddInterceptors(contador)
    .Options;
using (var preparo = new Viveiro(opcoes))
{
    await preparo.Database.EnsureCreatedAsync();
    foreach (var nome in new[] { "norte", "sul", "leste" })
    {
        preparo.Canteiros.Add(new Canteiro { Nome = nome, Mudas = { new Muda(), new Muda() } });
    }

    await preparo.SaveChangesAsync();
}

using var banco = new Viveiro(opcoes);
contador.Total = 0;
foreach (var canteiro in await banco.Canteiros.ToListAsync())
{
    await banco.Mudas.Where(m => m.CanteiroId == canteiro.Id).ToListAsync();
}
Console.WriteLine($"laço: {contador.Total}");

banco.ChangeTracker.Clear();
contador.Total = 0;
await banco.Canteiros.Include(c => c.Mudas).ToListAsync();
Console.WriteLine($"Include: {contador.Total}");

contador.Total = 0;
var resumo = await banco.Canteiros
    .OrderBy(c => c.Nome)
    .Select(c => new { c.Nome, Total = c.Mudas.Count })
    .ToListAsync();
Console.WriteLine($"projeção: {contador.Total}");
Console.WriteLine(string.Join(" ", resumo.Select(r => $"{r.Nome}={r.Total}")));

class Contador : DbCommandInterceptor
{
    public int Total { get; set; }

    public override ValueTask<InterceptionResult<DbDataReader>> ReaderExecutingAsync(
        DbCommand comando, CommandEventData dados, InterceptionResult<DbDataReader> resultado,
        CancellationToken sinal = default)
    {
        Total++;
        return ValueTask.FromResult(resultado);
    }
}

class Canteiro
{
    public int Id { get; set; }
    public string Nome { get; set; } = "";
    public List<Muda> Mudas { get; } = [];
}

class Muda
{
    public int Id { get; set; }
    public int CanteiroId { get; set; }
}

class Viveiro(DbContextOptions<Viveiro> opcoes) : DbContext(opcoes)
{
    public DbSet<Canteiro> Canteiros => Set<Canteiro>();
    public DbSet<Muda> Mudas => Set<Muda>();
}
```

```output
laço: 4
Include: 1
projeção: 1
leste=2 norte=2 sul=2
```

```notes
27 = "Uma ida ao banco por canteiro."
31 = "Limpa o que já estava carregado."
48 = "Chamado antes de cada consulta assíncrona."
```

## armadilha-relatorio.cs

{{quiz:c3-trap-1}}

## incidente-faturas.log

{{quiz:c3-incident-1}}

# Gravar, transações e conflitos

- `SaveChanges` é tudo ou nada.
- Uma transação explícita une vários passos.
- O `xmin` denuncia quem gravou no meio.

## ideia.md

```md
# Gravar, transações e conflitos
- Cada `SaveChangesAsync` roda numa transação: se um comando falha, nenhum fica.
- `BeginTransactionAsync` abre uma transação que vale para várias gravações, até `CommitAsync` ou `RollbackAsync`.
- Sem proteção, quem grava por último vence e a mudança do outro some.
- Concorrência otimista não tranca nada: confere na gravação se a linha é a mesma que foi lida.
- No PostgreSQL, `xmin` é uma coluna de sistema que muda a cada atualização; uma propriedade `uint` com `IsRowVersion` a usa como token.
- A comparação usa a versão que o contexto guardou ao ler.
- Quando a linha mudou, sai `DbUpdateConcurrencyException`: releia e decida.
- Referência: documentação do .NET, "Handling concurrency conflicts".
```

```notes
5 = "Nada para trancar: só comparar."
```

## Atomico.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Npgsql.EntityFrameworkCore.PostgreSQL
using Microsoft.EntityFrameworkCore;

var opcoes = new DbContextOptionsBuilder<Viveiro>()
    .UseNpgsql(Environment.GetEnvironmentVariable("ConnectionStrings__Default"))
    .Options;
using (var preparo = new Viveiro(opcoes))
{
    await preparo.Database.EnsureCreatedAsync();
}

using (var lote = new Viveiro(opcoes))
{
    lote.Etiquetas.Add(new Etiqueta { Codigo = "A1" });
    lote.Etiquetas.Add(new Etiqueta { Codigo = "A1" });
    try
    {
        await lote.SaveChangesAsync();
    }
    catch (DbUpdateException)
    {
        Console.WriteLine("repetida");
    }
}

using var banco = new Viveiro(opcoes);
Console.WriteLine(await banco.Etiquetas.CountAsync());

await using (var transacao = await banco.Database.BeginTransactionAsync())
{
    banco.Etiquetas.Add(new Etiqueta { Codigo = "B1" });
    await banco.SaveChangesAsync();
    Console.WriteLine(await banco.Etiquetas.CountAsync());
    await transacao.RollbackAsync();
}
Console.WriteLine(await banco.Etiquetas.CountAsync());

class Etiqueta
{
    public int Id { get; set; }
    public string Codigo { get; set; } = "";
}

class Viveiro(DbContextOptions<Viveiro> opcoes) : DbContext(opcoes)
{
    public DbSet<Etiqueta> Etiquetas => Set<Etiqueta>();

    protected override void OnModelCreating(ModelBuilder modelo) =>
        modelo.Entity<Etiqueta>().HasIndex(e => e.Codigo).IsUnique();
}
```

```output
repetida
0
1
0
```

```notes
30 = "Daqui em diante, tudo pode ser desfeito."
50 = "O índice único recusa o código repetido."
```

## Conflito.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Npgsql.EntityFrameworkCore.PostgreSQL
using Microsoft.EntityFrameworkCore;

var opcoes = new DbContextOptionsBuilder<Viveiro>()
    .UseNpgsql(Environment.GetEnvironmentVariable("ConnectionStrings__Default"))
    .Options;
using (var preparo = new Viveiro(opcoes))
{
    await preparo.Database.EnsureCreatedAsync();
    preparo.Vasos.Add(new Vaso { Litros = 5 });
    await preparo.SaveChangesAsync();
}

using var primeiro = new Viveiro(opcoes);
using var segundo = new Viveiro(opcoes);
var a = await primeiro.Vasos.SingleAsync();
var b = await segundo.Vasos.SingleAsync();

a.Litros = 8;
await primeiro.SaveChangesAsync();
b.Litros = 3;
try
{
    await segundo.SaveChangesAsync();
}
catch (DbUpdateConcurrencyException)
{
    Console.WriteLine("conflito");
}

using var leitura = new Viveiro(opcoes);
Console.WriteLine((await leitura.Vasos.SingleAsync()).Litros);

class Vaso
{
    public int Id { get; set; }
    public int Litros { get; set; }
    public uint Versao { get; set; }
}

class Viveiro(DbContextOptions<Viveiro> opcoes) : DbContext(opcoes)
{
    public DbSet<Vaso> Vasos => Set<Vaso>();

    protected override void OnModelCreating(ModelBuilder modelo) =>
        modelo.Entity<Vaso>().Property(v => v.Versao).IsRowVersion();
}
```

```output
conflito
8
```

```notes
18 = "Os dois leem a mesma versão."
47 = "O `xmin` vira o token de concorrência."
```

## incidente-precos.log

{{quiz:c4-incident-1}}

# Extra: um contexto por vez

- Um contexto atende uma operação de cada vez.
- Por pedido, o registro scoped já resolve.
- Trabalho paralelo pede contextos separados.

## ideia.md

```md
# Extra: um contexto por vez
- Um `DbContext` não é seguro entre threads; uma segunda operação antes de a primeira terminar lança `InvalidOperationException`.
- Em uma API, o contexto scoped dá um por pedido.
- Para rodar em paralelo, `AddDbContextFactory` entrega um contexto novo a cada `CreateDbContextAsync`.
- Um contexto de vida longa acumula entidades e devolve as que já leu.
- Consultas compiladas, com `EF.CompileAsyncQuery`, guardam a tradução de uma consulta muito repetida.
- `AsSplitQuery` busca cada coleção incluída numa consulta própria, sem multiplicar linhas num único resultado.
```

```notes
2 = "A regra vale mesmo sem threads: basta não esperar."
```

## Ocupado.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Npgsql.EntityFrameworkCore.PostgreSQL
using Microsoft.EntityFrameworkCore;

var opcoes = new DbContextOptionsBuilder<Viveiro>()
    .UseNpgsql(Environment.GetEnvironmentVariable("ConnectionStrings__Default"))
    .Options;
using var banco = new Viveiro(opcoes);
await banco.Database.EnsureCreatedAsync();

var lenta = banco.Database.ExecuteSqlRawAsync("select pg_sleep(1)");
try
{
    await banco.Mudas.CountAsync();
}
catch (InvalidOperationException)
{
    Console.WriteLine("contexto ocupado");
}
await lenta;
Console.WriteLine(await banco.Mudas.CountAsync());

class Muda
{
    public int Id { get; set; }
}

class Viveiro(DbContextOptions<Viveiro> opcoes) : DbContext(opcoes)
{
    public DbSet<Muda> Mudas => Set<Muda>();
}
```

```output
contexto ocupado
0
```

```notes
11 = "Começa e não é esperada."
```
