+++
title = "Testes de unidade com PHPUnit"
npc = "Mestre Silas Calibre"
hello = [
  "Não pergunto se a balança funciona. Ponho um peso conhecido nela.",
  "Um peso, uma leitura, anotada onde qualquer um possa repetir.",
]
after = "Agora você sabe pôr um peso conhecido no seu código e ler o que o ponteiro diz."

[techniques.php-one-behaviour-per-test]
name = "Um comportamento por teste"
desc = "Um teste afirma uma coisa sobre o código, e o nome dele diz o que quebrou."

[techniques.php-named-data-cases]
name = "Data providers com casos nomeados"
desc = "A mesma verificação roda sobre uma tabela de casos, cada um com um nome."

[techniques.php-fresh-fixture]
name = "Um cenário novo por teste"
desc = "Cada teste monta o que usa, e a ordem dos testes não importa."
+++

# Um primeiro teste

- Um teste é um método que roda código e afirma o que saiu.
- O PHPUnit encontra os testes e informa o resultado.

## ideia.md

```md
# O peso conhecido
- Uma classe de teste estende `TestCase`. Um método público é um teste quando tem `#[Test]` ou o nome começa com `test`.
- `assertSame` compara com `===`, a comparação estrita.
- `assertEquals` compara de forma frouxa, de modo parecido com `==`.
- Mantenha um comportamento em cada teste.
- Veja o manual do PHPUnit, "Writing Tests for PHPUnit" e "Assertions".
```

## PrecoTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

function totalEmCentavos(int $unidade, int $quantidade): int
{
    return $unidade * $quantidade;
}

final class PrecoTest extends TestCase
{
    #[Test]
    public function doisItensCustamODobroDaUnidade(): void
    {
        self::assertSame(700, totalEmCentavos(350, 2));
    }

    #[Test]
    public function nenhumItemNaoCustaNada(): void
    {
        self::assertSame(0, totalEmCentavos(350, 0));
    }
}
```

```output
PHPUnit 13.5.4 by Sebastian Bergmann and contributors.

Runtime:       PHP 8.5.14

..                                                                  2 / 2 (100%)

Time: 00:00, Memory: 22.00 MB

OK (2 tests, 2 assertions)
```

```notes
23 = "Primeiro o esperado, depois o obtido."
```

## ContagemCaixasTest.php

{{quiz:c1-trap-1}}

# Vermelho de propósito

- O relatório de falha diz o que era esperado e o que veio.
- Uma exceção lançada pode ser o comportamento esperado.

## ideia.md

```md
# Lendo o ponteiro
- Num diff, `-` marca o valor esperado e `+` o obtido.
- Uma asserção que falha conta como falha; uma exceção inesperada conta como erro.
- `$this->expectException(...)` e `expectExceptionMessage` são declarados antes da chamada que lança.
- A verificação da mensagem passa quando o texto contém o trecho informado.
```

## RotuloTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

/** @return array{cidade: string, zona: int} */
function rotulo(string $cidade, int $zona): array
{
    return ['cidade' => strtoupper($cidade), 'zona' => $zona];
}

final class RotuloTest extends TestCase
{
    #[Test]
    public function mantemACidadeComoFoiDigitada(): void
    {
        self::assertSame(['cidade' => 'Natal', 'zona' => 4], rotulo('Natal', 4));
    }
}
```

```output
PHPUnit 13.5.4 by Sebastian Bergmann and contributors.

Runtime:       PHP 8.5.14

F                                                                   1 / 1 (100%)

Time: 00:00, Memory: 22.00 MB

There was 1 failure:

1) RotuloTest::mantemACidadeComoFoiDigitada
Failed asserting that two arrays are identical.
--- Expected
+++ Actual
@@ @@
 Array &0 [
-    'cidade' => 'Natal',
+    'cidade' => 'NATAL',
     'zona' => 4,
 ]

RotuloTest.php:21

FAILURES!
Tests: 1, Assertions: 1, Failures: 1.
```

```notes
20 = "Ou o teste está errado sobre o código, ou o código está errado: o diff mostra qual valor difere."
```

## AssentoTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

function assento(int $numero): string
{
    if ($numero < 1) {
        throw new InvalidArgumentException("o assento $numero nao existe");
    }
    return "assento $numero";
}

final class AssentoTest extends TestCase
{
    #[Test]
    public function recusaOAssentoZero(): void
    {
        $this->expectException(InvalidArgumentException::class);
        $this->expectExceptionMessage('nao existe');
        assento(0);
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
25 = "A expectativa já está de pé antes da chamada."
```

## incidente-reserva.log

{{quiz:c2-incident-1}}

# Uma tabela de casos

- Um método de teste pode rodar uma vez por caso.
- Nomes transformam o relatório em frases.

## ideia.md

```md
# Muitos pesos, uma balança
- `#[DataProvider('nome')]` busca os casos num método `public static`; cada entrada traz os argumentos de uma execução.
- Uma chave de texto nomeia o caso, e o relatório a mostra.
- `#[TestWith([...])]` escreve um caso logo acima do método.
- Cada caso conta como um teste. O `--testdox` imprime os nomes como frases.
- Escolha casos dos dois lados de cada fronteira.
- Veja o manual do PHPUnit, "Data Providers".
```

## FreteTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

function frete(int $gramas): int
{
    return $gramas <= 500 ? 9 : 15;
}

final class FreteTest extends TestCase
{
    /** @return array<string, array{int, int}> */
    public static function pesos(): array
    {
        return [
            'uma carta' => [20, 9],
            'exatamente o limite' => [500, 9],
            'um grama acima' => [501, 15],
        ];
    }

    #[Test]
    #[DataProvider('pesos')]
    public function cobraPeloPeso(int $gramas, int $preco): void
    {
        self::assertSame($preco, frete($gramas));
    }
}
```

```output
PHPUnit 13.5.4 by Sebastian Bergmann and contributors.

Runtime:       PHP 8.5.14

...                                                                 3 / 3 (100%)

Time: 00:00, Memory: 22.00 MB

Frete
 ✔ Cobra pelo peso with data set "uma carta"
 ✔ Cobra pelo peso with data set "exatamente o limite"
 ✔ Cobra pelo peso with data set "um grama acima"

OK (3 tests, 3 assertions)
```

```notes
25 = "O próprio limite tem um caso só dele."
```

## incidente-desconto.log

{{quiz:c3-incident-1}}

# Cada teste começa limpo

- Estado que sobrevive a um teste vaza para o próximo.
- Monte o cenário de novo a cada teste.

## ideia.md

```md
# Uma bancada limpa
- O PHPUnit cria um objeto novo da classe de teste para cada teste e chama `setUp` antes dele.
- `setUpBeforeClass` roda uma única vez para a classe inteira.
- Propriedades estáticas e globais sobrevivem de um teste para o outro.
- Um teste não pode precisar que outro tenha rodado antes.
- `--filter texto` roda só os testes cujo nome combina.
- Veja o manual do PHPUnit, "Fixtures" e "The Command-Line Test Runner".
```

## FilaTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

final class FilaTest extends TestCase
{
    /** @var list<string> */
    private array $fila = [];

    protected function setUp(): void
    {
        $this->fila = ['Ana'];
    }

    #[Test]
    public function quemChegaVaiParaOFim(): void
    {
        $this->fila[] = 'Bia';
        self::assertSame(['Ana', 'Bia'], $this->fila);
    }

    #[Test]
    public function comecaComUmaPessoa(): void
    {
        self::assertCount(1, $this->fila);
    }
}
```

```output
PHPUnit 13.5.4 by Sebastian Bergmann and contributors.

Runtime:       PHP 8.5.14

..                                                                  2 / 2 (100%)

Time: 00:00, Memory: 22.00 MB

OK (2 tests, 2 assertions)
```

```notes
15 = "Roda antes de cada teste, então o segundo nunca vê a Bia."
```

## incidente-suite.log

{{quiz:c4-incident-1}}

# Extra: os testes são bons?

- A cobertura diz o que rodou.
- O teste de mutação pergunta se uma mudança seria percebida.

## ideia.md

```md
# Testando a balança
- A cobertura lista as linhas que rodaram nos testes. Para medi-la, o PHPUnit precisa de uma extensão como PCOV ou Xdebug.
- Uma linha pode rodar sem que nenhuma asserção olhe o efeito dela.
- O teste de mutação altera o código de propósito, por exemplo uma comparação, e roda os testes de novo.
- Uma alteração que nenhum teste percebe aponta um caso que falta.
- No Rust do Lambdaria, as funções `#[test]` de `crates/shared/src/progress.rs` fazem esse papel; veja o mestre `testing`.
```

## na_mao.php

```php
<?php

declare(strict_types=1);

$original = fn (int $idade): bool => $idade >= 18;
$mutante = fn (int $idade): bool => $idade > 18;

foreach ([10, 30] as $idade) {
    echo $idade, $original($idade) === $mutante($idade) ? " igual" : " difere", "\n";
}
```

```output
10 igual
30 igual
```

```notes
9 = "Essas duas idades não distinguem as versões, e testes feitos com elas não perceberiam a mudança."
```
