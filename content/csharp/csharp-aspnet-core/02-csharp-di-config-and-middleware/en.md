+++
title = "Dependency injection, configuration and middleware"
npc = "Master Benedict Coupling"
hello = [
  "Every gear has a lifetime. Put a short one inside a long one and it never leaves.",
  "Order matters: the guard who stands after the door guards nothing.",
]
after = "Good. Lifetimes that match, options checked at startup and each middleware in its place."

[techniques.csharp-no-scoped-in-singleton]
name = "No scoped service in a singleton"
desc = "A singleton that needs a scoped service opens a scope per job; validate the scopes."

[techniques.csharp-validate-options-on-start]
name = "Validate options at startup"
desc = "Bind a section to a class, annotate it and call `ValidateOnStart`, so a bad value stops the deploy."

[techniques.csharp-order-the-middleware]
name = "Order the middleware"
desc = "Each middleware only protects what comes after it in the pipeline."

[techniques.csharp-rate-limit-public-endpoints]
name = "Rate limit public endpoints"
desc = "Give public routes a limit, with a status that tells the client to slow down."
+++

# Services and lifetimes

- The container builds your objects.
- A lifetime says how long each one lives.
- Each request has its own scope.

## ideia.md

```md
# Services and lifetimes
- Register a type in `builder.Services`; ask for it in a constructor or a handler parameter.
- Only registered types can be injected.
- `AddSingleton`: one instance for the whole app.
- `AddScoped`: one instance per scope.
- `AddTransient`: a new instance every time one is asked for.
- Each request gets its own scope; `CreateScope` opens one by hand.
- See the .NET docs, "Dependency injection in ASP.NET Core" and "Service lifetimes".
```

```notes
4 = "The lifetime is chosen at registration."
```

## Lifetimes.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
var builder = WebApplication.CreateBuilder(args);
builder.Services.AddSingleton<Printer>();
builder.Services.AddScoped<Folder>();
builder.Services.AddTransient<Sheet>();
var app = builder.Build();

for (var visit = 1; visit <= 2; visit++)
{
    using var scope = app.Services.CreateScope();
    var provider = scope.ServiceProvider;
    var printer = provider.GetRequiredService<Printer>().Id;
    var first = provider.GetRequiredService<Folder>().Id;
    var second = provider.GetRequiredService<Folder>().Id;
    var sheetA = provider.GetRequiredService<Sheet>().Id;
    var sheetB = provider.GetRequiredService<Sheet>().Id;
    Console.WriteLine($"{printer} | {first} {second} | {sheetA} {sheetB}");
}

class Numbered
{
    private static int _last;
    public int Id { get; } = ++_last;
}

class Printer : Numbered;
class Folder : Numbered;
class Sheet : Numbered;
```

```output
1 | 2 2 | 3 4
1 | 5 5 | 6 7
```

```notes
12 = "Each number shows the order of creation."
14 = "Same scope, same instance."
```

## Concierge.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using Microsoft.AspNetCore.TestHost;

var builder = WebApplication.CreateBuilder(args);
builder.Logging.ClearProviders();
builder.WebHost.UseTestServer();
builder.Services.AddSingleton<Desk>();
builder.Services.AddScoped<Visit>();
var app = builder.Build();

app.MapGet("/bell", (Desk desk, Visit visit) =>
    $"{visit.Number} of {desk.Total}");

await app.StartAsync();
var client = app.GetTestClient();
Console.WriteLine(await client.GetStringAsync("/bell"));
Console.WriteLine(await client.GetStringAsync("/bell"));

class Desk
{
    public int Total { get; set; }
}

class Visit(Desk desk)
{
    public int Number { get; } = ++desk.Total;
}
```

```output
1 of 1
2 of 2
```

```notes
12 = "Both parameters come from the container."
25 = "A constructor parameter is injected too."
```

## incident-quotes.log

{{quiz:c1-incident-1}}

# The captive dependency

- A singleton can trap a scoped service.
- Scope validation refuses it.
- A scope per job avoids it.

## ideia.md

```md
# The captive dependency
- A singleton that takes a scoped service keeps that instance for the whole life of the app.
- `ValidateScopes` refuses it; `ValidateOnBuild` checks every registration in `Build`.
- The builder turns both on by itself only in the Development environment.
- A singleton that needs a scoped service takes `IServiceScopeFactory` and opens a scope per job.
- A hosted service (`AddHostedService`), which runs in the background, is a singleton.
- `AddDbContext`, from EF Core, registers a database context as scoped.
```

```notes
4 = "Outside Development, ask for the checks yourself."
```

## Greenhouse.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
var builder = WebApplication.CreateBuilder(args);
builder.Host.UseDefaultServiceProvider(options =>
{
    options.ValidateScopes = true;
    options.ValidateOnBuild = true;
});
builder.Services.AddScoped<WateringLog>();
builder.Services.AddSingleton<Sprinkler>();

try
{
    builder.Build();
}
catch (AggregateException problem)
{
    var cause = problem.InnerExceptions[0].InnerException!;
    Console.WriteLine(cause.Message);
}

class WateringLog;
class Sprinkler(WateringLog log)
{
    public WateringLog Log => log;
}
```

```output
Cannot consume scoped service 'WateringLog' from singleton 'Sprinkler'.
```

```notes
3 = "Both checks on, in any environment."
9 = "The long-lived one asks for the short-lived one."
```

## NightShift.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
var builder = WebApplication.CreateBuilder(args);
builder.Services.AddScoped<Notebook>();
builder.Services.AddSingleton<Guard>();
var app = builder.Build();

var guard = app.Services.GetRequiredService<Guard>();
guard.Patrol();
guard.Patrol();

class Notebook : IDisposable
{
    private static int _opened;
    public int Number { get; } = ++_opened;
    public void Dispose() => Console.WriteLine($"notebook {Number} closed");
}

class Guard(IServiceScopeFactory scopes)
{
    public void Patrol()
    {
        using var scope = scopes.CreateScope();
        var notebook = scope.ServiceProvider.GetRequiredService<Notebook>();
        Console.WriteLine($"writing in notebook {notebook.Number}");
    }
}
```

```output
writing in notebook 1
notebook 1 closed
writing in notebook 2
notebook 2 closed
```

```notes
22 = "The scope closes what it opened."
```

## trap-prices.cs

{{quiz:c2-trap-1}}

# Configuration and options

- Configuration merges several sources.
- Options bind a section to a class.
- Bad values should stop the startup.

## ideia.md

```md
# Configuration and options
- Sources: `appsettings.json`, then `appsettings.{Environment}.json`, environment variables and command-line arguments; a later one wins.
- In a variable name, `__` stands for the `:` between sections.
- `BindConfiguration` fills the settable properties of a class from a section; `IOptions<T>` hands it over.
- A key that matches no property is ignored, and the property keeps its default.
- `ValidateDataAnnotations` checks the annotations; `ValidateOnStart` does it when the app starts, not on first use.
- See the .NET docs, "Options pattern in ASP.NET Core".
- Compare: Lambdaria reads its settings from environment variables, in `crates/server/src/config.rs`.
```

```notes
3 = "The same key can come from any source."
```

## appsettings.json

```json
{
  "ConnectionStrings": {
    "Default": "Host=localhost;Database=shop"
  },
  "Payments": {
    "TimeoutSeconds": 5
  }
}
```

```notes
5 = "A section: its keys bind to one class."
```

## Settings.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
using Microsoft.Extensions.Options;

Environment.SetEnvironmentVariable("ConnectionStrings__Default", "Host=db");
Environment.SetEnvironmentVariable("Payments__TimeoutSeconds", "20");

var builder = WebApplication.CreateBuilder(args);
builder.Services.AddOptions<PaymentOptions>().BindConfiguration("Payments");
var app = builder.Build();

Console.WriteLine(app.Configuration.GetConnectionString("Default"));
var options = app.Services.GetRequiredService<IOptions<PaymentOptions>>();
Console.WriteLine(options.Value.TimeoutSeconds);
Console.WriteLine(options.Value.Retries);

class PaymentOptions
{
    public int TimeoutSeconds { get; set; } = 100;
    public int Retries { get; set; } = 3;
}
```

```output
Host=db
20
3
```

```notes
4 = "Set here only so the example has something to read."
8 = "The section name, without the keys."
```

## Courier.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using System.ComponentModel.DataAnnotations;
using Microsoft.AspNetCore.TestHost;
using Microsoft.Extensions.Options;

var builder = WebApplication.CreateBuilder(args);
builder.Logging.ClearProviders();
builder.WebHost.UseTestServer();
builder.Services.AddOptions<CourierOptions>()
    .BindConfiguration("Courier")
    .ValidateDataAnnotations()
    .ValidateOnStart();
var app = builder.Build();
Console.WriteLine("built");

try
{
    await app.StartAsync();
}
catch (OptionsValidationException problem)
{
    Console.WriteLine(problem.Message);
}

class CourierOptions
{
    [Required]
    public string? BaseAddress { get; set; }
}
```

```output
built
DataAnnotation validation failed for 'CourierOptions' members: 'BaseAddress' with the error: 'The BaseAddress field is required.'.
```

```notes
13 = "The failure comes at startup."
19 = "Building passed; starting does not."
```

## incident-gateway.log

{{quiz:c3-incident-1}}

# The request pipeline

- Middleware runs in registration order.
- Limits and timeouts are middleware too.
- Shutdown waits for work in progress.

## ideia.md

```md
# The request pipeline
- Each middleware calls `next` to go on, or answers and stops; the way back runs in reverse.
- `app.Run` with a handler is terminal: nothing after it runs.
- `UseExceptionHandler` goes early, so it catches what comes after.
- The endpoint runs at the end, unless you place it with `UseEndpoints`.
- Per-route limits and timeouts must run after routing has chosen the route.
- `AddFixedWindowLimiter` keeps one counter for everyone; `AddPolicy` can split it by client.
- A refused request gets 503 unless `RejectionStatusCode` says otherwise.
- A request timeout cancels `HttpContext.RequestAborted`; code that ignores it keeps running.
- On shutdown, requests in progress get up to 30 seconds by default.
- See the .NET docs, "ASP.NET Core Middleware" and "Rate limiting middleware in ASP.NET Core".
- Compare: `crates/server/src/limit.rs` limits WebSocket messages.
```

```notes
3 = "The order of these lines is the order of the pipeline."
```

## Checkpoints.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using Microsoft.AspNetCore.TestHost;

var builder = WebApplication.CreateBuilder(args);
builder.Logging.ClearProviders();
builder.WebHost.UseTestServer();
var app = builder.Build();

app.Use(async (context, next) =>
{
    Console.WriteLine("stopwatch in");
    await next(context);
    Console.WriteLine($"stopwatch out {context.Response.StatusCode}");
});
app.Use(async (context, next) =>
{
    if (context.Request.Headers.ContainsKey("X-Badge"))
    {
        await next(context);
        return;
    }

    context.Response.StatusCode = StatusCodes.Status401Unauthorized;
});
app.MapGet("/vault", () => Console.WriteLine("vault opened"));

await app.StartAsync();
var client = app.GetTestClient();
await client.GetAsync("/vault");
client.DefaultRequestHeaders.Add("X-Badge", "7");
await client.GetAsync("/vault");
```

```output
stopwatch in
stopwatch out 401
stopwatch in
vault opened
stopwatch out 200
```

```notes
13 = "Everything after this runs on the way back."
24 = "No call to the next one: the pipeline stops here."
```

## Turnstile.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using Microsoft.AspNetCore.RateLimiting;
using Microsoft.AspNetCore.TestHost;

var builder = WebApplication.CreateBuilder(args);
builder.Logging.ClearProviders();
builder.WebHost.UseTestServer();
builder.Services.AddRequestTimeouts();
builder.Services.AddRateLimiter(options =>
{
    options.RejectionStatusCode = StatusCodes.Status429TooManyRequests;
    options.AddFixedWindowLimiter("public", window =>
    {
        window.PermitLimit = 2;
        window.Window = TimeSpan.FromMinutes(5);
    });
});
var app = builder.Build();
app.UseRateLimiter();
app.UseRequestTimeouts();

app.MapGet("/ticket", () => "ticket").RequireRateLimiting("public");
app.MapGet("/archive", async (CancellationToken token) =>
{
    await Task.Delay(TimeSpan.FromSeconds(30), token);
    return "found";
}).WithRequestTimeout(TimeSpan.FromMilliseconds(100));

await app.StartAsync();
var client = app.GetTestClient();
foreach (var path in new[] { "/ticket", "/ticket", "/ticket", "/archive" })
{
    var answer = await client.GetAsync(path);
    Console.WriteLine($"{path} {(int)answer.StatusCode}");
}
```

```output
/ticket 200
/ticket 200
/ticket 429
/archive 504
```

```notes
12 = "The status of a refused request."
28 = "Far shorter than the work, on purpose."
```

## Closing.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using Microsoft.AspNetCore.TestHost;

var builder = WebApplication.CreateBuilder(args);
builder.Logging.ClearProviders();
builder.WebHost.UseTestServer();
var app = builder.Build();

var lifetime = app.Lifetime;
lifetime.ApplicationStarted.Register(() => Console.WriteLine("open"));
lifetime.ApplicationStopping.Register(() => Console.WriteLine("closing"));
lifetime.ApplicationStopped.Register(() => Console.WriteLine("closed"));

await app.StartAsync();
Console.WriteLine("serving");
await app.StopAsync();
```

```output
open
serving
closing
closed
```

```notes
12 = "Told when shutdown begins."
```

## Kestrel.cs

```csharp
builder.WebHost.ConfigureKestrel(options =>
{
    options.Limits.MaxConcurrentConnections = 500;
    options.Limits.MaxRequestBodySize = 1_000_000;
});
```

```notes
1 = "Server limits, set before `Build`."
```

## incident-admin.log

{{quiz:c4-incident-1}}

## incident-menu.log

{{quiz:c4-incident-2}}

# Extra: keyed services and hidden dependencies

- A key tells implementations apart.
- A service locator hides needs.
- Prefer constructor parameters.

## ideia.md

```md
# Extra: keyed services and hidden dependencies
- `AddKeyedSingleton`, and its scoped and transient forms, register one implementation per key.
- `[FromKeyedServices("key")]` on a parameter picks one.
- Without keys, asking for one instance gives the last registration.
- A service locator is a class that takes `IServiceProvider` and asks it for whatever it wants.
- Its constructor no longer says what it needs, so validation cannot see it.
- Keep the provider for factories and scopes.
```

```notes
4 = "The key travels with the registration."
```

## Messengers.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
var builder = WebApplication.CreateBuilder(args);
builder.Services.AddKeyedSingleton<IMessenger, Pigeon>("slow");
builder.Services.AddKeyedSingleton<IMessenger, Falcon>("urgent");
builder.Services.AddSingleton<Tower>();
var app = builder.Build();

app.Services.GetRequiredService<Tower>().Alert();

interface IMessenger
{
    string Carry(string note);
}

class Pigeon : IMessenger
{
    public string Carry(string note) => $"pigeon: {note}";
}

class Falcon : IMessenger
{
    public string Carry(string note) => $"falcon: {note}";
}

class Tower([FromKeyedServices("urgent")] IMessenger messenger)
{
    public void Alert() => Console.WriteLine(messenger.Carry("fire"));
}
```

```output
falcon: fire
```

```notes
25 = "The constructor says which one it wants."
```
