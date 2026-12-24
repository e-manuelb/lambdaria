<?php

declare(strict_types=1);

// The name check of the PHP runner (ADR 034, "PHP"). Reads the example files
// given as arguments with PHP's own tokenizer and prints, as JSON, what each
// one refers to outside itself and PHP:
//
//   {"<file>": {"names": [...], "requires": [...], "dynamic": [<line>, ...],
//               "claimed": [...]}}
//
// "claimed" lists the file's own namespaces that installed packages already
// use: inside one, a short name loads that package's class.
//
// It reads the examples as tokens: no example code is run. It does load
// Composer's autoloader, when it is there, to learn what packages declare.

/** The names PHP itself declares, and their namespaces, in lowercase. */
function internalNames(): array
{
    $names = array_merge(
        get_declared_classes(),
        get_declared_interfaces(),
        get_declared_traits(),
        get_defined_functions()['internal'],
        array_keys(get_defined_constants()),
    );
    $known = [];
    foreach ($names as $name) {
        $parts = explode('\\', strtolower($name));
        while ($parts !== []) {
            $known[implode('\\', $parts)] = true;
            array_pop($parts);
        }
    }
    return $known;
}

/**
 * What installed packages declare: the classes of Composer's class list, and
 * the functions, constants and classes their `files` entries declare, which no
 * class list holds. It runs those package files, as every example that
 * requires the autoloader does.
 */
function installedNames(string $vendor): array
{
    if (!is_file("$vendor/autoload.php")) {
        return [];
    }
    $declared = fn (): array => array_merge(
        get_declared_classes(),
        get_declared_interfaces(),
        get_declared_traits(),
        get_defined_functions()['user'],
        array_keys(get_defined_constants()),
    );
    $before = $declared();
    require "$vendor/autoload.php";
    return array_merge(
        array_keys(require "$vendor/composer/autoload_classmap.php"),
        array_values(array_diff($declared(), $before)),
    );
}

/**
 * The tokens of a file, as PHP's parser reads them: a keyword used as a name
 * (`function namespace()`, `X::use`) comes back as a plain `T_STRING`, so it
 * is not taken for a declaration, an import or a `require`.
 */
function tokens(string $code): array
{
    try {
        return PhpToken::tokenize($code, TOKEN_PARSE);
    } catch (CompileError) {
        // A file that does not parse runs none of its code (the lessons have
        // such examples on purpose): the raw tokens are enough.
        return PhpToken::tokenize($code);
    }
}

function scan(string $code, array $internal, array $installed): array
{
    $tokens = array_values(array_filter(
        tokens($code),
        fn (PhpToken $t): bool => !$t->is([T_WHITESPACE, T_COMMENT, T_DOC_COMMENT]),
    ));
    $count = count($tokens);
    $text = fn (int $i): string => $i < $count ? $tokens[$i]->text : '';
    // Punctuation, not a piece of a string or of inline HTML with the same
    // text: a one-character token's id is its character code.
    $is = fn (int $i, string $char): bool => $i < $count && $tokens[$i]->id === ord($char);

    $namespaces = [];
    $aliases = [];
    $names = [];
    $requires = [];
    $dynamic = [];
    $current = '';
    // One entry per open brace: true for the braces of a namespace.
    $braces = [];

    for ($i = 0; $i < $count; $i++) {
        $token = $tokens[$i];
        if ($token->is(T_NAMESPACE)) {
            $current = '';
            // Imports end with their namespace.
            $aliases = [];
            if ($i + 1 < $count && $tokens[$i + 1]->is([T_STRING, T_NAME_QUALIFIED])) {
                $current = $text(++$i);
                $namespaces[] = $current;
            }
            if ($text($i + 1) === '{') {
                $braces[] = true;
                $i++;
            }
        } elseif ($is($i, '{') || $token->is([T_CURLY_OPEN, T_DOLLAR_OPEN_CURLY_BRACES])) {
            $braces[] = false;
        } elseif ($is($i, '}')) {
            array_pop($braces);
        } elseif ($token->is(T_USE) && !in_array(false, $braces, true) && $text($i + 1) !== '(') {
            // An import: `use A\B;`, `use A\B as C, D;` or `use A\{B, C as D};`.
            $prefix = '';
            $name = '';
            $alias = null;
            // A closing tag ends a statement just as `;` does.
            for ($i++; $i < $count && $text($i) !== ';' && !$tokens[$i]->is(T_CLOSE_TAG); $i++) {
                $part = $tokens[$i];
                if ($part->is([T_FUNCTION, T_CONST])) {
                    continue;
                }
                if ($part->is(T_AS)) {
                    $alias = $text(++$i);
                } elseif ($part->text === '{') {
                    $prefix = $name . '\\';
                    $name = '';
                } elseif ($part->text === ',' || $part->text === '}') {
                    if ($name !== '') {
                        $full = ltrim($prefix . $name, '\\');
                        $pieces = explode('\\', $full);
                        $aliases[strtolower($alias ?? end($pieces))] = $full;
                        $names[] = $full;
                        $name = '';
                        $alias = null;
                    }
                } elseif ($part->text !== '\\') {
                    $name = $part->text;
                }
            }
            if ($name !== '') {
                $full = ltrim($prefix . $name, '\\');
                $pieces = explode('\\', $full);
                $aliases[strtolower($alias ?? end($pieces))] = $full;
                $names[] = $full;
            }
        } elseif ($token->is(T_NAME_FULLY_QUALIFIED)) {
            $names[] = ltrim($token->text, '\\');
        } elseif ($token->is(T_NAME_QUALIFIED)) {
            // `A\B` starts at an import of `A` (`use Vendor as A;`); without
            // one it is relative to the current namespace.
            [$first, $rest] = explode('\\', $token->text, 2);
            if (isset($aliases[strtolower($first)])) {
                $names[] = $aliases[strtolower($first)] . '\\' . $rest;
            } elseif ($current === '') {
                $names[] = $token->text;
            }
        } elseif ($token->is(T_NAME_RELATIVE)) {
            // `namespace\A\B` is `A\B` under the current namespace, which is
            // the global one when there is none.
            if ($current === '') {
                $names[] = substr($token->text, strlen('namespace\\'));
            }
        } elseif ($token->is([T_REQUIRE, T_REQUIRE_ONCE, T_INCLUDE, T_INCLUDE_ONCE])) {
            $target = '';
            $depth = 0;
            for ($j = $i + 1; $j < $count; $j++) {
                if ($is($j, '(')) {
                    $depth++;
                } elseif ($is($j, ')')) {
                    if ($depth === 0) {
                        break;
                    }
                    $depth--;
                } elseif (($is($j, ';') && $depth === 0) || $tokens[$j]->is(T_CLOSE_TAG)) {
                    break;
                }
                $target .= $text($j);
            }
            $requires[] = $target;
        } elseif ($token->is(T_NEW) && $i + 1 < $count
            && ($tokens[$i + 1]->is(T_VARIABLE) || $text($i + 1) === '(')) {
            $dynamic[] = $token->line;
        }
    }

    $packaged = array_fill_keys(array_map('strtolower', $installed), true);
    $outside = array_values(array_unique(array_filter(
        $names,
        function (string $name) use ($internal, $namespaces, $packaged): bool {
            // A name without a namespace is PHP's own or the file's.
            if (!str_contains($name, '\\') || isset($internal[strtolower($name)])) {
                return false;
            }
            // An installed name stays a package's, even when the file has a
            // namespace of the same name: PHP still loads it.
            if (isset($packaged[strtolower($name)])) {
                return true;
            }
            foreach ($namespaces as $namespace) {
                if (stripos($name . '\\', $namespace . '\\') === 0) {
                    return false;
                }
            }
            return true;
        },
    )));

    $claimed = array_values(array_unique(array_filter(
        $namespaces,
        function (string $namespace) use ($installed): bool {
            foreach ($installed as $class) {
                if (stripos($class, $namespace . '\\') === 0) {
                    return true;
                }
            }
            return false;
        },
    )));

    return [
        'names' => $outside,
        'requires' => $requires,
        'dynamic' => $dynamic,
        'claimed' => $claimed,
    ];
}

$internal = internalNames();
// Every name an example can load: the install uses an authoritative classmap.
$installed = installedNames('shared/vendor');
$report = [];
foreach (array_slice($argv, 1) as $file) {
    $report[$file] = scan((string) file_get_contents($file), $internal, $installed);
}
echo json_encode($report, JSON_THROW_ON_ERROR), PHP_EOL;
