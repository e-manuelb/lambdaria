+++
title = "Async na prática"
npc = "Mestre Tomás Quintela"
hello = [
  "Bem-vindo à Capitania do Porto. Todo navio espera a sua vez no cais, nenhum capitão espera para sempre, e quando o porto fecha, cada um é avisado e solta as cordas com calma.",
  "Hoje você aprende como tarefas compartilham dados, por que um future precisa ser Send, como pôr um limite numa espera e como parar uma frota inteira sem perder trabalho.",
]
after = "Bem atracado. Os locks foram curtos, toda espera teve um limite, e o porto fechou sem nenhum navio descarregado pela metade."

[techniques.pick-the-mutex-by-await]
name = "Escolha o mutex pelo `.await`"
desc = "Use um mutex do `std` quando o lock é curto e nada espera com `await` enquanto ele está preso. Use `tokio::sync::Mutex` só quando o guard precisa viver através de um `.await`."

[techniques.keep-futures-send]
name = "Mantenha os futures lançados `Send`"
desc = "Uma tarefa lançada pode trocar de thread num `.await`, então tudo que está vivo através dele precisa ser `Send`. Termine o escopo de um `Rc` ou de um guard do `std` antes de esperar."

[techniques.bound-every-wait]
name = "Ponha limite em toda espera"
desc = "Envolva a espera por um par lento em `timeout` e trate o `Err` como um resultado normal. Para parar tarefas, mande um sinal com `watch` ou `broadcast` e espere os handles delas."
+++

# Estado compartilhado entre tarefas: dois mutexes

- Tarefas compartilham estado com `Arc<Mutex<T>>`, como as threads.
- Um `std::sync::Mutex` serve para um lock curto que nunca é segurado através de um `.await`.
- Um `tokio::sync::Mutex` pode ser segurado através de um `.await`, e esperar por ele não bloqueia a thread.

## ideia.md

```md
# Estado compartilhado entre tarefas: dois mutexes
- Tarefas lançadas podem rodar em várias threads, então o dado compartilhado precisa de `Arc` e de um lock, como com threads.
- O primeiro exemplo compartilha um contador entre quatro tarefas com `Arc<std::sync::Mutex<u32>>`. Cada lock dura um comando.
- Um mutex do `std` bloqueia a thread enquanto espera. Isso custa pouco quando quem segura solta rápido, e é a escolha mais barata.
- O problema começa quando uma tarefa mantém o lock por cima de um `.await`: ela fica estacionada com o guard vivo, e qualquer tarefa que chame `lock()` bloqueia a sua thread até o guard sumir.
- `tokio::sync::Mutex` serve a esse caso. `lock().await` estaciona a tarefa em vez da thread, e o guard dele pode viver através de um `.await`, como no segundo exemplo.
- Ele é mais lento e não tem envenenamento, então use-o só quando o guard precisa atravessar um `.await`. Muitas vezes dá para encurtar a parte travada.
- Veja no Lambdaria: `Rooms` em `crates/server/src/rooms.rs` guarda praças e assentos em dois mutexes do `std`, e `ChatBuckets` em `crates/server/src/limit.rs` guarda o seu mapa num terceiro. Todos são travados dentro de funções comuns, então nenhum guard atravessa um `.await`.
- Veja o Rust Book, cap. 16 e 17.
```

## contagem_comum.rs

```rust
use std::sync::{Arc, Mutex};

#[tokio::main]
async fn main() {
    let contagem = Arc::new(Mutex::new(0u32));
    let mut tarefas = Vec::new();
    for _ in 0..4 {
        let contagem = Arc::clone(&contagem);
        tarefas.push(tokio::spawn(async move {
            for _ in 0..250 {
                *contagem.lock().unwrap() += 1;
            }
        }));
    }
    for tarefa in tarefas {
        tarefa.await.unwrap();
    }
    println!("total: {}", contagem.lock().unwrap());
}
```

```output
total: 1000
```

```notes
5 = "`Arc` compartilha o mutex entre as tarefas, e `Mutex` deixa uma tarefa por vez mudar o número."
11 = "O guard vive só durante este comando, então nenhuma tarefa segura o lock por muito tempo."
18 = "Todas as tarefas acabaram, e o total é exato."
```

## livro_async.rs

```rust
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tokio::time::sleep;

async fn lancar(livro: Arc<Mutex<Vec<String>>>, item: &'static str) {
    let mut folha = livro.lock().await;
    sleep(Duration::from_millis(20)).await;
    folha.push(item.to_string());
}

#[tokio::main]
async fn main() {
    let livro = Arc::new(Mutex::new(Vec::new()));
    let a = tokio::spawn(lancar(Arc::clone(&livro), "sal"));
    let b = tokio::spawn(lancar(Arc::clone(&livro), "rum"));
    a.await.unwrap();
    b.await.unwrap();
    let mut folha = livro.lock().await;
    folha.sort();
    println!("{folha:?}");
}
```

```output
["rum", "sal"]
```

```notes
3 = "Este é o mutex do Tokio, não o do `std`."
7 = "`lock().await` estaciona a tarefa enquanto espera. Não bloqueia a thread."
8 = "O guard continua vivo através deste `.await`, o que um guard do `std` não deve fazer."
20 = "A ordem dos dois lançamentos não é fixa, então o resultado é ordenado antes de aparecer."
```

# Futures `Send` e valores através de `.await`

- `tokio::spawn` exige um future `Send`, porque uma tarefa pode mudar de thread.
- Um future só é `Send` se todo valor vivo através de um `.await` for `Send`.
- Um `Rc` ou um guard do `std` não é `Send`, então termine o escopo dele antes do `.await`.

## ideia.md

```md
# Futures `Send` e valores através de `.await`
- Num runtime com várias threads, uma tarefa pode pausar numa thread e voltar em outra. Por isso `tokio::spawn` pede `Future + Send + 'static`.
- O future de um bloco `async` guarda toda variável ainda viva num `.await`. Se uma não for `Send`, o future inteiro não é.
- O primeiro exemplo dá a uma função com a exigência de `spawn` um bloco `async` que guarda um `Rc` através de um `.await`. O erro nomeia o valor e o `.await`.
- Só contam os valores vivos através do `.await`. No segundo exemplo o `Rc` termina num bloco interno, antes do `.await`, e o future volta a ser `Send`. Um bloco termina um escopo com certeza. `Arc` é a versão `Send` do `Rc`.
- `std::sync::MutexGuard` também não é `Send`, então uma tarefa lançada que segura um guard através de um `.await` é rejeitada na compilação, o que é o caso bom.
- Um future que não é lançado, como os ramos de `join!`, não passa pela checagem de `Send`. O código compila, e um guard segurado através de um `.await` pode congelar o programa: um future fica estacionado com o lock, outro bloqueia a thread em `lock()`, e não sobra ninguém para rodar o primeiro.
- Regra: trave, mude, descarte o guard, então espere.
- Veja o Rust Book, cap. 16 e 17.
```

## rc_atraves_await.rs

```rust
use std::future::Future;
use std::rc::Rc;
use std::time::Duration;

// Mesma exigencia de `tokio::spawn`.
fn lancar_igual<F: Future + Send + 'static>(_servico: F) {}

fn main() {
    lancar_igual(async {
        let aviso = Rc::new(String::from("mare baixa"));
        tokio::time::sleep(Duration::from_millis(10)).await;
        println!("{aviso}");
    });
}
```

```output
error: future cannot be sent between threads safely
  --> rc_atraves_await.rs:9:5
   |
 9 | /     lancar_igual(async {
10 | |         let aviso = Rc::new(String::from("mare baixa"));
11 | |         tokio::time::sleep(Duration::from_millis(10)).await;
12 | |         println!("{aviso}");
13 | |     });
   | |______^ future created by async block is not `Send`
   |
   = help: within `{async block@rc_atraves_await.rs:9:18: 9:23}`, the trait `Send` is not implemented for `Rc<String>`
note: future is not `Send` as this value is used across an await
  --> rc_atraves_await.rs:11:55
   |
10 |         let aviso = Rc::new(String::from("mare baixa"));
   |             ----- has type `Rc<String>` which is not `Send`
11 |         tokio::time::sleep(Duration::from_millis(10)).await;
   |                                                       ^^^^^ await occurs here, with `aviso` maybe used later
note: required by a bound in `lancar_igual`
  --> rc_atraves_await.rs:6:29
   |
 6 | fn lancar_igual<F: Future + Send + 'static>(_servico: F) {}
   |                             ^^^^ required by this bound in `lancar_igual`

error: could not compile `rc_atraves_await` (bin "rc_atraves_await") due to 1 previous error
```

```notes
6 = "Uma função com a mesma exigência de `tokio::spawn`: o future precisa ser `Send`."
10 = "`Rc` não é `Send`, e ainda está vivo no `.await` logo abaixo."
```

## escopo_curto.rs

```rust
use std::rc::Rc;
use std::time::Duration;

#[tokio::main]
async fn main() {
    let tarefa = tokio::spawn(async {
        let tamanho = {
            let aviso = Rc::new(String::from("mare baixa"));
            aviso.len()
        };
        tokio::time::sleep(Duration::from_millis(10)).await;
        println!("aviso tinha {tamanho} bytes");
    });
    tarefa.await.unwrap();
}
```

```output
aviso tinha 10 bytes
```

```notes
7 = "O `Rc` vive só dentro deste bloco interno."
10 = "O bloco termina aqui, então o `Rc` já sumiu."
11 = "Nenhum valor que não seja `Send` atravessa este `.await`, então `spawn` aceita o future."
```

## armadilha.rs

{{quiz:c2-trap-1}}

# Timeouts e cancelamento

- `timeout(limite, future)` devolve `Err(Elapsed)` se o future não terminar a tempo.
- Cancelar um future é descartá-lo: ele para no último `.await`.
- Toda chamada a um par lento precisa de um limite, ou as tarefas à espera se acumulam.

## ideia.md

```md
# Timeouts e cancelamento
- `tokio::time::timeout` envolve um future. Devolve `Ok(valor)` se o future termina a tempo e `Err(Elapsed)` se não. O primeiro exemplo mostra os dois.
- Quando o tempo acaba, o future interno é descartado. O corpo dele não passa do último `.await`, e os valores locais são descartados, então o `Drop` deles roda. No segundo exemplo a linha depois da espera nunca imprime, enquanto a marca imprime.
- Assim, o código depois de um `.await` pode nunca rodar. O trabalho que precisa acontecer de qualquer jeito fica num `Drop`.
- Uma chamada a um serviço de rede ou a qualquer par pode travar. Sem limite, a tarefa espera tanto quanto o par, e as tarefas à espera se acumulam, cada uma segurando memória.
- Escolha o limite pelo que quem chamou pode esperar, e trate o `Err` como resultado normal: responda com um erro. Não use `unwrap` nele.
- Descartar um `JoinHandle` só solta a tarefa; para pará-la, chame `abort()`.
- Veja o Rust Book, cap. 17.
```

## desistir_tarde.rs

```rust
use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn tabua_de_mares() -> &'static str {
    sleep(Duration::from_millis(300)).await;
    "preamar ao meio-dia"
}

#[tokio::main]
async fn main() {
    match timeout(Duration::from_millis(50), tabua_de_mares()).await {
        Ok(texto) => println!("veio: {texto}"),
        Err(passou) => println!("desisti: {passou}"),
    }
    let paciente = timeout(Duration::from_millis(600), tabua_de_mares()).await;
    println!("{paciente:?}");
}
```

```output
desisti: deadline has elapsed
Ok("preamar ao meio-dia")
```

```notes
11 = "`timeout` envolve o future. Depois de 50 ms ele desiste e devolve `Err`."
13 = "O `Err` traz um valor `Elapsed`."
15 = "Um limite maior deixa o future terminar, e `Ok` traz a resposta."
```

## descarte_cancela.rs

```rust
use std::time::Duration;
use tokio::time::{sleep, timeout};

struct Marca(&'static str);

impl Drop for Marca {
    fn drop(&mut self) {
        println!("{} descartada", self.0);
    }
}

async fn copiar_carta() {
    let _marca = Marca("copia da carta");
    println!("copia iniciada");
    sleep(Duration::from_millis(300)).await;
    println!("copia terminada");
}

#[tokio::main]
async fn main() {
    let resultado = timeout(Duration::from_millis(50), copiar_carta()).await;
    println!("estourou o prazo: {}", resultado.is_err());
}
```

```output
copia iniciada
copia da carta descartada
estourou o prazo: true
```

```notes
15 = "A cópia é cancelada enquanto espera aqui."
16 = "Esta linha nunca roda. O future foi descartado no `.await` acima."
```

## incidente-cotacao.log

{{quiz:c3-incident-1}}

# Encerramento limpo com `watch` e `broadcast`

- Um encerramento é um sinal que cada tarefa escuta ao lado do trabalho normal.
- `watch` guarda o último valor, e `broadcast` entrega cada mensagem a todos os receptores.
- As tarefas que recebem o sinal terminam o que começaram e retornam, e o `main` espera os handles delas.

## ideia.md

```md
# Encerramento limpo com `watch` e `broadcast`
- Matar o programa para as tarefas pela metade. Um encerramento limpo avisa as tarefas para terminar, e depois espera por elas.
- O padrão: crie um canal, dê um receptor a cada tarefa e ponha o receptor num `select!` ao lado do trabalho. Quando o sinal chega, a tarefa sai do laço, arruma o que precisa e retorna.
- `watch` guarda um só valor, sempre o último. `changed().await` completa quando o remetente escreve. No primeiro exemplo a flag vai de `false` para `true`, e cada tarefa tem o seu receptor, vindo de `clone`. `borrow()` lê o último valor.
- `broadcast` envia cada mensagem a todos os receptores, e o tipo da mensagem precisa ser `Clone`. Um receptor criado depois de uma mensagem enviada não a vê, então assine antes. `send` devolve a quantos receptores chegou. Use-o quando o sinal leva um dado, como um motivo.
- Depois, o `main` precisa esperar: espere cada `JoinHandle`, ou o processo pode sair antes de as tarefas arrumarem tudo.
- Uma tarefa também termina quando o canal dela fecha: quando todo remetente é descartado, `recv` avisa, como no mestre dos canais.
- Veja no Lambdaria: quando uma praça esvazia, `Rooms` em `crates/server/src/rooms.rs` lança uma tarefa que dorme pelo tempo de vida e depois chama `drop_if_still_empty`. Descartar o remetente da caixa de entrada de uma sala é o que termina a tarefa dela.
- Veja o Rust Book, cap. 17.
```

## watch_fechar.rs

```rust
use std::time::Duration;
use tokio::sync::watch;
use tokio::time::sleep;

async fn operario(nome: &'static str, mut parar: watch::Receiver<bool>) -> &'static str {
    loop {
        tokio::select! {
            _ = sleep(Duration::from_millis(20)) => {}
            _ = parar.changed() => return nome,
        }
    }
}

#[tokio::main]
async fn main() {
    let (parar_tx, parar_rx) = watch::channel(false);
    let mut tarefas = Vec::new();
    for nome in ["docas", "mercado", "farol"] {
        tarefas.push(tokio::spawn(operario(nome, parar_rx.clone())));
    }
    sleep(Duration::from_millis(100)).await;
    println!("hora de fechar");
    parar_tx.send(true).unwrap();
    for tarefa in tarefas {
        println!("{} parou", tarefa.await.unwrap());
    }
}
```

```output
hora de fechar
docas parou
mercado parou
farol parou
```

```notes
5 = "Cada operário recebe o seu próprio `watch::Receiver`."
9 = "`changed()` completa quando o remetente escreve um valor, e o operário retorna."
19 = "`clone` dá a cada tarefa um receptor do mesmo canal."
23 = "Um único envio alcança os três operários."
```

## sino_geral.rs

```rust
use tokio::sync::broadcast;

async fn guarda(id: u32, mut sino: broadcast::Receiver<&'static str>) -> String {
    let motivo = sino.recv().await.unwrap();
    format!("guarda {id} ouviu: {motivo}")
}

#[tokio::main]
async fn main() {
    let (sino, _) = broadcast::channel(4);
    let mut tarefas = Vec::new();
    for id in 1..=3 {
        tarefas.push(tokio::spawn(guarda(id, sino.subscribe())));
    }
    let ouviram = sino.send("tempestade vindo").unwrap();
    println!("tocou para {ouviram} guardas");
    for tarefa in tarefas {
        println!("{}", tarefa.await.unwrap());
    }
}
```

```output
tocou para 3 guardas
guarda 1 ouviu: tempestade vindo
guarda 2 ouviu: tempestade vindo
guarda 3 ouviu: tempestade vindo
```

```notes
13 = "`subscribe` roda antes do sinal, então cada guarda vai vê-lo."
15 = "`send` devolve a quantos receptores a mensagem chegou."
```

# Extra: streams

- Um stream é uma sequência async: você espera o próximo item até não sobrar nenhum.
- A trait `Stream` mora em crates que este curso não usa, e `recv().await` tem a mesma forma.
- `interval` dá um ritmo firme que não se desvia.

## ideia.md

```md
# Extra: streams
- Um iterador dá o próximo item na hora. Um stream dá um future para o próximo item: você o espera e recebe `Some(item)`, ou `None` quando o stream acaba.
- A trait `Stream` e os seus auxiliares, como `map` e `filter`, vêm dos crates `futures` e `tokio-stream`. O runner deste curso não tem nenhum dos dois, então os exemplos usam o que o Tokio dá sozinho.
- O receptor de um canal é a fonte mais comum. `while let Some(x) = rx.recv().await` lê itens até todo remetente ser descartado, como faz o primeiro exemplo.
- Um canal limitado dá contrapressão de graça: quando o leitor é lento, o produtor espera em `send`.
- `tokio::time::interval` é um timer que dispara num ritmo firme. `tick().await` completa uma vez por período, e o primeiro tique é imediato. Os tiques são planejados a partir do início, então o ritmo não se desvia quando o corpo do laço demora.
- Para combinar uma fonte com um sinal de encerramento ou com um limite, ponha o `recv()` ou o `tick()` dela num `select!`, como no capítulo anterior.
- Veja o Rust Book, cap. 17.
```

## fluxo_recv.rs

```rust
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(2);
    tokio::spawn(async move {
        for leitura in [12, 15, 19, 14] {
            tx.send(leitura).await.unwrap();
            sleep(Duration::from_millis(10)).await;
        }
    });
    let mut soma = 0;
    while let Some(leitura) = rx.recv().await {
        println!("leitura {leitura}");
        soma += leitura;
    }
    println!("fluxo acabou, soma {soma}");
}
```

```output
leitura 12
leitura 15
leitura 19
leitura 14
fluxo acabou, soma 60
```

```notes
15 = "`recv().await` dá o próximo item, e `None` quando todos os remetentes foram descartados."
19 = "O laço terminou sozinho, pois o remetente sumiu junto com a sua tarefa."
```

## pulso_firme.rs

```rust
use std::time::Duration;
use tokio::time::interval;

#[tokio::main]
async fn main() {
    let mut pulso = interval(Duration::from_millis(40));
    let mut conta = 0;
    while conta < 3 {
        pulso.tick().await;
        conta += 1;
        println!("pulso {conta}");
    }
}
```

```output
pulso 1
pulso 2
pulso 3
```

```notes
6 = "Um timer que dispara a cada 40 ms."
9 = "O primeiro tique vem na hora, e os seguintes seguem o ritmo."
```

## incidente-desligamento.log

{{quiz:c5-incident-2}}

## incidente-pedidos.log

{{quiz:c5-incident-1}}
