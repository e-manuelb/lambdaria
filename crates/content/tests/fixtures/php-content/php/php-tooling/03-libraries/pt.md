+++
title = "Bibliotecas"
npc = "Mestra Ana"
hello = ["Vamos usar pacotes."]
after = "Agora você usa pacotes."
+++

# Pacotes fixados

- Cada exemplo declara os pacotes que usa.

## handler.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Nyholm\Psr7\Response;
use Nyholm\Psr7\ServerRequest;
use Psr\Http\Message\ResponseInterface;
use Psr\Http\Message\ServerRequestInterface;
use Psr\Http\Server\RequestHandlerInterface;

$handler = new class implements RequestHandlerInterface {
    public function handle(ServerRequestInterface $request): ResponseInterface
    {
        return new Response(200, [], 'you asked for ' . $request->getUri()->getPath());
    }
};

$response = $handler->handle(new ServerRequest('GET', 'http://localhost/swords'));
echo $response->getStatusCode(), ' ', (string) $response->getBody(), PHP_EOL;
```

```output
200 you asked for /swords
```

## orm.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Illuminate\Database\Capsule\Manager as Capsule;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Schema\Blueprint;

/** @property string $name */
final class Item extends Model
{
    public $timestamps = false;

    protected $guarded = [];
}

$capsule = new Capsule();
$capsule->addConnection(['driver' => 'sqlite', 'database' => ':memory:']);
$capsule->setAsGlobal();
$capsule->bootEloquent();

Capsule::schema()->create('items', function (Blueprint $table): void {
    $table->increments('id');
    $table->string('name');
});

Item::query()->create(['name' => 'sword']);
Item::query()->create(['name' => 'shield']);

foreach (Item::query()->orderBy('name')->get() as $item) {
    echo $item->name, PHP_EOL;
}
```

```output
shield
sword
```
