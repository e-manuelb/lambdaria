+++
title = "Async e await"
npc = "Mestra Irene Bandeira"
hello = [
  "Bem-vindo à Torre dos Sinais. Aqui nenhum trabalho começa até alguém erguer a sua bandeira, e uma só guardiã vigia muitos lampiões sem sair da cadeira.",
  "Hoje você aprende o que é um future, como um runtime o conduz, como rodar vários trabalhos juntos e por que uma chamada que bloqueia a thread apaga a torre inteira.",
]
after = "Bem sinalizado. Cada future foi esperado, nenhuma thread ficou presa à toa, e a torre continuou acesa."

[techniques.futures-are-lazy]
name = "Futures são preguiçosos"
desc = "Chamar uma `async fn` só monta um future. O corpo roda quando algo o espera com `await` ou quando um runtime o conduz, então um future que ninguém espera não faz trabalho nenhum."

[techniques.never-block-the-runtime]
name = "Nunca bloqueie o runtime"
desc = "Um runtime tem poucas threads, e uma chamada bloqueante prende uma delas. Use `tokio::time::sleep` e outras chamadas async, e mande o trabalho bloqueante inevitável para `spawn_blocking`."

[techniques.join-for-all-select-for-first]
name = "`join!` para todos, `select!` para o primeiro"
desc = "Use `join!` para rodar futures juntos e esperar por todos. Use `select!` para esperar o primeiro que ficar pronto e descartar o resto."
+++

# Futures preguiçosos e `async fn`

- Uma `async fn` devolve um future: um valor que descreve um trabalho e ainda não faz nada.
- Nada roda até que algo espere o future com `await`.
- O resultado da chamada é um `Future<Output = T>`, não um `T`.

## ideia.md

```md
# Futures preguiçosos e `async fn`
- Uma `async fn` não roda quando você a chama. Ela devolve um future, um valor que representa um trabalho ainda não feito. O corpo só começa quando algo conduz o future.
- `.await` é o jeito comum de conduzi-lo. Ele roda o future até haver um resultado e entrega esse resultado, então `pesar(4).await` tem o tipo que a função declara.
- Sem `.await`, a chamada é só um valor. Um future criado e descartado nunca roda uma linha do corpo, e o compilador avisa sobre um future deixado sem uso.
- Como um future é um valor, você pode criá-lo agora, guardá-lo numa variável e conduzi-lo depois. Nada acontece no meio, como o primeiro exemplo mostra ao imprimir em ordem.
- O tipo de `pesar(4)` é um tipo oculto que implementa `Future<Output = u32>`. Usá-lo onde se espera um `u32` é um erro, e o compilador sugere acrescentar `.await`.
- `async` é uma promessa sobre o tipo do resultado, não sobre threads. Chamar uma `async fn` não inicia thread nenhuma.
- Veja o Rust Book, cap. 17.
```

## chamada_preguicosa.rs

```rust
async fn pesar(saco: u32) -> u32 {
    println!("pesando o saco {saco}");
    saco * 3
}

#[tokio::main]
async fn main() {
    let pendente = pesar(4);
    println!("futuro criado");
    let quilos = pendente.await;
    println!("quilos: {quilos}");
}
```

```output
futuro criado
pesando o saco 4
quilos: 12
```

```notes
1 = "Chamar esta função monta um future. Nenhuma linha do corpo roda ainda."
6 = "`#[tokio::main]` é explicado no próximo capítulo. Aqui ele só permite usar `.await` no `main`."
8 = "`pendente` é um future, e `pesar` ainda não imprimiu nada."
10 = "`.await` roda o corpo agora. O resultado é um `u32` comum."
```

## sem_await.rs

```rust
async fn pesar(saco: u32) -> u32 {
    saco * 3
}

#[tokio::main]
async fn main() {
    let quilos: u32 = pesar(4);
    println!("quilos: {quilos}");
}
```

```output
error[E0308]: mismatched types
 --> sem_await.rs:7:23
  |
7 |     let quilos: u32 = pesar(4);
  |                 ---   ^^^^^^^^ expected `u32`, found future
  |                 |
  |                 expected due to this
  |
note: calling an async function returns a future
 --> sem_await.rs:7:23
  |
7 |     let quilos: u32 = pesar(4);
  |                       ^^^^^^^^
help: consider `await`ing on the `Future`
  |
7 |     let quilos: u32 = pesar(4).await;
  |                               ++++++

For more information about this error, try `rustc --explain E0308`.
error: could not compile `sem_await` (bin "sem_await") due to 1 previous error
```

```notes
7 = "`pesar(4)` é um future, não um `u32`. O compilador sugere `.await`."
```

## incidente-lembretes.log

{{quiz:c1-incident-1}}

# Um runtime, `#[tokio::main]` e `.await`

- Um future precisa de um runtime para conduzi-lo, e o runtime é uma biblioteca, não parte da linguagem.
- `#[tokio::main]` cria um runtime e roda o `main` nele.
- `.await` só funciona dentro de código async, e deixa a thread fazer outro trabalho enquanto espera.

## ideia.md

```md
# Um runtime, `#[tokio::main]` e `.await`
- A linguagem dá `async` e `.await`, mas não o motor que conduz os futures. Esse motor é um runtime, fornecido por uma biblioteca. O Tokio é o mais usado.
- Um runtime chama `poll` nos futures: pede a cada um que avance, e um future que não pode seguir diz "ainda não", para que a thread passe a outro. O capítulo 5 mostra esse laço à mão.
- `#[tokio::main]` é um atalho. Ele transforma `async fn main` num `main` comum que cria um runtime com `Builder` e chama `block_on` no seu código. O primeiro exemplo escreve isso à mão.
- `block_on` é a ponte do código comum para o código async: roda um future até o fim e devolve o resultado.
- `.await` só é permitido dentro de uma `async fn` ou de um bloco `async`. Numa função comum é um erro, como o segundo exemplo mostra.
- Enquanto um future espera num `.await`, a thread fica livre para rodar outras tarefas. Esse é o ganho: muitas esperas, poucas threads. Só funciona quando o future que espera devolve a thread.
- Veja no Lambdaria: o `main` de `crates/server/src/main.rs` é uma `async fn` marcada com `#[tokio::main]`. Ele lê a linha de comando e então espera `run()` para servir ou `run_import` para importar o conteúdo.
- Veja o Rust Book, cap. 17.
```

## runtime_propria.rs

```rust
use tokio::runtime::Builder;

async fn contar_caixas() -> u32 {
    12
}

fn main() {
    let runtime = Builder::new_current_thread().build().unwrap();
    let total = runtime.block_on(async {
        let primeira = contar_caixas().await;
        let segunda = contar_caixas().await;
        primeira + segunda
    });
    println!("total: {total}");
}
```

```output
total: 24
```

```notes
8 = "`Builder` cria um runtime com uma thread. `#[tokio::main]` faz isso por você."
9 = "`block_on` roda um future até o fim a partir de código comum e devolve o resultado."
10 = "`.await` é permitido aqui porque está dentro de um bloco `async`."
```

## await_fora.rs

```rust
async fn contar_caixas() -> u32 {
    12
}

fn main() {
    let total = contar_caixas().await;
    println!("total: {total}");
}
```

```output
error[E0728]: `await` is only allowed inside `async` functions and blocks
 --> await_fora.rs:6:33
  |
5 | fn main() {
  | --------- this is not `async`
6 |     let total = contar_caixas().await;
  |                                 ^^^^^ only allowed inside `async` functions and blocks

For more information about this error, try `rustc --explain E0728`.
error: could not compile `await_fora` (bin "await_fora") due to 1 previous error
```

```notes
6 = "`main` é uma função comum, então `.await` é um erro aqui."
```

## incidente-fotos.log

{{quiz:c2-incident-1}}

# `join!`, `spawn` e `select!`

- `join!` roda vários futures juntos e espera por todos.
- `spawn` começa uma tarefa própria e devolve um handle.
- `select!` espera o primeiro future que ficar pronto e descarta os outros.

## ideia.md

```md
# `join!`, `spawn` e `select!`
- Esperar dois futures um depois do outro faz com que rodem um depois do outro. Para sobrepor as esperas, entregue-os ao `join!`: ele conduz todos juntos e devolve os resultados na ordem em que você os escreveu.
- Os futures dele dividem uma só tarefa e se revezam numa thread: concorrência sem thread extra.
- `tokio::spawn` recebe um future e o inicia como uma tarefa independente. Devolve um `JoinHandle` na hora. Esperar o handle dá o resultado da tarefa, ou um `Err` se ela entrou em pânico.
- Uma tarefa lançada precisa ser dona do que usa, então escreva `async move`. Ela pode rodar em qualquer thread do runtime, então o que guarda precisa ser `Send`.
- Num runtime com uma só thread, uma tarefa lançada começa apenas quando a tarefa em execução espera. Com várias threads a ordem de impressão entre tarefas varia, então estes exemplos usam uma thread.
- `select!` espera vários futures e roda o ramo do primeiro que terminar. Os outros são descartados, e descartar um future o cancela onde estava.
- Veja no Lambdaria: o laço de `handle` em `crates/server/src/ws.rs` usa `select!` para esperar o primeiro entre um frame do cliente, uma mensagem da sala, uma novidade da conta e o prazo de ociosidade.
- Veja o Rust Book, cap. 17.
```

## juntas_tres.rs

```rust
use std::time::Duration;
use tokio::time::sleep;

async fn puxar(nome: &str, millis: u64, quilos: u32) -> u32 {
    sleep(Duration::from_millis(millis)).await;
    println!("{nome} puxado");
    quilos
}

#[tokio::main]
async fn main() {
    let (corda, vela, barril) = tokio::join!(puxar("corda", 60, 8), puxar("vela", 40, 5), puxar("barril", 20, 30));
    println!("quilos: {corda} {vela} {barril}");
}
```

```output
barril puxado
vela puxado
corda puxado
quilos: 8 5 30
```

```notes
5 = "A espera devolve a thread ao runtime, então as outras puxadas continuam."
12 = "`join!` conduz os três futures juntos e devolve os resultados na ordem escrita."
```

## tarefas_soltas.rs

```rust
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let mut alcas = Vec::new();
    for lampiao in 1..=3 {
        alcas.push(tokio::spawn(async move {
            println!("lampiao {lampiao} aceso");
            lampiao * 100
        }));
    }
    println!("todas lancadas");
    let mut total = 0;
    for alca in alcas {
        total += alca.await.unwrap();
    }
    println!("total: {total}");
}
```

```output
todas lancadas
lampiao 1 aceso
lampiao 2 aceso
lampiao 3 aceso
total: 600
```

```notes
5 = "`spawn` começa uma tarefa própria e devolve um handle na hora."
10 = "Nenhum lampião está aceso ainda. As tarefas só rodam quando `main` espera com `await`."
13 = "Esperar o handle dá o resultado da tarefa, ou um `Err` se ela entrou em pânico."
```

## primeira_a_chegar.rs

```rust
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let vencedora = tokio::select! {
        _ = sleep(Duration::from_millis(200)) => "balsa lenta",
        _ = sleep(Duration::from_millis(20)) => "balsa rapida",
    };
    println!("primeira: {vencedora}");
}
```

```output
primeira: balsa rapida
```

```notes
6 = "`select!` espera vários futures e roda o ramo do primeiro que ficar pronto."
7 = "Este ramo é descartado quando o outro vence, e a espera dele é cancelada."
```

# Bloqueio em async: `sleep` e `spawn_blocking`

- `std::thread::sleep` prende a thread, enquanto `tokio::time::sleep(..).await` a devolve.
- Num runtime com poucas threads, uma chamada bloqueante trava muitas tarefas.
- `spawn_blocking` leva o trabalho bloqueante para uma thread reservada a ele.

## ideia.md

```md
# Bloqueio em async: `sleep` e `spawn_blocking`
- Um runtime tem um conjunto pequeno de threads, muitas vezes uma por núcleo. Uma tarefa que não faz `.await` fica com a thread até retornar, e o runtime não consegue tomá-la de volta.
- `std::thread::sleep` bloqueia a thread. Dentro de uma tarefa, ela para a thread o tempo todo, e toda tarefa que espera por ela espera junto, embora nenhuma tenha feito algo errado.
- `tokio::time::sleep(..).await` não bloqueia. A tarefa fica estacionada, a thread roda outras tarefas, e a tarefa é acordada quando o tempo acaba. As duas chamadas parecem iguais e agem de modo bem diferente.
- A regra vale para toda chamada bloqueante: uma leitura síncrona de arquivo, um driver de banco bloqueante, um laço pesado. O compilador não avisa; a latência sobe para muitos pedidos ao mesmo tempo.
- Com várias threads, as outras tarefas seguem até todas ficarem bloqueadas. Com uma thread a parada é total, como no primeiro exemplo.
- Para o trabalho bloqueante que não dá para evitar, `tokio::task::spawn_blocking` roda um closure num conjunto separado de threads feito para isso, e devolve um handle que você espera com `.await`. As threads do runtime ficam livres.
- Um closure nesse conjunto não pode ser cancelado depois de começar, então use-o para trabalho que termina sozinho.
- Veja o Rust Book, cap. 17.
```

## relogio_travado.rs

```rust
use std::time::Duration;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let operario = tokio::spawn(async {
        std::thread::sleep(Duration::from_millis(100));
        println!("operario pronto");
    });
    let relogio = tokio::spawn(async {
        tokio::time::sleep(Duration::from_millis(10)).await;
        println!("tique");
    });
    operario.await.unwrap();
    relogio.await.unwrap();
}
```

```output
operario pronto
tique
```

```notes
6 = "Uma pausa bloqueante segura a única thread do runtime por 100 ms."
10 = "Este timer fica pronto em 10 ms, mas ninguém o consulta até a thread ficar livre."
```

## pool_bloqueante.rs

```rust
use std::time::Duration;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let operario = tokio::spawn(async {
        let relatorio = tokio::task::spawn_blocking(|| {
            std::thread::sleep(Duration::from_millis(100));
            "relatorio pronto"
        })
        .await
        .unwrap();
        println!("{relatorio}");
    });
    let relogio = tokio::spawn(async {
        tokio::time::sleep(Duration::from_millis(10)).await;
        println!("tique");
    });
    operario.await.unwrap();
    relogio.await.unwrap();
}
```

```output
tique
relatorio pronto
```

```notes
6 = "`spawn_blocking` roda o closure numa thread reservada a trabalho bloqueante."
10 = "`.await` espera por ele sem segurar a thread do runtime."
15 = "O tique agora vem primeiro, porque a thread do runtime ficou livre."
```

## armadilha.rs

{{quiz:c4-trap-1}}

# Extra: futures como máquinas de estado, e `Pin`

- Uma `async fn` vira uma máquina de estados: um valor que lembra onde parou.
- O runtime pede a um future que siga chamando `poll`, que responde `Ready` ou `Pending`.
- `Pin` impede que um future pausado mude de lugar na memória.

## ideia.md

```md
# Extra: futures como máquinas de estado, e `Pin`
- O compilador transforma cada `async fn` num tipo com um estado para cada `.await`, e campos para as variáveis vivas ao atravessá-lo. Chamar a função monta o primeiro estado e não roda nada.
- A trait `Future` tem um único método, `poll`. Ele trabalha até precisar esperar e então devolve `Poll::Pending`, ou termina e devolve `Poll::Ready(valor)`. `.await` é um laço em volta de `poll`.
- Antes de devolver `Pending`, um future precisa combinar como será acordado: guarda o `Waker` do seu `Context` e o chama quando pode seguir. O primeiro exemplo se acorda na hora. Sem acordar, a tarefa trava.
- Um future pausado pode guardar uma referência a uma variável dele mesmo, e movê-lo deixaria essa referência apontando para o lugar antigo. `Pin` promete que o valor não vai se mover, e por isso `poll` recebe `Pin<&mut Self>`. `.await` e `tokio::spawn` fixam por você, então você encontra `Pin` ao chamar `poll` à mão ou ao reusar um future num laço.
- `pin!` fixa um future na pilha, e `tokio::pin!` faz o mesmo para o `select!`. Consultar o mesmo future fixado por `&mut` o continua, enquanto um future criado dentro de um ramo recomeça a cada volta.
- Veja no Lambdaria: o laço de `handle` em `crates/server/src/ws.rs` cria o timer de ociosidade uma vez e o fixa com `tokio::pin!`, então cada volta do `select!` consulta o mesmo timer.
- Veja o Rust Book, cap. 17.
```

## contagem.rs

```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

struct Contagem {
    resta: u32,
    chamadas: u32,
}

impl Future for Contagem {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        self.chamadas += 1;
        if self.resta == 0 {
            Poll::Ready(self.chamadas)
        } else {
            self.resta -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

#[tokio::main]
async fn main() {
    let chamadas = Contagem { resta: 3, chamadas: 0 }.await;
    println!("pronta apos {chamadas} chamadas");
}
```

```output
pronta apos 4 chamadas
```

```notes
13 = "O runtime chama `poll` várias vezes. `Pin<&mut Self>` é um `&mut` que promete manter o valor no lugar."
19 = "Pede ao runtime que chame `poll` de novo logo."
```

## poll_na_mao.rs

```rust
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Waker};

async fn dois_passos() -> &'static str {
    tokio::task::yield_now().await;
    "feito"
}

fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    let mut futuro = pin!(dois_passos());
    println!("primeira chamada: {:?}", futuro.as_mut().poll(&mut cx));
    println!("segunda chamada: {:?}", futuro.as_mut().poll(&mut cx));
}
```

```output
primeira chamada: Pending
segunda chamada: Ready("feito")
```

```notes
12 = "`pin!` fixa o future no lugar, para que ele possa ser chamado."
13 = "O corpo roda até o primeiro `.await`, e `poll` devolve `Pending`."
```

## prazo_fixado.rs

```rust
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let prazo = sleep(Duration::from_millis(250));
    tokio::pin!(prazo);
    let mut batidas = 0;
    loop {
        tokio::select! {
            _ = &mut prazo => {
                println!("prazo apos {batidas} batidas");
                break;
            }
            _ = sleep(Duration::from_millis(100)) => {
                batidas += 1;
                println!("batida {batidas}");
            }
        }
    }
}
```

```output
batida 1
batida 2
prazo apos 2 batidas
```

```notes
7 = "`pin!` fixa o timer no lugar, então `&mut prazo` pode ser consultado de novo a cada volta."
15 = "Um timer novo de 100 ms é criado a cada volta, então ele recomeça sempre."
```

## incidente-bloqueio.log

{{quiz:c5-incident-1}}
