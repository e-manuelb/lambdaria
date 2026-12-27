+++
title = "Laravel essentials"
npc = "Master Florian Joinery"
hello = [
  "A big workshop looks like magic from the door. Inside there are only parts, fitted one to another.",
  "Take them to the bench one at a time, and you will know what the machine does for you.",
]
after = "Now you can tell what Laravel does for you, and what it still expects you to say."

[techniques.php-constructor-injection]
name = "Constructor injection"
desc = "A class asks for what it needs; the container decides what to hand over."

[techniques.php-eager-loading]
name = "Eager loading with with()"
desc = "Relations are loaded together with the list, not one row at a time."

[techniques.php-fillable-allowlist]
name = "Fillable allowlist"
desc = "Only the listed attributes can be filled in bulk."

[techniques.php-validated-data-only]
name = "Use validated data only"
desc = "What goes on is what a rule checked, not the whole request."
+++

# The shape of an app

- A Laravel app is a set of known folders.
- A request crosses middleware before it reaches a controller.

## ideia.md

```md
# The floor plan
- Every request enters at `public/index.php`; the app is built in `bootstrap/app.php`.
- It then passes the global middleware, the router, the route middleware and the controller; the response goes back through the layers.
- `php artisan make:controller` and `php artisan make:model -m` create files; `-m` adds a migration.
- `php artisan migrate` applies migrations, and `php artisan route:list` shows the routes.
- The code in this chapter needs a whole app, so it is shown without output; examples that have output use the standalone `illuminate/*` 13 packages.
- Compare with the same request path in Rust, in the Axum routing master.
```

```notes
3 = "See the Laravel docs, \"Request Lifecycle\"."
```

## app-tree.txt

```text
bookshop/
  routes/web.php                which URL reaches which code
  app/Http/Controllers/         one class per resource
  app/Models/                   Eloquent classes, one per table
  database/migrations/          schema changes, in order
  bootstrap/app.php             where the app and its middleware are set up
```

## BookController.php

```php
<?php

declare(strict_types=1);

namespace App\Http\Controllers;

use App\Models\Book;
use Illuminate\Http\Request;

final class BookController
{
    public function store(Request $request): Book
    {
        $data = $request->validate([
            'title' => ['required', 'string', 'max:120'],
            'pages' => ['required', 'integer', 'min:1'],
        ]);

        return Book::create($data);
    }
}
```

```notes
14 = "On failure the controller stops here, and Laravel builds the error response."
```

# The service container

- The container builds objects and their dependencies.
- `bind` and `singleton` differ in how long an object lives.

## ideia.md

```md
# Who hands you the tool
- A class declares what it needs in its constructor; it does not create it.
- The container reads the constructor types and builds concrete classes by itself.
- An interface needs a binding that says which class answers for it.
- `bind` builds a new object each time; `singleton` builds once and reuses it.
- In a test you bind a fake, and the class under test does not change.
```

```notes
3 = "See the Laravel docs, \"Service Container\"."
```

## container.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Illuminate\Container\Container;

interface Mailer
{
    public function send(string $to): string;
}

final class LogMailer implements Mailer
{
    public static int $built = 0;

    public function __construct()
    {
        self::$built++;
    }

    public function send(string $to): string
    {
        return "logged mail to $to";
    }
}

final class Signup
{
    public function __construct(private readonly Mailer $mailer) {}

    public function register(string $to): string
    {
        return $this->mailer->send($to);
    }
}

$container = new Container();
$container->bind(Mailer::class, LogMailer::class);
echo $container->make(Signup::class)->register('ana'), "\n";
$container->make(Signup::class);
echo "built with bind: ", LogMailer::$built, "\n";

$container->singleton(Mailer::class, LogMailer::class);
$container->make(Signup::class);
$container->make(Signup::class);
echo "built after singleton: ", LogMailer::$built, "\n";
```

```output
logged mail to ana
built with bind: 2
built after singleton: 3
```

```notes
41 = "`Signup` was never bound: the container reads its constructor."
```

# Eloquent: rows as objects

- A model maps a table; a relation is a method.
- Count queries, and say which attributes may be filled.

## ideia.md

```md
# Shelves that answer
- Reading a relation such as `$author->books` runs a query the first time: lazy loading.
- In a loop that is one query for the list and one more per row, the N+1 problem.
- `with('books')` loads all the related rows in one extra query.
- `create` and `fill` assign many attributes at once: mass assignment.
- `$fillable` lists what they accept; other keys are dropped silently by default once a list exists.
- A model with neither `$fillable` nor `$guarded` refuses mass assignment with an exception; `$guarded = []` accepts every key.
```

```notes
3 = "See the Laravel docs, \"Eloquent: Getting Started\" and \"Eloquent: Relationships\"."
```

## eloquent.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Illuminate\Database\Capsule\Manager as Capsule;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Events\Dispatcher;

/** @property-read Collection<int, Book> $books */
final class Author extends Model
{
    protected $table = 'authors';
    public $timestamps = false;
    protected $fillable = ['name'];

    /** @return HasMany<Book, $this> */
    public function books(): HasMany
    {
        return $this->hasMany(Book::class);
    }
}

/** @property string $title */
final class Book extends Model
{
    protected $table = 'books';
    public $timestamps = false;
    protected $fillable = ['title'];
}

$capsule = new Capsule();
$capsule->addConnection(['driver' => 'sqlite', 'database' => ':memory:']);
$capsule->setEventDispatcher(new Dispatcher());
$capsule->setAsGlobal();
$capsule->bootEloquent();

$schema = Capsule::schema();
$schema->create('authors', function (Blueprint $table): void {
    $table->id();
    $table->string('name');
});
$schema->create('books', function (Blueprint $table): void {
    $table->id();
    $table->foreignId('author_id');
    $table->string('title');
});

foreach (['Austen' => ['Emma', 'Persuasion'], 'Lispector' => ['Perto'], 'Nabokov' => ['Pnin']] as $name => $titles) {
    $author = Author::query()->create(['name' => $name]);
    foreach ($titles as $title) {
        $author->books()->create(['title' => $title]);
    }
}

$db = Capsule::connection();
$db->enableQueryLog();
foreach (Author::query()->get() as $author) {
    $author->books->pluck('title');
}
echo "lazy: ", count($db->getQueryLog()), "\n";

$db->flushQueryLog();
foreach (Author::query()->with('books')->get() as $author) {
    $author->books->pluck('title');
}
echo "with: ", count($db->getQueryLog()), "\n";
```

```output
lazy: 4
with: 2
```

```notes
61 = "The query log records each statement sent from here on."
68 = "One query for the authors, one for all their books."
```

## fill.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Illuminate\Database\Eloquent\Model;

final class Reader extends Model
{
    protected $fillable = ['nickname', 'city'];
}

$input = ['nickname' => 'ana', 'city' => 'Recife', 'credits' => 500];

$reader = new Reader();
$reader->fill($input);

echo implode(', ', array_keys($reader->getAttributes())), "\n";
echo $reader->isFillable('credits') ? 'credits: fillable' : 'credits: left out', "\n";
```

```output
nickname, city
credits: left out
```

```notes
17 = "The third key is not in the list."
```

## account.php

{{quiz:c3-trap-1}}

## incident-members.log

{{quiz:c3-incident-1}}

## incident-catalog.log

{{quiz:c3-incident-2}}

# Validation

- Rules say what the input must look like.
- `validate` returns only what the rules name.

## ideia.md

```md
# Checking the measures
- A validator takes data and rules such as `required`, `integer` or `between:1,8`.
- `between` looks at the number when the field also has `integer`; on a plain string it looks at the length.
- `validate()` throws `ValidationException` on failure and returns the checked fields on success.
- Top-level keys without a rule are left out of that result, so pass it on instead of the whole request.
- The messages come from a translator, one set per language.
- Validation checks the shape of the input; it does not decide whether this user may do the action.
```

```notes
3 = "See the Laravel docs, \"Validation\"."
```

## rules.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Illuminate\Translation\ArrayLoader;
use Illuminate\Translation\Translator;
use Illuminate\Validation\Factory;
use Illuminate\Validation\ValidationException;

$loader = new ArrayLoader();
$loader->addMessages('en', 'validation', [
    'required' => 'The :attribute field is required.',
    'integer' => 'The :attribute field must be a whole number.',
    'between' => ['numeric' => 'The :attribute field must be from :min to :max.'],
]);
$loader->addMessages('pt', 'validation', [
    'required' => 'O campo :attribute é obrigatório.',
    'integer' => 'O campo :attribute deve ser um número inteiro.',
    'between' => ['numeric' => 'O campo :attribute deve ficar entre :min e :max.'],
]);

$rules = ['guest' => ['required'], 'seats' => ['required', 'integer', 'between:1,8']];

foreach (['en', 'pt'] as $lang) {
    $factory = new Factory(new Translator($loader, $lang));
    $check = $factory->make(['seats' => 20], $rules);
    foreach ($check->errors()->all() as $message) {
        echo $message, "\n";
    }
}

$factory = new Factory(new Translator($loader, 'en'));
try {
    $data = $factory->make(['guest' => 'Bia', 'seats' => '2', 'price' => 0], $rules)->validate();
    echo json_encode($data, JSON_THROW_ON_ERROR), "\n";
} catch (ValidationException $e) {
    echo count($e->errors()), "\n";
}
```

```output
The guest field is required.
The seats field must be from 1 to 8.
O campo guest é obrigatório.
O campo seats deve ficar entre 1 e 8.
{"guest":"Bia","seats":"2"}
```

```notes
28 = "The guest is missing and 20 is above the limit."
36 = "`price` has no rule, so it is not in the result."
```

## incident-booking.log

{{quiz:c4-incident-1}}

# Going deeper: work after the response

- Slow work can wait in a queue.
- Scheduled tasks and tests are part of the framework too.

## ideia.md

```md
# The back room
- A job is a class put on a queue; `php artisan queue:work` runs it in another process.
- A job may run more than once after a failure or a timeout, so make it safe to repeat.
- Workers keep the app in memory: after a deploy, `php artisan queue:restart` makes them exit, and a process manager such as Supervisor starts new ones.
- The scheduler lists tasks in code; one cron entry calls `php artisan schedule:run` every minute.
- Laravel tests call routes in process and can fake queues and mail; testing gets its own island.
```

## incident-mailing.log

{{quiz:c5-incident-1}}
