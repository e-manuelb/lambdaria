+++
title = "O SDK, o NuGet e os lock files"
npc = "Mestra Iolanda Prumo"
hello = [
  "Antes da primeira pedra, confira o prumo: qual SDK compila isto e quais pacotes entram.",
  "Uma compilação que muda sozinha é um muro que anda de noite.",
]
after = "Muito bem. Diga o SDK, escreva cada versão uma vez, mantenha o lock file fiel e escute a auditoria."

[techniques.csharp-pin-the-sdk-in-global-json]
name = "Fixar o SDK no global.json"
desc = "Faça commit de um `global.json` que diz a versão do SDK e até onde ela pode avançar, para toda máquina compilar com o SDK escolhido."

[techniques.csharp-central-package-versions]
name = "Versões de pacote num só lugar"
desc = "Escreva cada versão de pacote uma vez, em `Directory.Packages.props`. Os projetos listam só os nomes dos pacotes."

[techniques.csharp-locked-restore-in-ci]
name = "Restauração travada no CI"
desc = "Faça commit do `packages.lock.json` e restaure com `--locked-mode` no CI, para uma mudança no grafo de pacotes parar a compilação."

[techniques.csharp-audit-packages-on-every-build]
name = "Auditar pacotes em toda compilação"
desc = "Deixe a auditoria do NuGet ligada, olhe também os pacotes transitivos e faça os achados graves derrubarem a compilação."
+++

# O SDK e a sua versão

- O SDK compila; o runtime executa.
- O `global.json` escolhe o SDK.
- Mesmo fonte, mesmas ferramentas.

## ideia.md

```md
# O SDK e a sua versão
- O SDK tem o compilador e os comandos `dotnet`. Um servidor que só executa um app publicado precisa do runtime, não do SDK.
- Uma publicação dependente do framework (o padrão) usa o runtime instalado. Uma autocontida, `--self-contained` com um identificador como `-r linux-x64`, leva o runtime junto.
- O SDK `11.0.101` é a versão 11.0, faixa de recursos 1, correção 01. `11.0.205` é da faixa 2.
- O `dotnet` procura o `global.json` na pasta atual e depois em cada pasta acima dela.
- `rollForward` diz que outro SDK pode ser usado. `disable`: só aquele exato. `latestPatch`: a maior correção instalada da mesma faixa. `latestFeature`: a maior faixa e correção da mesma 11.0.
- Veja a documentação do .NET, "global.json overview".
- Compare: os exemplos de C# do próprio Lambdaria fixam o SDK em `crates/content/data/csharp-examples/global.json`.
```

```notes
2 = "O servidor pode ser menor."
5 = "Importa de onde você roda o comando."
```

## Versao.cs

```csharp
using System.Runtime.InteropServices;

var ambiente = Environment.Version;
Console.WriteLine($"principal: {ambiente.Major}");
Console.WriteLine(RuntimeInformation.FrameworkDescription.StartsWith(".NET 11."));
```

```output
principal: 11
True
```

```notes
3 = "A versão do runtime que executa você."
5 = "Este runtime é o .NET 11?"
```

## comandos.sh

```bash
dotnet new console -o Loja
dotnet build
dotnet run
dotnet test
dotnet publish -c Release
dotnet --list-sdks
```

```notes
5 = "Compilação Release, pronta para implantar."
6 = "O que esta máquina tem."
```

## global.json

```json
{
  "sdk": {
    "version": "11.0.101",
    "rollForward": "disable"
  }
}
```

```notes
3 = "O SDK exato desejado."
```

## incidente-esteira.log

{{quiz:c1-incident-1}}

# Pacotes e versões

- Um projeto referencia pacotes.
- As versões podem ficar num só arquivo.
- Um grafo, uma versão de cada.

## ideia.md

```md
# Pacotes e versões
- `PackageReference` adiciona um pacote NuGet. Uma versão simples como `2.1.100` quer dizer essa ou maior, e a restauração pega a menor que atende a todos.
- Uma dependência da sua dependência é transitiva. O grafo tem uma versão de cada pacote.
- A versão também pode ser um padrão flutuante, que a restauração resolve para a mais nova que achar naquele dia.
- Com o Central Package Management, o `Directory.Packages.props` o liga e guarda cada versão num `PackageVersion`. Os projetos escrevem a referência sem versão.
- Um projeto ainda pode pedir outra versão com `VersionOverride`.
- Veja a documentação do .NET, "Central Package Management".
- Compare: o `Cargo.toml` da raiz deste projeto Rust escreve as versões compartilhadas uma vez, em `workspace.dependencies` (ADR 001).
```

```notes
2 = "Um mínimo, não um valor exato."
5 = "Um só lugar para mudar a versão."
```

## Projeto.xml

```xml
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <TargetFramework>net11.0</TargetFramework>
    <Nullable>enable</Nullable>
    <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
  </PropertyGroup>
  <ItemGroup>
    <PackageReference Include="Dapper" Version="2.1.100" />
  </ItemGroup>
</Project>
```

```notes
3 = "O .NET alvo."
5 = "Avisos param a compilação."
8 = "Sem gerenciamento central."
```

## Directory.Packages.props

```xml
<Project>
  <PropertyGroup>
    <ManagePackageVersionsCentrally>true</ManagePackageVersionsCentrally>
  </PropertyGroup>
  <ItemGroup>
    <PackageVersion Include="Dapper" Version="2.1.100" />
    <PackageVersion Include="Npgsql" Version="11.0.0" />
  </ItemGroup>
</Project>
```

```notes
3 = "Liga o gerenciamento central."
6 = "O único lugar com o número."
```

## armadilha-catalogo.xml

{{quiz:c2-trap-1}}

## incidente-api.log

{{quiz:c2-incident-1}}

# Lock files

- O lock file registra o grafo.
- O CI pode se recusar a mudá-lo.
- Atualizar é uma decisão.

## ideia.md

```md
# Lock files
- Ponha `RestorePackagesWithLockFile` em `true` e a restauração grava o `packages.lock.json`. Faça commit dele.
- Ele registra a versão e o hash do conteúdo de cada pacote, direto e transitivo.
- `dotnet restore --locked-mode` não regrava o arquivo: se o projeto precisa de outra coisa, a restauração falha.
- `dotnet restore --force-evaluate` resolve o grafo de novo e regrava o arquivo.
- `dotnet nuget why <projeto> <pacote>` mostra a cadeia de dependências que traz um pacote.
- Para atualizar de propósito, mude a versão, restaure, revise e faça commit do novo lock file.
- Veja a documentação do .NET, "Locking dependencies".
- Compare: o `Cargo.lock` registra o grafo resolvido de um projeto Rust.
```

```notes
4 = "Falhar é melhor que mudar em silêncio."
```

## travar.sh

```bash
dotnet restore --locked-mode
dotnet nuget why Loja.csproj Npgsql
dotnet restore --force-evaluate
```

```notes
1 = "O que o CI roda."
2 = "Quem trouxe o Npgsql?"
```

## packages.lock.json

```json
{
  "version": 2,
  "dependencies": {
    "net11.0": {
      "Dapper": {
        "type": "Direct",
        "requested": "[2.1.100, )",
        "resolved": "2.1.100",
        "contentHash": "(hash em base64)"
      }
    }
  }
}
```

```notes
8 = "A versão resolvida."
9 = "Conferido contra o pacote baixado."
```

## incidente-entrega.log

{{quiz:c3-incident-1}}

# Auditoria e cadeia de suprimentos

- A restauração confere falhas conhecidas.
- Ligue cada pacote a uma fonte.
- Leia o nome antes de adicionar.

## ideia.md

```md
# Auditoria e cadeia de suprimentos
- A auditoria do NuGet roda durante a restauração. Uma falha conhecida aparece como aviso, de `NU1901` a `NU1904`, de baixa a crítica.
- Um aviso não derruba a compilação, a menos que você o transforme em erro, por exemplo com `WarningsAsErrors`.
- Um novo alerta pode chegar sem mudança no seu código, então rode a restauração no CI também por agendamento.
- O mapeamento de fontes diz qual fonte pode servir cada padrão de id. Vence o padrão mais específico.
- Uma assinatura mostra de onde o pacote veio e que não foi alterado, não que ele é seguro.
- Um pacote com nome quase igual ao de um famoso pode ser uma armadilha: typosquatting. Confira o autor, os downloads e a marca de prefixo reservado.
- Veja a documentação do .NET, "Auditing package dependencies for security vulnerabilities" e "Package Source Mapping".
```

```notes
4 = "O mesmo commit pode ficar vermelho depois."
```

## nuget.config

```xml
<configuration>
  <packageSources>
    <clear />
    <add key="nuget.org" value="https://api.nuget.org/v3/index.json" />
    <add key="empresa" value="https://packages.example.com/v3/index.json" />
  </packageSources>
  <packageSourceMapping>
    <packageSource key="empresa">
      <package pattern="Acme.*" />
    </packageSource>
    <packageSource key="nuget.org">
      <package pattern="*" />
    </packageSource>
  </packageSourceMapping>
</configuration>
```

```notes
9 = "Ids que começam com Acme."
12 = "Todo o resto."
```

## Directory.Build.props

```xml
<Project>
  <PropertyGroup>
    <NuGetAudit>true</NuGetAudit>
    <NuGetAuditMode>all</NuGetAuditMode>
    <NuGetAuditLevel>low</NuGetAuditLevel>
  </PropertyGroup>
</Project>
```

```notes
4 = "Olha também os pacotes transitivos."
```

## incidente-relatorio.log

{{quiz:c4-incident-1}}

# Extra: licenças

- Todo pacote tem uma licença.
- As licenças podem mudar entre versões.
- Confira antes de adicionar.

## ideia.md

```md
# Extra: licenças
- A licença de um pacote está na página dele no nuget.org e no `.nuspec` do pacote. Entre as permissivas estão MIT, BSD e Apache-2.0.
- Algumas bibliotecas populares do .NET passaram a licenças comerciais numa nova versão principal. Cada lançamento traz os seus termos.
- Os pacotes transitivos também contam: liste-os antes de entregar.
- Leia os termos antes de adicionar um pacote e antes de uma atualização principal.
- Veja a documentação do .NET, ".nuspec File Reference for NuGet".
```

```notes
3 = "Uma atualização pode mudar os termos."
```

## licencas.sh

```bash
dotnet package list --include-transitive
dotnet package list --vulnerable
dotnet package list --outdated
```

```notes
1 = "Diretos e transitivos."
```
