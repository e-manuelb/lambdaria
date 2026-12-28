+++
title = "Fakes e testes de integração"
npc = "Mestra Celeste Ensaio"
hello = [
  "Um ensaio não precisa da plateia, do teatro nem do relógio de verdade.",
  "Mas antes da estreia, toque uma vez no palco real.",
]
after = "Muito bem. Fakes atrás de interfaces pequenas, um relógio que você move, a API em memória e o banco real onde importa."

[techniques.csharp-fake-behind-a-small-interface]
name = "Um fake atrás de uma interface pequena"
desc = "A classe pede uma interface estreita, e o teste entrega um fake de poucas linhas escrito à mão."

[techniques.csharp-advance-the-clock-instead-of-sleeping]
name = "Mova o relógio, não durma"
desc = "O teste avança um `TimeProvider` falso até o instante exato que quer conferir."

[techniques.csharp-replace-services-in-the-test-host]
name = "Troque o serviço no host de teste"
desc = "O teste sobe as rotas reais em memória e registra a própria versão do que sai do processo."

[techniques.csharp-test-on-the-real-database]
name = "Banco real, limpo a cada teste"
desc = "O que depende de SQL e de restrições roda no PostgreSQL, numa transação que é desfeita."
+++

# Emendas e fakes

- Uma interface é uma emenda.
- O fake são poucas linhas.
- Teste de unidade não usa rede.

## ideia.md

```md
# Emendas
- Uma classe que faz `new` num servidor de e-mail não se testa sem ele.
- Peça uma interface no construtor. Esse ponto é uma emenda.
- Deixe a interface pequena: só o que esta classe usa.
- Um fake é uma classe comum que guarda o que recebeu.
- Não precisa de biblioteca de mocks para isso.
- Veja a documentação do .NET, "Unit testing best practices".
- Compare: `KeySource` em `crates/server/src/receipt.rs`.
```

```notes
6 = "Um fake não precisa de biblioteca."
```

## Matricula.cs

```csharp
var correio = new CorreioFalso();
var matricula = new Matricula(correio);

matricula.Registrar("ana@example.com");
matricula.Registrar("sem endereco");

foreach (var linha in correio.Enviados)
{
    Console.WriteLine(linha);
}

interface ICorreio
{
    void Enviar(string para, string assunto);
}

class Matricula(ICorreio correio)
{
    public void Registrar(string endereco)
    {
        if (endereco.Contains('@'))
        {
            correio.Enviar(endereco, "Boas-vindas");
        }
    }
}

class CorreioFalso : ICorreio
{
    public List<string> Enviados { get; } = [];

    public void Enviar(string para, string assunto) => Enviados.Add($"{para}: {assunto}");
}
```

```output
ana@example.com: Boas-vindas
```

```notes
5 = "O segundo endereço não tem `@`."
17 = "A classe pede, não cria."
```

## RenovacaoTests.cs

```csharp
#:package xunit.v3
using Xunit;

public class ConferenciaDeRenovacao
{
    [Fact]
    public void EstanteVaziaNaoEnviaNada()
    {
        var estante = new EstanteFalsa();

        Assert.Equal(0, new Renovacao(estante).Executar());
    }

    [Fact]
    public void CadaLivroAtrasadoConta()
    {
        var estante = new EstanteFalsa("Atlas", "Cartilha");

        Assert.Equal(2, new Renovacao(estante).Executar());
    }
}

interface IEstante
{
    IReadOnlyList<string> Atrasados();
}

class Renovacao(IEstante estante)
{
    public int Executar() => estante.Atrasados().Count;
}

class EstanteFalsa(params string[] titulos) : IEstante
{
    public IReadOnlyList<string> Atrasados() => titulos;
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: RenovacaoTests
  Discovered:  RenovacaoTests
  Starting:    RenovacaoTests
  Finished:    RenovacaoTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   RenovacaoTests  Total: 2, Errors: 0, Failed: 0, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
1 = "O jogo já fixa a versão. No seu computador, escreva `#:package xunit.v3@4.0.4`."
9 = "Preparação: o fake começa vazio."
17 = "O teste escolhe os dados."
```

## incidente-correio.log

{{quiz:c1-incident-1}}

# O tempo sob controle

- O relógio falso espera você.
- Confira antes e no limite.
- Sem esperas reais.

## ideia.md

```md
# Um relógio nas suas mãos
- Código que espera recebe um `TimeProvider`.
- O `FakeTimeProvider` fica parado até você chamar `Advance`.
- Confira o instante logo antes e o instante exato.
- A espera é criada no mesmo relógio: `Task.Delay(tempo, relogio)`.
- Uma suíte que dorme fica mais lenta a cada teste.
- A retentativa com recuo espera mais a cada vez; um valor em cache vence pelo relógio.
- Veja a documentação do .NET, "TimeProvider".
- Compare: o relógio injetado em `crates/server/src/clock.rs`.
```

```notes
3 = "Parado até você mandar."
```

## RelogioTests.cs

```csharp
#:package xunit.v3
#:package Microsoft.Extensions.TimeProvider.Testing
using Microsoft.Extensions.Time.Testing;
using Xunit;

public class ConferenciaDoRelogio
{
    [Fact]
    public async Task EsperaMaisACadaVez()
    {
        var relogio = new FakeTimeProvider();
        var chamadas = 0;

        var envio = Tentativa.EnviarAsync(() => ++chamadas == 3, relogio);
        relogio.Advance(TimeSpan.FromSeconds(2));
        Assert.Equal(2, chamadas);
        relogio.Advance(TimeSpan.FromMilliseconds(3999));
        Assert.Equal(2, chamadas);
        relogio.Advance(TimeSpan.FromMilliseconds(1));
        Assert.True(await envio);
        Assert.Equal(3, chamadas);
    }

    [Fact]
    public void CarregaDeNovoQuandoEnvelhece()
    {
        var relogio = new FakeTimeProvider();
        var cargas = 0;
        var cache = new Cache(() => ++cargas, TimeSpan.FromMinutes(5), relogio);

        Assert.Equal(1, cache.Ler());
        relogio.Advance(TimeSpan.FromMinutes(4));
        Assert.Equal(1, cache.Ler());
        relogio.Advance(TimeSpan.FromMinutes(1));
        Assert.Equal(2, cache.Ler());
    }
}

static class Tentativa
{
    public static async Task<bool> EnviarAsync(Func<bool> enviar, TimeProvider relogio)
    {
        var pausa = TimeSpan.FromSeconds(2);
        for (var vez = 1; vez < 3; vez++)
        {
            if (enviar())
            {
                return true;
            }

            await Task.Delay(pausa, relogio);
            pausa *= 2;
        }

        return enviar();
    }
}

class Cache(Func<int> carregar, TimeSpan validade, TimeProvider relogio)
{
    private int? _valor;
    private long _carregadoEm;

    public int Ler()
    {
        if (_valor is null || relogio.GetElapsedTime(_carregadoEm) >= validade)
        {
            _valor = carregar();
            _carregadoEm = relogio.GetTimestamp();
        }

        return _valor.Value;
    }
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: RelogioTests
  Discovered:  RelogioTests
  Starting:    RelogioTests
  Finished:    RelogioTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   RelogioTests  Total: 2, Errors: 0, Failed: 0, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
1 = "O jogo já fixa a versão. No seu computador, escreva `#:package xunit.v3@4.0.4`."
2 = "O jogo já fixa a versão. No seu computador, escreva `#:package Microsoft.Extensions.TimeProvider.Testing@11.1.0`."
15 = "Acabou a primeira pausa: nova tentativa."
17 = "A segunda pausa dura o dobro."
32 = "Ainda dentro dos cinco minutos."
34 = "Exatamente cinco minutos de idade."
```

## armadilha-entrada.cs

{{quiz:c2-trap-1}}

## incidente-suite.log

{{quiz:c2-incident-1}}

# A API em memória

- As rotas reais, sem porta.
- Troque o que sai do processo.
- Vale o último registro.

## ideia.md

```md
# A API em memória
- O `TestServer` roda rotas, binding e JSON sem porta.
- Monte a aplicação num método que o teste possa chamar.
- Deixe o teste somar registros antes do `Build`.
- Quando um tipo de serviço é registrado duas vezes, vale o último.
- Troque só o que sai do processo: e-mail, pagamento, cotação.
- Veja a documentação do .NET, "Integration tests in ASP.NET Core".
```

```notes
5 = "Aqui a ordem importa."
```

## CotacaoApiTests.cs

```csharp
#:sdk Microsoft.NET.Sdk.Web
#:package Microsoft.AspNetCore.TestHost
#:package xunit.v3
using Microsoft.AspNetCore.TestHost;
using Xunit;

public class ConferenciaDeCotacao
{
    [Fact]
    public async Task MostraOPrecoConvertido()
    {
        var token = TestContext.Current.CancellationToken;
        await using var app = Loja.Montar(servicos =>
            servicos.AddSingleton<ICambio>(new CambioFixo(3)));
        await app.StartAsync(token);

        var corpo = await app.GetTestClient().GetStringAsync("/preco/7", token);

        Assert.Equal("21", corpo);
    }
}

static class Loja
{
    public static WebApplication Montar(Action<IServiceCollection> trocar)
    {
        var builder = WebApplication.CreateBuilder();
        builder.Logging.ClearProviders();
        builder.WebHost.UseTestServer();
        builder.Services.AddSingleton<ICambio, CambioDoBanco>();
        trocar(builder.Services);
        var app = builder.Build();
        app.MapGet("/preco/{moedas:int}", (int moedas, ICambio cambio) => $"{moedas * cambio.Hoje()}");
        return app;
    }
}

interface ICambio
{
    int Hoje();
}

class CambioDoBanco : ICambio
{
    public int Hoje() => throw new InvalidOperationException("sem rede nos testes");
}

class CambioFixo(int taxa) : ICambio
{
    public int Hoje() => taxa;
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: CotacaoApiTests
  Discovered:  CotacaoApiTests
  Starting:    CotacaoApiTests
  Finished:    CotacaoApiTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   CotacaoApiTests  Total: 1, Errors: 0, Failed: 0, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
2 = "O jogo já fixa a versão. No seu computador, escreva `#:package Microsoft.AspNetCore.TestHost@11.0.1`."
3 = "O jogo já fixa a versão. No seu computador, escreva `#:package xunit.v3@4.0.4`."
14 = "Somado depois do real."
31 = "O gancho do teste."
```

# O banco de verdade

- O PostgreSQL impõe as regras.
- Uma transação por teste.
- Cada teste cria os seus dados.

## ideia.md

```md
# Contra o PostgreSQL
- Uma lista em memória não tem chave primária, estrangeira nem tipo de coluna.
- Consultas e restrições se testam no banco que vai para produção.
- A string de conexão vem de `ConnectionStrings__Default`.
- Abra uma transação antes de cada teste e nunca confirme.
- Cada teste grava as linhas que lê.
- Veja a documentação do .NET, "Testing against your production database system".
```

```notes
5 = "Nada fica para trás."
```

## EmprestimoTests.cs

```csharp
#:package Npgsql
#:package xunit.v3
using Npgsql;
using Xunit;

public class ConferenciaDeEmprestimo : IAsyncLifetime
{
    private NpgsqlConnection _conexao = null!;
    private NpgsqlTransaction _transacao = null!;

    public async ValueTask InitializeAsync()
    {
        _conexao = new NpgsqlConnection(Environment.GetEnvironmentVariable("ConnectionStrings__Default"));
        await _conexao.OpenAsync();
        _transacao = await _conexao.BeginTransactionAsync();
        await RodarAsync("create table emprestimos (livro int primary key, leitor text not null)");
        await RodarAsync("insert into emprestimos values (7, 'Ana')");
    }

    [Fact]
    public async Task UmLivroSaiUmaVez()
    {
        var erro = await Assert.ThrowsAsync<PostgresException>(
            () => RodarAsync("insert into emprestimos values (7, 'Rui')"));

        Assert.Equal(PostgresErrorCodes.UniqueViolation, erro.SqlState);
    }

    [Fact]
    public async Task OutroLivroEstaLivre()
    {
        Assert.Equal(1, await RodarAsync("insert into emprestimos values (8, 'Rui')"));
    }

    public async ValueTask DisposeAsync()
    {
        await _transacao.RollbackAsync();
        await _conexao.DisposeAsync();
    }

    private async Task<int> RodarAsync(string sql)
    {
        await using var comando = new NpgsqlCommand(sql, _conexao, _transacao);
        return await comando.ExecuteNonQueryAsync();
    }
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: EmprestimoTests
  Discovered:  EmprestimoTests
  Starting:    EmprestimoTests
  Finished:    EmprestimoTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   EmprestimoTests  Total: 2, Errors: 0, Failed: 0, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
1 = "O jogo já fixa a versão. No seu computador, escreva `#:package Npgsql@11.0.0`."
2 = "O jogo já fixa a versão. No seu computador, escreva `#:package xunit.v3@4.0.4`."
15 = "Tudo abaixo acontece dentro dela."
37 = "Desfaz a tabela e as linhas."
```

## incidente-catalogo.log

{{quiz:c4-incident-1}}

# Extra: instável e frágil

- Mesmo código, mesmo resultado.
- Confira o que importa.
- Espião é para efeitos.

## ideia.md

```md
# Testes em que se confia
- Um teste instável passa e falha com o mesmo código.
- Causas comuns: esperas reais, o relógio da máquina, estado compartilhado, ordem.
- Teste o resultado que quem chama enxerga.
- Um teste que lista cada chamada quebra quando você reorganiza o código.
- Guarde as chamadas só quando a chamada é o ponto, como uma cobrança.
- Veja a documentação do .NET, "Unit testing best practices".
```

```notes
4 = "O resultado, não o caminho."
```

## LivroCaixa.cs

```csharp
var livro = new LivroCaixaEspiao();

new UmPorUm(livro).Fechar([5, 7]);
Console.WriteLine($"chamadas {livro.Chamadas}, total {livro.Total}");

livro = new LivroCaixaEspiao();
new DeUmaVez(livro).Fechar([5, 7]);
Console.WriteLine($"chamadas {livro.Chamadas}, total {livro.Total}");

interface ILivroCaixa
{
    void Somar(int valor);
}

class UmPorUm(ILivroCaixa livro)
{
    public void Fechar(int[] valores)
    {
        foreach (var valor in valores)
        {
            livro.Somar(valor);
        }
    }
}

class DeUmaVez(ILivroCaixa livro)
{
    public void Fechar(int[] valores) => livro.Somar(valores.Sum());
}

class LivroCaixaEspiao : ILivroCaixa
{
    public int Chamadas { get; private set; }
    public int Total { get; private set; }

    public void Somar(int valor)
    {
        Chamadas++;
        Total += valor;
    }
}
```

```output
chamadas 2, total 12
chamadas 1, total 12
```

```notes
3 = "Duas chamadas."
7 = "Mesmo total com uma."
```

## incidente-noturno.log

{{quiz:c5-incident-1}}
