+++
title = "Injeção de dependência, configuração e middleware"
npc = "Mestre Bento Engate"
hello = [
  "Toda peça tem um tempo de vida. Ponha uma curta dentro de uma longa e ela nunca mais sai.",
  "A ordem importa: o vigia parado depois da porta não vigia nada.",
]
after = "Bom. Tempos de vida que combinam, opções conferidas na subida e cada middleware no lugar."

[techniques.csharp-no-scoped-in-singleton]
name = "Nada scoped dentro de singleton"
desc = "Um singleton que precisa de um serviço scoped abre um escopo por tarefa; valide os escopos."

[techniques.csharp-validate-options-on-start]
name = "Valide as opções na subida"
desc = "Ligue uma seção a uma classe, anote e chame `ValidateOnStart`: um valor ruim barra o deploy."

[techniques.csharp-order-the-middleware]
name = "Ordene os middleware"
desc = "Cada middleware só protege o que vem depois dele no pipeline."

[techniques.csharp-rate-limit-public-endpoints]
name = "Limite a taxa do que é público"
desc = "Dê um rate limit às rotas públicas, com um status que manda o cliente desacelerar."
+++

# Serviços e tempos de vida

- O contêiner monta seus objetos.
- O tempo de vida diz quanto cada um dura.
- Cada pedido tem o próprio escopo.

## ideia.md

```md
# Serviços e tempos de vida
- Registre um tipo em `construtor.Services`; peça-o num construtor ou num parâmetro do handler.
- Só tipos registrados podem ser injetados.
- `AddSingleton`: uma instância para o app inteiro.
- `AddScoped`: uma instância por escopo.
- `AddTransient`: uma instância nova cada vez que se pede uma.
- Cada pedido ganha o próprio escopo; `CreateScope` abre um à mão.
- Veja a documentação do .NET, "Dependency injection in ASP.NET Core" e "Service lifetimes".
```

```notes
4 = "O tempo de vida é escolhido no registro."
```

## TemposDeVida.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
var construtor = WebApplication.CreateBuilder(args);
construtor.Services.AddSingleton<Impressora>();
construtor.Services.AddScoped<Pasta>();
construtor.Services.AddTransient<Folha>();
var app = construtor.Build();

for (var visita = 1; visita <= 2; visita++)
{
    using var escopo = app.Services.CreateScope();
    var provedor = escopo.ServiceProvider;
    var impressora = provedor.GetRequiredService<Impressora>().Id;
    var primeira = provedor.GetRequiredService<Pasta>().Id;
    var segunda = provedor.GetRequiredService<Pasta>().Id;
    var folhaA = provedor.GetRequiredService<Folha>().Id;
    var folhaB = provedor.GetRequiredService<Folha>().Id;
    Console.WriteLine($"{impressora} | {primeira} {segunda} | {folhaA} {folhaB}");
}

class Numerado
{
    private static int _ultimo;
    public int Id { get; } = ++_ultimo;
}

class Impressora : Numerado;
class Pasta : Numerado;
class Folha : Numerado;
```

```output
1 | 2 2 | 3 4
1 | 5 5 | 6 7
```

```notes
12 = "Cada número mostra a ordem de criação."
14 = "Mesmo escopo, mesma instância."
```

## Portaria.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using Microsoft.AspNetCore.TestHost;

var construtor = WebApplication.CreateBuilder(args);
construtor.Logging.ClearProviders();
construtor.WebHost.UseTestServer();
construtor.Services.AddSingleton<Balcao>();
construtor.Services.AddScoped<Visita>();
var app = construtor.Build();

app.MapGet("/sino", (Balcao balcao, Visita visita) =>
    $"{visita.Numero} de {balcao.Total}");

await app.StartAsync();
var cliente = app.GetTestClient();
Console.WriteLine(await cliente.GetStringAsync("/sino"));
Console.WriteLine(await cliente.GetStringAsync("/sino"));

class Balcao
{
    public int Total { get; set; }
}

class Visita(Balcao balcao)
{
    public int Numero { get; } = ++balcao.Total;
}
```

```output
1 de 1
2 de 2
```

```notes
12 = "Os dois parâmetros vêm do contêiner."
25 = "Um parâmetro de construtor também é injetado."
```

## incidente-cotacoes.log

{{quiz:c1-incident-1}}

# A dependência cativa

- Um singleton pode prender um serviço scoped.
- A validação de escopos recusa isso.
- Um escopo por tarefa evita o problema.

## ideia.md

```md
# A dependência cativa
- Um singleton que recebe um serviço scoped fica com essa instância pela vida toda do app.
- `ValidateScopes` recusa isso; `ValidateOnBuild` confere todo registro no `Build`.
- O construtor liga os dois sozinho só no ambiente Development.
- Um singleton que precisa de um serviço scoped recebe `IServiceScopeFactory` e abre um escopo por tarefa.
- Um serviço hospedado (`AddHostedService`), que roda em segundo plano, é um singleton.
- `AddDbContext`, do EF Core, registra o contexto de banco como scoped.
```

```notes
4 = "Fora de Development, peça as conferências você mesmo."
```

## Estufa.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
var construtor = WebApplication.CreateBuilder(args);
construtor.Host.UseDefaultServiceProvider(opcoes =>
{
    opcoes.ValidateScopes = true;
    opcoes.ValidateOnBuild = true;
});
construtor.Services.AddScoped<DiarioDeRega>();
construtor.Services.AddSingleton<Aspersor>();

try
{
    construtor.Build();
}
catch (AggregateException problema)
{
    var causa = problema.InnerExceptions[0].InnerException!;
    Console.WriteLine(causa.Message);
}

class DiarioDeRega;
class Aspersor(DiarioDeRega diario)
{
    public DiarioDeRega Diario => diario;
}
```

```output
Cannot consume scoped service 'DiarioDeRega' from singleton 'Aspersor'.
```

```notes
3 = "As duas conferências ligadas, em qualquer ambiente."
9 = "O de vida longa pede o de vida curta."
```

## Plantao.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
var construtor = WebApplication.CreateBuilder(args);
construtor.Services.AddScoped<Caderno>();
construtor.Services.AddSingleton<Vigia>();
var app = construtor.Build();

var vigia = app.Services.GetRequiredService<Vigia>();
vigia.Rondar();
vigia.Rondar();

class Caderno : IDisposable
{
    private static int _abertos;
    public int Numero { get; } = ++_abertos;
    public void Dispose() => Console.WriteLine($"caderno {Numero} fechado");
}

class Vigia(IServiceScopeFactory escopos)
{
    public void Rondar()
    {
        using var escopo = escopos.CreateScope();
        var caderno = escopo.ServiceProvider.GetRequiredService<Caderno>();
        Console.WriteLine($"escrevendo no caderno {caderno.Numero}");
    }
}
```

```output
escrevendo no caderno 1
caderno 1 fechado
escrevendo no caderno 2
caderno 2 fechado
```

```notes
22 = "O escopo fecha o que abriu."
```

## armadilha-precos.cs

{{quiz:c2-trap-1}}

# Configuração e opções

- A configuração junta várias fontes.
- Opções ligam uma seção a uma classe.
- Valores ruins devem barrar a subida.

## ideia.md

```md
# Configuração e opções
- Fontes: `appsettings.json`, depois `appsettings.{Environment}.json`, variáveis de ambiente e argumentos de linha de comando; a última vence.
- No nome de uma variável, `__` faz o papel do `:` entre seções.
- `BindConfiguration` preenche as propriedades graváveis de uma classe com uma seção; `IOptions<T>` entrega o resultado.
- Uma chave que não casa com propriedade é ignorada, e a propriedade fica com o padrão.
- `ValidateDataAnnotations` confere as anotações; `ValidateOnStart` faz isso quando o app sobe, não no primeiro uso.
- Veja a documentação do .NET, "Options pattern in ASP.NET Core".
- Compare: a Lambdaria lê seus ajustes de variáveis de ambiente, em `crates/server/src/config.rs`.
```

```notes
3 = "A mesma chave pode vir de qualquer fonte."
```

## appsettings.json

```json
{
  "ConnectionStrings": {
    "Default": "Host=localhost;Database=loja"
  },
  "Pagamentos": {
    "TimeoutSegundos": 5
  }
}
```

```notes
5 = "Uma seção: as chaves dela ligam a uma classe."
```

## Ajustes.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
using Microsoft.Extensions.Options;

Environment.SetEnvironmentVariable("ConnectionStrings__Default", "Host=db");
Environment.SetEnvironmentVariable("Pagamentos__TimeoutSegundos", "20");

var construtor = WebApplication.CreateBuilder(args);
construtor.Services.AddOptions<OpcoesDePagamento>().BindConfiguration("Pagamentos");
var app = construtor.Build();

Console.WriteLine(app.Configuration.GetConnectionString("Default"));
var opcoes = app.Services.GetRequiredService<IOptions<OpcoesDePagamento>>();
Console.WriteLine(opcoes.Value.TimeoutSegundos);
Console.WriteLine(opcoes.Value.Tentativas);

class OpcoesDePagamento
{
    public int TimeoutSegundos { get; set; } = 100;
    public int Tentativas { get; set; } = 3;
}
```

```output
Host=db
20
3
```

```notes
4 = "Definida aqui só para o exemplo ter o que ler."
8 = "O nome da seção, sem as chaves."
```

## Entregador.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using System.ComponentModel.DataAnnotations;
using Microsoft.AspNetCore.TestHost;
using Microsoft.Extensions.Options;

var construtor = WebApplication.CreateBuilder(args);
construtor.Logging.ClearProviders();
construtor.WebHost.UseTestServer();
construtor.Services.AddOptions<OpcoesDoEntregador>()
    .BindConfiguration("Entregador")
    .ValidateDataAnnotations()
    .ValidateOnStart();
var app = construtor.Build();
Console.WriteLine("montada");

try
{
    await app.StartAsync();
}
catch (OptionsValidationException problema)
{
    Console.WriteLine(problema.Message);
}

class OpcoesDoEntregador
{
    [Required]
    public string? EnderecoBase { get; set; }
}
```

```output
montada
DataAnnotation validation failed for 'OpcoesDoEntregador' members: 'EnderecoBase' with the error: 'The EnderecoBase field is required.'.
```

```notes
13 = "A falha vem na subida."
19 = "Montar passou; subir não."
```

## incidente-gateway.log

{{quiz:c3-incident-1}}

# O pipeline do pedido

- Middleware roda na ordem do registro.
- Limites e timeouts também são middleware.
- O encerramento espera o que está em curso.

## ideia.md

```md
# O pipeline do pedido
- Cada middleware chama `proximo` para seguir, ou responde e para; a volta acontece na ordem inversa.
- `app.Run` com um handler é terminal: nada depois dele roda.
- `UseExceptionHandler` vai cedo, para pegar o que vem depois.
- O endpoint roda no fim, a não ser que você o posicione com `UseEndpoints`.
- Limites e timeouts por rota precisam rodar depois que o roteamento escolheu a rota.
- `AddFixedWindowLimiter` mantém um contador para todos; `AddPolicy` pode separar por cliente.
- Um pedido recusado recebe 503, a não ser que `RejectionStatusCode` diga outra coisa.
- Um timeout de pedido cancela `HttpContext.RequestAborted`; código que o ignora continua rodando.
- No encerramento, os pedidos em curso têm até 30 segundos por padrão.
- Veja a documentação do .NET, "ASP.NET Core middleware" e "Rate limiting middleware in ASP.NET Core".
- Compare: `crates/server/src/limit.rs` limita as mensagens do WebSocket.
```

```notes
3 = "A ordem destas linhas é a ordem do pipeline."
```

## Postos.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using Microsoft.AspNetCore.TestHost;

var construtor = WebApplication.CreateBuilder(args);
construtor.Logging.ClearProviders();
construtor.WebHost.UseTestServer();
var app = construtor.Build();

app.Use(async (contexto, proximo) =>
{
    Console.WriteLine("cronômetro entra");
    await proximo(contexto);
    Console.WriteLine($"cronômetro sai {contexto.Response.StatusCode}");
});
app.Use(async (contexto, proximo) =>
{
    if (contexto.Request.Headers.ContainsKey("X-Cracha"))
    {
        await proximo(contexto);
        return;
    }

    contexto.Response.StatusCode = StatusCodes.Status401Unauthorized;
});
app.MapGet("/cofre", () => Console.WriteLine("cofre aberto"));

await app.StartAsync();
var cliente = app.GetTestClient();
await cliente.GetAsync("/cofre");
cliente.DefaultRequestHeaders.Add("X-Cracha", "7");
await cliente.GetAsync("/cofre");
```

```output
cronômetro entra
cronômetro sai 401
cronômetro entra
cofre aberto
cronômetro sai 200
```

```notes
13 = "O que vem depois disso roda na volta."
24 = "Sem chamar o próximo: o pipeline para aqui."
```

## Catraca.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using Microsoft.AspNetCore.RateLimiting;
using Microsoft.AspNetCore.TestHost;

var construtor = WebApplication.CreateBuilder(args);
construtor.Logging.ClearProviders();
construtor.WebHost.UseTestServer();
construtor.Services.AddRequestTimeouts();
construtor.Services.AddRateLimiter(opcoes =>
{
    opcoes.RejectionStatusCode = StatusCodes.Status429TooManyRequests;
    opcoes.AddFixedWindowLimiter("publico", janela =>
    {
        janela.PermitLimit = 2;
        janela.Window = TimeSpan.FromMinutes(5);
    });
});
var app = construtor.Build();
app.UseRateLimiter();
app.UseRequestTimeouts();

app.MapGet("/ingresso", () => "ingresso").RequireRateLimiting("publico");
app.MapGet("/arquivo", async (CancellationToken sinal) =>
{
    await Task.Delay(TimeSpan.FromSeconds(30), sinal);
    return "achado";
}).WithRequestTimeout(TimeSpan.FromMilliseconds(100));

await app.StartAsync();
var cliente = app.GetTestClient();
foreach (var caminho in new[] { "/ingresso", "/ingresso", "/ingresso", "/arquivo" })
{
    var resposta = await cliente.GetAsync(caminho);
    Console.WriteLine($"{caminho} {(int)resposta.StatusCode}");
}
```

```output
/ingresso 200
/ingresso 200
/ingresso 429
/arquivo 504
```

```notes
12 = "O status de um pedido recusado."
28 = "Bem menor que o trabalho, de propósito."
```

## Fechamento.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using Microsoft.AspNetCore.TestHost;

var construtor = WebApplication.CreateBuilder(args);
construtor.Logging.ClearProviders();
construtor.WebHost.UseTestServer();
var app = construtor.Build();

var ciclo = app.Lifetime;
ciclo.ApplicationStarted.Register(() => Console.WriteLine("aberta"));
ciclo.ApplicationStopping.Register(() => Console.WriteLine("fechando"));
ciclo.ApplicationStopped.Register(() => Console.WriteLine("fechada"));

await app.StartAsync();
Console.WriteLine("atendendo");
await app.StopAsync();
```

```output
aberta
atendendo
fechando
fechada
```

```notes
12 = "Avisado quando o encerramento começa."
```

## Kestrel.cs

```csharp
construtor.WebHost.ConfigureKestrel(opcoes =>
{
    opcoes.Limits.MaxConcurrentConnections = 500;
    opcoes.Limits.MaxRequestBodySize = 1_000_000;
});
```

```notes
1 = "Limites do servidor, definidos antes do `Build`."
```

## incidente-admin.log

{{quiz:c4-incident-1}}

## incidente-cardapio.log

{{quiz:c4-incident-2}}

# Extra: serviços com chave e dependências escondidas

- Uma chave diferencia implementações.
- Um service locator esconde necessidades.
- Prefira parâmetros de construtor.

## ideia.md

```md
# Extra: serviços com chave e dependências escondidas
- `AddKeyedSingleton`, e as formas scoped e transient, registram uma implementação por chave.
- `[FromKeyedServices("chave")]` num parâmetro escolhe uma.
- Sem chaves, pedir uma instância entrega o último registro.
- Service locator é a classe que recebe `IServiceProvider` e pede a ele o que quiser.
- O construtor dela já não diz do que precisa, então a validação não enxerga.
- Deixe o provider para fábricas e escopos.
```

```notes
4 = "A chave vai junto do registro."
```

## Mensageiros.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
var construtor = WebApplication.CreateBuilder(args);
construtor.Services.AddKeyedSingleton<IMensageiro, Pombo>("lento");
construtor.Services.AddKeyedSingleton<IMensageiro, Falcao>("urgente");
construtor.Services.AddSingleton<Torre>();
var app = construtor.Build();

app.Services.GetRequiredService<Torre>().Alertar();

interface IMensageiro
{
    string Levar(string recado);
}

class Pombo : IMensageiro
{
    public string Levar(string recado) => $"pombo: {recado}";
}

class Falcao : IMensageiro
{
    public string Levar(string recado) => $"falcão: {recado}";
}

class Torre([FromKeyedServices("urgente")] IMensageiro mensageiro)
{
    public void Alertar() => Console.WriteLine(mensageiro.Levar("fogo"));
}
```

```output
falcão: fogo
```

```notes
25 = "O construtor diz qual quer."
```
