+++
title = "The type system and strict types"
npc = "Master Theodora Gauge"
hello = [
  "A type is a promise written where the engine can check it.",
  "PHP keeps the promise while the code runs. Learn who decides how strictly it is kept.",
]
after = "Good. You can say what goes in, what comes out, and what happens when a value does not fit."

[techniques.php-caller-decides-strictness]
name = "Strict types in the calling file"
desc = "`declare(strict_types=1)` acts on the calls written in that file. Put it in every file that calls, so a wrong scalar throws a `TypeError` instead of being converted."

[techniques.php-union-over-mixed]
name = "Union types instead of `mixed`"
desc = "`int|string` says which two shapes are accepted and the engine rejects the rest. `mixed` accepts anything and leaves every check to you."

[techniques.php-never-for-always-throws]
name = "`never` for functions that always throw"
desc = "A function declared `never` must throw or end the script. Readers and analysers then know that nothing runs after the call."
+++

# Coercive and strict mode

- By default PHP converts scalar arguments when it can.
- `declare(strict_types=1)` in the calling file turns that off.

## ideia.md

```md
# Coercive and strict mode
- A parameter, a return value and a property may declare a type.
- In the default, coercive mode, a numeric string such as "12" becomes the `int` 12, and `true` becomes 1.
- A string that is not numeric, such as "twelve", throws a `TypeError` in both modes.
- With `declare(strict_types=1)` a scalar of the wrong type throws a `TypeError`. The one exception: an `int` is accepted where a `float` is expected.
- What decides is the file that makes the call, not the file where the function is declared.
- The return value follows the file where the function is declared.
- See the PHP manual, "Type declarations".
```

```notes
3 = "Conversion happens silently."
5 = "The declare changes the calls, not the signature."
6 = "Two files can treat the same function differently."
```

## coercive.php

```php
<?php

/** @return array<string, mixed> */
function readForm(): array
{
    return ["text" => "12", "flag" => true];
}

function addBoxes(int $boxes): int
{
    return $boxes + 1;
}

$form = readForm();
var_dump(addBoxes($form["text"]));
var_dump(addBoxes($form["flag"]));
```

```output
int(13)
int(2)
```

```notes
1 = "No `declare` line: this file calls in coercive mode."
3 = "Stands for data from outside: any type."
16 = "`true` became 1."
```

## strict.php

```php
<?php

declare(strict_types=1);

/** @return array<string, mixed> */
function readForm(): array
{
    return ["text" => "12", "flag" => true];
}

function addBoxes(int $boxes): int
{
    return $boxes + 1;
}

$form = readForm();
try {
    var_dump(addBoxes($form["text"]));
} catch (TypeError $error) {
    echo $error->getMessage(), "\n";
}
```

```output
addBoxes(): Argument #1 ($boxes) must be of type int, string given, called in strict.php on line 18
```

```notes
3 = "Now the calls in this file are strict."
18 = "The same text is refused."
20 = "The message names the parameter, both types and the caller."
```

## incident-price.log

{{quiz:c1-incident-1}}

## trap_export.php

{{quiz:c1-trap-1}}

# Composite types

- A union lists the accepted types; an intersection demands all of them.
- `mixed` accepts everything, so it is the last resort.

## ideia.md

```md
# Composite types
- `int|string` accepts either. `?Box` is short for `Box|null`.
- `Countable&IteratorAggregate` demands an object that implements both interfaces.
- The two can be mixed in one form: `(Countable&IteratorAggregate)|null`, with the intersection in parentheses.
- `mixed` is any value, `null` included. It checks nothing.
- `object` is any object, a plain `stdClass` too. `iterable` is an array or a `Traversable` object, such as an iterator.
- Inside the function, `is_int` and `instanceof` narrow a union to one type.
- See the PHP manual, "Type System" and "Union Types".
```

```notes
2 = "Two choices, both checked."
4 = "Parentheses group the intersection."
5 = "Use it only when any value really is welcome."
```

## union.php

```php
<?php

declare(strict_types=1);

function ticketLabel(int|string $id, ?string $owner): string
{
    $code = is_int($id) ? "#" . $id : strtoupper($id);
    return $code . " " . ($owner ?? "nobody");
}

echo ticketLabel(7, null), "\n";
echo ticketLabel("vip", "Ana"), "\n";
```

```output
#7 nobody
VIP Ana
```

```notes
5 = "An `int` or a `string`, and an owner that may be absent."
7 = "`is_int` separates the two."
11 = "`null` must be passed: the parameter has no default."
```

## both.php

```php
<?php

declare(strict_types=1);

/** @implements IteratorAggregate<int, string> */
final class Shelf implements Countable, IteratorAggregate
{
    /** @return ArrayIterator<int, string> */
    public function getIterator(): ArrayIterator
    {
        return new ArrayIterator(["rope", "lamp"]);
    }

    public function count(): int
    {
        return 2;
    }
}

/** @param (Countable&IteratorAggregate<int, string>)|null $items */
function summary((Countable&IteratorAggregate)|null $items): string
{
    if ($items === null) {
        return "no shelf";
    }
    $names = implode(", ", iterator_to_array($items));
    return count($items) . ": " . $names;
}

echo summary(new Shelf()), "\n";
echo summary(null), "\n";
```

```output
2: rope, lamp
no shelf
```

```notes
6 = "One class, two interfaces."
21 = "Both interfaces together, or `null`."
26 = "`IteratorAggregate` lets it be walked."
```

# Return types

- `void` returns nothing, `never` does not return at all.
- `static` means the class the method was called on.

## ideia.md

```md
# Return types
- A declared return type is checked every time the function returns.
- `void`: the function ends without a value.
- `never`: it must throw an exception or end the script; reaching the end is a `TypeError`.
- `self` is the class where the method is written.
- `static` is the class of the object that received the call, so a child keeps its own type in a chain.
- See the PHP manual, "never" and "Type declarations".
```

```notes
2 = "Checked at each return, on the path actually taken."
4 = "Code after the call is known to be unreachable."
6 = "The base of fluent methods that children inherit."
```

## never.php

```php
<?php

declare(strict_types=1);

function refuse(string $reason): never
{
    throw new InvalidArgumentException($reason);
}

function weight(string $input): int
{
    if (!ctype_digit($input)) {
        refuse("not a number: " . $input);
    }
    return (int) $input;
}

echo weight("40"), "\n";
try {
    echo weight("heavy"), "\n";
} catch (InvalidArgumentException $error) {
    echo $error->getMessage(), "\n";
}
```

```output
40
not a number: heavy
```

```notes
5 = "It never comes back."
12 = "`ctype_digit` is true when every character is a digit."
15 = "Reached only with digits."
```

## fluent.php

```php
<?php

declare(strict_types=1);

class Basket
{
    /** @var list<string> */
    protected array $lines = [];

    public function add(string $line): static
    {
        $this->lines[] = $line;
        return $this;
    }
}

final class GiftBasket extends Basket
{
    public function wrap(): string
    {
        return "wrapped " . count($this->lines);
    }
}

echo (new GiftBasket())->add("tea")->add("jam")->wrap(), "\n";
```

```output
wrapped 2
```

```notes
10 = "`static`: the child gets itself back."
25 = "`wrap` is found because `add` returned a `GiftBasket`."
```

## incident-stock.log

{{quiz:c3-incident-1}}

# Nullable defaults and ignored results

- Write `?T` when a parameter accepts `null`.
- `#[\NoDiscard]` warns when a result is thrown away.

## ideia.md

```md
# Nullable defaults and ignored results
- `string $note = null` made the type nullable by itself. PHP 8.4 deprecates that: write `?string $note = null`.
- The deprecation appears when the file is compiled, even with `php -l`.
- `#[\NoDiscard]`, new in PHP 8.5, marks a function whose result matters.
- Calling it and ignoring the result raises a `Warning`. The call still runs.
- `(void) call();` says that ignoring it is on purpose.
- See the PHP manual, "Type declarations", and the RFC "Marking return values as important (#[\NoDiscard])".
```

```notes
2 = "Say `null` out loud in the type."
5 = "A warning, not an exception."
6 = "The cast documents the choice."
```

## note.php

```php
<?php

declare(strict_types=1);

function addNote(string $note = null): void
{
    echo $note ?? "(empty)", "\n";
}
```

```output
Deprecated: addNote(): Implicitly marking parameter $note as nullable is deprecated, the explicit nullable type must be used instead in note.php on line 5
No syntax errors detected in note.php
```

```notes
5 = "Should be `?string $note = null`."
```

## discard.php

```php
<?php

declare(strict_types=1);

#[\NoDiscard]
function reserveDesk(string $name): bool
{
    echo "trying ", $name, "\n";
    return $name === "A1";
}

call_user_func(reserveDesk(...), "B2");
(void) reserveDesk("B2");
$done = reserveDesk("A1");
var_dump($done);
```

```output
trying B2
trying B2
trying A1
bool(true)
Warning: The return value of function reserveDesk() should either be used or intentionally ignored by casting it as (void) in discard.php on line 12
```

```notes
5 = "The attribute goes above the function."
12 = "Result dropped: a warning on stderr, listed after the output. The call runs."
13 = "Ignored on purpose: no warning."
```

## incident-coupon.log

{{quiz:c4-incident-1}}

# Extra: when PHP checks types

- The engine checks types while the code runs.
- PHPStan reads the code before it runs.

## ideia.md

```md
# When PHP checks types
- Parameters, returns and typed properties are checked at run time, on the values that really arrive.
- A path that never runs in your tests is never checked by the engine.
- `array` says nothing about what is inside: a list of strings with one `int` in it passes.
- PHPStan reads the whole code without running it and finds mismatches on every path it can see.
- Both work together: the analyser before, the engine as the last guard.
- See the PHP manual, "Type declarations".
```

```notes
3 = "Untested paths hide type errors."
4 = "The content of an array is not checked."
```

## runtime.php

```php
<?php

declare(strict_types=1);

final class Meter
{
    public int $reading = 0;
}

/** @return array<string, mixed> */
function readData(): array
{
    return ["reading" => "90", "tags" => ["red", 4]];
}

/** @param list<string> $tags */
function countTags(array $tags): int
{
    return count($tags);
}

$meter = new Meter();
$data = readData();
try {
    $meter->reading = $data["reading"];
} catch (TypeError $error) {
    echo $error->getMessage(), "\n";
}
echo $meter->reading, " ", countTags($data["tags"]), "\n";
```

```output
Cannot assign string to property Meter::$reading of type int
0 2
```

```notes
16 = "A promise for the analyser; the engine sees only `array`."
25 = "The property keeps its old value."
29 = "The list with an `int` in it is accepted."
```
