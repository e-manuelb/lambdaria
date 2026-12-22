+++
title = "Database"
npc = "Master Ana"
hello = ["Let us store orders."]
after = "Now the orders are stored."
+++

# PostgreSQL with PDO

- Each example gets a fresh database.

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
