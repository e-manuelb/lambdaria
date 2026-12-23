+++
title = "Threads, Send e Sync"
npc = "Mestre Davi Cais"
hello = [
  "Bem-vindo ao Estaleiro. Aqui muitas mãos trabalham ao mesmo tempo, e todo guindaste segue uma regra: quem pode tocar na carga, e quando.",
  "Hoje você aprende a iniciar threads e esperar por elas, a compartilhar dados com uma trava e a ler as duas marcas, Send e Sync, que o compilador confere antes de qualquer thread rodar.",
]
after = "Bem atracado. Toda thread foi esperada, toda trava foi tomada em ordem, e nenhuma carga foi tocada por duas mãos ao mesmo tempo."

[techniques.join-every-handle]
name = "Espere por todo handle"
desc = "Guarde o `JoinHandle` que `spawn` devolve e chame `join` nele. Sem isso, o `main` pode terminar antes e cortar a thread no meio, e um pânico na thread passa sem ser visto."

[techniques.arc-mutex-for-shared-state]
name = "`Arc<Mutex<T>>` para estado compartilhado"
desc = "Para mudar um valor a partir de várias threads, compartilhe-o com `Arc` e proteja-o com `Mutex`. Segure cada guarda pelo menor tempo possível e faça o trabalho lento fora dela."

[techniques.lock-in-one-order]
name = "Tome as travas numa ordem só"
desc = "Quando o código precisa de duas travas, toda thread as toma na mesma ordem, como pelo id. Duas threads que as tomam em ordens opostas podem esperar uma pela outra para sempre."
+++

# Threads, `move` e `join`

- `thread::spawn` inicia uma thread que roda um closure e devolve um handle.
- O closure precisa de `move`, porque a thread pode viver mais que a função que a iniciou.
- `join` espera a thread e devolve o que ela retornou.

## ideia.md

```md
# Threads, `move` e `join`
- Uma thread é uma linha de trabalho que roda ao lado das outras. `thread::spawn` recebe um closure, inicia uma thread para rodá-lo e devolve um `JoinHandle`.
- A thread pode sobreviver à função que a iniciou, então o closure não pode emprestar as variáveis dessa função. `move` dá ao closure a posse do que ele usa.
- `handle.join()` espera a thread terminar e devolve um `Result` com o valor que o closure retornou. É um `Err` se a thread entrou em pânico.
- Uma thread que ninguém espera pode ainda estar rodando quando o `main` retorna, e o programa termina assim mesmo. Espere por todo handle que você iniciar.
- As threads rodam em qualquer ordem, então um programa que imprime de várias threads não tem saída fixa. Espere por elas primeiro e imprima os resultados na ordem que você escolher.
- Veja o Rust Book, cap. 16.1.
```

## primeira_thread.rs

```rust
use std::thread;

fn main() {
    let cargas = vec![12, 7, 30, 5, 18, 9];
    let mut handles = Vec::new();
    for pedaco in cargas.chunks(2) {
        let parte = pedaco.to_vec();
        let handle = thread::spawn(move || {
            let total: u32 = parte.iter().sum();
            total
        });
        handles.push(handle);
    }
    let mut totais = Vec::new();
    for handle in handles {
        totais.push(handle.join().unwrap());
    }
    println!("{totais:?}");
    println!("tudo: {}", totais.iter().sum::<u32>());
}
```

```output
[19, 35, 27]
tudo: 81
```

```notes
7 = "Cada thread recebe uma cópia do seu pedaço, então nada é compartilhado."
8 = "`move` dá ao closure a posse de `parte`, e `spawn` devolve um handle."
16 = "`join` espera a thread e devolve o valor dela dentro de um `Result`."
```

## sem_move.rs

```rust
use std::thread;

fn main() {
    let caixas = vec![4, 8, 15];
    let handle = thread::spawn(|| {
        println!("caixas: {caixas:?}");
    });
    handle.join().unwrap();
}
```

```output
error[E0373]: closure may outlive the current function, but it borrows `caixas`, which is owned by the current function
 --> sem_move.rs:5:32
  |
5 |     let handle = thread::spawn(|| {
  |                                ^^ may outlive borrowed value `caixas`
6 |         println!("caixas: {caixas:?}");
  |                            ------ `caixas` is borrowed here
  |
note: function requires argument type to outlive `'static`
 --> sem_move.rs:5:18
  |
5 |       let handle = thread::spawn(|| {
  |  __________________^
6 | |         println!("caixas: {caixas:?}");
7 | |     });
  | |______^
help: to force the closure to take ownership of `caixas` (and any other referenced variables), use the `move` keyword
  |
5 |     let handle = thread::spawn(move || {
  |                                ++++

For more information about this error, try `rustc --explain E0373`.
error: could not compile `sem_move` (bin "sem_move") due to 1 previous error
```

```notes
5 = "Sem `move` o closure só empresta `caixas`, e a thread poderia viver mais que ele."
```

## incidente-exportacao.log

{{quiz:c1-incident-1}}

# Threads com escopo

- `thread::scope` inicia threads que podem emprestar variáveis locais.
- O escopo espera por todas as threads de dentro dele antes de retornar.
- As regras de empréstimo continuam valendo: duas threads não podem escrever na mesma variável.

## ideia.md

```md
# Threads com escopo
- `thread::scope` roda um closure que recebe um valor de escopo `s`. Uma thread iniciada com `s.spawn` pode emprestar variáveis de fora do escopo, sem `move` e sem cópia.
- Isso é seguro porque o escopo só retorna depois que todas as threads de dentro dele terminaram. Os empréstimos acabam junto com ele.
- As threads que você não espera à mão são esperadas por você quando o escopo termina. O handle só é preciso quando você quer o valor, como em `primeira.join().unwrap()`.
- Ler os mesmos dados de várias threads é permitido. `chunks_mut` divide uma fatia em pedaços que não se sobrepõem, então cada thread pode escrever no seu.
- Duas threads que escrevem na mesma variável são recusadas pelo verificador de empréstimos, como seriam numa thread só.
- Prefira um escopo quando as threads terminam antes da função. Use `spawn` e `move` quando elas precisam viver mais.
- Veja o Rust Book, cap. 16.1.
```

## com_escopo.rs

```rust
use std::thread;

fn main() {
    let cargas = [14, 3, 22, 8, 11, 6];
    let (esquerda, direita) = cargas.split_at(3);
    let (a, b) = thread::scope(|s| {
        let primeira = s.spawn(|| esquerda.iter().sum::<u32>());
        let segunda = s.spawn(|| direita.iter().sum::<u32>());
        (primeira.join().unwrap(), segunda.join().unwrap())
    });
    println!("esquerda {a}, direita {b}");
    println!("cargas continuam nossas: {}", cargas.len());
}
```

```output
esquerda 39, direita 25
cargas continuam nossas: 6
```

```notes
6 = "`scope` só retorna depois que toda thread iniciada dentro dele terminou."
7 = "O closure empresta `esquerda`, sem `move`, porque o escopo vive mais que a thread."
12 = "Os empréstimos acabaram, então `cargas` está inteira de novo."
```

## escopo_escrita.rs

```rust
use std::thread;

fn main() {
    let mut combustivel = vec![10, 20, 30, 40, 50, 60];
    thread::scope(|s| {
        for parte in combustivel.chunks_mut(2) {
            s.spawn(move || {
                for litros in parte.iter_mut() {
                    *litros += 5;
                }
            });
        }
    });
    println!("{combustivel:?}");
}
```

```output
[15, 25, 35, 45, 55, 65]
```

```notes
6 = "`chunks_mut` dá pedaços que não se sobrepõem, então cada thread tem um `&mut` só seu."
13 = "O escopo espera por toda thread aqui, e nenhum handle foi guardado."
```

## dois_escritores.rs

```rust
use std::thread;

fn main() {
    let mut conta = 0;
    thread::scope(|s| {
        s.spawn(|| conta += 1);
        s.spawn(|| conta += 1);
    });
    println!("{conta}");
}
```

```output
error[E0499]: cannot borrow `conta` as mutable more than once at a time
 --> dois_escritores.rs:7:17
  |
5 |     thread::scope(|s| {
  |                    - has type `&'1 Scope<'1, '_>`
6 |         s.spawn(|| conta += 1);
  |         ----------------------
  |         |       |  |
  |         |       |  first borrow occurs due to use of `conta` in closure
  |         |       first mutable borrow occurs here
  |         argument requires that `conta` is borrowed for `'1`
7 |         s.spawn(|| conta += 1);
  |                 ^^ ----- second borrow occurs due to use of `conta` in closure
  |                 |
  |                 second mutable borrow occurs here
  |
note: requirement that the value outlives `'1` introduced here
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/scoped.rs:203:34

For more information about this error, try `rustc --explain E0499`.
error: could not compile `dois_escritores` (bin "dois_escritores") due to 1 previous error
```

```notes
7 = "Uma segunda thread também escreveria em `conta`, então o segundo empréstimo `&mut` é recusado."
```

# `Arc<Mutex<T>>`, guardas e envenenamento

- `Arc` divide a posse de um valor entre threads, e `Mutex` deixa uma thread por vez mudá-lo.
- `lock` devolve uma guarda, e soltar a guarda libera a trava.
- Uma thread que entra em pânico com a guarda na mão envenena a trava.

## ideia.md

```md
# `Arc<Mutex<T>>`, guardas e envenenamento
- Uma thread iniciada com `spawn` não pode emprestar, então dados compartilhados precisam de vários donos. `Arc` é uma contagem de referências segura entre threads, e `Arc::clone` cria um novo dono do mesmo valor.
- `Arc` sozinho dá só acesso de leitura. `Mutex<T>` põe uma trava, e `lock()` espera a sua vez e devolve uma guarda.
- A guarda funciona como um `&mut T`, e a trava é liberada quando ela sai do escopo. Segure-a pouco, e faça o trabalho lento, como dormir, antes de tomá-la ou depois de soltá-la.
- `lock()` é um `Err` quando outra thread entrou em pânico com a guarda na mão: a trava está envenenada, um aviso de que os dados podem estar pela metade.
- `into_inner()` nesse erro ainda entrega a guarda. Use-o só se você puder conferir os dados.
- Veja no Lambdaria: `run_with_timeout`, em `crates/content/src/run/mod.rs`, consulta um processo filho com `thread::sleep`, e um comentário ali diz por que ele evita um `Arc<Mutex<Child>>`.
- Veja o Rust Book, cap. 16.3.
```

## contador_comum.rs

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let placar = Arc::new(Mutex::new(0u32));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let placar = Arc::clone(&placar);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                let mut guarda = placar.lock().unwrap();
                *guarda += 1;
            }
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    println!("total: {}", *placar.lock().unwrap());
    println!("donos restantes: {}", Arc::strong_count(&placar));
}
```

```output
total: 4000
donos restantes: 1
```

```notes
5 = "`Arc` divide a posse, e `Mutex` deixa uma thread por vez mudar o número."
8 = "Cada thread recebe o seu próprio `Arc`, um novo dono do mesmo `Mutex`."
11 = "`lock` espera a sua vez e devolve uma guarda."
13 = "A guarda é solta no fim de cada volta, e isso libera a trava."
20 = "Toda thread foi esperada e acabou, então resta um dono."
```

## envenenado.rs

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let livro = Arc::new(Mutex::new(vec![5, 10]));
    let comum = Arc::clone(&livro);
    let operario = thread::spawn(move || {
        let mut guarda = comum.lock().unwrap();
        guarda.push(15);
        panic!("operario falhou");
    });
    println!("operario terminou com erro: {}", operario.join().is_err());
    println!("envenenada: {}", livro.is_poisoned());
    match livro.lock() {
        Ok(_) => println!("trava ok"),
        Err(envenenada) => {
            let guarda = envenenada.into_inner();
            println!("recuperado: {:?}", *guarda);
        }
    }
}
```

```output
operario terminou com erro: true
envenenada: true
recuperado: [5, 10, 15]
```

```notes
10 = "A thread entra em pânico com a guarda na mão, e isso envenena a trava."
12 = "`join` devolve um `Err` quando a thread entrou em pânico."
16 = "Uma trava envenenada ainda leva o seu valor, dentro do erro."
17 = "`into_inner` tira a guarda do erro. Use-o só se os dados ainda estiverem sãos."
```

## armadilha.rs

{{quiz:c3-trap-1}}

# `Send` e `Sync`

- `Send` quer dizer que um valor pode ir para outra thread, e `Sync` que uma referência a ele pode ser compartilhada entre threads.
- O compilador marca a maioria dos tipos sozinho, a partir dos tipos que eles contêm.
- `Rc` não é `Send` nem `Sync`, então não pode entrar numa thread.

## ideia.md

```md
# `Send` e `Sync`
- `Send` é uma marca num tipo: os seus valores podem ser movidos para outra thread. `Sync` é a marca do compartilhamento: `&T` pode ser usada por várias threads, o que quer dizer que `T` é `Sync` quando `&T` é `Send`.
- Você raramente as escreve. O compilador dá as marcas a um tipo quando todo campo as tem, e `thread::spawn` pede `Send` na sua assinatura.
- Um `Cell` é `Send`: uma thread pode tomá-lo por valor. `Cell` e `RefCell` não são `Sync`, porque duas threads poderiam mudá-los ao mesmo tempo, sem trava. Um `Mutex<T>` é `Sync`, porque a trava torna o compartilhamento seguro.
- `Rc` conta os donos com aritmética simples. Duas threads poderiam atualizar a contagem juntas e perder uma, então `Rc` não é `Send` nem `Sync`. `Arc` conta em passos atômicos e é as duas coisas, quando o conteúdo também é.
- O erro aparece na compilação: "`Rc<String>` cannot be sent between threads safely", e ele aponta o closure que guarda o `Rc`.
- Conserte mudando o tipo, de `Rc` para `Arc`, e não escondendo o erro.
- Veja o Rust Book, cap. 16.4.
```

## send_e_sync.rs

```rust
use std::cell::Cell;
use std::sync::Mutex;
use std::thread;

fn main() {
    let celula = Cell::new(7);
    let levada = thread::spawn(move || {
        celula.set(celula.get() + 1);
        celula.get()
    });
    println!("celula, levada: {}", levada.join().unwrap());

    let docas = Mutex::new(vec![1, 2]);
    thread::scope(|s| {
        s.spawn(|| docas.lock().unwrap().push(3));
        s.spawn(|| docas.lock().unwrap().push(4));
    });
    let mut todos = docas.into_inner().unwrap();
    todos.sort();
    println!("mutex, por referencia: {todos:?}");
}
```

```output
celula, levada: 8
mutex, por referencia: [1, 2, 3, 4]
```

```notes
7 = "Um `Cell` é `Send`: a thread o toma por valor, e só ela o usa."
14 = "Um `Mutex` é `Sync`, então as duas threads podem segurar um `&Mutex` ao mesmo tempo."
18 = "`into_inner` consome o mutex, então nenhuma trava é preciso."
19 = "Ordenar fixa a ordem, porque as duas threads empurram em qualquer ordem."
```

## rc_em_thread.rs

```rust
use std::rc::Rc;
use std::thread;

fn main() {
    let manifesto = Rc::new(String::from("carga A-7"));
    let copia = Rc::clone(&manifesto);
    let handle = thread::spawn(move || {
        println!("{copia}");
    });
    handle.join().unwrap();
    println!("{manifesto}");
}
```

```output
error[E0277]: `Rc<String>` cannot be sent between threads safely
 --> rc_em_thread.rs:7:32
  |
7 |       let handle = thread::spawn(move || {
  |                    ------------- ^------
  |                    |             |
  |  __________________|_____________within this `{closure@rc_em_thread.rs:7:32: 7:39}`
  | |                  |
  | |                  required by a bound introduced by this call
8 | |         println!("{copia}");
9 | |     });
  | |_____^ `Rc<String>` cannot be sent between threads safely
  |
  = help: within `{closure@rc_em_thread.rs:7:32: 7:39}`, the trait `Send` is not implemented for `Rc<String>`
note: required because `copia` is used within this closure
 --> rc_em_thread.rs:8:20
  |
8 |         println!("{copia}");
  |                    ^^^^^
note: required by a bound in `spawn`
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:125:0

For more information about this error, try `rustc --explain E0277`.
error: could not compile `rc_em_thread` (bin "rc_em_thread") due to 1 previous error
```

```notes
7 = "`Rc` conta os donos sem passos atômicos, então o compilador não o deixa entrar em outra thread."
```

# Extra: ordem das travas, `RwLock` e atômicos

- Duas travas tomadas em ordens opostas por duas threads podem acabar num deadlock.
- Tomar as travas numa ordem fixa, como pelo id, evita isso.
- `RwLock` deixa entrar muitos leitores, e um atômico muda um número sem trava.

## ideia.md

```md
# Extra: ordem das travas, `RwLock` e atômicos
- Um deadlock são duas threads que seguram cada uma uma trava e esperam pela da outra. Nada falha e nada se move: o programa simplesmente para, e a CPU fica quieta.
- A cura é uma ordem. Se toda thread toma primeiro o menor id, nenhuma thread pode segurar o maior enquanto espera pelo menor. Ordene as duas travas antes de tomá-las.
- Evite também tomar uma trava enquanto espera por outra thread, por exemplo dentro de um `join`. Tome as travas de que precisa, faça o trabalho e solte as guardas.
- `RwLock<T>` tem `read()` para qualquer número de leitores ao mesmo tempo e `write()` para um escritor sozinho. Serve para dados lidos com frequência e mudados raramente.
- Um atômico, como `AtomicUsize`, muda um único número num passo indivisível. `fetch_add` não precisa de trava, `load` lê o número e `store` o escreve, e `Ordering::Relaxed` basta para uma contagem simples.
- Use `Mutex` como padrão. Só recorra a `RwLock` ou a um atômico quando souber por quê.
- Veja o Rust Book, cap. 16.3.
```

## ordem_das_travas.rs

```rust
use std::sync::{Arc, Mutex};
use std::thread;

struct Tanque {
    id: u32,
    litros: Mutex<i64>,
}

fn transferir(de: &Tanque, para: &Tanque, quantia: i64) {
    let (baixo, alto) = if de.id < para.id { (de, para) } else { (para, de) };
    let mut guarda_baixo = baixo.litros.lock().unwrap();
    let mut guarda_alto = alto.litros.lock().unwrap();
    if de.id < para.id {
        *guarda_baixo -= quantia;
        *guarda_alto += quantia;
    } else {
        *guarda_alto -= quantia;
        *guarda_baixo += quantia;
    }
}

fn main() {
    let a = Arc::new(Tanque { id: 1, litros: Mutex::new(1000) });
    let b = Arc::new(Tanque { id: 2, litros: Mutex::new(1000) });
    let (a1, b1) = (Arc::clone(&a), Arc::clone(&b));
    let (a2, b2) = (Arc::clone(&a), Arc::clone(&b));
    let ida = thread::spawn(move || {
        for _ in 0..500 {
            transferir(&a1, &b1, 3);
        }
    });
    let volta = thread::spawn(move || {
        for _ in 0..500 {
            transferir(&b2, &a2, 2);
        }
    });
    ida.join().unwrap();
    volta.join().unwrap();
    println!("tanque 1: {}", a.litros.lock().unwrap());
    println!("tanque 2: {}", b.litros.lock().unwrap());
}
```

```output
tanque 1: 500
tanque 2: 1500
```

```notes
10 = "As duas threads ordenam os dois tanques pelo `id`, então cada uma trava primeiro o menor id."
12 = "Segurar uma trava enquanto toma a outra só é seguro por causa dessa ordem fixa."
34 = "Esta thread leva litros no sentido contrário e ainda trava na mesma ordem."
```

## travas_e_atomicos.rs

```rust
use std::sync::RwLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    let rotas = RwLock::new(vec!["norte", "leste"]);
    let visitas = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..3 {
            s.spawn(|| {
                for _ in 0..100 {
                    let lista = rotas.read().unwrap();
                    if lista.len() >= 2 {
                        visitas.fetch_add(1, Ordering::Relaxed);
                    }
                }
            });
        }
    });
    rotas.write().unwrap().push("sul");
    println!("visitas: {}", visitas.load(Ordering::Relaxed));
    println!("rotas: {:?}", rotas.read().unwrap());
}
```

```output
visitas: 300
rotas: ["norte", "leste", "sul"]
```

```notes
6 = "Um `RwLock` deixa entrar muitos leitores ao mesmo tempo, ou um escritor sozinho."
7 = "Um atômico muda num passo indivisível, sem trava."
14 = "`fetch_add` soma ao número. `Relaxed` basta para uma contagem simples."
20 = "Um escritor espera até não restar nenhum leitor."
```

## incidente-impasse.log

{{quiz:c5-incident-1}}

## incidente-separacao.log

{{quiz:c5-incident-2}}
