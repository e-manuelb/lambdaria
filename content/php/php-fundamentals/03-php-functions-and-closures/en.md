+++
title = "Functions and closures"
npc = "Master Rosalind Ferrier"
hello = [
  "A function is a promise about what goes in and what comes out. Write the promise down.",
  "Then we will pass functions around like any other value, and see what they carry with them.",
]
after = "Nicely done. Name the arguments that hide their meaning, keep short functions short, and refer to functions as code, not as text."

[techniques.php-named-arguments-for-flags]
name = "Named arguments for unclear booleans"
desc = "A call such as `run(true, false)` says nothing to a reader. Writing `run(dryRun: true, notify: false)` shows what each value means, binds it by name and survives a change of order."

[techniques.php-arrow-fn-one-expression]
name = "Arrow functions for one expression"
desc = "`fn ($x) => $x * $rate` returns the value of its one expression and reads outer variables without `use`. Keep longer logic in a `function` with braces."

[techniques.php-first-class-callables]
name = "First-class callables instead of strings"
desc = "`strlen(...)` or `$this->format(...)` builds a `Closure` from real code. Tools can follow the name, a private method stays reachable inside its class, and a misspelling shows where it is written."
+++

# Parameters, returns and names

- Parameters and returns can declare types.
- A call may name its arguments: `name: value`.

## ideia.md

```md
# Parameters, returns and names
- A parameter may declare a type and a default: `int $copies = 1`. The return type follows a colon, and `void` returns nothing.
- `?string` says which values are accepted: text or `null`. Whether the argument may be left out is decided by the default.
- The default is used when the call leaves the argument out.
- A named argument is written `name: value`. Named ones come after positional ones, in any order, and may skip defaults in the middle.
- The name is part of the contract: renaming a parameter breaks the calls that use it.
- Two booleans side by side say little at the call. Named arguments make each one readable.
- See the PHP manual, "Function arguments" and the RFC "Named Arguments".
```

```notes
2 = "The colon and type after the parentheses is the return type."
5 = "Names let a call skip what it does not need."
```

## signature.php

```php
<?php

declare(strict_types=1);

function shelfLabel(string $item, int $copies = 1, ?string $note = null): string
{
    $text = $item . " x" . $copies;
    return $note === null ? $text : $text . " (" . $note . ")";
}

echo shelfLabel("rope"), "\n";
echo shelfLabel("rope", 3, "dry shelf"), "\n";
echo shelfLabel(note: "fragile", item: "lens"), "\n";
```

```output
rope x1
rope x3 (dry shelf)
lens x1 (fragile)
```

```notes
5 = "One required parameter and two with defaults."
13 = "Any order, and `copies` keeps its default."
```

## flags.php

```php
<?php

declare(strict_types=1);

function export(string $file, bool $header = true, bool $compress = false): string
{
    return $file . " header=" . var_export($header, true) . " compress=" . var_export($compress, true);
}

echo export("sales.csv", false, true), "\n";
echo export("sales.csv", compress: true), "\n";
```

```output
sales.csv header=false compress=true
sales.csv header=true compress=true
```

```notes
10 = "Which flag is which? The reader has to open the function."
11 = "This one explains itself."
```

## incident-archive.log

{{quiz:c1-incident-1}}

# Variadics, spread and references

- `...` collects extra arguments or spreads an array.
- `&` lets a function change the caller's variable.

## ideia.md

```md
# Variadics, spread and references
- `int ...$values` as the last parameter gathers the remaining arguments into an array of `int`s.
- At the call, `...$array` passes the items as separate arguments.
- When the array has string keys, each key is used as the name of an argument. `array_values` returns the values of an array without its keys.
- `&$value` in the parameter list passes the variable itself, so a change inside the function is seen outside.
- Nothing at the call shows that. Prefer returning the new value.
- See the PHP manual, "Function arguments".
```

```notes
2 = "One name, any number of arguments."
4 = "Keys and parameter names must agree."
```

## variadic.php

```php
<?php

declare(strict_types=1);

function heaviest(int ...$weights): int
{
    return $weights === [] ? 0 : max($weights);
}

function address(string $city, string $street): string
{
    return $street . ", " . $city;
}

$crates = [12, 40, 7];
echo heaviest(), " ", heaviest(5, 9), " ", heaviest(...$crates), "\n";
echo address(...["street" => "Pier 3", "city" => "Porto"]), "\n";
```

```output
0 9 40
Pier 3, Porto
```

```notes
5 = "Zero or more integers."
16 = "Three calls: none, two and a spread array."
17 = "String keys become names."
```

## reference.php

```php
<?php

declare(strict_types=1);

function addStamp(string &$letter): void
{
    $letter .= " [stamped]";
}

function stamped(string $letter): string
{
    return $letter . " [stamped]";
}

$note = "hello";
$copy = stamped($note);
echo $note, " | ", $copy, "\n";
addStamp($note);
echo $note, "\n";
```

```output
hello | hello [stamped]
hello [stamped]
```

```notes
5 = "`&`: the caller's variable."
16 = "The original is left alone."
18 = "The call looks harmless and changes `$note`."
```

## incident-options.log

{{quiz:c2-incident-1}}

# Closures

- A closure is a function held in a value.
- It takes outer variables with `use`, or by itself in an arrow function.

## ideia.md

```md
# Closures
- `function (int $n) use ($rate): int { ... }` is a closure. `use` lists the outer variables it may see.
- `use ($rate)` copies the value at the moment the closure is created.
- `use (&$rate)` shares the variable, in both directions.
- `fn (int $n): int => $n * $rate` is an arrow function: one expression, whose value is returned.
- An arrow function needs no `use`: it takes the outer variables it mentions, by value.
- `static fn` or `static function` does not bind `$this`, which is right when the body does not use it.
- See the PHP manual, "Anonymous functions" and "Arrow Functions".
```

```notes
3 = "The copy is taken when the closure is born."
5 = "Short functions, short syntax."
```

## capture.php

```php
<?php

declare(strict_types=1);

$greeting = "hi";
$frozen = function (string $name) use ($greeting): string {
    return $greeting . " " . $name;
};
$live = function (string $name) use (&$greeting): string {
    return $greeting . " " . $name;
};
$greeting = "bye";
echo $frozen("Iris"), "\n";
echo $live("Iris"), "\n";
```

```output
hi Iris
bye Iris
```

```notes
6 = "A copy of `$greeting` as it is now."
9 = "A link to the variable itself."
12 = "Changed after both closures exist."
```

## arrow.php

```php
<?php

declare(strict_types=1);

$rate = 3;
$lengths = [2, 5, 9];
$costs = array_map(static fn (int $metres): int => $metres * $rate, $lengths);
$long = array_filter($lengths, static fn (int $metres): bool => $metres > 4);
echo implode(",", $costs), "\n";
echo implode(",", $long), "\n";
```

```output
6,15,27
5,9
```

```notes
7 = "`$rate` comes in with no `use`."
8 = "The filter keeps the items where the function says `true`."
```

## trap_cart.php

{{quiz:c3-trap-1}}

# Callables and the pipe

- `strlen(...)` turns a function into a value.
- `|>` sends a value through one function after another.

## ideia.md

```md
# Callables and the pipe
- A callable is anything you can call. A closure is one, and so is a string holding a function name, such as `"trim"`.
- `trim(...)`, with three dots and nothing else, builds a `Closure` from the function. The dots are part of the syntax.
- It also works with methods: `$printer->line(...)` and `Money::parse(...)`.
- Written inside a class, `$this->clean(...)` keeps access to private methods, and the name is code that tools can follow.
- `$value |> $callable` (PHP 8.5) calls the callable with the value as its only argument, and the result goes to the next step.
- A step that needs more arguments is an arrow function, written between parentheses.
- See the PHP manual, "First class callable syntax", and the RFC "Pipe operator v3".
```

```notes
3 = "Three dots, no arguments: a reference, not a call."
6 = "Each step takes exactly one value."
```

## callables.php

```php
<?php

declare(strict_types=1);

final class Badge
{
    public function show(string $name): string
    {
        return "<" . $name . ">";
    }
}

$badge = new Badge();
$size = strlen(...);
echo $size("lantern"), "\n";
echo implode(" ", array_map($badge->show(...), ["Rui", "Lia"])), "\n";
```

```output
7
<Rui> <Lia>
```

```notes
14 = "A `Closure` that calls `strlen`."
16 = "A method of an object, passed as a value."
```

## pipe.php

```php
<?php

declare(strict_types=1);

$slug = "  Night Market  "
    |> trim(...)
    |> strtolower(...)
    |> (fn (string $s): string => str_replace(" ", "-", $s));
echo $slug, "\n";
```

```output
night-market
```

```notes
6 = "The text goes in as the only argument."
8 = "`str_replace` needs three, so an arrow function holds the other two."
```

## incident-export.log

{{quiz:c4-incident-1}}

# Extra: closures as constants and bind

- PHP 8.5 accepts some closures where only constants could go.
- `Closure::bind` gives a closure another object and class.

## ideia.md

```md
# Extra: closures as constants and bind
- Since PHP 8.5, a constant expression may hold a closure: a parameter default, a class constant, an attribute argument.
- The closure must be a `static function` with no `use`; an arrow function is not accepted. A first-class callable of a function, such as `strrev(...)`, also works.
- `Closure::bind($closure, $object, Some::class)` returns a copy whose `$this` is the object and whose private access is that of the class.
- `$closure->bindTo($object, Some::class)` does the same.
- Frameworks and test tools use it. Application code rarely should.
- See the PHP manual, "Closure::bind", and the RFC "Closures in constant expressions".
```

```notes
3 = "No state from outside can sneak in."
4 = "The third argument chooses the class scope."
```

## defaults.php

```php
<?php

declare(strict_types=1);

function sortBy(array $words, Closure $key = static function (string $w): int {
    return strlen($w);
}): array
{
    usort($words, static fn (string $a, string $b): int => $key($a) <=> $key($b));
    return $words;
}

echo implode(" ", sortBy(["harbor", "ox", "quill"])), "\n";
echo implode(" ", sortBy(["harbor", "ox", "quill"], strrev(...))), "\n";
```

```output
ox quill harbor
quill harbor ox
```

```notes
5 = "A closure as a default value."
14 = "Another key: the reversed word."
```

## bind.php

```php
<?php

declare(strict_types=1);

final class Diary
{
    private string $entry = "rain at noon";
}

$read = function (): string {
    return $this->entry;
};
echo Closure::bind($read, new Diary(), Diary::class)(), "\n";
```

```output
rain at noon
```

```notes
11 = "`$this` has no value until the closure is bound."
13 = "Bound to the object, with the class's private access."
```
