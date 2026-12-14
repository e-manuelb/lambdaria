+++
title = "O que o kernel faz por baixo do shell"
npc = "Mestre Portão"
hello = [
  "Todo comando que você digita acaba numa porta só, e quem guarda a chave é o kernel.",
  "Entenda o que ele faz atrás dessa porta e as noites estranhas ficam mais curtas.",
]
after = "O shell só pede. Quem decide é o kernel, e ele deixa rastro."

[techniques.strace-the-errno]
name = "Ler a syscall e o errno"
desc = "Programa que falha com mensagem vaga pediu algo ao kernel: o strace mostra a chamada que falhou e o errno que a explica."

[techniques.rss-not-vsz]
name = "RSS, não VSZ"
desc = "O OOM killer pesa a memória que o processo mantém na RAM (RSS). Um VSZ enorme é espaço de endereços, não vítima."

[techniques.fsync-before-trust]
name = "Descarregue antes de confiar"
desc = "Um write que retornou está no page cache, não no disco. Grave um arquivo temporário, sincronize e só então renomeie sobre o antigo."

[[further_reading]]
title = "Operating Systems: Three Easy Pieces"
author = "Remzi H. Arpaci-Dusseau e Andrea C. Arpaci-Dusseau"
chapter = "capítulos 4 a 7 (processos e escalonamento), 13 a 15 (espaços de endereçamento) e 39 e 40 (arquivos e diretórios)"
+++

# A porta única

- Um programa em modo usuário não toca em disco, rede nem outros processos: pede ao kernel por uma chamada de sistema.
- Toda função de biblioteca que faz E/S termina numa syscall: open, read, write, close, clone, execve, mmap.
- Uma chamada que falha devolve -1 e um errno; o programa imprime o texto dele.
- Quando a mensagem é vaga, o strace mostra as chamadas, e a que falhou é a pista.

## ideia.md

```md
# Uma porta para o kernel
Um programa roda em **modo usuário**: calcula, mas não lê disco, não envia pacote nem inicia processo sozinho.
Para isso ele faz uma **chamada de sistema** (**syscall**): a CPU passa ao kernel, que confere o pedido, faz o trabalho e volta.
- Arquivos usam `openat`, `read`, `write` e `close`; processos usam `clone` e `execve`; memória usa `mmap`.
- Uma chamada que falha devolve -1 e define um **errno**, como `ENOENT` (arquivo inexistente) ou `EACCES` (permissão negada). O programa imprime o texto dele.
A lista está em `syscalls(2)`; os códigos, em `errno(3)`.
```

```notes
3 = "O kernel confere uma vez, num só lugar: uma biblioteca não pula regra de permissão."
```

## strace.sh

```bash
# Transcrição: o strace exige ptrace e a lista de chamadas muda com a libc e o kernel
echo hello > note.txt
strace -e trace=openat,read,write cat note.txt 2>&1 >/dev/null | tail -n 5
```

```output
openat(AT_FDCWD, "note.txt", O_RDONLY)  = 3
read(3, "hello\n", 131072)              = 6
write(1, "hello\n", 6)                  = 6
read(3, "", 131072)                     = 0
+++ exited with 0 +++
```

```notes
3 = "Cada linha é uma syscall. O arquivo ganhou o descritor 3 porque 0, 1 e 2 estavam ocupados; read devolver 0 é o fim do arquivo."
```

## errno.sh

```bash
cat /nao/existe
echo "saida: $?"
ls /root
echo "saida: $?"
echo "oi" > nota.txt
chmod 000 nota.txt
cat nota.txt
echo "saida: $?"
```

```output
cat: /nao/existe: No such file or directory
saida: 1
ls: cannot open directory '/root': Permission denied
saida: 2
cat: nota.txt: Permission denied
saida: 1
```

```notes
1 = "O kernel respondeu ENOENT; o cat imprimiu o texto."
3 = "Mesma porta, outro errno: EACCES. Quem escolhe o código de saída é o programa, não o kernel."
```

## incidente-strace.log

{{quiz:c1-incident-1}}

# Quem fica com a CPU

- O escalonador dá a cada tarefa pronta uma fatia curta de CPU e alterna entre elas.
- Uma tarefa está pronta (R), dormindo (S), parada (T) ou esperando o disco (D). Dormir não gasta CPU.
- O load average conta tarefas em R e D: compare com os núcleos.
- Thread é uma tarefa que divide memória com as irmãs; um lock espera no kernel, num futex.

## ideia.md

```md
# Pronta, dormindo, esperando
O kernel mantém uma lista de **tarefas**: processos e threads. A cada tarefa **pronta** ele dá uma fatia curta de CPU e troca: uma **troca de contexto**.
- `R`: quer CPU. `S`: espera timer, pipe ou lock, sem usar nenhuma. `T`: pausada por sinal. `D`: espera o disco, sem poder ser interrompida.
- O **load average** é a média de tarefas em `R` ou `D` em 1, 5 e 15 minutos. Compare com os núcleos: 8 é ocioso em 16 núcleos e fila em 2.
- O `nice` (-20 a 19) empurra a prioridade; não limita a CPU.
- Uma **thread** é uma tarefa que divide memória com as irmãs do processo: `ls /proc/<pid>/task` lista todas.
- A thread que espera um lock dorme no kernel por um **futex** e não custa nada até ser acordada.
```

```notes
5 = "Número maior é prioridade menor; valor negativo pede root."
```

## estados.sh

```bash
sleep 3 &
pid=$!
sleep 0.3
echo "esperando um timer: $(ps -o stat= -p "$pid")"
kill -STOP "$pid"
sleep 0.3
echo "parado por sinal: $(ps -o stat= -p "$pid")"
kill -CONT "$pid"
kill "$pid"
wait "$pid" 2>/dev/null
echo "nice de um shell comum: $(ps -o ni= -p $$ | tr -d ' ')"
nice -n 7 bash -c 'echo "nice de um educado: $(ps -o ni= -p $$ | tr -d " ")"'
```

```output
esperando um timer: S
parado por sinal: T
nice de um shell comum: 0
nice de um educado: 7
```

```notes
4 = "Dormindo: pediu ao kernel que a acorde depois e saiu da CPU."
11 = "A coluna ni é o nice; $$ é o PID do shell."
```

## carga.sh

```bash
# Transcrição: o load e o número de threads dependem da máquina
uptime
nproc
ls /proc/$(pgrep -o java)/task | wc -l
```

```output
 14:22:05 up 12 days,  3:41,  2 users,  load average: 7.82, 6.15, 3.20
4
37
```

```notes
2 = "Load 7,82 em 4 núcleos: cerca de duas tarefas por núcleo, subindo há 15 minutos."
4 = "37 tarefas numa só JVM: as threads dela."
```

## incidente-carga.log

{{quiz:c2-incident-1}}

# Memória que não está lá

- Cada processo tem o seu espaço de endereços; o kernel liga páginas (4 KiB) à RAM só quando tocadas.
- VSZ é o espaço mapeado; RSS é o que está na RAM agora.
- O page cache guarda arquivos na RAM sobrando; swap é disco usado quando a RAM aperta.
- Sem memória e sem swap, o OOM killer mata quem tem a maior pontuação, em boa parte pelo RSS.

## ideia.md

```md
# Páginas, não bytes
Cada processo tem o seu **espaço de endereços**, dividido em **páginas** (4 KiB). Uma página só ganha RAM quando é tocada.
- **VSZ** (`VmSize`) é tudo que está mapeado. **RSS** (`VmRSS`) é o que está na RAM agora.
- O **page cache** guarda arquivos lidos há pouco na RAM sobrando. O `free` o conta como `available`: pode ser descartado na hora.
- **Swap** é disco lento usado quando a RAM aperta.
- Sem os dois, o **OOM killer** pontua cada processo, sobretudo pelo RSS mais o swap, deslocado pelo `oom_score_adj`, e manda SIGKILL ao primeiro. A linha vai para o `dmesg`.
```

```notes
6 = "O oom_score_adj vai de -1000 (nunca matar) a 1000 (matar primeiro)."
```

## memoria.sh

```bash
echo "tamanho da pagina: $(getconf PAGESIZE) bytes"
rss() { awk '/^VmRSS/ {print $2}' /proc/$$/status; }
vsz() { awk '/^VmSize/ {print $2}' /proc/$$/status; }
antes=$(rss)
grande=$(head -c 30000000 /dev/zero | tr '\0' x)
depois=$(rss)
echo "tamanho do texto: ${#grande}"
[ $((depois - antes)) -gt 20000 ] && echo "o RSS cresceu mais de 20 MB"
[ "$(vsz)" -gt "$depois" ] && echo "o VSZ e maior que o RSS"
echo 500 > /proc/$$/oom_score_adj
echo "oom_score_adj: $(cat /proc/$$/oom_score_adj)"
```

```output
tamanho da pagina: 4096 bytes
tamanho do texto: 30000000
o RSS cresceu mais de 20 MB
o VSZ e maior que o RSS
oom_score_adj: 500
```

```notes
5 = "Um texto de 30 MB são páginas tocadas, então contam no RSS."
10 = "Subir o próprio oom_score_adj é permitido; baixar exige privilégio."
```

## oom.sh

```bash
# Transcrição: exige uma máquina que ficou mesmo sem memória e sudo para o dmesg
sudo dmesg -T | grep -i 'killed process'
```

```output
[Sat Dec 12 03:14:07 2026] Out of memory: Killed process 4127 (java) total-vm:9437184kB, anon-rss:3821004kB, file-rss:0kB, shmem-rss:0kB, UID:1000 pgtables:7860kB oom_score_adj:0
```

## memoria-top.sh

{{quiz:c3-trap-1}}

## incidente-oom.log

{{quiz:c3-incident-1}}

# Nomes, inodes e blocos

- Um arquivo é um inode (dono, modo, tamanho, blocos); o nome mora numa tabela de diretório.
- Renomear num sistema de arquivos só edita essa tabela.
- Inodes são finitos: df -i os conta, df -h conta blocos.
- Um write cai primeiro no page cache; para trocar um arquivo com segurança, grave um temporário, sincronize e renomeie.
- O flock tranca entre processos enquanto o arquivo fica aberto.

## ideia.md

```md
# O nome é uma linha de tabela
Um arquivo é um **inode**: dono, modo, tamanho e a lista de blocos. O nome mora em outro lugar: um **diretório** é uma tabela de nome e número de inode.
- O `mv` dentro de um sistema de arquivos edita linhas da tabela e não copia dados.
- Um sistema de arquivos tem um número fixo de inodes. O `df -i` mostra; o `df -h` mostra blocos. Milhões de arquivos pequenos podem encher um e não o outro.
- O `write` retorna com o dado no **page cache**; uma queda antes do descarregamento o perde. O `fsync` (ou `sync arquivo`) espera o disco.
- Para trocar um arquivo com segurança: grave um temporário no mesmo diretório, faça `sync` nele e só então `mv` sobre o nome antigo. A renomeação é atômica: o leitor vê o arquivo antigo ou o novo.
- O `flock` tranca um arquivo aberto; os outros esperam ou falham. Ele cai quando o descritor fecha.
```

```notes
6 = "O temporário precisa estar no mesmo sistema de arquivos, senão a renomeação vira cópia."
7 = "O lock é consultivo: todo programa precisa pedi-lo."
```

## inodes.sh

```bash
echo "ada" > a.txt
ln a.txt b.txt
ln -s a.txt c.txt
[ "$(stat -c %i a.txt)" = "$(stat -c %i b.txt)" ] && echo "a e b: mesmo inode"
[ "$(stat -c %i a.txt)" != "$(stat -c %i c.txt)" ] && echo "c: inode proprio (um symlink)"
stat -c '%n links=%h' a.txt
rm a.txt
cat b.txt
stat -c '%n links=%h' b.txt
cat c.txt
```

```output
a e b: mesmo inode
c: inode proprio (um symlink)
a.txt links=2
ada
b.txt links=1
cat: c.txt: No such file or directory
```

```notes
2 = "Um hard link é uma segunda linha da tabela para o mesmo inode."
8 = "O dado sobrevive: o inode ainda tem um nome."
```

## flock.sh

```bash
exec 9> tarefa.lock
flock -n 9 && echo "dono: pegou o lock"
flock -n tarefa.lock true || echo "outro processo: ocupado"
exec 9>&-
flock -n tarefa.lock true && echo "outro processo: pegou depois de soltar"
```

```output
dono: pegou o lock
outro processo: ocupado
outro processo: pegou depois de soltar
```

```notes
1 = "O exec só com redirecionamento abre o arquivo no descritor 9 até o fim do script."
4 = "Fechar o descritor é o que solta o lock."
```

## trocar-config.sh

{{quiz:c4-trap-1}}

## incidente-disco.log

{{quiz:c4-incident-1}}

# Indo mais fundo: lendo o /proc

- O /proc é o kernel respondendo em forma de arquivo: um diretório por processo e alguns arquivos do sistema todo.
- O /proc/self é o processo que lê, então o grep enxerga o grep, não o seu shell.
- O status traz nome, estado, número de threads e os campos de memória; o meminfo traz os totais da máquina.

## proc.md

```md
# O kernel em forma de arquivos
O `/proc` não está no disco: o kernel monta cada arquivo na hora em que você o lê.
- `/proc/<pid>/status`: `Name`, `State`, `Threads`, `VmSize`, `VmRSS`, `Cpus_allowed_list`.
- `/proc/<pid>/task/`: um diretório por thread. `/proc/<pid>/fd/`: os descritores abertos.
- `/proc/meminfo`: `MemTotal`, `MemFree` (intocada), `MemAvailable` (o que um programa novo consegue) e `Cached` (o page cache).
- `/proc/self` aponta para quem o lê. Em `grep Name /proc/self/status`, esse alguém é o grep.
Veja `proc(5)` para cada campo.
```

```notes
5 = "MemFree pequena é normal numa máquina saudável: RAM sem uso é RAM desperdiçada, então o kernel a enche de cache."
6 = "O shell que quer o próprio status usa a variável que guarda o PID: /proc/$$/status."
```

## proc.sh

```bash
grep -E '^(Name|State|Threads):' /proc/self/status
total=$(awk '/^MemTotal/ {print $2}' /proc/meminfo)
avail=$(awk '/^MemAvailable/ {print $2}' /proc/meminfo)
[ "$avail" -le "$total" ] && echo "MemAvailable <= MemTotal"
```

```output
Name:	grep
State:	R (running)
Threads:	1
MemAvailable <= MemTotal
```

```notes
1 = "As três linhas descrevem o próprio grep, não o shell que o iniciou."
```
