+++
title = "Pânico ou Result"
npc = "Mestra Rita Sirene"
hello = [
  "Bem-vindo à Torre do Alarme. Aqui toda falha recebe uma de duas respostas: uma sirene que para o prédio inteiro, ou um recado no livro que alguém vai ler.",
  "Hoje você aprende o que um pânico faz, o que um Result carrega, onde o unwrap é seguro e como um programa avisa o shell se deu certo.",
]
after = "A sirene é para defeitos, o livro é para o mundo. Você sabe qual usar, e que número deixar na porta."

[techniques.panic-on-bugs-result-on-failures]
name = "Pânico para defeitos, `Result` para falhas"
desc = "Se quem chamou quebrou uma regra que o código declara, pare com `assert!` ou `panic!`. Se o mundo pode falhar num dia bom, com um arquivo ausente ou um formulário ruim, devolva um `Result`."

[techniques.expect-with-a-reason]
name = "`expect` com um motivo"
desc = "Onde uma falha realmente não pode acontecer, ou deve parar a partida do programa, use `expect(\"...\")` e escreva a suposição na mensagem. Nunca use `unwrap` num valor que veio de fora."

[techniques.exit-with-a-code]
name = "Saia com um código"
desc = "Deixe a `main` devolver `ExitCode`: escreva o motivo no stderr e deixe um número diferente de zero, para que um script ou um job de CI saiba que a execução falhou."
+++

# `panic!`, desenrolar da pilha e código de saída 101

- Um pânico significa que o programa achou um defeito e não pode continuar.
- Ele imprime uma mensagem, desenrola a pilha rodando cada `Drop` e encerra a thread.
- Um pânico na `main` encerra o processo com código de saída 101.

## ideia.md

```md
# `panic!`, desenrolar da pilha e código de saída 101
- Um pânico é o programa dizendo que não consegue continuar: achou um defeito, ou uma suposição quebrou.
- `panic!("...")` recebe uma string de formato, como `println!`. O runtime imprime a mensagem e o lugar no stderr e começa a desenrolar a pilha.
- Desenrolar a pilha é voltar por ela rodando o `Drop` de cada valor no caminho, então arquivos fecham e travas são soltas. Depois a thread termina.
- Um pânico na thread principal encerra o processo com código de saída 101. Um script que confere o código vê 101, não 0.
- Muitas operações comuns entram em pânico quando a regra é quebrada: indexar além do fim, dividir por zero, estouro de inteiro numa compilação de depuração.
- A linha `note: run with RUST_BACKTRACE=1` diz como ver a cadeia de chamadas. A mensagem acima dela já nomeia o arquivo, a linha e a coluna.
- Veja o Rust Book, cap. 9.1.
```

```panel
kind = "flow"
title = "O que um pânico faz"
steps = ["a mensagem e o lugar vão para o stderr", "o desenrolar roda cada `Drop`", "a thread termina", "o processo sai com 101"]
```

## alarme.rs

```rust
struct Painel {
    zona: &'static str,
}

impl Drop for Painel {
    fn drop(&mut self) {
        eprintln!("painel {} desligado", self.zona);
    }
}

fn conferir_pressao(leitura: u32) -> u32 {
    if leitura > 120 {
        panic!("pressão {leitura} acima do limite de 120");
    }
    leitura
}

fn main() {
    let _leste = Painel { zona: "leste" };
    println!("torre aberta");
    let primeira = conferir_pressao(90);
    println!("primeira leitura: {primeira}");
    let segunda = conferir_pressao(150);
    println!("segunda leitura: {segunda}");
}
```

```output
torre aberta
primeira leitura: 90

thread 'main' panicked at alarme.rs:13:9:
pressão 150 acima do limite de 120
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
painel leste desligado
```

```notes
7 = "O desenrolar roda isto quando o pânico sai da `main`: o painel é solto depois da mensagem."
13 = "`panic!` recebe uma string de formato como `println!`. Ele para a thread e imprime a mensagem e o lugar."
19 = "O sublinhado na frente mantém o valor vivo até o fim da `main`, então o seu `Drop` ainda roda."
23 = "O pânico acontece aqui, então a linha 24 nunca roda."
```

## limite.rs

```rust
fn main() {
    let turnos = vec!["dia", "noite", "madrugada"];
    let pedido = turnos.len() + 2;
    println!("turnos: {}", turnos.len());
    println!("turno {pedido}: {}", turnos[pedido]);
}
```

```output
turnos: 3

thread 'main' panicked at limite.rs:5:42:
index out of bounds: the len is 3 but the index is 5
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
5 = "Indexar um `Vec` além do fim entra em pânico. A mensagem dá o tamanho e o índice que foi pedido."
```

# `Result<T, E>` e `match`

- Um `Result` é `Ok(valor)` ou `Err(motivo)`.
- A assinatura avisa quem chama que a função pode falhar.
- O `match` precisa cobrir os dois casos, ou o programa não compila.

## ideia.md

```md
# `Result<T, E>` e `match`
- `Result<T, E>` é um enum com dois casos: `Ok(T)` guarda o valor, `Err(E)` guarda o motivo. Uma função que pode falhar diz isso no tipo de retorno.
- Quem chama não alcança o valor sem olhar o caso. Um `match` que esquece o `Err` é erro de compilação.
- `E` pode ser qualquer tipo. Uma `String` basta para começar; as próximas lições projetam tipos melhores.
- Dentro da função, `return Err(...)` sai mais cedo. O operador `?`, no próximo mestre, encurta isso.
- Métodos pequenos leem um `Result` sem um `match` completo: `is_ok`, `is_err`, `unwrap_or`, `map`.
- Um `Result` devolvido que ninguém lê gera um aviso do compilador, porque `Result` é marcado com `must_use`.
- Veja o Rust Book, cap. 9.2.
```

## livro.rs

```rust
fn lugares_livres(vendidos: &str, capacidade: u32) -> Result<u32, String> {
    let vendidos: u32 = match vendidos.trim().parse() {
        Ok(n) => n,
        Err(_) => return Err(format!("'{vendidos}' não é um número")),
    };
    if vendidos > capacidade {
        Err(format!("{vendidos} vendidos, mas só {capacidade} lugares"))
    } else {
        Ok(capacidade - vendidos)
    }
}

fn main() {
    for entrada in ["120", " 40 ", "quarenta", "300"] {
        match lugares_livres(entrada, 200) {
            Ok(livres) => println!("{livres} lugares livres"),
            Err(motivo) => println!("recusado: {motivo}"),
        }
    }
}
```

```output
80 lugares livres
160 lugares livres
recusado: 'quarenta' não é um número
recusado: 300 vendidos, mas só 200 lugares
```

```notes
1 = "A assinatura diz tudo: um número de lugares, ou um texto que explica a recusa."
4 = "`return` sai da função mais cedo com um `Err`."
15 = "O `match` nomeia os dois casos, `Ok` e `Err`, então nenhuma falha passa por descuido."
```

## braco_faltando.rs

```rust
fn main() {
    let resposta: Result<u32, String> = "42".parse::<u32>().map_err(|e| e.to_string());
    match resposta {
        Ok(n) => println!("recebi {n}"),
    }
}
```

```output
error[E0004]: non-exhaustive patterns: `Err(_)` not covered
 --> braco_faltando.rs:3:11
  |
3 |     match resposta {
  |           ^^^^^^^^ pattern `Err(_)` not covered
  |
note: `Result<u32, String>` defined here
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/result.rs:558:0
 ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/result.rs:567:4
  |
  = note: not covered
  = note: the matched value is of type `Result<u32, String>`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
  |
4 ~         Ok(n) => println!("recebi {n}"),
5 ~         Err(_) => todo!(),
  |

For more information about this error, try `rustc --explain E0004`.
error: could not compile `braco_faltando` (bin "braco_faltando") due to 1 previous error
```

```notes
3 = "Um `match` sobre um `Result` precisa cobrir o `Err` também. O compilador nomeia o padrão que falta."
```

## incidente-divisao-por-zero.log

{{quiz:c2-incident-1}}

# `unwrap` e `expect`, e onde eles cabem

- O `unwrap` dá o valor ou entra em pânico; o `expect` acrescenta a sua frase.
- Os dois servem para valores que não podem falhar, nunca para entrada de fora.

## ideia.md

```md
# `unwrap` e `expect`, e onde eles cabem
- `unwrap` devolve o valor de um `Ok` ou de um `Some`, e entra em pânico num `Err` ou num `None`. A mensagem traz só o texto `Debug` do erro.
- `expect("motivo")` entra em pânico do mesmo jeito, com a sua frase na frente do erro. Escreva a suposição que quebrou ("o literal é uma porta válida"), para o log ser legível às 3 da manhã.
- Eles cabem em testes, num valor que o seu próprio código acabou de provar válido (um literal) e no código de partida, onde uma configuração ausente deve parar o programa. Prefira `expect`.
- Não cabem em entrada de fora: um formulário, um arquivo, uma requisição. Isso falha em dia normal: a falha é um `Result` a tratar.
- Veja o Rust Book, cap. 9.3.
```

## onde_desembrulhar.rs

```rust
use std::collections::HashMap;

fn main() {
    let porta: u16 = "8080".parse().expect("o literal 8080 é uma porta válida");
    println!("ouvindo na porta {porta}");

    let mut tarifas: HashMap<&str, u32> = HashMap::new();
    tarifas.insert("onibus", 4);
    let onibus = tarifas.get("onibus").copied().unwrap_or(0);
    let bonde = tarifas.get("bonde").copied().unwrap_or(0);
    println!("onibus {onibus}, bonde {bonde}");

    let digitado = "7x";
    let lido: Result<u32, _> = digitado.parse();
    println!("{lido:?}");
    println!("{}", lido.is_ok());
}
```

```output
ouvindo na porta 8080
onibus 4, bonde 0
Err(ParseIntError { kind: InvalidDigit })
false
```

```notes
4 = "Um literal sabidamente válido: o `expect` registra por que a falha não pode acontecer."
9 = "`unwrap_or` dá um padrão em vez de entrar em pânico quando a chave não existe."
```

## unwrap_ruim.rs

```rust
fn main() {
    let do_formulario = "7x";
    println!("formulário diz {do_formulario}");
    let lugares: u32 = do_formulario.parse().unwrap();
    println!("reservei {lugares}");
}
```

```output
formulário diz 7x

thread 'main' panicked at unwrap_ruim.rs:4:46:
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
4 = "`unwrap` entra em pânico com o texto `Debug` do erro e nada sobre o que o programa fazia."
```

## expect_motivo.rs

```rust
fn main() {
    let do_formulario = "7x";
    println!("formulário diz {do_formulario}");
    let lugares: u32 = do_formulario.parse().expect("a quantidade de lugares deve ser um número");
    println!("reservei {lugares}");
}
```

```output
formulário diz 7x

thread 'main' panicked at expect_motivo.rs:4:46:
a quantidade de lugares deve ser um número: ParseIntError { kind: InvalidDigit }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
4 = "`expect` põe a sua frase antes do erro, então o log diz qual suposição quebrou."
```

## armadilha.rs

{{quiz:c3-trap-1}}

## incidente-panico-requisicao.log

{{quiz:c3-incident-1}}

# Defeitos entram em pânico, falhas esperadas devolvem `Result`, e `ExitCode`

- Pergunte de quem é a culpa: o defeito de quem chama dá pânico, a falha do mundo devolve `Result`.
- A `main` pode devolver um `ExitCode`.
- Um código diferente de zero avisa um script que a execução falhou.

## ideia.md

```md
# Defeitos entram em pânico, falhas esperadas devolvem `Result`, e `ExitCode`
- Pergunte de quem é a culpa. Se quem chamou quebrou uma regra que o código declara, é um defeito: pare com `assert!` ou `panic!`. Se o mundo foi cruel (um arquivo ausente, entrada ruim), é esperado: devolva um `Result`.
- Um `Result` deixa quem chama escolher: tentar de novo, avisar, usar um padrão. Um pânico tira a escolha, então uma biblioteca não deve entrar em pânico com entrada que não controla.
- No topo, a `main` transforma o último `Result` num desfecho: escreva o motivo com `eprintln!` e devolva um `ExitCode` diferente de zero. `ExitCode::SUCCESS` é 0, `ExitCode::FAILURE` é 1 e `ExitCode::from(n)` é qualquer `u8`.
- Um script ou um job de CI lê esse número, então a mesma falha deve sempre deixar o mesmo código.
- Veja no Lambdaria: a `main` em `crates/content/src/main.rs` devolve `ExitCode::from(2)` para uma linha de comando errada e `FAILURE` quando uma verificação acha problemas.
- Veja o Rust Book, cap. 9.3.
```

## codigo_saida.rs

```rust
use std::process::ExitCode;

fn carregar(nome: &str) -> Result<u32, String> {
    match nome {
        "pequeno" => Ok(10),
        "grande" => Ok(500),
        outro => Err(format!("nenhum perfil chamado {outro}")),
    }
}

fn status_de(resultado: &Result<u32, String>) -> u8 {
    match resultado {
        Ok(_) => 0,
        Err(_) => 2,
    }
}

fn main() -> ExitCode {
    for nome in ["pequeno", "enorme"] {
        let resultado = carregar(nome);
        println!("{nome}: status {}", status_de(&resultado));
    }
    ExitCode::from(status_de(&carregar("grande")))
}
```

```output
pequeno: status 0
enorme: status 2
```

```notes
14 = "Uma falha vira um status diferente de zero. Zero é sucesso, e qualquer outro número avisa um script que a execução falhou."
18 = "A `main` pode devolver `ExitCode`. O valor vira o status de saída do processo."
23 = "`ExitCode::from` recebe um `u8`. Este perfil existe, então o status é 0."
```

## defeito_ou_falha.rs

```rust
fn media(totais: &[u32]) -> u32 {
    assert!(!totais.is_empty(), "média de nenhum total é defeito de quem chamou");
    totais.iter().sum::<u32>() / totais.len() as u32
}

fn ler_totais(texto: &str) -> Result<Vec<u32>, String> {
    texto.split(',')
        .map(|parte| parte.trim().parse().map_err(|_| format!("'{}' não é um número", parte.trim())))
        .collect()
}

fn main() {
    match ler_totais("4, 8, x") {
        Ok(totais) => println!("média {}", media(&totais)),
        Err(motivo) => println!("arquivo ruim: {motivo}"),
    }
    match ler_totais("4, 8, 9") {
        Ok(totais) => println!("média {}", media(&totais)),
        Err(motivo) => println!("arquivo ruim: {motivo}"),
    }
    println!("média {}", media(&[]));
}
```

```output
arquivo ruim: 'x' não é um número
média 7

thread 'main' panicked at defeito_ou_falha.rs:2:5:
média de nenhum total é defeito de quem chamou
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
2 = "Quem chama sem nenhum total tem um defeito. `assert!` para o programa com uma mensagem que o nomeia."
6 = "Um arquivo escrito por outra pessoa pode estar errado a qualquer hora, então esta função devolve um `Result`."
21 = "O defeito descrito na linha 2 encerra o programa com código de saída 101."
```

# Extra: pânico em threads, e por que `catch_unwind` não é tratamento de erro

- Um pânico encerra só a sua própria thread.
- `join` devolve `Err` quando a thread entrou em pânico.
- `catch_unwind` é último recurso numa fronteira, não um `try` e `catch`.

## ideia.md

```md
# Extra: pânico em threads, e por que `catch_unwind` não é tratamento de erro
- Um pânico encerra a thread onde acontece. As outras threads seguem, e o processo sai com 101 só quando a própria `main` entra em pânico.
- `join` devolve `Err` quando a thread entrou em pânico, com a carga do pânico dentro. Ignorar esse resultado esconde um trabalhador morto; olhe para ele de propósito.
- `std::panic::catch_unwind` interrompe um pânico em andamento e devolve `Err`. Serve a fronteiras: um servidor que não pode cair por um defeito num handler, ou código chamado de outra linguagem.
- Não é `try` e `catch`. Uma compilação com `panic = "abort"` encerra o processo no primeiro pânico, e nada é capturado. Um pânico durante o desenrolar também aborta. O que o código estava atualizando pode ficar pela metade.
- O hook padrão imprime a mensagem mesmo quando o pânico é capturado. `set_hook` o substitui.
- Falhas esperadas ficam no `Result`; capturar pânico para esconder defeito só leva o defeito para um lugar mais difícil de ver.
- Veja o Rust Book, cap. 9.3.
```

## pane_trabalhador.rs

```rust
use std::thread;

fn main() {
    let trabalhador = thread::Builder::new()
        .name("contador".to_string())
        .spawn(|| {
            let itens: Vec<u32> = Vec::new();
            println!("contando {} itens", itens.len());
            itens[0]
        })
        .expect("a thread começa");
    let resultado = trabalhador.join();
    println!("trabalhador falhou: {}", resultado.is_err());
    resultado.unwrap();
}
```

```output
contando 0 itens
trabalhador falhou: true

thread 'contador' panicked at pane_trabalhador.rs:9:18:
index out of bounds: the len is 0 but the index is 0
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

thread 'main' panicked at pane_trabalhador.rs:14:15:
called `Result::unwrap()` on an `Err` value: Any { .. }
```

```notes
9 = "O trabalhador entra em pânico aqui. Só esta thread para."
12 = "`join` devolve `Err` quando a thread entrou em pânico."
14 = "Desembrulhar esse `Err` faz a thread principal entrar em pânico também, e agora o processo inteiro sai com 101."
```

## captura_quieta.rs

```rust
use std::panic;

fn main() {
    panic::set_hook(Box::new(|_| {}));
    let resultado = panic::catch_unwind(|| {
        let lista: Vec<u32> = Vec::new();
        lista[3]
    });
    match resultado {
        Ok(n) => println!("li {n}"),
        Err(_) => println!("peguei um pânico e segui em frente"),
    }
}
```

```output
peguei um pânico e segui em frente
```

```notes
4 = "Sem esta linha o hook padrão ainda imprime a mensagem do pânico no stderr."
5 = "`catch_unwind` transforma um pânico num `Err`, mas é último recurso, não um jeito de tratar falhas esperadas."
```

## incidente-processo-abortado.log

{{quiz:c5-incident-1}}
