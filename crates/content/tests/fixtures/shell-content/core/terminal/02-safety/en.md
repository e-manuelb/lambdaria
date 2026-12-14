+++
title = "Safety"
npc = "Guard Teo"
hello = ["Let's see what the example cannot do."]
after = "Now the example stays in its box."
+++

# Staying in the box

- The example runs as an ordinary user, with no network.

## permissoes.sh

```bash
umask
touch notes.txt
chmod 600 notes.txt
stat -c '%a %U %G' notes.txt
pwd
echo "$HOME $USER $(id -u):$(id -g)"
```

```output
0022
600 dev dev
/home/dev/lab
/home/dev/lab dev 1000:1000
```

## sinal.sh

```bash
trap 'echo "caught TERM"' TERM
kill -TERM $$
echo "still running"
```

```output
caught TERM
still running
```

## rede.sh

```bash
if bash -c 'exec 3<>/dev/tcp/1.1.1.1/80' 2>/dev/null; then
  echo "network"
else
  echo "no network"
fi
```

```output
no network
```

## fora.sh

```bash
touch /etc/lambdaria-x
echo "status: $?"
```

```output
touch: cannot touch '/etc/lambdaria-x': Permission denied
status: 1
```
