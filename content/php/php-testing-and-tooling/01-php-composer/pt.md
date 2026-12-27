+++
title = "Composer, versões e autoload"
npc = "Mestra Odete Caixote"
hello = [
  "Nada entra no meu depósito sem um rótulo que diga de qual lote veio.",
  "Quer peças? Diga quais você aceita e anote as que recebeu.",
]
after = "Agora você sabe do que o seu projeto é feito e quem pode rodar código enquanto ele é montado."

[techniques.php-caret-for-libraries]
name = "Intervalos com circunflexo em bibliotecas"
desc = "Uma biblioteca aceita toda versão compatível e assim convive com outros pacotes."

[techniques.php-commit-composer-lock]
name = "Versionar o composer.lock"
desc = "A aplicação registra as versões exatas com que foi testada e instala só essas."

[techniques.php-declare-platform-requirements]
name = "Declarar os requisitos ext-"
desc = "Listar o PHP e suas extensões faz a instalação falhar antes do código."

[techniques.php-composer-audit-in-ci]
name = "composer audit no CI"
desc = "O pipeline confere as versões travadas contra os avisos de segurança publicados."
+++

# O que o composer.json pede

- O `composer.json` lista os pacotes que o projeto aceita.
- Uma restrição é um intervalo de versões, não uma versão só.

## ideia.md

```md
# A lista de compras
- `require` guarda o que o programa precisa para rodar; `require-dev` guarda ferramentas usadas só no desenvolvimento e nos testes.
- `^2.1` significa no mínimo 2.1.0 e abaixo de 3.0.0.
- `~2.1.0` e `2.1.*` significam no mínimo 2.1.0 e abaixo de 2.2.0; `~2.1` vai até antes da 3.0.0.
- Antes da 1.0 o circunflexo é mais rígido: `^0.3` para antes da 0.4.0.
- O projeto recebe uma única versão de cada pacote, e ela precisa satisfazer todas as restrições sobre ele.
- Veja a documentação do Composer, "Versions and constraints" e "The composer.json schema".
```

## composer.json

```json
{
    "require": {
        "php": "^8.5",
        "psr/log": "^3.0"
    },
    "require-dev": {
        "phpunit/phpunit": "^13.5"
    }
}
```

```notes
7 = "O PHPUnit é ferramenta de quem desenvolve, não do programa em execução."
```

## faixa_circunflexo.php

```php
<?php

declare(strict_types=1);

function permite(string $versao, string $desde, string $antes): bool
{
    return version_compare($versao, $desde, '>=') && version_compare($versao, $antes, '<');
}

foreach (['2.0.9', '2.1.0', '2.8.3', '3.0.0'] as $versao) {
    echo $versao, permite($versao, '2.1.0', '3.0.0') ? " sim" : " nao", "\n";
}
```

```output
2.0.9 nao
2.1.0 sim
2.8.3 sim
3.0.0 nao
```

```notes
11 = "Esses limites são o que `^2.1` representa."
```

## incidente-logger.log

{{quiz:c1-incident-1}}

# O arquivo de lock

- O `composer.lock` registra a versão exata de cada pacote instalado.
- O `install` segue o registro; o `update` escreve um novo.

## ideia.md

```md
# O recibo da entrega
- `composer update` lê as restrições, escolhe as versões mais novas que cabem e reescreve o `composer.lock`.
- `composer install` instala exatamente o que o lock registra.
- Uma aplicação versiona o lock, para notebook, CI e servidor rodarem o mesmo código.
- Um deploy costuma rodar `composer install --no-dev --optimize-autoloader`.
- Veja a documentação do Composer, "Basic usage".
```

## publicar.sh

```bash
# no servidor, depois de buscar o codigo
composer install --no-dev --optimize-autoloader
```

```notes
2 = "Sem ferramentas de desenvolvimento e com um mapa de classes mais rápido de consultar."
```

## composer_cobranca.json

{{quiz:c2-trap-1}}

## incidente-correio.log

{{quiz:c2-incident-1}}

# Autoload e a plataforma

- A PSR-4 transforma o nome de uma classe em um caminho de arquivo.
- O `composer.json` também pode exigir uma versão do PHP e extensões.

## ideia.md

```md
# Onde estão as caixas
- Com `"App\\": "src/"`, a classe `App\Cobranca\Fatura` é procurada em `src/Cobranca/Fatura.php`.
- Depois de editar a seção `autoload`, rode `composer dump-autoload`.
- `--classmap-authoritative` consulta só o mapa de classes montado antes: uma classe criada depois não é encontrada.
- `"php": "^8.5"` e `"ext-pdo_pgsql": "*"` são requisitos de plataforma: a instalação confere a máquina.
- Veja a documentação do Composer, "Autoloader optimization".
```

## caminho_psr4.php

```php
<?php

declare(strict_types=1);

function caminhoDe(string $classe): ?string
{
    $prefixo = 'App\\';
    if (!str_starts_with($classe, $prefixo)) {
        return null;
    }
    $resto = substr($classe, strlen($prefixo));
    return 'src/' . str_replace('\\', '/', $resto) . '.php';
}

echo caminhoDe('App\\Cobranca\\Fatura'), "\n";
var_dump(caminhoDe('Vendor\\Fatura'));
```

```output
src/Cobranca/Fatura.php
NULL
```

```notes
8 = "O prefixo do namespace escolhe a pasta."
```

## incidente-fatura.log

{{quiz:c3-incident-1}}

# O código que chega com um pacote

- Instalar uma dependência é confiar em outra pessoa.
- Confira o que está travado e limite o que pode rodar.

## ideia.md

```md
# Abra a caixa com cuidado
- `composer audit` compara as versões instaladas com os avisos de segurança publicados e falha quando acha um. Rode no CI.
- Ele também aponta pacotes abandonados, que não receberão correção.
- Um plugin é um pacote cujo código roda dentro do Composer; `allow-plugins` diz quais podem.
- Os `scripts` do seu `composer.json` também rodam comandos durante `install` e `update`.
- Veja a documentação do Composer, "Command-line interface" (`audit`).
```

## plugins_liberados.json

```json
{
    "config": {
        "allow-plugins": {
            "phpstan/extension-installer": true
        }
    }
}
```

```notes
4 = "Um plugin, com nome. Qualquer outro continua desligado."
```

## ci_dependencias.sh

```bash
composer validate --no-check-publish
composer install
composer audit
```

```notes
1 = "`validate` também reclama quando o lock já não bate com o `composer.json`."
```

## incidente-build.log

{{quiz:c4-incident-1}}

# Extra: biblioteca não é aplicação

- Uma biblioteca é instalada dentro de outros projetos.
- Suas escolhas precisam deixar espaço para eles.

## ideia.md

```md
# Peças para outras oficinas
- Quando um app requer uma biblioteca, o Composer lê as restrições dela e ignora o arquivo de lock dela.
- Por isso muitas bibliotecas deixam o lock fora do repositório.
- Uma biblioteca pede intervalos, normalmente com `^`, e não uma versão exata.
- Uma entrada `repositories` pode apontar o Composer para um repositório privado de pacotes internos.
- No Rust do Lambdaria, `Cargo.toml` e `Cargo.lock` fazem esses dois papéis; compare com o mestre `rust-cargo-workspaces`.
```

## composer_biblioteca.json

```json
{
    "name": "acme/etiquetas",
    "type": "library",
    "require": {
        "php": "^8.5",
        "psr/log": "^3.0"
    },
    "repositories": [
        {"type": "vcs", "url": "https://git.example.com/acme/fontes"}
    ]
}
```

```notes
8 = "Só é lido quando este é o projeto raiz: os apps precisam repetir."
```
