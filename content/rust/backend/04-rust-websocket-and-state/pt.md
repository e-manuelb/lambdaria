+++
title = "WebSocket e estado"
npc = "Mestre Ulisses Soquete"
hello = [
  "Bem-vindo à Estação do Telégrafo. Cada cliente tem um fio só seu, aberto o dia inteiro, e a mensagem de um viaja até todos da sala sem que nenhum fio prenda os outros.",
  "Hoje você aprende como o fio é aberto, como a sala fala com cada conexão, o que se escreve no registro e o que nunca se escreve, onde pôr limites e como fechar a estação sem cortar mensagem no meio.",
]
after = "Linha limpa. Cada caixa tinha um limite, nenhum segredo foi parar no registro, e a estação fechou depois que o último fio terminou de falar."

[techniques.bound-every-outbox]
name = "Limite toda caixa de saída"
desc = "Dê a cada membro uma caixa limitada e difunda com `try_send`. Quem não esvazia a caixa sai da sala, e a sala nunca espera por um cliente lento."

[techniques.log-fields-not-secrets]
name = "Registre campos, não segredos"
desc = "Use spans e campos para dar contexto ao log, e nunca ponha cookie, token ou senha num campo. Um tipo que oculta o `Debug` protege contra o descuido."

[techniques.cap-size-and-rate]
name = "Limite tamanho e taxa por conexão"
desc = "Corte a leitura de uma mensagem no tamanho máximo antes de guardá-la inteira, e limite a taxa com um balde de fichas. Feche quem fica acima do limite por muito tempo."

[techniques.drain-then-stop]
name = "Drene e depois pare"
desc = "Feche a porta, avise cada conexão por `watch`, espere as tarefas num `JoinSet` com um prazo de graça e cancele o que sobrar."
+++

# O upgrade do WebSocket e as duas metades do socket

- Um WebSocket começa como um `GET` com `Upgrade: websocket`, e a resposta `101` troca o protocolo.
- Um socket se divide numa metade de leitura e numa de escrita.
- Uma tarefa dona da escrita, alimentada por uma caixa `mpsc`, mantém a ordem.

## ideia.md

```md
# O upgrade do WebSocket e as duas metades do socket
- Um WebSocket começa como um pedido HTTP comum: um `GET` com o cabeçalho `Upgrade: websocket`. Se o servidor aceita, responde `101 Switching Protocols`, e a mesma conexão TCP passa a levar mensagens nos dois sentidos, sem novos pedidos.
- No Axum, o handler recebe o extractor `WebSocketUpgrade` e devolve `ws.on_upgrade(...)`. O closure roda depois do aperto de mão, com o `WebSocket` já aberto. Ele exige a feature `ws`, que o runner do curso não liga, então o primeiro exemplo mostra só a metade HTTP: o handler responde `426` ou `101` conforme o cabeçalho.
- Ler e escrever no mesmo valor ao mesmo tempo pediria dois `&mut`. A saída é dividir: `split` devolve uma metade de leitura e uma de escrita. O segundo exemplo usa `tokio::io::split` num par `duplex`. O `WebSocket` do Axum é um `Stream` e um `Sink`, e o `split` do crate `futures` o divide do mesmo jeito.
- O desenho usual: um laço lê da metade de leitura. Quem quer enviar algo ao cliente põe a mensagem numa caixa `mpsc`. Uma tarefa escritora é a única dona da metade de escrita e esvazia a caixa, então a ordem das mensagens é a da caixa.
- Quando o cliente fecha, o laço de leitura acaba, solta o remetente, e a escritora termina sozinha.
- Veja no Lambdaria: `upgrade` em `crates/server/src/ws.rs` extrai o `WebSocketUpgrade` e entrega o socket a `handle` dentro de `on_upgrade`. `handle` não divide o socket: dá um prazo a cada escrita em `send_text`.
- Veja o Rust Book, cap. 17.
```

## aperto_de_mao.rs

```rust
use axum::Router;
use axum::http::{HeaderMap, Request, StatusCode, header};
use axum::routing::get;
use tower::ServiceExt;

async fn linha(cabecalhos: HeaderMap) -> (StatusCode, &'static str) {
    let quer_trocar = cabecalhos
        .get(header::UPGRADE)
        .is_some_and(|valor| valor.as_bytes().eq_ignore_ascii_case(b"websocket"));
    if quer_trocar {
        (StatusCode::SWITCHING_PROTOCOLS, "")
    } else {
        (StatusCode::UPGRADE_REQUIRED, "use websocket")
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/linha", get(linha));
    let comum = Request::get("/linha").body(String::new()).unwrap();
    let troca = Request::get("/linha")
        .header("upgrade", "websocket")
        .body(String::new())
        .unwrap();
    for pedido in [comum, troca] {
        let resposta = app.clone().oneshot(pedido).await.unwrap();
        println!("{}", resposta.status());
    }
}
```

```output
426 Upgrade Required
101 Switching Protocols
```

```notes
6 = "O handler lê só os cabeçalhos do pedido."
9 = "Compara o valor de `Upgrade` sem olhar maiúsculas."
11 = "`101` diz que o servidor aceita trocar de protocolo."
13 = "Sem o cabeçalho, `426` diz que o cliente precisa pedir um upgrade."
26 = "`oneshot` chama o roteador direto, sem porta nenhuma."
```

## duas_metades.rs

```rust
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, duplex, split};
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let (cliente, servidor) = duplex(256);
    let (entrada, mut saida) = split(servidor);
    let (caixa, mut fila) = mpsc::channel::<String>(8);

    let escritor = tokio::spawn(async move {
        while let Some(linha) = fila.recv().await {
            saida.write_all(linha.as_bytes()).await.unwrap();
        }
    });
    let leitor = tokio::spawn(async move {
        let mut linhas = BufReader::new(entrada).lines();
        while let Some(linha) = linhas.next_line().await.unwrap() {
            caixa.send(format!("recebi {linha}\n")).await.unwrap();
        }
    });

    let (volta, mut ida) = split(cliente);
    ida.write_all(b"andar norte\nandar leste\n").await.unwrap();
    ida.shutdown().await.unwrap();
    leitor.await.unwrap();
    escritor.await.unwrap();

    let mut respostas = BufReader::new(volta).lines();
    while let Some(linha) = respostas.next_line().await.unwrap() {
        println!("{linha}");
    }
}
```

```output
recebi andar norte
recebi andar leste
```

```notes
7 = "`split` separa o fluxo numa metade de leitura e numa de escrita."
8 = "A caixa tem espaço para oito linhas."
10 = "A tarefa escritora é a única que mexe na metade de escrita."
18 = "O laço de leitura responde cada linha pondo um texto na caixa."
24 = "Fechar a escrita do cliente faz o leitor do servidor ver o fim."
25 = "Quando o leitor acaba, a caixa fecha, e o escritor termina."
```

# Uma tarefa por conexão e difusão numa sala

- A sala é uma tarefa que difunde pondo a mensagem na caixa de cada membro. Com `try_send`, um cliente lento não prende os outros.
- `broadcast` entrega a todos, e um ouvinte lento recebe `Lagged`.

## ideia.md

```md
# Uma tarefa por conexão e difusão numa sala
- Cada conexão roda na sua tarefa, então um cliente lento só atrasa a si mesmo. A sala também é uma tarefa: guarda a caixa de saída de cada membro.
- Para difundir, a sala põe a mensagem na caixa de cada membro. Com `send().await` numa caixa limitada e cheia, a sala espera por aquele membro, e os outros ficam sem mensagem.
- A saída é `try_send`: com a caixa cheia, devolve `Full` na hora, e a sala tira o membro, lento demais. O primeiro exemplo tem três membros, e um nunca lê.
- `broadcast` é outra forma: um canal entrega cada mensagem a todos e guarda só as últimas `capacidade`. Quem fica para trás recebe `Lagged(n)`, com quantas perdeu, e segue com as mais novas, como no segundo exemplo. Serve a avisos que podem se perder.
- Veja no Lambdaria: `Room::broadcast` em `crates/server/src/room.rs` chama `try_send` na `outbox` de cada membro e, em `drop_members`, remove os de caixa cheia.
- Veja o Rust Book, cap. 16 e 17.
```

## caixa_por_socio.rs

```rust
use std::collections::BTreeMap;
use tokio::sync::mpsc::{self, error::TrySendError};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let mut socios = BTreeMap::new();
    let mut leitores = Vec::new();
    let mut parados = Vec::new();
    for (nome, devagar) in [("ana", false), ("caio", true), ("duda", false)] {
        let (caixa, mut fila) = mpsc::channel::<u32>(2);
        socios.insert(nome, caixa);
        if devagar {
            parados.push(fila);
            continue;
        }
        leitores.push(tokio::spawn(async move {
            let mut vistas = Vec::new();
            while let Some(aviso) = fila.recv().await {
                vistas.push(aviso);
            }
            (nome, vistas)
        }));
    }

    for aviso in 1..=4 {
        let mut cheios = Vec::new();
        for (nome, caixa) in &socios {
            if let Err(TrySendError::Full(_)) = caixa.try_send(aviso) {
                cheios.push(*nome);
            }
        }
        for nome in cheios {
            socios.remove(nome);
            println!("aviso {aviso}: {nome} saiu, caixa cheia");
        }
        tokio::task::yield_now().await;
    }

    drop(socios);
    for leitor in leitores {
        let (nome, vistas) = leitor.await.unwrap();
        println!("{nome} viu {vistas:?}");
    }
}
```

```output
aviso 3: caio saiu, caixa cheia
ana viu [1, 2, 3, 4]
duda viu [1, 2, 3, 4]
```

```notes
10 = "Cada membro tem uma caixa com espaço para dois avisos."
13 = "Esta fila nunca é lida: o cliente travou."
28 = "`try_send` não espera: com a caixa cheia, devolve `Full`."
33 = "A sala tira o membro lento, e a difusão segue."
36 = "Cede a vez, para os leitores esvaziarem as caixas."
```

## sino_atrasado.rs

```rust
use tokio::sync::broadcast::{self, error::RecvError};

#[tokio::main]
async fn main() {
    let (sino, mut ouvinte) = broadcast::channel(2);
    for toque in 1..=5 {
        sino.send(toque).unwrap();
    }
    drop(sino);
    loop {
        match ouvinte.recv().await {
            Ok(toque) => println!("toque {toque}"),
            Err(RecvError::Lagged(perdidos)) => println!("perdi {perdidos} toques"),
            Err(RecvError::Closed) => break,
        }
    }
}
```

```output
perdi 3 toques
toque 4
toque 5
```

```notes
5 = "O canal guarda só as duas últimas mensagens."
13 = "`Lagged` diz quantas mensagens o ouvinte perdeu."
```

## incidente-sala.log

{{quiz:c2-incident-1}}

# `tracing`: spans, campos, níveis e nada de segredo

- Um evento é uma linha de log com nível e campos, e um span é um contexto que vale por um trecho do código.
- `%` grava um campo com `Display`, e `?` com `Debug`.
- Cookie, token e senha nunca vão para um campo.

## ideia.md

```md
# `tracing`: spans, campos, níveis e nada de segredo
- Um evento do `tracing` é uma linha de log: `info!`, `warn!` e `debug!` dão o nível, e `campo = valor` vira dado que se filtra e se busca. Um nome sozinho, como `pendentes`, usa a variável de mesmo nome.
- Um span é um contexto que cobre um trecho do código, e todo evento emitido com ele aberto herda os seus campos. O primeiro exemplo abre o span `conexao` com `id` e `sala`, e as três linhas os mostram.
- Os níveis, do mais grave ao mais barulhento: `error`, `warn`, `info`, `debug`, `trace`. O subscriber escolhe o mínimo: com `INFO`, a linha de `debug!` não sai.
- O subscriber escolhe o formato e o destino. O exemplo usa `tracing_subscriber::fmt()` sem hora e sem cor, para a saída ser igual a cada rodada.
- Um campo leva `%` para usar `Display` e `?` para usar `Debug`. É por aí que um segredo escapa: o que o `Debug` imprime vai para arquivo, painel e cópia de segurança. Cookie de sessão, token e senha nunca vão para um campo, nem em `debug`.
- Para um valor sensível, use um tipo cujo `Debug` escreve `[oculto]`, como no segundo exemplo. O valor segue usável, e o log não o mostra.
- Veja no Lambdaria: `init_logging` em `crates/server/src/main.rs` limita a `info` o nível da biblioteca de WebSocket, que imprime o conteúdo dos quadros em `debug`.
- Veja o Rust Book, cap. 17.
```

## registro_com_span.rs

```rust
use tracing::{Level, debug, info, info_span, warn};

fn main() {
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .with_ansi(false)
        .without_time()
        .with_target(false)
        .init();

    let conexao = info_span!("conexao", id = 7, sala = "praca");
    let _dentro = conexao.enter();
    info!("entrou");
    debug!("so aparece com nivel debug");
    let pendentes = 3;
    warn!(pendentes, "fila quase cheia");
    let motivo = "limite";
    info!(%motivo, saiu = true, "encerrada");
}
```

```output
 INFO conexao{id=7 sala="praca"}: entrou
 WARN conexao{id=7 sala="praca"}: fila quase cheia pendentes=3
 INFO conexao{id=7 sala="praca"}: encerrada motivo=limite saiu=true
```

```notes
5 = "Só eventos `INFO` ou mais graves saem."
11 = "O span `conexao` carrega `id` e `sala`."
12 = "Enquanto `_dentro` vive, o span está aberto."
14 = "Abaixo do nível mínimo: esta linha não sai."
16 = "`pendentes` sozinho usa a variável de mesmo nome como campo."
18 = "`%` grava o campo com `Display`."
```

## segredo_oculto.rs

```rust
use std::fmt;

struct Segredo(String);

impl fmt::Debug for Segredo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[oculto]")
    }
}

struct Pedido {
    caminho: &'static str,
    cookie: Segredo,
}

fn main() {
    tracing_subscriber::fmt()
        .with_ansi(false)
        .without_time()
        .with_target(false)
        .init();

    let pedido = Pedido {
        caminho: "/ws",
        cookie: Segredo(String::from("sessao=exemplo-nao-real")),
    };
    tracing::info!(caminho = pedido.caminho, cookie = ?pedido.cookie, "pedido recebido");
    println!("tamanho do cookie: {}", pedido.cookie.0.len());
}
```

```output
 INFO pedido recebido caminho="/ws" cookie=[oculto]
tamanho do cookie: 23
```

```notes
5 = "O `Debug` deste tipo nunca mostra o conteúdo."
27 = "`?` usa o `Debug`, então o log mostra só `[oculto]`."
28 = "O valor continua inteiro e usável no código."
```

## armadilha.rs

{{quiz:c3-trap-1}}

# Limites por conexão: tamanho e taxa

- Todo limite vale por conexão, para um cliente não gastar a memória e o tempo dos outros.
- O limite de tamanho age enquanto a mensagem é lida, antes de guardá-la inteira.
- Um balde de fichas limita a taxa, e quem fica acima do limite por muito tempo é desconectado.

## ideia.md

```md
# Limites por conexão: tamanho e taxa
- Um cliente pode mandar uma mensagem enorme ou milhares por segundo. Sem limites, uma conexão custa memória e processador a todos. Cada conexão leva os seus limites, e o servidor decide o que fazer ao ultrapassá-los.
- O limite de tamanho vale antes de a mensagem ser guardada inteira. O primeiro exemplo envolve a entrada em `take(MAXIMO + 1)`: o leitor nunca lê mais que isso, e um byte além do limite basta para recusar. Ler tudo e medir depois já gastou a memória. Na biblioteca de WebSocket, esse é o papel de `max_message_size`.
- Para a taxa, um balde de fichas: guarda até `maximo` fichas, ganha `por_tique` a cada tique, e cada mensagem gasta uma. Sem ficha, a mensagem é descartada. O balde cheio permite uma rajada curta e mantém o ritmo médio sob controle. No segundo exemplo, o relógio é um contador de tiques passado como argumento, então a saída é sempre a mesma e o teste não precisa esperar.
- Descartar em silêncio basta para um deslize. Uma conexão que fica acima do limite por muito tempo é abuso, e o servidor a fecha.
- Os limites são regra do servidor: o cliente pode ser qualquer programa, então não conte com ele para respeitar nada.
- Veja no Lambdaria: `RateLimit` em `crates/server/src/limit.rs` é um balde de fichas cujo `check` recebe o instante como argumento e devolve `Allow`, `Drop` ou `Close`. `Flood` conta há quanto tempo a conexão está acima do limite.
- Veja o Rust Book, cap. 17.
```

## tamanho_maximo.rs

```rust
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};

const MAXIMO: usize = 8;

async fn ler(entrada: &[u8]) -> Result<String, String> {
    let mut leitor = BufReader::new(entrada.take(MAXIMO as u64 + 1));
    let mut bruto = Vec::new();
    leitor.read_until(b'\n', &mut bruto).await.unwrap();
    if bruto.len() > MAXIMO {
        return Err(format!("passou de {MAXIMO} bytes"));
    }
    Ok(String::from_utf8_lossy(&bruto).trim_end().to_string())
}

#[tokio::main]
async fn main() {
    for quadro in [&b"oi\n"[..], &b"andar\n"[..], &b"muito longa e sem fim"[..]] {
        println!("{:?}", ler(quadro).await);
    }
}
```

```output
Ok("oi")
Ok("andar")
Err("passou de 8 bytes")
```

```notes
3 = "O limite: oito bytes por mensagem."
6 = "`take` corta a leitura em um byte além do limite."
9 = "Passou do limite: recusa sem ler o resto."
17 = "O terceiro quadro não tem fim, e a leitura para no limite."
```

## balde_de_fichas.rs

```rust
struct Balde {
    fichas: u32,
    maximo: u32,
    por_tique: u32,
    ultimo: u32,
}

impl Balde {
    fn novo(maximo: u32, por_tique: u32) -> Balde {
        Balde { fichas: maximo, maximo, por_tique, ultimo: 0 }
    }

    fn passa(&mut self, tique: u32) -> bool {
        let novas = (tique - self.ultimo) * self.por_tique;
        self.fichas = (self.fichas + novas).min(self.maximo);
        self.ultimo = tique;
        if self.fichas == 0 {
            return false;
        }
        self.fichas -= 1;
        true
    }
}

fn main() {
    let mut balde = Balde::novo(2, 1);
    for tique in [0, 0, 0, 1, 1, 5] {
        let veredito = if balde.passa(tique) { "passa" } else { "descarta" };
        println!("tique {tique}: {veredito}");
    }
}
```

```output
tique 0: passa
tique 0: passa
tique 0: descarta
tique 1: passa
tique 1: descarta
tique 5: passa
```

```notes
13 = "`tique` é um número passado como argumento, não um relógio."
15 = "Ganha fichas pelo tempo que passou, sem passar do máximo."
17 = "Sem ficha, a mensagem é descartada."
26 = "O balde começa cheio, com duas fichas."
```

# Extra: desligamento gracioso que drena conexões

- Um desligamento gracioso fecha a porta, deixa as conexões abertas terminarem e só então sai.
- Um `watch` avisa cada conexão, e um `JoinSet` diz quando todas acabaram.
- Esperar sem limite é arriscado, então um prazo de graça cancela o que sobrar.

## ideia.md

```md
# Extra: desligamento gracioso que drena conexões
- Desligar o servidor com conexões abertas corta as mensagens em curso. Um desligamento gracioso primeiro fecha a porta, sem aceitar conexões novas. Depois drena: deixa as conexões abertas terminarem o que estão enviando, e só então sai.
- O sinal de parada vem do sistema, com Ctrl-C ou SIGTERM, e chega a cada conexão por um `watch`, como no mestre de async. Cada conexão põe `changed()` num `select!` ao lado do trabalho. Ao receber o sinal, ela termina a mensagem em curso, manda o quadro de fechamento e retorna.
- Para saber quando todas acabaram, guarde as tarefas num `JoinSet` e chame `join_next()` até esvaziar. O primeiro exemplo fecha a porta com três conexões abertas e mostra o fim de cada uma. A saída é ordenada, porque a ordem em que terminam não é fixa.
- Esperar sem limite é arriscado: uma conexão presa, de um cliente que não responde ao fechamento, seguraria o desligamento para sempre. Dê um prazo de graça com `timeout`. Se estourar, `abort_all()` cancela o que sobrou, como no segundo exemplo. Quem é abortado perde a mensagem em curso, então o prazo deve ser maior que o tempo normal de uma mensagem e menor que o limite do orquestrador, que depois de um tempo manda `SIGKILL`.
- A ordem importa: parar de aceitar, avisar as conexões, esperar com prazo, abortar o resto e sair.
- Veja no Lambdaria: `main` em `crates/server/src/main.rs` chama `with_graceful_shutdown(shutdown_signal())` no `axum::serve`, e `shutdown_signal` completa com Ctrl-C ou SIGTERM. Isso fecha a porta e espera as requisições em curso. Avisar cada conexão WebSocket, com o desenho deste capítulo, é o passo seguinte.
- Veja o Rust Book, cap. 17.
```

## esvaziar_porta.rs

```rust
use std::time::Duration;
use tokio::sync::watch;
use tokio::task::JoinSet;
use tokio::time::sleep;

async fn conexao(id: u32, mut fechar: watch::Receiver<bool>) -> String {
    // cada volta e uma mensagem em curso
    loop {
        tokio::select! {
            _ = sleep(Duration::from_millis(15)) => {}
            _ = fechar.changed() => break,
        }
    }
    sleep(Duration::from_millis(10 * u64::from(id))).await;
    format!("conexao {id} terminou o envio")
}

#[tokio::main]
async fn main() {
    let (fechar_tx, fechar_rx) = watch::channel(false);
    let mut conexoes = JoinSet::new();
    for id in 1..=3 {
        conexoes.spawn(conexao(id, fechar_rx.clone()));
    }
    sleep(Duration::from_millis(50)).await;
    println!("porta fechada");
    fechar_tx.send(true).unwrap();
    let mut finais = Vec::new();
    while let Some(fim) = conexoes.join_next().await {
        finais.push(fim.unwrap());
    }
    finais.sort();
    for fim in finais {
        println!("{fim}");
    }
}
```

```output
porta fechada
conexao 1 terminou o envio
conexao 2 terminou o envio
conexao 3 terminou o envio
```

```notes
6 = "Cada conexão recebe o seu receptor do sinal."
11 = "O sinal de fechar vence a espera e tira a conexão do laço."
14 = "Termina a mensagem em curso antes de retornar. Cada conexão leva um tempo diferente."
21 = "O `JoinSet` guarda as tarefas e diz quando todas acabaram."
26 = "A porta fecha aqui: nenhuma conexão nova depois disto."
29 = "`join_next` devolve cada tarefa que termina, até o conjunto esvaziar."
```

## prazo_de_graca.rs

```rust
use std::future::pending;
use std::time::Duration;
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

#[tokio::main]
async fn main() {
    let mut conexoes = JoinSet::new();
    conexoes.spawn(async {
        sleep(Duration::from_millis(20)).await;
        "rapida"
    });
    conexoes.spawn(async {
        pending::<()>().await;
        "presa"
    });

    let graca = Duration::from_millis(150);
    let acabou = timeout(graca, async {
        while let Some(nome) = conexoes.join_next().await {
            println!("{} saiu sozinha", nome.unwrap());
        }
    })
    .await;
    if acabou.is_err() {
        println!("prazo estourou, sobraram {}", conexoes.len());
        conexoes.abort_all();
    }
    while conexoes.join_next().await.is_some() {}
    println!("porta vazia: {}", conexoes.is_empty());
}
```

```output
rapida saiu sozinha
prazo estourou, sobraram 1
porta vazia: true
```

```notes
14 = "Esta conexão nunca termina sozinha."
18 = "O prazo de graça: 150 ms para tudo se esvaziar."
19 = "`timeout` dá `Err` se a drenagem passar do prazo."
26 = "Sobrou uma conexão presa."
27 = "`abort_all` cancela o que restou."
```

## incidente-cotacoes.log

{{quiz:c5-incident-1}}

## incidente-leilao.log

{{quiz:c5-incident-2}}
