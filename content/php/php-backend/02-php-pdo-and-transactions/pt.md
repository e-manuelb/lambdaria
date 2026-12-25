+++
title = "PostgreSQL com PDO"
npc = "Mestra Greta Ledgerwood"
hello = [
  "Eu guardo o cofre e não aceito frase colada com as palavras de um estranho.",
  "Entregue a pergunta e os valores separados, e diga onde o trabalho começa e termina.",
]
after = "Agora você sabe perguntar ao banco com modos e desfazer o que só fez pela metade."

[techniques.php-prepared-statements]
name = "Prepared statements"
desc = "O SQL vai com placeholders e os valores viajam separados dele."

[techniques.php-pdo-exception-mode]
name = "Exceções como modo de erro do PDO"
desc = "Um comando que falha lança PDOException em vez de devolver false calado."

[techniques.php-one-transaction-per-use-case]
name = "Uma transação por caso de uso"
desc = "A operação inteira confirma ou desfaz junto."
+++

# Abrindo a conexão

- O PDO é uma interface só para vários bancos.
- Desde o PHP 8.4, `PDO::connect` devolve a classe do próprio driver.

## ideia.md

```md
# A porta do cofre
- `PDO::connect($dsn, $user, $password, $options)` devolve uma subclasse do driver, como `Pdo\Pgsql`.
- Leia o DSN e a senha do ambiente, nunca do código.
- `ERRMODE_EXCEPTION`, o padrão desde o PHP 8.0, transforma um comando que falha numa `PDOException`.
- `ERRMODE_SILENT` não lança nada: a chamada devolve `false`.
- Com `ATTR_EMULATE_PREPARES` desligado, o servidor, e não o PHP, preenche os valores.
```

```notes
2 = "Veja o manual, \"PDO\" e \"Pdo\\Pgsql\", e a RFC \"PDO driver specific subclasses\"."
```

## conectar.php

```php
<?php

declare(strict_types=1);

$db = PDO::connect(
    (string) getenv('DATABASE_URL'),
    (string) getenv('DB_USER'),
    (string) getenv('DB_PASSWORD'),
    [PDO::ATTR_EMULATE_PREPARES => false],
);

echo $db::class, "\n";
echo $db->getAttribute(PDO::ATTR_ERRMODE) === PDO::ERRMODE_EXCEPTION ? "lança" : "cala", "\n";

try {
    $db->query('SELECT * FROM estantes');
} catch (PDOException $e) {
    echo "SQLSTATE ", $e->getCode(), "\n";
}
```

```output
Pdo\Pgsql
lança
SQLSTATE 42P01
```

```notes
17 = "`getCode` dá o SQLSTATE; 42P01 é uma tabela que falta."
```

## incident-signup.log

{{quiz:c1-incident-1}}

# Placeholders, não cola

- O comando é escrito uma vez; os valores vão à parte.
- As linhas voltam como arrays ou objetos.

## ideia.md

```md
# Pergunta e valores separados
- `prepare` recebe SQL com placeholders nomeados, como `:min`; `execute` recebe os valores num array.
- Um valor nunca é lido como SQL, seja qual for o seu conteúdo.
- `fetch` devolve uma linha ou `false`; `fetchAll` devolve todas.
- `FETCH_ASSOC` dá arrays indexados pela coluna; mapeie-os à mão numa classe `readonly`.
- `FETCH_CLASS` também monta objetos, mas preenche as propriedades pelo nome da coluna.
- `FETCH_COLUMN` e `FETCH_KEY_PAIR` dão outros formatos às linhas.
- Parâmetros ligados no Rust do Lambdaria, com `sqlx`: `crates/server/src/auth/session.rs`.
```

```notes
2 = "Placeholders valem só para valores, nunca para nomes de tabela ou coluna."
3 = "Veja o manual, \"Prepared statements and stored procedures\"."
```

## buscar.php

```php
<?php

declare(strict_types=1);

final readonly class Livro
{
    public function __construct(public string $titulo, public int $paginas) {}
}

$db = new PDO((string) getenv('DATABASE_URL'), (string) getenv('DB_USER'), (string) getenv('DB_PASSWORD'));
$db->exec('CREATE TABLE livros (titulo text, paginas int)');

$inserir = $db->prepare('INSERT INTO livros (titulo, paginas) VALUES (:titulo, :paginas)');
foreach ([['Emma', 474], ['Dune', 412], ['Pnin', 191]] as [$titulo, $paginas]) {
    $inserir->execute(['titulo' => $titulo, 'paginas' => $paginas]);
}

$longos = $db->prepare('SELECT titulo, paginas FROM livros WHERE paginas > :min ORDER BY titulo');
$longos->execute(['min' => 300]);
foreach ($longos->fetchAll(PDO::FETCH_ASSOC) as $linha) {
    $livro = new Livro($linha['titulo'], $linha['paginas']);
    echo $livro->titulo, " ", $livro->paginas, "\n";
}
```

```output
Dune 412
Emma 474
```

```notes
13 = "Preparado uma vez e executado para cada livro."
```

# Tudo ou nada

- Uma transação junta comandos numa unidade.
- Qualquer falha tem de desfazer o grupo inteiro.

## ideia.md

```md
# Um caso de uso, uma transação
- Fora de uma transação, cada comando confirma sozinho.
- `beginTransaction` abre uma; `commit` guarda o trabalho; `rollBack` o descarta.
- Um auxiliar que recebe um callable deixa as três chamadas num só lugar.
- `inTransaction` diz se há uma aberta.
- A mesma ideia no Rust do Lambdaria: `limited_to`, em `crates/server/src/db.rs`.
```

```notes
2 = "Veja o manual, \"Transactions and auto-commit\"."
3 = "Quem chama não consegue esquecer um passo."
```

## transferir.php

```php
<?php

declare(strict_types=1);

function transacao(PDO $db, callable $trabalho): void
{
    $db->beginTransaction();
    try {
        $trabalho();
        $db->commit();
    } catch (Throwable $e) {
        $db->rollBack();
        throw $e;
    }
}

$db = new PDO((string) getenv('DATABASE_URL'), (string) getenv('DB_USER'), (string) getenv('DB_PASSWORD'));
$db->exec('CREATE TABLE contas (nome text, centavos int CHECK (centavos >= 0))');
$db->exec("INSERT INTO contas VALUES ('ana', 500), ('bia', 100)");

try {
    transacao($db, function () use ($db): void {
        $db->exec("UPDATE contas SET centavos = centavos + 900 WHERE nome = 'bia'");
        $db->exec("UPDATE contas SET centavos = centavos - 900 WHERE nome = 'ana'");
    });
} catch (PDOException $e) {
    echo "recusado ", $e->getCode(), "\n";
}

$linhas = $db->query('SELECT nome, centavos FROM contas ORDER BY nome');
foreach ($linhas === false ? [] : $linhas->fetchAll(PDO::FETCH_ASSOC) as $linha) {
    echo $linha['nome'], " ", $linha['centavos'], "\n";
}
echo $db->inTransaction() ? "aberta" : "fechada", "\n";
```

```output
recusado 23514
ana 500
bia 100
fechada
```

```notes
11 = "Primeiro desfaça, depois repasse a falha."
```

## estoque.php

{{quiz:c3-trap-1}}

## incident-order.log

{{quiz:c3-incident-1}}

# Conte suas consultas

- Uma consulta dentro de um laço cresce com os dados.
- Uma consulta só pode trazer as linhas de várias chaves.

## ideia.md

```md
# Uma viagem, não várias
- Rodar uma consulta para cada linha de outra consulta é o problema N+1.
- Junte as chaves primeiro e pergunte uma vez: `WHERE autor_id = ANY(:ids::int[])`.
- O array vai num parâmetro só, um texto como `{1,2,3}`.
- Um join é a outra saída, quando você quer as linhas lado a lado.
- Contar as consultas num teste pega o crescimento cedo.
```

```notes
3 = "O PostgreSQL transforma o texto num array."
```

## estante.php

```php
<?php

declare(strict_types=1);

$db = new PDO((string) getenv('DATABASE_URL'), (string) getenv('DB_USER'), (string) getenv('DB_PASSWORD'));
$db->exec('CREATE TABLE autores (id int, nome text)');
$db->exec('CREATE TABLE livros (autor_id int, titulo text)');
$db->exec("INSERT INTO autores VALUES (1, 'Austen'), (2, 'Lispector')");
$db->exec("INSERT INTO livros VALUES (1, 'Emma'), (2, 'Perto'), (1, 'Persuasion')");

$autores = $db->query('SELECT id, nome FROM autores ORDER BY id');
$autores = $autores === false ? [] : $autores->fetchAll(PDO::FETCH_KEY_PAIR);

$ids = '{' . implode(',', array_keys($autores)) . '}';
$livros = $db->prepare('SELECT autor_id, titulo FROM livros WHERE autor_id = ANY(:ids::int[]) ORDER BY titulo');
$livros->execute(['ids' => $ids]);

$titulos = [];
foreach ($livros->fetchAll(PDO::FETCH_ASSOC) as $linha) {
    $titulos[$linha['autor_id']][] = $linha['titulo'];
}
foreach ($autores as $id => $nome) {
    echo $nome, ": ", implode(', ', $titulos[$id] ?? []), "\n";
}
echo "consultas: 2\n";
```

```output
Austen: Emma, Persuasion
Lispector: Perto
consultas: 2
```

```notes
12 = "`FETCH_KEY_PAIR` transforma duas colunas em id => nome."
```

## incident-page.log

{{quiz:c4-incident-1}}

# Extra: um banco para testes

- O SQLite pode viver na memória, então um teste começa vazio.
- Query builders e ORMs ficam em cima do PDO.

## ideia.md

```md
# Um cofre descartável
- `new PDO('sqlite::memory:')` cria um banco que vive enquanto a conexão viver.
- Sem servidor e sem limpeza: cômodo para testes rápidos das suas consultas.
- É outro banco, com tipos e SQL próprios; teste no PostgreSQL o que depende dele.
- Query builders escrevem o SQL; ORMs mapeiam linhas para objetos.
- Os dois continuam enviando prepared statements quando bem usados.
```

```notes
3 = "Um teste verde no SQLite não promete nada sobre o PostgreSQL."
```

## memoria.php

```php
<?php

declare(strict_types=1);

$db = new PDO('sqlite::memory:');
$db->exec('CREATE TABLE etiquetas (nome TEXT UNIQUE)');

$incluir = $db->prepare('INSERT OR IGNORE INTO etiquetas (nome) VALUES (?)');
foreach (['php', 'sql', 'php'] as $nome) {
    $incluir->execute([$nome]);
}

$total = $db->query('SELECT count(*) FROM etiquetas');
echo $total === false ? 0 : (int) $total->fetchColumn(), " etiquetas\n";
```

```output
2 etiquetas
```

```notes
8 = "`?` é a forma posicional de um placeholder."
```

## incident-release.log

{{quiz:c5-incident-1}}
