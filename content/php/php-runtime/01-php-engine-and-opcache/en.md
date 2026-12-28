+++
title = "The PHP engine and OPcache"
npc = "Master Ramiro Biela"
hello = [
  "Before any line runs, someone has to read the whole file and assemble the parts.",
  "Come to the engine room: what is built once, and what repeats on every request.",
]
after = "Now you know what the engine keeps, when it looks again and when tuning it will not help."

[techniques.php-reload-opcache-on-deploy]
name = "Renew OPcache on deploy"
desc = "When the server no longer checks files, shipping code ends by renewing the cache of whoever serves it."

[techniques.php-size-the-opcache]
name = "Size OPcache"
desc = "Find which limit filled up, memory or number of files, and raise that one."

[techniques.php-measure-before-jit]
name = "Measure before turning on JIT"
desc = "See where the request spends its time before expecting a gain from machine code."
+++

# From text to opcodes

- PHP does not run the text of the file: it compiles it first.
- Tokens, tree and opcodes are the three shapes of your code.

## idea.md

```md
# The engine room
- The lexer cuts the text into tokens: words, variables, numbers, signs.
- The parser arranges the tokens into a tree (AST). Only it knows whether the order makes sense.
- The compiler turns the tree into opcodes, the instructions of the virtual machine, the Zend Engine.
- A file is compiled as a whole before its first line runs.
- `PhpToken::tokenize` shows the first step from inside PHP itself.
- See the PHP manual, "PhpToken".
```

```panel
kind = "flow"
title = "From file to execution"
steps = [
  "file text",
  "tokens",
  "tree (AST)",
  "opcodes",
  "the virtual machine runs",
]
```

## tokens.php

```php
<?php

declare(strict_types=1);

$source = '<?php $price = 40 + 2; // with shipping';

foreach (PhpToken::tokenize($source) as $token) {
    if (!$token->isIgnorable()) {
        echo $token->getTokenName(), ' ', $token->text, "\n";
    }
}
```

```output
T_VARIABLE $price
= =
T_LNUMBER 40
+ +
T_LNUMBER 2
; ;
```

```notes
7 = "`tokenize` is static and returns one object per token."
8 = "Whitespace, comments and the opening `<?php` are ignorable."
```

# Compile once: OPcache

- OPcache keeps the opcodes in shared memory.
- It saves compiling, not running.

## idea.md

```md
# The part already assembled
- Without a cache, every request reads, parses and compiles again each file it loads.
- With OPcache, the opcodes stay in the memory of the running PHP processes, and the next request reuses them.
- Since PHP 8.5 OPcache is part of every PHP; `opcache.enable` and `opcache.enable_cli` still switch it on and off.
- On the command line it is off by default (`opcache.enable_cli=0`).
- `opcache_get_status(false)` reports the state without listing files; it returns `false` when the cache is off.
- See the PHP manual, "OPcache" and "Runtime Configuration".
```

## status.php

```php
<?php

declare(strict_types=1);

$status = opcache_get_status(false);

if ($status === false) {
    echo "cache off\n";
    exit(1);
}

echo implode("\n", array_keys($status)), "\n\n";

foreach (['opcache_enabled', 'cache_full', 'restart_pending'] as $name) {
    echo $name, ': ', var_export($status[$name], true), "\n";
}
```

```output
opcache_enabled
cache_full
restart_pending
restart_in_progress
memory_usage
interned_strings_usage
opcache_statistics
jit

opcache_enabled: true
cache_full: false
restart_pending: false
```

```notes
5 = "With `false`, the list of files is left out."
12 = "The sections of the report, among them `memory_usage` and `opcache_statistics`."
```

# In production

- In production PHP may stop looking at the files.
- The cache has two sizes: memory and number of files.

## idea.md

```md
# Settings of the house
- With `opcache.validate_timestamps=1`, the default, PHP checks whether a file changed, at most every `opcache.revalidate_freq` seconds.
- With `0`, it checks nothing: what was compiled stays until the cache is renewed.
- So the deploy ends by reloading PHP-FPM, after all the new files are in place.
- `opcache.memory_consumption` (in MB) is the memory for compiled code.
- `opcache.max_accelerated_files` limits how many files fit; PHP uses the first prime of an internal list that is equal or larger.
- `opcache_statistics` shows the keys used and the maximum; `memory_usage`, the free memory.
- `opcache_reset` empties the cache from code.
```

## production.ini

```ini
[opcache]
opcache.enable=1
opcache.memory_consumption=192
opcache.max_accelerated_files=20000
opcache.validate_timestamps=0
```

```notes
5 = "Only with a deploy that renews the cache."
```

## deploy.sh

```bash
rsync -a --delete build/ /srv/app/
systemctl reload php8.5-fpm
```

```notes
1 = "Files first."
2 = "Then the reload; the service name varies with the distribution."
```

## deploy_cache.php

{{quiz:c3-trap-1}}

## incident-half.log

{{quiz:c3-incident-1}}

## incident-cache-full.log

{{quiz:c3-incident-2}}

# Preload and JIT

- Preloading loads classes when the server starts.
- The JIT translates opcodes into machine code.

## idea.md

```md
# Two boosts
- `opcache.preload` names a script that runs once, when the server starts; what it compiles is available to every request.
- Changing preloaded code requires restarting PHP.
- The JIT is off by default (`opcache.jit=disable`); `tracing` compiles the paths that run the most.
- The machine code goes into a space of its own, of size `opcache.jit_buffer_size`.
- The gain shows in heavy computation done in PHP. A request that spends its time waiting for a database or the network barely changes.
- See the PHP manual, "Preloading", and the RFC "Make OPcache a non-optional part of PHP".
- Compare: the Lambdaria Rust server is compiled ahead of time, with `cargo build --release` in `crates/server/Dockerfile`.
```

## preload.php

```php
<?php

declare(strict_types=1);

foreach (glob(__DIR__ . '/classes/*.php') ?: [] as $file) {
    opcache_compile_file($file);
}
```

```notes
6 = "Compiles and stores, without running the file."
```

## reforcos.ini

```ini
opcache.preload=/srv/app/preload.php
opcache.preload_user=www-data
opcache.jit=tracing
opcache.jit_buffer_size=64M
```

```panel
kind = "table"
title = "Where the time of a request goes"
header = ["Work", "Does the JIT help?"]
rows = [
  ["arithmetic in PHP loops", "a lot"],
  ["waiting for the database", "no"],
]
```

## incident-jit.log

{{quiz:c4-incident-1}}

# Extra: inside a value

- The engine keeps each value in a zval.
- PHP 7 became much faster by changing these structures.

## idea.md

```md
# Zvals
- A zval holds the value and its type; the variable name only points at it. That is why the type can change.
- Integers, floats and booleans fit inside the zval itself.
- Strings, arrays and objects are separate structures that the zval refers to.
- In PHP 5, each zval was usually allocated separately in memory.
- PHP 7 removed that allocation for simple values and made arrays compact: less memory and fewer trips to it.
- See the PHP manual, "Reference Counting Basics".
```

## types.php

```php
<?php

declare(strict_types=1);

$value = 7;
echo get_debug_type($value), "\n";

$value = 7 / 2;
echo get_debug_type($value), "\n";

$value = [$value];
echo get_debug_type($value), "\n";
```

```output
int
float
array
```

```notes
8 = "The same variable now holds a value of another type."
```
