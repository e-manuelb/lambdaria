+++
title = "Descarte e limpeza"
npc = "Mestra Lia Tranca"
hello = [
  "A memória tem um coletor. Arquivos, sockets e conexões só têm você.",
  "Pegou emprestado, anote na mesma linha quando volta.",
]
after = "Bom. `using` junto da aquisição, `await using` quando fechar é assíncrono e um `Dispose` que nunca lança."

[techniques.csharp-using-right-after-acquiring]
name = "using logo ao adquirir"
desc = "Declare o recurso com `using` na linha que o abre, assim toda saída o fecha."

[techniques.csharp-await-using-for-async-resources]
name = "await using para recursos assíncronos"
desc = "Se o tipo implementa `IAsyncDisposable`, `await using` deixa ele terminar o trabalho sem bloquear."

[techniques.csharp-never-throw-from-dispose]
name = "Nunca lance dentro de Dispose"
desc = "Um `Dispose` que lança substitui o erro que já estava voando. Deixe-o seguro, mesmo chamado duas vezes."
+++

# using

- `IDisposable` tem um método: `Dispose`.
- `using` chama o método na saída.
- Vários recursos fecham na ordem inversa.

## ideia.md

```md
# using
- Um tipo que segura algo que o coletor não libera implementa `IDisposable`.
- `using (var x = ...) { }` chama `Dispose` quando o bloco termina, mesmo por exceção.
- `using var x = ...;` (C# 8) descarta no fim do escopo que o contém.
- As declarações são descartadas na ordem inversa da criação.
- Veja a documentação do .NET, "using statement".
- Compare: na trilha Rust, o mestre "Ponteiros inteligentes" mostra `Drop`; na trilha Java, a técnica "try-with-resources".
```

```notes
3 = "A forma de instrução nomeia o escopo."
4 = "A declaração dura o escopo todo."
```

## Cozinha.cs

```csharp
using var forno = new Utensilio("forno");
using var panela = new Utensilio("panela");
Console.WriteLine("cozinhando");

class Utensilio(string nome) : IDisposable
{
    public void Dispose() => Console.WriteLine($"guarda {nome}");
}
```

```output
cozinhando
guarda panela
guarda forno
```

```notes
1 = "Fechado no fim do código do arquivo."
7 = "Chamado sem você pedir."
```

## Bloco.cs

```csharp
using (var porta = new Porta())
{
    Console.WriteLine("dentro");
}

Console.WriteLine("fora");

class Porta : IDisposable
{
    public void Dispose() => Console.WriteLine("porta fechada");
}
```

```output
dentro
porta fechada
fora
```

```notes
1 = "O escopo é o bloco."
4 = "`Dispose` roda aqui."
```

## incidente-catalogo.log

{{quiz:c1-incident-1}}

# finally e Dispose

- `using` é um `try`/`finally` escrito para você.
- Roda mesmo se o corpo lançar.
- Um `Dispose` que lança esconde o primeiro erro.

## ideia.md

```md
# finally e Dispose
- `using` vira `try { ... } finally { x?.Dispose(); }`.
- Se o corpo lança e o `Dispose` também lança, a segunda exceção substitui a primeira: você só vê a última.
- Por isso `Dispose` não deve lançar e deve ser seguro chamar mais de uma vez.
- Se fechar pode falhar e a falha importa, dê um método próprio a ela, como `Confirmar`.
- Veja a documentação do .NET, "Implement a Dispose method".
```

```notes
3 = "Quem chega por último vence."
```

## Encoberto.cs

```csharp
try
{
    using var elo = new Elo();
    throw new TimeoutException("resposta lenta");
}
catch (Exception e)
{
    Console.WriteLine(e.Message);
}

class Elo : IDisposable
{
    public void Dispose() => throw new IOException("falha ao fechar");
}
```

```output
falha ao fechar
```

```notes
4 = "O problema de verdade."
13 = "Toma o lugar do primeiro."
```

## Duplo.cs

```csharp
var sino = new Sino();
sino.Dispose();
sino.Dispose();

class Sino : IDisposable
{
    private bool _fechado;

    public void Dispose()
    {
        if (_fechado)
        {
            return;
        }

        _fechado = true;
        Console.WriteLine("sino guardado");
    }
}
```

```output
sino guardado
```

```notes
11 = "A segunda chamada não faz nada."
```

## incidente-envio.log

{{quiz:c2-incident-1}}

# await using

- Há limpeza que precisa esperar.
- `IAsyncDisposable` oferece `DisposeAsync`.
- `await using` espera por ela.

## ideia.md

```md
# await using
- Fechar um escritor ou uma conexão pode precisar enviar dados do buffer, o que é entrada e saída.
- `IAsyncDisposable` tem `ValueTask DisposeAsync()`.
- `await using var x = ...;` espera por ele no fim do escopo, sem bloquear uma thread.
- Um `StreamWriter` guarda texto num buffer e grava quando o buffer enche, no `Flush` ou no descarte.
- Veja a documentação do .NET, "Implement a DisposeAsync method".
```

```notes
3 = "Nenhuma thread fica parada no fechamento."
```

## Diario.cs

```csharp
await Registrar();
Console.WriteLine(File.ReadAllText("diario.txt"));
File.Delete("diario.txt");

static async Task Registrar()
{
    await using var pagina = new StreamWriter("diario.txt");
    await pagina.WriteAsync("maré: alta");
}
```

```output
maré: alta
```

```notes
7 = "No fim de `Registrar`, o buffer chega ao arquivo."
2 = "Lido só depois de `Registrar` fechar."
```

## Sessao.cs

```csharp
await using (var sessao = new Sessao())
{
    Console.WriteLine("trabalhando");
}

class Sessao : IAsyncDisposable
{
    public async ValueTask DisposeAsync()
    {
        await Task.Yield();
        Console.WriteLine("sessão salva");
    }
}
```

```output
trabalhando
sessão salva
```

```notes
8 = "Uma limpeza que pode usar `await`."
```

## armadilha-cardapio.cs

{{quiz:c3-trap-1}}

## incidente-extrato.log

{{quiz:c3-incident-1}}

# Donos de recursos

- Quem possui um recurso é descartável.
- `SafeHandle` embrulha handles crus.
- Finalizadores são raros.

## ideia.md

```md
# Donos de recursos
- Se uma classe guarda um campo descartável que ela mesma criou, faça a classe `IDisposable` e descarte o campo.
- `ObjectDisposedException.ThrowIf(flag, this)` recusa o uso depois do descarte.
- Um `SafeHandle` embrulha um handle do sistema operacional e o libera com segurança. Prefira-o a escrever um finalizador.
- Um finalizador roda em hora desconhecida, então é só uma rede de segurança para coisas não gerenciadas.
- Veja a documentação do .NET, "Cleaning up unmanaged resources".
```

```notes
2 = "Quem cria, fecha."
4 = "Raramente preciso no seu código."
```

## Caderno.cs

```csharp
var caderno = new Caderno("caderno.txt");
caderno.Anotar("farinha 2 kg");
caderno.Dispose();
try
{
    caderno.Anotar("sal");
}
catch (ObjectDisposedException)
{
    Console.WriteLine("já fechado");
}

Console.Write(File.ReadAllText("caderno.txt"));
File.Delete("caderno.txt");

sealed class Caderno(string caminho) : IDisposable
{
    private readonly StreamWriter _escritor = new(caminho);
    private bool _descartado;

    public void Anotar(string linha)
    {
        ObjectDisposedException.ThrowIf(_descartado, this);
        _escritor.WriteLine(linha);
    }

    public void Dispose()
    {
        _escritor.Dispose();
        _descartado = true;
    }
}
```

```output
já fechado
farinha 2 kg
```

```notes
18 = "Pertence a esta classe."
29 = "Repassado ao que ela possui."
```

## Emprestado.cs

```csharp
using var partilhado = new MemoryStream();
new Relatorio(partilhado).Imprimir();
Console.WriteLine(partilhado.Length);

sealed class Relatorio(Stream destino)
{
    public void Imprimir() => destino.WriteByte(1);
}
```

```output
1
```

```notes
5 = "Recebeu o stream, então não o fecha."
```

# Extra: laços e o coletor

- O coletor libera só memória.
- No laço, feche a cada volta.
- Ponha o `using` dentro, não em volta.

## ideia.md

```md
# Extra: laços e o coletor
- O garbage collector recupera memória. Ele não promete quando, e não sabe que seus arquivos, sockets ou conexões de banco estão esperando.
- Um `using` dentro do corpo do laço fecha o recurso a cada volta.
- Um `using` em volta do laço mantém um só recurso o tempo todo, o que serve para uma conexão compartilhada.
- Veja a documentação do .NET, "Cleaning up unmanaged resources".
```

```notes
2 = "Coletar não é o mesmo que fechar."
```

## Voltas.cs

```csharp
foreach (var dia in new[] { "seg", "ter" })
{
    using var barraca = new Barraca(dia);
    Console.WriteLine($"vende {dia}");
}

class Barraca(string dia) : IDisposable
{
    public void Dispose() => Console.WriteLine($"fecha {dia}");
}
```

```output
vende seg
fecha seg
vende ter
fecha ter
```

```notes
3 = "Uma nova a cada volta."
```

## incidente-gateway.log

{{quiz:c5-incident-1}}
