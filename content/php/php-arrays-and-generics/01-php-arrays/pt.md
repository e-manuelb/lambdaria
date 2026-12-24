+++
title = "O array: um mapa hash ordenado"
npc = "Mestra Delphine Keyes"
hello = [
  "Aqui só existe uma gaveta, e todos a chamam de array.",
  "Antes de guardar algo, aprenda o que ela faz com o rótulo que você escolhe.",
]
after = "Muito bem. Agora você lê uma chave e sabe o que ela virou."

[techniques.php-distrust-numeric-string-keys]
name = "Desconfie de chaves numéricas em texto"
desc = "Uma string que parece um inteiro decimal vira chave inteira. Trate o tipo da chave como parte do contrato e converta ao ler."

[techniques.php-list-check-with-array-is-list]
name = "`array_is_list` antes de supor uma lista"
desc = "Um array só é lista quando as chaves vão de 0 em diante, sem buracos e em ordem."

[techniques.php-key-exists-for-null]
name = "`array_key_exists` quando `null` é um valor"
desc = "`isset` e `??` tratam `null` como ausente. `array_key_exists` pergunta só pela chave."
+++

# Um tipo para listas e mapas

- Todo array do PHP é um mapa hash que guarda a ordem de inserção.
- Uma lista é o caso com chaves 0, 1, 2 e assim por diante.

## ideia.md

```md
# Um mapa ordenado
- A ordem de um array é a ordem em que as chaves entraram, não a ordem das chaves.
- Escrever numa chave que já existe troca o valor e mantém o lugar.
- `$a[] = $x` usa a maior chave inteira já usada, mais um. `unset` não devolve a chave.
- `array_is_list($a)`, do PHP 8.1, responde se as chaves são 0, 1, 2, em ordem.
- Veja o manual do PHP, "Arrays" e "array_is_list". Compare com o `BTreeMap` em `crates/shared/src/progress.rs`, ordenado pela chave.
```

```notes
2 = "Duas ordens diferentes."
4 = "Buracos continuam buracos."
```

## ordem.php

```php
<?php

declare(strict_types=1);

$precos = ["uva" => 9, "figo" => 4];
$precos["caju"] = 6;
$precos["uva"] = 10;
echo implode(",", array_keys($precos)), "\n";

unset($precos["uva"]);
$precos["uva"] = 11;
echo implode(",", array_keys($precos)), "\n";
```

```output
uva,figo,caju
figo,caju,uva
```

```notes
7 = "Mesma chave, mesmo lugar."
10 = "Fora do mapa; volta no fim."
```

## lista.php

```php
<?php

declare(strict_types=1);

$fila = ["Ana", "Bia", "Caio"];

/** @param array<int, string> $q */
function mostrar(array $q): void
{
    var_dump(array_is_list($q));
    echo json_encode($q), "\n";
}

mostrar($fila);
unset($fila[1]);
mostrar($fila);
```

```output
bool(true)
["Ana","Bia","Caio"]
bool(false)
{"0":"Ana","2":"Caio"}
```

```notes
15 = "Sobra um buraco na chave 1."
11 = "JSON só tem lista para chaves em sequência."
```

## incident-worker.log

{{quiz:c1-incident-1}}

# As chaves são convertidas

- Uma chave é `int` ou `string`, nada mais.
- Antes de guardar, o PHP converte o que você passou.

## ideia.md

```md
# A conversão de chaves
- Uma string de inteiro decimal como `"8"` vira o inteiro `8`. `"08"` e `"8.0"` continuam strings.
- `true` vira `1` e `false` vira `0`.
- Um `float` perde a fração: `1.7` vira `1`, com uma mensagem de obsolescência.
- `null` vira a chave `""`; o PHP 8.5 também o marca como obsoleto.
- Ao ler as chaves de volta, o tipo é o convertido. Compare com `(string) $chave` quando o texto importa.
```

```notes
2 = "Só a forma canônica é convertida."
6 = "O `===` enxerga a diferença."
```

## conversao.php

```php
<?php

declare(strict_types=1);

/** @return list<mixed> */
function ler(): array
{
    return ["8", "08", true, 1.7];
}

$sala = ler();
$mapa = [];
foreach (array_slice($sala, 0, 3) as $chave) {
    $mapa[$chave] = "x";
}
var_dump(array_keys($mapa));
$mapa[$sala[3]] = "y";
```

```output
array(3) {
  [0]=>
  int(8)
  [1]=>
  string(2) "08"
  [2]=>
  int(1)
}
Deprecated: Implicit conversion from float 1.7 to int loses precision in conversao.php on line 17
```

```notes
8 = "Valores de tipos variados."
17 = "`1.7` cai em `1`, que já veio de `true`: nenhuma chave nova."
```

## volta.php

```php
<?php

declare(strict_types=1);

$ramais = ["204" => "Lia", "A7" => "Ivo"];
foreach ($ramais as $ramal => $nome) {
    echo gettype($ramal), " ", $nome, "\n";
}
```

```output
integer Lia
string Ivo
```

```notes
5 = "Escrito como texto, guardado como inteiro."
```

## incident-catalog.log

{{quiz:c2-incident-1}}

# Ler com segurança

- Ler uma chave ausente dá um aviso e o valor `null`.
- Três ferramentas perguntam antes de ler, cada uma à sua maneira.

## ideia.md

```md
# Perguntar pela chave
- `isset($a["x"])` é `true` só se a chave existe e o valor não é `null`.
- `array_key_exists("x", $a)` é `true` sempre que a chave existe.
- `$a["x"] ?? $padrao` usa o padrão quando a chave falta ou vale `null`.
- `$a["x"] ??= $valor` só escreve nesses dois casos.
- `0`, `""` e `false` existem e não são `null`. Veja o manual, "Null coalescing operator".
```

```notes
2 = "`null` conta como ausente."
3 = "Só olha a chave."
```

## leitura.php

```php
<?php

declare(strict_types=1);

$ficha = json_decode('{"apelido": null, "visitas": 0}', true);
var_dump(isset($ficha["apelido"]), array_key_exists("apelido", $ficha));
var_dump(isset($ficha["visitas"]));
```

```output
bool(false)
bool(true)
bool(true)
```

```notes
6 = "A mesma chave, duas respostas."
```

## grupos.php

```php
<?php

declare(strict_types=1);

$porCor = [];
foreach (["azul", "verde", "azul"] as $cor) {
    $porCor[$cor] ??= 0;
    $porCor[$cor]++;
}
echo json_encode($porCor), "\n";
```

```output
{"azul":2,"verde":1}
```

```notes
7 = "Cria a entrada só na primeira vez."
```

## incident-import.log

{{quiz:c3-incident-1}}

# Desestruturar e espalhar

- `[...]` à esquerda tira valores de um array.
- `...` à direita espalha um array dentro de outro.

## ideia.md

```md
# Abrir e juntar
- `[$a, $b] = $par;` lê as posições 0 e 1. Com vírgula vazia, pula uma.
- `["id" => $id] = $linha;` lê pela chave, em qualquer ordem. Funciona no `foreach` e aninhado.
- `[...$a, ...$b]`: chaves string repetidas ficam com o último valor (PHP 8.1).
- Chaves inteiras são renumeradas no espalhamento, e o mesmo vale para `array_merge`.
- Quando as chaves são sempre as mesmas, uma classe pequena vale mais que um array. Veja o manual, "list".
```

```notes
4 = "Vale também para chaves que começaram como texto."
```

## abrir.php

```php
<?php

declare(strict_types=1);

$linhas = [["id" => 4, "nome" => "prego"], ["id" => 9, "nome" => "cola"]];
foreach ($linhas as ["nome" => $nome, "id" => $id]) {
    echo $id, ":", $nome, "\n";
}
[, $segundo] = ["norte", "sul"];
echo $segundo, "\n";
```

```output
4:prego
9:cola
sul
```

```notes
6 = "A ordem no padrão não importa."
9 = "A vírgula pula a posição 0."
```

## espalhar.php

```php
<?php

declare(strict_types=1);

$base = ["tema" => "claro", "idioma" => "pt"];
$pessoal = ["tema" => "escuro"];
echo json_encode([...$base, ...$pessoal]), "\n";
echo json_encode([...["a", "b"], ...["c"]]), "\n";
```

```output
{"tema":"escuro","idioma":"pt"}
["a","b","c"]
```

```notes
7 = "O último valor de cada chave string ganha."
```

## mala_direta.php

{{quiz:c4-trap-1}}

# Extra: dois formatos por baixo

- O engine usa um formato compacto para listas e um hash completo para o resto.
- Os dois se comportam igual; muda o custo.

## ideia.md

```md
# Compacto e hash
- Com chaves inteiras crescentes, o PHP guarda só os valores em sequência: o formato "packed".
- Uma chave string, ou inteira fora de ordem, faz o array virar uma tabela hash.
- Não é algo para programar contra: use chaves que façam sentido.
- Arrays são valores: copiar é barato até alguém escrever (copy-on-write).
```

```notes
2 = "Uma ideia do engine, não uma regra da linguagem."
```

## chaves.php

```php
<?php

declare(strict_types=1);

$notas = [2 => "c", 0 => "a", 1 => "b"];
echo implode("", $notas), "\n";
ksort($notas);
echo implode("", $notas), "\n";
```

```output
cab
abc
```

```notes
5 = "Chaves fora de ordem: não é uma lista."
7 = "Reordena pelas chaves."
```
