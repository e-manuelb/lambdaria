+++
title = "HTTP with PSR-7 and PSR-15"
npc = "Master Evander Post"
hello = [
  "Every letter that reaches this counter is sealed. You do not scribble on it.",
  "If something must change, you copy it, change the copy and send the copy on.",
]
after = "Now you know what a framework does with a letter between the door and the desk."

[techniques.php-immutable-messages]
name = "Immutable messages"
desc = "A request or response never changes; each with method returns a new object."

[techniques.php-middleware-wraps-handler]
name = "Middleware wraps a handler"
desc = "A layer runs code before and after the next handler, or answers without calling it."

[techniques.php-handlers-in-process]
name = "Test handlers in-process"
desc = "Build a request object, call the handler and inspect the response, with no server."

[techniques.php-json-throw-on-error]
name = "JSON_THROW_ON_ERROR"
desc = "Bad JSON becomes an exception instead of a silent null."
+++

# Messages that never change

- PSR-7 describes requests and responses as objects.
- A `with` method returns a new object and leaves the old one alone.

## ideia.md

```md
# Sealed letters
- PSR-7, HTTP message interfaces, defines `ServerRequestInterface` and `ResponseInterface`; `nyholm/psr7` implements them.
- They are immutable: `withHeader`, `withMethod`, `withStatus` and `withBody` return a changed copy.
- `withHeader` sets a header's value; `withAddedHeader` adds one more value to it.
- PSR-17, HTTP Factories, creates them: `createServerRequest`, `createResponse`, `createStream`.
- Header names are matched ignoring case.
```

```notes
3 = "Frameworks built on these interfaces can share code, such as a logging layer."
```

## messages.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Nyholm\Psr7\Factory\Psr17Factory;

$factory = new Psr17Factory();
$request = $factory->createServerRequest('GET', '/books?page=2');
$tagged = $request->withHeader('Accept-Language', 'pt-BR');

echo $request->getUri()->getPath(), " ", $request->getUri()->getQuery(), "\n";
echo "before: [", $request->getHeaderLine('Accept-Language'), "]\n";
echo "after: [", $tagged->getHeaderLine('accept-language'), "]\n";
echo $request === $tagged ? "same object" : "another object", "\n";
```

```output
/books page=2
before: []
after: [pt-BR]
another object
```

```notes
11 = "The copy has the header; the first request still has none."
```

## reply.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Nyholm\Psr7\Factory\Psr17Factory;

$factory = new Psr17Factory();
$response = $factory->createResponse(201)
    ->withHeader('Location', '/books/9')
    ->withBody($factory->createStream("created\n"));

echo $response->getStatusCode(), " ", $response->getReasonPhrase(), "\n";
echo $response->getHeaderLine('Location'), "\n";
echo $response->getBody();
```

```output
201 Created
/books/9
created
```

```notes
10 = "Each call in the chain works on the previous copy."
```

# Layers around a handler

- A handler turns a request into a response.
- A middleware sits around a handler.

## ideia.md

```md
# The counter and the guards
- PSR-15, HTTP Server Request Handlers, has two interfaces.
- `RequestHandlerInterface` has `handle($request)`, which returns a response.
- `MiddlewareInterface` has `process($request, $handler)`.
- A middleware may call `$handler->handle(...)`, with this request or another one, or answer by itself.
- What it passes on may differ from what it received, for example with an added `withAttribute` value.
- Both are plain objects: you can call them from a script, with no web server.
```

```notes
5 = "That makes them easy to test in-process."
```

## pipeline.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Nyholm\Psr7\Factory\Psr17Factory;
use Psr\Http\Message\ResponseInterface;
use Psr\Http\Message\ServerRequestInterface;
use Psr\Http\Server\MiddlewareInterface;
use Psr\Http\Server\RequestHandlerInterface;

final class Layer implements RequestHandlerInterface
{
    public function __construct(
        private MiddlewareInterface $middleware,
        private RequestHandlerInterface $next,
    ) {}

    public function handle(ServerRequestInterface $request): ResponseInterface
    {
        return $this->middleware->process($request, $this->next);
    }
}

final class AccessLog implements MiddlewareInterface
{
    public function process(ServerRequestInterface $request, RequestHandlerInterface $handler): ResponseInterface
    {
        $response = $handler->handle($request);
        echo $request->getUri()->getPath(), " -> ", $response->getStatusCode(), "\n";
        return $response;
    }
}

final class RequireKey implements MiddlewareInterface
{
    public function process(ServerRequestInterface $request, RequestHandlerInterface $handler): ResponseInterface
    {
        if ($request->getHeaderLine('X-Api-Key') === '') {
            return new Psr17Factory()->createResponse(401);
        }
        return $handler->handle($request);
    }
}

final class Stock implements RequestHandlerInterface
{
    public function handle(ServerRequestInterface $request): ResponseInterface
    {
        echo "handler runs\n";
        return new Psr17Factory()->createResponse(200);
    }
}

$app = new Layer(new AccessLog(), new Layer(new RequireKey(), new Stock()));
$request = new Psr17Factory()->createServerRequest('GET', '/stock');
$app->handle($request);
$app->handle($request->withHeader('X-Api-Key', 'k1'));
```

```output
/stock -> 401
handler runs
/stock -> 200
```

```notes
43 = "Answering here means the handler never runs."
58 = "The first layer is the outermost."
```

## store.php

{{quiz:c2-trap-1}}

## incident-refund.log

{{quiz:c2-incident-1}}

# Method and path

- A router picks the handler for a method and a path.
- An unknown path is a 404; a known path with the wrong method is a 405.

## ideia.md

```md
# Which desk?
- `match` can pick a handler from a method and a path written out in full.
- A path such as `/books/{id}` needs a pattern: a regular expression captures the id.
- 404 Not Found: no route has this path.
- 405 Method Not Allowed: the path exists for other methods, listed in the `Allow` header.
- The captured id is still text from the outside: check it before use.
```

```notes
2 = "Fixed paths need no pattern."
```

## router.php

```php
<?php

declare(strict_types=1);

function route(string $method, string $path): string
{
    $templates = ['GET /books/{id}', 'DELETE /books/{id}'];
    $allowed = [];
    foreach ($templates as $template) {
        [$verb, $shape] = explode(' ', $template);
        $regex = '#^' . str_replace('{id}', '(\d+)', $shape) . '$#';
        if (preg_match($regex, $path, $found) !== 1) {
            continue;
        }
        if ($verb === $method) {
            return "200 book $found[1]";
        }
        $allowed[] = $verb;
    }
    return $allowed === [] ? "404" : "405 Allow: " . implode(', ', $allowed);
}

echo route('GET', '/books/7'), "\n";
echo route('PUT', '/books/7'), "\n";
echo route('GET', '/films/7'), "\n";
```

```output
200 book 7
405 Allow: GET, DELETE
404
```

```notes
11 = "The braces become a capture group."
```

## table.php

```php
<?php

declare(strict_types=1);

function respond(string $method, string $path): string
{
    return match ([$method, $path]) {
        ['GET', '/health'] => "200 ok",
        ['POST', '/books'] => "201 created",
        default => "404 no route",
    };
}

echo respond('GET', '/health'), "\n";
echo respond('POST', '/books'), "\n";
echo respond('GET', '/nothing'), "\n";
```

```output
200 ok
201 created
404 no route
```

```notes
7 = "Arrays are compared value by value with ===."
```

## incident-report.log

{{quiz:c3-incident-1}}

# JSON in, JSON out

- The body is text from outside: decode it, then check its shape.
- The status tells the client what happened.

## ideia.md

```md
# Reading the letter
- Without flags, `json_decode` returns `null` for broken input and raises nothing.
- With `JSON_THROW_ON_ERROR` it throws a `JsonException` instead.
- Valid JSON may still be a number, a string or a list: test each field with `is_string`, `is_int`, `is_numeric`, `is_scalar` and the like.
- Broken JSON is a 400; well-formed data that breaks a rule is a 422.
- Send `Content-Type: application/json`; `JSON_UNESCAPED_UNICODE` keeps accents readable.
```

```notes
3 = "See the manual, \"json_decode\" and \"JsonException\"."
```

## books.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Nyholm\Psr7\Factory\Psr17Factory;
use Psr\Http\Message\ResponseInterface;

/** @param array<string, string> $data */
function json(int $status, array $data): ResponseInterface
{
    $factory = new Psr17Factory();
    $text = json_encode($data, JSON_THROW_ON_ERROR | JSON_UNESCAPED_UNICODE);
    return $factory->createResponse($status)
        ->withHeader('Content-Type', 'application/json')
        ->withBody($factory->createStream($text));
}

function createBook(string $body): ResponseInterface
{
    try {
        $data = json_decode($body, true, flags: JSON_THROW_ON_ERROR);
    } catch (JsonException) {
        return json(400, ['error' => 'the body is not JSON']);
    }
    $title = is_array($data) ? ($data['title'] ?? null) : null;
    if (!is_string($title)) {
        return json(422, ['error' => 'title must be a text']);
    }
    return json(201, ['title' => $title]);
}

foreach (['{"title":"Sertões"}', '{"title":5}', '{"title":'] as $body) {
    $response = createBook($body);
    echo $response->getStatusCode(), " ", $response->getBody(), "\n";
}
```

```output
201 {"title":"Sertões"}
422 {"error":"title must be a text"}
400 {"error":"the body is not JSON"}
```

```notes
23 = "A broken body stops here."
28 = "A title of the wrong type is a different problem."
```

## incident-profile.log

{{quiz:c4-incident-1}}

# Extra: what a framework adds

- Routing tables, a container and error pages are built on these pieces.
- PSR-11 describes a container: `get` and `has`.

## ideia.md

```md
# More desks, same counter
- A framework keeps a table of routes and a stack of middlewares.
- A container builds objects and hands them their dependencies; PSR-11, Container Interface, defines `get($id)` and `has($id)`.
- Many containers keep one instance per id and hand out the same object again.
- An error layer, say `ErrorPages`, is a middleware that catches exceptions and turns them into responses.
- The same shape in Lambdaria's Rust: Axum handlers and layers, in `crates/server/src/lib.rs`.
```

```notes
3 = "Sharing saves the cost of building the same thing again."
```

## container.php

```php
<?php

declare(strict_types=1);

final class Container
{
    /** @var array<string, Closure(Container): object> */
    private array $recipes = [];
    /** @var array<string, object> */
    private array $built = [];

    /** @param Closure(Container): object $recipe */
    public function set(string $id, Closure $recipe): void
    {
        $this->recipes[$id] = $recipe;
    }

    public function has(string $id): bool
    {
        return isset($this->recipes[$id]);
    }

    public function get(string $id): object
    {
        return $this->built[$id] ??= $this->recipes[$id]($this);
    }
}

$container = new Container();
$container->set('clock', fn (): object => new DateTimeImmutable('2026-01-02'));

echo $container->has('clock') ? "known" : "unknown", "\n";
echo $container->has('mailer') ? "known" : "unknown", "\n";
echo $container->get('clock') === $container->get('clock') ? "same" : "new", "\n";
```

```output
known
unknown
same
```

```notes
25 = "Built on the first request, then reused."
```

## incident-webhook.log

{{quiz:c5-incident-1}}
