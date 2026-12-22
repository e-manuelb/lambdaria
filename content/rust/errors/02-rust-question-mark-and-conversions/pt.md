+++
title = "O operador `?` e as conversões"
npc = "Mestre Tito Postal"
hello = [
  "Bem-vindo à Central de Triagem. Aqui todo pacote chega à sua prateleira ou volta ao remetente com um bilhete, e a esteira faz o transporte.",
  "Hoje você aprende o que o ponto de interrogação leva de volta, como os erros trocam de etiqueta no caminho e como um programa termina quando o último pacote é recusado.",
]
after = "Boa triagem. Toda recusa sai com a sua etiqueta, e nada se perde na esteira."

[techniques.question-mark-converts-with-from]
name = "`?` converte com `From`"
desc = "Dê ao seu enum de erro um `From` para cada causa e escreva `?`: o operador embrulha o erro na saída. Se o compilador disser que o `?` não conseguiu converter, falta um `From`."

[techniques.ok-or-from-option-to-result]
name = "`ok_or` de `Option` para `Result`"
desc = "Quando um valor ausente é uma falha que merece um motivo, transforme o `Option` em `Result` com `ok_or` e use `?`. Use `ok()` só quando o motivo não importa."

[techniques.main-returns-result]
name = "`main` devolve `Result`"
desc = "Deixe a `main` devolver `Result<(), Box<dyn Error>>`, para o `?` funcionar no topo e uma falha terminar com `Error:` no stderr e código de saída 1, sem `unwrap`."
+++

# `?` em `Result`

- `?` depois de um `Result` dá o valor do `Ok`, ou devolve o `Err` da função na hora.
- Ele substitui um `match` que só repassa o erro.
- A função precisa devolver um tipo que comporte o erro.

## ideia.md

```md
# `?` em `Result`
- `expr?` num `Result` significa: se for `Ok(v)`, o valor é `v`; se for `Err(e)`, a função inteira devolve `Err(e)` ali mesmo.
- É a forma curta de um `match` cujo braço `Err` é `return Err(e)`. O caminho feliz lê de cima para baixo, sem aninhar.
- O tipo de retorno da função precisa comportar o erro. Numa função que devolve `()`, como uma `main` simples, o `?` não compila.
- Cada `?` é um lugar onde a função pode terminar mais cedo. Leia-os como saídas.
- O erro da expressão e o da assinatura precisam ser o mesmo tipo, ou conversíveis (capítulo 3).
- Veja o Rust Book, cap. 9.2.
```

## esteira.rs

```rust
use std::num::ParseIntError;

fn custo_pacote(quantidade: &str, tarifa: &str) -> Result<u32, ParseIntError> {
    let quantidade: u32 = quantidade.trim().parse()?;
    let tarifa: u32 = tarifa.trim().parse()?;
    Ok(quantidade * tarifa)
}

fn main() {
    println!("{:?}", custo_pacote("12", " 3 "));
    println!("{:?}", custo_pacote("doze", "3"));
    println!("{:?}", custo_pacote("12", ""));
}
```

```output
Ok(36)
Err(ParseIntError { kind: InvalidDigit })
Err(ParseIntError { kind: Empty })
```

```notes
4 = "No `Ok`, o `?` dá o número. No `Err`, a função devolve esse erro ali mesmo."
6 = "O resultado volta para dentro de um `Ok`, porque a função devolve um `Result`."
11 = "O primeiro `?` que falha decide o erro, e nada depois dele roda."
```

## interrogacao_na_main.rs

```rust
fn main() {
    let lugares: u32 = "40".parse()?;
    println!("{lugares}");
}
```

```output
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> interrogacao_na_main.rs:2:36
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let lugares: u32 = "40".parse()?;
  |                                    ^ cannot use the `?` operator in a function that returns `()`
  |
help: consider adding return type
  |
1 ~ fn main() -> Result<(), Box<dyn std::error::Error>> {
2 |     let lugares: u32 = "40".parse()?;
3 |     println!("{lugares}");
4 +     Ok(())
  |

For more information about this error, try `rustc --explain E0277`.
error: could not compile `interrogacao_na_main` (bin "interrogacao_na_main") due to 1 previous error
```

```notes
2 = "`?` pode devolver cedo, então a função precisa de um tipo de retorno que comporte um erro. Esta `main` devolve `()`."
```

# `?` em `Option`, e sem misturar os dois

- `?` num `Option` dá o valor, ou devolve `None` na hora.
- Uma função que devolve `Option` não pode usar `?` num `Result`, nem o contrário.
- Converta de propósito quando precisar.

## ideia.md

```md
# `?` em `Option`, e sem misturar os dois
- `?` funciona em `Option` do mesmo jeito: `Some(v)` dá `v`, e `None` devolve `None` da função.
- Ele brilha em cadeias de consultas em que cada passo pode não achar nada: uma linha, depois um campo, depois um caractere.
- Uma função usa um só tipo de `?`. Numa função que devolve `Option`, `?` num `Result` é erro, e numa função que devolve `Result`, `?` num `Option` também é.
- Para atravessar, converta de propósito: `ok()` transforma um `Result` em `Option` e descarta o motivo; `ok_or(motivo)` transforma um `Option` em `Result` e acrescenta um.
- Escolha pelo que quem chama precisa: `None` diz que não havia nada, e `Err` diz por quê.
- Veja o Rust Book, cap. 9.2.
```

## balcao.rs

```rust
fn segundo_campo(linha: &str) -> Option<&str> {
    let campo = linha.split(';').nth(1)?;
    let limpo = campo.trim();
    if limpo.is_empty() { None } else { Some(limpo) }
}

fn inicial_da_cidade(linhas: &[&str], indice: usize) -> Option<char> {
    let linha = linhas.get(indice)?;
    segundo_campo(linha)?.chars().next()
}

fn main() {
    let linhas = ["a1; Lima", "a2;", "a3"];
    println!("{:?}", inicial_da_cidade(&linhas, 0));
    println!("{:?}", inicial_da_cidade(&linhas, 1));
    println!("{:?}", inicial_da_cidade(&linhas, 2));
    println!("{:?}", inicial_da_cidade(&linhas, 9));
}
```

```output
Some('L')
None
None
None
```

```notes
2 = "Num `None`, o `?` devolve `None` da função."
8 = "`get` devolve um `Option`, então um índice além do fim termina a função com `None`."
9 = "O mesmo `?` fica no meio de uma cadeia: o primeiro `None` a encerra."
```

## misturado.rs

```rust
fn numero_do_lugar(texto: &str) -> Option<u32> {
    let n: u32 = texto.parse()?;
    Some(n)
}

fn main() {
    println!("{:?}", numero_do_lugar("7"));
}
```

```output
error[E0277]: the `?` operator can only be used on `Option`s, not `Result`s, in a function that returns `Option`
 --> misturado.rs:2:31
  |
1 | fn numero_do_lugar(texto: &str) -> Option<u32> {
  | ---------------------------------------------- this function returns an `Option`
2 |     let n: u32 = texto.parse()?;
  |                               ^ use `.ok()?` if you want to discard the `Result<!, _>` error information

For more information about this error, try `rustc --explain E0277`.
error: could not compile `misturado` (bin "misturado") due to 1 previous error
```

```notes
2 = "A função devolve um `Option`, mas `parse` dá um `Result`. Os dois tipos de `?` não se misturam."
```

## incidente-porta-sumida.log

{{quiz:c2-incident-1}}

# Conversão de erros com `From`

- `?` converte o erro com `From` antes de devolvê-lo.
- Um enum de erro pode guardar várias causas.
- Um `From` ausente é erro de compilação.

## ideia.md

```md
# Conversão de erros com `From`
- Uma função costuma chamar código com tipos de erro diferentes: uma leitura de número, um arquivo, uma regra sua. A assinatura tem lugar para um só.
- A resposta é um enum seu, com um caso por causa, como `NumeroRuim(ParseIntError)` e `PesadoDemais(u32)`.
- `impl From<ParseIntError> for ErroDeEnvio` diz como embrulhar uma causa. O operador `?` chama `From::from` no erro antes de devolvê-lo, então não precisa de `map_err`.
- Sem o `From`, a compilação para: o compilador diz que o `?` não conseguiu converter o erro.
- Implemente `Display` no enum, para `{erro}` imprimir uma frase para as pessoas.
- Veja no Lambdaria: `impl From<serde_json::Error> for AtlasError` em `crates/content/src/error.rs` deixa o código do Atlas escrever `?` depois de uma leitura de JSON.
- Veja o Rust Book, cap. 9.2.
```

## conversao.rs

```rust
use std::fmt;
use std::num::ParseIntError;

enum ErroDeEnvio {
    NumeroRuim(ParseIntError),
    PesadoDemais(u32),
}

impl From<ParseIntError> for ErroDeEnvio {
    fn from(erro: ParseIntError) -> ErroDeEnvio {
        ErroDeEnvio::NumeroRuim(erro)
    }
}

impl fmt::Display for ErroDeEnvio {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ErroDeEnvio::NumeroRuim(erro) => write!(f, "o peso não é um número: {erro}"),
            ErroDeEnvio::PesadoDemais(kg) => write!(f, "{kg} kg passa do limite de 30 kg"),
        }
    }
}

fn conferir_peso(texto: &str) -> Result<u32, ErroDeEnvio> {
    let kg: u32 = texto.trim().parse()?;
    if kg > 30 {
        return Err(ErroDeEnvio::PesadoDemais(kg));
    }
    Ok(kg)
}

fn main() {
    for texto in ["12", "45", "pesado"] {
        match conferir_peso(texto) {
            Ok(kg) => println!("aceito {kg} kg"),
            Err(erro) => println!("recusado: {erro}"),
        }
    }
}
```

```output
aceito 12 kg
recusado: 45 kg passa do limite de 30 kg
recusado: o peso não é um número: invalid digit found in string
```

```notes
9 = "Este `From` diz como um `ParseIntError` vira um `ErroDeEnvio`."
25 = "O `?` chama esse `From` no erro, então uma falha de leitura sai como um `ErroDeEnvio`."
```

## sem_from.rs

```rust
use std::num::ParseIntError;

enum ErroDeEnvio {
    NumeroRuim(ParseIntError),
    PesadoDemais(u32),
}

fn conferir_peso(texto: &str) -> Result<u32, ErroDeEnvio> {
    let kg = texto.trim().parse::<u32>()?;
    if kg > 30 {
        return Err(ErroDeEnvio::PesadoDemais(kg));
    }
    Ok(kg)
}

fn main() {
    if let Err(ErroDeEnvio::NumeroRuim(_)) = conferir_peso("x") {
        println!("ruim");
    }
}
```

```output
error[E0277]: `?` couldn't convert the error to `ErroDeEnvio`
 --> sem_from.rs:9:41
  |
8 | fn conferir_peso(texto: &str) -> Result<u32, ErroDeEnvio> {
  |                                  ------------------------ expected `ErroDeEnvio` because of this
9 |     let kg = texto.trim().parse::<u32>()?;
  |                           --------------^ the trait `From<ParseIntError>` is not implemented for `ErroDeEnvio`
  |                           |
  |                           this can't be annotated with `?` because it has type `Result<_, ParseIntError>`
  |
note: `ErroDeEnvio` needs to implement `From<ParseIntError>`
 --> sem_from.rs:3:1
  |
3 | enum ErroDeEnvio {
  | ^^^^^^^^^^^^^^^^
  = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait

For more information about this error, try `rustc --explain E0277`.
error: could not compile `sem_from` (bin "sem_from") due to 1 previous error
```

```notes
9 = "Não existe `From<ParseIntError>` para `ErroDeEnvio`, então o `?` não consegue converter o erro de leitura."
```

# `Box<dyn Error>` e `main` devolvendo `Result`

- `Box<dyn Error>` guarda qualquer erro, para código que não precisa distinguir as causas.
- A `main` pode devolver um `Result`.
- Num `Err`, o programa imprime o erro e sai com código 1.

## ideia.md

```md
# `Box<dyn Error>` e `main` devolvendo `Result`
- `Box<dyn Error>` é uma caixa que guarda qualquer tipo que implemente `Error`. Uma função que devolve `Result<T, Box<dyn Error>>` pode usar `?` numa leitura de número, de arquivo ou numa falha própria, sem enum.
- Um texto vira erro em caixa com `.into()`: `Err("...".into())`. Qualquer erro de verdade converte por um `From` que a biblioteca padrão já escreveu.
- O preço: quem chama não vê mais a causa como tipo, só a mensagem. Use em aplicações e ferramentas rápidas; uma biblioteca deve manter um enum próprio (próximo mestre: `rust-error-types`).
- A `main` pode devolver `Result<(), Box<dyn Error>>`. Se devolver `Err`, o programa escreve `Error:` e o texto `Debug` do erro no stderr, e sai com código 1. Num `Ok(())` o código é 0.
- Isso termina um programa sem `unwrap`, com um código que um script lê. Para outro código, devolva `ExitCode`.
- Veja o Rust Book, cap. 9.2.
```

## caixa.rs

```rust
use std::error::Error;

fn carregar_limite(texto: &str) -> Result<u32, Box<dyn Error>> {
    let limite: u32 = texto.trim().parse()?;
    if limite == 0 {
        return Err("um limite zero bloqueia todo pacote".into());
    }
    Ok(limite)
}

fn main() {
    for texto in ["25", "0", "muitos"] {
        match carregar_limite(texto) {
            Ok(limite) => println!("limite {limite}"),
            Err(erro) => println!("não dá para usar '{texto}': {erro}"),
        }
    }
}
```

```output
limite 25
não dá para usar '0': um limite zero bloqueia todo pacote
não dá para usar 'muitos': invalid digit found in string
```

```notes
3 = "O lado do erro é uma caixa que guarda qualquer erro."
4 = "`parse` dá um `ParseIntError`, e o `?` o coloca na caixa na saída."
6 = "Um texto vira erro em caixa com `.into()`."
```

## main_resultado.rs

```rust
use std::error::Error;

fn ler_par(texto: &str) -> Result<(u32, u32), Box<dyn Error>> {
    let Some((esquerda, direita)) = texto.split_once('x') else {
        return Err("esperava duas medidas unidas por x".into());
    };
    Ok((esquerda.trim().parse()?, direita.trim().parse()?))
}

fn main() -> Result<(), Box<dyn Error>> {
    let (largura, altura) = ler_par("30 x 20")?;
    println!("área da caixa {}", largura * altura);
    println!("{}", ler_par("30 20").unwrap_err());
    Ok(())
}
```

```output
área da caixa 600
esperava duas medidas unidas por x
```

```notes
10 = "A `main` pode devolver um `Result`. Um `Err` dela imprime `Error:` e o erro no stderr, e sai com código 1."
11 = "Este `?` encerraria a `main` com o erro, sem `unwrap`."
```

## incidente-so-parse.log

{{quiz:c4-incident-1}}

# Extra: `map_err`, `ok_or`, `and_then` e `unwrap_or_else`

- Métodos pequenos remodelam um `Result` sem um `match`.
- `map_err` é onde se acrescenta contexto.
- Um `?` puro pode devolver um erro que não diz de onde veio.

## ideia.md

```md
# Extra: `map_err`, `ok_or`, `and_then` e `unwrap_or_else`
- `map_err(f)` muda o erro e mantém o valor. É onde se acrescenta contexto: qual campo, qual arquivo.
- `ok_or(motivo)` transforma um `Option` em `Result`: `Some(v)` vira `Ok(v)`, e `None` vira `Err(motivo)`. `ok_or_else(|| ...)` monta o motivo só quando é preciso.
- `and_then(f)` roda `f` no valor do `Ok`, e `f` também devolve um `Result`: encadeia passos que podem falhar. `map` é para um passo que não falha.
- `unwrap_or_else(f)` dá o valor, ou chama `f` com o erro para montar um valor reserva.
- Use `?` para uma sequência de instruções, e estes métodos dentro de uma expressão.
- O `?` repassa o erro como está. Uma mensagem pura de leitura de número não nomeia o campo que falhou, então acrescente o campo com `map_err` antes do `?`.
- Veja o Rust Book, cap. 9.2.
```

## combinadores.rs

```rust
fn ler_tamanho(texto: &str) -> Result<u32, String> {
    texto.trim()
        .parse::<u32>()
        .map_err(|erro| format!("tamanho '{texto}': {erro}"))
}

fn achar_tarifa(tabela: &[(&str, u32)], zona: &str) -> Result<u32, String> {
    tabela
        .iter()
        .find(|(nome, _)| *nome == zona)
        .map(|(_, tarifa)| *tarifa)
        .ok_or(format!("sem tarifa para a zona {zona}"))
}

fn main() {
    let tabela = [("norte", 5), ("sul", 7)];
    println!("{:?}", ler_tamanho("14"));
    println!("{:?}", ler_tamanho("grande"));
    println!("{:?}", achar_tarifa(&tabela, "sul"));
    println!("{:?}", achar_tarifa(&tabela, "leste"));
    let total = ler_tamanho("21").and_then(|n| achar_tarifa(&tabela, "norte").map(|t| n * t));
    println!("{total:?}");
    let reserva = ler_tamanho("x").unwrap_or_else(|motivo| motivo.len() as u32);
    println!("{reserva}");
}
```

```output
Ok(14)
Err("tamanho 'grande': invalid digit found in string")
Ok(7)
Err("sem tarifa para a zona leste")
Ok(105)
42
```

```notes
4 = "`map_err` mantém o valor e reescreve o erro, aqui para dizer qual texto falhou."
12 = "`ok_or` transforma o `None` de `find` num `Err` com um motivo."
21 = "`and_then` roda o próximo passo só no `Ok`, e esse passo também devolve um `Result`."
23 = "`unwrap_or_else` monta um valor reserva a partir do erro, em vez de entrar em pânico."
```

## armadilha.rs

{{quiz:c5-trap-1}}

## incidente-estoque-nao-compila.log

{{quiz:c5-incident-1}}
