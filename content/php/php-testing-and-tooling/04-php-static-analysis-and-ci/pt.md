+++
title = "Análise estática e CI"
npc = "Inspetor Bento Verga"
hello = [
  "Leio a planta antes de alguém assentar um tijolo. Sai mais barato.",
  "E não negocio com uma rachadura só porque ela já estava ali ontem.",
]
after = "Agora a máquina lê o seu código antes dos usuários e para a linha quando precisa."

[techniques.php-analyse-strict-without-baseline-growth]
name = "Nível alto e baseline que só diminui"
desc = "Código novo atende um nível rigoroso, e a lista de achados antigos nunca cresce."

[techniques.php-narrow-with-checks]
name = "Restringir com verificações reais"
desc = "Um teste no código informa o tipo ao analisador e protege o programa também."

[techniques.php-deprecations-fail-the-build]
name = "Depreciações quebram o build"
desc = "Um aviso sobre a próxima versão para o pipeline enquanto a correção ainda é barata."
+++

# Ler sem executar

- Um analisador estático acha erros sem executar o programa.
- O nível diz quão rigoroso ele é.

## ideia.md

```md
# A planta
- O PHPStan lê o código e seus tipos e aponta o que não pode estar certo. Ele não executa nada.
- Os níveis vão de 0 a 10, cada um somando verificações; `max` indica o mais alto.
- Um achado informa o arquivo, a linha e o problema de tipo.
- Um relatório limpo fala de tipos, não de tudo o que o programa vai encontrar.
- Veja a documentação do PHPStan, "Rule Levels" e "Command Line Usage".
```

## nivel_cinco.php

```php
<?php

declare(strict_types=1);

final class Ingresso
{
    public function __construct(public readonly string $titular) {}
}

function buscarIngresso(int $id): ?Ingresso
{
    return $id === 1 ? new Ingresso('Iara') : null;
}

echo buscarIngresso(2)->titular;
```

```output
 [OK] No errors                                                                 
```

```notes
15 = "O nível 5 não se importa com o resultado poder ser `null`."
```

## nivel_oito.php

```php
<?php

declare(strict_types=1);

final class Ingresso
{
    public function __construct(public readonly string $titular) {}
}

function buscarIngresso(int $id): ?Ingresso
{
    return $id === 1 ? new Ingresso('Iara') : null;
}

echo buscarIngresso(2)->titular;
```

```output
 ------ --------------------------------------------------- 
  Line   nivel_oito.php                                     
 ------ --------------------------------------------------- 
  15     Cannot access property $titular on Ingresso|null.  
         🪪  property.nonObject                             
 ------ --------------------------------------------------- 


 [ERROR] Found 1 error                                                          
```

```notes
15 = "A mesma linha, agora apontada."
```

## incidente-nulo.log

{{quiz:c1-incident-1}}

# Explicando ao analisador

- Verificações no código restringem um tipo.
- Um comentário pode afirmar o que o código nunca prova.

## ideia.md

```md
# Prova, não promessa
- Depois de `if ($x === null) { return; }` ou de um teste `instanceof`, o analisador sabe o tipo que sobra.
- `@phpstan-assert` numa função verificadora informa o que vale depois que ela retorna.
- `assert(...)` também restringe, mas a configuração pode desligá-lo na execução.
- Um `@var` no meio do código é aceito quase só na confiança: deixe como último recurso.
- Veja a documentação do PHPStan, "Narrowing Types".
```

## exigir_inteiro.php

```php
<?php

declare(strict_types=1);

/** @phpstan-assert int $valor */
function exigirInteiro(mixed $valor): void
{
    if (!is_int($valor)) {
        throw new InvalidArgumentException('nao e um inteiro');
    }
}

/** @param array<string, mixed> $linha */
function lugares(array $linha): int
{
    exigirInteiro($linha['lugares']);
    return $linha['lugares'] + 1;
}

echo lugares(['lugares' => 4]), "\n";
```

```output
5
```

```notes
16 = "Depois desta chamada, o valor é um `int` também para o analisador."
```

## relatorio_dono.php

{{quiz:c2-trap-1}}

# Achados antigos e avisos novos

- Um baseline deixa um projeto antigo começar a analisar hoje.
- Uma depreciação é o aviso dado antes de uma remoção.

## ideia.md

```md
# A lista de rachaduras
- Um baseline é um arquivo que registra os achados de hoje, para só os novos falharem.
- Ele é uma dívida: só deve diminuir. Código novo não ganha entrada.
- Uma depreciação avisa que algo vai mudar ou sair. Relate todos os erros (`E_ALL`) no CI.
- O PHPUnit pode ser configurado para falhar em depreciações, e não só listá-las.
- O seu código pode disparar uma mensagem com `trigger_error`, no nível que escolher: `E_USER_NOTICE`, `E_USER_WARNING` ou `E_USER_DEPRECATED`.
- Veja a documentação do PHPStan, "The Baseline".
```

## ajudante_antigo.php

```php
<?php

declare(strict_types=1);

#[\Deprecated(message: 'use formatarPreco', since: '2.0')]
function dinheiro(int $centavos): string
{
    return number_format($centavos / 100, 2);
}

echo dinheiro(1250), "\n";
```

```output
12.50
Deprecated: Function dinheiro() is deprecated since 2.0, use formatarPreco in ajudante_antigo.php on line 11
```

```notes
11 = "A chamada ainda funciona; a mensagem é o aviso."
```

## incidente-baseline.log

{{quiz:c3-incident-1}}

# O pipeline

- O CI roda as mesmas verificações em toda mudança.
- Um passo que falha precisa barrar o merge.

## ideia.md

```md
# A linha de inspeção
- As verificações baratas vêm primeiro: `composer validate`, `composer audit`, `php -l`, depois PHPStan e PHPUnit.
- Um passo falha quando o comando termina com um código diferente de zero.
- O PER Coding Style descreve a formatação do código PHP; um formatador a aplica, e o CI só confere.
- No Rust do Lambdaria, `cargo clippy --all-targets -- -D warnings` em `.github/workflows/ci.yml` faz esse papel.
- Veja o PER Coding Style.
```

## verificacoes.yml

```yaml
steps:
  - run: composer validate --no-check-publish
  - run: composer install
  - run: composer audit
  - run: find src tests -name '*.php' -print0 | xargs -0 -n1 php -l
  - run: vendor/bin/phpstan analyse --level 8 src tests
  - run: vendor/bin/phpunit --fail-on-deprecation tests
```

```notes
5 = "O `xargs` termina com erro se algum arquivo tiver erro de sintaxe."
```

## incidente-deploy.log

{{quiz:c4-incident-1}}

# Extra: outras ferramentas

- Analisadores não são os únicos programas que leem PHP.
- Alguns o reescrevem.

## ideia.md

```md
# Mais inspetores
- O Psalm é outro analisador estático, com níveis e anotações próprios.
- O Rector reescreve código por regras, o que ajuda a levar um projeto grande a uma versão nova do PHP.
- Uma reescrita é uma mudança como qualquer outra: revise e teste.
```

## atualizar.sh

```bash
# mostra o que o Rector mudaria e depois aplica
vendor/bin/rector process --dry-run
vendor/bin/rector process
```

```notes
2 = "A execução simulada imprime o diff e não toca nos arquivos."
```
