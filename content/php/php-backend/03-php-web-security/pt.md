+++
title = "Segurança web em PHP"
npc = "Mestra Hester Palisade"
hello = [
  "No meu portão ninguém chega gritando. Chegam educados, trazendo um texto que quer ser obedecido.",
  "O que vem de fora é palavra para ler, nunca ordem para cumprir.",
]
after = "Agora você sabe onde o texto de um estranho vira comando e como mantê-lo só texto."

[techniques.php-escape-on-output]
name = "Escapar na saída"
desc = "O dado é escapado onde é escrito, conforme o contexto em que cai."

[techniques.php-hash-equals]
name = "Comparar tokens com hash_equals"
desc = "Um segredo é comparado de forma estrita e em tempo constante."

[techniques.php-regenerate-session-id]
name = "Id de sessão novo no login"
desc = "session_regenerate_id abandona o id antigo quando os privilégios mudam."

[techniques.php-password-hash-and-rehash]
name = "password_hash e rehash"
desc = "Senhas ganham um hash lento e com salt, renovado no login quando a configuração muda."
+++

# Quando o texto vira SQL

- Texto colado numa consulta é lido como SQL.
- Valores vão em placeholders; nomes saem de uma lista escrita por você.

## ideia.md

```md
# O portão e a carta
- Há injeção de SQL quando a entrada é concatenada no comando: uma aspa fecha a string e o resto roda como código.
- Um prepared statement separa SQL e valores, então um valor continua valor; o `pdo_mysql` o emula por padrão, pondo as aspas em cada valor por você.
- Um placeholder não pode ficar no lugar de coluna, tabela ou `ASC`/`DESC`.
- Para esses, escolha numa allowlist: compare a entrada com nomes escritos por você e use só o seu texto.
- Veja o manual, "SQL Injection".
```

## busca.php

```php
<?php

declare(strict_types=1);

$db = new PDO('sqlite::memory:');
$db->exec('CREATE TABLE socios (nome TEXT, plano TEXT)');
$db->exec("INSERT INTO socios VALUES ('ana', 'ouro'), ('bruno', 'basico')");

$digitado = "nobody' OR '1'='1";

$colada = $db->query("SELECT nome FROM socios WHERE nome = '$digitado'");
echo "linhas coladas: ", count($colada === false ? [] : $colada->fetchAll()), "\n";

$segura = $db->prepare('SELECT nome FROM socios WHERE nome = :nome');
$segura->execute(['nome' => $digitado]);
echo "linhas ligadas: ", count($segura->fetchAll()), "\n";

$pedido = $argv[1] ?? 'owner; DROP TABLE socios';
$coluna = match ($pedido) {
    'plano' => 'plano',
    default => 'nome',
};
$ordenados = $db->query("SELECT nome FROM socios ORDER BY $coluna");
echo "ordenados por $coluna: ", implode(', ', $ordenados === false ? [] : $ordenados->fetchAll(PDO::FETCH_COLUMN)), "\n";
```

```output
linhas coladas: 2
linhas ligadas: 0
ordenados por nome: ana, bruno
```

```notes
11 = "A entrada fecha a aspa e acrescenta uma condição sempre verdadeira."
19 = "A entrada só escolhe; o SQL recebe um nome escrito aqui."
```

## incident-search.log

{{quiz:c1-incident-1}}

# Escapar na saída

- Texto guardado é dado até uma página escrevê-lo como marcação.
- Cada contexto tem o seu escape.

## ideia.md

```md
# Tinta que não age
- XSS é uma página rodando um script que chegou como dado.
- `htmlspecialchars` com `ENT_QUOTES | ENT_SUBSTITUTE` e `UTF-8` cobre texto de elemento e atributos entre aspas.
- Escape no ponto de saída, não ao salvar: o banco guarda o que foi digitado.
- Dentro de `<script>` o escape de HTML é a ferramenta errada: use `json_encode` com as flags `JSON_HEX_*`.
- Numa URL, codifique cada valor com `rawurlencode`; escapar não confere um link inteiro, então aceite só os esquemas esperados.
- Motores de template como Blade e Twig escapam por padrão; cada saída crua é uma decisão a revisar.
```

```notes
3 = "Veja a cheat sheet da OWASP \"Cross Site Scripting Prevention\" e o manual, \"htmlspecialchars\"."
```

## comentario.php

```php
<?php

declare(strict_types=1);

function html(string $texto): string
{
    return htmlspecialchars($texto, ENT_QUOTES | ENT_SUBSTITUTE, 'UTF-8');
}

$comentario = '<script>roubar()</script>';
$nome = 'x" onmouseover="roubar()';

echo '<p>', html($comentario), '</p>', "\n";
echo '<input value="', html($nome), '">', "\n";

$flags = JSON_HEX_TAG | JSON_HEX_AMP | JSON_HEX_APOS | JSON_HEX_QUOT | JSON_THROW_ON_ERROR;
echo '<script>const comentario = ', json_encode($comentario, $flags), ';</script>', "\n";

echo '<a href="/busca?q=', html(rawurlencode('café & bolo')), '">', "\n";
```

```output
<p>&lt;script&gt;roubar()&lt;/script&gt;</p>
<input value="x&quot; onmouseover=&quot;roubar()">
<script>const comentario = "\u003Cscript\u003Eroubar()\u003C\/script\u003E";</script>
<a href="/busca?q=caf%C3%A9%20%26%20bolo">
```

```notes
14 = "A aspa vira `&quot;`, então não fecha o atributo."
17 = "Nenhum `<` sobra, então o texto não fecha a tag script."
```

# Sessões e pedidos forjados

- O cookie de sessão é a chave de uma conta.
- Um pedido que muda algo precisa provar que veio da sua página.

## ideia.md

```md
# O passe do portão
- CSRF: outro site faz o navegador mandar um pedido, e o navegador anexa o seu cookie sozinho.
- A defesa é um token de `random_bytes`, guardado na sessão, enviado num campo oculto e conferido com `hash_equals`.
- Flags do cookie: `HttpOnly` o esconde dos scripts, `Secure` o prende ao HTTPS, `SameSite` limita o envio entre sites.
- Fixação de sessão: o atacante planta um id antes do login; `session_regenerate_id(true)` no login o torna inútil.
- `session.use_strict_mode` recusa um id que o servidor nunca emitiu.
- Veja no Lambdaria: `set_cookie` em `crates/server/src/auth/session.rs` e `sign_in` em `crates/server/src/auth/mod.rs`.
```

```notes
3 = "Veja o manual, \"Session Security\", \"random_bytes\" e \"hash_equals\", e a cheat sheet da OWASP \"Cross-Site Request Forgery Prevention\"."
```

## sessao.php

```php
<?php

declare(strict_types=1);

$linhas = [];
session_id('escolhido-por-um-estranho');
session_set_cookie_params(['httponly' => true, 'secure' => true, 'samesite' => 'Lax']);
session_start();
$linhas[] = session_id() === 'escolhido-por-um-estranho' ? 'id plantado aceito' : 'id plantado recusado';

$anterior = session_id();
session_regenerate_id(true);
$_SESSION['conta'] = 7;
$linhas[] = session_id() === $anterior ? 'mesmo id depois do login' : 'id novo depois do login';

$cookie = session_get_cookie_params();
$linhas[] = sprintf('HttpOnly=%d Secure=%d SameSite=%s', $cookie['httponly'], $cookie['secure'], $cookie['samesite']);

$_SESSION['csrf'] = bin2hex(random_bytes(32));
$enviado = $_SESSION['csrf'];
$linhas[] = 'caracteres do token: ' . strlen($_SESSION['csrf']);
$linhas[] = hash_equals($_SESSION['csrf'], $enviado) ? 'formulário aceito' : 'formulário recusado';
$linhas[] = hash_equals($_SESSION['csrf'], str_repeat('0', 64)) ? 'formulário aceito' : 'formulário recusado';

echo implode("\n", $linhas), "\n";
```

```output
id plantado recusado
id novo depois do login
HttpOnly=1 Secure=1 SameSite=Lax
caracteres do token: 64
formulário aceito
formulário recusado
```

```notes
6 = "Faz o papel de um cookie com um id que o servidor nunca criou."
12 = "`true` também apaga os dados da sessão antiga."
25 = "A impressão espera: o cookie de sessão é um cabeçalho."
```

## confirm.php

{{quiz:c3-trap-1}}

## incident-account.log

{{quiz:c3-incident-1}}

# Guardando senhas

- Guarde um hash lento e com salt, nunca a senha.
- O login é a hora de atualizar um hash antigo.

## ideia.md

```md
# O que o cofre guarda
- `password_hash` sorteia um salt e grava algoritmo, custo e salt no resultado.
- `PASSWORD_DEFAULT` é bcrypt, com custo 12 desde o PHP 8.4; `PASSWORD_ARGON2ID` também existe quando o PHP é compilado com ele.
- `password_verify` confere a senha contra o hash guardado; nunca gere outro hash para comparar.
- `password_needs_rehash` diz que um hash é mais fraco ou diferente do que você pede hoje; refaça após um login bem-sucedido.
- Resumos rápidos como `md5` ou `sha256` deixam uma tabela vazada ser adivinhada em altíssima velocidade.
- Veja o manual, "Password Hashing".
```

## senha.php

```php
<?php

declare(strict_types=1);

$senha = 'cavalo correto bateria';

$antigo = password_hash($senha, PASSWORD_BCRYPT, ['cost' => 10]);
$atual = password_hash($senha, PASSWORD_DEFAULT);
$forte = password_hash($senha, PASSWORD_ARGON2ID);

foreach ([$antigo, $atual, $forte] as $hash) {
    echo password_get_info($hash)['algoName'], ' ';
    echo password_verify($senha, $hash) ? 'confere' : 'difere', "\n";
}

echo 'custo padrão: ', password_get_info($atual)['options']['cost'] ?? 0, "\n";

if (password_verify($senha, $antigo) && password_needs_rehash($antigo, PASSWORD_DEFAULT)) {
    $antigo = password_hash($senha, PASSWORD_DEFAULT);
    echo "atualizado no login\n";
}
echo password_needs_rehash($antigo, PASSWORD_DEFAULT) ? 'ainda antigo' : 'em dia', "\n";
```

```output
bcrypt confere
bcrypt confere
argon2id confere
custo padrão: 12
atualizado no login
em dia
```

```notes
7 = "Faz o papel de um hash guardado anos atrás."
18 = "Só aqui o servidor tem a senha de novo."
```

## incident-backup.log

{{quiz:c4-incident-1}}

# Mais fundo: objetos e arquivos de fora

- `unserialize` pode criar objetos das suas próprias classes.
- Um arquivo enviado também é entrada.

## ideia.md

```md
# Encomendas no portão
- `unserialize` em entrada do usuário é injeção de objeto: quem envia escolhe a classe e as propriedades, e métodos mágicos como `__destruct` rodam.
- Prefira `json_decode` para dados de fora; se precisar de unserialize, passe `allowed_classes`.
- Mesmo com `allowed_classes`, o manual desaconselha unserialize em entrada não confiável.
- Em uploads, confira `error` e o tamanho, descubra o tipo pelo conteúdo com `finfo` e escolha você o nome.
- Guarde os uploads fora da pasta pública e mova-os com `move_uploaded_file`.
```

## objeto.php

```php
<?php

declare(strict_types=1);

final class ArquivoTemp
{
    public string $caminho = 'cache.tmp';

    public function __destruct()
    {
        echo "apagando {$this->caminho}\n";
    }
}

$entrada = 'O:11:"ArquivoTemp":1:{s:7:"caminho";s:10:"config.php";}';

$seguro = unserialize($entrada, ['allowed_classes' => false]);
echo get_debug_type($seguro), "\n";

$confiado = unserialize($entrada);
echo get_debug_type($confiado), "\n";
unset($confiado);

echo get_debug_type(json_decode('{"caminho":"config.php"}', true, flags: JSON_THROW_ON_ERROR)), "\n";
```

```output
__PHP_Incomplete_Class
ArquivoTemp
apagando config.php
array
```

```notes
17 = "Nenhuma classe é montada: sai um objeto substituto."
22 = "O destrutor roda com a propriedade que o remetente escolheu."
```

## incident-import.log

{{quiz:c5-incident-1}}
