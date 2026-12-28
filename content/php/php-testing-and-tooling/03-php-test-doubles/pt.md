+++
title = "Falsos, stubs e mocks"
npc = "Mestra Lucinda Espelho"
hello = [
  "No meu palco ninguém bebe veneno de verdade. A taça é pintada, e a cena funciona do mesmo jeito.",
  "Escolha o dublê com cuidado: um ruim ensaia uma peça que nunca vai ao ar.",
]
after = "Agora você sabe quem pode substituir quem e o que o ensaio nunca vai contar."

[techniques.php-fake-behind-interface]
name = "Um falso atrás de uma interface pequena"
desc = "O código depende de um contrato curto, e o teste entrega um substituto simples."

[techniques.php-stub-queries-mock-commands]
name = "Stubs para consultas, mocks para comandos"
desc = "Responda o que o código pergunta; exija só as chamadas que são o ponto do teste."

[techniques.php-injected-clock]
name = "Um relógio injetado"
desc = "O código pede a hora a um objeto, e o teste a define."
+++

# Uma emenda no código

- Um teste só substitui o que é passado de fora.
- Uma interface pequena permite um substituto simples.

## ideia.md

```md
# A porta do palco
- Uma emenda é um ponto em que o teste coloca outra coisa sem editar o código testado.
- Receba os colaboradores no construtor, com o tipo de interfaces pequenas que citam só o que se usa.
- Um falso é uma implementação mais simples que funciona, escrita à mão, como um repositório guardado num array.
- A mesma ideia no Rust do Lambdaria: o falso `FakeGitHub` em `crates/server/tests/support/github.rs`.
```

## EstanteTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

interface Livros
{
    public function titulo(int $id): ?string;
}

final class LivrosEmMemoria implements Livros
{
    /** @param array<int, string> $titulos */
    public function __construct(private array $titulos) {}

    public function titulo(int $id): ?string
    {
        return $this->titulos[$id] ?? null;
    }
}

final class Estante
{
    public function __construct(private Livros $livros) {}

    public function rotulo(int $id): string
    {
        return $this->livros->titulo($id) ?? 'livro desconhecido';
    }
}

final class EstanteTest extends TestCase
{
    #[Test]
    public function nomeiaUmLivroAusente(): void
    {
        $estante = new Estante(new LivrosEmMemoria([1 => 'Vidas Secas']));

        self::assertSame('livro desconhecido', $estante->rotulo(2));
    }
}
```

```output
PHPUnit 13.5.4 by Sebastian Bergmann and contributors.

Runtime:       PHP 8.5.14

.                                                                   1 / 1 (100%)

Time: 00:00, Memory: 22.00 MB

OK (1 test, 1 assertion)
```

```notes
28 = "A classe pede a interface, então a versão em array serve."
```

# Stubs e mocks

- O PHPUnit monta substitutos a partir de uma interface.
- Um stub responde; um mock também confere as chamadas.

## ideia.md

```md
# Falas e deixas
- `createStub(X::class)` devolve um objeto que responde com o que você definir em `willReturn`.
- `createMock(X::class)` acrescenta expectativas: `expects($this->once())`, ou `never()`, depois `method` e `with`.
- Uma consulta devolve dados; um comando muda algo lá fora, como enviar uma carta.
- Cada chamada exigida prende o teste a como o código funciona, e não só ao que ele faz.
- Veja o manual do PHPUnit, "Test Doubles".
```

## LembreteTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

interface Dividas
{
    public function devido(string $socio): int;
}

interface Correio
{
    public function enviar(string $para, string $texto): void;
}

final class Lembrete
{
    public function __construct(private Dividas $dividas, private Correio $correio) {}

    public function rodar(string $socio): void
    {
        $valor = $this->dividas->devido($socio);
        if ($valor > 0) {
            $this->correio->enviar($socio, "voce deve $valor");
        }
    }
}

final class LembreteTest extends TestCase
{
    #[Test]
    public function escreveParaQuemDeve(): void
    {
        $dividas = $this->createStub(Dividas::class);
        $dividas->method('devido')->willReturn(30);
        $correio = $this->createMock(Correio::class);
        $correio->expects($this->once())->method('enviar')->with('ana', 'voce deve 30');

        new Lembrete($dividas, $correio)->rodar('ana');
    }
}
```

```output
PHPUnit 13.5.4 by Sebastian Bergmann and contributors.

Runtime:       PHP 8.5.14

.                                                                   1 / 1 (100%)

Time: 00:00.001, Memory: 22.00 MB

OK (1 test, 3 assertions)
```

```notes
39 = "A consulta só é respondida."
41 = "O comando é o assunto do teste."
```

## FechamentoTest.php

{{quiz:c2-trap-1}}

## incidente-refatoracao.log

{{quiz:c2-incident-1}}

# Um tempo que você define

- Código que lê o relógio real muda de ideia a cada segundo.
- Peça a hora a um objeto.

## ideia.md

```md
# O relógio de cena
- A PSR-20, Clock, tem um método: `ClockInterface::now()` devolve um `DateTimeImmutable`.
- A aplicação passa um relógio que lê a máquina; um teste passa um relógio parado.
- Com o acaso é igual: um `Randomizer` com motor semeado repete a sequência.
```

## relogio_parado.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Psr\Clock\ClockInterface;

final class RelogioParado implements ClockInterface
{
    public function __construct(private DateTimeImmutable $instante) {}

    public function now(): DateTimeImmutable
    {
        return $this->instante;
    }
}

function saudacao(ClockInterface $relogio): string
{
    return (int) $relogio->now()->format('G') < 12 ? 'bom dia' : 'boa tarde';
}

echo saudacao(new RelogioParado(new DateTimeImmutable('2026-03-01 09:00'))), "\n";
echo saudacao(new RelogioParado(new DateTimeImmutable('2026-03-01 12:00'))), "\n";
```

```output
bom dia
boa tarde
```

```notes
25 = "O meio-dia é pedido direto, sem esperar."
```

## sorteio_semeado.php

```php
<?php

declare(strict_types=1);

use Random\Engine\Mt19937;
use Random\Randomizer;

function sortear(Randomizer $acaso): string
{
    return implode(' ', [$acaso->getInt(1, 6), $acaso->getInt(1, 6), $acaso->getInt(1, 6)]);
}

$primeiro = sortear(new Randomizer(new Mt19937(2026)));
$denovo = sortear(new Randomizer(new Mt19937(2026)));

var_dump($primeiro === $denovo);
```

```output
bool(true)
```

```notes
14 = "A mesma semente dá os mesmos três números."
```

## incidente-meia-noite.log

{{quiz:c3-incident-1}}

# Handlers e repositórios

- Um handler é chamado como qualquer objeto.
- SQL se testa num banco, não num falso.

## ideia.md

```md
# Uma sala de ensaio pequena
- Monte uma requisição PSR-7, chame `handle` e confira o status e o corpo: não precisa de servidor.
- `(string) $resposta->getBody()` lê o corpo inteiro desde o começo.
- Um repositório contém SQL, então execute-o: o SQLite em memória dá um banco novo a cada teste.
- SQLite e PostgreSQL diferem. Mantenha alguns testes no banco de produção.
```

## SaudeTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Nyholm\Psr7\Factory\Psr17Factory;
use Psr\Http\Message\ResponseInterface;
use Psr\Http\Message\ServerRequestInterface;
use Psr\Http\Server\RequestHandlerInterface;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

final class Saude implements RequestHandlerInterface
{
    public function handle(ServerRequestInterface $requisicao): ResponseInterface
    {
        $resposta = new Psr17Factory()->createResponse(200);
        $resposta->getBody()->write('no ar');
        return $resposta;
    }
}

final class SaudeTest extends TestCase
{
    #[Test]
    public function respondeQueEstaNoAr(): void
    {
        $requisicao = new Psr17Factory()->createServerRequest('GET', '/saude');

        $resposta = new Saude()->handle($requisicao);

        self::assertSame('no ar', (string) $resposta->getBody());
    }
}
```

```output
PHPUnit 13.5.4 by Sebastian Bergmann and contributors.

Runtime:       PHP 8.5.14

.                                                                   1 / 1 (100%)

Time: 00:00.001, Memory: 22.00 MB

OK (1 test, 1 assertion)
```

```notes
31 = "Sem porta e sem servidor web."
```

## CidadesTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

final class Cidades
{
    public function __construct(private PDO $banco) {}

    public function incluir(string $nome): void
    {
        $this->banco->prepare('INSERT INTO cidades (nome) VALUES (?)')->execute([$nome]);
    }

    public function contar(): int
    {
        $resultado = $this->banco->query('SELECT count(*) FROM cidades');
        return $resultado === false ? 0 : (int) $resultado->fetchColumn();
    }
}

final class CidadesTest extends TestCase
{
    #[Test]
    public function guardaUmaCidade(): void
    {
        $banco = new PDO('sqlite::memory:');
        $banco->exec('CREATE TABLE cidades (nome TEXT NOT NULL)');
        $cidades = new Cidades($banco);

        $cidades->incluir('Crato');

        self::assertSame(1, $cidades->contar());
    }
}
```

```output
PHPUnit 13.5.4 by Sebastian Bergmann and contributors.

Runtime:       PHP 8.5.14

.                                                                   1 / 1 (100%)

Time: 00:00.001, Memory: 22.00 MB

OK (1 test, 1 assertion)
```

```notes
31 = "O banco existe só enquanto esta conexão existir."
```

## incidente-coluna.log

{{quiz:c4-incident-1}}

# Extra: um contrato, dois atores

- Um falso só serve enquanto se comporta como o verdadeiro.
- Testes de contrato mantêm os dois honestos.

## ideia.md

```md
# O substituto
- Um teste de contrato é escrito contra a interface, numa classe de teste abstrata.
- Cada implementação ganha uma subclasse concreta que só diz como construí-la.
- O PHPUnit roda os testes herdados uma vez para cada subclasse.
- No Rust do Lambdaria, veja os auxiliares de teste em `crates/server/tests/it/ws.rs`, usados por vários testes.
```

## AssentosEmArrayTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

interface Assentos
{
    public function reservar(string $assento): bool;
}

final class AssentosEmArray implements Assentos
{
    /** @var array<string, true> */
    private array $ocupados = [];

    public function reservar(string $assento): bool
    {
        $livre = !isset($this->ocupados[$assento]);
        $this->ocupados[$assento] = true;
        return $livre;
    }
}

abstract class ContratoDeAssentos extends TestCase
{
    abstract protected function assentos(): Assentos;

    #[Test]
    public function umAssentoSaiUmaVezSo(): void
    {
        $assentos = $this->assentos();

        self::assertTrue($assentos->reservar('12A'));
        self::assertFalse($assentos->reservar('12A'));
    }
}

final class AssentosEmArrayTest extends ContratoDeAssentos
{
    protected function assentos(): Assentos
    {
        return new AssentosEmArray();
    }
}
```

```output
PHPUnit 13.5.4 by Sebastian Bergmann and contributors.

Runtime:       PHP 8.5.14

.                                                                   1 / 1 (100%)

Time: 00:00, Memory: 22.00 MB

OK (1 test, 2 assertions)
```

```notes
42 = "Uma versão com banco ganharia mais uma subclasse como esta."
```
