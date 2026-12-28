+++
title = "Fakes, stubs and mocks"
npc = "Master Lucinda Mirror"
hello = [
  "On my stage nobody drinks real poison. The cup is painted, and the scene still works.",
  "Choose your stand-in with care: a bad one rehearses a play that will never be shown.",
]
after = "Now you know who may stand in for whom, and what the rehearsal can never tell you."

[techniques.php-fake-behind-interface]
name = "A fake behind a small interface"
desc = "The code depends on a short contract, and the test hands in a simple stand-in."

[techniques.php-stub-queries-mock-commands]
name = "Stubs for queries, mocks for commands"
desc = "Answer what the code asks; expect only the calls that are the point of the test."

[techniques.php-injected-clock]
name = "An injected clock"
desc = "The code asks an object for the time, and the test sets it."
+++

# A seam in the code

- A test can replace only what is passed in.
- A small interface makes a simple stand-in possible.

## ideia.md

```md
# The stage door
- A seam is a place where the test can put something else in without editing the code under test.
- Receive collaborators in the constructor, typed as small interfaces that name only what is used.
- A fake is a working, simpler implementation written by hand, such as a repository kept in an array.
- The same idea in Lambdaria's Rust: the fake `FakeGitHub` in `crates/server/tests/support/github.rs`.
```

## ShelfTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

interface Books
{
    public function title(int $id): ?string;
}

final class InMemoryBooks implements Books
{
    /** @param array<int, string> $titles */
    public function __construct(private array $titles) {}

    public function title(int $id): ?string
    {
        return $this->titles[$id] ?? null;
    }
}

final class Shelf
{
    public function __construct(private Books $books) {}

    public function label(int $id): string
    {
        return $this->books->title($id) ?? 'unknown book';
    }
}

final class ShelfTest extends TestCase
{
    #[Test]
    public function namesAMissingBook(): void
    {
        $shelf = new Shelf(new InMemoryBooks([1 => 'Vidas Secas']));

        self::assertSame('unknown book', $shelf->label(2));
    }
}
```

```output
PHPUnit 13.5.4 by Sebastian Bergmann and contributors.

Runtime:       PHP 8.5.14

.                                                                   1 / 1 (100%)

Time: 00:00, Memory: 22.00 MB

OK (1 test, 1 assertion)
```

```notes
28 = "The class asks for the interface, so the array version fits."
```

# Stubs and mocks

- PHPUnit can build stand-ins from an interface.
- A stub answers; a mock also checks the calls.

## ideia.md

```md
# Lines and cues
- `createStub(X::class)` returns an object that answers with what you set using `willReturn`.
- `createMock(X::class)` adds expectations: `expects($this->once())`, or `never()`, then `method` and `with`.
- A query returns data; a command changes something outside, like sending a letter.
- Every expected call ties the test to how the code works, not only to what it does.
- See the PHPUnit manual, "Test Doubles".
```

## ReminderTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

interface Debts
{
    public function owed(string $member): int;
}

interface Mail
{
    public function send(string $to, string $text): void;
}

final class Reminder
{
    public function __construct(private Debts $debts, private Mail $mail) {}

    public function run(string $member): void
    {
        $amount = $this->debts->owed($member);
        if ($amount > 0) {
            $this->mail->send($member, "you owe $amount");
        }
    }
}

final class ReminderTest extends TestCase
{
    #[Test]
    public function writesToAMemberWhoOwes(): void
    {
        $debts = $this->createStub(Debts::class);
        $debts->method('owed')->willReturn(30);
        $mail = $this->createMock(Mail::class);
        $mail->expects($this->once())->method('send')->with('ana', 'you owe 30');

        new Reminder($debts, $mail)->run('ana');
    }
}
```

```output
PHPUnit 13.5.4 by Sebastian Bergmann and contributors.

Runtime:       PHP 8.5.14

.                                                                   1 / 1 (100%)

Time: 00:00, Memory: 22.00 MB

OK (1 test, 3 assertions)
```

```notes
39 = "The query is only answered."
41 = "The command is what the test is about."
```

## CheckoutTest.php

{{quiz:c2-trap-1}}

## incident-refactor.log

{{quiz:c2-incident-1}}

# Time you can set

- Code that reads the real clock changes its mind every second.
- Ask an object for the time instead.

## ideia.md

```md
# The stage clock
- PSR-20, Clock, has one method: `ClockInterface::now()` returns a `DateTimeImmutable`.
- The application passes a clock that reads the machine; a test passes a frozen one.
- Chance works the same way: a `Randomizer` with a seeded engine repeats its sequence.
```

## frozen_clock.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Psr\Clock\ClockInterface;

final class FrozenClock implements ClockInterface
{
    public function __construct(private DateTimeImmutable $instant) {}

    public function now(): DateTimeImmutable
    {
        return $this->instant;
    }
}

function greeting(ClockInterface $clock): string
{
    return (int) $clock->now()->format('G') < 12 ? 'good morning' : 'good afternoon';
}

echo greeting(new FrozenClock(new DateTimeImmutable('2026-03-01 09:00'))), "\n";
echo greeting(new FrozenClock(new DateTimeImmutable('2026-03-01 12:00'))), "\n";
```

```output
good morning
good afternoon
```

```notes
25 = "Noon is asked for directly, with no waiting."
```

## seeded_draw.php

```php
<?php

declare(strict_types=1);

use Random\Engine\Mt19937;
use Random\Randomizer;

function draw(Randomizer $chance): string
{
    return implode(' ', [$chance->getInt(1, 6), $chance->getInt(1, 6), $chance->getInt(1, 6)]);
}

$first = draw(new Randomizer(new Mt19937(2026)));
$again = draw(new Randomizer(new Mt19937(2026)));

var_dump($first === $again);
```

```output
bool(true)
```

```notes
14 = "The same seed gives the same three numbers."
```

## incident-midnight.log

{{quiz:c3-incident-1}}

# Handlers and repositories

- A handler is called like any object.
- SQL is tested against a database, not a fake.

## ideia.md

```md
# A small rehearsal room
- Build a PSR-7 request, call `handle` and assert the status and body: no server needed.
- `(string) $response->getBody()` reads the whole body from the start.
- A repository holds SQL, so run it: SQLite in memory gives each test a new database.
- SQLite and PostgreSQL differ. Keep some tests on the engine of production.
```

## HealthTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Nyholm\Psr7\Factory\Psr17Factory;
use Psr\Http\Message\ResponseInterface;
use Psr\Http\Message\ServerRequestInterface;
use Psr\Http\Server\RequestHandlerInterface;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

final class Health implements RequestHandlerInterface
{
    public function handle(ServerRequestInterface $request): ResponseInterface
    {
        $response = new Psr17Factory()->createResponse(200);
        $response->getBody()->write('up');
        return $response;
    }
}

final class HealthTest extends TestCase
{
    #[Test]
    public function answersThatItIsUp(): void
    {
        $request = new Psr17Factory()->createServerRequest('GET', '/health');

        $response = new Health()->handle($request);

        self::assertSame('up', (string) $response->getBody());
    }
}
```

```output
PHPUnit 13.5.4 by Sebastian Bergmann and contributors.

Runtime:       PHP 8.5.14

.                                                                   1 / 1 (100%)

Time: 00:00.001, Memory: 22.00 MB

OK (1 test, 1 assertion)
```

```notes
31 = "No port and no web server."
```

## CitiesTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

final class Cities
{
    public function __construct(private PDO $db) {}

    public function add(string $name): void
    {
        $this->db->prepare('INSERT INTO cities (name) VALUES (?)')->execute([$name]);
    }

    public function count(): int
    {
        $result = $this->db->query('SELECT count(*) FROM cities');
        return $result === false ? 0 : (int) $result->fetchColumn();
    }
}

final class CitiesTest extends TestCase
{
    #[Test]
    public function storesACity(): void
    {
        $db = new PDO('sqlite::memory:');
        $db->exec('CREATE TABLE cities (name TEXT NOT NULL)');
        $cities = new Cities($db);

        $cities->add('Crato');

        self::assertSame(1, $cities->count());
    }
}
```

```output
PHPUnit 13.5.4 by Sebastian Bergmann and contributors.

Runtime:       PHP 8.5.14

.                                                                   1 / 1 (100%)

Time: 00:00.001, Memory: 22.00 MB

OK (1 test, 1 assertion)
```

```notes
31 = "The database exists only while this connection does."
```

## incident-column.log

{{quiz:c4-incident-1}}

# Extra: one contract, two actors

- A fake is only useful while it behaves like the real one.
- Contract tests keep them honest.

## ideia.md

```md
# The understudy
- A contract test is written against the interface, in an abstract test class.
- Each implementation gets a concrete subclass that only says how to build it.
- PHPUnit runs the inherited tests once for every subclass.
- In Lambdaria's Rust, see the test helpers in `crates/server/tests/it/ws.rs`, shared by several tests.
```

## ArraySeatsTest.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

interface Seats
{
    public function take(string $seat): bool;
}

final class ArraySeats implements Seats
{
    /** @var array<string, true> */
    private array $taken = [];

    public function take(string $seat): bool
    {
        $free = !isset($this->taken[$seat]);
        $this->taken[$seat] = true;
        return $free;
    }
}

abstract class SeatsContract extends TestCase
{
    abstract protected function seats(): Seats;

    #[Test]
    public function aSeatIsTakenOnce(): void
    {
        $seats = $this->seats();

        self::assertTrue($seats->take('12A'));
        self::assertFalse($seats->take('12A'));
    }
}

final class ArraySeatsTest extends SeatsContract
{
    protected function seats(): Seats
    {
        return new ArraySeats();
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
42 = "A database version would add one more subclass like this one."
```
