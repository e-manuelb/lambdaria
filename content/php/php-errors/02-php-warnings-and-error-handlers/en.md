+++
title = "Warnings, notices and error handlers"
npc = "Master Otto Brask"
hello = [
  "A warning does not stop the script. That is exactly the danger.",
  "Read what PHP tells you, and decide who else may read it.",
]
after = "Good. Nothing fails quietly on your watch now."

[techniques.php-warnings-as-exceptions]
name = "Turn warnings into exceptions"
desc = "An error handler throws `ErrorException`, so a warning cannot be walked past."

[techniques.php-no-silence-operator]
name = "No `@` in production code"
desc = "Check the result and handle the failure instead of hiding the message."

[techniques.php-display-errors-off]
name = "`display_errors` off in production"
desc = "Details go to the log, never to the person using the site."

[techniques.php-global-exception-handler]
name = "A global exception handler as the last net"
desc = "Whatever nobody caught is recorded in one place and answered politely."
+++

# The older layer

- Warnings, notices and deprecations report and then continue.
- The value you get back may be `null` or `false`.

## ideia.md

```md
# Messages that do not stop
- Besides exceptions, PHP has an older layer of messages with levels such as `E_WARNING` and `E_NOTICE`.
- A warning, notice or deprecation is printed and the next line runs.
- Reading a missing array key warns and gives `null`.
- A `Fatal error` is the other kind: it ends the script.
- The runner of these examples sends the messages to the error stream and lists them after the normal output. See the manual, "Errors".
```

```notes
4 = "The result keeps being used as if nothing happened."
```

## missing.php

```php
<?php

declare(strict_types=1);

/** @param array<string, int> $prices */
function total(array $prices): int
{
    return $prices["pear"] + 2;
}

echo "before\n";
echo "total: ", total(["apple" => 3]), "\n";
```

```output
before
total: 2
Warning: Undefined array key "pear" in missing.php on line 8
```

```notes
8 = "Warning, then `null + 2`."
```

## list.php

```php
<?php

declare(strict_types=1);

function label(mixed $value): string
{
    return "tags: " . $value;
}

echo label(["new", "sale"]), "\n";
echo "done\n";
```

```output
tags: Array
done
Warning: Array to string conversion in list.php on line 7
```

```notes
7 = "An array used as text warns and becomes the word `Array`."
```

## incident-invoice.log

{{quiz:c1-incident-1}}

# Settings

- `error_reporting` picks the levels; `display_errors` and `log_errors` pick the destination.
- Production shows nothing and logs everything.

## ideia.md

```md
# Where the message goes
- `error_reporting` is the set of levels PHP reports. `E_ALL` is the usual value, in every environment.
- `display_errors` writes messages into the output. Keep it on while developing, off in production.
- `log_errors` writes them to the log named by `error_log`. Keep it on in production.
- A setting can be changed for one run with `php -d name=value`.
- `error_get_last()` returns the last message even when it is not shown. See the manual, "Error Handling and Logging".
```

```notes
3 = "In production: `display_errors=Off` and `log_errors=On`."
```

## quiet.php

```php
<?php

declare(strict_types=1);

/** @param list<string> $cart */
function first(array $cart): mixed
{
    return $cart[0];
}

echo "first: ", var_export(first([]), true), "\n";
echo "display_errors=", ini_get("display_errors"), "\n";
echo error_get_last()["message"] ?? "none", "\n";
```

```output
first: NULL
display_errors=0
Undefined array key 0
```

```notes
8 = "Still a warning, only not shown."
```

## mute.php

```php
<?php

declare(strict_types=1);

/** @param list<string> $cart */
function first(array $cart): mixed
{
    return $cart[0];
}

echo "reported: ", error_reporting(), "\n";
echo "first: ", var_export(first([]), true), "\n";
echo "kept going\n";
```

```output
reported: 0
first: NULL
kept going
```

```notes
8 = "`0` reports nothing, so the warning is not printed."
```

## incident-page.log

{{quiz:c2-incident-1}}

# Handlers

- `set_error_handler` receives warnings; it can turn them into exceptions.
- `set_exception_handler` receives what nobody caught.

## ideia.md

```md
# Two hooks
- `set_error_handler` is called for warnings, notices and deprecations with level, message, file and line.
- Throwing `ErrorException` from it makes a warning behave like any exception.
- `set_exception_handler` runs when an exception reaches the top; afterwards the script ends.
- It is a last net to log and answer, not a way to continue.
- See the manual, "set_error_handler" and "ErrorException".
```

```notes
3 = "`getSeverity()` keeps the level."
```

## handler.php

```php
<?php

declare(strict_types=1);

set_error_handler(function (int $level, string $message, string $file, int $line): never {
    throw new ErrorException($message, 0, $level, $file, $line);
});

/** @param array<string, int> $prices */
function show(array $prices): void
{
    echo $prices["pear"], "\n";
}

try {
    show([]);
} catch (ErrorException $e) {
    echo "caught: ", $e->getMessage(), "\n";
    var_dump($e->getSeverity() === E_WARNING);
}
```

```output
caught: Undefined array key "pear"
bool(true)
```

```notes
6 = "The message becomes an exception."
```

## lastnet.php

```php
<?php

declare(strict_types=1);

set_exception_handler(function (Throwable $e): void {
    echo "last net: ", $e->getMessage(), "\n";
});

echo "start\n";
throw new RuntimeException("boom");
```

```output
start
last net: boom
```

```notes
5 = "Takes any `Throwable`, so `Error` too."
```

# Silence and fatal errors

- `@` hides the message, not the failure.
- A fatal error cannot be caught, but shutdown code still runs.

## ideia.md

```md
# What hides and what ends
- `@` in front of an expression suppresses its diagnostics. The call fails just as before, often returning `false`.
- Without the message, nobody learns why it failed. See the manual, "Error Control Operators".
- A fatal error, such as running out of memory, is not a `Throwable`: no `catch` sees it.
- Since PHP 8.5 its report carries a stack trace.
- A function registered with `register_shutdown_function` still runs and can read `error_get_last()`.
```

```notes
5 = "Named in the RFC \"Error Backtraces v2\"."
```

## silence.php

```php
<?php

declare(strict_types=1);

$text = @file_get_contents(__DIR__ . "/missing.conf");

var_dump($text);
echo "still running\n";
```

```output
bool(false)
still running
```

```notes
5 = "No warning at all, and `$text` is not a string."
```

## lastwords.php

```php
<?php

declare(strict_types=1);

register_shutdown_function(function (): void {
    $error = error_get_last();
    if ($error !== null && $error["type"] === E_ERROR) {
        echo "last words: fatal on line ", $error["line"], "\n";
    }
});

function build(int $size): string
{
    return str_repeat("x", $size);
}

echo "start\n";
echo strlen(build(200_000_000)), "\n";
echo "never\n";
```

```output
start
last words: fatal on line 14
Fatal error: Allowed memory size of 134217728 bytes exhausted (tried to allocate 200003584 bytes) in lastwords.php on line 14
Stack trace:
#0 lastwords.php(14): str_repeat('x', 200000000)
#1 {main}
```

```notes
18 = "Asks for more than `memory_limit` allows."
```

## load.php

{{quiz:c4-trap-1}}

## incident-worker.log

{{quiz:c4-incident-1}}

# Extra: deprecations as a plan

- A deprecation is a warning about the next major version.
- Read them now, while the code still runs.

## ideia.md

```md
# A to-do list from the engine
- A deprecation says that something will change or be removed. What is deprecated in 8.5 may be an error in 9.
- `#[\Deprecated]` (8.4) gives your own functions the same message.
- Log deprecations and clear them a few at a time, before the upgrade.
- Silencing the level only postpones the work.
```

```notes
4 = "A handler can count them per file."
```

## old.php

```php
<?php

declare(strict_types=1);

/** @param list<int> $values */
#[\Deprecated(message: "use total() instead", since: "2.0")]
function sum(array $values): int
{
    return array_sum($values);
}

echo sum([1, 2]), "\n";
echo "done\n";
```

```output
3
done
Deprecated: Function sum() is deprecated since 2.0, use total() instead in old.php on line 12
```

```notes
6 = "Marks the function; callers are warned."
```
