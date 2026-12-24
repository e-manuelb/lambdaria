+++
title = "Genéricos com PHPStan"
npc = "Mestre Percival Quill"
hello = [
  "O PHP confia em qualquer array. Eu não.",
  "Escreva o que há dentro, e deixe um analisador cobrar a promessa.",
]
after = "Muito bem. Seus docblocks agora são verdade, porque alguém os confere."

[techniques.php-analyse-docblock-types]
name = "Conferir os docblocks com o analisador"
desc = "O PHP ignora docblocks. Rode o PHPStan no CI para que os tipos escritos neles sejam cobrados."

[techniques.php-template-for-collections]
name = "`@template` em coleções"
desc = "Declare um parâmetro de tipo e use-o nas assinaturas, para o analisador acompanhar o que entra e o que sai."

[techniques.php-array-shape-at-boundary]
name = "Array shape só na fronteira"
desc = "Descreva o formato de dados que chegam de fora e converta logo para uma classe."
+++

# Não há genéricos em execução

- De um array, o PHP só cobra que seja `array`; o conteúdo fica livre.
- Quem cobra o conteúdo é uma ferramenta, antes de rodar.

## ideia.md

```md
# O que o PHP cobra
- `function f(array $x)` aceita qualquer array: de ints, de strings, misturado ou com `null`.
- Um tipo nativo como `int $n` é conferido em execução e lança `TypeError`.
- Docblocks como `/** @param list<int> $ids */` são só comentários para o PHP.
- O PHPStan os lê. A partir do nível 6, exige o tipo do conteúdo de todo array.
- Veja a documentação do PHPStan, "Rule Levels" e "PHPDoc Types".
```

```notes
3 = "O PHP não os lê."
4 = "O analisador, sim."
```

## qualquer.php

```php
<?php

declare(strict_types=1);

/** @param array<mixed> $itens */
function tipos(array $itens): string
{
    return implode(" ", array_map(gettype(...), $itens));
}

echo tipos([1, "1", null, 1.5]), "\n";
```

```output
integer string NULL double
```

```notes
8 = "Um mesmo array, quatro tipos."
```

## cru.php

```php
<?php

declare(strict_types=1);

function soma(array $precos): int
{
    $t = 0;
    foreach ($precos as $p) {
        $t += $p;
    }

    return $t;
}
```

```output
 ------ ----------------------------------------------------------------------- 
  Line   cru.php                                                                
 ------ ----------------------------------------------------------------------- 
  5      Function soma() has parameter $precos with no value type specified in  
         iterable type array.                                                   
         🪪  missingType.iterableValue                                          
         💡  See:                                                               
         https://phpstan.org/blog/solving-phpstan-no-value-type-specified-in-i  
         terable-type                                                           
 ------ ----------------------------------------------------------------------- 


 [ERROR] Found 1 error                                                          
```

```notes
5 = "Falta dizer o que há dentro."
```

## incident-checkout.log

{{quiz:c1-incident-1}}

# Tipos em docblocks

- `list<T>`, `array<K, V>` e array shapes descrevem o conteúdo.
- `@template` dá um nome ao tipo que varia.

## ideia.md

```md
# Listas, mapas, formatos e moldes
- `list<int>` é um array com chaves 0, 1, 2; `array<string, int>` é um mapa; `array{id: int, total: float}` fixa as chaves.
- `@template T` declara um parâmetro de tipo; `@param list<T>` e `@return T|null` o usam.
- O PHPStan descobre `T` em cada chamada, a partir dos argumentos. Com argumentos diferentes, `T` vira a união deles.
- `mixed` aceita tudo, mas esquece o tipo de volta.
- Veja a documentação do PHPStan, "Generics".
```

```notes
2 = "O tipo entra e sai."
```

## lista_errada.php

```php
<?php

declare(strict_types=1);

/** @param list<int> $idades */
function maior(array $idades): int
{
    return $idades === [] ? 0 : max($idades);
}

echo maior([30, "41"]), "\n";
```

```output
 ------ --------------------------------------------------------------------- 
  Line   lista_errada.php                                                     
 ------ --------------------------------------------------------------------- 
  11     Parameter #1 $idades of function maior expects list<int>, array{30,  
         '41'} given.                                                         
         🪪  argument.type                                                    
 ------ --------------------------------------------------------------------- 


 [ERROR] Found 1 error                                                          
```

```notes
11 = "A segunda posição é texto."
```

## molde.php

```php
<?php

declare(strict_types=1);

/**
 * @template T
 * @param list<T> $itens
 * @return T|null
 */
function primeiro(array $itens): mixed
{
    return $itens[0] ?? null;
}

echo primeiro(["ola", "x"]), " ", primeiro([42]), "\n";
```

```output
ola 42
```

```notes
6 = "O nome do tipo que varia."
```

## pedidos.php

{{quiz:c2-trap-1}}

# Uma coleção tipada

- Uma classe genérica junta o array e as regras.
- O analisador confere cada `add`.

## ideia.md

```md
# Uma classe com `@template`
- `@template T` na classe vale para todos os métodos; `@var list<T>` marca a propriedade.
- `@implements IteratorAggregate<int, T>` e `@return Iterator<int, T>` dizem chave e valor do `foreach`.
- Quem usa escreve `/** @var Sacola<string> $s */` ou deixa o construtor definir `T`.
- Dados de fora, como JSON, podem mudar sem o analisador ver: confira as chaves onde eles entram e crie uma classe.
- Veja a documentação do PHPStan, "Generics".
```

```notes
2 = "Dois parâmetros: chave e valor."
```

## sacola.php

```php
<?php

declare(strict_types=1);

/**
 * @template T
 * @implements IteratorAggregate<int, T>
 */
final class Sacola implements IteratorAggregate
{
    /** @var list<T> */
    private array $itens = [];

    /** @param T $item */
    public function add(mixed $item): void
    {
        $this->itens[] = $item;
    }

    /** @return Iterator<int, T> */
    public function getIterator(): Iterator
    {
        return new ArrayIterator($this->itens);
    }
}

/** @var Sacola<string> $frutas */
$frutas = new Sacola();
$frutas->add("caju");
$frutas->add("figo");
foreach ($frutas as $f) {
    echo strtoupper($f), " ";
}
echo "\n";
```

```output
CAJU FIGO 
```

```notes
20 = "O `foreach` devolve um `T`."
```

## sacola_errada.php

```php
<?php

declare(strict_types=1);

/** @template T */
final class Sacola
{
    /** @var list<T> */
    public array $itens = [];

    /** @param T $item */
    public function add(mixed $item): void
    {
        $this->itens[] = $item;
    }
}

/** @var Sacola<string> $s */
$s = new Sacola();
$s->add(7);
```

```output
 ------ -------------------------------------------------------------------- 
  Line   sacola_errada.php                                                   
 ------ -------------------------------------------------------------------- 
  20     Parameter #1 $item of method Sacola<string>::add() expects string,  
         int given.                                                          
         🪪  argument.type                                                   
 ------ -------------------------------------------------------------------- 


 [ERROR] Found 1 error                                                          
```

```notes
20 = "Um `int` numa sacola de textos."
```

## incident-profile.log

{{quiz:c3-incident-1}}

# Variância e `class-string`

- Uma caixa de `Gato` não é, sozinha, uma caixa de `Animal`.
- `class-string<T>` liga o nome da classe ao objeto criado.

## ideia.md

```md
# Quem vale no lugar de quem
- Por padrão `T` é invariante: `Caixa<Gato>` não serve onde se pede `Caixa<Animal>`.
- `@template-covariant T` libera isso, para classes que só entregam `T`.
- `@template T of object`, `@param class-string<T>` e `@return T` dizem: a classe pedida é a devolvida.
- Quando as chaves de um array viram um contrato espalhado pelo código, uma classe pequena o diz melhor.
- Veja a documentação do PHPStan, "Generics".
```

```notes
1 = "O padrão é o mais cauteloso."
```

## invariante.php

```php
<?php

declare(strict_types=1);

abstract class Animal {}
final class Gato extends Animal {}

/** @template T */
final class Caixa
{
    /** @param T $item */
    public function __construct(public mixed $item) {}
}

/** @param Caixa<Animal> $caixa */
function olhar(Caixa $caixa): void {}

/** @var Caixa<Gato> $gatos */
$gatos = new Caixa(new Gato());
olhar($gatos);
```

```output
 ------ ----------------------------------------------------------------------- 
  Line   invariante.php                                                         
 ------ ----------------------------------------------------------------------- 
  20     Parameter #1 $caixa of function olhar expects Caixa<Animal>,           
         Caixa<Gato> given.                                                     
         🪪  argument.type                                                      
         💡  Template type T on class Caixa is not covariant. Learn more: https  
         ://phpstan.org/blog/whats-up-with-template-covariant                   
 ------ ----------------------------------------------------------------------- 


 [ERROR] Found 1 error                                                          
```

```notes
20 = "O analisador recusa."
```

## fabrica.php

```php
<?php

declare(strict_types=1);

final class Aviso
{
    public function texto(): string { return "aviso"; }
}

/**
 * @template T of object
 * @param class-string<T> $classe
 * @return T
 */
function criar(string $classe): object
{
    return new $classe();
}

echo criar(Aviso::class)->texto(), "\n";
```

```output
aviso
```

```notes
13 = "O retorno acompanha o nome pedido."
```

## incident-mailer.log

{{quiz:c4-incident-1}}

# Extra: por que não há genéricos nativos

- Conferir tipos genéricos em execução custaria em cada chamada.
- Por isso o PHP deixou essa checagem para os analisadores.

## ideia.md

```md
# O custo
- Um genérico nativo teria de carregar o tipo em cada objeto e conferir cada escrita.
- Arrays são valores e podem ter milhões de itens; conferir todos a cada chamada seria caro.
- O objeto de uma classe com `@template` não guarda o `T` usado.
- O analisador paga o custo uma vez, fora da execução.
```

```notes
3 = "`instanceof` só vê a classe."
```

## em_execucao.php

```php
<?php

declare(strict_types=1);

/** @template T */
final class Caixa
{
    /** @param T $v */
    public function __construct(public mixed $v) {}
}

$a = new Caixa(1);
$b = new Caixa("um");
echo get_class($a), " ", get_class($b), "\n";
```

```output
Caixa Caixa
```

```notes
14 = "A mesma classe para os dois."
```
