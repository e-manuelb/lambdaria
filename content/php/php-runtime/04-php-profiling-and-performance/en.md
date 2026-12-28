+++
title = "Profiling and performance"
npc = "Master Teodoro Prumo"
hello = [
  "Before you move a single brick, show me where the wall is leaning.",
  "I count first: how many times, how many trips. The clock comes later.",
]
after = "Now you measure before you touch anything, and you know which number to believe."

[techniques.php-count-queries-per-request]
name = "Count the queries of a request"
desc = "Count how many trips to the database one request makes, and keep that number from growing with the data."

[techniques.php-profile-before-optimizing]
name = "Profile before optimizing"
desc = "Measure where a real request spends its time, in a setup like production, before changing code."

[techniques.php-optimize-the-autoloader]
name = "Optimized autoloader in production"
desc = "Build Composer's class map at deploy time so that classes are found without searching the folders."
+++

# Measure first

- Time on a laptop changes from run to run; a count does not.
- The number of queries of a request is easy to count.

## idea.md

```md
# Count the work
- Guessing at the slow part is often wrong: measure before changing code.
- Counting work is steady: queries per request, calls, rows read.
- A wrapper around PDO, or the database's own log, gives the number of queries.
- Try with much more data than a developer database has.
```

## counting.php

```php
<?php

declare(strict_types=1);

final class CountingDb
{
    public int $queries = 0;

    public function __construct(private PDO $pdo) {}

    /** @return list<mixed> */
    public function column(string $sql, int ...$params): array
    {
        $this->queries++;
        $statement = $this->pdo->prepare($sql);
        $statement->execute($params);

        return array_values($statement->fetchAll(PDO::FETCH_COLUMN));
    }
}

$pdo = new PDO('sqlite::memory:');
$pdo->exec('CREATE TABLE books (author INTEGER, title TEXT)');
$pdo->exec("INSERT INTO books VALUES (1, 'Tides'), (2, 'Salt'), (3, 'Reef')");
$db = new CountingDb($pdo);

foreach ($db->column('SELECT author FROM books') as $author) {
    $db->column('SELECT title FROM books WHERE author = ?', (int) $author);
}
echo "queries: {$db->queries}\n";
```

```output
queries: 4
```

```notes
14 = "Every call to the database passes through here."
27 = "One query for the list, then one for each author."
```

## incident-catalogue.log

{{quiz:c1-incident-1}}

# Reading a profile

- A profiler records which functions ran, how often and for how long.
- Inclusive and exclusive time answer different questions.

## idea.md

```md
# Who spends the time
- Xdebug, SPX and Blackfire are profilers for PHP.
- Inclusive time counts the function and everything it calls; exclusive time only its own code.
- A function with high inclusive and low exclusive time is slow because of what it calls.
- The number of calls matters as much as the time of one call.
- A profiler changes the timing it measures: keep its overhead in mind.
- See the Xdebug docs, "Profiling".
```

## profile.txt

```text
function              calls   inclusive ms   exclusive ms
handleRequest             1            180              4
  buildMenu               1             30             30
  renderList              1            146             11
    formatPrice         900            135            135
```

```notes
1 = "A shortened profile, with made-up numbers."
5 = "Most of the time of `renderList` is spent in this function."
```

## incident-laptop.log

{{quiz:c2-incident-1}}

# Common gains

- Ask the database once for what a page needs.
- Some gains are settings of the deploy.

## idea.md

```md
# The usual places
- A query inside a loop (N+1) is replaced by one query for all the rows.
- A value computed several times in one request can be kept in a property of an object.
- `composer dump-autoload --optimize` writes a map from class to file.
- With `--classmap-authoritative`, a class that is not in the map is not searched for.
- PHP keeps resolved file paths in the realpath cache (`realpath_cache_size`).
- Collect pieces in an array and join them with `implode`: no stray separators.
- See the Composer docs, "Autoloader optimization", and the PHP manual, "Description of core php.ini directives", entry `realpath_cache_size`.
```

## names.php

```php
<?php

declare(strict_types=1);

$names = [];
foreach (['ana', 'bo', 'cy'] as $guest) {
    $names[] = ucfirst($guest);
}
echo implode(', ', $names), "\n";
```

```output
Ana, Bo, Cy
```

```notes
9 = "The separator goes only between the items."
```

## deploy.sh

```bash
composer dump-autoload --optimize
composer dump-autoload --classmap-authoritative
```

```notes
1 = "Builds the class map."
2 = "Also stops looking outside the map."
```

## incident-class.log

{{quiz:c3-incident-1}}

# Between requests

- Under FPM, PHP memory ends with the request.
- What must outlive it goes to the client or to a cache server.

## idea.md

```md
# Outside the process
- A static variable or property lasts one request under FPM.
- HTTP caching lets the browser or a proxy keep a response: `Cache-Control` says who may keep it and for how long.
- `private` means only the visitor's own browser; `public` also allows shared caches.
- With an `ETag`, the client asks again, and a `304` without a body means its copy is still good.
- A cache server such as Redis is shared by all processes and all servers.
- Compare: the core masters on caching strategies and on logs, metrics and traces.
```

## etag.php

```php
<?php

declare(strict_types=1);

function respond(string $body, ?string $ifNoneMatch): string
{
    $etag = '"' . hash('crc32b', $body) . '"';

    return $ifNoneMatch === $etag ? '304 (no body)' : "200 $etag";
}

$first = respond('menu: soup', null);
echo $first, "\n";
echo respond('menu: soup', substr($first, 4)), "\n";
echo respond('menu: pie', substr($first, 4)), "\n";
```

```output
200 "f63a1a77"
304 (no body)
200 "c5fd5538"
```

```notes
7 = "The tag is derived from the content."
9 = "Same tag: nothing to send again."
```

## Bestsellers.php

{{quiz:c4-trap-1}}

# Extra: honest benchmarks

- A tiny loop can measure something other than the program.
- Repeat, compare and write down the setup.

## idea.md

```md
# Small measurements
- A loop that repeats one input may only measure a cache that is already warm.
- One run is a sample; times vary from run to run.
- Measure with the same PHP, settings and data as production.
- Command line runs have OPcache off unless it is switched on.
```

## bench.php

```php
<?php

declare(strict_types=1);

$loads = 0;
$cache = [];
for ($i = 0; $i < 1000; $i++) {
    $cache['eur'] ??= ++$loads;
}
echo "calls: 1000, real loads: $loads\n";
```

```output
calls: 1000, real loads: 1
```

```notes
8 = "Only the first turn does the real work."
```
