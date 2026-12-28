+++
title = "Spans, pools e alocações"
npc = "Mestre Otávio Retalho"
hello = [
  "Cada objeto novo é uma tábua que alguém vai ter que varrer depois.",
  "Conte as tábuas primeiro. Só então decida quais você precisava mesmo.",
]
after = "Corte bem feito. Conte, fatie sem copiar e devolva o que pegar emprestado."

[techniques.csharp-count-allocations-before-optimizing]
name = "Contar alocações antes de otimizar"
desc = "Leia o contador de alocação em volta do código e mude o que aloca de verdade."

[techniques.csharp-span-instead-of-substring]
name = "Span no lugar de Substring"
desc = "Um span olha para dentro do texto original: o parser lê campos sem copiá-los."

[techniques.csharp-rent-and-always-return]
name = "Alugou, sempre devolva"
desc = "O vetor do `ArrayPool` volta uma vez, por todo caminho, quando ninguém mais o usa."

[techniques.csharp-measure-linq-in-hot-loops]
name = "Medir o LINQ no laço mais quente"
desc = "Boxing, closures e consultas alocam sem aparecer: meça antes de deixá-los ali."
+++

# Conte antes de cortar

- O runtime conta bytes.
- Meça antes de mudar.
- Comece pelo maior.

## ideia.md

```md
# Contar alocações
- `GC.GetAllocatedBytesForCurrentThread()` é o total de bytes que a thread atual já alocou.
- Leia antes e depois, e subtraia.
- A primeira execução pode pagar preparações que só acontecem uma vez: rode uma vez fora da medida.
- O número exato muda com o runtime e o tipo de build. Compare com zero ou entre duas versões.
- Um trecho que aloca pouco e roda milhares de vezes pode pesar mais que um grande que roda uma vez.
- Veja a documentação do .NET, "GC.GetAllocatedBytesForCurrentThread Method".
```

```notes
3 = "A diferença é o que o trecho alocou."
```

## Contar.cs

```csharp
var nome = "porto!";
var tamanho = 0;
var maiusculas = "";
byte[] bloco = [];

var leitura = Medir(() => tamanho = nome.Length);
var copia = Medir(() => maiusculas = nome.ToUpperInvariant());
var enchimento = Medir(() => bloco = new byte[10_000]);

Console.WriteLine(leitura == 0);
Console.WriteLine(copia > 0);
Console.WriteLine(enchimento >= 10_000);

static long Medir(Action acao)
{
    acao();
    var antes = GC.GetAllocatedBytesForCurrentThread();
    acao();
    return GC.GetAllocatedBytesForCurrentThread() - antes;
}
```

```output
True
True
True
```

```notes
6 = "Ler um tamanho não cria nada."
7 = "Uma string nova."
16 = "Aquece antes de medir."
```

## incidente-relatorio.log

{{quiz:c1-incident-1}}

# Fatias sem cópia

- Um span é uma janela.
- Nada é copiado.
- `stackalloc` usa a pilha.

## ideia.md

```md
# Spans
- `Substring` cria uma string nova a cada chamada.
- `text.AsSpan()` devolve um `ReadOnlySpan<char>`: um olhar para os mesmos caracteres.
- `Span<T>` faz o mesmo sobre um vetor, e permite escrever nele.
- Um intervalo em um span não copia. Em um vetor ou em uma string, ele cria outro.
- Muitos `Parse` e `TryParse` aceitam um span.
- Compare textos em spans com `SequenceEqual`; `==` pergunta se os dois apontam para a mesma memória.
- `stackalloc` reserva um espaço pequeno na pilha, que some quando o método retorna. Use tamanhos pequenos e fixos, fora de laços.
- Veja a documentação do .NET, "Memory<T> and Span<T> usage guidelines".
- Compare: os slices `&[T]` e `&str` no mestre de Rust `rust-borrowing`.
```

```notes
3 = "Uma janela, não uma cópia."
```

## Fatias.cs

```csharp
var linha = "lote=7;caixas=42";
var resto = linha.AsSpan();
var corte = resto.IndexOf(';');
var lote = int.Parse(resto[5..corte]);
var caixas = int.Parse(resto[(corte + 8)..]);
Console.WriteLine($"{lote} {caixas}");

Span<char> rascunho = stackalloc char[16];
caixas.TryFormat(rascunho, out var escritos);
Console.WriteLine(rascunho[..escritos].ToString());

int[] notas = [10, 20, 30, 40];
var meio = notas.AsSpan(1, 2);
meio[0] = 99;
Console.WriteLine(notas[1]);
```

```output
7 42
42
99
```

```notes
4 = "`resto[5..corte]` não cria string."
8 = "Dezesseis caracteres na pilha."
14 = "Escrever na fatia muda o vetor."
```

## incidente-importacao.log

{{quiz:c2-incident-1}}

# Pegue emprestado e devolva

- Vetores se reaproveitam.
- Devolva uma única vez.
- `Memory<T>` atravessa `await`.

## ideia.md

```md
# Pools
- `ArrayPool<T>.Shared.Rent(n)` empresta um vetor com pelo menos `n` posições, muitas vezes mais.
- Guarde quanto você escreveu e use só esse pedaço.
- `Return` devolve o vetor. Sem `clearArray: true`, o conteúdo fica lá.
- Devolva no `finally`, uma vez só, e não toque no vetor depois.
- Um span não sobrevive a um `await`; `Memory<T>` e `ReadOnlyMemory<T>` sim.
- `+=` em uma string cria outra a cada volta; `StringBuilder` acumula em blocos.
- Veja a documentação do .NET, "ArrayPool<T> Class".
```

```notes
2 = "Pelo menos, não exatamente."
```

## Aluguel.cs

```csharp
using System.Buffers;
using System.Text;

var piscina = ArrayPool<byte>.Shared;
var balde = piscina.Rent(1000);
try
{
    Console.WriteLine(balde.Length >= 1000);
    var total = Encoding.UTF8.GetBytes("selo 88", balde);
    await EnviarAsync(balde.AsMemory(0, total));
}
finally
{
    piscina.Return(balde);
}

static async Task EnviarAsync(ReadOnlyMemory<byte> dados)
{
    await Task.Yield();
    Console.WriteLine(dados.Length);
}
```

```output
True
7
```

```notes
10 = "Só o trecho escrito."
14 = "Volta mesmo com exceção."
17 = "`Memory` pode ir para um método async."
```

## Juntar.cs

```csharp
using System.Text;

var junto = "";
var colado = Medir(() =>
{
    var texto = "";
    for (var i = 0; i < 500; i++)
    {
        texto += "x";
    }

    junto = texto;
});

var montado = Medir(() =>
{
    var construtor = new StringBuilder();
    for (var i = 0; i < 500; i++)
    {
        construtor.Append('x');
    }

    junto = construtor.ToString();
});

Console.WriteLine(junto.Length);
Console.WriteLine(montado < colado);

static long Medir(Action acao)
{
    var antes = GC.GetAllocatedBytesForCurrentThread();
    acao();
    return GC.GetAllocatedBytesForCurrentThread() - antes;
}
```

```output
500
True
```

```notes
9 = "Uma string nova por volta."
```

## armadilha-coletor.cs

{{quiz:c3-trap-1}}

## incidente-respostas.log

{{quiz:c3-incident-1}}

# Alocações que você não escreveu

- Boxing cria objetos.
- Capturas e consultas também.
- Meça no laço quente.

## ideia.md

```md
# Escondidas
- Guardar um `int` em um `object` faz boxing: um objeto novo.
- `params int[]` cria um vetor em cada chamada com argumentos soltos; `params ReadOnlySpan<int>` não precisa dele.
- Uma lambda que usa uma variável de fora (uma closure) pede um objeto para guardar a captura.
- LINQ monta iteradores e delegados; `ToList` e um `OrderBy` lido por inteiro também montam buffers.
- Nada disso é erro. Em um caminho que roda o tempo todo, meça e, se pesar, escreva o laço.
- Veja a documentação do .NET, "Avoid memory allocations and data copies".
```

```notes
6 = "Primeiro o número, depois a troca."
```

## Escondidas.cs

```csharp
object guardado = "";
var soma = 0;
var limite = 2;
int[] pesos = [1, 2, 3, 4];

var caixa = Medir(() => guardado = limite);
var vetor = Medir(() => soma = ComVetor(limite, limite));
var fatia = Medir(() => soma = ComSpan(limite, limite));
var consulta = Medir(() => soma = pesos.Where(p => p > limite).Sum());
var laco = Medir(() =>
{
    soma = 0;
    foreach (var peso in pesos)
    {
        if (peso > limite)
        {
            soma += peso;
        }
    }
});

Console.WriteLine($"boxing {caixa > 0}");
Console.WriteLine($"params vetor {vetor > 0}");
Console.WriteLine($"params span {fatia > 0}");
Console.WriteLine($"consulta {consulta > 0}");
Console.WriteLine($"laco {laco > 0}");

int ComVetor(params int[] valores)
{
    guardado = valores;
    return valores.Length;
}

static int ComSpan(params ReadOnlySpan<int> valores) => valores.Length;

static long Medir(Action acao)
{
    acao();
    var antes = GC.GetAllocatedBytesForCurrentThread();
    acao();
    return GC.GetAllocatedBytesForCurrentThread() - antes;
}
```

```output
boxing True
params vetor True
params span False
consulta True
laco False
```

```notes
6 = "O inteiro vai para uma caixa."
9 = "Capturar `limite` e consultar aloca."
10 = "O mesmo trabalho, sem alocar."
```

## incidente-rodada.log

{{quiz:c4-incident-1}}

# Extra: structs só de pilha

- `ref struct` fica na pilha.
- Guarda spans.
- Pipelines cuidam do buffer.

## ideia.md

```md
# `ref struct`
- Um `ref struct`, como o próprio `Span<T>`, só vive na pilha.
- Ele não pode ser campo de classe, nem sofrer boxing, nem ser capturado por uma lambda.
- Desde o C# 13 ele pode ser declarado em um método async, mas não atravessa um `await`.
- Um `ref struct` continua sendo um struct: atribuir ou passar por valor copia.
- `System.IO.Pipelines` lê de um fluxo em blocos reaproveitados e guarda o que sobrou de uma mensagem incompleta.
- Veja a documentação do .NET, "ref struct types" e "System.IO.Pipelines".
```

```notes
3 = "As regras protegem a memória que ele olha."
```

## Campos.cs

```csharp
var leitor = new Leitor("a1,b22,c333");
while (leitor.TentarProximo(out var campo))
{
    Console.WriteLine(campo.Length);
}

ref struct Leitor(ReadOnlySpan<char> texto)
{
    private ReadOnlySpan<char> _resto = texto;

    public bool TentarProximo(out ReadOnlySpan<char> campo)
    {
        if (_resto.IsEmpty)
        {
            campo = default;
            return false;
        }

        var virgula = _resto.IndexOf(',');
        campo = virgula < 0 ? _resto : _resto[..virgula];
        _resto = virgula < 0 ? default : _resto[(virgula + 1)..];
        return true;
    }
}
```

```output
2
3
4
```

```notes
7 = "Um struct que guarda um span."
21 = "Avança sem copiar texto."
```
