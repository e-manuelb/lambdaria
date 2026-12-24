+++
title = "Valores, referências e copy-on-write"
npc = "Mestra Isaura Reflex"
hello = [
  "Dois nomes nem sempre são duas coisas. Às vezes são uma, vista duas vezes.",
  "Saiba o que é copiado, o que é compartilhado e o que um `&` deixa para trás.",
]
after = "Bem visto. Você copia o que deve ser copiado, compartilha de propósito e não deixa referência perdida."

[techniques.php-objects-shared-arrays-copied]
name = "Objetos são compartilhados, arrays são copiados"
desc = "Atribuir ou passar um array dá uma cópia independente. Atribuir ou passar um objeto dá outro handle para o mesmo objeto; use `clone` quando precisar de um separado."

[techniques.php-unset-after-reference-loop]
name = "`unset` depois de um `foreach` por referência"
desc = "A variável do laço continua ligada ao último elemento depois dele. O `unset` desfaz a ligação antes de o nome ser usado de novo."

[techniques.php-weakmap-object-cache]
name = "`WeakMap` para dados por objeto"
desc = "Uma entrada de `WeakMap` não mantém a chave viva. Quando a última referência ao objeto some, a entrada some junto."
+++

# Arrays e strings são valores

- Atribuir um array ou uma string dá um valor próprio.
- A cópia só é feita quando um dos lados muda.

## ideia.md

```md
# Arrays e strings são valores
- `$b = $a;` com um array: mudar `$b` deixa `$a` como estava.
- O mesmo vale para strings e para argumentos: a função recebe um valor só dela.
- Isso é copy-on-write: o PHP divide a memória até um lado escrever, então copia.
- Para mudar o array de quem chamou, devolva o novo ou declare o parâmetro com `&`.
- Arrays aninhados também são valores.
- Veja o manual do PHP, "References Explained".
```

```notes
2 = "Dois valores independentes."
4 = "A cópia é adiada, nunca pulada."
5 = "Devolver é a escolha mais clara."
```

## copias.php

```php
<?php

declare(strict_types=1);

$manha = ["pao", "leite"];
$noite = $manha;
$noite[] = "sopa";
echo implode(",", $manha), " | ", implode(",", $noite), "\n";

$titulo = "norte";
$outro = $titulo;
$outro .= "-leste";
echo $titulo, " | ", $outro, "\n";
```

```output
pao,leite | pao,leite,sopa
norte | norte-leste
```

```notes
6 = "Nada de memória duplicada ainda."
7 = "A escrita faz a cópia."
12 = "Strings se comportam igual."
```

## devolvido.php

```php
<?php

declare(strict_types=1);

/**
 * @param list<int> $pontos
 * @return list<int>
 */
function comBonus(array $pontos): array
{
    $pontos[] = 50;
    return $pontos;
}

$rodada = [10, 20];
$total = comBonus($rodada);
echo array_sum($rodada), " ", array_sum($total), "\n";
```

```output
30 80
```

```notes
11 = "Escreve no valor próprio da função."
16 = "O resultado precisa ser guardado."
```

## incidente-cesta.log

{{quiz:c1-incident-1}}

# Objetos são handles

- A variável guarda um handle para o objeto, não o objeto.
- `clone` faz um objeto novo, com um nível de profundidade.

## ideia.md

```md
# Objetos são handles
- Atribuir um objeto copia o handle: as duas variáveis alcançam o mesmo objeto.
- Uma função que muda uma propriedade do argumento muda o objeto de quem chamou.
- Atribuir um objeto novo ao parâmetro só move o handle local.
- `clone` cria um objeto novo com os mesmos valores. Um objeto guardado numa propriedade é compartilhado: a cópia é rasa.
- Defina `__clone` para clonar também os objetos internos.
- Veja o manual do PHP, "Objects and references" e "Object Cloning".
```

```notes
2 = "Um objeto, dois handles."
4 = "Quem chamou mantém o próprio handle."
5 = "Rasa: o objeto interno é o mesmo."
```

## handles.php

```php
<?php

declare(strict_types=1);

final class Lampada
{
    public string $cor = "branca";
}

function pintar(Lampada $lampada): void
{
    $lampada->cor = "azul";
    $lampada = new Lampada();
    $lampada->cor = "vermelha";
}

$sala = new Lampada();
pintar($sala);
echo $sala->cor, "\n";
```

```output
azul
```

```notes
12 = "Muda o objeto que quem chamou enxerga."
13 = "Só o nome local se move."
14 = "Esta lâmpada se perde quando a função termina."
```

## copia_funda.php

```php
<?php

declare(strict_types=1);

final class Motor
{
    public int $horas = 0;
}

final class Barco
{
    public function __construct(public Motor $motor = new Motor())
    {
    }

    public function __clone(): void
    {
        $this->motor = clone $this->motor;
    }
}

$primeiro = new Barco();
$segundo = clone $primeiro;
$segundo->motor->horas = 40;
echo $primeiro->motor->horas, " ", $segundo->motor->horas, "\n";
var_dump($primeiro === $segundo, $primeiro->motor === $segundo->motor);
```

```output
0 40
bool(false)
bool(false)
```

```notes
18 = "Sem esta linha os dois barcos dividiriam um motor."
26 = "`===` em objetos pergunta: é o mesmo?"
```

## incidente-rascunho.log

{{quiz:c2-incident-1}}

# Referências

- `&` cria um segundo nome para a mesma variável.
- Um `foreach` por referência deixa a variável ligada.

## ideia.md

```md
# Referências
- Uma referência é outro nome para a mesma variável, não uma cópia nem um ponteiro de memória.
- Um parâmetro declarado `&$x` deixa a função escrever na variável de quem chamou.
- `foreach ($itens as &$item)` faz de `$item` cada elemento, então escrever muda o array.
- Depois do laço, `$item` ainda se refere ao último elemento. Escrever nele muda o array.
- `unset($item)` remove o nome, não o elemento.
- Veja o manual do PHP, "References Explained".
```

```notes
2 = "Dois nomes, um valor."
5 = "A ligação sobrevive ao laço."
6 = "Sempre logo depois do laço."
```

## por_referencia.php

```php
<?php

declare(strict_types=1);

function somarGorjeta(int &$conta): void
{
    $conta += 5;
}

$mesa = 40;
somarGorjeta($mesa);
$apelido = &$mesa;
$apelido++;
echo $mesa, "\n";
```

```output
46
```

```notes
5 = "A função escreve na variável de quem chamou."
12 = "Um segundo nome para `$mesa`."
```

## sobra.php

```php
<?php

declare(strict_types=1);

$notas = [3, 4, 5];
foreach ($notas as &$nota) {
    $nota *= 10;
}
$nota = 99;
echo implode(" ", $notas), "\n";
unset($nota);
$nota = 1;
echo implode(" ", $notas), "\n";
```

```output
30 40 99
30 40 99
```

```notes
6 = "`&`: a escrita chega ao array."
9 = "Ainda é o último elemento."
11 = "A ligação é cortada: a linha 12 é inofensiva."
```

## armadilha_precos.php

{{quiz:c3-trap-1}}

# Referências fracas

- Uma referência normal mantém o objeto vivo.
- Uma fraca só o observa.

## ideia.md

```md
# Referências fracas
- Um objeto vive enquanto algo segura um handle para ele.
- Um cache que guarda o próprio objeto, ou uma entrada de array apontando para ele, o mantém vivo.
- `WeakReference::create($objeto)` observa sem segurar: `get()` devolve o objeto, ou `null` depois que ele some.
- Um `WeakMap` usa objetos como chaves sem segurá-los. A entrada desaparece com o objeto.
- O valor guardado num `WeakMap` é segurado normalmente.
- Veja o manual do PHP, "WeakMap" e "WeakReference".
```

```notes
3 = "Um array comum não usa objetos como chave e segura o que guarda."
5 = "A ferramenta usual para um cache por objeto."
6 = "Não coloque o objeto-chave dentro do valor."
```

## referencia_fraca.php

```php
<?php

declare(strict_types=1);

$carta = new stdClass();
$vigia = WeakReference::create($carta);
var_dump($vigia->get() !== null);
unset($carta);
var_dump($vigia->get());
```

```output
bool(true)
NULL
```

```notes
6 = "Observa, não segura."
8 = "O último handle forte se foi."
```

## mapa_fraco.php

```php
<?php

declare(strict_types=1);

/** @var WeakMap<stdClass, int> $visitas */
$visitas = new WeakMap();
$hospede = new stdClass();
$anfitriao = new stdClass();
$visitas[$hospede] = 2;
$visitas[$anfitriao] = 7;
echo count($visitas), " ", $visitas[$hospede], "\n";
unset($hospede);
echo count($visitas), "\n";
```

```output
2 2
1
```

```notes
9 = "O objeto é a chave."
12 = "A entrada sai junto."
```

## incidente-worker.log

{{quiz:c4-incident-1}}

# Extra: o que o motor conta

- Cada valor sabe quantos nomes o usam.
- Referências mudam o que uma cópia compartilha.

## ideia.md

```md
# O que o motor conta
- O motor mantém uma contagem de referências por array, string e objeto. Quando chega a zero, o valor é liberado.
- O copy-on-write lê essa contagem: escrever num array compartilhado copia antes.
- `debug_zval_refcount` mostra o número enquanto você estuda. Não escreva programas que dependam dele.
- Pôr `&` para "economizar memória" não ajuda: arrays já são compartilhados até a escrita, e referências dão trabalho.
- Um elemento que é referência continua compartilhado quando o array em volta é copiado.
- Veja o manual do PHP, "References Explained".
```

```notes
3 = "O gatilho da cópia adiada."
5 = "Passe por valor e deixe o motor compartilhar."
6 = "A única surpresa que vale guardar."
```

## elemento_dividido.php

```php
<?php

declare(strict_types=1);

$quartos = ["a" => "livre", "b" => "livre"];
$handle = &$quartos["a"];
$retrato = $quartos;
$quartos["a"] = "ocupado";
$quartos["b"] = "ocupado";
echo $retrato["a"], " ", $retrato["b"], "\n";
```

```output
ocupado livre
```

```notes
6 = "O elemento `a` agora é uma referência."
7 = "A cópia compartilha esse elemento."
```
