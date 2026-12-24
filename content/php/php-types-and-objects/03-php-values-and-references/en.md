+++
title = "Values, references and copy-on-write"
npc = "Master Isaura Reflex"
hello = [
  "Two names are not always two things. Sometimes they are one, seen twice.",
  "Know what is copied, what is shared, and what an `&` leaves behind.",
]
after = "Well seen. You copy what should be copied, share on purpose, and leave no stray reference behind."

[techniques.php-objects-shared-arrays-copied]
name = "Objects are shared, arrays are copied"
desc = "Assigning or passing an array gives an independent copy. Assigning or passing an object gives another handle to the same object; use `clone` when you need a separate one."

[techniques.php-unset-after-reference-loop]
name = "`unset` after a by-reference `foreach`"
desc = "The loop variable stays bound to the last element after the loop. `unset` breaks that bond before the name is used again."

[techniques.php-weakmap-object-cache]
name = "`WeakMap` for data keyed by object"
desc = "An entry of a `WeakMap` does not keep its key alive. When the last reference to the object goes away, the entry goes too."
+++

# Arrays and strings are values

- Assigning an array or a string gives a value of its own.
- The copy is only made when one side changes.

## ideia.md

```md
# Arrays and strings are values
- `$b = $a;` with an array: changing `$b` leaves `$a` as it was.
- The same holds for strings, and for arguments: a function receives its own value.
- This is copy-on-write: PHP shares the memory until one side writes, then copies.
- To change the caller's array, return the new one, or declare the parameter with `&`.
- Nested arrays are values too.
- See the PHP manual, "References Explained".
```

```notes
2 = "Two independent values."
4 = "The copy is delayed, never skipped."
5 = "Returning is the clearer choice."
```

## copies.php

```php
<?php

declare(strict_types=1);

$morning = ["bread", "milk"];
$evening = $morning;
$evening[] = "soup";
echo implode(",", $morning), " | ", implode(",", $evening), "\n";

$title = "north";
$other = $title;
$other .= "-east";
echo $title, " | ", $other, "\n";
```

```output
bread,milk | bread,milk,soup
north | north-east
```

```notes
6 = "No memory is duplicated yet."
7 = "The write makes the copy."
12 = "Strings behave the same way."
```

## returned.php

```php
<?php

declare(strict_types=1);

/**
 * @param list<int> $points
 * @return list<int>
 */
function withBonus(array $points): array
{
    $points[] = 50;
    return $points;
}

$round = [10, 20];
$total = withBonus($round);
echo array_sum($round), " ", array_sum($total), "\n";
```

```output
30 80
```

```notes
11 = "Writes to the function's own value."
16 = "The result must be kept."
```

## incident-basket.log

{{quiz:c1-incident-1}}

# Objects are handles

- A variable holds a handle to an object, not the object.
- `clone` makes a new object, one level deep.

## ideia.md

```md
# Objects are handles
- Assigning an object copies the handle: both variables reach the same object.
- A function that changes a property of an argument changes the caller's object.
- Assigning a new object to the parameter only moves the local handle.
- `clone` creates a new object with the same property values. An object held in a property is shared: the copy is shallow.
- Define `__clone` to clone the inner objects as well.
- See the PHP manual, "Objects and references" and "Object Cloning".
```

```notes
2 = "One object, two handles."
4 = "The caller keeps its own handle."
5 = "Shallow: the inner object is the same one."
```

## handles.php

```php
<?php

declare(strict_types=1);

final class Lamp
{
    public string $color = "white";
}

function paint(Lamp $lamp): void
{
    $lamp->color = "blue";
    $lamp = new Lamp();
    $lamp->color = "red";
}

$hall = new Lamp();
paint($hall);
echo $hall->color, "\n";
```

```output
blue
```

```notes
12 = "Changes the object the caller sees."
13 = "Only the local name moves."
14 = "This lamp is lost when the function ends."
```

## deep_copy.php

```php
<?php

declare(strict_types=1);

final class Engine
{
    public int $hours = 0;
}

final class Boat
{
    public function __construct(public Engine $engine = new Engine())
    {
    }

    public function __clone(): void
    {
        $this->engine = clone $this->engine;
    }
}

$first = new Boat();
$second = clone $first;
$second->engine->hours = 40;
echo $first->engine->hours, " ", $second->engine->hours, "\n";
var_dump($first === $second, $first->engine === $second->engine);
```

```output
0 40
bool(false)
bool(false)
```

```notes
18 = "Without this line both boats share one engine."
26 = "`===` on objects asks: the same one?"
```

## incident-draft.log

{{quiz:c2-incident-1}}

# References

- `&` makes a second name for the same variable.
- A by-reference `foreach` leaves its variable bound.

## ideia.md

```md
# References
- A reference is another name for the same variable, not a copy and not a pointer to memory.
- A parameter declared `&$x` lets the function write the caller's variable.
- `foreach ($items as &$item)` makes `$item` each element in turn, so writes change the array.
- After that loop, `$item` still refers to the last element. Writing to it changes the array.
- `unset($item)` removes the name, not the element.
- See the PHP manual, "References Explained".
```

```notes
2 = "Two names, one value."
5 = "The bond outlives the loop."
6 = "Always right after the loop."
```

## by_ref.php

```php
<?php

declare(strict_types=1);

function addTip(int &$bill): void
{
    $bill += 5;
}

$table = 40;
addTip($table);
$alias = &$table;
$alias++;
echo $table, "\n";
```

```output
46
```

```notes
5 = "The function writes the caller's variable."
12 = "A second name for `$table`."
```

## leftover.php

```php
<?php

declare(strict_types=1);

$scores = [3, 4, 5];
foreach ($scores as &$score) {
    $score *= 10;
}
$score = 99;
echo implode(" ", $scores), "\n";
unset($score);
$score = 1;
echo implode(" ", $scores), "\n";
```

```output
30 40 99
30 40 99
```

```notes
6 = "`&`: writes reach the array."
9 = "Still the last element."
11 = "The bond is cut: line 12 is harmless."
```

## trap_prices.php

{{quiz:c3-trap-1}}

# Weak references

- A normal reference keeps an object alive.
- A weak one only watches it.

## ideia.md

```md
# Weak references
- An object lives while something holds a handle to it.
- A cache that stores the object itself, or an array entry pointing at it, keeps it alive.
- `WeakReference::create($object)` watches without holding: `get()` returns the object, or `null` once it is gone.
- A `WeakMap` uses objects as keys without holding them. The entry disappears with the object.
- The value stored in a `WeakMap` is held normally.
- See the PHP manual, "WeakMap" and "WeakReference".
```

```notes
3 = "A plain array cannot use objects as keys, and holds what it stores."
5 = "The usual tool for a per-object cache."
6 = "Do not put the key object inside the value."
```

## weak_reference.php

```php
<?php

declare(strict_types=1);

$letter = new stdClass();
$watcher = WeakReference::create($letter);
var_dump($watcher->get() !== null);
unset($letter);
var_dump($watcher->get());
```

```output
bool(true)
NULL
```

```notes
6 = "Watches, does not hold."
8 = "The last strong handle is gone."
```

## weak_map.php

```php
<?php

declare(strict_types=1);

/** @var WeakMap<stdClass, int> $visits */
$visits = new WeakMap();
$guest = new stdClass();
$host = new stdClass();
$visits[$guest] = 2;
$visits[$host] = 7;
echo count($visits), " ", $visits[$guest], "\n";
unset($guest);
echo count($visits), "\n";
```

```output
2 2
1
```

```notes
9 = "The object is the key."
12 = "The entry leaves with it."
```

## incident-worker.log

{{quiz:c4-incident-1}}

# Extra: what the engine counts

- Each value knows how many names use it.
- References change what a copy shares.

## ideia.md

```md
# What the engine counts
- The engine keeps a reference count per array, string and object. When it drops to zero, the value is freed.
- Copy-on-write reads that count: a write to a shared array copies it first.
- `debug_zval_refcount` shows the number while you study. Do not write programs that depend on it.
- Adding `&` to "save memory" does not help: arrays are already shared until written, and references add work.
- An element that is a reference stays shared when the array around it is copied.
- See the PHP manual, "References Explained".
```

```notes
3 = "The trigger of the lazy copy."
5 = "Pass by value, and let the engine share."
6 = "The one surprise worth remembering."
```

## shared_element.php

```php
<?php

declare(strict_types=1);

$rooms = ["a" => "free", "b" => "free"];
$handle = &$rooms["a"];
$snapshot = $rooms;
$rooms["a"] = "taken";
$rooms["b"] = "taken";
echo $snapshot["a"], " ", $snapshot["b"], "\n";
```

```output
taken free
```

```notes
6 = "Element `a` is now a reference."
7 = "The copy shares that one element."
```
