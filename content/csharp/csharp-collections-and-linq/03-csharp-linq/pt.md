+++
title = "LINQ"
npc = "Mestra Nilza Peneira"
hello = [
  "Uma consulta é uma receita, não o prato pronto.",
  "Pergunte sempre quando ela roda, quantas vezes e onde.",
]
after = "Bom. Guarde o resultado quando for usar de novo, agrupe em vez de contar à mão e saiba onde a consulta roda."

[techniques.csharp-materialize-before-reusing]
name = "Guarde antes de reusar"
desc = "Se a consulta vai ser percorrida mais de uma vez, gere a lista uma vez com `ToList` e use a lista."

[techniques.csharp-group-instead-of-hand-loops]
name = "Agrupe, não conte à mão"
desc = "`GroupBy`, `CountBy` e `AggregateBy` fazem numa passada o que laços montados à mão fazem com mais erros."

[techniques.csharp-know-where-the-query-runs]
name = "Saiba onde a consulta roda"
desc = "`IQueryable` entrega a consulta a um provedor; `IEnumerable` roda no seu processo."
+++

# Filtrar e transformar

- Cada operador recebe uma sequência e devolve outra.
- A consulta se lê de cima para baixo.
- Alguns operadores devolvem um valor só.

## ideia.md

```md
# Filtrar e transformar
- LINQ são métodos sobre `IEnumerable<T>`, como `Where`, `Select` e `OrderBy`, que recebem lambdas.
- `Where` filtra, `Select` transforma, `OrderBy` e `OrderByDescending` ordenam, `Take(n)` pega os primeiros `n`.
- `First` lança se nada serve; `FirstOrDefault` devolve o padrão do tipo, ou o valor que você passar.
- `Any` responde se existe algum; `Sum` soma; `DefaultIfEmpty` põe um padrão numa sequência vazia.
- Veja a documentação do .NET, \"Language Integrated Query (LINQ)\".
```

```notes
2 = "Cada operador é um método; a lambda diz o critério."
```

## Filtro.cs

```csharp
int[] idades = [31, 15, 42, 18];
var adultos = idades.Where(i => i >= 18).OrderBy(i => i).Select(i => $"#{i}");
Console.WriteLine(string.Join(" ", adultos));
```

```output
#18 #31 #42
```

```notes
2 = "Filtra, ordena e formata, nesta ordem."
```

## Busca.cs

```csharp
string[] equipe = ["Ana", "Rui"];
Console.WriteLine(equipe.First(n => n.StartsWith('R')));
Console.WriteLine(equipe.FirstOrDefault(n => n.StartsWith('Z')) ?? "ninguem");
Console.WriteLine(equipe.Any(n => n.Length > 5));
Console.WriteLine(equipe.Sum(n => n.Length));
```

```output
Rui
ninguem
False
6
```

```notes
3 = "Sem resultado, `string` vira `null`."
```

# Execução adiada

- Montar a consulta não a executa.
- Cada leitura roda tudo de novo.
- `ToList` tira uma foto.

## ideia.md

```md
# Execução adiada
- `Where` e `Select` só guardam a receita. Os elementos passam quando alguém percorre a consulta.
- `foreach`, `Count`, `Sum`, `Max` ou `ToList` percorrem. Cada um deles começa do início.
- A consulta lê a origem como ela está na hora de percorrer, não na hora em que foi escrita.
- `ToList` e `ToArray` guardam o resultado numa coleção nova, calculado uma vez.
- `ElementAt(i)` numa consulta percorre até a posição `i`.
```

```notes
3 = "Percorrer é o que dispara a consulta."
```

## Adiada.cs

```csharp
int[] pacotes = [1, 2, 3];
var etiquetas = pacotes.Select(p =>
{
    Console.WriteLine($"imprimindo {p}");
    return p * 10;
});
Console.WriteLine("consulta pronta");
foreach (var etiqueta in etiquetas.Take(2))
{
    Console.WriteLine($"recebi {etiqueta}");
}
```

```output
consulta pronta
imprimindo 1
recebi 10
imprimindo 2
recebi 20
```

```notes
7 = "Até aqui nada foi impresso pela lambda."
8 = "Um elemento por vez, e só os dois pedidos."
```

## Foto.cs

```csharp
var precos = new List<int> { 3, 8 };
var viva = precos.Where(p => p > 5);
var foto = precos.Where(p => p > 5).ToList();
precos.Add(9);
Console.WriteLine($"{viva.Count()} {foto.Count}");
```

```output
2 1
```

```notes
3 = "`ToList` executa agora."
5 = "A consulta viva vê o 9."
```

## armadilha-cotacao.cs

{{quiz:c2-trap-1}}

## incidente-fila.log

{{quiz:c2-incident-1}}

## incidente-avisos.log

{{quiz:c2-incident-2}}

# Agrupar e juntar

- Um grupo tem uma chave e itens.
- Há formas de contar e somar por chave.
- Junções casam duas sequências.

## ideia.md

```md
# Agrupar e juntar
- `GroupBy` entrega grupos, cada um com `Key` e os itens, na ordem em que as chaves aparecem.
- `CountBy` e `AggregateBy` (.NET 9) devolvem pares de chave e total, sem montar os grupos.
- `Join` só mantém os pares que casam; `LeftJoin` (.NET 10) mantém todo o lado esquerdo; `FullJoin` (.NET 11) mantém os dois.
- O lado que falta vem como o padrão do tipo.
- `ToDictionary` guarda por chave; `Chunk(n)` corta em blocos de até `n`.
- Veja a documentação do .NET, \"Standard query operators overview\".
```

```notes
3 = "Contar por chave dispensa um dicionário montado à mão."
```

## Grupos.cs

```csharp
(string Item, int Preco)[] vendas = [("cha", 3), ("torta", 5), ("cha", 4)];
foreach (var grupo in vendas.GroupBy(v => v.Item))
{
    Console.WriteLine($"{grupo.Key}: {grupo.Count()}");
}
var totais = vendas.AggregateBy(v => v.Item, 0, (soma, v) => soma + v.Preco).ToDictionary();
Console.WriteLine($"{totais["cha"]} {totais["torta"]}");
var quantos = vendas.CountBy(v => v.Item).ToDictionary();
Console.WriteLine($"{quantos["cha"]} {vendas.Chunk(2).Count()}");
```

```output
cha: 2
torta: 1
7 5
2 2
```

```notes
6 = "Soma por chave, partindo de 0."
9 = "Três vendas em blocos de 2 dão dois blocos."
```

## Juncoes.cs

```csharp
(int Id, string Nome)[] pessoas = [(1, "Ana"), (2, "Rui")];
(int Dono, string Pet)[] pets = [(1, "Mia"), (3, "Rex")];
var casados = pessoas.Join(pets, p => p.Id, x => x.Dono, (p, x) => $"{p.Nome}+{x.Pet}");
var esquerda = pessoas.LeftJoin(pets, p => p.Id, x => x.Dono, (p, x) => $"{p.Nome}+{x.Pet ?? "-"}");
var todos = pessoas.FullJoin(pets, p => p.Id, x => x.Dono, (p, x) => $"{p.Nome ?? "-"}+{x.Pet ?? "-"}");
Console.WriteLine(string.Join(" ", casados));
Console.WriteLine(string.Join(" ", esquerda));
Console.WriteLine(string.Join(" ", todos));
```

```output
Ana+Mia
Ana+Mia Rui+-
Ana+Mia Rui+- -+Rex
```

```notes
4 = "Rui não tem pet e continua na lista."
```

# Onde a consulta roda

- `IEnumerable` executa a lambda aqui.
- `IQueryable` guarda a consulta como dados.
- Às vezes um `foreach` diz melhor.

## ideia.md

```md
# Onde a consulta roda
- Sobre `IEnumerable<T>`, a lambda é código que roda no seu processo, item a item.
- Sobre `IQueryable<T>`, a lambda vira uma árvore de expressão, que um provedor traduz, por exemplo para SQL no EF Core.
- Uma lambda com bloco `{ }` não pode virar árvore.
- Depois de `AsEnumerable` ou `ToList`, o resto da consulta roda em memória.
- Se o laço precisa parar no meio e fazer várias coisas, um `foreach` pode ser mais claro.
- A mesma ideia de cadeia sem SQL no Lambdaria: os iteradores em `crates/content/src/check.rs`, e no Java o mestre \"lambdas-and-streams\".
```

```notes
3 = "A árvore é dado: o provedor a lê."
```

## Arvore.cs

```csharp
int[] estoque = [2, 7, 9];
var aqui = estoque.Where(n => n > 5);
var fora = estoque.AsQueryable().Where(n => n > 5);
Console.WriteLine(aqui is IQueryable<int>);
Console.WriteLine(fora.Expression);
```

```output
False
System.Int32[].Where(n => (n > 5))
```

```notes
5 = "A lambda aparece como texto: foi guardada como árvore."
```

## incidente-clientes.log

{{quiz:c4-incident-1}}

# Extra: sintaxe de consulta

- Existe uma forma com `from` e `select`.
- Ela vira chamadas de método.
- A maioria dos operadores puxa um item por vez.

## ideia.md

```md
# Extra: sintaxe de consulta
- `from x in xs where ... orderby ... select ...` é outra escrita para `Where`, `OrderBy` e `Select`.
- O compilador a traduz para chamadas de método, na mesma ordem das cláusulas.
- Nem todo operador tem palavra própria: `Count` e `First` continuam como métodos.
- No LINQ to Objects, operadores como `Where` e `Select` só puxam do anterior quando pedem o próximo item; `OrderBy` precisa ler todos antes. O mestre seguinte mostra como escrever um iterador, e o capítulo "Closures" dele mostra o que uma lambda guarda.
```

```notes
2 = "As duas formas dão o mesmo resultado."
```

## Sintaxe.cs

```csharp
string[] frutas = ["figo", "uva", "manga"];
var consulta =
    from f in frutas
    where f.Length > 3
    orderby f
    select f.ToUpperInvariant();
Console.WriteLine(string.Join(",", consulta));
```

```output
FIGO,MANGA
```

```notes
4 = "Vira um `Where`."
```
