+++
title = "Funções de array e ordenação"
npc = "Mestre Tobias Sorrel"
hello = [
  "Um laço resolve quase tudo, e é aí que mora o perigo.",
  "Diga o que quer do array, e use a função que já tem esse nome.",
]
after = "Bem feito. Seus arrays agora dizem o que fazem."

[techniques.php-reindex-after-filter]
name = "`array_values` depois de filtrar uma lista"
desc = "`array_filter` mantém as chaves. Para continuar sendo uma lista, reindexe."

[techniques.php-strict-in-array]
name = "`in_array` estrito"
desc = "Sem `strict: true`, `in_array` compara com `==`, e textos numéricos diferentes podem ser iguais."

[techniques.php-spaceship-comparator]
name = "`<=>` nos comparadores"
desc = "Um comparador devolve negativo, zero ou positivo. `<=>` faz isso para números, textos e arrays."

[techniques.php-array-find-over-loop]
name = "`array_find` no lugar de laço com `break`"
desc = "`array_find`, `array_any` e `array_all` dão nome à busca e param no primeiro resultado."
+++

# Mapear, filtrar e reduzir

- Três funções cobrem a maior parte dos laços que só transformam.
- Cuidado com as chaves: cada uma as trata de um jeito.

## ideia.md

```md
# Transformar sem laço
- `array_map($f, $a)` aplica `$f` a cada valor. Com um só array, as chaves ficam; com dois ou mais, o resultado é uma lista.
- `array_filter($a, $f)` mantém quem passa, com as mesmas chaves. Sem `$f`, tira os valores falsos.
- `ARRAY_FILTER_USE_KEY` faz `$f` receber a chave.
- `array_values($a)` reindexa de 0. `array_reduce($a, $f, $inicio)` acumula um único resultado.
- Valores falsos: `0`, `0.0`, `""`, `"0"`, `null`, `false` e o array vazio. Veja o manual, "Array Functions".
```

```notes
2 = "A regra das chaves do `array_map`."
3 = "As chaves sobrevivem ao filtro."
```

## totais.php

```php
<?php

declare(strict_types=1);

$itens = ["pao" => 6, "cafe" => 18, "sal" => 3];
$dobro = array_map(fn (int $p): int => $p * 2, $itens);
echo json_encode($dobro), "\n";

$caros = array_filter($itens, fn (int $p): bool => $p > 5);
echo json_encode($caros), "\n";

echo array_reduce($itens, fn (int $t, int $p): int => $t + $p, 0), "\n";
```

```output
{"pao":12,"cafe":36,"sal":6}
{"pao":6,"cafe":18}
27
```

```notes
6 = "Um array: as chaves ficam."
12 = "Começa em 0 e soma."
```

## reindexar.php

```php
<?php

declare(strict_types=1);

$senhas = [11, 12, 13, 14];
$pares = array_filter($senhas, fn (int $n): bool => $n % 2 === 0);
echo json_encode($pares), "\n";
echo json_encode(array_values($pares)), "\n";

$porNome = ["tmp_a" => 1, "b" => 2];
echo json_encode(array_filter($porNome, fn (string $k): bool => !str_starts_with($k, "tmp_"), ARRAY_FILTER_USE_KEY)), "\n";
```

```output
{"1":12,"3":14}
[12,14]
{"b":2}
```

```notes
8 = "De volta a uma lista."
11 = "O filtro olha a chave."
```

## primeiro_da_fila.php

{{quiz:c1-trap-1}}

# Procurar

- Para achar ou testar, há funções que dizem a intenção.
- `in_array` é a mais usada, e a mais traiçoeira.

## ideia.md

```md
# Achar e testar
- `array_find` devolve o primeiro valor aceito, ou `null`; `array_find_key` devolve a chave (PHP 8.4).
- `array_any` diz se algum passa e `array_all` se todos passam (PHP 8.4). Ambas param cedo.
- `array_first` e `array_last` leem as pontas sem exigir chaves 0 e n-1 (PHP 8.5).
- `in_array($x, $a)` compara com `==`. Passe `true` no terceiro argumento, `strict`, para comparar com `===`.
- Dois textos que parecem números são iguais por `==` se os números forem iguais. Veja o manual, "array_find".
```

```notes
4 = "O mesmo vale para `array_search`."
```

## busca.php

```php
<?php

declare(strict_types=1);

$idades = [15, 22, 40];
echo array_find($idades, fn (int $i): bool => $i >= 18), "\n";
var_dump(array_any($idades, fn (int $i): bool => $i > 30));
var_dump(array_all($idades, fn (int $i): bool => $i > 18));
echo array_first($idades), " ", array_last($idades), "\n";
```

```output
22
bool(true)
bool(false)
15 40
```

```notes
6 = "Para no primeiro adulto."
8 = "Um menor derruba tudo."
```

## estrito.php

```php
<?php

declare(strict_types=1);

$codigos = ["100", "200"];

/** @param list<string> $lista */
function testar(string $codigo, array $lista): void
{
    var_dump(in_array($codigo, $lista));
    var_dump(in_array($codigo, $lista, true));
}

testar("1e2", $codigos);
```

```output
bool(true)
bool(false)
```

```notes
14 = "Como número, `1e2` é 100."
```

## incident-coupon.log

{{quiz:c2-incident-1}}

# Ordenar

- As funções de ordenação mudam o array no lugar e devolvem `true`.
- O comparador diz a ordem com um número.

## ideia.md

```md
# Escolher a ordenação
- `sort` ordena os valores e refaz as chaves; `asort` mantém as chaves; `ksort` ordena pelas chaves.
- `usort($a, $f)` usa seu comparador e refaz as chaves. `$f` devolve um `int`: negativo, zero ou positivo.
- `$a <=> $b` já dá esse número. Para vários campos, compare arrays: `[$a->x, $a->y] <=> [$b->x, $b->y]`.
- Trocar `$a` e `$b` de lado em um campo inverte a ordem dele.
- Desde o PHP 8.0 a ordenação é estável: empates mantêm a ordem de entrada.
- Veja o manual, "usort" e "Sorting Arrays".
```

```notes
3 = "O `int` que o comparador pede."
6 = "Empate não embaralha."
```

## ordenar.php

```php
<?php

declare(strict_types=1);

$notas = ["Rui" => 7, "Lia" => 9, "Edu" => 7];
asort($notas);
echo json_encode($notas), "\n";
ksort($notas);
echo json_encode($notas), "\n";
rsort($notas);
echo json_encode($notas), "\n";
```

```output
{"Rui":7,"Edu":7,"Lia":9}
{"Edu":7,"Lia":9,"Rui":7}
[9,7,7]
```

```notes
6 = "Chaves mantidas; Rui fica antes de Edu."
10 = "Decrescente, e os nomes somem."
```

## comparador.php

```php
<?php

declare(strict_types=1);

$times = [["n" => "B", "pts" => 4], ["n" => "C", "pts" => 8], ["n" => "A", "pts" => 4]];
usort($times, fn (array $a, array $b): int => [$b["pts"], $a["n"]] <=> [$a["pts"], $b["n"]]);
echo implode(" ", array_column($times, "n")), "\n";
```

```output
C A B
```

```notes
6 = "Pontos descem; nomes sobem."
```

## incident-ranking.log

{{quiz:c3-incident-1}}

# Remodelar

- Outras funções mudam o formato dos dados.
- Juntar dois arrays tem duas regras diferentes.

## ideia.md

```md
# Colunas, pares e junções
- `array_column($linhas, "nome", "id")` monta um mapa; chaves repetidas ficam com a última linha.
- `array_combine($chaves, $valores)` casa duas listas. `array_flip` troca chave por valor. `array_chunk` fatia.
- `array_merge($a, $b)`: chaves string repetidas ficam com o valor de `$b`; as inteiras são renumeradas.
- `$a + $b`: mantém as chaves, e cada chave repetida fica com o valor de `$a`.
- Veja o manual, "Array Functions".
```

```notes
3 = "O da direita vence."
4 = "O da esquerda vence."
```

## colunas.php

```php
<?php

declare(strict_types=1);

$usuarios = [["id" => 3, "nome" => "Gil"], ["id" => 8, "nome" => "Nina"]];
echo json_encode(array_column($usuarios, "nome", "id")), "\n";
echo json_encode(array_combine(["x", "y"], [1, 2])), "\n";
echo json_encode(array_chunk([1, 2, 3], 2)), "\n";
```

```output
{"3":"Gil","8":"Nina"}
{"x":1,"y":2}
[[1,2],[3]]
```

```notes
6 = "O id vira a chave."
```

## juntar.php

```php
<?php

declare(strict_types=1);

$padrao = ["cor" => "azul", "peso" => 1];
$novo = ["cor" => "verde"];
echo json_encode(array_merge($padrao, $novo)), "\n";
echo json_encode($padrao + $novo), "\n";
echo json_encode(array_flip(["a", "b"])), "\n";
```

```output
{"cor":"verde","peso":1}
{"cor":"azul","peso":1}
{"a":0,"b":1}
```

```notes
8 = "A cor antiga permanece."
```

## incident-settings.log

{{quiz:c4-incident-1}}

# Extra: laço ou função?

- As funções não são obrigatórias: servem para clareza.
- Quando a cadeia fica difícil de ler, um `foreach` é melhor.

## ideia.md

```md
# Legibilidade primeiro
- Uma única transformação lê bem como `array_map` ou `array_filter`.
- Três funções aninhadas se leem de dentro para fora; dê nome aos passos.
- Um `foreach` é a melhor escolha quando há efeitos, várias saídas ou parada no meio.
- `array_sum` e `array_column` cobrem muitos acumuladores.
```

```notes
2 = "Nomes intermediários contam a história."
```

## passos.php

```php
<?php

declare(strict_types=1);

$vendas = [["loja" => "A", "valor" => 30], ["loja" => "B", "valor" => 5]];
$grandes = array_filter($vendas, fn (array $v): bool => $v["valor"] >= 10);
$valores = array_column($grandes, "valor");
echo array_sum($valores), "\n";
```

```output
30
```

```notes
6 = "Um nome por passo."
```
