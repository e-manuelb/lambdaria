+++
title = "Sockets e descritores de arquivo"
npc = "Mestre Tito Tomada"
hello = [
  "Tudo que entra ou sai de um programa aqui passa por um número pequeno.",
  "Saiba quem segura esse número e você sabe quem tem que devolver.",
]
after = "Agora toda tomada tem dono, e ninguém fica esperando uma voz que nunca vem."

[techniques.c-close-every-descriptor]
name = "Fechar todo descritor em todo caminho"
desc = "Dê um dono a cada descritor, e faça toda saída dessa função fechá-lo."

[techniques.c-loop-until-every-byte]
name = "Repetir até ler ou escrever todos os bytes"
desc = "Um `read` ou `write` pode mover só parte dos dados: guarde a contagem e chame de novo."

[techniques.c-retry-on-eintr]
name = "Tentar de novo no `EINTR`"
desc = "Uma chamada cortada por um sinal antes de mover dados falha com `EINTR`: chame de novo, só nesse erro."

[techniques.c-timeout-on-every-socket]
name = "Um tempo limite em todo socket"
desc = "Defina `SO_RCVTIMEO` e `SO_SNDTIMEO`, para um par calado não prender uma thread para sempre."

+++

# Descritores de arquivo

- Descritor é um número pequeno.
- Cada um aberto ocupa uma vaga.
- Você devolve com `close`.

## ideia.md

```md
# Descritores de arquivo
- Para um programa Linux, arquivos, pipes, sockets e o terminal são todos usados por um descritor de arquivo, um `int`.
- `open`, `socket`, `pipe` e `accept` entregam o menor número livre. 0, 1 e 2 costumam ser entrada, saída e erros.
- `close(fd)` libera o número, e o próximo open pode pegá-lo. Um número fechado não deve ser usado de novo.
- Um processo tem um limite de descritores abertos (`ulimit -n`). Cada um não fechado fica até o processo acabar.
- `ls /proc/<pid>/fd` lista o que um processo em execução segura.
- Veja no Lambdaria: não há código C. Compare `crates/server/src/ws.rs`, que trata conexões WebSocket no laço de eventos do Tokio.
- Veja POSIX, `socket`, `accept`, `read` e `poll`, e man7, "epoll(7)".
```

## descritores.c

```c
#define _POSIX_C_SOURCE 200809L
#include <fcntl.h>
#include <stdio.h>
#include <unistd.h>

static int contar_abertos(void) {
    int total = 0;
    for (int fd = 0; fd < 64; fd++) {
        if (fcntl(fd, F_GETFD) != -1) {
            total++;
        }
    }
    return total;
}

int main(void) {
    int antes = contar_abertos();
    int primeiro = open("/dev/null", O_RDONLY);
    int segundo = open("/dev/null", O_RDONLY);
    if (primeiro < 0 || segundo < 0) {
        return 1;
    }
    printf("o segundo e o primeiro + %d\n", segundo - primeiro);
    printf("abertos agora: +%d\n", contar_abertos() - antes);
    close(primeiro);
    int terceiro = open("/dev/null", O_RDONLY);
    printf("numero reaproveitado: %d\n", terceiro == primeiro);
    close(segundo);
    close(terceiro);
    printf("ficaram abertos: %d\n", contar_abertos() - antes);
    return 0;
}
```

```output
o segundo e o primeiro + 1
abertos agora: +2
numero reaproveitado: 1
ficaram abertos: 0
```

```notes
9 = "`F_GETFD` falha para um número que não está aberto."
25 = "O número fica livre a partir desta linha."
```

## vazamento.c

```c
#define _POSIX_C_SOURCE 200809L
#include <dirent.h>
#include <fcntl.h>
#include <stdio.h>
#include <unistd.h>

static int contar_descritores(void) {
    DIR* pasta = opendir("/proc/self/fd");
    if (pasta == nullptr) {
        return -1;
    }
    int total = 0;
    while (readdir(pasta) != nullptr) {
        total++;
    }
    closedir(pasta);
    return total;
}

int main(void) {
    int antes = contar_descritores();
    int guardados[5];
    for (int i = 0; i < 5; i++) {
        guardados[i] = open("/dev/null", O_RDONLY);
    }
    printf("abertos depois de 5 aberturas: %d\n", contar_descritores() - antes);
    for (int i = 0; i < 2; i++) {
        close(guardados[i]);
    }
    printf("ainda abertos depois de fechar 2: %d\n", contar_descritores() - antes);
    for (int i = 2; i < 5; i++) {
        close(guardados[i]);
    }
    printf("abertos depois de fechar todos: %d\n", contar_descritores() - antes);
    return 0;
}
```

```output
abertos depois de 5 aberturas: 5
ainda abertos depois de fechar 2: 3
abertos depois de fechar todos: 0
```

```notes
8 = "Cada entrada desta pasta é um descritor aberto, mais `.` e `..`: compare antes e depois."
```

## incidente_proxy.log

{{quiz:c1-incident-1}}

# Um servidor TCP

- Bind, listen, accept.
- Porta 0 pede uma porta livre.
- `accept` dá um descritor novo.

## ideia.md

```md
# Um servidor TCP
- `socket(AF_INET, SOCK_STREAM, 0)` cria um socket TCP.
- `bind` dá a ele um endereço e uma porta; `listen` o torna um que recebe conexões.
- Portas e endereços vão na ordem de bytes da rede: `htons` para 16 bits, `htonl` para 32 bits.
- Porta 0 deixa o sistema escolher uma livre, e `getsockname` diz qual foi.
- `accept` espera e devolve um descritor **novo** para aquele cliente. O de escuta continua recebendo outros.
- O cliente chama `connect`. Depois disso, `send` e `recv` movem bytes nas duas direções.
- `MSG_NOSIGNAL` faz um `send` para um par fechado devolver um erro em vez de matar o processo com `SIGPIPE`.
```

## saudacao.c

```c
#define _POSIX_C_SOURCE 200809L
#include <netinet/in.h>
#include <pthread.h>
#include <stdio.h>
#include <sys/socket.h>
#include <unistd.h>

static void* saudar(void* arg) {
    int escuta = *(int*)arg;
    int cliente = accept(escuta, nullptr, nullptr);
    if (cliente >= 0) {
        if (send(cliente, "bem-vindo\n", 10, MSG_NOSIGNAL) != 10) {
            puts("falha no envio");
        }
        close(cliente);
    }
    return nullptr;
}

int main(void) {
    int escuta = socket(AF_INET, SOCK_STREAM, 0);
    struct sockaddr_in endereco = {.sin_family = AF_INET};
    endereco.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    endereco.sin_port = htons(0);
    socklen_t tamanho = sizeof endereco;
    if (escuta < 0 || bind(escuta, (struct sockaddr*)&endereco, tamanho) != 0 ||
        listen(escuta, 8) != 0 || getsockname(escuta, (struct sockaddr*)&endereco, &tamanho) != 0) {
        return 1;
    }
    pthread_t servidor;
    if (pthread_create(&servidor, nullptr, saudar, &escuta) != 0) {
        return 1;
    }
    int conexao = socket(AF_INET, SOCK_STREAM, 0);
    if (connect(conexao, (struct sockaddr*)&endereco, tamanho) != 0) {
        return 1;
    }
    char pedaco[32];
    ssize_t n;
    while ((n = recv(conexao, pedaco, sizeof pedaco, 0)) > 0) {
        fwrite(pedaco, 1, (size_t)n, stdout);
    }
    puts(n == 0 ? "o servidor fechou" : "falha no recv");
    pthread_join(servidor, nullptr);
    close(conexao);
    close(escuta);
    return 0;
}
```

```output
bem-vindo
o servidor fechou
```

```notes
24 = "Porta 0: qualquer porta livre no endereço de loopback."
40 = "`recv` devolve 0 quando o outro lado fechou."
```

# Leituras parciais e sinais

- Uma chamada pode mover menos.
- 0 quer dizer que o outro fechou.
- Um sinal pode cortar a chamada.

## ideia.md

```md
# Leituras parciais e sinais
- O TCP leva um fluxo de bytes, não mensagens: um `write` pode chegar em vários `read`, e dois podem chegar em um.
- `read` devolve o que há, até o tamanho pedido. `write` também pode levar só parte do seu buffer.
- Para obter uma quantidade exata, repita e some as contagens. 0 quer dizer que não vêm mais dados.
- Um sinal tratado enquanto a chamada espera faz ela falhar com `EINTR`, quando nada foi movido ainda. Nada quebrou: tente de novo.
- Protocolos de texto marcam o fim de cada mensagem, muitas vezes com uma quebra de linha, que `memchr` procura nos bytes recebidos.
- A opção `SA_RESTART` do `sigaction` reinicia algumas chamadas sozinha, não todas.
```

## ler_tudo.c

```c
#define _POSIX_C_SOURCE 200809L
#include <errno.h>
#include <stdio.h>
#include <sys/socket.h>
#include <unistd.h>

static bool ler_exato(int fd, char* saida, size_t desejado) {
    size_t lidos = 0;
    while (lidos < desejado) {
        ssize_t n = read(fd, saida + lidos, desejado - lidos);
        if (n == 0) {
            return false;
        }
        if (n < 0) {
            if (errno == EINTR) {
                continue;
            }
            return false;
        }
        printf("o read deu %zd\n", n);
        lidos += (size_t)n;
    }
    return true;
}

int main(void) {
    int pontas[2];
    if (socketpair(AF_UNIX, SOCK_STREAM, 0, pontas) != 0 || write(pontas[0], "PEDIDO-7", 8) != 8) {
        return 1;
    }
    char texto[100] = {0};
    printf("pedi 100, veio %zd\n", read(pontas[1], texto, sizeof texto - 1));
    if (write(pontas[0], "PAGO", 4) != 4) {
        return 1;
    }
    close(pontas[0]);
    char codigo[7] = {0};
    printf("completo: %d\n", ler_exato(pontas[1], codigo, 6));
    printf("ficou: %s\n", codigo);
    close(pontas[1]);
    return 0;
}
```

```output
pedi 100, veio 8
o read deu 4
completo: 0
ficou: PAGO
```

```notes
16 = "Só o `EINTR` é repetido."
32 = "Uma contagem menor que a pedida é normal."
```

## escrever_tudo.c

```c
#define _POSIX_C_SOURCE 200809L
#include <errno.h>
#include <fcntl.h>
#include <pthread.h>
#include <stdio.h>
#include <sys/socket.h>
#include <unistd.h>

static char dados[1 << 22];
static size_t chegaram;

static void* esvaziar(void* arg) {
    int fd = *(int*)arg;
    char pedaco[4096];
    ssize_t n;
    while ((n = read(fd, pedaco, sizeof pedaco)) > 0) {
        chegaram += (size_t)n;
    }
    return nullptr;
}

static bool escrever_tudo(int fd, const char* origem, size_t tamanho) {
    size_t enviados = 0;
    while (enviados < tamanho) {
        ssize_t n = write(fd, origem + enviados, tamanho - enviados);
        if (n < 0 && errno == EINTR) {
            continue;
        }
        if (n < 0) {
            return false;
        }
        enviados += (size_t)n;
    }
    return true;
}

int main(void) {
    int pontas[2];
    if (socketpair(AF_UNIX, SOCK_STREAM, 0, pontas) != 0 ||
        fcntl(pontas[0], F_SETFL, O_NONBLOCK) != 0) {
        return 1;
    }
    ssize_t primeira = write(pontas[0], dados, sizeof dados);
    if (primeira < 0 || fcntl(pontas[0], F_SETFL, 0) != 0) {
        return 1;
    }
    printf("um write levou tudo: %d\n", (size_t)primeira == sizeof dados);
    pthread_t leitor;
    if (pthread_create(&leitor, nullptr, esvaziar, &pontas[1]) != 0) {
        return 1;
    }
    bool certo = escrever_tudo(pontas[0], dados + primeira, sizeof dados - (size_t)primeira);
    close(pontas[0]);
    pthread_join(leitor, nullptr);
    close(pontas[1]);
    printf("chegou tudo: %d\n", certo && chegaram == sizeof dados);
    return 0;
}
```

```output
um write levou tudo: 0
chegou tudo: 1
```

```notes
43 = "Sem bloquear (`O_NONBLOCK`), um `write` maior que o espaço livre leva o que cabe e diz quanto."
```

## interrompida.c

```c
#define _POSIX_C_SOURCE 200809L
#include <errno.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

static int pontas[2];

static void ao_alarme(int numero_sinal) {
    (void)numero_sinal;
    ssize_t n = write(pontas[1], "x", 1);
    (void)n;
}

int main(void) {
    struct sigaction acao = {.sa_handler = ao_alarme};
    if (pipe(pontas) != 0 || sigaction(SIGALRM, &acao, nullptr) != 0) {
        return 1;
    }
    char letra = 0;
    alarm(1);
    ssize_t n = read(pontas[0], &letra, 1);
    printf("primeiro read: %zd (%s)\n", n, n < 0 ? strerror(errno) : "certo");
    n = read(pontas[0], &letra, 1);
    printf("segundo read: %zd, veio %c\n", n, letra);
    close(pontas[0]);
    close(pontas[1]);
    return 0;
}
```

```output
primeiro read: -1 (Interrupted system call)
segundo read: 1, veio x
```

```notes
22 = "O sinal chega enquanto o `read` está esperando."
```

## armadilha_pedido.c

{{quiz:c3-trap-1}}

## incidente_relatorio.log

{{quiz:c3-incident-1}}

# Tempos limite

- Uma chamada pode esperar sem fim.
- `SO_RCVTIMEO` põe um limite.
- O limite termina em `EAGAIN`.

## ideia.md

```md
# Tempos limite
- Por padrão, `recv` espera até chegar dado ou a conexão acabar. Um par que some pode nunca acabá-la.
- `SO_RCVTIMEO` limita quanto um `recv` espera, e `SO_SNDTIMEO` faz o mesmo para `send`. Ambos recebem um `struct timeval`.
- Quando o tempo acaba sem nada movido, a chamada devolve -1 com `errno` em `EAGAIN` ou `EWOULDBLOCK`.
- O limite é de uma chamada, não de uma mensagem inteira.
- Um servidor costuma fechar a conexão que estourou o tempo e liberar a thread.
```

## cliente_calado.c

```c
#define _POSIX_C_SOURCE 200809L
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/time.h>
#include <unistd.h>

int main(void) {
    int pontas[2];
    if (socketpair(AF_UNIX, SOCK_STREAM, 0, pontas) != 0) {
        return 1;
    }
    struct timeval limite = {.tv_sec = 0, .tv_usec = 200'000};
    if (setsockopt(pontas[1], SOL_SOCKET, SO_RCVTIMEO, &limite, sizeof limite) != 0) {
        return 1;
    }
    char pedido[64];
    ssize_t n = recv(pontas[1], pedido, sizeof pedido, 0);
    if (n < 0 && (errno == EAGAIN || errno == EWOULDBLOCK)) {
        printf("desisti: %s\n", strerror(errno));
    }
    close(pontas[0]);
    close(pontas[1]);
    return 0;
}
```

```output
desisti: Resource temporarily unavailable
```

```notes
14 = "200.000 microssegundos, um quinto de segundo."
```

## incidente_trabalhadores.log

{{quiz:c4-incident-1}}

# poll e epoll

- Uma thread pode vigiar várias.
- `poll` diz quais estão prontas.
- `epoll` escala melhor.

## ideia.md

```md
# poll e epoll
- Uma thread por conexão é simples, mas milhares de threads esperando custam caro.
- `poll` recebe uma lista de descritores e os eventos desejados, e dorme até um ficar pronto ou o tempo, em milissegundos, acabar.
- Devolve quantos estão prontos, 0 se o tempo acabou, -1 em erro. O `revents` de cada entrada diz o que aconteceu.
- `epoll`, só no Linux, guarda a lista no kernel, então cada espera não a reenvia.
- Esse laço "esperar e então tratar o que está pronto" é a base de todo laço de eventos, inclusive o do Tokio.
```

## duas_fontes.c

```c
#define _POSIX_C_SOURCE 200809L
#include <poll.h>
#include <stdio.h>
#include <unistd.h>

int main(void) {
    int pedidos[2];
    int gerente[2];
    if (pipe(pedidos) != 0 || pipe(gerente) != 0 || write(gerente[1], "pare", 4) != 4) {
        return 1;
    }
    struct pollfd fontes[] = {
        {.fd = pedidos[0], .events = POLLIN},
        {.fd = gerente[0], .events = POLLIN},
    };
    int prontas = poll(fontes, 2, 1000);
    printf("prontas: %d\n", prontas);
    for (int i = 0; i < 2; i++) {
        printf("fonte %d: %s\n", i, (fontes[i].revents & POLLIN) != 0 ? "tem dados" : "quieta");
    }
    close(pedidos[0]);
    close(pedidos[1]);
    close(gerente[0]);
    close(gerente[1]);
    return 0;
}
```

```output
prontas: 1
fonte 0: quieta
fonte 1: tem dados
```

```notes
16 = "Espera no máximo um segundo, mas o dado já está lá."
```
