+++
title = "Corridas entre requisições"
npc = "Mestra Imelda Stroud"
hello = [
  "Dois escrivães leem a mesma página do meu livro-caixa. Os dois têm boa intenção.",
  "À noite, um dos lançamentos sumiu.",
]
after = "Agora você pergunta quem mais está escrevendo antes de escrever. Continue perguntando."

[techniques.php-atomic-update]
name = "UPDATE atômico"
desc = "A mudança e a condição vão num só comando, e a contagem de linhas diz se aconteceu."

[techniques.php-select-for-update]
name = "FOR UPDATE para checar e agir"
desc = "A linha fica travada da leitura que decide até o commit."

[techniques.php-version-column]
name = "Coluna de versão"
desc = "A escrita só vale se a linha ainda tem a versão que foi lida."

[techniques.php-flock-shared-file]
name = "flock em arquivos compartilhados"
desc = "Cada processo pega o lock antes de ler ou escrever o arquivo."

[techniques.php-idempotent-retry]
name = "Chave de idempotência"
desc = "A requisição repetida leva a mesma chave, e o banco se recusa a aplicá-la duas vezes."
+++

# Ler, decidir, escrever

- Os workers dividem o banco, e os passos deles se intercalam.
- Um valor lido há um instante pode já estar velho.

## ideia.md

```md
# A atualização perdida
- Duas requisições podem rodar o mesmo código sobre a mesma linha ao mesmo tempo.
- Cada uma lê o valor, calcula no PHP e grava o resultado.
- A segunda escrita parte do valor velho e apaga a primeira.
- Testar sozinho não mostra o problema: são precisas duas requisições na ordem errada.
- Compare com os mestres do núcleo "Transações, ACID e isolamento" e "Idempotência em pagamentos".
```

```panel
kind = "flow"
title = "Uma ordem ruim"
steps = [
  "A lê 100",
  "B lê 100",
  "A grava 70",
  "B grava 50",
]
```

## perdida.php

```php
<?php

declare(strict_types=1);

function conectar(): PDO
{
    return new PDO(
        (string) getenv("DATABASE_URL"),
        (string) getenv("DB_USER"),
        (string) getenv("DB_PASSWORD"),
    );
}

function pontos(PDO $banco): int
{
    $resultado = $banco->query("SELECT pontos FROM cartao WHERE id = 1");

    return $resultado === false ? 0 : (int) $resultado->fetchColumn();
}

$a = conectar();
$b = conectar();
$a->exec("CREATE TABLE cartao (id int PRIMARY KEY, pontos int NOT NULL)");
$a->exec("INSERT INTO cartao VALUES (1, 100)");

$vistoPorA = pontos($a);
$vistoPorB = pontos($b);
$a->exec("UPDATE cartao SET pontos = " . ($vistoPorA - 30) . " WHERE id = 1");
$b->exec("UPDATE cartao SET pontos = " . ($vistoPorB - 50) . " WHERE id = 1");

echo "pontos: ", pontos($a), "\n";
```

```output
pontos: 50
```

```notes
22 = "As duas conexões fazem o papel de duas requisições."
31 = "Gastaram 30 e 50 de 100, e um dos gastos sumiu."
```

## incidente-curtidas.log

{{quiz:c1-incident-1}}

# Um comando só

- O banco pode calcular e checar dentro do `UPDATE`.
- `rowCount()` diz se alguma linha mudou.

## ideia.md

```md
# Deixe o banco decidir
- `SET livres = livres - 1` calcula a partir da linha atual, não de uma cópia velha.
- Uma condição no `WHERE` faz a checagem parte do mesmo comando.
- Um segundo escritor da linha espera o primeiro e então testa a condição de novo.
- `rowCount()` devolve 1 quando aconteceu e 0 quando a condição falhou.
- Com 0, diga isso ao cliente: não finja que deu certo.
- Veja o manual do PHP, "PDOStatement::rowCount".
```

## atomico.php

```php
<?php

declare(strict_types=1);

function conectar(): PDO
{
    return new PDO(
        (string) getenv("DATABASE_URL"),
        (string) getenv("DB_USER"),
        (string) getenv("DB_PASSWORD"),
    );
}

$banco = conectar();
$banco->exec("CREATE TABLE quarto (id int PRIMARY KEY, livres int NOT NULL)");
$banco->exec("INSERT INTO quarto VALUES (1, 2)");

$ocupar = $banco->prepare(
    "UPDATE quarto SET livres = livres - 1 WHERE id = :id AND livres > 0"
);

foreach (["Ana", "Bia", "Caio"] as $hospede) {
    $ocupar->execute(["id" => 1]);
    echo "$hospede: ", $ocupar->rowCount() === 1 ? "reservado" : "lotado", "\n";
}
```

```output
Ana: reservado
Bia: reservado
Caio: lotado
```

```notes
19 = "Nenhuma outra requisição consegue se meter entre a checagem e a mudança."
24 = "A contagem de linhas é a resposta."
```

## incidente-promocao.log

{{quiz:c2-incident-1}}

# Travas e versões

- `SELECT ... FOR UPDATE` segura a linha até o fim da transação.
- Uma coluna de versão detecta que outro escreveu antes.

## ideia.md

```md
# Dois tipos de trava
- Quando a decisão precisa de código PHP, trave a linha enquanto decide: trava pessimista.
- `FOR UPDATE` trava as linhas que a consulta devolve, até o commit ou rollback.
- Outro `FOR UPDATE` sobre elas espera; com `NOWAIT`, falha na hora.
- Com `SKIP LOCKED`, a consulta pula as linhas travadas.
- A trava otimista não segura trava durante a leitura e a decisão: o `UPDATE` exige a versão que foi lida.
- Se mudar 0 linhas, leia de novo e decida de novo.
- Veja a documentação do PostgreSQL, "Explicit Locking".
```

## trava.php

```php
<?php

declare(strict_types=1);

function conectar(): PDO
{
    return new PDO(
        (string) getenv("DATABASE_URL"),
        (string) getenv("DB_USER"),
        (string) getenv("DB_PASSWORD"),
    );
}

$a = conectar();
$b = conectar();
$a->exec("CREATE TABLE poltrona (id int PRIMARY KEY)");
$a->exec("INSERT INTO poltrona VALUES (12)");

$a->beginTransaction();
$a->query("SELECT id FROM poltrona WHERE id = 12 FOR UPDATE");

$b->beginTransaction();
try {
    $b->query("SELECT id FROM poltrona WHERE id = 12 FOR UPDATE NOWAIT");
} catch (PDOException $e) {
    echo "B recusado: ", $e->getCode(), "\n";
    $b->rollBack();
}

$a->commit();
$b->beginTransaction();
$b->query("SELECT id FROM poltrona WHERE id = 12 FOR UPDATE NOWAIT");
echo "B ficou com a linha\n";
$b->commit();
```

```output
B recusado: 55P03
B ficou com a linha
```

```notes
20 = "A segura a linha a partir daqui."
26 = "`55P03` é o \"lock not available\" do PostgreSQL."
```

## versao.php

```php
<?php

declare(strict_types=1);

function conectar(): PDO
{
    return new PDO(
        (string) getenv("DATABASE_URL"),
        (string) getenv("DB_USER"),
        (string) getenv("DB_PASSWORD"),
    );
}

$banco = conectar();
$banco->exec("CREATE TABLE pagina (id int PRIMARY KEY, corpo text, versao int)");
$banco->exec("INSERT INTO pagina VALUES (1, 'rascunho', 1)");

$salvar = $banco->prepare(
    "UPDATE pagina SET corpo = :corpo, versao = versao + 1
     WHERE id = 1 AND versao = :lida"
);

// Ana e Bia abriram a página na versão 1.
foreach (["Ana", "Bia"] as $editora) {
    $salvar->execute(["corpo" => "texto de $editora", "lida" => 1]);
    echo "$editora: ", $salvar->rowCount() === 1 ? "salvo" : "conflito", "\n";
}
```

```output
Ana: salvo
Bia: conflito
```

```notes
20 = "A escrita diz de qual versão partiu."
26 = "A Bia é avisada, em vez de apagar o texto da Ana."
```

## cadastro.php

{{quiz:c3-trap-1}}

# Arquivos, sessões e repetições

- `flock` faz os processos se revezarem num arquivo.
- Uma chave de idempotência torna inofensiva uma requisição repetida.

## ideia.md

```md
# Outras coisas compartilhadas
- `flock($arquivo, LOCK_EX)` espera o lock exclusivo do arquivo; com `LOCK_NB`, recusa na hora.
- O lock é consultivo: só barra o código que também o pede.
- O handler padrão de sessão trava o arquivo da sessão enquanto ela está aberta.
- Assim, duas requisições de um mesmo usuário se revezam.
- O cliente que repete um POST envia a mesma chave; uma coluna única a aceita uma vez só.
- Veja o manual do PHP, "flock" e "Sessions".
```

## trava_arquivo.php

```php
<?php

declare(strict_types=1);

$caminho = __DIR__ . "/vendas.csv";
$primeiro = fopen($caminho, "c");
$segundo = fopen($caminho, "c");
if ($primeiro === false || $segundo === false) {
    exit(1);
}

var_dump(flock($primeiro, LOCK_EX));
var_dump(flock($segundo, LOCK_EX | LOCK_NB));
flock($primeiro, LOCK_UN);
var_dump(flock($segundo, LOCK_EX | LOCK_NB));
```

```output
bool(true)
bool(false)
bool(true)
```

```notes
13 = "O primeiro handle já tem o lock."
14 = "Liberado o lock, o segundo o consegue."
```

## repetir_post.php

```php
<?php

declare(strict_types=1);

function conectar(): PDO
{
    return new PDO(
        (string) getenv("DATABASE_URL"),
        (string) getenv("DB_USER"),
        (string) getenv("DB_PASSWORD"),
    );
}

$banco = conectar();
$banco->exec("CREATE TABLE presente (chave text PRIMARY KEY, centavos int NOT NULL)");

$dar = $banco->prepare(
    "INSERT INTO presente VALUES (:chave, :centavos) ON CONFLICT (chave) DO NOTHING"
);

foreach (["k-81", "k-81", "k-82"] as $chave) {
    $dar->execute(["chave" => $chave, "centavos" => 500]);
    echo "$chave: ", $dar->rowCount() === 1 ? "aplicado" : "repetido", "\n";
}
```

```output
k-81: aplicado
k-81: repetido
k-82: aplicado
```

```notes
15 = "É a chave primária que recusa a repetição."
```

## incidente-painel.log

{{quiz:c4-incident-1}}

# Extra: travas entre máquinas

- Um lock na memória do PHP não protege nada.
- Os workers combinam por meio de algo que todos alcançam.

## ideia.md

```md
# Travas distribuídas
- Uma variável é privada de uma requisição, então não trava nada.
- `flock` cobre só os processos de uma máquina.
- Com vários servidores, use algo compartilhado: um banco ou um servidor de cache.
- O PostgreSQL tem advisory locks: um número ao qual a sua aplicação dá sentido.
- `pg_advisory_lock` pertence à sessão; `pg_advisory_xact_lock` pertence à transação.
- Uma trava guardada como chave num servidor de cache precisa expirar, ou um dono morto a segura para sempre.
- Advisory locks de sessão acabam quando a conexão fecha.
```

## consultiva.php

```php
<?php

declare(strict_types=1);

function conectar(): PDO
{
    return new PDO(
        (string) getenv("DATABASE_URL"),
        (string) getenv("DB_USER"),
        (string) getenv("DB_PASSWORD"),
    );
}

function tentar(PDO $banco): string
{
    $resultado = $banco->query("SELECT pg_try_advisory_lock(7)");

    return $resultado !== false && $resultado->fetchColumn() ? "peguei" : "ocupado";
}

$servidorA = conectar();
$servidorB = conectar();
echo "A: ", tentar($servidorA), "\n";
echo "B: ", tentar($servidorB), "\n";
$servidorA->query("SELECT pg_advisory_unlock(7)");
echo "B: ", tentar($servidorB), "\n";
```

```output
A: peguei
B: ocupado
B: peguei
```

```notes
16 = "O 7 representa um trabalho, como o fechamento noturno."
24 = "B só consegue depois que A solta."
```
