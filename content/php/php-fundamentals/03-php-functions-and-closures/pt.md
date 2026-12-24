+++
title = "Funções e closures"
npc = "Mestra Rosalind Ferrier"
hello = [
  "Uma função é uma promessa sobre o que entra e o que sai. Escreva a promessa.",
  "Depois vamos passar funções adiante como qualquer valor, e ver o que elas levam junto.",
]
after = "Muito bem. Dê nome aos argumentos que escondem o sentido, deixe as funções curtas serem curtas e aponte para funções como código, não como texto."

[techniques.php-named-arguments-for-flags]
name = "Argumentos nomeados para booleanos obscuros"
desc = "Uma chamada como `run(true, false)` não diz nada a quem lê. Escrever `run(dryRun: true, notify: false)` mostra o que cada valor significa, liga pelo nome e resiste a uma mudança de ordem."

[techniques.php-arrow-fn-one-expression]
name = "Arrow functions para uma expressão"
desc = "`fn ($x) => $x * $taxa` devolve o valor da sua única expressão e lê variáveis de fora sem `use`. Deixe a lógica mais longa numa `function` com chaves."

[techniques.php-first-class-callables]
name = "Callables de primeira classe em vez de strings"
desc = "`strlen(...)` ou `$this->formatar(...)` monta um `Closure` a partir de código de verdade. As ferramentas seguem o nome, um método privado continua acessível dentro da classe e um nome errado aparece onde foi escrito."
+++

# Parâmetros, retornos e nomes

- Parâmetros e retornos podem declarar tipos.
- Uma chamada pode nomear os argumentos: `nome: valor`.

## ideia.md

```md
# Parâmetros, retornos e nomes
- Um parâmetro pode declarar um tipo e um padrão: `int $copias = 1`. O tipo de retorno vem depois de dois pontos, e `void` não devolve nada.
- `?string` diz quais valores são aceitos: texto ou `null`. Se o argumento pode ficar de fora, quem decide é o padrão.
- O padrão é usado quando a chamada deixa o argumento de fora.
- Um argumento nomeado se escreve `nome: valor`. Os nomeados vêm depois dos posicionais, em qualquer ordem, e podem pular padrões no meio.
- O nome faz parte do contrato: renomear um parâmetro quebra as chamadas que o usam.
- Dois booleanos lado a lado dizem pouco na chamada. Argumentos nomeados tornam cada um legível.
- Veja o manual do PHP, "Function arguments", e o RFC "Named Arguments".
```

```notes
2 = "Os dois pontos e o tipo depois dos parênteses são o tipo de retorno."
5 = "Os nomes deixam a chamada pular o que não precisa."
```

## assinatura.php

```php
<?php

declare(strict_types=1);

function etiqueta(string $item, int $copias = 1, ?string $nota = null): string
{
    $texto = $item . " x" . $copias;
    return $nota === null ? $texto : $texto . " (" . $nota . ")";
}

echo etiqueta("corda"), "\n";
echo etiqueta("corda", 3, "prateleira seca"), "\n";
echo etiqueta(nota: "fragil", item: "lente"), "\n";
```

```output
corda x1
corda x3 (prateleira seca)
lente x1 (fragil)
```

```notes
5 = "Um parâmetro obrigatório e dois com padrão."
13 = "Qualquer ordem, e `copias` fica com o padrão."
```

## opcoes.php

```php
<?php

declare(strict_types=1);

function exportar(string $arquivo, bool $cabecalho = true, bool $comprimir = false): string
{
    return $arquivo . " cabecalho=" . var_export($cabecalho, true) . " comprimir=" . var_export($comprimir, true);
}

echo exportar("vendas.csv", false, true), "\n";
echo exportar("vendas.csv", comprimir: true), "\n";
```

```output
vendas.csv cabecalho=false comprimir=true
vendas.csv cabecalho=true comprimir=true
```

```notes
10 = "Qual opção é qual? Quem lê precisa abrir a função."
11 = "Esta se explica sozinha."
```

## incidente-arquivo.log

{{quiz:c1-incident-1}}

# Variádicos, spread e referências

- `...` junta argumentos extras ou espalha um array.
- `&` deixa a função mudar a variável de quem chama.

## ideia.md

```md
# Variádicos, spread e referências
- `int ...$valores` como último parâmetro junta os argumentos restantes num array de `int`.
- Na chamada, `...$array` passa os itens como argumentos separados.
- Quando o array tem chaves de texto, cada chave vale como nome de argumento. O `array_values` devolve os valores de um array sem as chaves.
- `&$valor` na lista de parâmetros passa a própria variável, então a mudança feita dentro da função aparece fora.
- Nada na chamada mostra isso. Prefira devolver o valor novo.
- Veja o manual do PHP, "Function arguments".
```

```notes
2 = "Um nome, qualquer quantidade de argumentos."
4 = "Chaves e nomes de parâmetros precisam combinar."
```

## variadico.php

```php
<?php

declare(strict_types=1);

function maisPesada(int ...$pesos): int
{
    return $pesos === [] ? 0 : max($pesos);
}

function endereco(string $cidade, string $rua): string
{
    return $rua . ", " . $cidade;
}

$caixas = [12, 40, 7];
echo maisPesada(), " ", maisPesada(5, 9), " ", maisPesada(...$caixas), "\n";
echo endereco(...["rua" => "Cais 3", "cidade" => "Porto"]), "\n";
```

```output
0 9 40
Cais 3, Porto
```

```notes
5 = "Zero ou mais inteiros."
16 = "Três chamadas: nenhum, dois e um array espalhado."
17 = "Chaves de texto viram nomes."
```

## referencia.php

```php
<?php

declare(strict_types=1);

function carimbar(string &$carta): void
{
    $carta .= " [carimbada]";
}

function carimbada(string $carta): string
{
    return $carta . " [carimbada]";
}

$aviso = "ola";
$copia = carimbada($aviso);
echo $aviso, " | ", $copia, "\n";
carimbar($aviso);
echo $aviso, "\n";
```

```output
ola | ola [carimbada]
ola [carimbada]
```

```notes
5 = "`&`: a variável de quem chama."
16 = "O original fica como estava."
18 = "A chamada parece inofensiva e muda `$aviso`."
```

## incidente-opcoes.log

{{quiz:c2-incident-1}}

# Closures

- Um closure é uma função guardada num valor.
- Ele pega variáveis de fora com `use`, ou sozinho numa arrow function.

## ideia.md

```md
# Closures
- `function (int $n) use ($taxa): int { ... }` é um closure. O `use` lista as variáveis de fora que ele pode ver.
- `use ($taxa)` copia o valor no momento em que o closure é criado.
- `use (&$taxa)` compartilha a variável, nos dois sentidos.
- `fn (int $n): int => $n * $taxa` é uma arrow function: uma expressão, cujo valor é devolvido.
- Uma arrow function não precisa de `use`: ela pega, por valor, as variáveis de fora que menciona.
- `static fn` ou `static function` não liga `$this`, o que é o certo quando o corpo não o usa.
- Veja o manual do PHP, "Anonymous functions" e "Arrow Functions".
```

```notes
3 = "A cópia é tirada quando o closure nasce."
5 = "Funções curtas, sintaxe curta."
```

## captura.php

```php
<?php

declare(strict_types=1);

$saudacao = "oi";
$congelada = function (string $nome) use ($saudacao): string {
    return $saudacao . " " . $nome;
};
$viva = function (string $nome) use (&$saudacao): string {
    return $saudacao . " " . $nome;
};
$saudacao = "tchau";
echo $congelada("Iris"), "\n";
echo $viva("Iris"), "\n";
```

```output
oi Iris
tchau Iris
```

```notes
6 = "Uma cópia de `$saudacao` como está agora."
9 = "Um vínculo com a própria variável."
12 = "Muda depois que os dois closures existem."
```

## seta.php

```php
<?php

declare(strict_types=1);

$taxa = 3;
$comprimentos = [2, 5, 9];
$custos = array_map(static fn (int $metros): int => $metros * $taxa, $comprimentos);
$longos = array_filter($comprimentos, static fn (int $metros): bool => $metros > 4);
echo implode(",", $custos), "\n";
echo implode(",", $longos), "\n";
```

```output
6,15,27
5,9
```

```notes
7 = "`$taxa` entra sem `use`."
8 = "O filtro mantém os itens em que a função diz `true`."
```

## armadilha_carrinho.php

{{quiz:c3-trap-1}}

# Callables e o pipe

- `strlen(...)` transforma uma função em valor.
- `|>` leva um valor por uma função depois da outra.

## ideia.md

```md
# Callables e o pipe
- Um callable é qualquer coisa que se pode chamar. Um closure é um, e também uma string com o nome de uma função, como `"trim"`.
- `trim(...)`, com três pontos e mais nada, monta um `Closure` a partir da função. Os pontos fazem parte da sintaxe.
- Também vale para métodos: `$impressora->linha(...)` e `Dinheiro::ler(...)`.
- Escrito dentro de uma classe, `$this->limpar(...)` mantém o acesso a métodos privados, e o nome é código que as ferramentas seguem.
- `$valor |> $callable` (PHP 8.5) chama o callable com o valor como único argumento, e o resultado vai para o passo seguinte.
- Um passo que precisa de mais argumentos é uma arrow function, escrita entre parênteses.
- Veja o manual do PHP, "First class callable syntax", e o RFC "Pipe operator v3".
```

```notes
3 = "Três pontos, sem argumentos: uma referência, não uma chamada."
6 = "Cada passo recebe exatamente um valor."
```

## chamaveis.php

```php
<?php

declare(strict_types=1);

final class Cracha
{
    public function mostrar(string $nome): string
    {
        return "<" . $nome . ">";
    }
}

$cracha = new Cracha();
$tamanho = strlen(...);
echo $tamanho("lampiao"), "\n";
echo implode(" ", array_map($cracha->mostrar(...), ["Rui", "Lia"])), "\n";
```

```output
7
<Rui> <Lia>
```

```notes
14 = "Um `Closure` que chama `strlen`."
16 = "Um método de um objeto, passado como valor."
```

## cano.php

```php
<?php

declare(strict_types=1);

$apelido = "  Feira Noturna  "
    |> trim(...)
    |> strtolower(...)
    |> (fn (string $s): string => str_replace(" ", "-", $s));
echo $apelido, "\n";
```

```output
feira-noturna
```

```notes
6 = "O texto entra como único argumento."
8 = "`str_replace` pede três, então uma arrow function guarda os outros dois."
```

## incidente-exportacao.log

{{quiz:c4-incident-1}}

# Extra: closures como constantes e bind

- O PHP 8.5 aceita alguns closures onde só cabiam constantes.
- `Closure::bind` dá a um closure outro objeto e outra classe.

## ideia.md

```md
# Extra: closures como constantes e bind
- Desde o PHP 8.5, uma expressão constante pode guardar um closure: um padrão de parâmetro, uma constante de classe, um argumento de atributo.
- O closure precisa ser uma `static function` sem `use`; uma arrow function não é aceita. Um callable de primeira classe de uma função, como `strrev(...)`, também serve.
- `Closure::bind($closure, $objeto, Alguma::class)` devolve uma cópia em que `$this` é o objeto e o acesso privado é o da classe.
- `$closure->bindTo($objeto, Alguma::class)` faz o mesmo.
- Frameworks e ferramentas de teste usam isso. Código de aplicação raramente deveria.
- Veja o manual do PHP, "Closure::bind", e o RFC "Closures in constant expressions".
```

```notes
3 = "Nenhum estado de fora entra."
4 = "O terceiro argumento escolhe o escopo de classe."
```

## padroes.php

```php
<?php

declare(strict_types=1);

function ordenar(array $palavras, Closure $chave = static function (string $p): int {
    return strlen($p);
}): array
{
    usort($palavras, static fn (string $a, string $b): int => $chave($a) <=> $chave($b));
    return $palavras;
}

echo implode(" ", ordenar(["porto", "ox", "pena"])), "\n";
echo implode(" ", ordenar(["porto", "ox", "pena"], strrev(...))), "\n";
```

```output
ox pena porto
pena porto ox
```

```notes
5 = "Um closure como valor padrão."
14 = "Outra chave: a palavra invertida."
```

## vinculo.php

```php
<?php

declare(strict_types=1);

final class Diario
{
    private string $anotacao = "chuva ao meio-dia";
}

$ler = function (): string {
    return $this->anotacao;
};
echo Closure::bind($ler, new Diario(), Diario::class)(), "\n";
```

```output
chuva ao meio-dia
```

```notes
11 = "`$this` não tem valor até o closure ser vinculado."
13 = "Vinculado ao objeto, com o acesso privado da classe."
```
