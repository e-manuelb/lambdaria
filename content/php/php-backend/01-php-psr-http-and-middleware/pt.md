+++
title = "HTTP com PSR-7 e PSR-15"
npc = "Mestre Evander Post"
hello = [
  "Toda carta que chega a este balcão vem lacrada. Ninguém rabisca nela.",
  "Se algo precisa mudar, copie, mude a cópia e mande a cópia adiante.",
]
after = "Agora você sabe o que um framework faz com uma carta entre a porta e o balcão."

[techniques.php-immutable-messages]
name = "Mensagens imutáveis"
desc = "Uma requisição ou resposta nunca muda; cada método with devolve um objeto novo."

[techniques.php-middleware-wraps-handler]
name = "Middleware envolve um handler"
desc = "Uma camada roda código antes e depois do próximo handler, ou responde sem chamá-lo."

[techniques.php-handlers-in-process]
name = "Testar handlers no processo"
desc = "Monte um objeto de requisição, chame o handler e olhe a resposta, sem servidor."

[techniques.php-json-throw-on-error]
name = "JSON_THROW_ON_ERROR"
desc = "JSON ruim vira exceção em vez de um null calado."
+++

# Mensagens que não mudam

- A PSR-7 descreve requisições e respostas como objetos.
- Um método `with` devolve um objeto novo e deixa o antigo como está.

## ideia.md

```md
# Cartas lacradas
- A PSR-7, HTTP message interfaces, define `ServerRequestInterface` e `ResponseInterface`; o `nyholm/psr7` as implementa.
- Elas são imutáveis: `withHeader`, `withStatus` e `withBody` devolvem uma cópia alterada.
- `withHeader` define o valor de um header; `withAddedHeader` soma mais um valor a ele.
- A PSR-17, HTTP Factories, as cria: `createServerRequest`, `createResponse`, `createStream`.
- Nomes de header são comparados sem diferenciar maiúsculas.
```

```notes
3 = "Frameworks feitos sobre essas interfaces podem dividir código, como uma camada de log."
```

## mensagens.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Nyholm\Psr7\Factory\Psr17Factory;

$factory = new Psr17Factory();
$pedido = $factory->createServerRequest('GET', '/livros?pagina=2');
$marcado = $pedido->withHeader('Accept-Language', 'pt-BR');

echo $pedido->getUri()->getPath(), " ", $pedido->getUri()->getQuery(), "\n";
echo "antes: [", $pedido->getHeaderLine('Accept-Language'), "]\n";
echo "depois: [", $marcado->getHeaderLine('accept-language'), "]\n";
echo $pedido === $marcado ? "mesmo objeto" : "outro objeto", "\n";
```

```output
/livros pagina=2
antes: []
depois: [pt-BR]
outro objeto
```

```notes
11 = "A cópia tem o header; a primeira requisição continua sem ele."
```

## resposta.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Nyholm\Psr7\Factory\Psr17Factory;

$factory = new Psr17Factory();
$resposta = $factory->createResponse(201)
    ->withHeader('Location', '/livros/9')
    ->withBody($factory->createStream("criado\n"));

echo $resposta->getStatusCode(), " ", $resposta->getReasonPhrase(), "\n";
echo $resposta->getHeaderLine('Location'), "\n";
echo $resposta->getBody();
```

```output
201 Created
/livros/9
criado
```

```notes
10 = "Cada chamada da cadeia trabalha sobre a cópia anterior."
```

# Camadas em volta do handler

- Um handler transforma uma requisição em uma resposta.
- Um middleware fica em volta de um handler.

## ideia.md

```md
# O balcão e os guardas
- A PSR-15, HTTP Server Request Handlers, tem duas interfaces.
- `RequestHandlerInterface` tem `handle($request)`, que devolve uma resposta.
- `MiddlewareInterface` tem `process($request, $handler)`.
- Um middleware pode chamar `$handler->handle(...)`, com esta requisição ou outra, ou responder sozinho.
- Ele pode mudar o que segue: `withMethod`, `withHeader` e `withAttribute` montam a requisição a passar adiante.
- Os dois são objetos comuns: dá para chamá-los de um script, sem servidor web.
```

```notes
5 = "Isso facilita testá-los no próprio processo."
```

## esteira.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Nyholm\Psr7\Factory\Psr17Factory;
use Psr\Http\Message\ResponseInterface;
use Psr\Http\Message\ServerRequestInterface;
use Psr\Http\Server\MiddlewareInterface;
use Psr\Http\Server\RequestHandlerInterface;

final class Camada implements RequestHandlerInterface
{
    public function __construct(
        private MiddlewareInterface $middleware,
        private RequestHandlerInterface $proximo,
    ) {}

    public function handle(ServerRequestInterface $pedido): ResponseInterface
    {
        return $this->middleware->process($pedido, $this->proximo);
    }
}

final class RegistroDeAcesso implements MiddlewareInterface
{
    public function process(ServerRequestInterface $pedido, RequestHandlerInterface $handler): ResponseInterface
    {
        $resposta = $handler->handle($pedido);
        echo $pedido->getUri()->getPath(), " -> ", $resposta->getStatusCode(), "\n";
        return $resposta;
    }
}

final class ExigirChave implements MiddlewareInterface
{
    public function process(ServerRequestInterface $pedido, RequestHandlerInterface $handler): ResponseInterface
    {
        if ($pedido->getHeaderLine('X-Api-Key') === '') {
            return new Psr17Factory()->createResponse(401);
        }
        return $handler->handle($pedido);
    }
}

final class Estoque implements RequestHandlerInterface
{
    public function handle(ServerRequestInterface $pedido): ResponseInterface
    {
        echo "handler roda\n";
        return new Psr17Factory()->createResponse(200);
    }
}

$app = new Camada(new RegistroDeAcesso(), new Camada(new ExigirChave(), new Estoque()));
$pedido = new Psr17Factory()->createServerRequest('GET', '/estoque');
$app->handle($pedido);
$app->handle($pedido->withHeader('X-Api-Key', 'k1'));
```

```output
/estoque -> 401
handler roda
/estoque -> 200
```

```notes
43 = "Responder aqui faz o handler nunca rodar."
58 = "A primeira camada é a mais externa."
```

## loja.php

{{quiz:c2-trap-1}}

## incident-refund.log

{{quiz:c2-incident-1}}

# Método e caminho

- Um roteador escolhe o handler de um método e um caminho.
- Caminho desconhecido é 404; caminho conhecido com o método errado é 405.

## ideia.md

```md
# Qual guichê?
- `match` escolhe um handler a partir de um método e um caminho escritos por inteiro.
- Um caminho como `/livros/{id}` precisa de um padrão: uma expressão regular captura o id.
- 404 Not Found: nenhuma rota tem esse caminho.
- 405 Method Not Allowed: o caminho existe para outros métodos, listados no header `Allow`.
- O id capturado ainda é texto de fora: confira antes de usar.
```

```notes
2 = "Caminhos fixos dispensam padrão."
```

## roteador.php

```php
<?php

declare(strict_types=1);

function rotear(string $metodo, string $caminho): string
{
    $modelos = ['GET /livros/{id}', 'DELETE /livros/{id}'];
    $aceitos = [];
    foreach ($modelos as $modelo) {
        [$verbo, $forma] = explode(' ', $modelo);
        $regex = '#^' . str_replace('{id}', '(\d+)', $forma) . '$#';
        if (preg_match($regex, $caminho, $achado) !== 1) {
            continue;
        }
        if ($verbo === $metodo) {
            return "200 livro $achado[1]";
        }
        $aceitos[] = $verbo;
    }
    return $aceitos === [] ? "404" : "405 Allow: " . implode(', ', $aceitos);
}

echo rotear('GET', '/livros/7'), "\n";
echo rotear('PUT', '/livros/7'), "\n";
echo rotear('GET', '/filmes/7'), "\n";
```

```output
200 livro 7
405 Allow: GET, DELETE
404
```

```notes
11 = "As chaves viram um grupo de captura."
```

## tabela.php

```php
<?php

declare(strict_types=1);

function responder(string $metodo, string $caminho): string
{
    return match ([$metodo, $caminho]) {
        ['GET', '/saude'] => "200 ok",
        ['POST', '/livros'] => "201 criado",
        default => "404 sem rota",
    };
}

echo responder('GET', '/saude'), "\n";
echo responder('POST', '/livros'), "\n";
echo responder('GET', '/nada'), "\n";
```

```output
200 ok
201 criado
404 sem rota
```

```notes
7 = "Arrays são comparados valor a valor com ===."
```

## incident-report.log

{{quiz:c3-incident-1}}

# JSON que entra e sai

- O corpo é texto de fora: decodifique e depois confira o formato.
- O status diz ao cliente o que aconteceu.

## ideia.md

```md
# Lendo a carta
- Sem flags, `json_decode` devolve `null` para entrada quebrada e não diz mais nada.
- Com `JSON_THROW_ON_ERROR` ele lança uma `JsonException`.
- JSON válido ainda pode ser um número, um texto ou uma lista: teste cada campo com `is_string`, `is_int`, `is_numeric`, `is_scalar` e afins.
- JSON quebrado é 400; dado bem formado que quebra uma regra é 422.
- Envie `Content-Type: application/json`; `JSON_UNESCAPED_UNICODE` deixa os acentos legíveis.
```

```notes
3 = "Veja o manual, \"json_decode\" e \"JsonException\"."
```

## livros.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Nyholm\Psr7\Factory\Psr17Factory;
use Psr\Http\Message\ResponseInterface;

/** @param array<string, string> $dados */
function json(int $status, array $dados): ResponseInterface
{
    $factory = new Psr17Factory();
    $texto = json_encode($dados, JSON_THROW_ON_ERROR | JSON_UNESCAPED_UNICODE);
    return $factory->createResponse($status)
        ->withHeader('Content-Type', 'application/json')
        ->withBody($factory->createStream($texto));
}

function criarLivro(string $corpo): ResponseInterface
{
    try {
        $dados = json_decode($corpo, true, flags: JSON_THROW_ON_ERROR);
    } catch (JsonException) {
        return json(400, ['erro' => 'o corpo nao e JSON']);
    }
    $titulo = is_array($dados) ? ($dados['titulo'] ?? null) : null;
    if (!is_string($titulo)) {
        return json(422, ['erro' => 'titulo deve ser um texto']);
    }
    return json(201, ['titulo' => $titulo]);
}

foreach (['{"titulo":"Sertões"}', '{"titulo":5}', '{"titulo":'] as $corpo) {
    $resposta = criarLivro($corpo);
    echo $resposta->getStatusCode(), " ", $resposta->getBody(), "\n";
}
```

```output
201 {"titulo":"Sertões"}
422 {"erro":"titulo deve ser um texto"}
400 {"erro":"o corpo nao e JSON"}
```

```notes
23 = "Um corpo quebrado para aqui."
28 = "Um título do tipo errado é outro problema."
```

## incident-profile.log

{{quiz:c4-incident-1}}

# Extra: o que um framework acrescenta

- Tabelas de rotas, um container e páginas de erro são feitos dessas peças.
- A PSR-11 descreve um container: `get` e `has`.

## ideia.md

```md
# Mais guichês, o mesmo balcão
- Um framework guarda uma tabela de rotas e uma pilha de middlewares.
- Um container constrói objetos e lhes entrega as dependências; a PSR-11, Container Interface, define `get($id)` e `has($id)`.
- Muitos containers guardam uma instância por id e entregam o mesmo objeto de novo.
- Uma camada de erro, digamos `ErrorPages`, captura as exceções dos handlers que envolve e as transforma em respostas.
- O mesmo formato no Rust do Lambdaria: handlers e layers do Axum, em `crates/server/src/lib.rs`.
```

```notes
3 = "Compartilhar poupa trabalho; o que fica guardado dentro também é compartilhado."
```

## conteiner.php

```php
<?php

declare(strict_types=1);

final class Conteiner
{
    /** @var array<string, Closure(Conteiner): object> */
    private array $receitas = [];
    /** @var array<string, object> */
    private array $prontos = [];

    /** @param Closure(Conteiner): object $receita */
    public function set(string $id, Closure $receita): void
    {
        $this->receitas[$id] = $receita;
    }

    public function has(string $id): bool
    {
        return isset($this->receitas[$id]);
    }

    public function get(string $id): object
    {
        return $this->prontos[$id] ??= $this->receitas[$id]($this);
    }
}

$conteiner = new Conteiner();
$conteiner->set('relogio', fn (): object => new DateTimeImmutable('2026-01-02'));

echo $conteiner->has('relogio') ? "conhecido" : "desconhecido", "\n";
echo $conteiner->has('carteiro') ? "conhecido" : "desconhecido", "\n";
echo $conteiner->get('relogio') === $conteiner->get('relogio') ? "mesmo" : "novo", "\n";
```

```output
conhecido
desconhecido
mesmo
```

```notes
25 = "Construído no primeiro pedido e depois reaproveitado."
```

## incident-webhook.log

{{quiz:c5-incident-1}}
