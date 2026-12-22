+++
title = "Troca de mensagens com canais"
npc = "Mestre Nélio Calha"
hello = [
  "Bem-vindo à Casa das Comportas. Aqui ninguém divide um caixote. Cada equipe passa o trabalho por um canal, e um guardião, lá no fim, dá o destino a ele.",
  "Hoje você aprende a enviar valores entre threads, a encerrar um laço fechando o canal, a impedir que uma fila cresça sem limite e a dar a uma tarefa o papel de dona dos dados.",
]
after = "Bem encanado. Cada remetente teve a sua vez, a fila nunca fugiu do controle, e o guardião fechou o livro quando a última mão soltou."

[techniques.share-by-communicating]
name = "Compartilhe comunicando"
desc = "Em vez de deixar várias threads ou tarefas travarem o mesmo dado, entregue o dado a um único dono e mande mensagens a ele. Faça uma pergunta com um canal `oneshot` que traz a resposta de volta."

[techniques.bounded-channels-push-back]
name = "Canais limitados empurram de volta"
desc = "Um canal de tamanho fixo faz um remetente rápido esperar, ou permite que ele desista, quando o receptor está atrasado. Um canal sem limite guarda toda mensagem na memória até o programa ficar sem ela."

[techniques.drop-the-sender-to-end-the-loop]
name = "Solte o remetente para encerrar o laço"
desc = "O laço do receptor só termina quando todo remetente sumiu. Solte o que você guardou e deixe cada clone cair quando sua thread acabar, ou o laço espera para sempre."
+++

# `mpsc` com vários produtores

- `mpsc` quer dizer vários produtores e um consumidor: `channel()` devolve um remetente e um receptor.
- Clone o remetente para que cada thread tenha o seu.
- `send` move o valor para dentro do canal, e `recv` espera o próximo.

## ideia.md

```md
# `mpsc` com vários produtores
- Um canal é um cano entre threads. `mpsc::channel()` devolve um `Sender` e um `Receiver`: vários remetentes, um receptor ("multiple producer, single consumer").
- Para ter vários produtores, chame `tx.clone()` e mova um clone para cada thread. Todos os clones alimentam a mesma fila.
- `send` põe um valor na fila e abre mão da posse dele. O compilador recusa qualquer uso posterior desse valor no remetente.
- `recv` espera chegar uma mensagem e a devolve. As mensagens de um mesmo remetente chegam na ordem em que foram enviadas, mas as de remetentes diferentes se misturam em qualquer ordem.
- Então um programa que imprime na ordem de chegada não tem saída fixa. Reúna primeiro e ordene, ou imprima só o que não depende da ordem.
- Passar uma mensagem em vez de travar dado compartilhado é a ideia deste mestre: o valor tem um dono por vez.
- Veja o Rust Book, cap. 16.2.
```

## varios_produtores.rs

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    let mut handles = Vec::new();
    for cais in 1..=3 {
        let tx = tx.clone();
        handles.push(thread::spawn(move || {
            for carga in 1..=2 {
                tx.send((cais, carga * 10)).unwrap();
            }
        }));
    }
    let mut vistos = Vec::new();
    for _ in 0..6 {
        vistos.push(rx.recv().unwrap());
    }
    for handle in handles {
        handle.join().unwrap();
    }
    vistos.sort();
    println!("{vistos:?}");
    println!("recebidos: {}", vistos.len());
}
```

```output
[(1, 10), (1, 20), (2, 10), (2, 20), (3, 10), (3, 20)]
recebidos: 6
```

```notes
5 = "O canal tem duas pontas: `tx` envia e `rx` recebe."
8 = "Cada thread ganha um clone do remetente, e todos os clones alimentam a mesma fila."
11 = "`send` move o par para dentro do canal."
17 = "`recv` espera uma mensagem, venha de qual das três threads vier."
22 = "A ordem de chegada não é fixa, então o programa ordena antes de imprimir."
```

## valor_movido.rs

```rust
use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::channel();
    let bilhete = String::from("berco 4");
    tx.send(bilhete).unwrap();
    println!("enviado {bilhete}");
    println!("{}", rx.recv().unwrap());
}
```

```output
error[E0382]: borrow of moved value: `bilhete`
 --> valor_movido.rs:7:24
  |
5 |     let bilhete = String::from("berco 4");
  |         ------- move occurs because `bilhete` has type `String`, which does not implement the `Copy` trait
6 |     tx.send(bilhete).unwrap();
  |             ------- value moved here
7 |     println!("enviado {bilhete}");
  |                        ^^^^^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
6 |     tx.send(bilhete.clone()).unwrap();
  |                    ++++++++

For more information about this error, try `rustc --explain E0382`.
error: could not compile `valor_movido` (bin "valor_movido") due to 1 previous error
```

```notes
6 = "`send` leva `bilhete` por valor, então o receptor é o único dono agora."
```

# Soltar remetentes encerra o laço

- O receptor sabe que o trabalho acabou quando todo remetente sumiu.
- `for linha in rx` termina nesse momento, e `recv` devolve um `Err`.
- Um remetente que ninguém soltou deixa o laço esperando para sempre.

## ideia.md

```md
# Soltar remetentes encerra o laço
- Um `Receiver` pode ser usado como iterador: `for linha in rx` chama `recv` de novo e de novo. O laço termina quando `recv` devolve um `Err`.
- `recv` devolve um `Err` só quando a fila está vazia e todo `Sender` foi solto. As mensagens que ainda estão na fila são entregues antes.
- O clone de uma thread é solto quando a thread acaba. O remetente original, aquele de onde você clonou, vive no `main` até você chamar `drop(tx)` ou ele sair de escopo.
- Então a regra é: depois de fazer o último clone, solte o original. Senão o laço espera uma mensagem que ninguém pode enviar.
- A outra ponta também funciona: quando o receptor é solto, `send` devolve um `Err` com o seu valor dentro, e assim um produtor pode parar.
- Um programa que trava com a CPU ociosa e sem erro pode estar esperando um remetente mantido vivo por engano. Procure o clone que ainda está em escopo.
- Veja o Rust Book, cap. 16.2.
```

## fim_do_laco.rs

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    let mut handles = Vec::new();
    for guindaste in ["norte", "sul"] {
        let tx = tx.clone();
        handles.push(thread::spawn(move || {
            for n in 1..=3 {
                tx.send(format!("{guindaste} levantou {n}")).unwrap();
            }
        }));
    }
    drop(tx);
    let mut diario = Vec::new();
    for linha in rx {
        diario.push(linha);
    }
    for handle in handles {
        handle.join().unwrap();
    }
    diario.sort();
    println!("{} linhas", diario.len());
    println!("primeira: {}", diario[0]);
    println!("ultima: {}", diario[5]);
}
```

```output
6 linhas
primeira: norte levantou 1
ultima: sul levantou 3
```

```notes
8 = "Cada thread tem um clone, e ele é solto quando a thread acaba."
15 = "Solte o original agora. Sem esta linha o `main` guarda um remetente, e o laço nunca termina."
17 = "O laço termina quando a fila está vazia e todo remetente sumiu."
```

## canal_fechado.rs

```rust
use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::channel::<u32>();
    tx.send(5).unwrap();
    drop(tx);
    println!("{:?}", rx.recv());
    println!("{:?}", rx.recv());

    let (tx, rx) = mpsc::channel::<&str>();
    drop(rx);
    let falhou = tx.send("tarde");
    println!("{falhou:?}");
}
```

```output
Ok(5)
Err(RecvError)
Err(SendError { .. })
```

```notes
6 = "Soltar o único remetente fecha o canal. A mensagem que estava na fila ainda chega."
8 = "A fila está vazia e não sobrou remetente, então `recv` devolve um `Err`."
12 = "Sem receptor, `send` falha, e o erro leva o valor de volta."
```

## armadilha.rs

{{quiz:c2-trap-1}}

# Canais limitados e contrapressão

- `channel()` não tem limite, então um produtor rápido pode encher a fila.
- `sync_channel(n)` guarda no máximo `n` mensagens e faz o remetente esperar.
- Essa espera se chama contrapressão: o lado lento dita o ritmo.

## ideia.md

```md
# Canais limitados e contrapressão
- A fila de `mpsc::channel()` não tem limite: `send` nunca espera. Se o produtor é mais rápido que o consumidor, a fila cresce, e a memória que ela usa também.
- `mpsc::sync_channel(n)` cria uma fila de no máximo `n` mensagens. Quando ela está cheia, `send` espera até o receptor tirar uma.
- Essa espera é a contrapressão: o consumidor lento freia o produtor rápido, e a memória fica estável.
- `try_send` nunca espera. Devolve um `Err` na hora, e `TrySendError::Full` diz que a fila está cheia. Use quando esperar é pior que descartar ou avisar do trabalho.
- Um limite é uma decisão sobre o que fazer sob carga: esperar, recusar ou descartar. Uma fila sem limite não decide nada, e a decisão sobra para a memória da máquina.
- Escolha o tamanho pelo que o receptor aguenta, não por um palpite de "grande o bastante".
- Veja o Rust Book, cap. 16.2.
```

## envio_sem_espera.rs

```rust
use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::sync_channel(2);
    println!("{:?}", tx.try_send("a"));
    println!("{:?}", tx.try_send("b"));
    println!("{:?}", tx.try_send("c"));
    println!("tirou {}", rx.recv().unwrap());
    println!("{:?}", tx.try_send("c"));
}
```

```output
Ok(())
Ok(())
Err(TrySendError::Full(..))
tirou a
Ok(())
```

```notes
4 = "Cabem duas mensagens. Além disso, o remetente tem de esperar ou desistir."
7 = "A fila está cheia, então `try_send` recusa na hora com `Full`."
8 = "`recv` tira uma mensagem e libera um lugar."
```

## consumidor_lento.rs

```rust
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::sync_channel(2);
    let produtor = thread::spawn(move || {
        for saco in 1..=6 {
            tx.send(saco).unwrap();
        }
    });
    let consumidor = thread::spawn(move || {
        let mut total = 0;
        for saco in rx {
            thread::sleep(Duration::from_millis(5));
            total += saco;
        }
        total
    });
    produtor.join().unwrap();
    println!("descarregou: {}", consumidor.join().unwrap());
}
```

```output
descarregou: 21
```

```notes
6 = "No máximo dois sacos esperam na fila."
9 = "`send` espera aqui enquanto a fila está cheia, então o produtor não corre muito à frente."
14 = "O laço termina quando a thread do produtor acaba e solta `tx`."
15 = "O consumidor lento dita o ritmo."
```

## incidente-importacao.log

{{quiz:c3-incident-1}}

# `mpsc` e `oneshot` do Tokio

- O `mpsc::channel(n)` do Tokio é limitado, e `send(..).await` espera um lugar livre.
- Uma tarefa é dona dos dados e recebe pedidos, então não precisa de trava.
- Um canal `oneshot` leva uma resposta de volta a quem perguntou.

## ideia.md

```md
# `mpsc` e `oneshot` do Tokio
- Código async usa os canais de `tokio::sync`. `mpsc::channel(n)` é limitado: `send(..).await` espera um lugar livre sem bloquear a thread, e `try_send` recusa na hora. O próximo mestre explica `async` e `.await`; aqui basta saber que `.await` espera um resultado e deixa as outras tarefas rodarem enquanto isso.
- Um desenho comum entrega os dados a uma tarefa, a dona. As outras tarefas não os travam: mandam pedidos a ela, que os atende um de cada vez. Nada mais toca nos dados, então não há corrida.
- Para fazer uma pergunta, ponha um `oneshot::Sender` dentro do pedido. A dona responde por ele, e quem perguntou espera no receptor correspondente. `oneshot` leva um valor só, e `send` toma o remetente por valor, então ele responde uma vez apenas. Se a dona solta o remetente sem responder, o `.await` de quem perguntou devolve um `Err` em vez de travar.
- O laço da dona, `while let Some(pedido) = pedidos.recv().await`, termina quando todo remetente é solto, como com threads.
- A caixa de entrada da sala não tem limite, de propósito: o limite vem dos remetentes. Se não dá para limitá-los, limite a fila.
- Veja no Lambdaria: cada sala é uma tarefa dona dos seus membros, e as conexões mandam `Command`s a ela (`spawn` em `crates/server/src/room.rs`, ADR 010). Um `oneshot` leva de volta a resposta a um pedido de porta, e a caixa de saída de cada membro é limitada e escrita com `try_send`, então um jogador lento nunca trava a sala.
- Veja o Rust Book, cap. 17.
```

## dono_da_fila.rs

```rust
use tokio::sync::{mpsc, oneshot};

enum Pedido {
    Somar(u32),
    Total(oneshot::Sender<u32>),
}

#[tokio::main]
async fn main() {
    let (entrada, mut pedidos) = mpsc::channel(8);
    let guardiao = tokio::spawn(async move {
        let mut total = 0;
        while let Some(pedido) = pedidos.recv().await {
            match pedido {
                Pedido::Somar(n) => total += n,
                Pedido::Total(resposta) => {
                    let _ = resposta.send(total);
                }
            }
        }
        println!("guardiao para");
    });
    let mut clientes = Vec::new();
    for n in [4, 7, 9] {
        let entrada = entrada.clone();
        clientes.push(tokio::spawn(async move {
            entrada.send(Pedido::Somar(n)).await.unwrap();
        }));
    }
    for cliente in clientes {
        cliente.await.unwrap();
    }
    let (resposta, retorno) = oneshot::channel();
    entrada.send(Pedido::Total(resposta)).await.unwrap();
    println!("total: {}", retorno.await.unwrap());
    drop(entrada);
    guardiao.await.unwrap();
}
```

```output
total: 20
guardiao para
```

```notes
12 = "`total` pertence só a esta tarefa, então não precisa de `Mutex`."
13 = "A tarefa atende um pedido de cada vez, na ordem em que chegaram."
17 = "O remetente `oneshot` leva a resposta de volta a quem perguntou."
25 = "Cada tarefa cliente ganha o seu clone do remetente."
35 = "`retorno.await` espera a resposta sem bloquear a thread."
36 = "Soltar o último remetente encerra o laço do guardião."
```

## resposta_perdida.rs

```rust
use tokio::sync::oneshot;

#[tokio::main]
async fn main() {
    let (resposta, retorno) = oneshot::channel::<u32>();
    drop(resposta);
    println!("{:?}", retorno.await);
    let (resposta, retorno) = oneshot::channel();
    drop(retorno);
    println!("{:?}", resposta.send(7));
}
```

```output
Err(RecvError(()))
Err(7)
```

```notes
6 = "A dona soltou o remetente sem responder, então quem perguntou recebe um `Err` e não fica pendurado."
10 = "Sem quem perguntou, `send` falha e devolve o valor."
```

# Extra: `broadcast`, `watch` e limites de fila

- `broadcast` dá a cada receptor a sua cópia de cada mensagem.
- `watch` guarda só o valor mais recente.
- Os dois têm limites, e uma fila sem limite não tem nenhum.

## ideia.md

```md
# Extra: `broadcast`, `watch` e limites de fila
- `broadcast::channel(n)` tem vários remetentes e vários receptores, e cada receptor vê toda mensagem enviada depois que se inscreveu. Use para avisos que todos precisam ouvir, como "desligar".
- Ele guarda as últimas `n` mensagens. Um receptor que fica para trás perde as mais antigas, e o seu próximo `recv` devolve `RecvError::Lagged(k)`, que diz quantas ele perdeu. Depois segue com a mais antiga que sobrou.
- `watch::channel(primeiro)` guarda um valor. Um novo `send` o substitui, e o receptor vê só o mais recente, nunca os do meio. Use para estado, como uma configuração ou um nível.
- `changed().await` espera até o valor mudar depois da última vez que você olhou. `borrow_and_update()` lê o valor e o marca como visto.
- Quando todo remetente é solto, os receptores recebem `Closed`, e os laços terminam como antes.
- `mpsc::unbounded_channel()` é o perigoso. `send` nunca espera, então um consumidor parado deixa a fila crescer até o processo ser morto. Prefira uma fila limitada e escolha o que acontece quando ela enche.
- Veja o Rust Book, cap. 17.
```

## difusao.rs

```rust
use tokio::sync::{broadcast, watch};

#[tokio::main]
async fn main() {
    let (avisos, mut primeiro) = broadcast::channel(8);
    let mut segundo = avisos.subscribe();
    avisos.send("mare baixa").unwrap();
    avisos.send("neblina ao meio-dia").unwrap();
    println!("primeiro: {} / {}", primeiro.recv().await.unwrap(), primeiro.recv().await.unwrap());
    println!("segundo: {}", segundo.recv().await.unwrap());
    let (nivel, mut vigia) = watch::channel(10);
    nivel.send(12).unwrap();
    nivel.send(15).unwrap();
    vigia.changed().await.unwrap();
    println!("ultimo: {}", *vigia.borrow_and_update());
    println!("mudou de novo? {}", vigia.has_changed().unwrap());
}
```

```output
primeiro: mare baixa / neblina ao meio-dia
segundo: mare baixa
ultimo: 15
mudou de novo? false
```

```notes
5 = "Cada receptor recebe a sua cópia de toda mensagem."
11 = "`watch` guarda só o valor mais recente."
13 = "O 12 foi substituído antes de alguém olhar, então ninguém o vê."
15 = "`borrow_and_update` lê o valor mais recente e o marca como visto."
```

## atrasado.rs

```rust
use tokio::sync::broadcast::{self, error::RecvError};

#[tokio::main]
async fn main() {
    let (tx, mut rx) = broadcast::channel(2);
    for n in 1..=4 {
        tx.send(n).unwrap();
    }
    match rx.recv().await {
        Err(RecvError::Lagged(perdidas)) => println!("perdeu {perdidas}"),
        outro => println!("inesperado {outro:?}"),
    }
    println!("seguinte: {}", rx.recv().await.unwrap());
    println!("seguinte: {}", rx.recv().await.unwrap());
    drop(tx);
    println!("fim: {:?}", rx.recv().await);
}
```

```output
perdeu 2
seguinte: 3
seguinte: 4
fim: Err(Closed)
```

```notes
5 = "Só cabem duas mensagens, e as novas sobrescrevem as mais antigas."
10 = "Um receptor lento é avisado de quantas mensagens perdeu."
15 = "Sem nenhum remetente, o canal termina aqui também."
```

## filas.rs

```rust
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(2);
    tx.send("a").await.unwrap();
    tx.send("b").await.unwrap();
    println!("{:?}", tx.try_send("c"));
    println!("lugares livres: {}", tx.capacity());
    println!("recebeu {:?}", rx.recv().await);
    println!("lugares livres: {}", tx.capacity());

    let (tx, rx) = mpsc::unbounded_channel();
    for n in 0..5000 {
        tx.send(n).unwrap();
    }
    println!("esperando, sem ler: {}", rx.len());
}
```

```output
Err("Full(..)")
lugares livres: 0
recebeu Some("a")
lugares livres: 1
esperando, sem ler: 5000
```

```notes
5 = "Um canal limitado, com dois lugares."
8 = "Nenhum lugar está livre, então `try_send` diz `Full`. `send(..).await` esperaria."
13 = "Um canal sem limite não tem teto, então `send` nunca espera nem recusa."
17 = "Ninguém lê, então as 5000 mensagens ficam na memória."
```

## incidente-memoria.log

{{quiz:c5-incident-1}}

## incidente-consulta.log

{{quiz:c5-incident-2}}
