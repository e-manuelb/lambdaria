+++
title = "Tempo de vida"
npc = "Mestre Teodoro Prazo"
hello = [
  "Sente-se, e fique de olho no relógio da parede. Toda coisa emprestada aqui tem prazo de devolução, e o compilador lê o prazo antes de você.",
  "Hoje você aprende por que uma referência nunca pode sobreviver ao que ela aponta, como dizer de qual entrada vem um resultado e quando é mais simples ser dono.",
]
after = "No prazo, todas. Agora você sabe ler um erro de tempo de vida como um calendário, não como uma maldição."

[techniques.owner-outlives-reference]
name = "O dono sobrevive à referência"
desc = "Uma referência só pode ser usada enquanto o dono está vivo. Ache onde o dono é liberado e onde a referência é usada pela última vez: a segunda tem que vir antes, ou o programa não compila."

[techniques.name-the-relation]
name = "Dê nome à relação"
desc = "Um nome de tempo de vida como `'a` diz de quais entradas o resultado empresta, não por quanto tempo. Ligue o resultado só às entradas de que ele realmente vem, e deixe as regras de elisão fazerem o resto."

[techniques.own-instead-of-borrow]
name = "Seja dono quando emprestar complica"
desc = "Quando os tempos de vida se acumulam, devolva um valor próprio, dê à struct campos `String` e `Vec`, ou mova dados próprios para a thread. A cópia custa pouco, e a assinatura fica simples."
+++

# Uma referência não sobrevive ao seu dono

- Um valor é liberado quando seu dono sai de escopo, e nenhuma referência a ele pode ser usada depois.
- Essa referência pendurada apontaria para memória liberada, então o Rust se recusa a compilar.
- O compilador compara onde o dono está vivo com onde a referência é usada.

## ideia.md

```md
# Uma referência não sobrevive ao seu dono
- Um valor é liberado quando seu dono sai de escopo. Uma referência usada depois desse momento apontaria para memória liberada: uma referência pendurada.
- C e C++ deixam você escrever isso e falham em tempo de execução. O Rust se recusa a compilar.
- O tempo de vida de uma referência é o trecho de código em que ela ainda pode ser usada. Ele tem que caber dentro do trecho em que o dono está vivo.
- O erro E0597, "does not live long enough", nomeia onde o dono é liberado e o uso posterior da referência. Leia de baixo para cima.
- Saídas: declarar o dono num escopo mais amplo, usar a referência antes de o dono terminar, ou guardar uma cópia própria.
- Tempos de vida são checados em tempo de compilação e não custam nada em tempo de execução.
- Veja o Rust Book, cap. 10.3.
```

## dono_vive_mais.rs

```rust
fn main() {
    let bilhete = String::from("encontro no poco");
    let espia = &bilhete;
    println!("{espia}");
    {
        let rascunho = String::from("temporario");
        let curta = &rascunho;
        println!("{curta} {}", curta.len());
    }
    println!("{}", espia.len());
}
```

```output
encontro no poco
temporario 10
16
```

```notes
3 = "`espia` empresta `bilhete`, que vive até o fim de `main`."
7 = "`curta` empresta `rascunho`, que é liberado na linha 9."
10 = "`espia` continua válida: o dono dela está vivo."
```

## referencia_solta.rs

```rust
fn main() {
    let fora;
    {
        let dentro = String::from("vida curta");
        fora = &dentro;
    }
    println!("{fora}");
}
```

```output
error[E0597]: `dentro` does not live long enough
 --> referencia_solta.rs:5:16
  |
4 |         let dentro = String::from("vida curta");
  |             ------ binding `dentro` declared here
5 |         fora = &dentro;
  |                ^^^^^^^ borrowed value does not live long enough
6 |     }
  |     - `dentro` dropped here while still borrowed
7 |     println!("{fora}");
  |                ---- borrow later used here

For more information about this error, try `rustc --explain E0597`.
error: could not compile `referencia_solta` (bin "referencia_solta") due to 1 previous error
```

```notes
5 = "`fora` empresta `dentro`, que vive só dentro das chaves."
6 = "`dentro` é liberado aqui, e `fora` apontaria para memória liberada."
7 = "Este uso posterior de `fora` é o que o compilador recusa."
```

## incidente-nao-vive-o-bastante.log

{{quiz:c1-incident-1}}

# `'a` nas assinaturas: uma relação, não uma duração

- `fn escolher<'a>(x: &'a str, y: &'a str) -> &'a str` diz: o resultado empresta de `x` e de `y`.
- `'a` é uma etiqueta que liga referências. Ela nunca faz nada viver mais.
- Quem chama recebe o menor dos tempos de vida ligados.

## ideia.md

```md
# `'a` nas assinaturas: uma relação, não uma duração
- Quando uma função devolve uma referência, o compilador precisa saber de qual entrada ela vem, para poder checar o uso do resultado por quem chama.
- `<'a>` declara um nome de tempo de vida, e `&'a str` o coloca numa referência. Duas referências com o mesmo nome ficam ligadas.
- `fn escolher<'a>(principal: &'a str, reserva: &'a str) -> &'a str` diz: o resultado empresta das duas entradas, e só é válido enquanto as duas estão vivas.
- Então `'a` é uma relação entre tempos de vida, não um número de segundos. Escrevê-lo nunca estende a vida de valor nenhum.
- Na chamada, `'a` vira o menor dos dois tempos de vida reais. Usar o resultado depois que o dono mais curto se foi é o erro.
- O corpo decide o que é verdade: uma função que devolve `principal` ou `reserva` empresta das duas, e a assinatura precisa admitir isso.
- Nunca devolva uma referência a uma variável local. A local é liberada quando a função termina, e nenhum `'a` a salva. Devolva o valor próprio.
- Veja o Rust Book, cap. 10.3.
```

```notes
3 = "Um nome sozinho não faz nada. Ele liga as referências que o carregam."
```

## escolhe_porta.rs

```rust
fn escolher<'a>(principal: &'a str, reserva: &'a str) -> &'a str {
    if principal.is_empty() { reserva } else { principal }
}

fn main() {
    let portao = String::from("portao principal");
    let lateral = String::from("porta lateral");
    let escolhida = escolher(&portao, &lateral);
    println!("{escolhida}");
    println!("{}", escolher("", &lateral));
    println!("{portao} {lateral}");
}
```

```output
portao principal
porta lateral
portao principal porta lateral
```

```notes
1 = "`'a` diz: o resultado empresta das duas entradas e dura no máximo o tempo da mais curta."
2 = "Qualquer entrada pode ser devolvida, então o resultado fica ligado às duas."
8 = "Os dois donos estão vivos, então `escolhida` é utilizável."
10 = "Um literal de texto vive o programa inteiro, então serve para qualquer `'a`."
```

## duas_vidas.rs

```rust
fn escolher<'a>(principal: &'a str, reserva: &'a str) -> &'a str {
    if principal.is_empty() { reserva } else { principal }
}

fn main() {
    let principal = String::from("portao principal");
    let escolhida;
    {
        let reserva = String::from("porta lateral");
        escolhida = escolher(&principal, &reserva);
    }
    println!("{escolhida}");
}
```

```output
error[E0597]: `reserva` does not live long enough
  --> duas_vidas.rs:10:42
   |
 9 |         let reserva = String::from("porta lateral");
   |             ------- binding `reserva` declared here
10 |         escolhida = escolher(&principal, &reserva);
   |                                          ^^^^^^^^ borrowed value does not live long enough
11 |     }
   |     - `reserva` dropped here while still borrowed
12 |     println!("{escolhida}");
   |                --------- borrow later used here

For more information about this error, try `rustc --explain E0597`.
error: could not compile `duas_vidas` (bin "duas_vidas") due to 1 previous error
```

```notes
1 = "Um só `'a` para as duas entradas e para o resultado."
10 = "`escolhida` pode viver só o tempo do mais curto entre `principal` e `reserva`."
11 = "`reserva` termina aqui, então `escolhida` ficaria pendurada."
12 = "O uso posterior que falha."
```

## armadilha.rs

{{quiz:c2-trap-1}}

# As regras de elisão

- A maioria das assinaturas não precisa de `'a`: o compilador o preenche por três regras fixas.
- Uma entrada de referência: a saída empresta dela. Um método com `&self`: de `self`.
- Outros casos, como duas entradas e nenhum `&self`: escreva o tempo de vida.

## ideia.md

```md
# As regras de elisão
- Você raramente escreve `'a` porque o compilador o preenche por três regras, aplicadas nesta ordem.
- Regra 1: cada parâmetro de referência ganha seu próprio tempo de vida.
- Regra 2: se há exatamente um tempo de vida de entrada, a saída o recebe. `fn primeira_parte(texto: &str) -> &str` é `fn primeira_parte<'a>(texto: &'a str) -> &'a str`.
- Regra 3: num método com `&self` ou `&mut self`, a saída recebe o tempo de vida de `self`, mesmo que outras referências entrem.
- Se a saída continua desconhecida depois das regras, o compilador para com E0106, "missing lifetime specifier", e sugere onde nomear um.
- As regras só escrevem o que você escreveria. Onde adivinham errado, escreva o tempo de vida você mesmo.
- Uma função sem entrada de referência não tem o que emprestar: devolva um valor próprio, ou `&'static str` para um literal.
- Veja o Rust Book, cap. 10.3.
```

## elisao.rs

```rust
fn primeira_parte(texto: &str) -> &str {
    texto.split('-').next().unwrap_or(texto)
}

struct Portao {
    nome: String,
}

impl Portao {
    fn rotulo(&self, _prefixo: &str) -> &str {
        &self.nome
    }
}

fn main() {
    let codigo = String::from("norte-portao-7");
    println!("{}", primeira_parte(&codigo));
    let portao = Portao { nome: String::from("norte") };
    println!("{}", portao.rotulo("portao:"));
}
```

```output
norte
norte
```

```notes
1 = "Uma referência entra, uma sai: a regra 2 as liga, e nenhum `'a` é escrito."
10 = "Um método `&self`: a regra 3 liga a saída a `self`, não a `_prefixo`."
```

## duas_entradas.rs

```rust
fn escolher(principal: &str, reserva: &str) -> &str {
    if principal.is_empty() { reserva } else { principal }
}

fn main() {
    println!("{}", escolher("", "porta lateral"));
}
```

```output
error[E0106]: missing lifetime specifier
 --> duas_entradas.rs:1:48
  |
1 | fn escolher(principal: &str, reserva: &str) -> &str {
  |                        ----           ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `principal` or `reserva`
help: consider introducing a named lifetime parameter
  |
1 | fn escolher<'a>(principal: &'a str, reserva: &'a str) -> &'a str {
  |            ++++             ++                ++          ++

For more information about this error, try `rustc --explain E0106`.
error: could not compile `duas_entradas` (bin "duas_entradas") due to 1 previous error
```

```notes
1 = "Duas referências de entrada e nenhum `&self`: nenhuma regra diz de qual delas o resultado empresta."
```

## incidente-vida-ambigua.log

{{quiz:c3-incident-1}}

# Structs que guardam referências

- Uma struct com um campo `&str` precisa de um parâmetro de tempo de vida: `struct Pista<'a>`.
- A struct não pode sobreviver ao texto para o qual o campo aponta.
- Quando isso atrapalha, faça do campo uma `String`.

## ideia.md

```md
# Structs que guardam referências
- Um campo de referência precisa de um nome para o tempo de vida: `struct Pista<'a> { lugar: &'a str }`. Isso diz que uma `Pista` não pode sobreviver ao texto para o qual aponta.
- No `impl`, escreva `impl Pista<'_>` quando não precisar nomeá-lo de novo, ou `impl<'a> Pista<'a>` quando um método precisar.
- Emprestar é barato: sem cópia e sem alocação. Serve para visões de vida curta, como um analisador que devolve pedaços da sua entrada.
- O preço é que a struct fica presa ao dono do texto: não pode ser devolvida pela função que criou o texto, nem guardada para depois.
- Uma struct própria, com campos `String` e `Vec`, não tem parâmetro de tempo de vida e pode ir a qualquer lugar. Um `to_string()` costuma custar menos que o código para evitá-lo.
- Se os erros de tempo de vida crescem a cada correção, pare de acrescentar `'a` e pergunte se os dados deveriam ser próprios.
- Veja o Rust Book, cap. 10.3.
```

```notes
7 = "Mais `'a` depois de cada correção é o sinal para ser dono dos dados."
```

## pista_emprestada.rs

```rust
struct Pista<'a> {
    lugar: &'a str,
    dica: &'a str,
}

impl Pista<'_> {
    fn descrever(&self) -> String {
        format!("{}: {}", self.lugar, self.dica)
    }
}

fn main() {
    let registro = String::from("porao|uma lampada pende baixo");
    let (lugar, dica) = registro.split_once('|').unwrap();
    let pista = Pista { lugar, dica };
    println!("{}", pista.descrever());
    println!("{}", registro.len());
}
```

```output
porao: uma lampada pende baixo
29
```

```notes
1 = "`'a` é um parâmetro da struct: uma `Pista` não pode sobreviver ao seu texto."
14 = "`lugar` e `dica` são fatias de `registro`, não cópias."
17 = "`registro` só é lido aqui, então o empréstimo está certo. Alterá-lo não estaria."
```

## pista_dona.rs

```rust
struct Pista {
    lugar: String,
    dica: String,
}

fn carregar(registro: &str) -> Pista {
    let (lugar, dica) = registro.split_once('|').unwrap();
    Pista { lugar: lugar.to_string(), dica: dica.to_string() }
}

fn main() {
    let pista = {
        let registro = String::from("porao|uma lampada pende baixo");
        carregar(&registro)
    };
    println!("{}: {}", pista.lugar, pista.dica);
}
```

```output
porao: uma lampada pende baixo
```

```notes
2 = "`String` é dona do seu texto, então a struct não precisa de parâmetro de tempo de vida."
8 = "`to_string` copia o texto para fora da entrada emprestada."
15 = "`registro` é liberado aqui, e `pista` está bem: é dona do que guarda."
```

## incidente-refatoracao.log

{{quiz:c4-incident-1}}

# Extra: `'static` e `spawn`

- `&'static` significa que a referência pode viver o programa inteiro. Literais de texto são `&'static str`.
- `T: 'static` significa que o tipo não guarda dados emprestados de vida mais curta. Uma `String` própria serve.
- `thread::spawn` e `tokio::spawn` exigem `'static` porque o novo trabalho pode sobreviver à função que o iniciou.

## ideia.md

```md
# `'static` e `spawn`
- `&'static str` é uma referência válida durante toda a execução do programa. Um literal de texto é uma: o texto fica guardado dentro do próprio programa.
- Um limite `T: 'static` é diferente: não diz que o valor vive para sempre, diz que o tipo não contém referências que possam expirar. Uma `String`, um `Vec<u32>` ou uma struct de campos próprios passam.
- `thread::spawn` e `tokio::spawn` pedem closures ou futuros `'static`: o novo trabalho pode continuar rodando depois que a função que o iniciou retornou, então não pode guardar referências às locais dela.
- O erro E0373 ("closure may outlive the current function") ou E0521 ("borrowed data escapes") é o compilador impondo isso. O texto de ajuda sugere `move`.
- `move` entrega as variáveis capturadas à closure. Para continuar usando os dados, faça `clone()` antes, ou compartilhe-os com um clone de `Arc`.
- `thread::scope` é o outro caminho: as threads dentro do escopo são esperadas antes de ele terminar, então podem emprestar.
- Não conserte um erro de `'static` vazando memória ou criando um global. Mova dados próprios para dentro.
- Veja no Lambdaria: em `crates/server/src/rooms.rs`, `leave` faz `Arc::clone(self)` antes de `tokio::spawn(async move { ... })`, então a tarefa adiada é dona do seu manipulador e não empresta nada.
- Veja o Rust Book, cap. 10.3 e 16.1.
```

```notes
3 = "Aqui `'static` fala do que o tipo guarda, não de quanto o valor vive."
```

## estatico_e_dono.rs

```rust
use std::thread;

fn faixa() -> &'static str {
    "Lambdaria"
}

fn main() {
    let titulo = faixa();
    let nomes = vec![String::from("lia"), String::from("mia")];
    let trabalhador = thread::spawn(move || format!("{titulo}: {}", nomes.join("+")));
    println!("{}", trabalhador.join().unwrap());
}
```

```output
Lambdaria: lia+mia
```

```notes
3 = "Um literal fica guardado no programa, então devolver `&'static str` é seguro."
10 = "`move` entrega `nomes` à thread. `titulo` é `'static` e `nomes` é próprio, então o `spawn` aceita."
```

## spawn_empresta.rs

```rust
use std::thread;

fn main() {
    let nomes = vec![String::from("lia"), String::from("mia")];
    let trabalhador = thread::spawn(|| println!("{}", nomes.len()));
    trabalhador.join().unwrap();
}
```

```output
error[E0373]: closure may outlive the current function, but it borrows `nomes`, which is owned by the current function
 --> spawn_empresta.rs:5:37
  |
5 |     let trabalhador = thread::spawn(|| println!("{}", nomes.len()));
  |                                     ^^                ----- `nomes` is borrowed here
  |                                     |
  |                                     may outlive borrowed value `nomes`
  |
note: function requires argument type to outlive `'static`
 --> spawn_empresta.rs:5:23
  |
5 |     let trabalhador = thread::spawn(|| println!("{}", nomes.len()));
  |                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: to force the closure to take ownership of `nomes` (and any other referenced variables), use the `move` keyword
  |
5 |     let trabalhador = thread::spawn(move || println!("{}", nomes.len()));
  |                                     ++++

For more information about this error, try `rustc --explain E0373`.
error: could not compile `spawn_empresta` (bin "spawn_empresta") due to 1 previous error
```

```notes
5 = "A closure só empresta `nomes`, mas a thread pode sobreviver às variáveis de `main`."
```

## incidente-fio.log

{{quiz:c5-incident-1}}
