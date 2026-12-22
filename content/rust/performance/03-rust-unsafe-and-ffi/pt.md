+++
title = "Unsafe e FFI"
npc = "Mestre Zacarias Alçapão"
hello = [
  "Bem-vindo ao Porão do Alçapão. O piso lá de cima é firme e o compilador vigia cada tábua dele. Aqui embaixo algumas tábuas estão soltas, e a única regra é saber exatamente quais, e por que aguentam.",
  "Hoje você aprende o que o `unsafe` realmente permite, como escrever a promessa por trás de cada bloco, por que comportamento indefinido não se testa só rodando, como chamar C sem deixá-lo chegar perto do resto do código, e quando um crate deve simplesmente recusar o porão inteiro.",
]
after = "Bem descido. Blocos pequenos, promessas escritas, uma muralha em volta das chamadas a C e um cadeado em toda porta que não precisa abrir."

[techniques.small-unsafe-block]
name = "Mantenha o bloco unsafe pequeno"
desc = "Envolva em `unsafe` só a única operação que o compilador não consegue conferir, e faça as conferências e o resto do trabalho fora do bloco, para que um leitor o audite num relance."

[techniques.safety-comment-with-invariant]
name = "Declare a invariante"
desc = "Ponha um comentário `// SAFETY:` em todo bloco `unsafe` dizendo qual fato o torna correto, e uma seção `# Safety` em toda `unsafe fn` dizendo o que quem chama deve garantir."

[techniques.test-unsafe-under-miri]
name = "Teste código unsafe no Miri"
desc = "Rode os testes do código que usa `unsafe` no Miri, porque uma execução normal que passa não prova nada sobre comportamento indefinido, e acrescente `debug_assert!` para conferir o contrato nas builds de debug."

[techniques.safe-wrapper-over-ffi]
name = "Envolva a chamada a C numa função segura"
desc = "Declare uma função `extern \"C\"` uma vez só, e exponha apenas uma função Rust segura que monta argumentos válidos (como um `CString`) e confere cada pré-condição antes da chamada."

[techniques.forbid-unsafe-by-default]
name = "Proíba unsafe onde ele não é preciso"
desc = "Ponha `#![forbid(unsafe_code)]` num crate que não precisa de `unsafe`, para que qualquer bloco futuro seja um erro de compilação e não uma surpresa na revisão."
+++

# O que o `unsafe` permite

- O `unsafe` libera cinco operações a mais, e nada além disso.
- Dentro do bloco, o compilador ainda confere tipos, posse e empréstimos.
- Um bloco pequeno é um lugar pequeno para auditar.

## ideia.md

```md
# O que o `unsafe` permite
- Rust seguro não consegue causar comportamento indefinido. O `unsafe` é a porta para o que o compilador não consegue provar, e muda uma coisa só: cinco operações passam a ser permitidas. Desreferenciar um ponteiro cru. Chamar uma função `unsafe`. Ler ou escrever uma `static mut`. Implementar uma trait `unsafe`. Ler um campo de uma `union`. O primeiro exemplo faz as duas primeiras.
- O `unsafe` não desliga o verificador. Tipos, movimentos e empréstimos são conferidos como antes. Ele quer dizer: "eu conferi o que você não consegue, e respondo por isso".
- Fora do bloco, as mesmas operações são erros, como o segundo exemplo mostra com o `E0133`. Obter um ponteiro cru (`&n as *const u32`) é seguro. Só usá-lo não é.
- Mantenha o bloco do tamanho de uma operação. O terceiro exemplo confere o slice fora, e depois envolve uma única leitura, e quem revisa tem pouco a ler.
- Uma função segura que contém `unsafe` promete a quem a chama que nenhuma entrada vinda de código seguro causa comportamento indefinido. Se alguma causar, a função está errada.
- Veja em Lambdaria: `git grep unsafe crates` não imprime nada. Nenhum crate do jogo tem um bloco `unsafe`.
- Veja o Rust Book, cap. 20.1.
```

## cinco_poderes.rs

```rust
fn main() {
    let mut contador = 10u32;
    let ptr = &mut contador as *mut u32;
    // SAFETY: `ptr` vem de um `&mut` vivo, e `contador` não é usado nesse meio tempo.
    unsafe {
        *ptr += 5;
    }
    println!("contador = {contador}");

    let itens = [3, 6, 9];
    // SAFETY: o índice 2 é menor que o tamanho 3.
    let ultimo = unsafe { *itens.get_unchecked(2) };
    println!("último = {ultimo}");
}
```

```output
contador = 15
último = 9
```

```notes
3 = "Criar um ponteiro cru é seguro."
6 = "Desreferenciá-lo é uma das cinco operações."
12 = "`get_unchecked` é uma `unsafe fn`: chamá-la é outra."
```

## fora_do_unsafe.rs

```rust
fn main() {
    let n = 7u32;
    let ptr = &n as *const u32;
    let copia = *ptr;
    println!("{copia}");
}
```

```output
error[E0133]: dereference of raw pointer is unsafe and requires unsafe block
 --> fora_do_unsafe.rs:4:17
  |
4 |     let copia = *ptr;
  |                 ^^^^ dereference of raw pointer
  |
  = note: raw pointers may be null, dangling or unaligned; they can violate aliasing rules and cause data races: all of these are undefined behavior

For more information about this error, try `rustc --explain E0133`.
error: could not compile `fora_do_unsafe` (bin "fora_do_unsafe") due to 1 previous error
```

```notes
4 = "A mesma desreferência, sem `unsafe`, não compila."
```

## bloco_pequeno.rs

```rust
fn meio(itens: &[i32]) -> Option<i32> {
    if itens.is_empty() {
        return None;
    }
    let pos = itens.len() / 2;
    // SAFETY: o slice não está vazio, então `pos` é menor que o tamanho dele.
    let valor = unsafe { *itens.get_unchecked(pos) };
    Some(valor)
}

fn main() {
    println!("{:?}", meio(&[4, 8, 15, 16, 23]));
    println!("{:?}", meio(&[]));
}
```

```output
Some(15)
None
```

```notes
2 = "A conferência fica fora do bloco."
7 = "O bloco guarda uma leitura, e nada mais."
```

# Ponteiros crus, invariantes e comentários `SAFETY`

- Um ponteiro cru não tem lifetime nem garantia. Quem o usa fornece as duas.
- Todo bloco `unsafe` declara o fato que o torna correto.
- Uma `unsafe fn` documenta o que quem chama deve garantir.

## ideia.md

```md
# Ponteiros crus, invariantes e comentários `SAFETY`
- Uma referência é conferida pelo compilador. Um ponteiro cru, `*const T` ou `*mut T`, não promete nada: pode ser nulo, pendente, desalinhado ou um depois do fim. Criar um é seguro; ler ou escrever através dele exige `unsafe`.
- `as_ptr` dá o começo de um slice, `add(n)` anda `n` elementos (não bytes), `is_null` testa se é nulo. O primeiro exemplo soma um slice com um cursor que anda de `inicio` até `fim`.
- `fim` é um depois do último elemento: calculá-lo é permitido, lê-lo não. O laço é `cursor != fim`, nunca `cursor <= fim`.
- Cada uso se apoia numa invariante, como "este índice é menor que o tamanho". Escreva-a acima do bloco como `// SAFETY: ...`. "Isso está certo" não é uma invariante; "`indice < tamanho` foi conferido acima" é.
- Uma `unsafe fn` passa o contrato a quem a chama. Comentários de documentação usam títulos convencionais, como `# Errors` e `# Examples`; o contrato vai sob `# Safety`, como no segundo exemplo, e quem chama escreve então o próprio comentário `SAFETY`.
- O `clippy::undocumented_unsafe_blocks` do Clippy avisa sobre um bloco sem comentário. O segundo exemplo o liga, e um bloco está sem comentário.
- Veja o Rust Book, cap. 20.1.
```

## ponteiros_crus.rs

```rust
fn somar_com_ponteiros(dados: &[u32]) -> u32 {
    let inicio = dados.as_ptr();
    // SAFETY: um depois do fim pode ser calculado, mas nunca lido.
    let fim = unsafe { inicio.add(dados.len()) };
    let mut total = 0;
    let mut cursor = inicio;
    while cursor != fim {
        // SAFETY: `cursor` está em `inicio..fim`, dentro do slice vivo.
        total += unsafe { *cursor };
        // SAFETY: o resultado é no máximo `fim`, um depois do último elemento.
        cursor = unsafe { cursor.add(1) };
    }
    total
}

fn main() {
    let dados = [5, 10, 20, 40];
    println!("soma = {}", somar_com_ponteiros(&dados));
    println!("vazio = {}", somar_com_ponteiros(&[]));
    let nada: *const u32 = std::ptr::null();
    println!("nulo? {}", nada.is_null());
}
```

```output
soma = 75
vazio = 0
nulo? true
```

```notes
7 = "O laço para em `fim` e nunca o lê."
9 = "A leitura é correta por causa da condição do laço."
20 = "Um ponteiro nulo é um valor normal. Usá-lo é que é o problema."
```

## contrato_seguranca.rs

```rust
#![warn(clippy::undocumented_unsafe_blocks)]

/// Lê o byte em `indice` sem conferir os limites.
///
/// # Safety
///
/// `indice` deve ser menor que `bytes.len()`.
unsafe fn byte_em(bytes: &[u8], indice: usize) -> u8 {
    // SAFETY: quem chama promete `indice < bytes.len()`.
    unsafe { *bytes.get_unchecked(indice) }
}

fn main() {
    let bytes = b"lambda";
    let primeiro = unsafe { byte_em(bytes, 0) };
    // SAFETY: 5 é menor que o tamanho 6.
    let ultimo = unsafe { byte_em(bytes, 5) };
    println!("{primeiro} {ultimo}");
}
```

```output
warning: unsafe block missing a safety comment
  --> contrato_seguranca.rs:15:20
   |
15 |     let primeiro = unsafe { byte_em(bytes, 0) };
   |                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = help: consider adding a safety comment on the preceding line
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#undocumented_unsafe_blocks
note: the lint level is defined here
  --> contrato_seguranca.rs:1:9
   |
 1 | #![warn(clippy::undocumented_unsafe_blocks)]
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

warning: `contrato_seguranca` (bin "contrato_seguranca") generated 1 warning
```

```notes
5 = "Uma seção `# Safety` é o contrato de uma `unsafe fn`."
15 = "Sem comentário neste bloco: o Clippy avisa."
```

## armadilha.rs

{{quiz:c2-trap-1}}

# Comportamento indefinido e Miri

- Comportamento indefinido (UB) quer dizer que o compilador pode supor que ele nunca acontece.
- Um programa com UB pode imprimir a resposta certa hoje e quebrar amanhã.
- O Miri roda o programa num interpretador que detecta boa parte disso.

## ideia.md

````md
# Comportamento indefinido e Miri
- Comportamento indefinido não é "uma queda". É uma promessa quebrada ao compilador, que otimiza como se ela valesse. Depois, qualquer coisa pode acontecer: a saída certa, uma errada, ou uma queda longe da causa.
- Em código `unsafe`, as causas usuais são: um acesso fora dos limites ou pendente, uma leitura desalinhada, um valor inválido (um `bool` que não é 0 nem 1), dois `&mut` vivos para os mesmos dados e uma corrida de dados.
- Por isso rodar o programa é um teste fraco. O primeiro exemplo mostra o lado definido: `get` responde `None` e a indexação entra em pânico. Uma leitura sem conferência no mesmo índice não define nada.
- O Miri é um interpretador que acompanha cada ponteiro e cada alocação, e para na primeira operação que é UB. É lento e só vê os caminhos que os seus testes percorrem. Nenhum exemplo imprime a saída dele.

```bash
rustup toolchain install nightly --component miri
cargo +nightly miri test
```

- O segundo exemplo põe um `debug_assert!` no começo de uma `unsafe fn`: a build de debug entra em pânico quando o contrato quebra, e a de release não paga nada.
- Veja o Rust Book, cap. 20.1.
````

## acesso_conferido.rs

```rust
fn main() {
    let itens = vec![10, 20, 30];
    println!("get(1) = {:?}", itens.get(1));
    println!("get(7) = {:?}", itens.get(7));
    let indice = itens.len() + 4;
    println!("vai indexar {indice}");
    println!("{}", itens[indice]);
}
```

```output
get(1) = Some(20)
get(7) = None
vai indexar 7

thread 'main' panicked at acesso_conferido.rs:7:25:
index out of bounds: the len is 3 but the index is 7
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
3 = "`get` devolve um `Option`: a falha é um valor."
7 = "A indexação confere os limites e entra em pânico: uma falha, mas definida."
```

## contrato_em_debug.rs

```rust
/// # Safety
///
/// `indice` deve ser menor que `itens.len()`.
unsafe fn em(itens: &[u32], indice: usize) -> u32 {
    debug_assert!(indice < itens.len(), "índice {indice} fora do intervalo");
    // SAFETY: quem chama cumpre o contrato acima.
    unsafe { *itens.get_unchecked(indice) }
}

fn main() {
    let itens = [1, 2, 3];
    // SAFETY: 2 é menor que o tamanho 3.
    println!("{}", unsafe { em(&itens, 2) });
    // SAFETY: errado de propósito, 3 não é menor que 3.
    println!("{}", unsafe { em(&itens, 3) });
}
```

```output
3

thread 'main' panicked at contrato_em_debug.rs:5:5:
índice 3 fora do intervalo
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
5 = "Conferido nas builds de debug, de graça na de release."
15 = "Esta chamada quebra o contrato, e a build de debug a pega."
```

## incidente-alinhamento.log

{{quiz:c3-incident-1}}

# `extern "C"` atrás de um invólucro seguro

- Um bloco `extern "C"` declara uma função de uma biblioteca C.
- O compilador confia na sua assinatura.
- Um invólucro seguro mantém a chamada a C longe do resto.

## ideia.md

```md
# `extern "C"` atrás de um invólucro seguro
- Na edição 2024 você declara funções C num bloco `unsafe extern "C"`, com tipos compatíveis com C, como `c_char` e `i32`. A biblioteca C do sistema tem `strlen` e `abs`. O compilador não enxerga código C, então toda chamada é `unsafe`, e a declaração é uma promessa.
- Declare-a uma vez, num módulo pequeno, e exponha uma função segura que monta argumentos válidos e confere as pré-condições. O primeiro exemplo usa um `CString`, que termina com um byte NUL e recusa um no meio.
- O segundo exemplo envolve `abs`, indefinida em C para o menor `i32`, então o invólucro devolve `None` antes.
- Para structs compartilhadas com C, use `#[repr(C)]`: ordem dos campos e preenchimento do C, como o terceiro exemplo imprime. `repr(packed)` remove o preenchimento, e `repr(transparent)` serve a um invólucro de um campo só.
- Veja o Rust Book, cap. 20.1.
```

## tamanho_de_texto_c.rs

```rust
use std::ffi::{CString, NulError, c_char};

unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
}

fn tamanho_c(texto: &str) -> Result<usize, NulError> {
    let texto_c = CString::new(texto)?;
    // SAFETY: `texto_c` termina em NUL, não tem nenhum dentro, e vive mais que a chamada.
    Ok(unsafe { strlen(texto_c.as_ptr()) })
}

fn main() {
    println!("{:?}", tamanho_c("lambdaria"));
    println!("{:?}", tamanho_c(""));
    match tamanho_c("ab\0cd") {
        Ok(n) => println!("tamanho {n}"),
        Err(e) => println!("recusado: {e}"),
    }
}
```

```output
Ok(9)
Ok(0)
recusado: nul byte found in provided data at position: 2
```

```notes
10 = "A única linha unsafe é a chamada."
```

## abs_seguro.rs

```rust
unsafe extern "C" {
    fn abs(valor: i32) -> i32;
}

fn abs_c(valor: i32) -> Option<i32> {
    if valor == i32::MIN {
        return None;
    }
    // SAFETY: `abs` recebe um inteiro comum, e a única entrada que ela não aguenta ficou de fora.
    Some(unsafe { abs(valor) })
}

fn main() {
    println!("{:?}", abs_c(-7));
    println!("{:?}", abs_c(12));
    println!("{:?}", abs_c(i32::MIN));
}
```

```output
Some(7)
Some(12)
None
```

```notes
6 = "A pré-condição da função C é conferida aqui, em Rust."
```

## layout_c.rs

```rust
use std::mem::{align_of, size_of};

#[repr(C)]
struct Leitura {
    sinal: u8,
    valor: u32,
    codigo: u16,
}

fn main() {
    println!("tamanho = {}", size_of::<Leitura>());
    println!("alinhamento = {}", align_of::<Leitura>());
}
```

```output
tamanho = 12
alinhamento = 4
```

```notes
3 = "`repr(C)` mantém os campos na ordem escrita."
```

## incidente-queda-ffi.log

{{quiz:c4-incident-1}}

# Extra: `unsafe` em dependências, e `#![forbid(unsafe_code)]`

- Seu crate pode não ter `unsafe` e mesmo assim rodar algum, vindo das dependências.
- `#![forbid(unsafe_code)]` faz de qualquer bloco `unsafe` do seu crate um erro.
- O `deny` pode ser levantado num item. O `forbid` não.

## ideia.md

```md
# Extra: `unsafe` em dependências, e `#![forbid(unsafe_code)]`
- Código seguro só é tão seguro quanto aquilo em que se apoia. A biblioteca padrão está cheia de blocos `unsafe`, escritos e revisados para que a API segura dela não possa ser usada de modo errado. Os crates que você adiciona são iguais: muitos têm algum `unsafe`, e um bug nele pode chegar até você, mesmo que o seu crate não tenha nenhum.
- Você não consegue removê-lo, mas consegue vê-lo. Ferramentas como `cargo geiger` contam o `unsafe` de uma árvore de dependências, `cargo audit` confere o arquivo de lock contra avisos conhecidos, e `cargo vet` registra quem revisou qual crate. Antes de adicionar um crate, pergunte se ele precisa de `unsafe` por um motivo que você enxerga: ligações com C, ou um laço quente que ele mediu.
- Nos seus próprios crates, diga isso no código: `#![forbid(unsafe_code)]` no topo do `main.rs` ou do `lib.rs`. O primeiro exemplo põe um bloco `unsafe` sob ele, e a build falha. Num workspace, `[lints.rust]` vale só para o pacote do próprio manifesto: escreva `unsafe_code = "forbid"` em `[workspace.lints.rust]` no `Cargo.toml` da raiz e ponha `[lints]` com `workspace = true` em cada membro.
- Os níveis diferem. `#![deny(unsafe_code)]` também é um erro, mas um `#[allow(unsafe_code)]` interno pode levantá-lo. Isso serve a um crate com um ponto revisado: deny em tudo, allow num item pequeno, com um `reason`, como no segundo exemplo. O `forbid` não pode ser levantado, então use-o quando não houver tal ponto.
- O lint cobre blocos `unsafe`, `unsafe fn` e `unsafe impl` escritos no seu crate. Ele não olha as dependências nem o que uma macro de outro crate expande.
- Veja em Lambdaria: `git grep unsafe crates` não imprime nada, então todo crate do jogo poderia carregar `forbid`. As dependências e a biblioteca padrão ainda têm `unsafe`.
- Veja o Rust Book, cap. 20.1.
```

## proibido.rs

```rust
#![forbid(unsafe_code)]

fn main() {
    let n = 3u8;
    let p = &n as *const u8;
    let v = unsafe { *p };
    println!("{v}");
}
```

```output
error: usage of an `unsafe` block
 --> proibido.rs:6:13
  |
6 |     let v = unsafe { *p };
  |             ^^^^^^^^^^^^^
  |
note: the lint level is defined here
 --> proibido.rs:1:11
  |
1 | #![forbid(unsafe_code)]
  |           ^^^^^^^^^^^

error: could not compile `proibido` (bin "proibido") due to 1 previous error
```

```notes
1 = "Nenhum `unsafe` é aceito neste crate."
```

## excecao_estreita.rs

```rust
#![deny(unsafe_code)]

mod rapido {
    #[allow(unsafe_code, reason = "o único unsafe deste crate, revisado")]
    pub fn primeiro(itens: &[u8]) -> Option<u8> {
        if itens.is_empty() {
            return None;
        }
        // SAFETY: o slice não está vazio, então o índice 0 existe.
        Some(unsafe { *itens.get_unchecked(0) })
    }
}

fn main() {
    println!("{:?}", rapido::primeiro(b"go"));
    println!("{:?}", rapido::primeiro(&[]));
}
```

```output
Some(103)
None
```

```notes
1 = "Deny para o crate inteiro."
4 = "A exceção fica numa função só, com o motivo dela."
```

## incidente-auditoria.log

{{quiz:c5-incident-1}}
