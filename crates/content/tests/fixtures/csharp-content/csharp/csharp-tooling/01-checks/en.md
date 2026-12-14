+++
title = "Checks"
npc = "Master Carlos"
hello = ["Let's run C#."]
after = "Now you run C#."
+++

# C# programs

- The compiler warns and the tests run.

## Nullable.cs

```csharp
string? name = args.Length > 0 ? args[0] : null;
Console.WriteLine(name.Length);
```

```output
Nullable.cs(2,19): warning CS8602: Dereference of a possibly null reference.
```

## SumTests.cs

```csharp
#:package xunit.v3

using Xunit;

public class Calculator
{
    [Fact]
    public void AddsTwoNumbers() => Assert.Equal(5, 2 + 3);

    [Theory]
    [InlineData(1, 1, 2)]
    [InlineData(2, 3, 5)]
    public void AddsMany(int a, int b, int expected) => Assert.Equal(expected, a + b);
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4+bc682a7565 (64-bit .NET 11.0.1)
  Discovering: SumTests
  Discovered:  SumTests
  Starting:    SumTests
  Finished:    SumTests (ID = '3f9a1c7e')
=== TEST EXECUTION SUMMARY ===
   SumTests  Total: 3, Errors: 0, Failed: 0, Skipped: 0, Not Run: 0, Time: 0.074s
```

## PriceTests.cs

```csharp
#:package xunit.v3

using Xunit;

public class Pricing
{
    [Fact]
    public void DoubleOfFour() => Assert.Equal(8, 4 * 2);

    [Fact]
    public void WrongDouble() => Assert.Equal(10, 4 * 2);
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4+bc682a7565 (64-bit .NET 11.0.1)
  Discovering: PriceTests
  Discovered:  PriceTests
  Starting:    PriceTests
    Pricing.WrongDouble [FAIL]
      Assert.Equal() Failure: Values differ
      Expected: 10
      Actual:   8
      Stack Trace:
        PriceTests.cs(11,0): at Pricing.WrongDouble()
        at System.Reflection.MethodBaseInvoker.InterpretedInvoke_Method(Object obj, IntPtr* args)
  Finished:    PriceTests (ID = '3f9a1c7e')
=== TEST EXECUTION SUMMARY ===
   PriceTests  Total: 2, Errors: 0, Failed: 1, Skipped: 0, Not Run: 0, Time: 0.074s
```
