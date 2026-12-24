+++
title = "Projetos, namespaces e acesso"
npc = "Mestre Caetano Rilho"
hello = [
  "Bem-vindo ao estaleiro. Um arquivo foi um bom barco; agora vamos construir um porto.",
  "Todo tipo ganha um endereço, e toda porta diz quem pode abrir.",
]
after = "Muito bem. Guarde o que é seu dentro do assembly, dê a cada arquivo um endereço e deixe as referências apontarem num só sentido."

[techniques.internal-for-what-other-assemblies-must-not-use]
name = "`internal` para o que fica dentro"
desc = "Deixe um tipo ou membro `public` só quando outro assembly precisar usar. O que é `internal` pode ser renomeado ou removido sem quebrar ninguém de fora."

[techniques.one-file-scoped-namespace-per-file]
name = "Um namespace de arquivo por arquivo"
desc = "Comece cada arquivo de um projeto com `namespace Loja.Pedidos;`. Todos os tipos do arquivo ficam nesse endereço, sem indentação extra."

[techniques.project-references-point-one-way]
name = "Referências num só sentido"
desc = "Dois projetos não podem referenciar um ao outro. Mova o que os dois precisam para um terceiro projeto que cada um referencia."
+++

# De um arquivo a um projeto

- Um projeto é um arquivo `.csproj` e os fontes ao lado dele.
- O arquivo de projeto guarda as configurações da compilação.
- Projetos compilam para assemblies.

## ideia.md

```md
# De um arquivo a um projeto
- `dotnet project convert Ferramenta.cs` cria uma pasta `Ferramenta` com `Ferramenta.csproj` e uma cópia do fonte. O arquivo original fica onde estava.
- Dentro dessa pasta, `dotnet run` compila todos os arquivos `.cs` dela e das subpastas.
- Uma compilação produz um assembly, um `.dll` ou um executável.
- `OutputType` `Exe` gera um programa; sem ele, o resultado é uma biblioteca para outros projetos.
- `TargetFramework` escolhe a versão do .NET. `Nullable` liga avisos sobre valores ausentes.
- `ImplicitUsings` acrescenta linhas `using` comuns, como `System`, e assim `Console` funciona sem uma linha sua.
- Veja a documentação do .NET, "MSBuild project SDKs" e "File-based apps".
```

```notes
2 = "O arquivo convertido não é tocado."
```

## comandos.sh

```bash
dotnet project convert Ferramenta.cs
cd Ferramenta
dotnet run
```

```notes
1 = "Cria a pasta e o arquivo de projeto."
```

## Ferramenta.xml

```xml
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net11.0</TargetFramework>
    <ImplicitUsings>enable</ImplicitUsings>
    <Nullable>enable</Nullable>
  </PropertyGroup>
</Project>
```

```notes
3 = "Um programa, não uma biblioteca."
```

# Namespaces e using

- Um namespace é o endereço de um tipo.
- `using` permite escrever o nome curto.
- Dois nomes curtos iguais são ambíguos.

## ideia.md

```md
# Namespaces e using
- `namespace Loja.Pedidos;` no topo de um arquivo (um namespace de arquivo) põe ali todos os tipos dele. A outra forma envolve os tipos com chaves.
- O nome completo `Loja.Pedidos.Carrinho` sempre funciona. `using Loja.Pedidos;` no topo do arquivo permite escrever `Carrinho`.
- `global using` vale para todos os arquivos do projeto. Diretivas `using` vêm antes das instruções.
- Se dois namespaces em uso têm um tipo com o mesmo nome, escrever esse nome dá o erro CS0104. Um apelido, `using Folha = Loja.Impressao.Pagina;`, escolhe um deles.
- Um arquivo com instruções no nível superior não pode usar a forma de arquivo, então o exemplo usa chaves.
- Veja a documentação do .NET, "Namespaces" e "using directive".
```

```notes
2 = "Um endereço para o arquivo inteiro."
5 = "Um apelido acaba com a dúvida."
```

## Carrinho.cs

```csharp
namespace Loja.Pedidos;

public class Carrinho
{
    public int Itens { get; set; }
}
```

```notes
1 = "Um arquivo de projeto: sem chaves."
```

## Paginas.cs

```csharp
using Loja.Impressao;
using Folha = Loja.Site.Pagina;

Pagina papel = new Pagina();
Folha tela = new Folha();
Console.WriteLine(papel.Tipo);
Console.WriteLine(tela.Tipo);

namespace Loja.Impressao
{
    class Pagina
    {
        public string Tipo => "papel";
    }
}

namespace Loja.Site
{
    class Pagina
    {
        public string Tipo => "tela";
    }
}
```

```output
papel
tela
```

```notes
2 = "`Folha` é a do site."
```

## incidente-conflito.log

{{quiz:c2-incident-1}}

# Quem pode usar

- Modificadores de acesso dizem quem vê um tipo ou membro.
- `internal` para no assembly.
- O padrão é a escolha mais fechada.

## ideia.md

```md
# Quem pode usar
- `public`: qualquer código que referencie o assembly. `internal`: só o código do mesmo assembly. Um tipo de nível superior sem modificador é `internal`.
- `private`: só dentro da classe, o padrão para membros. `protected`: a classe e as classes que herdam dela (ilha 2).
- `file` (C# 11) num tipo de nível superior: só o código daquele arquivo-fonte.
- Tornar algo `public` é uma promessa: quando outros usam, mudar quebra o código deles.
- Código que alcança o que não pode ver falha com o erro CS0122.
- Veja a documentação do .NET, "Access modifiers".
```

```notes
5 = "É difícil voltar atrás num membro público."
```

## Cofre.cs

```csharp
Cofre cofre = new Cofre();
Console.WriteLine(cofre.Abrir("azul"));

public class Cofre
{
    private int _moedas = 30;
    public int Abrir(string palavra) => palavra == Segredo.Palavra ? _moedas : 0;
}

file static class Segredo
{
    public static string Palavra => "azul";
}
```

```output
30
```

```notes
10 = "Só este arquivo pode citar o nome."
```

## ArmadilhaCobranca.cs

{{quiz:c3-trap-1}}

## incidente-biblioteca.log

{{quiz:c3-incident-1}}

# Organização e referências

- Uma solução lista projetos.
- Uma referência de projeto deixa um projeto usar outro.
- Os testes podem ganhar acesso ao que é interno.

## ideia.md

```md
# Organização e referências
- Uma organização comum põe o código em `src/` e os testes em `tests/`, uma pasta por projeto.
- Um arquivo `.slnx`, a solução em XML, lista projetos para que um comando compile todos.
- `<ProjectReference>` deixa um projeto usar os tipos `public` de outro. O projeto também enxerga o que o referenciado referencia.
- As referências não podem formar um ciclo.
- `<InternalsVisibleTo Include="Loja.Testes" />`, escrito no projeto dono dos tipos, deixa o assembly chamado `Loja.Testes` ver os `internal`.
- Veja a documentação do .NET, "Solution files (.slnx)".
```

```notes
4 = "A referência vai no projeto que precisa dos tipos."
6 = "O dono concede o acesso."
```

## arvore.txt

```text
Loja.slnx
src/
  Loja/Loja.csproj
  Loja.Web/Loja.Web.csproj
tests/
  Loja.Testes/Loja.Testes.csproj
```

## Loja.xml

```xml
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <TargetFramework>net11.0</TargetFramework>
  </PropertyGroup>
  <ItemGroup>
    <InternalsVisibleTo Include="Loja.Testes" />
  </ItemGroup>
</Project>
```

```notes
6 = "O assembly de testes passa a ver o que é interno."
```

## incidente-ciclo.log

{{quiz:c4-incident-1}}

# Extra: nomes e comentários

- Os namespaces costumam seguir as pastas e o assembly.
- Comentários `///` documentam o que outros chamam.

## ideia.md

```md
# Nomes e comentários
- Um nome comum é `Empresa.Produto.Area`, em PascalCase, igual ao assembly e às pastas. É uma convenção: o compilador aceita o que a linha `namespace` diz.
- Um comentário que começa com `///` e usa tags como `<summary>` é um comentário de documentação XML. Os editores o mostram onde o membro é usado.
- O compilador nunca confere se as palavras são verdade.
- Veja a documentação do .NET, "XML documentation comments" e "Namespace naming guidelines".
```

```notes
4 = "Manter as palavras verdadeiras é com você."
```

## Taxa.cs

```csharp
Console.WriteLine(Taxa.EmCentavos(3));

static class Taxa
{
    /// <summary>Devolve a taxa em centavos para um número de dias.</summary>
    public static int EmCentavos(int dias) => dias * 250;
}
```

```output
750
```

```notes
5 = "O editor mostra isto em cada chamada."
```
