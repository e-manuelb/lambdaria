+++
title = "Testes com xUnit"
npc = "Mestre Benedito Aferidor"
hello = [
  "Parede em que ninguém bate pode estar oca. O teste é a batida: pequena, rápida e honesta no som.",
  "Faça primeiro o gabarito de medida, depois confie no que ele diz.",
]
after = "Muito bem. Um comportamento em cada teste, um nome para cada caso e nada que sobre para o próximo."

[techniques.csharp-theory-with-named-cases]
name = "Theory com casos nomeados"
desc = "Escreva a verificação uma vez como `[Theory]` e dê uma linha por caso, com nome, para o relatório dizer qual entrada falhou."

[techniques.csharp-one-behavior-per-test]
name = "Um comportamento por teste"
desc = "Cada teste verifica uma regra e leva o nome dela, então uma linha vermelha aponta uma regra quebrada."

[techniques.csharp-fresh-state-per-test]
name = "Estado novo em cada teste"
desc = "Cada teste cria os dados que altera, então o resultado não depende de quais testes rodaram antes."
+++

# Um arquivo de teste

- O teste chama o código.
- Ele diz o que espera.
- Ele precisa poder falhar.

## ideia.md

```md
# Um arquivo de teste
- Um único arquivo C# que referencia `xunit.v3` roda os testes com `dotnet run PrecoTests.cs`; o final `Tests` é só um costume de nome.
- `[Fact]` marca um método como um teste. O método não recebe argumentos.
- `Assert.Equal(esperado, obtido)`: o valor esperado vem primeiro, e o relatório de falha dá um rótulo a cada um.
- Em dois arrays ou listas, `Assert.Equal` compara os itens na ordem. `Assert.Same` pergunta se os dois são o mesmo objeto, e `Assert.NotEqual` pede uma diferença.
- O relatório termina com os totais. Um teste que falha faz o comando sair com erro, então a CI para.
- Veja a documentação do xUnit, "Getting Started with xUnit.net v3" e a documentação do .NET, "Unit testing C# code in .NET using dotnet test and xUnit".
- Compare: `crates/content/tests/`, onde Rust marca o teste com `#[test]` e verifica com `assert_eq!`.
```

```notes
4 = "A ordem aparece no relatório."
```

## PrecoTests.cs

```csharp
#:package xunit.v3
using Xunit;

public class ChecagensDePreco
{
    [Fact]
    public void PedidoPequenoPagaFrete()
    {
        Assert.Equal(120, Precos.Total(100));
    }

    [Fact]
    public void FreteGratisAPartirDe500()
    {
        Assert.Equal(500, Precos.Total(500));
    }
}

static class Precos
{
    public static int Total(int centavos) => centavos > 500 ? centavos : centavos + 20;
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: PrecoTests
  Discovered:  PrecoTests
  Starting:    PrecoTests
    ChecagensDePreco.FreteGratisAPartirDe500 [FAIL]
      Assert.Equal() Failure: Values differ
      Expected: 500
      Actual:   520
      Stack Trace:
        PrecoTests.cs(15,0): at ChecagensDePreco.FreteGratisAPartirDe500()
  Finished:    PrecoTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   PrecoTests  Total: 2, Errors: 0, Failed: 1, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
1 = "O jogo já fixa a versão. No seu computador, escreva `#:package xunit.v3@4.0.4`."
6 = "Cada marca é um teste."
13 = "A regra: grátis a partir de 500 centavos."
21 = "O bug: 500 ainda paga."
```

## incidente-testes.log

{{quiz:c1-incident-1}}

# Muitos casos

- Uma verificação, várias entradas.
- Cada caso tem o seu resultado.
- Um teste, uma regra.

## ideia.md

```md
# Muitos casos
- `[Theory]` é um teste com parâmetros. Cada linha de dados é um caso separado no relatório.
- `[InlineData]` guarda constantes escritas no atributo. Para valores montados no código, `[MemberData]` lê as linhas de um membro da classe.
- `TestDisplayName` dá um nome legível a uma linha.
- Uma asserção que falha lança uma exceção, então o resto daquele teste não roda.
- Dê ao teste o nome da regra que ele verifica. Se o nome precisa de "e", provavelmente são dois testes.
```

```notes
3 = "Só constantes."
```

## DescontoTests.cs

```csharp
#:package xunit.v3
using Xunit;

public class ChecagensDeDesconto
{
    public static TheoryData<int, int> PedidosGrandes => new()
    {
        { 500, 25 },
        { 1000, 50 },
    };

    [Theory]
    [InlineData(99, 0, TestDisplayName = "logo abaixo do limite")]
    [InlineData(100, 5, TestDisplayName = "exatamente no limite")]
    public void DescontoPequeno(int valor, int esperado)
    {
        Assert.Equal(esperado, Desconto.De(valor));
    }

    [Theory]
    [MemberData(nameof(PedidosGrandes))]
    public void DescontoGrande(int valor, int esperado)
    {
        Assert.Equal(esperado, Desconto.De(valor));
    }
}

static class Desconto
{
    public static int De(int valor) => valor > 100 ? valor / 20 : 0;
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: DescontoTests
  Discovered:  DescontoTests
  Starting:    DescontoTests
    exatamente no limite(valor: 100, esperado: 5) [FAIL]
      Assert.Equal() Failure: Values differ
      Expected: 5
      Actual:   0
      Stack Trace:
        DescontoTests.cs(17,0): at ChecagensDeDesconto.DescontoPequeno(Int32 valor, Int32 esperado)
           at InvokeStub_ChecagensDeDesconto.DescontoPequeno(Object, Span`1)
  Finished:    DescontoTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   DescontoTests  Total: 4, Errors: 0, Failed: 1, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
1 = "O jogo já fixa a versão. No seu computador, escreva `#:package xunit.v3@4.0.4`."
21 = "As linhas vêm da propriedade acima."
14 = "A regra diz que 100 já vale."
30 = "O código pede mais de 100."
```

## incidente-importacao.log

{{quiz:c2-incident-1}}

## incidente-compra.log

{{quiz:c2-incident-2}}

# Erros e testes assíncronos

- Um erro pode ser o resultado esperado.
- O tipo precisa bater.
- Testes assíncronos devolvem uma task.

## ideia.md

```md
# Erros e testes assíncronos
- `Assert.Throws<T>` roda uma lambda e só passa se ela lançar exatamente `T`, não um tipo derivado.
- `Assert.ThrowsAny<T>` aceita também tipos derivados.
- Os dois devolvem a exceção, então dá para verificar as propriedades dela.
- Um teste assíncrono é um método `async Task`. `Assert.ThrowsAsync<T>` devolve uma task, e a verificação acontece quando você faz `await` nela.
- `TestContext.Current.CancellationToken` é cancelado quando a execução é interrompida. Passe-o ao código testado.
```

```notes
2 = "O tipo exato."
```

## ReservaTests.cs

```csharp
#:package xunit.v3
using Xunit;

public class ChecagensDeReserva
{
    [Fact]
    public void RecusaZeroLugares()
    {
        var erro = Assert.Throws<ArgumentOutOfRangeException>(() => Lugares.Conferir(0));

        Assert.Equal("quantos", erro.ParamName);
    }

    [Fact]
    public async Task RecusaSalaCheia()
    {
        var sinal = TestContext.Current.CancellationToken;

        await Assert.ThrowsAsync<InvalidOperationException>(
            () => Lugares.ReservarAsync(90, sinal));
    }
}

static class Lugares
{
    public static void Conferir(int quantos) =>
        ArgumentOutOfRangeException.ThrowIfNegativeOrZero(quantos);

    public static async Task ReservarAsync(int quantos, CancellationToken sinal)
    {
        await Task.Delay(10, sinal);
        if (quantos > 80)
        {
            throw new InvalidOperationException("sala cheia");
        }
    }
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: ReservaTests
  Discovered:  ReservaTests
  Starting:    ReservaTests
  Finished:    ReservaTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   ReservaTests  Total: 2, Errors: 0, Failed: 0, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
1 = "O jogo já fixa a versão. No seu computador, escreva `#:package xunit.v3@4.0.4`."
11 = "O objeto da exceção também é verificado."
17 = "O token deste teste."
```

# Preparação e limpeza

- Todo teste começa limpo.
- A limpeza faz parte do teste.
- Compartilhe só o que é caro.

## ideia.md

```md
# Preparação e limpeza
- O xUnit cria uma instância nova da classe de teste para cada teste. O construtor é a preparação.
- Uma classe que declara `IDisposable` tem o `Dispose` chamado depois de cada teste.
- `IAsyncLifetime` acrescenta `InitializeAsync` e `DisposeAsync`, para preparação que precisa de `await`.
- `IClassFixture<T>` cria um único `T` para a classe inteira e o passa a cada instância. Use para o que demora a criar.
- Não conte com a ordem em que os testes rodam.
- Veja a documentação do xUnit, "Sharing Context between Tests".
```

```notes
2 = "Um objeto novo a cada vez."
```

## ArquivoTests.cs

```csharp
#:package xunit.v3
using Xunit;

public sealed class Precos : IAsyncLifetime
{
    public Dictionary<string, int> Tabela { get; } = [];

    public async ValueTask InitializeAsync()
    {
        await Task.Delay(10);
        Tabela["chá"] = 7;
    }

    public ValueTask DisposeAsync() => ValueTask.CompletedTask;
}

public sealed class ChecagensDeArquivo(Precos precos) : IClassFixture<Precos>, IDisposable
{
    private readonly string _pasta = Directory.CreateTempSubdirectory().FullName;

    [Fact]
    public void GravaORecibo()
    {
        var caminho = Path.Combine(_pasta, "recibo.txt");

        File.WriteAllText(caminho, $"chá {precos.Tabela["chá"]}");

        Assert.Equal("chá 7", File.ReadAllText(caminho));
    }

    public void Dispose() => Directory.Delete(_pasta, recursive: true);
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: ArquivoTests
  Discovered:  ArquivoTests
  Starting:    ArquivoTests
  Finished:    ArquivoTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   ArquivoTests  Total: 1, Errors: 0, Failed: 0, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
1 = "O jogo já fixa a versão. No seu computador, escreva `#:package xunit.v3@4.0.4`."
17 = "Uma fixture para a classe, uma pasta por teste."
19 = "Cada instância ganha a própria pasta."
31 = "Roda depois de cada teste."
```

## armadilha-lista.cs

{{quiz:c4-trap-1}}

## incidente-ordem.log

{{quiz:c4-incident-1}}

# Extra: saída e cobertura

- Anotações podem viajar com o teste.
- Projetos rodam com dotnet test.
- Cobertura mostra o que rodou.

## ideia.md

```md
# Extra: saída e cobertura
- Receba `ITestOutputHelper` no construtor para escrever linhas que pertencem ao teste atual.
- Projetos de teste de uma solução rodam com `dotnet test`. Com xUnit v3 no .NET 10 ou mais novo, o `global.json` precisa de `"test": { "runner": "Microsoft.Testing.Platform" }`.
- A cobertura de código registra quais linhas rodaram durante os testes. Ela não diz se algum resultado foi verificado.
- Veja a documentação do xUnit, "Capturing Output".
```

## RegistroTests.cs

```csharp
#:package xunit.v3
using Xunit;

public class ChecagensDeRegistro(ITestOutputHelper saida)
{
    [Fact]
    public void GuardaOProprioRegistro()
    {
        var soma = 6 * 7;
        saida.WriteLine($"a soma foi {soma}");

        Assert.Equal(42, soma);
    }
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: RegistroTests
  Discovered:  RegistroTests
  Starting:    RegistroTests
  Finished:    RegistroTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   RegistroTests  Total: 1, Errors: 0, Failed: 0, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
1 = "O jogo já fixa a versão. No seu computador, escreva `#:package xunit.v3@4.0.4`."
10 = "A linha fica com este teste."
```
