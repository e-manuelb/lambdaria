+++
title = "Memory and garbage collection"
npc = "Master Clotilde Ralo"
hello = [
  "Nothing stays on this bench by oversight: what nobody holds leaves at once.",
  "The trouble is what someone still holds without knowing.",
]
after = "Now you know who holds each thing, and what to do when the bench fills up."

[techniques.php-release-cycles-explicitly]
name = "Release at the right moment"
desc = "What must be let go at a certain moment is released by an explicit call, not by the destructor."

[techniques.php-write-as-you-read]
name = "Deliver while reading"
desc = "Process and write one item at a time, without building the whole result in memory."

[techniques.php-drop-state-between-jobs]
name = "Do not pile up between jobs"
desc = "In a worker, whatever outlives a job has a limit or is dropped when the job ends."
+++

# Reference counting

- Each object knows how many hold it.
- When the count reaches zero, it is destroyed at once.

## idea.md

```md
# Who holds it
- PHP counts the references of strings, arrays and objects (the refcount).
- Each variable, property or array item that points at an object holds it.
- `unset` removes one of those names; it does not erase the object while another holds it.
- When nothing holds it any more, the object is destroyed right there, and `__destruct` runs.
- See the PHP manual, "Reference Counting Basics".
- Compare: in Rust, `Drop` and `Rc` follow similar ideas, in the master `rust-smart-pointers`.
```

## counting.php

```php
<?php

declare(strict_types=1);

final class Bench
{
    public function __destruct()
    {
        echo "bench taken down\n";
    }
}

$first = new Bench();
$second = $first;

unset($first);
echo "one name removed\n";

unset($second);
echo "end\n";
```

```output
one name removed
bench taken down
end
```

```notes
14 = "Two names, one object."
19 = "The last name leaves, and the destructor runs right here."
```

# Cycles

- Two objects that hold each other never reach zero.
- The cycle collector looks for them from time to time.

## idea.md

```md
# The knot
- If A points at B and B points at A, both stay counted even with no variable outside.
- The collector runs by itself when many candidates pile up (the first threshold is 10,000), not at the moment of the `unset`.
- `gc_collect_cycles` runs it now and returns how many items it collected.
- `gc_status` reports, among others, `runs` and `collected`.
- See the PHP manual, "Garbage Collection", "Collecting Cycles" and "gc_status".
```

## cycle.php

```php
<?php

declare(strict_types=1);

final class Link
{
    public ?Link $other = null;
}

$outward = new Link();
$back = new Link();
$outward->other = $back;
$back->other = $outward;
unset($outward, $back);

echo gc_collect_cycles(), "\n";
echo gc_status()['runs'], ' ', gc_status()['collected'], "\n";
```

```output
2
1 2
```

```notes
14 = "No variables, yet each still holds the other."
16 = "Both objects leave now."
```

## incident-lock.log

{{quiz:c2-incident-1}}

# The ceiling: memory_limit

- `memory_limit` is the ceiling of one script.
- A generator hands out one item at a time, without keeping the list.

## idea.md

```md
# The ceiling
- When a script asks for more than `memory_limit`, PHP stops with a fatal error.
- The default is `128M`; each running script has its own count.
- An array keeps all its items at the same time.
- A generator produces the next item only when asked (the collections island).
- See the PHP manual, "Description of core php.ini directives", entry `memory_limit`.
```

## overflow.php

```php
<?php

declare(strict_types=1);

echo "before\n";
$pages = str_repeat('x', 30_000_000);
echo "after\n";
```

```output
before
Fatal error: Allowed memory size of 16777216 bytes exhausted (tried to allocate N bytes) in overflow.php on line 6
Stack trace:
#0 overflow.php(6): str_repeat('x', 30000000)
#1 {main}
```

```notes
6 = "A 30 MB string does not fit under a 16 MB ceiling."
```

## generator.php

```php
<?php

declare(strict_types=1);

/** @return Generator<int, int> */
function squares(int $upTo): Generator
{
    for ($n = 1; $n <= $upTo; $n++) {
        yield $n * $n;
    }
}

$sum = 0;
foreach (squares(1_000_000) as $square) {
    $sum += $square;
}
echo $sum, "\n";
```

```output
333333833333500000
```

```notes
9 = "Only one number exists at a time."
```

## incident-csv.log

{{quiz:c3-incident-1}}

# Leaks in workers

- At the end of a request, the memory of the script is given back.
- In a process that does not end, what piles up stays.

## idea.md

```md
# What outlives the job
- A queue worker runs many jobs in the same process.
- `static` properties, singletons and listener lists live as long as the process does.
- If each job adds something to one of them, memory only grows.
- An entry of a `WeakMap` does not hold the object that is its key: it leaves when the object leaves.
- A cache keyed by text or number needs a limit of its own.
```

## worker_memory.php

```php
<?php

declare(strict_types=1);

final class Order {}

final class Summaries
{
    /** @var array<string, string> */
    public static array $byText = [];
}

/** @var WeakMap<Order, string> $byObject */
$byObject = new WeakMap();

for ($number = 1; $number <= 3; $number++) {
    $order = new Order();
    Summaries::$byText["order-$number"] = 'ok';
    $byObject[$order] = 'ok';
}
unset($order);

echo count(Summaries::$byText), ' ', count($byObject), "\n";
```

```output
3 0
```

```notes
18 = "The static list keeps all three keys for good."
19 = "Each entry leaves together with its order."
```

## SendReceipt.php

{{quiz:c4-trap-1}}

## incident-queue.log

{{quiz:c4-incident-1}}

# Extra: measuring memory

- Profiling tools show who allocates.
- `memory_get_usage` is for investigating, not for the output of the program.

## idea.md

```md
# The scale
- `memory_get_usage` says how much the script holds now; `memory_get_peak_usage`, the most it has held.
- The numbers change with the version and the machine: compare before and after, do not memorize values.
- Tools such as the Xdebug profiler and SPX help show where memory is spent.
- Install them outside production, or with great care: they cost time and memory.
```

## measure.php

```php
<?php

declare(strict_types=1);

$before = memory_get_usage();
$list = range(1, 100_000);
$cost = memory_get_usage() - $before;

var_export($cost > 1_000_000);
echo "\n", count($list), "\n";
```

```output
true
100000
```

```notes
7 = "The difference is what matters."
```
