+++
title = "HTTP APIs with minimal APIs"
npc = "Master Rosa Wicket"
hello = [
  "A request knocks, a route opens. Whoever answers says in the status what happened.",
  "I do not need a port to test my counter: the client comes in through the back.",
]
after = "Good. Typed answers, input checked at the door and every error in the same shape."

[techniques.csharp-test-endpoints-in-process]
name = "Test endpoints in-process"
desc = "Run the app on `TestServer` and call it with `GetTestClient`: real routing and binding, no port."

[techniques.csharp-typed-results]
name = "TypedResults"
desc = "Declare what a handler may answer, as in `Results<Ok<T>, NotFound>`, and let the compiler check it."

[techniques.csharp-problem-details-for-errors]
name = "ProblemDetails for errors"
desc = "Answer every failure with the right status and a `ProblemDetails` body, without internal details."

[techniques.csharp-validate-at-the-endpoint]
name = "Validate input at the endpoint"
desc = "Refuse bad input before the handler works: annotations, filters and size limits."
+++

# Routes and handlers

- A route ties an HTTP method and a path to code.
- Route parameters arrive as typed arguments.
- `TestServer` calls the app without a port.

## ideia.md

```md
# Routes and handlers
- `#:sdk Microsoft.NET.Sdk.Web` on the first line brings ASP.NET Core in.
- `WebApplication.CreateBuilder` prepares the app and `Build` creates it.
- `MapGet` and `MapPost` tie a path to a lambda, the handler.
- In the path, `{number}` is a route parameter; `{number:int}` only matches an integer.
- A record parameter of a `MapPost` handler is read from the JSON body.
- `UseTestServer` runs the app in memory and `GetTestClient` calls it.
- On your machine, a single-file app assumes native AOT, which blocks JSON for your types: add `#:property PublishAot=false`. The game already does.
- See the .NET docs, "Minimal APIs quick reference", "Route handlers in Minimal API apps" and "Integration tests in ASP.NET Core".
- Compare: Lambdaria's Axum routes in `crates/server/src/content/routes.rs`; in the Java track, "Spring MVC inside".
```

```notes
4 = "One line for each pair of method and path."
```

## Routes.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using Microsoft.AspNetCore.TestHost;

var builder = WebApplication.CreateBuilder(args);
builder.Logging.ClearProviders();
builder.WebHost.UseTestServer();
var app = builder.Build();

app.MapGet("/tables/{number:int}", (int number) => $"table {number}");

await app.StartAsync();
var client = app.GetTestClient();
Console.WriteLine(await client.GetStringAsync("/tables/7"));
var wrong = await client.GetAsync("/tables/window");
Console.WriteLine((int)wrong.StatusCode);
```

```output
table 7
404
```

```notes
10 = "The handler receives the number already converted."
15 = "This path matches no route."
```

## Arrivals.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using System.Net.Http.Json;
using Microsoft.AspNetCore.TestHost;

var builder = WebApplication.CreateBuilder(args);
builder.Logging.ClearProviders();
builder.WebHost.UseTestServer();
var app = builder.Build();

var queue = new List<string>();
app.MapPost("/arrivals", (Arrival arrival) =>
{
    queue.Add(arrival.Name);
    return $"{arrival.Name} is number {queue.Count}";
});

await app.StartAsync();
var client = app.GetTestClient();
var answer = await client.PostAsJsonAsync("/arrivals", new Arrival("Nia"));
Console.WriteLine(await answer.Content.ReadAsStringAsync());

record Arrival(string Name);
```

```output
Nia is number 1
```

```notes
12 = "The argument comes from the body."
```

# Typed responses

- The status says what happened.
- `TypedResults` builds answers with their status.
- Route groups share a prefix.

## ideia.md

```md
# Typed responses
- A client reads the status before the body.
- `TypedResults.Ok` is 200, `Created` 201, `NoContent` 204, `BadRequest` 400, `NotFound` 404 and `TypedResults.Conflict` 409.
- `Results<Ok<Dish>, NotFound>` lists what the handler may answer; another kind does not compile.
- `MapGroup` puts one prefix before every route of the group.
- See the .NET docs, "Create responses in Minimal API applications".
```

```notes
4 = "The return type is the contract."
```

## Dishes.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using Microsoft.AspNetCore.Http.HttpResults;
using Microsoft.AspNetCore.TestHost;

var builder = WebApplication.CreateBuilder(args);
builder.Logging.ClearProviders();
builder.WebHost.UseTestServer();
var app = builder.Build();

app.MapGet("/dishes/{id:int}", Results<Ok<Dish>, NotFound> (int id) =>
    id == 1 ? TypedResults.Ok(new Dish("soup", 12)) : TypedResults.NotFound());

await app.StartAsync();
var client = app.GetTestClient();
foreach (var path in new[] { "/dishes/1", "/dishes/9" })
{
    var answer = await client.GetAsync(path);
    var body = await answer.Content.ReadAsStringAsync();
    Console.WriteLine($"{(int)answer.StatusCode} {body}");
}

record Dish(string Name, int PrepMinutes);
```

```output
200 {"name":"soup","prepMinutes":12}
404
```

```notes
11 = "Two answers, both declared."
18 = "The 404 has no body here."
```

## Lockers.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using Microsoft.AspNetCore.TestHost;

var builder = WebApplication.CreateBuilder(args);
builder.Logging.ClearProviders();
builder.WebHost.UseTestServer();
var app = builder.Build();

var lockers = app.MapGroup("/lockers");
lockers.MapPost("/{number:int}", (int number) =>
    TypedResults.Created($"/lockers/{number}"));
lockers.MapDelete("/{number:int}", (int number) => TypedResults.NoContent());

await app.StartAsync();
var client = app.GetTestClient();
var rented = await client.PostAsync("/lockers/4", null);
Console.WriteLine($"{(int)rented.StatusCode} {rented.Headers.Location}");
var freed = await client.DeleteAsync("/lockers/4");
Console.WriteLine((int)freed.StatusCode);
```

```output
201 /lockers/4
204
```

```notes
10 = "Both routes start with this prefix."
12 = "201 with the address of what was made."
```

## trap-bookings.cs

{{quiz:c2-trap-1}}

## incident-pets.log

{{quiz:c2-incident-1}}

# JSON, validation and errors

- JSON uses camelCase web defaults.
- Validation runs before the handler.
- Errors share the `ProblemDetails` shape.

## ideia.md

```md
# JSON, validation and errors
- Minimal APIs use `System.Text.Json` web defaults: camelCase names, and reading ignores letter case.
- By default a JSON field with no matching property is ignored.
- `[JsonUnmappedMemberHandling(JsonUnmappedMemberHandling.Disallow)]` on a type turns that into an error.
- `AddValidation` checks annotations such as `[Required]`, `[Range]` and `[MaxLength]` and answers 400.
- `AddProblemDetails` with `UseExceptionHandler` turns an unhandled exception into a 500 `ProblemDetails`.
- `TypedResults.Problem` does the same for errors you expect.
- See the .NET docs, "Handle errors in ASP.NET Core APIs".
```

```notes
5 = "Without this call the annotations are only decoration here."
```

## Bookings.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using System.ComponentModel.DataAnnotations;
using System.Net.Http.Json;
using Microsoft.AspNetCore.TestHost;

var builder = WebApplication.CreateBuilder(args);
builder.Logging.ClearProviders();
builder.WebHost.UseTestServer();
builder.Services.AddValidation();
var app = builder.Build();

app.MapPost("/bookings", (Booking booking) => TypedResults.Ok(booking));

await app.StartAsync();
var client = app.GetTestClient();

var fine = await client.PostAsJsonAsync("/bookings", new { SEATS = 2, Guest = "Ivo" });
Console.WriteLine(await fine.Content.ReadAsStringAsync());

var bad = await client.PostAsJsonAsync("/bookings", new { guest = "Ivo", seats = 20 });
var problem = await bad.Content.ReadFromJsonAsync<HttpValidationProblemDetails>();
Console.WriteLine($"{(int)bad.StatusCode} {problem!.Errors["Seats"][0]}");

public record Booking([Required] string Guest, [Range(1, 8)] int Seats);
```

```output
{"guest":"Ivo","seats":2}
400 The field Seats must be between 1 and 8.
```

```notes
10 = "Turns validation on."
18 = "Upper case in, camelCase out."
23 = "The errors are grouped by property."
```

## Forecast.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using System.Net.Http.Json;
using Microsoft.AspNetCore.Mvc;
using Microsoft.AspNetCore.TestHost;

var builder = WebApplication.CreateBuilder(args);
builder.Logging.ClearProviders();
builder.WebHost.UseTestServer();
builder.Services.AddProblemDetails();
var app = builder.Build();
app.UseExceptionHandler();

app.MapGet("/tides", string () => throw new IOException("buoy 3 offline"));
app.MapGet("/boats", () =>
    TypedResults.Problem(title: "Harbor closed", statusCode: 409));

await app.StartAsync();
var client = app.GetTestClient();
foreach (var path in new[] { "/tides", "/boats" })
{
    var answer = await client.GetAsync(path);
    var problem = await answer.Content.ReadFromJsonAsync<ProblemDetails>();
    Console.WriteLine($"{problem!.Status} {problem.Title}");
    Console.WriteLine(answer.Content.Headers.ContentType!.MediaType);
}
```

```output
500 Internal Server Error
application/problem+json
409 Harbor closed
application/problem+json
```

```notes
12 = "Catches what escapes from the endpoints."
14 = "This message does not reach the client."
```

## incident-preferences.log

{{quiz:c3-incident-1}}

# Filters and limits

- Filters wrap a handler.
- A filter may answer in its place.
- Bodies need a size limit.

## ideia.md

```md
# Filters and limits
- `AddEndpointFilter` runs code around a handler; `next` goes on to it.
- The first filter added is the outermost, and a group's filters wrap those of its routes.
- A filter that returns without calling `next` answers by itself.
- `ContentLength` is the size the client declared; a chunked request declares none.
- Kestrel, the built-in server, refuses to read a body over 30,000,000 bytes and answers 413.
- `TestServer` does not apply that server limit.
- Reading a whole body into a string holds all of it in memory.
```

```notes
5 = "This default protects you until someone turns it off."
```

## Stamps.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using Microsoft.AspNetCore.TestHost;

var builder = WebApplication.CreateBuilder(args);
builder.Logging.ClearProviders();
builder.WebHost.UseTestServer();
var app = builder.Build();

app.MapGet("/letters/{weight:int}", (int weight) =>
    {
        Console.WriteLine("handler");
        return "posted";
    })
    .AddEndpointFilter(async (context, next) =>
    {
        Console.WriteLine("outer in");
        var result = await next(context);
        Console.WriteLine("outer out");
        return result;
    })
    .AddEndpointFilter(async (context, next) =>
        context.GetArgument<int>(0) > 100
            ? TypedResults.BadRequest("too heavy")
            : await next(context));

await app.StartAsync();
var client = app.GetTestClient();
foreach (var path in new[] { "/letters/20", "/letters/500" })
{
    var answer = await client.GetAsync(path);
    Console.WriteLine((int)answer.StatusCode);
}
```

```output
outer in
handler
outer out
200
outer in
outer out
400
```

```notes
15 = "Added first: it sees the call before and after."
23 = "Answers alone for a heavy letter."
```

## Parcels.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using Microsoft.AspNetCore.TestHost;

var builder = WebApplication.CreateBuilder(args);
builder.Logging.ClearProviders();
builder.WebHost.UseTestServer();
var app = builder.Build();

app.MapPost("/labels", (HttpRequest request) => $"{request.ContentLength} bytes")
    .AddEndpointFilter(async (context, next) =>
        context.HttpContext.Request.ContentLength > 1_000
            ? TypedResults.StatusCode(StatusCodes.Status413PayloadTooLarge)
            : await next(context));

await app.StartAsync();
var client = app.GetTestClient();
foreach (var size in new[] { 1_000, 1_001 })
{
    var body = new ByteArrayContent(new byte[size]);
    var answer = await client.PostAsync("/labels", body);
    var text = await answer.Content.ReadAsStringAsync();
    Console.WriteLine($"{(int)answer.StatusCode} {text}");
}
```

```output
200 1000 bytes
413
```

```notes
12 = "An early, cheap check; the server limit still guards the rest."
```

## incident-imports.log

{{quiz:c4-incident-1}}

# Extra: controllers, OpenAPI and ports

- Controllers are the other style.
- OpenAPI describes the routes.
- `app.Run` listens on a real port.

## ideia.md

```md
# Extra: controllers, OpenAPI and ports
- Controllers are classes with action methods and attributes such as `[ApiController]`.
- Minimal APIs need less code; both styles can live in the same app.
- `AddOpenApi` and `MapOpenApi`, from the package `Microsoft.AspNetCore.OpenApi`, publish a document of the routes.
- `app.Run` starts the server and waits until the process is stopped.
- The address chooses who can connect.
```

```notes
5 = "Typed results also feed the OpenAPI document."
```

## Server.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
var builder = WebApplication.CreateBuilder(args);
var app = builder.Build();

app.MapGet("/health", () => "ok");

app.Run("http://127.0.0.1:5050");
```

```notes
7 = "This line does not return while the server runs."
```
