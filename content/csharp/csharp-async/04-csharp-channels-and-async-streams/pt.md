+++
title = "Channels e streams assíncronos"
npc = "Mestre Honório Esteira"
hello = [
  "A esteira leva as caixas de um lado ao outro. E se o outro lado cansar?",
  "Quem produz mais rápido do que se consome enche o armazém até o teto.",
]
after = "Bom. Canal com limite, paralelismo com teto e um fim combinado para quem escreve e quem lê."

[techniques.csharp-bounded-channel]
name = "Canal com capacidade"
desc = "Limite a fila, para quem produz rápido esperar ou descartar em vez de encher a memória."

[techniques.csharp-bound-parallelism]
name = "Teto de paralelismo"
desc = "Ao disparar muitos trabalhos, fixe `MaxDegreeOfParallelism` no que o destino aguenta."

[techniques.csharp-end-the-channel-on-both-sides]
name = "Feche o canal dos dois lados"
desc = "Quem escreve completa o canal, com erro se houver, e quem para de ler avisa quem escreve."
+++

# Canais

- Um canal liga quem produz a quem consome.
- Com capacidade, quem escreve espera.
- `Complete` diz que acabou.

## ideia.md

```md
# Canais
- `Channel.CreateBounded<T>(n)` cria uma fila que guarda no máximo `n` itens.
- O modo padrão, `BoundedChannelFullMode.Wait`, faz `WriteAsync` esperar vaga.
- `Writer.Complete()` avisa que não vem mais nada.
- `await foreach` sobre `Reader.ReadAllAsync()` termina quando o canal é completado e esvaziado.
- Veja a documentação do .NET, "System.Threading.Channels library".
- Compare: na trilha Rust, "Canais e estado compartilhado"; neste jogo, `crates/server/src/ws.rs` usa canais do Tokio.
```

```notes
3 = "A espera do produtor é o freio."
4 = "Sem isso, o consumidor espera para sempre."
```

## Esteira.cs

```csharp
using System.Threading.Channels;

var canal = Channel.CreateBounded<int>(2);

var produtor = Task.Run(async () =>
{
    for (var caixa = 1; caixa <= 5; caixa++)
    {
        await canal.Writer.WriteAsync(caixa);
    }

    canal.Writer.Complete();
});

var soma = 0;
await foreach (var caixa in canal.Reader.ReadAllAsync())
{
    soma += caixa;
}

await produtor;
Console.WriteLine(soma);
```

```output
15
```

```notes
3 = "Cabem só duas caixas de cada vez."
12 = "Fim combinado."
21 = "Esperar o produtor traz a falha dele."
```

## Cheio.cs

```csharp
using System.Threading.Channels;

var canal = Channel.CreateBounded<string>(2);

Console.WriteLine(canal.Writer.TryWrite("um"));
Console.WriteLine(canal.Writer.TryWrite("dois"));
Console.WriteLine(canal.Writer.TryWrite("três"));
Console.WriteLine(canal.Reader.Count);
```

```output
True
True
False
2
```

```notes
7 = "Sem vaga, `TryWrite` responde `false` na hora."
```

## incidente-leitor.log

{{quiz:c1-incident-1}}

# Streams assíncronos

- `IAsyncEnumerable<T>` entrega aos poucos.
- `await foreach` consome.
- O token entra por um atributo.

## ideia.md

```md
# Streams assíncronos
- Um método `async` que devolve `IAsyncEnumerable<T>` usa `yield return`.
- Ele só avança quando o consumidor pede o próximo item.
- O parâmetro `[EnumeratorCancellation] CancellationToken` recebe o token passado em `WithCancellation`.
- Veja a documentação do .NET, "Generate and consume async streams".
```

```notes
3 = "O produtor para enquanto ninguém pede."
4 = "Assim o consumidor cancela o produtor."
```

## Paginas.cs

```csharp
await foreach (var pagina in LerAsync())
{
    Console.WriteLine($"recebi {pagina}");
}

static async IAsyncEnumerable<string> LerAsync()
{
    for (var n = 1; n <= 3; n++)
    {
        await Task.Delay(10);
        Console.WriteLine($"gerei {n}");
        yield return $"página {n}";
    }
}
```

```output
gerei 1
recebi página 1
gerei 2
recebi página 2
gerei 3
recebi página 3
```

```notes
12 = "Pausa aqui até pedirem o próximo."
```

## Corte.cs

```csharp
using System.Runtime.CompilerServices;

using var fonte = new CancellationTokenSource();

try
{
    await foreach (var n in ContarAsync().WithCancellation(fonte.Token))
    {
        Console.WriteLine(n);
        if (n == 2)
        {
            fonte.Cancel();
        }
    }
}
catch (OperationCanceledException)
{
    Console.WriteLine("corte");
}

static async IAsyncEnumerable<int> ContarAsync([EnumeratorCancellation] CancellationToken token = default)
{
    for (var n = 1; ; n++)
    {
        await Task.Delay(10, token);
        yield return n;
    }
}
```

```output
1
2
corte
```

```notes
7 = "O token viaja até o método."
25 = "Cancelado, este atraso lança."
```

## incidente-feed.log

{{quiz:c2-incident-1}}

# Paralelismo com teto

- `Parallel.ForEachAsync` limita quantos rodam.
- `Task.WhenEach` entrega quem termina.
- Ordene antes de imprimir.

## ideia.md

```md
# Paralelismo com teto
- `Task.WhenAll` sobre uma lista grande inicia tudo de uma vez.
- `Parallel.ForEachAsync` com `MaxDegreeOfParallelism` mantém no máximo esse número em andamento.
- `Task.WhenEach` (.NET 9) devolve as tasks conforme terminam; a ordem depende de quem acaba primeiro.
- Veja a documentação do .NET, "Parallel.ForEachAsync" e "Task.WhenEach".
```

```notes
3 = "O teto vale para o banco, a API, o disco."
```

## Lotes.cs

```csharp
var trava = new Lock();
var ativos = 0;
var pico = 0;
using var juntos = new Barrier(3);
var opcoes = new ParallelOptions { MaxDegreeOfParallelism = 3 };

await Parallel.ForEachAsync(Enumerable.Range(1, 9), opcoes, async (_, token) =>
{
    lock (trava)
    {
        pico = Math.Max(pico, ++ativos);
    }

    await Task.Run(() => juntos.SignalAndWait(), token);

    lock (trava)
    {
        ativos--;
    }
});

Console.WriteLine($"pico {pico}");
```

```output
pico 3
```

```notes
5 = "Nunca mais de três ao mesmo tempo."
14 = "Cada trio espera estar completo, para o pico aparecer."
```

## Chegada.cs

```csharp
var tarefas = new[]
{
    ViagemAsync("barco", 600),
    ViagemAsync("balsa", 20),
};

await foreach (var pronta in Task.WhenEach(tarefas))
{
    Console.WriteLine(await pronta);
}

static async Task<string> ViagemAsync(string nome, int ms)
{
    await Task.Delay(ms);
    return $"{nome} chegou";
}
```

```output
balsa chegou
barco chegou
```

```notes
7 = "Quem termina primeiro sai primeiro; a folga de tempo é grande."
```

## incidente-banco.log

{{quiz:c3-incident-1}}

# Contrapressão e encerramento

- Fila sem limite cresce sem parar.
- Descartar também é uma escolha.
- Ao encerrar, esvazie.

## ideia.md

```md
# Contrapressão e encerramento
- `Channel.CreateUnbounded<T>` aceita tudo; se o consumidor for mais lento, a memória cresce.
- Com capacidade, `Wait` faz o produtor esperar; `DropOldest`, `DropNewest` e `DropWrite` descartam.
- Encerrar bem: parar de aceitar, completar o canal e esperar o consumidor acabar o que há.
- Se o consumidor falha, complete o canal com a exceção ou cancele o produtor, senão ele espera para sempre.
```

```notes
3 = "Descarte só o que o negócio permite perder."
5 = "`Writer.Complete(erro)` leva a falha ao outro lado."
```

## Recentes.cs

```csharp
using System.Threading.Channels;

var opcoes = new BoundedChannelOptions(3) { FullMode = BoundedChannelFullMode.DropOldest };
var canal = Channel.CreateBounded<int>(opcoes);

for (var leitura = 1; leitura <= 10; leitura++)
{
    canal.Writer.TryWrite(leitura);
}

canal.Writer.Complete();

await foreach (var leitura in canal.Reader.ReadAllAsync())
{
    Console.Write($"{leitura} ");
}
```

```output
8 9 10
```

```notes
3 = "Para medidas em tempo real, o antigo pode sair."
```

## Drenagem.cs

```csharp
using System.Threading.Channels;

var canal = Channel.CreateBounded<string>(4);
var consumidor = Task.Run(async () =>
{
    var feitas = 0;
    await foreach (var ordem in canal.Reader.ReadAllAsync())
    {
        await Task.Delay(10);
        feitas++;
    }

    return feitas;
});

foreach (var ordem in new[] { "a", "b", "c", "d", "e", "f" })
{
    await canal.Writer.WriteAsync(ordem);
}

canal.Writer.Complete();
Console.WriteLine($"encerrando, feitas: {await consumidor}");
```

```output
encerrando, feitas: 6
```

```notes
21 = "Primeiro fecha a porta."
22 = "Depois espera o último item."
```

## armadilha-registro.cs

{{quiz:c4-trap-1}}

## incidente-produtor.log

{{quiz:c4-incident-1}}

# Extra: cadeias de canais

- Um estágio lê de um canal e escreve em outro.
- Cada um completa o seu.
- `Pipelines` é para bytes.

## ideia.md

```md
# Extra: cadeias de canais
- Numa cadeia, cada estágio lê de um canal, transforma e escreve no próximo.
- Quando a entrada termina, o estágio completa a própria saída, e o fim se propaga.
- `System.IO.Pipelines` é outra biblioteca, para ler bytes de rede com pouca cópia; aqui fica só a ideia.
- Veja a documentação do .NET, "System.Threading.Channels library".
```

```notes
3 = "Cada dono fecha o que escreve."
```

## Cadeia.cs

```csharp
using System.Threading.Channels;

var crus = Channel.CreateBounded<int>(2);
var assados = Channel.CreateBounded<string>(2);

var entrada = Task.Run(async () =>
{
    foreach (var id in new[] { 1, 2, 3 })
    {
        await crus.Writer.WriteAsync(id);
    }

    crus.Writer.Complete();
});

var forno = Task.Run(async () =>
{
    await foreach (var id in crus.Reader.ReadAllAsync())
    {
        await assados.Writer.WriteAsync($"pão {id}");
    }

    assados.Writer.Complete();
});

await foreach (var pronto in assados.Reader.ReadAllAsync())
{
    Console.WriteLine(pronto);
}

await Task.WhenAll(entrada, forno);
```

```output
pão 1
pão 2
pão 3
```

```notes
23 = "O fim passa para o estágio seguinte."
```
