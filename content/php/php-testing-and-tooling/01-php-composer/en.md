+++
title = "Composer, versions and autoloading"
npc = "Master Odete Crate"
hello = [
  "Nothing enters my storeroom without a label saying which batch it came from.",
  "You want parts? Tell me which ones you accept, and write down the ones you got.",
]
after = "Now you know what your project is made of, and who is allowed to run code while it is assembled."

[techniques.php-caret-for-libraries]
name = "Caret ranges for libraries"
desc = "A library accepts every compatible release, so it fits beside other packages."

[techniques.php-commit-composer-lock]
name = "Commit composer.lock"
desc = "An application records the exact versions it was tested with and installs only those."

[techniques.php-declare-platform-requirements]
name = "Declare ext- requirements"
desc = "Listing PHP and its extensions makes the install fail before the code does."

[techniques.php-composer-audit-in-ci]
name = "composer audit in CI"
desc = "The pipeline checks the locked versions against published advisories."
+++

# What composer.json asks for

- `composer.json` lists the packages a project accepts.
- A constraint is a range of versions, not one version.

## ideia.md

```md
# The shopping list
- `require` holds what the program needs to run; `require-dev` holds tools used only while developing and testing.
- `^2.1` means at least 2.1.0 and below 3.0.0.
- `~2.1.0` and `2.1.*` mean at least 2.1.0 and below 2.2.0; `~2.1` reaches up to below 3.0.0.
- Below 1.0 the caret is stricter: `^0.3` stops before 0.4.0.
- A project gets one version of each package, and it must satisfy every constraint on it.
- See the Composer docs, "Versions and constraints" and "The composer.json schema".
```

## composer.json

```json
{
    "require": {
        "php": "^8.5",
        "psr/log": "^3.0"
    },
    "require-dev": {
        "phpunit/phpunit": "^13.5"
    }
}
```

```notes
7 = "PHPUnit is a tool for the developer, not for the running program."
```

## caret_range.php

```php
<?php

declare(strict_types=1);

function allows(string $version, string $from, string $below): bool
{
    return version_compare($version, $from, '>=') && version_compare($version, $below, '<');
}

foreach (['2.0.9', '2.1.0', '2.8.3', '3.0.0'] as $version) {
    echo $version, allows($version, '2.1.0', '3.0.0') ? " yes" : " no", "\n";
}
```

```output
2.0.9 no
2.1.0 yes
2.8.3 yes
3.0.0 no
```

```notes
11 = "These bounds are what `^2.1` stands for."
```

## incident-logger.log

{{quiz:c1-incident-1}}

# The lock file

- `composer.lock` records the exact version of every installed package.
- `install` follows the record; `update` writes a new one.

## ideia.md

```md
# The delivery receipt
- `composer update` reads the constraints, picks the newest versions that fit and rewrites `composer.lock`.
- `composer install` installs exactly what the lock records.
- An application commits the lock, so laptop, CI and server run the same code.
- A deploy usually runs `composer install --no-dev --optimize-autoloader`.
- See the Composer docs, "Basic usage".
```

## deploy.sh

```bash
# on the server, after fetching the code
composer install --no-dev --optimize-autoloader
```

```notes
2 = "No development tools, and a class map that is faster to search."
```

## billing_composer.json

{{quiz:c2-trap-1}}

## incident-mailer.log

{{quiz:c2-incident-1}}

# Autoload and the platform

- PSR-4 turns a class name into a file path.
- `composer.json` can also require a PHP version and extensions.

## ideia.md

```md
# Where the boxes are
- With `"App\\": "src/"`, the class `App\Billing\Invoice` is looked for in `src/Billing/Invoice.php`.
- After editing the `autoload` section, run `composer dump-autoload`.
- `--classmap-authoritative` searches only the class map built in advance: a class added later is not found.
- `"php": "^8.5"` and `"ext-pdo_pgsql": "*"` are platform requirements: the install checks the machine.
- See the Composer docs, "Autoloader optimization".
```

## psr4_path.php

```php
<?php

declare(strict_types=1);

function pathFor(string $class): ?string
{
    $prefix = 'App\\';
    if (!str_starts_with($class, $prefix)) {
        return null;
    }
    $rest = substr($class, strlen($prefix));
    return 'src/' . str_replace('\\', '/', $rest) . '.php';
}

echo pathFor('App\\Billing\\Invoice'), "\n";
var_dump(pathFor('Vendor\\Invoice'));
```

```output
src/Billing/Invoice.php
NULL
```

```notes
8 = "The prefix of the namespace picks the folder."
```

## incident-invoice.log

{{quiz:c3-incident-1}}

# Code that arrives with a package

- Installing a dependency is trusting someone else.
- Check what is locked and limit what may run.

## ideia.md

```md
# Open the box carefully
- `composer audit` compares installed versions with published security advisories and fails when it finds one. Run it in CI.
- It also reports abandoned packages, which will get no fix.
- A plugin is a package whose code runs inside Composer; `allow-plugins` names the ones that may.
- The `scripts` of your own `composer.json` also run commands during `install` and `update`.
- See the Composer docs, "Command-line interface" (`audit`).
```

## allowed_plugins.json

```json
{
    "config": {
        "allow-plugins": {
            "phpstan/extension-installer": true
        }
    }
}
```

```notes
4 = "One plugin, named. Any other plugin stays switched off."
```

## ci_dependencies.sh

```bash
composer validate --no-check-publish
composer install
composer audit
```

```notes
1 = "`validate` also complains when the lock no longer matches `composer.json`."
```

## incident-build.log

{{quiz:c4-incident-1}}

# Extra: libraries are not applications

- A library is installed inside other projects.
- Its choices must leave them room.

## ideia.md

```md
# Parts for other workshops
- When an app requires a library, Composer reads the library's constraints and ignores the library's lock file.
- So many libraries leave the lock out of the repository.
- A library asks for ranges, usually with `^`, not for one exact release.
- A `repositories` entry can point Composer at a private repository for internal packages.
- In Lambdaria's Rust, `Cargo.toml` and `Cargo.lock` play these two roles; compare the master `rust-cargo-workspaces`.
```

## library_composer.json

```json
{
    "name": "acme/labels",
    "type": "library",
    "require": {
        "php": "^8.5",
        "psr/log": "^3.0"
    },
    "repositories": [
        {"type": "vcs", "url": "https://git.example.com/acme/fonts"}
    ]
}
```

```notes
8 = "Read only when this is the root project: apps must repeat it."
```
