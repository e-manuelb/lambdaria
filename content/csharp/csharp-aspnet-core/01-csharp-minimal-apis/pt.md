+++
title = "APIs HTTP com minimal APIs"
npc = "Mestra Rosa Guichê"
hello = [
  "Um pedido bate, uma rota abre. Quem responde diz no status o que aconteceu.",
  "Não preciso de porta para testar meu guichê: o cliente entra pelos fundos.",
]
after = "Bom. Respostas tipadas, entrada conferida na porta e todo erro no mesmo formato."

[techniques.csharp-test-endpoints-in-process]
name = "Teste endpoints no próprio processo"
desc = "Suba o app no `TestServer` e chame com `GetTestClient`: rotas e binding reais, sem porta."

[techniques.csharp-typed-results]
name = "TypedResults"
desc = "Declare o que o handler pode responder, como em `Results<Ok<T>, NotFound>`, e deixe o compilador conferir."

[techniques.csharp-problem-details-for-errors]
name = "ProblemDetails nos erros"
desc = "Responda toda falha com o status certo e um corpo `ProblemDetails`, sem detalhes internos."

[techniques.csharp-validate-at-the-endpoint]
name = "Valide a entrada no endpoint"
desc = "Recuse entrada ruim antes de o handler trabalhar: anotações, filtros e limites de tamanho."
+++

# Rotas e handlers

- Uma rota liga um método HTTP e um caminho a código.
- Parâmetros de rota chegam como argumentos tipados.
- O `TestServer` chama o app sem porta.

## ideia.md

```md
# Rotas e handlers
- `#:sdk Microsoft.NET.Sdk.Web` na primeira linha traz o ASP.NET Core.
- `WebApplication.CreateBuilder` prepara o app e `Build` o cria.
- `MapGet` e `MapPost` ligam um caminho a uma lambda, o handler.
- No caminho, `{numero}` é um parâmetro de rota; `{numero:int}` só casa com um inteiro.
- Um parâmetro record do handler de um `MapPost` é lido do corpo JSON.
- `UseTestServer` roda o app na memória e `GetTestClient` o chama.
- Na sua máquina, um app de um arquivo supõe AOT nativo, que bloqueia o JSON dos seus tipos: acrescente `#:property PublishAot=false`. O jogo já faz isso.
- Veja a documentação do .NET, "Minimal APIs quick reference", "Route handlers in Minimal API apps" e "Integration tests in ASP.NET Core".
- Compare: as rotas Axum da Lambdaria em `crates/server/src/content/routes.rs`; na trilha Java, "Spring MVC por dentro".
```

```notes
4 = "Uma linha para cada par de método e caminho."
```

## Rotas.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using Microsoft.AspNetCore.TestHost;

var construtor = WebApplication.CreateBuilder(args);
construtor.Logging.ClearProviders();
construtor.WebHost.UseTestServer();
var app = construtor.Build();

app.MapGet("/mesas/{numero:int}", (int numero) => $"mesa {numero}");

await app.StartAsync();
var cliente = app.GetTestClient();
Console.WriteLine(await cliente.GetStringAsync("/mesas/7"));
var errada = await cliente.GetAsync("/mesas/janela");
Console.WriteLine((int)errada.StatusCode);
```

```output
mesa 7
404
```

```notes
10 = "O handler recebe o número já convertido."
15 = "Este caminho não casa com rota nenhuma."
```

## Chegadas.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using System.Net.Http.Json;
using Microsoft.AspNetCore.TestHost;

var construtor = WebApplication.CreateBuilder(args);
construtor.Logging.ClearProviders();
construtor.WebHost.UseTestServer();
var app = construtor.Build();

var fila = new List<string>();
app.MapPost("/chegadas", (Chegada chegada) =>
{
    fila.Add(chegada.Nome);
    return $"{chegada.Nome} é o número {fila.Count}";
});

await app.StartAsync();
var cliente = app.GetTestClient();
var resposta = await cliente.PostAsJsonAsync("/chegadas", new Chegada("Nia"));
Console.WriteLine(await resposta.Content.ReadAsStringAsync());

record Chegada(string Nome);
```

```output
Nia é o número 1
```

```notes
12 = "O argumento vem do corpo."
```

# Respostas tipadas

- O status diz o que aconteceu.
- `TypedResults` monta respostas com o status.
- Grupos de rotas dividem um prefixo.

## ideia.md

```md
# Respostas tipadas
- O cliente lê o status antes do corpo.
- `TypedResults.Ok` é 200, `Created` 201, `NoContent` 204, `BadRequest` 400, `NotFound` 404 e `TypedResults.Conflict` 409.
- `Results<Ok<Prato>, NotFound>` lista o que o handler pode responder; outro tipo não compila.
- `MapGroup` põe um prefixo antes de toda rota do grupo.
- Veja a documentação do .NET, "Create responses in Minimal API applications".
```

```notes
4 = "O tipo de retorno é o contrato."
```

## Pratos.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using Microsoft.AspNetCore.Http.HttpResults;
using Microsoft.AspNetCore.TestHost;

var construtor = WebApplication.CreateBuilder(args);
construtor.Logging.ClearProviders();
construtor.WebHost.UseTestServer();
var app = construtor.Build();

app.MapGet("/pratos/{id:int}", Results<Ok<Prato>, NotFound> (int id) =>
    id == 1 ? TypedResults.Ok(new Prato("sopa", 12)) : TypedResults.NotFound());

await app.StartAsync();
var cliente = app.GetTestClient();
foreach (var caminho in new[] { "/pratos/1", "/pratos/9" })
{
    var resposta = await cliente.GetAsync(caminho);
    var corpo = await resposta.Content.ReadAsStringAsync();
    Console.WriteLine($"{(int)resposta.StatusCode} {corpo}");
}

record Prato(string Nome, int MinutosDePreparo);
```

```output
200 {"nome":"sopa","minutosDePreparo":12}
404
```

```notes
11 = "Duas respostas, as duas declaradas."
18 = "O 404 aqui não tem corpo."
```

## Armarios.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using Microsoft.AspNetCore.TestHost;

var construtor = WebApplication.CreateBuilder(args);
construtor.Logging.ClearProviders();
construtor.WebHost.UseTestServer();
var app = construtor.Build();

var armarios = app.MapGroup("/armarios");
armarios.MapPost("/{numero:int}", (int numero) =>
    TypedResults.Created($"/armarios/{numero}"));
armarios.MapDelete("/{numero:int}", (int numero) => TypedResults.NoContent());

await app.StartAsync();
var cliente = app.GetTestClient();
var alugado = await cliente.PostAsync("/armarios/4", null);
Console.WriteLine($"{(int)alugado.StatusCode} {alugado.Headers.Location}");
var liberado = await cliente.DeleteAsync("/armarios/4");
Console.WriteLine((int)liberado.StatusCode);
```

```output
201 /armarios/4
204
```

```notes
10 = "As duas rotas começam com este prefixo."
12 = "201 com o endereço do que foi criado."
```

## armadilha-reserva.cs

{{quiz:c2-trap-1}}

## incidente-pets.log

{{quiz:c2-incident-1}}

# JSON, validação e erros

- O JSON usa os padrões web em camelCase.
- A validação roda antes do handler.
- Os erros têm o formato `ProblemDetails`.

## ideia.md

```md
# JSON, validação e erros
- As minimal APIs usam os padrões web do `System.Text.Json`: nomes em camelCase e leitura que ignora maiúsculas.
- Por padrão, um campo JSON sem propriedade correspondente é ignorado.
- `[JsonUnmappedMemberHandling(JsonUnmappedMemberHandling.Disallow)]` num tipo transforma isso em erro.
- `AddValidation` confere anotações como `[Required]`, `[Range]` e `[MaxLength]` e responde 400.
- `AddProblemDetails` com `UseExceptionHandler` faz de uma exceção não tratada um `ProblemDetails` 500.
- `TypedResults.Problem` faz o mesmo para os erros que você espera.
- Veja a documentação do .NET, "Handle errors in ASP.NET Core APIs".
```

```notes
5 = "Sem esta chamada, as anotações aqui são só enfeite."
```

## Reservas.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using System.ComponentModel.DataAnnotations;
using System.Net.Http.Json;
using Microsoft.AspNetCore.TestHost;

var construtor = WebApplication.CreateBuilder(args);
construtor.Logging.ClearProviders();
construtor.WebHost.UseTestServer();
construtor.Services.AddValidation();
var app = construtor.Build();

app.MapPost("/reservas", (Reserva reserva) => TypedResults.Ok(reserva));

await app.StartAsync();
var cliente = app.GetTestClient();

var boa = await cliente.PostAsJsonAsync("/reservas", new { LUGARES = 2, Nome = "Ivo" });
Console.WriteLine(await boa.Content.ReadAsStringAsync());

var ruim = await cliente.PostAsJsonAsync("/reservas", new { nome = "Ivo", lugares = 20 });
var problema = await ruim.Content.ReadFromJsonAsync<HttpValidationProblemDetails>();
Console.WriteLine($"{(int)ruim.StatusCode} {problema!.Errors["Lugares"][0]}");

public record Reserva([Required] string Nome, [Range(1, 8)] int Lugares);
```

```output
{"nome":"Ivo","lugares":2}
400 The field Lugares must be between 1 and 8.
```

```notes
10 = "Liga a validação."
18 = "Entram maiúsculas, sai camelCase."
23 = "Os erros vêm agrupados por propriedade."
```

## Previsao.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using System.Net.Http.Json;
using Microsoft.AspNetCore.Mvc;
using Microsoft.AspNetCore.TestHost;

var construtor = WebApplication.CreateBuilder(args);
construtor.Logging.ClearProviders();
construtor.WebHost.UseTestServer();
construtor.Services.AddProblemDetails();
var app = construtor.Build();
app.UseExceptionHandler();

app.MapGet("/mares", string () => throw new IOException("boia 3 fora do ar"));
app.MapGet("/barcos", () =>
    TypedResults.Problem(title: "Porto fechado", statusCode: 409));

await app.StartAsync();
var cliente = app.GetTestClient();
foreach (var caminho in new[] { "/mares", "/barcos" })
{
    var resposta = await cliente.GetAsync(caminho);
    var problema = await resposta.Content.ReadFromJsonAsync<ProblemDetails>();
    Console.WriteLine($"{problema!.Status} {problema.Title}");
    Console.WriteLine(resposta.Content.Headers.ContentType!.MediaType);
}
```

```output
500 Internal Server Error
application/problem+json
409 Porto fechado
application/problem+json
```

```notes
12 = "Pega o que escapa dos endpoints."
14 = "Esta mensagem não chega ao cliente."
```

## incidente-preferencias.log

{{quiz:c3-incident-1}}

# Filtros e limites

- Filtros envolvem um handler.
- Um filtro pode responder no lugar dele.
- Corpos precisam de limite de tamanho.

## ideia.md

```md
# Filtros e limites
- `AddEndpointFilter` roda código em volta de um handler; `proximo` segue até ele.
- O primeiro filtro adicionado é o mais externo, e os filtros de um grupo envolvem os das rotas dele.
- Um filtro que retorna sem chamar `proximo` responde sozinho.
- `ContentLength` é o tamanho que o cliente declarou; um pedido em blocos não declara.
- O Kestrel, o servidor embutido, se recusa a ler um corpo acima de 30.000.000 de bytes e responde 413.
- O `TestServer` não aplica esse limite do servidor.
- Ler um corpo inteiro para uma string põe tudo na memória.
```

```notes
5 = "Esse padrão protege até alguém desligar."
```

## Carimbos.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using Microsoft.AspNetCore.TestHost;

var construtor = WebApplication.CreateBuilder(args);
construtor.Logging.ClearProviders();
construtor.WebHost.UseTestServer();
var app = construtor.Build();

app.MapGet("/cartas/{peso:int}", (int peso) =>
    {
        Console.WriteLine("handler");
        return "postada";
    })
    .AddEndpointFilter(async (contexto, proximo) =>
    {
        Console.WriteLine("externo entra");
        var resultado = await proximo(contexto);
        Console.WriteLine("externo sai");
        return resultado;
    })
    .AddEndpointFilter(async (contexto, proximo) =>
        contexto.GetArgument<int>(0) > 100
            ? TypedResults.BadRequest("pesada demais")
            : await proximo(contexto));

await app.StartAsync();
var cliente = app.GetTestClient();
foreach (var caminho in new[] { "/cartas/20", "/cartas/500" })
{
    var resposta = await cliente.GetAsync(caminho);
    Console.WriteLine((int)resposta.StatusCode);
}
```

```output
externo entra
handler
externo sai
200
externo entra
externo sai
400
```

```notes
15 = "Adicionado primeiro: vê a chamada antes e depois."
23 = "Responde sozinho para uma carta pesada."
```

## Encomendas.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using Microsoft.AspNetCore.TestHost;

var construtor = WebApplication.CreateBuilder(args);
construtor.Logging.ClearProviders();
construtor.WebHost.UseTestServer();
var app = construtor.Build();

app.MapPost("/etiquetas", (HttpRequest pedido) => $"{pedido.ContentLength} bytes")
    .AddEndpointFilter(async (contexto, proximo) =>
        contexto.HttpContext.Request.ContentLength > 1_000
            ? TypedResults.StatusCode(StatusCodes.Status413PayloadTooLarge)
            : await proximo(contexto));

await app.StartAsync();
var cliente = app.GetTestClient();
foreach (var tamanho in new[] { 1_000, 1_001 })
{
    var corpo = new ByteArrayContent(new byte[tamanho]);
    var resposta = await cliente.PostAsync("/etiquetas", corpo);
    var texto = await resposta.Content.ReadAsStringAsync();
    Console.WriteLine($"{(int)resposta.StatusCode} {texto}");
}
```

```output
200 1000 bytes
413
```

```notes
12 = "Uma conferência cedo e barata; o limite do servidor cobre o resto."
```

## incidente-importacao.log

{{quiz:c4-incident-1}}

# Extra: controllers, OpenAPI e portas

- Controllers são o outro estilo.
- O OpenAPI descreve as rotas.
- `app.Run` escuta numa porta de verdade.

## ideia.md

```md
# Extra: controllers, OpenAPI e portas
- Controllers são classes com métodos de ação e atributos como `[ApiController]`.
- Minimal APIs pedem menos código; os dois estilos convivem no mesmo app.
- `AddOpenApi` e `MapOpenApi`, do pacote `Microsoft.AspNetCore.OpenApi`, publicam um documento das rotas.
- `app.Run` sobe o servidor e espera até o processo ser parado.
- O endereço decide quem consegue se conectar.
```

```notes
5 = "Os resultados tipados também alimentam o documento OpenAPI."
```

## Servidor.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
var construtor = WebApplication.CreateBuilder(args);
var app = construtor.Build();

app.MapGet("/saude", () => "ok");

app.Run("http://127.0.0.1:5050");
```

```notes
7 = "Esta linha não retorna enquanto o servidor roda."
```
