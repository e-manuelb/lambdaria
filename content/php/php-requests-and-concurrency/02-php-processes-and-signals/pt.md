+++
title = "Processos e sinais"
npc = "Mestra Bruna Holloway"
hello = [
  "Um processo que eu inicio é uma promessa: volto para saber como terminou.",
  "E quando me pedem para parar, termino o prato antes.",
]
after = "Iniciar, esperar, ouvir. Já dá para confiar workers a você."

[techniques.php-meaningful-exit-code]
name = "Códigos de saída com significado"
desc = "Um script só termina com 0 no sucesso, e quem chama confere o código."

[techniques.php-wait-every-child]
name = "Espere todos os filhos"
desc = "O pai espera cada processo que criou e lê como ele terminou."

[techniques.php-graceful-sigterm]
name = "Parada limpa no SIGTERM"
desc = "O sinal liga uma flag, e o worker termina o trabalho antes de sair."
+++

# Executando um programa

- `proc_open` inicia um programa e entrega os pipes dele.
- O código de saída diz se deu certo.

## ideia.md

```md
# Um filho com pipes
- `proc_open` recebe o comando e diz quais pipes criar: 0 stdin, 1 stdout, 2 stderr.
- Um comando dado como array roda sem shell.
- Leia os pipes, feche-os, e então `proc_close` devolve o código de saída.
- 0 é sucesso. Qualquer outro número é uma falha que quem chamou precisa notar.
- `exit(3)` define o código do seu próprio script.
- Veja o manual do PHP, "proc_open".
```

## rodar_filho.php

```php
<?php

declare(strict_types=1);

$codigo = 'echo "2 arquivos lidos\n"; fwrite(STDERR, "1 ilegível\n"); exit(3);';
$descricao = [1 => ["pipe", "w"], 2 => ["pipe", "w"]];
$processo = proc_open([PHP_BINARY, "-r", $codigo], $descricao, $pipes);
if ($processo === false) {
    exit(1);
}

echo "saída: ", stream_get_contents($pipes[1]);
echo "erro: ", stream_get_contents($pipes[2]);
fclose($pipes[1]);
fclose($pipes[2]);
echo "código: ", proc_close($processo), "\n";
```

```output
saída: 2 arquivos lidos
erro: 1 ilegível
código: 3
```

```notes
5 = "O filho escreve nos dois fluxos e termina com 3."
16 = "O código só chega quando o filho é recolhido."
```

## incidente-noturno.log

{{quiz:c1-incident-1}}

# Criando filhos e esperando

- `pcntl_fork` copia o processo em execução.
- O pai espera os filhos e imprime na ordem que ele escolher.

## ideia.md

```md
# Duas cópias
- `pcntl_fork` devolve o PID do filho no pai, 0 no filho e -1 na falha.
- O filho recebe uma cópia da memória e dos handles abertos do pai.
- O filho termina com `exit`, ou segue rodando o código do pai.
- `pcntl_waitpid` espera um filho; `pcntl_wexitstatus` lê o código dele.
- Com a opção `WNOHANG` ele não espera: devolve 0 enquanto o filho ainda está rodando.
- Um filho terminado fica listado como zumbi até o pai recolhê-lo.
- Veja o manual do PHP, "Process Control" e "pcntl_fork".
```

## operarios.php

```php
<?php

declare(strict_types=1);

$filhos = [];
foreach (["norte", "sul", "centro"] as $regiao) {
    $pid = pcntl_fork();
    if ($pid === -1) {
        exit(1);
    }
    if ($pid === 0) {
        exit(strlen($regiao));
    }
    $filhos[$regiao] = $pid;
}

foreach ($filhos as $regiao => $pid) {
    $status = 0;
    pcntl_waitpid($pid, $status);
    echo "$regiao: ", pcntl_wexitstatus($status), "\n";
}
```

```output
norte: 5
sul: 3
centro: 6
```

```notes
12 = "Só o filho entra aqui; o código dele é o tamanho do nome."
19 = "Esperar numa ordem fixa torna a saída previsível."
```

## despacho.php

{{quiz:c2-trap-1}}

## incidente-fork.log

{{quiz:c2-incident-1}}

# Parando com cuidado

- O `SIGTERM` pede ao processo que pare.
- Um handler liga uma flag que o laço confere entre os trabalhos.

## ideia.md

```md
# Sinais
- Um sinal é um aviso curto do sistema. `SIGTERM` pede para parar; `SIGKILL` não pode ser capturado.
- `pcntl_signal` registra um handler; `pcntl_async_signals(true)` faz ele rodar na hora.
- Sem sinais assíncronos, os handlers só rodam quando o script chama `pcntl_signal_dispatch()`.
- O handler liga uma flag. O laço a lê antes de pegar o próximo trabalho.
- `sleep($segundos)` pede ao sistema que pause o script.
- Um deploy envia `SIGTERM`, espera um prazo e então envia `SIGKILL`.
- `posix_kill(posix_getpid(), SIGTERM)` faz o script sinalizar a si mesmo.
- Veja o manual do PHP, "pcntl_signal".
- Compare com o mestre do núcleo "Processos e sinais" (shell) e com o `tokio::signal` em `crates/server/src/main.rs` do Lambdaria.
```

## parada.php

```php
<?php

declare(strict_types=1);

final class Operario
{
    public bool $parando = false;
}

$operario = new Operario();
pcntl_async_signals(true);
pcntl_signal(SIGTERM, function () use ($operario): void {
    echo "SIGTERM recebido\n";
    $operario->parando = true;
});

foreach (["e-mail", "nota", "relatório"] as $tarefa) {
    if ($operario->parando) {
        break;
    }
    echo "início: $tarefa\n";
    if ($tarefa === "nota") {
        posix_kill(posix_getpid(), SIGTERM);
    }
    echo "fim: $tarefa\n";
}
echo "tchau\n";
```

```output
início: e-mail
fim: e-mail
início: nota
SIGTERM recebido
fim: nota
tchau
```

```notes
14 = "O handler só anota o pedido."
18 = "A conferência fica entre dois trabalhos, nunca no meio de um."
```

## incidente-deploy.log

{{quiz:c3-incident-1}}

# Por que workers são processos

- Cada worker do FPM tem a própria memória.
- Uma queda custa uma requisição, e o preço é a memória por worker.

## ideia.md

```md
# Isolamento
- Cada worker do FPM é um processo: um não escreve nas variáveis de outro.
- Uma queda fatal leva um worker e a sua requisição; o FPM inicia outro.
- Não é preciso lock em volta de variáveis comuns.
- O custo é memória: os workers juntos precisam caber na máquina.
- `pm.max_requests` troca o worker depois de várias requisições, o que contém vazamentos lentos.
```

## isolamento.php

```php
<?php

declare(strict_types=1);

$lugares = 10;
$pid = pcntl_fork();
if ($pid === -1) {
    exit(1);
}
if ($pid === 0) {
    $lugares -= 4;
    echo "o filho vê $lugares\n";
    exit(0);
}

$status = 0;
pcntl_waitpid($pid, $status);
echo "o pai vê $lugares\n";
```

```output
o filho vê 6
o pai vê 10
```

```notes
11 = "O filho muda a própria cópia."
18 = "O valor do pai continua igual."
```

## incidente-memoria.log

{{quiz:c4-incident-1}}

# Extra: como um filho terminou

- Um processo pode sair ou ser morto por um sinal.
- `pcntl` é coisa de programa de linha de comando.

## ideia.md

```md
# Além do código de saída
- `pcntl_wifexited` diz que o filho saiu; `pcntl_wifsignaled` diz que um sinal o encerrou.
- `pcntl_wtermsig` dá o número desse sinal.
- Use `pcntl` em programas de linha de comando: workers de fila e daemons, não requisições web.
- Um supervisor, como o systemd, inicia de novo o worker que morre.
- Extensões como a `parallel` trazem threads, para casos especiais.
```

## como_terminou.php

```php
<?php

declare(strict_types=1);

$pid = pcntl_fork();
if ($pid === -1) {
    exit(1);
}
if ($pid === 0) {
    posix_kill(posix_getpid(), SIGKILL);
    exit(0);
}

$status = 0;
pcntl_waitpid($pid, $status);
if (pcntl_wifsignaled($status)) {
    echo "morto pelo sinal ", pcntl_wtermsig($status), "\n";
} else {
    echo "saiu com ", pcntl_wexitstatus($status), "\n";
}
```

```output
morto pelo sinal 9
```

```notes
10 = "O filho nunca chega ao próprio `exit`."
17 = "O sinal 9 é o `SIGKILL`."
```
