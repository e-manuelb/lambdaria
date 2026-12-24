+++
title = "Iteradores, generators e SPL"
npc = "Mestra Ingrid Vale"
hello = [
  "Nem tudo precisa existir de uma vez.",
  "Aprenda a entregar um item por vez, só quando alguém pedir.",
]
after = "Isso. Você deixa os dados passarem sem guardar o rio inteiro."

[techniques.php-generator-for-large-input]
name = "Generators para entradas grandes"
desc = "Uma função com `yield` produz um valor por vez, sem montar o array inteiro na memória."

[techniques.php-yield-from-delegation]
name = "`yield from` para delegar"
desc = "`yield from` repassa todos os valores de outro gerador ou array, e devolve o retorno do gerador."

[techniques.php-priority-queue-scheduling]
name = "`SplPriorityQueue` para agendar"
desc = "Sai primeiro o item de maior prioridade, não o que chegou primeiro."
+++

# `foreach` em objetos

- Um objeto pode ser percorrido se for `Traversable`.
- Há duas formas de chegar lá.

## ideia.md

```md
# Iterator e IteratorAggregate
- `Iterator` pede cinco métodos: `rewind`, `valid`, `current`, `key` e `next`.
- O `foreach` chama `rewind` ao começar e `next` a cada volta, enquanto `valid` for `true`.
- `IteratorAggregate` pede só `getIterator`, que devolve um `Traversable`, muitas vezes um `ArrayIterator`.
- `Traversable` é a interface comum; não se implementa sozinha. `iterable` aceita array ou `Traversable`.
- Veja o manual do PHP, "Iterator" e "IteratorAggregate".
```

```notes
2 = "A ordem das chamadas."
3 = "O jeito curto, quando há um array dentro."
```

## contagem.php

```php
<?php

declare(strict_types=1);

/** @implements Iterator<int, int> */
final class Contagem implements Iterator
{
    private int $atual = 0;

    public function __construct(private int $inicio)
    {
    }

    public function rewind(): void { $this->atual = $this->inicio; }
    public function valid(): bool { return $this->atual > 0; }
    public function current(): int { return $this->atual; }
    public function key(): int { return $this->inicio - $this->atual; }
    public function next(): void { $this->atual--; }
}

foreach (new Contagem(3) as $k => $v) {
    echo "$k:$v ";
}
echo "\n";
```

```output
0:3 1:2 2:1 
```

```notes
14 = "Volta ao começo a cada `foreach`."
15 = "Diz quando parar."
```

## estante.php

```php
<?php

declare(strict_types=1);

/** @implements IteratorAggregate<int, string> */
final class Estante implements IteratorAggregate
{
    /** @param list<string> $livros */
    public function __construct(private array $livros)
    {
    }

    public function getIterator(): Iterator
    {
        return new ArrayIterator($this->livros);
    }
}

/** @param iterable<int, string> $x */
function conferir(iterable $x): void
{
    var_dump($x instanceof Traversable, is_array($x));
}

$estante = new Estante(["A", "B"]);
conferir($estante);
foreach ($estante as $livro) {
    echo $livro;
}
echo "\n";
```

```output
bool(true)
bool(false)
AB
```

```notes
15 = "O iterador pronto faz o resto."
```

# Generators

- Uma função com `yield` vira um gerador.
- O corpo só roda quando alguém pede o próximo valor.

## ideia.md

```md
# Produzir sob demanda
- Chamar a função não executa nada: devolve um objeto `Generator`, que é um `Iterator`.
- Cada `yield` entrega um valor e pausa; o laço retoma de onde parou.
- `yield $chave => $valor` entrega um par. Sem chave, o gerador numera como um array.
- Só o valor atual fica na memória, então ler um arquivo linha a linha não cresce com o arquivo.
- Um gerador roda uma vez: depois de avançar, não volta ao começo.
```

```notes
2 = "Nada roda ainda."
4 = "A memória acompanha o item, não a entrada."
```

## preguica.php

```php
<?php

declare(strict_types=1);

/** @return Generator<int, int> */
function numeros(): Generator
{
    foreach ([1, 2] as $n) {
        echo "produz $n\n";
        yield $n;
    }
}

foreach (numeros() as $n) {
    echo "usa $n\n";
}
```

```output
produz 1
usa 1
produz 2
usa 2
```

```notes
14 = "Produzir e usar se alternam."
```

## arquivo.php

```php
<?php

declare(strict_types=1);

/**
 * @param resource $arquivo
 * @return Generator<int, string>
 */
function linhas($arquivo): Generator
{
    while (($linha = fgets($arquivo)) !== false) {
        yield rtrim($linha);
    }
}

$arquivo = fopen("php://memory", "w+");
assert($arquivo !== false);
fwrite($arquivo, "um\ndois\n");
rewind($arquivo);
foreach (linhas($arquivo) as $texto) {
    echo strlen($texto), " ";
}
echo "\n";
```

```output
2 4 
```

```notes
11 = "Uma linha por vez."
```

## incident-export.log

{{quiz:c2-incident-1}}

## incident-report.log

{{quiz:c2-incident-2}}

# Delegar e coletar

- Um gerador pode repassar outro com `yield from`.
- Coletar tudo num array exige cuidado com as chaves.

## ideia.md

```md
# `yield from` e `iterator_to_array`
- `yield from $outro` entrega cada valor de `$outro`, um array ou um gerador.
- Um gerador pode terminar com `return $x`; o `yield from` avalia para esse `$x`.
- As chaves vêm do gerador delegado, e podem repetir as de antes.
- `iterator_to_array($g)` junta tudo num array; chaves repetidas se sobrescrevem.
- `iterator_to_array($g, preserve_keys: false)` ignora as chaves e faz uma lista.
- Veja o manual, "Generators" e "iterator_to_array".
```

```notes
2 = "O retorno volta para quem delegou."
```

## delegar.php

```php
<?php

declare(strict_types=1);

/** @return Generator<int, string, mixed, int> */
function entrada(): Generator
{
    yield "sopa";
    return 12;
}

/** @return Generator<int, string> */
function menu(): Generator
{
    $preco = yield from entrada();
    yield "total $preco";
}

foreach (menu() as $linha) {
    echo $linha, "\n";
}
```

```output
sopa
total 12
```

```notes
15 = "Repassa e recebe o retorno."
```

## coletar.php

```php
<?php

declare(strict_types=1);

/** @return Generator<string, int> */
function contas(): Generator
{
    yield "a" => 1;
    yield "b" => 2;
    yield "a" => 3;
}

echo json_encode(iterator_to_array(contas())), "\n";
echo json_encode(iterator_to_array(contas(), preserve_keys: false)), "\n";
```

```output
{"a":3,"b":2}
[1,2,3]
```

```notes
13 = "A segunda `a` apagou a primeira."
```

## turnos.php

{{quiz:c3-trap-1}}

# Estruturas da SPL

- A SPL traz filas, pilhas e outras estruturas prontas.
- Na maior parte do tempo, um array basta.

## ideia.md

```md
# Filas, pilhas e prioridade
- `SplQueue` sai na ordem de chegada (`enqueue`, `dequeue`). `SplStack` sai do último para o primeiro (`push`, `pop`).
- `SplPriorityQueue` usa `insert($item, $prioridade)`; sai a maior prioridade. Empates não têm ordem garantida.
- `SplObjectStorage` usa objetos como chaves. `SplFixedArray` tem tamanho fixo.
- `array_shift` numa fila grande renumera tudo; `SplQueue` não.
- Veja o manual, "SPL Data structures".
```

```notes
2 = "Maior número, primeiro a sair."
```

## fila.php

```php
<?php

declare(strict_types=1);

/** @var SplQueue<string> $fila */
$fila = new SplQueue();
$fila->enqueue("a");
$fila->enqueue("b");
echo $fila->dequeue(), count($fila), "\n";
```

```output
a1
```

```notes
9 = "Sai quem entrou primeiro."
```

## prioridade.php

```php
<?php

declare(strict_types=1);

/** @var SplPriorityQueue<int, string> $chamados */
$chamados = new SplPriorityQueue();
$chamados->insert("lâmpada", 1);
$chamados->insert("vazamento", 9);
$chamados->insert("porta", 4);
while (!$chamados->isEmpty()) {
    $nome = $chamados->extract();
    if (is_string($nome)) {
        echo $nome, " ";
    }
}
echo "\n";
```

```output
vazamento porta lâmpada 
```

```notes
10 = "`extract` tira o de maior prioridade."
```

## incident-jobs.log

{{quiz:c4-incident-1}}

# Extra: enviar valores para dentro

- O gerador também recebe valores.
- É a base das corrotinas anteriores às Fibers.

## ideia.md

```md
# `send`
- `yield` é uma expressão: `$recebido = yield $valor;`.
- `$g->send($x)` faz o `yield` parado avaliar para `$x` e roda até o próximo, cujo valor devolve.
- Antes do primeiro `send`, o gerador já roda até o primeiro `yield`.
- Laços de eventos já foram feitos assim; hoje usam Fibers.
```

```notes
2 = "Entra um valor, sai o próximo."
```

## conversa.php

```php
<?php

declare(strict_types=1);

/** @return Generator<int, string, string, void> */
function atendente(): Generator
{
    $nome = yield "quem?";
    yield "oi $nome";
}

$conversa = atendente();
echo $conversa->current(), "\n";
echo $conversa->send("Lu"), "\n";
```

```output
quem?
oi Lu
```

```notes
14 = "`Lu` vira o valor do primeiro `yield`."
```
