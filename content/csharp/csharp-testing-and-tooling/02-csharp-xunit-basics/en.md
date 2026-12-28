+++
title = "Tests with xUnit"
npc = "Master Benedito Gauger"
hello = [
  "A wall you never tap may be hollow. A test is the tap: small, quick, and honest about the sound.",
  "Build the gauge first, then trust what it says.",
]
after = "Good. One behavior in each test, a name for each case, and nothing left over for the next one."

[techniques.csharp-theory-with-named-cases]
name = "A theory with named cases"
desc = "Write the check once as a `[Theory]` and give it one row per case, with a name, so the report says which input failed."

[techniques.csharp-one-behavior-per-test]
name = "One behavior per test"
desc = "Each test checks one rule and is named after it, so one red line points at one broken rule."

[techniques.csharp-fresh-state-per-test]
name = "Fresh state per test"
desc = "Each test builds the data it changes, so the result does not depend on which tests ran before."
+++

# A test file

- A test calls the code.
- It states what it expects.
- It must be able to fail.

## idea.md

```md
# A test file
- A single C# file that references `xunit.v3` runs its tests with `dotnet run PriceTests.cs`; the `Tests` ending is only a naming habit.
- `[Fact]` marks a method as one test. The method takes no arguments.
- `Assert.Equal(expected, actual)`: the expected value comes first, and the failure report labels both.
- For two arrays or lists, `Assert.Equal` compares the items in order. `Assert.Same` asks if both are the very same object, and `Assert.NotEqual` asks for a difference.
- The report ends with the totals. A failed test makes the command exit with an error, so CI stops.
- See the xUnit docs, "Getting Started with xUnit.net v3" and the .NET docs, "Unit testing C# code in .NET using dotnet test and xUnit".
- Compare: `crates/content/tests/`, where Rust marks a test with `#[test]` and checks with `assert_eq!`.
```

```notes
4 = "Order matters in the report."
```

## PriceTests.cs

```csharp
#:package xunit.v3
using Xunit;

public class PricingChecks
{
    [Fact]
    public void SmallOrdersPayShipping()
    {
        Assert.Equal(120, Pricing.Total(100));
    }

    [Fact]
    public void ShippingIsFreeFrom500()
    {
        Assert.Equal(500, Pricing.Total(500));
    }
}

static class Pricing
{
    public static int Total(int cents) => cents > 500 ? cents : cents + 20;
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: PriceTests
  Discovered:  PriceTests
  Starting:    PriceTests
    PricingChecks.ShippingIsFreeFrom500 [FAIL]
      Assert.Equal() Failure: Values differ
      Expected: 500
      Actual:   520
      Stack Trace:
        PriceTests.cs(15,0): at PricingChecks.ShippingIsFreeFrom500()
  Finished:    PriceTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   PriceTests  Total: 2, Errors: 0, Failed: 1, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
1 = "The game pins this version. On your machine, write `#:package xunit.v3@4.0.4`."
6 = "Each mark is one test."
13 = "The rule: free from 500 cents."
21 = "The bug: 500 itself pays."
```

## incident-tests.log

{{quiz:c1-incident-1}}

# Many cases

- One check, many inputs.
- Each case has its own result.
- One test, one rule.

## idea.md

```md
# Many cases
- `[Theory]` is a test with parameters. Each row of data is a separate case in the report.
- `[InlineData]` holds constants written in the attribute. For values built in code, `[MemberData]` reads the rows from a member of the class.
- `TestDisplayName` gives a row a readable name.
- A failed assertion throws, so the rest of that test does not run.
- Name a test after the rule it checks. If the name needs "and", it is probably two tests.
```

```notes
3 = "Constants only."
```

## DiscountTests.cs

```csharp
#:package xunit.v3
using Xunit;

public class DiscountChecks
{
    public static TheoryData<int, int> BigOrders => new()
    {
        { 500, 25 },
        { 1000, 50 },
    };

    [Theory]
    [InlineData(99, 0, TestDisplayName = "just below the limit")]
    [InlineData(100, 5, TestDisplayName = "exactly at the limit")]
    public void SmallDiscount(int total, int expected)
    {
        Assert.Equal(expected, Discount.Of(total));
    }

    [Theory]
    [MemberData(nameof(BigOrders))]
    public void BigDiscount(int total, int expected)
    {
        Assert.Equal(expected, Discount.Of(total));
    }
}

static class Discount
{
    public static int Of(int total) => total > 100 ? total / 20 : 0;
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: DiscountTests
  Discovered:  DiscountTests
  Starting:    DiscountTests
    exactly at the limit(total: 100, expected: 5) [FAIL]
      Assert.Equal() Failure: Values differ
      Expected: 5
      Actual:   0
      Stack Trace:
        DiscountTests.cs(17,0): at DiscountChecks.SmallDiscount(Int32 total, Int32 expected)
           at InvokeStub_DiscountChecks.SmallDiscount(Object, Span`1)
  Finished:    DiscountTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   DiscountTests  Total: 4, Errors: 0, Failed: 1, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
1 = "The game pins this version. On your machine, write `#:package xunit.v3@4.0.4`."
21 = "Rows come from the property above."
14 = "The rule says 100 already counts."
30 = "The code asks for more than 100."
```

## incident-import.log

{{quiz:c2-incident-1}}

## incident-checkout.log

{{quiz:c2-incident-2}}

# Errors and async tests

- An error can be the expected result.
- The type must match.
- Async tests return a task.

## idea.md

```md
# Errors and async tests
- `Assert.Throws<T>` runs a lambda and passes only if it throws exactly `T`, not a type derived from it.
- `Assert.ThrowsAny<T>` also accepts derived types.
- Both return the exception, so you can check its properties.
- An async test is an `async Task` method. `Assert.ThrowsAsync<T>` returns a task, and the check happens as you `await` it.
- `TestContext.Current.CancellationToken` is canceled when the run is stopped. Pass it to the code under test.
```

```notes
2 = "The exact type."
```

## SeatsTests.cs

```csharp
#:package xunit.v3
using Xunit;

public class BookingChecks
{
    [Fact]
    public void RefusesZeroSeats()
    {
        var error = Assert.Throws<ArgumentOutOfRangeException>(() => Seats.Check(0));

        Assert.Equal("count", error.ParamName);
    }

    [Fact]
    public async Task RefusesAFullRoom()
    {
        var token = TestContext.Current.CancellationToken;

        await Assert.ThrowsAsync<InvalidOperationException>(
            () => Seats.BookAsync(90, token));
    }
}

static class Seats
{
    public static void Check(int count) =>
        ArgumentOutOfRangeException.ThrowIfNegativeOrZero(count);

    public static async Task BookAsync(int count, CancellationToken token)
    {
        await Task.Delay(10, token);
        if (count > 80)
        {
            throw new InvalidOperationException("room is full");
        }
    }
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: SeatsTests
  Discovered:  SeatsTests
  Starting:    SeatsTests
  Finished:    SeatsTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   SeatsTests  Total: 2, Errors: 0, Failed: 0, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
1 = "The game pins this version. On your machine, write `#:package xunit.v3@4.0.4`."
11 = "The exception object is checked too."
17 = "The token of this test."
```

# Setup and cleanup

- Every test starts clean.
- Cleanup is part of the test.
- Share only what is costly.

## idea.md

```md
# Setup and cleanup
- xUnit creates a new instance of the test class for each test. The constructor is the setup.
- A class that declares `IDisposable` gets `Dispose` called after each test.
- `IAsyncLifetime` adds `InitializeAsync` and `DisposeAsync`, for setup that must be awaited.
- `IClassFixture<T>` builds one `T` for the whole class and passes it to each instance. Use it for what is slow to create.
- Do not count on the order in which tests run.
- See the xUnit docs, "Sharing Context between Tests".
```

```notes
2 = "A new object each time."
```

## NotesTests.cs

```csharp
#:package xunit.v3
using Xunit;

public sealed class Prices : IAsyncLifetime
{
    public Dictionary<string, int> Table { get; } = [];

    public async ValueTask InitializeAsync()
    {
        await Task.Delay(10);
        Table["tea"] = 7;
    }

    public ValueTask DisposeAsync() => ValueTask.CompletedTask;
}

public sealed class FileChecks(Prices prices) : IClassFixture<Prices>, IDisposable
{
    private readonly string _folder = Directory.CreateTempSubdirectory().FullName;

    [Fact]
    public void WritesTheReceipt()
    {
        var path = Path.Combine(_folder, "receipt.txt");

        File.WriteAllText(path, $"tea {prices.Table["tea"]}");

        Assert.Equal("tea 7", File.ReadAllText(path));
    }

    public void Dispose() => Directory.Delete(_folder, recursive: true);
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: NotesTests
  Discovered:  NotesTests
  Starting:    NotesTests
  Finished:    NotesTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   NotesTests  Total: 1, Errors: 0, Failed: 0, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
1 = "The game pins this version. On your machine, write `#:package xunit.v3@4.0.4`."
17 = "One fixture for the class, one folder per test."
19 = "Each instance gets its own folder."
31 = "Runs after each test."
```

## trap-list.cs

{{quiz:c4-trap-1}}

## incident-order.log

{{quiz:c4-incident-1}}

# Extra: output and coverage

- Notes can travel with a test.
- Projects run with dotnet test.
- Coverage shows what ran.

## idea.md

```md
# Extra: output and coverage
- Take `ITestOutputHelper` in the constructor to write lines that belong to the current test.
- Test projects in a solution run with `dotnet test`. For xUnit v3 on .NET 10 or later, `global.json` needs `"test": { "runner": "Microsoft.Testing.Platform" }`.
- Code coverage records which lines ran while the tests ran. It does not say whether a result was checked.
- See the xUnit docs, "Capturing Output".
```

## LogTests.cs

```csharp
#:package xunit.v3
using Xunit;

public class LoggingChecks(ITestOutputHelper output)
{
    [Fact]
    public void KeepsItsOwnLog()
    {
        var total = 6 * 7;
        output.WriteLine($"total was {total}");

        Assert.Equal(42, total);
    }
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: LogTests
  Discovered:  LogTests
  Starting:    LogTests
  Finished:    LogTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   LogTests  Total: 1, Errors: 0, Failed: 0, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
1 = "The game pins this version. On your machine, write `#:package xunit.v3@4.0.4`."
10 = "The line stays with this test."
```
