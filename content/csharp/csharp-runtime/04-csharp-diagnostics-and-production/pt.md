+++
title = "Diagnóstico e produção"
npc = "Mestra Guiomar Vigia"
hello = [
  "Lá fora não há depurador esperando por você.",
  "Meça, observe e saiba desligar sem perder o que estava a caminho.",
]
after = "Boa vigia. Agora o sistema conta o que faz."

[techniques.csharp-benchmark-with-benchmarkdotnet]
name = "Medir com BenchmarkDotNet"
desc = "Um número com margem de erro, medido em build de Release, antes de escolher o código."

[techniques.csharp-emit-metrics-and-traces]
name = "Emitir métricas e rastros"
desc = "Contadores dizem quanto, rastros dizem por onde, sem um valor novo de etiqueta por pedido."

[techniques.csharp-drain-before-shutdown]
name = "Esvaziar antes de desligar"
desc = "Parar de aceitar, terminar o que começou e sair antes que o prazo acabe."
+++

# Meça, não adivinhe

- Um cronômetro engana.
- Meça em Release.
- Leia a margem.

## ideia.md

```md
# Medições
- A primeira chamada paga a compilação do JIT: um `Stopwatch` usado uma vez mede isso também.
- O BenchmarkDotNet repete, aquece e calcula a margem. Rode com `dotnet run -c Release`.
- `[GlobalSetup]` prepara os dados fora do método medido.
- `[MemoryDiagnoser]` mostra o quanto se aloca.
- Devolva o resultado, para o JIT não jogar o trabalho fora.
- Compare `Mean` junto com `Error`.
- Compare: o passo do tamanho do `.wasm` em `.github/workflows/ci.yml` (ADR 037), o mesmo hábito de medir o que se entrega.
- Veja a documentação do BenchmarkDotNet.
```

```notes
3 = "Sem Release, o número não vale."
```

## preparar.sh

```bash
dotnet add package BenchmarkDotNet --version 0.16.0-preview.2
dotnet run -c Release
```

```notes
1 = "Versão que roda no .NET 11."
```

## JuncaoBenchmarks.cs

```csharp
using System.Text;
using BenchmarkDotNet.Attributes;
using BenchmarkDotNet.Running;

BenchmarkRunner.Run<JuncaoBenchmarks>();

[MemoryDiagnoser]
public class JuncaoBenchmarks
{
    private string[] _palavras = [];

    [GlobalSetup]
    public void Preparar() => _palavras = Enumerable.Repeat("caixa", 100).ToArray();

    [Benchmark(Baseline = true)]
    public string Concatenacao()
    {
        var texto = "";
        foreach (var palavra in _palavras)
        {
            texto += palavra;
        }

        return texto;
    }

    [Benchmark]
    public string Construtor()
    {
        var construtor = new StringBuilder();
        foreach (var palavra in _palavras)
        {
            construtor.Append(palavra);
        }

        return construtor.ToString();
    }
}
```

```notes
12 = "Fora da medida."
15 = "Os outros são comparados com este."
```

## resultado.txt

```text
| Method        | Mean       | Error    | StdDev   | Ratio | Gen0   | Gen1   | Allocated | Alloc Ratio |
| Concatenacao  | 2,481.4 ns | 49.10 ns | 41.00 ns |  1.00 | 6.3324 | 0.0153 |  51.73 KB |        1.00 |
| Construtor    |   316.5 ns |  2.27 ns |  2.02 ns |  0.13 | 0.2961 | 0.0005 |   2.42 KB |        0.05 |
```

```notes
3 = "Cerca de um oitavo do tempo."
```

## armadilha-leitura.cs

{{quiz:c1-trap-1}}

## incidente-cronometro.log

{{quiz:c1-incident-1}}

# Olhe um processo rodando

- Contadores mostram.
- Rastro aponta.
- Dump fotografa.

## ideia.md

```md
# Ferramentas
- `dotnet-counters` lê os números do runtime: `monitor` mostra ao vivo, `collect` grava um arquivo.
- `dotnet-trace` grava o que o processo fez, para ver onde o tempo foi.
- `dotnet-dump` guarda a memória e as threads de um instante; bom para um processo parado.
- Instale com `dotnet tool install --global` e o nome da ferramenta.
- Veja a documentação do .NET, "dotnet-counters" e "dotnet-trace".
```

## comandos.sh

```bash
dotnet-counters ps
dotnet-counters collect --process-id 4131 --format csv -o noite.csv --duration 00:00:05 --counters System.Runtime
dotnet-trace collect --process-id 4131
dotnet-dump collect --process-id 4131
```

```notes
1 = "Lista os processos."
2 = "4131 é o exemplo de id."
```

## noite.csv

```text
Timestamp,Provider,Counter Name,Counter Type,Mean/Increment
12/28/2026 01:30:48,System.Runtime,dotnet.thread_pool.thread.count ({thread}),Metric,2
12/28/2026 01:30:48,System.Runtime,dotnet.thread_pool.queue.length ({work_item}),Metric,0
12/28/2026 01:30:48,System.Runtime,dotnet.gc.heap.total_allocated (By / 1 sec),Rate,37917304
12/28/2026 01:30:48,System.Runtime,dotnet.gc.collections ({collection} / 1 sec)[gc.heap.generation=gen0],Rate,4
12/28/2026 01:30:48,System.Runtime,dotnet.process.memory.working_set (By),Metric,59850752
```

```notes
4 = "Bytes alocados por segundo."
```

## travado.txt

```text
// trecho de um dump no Linux, com colunas e quadros cortados
$ dotnet-dump analyze core
> syncblk
MonitorHeld Recursion  Owning Thread Info  SyncBlock Owner
          1         1  9a   6              System.Object
> clrstack -all
OS Thread Id: 0x9a
System.Threading.Thread.Sleep(Int32)
Program+<>c__DisplayClass0_0.<<Main>$>b__1() [Travado.cs @ 4]
OS Thread Id: 0x9b
System.Threading.Monitor.Enter(System.Object)
Program.<<Main>$>g__Cobrar|0_0(System.Object) [Travado.cs @ 11]
OS Thread Id: 0x9c
System.Threading.Monitor.Enter(System.Object)
Program.<<Main>$>g__Cobrar|0_0(System.Object) [Travado.cs @ 11]
```

```notes
5 = "Uma thread segura o lock."
12 = "Outra espera para entrar."
```

## incidente-extrato.log

{{quiz:c2-incident-1}}

# Métricas e rastros

- Contador soma.
- Rastro segue.
- Etiquetas custam.

## ideia.md

```md
# Sinais
- `Meter` cria os instrumentos. `Counter` só soma; `UpDownCounter` sobe e desce.
- `CreateObservableGauge` pergunta o valor atual quando alguém coleta, como o número de conexões abertas.
- `ActivitySource` abre um trecho de rastro. Sem ninguém escutando, `StartActivity` devolve `null`.
- Cada combinação de valores de etiqueta vira uma série: use poucos valores.
- O OpenTelemetry coleta esses sinais e os envia.
- Veja a documentação do .NET, "Creating metrics".
```

## Sinais.cs

```csharp
using System.Diagnostics;
using System.Diagnostics.Metrics;

var medidor = new Meter("Loja.Pedidos");
var pedidos = medidor.CreateCounter<int>("pedidos.feitos");
var feitos = 0;

using var leitor = new MeterListener();
leitor.InstrumentPublished = (instrumento, ouvinte) =>
{
    if (instrumento.Meter.Name == "Loja.Pedidos")
    {
        ouvinte.EnableMeasurementEvents(instrumento);
    }
};
leitor.SetMeasurementEventCallback<int>((instrumento, valor, tags, estado) => feitos += valor);
leitor.Start();

var fonte = new ActivitySource("Loja.Pedidos");
var spans = new List<string>();
using var espiao = new ActivityListener
{
    ShouldListenTo = origem => origem.Name == "Loja.Pedidos",
    Sample = (ref ActivityCreationOptions<ActivityContext> _) => ActivitySamplingResult.AllData,
    ActivityStopped = atividade => spans.Add(atividade.OperationName),
};
ActivitySource.AddActivityListener(espiao);

for (var id = 1; id <= 3; id++)
{
    using var span = fonte.StartActivity("cobrar");
    span?.SetTag("pedido.id", id);
    pedidos.Add(1, new KeyValuePair<string, object?>("meio", "pix"));
}

Console.WriteLine($"pedidos {feitos}");
Console.WriteLine($"spans {spans.Count}");
```

```output
pedidos 3
spans 3
```

```notes
32 = "O `?.` cobre o caso sem ouvinte."
```

## incidente-painel.log

{{quiz:c3-incident-1}}

# Saúde e parada limpa

- Vivo não é pronto.
- Termine o começado.
- Respeite o prazo.

## ideia.md

```md
# Saúde e desligamento
- Há duas perguntas: o processo responde? Ele pode receber pedidos?
- A resposta de vivo não deve depender do banco.
- Ao receber `SIGTERM`, o host para de aceitar e espera o que está em andamento, até `HostOptions.ShutdownTimeout` (30 s por padrão).
- O `docker stop` espera 10 s por padrão antes de matar.
- O sinal precisa chegar ao app: use `ENTRYPOINT` na forma de lista.
- Em um script de shell, `exec` põe o próximo programa no lugar do shell.
- Veja a documentação do .NET, "Health checks in ASP.NET Core".
```

## Saude.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
using Microsoft.AspNetCore.Diagnostics.HealthChecks;
using Microsoft.AspNetCore.TestHost;
using Microsoft.Extensions.Diagnostics.HealthChecks;

var construtor = WebApplication.CreateBuilder(args);
construtor.Logging.ClearProviders();
construtor.WebHost.UseTestServer();
construtor.Services.AddHealthChecks()
    .AddCheck("banco", () => HealthCheckResult.Unhealthy(), tags: ["pronto"]);
var app = construtor.Build();

app.MapHealthChecks("/health/live", new HealthCheckOptions { Predicate = _ => false });
app.MapHealthChecks("/health/ready", new HealthCheckOptions
{
    Predicate = teste => teste.Tags.Contains("pronto"),
});

await app.StartAsync();
var cliente = app.GetTestClient();
foreach (var caminho in new[] { "/health/live", "/health/ready" })
{
    var resposta = await cliente.GetAsync(caminho);
    Console.WriteLine($"{caminho} {(int)resposta.StatusCode}");
}

await app.StopAsync();
```

```output
/health/live 200
/health/ready 503
```

```notes
2 = "O jogo já fixa a versão. No seu computador, escreva `#:package Microsoft.AspNetCore.TestHost@11.0.1`."
14 = "Nenhum teste: só prova que responde."
```

## Esvaziar.cs

```csharp
using System.Threading.Channels;

var tarefas = Channel.CreateUnbounded<int>();
var feitas = 0;
var operario = Task.Run(async () =>
{
    await foreach (var tarefa in tarefas.Reader.ReadAllAsync())
    {
        await Task.Delay(10);
        feitas++;
    }
});

for (var tarefa = 1; tarefa <= 5; tarefa++)
{
    tarefas.Writer.TryWrite(tarefa);
}

tarefas.Writer.Complete();
await operario;
Console.WriteLine($"feitas {feitas} de 5");
```

```output
feitas 5 de 5
```

```notes
19 = "Nada novo entra; o resto é feito."
```

## Dockerfile

```text
FROM mcr.microsoft.com/dotnet/aspnet:11.0
WORKDIR /app
COPY publish/ .
ENTRYPOINT ["dotnet", "Loja.dll"]
```

```notes
4 = "Forma de lista: o app recebe o sinal."
```

## incidente-implantacao.log

{{quiz:c4-incident-1}}

# Extra: exportar e comparar

- Exporte os sinais.
- Conte as comparações.
- Indexe antes.

## ideia.md

```md
# Mais
- Um exportador do OpenTelemetry leva métricas e rastros a um coletor, por OTLP.
- Procurar em uma lista compara item por item; um `HashSet` vai pelo hash.
- `ToDictionary` monta um índice por chave antes de um laço de buscas.
- Veja a documentação do .NET, "Add distributed tracing instrumentation".
```

## Buscas.cs

```csharp
var numeros = Enumerable.Range(1, 1000).ToList();
var contador = new Contagem();
var indice = new HashSet<int>(numeros, contador);

contador.Chamadas = 0;
numeros.Contains(1000, contador);
Console.WriteLine($"lista {contador.Chamadas}");

contador.Chamadas = 0;
indice.Contains(1000);
Console.WriteLine($"conjunto {contador.Chamadas}");

class Contagem : IEqualityComparer<int>
{
    public int Chamadas;

    public bool Equals(int esquerdo, int direito)
    {
        Chamadas++;
        return esquerdo == direito;
    }

    public int GetHashCode(int valor) => valor;
}
```

```output
lista 1000
conjunto 1
```

```notes
6 = "O último é o pior caso da lista."
```
