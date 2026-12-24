+++
title = "From `php` to a running script"
npc = "Master Ottilie Vasser"
hello = [
  "Come in. In PHP a file is already a program: you write it, you run it, and it speaks.",
  "Speaking is easy. Telling the machine that something went wrong is the part we will practice.",
]
after = "Good. Keep strict types at the top, send errors to stderr with a failing code, and lint before you run."

[techniques.php-strict-types-everywhere]
name = "Strict types in every file"
desc = "Put `declare(strict_types=1);` right after `<?php` in each file. A scalar of the wrong type then raises a `TypeError` in calls made from that file, instead of being converted in silence."

[techniques.php-errors-to-stderr]
name = "Errors to STDERR, with a failing exit code"
desc = "Write a failure with `fwrite(STDERR, ...)` and end with `exit(1)` or another non-zero code. Normal output then carries only results, and a shell or CI sees that the script failed."

[techniques.php-lint-before-running]
name = "`php -l` before running"
desc = "`php -l file.php` reads the file and reports syntax errors without running it. It finds nothing that only happens at run time, such as a call to a function that does not exist."
+++

# A first script

- A PHP file starts with `<?php`, and `php file.php` runs it.
- `declare(strict_types=1);` goes right after the opening tag.
- A pure-PHP file has no closing `?>`.

## ideia.md

```md
# A first script
- PHP reads a file and runs it from top to bottom: no `main` function and no build step. `php hello.php` is enough.
- Code starts after `<?php`. Text outside PHP tags is sent to the output as it is, so a pure-PHP file has no closing `?>`.
- The script ends when the last line has run.
- `declare(strict_types=1);` must be the first statement of the file. With it, a call written in this file does not convert a scalar to the parameter's type: it throws a `TypeError`. The one widening allowed is `int` to `float`.
- Without it, PHP converts when it can: the text `"3"` passes where an `int` is expected.
- Every example runs on PHP 8.5, with errors and warnings shown on stderr.
- See the PHP manual, "PHP tags" and "Type declarations".
```

```notes
2 = "No `main`: the file is the program."
3 = "Text after a closing tag would be output too."
5 = "It is a setting of this file, not of the whole program."
```

## hello.php

```php
<?php

declare(strict_types=1);

echo "lamp lit\n";
echo "2 + 3 = ", 2 + 3, "\n";
```

```output
lamp lit
2 + 3 = 5
```

```notes
1 = "The opening tag: PHP code starts here."
3 = "First statement of the file."
5 = "`\\n` inside double quotes is a line break."
6 = "`echo` takes several values separated by commas."
```

## coercive.php

```php
<?php

// No strict_types here, to show what PHP does without it.
echo str_repeat("=", "4"), "\n";
echo "done\n";
```

```output
====
done
```

```notes
3 = "Only this example leaves the declaration out."
4 = "The text `\"4\"` is converted to the number 4."
```

## strict.php

```php
<?php

declare(strict_types=1);

echo "before\n";
echo str_repeat("=", "4"), "\n";
echo "after\n";
```

```output
before
Fatal error: Uncaught TypeError: str_repeat(): Argument #2 ($times) must be of type int, string given in strict.php:6
Stack trace:
#0 strict.php(6): str_repeat('=', '4')
#1 {main}
  thrown in strict.php on line 6
```

```notes
5 = "This line runs before the failing one."
6 = "A string where an `int` is expected: `TypeError`."
7 = "Never reached: an uncaught error ends the script."
```

## incident-headers.log

{{quiz:c1-incident-1}}

# Output: echo, printf and STDERR

- `echo` and `print` write text, and `printf` formats it.
- `sprintf` returns the formatted text instead of printing it.
- Errors go to `STDERR` with `fwrite`.

## ideia.md

```md
# Output: echo, printf and STDERR
- `echo` writes its values with nothing between them and no line break. It accepts several, separated by commas.
- `print` takes one value and returns 1, so it can appear inside an expression.
- `printf` fills a format: `%s` is text, `%d` a whole number, `%.2f` a number with two decimals.
- Between `%` and the letter come the padding and the width: `%05d` fills with zeros up to 5 characters, `%-10s` aligns left, and `%'*10s` fills with `*`.
- `sprintf` builds the same text and returns it, so you can store it.
- `PHP_EOL` is the line break of the system the script runs on.
- `fwrite(STDERR, "...")` writes to the error stream. `>` and `|` leave it out, and the terminal still shows it.
- See the PHP manual, "echo" and "sprintf".
```

```notes
4 = "The specifier letter says how to show the value."
5 = "The width counts every character, the point included."
8 = "Two streams: results and complaints."
```

## formats.php

```php
<?php

declare(strict_types=1);

$name = "map";
$count = 2;
$price = 9.5;
printf("%s x%d\n", $name, $count);
printf("[%06.2f] [%8.2f]\n", $price, $price);
printf("[%'*10s] [%-10s]\n", $name, $name);
$code = sprintf("%03d", 7);
echo $code . PHP_EOL;
print "done\n";
```

```output
map x2
[009.50] [    9.50]
[*******map] [map       ]
007
done
```

```notes
8 = "One value per specifier, in order."
9 = "Width 6 with zeros, then width 8 with spaces."
10 = "`'*` picks the padding character."
11 = "`sprintf` returns the text: nothing is printed here."
12 = "The dot joins two strings."
```

## streams.php

```php
<?php

declare(strict_types=1);

echo "report: start\n";
fwrite(STDERR, "warning: low disk\n");
echo "report: end\n";
```

```output
report: start
report: end
```

```notes
6 = "Goes to stderr, so it is not in the output below."
7 = "The script carries on: writing an error does not stop it."
```

## incident-price.log

{{quiz:c2-incident-1}}

# Exit codes and the syntax check

- `exit(n)` ends the script with a code; 0 means success.
- `php -l` checks the syntax without running the file.

## ideia.md

```md
# Exit codes and the syntax check
- When a script reaches its end, its exit code is 0, which means success.
- `exit(2);` ends the script at once with code 2. Nothing after it runs.
- A shell or CI judges a program by this code, not by the text it printed.
- Choose a non-zero code for each kind of failure you want to tell apart.
- `php -l file.php` reads and compiles the file without running it. It prints `No syntax errors detected`, or the first error it finds with its line.
- A parse error means that not one line of the file runs.
- Linting does not call anything, so a wrong function name still passes.
- See the PHP manual, "exit" and "Command line usage".
```

```notes
4 = "The code, not the message, is what tools read."
6 = "`-l` stands for lint."
8 = "Nothing in the file is executed."
```

## exit_code.php

```php
<?php

declare(strict_types=1);

echo "checking config\n";
$path = "";
if ($path === "") {
    fwrite(STDERR, "error: config path is empty\n");
    exit(2);
}
echo "config ok\n";
```

```output
checking config
exit status 2
```

```notes
8 = "The message goes to stderr."
9 = "The script stops here with code 2."
11 = "Skipped when the path is empty."
```

## broken.php

```php
<?php

declare(strict_types=1);

echo "start\n";
$total = 10
echo $total;
```

```output
Parse error: syntax error, unexpected token "echo" in broken.php on line 7
Errors parsing broken.php
```

```notes
6 = "The semicolon is missing."
7 = "The parser only notices at the next line."
```

## lint_passes.php

```php
<?php

declare(strict_types=1);

echo priceOf("lamp"), "\n";
```

```output
No syntax errors detected in lint_passes.php
```

```notes
5 = "`priceOf` does not exist, and linting cannot know it."
```

## trap_export.php

{{quiz:c3-trap-1}}

## incident-cron.log

{{quiz:c3-incident-1}}

# The command line and the web

- The same language runs in a terminal and behind a web server.
- `PHP_SAPI` says which one, and `$argv` holds the command line.

## ideia.md

```md
# The command line and the web
- A SAPI is the way PHP is plugged into the outside world. `php file.php` uses `cli`; a web server usually talks to `fpm-fcgi`.
- `PHP_SAPI` holds the name of the current one.
- In the CLI, `$argv` is the list of words of the command line and `$argc` is its length. `$argv[0]` is the script itself.
- In a web request there is no command line: data comes in `$_GET`, `$_POST` and `$_SERVER`.
- Web code must never `echo` an error to the visitor: it can reveal paths and data. Log it instead. Island 4 goes deep.
- On the web, the headers leave with the first output that is sent, so `header()` must run before that. With `output_buffering` on, echoed text waits in a buffer, and `header()` still works while nothing has been sent.
- See the PHP manual, "Command line usage".
```

```notes
2 = "Same language, different surroundings."
4 = "The first item is the script name, not the first argument."
7 = "Once output has been sent, it is too late for headers."
```

## sapi.php

```php
<?php

declare(strict_types=1);

echo PHP_SAPI, "\n";
echo $argc, "\n";
echo $argv[0], "\n";
```

```output
cli
1
sapi.php
```

```notes
5 = "`cli`, because a terminal runs it."
6 = "Only the script name: no arguments were given."
7 = "Item 0 is the script itself."
```

## arguments.php

```php
<?php

declare(strict_types=1);

function firstArgument(array $words): string
{
    return $words[1] ?? "(none)";
}

echo firstArgument($argv), "\n";
echo firstArgument(["tool.php", "report", "--all"]), "\n";
```

```output
(none)
report
```

```notes
7 = "`??` gives the fallback when item 1 does not exist."
10 = "Run with no arguments."
11 = "A hand-made list, as the shell would build it."
```

# Extra: two built-in tools

- `php -a` is an interactive shell for quick tries.
- `php -S` serves a folder, for development only.

## ideia.md

```md
# Two built-in tools
- `php -a` opens an interactive shell: type a statement, press enter and see the result. It needs the `readline` extension.
- `php -S localhost:8000 -t public` serves the folder `public` over HTTP, with no web server to install.
- The built-in server is made for development. The manual says not to use it in production.
- `php -v` shows the release, and `PHP_VERSION` holds it inside a script.
- These lessons run on PHP 8.5.
- See the PHP manual, "Interactive shell" and "Built-in web server".
```

```notes
3 = "`-t` sets the folder it serves."
4 = "One developer, one machine."
```

## try_it.sh

```bash
php -a
php -S localhost:8000 -t public
php -v
```

```notes
1 = "An interactive shell, not run here."
2 = "Stops when you press Ctrl+C."
3 = "Prints the release."
```

## version.php

```php
<?php

declare(strict_types=1);

echo PHP_VERSION, "\n";
echo PHP_VERSION_ID >= 80500 ? "8.5 or newer" : "older than 8.5", "\n";
```

```output
8.5.14
8.5 or newer
```

```notes
5 = "The release as text."
6 = "`PHP_VERSION_ID` is a number, easy to compare."
```
