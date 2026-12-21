+++
title = "Hello"
npc = "Master Peter"
hello = ["Let us run PHP."]
after = "Now you run PHP."
+++

# Programs in PHP

- Each example runs on the pinned PHP.

## hello.php

```php
<?php

declare(strict_types=1);

$name = 'Lambdaria';
printf("Hello, %s!\n", $name);
printf("%d letters\n", strlen($name));
```

```output
Hello, Lambdaria!
9 letters
```

## type_error.php

```php
<?php

declare(strict_types=1);

function total(int $cents): int
{
    return $cents * 2;
}

echo total(150), PHP_EOL;
echo total('150'), PHP_EOL;
```

```output
300
Fatal error: Uncaught TypeError: total(): Argument #1 ($cents) must be of type int, string given, called in type_error.php on line 11 and defined in type_error.php:5
Stack trace:
#0 type_error.php(11): total('150')
#1 {main}
  thrown in type_error.php on line 5
```

## warning.php

```php
<?php

declare(strict_types=1);

$prices = ['sword' => 1500];

echo count($prices), PHP_EOL;
echo $prices['shield'] ?? 'none', PHP_EOL;
echo $prices['shield'], PHP_EOL;
echo 'done', PHP_EOL;
```

```output
1
nobody

done
Warning: Undefined array key "shield" in warning.php on line 9
```

## parse.php

```php
<?php

declare(strict_types=1);

function broken(): void
{
    echo (1 + 2;
}
```

```output
Parse error: syntax error, unexpected token ";" in parse.php on line 7
Errors parsing parse.php
```
