+++
title = "Falhas esperadas como valores"
npc = "Mestra Noa Balança"
hello = [
  "Senha errada não é desastre. É uma resposta.",
  "Ponha a resposta no tipo de retorno, e quem chama não pode fingir que ela não existiu.",
]
after = "Bom. Try para o que falha sempre, união quando o motivo importa, um registro por falha e campos que dá para buscar."

[techniques.csharp-try-pattern-for-expected-failures]
name = "Padrão Try para falhas esperadas"
desc = "Devolva `bool` e entregue o valor, quando falhar é comum e não precisa de explicação."

[techniques.csharp-union-result-for-validation]
name = "Resultado em união no lugar de exceção"
desc = "Se quem chama precisa do motivo, devolva uma união de sucesso e falha e deixe o `switch` cobrir os dois."

[techniques.csharp-handle-an-error-once]
name = "Trate o erro uma vez só"
desc = "Cada falha é registrada por uma camada ou lançada adiante, nunca as duas."

[techniques.csharp-structured-log-properties]
name = "Propriedades no log"
desc = "Passe valores como argumentos do modelo, não colados no texto, para poder buscá-los."
+++

# O padrão Try

- `bool TryX(..., out T valor)`.
- `false` é uma resposta normal.
- O modelo é `int.TryParse`.

## ideia.md

```md
# O padrão Try
- Quando falhar faz parte do uso normal, como ler o que alguém digitou, devolva `false` em vez de lançar.
- O valor do `out` só tem sentido quando o método devolve `true`.
- `Dictionary.TryGetValue` e `int.TryParse` têm o mesmo formato.
- Chame de `TryX`, para quem chama saber que entrada ruim não lança.
- Veja a documentação do .NET, "Best practices for exceptions".
- Compare: na trilha Rust, "Projetando tipos de erro" e "O operador `?` e as conversões"; neste jogo, `crates/content/src/error.rs` escreve enums de erro à mão.
```

```notes
2 = "Devolva um sinal para a falta comum."
```

## Idades.cs

```csharp
foreach (var digitado in new[] { "34", "trinta" })
{
    if (int.TryParse(digitado, out var idade))
    {
        Console.WriteLine($"idade {idade}");
    }
    else
    {
        Console.WriteLine($"não é número: {digitado}");
    }
}
```

```output
idade 34
não é número: trinta
```

```notes
3 = "Entrada ruim não lança."
```

## Prateleira.cs

```csharp
var achou = TryAchar("sal", out var lugar);
Console.WriteLine($"{achou} {lugar}");
achou = TryAchar("ouro", out lugar);
Console.WriteLine($"{achou} {lugar}");

static bool TryAchar(string item, out int prateleira)
{
    prateleira = item == "sal" ? 3 : 0;
    return prateleira != 0;
}
```

```output
True 3
False 0
```

```notes
8 = "Prateleira 0 quer dizer ausente."
```

# Um resultado em união

- Às vezes `false` não basta.
- A união carrega o motivo.
- O `switch` cobre cada caso.

## ideia.md

```md
# Um resultado em união
- Uma união como `union Reserva(Feita, Recusada);` devolve um dos dois tipos.
- A falha é um dado: um código para programas e uma mensagem para pessoas.
- Um `switch` com todos os casos não precisa de `_`, e um caso novo é apontado em cada `switch`.
- Deixe detalhes internos fora das mensagens enviadas ao usuário.
- Veja a documentação do .NET, "Union types".
```

```notes
2 = "Código para programas, texto para pessoas."
```

## Reserva.cs

```csharp
foreach (var lugares in new[] { 2, 9 })
{
    Console.WriteLine(Reservar(lugares) switch
    {
        Feita f => $"reservados {f.Lugares}",
        Recusada r => $"{r.Codigo}: {r.Mensagem}",
    });
}

static Reserva Reservar(int lugares) =>
    lugares <= 4 ? new Feita(lugares) : new Recusada("DEMAIS", "no máximo 4 lugares");

record Feita(int Lugares);
record Recusada(string Codigo, string Mensagem);
union Reserva(Feita, Recusada);
```

```output
reservados 2
DEMAIS: no máximo 4 lugares
```

```notes
11 = "Cada caso vira a união."
15 = "Exatamente um dos dois."
```

## incidente-api.log

{{quiz:c2-incident-1}}

# Qual falha é qual

- Entrada ruim: avise quem chamou.
- Promessa quebrada: lance.
- Exceção para o excepcional.

## ideia.md

```md
# Qual falha é qual
- Pergunte quem pode agir. O cliente pode corrigir um nome vazio, então informe como valor.
- Um estado que deveria ser impossível é um bug do seu código: lance e deixe aparecer.
- Lançar para guiar o fluxo comum dificulta separar um erro de uma resposta normal.
- Quando der, informe todos os problemas do formulário de uma vez.
- Veja a documentação do .NET, "Best practices for exceptions".
```

```notes
2 = "Quem pode corrigir decide a forma."
```

## Formulario.cs

```csharp
var problemas = Conferir("", -1);
Console.WriteLine(string.Join(", ", problemas));

static List<string> Conferir(string nome, int idade)
{
    var achados = new List<string>();
    if (nome.Length == 0)
    {
        achados.Add("nome vazio");
    }

    if (idade < 0)
    {
        achados.Add("idade negativa");
    }

    return achados;
}
```

```output
nome vazio, idade negativa
```

```notes
4 = "A resposta diz o que está errado."
17 = "Os dois problemas voltam."
```

## Fase.cs

```csharp
Console.WriteLine(Proxima(Fase.Aberto));
Console.WriteLine(Proxima(Fase.Pago));

static Fase Proxima(Fase fase) => fase switch
{
    Fase.Aberto => Fase.Pago,
    Fase.Pago => Fase.Enviado,
    _ => throw new InvalidOperationException($"nada depois de {fase}"),
};

enum Fase { Aberto, Pago, Enviado }
```

```output
Pago
Enviado
```

```notes
8 = "Chegar aqui é um bug."
```

## armadilha-cupons.cs

{{quiz:c3-trap-1}}

# Registrar uma vez

- `ILogger` registra o que houve.
- Nomeie cada valor no modelo.
- Uma camada registra a falha.

## ideia.md

```md
# Registrar uma vez
- Um modelo como `"pedido {PedidoId} pago"` guarda `PedidoId` como um campo separado, que uma busca pode usar.
- Texto colado com `+` ou `$"..."` é só uma frase.
- Níveis: `Debug`, `Information`, `Warning`, `Error`.
- Se um método registra e relança, cada camada acima acrescenta outra cópia da mesma falha.
- Passe o objeto da exceção ao logger, não só a mensagem.
- Veja a documentação do .NET, "Logging in .NET" e "High-performance logging".
```

```notes
1 = "O nome entre chaves é um campo."
```

## Balcao.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
using var fabrica = LoggerFactory.Create(b => b.AddSimpleConsole(o => o.SingleLine = true));
var registro = fabrica.CreateLogger("Balcao");
var total = 40;
registro.LogInformation("venda de {Total} moedas", total);
registro.LogWarning("gaveta {Gaveta} está aberta", 2);
```

```output
info: Balcao[0] venda de 40 moedas
warn: Balcao[0] gaveta 2 está aberta
```

```notes
2 = "O descarte no fim grava o que falta."
5 = "`Total` continua um campo."
```

## Topo.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
using var fabrica = LoggerFactory.Create(b => b.AddSimpleConsole(o => o.SingleLine = true));
var registro = fabrica.CreateLogger("Tarefas");

try
{
    Sincronizar();
}
catch (IOException e)
{
    registro.LogError("falha na sincronia: {Motivo}", e.Message);
}

static void Sincronizar() => Buscar();

static void Buscar() => throw new IOException("servidor inacessível");
```

```output
fail: Tarefas[0] falha na sincronia: servidor inacessível
```

```notes
14 = "As camadas de baixo só deixam passar."
11 = "Um registro, no topo."
```

## incidente-pedidos.log

{{quiz:c4-incident-1}}

## incidente-busca.log

{{quiz:c4-incident-2}}

# Extra: várias falhas de uma vez

- Trabalho em paralelo pode falhar em vários pontos.
- `AggregateException` guarda todas.
- Lançar custa mais que devolver.

## ideia.md

```md
# Extra: várias falhas de uma vez
- `Task.WaitAll` espera várias tarefas e, se alguma falha, lança uma `AggregateException` cuja `InnerExceptions` lista todas as falhas.
- Num laço muito frequente, uma falha esperada deve ser um valor: cada `throw` monta um rastro de pilha.
- A ilha 5 vai mais fundo nas tarefas.
- Veja a documentação do .NET, "Exception handling (Task Parallel Library)".
```

```notes
2 = "Uma exceção que leva as outras."
```

## Duas.cs

```csharp
var balanca = Task.Run(() => throw new IOException("balança"));
var impressora = Task.Run(() => throw new TimeoutException("impressora"));
try
{
    Task.WaitAll(balanca, impressora);
}
catch (AggregateException todas)
{
    foreach (var nome in todas.InnerExceptions.Select(x => x.Message).Order())
    {
        Console.WriteLine(nome);
    }
}
```

```output
balança
impressora
```

```notes
9 = "Ordenadas: a chegada pode variar."
```
