+++
title = "Fakes and integration tests"
npc = "Master Celeste Rehearsal"
hello = [
  "A rehearsal does not need the audience, the orchestra hall or the real clock.",
  "But before opening night, play it once on the real stage.",
]
after = "Good. Fakes behind small interfaces, a clock you move by hand, the app in memory and the real database where it counts."

[techniques.csharp-fake-behind-a-small-interface]
name = "A fake behind a small interface"
desc = "The class asks for a narrow interface, and the test hands it a few lines of hand-written fake."

[techniques.csharp-advance-the-clock-instead-of-sleeping]
name = "Move the clock, do not sleep"
desc = "The test advances a fake `TimeProvider` to the exact instant it wants to check."

[techniques.csharp-replace-services-in-the-test-host]
name = "Swap the service in the test host"
desc = "The test starts the real routes in memory and registers its own version of what goes outside."

[techniques.csharp-test-on-the-real-database]
name = "Real database, clean every test"
desc = "What depends on SQL and constraints runs on PostgreSQL, inside a transaction that is rolled back."
+++

# Seams and fakes

- An interface is a seam.
- The fake is a few lines.
- No network in a unit test.

## idea.md

```md
# Seams
- A class that calls `new` on a mail server cannot be tested without one.
- Ask for an interface in the constructor. That point is a seam.
- Keep it small: only what this class needs.
- A fake is an ordinary class that remembers what it was told.
- No mocking library is needed for this.
- See the .NET docs, "Unit testing best practices".
- Compare: `KeySource` in `crates/server/src/receipt.rs`.
```

```notes
6 = "A fake needs no library."
```

## Signup.cs

```csharp
var mailbox = new FakeMailbox();
var signup = new Signup(mailbox);

signup.Register("ana@example.com");
signup.Register("not an address");

foreach (var line in mailbox.Sent)
{
    Console.WriteLine(line);
}

interface IMailbox
{
    void Send(string to, string subject);
}

class Signup(IMailbox mailbox)
{
    public void Register(string address)
    {
        if (address.Contains('@'))
        {
            mailbox.Send(address, "Welcome");
        }
    }
}

class FakeMailbox : IMailbox
{
    public List<string> Sent { get; } = [];

    public void Send(string to, string subject) => Sent.Add($"{to}: {subject}");
}
```

```output
ana@example.com: Welcome
```

```notes
5 = "The second address has no `@`."
17 = "The class asks, it does not create."
```

## RenewalTests.cs

```csharp
#:package xunit.v3
using Xunit;

public class RenewalChecks
{
    [Fact]
    public void AnEmptyShelfSendsNothing()
    {
        var shelf = new FakeShelf();

        Assert.Equal(0, new Renewal(shelf).Run());
    }

    [Fact]
    public void EachLateBookIsCounted()
    {
        var shelf = new FakeShelf("Atlas", "Primer");

        Assert.Equal(2, new Renewal(shelf).Run());
    }
}

interface IShelf
{
    IReadOnlyList<string> Late();
}

class Renewal(IShelf shelf)
{
    public int Run() => shelf.Late().Count;
}

class FakeShelf(params string[] titles) : IShelf
{
    public IReadOnlyList<string> Late() => titles;
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: RenewalTests
  Discovered:  RenewalTests
  Starting:    RenewalTests
  Finished:    RenewalTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   RenewalTests  Total: 2, Errors: 0, Failed: 0, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
1 = "The game pins this version. On your machine, write `#:package xunit.v3@4.0.4`."
9 = "Arrange: the fake starts empty."
17 = "The test chooses the data."
```

## incident-mail.log

{{quiz:c1-incident-1}}

# Time under control

- The fake clock waits for you.
- Check before and at the limit.
- No real sleeps.

## idea.md

```md
# A clock you control
- Code that waits takes a `TimeProvider`.
- `FakeTimeProvider` stands still until you call `Advance`.
- Check the moment just before and the moment itself.
- The delay is created on the same clock: `Task.Delay(time, clock)`.
- A suite that sleeps grows slower with each test.
- A retry that backs off waits longer each time; a cached value expires by the clock.
- See the .NET docs, "TimeProvider".
- Compare: the injected clock in `crates/server/src/clock.rs`.
```

```notes
3 = "Frozen until you say."
```

## ClockTests.cs

```csharp
#:package xunit.v3
#:package Microsoft.Extensions.TimeProvider.Testing
using Microsoft.Extensions.Time.Testing;
using Xunit;

public class ClockChecks
{
    [Fact]
    public async Task WaitsLongerEachTime()
    {
        var clock = new FakeTimeProvider();
        var calls = 0;

        var sending = Retry.SendAsync(() => ++calls == 3, clock);
        clock.Advance(TimeSpan.FromSeconds(2));
        Assert.Equal(2, calls);
        clock.Advance(TimeSpan.FromMilliseconds(3999));
        Assert.Equal(2, calls);
        clock.Advance(TimeSpan.FromMilliseconds(1));
        Assert.True(await sending);
        Assert.Equal(3, calls);
    }

    [Fact]
    public void LoadsAgainWhenTheEntryIsOld()
    {
        var clock = new FakeTimeProvider();
        var loads = 0;
        var cache = new Cache(() => ++loads, TimeSpan.FromMinutes(5), clock);

        Assert.Equal(1, cache.Get());
        clock.Advance(TimeSpan.FromMinutes(4));
        Assert.Equal(1, cache.Get());
        clock.Advance(TimeSpan.FromMinutes(1));
        Assert.Equal(2, cache.Get());
    }
}

static class Retry
{
    public static async Task<bool> SendAsync(Func<bool> send, TimeProvider clock)
    {
        var pause = TimeSpan.FromSeconds(2);
        for (var attempt = 1; attempt < 3; attempt++)
        {
            if (send())
            {
                return true;
            }

            await Task.Delay(pause, clock);
            pause *= 2;
        }

        return send();
    }
}

class Cache(Func<int> load, TimeSpan life, TimeProvider clock)
{
    private int? _value;
    private long _loadedAt;

    public int Get()
    {
        if (_value is null || clock.GetElapsedTime(_loadedAt) >= life)
        {
            _value = load();
            _loadedAt = clock.GetTimestamp();
        }

        return _value.Value;
    }
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: ClockTests
  Discovered:  ClockTests
  Starting:    ClockTests
  Finished:    ClockTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   ClockTests  Total: 2, Errors: 0, Failed: 0, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
1 = "The game pins this version. On your machine, write `#:package xunit.v3@4.0.4`."
2 = "The game pins this version. On your machine, write `#:package Microsoft.Extensions.TimeProvider.Testing@11.1.0`."
15 = "The first pause is over: a second try."
17 = "The second pause is twice as long."
32 = "Still inside the five minutes."
34 = "Exactly five minutes old."
```

## trap-inbox.cs

{{quiz:c2-trap-1}}

## incident-suite.log

{{quiz:c2-incident-1}}

# The API in memory

- The real routes, no port.
- Swap what goes outside.
- The last registration wins.

## idea.md

```md
# The app in memory
- `TestServer` runs routing, binding and JSON with no port.
- Build the app in a method the test can call.
- Let the test add registrations before `Build`.
- When one service type is registered twice, the last one is resolved.
- Replace only what leaves the process: mail, payments, rates.
- See the .NET docs, "Integration tests in ASP.NET Core".
```

```notes
5 = "Order matters here."
```

## QuoteApiTests.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
#:package xunit.v3
using Microsoft.AspNetCore.TestHost;
using Xunit;

public class QuoteChecks
{
    [Fact]
    public async Task ShowsTheConvertedPrice()
    {
        var token = TestContext.Current.CancellationToken;
        await using var app = Shop.Build(services =>
            services.AddSingleton<IRates>(new FixedRates(3)));
        await app.StartAsync(token);

        var body = await app.GetTestClient().GetStringAsync("/price/7", token);

        Assert.Equal("21", body);
    }
}

static class Shop
{
    public static WebApplication Build(Action<IServiceCollection> replace)
    {
        var builder = WebApplication.CreateBuilder();
        builder.Logging.ClearProviders();
        builder.WebHost.UseTestServer();
        builder.Services.AddSingleton<IRates, BankRates>();
        replace(builder.Services);
        var app = builder.Build();
        app.MapGet("/price/{coins:int}", (int coins, IRates rates) => $"{coins * rates.Today()}");
        return app;
    }
}

interface IRates
{
    int Today();
}

class BankRates : IRates
{
    public int Today() => throw new InvalidOperationException("no network in tests");
}

class FixedRates(int rate) : IRates
{
    public int Today() => rate;
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: QuoteApiTests
  Discovered:  QuoteApiTests
  Starting:    QuoteApiTests
  Finished:    QuoteApiTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   QuoteApiTests  Total: 1, Errors: 0, Failed: 0, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
2 = "The game pins this version. On your machine, write `#:package Microsoft.AspNetCore.TestHost@11.0.1`."
3 = "The game pins this version. On your machine, write `#:package xunit.v3@4.0.4`."
14 = "Added after the real one."
31 = "The test hook."
```

# The real database

- PostgreSQL enforces the rules.
- One transaction per test.
- Each test builds its data.

## idea.md

```md
# Against PostgreSQL
- A list in memory has no primary key, foreign key or column type.
- Queries and constraints are tested on the database you ship with.
- The connection string comes from `ConnectionStrings__Default`.
- Open a transaction before each test and never commit it.
- Each test writes the rows it reads.
- See the .NET docs, "Testing against your production database system".
```

```notes
5 = "Nothing stays behind."
```

## LoanTests.cs

```csharp
#:package Npgsql
#:package xunit.v3
using Npgsql;
using Xunit;

public class LoanChecks : IAsyncLifetime
{
    private NpgsqlConnection _connection = null!;
    private NpgsqlTransaction _transaction = null!;

    public async ValueTask InitializeAsync()
    {
        _connection = new NpgsqlConnection(Environment.GetEnvironmentVariable("ConnectionStrings__Default"));
        await _connection.OpenAsync();
        _transaction = await _connection.BeginTransactionAsync();
        await RunAsync("create table loans (book int primary key, reader text not null)");
        await RunAsync("insert into loans values (7, 'Ana')");
    }

    [Fact]
    public async Task ABookIsLentOnce()
    {
        var error = await Assert.ThrowsAsync<PostgresException>(
            () => RunAsync("insert into loans values (7, 'Rui')"));

        Assert.Equal(PostgresErrorCodes.UniqueViolation, error.SqlState);
    }

    [Fact]
    public async Task AnotherBookIsFree()
    {
        Assert.Equal(1, await RunAsync("insert into loans values (8, 'Rui')"));
    }

    public async ValueTask DisposeAsync()
    {
        await _transaction.RollbackAsync();
        await _connection.DisposeAsync();
    }

    private async Task<int> RunAsync(string sql)
    {
        await using var command = new NpgsqlCommand(sql, _connection, _transaction);
        return await command.ExecuteNonQueryAsync();
    }
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: LoanTests
  Discovered:  LoanTests
  Starting:    LoanTests
  Finished:    LoanTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   LoanTests  Total: 2, Errors: 0, Failed: 0, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
1 = "The game pins this version. On your machine, write `#:package Npgsql@11.0.0`."
2 = "The game pins this version. On your machine, write `#:package xunit.v3@4.0.4`."
15 = "Everything below happens inside it."
37 = "Undoes table and rows."
```

## incident-catalog.log

{{quiz:c4-incident-1}}

# Extra: flaky and fragile

- Same code, same result.
- Assert on what matters.
- Spies are for effects.

## idea.md

```md
# Tests you can trust
- A flaky test passes and fails with the same code.
- Usual causes: real sleeps, the machine clock, shared state, order.
- Test the result a caller can see.
- A test that lists every call breaks when you reorganize the code.
- Record calls only when the call is the point, such as a charge.
- See the .NET docs, "Unit testing best practices".
```

```notes
4 = "The result, not the route."
```

## Ledger.cs

```csharp
var ledger = new SpyLedger();

new OneByOne(ledger).Close([5, 7]);
Console.WriteLine($"calls {ledger.Calls}, total {ledger.Total}");

ledger = new SpyLedger();
new InOneGo(ledger).Close([5, 7]);
Console.WriteLine($"calls {ledger.Calls}, total {ledger.Total}");

interface ILedger
{
    void Add(int amount);
}

class OneByOne(ILedger ledger)
{
    public void Close(int[] amounts)
    {
        foreach (var amount in amounts)
        {
            ledger.Add(amount);
        }
    }
}

class InOneGo(ILedger ledger)
{
    public void Close(int[] amounts) => ledger.Add(amounts.Sum());
}

class SpyLedger : ILedger
{
    public int Calls { get; private set; }
    public int Total { get; private set; }

    public void Add(int amount)
    {
        Calls++;
        Total += amount;
    }
}
```

```output
calls 2, total 12
calls 1, total 12
```

```notes
3 = "Two calls."
7 = "Same total with one."
```

## incident-nightly.log

{{quiz:c5-incident-1}}
