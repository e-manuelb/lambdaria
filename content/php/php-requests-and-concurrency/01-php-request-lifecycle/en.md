+++
title = "The request lifecycle"
npc = "Master Hollis Wren"
hello = [
  "Every visitor finds my desk empty, and leaves it empty.",
  "If you want to remember someone, write it down somewhere else.",
]
after = "Good. Now you know what each request can count on: nothing."

[techniques.php-nothing-survives-request]
name = "Nothing survives the request"
desc = "Whatever must last between requests goes to a store outside the script."

[techniques.php-one-request-object]
name = "One request object"
desc = "The superglobals are read once, at the entry, and the rest of the code gets an object."

[techniques.php-headers-before-output]
name = "Headers before output"
desc = "Status and headers are set before the first byte of the body leaves."
+++

# Every request starts clean

- Under PHP-FPM, memory is built for one request and thrown away with it.
- What must last lives outside the script.

## ideia.md

```md
# Shared nothing
- A request builds its variables, objects and `static` values from zero.
- When the response is done, PHP discards all of it.
- Settings changed while it runs, with `ini_set` or `date_default_timezone_set`, are undone too.
- The next request cannot see them, even in the same worker process.
- What must last goes to a store: a database, a cache server or a file.
- In return, a request cannot leave a broken object for the next one.
- Compare Lambdaria's Rust: its server stays running and keeps room state in memory (`crates/server/src/room.rs`, ADR 010), the opposite model.
```

```panel
kind = "flow"
title = "One request"
steps = [
  "request arrives",
  "memory is empty",
  "script runs",
  "response leaves",
  "memory is discarded",
]
```

## two_requests.php

```php
<?php

declare(strict_types=1);

final class Store
{
    public int $total = 0;
}

function handle(Store $store): string
{
    $seen = [];
    $seen[] = "visit";
    $store->total++;

    return "in memory " . count($seen) . ", in the store {$store->total}";
}

$store = new Store();
echo handle($store), "\n";
echo handle($store), "\n";
```

```output
in memory 1, in the store 1
in memory 1, in the store 2
```

```notes
12 = "The list is born empty in each call, as memory does in each request."
19 = "The object stands for a database, which lives outside the request."
```

## catalog.php

{{quiz:c1-trap-1}}

# Who runs your script

- The web server hands each request to a PHP-FPM worker.
- A worker serves one request at a time.

## ideia.md

```md
# The pool
- The web server does not run PHP: it passes the request to PHP-FPM over FastCGI.
- FPM keeps a pool of worker processes. `PHP_SAPI` then says `fpm-fcgi`.
- Each worker serves one request at a time, from start to end.
- `getmypid()` gives the process number (PID) of whoever is running the script.
- `pm.max_children` caps the workers; extra requests wait in a queue.
- Concurrency here means many processes side by side.
- See the PHP manual, "FastCGI Process Manager (FPM)" and "Server API".
```

```panel
kind = "flow"
title = "From browser to worker"
steps = [
  "browser",
  "web server",
  "PHP-FPM",
  "a free worker",
  "response",
]
```

## pool.php

```php
<?php

declare(strict_types=1);

$free = [1 => 0, 2 => 0];
$costs = ["home" => 1, "export" => 6, "cart" => 1, "search" => 1];

foreach ($costs as $page => $cost) {
    $worker = $free[1] <= $free[2] ? 1 : 2;
    $start = $free[$worker];
    $free[$worker] = $start + $cost;
    echo "$page: worker $worker, from $start to {$free[$worker]}\n";
}
```

```output
home: worker 1, from 0 to 1
export: worker 2, from 0 to 6
cart: worker 1, from 1 to 2
search: worker 1, from 2 to 3
```

```notes
9 = "The request takes the worker that gets free first."
11 = "The worker stays taken until the request ends."
```

## incident-timeouts.log

{{quiz:c2-incident-1}}

# Input and output

- Superglobals are read once, into an object.
- Headers can only change while no output has been sent.

## ideia.md

```md
# In and out
- `$_GET`, `$_POST` and `$_SERVER` are superglobals, readable from anywhere.
- Read them once, at the entry, into a request object, and pass the object on.
- A raw body, such as JSON, comes from `php://input`; `$_POST` holds form fields.
- Headers go out before the body. Once output is sent, `header()` only warns.
- `ob_start()` holds output in a buffer, so headers can still be set.
- `ob_get_contents()` reads the buffer and `ob_get_length()` gives its size.
- `ob_get_clean()` returns the text and discards the buffer; `ob_get_flush()` returns it and sends it.
- See the PHP manual, "Predefined Variables", "Output Control" and "header".
```

## request.php

```php
<?php

declare(strict_types=1);

final readonly class Request
{
    public function __construct(public string $method, public string $page) {}

    /**
     * @param array<mixed> $server
     * @param array<mixed> $query
     */
    public static function from(array $server, array $query): self
    {
        $method = $server['REQUEST_METHOD'] ?? null;
        $page = $query['page'] ?? null;

        return new self(
            is_string($method) ? $method : 'GET',
            is_string($page) ? $page : '1',
        );
    }
}

$_SERVER['REQUEST_METHOD'] = 'GET';
$_GET = ['page' => '3'];
$request = Request::from($_SERVER, $_GET);
echo "{$request->method} page {$request->page}\n";
```

```output
GET page 3
```

```notes
15 = "Missing or odd input gets a default here, in one place."
25 = "A CLI script has no web request, so the example fills the arrays itself."
```

## headers.php

```php
<?php

declare(strict_types=1);

function state(): string
{
    return headers_sent() ? "sent" : "not sent";
}

ob_start();
echo "Menu\n";
$held = state();
ob_end_flush();
$flushed = state();
echo "buffered: $held\n";
echo "flushed: $flushed\n";
header("X-Trace: 1");
```

```output
Menu
buffered: not sent
flushed: sent
Warning: Cannot modify header information - headers already sent by (output started at headers.php:13) in headers.php on line 17
```

```notes
12 = "The text is still in the buffer, so nothing left yet."
17 = "Too late: the warning names the file and line where output started."
```

## incident-redirect.log

{{quiz:c3-incident-1}}

# What survives between requests

- OPcache keeps compiled code, not your values.
- Data lasts in a database, a cache server or a file.

## ideia.md

```md
# What stays
- OPcache keeps compiled scripts in shared memory, to skip compiling again.
- A database or a cache server serves every worker and every machine.
- A file on disk lasts, but only its own machine sees it.
- A PHP variable is never on this list.
- A persistent PDO connection stays open inside one worker, for that worker alone.
```

## visits.php

```php
<?php

declare(strict_types=1);

function visit(string $file): int
{
    $count = is_file($file) ? (int) file_get_contents($file) : 0;
    file_put_contents($file, (string) ($count + 1));

    return $count + 1;
}

$file = __DIR__ . "/visits.txt";
echo visit($file), "\n";
echo visit($file), "\n";
```

```output
1
2
```

```notes
7 = "The number comes from disk, not from memory."
8 = "Two workers at once could lose a visit; the last master of the island fixes that."
```

## incident-connections.log

{{quiz:c4-incident-1}}

# Extra: servers that stay alive

- Some application servers boot once and serve many requests.
- Then memory does survive, and must be reset with care.

## ideia.md

```md
# Booted once
- FrankenPHP worker mode, RoadRunner and Laravel Octane keep PHP running.
- The application boots once, then a loop takes one request after another.
- This saves the boot time on every request.
- The price: objects, statics and globals reach the following requests.
- Data of one request must be created inside the loop, or reset after it.
```

## worker.php

```php
<?php

declare(strict_types=1);

final class Basket
{
    /** @var list<string> */
    public array $items = [];
}

$basket = new Basket();
foreach (["Ana" => "bread", "Bia" => "milk"] as $client => $item) {
    $basket->items[] = $item;
    echo "$client: ", implode(", ", $basket->items), "\n";
}
```

```output
Ana: bread
Bia: bread, milk
```

```notes
11 = "Created outside the loop, so it lives across the two requests."
14 = "Bia is shown Ana's bread."
```
