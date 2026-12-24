+++
title = "Types, comparison and control flow"
npc = "Master Anselm Rooke"
hello = [
  "Sit. PHP will happily compare a number with a word and give you an answer.",
  "We will learn to ask what a value is, and to compare the way you mean.",
]
after = "Well done. Look at the type, compare with `===`, let `match` be strict, and divide with intention."

[techniques.php-triple-equals]
name = "`===` unless looseness is the point"
desc = "`==` converts values before comparing them; `===` also demands the same type. Use `===` and `!==` by default, and write the conversion yourself when two types must meet."

[techniques.php-match-over-switch]
name = "`match` instead of `switch`"
desc = "`match` compares strictly, returns a value, runs one arm with no fallthrough and throws `UnhandledMatchError` when nothing fits. `switch` compares loosely and falls through without `break`."

[techniques.php-var-dump-real-type]
name = "`var_dump` to see the real type"
desc = "When a value surprises you, `var_dump` it: it shows the type, the length of a string and the value. `echo` hides the difference between `\"5\"`, `5` and `5.0`."

[techniques.php-intdiv-for-whole-division]
name = "`intdiv` for whole division"
desc = "`/` returns a float when the result is not whole. `intdiv(a, b)` returns the integer quotient, cutting toward zero, and `%` gives the remainder."
+++

# Scalar types and looking at values

- PHP has `int`, `float`, `string`, `bool` and `null`.
- `var_dump` shows the type and the value.

## ideia.md

```md
# Scalar types and looking at values
- The scalar types are `int`, `float`, `string` and `bool`. `null` means no value.
- A variable has no declared type: it takes the type of what it holds.
- `var_dump` prints type and value, and the length of a string.
- `print_r` prints for people: `false` and `null` print nothing.
- `var_export` prints valid PHP, so `false` is the word `false`.
- `get_debug_type` returns the short name used in type declarations, such as `int` or `float`. The older `gettype` returns names like `integer` and `double`.
- In a condition, `false`, `""`, `"0"`, `0`, `0.0`, `[]` and `null` count as false. Other values count as true.
- See the PHP manual, "Types" and "Converting to boolean".
```

```notes
3 = "The type is decided by the value."
4 = "Your first tool when a value surprises you."
8 = "Only these, among common values, are false."
```

## dump.php

```php
<?php

declare(strict_types=1);

var_dump(42, "42", 4.0, true, null);
print_r(false);
print_r(null);
echo "|\n";
var_export(false);
echo "\n";
var_export("lamp");
echo "\n";
```

```output
int(42)
string(2) "42"
float(4)
bool(true)
NULL
|
false
'lamp'
```

```notes
5 = "One call, one line per value."
6 = "Prints nothing."
9 = "Prints the word `false`."
11 = "A string comes out with quotes."
```

## type_names.php

```php
<?php

declare(strict_types=1);

foreach ([7, 7.5, "7", null, []] as $value) {
    echo get_debug_type($value), " / ", gettype($value), "\n";
}
```

```output
int / integer
float / double
string / string
null / NULL
array / array
```

```notes
5 = "Five values of different types."
6 = "The new name on the left, the old on the right."
```

## incident-flag.log

{{quiz:c1-incident-1}}

# Comparison

- `==` converts before comparing, `===` also checks the type.
- PHP 8 compares a number with a non-numeric string as text.

## ideia.md

```md
# Comparison
- `===` is true when the value and the type are the same. `==` converts first.
- Two numeric strings are compared as numbers: `"1e3" == "1000"` is true. A numeric string is a number written as text, exponent form included.
- Since PHP 8, `0 == "a"` is false: the number becomes a string and the two texts are compared.
- `null == false` is true, `null === false` is false.
- `<=>` returns -1, 0 or 1: left smaller, equal or greater.
- `empty($x)` is true for any value that counts as false, or a missing variable.
- `isset($x)` is true when the variable exists and is not `null`.
- `hash_equals` compares two strings as texts, never as numbers. Use it for secrets.
- See the PHP manual, "Comparison Operators" and "PHP type comparison tables".
```

```notes
3 = "Numeric text is a number to `==`."
4 = "The rule that changed in PHP 8."
6 = "The base of `usort`."
```

## loose.php

```php
<?php

declare(strict_types=1);

var_dump(1 == "1", 1 === "1");
var_dump("1e3" == "1000", "abc" == "ABC");
var_dump(0 == "a", null == false);
echo 3 <=> 7, " ", "b" <=> "b", " ", 9 <=> 2, "\n";
```

```output
bool(true)
bool(false)
bool(true)
bool(false)
bool(false)
bool(true)
-1 0 1
```

```notes
5 = "Same digits, different types."
6 = "Numbers in disguise, then two texts that differ by case."
7 = "The PHP 8 rule, then `null`."
8 = "Three outcomes: -1, 0 and 1."
```

## empty_isset.php

```php
<?php

declare(strict_types=1);

$zero = "0";
$none = null;
var_dump(empty($zero), empty($none), empty($missing));
var_dump(isset($zero), isset($none), isset($missing));
```

```output
bool(true)
bool(true)
bool(true)
bool(true)
bool(false)
bool(false)
```

```notes
7 = "The string `\"0\"` counts as empty."
8 = "`null` is not set, though the variable exists."
```

## incident-token.log

{{quiz:c2-incident-1}}

# Numbers

- An `int` that passes its limit becomes a `float`.
- `intdiv` divides whole numbers, `%` gives the remainder.

## ideia.md

```md
# Numbers
- `int` is 64 bits on common systems, up to `PHP_INT_MAX`.
- Arithmetic that goes past that limit does not wrap: the result becomes a `float`, which keeps only about 15 to 17 significant digits.
- A `float` is binary, so `0.1 + 0.2` is not exactly `0.3`. Keep money in whole cents.
- With two integers, `/` returns an `int` only when the division is exact; otherwise a `float`.
- `intdiv(7, 2)` is 3, cut toward zero.
- `%` is the remainder of integers and keeps the sign of the left side. `fmod` does the same for floats.
- `is_numeric` says whether a value is a number or numeric text.
- See the PHP manual, "Integers" and "Floating point numbers".
```

```notes
3 = "Silent: no error and no warning."
5 = "The type of the result depends on the values."
8 = "Check input before doing sums with it."
```

## big_numbers.php

```php
<?php

declare(strict_types=1);

var_dump(PHP_INT_MAX);
var_dump(PHP_INT_MAX + 1);
var_dump(0.1 + 0.2 === 0.3);
var_dump(0.1 + 0.2);
```

```output
int(9223372036854775807)
float(9.223372036854776E+18)
bool(false)
float(0.30000000000000004)
```

```notes
5 = "The largest `int`."
6 = "One more: now a `float`."
7 = "Binary fractions, so not equal."
8 = "`var_dump` shows the extra digits."
```

## division.php

```php
<?php

declare(strict_types=1);

var_dump(6 / 3, 7 / 2);
echo intdiv(7, 2), " ", intdiv(-7, 2), "\n";
echo 7 % 3, " ", -7 % 3, " ", fmod(7.5, 2), "\n";
var_dump(is_numeric("1.5e3"), is_numeric("12 apples"));
```

```output
int(2)
float(3.5)
3 -3
1 -1 1.5
bool(true)
bool(false)
```

```notes
5 = "Exact gives `int`, otherwise `float`."
6 = "Both cut toward zero."
7 = "The sign follows the left side."
8 = "Exponent form is numeric; trailing words are not."
```

## incident-counter.log

{{quiz:c3-incident-1}}

# Control flow

- `match` is strict and returns a value; `switch` compares loosely.
- `break 2` leaves two loops at once.

## ideia.md

```md
# Control flow
- `if`, `elseif` and `else` work as usual.
- `match ($x) { 1, 2 => ..., default => ... }` compares with `===`, returns a value and runs only one arm.
- A `match` with no matching arm and no `default` throws `UnhandledMatchError`.
- `switch` compares with `==` and runs on into the next case until a `break`.
- `for`, `while` and `foreach` loop. `foreach` walks the items of an array.
- `break` leaves the loop or `switch`, and `break 2` leaves two levels.
- `continue` skips to the next turn.
- See the PHP manual, "match" and "switch".
```

```notes
3 = "One arm, no `break` needed."
4 = "An unknown value is an error, not silence."
5 = "Remember `break`, or the next case runs too."
```

## choose.php

```php
<?php

declare(strict_types=1);

foreach (["2", 2, 5] as $code) {
    try {
        echo match ($code) {
            2 => "two",
            "2" => "text two",
        }, "\n";
    } catch (\UnhandledMatchError $error) {
        echo $error->getMessage(), "\n";
    }
}
```

```output
text two
two
Unhandled match case 5
```

```notes
7 = "`match` is an expression: `echo` prints its result."
8 = "The type has to match too."
11 = "Nothing fits `5`, so it throws."
```

## loops.php

```php
<?php

declare(strict_types=1);

for ($row = 1; $row <= 3; $row++) {
    foreach ([1, 2, 3] as $column) {
        if ($row * $column === 4) {
            echo "found ", $row, " ", $column, "\n";
            break 2;
        }
    }
}
$left = 3;
while ($left > 0) {
    switch ($left) {
        case 3:
            echo "three\n";
        case 2:
            echo "two or after three\n";
            break;
        default:
            echo "one\n";
    }
    $left--;
}
```

```output
found 2 2
three
two or after three
two or after three
one
```

```notes
9 = "Leaves the `foreach` and the `for`."
17 = "No `break`: it falls into case 2."
20 = "This `break` leaves only the `switch`."
```

## trap_switch.php

{{quiz:c4-trap-1}}

# Extra: why PHP compares loosely

- Loose comparison served form input, which arrives as text.
- PHP 8 made the worst surprises stop.

## ideia.md

```md
# Why PHP compares loosely
- Data from a web request arrives as text. Early PHP converted it for you, so `"5" == 5` was convenient.
- The price was surprise. Before PHP 8, `0 == "hello"` was true, because the text became the number 0.
- The RFC "Saner string to number comparisons" changed this in PHP 8.0: a number and a non-numeric string now compare as text.
- Numeric strings still compare as numbers, so `"10" == "1e1"` stays true.
- `===` never converts, which is why it is the safe default.
- See the PHP manual, "Type Juggling".
```

```notes
3 = "Old code that relied on this may behave differently."
5 = "Only the mixed case changed."
```

## history.php

```php
<?php

declare(strict_types=1);

var_dump(0 == "hello", "10" == "1e1");
var_dump(100 == "1e2", "" == 0, null == 0);
```

```output
bool(false)
bool(true)
bool(true)
bool(false)
bool(true)
```

```notes
5 = "False now; the second is still true."
6 = "An empty string is not numeric; `null` still equals 0."
```
