+++
title = "PHP-FPM, workers e filas"
npc = "Mestra Quitéria Manivela"
hello = [
  "Um pool tem um número fixo de mãos, e cada mão ocupa espaço na oficina.",
  "Trabalho demorado não espera no balcão: vai para os fundos, com um bilhete.",
]
after = "Agora você sabe quantas mãos cabem, quando mandá-las para casa e o que deixar para depois."

[techniques.php-size-pool-from-measured-memory]
name = "Dimensionar o pool pela memória medida"
desc = "Ajuste o pm.max_children pela memória reservada ao PHP e pelo que um filho ocupado realmente usa."

[techniques.php-exit-after-some-jobs]
name = "Sair depois de algumas tarefas"
desc = "Um worker longo termina sozinho após um número de tarefas ou uma marca de memória, e o supervisor sobe um limpo."

[techniques.php-queue-slow-work]
name = "Mandar o trabalho lento para uma fila"
desc = "A requisição só registra a tarefa; outro processo a faz, e fazê-la duas vezes não causa dano."
+++

# O pool do FPM

- Um pool é um grupo de processos PHP esperando requisições.
- O tamanho dele custa memória.

## ideia.md

```md
# Mãos na oficina
- `pm = static` mantém exatamente `pm.max_children` processos vivos.
- `pm = dynamic` mantém alguns ociosos de reserva, entre `pm.min_spare_servers` e `pm.max_spare_servers`, e nunca passa de `pm.max_children`.
- `pm = ondemand` cria um processo quando chega uma requisição e o encerra após `pm.process_idle_timeout` sem trabalho.
- `pm.max_requests` substitui um filho depois desse número de requisições; `0` nunca substitui.
- Dimensione pela memória livre para o PHP e pelo que um filho ocupado usa, medido no servidor.
- O `memory_limit` é o teto de um script, não o tamanho do processo.
- Veja o manual do PHP, "FastCGI Process Manager (FPM)" e a sua "Configuration".
```

## pool.conf

```ini
[www]
pm = dynamic
pm.max_children = 24
pm.start_servers = 6
pm.min_spare_servers = 4
pm.max_spare_servers = 10
pm.max_requests = 1000
```

```notes
2 = "O modo: processos de reserva ficam prontos."
3 = "O teto do pool."
7 = "Cada filho é substituído após mil requisições."
```

## tamanho.php

```php
<?php

declare(strict_types=1);

$memoriaDoFpmMb = 2400;
$filhoOcupadoMb = [46, 52, 71, 58]; // medido com `ps` sob carga

$maior = max($filhoOcupadoMb);
echo intdiv($memoriaDoFpmMb, $maior), "\n";
```

```output
33
```

```notes
6 = "Números reais do servidor, não do `php.ini`."
9 = "Arredonde para baixo: meio filho não cabe."
```

# Vigiando o pool

- Uma requisição lenta pode ser anotada, e uma travada pode ser cortada.
- O proxy na frente do FPM informa cada caso com um código próprio.

## ideia.md

```md
# Os mostradores
- `request_slowlog_timeout` grava a pilha de chamadas PHP de uma requisição que demora demais no arquivo indicado em `slowlog`; a requisição continua.
- `request_terminate_timeout` encerra o filho que passa mais que isso numa requisição.
- `pm.status_path` serve uma página de status: processos ativos e ociosos, `listen queue`, `max children reached`, `slow requests`.
- Com nginx na frente, `502` significa que não veio resposta válida do FPM: conexão recusada ou fechada no meio.
- `504` significa que o proxy desistiu de esperar a resposta.
```

## vigia.conf

```ini
request_slowlog_timeout = 3s
slowlog = /var/log/php-fpm/slow.log
request_terminate_timeout = 30s
pm.status_path = /fpm-status
```

```notes
1 = "Só anota; nada é interrompido."
3 = "Encerra o filho, e a requisição junto."
```

```panel
kind = "table"
title = "O que o visitante recebe"
header = ["O que aconteceu", "Código do nginx"]
rows = [
  ["o FPM fechou a conexão sem responder", "502"],
  ["a resposta demorou mais que o proxy espera", "504"],
]
```

## incidente-pico.log

{{quiz:c2-incident-1}}

# Workers de longa duração

- Um worker de fila fica vivo e pega uma tarefa atrás da outra.
- Ele deve sair de propósito, e com frequência.

## ideia.md

```md
# O turno da noite
- Um worker de fila é um script de linha de comando com um laço: pega uma tarefa, faz, repete.
- Ele carrega o código e monta os objetos uma vez, e os mantém.
- Terminar após um número de tarefas, ou acima de uma marca de memória, devolve o que se acumulou.
- Um supervisor, como systemd ou Supervisor, o inicia de novo.
- Um `SIGTERM` é lido entre uma tarefa e outra, como no mestre de processos.
- A fila daqui vive na memória do script; uma real é um banco ou um broker, fora do processo.
```

## consumidor.php

```php
<?php

declare(strict_types=1);

const MAX_TAREFAS = 3;

$db = new PDO('sqlite::memory:');
$db->exec('CREATE TABLE tarefas (id INTEGER PRIMARY KEY, nome TEXT, feita INTEGER DEFAULT 0)');
$db->exec("INSERT INTO tarefas (nome) VALUES ('recibo'), ('fatura'), ('relatorio'), ('exportacao'), ('lembrete')");

$proxima = $db->prepare('SELECT id, nome FROM tarefas WHERE feita = 0 ORDER BY id LIMIT 1');
$concluir = $db->prepare('UPDATE tarefas SET feita = 1 WHERE id = ?');

$feitas = 0;
while ($feitas < MAX_TAREFAS) {
    $proxima->execute();
    $tarefa = $proxima->fetch(PDO::FETCH_ASSOC);
    $proxima->closeCursor();
    if ($tarefa === false) {
        break;
    }
    echo "trabalhando em {$tarefa['nome']}\n";
    $concluir->execute([$tarefa['id']]);
    $feitas++;
}

$restam = $db->prepare('SELECT COUNT(*) FROM tarefas WHERE feita = 0');
$restam->execute();
echo "saindo depois de $feitas tarefas, restam {$restam->fetchColumn()}\n";
```

```output
trabalhando em recibo
trabalhando em fatura
trabalhando em relatorio
saindo depois de 3 tarefas, restam 2
```

```notes
15 = "O limite faz parte da condição do laço."
29 = "O processo termina aqui; o próximo começa limpo."
```

## Conexoes.php

{{quiz:c3-trap-1}}

## incidente-versao.log

{{quiz:c3-incident-1}}

# Trabalho para depois

- A requisição só anota o que precisa ser feito.
- Uma fila pode entregar a mesma tarefa mais de uma vez.

## ideia.md

```md
# O bilhete na bandeja
- E-mail, relatórios e chamadas a outros serviços podem sair da requisição: ela coloca uma tarefa e responde.
- Filas em geral entregam pelo menos uma vez: se um worker morre antes de confirmar, a tarefa é entregue de novo.
- Por isso a tarefa precisa ser segura de rodar duas vezes (idempotente).
- Uma chave única no banco pode transformar a segunda execução em nada.
- Compare: os mestres do núcleo sobre brokers de mensagens, sobre entrega garantida e sobre systemd e logs.
```

## cobrar_uma_vez.php

```php
<?php

declare(strict_types=1);

$db = new PDO('sqlite::memory:');
$db->exec('CREATE TABLE cobrancas (pedido_id INTEGER PRIMARY KEY, centavos INTEGER)');
$inserir = $db->prepare('INSERT OR IGNORE INTO cobrancas (pedido_id, centavos) VALUES (?, ?)');

foreach ([[7, 2500], [8, 900], [7, 2500]] as [$pedido, $centavos]) {
    $inserir->execute([$pedido, $centavos]);
    echo "pedido $pedido: ", $inserir->rowCount() === 1 ? 'cobrado' : 'ja feito', "\n";
}
```

```output
pedido 7: cobrado
pedido 8: cobrado
pedido 7: ja feito
```

```notes
6 = "O número do pedido é a chave primária."
11 = "A linha repetida não é gravada, e o `rowCount` avisa."
```

## incidente-duplo.log

{{quiz:c4-incident-1}}

# Extra: workers que guardam a aplicação

- Alguns servidores iniciam a aplicação uma vez e atendem muitas requisições com ela.
- O que era jogado fora a cada requisição agora fica.

## ideia.md

```md
# Além do FPM
- As filas do Laravel rodam tarefas em `php artisan queue:work`; o Horizon mostra e gerencia esses workers no Redis.
- O Laravel Octane, e o modo worker do FrankenPHP, mantêm a aplicação iniciada entre as requisições.
- Iniciar uma vez economiza tempo em toda requisição.
- Propriedades estáticas e objetos criados no boot agora vivem entre requisições, como num worker de fila.
- Veja a documentação do Laravel, "Queues" e "Laravel Octane".
```

## modo_worker.php

```php
<?php

declare(strict_types=1);

final class Visitas
{
    public static int $total = 0;
}

// Um boot, depois uma volta do laco por requisicao.
foreach (['/inicio', '/carrinho', '/pagar'] as $caminho) {
    Visitas::$total++;
    echo $caminho, ': visita ', Visitas::$total, "\n";
}
```

```output
/inicio: visita 1
/carrinho: visita 2
/pagar: visita 3
```

```notes
12 = "Nada zera a contagem entre as requisições."
```
