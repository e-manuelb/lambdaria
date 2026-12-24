+++
title = "Warnings, notices e manipuladores de erro"
npc = "Mestre Otto Brask"
hello = [
  "Um warning não para o script. É exatamente aí que mora o perigo.",
  "Leia o que o PHP diz, e decida quem mais pode ler.",
]
after = "Ótimo. Agora nada falha calado no seu turno."

[techniques.php-warnings-as-exceptions]
name = "Transformar warnings em exceções"
desc = "Um manipulador de erros lança `ErrorException`, e um warning não passa batido."

[techniques.php-no-silence-operator]
name = "Nada de `@` em código de produção"
desc = "Confira o resultado e trate a falha em vez de esconder a mensagem."

[techniques.php-display-errors-off]
name = "`display_errors` desligado em produção"
desc = "Os detalhes vão para o log, nunca para quem usa o site."

[techniques.php-global-exception-handler]
name = "Um manipulador global de exceções como última rede"
desc = "O que ninguém capturou é registrado num lugar só e respondido com educação."
+++

# A camada antiga

- Warnings, notices e deprecations avisam e depois continuam.
- O valor que volta pode ser `null` ou `false`.

## ideia.md

```md
# Mensagens que não param
- Além das exceções, o PHP tem uma camada antiga de mensagens com níveis como `E_WARNING` e `E_NOTICE`.
- Um warning, notice ou deprecation é impresso e a linha seguinte roda.
- Ler uma chave que não existe num array gera um warning e devolve `null`.
- Um `Fatal error` é o outro tipo: ele encerra o script.
- O executor destes exemplos manda as mensagens para o fluxo de erro e as lista depois da saída normal. Veja o manual, "Errors".
```

```notes
4 = "O resultado continua sendo usado como se nada fosse."
```

## faltando.php

```php
<?php

declare(strict_types=1);

/** @param array<string, int> $precos */
function somar(array $precos): int
{
    return $precos["pera"] + 2;
}

echo "antes\n";
echo "total: ", somar(["maca" => 3]), "\n";
```

```output
antes
total: 2
Warning: Undefined array key "pera" in faltando.php on line 8
```

```notes
8 = "Um warning, depois `null + 2`."
```

## lista.php

```php
<?php

declare(strict_types=1);

function rotulo(mixed $valor): string
{
    return "etiquetas: " . $valor;
}

echo rotulo(["novo", "oferta"]), "\n";
echo "fim\n";
```

```output
etiquetas: Array
fim
Warning: Array to string conversion in lista.php on line 7
```

```notes
7 = "Um array usado como texto avisa e vira a palavra `Array`."
```

## incident-invoice.log

{{quiz:c1-incident-1}}

# Configurações

- `error_reporting` escolhe os níveis; `display_errors` e `log_errors` escolhem o destino.
- Produção não mostra nada e registra tudo.

## ideia.md

```md
# Para onde vai a mensagem
- `error_reporting` é o conjunto de níveis que o PHP relata. `E_ALL` é o valor usual, em qualquer ambiente.
- `display_errors` escreve as mensagens na saída. Ligado no desenvolvimento, desligado em produção.
- `log_errors` as grava no log indicado por `error_log`. Ligado em produção.
- Uma configuração pode mudar só numa execução com `php -d nome=valor`.
- `error_get_last()` devolve a última mensagem mesmo quando ela não é mostrada. Veja o manual, "Error Handling and Logging".
```

```notes
3 = "Em produção: `display_errors=Off` e `log_errors=On`."
```

## calado.php

```php
<?php

declare(strict_types=1);

/** @param list<string> $carrinho */
function primeiro(array $carrinho): mixed
{
    return $carrinho[0];
}

echo "primeiro: ", var_export(primeiro([]), true), "\n";
echo "display_errors=", ini_get("display_errors"), "\n";
echo error_get_last()["message"] ?? "nada", "\n";
```

```output
primeiro: NULL
display_errors=0
Undefined array key 0
```

```notes
8 = "Continua sendo um warning, só não é mostrado."
```

## mudo.php

```php
<?php

declare(strict_types=1);

/** @param list<string> $carrinho */
function primeiro(array $carrinho): mixed
{
    return $carrinho[0];
}

echo "relatados: ", error_reporting(), "\n";
echo "primeiro: ", var_export(primeiro([]), true), "\n";
echo "seguiu\n";
```

```output
relatados: 0
primeiro: NULL
seguiu
```

```notes
8 = "`0` não relata nada, e o warning não é impresso."
```

## incident-page.log

{{quiz:c2-incident-1}}

# Manipuladores

- `set_error_handler` recebe os warnings; ele pode transformá-los em exceções.
- `set_exception_handler` recebe o que ninguém capturou.

## ideia.md

```md
# Dois ganchos
- `set_error_handler` é chamado para warnings, notices e deprecations com nível, mensagem, arquivo e linha.
- Lançar `ErrorException` ali faz um warning se comportar como qualquer exceção.
- `set_exception_handler` roda quando uma exceção chega ao topo; depois dele o script termina.
- É uma última rede para registrar e responder, não um jeito de continuar.
- Veja o manual, "set_error_handler" e "ErrorException".
```

```notes
3 = "`getSeverity()` guarda o nível."
```

## manipulador.php

```php
<?php

declare(strict_types=1);

set_error_handler(function (int $nivel, string $mensagem, string $arquivo, int $linha): never {
    throw new ErrorException($mensagem, 0, $nivel, $arquivo, $linha);
});

/** @param array<string, int> $precos */
function mostrar(array $precos): void
{
    echo $precos["pera"], "\n";
}

try {
    mostrar([]);
} catch (ErrorException $e) {
    echo "capturado: ", $e->getMessage(), "\n";
    var_dump($e->getSeverity() === E_WARNING);
}
```

```output
capturado: Undefined array key "pera"
bool(true)
```

```notes
6 = "A mensagem vira uma exceção."
```

## ultima_rede.php

```php
<?php

declare(strict_types=1);

set_exception_handler(function (Throwable $e): void {
    echo "ultima rede: ", $e->getMessage(), "\n";
});

echo "inicio\n";
throw new RuntimeException("estouro");
```

```output
inicio
ultima rede: estouro
```

```notes
5 = "Recebe qualquer `Throwable`, então `Error` também."
```

# Silêncio e erros fatais

- `@` esconde a mensagem, não a falha.
- Um erro fatal não pode ser capturado, mas o código de encerramento ainda roda.

## ideia.md

```md
# O que esconde e o que encerra
- `@` na frente de uma expressão suprime os diagnósticos dela. A chamada falha do mesmo jeito, muitas vezes devolvendo `false`.
- Sem a mensagem, ninguém fica sabendo por que falhou. Veja o manual, "Error Control Operators".
- Um erro fatal, como faltar memória, não é um `Throwable`: nenhum `catch` o vê.
- Desde o PHP 8.5, o relatório dele traz o rastro de pilha.
- Uma função registrada com `register_shutdown_function` ainda roda e pode ler `error_get_last()`.
```

```notes
5 = "Descrito na RFC \"Error Backtraces v2\"."
```

## silencio.php

```php
<?php

declare(strict_types=1);

$texto = @file_get_contents(__DIR__ . "/ausente.conf");

var_dump($texto);
echo "segue rodando\n";
```

```output
bool(false)
segue rodando
```

```notes
5 = "Nenhum warning, e `$texto` não é uma string."
```

## ultimas_palavras.php

```php
<?php

declare(strict_types=1);

register_shutdown_function(function (): void {
    $erro = error_get_last();
    if ($erro !== null && $erro["type"] === E_ERROR) {
        echo "ultimas palavras: fatal na linha ", $erro["line"], "\n";
    }
});

function montar(int $tamanho): string
{
    return str_repeat("x", $tamanho);
}

echo "inicio\n";
echo strlen(montar(200_000_000)), "\n";
echo "nunca\n";
```

```output
inicio
ultimas palavras: fatal na linha 14
Fatal error: Allowed memory size of 134217728 bytes exhausted (tried to allocate 200003584 bytes) in ultimas_palavras.php on line 14
Stack trace:
#0 ultimas_palavras.php(14): str_repeat('x', 200000000)
#1 {main}
```

```notes
18 = "Pede mais do que o `memory_limit` permite."
```

## carregar.php

{{quiz:c4-trap-1}}

## incident-worker.log

{{quiz:c4-incident-1}}

# Extra: deprecations como plano

- Uma deprecation é um aviso sobre a próxima versão principal.
- Leia agora, enquanto o código ainda roda.

## ideia.md

```md
# Uma lista de tarefas feita pelo motor
- Uma deprecation diz que algo vai mudar ou ser removido. O que é obsoleto na 8.5 pode ser erro na 9.
- `#[\Deprecated]` (8.4) dá às suas funções a mesma mensagem.
- Registre as deprecations e resolva poucas de cada vez, antes da atualização.
- Silenciar o nível só adia o trabalho.
```

```notes
4 = "Um manipulador pode contá-las por arquivo."
```

## antigo.php

```php
<?php

declare(strict_types=1);

/** @param list<int> $valores */
#[\Deprecated(message: "use total()", since: "2.0")]
function somar(array $valores): int
{
    return array_sum($valores);
}

echo somar([1, 2]), "\n";
echo "fim\n";
```

```output
3
fim
Deprecated: Function somar() is deprecated since 2.0, use total() in antigo.php on line 12
```

```notes
6 = "Marca a função; quem chama é avisado."
```
