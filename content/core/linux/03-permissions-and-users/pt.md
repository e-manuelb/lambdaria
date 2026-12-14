+++
title = "Usuários, grupos e permissões"
npc = "Seu Joaquim Trinco"
hello = [
  "Toda porta deste cais tem um trinco, e o trinco só pergunta uma coisa: quem é você?",
  "Chave se entrega pela necessidade, nunca pela simpatia. Chave mestra um dia abre a porta errada.",
]
after = "Abra só o que precisa ser aberto, para quem precisa abrir. O resto fica trancado."

[techniques.least-privilege-modes]
name = "Privilégio mínimo, nunca 777"
desc = "Negou o acesso: leia o modo, o dono e o usuário, e dê ao único grupo que precisa só os bits de que ele precisa; abrir o arquivo para todo mundo não é correção."

[techniques.service-user-no-shell]
name = "Usuário de serviço sem shell e sem sudo"
desc = "Cada serviço roda com a própria conta, com o shell nologin, dono só da sua pasta de dados; para o único comando privilegiado de que precisa, uma regra de sudo exata."

[techniques.traverse-the-whole-path]
name = "Confira todas as pastas do caminho"
desc = "Um arquivo só é alcançável se toda pasta acima dele tem x para o usuário; quando um arquivo 644 é negado, olhe as pastas antes do arquivo."
+++

# Quem está rodando isto?

- Todo processo roda como um usuário e um grupo, que são números; os nomes são uma consulta nos arquivos do sistema.
- `id` mostra quem você é. O root é o UID 0 e pula as checagens de permissão.
- Um usuário de serviço como o www-data tem pouco poder e um shell que recusa login.
- Grupo extra só vale para processos iniciados depois da mudança.

## ideia.md

```md
# Usuários e grupos são números
- Todo processo tem um **UID** (User Identifier, Identificador de Usuário), um **GID** (Group Identifier, Identificador de Grupo) e uma lista de grupos extras. O kernel checa os números; os nomes vêm de `/etc/passwd` e `/etc/group`.
- `id` mostra quem você é; `id -u` mostra só o UID.
- O **root** é o UID 0: o kernel pula as checagens de permissão para ele.
- Um **usuário de serviço**, como o `www-data`, roda um programa com pouco poder. O shell de login dele é o `nologin`, então ninguém abre sessão como ele.
- O processo guarda os grupos com que nasceu. Grupo novo vale a partir do próximo login.
```

```notes
2 = "Nomes são para gente. Se um usuário é apagado e os arquivos ficam, o ls mostra só o número."
4 = "Root é um número, não uma pessoa. Quem roda como UID 0 passa por toda checagem."
```

## ids.sh

```bash
echo "usuario: $(id -un)"
echo "grupo: $(id -gn)"
echo "uid: $(id -u)"
[ "$(id -u)" -ne 0 ] && echo "nao e root"
getent passwd root | cut -d: -f1,3,7
getent passwd www-data | cut -d: -f1,3,7
getent group "$(id -gn)" | cut -d: -f1
```

```output
usuario: dev
grupo: dev
uid: 1000
nao e root
root:0:/bin/bash
www-data:33:/usr/sbin/nologin
dev
```

```notes
5 = "Os campos são nome, UID e shell de login: o getent lê o mesmo banco do /etc/passwd."
6 = "UID 33, e um shell que responde 'This account is currently not available'."
```

```panel
kind = "text"
lines = [
  "Uma linha do `/etc/passwd` tem sete campos: nome, marca de senha, UID, GID, comentário, home e shell.",
  "As senhas não ficam nesse arquivo: ficam com hash em `/etc/shadow`, que só o root lê.",
]
```

## other-users.sh

```bash
# Transcrição: precisa de um segundo usuário e do sudo, que o sandbox não tem
id deploy
sudo -u www-data id
sudo -u www-data -s
```

```output
uid=1001(deploy) gid=1001(deploy) groups=1001(deploy),1002(docker)
uid=33(www-data) gid=33(www-data) groups=33(www-data)
This account is currently not available.
```

```notes
2 = "O grupo primário é o gid; o groups o repete e depois lista os extras."
4 = "O -s abre o shell da conta. O nologin imprime esta mensagem e sai."
```

# Ler, escrever, executar: para quem

- Cada arquivo tem três conjuntos de bits: dono, grupo e outros. O kernel aplica o primeiro conjunto que combina com você, e só esse.
- Octal: r vale 4, w vale 2, x vale 1, um dígito por conjunto; 640 é rw-, r--, ---.
- Num arquivo, w muda o conteúdo. Numa pasta, w cria, renomeia e remove nomes lá dentro, e x deixa você entrar.

## ideia.md

```md
# Ler, escrever, executar: para quem
- Cada arquivo tem três conjuntos de bits: **dono**, **grupo** e **outros**. O kernel escolhe um conjunto, o primeiro que combina com você (dono, depois grupo, depois outros), e aplica só esse.
- **Octal**: r = 4, w = 2, x = 1, um dígito por conjunto. `640` é `rw-` `r--` `---`.
- Num **arquivo**: `r` lê o conteúdo, `w` muda, `x` executa.
- Numa **pasta**: `r` lista os nomes, `w` cria, renomeia e remove nomes lá dentro, `x` entra nela e alcança o que está dentro pelo nome.
- `chmod 640 f` define todos os conjuntos; `chmod g+w f` muda só um.
```

```notes
2 = "Dono sem bits e outros com r: o dono continua negado. O kernel não soma os conjuntos."
5 = "Remover um arquivo edita a pasta, não o arquivo. Por isso o w da pasta decide."
```

## modes.sh

```bash
echo "ola" > relatorio.txt
stat -c '%A %a' relatorio.txt
chmod 640 relatorio.txt
stat -c '%A %a' relatorio.txt
chmod g+w,o+r relatorio.txt
stat -c '%A %a' relatorio.txt
chmod 000 relatorio.txt
cat relatorio.txt 2>&1
chmod u+r relatorio.txt
cat relatorio.txt
mkdir caixa
echo "dentro" > caixa/nota.txt
chmod 400 caixa
ls caixa
chmod 100 caixa
cat caixa/nota.txt
ls caixa 2>&1
chmod 700 caixa
```

```output
-rw-r--r-- 644
-rw-r----- 640
-rw-rw-r-- 664
cat: relatorio.txt: Permission denied
ola
nota.txt
dentro
ls: cannot open directory 'caixa': Permission denied
```

```notes
5 = "g+w,o+r edita dois conjuntos e mantém o outro: 640 vira 664."
14 = "Só com r, você lista os nomes."
17 = "Só com x, você abre um nome conhecido, mas não lista a pasta."
```

## incidente-upload.log

{{quiz:c2-incident-1}}

# umask, chown e por que não 777

- Arquivo novo parte de 666 e pasta nova de 777; o umask tira bits desse ponto: 022 dá 644 e 755, 077 dá 600 e 700.
- O umask pertence ao processo e aos filhos: defina no topo de um script que cria arquivos privados.
- O chmod 777 deixa qualquer usuário reescrever o arquivo. Descubra quem precisa de acesso e dê a esse grupo o que ele precisa.

## ideia.md

```md
# umask, chown e por que não 777
- Arquivo novo parte de `666`, pasta nova de `777`. O **umask** tira bits desse ponto: `022` dá `644` e `755`; `077` dá `600` e `700`.
- Os filhos herdam o umask: ponha no topo do script que cria arquivos privados, ou numa subshell.
- `chown usuario:grupo caminho` troca o dono; só o root dá um arquivo para outro dono. O `chgrp` aceita qualquer grupo a que você pertença.
- `chmod 777` deixa qualquer usuário mudar o arquivo. Negou o acesso: leia o modo, o dono e o `id`, e dê `rw` ao único grupo que precisa.
```

```notes
2 = "O 666 não tem x, então nenhum umask o acrescenta a um arquivo novo."
```

```panel
kind = "text"
title = "Veja em"
lines = [
  "`deploy/staging/install.sh` cria os arquivos privados numa subshell com `umask 077`; `docs/deploy.md` lista o modo de cada um.",
]
```

## umask.sh

```bash
for m in 022 077 002; do
  umask "$m"
  rm -rf d f
  touch f
  mkdir d
  echo "umask $m: arquivo $(stat -c %a f), pasta $(stat -c %a d)"
done
umask 022
touch comum
chmod 777 comum
stat -c '%A %a' comum
chgrp "$(id -gn)" comum && echo "grupo trocado"
```

```output
umask 022: arquivo 644, pasta 755
umask 077: arquivo 600, pasta 700
umask 002: arquivo 664, pasta 775
-rwxrwxrwx 777
grupo trocado
```

```notes
12 = "O chgrp funciona porque você pertence ao grupo; chown para outro usuário exige root."
```

## chown.sh

```bash
# Transcrição: precisa do sudo e do usuário deploy, que o sandbox não tem
stat -c '%U:%G %a %n' /srv/app
sudo chown -R deploy:www-data /srv/app
sudo chmod -R u=rwX,g=rX,o= /srv/app
stat -c '%U:%G %a %n' /srv/app /srv/app/index.html
```

```output
root:root 755 /srv/app
deploy:www-data 750 /srv/app
deploy:www-data 640 /srv/app/index.html
```

```notes
4 = "O X maiúsculo põe x só em pastas: 750 na pasta, 640 no arquivo."
```

## armadilha-777.sh

{{quiz:c3-trap-1}}

## incidente-umask.log

{{quiz:c3-incident-1}}

# Poder emprestado, em dose pequena

- O bit setuid (um s onde estava o x do dono) faz o programa rodar com o UID do dono. O Linux o ignora em scripts.
- O sudo roda um comando como outro usuário se o sudoers deixar: escreva o comando exato, não ALL.
- O serviço roda como usuário próprio, sem shell e sem sudo.

## ideia.md

```md
# Poder emprestado, em dose pequena
- O bit **setuid** (um `s` onde estava o `x` do dono) faz o programa rodar com o UID do dono, e não o de quem chamou. O `passwd` usa para mudar o `/etc/shadow`, que só o root grava.
- É superfície de ataque por definição, e o Linux ignora o bit em scripts.
- O `sudo` roda um comando como outro usuário depois de checar as regras do **sudoers**. Escreva o comando exato: `deploy ALL=(root) NOPASSWD: /usr/bin/systemctl restart lambdaria`.
- **Privilégio mínimo**: o serviço roda como usuário próprio, com o shell `nologin` e sem `sudo`, dono só da pasta de dados. `useradd --system --shell /usr/sbin/nologin` cria um.
```

```notes
4 = "O NOPASSWD dispensa só a senha; a regra continua limitando o comando."
```

## setuid.sh

```bash
stat -c '%A %n' /usr/bin/passwd
cat /etc/shadow 2>&1
printf '#!/bin/sh\necho oi\n' > ferramenta.sh
chmod 755 ferramenta.sh
stat -c '%A %a' ferramenta.sh
chmod u+s ferramenta.sh
stat -c '%A %a' ferramenta.sh
chmod u-s ferramenta.sh
stat -c '%A %a' ferramenta.sh
```

```output
-rwsr-xr-x /usr/bin/passwd
cat: /etc/shadow: Permission denied
-rwxr-xr-x 755
-rwsr-xr-x 4755
-rwxr-xr-x 755
```

```notes
7 = "O 4 de 4755 é o dígito do setuid. O Linux ignora o bit num script."
```

## sudo.sh

```bash
# Transcrição: precisa do sudo e de um host configurado, que o sandbox não tem
sudo visudo -cf /etc/sudoers.d/deploy
sudo -l -U deploy | tail -n 1
```

```output
/etc/sudoers.d/deploy: parsed OK
    (root) NOPASSWD: /usr/bin/systemctl restart lambdaria
```

```notes
2 = "Um sudoers quebrado pode trancar todo mundo fora do sudo: confira a sintaxe."
```

## armadilha-servico.sh

{{quiz:c4-trap-1}}

## incidente-sudo.log

{{quiz:c4-incident-1}}

# O caminho inteiro conta, e as ACLs

- Para abrir /srv/app/index.html você precisa de x em /, /srv e /srv/app, e depois de r no arquivo. Uma pasta fechada bloqueia tudo o que está abaixo.
- Os bits da pasta e os do arquivo são separados: um arquivo 644 dentro de pasta sem x fica fora do alcance.
- Dono, grupo e outros não dizem "e mais uma pessoa". Uma ACL acrescenta entradas nomeadas, definidas com setfacl e lidas com getfacl.
- Um + depois do modo no ls -l indica que há ACL. Olhe a ACL antes de depurar os bits comuns.

## ideia.md

```md
# O caminho inteiro conta, e as ACLs
- Para abrir `/srv/app/index.html` você precisa de `x` em `/`, `/srv` e `/srv/app`, e depois de `r` no arquivo. Uma pasta fechada bloqueia tudo o que está abaixo, diga o que disser o modo do próprio arquivo.
- Quando um arquivo `644` é negado, confira as pastas acima dele antes do arquivo.
- Dono, grupo e outros não dizem "e mais uma pessoa". Uma **ACL** (Access Control List, Lista de Controle de Acesso) acrescenta entradas nomeadas: `setfacl -m u:alice:rw arquivo`, lida com `getfacl`.
- Um `+` depois do modo no `ls -l` indica que há ACL. Nessa listagem, o espaço do grupo mostra a **máscara** da ACL, o teto de toda entrada nomeada.
```

```notes
2 = "O arquivo fica em 644 o tempo todo: só o caminho mudou."
4 = "As ACLs ficam nos atributos estendidos do sistema de arquivos. Copiar com cp ou tar pode perdê-las se você não pedir para manter."
```

## traverse.sh

```bash
mkdir -p srv/app
echo "pagina" > srv/app/indice.txt
stat -c '%a %n' srv/app/indice.txt
chmod 600 srv/app
cat srv/app/indice.txt 2>&1
stat -c '%a %n' srv/app/indice.txt 2>&1
chmod u+x srv/app
cat srv/app/indice.txt
chmod 500 srv/app
touch srv/app/outro.txt 2>&1
rm srv/app/indice.txt 2>&1
chmod 700 srv/app
```

```output
644 srv/app/indice.txt
cat: srv/app/indice.txt: Permission denied
stat: cannot statx 'srv/app/indice.txt': Permission denied
pagina
touch: cannot touch 'srv/app/outro.txt': Permission denied
rm: cannot remove 'srv/app/indice.txt': Permission denied
```

```notes
5 = "Pasta 600 não tem x: o arquivo é 644 e continua inalcançável."
9 = "Pasta 500 tem x mas não tem w: nenhum nome pode ser criado ou removido nela, nem pelo dono."
```

## acl.sh

```bash
# Transcrição: precisa do pacote acl e de um segundo usuário, que o sandbox não tem
setfacl -m u:alice:rw /srv/app/notes.txt
getfacl -c /srv/app/notes.txt
ls -l /srv/app/notes.txt | cut -d' ' -f1
```

```output
user::rw-
user:alice:rw-
group::r--
mask::rw-
other::r--
-rw-rw-r--+
```

```notes
3 = "Definir uma entrada nomeada subiu a máscara para rw-, e o ls mostra a máscara no espaço do grupo."
4 = "O + no fim é o único sinal no ls de que existe ACL."
```

## incidente-403.log

{{quiz:c5-incident-1}}
