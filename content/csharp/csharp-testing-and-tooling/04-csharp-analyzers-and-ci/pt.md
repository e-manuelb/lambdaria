+++
title = "Analyzers, formatação e CI"
npc = "Mestre Ivo Régua"
hello = [
  "O compilador lê o seu código com mais atenção que qualquer revisor, se você deixar ele falar.",
  "Aviso que ninguém lê é bilhete jogado no rio.",
]
after = "Muito bem. Leia o aviso, corrija a causa e deixe o pipeline recusar o que você recusaria."

[techniques.csharp-fix-the-warning-instead-of-hiding-it]
name = "Corrija a causa, não a mensagem"
desc = "Um aviso é pista de um defeito: investigue antes de pensar em desligar."

[techniques.csharp-set-rule-severity-in-editorconfig]
name = "Severidade escrita no repositório"
desc = "O `.editorconfig` diz quais regras avisam ou falham, igual em toda máquina."

[techniques.csharp-fail-ci-on-new-warnings]
name = "Aviso derruba o pipeline"
desc = "A CI trata avisos como erros, e a contagem não cresce enquanto ninguém olha."

[techniques.csharp-verify-format-in-ci]
name = "Formatação conferida na CI"
desc = "`dotnet format --verify-no-changes` não altera nada e falha quando algo mudaria."
+++

# O que os analyzers veem

- Analyzers rodam no build.
- Cada regra tem uma severidade.
- Algumas são mudas por padrão.

## ideia.md

```md
# Analyzers
- Os analyzers do Roslyn leem o código enquanto ele compila.
- Regras `CA` procuram erros prováveis. Algumas avisam por padrão.
- Outras são só sugestões, como a `CA2016` (token não repassado).
- `AnalysisLevel` escolhe de qual versão do SDK vêm as regras.
- O `.editorconfig` sobe ou desce cada regra.
- `#pragma warning disable` cala uma regra até o `restore` ou o fim do arquivo.
- `CancellationToken.None` diz que uma etapa não pode ser cancelada.
- Veja a documentação do .NET, "Overview of .NET source code analysis", "Code analysis rule categories" e "Configuration files for code analysis rules".
```

```notes
4 = "Muda até você pedir."
```

## Reenvio.cs

```csharp
try
{
    Entregar();
}
catch (InvalidOperationException erro)
{
    Console.WriteLine("falhou");
    throw erro;
}

static void Entregar() => throw new InvalidOperationException("sem entregador");
```

```output
Reenvio.cs(8,5): warning CA2200: Re-throwing caught exception changes stack information (https://learn.microsoft.com/dotnet/fundamentals/code-analysis/quality-rules/ca2200)
```

```notes
8 = "O rastro de pilha recomeça aqui."
```

## .editorconfig

```ini
root = true

[*.cs]
dotnet_diagnostic.CA2016.severity = warning
dotnet_diagnostic.CA2200.severity = error
```

```notes
4 = "Agora o build reporta."
5 = "Agora o build falha."
```

## incidente-exportacao.log

{{quiz:c1-incident-1}}

# Avisos que bloqueiam

- Avisos de nulidade têm valor.
- A CI pode tratá-los como erro.
- Calar não é corrigir.

## ideia.md

```md
# Avisos como erros
- Um aviso de nulidade costuma apontar um `NullReferenceException` real.
- `TreatWarningsAsErrors` transforma todo aviso em build quebrado.
- Muitos times deixam desligado na máquina e ligado na CI.
- `#pragma warning disable` cala uma regra. O comportamento continua.
- Se precisar suprimir, cite uma regra, num trecho curto, e diga o motivo.
- Veja a documentação do .NET, "Nullable reference types".
```

```notes
5 = "A regra se cala, o bug não."
```

## Visitante.cs

```csharp
var usuario = Environment.GetEnvironmentVariable("APP_USUARIO");
var cidade = Environment.GetEnvironmentVariable("APP_CIDADE");

Saudar(usuario);
Console.WriteLine(cidade.Length);

static void Saudar(string nome) => Console.WriteLine(nome);
```

```output
Visitante.cs(4,8): warning CS8604: Possible null reference argument for parameter 'nome' in 'void Saudar(string nome)'.
Visitante.cs(5,19): warning CS8602: Dereference of a possibly null reference.
```

```notes
4 = "Um possível null entra."
5 = "Membro de um possível null."
```

## Directory.Build.props

```xml
<Project>
  <PropertyGroup>
    <Nullable>enable</Nullable>
    <!-- O GitHub Actions define CI=true -->
    <TreatWarningsAsErrors Condition="'$(CI)' == 'true'">true</TreatWarningsAsErrors>
  </PropertyGroup>
</Project>
```

```notes
5 = "Rigoroso só no pipeline."
```

## armadilha-relatorio.cs

{{quiz:c2-trap-1}}

## incidente-pendencias.log

{{quiz:c2-incident-1}}

# Um estilo, conferido

- O arquivo guarda as regras.
- A ferramenta aplica.
- A CI só confere.

## ideia.md

```md
# Formatação e estilo
- `dotnet format` aplica as regras do `.editorconfig`.
- `--verify-no-changes` só confere, e falha se algum arquivo mudaria.
- Regras `IDE` tratam de estilo, regras `CA` de defeitos prováveis.
- Regras de estilo entram no build só com `EnforceCodeStyleInBuild`.
- A severidade vai de `none`, que desliga a regra, até `error`.
- Combine o estilo uma vez e deixe a ferramenta discutir.
- Veja a documentação do .NET, "dotnet format".
```

```notes
3 = "Código de saída, sem edições."
```

## .editorconfig

```ini
root = true

[*.cs]
indent_style = space
indent_size = 4
csharp_new_line_before_open_brace = all
dotnet_sort_system_directives_first = true
dotnet_diagnostic.IDE0005.severity = warning
```

```notes
8 = "Linhas de `using` sem uso."
```

## formatar.sh

```bash
# reescreve os arquivos
dotnet format
# só confere, para a CI
dotnet format --verify-no-changes
```

## incidente-revisao.log

{{quiz:c3-incident-1}}

# O pipeline

- As mesmas checagens sempre.
- Primeiro o restore travado.
- Qualquer falha para tudo.

## ideia.md

```md
# O pipeline
- A CI roda as mesmas checagens em cada mudança, numa máquina limpa.
- Restaure em modo travado, para nenhuma versão mudar sozinha.
- Confira a formatação, compile com avisos como erros, rode os testes.
- Um passo que falha precisa derrubar o job.
- Um workflow pode ter vários jobs, e por padrão eles rodam ao mesmo tempo.
- Um pipe no shell termina com o último código; o `pipefail` do bash muda isso.
- Transforme também os avisos da auditoria do NuGet em erros.
- Com xUnit v3 no SDK .NET 10 ou mais novo, ponha `"test": { "runner": "Microsoft.Testing.Platform" }` no `global.json`, ou o `dotnet test` falha.
- Compare: `.github/workflows/ci.yml` neste jogo.
```

```notes
5 = "Passo que falha é job que falha."
```

## ci.yml

```yaml
name: ci
on: [pull_request]
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v5
      - uses: actions/setup-dotnet@v5
        with:
          global-json-file: global.json
      - run: dotnet restore --locked-mode -p:TreatWarningsAsErrors=true
      - run: dotnet format --verify-no-changes --no-restore
      - run: dotnet build --no-restore -warnaserror
      - run: dotnet test --no-build
```

```notes
11 = "Falha se o lock estiver desatualizado."
13 = "Nenhum aviso novo entra."
```

## incidente-entrega.log

{{quiz:c4-incident-1}}

# Extra: código gerado

- Geradores trabalham na compilação.
- Menos reflexão em execução.
- Examine os pacotes.

## ideia.md

```md
# Código que escreve código
- Um source generator acrescenta C# enquanto você compila.
- O `System.Text.Json` sabe gerar o serializador dos seus tipos.
- O gerador de logging faz o mesmo com métodos de log.
- Analyzers de terceiros vêm como pacotes NuGet.
- Um pacote de analyzers é código rodando no seu build: examine antes.
- Veja a documentação do .NET, "Source generation in System.Text.Json".
```

```notes
3 = "Escrito pelo compilador."
```

## Serializador.cs

```csharp
using System.Text.Json;
using System.Text.Json.Serialization;

var json = JsonSerializer.Serialize(new Chamado(12, "goteira"), Chamados.Default.Chamado);
Console.WriteLine(json);

var volta = JsonSerializer.Deserialize(json, Chamados.Default.Chamado);
Console.WriteLine(volta);

record Chamado(int Numero, string Assunto);

[JsonSerializable(typeof(Chamado))]
partial class Chamados : JsonSerializerContext;
```

```output
{"Numero":12,"Assunto":"goteira"}
Chamado { Numero = 12, Assunto = goteira }
```

```notes
4 = "Metadados gerados para `Chamado`."
13 = "O gerador preenche esta classe."
```
