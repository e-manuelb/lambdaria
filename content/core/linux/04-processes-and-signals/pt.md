+++
title = "Processos e sinais"
npc = "Capataz Nico"
hello = [
  "Todo programa neste pátio é um operário com crachá e com chefe.",
  "Aprenda quem iniciou quem, e como mandar um operário parar sem fechar o portão nos dedos dele.",
]
after = "Peça primeiro, espere um pouco e recolha os seus filhos antes que se amontoem na porta."

[techniques.term-before-kill]
name = "TERM antes do KILL"
desc = "kill manda TERM, que o programa pode capturar para se limpar. Use kill -9 só depois que o TERM teve tempo e o processo continua lá."

[techniques.reap-children]
name = "Recolha o que você inicia"
desc = "Chame wait em todo filho em segundo plano: ele coleta o status de saída e apaga a entrada de zumbi da tabela de processos."

[techniques.exit-code-128-plus-signal]
name = "Leia 128 mais N"
desc = "Um status acima de 128 diz que um sinal matou o processo: 143 é TERM, 137 é KILL, 130 é INT."
+++
# Um processo e o que ele herda

- Processo é um programa em execução, com PID, pai, ambiente, diretório de trabalho e descritores de arquivo abertos.
- O shell inicia um programa em dois passos: o fork copia o shell, o exec troca o programa dentro da cópia. O PID sobrevive ao exec.
- O filho recebe cópias. O que ele muda fica com ele, então uma variável criada no filho nunca chega ao pai.

## idea.md

```md
# Um processo e o que ele herda
Um **processo** é um programa em execução. O kernel dá a cada um um **PID** (process id, identificador de processo), guarda o seu **pai** (o **PPID**) e mantém suas variáveis de ambiente, seu diretório de trabalho e seus **descritores de arquivo** abertos.
Para rodar `ls`, o shell usa dois passos: o **fork** copia o shell num filho com PID novo, depois o **exec** troca o programa do filho por `ls`. O PID não muda no exec.
O filho recebe **cópias** do ambiente, do diretório e dos descritores. O que ele muda nunca volta para o pai.
`ps -o` escolhe as colunas a imprimir e `pstree` desenha a árvore de pais e filhos.
`/proc/<pid>` mostra os mesmos fatos como arquivos; veja `proc(5)`.
```

```notes
3 = "Num pipeline como `ls | wc`, o shell faz um fork por comando."
5 = "O `=` depois do nome da coluna, como em `ps -o ppid=`, tira a linha de cabeçalho."
```

```panel
kind = "table"
title = "O que o filho recebe do pai"
header = ["Parte", "No filho"]
rows = [
  ["PID", "novo"],
  ["PPID", "o PID do pai"],
  ["Ambiente", "uma cópia"],
  ["Diretório de trabalho", "uma cópia"],
  ["Descritores 0, 1, 2", "os mesmos arquivos abertos"],
]
```

## inherit.sh

```bash
# Um processo herda uma copia do ambiente e do diretorio do pai
export SAUDACAO=ola
mkdir sub
cd sub
bash -c 'echo "o filho ve: $SAUDACAO"
echo "o diretorio do filho termina em: ${PWD##*/}"
[ "$PPID" -eq "$1" ] && echo "o pai do filho e o shell do script"
SAUDACAO=mudou' _ "$$"
echo "o pai continua com: $SAUDACAO"
# uma variavel criada no filho nunca sobe para o pai
bash -c 'SEGREDO=42'
echo "SEGREDO vale '${SEGREDO-vazio}'"
# os tres descritores padrao tambem sao herdados
bash -c 'ls /proc/$$/fd' | head -3 | paste -sd' '
```

```output
o filho ve: ola
o diretorio do filho termina em: sub
o pai do filho e o shell do script
o pai continua com: ola
SEGREDO vale 'vazio'
0 1 2
```

```notes
2 = "`export` põe a variável no ambiente que os filhos herdam. Sem ele, o filho não veria nada."
8 = "A atribuição acaba junto com o processo do filho."
14 = "Os descritores 0, 1 e 2 já estão abertos no filho antes de ele rodar uma linha."
```

## forkexec.sh

```bash
# fork cria um PID novo; exec mantem o PID e troca o programa
eu=$$
bash -c '[ "$$" -ne "$1" ] && echo "filho: PID novo"' _ "$eu"
bash -c 'exec bash -c "[ \$\$ -eq \$1 ] && echo mesmo PID depois do exec" _ $$'
# ps -o escolhe as colunas; o = depois do nome tira o cabecalho
ps -o comm= -p "$eu"
ps -o ppid= -p "$$" | grep -q '[0-9]' && echo "existe um pai"
```

```output
filho: PID novo
mesmo PID depois do exec
bash
existe um pai
```

```notes
4 = "O bash de fora roda `exec`: o programa muda mas o processo continua, então os dois shells mostram um PID só."
6 = "`ps -o comm=` imprime só o nome do programa."
```

# Jobs, wait e códigos de saída

- `cmd &` roda um comando em segundo plano. `$!` é o PID dele, `jobs` lista os jobs e `wait PID` bloqueia até ele acabar e devolve o status.
- Status 0 é sucesso. Quando um sinal matou o processo, o status é 128 mais o número do sinal: 143 é TERM, 137 é KILL, 130 é INT.
- Um `wait` sem argumento devolve 0 aconteça o que acontecer com os jobs, e um script que nunca espera pode acabar antes deles.

## idea.md

```md
# Jobs em segundo plano e o que eles devolvem
Ponha `&` e o shell inicia o comando e segue em frente. `$!` guarda o PID do último comando em segundo plano e `jobs` lista todos.
**`wait PID`** bloqueia até aquele processo acabar e devolve o seu **status de saída**. `wait` sem argumento espera todos, mas devolve 0 de qualquer jeito.
Um processo que acaba sozinho devolve um número de 0 a 255; 0 é sucesso. Um **morto por sinal** devolve **128 + N**, onde N é o número do sinal: `kill -l 143` imprime o nome para N = 15.
Só o pai consegue coletar o status de um filho.
```

```notes
3 = "Um `wait` sem argumento é uma barreira, não uma checagem: esconde toda falha."
```

```panel
kind = "table"
title = "Status de saída que você vai encontrar"
header = ["Status", "Significado usual"]
rows = [
  ["0", "sucesso"],
  ["1 a 125", "códigos de erro do próprio programa"],
  ["127", "comando não encontrado (definido pelo shell)"],
  ["130", "terminou por INT, Ctrl-C"],
  ["137", "terminou por KILL"],
  ["143", "terminou por TERM"],
]
```

## wait.sh

```bash
sleep 30 &
pid=$!
jobs
kill "$pid"
wait "$pid"
echo "TERM: $?"

sleep 30 &
kill -KILL $!
wait $! 2>/dev/null
echo "KILL: $?"

bash -c 'exit 3' &
wait $!
echo "saida normal: $?"

kill -l 130
```

```output
[1]+  Running                 sleep 30 &
TERM: 143
KILL: 137
saida normal: 3
INT
```

```notes
2 = "`$!` é o PID do job que acabou de começar."
5 = "`wait PID` devolve o status daquele job: 143 aqui."
10 = "O bash imprime uma mensagem para job morto por KILL, então o exemplo a silencia."
17 = "`kill -l` troca o número do sinal pelo nome; aceita 128 + N também."
```

## ci-step.sh

{{quiz:c2-trap-1}}

## incident-ci.log

{{quiz:c2-incident-1}}

# Sinais e trap

- Sinal é uma mensagem que o kernel entrega a um processo: TERM pede que ele pare, INT é o Ctrl-C, HUP diz que o terminal sumiu, CHLD diz que um filho acabou.
- `trap` roda seus comandos quando um sinal chega, e `trap ... EXIT` quando o shell sai.
- Mande TERM primeiro e KILL por último: o KILL não pode ser capturado e pula toda a limpeza.

## idea.md

```md
# Pedir com educação primeiro
Um **sinal** é uma mensagem para um processo. A ação padrão costuma ser encerrá-lo, mas o programa pode **capturar** quase todos os sinais e rodar código próprio antes.
- `TERM` pede que o programa pare. É o que `kill PID` manda.
- `INT` é o Ctrl-C. `HUP` quer dizer que o terminal fechou. `CHLD` avisa o pai de que um filho acabou.
- `KILL` (9) e `STOP` não podem ser capturados nem ignorados: o kernel age na hora e o programa não tem chance de se limpar.
`trap 'cmd' TERM` instala um tratador, e `trap 'cmd' EXIT` roda quando o shell sai por qualquer motivo. Veja `signal(7)`.
Então: mande `TERM`, espere um pouco, confira com `kill -0 PID` e só depois mande `KILL`.
```

```notes
6 = "Entre aspas duplas, o shell expande o texto quando o trap é criado, não quando dispara."
7 = "`kill -0` não manda nada: só informa se o processo existe."
```

## trap.sh

```bash
mkfifo pronto
(
  trap 'echo "gancho EXIT"; rm -f trabalho.tmp' EXIT
  trap 'echo "gancho TERM"; exit 143' TERM
  : > trabalho.tmp
  echo up > pronto
  while :; do sleep 0.1; done
) &
tarefa=$!
read -r _ < pronto
test -e trabalho.tmp && echo "o arquivo temporario existe"
kill -TERM "$tarefa"
wait "$tarefa"
echo "status: $?"
test -e trabalho.tmp || echo "o arquivo temporario sumiu"
```

```output
o arquivo temporario existe
gancho TERM
gancho EXIT
status: 143
o arquivo temporario sumiu
```

```notes
4 = "`exit 143` no tratador de TERM encerra o shell, o que dispara o trap de EXIT."
6 = "O FIFO sincroniza: o read do pai bloqueia até os traps existirem, então o TERM não chega cedo."
```

```panel
kind = "text"
title = "Veja em"
lines = [
  "`deploy/staging/install.sh` usa `trap ... EXIT` para que nenhuma cópia de uma chave enviada fique para trás, seja qual for o fim do script.",
]
```

## stubborn.sh

```bash
mkfifo pronto
(
  trap '' TERM
  echo up > pronto
  while :; do sleep 0.1; done
) &
teimoso=$!
read -r _ < pronto
kill -TERM "$teimoso"
kill -0 "$teimoso" && echo "ainda vivo depois do TERM"
kill -KILL "$teimoso"
wait "$teimoso" 2>/dev/null
echo "depois do KILL: $?"
```

```output
ainda vivo depois do TERM
depois do KILL: 137
```

```notes
3 = "Um comando de trap vazio faz o shell ignorar o sinal."
```

## stop.sh

{{quiz:c3-trap-1}}

## incident-restart.log

{{quiz:c3-incident-1}}

# Zumbis, órfãos e nohup

- Um filho que acabou fica como zumbi, estado Z, até o pai chamar wait. Não usa CPU nem memória, só uma vaga na tabela de processos, e `kill -9` não o remove.
- Órfão é um filho cujo pai acabou primeiro: o kernel o entrega a outro processo, normalmente o PID 1.
- `nohup` inicia um programa com o HUP ignorado, então fechar o terminal não o encerra. Um job comum em segundo plano morre de HUP.

## idea.md

```md
# Filhos que ninguém coletou
Quando um processo acaba, o kernel guarda o seu **status de saída** até o pai pedir com `wait`. Até lá o filho é um **zumbi**: estado `Z` no `ps`, morto, sem usar CPU nem memória, ocupando só uma vaga na tabela de processos.
Não dá para matar um zumbi: ele já está morto. Faça o **pai** chamar `wait`, ou encerre o pai: o PID 1 adota o zumbi e o coleta.
Um **órfão** é o oposto: o pai acaba primeiro e o filho segue rodando. O kernel o entrega ao PID 1, normalmente.
**`nohup`** inicia um programa com `HUP` ignorado, o sinal que um terminal ao fechar manda aos seus jobs. O ajuste sobrevive ao exec.
Para o PID 1 dentro de um contêiner, veja o mestre de contêineres.
```

## zombie.sh

```bash
# Um filho que terminou fica na tabela ate o pai chamar wait
mkfifo liberar
bash -c 'bash -c "read -r _ < liberar" & echo $! > filho.pid; exec sleep 5' &
pai=$!
until [ "$(ps -o comm= -p "$pai")" = sleep ]; do sleep 0.05; done
filho=$(cat filho.pid)
echo go > liberar
for i in $(seq 40); do
  estado=$(ps -o stat= -p "$filho")
  [ "${estado:0:1}" = Z ] && break
  sleep 0.05
done
echo "estado do filho: ${estado:0:1}"
kill -KILL "$filho"
estado=$(ps -o stat= -p "$filho")
echo "depois do kill -KILL: ${estado:0:1}"
kill "$pai"
wait "$pai" 2>/dev/null
echo "pai encerrado, status $?"
```

```output
estado do filho: Z
depois do kill -KILL: Z
pai encerrado, status 143
```

```notes
3 = "O bash do meio inicia um filho que bloqueia no FIFO e depois faz exec de `sleep`, que nunca chama wait."
7 = "Abrir o FIFO para escrita libera o filho. Ele acaba agora, e o pai não vai coletá-lo."
14 = "O KILL não faz nada a um zumbi: o processo já se foi, só sobrou a entrada na tabela."
```

## adopt.sh

```bash
# Um orfao e adotado; o nohup mantem o processo vivo depois do SIGHUP
mkfifo liberar
(
  bash -c 'ps -o ppid= -p $$ > ppid.antes; read -r _ < liberar; ps -o ppid= -p $$ > ppid.depois' &
  while [ ! -s ppid.antes ]; do sleep 0.05; done
)
echo "o subshell pai terminou"
echo go > liberar
for i in $(seq 40); do [ -s ppid.depois ] && break; sleep 0.05; done
antes=$(cat ppid.antes); depois=$(cat ppid.depois)
[ "$antes" -ne "$depois" ] && echo "o filho ganhou um pai novo"
kill -0 "$antes" 2>/dev/null || echo "o pai antigo sumiu"

sleep 30 &
comum=$!
nohup sleep 30 >/dev/null 2>&1 </dev/null &
blindado=$!
until [ "$(ps -o comm= -p "$blindado")" = sleep ]; do sleep 0.05; done
kill -HUP "$comum" "$blindado"
wait "$comum" 2>/dev/null
echo "sleep comum: $?"
sleep 0.2
kill -0 "$blindado" && echo "sleep com nohup: ainda rodando"
kill -TERM "$blindado"
wait "$blindado"
echo "depois do TERM: $?"
```

```output
o subshell pai terminou
o filho ganhou um pai novo
o pai antigo sumiu
sleep comum: 129
sleep com nohup: ainda rodando
depois do TERM: 143
```

```notes
4 = "O bash guarda o `$PPID` na partida, então o filho lê o pai pelo `ps` a cada vez."
16 = "O `nohup` ignora o HUP e depois faz exec; o ajuste sobrevive."
18 = "Espere o nohup virar `sleep`: antes disso, o HUP poderia atingir o próprio nohup."
```

## incident-zombies.log

{{quiz:c4-incident-1}}

# Indo além: grupos de processos e Ctrl-C

- Grupo de processos é um conjunto que o kernel pode sinalizar junto, e um pipeline é um grupo.
- O Ctrl-C faz o terminal mandar INT ao grupo em primeiro plano, então todo estágio do pipeline o recebe, não só o primeiro.
- `kill -TERM -- -PGID` com número negativo sinaliza o grupo inteiro. Um script sem controle de jobs mantém seus pipelines no grupo dele.

## idea.md

```md
# Um pipeline, um grupo
Todo processo pertence a um **grupo de processos**, e todo grupo a uma **sessão**. Um shell interativo põe cada pipeline num grupo próprio e diz ao terminal qual grupo está em **primeiro plano**.
Ao apertar Ctrl-C, o terminal manda `INT` a esse **grupo inteiro em primeiro plano**. Por isso `sleep 30 | sleep 31` para por completo: os dois estágios recebem o sinal, não só o último.
Um **PID negativo** no `kill` quer dizer grupo: `kill -TERM -- -1234` atinge todos os membros do grupo 1234.
Um script não tem controle de jobs a menos que rode `set -m`, então seus pipelines em segundo plano ficam no grupo do próprio script.
```

```notes
3 = "Um estágio que ignora o INT continua rodando: cada estágio decide por si."
4 = "O `--` impede o `kill` de ler o número negativo como opção."
```

## groups.sh

```bash
# Sem controle de jobs o pipeline fica no grupo do shell; com ele, ganha grupo proprio
membros() { ps -e -o pgid=,comm= | awk -v g="$1" '$1 == g && $2 == "sleep"' | wc -l; }

sleep 30 | sleep 31 &
meu=$(ps -o pgid= -p "$$" | tr -d ' ')
for i in $(seq 40); do [ "$(membros "$meu")" = 2 ] && break; sleep 0.05; done
echo "sleeps no grupo do proprio shell: $(membros "$meu")"
pkill -TERM -P "$$" sleep
wait 2>/dev/null

(
  set -m
  sleep 30 | sleep 31 &
  grupo=$(ps -o pgid= -p "$!" | tr -d ' ')
  for i in $(seq 40); do [ "$(membros "$grupo")" = 2 ] && break; sleep 0.05; done
  [ "$grupo" -ne "$meu" ] && echo "com set -m o pipeline tem grupo proprio"
  echo "sleeps nesse grupo: $(membros "$grupo")"
  kill -TERM -- "-$grupo"
  wait 2>/dev/null
  echo "restam depois de um kill ao grupo: $(membros "$grupo")"
) 2>/dev/null
```

```output
sleeps no grupo do proprio shell: 2
com set -m o pipeline tem grupo proprio
sleeps nesse grupo: 2
restam depois de um kill ao grupo: 0
```

```notes
12 = "`set -m` liga o controle de jobs, como num shell interativo: cada pipeline vira um grupo próprio."
18 = "Um PID negativo quer dizer o grupo inteiro, como o Ctrl-C do terminal."
```
