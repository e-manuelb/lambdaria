+++
title = "Genéricos"
npc = "Mestre Caio Molde"
hello = [
  "Um molde serve a muitos tipos sem esquecer qual é qual.",
  "Peça ao tipo só o que o código usa. O resto é amarra.",
]
after = "Bom. Um método no lugar de três cópias, a menor restrição que funciona e a visão de leitura quando só se lê."

[techniques.csharp-type-parameter-over-object]
name = "Parâmetro de tipo no lugar de object"
desc = "`T` guarda o tipo de verdade, sem conversões e sem caixa para valores."

[techniques.csharp-smallest-constraint-that-works]
name = "A menor restrição que funciona"
desc = "Restrinja só o que o corpo do método usa."

[techniques.csharp-ask-for-the-read-only-view]
name = "Peça a visão de leitura"
desc = "Para só ler, peça `IEnumerable<T>` ou `IReadOnlyList<T>`, que aceitam listas de tipos derivados."

[techniques.csharp-generic-math-over-copied-overloads]
name = "Matemática genérica em vez de cópias"
desc = "Um método com `INumber<T>` substitui as sobrecargas iguais para cada tipo numérico."
+++

# Tipos e métodos genéricos

- `T` é um tipo a preencher.
- O compilador deduz `T`.
- `default` é o valor zero de `T`.

## ideia.md

```md
# Tipos e métodos genéricos
- `class Pilha<T>` e `Trocar<T>(...)` deixam o tipo em aberto até o uso.
- `new Pilha<int>()` cria uma pilha só de inteiros, sem conversões; `Pilha<int>` e `Pilha<string>` são tipos diferentes.
- Num método, o compilador deduz `T` pelos argumentos, e pode-se escrever `Metodo<long>(5)` para escolher.
- `default(T)` é `0` para números, `false` para `bool` e `null` para referências.
- Um método que devolve `default` pode confundir ausência com um valor de verdade.
- Veja a documentação do .NET, "Generic type parameters".
```

```notes
4 = "Na chamada, o tipo do argumento preenche `T`."
```

## Pilha.cs

```csharp
var pratos = new Pilha<string>();
pratos.Por("fundo");
pratos.Por("raso");
Console.WriteLine(pratos.Tirar());

class Pilha<T>
{
    private readonly List<T> _itens = [];

    public void Por(T item) => _itens.Add(item);

    public T Tirar()
    {
        var topo = _itens[^1];
        _itens.RemoveAt(_itens.Count - 1);
        return topo;
    }
}
```

```output
raso
```

```notes
1 = "Aqui `T` é `string`."
14 = "`^1` é o último item."
```

## Padrao.cs

```csharp
Mostrar<int>();
Mostrar<bool>();
Mostrar<string>();

static void Mostrar<T>() => Console.WriteLine($"[{default(T)}]");
```

```output
[0]
[False]
[]
```

```notes
3 = "Um `null` aparece vazio no texto."
```

## incidente-sensor.log

{{quiz:c1-incident-1}}

# Restrições

- `where` diz o que `T` sabe fazer.
- Sem restrição, `T` é só um `object`.
- Cada restrição abre operações.

## ideia.md

```md
# Restrições
- `where T : IComparable<T>` exige uma interface; uma classe base também vale.
- `where T : class` aceita tipos de referência; `struct`, só tipos de valor não anuláveis; `notnull`, tipos que não são anuláveis.
- `where T : new()` exige um construtor público sem parâmetros e permite `new T()`. Vem por último.
- Um tipo errado é apontado na compilação. Na nulidade, `string?` em `class` ou `notnull`, e `int?` em `notnull`, só geram aviso (CS8634, CS8714): o programa ainda compila e roda.
- Veja a documentação do .NET, "Constraints on type parameters".
- Compare na trilha Rust: o mestre "Genéricos e traits" diz o que `T` precisa saber fazer com trait bounds.
```

```notes
2 = "Sem `where`, só os membros de `object` existem."
```

## Maior.cs

```csharp
Console.WriteLine(Maior(3, 9));
Console.WriteLine(Maior("kiwi", "figo"));

static T Maior<T>(T a, T b) where T : IComparable<T> =>
    a.CompareTo(b) >= 0 ? a : b;
```

```output
9
kiwi
```

```notes
4 = "A restrição libera o `CompareTo`."
```

## SemRestricao.cs

```csharp
static T Maior<T>(T a, T b) => a > b ? a : b;

Console.WriteLine(Maior(3, 9));
```

```output
SemRestricao.cs(1,32): error CS0019: Operator '>' cannot be applied to operands of type 'T' and 'T'
```

```notes
1 = "Qualquer `T` poderia chegar, então não há `>`."
```

# Variância

- Uma lista de gatos não é uma lista de animais.
- Só para ler, a visão aceita o derivado.
- Só para receber, vale o contrário.

## ideia.md

```md
# Variância
- `List<Gato>` não é uma `List<Animal>`: a lista aceita escrita.
- `IEnumerable<out T>` e `IReadOnlyList<out T>` só entregam itens, então uma lista de gatos serve onde se pede uma de animais.
- `Action<in T>` só recebe: uma ação que trata qualquer animal serve como ação de gatos.
- `out` marca o que sai; `in`, o que entra.
- A variância vale para tipos de referência.
- Veja a documentação do .NET, "Covariance and contravariance in generics".
```

```notes
2 = "Se valesse, alguém poria um cão entre os gatos."
```

## Abrigo.cs

```csharp
List<Gato> gatos = [new("Mia"), new("Tom")];
IEnumerable<Animal> animais = gatos;
Action<Animal> chamar = a => Console.WriteLine(a.Nome);
Action<Gato> chamarGato = chamar;
Console.WriteLine(animais.Count());
chamarGato(gatos[0]);

record Animal(string Nome);

record Gato(string Nome) : Animal(Nome);
```

```output
2
Mia
```

```notes
2 = "Só leitura: seguro."
4 = "Quem trata animais trata gatos."
```

## armadilha-pagamentos.cs

{{quiz:c3-trap-1}}

# Matemática genérica

- Interfaces podem exigir membros estáticos.
- `INumber<T>` abre contas em `T`.
- Um método vale por várias cópias.

## ideia.md

```md
# Matemática genérica
- Um membro `static abstract` numa interface é cumprido por um membro estático de cada tipo.
- Um genérico restrito a ela escreve `T.Membro`.
- `INumber<T>`, de `System.Numerics`, dá `+`, `-`, `*`, `/`, comparação e `T.Zero`.
- Um literal `int` não vira `T` sozinho: use `T.CreateChecked(valor)`.
- Assim uma soma serve a `int`, `decimal` e `double`.
- Veja a documentação do .NET, "Generic math".
```

```notes
3 = "`T.Nome` chama o membro do próprio tipo."
```

## Soma.cs

```csharp
using System.Numerics;

Console.WriteLine(Somar([1, 2, 3]));
Console.WriteLine(Somar([1.5, 2.5]));

static T Somar<T>(T[] valores) where T : INumber<T>
{
    var soma = T.Zero;
    foreach (var valor in valores)
    {
        soma += valor;
    }
    return soma;
}
```

```output
6
4
```

```notes
8 = "Zero do tipo certo."
```

## Unidade.cs

```csharp
Console.WriteLine(Rotulo<Metro>(3));
Console.WriteLine(Rotulo<Litro>(2));

static string Rotulo<T>(int n) where T : IUnidade => $"{n} {T.Sigla}";

interface IUnidade
{
    static abstract string Sigla { get; }
}

class Metro : IUnidade
{
    public static string Sigla => "m";
}

class Litro : IUnidade
{
    public static string Sigla => "L";
}
```

```output
3 m
2 L
```

```notes
8 = "Cada tipo tem de ter a sua."
```

## incidente-totais.log

{{quiz:c4-incident-1}}

# Extra: genérico ou interface

- Tipos de valor ganham código próprio.
- Referências dividem o mesmo código.
- Interface basta para misturar tipos.

## ideia.md

```md
# Extra: genérico ou interface
- O runtime gera código separado para cada tipo de valor, e um só para todas as referências.
- Por isso uma `List<int>` guarda os números sem caixa.
- Uma variável do tipo da interface aceita tipos diferentes na mesma lista.
- Um genérico mantém o tipo exato: entra um `Cafe`, sai um `Cafe`.
- Se o método só usa o comportamento e não devolve o item, a interface basta.
- `ReferenceEquals(a, b)` recebe dois `object` e pergunta se são o mesmo objeto.
- Veja a documentação do .NET, "Generics in the runtime".
```

```notes
2 = "Para valores, o código é especializado, sem caixa."
```

## Bebidas.cs

```csharp
IBebida[] mesa = [new Cafe(), new Suco()];
foreach (var bebida in mesa)
{
    Servir(bebida);
}

static void Servir(IBebida bebida) => Console.WriteLine(bebida.Nome);

interface IBebida
{
    string Nome { get; }
}

class Cafe : IBebida
{
    public string Nome => "cafe";
}

class Suco : IBebida
{
    public string Nome => "suco";
}
```

```output
cafe
suco
```

```notes
1 = "Tipos diferentes, uma lista."
7 = "Sem `T`: não devolve nada."
```

## incidente-cache.log

{{quiz:c5-incident-1}}
