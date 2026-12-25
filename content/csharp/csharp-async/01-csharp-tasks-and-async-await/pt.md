+++
title = "Tasks e async/await"
npc = "Mestra Jacira Pombal"
hello = [
  "Você manda o pombo e vai cuidar de outra coisa. Só não esqueça de esperar a volta.",
  "Uma `Task` é uma promessa. Quem não a espera não sabe se ela foi cumprida.",
]
after = "Bom. `await` até o topo, `async Task` em vez de `async void`, e nenhuma task solta sem dono."

[techniques.csharp-async-all-the-way]
name = "Async do começo ao fim"
desc = "Quem chama código assíncrono também é assíncrono e usa `await`; nunca bloqueia com `.Result` ou `.Wait()`."

[techniques.csharp-async-task-not-void]
name = "async Task, nunca async void"
desc = "Devolva `Task`, para quem chama poder esperar e receber a exceção. `async void` só em manipuladores de evento."

[techniques.csharp-await-every-task-you-start]
name = "Espere toda task que iniciar"
desc = "Toda task iniciada tem alguém que a espera e vê sua falha."

[techniques.csharp-when-all-for-independent-work]
name = "WhenAll para trabalhos independentes"
desc = "Inicie os trabalhos que não dependem um do outro e espere todos juntos com `Task.WhenAll`."
+++

# Task e await

- `Task` é um trabalho em andamento.
- `Task<T>` entrega um valor no fim.
- `await` espera sem prender a thread.

## ideia.md

```md
# Task e await
- Um método `async` pode usar `await` e devolve `Task` ou `Task<T>`.
- `await` numa `Task<T>` entrega o valor `T`.
- O nome termina em `Async` por convenção.
- Em um programa de arquivo único, o topo já pode usar `await`.
- Veja a documentação do .NET, "Asynchronous programming with async and await".
- Compare: na trilha Rust, "Async e await"; neste jogo, `crates/server/src/ws.rs` usa o `async` do Tokio.
```

```notes
3 = "`await` abre o envelope e tira o valor."
5 = "Sem precisar de um `Main` escrito à mão."
```

## Forno.cs

```csharp
var paes = await AssarAsync("trigo");
Console.WriteLine(paes);

static async Task<string> AssarAsync(string farinha)
{
    await Task.Delay(30);
    return $"12 pães de {farinha}";
}
```

```output
12 pães de trigo
```

```notes
1 = "`paes` é `string`, não `Task<string>`."
4 = "Promete um texto."
7 = "Devolve o texto; o compilador embrulha na task."
```

## Entregas.cs

```csharp
var norte = EntregarAsync("norte", 60);
var sul = EntregarAsync("sul", 20);

Console.WriteLine(await norte);
Console.WriteLine(await sul);

static async Task<string> EntregarAsync(string rota, int ms)
{
    await Task.Delay(ms);
    return $"rota {rota} entregue";
}
```

```output
rota norte entregue
rota sul entregue
```

```notes
2 = "As duas já estão rodando antes de qualquer espera."
4 = "A ordem da impressão é a ordem das linhas, não a de chegada."
```

## incidente-recibo.log

{{quiz:c1-incident-1}}

# O que await faz

- Até o primeiro `await` incompleto, o método roda na hora.
- Ali ele devolve uma task ao chamador.
- Depois continua de onde parou.

## ideia.md

```md
# O que await faz
- Chamar um método `async` já começa a executá-lo.
- Ao encontrar um `await` de algo que ainda não terminou, o método devolve uma task e o chamador segue.
- Se a task já terminou, o `await` segue direto.
- Uma exceção dentro do método fica guardada na task e reaparece no `await`.
- O .NET 11 traz o runtime-async, em que o próprio runtime suspende o método. No seu projeto, ele é opcional: `<Features>runtime-async=on</Features>`.
- Veja a documentação do .NET, "What's new in .NET 11".
```

```notes
3 = "Nenhuma thread fica parada esperando."
6 = "Os exemplos daqui usam o padrão, sem essa opção."
```

## Retorno.cs

```csharp
Console.WriteLine("chamando");
var envio = AvisarAsync();
Console.WriteLine("chamador segue");
await envio;
Console.WriteLine("fim");

static async Task AvisarAsync()
{
    Console.WriteLine("método começou");
    await Task.Delay(50);
    Console.WriteLine("método voltou");
}
```

```output
chamando
método começou
chamador segue
método voltou
fim
```

```notes
9 = "Roda já na chamada."
10 = "Aqui o método devolve a task."
```

## Fundo.cs

```csharp
await ServirAsync();

static async Task ServirAsync()
{
    await CozinharAsync();
}

static async Task CozinharAsync()
{
    await AcenderAsync();
}

static async Task AcenderAsync()
{
    await Task.Delay(20);
    throw new InvalidOperationException("sem lenha");
}
```

```output
Unhandled exception. System.InvalidOperationException: sem lenha
   at Program.<<Main>$>g__AcenderAsync|0_2() in Fundo.cs:line 16
   at Program.<<Main>$>g__CozinharAsync|0_1() in Fundo.cs:line 10
   at Program.<<Main>$>g__ServirAsync|0_0() in Fundo.cs:line 5
   at Program.<Main>$(String[] args) in Fundo.cs:line 1
   at Program.<Main>(String[] args)
```

```notes
16 = "Lançada depois de um `await`."
1 = "A pilha ainda nomeia quem chamou quem."
```

# Task.WhenAll

- Várias esperas ao mesmo tempo.
- Ideal para E/S independente.
- Os resultados vêm na ordem dos argumentos.

## ideia.md

```md
# Task.WhenAll
- `Task.WhenAll` devolve uma task que termina quando todas terminam.
- Esperar E/S não ocupa uma thread por pedido: é concorrência sem uma thread por trabalho.
- Com `Task<T>`, o resultado é um `T[]` na ordem dos argumentos.
- Se várias falham, o `await` relança só uma delas; não conte com qual.
- Todas ficam em `Task.Exception.InnerExceptions`.
- Veja a documentação do .NET, "Task-based asynchronous pattern (TAP)".
```

```notes
5 = "Só uma exceção sai pelo `await`."
6 = "Guarde a task do `WhenAll` para ver as outras."
```

## Cotacoes.cs

```csharp
var precos = await Task.WhenAll(
    CotarAsync(40, 90),
    CotarAsync(10, 75));

Console.WriteLine(string.Join(" ", precos));

static async Task<int> CotarAsync(int ms, int preco)
{
    await Task.Delay(ms);
    return preco;
}
```

```output
90 75
```

```notes
2 = "Termina por último, mas vem primeiro no vetor."
5 = "A ordem é a da chamada."
```

## Falhas.cs

```csharp
var todas = Task.WhenAll(
    FalharAsync(60, "estoque"),
    FalharAsync(10, "frete"));

try
{
    await todas;
}
catch (InvalidOperationException)
{
    Console.WriteLine($"o await relançou um de {todas.Exception!.InnerExceptions.Count}");
}

foreach (var erro in todas.Exception!.InnerExceptions.OrderBy(e => e.Message))
{
    Console.WriteLine($"guardada: {erro.Message}");
}

static async Task FalharAsync(int ms, string nome)
{
    await Task.Delay(ms);
    throw new InvalidOperationException(nome);
}
```

```output
o await relançou um de 2
guardada: estoque
guardada: frete
```

```notes
1 = "A task é guardada antes de ser esperada."
14 = "As duas falhas estão aqui."
```

## incidente-vitrine.log

{{quiz:c3-incident-1}}

# Bloquear e async void

- `.Result` e `.Wait()` seguram a thread.
- `async void` não pode ser esperado.
- Uma exceção ali derruba o processo.

## ideia.md

```md
# Bloquear e async void
- `.Result`, `.Wait()` e `GetAwaiter().GetResult()` param a thread até a task acabar.
- Sob carga, threads paradas fazem o pool ficar sem quem trabalhe.
- `.Result` e `.Wait()` embrulham a falha em `AggregateException`; `await` entrega a exceção original.
- Um método `async void` não devolve nada para esperar, e sua exceção não volta ao chamador.
- Use `async void` só em manipuladores de evento.
- Veja a documentação do .NET, "Async return types".
```

```notes
4 = "A forma do erro muda conforme a espera."
5 = "Sem task, não há onde guardar a falha."
```

## Bloqueio.cs

```csharp
try
{
    var total = SomarAsync().Result;
}
catch (Exception e)
{
    Console.WriteLine(e.GetType().Name);
}

try
{
    var total = await SomarAsync();
}
catch (Exception e)
{
    Console.WriteLine(e.GetType().Name);
}

static async Task<int> SomarAsync()
{
    await Task.Delay(20);
    throw new FormatException("parcela inválida");
}
```

```output
AggregateException
FormatException
```

```notes
3 = "Bloqueia e embrulha."
12 = "Espera e entrega a original."
```

## Solta.cs

```csharp
Tocar();
await Task.Delay(5000);
Console.WriteLine("fim");

static async void Tocar()
{
    await Task.Delay(20);
    throw new InvalidOperationException("sino rachado");
}
```

```output
Unhandled exception. System.InvalidOperationException: sino rachado
   at Program.<<Main>$>g__Tocar|0_0() in Solta.cs:line 8
   at System.Threading.Tasks.Task.<>c.<ThrowAsync>b__135_1(Object state)
   at System.Threading.ThreadPoolWorkQueue.Dispatch()
   at System.Threading.PortableThreadPool.WorkerThread.WorkerDoWork(PortableThreadPool threadPoolInstance)
   at System.Threading.PortableThreadPool.WorkerThread.WorkerThreadStart()
   at System.Threading.Thread.StartCallback(Thread* pThread)
```

```notes
2 = "O programa nem chega a imprimir `fim`."
5 = "Ninguém consegue esperar este método."
```

## armadilha-aviso.cs

{{quiz:c4-trap-1}}

## incidente-fila.log

{{quiz:c4-incident-1}}

# Extra: ValueTask e contexto

- `ValueTask` evita alocar quando o valor já existe.
- Espere-a uma vez só.
- `ConfigureAwait(false)` é assunto de UI e ASP.NET antigo.

## ideia.md

```md
# Extra: ValueTask e contexto
- `ValueTask<T>` ajuda quando o resultado quase sempre já está pronto, como num cache. Fora disso, prefira `Task<T>`.
- Uma `ValueTask` deve ser esperada uma única vez.
- Em apps com interface e no ASP.NET antigo há um contexto de sincronização, e o `await` volta para ele.
- `ConfigureAwait(false)` diz para não voltar; bibliotecas costumam usá-lo. O ASP.NET Core e um programa de console não têm esse contexto.
```

```notes
2 = "Medir antes de trocar."
4 = "Aqui é só uma ideia; não muda estes exemplos."
```

## Despensa.cs

```csharp
var despensa = new Despensa();

var primeira = despensa.BuscarAsync("sal");
Console.WriteLine(primeira.IsCompleted);
Console.WriteLine(await primeira);

var segunda = despensa.BuscarAsync("sal");
Console.WriteLine(segunda.IsCompleted);
Console.WriteLine(await segunda);

sealed class Despensa
{
    private readonly Dictionary<string, int> _guardados = [];

    public async ValueTask<int> BuscarAsync(string item)
    {
        if (_guardados.TryGetValue(item, out var quantia))
        {
            return quantia;
        }

        await Task.Delay(30);
        return _guardados[item] = item.Length;
    }
}
```

```output
False
3
True
3
```

```notes
4 = "Teve de esperar."
8 = "Já veio pronta do cache."
```

## incidente-envio.log

{{quiz:c5-incident-1}}
