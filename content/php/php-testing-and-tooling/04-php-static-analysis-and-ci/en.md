+++
title = "Static analysis and CI"
npc = "Inspector Bento Lintel"
hello = [
  "I read the blueprint before anyone lays a brick. Cheaper that way.",
  "And I do not negotiate with a crack because it was here yesterday.",
]
after = "Now the machine reads your code before your users do, and it stops the line when it must."

[techniques.php-analyse-strict-without-baseline-growth]
name = "A high level and a shrinking baseline"
desc = "New code meets a strict level, and the list of old findings never grows."

[techniques.php-narrow-with-checks]
name = "Narrow with real checks"
desc = "A test in the code tells the analyser the type and protects the program too."

[techniques.php-deprecations-fail-the-build]
name = "Deprecations fail the build"
desc = "A warning about the next version stops the pipeline while it is still cheap to fix."
+++

# Reading without running

- A static analyser finds mistakes without running the program.
- Its level says how strict it is.

## ideia.md

```md
# The blueprint
- PHPStan reads the code and its types, and reports what cannot be right. It runs nothing.
- Levels go from 0 to 10, each adding checks; `max` means the highest one.
- A finding names the file, the line and the type problem.
- A clean report speaks about types, not about everything the program will meet.
- See the PHPStan docs, "Rule Levels" and "Command Line Usage".
```

## level_five.php

```php
<?php

declare(strict_types=1);

final class Ticket
{
    public function __construct(public readonly string $holder) {}
}

function findTicket(int $id): ?Ticket
{
    return $id === 1 ? new Ticket('Iara') : null;
}

echo findTicket(2)->holder;
```

```output
 [OK] No errors                                                                 
```

```notes
15 = "Level 5 does not mind that the result may be `null`."
```

## level_eight.php

```php
<?php

declare(strict_types=1);

final class Ticket
{
    public function __construct(public readonly string $holder) {}
}

function findTicket(int $id): ?Ticket
{
    return $id === 1 ? new Ticket('Iara') : null;
}

echo findTicket(2)->holder;
```

```output
 ------ ------------------------------------------------ 
  Line   level_eight.php                                 
 ------ ------------------------------------------------ 
  15     Cannot access property $holder on Ticket|null.  
         🪪  property.nonObject                          
 ------ ------------------------------------------------ 


 [ERROR] Found 1 error                                                          
```

```notes
15 = "The same line, now reported."
```

## incident-null.log

{{quiz:c1-incident-1}}

# Telling the analyser

- Checks in the code narrow a type.
- A comment can claim what the code never proves.

## ideia.md

```md
# Proof, not promise
- After `if ($x === null) { return; }` or an `instanceof` test, the analyser knows the type that is left.
- `@phpstan-assert` on a checking function tells the analyser what is true after it returns.
- `assert(...)` also narrows, but configuration can switch it off at run time.
- An inline `@var` is taken mostly on trust: keep it as the last resort.
- See the PHPStan docs, "Narrowing Types".
```

## assert_int.php

```php
<?php

declare(strict_types=1);

/** @phpstan-assert int $value */
function assertInt(mixed $value): void
{
    if (!is_int($value)) {
        throw new InvalidArgumentException('not an integer');
    }
}

/** @param array<string, mixed> $row */
function seats(array $row): int
{
    assertInt($row['seats']);
    return $row['seats'] + 1;
}

echo seats(['seats' => 4]), "\n";
```

```output
5
```

```notes
16 = "After this call, the value is an `int` for the analyser too."
```

## owner_report.php

{{quiz:c2-trap-1}}

# Old findings and new warnings

- A baseline lets an old project start analysing today.
- A deprecation is notice given ahead of a removal.

## ideia.md

```md
# The list of cracks
- A baseline is a file that records the findings that exist today, so only new ones fail.
- It is a debt: it should only shrink. New code gets no entry.
- A deprecation warns that something will change or go. Report all errors (`E_ALL`) in CI.
- PHPUnit can be told to fail on deprecations, not only to list them.
- Your code can raise a message with `trigger_error`, at a level it picks: `E_USER_NOTICE`, `E_USER_WARNING` or `E_USER_DEPRECATED`.
- See the PHPStan docs, "The Baseline".
```

## old_helper.php

```php
<?php

declare(strict_types=1);

#[\Deprecated(message: 'use formatPrice', since: '2.0')]
function money(int $cents): string
{
    return number_format($cents / 100, 2);
}

echo money(1250), "\n";
```

```output
12.50
Deprecated: Function money() is deprecated since 2.0, use formatPrice in old_helper.php on line 11
```

```notes
11 = "The call still works; the message is the warning."
```

## incident-baseline.log

{{quiz:c3-incident-1}}

# The pipeline

- CI runs the same checks on every change.
- A step that fails must stop the merge.

## ideia.md

```md
# The inspection line
- Cheap checks go first: `composer validate`, `composer audit`, `php -l`, then PHPStan and PHPUnit.
- A step fails when its command exits with a code other than zero.
- PER Coding Style describes how PHP code is laid out; a formatter applies it, and CI only checks.
- In Lambdaria's Rust, `cargo clippy --all-targets -- -D warnings` in `.github/workflows/ci.yml` does this job.
- See PER Coding Style.
```

## checks.yml

```yaml
steps:
  - run: composer validate --no-check-publish
  - run: composer install
  - run: composer audit
  - run: find src tests -name '*.php' -print0 | xargs -0 -n1 php -l
  - run: vendor/bin/phpstan analyse --level 8 src tests
  - run: vendor/bin/phpunit --fail-on-deprecation tests
```

```notes
5 = "`xargs` exits with an error if any file fails to parse."
```

## incident-deploy.log

{{quiz:c4-incident-1}}

# Extra: other tools

- Analysers are not the only programs that read PHP.
- Some rewrite it.

## ideia.md

```md
# More inspectors
- Psalm is another static analyser, with its own levels and annotations.
- Rector rewrites code by rules, which helps to move a large project to a new PHP version.
- A rewrite is a change like any other: review it and test it.
```

## upgrade.sh

```bash
# show what Rector would change, then apply it
vendor/bin/rector process --dry-run
vendor/bin/rector process
```

```notes
2 = "A dry run prints the diff and leaves the files alone."
```
