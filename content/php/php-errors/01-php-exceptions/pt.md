+++
title = "Exceções"
npc = "Mestra Iara Quill"
hello = [
  "Alguma coisa vai dar errado. O que importa é quem fica sabendo.",
  "Uma exceção é um recado com um caminho. Aprenda o caminho.",
]
after = "Muito bem. Agora suas falhas chegam a quem pode agir."

[techniques.php-catch-narrowest]
name = "Capturar o tipo mais estreito"
desc = "Nomeie a falha que você sabe tratar e deixe as outras subirem."

[techniques.php-keep-the-previous]
name = "Manter a causa com `$previous`"
desc = "Uma exceção nova que embrulha outra a repassa, e a causa raiz sobrevive."

[techniques.php-finally-cleanup]
name = "`finally` para limpar"
desc = "O que precisa ser liberado vai no `finally`, que roda no sucesso e na falha."
+++

# Lançar e capturar

- `throw` sai da função na hora e procura um `catch`.
- O tipo escrito no `catch` decide o que é capturado.

## ideia.md

```md
# Duas famílias
- `Throwable` é o que pode ser lançado. Abaixo dele estão `Exception` e `Error`.
- `Exception` é para falhas que o programa espera, como `RuntimeException` ou `InvalidArgumentException`.
- `Error` é para defeitos do código ou do motor: `TypeError`, `ValueError`, `DivisionByZeroError`.
- `catch (X $e)` pega `X` e suas subclasses. Os blocos são testados de cima para baixo.
- Sem par, o processo termina com "Uncaught", código de saída 255 e um rastro de pilha. Veja o manual, "Predefined Exceptions".
```

```notes
3 = "A maioria das suas falhas vem deste lado."
6 = "Na web, a requisição morre aqui."
```

## estorno.php

```php
<?php

declare(strict_types=1);

function estornar(int $centavos): string
{
    if ($centavos <= 0) {
        throw new InvalidArgumentException("o valor deve ser positivo");
    }
    return "estornado $centavos";
}

try {
    echo estornar(500), "\n";
    echo estornar(0), "\n";
    echo "nunca chega\n";
} catch (InvalidArgumentException $e) {
    echo "recusado: ", $e->getMessage(), "\n";
}
```

```output
estornado 500
recusado: o valor deve ser positivo
```

```notes
17 = "Só este tipo de falha é tratado aqui."
```

## motor.php

```php
<?php

declare(strict_types=1);

try {
    echo intdiv(10, 0), "\n";
} catch (DivisionByZeroError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}

function familia(Throwable $e): string
{
    return $e instanceof Exception ? "excecao" : "erro";
}

echo familia(new TypeError("x")), "\n";
echo familia(new RuntimeException("y")), "\n";
```

```output
DivisionByZeroError: Division by zero
erro
excecao
```

```notes
13 = "Um `Error` não é uma `Exception`."
```

## sem_captura.php

```php
<?php

declare(strict_types=1);

/** @param array<int, string> $usuarios */
function buscar(array $usuarios, int $id): string
{
    return $usuarios[$id] ?? throw new RuntimeException("usuario $id nao encontrado");
}

echo "inicio\n";
echo buscar([1 => "ana"], 2), "\n";
echo "nunca chega\n";
```

```output
inicio
Fatal error: Uncaught RuntimeException: usuario 2 nao encontrado in sem_captura.php:8
Stack trace:
#0 sem_captura.php(12): buscar(Array, 2)
#1 {main}
  thrown in sem_captura.php on line 8
```

```notes
8 = "`throw` é uma expressão, por isso cabe depois de `??`."
12 = "Ninguém captura, então o script para."
```

## importar.php

{{quiz:c1-trap-1}}

# finally, vários tipos e formas curtas

- `finally` sempre roda quando o bloco é deixado.
- Um `catch` pode citar vários tipos.

## ideia.md

```md
# Saindo do bloco
- `finally` roda depois do `try` ou do `catch`, tenha saído pelo fim, por `return` ou por `throw`.
- Um `return` dentro do `finally` substitui o valor ou a exceção que estava saindo.
- `catch (A | B $e)` trata dois tipos do mesmo jeito.
- `json_decode` com `JSON_THROW_ON_ERROR` lança `JsonException` numa entrada ruim.
- `catch (A)` sem variável é permitido quando o objeto não é usado (PHP 8.0).
- Veja o manual, "Exceptions", e a RFC "throw expression".
```

```notes
3 = "Evite: uma falha pode sumir."
```

## limpeza.php

```php
<?php

declare(strict_types=1);

function exportar(bool $falhar): string
{
    echo "abre\n";
    try {
        if ($falhar) {
            throw new RuntimeException("disco cheio");
        }
        return "ok";
    } finally {
        echo "fecha\n";
    }
}

echo exportar(false), "\n";
try {
    echo exportar(true), "\n";
} catch (RuntimeException $e) {
    echo "falhou: ", $e->getMessage(), "\n";
}
```

```output
abre
fecha
ok
abre
fecha
falhou: disco cheio
```

```notes
13 = "Roda nos dois caminhos, antes de o resultado ser impresso."
```

## varios.php

```php
<?php

declare(strict_types=1);

function converter(string $texto): string
{
    if ($texto === "") {
        throw new InvalidArgumentException("vazio");
    }
    if (strlen($texto) > 3) {
        throw new LengthException("longo demais");
    }
    return strtoupper($texto);
}

foreach (["ok", "", "abcdef"] as $texto) {
    try {
        echo converter($texto), "\n";
    } catch (InvalidArgumentException | LengthException) {
        echo "ignorado\n";
    }
}
```

```output
OK
ignorado
ignorado
```

```notes
19 = "Dois tipos, uma reação, sem variável."
```

## incident-lock.log

{{quiz:c2-incident-1}}

# Suas próprias exceções

- As exceções de um módulo têm uma classe base comum.
- Um construtor nomeado dá a cada caso um nome claro e guarda os dados.

## ideia.md

```md
# Uma hierarquia pequena
- Estenda `RuntimeException` (ou `Exception`) e dê à classe o nome do problema.
- Uma classe base por módulo deixa o chamador capturar "tudo de pedidos" sem capturar o resto.
- Propriedades extras levam os dados, e ninguém precisa interpretar a mensagem.
- Um construtor nomeado como `PedidoNaoEncontrado::comId(42)` monta a mensagem num lugar só.
- Veja o manual, "Extending Exceptions".
```

```notes
3 = "Um nível de classe base costuma bastar."
```

## pedidos.php

```php
<?php

declare(strict_types=1);

abstract class ErroDePedido extends RuntimeException {}

final class PedidoNaoEncontrado extends ErroDePedido
{
    private function __construct(public readonly int $pedidoId, string $mensagem)
    {
        parent::__construct($mensagem);
    }

    public static function comId(int $id): self
    {
        return new self($id, "pedido $id nao encontrado");
    }
}

try {
    throw PedidoNaoEncontrado::comId(42);
} catch (ErroDePedido $e) {
    echo $e->getMessage(), "\n";
    if ($e instanceof PedidoNaoEncontrado) {
        echo "id: ", $e->pedidoId, "\n";
    }
}
```

```output
pedido 42 nao encontrado
id: 42
```

```notes
22 = "A base captura toda falha de pedido."
14 = "A única forma de criar uma."
```

## incident-rows.log

{{quiz:c3-incident-1}}

# Encadear e relançar

- Uma falha de baixo nível pode ser embrulhada numa de nível mais alto.
- O terceiro argumento do construtor guarda a original.

## ideia.md

```md
# Guardando a causa
- `new X($mensagem, $codigo, $previous)` guarda a exceção que a causou.
- `getPrevious()` a devolve, e o relatório de exceção não capturada imprime a cadeia toda, a causa primeiro.
- `throw $e;` relança o mesmo objeto, com o seu próprio rastro.
- `getTraceAsString()` mostra as chamadas que levaram à falha, e `getLine()` dá um número de linha. Veja o manual, "Exceptions".
```

```notes
2 = "O código é um inteiro; `0` quando não é usado."
```

## cadeia.php

```php
<?php

declare(strict_types=1);

function lerTaxa(string $bruto): float
{
    if (!is_numeric($bruto)) {
        throw new UnexpectedValueException("a taxa nao e um numero: $bruto");
    }
    return (float) $bruto;
}

function carregarTaxas(string $bruto): float
{
    try {
        return lerTaxa($bruto);
    } catch (UnexpectedValueException $e) {
        throw new RuntimeException("nao foi possivel carregar as taxas", 0, $e);
    }
}

try {
    carregarTaxas("abc");
} catch (RuntimeException $e) {
    echo $e->getMessage(), "\n";
    echo "porque: ", $e->getPrevious()?->getMessage(), "\n";
}
```

```output
nao foi possivel carregar as taxas
porque: a taxa nao e um numero: abc
```

```notes
18 = "A mensagem nova, com a exceção antiga dentro."
```

## relatorio.php

```php
<?php

declare(strict_types=1);

try {
    try {
        throw new LogicException("estado ruim");
    } catch (LogicException $e) {
        throw new RuntimeException("a tarefa falhou", 0, $e);
    }
} catch (RuntimeException $e) {
    for ($causa = $e; $causa !== null; $causa = $causa->getPrevious()) {
        echo get_class($causa), ": ", $causa->getMessage(), "\n";
    }
}
```

```output
RuntimeException: a tarefa falhou
LogicException: estado ruim
```

```notes
12 = "Percorre a cadeia de fora para dentro."
```

## incident-export.log

{{quiz:c4-incident-1}}

# Extra: custo e o que não capturar

- Uma exceção custa pouco até ser lançada.
- Um `Error` em geral indica um defeito a corrigir.

## ideia.md

```md
# Quando usar
- Um bloco `try` que não lança quase não custa nada.
- Toda exceção é um objeto que carrega um rastro de pilha, peso demais para encerrar laços comuns.
- Um `TypeError` ou um `ArgumentCountError` aponta um defeito. Corrija o código em vez de capturar.
- O único lugar que captura tudo é a borda do programa, para registrar a falha e parar direito.
```

```notes
3 = "Dado que falta com frequência fica melhor como `null`."
```

## esperado.php

```php
<?php

declare(strict_types=1);

/** @param array<string, int> $estoque */
function procurar(array $estoque): void
{
    $achado = $estoque["pera"] ?? null;
    echo $achado === null ? "sem pera" : "tem pera", "\n";
}

procurar(["maca" => 3]);
try {
    new ReflectionFunction("strlen")->invoke();
} catch (ArgumentCountError $e) {
    echo "defeito: ", get_class($e), "\n";
}
```

```output
sem pera
defeito: ArgumentCountError
```

```notes
8 = "Uma ausência esperada dispensa exceção."
16 = "Capturado só para mostrar a classe."
```
