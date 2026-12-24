+++
title = "Error design at boundaries"
npc = "Master Selma Duarte"
hello = [
  "An error crosses your system. At each door it should change clothes.",
  "Say little to strangers, and everything to your log.",
]
after = "Good design. Each layer now hears only what it can use."

[techniques.php-domain-exception-at-boundary]
name = "Domain exceptions at the boundary"
desc = "A repository turns a driver failure into one the application names, and keeps the cause."

[techniques.php-no-internal-messages]
name = "Never leak internal messages"
desc = "The client gets a safe sentence and a status code; the details stay inside."

[techniques.php-log-once-with-context]
name = "Log with context, once"
desc = "One entry, at the place that handles the failure, with the ids needed to find it."
+++

# Domain and technical failures

- A domain failure is a rule of the business; a technical one comes from the machinery.
- A boundary translates the technical one into a name the application knows.

## ideia.md

```md
# Translate at the edge of a layer
- A domain failure ("insufficient balance") belongs to your rules. A technical failure ("connection lost") belongs to the tools.
- A repository is a boundary: callers should not need to know which database or driver it uses.
- Catch the driver's `PDOException` there and throw your own `OrderNotSaved`.
- Pass the original as `$previous`, so nothing is lost.
- See the manual, "Extending Exceptions".
```

```notes
3 = "Callers would break when the storage changes."
```

## repository.php

```php
<?php

declare(strict_types=1);

final class OrderNotSaved extends RuntimeException {}

final class OrderRepository
{
    public function save(int $id): void
    {
        try {
            $this->insert($id);
        } catch (PDOException $e) {
            throw new OrderNotSaved("order $id was not saved", 0, $e);
        }
    }

    private function insert(int $id): void
    {
        throw new PDOException("server has gone away");
    }
}

try {
    new OrderRepository()->save(42);
} catch (OrderNotSaved $e) {
    echo $e->getMessage(), "\n";
    echo "cause: ", $e->getPrevious()?->getMessage(), "\n";
}
```

```output
order 42 was not saved
cause: server has gone away
```

```notes
14 = "The driver's failure stops here."
28 = "The log can still read the cause."
```

## incident-storage.log

{{quiz:c1-incident-1}}

# Exceptions or result objects

- An expected outcome can be a value.
- `#[\NoDiscard]` warns when the value is ignored.

## ideia.md

```md
# Two ways to say no
- Throw when the caller cannot go on: the failure jumps to whoever handles it.
- Return a result when refusal is a normal answer that the caller must look at.
- A result class with `success()` and `failure()` makes both cases visible.
- `#[\NoDiscard]` (8.5) warns when the returned value is thrown away.
- A result that nobody checks is silent, which is why the attribute helps.
```

```notes
4 = "Named constructors, as with exceptions."
```

## result.php

```php
<?php

declare(strict_types=1);

final class Result
{
    private function __construct(public readonly bool $ok, public readonly string $text) {}

    public static function success(string $text): self
    {
        return new self(true, $text);
    }

    public static function failure(string $reason): self
    {
        return new self(false, $reason);
    }
}

function withdraw(int $balance, int $amount): Result
{
    if ($amount > $balance) {
        return Result::failure("insufficient balance");
    }
    return Result::success("new balance " . ($balance - $amount));
}

foreach ([30, 90] as $amount) {
    $result = withdraw(50, $amount);
    echo $result->ok ? "ok: " : "no: ", $result->text, "\n";
}
```

```output
ok: new balance 20
no: insufficient balance
```

```notes
23 = "A refusal is an ordinary return."
```

## ignored.php

```php
<?php

declare(strict_types=1);

#[\NoDiscard]
function charge(int $cents): bool
{
    return $cents < 1000;
}

function submit(callable $action): void
{
    $action(5000);
}

submit(charge(...));
echo "done\n";
```

```output
done
Warning: The return value of function charge() should either be used or intentionally ignored by casting it as (void) in ignored.php on line 13
```

```notes
13 = "The answer is dropped, so PHP warns."
```

# The HTTP edge

- One place maps exceptions to status codes.
- The client gets a safe message; details go to the log.

## ideia.md

```md
# What the client may hear
- At the edge, one handler turns each exception into a status code and a message.
- Known domain failures get their own code, such as 404 or 422.
- Anything else is a 500 with a fixed sentence.
- `getMessage()` of an unknown exception may name tables, hosts or file paths: do not send it.
- Write the details to the log, with an id that the client can quote.
```

```notes
4 = "A fixed sentence says nothing about the inside."
```

## edge.php

```php
<?php

declare(strict_types=1);

final class OrderNotFound extends RuntimeException {}
final class OutOfStock extends RuntimeException {}

function respond(Throwable $e): string
{
    return match (true) {
        $e instanceof OrderNotFound => "404 order not found",
        $e instanceof OutOfStock => "422 out of stock",
        default => "500 something went wrong",
    };
}

$failures = [
    new OrderNotFound("order 7"),
    new OutOfStock("sku 9"),
    new PDOException("relation \"orders_v2\" does not exist"),
];
foreach ($failures as $failure) {
    echo respond($failure), "\n";
}
```

```output
404 order not found
422 out of stock
500 something went wrong
```

```notes
13 = "Everything unknown gets the same sentence."
```

## show.php

{{quiz:c3-trap-1}}

# Logging with context

- PSR-3 gives loggers one interface.
- Context carries ids and the exception; log where the failure is handled.

## ideia.md

```md
# One useful entry
- PSR-3 defines `LoggerInterface`, with methods such as `error($message, $context)`.
- The message stays fixed; the values go in the context array, such as `['order' => 42]`.
- By convention the key `exception` holds the object, with its trace and cause.
- Log where the failure is handled. A layer that only rethrows should not log it too.
- The interface comes from `psr/log`; see PSR-3, "Logger Interface".
```

```notes
3 = "A fixed message can be searched and counted."
```

## logger.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Psr\Log\AbstractLogger;

final class MemoryLogger extends AbstractLogger
{
    /** @var list<string> */
    public array $lines = [];

    public function log($level, string|Stringable $message, array $context = []): void
    {
        $this->lines[] = "$level: $message order={$context['order']}";
    }
}

$logger = new MemoryLogger();
try {
    throw new RuntimeException("gateway timeout");
} catch (RuntimeException $e) {
    $logger->error("payment failed", ["order" => 42, "exception" => $e]);
}
echo $logger->lines[0], "\n";
echo count($logger->lines), " entry\n";
```

```output
error: payment failed order=42
1 entry
```

```notes
24 = "Logged once, by the code that handles it."
```

## incident-triple.log

{{quiz:c4-incident-1}}

# Extra: retries need idempotency

- Retry only what is safe to repeat.
- A timeout does not say whether the work was done.

## ideia.md

```md
# Before trying again
- A retry helps with a passing failure, such as a lost connection.
- After a timeout, the other side may have done the work and only the answer was lost.
- Repeat a charge only if it carries a key that lets the other side recognise it.
- Limit the attempts, and do not retry a refusal such as bad input.
- The core master `fin-idempotency` goes further into these keys.
```

```notes
4 = "The same key means the same operation."
```

## retry.php

```php
<?php

declare(strict_types=1);

final class Gateway
{
    /** @var array<string, bool> */
    private array $done = [];
    private int $calls = 0;
    public int $charged = 0;

    public function charge(string $key, int $cents): void
    {
        $this->calls++;
        if (!isset($this->done[$key])) {
            $this->done[$key] = true;
            $this->charged += $cents;
        }
        if ($this->calls === 1) {
            throw new RuntimeException("timeout");
        }
    }
}

$gateway = new Gateway();
for ($try = 1; $try <= 3; $try++) {
    try {
        $gateway->charge("order-42", 500);
        break;
    } catch (RuntimeException $e) {
        echo "attempt $try: ", $e->getMessage(), "\n";
    }
}
echo "charged: ", $gateway->charged, "\n";
```

```output
attempt 1: timeout
charged: 500
```

```notes
15 = "The second call finds the key and charges nothing."
```

## incident-charge.log

{{quiz:c5-incident-1}}
