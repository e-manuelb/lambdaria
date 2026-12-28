+++
title = "O motor do PHP e o OPcache"
npc = "Mestre Ramiro Biela"
hello = [
  "Antes de qualquer linha rodar, alguém precisa ler o arquivo inteiro e montar as peças.",
  "Venha ver a casa de máquinas: o que é montado uma vez, e o que se repete a cada pedido.",
]
after = "Agora você sabe o que o motor guarda, quando ele olha de novo e quando não adianta mexer nele."

[techniques.php-reload-opcache-on-deploy]
name = "Renovar o OPcache no deploy"
desc = "Se o servidor não confere mais os arquivos, publicar código termina renovando o cache de quem atende."

[techniques.php-size-the-opcache]
name = "Dimensionar o OPcache"
desc = "Descobrir qual limite encheu, memória ou número de arquivos, e aumentar esse."

[techniques.php-measure-before-jit]
name = "Medir antes de ligar o JIT"
desc = "Ver onde o tempo do pedido vai antes de esperar ganho de código de máquina."
+++

# Do texto aos opcodes

- O PHP não executa o texto do arquivo: primeiro o compila.
- Tokens, árvore e opcodes são as três formas do seu código.

## ideia.md

```md
# A casa de máquinas
- O analisador léxico corta o texto em tokens: palavras, variáveis, números, sinais.
- O analisador sintático organiza os tokens numa árvore (AST). Só ele sabe se a ordem faz sentido.
- O compilador transforma a árvore em opcodes, as instruções da máquina virtual do motor, o Zend Engine.
- Um arquivo é compilado por inteiro antes da sua primeira linha rodar.
- `PhpToken::tokenize` mostra o primeiro passo dentro do próprio PHP.
- Veja o manual do PHP, "PhpToken".
```

```panel
kind = "flow"
title = "Do arquivo à execução"
steps = [
  "texto do arquivo",
  "tokens",
  "árvore (AST)",
  "opcodes",
  "a máquina virtual executa",
]
```

## tokens.php

```php
<?php

declare(strict_types=1);

$codigo = '<?php $preco = 40 + 2; // com frete';

foreach (PhpToken::tokenize($codigo) as $token) {
    if (!$token->isIgnorable()) {
        echo $token->getTokenName(), ' ', $token->text, "\n";
    }
}
```

```output
T_VARIABLE $preco
= =
T_LNUMBER 40
+ +
T_LNUMBER 2
; ;
```

```notes
7 = "`tokenize` é estático e devolve um objeto por token."
8 = "Espaços, comentários e a abertura `<?php` são ignoráveis."
```

# Compilar uma vez: OPcache

- O OPcache guarda os opcodes em memória compartilhada.
- Ele poupa a compilação, não a execução.

## ideia.md

```md
# A peça já montada
- Sem cache, cada pedido lê, analisa e compila de novo cada arquivo que carrega.
- Com o OPcache, os opcodes ficam na memória dos processos do PHP que estão rodando, e o próximo pedido os reaproveita.
- Desde o PHP 8.5 o OPcache faz parte de todo PHP; `opcache.enable` e `opcache.enable_cli` ainda o ligam e desligam.
- Na linha de comando ele vem desligado (`opcache.enable_cli=0`).
- `opcache_get_status(false)` informa o estado sem listar os arquivos; devolve `false` se o cache está desligado.
- Veja o manual do PHP, "OPcache" e "Runtime Configuration".
```

## estado.php

```php
<?php

declare(strict_types=1);

$estado = opcache_get_status(false);

if ($estado === false) {
    echo "cache desligado\n";
    exit(1);
}

echo implode("\n", array_keys($estado)), "\n\n";

foreach (['opcache_enabled', 'cache_full', 'restart_pending'] as $nome) {
    echo $nome, ': ', var_export($estado[$nome], true), "\n";
}
```

```output
opcache_enabled
cache_full
restart_pending
restart_in_progress
memory_usage
interned_strings_usage
opcache_statistics
jit

opcache_enabled: true
cache_full: false
restart_pending: false
```

```notes
5 = "Com `false`, a lista de arquivos fica de fora."
12 = "As seções do relatório, entre elas `memory_usage` e `opcache_statistics`."
```

# Em produção

- Em produção o PHP pode parar de olhar os arquivos.
- O cache tem dois tamanhos: memória e número de arquivos.

## ideia.md

```md
# Ajustes da casa
- Com `opcache.validate_timestamps=1`, o padrão, o PHP confere se o arquivo mudou, no máximo a cada `opcache.revalidate_freq` segundos.
- Com `0`, ele não confere mais nada: o que foi compilado vale até o cache ser renovado.
- Por isso o deploy termina recarregando o PHP-FPM, depois que todos os arquivos novos estão no lugar.
- `opcache.memory_consumption` (em MB) é a memória para o código compilado.
- `opcache.max_accelerated_files` limita quantos arquivos cabem; o PHP usa o primeiro primo de uma lista interna que seja igual ou maior.
- `opcache_statistics` mostra as chaves usadas e o máximo; `memory_usage`, a memória livre.
- `opcache_reset` esvazia o cache por código.
```

## producao.ini

```ini
[opcache]
opcache.enable=1
opcache.memory_consumption=192
opcache.max_accelerated_files=20000
opcache.validate_timestamps=0
```

```notes
5 = "Só com um deploy que renove o cache."
```

## publicar.sh

```bash
rsync -a --delete build/ /srv/app/
systemctl reload php8.5-fpm
```

```notes
1 = "Primeiro os arquivos."
2 = "Depois o recarregamento; o nome do serviço varia com a distribuição."
```

## publicar_cache.php

{{quiz:c3-trap-1}}

## incidente-metade.log

{{quiz:c3-incident-1}}

## incidente-cache-cheio.log

{{quiz:c3-incident-2}}

# Preload e JIT

- O preload carrega classes quando o servidor sobe.
- O JIT traduz opcodes em código de máquina.

## ideia.md

```md
# Dois reforços
- `opcache.preload` aponta um script que roda uma vez, na subida do servidor; o que ele compila fica disponível para todos os pedidos.
- Para trocar o código pré-carregado é preciso reiniciar o PHP.
- O JIT vem desligado (`opcache.jit=disable`); `tracing` compila os trechos que mais rodam.
- O código de máquina vai para um espaço próprio, de tamanho `opcache.jit_buffer_size`.
- O ganho aparece em cálculo pesado feito em PHP. Um pedido que passa o tempo esperando banco ou rede quase não muda.
- Veja o manual do PHP, "Preloading", e a RFC "Make OPcache a non-optional part of PHP".
- Compare: o servidor em Rust do Lambdaria é compilado antes de rodar, com `cargo build --release` em `crates/server/Dockerfile`.
```

## preload.php

```php
<?php

declare(strict_types=1);

foreach (glob(__DIR__ . '/classes/*.php') ?: [] as $arquivo) {
    opcache_compile_file($arquivo);
}
```

```notes
6 = "Compila e guarda, sem executar o arquivo."
```

## reforcos.ini

```ini
opcache.preload=/srv/app/preload.php
opcache.preload_user=www-data
opcache.jit=tracing
opcache.jit_buffer_size=64M
```

```panel
kind = "table"
title = "Onde vai o tempo de um pedido"
header = ["Trabalho", "O JIT ajuda?"]
rows = [
  ["contas em laços de PHP", "bastante"],
  ["esperar o banco", "não"],
]
```

## incidente-jit.log

{{quiz:c4-incident-1}}

# Extra: o valor por dentro

- O motor guarda cada valor num zval.
- O PHP 7 ficou muito mais rápido mudando essas estruturas.

## ideia.md

```md
# Zvals
- Um zval guarda o valor e o seu tipo; o nome da variável só aponta para ele. Por isso o tipo pode mudar.
- Inteiros, floats e booleanos cabem dentro do próprio zval.
- Strings, arrays e objetos são estruturas à parte, que o zval referencia.
- No PHP 5, cada zval era em geral alocado separadamente na memória.
- O PHP 7 tirou essa alocação dos valores simples e compactou os arrays: menos memória e menos idas a ela.
- Veja o manual do PHP, "Reference Counting Basics".
```

## tipos.php

```php
<?php

declare(strict_types=1);

$valor = 7;
echo get_debug_type($valor), "\n";

$valor = 7 / 2;
echo get_debug_type($valor), "\n";

$valor = [$valor];
echo get_debug_type($valor), "\n";
```

```output
int
float
array
```

```notes
8 = "A mesma variável passa a guardar um valor de outro tipo."
```
