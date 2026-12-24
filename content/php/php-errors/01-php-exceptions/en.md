+++
title = "Exceptions"
npc = "Master Iara Quill"
hello = [
  "Something will go wrong. What matters is who hears about it.",
  "An exception is a message with a route. Learn the route.",
]
after = "Well done. Your failures now arrive where someone can act."

[techniques.php-catch-narrowest]
name = "Catch the narrowest type"
desc = "Name the failure you know how to handle and let the others travel up."

[techniques.php-keep-the-previous]
name = "Keep the cause with `$previous`"
desc = "A new exception that wraps another passes it on, so the root cause survives."

[techniques.php-finally-cleanup]
name = "`finally` for cleanup"
desc = "What must be released goes in `finally`, which runs on success and on failure."
+++

# Throwing and catching

- `throw` leaves the function at once and looks for a `catch`.
- The type after `catch` decides what is caught.

## ideia.md

```md
# Two families
- `Throwable` is what can be thrown. Under it sit `Exception` and `Error`.
- `Exception` is for failures the program expects, such as `RuntimeException` or `InvalidArgumentException`.
- `Error` is for faults in the code or the engine: `TypeError`, `ValueError`, `DivisionByZeroError`.
- `catch (X $e)` matches `X` and its subclasses. Blocks are tried from top to bottom.
- With no match, the process ends with "Uncaught", exit code 255 and a stack trace. See the manual, "Predefined Exceptions".
```

```notes
3 = "Most of your own failures come from this side."
6 = "In web code, the request dies here."
```

## refund.php

```php
<?php

declare(strict_types=1);

function refund(int $cents): string
{
    if ($cents <= 0) {
        throw new InvalidArgumentException("amount must be positive");
    }
    return "refunded $cents";
}

try {
    echo refund(500), "\n";
    echo refund(0), "\n";
    echo "not reached\n";
} catch (InvalidArgumentException $e) {
    echo "refused: ", $e->getMessage(), "\n";
}
```

```output
refunded 500
refused: amount must be positive
```

```notes
17 = "Only this kind of failure is handled here."
```

## engine.php

```php
<?php

declare(strict_types=1);

try {
    echo intdiv(10, 0), "\n";
} catch (DivisionByZeroError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}

function family(Throwable $e): string
{
    return $e instanceof Exception ? "exception" : "error";
}

echo family(new TypeError("x")), "\n";
echo family(new RuntimeException("y")), "\n";
```

```output
DivisionByZeroError: Division by zero
error
exception
```

```notes
13 = "An `Error` is not an `Exception`."
```

## uncaught.php

```php
<?php

declare(strict_types=1);

/** @param array<int, string> $users */
function lookup(array $users, int $id): string
{
    return $users[$id] ?? throw new RuntimeException("user $id not found");
}

echo "start\n";
echo lookup([1 => "ann"], 2), "\n";
echo "not reached\n";
```

```output
start
Fatal error: Uncaught RuntimeException: user 2 not found in uncaught.php:8
Stack trace:
#0 uncaught.php(12): lookup(Array, 2)
#1 {main}
  thrown in uncaught.php on line 8
```

```notes
8 = "`throw` is an expression, so it fits after `??`."
12 = "Nobody catches, so the script stops."
```

## import.php

{{quiz:c1-trap-1}}

# finally, several types and short forms

- `finally` always runs when the block is left.
- One `catch` can name several types.

## ideia.md

```md
# Leaving the block
- `finally` runs after the `try` or the `catch`, whether it left by the end, by `return` or by `throw`.
- A `return` inside `finally` replaces the value or the exception that was on the way out.
- `catch (A | B $e)` handles two types in the same way.
- `json_decode` with `JSON_THROW_ON_ERROR` throws `JsonException` on bad input.
- `catch (A)` with no variable is allowed when the object is not used (PHP 8.0).
- See the manual, "Exceptions", and the RFC "throw expression".
```

```notes
3 = "Avoid it: a failure can vanish."
```

## cleanup.php

```php
<?php

declare(strict_types=1);

function export(bool $fail): string
{
    echo "open\n";
    try {
        if ($fail) {
            throw new RuntimeException("disk full");
        }
        return "ok";
    } finally {
        echo "close\n";
    }
}

echo export(false), "\n";
try {
    echo export(true), "\n";
} catch (RuntimeException $e) {
    echo "failed: ", $e->getMessage(), "\n";
}
```

```output
open
close
ok
open
close
failed: disk full
```

```notes
13 = "Runs on both paths, before the result is printed."
```

## several.php

```php
<?php

declare(strict_types=1);

function convert(string $text): string
{
    if ($text === "") {
        throw new InvalidArgumentException("empty");
    }
    if (strlen($text) > 3) {
        throw new LengthException("too long");
    }
    return strtoupper($text);
}

foreach (["ok", "", "abcdef"] as $text) {
    try {
        echo convert($text), "\n";
    } catch (InvalidArgumentException | LengthException) {
        echo "skipped\n";
    }
}
```

```output
OK
skipped
skipped
```

```notes
19 = "Two types, one reaction, no variable."
```

## incident-lock.log

{{quiz:c2-incident-1}}

# Your own exceptions

- A module's exceptions share a base class.
- A named constructor gives each case a clear name and keeps the data.

## ideia.md

```md
# A small hierarchy
- Extend `RuntimeException` (or `Exception`) and give the class the name of the problem.
- A base class per module lets a caller catch "anything from orders" without catching everything.
- Extra properties carry data, so nobody parses the message.
- A named constructor such as `OrderNotFound::withId(42)` builds the message in one place.
- See the manual, "Extending Exceptions".
```

```notes
3 = "One level of base class is usually enough."
```

## orders.php

```php
<?php

declare(strict_types=1);

abstract class OrderError extends RuntimeException {}

final class OrderNotFound extends OrderError
{
    private function __construct(public readonly int $orderId, string $message)
    {
        parent::__construct($message);
    }

    public static function withId(int $id): self
    {
        return new self($id, "order $id not found");
    }
}

try {
    throw OrderNotFound::withId(42);
} catch (OrderError $e) {
    echo $e->getMessage(), "\n";
    if ($e instanceof OrderNotFound) {
        echo "id: ", $e->orderId, "\n";
    }
}
```

```output
order 42 not found
id: 42
```

```notes
22 = "The base catches every order failure."
14 = "The only way to build one."
```

## incident-rows.log

{{quiz:c3-incident-1}}

# Chaining and rethrowing

- A lower-level failure can be wrapped in a higher-level one.
- The third constructor argument keeps the original.

## ideia.md

```md
# Keeping the cause
- `new X($message, $code, $previous)` stores the exception that caused it.
- `getPrevious()` returns it, and the uncaught report prints the whole chain, the cause first.
- `throw $e;` rethrows the same object with its own trace.
- `getTraceAsString()` shows the calls that led to the failure, and `getLine()` gives a line number. See the manual, "Exceptions".
```

```notes
2 = "The code is an integer; `0` when unused."
```

## chain.php

```php
<?php

declare(strict_types=1);

function readRate(string $raw): float
{
    if (!is_numeric($raw)) {
        throw new UnexpectedValueException("rate is not a number: $raw");
    }
    return (float) $raw;
}

function loadRates(string $raw): float
{
    try {
        return readRate($raw);
    } catch (UnexpectedValueException $e) {
        throw new RuntimeException("cannot load rates", 0, $e);
    }
}

try {
    loadRates("abc");
} catch (RuntimeException $e) {
    echo $e->getMessage(), "\n";
    echo "because: ", $e->getPrevious()?->getMessage(), "\n";
}
```

```output
cannot load rates
because: rate is not a number: abc
```

```notes
18 = "The new message, with the old exception inside."
```

## report.php

```php
<?php

declare(strict_types=1);

try {
    try {
        throw new LogicException("bad state");
    } catch (LogicException $e) {
        throw new RuntimeException("job failed", 0, $e);
    }
} catch (RuntimeException $e) {
    for ($cause = $e; $cause !== null; $cause = $cause->getPrevious()) {
        echo get_class($cause), ": ", $cause->getMessage(), "\n";
    }
}
```

```output
RuntimeException: job failed
LogicException: bad state
```

```notes
12 = "Walks the chain from the outside in."
```

## incident-export.log

{{quiz:c4-incident-1}}

# Extra: cost and what not to catch

- An exception costs little until it is thrown.
- An `Error` usually means a bug to fix.

## ideia.md

```md
# When to reach for them
- A `try` block that does not throw costs almost nothing.
- Every exception is an object that carries a stack trace, too much machinery to end ordinary loops.
- A `TypeError` or an `ArgumentCountError` points at a bug. Fix the code instead of catching it.
- The one place that catches everything is the edge of the program, to record the failure and stop cleanly.
```

```notes
3 = "Data that is often missing is better as `null`."
```

## expected.php

```php
<?php

declare(strict_types=1);

/** @param array<string, int> $stock */
function lookFor(array $stock): void
{
    $found = $stock["pear"] ?? null;
    echo $found === null ? "no pear" : "has pear", "\n";
}

lookFor(["apple" => 3]);
try {
    new ReflectionFunction("strlen")->invoke();
} catch (ArgumentCountError $e) {
    echo "bug: ", get_class($e), "\n";
}
```

```output
no pear
bug: ArgumentCountError
```

```notes
8 = "An expected absence needs no exception."
16 = "Caught only to show the class."
```
