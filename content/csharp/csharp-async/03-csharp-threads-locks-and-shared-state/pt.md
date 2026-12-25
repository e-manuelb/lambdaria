+++
title = "Threads, locks e estado compartilhado"
npc = "Mestra Quitéria Cadeado"
hello = [
  "Duas mãos no mesmo caderno e a conta não fecha. Já viu isso?",
  "Antes de proteger, pergunte quem mais escreve ali.",
]
after = "Bom. `lock` ou `Interlocked` para o que é compartilhado, `SemaphoreSlim` quando há `await`, e uma ordem só para os locks."

[techniques.csharp-lock-or-interlocked]
name = "lock ou Interlocked no estado compartilhado"
desc = "Toda leitura seguida de escrita em dado compartilhado é feita como um passo só."

[techniques.csharp-semaphore-around-await]
name = "SemaphoreSlim em torno de await"
desc = "Quando a seção crítica tem `await`, use `SemaphoreSlim` e libere no `finally`."

[techniques.csharp-concurrent-collections]
name = "Coleções concorrentes"
desc = "Para um mapa escrito por várias tasks, use `ConcurrentDictionary` e suas operações atômicas."

[techniques.csharp-one-lock-order]
name = "Uma ordem só para os locks"
desc = "Quem precisa de dois locks os pega sempre na mesma ordem."
+++

# Threads e a conta perdida

- O pool reaproveita threads.
- `x++` é ler, somar e gravar.
- Duas threads podem se atropelar.

## ideia.md

```md
# Threads e a conta perdida
- O pool mantém threads prontas; `Task.Run` e `Parallel.For` usam essas threads.
- `contador++` são três passos: ler, somar e gravar. Outra thread pode entrar no meio.
- Quando duas leem o mesmo valor, uma gravação apaga a outra: atualização perdida.
- O erro depende do tempo, e por isso some nos testes.
- Veja a documentação do .NET, "Managed threading best practices".
- Compare: na trilha Rust, "Threads, Send e Sync"; neste jogo, cada sala vive numa só task (`crates/server/src/room.rs`).
```

```notes
4 = "O mesmo valor lido duas vezes."
```

## Balcao.cs

```csharp
var vendas = 0;
using var juntas = new Barrier(2);

var primeira = new Thread(Vender);
var segunda = new Thread(Vender);
primeira.Start();
segunda.Start();
primeira.Join();
segunda.Join();

Console.WriteLine($"vendas: {vendas}");

void Vender()
{
    var lido = vendas;
    juntas.SignalAndWait();
    vendas = lido + 1;
}
```

```output
vendas: 1
```

```notes
16 = "A barreira força as duas a lerem antes de gravar."
```

## Parcelas.cs

```csharp
var total = 0;

Parallel.For(1, 101, parcela => Interlocked.Add(ref total, parcela));

Console.WriteLine(total);
```

```output
5050
```

```notes
3 = "Cada soma acontece num passo indivisível."
```

## incidente-ingressos.log

{{quiz:c1-incident-1}}

# lock e Interlocked

- `lock` protege um trecho.
- `System.Threading.Lock` é o tipo dedicado (C# 13).
- `Interlocked` cuida de um número só.

## ideia.md

```md
# lock e Interlocked
- Declare um campo `private readonly Lock _trava = new();` e use `lock (_trava) { ... }`.
- Proteja todo acesso ao mesmo dado, leituras também, com a mesma trava.
- `Interlocked.Increment`, `Add` e `CompareExchange` fazem uma operação atômica sem trava.
- Se duas variáveis precisam mudar juntas, um `Interlocked` não basta: use `lock`.
- Veja a documentação do .NET, "lock statement".
```

```notes
3 = "A trava só vale se todos a respeitam."
5 = "Atômico não é o mesmo que consistente."
```

## Cofre.cs

```csharp
var cofre = new Cofre();
Parallel.For(0, 1000, _ => cofre.Guardar(5));
Console.WriteLine($"{cofre.Depositos} {cofre.Total}");

sealed class Cofre
{
    private readonly Lock _trava = new();

    public int Depositos { get; private set; }
    public int Total { get; private set; }

    public void Guardar(int valor)
    {
        lock (_trava)
        {
            Depositos++;
            Total += valor;
        }
    }
}
```

```output
1000 5000
```

```notes
7 = "Um objeto só para travar."
14 = "Os dois números mudam juntos."
```

## Senha.cs

```csharp
var senha = 100;

var tiradas = new int[50];
Parallel.For(0, 50, i => tiradas[i] = Interlocked.Increment(ref senha));

Console.WriteLine(tiradas.Distinct().Count());
Console.WriteLine($"{tiradas.Min()} {tiradas.Max()}");
```

```output
50
101 150
```

```notes
4 = "Cada uma recebe um número próprio."
```

## incidente-placar.log

{{quiz:c2-incident-1}}

# ConcurrentDictionary

- Um `Dictionary` comum não aguenta escrita paralela.
- A fábrica do `GetOrAdd` pode rodar duas vezes.
- `Lazy<T>` roda uma vez.

## ideia.md

```md
# ConcurrentDictionary
- `Dictionary<TKey,TValue>` não é seguro para escrita concorrente; o conteúdo pode se corromper.
- `ConcurrentDictionary` oferece `TryAdd`, `GetOrAdd` e `AddOrUpdate`.
- A fábrica passada a `GetOrAdd` roda fora de qualquer trava: duas threads podem executá-la, mas só um valor fica.
- `Lazy<T>` como valor garante que o trabalho caro rode uma vez.
- Veja a documentação do .NET, "Thread-safe collections".
```

```notes
4 = "Todas recebem o mesmo vencedor."
```

## Fabrica.cs

```csharp
using System.Collections.Concurrent;

var precos = new ConcurrentDictionary<string, int>();
using var juntas = new Barrier(2);
var chamadas = 0;

var a = new Thread(Buscar);
var b = new Thread(Buscar);
a.Start();
b.Start();
a.Join();
b.Join();

Console.WriteLine($"chamadas: {chamadas}, entradas: {precos.Count}");

void Buscar() => precos.GetOrAdd("sal", _ =>
{
    juntas.SignalAndWait();
    return Interlocked.Increment(ref chamadas);
});
```

```output
chamadas: 2, entradas: 1
```

```notes
18 = "A barreira garante que as duas entraram na fábrica."
14 = "Duas execuções, uma entrada só."
```

## UmaVez.cs

```csharp
using System.Collections.Concurrent;

var mapas = new ConcurrentDictionary<string, Lazy<string>>();
var cargas = 0;

Parallel.For(0, 8, _ => mapas.GetOrAdd("norte", chave => new Lazy<string>(() =>
{
    Interlocked.Increment(ref cargas);
    return $"mapa {chave}";
})).Value.ToString());

Console.WriteLine($"cargas: {cargas}");
```

```output
cargas: 1
```

```notes
6 = "O `Lazy` pode ser criado várias vezes; só um é guardado."
8 = "O trabalho caro roda só no vencedor."
```

## armadilha-estante.cs

{{quiz:c3-trap-1}}

## incidente-cpu.log

{{quiz:c3-incident-1}}

# Esperar sem travar

- Não há `await` dentro de `lock`.
- `SemaphoreSlim` espera com `WaitAsync`.
- Dois locks exigem uma ordem.

## ideia.md

```md
# Esperar sem travar
- O compilador recusa `await` dentro de `lock` (CS1996): a trava é da thread, e o método pode voltar em outra.
- `SemaphoreSlim(1, 1)` faz o papel de trava assíncrona: `await WaitAsync()` e `Release()` no `finally`.
- Duas tasks que pegam dois locks em ordens contrárias podem esperar para sempre: deadlock.
- A cura mais simples é uma ordem única, por exemplo pelo número da conta.
- Veja a documentação do .NET, "SemaphoreSlim".
```

```notes
3 = "Liberar no `finally` é o que impede a fila travada."
4 = "Cada um segura o que o outro quer."
```

## Proibido.cs

```csharp
var trava = new Lock();

lock (trava)
{
    await Task.Delay(10);
}
```

```output
Proibido.cs(5,5): error CS1996: Cannot await in the body of a lock statement
```

```notes
5 = "Aqui o compilador para."
```

## Fila.cs

```csharp
using var vez = new SemaphoreSlim(1, 1);
var dentro = 0;
var maximo = 0;

await Task.WhenAll(Enumerable.Range(1, 5).Select(_ => AtenderAsync()));
Console.WriteLine($"ao mesmo tempo: {maximo}");

async Task AtenderAsync()
{
    await vez.WaitAsync();
    try
    {
        maximo = Math.Max(maximo, Interlocked.Increment(ref dentro));
        await Task.Delay(10);
        Interlocked.Decrement(ref dentro);
    }
    finally
    {
        vez.Release();
    }
}
```

```output
ao mesmo tempo: 1
```

```notes
10 = "Quem chega depois espera sem segurar thread."
19 = "Roda mesmo se algo lançar."
```

## Impasse.cs

```csharp
var caixa = new Lock();
var estoque = new Lock();
using var seguras = new Barrier(2);

var resultado = new bool[2];
var a = new Thread(() => resultado[0] = Tentar(caixa, estoque));
var b = new Thread(() => resultado[1] = Tentar(estoque, caixa));
a.Start();
b.Start();
a.Join();
b.Join();

Console.WriteLine($"{resultado[0]} {resultado[1]}");

bool Tentar(Lock primeira, Lock segunda)
{
    lock (primeira)
    {
        seguras.SignalAndWait();
        var obtida = segunda.TryEnter(TimeSpan.FromMilliseconds(50));
        if (obtida)
        {
            segunda.Exit();
        }

        seguras.SignalAndWait();
        return obtida;
    }
}
```

```output
False False
```

```notes
7 = "A mesma dupla, na ordem contrária."
20 = "`TryEnter` com prazo desiste em vez de travar."
```

## incidente-transferencia.log

{{quiz:c4-incident-1}}

# Extra: memória e imutáveis

- Uma thread pode ver um valor antigo.
- `volatile` é uma ferramenta estreita.
- O que não muda não precisa de trava.

## ideia.md

```md
# Extra: memória e imutáveis
- O compilador e o processador podem reordenar leituras e escritas; travas e `Interlocked` impõem uma ordem visível.
- `volatile` só garante ordem em um campo; não torna `x++` atômico.
- Um objeto imutável pode ser lido por todos sem trava; para atualizar, crie outro e troque a referência.
- Coleções de `System.Collections.Immutable` ajudam nisso.
```

```notes
3 = "Prefira `lock` enquanto houver dúvida."
4 = "Quem já lia continua com a versão antiga."
```

## Versao.cs

```csharp
using System.Collections.Immutable;

var cardapio = ImmutableList.Create("sopa", "pão");
var lido = cardapio;

cardapio = cardapio.Add("peixe");

Console.WriteLine(string.Join(", ", lido));
Console.WriteLine(string.Join(", ", cardapio));
```

```output
sopa, pão
sopa, pão, peixe
```

```notes
6 = "`Add` devolve uma lista nova."
8 = "A versão lida não mudou."
```

## incidente-configuracao.log

{{quiz:c5-incident-1}}
