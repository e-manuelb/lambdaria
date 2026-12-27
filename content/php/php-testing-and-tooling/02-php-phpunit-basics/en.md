+++
title = "Unit tests with PHPUnit"
npc = "Master Silas Gauge"
hello = [
  "I do not ask whether the scale works. I put a known weight on it.",
  "One weight, one reading, written down where anyone can repeat it.",
]
after = "Now you can put a known weight on your own code, and read what the needle says."

[techniques.php-one-behaviour-per-test]
name = "One behaviour per test"
desc = "A test says one thing about the code, so its name tells what broke."

[techniques.php-named-data-cases]
name = "Data providers with named cases"
desc = "The same check runs over a table of cases, each one with a name."

[techniques.php-fresh-fixture]
name = "A fresh fixture per test"
desc = "Every test builds what it uses, so the order of the tests does not matter."
+++

# A first test

- A test is a method that runs code and asserts what came out.
- PHPUnit finds the tests and reports the result.

## ideia.md

```md
# The known weight
- A test class extends `TestCase`. A public method is a test when it has `#[Test]` or its name starts with `test`.
- `assertSame` compares with `===`, the strict comparison.
- `assertEquals` compares loosely, much as `==` does.
- Keep one behaviour in each test.
- See the PHPUnit manual, "Writing Tests for PHPUnit" and "Assertions".
```

## PriceTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

function totalCents(int $unit, int $quantity): int
{
    return $unit * $quantity;
}

final class PriceTest extends TestCase
{
    #[Test]
    public function twoItemsCostTwiceTheUnit(): void
    {
        self::assertSame(700, totalCents(350, 2));
    }

    #[Test]
    public function noItemsCostNothing(): void
    {
        self::assertSame(0, totalCents(350, 0));
    }
}
```

```output
PHPUnit 13.5.4 by Sebastian Bergmann and contributors.

Runtime:       PHP 8.5.14

..                                                                  2 / 2 (100%)

Time: 00:00, Memory: 22.00 MB

OK (2 tests, 2 assertions)
```

```notes
23 = "Expected first, actual second."
```

## BoxCountTest.php

{{quiz:c1-trap-1}}

# Red on purpose

- A failing report says what was expected and what came.
- A thrown exception can be the expected behaviour.

## ideia.md

```md
# Reading the needle
- In a diff, `-` marks the expected value and `+` the actual one.
- A failed assertion counts as a failure; an unexpected exception counts as an error.
- `$this->expectException(...)` and `expectExceptionMessage` are declared before the call that throws.
- The message check passes when the text contains the given part.
```

## LabelTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

/** @return array{city: string, zone: int} */
function label(string $city, int $zone): array
{
    return ['city' => strtoupper($city), 'zone' => $zone];
}

final class LabelTest extends TestCase
{
    #[Test]
    public function keepsTheCityAsTyped(): void
    {
        self::assertSame(['city' => 'Natal', 'zone' => 4], label('Natal', 4));
    }
}
```

```output
PHPUnit 13.5.4 by Sebastian Bergmann and contributors.

Runtime:       PHP 8.5.14

F                                                                   1 / 1 (100%)

Time: 00:00, Memory: 22.00 MB

There was 1 failure:

1) LabelTest::keepsTheCityAsTyped
Failed asserting that two arrays are identical.
--- Expected
+++ Actual
@@ @@
 Array &0 [
-    'city' => 'Natal',
+    'city' => 'NATAL',
     'zone' => 4,
 ]

LabelTest.php:21

FAILURES!
Tests: 1, Assertions: 1, Failures: 1.
```

```notes
20 = "This test is wrong about the code, or the code is wrong: the diff shows which value differs."
```

## SeatTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

function seat(int $number): string
{
    if ($number < 1) {
        throw new InvalidArgumentException("seat $number does not exist");
    }
    return "seat $number";
}

final class SeatTest extends TestCase
{
    #[Test]
    public function refusesSeatZero(): void
    {
        $this->expectException(InvalidArgumentException::class);
        $this->expectExceptionMessage('does not exist');
        seat(0);
    }
}
```

```output
PHPUnit 13.5.4 by Sebastian Bergmann and contributors.

Runtime:       PHP 8.5.14

.                                                                   1 / 1 (100%)

Time: 00:00, Memory: 22.00 MB

OK (1 test, 2 assertions)
```

```notes
25 = "The expectation is in place before the call."
```

## incident-booking.log

{{quiz:c2-incident-1}}

# A table of cases

- One test method can run once per case.
- Names turn the report into sentences.

## ideia.md

```md
# Many weights, one scale
- `#[DataProvider('name')]` takes the cases from a `public static` method; each entry holds the arguments of one run.
- A string key names the case, and the report shows it.
- `#[TestWith([...])]` writes a case right above the method.
- Each case counts as one test. `--testdox` prints the names as sentences.
- Pick cases on both sides of every boundary.
- See the PHPUnit manual, "Data Providers".
```

## ShippingTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

function shipping(int $grams): int
{
    return $grams <= 500 ? 9 : 15;
}

final class ShippingTest extends TestCase
{
    /** @return array<string, array{int, int}> */
    public static function weights(): array
    {
        return [
            'a letter' => [20, 9],
            'exactly the limit' => [500, 9],
            'one gram over' => [501, 15],
        ];
    }

    #[Test]
    #[DataProvider('weights')]
    public function chargesByWeight(int $grams, int $price): void
    {
        self::assertSame($price, shipping($grams));
    }
}
```

```output
PHPUnit 13.5.4 by Sebastian Bergmann and contributors.

Runtime:       PHP 8.5.14

...                                                                 3 / 3 (100%)

Time: 00:00, Memory: 22.00 MB

Shipping
 ✔ Charges by weight with data set "a letter"
 ✔ Charges by weight with data set "exactly the limit"
 ✔ Charges by weight with data set "one gram over"

OK (3 tests, 3 assertions)
```

```notes
25 = "The limit itself has a case of its own."
```

## incident-discount.log

{{quiz:c3-incident-1}}

# Each test starts clean

- State that survives a test leaks into the next one.
- Build the fixture again for every test.

## ideia.md

```md
# A clean bench
- PHPUnit creates a new object of the test class for each test, and calls `setUp` before it.
- `setUpBeforeClass` runs once for the whole class.
- Static properties and globals survive from one test to the next.
- A test must not need another to have run first.
- `--filter text` runs only the tests whose names match.
- See the PHPUnit manual, "Fixtures" and "The Command-Line Test Runner".
```

## QueueTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

final class QueueTest extends TestCase
{
    /** @var list<string> */
    private array $queue = [];

    protected function setUp(): void
    {
        $this->queue = ['Ana'];
    }

    #[Test]
    public function newArrivalsGoToTheEnd(): void
    {
        $this->queue[] = 'Bia';
        self::assertSame(['Ana', 'Bia'], $this->queue);
    }

    #[Test]
    public function startsWithOnePerson(): void
    {
        self::assertCount(1, $this->queue);
    }
}
```

```output
PHPUnit 13.5.4 by Sebastian Bergmann and contributors.

Runtime:       PHP 8.5.14

..                                                                  2 / 2 (100%)

Time: 00:00, Memory: 22.00 MB

OK (2 tests, 2 assertions)
```

```notes
15 = "Runs before each test, so the second test never sees Bia."
```

## incident-suite.log

{{quiz:c4-incident-1}}

# Extra: how good are the tests?

- Coverage says what ran.
- Mutation testing asks whether a change would be noticed.

## ideia.md

```md
# Testing the scale
- Coverage lists the lines that ran during the tests. PHPUnit needs an extension such as PCOV or Xdebug to measure it.
- A line can run without any assertion looking at its effect.
- Mutation testing changes the code on purpose, for instance a comparison, and runs the tests again.
- A change that no test notices points at a missing case.
- In Lambdaria's Rust, the `#[test]` functions in `crates/shared/src/progress.rs` do this job; see the master `testing`.
```

## by_hand.php

```php
<?php

declare(strict_types=1);

$original = fn (int $age): bool => $age >= 18;
$mutant = fn (int $age): bool => $age > 18;

foreach ([10, 30] as $age) {
    echo $age, $original($age) === $mutant($age) ? " same" : " differs", "\n";
}
```

```output
10 same
30 same
```

```notes
9 = "These two ages cannot tell the versions apart, so tests built on them would not notice the change."
```
