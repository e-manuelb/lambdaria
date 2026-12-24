+++
title = "Namespaces, files and autoloading"
npc = "Master Cassian Mordaunt"
hello = [
  "Two classes can share a name, as two streets can, if you say which town.",
  "Today we give every name an address and let PHP fetch the file when it needs it.",
]
after = "Good. One namespace per module, `require` for what you cannot do without, and let an autoloader find the classes."

[techniques.php-namespace-per-module]
name = "A namespace per module"
desc = "Give each module its own namespace, such as `Shop\\Billing`. Equal class names stop colliding, and the full name says where the code belongs."

[techniques.php-autoload-over-require]
name = "Autoload instead of `require` chains"
desc = "Register an autoloader, or use Composer's, so each class is loaded when first used. A new class needs no new `require` line anywhere."

[techniques.php-require-for-essentials]
name = "`require` for what the program needs"
desc = "Load a file the script cannot run without with `require` or `require_once`, using a path built from `__DIR__`. A missing file then stops the run at once."
+++

# Namespaces

- A namespace gives a class, function or constant a longer name.
- `use` brings a name in, and `\` starts at the root.

## ideia.md

```md
# Namespaces
- `namespace Shop\Orders;` comes right after `declare`. Everything declared below belongs to it.
- A class name written without a leading `\` is read relative to the current namespace, wherever it appears: after `new`, in a type or in `catch`.
- `use Shop\Billing\Invoice;` lets you write `Invoice`. `as` gives it another name.
- A leading `\` means the full name from the root, as in `\ArrayObject`.
- For functions and constants, PHP looks in the current namespace first and then in the global one. Classes have no such second step.
- `Invoice::class` is the full name as text.
- See the PHP manual, "Namespaces overview" and "Using namespaces: Basics".
```

```notes
2 = "One line, and the whole file moves in."
4 = "`use` is only a short name in this file."
```

## names.php

```php
<?php

declare(strict_types=1);

namespace Shop\Orders;

const UNIT = "kg";

final class Order
{
}

function weigh(int $kilos): string
{
    return $kilos . " " . UNIT;
}

$list = new \ArrayObject([1, 2]);
echo Order::class, "\n";
echo weigh(3), "\n";
echo count($list), " ", strlen("crate"), "\n";
```

```output
Shop\Orders\Order
3 kg
2 5
```

```notes
18 = "`\\`: the built-in class, not one of this namespace."
21 = "`count` and `strlen` are found in the global namespace."
```

## aliases.php

```php
<?php

declare(strict_types=1);

namespace Billing {
    final class Label
    {
        public string $text = "invoice 7";
    }
}

namespace Parcel {
    final class Label
    {
        public string $text = "box 7";
    }
}

namespace Shop {
    use Billing\Label;
    use Parcel\Label as BoxLabel;

    echo (new Label())->text, "\n";
    echo (new BoxLabel())->text, "\n";
}
```

```output
invoice 7
box 7
```

```notes
5 = "Braces allow several namespaces in one file, used here only to show both."
21 = "The second `Label` gets another name."
```

## incident-rounding.log

{{quiz:c1-incident-1}}

# Loading files

- `require` and `include` run another file.
- `_once` loads a file only the first time.

## ideia.md

```md
# Loading files
- `require` and `include` read another file and run it at that point. The file may `return` a value, which the statement gives back.
- If the file is missing, `include` raises warnings and gives `false`, and the script goes on. `require` stops it with a fatal error.
- `require_once` and `include_once` skip a file that has already been loaded.
- `__DIR__` is the folder of the current file. A path that starts with `./` is read from the working directory of the process instead, the one `getcwd()` returns.
- See the PHP manual, "require" and "include".
```

```notes
3 = "The difference shows only when something is wrong."
5 = "Build paths from the file, not from where you ran it."
```

## once.php

```php
<?php

declare(strict_types=1);

file_put_contents(__DIR__ . "/bell.php", "<?php echo \"ding\\n\";\n");
require_once __DIR__ . "/bell.php";
require_once __DIR__ . "/bell.php";
echo "again:\n";
require __DIR__ . "/bell.php";
```

```output
ding
again:
ding
```

```notes
5 = "The example writes the small file it loads."
7 = "Already loaded, so nothing happens."
9 = "Plain `require` runs it again."
```

## missing.php

```php
<?php

declare(strict_types=1);

$theme = include __DIR__ . "/theme.php";
var_dump($theme);
echo "still running\n";
require __DIR__ . "/theme.php";
echo "never printed\n";
```

```output
bool(false)
still running
Warning: include(theme.php): Failed to open stream: No such file or directory in missing.php on line 5
Warning: include(): Failed opening 'theme.php' for inclusion (include_path='.:/usr/local/lib/php') in missing.php on line 5
Warning: require(theme.php): Failed to open stream: No such file or directory in missing.php on line 8
Fatal error: Uncaught Error: Failed opening required 'theme.php' (include_path='.:/usr/local/lib/php') in missing.php:8
Stack trace:
#0 {main}
  thrown in missing.php on line 8
```

```notes
5 = "No such file: two warnings and `false`."
8 = "The same miss is now fatal."
```

## incident-rates.log

{{quiz:c2-incident-1}}

# Autoloading

- An autoloader loads a class the first time it is used.
- PSR-4 maps namespaces to folders.

## ideia.md

```md
# Autoloading
- `spl_autoload_register` takes a callable. PHP calls it with the full class name, without a leading `\`, when code needs a class that is not defined yet.
- The callable turns the name into a path and requires the file.
- PSR-4 is the agreed rule: a namespace prefix stands for a base folder, each further part of the name is a subfolder, and the last one is the file, one class per file.
- With `App\` mapped to `src/`, the tree `src/Mail/Sender.php` holds `App\Mail\Sender`.
- See the PHP manual, "Autoloading Classes", and PSR-4, Autoloader.
```

```notes
2 = "Lazy: nothing loads until a class is needed."
4 = "The whole mapping in one sentence."
```

## autoload.php

```php
<?php

declare(strict_types=1);

file_put_contents(__DIR__ . "/Lamp.php", "<?php namespace App; class Lamp {}\n");
spl_autoload_register(static function (string $class): void {
    echo "asked for ", $class, "\n";
    $name = substr(strrchr($class, "\\"), 1);
    require __DIR__ . "/" . $name . ".php";
});
echo "before\n";
var_dump(class_exists("App\\Lamp"));
var_dump(class_exists("App\\Lamp"));
echo "after\n";
```

```output
before
asked for App\Lamp
bool(true)
bool(true)
after
```

```notes
6 = "The autoloader is only registered here, not run."
12 = "First time the class is needed: PHP asks for it."
13 = "Already defined: no second call."
```

## trap_invoice.php

{{quiz:c3-trap-1}}

## incident-release.log

{{quiz:c3-incident-1}}

# Constants

- `const` is fixed when the file is compiled, `define` when it runs.
- Class constants can be typed and `final`.

## ideia.md

```md
# Constants
- `const LIMIT = 3;` at the top level or in a class takes a constant expression: no variables and no ordinary function calls.
- `define("LIMIT", $value)` is a function call, so it can sit inside an `if` and take a value computed at run time.
- A name given to `define` is global unless the string carries a namespace.
- A class constant is read with `Class::NAME`. Inside the class, `self::NAME` means the class where that line is written, and `static::NAME` the class the call was made on.
- Since PHP 8.3 a class constant can have a type: `const int MAX = 3;`.
- `final const` cannot be redefined by a child class.
- See the PHP manual, "Class Constants" and "define".
```

```notes
2 = "Fixed values that the compiler already knows."
7 = "`final` locks the value for child classes."
```

## constants.php

```php
<?php

declare(strict_types=1);

const SHIFT_HOURS = 8;
const WEEK_HOURS = SHIFT_HOURS * 5;

$port = (int) "8080";
if (!defined("APP_PORT")) {
    define("APP_PORT", $port);
}
echo WEEK_HOURS, " ", APP_PORT, "\n";

final class Gate
{
    public const string STATE = "shut";

    public static function describe(): string
    {
        return "the gate is " . self::STATE;
    }
}

echo Gate::STATE, "\n";
echo Gate::describe(), "\n";
```

```output
40 8080
shut
the gate is shut
```

```notes
6 = "A constant may be built from another."
10 = "The value comes from a variable, so `define`."
16 = "A typed class constant."
```

# Extra: Composer's autoloader

- Composer writes the autoloader from `composer.json`.
- One `require` replaces a chain of them.

## ideia.md

```md
# Extra: Composer's autoloader
- Under `autoload.psr-4`, `composer.json` says which prefix lives in which folder.
- `composer dump-autoload` writes `vendor/autoload.php`, and `composer install` does it too.
- The entry script requires that one file. Before autoloading, each file listed by hand the files it needed, in the right order.
- Autoloading works by the names of classes, interfaces, traits and enums. Other code, such as plain functions, is listed under `autoload.files`.
- Island 7 covers Composer itself. See the PHP manual, "Autoloading Classes", and PSR-4, Autoloader.
```

```notes
2 = "The mapping lives in one place."
4 = "Order stops mattering."
```

## composer.json

```json
{
    "autoload": {
        "psr-4": {
            "App\\": "src/"
        }
    }
}
```

```notes
4 = "The prefix ends with a backslash, doubled in JSON."
```

## on_demand.php

```php
<?php

declare(strict_types=1);

file_put_contents(__DIR__ . "/Map.php", "<?php class Map {}\n");
file_put_contents(__DIR__ . "/Compass.php", "<?php class Compass {}\n");
spl_autoload_register(static function (string $class): void {
    require __DIR__ . "/" . $class . ".php";
});
class_exists("Map");
foreach (["Map", "Compass"] as $name) {
    echo $name, " ", var_export(class_exists($name, false), true), "\n";
}
```

```output
Map true
Compass false
```

```notes
10 = "Only this class is ever used."
12 = "`false` asks without triggering the autoloader."
```
