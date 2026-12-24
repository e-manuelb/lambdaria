+++
title = "Tipos, comparação e controle de fluxo"
npc = "Mestre Anselm Rooke"
hello = [
  "Sente-se. O PHP compara um número com uma palavra sem reclamar e ainda dá uma resposta.",
  "Vamos aprender a perguntar o que um valor é, e a comparar do jeito que você quer.",
]
after = "Muito bem. Olhe o tipo, compare com `===`, deixe o `match` ser estrito e divida com intenção."

[techniques.php-triple-equals]
name = "`===`, a menos que a conversão seja o objetivo"
desc = "O `==` converte os valores antes de comparar; o `===` também exige o mesmo tipo. Use `===` e `!==` por padrão, e escreva a conversão você mesmo quando dois tipos precisarem se encontrar."

[techniques.php-match-over-switch]
name = "`match` no lugar de `switch`"
desc = "O `match` compara de forma estrita, devolve um valor, roda um só braço sem cair no próximo e lança `UnhandledMatchError` quando nada serve. O `switch` compara de forma solta e cai no próximo caso sem `break`."

[techniques.php-var-dump-real-type]
name = "`var_dump` para ver o tipo real"
desc = "Quando um valor surpreender, use `var_dump`: ele mostra o tipo, o tamanho de uma string e o valor. O `echo` esconde a diferença entre `\"5\"`, `5` e `5.0`."

[techniques.php-intdiv-for-whole-division]
name = "`intdiv` para divisão inteira"
desc = "O `/` devolve um float quando o resultado não é inteiro. `intdiv(a, b)` devolve o quociente inteiro, cortando em direção ao zero, e o `%` dá o resto."
+++

# Tipos escalares e como olhar valores

- O PHP tem `int`, `float`, `string`, `bool` e `null`.
- `var_dump` mostra o tipo e o valor.

## ideia.md

```md
# Tipos escalares e como olhar valores
- Os tipos escalares são `int`, `float`, `string` e `bool`. `null` quer dizer sem valor.
- Uma variável não tem tipo declarado: ela assume o tipo do que guarda.
- O `var_dump` imprime tipo e valor, e o tamanho de uma string.
- O `print_r` imprime para pessoas: `false` e `null` não imprimem nada.
- O `var_export` imprime PHP válido, então `false` sai como a palavra `false`.
- `get_debug_type` devolve o nome curto usado em declarações de tipo, como `int` ou `float`. O antigo `gettype` devolve nomes como `integer` e `double`.
- Numa condição, `false`, `""`, `"0"`, `0`, `0.0`, `[]` e `null` contam como falso. Os outros valores contam como verdadeiro.
- Veja o manual do PHP, "Types" e "Converting to boolean".
```

```notes
3 = "O valor decide o tipo."
4 = "Sua primeira ferramenta quando um valor surpreende."
8 = "Entre os valores comuns, só estes são falsos."
```

## despejo.php

```php
<?php

declare(strict_types=1);

var_dump(42, "42", 4.0, true, null);
print_r(false);
print_r(null);
echo "|\n";
var_export(false);
echo "\n";
var_export("lampiao");
echo "\n";
```

```output
int(42)
string(2) "42"
float(4)
bool(true)
NULL
|
false
'lampiao'
```

```notes
5 = "Uma chamada, uma linha por valor."
6 = "Não imprime nada."
9 = "Imprime a palavra `false`."
11 = "Uma string sai com aspas."
```

## nomes_tipos.php

```php
<?php

declare(strict_types=1);

foreach ([7, 7.5, "7", null, []] as $valor) {
    echo get_debug_type($valor), " / ", gettype($valor), "\n";
}
```

```output
int / integer
float / double
string / string
null / NULL
array / array
```

```notes
5 = "Cinco valores de tipos diferentes."
6 = "O nome novo à esquerda, o antigo à direita."
```

## incidente-flag.log

{{quiz:c1-incident-1}}

# Comparação

- `==` converte antes de comparar, `===` também confere o tipo.
- O PHP 8 compara um número com uma string não numérica como texto.

## ideia.md

```md
# Comparação
- `===` é verdadeiro quando o valor e o tipo são os mesmos. O `==` converte primeiro.
- Duas strings numéricas são comparadas como números: `"1e3" == "1000"` é verdadeiro. String numérica é um número escrito como texto, inclusive na forma com expoente.
- Desde o PHP 8, `0 == "a"` é falso: o número vira string e os dois textos são comparados.
- `null == false` é verdadeiro, `null === false` é falso.
- `<=>` devolve -1, 0 ou 1: esquerda menor, igual ou maior.
- `empty($x)` é verdadeiro para qualquer valor que conta como falso, ou para variável inexistente.
- `isset($x)` é verdadeiro quando a variável existe e não é `null`.
- `hash_equals` compara duas strings como textos, nunca como números. Use-a em segredos.
- Veja o manual do PHP, "Comparison Operators" e "PHP type comparison tables".
```

```notes
3 = "Texto numérico é número para o `==`."
4 = "A regra que mudou no PHP 8."
6 = "A base do `usort`."
```

## comparacao_solta.php

```php
<?php

declare(strict_types=1);

var_dump(1 == "1", 1 === "1");
var_dump("1e3" == "1000", "abc" == "ABC");
var_dump(0 == "a", null == false);
echo 3 <=> 7, " ", "b" <=> "b", " ", 9 <=> 2, "\n";
```

```output
bool(true)
bool(false)
bool(true)
bool(false)
bool(false)
bool(true)
-1 0 1
```

```notes
5 = "Mesmos dígitos, tipos diferentes."
6 = "Números disfarçados, depois dois textos que diferem na caixa."
7 = "A regra do PHP 8, depois o `null`."
8 = "Três resultados: -1, 0 e 1."
```

## vazio_definido.php

```php
<?php

declare(strict_types=1);

$zero = "0";
$nada = null;
var_dump(empty($zero), empty($nada), empty($ausente));
var_dump(isset($zero), isset($nada), isset($ausente));
```

```output
bool(true)
bool(true)
bool(true)
bool(true)
bool(false)
bool(false)
```

```notes
7 = "A string `\"0\"` conta como vazia."
8 = "`null` não está definido, mesmo com a variável existindo."
```

## incidente-token.log

{{quiz:c2-incident-1}}

# Números

- Um `int` que passa do limite vira `float`.
- `intdiv` divide inteiros, `%` dá o resto.

## ideia.md

```md
# Números
- O `int` tem 64 bits nos sistemas comuns, até `PHP_INT_MAX`.
- Uma conta que passa desse limite não dá a volta: o resultado vira um `float`, que guarda só cerca de 15 a 17 dígitos significativos.
- Um `float` é binário, por isso `0.1 + 0.2` não é exatamente `0.3`. Guarde dinheiro em centavos inteiros.
- Com dois inteiros, `/` só devolve um `int` quando a divisão é exata; senão, um `float`.
- `intdiv(7, 2)` é 3, cortado em direção ao zero.
- `%` é o resto de inteiros e mantém o sinal do lado esquerdo. `fmod` faz o mesmo para floats.
- `is_numeric` diz se um valor é um número ou um texto numérico.
- Veja o manual do PHP, "Integers" e "Floating point numbers".
```

```notes
3 = "Em silêncio: sem erro e sem warning."
5 = "O tipo do resultado depende dos valores."
8 = "Confira a entrada antes de fazer contas com ela."
```

## numeros_grandes.php

```php
<?php

declare(strict_types=1);

var_dump(PHP_INT_MAX);
var_dump(PHP_INT_MAX + 1);
var_dump(0.1 + 0.2 === 0.3);
var_dump(0.1 + 0.2);
```

```output
int(9223372036854775807)
float(9.223372036854776E+18)
bool(false)
float(0.30000000000000004)
```

```notes
5 = "O maior `int`."
6 = "Mais um: agora é um `float`."
7 = "Frações binárias, logo diferentes."
8 = "O `var_dump` mostra os dígitos a mais."
```

## divisao.php

```php
<?php

declare(strict_types=1);

var_dump(6 / 3, 7 / 2);
echo intdiv(7, 2), " ", intdiv(-7, 2), "\n";
echo 7 % 3, " ", -7 % 3, " ", fmod(7.5, 2), "\n";
var_dump(is_numeric("1.5e3"), is_numeric("12 macas"));
```

```output
int(2)
float(3.5)
3 -3
1 -1 1.5
bool(true)
bool(false)
```

```notes
5 = "Exata dá `int`, senão `float`."
6 = "Os dois cortam em direção ao zero."
7 = "O sinal segue o lado esquerdo."
8 = "A forma com expoente é numérica; palavras no fim, não."
```

## incidente-contador.log

{{quiz:c3-incident-1}}

# Controle de fluxo

- `match` é estrito e devolve um valor; `switch` compara de forma solta.
- `break 2` sai de dois laços de uma vez.

## ideia.md

```md
# Controle de fluxo
- `if`, `elseif` e `else` funcionam como de costume.
- `match ($x) { 1, 2 => ..., default => ... }` compara com `===`, devolve um valor e roda um só braço.
- Um `match` sem braço que sirva e sem `default` lança `UnhandledMatchError`.
- O `switch` compara com `==` e continua no caso seguinte até um `break`.
- `for`, `while` e `foreach` fazem laços. O `foreach` percorre os itens de um array.
- `break` sai do laço ou do `switch`, e `break 2` sai de dois níveis.
- `continue` pula para a próxima volta.
- Veja o manual do PHP, "match" e "switch".
```

```notes
3 = "Um braço só, sem precisar de `break`."
4 = "Um valor desconhecido é um erro, não um silêncio."
5 = "Lembre do `break`, ou o próximo caso também roda."
```

## escolha.php

```php
<?php

declare(strict_types=1);

foreach (["2", 2, 5] as $codigo) {
    try {
        echo match ($codigo) {
            2 => "dois",
            "2" => "texto dois",
        }, "\n";
    } catch (\UnhandledMatchError $erro) {
        echo $erro->getMessage(), "\n";
    }
}
```

```output
texto dois
dois
Unhandled match case 5
```

```notes
7 = "`match` é uma expressão: o `echo` imprime o resultado."
8 = "O tipo também precisa bater."
11 = "Nada serve para `5`, então ele lança."
```

## lacos.php

```php
<?php

declare(strict_types=1);

for ($linha = 1; $linha <= 3; $linha++) {
    foreach ([1, 2, 3] as $coluna) {
        if ($linha * $coluna === 4) {
            echo "achei ", $linha, " ", $coluna, "\n";
            break 2;
        }
    }
}
$resta = 3;
while ($resta > 0) {
    switch ($resta) {
        case 3:
            echo "tres\n";
        case 2:
            echo "dois ou depois do tres\n";
            break;
        default:
            echo "um\n";
    }
    $resta--;
}
```

```output
achei 2 2
tres
dois ou depois do tres
dois ou depois do tres
um
```

```notes
9 = "Sai do `foreach` e do `for`."
17 = "Sem `break`: cai no caso 2."
20 = "Este `break` sai só do `switch`."
```

## armadilha_switch.php

{{quiz:c4-trap-1}}

# Extra: por que o PHP compara de forma solta

- A comparação solta servia à entrada de formulários, que chega como texto.
- O PHP 8 acabou com as piores surpresas.

## ideia.md

```md
# Por que o PHP compara de forma solta
- Os dados de uma requisição web chegam como texto. O PHP antigo convertia por você, então `"5" == 5` era cômodo.
- O preço era a surpresa. Antes do PHP 8, `0 == "ola"` era verdadeiro, porque o texto virava o número 0.
- A RFC "Saner string to number comparisons" mudou isso no PHP 8.0: um número e uma string não numérica agora são comparados como texto.
- Strings numéricas continuam comparadas como números, então `"10" == "1e1"` segue verdadeiro.
- O `===` nunca converte, por isso é o padrão seguro.
- Veja o manual do PHP, "Type Juggling".
```

```notes
3 = "Código antigo que contava com isso pode se comportar de outro modo."
5 = "Só o caso misto mudou."
```

## historia.php

```php
<?php

declare(strict_types=1);

var_dump(0 == "ola", "10" == "1e1");
var_dump(100 == "1e2", "" == 0, null == 0);
```

```output
bool(false)
bool(true)
bool(true)
bool(false)
bool(true)
```

```notes
5 = "Agora falso; o segundo segue verdadeiro."
6 = "String vazia não é numérica; `null` ainda é igual a 0."
```
