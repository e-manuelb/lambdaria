+++
title = "Quando dois valores são o mesmo"
npc = "Mestra Irene Facetas"
hello = [
  "Duas fichas com os mesmos dados. São a mesma ficha? Depende de quem você perguntar.",
  "Aqui você escolhe a resposta: pelo endereço ou pelo conteúdo. E depois não mexe na chave.",
]
after = "Bom. Dados com igualdade por valor viram `record`, o obrigatório é `required` e a chave não muda."

[techniques.records-for-value-data]
name = "record para dados com igualdade por valor"
desc = "Um `record` compara campo a campo e gera `ToString` e `with`. Use quando o conteúdo, e não o objeto, é a identidade."

[techniques.required-instead-of-half-built-object]
name = "required em vez de objeto pela metade"
desc = "Marque com `required` o que o objeto precisa para fazer sentido. O compilador recusa a criação incompleta."

[techniques.never-mutate-a-dictionary-key]
name = "Nunca mude a chave de um dicionário"
desc = "O dicionário acha a chave pelo hash. Se o conteúdo muda depois de inserir, a busca falha. Use chaves imutáveis."
+++

# record

- Um `record` compara por valor.
- `with` cria uma cópia alterada.
- Ele sabe se mostrar.

## ideia.md

```md

# record
- `record Ficha(string Nome, int Nivel);` declara uma classe com propriedades só de leitura depois da criação, construtor e igualdade por valor.
- `==` e `Equals` comparam os dados, não os endereços.
- `ToString` lista as propriedades, ótimo para logs.
- A desconstrução separa o record em variáveis: `var (nome, nivel) = ficha;`.
- `ficha with { Nivel = 2 }` copia e troca só o que foi escrito.
- Compare com o Rust: `Lang`, em `crates/shared/src/lang.rs`, deriva `PartialEq`, `Eq` e `Hash`.
- Veja a documentação do .NET, "Records".
```

```notes
3 = "Uma `class` comum compararia os endereços."
6 = "O original não é tocado."
```

## Fichas.cs

```csharp
var a = new Ficha("Nina", 1);
var b = new Ficha("Nina", 1);
var c = a with { Nivel = 2 };
Console.WriteLine($"{a == b} {ReferenceEquals(a, b)}");
Console.WriteLine(c);
var (nome, nivel) = c;
Console.WriteLine($"{nome} {nivel}");

record Ficha(string Nome, int Nivel);
```

```output
True False
Ficha { Nome = Nina, Nivel = 2 }
Nina 2
```

```notes
4 = "Dados iguais, objetos diferentes."
5 = "O `ToString` é gerado."
```

# record struct e init

- `record struct` é um valor.
- `init` só vale na criação.
- `required` cobra o que falta.

## ideia.md

```md
# record struct e init
- `record struct` é um `record` que se copia como struct. Suas propriedades podem ser alteradas.
- `readonly record struct` é o mesmo, sem permitir alteração: a escolha comum para valores pequenos.
- `init` é um `set` que só vale durante a criação do objeto. Depois, é erro de compilação, CS8852.
- `required` em uma propriedade `init` obriga a preenchê-la: o objeto nasce completo ou não nasce.
- Imutável é mais fácil de compartilhar: ninguém muda o que você viu.
- Veja a documentação do .NET, "init keyword".
```

```notes
3 = "Comum em coordenadas, dinheiro e identificadores."
5 = "`init` abre a porta só na criação."
```

## Ponto.cs

```csharp
var origem = new Ponto(0, 0);
var passo = origem with { X = 3 };
var solto = new Cursor(1, 1);
var outro = solto;
outro.X = 7;
Console.WriteLine($"{origem.X} {passo.X} {solto.X} {outro.X}");

readonly record struct Ponto(int X, int Y);

record struct Cursor(int X, int Y);
```

```output
0 3 1 7
```

```notes
2 = "Cópia alterada, o original fica."
5 = "`record struct` comum permite alterar."
```

## Placa.cs

```csharp
var placa = new Placa { Codigo = "K7" };
placa.Codigo = "M2";

class Placa
{
    public required string Codigo { get; init; }
}
```

```output
Placa.cs(2,1): error CS8852: Init-only property or indexer 'Placa.Codigo' can only be assigned in an object initializer, or on 'this' or 'base' in an instance constructor or an 'init' accessor.
```

```notes
2 = "Depois de criado, `init` não aceita escrita."
6 = "Obrigatório e fixo."
```

# Equals e GetHashCode

- `==` em classe compara endereços.
- Igualdade própria pede os dois.
- `IEquatable<T>` deixa claro.

## ideia.md

```md
# Equals e GetHashCode
- Numa `class`, `==` e `Equals` comparam referências, a menos que você diga outra coisa.
- Ao redefinir `Equals`, redefina `GetHashCode` junto: objetos iguais precisam ter o mesmo hash. O compilador avisa com CS0659.
- O hash só escolhe a gaveta. `Equals` confirma dentro dela.
- Valores diferentes podem ter o mesmo hash, mas valores iguais nunca podem ter hashes diferentes.
- `IEquatable<T>` oferece um `Equals` tipado, sem conversão.
- Um `record` já traz tudo isso pronto.
- Veja a documentação do .NET, "Equality comparisons".
```

```notes
3 = "A coleção confia nesse par."
4 = "Primeiro a gaveta, depois a comparação."
```

## Selos.cs

```csharp
var a = new Selo("BR");
var b = new Selo("BR");
Console.WriteLine($"{a == b} {a.Equals(b)}");
var vistos = new HashSet<Selo> { a };
Console.WriteLine(vistos.Contains(b));

class Selo(string pais) : IEquatable<Selo>
{
    public string Pais { get; } = pais;
    public bool Equals(Selo? outro) => outro is not null && outro.Pais == Pais;
    public override bool Equals(object? obj) => Equals(obj as Selo);
    public override int GetHashCode() => Pais.GetHashCode();
}
```

```output
False True
True
```

```notes
3 = "`==` continua comparando endereços: não foi redefinido."
5 = "O conjunto usa o hash e o `Equals`."
```

## armadilha-cupom.cs

{{quiz:c3-trap-1}}

## incidente-pedidos.log

{{quiz:c3-incident-1}}

# Chaves que mudam

- O hash é calculado na inserção.
- Mudar o dado perde a chave.
- Chave deve ser imutável.

## ideia.md

```md

# Chaves que mudam
- Ao inserir, o `Dictionary` ou o `HashSet` calcula o hash da chave e guarda na gaveta correspondente.
- Se um campo usado no hash mudar depois, a busca procura em outra gaveta.
- O item continua lá, contado em `Count`, mas não é achado.
- Um `record` com `set` também sofre: o hash vem dos campos atuais.
- Use chaves imutáveis: `string`, números, `readonly record struct`.
- Se precisar mudar, remova, altere e insira de novo.
- Veja a documentação do .NET, sobre `Dictionary<TKey,TValue>`.
```

```notes
4 = "Sumido para a busca, presente na coleção."
7 = "A ordem importa: primeiro tirar."
```

## Chave.cs

```csharp
var sala = new Sala { Numero = 1 };
var ocupadas = new HashSet<Sala> { sala };
sala.Numero = 2;
Console.WriteLine(ocupadas.Contains(sala));
Console.WriteLine(ocupadas.Count);

record Sala
{
    public int Numero { get; set; }
}
```

```output
False
1
```

```notes
3 = "O hash mudou depois de guardado."
4 = "A busca vai para a gaveta errada."
```

## incidente-reserva.log

{{quiz:c4-incident-1}}

# Extra: coleções dentro

- Um campo lista compara o endereço.
- `EqualityComparer<T>.Create` monta um.
- O dicionário aceita o seu.

## ideia.md

```md

# Coleções dentro
- A igualdade de um `record` compara cada campo com o comparador padrão do tipo do campo.
- Para uma `List<T>`, esse padrão é a referência: listas com os mesmos itens são "diferentes".
- Para comparar os itens, use `SequenceEqual` ou redefina `Equals` e `GetHashCode` no record.
- `EqualityComparer<T>.Create(igual, hash)` cria um comparador a partir de duas funções e pode ir para um `HashSet` ou `Dictionary`.
- `ToList()` cria uma lista nova com os mesmos itens.
- Veja a documentação do .NET, "EqualityComparer<T>".
```

```notes
3 = "Mesmo conteúdo, objetos diferentes."
5 = "O comparador é escolhido por quem usa a coleção."
```

## Turmas.cs

```csharp
var a = new Turma("A", new List<string> { "Bia" });
var b = new Turma("A", new List<string> { "Bia" });
Console.WriteLine($"{a == b} {a.Alunos.SequenceEqual(b.Alunos)}");

var porNome = EqualityComparer<Turma>.Create(
    (x, y) => x!.Nome == y!.Nome,
    t => t.Nome.GetHashCode());
var turmas = new HashSet<Turma>(porNome) { a, b };
Console.WriteLine(turmas.Count);

record Turma(string Nome, List<string> Alunos);
```

```output
False True
1
```

```notes
3 = "O record compara as duas listas por referência."
6 = "O `!` aqui é seguro: o conjunto não recebe `null` neste exemplo."
```

## incidente-cache.log

{{quiz:c5-incident-1}}
