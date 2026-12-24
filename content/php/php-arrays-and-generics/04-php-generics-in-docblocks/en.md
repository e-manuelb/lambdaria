+++
title = "Generics with PHPStan"
npc = "Master Percival Quill"
hello = [
  "PHP trusts any array. I do not.",
  "Write down what is inside, and let an analyser hold you to the promise.",
]
after = "Well done. Your docblocks are now true, because something checks them."

[techniques.php-analyse-docblock-types]
name = "Check docblocks with the analyser"
desc = "PHP ignores docblocks. Run PHPStan in CI so the types written in them are enforced."

[techniques.php-template-for-collections]
name = "`@template` for collections"
desc = "Declare a type parameter and use it in the signatures, so the analyser follows what goes in and what comes out."

[techniques.php-array-shape-at-boundary]
name = "Array shape only at the boundary"
desc = "Describe the shape of data that comes from outside, and turn it into a class right away."
+++

# No generics at run time

- For an array, PHP enforces only that it is an `array`; its content is free.
- A tool enforces the content, before the code runs.

## ideia.md

```md
# What PHP enforces
- `function f(array $x)` accepts any array: of ints, of strings, mixed or with `null`.
- A native type such as `int $n` is checked at run time and throws `TypeError`.
- Docblocks such as `/** @param list<int> $ids */` are only comments to PHP.
- PHPStan reads them. From level 6 it requires the content type of every array.
- See the PHPStan documentation, "Rule Levels" and "PHPDoc Types".
```

```notes
3 = "PHP does not read them."
4 = "The analyser does."
```

## anything.php

```php
<?php

declare(strict_types=1);

/** @param array<mixed> $items */
function kinds(array $items): string
{
    return implode(" ", array_map(gettype(...), $items));
}

echo kinds([1, "1", null, 1.5]), "\n";
```

```output
integer string NULL double
```

```notes
8 = "One array, four types."
```

## bare.php

```php
<?php

declare(strict_types=1);

function sum(array $prices): int
{
    $t = 0;
    foreach ($prices as $p) {
        $t += $p;
    }

    return $t;
}
```

```output
 ------ ----------------------------------------------------------------------- 
  Line   bare.php                                                               
 ------ ----------------------------------------------------------------------- 
  5      Function sum() has parameter $prices with no value type specified in   
         iterable type array.                                                   
         🪪  missingType.iterableValue                                          
         💡  See:                                                               
         https://phpstan.org/blog/solving-phpstan-no-value-type-specified-in-i  
         terable-type                                                           
 ------ ----------------------------------------------------------------------- 


 [ERROR] Found 1 error                                                          
```

```notes
5 = "What is inside is not stated."
```

## incident-checkout.log

{{quiz:c1-incident-1}}

# Types in docblocks

- `list<T>`, `array<K, V>` and array shapes describe the content.
- `@template` names the type that varies.

## ideia.md

```md
# Lists, maps, shapes and templates
- `list<int>` is an array keyed 0, 1, 2; `array<string, int>` is a map; `array{id: int, total: float}` fixes the keys.
- `@template T` declares a type parameter; `@param list<T>` and `@return T|null` use it.
- PHPStan works out `T` at each call, from the arguments. With different arguments, `T` becomes their union.
- `mixed` accepts everything but forgets the type on the way out.
- See the PHPStan documentation, "Generics".
```

```notes
2 = "The type goes in and comes out."
```

## wrong_list.php

```php
<?php

declare(strict_types=1);

/** @param list<int> $ages */
function oldest(array $ages): int
{
    return $ages === [] ? 0 : max($ages);
}

echo oldest([30, "41"]), "\n";
```

```output
 ------ -------------------------------------------------------------------- 
  Line   wrong_list.php                                                      
 ------ -------------------------------------------------------------------- 
  11     Parameter #1 $ages of function oldest expects list<int>, array{30,  
         '41'} given.                                                        
         🪪  argument.type                                                   
 ------ -------------------------------------------------------------------- 


 [ERROR] Found 1 error                                                          
```

```notes
11 = "The second position is text."
```

## template.php

```php
<?php

declare(strict_types=1);

/**
 * @template T
 * @param list<T> $items
 * @return T|null
 */
function head(array $items): mixed
{
    return $items[0] ?? null;
}

echo head(["hi", "x"]), " ", head([42]), "\n";
```

```output
hi 42
```

```notes
6 = "The name of the type that varies."
```

## orders.php

{{quiz:c2-trap-1}}

# A typed collection

- A generic class holds the array and the rules.
- The analyser checks every `add`.

## ideia.md

```md
# A class with `@template`
- `@template T` on the class holds for all methods; `@var list<T>` marks the property.
- `@implements IteratorAggregate<int, T>` and `@return Iterator<int, T>` give the key and value of `foreach`.
- The user writes `/** @var Bag<string> $b */` or lets the constructor set `T`.
- Data from outside, such as JSON, can change unseen by the analyser: check the keys where it enters and build a class.
- See the PHPStan documentation, "Generics".
```

```notes
2 = "Two parameters: key and value."
```

## bag.php

```php
<?php

declare(strict_types=1);

/**
 * @template T
 * @implements IteratorAggregate<int, T>
 */
final class Bag implements IteratorAggregate
{
    /** @var list<T> */
    private array $items = [];

    /** @param T $item */
    public function add(mixed $item): void
    {
        $this->items[] = $item;
    }

    /** @return Iterator<int, T> */
    public function getIterator(): Iterator
    {
        return new ArrayIterator($this->items);
    }
}

/** @var Bag<string> $fruit */
$fruit = new Bag();
$fruit->add("kiwi");
$fruit->add("fig");
foreach ($fruit as $f) {
    echo strtoupper($f), " ";
}
echo "\n";
```

```output
KIWI FIG 
```

```notes
20 = "`foreach` gives back a `T`."
```

## wrong_bag.php

```php
<?php

declare(strict_types=1);

/** @template T */
final class Bag
{
    /** @var list<T> */
    public array $items = [];

    /** @param T $item */
    public function add(mixed $item): void
    {
        $this->items[] = $item;
    }
}

/** @var Bag<string> $s */
$s = new Bag();
$s->add(7);
```

```output
 ------ --------------------------------------------------------------------- 
  Line   wrong_bag.php                                                        
 ------ --------------------------------------------------------------------- 
  20     Parameter #1 $item of method Bag<string>::add() expects string, int  
         given.                                                               
         🪪  argument.type                                                    
 ------ --------------------------------------------------------------------- 


 [ERROR] Found 1 error                                                          
```

```notes
20 = "An `int` in a bag of strings."
```

## incident-profile.log

{{quiz:c3-incident-1}}

# Variance and `class-string`

- A box of `Cat` is not, on its own, a box of `Animal`.
- `class-string<T>` ties the class name to the object created.

## ideia.md

```md
# What can stand for what
- By default `T` is invariant: `Box<Cat>` does not fit where `Box<Animal>` is asked for.
- `@template-covariant T` allows it, for classes that only hand `T` out.
- `@template T of object`, `@param class-string<T>` and `@return T` say: the class asked for is the class returned.
- When array keys become a contract spread through the code, a small class states it better.
- See the PHPStan documentation, "Generics".
```

```notes
1 = "The default is the most cautious."
```

## invariant.php

```php
<?php

declare(strict_types=1);

abstract class Animal {}
final class Cat extends Animal {}

/** @template T */
final class Box
{
    /** @param T $item */
    public function __construct(public mixed $item) {}
}

/** @param Box<Animal> $box */
function look(Box $box): void {}

/** @var Box<Cat> $cats */
$cats = new Box(new Cat());
look($cats);
```

```output
 ------ ----------------------------------------------------------------------- 
  Line   invariant.php                                                          
 ------ ----------------------------------------------------------------------- 
  20     Parameter #1 $box of function look expects Box<Animal>, Box<Cat>       
         given.                                                                 
         🪪  argument.type                                                      
         💡  Template type T on class Box is not covariant. Learn more: https:/  
         /phpstan.org/blog/whats-up-with-template-covariant                     
 ------ ----------------------------------------------------------------------- 


 [ERROR] Found 1 error                                                          
```

```notes
20 = "The analyser refuses."
```

## factory.php

```php
<?php

declare(strict_types=1);

final class Notice
{
    public function text(): string { return "notice"; }
}

/**
 * @template T of object
 * @param class-string<T> $class
 * @return T
 */
function make(string $class): object
{
    return new $class();
}

echo make(Notice::class)->text(), "\n";
```

```output
notice
```

```notes
13 = "The return follows the name asked for."
```

## incident-mailer.log

{{quiz:c4-incident-1}}

# Extra: why there are no native generics

- Checking generic types at run time would cost something on every call.
- That is why PHP left the check to analysers.

## ideia.md

```md
# The cost
- A native generic would have to carry the type in every object and check every write.
- Arrays are values and may hold millions of items; checking them all on each call would be expensive.
- The object of a class with `@template` does not remember the `T` used.
- The analyser pays the cost once, outside execution.
```

```notes
3 = "`instanceof` sees only the class."
```

## at_runtime.php

```php
<?php

declare(strict_types=1);

/** @template T */
final class Box
{
    /** @param T $v */
    public function __construct(public mixed $v) {}
}

$a = new Box(1);
$b = new Box("um");
echo get_class($a), " ", get_class($b), "\n";
```

```output
Box Box
```

```notes
14 = "The same class for both."
```
