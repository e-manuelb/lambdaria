+++
title = "Classes, readonly and enums"
npc = "Master Lucan Mintwell"
hello = [
  "A class is a mould. What matters is what may change after the casting.",
  "Make the object complete at birth, and give your choices names the engine can check.",
]
after = "Well cast. Promote, freeze, copy with changes, and let an enum hold every closed list."

[techniques.php-readonly-promotion]
name = "Constructor promotion with `readonly`"
desc = "Writing `public readonly` in the constructor parameters declares, assigns and freezes the property in one line, so the object is complete and cannot be changed later."

[techniques.php-clone-with-changes]
name = "`clone()` with changes instead of setters"
desc = "`clone($object, [\"name\" => $value])` returns a new object with the changes, leaving the original as it was for everyone who holds it."

[techniques.php-enum-over-string-constants]
name = "Enums instead of string constants"
desc = "An enum lists every valid value. A parameter typed with it cannot receive a typo, and a `match` over it shows which cases are handled."

[techniques.php-try-from-for-input]
name = "`tryFrom` for untrusted input"
desc = "`from` throws a `ValueError` for an unknown value. `tryFrom` returns `null`, so text from outside can be refused with an ordinary check."
+++

# Constructor promotion

- A constructor can declare and fill properties at once.
- A named constructor gives a creation rule a name.

## ideia.md

```md
# Constructor promotion
- A visibility word on a constructor parameter turns it into a property: declaration and assignment in one.
- `final` on a class forbids children. Make it the default, and open a class only on purpose.
- `private` hides a property from outside. Start there and widen when needed.
- A named constructor is a static method that builds the object, such as `Price::free()`.
- With a `private` constructor, the named ones are the only way in.
- See the PHP manual, "Constructor Promotion".
```

```notes
2 = "No separate list of properties."
3 = "Closed unless you decide otherwise."
5 = "The name says which rule built it."
```

## promotion.php

```php
<?php

declare(strict_types=1);

final class Seat
{
    public function __construct(
        private string $row,
        private int $number = 1,
    ) {
    }

    public function label(): string
    {
        return $this->row . "-" . $this->number;
    }
}

echo (new Seat("C", 4))->label(), "\n";
echo (new Seat(number: 9, row: "F"))->label(), "\n";
```

```output
C-4
F-9
```

```notes
8 = "`private`: property and parameter in one."
20 = "Named arguments work with promotion."
```

## named.php

```php
<?php

declare(strict_types=1);

final class Temperature
{
    private function __construct(private float $celsius)
    {
    }

    public static function fromFahrenheit(float $value): self
    {
        return new self(($value - 32) * 5 / 9);
    }

    public function show(): string
    {
        return number_format($this->celsius, 1) . " C";
    }
}

echo Temperature::fromFahrenheit(212)->show(), "\n";
```

```output
100.0 C
```

```notes
7 = "Nobody outside can call `new`."
11 = "The only door, with a name."
22 = "Reads as a sentence."
```

# Readonly and clone

- A `readonly` property is written once.
- To change a value, make a copy with the change.

## ideia.md

```md
# Readonly and clone
- `readonly` allows one write, from inside the class. A second write throws an `Error`.
- `readonly class` makes every property readonly.
- PHP 8.5 lets `clone` receive new values: `clone($point, ["x" => 5])` returns a copy with `x` changed.
- That form writes properties from where it is called, so a `readonly` property is changed by a method of the class.
- `readonly` freezes the property, not what it points to: an object held by it can still change.
- See the PHP manual, "Readonly properties", and the RFC "Clone with v2".
```

```notes
2 = "Once, and never again."
4 = "The original stays as it was."
6 = "The limit of the promise."
```

## readonly.php

```php
<?php

declare(strict_types=1);

final class Receipt
{
    public function __construct(public readonly int $total)
    {
    }
}

/** @return array<string, mixed> */
function requestedChanges(): array
{
    return ["total" => 1];
}

$receipt = new Receipt(70);
echo $receipt->total, "\n";
try {
    foreach (requestedChanges() as $name => $value) {
        $receipt->$name = $value;
    }
} catch (Error $error) {
    echo $error->getMessage(), "\n";
}
echo $receipt->total, "\n";
```

```output
70
Cannot modify readonly property Receipt::$total
70
```

```notes
7 = "Public to read, written only inside the class."
22 = "A write from outside is refused."
27 = "Nothing changed."
```

## copy.php

```php
<?php

declare(strict_types=1);

final readonly class Ticket
{
    public function __construct(
        public string $holder,
        public int $seat,
    ) {
    }

    public function movedTo(int $seat): self
    {
        return clone($this, ["seat" => $seat]);
    }
}

$first = new Ticket("Ana", 3);
$second = $first->movedTo(8);
echo $first->seat, " ", $second->seat, " ", $second->holder, "\n";
```

```output
3 8 Ana
```

```notes
5 = "Every property is readonly."
15 = "A copy with one value changed."
21 = "The first ticket is untouched."
```

## incident-discount.log

{{quiz:c2-incident-1}}

## trap_cart.php

{{quiz:c2-trap-1}}

# Enums

- An enum is a closed list of values.
- A backed enum ties each case to a string or an int.

## ideia.md

```md
# Enums
- `enum Color { case Red; case Blue; }` is a pure enum: each case is an object of the type.
- `enum Level: string` is backed: each case has a scalar `value`.
- Enums may have methods, constants and interfaces, but no properties.
- `Level::cases()` returns all the cases in order.
- `Level::from("low")` returns the case or throws `ValueError`; `tryFrom` returns `null` instead.
- A `match` over an enum without `default` fails loudly on a case you forgot.
- See the PHP manual, "Enumerations".
```

```notes
3 = "The value is what goes to a database or a form."
5 = "Good for listing options."
6 = "Two ways in, two behaviours on a bad value."
```

## levels.php

```php
<?php

declare(strict_types=1);

enum Level: string
{
    case Low = "low";
    case High = "high";

    public function color(): string
    {
        return match ($this) {
            self::Low => "green",
            self::High => "red",
        };
    }
}

foreach (Level::cases() as $level) {
    echo $level->name, " ", $level->value, " ", $level->color(), "\n";
}
```

```output
Low low green
High high red
```

```notes
7 = "Each case carries its stored value."
12 = "No `default`: a new case must be handled."
19 = "The list comes from the enum itself."
```

## from_input.php

```php
<?php

declare(strict_types=1);

enum Size: int
{
    case Small = 1;
    case Large = 3;
}

var_dump(Size::tryFrom(3));
var_dump(Size::tryFrom(2));
try {
    Size::from(2);
} catch (ValueError $error) {
    echo $error->getMessage(), "\n";
}
```

```output
enum(Size::Large)
NULL
2 is not a valid backing value for enum Size
```

```notes
11 = "A known value gives the case."
12 = "An unknown one gives `null`."
14 = "`from` insists, and throws."
```

## incident-status.log

{{quiz:c3-incident-1}}

# Hooks and visibility

- A property can run code when read or written.
- Reading may be public while writing stays private.

## ideia.md

```md
# Hooks and visibility
- PHP 8.4 property hooks: `get` computes a value on read, `set` checks or changes it on write.
- Hooks replace pairs of getter and setter methods, and the caller keeps plain property syntax.
- A property with only a `get` hook that reads other properties stores nothing.
- `public private(set)` lets anyone read and only the class write.
- PHP 8.4 also allows `new Name()->method()` without extra parentheses.
- See the PHP manual, "Property Hooks" and "Asymmetric Property Visibility".
```

```notes
2 = "Code on the property, not around it."
4 = "Computed every time."
5 = "Two visibilities on one property."
```

## hooks.php

```php
<?php

declare(strict_types=1);

final class Parcel
{
    public string $city {
        set => ucfirst(trim($value));
    }

    public string $label {
        get => "to " . $this->city;
    }

    public function __construct(string $city)
    {
        $this->city = $city;
    }
}

$parcel = new Parcel("  recife ");
echo $parcel->label, "\n";
$parcel->city = "natal";
echo $parcel->label, "\n";
```

```output
to Recife
to Natal
```

```notes
8 = "Every write passes here."
12 = "Built on each read."
23 = "Plain assignment, and the hook runs."
```

## visibility.php

```php
<?php

declare(strict_types=1);

final class Counter
{
    public private(set) int $visits = 0;

    public function visit(): static
    {
        $this->visits++;
        return $this;
    }
}

echo new Counter()->visit()->visit()->visits, "\n";
```

```output
2
```

```notes
7 = "Read anywhere, write only here."
16 = "No parentheses around `new` (PHP 8.4)."
```

## incident-stockroom.log

{{quiz:c4-incident-1}}

# Extra: traits and abstract classes

- A trait copies methods into a class.
- An abstract class shares code and demands the rest.

## ideia.md

```md
# Traits and abstract classes
- A `trait` is a block of methods and properties that a class takes in with `use`. It is not a type.
- Two classes using one trait share code, not a parent: no `instanceof` on the trait.
- An `abstract` class cannot be built. It may leave `abstract` methods for children.
- An interface only states what must exist. A class may implement many, but extends one class.
- Prefer a small interface at a boundary, and a trait for a little repeated code.
- See the PHP manual, "Traits" and "Class Abstraction".
```

```notes
3 = "Reuse without a type relation."
4 = "A half-built base."
5 = "One parent, many promises."
```

## mixins.php

```php
<?php

declare(strict_types=1);

trait Greets
{
    public function greet(): string
    {
        return "hello from " . $this->name();
    }

    abstract public function name(): string;
}

abstract class Worker
{
    abstract public function role(): string;
}

final class Baker extends Worker
{
    use Greets;

    public function name(): string
    {
        return "Bia";
    }

    public function role(): string
    {
        return "baker";
    }
}

$baker = new Baker();
echo $baker->greet(), ", ", $baker->role(), "\n";
var_dump(get_parent_class($baker), class_uses($baker));
```

```output
hello from Bia, baker
string(6) "Worker"
array(1) {
  ["Greets"]=>
  string(6) "Greets"
}
```

```notes
12 = "The trait asks the class for this."
22 = "The methods are copied in."
37 = "The parent is a type; the trait is only listed."
```
