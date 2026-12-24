+++
title = "Tipos e controle de fluxo"
npc = "Mestre Tadeu Bitola"
hello = [
  "Bem-vindo. Todo valor aqui tem um tamanho, e o tamanho decide o que ele guarda.",
  "Vamos olhar os números, os laços e os lugares onde um programa pode quebrar.",
]
after = "Bom. Conheça os limites dos seus tipos e você saberá onde o programa pode falhar."

[techniques.overflow-is-a-bug-in-debug]
name = "Overflow é bug no debug"
desc = "Um build de debug entra em pânico quando um inteiro estoura, e esse pânico é como você acha o erro. Não conte com o wrapping do release: escolha o comportamento com `checked_`, `saturating_` ou `wrapping_`."

[techniques.checked-arithmetic-at-the-edges]
name = "Aritmética checada nas bordas"
desc = "Onde o número vem de fora do programa, ou o resultado pode sair da faixa, use um método `checked_` e trate o `None` em vez de torcer para caber."

[techniques.if-is-an-expression]
name = "`if` é uma expressão"
desc = "`if`, um bloco e o `loop` dão um valor. Ligue o resultado com `let` em vez de atribuir a uma variável em cada ramo."
+++

# Escalares e casts

- Inteiros, floats, `bool` e `char` são os tipos escalares. Um literal é `i32` ou `f64`, a menos que o contexto diga outra coisa.
- `usize` é o tipo de tamanhos e índices.
- O `as` converte entre números, e um cast para um tipo menor corta bits sem avisar.

## ideia.md

```md
# Escalares e casts
- Inteiros têm sinal (`i8` a `i64`) ou não (`u8` a `u64`). O padrão é `i32`. Floats são `f64` por padrão.
- Um `bool` é `true` ou `false`. Um `char` é um caractere entre aspas simples, com 4 bytes.
- A inferência escolhe o tipo pelo valor e pelo uso. Uma anotação, como em `let vida: u8`, o declara.
- `usize` é o tamanho de um endereço. Tamanhos, índices e contagens usam esse tipo.
- `x as u8` converte sem perguntar. Um cast para um inteiro menor guarda só os bits mais baixos.
- Um cast de float para inteiro descarta as casas decimais, e um cast de `char` para número dá o código dele.
- Veja no Lambdaria: `octile`, em `crates/shared/src/path.rs`, converte as diferenças de coordenadas das casas para `usize` antes de fazer conta com elas. Veja o Rust Book, cap. 3.
```

```notes
2 = "Sem anotação, um literal inteiro é `i32`. O padrão pode ser desperdício ou pequeno demais."
4 = "O tipo não é questão de velocidade. É questão de quais valores a variável pode guardar."
6 = "O cast para baixo é o que machuca. Para cima, como `u8` para `u32`, não perde nada."
```

```panel
kind = "table"
title = "Tipos para conhecer"
header = ["Tipo", "Guarda"]
rows = [
  ["`u8`", "0 a 255"],
  ["`i32`", "de uns -2 bilhões a 2 bilhões"],
  ["`usize`", "um tamanho ou um índice"],
  ["`f64`", "um número decimal"],
  ["`char`", "um caractere"],
]
```

## escalares.rs

```rust
fn main() {
    let nivel = 3;
    let vida: u8 = 200;
    let ritmo = 2.5;
    let pronto = true;
    let inicial = 'L';
    let quantas = "Lambdaria".len();
    let largo = vida as u32 * 2;
    let grande = 300_i32;
    let pequeno = grande as u8;
    let corte = 2.9_f64 as i32;
    println!("{nivel} {ritmo} {pronto} {inicial} {}", inicial as u32);
    println!("{quantas} {largo} {pequeno} {corte}");
}
```

```output
3 2.5 true L 76
9 400 44 2
```

```notes
2 = "Um literal inteiro sem anotação: o tipo é `i32`."
3 = "A anotação cabe: um `u8` guarda de 0 a 255."
4 = "Um literal com ponto decimal é um `f64`."
7 = "O `len` dá um `usize`, o tipo de todo tamanho."
8 = "Alargue primeiro, depois multiplique: 200 * 2 não caberia num `u8`."
10 = "300 não cabe num `u8`. O cast guarda os 8 bits mais baixos e dá 44, sem erro."
11 = "Um cast de float para inteiro descarta as casas decimais: 2."
```

## armadilha.rs

{{quiz:c1-trap-1}}

# Overflow

- Um inteiro tem uma faixa, e um resultado fora dela é um overflow.
- O debug entra em pânico no overflow. O release dá a volta (wrapping).
- `checked_`, `saturating_` e `wrapping_` escolhem o comportamento no código.

## ideia.md

```md
# Overflow
- Todo tipo inteiro tem uma faixa: o `u8` guarda de 0 a 255.
- Passar dela é um overflow. Um build de debug entra em pânico, o que para o programa.
- Um build de release não checa. 255 + 1 dá a volta e vira 0: sem erro, só um número errado.
- O `checked_add` dá `Some(valor)` quando cabe e `None` quando não cabe. O `checked_sub` e o `checked_mul` funcionam igual.
- O `saturating_add` para no limite. O `wrapping_add` dá a volta de propósito.
- Quando um resultado pode sair da faixa, escolha um deles. Não dependa do build.
- Subtrair de um `0` sem sinal estoura também, como em contagens `usize`.
- Veja o Rust Book, cap. 3.
```

```notes
5 = "`Some` e `None` pertencem ao `Option`, tratado num master mais adiante."
8 = "Zero itens menos um não é -1. É um overflow."
```

## limites.rs

```rust
fn main() {
    let vida: u8 = 250;
    println!("{:?}", vida.checked_add(5));
    println!("{:?}", vida.checked_add(10));
    println!("{}", vida.saturating_add(10));
    println!("{}", vida.wrapping_add(10));
    println!("{} {}", u8::MIN, u8::MAX);
}
```

```output
Some(255)
None
255
4
0 255
```

```notes
3 = "250 + 5 cabe, então a resposta é `Some(255)`."
4 = "260 não cabe: `None`."
6 = "260 menos 256 sobra 4."
```

## estouro.rs

```rust
fn curar(vida: u8, bonus: u8) -> u8 {
    vida + bonus
}

fn main() {
    println!("antes: 250");
    let depois = curar(250, 10);
    println!("depois: {depois}");
}
```

```output
antes: 250

thread 'main' panicked at estouro.rs:2:5:
attempt to add with overflow
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
2 = "Um build de debug checa esta soma. 260 não cabe num `u8`."
```

## estouro_release.rs

```rust
fn curar(vida: u8, bonus: u8) -> u8 {
    vida + bonus
}

fn main() {
    println!("antes: 250");
    let depois = curar(250, 10);
    println!("depois: {depois}");
}
```

```output
antes: 250
depois: 4
```

```notes
2 = "Sem checagem num build de release: 260 dá a volta e vira 4."
```

## incidente-estouro.log

{{quiz:c2-incident-1}}

# Tuplas e arrays

- Uma tupla agrupa valores de tipos diferentes. Leia um campo com `.0` ou desmonte-a com `let`.
- Um array guarda um tipo e um tamanho fixo, escrito `[T; N]`.
- Um índice fora do array entra em pânico, e o `get` pergunta sem entrar em pânico.

## ideia.md

```md
# Tuplas e arrays
- Uma tupla guarda um número fixo de valores, cada um com seu tipo: `(i32, f64)`.
- Leia um campo com `t.0`, ou desmonte a tupla com `let (x, y) = t;`.
- Um array guarda valores de um só tipo. O tamanho faz parte do tipo: `[u32; 3]`.
- `[0u8; 4]` faz quatro zeros. O `a.len()` dá o tamanho, um `usize`.
- O `a[i]` pede um `usize`, e o índice é checado quando o programa roda.
- Um índice depois do fim entra em pânico. Ele nunca lê a memória ao lado do array.
- O `a.get(i)` pergunta: `Some(valor)` quando o índice existe, `None` quando não existe.
- Veja o Rust Book, cap. 3.
```

```notes
3 = "Desmontar dá a cada parte o seu nome."
6 = "A checagem continua ligada nos builds de release. É ela que torna seguro um índice ruim."
8 = "Use o `get` quando o índice vem de fora e o programa deve seguir."
```

## agrupados.rs

```rust
fn main() {
    let ponto: (i32, i32) = (4, 7);
    let (x, y) = ponto;
    let nomes = ["Ada", "Bia", "Caio"];
    let zeros = [0u8; 4];
    println!("{} {x} {y}", ponto.0);
    println!("{} {}", nomes[1], nomes.len());
    println!("{zeros:?} {ponto:?}");
    println!("{:?} {:?}", nomes.get(1), nomes.get(9));
}
```

```output
4 4 7
Bia 3
[0, 0, 0, 0] (4, 7)
Some("Bia") None
```

```notes
2 = "Uma tupla de dois `i32`. A anotação é opcional."
3 = "`x` vale 4 e `y` vale 7."
5 = "Quatro elementos, todos `0u8`."
6 = "O `.0` é o primeiro campo."
9 = "O `get` dá `Some` para o índice 1 e `None` para o índice 9."
```

## indice.rs

```rust
fn pegar(lista: [u32; 3], posicao: usize) -> u32 {
    lista[posicao]
}

fn main() {
    let precos = [10, 20, 30];
    println!("{}", pegar(precos, 1));
    println!("{}", pegar(precos, 3));
}
```

```output
20

thread 'main' panicked at indice.rs:2:5:
index out of bounds: the len is 3 but the index is 3
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
2 = "O índice é um `usize` e é checado em tempo de execução."
8 = "Os índices válidos são 0, 1 e 2. O índice 3 está um passo depois do fim."
```

## incidente-indice.log

{{quiz:c3-incident-1}}

# Expressões

- Um bloco, um `if` e um `loop` dão um valor. A última expressão, sem `;`, é esse valor.
- `loop`, `while` e `for` repetem. Um `for` sobre um intervalo é o jeito de sempre de contar.
- `break` e `continue` podem levar um rótulo, para agir num laço de fora.

## ideia.md

```md
# Expressões
- Um bloco `{ ... }` é uma expressão. O valor dele é a última expressão, a que não tem `;`.
- O `if` também é uma expressão: `let s = if vida > 50 { "forte" } else { "fraco" };`. Os dois ramos dão o mesmo tipo.
- O `loop` repete até um `break`. O `break valor` faz o laço dar esse valor, e o `return` sairia da função inteira.
- O `while cond` repete enquanto a condição vale. A condição precisa ser um `bool`.
- O `for x in 1..=4` percorre um intervalo. O `1..4` para antes do 4, e o `1..=4` o inclui.
- Um rótulo, como em `'fora:`, deixa o `break 'fora` ou o `continue 'fora` agir num laço de fora.
- Prefira um `for` sobre um intervalo a um `while` com contador: não há o que esquecer de atualizar.
- Veja o Rust Book, cap. 3.
```

```notes
3 = "Não há ternário: o `if` já dá um valor."
8 = "Um `continue` que pula a atualização gera um laço sem fim."
```

## expressoes.rs

```rust
fn main() {
    let vida = 35;
    let estado = if vida > 50 { "forte" } else { "fraco" };
    let dobro = {
        let base = vida;
        base * 2
    };
    let mut tentativas = 0;
    let achado = loop {
        tentativas += 1;
        if tentativas * tentativas > vida {
            break tentativas;
        }
    };
    let mut soma = 0;
    for casa in 1..=4 {
        soma += casa;
    }
    let mut n = 3;
    while n > 0 {
        n -= 1;
    }
    'fora: for linha in 0..3 {
        for coluna in 0..3 {
            if linha * coluna == 2 {
                println!("achou {linha},{coluna}");
                break 'fora;
            }
        }
    }
    println!("{estado} {dobro} {achado} {soma} {n}");
}
```

```output
achou 1,2
fraco 70 6 10 0
```

```notes
3 = "O `if` dá um valor, então o resultado vai direto para o `estado`."
6 = "Sem ponto e vírgula: o valor do bloco."
12 = "O `break` com valor encerra o laço e dá esse valor ao `achado`."
27 = "Sai do laço de fora."
```

## incidente-laco.log

{{quiz:c4-incident-1}}

# Extra: funções e o ponto e vírgula

- Uma função lista cada parâmetro com o seu tipo e, depois do `->`, o tipo de retorno.
- Uma instrução faz algo e não dá valor. Uma expressão dá um.
- Um `;` depois da última expressão transforma o valor dela em `()`.

## ideia.md

```md
# Funções e o ponto e vírgula
- `fn area(l: u32, a: u32) -> u32 { ... }` dá um tipo a cada parâmetro, e o tipo de retorno vem depois do `->`.
- O corpo é um bloco, então a última expressão dele, sem `;`, é o valor de retorno.
- O `return valor;` sai antes da hora. No fim da função, a expressão simples é o jeito de sempre.
- Uma instrução faz algo e não dá valor: um `let`, ou uma expressão seguida de `;`.
- Um `;` depois da última expressão descarta o valor dela. O bloco passa a dar `()`, o tipo unitário.
- Uma função sem `->` devolve `()`. Uma que promete um `u32` e termina em `;` não compila.
- O `rustc --explain E0308` explica o descompasso, e a linha de help do compilador aponta o ponto e vírgula.
- Veja o Rust Book, cap. 3.
```

```notes
6 = "`()` é um valor que não carrega nada. Um bloco sem expressão final dá esse valor."
8 = "Leia a linha de help primeiro: ela nomeia o ponto e vírgula a tirar."
```

```panel
kind = "table"
title = "Instrução ou expressão"
header = ["Código", "Tipo", "Valor"]
rows = [
  ["`let x = 5;`", "instrução", "nenhum"],
  ["`x + 1`", "expressão", "a soma"],
  ["`x + 1;`", "instrução", "`()`"],
  ["`{ x + 1 }`", "expressão", "a soma"],
]
```

## funcoes.rs

```rust
fn area(largura: u32, altura: u32) -> u32 {
    largura * altura
}

fn main() {
    let total = area(3, 4);
    let nada = ();
    println!("{total} {nada:?}");
}
```

```output
12 ()
```

```notes
1 = "Parâmetros com tipo, e `-> u32` para o tipo de retorno."
2 = "Sem ponto e vírgula: este é o valor que a função devolve."
7 = "`()` é o valor unitário. Ele tem `Debug`, mas não `Display`, então pede `{:?}`."
```

## ponto_virgula.rs

```rust
fn area(largura: u32, altura: u32) -> u32 {
    largura * altura;
}

fn main() {
    println!("{}", area(3, 4));
}
```

```output
error[E0308]: mismatched types
 --> ponto_virgula.rs:1:39
  |
1 | fn area(largura: u32, altura: u32) -> u32 {
  |    ----                               ^^^ expected `u32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     largura * altura;
  |                     - help: remove this semicolon to return this value

For more information about this error, try `rustc --explain E0308`.
error: could not compile `ponto_virgula` (bin "ponto_virgula") due to 1 previous error
```

```notes
2 = "O ponto e vírgula faz disto uma instrução, então o corpo dá `()` e não um `u32`."
```

## armadilha-ponto-virgula.rs

{{quiz:c5-trap-1}}
