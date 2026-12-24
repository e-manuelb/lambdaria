+++
title = "Array functions and sorting"
npc = "Master Tobias Sorrel"
hello = [
  "A loop solves almost anything, and that is the danger.",
  "Say what you want from the array, and use the function that already has that name.",
]
after = "Well done. Your arrays now say what they do."

[techniques.php-reindex-after-filter]
name = "`array_values` after filtering a list"
desc = "`array_filter` keeps the keys. To stay a list, reindex."

[techniques.php-strict-in-array]
name = "Strict `in_array`"
desc = "Without `strict: true`, `in_array` compares with `==`, and different numeric strings can be equal."

[techniques.php-spaceship-comparator]
name = "`<=>` in comparators"
desc = "A comparator returns negative, zero or positive. `<=>` does that for numbers, strings and arrays."

[techniques.php-array-find-over-loop]
name = "`array_find` instead of a loop with `break`"
desc = "`array_find`, `array_any` and `array_all` name the search and stop at the first result."
+++

# Map, filter and reduce

- Three functions cover most loops that only transform.
- Mind the keys: each one treats them differently.

## ideia.md

```md
# Transforming without a loop
- `array_map($f, $a)` applies `$f` to each value. With one array the keys stay; with two or more the result is a list.
- `array_filter($a, $f)` keeps those that pass, with the same keys. Without `$f`, it drops falsy values.
- `ARRAY_FILTER_USE_KEY` makes `$f` receive the key.
- `array_values($a)` reindexes from 0. `array_reduce($a, $f, $initial)` builds a single result.
- Falsy values: `0`, `0.0`, `""`, `"0"`, `null`, `false` and the empty array. See the manual, "Array Functions".
```

```notes
2 = "The key rule of `array_map`."
3 = "Keys survive the filter."
```

## totals.php

```php
<?php

declare(strict_types=1);

$items = ["bread" => 6, "coffee" => 18, "salt" => 3];
$double = array_map(fn (int $p): int => $p * 2, $items);
echo json_encode($double), "\n";

$pricey = array_filter($items, fn (int $p): bool => $p > 5);
echo json_encode($pricey), "\n";

echo array_reduce($items, fn (int $t, int $p): int => $t + $p, 0), "\n";
```

```output
{"bread":12,"coffee":36,"salt":6}
{"bread":6,"coffee":18}
27
```

```notes
6 = "One array: keys stay."
12 = "Starts at 0 and adds up."
```

## reindex.php

```php
<?php

declare(strict_types=1);

$tickets = [11, 12, 13, 14];
$even = array_filter($tickets, fn (int $n): bool => $n % 2 === 0);
echo json_encode($even), "\n";
echo json_encode(array_values($even)), "\n";

$byName = ["tmp_a" => 1, "b" => 2];
echo json_encode(array_filter($byName, fn (string $k): bool => !str_starts_with($k, "tmp_"), ARRAY_FILTER_USE_KEY)), "\n";
```

```output
{"1":12,"3":14}
[12,14]
{"b":2}
```

```notes
8 = "A list again."
11 = "The filter looks at the key."
```

## first_in_line.php

{{quiz:c1-trap-1}}

# Searching

- To find or test, there are functions that state the intent.
- `in_array` is the most used, and the most treacherous.

## ideia.md

```md
# Finding and testing
- `array_find` returns the first accepted value, or `null`; `array_find_key` returns its key (PHP 8.4).
- `array_any` says whether some pass and `array_all` whether all do (PHP 8.4). Both stop early.
- `array_first` and `array_last` read the ends without needing keys 0 and n-1 (PHP 8.5).
- `in_array($x, $a)` compares with `==`. Pass `true` as the third argument, `strict`, to compare with `===`.
- Two strings that look like numbers are equal under `==` if the numbers are equal. See the manual, "array_find".
```

```notes
4 = "The same holds for `array_search`."
```

## search.php

```php
<?php

declare(strict_types=1);

$ages = [15, 22, 40];
echo array_find($ages, fn (int $i): bool => $i >= 18), "\n";
var_dump(array_any($ages, fn (int $i): bool => $i > 30));
var_dump(array_all($ages, fn (int $i): bool => $i > 18));
echo array_first($ages), " ", array_last($ages), "\n";
```

```output
22
bool(true)
bool(false)
15 40
```

```notes
6 = "Stops at the first adult."
8 = "One minor makes it false."
```

## strict.php

```php
<?php

declare(strict_types=1);

$codes = ["100", "200"];

/** @param list<string> $list */
function probe(string $code, array $list): void
{
    var_dump(in_array($code, $list));
    var_dump(in_array($code, $list, true));
}

probe("1e2", $codes);
```

```output
bool(true)
bool(false)
```

```notes
14 = "As a number, `1e2` is 100."
```

## incident-coupon.log

{{quiz:c2-incident-1}}

# Sorting

- Sort functions change the array in place and return `true`.
- The comparator states the order with a number.

## ideia.md

```md
# Choosing a sort
- `sort` orders values and rebuilds keys; `asort` keeps the keys; `ksort` orders by key.
- `usort($a, $f)` uses your comparator and rebuilds keys. `$f` returns an `int`: negative, zero or positive.
- `$a <=> $b` already gives that number. For several fields, compare arrays: `[$a->x, $a->y] <=> [$b->x, $b->y]`.
- Swapping `$a` and `$b` in one field reverses that field.
- Since PHP 8.0 sorting is stable: ties keep their input order.
- See the manual, "usort" and "Sorting Arrays".
```

```notes
3 = "The `int` the comparator asks for."
6 = "A tie does not shuffle."
```

## sorting.php

```php
<?php

declare(strict_types=1);

$scores = ["Ron" => 7, "Liz" => 9, "Eli" => 7];
asort($scores);
echo json_encode($scores), "\n";
ksort($scores);
echo json_encode($scores), "\n";
rsort($scores);
echo json_encode($scores), "\n";
```

```output
{"Ron":7,"Eli":7,"Liz":9}
{"Eli":7,"Liz":9,"Ron":7}
[9,7,7]
```

```notes
6 = "Keys kept; Ron stays before Eli."
10 = "Descending, and the names are gone."
```

## comparator.php

```php
<?php

declare(strict_types=1);

$teams = [["n" => "B", "pts" => 4], ["n" => "C", "pts" => 8], ["n" => "A", "pts" => 4]];
usort($teams, fn (array $a, array $b): int => [$b["pts"], $a["n"]] <=> [$a["pts"], $b["n"]]);
echo implode(" ", array_column($teams, "n")), "\n";
```

```output
C A B
```

```notes
6 = "Points go down; names go up."
```

## incident-ranking.log

{{quiz:c3-incident-1}}

# Reshaping

- Other functions change the shape of the data.
- Joining two arrays has two different rules.

## ideia.md

```md
# Columns, pairs and joins
- `array_column($rows, "name", "id")` builds a map; repeated keys keep the last row.
- `array_combine($keys, $values)` pairs two lists. `array_flip` swaps key and value. `array_chunk` slices.
- `array_merge($a, $b)`: repeated string keys take the value of `$b`; integer keys are renumbered.
- `$a + $b`: keeps the keys, and each repeated key keeps the value of `$a`.
- See the manual, "Array Functions".
```

```notes
3 = "The right side wins."
4 = "The left side wins."
```

## columns.php

```php
<?php

declare(strict_types=1);

$users = [["id" => 3, "name" => "Gus"], ["id" => 8, "name" => "Nell"]];
echo json_encode(array_column($users, "name", "id")), "\n";
echo json_encode(array_combine(["x", "y"], [1, 2])), "\n";
echo json_encode(array_chunk([1, 2, 3], 2)), "\n";
```

```output
{"3":"Gus","8":"Nell"}
{"x":1,"y":2}
[[1,2],[3]]
```

```notes
6 = "The id becomes the key."
```

## join.php

```php
<?php

declare(strict_types=1);

$fallback = ["color" => "blue", "weight" => 1];
$update = ["color" => "green"];
echo json_encode(array_merge($fallback, $update)), "\n";
echo json_encode($fallback + $update), "\n";
echo json_encode(array_flip(["a", "b"])), "\n";
```

```output
{"color":"green","weight":1}
{"color":"blue","weight":1}
{"a":0,"b":1}
```

```notes
8 = "The old colour stays."
```

## incident-settings.log

{{quiz:c4-incident-1}}

# Extra: loop or function?

- The functions are not mandatory: they are for clarity.
- When the chain gets hard to read, a `foreach` is better.

## ideia.md

```md
# Readability first
- A single transformation reads well as `array_map` or `array_filter`.
- Three nested functions read inside out; give the steps names.
- A `foreach` is better when there are effects, several results or an early stop.
- `array_sum` and `array_column` cover many accumulators.
```

```notes
2 = "Intermediate names tell the story."
```

## steps.php

```php
<?php

declare(strict_types=1);

$sales = [["shop" => "A", "amount" => 30], ["shop" => "B", "amount" => 5]];
$big = array_filter($sales, fn (array $v): bool => $v["amount"] >= 10);
$amounts = array_column($big, "amount");
echo array_sum($amounts), "\n";
```

```output
30
```

```notes
6 = "One name per step."
```
