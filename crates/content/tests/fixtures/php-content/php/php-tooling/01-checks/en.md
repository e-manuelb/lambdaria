+++
title = "Checks"
npc = "Master Ana"
hello = ["Let us check the code."]
after = "Now the code is checked."
+++

# Tests and analysis

- PHPUnit tests and PHPStan reads the types.

## finding.php

```php
<?php

declare(strict_types=1);

function half(int $cents): int
{
    return $cents > 0 ? intdiv($cents, 2) : null;
}

echo half(150), PHP_EOL;
```

```output
 ------ -----------------------------------------------------------------
  Line   finding.php
 ------ -----------------------------------------------------------------
  7      Function half() should return int but returns int<0, max>|null.
         🪪  return.type
 ------ -----------------------------------------------------------------


 [ERROR] Found 1 error
```

## PriceTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use PHPUnit\Framework\TestCase;

final class Price
{
    public function __construct(private readonly int $cents) {}

    public function double(): int
    {
        return $this->cents * 2;
    }
}

final class PriceTest extends TestCase
{
    public function testDoubles(): void
    {
        self::assertSame(300, new Price(150)->double());
    }

    public function testKeepsCents(): void
    {
        self::assertSame(150, new Price(150)->double());
    }
}
```

```output
PHPUnit 13.5.4 by Sebastian Bergmann and contributors.

Runtime:       PHP 8.5.14

.F                                                                  2 / 2 (100%)

Time: 00:00, Memory: 22.00 MB

There was 1 failure:

1) PriceTest::testKeepsCents
Failed asserting that 300 is identical to 150.

PriceTest.php:28

FAILURES!
Tests: 2, Assertions: 2, Failures: 1.
```
