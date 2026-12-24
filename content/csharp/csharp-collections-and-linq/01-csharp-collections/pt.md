+++
title = "Coleções e seus contratos"
npc = "Mestra Dalva Estante"
hello = [
  "Cada coleção faz uma promessa. Algumas guardam ordem, outras só guardam rápido.",
  "Quem cobra o que não foi prometido descobre isso em produção.",
]
after = "Bom. Escolha pela promessa, reserve o tamanho quando souber e nunca confie em ordem de gaveta."

[techniques.csharp-size-the-list-up-front]
name = "Tamanho da lista já na criação"
desc = "Se você sabe quantos itens virão, peça o espaço de uma vez e evite cópias no caminho."

[techniques.csharp-one-lookup-with-try-get-value]
name = "Uma busca só com TryGetValue"
desc = "Pergunte e pegue o valor na mesma operação, sem `ContainsKey` seguido do índice."

[techniques.csharp-comparer-in-the-constructor]
name = "Comparador no construtor"
desc = "Diga uma vez, ao criar o dicionário ou conjunto, quando duas chaves são a mesma."

[techniques.csharp-order-before-you-show]
name = "Ordene antes de mostrar"
desc = "A ordem de um `Dictionary` não é promessa. Ordene a saída ou use um tipo que guarda ordem."

[techniques.csharp-frozen-for-read-mostly-data]
name = "Congele o que só se lê"
desc = "Dado lido muitas vezes e nunca alterado combina com uma coleção congelada."
+++

# Arrays e listas

- Um array tem tamanho fixo.
- A lista cresce quando enche.
- `Count` e `Capacity` são coisas diferentes.

## ideia.md

```md
# Arrays e listas
- Um array `int[]` nasce com um tamanho e não muda.
- Uma `List<T>` guarda os itens num array por dentro: `Count` conta os itens, `Capacity` é o espaço reservado.
- Quando o espaço acaba, ela cria um array maior e copia tudo. Hoje o tamanho dobra.
- `[1, 2, 3]` é uma expressão de coleção; `..` espalha os itens de outra coleção dentro dela.
- No C# 15, `with(capacity: n)` como primeiro elemento reserva o espaço.
- Veja a documentação do .NET, "Collection expressions".
```

```notes
3 = "`Count` é o que existe; `Capacity` é o que cabe."
```

## Crescimento.cs

```csharp
var pontos = new List<int>();
for (int i = 1; i <= 9; i++)
{
    pontos.Add(i);
    if (i is 1 or 5 or 9)
    {
        Console.WriteLine($"{pontos.Count} {pontos.Capacity}");
    }
}
```

```output
1 4
5 8
9 16
```

```notes
4 = "Algumas chamadas copiam o array inteiro."
```

## Reserva.cs

```csharp
int[] manha = [1, 2];
List<int> dia = [with(capacity: 20), .. manha, 3];
Console.WriteLine($"{dia.Count} {dia.Capacity}");
```

```output
3 20
```

```notes
2 = "Espaço para 20, com 3 itens dentro."
```

# Dicionários

- `TryGetValue` busca uma vez só.
- O comparador diz quando chaves são iguais.
- A ordem não é promessa.

## ideia.md

```md
# Dicionários
- `d[chave] = v` cria ou troca. Ler `d[chave]` sem a chave lança `KeyNotFoundException`.
- `TryGetValue` responde `true` ou `false` e entrega o valor no `out`.
- `TryAdd` só grava se a chave não existe. `Keys` lista as chaves.
- Por padrão, `"Uva"` e `"uva"` são chaves diferentes. `StringComparer.OrdinalIgnoreCase` no construtor muda isso.
- A ordem do `foreach` não faz parte do contrato: ordene com `OrderBy` antes de mostrar.
- Veja a documentação do .NET, "Dictionary<TKey,TValue> class".
```

```notes
2 = "Ler uma chave ausente lança; escrever nela cria a entrada."
```

## Estoque.cs

```csharp
var estoque = new Dictionary<string, int> { ["uva"] = 8, ["kiwi"] = 3 };
if (estoque.TryGetValue("uva", out var caixas))
{
    Console.WriteLine($"uva: {caixas}");
}
Console.WriteLine(estoque.TryGetValue("figo", out _));
foreach (var par in estoque.OrderBy(p => p.Key))
{
    Console.WriteLine($"{par.Key}={par.Value}");
}
```

```output
uva: 8
False
kiwi=3
uva=8
```

```notes
2 = "Uma busca: a resposta e o valor."
7 = "Ordem escolhida pelo código, não pela coleção."
```

## Cores.cs

```csharp
var exato = new Dictionary<string, int> { ["Azul"] = 1 };
var solto = new Dictionary<string, int>(StringComparer.OrdinalIgnoreCase) { ["Azul"] = 1 };
Console.WriteLine(exato.ContainsKey("azul"));
Console.WriteLine(solto.ContainsKey("azul"));
```

```output
False
True
```

```notes
2 = "A regra vale para toda operação deste dicionário."
```

## incidente-chaves.log

{{quiz:c2-incident-1}}

# Outras coleções

- O conjunto não repete.
- Fila, pilha e prioridade decidem quem sai.
- Alguns tipos guardam ordem.

## ideia.md

```md
# Outras coleções
- `HashSet<T>` guarda itens sem repetir; `Add` devolve `false` se o item já está lá e `Remove` o tira.
- `Queue<T>`: sai primeiro quem entrou primeiro.
- `Stack<T>`: sai primeiro quem entrou por último.
- `PriorityQueue<TElement, TPriority>`: sai o de menor prioridade; empates não têm ordem garantida.
- `SortedDictionary` percorre pela ordem das chaves.
- `OrderedDictionary<TKey, TValue>` percorre pela ordem de inserção.
- Veja a documentação do .NET, "Collections".
- A mesma ideia no Rust do Lambdaria: `crates/shared/src/progress.rs` usa `BTreeMap` e `BTreeSet` para percorrer em ordem fixa.
```

```notes
2 = "`Add` responde se o item era novo."
```

## Filas.cs

```csharp
var fila = new Queue<string>(["Ana", "Rui"]);
var pilha = new Stack<string>(["Ana", "Rui"]);
Console.WriteLine($"{fila.Dequeue()} {pilha.Pop()}");
```

```output
Ana Rui
```

```notes
3 = "Mesma entrada, saídas opostas."
```

## Urgencia.cs

```csharp
var chamados = new PriorityQueue<string, int>();
chamados.Enqueue("trocar lampada", 5);
chamados.Enqueue("cano estourado", 1);
Console.WriteLine(chamados.Dequeue());
```

```output
cano estourado
```

```notes
3 = "Número menor, mais urgente."
```

## incidente-recepcao.log

{{quiz:c3-incident-1}}

## incidente-relatorio.log

{{quiz:c3-incident-2}}

# Mudar e congelar

- Não mude a lista que você percorre.
- `RemoveAll` remove com segurança.
- Coleções congeladas e imutáveis não mudam.

## ideia.md

```md
# Mudar e congelar
- Adicionar ou remover numa `List<T>` durante um `foreach` sobre ela lança `InvalidOperationException`.
- Para remover por condição, use `RemoveAll`, ou percorra uma cópia.
- `FrozenDictionary` é montado uma vez, com leitura rápida, e não aceita mudança. Vem de `ToFrozenDictionary()`.
- `ImmutableList<T>` nunca muda: `Add` devolve outra lista.
- Use para dados lidos por muitos e mudados por ninguém.
- Veja a documentação do .NET, "System.Collections.Frozen namespace".
```

```notes
2 = "O erro aparece no passo seguinte do `foreach`."
```

## Carrinho.cs

```csharp
var carrinho = new List<string> { "pao", "leite" };
try
{
    foreach (var item in carrinho)
    {
        carrinho.Add(item + " extra");
    }
}
catch (InvalidOperationException)
{
    Console.WriteLine("lista alterada no meio do laço");
}
carrinho.RemoveAll(item => item.EndsWith("extra"));
Console.WriteLine(carrinho.Count);
```

```output
lista alterada no meio do laço
2
```

```notes
6 = "A primeira volta muda; a segunda falha."
```

## Tabela.cs

```csharp
using System.Collections.Frozen;
using System.Collections.Immutable;

var ufs = new Dictionary<string, string> { ["PE"] = "Recife" }.ToFrozenDictionary();
var dias = ImmutableList.Create("seg");
var mais = dias.Add("ter");
Console.WriteLine($"{ufs["PE"]} {dias.Count} {mais.Count}");
```

```output
Recife 1 2
```

```notes
6 = "A lista original continua igual."
```

## armadilha-precos.cs

{{quiz:c4-trap-1}}

## armadilha-lista.cs

{{quiz:c4-trap-2}}

# Extra: por dentro do dicionário

- O hash escolhe o balde.
- `Equals` confirma a chave.
- Hash ruim deixa tudo lento.

## ideia.md

```md
# Extra: por dentro do dicionário
- Um `Dictionary` ou `HashSet` divide as chaves em baldes pelo número de `GetHashCode`.
- Na busca, só o balde certo é examinado, e `Equals` confirma a chave.
- Se muitas chaves têm o mesmo hash, a busca compara uma por uma. O resultado continua certo, mas lento.
- Chaves iguais para `Equals` precisam ter o mesmo hash.
- Monte o hash com os mesmos campos da igualdade, com `HashCode.Combine`. Um `record` já faz isso.
- Veja a documentação do .NET, sobre `GetHashCode`.
```

```notes
4 = "Muitas chaves no mesmo balde viram uma fila."
```

## Baldes.cs

```csharp
var bom = new Contador(n => n);
var ruim = new Contador(n => 7);
foreach (var comparador in new[] { bom, ruim })
{
    var conjunto = new HashSet<int>(comparador);
    for (int i = 0; i < 100; i++)
    {
        conjunto.Add(i);
    }
    Console.WriteLine(comparador.Comparacoes);
}

class Contador(Func<int, int> hash) : IEqualityComparer<int>
{
    public int Comparacoes { get; private set; }

    public bool Equals(int x, int y)
    {
        Comparacoes++;
        return x == y;
    }

    public int GetHashCode(int n) => hash(n);
}
```

```output
0
4950
```

```notes
2 = "Todo número cai no mesmo balde."
```

## incidente-importacao.log

{{quiz:c5-incident-1}}
