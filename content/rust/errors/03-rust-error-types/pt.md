+++
title = "Projetando tipos de erro"
npc = "Mestra Nina Registro"
hello = [
  "Bem-vindo ao Cartório de Ocorrências. Toda falha que passa por aqui é arquivada com a sua causa, para que o próximo escrivão leia a história inteira.",
  "Hoje você aprende a dar forma a um tipo de erro, a manter a sua corrente de causas, a escolher entre thiserror e anyhow e a saber o que não se diz em voz alta.",
]
after = "Bem arquivado. Toda falha guarda a sua causa, e nenhum segredo sai pelo balcão."

[techniques.one-error-enum-per-library]
name = "Um enum de erro por biblioteca"
desc = "Uma biblioteca devolve um enum de erro com um caso por causa, para quem chama poder dar `match` no que falhou. Derive-o com `thiserror` e não devolva um `String` solto nem uma `Box<dyn Error>`."

[techniques.keep-the-source-chain]
name = "Mantenha a corrente de causas"
desc = "Embrulhe a causa em vez de copiar o texto dela: devolva-a em `source()`, ou marque-a com `#[from]` ou `#[source]`. Ao relatar, percorra a corrente inteira, pois só a mensagem de cima esconde a causa."

[techniques.anyhow-at-the-application-edge]
name = "`anyhow` na borda da aplicação"
desc = "No programa em que a corrente termina, devolva `anyhow::Result` e acrescente `.context(...)` em cada passo. As bibliotecas mantêm os seus próprios enums."
+++

# Um enum de erro com `Display` e `Error`

- Um enum de erro tem um caso para cada jeito de o trabalho falhar.
- `Display` escreve a frase para pessoas, e `impl Error` marca o tipo como um erro.
- `Error` precisa de `Display`: sem ele o código não compila.

## ideia.md

```md
# Um enum de erro com `Display` e `Error`
- Uma função que falha de vários jeitos precisa de um tipo para o seu `Err`. Um enum com um caso por causa, como `CampoVazio`, `AnoRuim` e `Vencido`, deixa quem chama dar `match` no que deu errado.
- Um caso pode carregar dados: um nome, o texto digitado, um ano. Carregue o que quem lê precisa para entender a falha.
- `impl fmt::Display` escreve a mensagem para pessoas. `#[derive(Debug)]` dá o texto para quem desenvolve.
- `impl Error for ErroDeAlvara {}` marca o tipo como um erro. Ele precisa de `Debug` e de `Display`, e um corpo vazio basta.
- Com `Error` no lugar, o valor cabe numa `Box<dyn Error>` e funciona com `?` como os erros da biblioteca padrão.
- Veja no Lambdaria: `ErrorKind`, em `crates/content/src/error.rs`, é um enum com um caso para cada tipo de problema, e o seu `Display` escreve cada mensagem.
- Veja o Rust Book, cap. 9.2 e cap. 10.2.
```

## erro_de_alvara.rs

```rust
use std::error::Error;
use std::fmt;

#[derive(Debug)]
enum ErroDeAlvara {
    CampoVazio(&'static str),
    AnoRuim(String),
    Vencido { ano: u32 },
}

impl fmt::Display for ErroDeAlvara {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ErroDeAlvara::CampoVazio(nome) => write!(f, "o campo {nome} esta vazio"),
            ErroDeAlvara::AnoRuim(texto) => write!(f, "'{texto}' nao e um ano"),
            ErroDeAlvara::Vencido { ano } => write!(f, "o alvara venceu em {ano}"),
        }
    }
}

impl Error for ErroDeAlvara {}

fn conferir_alvara(dono: &str, ano: &str) -> Result<u32, ErroDeAlvara> {
    if dono.trim().is_empty() {
        return Err(ErroDeAlvara::CampoVazio("dono"));
    }
    let Ok(ano) = ano.trim().parse::<u32>() else {
        return Err(ErroDeAlvara::AnoRuim(ano.to_string()));
    };
    if ano < 2030 {
        return Err(ErroDeAlvara::Vencido { ano });
    }
    Ok(ano)
}

fn main() {
    let casos = [("Ana", "2031"), ("", "2031"), ("Bia", "20x7"), ("Caio", "2019")];
    for (dono, ano) in casos {
        match conferir_alvara(dono, ano) {
            Ok(ano) => println!("valido ate {ano}"),
            Err(erro) => println!("recusado: {erro}"),
        }
    }
    let caixa: Box<dyn Error> = Box::new(ErroDeAlvara::Vencido { ano: 2020 });
    println!("{caixa:?}");
}
```

```output
valido ate 2031
recusado: o campo dono esta vazio
recusado: '20x7' nao e um ano
recusado: o alvara venceu em 2019
Vencido { ano: 2020 }
```

```notes
5 = "Um caso para cada jeito de a conferencia falhar. `Vencido` leva o ano, e `CampoVazio` leva o nome do campo."
11 = "`Display` escreve a mensagem para pessoas, um braco por caso."
21 = "Um `impl Error` vazio basta, pois `Debug` e `Display` existem."
27 = "O `let else` transforma uma leitura que falhou no caso `AnoRuim`, com o texto digitado."
44 = "Como implementa `Error`, o valor cabe numa `Box<dyn Error>`."
```

## sem_display.rs

```rust
use std::error::Error;

#[derive(Debug)]
struct FormularioVazio;

impl Error for FormularioVazio {}

fn main() {
    let erro: Box<dyn Error> = Box::new(FormularioVazio);
    println!("{erro}");
}
```

```output
error[E0277]: `FormularioVazio` doesn't implement `std::fmt::Display`
 --> sem_display.rs:6:16
  |
6 | impl Error for FormularioVazio {}
  |                ^^^^^^^^^^^^^^^ unsatisfied trait bound
  |
help: the trait `std::fmt::Display` is not implemented for `FormularioVazio`
 --> sem_display.rs:4:1
  |
4 | struct FormularioVazio;
  | ^^^^^^^^^^^^^^^^^^^^^^
note: required by a bound in `std::error::Error`
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/error.rs:59:0

For more information about this error, try `rustc --explain E0277`.
error: could not compile `sem_display` (bin "sem_display") due to 1 previous error
```

```notes
6 = "`Error` precisa de `Display`, e este tipo nao tem."
```

# Correntes de `source` e relatórios

- Um erro pode guardar o erro que o causou, e `source()` devolve essa causa.
- Relatar é percorrer a corrente, de cima até a última causa.
- Um tipo que esquece o `source()` corta a corrente: a causa continua lá, mas ninguém a encontra.

## ideia.md

```md
# Correntes de `source` e relatórios
- Uma falha tem camadas: "não foi possível renovar o alvará", porque "o campo do ano está errado", porque "invalid digit found in string". Cada camada é um erro que guarda o próximo.
- `Error::source()` devolve a causa de um erro, como `Option<&(dyn Error + 'static)>`. O padrão devolve `None`, e isso encerra a corrente.
- O `Display` de cada camada diz só a sua parte. Não cole nele o texto da causa: quem lê o veria duas vezes.
- Relatar é um laço: imprima o erro de cima e chame `source()` até vir `None`.
- Quem guarda uma causa sem implementar `source()` para todo relatório ali, e a causa se perde.
- Veja o Rust Book, cap. 9.2.
```

## corrente.rs

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
struct ErroDeAno(ParseIntError);

impl fmt::Display for ErroDeAno {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "o campo do ano esta errado")
    }
}

impl Error for ErroDeAno {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}

#[derive(Debug)]
struct ErroDeRenovacao(ErroDeAno);

impl fmt::Display for ErroDeRenovacao {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "nao foi possivel renovar o alvara")
    }
}

impl Error for ErroDeRenovacao {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}

fn renovar(ano: &str) -> Result<u32, ErroDeRenovacao> {
    let ano: u32 = ano.parse().map_err(|e| ErroDeRenovacao(ErroDeAno(e)))?;
    Ok(ano + 5)
}

fn relatar(erro: &dyn Error) {
    println!("erro: {erro}");
    let mut proximo = erro.source();
    while let Some(causa) = proximo {
        println!("  causado por: {causa}");
        proximo = causa.source();
    }
}

fn main() {
    println!("{:?}", renovar("2031"));
    if let Err(erro) = renovar("proximo") {
        relatar(&erro);
    }
}
```

```output
Ok(2036)
erro: nao foi possivel renovar o alvara
  causado por: o campo do ano esta errado
  causado por: invalid digit found in string
```

```notes
15 = "`source` devolve o erro que este guarda. O padrao devolve `None`."
36 = "O erro de leitura e embrulhado duas vezes, e a corrente tem tres camadas."
40 = "`relatar` imprime o erro de cima e segue `source()` ate vir `None`."
43 = "Cada volta imprime uma camada e desce para a sua causa."
```

## corrente_cortada.rs

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
struct ErroDeFicha {
    interno: ParseIntError,
}

impl fmt::Display for ErroDeFicha {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "ficha recusada")
    }
}

impl Error for ErroDeFicha {}

fn main() {
    let erro = ErroDeFicha { interno: "x1".parse::<u32>().unwrap_err() };
    println!("erro: {erro}");
    println!("tem causa: {}", erro.source().is_some());
    println!("a causa ainda existe: {}", erro.interno);
}
```

```output
erro: ficha recusada
tem causa: false
a causa ainda existe: invalid digit found in string
```

```notes
16 = "Sem `source` aqui, a corrente termina neste erro."
21 = "Um relatorio que percorre a corrente nao acha nada abaixo deste erro."
22 = "A causa continua na struct, mas so o acesso direto chega a ela."
```

## incidente-corrente-cortada.log

{{quiz:c2-incident-1}}

# `thiserror` para bibliotecas

- Uma biblioteca devolve um enum próprio, com um caso por causa, para quem chama poder dar `match`.
- `thiserror` escreve `Display`, `Error`, `source` e `From` a partir de atributos.
- `#[from]` escreve um `From` por tipo, então dois casos não podem receber o mesmo tipo assim.

## ideia.md

```md
# `thiserror` para bibliotecas
- Uma aplicação pode imprimir qualquer falha e sair. Uma biblioteca não pode: quem a chama talvez precise distinguir as causas, então ela mantém um enum com um caso por causa.
- A crate `thiserror` deriva o código repetitivo dos capítulos 1 e 2. `#[derive(Error)]` escreve o `impl Error`, e `#[error("...")]` escreve o `Display`, onde `{0}` e `{id}` nomeiam os campos.
- `#[from]` num campo escreve `impl From<Causa>` e faz do campo o `source()`, então o `?` converte por você. `#[source]` só define a causa, sem `From`.
- `#[from]` escreve um `From` por tipo, então dois casos que guardam o mesmo tipo conflitam. Use `#[source]` nos dois e converta à mão com `map_err`.
- `thiserror` só poupa digitação. Quem chama vê um tipo comum que implementa `Error`.
- Veja o Rust Book, cap. 9.2 e cap. 10.2.
```

## com_thiserror.rs

```rust
use std::error::Error;
use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, Error)]
enum ErroDeLicenca {
    #[error("a licenca {id} nao tem titular")]
    SemTitular { id: u32 },
    #[error("o ano da renovacao e invalido")]
    AnoRuim(#[from] ParseIntError),
    #[error("a taxa {0} esta abaixo do minimo")]
    TaxaBaixa(u32),
}

fn renovar(id: u32, titular: &str, ano: &str, taxa: u32) -> Result<u32, ErroDeLicenca> {
    if titular.is_empty() {
        return Err(ErroDeLicenca::SemTitular { id });
    }
    let ano: u32 = ano.parse()?;
    if taxa < 50 {
        return Err(ErroDeLicenca::TaxaBaixa(taxa));
    }
    Ok(ano + 3)
}

fn main() {
    let casos = [(1, "Ana", "2031", 80), (2, "", "2031", 80), (3, "Bia", "ab", 80), (4, "Caio", "2031", 20)];
    for (id, titular, ano, taxa) in casos {
        match renovar(id, titular, ano, taxa) {
            Ok(ate) => println!("licenca {id} valida ate {ate}"),
            Err(erro) => println!("licenca {id}: {erro} (tem causa: {})", erro.source().is_some()),
        }
    }
}
```

```output
licenca 1 valida ate 2034
licenca 2: a licenca 2 nao tem titular (tem causa: false)
licenca 3: o ano da renovacao e invalido (tem causa: true)
licenca 4: a taxa 20 esta abaixo do minimo (tem causa: false)
```

```notes
5 = "`thiserror` escreve `Error` e `Display` a partir dos atributos."
7 = "`{id}` imprime um campo pelo nome, e `{0}` imprime um campo de tupla."
10 = "`#[from]` escreve `From<ParseIntError>` e define a causa."
19 = "O `?` converte o erro de leitura por esse `From` gerado."
31 = "So o caso com `#[from]` tem causa."
```

## from_duplo.rs

```rust
use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, Error)]
enum ErroDeRenovacao {
    #[error("ano ruim")]
    AnoRuim(#[from] ParseIntError),
    #[error("taxa ruim")]
    TaxaRuim(#[from] ParseIntError),
}

fn main() {
    let erro = ErroDeRenovacao::AnoRuim("x".parse::<u32>().unwrap_err());
    println!("{erro}");
}
```

```output
error[E0119]: conflicting implementations of trait `From<ParseIntError>` for type `ErroDeRenovacao`
 --> from_duplo.rs:9:16
  |
7 |     AnoRuim(#[from] ParseIntError),
  |               ---- first implementation here
8 |     #[error("taxa ruim")]
9 |     TaxaRuim(#[from] ParseIntError),
  |                ^^^^ conflicting implementation for `ErroDeRenovacao`

For more information about this error, try `rustc --explain E0119`.
error: could not compile `from_duplo` (bin "from_duplo") due to 1 previous error
```

```notes
9 = "Um segundo `#[from]` para o mesmo tipo pede um segundo `From<ParseIntError>`, e os dois conflitam."
```

## incidente-causa-repetida.log

{{quiz:c3-incident-1}}

# `anyhow` com contexto para aplicações

- `anyhow::Result` guarda qualquer erro, com a sua corrente, para código que só relata.
- `.context(...)` acrescenta uma camada que diz o que o programa fazia.
- `downcast_ref` traz de volta um erro tipado quando o código precisa reagir a ele.

## ideia.md

```md
# `anyhow` com contexto para aplicações
- Uma aplicação é onde a corrente termina: ela imprime a falha ou responde com um código. Raramente dá `match` nas causas, então `anyhow::Result<T>` basta, e o `?` funciona com qualquer tipo de erro que implemente `std::error::Error`.
- `.context("...")` embrulha o erro numa camada que nomeia o passo. `.with_context(|| format!(...))` monta o texto só na falha. `bail!` devolve um erro novo na hora.
- `{erro}` imprime a camada de cima, `{erro:#}` imprime a corrente numa linha, e `{erro:?}` imprime uma camada por linha sob `Caused by`. Relatórios usam um dos dois últimos.
- `erro.downcast_ref::<MeuErro>()` acha um erro tipado lá dentro, quando o programa precisa reagir a uma causa.
- Uma biblioteca não deve devolver `anyhow::Error`: quem a chama não poderia mais dar `match`. A biblioteca mantém o `thiserror`, e a aplicação soma o `anyhow`.
- Veja o Rust Book, cap. 9.2.
```

## com_contexto.rs

```rust
use anyhow::{Context, Result, bail};

fn ler_ano(texto: &str) -> Result<u32> {
    let ano: u32 = texto
        .trim()
        .parse()
        .with_context(|| format!("o ano '{texto}' nao e um numero"))?;
    if ano < 2030 {
        bail!("o ano {ano} ja passou");
    }
    Ok(ano)
}

fn carregar_alvara(dono: &str, ano: &str) -> Result<String> {
    let ano = ler_ano(ano).context("nao foi possivel carregar o alvara")?;
    Ok(format!("{dono} ate {ano}"))
}

fn main() {
    println!("{}", carregar_alvara("Ana", "2033").unwrap());
    let erro = carregar_alvara("Bia", "logo").unwrap_err();
    println!("{erro}");
    println!("{erro:#}");
    println!("{erro:?}");
}
```

```output
Ana ate 2033
nao foi possivel carregar o alvara
nao foi possivel carregar o alvara: o ano 'logo' nao e um numero: invalid digit found in string
nao foi possivel carregar o alvara

Caused by:
    0: o ano 'logo' nao e um numero
    1: invalid digit found in string
```

```notes
1 = "Aqui `Result` e o `anyhow::Result`, cujo erro e qualquer erro, com a sua corrente."
7 = "`with_context` adiciona uma camada e so monta o texto quando ha falha."
9 = "`bail!` devolve um erro novo na hora."
15 = "`context` adiciona uma camada simples que diz o que o programa fazia."
23 = "`{erro:#}` imprime todas as camadas numa linha."
24 = "`{erro:?}` imprime as camadas uma por linha, sob `Caused by`."
```

## reconhecer.rs

```rust
use anyhow::{Context, Result};
use thiserror::Error;

#[derive(Debug, Error)]
#[error("a taxa {0} esta abaixo do minimo")]
struct TaxaBaixa(u32);

fn cobrar(taxa: u32) -> Result<u32, TaxaBaixa> {
    if taxa < 50 { Err(TaxaBaixa(taxa)) } else { Ok(taxa) }
}

fn processar(taxa: u32) -> Result<u32> {
    let paga = cobrar(taxa).context("nao foi possivel processar a renovacao")?;
    Ok(paga)
}

fn main() {
    for taxa in [80, 20] {
        match processar(taxa) {
            Ok(paga) => println!("pago {paga}"),
            Err(erro) => match erro.downcast_ref::<TaxaBaixa>() {
                Some(baixa) => println!("peca ao titular mais de {}", baixa.0),
                None => println!("falha desconhecida: {erro:#}"),
            },
        }
    }
}
```

```output
pago 80
peca ao titular mais de 20
```

```notes
8 = "O `anyhow::Result` aceita um segundo tipo, e este tem um erro tipado."
13 = "O `?` transforma o erro tipado num `anyhow::Error`, com uma camada por cima."
21 = "`downcast_ref` traz o erro tipado de volta, e o programa reage a esta causa."
```

# Extra: reunir vários erros, e erros numa fronteira HTTP

- `?` para na primeira falha, mas um verificador pode querer todas de uma vez.
- Ponha cada erro num `Vec` e devolva a lista quando ela não estiver vazia.
- Numa fronteira HTTP, registre o erro completo no log e mande ao cliente uma mensagem segura.

## ideia.md

```md
# Extra: reunir vários erros, e erros numa fronteira HTTP
- `?` serve quando o próximo passo precisa do anterior. Um verificador que lê muitas linhas é diferente: se parar na linha 2, quem escreve só sabe da linha 5 depois da primeira correção.
- Guarde um `Vec` de erros e siga depois de cada falha. No fim, devolva `Ok(valores)` se a lista estiver vazia e `Err(erros)` se não. `collect::<Result<Vec<_>, _>>()` pararia no primeiro.
- Numa fronteira HTTP um erro vira um código de status e um corpo. Mapeie cada caso a um status com `IntoResponse`, mande ao cliente uma mensagem segura e o texto completo, com a corrente, para o log.
- Um `Display` é lido por quem recebe o texto: um cliente, um log, um terminal. Antes de devolvê-lo, pergunte quem o lê. Senhas, tokens e strings de conexão não pertencem a nenhum deles.
- Veja no Lambdaria: `load_tree`, em `crates/content/src/lesson.rs`, devolve `Result<ContentTree, Vec<ContentError>>`, e quem escreve corrige todos os problemas numa passada.
- Veja o Rust Book, cap. 9.
```

## reunir_todos.rs

```rust
use std::fmt;

#[derive(Debug)]
struct ErroDeLinha {
    linha: usize,
    motivo: String,
}

impl fmt::Display for ErroDeLinha {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "linha {}: {}", self.linha, self.motivo)
    }
}

fn ler_linhas(texto: &str) -> Result<Vec<u32>, Vec<ErroDeLinha>> {
    let mut valores = Vec::new();
    let mut erros = Vec::new();
    for (indice, linha) in texto.lines().enumerate() {
        match linha.trim().parse::<u32>() {
            Ok(valor) => valores.push(valor),
            Err(erro) => erros.push(ErroDeLinha { linha: indice + 1, motivo: erro.to_string() }),
        }
    }
    if erros.is_empty() { Ok(valores) } else { Err(erros) }
}

fn so_o_primeiro_erro(texto: &str) -> Result<Vec<u32>, std::num::ParseIntError> {
    texto.lines().map(|linha| linha.trim().parse::<u32>()).collect()
}

fn main() {
    let texto = "10\n2x\n30\n\n7y";
    println!("{:?}", so_o_primeiro_erro(texto));
    if let Err(erros) = ler_linhas(texto) {
        println!("{} problemas:", erros.len());
        for erro in &erros {
            println!("  {erro}");
        }
    }
}
```

```output
Err(ParseIntError { kind: InvalidDigit })
3 problemas:
  linha 2: invalid digit found in string
  linha 4: cannot parse integer from empty string
  linha 5: invalid digit found in string
```

```notes
15 = "O lado do erro e um `Vec`, e uma falha pode guardar todos os problemas."
21 = "Uma linha ruim soma um erro, e o laco segue."
24 = "So uma lista vazia significa sucesso."
28 = "`collect` num `Result` para no primeiro `Err`."
```

## fronteira_http.rs

```rust
use axum::{
    Router,
    body::{Body, to_bytes},
    extract::Path,
    http::{Request, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
};
use thiserror::Error;
use tower::ServiceExt;

#[derive(Debug, Error)]
enum ErroDaApi {
    #[error("o alvara {0} nao foi encontrado")]
    NaoEncontrado(u32),
    #[error("banco inacessivel em {0}")]
    Banco(String),
}

impl IntoResponse for ErroDaApi {
    fn into_response(self) -> Response {
        println!("log: {self}");
        match self {
            ErroDaApi::NaoEncontrado(_) => (StatusCode::NOT_FOUND, self.to_string()).into_response(),
            ErroDaApi::Banco(_) => (StatusCode::INTERNAL_SERVER_ERROR, "algo deu errado").into_response(),
        }
    }
}

async fn mostrar(Path(id): Path<u32>) -> Result<String, ErroDaApi> {
    match id {
        7 => Ok("o alvara 7 esta valido".to_string()),
        9 => Err(ErroDaApi::NaoEncontrado(9)),
        _ => Err(ErroDaApi::Banco("banco.interno:5432".to_string())),
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/alvaras/{id}", get(mostrar));
    for id in [7, 9, 13] {
        let pedido = Request::builder()
            .uri(format!("/alvaras/{id}"))
            .body(Body::empty())
            .unwrap();
        let resposta = app.clone().oneshot(pedido).await.unwrap();
        let status = resposta.status();
        let bytes = to_bytes(resposta.into_body(), usize::MAX).await.unwrap();
        println!("{status} {}", String::from_utf8_lossy(&bytes));
    }
}
```

```output
200 OK o alvara 7 esta valido
log: o alvara 9 nao foi encontrado
404 Not Found o alvara 9 nao foi encontrado
log: banco inacessivel em banco.interno:5432
500 Internal Server Error algo deu errado
```

```notes
20 = "Na fronteira, cada caso de erro vira um status e um corpo."
22 = "O texto completo vai para o log, que so a equipe le."
24 = "Um alvara ausente e assunto de quem chama, e a sua mensagem pode aparecer."
25 = "O cliente recebe uma mensagem generica. O endereco fica no log."
46 = "O roteador e chamado dentro do processo, sem porta."
```

## armadilha.rs

{{quiz:c5-trap-1}}

## incidente-um-erro-por-vez.log

{{quiz:c5-incident-1}}
