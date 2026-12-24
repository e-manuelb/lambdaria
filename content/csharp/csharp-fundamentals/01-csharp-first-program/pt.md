+++
title = "De um arquivo a um programa rodando"
npc = "Mestra Ottilia Brume"
hello = [
  "Entre. Em C#, um arquivo e um comando bastam para começar.",
  "Vamos escrever, imprimir e deixar o compilador apontar nossos erros. Ele aponta com muita precisão.",
]
after = "Muito bem. Leia o lugar que o compilador indica, mande as falhas para o fluxo de erros e diga como quer ver cada valor."

[techniques.read-compiler-message-place]
name = "Leia onde o compilador aponta"
desc = "Uma mensagem tem o formato `File.cs(line,column): error CODE: text`. Vá até a linha e a coluna, corrija o primeiro erro e compile de novo: os seguintes muitas vezes vêm dele."

[techniques.report-failure-stderr-exit-code]
name = "Avise a falha pelo fluxo e pelo código de saída"
desc = "Escreva o problema com `Console.Error.WriteLine` e termine com um código diferente de zero, por exemplo `return 1;`. Assim o `>` leva só os dados, e quem roda o programa vê que ele falhou."

[techniques.format-specifiers-in-interpolation]
name = "Diga como mostrar um valor"
desc = "Dentro de `$\"...\"`, escreva `{value,width:format}`: `N2` para duas casas, `yyyy-MM-dd` para uma data. As letras diferenciam maiúsculas de minúsculas, e a cultura decide os separadores."
+++

# Um primeiro programa

- Um programa C# pode ser um arquivo de instruções.
- `dotnet run Ola.cs` compila o arquivo e o roda.
- As instruções rodam de cima para baixo.

## ideia.md

```md
# Um primeiro programa
- Um programa pode ser um único arquivo `.cs` com instruções no nível superior: sem classe e sem `Main`.
- `dotnet run Ola.cs` compila o arquivo e o roda. Estas lições usam o .NET 11.
- `Console.WriteLine` escreve um valor no terminal e depois quebra a linha.
- Texto vai entre aspas duplas. Sem aspas, o C# calcula a expressão.
- `int total = 3;` declara uma variável de número inteiro, e `string nome = "Ada";` uma de texto.
- Escrever `total = 5;` depois troca o valor. O que já foi impresso continua como estava.
- Cada instrução termina com `;`. Maiúsculas e minúsculas são diferentes: `total` e `Total` são dois nomes.
- Veja a documentação do .NET, "File-based apps" e "Top-level statements".
```

```notes
2 = "Nenhuma classe em volta das instruções: o compilador acrescenta o que falta."
6 = "`int` guarda números inteiros, `string` guarda texto."
```

## Ola.cs

```csharp
Console.WriteLine("lanterna pronta");
Console.WriteLine(4 * 6);
Console.WriteLine("4 * 6");
```

```output
lanterna pronta
24
4 * 6
```

```notes
2 = "Sem aspas: a multiplicação é calculada."
3 = "Com aspas: os caracteres são impressos como estão."
```

## Ordem.cs

```csharp
Console.WriteLine("abrir o portão");
string vigia = "Ada";
Console.WriteLine(vigia);
Console.WriteLine("fechar o portão");
```

```output
abrir o portão
Ada
fechar o portão
```

```notes
2 = "A variável existe desta linha em diante."
4 = "A última instrução. Depois dela o programa acaba."
```

# Escrevendo a saída

- `Console.Write` não quebra a linha.
- `$"...{x:N2}..."` coloca valores formatados no texto.
- `Console.Error` é uma segunda saída, para erros.

## ideia.md

```md
# Escrevendo a saída
- `$` antes das aspas cria um texto interpolado: cada `{...}` é trocado pelo valor de dentro.
- Depois de dois pontos vem um formato: `{preco:N2}` mostra duas casas, `{dia:yyyy-MM-dd}` mostra uma data.
- As letras do formato diferenciam maiúsculas: em uma data, `MM` é o mês.
- Depois de uma vírgula vem uma largura: `{nome,-8}` completa à direita, `{quantidade,4}` completa à esquerda.
- Os separadores dependem da cultura. Definir `CultureInfo.CurrentCulture` fixa isso em qualquer máquina.
- `Console.Error.WriteLine` escreve no fluxo de erros. O `>` salva no arquivo só a saída normal.
- Veja a documentação do .NET, "String interpolation".
```

```notes
2 = "Sem o `$`, as chaves são caracteres comuns."
6 = "Aqui a lição usa a cultura `pt-BR`."
```

## Recibo.cs

```csharp
using System.Globalization;

CultureInfo.CurrentCulture = CultureInfo.GetCultureInfo("pt-BR");
string item = "corda";
int quantidade = 3;
double preco = 1250.5;
DateTime dia = new DateTime(2026, 3, 7);
Console.WriteLine($"{item,-8}{quantidade,4} unidades");
Console.WriteLine($"total: {preco * quantidade:N2}");
Console.WriteLine($"data: {dia:yyyy-MM-dd}");
```

```output
corda      3 unidades
total: 3.751,50
data: 2026-03-07
```

```notes
3 = "A cultura é escolhida aqui, então todo computador imprime igual."
6 = "`double` guarda um número com casas decimais."
7 = "`DateTime` guarda uma data: ano, mês, dia."
8 = "`-8` completa à direita do texto, `4` à esquerda do número."
```

## Saidas.cs

```csharp
Console.Write("carregando");
Console.Write("...");
Console.WriteLine(" pronto");
Console.Error.WriteLine("aviso: pouco combustível");
Console.WriteLine("tchau");
```

```output
carregando... pronto
tchau
```

```notes
2 = "`Write` deixa o cursor na mesma linha."
4 = "Isto vai para o fluxo de erros, por isso não aparece na saída acima."
```

## incidente-nome.log

{{quiz:c2-incident-1}}

# O compilador como professor

- O arquivo inteiro é compilado antes de algo rodar.
- A mensagem traz arquivo, linha, coluna, código e texto.
- Um erro para a compilação. Um aviso não para.

## ideia.md

```md
# O compilador como professor
- `dotnet run` compila primeiro. Com um erro, nada roda, nem a primeira linha.
- `dotnet build Ola.cs` só compila e lista o que achou.
- A mensagem tem o formato `File.cs(line,column): error CODE: text`. Comece pela primeira.
- O código, como `CS0103`, pode ser procurado na documentação.
- O C# não transforma texto em número sozinho: texto não pode ser guardado em um `int`.
- Um aviso aponta algo suspeito e a compilação continua, a menos que ela defina `TreatWarningsAsErrors`.
- Veja a documentação do .NET, "C# compiler messages".
```

```notes
4 = "Primeiro a linha, depois a coluna."
7 = "Com essa opção, um aviso para a compilação como um erro."
```

## SemNome.cs

```csharp
int barcos = 4;
Console.WriteLine(barcos);
Console.WriteLine(barco);
```

```output
SemNome.cs(3,19): error CS0103: The name 'barco' does not exist in the current context
```

```notes
3 = "Falta uma letra, então este é um nome que ninguém declarou."
```

## Tipos.cs

```csharp
int portas = "duas";
Console.WriteLine(portas);
```

```output
Tipos.cs(1,14): error CS0029: Cannot implicitly convert type 'string' to 'int'
```

```notes
1 = "A coluna aponta para o valor, não para a variável."
```

## PontoEVirgula.cs

```csharp
Console.WriteLine("leste")
Console.WriteLine("oeste");
```

```output
PontoEVirgula.cs(1,27): error CS1002: ; expected
```

```notes
1 = "A coluna fica logo depois do `)`, onde o `;` deveria estar."
```

## incidente-build.log

{{quiz:c3-incident-1}}

# Um layout, um código de saída

- `dotnet format` dá ao código um único layout.
- O programa termina com um código de saída: 0 é sucesso.
- A falha vai para `Console.Error` e retorna outro número.

## ideia.md

```md
# Um layout, um código de saída
- O layout usual de C# põe as chaves em linhas próprias e recua com quatro espaços.
- `dotnet format` reescreve um projeto nesse layout. Com `--verify-no-changes` ele só confere, e falha se algo difere.
- O programa que chega ao fim termina com código de saída 0: sucesso.
- `return 1;` no nível superior termina com código 1. Então todo caminho precisa retornar um número: termine com `return 0;`.
- `Environment.Exit(1)` termina na hora e pula o resto. `Environment.ExitCode = 1;` só guarda o código, e o programa continua.
- Scripts e CI leem o código de saída, não o texto.
- Veja a documentação do .NET, "dotnet format".
- No Lambdaria, `cargo fmt --check` faz isso no Rust.
```

```notes
3 = "Conferir não muda arquivos."
7 = "A automação decide pelo número."
```

## Arrumado.cs

```csharp
int lampadas = 3;
if (lampadas > 2)
{
    Console.WriteLine("claro o bastante");
}
else
{
    Console.WriteLine("escuro demais");
}
```

```output
claro o bastante
```

```notes
2 = "`if` escolhe um bloco, `else` o outro."
3 = "Chaves em linhas próprias, quatro espaços dentro."
```

## Conferir.cs

```csharp
int achados = 3;
int esperados = 3;
if (achados < esperados)
{
    Console.Error.WriteLine($"erro: faltam {esperados - achados}");
    return 1;
}
Console.WriteLine("todos os arquivos presentes");
return 0;
```

```output
todos os arquivos presentes
```

```notes
5 = "O problema vai para o fluxo de erros."
6 = "Código 1 significa falha."
9 = "Todo caminho retorna um número."
```

## ArmadilhaExportar.cs

{{quiz:c4-trap-1}}

## incidente-ci.log

{{quiz:c4-incident-1}}

# Extra: o que o dotnet run faz

- `dotnet run` monta um projeto nos bastidores.
- Uma compilação sem mudanças é reaproveitada.
- `dotnet project convert` torna o projeto visível.

## ideia.md

```md
# O que o dotnet run faz
- `dotnet run Ola.cs` gera um projeto nos bastidores, compila em uma pasta de cache e roda o resultado.
- Enquanto nada muda, a compilação guardada é usada de novo, e a execução seguinte começa antes.
- `dotnet project convert Ola.cs` cria uma pasta com um arquivo `.csproj` e o código.
- `Environment.Version` é a versão do runtime que está rodando o programa.
- Veja a documentação do .NET, "File-based apps".
```

```notes
2 = "Você nunca vê esse projeto, a menos que converta."
4 = "Os projetos voltam no quarto mestre."
```

```panel
kind = "flow"
title = "Do código à execução"
steps = ["arquivo `.cs`", "projeto oculto", "compilação", "o runtime roda"]
```

## Versao.cs

```csharp
Console.WriteLine(Environment.Version.Major);
```

```output
11
```

```notes
1 = "A versão principal do runtime do .NET em uso."
```

## comandos.sh

```bash
dotnet run Ola.cs
dotnet build Ola.cs
dotnet project convert Ola.cs
dotnet format Ola --verify-no-changes
```

```notes
1 = "Compila e roda."
2 = "Só compila."
3 = "Cria a pasta `Ola` com um projeto."
4 = "Confere o layout desse projeto."
```
