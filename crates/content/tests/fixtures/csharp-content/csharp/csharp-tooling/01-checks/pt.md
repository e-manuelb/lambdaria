+++
title = "Checagens"
npc = "Mestre Carlos"
hello = ["Vamos rodar C#."]
after = "Agora você roda C#."
+++

# Programas em C#

- O compilador avisa e os testes rodam.

## Nulo.cs

```csharp
string? nome = args.Length > 0 ? args[0] : null;
Console.WriteLine(nome.Length);
```

```output
Nulo.cs(2,19): warning CS8602: Dereference of a possibly null reference.
```

## SomaTests.cs

```csharp
#:package xunit.v3

using Xunit;

public class Calculadora
{
    [Fact]
    public void SomaDoisNumeros() => Assert.Equal(5, 2 + 3);

    [Theory]
    [InlineData(1, 1, 2)]
    [InlineData(2, 3, 5)]
    public void SomaVarios(int a, int b, int esperado) => Assert.Equal(esperado, a + b);
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4+bc682a7565 (64-bit .NET 11.0.1)
  Discovering: SomaTests
  Discovered:  SomaTests
  Starting:    SomaTests
  Finished:    SomaTests (ID = '3f9a1c7e')
=== TEST EXECUTION SUMMARY ===
   SomaTests  Total: 3, Errors: 0, Failed: 0, Skipped: 0, Not Run: 0, Time: 0,074s
```

## PrecoTests.cs

```csharp
#:package xunit.v3

using Xunit;

public class Calculo
{
    [Fact]
    public void DobroDeQuatro() => Assert.Equal(8, 4 * 2);

    [Fact]
    public void DobroErrado() => Assert.Equal(10, 4 * 2);
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4+bc682a7565 (64-bit .NET 11.0.1)
  Discovering: PrecoTests
  Discovered:  PrecoTests
  Starting:    PrecoTests
    Calculo.DobroErrado [FAIL]
      Assert.Equal() Failure: Values differ
      Expected: 10
      Actual:   8
      Stack Trace:
        PrecoTests.cs(11,0): at Calculo.DobroErrado()
        at System.Reflection.MethodBaseInvoker.InterpretedInvoke_Method(Object obj, IntPtr* args)
  Finished:    PrecoTests (ID = '3f9a1c7e')
=== TEST EXECUTION SUMMARY ===
   PrecoTests  Total: 2, Errors: 0, Failed: 1, Skipped: 0, Not Run: 0, Time: 0,074s
```
