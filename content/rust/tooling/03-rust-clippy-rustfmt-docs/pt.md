+++
title = "Clippy, rustfmt e docs"
npc = "Mestra Vitória Régua"
hello = [
  "Bem-vindo à Oficina de Aferição. Nada sai daqui sem ser medido, alinhado e inspecionado, e a mesma régua mede cada peça, seja quem for que a fez.",
  "Hoje você aprende quem manda no layout do código, o que o inspetor aponta e como responder a ele, como escrever uma documentação que se prova sozinha, e em que ordem se fecham os portões de um pipeline.",
]
after = "Bem medido. O layout é da ferramenta, todo silêncio tem um motivo, e o pipeline falha cedo e barato."

[techniques.format-and-check]
name = "Formate e confira no CI"
desc = "Deixe o `rustfmt` mandar no layout: rode `cargo fmt` antes do commit e `cargo fmt --check` no CI, que não escreve nada e falha quando um arquivo mudaria."

[techniques.narrow-allow-with-reason]
name = "Silencie estreito, com motivo"
desc = "Rode o Clippy com `-D warnings` no CI e corrija o que ele acha. Quando um ponto precisa mesmo de silêncio, ponha `expect` ou `allow` com `reason` no menor item, nunca no crate inteiro."

[techniques.document-the-contract]
name = "Documente o contrato"
desc = "Escreva `///` para o que quem chama precisa saber e `//!` para o módulo, com `# Examples`, `# Panics` e `# Errors` onde couberem. Um exemplo de doc é código que a ferramenta consegue rodar."

[techniques.cheap-gates-first]
name = "Portões baratos primeiro"
desc = "Rode no CI os mesmos comandos da sua máquina, na ordem fmt, clippy, test, build, para que um erro bobo falhe em segundos e os portões seguintes sejam pulados."

[techniques.must-use-the-result]
name = "Marque o que não pode ser descartado"
desc = "Ponha `#[must_use]` com mensagem numa função ou tipo cujo resultado importa, e ignore um resultado de propósito só com `let _ =`."
+++

# rustfmt e `--check`

- O `rustfmt` decide o layout do código, então o time não precisa decidir.
- `cargo fmt` reescreve os arquivos, e `cargo fmt --check` só relata e falha.
- Formatar nunca muda o que um programa faz.

## ideia.md

```md
# rustfmt e `--check`
- Discutir estilo de código custa tempo ao time e não ensina nada a ninguém. O `rustfmt` acaba com isso: uma ferramenta decide as quebras de linha, a indentação e o espaço em volta dos operadores, e o projeto inteiro tem a mesma cara.
- `cargo fmt` reescreve os arquivos do pacote. `cargo fmt --check` não escreve nada: imprime as diferenças que faria e sai com código diferente de zero quando há alguma. Essa segunda forma é a que o CI roda, então um commit mal formatado para ali, e a configuração do editor de ninguém importa.
- Formatar nunca muda o significado do programa. O primeiro exemplo tem uma função duas vezes: espremida numa linha só, e no layout que o `rustfmt` escreve. As duas dão o mesmo número, e só o leitor paga pela primeira.
- As opções ficam num `rustfmt.toml` na raiz do projeto, mas os valores padrão são o terreno comum entre projetos Rust. Cada opção que você muda é mais uma diferença que um recém-chegado precisa aprender.
- Para proteger um layout que carrega sentido, como uma tabela alinhada à mão, ponha `#[rustfmt::skip]` nesse item só, como no segundo exemplo. Use pouco: dentro do item, a ferramenta está desligada.
- Ao adotar o `rustfmt` num projeto antigo, rode-o uma vez e faça um commit só com o resultado, para que o diff das mudanças de verdade continue legível.
- Veja em Lambdaria: o passo `Format` de `.github/workflows/ci.yml` roda `cargo fmt --check` antes de compilar qualquer coisa.
- Veja o Rust Book, apêndice D.
```

## mesmo_sentido.rs

```rust
fn total_apertado(precos:&[u32],imposto:u32)->u32{let mut soma=0;for preco in precos{soma+=preco+preco*imposto/100;}soma}

fn total_arrumado(precos: &[u32], imposto: u32) -> u32 {
    let mut soma = 0;
    for preco in precos {
        soma += preco + preco * imposto / 100;
    }
    soma
}

fn main() {
    let precos = [200, 450, 90];
    println!("apertado: {}", total_apertado(&precos, 10));
    println!("arrumado: {}", total_arrumado(&precos, 10));
}
```

```output
apertado: 814
arrumado: 814
```

```notes
1 = "Tudo numa linha, sem espaços: compila e roda igual."
3 = "A mesma função no layout que o `rustfmt` escreve."
13 = "Os dois layouts dão o mesmo total."
```

## tabela_a_mao.rs

```rust
// Alinhada à mão de propósito, para o `rustfmt` deixá-la em paz.
#[rustfmt::skip]
const GRADE: [[i32; 3]; 3] = [
    [ 1,  0,  0],
    [ 0, -1,  0],
    [ 0,  0, 10],
];

fn main() {
    for (indice, linha) in GRADE.iter().enumerate() {
        let soma: i32 = linha.iter().sum();
        println!("linha {indice}: {linha:?} soma {soma}");
    }
}
```

```output
linha 0: [1, 0, 0] soma 1
linha 1: [0, -1, 0] soma -1
linha 2: [0, 0, 10] soma 10
```

```notes
2 = "`#[rustfmt::skip]` desliga a ferramenta só para este item."
4 = "As colunas estão alinhadas à mão, o que mostra o formato da grade."
```

# Clippy: lints, níveis e `allow` com motivo

- O Clippy aponta código que compila, mas provavelmente está errado ou lento.
- Cada lint tem um nível: `allow`, `warn`, `deny` ou `forbid`.
- O CI usa `-D warnings`, e um silêncio é estreito, com motivo.

## ideia.md

```md
# Clippy: lints, níveis e `allow` com motivo
- O Clippy é um linter: verificações para código que compila, mas provavelmente está errado, lento ou fora do idioma. `cargo clippy` confere o pacote como `cargo check` e imprime o que acha ao lado dos avisos do compilador. O primeiro exemplo tem três em poucas linhas.
- Cada lint tem um nível. `allow` fica em silêncio, `warn` imprime e a compilação segue, `deny` é um erro, e `forbid` é um `deny` que nenhum `allow` interno levanta. Os lints `correctness` são `deny` por padrão, `style`, `complexity`, `perf` e `suspicious` avisam, e `pedantic` e `restriction` ficam desligados até você pedir.
- No CI, `cargo clippy --all-targets -- -D warnings` transforma todo aviso em erro, então nenhum se acumula.
- A resposta normal a um lint é mudar o código. Quando um ponto precisa mesmo de silêncio, escreva `#[expect(clippy::nome, reason = "...")]` no menor item. Ao contrário do `#[allow]`, um `expect` avisa quando o lint deixa de disparar. No segundo exemplo, um `expect` funciona, outro está velho (`unfulfilled_lint_expectations`), e a última função não tem.
- Um `#![allow(clippy::all)]` geral no topo do crate silencia tudo, inclusive o lint que pegaria o seu próximo bug. Silencie um lint, num item, e escreva por quê.
- Veja em Lambdaria: os passos `Clippy` de `.github/workflows/ci.yml` usam `-D warnings`, em três alvos.
- Veja o Rust Book, apêndice D.
```

## primeiros_avisos.rs

```rust
fn primeira_livre(vagas: &[u32]) -> Option<usize> {
    for i in 0..vagas.len() {
        if vagas[i] == 0 {
            return Some(i);
        }
    }
    None
}

fn main() {
    let prateleira: Vec<u32> = vec![4, 0, 7];
    if prateleira.len() == 0 {
        println!("prateleira vazia");
    }
    println!("{:?}", primeira_livre(&prateleira));
}
```

```output
warning: the loop variable `i` is used to index `vagas`
 --> primeiros_avisos.rs:2:14
  |
2 |     for i in 0..vagas.len() {
  |              ^^^^^^^^^^^^^^
  |
note: for this index operation
 --> primeiros_avisos.rs:3:12
  |
3 |         if vagas[i] == 0 {
  |            ^^^^^^^^
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#needless_range_loop
  = note: `#[warn(clippy::needless_range_loop)]` on by default
help: consider using an iterator and `.enumerate()`
  |
2 -     for i in 0..vagas.len() {
2 +     for (i, <item>) in vagas.iter().enumerate() {
  |

warning: manual implementation of `Iterator::find`
 --> primeiros_avisos.rs:2:5
  |
2 | /     for i in 0..vagas.len() {
3 | |         if vagas[i] == 0 {
4 | |             return Some(i);
... |
7 | |     None
  | |________^ help: replace with an iterator: `(0..vagas.len()).find(|&i| vagas[i] == 0)`
  |
  = note: you may need to dereference some variables
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#manual_find
  = note: `#[warn(clippy::manual_find)]` on by default

warning: length comparison to zero
  --> primeiros_avisos.rs:12:8
   |
12 |     if prateleira.len() == 0 {
   |        ^^^^^^^^^^^^^^^^^^^^^ help: using `is_empty` is clearer and more explicit: `prateleira.is_empty()`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#len_zero
   = note: `#[warn(clippy::len_zero)]` on by default

warning: `primeiros_avisos` (bin "primeiros_avisos") generated 3 warnings (run `cargo clippy --fix --bin "primeiros_avisos" -p primeiros_avisos -- ` to apply 1 suggestion)
```

```notes
2 = "`needless_range_loop` e `manual_find`: uma busca escrita à mão."
12 = "`len_zero`: use `is_empty()`."
```

## expectativa_com_motivo.rs

```rust
#[expect(clippy::len_zero, reason = "o formato de rede diz tamanho 0")]
fn esta_em_branco(pacote: &[u8]) -> bool {
    pacote.len() == 0
}

#[expect(clippy::needless_range_loop, reason = "um laço de duas fatias vem aí")]
fn primeiro_zero(vagas: &[u32]) -> Option<usize> {
    vagas.iter().position(|&vaga| vaga == 0)
}

fn ultimo_zero(vagas: &[u32]) -> Option<usize> {
    return vagas.iter().rposition(|&vaga| vaga == 0);
}

fn main() {
    println!("{}", esta_em_branco(&[]));
    println!("{:?}", primeiro_zero(&[3, 0]));
    println!("{:?}", ultimo_zero(&[0, 5, 0]));
}
```

```output
warning: unneeded `return` statement
  --> expectativa_com_motivo.rs:12:5
   |
12 |     return vagas.iter().rposition(|&vaga| vaga == 0);
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#needless_return
   = note: `#[warn(clippy::needless_return)]` on by default
help: remove `return`
   |
12 -     return vagas.iter().rposition(|&vaga| vaga == 0);
12 +     vagas.iter().rposition(|&vaga| vaga == 0)
   |

warning: this lint expectation is unfulfilled
 --> expectativa_com_motivo.rs:6:10
  |
6 | #[expect(clippy::needless_range_loop, reason = "um laço de duas fatias vem aí")]
  |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: um laço de duas fatias vem aí
  = note: `#[warn(unfulfilled_lint_expectations)]` on by default

warning: `expectativa_com_motivo` (bin "expectativa_com_motivo") generated 2 warnings (run `cargo clippy --fix --bin "expectativa_com_motivo" -p expectativa_com_motivo -- ` to apply 1 suggestion)
```

```notes
1 = "Um lint, com motivo."
3 = "O `len_zero` dispara aqui, e o `expect` o engole."
6 = "Não há mais laço: a expectativa está velha."
12 = "Sem `expect`: o `needless_return` avisa."
```

## armadilha.rs

{{quiz:c2-trap-1}}

# rustdoc: `///`, `//!` e exemplos

- `///` documenta o item abaixo, e `//!` o item que o contém.
- Um bloco num comentário de doc é um exemplo que a ferramenta roda.
- `# Examples`, `# Panics` e `# Errors` dizem a quem chama o que esperar.

## ideia.md

```md
# rustdoc: `///`, `//!` e exemplos
- A documentação mora ao lado do código, então muda junto com ele. `///` documenta o item logo abaixo. `//!` documenta o item que o contém, em geral o módulo ou o crate, no topo do arquivo. Os dois são Markdown.
- Por convenção, as seções têm títulos fixos: `# Examples`, `# Panics`, `# Errors` e `# Safety`, cada uma só quando se aplica. O primeiro exemplo documenta que um `por_caixa` zero causa pânico.
- Comece com um resumo de uma frase, depois diga o que quem chama precisa: o que a função recebe, devolve e quando falha.
- Um bloco de código num comentário de doc é um exemplo de doc. Num crate de biblioteca, `cargo test` o compila e o roda, então doc velha quebra a build. Uma linha que começa com `# ` é compilada mas fica escondida na página. Um crate binário não tem doc tests, então o primeiro exemplo repete a asserção no `main` à mão.
- `cargo doc --open` gera as páginas HTML, e um link como [`dividir_caixas`] aponta para outro item, que o rustdoc confere.
- Nomes de código vão entre crases. O lint `pedantic` `clippy::doc_markdown` aponta os que não têm, e o segundo exemplo o liga.
- Veja o Rust Book, cap. 14.
```

## documentado.rs

```rust
//! Aritmética de prateleira para o almoxarifado.
//!
//! Toda função aqui trabalha com unidades inteiras.

/// Divide `unidades` em caixas cheias de `por_caixa` e a sobra solta.
///
/// # Examples
///
/// ```
/// assert_eq!(dividir_caixas(25, 10), (2, 5));
/// ```
///
/// # Panics
///
/// Causa pânico quando `por_caixa` é zero.
fn dividir_caixas(unidades: u32, por_caixa: u32) -> (u32, u32) {
    (unidades / por_caixa, unidades % por_caixa)
}

fn main() {
    // O exemplo de doc, rodado à mão: numa biblioteca o `cargo test` o rodaria.
    assert_eq!(dividir_caixas(25, 10), (2, 5));
    let (caixas, soltas) = dividir_caixas(40, 12);
    println!("{caixas} caixas e {soltas} soltas");
}
```

```output
3 caixas e 4 soltas
```

```notes
1 = "`//!` documenta o módulo do próprio arquivo, aqui o crate inteiro."
5 = "Um resumo de uma frase, com os nomes entre crases."
9 = "Um bloco de código é um exemplo que a ferramenta consegue rodar."
13 = "A seção que diz quando a função causa pânico."
22 = "O exemplo de doc, repetido à mão porque um binário não tem doc tests."
```

## crase_na_doc.rs

```rust
#![warn(clippy::doc_markdown)]

/// Lê a proxima_vaga do EstoqueCentral e a devolve.
fn proxima_vaga(estoque: &[u32]) -> Option<u32> {
    estoque.first().copied()
}

fn main() {
    println!("{:?}", proxima_vaga(&[4]));
}
```

```output
warning: item in documentation is missing backticks
 --> crase_na_doc.rs:3:10
  |
3 | /// Lê a proxima_vaga do EstoqueCentral e a devolve.
  |          ^^^^^^^^^^^^
  |
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#doc_markdown
note: the lint level is defined here
 --> crase_na_doc.rs:1:9
  |
1 | #![warn(clippy::doc_markdown)]
  |         ^^^^^^^^^^^^^^^^^^^^
help: try
  |
3 - /// Lê a proxima_vaga do EstoqueCentral e a devolve.
3 + /// Lê a `proxima_vaga` do EstoqueCentral e a devolve.
  |

warning: item in documentation is missing backticks
 --> crase_na_doc.rs:3:26
  |
3 | /// Lê a proxima_vaga do EstoqueCentral e a devolve.
  |                          ^^^^^^^^^^^^^^
  |
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#doc_markdown
help: try
  |
3 - /// Lê a proxima_vaga do EstoqueCentral e a devolve.
3 + /// Lê a proxima_vaga do `EstoqueCentral` e a devolve.
  |

warning: `crase_na_doc` (bin "crase_na_doc") generated 2 warnings (run `cargo clippy --fix --bin "crase_na_doc" -p crase_na_doc -- ` to apply 2 suggestions)
```

```notes
1 = "Liga um lint `pedantic`, desligado por padrão."
3 = "Dois nomes sem crases: um com sublinhado, um em CamelCase."
```

## incidente-docs.log

{{quiz:c3-incident-1}}

# Um pipeline de CI: fmt, clippy, test, build

- Um pipeline roda seus comandos numa ordem fixa, numa máquina limpa.
- Os portões baratos vêm primeiro, e um portão vermelho pula o resto.
- Uma toolchain flutuante pode deixar o CI vermelho sem commit novo.

## ideia.md

```md
# Um pipeline de CI: fmt, clippy, test, build
- Um pipeline é o conjunto de comandos que você rodaria à mão, em ordem fixa, numa máquina limpa. Quatro portões: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` e uma build de release. O primeiro exemplo encena a ordem com uma lista, pois o runner não roda CI.
- Ordene pelo custo. A checagem de formato não compila, o Clippy não gera código, testes rodam e a build de release é a mais lenta. O mais barato primeiro, e um portão vermelho para o resto.
- Um portão estrito é estrito no próprio comando: uma linha `cargo clippy` sem `-D warnings` não falha por avisos, só por lints deny e erros de compilação. O segundo exemplo acha essa linha.
- A toolchain faz parte do pipeline. `channel = "stable"` no `rust-toolchain.toml` pega cada versão nova, e lints novos com ela. Uma versão exata fica parada até um pull request mudá-la; com `stable`, um branch verde pode ficar vermelho sem commit novo.
- Veja em Lambdaria: `.github/workflows/ci.yml` roda fmt, Clippy com `-D warnings`, testes e build de release. Seu `rust-toolchain.toml` diz `stable`.
- Veja o Rust Book, apêndice D.
```

## ordem_dos_portoes.rs

```rust
fn main() {
    let portoes = [
        ("fmt --check", true),
        ("clippy -D warnings", false),
        ("test", true),
        ("build --release", true),
    ];
    let mut falhou = false;
    for (nome, passa) in portoes {
        if falhou {
            println!("pulou   {nome}");
        } else if passa {
            println!("passou  {nome}");
        } else {
            println!("FALHOU  {nome}");
            falhou = true;
        }
    }
    println!("pipeline: {}", if falhou { "vermelho" } else { "verde" });
}
```

```output
passou  fmt --check
FALHOU  clippy -D warnings
pulou   test
pulou   build --release
pipeline: vermelho
```

```notes
4 = "Aqui o clippy falha."
10 = "Após uma falha, o resto não roda."
```

## ler_pipeline.rs

```rust
const PIPELINE: &str = "\
fmt: cargo fmt --check
clippy: cargo clippy --all-targets
test: cargo test --workspace
build: cargo build --release";

fn main() {
    let ordem = ["fmt", "clippy", "test", "build"];
    let passos: Vec<(&str, &str)> = PIPELINE
        .lines()
        .filter_map(|linha| linha.split_once(": "))
        .collect();
    for (posicao, (nome, comando)) in passos.iter().enumerate() {
        let na_ordem = ordem.get(posicao) == Some(nome);
        let estrito = *nome != "clippy" || comando.contains("-D warnings");
        println!("{nome}: ordem {na_ordem}, estrito {estrito}");
    }
}
```

```output
fmt: ordem true, estrito true
clippy: ordem true, estrito false
test: ordem true, estrito true
build: ordem true, estrito true
```

```notes
3 = "Sem `-D warnings`: avisos não fazem esta linha falhar."
15 = "Só o passo do clippy precisa carregá-lo."
```

## incidente-lint-novo.log

{{quiz:c4-incident-1}}

# Extra: `#[must_use]` e atributos de lint no código

- `#[must_use]` faz o compilador avisar quando um resultado é descartado.
- Um atributo de lint vale para o item abaixo, e `#![...]` para o arquivo todo.
- Um atributo no código vence o `-D warnings` do CI.

## ideia.md

```md
# Extra: `#[must_use]` e atributos de lint no código
- Alguns resultados não podem ser descartados: um erro que ninguém leu, um valor calculado e jogado fora. `#[must_use]` numa função ou num tipo faz o compilador avisar (`unused_must_use`) quando o resultado de uma chamada é ignorado. `Result` já o traz, e por isso ignorar um avisa. Uma mensagem, como em `#[must_use = "..."]`, aparece no aviso e diz por quê. O primeiro exemplo tem os dois avisos.
- Para ignorar um resultado de propósito, escreva `let _ = chamada();`. Quem lê vê que você decidiu, e o compilador fica quieto. Faça isso só quando a falha realmente não importa.
- Marque as suas funções quando descartar o resultado é quase certamente um erro: uma função que devolve um valor novo em vez de mudar o argumento, ou um guarda que só faz o trabalho enquanto está vivo.
- Atributos de lint vão no item que afetam: `#[warn(...)]`, `#[allow(...)]`, `#[deny(...)]`, `#[forbid(...)]` e `#[expect(...)]`. Com `#!` no lugar de `#`, como em `#![warn(...)]` no topo do arquivo, valem para o módulo ou crate inteiro. O atributo mais interno vence, exceto contra o `forbid`, que não pode ser levantado.
- Um atributo no código vence uma flag de linha de comando. Um `#[allow]` num item fica em silêncio mesmo sob `-D warnings`, então uma revisão deve ler todo `allow`. O lint `clippy::allow_attributes_without_reason` aponta os que não têm `reason`. O segundo exemplo o liga, junto com `clippy::unwrap_used`, que avisa em cada `unwrap`.
- Para definir níveis de um projeto inteiro, use a tabela `[lints]` do `Cargo.toml` (`[lints.clippy]`), ou `[workspace.lints]` com `lints.workspace = true` em cada membro. Aí os atributos no código ficam para a exceção rara, e cada um se explica.
- Veja em Lambdaria: o `-D warnings` do CI em `.github/workflows/ci.yml` é o que faz cada um desses avisos derrubar uma build.
```

## resultado_a_usar.rs

```rust
#[must_use = "o estoque se perde se você o descartar"]
fn levar_estoque(prateleira: &mut Vec<u32>) -> Vec<u32> {
    std::mem::take(prateleira)
}

fn ler_contagem(texto: &str) -> Result<u32, std::num::ParseIntError> {
    texto.parse()
}

fn main() {
    let mut prateleira = vec![4, 7];
    levar_estoque(&mut prateleira);
    ler_contagem("5");
    let _ = ler_contagem("x");
    println!("{prateleira:?}");
}
```

```output
warning: unused return value of `levar_estoque` that must be used
  --> resultado_a_usar.rs:12:5
   |
12 |     levar_estoque(&mut prateleira);
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: o estoque se perde se você o descartar
   = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
help: use `let _ = ...` to ignore the resulting value
   |
12 |     let _ = levar_estoque(&mut prateleira);
   |     +++++++

warning: unused `std::result::Result` that must be used
  --> resultado_a_usar.rs:13:5
   |
13 |     ler_contagem("5");
   |     ^^^^^^^^^^^^^^^^^
   |
   = note: this `Result` may be an `Err` variant, which should be handled
help: use `let _ = ...` to ignore the resulting value
   |
13 |     let _ = ler_contagem("5");
   |     +++++++

warning: `resultado_a_usar` (bin "resultado_a_usar") generated 2 warnings
```

```notes
1 = "A mensagem aparece no aviso e diz por que o resultado importa."
12 = "O resultado de `levar_estoque` é descartado, então o compilador avisa."
13 = "Um `Result` já é `must_use`, e `ler_contagem` devolve um."
14 = "`let _ =` ignora o resultado de propósito, e nada avisa."
```

## escopo_do_lint.rs

```rust
#![warn(clippy::allow_attributes_without_reason)]
#![warn(clippy::unwrap_used)]

#[allow(dead_code)]
fn auxiliar_velho() {}

#[allow(dead_code, reason = "guardada para a próxima versão")]
fn auxiliar_reserva() {}

fn ler_contagem(texto: &str) -> u32 {
    texto.parse().unwrap()
}

fn main() {
    println!("{}", ler_contagem("7"));
}
```

```output
warning: `allow` attribute without specifying a reason
 --> escopo_do_lint.rs:4:1
  |
4 | #[allow(dead_code)]
  | ^^^^^^^^^^^^^^^^^^^
  |
  = help: try adding a reason at the end with `, reason = ".."`
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#allow_attributes_without_reason
note: the lint level is defined here
 --> escopo_do_lint.rs:1:9
  |
1 | #![warn(clippy::allow_attributes_without_reason)]
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

warning: used `unwrap()` on a `Result` value
  --> escopo_do_lint.rs:11:5
   |
11 |     texto.parse().unwrap()
   |     ^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: if this value is an `Err`, it will panic
   = help: consider using `expect()` to provide a better panic message
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#unwrap_used
note: the lint level is defined here
  --> escopo_do_lint.rs:2:9
   |
 2 | #![warn(clippy::unwrap_used)]
   |         ^^^^^^^^^^^^^^^^^^^

warning: `escopo_do_lint` (bin "escopo_do_lint") generated 2 warnings
```

```notes
1 = "Liga um lint que aponta um `allow` sem `reason`."
2 = "Liga um lint que aponta todo `unwrap`."
4 = "Este `allow` não diz nada sobre o porquê."
7 = "Este `allow` diz o porquê, então o lint fica quieto."
11 = "O `unwrap` é apontado."
```

## incidente-repertorio.log

{{quiz:c5-incident-1}}
