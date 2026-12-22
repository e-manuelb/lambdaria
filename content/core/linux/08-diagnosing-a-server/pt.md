+++
title = "Diagnosticando um servidor doente"
npc = "Mestre Sonda"
hello = [
  "Navio doente não diz onde dói. Você pergunta, uma coisa de cada vez.",
  "Não pegue a primeira chave inglesa. Primeiro pergunte o que mudou, depois pergunte a cada peça como ela está.",
]
after = "Mudança, depois CPU, memória, disco, rede. Nessa ordem, e com anotações."

[techniques.start-from-what-changed]
name = "Comece pelo que mudou"
desc = "Antes de qualquer ferramenta, liste o que mudou perto do primeiro sintoma: um deploy, uma edição de config, um job, o tráfego. A maioria dos incidentes vem depois de uma mudança."

[techniques.check-df-inodes]
name = "Veja o df -i quando o df -h mostra espaço"
desc = "Um disco pode ficar sem inodes com bytes sobrando. Se a escrita falha com espaço livre, o df -i mostra."

[techniques.find-port-holder]
name = "Descubra quem segura a porta antes de mudá-la"
desc = "Com 'Address already in use', o ss -ltnp nomeia o processo na porta. Entenda o que ele é antes de trocar a porta ou matá-lo."

[[further_reading]]
title = "Systems Performance"
author = "Brendan Gregg"
chapter = "capítulo 2 (metodologias)"
+++

# Pergunte o que mudou, depois pergunte a cada recurso

- Servidor doente é só um sintoma: lento, fora do ar ou falhando. Antes de qualquer ferramenta, pergunto o que mudou perto do primeiro sinal: um deploy, uma edição de config, um job novo, um pico de tráfego, um disco cheio.
- Depois passo por cada recurso com o USE: utilização (quão ocupado), saturação (trabalho esperando), erros (o que falhou).
- Os recursos são CPU, memória, disco e rede. Processos e logs mostram quem está por trás dos números.
- Anoto os horários enquanto olho: as anotações viram a linha do tempo do incidente.

## idea.md

```md
# Pergunte o que mudou, depois pergunte a cada recurso
Sintoma não é causa. A primeira pergunta: **o que mudou** perto do primeiro sinal? Um deploy, uma edição de config, um job do cron, o tráfego, a data de um certificado. A maioria dos incidentes tem uma mudança por trás, e a lista de mudanças é a pista mais barata.
Depois, para cada recurso, o **USE**:
- **Utilização** (Utilization): quanto dele está ocupado.
- **Saturação** (Saturation): trabalho esperando por ele (uma fila).
- **Erros** (Errors): operações que falharam.
Não reinicie primeiro. O reinício apaga a evidência: memória, arquivos abertos, o processo que estava errado.
Anote o horário de cada achado.
```

```panel
kind = "table"
title = "USE, recurso por recurso"
header = ["Recurso", "Utilização", "Saturação", "Erros"]
rows = [
  ["CPU", "`top`: percentual ocupado", "load acima do número de núcleos", "raros"],
  ["Memória", "`free -h`: usada", "swap crescendo, OOM", "morte por OOM no log do kernel"],
  ["Disco", "`df -h`: percentual usado", "escrita lenta, fila", "`No space left on device`"],
  ["Rede", "tráfego contra o link", "conexões se acumulando", "`Address already in use`, recusada"],
]
```

## first-minute.sh

```bash
# Transcrição: os números são de um servidor de verdade, não da pasta temporária da lição
uptime
nproc
free -h
df -h /
systemctl --failed --no-pager
```

```output
 14:32:07 up 41 days,  3:12,  1 user,  load average: 7.82, 6.95, 4.10
4
               total        used        free      shared  buff/cache   available
Mem:           7.8Gi       4.1Gi       311Mi       1.0Mi       3.7Gi       3.7Gi
Swap:          2.0Gi          0B       2.0Gi
Filesystem      Size  Used Avail Use% Mounted on
/dev/vda1        40G   38G     0 100% /
  UNIT LOAD ACTIVE SUB DESCRIPTION

0 loaded units listed.
```

```notes
2 = "Load 7,82 em 4 núcleos: saturação. Várias tarefas por núcleo esperando."
4 = "A memória livre é pouca, mas a disponível é alta: não é o problema. O cap. 2 mostra o porquê."
5 = "38G usados de 40G, nada disponível: o resto é a reserva do root no ext4."
```

```panel
kind = "text"
lines = [
  "Cinco comandos, dez segundos e dois achados: fila de CPU e disco raiz a 100%.",
  "Podem ser um problema só: tarefas travadas escrevendo em disco cheio aumentam o load.",
]
```

# CPU, memória e quem os usa

- O load average conta as tarefas que querem a CPU ou esperam o disco. Acima do número de núcleos (`nproc`) há fila.
- Na memória leio a disponível, não a livre: a memória ociosa vira cache.
- Quando a memória acaba de verdade, o kernel mata um processo e deixa uma linha no log: `dmesg`.

## idea.md

```md
# Load, memória e o último recurso do kernel
O **load average** (três números: 1, 5 e 15 minutos) conta as tarefas rodando ou esperando. Compare com os núcleos do `nproc`. Load alto com CPU quieta aponta para espera de disco.
**Memória:** no `free -h`, olhe a **available**. Uma **free** pequena com **buff/cache** grande é saudável. Problema parece swap crescendo.
No limite, o **OOM killer** do kernel escolhe um processo e manda `SIGKILL`. O processo não consegue capturá-lo, então o log dele fica mudo. A prova está no log do kernel: `dmesg`.
`ps -eo pid,stat,rss,comm --sort=-rss` lista os maiores primeiro. Um `Z` no stat é um **zumbi**: não guarda memória, só uma vaga, até o pai chamar `wait`.
```

## cpu-mem.sh

```bash
# Transcrição: precisa dos processos e do log do kernel de um servidor de verdade, e de sudo para o dmesg
ps -eo pid,stat,rss,comm --sort=-rss | head -4
ps -eo pid,ppid,stat,comm | awk '$3 ~ /^Z/'
sudo dmesg -T | grep -i 'out of memory'
```

```output
    PID STAT   RSS COMMAND
   2214 Sl  3318784 java
    881 Ssl  112340 node
      1 Ss    13056 systemd
   3071  2214 Z    worker <defunct>
[Mon Dec 14 03:12:44 2026] Out of memory: Killed process 4411 (java) total-vm:9120044kB, anon-rss:6890112kB, file-rss:0kB, shmem-rss:0kB, UID:998 pgtables:13280kB oom_score_adj:0
```

```notes
2 = "RSS em KiB: o java usa uns 3,2 GiB."
3 = "O pai do zumbi é o 2214: ele nunca chamou o wait."
4 = "O processo morto (4411) já não existe; o 2214 é a cópia que o systemd subiu depois."
```

## oom.log

{{quiz:c2-incident-1}}

# Disco: bytes, inodes e arquivos sem nome

- Disco cheio é falta de bytes (`df -h`) ou de inodes (`df -i`). Com bytes livres e "No space left on device", olho os inodes.
- O `du` e o `find -size +100k` acham os arquivos grandes.
- Se o `df` diz cheio e o `du` acha pouco, um arquivo apagado continua aberto. Para liberar um log vivo, eu o trunco.

## idea.md

```md
# Duas maneiras de acabar o disco
O `df -h` conta **bytes**; o `df -i` conta **inodes**, os registros que dão nome a cada arquivo. Uma pasta com milhões de arquivinhos pode gastar todos os inodes com bytes de sobra, e a escrita falha com "No space left on device".
O `du -b` soma bytes; `find dir -type f -size +100k` lista os arquivos grandes.
Se o `df` mostra disco cheio e o `du` acha bem menos, procure um arquivo **apagado mas aberto**: o `rm` tira o nome, mas o espaço fica enquanto um processo segura o arquivo. O `lsof +L1` os lista; `ls -l /proc/<pid>/fd` os marca `(deleted)`.
Para liberar um log vivo: `: > arquivo` trunca, o `rm` não libera. Ou reinicie quem o segura.
```

## disk.sh

```bash
mkdir -p var/log/app var/cache
head -c 300000 /dev/zero > var/log/app/access.log
head -c 40000 /dev/zero > var/log/app/error.log
head -c 1500 /dev/zero > var/cache/index.tmp
echo "maiores arquivos:"
du -b var/log/app/* var/cache/* | sort -rn | head -2
echo "acima de 100k:"
find var -type f -size +100k
echo "abaixo de 100k:"
find var -type f -size -100k | sort
```

```output
maiores arquivos:
300000	var/log/app/access.log
40000	var/log/app/error.log
acima de 100k:
var/log/app/access.log
abaixo de 100k:
var/cache/index.tmp
var/log/app/error.log
```

## held.sh

```bash
head -c 100000 /dev/zero > app.log
exec 3<> app.log
rm app.log
ls app.log 2>&1 | sed 's/^ls: //'
echo "ainda segurado:"
readlink /proc/$$/fd/3
echo "bytes ainda no disco: $(wc -c < /proc/$$/fd/3)"
: > /proc/$$/fd/3
echo "depois de truncar pelo fd: $(wc -c < /proc/$$/fd/3)"
exec 3>&-
if [ -e /proc/$$/fd/3 ]; then echo aberto; else echo "fd fechado"; fi
```

```output
cannot access 'app.log': No such file or directory
ainda segurado:
/home/dev/lab/app.log (deleted)
bytes ainda no disco: 100000
depois de truncar pelo fd: 0
fd fechado
```

```notes
2 = "O shell faz o papel do serviço: o fd 3 mantém o arquivo aberto."
3 = "O nome sumiu, mas os 100000 bytes continuam."
```

## cleanup.sh

{{quiz:c3-trap-1}}

## inodes.log

{{quiz:c3-incident-1}}

# Portas, logs e o primeiro erro

- Um serviço que morre ao subir com "Address already in use" é conflito de porta: outro processo a segura.
- O `ss -ltnp` lista os sockets TCP em escuta com o processo: l de listening, t de TCP, n de números, p de processo.
- Descubro quem é antes de mexer em qualquer coisa. Uma cópia antiga do mesmo serviço é a suspeita de sempre, e merece uma parada limpa.
- O `journalctl -u nome --since 03:00 | grep ERROR` mostra os erros do app. Leio o primeiro erro, porque os últimos costumam ser o eco dele.

## idea.md

```md
# Quem segura a porta, e o que o log disse primeiro
"Address already in use" quer dizer que outro processo escuta na porta. **Não troque a porta primeiro**: você pode deixar o dono de verdade intacto e quebrar um cliente.
`ss -ltnp 'sport = :8080'`: **l**istening, **t**cp, **n**umérico, **p**rocesso.
Depois decida: se é uma cópia antiga, pare com `TERM` e espere; se é outra coisa, troque a porta de propósito.
Nos logs, `journalctl -u orders --since 03:00 --no-pager | grep ERROR` filtra os erros de uma unidade desde as 03:00.
Leia a partir do **primeiro** erro: as linhas seguintes costumam ser consequência.
```

```notes
3 = "Sem sudo, o ss não nomeia processos alheios."
```

## ports.sh

```bash
# Transcrição: precisa de um serviço escutando de verdade, e de sudo para nomear o processo de outro usuário
sudo ss -ltnp 'sport = :8080'
```

```output
State  Recv-Q Send-Q Local Address:Port Peer Address:Port Process
LISTEN 0      4096         0.0.0.0:8080      0.0.0.0:*     users:(("java",pid=3987,fd=61))
```

```notes
2 = "A coluna Process nomeia o dono: java, pid 3987."
```

## logs.sh

```bash
# Transcrição: o journal só existe em um host systemd de verdade
journalctl -u orders --since 03:00 --no-pager | grep ERROR
```

```output
Dec 14 03:12:39 server orders[4411]: ERROR write /var/log/orders/app.log: No space left on device
Dec 14 03:12:40 server orders[4411]: ERROR health check failed: cannot write session file
```

## free-port.sh

{{quiz:c4-trap-1}}

## restart-loop.log

{{quiz:c4-incident-1}}

# Indo mais fundo: a nota do incidente

- A nota do incidente é como a próxima pessoa aprende com a noite de hoje. Tem linha do tempo, causa, correção e acompanhamento.
- A linha do tempo são fatos com horário. Palpite é marcado como palpite.
- A causa nomeia o mecanismo, não uma pessoa. O acompanhamento tem dono e data.

## note.md

```md
# A nota que a próxima pessoa lê
- **Linha do tempo:** uma linha por fato, com horário e fuso: 03:12 primeiro erro no journal; 03:20 plantão acionado; 03:41 log truncado.
- **Impacto:** quem notou o quê, e por quanto tempo.
- **Causa:** o mecanismo, em uma frase. Não "azar", não um nome.
- **Correção:** o que foi feito para parar o dano, e o que ainda é remendo.
- **Acompanhamento:** uma ação, um dono e uma data: "alerta a 80% de disco: Ana, sexta".
Marque palpite como palpite. Culpa não ensina ninguém; o mecanismo ensina.
```

## draft-note.log

{{quiz:c5-incident-1}}
