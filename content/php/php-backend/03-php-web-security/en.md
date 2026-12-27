+++
title = "Web security in PHP"
npc = "Master Hester Palisade"
hello = [
  "At my gate nobody is rude. They arrive politely, carrying text that asks to be obeyed.",
  "Treat what comes from outside as words to read, never as orders to carry out.",
]
after = "Now you know where a stranger's text turns into a command, and how to keep it just text."

[techniques.php-escape-on-output]
name = "Escape on output"
desc = "Data is escaped where it is written, for the context it lands in."

[techniques.php-hash-equals]
name = "Compare tokens with hash_equals"
desc = "A secret is compared strictly and in constant time."

[techniques.php-regenerate-session-id]
name = "New session id on login"
desc = "session_regenerate_id drops the old id when privileges change."

[techniques.php-password-hash-and-rehash]
name = "password_hash and rehash"
desc = "Passwords get a slow, salted hash, renewed at login when the settings change."
+++

# When text becomes SQL

- Text glued into a query is read as SQL.
- Values go in placeholders; names come from a list you wrote.

## ideia.md

```md
# The gate and the letter
- SQL injection happens when input is concatenated into a statement: a quote ends the string and the rest runs as code.
- A prepared statement keeps SQL and values apart, so a value stays a value; `pdo_mysql` emulates it by default, quoting each value for you.
- A placeholder cannot stand for a column, a table or `ASC`/`DESC`.
- For those, pick from an allowlist: compare the input with names you wrote and use only your own text.
- See the manual, "SQL Injection".
```

## search.php

```php
<?php

declare(strict_types=1);

$db = new PDO('sqlite::memory:');
$db->exec('CREATE TABLE members (name TEXT, plan TEXT)');
$db->exec("INSERT INTO members VALUES ('ana', 'gold'), ('bruno', 'basic')");

$typed = "nobody' OR '1'='1";

$glued = $db->query("SELECT name FROM members WHERE name = '$typed'");
echo "glued rows: ", count($glued === false ? [] : $glued->fetchAll()), "\n";

$safe = $db->prepare('SELECT name FROM members WHERE name = :name');
$safe->execute(['name' => $typed]);
echo "bound rows: ", count($safe->fetchAll()), "\n";

$asked = $argv[1] ?? 'owner; DROP TABLE members';
$column = match ($asked) {
    'plan' => 'plan',
    default => 'name',
};
$sorted = $db->query("SELECT name FROM members ORDER BY $column");
echo "sorted by $column: ", implode(', ', $sorted === false ? [] : $sorted->fetchAll(PDO::FETCH_COLUMN)), "\n";
```

```output
glued rows: 2
bound rows: 0
sorted by name: ana, bruno
```

```notes
11 = "The input closes the quote and adds a condition that is always true."
19 = "The input only chooses; the SQL gets a name written here."
```

## incident-search.log

{{quiz:c1-incident-1}}

# Escaping on the way out

- Stored text is data until a page writes it as markup.
- Each context has its own escaping.

## ideia.md

```md
# Ink that cannot act
- XSS is a page running a script that arrived as data.
- `htmlspecialchars` with `ENT_QUOTES | ENT_SUBSTITUTE` and `UTF-8` covers element text and quoted attributes.
- Escape at the point of output, not when saving: the database keeps what was typed.
- Inside `<script>` HTML escaping is the wrong tool: use `json_encode` with the `JSON_HEX_*` flags.
- In a URL, encode each value with `rawurlencode`; escaping does not check a whole link, so allow only schemes you expect.
- Template engines such as Blade and Twig escape by default; every raw output is a decision to review.
```

```notes
3 = "See the OWASP \"Cross Site Scripting Prevention\" cheat sheet and the manual, \"htmlspecialchars\"."
```

## comment.php

```php
<?php

declare(strict_types=1);

function html(string $text): string
{
    return htmlspecialchars($text, ENT_QUOTES | ENT_SUBSTITUTE, 'UTF-8');
}

$comment = '<script>steal()</script>';
$name = 'x" onmouseover="steal()';

echo '<p>', html($comment), '</p>', "\n";
echo '<input value="', html($name), '">', "\n";

$flags = JSON_HEX_TAG | JSON_HEX_AMP | JSON_HEX_APOS | JSON_HEX_QUOT | JSON_THROW_ON_ERROR;
echo '<script>const comment = ', json_encode($comment, $flags), ';</script>', "\n";

echo '<a href="/search?q=', html(rawurlencode('tea & cake')), '">', "\n";
```

```output
<p>&lt;script&gt;steal()&lt;/script&gt;</p>
<input value="x&quot; onmouseover=&quot;steal()">
<script>const comment = "\u003Cscript\u003Esteal()\u003C\/script\u003E";</script>
<a href="/search?q=tea%20%26%20cake">
```

```notes
14 = "The quote becomes `&quot;`, so it cannot close the attribute."
17 = "No `<` survives, so the text cannot close the script tag."
```

# Sessions and forged requests

- The session cookie is the key to an account.
- A request that changes something must prove it came from your page.

## ideia.md

```md
# The pass at the gate
- CSRF: another site makes the browser send a request, and the browser attaches your cookie by itself.
- The defence is a token from `random_bytes`, kept in the session, sent in a hidden field and checked with `hash_equals`.
- Cookie flags: `HttpOnly` hides it from scripts, `Secure` keeps it on HTTPS, `SameSite` limits cross-site sending.
- Session fixation: the attacker plants an id before the login; `session_regenerate_id(true)` at login makes it worthless.
- `session.use_strict_mode` refuses an id the server never issued.
- See it in Lambdaria: `set_cookie` in `crates/server/src/auth/session.rs` and `sign_in` in `crates/server/src/auth/mod.rs`.
```

```notes
3 = "See the manual, \"Session Security\", \"random_bytes\" and \"hash_equals\", and the OWASP \"Cross-Site Request Forgery Prevention\" cheat sheet."
```

## session.php

```php
<?php

declare(strict_types=1);

$lines = [];
session_id('chosen-by-a-stranger');
session_set_cookie_params(['httponly' => true, 'secure' => true, 'samesite' => 'Lax']);
session_start();
$lines[] = session_id() === 'chosen-by-a-stranger' ? 'planted id accepted' : 'planted id refused';

$before = session_id();
session_regenerate_id(true);
$_SESSION['account'] = 7;
$lines[] = session_id() === $before ? 'same id after login' : 'new id after login';

$cookie = session_get_cookie_params();
$lines[] = sprintf('HttpOnly=%d Secure=%d SameSite=%s', $cookie['httponly'], $cookie['secure'], $cookie['samesite']);

$_SESSION['csrf'] = bin2hex(random_bytes(32));
$sent = $_SESSION['csrf'];
$lines[] = 'token characters: ' . strlen($_SESSION['csrf']);
$lines[] = hash_equals($_SESSION['csrf'], $sent) ? 'form accepted' : 'form refused';
$lines[] = hash_equals($_SESSION['csrf'], str_repeat('0', 64)) ? 'form accepted' : 'form refused';

echo implode("\n", $lines), "\n";
```

```output
planted id refused
new id after login
HttpOnly=1 Secure=1 SameSite=Lax
token characters: 64
form accepted
form refused
```

```notes
6 = "Plays the part of a cookie carrying an id the server never made."
12 = "`true` also deletes the old session data."
25 = "Printing waits: the session cookie is a header."
```

## confirm.php

{{quiz:c3-trap-1}}

## incident-account.log

{{quiz:c3-incident-1}}

# Keeping passwords

- Store a slow, salted hash, never the password.
- The login is the moment to upgrade an old hash.

## ideia.md

```md
# What the vault keeps
- `password_hash` picks a random salt and writes algorithm, cost and salt into the result.
- `PASSWORD_DEFAULT` is bcrypt, with cost 12 since PHP 8.4; `PASSWORD_ARGON2ID` is also available when PHP is built with it.
- `password_verify` checks a password against a stored hash; never hash again and compare.
- `password_needs_rehash` says a hash is weaker or different from what you ask today; rehash after a successful login.
- Fast digests such as `md5` or `sha256` let a leaked table be guessed at enormous speed.
- See the manual, "Password Hashing".
```

## password.php

```php
<?php

declare(strict_types=1);

$password = 'correct horse battery';

$old = password_hash($password, PASSWORD_BCRYPT, ['cost' => 10]);
$current = password_hash($password, PASSWORD_DEFAULT);
$strong = password_hash($password, PASSWORD_ARGON2ID);

foreach ([$old, $current, $strong] as $hash) {
    echo password_get_info($hash)['algoName'], ' ';
    echo password_verify($password, $hash) ? 'matches' : 'differs', "\n";
}

echo 'default cost: ', password_get_info($current)['options']['cost'] ?? 0, "\n";

if (password_verify($password, $old) && password_needs_rehash($old, PASSWORD_DEFAULT)) {
    $old = password_hash($password, PASSWORD_DEFAULT);
    echo "upgraded at login\n";
}
echo password_needs_rehash($old, PASSWORD_DEFAULT) ? 'still outdated' : 'up to date', "\n";
```

```output
bcrypt matches
bcrypt matches
argon2id matches
default cost: 12
upgraded at login
up to date
```

```notes
7 = "Stands for a hash stored years ago."
18 = "Only here does the server hold the password again."
```

## incident-backup.log

{{quiz:c4-incident-1}}

# Going deeper: objects and uploads from outside

- `unserialize` can create objects of your own classes.
- An uploaded file is input too.

## ideia.md

```md
# Parcels at the gate
- `unserialize` on user input is object injection: the sender chooses the class and its properties, and magic methods such as `__destruct` run.
- Prefer `json_decode` for data from outside; if you must unserialize, pass `allowed_classes`.
- Even with `allowed_classes`, the manual advises against unserializing untrusted input.
- For uploads, check `error` and size, detect the type from the content with `finfo`, choose the name yourself.
- Keep uploads outside the public folder and move them with `move_uploaded_file`.
```

## object.php

```php
<?php

declare(strict_types=1);

final class TempFile
{
    public string $path = 'cache.tmp';

    public function __destruct()
    {
        echo "deleting {$this->path}\n";
    }
}

$input = 'O:8:"TempFile":1:{s:4:"path";s:10:"config.php";}';

$safe = unserialize($input, ['allowed_classes' => false]);
echo get_debug_type($safe), "\n";

$trusted = unserialize($input);
echo get_debug_type($trusted), "\n";
unset($trusted);

echo get_debug_type(json_decode('{"path":"config.php"}', true, flags: JSON_THROW_ON_ERROR)), "\n";
```

```output
__PHP_Incomplete_Class
TempFile
deleting config.php
array
```

```notes
17 = "No class is built: the result is a placeholder object."
22 = "The destructor runs with the property the sender chose."
```

## incident-import.log

{{quiz:c5-incident-1}}
