+++
title = "Processos"
npc = "Mestra Ana"
hello = ["Vamos dividir o trabalho."]
after = "Agora o trabalho é dividido."
+++

# Fibers e processos

- Uma fiber pausa; um fork é outro processo.

## fiber.php

```php
<?php

declare(strict_types=1);

$fiber = new Fiber(function (string $first): string {
    $second = Fiber::suspend($first . ' paused');
    echo $second, PHP_EOL;

    return 'finished';
});

echo $fiber->start('fiber'), PHP_EOL;
$fiber->resume('resumed');
echo $fiber->getReturn(), PHP_EOL;
```

```output
fiber paused
resumed
finished
```

## fork.php

```php
<?php

declare(strict_types=1);

$pid = pcntl_fork();
if ($pid === -1) {
    exit(1);
}
if ($pid === 0) {
    echo 'child works', PHP_EOL;
    exit(0);
}

pcntl_waitpid($pid, $status);
echo 'parent saw exit code ', (int) pcntl_wexitstatus((int) $status), PHP_EOL;
```

```output
child works
parent saw exit code 0
```
