+++
title = "Strings, bytes and encoding"
npc = "Master Octave Glyph"
hello = [
  "You count letters. PHP counts bytes. One of you will be surprised.",
  "Say which you mean, and check what arrives before you cut it.",
]
after = "Cleanly lettered. Count characters with `mb_*`, check the encoding at the door, and let value objects print themselves."

[techniques.php-mb-functions-for-text]
name = "`mb_*` functions for text"
desc = "`strlen`, `substr` and `strtoupper` work on bytes. `mb_strlen`, `mb_substr` and `mb_strtoupper` work on characters of a multibyte encoding such as UTF-8."

[techniques.php-validate-utf8-at-input]
name = "Check the encoding at the door"
desc = "`mb_check_encoding($text, \"UTF-8\")` says whether the bytes form valid text. Refuse or convert bad input where it arrives."

[techniques.php-stringable-value-objects]
name = "`Stringable` for values that print"
desc = "A value object with `__toString` owns its written form, so every place that prints it shows the same text."
+++

# A string is bytes

- `strlen` counts bytes, not letters.
- In UTF-8 an accented letter takes more than one byte.

## ideia.md

```md
# A string is bytes
- A PHP string is a row of bytes. It does not know which encoding they are in.
- `strlen` counts bytes. `$s[0]` is one byte.
- UTF-8 uses 1 byte for plain ASCII letters and 2 to 4 for the others.
- So "café" is 4 letters and 5 bytes.
- `bin2hex` shows the bytes, two hex digits each.
- The `mb_*` functions, such as `mb_strlen`, `mb_substr` and `mb_strtoupper`, work in characters instead.
- See the PHP manual, "Details of the String Type".
```

```notes
3 = "Position means byte position."
4 = "The accented letter is the longer one."
6 = "The way to look when text looks wrong."
```

## bytes.php

```php
<?php

declare(strict_types=1);

$word = "café";
echo strlen($word), " ", $word[0], " ", bin2hex("é"), "\n";
echo bin2hex($word[3]), "\n";
echo strlen("cafe"), "\n";
```

```output
5 c c3a9
c3
4
```

```notes
6 = "Five bytes, and `é` is `c3a9`."
7 = "Index 3 is half of the letter."
8 = "Plain ASCII: bytes and letters agree."
```

## report.php

```php
<?php

declare(strict_types=1);

foreach (["Ana", "João"] as $name) {
    echo str_pad($name, 6, "."), "|\n";
}
```

```output
Ana...|
João.|
```

```notes
6 = "`str_pad` counts bytes: the accented name gets one dot less."
```

## incident-preview.log

{{quiz:c1-incident-1}}

# Text with mbstring

- `mb_*` functions count characters.
- Bytes from outside may not be valid UTF-8.

## ideia.md

```md
# Text with mbstring
- `mb_strlen`, `mb_substr` and `mb_strtoupper` work in characters. The default encoding is UTF-8.
- `mb_str_pad` (PHP 8.3) pads by characters; `mb_trim` (PHP 8.4) also removes Unicode spaces.
- `trim` only knows ASCII whitespace.
- `mb_check_encoding` says whether a string is valid in an encoding.
- `mb_convert_encoding` translates from one encoding to another, such as ISO-8859-1 to UTF-8.
- See the PHP manual, "Multibyte String".
```

```notes
2 = "Use these for names, titles and messages."
4 = "A non-breaking space survives `trim`."
5 = "Ask before you trust."
```

## letters.php

```php
<?php

declare(strict_types=1);

$city = "são joão";
echo mb_strlen($city), " ", strlen($city), "\n";
echo mb_strtoupper($city), "\n";
echo mb_substr($city, 0, 3), "|\n";
echo mb_str_pad("João", 6, "."), "|\n";
$spaced = "\u{00A0}hi\u{00A0}";
echo strlen(trim($spaced)), " ", strlen(mb_trim($spaced)), "\n";
```

```output
8 10
SÃO JOÃO
são|
João..|
6 2
```

```notes
6 = "Eight characters in ten bytes."
10 = "`\\u{00A0}` is a non-breaking space."
11 = "Only `mb_trim` removes it."
```

## checking.php

```php
<?php

declare(strict_types=1);

$good = "maçã";
$bad = "ma\xE7\xE3";
var_dump(mb_check_encoding($good, "UTF-8"), mb_check_encoding($bad, "UTF-8"));
echo mb_convert_encoding($bad, "UTF-8", "ISO-8859-1"), "\n";
```

```output
bool(true)
bool(false)
maçã
```

```notes
6 = "The bytes of an older encoding, ISO-8859-1."
8 = "Name the source encoding to convert."
```

## trap_mirror.php

{{quiz:c2-trap-1}}

# Building strings

- Double quotes read variables; single quotes do not.
- Heredoc and nowdoc hold several lines.

## ideia.md

```md
# Building strings
- Inside double quotes, `$name` and `{$order->total}` are replaced. Inside single quotes nothing is.
- Braces also serve array entries: `{$row['id']}`.
- Heredoc (`<<<TXT`) behaves like double quotes; nowdoc (`<<<'TXT'`) like single quotes.
- `sprintf` formats numbers; `implode` joins a list with a separator.
- Appending with `.=` in a loop is fine: the string grows in place.
- See the PHP manual, "Strings" and "Heredoc".
```

```notes
2 = "Braces say where the expression ends."
4 = "The quotes around the label decide."
6 = "No need for a builder class."
```

## interpolation.php

```php
<?php

declare(strict_types=1);

$item = "rope";
$stock = ["rope" => 3];
echo "item: $item\n";
echo "left: {$stock['rope']} {$item}s\n";
echo 'raw: {$item}', "\n";
$lines = [];
foreach ($stock as $name => $count) {
    $lines[] = sprintf("%s=%02d", $name, $count);
}
echo implode("; ", $lines), "\n";
```

```output
item: rope
left: 3 ropes
raw: {$item}
rope=03
```

```notes
8 = "Braces separate the variable from the `s`."
9 = "Single quotes keep the text as typed."
12 = "Two digits, padded with zero."
```

## blocks.php

```php
<?php

declare(strict_types=1);

$guest = "Bia";
echo <<<TXT
    Hello, $guest.
    Your room is ready.
    TXT;
echo "\n";
echo <<<'TXT'
    Hello, $guest.
    TXT;
echo "\n";
```

```output
Hello, Bia.
Your room is ready.
Hello, $guest.
```

```notes
6 = "Heredoc: variables are replaced."
9 = "The closing line's indentation is removed from every line."
11 = "Nowdoc: nothing is replaced."
```

## incident-mail.log

{{quiz:c3-incident-1}}

# Searching and printing

- `str_contains` and friends answer yes or no.
- An object with `__toString` can be printed.

## ideia.md

```md
# Searching and printing
- `str_contains`, `str_starts_with` and `str_ends_with` return a `bool`. They compare bytes.
- `explode(",", $text, 2)` gives at most 2 pieces: the last one keeps the rest.
- `strcmp` returns a negative, zero or positive number, for sorting. For equality use `===`.
- A class with `__toString` implements `Stringable`, so its objects work where a string is read.
- With strict types a `Stringable` object passed to a `string` parameter is refused; `(string)` converts it.
- See the PHP manual, "Stringable".
```

```notes
3 = "A limit protects the last field."
4 = "Ordering, not equality."
6 = "The cast is explicit."
```

## search.php

```php
<?php

declare(strict_types=1);

$line = "theme=dark=high";
var_dump(str_contains($line, "dark"), str_starts_with($line, "Theme"));
[$key, $value] = explode("=", $line, 2);
echo $key, " | ", $value, "\n";
echo strcmp("apple", "banana") <=> 0, " ", strcmp("b", "b"), "\n";
```

```output
bool(true)
bool(false)
theme | dark=high
-1 0
```

```notes
6 = "Case matters."
7 = "Two pieces: the second keeps its `=`."
9 = "Only the sign is meaningful."
```

## stringable.php

```php
<?php

declare(strict_types=1);

final readonly class Plate implements Stringable
{
    public function __construct(private string $letters, private int $number)
    {
    }

    public function __toString(): string
    {
        return sprintf("%s-%04d", mb_strtoupper($this->letters), $this->number);
    }
}

$plate = new Plate("abc", 42);
echo "car ", $plate, "\n";
echo str_replace("-", " ", (string) $plate), "\n";
```

```output
car ABC-0042
ABC 0042
```

```notes
11 = "The one place that decides the written form."
18 = "`echo` asks the object for its text."
19 = "Cast when a function wants a `string`."
```

## incident-search.log

{{quiz:c4-incident-1}}

# Extra: locale-aware formatting

- `intl` knows how each place writes numbers and money.
- Say the locale; do not build the format by hand.

## ideia.md

```md
# Locale-aware formatting
- The `intl` extension offers `NumberFormatter`, built from a locale such as `pt_BR` or `en_US`.
- `formatCurrency` takes the amount and a currency code such as `BRL` or `USD`.
- The locale decides the separators and the place of the symbol; the currency code decides which money it is.
- The result is UTF-8 and may hold a non-breaking space, so compare it with care.
- See the PHP manual, "NumberFormatter".
```

```notes
3 = "Code and locale are separate choices."
5 = "A space that is not the ASCII space."
```

## money.php

```php
<?php

declare(strict_types=1);

foreach (["pt_BR", "en_US"] as $locale) {
    $formatter = new NumberFormatter($locale, NumberFormatter::CURRENCY);
    $text = (string) $formatter->formatCurrency(1234.5, "BRL");
    echo $locale, ": ", $text, " (", mb_strlen($text), ")\n";
}
```

```output
pt_BR: R$ 1.234,50 (11)
en_US: R$1,234.50 (10)
```

```notes
6 = "One formatter per locale."
7 = "The same money, written two ways."
```
