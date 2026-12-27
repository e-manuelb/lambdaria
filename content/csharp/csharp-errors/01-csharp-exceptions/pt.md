+++
title = "Exceções"
npc = "Mestre Ivo Rede"
hello = [
  "Quando algo quebra, o programa não adivinha. Ele salta até quem prometeu responder.",
  "Prometa só o que consegue cumprir. Um catch que esconde a falha é uma mentira para o próximo turno.",
]
after = "Bom. Capture o que sabe tratar, preserve o rastro e a causa e recuse entrada ruim na porta."

[techniques.csharp-catch-only-what-you-can-handle]
name = "Capture só o que sabe tratar"
desc = "Nomeie a exceção que você sabe responder e deixe o resto subir."

[techniques.csharp-throw-keeps-the-stack-trace]
name = "throw; preserva o rastro"
desc = "Para repassar uma exceção, escreva `throw;`. `throw ex;` recomeça o rastro na sua linha."

[techniques.csharp-when-filter-instead-of-rethrow]
name = "Filtro when no lugar de capturar e relançar"
desc = "Decida no cabeçalho do `catch` se o bloco vale. O que reprova no teste segue voando intacto."

[techniques.csharp-keep-the-inner-exception]
name = "Guarde a exceção interna"
desc = "Ao embrulhar um erro, entregue o original ao construtor da nova exceção."

[techniques.csharp-guard-clauses-at-the-public-edge]
name = "Guardas na borda pública"
desc = "Confira os argumentos primeiro, antes de mudar qualquer estado, com os métodos `ThrowIf`."
+++

# Lançar e capturar

- `throw` sai da linha atual na hora.
- `catch` recebe; `finally` sempre fecha.
- Se ninguém capturar, o programa morre.

## ideia.md

```md
# Lançar e capturar
- `throw new InvalidOperationException("...")` para o método e procura nos chamadores um `catch` compatível.
- O bloco `finally` roda quando o `try` termina normalmente, por `return` ou por uma exceção que alguém captura.
- Sem nenhum `catch`, o runtime imprime `Unhandled exception.`, o rastro da pilha e termina com código 134 no Linux e no macOS.
- O rastro lista os métodos do ponto do `throw` até o começo.
- Veja a documentação do .NET, "Exceptions and exception handling".
- Compare: na trilha Rust, o mestre "Pânico ou Result"; na trilha Java, o mestre "Exceções".
```

```notes
2 = "Um `catch` do tipo certo recebe."
3 = "`finally` é para o que precisa acontecer de qualquer jeito."
```

## Armario.cs

```csharp
try
{
    Console.WriteLine("abre o armário");
    Pegar(0);
    Console.WriteLine("fecha o armário");
}
catch (InvalidOperationException problema)
{
    Console.WriteLine(problema.Message);
}
finally
{
    Console.WriteLine("apaga a luz");
}

static void Pegar(int chaves)
{
    if (chaves == 0)
    {
        throw new InvalidOperationException("sem chave");
    }
}
```

```output
abre o armário
sem chave
apaga a luz
```

```notes
5 = "Pulada: a exceção saiu do bloco antes."
20 = "O método termina aqui."
```

## Alarme.cs

```csharp
Tocar(0);

static void Tocar(int minutos)
{
    if (minutos == 0)
    {
        throw new InvalidOperationException("sem horário");
    }
}
```

```output
Unhandled exception. System.InvalidOperationException: sem horário
   at Program.<<Main>$>g__Tocar|0_0(Int32 minutos) in Alarme.cs:line 7
   at Program.<Main>$(String[] args) in Alarme.cs:line 1
```

```notes
1 = "Ninguém captura."
```

# Tipos e filtros

- Capture pelo tipo, do específico ao geral.
- `when` põe uma condição no `catch`.
- O que não casa com nenhum `catch` segue.

## ideia.md

```md
# Tipos e filtros
- Toda exceção deriva de `Exception`; `ArgumentException`, `InvalidOperationException` e `IOException` são ramos comuns.
- As cláusulas são testadas de cima para baixo, e a primeira que casa roda.
- `catch (T e) when (condição)` só roda o bloco quando a condição é verdadeira; senão a busca continua.
- O filtro é avaliado antes de a pilha se desfazer, então o rastro ainda está inteiro.
- Capture só o que você sabe responder de verdade.
- Veja a documentação do .NET, "Exception-handling statements".
```

```notes
3 = "A ordem das cláusulas importa."
4 = "Sem precisar relançar."
```

## Leitura.cs

```csharp
foreach (var texto in new[] { "12", "x1", "99999999999" })
{
    try
    {
        Console.WriteLine(int.Parse(texto));
    }
    catch (FormatException)
    {
        Console.WriteLine("não é número");
    }
    catch (OverflowException)
    {
        Console.WriteLine("grande demais");
    }
}
```

```output
12
não é número
grande demais
```

```notes
7 = "Uma cláusula por falha conhecida."
```

## Filtro.cs

```csharp
foreach (var arquivo in new[] { "notas.tmp", "caixa.db" })
{
    try
    {
        throw new IOException(arquivo);
    }
    catch (IOException e) when (e.Message.EndsWith(".tmp"))
    {
        Console.WriteLine($"ignora {e.Message}");
    }
    catch (IOException e)
    {
        Console.WriteLine($"avisa {e.Message}");
    }
}
```

```output
ignora notas.tmp
avisa caixa.db
```

```notes
7 = "A condição decide se esta cláusula vale."
```

## incidente-fila.log

{{quiz:c2-incident-1}}

## armadilha-bilhetes.cs

{{quiz:c2-trap-1}}

# Repassar

- `throw;` mantém o rastro.
- `throw ex;` começa outro.
- Embrulhar acrescenta sentido e guarda a causa.

## ideia.md

```md
# Repassar
- Dentro de um `catch`, `throw;` repassa a mesma exceção com o rastro dela.
- `throw e;` trata como nova naquela linha, e o método original some do rastro.
- O analisador avisa sobre essa linha (CA2200). O exemplo desliga o aviso para mostrar o efeito.
- Para dar contexto, lance uma exceção nova e passe a antiga como segundo argumento: ela vira `InnerException`.
- Quem lê o log vê as duas.
- Veja a documentação do .NET, "Creating and throwing exceptions".
```

```notes
2 = "A mesma exceção, o mesmo rastro."
4 = "A original continua acessível."
```

## Relance.cs

```csharp
#pragma warning disable CA2200
Mostrar(() => Galpao.Repassar());
Mostrar(() => Galpao.Recomecar());

static void Mostrar(Action acao)
{
    try
    {
        acao();
    }
    catch (IOException e)
    {
        var topo = e.StackTrace!.Split('\n')[0].Trim();
        Console.WriteLine(topo.Split(" in ")[0]);
    }
}

static class Galpao
{
    static void Ler() => throw new IOException("disco");

    public static void Repassar()
    {
        try { Ler(); }
        catch (IOException) { throw; }
    }

    public static void Recomecar()
    {
        try { Ler(); }
        catch (IOException e) { throw e; }
    }
}
```

```output
at Galpao.Ler()
at Galpao.Recomecar()
```

```notes
25 = "O rastro continua começando em `Ler`."
31 = "O rastro recomeça aqui."
```

## Embrulho.cs

```csharp
try
{
    Carregar();
}
catch (InvalidOperationException e)
{
    Console.WriteLine(e.Message);
    Console.WriteLine(e.InnerException?.Message);
}

static void Carregar()
{
    try
    {
        throw new FormatException("linha 3 não é número");
    }
    catch (FormatException causa)
    {
        throw new InvalidOperationException("não carregou os preços", causa);
    }
}
```

```output
não carregou os preços
linha 3 não é número
```

```notes
19 = "A causa viaja dentro."
```

## incidente-caixa.log

{{quiz:c3-incident-1}}

# Exceções próprias e guardas

- Uma classe própria dá nome à falha.
- Guardas recusam o argumento ruim primeiro.
- Os métodos `ThrowIf` escrevem a mensagem.

## ideia.md

```md
# Exceções próprias e guardas
- Uma exceção própria deriva de `Exception` e leva os dados que quem trata precisa, como um código.
- Uma guarda confere o argumento no começo do método público, antes de qualquer mudança.
- `ArgumentNullException.ThrowIfNull(x)` e `ArgumentException.ThrowIfNullOrEmpty(s)` já dizem o nome do argumento.
- `ArgumentOutOfRangeException.ThrowIfNegative(n)` recusa valores abaixo de zero.
- Veja a documentação do .NET, "Best practices for exceptions".
```

```notes
2 = "O tipo diz o que deu errado."
3 = "Recuse cedo, antes de mudar algo."
```

## Lugares.cs

```csharp
try
{
    Reservar(3, 5);
}
catch (LotadoException e)
{
    Console.WriteLine($"{e.Message}: restam {e.Livres}");
}

static void Reservar(int livres, int pedidos)
{
    if (pedidos > livres)
    {
        throw new LotadoException(livres);
    }
}

class LotadoException(int livres) : Exception("faltam lugares")
{
    public int Livres => livres;
}
```

```output
faltam lugares: restam 3
```

```notes
18 = "A classe base recebe a mensagem."
20 = "Dado para quem capturar."
```

## Guardas.cs

```csharp
string?[] nomes = ["Ana", null];
foreach (var nome in nomes)
{
    try
    {
        Saudar(nome);
    }
    catch (ArgumentException e)
    {
        Console.WriteLine($"{e.GetType().Name}: {e.ParamName}");
    }
}

static void Saudar(string? nome)
{
    ArgumentException.ThrowIfNullOrEmpty(nome);
    Console.WriteLine($"olá, {nome}");
}
```

```output
olá, Ana
ArgumentNullException: nome
```

```notes
16 = "Nulo e texto vazio são recusados aqui."
```

## incidente-ajustes.log

{{quiz:c4-incident-1}}

# Extra: custo e relançar depois

- Um `throw` custa bem mais que um `return`.
- Guarde exceções para o incomum.
- `ExceptionDispatchInfo` carrega o rastro.

## ideia.md

```md
# Extra: custo e relançar depois
- Criar e desfazer uma exceção coleta o rastro da pilha, então é muito mais lento que devolver um valor. Não use uma para uma resposta do dia a dia.
- `ExceptionDispatchInfo.Capture(e)` guarda uma exceção para lançar depois.
- Chamar `Throw()` nele lança o mesmo objeto e preserva o rastro anterior.
- Veja a documentação do .NET, "ExceptionDispatchInfo class".
```

```notes
2 = "Uma busca que costuma falhar não deveria lançar."
```

## Depois.cs

```csharp
using System.Runtime.ExceptionServices;

ExceptionDispatchInfo? guardada = null;
try
{
    Pesar();
}
catch (InvalidOperationException e)
{
    guardada = ExceptionDispatchInfo.Capture(e);
}

Console.WriteLine("balança limpa");
try
{
    guardada?.Throw();
}
catch (InvalidOperationException e)
{
    Console.WriteLine(e.StackTrace!.Contains("Pesar"));
}

static void Pesar() => throw new InvalidOperationException("balança desligada");
```

```output
balança limpa
True
```

```notes
10 = "Guarde em vez de tratar."
16 = "O mesmo objeto, com o rastro anterior."
```
