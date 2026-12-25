+++
title = "Fibers e o event loop"
npc = "Mestre Corvin Lathe"
hello = [
  "Eu cuido de muitas tarefas com duas mãos, uma de cada vez.",
  "O truque é cada uma saber a hora de soltar.",
]
after = "Você viu: ninguém toma a vez. Ela precisa ser cedida."

[techniques.php-never-block-in-fiber]
name = "Nunca bloqueie dentro de uma fiber"
desc = "Espera-se suspendendo, para as outras fibers continuarem rodando."
+++

# Uma função que pausa

- Uma `Fiber` se suspende e é retomada depois.
- Valores viajam nos dois sentidos.

## ideia.md

```md
# Iniciar, suspender, retomar
- Uma `Fiber` envolve uma função que pode pausar no meio (PHP 8.1).
- `start()` a executa até ela suspender ou retornar.
- `Fiber::suspend($valor)` devolve o controle e um valor a quem chamou.
- `resume($valor)` a continua; esse valor é o que `suspend` devolve lá dentro.
- `throw($excecao)` a continua lançando a exceção onde ela suspendeu, então os blocos `finally` rodam.
- `getReturn()` lê o resultado quando `isTerminated()` é verdadeiro.
- Só uma fiber roda por vez: fiber não é thread.
- Veja o manual do PHP, "Fibers", e a RFC "Fibers".
```

## passagem.php

```php
<?php

declare(strict_types=1);

$fiber = new Fiber(function (string $nome): string {
    echo "fiber: olá, $nome\n";
    $resposta = Fiber::suspend("qual mesa?");
    echo "fiber: mesa $resposta\n";

    return "servido";
});

$pergunta = $fiber->start("Lia");
echo "main: $pergunta\n";
$fiber->resume("7");
echo "main: ", $fiber->getReturn(), "\n";
```

```output
fiber: olá, Lia
main: qual mesa?
fiber: mesa 7
main: servido
```

```notes
7 = "A função para aqui até alguém retomá-la."
13 = "O valor de `suspend` chega a quem chamou."
```

## incidente-pendentes.log

{{quiz:c1-incident-1}}

# Um escalonador à mão

- Uma fila de fibers atendidas em turnos é um escalonador mínimo.
- Cada tarefa decide onde cede a vez.

## ideia.md

```md
# Em rodízio
- Pegue a primeira fiber da fila, inicie ou retome.
- Se ela suspendeu, devolva-a ao fim da fila; se terminou, descarte.
- O escalonamento é cooperativo: nada interrompe uma fiber em execução.
- Uma tarefa que nunca suspende fica com a vez até retornar.
```

## escalonador.php

```php
<?php

declare(strict_types=1);

/** @return Fiber<void, void, void, void> */
function tarefa(string $nome, int $passos): Fiber
{
    return new Fiber(function () use ($nome, $passos): void {
        for ($passo = 1; $passo <= $passos; $passo++) {
            echo "$nome $passo\n";
            Fiber::suspend();
        }
    });
}

$fila = [tarefa("pão", 3), tarefa("sopa", 2)];
while ($fila !== []) {
    $fiber = array_shift($fila);
    $fiber->isStarted() ? $fiber->resume() : $fiber->start();
    if (!$fiber->isTerminated()) {
        $fila[] = $fiber;
    }
}
```

```output
pão 1
sopa 1
pão 2
sopa 2
pão 3
```

```notes
11 = "Cada passo termina cedendo a vez."
20 = "Só as fibers inacabadas voltam para a fila."
```

# O event loop

- O Revolt chama os seus callbacks quando chega a vez deles.
- Uma suspension estaciona a fiber atual até um callback retomá-la.

## ideia.md

```md
# Revolt
- Um event loop espera timers e streams e chama o callback que venceu.
- `EventLoop::queue` roda um callback antes de o loop seguir para qualquer outra coisa.
- `EventLoop::defer` roda o callback na próxima volta do loop.
- `EventLoop::delay` roda depois de alguns segundos.
- `EventLoop::repeat` roda a cada intervalo, até `EventLoop::cancel` receber o id dele.
- `EventLoop::run()` trabalha até não sobrar nada a fazer.
- `EventLoop::getSuspension()` deixa o código atual esperar um callback.
- Veja a documentação do Revolt, "Event Loop".
- Compare com `async` e `.await` no Tokio: o mestre de Rust "Async e await" e `crates/server/src/ws.rs` do Lambdaria.
```

## laco.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Revolt\EventLoop;

EventLoop::delay(0.02, function (): void {
    echo "atrasado\n";
});
EventLoop::defer(function (): void {
    echo "adiado\n";
});
EventLoop::queue(function (): void {
    echo "enfileirado\n";
});

echo "registrado\n";
EventLoop::run();
```

```output
registrado
enfileirado
adiado
atrasado
```

```notes
20 = "Nada roda antes de o script chegar ao `run`."
9 = "A ordem vem do tipo de callback, não da ordem de registro."
```

## suspensao.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Revolt\EventLoop;

$suspensao = EventLoop::getSuspension();
EventLoop::delay(0.01, function () use ($suspensao): void {
    $suspensao->resume("pronto");
});

echo "esperando\n";
$valor = $suspensao->suspend();
echo "chegou: $valor\n";
```

```output
esperando
chegou: pronto
```

```notes
15 = "`suspend` roda o loop até o timer retomar este código."
```

## incidente-lembrete.log

{{quiz:c3-incident-1}}

# Uma chamada para todas

- O loop e os callbacks dividem uma só thread.
- O que não devolve a vez atrasa todo mundo.

## ideia.md

```md
# Bloqueio
- O controle só muda quando o código em execução retorna ou suspende.
- Uma função que espera um arquivo, a rede ou o banco não faz nenhum dos dois.
- Um cálculo longo também não.
- Enquanto isso dura, timers vencidos e conexões prontas esperam.
- Código assíncrono pede sem esperar: streams não bloqueantes, `EventLoop::onReadable` e uma suspension.
```

## bloqueio.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Revolt\EventLoop;

EventLoop::defer(function (): void {
    echo "soma: início\n";
    $soma = 0;
    for ($i = 1; $i <= 3_000_000; $i++) {
        $soma += $i;
    }
    echo "soma: $soma\n";
});
EventLoop::delay(0.001, function (): void {
    echo "timer: vence em 1 ms\n";
});
EventLoop::run();
```

```output
soma: início
soma: 4500001500000
timer: vence em 1 ms
```

```notes
12 = "Nenhum ponto deste laço devolve a vez."
17 = "O timer só roda depois da soma, leve o tempo que levar."
```

## servidor.php

{{quiz:c4-trap-1}}

## incidente-chat.log

{{quiz:c4-incident-1}}

# Extra: bibliotecas assíncronas

- AMPHP e ReactPHP oferecem clientes e servidores assíncronos.
- Esperar ao mesmo tempo é o que economiza tempo.

## ideia.md

```md
# Acima do loop
- O AMPHP se apoia no Revolt: clientes HTTP e de banco que suspendem enquanto esperam.
- O ReactPHP tem um event loop próprio e é baseado em promises.
- Uma biblioteca só ajuda se o I/O passar por ela.
- Propostas de async nativo no PHP estão em discussão.
```

## juntos.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Revolt\EventLoop;

foreach (["lento" => 0.2, "rápido" => 0.01] as $nome => $segundos) {
    EventLoop::queue(function () use ($nome, $segundos): void {
        $suspensao = EventLoop::getSuspension();
        echo "$nome: pedido\n";
        EventLoop::delay($segundos, function () use ($suspensao): void {
            $suspensao->resume();
        });
        $suspensao->suspend();
        echo "$nome: respondido\n";
    });
}
EventLoop::run();
```

```output
lento: pedido
rápido: pedido
rápido: respondido
lento: respondido
```

```notes
16 = "Cada callback espera na própria fiber."
12 = "Os dois pedidos saem antes de qualquer resposta."
```
