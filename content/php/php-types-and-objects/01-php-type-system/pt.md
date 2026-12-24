+++
title = "O sistema de tipos e o strict types"
npc = "Mestra Theodora Gauge"
hello = [
  "Um tipo é uma promessa escrita onde o motor consegue conferir.",
  "O PHP confere a promessa enquanto o código roda. Aprenda quem decide o rigor.",
]
after = "Muito bem. Você sabe dizer o que entra, o que sai e o que acontece quando um valor não serve."

[techniques.php-caller-decides-strictness]
name = "Strict types no arquivo que chama"
desc = "`declare(strict_types=1)` vale para as chamadas escritas naquele arquivo. Coloque em todo arquivo que chama, para um escalar errado lançar `TypeError` em vez de ser convertido."

[techniques.php-union-over-mixed]
name = "Union types em vez de `mixed`"
desc = "`int|string` diz quais duas formas são aceitas, e o motor recusa o resto. `mixed` aceita qualquer coisa e deixa toda a conferência com você."

[techniques.php-never-for-always-throws]
name = "`never` para funções que sempre lançam"
desc = "Uma função declarada `never` precisa lançar ou encerrar o script. Quem lê e os analisadores sabem que nada roda depois da chamada."
+++

# Modo coercivo e modo strict

- Por padrão o PHP converte argumentos escalares quando consegue.
- `declare(strict_types=1)` no arquivo que chama desliga isso.

## ideia.md

```md
# Modo coercivo e modo strict
- Um parâmetro, um retorno e uma propriedade podem declarar um tipo.
- No modo padrão, coercivo, uma string numérica como "12" vira o `int` 12, e `true` vira 1.
- Uma string que não é numérica, como "doze", lança `TypeError` nos dois modos.
- Com `declare(strict_types=1)`, um escalar de tipo errado lança `TypeError`. A única exceção: um `int` é aceito onde se espera um `float`.
- Quem decide é o arquivo que faz a chamada, não o arquivo onde a função é declarada.
- O valor de retorno segue o arquivo onde a função é declarada.
- Veja o manual do PHP, "Type declarations".
```

```notes
3 = "A conversão acontece em silêncio."
5 = "O declare muda as chamadas, não a assinatura."
6 = "Dois arquivos podem tratar a mesma função de formas diferentes."
```

## coercivo.php

```php
<?php

/** @return array<string, mixed> */
function lerFormulario(): array
{
    return ["texto" => "12", "marca" => true];
}

function somarCaixas(int $caixas): int
{
    return $caixas + 1;
}

$formulario = lerFormulario();
var_dump(somarCaixas($formulario["texto"]));
var_dump(somarCaixas($formulario["marca"]));
```

```output
int(13)
int(2)
```

```notes
1 = "Sem linha `declare`: este arquivo chama no modo coercivo."
3 = "Faz o papel de um dado de fora: qualquer tipo."
16 = "`true` virou 1."
```

## strict.php

```php
<?php

declare(strict_types=1);

/** @return array<string, mixed> */
function lerFormulario(): array
{
    return ["texto" => "12", "marca" => true];
}

function somarCaixas(int $caixas): int
{
    return $caixas + 1;
}

$formulario = lerFormulario();
try {
    var_dump(somarCaixas($formulario["texto"]));
} catch (TypeError $erro) {
    echo $erro->getMessage(), "\n";
}
```

```output
somarCaixas(): Argument #1 ($caixas) must be of type int, string given, called in strict.php on line 18
```

```notes
3 = "Agora as chamadas deste arquivo são estritas."
18 = "O mesmo texto é recusado."
20 = "A mensagem cita o parâmetro, os dois tipos e quem chamou."
```

## incidente-preco.log

{{quiz:c1-incident-1}}

## armadilha_exportar.php

{{quiz:c1-trap-1}}

# Tipos compostos

- Uma união lista os tipos aceitos; uma interseção exige todos.
- `mixed` aceita tudo, então é o último recurso.

## ideia.md

```md
# Tipos compostos
- `int|string` aceita qualquer um dos dois. `?Caixa` é a forma curta de `Caixa|null`.
- `Countable&IteratorAggregate` exige um objeto que implemente as duas interfaces.
- Os dois se combinam numa forma só: `(Countable&IteratorAggregate)|null`, com a interseção entre parênteses.
- `mixed` é qualquer valor, `null` incluído. Ele não confere nada.
- `object` é qualquer objeto, inclusive um `stdClass` simples. `iterable` é um array ou um objeto `Traversable`, como um iterador.
- Dentro da função, `is_int` e `instanceof` reduzem uma união a um tipo.
- Veja o manual do PHP, "Type System" e "Union Types".
```

```notes
2 = "Duas opções, ambas conferidas."
4 = "Parênteses agrupam a interseção."
5 = "Use só quando qualquer valor é mesmo bem-vindo."
```

## uniao.php

```php
<?php

declare(strict_types=1);

function rotuloBilhete(int|string $id, ?string $dono): string
{
    $codigo = is_int($id) ? "#" . $id : strtoupper($id);
    return $codigo . " " . ($dono ?? "ninguem");
}

echo rotuloBilhete(7, null), "\n";
echo rotuloBilhete("vip", "Ana"), "\n";
```

```output
#7 ninguem
VIP Ana
```

```notes
5 = "Um `int` ou uma `string`, e um dono que pode faltar."
7 = "`is_int` separa os dois."
11 = "O `null` precisa ser passado: o parâmetro não tem padrão."
```

## ambas.php

```php
<?php

declare(strict_types=1);

/** @implements IteratorAggregate<int, string> */
final class Prateleira implements Countable, IteratorAggregate
{
    /** @return ArrayIterator<int, string> */
    public function getIterator(): ArrayIterator
    {
        return new ArrayIterator(["corda", "lampiao"]);
    }

    public function count(): int
    {
        return 2;
    }
}

/** @param (Countable&IteratorAggregate<int, string>)|null $itens */
function resumo((Countable&IteratorAggregate)|null $itens): string
{
    if ($itens === null) {
        return "sem prateleira";
    }
    $nomes = implode(", ", iterator_to_array($itens));
    return count($itens) . ": " . $nomes;
}

echo resumo(new Prateleira()), "\n";
echo resumo(null), "\n";
```

```output
2: corda, lampiao
sem prateleira
```

```notes
6 = "Uma classe, duas interfaces."
21 = "As duas interfaces juntas, ou `null`."
26 = "`IteratorAggregate` permite percorrê-la."
```

# Tipos de retorno

- `void` não devolve nada, `never` nem chega a voltar.
- `static` é a classe em que o método foi chamado.

## ideia.md

```md
# Tipos de retorno
- Um tipo de retorno declarado é conferido a cada vez que a função retorna.
- `void`: a função termina sem valor.
- `never`: ela precisa lançar uma exceção ou encerrar o script; chegar ao fim é um `TypeError`.
- `self` é a classe onde o método está escrito.
- `static` é a classe do objeto que recebeu a chamada, então uma filha mantém o próprio tipo numa cadeia.
- Veja o manual do PHP, "never" e "Type declarations".
```

```notes
2 = "Conferido em cada retorno, no caminho realmente seguido."
4 = "O código depois da chamada é sabidamente inalcançável."
6 = "A base dos métodos fluentes que as filhas herdam."
```

## never.php

```php
<?php

declare(strict_types=1);

function recusar(string $motivo): never
{
    throw new InvalidArgumentException($motivo);
}

function peso(string $entrada): int
{
    if (!ctype_digit($entrada)) {
        recusar("nao e um numero: " . $entrada);
    }
    return (int) $entrada;
}

echo peso("40"), "\n";
try {
    echo peso("pesado"), "\n";
} catch (InvalidArgumentException $erro) {
    echo $erro->getMessage(), "\n";
}
```

```output
40
nao e um numero: pesado
```

```notes
5 = "Ela nunca volta."
12 = "`ctype_digit` é verdadeiro quando todo caractere é dígito."
15 = "Alcançada só com dígitos."
```

## fluente.php

```php
<?php

declare(strict_types=1);

class Cesta
{
    /** @var list<string> */
    protected array $linhas = [];

    public function somar(string $linha): static
    {
        $this->linhas[] = $linha;
        return $this;
    }
}

final class CestaPresente extends Cesta
{
    public function embrulhar(): string
    {
        return "embrulhada " . count($this->linhas);
    }
}

echo (new CestaPresente())->somar("cha")->somar("geleia")->embrulhar(), "\n";
```

```output
embrulhada 2
```

```notes
10 = "`static`: a filha recebe a si mesma."
25 = "`embrulhar` é encontrado porque `somar` devolveu uma `CestaPresente`."
```

## incidente-estoque.log

{{quiz:c3-incident-1}}

# Padrões nulos e resultados ignorados

- Escreva `?T` quando um parâmetro aceita `null`.
- `#[\NoDiscard]` avisa quando um resultado é jogado fora.

## ideia.md

```md
# Padrões nulos e resultados ignorados
- `string $nota = null` tornava o tipo anulável sozinho. O PHP 8.4 descontinua isso: escreva `?string $nota = null`.
- O aviso de deprecação aparece quando o arquivo é compilado, até com `php -l`.
- `#[\NoDiscard]`, novo no PHP 8.5, marca uma função cujo resultado importa.
- Chamá-la e ignorar o resultado gera um `Warning`. A chamada roda do mesmo jeito.
- `(void) chamada();` diz que ignorar é proposital.
- Veja o manual do PHP, "Type declarations", e a RFC "Marking return values as important (#[\NoDiscard])".
```

```notes
2 = "Escreva o `null` com todas as letras no tipo."
5 = "Um aviso, não uma exceção."
6 = "A conversão documenta a escolha."
```

## nota.php

```php
<?php

declare(strict_types=1);

function somarNota(string $nota = null): void
{
    echo $nota ?? "(vazia)", "\n";
}
```

```output
Deprecated: somarNota(): Implicitly marking parameter $nota as nullable is deprecated, the explicit nullable type must be used instead in nota.php on line 5
No syntax errors detected in nota.php
```

```notes
5 = "Deveria ser `?string $nota = null`."
```

## descarte.php

```php
<?php

declare(strict_types=1);

#[\NoDiscard]
function reservarMesa(string $nome): bool
{
    echo "tentando ", $nome, "\n";
    return $nome === "A1";
}

call_user_func(reservarMesa(...), "B2");
(void) reservarMesa("B2");
$feito = reservarMesa("A1");
var_dump($feito);
```

```output
tentando B2
tentando B2
tentando A1
bool(true)
Warning: The return value of function reservarMesa() should either be used or intentionally ignored by casting it as (void) in descarte.php on line 12
```

```notes
5 = "O atributo fica acima da função."
12 = "Resultado jogado fora: aviso em stderr, listado depois da saída. A chamada roda."
13 = "Ignorado de propósito: sem aviso."
```

## incidente-cupom.log

{{quiz:c4-incident-1}}

# Extra: quando o PHP confere os tipos

- O motor confere os tipos enquanto o código roda.
- O PHPStan lê o código antes de rodar.

## ideia.md

```md
# Quando o PHP confere os tipos
- Parâmetros, retornos e propriedades tipadas são conferidos em tempo de execução, nos valores que chegam de fato.
- Um caminho que nunca roda nos testes nunca é conferido pelo motor.
- `array` não diz nada sobre o conteúdo: uma lista de strings com um `int` no meio passa.
- O PHPStan lê o código inteiro sem rodar e acha incompatibilidades em todo caminho que enxerga.
- Os dois se somam: o analisador antes, o motor como última guarda.
- Veja o manual do PHP, "Type declarations".
```

```notes
3 = "Caminhos sem teste escondem erros de tipo."
4 = "O conteúdo de um array não é conferido."
```

## execucao.php

```php
<?php

declare(strict_types=1);

final class Medidor
{
    public int $leitura = 0;
}

/** @return array<string, mixed> */
function lerDados(): array
{
    return ["leitura" => "90", "marcas" => ["vermelha", 4]];
}

/** @param list<string> $marcas */
function contarMarcas(array $marcas): int
{
    return count($marcas);
}

$medidor = new Medidor();
$dados = lerDados();
try {
    $medidor->leitura = $dados["leitura"];
} catch (TypeError $erro) {
    echo $erro->getMessage(), "\n";
}
echo $medidor->leitura, " ", contarMarcas($dados["marcas"]), "\n";
```

```output
Cannot assign string to property Medidor::$leitura of type int
0 2
```

```notes
16 = "Uma promessa para o analisador; o motor vê só `array`."
25 = "A propriedade mantém o valor antigo."
29 = "A lista com um `int` no meio é aceita."
```
