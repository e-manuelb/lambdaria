+++
title = "Do cargo new a um programa rodando"
npc = "Mestra Cora Ferrugem"
hello = [
  "Bem-vindo à oficina. Aqui tudo começa com um comando e um arquivo.",
  "Vamos fazer um programa e aprender a ler o que o compilador diz.",
]
after = "Bom. Quando o compilador reclamar, leia devagar. Quase sempre ele está certo."

[techniques.read-the-first-error]
name = "Ler o primeiro erro primeiro"
desc = "Corrija a primeira mensagem que o compilador mostra e compile de novo: as seguintes costumam ser consequência da mesma causa."

[techniques.shadow-instead-of-mut]
name = "Shadowing em vez de mut"
desc = "Quando um valor só muda de forma em etapas, um novo `let` com o mesmo nome o mantém imutável. Use `mut` para o valor que muda de verdade, no lugar."

[techniques.cargo-check-first]
name = "cargo check antes do cargo run"
desc = "O `cargo check` roda as verificações do compilador sem gerar binário, então responde mais cedo. Rode o programa quando ele passar."
+++

# Um projeto com o Cargo

- O `cargo new` escreve uma pasta com um `Cargo.toml` e um `src/main.rs`.
- O programa começa no `fn main`, e o `println!` imprime uma linha.
- O `cargo run` compila o projeto e o executa.

## ideia.md

```md
# Um projeto com o Cargo
- `cargo new lambda_app` cria a pasta, um `Cargo.toml` e o `src/main.rs`.
- O `Cargo.toml` nomeia o pacote, a edição e as dependências.
- Um binário começa no `fn main`. O `!` do `println!` marca uma macro.
- O `cargo run` compila o projeto e executa o resultado.
- O primeiro build acrescenta o `Cargo.lock` e a pasta `target/`.
- Veja no Lambdaria: o `Cargo.toml` da raiz lista os crates, e o `crates/server/src/main.rs` tem o `main` do servidor. Veja o Rust Book, cap. 1.
```

```notes
2 = "O Cargo também inicia um repositório Git, a menos que você já esteja dentro de um."
4 = "Uma macro vira código durante a compilação, e é assim que ela confere a string de formato."
6 = "O `target/` é saída de build. Fora do Git; o `cargo new` já cuida disso."
```

```panel
kind = "table"
title = "O que o projeto tem"
header = ["Caminho", "Papel"]
rows = [
  ["`Cargo.toml`", "nome do pacote, edição, dependências"],
  ["`src/main.rs`", "o ponto de entrada, com o `fn main`"],
  ["`Cargo.lock`", "as versões exatas, depois do primeiro build"],
  ["`target/`", "saída do build"],
]
```

## primeiro_programa.rs

```rust
// src/main.rs, o arquivo que o cargo new escreve
fn main() {
    println!("Ola, Lambdaria!");
    println!("2 + 3 = {}", 2 + 3);
}
```

```output
Ola, Lambdaria!
2 + 3 = 5
```

```notes
2 = "Todo binário começa no `main`. Aqui ele não recebe nada e não devolve nada."
4 = "Cada `{}` pega o próximo argumento e o imprime para gente ler."
```

# Bindings

- O `let` liga um nome a um valor, e um binding é imutável, a menos que diga `mut`.
- Shadowing é um novo `let` com o mesmo nome. Ele pode mudar o tipo.
- O `const` pede um tipo e um valor conhecido na compilação.

## ideia.md

```md
# Bindings
- O `let` liga um nome a um valor. Ele é imutável, a menos que você escreva `let mut`.
- Mudar um binding imutável é erro de build, não surpresa em tempo de execução.
- Shadowing: um novo `let` reaproveita o nome e pode mudar o tipo.
- O shadowing termina com o bloco, e o binding de fora volta.
- Um `const` pede um tipo, um valor conhecido na compilação e um nome em MAIUSCULAS.
- Veja o Rust Book, cap. 3.
```

```notes
3 = "O `mut` muda o valor no lugar. Nunca muda o tipo."
4 = "Para transformar um valor em etapas, faça shadowing: cada etapa fica imutável."
6 = "Um `const` vive o programa inteiro e pode ficar fora de qualquer função."
```

```panel
kind = "table"
title = "mut ou shadowing"
header = ["Pergunta", "`mut`", "Shadowing"]
rows = [
  ["Mesmo binding?", "sim", "não, um novo"],
  ["O tipo pode mudar?", "não", "sim"],
  ["Imutável depois?", "não", "sim"],
]
```

## ligacoes.rs

```rust
const MAX_VIDAS: u32 = 3;

fn main() {
    let pontos = 10;
    let mut vidas = MAX_VIDAS;
    vidas -= 1;

    let pontos = pontos * 2;
    {
        let pontos = "interno";
        println!("bloco: {pontos}");
    }
    let rotulo = "nivel";
    let rotulo = rotulo.len();
    println!("pontos: {pontos}, vidas: {vidas}, rotulo: {rotulo}");
}
```

```output
bloco: interno
pontos: 20, vidas: 2, rotulo: 5
```

```notes
1 = "O tipo é obrigatório, e o nome fica em MAIUSCULAS."
6 = "Só é permitido porque `vidas` foi declarada com `mut`."
8 = "Um novo binding chamado `pontos`. O antigo fica escondido, não muda."
10 = "Dentro do bloco, `pontos` é texto. Ele termina com o bloco."
14 = "O tipo muda de texto para número, o que o `mut` não conseguiria."
```

## armadilha.rs

{{quiz:c2-trap-1}}

# Lendo o compilador

- Um erro tem código, mensagem, span e, muitas vezes, um `help`.
- Leia o primeiro erro primeiro, corrija e compile de novo.
- O `cargo check` roda as verificações e para antes de gerar o binário.

## ideia.md

```md
# Lendo o compilador
- Um erro tem código (`E0384`), mensagem, span (`arquivo:linha:coluna`) e, muitas vezes, um `help`.
- Leia o primeiro erro primeiro. Corrija e compile de novo: os seguintes costumam vir da mesma causa.
- O `rustc --explain E0384` imprime uma explicação longa desse código.
- O `cargo check` roda as verificações do compilador e para antes de gerar o binário.
- Um warning não para o build. Trate como um erro que ainda não aconteceu.
- Veja o Rust Book, cap. 1.
```

```notes
3 = "Muitos erros têm uma raiz só: uma declaração errada quebra toda linha que a usa."
4 = "Nenhum binário é escrito, então termina antes do `cargo build`. Rode o `cargo run` quando passar."
```

## sem_mut.rs

```rust
fn main() {
    let vidas = 3;
    vidas = vidas - 1;
    println!("vidas: {vidas}");
}
```

```output
error[E0384]: cannot assign twice to immutable variable `vidas`
 --> sem_mut.rs:3:5
  |
2 |     let vidas = 3;
  |         ----- first assignment to `vidas`
3 |     vidas = vidas - 1;
  |     ^^^^^^^^^^^^^^^^^ cannot assign twice to immutable variable
  |
help: consider making this binding mutable
  |
2 |     let mut vidas = 3;
  |         +++

For more information about this error, try `rustc --explain E0384`.
error: could not compile `sem_mut` (bin "sem_mut") due to 1 previous error
```

```notes
3 = "O span aponta para cá, e o `help` mostra a correção: acrescentar `mut`."
```

## dois_erros.rs

```rust
fn main() {
    let vidaa = 10;
    let bonus = 2;
    println!("{vida}");
    let total = vida + bonus;
    println!("{}", total * 2);
}
```

```output
error[E0425]: cannot find value `vida` in this scope
 --> dois_erros.rs:4:16
  |
4 |     println!("{vida}");
  |                ^^^^ not found in this scope
  |
help: a local variable with a similar name exists
  |
4 |     println!("{vidaa}");
  |                    +

error[E0425]: cannot find value `vida` in this scope
 --> dois_erros.rs:5:17
  |
5 |     let total = vida + bonus;
  |                 ^^^^ not found in this scope
  |
help: a local variable with a similar name exists
  |
5 |     let total = vidaa + bonus;
  |                     +

For more information about this error, try `rustc --explain E0425`.
error: could not compile `dois_erros` (bin "dois_erros") due to 2 previous errors
```

```notes
2 = "A causa raiz: o nome foi escrito errado uma vez, aqui."
4 = "O primeiro erro. O `help` sugere o nome `vidaa`."
5 = "O segundo erro tem a mesma causa. Corrija a declaração e os dois somem."
```

## incidente-erros.log

{{quiz:c3-incident-1}}

# Imprimindo

- O `{}` imprime para pessoas e o `{:?}` imprime para depuração.
- Largura, alinhamento e precisão vêm depois dos dois-pontos.
- O `eprintln!` escreve no stderr, não no stdout.

## ideia.md

```md
# Imprimindo
- O `{}` usa o formato `Display`, para pessoas. O `{:?}` usa o `Debug`, para programadoras.
- Arrays têm só `Debug`, então `{}` num array não compila.
- O `{nome}` lê uma variável. O `{quem}` com `quem = valor` nomeia um argumento.
- Depois dos dois-pontos: `{:>6}` alinha à direita em 6 colunas, `{:<6}` à esquerda, `{:^6}` centraliza, `{:.2}` dá duas casas.
- O `println!` escreve no stdout. O `eprintln!` escreve no stderr, o canal de erros e logs.
- Redirecionar o stdout para um arquivo não captura o stderr.
- Veja o Rust Book, cap. 2.
```

```notes
2 = "Um tipo adere ao `Display` implementando-o. O compilador não adivinha como mostrar um array."
7 = "Um pipe ou um redirect leva o stdout. O stderr ainda chega ao terminal."
```

## formatando.rs

```rust
fn main() {
    let nome = "Ada";
    let vida = 7.5;
    let itens = ["mapa", "chave"];
    println!("{} tem {vida} de vida", nome);
    println!("{itens:?}");
    println!("[{:>6}] [{:<6}] [{:^6}]", nome, nome, nome);
    println!("{:.2} {:08.3}", vida, vida);
    println!("{quem} guarda {n}", quem = nome, n = itens.len());
    eprintln!("aviso: pouca luz");
}
```

```output
Ada tem 7.5 de vida
["mapa", "chave"]
[   Ada] [Ada   ] [ Ada  ]
7.50 0007.500
Ada guarda 2
```

```notes
5 = "O `{}` pega o próximo argumento, e o `{vida}` lê a variável com esse nome."
6 = "O `:?` pede o formato `Debug`."
7 = "Largura 6: alinhado à direita, à esquerda e centralizado."
8 = "Duas casas; depois largura 8, zeros à esquerda, três casas."
9 = "Argumentos nomeados."
10 = "Isso vai para o stderr, então não está na saída acima."
```

## armadilha-display.rs

{{quiz:c4-trap-1}}

## incidente-stdout.log

{{quiz:c4-incident-1}}

# Extra: debug e release

- O `cargo build` e o `cargo run` fazem um build de debug. O `--release` faz um otimizado.
- O binário cai em `target/debug/` ou `target/release/`.
- O `debug_assert!` só roda no build de debug.

## ideia.md

```md
# Debug e release
- O `cargo build` e o `cargo run` usam o perfil debug: compila rápido, roda devagar, cheio de checagens.
- O `--release` usa o perfil release: compila mais devagar, roda otimizado.
- O binário cai em `target/debug/` ou em `target/release/`, com o nome do pacote.
- O `debug_assert!` e as checagens de overflow de inteiros só rodam no build de debug. O `assert!` roda nos dois.
- O `cfg!(debug_assertions)` diz ao código em qual dos dois ele está.
- Entregue o binário de release. Meça velocidade nele, nunca num de debug.
- Um perfil é um conjunto de ajustes do compilador, e um projeto pode definir os seus.
- Veja no Lambdaria: o `[profile.wasm-release]` do `Cargo.toml` da raiz é um perfil para o client do navegador. Veja o Rust Book, cap. 1.
```

```notes
4 = "Overflow é assunto de um master mais adiante. Aqui basta saber que debug e release podem checar de forma diferente."
6 = "Um binário de debug pode ser muitas vezes mais lento e bem maior que o de release."
8 = "Ele parte do `release` e muda só o que lista."
```

```panel
kind = "table"
title = "Onde cada comando termina"
header = ["Comando", "Perfil", "Binário"]
rows = [
  ["`cargo run`", "debug", "`target/debug/`"],
  ["`cargo run --release`", "release", "`target/release/`"],
  ["`cargo check`", "nenhum", "sem binário"],
]
```

## perfil.rs

```rust
fn main() {
    let vidas = 0;
    println!("build de debug: {}", cfg!(debug_assertions));
    debug_assert!(vidas > 0, "sem vidas");
    println!("ainda rodando");
}
```

```output
build de debug: true

thread 'main' panicked at perfil.rs:4:5:
sem vidas
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
3 = "O `cfg!` é decidido na compilação."
4 = "Conferido no build de debug e removido do de release."
```

## perfil_release.rs

```rust
fn main() {
    let vidas = 0;
    println!("build de debug: {}", cfg!(debug_assertions));
    debug_assert!(vidas > 0, "sem vidas");
    println!("ainda rodando");
}
```

```output
build de debug: false
ainda rodando
```

```notes
4 = "A mesma linha não faz nada aqui: a checagem não está no binário."
```

## incidente-binario.log

{{quiz:c5-incident-1}}
