+++
title = "O null que o compilador acompanha"
npc = "Mestre Otávio Prisma"
hello = [
  "O `null` é uma ausência disfarçada de referência. Aqui ela precisa se apresentar.",
  "O compilador avisa. Metade do ofício é ler o aviso; a outra metade é não calar o aviso à força.",
]
after = "Bom. Zero avisos, `?` onde pode faltar, conferência na entrada e `!` só com prova."

[techniques.zero-nullable-warnings]
name = "Zero avisos de nulidade"
desc = "Cada aviso é um `null` possível. Resolva todos e faça o build falhar com `<WarningsAsErrors>nullable</WarningsAsErrors>`."

[techniques.question-mark-on-absent-references]
name = "? em toda referência que pode faltar"
desc = "Se um valor pode não existir, declare `string?`. O tipo conta a verdade e o compilador cobra o tratamento."

[techniques.check-at-the-edge-trust-inside]
name = "Confira na borda, confie dentro"
desc = "JSON, banco e bibliotecas antigas podem entregar `null`. Confira ali, uma vez, e passe adiante tipos sem `?`."

[techniques.null-forgiving-only-with-proof]
name = "! só com prova"
desc = "`!` cala o aviso e não confere nada. Use só quando um comentário mostra por que o valor não é `null`."
+++

# Pode faltar ou não

- `string` promete um texto.
- `string?` aceita `null`.
- O compilador avisa quando a promessa falha.

## ideia.md

```md
# Pode faltar ou não
- Com o contexto de nulidade ligado, como nos programas de um arquivo, `string` diz "sempre há um texto" e `string?` diz "pode ser `null`".
- Usar um membro de algo que pode ser `null` gera o aviso CS8602.
- Guardar um valor que pode ser `null` numa variável `string` gera o aviso CS8600.
- O compilador segue o caminho do código: depois de um teste contra `null`, ele sabe que há valor.
- São avisos, não erros: o programa ainda é gerado, e o `null` chega em produção.
- Veja a documentação do .NET, "Nullable reference types".
```

```notes
3 = "Sem o `?`, a variável não deveria receber `null`."
7 = "Um aviso ignorado vira uma exceção depois."
```

## Aviso.cs

```csharp
string? apelido = Buscar("z");
Console.WriteLine(apelido.Length);

static string? Buscar(string chave) => chave == "a" ? "Aninha" : null;
```

```output
Aviso.cs(2,19): warning CS8602: Dereference of a possibly null reference.
```

```notes
2 = "Aqui o `apelido` pode ser `null`."
```

## Guardar.cs

```csharp
string fixo = Buscar("z");
Console.WriteLine(fixo);

static string? Buscar(string chave) => chave == "a" ? "Aninha" : null;
```

```output
Guardar.cs(1,15): warning CS8600: Converting null literal or possible null value to non-nullable type.
```

```notes
1 = "`fixo` prometeu um texto que talvez não venha."
```

## Teste.cs

```csharp
string? apelido = Buscar("a");
if (apelido is null)
{
    Console.WriteLine("sem apelido");
    return;
}
Console.WriteLine(apelido.Length);

static string? Buscar(string chave) => chave == "a" ? "Aninha" : null;
```

```output
6
```

```notes
2 = "Depois deste bloco o compilador sabe que há texto."
7 = "Sem aviso."
```

## incidente-envio.log

{{quiz:c1-incident-1}}

# Os operadores

- `?.` para quando há `null`.
- `??` dá um valor reserva.
- `!` só cala o aviso.

## ideia.md

```md

# Os operadores
- `a?.Length` vale `null` se `a` for `null`, em vez de lançar.
- `a ?? "x"` usa `"x"` quando `a` é `null`. `a ??= "x"` atribui só nesse caso.
- `is null` e `is not null` testam sem passar por operadores que a classe tenha redefinido.
- `a!` diz ao compilador "confie em mim". Nada é conferido ao rodar: se era `null`, a falha vem igual.
- Só use `!` com uma prova, e escreva a prova num comentário.
- Veja a documentação do .NET, "Resolve nullable warnings".
```

```notes
3 = "O lado direito só é calculado se o esquerdo for `null`."
5 = "O `!` não gera nenhuma instrução."
```

## Operadores.cs

```csharp
string? cidade = null;
Console.WriteLine(cidade?.Length ?? -1);
cidade ??= "Recife";
cidade ??= "Natal";
Console.WriteLine(cidade);
Console.WriteLine(cidade is not null);
```

```output
-1
Recife
True
```

```notes
2 = "Sem texto, não há comprimento: vem o reserva."
4 = "Já havia valor: nada muda."
```

## Calado.cs

```csharp
string? vazio = null;
try
{
    Console.WriteLine(vazio!.Length);
}
catch (NullReferenceException)
{
    Console.WriteLine("o ! nao protegeu");
}
```

```output
o ! nao protegeu
```

```notes
4 = "O aviso sumiu, o `null` continuou."
```

## armadilha-agenda.cs

{{quiz:c2-trap-1}}

# Objetos completos

- Um campo sem valor gera CS8618.
- `required` obriga quem cria.
- O construtor também resolve.

## ideia.md

```md
# Objetos completos
- Uma propriedade `string` que nenhum construtor preenche gera o aviso CS8618.
- Três saídas: um valor inicial, um construtor que recebe tudo, ou `required`.
- `required` obriga quem cria o objeto a definir a propriedade no inicializador `new() { ... }`. Esquecer é erro de compilação, CS9035.
- Se a ausência é normal, declare `string?` e trate.
- `""` como valor inicial cala o aviso, mas cria um objeto com um dado falso.
- Veja a documentação do .NET, "required modifier".
```

```notes
3 = "A conferência acontece na compilação."
6 = "Um texto vazio passa por válido."
```

## Incompleto.cs

```csharp
var leitor = new Leitor();
Console.WriteLine(leitor.Nome);

class Leitor
{
    public string Nome { get; set; }
}
```

```output
Incompleto.cs(6,19): warning CS8618: Non-nullable property 'Nome' must contain a non-null value when exiting constructor. Consider adding the 'required' modifier or declaring the property as nullable.
```

```notes
6 = "Ninguém garante um valor para `Nome`."
```

## Esquecido.cs

```csharp
var leitor = new Leitor();
Console.WriteLine(leitor.Nome);

class Leitor
{
    public required string Nome { get; set; }
}
```

```output
Esquecido.cs(1,18): error CS9035: Required member 'Leitor.Nome' must be set in the object initializer or attribute constructor.
```

```notes
1 = "Faltou o inicializador."
```

## Completo.cs

```csharp
var leitor = new Leitor { Nome = "Lia" };
var autor = new Autor("Rui");
Console.WriteLine($"{leitor.Nome} {autor.Nome} {autor.Site ?? "-"}");

class Leitor
{
    public required string Nome { get; set; }
}

class Autor(string nome)
{
    public string Nome { get; } = nome;
    public string? Site { get; set; }
}
```

```output
Lia Rui -
```

```notes
1 = "`required` satisfeito."
13 = "Site é opcional de verdade."
```

# Valores e ajudantes

- `int?` é um `Nullable<int>`.
- `HasValue` diz se há número.
- Atributos ensinam o compilador.

## ideia.md

```md

# Valores e ajudantes
- `int?` é a struct `Nullable<int>`: um número ou nada. `HasValue` informa, `Value` entrega e lança se estiver vazia.
- `??` e `GetValueOrDefault()` dão um reserva.
- Somar com um `int?` vazio resulta em vazio.
- Um método que devolve `bool` pode usar `[NotNullWhen(true)]` no parâmetro `out`: quando responde `true`, o valor não é `null`.
- `[MaybeNull]` diz que um retorno genérico pode ser `null`.
- Esses atributos vêm de `System.Diagnostics.CodeAnalysis`.
- Veja a documentação do .NET, "Attributes for null-state static analysis".
```

```notes
4 = "A ausência se espalha pela conta."
5 = "O compilador passa a confiar no `true`."
```

## Numeros.cs

```csharp
int? idade = null;
int? soma = idade + 1;
Console.WriteLine(soma.HasValue);
Console.WriteLine(idade.GetValueOrDefault());
Console.WriteLine(idade ?? 18);
idade = 30;
Console.WriteLine(idade.Value);
```

```output
False
0
18
30
```

```notes
2 = "Vazio mais um continua vazio."
4 = "O padrão de `int` é 0."
```

## Ajudante.cs

```csharp
using System.Diagnostics.CodeAnalysis;

if (TentarAchar("a", out var nome))
{
    Console.WriteLine(nome.Length);
}

static bool TentarAchar(string chave, [NotNullWhen(true)] out string? valor)
{
    valor = chave == "a" ? "Aninha" : null;
    return valor is not null;
}
```

```output
6
```

```notes
5 = "Sem aviso: o atributo liga o `true` ao valor."
8 = "O parâmetro é `string?`, mas vale texto quando `true`."
```

## incidente-pedido.log

{{quiz:c4-incident-1}}

# Extra: a borda

- O compilador só vê o seu código.
- Dados de fora podem vir vazios.
- Avisos podem virar erros.

## ideia.md

```md

# A borda
- `string` num tipo lido de JSON não impede que o campo chegue ausente ou `null`: o leitor preenche o que veio.
- Colunas de banco que aceitam `NULL` pedem `string?` no código.
- Bibliotecas sem anotações não geram aviso, e ainda podem devolver `null`.
- Por isso confira na borda, uma vez, e passe para dentro só valores garantidos.
- Rode o `Borda.cs` num projeto de console: como arquivo único, `dotnet run Borda.cs`, essa leitura de JSON lança.
- No projeto, `<WarningsAsErrors>nullable</WarningsAsErrors>` faz cada aviso de nulidade falhar o build.
- Veja a documentação do .NET, "Nullable reference types", sobre o contexto.
```

```notes
2 = "O tipo é uma intenção, não um filtro."
6 = "Assim o aviso novo não se acumula."
```

## Borda.cs

```csharp
using System.Text.Json;

var opcoes = new JsonSerializerOptions(JsonSerializerDefaults.Web);
var lido = JsonSerializer.Deserialize<Cadastro>("{}", opcoes);
Console.WriteLine(lido?.Email is null ? "sem email" : lido.Email);

record Cadastro(string Email);
```

```output
sem email
```

```notes
4 = "O JSON não tem o campo."
7 = "O tipo promete texto, o valor é `null`."
```

## projeto.xml

```xml
<PropertyGroup>
  <WarningsAsErrors>nullable</WarningsAsErrors>
</PropertyGroup>
```

```notes
2 = "Todos os avisos de nulidade viram erros."
```

## incidente-perfil.log

{{quiz:c5-incident-1}}
