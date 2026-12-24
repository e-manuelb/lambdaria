+++
title = "The array: an ordered hash map"
npc = "Master Delphine Keyes"
hello = [
  "There is only one drawer here, and everyone calls it an array.",
  "Before you put something in it, learn what it does with the label you choose.",
]
after = "Well done. Now you read a key and know what it has become."

[techniques.php-distrust-numeric-string-keys]
name = "Distrust numeric-string keys"
desc = "A string that looks like a decimal integer becomes an integer key. Treat the key type as part of the contract and convert when you read it."

[techniques.php-list-check-with-array-is-list]
name = "`array_is_list` before assuming a list"
desc = "An array is a list only when its keys run from 0 upwards, with no gaps and in order."

[techniques.php-key-exists-for-null]
name = "`array_key_exists` when `null` is a value"
desc = "`isset` and `??` treat `null` as absent. `array_key_exists` asks only about the key."
+++

# One type for lists and maps

- Every PHP array is a hash map that keeps insertion order.
- A list is the case with keys 0, 1, 2 and so on.

## ideia.md

```md
# An ordered map
- The order of an array is the order in which keys went in, not the order of the keys.
- Writing to a key that exists replaces the value and keeps its place.
- `$a[] = $x` uses the largest integer key used so far, plus one. `unset` does not give the key back.
- `array_is_list($a)`, from PHP 8.1, says whether the keys are 0, 1, 2, in order.
- See the PHP manual, "Arrays" and "array_is_list". Compare with the `BTreeMap` in `crates/shared/src/progress.rs`, ordered by key.
```

```notes
2 = "Two different orders."
4 = "Gaps stay gaps."
```

## order.php

```php
<?php

declare(strict_types=1);

$prices = ["grape" => 9, "fig" => 4];
$prices["kiwi"] = 6;
$prices["grape"] = 10;
echo implode(",", array_keys($prices)), "\n";

unset($prices["grape"]);
$prices["grape"] = 11;
echo implode(",", array_keys($prices)), "\n";
```

```output
grape,fig,kiwi
fig,kiwi,grape
```

```notes
7 = "Same key, same place."
10 = "Out of the map; it comes back at the end."
```

## is_list.php

```php
<?php

declare(strict_types=1);

$queue = ["Ann", "Ben", "Cal"];

/** @param array<int, string> $q */
function show(array $q): void
{
    var_dump(array_is_list($q));
    echo json_encode($q), "\n";
}

show($queue);
unset($queue[1]);
show($queue);
```

```output
bool(true)
["Ann","Ben","Cal"]
bool(false)
{"0":"Ann","2":"Cal"}
```

```notes
15 = "A gap is left at key 1."
11 = "JSON has a list only for keys in sequence."
```

## incident-worker.log

{{quiz:c1-incident-1}}

# Keys are converted

- A key is an `int` or a `string`, nothing else.
- Before storing, PHP converts what you passed.

## ideia.md

```md
# Key conversion
- A decimal integer string such as `"8"` becomes the integer `8`. `"08"` and `"8.0"` stay strings.
- `true` becomes `1` and `false` becomes `0`.
- A `float` loses its fraction: `1.7` becomes `1`, with a deprecation message.
- `null` becomes the key `""`; PHP 8.5 also marks it as deprecated.
- When you read keys back, the type is the converted one. Compare with `(string) $key` when the text matters.
```

```notes
2 = "Only the canonical form is converted."
6 = "`===` sees the difference."
```

## coercion.php

```php
<?php

declare(strict_types=1);

/** @return list<mixed> */
function load(): array
{
    return ["8", "08", true, 1.7];
}

$room = load();
$map = [];
foreach (array_slice($room, 0, 3) as $key) {
    $map[$key] = "x";
}
var_dump(array_keys($map));
$map[$room[3]] = "y";
```

```output
array(3) {
  [0]=>
  int(8)
  [1]=>
  string(2) "08"
  [2]=>
  int(1)
}
Deprecated: Implicit conversion from float 1.7 to int loses precision in coercion.php on line 17
```

```notes
8 = "Values of several types."
17 = "`1.7` falls on `1`, already there from `true`: no new key."
```

## round_trip.php

```php
<?php

declare(strict_types=1);

$extensions = ["204" => "Lee", "A7" => "Ira"];
foreach ($extensions as $extension => $name) {
    echo gettype($extension), " ", $name, "\n";
}
```

```output
integer Lee
string Ira
```

```notes
5 = "Written as text, stored as an integer."
```

## incident-catalog.log

{{quiz:c2-incident-1}}

# Reading safely

- Reading a missing key gives a warning and the value `null`.
- Three tools ask before reading, each in its own way.

## ideia.md

```md
# Asking about a key
- `isset($a["x"])` is `true` only if the key exists and the value is not `null`.
- `array_key_exists("x", $a)` is `true` whenever the key exists.
- `$a["x"] ?? $fallback` uses the fallback when the key is missing or holds `null`.
- `$a["x"] ??= $value` writes only in those two cases.
- `0`, `""` and `false` exist and are not `null`. See the manual, "Null coalescing operator".
```

```notes
2 = "`null` counts as absent."
3 = "Looks only at the key."
```

## reading.php

```php
<?php

declare(strict_types=1);

$card = json_decode('{"nickname": null, "visits": 0}', true);
var_dump(isset($card["nickname"]), array_key_exists("nickname", $card));
var_dump(isset($card["visits"]));
```

```output
bool(false)
bool(true)
bool(true)
```

```notes
6 = "The same key, two answers."
```

## groups.php

```php
<?php

declare(strict_types=1);

$byColor = [];
foreach (["blue", "green", "blue"] as $color) {
    $byColor[$color] ??= 0;
    $byColor[$color]++;
}
echo json_encode($byColor), "\n";
```

```output
{"blue":2,"green":1}
```

```notes
7 = "Creates the entry only the first time."
```

## incident-import.log

{{quiz:c3-incident-1}}

# Destructuring and spreading

- `[...]` on the left takes values out of an array.
- `...` on the right spreads an array into another.

## ideia.md

```md
# Opening and joining
- `[$a, $b] = $pair;` reads positions 0 and 1. An empty comma skips one.
- `["id" => $id] = $row;` reads by key, in any order. It works in `foreach` and nested.
- `[...$a, ...$b]`: repeated string keys keep the last value (PHP 8.1).
- Integer keys are renumbered by spreading, and the same holds for `array_merge`.
- When the keys are always the same, a small class beats an array. See the manual, "list".
```

```notes
4 = "It applies to keys that started as text too."
```

## unpack.php

```php
<?php

declare(strict_types=1);

$rows = [["id" => 4, "name" => "nail"], ["id" => 9, "name" => "glue"]];
foreach ($rows as ["name" => $name, "id" => $id]) {
    echo $id, ":", $name, "\n";
}
[, $second] = ["north", "south"];
echo $second, "\n";
```

```output
4:nail
9:glue
south
```

```notes
6 = "The order in the pattern does not matter."
9 = "The comma skips position 0."
```

## spread.php

```php
<?php

declare(strict_types=1);

$base = ["theme" => "light", "lang" => "pt"];
$mine = ["theme" => "dark"];
echo json_encode([...$base, ...$mine]), "\n";
echo json_encode([...["a", "b"], ...["c"]]), "\n";
```

```output
{"theme":"dark","lang":"pt"}
["a","b","c"]
```

```notes
7 = "The last value of each string key wins."
```

## mail_merge.php

{{quiz:c4-trap-1}}

# Extra: two layouts underneath

- The engine uses a compact layout for lists and a full hash for the rest.
- Both behave the same; only the cost differs.

## ideia.md

```md
# Packed and hash
- With increasing integer keys, PHP stores the values in sequence: the "packed" layout.
- A string key, or an integer out of order, turns the array into a hash table.
- It is not something to program against: use keys that make sense.
- Arrays are values: a copy is cheap until someone writes (copy-on-write).
```

```notes
2 = "An engine idea, not a language rule."
```

## layouts.php

```php
<?php

declare(strict_types=1);

$grades = [2 => "c", 0 => "a", 1 => "b"];
echo implode("", $grades), "\n";
ksort($grades);
echo implode("", $grades), "\n";
```

```output
cab
abc
```

```notes
5 = "Keys out of order: not a list."
7 = "Reorders by key."
```
