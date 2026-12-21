+++
title = "Olá"
npc = "Mestre Carlos"
hello = ["Vamos rodar C#."]
after = "Agora você roda C#."
+++

# Programas em C#

- Cada exemplo roda no .NET fixado.

## Ola.cs

```csharp
var nome = "Lambdaria";
Console.WriteLine($"Olá, {nome}!");
Console.WriteLine($"{nome.Length} letras");
```

```output
Olá, Lambdaria!
9 letras
```

## Pane.cs

```csharp
static int Pegar(int[] itens, int i) => itens[i];

var itens = new[] { 1, 2, 3 };
Console.WriteLine("antes");
Console.WriteLine(Pegar(itens, 5));
```

```output
antes
Unhandled exception. System.IndexOutOfRangeException: Index was outside the bounds of the array.
   at Program.<<Main>$>g__Pegar|0_0(Int32[] itens, Int32 i) in /tmp/demo/Pane.cs:line 1
   at Program.<Main>$(String[] args) in /tmp/demo/Pane.cs:line 5
```

## Erro.cs

```csharp
Console.WriteLine(Preco);
```

```output
Erro.cs(1,19): error CS0103: The name 'Preco' does not exist in the current context
```

## Formato.cs

```csharp
using System.Globalization;

var valor = 1234.56;
Console.WriteLine(valor.ToString("N2", new CultureInfo("pt-BR")));
Console.WriteLine(valor.ToString("N2", new CultureInfo("en-US")));
```

```output
1.234,56
1,234.56
```
