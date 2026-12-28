+++
title = "Memória e coletor de lixo"
npc = "Mestra Clotilde Ralo"
hello = [
  "Aqui nada fica na bancada por esquecimento: o que ninguém segura vai embora na hora.",
  "O problema é o que alguém ainda segura sem saber.",
]
after = "Agora você sabe quem segura cada coisa, e o que fazer quando a bancada enche."

[techniques.php-release-cycles-explicitly]
name = "Liberar na hora certa"
desc = "O que precisa ser solto em um momento certo é liberado por uma chamada explícita, não pelo destrutor."

[techniques.php-write-as-you-read]
name = "Entregar enquanto lê"
desc = "Processar e escrever um item por vez, sem montar o resultado inteiro na memória."

[techniques.php-drop-state-between-jobs]
name = "Não acumular entre jobs"
desc = "Num worker, o que vive mais que o job tem limite ou é solto quando ele acaba."
+++

# Contagem de referências

- Cada objeto sabe quantos o seguram.
- Quando a conta chega a zero, ele é destruído na hora.

## ideia.md

```md
# Quem segura
- O PHP conta as referências de strings, arrays e objetos (o refcount).
- Cada variável, propriedade ou item de array que aponta para um objeto o segura.
- `unset` remove um desses nomes; não apaga o objeto se outro ainda o segura.
- Quando ninguém mais segura, o objeto é destruído ali mesmo, e `__destruct` roda.
- Veja o manual do PHP, "Reference Counting Basics".
- Compare: em Rust, `Drop` e `Rc` seguem ideias parecidas, no mestre `rust-smart-pointers`.
```

## contagem.php

```php
<?php

declare(strict_types=1);

final class Bancada
{
    public function __destruct()
    {
        echo "bancada desmontada\n";
    }
}

$primeira = new Bancada();
$segunda = $primeira;

unset($primeira);
echo "um nome removido\n";

unset($segunda);
echo "fim\n";
```

```output
um nome removido
bancada desmontada
fim
```

```notes
14 = "Dois nomes, um só objeto."
19 = "O último nome sai, e o destrutor roda já aqui."
```

# Ciclos

- Dois objetos que se seguram nunca chegam a zero.
- O coletor de ciclos procura por eles de tempos em tempos.

## ideia.md

```md
# O nó
- Se A aponta para B e B aponta para A, os dois continuam contados mesmo sem nenhuma variável de fora.
- O coletor roda sozinho quando acumula muitos candidatos (o primeiro limite é 10.000), não no momento do `unset`.
- `gc_collect_cycles` o executa agora e devolve quantos itens coletou.
- `gc_status` informa, entre outros, `runs` (execuções) e `collected` (itens coletados).
- Veja o manual do PHP, "Garbage Collection", "Collecting Cycles" e "gc_status".
```

## ciclo.php

```php
<?php

declare(strict_types=1);

final class Elo
{
    public ?Elo $outro = null;
}

$ida = new Elo();
$volta = new Elo();
$ida->outro = $volta;
$volta->outro = $ida;
unset($ida, $volta);

echo gc_collect_cycles(), "\n";
echo gc_status()['runs'], ' ', gc_status()['collected'], "\n";
```

```output
2
1 2
```

```notes
14 = "Sem variáveis, mas cada um ainda segura o outro."
16 = "Os dois objetos saem agora."
```

## incidente-trava.log

{{quiz:c2-incident-1}}

# O teto: memory_limit

- `memory_limit` é o teto de um script.
- Um gerador entrega um item por vez, sem guardar a lista.

## ideia.md

```md
# O teto
- Quando um script pede mais que `memory_limit`, o PHP para com um erro fatal.
- O padrão é `128M`; cada script em execução tem a sua conta.
- Um array guarda todos os itens ao mesmo tempo.
- Um gerador produz o próximo item só quando pedido (ilha das coleções).
- Veja o manual do PHP, "Description of core php.ini directives", entrada `memory_limit`.
```

## estouro.php

```php
<?php

declare(strict_types=1);

echo "antes\n";
$paginas = str_repeat('x', 30_000_000);
echo "depois\n";
```

```output
antes
Fatal error: Allowed memory size of 16777216 bytes exhausted (tried to allocate N bytes) in estouro.php on line 6
Stack trace:
#0 estouro.php(6): str_repeat('x', 30000000)
#1 {main}
```

```notes
6 = "Uma string de 30 MB não cabe num teto de 16 MB."
```

## gerador.php

```php
<?php

declare(strict_types=1);

/** @return Generator<int, int> */
function quadrados(int $ate): Generator
{
    for ($n = 1; $n <= $ate; $n++) {
        yield $n * $n;
    }
}

$soma = 0;
foreach (quadrados(1_000_000) as $quadrado) {
    $soma += $quadrado;
}
echo $soma, "\n";
```

```output
333333833333500000
```

```notes
9 = "Só existe um número de cada vez."
```

## incidente-csv.log

{{quiz:c3-incident-1}}

# Vazamentos em workers

- No fim de um pedido, a memória do script é devolvida.
- Num processo que não termina, o que se acumula fica.

## ideia.md

```md
# O que sobrevive ao job
- Um worker de fila roda muitos jobs no mesmo processo.
- Propriedades `static`, singletons e listas de listeners vivem enquanto o processo viver.
- Se cada job acrescenta algo a um deles, a memória só cresce.
- Uma entrada de `WeakMap` não segura o objeto que é a sua chave: some quando ele some.
- Um cache por texto ou número precisa de um limite próprio.
```

## memoria_do_worker.php

```php
<?php

declare(strict_types=1);

final class Pedido {}

final class Resumos
{
    /** @var array<string, string> */
    public static array $porTexto = [];
}

/** @var WeakMap<Pedido, string> $porObjeto */
$porObjeto = new WeakMap();

for ($numero = 1; $numero <= 3; $numero++) {
    $pedido = new Pedido();
    Resumos::$porTexto["pedido-$numero"] = 'ok';
    $porObjeto[$pedido] = 'ok';
}
unset($pedido);

echo count(Resumos::$porTexto), ' ', count($porObjeto), "\n";
```

```output
3 0
```

```notes
18 = "A lista estática guarda as três chaves para sempre."
19 = "Cada entrada sai junto com o seu pedido."
```

## EnviarRecibo.php

{{quiz:c4-trap-1}}

## incidente-fila.log

{{quiz:c4-incident-1}}

# Extra: medir a memória

- Ferramentas de perfil mostram quem aloca.
- `memory_get_usage` serve para investigar, não para a saída do programa.

## ideia.md

```md
# A balança
- `memory_get_usage` diz quanto o script ocupa agora; `memory_get_peak_usage`, o máximo que já ocupou.
- Os números mudam com a versão e a máquina: compare antes e depois, não decore valores.
- Ferramentas como o profiler do Xdebug e o SPX ajudam a ver onde a memória é gasta.
- Instale-as fora de produção, ou com muito cuidado: elas custam tempo e memória.
```

## medir.php

```php
<?php

declare(strict_types=1);

$antes = memory_get_usage();
$lista = range(1, 100_000);
$custo = memory_get_usage() - $antes;

var_export($custo > 1_000_000);
echo "\n", count($lista), "\n";
```

```output
true
100000
```

```notes
7 = "A diferença é o que interessa."
```
