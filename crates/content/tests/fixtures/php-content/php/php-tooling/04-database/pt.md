+++
title = "Banco"
npc = "Mestra Ana"
hello = ["Vamos gravar pedidos."]
after = "Agora os pedidos ficam gravados."
+++

# PostgreSQL com PDO

- Cada exemplo recebe um banco novo.

## orders.php

```php
<?php

declare(strict_types=1);

$pdo = new PDO(
    (string) getenv('DATABASE_URL'),
    (string) getenv('DB_USER'),
    (string) getenv('DB_PASSWORD'),
);
$pdo->exec('CREATE TABLE orders (id SERIAL PRIMARY KEY, cents INTEGER NOT NULL)');
$insert = $pdo->prepare('INSERT INTO orders (cents) VALUES (?)');
foreach ([150, 275] as $cents) {
    $insert->execute([$cents]);
}

$total = $pdo->query('SELECT SUM(cents) FROM orders');
echo $total === false ? 'no result' : $total->fetchColumn(), PHP_EOL;
```

```output
425
```
