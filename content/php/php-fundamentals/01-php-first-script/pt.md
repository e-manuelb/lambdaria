+++
title = "Do `php` a um script rodando"
npc = "Mestra Ottilie Vasser"
hello = [
  "Entre. Em PHP um arquivo já é um programa: você escreve, roda, e ele fala.",
  "Falar é fácil. Avisar a máquina de que algo deu errado é o que vamos treinar.",
]
after = "Muito bem. Mantenha strict types no topo, mande os erros para o stderr com um código de falha e confira a sintaxe antes de rodar."

[techniques.php-strict-types-everywhere]
name = "Strict types em todo arquivo"
desc = "Ponha `declare(strict_types=1);` logo depois de `<?php` em cada arquivo. Um escalar do tipo errado passa a gerar um `TypeError` nas chamadas feitas nesse arquivo, em vez de ser convertido em silêncio."

[techniques.php-errors-to-stderr]
name = "Erros no STDERR, com um código de falha"
desc = "Escreva a falha com `fwrite(STDERR, ...)` e termine com `exit(1)` ou outro código diferente de zero. Assim a saída normal leva só resultados, e o shell ou o CI percebem que o script falhou."

[techniques.php-lint-before-running]
name = "`php -l` antes de rodar"
desc = "`php -l arquivo.php` lê o arquivo e aponta erros de sintaxe sem executá-lo. Ele não encontra o que só acontece na execução, como a chamada de uma função que não existe."
+++

# Um primeiro script

- Um arquivo PHP começa com `<?php`, e `php arquivo.php` o executa.
- `declare(strict_types=1);` vem logo depois da tag de abertura.
- Um arquivo só de PHP não tem `?>` de fechamento.

## ideia.md

```md
# Um primeiro script
- O PHP lê um arquivo e o executa de cima para baixo: sem função `main` e sem etapa de build. `php ola.php` basta.
- O código começa depois de `<?php`. Texto fora das tags PHP vai para a saída como está, por isso um arquivo só de PHP não tem `?>`.
- O script termina quando a última linha roda.
- `declare(strict_types=1);` precisa ser a primeira instrução do arquivo. Com ela, uma chamada escrita neste arquivo não converte um escalar para o tipo do parâmetro: lança um `TypeError`. A única ampliação aceita é de `int` para `float`.
- Sem ela, o PHP converte quando consegue: o texto `"3"` passa onde se espera um `int`.
- Todos os exemplos rodam no PHP 8.5, com erros e warnings exibidos no stderr.
- Veja o manual do PHP, "PHP tags" e "Type declarations".
```

```notes
2 = "Sem `main`: o arquivo é o programa."
3 = "Texto depois de um fechamento também seria saída."
5 = "É uma configuração deste arquivo, não do programa todo."
```

## ola.php

```php
<?php

declare(strict_types=1);

echo "lampiao aceso\n";
echo "2 + 3 = ", 2 + 3, "\n";
```

```output
lampiao aceso
2 + 3 = 5
```

```notes
1 = "A tag de abertura: o código PHP começa aqui."
3 = "Primeira instrução do arquivo."
5 = "`\\n` entre aspas duplas é uma quebra de linha."
6 = "O `echo` aceita vários valores separados por vírgula."
```

## coercao.php

```php
<?php

// Sem strict_types aqui, para mostrar o que o PHP faz sem ele.
echo str_repeat("=", "4"), "\n";
echo "fim\n";
```

```output
====
fim
```

```notes
3 = "Só este exemplo deixa a declaração de fora."
4 = "O texto `\"4\"` é convertido no número 4."
```

## estrito.php

```php
<?php

declare(strict_types=1);

echo "antes\n";
echo str_repeat("=", "4"), "\n";
echo "depois\n";
```

```output
antes
Fatal error: Uncaught TypeError: str_repeat(): Argument #2 ($times) must be of type int, string given in estrito.php:6
Stack trace:
#0 estrito.php(6): str_repeat('=', '4')
#1 {main}
  thrown in estrito.php on line 6
```

```notes
5 = "Esta linha roda antes da que falha."
6 = "Uma string onde se espera um `int`: `TypeError`."
7 = "Nunca chega aqui: um erro não capturado encerra o script."
```

## incidente-cabecalhos.log

{{quiz:c1-incident-1}}

# Saída: echo, printf e STDERR

- `echo` e `print` escrevem texto, e `printf` o formata.
- `sprintf` devolve o texto formatado em vez de imprimir.
- Erros vão para o `STDERR` com `fwrite`.

## ideia.md

```md
# Saída: echo, printf e STDERR
- O `echo` escreve os valores sem nada entre eles e sem quebra de linha. Aceita vários, separados por vírgula.
- O `print` recebe um só valor e devolve 1, então cabe dentro de uma expressão.
- O `printf` preenche um formato: `%s` é texto, `%d` um número inteiro, `%.2f` um número com duas casas.
- Entre o `%` e a letra vêm o preenchimento e a largura: `%05d` completa com zeros até 5 caracteres, `%-10s` alinha à esquerda e `%'*10s` completa com `*`.
- O `sprintf` monta o mesmo texto e o devolve, para você guardar.
- `PHP_EOL` é a quebra de linha do sistema onde o script roda.
- `fwrite(STDERR, "...")` escreve no canal de erros. `>` e `|` o deixam de fora, e o terminal continua mostrando.
- Veja o manual do PHP, "echo" e "sprintf".
```

```notes
4 = "A letra do especificador diz como mostrar o valor."
5 = "A largura conta todos os caracteres, o ponto incluído."
8 = "Dois canais: resultados e reclamações."
```

## formatos.php

```php
<?php

declare(strict_types=1);

$nome = "mapa";
$quantidade = 2;
$preco = 9.5;
printf("%s x%d\n", $nome, $quantidade);
printf("[%06.2f] [%8.2f]\n", $preco, $preco);
printf("[%'*10s] [%-10s]\n", $nome, $nome);
$codigo = sprintf("%03d", 7);
echo $codigo . PHP_EOL;
print "fim\n";
```

```output
mapa x2
[009.50] [    9.50]
[******mapa] [mapa      ]
007
fim
```

```notes
8 = "Um valor por especificador, na ordem."
9 = "Largura 6 com zeros, depois largura 8 com espaços."
10 = "`'*` escolhe o caractere de preenchimento."
11 = "O `sprintf` devolve o texto: nada é impresso aqui."
12 = "O ponto junta duas strings."
```

## canais.php

```php
<?php

declare(strict_types=1);

echo "relatorio: inicio\n";
fwrite(STDERR, "aviso: pouco disco\n");
echo "relatorio: fim\n";
```

```output
relatorio: inicio
relatorio: fim
```

```notes
6 = "Vai para o stderr, por isso não está na saída abaixo."
7 = "O script segue: escrever um erro não o interrompe."
```

## incidente-preco.log

{{quiz:c2-incident-1}}

# Códigos de saída e a checagem de sintaxe

- `exit(n)` encerra o script com um código; 0 é sucesso.
- `php -l` confere a sintaxe sem executar o arquivo.

## ideia.md

```md
# Códigos de saída e a checagem de sintaxe
- Quando o script chega ao fim, o código de saída é 0, que significa sucesso.
- `exit(2);` encerra o script na hora com o código 2. Nada depois roda.
- Um shell ou o CI julgam o programa por esse código, não pelo texto que ele imprimiu.
- Escolha um código diferente de zero para cada tipo de falha que você queira distinguir.
- `php -l arquivo.php` lê e compila o arquivo sem executá-lo. Imprime `No syntax errors detected`, ou o primeiro erro que achar com a linha.
- Um erro de sintaxe faz com que nenhuma linha do arquivo rode.
- O lint não chama nada, então um nome de função errado passa.
- Veja o manual do PHP, "exit" e "Command line usage".
```

```notes
4 = "As ferramentas leem o código, não a mensagem."
6 = "`-l` vem de lint."
8 = "Nada do arquivo é executado."
```

## codigo_saida.php

```php
<?php

declare(strict_types=1);

echo "conferindo config\n";
$caminho = "";
if ($caminho === "") {
    fwrite(STDERR, "erro: caminho da config vazio\n");
    exit(2);
}
echo "config ok\n";
```

```output
conferindo config
exit status 2
```

```notes
8 = "A mensagem vai para o stderr."
9 = "O script para aqui com o código 2."
11 = "Pulada quando o caminho está vazio."
```

## quebrado.php

```php
<?php

declare(strict_types=1);

echo "inicio\n";
$total = 10
echo $total;
```

```output
Parse error: syntax error, unexpected token "echo" in quebrado.php on line 7
Errors parsing quebrado.php
```

```notes
6 = "Falta o ponto e vírgula."
7 = "O parser só percebe na linha seguinte."
```

## lint_passa.php

```php
<?php

declare(strict_types=1);

echo precoDe("lampiao"), "\n";
```

```output
No syntax errors detected in lint_passa.php
```

```notes
5 = "`precoDe` não existe, e o lint não tem como saber."
```

## armadilha_exportacao.php

{{quiz:c3-trap-1}}

## incidente-cron.log

{{quiz:c3-incident-1}}

# A linha de comando e a web

- A mesma linguagem roda num terminal e atrás de um servidor web.
- `PHP_SAPI` diz em qual, e `$argv` guarda a linha de comando.

## ideia.md

```md
# A linha de comando e a web
- Uma SAPI é o jeito como o PHP se liga ao mundo lá fora. `php arquivo.php` usa a `cli`; um servidor web costuma falar com a `fpm-fcgi`.
- `PHP_SAPI` guarda o nome da SAPI atual.
- Na CLI, `$argv` é a lista de palavras da linha de comando e `$argc` é o tamanho dela. `$argv[0]` é o próprio script.
- Numa requisição web não há linha de comando: os dados chegam em `$_GET`, `$_POST` e `$_SERVER`.
- Código web nunca deve dar `echo` num erro para o visitante: isso pode revelar caminhos e dados. Registre em log. A ilha 4 aprofunda.
- Na web, os cabeçalhos saem junto com a primeira saída enviada, então `header()` precisa rodar antes disso. Com `output_buffering` ligado, o texto do `echo` espera num buffer, e `header()` ainda funciona enquanto nada foi enviado.
- Veja o manual do PHP, "Command line usage".
```

```notes
2 = "A mesma linguagem, outro ambiente."
4 = "O primeiro item é o nome do script, não o primeiro argumento."
7 = "Depois que a saída é enviada, é tarde para cabeçalhos."
```

## sapi.php

```php
<?php

declare(strict_types=1);

echo PHP_SAPI, "\n";
echo $argc, "\n";
echo $argv[0], "\n";
```

```output
cli
1
sapi.php
```

```notes
5 = "`cli`, porque um terminal o executa."
6 = "Só o nome do script: nenhum argumento foi dado."
7 = "O item 0 é o próprio script."
```

## argumentos.php

```php
<?php

declare(strict_types=1);

function primeiroArgumento(array $palavras): string
{
    return $palavras[1] ?? "(nenhum)";
}

echo primeiroArgumento($argv), "\n";
echo primeiroArgumento(["ferramenta.php", "relatorio", "--tudo"]), "\n";
```

```output
(nenhum)
relatorio
```

```notes
7 = "`??` dá o valor reserva quando o item 1 não existe."
10 = "Executado sem argumentos."
11 = "Uma lista feita à mão, como o shell montaria."
```

# Extra: duas ferramentas embutidas

- `php -a` é um shell interativo para testes rápidos.
- `php -S` serve uma pasta, só para desenvolvimento.

## ideia.md

```md
# Duas ferramentas embutidas
- `php -a` abre um shell interativo: digite uma instrução, aperte enter e veja o resultado. Precisa da extensão `readline`.
- `php -S localhost:8000 -t public` serve a pasta `public` por HTTP, sem instalar servidor web.
- O servidor embutido é feito para desenvolvimento. O manual manda não usá-lo em produção.
- `php -v` mostra a versão, e `PHP_VERSION` a guarda dentro de um script.
- Estas lições rodam no PHP 8.5.
- Veja o manual do PHP, "Interactive shell" e "Built-in web server".
```

```notes
3 = "`-t` define a pasta servida."
4 = "Um desenvolvedor, uma máquina."
```

## experimentar.sh

```bash
php -a
php -S localhost:8000 -t public
php -v
```

```notes
1 = "Um shell interativo, não executado aqui."
2 = "Para quando você aperta Ctrl+C."
3 = "Mostra a versão."
```

## versao.php

```php
<?php

declare(strict_types=1);

echo PHP_VERSION, "\n";
echo PHP_VERSION_ID >= 80500 ? "8.5 ou mais novo" : "anterior ao 8.5", "\n";
```

```output
8.5.14
8.5 ou mais novo
```

```notes
5 = "A versão como texto."
6 = "`PHP_VERSION_ID` é um número, fácil de comparar."
```
