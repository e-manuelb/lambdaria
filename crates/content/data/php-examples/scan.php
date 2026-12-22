<?php

declare(strict_types=1);

// The name check of the PHP runner (ADR 034, "PHP"). Reads the example files
// given as arguments with PHP's own tokenizer and prints, as JSON, what each
// one refers to outside itself and PHP:
//
//   {"<file>": {"names": [...], "requires": [...], "dynamic": [<line>, ...]}}
//
// It only reads tokens: no example code is run.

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

function scan(string $code, array $internal): array
{
    $tokens = array_values(array_filter(
        PhpToken::tokenize($code),
        fn (PhpToken $t): bool => !$t->is([T_WHITESPACE, T_COMMENT, T_DOC_COMMENT]),
    ));
    $count = count($tokens);
    $text = fn (int $i): string => $i < $count ? $tokens[$i]->text : '';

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
            if ($i + 1 < $count && $tokens[$i + 1]->is([T_STRING, T_NAME_QUALIFIED])) {
                $current = $text(++$i);
                $namespaces[] = $current;
            }
            if ($text($i + 1) === '{') {
                $braces[] = true;
                $i++;
            }
        } elseif ($token->text === '{' || $token->is([T_CURLY_OPEN, T_DOLLAR_OPEN_CURLY_BRACES])) {
            $braces[] = false;
        } elseif ($token->text === '}') {
            array_pop($braces);
        } elseif ($token->is(T_USE) && !in_array(false, $braces, true) && $text($i + 1) !== '(') {
            // An import: `use A\B;`, `use A\B as C, D;` or `use A\{B, C as D};`.
            $prefix = '';
            $name = '';
            $alias = null;
            for ($i++; $i < $count && $text($i) !== ';'; $i++) {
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
                        $aliases[strtolower($alias ?? end($pieces))] = true;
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
                $aliases[strtolower($alias ?? end($pieces))] = true;
                $names[] = $full;
            }
        } elseif ($token->is(T_NAME_FULLY_QUALIFIED)) {
            $names[] = ltrim($token->text, '\\');
        } elseif ($token->is(T_NAME_QUALIFIED)) {
            // Without an import, `A\B` is relative to the current namespace.
            $first = strtolower(explode('\\', $token->text)[0]);
            if (!isset($aliases[$first]) && $current === '') {
                $names[] = $token->text;
            }
        } elseif ($token->is([T_REQUIRE, T_REQUIRE_ONCE, T_INCLUDE, T_INCLUDE_ONCE])) {
            $target = '';
            $depth = 0;
            for ($j = $i + 1; $j < $count; $j++) {
                $part = $text($j);
                if ($part === '(') {
                    $depth++;
                } elseif ($part === ')') {
                    if ($depth === 0) {
                        break;
                    }
                    $depth--;
                } elseif ($part === ';' && $depth === 0) {
                    break;
                }
                $target .= $part;
            }
            $requires[] = $target;
        } elseif ($token->is(T_NEW) && $i + 1 < $count
            && ($tokens[$i + 1]->is(T_VARIABLE) || $text($i + 1) === '(')) {
            $dynamic[] = $token->line;
        }
    }

    $outside = array_values(array_unique(array_filter(
        $names,
        function (string $name) use ($internal, $namespaces): bool {
            // A name without a namespace is PHP's own or the file's.
            if (!str_contains($name, '\\') || isset($internal[strtolower($name)])) {
                return false;
            }
            foreach ($namespaces as $namespace) {
                if (stripos($name . '\\', $namespace . '\\') === 0) {
                    return false;
                }
            }
            return true;
        },
    )));

    return ['names' => $outside, 'requires' => $requires, 'dynamic' => $dynamic];
}

$internal = internalNames();
$report = [];
foreach (array_slice($argv, 1) as $file) {
    $report[$file] = scan((string) file_get_contents($file), $internal);
}
echo json_encode($report, JSON_THROW_ON_ERROR), PHP_EOL;
