+++
title = "Ponteiros inteligentes"
npc = "Mestra Íris Ponteira"
hello = [
  "Entre, e cuidado com as cordas. Alguns destes nós prendem uma coisa a um só dono, e outros prendem muitas mãos ao mesmo prêmio.",
  "Hoje você aprende onde o Box guarda as coisas, como o Rc conta seus donos, quando o RefCell deixa você mudar o que é compartilhado e por que dois ponteiros que se seguram nunca se soltam.",
]
after = "Contado, compartilhado e solto. Agora você sabe dizer quem é dono de uma coisa e quem só aponta para ela."

[techniques.box-the-recursion]
name = "Ponha um Box na recursão"
desc = "Um tipo que contém a si mesmo precisa de um `Box` no meio do laço, para o compilador saber o tamanho: um ponteiro. Ponha o `Box` no campo que leva ao próximo valor."

[techniques.share-with-rc-clone]
name = "Compartilhe com `Rc::clone`"
desc = "Quando várias partes precisam ser donas de um valor, dê a cada uma um `Rc::clone`. Ele copia um ponteiro, não os dados, e o valor vive até o último dono sumir. Entre threads, use `Arc`."

[techniques.short-refcell-borrows]
name = "Empréstimos curtos no `RefCell`"
desc = "Um `RefCell` checa a regra do empréstimo enquanto o programa roda. Pegue `borrow_mut()` para um único comando, solte o guard antes de chamar outro código e use `try_borrow_mut` quando um choque é possível."

[techniques.weak-for-back-links]
name = "`Weak` para o caminho de volta"
desc = "Onde os elos vão nos dois sentidos, o lado dono segura `Rc` e o caminho de volta segura `Weak`. Nenhum ciclo se forma, e `upgrade` diz se o outro lado ainda está vivo."
+++

# `Box<T>`: um valor no heap

- `Box<T>` põe um valor no heap e guarda um ponteiro para ele na pilha.
- Um tipo que contém a si mesmo precisa de um `Box`, ou o tamanho dele não teria fim.
- Um `Box` é dono do valor: quando o box é liberado, o valor também é.

## ideia.md

```md
# `Box<T>`: um valor no heap
- Um ponteiro inteligente é uma struct que age como ponteiro e também é dona de algo. `Box<T>` é o mais simples: guarda um `T` no heap e um ponteiro de tamanho fixo na pilha.
- Um `Box` é dono do que aponta. Quando o `Box` sai de escopo, o valor é liberado e a memória volta, sem nenhuma chamada sua.
- `*caixa` segue o ponteiro até o valor. As chamadas de método seguem por você, então raramente se escreve o `*`.
- O compilador precisa saber o tamanho de todo tipo. Um `enum` que contém a si mesmo, como um elo de corrente que guarda o próximo elo, não tem tamanho: erro E0072, "recursive type has infinite size".
- `Box<Corrente>` tem tamanho conhecido, um ponteiro, então `Elo(u32, Box<Corrente>)` cabe. A corrente cresce no heap, um box por elo.
- Outros usos: mover um valor grande sem copiar seus bytes, e `Box<dyn Trait>` quando o tipo concreto é escolhido em tempo de execução.
- Um `Box` é um dono só. Para compartilhar um valor entre vários donos, veja o próximo capítulo.
- Veja o Rust Book, cap. 15.1.
```

## caixa_corrente.rs

```rust
use std::mem::size_of;

#[derive(Debug)]
enum Corrente {
    Elo(u32, Box<Corrente>),
    Fim,
}

fn total(corrente: &Corrente) -> u32 {
    match corrente {
        Corrente::Elo(moedas, resto) => moedas + total(resto),
        Corrente::Fim => 0,
    }
}

fn main() {
    let corrente = Corrente::Elo(5, Box::new(Corrente::Elo(3, Box::new(Corrente::Fim))));
    println!("{}", total(&corrente));
    println!("{corrente:?}");
    println!("{} {}", size_of::<Box<Corrente>>(), size_of::<Corrente>());
    let caixa = Box::new(40);
    println!("{}", *caixa + 2);
}
```

```output
8
Elo(5, Elo(3, Fim))
8 16
42
```

```notes
5 = "O elo guarda o próximo elo atrás de um `Box`, então o tamanho é conhecido: um `u32` e um ponteiro."
11 = "`resto` é uma referência a um `Box<Corrente>`, e é aceita onde se espera `&Corrente`."
20 = "Um `Box<Corrente>` é um ponteiro, 8 bytes numa máquina de 64 bits; uma `Corrente` tem 16, o `u32` e esse ponteiro."
22 = "`*caixa` lê o `40` que está atrás do box."
```

## corrente_infinita.rs

```rust
enum Corrente {
    Elo(u32, Corrente),
    Fim,
}

fn main() {
    let _corrente = Corrente::Fim;
}
```

```output
error[E0072]: recursive type `Corrente` has infinite size
 --> corrente_infinita.rs:1:1
  |
1 | enum Corrente {
  | ^^^^^^^^^^^^^
2 |     Elo(u32, Corrente),
  |              -------- recursive without indirection
  |
help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle
  |
2 |     Elo(u32, Box<Corrente>),
  |              ++++        +

For more information about this error, try `rustc --explain E0072`.
error: could not compile `corrente_infinita` (bin "corrente_infinita") due to 1 previous error
```

```notes
2 = "Uma `Corrente` dentro de uma `Corrente` dentro de uma `Corrente`: o tamanho não tem fim."
```

# `Rc<T>`: vários donos, um valor

- `Rc<T>` deixa vários donos compartilharem um valor, e uma contagem diz quantos são.
- `Rc::clone` copia o ponteiro e soma um à contagem, nunca os dados.
- O valor é liberado quando a contagem chega a zero. Um `Rc` dá acesso só de leitura.

## ideia.md

```md
# `Rc<T>`: vários donos, um valor
- Com `Box<T>` há um dono. Quando duas partes do programa precisam manter o mesmo valor vivo, e nenhuma sabe qual termina por último, use `Rc<T>`, um ponteiro com contagem de referências.
- `Rc::new(valor)` começa a contagem em 1. `Rc::clone(&rc)` cria outro dono e soma 1. Copia um ponteiro, não os dados, então é barato.
- Cada `Rc` que sai de escopo tira 1. Em 0 o valor é liberado. `Rc::strong_count(&rc)` mostra o número.
- Escreva `Rc::clone(&a)` em vez de `a.clone()`: a forma longa avisa o leitor de que nenhum dado é copiado.
- Um `Rc<T>` dá só `&T`. Muitos donos podem ler, e nenhum pode mudar o valor, ou a regra de um escritor só quebraria. O erro E0596 diz isso.
- `Rc` é para uma thread só. O compilador se recusa a enviá-lo a outra; para threads, veja `Arc` no capítulo extra.
- Veja no Lambdaria: `ContentCache`, em `crates/client/src/content.rs`, guarda cada outline e cada lição como `Rc<Outline>` ou `Rc<LessonView>`. `put_lesson` guarda um `Rc` e devolve um clone, então o cache e quem chamou leem a mesma lição sem copiá-la.
- Veja o Rust Book, cap. 15.4.
```

## rolo_compartilhado.rs

```rust
use std::rc::Rc;

fn main() {
    let rolo = Rc::new(String::from("encontro ao amanhecer"));
    println!("{}", Rc::strong_count(&rolo));
    let para_batedor = Rc::clone(&rolo);
    {
        let para_guarda = Rc::clone(&rolo);
        println!("{} {}", Rc::strong_count(&rolo), para_guarda.len());
    }
    println!("{}", Rc::strong_count(&rolo));
    drop(para_batedor);
    println!("{} {}", Rc::strong_count(&rolo), rolo);
}
```

```output
1
3 21
2
1 encontro ao amanhecer
```

```notes
4 = "Contagem 1: `rolo` é o único dono."
6 = "Um clone: o mesmo texto, contagem 2."
8 = "Um terceiro dono, dentro das chaves."
9 = "Contagem 3. O tamanho é lido pelo clone."
11 = "As chaves acabaram e `para_guarda` foi liberado: volta a 2."
12 = "`drop` encerra `para_batedor` antes da hora."
13 = "Volta a 1. O texto só é liberado quando `rolo` também sai."
```

## rc_so_leitura.rs

```rust
use std::rc::Rc;

fn main() {
    let lista = Rc::new(vec![String::from("lia")]);
    let copia = Rc::clone(&lista);
    lista.push(String::from("mia"));
    println!("{}", copia.len());
}
```

```output
error[E0596]: cannot borrow data in an `Rc` as mutable
 --> rc_so_leitura.rs:6:5
  |
6 |     lista.push(String::from("mia"));
  |     ^^^^^ cannot borrow as mutable
  |
  = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Rc<Vec<String>>`

For more information about this error, try `rustc --explain E0596`.
error: could not compile `rc_so_leitura` (bin "rc_so_leitura") due to 1 previous error
```

```notes
6 = "`lista` é compartilhada com `copia`, então o `Rc` não dá `&mut`."
```

# `RefCell<T>`: as regras de empréstimo em tempo de execução

- `RefCell<T>` deixa você mudar um valor por um `&` compartilhado, e checa as regras de empréstimo em tempo de execução.
- `borrow()` e `borrow_mut()` devolvem guards, e cada guard é um empréstimo até ser liberado.
- Quebre a regra e o programa entra em panic em vez de falhar na compilação.

## ideia.md

```md
# `RefCell<T>`: as regras de empréstimo em tempo de execução
- A regra do compilador é: muitos leitores ou um escritor. Às vezes ele não consegue provar que a regra vale, mesmo valendo. `RefCell<T>` leva a checagem para o tempo de execução.
- `celula.borrow()` devolve um guard `Ref<T>`, e `celula.borrow_mut()` um `RefMut<T>`. O guard é o empréstimo: ele acaba quando o guard é liberado.
- Isso é mutabilidade interior: um método que recebe `&self` ainda pode mudar o que está dentro de um `RefCell`.
- Qualquer número de guards `borrow()`, ou um guard `borrow_mut()`, nunca os dois.
- Quebre-a e a chamada entra em panic, com `RefCell already borrowed` ou `RefCell already mutably borrowed` como mensagem. `try_borrow` e `try_borrow_mut` devolvem um `Result` em vez disso.
- Um panic em produção é um bug que o compilador não pegou. Mantenha os guards curtos: pegue `borrow_mut()` para um único comando.
- `Rc<RefCell<T>>` é um par comum: vários donos, e cada um pode mudar o valor.
- Veja o Rust Book, cap. 15.5.
```

## visitas_da_porta.rs

```rust
use std::cell::RefCell;

struct Porta {
    nome: String,
    visitas: RefCell<Vec<String>>,
}

impl Porta {
    fn bater(&self, quem: &str) {
        self.visitas.borrow_mut().push(quem.to_string());
    }
}

fn main() {
    let porta = Porta { nome: String::from("leste"), visitas: RefCell::new(Vec::new()) };
    porta.bater("lia");
    porta.bater("mia");
    println!("{}: {:?}", porta.nome, porta.visitas.borrow());
    let lendo = porta.visitas.borrow();
    println!("{}", porta.visitas.try_borrow_mut().is_err());
    println!("{}", lendo.len());
}
```

```output
leste: ["lia", "mia"]
true
2
```

```notes
5 = "Um campo `RefCell`: `&self` basta para mudá-lo."
19 = "`lendo` fica vivo até o fim de `main`."
20 = "Enquanto ele vive, `try_borrow_mut` dá um erro, não um panic."
```

## emprestimo_duplo.rs

```rust
use std::cell::RefCell;

fn main() {
    let livro = RefCell::new(vec![10, 20]);
    let primeiro = livro.borrow();
    println!("{}", primeiro.len());
    livro.borrow_mut().push(30);
    println!("{}", primeiro.len());
}
```

```output
2

thread 'main' panicked at emprestimo_duplo.rs:7:11:
RefCell already borrowed
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
5 = "`primeiro` é um leitor que continua vivo."
7 = "Um escritor é pedido com um leitor vivo: panic."
```

## armadilha.rs

{{quiz:c3-trap-1}}

## incidente-emprestimo-ocupado.log

{{quiz:c3-incident-1}}

# `Weak<T>`, ciclos e `Drop`

- Dois `Rc` que se seguram nunca chegam a zero: a memória vaza.
- `Weak<T>` aponta para um valor sem ser dono dele.
- `Drop` roda uma função quando um valor é liberado.

## ideia.md

```md
# `Weak<T>`, ciclos e `Drop`
- A trait `Drop` tem um método, `drop`, que roda quando um valor é liberado. Ele mostra o fim de um valor.
- Se `a` guarda um `Rc` para `b` e `b` guarda um `Rc` para `a`, cada contagem fica em 1 depois que as variáveis somem. Nenhum dos valores é liberado: um ciclo de referências.
- Um vazamento é memória que nunca é liberada. O Rust seguro permite, e um servidor que vaza a cada requisição só cresce.
- `Rc::downgrade(&rc)` cria um `Weak<T>`. Ele não soma à contagem forte, então não mantém o valor vivo.
- `weak.upgrade()` devolve um `Option<Rc<T>>`: `Some` se o valor está vivo, `None` se foi liberado.
- O lado dono segura `Rc`, e o caminho de volta segura `Weak`: um pai é dono dos filhos, um filho só conhece o pai.
- `drop(valor)` libera um valor antes da hora. O `drop` de uma struct roda primeiro, e depois os campos são liberados.
- Veja o Rust Book, cap. 15.3 e 15.6.
```

## elo_de_volta.rs

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Sala {
    nome: String,
    pai: RefCell<Weak<Sala>>,
    portas: RefCell<Vec<Rc<Sala>>>,
}

impl Drop for Sala {
    fn drop(&mut self) {
        println!("{} fechada", self.nome);
    }
}

fn sala(nome: &str) -> Rc<Sala> {
    Rc::new(Sala {
        nome: nome.to_string(),
        pai: RefCell::new(Weak::new()),
        portas: RefCell::new(Vec::new()),
    })
}

fn main() {
    let salao = sala("salão");
    let porao = sala("porão");
    *porao.pai.borrow_mut() = Rc::downgrade(&salao);
    salao.portas.borrow_mut().push(Rc::clone(&porao));
    println!("{} {}", Rc::strong_count(&porao), Rc::weak_count(&salao));
    if let Some(acima) = porao.pai.borrow().upgrade() {
        println!("pai: {}", acima.nome);
    }
    drop(salao);
    println!("{}", porao.pai.borrow().upgrade().is_none());
}
```

```output
2 1
pai: salão
salão fechada
true
porão fechada
```

```notes
6 = "O caminho para cima é um `Weak`: ele não é dono do pai."
29 = "`porao` tem 2 donos; `salao` tem 1 ponteiro fraco."
33 = "`salao` não tem outro dono, então fecha aqui."
34 = "Agora `upgrade` dá `None`, e nada fica pendurado."
```

## ciclo_vazando.rs

```rust
use std::cell::RefCell;
use std::rc::Rc;

struct Posto {
    nome: String,
    proximo: RefCell<Option<Rc<Posto>>>,
}

impl Drop for Posto {
    fn drop(&mut self) {
        println!("{} liberado", self.nome);
    }
}

fn posto(nome: &str) -> Rc<Posto> {
    Rc::new(Posto { nome: nome.to_string(), proximo: RefCell::new(None) })
}

fn main() {
    let norte = posto("norte");
    let sul = posto("sul");
    *norte.proximo.borrow_mut() = Some(Rc::clone(&sul));
    *sul.proximo.borrow_mut() = Some(Rc::clone(&norte));
    println!("{} {}", Rc::strong_count(&norte), Rc::strong_count(&sul));
    drop(norte);
    drop(sul);
    println!("fim do main");
}
```

```output
2 2
fim do main
```

```notes
23 = "Cada posto agora é dono do outro: um ciclo."
26 = "As duas contagens ficam em 1, e nenhuma linha `liberado` aparece."
```

## incidente-ciclo-vazando.log

{{quiz:c4-incident-1}}

# Extra: `Arc`, `Cell` e quando `Rc<RefCell<T>>` é um aviso

- `Arc<T>` é o `Rc<T>` das threads: a contagem dele é atômica.
- `Cell<T>` muda valores `Copy` pequenos por `&`, copiando-os para dentro e para fora.
- Muito `Rc<RefCell<T>>` num desenho costuma significar que ninguém é dono dos dados.

## ideia.md

```md
# Extra: `Arc`, `Cell` e quando `Rc<RefCell<T>>` é um aviso
- `Arc<T>` é o `Rc<T>` com contagem atômica, seguro para compartilhar entre threads. Cada clone custa um pouco mais. Um `Rc` movido para `thread::spawn` falha com "cannot be sent between threads safely" (E0277).
- `Arc<T>` dá só `&T`, como o `Rc`. Para mudar o valor a partir de várias threads, junte-o a uma trava: `Arc<Mutex<T>>`.
- `thread::spawn` precisa de dados que a thread possua, então cada thread recebe seu próprio `Arc::clone`, movido para dentro.
- Veja no Lambdaria: `ContentStore::load_active`, em `crates/server/src/content/store.rs`, devolve um `Option<Arc<Catalog>>`, e o `AppState`, em `crates/server/src/lib.rs`, o guarda no campo `catalog`. Uma requisição que precisa do catálogo clona o ponteiro, nunca o catálogo, e o catálogo é liberado quando o último clone sai.
- `Cell<T>` é mutabilidade interior para valores `Copy` pequenos: `get` copia o valor para fora e `set` põe um novo. Não há guard, nem panic, nem referência para dentro da célula.
- `RefCell<T>` é para valores maiores e deixa você emprestar de dentro deles, ao preço da checagem em tempo de execução.
- `Rc<RefCell<T>>` funciona, mas muito dele é um aviso: ninguém é claramente dono dos dados, e qualquer código pode mudá-los a qualquer hora. Um panic de empréstimo duplo é onde o desenho aparece.
- Antes de recorrer a ele, tente um dono só que passa `&mut` para baixo, mover os dados para a struct que os usa, ou enviar mensagens em vez de compartilhar.
- Compartilhe dados mutáveis de propósito, num lugar pequeno, não como padrão.
- Veja o Rust Book, cap. 15.4 e 16.3.
```

## contador_arc.rs

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let pontos = Arc::new(Mutex::new(0));
    let mut operarios = Vec::new();
    for rodada in 1..=3 {
        let pontos = Arc::clone(&pontos);
        operarios.push(thread::spawn(move || {
            *pontos.lock().unwrap() += rodada * 10;
        }));
    }
    for operario in operarios {
        operario.join().unwrap();
    }
    println!("{} {}", *pontos.lock().unwrap(), Arc::strong_count(&pontos));
}
```

```output
60 1
```

```notes
5 = "Um `Mutex` dentro de um `Arc`: compartilhado, e um escritor de cada vez."
8 = "Um novo `Arc` para cada thread, um clone do ponteiro."
9 = "`move` entrega esse clone à thread."
10 = "`lock()` deixa uma thread por vez mudar o número."
16 = "Depois dos joins só `pontos` é dono do valor, então a contagem é 1 e a soma é 10 + 20 + 30."
```

## lampada_cell.rs

```rust
use std::cell::Cell;

struct Lampada {
    acesa: Cell<bool>,
    viradas: Cell<u32>,
}

impl Lampada {
    fn alternar(&self) {
        self.acesa.set(!self.acesa.get());
        self.viradas.set(self.viradas.get() + 1);
    }
}

fn main() {
    let lampada = Lampada { acesa: Cell::new(false), viradas: Cell::new(0) };
    lampada.alternar();
    lampada.alternar();
    lampada.alternar();
    println!("{} {}", lampada.acesa.get(), lampada.viradas.get());
}
```

```output
true 3
```

```notes
4 = "Um `Cell` guarda um valor `Copy` pequeno."
9 = "`&self` basta: não precisa de `&mut`."
10 = "`get` copia o valor para fora e `set` escreve um novo: não existe guard."
```

## incidente-rc-na-thread.log

{{quiz:c5-incident-1}}
