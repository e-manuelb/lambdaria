+++
title = "CLR, IL e o JIT"
npc = "Mestre Amadeu Torno"
hello = [
  "A peça sai da forja bruta e só ganha a forma final no torno, quando se sabe onde vai ser usada.",
  "Seu código também: primeiro vira IL, depois código de máquina.",
]
after = "Bom. Saiba quando o código é compilado, aqueça antes de medir e só publique nativo depois de ouvir os avisos."

[techniques.csharp-trim-check-before-native-aot]
name = "Native AOT só depois de checar o corte"
desc = "Antes de publicar com Native AOT, resolva os avisos de trimming e de AOT e teste o binário publicado, não só o `dotnet build`."

[techniques.csharp-warm-up-before-judging]
name = "Aquecer antes de julgar o tempo"
desc = "Deixe o código rodar várias vezes antes de medir, para o JIT por camadas chegar à versão otimizada."

[techniques.csharp-ready-to-run-for-cold-start]
name = "ReadyToRun para partir mais rápido"
desc = "Publique com ReadyToRun para levar código de máquina junto com o IL e o JIT trabalhar menos na partida."
+++

# Do C# à máquina

- O compilador gera IL.
- O JIT compila na execução.
- Cada método, na primeira vez.

## ideia.md

```md
# Do C# à máquina
- O compilador de C# não gera código do processador. Ele gera **IL** (linguagem intermediária) e metadados, dentro de um `.dll`.
- O **CLR** é o runtime que carrega esse arquivo. O **JIT** (just-in-time) traduz o IL em código de máquina na execução.
- Em geral, um método só é compilado quando é chamado pela primeira vez. O código gerado é reaproveitado depois.
- A máquina que roda decide o código final: o JIT conhece o processador que está ali.
- No IL, `ldarg.0` empilha o primeiro argumento e `ldarg.1` o segundo.
- Um disassembler de IL mostra o que o compilador gerou.
- Veja a documentação do .NET, "Managed execution process".
- Compare: o servidor da Lambdaria, em Rust, é compilado antes, com `cargo build --release` em `crates/server/Dockerfile`. Já o mestre `java-code-to-jvm`, da trilha Java, segue caminho parecido ao do C#: bytecode primeiro, JIT na execução.
```

```notes
2 = "Antes da execução, só IL."
```

## PrimeiraChamada.cs

```csharp
using System.Runtime;

static long Compilados() => JitInfo.GetCompiledMethodCount(currentThread: true);
static int Dobro(int valor) => valor + valor;

Compilados();
long inicio = Compilados();
int primeiro = Dobro(4);
long depoisDaPrimeira = Compilados();
int segundo = Dobro(5);
long depoisDaSegunda = Compilados();

Console.WriteLine($"resultados: {primeiro} {segundo}");
Console.WriteLine($"a 1a chamada compilou algo: {depoisDaPrimeira > inicio}");
Console.WriteLine($"a 2a chamada compilou algo: {depoisDaSegunda > depoisDaPrimeira}");
```

```output
resultados: 8 10
a 1a chamada compilou algo: True
a 2a chamada compilou algo: False
```

```notes
3 = "Conta o que o JIT compilou nesta thread."
8 = "Primeira vez: o JIT entra em ação."
10 = "O código já está pronto."
```

## dobro.il.txt

```text
// static int Dobro(int valor) => valor + valor;
IL_0000: ldarg.0
IL_0001: ldarg.0
IL_0002: add
IL_0003: ret
```

```notes
2 = "Empilha o argumento 0."
4 = "Soma os dois do topo da pilha."
```

# Compilação por camadas

- Primeiro rápido, depois bom.
- Medir cedo engana.
- O perfil guia a otimização.

## ideia.md

```md
# Compilação por camadas
- Na primeira vez, o JIT gera código depressa, quase sem otimizar (camada 0), para o programa começar logo.
- Um método chamado muitas vezes (a partir de 30) é recompilado em segundo plano, agora otimizado (camada 1).
- Um laço longo pode trocar de versão no meio da execução (on-stack replacement).
- **PGO dinâmico:** a primeira camada anota quais tipos e caminhos aparecem, e a versão otimizada aposta nos mais comuns.
- Por isso as primeiras chamadas são mais lentas. Uma medição feita ali mede o JIT junto.
- `DOTNET_TieredCompilation=0` desliga as camadas: cada método sai otimizado já na primeira vez, e a partida fica mais cara.
- Veja a documentação do .NET, "Tiered compilation".
```

```notes
5 = "O código frio não é o código final."
```

## Aquecimento.cs

```csharp
var ajuste = Environment.GetEnvironmentVariable("DOTNET_TieredCompilation") ?? "(sem valor)";
Console.WriteLine($"DOTNET_TieredCompilation: {ajuste}");

long aquecimento = 0;
for (var i = 0; i < 1_000; i++)
{
    aquecimento += Pontos(i);
}

long medido = 0;
for (var i = 0; i < 100_000; i++)
{
    medido += Pontos(i);
}

Console.WriteLine($"total do aquecimento: {aquecimento}");
Console.WriteLine($"total medido: {medido}");

static long Pontos(int numero) => numero * 31L % 97;
```

```output
DOTNET_TieredCompilation: 0
total do aquecimento: 48017
total medido: 4800040
```

```notes
5 = "Aquecimento: resultado descartado do tempo."
11 = "É este trecho que se mediria."
```

## incidente-medicao.log

{{quiz:c2-incident-1}}

# ReadyToRun e Native AOT

- Compilar antes encurta a partida.
- Native AOT dispensa o JIT.
- Cortar código pede atenção.

## ideia.md

```md
# ReadyToRun e Native AOT
- **ReadyToRun** põe código de máquina no `.dll`, junto do IL. O JIT continua e o arquivo cresce.
- **Native AOT** gera um executável nativo, sem JIT nem .NET instalado.
- AOT corta código que parece sem uso (**trimming**). Reflexão sobre tipos invisíveis ao compilador pode falhar.
- Avisos `IL2xxx` (corte) e `IL3xxx` (AOT) apontam esses lugares. `[DynamicallyAccessedMembers]` diz ao cortador quais membros guardar.
- `JsonSerializerContext` gera a serialização de JSON na compilação, sem reflexão.
- Um app de arquivo (`dotnet run App.cs`) vem com `PublishAot` ligado.
- Documentação do .NET: "ReadyToRun deployment overview" e "Native AOT deployment overview".
```

```notes
4 = "O que não se vê pode sumir."
```

## Loja.csproj

```xml
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net11.0</TargetFramework>
    <PublishReadyToRun>true</PublishReadyToRun>
    <RuntimeIdentifier>linux-x64</RuntimeIdentifier>
  </PropertyGroup>
</Project>
```

```notes
5 = "Código de máquina junto do IL."
6 = "O código nativo é para um alvo."
```

## publicar.sh

```bash
# ReadyToRun
dotnet publish -c Release -r linux-x64 -p:PublishReadyToRun=true
# Native AOT
dotnet publish -c Release -r linux-x64 -p:PublishAot=true
```

```notes
4 = "Leia os avisos IL e rode o binário."
```

## armadilha-reembolso.cs

{{quiz:c3-trap-1}}

## incidente-partida.log

{{quiz:c3-incident-1}}

## incidente-exportador.log

{{quiz:c3-incident-2}}

# Async dentro do runtime

- O padrão é a máquina de estados.
- Runtime-async é opção.
- Muda a pilha e as alocações.

## ideia.md

```md
# Async dentro do runtime
- Sem opção nenhuma, o compilador de C# reescreve cada método `async` como uma **máquina de estados** em IL.
- No .NET 11 existe o **runtime-async**: o próprio runtime suspende e retoma o método. O IL fica perto de um método comum.
- No seu projeto ele é opcional: `<Features>runtime-async=on</Features>`.
- A chamada `await` e os `Task` continuam iguais no código-fonte.
- A pilha de um método retomado perde os quadros de `AsyncStateMachineBox`, e há menos objetos por suspensão.
- Conte alocações no seu próprio caso antes de prometer ganho.
- Veja a documentação do .NET, "What's new in the .NET 11 runtime".
```

```notes
3 = "Sem isso, nada muda."
```

## Maquina.cs

```csharp
using System.Reflection;
using System.Runtime.CompilerServices;

var metodo = ((Func<Task<int>>)Total).Method;
var maquina = metodo.GetCustomAttribute<AsyncStateMachineAttribute>();

Console.WriteLine($"maquina de estados do compilador: {maquina is not null}");
Console.WriteLine($"total: {await Total()}");

static async Task<int> Total()
{
    await Task.Yield();
    return 42;
}
```

```output
maquina de estados do compilador: True
total: 42
```

```notes
5 = "O atributo marca o método reescrito."
```

## pilhas.txt

```text
// pilha depois de um await, compilação padrão
at Program.<<Main>$>g__Interno|0_0()
at ...AsyncTaskMethodBuilder`1.AsyncStateMachineBox`1.MoveNext(...)
at System.Threading.Tasks.Task.RunContinuations(Object continuationObject)

// mesmo programa com runtime-async=on
at Program.<<Main>$>g__Interno|0_0()
at System.Threading.Tasks.Task.RunContinuations(Object continuationObject)
```

```notes
3 = "Quadro criado pela máquina de estados."
```

# Extra: carregando assemblies

- Um contexto agrupa assemblies.
- Alguns podem sair da memória.
- Referências seguram o contexto.

## ideia.md

```md
# Carregando assemblies
- Um **assembly** é o `.dll` carregado, com seus tipos. O runtime o carrega dentro de um `AssemblyLoadContext`.
- O app e as bibliotecas dele ficam no contexto `Default`, que dura o processo inteiro.
- Um contexto com `isCollectible: true` serve para plugins: chame `Unload()` quando terminar.
- O descarregamento é cooperativo: acontece depois, quando nada mais referencia tipos, objetos ou threads do contexto.
- O mesmo arquivo carregado em dois contextos dá tipos diferentes.
- Native AOT não carrega assemblies novos em execução.
- Veja a documentação do .NET, "Understanding AssemblyLoadContext".
```

```notes
4 = "Unload é um pedido, não um corte."
```

## Contextos.cs

```csharp
using System.Runtime.Loader;

var extensoes = new AssemblyLoadContext("extensoes", isCollectible: true);

Console.WriteLine($"contexto padrao: {AssemblyLoadContext.Default.Name}");
Console.WriteLine($"novo contexto: {extensoes.Name}");
Console.WriteLine($"pode ser descarregado: {extensoes.IsCollectible}");
Console.WriteLine($"assemblies nele: {extensoes.Assemblies.Count()}");
extensoes.Unload();
```

```output
contexto padrao: Default
novo contexto: extensoes
pode ser descarregado: True
assemblies nele: 0
```

```notes
3 = "Um contexto separado e descartável."
9 = "Pede o descarregamento."
```
