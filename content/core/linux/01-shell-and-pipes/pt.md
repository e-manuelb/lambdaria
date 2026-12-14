+++
title = "O shell e os pipes"
npc = "Mestre Dutra"
hello = [
  "Todo comando que você digita passa primeiro pelas minhas mãos.",
  "Eu leio a linha, abro as palavras, acho a ferramenta. Só então o trabalho começa.",
]
after = "Ferramentas pequenas, um pipe no meio e um status que você realmente olha."

[techniques.quote-every-expansion]
name = "Aspas em toda expansão"
desc = "Escreva \"$var\" e \"$(cmd)\": sem aspas, o resultado é dividido nos espaços e depois casado com nomes de arquivo."

[techniques.set-euo-pipefail]
name = "set -euo pipefail nos scripts"
desc = "Parar no primeiro erro, tratar variável não definida como erro e falhar o pipeline quando qualquer etapa falha."

[techniques.test-status-not-text]
name = "Teste o status, não o texto"
desc = "Pergunte o status de saída com if, && e ||, ou grep -q; não leia as mensagens do comando para saber se deu certo."
+++

# Um programa que lê linhas

- O shell é um programa (aqui o bash) que lê uma linha, expande, acha um programa pelo nome e o executa. Todo comando desta ilha passa por esse laço.
- Sistema de referência da ilha toda: Ubuntu 24.04 com bash 5.2. Todas as saídas mostradas foram gravadas nele.
- Um nome é procurado nas pastas do PATH, da esquerda para a direita. type diz o que o nome é; command -v só pergunta se ele foi achado.
- Um programa que termina deixa um status de saída: 0 é sucesso, qualquer outro valor é falha. O $? guarda o último, e && e || o leem.

## idea.md

```md
# Um programa que lê linhas
O **shell** é um programa comum que repete: ler uma linha, **expandir**, achar o programa, executar, esperar o **status de saída**. Esta ilha usa o `bash` 5.2 no Ubuntu 24.04.
- Um nome sem barra é procurado nas pastas do **PATH**, da esquerda para a direita; vale o primeiro que casar. `./deploy` tem barra, então nada é procurado.
- `type nome` diz o que ele é: um builtin como o `cd` (o próprio shell faz), um arquivo, um alias ou uma função. `command -v nome` é a versão silenciosa para scripts.
- Status `0` é sucesso, qualquer outro é falha. O `grep` responde 1 para "não achou" e 2 para "erro".
- `A && B` executa B só se A deu certo; `A || B` executa B só se A falhou.
```

```notes
3 = "O shell para no primeiro que casa, então uma pasta posta na frente do PATH vence a do sistema."
5 = "Num script, if grep -q x arquivo lê o status; ninguém analisa o texto."
```

```panel
kind = "table"
title = "Status que você encontra primeiro"
header = ["Status", "Costuma significar"]
rows = [
  ["0", "sucesso"],
  ["1", "falha genérica; no grep, não achou"],
  ["2", "uso errado ou erro, como arquivo que não dá para ler"],
  ["126", "achado, mas não executável"],
  ["127", "comando não encontrado"],
]
```

## path.sh

```bash
mkdir bin
printf '#!/bin/sh\necho ola do greet\n' > bin/greet
chmod +x bin/greet
greet 2>/dev/null || echo "nao achei, status $?"
PATH="$PWD/bin:$PATH"
type greet
greet
type -t cd
type -t grep
command -v nosuchtool || echo "ferramenta inexistente"
```

```output
nao achei, status 127
greet is /home/dev/lab/bin/greet
ola do greet
builtin
file
ferramenta inexistente
```

```notes
4 = "A mensagem vai para o ralo, mas o status fica: 127 é \"não encontrado\"."
5 = "Pasta na frente do PATH é procurada primeiro: o nosso greet é achado antes de qualquer outro com esse nome."
8 = "O cd precisa ser builtin: um programa separado não poderia mudar a pasta do shell."
```

## status.sh

```bash
grep -q root /etc/passwd
echo "root: $?"
grep -q nosuchuser /etc/passwd
echo "nosuchuser: $?"
grep -q root /no/such/file 2>/dev/null
echo "unreadable: $?"
grep -q nosuchuser /etc/passwd && echo achou || echo faltou
```

```output
root: 0
nosuchuser: 1
unreadable: 2
faltou
```

```notes
5 = "Status 2: o grep não conseguiu ler o arquivo, o que é diferente de \"não achou\"."
7 = "B roda depois de um sucesso, C depois da falha de qualquer coisa antes. Uma cadeia longa disso é difícil de ler: prefira um if."
```

# As aspas decidem o que é dividido

- Depois de expandir uma variável, o shell divide o resultado sem aspas nos espaços e o casa com nomes de arquivo (globbing: *, ?, [ab]).
- Aspas duplas mantêm o valor como uma palavra só. Aspas simples não expandem nada.
- Quem expande o padrão é o shell, não o programa: o rm nunca vê o *. Um padrão sem correspondência fica como foi digitado.
- Regra: aspas em toda expansão, "$var" e "$(cmd)".

## idea.md

```md
# As aspas decidem o que é dividido
Depois que um `$var` ou `$(cmd)` é expandido, o shell faz mais duas coisas com o resultado sem aspas: **divisão em palavras** nos espaços e **globbing** contra nomes de arquivo.
- `"$nome"`: uma palavra só, inteira. `$nome`: dividido em palavras e depois casado com arquivos.
- `'simples'`: nada expande. `"duplas"`: `$var` e `$(cmd)` ainda expandem, mas sem divisão e sem globbing.
- `*.log` é trocado pela lista ordenada de nomes que casam antes de o programa começar. Sem correspondência, o bash deixa `*.log` como digitado.
**Aspas em toda expansão**, sempre.
```

```notes
3 = "A divisão usa os caracteres do IFS (espaço, tab e nova linha por padrão). As aspas desligam os dois passos."
5 = "O programa só vê o resultado. Por isso rm * é perigoso numa pasta que você não olhou."
```

```panel
kind = "table"
title = "Três jeitos de escrever um valor"
header = ["Escrita", "$HOME e espaços", "* casa arquivos"]
rows = [
  ["sem aspas", "expande e divide", "expande"],
  ["aspas duplas", "expande, inteiro", "fica como digitado"],
  ["aspas simples", "fica como digitado", "fica como digitado"],
]
```

## quotes.sh

```bash
mkdir docs && cd docs
touch 'relatorio anual.txt' a.log b.log
name='relatorio anual.txt'
count() { echo "args: $#"; }
count $name
count "$name"
count *.log
count "*.log"
count *.zip
```

```output
args: 2
args: 1
args: 2
args: 1
args: 1
```

```notes
5 = "Duas palavras: o shell dividiu no espaço."
7 = "Dois arquivos casam, então o count recebe duas palavras."
8 = "Entre aspas a estrela é só uma estrela."
9 = "Não existe .zip: o padrão fica como digitado e o count recebe uma palavra."
```

```panel
kind = "list"
title = "Veja em"
items = [
  "deploy/staging/install.sh: linha 42, [ ! -s \\\"$incoming/$file\\\" ] põe aspas nas duas variáveis, então um nome com espaço continuaria sendo uma palavra.",
]
```

## purge.sh

{{quiz:c2-trap-1}}

# Ferramentas pequenas em fila

- a | b liga o stdout de a ao stdin de b. O stderr não vai no pipe.
- grep, cut, sort (-n para números), uniq -c e wc -l são as ferramentas pequenas. O xargs vira linhas em argumentos; nomes com espaço pedem find -print0 e xargs -0.
- O status de um pipeline é o do último comando.

## idea.md

```md
# Ferramentas pequenas em fila
`a | b` manda o **stdout** de `a` para o **stdin** de `b`. O **stderr** é outro canal: não passa pelo pipe.
- `grep pad` mantém as linhas que casam (`-c` conta, `-q` só define o status). `cut -d' ' -f1` guarda um campo.
- `sort` ordena como texto; `-n` como número, `-r` ao contrário, `-u` sem repetidas. `uniq -c` conta linhas iguais **vizinhas**, então ordene antes. `wc -l` conta linhas.
- `xargs cmd` lê linhas e executa `cmd` com elas como argumentos. Divide nos espaços; para nomes com espaço use `find ... -print0 | xargs -0 cmd`.
- O status de um pipeline é o status do **último** comando.
```

```notes
2 = "Entre os dois há um buffer no kernel: quem escreve espera quando ele enche."
4 = "Sem um sort antes, o uniq -c conta sequências, não totais."
```

```panel
kind = "flow"
title = "Lendo um pipeline de contagem"
steps = ["grep: mantém as linhas", "cut: mantém a coluna", "sort: junta as iguais", "uniq -c: conta cada grupo", "sort -rn: maior primeiro"]
```

## pipes.sh

```bash
cat > access.log <<'LOG'
10.0.0.7 GET /health 200
10.0.0.9 GET /orders 500
10.0.0.7 POST /orders 201
10.0.0.9 GET /orders 500
10.0.0.4 GET /health 200
10.0.0.9 GET /health 200
LOG
cut -d' ' -f1 access.log | sort | uniq -c | sort -rn
grep -c ' 500$' access.log
grep ' 200$' access.log | wc -l
```

```output
      3 10.0.0.9
      2 10.0.0.7
      1 10.0.0.4
2
3
```

```notes
9 = "Três passos bastam para ver quem mais chama: campo um, agrupado, contado e ordenado pela contagem."
10 = "O $ ancora o padrão no fim da linha, então um 500 num caminho ou endereço não casa."
```

## xargs.sh

```bash
mkdir logs
printf 'one\n' > 'logs/web 1.log'
printf 'two\nthree\n' > logs/db.log
find logs -name '*.log' -print0 | sort -z | xargs -0 wc -l
printf 'logs/web 1.log\nlogs/db.log\n' | xargs -n1 echo item:
```

```output
 2 logs/db.log
 1 logs/web 1.log
 3 total
item: logs/web
item: 1.log
item: logs/db.log
```

```notes
4 = "O byte NUL não aparece em nome de arquivo: é o único separador seguro. O sort -z ordena esses registros."
5 = "Sem o -0, o espaço parte o nome em dois: o segundo item não é um arquivo."
```

## sizes.log

{{quiz:c3-incident-1}}

# Falhar alto

- Um script segue depois de um erro, e um pipeline só informa a última etapa.
- set -e para na primeira falha (não a testada por if, && ou ||); set -u faz variável não definida virar erro; set -o pipefail falha o pipeline quando qualquer etapa falha.
- || echo "..." engole o erro: a linha dá certo e o -e não dispara.

## idea.md

```md
# Falhar alto
O shell segue depois de um erro, a menos que você mande o contrário. Três chaves, em geral escritas juntas como `set -euo pipefail`:
- `-e`: parar no primeiro comando que falha. Não vale para comando testado por `if`, `&&` ou `||`.
- `-u`: usar variável não definida é erro, não string vazia.
- `-o pipefail`: o pipeline falha se **qualquer** etapa falhar, não só a última.
```

```notes
3 = "Essa exceção é o que faz \"cmd || true\" ignorar uma falha de propósito."
5 = "Sem ele, o -e olha só a última etapa e muito pipeline quebrado passa."
```

```panel
kind = "table"
title = "Um pipeline de duas etapas"
header = ["Etapa que falha", "Status comum", "Com pipefail"]
rows = [
  ["a primeira", "0", "1"],
  ["a última", "1", "1"],
  ["nenhuma", "0", "0"],
]
```

## strict.sh

```bash
false | true
echo "padrao: $?"
set -o pipefail
false | true
echo "pipefail: $?"
cat > step.sh <<'SCRIPT'
set -euo pipefail
echo "passo 1"
echo data > f.txt
grep -q nothing f.txt
echo "passo 2"
SCRIPT
bash step.sh
echo "saida: $?"
cat > unset.sh <<'SCRIPT'
set -u
echo "pasta=$PASTA_BACKUP"
echo "depois"
SCRIPT
bash unset.sh 2>&1
echo "saida: $?"
```

```output
padrao: 0
pipefail: 1
passo 1
saida: 1
unset.sh: line 2: PASTA_BACKUP: unbound variable
saida: 1
```

```notes
1 = "O status do pipeline é o do true, a última etapa: 0, apesar de o false ter falhado."
10 = "O -e para aqui: o passo 2 nunca é impresso."
17 = "O -u nomeia a variável; sem ele o script imprimiria a pasta vazia."
```

```panel
kind = "list"
title = "Veja em"
items = [
  "deploy/staging/install.sh, linha 25: set -euo pipefail.",
  "deploy/staging/backup.sh é um script sh simples e começa com set -eu (linha 37): pipefail é recurso do bash.",
]
```

## release.sh

{{quiz:c4-trap-1}}

## nightly.log

{{quiz:c4-incident-1}}

# Indo mais fundo: um script que limpa depois

- Um script pequeno e seguro tem uma forma só: bash com set -euo pipefail, aspas em tudo, área de trabalho vinda do mktemp -d.
- trap '...' EXIT, escrito logo depois de criar a pasta, roda a limpeza quando o script termina, até depois de o set -e parar tudo.
- O shellcheck lê um script e aponta expansões sem aspas e outros deslizes clássicos. É conselho, não garantia.

## leftovers.log

{{quiz:c5-incident-1}}

## idea.md

```md
# Um script que limpa depois
Um script pequeno que é seguro deixar num servidor:
- Primeira linha `#!/usr/bin/env bash`, depois `set -euo pipefail`.
- Toda expansão entre aspas; argumentos conferidos antes de usar.
- Área de trabalho do `mktemp -d`, nunca um nome fixo como `/tmp/work` que duas execuções poderiam dividir.
- `trap 'rm -rf "$tmp"' EXIT` logo depois de criá-la: roda quando o script termina, acabando ou parado pelo `-e`.
- `shellcheck script.sh` antes do commit: aponta expansões sem aspas e outros deslizes clássicos.
```

```notes
6 = "O trap vai logo depois do mktemp, antes de qualquer trabalho que possa falhar."
7 = "Instale com apt install shellcheck. Ele só lê o arquivo; nada é executado."
```

## cleanup.sh

```bash
cat > job.sh <<'SCRIPT'
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
echo "$tmp" > where.txt
echo data > "$tmp/part"
test -f "$tmp/part" && echo "trabalhando numa pasta temporaria"
false
echo "nunca chega"
SCRIPT
bash job.sh
echo "status: $?"
test -e "$(cat where.txt)" || echo "a pasta temporaria sumiu"
```

```output
trabalhando numa pasta temporaria
status: 1
a pasta temporaria sumiu
```

```notes
4 = "Aspas simples: o $tmp é expandido quando o trap roda, não agora."
8 = "O set -e para o script aqui; o trap de EXIT ainda roda."
```

```panel
kind = "list"
title = "Veja em"
items = [
  "deploy/staging/install.sh, linha 39: um trap em EXIT remove os arquivos que ele criou se o deploy parar no meio.",
  "docs/deploy.md descreve o deploy de staging inteiro de que este script faz parte.",
]
```
