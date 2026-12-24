+++
title = "Desenho de erros nas fronteiras"
npc = "Mestra Selma Duarte"
hello = [
  "Um erro atravessa o seu sistema. Em cada porta ele deve trocar de roupa.",
  "Fale pouco com estranhos, e tudo com o seu log.",
]
after = "Bom desenho. Cada camada agora ouve só o que consegue usar."

[techniques.php-domain-exception-at-boundary]
name = "Exceções de domínio na fronteira"
desc = "Um repositório transforma a falha do driver numa que a aplicação nomeia, e guarda a causa."

[techniques.php-no-internal-messages]
name = "Nunca vazar mensagens internas"
desc = "O cliente recebe uma frase segura e um código de status; os detalhes ficam dentro."

[techniques.php-log-once-with-context]
name = "Registrar com contexto, uma vez"
desc = "Uma entrada só, no lugar que trata a falha, com os ids para achá-la."
+++

# Falhas de domínio e técnicas

- Uma falha de domínio é uma regra do negócio; uma técnica vem das máquinas.
- Uma fronteira traduz a técnica para um nome que a aplicação conhece.

## ideia.md

```md
# Traduza na borda da camada
- Uma falha de domínio ("saldo insuficiente") pertence às suas regras. Uma falha técnica ("conexão perdida") pertence às ferramentas.
- Um repositório é uma fronteira: quem o chama não precisa saber qual banco ou driver ele usa.
- Capture ali a `PDOException` do driver e lance a sua `PedidoNaoSalvo`.
- Passe a original como `$previous`, para nada se perder.
- Veja o manual, "Extending Exceptions".
```

```notes
3 = "Quem chama quebraria quando o armazenamento mudasse."
```

## repositorio.php

```php
<?php

declare(strict_types=1);

final class PedidoNaoSalvo extends RuntimeException {}

final class RepositorioDePedidos
{
    public function salvar(int $id): void
    {
        try {
            $this->inserir($id);
        } catch (PDOException $e) {
            throw new PedidoNaoSalvo("o pedido $id nao foi salvo", 0, $e);
        }
    }

    private function inserir(int $id): void
    {
        throw new PDOException("o servidor desconectou");
    }
}

try {
    new RepositorioDePedidos()->salvar(42);
} catch (PedidoNaoSalvo $e) {
    echo $e->getMessage(), "\n";
    echo "causa: ", $e->getPrevious()?->getMessage(), "\n";
}
```

```output
o pedido 42 nao foi salvo
causa: o servidor desconectou
```

```notes
14 = "A falha do driver para aqui."
28 = "O log ainda consegue ler a causa."
```

## incident-storage.log

{{quiz:c1-incident-1}}

# Exceções ou objetos de resultado

- Um desfecho esperado pode ser um valor.
- `#[\NoDiscard]` avisa quando o valor é ignorado.

## ideia.md

```md
# Duas formas de dizer não
- Lance quando quem chamou não pode seguir: a falha pula até quem a trata.
- Devolva um resultado quando a recusa é uma resposta normal que o chamador precisa olhar.
- Uma classe de resultado com `ok()` e `falha()` deixa os dois casos visíveis.
- `#[\NoDiscard]` (8.5) avisa quando o valor devolvido é jogado fora.
- Um resultado que ninguém confere é silencioso, e por isso o atributo ajuda.
```

```notes
4 = "Construtores nomeados, como nas exceções."
```

## resultado.php

```php
<?php

declare(strict_types=1);

final class Resultado
{
    private function __construct(public readonly bool $sucesso, public readonly string $texto) {}

    public static function ok(string $texto): self
    {
        return new self(true, $texto);
    }

    public static function falha(string $motivo): self
    {
        return new self(false, $motivo);
    }
}

function sacar(int $saldo, int $valor): Resultado
{
    if ($valor > $saldo) {
        return Resultado::falha("saldo insuficiente");
    }
    return Resultado::ok("novo saldo " . ($saldo - $valor));
}

foreach ([30, 90] as $valor) {
    $resultado = sacar(50, $valor);
    echo $resultado->sucesso ? "sim: " : "nao: ", $resultado->texto, "\n";
}
```

```output
sim: novo saldo 20
nao: saldo insuficiente
```

```notes
23 = "Uma recusa é um retorno comum."
```

## ignorado.php

```php
<?php

declare(strict_types=1);

#[\NoDiscard]
function cobrar(int $centavos): bool
{
    return $centavos < 1000;
}

function enviar(callable $acao): void
{
    $acao(5000);
}

enviar(cobrar(...));
echo "fim\n";
```

```output
fim
Warning: The return value of function cobrar() should either be used or intentionally ignored by casting it as (void) in ignorado.php on line 13
```

```notes
13 = "A resposta é jogada fora, e o PHP avisa."
```

# A borda HTTP

- Um só lugar mapeia exceções para códigos de status.
- O cliente recebe uma mensagem segura; os detalhes vão para o log.

## ideia.md

```md
# O que o cliente pode ouvir
- Na borda, um manipulador transforma cada exceção num código de status e numa mensagem.
- Falhas de domínio conhecidas ganham o próprio código, como 404 ou 422.
- Todo o resto é um 500 com uma frase fixa.
- O `getMessage()` de uma exceção desconhecida pode citar tabelas, servidores ou caminhos: não o envie.
- Escreva os detalhes no log, com um id que o cliente possa citar.
```

```notes
4 = "Uma frase fixa não conta nada de dentro."
```

## borda.php

```php
<?php

declare(strict_types=1);

final class PedidoNaoEncontrado extends RuntimeException {}
final class SemEstoque extends RuntimeException {}

function responder(Throwable $e): string
{
    return match (true) {
        $e instanceof PedidoNaoEncontrado => "404 pedido nao encontrado",
        $e instanceof SemEstoque => "422 sem estoque",
        default => "500 algo deu errado",
    };
}

$falhas = [
    new PedidoNaoEncontrado("pedido 7"),
    new SemEstoque("sku 9"),
    new PDOException("a relacao \"pedidos_v2\" nao existe"),
];
foreach ($falhas as $falha) {
    echo responder($falha), "\n";
}
```

```output
404 pedido nao encontrado
422 sem estoque
500 algo deu errado
```

```notes
13 = "Tudo o que é desconhecido recebe a mesma frase."
```

## mostrar.php

{{quiz:c3-trap-1}}

# Registrar com contexto

- O PSR-3 dá uma interface única aos loggers.
- O contexto leva os ids e a exceção; registre onde a falha é tratada.

## ideia.md

```md
# Uma entrada útil
- O PSR-3 define `LoggerInterface`, com métodos como `error($mensagem, $contexto)`.
- A mensagem fica fixa; os valores vão no array de contexto, como `['pedido' => 42]`.
- Por convenção, a chave `exception` leva o objeto, com rastro e causa.
- Registre onde a falha é tratada. Uma camada que só relança não deve registrar também.
- A interface vem de `psr/log`; veja o PSR-3, "Logger Interface".
```

```notes
3 = "Uma mensagem fixa pode ser buscada e contada."
```

## registro.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Psr\Log\AbstractLogger;

final class LoggerEmMemoria extends AbstractLogger
{
    /** @var list<string> */
    public array $linhas = [];

    public function log($level, string|Stringable $message, array $context = []): void
    {
        $this->linhas[] = "$level: $message pedido={$context['pedido']}";
    }
}

$logger = new LoggerEmMemoria();
try {
    throw new RuntimeException("o provedor nao respondeu");
} catch (RuntimeException $e) {
    $logger->error("o pagamento falhou", ["pedido" => 42, "exception" => $e]);
}
echo $logger->linhas[0], "\n";
echo count($logger->linhas), " entrada\n";
```

```output
error: o pagamento falhou pedido=42
1 entrada
```

```notes
24 = "Registrado uma vez, por quem trata a falha."
```

## incident-triple.log

{{quiz:c4-incident-1}}

# Extra: repetir exige idempotência

- Repita só o que é seguro repetir.
- Um tempo esgotado não diz se o trabalho foi feito.

## ideia.md

```md
# Antes de tentar de novo
- Uma nova tentativa ajuda numa falha passageira, como uma conexão perdida.
- Depois de um tempo esgotado, o outro lado pode ter feito o trabalho e só a resposta se perdeu.
- Repita uma cobrança só se ela levar uma chave que o outro lado reconheça.
- Limite as tentativas, e não repita uma recusa como dado inválido.
- O mestre `fin-idempotency`, do núcleo, vai mais fundo nessas chaves.
```

```notes
4 = "A mesma chave quer dizer a mesma operação."
```

## repeticao.php

```php
<?php

declare(strict_types=1);

final class Provedor
{
    /** @var array<string, bool> */
    private array $feitas = [];
    private int $chamadas = 0;
    public int $cobrado = 0;

    public function cobrar(string $chave, int $centavos): void
    {
        $this->chamadas++;
        if (!isset($this->feitas[$chave])) {
            $this->feitas[$chave] = true;
            $this->cobrado += $centavos;
        }
        if ($this->chamadas === 1) {
            throw new RuntimeException("sem resposta");
        }
    }
}

$provedor = new Provedor();
for ($vez = 1; $vez <= 3; $vez++) {
    try {
        $provedor->cobrar("pedido-42", 500);
        break;
    } catch (RuntimeException $e) {
        echo "tentativa $vez: ", $e->getMessage(), "\n";
    }
}
echo "cobrado: ", $provedor->cobrado, "\n";
```

```output
tentativa 1: sem resposta
cobrado: 500
```

```notes
15 = "A segunda chamada acha a chave e não cobra nada."
```

## incident-charge.log

{{quiz:c5-incident-1}}
