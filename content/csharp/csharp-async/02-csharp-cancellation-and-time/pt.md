+++
title = "Cancelamento, prazos e tempo"
npc = "Mestre Evaristo Sineta"
hello = [
  "Quando o sino toca, o serviço para. Mas só para quem está ouvindo.",
  "Cancelar é um pedido educado. Passe o recado adiante, ou ninguém o recebe.",
]
after = "Bom. O token desce até o fim, toda chamada remota tem prazo, o relógio é injetado e todo laço sabe como acaba."

[techniques.csharp-pass-the-token-down]
name = "Passe o token adiante"
desc = "Todo método que recebe um `CancellationToken` o entrega às chamadas que faz."

[techniques.csharp-timeout-on-remote-calls]
name = "Um prazo em cada chamada remota"
desc = "Nenhuma espera por outra máquina é infinita: dê um limite e trate o estouro."

[techniques.csharp-inject-time-provider]
name = "Injete o TimeProvider"
desc = "O código recebe o relógio de fora, e o teste avança um relógio falso sem esperar."

[techniques.csharp-know-how-each-loop-ends]
name = "Saiba como cada laço termina"
desc = "Um laço de fundo tem um fim conhecido: o token, o canal fechado ou a condição."
+++

# Pedindo para parar

- `CancellationTokenSource` cancela.
- O `CancellationToken` avisa quem escuta.
- Cancelar não mata a thread.

## ideia.md

```md
# Pedindo para parar
- Quem manda parar usa um `CancellationTokenSource` e chama `Cancel`.
- Quem trabalha recebe o `Token` e consulta: `IsCancellationRequested` ou `ThrowIfCancellationRequested()`.
- A segunda lança `OperationCanceledException`.
- Muitas APIs aceitam o token e desistem sozinhas. `Task.Delay` lança `TaskCanceledException`, que herda de `OperationCanceledException`.
- Veja a documentação do .NET, "Cancellation in managed threads".
- Compare: na trilha Rust, "Async e await"; neste jogo, `crates/server/src/ws.rs` usa prazos do Tokio.
```

```notes
2 = "O dono do pedido."
5 = "Capture o tipo base e você pega os dois."
```

## Parar.cs

```csharp
using var fonte = new CancellationTokenSource();

try
{
    for (var lote = 1; lote <= 10; lote++)
    {
        fonte.Token.ThrowIfCancellationRequested();
        Console.WriteLine($"lote {lote}");
        if (lote == 3)
        {
            fonte.Cancel();
        }
    }
}
catch (OperationCanceledException)
{
    Console.WriteLine("parado");
}
```

```output
lote 1
lote 2
lote 3
parado
```

```notes
7 = "A consulta acontece no começo de cada volta."
11 = "Só muda um aviso; o laço precisa olhar."
```

## Sono.cs

```csharp
using var fonte = new CancellationTokenSource();
fonte.Cancel();

try
{
    await Task.Delay(1000, fonte.Token);
}
catch (OperationCanceledException erro)
{
    Console.WriteLine(erro.GetType().Name);
}
```

```output
TaskCanceledException
```

```notes
6 = "Token já cancelado: desiste sem esperar."
8 = "O tipo base cobre a exceção específica."
```

## incidente-relatorio.log

{{quiz:c1-incident-1}}

# Prazos

- `CancelAfter` cancela sozinho.
- `WaitAsync` desiste de esperar.
- Tokens podem ser ligados.

## ideia.md

```md
# Prazos
- `new CancellationTokenSource(TimeSpan)` ou `CancelAfter` disparam o cancelamento no tempo marcado.
- `task.WaitAsync(TimeSpan)` lança `TimeoutException` se o tempo passa, mas a operação original continua.
- `CreateLinkedTokenSource` junta o token de quem chamou ao seu prazo: qualquer um dos dois cancela.
- Veja a documentação do .NET, "Task cancellation".
```

```notes
2 = "O próprio trabalho recebe o aviso."
3 = "Desiste de esperar, não desiste do trabalho."
```

## Espera.cs

```csharp
var lenta = BuscarAsync();

try
{
    await lenta.WaitAsync(TimeSpan.FromMilliseconds(50));
}
catch (TimeoutException)
{
    Console.WriteLine("desisti de esperar");
}

Console.WriteLine(await lenta);

static async Task<string> BuscarAsync()
{
    await Task.Delay(1500);
    return "a busca terminou mesmo assim";
}
```

```output
desisti de esperar
a busca terminou mesmo assim
```

```notes
5 = "Limite de 50 ms para quem espera."
12 = "A task seguiu rodando."
```

## Ligado.cs

```csharp
using var pedido = new CancellationTokenSource();
using var ligada = CancellationTokenSource.CreateLinkedTokenSource(pedido.Token);
ligada.CancelAfter(TimeSpan.FromMilliseconds(50));

try
{
    await Task.Delay(3000, ligada.Token);
}
catch (OperationCanceledException)
{
    Console.WriteLine($"ligada {ligada.IsCancellationRequested}");
    Console.WriteLine($"pedido {pedido.IsCancellationRequested}");
}
```

```output
ligada True
pedido False
```

```notes
2 = "Se o pedido for cancelado, esta também é."
3 = "O prazo vale só para a filha."
```

## incidente-cotacao.log

{{quiz:c2-incident-1}}

# Tempo injetado

- `TimeProvider` é o relógio.
- `FakeTimeProvider` avança quando você manda.
- Testes não precisam esperar.

## ideia.md

```md
# Tempo injetado
- `TimeProvider.System` é o relógio de verdade; `GetUtcNow()` lê a hora.
- Receba um `TimeProvider` no construtor em vez de ler `DateTime.UtcNow`.
- Nos testes, o pacote `Microsoft.Extensions.TimeProvider.Testing` dá o `FakeTimeProvider`: `Advance` move a hora.
- `Task.Delay(prazo, relogio)` espera pelo relógio dado.
- Veja a documentação do .NET, "TimeProvider".
- Compare: o relógio injetado em `crates/server/src/clock.rs`.
```

```notes
4 = "Só o teste mexe no ponteiro."
```

## Cupom.cs

```csharp
#:package Microsoft.Extensions.TimeProvider.Testing
using Microsoft.Extensions.Time.Testing;

var relogio = new FakeTimeProvider();
var cupom = new Cupom(relogio, TimeSpan.FromMinutes(30));
Console.WriteLine(cupom.Vale());
relogio.Advance(TimeSpan.FromMinutes(31));
Console.WriteLine(cupom.Vale());

sealed class Cupom(TimeProvider relogio, TimeSpan prazo)
{
    private readonly DateTimeOffset _fim = relogio.GetUtcNow() + prazo;

    public bool Vale() => relogio.GetUtcNow() < _fim;
}
```

```output
True
False
```

```notes
7 = "Meia hora passa num instante."
12 = "O fim é calculado uma vez, na criação."
```

## Alarme.cs

```csharp
#:package Microsoft.Extensions.TimeProvider.Testing
using Microsoft.Extensions.Time.Testing;

var relogio = new FakeTimeProvider();
var espera = Task.Delay(TimeSpan.FromHours(1), relogio);
Console.WriteLine(espera.IsCompleted);
relogio.Advance(TimeSpan.FromHours(1));
await espera;
Console.WriteLine(espera.IsCompleted);
```

```output
False
True
```

```notes
5 = "Uma hora do relógio falso."
7 = "O teste não dorme."
```

## incidente-testes.log

{{quiz:c3-incident-1}}

# Até o fim da corrente

- Passe o token a cada chamada.
- `PeriodicTimer` repete sem acumular.
- Todo laço precisa de saída.

## ideia.md

```md
# Até o fim da corrente
- Receber um token e não usá-lo é prometer e não cumprir.
- HTTP, banco e canais têm versões que aceitam o token.
- `PeriodicTimer.WaitForNextTickAsync(token)` espera o próximo tique; cancelado, lança `OperationCanceledException`.
- Um laço de fundo deve sair pelo token, e quem o encerra espera a task acabar.
- Veja a documentação do .NET, "Task cancellation".
```

```notes
3 = "Cada camada entrega o token à próxima."
5 = "Encerrar é pedir e esperar."
```

## Ronda.cs

```csharp
using var fonte = new CancellationTokenSource();
using var marcador = new PeriodicTimer(TimeSpan.FromMilliseconds(20));
var voltas = 0;

try
{
    while (await marcador.WaitForNextTickAsync(fonte.Token))
    {
        voltas++;
        Console.WriteLine($"ronda {voltas}");
        if (voltas == 3)
        {
            fonte.Cancel();
        }
    }
}
catch (OperationCanceledException)
{
    Console.WriteLine("fim da ronda");
}
```

```output
ronda 1
ronda 2
ronda 3
fim da ronda
```

```notes
7 = "Espera o tique ou o aviso."
17 = "A saída passa por aqui."
```

## Carta.cs

```csharp
using var fonte = new CancellationTokenSource(TimeSpan.FromMilliseconds(50));

try
{
    await PedirAsync(fonte.Token);
}
catch (OperationCanceledException)
{
    Console.WriteLine("cozinha avisada");
}

static Task PedirAsync(CancellationToken token) => CozinharAsync(token);

static async Task CozinharAsync(CancellationToken token)
{
    await Task.Delay(3000, token);
    Console.WriteLine("prato pronto");
}
```

```output
cozinha avisada
```

```notes
12 = "Só repassa, e isso basta."
16 = "Quem espera de fato usa o token."
```

## armadilha-entrega.cs

{{quiz:c4-trap-1}}

## incidente-desligamento.log

{{quiz:c4-incident-1}}

# Extra: cooperativo

- Não há como matar uma thread com segurança.
- `Register` avisa um código antigo.
- Cancelar é cooperar.

## ideia.md

```md
# Extra: cooperativo
- O .NET moderno não suporta `Thread.Abort`: a chamada lança `PlatformNotSupportedException`. Uma thread parada no meio deixaria dados pela metade.
- Por isso o código coopera: olha o token em pontos seguros.
- `token.Register(acao)` roda uma ação no momento do cancelamento, para APIs que não aceitam token.
- Descarte o registro quando não precisar mais dele.
- Veja a documentação do .NET, "Cancellation in managed threads".
```

```notes
4 = "Serve para fechar uma conexão antiga, por exemplo."
```

## Registro.cs

```csharp
using var fonte = new CancellationTokenSource();
using var registro = fonte.Token.Register(() => Console.WriteLine("porta fechada"));

Console.WriteLine("antes");
fonte.Cancel();
Console.WriteLine("depois");
```

```output
antes
porta fechada
depois
```

```notes
2 = "A ação fica guardada até o cancelamento."
5 = "Ela roda dentro desta chamada."
```
