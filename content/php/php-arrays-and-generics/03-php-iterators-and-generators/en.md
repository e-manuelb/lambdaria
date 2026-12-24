+++
title = "Iterators, generators and SPL"
npc = "Master Ingrid Vale"
hello = [
  "Not everything has to exist at once.",
  "Learn to hand out one item at a time, only when someone asks.",
]
after = "Good. You let the data flow without storing the whole river."

[techniques.php-generator-for-large-input]
name = "Generators for large input"
desc = "A function with `yield` produces one value at a time, without building the whole array in memory."

[techniques.php-yield-from-delegation]
name = "`yield from` to delegate"
desc = "`yield from` passes on every value of another generator or array, and gives back the generator return value."

[techniques.php-priority-queue-scheduling]
name = "`SplPriorityQueue` for scheduling"
desc = "The item with the highest priority leaves first, not the one that arrived first."
+++

# `foreach` over objects

- An object can be looped over if it is `Traversable`.
- There are two ways to get there.

## ideia.md

```md
# Iterator and IteratorAggregate
- `Iterator` asks for five methods: `rewind`, `valid`, `current`, `key` and `next`.
- `foreach` calls `rewind` at the start and `next` after each pass, while `valid` is `true`.
- `IteratorAggregate` asks only for `getIterator`, which returns a `Traversable`, often an `ArrayIterator`.
- `Traversable` is the shared interface; it cannot be implemented alone. `iterable` accepts an array or a `Traversable`.
- See the PHP manual, "Iterator" and "IteratorAggregate".
```

```notes
2 = "The order of the calls."
3 = "The short way, when there is an array inside."
```

## countdown.php

```php
<?php

declare(strict_types=1);

/** @implements Iterator<int, int> */
final class Countdown implements Iterator
{
    private int $current = 0;

    public function __construct(private int $start)
    {
    }

    public function rewind(): void { $this->current = $this->start; }
    public function valid(): bool { return $this->current > 0; }
    public function current(): int { return $this->current; }
    public function key(): int { return $this->start - $this->current; }
    public function next(): void { $this->current--; }
}

foreach (new Countdown(3) as $k => $v) {
    echo "$k:$v ";
}
echo "\n";
```

```output
0:3 1:2 2:1 
```

```notes
14 = "Back to the start on every `foreach`."
15 = "Says when to stop."
```

## shelf.php

```php
<?php

declare(strict_types=1);

/** @implements IteratorAggregate<int, string> */
final class Shelf implements IteratorAggregate
{
    /** @param list<string> $books */
    public function __construct(private array $books)
    {
    }

    public function getIterator(): Iterator
    {
        return new ArrayIterator($this->books);
    }
}

/** @param iterable<int, string> $x */
function check(iterable $x): void
{
    var_dump($x instanceof Traversable, is_array($x));
}

$shelf = new Shelf(["A", "B"]);
check($shelf);
foreach ($shelf as $book) {
    echo $book;
}
echo "\n";
```

```output
bool(true)
bool(false)
AB
```

```notes
15 = "The ready-made iterator does the rest."
```

# Generators

- A function with `yield` becomes a generator.
- The body runs only when someone asks for the next value.

## ideia.md

```md
# Producing on demand
- Calling the function runs nothing: it returns a `Generator` object, which is an `Iterator`.
- Each `yield` hands out a value and pauses; the loop resumes where it stopped.
- `yield $key => $value` hands out a pair. Without a key, the generator numbers like an array.
- Only the current value is in memory, so reading a file line by line does not grow with the file.
- A generator runs once: after it moves on, it cannot start over.
```

```notes
2 = "Nothing runs yet."
4 = "Memory follows the item, not the input."
```

## lazy.php

```php
<?php

declare(strict_types=1);

/** @return Generator<int, int> */
function numbers(): Generator
{
    foreach ([1, 2] as $n) {
        echo "make $n\n";
        yield $n;
    }
}

foreach (numbers() as $n) {
    echo "use $n\n";
}
```

```output
make 1
use 1
make 2
use 2
```

```notes
14 = "Making and using alternate."
```

## stream.php

```php
<?php

declare(strict_types=1);

/**
 * @param resource $file
 * @return Generator<int, string>
 */
function lines($file): Generator
{
    while (($line = fgets($file)) !== false) {
        yield rtrim($line);
    }
}

$file = fopen("php://memory", "w+");
assert($file !== false);
fwrite($file, "um\ndois\n");
rewind($file);
foreach (lines($file) as $text) {
    echo strlen($text), " ";
}
echo "\n";
```

```output
2 4 
```

```notes
11 = "One line at a time."
```

## incident-export.log

{{quiz:c2-incident-1}}

## incident-report.log

{{quiz:c2-incident-2}}

# Delegating and collecting

- A generator can pass on another with `yield from`.
- Collecting everything into an array needs care with the keys.

## ideia.md

```md
# `yield from` and `iterator_to_array`
- `yield from $other` hands out each value of `$other`, an array or a generator.
- A generator may end with `return $x`; the `yield from` expression evaluates to that `$x`.
- The keys come from the delegated generator, and may repeat earlier ones.
- `iterator_to_array($g)` gathers everything into an array; repeated keys overwrite each other.
- `iterator_to_array($g, preserve_keys: false)` ignores the keys and builds a list.
- See the manual, "Generators" and "iterator_to_array".
```

```notes
2 = "The return comes back to the delegator."
```

## delegate.php

```php
<?php

declare(strict_types=1);

/** @return Generator<int, string, mixed, int> */
function entry(): Generator
{
    yield "soup";
    return 12;
}

/** @return Generator<int, string> */
function menu(): Generator
{
    $price = yield from entry();
    yield "total $price";
}

foreach (menu() as $line) {
    echo $line, "\n";
}
```

```output
soup
total 12
```

```notes
15 = "Passes through and receives the return."
```

## collect.php

```php
<?php

declare(strict_types=1);

/** @return Generator<string, int> */
function counts(): Generator
{
    yield "a" => 1;
    yield "b" => 2;
    yield "a" => 3;
}

echo json_encode(iterator_to_array(counts())), "\n";
echo json_encode(iterator_to_array(counts(), preserve_keys: false)), "\n";
```

```output
{"a":3,"b":2}
[1,2,3]
```

```notes
13 = "The second `a` erased the first."
```

## shifts.php

{{quiz:c3-trap-1}}

# SPL structures

- The SPL ships queues, stacks and other structures.
- Most of the time an array is enough.

## ideia.md

```md
# Queues, stacks and priority
- `SplQueue` leaves in arrival order (`enqueue`, `dequeue`). `SplStack` leaves last first (`push`, `pop`).
- `SplPriorityQueue` uses `insert($item, $priority)`; the highest priority leaves. Ties have no guaranteed order.
- `SplObjectStorage` uses objects as keys. `SplFixedArray` has a fixed size.
- `array_shift` on a big queue renumbers everything; `SplQueue` does not.
- See the manual, "SPL Data structures".
```

```notes
2 = "Larger number, first out."
```

## queue.php

```php
<?php

declare(strict_types=1);

/** @var SplQueue<string> $queue */
$queue = new SplQueue();
$queue->enqueue("a");
$queue->enqueue("b");
echo $queue->dequeue(), count($queue), "\n";
```

```output
a1
```

```notes
9 = "The first in leaves first."
```

## priority.php

```php
<?php

declare(strict_types=1);

/** @var SplPriorityQueue<int, string> $calls */
$calls = new SplPriorityQueue();
$calls->insert("lamp", 1);
$calls->insert("leak", 9);
$calls->insert("door", 4);
while (!$calls->isEmpty()) {
    $name = $calls->extract();
    if (is_string($name)) {
        echo $name, " ";
    }
}
echo "\n";
```

```output
leak door lamp 
```

```notes
10 = "`extract` removes the highest priority."
```

## incident-jobs.log

{{quiz:c4-incident-1}}

# Extra: sending values in

- A generator also receives values.
- It is the basis of the coroutines that came before Fibers.

## ideia.md

```md
# `send`
- `yield` is an expression: `$received = yield $value;`.
- `$g->send($x)` makes the paused `yield` evaluate to `$x` and runs to the next one, whose value it returns.
- Before the first `send`, the generator already runs up to the first `yield`.
- Event loops used to be built this way; today they use Fibers.
```

```notes
2 = "A value goes in, the next comes out."
```

## talk.php

```php
<?php

declare(strict_types=1);

/** @return Generator<int, string, string, void> */
function clerk(): Generator
{
    $name = yield "who?";
    yield "hi $name";
}

$talk = clerk();
echo $talk->current(), "\n";
echo $talk->send("Lu"), "\n";
```

```output
who?
hi Lu
```

```notes
14 = "`Lu` becomes the value of the first `yield`."
```
