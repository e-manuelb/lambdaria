+++
title = "SSH e chaves"
npc = "Seu Tranca"
hello = [
  "Uma fechadura de duas metades: uma eu entrego a todo mundo, a outra nunca sai do meu bolso.",
  "Quem entra é decidido pelo que você prova, não pelo que você lembra.",
]
after = "Confie numa chave uma vez, de olhos abertos. Depois, deixe as máquinas conferirem."

[techniques.key-file-modes]
name = "Arquivos de chave 0600, .ssh 0700"
desc = "A chave privada e o authorized_keys só o dono lê, e o ~/.ssh fica fechado para os outros: o ssh ignora chave aberta demais e o sshd recusa diretório que outros podem escrever."

[techniques.verify-host-keys]
name = "Confira a chave do servidor, nunca pule"
desc = "Compare a impressão digital de um servidor novo com uma fonte em que você confia antes de responder yes, e nunca desligue a checagem para passar por um aviso de chave trocada."

[techniques.keys-only-login]
name = "Só chaves, senha desligada"
desc = "Com o login por chave funcionando numa segunda sessão, ponha PasswordAuthentication no e PermitRootLogin no: adivinhar senha nunca entra."
+++

# Duas metades de uma chave

- Um par de chaves são dois arquivos: a metade privada fica na sua máquina, a pública vai para os servidores.
- O servidor nunca vê a chave privada: ele manda um desafio e o seu cliente o assina.
- ed25519 é o padrão moderno: chave curta, rápida, sem tamanho para escolher.
- A frase-senha cifra o arquivo privado; numa chave descartável de demonstração, deixamos vazia.

## idea.md

```md
# Prove sem entregar
`ssh-keygen -t ed25519` grava **dois arquivos**: a **chave privada** e a **chave pública** (`.pub`, uma linha).
- A metade pública pode ser colada em qualquer lugar. A privada nunca sai da máquina que a criou.
- Para entrar, o servidor manda um desafio aleatório; o seu cliente o **assina** com a chave privada. O servidor confere a assinatura com a pública.
- Uma **frase-senha** (`-N`) cifra o arquivo privado. Chave de verdade leva uma.
- A chave privada é um arquivo, então segue as regras de permissão que você viu: só o dono pode lê-la.
```

```notes
2 = "A metade pública sai da privada por cálculo, então perder o arquivo .pub não perde nada."
5 = "O ssh se recusa a usar chave privada que outros podem ler. O capítulo 2 mostra a mensagem."
```

```panel
kind = "table"
title = "Qual metade vai para onde"
header = ["Arquivo", "Fica em", "Secreto?"]
rows = [
  ["id_ed25519", "só na sua máquina", "sim"],
  ["id_ed25519.pub", "todo servidor em que você pode entrar", "não"],
]
```

## keypair.sh

```bash
ssh-keygen -t ed25519 -N '' -q -f id_demo
stat -c '%a %n' id_demo id_demo.pub
ssh-keygen -lf id_demo.pub | awk '{print $1, $NF}'
ssh-keygen -y -f id_demo | cut -d' ' -f1,2 > derived
cut -d' ' -f1,2 id_demo.pub | cmp - derived && echo 'metade publica confere com a privada'
cut -d' ' -f1 id_demo.pub
wc -l < id_demo.pub
```

```output
600 id_demo
644 id_demo.pub
256 (ED25519)
metade publica confere com a privada
ssh-ed25519
1
```

```notes
2 = "O ssh-keygen escolheu 0600 para o arquivo privado sozinho."
4 = "O -y imprime a chave pública calculada a partir da privada."
```

```panel
kind = "text"
lines = [
  "A impressão digital é um hash da chave pública. Não a imprimimos aqui: ela muda a cada execução.",
]
```

## login.sh

```bash
# Transcrição: precisa de um servidor de verdade para entrar
ssh -i ~/.ssh/id_demo -o PasswordAuthentication=no deploy@staging.example.com 'whoami && hostname'
```

```output
deploy
staging
```

```notes
2 = "PasswordAuthentication=no faz o ssh oferecer só chaves, então um sucesso prova que a chave funciona."
```

```panel
kind = "text"
lines = [
  "O `ssh-copy-id` acrescenta a sua chave pública ao `~/.ssh/authorized_keys` do servidor. O capítulo 2 é sobre esse arquivo.",
]
```

# Quem pode entrar, e os modos que importam

- O servidor guarda as chaves públicas permitidas em ~/.ssh/authorized_keys, uma por linha.
- O sshd recusa o arquivo quando ele ou seus diretórios podem ser escritos por grupo ou outros.
- O ssh ignora chave privada que outros podem ler.
- O par seguro é 0700 para ~/.ssh e 0600 para os arquivos.

## idea.md

```md
# Uma fechadura que outros não arrombam
O servidor deixa você entrar se a sua chave é uma linha de `~/.ssh/authorized_keys`.
Esse arquivo decide quem entra, então **quem pode escrevê-lo pode acrescentar uma chave** e entrar.
- O **sshd** (o servidor) vem com `StrictModes` ligado: recusa o arquivo quando ele, o `~/.ssh` ou o seu diretório pessoal podem ser escritos por grupo ou outros, ou são de outra pessoa.
- O **ssh** (o cliente) ignora chave privada legível por grupo ou outros.
- Use `0700` no `~/.ssh` e `0600` no `authorized_keys` e nas chaves privadas.
O cliente só vê "Permission denied": o motivo está no log do servidor.
```

```notes
2 = "Uma linha posta por um invasor é uma porta dos fundos permanente."
4 = "O dono precisa ser o usuário, ou root."
```

## modes.sh

```bash
ssh-keygen -t ed25519 -N '' -q -f key
mkdir .ssh
cat key.pub >> .ssh/authorized_keys
check() {
  local m
  m=$(stat -c %a "$1")
  if (( 8#$m & 8#022 )); then
    echo "$m $1: sshd recusa"
  else
    echo "$m $1: sshd aceita"
  fi
}
chmod 700 .ssh
chmod 600 .ssh/authorized_keys
check .ssh
check .ssh/authorized_keys
chmod 664 .ssh/authorized_keys
check .ssh/authorized_keys
chmod 600 .ssh/authorized_keys
chmod 770 .ssh
check .ssh
chmod 644 key
ssh-keygen -y -f key 2>&1 | grep -E '^Permissions'
```

```output
700 .ssh: sshd aceita
600 .ssh/authorized_keys: sshd aceita
664 .ssh/authorized_keys: sshd recusa
770 .ssh: sshd recusa
Permissions 0644 for 'key' are too open.
```

```notes
4 = "Esta função só modela a regra de grupo ou outros poderem escrever. O sshd de verdade confere também o dono."
6 = "8#022 é o octal 022: os bits de escrita de grupo e outros."
```

## provision.sh

{{quiz:c2-trap-1}}

## sshd-refused.log

{{quiz:c2-incident-1}}

# A primeira conexão e o arquivo known_hosts

- Sua chave prova quem é você; a chave do host prova quem é o servidor.
- Na primeira vez, o ssh mostra uma impressão digital e guarda a resposta em ~/.ssh/known_hosts.
- Uma chave que mude depois barra a conexão: servidor refeito, ou alguém no meio do caminho.

## idea.md

```md
# O servidor também precisa se provar
Todo servidor tem uma **chave de host**. Sua primeira conexão a guarda no `known_hosts`, uma linha por servidor (o nome pode vir em hash, então o arquivo não lista os seus hosts).
- O aviso mostra a **impressão digital**: um hash da chave do host. Compare com a que o provedor, o console ou um colega informa por outro canal.
- As conexões seguintes precisam apresentar a mesma chave. Uma diferente barra a conexão: ou o servidor foi refeito ou **há um impostor no caminho** (um homem no meio).
- `StrictHostKeyChecking=yes` nunca acrescenta chaves sozinho e falha diante de uma desconhecida ou trocada. `no` aceita qualquer coisa e anula a checagem inteira.
- Depois de uma reconstrução legítima, `ssh-keygen -R nome` tira a linha antiga.
```

```notes
2 = "Nomes em hash vêm ligados em muitas distribuições."
```

```panel
kind = "list"
title = "Veja em"
items = [
  "docs/deploy.md, \"Creating STAGING_SSH_KNOWN_HOSTS\": o job de deploy leva a linha da chave do servidor.",
  "deploy/staging/fetch-quiz.sh: conecta com StrictHostKeyChecking=yes e um known_hosts fixo.",
]
```

## known-hosts.sh

```bash
ssh-keygen -t ed25519 -N '' -q -f hostkey
printf 'srv.example.com %s\n' "$(cut -d' ' -f1,2 hostkey.pub)" > known_hosts
echo "nome em texto no arquivo: $(grep -c srv.example.com known_hosts)"
ssh-keygen -F srv.example.com -f known_hosts >/dev/null && echo "srv: conhecido"
ssh-keygen -F other.example.com -f known_hosts >/dev/null || echo "outro: desconhecido (saida $?)"
ssh-keygen -H -f known_hosts >/dev/null 2>&1
echo "apos o hash, nome no arquivo: $(grep -c srv.example.com known_hosts)"
ssh-keygen -F srv.example.com -f known_hosts >/dev/null && echo "srv: ainda encontrado"
ssh-keygen -R srv.example.com -f known_hosts >/dev/null 2>&1
echo "linhas restantes: $(wc -l < known_hosts)"
```

```output
nome em texto no arquivo: 1
srv: conhecido
outro: desconhecido (saida 1)
apos o hash, nome no arquivo: 0
srv: ainda encontrado
linhas restantes: 0
```

```notes
2 = "Uma linha do known_hosts é o nome, depois o tipo da chave e a chave."
4 = "O -F procura um nome. Devolve falha quando não há entrada."
6 = "O -H põe os nomes em hash. As buscas continuam funcionando, porque o ssh aplica o hash ao nome que procura."
```

## first-connect.sh

```bash
# Transcrição: precisa de um servidor de verdade para conectar
ssh deploy@staging.example.com true
```

```output
The authenticity of host 'staging.example.com (203.0.113.10)' can't be established.
ED25519 key fingerprint is SHA256:q1LxO3v0nZ7h9mYk2d8tBfJc5aWuRzEoPpV4sXgHn6A.
This key is not known by any other names.
Are you sure you want to continue connecting (yes/no/[fingerprint])? yes
Warning: Permanently added 'staging.example.com' (ED25519) to the list of known hosts.
```

```notes
2 = "No servidor, ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub imprime a que você deve comparar."
```

## host-changed.log

{{quiz:c3-incident-1}}

# Um nome, vários saltos: config, cópias e túneis

- O ~/.ssh/config dá a um host um apelido curto, com usuário, porta e chave; vale a primeira que casar.
- ProxyJump chega a um host atrás de um bastião sem encaminhar o seu agente.
- scp e rsync copiam pelo mesmo login; -L abre uma porta local que leva a uma do servidor.

## idea.md

```md
# Diga uma vez, no config
`~/.ssh/config` é uma lista de blocos `Host`. Para cada opção, vale o **primeiro** valor encontrado, então ponha hosts específicos acima do `Host *`.
- `ProxyJump bastion` passa por um **bastião** (um host de entrada) até o destino. Suas chaves ficam na sua máquina.
- `ForwardAgent yes` deixa o host remoto usar o seu agente: **quem é root lá assina como você** enquanto você está conectado. Use só onde você confia no root.
- `IdentitiesOnly yes` oferece só o `IdentityFile` que você nomeou.
- `scp` e `rsync -e ssh` copiam arquivos pelo mesmo canal.
- `ssh -L 5433:127.0.0.1:5432 db` escuta na sua porta 5433 e manda para a porta 5432 **vista do servidor**.
```

```notes
4 = "O agente guarda as suas chaves destravadas; um socket encaminhado deixa o lado remoto pedir assinaturas."
7 = "O segundo endereço é resolvido no servidor, então 127.0.0.1 é o loopback do próprio servidor."
```

## config.sh

```bash
cat > config <<'CFG'
Host bastion
  HostName bastion.example.com
  User ops

Host db-*
  User deploy
  ProxyJump bastion
  IdentityFile ~/.ssh/id_deploy
  IdentitiesOnly yes

Host *
  User guest
CFG
for h in bastion db-1; do
  echo "== $h"
  ssh -F config -G "$h" 2>/dev/null | grep -E '^(hostname|user|proxyjump|identitiesonly|forwardagent) '
done
```

```output
== bastion
user ops
hostname bastion.example.com
identitiesonly no
forwardagent no
== db-1
user deploy
hostname db-1
identitiesonly yes
forwardagent no
proxyjump bastion
```

```notes
17 = "O -G imprime as opções que o ssh usaria, sem conectar. É como se depura um config."
```

```panel
kind = "text"
lines = [
  "O `db-1` casou primeiro com `db-*`, então o usuário é deploy, não guest. Sem linha HostName, o próprio apelido é o nome.",
]
```

## tunnel.sh

```bash
# Transcrição: precisa de um servidor de verdade e de um banco atrás dele
scp backup.sql.gz db-1:/srv/backups/
ssh -fN -L 5433:127.0.0.1:5432 db-1
ss -ltn 'sport = :5433'
```

```output
backup.sql.gz                                 100% 1024KB   9.8MB/s   00:00
State  Recv-Q Send-Q Local Address:Port  Peer Address:Port Process
LISTEN 0      128        127.0.0.1:5433       0.0.0.0:*
```

```notes
3 = "O -f vai para o segundo plano depois do login e o -N não roda comando remoto: só o túnel."
```

## too-many-keys.log

{{quiz:c4-incident-1}}

# Mais fundo: fechando a porta

- O checklist: só chaves, sem login de root, uma segunda sessão aberta enquanto você muda, e sshd -t antes do reload.
- O fail2ban é um programa que lê o log de autenticação e bloqueia um endereço depois de falhas repetidas. Diminui o ruído; não conserta uma configuração fraca.
- Menos gente podendo entrar é a melhor defesa: um usuário por pessoa, chaves removidas quando a pessoa sai.

## harden.md

```md
# Endureça, depois teste por outra porta
No `/etc/ssh/sshd_config` (ou num arquivo de `sshd_config.d/`):
- `PasswordAuthentication no`: só chaves.
- `PermitRootLogin no`: ninguém entra como root; usa o próprio usuário e o `sudo`.
- `AllowUsers` lista quem pode entrar.
Antes de recarregar:
- Mantenha a **sessão atual aberta** e teste um login novo em outro terminal.
- Rode `sshd -t`: ele confere a sintaxe e não imprime nada quando está tudo certo.
O **fail2ban** vigia o log e bloqueia um endereço depois de falhas demais. Reduz o ruído, mas não substitui desligar as senhas.
```

```notes
5 = "Quem precisa administrar usa o sudo, e o log diz quem fez o quê."
9 = "Um sshd_config quebrado pode impedir o sshd de subir depois do reload. A sessão aberta é o caminho de volta."
```

```panel
kind = "list"
title = "Checklist"
items = [
  "O login por chave funciona numa segunda sessão.",
  "PasswordAuthentication no e PermitRootLogin no.",
  "sshd -t passa, depois reload.",
  "Quem saiu perde a linha no authorized_keys.",
]
```

## auth-flood.log

{{quiz:c5-incident-1}}
