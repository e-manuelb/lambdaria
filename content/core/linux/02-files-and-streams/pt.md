+++
title = "Arquivos, diretórios e fluxos"
npc = "Encanador Bica"
hello = [
  "Tudo que se mexe nesta casa passa por um cano, e todo cano tem um número.",
  "Aprenda para onde cada um vai, porque água que sai pela porta errada alaga o cômodo errado.",
]
after = "Diga para onde vão os erros e nunca confie num nome que já foi apagado."

[techniques.redirect-stderr-explicitly]
name = "Diga para onde vai o stderr"
desc = "Os erros viajam no descritor 2. Redirecione de propósito, com 2>&1 depois do arquivo, ou eles escapam do seu log."

[techniques.find-print0-xargs0]
name = "Nome de arquivo termina em NUL"
desc = "Ligue find -print0 a xargs -0, e um nome com espaço continua sendo um só argumento."

[techniques.deleted-open-file-holds-disk]
name = "Arquivo apagado e aberto ainda ocupa disco"
desc = "O rm tira um nome, não o dado: enquanto um processo mantém o arquivo aberto, o espaço continua usado até ele fechar."
+++

# Uma árvore, vários tipos de arquivo

- Um sistema Linux tem uma árvore só, que começa em `/`, sem letras de unidade. Tudo se alcança por um caminho.
- `/etc` é configuração, `/var/log` são logs que sobrevivem ao reboot, `/tmp` é rascunho que pode ser limpo na inicialização.
- `/proc` parece arquivo, mas o kernel escreve o texto quando você lê. "Tudo é arquivo" quer dizer que as mesmas chamadas de ler e escrever servem para tudo isso.

## idea.md

```md
# Uma árvore, vários tipos de arquivo
Um sistema Linux tem **uma árvore**, com raiz em `/`. Um caminho nomeia cada lugar dela.
- `/etc`: configuração. `/var/log`: logs que precisam sobreviver ao reboot. `/tmp`: rascunho que pode ser esvaziado na inicialização.
- `/proc` mostra dados ao vivo do **kernel** (o núcleo do sistema operacional) e dos processos como se fossem arquivos. Nada fica guardado: o kernel monta o texto quando você lê.
**"Tudo é arquivo"** quer dizer que um só conjunto de chamadas, `open`, `read` e `write`, serve para arquivos, dispositivos, pipes e `/proc`.
O limite: nem tudo é dado em disco. Um dispositivo como `/dev/null` é uma porta para o kernel, e um pipe guarda dados só até alguém ler.
```

```notes
4 = "Rode `cat /proc/uptime` duas vezes: o número muda porque o kernel calcula a cada leitura."
5 = "Mesmos verbos, comportamentos diferentes: dá para acrescentar a um log, mas não a `/proc`."
```

```panel
kind = "table"
title = "Onde cada coisa mora"
header = ["Caminho", "O que guarda", "Sobrevive ao reboot?"]
rows = [
  ["/etc", "configuração", "sim"],
  ["/var/log", "logs", "sim"],
  ["/tmp", "arquivos de rascunho", "sem garantia"],
  ["/proc", "dados vivos do kernel e dos processos", "não: nada é guardado"],
]
```

## tree.sh

```bash
mkdir -p site/etc site/var/log
echo 'port=8080' > site/etc/app.conf
echo 'started' > site/var/log/app.log
find site -type f | sort
cat site/etc/app.conf
cat /proc/self/comm
[ -c /dev/null ] && echo "/dev/null e um dispositivo, nao um arquivo em disco"
wc -c < /dev/null
```

```output
site/etc/app.conf
site/var/log/app.log
port=8080
cat
/dev/null e um dispositivo, nao um arquivo em disco
0
```

```notes
4 = "O `find` percorre a árvore sob `site`; o `sort` fixa a ordem, então a saída é igual em qualquer máquina."
6 = "`/proc/self` é o processo que abre o arquivo: aqui, o `cat`. O kernel produziu esse texto na hora."
7 = "`-c` testa se é um dispositivo de caracteres. `/dev/null` não é dado em disco."
8 = "Ler `/dev/null` sempre devolve zero bytes."
```

```panel
kind = "text"
lines = [
  "Para ver em código real: `deploy/staging/backup.sh` cria sua pasta de rascunho com `mktemp -d` (dentro de `/tmp`), e `deploy/staging/install.sh` monta uma pasta de configuração em `/etc/caddy`.",
]
```

# Três fluxos e para onde vão

- Cada processo começa com três descritores abertos: 0 é stdin, 1 é stdout, 2 é stderr.
- `>` apaga o arquivo antes, `>>` acrescenta, `2>` redireciona só os erros, e `/dev/null` engole o que for mandado para ele.
- `2>&1` copia para onde o 1 aponta naquele momento, então vem depois de `> arquivo`, não antes.

## idea.md

```md
# Três fluxos e para onde vão
Todo processo começa com três **descritores de arquivo** abertos, números que ele usa para se referir a arquivos abertos: `0` é o **stdin**, `1` é o **stdout**, `2` é o **stderr**.
Os programas imprimem resultados no 1 e reclamações no 2. No terminal os dois chegam à tela, mas são dois fluxos.
- `>` aponta o 1 para um arquivo e o esvazia antes. `>>` acrescenta. `2>` aponta o 2 para um arquivo.
- `2>&1` quer dizer "aponte o 2 para onde o 1 aponta **agora**". O shell lê os redirecionamentos da esquerda para a direita: `> arquivo 2>&1` manda os dois para o arquivo, e `2>&1 > arquivo` manda os erros para o stdout antigo e só os resultados para o arquivo.
- `/dev/null` aceita toda escrita e não guarda nada.
Um pipe `|` leva só o stdout. Um comando que falha em silêncio costuma ter o stderr indo para onde você não olhou.
```

```notes
5 = "Da esquerda para a direita: depois de `> arquivo`, o descritor 1 é o arquivo, e o `2>&1` copia isso."
6 = "Só `> /dev/null` esconde os resultados, mas os erros continuam aparecendo."
7 = "Só o stdout passa pelo pipe."
```

## streams.sh

```bash
fala() { echo "para o stdout"; echo "para o stderr" >&2; }
echo "--- > arquivo 2>&1"
fala > ambos.txt 2>&1
wc -l < ambos.txt
echo "--- 2>&1 > arquivo"
fala 2>&1 > so-saida.txt
wc -l < so-saida.txt
echo "--- > /dev/null"
fala > /dev/null
echo um > diario.txt
echo dois >> diario.txt
echo tres > diario.txt
cat diario.txt
```

```output
--- > arquivo 2>&1
2
--- 2>&1 > arquivo
para o stderr
1
--- > /dev/null
para o stderr
tres
```

```notes
3 = "Arquivo primeiro, depois `2>&1`: as duas linhas caem em `ambos.txt`."
6 = "Ordem invertida: o erro vai para o stdout antigo, a tela. O arquivo recebe uma linha."
9 = "Só o stdout é descartado. O erro ainda aparece."
12 = "`>` esvazia o arquivo antes de escrever, então só sobra `tres`."
```

## incident-deploy.log

{{quiz:c2-incident-1}}

# Here-docs, tee e find

- Um here-doc entrega um bloco de texto a um comando; com o delimitador entre aspas, nada dentro dele é expandido.
- O `tee` copia o stdin para o stdout e para um arquivo, e `-a` acrescenta.
- O `find` escolhe arquivos por nome, tipo e idade, o `stat` mostra fatos de um arquivo, e `-print0` com `xargs -0` mantém inteiros os nomes com espaço.

## idea.md

```md
# Here-docs, tee e find
Um **here-doc** (`<<'FIM'`) entrega várias linhas de texto a um comando. Com o delimitador entre aspas, `$HOME` fica literal; sem aspas, o shell expande antes.
`tee arquivo` escreve o stdin no arquivo **e** repassa adiante. `tee -a` acrescenta em vez de esvaziar.
O `find` percorre uma árvore e testa cada entrada: `-name`, `-type f`, `-newer outro`. Ele lê as opções da esquerda para a direita, e uma ação como `-delete` roda para toda entrada que chegou até ela: `-delete -name '*.velho'` apaga **tudo** antes de olhar o teste de nome.
`stat -c '%s %n' arquivo` mostra os fatos escolhidos: tamanho, nome.
Nomes podem ter espaços ou quebras de linha. `find ... -print0` termina cada nome com um byte NUL e `xargs -0` separa nele, então um nome continua sendo um argumento só.
```

```notes
4 = "A ordem dos testes e das ações do `find` é a ordem do trabalho: ponha os filtros primeiro."
6 = "Um pipe comum separa os nomes nos espaços; o NUL não pode aparecer dentro de um nome."
```

## files.sh

```bash
cat > ambiente.env <<'FIM'
SERVIDOR=server
MODO=homologacao
FIM
wc -c < ambiente.env
echo "MANTER=sim" | tee -a ambiente.env | tr a-z A-Z
wc -l < ambiente.env
mkdir registros
printf 'aaaa' > registros/velho.log
printf 'bb' > 'registros/dois nomes.log'
printf 'cccccc' > registros/novo.log
touch -d '2026-01-01 00:00 UTC' registros/velho.log
touch -d '2026-03-01 00:00 UTC' registros/novo.log 'registros/dois nomes.log'
find registros -name '*.log' -newer registros/velho.log | sort
stat -c '%s bytes: %n' registros/velho.log
find registros -name '*.log' | xargs wc -c 2>&1 | grep -c 'No such'
find registros -name '*.log' -print0 | xargs -0 wc -c | tail -n 1
```

```output
33
MANTER=SIM
3
registros/dois nomes.log
registros/novo.log
4 bytes: registros/velho.log
2
12 total
```

```notes
1 = "Delimitador entre aspas: nada dentro é expandido."
6 = "O `tee -a` acrescenta e ainda deixa a linha seguir para o `tr`."
14 = "`-newer` compara datas de modificação, que fixamos com `touch -d`."
16 = "Separado no espaço: o `wc` recebe `registros/dois` e `nomes.log`, que não existem."
17 = "Com separador NUL, o nome fica inteiro."
```

## purge.sh

{{quiz:c3-trap-1}}

# Nomes, links e arquivos apagados

- Um diretório lista nomes que apontam para dados; hard link é outro nome para o mesmo dado, symlink é um arquivo com um caminho.
- O `rm` tira um nome. O dado só vai embora quando o último nome some e nenhum processo o mantém aberto.
- Arquivo apagado que um processo mantém aberto continua ocupando disco, e o `df` o conta.

## idea.md

```md
# Nomes, links e arquivos apagados
Os dados de um arquivo ficam sob um **inode**, um registro que o kernel mantém. Uma entrada de diretório é só um nome que aponta para um inode.
- Um **hard link** (`ln a b`) é um segundo nome para o mesmo inode. Edite por um nome e o outro enxerga. Hard link não atravessa sistemas de arquivos.
- Um **link simbólico** (`ln -s a b`) é um arquivo minúsculo com o caminho `a`. Se `a` some, o link fica **pendurado**.
- O `rm` desfaz um nome. O espaço só é liberado quando não sobra nome **e** nenhum processo mantém o arquivo aberto.
Um serviço que abriu o log e depois o teve apagado continua escrevendo no arquivo invisível. O `df` mostra o disco cheio enquanto o `du` não acha culpado.
```

```notes
5 = "Tirar um nome não é tirar o dado."
```

## links.sh

```bash
echo dado > original.txt
ln original.txt dura.txt
ln -s original.txt simbolica.txt
stat -c '%h nomes para o arquivo' original.txt
[ "$(stat -c %i original.txt)" = "$(stat -c %i dura.txt)" ] && echo "dura: mesmo inode"
[ "$(stat -c %i original.txt)" != "$(stat -c %i simbolica.txt)" ] && echo "simbolica: arquivo proprio"
rm original.txt
cat dura.txt
cat simbolica.txt
readlink simbolica.txt
```

```output
2 nomes para o arquivo
dura: mesmo inode
simbolica: arquivo proprio
dado
cat: simbolica.txt: No such file or directory
original.txt
```

```notes
5 = "Mesmo número de inode, logo o mesmo arquivo. Comparamos em vez de imprimir o número."
9 = "O symlink segue um caminho que não existe mais."
```

## open-delete.sh

```bash
head -c 1000 /dev/zero > grande.dat
exec 3< grande.dat
rm grande.dat
[ -e grande.dat ] || echo "o nome sumiu"
wc -c <&3
readlink /proc/$$/fd/3
exec 3<&-
```

```output
o nome sumiu
1000
/home/dev/lab/grande.dat (deleted)
```

```notes
3 = "O nome sai; o dado fica enquanto o descritor 3 viver."
6 = "O kernel mostra para onde ele aponta, marcado como apagado."
```

## incident-disk.log

{{quiz:c4-incident-1}}

# Indo além: logs que giram

- A rotação renomeia `app.log` para `app.log.1` e cria um `app.log` novo. Um processo que manteve o arquivo antigo aberto continua escrevendo no renomeado.
- `tail -f` segue o arquivo aberto, `tail -F` segue o nome, então sobrevive à rotação.
- Muitos daemons reabrem o log ao receber `HUP`.

## idea.md

```md
# Indo além: logs que giram
A **rotação** impede que os logs cresçam para sempre: renomeia `app.log` para `app.log.1` e cria um `app.log` vazio.
- Um programa com um descritor aberto não sabe do renome: continua escrevendo em `app.log.1`.
- Solução: pedir que ele reabra o log. Muitos daemons fazem isso ao receber **HUP**, um sinal enviado com `kill -HUP`.
- `tail -f` segue o arquivo aberto; depois da rotação continua olhando `app.log.1`. `tail -F` segue o **nome** e troca para o arquivo novo. No `less`, `+F` faz o mesmo que `tail -f`.
```

```notes
5 = "Use `-F` para um log que gira: com `-f` o monitor fica no arquivo renomeado."
```

## rotate.sh

```bash
exec 3>>app.log
echo "antes da rotacao" >&3
mv app.log app.log.1
echo "depois da rotacao" >&3
ls app.log*
cat app.log.1
exec 3>&-
exec 3>>app.log
echo "depois de reabrir" >&3
exec 3>&-
cat app.log
```

```output
app.log.1
antes da rotacao
depois da rotacao
depois de reabrir
```

```notes
3 = "Rotação por renome: o descritor aberto segue o arquivo, não o nome."
5 = "Só existe o arquivo renomeado: o app escreveu lá."
8 = "Reabrir: o descritor 3 agora aponta para um `app.log` novo."
```

## incident-rotate.log

{{quiz:c5-incident-1}}
