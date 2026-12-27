+++
title = "O essencial do Laravel"
npc = "Mestre Florian Joinery"
hello = [
  "Da porta, uma oficina grande parece mágica. Lá dentro só há peças encaixadas umas nas outras.",
  "Leve uma de cada vez à bancada e você vai saber o que a máquina faz por você.",
]
after = "Agora você sabe o que o Laravel faz por você e o que ele ainda espera que você diga."

[techniques.php-constructor-injection]
name = "Injeção pelo construtor"
desc = "A classe pede o que precisa; o container decide o que entregar."

[techniques.php-eager-loading]
name = "Eager loading com with()"
desc = "As relações são carregadas junto com a lista, não linha a linha."

[techniques.php-fillable-allowlist]
name = "Allowlist no fillable"
desc = "Só os atributos listados podem ser preenchidos em massa."

[techniques.php-validated-data-only]
name = "Usar só dados validados"
desc = "Segue adiante o que uma regra conferiu, não a requisição inteira."
+++

# O formato de um app

- Um app Laravel é um conjunto de pastas conhecidas.
- A requisição atravessa middlewares antes de chegar ao controller.

## ideia.md

```md
# A planta da oficina
- Toda requisição entra por `public/index.php`; o app é montado em `bootstrap/app.php`.
- Depois passa pelos middlewares globais, pelo roteador, pelos da rota e pelo controller; a resposta volta pelas camadas.
- `php artisan make:controller` e `php artisan make:model -m` criam arquivos; `-m` acrescenta uma migration.
- `php artisan migrate` aplica as migrations, e `php artisan route:list` mostra as rotas.
- O código deste capítulo precisa de um app inteiro, por isso aparece sem saída; os exemplos com saída usam os pacotes `illuminate/*` 13 isolados.
- Compare com o mesmo caminho da requisição em Rust, no mestre de rotas com Axum.
```

```notes
3 = "Veja a documentação do Laravel, \"Request Lifecycle\"."
```

## arvore-app.txt

```text
livraria/
  routes/web.php                qual URL chega a qual código
  app/Http/Controllers/         uma classe por recurso
  app/Models/                   classes Eloquent, uma por tabela
  database/migrations/          mudanças de esquema, em ordem
  bootstrap/app.php             onde o app e os middlewares são montados
```

## LivroController.php

```php
<?php

declare(strict_types=1);

namespace App\Http\Controllers;

use App\Models\Livro;
use Illuminate\Http\Request;

final class LivroController
{
    public function store(Request $request): Livro
    {
        $dados = $request->validate([
            'titulo' => ['required', 'string', 'max:120'],
            'paginas' => ['required', 'integer', 'min:1'],
        ]);

        return Livro::create($dados);
    }
}
```

```notes
14 = "Se falhar, o controller para aqui e o Laravel monta a resposta de erro."
```

# O service container

- O container monta objetos e suas dependências.
- `bind` e `singleton` diferem em quanto tempo o objeto vive.

## ideia.md

```md
# Quem entrega a ferramenta
- A classe declara no construtor o que precisa; ela não cria.
- O container lê os tipos do construtor e monta classes concretas sozinho.
- Uma interface precisa de um binding que diga qual classe responde por ela.
- `bind` monta um objeto novo a cada vez; `singleton` monta uma vez e reaproveita.
- No teste você liga um substituto, e a classe testada não muda.
```

```notes
3 = "Veja a documentação do Laravel, \"Service Container\"."
```

## container.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Illuminate\Container\Container;

interface Carteiro
{
    public function enviar(string $para): string;
}

final class CarteiroDeLog implements Carteiro
{
    public static int $montados = 0;

    public function __construct()
    {
        self::$montados++;
    }

    public function enviar(string $para): string
    {
        return "carta registrada para $para";
    }
}

final class Cadastro
{
    public function __construct(private readonly Carteiro $carteiro) {}

    public function registrar(string $para): string
    {
        return $this->carteiro->enviar($para);
    }
}

$container = new Container();
$container->bind(Carteiro::class, CarteiroDeLog::class);
echo $container->make(Cadastro::class)->registrar('ana'), "\n";
$container->make(Cadastro::class);
echo "montados com bind: ", CarteiroDeLog::$montados, "\n";

$container->singleton(Carteiro::class, CarteiroDeLog::class);
$container->make(Cadastro::class);
$container->make(Cadastro::class);
echo "montados depois do singleton: ", CarteiroDeLog::$montados, "\n";
```

```output
carta registrada para ana
montados com bind: 2
montados depois do singleton: 3
```

```notes
41 = "`Cadastro` nunca foi ligada: o container lê o construtor."
```

# Eloquent: linhas como objetos

- Um model mapeia uma tabela; uma relação é um método.
- Conte as consultas e diga quais atributos podem ser preenchidos.

## ideia.md

```md
# Prateleiras que respondem
- Ler uma relação como `$autor->livros` roda uma consulta na primeira vez: lazy loading.
- Num laço, é uma consulta para a lista e mais uma por linha, o problema N+1.
- `with('livros')` carrega todas as linhas relacionadas numa consulta a mais.
- `create` e `fill` atribuem vários atributos de uma vez: mass assignment.
- `$fillable` lista o que eles aceitam; havendo a lista, as outras chaves são descartadas em silêncio por padrão.
- Um model sem `$fillable` nem `$guarded` recusa mass assignment com uma exceção; `$guarded = []` aceita qualquer chave.
```

```notes
3 = "Veja a documentação do Laravel, \"Eloquent: Getting Started\" e \"Eloquent: Relationships\"."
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

/** @property-read Collection<int, Livro> $livros */
final class Autor extends Model
{
    protected $table = 'autores';
    public $timestamps = false;
    protected $fillable = ['nome'];

    /** @return HasMany<Livro, $this> */
    public function livros(): HasMany
    {
        return $this->hasMany(Livro::class);
    }
}

/** @property string $titulo */
final class Livro extends Model
{
    protected $table = 'livros';
    public $timestamps = false;
    protected $fillable = ['titulo'];
}

$capsula = new Capsule();
$capsula->addConnection(['driver' => 'sqlite', 'database' => ':memory:']);
$capsula->setEventDispatcher(new Dispatcher());
$capsula->setAsGlobal();
$capsula->bootEloquent();

$esquema = Capsule::schema();
$esquema->create('autores', function (Blueprint $table): void {
    $table->id();
    $table->string('nome');
});
$esquema->create('livros', function (Blueprint $table): void {
    $table->id();
    $table->foreignId('autor_id');
    $table->string('titulo');
});

foreach (['Austen' => ['Emma', 'Persuasion'], 'Lispector' => ['Perto'], 'Nabokov' => ['Pnin']] as $nome => $titulos) {
    $autor = Autor::query()->create(['nome' => $nome]);
    foreach ($titulos as $titulo) {
        $autor->livros()->create(['titulo' => $titulo]);
    }
}

$db = Capsule::connection();
$db->enableQueryLog();
foreach (Autor::query()->get() as $autor) {
    $autor->livros->pluck('titulo');
}
echo "preguiçoso: ", count($db->getQueryLog()), "\n";

$db->flushQueryLog();
foreach (Autor::query()->with('livros')->get() as $autor) {
    $autor->livros->pluck('titulo');
}
echo "with: ", count($db->getQueryLog()), "\n";
```

```output
preguiçoso: 4
with: 2
```

```notes
61 = "O log de consultas registra cada comando enviado daqui em diante."
68 = "Uma consulta para os autores, uma para todos os livros deles."
```

## preencher.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Illuminate\Database\Eloquent\Model;

final class Leitor extends Model
{
    protected $fillable = ['apelido', 'cidade'];
}

$entrada = ['apelido' => 'ana', 'cidade' => 'Recife', 'creditos' => 500];

$leitor = new Leitor();
$leitor->fill($entrada);

echo implode(', ', array_keys($leitor->getAttributes())), "\n";
echo $leitor->isFillable('creditos') ? 'créditos: preenchível' : 'créditos: ficou de fora', "\n";
```

```output
apelido, cidade
créditos: ficou de fora
```

```notes
17 = "A terceira chave não está na lista."
```

## account.php

{{quiz:c3-trap-1}}

## incident-members.log

{{quiz:c3-incident-1}}

## incident-catalog.log

{{quiz:c3-incident-2}}

# Validação

- Regras dizem como a entrada deve ser.
- `validate` devolve só o que as regras citam.

## ideia.md

```md
# Conferindo as medidas
- Um validator recebe dados e regras como `required`, `integer` ou `between:1,8`.
- `between` olha o número quando o campo também tem `integer`; numa string simples, olha o tamanho.
- `validate()` lança `ValidationException` se falhar e devolve os campos conferidos se passar.
- Chaves do primeiro nível sem regra ficam fora desse resultado, então passe-o adiante no lugar da requisição inteira.
- As mensagens vêm de um translator, um conjunto por idioma.
- A validação confere a forma da entrada; não decide se este usuário pode fazer a ação.
```

```notes
3 = "Veja a documentação do Laravel, \"Validation\"."
```

## regras.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Illuminate\Translation\ArrayLoader;
use Illuminate\Translation\Translator;
use Illuminate\Validation\Factory;
use Illuminate\Validation\ValidationException;

$carregador = new ArrayLoader();
$carregador->addMessages('en', 'validation', [
    'required' => 'The :attribute field is required.',
    'integer' => 'The :attribute field must be a whole number.',
    'between' => ['numeric' => 'The :attribute field must be from :min to :max.'],
]);
$carregador->addMessages('pt', 'validation', [
    'required' => 'O campo :attribute é obrigatório.',
    'integer' => 'O campo :attribute deve ser um número inteiro.',
    'between' => ['numeric' => 'O campo :attribute deve ficar entre :min e :max.'],
]);

$regras = ['hospede' => ['required'], 'lugares' => ['required', 'integer', 'between:1,8']];

foreach (['en', 'pt'] as $idioma) {
    $fabrica = new Factory(new Translator($carregador, $idioma));
    $conferencia = $fabrica->make(['lugares' => 20], $regras);
    foreach ($conferencia->errors()->all() as $mensagem) {
        echo $mensagem, "\n";
    }
}

$fabrica = new Factory(new Translator($carregador, 'en'));
try {
    $dados = $fabrica->make(['hospede' => 'Bia', 'lugares' => '2', 'preco' => 0], $regras)->validate();
    echo json_encode($dados, JSON_THROW_ON_ERROR), "\n";
} catch (ValidationException $e) {
    echo count($e->errors()), "\n";
}
```

```output
The hospede field is required.
The lugares field must be from 1 to 8.
O campo hospede é obrigatório.
O campo lugares deve ficar entre 1 e 8.
{"hospede":"Bia","lugares":"2"}
```

```notes
28 = "Falta o hóspede e 20 passa do limite."
36 = "`preco` não tem regra, então não está no resultado."
```

## incident-booking.log

{{quiz:c4-incident-1}}

# Mais fundo: trabalho depois da resposta

- Trabalho lento pode esperar numa fila.
- Tarefas agendadas e testes também fazem parte do framework.

## ideia.md

```md
# A sala dos fundos
- Um job é uma classe posta numa fila; `php artisan queue:work` o roda em outro processo.
- Um job pode rodar mais de uma vez depois de falha ou timeout, então torne seguro repeti-lo.
- Workers mantêm o app na memória: depois de um deploy, `php artisan queue:restart` faz eles saírem, e um gerenciador de processos como o Supervisor sobe novos.
- O scheduler lista as tarefas no código; uma entrada de cron chama `php artisan schedule:run` a cada minuto.
- Os testes do Laravel chamam rotas no mesmo processo e podem simular filas e e-mail; testes têm uma ilha própria.
```

## incident-mailing.log

{{quiz:c5-incident-1}}
