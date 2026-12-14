+++
title = "systemd, services and logs"
npc = "Master Farol"
hello = [
  "A lighthouse nobody watches goes dark and nobody knows when.",
  "Here the watcher is PID 1. Ask it what happened before you touch anything.",
]
after = "Status first, then the journal, then the fix. Never the other way round."

[techniques.status-then-journal]
name = "Status and journal before restart"
desc = "systemctl status and journalctl -u show why it failed; a restart first can wipe out the first clue."

[techniques.restart-with-limit]
name = "Restart= with a limit"
desc = "Restart=on-failure with RestartSec and the start limit stops a broken service from looping forever."

[techniques.env-file-for-config]
name = "Config in an EnvironmentFile"
desc = "Secrets go in a root-owned 0600 file named by EnvironmentFile=, not in the unit anyone can read."
+++

# Who starts the services

- On a host, PID 1 is systemd: it starts services in order, restarts what dies and adopts orphans. Inside a container PID 1 is your app, which is another story (delivery/05).
- A unit is anything systemd manages; the suffix gives the kind: .service, .timer, .socket, .target.
- start acts now, enable acts at boot, enable --now does both.
- status is the first command of any incident: Loaded, Active, Main PID and the last log lines.

## ideia.md

```md
# systemd, the host's PID 1
The kernel finishes booting and starts one program: **PID 1**. On Ubuntu it is **systemd**. It starts everything else in order, restarts what dies and adopts orphans.
A **unit** is anything it manages; the suffix says what: `.service` (a daemon), `.timer`, `.socket`, `.target` (a group of units).
- `systemctl start`, `stop`, `restart`: act now.
- `systemctl enable` links the unit into boot. It does not start it; `enable --now` does both.
- `systemctl is-active` and `is-enabled` print one word and set the exit status, so scripts can branch on them.
- `systemctl status`: `Loaded` says which file and whether it is enabled; `Active` the state and since when; `Main PID` the process it watches.
Every process of a service lives in one cgroup, so `stop` reaches the children too.
```

```notes
5 = "Enabled and active are separate facts: a unit can be running and disabled, or enabled and stopped."
8 = "Same cgroups as a container, used here only to keep track of whose process is whose."
```

```panel
kind = "table"
title = "start × enable"
header = ["Command", "Runs now", "Runs after a reboot"]
rows = [
  ["`start`", "yes", "no change"],
  ["`enable`", "no change", "yes"],
  ["`enable --now`", "yes", "yes"],
  ["`disable`", "no change", "no"],
]
```

## status.sh

```bash
# Transcript: needs systemd as PID 1 on a real host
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
3 = "Prints active and exits 0; any other state exits non-zero."
4 = "Read Loaded (enabled?) and Active (running?) as two separate facts."
```

# A minimal unit file

- A service unit is an ini file with three sections: [Unit], [Service], [Install].
- ExecStart= is the command, and systemd runs it directly: no shell, so no pipes, redirects or globs.
- Config comes from Environment= or from EnvironmentFile=, one KEY=value per line.
- The unit is readable by everyone: a secret goes in a root-only env file, and after editing a unit I run daemon-reload.

## ideia.md

```md
# Three sections and a file of settings
A unit lives in `/etc/systemd/system/`.
- `[Unit]`: description and order (`After=`).
- `[Service]`: `ExecStart=` is the command; `User=` the account; `WorkingDirectory=`.
- `[Install]`: `WantedBy=multi-user.target` is the link `enable` creates.
**No shell.** `ExecStart=` is split into words and executed. `>`, `|` and `*` are plain arguments.
**Settings.** `Environment=KEY=value` is in the unit. `EnvironmentFile=/etc/appserver/app.env` reads a file with `KEY=value` per line: no shell code and no expansion (`$HOME` stays literal). With `-` before the path, a missing file is not an error.
Anyone can read a unit (`systemctl show` prints its `Environment=`). Keep secrets in the env file, owner root, mode `0600`: systemd reads it as root, then switches to `User=`.
Systemd reads a unit once. After editing it, `systemctl daemon-reload`.
```

```notes
6 = "A service gets no terminal and no login shell: it is exactly the command line you wrote."
7 = "The env file is parsed by systemd, not by bash."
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
7 = "A dedicated account with no login shell, as in permissions-and-users."
9 = "Secrets come from here, not from Environment= lines."
```

## instalar.sh

```bash
# Transcript: needs systemd and root
sudo systemctl daemon-reload
sudo systemctl enable --now appserver
systemctl is-active appserver
```

```output
Created symlink /etc/systemd/system/multi-user.target.wants/appserver.service → /etc/systemd/system/appserver.service.
active
```

```notes
3 = "enable only wrote the symlink; --now also started it."
```

## appserver.service

{{quiz:c2-trap-1}}

# When the service will not stay up

- Restart= says when systemd starts it again: no (default), on-failure, always. RestartSec= is the wait.
- With no limit a broken service loops forever; the start limit (StartLimitBurst= in StartLimitIntervalSec=) ends it as failed.
- Status shows the exit code. 203/EXEC means systemd could not even run the binary.
- Order: status, then the journal, then the fix, then the restart.

## ideia.md

```md
# A loop with a brake
`Restart=on-failure` restarts after a non-zero exit, a signal or a timeout. `Restart=always` restarts even after exit 0. `RestartSec=` is the pause.
A broken service would loop forever. The brake is the **start limit**: `StartLimitBurst=` starts within `StartLimitIntervalSec=` (default 5 in 10 s). Beyond it the unit is `failed` with `start-limit-hit` and stays down until `systemctl reset-failed`. `StartLimitIntervalSec=0` turns the brake off.
In `status`: `activating (auto-restart)` is the pause between tries; `status=1/FAILURE` is the exit code; `status=9/KILL` means a signal ended it.
Numbers above 200 are systemd's own errors: `203/EXEC` could not run `ExecStart=`, `200/CHDIR` the `WorkingDirectory=`, `217/USER` the `User=`.
**Order:** `status`, then `journalctl -u`, then fix, then restart. A restart first buries the first failure.
```

```notes
3 = "With the brake off the loop never ends."
```

```panel
kind = "table"
title = "Statuses worth knowing"
header = ["Status", "Who failed", "Look at"]
rows = [
  ["`1/FAILURE`", "the program", "its own log lines"],
  ["`9/KILL`", "a signal killed it", "who sent it (OOM killer?)"],
  ["`203/EXEC`", "systemd", "path and mode of ExecStart="],
  ["`217/USER`", "systemd", "does the User= exist?"],
]
```

## reinicio.sh

```bash
# Transcript: needs systemd; this is a unit in a crash loop
systemctl status appserver --no-pager
```

```output
● appserver.service - Appserver demo API
     Loaded: loaded (/etc/systemd/system/appserver.service; enabled; preset: enabled)
     Active: activating (auto-restart) (Result: exit-code) since Sun 2026-12-13 23:41:07 UTC; 1s ago
    Process: 18342 ExecStart=/srv/appserver/bin/appserver --port 8080 (code=exited, status=1/FAILURE)
   Main PID: 18342 (code=exited, status=1/FAILURE)
        CPU: 41ms

Dec 13 23:41:07 server appserver[18342]: error: cannot open /var/lib/appserver/data.db: permission denied
Dec 13 23:41:07 server systemd[1]: appserver.service: Main process exited, code=exited, status=1/FAILURE
Dec 13 23:41:07 server systemd[1]: appserver.service: Failed with result 'exit-code'.
```

## incidente-status.log

{{quiz:c3-incident-1}}

# Where the output goes

- A service writes to stdout and stderr; systemd sends both to the journal, one record per line.
- journalctl -u unit selects it; -f follows, -n counts lines, --since limits time, -p filters by level.
- A plain stdout line is level info; only a prefix like <3> makes it err.
- A program that writes its own file needs logrotate, or it fills the disk.

## ideia.md

```md
# The journal, not a log file
A service prints to stdout and stderr; systemd reads both and stores one record per line, tagged with the unit. No file to open, rotate or fill.
- `journalctl -u appserver`: that unit. `-f` follows, `-n 20` the last twenty, `--since "10 min ago"` a window.
- **Levels** from worst: `emerg`, `alert`, `crit`, `err`, `warning`, `notice`, `info`, `debug`. `-p err` shows `err` and worse.
- A line on stdout or stderr is `info`, unless it starts with `<3>`: that makes it `err`.
- The journal has a cap: `journalctl --disk-usage`, `--vacuum-size=200M`.
A program that insists on its own file needs **logrotate**: it renames `app.log` to `app.log.1`, compresses, deletes the oldest and makes the program reopen the file (or copies and truncates). Without it the disk fills.
```

```notes
4 = "-p err is a filter on the level. It does not search the text for the word error."
```

## niveis.sh

```bash
printf '%s\n' 'info  start' 'warn  slow query' 'err   db timeout' \
  'info  request' 'err   db timeout' > app.log
grep '^err' app.log | cut -c7- | sort | uniq -c
```

```output
      2 db timeout
```

## journal.sh

```bash
# Transcript: needs systemd-journald
journalctl -u appserver -n 2 --no-pager
journalctl --disk-usage
```

```output
Dec 13 23:41:09 server systemd[1]: Started appserver.service - Appserver demo API.
Dec 13 23:41:09 server appserver[18401]: listening on :8080
Archived and active journals take up 96.0M in the file system.
```

## appserver.service

{{quiz:c4-trap-1}}

## incidente-disco.log

{{quiz:c4-incident-1}}

# Going deeper: timers instead of cron

- A .timer unit starts a .service unit: same name by default.
- The job is a Type=oneshot service: it runs and exits, with no Restart=.
- OnCalendar= sets a time of day; Persistent=true runs a missed run at the next boot.
- Enable the timer, not the service; the job's logs are in journalctl -u of the service.

## ideia.md

```md
# A clock that starts a unit
`backup.timer` starts `backup.service`. The service is `Type=oneshot`: it runs and exits, and `Restart=` does not belong there.
- `OnCalendar=*-*-* 03:00:00` is a wall-clock time; `daily` also works.
- `Persistent=true` remembers a missed run (machine off at 03:00) and runs it at the next boot.
- `OnBootSec=` and `OnUnitActiveSec=` count from boot or from the last run.
You enable the **timer**: `systemctl enable --now backup.timer`. `systemctl list-timers` shows `NEXT` and `LAST`. The output of each run goes to `journalctl -u backup.service`, like any service. Lambdaria's own `deploy/staging/backup.sh` uses a plain sleep loop instead.
```

```notes
6 = "The timer is the unit with an [Install] section; the service it starts normally has none."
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
7 = "Spreads starts over five minutes, so many hosts do not hit one server at once."
```

## timers.sh

```bash
# Transcript: needs systemd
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
