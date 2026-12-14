+++
title = "systemd, serviços e logs"
npc = "Mestre Farol"
hello = [
  "Farol que ninguém vigia apaga, e ninguém sabe quando.",
  "Aqui quem vigia é o PID 1. Pergunte a ele o que houve antes de mexer em qualquer coisa.",
]
after = "Primeiro o status, depois o journal, depois o conserto. Nunca ao contrário."

[techniques.status-then-journal]
name = "Status e journal antes de reiniciar"
desc = "systemctl status e journalctl -u mostram por que falhou; reiniciar primeiro pode apagar a primeira pista."

[techniques.restart-with-limit]
name = "Restart= com limite"
desc = "Restart=on-failure com RestartSec e o limite de partidas impede que um serviço quebrado fique em loop para sempre."

[techniques.env-file-for-config]
name = "Config em EnvironmentFile"
desc = "Segredo vai num arquivo 0600 do root indicado por EnvironmentFile=, não na unit que qualquer um lê."
+++

# Quem inicia os serviços

- Num host, o PID 1 é o systemd: inicia os serviços em ordem, reinicia o que morre e adota órfãos. Dentro de um contêiner o PID 1 é a sua app, outra história (delivery/05).
- Unit é tudo que o systemd gerencia; o sufixo diz o tipo: .service, .timer, .socket, .target.
- start age agora, enable age no boot, enable --now faz os dois.
- status é o primeiro comando de qualquer incidente: Loaded, Active, Main PID e as últimas linhas de log.

## ideia.md

```md
# systemd, o PID 1 do host
O kernel termina o boot e inicia um só programa: o **PID 1**. No Ubuntu é o **systemd**. Ele inicia todo o resto em ordem, reinicia o que morre e adota órfãos.
Uma **unit** é tudo que ele gerencia; o sufixo diz o quê: `.service` (um daemon), `.timer`, `.socket`, `.target` (um grupo de units).
- `systemctl start`, `stop`, `restart`: agem agora.
- `systemctl enable` liga a unit ao boot. Não inicia; `enable --now` faz os dois.
- `systemctl is-active` e `is-enabled` imprimem uma palavra e definem o status de saída, então scripts podem decidir por eles.
- `systemctl status`: `Loaded` diz qual arquivo e se está habilitada; `Active` o estado e desde quando; `Main PID` o processo vigiado.
Todo processo de um serviço mora num cgroup só, então o `stop` alcança os filhos também.
```

```notes
5 = "Habilitada e ativa são fatos separados: uma unit pode rodar e estar desabilitada, ou estar habilitada e parada."
8 = "Os mesmos cgroups de um contêiner, usados aqui só para saber de quem é cada processo."
```

```panel
kind = "table"
title = "start × enable"
header = ["Comando", "Roda agora", "Roda depois do reboot"]
rows = [
  ["`start`", "sim", "sem mudança"],
  ["`enable`", "sem mudança", "sim"],
  ["`enable --now`", "sim", "sim"],
  ["`disable`", "sem mudança", "não"],
]
```

## status.sh

```bash
# Transcrição: precisa do systemd como PID 1 num host de verdade
ps -p 1 -o comm=
systemctl is-active cron
systemctl status cron --no-pager
```

```output
systemd
active
● cron.service - Regular background program processing daemon
     Loaded: loaded (/usr/lib/systemd/system/cron.service; enabled; preset: enabled)
     Active: active (running) since Mon 2026-12-07 09:14:02 UTC; 6 days ago
       Docs: man:cron(8)
   Main PID: 712 (cron)
      Tasks: 1 (limit: 4547)
     Memory: 612.0K (peak: 1.3M)
        CPU: 183ms
     CGroup: /system.slice/cron.service
             └─712 /usr/sbin/cron -f -P

Dec 07 09:14:02 server systemd[1]: Started cron.service - Regular background program processing daemon.
Dec 07 09:14:02 server cron[712]: (CRON) INFO (pidfile fd = 3)
```

```notes
3 = "Imprime active e sai com 0; qualquer outro estado sai com status diferente de zero."
4 = "Leia Loaded (habilitada?) e Active (rodando?) como dois fatos separados."
```

# Uma unit mínima

- Uma unit de serviço é um arquivo ini com três seções: [Unit], [Service], [Install].
- ExecStart= é o comando, e o systemd o executa direto: sem shell, então sem pipe, redirecionamento nem glob.
- A config vem de Environment= ou de EnvironmentFile=, um KEY=valor por linha.
- A unit é legível por todos: segredo vai num env file só do root, e depois de editar uma unit eu rodo daemon-reload.

## ideia.md

```md
# Três seções e um arquivo de ajustes
Uma unit mora em `/etc/systemd/system/`.
- `[Unit]`: descrição e ordem (`After=`).
- `[Service]`: `ExecStart=` é o comando; `User=` a conta; `WorkingDirectory=`.
- `[Install]`: `WantedBy=multi-user.target` é o link que o `enable` cria.
**Sem shell.** `ExecStart=` é dividido em palavras e executado. `>`, `|` e `*` viram argumentos comuns.
**Ajustes.** `Environment=KEY=valor` fica na unit. `EnvironmentFile=/etc/appserver/app.env` lê um arquivo com `KEY=valor` por linha: sem código de shell e sem expansão (`$HOME` fica literal). Com `-` antes do caminho, arquivo ausente não é erro.
Qualquer um lê uma unit (`systemctl show` imprime o `Environment=`). Segredo vai no env file, dono root, modo `0600`: o systemd lê como root e depois troca para o `User=`.
O systemd lê a unit uma vez. Depois de editá-la, `systemctl daemon-reload`.
```

```notes
6 = "Um serviço não tem terminal nem shell de login: é exatamente a linha de comando que você escreveu."
7 = "O env file é lido pelo systemd, não pelo bash."
```

## appserver.service

```ini
[Unit]
Description=Appserver demo API
After=network-online.target
Wants=network-online.target

[Service]
User=appsvc
WorkingDirectory=/srv/appserver
EnvironmentFile=/etc/appserver/app.env
ExecStart=/srv/appserver/bin/appserver --port 8080
Restart=on-failure
RestartSec=2

[Install]
WantedBy=multi-user.target
```

```notes
7 = "Uma conta dedicada, sem shell de login, como em permissions-and-users."
9 = "O segredo vem daqui, não de linhas Environment=."
```

## instalar.sh

```bash
# Transcrição: precisa do systemd e de root
sudo systemctl daemon-reload
sudo systemctl enable --now appserver
systemctl is-active appserver
```

```output
Created symlink /etc/systemd/system/multi-user.target.wants/appserver.service → /etc/systemd/system/appserver.service.
active
```

```notes
3 = "O enable só gravou o symlink; o --now também iniciou."
```

## appserver.service

{{quiz:c2-trap-1}}

# Quando o serviço não para de pé

- Restart= diz quando o systemd inicia de novo: no (padrão), on-failure, always. RestartSec= é a espera.
- Sem limite, um serviço quebrado repete para sempre; o limite de partidas (StartLimitBurst= em StartLimitIntervalSec=) o encerra como failed.
- O status mostra o código de saída. 203/EXEC quer dizer que o systemd nem conseguiu rodar o binário.
- Ordem: status, depois o journal, depois o conserto, depois o restart.

## ideia.md

```md
# Um loop com freio
`Restart=on-failure` reinicia depois de saída diferente de zero, de um sinal ou de um timeout. `Restart=always` reinicia até depois de saída 0. `RestartSec=` é a pausa.
Um serviço quebrado repetiria para sempre. O freio é o **limite de partidas**: `StartLimitBurst=` partidas dentro de `StartLimitIntervalSec=` (padrão 5 em 10 s). Passou disso, a unit fica `failed` com `start-limit-hit` e parada até o `systemctl reset-failed`. `StartLimitIntervalSec=0` desliga o freio.
No `status`: `activating (auto-restart)` é a pausa entre tentativas; `status=1/FAILURE` é o código de saída; `status=9/KILL` quer dizer que um sinal a encerrou.
Números acima de 200 são erros do próprio systemd: `203/EXEC` não conseguiu rodar o `ExecStart=`, `200/CHDIR` o `WorkingDirectory=`, `217/USER` o `User=`.
**Ordem:** `status`, depois `journalctl -u`, depois o conserto, depois o restart. Reiniciar primeiro enterra a primeira falha.
```

```notes
3 = "Sem o freio, o loop nunca termina."
```

```panel
kind = "table"
title = "Status que vale conhecer"
header = ["Status", "Quem falhou", "Olhe"]
rows = [
  ["`1/FAILURE`", "o programa", "as linhas de log dele"],
  ["`9/KILL`", "um sinal o matou", "quem mandou (OOM killer?)"],
  ["`203/EXEC`", "o systemd", "caminho e modo do ExecStart="],
  ["`217/USER`", "o systemd", "o User= existe?"],
]
```

## reinicio.sh

```bash
# Transcrição: precisa do systemd; esta é uma unit em crash loop
systemctl status appserver --no-pager
```

```output
● appserver.service - Appserver demo API
     Loaded: loaded (/etc/systemd/system/appserver.service; enabled; preset: enabled)
     Active: activating (auto-restart) (Result: exit-code) since Sun 2026-12-13 23:41:07 UTC; 1s ago
    Process: 18342 ExecStart=/srv/appserver/bin/appserver --port 8080 (code=exited, status=1/FAILURE)
   Main PID: 18342 (code=exited, status=1/FAILURE)
        CPU: 41ms

Dec 13 23:41:07 server appserver[18342]: erro: nao foi possivel abrir /var/lib/appserver/data.db: permissao negada
Dec 13 23:41:07 server systemd[1]: appserver.service: Main process exited, code=exited, status=1/FAILURE
Dec 13 23:41:07 server systemd[1]: appserver.service: Failed with result 'exit-code'.
```

## incidente-status.log

{{quiz:c3-incident-1}}

# Para onde vai a saída

- Um serviço escreve em stdout e stderr; o systemd manda os dois para o journal, um registro por linha.
- journalctl -u unit escolhe a unit; -f acompanha, -n conta linhas, --since limita o tempo, -p filtra por nível.
- Uma linha comum de stdout é nível info; só um prefixo como <3> a torna err.
- Um programa que escreve o próprio arquivo precisa de logrotate, ou enche o disco.

## ideia.md

```md
# O journal, não um arquivo de log
Um serviço imprime em stdout e stderr; o systemd lê os dois e guarda um registro por linha, etiquetado com a unit. Sem arquivo para abrir, girar ou encher.
- `journalctl -u appserver`: aquela unit. `-f` acompanha, `-n 20` as vinte últimas, `--since "10 min ago"` uma janela.
- **Níveis**, do pior: `emerg`, `alert`, `crit`, `err`, `warning`, `notice`, `info`, `debug`. `-p err` mostra `err` e piores.
- Uma linha em stdout ou stderr é `info`, a menos que comece com `<3>`: aí é `err`.
- O journal tem teto: `journalctl --disk-usage`, `--vacuum-size=200M`.
Um programa que insiste no próprio arquivo precisa de **logrotate**: ele renomeia `app.log` para `app.log.1`, comprime, apaga o mais velho e faz o programa reabrir o arquivo (ou copia e trunca). Sem isso o disco enche.
```

```notes
4 = "-p err filtra pelo nível. Não procura a palavra erro no texto."
```

## niveis.sh

```bash
printf '%s\n' 'info  inicio' 'aviso consulta lenta' 'erro  banco expirou' \
  'info  pedido' 'erro  banco expirou' > app.log
grep '^erro' app.log | cut -c7- | sort | uniq -c
```

```output
      2 banco expirou
```

## journal.sh

```bash
# Transcrição: precisa do systemd-journald
journalctl -u appserver -n 2 --no-pager
journalctl --disk-usage
```

```output
Dec 13 23:41:09 server systemd[1]: Started appserver.service - Appserver demo API.
Dec 13 23:41:09 server appserver[18401]: ouvindo em :8080
Archived and active journals take up 96.0M in the file system.
```

## appserver.service

{{quiz:c4-trap-1}}

## incidente-disco.log

{{quiz:c4-incident-1}}

# Indo além: timers no lugar do cron

- Uma unit .timer inicia uma unit .service: o mesmo nome por padrão.
- O trabalho é um serviço Type=oneshot: roda e sai, sem Restart=.
- OnCalendar= define uma hora do dia; Persistent=true roda no próximo boot uma execução perdida.
- Habilite o timer, não o serviço; os logs do trabalho estão em journalctl -u do serviço.

## ideia.md

```md
# Um relógio que inicia uma unit
`backup.timer` inicia `backup.service`. O serviço é `Type=oneshot`: roda e sai, e `Restart=` não cabe aí.
- `OnCalendar=*-*-* 03:00:00` é uma hora de relógio; `daily` também vale.
- `Persistent=true` lembra uma execução perdida (máquina desligada às 03:00) e a roda no próximo boot.
- `OnBootSec=` e `OnUnitActiveSec=` contam do boot ou da última execução.
Você habilita o **timer**: `systemctl enable --now backup.timer`. `systemctl list-timers` mostra `NEXT` e `LAST`. A saída de cada execução vai para `journalctl -u backup.service`, como em qualquer serviço. O `deploy/staging/backup.sh` do próprio Lambdaria usa um simples loop com sleep.
```

```notes
6 = "O timer é a unit com seção [Install]; o serviço que ele inicia normalmente não tem."
```

## backup.timer

```ini
[Unit]
Description=Nightly backup

[Timer]
OnCalendar=*-*-* 03:00:00
Persistent=true
RandomizedDelaySec=300

[Install]
WantedBy=timers.target
```

```notes
7 = "Espalha as partidas em cinco minutos, para muitos hosts não baterem num servidor só."
```

## timers.sh

```bash
# Transcrição: precisa do systemd
systemctl list-timers backup.timer --no-pager
```

```output
NEXT                        LEFT          LAST                        PASSED  UNIT         ACTIVATES
Mon 2026-12-14 03:02:41 UTC 3h 12min left Sun 2026-12-13 03:03:17 UTC 20h ago backup.timer backup.service

1 timers listed.
Pass --all to see loaded but inactive timers, too.
```

## incidente-timer.log

{{quiz:c5-incident-1}}
